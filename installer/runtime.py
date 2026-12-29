"""Prepare a self-contained Python runtime from a fresh build environment."""

import hashlib
import importlib.metadata as meta
import shutil
import sys
import zipfile
from pathlib import Path
from urllib.request import urlretrieve

ARCHIVE = "https://www.python.org/ftp/python/3.11.9/python-3.11.9-embed-amd64.zip"
DIGEST = "009d6bf7e3b2ddca3d784fa09f90fe54336d5b60f0e0f305c37f400bf83cfd3b"


def stage(root):
    archive = root.parent / "python.zip"
    if not archive.exists():
        urlretrieve(ARCHIVE, archive)
    if hashlib.sha256(archive.read_bytes()).hexdigest() != DIGEST:
        raise ValueError("Unexpected Python archive")
    runtime = root / "runtime"
    runtime.mkdir(parents=True)
    with zipfile.ZipFile(archive) as z:
        z.extractall(runtime)
    (runtime / "python311._pth").write_text(
        "python311.zip\n.\npackages\npackages/win32\npackages/win32/lib\n..\nimport site\n",
        encoding="ascii",
    )
    site = Path(sys.prefix) / "Lib/site-packages"
    packages = runtime / "packages"
    notices = []
    for dist in sorted(
        meta.distributions(path=[str(site)]), key=lambda d: d.name.lower()
    ):
        if dist.name.lower() in {"pip", "setuptools", "wheel"}:
            continue
        notices.append(f"{dist.name} {dist.version}")
        for item in dist.files or ():
            name = Path(item)
            if (
                name.is_absolute()
                or ".." in name.parts
                or name.suffix in {".pyc", ".exe", ".chm", ".pth", ".pdb"}
            ):
                continue
            if name.name in {"direct_url.json", "RECORD", "INSTALLER", "REQUESTED"}:
                continue
            if any(
                part
                in {
                    "__pycache__",
                    "tests",
                    "test",
                    "Demos",
                    "demos",
                    "examples",
                    "test_data",
                    "gifs",
                }
                for part in name.parts
            ):
                continue
            if name.parts[0] in {"isapi", "pythonwin", "win32comext"}:
                continue
            if name.parts[:2] == ("jedi", "third_party"):
                continue
            src = site / name
            if not src.is_file():
                continue
            dest = packages / name
            if name.parts[0] == "pywin32_system32" and name.suffix == ".dll":
                dest = runtime / name.name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dest)
    (root / "Python packages.txt").write_text(
        "\n".join(notices) + "\n", encoding="utf8"
    )


if __name__ == "__main__":
    stage(Path(sys.argv[1]))
