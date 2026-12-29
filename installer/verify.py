"""Check a Windows Installer database and its administrative extraction on Python 3.11."""

import msilib
import os
import subprocess
import sys
from pathlib import Path


def rows(db, sql):
    view = db.OpenView(sql)
    try:
        view.Execute(None)
        while row := view.Fetch():
            yield [row.GetString(i) for i in range(1, row.GetFieldCount() + 1)]
    finally:
        view.Close()


def check(msi, stage, extracted):
    db = msilib.OpenDatabase(str(msi.resolve()), msilib.MSIDBOPEN_READONLY)
    props = dict(rows(db, "SELECT Property, Value FROM Property"))
    if props.get("ALLUSERS") or props["WixShellExecTarget"] != "[#Controller]":
        raise ValueError("Unexpected installation scope or launch target")
    if ["ControlShortcut", "[#Controller]"] not in list(
        rows(db, "SELECT Shortcut, Target FROM Shortcut")
    ):
        raise ValueError("Missing Start menu entry")
    seq = {
        key: int(order)
        for key, order in rows(
            db, "SELECT Action, Sequence FROM InstallExecuteSequence"
        )
    }
    if seq["SetPREFSCLEAN"] >= seq["RemoveFiles"]:
        raise ValueError("Preference removal ordered too late")
    cleanup = {
        name.split("|")[-1]
        for name, folder, mode in rows(
            db, "SELECT FileName, DirProperty, InstallMode FROM RemoveFile"
        )
        if folder == "PREFSCLEAN" and mode == "2"
    }
    if cleanup != {
        "ipad.conf",
        "appearance.conf",
        "setup.done",
        "ipad.conf.new",
        "ipad.gain.tmp",
    }:
        raise ValueError("Unexpected preference cleanup")
    local = Path(os.environ["USERPROFILE"])
    markers = [
        s.encode(enc)
        for s in (str(local), local.as_posix())
        for enc in ("utf8", "utf-16le")
    ]
    count = 0
    for path in extracted.rglob("*"):
        if not path.is_file():
            continue
        rel = path.relative_to(extracted)
        if path.suffix.lower() in {
            ".log",
            ".conf",
            ".plist",
            ".p12",
            ".ttf",
            ".key",
            ".pyc",
            ".ipsw",
            ".dmg",
        }:
            raise ValueError(f"Unexpected payload file {rel}")
        data = path.read_bytes()
        if any(marker in data for marker in markers):
            raise ValueError(f"Local path in {rel}")
        if data != (stage / rel).read_bytes():
            raise ValueError(f"File mismatch in {rel}")
        count += 1
    if count != sum(1 for _ in rows(db, "SELECT File FROM File")):
        raise ValueError("File count mismatch")
    for name in ("ipad-usb.exe", "ipad-settings.exe", "installed.flag"):
        if not (extracted / "iPad USB" / name).is_file():
            raise ValueError(f"Missing {name}")
    subprocess.run(
        [
            str((extracted / "runtime/python.exe").resolve()),
            "-B",
            "-c",
            "import bridge,prepare_ipad; from pymobiledevice3.remote.core_device.aac_eld import LibavAACELDDecoder; LibavAACELDDecoder()",
        ],
        check=True,
        cwd=extracted,
    )
    print(
        f"Verified {count} installed files, per-user scope, Start menu, cleanup rules and embedded helper."
    )


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))
