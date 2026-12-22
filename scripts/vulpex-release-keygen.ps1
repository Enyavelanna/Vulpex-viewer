<#
.SYNOPSIS
    Makes Vulpex's update-signing key on this PC (docs/VULPEX_UPDATES.md).
.DESCRIPTION
    Creates an Ed25519 private key OUTSIDE the repository (default
    %USERPROFILE%\.vulpex\update-signing.pem, readable by this account only),
    then replaces RELEASE_KEYS in crates/aurora-updater/src/signature.rs with its
    public half, so that Vulpex trusts its own releases and nothing else.
    The private key is never printed. Back it up offline: lose it and every
    installed Vulpex needs a manual reinstall; leak it and anyone can push an
    update. Run it yourself, from a task worktree, then commit the one-line
    signature.rs change.
#>
param(
    [string]$KeyFile = (Join-Path $env:USERPROFILE '.vulpex\update-signing.pem'),
    [switch]$Force
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$source = Join-Path $repo 'crates/aurora-updater/src/signature.rs'
if ((Test-Path -LiteralPath $KeyFile) -and -not $Force) { throw "$KeyFile exists: it is kept. Use -Force only to replace a key on purpose." }

$openssl = (Get-Command openssl -ErrorAction SilentlyContinue).Source
if (-not $openssl) {
    $git = Split-Path (Split-Path (Get-Command git).Source)
    $openssl = @('mingw64\bin\openssl.exe', 'usr\bin\openssl.exe') | ForEach-Object { Join-Path $git $_ } | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}
if (-not $openssl) { throw 'openssl not found (it comes with Git for Windows).' }

New-Item -ItemType Directory -Force -Path (Split-Path -Parent $KeyFile) | Out-Null
& $openssl genpkey -algorithm ed25519 -out $KeyFile
if ($LASTEXITCODE -ne 0) { throw 'openssl genpkey failed.' }
# this account only
& icacls $KeyFile /inheritance:r /grant:r "$($env:USERNAME):(R,W)" | Out-Null
$der = "$KeyFile.der"
& $openssl pkey -in $KeyFile -pubout -outform DER -out $der
if ($LASTEXITCODE -ne 0) { throw 'openssl pkey failed.' }
$bytes = [IO.File]::ReadAllBytes($der)
Remove-Item -LiteralPath $der
if ($bytes.Length -ne 44) { throw 'Not an Ed25519 key.' }
$public = -join ($bytes[12..43] | ForEach-Object { $_.ToString('x2') })

$text = [IO.File]::ReadAllText($source)
$nl = if ($text.Contains("`r`n")) { "`r`n" } else { "`n" }
$block = "// release-keys-begin$nl    // Vulpex update key, $(Get-Date -Format 'yyyy-MM-dd')$nl    `"$public`",$nl    // release-keys-end"
$new = [regex]::Replace($text, '(?s)// release-keys-begin.*?// release-keys-end', $block.Replace('$', '$$'))
if ($new -eq $text) { throw 'RELEASE_KEYS block not found in signature.rs.' }
[IO.File]::WriteAllText($source, $new, (New-Object Text.UTF8Encoding $false))
Write-Output "Private key: $KeyFile (keep a copy offline; never commit it)"
Write-Output "Public key:  $public (written to RELEASE_KEYS)"
