"""Generate a per-user MSI manifest. Build in a clean packaging directory."""

import sys
import uuid
from hashlib import sha256
from pathlib import Path
from xml.etree import ElementTree as xml

pack = Path(sys.argv[1]).resolve()
root = pack / "payload"
app = root / "iPad USB"
app.mkdir(exist_ok=True)
(app / "installed.flag").write_text("First-run setup enabled.\n", encoding="ascii")
license_text = Path("LICENSE").read_text(encoding="ascii")
(pack / "license.rtf").write_text(
    r"{\rtf1\ansi\deff0{\fonttbl{\f0 Segoe UI;}}\f0\fs19 "
    + license_text.replace("\n", "\\par\n")
    + r"\par Dependencies retain their own licenses. See the installed notices.}",
    encoding="ascii",
)
doc = xml.Element(
    "Wix",
    {
        "xmlns": "http://wixtoolset.org/schemas/v4/wxs",
        "xmlns:ui": "http://wixtoolset.org/schemas/v4/wxs/ui",
    },
)


def add(parent, tag, **attrs):
    return xml.SubElement(parent, tag, attrs)


def ident(prefix, name):
    return prefix + sha256(name.encode()).hexdigest()[:24]


pkg = add(
    doc,
    "Package",
    Name="Verge Cursor",
    Manufacturer="jisakai",
    Version="0.1.5",
    Language="1033",
    Scope="perUser",
    UpgradeCode="1B0E7256-C357-4175-AA15-A8DA9FB0A737",
    InstallerVersion="500",
)
add(pkg, "Icon", Id="Verge.ico", SourceFile=str(Path("installer/Verge.ico").resolve()))
add(pkg, "Property", Id="ARPPRODUCTICON", Value="Verge.ico")
add(pkg, "MajorUpgrade", DowngradeErrorMessage="A newer version is already installed.")
add(pkg, "MediaTemplate", EmbedCab="yes", CompressionLevel="medium")
add(pkg, "ui:WixUI", Id="WixUI_Minimal")
add(pkg, "WixVariable", Id="WixUILicenseRtf", Value=str(pack / "license.rtf"))
add(
    pkg,
    "Property",
    Id="WIXUI_EXITDIALOGOPTIONALCHECKBOXTEXT",
    Value="Open Verge Cursor and set up my iPad",
)
add(pkg, "Property", Id="WIXUI_EXITDIALOGOPTIONALCHECKBOX", Value="1")
add(pkg, "Property", Id="WixShellExecTarget", Value="[#Controller]")
add(
    pkg,
    "CustomAction",
    Id="Launch",
    BinaryRef="Wix4UtilCA_X64",
    DllEntry="WixShellExec",
    Impersonate="yes",
    Return="ignore",
)
add(
    add(pkg, "UI"),
    "Publish",
    Dialog="ExitDialog",
    Control="Finish",
    Event="DoAction",
    Value="Launch",
    Condition="WIXUI_EXITDIALOGOPTIONALCHECKBOX = 1 AND NOT Installed",
    Order="1",
)
feature = add(pkg, "Feature", Id="Complete", Title="Verge Cursor", Level="1")
base = add(
    add(pkg, "StandardDirectory", Id="LocalAppDataFolder"),
    "Directory",
    Id="INSTALLFOLDER",
    Name="Verge Cursor",
)


def component(parent, name):
    key = ident("C", name)
    c = add(
        parent,
        "Component",
        Id=key,
        Guid=str(uuid.uuid5(uuid.NAMESPACE_URL, "jisakai/ipad-usb/" + name)),
    )
    add(
        c,
        "RegistryValue",
        Root="HKCU",
        Key=r"Software\jisakai\Verge Cursor",
        Name=key,
        Value="1",
        Type="integer",
        KeyPath="yes",
    )
    add(feature, "ComponentRef", Id=key)
    return c


def tree(path, directory):
    rel = path.relative_to(root).as_posix()
    comp = component(directory, rel)
    add(comp, "RemoveFolder", Id=ident("R", rel), On="uninstall")
    if path == app:
        for name in (
            "ipad.conf",
            "appearance.conf",
            "setup.done",
            "ipad.conf.new",
            "ipad.gain.tmp",
        ):
            add(
                comp,
                "RemoveFile",
                Id=ident("U", name),
                Name=name,
                On="uninstall",
                Property="PREFSCLEAN",
            )
    for entry in sorted(path.iterdir()):
        key = entry.relative_to(root).as_posix()
        if entry.is_dir():
            if (
                entry.name == "__pycache__"
                or key == "runtime/packages/jedi/third_party"
            ):
                continue
            tree(
                entry,
                add(
                    directory,
                    "Directory",
                    Id="APPDIR" if entry == app else ident("D", key),
                    Name=entry.name,
                ),
            )
        else:
            if entry.suffix.lower() in {
                ".pyc",
                ".log",
                ".conf",
                ".tmp",
                ".key",
                ".p12",
                ".plist",
                ".ttf",
                ".done",
            }:
                raise RuntimeError(key)
            add(
                comp,
                "File",
                Id="Controller" if key == "iPad USB/ipad-usb.exe" else ident("F", key),
                Source=str(entry),
            )


tree(root, base)
add(
    pkg,
    "SetProperty",
    Id="PREFSCLEAN",
    Value="[APPDIR]",
    Before="RemoveFiles",
    Sequence="execute",
    Condition='REMOVE="ALL" AND NOT UPGRADINGPRODUCTCODE',
)
menu = add(pkg, "StandardDirectory", Id="ProgramMenuFolder")
short = component(menu, "shortcuts")
add(
    short,
    "Shortcut",
    Id="ControlShortcut",
    Icon="Verge.ico",
    Name="Verge Cursor",
    Target="[#Controller]",
    WorkingDirectory="APPDIR",
    Description="Share your mouse, keyboard and audio with an iPad over USB",
)
xml.ElementTree(doc).write(
    pack / "installer.wxs", encoding="utf-8", xml_declaration=True
)
