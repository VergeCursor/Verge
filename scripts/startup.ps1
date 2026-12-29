param([Parameter(Mandatory)][ValidateSet("enable","disable")] [string]$Mode)
$ErrorActionPreference = "Stop"
$exe = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "ipad-usb.exe")).Path
$path = Join-Path ([Environment]::GetFolderPath("Startup")) "Verge Cursor.lnk"
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut($path)
if ((Test-Path -LiteralPath $path) -and $link.TargetPath -ne $exe) {
    throw "A different shortcut already uses that name."
}
if ($Mode -eq "enable") {
    $link.TargetPath = $exe
    $link.WorkingDirectory = $PSScriptRoot
    $link.WindowStyle = 7
    $link.Save()
} elseif (Test-Path -LiteralPath $path) {
    Remove-Item -LiteralPath $path
}
