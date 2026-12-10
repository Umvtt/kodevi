#Requires -Version 7
<#
.SYNOPSIS
    Packs a built kodevi.exe into Velopack's installer and update packages.

.DESCRIPTION
    Produces, in -OutDir:
      Kodevi-win-Setup.exe      the installer students download (the only
                                file meant for people; no portable build)
      Kodevi-<v>-full.nupkg     the full update package
      Kodevi-<v>-delta.nupkg    a small update from the previous version,
                                when the previous package is in -OutDir
      releases.win.json         the update feed Kodevi reads

    Needs `vpk` (dotnet tool install -g vpk --version 1.2.161), the same
    version as the `velopack` crate in Cargo.toml.

.EXAMPLE
    ./packaging/pack.ps1 -Version 0.1.0 -Exe target/release/kodevi.exe -OutDir Releases
#>
param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$OutDir,
    [string]$ReleaseNotes
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$stage = Join-Path ([IO.Path]::GetTempPath()) "kodevi-pack-$Version"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $stage | Out-Null
New-Item -ItemType Directory -Path $OutDir -Force | Out-Null

# Only the program and its licenses: Kodevi needs no other files.
Copy-Item $Exe (Join-Path $stage 'kodevi.exe')
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE.txt')
Copy-Item (Join-Path $root 'THIRD_PARTY_NOTICES.md') $stage

$vpkArgs = @(
    'pack',
    '--packId', 'Kodevi',
    '--packVersion', $Version,
    '--packDir', $stage,
    '--mainExe', 'kodevi.exe',
    '--packTitle', 'Kodevi',
    '--packAuthors', 'Kodevi',
    '--icon', (Join-Path $root 'assets/logo/kodevi.ico'),
    '--splashImage', (Join-Path $root 'assets/logo/kodevi-256.png'),
    '--outputDir', $OutDir,
    '--noPortable'
)
if ($ReleaseNotes) {
    $vpkArgs += @('--releaseNotes', $ReleaseNotes)
}

& vpk @vpkArgs
if ($LASTEXITCODE -ne 0) {
    throw "vpk pack failed with exit code $LASTEXITCODE"
}
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
Get-ChildItem $OutDir | Format-Table Name, Length
