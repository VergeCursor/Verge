"""Collect the license texts in this checkout's Cargo registry, without host paths."""

import json
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1])
packages = {}
for manifest in ("Cargo.toml", "settings/Cargo.toml"):
    output = subprocess.check_output(
        [
            "cargo",
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--filter-platform",
            "x86_64-pc-windows-gnullvm",
            "--manifest-path",
            manifest,
        ]
    )
    for pkg in json.loads(output)["packages"]:
        if pkg["source"]:
            packages[pkg["id"]] = pkg
with (root / "Rust dependencies.txt").open("w", encoding="utf8") as f:
    for pkg in sorted(packages.values(), key=lambda p: p["name"]):
        name, version = pkg["name"], pkg["version"]
        print(
            f"\n{name} {version}   {pkg['license']}\nhttps://crates.io/crates/{name}/{version}\n",
            file=f,
        )
        base = Path(pkg["manifest_path"]).parent
        for path in sorted(base.iterdir()):
            if path.is_file() and path.name.upper().startswith(
                ("LICENSE", "COPYING", "NOTICE", "LICENCE")
            ):
                print(path.read_text(encoding="utf8", errors="replace"), file=f)
