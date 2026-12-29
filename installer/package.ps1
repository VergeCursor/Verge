# Build in a clean checkout. Only named artifacts enter the staging directory.
$ErrorActionPreference = "Stop"
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    function Invoke-PackTool {
        param([string]$Tool, [string[]]$Options)
        & $Tool @Options
        if ($LASTEXITCODE -ne 0) { throw "$Tool failed with code $LASTEXITCODE" }
    }
    $work = Join-Path "target" ("package-" + [guid]::NewGuid().ToString("N"))
    $stage = Join-Path $work "payload"
    $tools = "target/pack/tools"
    $wix = Join-Path $tools "wix.exe"
    if (!(Test-Path $wix)) {
        Invoke-PackTool dotnet @("tool","install","wix","--version","4.0.6","--tool-path",$tools)
    }
    foreach ($ext in "WixToolset.UI.wixext","WixToolset.Util.wixext") {
        if (!(Test-Path ".wix/extensions/$ext/4.0.6")) {
            Invoke-PackTool $wix @("extension","add","$ext/4.0.6")
        }
    }
    $flags = @("--remap-path-prefix=$env:USERPROFILE=/builder","--remap-path-prefix=$PWD=/project")
    if ($env:CARGO_HOME) { $flags += "--remap-path-prefix=$env:CARGO_HOME=/cargo" }
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    ./build.ps1 -Test -WithSync -CoreTarget "$work/rust" -SettingsTarget "$work/rust"
    $python = ".venv/Scripts/python.exe"
    New-Item -ItemType Directory -Path "$stage/iPad USB" -Force | Out-Null
    Copy-Item "iPad USB/ipad-usb.exe","iPad USB/ipad-settings.exe" "$stage/iPad USB/"
    Copy-Item bridge.py,volume.py,ipad_usb.py,prepare_ipad.py,LICENSE,SECURITY.md "$stage/"
    foreach ($step in "runtime","notices") {
        Invoke-PackTool $python @("-B","installer/$step.py",$stage)
    }
    Invoke-PackTool $python @("-B","installer/manifest.py",$work)
    Invoke-PackTool "$stage/runtime/python.exe" @("-B","-c","import bridge, prepare_ipad; from pymobiledevice3.remote.core_device.aac_eld import LibavAACELDDecoder; LibavAACELDDecoder()")
    $output = "$work/VergeCursor-Setup.msi"
    Invoke-PackTool $wix @("build","$work/installer.wxs","-arch","x64","-ext","WixToolset.UI.wixext","-ext","WixToolset.Util.wixext","-intermediateFolder","$work/obj","-o",$output)
    Get-FileHash $output
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
    Pop-Location
}
