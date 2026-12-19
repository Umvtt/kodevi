#Requires -Version 7
<#
.SYNOPSIS
    End-to-end test of the installer and the auto-update. Runs in CI on
    Windows; it installs Kodevi for the current user, so do not run it on a
    computer where Kodevi is installed for real.

.DESCRIPTION
     1. Builds and packs the current version (A) and installs it silently.
        Then starts the real window three times (a program, the same on one
        CPU core, an odev paketi): each must draw, answer and close cleanly.
        Pictures and numbers go to target/e2e/artifacts.
     2. Failure paths: an unreachable server and the real, public feed must
        both end quietly with a known exit code, never a crash or a hang.
     3. Builds and packs the next patch version (B) into the same folder.
     4. Starts the installed A *window* with that folder as its update feed.
        It must download B in the background; closing the window (like the
        student clicking X) must apply B.
        Before that, a theme and code size are chosen in ayarlar.toml and
        a program is put in Belgeler\Kodevi.
     5. B must report itself as installed and up to date, with the chosen
        theme, code size and the program kept.
     6. Uninstalls Kodevi; the program in Belgeler\Kodevi must stay.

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

# --- Real window typing check (round 16) ----------------------------------
# Opens a program in the installed Kodevi, closes the first-run tour with
# Esc, switches to Kod with Ctrl+Shift+A, types a comment with every
# Turkish letter, saves with Ctrl+S and checks the file on disk has it.
function Test-Typing([string]$file) {
    Stop-Kodevi
    $env:KODEVI_GUNCELLEME_ADRESI = 'http://127.0.0.1:9'
    try {
        $process = Start-Process -FilePath $exe -ArgumentList "`"$file`"" -PassThru
        $null = $process.Handle
    }
    finally {
        Remove-Item Env:KODEVI_GUNCELLEME_ADRESI -ErrorAction SilentlyContinue
    }
    # "# ğüşıöç İĞÜŞÖÇ @~₺", built from code points so this file's own
    # encoding cannot change it.
    $typed = -join ([char[]]@(0x23, 0x20, 0x11F, 0xFC, 0x15F, 0x131, 0xF6, 0xE7, 0x20,
            0x130, 0x11E, 0xDC, 0x15E, 0xD6, 0xC7, 0x20, 0x40, 0x7E, 0x20BA))
    try {
        Wait-Until {
            $process.Refresh()
            $process.MainWindowHandle -ne [IntPtr]::Zero -and $process.MainWindowTitle -ne ''
        } 60 'the typing window opens'
        Start-Sleep -Seconds 3
        $handle = $process.MainWindowHandle
        [KodeviWindow]::ShowWindow($handle, 9) | Out-Null # SW_RESTORE
        [KodeviWindow]::SetForegroundWindow($handle) | Out-Null
        Start-Sleep -Milliseconds 500
        $settings = Join-Path $install 'ayarlar.toml'
        $inCode = (Test-Path $settings) -and ((Get-Content $settings -Raw) -match 'gorunum\s*=\s*"kod"')
        [KodeviKeys]::Chord(@(), 0x1B) # Esc
        Start-Sleep -Milliseconds 500
        if (-not $inCode) {
            [KodeviKeys]::Chord(@(0x11, 0x10), 0x41) # Ctrl+Shift+A
            Start-Sleep -Milliseconds 800
        }
        [KodeviKeys]::Text($typed)
        [KodeviKeys]::Chord(@(), 0x0D) # Enter
        Start-Sleep -Milliseconds 500
        [KodeviKeys]::Chord(@(0x11), 0x53) # Ctrl+S
        # Kodevi may be saving at the moment the test reads: read again then.
        $saved = @{ Text = '' }
        Wait-Until {
            try { $saved.Text = [IO.File]::ReadAllText($file, [Text.Encoding]::UTF8) }
            catch { return $false }
            $saved.Text.Contains($typed)
        } 10 'the saved program has the Turkish letters typed into the window'
        $first = ($saved.Text -split "`r?`n")[0]
        Assert ($first -eq $typed) "the typed line is the program's first line (got '$first')"
        Save-Window $process (Join-Path $artifacts 'pencere-yazma.png') | Out-Null
    }
    catch {
        Save-Screen (Join-Path $artifacts 'yazma-basarisiz.png')
        throw
    }
    Close-Window $process 'yazma'
}

# --- Real-window run (rounds 18 and 19) -------------------------------------
# Opens a program, presses F5 and, if $answer is given, types it as the
# answer to the program's question. Kodevi itself notes how the program
# ended and, for a mistake, which error help card it showed; it writes these
# notes only because the test asks for them. With $mistake the program must
# end with an error and show a card; otherwise it must end well.
function Test-Running([string]$name, [string]$file, [string]$answer, [bool]$mistake) {
    Write-Step "Real-window run: $name"
    Stop-Kodevi
    $steps = Join-Path $artifacts "calistirma-$name.txt"
    Remove-Item $steps -ErrorAction SilentlyContinue
    $env:KODEVI_GUNCELLEME_ADRESI = 'http://127.0.0.1:9'
    $env:KODEVI_ACILIS_SURELERI = $steps
    try {
        $process = Start-Process -FilePath $exe -ArgumentList "`"$file`"" -PassThru
        $null = $process.Handle
    }
    finally {
        Remove-Item Env:KODEVI_GUNCELLEME_ADRESI -ErrorAction SilentlyContinue
        Remove-Item Env:KODEVI_ACILIS_SURELERI -ErrorAction SilentlyContinue
    }
    $noted = { param($step) (Test-Path $steps) -and ((Get-Content $steps -Raw) -match "(?m)^$step ") }
    try {
        Wait-Until {
            $process.Refresh()
            $process.MainWindowHandle -ne [IntPtr]::Zero -and $process.MainWindowTitle -ne ''
        } 60 "the $name window opens"
        Start-Sleep -Seconds 3
        $handle = $process.MainWindowHandle
        [KodeviWindow]::ShowWindow($handle, 9) | Out-Null # SW_RESTORE
        [KodeviWindow]::SetForegroundWindow($handle) | Out-Null
        Start-Sleep -Milliseconds 500
        [KodeviKeys]::Chord(@(), 0x1B) # Esc, in case the tour is open
        Start-Sleep -Milliseconds 500
        [KodeviKeys]::Chord(@(), 0x74) # F5
        if ($answer -ne '') {
            Wait-Until { & $noted 'program-girdi-bekliyor' } 60 'the program asks its question in the window'
            Start-Sleep -Milliseconds 500
            [KodeviKeys]::Text($answer)
            [KodeviKeys]::Chord(@(), 0x0D) # Enter
        }
        Wait-Until { & $noted 'program-bitti-[a-z]+' } 60 'the program ends'
        if ($mistake) {
            Assert (& $noted 'program-bitti-hata') 'the program with a mistake ends with an error'
            Assert (& $noted 'hata-karti-\S+') 'the window shows an error help card'
            $card = [regex]::Match((Get-Content $steps -Raw), '(?m)^hata-karti-(\S+) ').Groups[1].Value
            Write-Host "error help card: $card"
        }
        else {
            Assert (& $noted 'program-bitti-tamam') 'the program ends well after the answer typed into the window'
        }
        Save-Window $process (Join-Path $artifacts "pencere-calistirma-$name.png") | Out-Null
    }
    catch {
        Save-Screen (Join-Path $artifacts "calistirma-$name-basarisiz.png")
        if (Test-Path $steps) { Get-Content $steps | ForEach-Object { Write-Host "  $_" } }
        throw
    }
    Close-Window $process "calistirma-$name"
}

# --- Real-window output speed (round 38) ------------------------------------
# Runs a program that prints without stopping and writes down, from Kodevi's
# own notes, how long it ran in the window and which steps kept the window
# busy for more than 8 ms while it printed. Only a hang or a program that
# does not end well fails; the times are only written down.
function Test-OutputTiming([string]$name, [string]$file) {
    Write-Step "Real-window output speed: $name"
    Stop-Kodevi
    $steps = Join-Path $artifacts "cikti-hizi-$name.txt"
    Remove-Item $steps -ErrorAction SilentlyContinue
    $env:KODEVI_GUNCELLEME_ADRESI = 'http://127.0.0.1:9'
    $env:KODEVI_ACILIS_SURELERI = $steps
    try {
        $process = Start-Process -FilePath $exe -ArgumentList "`"$file`"" -PassThru
        $null = $process.Handle
    }
    finally {
        Remove-Item Env:KODEVI_GUNCELLEME_ADRESI -ErrorAction SilentlyContinue
        Remove-Item Env:KODEVI_ACILIS_SURELERI -ErrorAction SilentlyContinue
    }
    $text = { if (Test-Path $steps) { Get-Content $steps -Raw } else { '' } }
    try {
        Wait-Until {
            $process.Refresh()
            $process.MainWindowHandle -ne [IntPtr]::Zero -and $process.MainWindowTitle -ne ''
        } 60 "the $name output window opens"
        Start-Sleep -Seconds 3
        $handle = $process.MainWindowHandle
        [KodeviWindow]::ShowWindow($handle, 9) | Out-Null # SW_RESTORE
        [KodeviWindow]::SetForegroundWindow($handle) | Out-Null
        Start-Sleep -Milliseconds 500
        [KodeviKeys]::Chord(@(), 0x1B) # Esc, in case the tour is open
        Start-Sleep -Milliseconds 500
        [KodeviKeys]::Chord(@(), 0x74) # F5
        Wait-Until { (& $text) -match '(?m)^program-bitti-[a-z]+ ' } 120 "the $name program ends"
        Assert ((& $text) -match '(?m)^program-bitti-tamam ') "the $name program ends well"
        $began = [regex]::Match((& $text), '(?m)^program-basladi \d+ (\d+)$')
        $ended = [regex]::Match((& $text), '(?m)^program-bitti-tamam \d+ (\d+)$')
        Assert ($began.Success -and $ended.Success) "Kodevi noted when the $name program began and ended"
        $start = [int64]$began.Groups[1].Value
        $end = [int64]$ended.Groups[1].Value
        # Steps that kept the window busy over 8 ms while the program ran,
        # the slowest first.
        $busy = @([regex]::Matches((& $text), '(?m)^mesgul-(\S+)-(\d+)ms \d+ (\d+)$') |
                Where-Object { [int64]$_.Groups[3].Value -ge $start -and [int64]$_.Groups[3].Value -le $end + 1000 } |
                Sort-Object { [int]$_.Groups[2].Value } -Descending)
        $line = "$name output: the program ran $($end - $start) ms in the window; steps that kept the window busy over 8 ms: $($busy.Count)"
        if ($busy.Count -gt 0) {
            $top = @($busy | Select-Object -First 5 | ForEach-Object {
                    "$($_.Groups[1].Value) $($_.Groups[2].Value) ms at $([int64]$_.Groups[3].Value - $start) ms"
                })
            $line += ", the slowest: $($top -join '; ')"
        }
        Write-Host $line
        Add-Content (Join-Path $artifacts 'pencere-olcumleri.txt') $line
        Start-Sleep -Seconds 1
        Save-Window $process (Join-Path $artifacts "pencere-cikti-$name.png") | Out-Null
    }
    catch {
        Save-Screen (Join-Path $artifacts "cikti-hizi-$name-basarisiz.png")
        if (Test-Path $steps) { Get-Content $steps | ForEach-Object { Write-Host "  $_" } }
        throw
    }
    Close-Window $process "cikti-hizi-$name"
}

# --- Real-window flowchart (rounds 20 and 21) -------------------------------
# Opens a program, switches the window to Akış diyagramı with Ctrl+Shift+A,
# waits until Kodevi notes the flowchart was drawn, switches back and closes.
# The program file must be byte for byte what it was. The time from the
# switch to the first painted chart is written down, not checked.
function Test-Flowchart([string]$name, [string]$file, [int]$minShapes, [int]$seconds) {
    Write-Step "Real-window flowchart: $name"
    Stop-Kodevi
    $before = (Get-FileHash $file -Algorithm SHA256).Hash
    $steps = Join-Path $artifacts "akis-$name.txt"
    Remove-Item $steps -ErrorAction SilentlyContinue
    $env:KODEVI_GUNCELLEME_ADRESI = 'http://127.0.0.1:9'
    $env:KODEVI_ACILIS_SURELERI = $steps
    try {
        $process = Start-Process -FilePath $exe -ArgumentList "`"$file`"" -PassThru
        $null = $process.Handle
    }
    finally {
        Remove-Item Env:KODEVI_GUNCELLEME_ADRESI -ErrorAction SilentlyContinue
        Remove-Item Env:KODEVI_ACILIS_SURELERI -ErrorAction SilentlyContinue
    }
    $text = { if (Test-Path $steps) { Get-Content $steps -Raw } else { '' } }
    $lastMode = {
        $found = [regex]::Matches((& $text), '(?m)^gorunum-(akis|kod) ')
        if ($found.Count -gt 0) { $found[$found.Count - 1].Groups[1].Value } else { '' }
    }
    try {
        Wait-Until {
            $process.Refresh()
            $process.MainWindowHandle -ne [IntPtr]::Zero -and $process.MainWindowTitle -ne ''
        } 60 "the $name flowchart window opens"
        Start-Sleep -Seconds 3
        $handle = $process.MainWindowHandle
        [KodeviWindow]::ShowWindow($handle, 9) | Out-Null # SW_RESTORE
        [KodeviWindow]::SetForegroundWindow($handle) | Out-Null
        Start-Sleep -Milliseconds 500
        [KodeviKeys]::Chord(@(), 0x1B) # Esc, in case the tour is open
        Start-Sleep -Milliseconds 500
        # The window may open in either view; switch until Kodevi says it
        # shows the flowchart (at most twice).
        $switches = { ([regex]::Matches((& $text), '(?m)^gorunum-')).Count }
        if (-not ((& $text) -match '(?m)^akis-cizildi-')) {
            foreach ($try in 1..2) {
                $count = & $switches
                [KodeviKeys]::Chord(@(0x11, 0x10), 0x41) # Ctrl+Shift+A
                Wait-Until { (& $switches) -gt $count } 20 'the window switches view'
                if ((& $lastMode) -eq 'akis') { break }
            }
        }
        Wait-Until { (& $text) -match '(?m)^akis-cizildi-\d+ ' } $seconds 'the window draws the flowchart'
        $shapes = [int][regex]::Match((& $text), '(?m)^akis-cizildi-(\d+) ').Groups[1].Value
        Write-Host "flowchart shapes: $shapes"
        Assert ($shapes -ge $minShapes) "the flowchart has the program's shapes (got $shapes, at least $minShapes)"
        $switched = [regex]::Match((& $text), '(?m)^gorunum-akis \d+ (\d+)$')
        $drawn = [regex]::Match((& $text), '(?m)^akis-cizildi-\d+ \d+ (\d+)$')
        if ($switched.Success -and $drawn.Success) {
            $ms = [int64]$drawn.Groups[1].Value - [int64]$switched.Groups[1].Value
            Write-Host "$name flowchart: first chart painted $ms ms after the switch"
            Add-Content (Join-Path $artifacts 'pencere-olcumleri.txt') "$name flowchart: first chart painted $ms ms after the switch ($shapes shapes on the first page)"
        }
        else {
            Write-Host "$name flowchart: the window opened in the flowchart; no switch to time"
        }
        Save-Window $process (Join-Path $artifacts "pencere-akis-$name.png") | Out-Null
        if ((& $lastMode) -ne 'kod') {
            [KodeviKeys]::Chord(@(0x11, 0x10), 0x41) # Ctrl+Shift+A
            Wait-Until { (& $lastMode) -eq 'kod' } $seconds 'the window switches back to Kod'
        }
    }
    catch {
        Save-Screen (Join-Path $artifacts "akis-$name-basarisiz.png")
        Write-Host (& $text)
        throw
    }
    Close-Window $process "akis-$name"
    $after = (Get-FileHash $file -Algorithm SHA256).Hash
    Assert ($after -eq $before) 'switching to the flowchart and back leaves the program file unchanged'
}

# --- Real-window typing speed (round 22) ------------------------------------
# Types 200 keys into the code, one about every 60 ms like a quick typist.
# Kodevi itself notes, for each key, the time from getting the key to
# drawing the code again, and writes the average and the slowest key once
# 200 keys are drawn; it writes this only because the test asks for it.
# The test also counts from sending each key (round 23).
# With $printing, the program is started with F5 first and keeps printing
# while the keys are typed; it is stopped with Shift+F5 after (round 39).
# Only a hang or a lost key fails; the times are only written down.
function Test-KeyTiming([string]$name, [string]$file, [bool]$printing = $false) {
    Write-Step "Real-window typing speed: $name"
    Stop-Kodevi
    $steps = Join-Path $artifacts "yazma-hizi-$name.txt"
    Remove-Item $steps -ErrorAction SilentlyContinue
    $env:KODEVI_GUNCELLEME_ADRESI = 'http://127.0.0.1:9'
    $env:KODEVI_ACILIS_SURELERI = $steps
    try {
        $process = Start-Process -FilePath $exe -ArgumentList "`"$file`"" -PassThru
        $null = $process.Handle
    }
    finally {
        Remove-Item Env:KODEVI_GUNCELLEME_ADRESI -ErrorAction SilentlyContinue
        Remove-Item Env:KODEVI_ACILIS_SURELERI -ErrorAction SilentlyContinue
    }
    $text = { if (Test-Path $steps) { Get-Content $steps -Raw } else { '' } }
    # "# kodevi " and then letters, 200 keys in all, so the line becomes a
    # comment and the program around it stays the same kind of program.
    $typed = ('# kodevi ' + ('abcdefghij' * 20)).Substring(0, 200)
    try {
        Wait-Until {
            $process.Refresh()
            $process.MainWindowHandle -ne [IntPtr]::Zero -and $process.MainWindowTitle -ne ''
        } 60 "the $name typing window opens"
        Start-Sleep -Seconds 3
        $handle = $process.MainWindowHandle
        [KodeviWindow]::ShowWindow($handle, 9) | Out-Null # SW_RESTORE
        [KodeviWindow]::SetForegroundWindow($handle) | Out-Null
        Start-Sleep -Milliseconds 500
        $settings = Join-Path $install 'ayarlar.toml'
        $inCode = (Test-Path $settings) -and ((Get-Content $settings -Raw) -match 'gorunum\s*=\s*"kod"')
        [KodeviKeys]::Chord(@(), 0x1B) # Esc, in case the tour is open
        Start-Sleep -Milliseconds 500
        if (-not $inCode) {
            [KodeviKeys]::Chord(@(0x11, 0x10), 0x41) # Ctrl+Shift+A
            Start-Sleep -Milliseconds 800
        }
        if ($printing) {
            [KodeviKeys]::Chord(@(), 0x74) # F5
            Wait-Until { (& $text) -match '(?m)^program-basladi ' } 30 "the $name program starts"
            Start-Sleep -Seconds 1
            Assert (-not ((& $text) -match '(?m)^program-bitti-')) "the $name program still prints when typing starts"
        }
        # When each key was sent, by the same clock Kodevi writes (round 23).
        $sent = New-Object 'System.Collections.Generic.List[long]'
        foreach ($key in $typed.ToCharArray()) {
            $sent.Add([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds())
            [KodeviKeys]::Text([string]$key)
            Start-Sleep -Milliseconds 60
        }
        Wait-Until { (& $text) -match '(?m)^yazi-\d+-ortalama-' } 30 "the window draws the $name keys"
        $found = [regex]::Match((& $text), '(?m)^yazi-(\d+)-ortalama-(\d+)us-en-yavas-(\d+)us ')
        $average = [math]::Round([double]$found.Groups[2].Value / 1000, 1)
        $slowest = [math]::Round([double]$found.Groups[3].Value / 1000, 1)
        $line = "$name typing: $($found.Groups[1].Value) keys, $average ms on average from the key to the drawn code, the slowest $slowest ms"
        Write-Host $line
        Add-Content (Join-Path $artifacts 'pencere-olcumleri.txt') $line
        # From the test sending each key to Kodevi drawing it, so the time
        # Windows takes to hand the key over is in it too. Kodevi notes each
        # draw with the number of keys typed so far; every key up to that
        # number that was not drawn before is drawn then.
        $delays = New-Object 'System.Collections.Generic.List[long]'
        # For the first key of each draw, when Kodevi got it (round 24).
        $got = @{}
        $done = 0
        foreach ($draw in [regex]::Matches((& $text), '(?m)^yazi-cizildi-(\d+)-geldi-(\d+) \d+ (\d+)$')) {
            $upTo = [math]::Min([int]$draw.Groups[1].Value, $sent.Count)
            if ($done -lt $upTo) { $got[$done] = [int64]$draw.Groups[2].Value - $sent[$done] }
            for ($k = $done; $k -lt $upTo; $k++) {
                $delays.Add([int64]$draw.Groups[3].Value - $sent[$k])
            }
            $done = [math]::Max($done, $upTo)
        }
        if ($delays.Count -gt 0) {
            $stats = $delays | Measure-Object -Average -Maximum
            # Which keys took longer than one frame at 60 per second, and
            # when Kodevi got the key, if it was the first of its draw.
            $slow = @(0..($delays.Count - 1) | Where-Object { $delays[$_] -gt 16 } | ForEach-Object {
                    $at = $sent[$_] - $sent[0]
                    if ($got.ContainsKey($_)) { "key $($_ + 1) (sent at $at ms): $($delays[$_]) ms, Kodevi got it after $($got[$_]) ms" }
                    else { "key $($_ + 1) (sent at $at ms): $($delays[$_]) ms" }
                })
            $line = "$name typing: $($delays.Count) keys, $([math]::Round($stats.Average, 1)) ms on average from sending the key to the drawn code, the slowest $($stats.Maximum) ms; over 16 ms: $($slow.Count) ($($slow -join '; '))"
            Write-Host $line
            Add-Content (Join-Path $artifacts 'pencere-olcumleri.txt') $line
        }
        else {
            Write-Host "$name typing: Kodevi noted no drawn keys"
        }
        # Steps that kept the window busy for more than 8 ms while the keys
        # were typed (round 24).
        $busy = @([regex]::Matches((& $text), '(?m)^mesgul-(\S+) \d+ (\d+)$') |
                Where-Object { [int64]$_.Groups[2].Value -ge $sent[0] } | ForEach-Object {
                    "$($_.Groups[1].Value) ended $([int64]$_.Groups[2].Value - $sent[0]) ms after the first key"
                })
        $line = "$name typing: steps that kept the window busy over 8 ms: $($busy.Count)"
        if ($busy.Count -gt 0) { $line += " ($($busy -join '; '))" }
        Write-Host $line
        Add-Content (Join-Path $artifacts 'pencere-olcumleri.txt') $line
        # Saves and title changes while typing, counted from the first key,
        # to set beside the slow keys above.
        $events = @([regex]::Matches((& $text), '(?m)^(kaydedildi|baslik-degisti) \d+ (\d+)$') |
                Where-Object { [int64]$_.Groups[2].Value -ge $sent[0] } | ForEach-Object {
                    "$($_.Groups[1].Value) $([int64]$_.Groups[2].Value - $sent[0])"
                })
        Write-Host "$name typing: saves and title changes (ms after the first key): $($events -join ', ')"
        if ($printing) {
            Assert (-not ((& $text) -match '(?m)^program-bitti-')) "the $name program printed the whole time the keys were typed"
            [KodeviKeys]::Chord(@(0x10), 0x74) # Shift+F5
            Wait-Until { (& $text) -match '(?m)^program-bitti-[a-z]+ ' } 30 "the $name program stops"
        }
        [KodeviKeys]::Chord(@(0x11), 0x53) # Ctrl+S
        $saved = @{ Text = '' }
        Wait-Until {
            try { $saved.Text = [IO.File]::ReadAllText($file, [Text.Encoding]::UTF8) }
            catch { return $false }
            $saved.Text.Contains($typed)
        } 20 "the saved $name program has all 200 typed keys"
        Save-Window $process (Join-Path $artifacts "pencere-yazma-$name.png") | Out-Null
    }
    catch {
        Save-Screen (Join-Path $artifacts "yazma-hizi-$name-basarisiz.png")
        Write-Host (& $text)
        throw
    }
    Close-Window $process "yazma-hizi-$name"
}

# --- Real window smoke test -------------------------------------------------
# Starts the installed Kodevi with a file, waits for its window, takes a
# picture of it, checks the picture is not blank, measures start time,
# memory and idle CPU, then closes the window like a click on X. Only a
# crash, a hang or a blank window fails; the numbers are only printed.

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class KodeviWindow {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
}
'@

# Key presses for the typing check (round 16): letters go in as Unicode,
# the way Windows passes on text from any keyboard layout; shortcut keys
# go in as keys with their scan codes, like a real keyboard.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class KodeviKeys {
    [StructLayout(LayoutKind.Sequential)]
    struct MOUSEINPUT { public int dx, dy; public uint mouseData, dwFlags, time; public IntPtr extra; }
    [StructLayout(LayoutKind.Sequential)]
    struct KEYBDINPUT { public ushort wVk, wScan; public uint dwFlags, time; public IntPtr extra; }
    [StructLayout(LayoutKind.Explicit)]
    struct UNION { [FieldOffset(0)] public MOUSEINPUT mi; [FieldOffset(0)] public KEYBDINPUT ki; }
    [StructLayout(LayoutKind.Sequential)]
    struct INPUT { public uint type; public UNION u; }
    [DllImport("user32.dll", SetLastError = true)]
    static extern uint SendInput(uint count, INPUT[] inputs, int size);
    [DllImport("user32.dll")]
    static extern uint MapVirtualKey(uint code, uint mapType);
    const uint KEYUP = 0x2, UNICODE = 0x4;
    static INPUT Make(ushort vk, ushort scan, uint flags) {
        var input = new INPUT { type = 1 };
        input.u.ki = new KEYBDINPUT { wVk = vk, wScan = scan, dwFlags = flags };
        return input;
    }
    static void Send(INPUT[] inputs) {
        uint sent = SendInput((uint)inputs.Length, inputs, Marshal.SizeOf(typeof(INPUT)));
        if (sent != inputs.Length) throw new Exception("SendInput sent " + sent + " of " + inputs.Length);
    }
    public static void Text(string text) {
        foreach (char c in text) Send(new[] { Make(0, c, UNICODE), Make(0, c, UNICODE | KEYUP) });
    }
    public static void Chord(ushort[] modifiers, ushort key) {
        var inputs = new System.Collections.Generic.List<INPUT>();
        foreach (var m in modifiers) inputs.Add(Make(m, (ushort)MapVirtualKey(m, 0), 0));
        inputs.Add(Make(key, (ushort)MapVirtualKey(key, 0), 0));
        inputs.Add(Make(key, (ushort)MapVirtualKey(key, 0), KEYUP));
        for (int i = modifiers.Length - 1; i >= 0; i--)
            inputs.Add(Make(modifiers[i], (ushort)MapVirtualKey(modifiers[i], 0), KEYUP));
        Send(inputs.ToArray());
    }
}
'@

# Saves a picture of the window and says whether it shows more than one
# flat colour (a window that never drew is one colour, often black).
function Save-Window([System.Diagnostics.Process]$process, [string]$path) {
    Add-Type -AssemblyName System.Drawing
    $handle = $process.MainWindowHandle
    [KodeviWindow]::ShowWindow($handle, 9) | Out-Null # SW_RESTORE
    [KodeviWindow]::SetForegroundWindow($handle) | Out-Null
    Start-Sleep -Milliseconds 500
    $rect = New-Object KodeviWindow+RECT
    if (-not [KodeviWindow]::GetWindowRect($handle, [ref]$rect)) { return $false }
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    if ($width -lt 100 -or $height -lt 100) {
        Write-Host "window is only $width x $height"
        return $false
    }
    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    try {
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $bitmap.Size)
        $graphics.Dispose()
        $bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
        $counts = @{}
        $samples = 0
        for ($y = 4; $y -lt $height; $y += 8) {
            for ($x = 4; $x -lt $width; $x += 8) {
                $colour = $bitmap.GetPixel($x, $y).ToArgb()
                $counts[$colour] = 1 + [int]$counts[$colour]
                $samples++
            }
        }
        $most = ($counts.Values | Measure-Object -Maximum).Maximum
        $share = [math]::Round(100.0 * $most / $samples, 1)
        Write-Host "picture: $path ($width x $height, $($counts.Count) colours, the most common one covers $share%)"
        return ($counts.Count -ge 8 -and $share -lt 99.5)
    }
    finally {
        $bitmap.Dispose()
    }
}

function Close-Window([System.Diagnostics.Process]$process, [string]$name) {
    $process.Refresh()
    Write-Host "CloseMainWindow returned $($process.CloseMainWindow())"
    $close = @{ Last = Get-Date }
    try {
        Wait-Until {
            if (-not $process.HasExited -and ((Get-Date) - $close.Last).TotalSeconds -ge 10) {
                $process.Refresh()
                Write-Host "closing again: $($process.CloseMainWindow())"
                $close.Last = Get-Date
            }
            $process.HasExited
        } 40 "the $name window closes"
    }
    catch {
        Save-Screen (Join-Path $artifacts "$name-kapanmadi.png")
        throw
    }
    Assert ($process.ExitCode -eq 0) "the $name window exits with 0 (got $($process.ExitCode))"
}

# With $switched, the started Kodevi is expected to start itself again with
# the software renderer and leave (D-096); the window is the new copy's.
function Test-Window([string]$name, [string]$file, [bool]$oneCore, [bool]$viaShell = $false, [bool]$switched = $false) {
    Write-Step "Real window: $name"
    Stop-Kodevi
    # No update check from these windows: they talk to nothing.
    $env:KODEVI_GUNCELLEME_ADRESI = 'http://127.0.0.1:9'
    # Kodevi writes when each start-up step began (round 15).
    $steps = Join-Path $artifacts "acilis-$name.txt"
    Remove-Item $steps -ErrorAction SilentlyContinue
    $env:KODEVI_ACILIS_SURELERI = $steps
    $clock = [System.Diagnostics.Stopwatch]::StartNew()
    try {
        if ($viaShell) {
            # As a double click would: `start file.kdv` goes through the
            # .kdv file type that the install hook registered.
            Start-Process -FilePath 'cmd.exe' -ArgumentList @('/c', 'start', '""', "`"$file`"") -WindowStyle Hidden
            $found = @{ Process = $null }
            Wait-Until {
                $found.Process = Get-Process -Name kodevi -ErrorAction SilentlyContinue | Select-Object -First 1
                $null -ne $found.Process
            } 30 "start $(Split-Path -Leaf $file) starts kodevi.exe"
            $process = $found.Process
        }
        else {
            $process = Start-Process -FilePath $exe -ArgumentList "`"$file`"" -PassThru
        }
        # Keeps the handle, so ExitCode can be read after it exits.
        $null = $process.Handle
    }
    finally {
        Remove-Item Env:KODEVI_GUNCELLEME_ADRESI -ErrorAction SilentlyContinue
        Remove-Item Env:KODEVI_ACILIS_SURELERI -ErrorAction SilentlyContinue
    }
    if ($switched) {
        # Looked for every 50 ms, so the time to the window stays true.
        $first = $process
        $process = $null
        $deadline = (Get-Date).AddSeconds(30)
        while ($null -eq $process) {
            $process = Get-Process -Name kodevi -ErrorAction SilentlyContinue | Where-Object { $_.Id -ne $first.Id } | Select-Object -First 1
            if ($null -eq $process) {
                if ((Get-Date) -gt $deadline) { throw "FAILED: no software-drawing $name copy after 30 s" }
                Start-Sleep -Milliseconds 50
            }
        }
        $null = $process.Handle
        Assert ($first.WaitForExit(30000)) "the first $name copy leaves after starting the software-drawing one"
        Assert ($first.ExitCode -eq 0) "the first $name copy exits with 0 (got $($first.ExitCode))"
    }
    if ($oneCore) {
        # Set right after the start, so the first few milliseconds may
        # still run on any core.
        $process.ProcessorAffinity = [IntPtr]1
    }
    $deadline = (Get-Date).AddSeconds(60)
    while ($true) {
        $process.Refresh()
        if ($process.HasExited) {
            Save-Screen (Join-Path $artifacts "$name-coktu.png")
            throw "FAILED: Kodevi exited before its window was ready (exit code $($process.ExitCode))"
        }
        if ($process.MainWindowHandle -ne [IntPtr]::Zero -and $process.MainWindowTitle -ne '') { break }
        if ((Get-Date) -gt $deadline) {
            Save-Screen (Join-Path $artifacts "$name-acilmadi.png")
            throw "FAILED: no window after 60 s"
        }
        Start-Sleep -Milliseconds 50
    }
    $toWindow = $clock.ElapsedMilliseconds
    Write-Host "window: '$($process.MainWindowTitle)' after $toWindow ms"

    # A window that has not drawn yet is blank; give it up to 20 s.
    $picture = Join-Path $artifacts "pencere-$name.png"
    $drawn = $false
    $deadline = (Get-Date).AddSeconds(20)
    while (-not $drawn -and (Get-Date) -lt $deadline) {
        Start-Sleep -Seconds 2
        $process.Refresh()
        Assert (-not $process.HasExited) "Kodevi is still running"
        $drawn = Save-Window $process $picture
    }
    Assert $drawn "the $name window shows something (not one flat colour)"

    Start-Sleep -Seconds 3
    $process.Refresh()
    Assert ($process.Responding) "the $name window answers Windows"
    $workingSet = [math]::Round($process.WorkingSet64 / 1MB)
    $private = [math]::Round($process.PrivateMemorySize64 / 1MB)
    $cpuBefore = $process.TotalProcessorTime
    Start-Sleep -Seconds 10
    $process.Refresh()
    Assert (-not $process.HasExited) "Kodevi is still running after 10 s idle"
    $idle = [math]::Round(100.0 * ($process.TotalProcessorTime - $cpuBefore).TotalSeconds / 10, 1)
    $cores = if ($oneCore) { '1 core' } else { "all $([Environment]::ProcessorCount) cores" }
    $line = "$name ($cores): window after $toWindow ms, memory $workingSet MB in use ($private MB private), idle CPU $idle% of one core over 10 s"
    Write-Host $line -ForegroundColor Yellow
    Add-Content -Path (Join-Path $artifacts 'pencere-olcumleri.txt') -Value $line
    if (Test-Path $steps) {
        # Each step as milliseconds after Windows started the process.
        $started = [DateTimeOffset]::new($process.StartTime.ToUniversalTime()).ToUnixTimeMilliseconds()
        $parts = Get-Content $steps | Where-Object { $_ -match '^\S+ \d+ \d+$' } | ForEach-Object {
            $fields = $_ -split ' '
            "$($fields[0]) $([long]$fields[2] - $started) ms"
        }
        $line = "  $name steps after the process started: $($parts -join ', ')"
        Write-Host $line -ForegroundColor Yellow
        Add-Content -Path (Join-Path $artifacts 'pencere-olcumleri.txt') -Value $line
    }
    Close-Window $process $name
}

# The .kdv file type under HKCU\Software\Classes: there with the right
# values, or gone.
function Test-KdvKeys([bool]$present, [string]$when) {
    $extension = 'HKCU:\Software\Classes\.kdv'
    $class = 'HKCU:\Software\Classes\Kodevi.Program'
    if (-not $present) {
        Assert (-not (Test-Path $extension)) ".kdv is no longer registered $when"
        Assert (-not (Test-Path $class)) "Kodevi.Program is removed $when"
        return
    }
    $default = { param($key) (Get-Item -LiteralPath $key).GetValue('') }
    Assert ((& $default $extension) -eq 'Kodevi.Program') ".kdv points at Kodevi.Program $when"
    # "Kodevi program" + dotless i, spelled with a char code to keep this file ASCII.
    $typeName = "Kodevi program$([char]0x0131)"
    Assert ((& $default $class) -eq $typeName) "the file type is called '$typeName' $when (got '$(& $default $class)')"
    $command = & $default "$class\shell\open\command"
    $wanted = "`"$(Join-Path $install 'current\kodevi.exe')`" `"%1`""
    Assert ($command -eq $wanted) "opening a .kdv runs kodevi.exe with the file $when (got '$command')"
    $icon = & $default "$class\DefaultIcon"
    Assert ($icon -like '*current\kodevi.exe*,0') "the file type has Kodevi's icon $when (got '$icon')"
    Write-Host "ok: .kdv keys $when" -ForegroundColor Green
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

    # Every Kodevi this test starts uses the graphics card renderer unless
    # a check says otherwise, so the runner's software stand-in does not
    # make Kodevi move to software drawing by itself (D-096); only the
    # 'kartsiz' windows test that move.
    $env:ICED_BACKEND = 'wgpu'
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

    # The .kdv file type, for this student only (round 5 B, D-075).
    Test-KdvKeys $true 'after installing'

    # 1b -----------------------------------------------------------------
    # The real window, with a program (B in round 4), and a .kdv file
    # opened the way a double click opens it (round 5).
    $smoke = Join-Path $work 'pencere'
    New-Item -ItemType Directory -Path $smoke -Force | Out-Null
    $program = Join-Path $smoke 'carpim-satiri.py'
    Copy-Item (Join-Path $root 'alistirmalar/ornek-cozumler/carpim-satiri.py') $program
    # The first, cold start uses the software renderer (round 42): a PC
    # with no graphics card draws that way from its second start (D-096),
    # so after Windows starts this is the cold start such a school PC sees,
    # and it shows the fonts' share alone. 'ornek' after it still sets up
    # the graphics card renderer cold.
    $env:ICED_BACKEND = 'tiny-skia'
    try { Test-Window 'soguk-yazilim' $program $false }
    finally { $env:ICED_BACKEND = 'wgpu' }
    Test-Window 'ornek' $program $false
    Test-Window 'tek-cekirdek' $program $true
    $kdv = Join-Path $smoke 'carpim satiri.kdv'
    # Plain UTF-8 Python with LF line ends; it must open, never run.
    $marker = Join-Path $smoke 'calismamali.txt'
    $code = "open('calismamali.txt', 'w').write('x')`n" + (Get-Content $program -Raw).Replace("`r`n", "`n")
    [IO.File]::WriteAllText($kdv, $code, (New-Object System.Text.UTF8Encoding $false))
    Test-Window 'kdv' $kdv $false $true
    Assert (-not (Test-Path $marker)) 'opening a .kdv file does not run it'
    # What graphics adapters Kodevi's renderer sees, and how long it takes
    # to ask (round 41). Only written down: the runner has no graphics card.
    Write-Step 'Graphics adapters'
    $cards = (Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name }) -join '; '
    Write-Host "Windows lists these display adapters: $cards"
    foreach ($try in 1..3) {
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $result = Invoke-Kodevi @('--cizim-denetimi')
        Write-Host "graphics check $try took $($clock.ElapsedMilliseconds) ms as a whole process"
        Assert ($result.Code -eq 0) 'the graphics check exits with 0'
        Assert ($result.Output -match '(yok|yalniz-yazilim|kart) in \d+ ms') 'the graphics check gives a verdict'
    }
    # The same window drawn by the software renderer, the one iced falls
    # back to on a PC whose graphics card cannot be used (D-089). It must
    # open and draw; its memory shows what Kodevi itself uses, without the
    # graphics card's share. Only written down, not checked. (Round 15
    # ran it first, before 'ornek', to time a cold start without the
    # graphics card; see D-090.)
    $env:ICED_BACKEND = 'tiny-skia'
    try { Test-Window 'yazilim-cizimi' $program $false }
    finally { $env:ICED_BACKEND = 'wgpu' }
    # Kodevi deciding on its own (round 41, D-096). With nobody choosing a
    # renderer, a start checks the graphics adapters a few seconds in and
    # keeps the answer in cizim.txt in its data folder. The runner has only
    # Windows' software stand-in, so the next start moves to the software
    # renderer by itself. Every other window in this test sets
    # ICED_BACKEND=wgpu, so they keep measuring the graphics card renderer.
    $drawFile = Join-Path (Split-Path (Split-Path $exe)) 'cizim.txt'
    Remove-Item $drawFile -ErrorAction SilentlyContinue
    Remove-Item Env:ICED_BACKEND -ErrorAction SilentlyContinue
    try {
        Test-Window 'kartsiz-ilk' $program $false
        Assert (Test-Path $drawFile) 'the first start keeps the graphics check in cizim.txt'
        $kept = (Get-Content $drawFile -Raw).Trim()
        Write-Host "cizim.txt after the first start: $kept"
        Assert ($kept -eq 'yalniz-yazilim') "the check found only a software adapter (got '$kept')"
        Test-Window 'kartsiz' $program $false $false $true
        $notes = Get-Content (Join-Path $artifacts 'acilis-kartsiz.txt') -Raw
        Assert ($notes -match '(?m)^cizim-yazilima-geciliyor ') 'the second start moved to the software renderer by itself'
        Assert ($notes -match '(?m)^cizim-denetimi-yalniz-yazilim ') 'the software-drawing copy checks the adapters again'
    }
    finally {
        $env:ICED_BACKEND = 'wgpu'
        Remove-Item $drawFile -ErrorAction SilentlyContinue
    }
    Get-Content (Join-Path $artifacts 'pencere-olcumleri.txt')
    # Typing Turkish letters into the real window (round 16).
    Test-Typing $program
    # Running a program in the real window and answering it (round 18).
    $runFile = Join-Path $smoke 'calistirma.py'
    Copy-Item (Join-Path $root 'alistirmalar/ornek-cozumler/carpim-satiri.py') $runFile
    Test-Running 'cevap' $runFile '7' $false
    # A program with a mistake: a name that was never given a value
    # (round 19). It must end with an error and show the error help card.
    $mistakeFile = Join-Path $smoke 'hatali.py'
    [IO.File]::WriteAllText($mistakeFile, "sayi = 5`nprint(toplam)`n", (New-Object System.Text.UTF8Encoding $false))
    Test-Running 'hata' $mistakeFile '' $true
    # A program that prints without stopping (round 38): many short lines,
    # then one very long line. Only the times are written down.
    $printFile = Join-Path $smoke 'cikti-cok.py'
    # The letter ş is built from its code point, as in the typing check.
    $letter = [string][char]0x015F
    [IO.File]::WriteAllText($printFile, "for i in range(20000):`n    print(`"satir`", i, `"$letter`" * 30)`nprint(`"a`" * 1000000)`n", (New-Object System.Text.UTF8Encoding $false))
    Test-OutputTiming 'cok-satir' $printFile
    # The flowchart in the real window (round 20).
    $flowFile = Join-Path $smoke 'akis.py'
    Copy-Item (Join-Path $root 'alistirmalar/ornek-cozumler/carpim-satiri.py') $flowFile
    # At least the question, the loop and the line it prints.
    Test-Flowchart 'ornek' $flowFile 3 20
    # A long program: 5,000 lines, the same kind as the speed test in
    # kodevi-akis (round 21). Only its time is written down.
    $longFile = Join-Path $smoke 'uzun.py'
    $block = 0..624 | ForEach-Object {
        "sayi$_ = int(input(`"Sayi $_`: `"))`ntoplam$_ = 0`nfor k in range(sayi$_):`n    if k % 2 == 0:`n        toplam$_ = toplam$_ + k`n    else:`n        print(`"tek`", k)`nprint(`"Toplam:`", toplam$_)`n"
    }
    [IO.File]::WriteAllText($longFile, (-join $block), (New-Object System.Text.UTF8Encoding $false))
    Assert (@(Get-Content $longFile).Count -eq 5000) 'the long program has 5,000 lines'
    Test-Flowchart 'uzun' $longFile 3 60
    # The same with the software renderer (round 41), to compare how long
    # the first chart takes to paint on a PC with no graphics card.
    $env:ICED_BACKEND = 'tiny-skia'
    try { Test-Flowchart 'uzun-yazilim' $longFile 3 60 }
    finally { $env:ICED_BACKEND = 'wgpu' }
    # How long a typed key takes to reach the screen, in a short program
    # and in the 5,000-line one (round 22). Each types into its own copy.
    $shortTyping = Join-Path $smoke 'yazma-kisa.py'
    Copy-Item (Join-Path $root 'alistirmalar/ornek-cozumler/carpim-satiri.py') $shortTyping
    Test-KeyTiming 'kisa' $shortTyping
    $longTyping = Join-Path $smoke 'yazma-uzun.py'
    Copy-Item $longFile $longTyping
    Test-KeyTiming 'uzun' $longTyping
    # The same with the software renderer (round 25): if the keys after a
    # save wait here too, the graphics card is not the cause.
    $softTyping = Join-Path $smoke 'yazma-uzun-yazilim.py'
    Copy-Item $longFile $softTyping
    $env:ICED_BACKEND = 'tiny-skia'
    try { Test-KeyTiming 'uzun-yazilim' $softTyping }
    finally { $env:ICED_BACKEND = 'wgpu' }
    # Typing while a program keeps printing (round 39): the program prints
    # as fast as it can for 60 seconds, and is stopped after the keys.
    $printTyping = Join-Path $smoke 'yazma-cikti.py'
    $printProgram = "import time`nbitis = time.time() + 60`ni = 0`nwhile time.time() < bitis:`n    print(`"satir`", i)`n    i += 1`n"
    [IO.File]::WriteAllText($printTyping, $printProgram, (New-Object System.Text.UTF8Encoding $false))
    Test-KeyTiming 'cikti-akarken' $printTyping $true
    # The same with the software renderer (round 40): the runner has no
    # graphics card, so this tells the drawing apart from Kodevi's work.
    # A fresh copy: the check above typed a comment into the first line.
    $printSoft = Join-Path $smoke 'yazma-cikti-yazilim.py'
    [IO.File]::WriteAllText($printSoft, $printProgram, (New-Object System.Text.UTF8Encoding $false))
    $env:ICED_BACKEND = 'tiny-skia'
    try { Test-KeyTiming 'cikti-akarken-yazilim' $printSoft $true }
    finally { $env:ICED_BACKEND = 'wgpu' }
    # The same with a program that only does sums and prints nothing, and
    # with one that prints a line every tenth of a second (round 40), to
    # tell a busy program apart from a lot of output.
    $sumTyping = Join-Path $smoke 'yazma-hesap.py'
    [IO.File]::WriteAllText($sumTyping, "import time`nbitis = time.time() + 60`ni = 0`nwhile time.time() < bitis:`n    i += 1`n", (New-Object System.Text.UTF8Encoding $false))
    Test-KeyTiming 'hesap-akarken' $sumTyping $true
    $slowTyping = Join-Path $smoke 'yazma-yavas.py'
    [IO.File]::WriteAllText($slowTyping, "import time`nbitis = time.time() + 60`ni = 0`nwhile time.time() < bitis:`n    print(`"satir`", i)`n    i += 1`n    time.sleep(0.1)`n", (New-Object System.Text.UTF8Encoding $false))
    Test-KeyTiming 'yavas-cikti' $slowTyping $true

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

    # A student's choices and a program of theirs, from before the update
    # (round 107): the update must keep both, and uninstalling must keep
    # the program.
    Write-Step "Settings and a program from before the update"
    Stop-Kodevi
    $settings = Join-Path $install 'ayarlar.toml'
    $before = if (Test-Path $settings) { [IO.File]::ReadAllText($settings) } else { '' }
    $rest = ($before -split "`r?`n" | Where-Object { $_ -notmatch '^\s*(tema|kod-boyutu)\s*=' }) -join "`n"
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    [IO.File]::WriteAllText($settings, "tema = `"gece`"`nkod-boyutu = 18.0`n$rest", $utf8)
    $programs = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'Kodevi'
    New-Item -ItemType Directory -Force -Path $programs | Out-Null
    $kept = Join-Path $programs 'guncellemede-kalan.kdv'
    $keptText = "# Guncellemede ve kaldirmada kalmali.`nprint('merhaba')`n"
    [IO.File]::WriteAllText($kept, $keptText, $utf8)
    $keepSettings = {
        param([string]$when)
        $text = [IO.File]::ReadAllText($settings)
        Assert ($text -match '(?m)^tema\s*=\s*"gece"') "the chosen theme is kept $when"
        Assert ($text -match '(?m)^kod-boyutu\s*=\s*18(\.0)?\s*$') "the chosen code size is kept $when"
    }
    $keepProgram = {
        param([string]$when)
        Assert (Test-Path -LiteralPath $kept) "the student's program is still in Belgeler\Kodevi $when"
        Assert ([IO.File]::ReadAllText($kept) -eq $keptText) "the student's program is unchanged $when"
    }

    # 4 ------------------------------------------------------------------
    Write-Step "The window downloads $versionB and applies it when closed"
    # A fresh check is due: forget the time of the last check.
    Remove-Item (Join-Path $install 'son-guncelleme-denetimi.txt') -ErrorAction SilentlyContinue
    $env:KODEVI_GUNCELLEME_ADRESI = $releases
    # Kodevi writes its own steps here: when it sees the update is ready,
    # when the close arrives and whether it started the update (round 17).
    $closeSteps = Join-Path $artifacts 'guncelleme-kapanis.txt'
    Remove-Item $closeSteps -ErrorAction SilentlyContinue
    $env:KODEVI_ACILIS_SURELERI = $closeSteps
    try {
        $window = Start-Process -FilePath $exe -PassThru
    }
    finally {
        Remove-Item Env:KODEVI_GUNCELLEME_ADRESI -ErrorAction SilentlyContinue
        Remove-Item Env:KODEVI_ACILIS_SURELERI -ErrorAction SilentlyContinue
    }
    $packages = Join-Path $install 'packages'
    $showSteps = {
        Write-Host "Kodevi's own steps:"
        if (Test-Path $closeSteps) { Get-Content $closeSteps | ForEach-Object { Write-Host "  $_" } }
        Write-Host "packages folder:"
        Get-ChildItem $packages -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "  $($_.Name)" } # folders have no size
    }
    Wait-Until {
        @(Get-ChildItem $packages -Filter "*$versionB*full.nupkg" -ErrorAction SilentlyContinue).Count -gt 0
    } 120 "the open window downloaded $versionB in the background"
    # The file can appear a moment before Kodevi itself knows; a student
    # sees the update only after that. Wait for Kodevi's own word.
    Wait-Until {
        (Test-Path $closeSteps) -and ((Get-Content $closeSteps -Raw) -match '(?m)^guncelleme-hazir ')
    } 30 "the window knows $versionB is ready"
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
    try {
        Wait-Until { (Get-InstalledVersion) -eq $versionB } 120 "Kodevi $versionB is installed after closing"
    }
    finally {
        & $showSteps
    }

    # 5 ------------------------------------------------------------------
    Write-Step "Kodevi $versionB"
    Stop-Kodevi
    $result = Invoke-Kodevi @('--surum')
    Assert ($result.Output -match "kodevi $([regex]::Escape($versionB))") "the new program runs"
    Assert ($result.Output -match "installed $([regex]::Escape($versionB))") "--surum reports $versionB"
    $result = Invoke-Kodevi @('--guncelle') @{ KODEVI_GUNCELLEME_ADRESI = $releases }
    Assert ($result.Code -eq $UP_TO_DATE) "$versionB is up to date"
    Assert (Test-Path -LiteralPath $uninstaller) "the uninstall entry is still there after the update"
    Test-KdvKeys $true 'after the update'
    & $keepSettings 'after the update'
    & $keepProgram 'after the update'

    # 6 ------------------------------------------------------------------
    Write-Step 'Uninstall'
    $uninstall = Start-Process (Join-Path $install 'Update.exe') -ArgumentList @('--silent', 'uninstall') -Wait -PassThru
    Assert ($uninstall.ExitCode -eq 0) "uninstall exits with 0 (got $($uninstall.ExitCode))"
    Wait-Until { -not (Test-Path $exe) } 60 'kodevi.exe is removed'
    Assert (-not (Test-Path $shortcut)) 'the Start menu shortcut is removed'
    Assert (-not (Test-Path -LiteralPath $uninstaller)) 'the uninstall entry is removed'
    Test-KdvKeys $false 'after uninstalling'
    & $keepProgram 'after uninstalling'
    Remove-Item -LiteralPath $kept -ErrorAction SilentlyContinue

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
