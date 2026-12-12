#Requires -Version 7
<#
.SYNOPSIS
    Downloads the pinned Python, checks it, trims it and puts it in -OutDir.

.DESCRIPTION
    The result is the `python` folder that ships next to kodevi.exe:
    python.exe, the standard library with tkinter and turtle, Tcl/Tk, and
    the license texts in `licenses`. Pip, IDLE, ensurepip, venv, C headers,
    import libraries, CPython's own test modules and the Tk demos are left
    out: students cannot use them here, and they would only make the
    installer bigger. The precompiled .pyc files stay, so a program starts
    faster on a weak PC.

    The download is checked against the SHA-256 in python.psd1; a different
    file stops the build.

.EXAMPLE
    ./runtime/fetch-python.ps1 -OutDir stage/python
#>
param(
    [Parameter(Mandatory)][string]$OutDir,
    # Reuse a download from an earlier run (it is still checked).
    [string]$CacheDir = (Join-Path ([IO.Path]::GetTempPath()) 'kodevi-python')
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$pin = Import-PowerShellDataFile (Join-Path $PSScriptRoot 'python.psd1')
New-Item -ItemType Directory -Path $CacheDir -Force | Out-Null
$archive = Join-Path $CacheDir $pin.File
$url = "https://github.com/astral-sh/python-build-standalone/releases/download/$($pin.Build)/" +
    [Uri]::EscapeDataString($pin.File)

if (-not (Test-Path $archive)) {
    Write-Host "Downloading $url"
    Invoke-WebRequest -Uri $url -OutFile $archive -MaximumRetryCount 4 -RetryIntervalSec 5
}
$actual = (Get-FileHash $archive -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -ne $pin.Sha256) {
    Remove-Item $archive -Force
    throw "Python download has SHA-256 $actual, expected $($pin.Sha256). Not using it."
}

$unpack = Join-Path $CacheDir "unpack-$($pin.Build)"
Remove-Item $unpack -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $unpack | Out-Null
tar -xzf $archive -C $unpack
if ($LASTEXITCODE -ne 0) { throw "tar failed with exit code $LASTEXITCODE" }
$python = Join-Path $unpack 'python'

$remove = @(
    'Lib/site-packages/*', 'Lib/ensurepip', 'Lib/idlelib', 'Lib/venv',
    'Scripts', 'include', 'libs', 'tcl/tk9.0/demos',
    'DLLs/_test*.pyd', 'DLLs/xxlimited*.pyd', 'DLLs/_ctypes_test.pyd'
)
foreach ($pattern in $remove) {
    Get-Item (Join-Path $python $pattern) -ErrorAction SilentlyContinue |
        Remove-Item -Recurse -Force
}

$licenses = Join-Path $python 'licenses'
New-Item -ItemType Directory -Path $licenses -Force | Out-Null
Copy-Item (Join-Path $PSScriptRoot 'licenses/*') $licenses

Remove-Item $OutDir -Recurse -Force -ErrorAction SilentlyContinue
$parent = Split-Path $OutDir -Parent
if ($parent) { New-Item -ItemType Directory -Path $parent -Force | Out-Null }
# Copy, not move: the cache may be on another drive than -OutDir.
Copy-Item $python $OutDir -Recurse
Remove-Item $unpack -Recurse -Force

$exe = Join-Path $OutDir 'python.exe'
$version = & $exe -I -c "import sys; print('%d.%d.%d' % sys.version_info[:3])"
if ($version -ne $pin.Version) { throw "Bundled Python says $version, expected $($pin.Version)" }
$size = (Get-ChildItem $OutDir -Recurse -File | Measure-Object Length -Sum).Sum / 1MB
Write-Host ("Python {0} ready in {1} ({2:N1} MB)" -f $version, $OutDir, $size)
