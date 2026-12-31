#Requires -Version 7.2
# Run only on manifests produced by winget.ps1 in the same job.
[CmdletBinding()]
param([Parameter(Mandatory)][ValidatePattern('^v[0-9]+\.[0-9]+\.[0-9]+$')][string]$Tag)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -and !$env:GH_TOKEN) { throw 'WINGET_TOKEN is missing.' }
function Invoke-GitHub([string]$Endpoint, $Body = $null) {
    if ($null -eq $Body) {
        $response = gh api $Endpoint
    } else {
        $response = $Body | ConvertTo-Json -Depth 8 -Compress | gh api $Endpoint --method POST --input -
    }
    if ($LASTEXITCODE) { throw "GitHub request failed for $Endpoint" }
    return $response | ConvertFrom-Json
}
$version = $Tag.Substring(1)
$id = 'Jisakai.VergeCursor'
$branch = "vergecursor-$version"
$fork = 'repos/Jisakai/winget-pkgs'
$upstream = 'repos/microsoft/winget-pkgs'
$path = 'manifests/j/Jisakai/VergeCursor'
$out = Join-Path $PSScriptRoot "../target/winget/$version"
$title = "Update: $id to $version"
if ((Invoke-GitHub 'user').login -ne 'Jisakai') { throw 'Expected the owner of Jisakai/winget-pkgs.' }
$base = Invoke-GitHub "$upstream/commits/master"
$current = (Invoke-GitHub "$upstream/contents/$path").name
if ($current | Where-Object { $_ -match '^\d+\.\d+\.\d+$' -and [version]$_ -ge [version]$version }) { return }
$prs = Invoke-GitHub "$upstream/pulls?state=all&head=Jisakai:$branch"
if ($prs) { Write-Host 'Already submitted.'; return }

# Build a single commit on upstream master without checking out the massive fork.
$entries = foreach ($file in @("$id.yaml","$id.installer.yaml","$id.locale.en-US.yaml")) {
    $contents = [IO.File]::ReadAllText((Join-Path $out $file)).Replace("`r",'')
    if (!$contents.Contains("PackageVersion: $version`n")) { throw "Unexpected version in $file." }
    @{ path="$path/$version/$file"; mode='100644'; type='blob'; content=$contents }
}
$refs = Invoke-GitHub "$fork/git/matching-refs/heads/$branch"
$existing = $refs | Where-Object ref -eq "refs/heads/$branch"
if ($existing) {
    # Recover a PR failure only if the branch still has exactly our three files.
    $head = Invoke-GitHub "$fork/git/commits/$($existing.object.sha)"
    if ($head.parents.Count -ne 1) { throw 'Unexpected branch history.' }
    $parent = Invoke-GitHub "$upstream/git/commits/$($head.parents[0].sha)"
    $tree = Invoke-GitHub "$fork/git/trees" @{base_tree=$parent.tree.sha;tree=$entries}
    if ($tree.sha -ne $head.tree.sha) { throw 'Existing branch differs. Review it manually.' }
} else {
    $tree = Invoke-GitHub "$fork/git/trees" @{base_tree=$base.commit.tree.sha;tree=$entries}
    $commit = Invoke-GitHub "$fork/git/commits" @{message=$title;tree=$tree.sha;parents=@($base.sha)}
    $null = Invoke-GitHub "$fork/git/refs" @{ref="refs/heads/$branch";sha=$commit.sha}
}
$body = "Updates the per-user Windows x64 MSI for [Verge Cursor $version](https://github.com/VergeCursor/Verge/releases/tag/$Tag). The MSI identity, product version and SHA-256 were checked against the release. No other packages are changed."
$pr = Invoke-GitHub "$upstream/pulls" @{title=$title;body=$body;head="Jisakai:$branch";base='master'}
Write-Host $pr.html_url
if ($env:GITHUB_STEP_SUMMARY) { Add-Content $env:GITHUB_STEP_SUMMARY "WinGet submission $($pr.html_url)" }
