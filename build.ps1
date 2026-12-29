param([switch]$WithSync, [switch]$Test, [string]$CoreTarget, [string]$SettingsTarget)
$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
function Invoke-Checked {
    param([string]$Program, [string[]]$Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed with code $LASTEXITCODE" }
}
function Build-Component($Manifest, $Target, $Name) {
    $options = @("--locked","--release","--manifest-path",$Manifest,"--target-dir",$Target)
    if ($Test) { Invoke-Checked cargo (@("test") + $options) }
    Invoke-Checked cargo (@("build") + $options)
    if (!(Test-Path "$Target/release/$Name.exe")) { throw "Missing $Name.exe" }
}
try {
    if (!$CoreTarget) { $CoreTarget = "target" }
    if (!$SettingsTarget) { $SettingsTarget = "settings/target" }
    if ($WithSync) {
        Invoke-Checked python @("-c","import sys; sys.exit(0 if sys.version_info[:2] == (3,11) and sys.maxsize > 2**32 else 'Use 64-bit Python 3.11 for sync')")
        Invoke-Checked python @("-m","venv",".venv")
        $py = ".venv/Scripts/python.exe"
        Invoke-Checked $py @("-m","pip","install","-r","requirements.txt")
        if ($Test) {
            Invoke-Checked $py @("-B","-m","unittest")
            Invoke-Checked $py @("-B","-c","import bridge")
        }
    }
    Build-Component Cargo.toml $CoreTarget ipad-usb
    Build-Component settings/Cargo.toml $SettingsTarget ipad-settings
    New-Item -ItemType Directory -Force "iPad USB" | Out-Null
    Copy-Item "$CoreTarget/release/ipad-usb.exe","$SettingsTarget/release/ipad-settings.exe","scripts/startup.ps1" "iPad USB/"
    Write-Host "Ready. Start .\iPad USB\ipad-usb.exe"
} finally { Pop-Location }
