#Requires -Version 7
<#
.SYNOPSIS
    Packs a built kodevi.exe into Velopack's installer and update packages.

.DESCRIPTION
    Produces, in -OutDir:
      Kodevi-win-Setup.exe      the installer students download
      Kodevi-win-Portable.zip   runs without installing (also updates itself)
      Kodevi-<v>-full.nupkg     the full update package
      Kodevi-<v>-delta.nupkg    a small update from the previous version,
                                when the previous package is in -OutDir
      releases.win.json         the update feed Kodevi reads

    Needs `vpk` (dotnet tool install -g vpk --version 1.2.161), the same
    version as the `velopack` crate in Cargo.toml.

.EXAMPLE
    ./packaging/pack.ps1 -Version 0.1.0 -Exe target/release/kodevi.exe -OutDir Releases -RustLicenses target/licenses/rust.html
#>
param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$OutDir,
    [string]$ReleaseNotes,
    # The trimmed Python from runtime/fetch-python.ps1; shipped as `python`.
    [string]$Python,
    # The full license texts of the Rust libraries, made by `cargo about`
    # (about.toml); shipped as licenses/rust.html.
    [string]$RustLicenses
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$stage = Join-Path ([IO.Path]::GetTempPath()) "kodevi-pack-$Version"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $stage | Out-Null
New-Item -ItemType Directory -Path $OutDir -Force | Out-Null

# The program, its licenses and the Python that runs students' code.
Copy-Item $Exe (Join-Path $stage 'kodevi.exe')
if ($Python) {
    if (-not (Test-Path (Join-Path $Python 'python.exe'))) { throw "No python.exe in $Python" }
    Copy-Item $Python (Join-Path $stage 'python') -Recurse
}
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE.txt')
Copy-Item (Join-Path $root 'THIRD_PARTY_NOTICES.md') $stage
Copy-Item (Join-Path $root 'THIRD_PARTY_RUST.md') $stage
# The license texts of the fonts and icons built into kodevi.exe.
$licenses = Join-Path $stage 'licenses'
New-Item -ItemType Directory -Path $licenses | Out-Null
Copy-Item (Join-Path $root 'assets/fonts/OFL-IBMPlexSans.txt') $licenses
Copy-Item (Join-Path $root 'assets/fonts/OFL-JetBrainsMono.txt') $licenses
Copy-Item (Join-Path $root 'assets/icons/LICENSE-lucide.txt') $licenses
if ($RustLicenses) {
    if (-not (Test-Path $RustLicenses -PathType Leaf)) {
        throw "Rust license page not found: $RustLicenses (make it with cargo about first)"
    }
    Copy-Item $RustLicenses (Join-Path $licenses 'rust.html')
}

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
    '--outputDir', $OutDir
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
