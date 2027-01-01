"""Assemble a private website preview from the Git index and a verified MSI."""

import argparse
import hashlib
import re
import shutil
import subprocess
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("msi", type=Path)
parser.add_argument("--repo", help="GitHub owner/repository for custom domains")
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
site = root / "site"
out = root / "target" / "website"
out.mkdir(parents=True, exist_ok=True)
if args.repo and not re.fullmatch(r"[\w-]+/[\w.-]+", args.repo):
    parser.error("Expected owner/repository")

for name in ("index.html", "style.css", "handoff.js", "headline.png", "Shippori-Reader.ttf", "OFL.txt", "VergeLogo.png", "devices.png", "preview-card.png"):
    shutil.copyfile(site / name, out / name)
if args.repo:
    html = out / "index.html"
    html.write_text(html.read_text(encoding="utf8").replace(
        "https://github.com/VergeCursor/Verge", "https://github.com/" + args.repo
    ), encoding="utf8")

msi = out / "VergeCursor-Setup.msi"
shutil.copyfile(args.msi, msi)
digest = hashlib.sha256(msi.read_bytes()).hexdigest().upper()
msi.with_suffix(".msi.sha256").write_text(f"{digest}  {msi.name}\n", encoding="ascii")
tree = subprocess.check_output(["git", "write-tree"], cwd=root, text=True).strip()
subprocess.run([
    "git", "archive", "--format=zip", "--prefix=verge-cursor/",
    "--output=" + str(out / "Verge-Cursor-source.zip"), tree
], check=True, cwd=root)
print(out / "index.html")
