param(
    [switch]$WithSync,
    [switch]$Test,
    [string]$CoreTarget,
    [string]$SettingsTarget,
    [ValidateSet("Controller", "Settings", "Python", "All")]
    [string]$TestOnly
)
$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
function Invoke-Checked {
    param([string]$Program, [string[]]$Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed with code $LASTEXITCODE" }
}
function Build-Component($Manifest, $Target, $Name) {
    $options = @("--locked","--release","--manifest-path",$Manifest,"--target-dir",$Target)
    if ($Test -or $TestOnly) { Invoke-Checked cargo (@("test") + $options) }
    if ($TestOnly) { return }
    Invoke-Checked cargo (@("build") + $options)
    if (!(Test-Path "$Target/release/$Name.exe")) { throw "Missing $Name.exe" }
}
try {
    if (!$CoreTarget) { $CoreTarget = "target" }
    if (!$SettingsTarget) { $SettingsTarget = "settings/target" }
    # Tests never need to replace the installed or running executables.
    if ($TestOnly -and ($Test -or $WithSync)) {
        throw "Use -TestOnly on its own. Choose All to include Python."
    }
    if ($WithSync -or $TestOnly -in @("Python", "All")) {
        $py = ".venv/Scripts/python.exe"
        if (!(Test-Path $py)) {
            Invoke-Checked python @("-c","import sys; sys.exit(0 if sys.version_info[:2] == (3,11) and sys.maxsize > 2**32 else 'Use 64-bit Python 3.11 for sync')")
            Invoke-Checked python @("-m","venv",".venv")
        }
        Invoke-Checked $py @("-c","import sys; sys.exit(0 if sys.version_info[:2] == (3,11) and sys.maxsize > 2**32 else 'Use a 64-bit Python 3.11 virtual environment')")
        Invoke-Checked $py @("-m","pip","install","-r","requirements.txt")
        if ($Test -or $TestOnly) {
            Invoke-Checked $py @("-B","-m","unittest")
            Invoke-Checked $py @("-B","-c","import bridge")
        }
    }
    if (!$TestOnly -or $TestOnly -in @("Controller", "All")) {
        Build-Component Cargo.toml $CoreTarget ipad-usb
    }
    if (!$TestOnly -or $TestOnly -in @("Settings", "All")) {
        Build-Component settings/Cargo.toml $SettingsTarget ipad-settings
    }
    if ($TestOnly) { return }
    New-Item -ItemType Directory -Force "iPad USB" | Out-Null
    Copy-Item "$CoreTarget/release/ipad-usb.exe","$SettingsTarget/release/ipad-settings.exe","scripts/startup.ps1" "iPad USB/"
    Write-Host "Ready. Start .\iPad USB\ipad-usb.exe"
} finally { Pop-Location }
