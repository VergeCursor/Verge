"""Build a portable ZIP from exactly the payload checked by verify.py."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from hashlib import sha256
import sys

LAUNCH = '@echo off\r\nstart "" /D "%~dp0iPad USB" "%~dp0iPad USB\\ipad-usb.exe"\r\n'
README = """Verge Cursor for Windows x64
Extract the whole folder to a writable location. Run Start Verge.cmd
or open ipad-usb.exe inside the iPad USB folder. Keep all files together.
Install Apple Devices separately. Use a trusted iPad and a USB data cable.
Developer Mode reduces device security. Review SECURITY.md before enabling it.
F12 returns to Windows and pauses input. Right-click the tray icon to quit.
Preferences live in the iPad USB folder. Quit before moving or deleting it.
Apple software, pairing and downloaded developer images are managed separately.
This preview is unsigned. Compare SHA256SUMS.txt with the release on GitHub.
https://github.com/VergeCursor/Verge/releases
"""


def build(source, output):
    files = {p.relative_to(source).as_posix(): p for p in source.rglob("*") if p.is_file()}
    for name in ("iPad USB/ipad-usb.exe", "iPad USB/ipad-settings.exe",
                 "iPad USB/installed.flag", "runtime/python.exe", "SECURITY.md"):
        if name not in files:
            raise ValueError(name)
    with ZipFile(output, "w", compression=ZIP_DEFLATED, compresslevel=6) as archive:
        for name, path in sorted(files.items()):
            archive.write(path, "VergeCursor/" + name)
        archive.writestr("VergeCursor/Start Verge.cmd", LAUNCH)
        archive.writestr("VergeCursor/README.txt", README)
    with ZipFile(output) as archive:
        for name, path in files.items():
            if archive.read("VergeCursor/" + name) != path.read_bytes():
                raise ValueError(name)
        if archive.testzip() is not None:
            raise ValueError("ZIP integrity check failed")
    print(len(files), "verified files", sha256(output.read_bytes()).hexdigest())


if __name__ == "__main__":
    build(*map(Path, sys.argv[1:]))
