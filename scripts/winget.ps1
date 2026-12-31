#Requires -Version 7.2
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^v[0-9]+\.[0-9]+\.[0-9]+$')][string]$Tag,
    [string]$Assets,
    [switch]$Recheck
)
$ErrorActionPreference = 'Stop'
$version = $Tag.Substring(1)
$id = 'Jisakai.VergeCursor'
$repo = 'VergeCursor/Verge'
$upstream = 'microsoft/winget-pkgs'

$path = 'manifests/j/Jisakai/VergeCursor'
$branch = "vergecursor-$version"
$out = Join-Path $PSScriptRoot "../target/winget/$version"
$msiName = 'VergeCursor-Setup.msi'

function Read-Public([string]$Endpoint) {
    $result = gh api $Endpoint
    if ($LASTEXITCODE) { throw "GitHub metadata request failed for $Endpoint" }
    $result | ConvertFrom-Json -NoEnumerate
}
function Write-Status([string]$Message) {
    Write-Host $Message
    if ($env:GITHUB_STEP_SUMMARY) { Add-Content $env:GITHUB_STEP_SUMMARY $Message }
}

$release = Read-Public "repos/$repo/releases/tags/$Tag"
if ($release.draft -or !$release.published_at -or $release.tag_name -cne $Tag) {
    throw "Expected a published Verge release for $Tag."
}
$base = Read-Public "repos/$upstream/commits/master"
$root = "repos/$upstream/contents/$path"
$versions = (Read-Public "${root}?ref=$($base.sha)").name |
    Where-Object { $_ -match '^\d+\.\d+\.\d+$' } |
    ForEach-Object { [version]$_ } | Sort-Object -Descending
$previous = $versions | Select-Object -First 1
if (!$previous) { throw 'Could not find the previous WinGet manifest.' }
if ([version]$version -le $previous) {
    Write-Status "WinGet already has $previous. Skipping $version."
    return
}
$prior = Read-Public "repos/$upstream/pulls?state=all&head=Jisakai:$branch"
if ($prior.Count -and !$Recheck) {
    Write-Status "An update was already submitted. See $($prior[0].html_url)"
    return
}
$query = [uri]::EscapeDataString("repo:$upstream is:pr is:open in:title $id $version")
$pending = Read-Public "search/issues?q=$query"
if ($pending.incomplete_results) { throw 'Could not complete the duplicate check.' }
if ($pending.total_count -and !$Recheck) {
    Write-Status "An update is pending. See $($pending.items[0].html_url)"
    return
}

$files = @("$id.yaml","$id.installer.yaml","$id.locale.en-US.yaml")

if (!$Assets) {
    $Assets = Join-Path $out '../downloads'
    New-Item -ItemType Directory -Force $Assets | Out-Null
} elseif ($env:GITHUB_ACTIONS) { throw 'CI must download public assets.' }
foreach ($name in @($msiName,'SHA256SUMS.txt')) {
    $asset = @($release.assets | Where-Object name -CEQ $name)
    $url = "https://github.com/$repo/releases/download/$Tag/$name"
    if ($asset.Count -ne 1 -or $asset[0].browser_download_url -cne $url) {
        throw "Missing or unexpected $name release asset."
    }
    $local = Join-Path $Assets $name
    if (!$PSBoundParameters.ContainsKey('Assets')) {
        Invoke-WebRequest $url -OutFile $local -MaximumRetryCount 2
    }
    $digest = (Get-FileHash -LiteralPath $local -Algorithm SHA256).Hash
    if ("sha256:$digest" -ne $asset[0].digest) { throw "GitHub digest mismatch for $name." }
    if ($name -eq $msiName) { $sha = $digest; $installer = $local }
}
$hashes = @(Get-Content $local | Where-Object { $_ -match '\s+\*?VergeCursor-Setup\.msi$' })
if ($hashes.Count -ne 1 -or $hashes[0] -notmatch "^$sha\s+\*?VergeCursor-Setup\.msi$") {
    throw 'MSI does not match SHA256SUMS.txt.'
}
# Query the Property table read-only. Never run the installer.
$engine = New-Object -ComObject WindowsInstaller.Installer
$db = $engine.OpenDatabase((Resolve-Path $installer).Path,0)
$view = $db.OpenView('SELECT Property, Value FROM Property')
$view.Execute()
$props = @{}
while ($row = $view.Fetch()) { $props[$row.StringData(1)] = $row.StringData(2) }
if ($props.ProductVersion -ne $version -or $props.ProductName -ne 'Verge Cursor' -or
    $props.Manufacturer -ne 'jisakai' -or $props.UpgradeCode -ne '{1B0E7256-C357-4175-AA15-A8DA9FB0A737}' -or
    $props.ProductCode -notmatch '^\{[0-9A-F-]{36}\}$' -or $db.SummaryInformation(0).Property(7) -notlike 'x64;*') {
    throw 'Unexpected MSI identity, architecture or version.'
}
$list = Read-Public "$root/${previous}?ref=$($base.sha)"
if (Compare-Object $files $list.name) { throw 'Upstream manifest layout changed. Review before updating.' }
New-Item -ItemType Directory -Force $out | Out-Null
foreach ($file in $files) {
    $entry = Read-Public "$root/$previous/${file}?ref=$($base.sha)"
    $yaml = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($entry.content)).Replace("`r",'')
    if (!$yaml.Contains("PackageVersion: $previous`n")) { throw "Version missing from $file." }
    $yaml = $yaml.Replace("PackageVersion: $previous`n","PackageVersion: $version`n").Replace("/v$previous","/$Tag")
    if ($file -eq "$id.installer.yaml") {
        if (!$yaml.Contains("InstallerUrl: https://github.com/$repo/releases/download/$Tag/$msiName`n") -or
            [regex]::Matches($yaml,'InstallerUrl:').Count -ne 1 -or
            $yaml -notmatch "(?m)^ProductCode: '\{[0-9A-F-]{36}\}'$" -or
            $yaml -notmatch '(?m)^  InstallerSha256: [A-F0-9]{64}$') { throw 'Unexpected installer manifest.' }
        $yaml = $yaml -replace '(?m)^ProductCode: .*$',"ProductCode: '$($props.ProductCode)'"
        $yaml = $yaml -replace '(?m)^  InstallerSha256: .*$',"  InstallerSha256: $sha"
    }
    [IO.File]::WriteAllText((Join-Path $out $file),$yaml)
}
if (Get-Command winget.exe -ErrorAction SilentlyContinue) {
    $validation = winget.exe validate --manifest $out
    $validation | ForEach-Object { Write-Host $_ }
    # Older runner clients warn on the upstream schema header. The following
    # CI step checks each document using Microsoft's exact 1.28 schemas.
    $warnings = @($validation -match 'Manifest Warning:')
    if ($env:GITHUB_ACTIONS -and $LASTEXITCODE -eq 0x8A150028 -and $warnings.Count -gt 0 -and
        !($warnings -notmatch 'Manifest Warning: The schema header URL does not match the expected pattern')) {
        $global:LASTEXITCODE = 0
    } elseif ($LASTEXITCODE) { throw "WinGet validation failed ($LASTEXITCODE)." }
}
Write-Status "Prepared $id $version from $previous. MSI SHA256 $sha"
if ($env:GITHUB_OUTPUT) { Add-Content $env:GITHUB_OUTPUT "prepared=true" }
