"""Generate package manager manifests from verified local release assets."""
from pathlib import Path
import hashlib
import json
import sys
import tomllib
import msilib

out = Path(sys.argv[1])
version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf8"))["package"]["version"]
repo = "https://github.com/VergeCursor/Verge"
base = f"{repo}/releases/download/v{version}"
msi = out / "VergeCursor-Setup.msi"
portable = out / "VergeCursor-Portable-x64.zip"
db = msilib.OpenDatabase(str(msi.resolve()), msilib.MSIDBOPEN_READONLY)
from verify import rows
props = dict(rows(db, "SELECT Property, Value FROM Property"))
if props["ProductVersion"] != version:
    raise ValueError("MSI version mismatch")
identifier = "Jisakai.VergeCursor"
folder = out.parent / "winget" / "manifests" / "j" / "Jisakai" / "VergeCursor" / version
folder.mkdir(parents=True, exist_ok=True)
def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def manifest(kind, suffix, body):
    schema = "defaultLocale" if kind == "defaultLocale" else kind
    text = f"""# yaml-language-server: $schema=https://aka.ms/winget-manifest.{schema}.1.28.0.schema.json

PackageIdentifier: {identifier}
PackageVersion: {version}
{body}
ManifestType: {kind}
ManifestVersion: 1.28.0
"""
    (folder / f"{identifier}{suffix}.yaml").write_text(text, encoding="utf8")

manifest("version", "", "DefaultLocale: en-US")
manifest("defaultLocale", ".locale.en-US", f"""PackageLocale: en-US
Publisher: jisakai
PublisherUrl: https://github.com/VergeCursor
PublisherSupportUrl: {repo}/issues
PrivacyUrl: {repo}/blob/v{version}/SECURITY.md
PackageName: Verge Cursor
PackageUrl: https://vergecursor.github.io/Verge/
License: MIT
LicenseUrl: {repo}/blob/v{version}/LICENSE
ShortDescription: Control native iPad apps with a Windows mouse and keyboard over USB.
Description: Verge Cursor shares pointer and keyboard input with a connected iPad and optionally shares clipboard content and audio. Requires Apple Devices, a trusted USB connection and Developer Mode on the iPad.
Tags:
- ipad
- keyboard
- mouse
- usb
ReleaseNotesUrl: {repo}/releases/tag/v{version}""")
manifest("installer", ".installer", f"""InstallerType: wix
Scope: user
UpgradeBehavior: install
ProductCode: '{props["ProductCode"]}'
AppsAndFeaturesEntries:
- DisplayName: Verge Cursor
  Publisher: jisakai
  UpgradeCode: '{props["UpgradeCode"]}'
Installers:
- Architecture: x64
  InstallerUrl: {base}/{msi.name}
  InstallerSha256: {digest(msi).upper()}""")
bucket = Path("bucket")
bucket.mkdir(exist_ok=True)
data = {
    "version": version, "description": "Control an iPad with your Windows keyboard and mouse over USB.",
    "homepage": "https://vergecursor.github.io/Verge/", "license": "MIT",
    "architecture": {"64bit": {"url": f"{base}/{portable.name}", "hash": digest(portable)}},
    "extract_dir": "VergeCursor",
    "shortcuts": [[r"iPad USB\ipad-usb.exe", "Verge Cursor"]],
    "notes": "Install Apple Devices and connect one unlocked iPad. Open Verge Cursor from Start. Quit Verge from its tray before updating."
}
(bucket / "vergecursor.json").write_text(json.dumps(data, indent=4)+"\n", encoding="utf8")
