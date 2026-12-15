#Requires -Version 7
<#
.SYNOPSIS
    End-to-end test of the installer and the auto-update. Runs in CI on
    Windows; it installs Kodevi for the current user, so do not run it on a
    computer where Kodevi is installed for real.

.DESCRIPTION
     1. Builds and packs the current version (A) and installs it silently.
     2. Failure paths: an unreachable server and the real, public feed must
        both end quietly with a known exit code, never a crash or a hang.
     3. Builds and packs the next patch version (B) into the same folder.
     4. Starts the installed A *window* with that folder as its update feed.
        It must download B in the background; closing the window (like the
        student clicking X) must apply B.
     5. B must report itself as installed and up to date.
     6. Uninstalls Kodevi.

    The Setup.exe and Portable.zip of version A are copied to
    target/e2e/artifacts for CI to upload.
#>

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$work = Join-Path $root 'target/e2e'
$releases = Join-Path $work 'Releases'
$artifacts = Join-Path $work 'artifacts'
$install = Join-Path $env:LOCALAPPDATA 'Kodevi'
$exe = Join-Path $install 'current/kodevi.exe'
$cargoToml = Join-Path $root 'Cargo.toml'

# Exit codes of `kodevi --guncelle` (crates/kodevi-app/src/cli.rs).
$UP_TO_DATE = 3
$FAILED = 5

function Write-Step([string]$text) {
    Write-Host ''
    Write-Host "==> $text" -ForegroundColor Cyan
}

function Assert([bool]$condition, [string]$message) {
    if (-not $condition) { throw "FAILED: $message" }
    Write-Host "ok: $message" -ForegroundColor Green
}

function Wait-Until([scriptblock]$condition, [int]$seconds, [string]$what) {
    $deadline = (Get-Date).AddSeconds($seconds)
    while ((Get-Date) -lt $deadline) {
        if (& $condition) {
            Write-Host "ok: $what" -ForegroundColor Green
            return
        }
        Start-Sleep -Seconds 2
    }
    throw "FAILED: timed out after $seconds s waiting for: $what"
}

function Get-WorkspaceVersion {
    $line = Select-String -Path $cargoToml -Pattern '^version = "([^"]+)"' | Select-Object -First 1
    return $line.Matches[0].Groups[1].Value
}

function Set-WorkspaceVersion([string]$version) {
    $text = Get-Content $cargoToml -Raw
    $text = $text -replace '(?m)^version = "[^"]+"', "version = `"$version`""
    Set-Content $cargoToml $text -NoNewline
}

function Build-And-Pack([string]$version) {
    Write-Step "Build and pack Kodevi $version"
    cargo build --release -p kodevi-app
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
    & (Join-Path $PSScriptRoot 'pack.ps1') -Version $version `
        -Exe (Join-Path $root 'target/release/kodevi.exe') -OutDir $releases `
        -RustLicenses $rustLicenses
}

# Runs the installed kodevi.exe without a window and returns its exit code
# and output. Extra environment variables apply to this run only.
function Invoke-Kodevi([string[]]$arguments, [hashtable]$environment = @{}) {
    $out = New-TemporaryFile
    $err = New-TemporaryFile
    $saved = @{}
    foreach ($name in $environment.Keys) {
        $saved[$name] = [Environment]::GetEnvironmentVariable($name)
        [Environment]::SetEnvironmentVariable($name, $environment[$name])
    }
    try {
        $process = Start-Process -FilePath $exe -ArgumentList $arguments -Wait -PassThru `
            -NoNewWindow -RedirectStandardOutput $out -RedirectStandardError $err
    }
    finally {
        foreach ($name in $saved.Keys) {
            if ($null -eq $saved[$name]) {
                Remove-Item "Env:$name" -ErrorAction SilentlyContinue
            }
            else {
                [Environment]::SetEnvironmentVariable($name, $saved[$name])
            }
        }
    }
    $text = "$(Get-Content $out -Raw)$(Get-Content $err -Raw)".Trim()
    Write-Host "kodevi $($arguments -join ' ') -> exit $($process.ExitCode): $text"
    return [pscustomobject]@{ Code = $process.ExitCode; Output = $text }
}

function Get-InstalledVersion {
    $file = Join-Path $install 'current/sq.version'
    if (-not (Test-Path $file)) { return $null }
    try {
        return ([xml](Get-Content $file -Raw)).package.metadata.version
    }
    catch {
        return $null # being replaced by the updater right now
    }
}

# A picture of the desktop, for when a window step fails in CI.
function Save-Screen([string]$path) {
    try {
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $bitmap = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        $graphics.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
        $bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
        Write-Host "screenshot: $path"
    }
    catch {
        Write-Host "no screenshot: $_"
    }
}

function Stop-Kodevi {
    Get-Process -Name kodevi -ErrorAction SilentlyContinue | Stop-Process -Force
}

$cargoLock = Join-Path $root 'Cargo.lock'
$originalToml = Get-Content $cargoToml -Raw
$originalLock = Get-Content $cargoLock -Raw
$versionA = Get-WorkspaceVersion
$parts = $versionA.Split('.')
$versionB = "$($parts[0]).$($parts[1]).$([int]$parts[2] + 1)"

try {
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Path $artifacts -Force | Out-Null
    if (Test-Path $install) {
        throw "Kodevi is already installed in $install; this test needs a clean user profile"
    }

    # 1 ------------------------------------------------------------------
    # The Rust license page is made by `cargo about` before this script
    # (CI does it, see ci.yml); it ships in Setup.exe and Portable.zip.
    $rustLicenses = Join-Path $root 'target/licenses/rust.html'
    Assert (Test-Path $rustLicenses -PathType Leaf) "target/licenses/rust.html exists (make it with cargo about first)"
    Build-And-Pack $versionA
    Copy-Item (Join-Path $releases 'Kodevi-win-Setup.exe') $artifacts
    Copy-Item (Join-Path $releases 'Kodevi-win-Portable.zip') $artifacts

    Write-Step "Install Kodevi $versionA silently"
    $setup = Start-Process (Join-Path $releases 'Kodevi-win-Setup.exe') -ArgumentList '--silent' -Wait -PassThru
    Assert ($setup.ExitCode -eq 0) "Setup.exe exits with 0 (got $($setup.ExitCode))"
    Wait-Until { Test-Path $exe } 60 'kodevi.exe is installed'
    Start-Sleep -Seconds 5
    Stop-Kodevi # Setup may start Kodevi after installing
    Assert ((Get-InstalledVersion) -eq $versionA) "installed version is $versionA"
    $result = Invoke-Kodevi @('--surum')
    Assert ($result.Output -match "installed $([regex]::Escape($versionA))") "--surum reports the installed version"
    $shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Kodevi.lnk'
    Assert (Test-Path $shortcut) "Start menu shortcut exists"
    $installedLicenses = Join-Path (Split-Path $exe) 'licenses/rust.html'
    Assert (Test-Path $installedLicenses -PathType Leaf) "the installer ships licenses/rust.html"
    Assert ((Get-Item $installedLicenses).Length -eq (Get-Item $rustLicenses).Length) "the shipped license page is the one cargo about made"
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [IO.Compression.ZipFile]::OpenRead((Join-Path $artifacts 'Kodevi-win-Portable.zip'))
    try {
        $names = @($zip.Entries | ForEach-Object { $_.FullName -replace '\\', '/' })
    }
    finally {
        $zip.Dispose()
    }
    $inZip = @($names | Where-Object { $_ -match '(^|/)licenses/rust\.html$' })
    Assert ($inZip.Count -gt 0) "Portable.zip carries licenses/rust.html (entries: $($names -join ', '))"
    # Written by Kodevi's install hook; the name is spelled with a char code
    # so this file stays ASCII for any PowerShell.
    $uninstaller = Join-Path ([Environment]::GetFolderPath('Programs')) "Kodevi'yi kald$([char]0x0131)r.lnk"
    Assert (Test-Path -LiteralPath $uninstaller) "the uninstall entry exists in the Start menu"
    # WScript cannot open a path with a non-ASCII letter (it returns an
    # empty shortcut), so the fields are read from a copy with an ASCII name.
    $copy = Join-Path $artifacts 'kaldir-girisi.lnk'
    Copy-Item -LiteralPath $uninstaller $copy
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($copy)
    Write-Host "uninstall entry: target '$($link.TargetPath)', arguments '$($link.Arguments)', folder '$($link.WorkingDirectory)'"
    $target = Join-Path $install 'current\kodevi.exe'
    Assert ($link.TargetPath -eq $target) "the uninstall entry points at kodevi.exe (got '$($link.TargetPath)')"
    Assert ($link.Arguments -eq '--kaldir') "the uninstall entry passes --kaldir (got '$($link.Arguments)')"
    Assert ($link.WorkingDirectory -eq (Join-Path $install 'current')) "the uninstall entry starts in current (got '$($link.WorkingDirectory)')"
    # Open the real entry the way a click does. Its Evet/Hayir box keeps
    # kodevi.exe --kaldir running until it is closed here.
    Start-Process -FilePath $uninstaller
    $asking = { Get-CimInstance Win32_Process -Filter "Name = 'kodevi.exe'" | Where-Object { $_.CommandLine -like '*--kaldir*' } }
    Wait-Until { $null -ne (& $asking) } 30 'opening the uninstall entry starts kodevi.exe --kaldir'
    & $asking | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
    Assert (Test-Path $exe) 'closing the question leaves Kodevi installed'

    # 2 ------------------------------------------------------------------
    Write-Step 'Failure paths'
    $result = Invoke-Kodevi @('--guncelle') @{ KODEVI_GUNCELLEME_ADRESI = 'http://127.0.0.1:9' }
    Assert ($result.Code -eq $FAILED) 'an unreachable update server fails quietly'
    $result = Invoke-Kodevi @('--guncelle')
    Assert ($result.Code -in @($UP_TO_DATE, $FAILED)) 'the public feed is reachable or fails quietly'
    Assert ((Get-InstalledVersion) -eq $versionA) "still $versionA after failed checks"

    # 3 ------------------------------------------------------------------
    Set-WorkspaceVersion $versionB
    Build-And-Pack $versionB

    # 4 ------------------------------------------------------------------
    Write-Step "The window downloads $versionB and applies it when closed"
    # A fresh check is due: forget the time of the last check.
    Remove-Item (Join-Path $install 'son-guncelleme-denetimi.txt') -ErrorAction SilentlyContinue
    $env:KODEVI_GUNCELLEME_ADRESI = $releases
    try {
        $window = Start-Process -FilePath $exe -PassThru
    }
    finally {
        Remove-Item Env:KODEVI_GUNCELLEME_ADRESI -ErrorAction SilentlyContinue
    }
    $packages = Join-Path $install 'packages'
    Wait-Until {
        @(Get-ChildItem $packages -Filter "*$versionB*full.nupkg" -ErrorAction SilentlyContinue).Count -gt 0
    } 120 "the open window downloaded $versionB in the background"
    Assert (-not $window.HasExited) 'the window is still open after downloading'
    Assert ((Get-InstalledVersion) -eq $versionA) "nothing is applied while the window is open"

    # A handle alone is not enough: right after it appears the window may not
    # be ready, and a close message sent then can be lost. Wait for the title.
    Wait-Until {
        $window.Refresh()
        $window.MainWindowHandle -ne [IntPtr]::Zero -and $window.MainWindowTitle -ne ''
    } 30 'the window is ready'
    Write-Host "window: '$($window.MainWindowTitle)', responding: $($window.Responding)"
    $closed = $window.CloseMainWindow() # the same message as clicking X
    Write-Host "CloseMainWindow returned $closed"
    try {
        # If the message was lost anyway, clicking X again is what a student
        # would do; a second close request is harmless.
        # A hashtable, so the condition block can update it from its own scope.
        $close = @{ Last = Get-Date }
        Wait-Until {
            if (-not $window.HasExited -and ((Get-Date) - $close.Last).TotalSeconds -ge 10) {
                $window.Refresh()
                Write-Host "closing again: $($window.CloseMainWindow())"
                $close.Last = Get-Date
            }
            $window.HasExited
        } 30 'the window closes'
    }
    catch {
        $window.Refresh()
        Write-Host "still open: '$($window.MainWindowTitle)', responding: $($window.Responding)"
        Save-Screen (Join-Path $artifacts 'kapanmayan-pencere.png')
        throw
    }
    Wait-Until { (Get-InstalledVersion) -eq $versionB } 120 "Kodevi $versionB is installed after closing"

    # 5 ------------------------------------------------------------------
    Write-Step "Kodevi $versionB"
    Stop-Kodevi
    $result = Invoke-Kodevi @('--surum')
    Assert ($result.Output -match "kodevi $([regex]::Escape($versionB))") "the new program runs"
    Assert ($result.Output -match "installed $([regex]::Escape($versionB))") "--surum reports $versionB"
    $result = Invoke-Kodevi @('--guncelle') @{ KODEVI_GUNCELLEME_ADRESI = $releases }
    Assert ($result.Code -eq $UP_TO_DATE) "$versionB is up to date"
    Assert (Test-Path -LiteralPath $uninstaller) "the uninstall entry is still there after the update"

    # 6 ------------------------------------------------------------------
    Write-Step 'Uninstall'
    $uninstall = Start-Process (Join-Path $install 'Update.exe') -ArgumentList @('--silent', 'uninstall') -Wait -PassThru
    Assert ($uninstall.ExitCode -eq 0) "uninstall exits with 0 (got $($uninstall.ExitCode))"
    Wait-Until { -not (Test-Path $exe) } 60 'kodevi.exe is removed'
    Assert (-not (Test-Path $shortcut)) 'the Start menu shortcut is removed'
    Assert (-not (Test-Path -LiteralPath $uninstaller)) 'the uninstall entry is removed'

    Write-Host ''
    Write-Host "End-to-end update test passed: $versionA -> $versionB" -ForegroundColor Green
}
catch {
    Write-Step 'Velopack logs'
    foreach ($folder in @($install, (Join-Path $env:LOCALAPPDATA 'Velopack'), $env:TEMP)) {
        Get-ChildItem $folder -Filter '*.log' -ErrorAction SilentlyContinue | ForEach-Object {
            Write-Host "--- $($_.FullName)"
            Get-Content $_.FullName -Tail 80
        }
    }
    throw
}
finally {
    Stop-Kodevi
    Set-Content $cargoToml $originalToml -NoNewline
    Set-Content $cargoLock $originalLock -NoNewline
}
