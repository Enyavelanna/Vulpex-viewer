<#
.SYNOPSIS
    Builds, signs and publishes a Vulpex release for the in-viewer updater
    (docs/VULPEX_UPDATES.md). Nothing is sent to Forgejo or GitHub.
.DESCRIPTION
    Makes Vulpex-<tag>-windows-x64.zip with scripts/package.ps1, its .sha256 and
    the update policy, signs both with the key from vulpex-release-keygen.ps1
    (scripts/sign-release.ps1 refuses a key the viewer does not trust), and
    copies them to <Dest>/download/<tag>/. It then rewrites <Dest>/releases.json,
    the feed the viewer reads, keeping the other releases. <Dest> is the
    releases folder of the homelab: a local folder, a mapped drive or a UNC path.
    -Stage only prepares everything in -Out, to copy by hand (scp).
    The tag must exist locally (git tag -a v0.1.0 -m "Vulpex 0.1.0") and the
    viewer must be built from it: the version inside the exe has to equal the tag.
.EXAMPLE
    ./scripts/vulpex-publish.ps1 -Tag v0.1.0 -Exe target\release\vulpex.exe -Dest \\homelab\vulpex-releases\vulpex
#>
param(
    [Parameter(Mandatory)][string]$Tag,
    [Parameter(Mandatory)][string]$Exe,
    [string]$KeyFile = (Join-Path $env:USERPROFILE '.vulpex\update-signing.pem'),
    [string]$Dest,
    [string]$Out,
    [string]$Notes = '',
    [switch]$Stage,
    # -Exe was built with the `dlss` feature: its setup script joins the zip (docs/DLSS.md)
    [switch]$Dlss,
    # the same tag built without `dlss`: offered beside the main zip as Vulpex-<tag>-no-dlss-windows-x64.zip
    [string]$PlainExe
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$base = 'https://releases.krssystems.xyz/vulpex'
if ($Tag -notmatch '^v\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$') { throw "Tag '$Tag' is not vMAJOR.MINOR.PATCH[-pre]." }
if (-not $Dest -and -not $Stage) { throw 'Give -Dest (the releases folder) or -Stage.' }
if (-not (Test-Path -LiteralPath $KeyFile)) { throw "No signing key at $KeyFile (run scripts/vulpex-release-keygen.ps1)." }
& git -C $repo rev-parse -q --verify "refs/tags/$Tag" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "Tag $Tag does not exist locally." }

if (-not $Out) { $Out = Join-Path $repo ".scratch\publish\$Tag" }
if (Test-Path -LiteralPath $Out) { Remove-Item -LiteralPath $Out -Recurse -Force }
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path -LiteralPath $Out).Path
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
# One zip per build: the main one keeps the name the updater looks for
# (Vulpex-<tag>-windows-x64.zip); the no-DLSS one carries -no-dlss- in its name.
function New-ReleaseZip([string]$ExeFile, [string]$Name, [bool]$WithDlss) {
    $path = (Resolve-Path -LiteralPath $ExeFile).Path
    $reported = (& $path --version | Out-String).Trim() -replace '^(?:Aurora|Vulpex) Viewer ', ''
    if ($reported -ne $Tag.TrimStart('v')) { throw "$ExeFile says $reported, the tag says $($Tag.TrimStart('v')): build from the tag." }
    $folder = Join-Path $Out $Name
    # the package always holds vulpex.exe, whatever the build file is called (.dist\vulpex-dlss.exe...)
    $named = Join-Path (Join-Path $Out '.exe') $Name
    New-Item -ItemType Directory -Force -Path $named | Out-Null
    Copy-Item -LiteralPath $path -Destination (Join-Path $named 'vulpex.exe')
    & (Join-Path $PSScriptRoot 'package.ps1') -Exe (Join-Path $named 'vulpex.exe') -Out $folder -Source $repo -Dlss:$WithDlss
    Get-ChildItem -LiteralPath (Split-Path -Parent $path) -Filter 'vcruntime140*.dll' -File -ErrorAction SilentlyContinue | Copy-Item -Destination $folder
    $zip = Join-Path $Out "$Name.zip"
    # entry names with '/': the updater refuses a backslash (CreateFromDirectory writes them on 5.1)
    $prefix = [IO.Path]::GetFullPath($folder).TrimEnd('\') + '\'
    $archive = [IO.Compression.ZipFile]::Open($zip, [IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($file in Get-ChildItem -LiteralPath $folder -Recurse -File) {
            $relative = $file.FullName.Substring($prefix.Length).Replace('\', '/')
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $file.FullName, "$Name/$relative", [IO.Compression.CompressionLevel]::Optimal)
        }
    } finally { $archive.Dispose() }
    Remove-Item -LiteralPath $folder, (Join-Path $Out '.exe') -Recurse -Force -ErrorAction SilentlyContinue
    $sum = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText("$zip.sha256", "$sum  $Name.zip`n", (New-Object Text.UTF8Encoding $false))
    return $zip
}
$zips = @(New-ReleaseZip $Exe "Vulpex-$Tag-windows-x64" $Dlss.IsPresent)
if ($PlainExe) { $zips += New-ReleaseZip $PlainExe "Vulpex-$Tag-no-dlss-windows-x64" $false }
$hash = (Get-FileHash -LiteralPath $zips[0] -Algorithm SHA256).Hash.ToLowerInvariant()
Push-Location $repo
try { & (Join-Path $PSScriptRoot 'write-update-policy.ps1') -Tag $Tag -Out (Join-Path $Out 'aurora-update-policy.json') } finally { Pop-Location }
& (Join-Path $PSScriptRoot 'sign-release.ps1') -Files (@($zips | ForEach-Object { "$_.sha256" }) + (Join-Path $Out 'aurora-update-policy.json')) -KeyFile $KeyFile

$files = Get-ChildItem -LiteralPath $Out -File
$assets = @($files | ForEach-Object { [ordered]@{ name = $_.Name; size = [int64]$_.Length; browser_download_url = "$base/download/$Tag/$($_.Name)" } })
$entry = [ordered]@{ tag_name = $Tag; draft = $false; prerelease = ($Tag -match '-'); body = $Notes; html_url = "$base/"; assets = $assets }

if ($Stage) {
    $entry | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $Out 'release-entry.json') -Encoding UTF8
    Write-Output "Staged in $Out. Copy the files to <releases>/download/$Tag/ and merge release-entry.json into releases.json."
    return
}
$target = Join-Path $Dest "download\$Tag"
New-Item -ItemType Directory -Force -Path $target | Out-Null
Copy-Item -LiteralPath $files.FullName -Destination $target -Force
# the feed last: the viewer sees a release only once its files are all there
$feed = Join-Path $Dest 'releases.json'
$list = @()
if (Test-Path -LiteralPath $feed) { $list = @((Get-Content -LiteralPath $feed -Raw | ConvertFrom-Json) | Where-Object { $_.tag_name -ne $Tag }) }
$list = @($entry) + $list
$json = ConvertTo-Json -InputObject @($list) -Depth 6
$tmp = "$feed.new"
[IO.File]::WriteAllText($tmp, $json, (New-Object Text.UTF8Encoding $false))
Move-Item -LiteralPath $tmp -Destination $feed -Force
Write-Output "Published $Tag to $Dest (sha256 $hash)."
