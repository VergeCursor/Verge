# Windows installer

The installer targets x64 Windows. It registers one per-user installation in Windows Installed apps and creates a Start menu shortcut. A new installation opens the guide before input forwarding starts. Choosing Open settings skips the remaining instructions. The setup guide can always be reopened in App settings.

## Building

Use a clean checkout with the Rust dependencies in the main README, PowerShell, a .NET SDK with an appropriate runtime for WiX 4, and 64-bit CPython 3.11. Quit any controller launched from this checkout. Do not reuse a personal Python environment. Packaging includes installed packages from the project virtual environment.

Run `./installer/package.ps1` from the source root. This installs WiX 4.0.6 tools locally, uses the project build script with tests, and stages files under a unique target subfolder. The build verifies the embedded Python 3.11.9 archive against its pinned SHA-256 digest. It prints the MSI path and hash. Use a fresh checkout for every release candidate. Review new dependency versions and security updates before releasing.

To prepare a portable build, run `python installer/portable.py "$verify/LocalApp/Verge Cursor" target/VergeCursor-Portable-x64.zip` after the extraction check below. The ZIP includes the verified payload, a launcher and a short readme. Run `./.venv/Scripts/python.exe installer/sources.py` in the release environment to collect the helper source archives. Review SOURCES.txt against the actual installed versions before publishing.

The installer only needs the MSI. Do not distribute the WiX symbols, build directory, virtual environment or development configuration. Never include pairing records, developer images, private fonts or diagnostic files.

## What goes where

- The app runs from `%LOCALAPPDATA%\Verge Cursor\iPad USB`.
- The parent folder contains the Python scripts, notices and the embedded runtime. The runtime is private to this app.
- The MSI tracks the installed files and shortcut. On full removal its cleanup rules target only the known local configuration and setup marker names. The installer leaves unrelated files alone. A major upgrade should preserve preferences.
- The Windows user controls trust, Apple Devices, Developer Mode and developer image downloads separately. Normal uninstall does not change them.

## Release checks

1. Inspect the MSI tables and perform an administrative extraction into a new temporary directory. Check that the two executables match the staged builds. Run the embedded interpreter with `-B` to import bridge and prepare_ipad and initialize LibavAACELDDecoder. Confirm that licensing files are present and paths contain no developer profile names.
2. In a disposable Windows profile without Python or Rust, double-click the MSI, leave launch selected and test first start without Apple Devices. Check the Apple Devices link and the missing-cable prompt. Verify that input stays local until the user leaves setup.
3. Test a trusted device and one requiring setup on hardware you control. Confirm the helper does not download an image on Show Developer Mode. Test offline recovery, unplugging, an existing image and a second device. Never publish live logs or pairing details.
4. Choose new preferences. Quit from the tray, upgrade from an earlier version and check settings. Uninstall from Installed apps. Check the shortcut, user install folder, registry entry and preferences. Confirm unrelated files and Apple software remain. Repeat an install with the launch checkbox off.
5. Before publishing, increment the package version in both Cargo manifests, both lockfiles and installer authoring. Keep UpgradeCode stable. Review redistribution obligations, provide corresponding source as applicable, sign the MSI, verify its signature, and publish a checksum of the signed artifact.

## Check the extracted package

In a fresh build directory, keep the staged payload alongside the MSI. From the source root with Python 3.11, set `$work` to the directory containing the MSI, then run the commands below. Administrative extraction expands the installer without registering the app.

```powershell
$msi = (Get-Item "$work/*.msi").FullName
$verify = Join-Path (Resolve-Path $work) "extract"
$p = Start-Process -FilePath msiexec.exe -ArgumentList "/a `"$msi`" /qn TARGETDIR=`"$verify`"" -Wait -PassThru -WindowStyle Hidden
if ($p.ExitCode) { throw "MSI extraction failed" }
python installer/verify.py "$msi" "$work/payload" "$verify/LocalApp/Verge Cursor"
```

## Dependency review

Project-authored code is MIT licensed. The combined package includes separately licensed components. The pinned pymobiledevice3 package declares GPL-3.0-or-later. Also review PyAV and the codecs in its FFmpeg build, the embedded Python runtime, and all Rust and Python notices. Bundled metadata and license texts are an inventory, not a completed redistribution review. Label unsigned previews clearly and publish checksums with the release.
