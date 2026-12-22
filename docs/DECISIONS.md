# Decisions

One short entry per real choice: what was chosen, why, and what was rejected.
Newest entries at the bottom.

## D-001 Setup questions answered with defaults (2026-12-09)

The six setup questions were not answered before work started, so the
defaults from the brief are used until the user corrects them:

1. School PCs: Windows 10 or 11, 64-bit only. No 32-bit (`i686`) build yet.
2. GitHub user: `Umvtt` (the owner of the repository this project lives in).
3. License: MIT.
4. Flowchart symbols: the standard set in section 9 of the brief (one
   parallelogram for both input and output).
5. `turtle` and `tkinter`: yes, they must work, so the bundled Python must
   include Tk (decided in M2).
6. Code signing: none for now. SmartScreen will be explained in the docs.
   Nothing will be bought or applied for without asking.

## D-002 Commit identity (2026-12-09)

At the user's request, commits are authored as the user's GitHub account,
not as Claude. To keep the author's real email private, commits use the
GitHub "noreply" address of the account. This is set in this repository's
local git config only; global git settings were not changed. Commit signing
is off in this repository (the only signing key available here belongs to
the build environment, not to the user).

## D-003 UI toolkit: iced 0.14 (Phase 0 spike) (2026-12-09)

**Chosen:** iced 0.14 with the wgpu renderer and its built-in automatic
fallback to the tiny-skia software renderer.
**Rejected:** egui (immediate mode redraws every frame, which costs CPU on
weak PCs and makes a structured widget tree harder), Slint (GPL or a special
license, awkward for an MIT project).

Spike (`spikes/phase0`), measured headless on the **software renderer** on a
fast 4-core Linux cloud VM at 1366×768. It is not a weak school PC, so treat
these as best-case numbers:

| Test | Result |
| --- | --- |
| 5,000-line Python file: load into the text widget | 70 ms |
| First frame of that file (layout + draw + raster) | 71 ms |
| Typing in line 2,510 of 5,000, per key (two UI passes + raster) | median 9.7 ms, worst 14.5 ms |
| Turkish letters typed (`ğüşıöç İ`) | OK |
| AltGr characters sent as Ctrl+Alt + text (`{[]}\|@~₺`) | OK, inserted |
| Canvas with 200 boxes, Turkish labels, orthogonal arrows: pan | median 18.9 ms, worst 26.9 ms |
| Same canvas: zoom | median 21.4 ms, worst 24.4 ms |
| Editor frame at 150 % scale | 17.9 ms |
| Memory after all tests | 87 MB |

Conclusions:
- Typing is well inside the 16 ms budget here; on a PC 3 to 4 times slower it
  will be close. The real editor (M1) draws only visible lines from our own
  rope buffer, which should be cheaper than iced's general text editor.
- The canvas will be too slow on a weak PC if it redraws everything on every
  pan. M5 must cache geometry, draw only visible symbols, and translate
  cached geometry while panning.
- Not verified: a real window. Running one needs the `libxkbcommon-x11`
  system library, which is not installed in this environment, and the rules
  say to ask before installing system software. The Windows CI job builds the
  real app; a real window on Windows has not been seen yet.

## D-004 Fonts from npm, converted without loss (2026-12-09)

GitHub release downloads are blocked in the build environment, so the fonts
come from the official npm packages (`@ibm/plex-sans` 2.0.0 and
`jetbrains-mono` 1.0.6, which carries JetBrains Mono 2.242). These ship only
WOFF/WOFF2, so they were unpacked to TTF with `fontTools`. Unpacking WOFF2
is lossless (the font data is unchanged), so the OFL "Reserved Font Name"
rule does not apply. Every Turkish letter was checked in each file.

Bundled: IBM Plex Sans Regular, Medium, SemiBold; JetBrains Mono **NL**
Regular, Bold. The NL ("no ligatures") variant makes "ligatures off" the
default without needing font-feature support in the text engine. A
ligatures setting can bundle the normal variant later.

JetBrains Mono has no `₺` glyph. The text engine falls back to IBM Plex Sans
for it, which renders correctly (seen in the spike pictures).

## D-005 Text catalog: TOML plus a `t!` macro (2026-12-09)

All user-visible text is in `crates/kodevi-i18n/locales/tr.toml`, read with
`t!("key")` or `t!("key", name = value)`. TOML was chosen over Fluent (`.ftl`)
because it is simpler for students to edit and needs no extra dependency;
plural rules are not needed in Turkish UI text. A test scans every crate's
source for `t!` calls and fails on missing keys, unused keys, and wrong
placeholders.

## D-006 Turkish sorting and case by hand, not ICU (2026-12-09)

`tr_upper`, `tr_lower` and Turkish alphabetical order are small, tested,
hand-written functions. ICU4X would add a lot of data and code for what file
names and command names need. The sort also compares digits by value
(`ödev 2` before `ödev 10`), like Windows Explorer.

## D-007 Theme tokens in their own crate (2026-12-09)

`assets/theme.toml` holds every color, size and timing. A small UI-free
crate, `kodevi-theme` (not in the original crate table), parses it and checks
WCAG AA contrast for every text/background pair in a normal `cargo test`. The
check failed on the first palette (11 pairs) and drove these changes:

- A separate `accent_text` token: the brand accent (`#E0674A`) stays as the
  fill of primary buttons and the focus ring, and a slightly lighter (dark
  theme) or darker (light theme) accent is used when the accent is text.
- Small shifts to error, success, info, selection and comment colors.

The high-contrast theme is dark only (pure black). A light high-contrast
theme can come later if a teacher asks.

## D-008 Native window frame, themed by Windows dark mode (2026-12-09)

The window keeps the normal Windows title bar instead of a drawn one, so drag,
snap, minimize, maximize and close always behave like every other window.
iced tells Windows whether the theme is dark or light, so the title bar
follows the theme. Exact charcoal title bar color (Windows 11 DWM caption
color) can be added later in one small, documented `unsafe` module.

## D-009 Icons: Lucide (2026-12-09)

Lucide (ISC license, one stroke style), from the `lucide-static` npm package,
tinted with theme colors at draw time. Only the icons in use are copied into
`assets/icons/`.

## D-010 Logo (2026-12-09)

A house whose two roof slopes are the upper arms of `<` and `>`; their short
lower arms are the eaves. The door is a text cursor. Kiremit roof, light walls,
charcoal tile. Generated to PNG and a 7-size `.ico` by `cargo xtask icon`.

## D-011 Crates are added when their milestone starts (2026-12-09)

Only crates with real code exist: `kodevi-i18n`, `kodevi-theme`,
`kodevi-python`, `kodevi-ui`, `kodevi-app`. The others in the brief's table
(`-editor`, `-hata`, `-akis`, `-runner`, `-update`) arrive with their
milestones instead of as empty folders.

## D-012 Richer workbench shell already in M0 (2026-12-09)

The user found a minimal first screen "way too basic" and asked for a much
stronger design. So M0 already shows the real workbench layout from section 6:
activity bar, side panel (files, search, flowchart, problems, settings), tabs,
a read-only syntax-colored code view for six example programs, the bottom
panel, and a status bar. Rules followed:

- Nothing pretends to work. Actions that arrive later ("Yeni dosya",
  "Klasör aç", "Akış diyagramı çiz") carry a "Yakında" badge. Empty panels say
  what will appear there.
- What works: opening examples in tabs, closing tabs, Turkish-aware search in
  the examples, theme switching (three live theme previews), code font size,
  keyboard shortcuts (Ctrl+Shift+E/F/A/M, Ctrl+, Ctrl+J, Ctrl+W, Ctrl+Tab,
  Ctrl + plus/minus/0). No shortcut uses Ctrl+Alt (AltGr on Turkish keyboards).
- The welcome screen has a roadmap card that marks M0 done and the editor next.

## D-013 Interim line-based highlighter (2026-12-09)

`kodevi-python` has a small hand-written, never-failing Python highlighter so
the code view has real colors now. tree-sitter arrives in M1 for the syntax
tree, scopes and error checks; the highlighter can then switch to it.

## D-014 Snapshots in git: only the 1366×768 / 100 % set (2026-12-09)

`cargo xtask snapshots` renders 5 screens × 3 themes × 2 sizes × 2 scales =
60 pictures with the software renderer. Only the 15 at 1366×768 and 100 % are
committed to `docs/ekran-goruntuleri/` (about 1.6 MB); the other 45 are built
by CI and uploaded as an artifact, to keep the repository small.

## D-015 Update experience (user request, for M6) (2026-12-09)

The user asked for the updater to (a) show a prompt on launch when a new
version is ready, and (b) stay visible as a small, simple item in the UI. Plan
for M6: a calm, dismissible prompt at startup ("Yeni sürüm hazır", with
"Şimdi güncelle" and "Sonra"), plus a persistent update indicator in the
status bar that opens the same prompt. It never interrupts typing or a running
program. If the user meant the Windows system tray (notification area), that
needs a tray-icon dependency and is asked about before M6.

## D-016 Developer command-line messages stay in English (2026-12-09)

`kodevi --snapshot` and `--yazilim-cizimi` are developer and IT tools, so
their error messages are in English like the rest of the developer docs. The
release build has no console window, so students never see them.

## D-017 Installer and updates: Velopack (2026-12-10)

Velopack 1.2.161 (MIT; Rust crate plus the `vpk` packing tool, pinned to the
same version). It gives a per-user installer with no admin rights, delta
updates with SHA-256 checks, and safe apply-on-exit, all from one Rust crate. Alternatives: an MSI/WiX installer plus a hand-written updater
(much more code to get right), cargo-packager-updater (needs a separate
signing key setup, no deltas), Inno Setup (installer only). Cost: the crate
pulls in ureq, rustls with aws-lc-rs and webpki-roots; webpki-roots is
CDLA-Permissive-2.0, added to `deny.toml`.

## D-018 Update feed: `releases/latest/download`, no staging id (2026-12-10)

Kodevi reads `https://github.com/Umvtt/kodevi/releases/latest/download/`
with Velopack's plain HTTP source, not its GitHub source. The GitHub source
uses `api.github.com`, which allows 60 requests an hour per IP: a classroom
behind one school IP would run out. "latest" also skips drafts and
pre-releases, so only a published release reaches students. Velopack's random
per-install staging id is dropped (`PrivateSource`): Kodevi has no staged
rollouts and sends nothing that identifies an installation.

## D-019 How updates are applied (2026-12-10)

Implements D-015. Auto-apply on startup is off. When a downloaded update waits,
a non-blocking card appears at the bottom right on launch (or as soon as the
download finishes), and a "Güncelleme hazır" item stays in the status bar.
"Yeniden başlat ve güncelle" applies it now; otherwise it is applied quietly
when the window closes (the close request goes through Kodevi). The user's
"tray" request is read as this status-bar item; a Windows notification-area
icon was not added (it would need another dependency and Kodevi is not a
background app). Checks run at most daily, 3 s after start, on a worker
thread; failures retry after 15 min, 1 h, then every 4 h, and are only shown
in the settings panel, never as a pop-up.

Note for M1: the restart button ends the process at once
(`apply_updates_and_restart` calls `exit(0)`), and the close request applies
the update before exiting. Once Kodevi can edit files, both must first save or
ask about unsaved work.

## D-020 Releases are drafts; pushed tags build them (2026-12-10)

`.github/workflows/release.yml` builds and uploads a tagged version as a
**draft** release with `vpk upload github` (no `--publish`). A person
publishes it by hand, as the master prompt requires. Releases are started from the Actions
tab ("Run workflow" on main); the tag for the version in Cargo.toml is
created when the release is published. The workflow no longer runs on tag
pushes: publishing creates the tag, and that started a second build of the
same version (seen with v0.1.0). The Setup.exe's own
error dialogs come from Velopack and may be in English; this is accepted for
now.

## D-021 End-to-end update test in CI (2026-12-10)

`packaging/e2e-update-test.ps1` runs on `windows-latest` for every push: it
installs version A silently, checks failure paths, packs A+1, starts the
installed A window with a local feed, waits for the background download,
closes the window with `CloseMainWindow` (the same message as clicking X),
checks A+1 is installed, then uninstalls. The "restart now" button uses
Velopack's `apply_updates_and_restart`, which the test does not press.

## D-022 zip advisories under Velopack are ignored, narrowly (2026-12-10)

velopack 1.2.161 depends on zip 8.6, which has eight RustSec advisories. The
only Velopack with zip 9 is 1.3.39-g8d2844f, a pre-release build; putting a
pre-release updater in front of students is the bigger risk, because a broken
updater cannot fix itself. Checked in velopack's source: zip is compiled with
`deflate` only (no AES, no legacy decoders), entries are read by index into
paths Velopack picks, and `ZipArchive::extract` / `ZipStreamReader` are never
called, so none of the eight affected code paths is used. The archives are
Kodevi's own SHA-256-checked packages. The IDs are listed in `deny.toml` and
`.cargo/audit.toml`; remove them when a stable velopack with zip 9 ships.

## D-023 Release page: Setup.exe and Portable.zip only (2026-12-10)

The user wants each version's release to show only `Kodevi-win-Setup.exe`
and `Kodevi-win-Portable.zip` (D-023 first read their message as "no
portable"; that was a misreading and is reverted). The update files
(`releases.win.json`, `*.nupkg`) move to a fixed pre-release tagged
`guncellemeler` (the "update channel", never marked latest), and
`FEED_URL` points there from 0.1.1 on. `guncelleme-kanali.yml` moves them
only when a person publishes a version, so D-020's "nothing before Publish"
still holds. Cost: 0.1.0 read `releases/latest/download`, so a 0.1.0
install does not find 0.1.1 by itself and needs one reinstall; 0.1.0 was
public for about an hour. D-018's reasoning (no API rate limit) holds for
the new address too.

## D-024 A version bump on main publishes the release (2026-12-10)

Replaces the "a person presses Run workflow and Publish" part of D-020. The
project owner asked that releases need no clicks from them. This session
cannot push tags or write through the GitHub API (both refused by its
proxy), but it can push to main. So `release.yml` now also runs on pushes
to main that change Cargo.toml: a small job reads the version and does
nothing if release `v<version>` already exists (it fails if a leftover
draft exists). Otherwise it tests, builds, packs, uploads a draft, checks
the draft has Setup.exe, Portable.zip, the full package and the feed, and
publishes it with `gh release edit --draft=false --latest`. A release
published with the workflow's own token does not start other workflows, so
`release.yml` calls `guncelleme-kanali.yml` directly (`workflow_call`).

The master prompt's rule still holds: the version in Cargo.toml is bumped
only after the project owner says yes in the conversation. That commit is
the "Publish" button now. "Run workflow" by hand still works as a retry.
Nothing may be pushed to main while a release runs: the release's token
cannot create its tag on a commit whose workflow files differ from main's.

## D-025 The text engine, `kodevi-editor` (2026-12-10)

Our own engine, as the brief asks, so the window draws only visible lines.

- `ropey` 1.6 for the text, with its Unicode and CR line-break features off:
  inside the editor every line ends with `\n`. Files are converted on load
  and written back with their own line ending (mixed files are written with
  the most common one). Positions are `char` indices.
- Every command works on all cursors. Undo groups are natural steps: a word
  of typing, a run of Backspaces, or one command; moving the cursor or saving
  ends a step. At most 10,000 steps per file.
- Python-aware typing: indent after `:` (comments ignored), one level less
  after `return`/`pass`/`break`/`continue`/`raise`, Enter between brackets,
  smart Backspace, auto-closed brackets and quotes with skip-over and wrap.
- Search ignores case the Turkish way and folds `i ı I İ` together, so
  `isim` finds `İsim` and `ISIM` from any keyboard. Regular expressions use
  `regex-lite` (small, rust-lang, MIT/Apache) rather than `regex`.
- Encodings: UTF-8 (with or without BOM), UTF-16 with BOM, and
  Windows-1254 by a hand-written table rather than `encoding_rs`, to keep
  the dependency count low. Unassigned 1254 bytes map to C1 controls, so
  every byte round-trips. Files with NUL bytes are refused as binary; files
  over 10 MB open only after the student agrees.
- Saving writes a temporary file next to the target, flushes it, then
  renames it over the target, so a power cut leaves the old or the new file.
- Highlighting stays with the hand-written line highlighter in
  `kodevi-python` for now (no C compiler needed, never fails on broken code).
  tree-sitter is still the plan for scopes and the error helper (M3/M4) and
  is decided there, not in M1.

## D-026 Notes from the owner for later (2026-12-10)

- **M2:** a separate uninstaller (like `uninstall.exe`). Today Kodevi is
  removed from Windows' "Uygulamalar" list (Velopack registers it there).
  Plan: a "Kodevi'yi kaldır" Start menu entry and a button in Ayarlar that
  run Velopack's uninstall, so students and teachers find it without the
  Windows settings.
- **UI simpler for students** (applies from M1 on): fewer things on screen
  at once, plain Turkish words instead of icons alone, one obvious next step
  (Yeni dosya, Aç, Çalıştır), advanced panels hidden until needed.
- **Its own look, not VS Code's.** The owner says the layout reads as a copy
  of VS Code (activity bar, side panel, tabs, bottom panel, status bar). A
  redesign pass comes once the editor works, so the new design is built on
  the real editor and not done twice.

## D-027 The code view in the window (2026-12-10)

- A custom iced widget (`kodevi-ui/src/code_view.rs`) draws only the
  visible lines of the rope, token by token from the line highlighter, with
  line numbers, current line, selections, indent guides and matching
  brackets. It turns input into actions; the app applies them to the
  `Editor`. Scroll offsets live in the app's `Document`, so the app can keep
  the cursor in view after every command.
- Character cells are 0.6 em (JetBrains Mono). Text in other scripts or
  emoji, drawn by fallback fonts, may be wider than a cell; the cursor can
  drift on such lines. Accepted for now.
- The cursor does not blink: blinking needs a timer that wakes the program
  twice a second, and Kodevi must stay idle on weak PCs.
- Keys the editor does not use (Ctrl+S, Ctrl+W, Ctrl+Tab, ...) are left
  uncaptured, so the app's shortcut subscription sees them. While a question
  box is open the editor ignores keys; Esc closes the box.
- File dialogs are Windows' own through `rfd` (MIT), as a Windows-only
  dependency with default features off; Linux builds (CI) get no dialogs.
  Reads and writes run in tasks, not in the UI thread's update.
- A save captures a history mark first (`Editor::begin_save`), so typing
  during a slow save stays "unsaved".
- When a file's own encoding cannot store a typed character (an emoji in a
  Windows-1254 file), the file is saved as UTF-8 and the student is told.
  Asking first would mean a save that fails half the time for beginners.
- An app-level simulator (`snapshot::simulator`) sends real keyboard and
  mouse events through the widget tree and the shortcut handler; the tests
  use it, because this environment cannot open a real window.

## D-028 Find, replace and go to line (2026-12-10)

- One bar above the code (`kodevi-ui/src/find.rs`), for find (Ctrl+F),
  find and replace (Ctrl+H) or go to line (Ctrl+G). It is a row inside the
  code area, not a floating box, so it never covers code. Esc closes it and
  puts the keyboard back in the editor.
- Without "Büyük/küçük harfe dikkat et" the search folds I, İ and ı to i, so
  a student who types "sayi" also finds "sayı" and "SAYI". Students mix the
  dotless ı up often; finding too much is better than missing a line.
- Matches are found again after every change while the bar is open. Measured
  on the cloud VM: 1.3 ms in a 5,000-line file, 8 ms in a 1 MB file (10,000
  matches, the cap). This fits the 16 ms key budget for school-size files.
  If weak PCs lag on big files, the search can move off the key path then.
- "Tümünü değiştir" is a single undo step. Regex replacements may use `$1`.

## D-029 Recovery copies of unsaved work (2026-12-10)

- Every window has a session folder, `kurtarma/<time>-<pid>-<n>/`, in Kodevi's
  data folder: next to `current` for an installed or portable Kodevi (the
  folder that holds `Update.exe`), like the update clock, so updates keep it
  and uninstalling removes it. Other runs (development, Linux) use
  `%LOCALAPPDATA%\Kodevi` or `~/.local/share/kodevi`. Nothing is sent
  anywhere; no network request is added.
- After every update the app hands the rope of each changed file to a writer
  thread. A rope clone shares its nodes, so this costs almost nothing on the
  UI thread. The thread writes the newest text at most 2 s after the first
  waiting change (atomic write with `sync_all`, the same as a real save), so
  a power cut loses at most about 2 seconds. With nothing changed nothing
  wakes up: no timer, idle CPU stays at zero. A saved, undone-to-saved or
  closed file's copy is deleted.
- The copy is UTF-8 text after a short header (name, path, encoding, line
  ending, example). The original encoding comes back with the file, so
  saving after a restore writes what a normal save would.
- Telling a crash from a window that is still open: the session holds a lock
  on `oturum.kilit` (`File::try_lock`, Rust 1.89, so `rust-version` is now
  1.89). The system drops the lock when the process ends, even when it is
  killed. At start, folders whose lock can be taken and that hold copies are
  offered: "Geri getir", "Kopyaları sil" or "Sonra karar ver" (the copies
  stay and are offered again next time). Empty abandoned folders are removed.
- Restored files open as unsaved (`Editor::mark_unsaved`), with their old
  path, so Ctrl+S writes them back where they were. The old folder is
  removed only after this window has written its own copies.
- A clean exit (closing with nothing unsaved, or choosing "Kaydetmeden
  kapat") deletes the session folder. Before applying an update and
  restarting, the waiting copies are written first.
- Release builds abort on panic, so Drop does not run then. A panic hook
  asks the writer to write what it holds (waiting at most 2 s) before the
  process ends. Tested with an unwinding panic in a unit test; an abort in
  a release build was not tested.
- The unit tests (crash, clean exit, lock held by a live window, delay,
  panic) run on Linux and in the Windows CI job. Not tested yet: a real
  power cut or a killed process, and the data folder of a real installed or
  portable copy.

## D-030 Settings, open files and recent files are remembered (2026-12-10)

- Two small TOML files in the data folder of D-029: `ayarlar.toml` (the
  chosen theme, the code size) and `oturum.toml` (open files in tab order,
  the front tab, the eight most recent files). A missing or broken file
  means defaults, never an error box. Settings that equal the default are
  not written, so a later default change reaches everyone.
- After every update the app compares what the files should hold with what
  it last wrote and hands changed bytes to the recovery writer thread, which
  writes them at once (atomic write). The UI thread never touches the disk.
  While last session's files are still loading, the session file is not
  written, so a crash at start cannot empty it.
- At start the open files load in one background task, in tab order. A file
  that is gone is skipped silently; the front tab comes back if it opened.
  Reopening does not reorder the recent list. A recent file that cannot be
  opened any more is dropped from the list after its error notice.
- Only files with a path are remembered. Unsaved new files and edited
  examples are covered by the recovery copies instead.
- If a recovered copy belongs to a file that reopened unchanged, the copy
  goes into that tab as one edit, so Ctrl+Z shows what is on disk.
- The paths stay on the PC. They can contain the Windows user name; nothing
  in these files is sent anywhere.

## D-031 Incremental highlighting, large files, files changed on disk (2026-12-11)

- `Document::refresh` used to redo the highlighter state and width of every
  line after each key: 25 ms in a 1 MB file, over the 16 ms budget. The
  editor now reports the changed region (`Editor::take_dirty`: an unchanged
  prefix and suffix, taken from the inverse change sets, merged across
  edits, undos and redos). The document redoes widths for the changed lines
  and highlighter states from the first changed line until the state equals
  the stored one past the change. A random test compares the result with a
  full refresh after every edit, undo and redo.
- Files over 10 MB ask "Yine de açılsın mı?" instead of being refused.
  Files over 64 MB never open (`HUGE_FILE`): too much for a weak PC's
  memory, and the wrong tool. Files that were open last session reopen
  without asking again.
- When the window comes to the front, a background task compares each open
  file's size and modified time with what Kodevi last read or wrote.
  Unchanged tabs reload quietly (one Ctrl+Z step, notice). Tabs with unsaved
  changes ask "Benimkini tut" / "Diskteki hâli aç", one file at a time; Esc
  keeps the student's text. A deleted file becomes unsaved, so closing asks
  and saving recreates it. No polling and no file watcher: nothing runs
  while Kodevi is in the background, and focus is when the student comes
  back from the other program.
- Known gap: if the window gets focus while Kodevi's own save is still being
  written, and the student typed meanwhile, the question can appear for
  Kodevi's own save. Rare; the answer "Benimkini tut" is safe.

## D-032 Indent and auto-close settings (2026-12-11)

- One setting for all files, in Ayarlar > Yazarken: 4 spaces (default, as
  PEP 8 says), 2 spaces or a tab, and whether brackets and quotes close by
  themselves. Saved in `ayarlar.toml` only when not the default.
- Kodevi does not guess a file's indentation from its content yet. A file
  indented with tabs keeps its tabs, but Tab inserts the chosen setting.
  Guessing can come later if students mix them up in practice.

## D-033 Command palette doubles as the shortcut sheet (2026-12-11)

- Ctrl+Shift+P (as in other editors) and F1 (the key students try for help)
  open one box: a field and every command with its key caps. Typing filters
  by every word, with Turkish case folding, so "satir" finds "Satıra git".
  Commands also carry extra words ("kopyala" finds "Satırı çoğalt").
- No separate cheat-sheet window: the palette with nothing typed is the
  list of shortcuts, and running a command from it teaches its key.
- Editing commands are listed only when a file is open. Up and down are
  read from all key events while the palette is open, because its text
  field has the keyboard. Running a command gives the editor the keyboard
  back first, so find and go to line can take it after.

## D-034 Open folder and file tree (2026-12-11)

- "Klasör aç" (Ctrl+Shift+O, the welcome tab, the palette, or dropping a
  folder on the window) shows one folder at a time in the Dosyalar panel,
  above the bundled examples. Students keep a folder per assignment or per
  week; one folder is enough, and no workspace files are written into it.
- Each folder is read only when it is expanded, in the background, and at
  most 1,000 entries are listed, so a downloads folder or a whole USB stick
  cannot freeze a weak PC. Hidden entries (names starting with a dot) and
  `__pycache__` are left out. Folders come first, then files, in Turkish
  alphabetical order ignoring case.
- No file watcher: the open folders are read again when the window comes
  to the front (as in D-031) and after a save into one of them.
- The open folder is saved in `oturum.toml` (`klasor`) and comes back at the
  next start, unless it is gone (a USB stick that was taken out). Which
  subfolders were expanded is not saved.
- Not yet: creating, renaming or deleting files from the tree. The student
  uses "Farklı kaydet" or Windows Explorer for now; this can come with the
  uninstaller and other M2 work if students ask for it.

## D-035 Kodevi's own look: labelled rail, top actions, cards (2026-12-12)

The first layout followed VS Code closely (icon-only activity bar, flat tab
strip with an accent line, uppercase panel titles, hairlines everywhere),
and students meeting an editor for the first time had to guess what the
icons meant. The new frame keeps the same places but changes how they read:

- The rail on the left is wider (72 px) and every item has its name under
  the icon ("Dosyalar", "Ara", "Akış", "Hatalar", "Ayarlar"). The open
  panel's item gets a soft accent fill instead of a side bar.
- The top row holds the open files as rounded pills, and on the right a
  "Kaydet" button and a big accent "Çalıştır" button (F5). These are the two
  things a student does most, so they are always visible, in the same place,
  with words. Until running code arrives (M2), Çalıştır explains that it is
  coming in the next version instead of doing nothing.
- The code and its output are rounded cards on the window background, with
  no dividing lines between the rail, the panel and the status line. Panel
  titles are in normal case.
- Many open files scroll sideways in the top row, so the buttons never move.

## D-036 Running a student's program (2026-12-12)

- Çalıştır (F5) runs the file in front; Durdur (Shift+F5, the same button
  while running) stops it. A file with unsaved changes is saved first. A
  file that was never saved (a new file, an example) runs from a copy in
  the data folder (`calistir/kopya/`), so trying an example never asks for
  a file name.
- Kodevi starts Python on `kodevi_runner.py` (shipped inside Kodevi, written
  to `calistir/` before a run) with `-I -X utf8 -u -B`: no `PYTHON*`
  variables, UTF-8, unbuffered, no `__pycache__` in the student's folder.
  The wrapper runs the file as `__main__` in its own folder, replaces
  `input()`, and reports an unhandled error as structured data (type,
  message, the frames in the student's files only, Python's text).
- The side channel is stderr: a wrapper message is one line starting with
  the ASCII record separator and a random 128-bit nonce made for each run.
  The program's `print` goes to stdout and cannot reach this channel; text
  it writes to stderr cannot guess the nonce, so it stays text. This avoids
  extra handles or files and works the same on every system.
- The child gets a clean environment (only what Windows, Python and a
  GUI window need), no console window, and below-normal priority, so an
  endless loop never makes typing slow. Paths are separate arguments.
- The Çıktı panel streams output, keeps the last 1,000 lines, understands
  `\r` and strips ANSI color codes. The answer typed for `input()` appears
  after the prompt in the accent color. Status: "Çalışıyor…", "Program bitti
  • 0,42 sn", "Hata ile bitti", "Durduruldu".
- Not done yet: the "uzun süredir çalışıyor" notice, the gentle
  İpucu before `os.remove` or `subprocess`, and the error card and variable
  snapshot of the Hata Yardımcısı (M3). Python is bundled since D-037.

## D-037 The bundled Python (2026-12-12)

- Kodevi ships Python 3.15.3, the newest stable version; Python's own
  documentation for 3.15 says it "supports Windows 10 and newer", which is
  Kodevi's oldest target (D-001). 3.16 is still an alpha.
- The build is python-build-standalone's `x86_64-pc-windows-msvc`
  `install_only_stripped` (release 20261211), not python.org's embeddable
  package, because it includes tkinter and Tcl/Tk 9.0, so `turtle` works.
  `runtime/python.psd1` pins the file and its SHA-256 (checked against the
  release's `SHA256SUMS`); `runtime/fetch-python.ps1` downloads it, refuses
  a different file, trims it and adds the license texts. The release
  workflow puts it in `python/` next to `kodevi.exe`; Windows CI runs the
  runner tests with it and opens a Tk window.
- Trimmed: pip, ensurepip, venv, IDLE, C headers and import libraries,
  CPython's test extension modules and the Tk demos: 71 MB becomes about
  46 MB, about 16 MB compressed, so the installer stays near 33 MB (target:
  under 50 MB). The precompiled `.pyc` files stay (+2 MB compressed): with
  `-B` nothing is written, so without them every run would compile the
  standard library modules it imports again, which is slow on a weak PC.
- The install-only archive's `LICENSE.txt` lacks the texts of most bundled
  libraries, so they come from the same release's full archive and live in
  `runtime/licenses` (only the libraries in the Windows build).
- Kodevi looks for `python/python.exe` next to itself first, then for a
  Python on the `PATH` (useful while developing). Choosing another Python in
  Ayarlar comes later.
- The download happens only when Kodevi is built, never in the app: Kodevi
  still makes no network requests besides the update check.

## D-038 Job Object and memory limit (2026-12-12)

- On Windows every run is put in its own Job Object that ends all its
  processes when closed. Durdur, and the end of a run, close it, so a
  program the student's program started (a `subprocess`, a second window)
  never stays running in the background. Python takes tens of
  milliseconds to start, so the process is in the job long before student
  code runs.
- Memory: while a program runs, Kodevi looks at its private committed
  memory every 150 ms and stops it above 1 GB ("Bellek sınırı aşıldı", with
  a hint about a list growing in a loop), so a runaway program cannot
  freeze a 2 GB school PC. The brief's "50 % of free memory" needs a Windows
  call that is not available without `unsafe` code; 1 GB is its upper end.
- The job comes from `win32job` (MIT OR Apache-2.0, 15 KB; its `windows`
  and `thiserror` dependencies were already in the tree), so Kodevi itself
  still has no `unsafe` code. Its limit fields are private, so the memory
  check is a poll, not a job memory limit.
- Elsewhere (development, Linux CI) there is no job; the memory check reads
  `/proc`, so the limit is tested on Linux too. The Windows parts are tested
  in Windows CI.


## D-039 "Uzun süredir çalışıyor" and the İpucu for risky code (2026-12-12)

- Long runs: the runner counts the processor time a program has used since
  it last wrote anything (Windows: the Job Object's accounting, so programs
  it started count too; Linux: `/proc/<pid>/stat`). After 5 s of quiet with
  at least half of that time spent working, it sends one `LongRunning`
  event; the Çıktı panel then says the program may be in an endless loop
  and offers Durdur. A program that sleeps or waits for `input()` uses
  almost no processor time and is never reported. Printing clears the
  notice and starts a new quiet stretch.
- Pointing at the hot line and the loop's variables (section 8) is left to
  the Hata Yardımcısı milestones: it needs the wrapper to sample the
  program, and the notice is useful without it.
- Risky code: before a run, `kodevi_python::risky` looks outside strings
  and comments for `os.remove`, `os.unlink`, `os.rmdir`, `os.removedirs`,
  `shutil.rmtree`, `Path(...).unlink()/.rmdir()`, `os.system`, `os.popen`,
  `os.startfile`, `os.exec*`/`os.spawn*` and `subprocess`, including
  `from os import remove`. `liste.remove(x)` is not matched.
- When something is found, the Çıktı panel shows an İpucu with the line
  instead of running at once: "Yine de çalıştır" (or F5 again) runs it,
  "Vazgeç" closes it. The brief asks for a hint, not a block, so it is one
  click and is asked once per file until Kodevi restarts. "Bu ipucunu bir
  daha gösterme" turns it off; Ayarlar → Çalıştırma turns it back on. It is
  a hint for copied code, not a security boundary.

## D-040 Kodevi'yi kaldır (2026-12-12)

- The owner asked for an uninstaller students and teachers can find
  (D-026). Velopack's `Update.exe uninstall` already does the work and is
  what Windows' app list runs, so Kodevi adds two ways to reach it instead
  of a second uninstaller: a "Kodevi'yi kaldır" Start menu entry and a
  button in Ayarlar.
- The entry is `kodevi.exe --kaldir` in `current`, whose name stays the
  same across updates. It asks with a Windows message box (Evet/Hayır, so
  Windows translates the buttons), then starts
  `Update.exe --silent uninstall` and exits; Velopack stops what still runs
  from the folder. The Ayarlar button asks in Kodevi's own box, which names
  files with unsaved changes, then does the same.
- Velopack makes only the Kodevi shortcut, so Kodevi writes the entry in
  its install and update hooks (the update hook gives 0.1.x installs the
  entry too) and removes it in its uninstall hook. The `.lnk` is written by
  hand from the MS-SHLLINK format: a header; the item list (This PC, the
  drive, then one entry per folder and the file, each with only its name,
  in UTF-16 when it is not ASCII, as older Windows versions wrote them); a
  LinkInfo with the local path in ANSI and UTF-16; the strings; and an
  EnvironmentVariableDataBlock with the path again. The item list is the
  form the shell itself writes; the other two are fallbacks. LnkParse3
  reads the written file back item by item.
- Testing it: `WScript.Shell` cannot open a path with "ı" in it and returns
  an empty shortcut without an error, which first looked like a broken
  file. The end-to-end test reads the fields from a copy with an ASCII
  name, then opens the real entry the way a click does and checks that
  `kodevi.exe --kaldir` starts. That
  needs no COM calls (no `unsafe` code) and no dependency; `mslnk`, the
  crate for this, has had no release since 2022. The Windows end-to-end
  test checks the entry's target, arguments and working folder, that
  opening it starts the question, that an update keeps it, and that it is
  gone after uninstalling.
- A portable Kodevi gets no entry and no button: deleting its folder
  removes it, and its update hook must not leave entries on every school PC
  it was used on.
- Uninstalling removes Kodevi's data folder (settings, recovery copies)
  but never the student's own files.

## D-041 Hata Yardımcısı rules as data files (2026-12-12)

- Each rule is a TOML file under `rules/<kategori>/<id>.toml`, embedded in
  the binary by `kodevi-errors`' build script, so a teacher can read and
  write one without knowing Rust, and Kodevi needs no files next to it.
  Turkish texts use `{placeholders}`; a placeholder without a value makes
  the rule not apply, so a half-filled card is never shown.
- Matching walks the exception's class and its parents (the wrapper sends
  the MRO): for each class, the specific rules by priority, then the
  class's generic rule. Every class Python defines has a generic card in
  `rules/genel/` that says Kodevi has no special explanation yet, and
  `genel/bilinmeyen` catches anything else, so every crash gets a card. A
  class the program defines itself gets `genel/kendi-hatasi`: its parents'
  rules would only guess at the program's own message.
- What needs logic (a close name for a typo, which list was empty, which
  divisor was zero, a `.txt.txt` file, a file hiding a standard module, a
  built-in replaced by a variable) is a small detector in Rust that a rule
  names. A detector that is not sure returns nothing and the rule is
  skipped: a wrong hint is worse than the generic card.
- The wrapper sends what the detectors need: the failing columns of each
  line, the classes, the error chain, and each frame's variables. Variables
  are formatted safely: only exact built-in types are shown by value (at
  most 200 characters, 10 items, two levels), anything else as
  "<Tür nesnesi>", so the student's own `__repr__` never runs after a
  crash. Deep recursion sends the first 10 and the last 30 frames.
- `kodevi rules test` (and a workspace test) checks every file, every
  placeholder against the regex groups, the detector and the built-in
  values, and then runs every rule's `ornek` in a real Python and checks
  the rule's own id explains it. CI runs it on Linux and with the bundled
  Python on Windows. Matching uses `regex-lite`, already in the tree.
- Two corpora back the rules with real-looking programs:
  `tests/hata-corpus/` (each names the rule that must explain it, and
  gives its `input()` answers in `# girdi:` lines) and
  `tests/dogru-programlar/` plus `examples/` (they must run without an
  error; M4's checks must not flag them either). Python changes messages
  between versions (3.14 reworded unhashable keys and `list.index`), so the
  rules are checked with Python 3.13, 3.14 and 3.15.

## D-042 Notes from the owner for later: the flowchart first (2026-12-12)

Recorded only; no work started. The owner's words: "akış diyagramı is the
main thing. Like start the app only with that and simple UI. Also make the
UI verrryyyyy simple. and very navigatable."

- **The flowchart (akış diyagramı) is Kodevi's main feature**, ahead of the
  editor's other panels. Its milestone (M5) should come next, before more
  editor or Hata Yardımcısı polish (M4).
- **Kodevi starts with it:** the first screen is built around code and its
  flowchart side by side, with little else. To confirm with the owner when
  the work starts: whether a fresh start opens straight into an empty
  program with its (empty) flowchart, and which of today's panels (Ara,
  Hatalar, Akış as a side panel) stay visible.
- **A very simple, very navigable UI:** as few controls on screen as
  possible, every place reachable in one click from a visible, labeled
  button, and always an obvious way back. This builds on D-026 ("UI simpler
  for students") and goes further: the redesign is done together with the
  flowchart screen, not as a separate pass.

## D-043 The flowchart is the default mode; the Python code stays the truth (2026-12-14)

The owner asked to start the M5 work from D-042: "u can switch through code
editor and akış diyagramı mode. default is akış diyagramı. also make them
work seamlessly", with flowcharts that are "very simple and understandable
but still comprehensive".

- **Two modes for every file: Akış diyagramı (default) and Kod.** A
  segmented switch sits at the start of the tab bar; Ctrl+Shift+A flips it.
  With no file open, Ctrl+Shift+A starts a new flowchart. The chosen mode is
  saved in the settings (`gorunum`). The old Akış side panel in the left
  rail is removed: the flowchart is not a side feature any more.
- **The Python text is the only source of truth.** The flowchart is drawn
  from the code every time it changes, by our own forgiving statement parser
  in a new crate, `kodevi-akis` (no new third-party dependency). There is
  no `.akis` file format: a student's file is always a normal `.py` file
  that runs, and a teacher sees the same program either way.
- **Every change made in the flowchart is one text edit on the same
  document.** Adding a step through a "+" on an arrow, changing a symbol's
  form or deleting it inserts, replaces or removes whole lines, so one
  Ctrl+Z takes it back in either mode and the Kod mode shows it at once.
  The forms only offer what students need first (Girdi, Çıktı, İşlem,
  Karar, Döngü, plus "Python kodu" for anything else) and show the Python
  line they will write before it is added.
- **Seamless switching:** switching keeps the place. The picked symbol puts
  the code's cursor on its line; the cursor's line picks its symbol when
  coming back. While the code has a syntax problem, the flowchart keeps the
  last good drawing, says which line is broken and offers "Koda git".
  A crash marks the symbol where the program stopped.
- **Textbook labels in Turkish by default** ("Oku: x (tam sayı)",
  "Yaz: …", "x ← 5", "i = 1 … n", "Hep tekrarla", "a ≥ b ve c ?"), with a
  Türkçe | Python switch for the exact Python text. Layout is structured,
  not a general graph layout: Evet goes down, Hayır goes right, loops return
  on the left, so the same code always gives the same picture.
- Functions and class methods get their own diagrams (tabs above the
  canvas); a call is drawn as an Alt program symbol that opens its diagram
  on double click.
- A fresh start with no saved session opens a new, empty file in Akış mode
  instead of only the Hoş geldin tab. The logo opens Hoş geldin again.
- Not done yet: step-by-step run with the active symbol lit, export as PNG
  or PDF.

## D-044 Flowchart export: PNG, an A4 PDF and SVG, with no new dependency (2026-12-14)

Students hand in flowcharts as homework, so the diagram must leave Kodevi
(master prompt, section 9, "Export").

- **The same drawing as the screen.** PNG and PDF are drawn by the
  flowchart's own canvas code with the software renderer that already makes
  the screenshots, in the light theme on white, without the "+" points or
  the selection. PNG is 2× the screen size, sharp when printed.
- **PDF is one A4 page holding that picture at 180 dpi**, upright or on its
  side, whichever shows the diagram larger, never larger than 100 %. The
  file is written by hand: a PNG's IDAT data is a zlib stream of filtered
  rows, which PDF readers decode with `/FlateDecode` and `/Predictor 15`,
  so the PNG bytes go in unchanged. No PDF crate, no font embedding. The
  cost: the text in the PDF cannot be selected. The file has no author or
  title metadata, only `Producer (Kodevi)`.
- **SVG is a real drawing**, made from the same layout and the same shape
  outlines (`kodevi_akis::layout::outline`), with JetBrains Mono and IBM
  Plex Sans Medium embedded as base64 (OFL allows it; about 470 KB), so
  Turkish letters show everywhere.
- **The header for homework** (title, Ad Soyad, Sınıf, No, Tarih) is
  optional; empty fields print as lines to write on by hand. The date is
  today in Türkiye (UTC+3 all year since 2016) and can be edited.
- **The name, class and number are never written to disk.** They are kept
  only while Kodevi is open: school computers are shared, and the next
  student must not find someone else's name filled in. Only the chosen
  format and the header choice are saved in `ayarlar.toml`.
- Not done yet: splitting a very tall diagram over several pages with
  Bağlantı numbers, copying the picture to the clipboard.

## D-045 Adım adım çalıştır: the student's program stops before every line (2026-12-14)

Section 9 of the master prompt asks for running a flowchart step by step,
with the symbol that runs next lit.

- **The real program, really stopped.** The wrapper sets `sys.settrace`
  for frames of the student's own file only (no library code, no
  generator expressions or lambdas, whose steps would repeat their line).
  Before each line it sends a `step` message with the line, the function
  and that function's variables (copied with the same safe `snapshot` as
  the error card), then blocks reading stdin until Kodevi answers
  `\x1e<nonce>adim` (one more line) or `\x1e<nonce>devam` (run on, tracing
  off). The nonce is the run's own, so text a student types can never be
  read as a command; Kodevi sends a command only while the program is
  stopped, and a typed answer only while it waits in `input()`, so the two
  never mix. No interpreter of our own, no second copy of Python's rules.
- **One step is one symbol.** A line with no symbol in the diagram (a
  `def`, an `import`) is gone over at once without counting, so every stop
  lights something. While stepping the side card is the only thing beside
  the diagram.
- **Started by the student, never by itself**: the "Adım adım" button in
  the flowchart's toolbar or F10. F10 again goes one line, F5 (Sonuna kadar)
  runs on without stopping, Shift+F5 (Durdur) stops. The same limits apply
  as for a normal run (separate process, memory limit). A program waiting
  for F10 uses no processor time, so the "uzun süredir çalışıyor" notice
  does not appear while the student thinks.
- **What the student sees.** In Akış mode the symbol of the line about to
  run is lit green with a ▶ mark; a stop inside a function opens that
  function's diagram. The side card says which step and line it is, the
  function, "Şimdi çalışacak" with the symbol's text, and the variables at
  that moment. Diagram editing is off while stepping, because the program
  that runs is the text it started with. At a normal end Bitir is lit and
  the card offers Baştan başla; a crash closes the card and the usual error
  card explains it. In Kod mode the cursor goes to the line and the
  variables appear in the Değişkenler tab.
- Not tested on Windows by hand yet. The wrapper's stepping is tested with
  Python 3.11–3.13 on Linux; CI runs the same tests on Windows with the
  bundled Python.

## D-046 Kontroller: gentle notes on the flowchart, only where they can be right (2026-12-14)

Section 9 lists checks for a hand-drawn diagram: no Başla, no Bitir, a
symbol with no exit, a Karar with one exit, an unreachable symbol, a loop
that can never end, two arrows leaving an İşlem. Kodevi draws the diagram
from the code (D-043), so the first four and the last can never happen.
What is left are the two mistakes students really make:

- **Buraya hiç gelinmiyor**: a step after `return`, `raise`, `break` or
  `continue`, or after an `if` whose every way leaves. A `try` (an error
  may jump to `except` from anywhere), a `with` (it may swallow an error)
  and a loop's `else:` (which `break` jumps over) are handled so they are
  never flagged wrongly.
- **Bu döngü hiç bitmiyor**: `while True:` with no `break`, `return`,
  `raise` or `exit()` inside. Not inside a `try` (an error may end it) and
  not in a generator (`yield`).
- **Bu döngü bitmeyebilir**: a `while` whose condition reads only plain
  names, none of which changes in the loop: the classic forgotten
  `i += 1`. Anything that may change a name counts as a change: an
  assignment, `for`/`as`/`del`/`:=`, a method call on it, or passing it to a
  call (a function can change a list). A condition that calls something
  other than `len`, `abs`... or reads an attribute, and a body that calls
  one of the file's own functions, are left alone.

The rule is "when in doubt, say nothing": all checks together find nothing
in the 340 modules of Python 3.11's and 3.12's standard library, which is
working code, while the unit tests show each student mistake caught.

The note is a small amber "?" on the symbol's corner (the crash badge is a
red "!"), and in the side card: the picked symbol's note with "Kodda
göster", or else the diagram's first note with "Şekli göster". The words
are Hata Yardımcısı's: what happens, why, and what to do. Notes are not
printed in exports.

## D-047 Hazır kalıplar: whole little programs from the "+" chooser (2026-12-14)

Section 9 asks for ready templates (if-else, while, for, sum of 1 to n...).

- **Where:** under the six step kinds in the "+" chooser, so a template
  goes exactly where the student clicked, like any step. Six templates,
  from the simplest: Tek mi, çift mi? (Karar), 1'den 10'a kadar yaz (for),
  Sayaçla tekrarla (while), 1'den n'e kadar topla, En büyüğünü bul, Doğru
  cevap gelene kadar sor (while True with break).
- **Look first, then add.** A click shows what will be added as the
  diagram will say it (in Türkçe or Python words, whichever is on), with
  Ekle and Vazgeç. Ekle writes all of it as one text edit, so one Geri al
  takes it back, and picks its first symbol.
- **The file's own indentation.** Templates are written with four spaces
  per level and go in with the file's unit (tabs included), at the
  arrow's depth (`edit::Step::Lines`).
- **Text in the catalog.** Names, descriptions and the code (its prompts
  are Turkish) live in `tr.toml` like every other visible string. A test
  checks each template is correct Python with no Kontroller note.
- Fixed on the way: the first step added to an empty file was not picked
  afterwards (the empty file's slot is on line 1, the code goes on line 0).

## D-048 Kopyala: the flowchart picture to the clipboard (2026-12-14)

Section 9 asks to copy the diagram as an image, to paste into Word or Docs.

- **Where:** a Kopyala button in the Dışa aktar card, next to Kaydet. It
  copies the same picture as Resim (PNG): 2×, on white, with the header if
  it is ticked. Drawing happens off the UI thread, like a save.
- **Two forms at once:** `CF_DIB` (32-bit, every Windows program reads it:
  Word, PowerPoint, Paint) and the registered "PNG" format (browsers and
  Google Docs prefer it, and it stays sharp).
- **Dependency:** `clipboard-win` 5.5 (BSL-1.0, allowed in `deny.toml`). It
  is already in the build through iced's own clipboard on Windows, same
  version and features, so nothing new is downloaded or compiled; it keeps
  the workspace's `unsafe_code = "forbid"` intact. Windows only; elsewhere
  Kopyala says the picture clipboard is not available.
- Tested: the DIB layout by a unit test everywhere; on Windows a test puts
  a picture on the real clipboard and reads both forms back (CI). Not
  tested by hand: pasting into Word or Docs.

## D-049 Cards for syntax errors (2026-12-15)

Beginners' most common errors stop Python before the first line runs, and
until now they all got the same two generic cards.

- **New folder `rules/sozdizimi/`:** one rule per message Python gives for a
  typing mistake. Each matches Python's own message; the messages were
  checked to be the same on 3.13, 3.14 and 3.15. Where 3.14 changed one
  ("Is this intended to be part of the string?" for a missing comma) the
  rule takes both.
- **Plain "invalid syntax" says nothing**, so three rules look at the line
  itself through detectors: a Turkish keyword at the start (`eğer`),
  a Python keyword used as a name (`class = ...`), signs from other
  languages (`&&`, `||`, `++`, `--`, outside strings and comments), and a
  name starting with a digit. Each returns nothing when unsure, and the
  generic card stays.
- **`=` in a condition:** Python's message differs by what is on the left
  (`if x = 5` vs `if n % 2 = 0`), so there are two rules; the second needs
  the line to start with `if`, `elif` or `while`, otherwise it is an
  assignment problem (`5 = x`).
- **Curly quotes** (from Word or a phone) get their own card above the
  general "this character can't be used" card.
- The generic IndentationError and TabError cards lost their examples: the
  specific rules now explain every message those examples produced, and
  generic rules may go without one.
- Fixed on the way: Python sends -1 as the end column of "unexpected indent"
  and "unindent does not match"; Kodevi reads columns as unsigned, so the
  error was dropped and no card appeared. The wrapper now clamps them.

## D-050 Düzelt: one-line fixes for certain syntax errors (2026-12-15)

The work list asks for one-click fixes "where the fix is certain".

- **Only certain fixes.** `kodevi_errors::fix` offers a fix for a handful of
  syntax rules and only when one change makes sense: the line starts with a
  block word and its brackets are balanced before a `:` is added; a
  condition has exactly one lone `=`; a quote is closed only when the line
  has no other quote; a bracket is swapped only if the line then balances.
  Everything else (a missing comma, a wrong unindent, runtime errors) keeps
  the card's advice and no button. A wrong fix would teach the wrong thing.
- **One line, shown first.** Düzelt opens a preview in the card ("Şimdi" and
  "Düzeltince", with the line number) in place of the explanation, so the
  change and its buttons fit without scrolling. Uygula replaces that line in
  the editor with `replace_text`, one undo step; the card closes and a
  notice says Ctrl+Z takes it back. Vazgeç goes back to the card.
- **Never on stale text.** The fix is made from the editor's text at the
  revision that ran, and Uygula checks the line is still the same.
- **Checked against Python:** a corpus test applies each fix the corpus gets
  and runs the program again; the same error on the same line fails it.
- Fixed on the way: a syntax error's card had no file name, since it has no
  frame; it now takes the name of the file that ran.

## D-051 "İlk kez karşılaştın, normal." (2026-12-15)

The first card of a new kind of error tells the student that meeting it is
normal.

- **A kind is a rule id** (`calisma-zamani/sifira-bolme`), so "the same
  error again" means the same explanation, not the same exception class.
- **Kept on this computer only**, as `gorulen-hatalar` in `ayarlar.toml`,
  and only the rule ids: no code, no file names, no times. Nothing is sent
  anywhere (the update check stays the only network request). A shared
  school computer shares the list, which costs at most a missing note.
- **Repeats get nothing.** No counter, no "again?" text: a second card looks
  like any other card.

## D-052 Son çalışan sürüme dön (2026-12-15)

Kodevi keeps the last versions of each file that ran, so a student who broke
a working program can go back to it.

- **What is kept:** the text of a saved file each time it runs, in
  `surumler/<key>/` in the data folder (`<no>.py` copies and `liste.toml`).
  The key is FNV-1a of the lowercased path, stable between Kodevi versions;
  the index also stores the path, so two paths with the same key never mix.
  Running the same text again keeps no second copy. 20 versions per file;
  the oldest go first.
- **Only runs, not saves:** a version that never ran tells nothing about
  working, and saving often would push the working ones out.
- **Unsaved files get none:** examples and new files run from a copy and
  have no lasting name to keep versions under.
- **"Worked"** means the same as the green Bitti status: exit code 0, not
  stopped, no memory limit, no Python error.
- **Restore** replaces the whole text as one undo step, after a box that
  shows the changed lines with one line around each change (a simple line
  diff, skipped over 3000 lines). Offered next to "Hata ile bitti" in the
  Çıktı panel's header when the file has a working version, and in the
  command palette. Not on the error card: it is full already, and a fourth
  button pushed the card past the screen at 1366×768. Nothing is offered when the text
  already is that version.
- **Stays on this computer.** Nothing is sent; no new dependency.

## D-053 Python Rehberi (2026-12-15)

- **Data lives in `crates/kodevi-ui/rehber.toml`**, like the error rules,
  not in `tr.toml`: each entry has more fields (usage, example, output,
  related) than a UI string, and it is content, not interface text. It is
  compiled into the program, so it works offline.
- **The printed output of every example is checked by a test** that runs
  it with the real Python, so the guide cannot show a wrong output. Turtle
  examples open a window and are marked `pencere` instead.
- **Hover cards** appear after the mouse rests 0.6 s on a name the guide
  knows, not inside strings or comments. Moving, clicking, scrolling or
  typing hides the card. The card is short (summary and usage); the full
  entry is in the Rehber panel.
- **Shortcut Ctrl+Shift+R** opens and closes the panel; it is also in the
  command palette.

## D-054 Sunum modu (2026-12-15)

- **One key, F11**, which no other Kodevi command uses; also in the
  command palette. Esc and a "Sunumdan çık" button in the top bar end it,
  so nobody gets stuck in front of a class.
- **What changes:** the activity bar, side panel and status bar are hidden;
  code is at least 24 px (Ctrl+= still works), output text is 20 px.
  Everything else (tabs, Kaydet, Çalıştır, the Çıktı panel) stays, so the
  teacher can run the program in front of the class.
- **Not full screen.** Changing the window mode differs between Windows
  versions and could not be tested here; the student can maximize the
  window as usual.
- **Settings are not touched:** the code size saved is the one from before
  Sunum modu, and the side panel comes back when it ends.

## D-055 Kodu resim olarak kaydet (2026-12-15)

- **Same renderer as the flowchart export** (`snapshot::draw`), on the
  light theme at 2×, so pictures print well and look like the editor. No
  new dependency.
- **What goes in:** the lines the selection touches, whole, with their real
  numbers; with no selection, the whole file. The file name is written
  above. Tabs become four spaces.
- **At most 200 lines** in one picture; longer code gets a message asking
  to select fewer lines, instead of a huge picture that is slow to draw.
- **Where:** the command palette for now ("Kodu resim olarak kaydet",
  "Kodu resim olarak kopyala"). Drawing runs on a worker thread.

## D-056 Kodevi hakkında (2026-12-15)

- **A box, not a screen:** opened from a button at the bottom of Ayarlar
  and from the command palette; Esc, Kapat or a click outside closes it.
- **The link is copied, not opened.** Opening a browser would be a new way
  for Kodevi to reach the internet; the only network request stays the
  update check (docs/AG-ISTEKLERI.md).
- **Credits come from THIRD_PARTY_NOTICES.md**, read when Kodevi is built,
  so the file and the app always list the same works. Notes in brackets
  are left out and the few English words (icons, BSD-style, public
  domain) are shown in Turkish; license names stay as they are.

## D-057 The Rust library list is generated (2026-12-15)

- `cargo xtask notices` writes THIRD_PARTY_RUST.md from `cargo tree` for
  the Windows target (normal dependencies only, Kodevi's own crates left
  out). It needs no extra tool; `cargo xtask check` reports when it is out
  of date. CI does not check it, so a dependency update does not fail CI
  just for this list; regenerate it before a release.
- The installer ships THIRD_PARTY_RUST.md and the font and icon license
  texts (`licenses/`), next to LICENSE.txt and THIRD_PARTY_NOTICES.md.

## D-058 Window examples and how they are tested (2026-12-15)

- Two examples open a window: one with `turtle`, one with `tkinter`, so
  students see both work out of the box.
- The Hata Yardımcısı corpus test skips programs that import `turtle` or
  `tkinter`: they wait for their window to close.
- kodevi-runner's tests run them instead, through the real runner, with a
  few lines put before the program that make every Tk window close itself
  after 6 s. The bundled Python must have a working Tk (the test fails
  otherwise); another Python without tkinter skips the test.

## D-059 Example pictures and the first-start tour (2026-12-15)

- **Example pictures:** each example tile on Hoş geldin shows its main
  program's flowchart, scaled to fit (words left out when too small to
  read). Clicking the tile opens the example as before, in the mode the
  student uses (Akış by default, D-043), so no second button.
- **Tour:** three steps at most, as a box over the first program; Geç, Esc
  and a click outside all end it. Finished or skipped, it is saved in the
  settings (`tanitim = true`) and never shown again; the command list can
  show it again. Students updating from 0.1.4 also see it once, since
  older settings do not have the value.
- **Recovery comes first:** when Kodevi offers copies to recover at the
  same start, the tour waits for the next start.
- **Esc on any question equals Vazgeç**, so each question cleans up the
  same way however it is closed.

## D-060 Keyboard-only use and flowchart contrast (2026-12-15)

- **Buttons stay mouse-only, their actions do not.** iced 0.14 buttons
  cannot take the keyboard focus, and building our own focusable button
  would touch every screen. Instead every button's action is in the
  command list (F1) or has a shortcut, and the theme test lists the
  colours so they stay readable.
- **Tab moves between text fields** (focus_next / focus_previous) only
  when no widget used the key, so the code editor keeps Tab and Shift+Tab
  for indenting.
- **Enter answers a question with its highlighted button.** Where the
  highlighted button is the safe one (Vazgeç, Kapat), Enter does that.
- **Flowchart colours are part of the contrast test:** symbol tint
  against the canvas ≥ 3:1 (a graphic), text on any fill ≥ 4.5:1. Notes
  on a lit symbol use the normal text colour.

## D-061 Flowchart preview beside the code in Kod mode (2026-12-15)

- **On by default, 260 px on the right.** Students who write code first see
  its shape at once, which is the point of Kodevi; a hidden preview is
  remembered. Sunum modu hides it, since it keeps only code and output.
- **Shows the diagram the cursor is in** and frames the cursor's symbol
  (a frame, not the symbol's own colour, since loops are already red).
  The picture fits the width but never goes below 60 %, so the words stay
  readable; a wide diagram is cut at the sides around the framed symbol.
- **A click moves the cursor**, like Satıra git; the preview never edits.
- **Speed:** up to 1,500 lines the chart is worked out on every key (a
  few ms); above that at most every 300 ms on a timer thread, so typing in
  a big file never waits for it (D5 numbers in PERFORMANS.md).
- **Akış mode is unchanged** and still the default view (D-043).

## D-062 PNG size and transparent background (2026-12-15)

- **Two sizes, not a pixel box:** Normal (2x) and Büyük (4x, for posters
  and projectors). Students don't know pixel sizes; two words are enough.
- **Never more than 40 million pixels.** A very big diagram at Büyük gets
  a smaller scale (never under 1x) rather than a file too big to open.
- **Transparent is off by default** and only for saved files. The
  clipboard always gets normal size on white, because many programs show
  pasted transparency as black.
- **Straight alpha in the PNG,** as the PNG format expects; the renderer's
  premultiplied pixels are converted first.

## D-063 Limits found in the round 1 review (2026-12-15)

- **Kod-mode preview: none above 20,000 lines.** Working the flowchart out
  for 57,000 lines took about 0.25 s here, and the preview would repeat
  that during every pause in typing. The panel says the file is too long
  and points to Akış mode, which the student opens on purpose.
- **Son çalışan sürüme dön: no versions above 1 MB**, and no line preview
  when the comparison table would pass a million cells (~4 MB). A versions
  list is matched to its file ignoring letter case, like the folder name
  already was, because Windows paths ignore case.
- **Düzelt is offered only while the text is unchanged since the run.**

## D-064 Rust license texts with cargo about (2026-12-15)

- **`licenses/rust.html` is made by cargo-about 0.9.3 in CI only.** It is
  installed with `cargo install --locked` inside the Windows installer job
  and the release job, so building Kodevi needs nothing new and Kodevi
  gains no dependency.
- **Same licenses as cargo-deny.** about.toml's `accepted` list is
  deny.toml's allow-list, checked by a test; a new license must be added
  to both on purpose.
- **Only what ships.** The page covers the Rust crates built into
  kodevi.exe for x86_64-pc-windows-msvc: not build tools, tests or Kodevi's
  own crates (those are under Kodevi's MIT license).
- **Proven by the normal CI run, not by a release.** The Windows end-to-end
  test packs with `-RustLicenses` and fails if the page is missing from the
  installed program or from Portable.zip.
- **The page stays local.** It is plain HTML with no scripts and nothing
  loaded from the internet (a test checks the template). Kodevi hakkında
  opens it with the program Windows uses for .html files; the button is
  hidden in builds that don't have the page next to kodevi.exe.

## D-065 İz tablosu (2026-12-15)

- **Built from the step messages only.** Each F10 stop adds a row; nothing
  new runs in the student's program and the runner is unchanged.
- **Simple values only:** int, float, bool, str, None and complex. Lists,
  dictionaries and objects change shape and stay in Değişkenler.
- **A function's variables are their own columns**, titled "n (kare)", so
  the main program's `n` and a function's `n` are not mixed up.
- **At most 500 rows, newest kept.** A loop stepped for a long time keeps
  the end the student is looking at; the summary says how many early
  steps were dropped. Values are cut at 24 characters.
- **Kept after the run, cleared by the next run**, so the student can read
  the whole table once the program ends.
- **In the bottom panel, not the side card.** The side card is narrow; the
  bottom panel has room for columns. The step card links to it.

## D-066 Hata Defteri (2026-12-15)

The owner asked for a notebook of the kinds of error met, with counts and
when they were last seen. This changes two points of D-051:

- **Counts and days are kept now**, as `[hata-defteri."<rule id>"]` in
  `ayarlar.toml`: `sayi`, `ilk` and `son` (a day, `YYYY-MM-DD`). Still no
  code, no file names, no times of day, and nothing is sent anywhere.
- **The card itself still says nothing about repeats.** The count is only
  in the notebook, which the student opens on purpose.
- **Grouped by the rule's folder** (sözdizimi, çalışma zamanı, the rest),
  most frequent first. A row opens the rule's own words; placeholders that
  need a real error show as "…".
- **The weekly line counts kinds, not mistakes** ("3 çeşit hata, 1 tanesi
  ilk kez"), so a hard week never reads as a score.
- **"Defteri temizle" asks once more** and also clears `gorulen-hatalar`,
  so the first-time notes come back: the student asked Kodevi to forget.
- **Days are UTC days** (no time-zone dependency is added); in Türkiye the
  day turns at 03:00, which only moves "bugün"/"dün".
- **At most 400 kinds**, oldest dropped, which only matters for a damaged
  file (there are about 160 rules).

## D-067 Alıştırma format and checks (2026-12-15)

The owner asked for exercises with hidden checks, written as files.

- **One TOML file per exercise** in `alistirmalar/`, built into Kodevi with
  `include_str!` (docs/ALISTIRMA-YAZMA.md). Unknown fields are refused, so
  a typo is not silently ignored. Teachers' own exercise files are not
  loaded yet; that belongs to the Ödev paketi proposal.
- **Checks run only in the limited runner** (the same process, memory limit
  and Job Object as Çalıştır), and only on Kontrol et.
- **All input is given at once** and then closed, so an extra `input()`
  raises `EOFError` instead of waiting forever; Kodevi reports that kindly
  as "asked for more input than the task gives".
- **`input()` prints no prompt during a check** (a `kontrol` argument to
  the wrapper), so students may write `input("Sayı: ")` or `input()` and
  only their answers are compared. Removing the prompt from the output
  afterwards was not reliable: stdout and the wrapper's stderr message
  arrive on two threads in no fixed order.
- **Compared without trailing spaces or trailing empty lines**; case,
  leading spaces and punctuation count.
- **4 seconds and 20 000 characters per case**, then the case stops as a
  likely endless loop.
- **A hidden check that fails shows its input, never its expected output.**
- **Example answers live in `alistirmalar/ornek-cozumler/`** for the tests
  only (each must pass; no hint may contain one of its lines); they are not
  built into Kodevi.
- The 10 built-in exercises are **drafts** (`taslak = true`) until the
  owner looks them over; names in them are made up.

## D-068 Koda uygula (2026-12-15)

Round 1 proposal 4, chosen by the owner with Alıştırmalar.

- **"Akış diyagramıyla çöz"** on an open exercise closes Kod mode for that
  one file: the switch, Ctrl+Shift+A and "Kodda göster" give a note
  instead, and a Kod-mode tab brought back to the front goes back to Akış.
  Other files work as before.
- **The Python is hidden in the side card too** (no "Python kodu" preview,
  no "Python olarak düzenle", no Python symbol in the "+" chooser). The
  symbols are still the same "+" forms that write Python lines (D-043: no
  hand drawing), and the Türkçe/Python words switch stays.
- **"Koda uygula"** opens the code and runs it at once (Çalıştır), so the
  student sees the Python their flowchart wrote and what it does.
- Kontrol et works in both states.

## D-069 Açıklama notes beside the steps (2026-12-15)

Round 1 proposal 5, chosen by the owner.

- **Which comment:** the one after the code on a step's own line, else the
  comment lines right above it with the same indentation (no empty line
  between). Each comment line goes beside one step only. The comment lines
  at the very top of the file describe the program and go beside Başla; a
  comment above a `def` goes beside that function's Başla.
- **What is left out:** a line that looks like code turned off with `#`
  (`print(x)`, `x = 1`, `if a > b:`, `import math`), `#!` and `coding:`
  lines, and lines with no letters (rows of dashes). The guess is simple on
  purpose; a sentence that looks like code is rare.
- **Where:** right of the symbol; left of a decision or loop head, whose
  way out is on the right; under `break` and `continue`, whose lines go
  sideways and after which nothing runs. The layout gives the note room, so
  nothing moves on top of it; the golden rules check that no symbol,
  label, "+" button, note or line is on a note.
- **Look:** the textbook Açıklama symbol, an open bracket joined by a
  dashed line, in the quiet text color, at most three lines of 24
  characters (longer text ends with "…").
- Always shown, in both word modes and in every export. No switch for now;
  a student who does not want a note deletes the comment.

## D-070 Multi-page PDF with Bağlantı circles (2026-12-15)

Round 1 proposal 6, chosen by the owner.

- **When:** only when one A4 page would draw the diagram below 60 % and
  the diagram is no wider than an upright page allows at 60 %. Otherwise
  the PDF stays one page as before (D-044 look), and PNG and SVG are always
  one picture.
- **Where to cut:** only at a height where the main line (under Başla) is
  the one thing drawn: no symbol, note, label, dot or other line. So a
  loop, a branch or a step's note is never split. Pages are filled as much
  as they can be; a part with no cut stays whole and is drawn smaller; a
  page under 30 % of the height joins its neighbor when that one grows at
  most 15 %.
- **How it looks:** the textbook Bağlantı circle with a number, at the
  bottom of one page and the top of the next. Header on page 1, page
  number in the footer ("Kodevi ile çizildi • Sayfa 2/3").
- The PDF writer stays hand-written (no new dependency): one image per
  page.

## D-071 Hızlı dene: one line in the limited runner (2026-12-15)

Round 2 F, round 1 proposal 10.

- **Where:** a fifth bottom-panel tab, "Hızlı dene", with a one-line box,
  Dene and Temizle. Enter runs the line; a line from the list goes back to
  the box when clicked. The list keeps the last 20 lines, only while
  Kodevi is open (never written to disk).
- **How it runs:** every line is a new process in the same limited runner
  as Çalıştır (memory limit, 3 s, 10 000 characters of output), never
  without Enter. The line goes into a small script as an ASCII-only
  string; the script tries it as an expression (its value shown with
  `repr`, like Python's own prompt, unless it is `None`) and else runs it
  as statements.
- **Nothing is remembered between lines.** A real prompt that keeps
  variables needs a long-lived process or replaying earlier lines; both
  are more to get wrong. The empty tab says so. Owner question in
  ILERLEME.
- `input()` gets no answer: the tab says to use a file and Çalıştır. A
  line that deletes files or runs programs (the same check as the İpucu
  before Çalıştır) is not run while those tips are on. Errors show
  Kodevi's own Turkish title and Python's class name; Hata Defteri does
  not count them.

## D-072 Ödev paketi: owner's answers and a ZIP without a new dependency (2026-12-16)

The owner took the recommended answers in docs/ODEV-PAKETI.md.

- **ZIP:** the recommendation was the `zip` crate, but the hard rules allow
  no new dependency. Kodevi writes and reads its own small subset of ZIP:
  entries stored without compression (method 0), CRC-32 checked, at most 16
  entries and 2 MB in all, names only from a short fixed list (so no `..`,
  folders or absolute paths). Packages hold a few small text files, so no
  compression is needed, and any ZIP tool can still open them. A ZIP made
  by another tool with compression is refused with a plain message. The
  question of the `zip` crate goes back to the owner.
- **Teacher view:** F1 commands only ("Ödev paketi oluştur", "Teslimleri
  kontrol et"), not on the main screen.
- **Hidden checks:** none. The teacher may put an `ek-kontrol.toml` (same
  `[[kontrol]]` tables as an exercise) next to the hand-ins; it is used
  only on the teacher's computer.


## D-073 A file on the command line, for the real-window test (2026-12-16)

Round 4 asks CI to open a program and an ödev paketi in the real installed
window. `kodevi dosya.py` and `kodevi odev.kodevi-odev` now open that file
once the last session has loaded, through the same path as Dosya aç, so
nothing runs until the student presses a button. Only one file is taken;
unknown flags are still ignored. This is not the double-click file type
(not in this round): Kodevi registers nothing with Windows. It does make a
file type later a small step, if the owner wants one.

## D-074 No teacher features: Ödev paketi removed (2026-12-16)

Replaces D-072 completely, the teacher line of D-067 ("Teachers' own
exercise files … belong to the Ödev paketi proposal") and the ödev paketi
half of D-073. The owner's round 5 says Kodevi is for students only.

- **Removed:** the `.kodevi-odev` reader and writer, opening a package
  (Dosya aç filter, drag and drop, command line), "Teslim dosyası
  oluştur", the F1 commands "Ödev paketi oluştur" and "Teslimleri kontrol
  et", the hand-in screen, `ek-kontrol.toml`, opening an exercise `.toml`
  from the screen, the package e2e run, two snapshot screens, and
  docs/OGRETMEN.md and docs/ODEV-PAKETI.md.
- **Kept:** the 10 built-in Alıştırmalar, Kontrol et in its locked-down
  runner (D-067 and round 4's A3 limits), Hızlı dene's limits, and
  docs/ALISTIRMA-YAZMA.md as a page for contributors.
- **An old `.kodevi-odev` file** is a ZIP, so opening or dropping one gets
  the ordinary "not a text file" note. No package code is kept for it.
- No settings or session field belonged to packages, so old settings files
  still read as before.

## D-075 .kdv: Kodevi's own program files (2026-12-16)

Round 5 B. Replaces the "not the double-click file type" part of D-073.

- **The format is plain Python**: UTF-8 without a BOM, LF line ends,
  nothing else (docs/KDV-BICIMI.md). No header, metadata or settings, so
  any editor and any Python can read it, and there is nothing to version.
  Saving to a `.kdv` path always writes UTF-8 and LF, whatever the
  document had; a `.py` file keeps its own encoding and line ends.
- **New programs, exercise answers and run copies are `.kdv`.** An opened
  `.py` is saved back to `.py`. Farklı kaydet lists `.kdv` first, or `.py`
  first for a `.py` file; "Python dosyası olarak kaydet (.py)" asks for
  `.py`.
- **The runner does not care about the extension**: the wrapper compiles
  the file by its path, so errors, step mode and Kontrol et need no change.
  One limit: `import` finds only `.py` files.
- **The file type is per student**: `HKCU\Software\Classes\.kdv` →
  `Kodevi.Program` ("Kodevi programı", Kodevi's icon, open command
  `"…\current\kodevi.exe" "%1"`). The install and update hooks write it and
  the uninstall hook removes it (`.kdv` only while it still points at
  Kodevi). `current` keeps its name across updates. A portable Kodevi
  writes nothing. The keys are written with Windows' own `reg.exe`
  (no `unsafe` code, no new dependency). Opening a file never runs it.
- The Windows end-to-end test checks the keys after install, update and
  uninstall, and opens a `.kdv` with `start` in the real window.

## D-076 Programs save themselves into Programlarım (2026-12-16)

Round 5 C. Replaces "closing asks about unsaved work" (D-019's note, D-029
and D-031): programs are saved instead.

- **Programlarım is `Belgeler\Kodevi`.** Windows' own record of the
  Documents folder (`Shell Folders\Personal`, read with `reg.exe`) is used,
  so a Documents folder moved to OneDrive or a network drive is found.
  `KODEVI_PROGRAMLAR` overrides it. When it is missing or cannot be
  written, programs go to `Programlarım` in Kodevi's data folder and a note
  says so once per start.
- **New programs are "Programım N".** N is the first number that is not a
  file there or another open program. No file is written until something
  is typed, so opening and closing an empty program leaves nothing behind.
- **A changed program saves itself** at most every 1.5 s while the student
  types (the save runs on Kodevi's file thread, as Kaydet did). A program
  without a file (a new one, a changed example, an exercise answer, a
  recovered copy) gets one in Programlarım; an example's `.py` name
  becomes `.kdv`. Opened files, `.py` too, are saved where they are, in
  their own encoding. Ctrl+S saves now; Farklı kaydet still asks.
- **Nothing asks about unsaved changes any more**: closing a program or
  Kodevi saves first. Only when a save fails (a read-only file, a full
  disk) does the old question come back. Recovery copies stay as they are.
- A program waiting on the "changed by another program" question is not
  saved until it is answered.
- An exercise answer is `<id>.kdv` in Programlarım; opening the exercise
  again goes on from it.

## D-077 One top bar, a ☰ menu, one program at a time (2026-12-16)

Round 5 C, see docs/SADE-TASARIM.md. Replaces D-034 (open folder and file
tree) and the rail, tabs and status bar of D-035.

- **One top bar**: the logo (back to Başlangıç), the program's name (a
  click renames the file on disk), a quiet "Kaydedildi", the big
  [Akış diyagramı | Kod] switch, Adım adım, and Çalıştır, the only strongly
  coloured button. On Başlangıç the bar shows only the logo and ☰.
- **Everything else is in ☰**: Yeni program, Aç, Farklı kaydet, Python
  dosyası olarak kaydet, Resim ya da PDF olarak kaydet (Akış) or Kodu
  resim olarak kaydet (Kod), Sunum modu, Hızlı dene, Python Rehberi,
  Ayarlar, Tüm komutlar (F1) and Kodevi hakkında. Key badges show only
  here and in F1.
- **Removed**: the left rail, the file tree and Klasör aç, the search panel
  (Ctrl+F stays), the breadcrumb, the status bar, the file tabs and the
  bottom panel's tabs. Their keys (Ctrl+Shift+O/E/F, Ctrl+Tab, Ctrl+W,
  Ctrl+J) are gone; the session keeps no folder.
- **One program at a time**: opening or starting a program saves the open
  one and closes it. A program that could not be saved stays open behind
  it, so nothing is lost. A start reopens only the program that was open.
- **Output only when it matters**: a run opens a card under the program;
  its × closes it.
- Side cards (Rehber, Alıştırmalar, Ayarlar) open from ☰ and close with
  their own ×.

## D-078 Başlangıç instead of Hoş geldin (2026-12-16)

Round 5 C. Replaces the Hoş geldin page (D-035's welcome tab, its tip,
theme and roadmap cards, and the recent-files list).

- **What it shows**: "Merhaba!", Yeni program (the one strong button) and
  Başka bir dosya aç; Programlarım; Örnekler; Alıştırmalar with how many
  are solved, and Hatalarım, which opens Hata Defteri.
- **Programlarım** lists the programs in Belgeler\Kodevi and recently
  opened files from elsewhere that still exist, newest first, at most 24,
  each with a small picture of its flowchart (files over 200 KB get an
  icon instead). The list is read on a background thread each time
  Başlangıç is shown, after open programs are saved.
- **Rename and delete** are only offered for programs in Programlarım. A
  rename keeps the extension and follows an open program. Delete asks
  first and moves the file to `silinen-programlar` in Kodevi's data folder
  instead of removing it, so a mistake can be undone by hand.
- The theme choice lives only in Ayarlar now.

## D-079 Variables live in the Adım adım card (2026-12-16)

Round 5 C. Replaces the Değişkenler tab of the bottom card (D-045) and the
Kod-mode habit of opening that card when stepping starts.

- **One place**: while stepping, the Adım adım card shows where the
  program is, what runs next, the buttons and the variables, in both
  modes. In Kod mode the card stands beside the code where the small
  flowchart would be; the cursor follows the running line.
- **Plain type names**: a variable shows "tam sayı", "yazı", "liste" and
  so on instead of Python's `int`, `str`, `list`. Unknown types keep
  Python's name.
- **İz tablosu** opens from "Tabloyu göster" in the card. The bottom card
  is now only for the program's output, İz tablosu and Hızlı dene.
- The main button (Sonraki adım) has its own row so no label wraps in the
  narrow card; all step buttons are 40 px high.

## D-080 A quieter flowchart screen (2026-12-16)

Round 5 C. Replaces the flowchart toolbar (its row of diagram tabs,
Adım adım, Türkçe/Python, undo/redo, zoom and Dışa aktar) and the side
card's "Python kodu" preview and "Kodda göster" button.

- **No toolbar** unless the program has functions; then a slim row picks
  Ana program or a function.
- **Zoom**: the mouse wheel zooms around the pointer (Shift + wheel moves
  the diagram, dragging moves it too). A small box in the bottom-right
  corner holds Geri al, −, the percentage, + and Sığdır; every button is
  40 px. Yinele stays on Ctrl+Y and in F1.
- **Adım adım** is only in the top bar and in the step card.
- **Türkçe / Python** moved to Ayarlar ("Akış diyagramındaki sözler"),
  saved in the same `akis-yazi` setting as before.
- **Dışa aktar** is only in ☰ (Resim / PDF olarak kaydet).
- **Side card**: the fields, Ekle/Değiştir and Vazgeç, and Sil; a simple
  symbol also has "Python olarak düzenle". The buttons are 40 px high.

## D-081 Ayarlar on one page; the small flowchart in Kod mode is off (2026-12-16)

Round 5 C. Replaces the longer Ayarlar side card (D-030, D-032 and later
additions) and D-061's default of showing the flowchart preview beside the
code.

- **Six choices**: Tema (three small pictures in a row), Yazı boyutu,
  Akış diyagramındaki sözler (Türkçe / Python), Kod görünümü (the small
  flowchart beside the code), Güncellemeler, and Kodevi'yi kaldır on an
  installed Kodevi. It fits at 1366×768 without scrolling.
- **Gone from Ayarlar**: indentation, closing brackets by itself, the
  İpucu before risky code, and the Kodevi hakkında button (it is in ☰).
  They keep the values in the settings file (4 spaces, on, on by
  default); students rarely changed them.
- **Small flowchart in Kod mode** is off unless turned on. The setting
  `onizleme` now means "on" when `true`; a missing value or an old
  `false` means off. Old settings files still read: unknown keys are
  skipped and every old key keeps its meaning (test
  `an_old_settings_file_still_reads`).
- **Words**: tooltips and the tour no longer show shortcut keys; texts that
  named the removed Dosyalar panel, tabs or "disk" now say program,
  Başlangıç or ☰. Shortcut keys stay in ☰ and the F1 list. The tour stays
  three steps.

## D-082 Program bitti line, answer box under the question, İlk adımı ekle (2026-12-16)

Round 5 D. Replaces the small input field at the bottom of the output card
(D-036) for the moment a program waits for an answer, and adds to D-076's
Programlarım folder.

- **End line**: a finished run ends with a muted "Program bitti." line
  under the printed lines, a stopped one with "Program durduruldu.". A
  failed run has none, because its error card says what happened.
- **Answer box**: while the program waits for input, a big box with the
  accent border sits right under the last printed line (the question),
  inside the scrolling output, with a "Gönder" button beside it that does
  the same as Enter. Typing ahead while the program runs but does not
  wait still uses the small field and "Girişi bitir" at the bottom.
- **İlk adımı ekle**: a flowchart program with only Başla and Bitir shows
  a 240 px "+ İlk adımı ekle" button under the diagram. It opens the same
  form as the "+" on the arrow and goes away once there is a step, while a
  form is open, or while stepping.
- **Programlarım folder going away**: before a new program gets a file,
  before Yeni program and before Başlangıç lists programs, Kodevi checks
  that the folder is still there. If it was deleted it is made again in
  Belgeler; if Belgeler itself is gone (moved, a USB stick taken out), the
  fallback folder is used and the student is told once. Kodevi never
  makes the old Belgeler path again. A program already open with a file
  in the old place still saves there or shows the usual save error.
- **Error text in the output**: after a crash, Python's own error text
  (the traceback) is no longer printed in the output card. The error's
  row (title, file and line) stands in its place and opens the error
  card, where "Ham Python çıktısı" still shows the raw text. Replaces the
  red traceback lines shown since D-036. A run that fails without an
  error card (memory limit) still shows its text.

## D-083 Room on a 1366×768 screen at 125 % (2026-12-17)

Round 6. Every screen was looked at on a 1366×768 screen at 100 % and at
125 % (Windows' "Ölçek"). These changes fix what did not fit.

- **Output card height**: the output card under the program takes 3 parts
  of the height and the program 7, instead of a fixed seven lines. At
  125 % the card took about half the screen; now the program keeps about
  70 %. Replaces the fixed height from D-036.
- **Zoom buttons**: undo, +, the percent, − and Sığdır stand in a slim
  column at the diagram's right edge, beside the drawing, instead of a
  box floating over the diagram's bottom-right corner (D-079). They can no
  longer cover a step.
- **Başlangıç**: "Yeni program" and "Başka bir dosya aç" sit beside the
  greeting on a wide page, program cards are shorter (136 px) and
  Alıştırmalar comes before Örnekler. At 1366×768, at 100 % and 125 %,
  every heading shows without scrolling; the examples go on below.
  Changes the order from D-078.
- **Exercise card**: Kontrol et, İpucu, Koda uygula and Yeniden aç are
  outlined buttons with an accent icon, so Çalıştır at the top stays the
  one filled button on the screen. Every button there, and each row of
  the exercise list, is 40 px tall.
- **Ayarlar**: shorter gaps between the groups, the installed version
  beside the Güncellemeler title, and the chosen "Akış diyagramındaki
  sözler" shown with the accent edge (like the chosen theme) instead of a
  filled button. The update buttons are 40 px tall, and "Yeniden başlat
  ve güncelle" is outlined there, because the note in the corner has the
  filled one. At 125 % everything down to the update button fits without
  scrolling; on an installed Kodevi, "Kodevi'yi kaldır" is below it and
  may need a short scroll. Keeps the groups from D-081.

## D-084 One filled button on the flowchart, a shorter Ayarlar (2026-12-17)

Round 7. Builds on D-083.

- **Flowchart side card**: Ekle, Değiştir, the template's Ekle, Sil's
  confirm, Kaydet in Diyagramı kaydet and Sonraki adım / Baştan başlat are
  outlined, with the main one's words or icon in the accent colour. Every
  button in the side card is 40 px tall. Çalıştır at the top stays the
  one filled button on the flowchart screen. Replaces the filled side-card
  buttons used since the side card came in.
- **Ayarlar on an installed Kodevi**: "Kodevi'yi kaldır…" is a quiet
  button (bin icon, muted words) right under the update button, instead
  of its own group with a title and a line of text; its question already
  says the programs stay. Gaps between groups are a little shorter. The
  Ayarlar snapshot is now drawn as on an installed Kodevi, so the pictures
  show the longest Ayarlar a student sees. At 125 % everything fits
  without scrolling; when an update is ready (one more line) the last
  button needs a short scroll. Replaces the uninstall group from D-081.
- **Yeni sürüm hazır note**: its two buttons are 40 px tall, and the small
  × is gone because "Sonra" does the same.
- **Exercise samples**: one small table with Girdi and Çıktı at the top and
  a row per sample, instead of an "Örnek N" heading and two boxes for
  each sample.

## D-085 40 px buttons in pop-ups, error card buttons always in view (2026-12-17)

Round 8. Builds on D-083 and D-084.

- **Pop-ups and small buttons**: the buttons in pop-up boxes (save and
  delete questions, Kurtar, the tour, Kodevi hakkında), the error card,
  the flowchart notes, Hata Defteri's Temizle question, the guide's
  "Tüm maddeler" and "Son çalışan sürüm" are 40 px tall, like the rest of
  the app since D-083. The notice's × is a 40×40 target. One shared helper
  (`chrome::text_button` / `chrome::tall_button`) draws them. Replaces the
  shorter buttons (about 28 px) these places had.
- **One filled button per pop-up**: a pop-up or the error card keeps one
  filled button for its main step (Geri getir, Uygula, Düzelt or Satıra
  git), because the student's eyes are on the pop-up then. The rest stay
  outlined. On the screen itself Çalıştır stays the only filled button
  (D-084).
- **Error card buttons always in view**: the card's buttons sit under its
  scrolling text instead of at the end of it, and the card is never
  taller than the room it has in the editor. At 125 % the buttons used to
  be below the fold; now they always show. Replaces the single scrolling
  card.
- **Exercise result right under Kontrol et**: after Kontrol et the result
  (which sample failed, expected and got) comes straight under the
  buttons, before the hints, so at 125 % it is in view without scrolling.
  Replaces the result at the end of the card.
- **Snapshots measure first**: a snapshot now does one layout pass before
  the picture, as the real window does before the student sees it, so
  views that learn their size (the editor) report it first. Without this
  the error card in the pictures did not know its room.

## D-086 The last small targets are 40 px, a button-edge contrast check (2026-12-17)

Round 9. Builds on D-085.

- **Find bar, Hızlı dene, İz tablosu, Rehber, code preview**: the find
  and replace fields and their buttons (Aa, ab, .*, the arrows, ×,
  Değiştir, Tümünü değiştir), Satıra git's field, Hızlı dene's field with
  Dene and Temizle, İz tablosu's Kopyala, the typing-ahead field under
  the output with its button, Rehber's "Örneği kopyala" and its related
  words, and the code preview's × are 40 px. Two helpers join D-085's:
  `chrome::square_button` (40×40) and `chrome::field_padding` (a 40 px
  one-line field). Replaces the 24–32 px sizes these places had. The find
  bar is taller because of it; the code area is a little shorter while it
  is open.
- **Button edges in Yüksek kontrast**: the contrast test now also checks
  `strong_border`, the edge of an outlined button, against every surface
  at 3:1, in Yüksek kontrast only. That theme promises edges that stand
  out, and it passes. In Gece and Gündüz the edge is soft (about 1.3–1.8:1)
  on purpose: the button's words and icon show it is a button, as WCAG
  1.4.11 allows. A stronger edge there is a look change for the owner to
  decide after a hand test.
- **Snapshots keep what the screen set up**: D-085's layout pass before a
  picture now only passes on the editor's size, and puts back the Rehber
  card and the screen's scroll. In round 8 the pass had cleared the Rehber
  card and moved the flowchart and menu pictures (akis-*, alistirma-akis,
  menu, rehber-kart); they now match round 7's again.

## D-087 More room for Hızlı dene and İz tablosu; button edges stay soft (2026-12-17)

Round 10.

- **Bottom card height**: program output keeps three tenths of the height
  beside the program (D-083). Hızlı dene and İz tablosu are read row by
  row, so while one of them is open the card takes four tenths
  (`chrome::portions`). At 1366×768 and 125 % Hızlı dene now shows about
  five lines of history and İz tablosu four rows, up from two. The
  program card is a little shorter while they are open; the Adım adım
  card's variable list scrolls a little sooner.
- **Button edges in Gece and Gündüz stay soft**: a 3 : 1 edge (Gece
  `#646B7A`, Gündüz `#8E897F`) was rendered and compared. `strong_border`
  also outlines cards, fields and the program list, so every box on the
  screen got a hard line and the start screen looked busier, against the
  one-strong-colour rule. Words and icons already show what a button is
  (D-086), so the soft edges stay. Yüksek kontrast keeps its white edges.

## D-088 Keyboard and screen readers: what iced 0.14 allows (2026-12-17)

Round 11 asked for every screen with Tab and Enter, and a Turkish name on
every icon-only button for screen readers.

- **Keyboard**: iced 0.14 buttons still cannot take the keyboard focus
  (D-060), so Tab cannot reach them. D-060's promise is kept instead:
  every button's action is in the command list (F1) or has a shortcut.
  Three were missing and are added: Hızlı dene, Alttaki kartı gizle /
  göster, and İz tablosunu göster (only while a step run has rows). A
  test runs them from F1.
- **Screen readers**: iced 0.14 has no accessibility tree, and adding one
  (for example AccessKit) is a new dependency, which the rules do not
  allow; nothing like it is in Cargo.lock. So screen readers cannot read
  Kodevi's buttons yet. What can be done is done: every icon-only button
  shows its Turkish name on hover. The side panel's × and the error
  card's × had none and now say "Paneli kapat" and "Kartı kapat"; the
  error card's × is also 40×40 now.
- The step card's "Tabloyu göster" link is 40 px tall like every other
  button.

## D-089 Memory at start: the graphics card renderer stays (2026-12-17)

Round 14 looked at why memory at start is about 100 MB (budget 80 MB).
The installer job opened the real window three ways on the GitHub
Windows runner:

| Renderer | Memory in use (private) | Window after |
| --- | --- | --- |
| wgpu, every backend (the default) | 96–101 MB (102–109 MB) | 0.3 s, first start 2–3 s |
| wgpu, DX12 only (`WGPU_BACKEND=dx12`) | 97 MB (106 MB) | 0.3 s |
| tiny-skia software renderer (`ICED_BACKEND=tiny-skia`, as `--yazilim-cizimi`) | 31 MB (11 MB) | 0.08 s |

Kodevi's own memory is about 30 MB; about 70 MB is wgpu and Windows'
graphics stack. Limiting wgpu to DX12 saves only 3 MB.

**Chosen:** keep D-003 (wgpu first, tiny-skia when wgpu cannot start).
**Rejected:** software rendering by default. It would meet the budget,
but whole frames cost 22–31 ms in software on a fast cloud machine
(PERFORMANS.md), so panning the flowchart and scrolling would stutter on
a weak school PC. Choosing it would also mean either building iced
without wgpu (no fallback left) or starting Kodevi twice on every start,
since iced reads the renderer only from the `ICED_BACKEND` environment
variable. `kodevi --yazilim-cizimi` does the second for IT staff on a PC
whose drawing is broken (OKUL-BILGISAYARLARI.md), and it stays that way.

The runner has no graphics card, so its 70 MB is Windows' software
stand-in; a real school PC may differ, which only a hand test shows. The
installer job keeps measuring the software renderer on every run, which
also checks that the fallback renderer opens and draws on Windows.

## D-090 First start: the computer's fonts are read beside the window set-up (2026-12-17)

Round 15 looked at why the first start after installing takes 2–4 s on
the GitHub Windows runner (budget 2 s; later starts 0.25–0.65 s). Kodevi
now writes when each start-up step begins, only when
`KODEVI_ACILIS_SURELERI` names a file (the installer job sets it; nothing
is written otherwise and nothing leaves the computer).

- Kodevi's own work, from `main` to the end of `boot`, takes 30–70 ms.
- The rest is before the first picture, inside the window library. A
  cold start with the software renderer took 2.9–4.6 s too, so it is not
  the graphics card. cosmic-text, which iced uses for text, reads every
  font installed on the computer before the first picture (fontdb's
  `load_system_fonts`); on a cold start that alone took 2.9–3.9 s.

**Chosen:** start that font reading on a background thread as soon as the
editor starts, so the window and graphics card set-up happen at the same
time instead of after it. The window waits for the thread if it gets
there first. On the runner the first picture now comes about 10 ms after
the fonts are ready (first start 4.0 s in that run; the runner's cold
font reading varies between runs, so the gain could not be measured
cleanly).
**Rejected:** skipping the computer's fonts. iced and cosmic-text have no
setting for it, so it would mean changing those libraries; the fonts are
also needed for letters our own two fonts lack, such as emoji.

A cold start like this comes after installing or after Windows starts;
later starts read the fonts from Windows' memory in about 10 ms.

## D-091 One word for each thing on screen (2026-12-18)

- The error side panel is "Hatalarım" everywhere: the panel title, the
  start screen card and the command list. Before, it was "Hatalar" on the
  panel and "Hatalarım" elsewhere.
- The command list uses the menu's words: "Yeni program" and "Aç". The
  word "dosya" still finds them.
- A Python string is "metin" everywhere, as the writing guide, the
  Rehber, the error rules and the exercises already said. The variable
  type label and the flowchart's Girdi form said "yazı" before.
- The writing guide now says "ondalık sayı", the word the app already
  used everywhere.

## D-092 The Çıktı panel keeps a limited amount of text (2026-12-18)

- **What:** besides the last 1,000 lines (D-036), one run keeps at
  most 60,000 letters in all and 3,000 letters per line. Older lines go
  first ("En eski satırlar silindi." shows at the top, as before); the
  rest of a too-long line is left out and the line ends in "…".
- **Why:** after round 36 the panel wraps long lines, and drawing it
  takes longer the more text it holds. Snapshot renderer on the build
  machine, whole 1366×768 frame: 1,000 lines of 300 letters 0.30 s;
  one line of 1,000,000 letters 1.1 s and of 5,000,000 letters 5.1 s.
  With the limits: 0.10 s, 0.07 s and 0.07 s; an ordinary 1,000 lines of
  40 letters is unchanged (about 0.08 s). An endless `print` loop also
  stops filling the memory through one never-ending line.
- **Not changed:** exercise checks read the whole output from the runner
  (their own limit), not from this panel.

## D-093 A run's events are handled together (2026-12-18)

- **What:** everything a running program sent since the window last
  looked (printed text, the end of the run) is handled as one message,
  at most 4,096 at a time, in the order it came.
- **Why:** Kodevi runs Python unbuffered (`-u`), so every `print` is its
  own piece of output and was its own message, and the window was laid
  out again for each. On the Windows runner, a program printing 20,000
  lines took 21.2 s in the window, with 558 layouts over 8 ms; handled
  together it takes 0.35 s, with 8. Kept unbuffered, so a question
  printed before `input()` still shows at once.
- **How:** `ready_chunks` from the `futures` crate that iced already
  re-exports (`iced::futures`); no new dependency.

## D-094 A run's output reaches the window about 20 times a second (2026-12-18)

- **What:** a small helper thread (`run::gathered`) hands a run's events
  to the window in groups. What is there goes at once when nothing was
  sent in the last 50 ms; otherwise it waits until then. The order is
  kept. This replaces the `ready_chunks` of D-093; the rest of D-093
  stays.
- **Why:** on the Windows runner, typing 200 keys into the code while a
  program printed without stopping took 67 ms on average from the key to
  the drawn code (1.5 ms with nothing running), because the window was
  laid out again for every small group of lines and the keys waited
  behind that. A single line, or a question before `input()`, still
  shows at once.
- **How:** a std thread with `futures` from iced (`iced::futures`); no
  new dependency.

## D-095 The Çıktı panel is one paragraph per line (2026-12-18)

- **What:** each printed line is its own paragraph, kept by its number in
  the run (`Output::numbered_lines`, an iced `keyed_column`), instead of
  one paragraph for the whole output. "En eski satırlar silindi." and the
  calm last line are paragraphs of their own.
- **Why:** with one paragraph, every new line made the whole output (up
  to 60,000 letters, D-092) be laid out again. On the Windows runner,
  typing while a program printed ten lines a second went from 13.4 ms to
  6–9.5 ms per key. While a program prints as fast as it can, keys still
  take 63–82 ms there; the same check with the software renderer takes
  37 ms, so most of what is left is drawing on a runner with no graphics
  card (see round 40 in ILERLEME.md).
- **Cost:** the calm last line now has the interface font's own line
  height, so it sits a pixel or two higher in the Çıktı snapshots.

## D-096 No real graphics card: Kodevi draws in software from the second start (2026-12-18)

- **What:** on Windows, when nobody chose a renderer, Kodevi runs
  `kodevi --cizim-denetimi` in the background five seconds after start.
  It lists the graphics adapters wgpu would use and keeps the answer in
  `cizim.txt` in Kodevi's data folder. When every adapter is a software
  stand-in (Windows' "Microsoft Basic Render Driver", as on a PC with no
  graphics card or no driver for it, and on the GitHub runner), the next
  start of Kodevi starts itself again with `ICED_BACKEND=tiny-skia` and
  leaves, so only the software-drawing copy stays open. That copy keeps
  checking, so a driver installed later brings the graphics card back on
  the start after. `ICED_BACKEND` set by hand, and `--yazilim-cizimi`,
  are left alone; `--yazilim-cizimi` now also leaves at once instead of
  waiting for the new copy.
- **Why:** on the runner (Windows' software stand-in only), the same
  window measured both ways:

  | | Graphics card renderer on the stand-in | Kodevi's software renderer |
  | --- | --- | --- |
  | Memory in use | 96–102 MB | 30–31 MB |
  | Window after (later starts) | 0.32–0.39 s | 0.07–0.13 s |
  | Typing with nothing running | 1.2 ms | 1.2 ms |
  | Typing while a program prints as fast as it can | 63–85 ms | 35–37 ms |
  | 5,000-line program: first flowchart painted after switching | 83 ms | 52 ms |

  D-089 kept the graphics card renderer because software frames cost
  22–31 ms; on the stand-in, the graphics card renderer draws in
  software too, only with more on top.
- **How:** the check is a separate short-lived Kodevi (0.14–0.18 s as a
  whole process on the runner, 27–31 ms of it asking wgpu), so its
  graphics libraries never load into a window that draws in software, and
  a check that hangs is stopped after 15 s. wgpu comes through iced
  (`iced::wgpu`); no new dependency and no change to Cargo.lock. Nothing
  is sent anywhere.
- **Cost:** the first start on such a PC still uses the graphics card
  renderer; a second short process runs once per start; on those PCs the
  start goes through two processes (one leaves at once). Not measured on
  a PC with a real graphics card, where the check should say "kart" and
  change nothing.

## D-097 The computer's fonts are read ahead on eight threads (2026-12-18)

- **What:** on Windows, the start-up font thread of D-090 first reads the
  small parts of each font file that the font list looks at (the table
  list and the `name`, `OS/2` and `post` tables) on eight threads, then
  builds the font list as before. Only `.ttf`, `.ttc`, `.otf` and `.otc`
  files in the folders the font list reads; at most 64 faces, 128 tables
  and 1 MB a table per file, so a damaged file cannot make it read much.
  Nothing is kept or changed; a file that cannot be read is skipped.
- **Why:** after Windows starts, the font list reads every font file one
  after another, and each small read waits for the disk. A cold start
  with the software renderer, measured first in the installer job in
  the same order both ways: window after **1.73 s with** the read-ahead
  (fonts ready at 1.69 s) and **2.46 s without** (fonts ready at
  2.41 s). This is the cold start a PC with no graphics card sees after
  Windows starts, since it draws in software from its second start
  (D-096). With the graphics card renderer, the window waits for that
  renderer's own cold set-up too (about 0.6 s after the fonts on its
  own; 2.6–2.7 s in all when both are cold).
- **How:** std threads and std file reads; no new dependency. One run
  each way, and the runner's cold numbers move between runs (round 15
  saw 2.9–4.6 s), so the gain is about 0.7 s, not exact.

## D-098 Python Rehberi is wide enough for every example (2026-12-18)

- **What:** the Rehber side panel is 368 px wide instead of 264 px; the
  other side panels stay 264 px. Every example and "how it is written"
  line in `rehber.toml` is at most 42 characters, and a test keeps it
  that way. Eleven examples were rewritten shorter (with, dict, open,
  filter, choice, lambda, enumerate, replace, raise, or, join); each
  still prints what its entry says, which the existing test checks.
- **Why:** at 264 px about 28 characters showed, so 39 of the 112
  examples were cut off at the right and needed sideways scrolling to
  read, the very lines a student copies. Lines never wrap (a wrapped
  line reads as two lines of Python), so the panel had to fit them.
- **Also:** a few words a student would not know were replaced: yield's
  "üreteç" is now said in plain words, next no longer says "gezici",
  and int and round say "noktadan sonra" (Python writes 3.5, not 3,5).
  On Başlangıç, the group with Alıştırmalar and Hatalarım is headed
  "Öğren", because Hatalarım is not an exercise.

## D-099 Error cards send the student only to places Kodevi has (2026-12-18)

- **What:** the 159 error rules were read as a student would.
  - 20 rules said "Değişkenler sekmesinde … bak", but Kodevi has no
    Değişkenler tab since round 5. They now say "Adım adım çalıştır ve
    Değişkenler listesinde … bak", which is the list on the Adım adım
    card.
  - 14 rules said "Ham Python çıktısında …", but the card's own button
    is called "Python'un kendi mesajı". They now say "Karttaki
    “Python'un kendi mesajı” bölümünü aç ve …".
  - "öğe" and "eleman" both meant an item of a list; now it is always
    "eleman", as in the Rehber and school books. The card's variable
    line says "{uzunluk} eleman" too. YAZIM-KILAVUZU.md lists it.
  - The int and float conversion cards now say what to do in the usual
    case: run again and type the number in digits, for example 90.
- **How kept:** KURAL-YAZMA.md now says to name only places that exist,
  with their on-screen names. No code changed; every rule's example
  still runs and matches (existing tests).

## D-100 Adım adım keeps its card when the program crashes (2026-12-18)

- **What:** before, a program run step by step that stopped with an
  error took the step card away, with its Değişkenler list. Since D-099
  the error cards tell the student to run Adım adım and look at that
  list, so the list vanished exactly when it was needed.
  - Now the card stays. Its title is "Program hata ile durdu" with the
    error icon and colour, and one sentence says that the values shown
    are the ones just before the failing line ran (the last step's
    values; Python reports them before each line).
  - In Akış diyagramı the side card is all there is while stepping, so
    the card has "Hatayı açıkla" to open the error card in Kod; in Kod
    the error card already floats over the code.
  - Baştan başla and Kapat work as on the finished card. The lit symbol
    goes out; the symbol's crash mark shows where it stopped.
- **Not changed:** Durdur, the memory limit and an exit with a code but
  no Python error (sys.exit) still close the card. After Sonuna kadar
  there is no step card, so a crash there shows only the error card.
- **How kept:** a simulator test (step, error, exit 1: the card stays
  with its values, Kapat closes it) and a new snapshot screen,
  `akis-adim-hata` (33 screens).

## D-101 Sonuna kadar also brings the card back at a crash (2026-12-18)

- **What:** a crash deep in a loop needed many Sonraki adım presses to
  reach with the card on screen, because Sonuna kadar closed the card
  and a later crash showed only the error card.
  - A run started with Adım adım now shows the red card at a crash also
    after Sonuna kadar: the student presses Sonuna kadar once and lands
    on the failing line with its values.
  - The card's line and values now come from the error itself: the
    failing line of the program that ran, and its function's variables
    when the error happened (Python reports them with the error, the
    same values the error card's "O andaki değişkenler" uses). The text
    says "hata çıktığı andaki değerler". When the error has no such line
    (another file), the card keeps the last step's values as in D-100.
- **Not changed:** a run started with Çalıştır never shows the step
  card; a syntax error shows only the error card; Durdur still closes
  the card.
- **How kept:** the stepping simulator test covers Sonuna kadar then a
  crash, and a crash after Çalıştır.

## D-102 Alıştırma messages in the student's words (2026-12-18)

- **What:** the 10 exercises and Kontrol et's messages were read as a
  student would.
  - When the program stopped with an error during a check, the message
    named Python's class ("ValueError hatasıyla durdu"). It now says on
    which line it stopped and gives the error card's Turkish title on its
    own line ("'dört' tam sayıya çevrilemez"), then says to run it with
    Çalıştır for the full explanation. The title is made the same way as
    the error card's, without the program's text.
  - The hint under a failed hidden check talked about 0 and negative
    numbers, which does not fit the name and word exercises. It now says
    to run the program with the input shown and think what the task's
    rule asks for.
  - "{toplam} durumdan" became "{toplam} kontrolden", the word the
    success message already uses.
  - Dikdörtgen: the task now says which sides give "Alan: 12 / Çevre:
    14". Rakamların toplamı: "Pozitif" became "0'dan büyük".
- **How kept:** the check test now expects the Turkish title.

## D-103 A wrong sample output says where it first differs (2026-12-18)

- **What:** when a sample check fails with a wrong output, the card
  showed Beklenen and Programın yazdığı and left the comparing to the
  student. A missing space or comma is hard to see that way.
  - One sentence under the boxes now names the first difference: the
    line, the last few characters before it (at most 15, after "…"),
    and the two characters, with a space, a tab and a line end named in
    words ("bir boşluk", "satırın bitmesi").
  - Output that stops early or goes on too long gets its own sentence.
  - When both outputs are one line and differ from the start ("Çift"
    and "Tek"), no sentence is added: the boxes already say it.
  - Hidden checks show no expected output, so they get no sentence.
- **How kept:** `exercise::first_difference` is a pure function with its
  own test; the outputs are compared after the same normalizing as the
  check itself.

## D-104 Hızlı dene explains three puzzling results (2026-12-18)

- **What:** going through Hızlı dene as a student, three results gave no
  clue what went wrong:
  - `x = 5`, then `x * 2`: "'x' henüz tanımlanmadı", though the student
    just made x. Each line runs on its own, which was said only while
    the history was empty.
  - `'a'.upper` (no parentheses): `<built-in method upper of str object
    at 0x…>`.
  - `range(5)`: `range(0, 5)`, not the numbers.
- A short muted tip now shows under such a result, with a line to try
  (`x = 5; x * 2`, `'a'.upper()`, `list(range(5))`). Pressing the line
  puts it in the box, like a history line; nothing runs by itself.
  - The first tip comes only when an earlier line in the history gave
    that name a value (`=`, `+=`, `for`, `def`, `import`) and ended
    without an error; a name nobody made keeps the plain error.
- A line of several statements now shows the value of its last
  expression, like Python's own prompt (`x = 5; x + 1` shows 6). Without
  this the suggested line showed nothing. The script tries `eval`, then
  `compile(…, "single")`, then plain `exec` for lines with a line break.
- The empty-history text now says that steps can be joined with `;`.
- **How kept:** `quick::tip` is a pure function of the history with its
  own test; the app test runs the suggested line for real.

## D-105 Rehber search finds the Turkish words a student types (2026-12-18)

- **What:** every Rehber example was already run by the tests, and the
  pages read well. Search was the weak part when a student types a
  Turkish word:
  - "eğer" (if) listed return, True, False and None first, because
    "değer" holds "eğer"; 28 entries matched.
  - "yazdır", "klavye", "uzunluk", "aralık", "kaç tane" and "liste ekle"
    found nothing; "liste" did not put `list` first.
- 40 entries got `aranan`: a few Turkish words a student may search
  with ("eğer", "yazdır", "uzunluk"). They are only for search and are
  not shown.
- A match at the start of a word now comes before one inside a word.
  Matches only inside other words are dropped when anything better was
  found, and kept otherwise ("kök" still finds `math`).
- A query of several words that is not found as a whole finds entries
  holding every word ("liste ekle" finds `append`).
- `range` now says how to see its numbers (`list`), and `int` says that
  "3.5" cannot be turned into a whole number, matching round 49's tip and
  round 47's error title.
- **How kept:** `guide::search` keeps its test, now with the Turkish
  words; a test checks the search words have no stray spaces.

## D-106 The F1 list puts the best match first and folds Turkish letters (2026-12-18)

- **What:** reading the F1 command list as a student, the names were
  clear, but finding a command was not:
  - The list was filtered but not ranked: "ara" listed "Akış diyagramı
    ile kod arasında geç" before "Dosyada bul", "geri" put "Son çalışan
    sürüme dön" before "Geri al", and "sil" also matched "nasıl" in the
    tour's extra words.
  - Çalıştır's extra word was written "baslat", so "başlat" found
    nothing; "kayıt", "koyu", "renk", "yakınlaştır", "değişken",
    "konsol" and "ekran görüntüsü" found nothing either.
- Matching now uses the loose Turkish fold (`fold_loose`), so
  `calistir` finds Çalıştır and `başlat` finds the extra word.
- Results are ranked: every typed word a whole word of the name, then a
  whole word of the name or extra words, then the start of a word of the
  name, then of the extra words; within a level, names that start with
  the words first, then the list order. A match only inside another word
  is kept only when nothing better is found.
- A few extra words were added to the commands above; no command was
  added, renamed or removed. With nothing typed the list is unchanged.
- **How kept:** a test checks the first result for ten Turkish words.

## D-107 The start page speaks to a first-time student (2026-12-18)

- **What:** on a first start, with no programs yet, the start page said
  "Yeni bir program yaz ya da kaldığın yerden devam et", though there is
  nothing to go back to, and nothing pointed to the examples.
  - With no programs, the line under "Merhaba!" now says to write a new
    program or start with one of the examples below.
  - The empty Programlarım text now names the first example to open and
    run, then says where programs are kept.
- The example cards mixed what a program does ("Ortalama ve harf notu
  bul.") with what it teaches ("İç içe iki döngü."). The title already
  says what it does, so every card line now names what it teaches, in
  the same short form ("input, if, elif ve else ile karar verme.").
- **How kept:** text only; the kept `baslangic` screen (with programs)
  shows the new card lines.


## D-108 Ayarlar shows what each choice changes (2026-12-18)

- **What:** read as a student, two settings did not say what they change.
  - The size buttons change only the code, but the title said "Yazı
    boyutu" and the middle said "15 px". On the start page nothing on
    screen moved when they pressed + or −.
  - "Akış diyagramındaki sözler: Türkçe / Python" gave no hint of what
    the diagram would say.
- **Now:**
  - The title says "Kodun yazı boyutu", and between − and + sits
    `x = 5` in the code font at the chosen size, so each press shows its
    effect at once. "px" is gone.
  - Under Türkçe / Python one muted line says how one step reads, taken
    from a real chart of `print(x)` ("Yaz: x" or "print(x)"), so it
    always matches the diagram.
  - The small-chart checkbox reads "Kodun yanında akış resmi" and fits
    on one line; the title "Kod görünümü" says where it shows.
- **Why this shape:** the panel must still fit at 1366×768 at 125 %
  (D-083), so the sample replaces the number instead of adding a box,
  and the shorter checkbox line pays for the new hint line.
- **How kept:** the `ayarlar` screen; a test checks both sample lines.

## D-109 Hata Defteri names every error without gaps (2026-12-18)

- **What:** read as a student, 43 of 159 error names in Hatalarım showed
  "'…'" where the card had the real name: "'…' henüz tanımlanmadı",
  "… tam sayıya çevrilemez", "Açılan '…' kapanmamış". Hata Defteri keeps
  no code (D-051), so it cannot fill them in.
- **Now:** a rule file may carry `defter`, a short name with no
  placeholder ("Bir ad henüz tanımlanmadı"), and the notebook shows it in
  place of the title. All 43 rules have one.
- **Kept honest:** the rule check fails when a title has a placeholder
  and no `defter` (a title that only starts with a line number already
  reads "Bir satırın…"), and a UI test checks that no notebook name holds
  "…" or "{".
- **Not done:** a link back to the line where the error happened. The
  notebook keeps no code or file names on purpose (D-051), and the error
  card already jumps to the line while the program is open.

## D-110 Adım adım marks the value that just changed (2026-12-18)

- **What:** read as a student, the step card listed every variable but
  did not show which one the last step changed. To see that `i` went
  from 3 to 4, the student had to remember the list from the step before.
- **Now:** a variable that is new, or holds another value than at the
  step before, ends with "· yeni değer" in the accent colour. Nothing is
  marked on the first step or when the program has just gone into another
  function, where every name would be new.
- **Why this shape:** one short word on the line, no colour on the whole
  row, so the list stays calm and the change still stands out. Lines that
  had no symbol and were gone over count as part of the same step.
- **How kept:** the `kod-adim` and `akis-adim` screens (the fourth turn of
  the loop, `i` marked); a test checks which names are marked.

## D-111 "Girişi bitir" becomes "Yazacaklarım bitti" (2026-12-18)

- **What:** read as a student, the Çıktı panel's waiting answer box and
  its words were clear. The small button beside the typing-ahead field,
  shown during every run, said "Girişi bitir": "giriş" is not a word a
  student uses for what they type, and nothing said when to press it.
- **Now:** it says "Yazacaklarım bitti", and on hover: "Program sen
  yazdıkça okuyorsa, artık yazacak başka bir şeyin olmadığını ona
  söyler." It still ends the input (end of file) as before.
- **Not done here:** the editor does not show which `input()` line is
  waiting; the printed question above the answer box says what is asked.
  Showing the line needs the runner to send it (next round).
- **How kept:** text only; the field shows only while a real program
  runs, so no kept screen has it.

## D-112 The line that asks for an answer is lit (2026-12-18)

- **What:** when a program waited for an answer, only the printed
  question said what was asked. In a program with several `input()`
  lines the student could not see which line was asking, and in the
  flowchart nothing showed it.
- **Now:** the runner sends the line of the student's file that called
  `input()` (the nearest such call, so one inside a function names its
  own line). While the program waits, that line has a tinted band and a
  bar at its start in the code, its symbol gets the step light in the
  flowchart and in the small flowchart, and it is brought into view. The
  Çıktı status says "{n}. satır senden bir şey yazmanı bekliyor".
- **Why this shape:** the same light as Adım adım, so there is one sign
  for "this line is running now". Nothing is lit once the text changes
  during the run, because the lines may no longer match.
- **How kept:** the `girdi` screen (line 4 lit); a runner test checks
  the line numbers with real Python; an app test checks when the line is
  lit and when it is not.

## D-113 A name that differs only in case gets its own card (2026-12-18)

- **What:** read as a student, the misspelt-name card (`isim-yazim`)
  always ended with "Python büyük ve küçük harfi ayırır: `Print` ile
  `print` farklıdır", also for `toplm` where case has nothing to do with
  it, and its step did not say which line to change.
- **Now:** a new detector `buyuk_harf` finds the nearest name only when
  it differs just in upper and lower case, and the new rule
  `calisma-zamani/isim-buyuk-harf` (priority 11, above `isim-yazim`)
  says "'Print' değil, 'print'" with the one step "1. satırda 'Print'
  yerine 'print' yaz." The misspelt-name card keeps one step, which now
  names the line, and no longer has the case tip.
- **Also:** the missing-`:` card's reason names `elif` too.
- **How kept:** the corpus program `isim-buyuk-harf.py` now expects the
  new rule; two unit tests check both cards; the rule's `ornek` is run
  by the example check.

## D-114 Run-time cards name the line and speak Turkish (2026-12-18)

- **What:** read as a student with real Python, the missing-argument card
  showed Python's English list ("'a' and 'b'", "'a', 'b', and 'c'"), and
  three cards (text plus number, missing and extra arguments) said what
  to do but not on which line. The text-plus-number card only offered
  `str(...)`, though a student adding 1 to an `input()` answer wanted a
  sum.
- **Now:** a detector `ad_listesi` turns the list into Turkish ("'a', 'b'
  ve 'c'") for `arguman-eksik`; the three cards' first step names the
  line; `metin-arti-sayi` has a third step for the `input()` case.
- **Why a detector:** rules only fill placeholders; turning a list into
  Turkish needs a little logic, and the detector keeps it in one place.
- **How kept:** a unit test checks two and three missing names; the
  rules' examples and the corpus still pass.

## D-115 Flowchart notes use the words the symbols show (2026-12-18)

- **What:** the Kontroller notes always used the Türkçe words: the step
  that leads away ("Döndür: x"), "Hep tekrarla" and "Döngüden çık", and
  the example "i ← i + 1". With Python words chosen, the symbols said
  `return x`, `while True`, `break` and `i = i + 1`, so the note named
  things the student could not find.
- **Now:** `Finding::explain` takes the diagram's symbols and the chosen
  words. A never-reached note names the leaving symbol in those words
  (the check now keeps its index, not its Türkçe text); the never-ends
  note has a Python version; the loop example uses `=` with Python
  words.
- **How kept:** two tests in `kodevi-akis` check both words for all
  three notes.

## D-116 Hazır kalıplar say what they do and what to change (2026-12-18)

- **What:** the six ready patterns' lines mixed a type label with the
  how ("Karar: … kalan 0 mı diye bakar"), one opened with "Hep
  tekrarla", which is not what the symbol says with Python words, the
  name "1'den n'e" was spelled unlike the example file ("n'ye"), and
  "Sayaçla tekrarla" did not say how it differs from "1'den 10'a kadar
  yaz". Nothing said where to change the code once it was added.
- **Now:** each line says in one sentence what the program does. "1'den
  n'ye kadar topla" and "Koşul doğru oldukça tekrarla" are the new
  names. The preview has one more line, "Ekledikten sonra değiştirmek
  istersen", with the one place to change, in words that fit both the
  Türkçe and the Python symbols (for the count, the Döngü's Bitiş box,
  which shows 10, not the 11 in the code).
- **How kept:** a test checks that each change line points at something
  the code really has; the multiply and smallest-number changes were run
  in real Python.

## D-117 The Rehber hover line holds the usual trap (2026-12-18)

- **What:** the hover card shows only the summary and usage (D-053). For
  `range` the summary said "çoğunlukla for ile kullanılır", while the
  thing students get wrong (the end number is left out) was only in the
  panel. The same held for `randint` (both ends in), `append` and `sort`
  (they return nothing) and `==` (one `=` assigns).
- **Now:** those five summaries hold the trap, and their longer text
  says something new instead of repeating it (`append` names the
  `liste = liste.append(x)` mistake). `else` no longer mentions `for`
  and `while ... else`, which a beginner does not need.
- **Why not a longer hover card:** D-053 keeps the card short, so it
  does not cover the code; one clause in the summary is enough.
- **How kept:** a test checks that each of these summaries (and
  `input`'s) still names its trap.

## D-118 The exercise card says the input() question is not checked (2026-12-18)

- **What:** the check leaves out what `input("Adın? ")` prints (see
  docs/ALISTIRMA-YAZMA.md), but the card never said so. A student who
  wants a question on screen could not tell whether it would make the
  check fail, and might drop it or not try.
- **Now:** under the examples, on exercises that take input, one muted
  line: "Girdi isterken yazdığın soru (örneğin “Adın ne?”) kontrolde
  sayılmaz." It names no Python word, so it reads the same when the
  exercise is solved with the flowchart.
- **Why so short:** the card is narrow; a longer sentence took three
  lines above the Kontrol et button.
- **Also read:** the ten tasks and their hints. Each task says the
  exact output, and the hints go from a nudge to the method without
  giving the program; nothing else changed.

## D-119 The start screen's Öğren cards speak to a first-day student (2026-12-18)

- **What:** on a first day the Alıştırmalar card said "10 alıştırmadan
  0 tanesini çözdün", which reads like a mark, and the Hatalarım card
  promised "Karşılaştığın hatalar" though the page was empty.
- **Now:** with nothing solved the card says "10 kısa alıştırma, kolaydan
  zora."; with no errors yet, Hatalarım says "Henüz bir hatan yok. Bir
  hata çıkınca ne anlama geldiği burada durur." Once there is one, the
  old lines come back.
- **Also read:** the title, the two buttons, the empty Programlarım line
  (it names the first example card) and the example cards; nothing else
  changed.

## D-120 One line says what the code-side flowchart is (2026-12-18)

- **What:** in Ayarlar, the box "Kodun yanında akış resmi" sat under the
  title "Kod görünümü", and nothing said what the picture is or where it
  shows. The title held only this one box.
- **Now:** the title is gone, and under the box a short muted line says
  "Kodun sağında programın şekli görünür.", like the line under the
  flowchart words. The page is a little shorter than before, so at 125 %
  on 1366×768 even "Kodevi'yi kaldır…" shows without scrolling.
- **Not added:** a line saying Kodevi checks for updates by itself once a
  day. It is true (docs/AG-ISTEKLERI.md), but with it the update button
  was cut off at 125 %, and the button works the same either way.

## D-121 ☰ menu: Alıştırmalar, a clearer Hızlı dene, an "i" for hakkında (2026-12-18)

- **Alıştırmalar in ☰.** D-077 says the side cards open from ☰, but only
  Rehber and Ayarlar were there. With a program open, the only way to the
  exercises was back to Başlangıç. It now sits under Python Rehberi.
- **"Hızlı dene (tek satır Python)".** The name alone did not say what it
  opens; the bottom tab keeps its short name.
- **Kodevi hakkında** had the same warning icon as errors and Hatalarım.
  It now has Lucide's "info" icon (`assets/icons/info.svg`, the circle
  with "i", under the Lucide ISC licence already listed).
- **Not added:** a plain "Kaydet". Programs save themselves ("Kaydedildi"
  in the top bar), and Ctrl+S still works for those who press it.
- **Size:** the menu with a program open still fits at 125 % on 1366×768.

## D-122 Hızlı dene warns right after a lone `x = 5` (2026-12-19)

- **What:** after `x = 5` Hızlı dene said only "Bitti, bir şey yazmadı."
  The student learned that each line runs on its own only on the next
  line, from a NameError (D-104's tip then explained it).
- **Now:** under a line that only gives one name a value (`x = 5`, not
  `x += 1`, `a, b = …` or a line with `;`), the same muted tip as D-104
  says the name was there only on that line, with a line to try:
  `x = 5; x`. Pressing it puts it in the box; nothing runs by itself.
- **How kept:** `quick::tip`'s test now expects this tip, and
  `lone_assignment` has its own cases.

## D-123 Adım adım says what runs next in Kod mode too (2026-12-19)

- **What:** in Akış mode the step card shows "Şimdi çalışacak:" with the
  lit symbol's text (D-045). In Kod mode it showed nothing there, because
  Kod mode keeps no flowchart. A student looking at the lit `sonuc *= i`
  and `sonuc = 6` could not tell whether that line had run already.
- **Now:** when no symbol is known, the card shows the line itself,
  without its indentation. Akış mode is unchanged.

## D-124 The iz tablosu says its values are from before the line runs (2026-12-19)

- **What:** each row of the iz tablosu holds the values at the moment the
  program stops before that row's line. In the 1'den n'ye toplam example,
  step 4 at line 7 (`toplam = toplam + i`) shows toplam 0, and the new 1
  appears only on step 5. Nothing said this, so a student could read the
  row as "line 7 left toplam at 0".
- **Now:** the line above the table says "Tablodaki her sıra, o satır
  çalışmadan hemen önceki değerleri gösterir; yeni olanlar renkli." The
  table itself is unchanged, so it still matches the step card, which
  shows the same moment.

## D-125 Son çalışan sürüme dön says what red and green mean (2026-12-19)

- **What:** the dialog shows the change as red lines with "-" and green
  lines with "+", the way programmers read a diff. A student could not
  tell whether red was the old version or the one on screen.
- **Now:** the text says it: "kırmızı (-) satırlar gider, yeşil (+)
  satırlar gelir." The signs are named too, so the line works for a
  student who cannot tell the colours apart.
- **Also read:** it names the file, says when it last ran without an
  error, how many lines change, and that Ctrl+Z undoes it; nothing else
  changed.

## D-126 F1 can close Kodevi; its names match the menu and Ayarlar (2026-12-19)

- **Kodevi'yi kapat** is now in the F1 list (Alt F4; found with "çık",
  "kapat"). It does what the window's × does: saves, and asks only about
  what cannot be saved. Earlier rounds noted the list had no way to quit.
- **Names:** "Akışta Python satırlarını göster" and "Akışta Türkçe
  açıklamaları göster" are now "Akış diyagramında Python sözlerini
  kullan" and "… Türkçe sözleri kullan", like Ayarlar's "Akış
  diyagramındaki sözler".
- **Hızlı dene keeps its short name in F1.** "(tek satır Python)" made
  it the first match for "satır", ahead of Satıra git and the line
  commands; the ☰ menu keeps the longer name (D-121).
- **☰ menu:** Alıştırmalar now shows its key, Ctrl+Shift+L, like the
  other items.
- **How kept:** an app test finds the command by typing "çık" and checks
  it asks before closing with an unsaved change.

## D-127 Bul ve değiştir warns about matches written another way (2026-12-19)

- **What:** without Aa the search folds I, İ and ı to i (D-028), so
  "sayi" also finds "sayı" in a comment or a string. That helps finding,
  but a student who renames `sayi` to `n` with Tümünü değiştir also turns
  "Bir sayı yaz" into "Bir n yaz", and the bar said nothing about it.
- **Now:** while the replace row is open, a small line under it says how
  many matches are written differently, with the first one, and that Aa
  limits it to the exact text: "3 sonuç farklı yazılmış (örneğin “sayı”)
  ve onlar da değişir. Yalnızca tam aynısı için Aa'yı aç."
- **Kept:** the folding itself (D-028), Ctrl+Z after Tümünü değiştir.
- **Limits:** counted only on fresh matches and up to 1,000 of them, so
  big files do not slow typing.
- **How kept:** an app test checks the count and that Aa removes it.

## D-128 The flowchart's homework title leaves out ".py" (2026-12-19)

- **What:** "Diyagramı kaydet" filled Başlık with the file name,
  "toplam-1-n.py", which then sat on top of the printed homework.
- **Now:** it starts as the name without the extension, "toplam-1-n"
  (with " · function" for a function's diagram, as before). The student
  can still change it.
- **Also read:** the format choice with a line for each, Boyut, the
  header boxes and the privacy line, Kaydet…, Kopyala; the code-picture
  messages. Nothing else changed.
- **How kept:** an app test opens the export form on an example.

## D-129 The recovered-work window says what each button keeps (2026-12-19)

- **What:** after a crash the window offered "Geri getir", "Kopyaları
  sil" and "Sonra karar ver". A student could fear that "Kopyaları sil"
  deletes the programs themselves, and nothing said what "Sonra karar
  ver" does (D-029: the copies stay and are offered again).
- **Now:** the text adds "Silersen yalnızca bu son hâller gider,
  dosyaların kaydedilmiş hâli kalır. Sonra karar verirsen bir dahaki
  açılışta yeniden sorulur.", and the button is "Son hâlleri sil", the
  words the text already uses. What the buttons do is unchanged.
- **Also read:** "Değişiklikler kaydedilsin mi?" and "Bazı programlar
  kaydedilemedi" already say what is lost; unchanged.

## D-130 "Yeniden başlat ve güncelle" saves the programs first (2026-12-19)

- **What:** the button wrote only the recovery copies before closing
  (D-029), not the programs themselves. The new version would then open
  with "Kodevi geçen sefer düzgün kapanmadı (elektrik kesilmiş…)", which
  is wrong and frightening after an update the student chose. The note
  also did not say whether unsaved work was safe, and Ayarlar said only
  "Güncelleme hazır".
- **Now:** the button saves changed programs the way closing the window
  does (Programlarım saves itself, D-076) and saves the settings, then
  writes the recovery copies for anything that could not be saved, then
  restarts. The note says "programların önce kaydedilir", and Ayarlar
  says "Kodevi 0.2.0 hazır" with the version.
- **How kept:** the Programlarım autosave app test now presses the button
  and reads the file back. The update itself is still covered by the
  Windows installer job.

## D-131 Hata Defteri gets a plain tip for every kind of error (2026-12-19)

- **What:** the notebook keeps no code, so under "Ne yapabilirsin?" it
  showed the first step of the rule with no `{placeholder}`. For 34 rules
  the main fix names the student's own line or name, so the notebook
  showed a side note ("Değişikliği yaptıktan sonra programı yeniden
  çalıştır.", "Klasörde `__pycache__` varsa onu da silebilirsin.") or
  nothing at all (24 rules).
- **Now:** a rule may have `defter_ipucu`, one plain step that fits any
  error of its kind, and the notebook shows it. The rule check requires
  it whenever the first step has a placeholder, so new rules cannot
  miss it (docs/KURAL-YAZMA.md). The error card itself is unchanged.
- **Not changed yet:** "Neden oldu?" still shows the rule's `neden` with
  "…" where a name was; a later round may give it the same treatment.

## D-132 Hata Defteri's "Neden oldu?" reads without gaps too (2026-12-19)

- **What:** after D-131 the notebook's tips were plain, but "Neden oldu?"
  still showed the rule's `neden` with "…" where the student's name or
  number had been, for 18 rules ("'…' başka programlama dillerinde
  kullanılır. Python'da bunun karşılığı '…'.").
- **Now:** those rules have `defter_neden`, the same reason in plain
  words with an everyday example where it helps (`null` → `None`, `3,5`
  → `3.5`). The rule check requires it whenever `neden` has a
  placeholder (docs/KURAL-YAZMA.md).
- **How kept:** the notebook test now checks that every rule's name,
  reason and tip read without "…" or a placeholder.

## D-133 Very long numbers: no broken report, and a card that explains (2026-12-19)

- **Found while reading the examples:** typing 2000 into the Faktöriyel
  example makes a number with 5,736 digits. Python (3.11 and later)
  refuses to turn a whole number of more than 4,300 digits into text.
  - When such a number was a variable at the top of the program, the
    wrapper itself failed while listing the variables for the error
    card (`repr` raised the same ValueError), so Kodevi got no error at
    all. Adım adım would fail the same way on the next step.
  - Inside a function the error reached Kodevi, but only the general
    "Değer uygun değil" card answered it, with an `int("abc")` example.
  - Typing 1200 gave "Fonksiyon kendini durmadan çağırıyor", though the
    function does stop: it just needs more than a thousand calls.
- **Now:**
  - The wrapper shows a whole number longer than about 200 digits as
    "yaklaşık N basamaklı bir sayı" (its digits were cut at 200 anyway).
  - A new rule, `calisma-zamani/sayi-cok-uzun`, says the sum is right but
    too long to print, to try a smaller number, and how to lift the
    limit (`sys.set_int_max_str_digits(0)`).
  - `calisma-zamani/ozyineleme` is titled "Fonksiyon kendini çok fazla
    kez çağırdı" and says a correct stopping rule can still need too
    many calls for a big number.
- **How kept:** a runner test with `10 ** 5000`, a corpus program, and
  the rule's own example.

## D-134 Unusual input in the examples: an empty line and a negative number (2026-12-19)

- **Found while trying the examples with unusual input:**
  - Pressing Enter with nothing typed in Not hesaplama gave the general
    `float` card, titled "'' sayıya çevrilemez" and saying the text has
    letters or spaces. The `int` version of the same mistake already
    had its own card.
  - Typing -3 into Faktöriyel printed 1 for both ways, which is wrong.
- **Now:**
  - A new rule, `calisma-zamani/float-donusum-bos`, titled "Boş bir metin
    sayıya çevrilemez", says Enter was probably pressed with nothing
    typed, like the `int` rule.
  - The Faktöriyel example prints "Negatif sayıların faktöriyeli yoktur."
    for a negative number. The two functions are unchanged, so the
    Adım adım screens and line numbers stay the same.
- **How kept:** a corpus program with an empty input, the rule's own
  example, and the flowchart golden file for the example.

## D-135 Exercise checker: name a case difference and print's own space (2026-12-19)

- **Found while handing in wrong answers as a student:**
  - "merhaba deniz" for "Merhaba Deniz" was told only as a difference
    from the start of the line, so the student compares the two boxes
    letter by letter.
  - `print("Merhaba,", ad, "!")` writes "Merhaba, Deniz !". The message
    named the extra space, but a beginner rarely knows print adds it.
- **Now:**
  - When a line differs only in upper and lower case, the message says
    so. "İ" folds to "i" and "I" to "ı", so a Turkish I/İ mix-up is still
    told as a letter difference.
  - When the program wrote a space where "!", "?" or "." was expected,
    right after a word, a grey line under the message says print puts a
    space between its parts and shows `print(ad + '!')`. A missing comma
    or other mark gets no such line.
- **How kept:** unit tests for `first_difference` and for the two
  sentences.

## D-136 Adım adım variables: characters for text, and a longer list is new (2026-12-19)

- **Found while stepping a program with a text and a list:**
  - The length of a text read "metin, 5 eleman"; a student counts the
    letters of a text, not its items.
  - A `range` showed its Python name "range" as its type.
  - A list of more than ten items shows only the first ten. Appending
    one more changed nothing shown, so the list was not marked
    "yeni değer", though it changed.
- **Now:** a text reads "metin, 5 karakter"; a range reads "sayı
  aralığı"; a variable whose length changed is marked new; and
  "· yeni değer" wraps as one piece. The same line is used on the error
  card's variable list.
- **How kept:** unit tests for the type words and the changed names.

## D-137 Wrong-and-right examples for the most common errors (2026-12-19)

- **Found while reading Hata Defteri as a student:** an entry shows why
  the error happens and one thing to do, and a wrong-and-right pair when
  the rule has one. The errors a beginner meets most often had none:
  `isim-tanimsiz`, `int-donusum`, `int-donusum-bos`, `float-donusum`,
  `float-donusum-bos`, `liste-bos`, `anahtar-yok` and `listede-yok-bul`.
- **Now:** each of the eight has a short `yanlis` and `dogru`, written
  as whole programs that need no input. They show in the notebook entry
  and on the error card, like the other rules' examples.
- **How kept:** a corpus test runs each pair with real Python: "Yanlış"
  must get that same rule's card and "Doğru" must run without an error.
  Other rules' examples show only the key lines and are not run.

## D-138 The condition box catches one = and Turkish ve/veya/değil (2026-12-19)

- **Found while adding steps to a flowchart as a beginner:** the Karar
  and Döngü (koşulla) forms took `sayi = 0` and `sayi > 0 ve sayi < 10`.
  Both are not Python, so the code broke and the diagram showed the last
  good version under "Kodda bir yazım hatası var", far from the form
  where the slip was made.
- **Now:** before adding, the form checks a condition outside strings:
  - a lone `=` at the top level (not `==`, `!=`, `<=`, `>=`, `:=` and not
    a keyword inside brackets) gets "eşit mi diye bakmak için iki
    eşittir yaz, örneğin sayi == 0. Tek = bir değişkene değer verir.";
  - the words `ve`, `veya` and `değil` get "Python “ve” yerine “and”
    kelimesini anlar." (and `or`, `not`).
- **Cost:** a variable named exactly `ve`, `veya` or `değil` can't be
  used in a condition from the form; the Kod view still takes it.
- **How kept:** unit tests in `kodevi-akis` with both slips and with
  conditions that must still pass.

## D-139 Python Rehberi: input shows the typed answer, and = has an entry (2026-12-19)

- **Found while reading the first entries as a student:**
  - input's output was shown as Python writes it to the screen,
    "Adın ne? Merhaba Deniz", with "Klavyeden yazılan: Deniz" above. In
    Kodevi's own Çıktı panel the typed answer stands after the question,
    so the two did not look alike.
  - `=` had no entry, though it is the first sign a beginner writes and
    is often read as the maths equals sign.
- **Now:**
  - An entry's `cikti` shows each typed line after its question, as the
    Çıktı panel does. The example test removes those lines (each once)
    before comparing with Python's real output.
  - A new `=` entry (işleç): the right side is worked out first, then
    given to the name on the left; `==` is for "eşit mi". `==` lists it
    as related.
- **How kept:** the existing test that runs every example.

## D-140 Hızlı dene: the typed line's own slip, the decimal comma and float rounding (2026-12-19)

- **Found while trying a beginner's slips in Hızlı dene:**
  - `eğer 3 > 2: print(1)` got "Python bu satırı okuyamadı", though the
    same line in a file gets "Python 'eğer' kelimesini bilmiyor". The
    error's frames still held the small script that compiles the typed
    line, so the rules read that script's line instead.
  - `3,5 + 1` printed `(3, 6)` with no word: in Turkish 3,5 is three and
    a half, in Python it is two numbers.
  - `0.1 + 0.2` printed `0.30000000000000004`, which looks like a bug.
- **Now:**
  - Before explaining, Hızlı dene keeps only the frames of the typed line
    (`<hizli-dene>`), so a syntax error falls back to its own line number
    and the rules read the typed line.
  - A printed tuple from a line with a comma between two digits (outside
    strings) gets a tip and the same line with points (`3.5 + 1`).
  - A single expression whose value is a decimal with 12 or more digits
    after the point gets a tip and `round(…, 2)`.
- **How kept:** unit tests for both tips and one with the real runner
  for `eğer`.

## D-141 Çıktı: a note for a program that prints without end (2026-12-19)

- **Found while reading Çıktı during long runs:** the "Program uzun
  süredir çalışıyor ama hiçbir şey yazmadı" note comes only when a
  program uses the processor without printing. A loop that prints
  forever, a common beginner mistake, kept the student watching numbers
  scroll with no word. And the line shown when old lines were dropped,
  "En eski satırlar silindi.", could read as if the program had deleted
  something.
- **Now:** while a program runs, does not wait for input and has printed
  more lines than the panel keeps (1000), the note "Program bin satırdan
  fazla yazdı ve hâlâ çalışıyor. Bir döngü hiç bitmiyor olabilir." shows
  above the input line with the same Durdur button. It goes when the
  program ends. The dropped-lines line now reads "Çıktı çok uzadığı için
  en eski satırlar burada gösterilmiyor."
- **Cost:** a correct program that prints more than a thousand lines
  shows the note until it ends; it is only a note.

## D-142 Adım adım: a condition or a loop's head is "looked at", not "run" (2026-12-19)

- **Found while stepping a loop and an if as a student:** the step card
  always said "Şimdi çalışacak:". At a Karar, a `while` or a `for` line
  that reads as if something will be done there, and the student cannot
  tell what the next press decides.
- **Now:** at a Karar or a `while` the card says "Şimdi bakılacak koşul:"
  with "Doğruysa Evet yolundan, değilse Hayır yolundan gidilecek." (in
  Kod: the indented lines run or are skipped). At a `for` head it says
  "Şimdi döngünün başı:" with "Değer kaldıysa döngüye girilecek,
  kalmadıysa döngü bitecek." Other steps keep "Şimdi çalışacak:".
- **How decided:** in Akış by the symbol's shape, in Kod by the line's
  first word (`if`, `elif`, `while`, `for`).

## D-143 Ayarlar: size buttons turn off at their limits, and a way back (2026-12-19)

- **Found while trying the largest code size on Ayarlar:** at the
  largest size + still looked pressable but changed nothing, and the
  same for − at the smallest. A student who went too far had no way on
  the page back to the first size; only Ctrl+0 did that, and nothing
  said so.
- **Now:** − turns off at the smallest size and + at the largest. When
  the size differs from the first one, a small "İlk boyutuna dön
  (Ctrl+0)" link under the size row sets it back.
- **Cost:** with the link shown, the page is one line taller at 125%
  and scrolls to "Kodevi'yi kaldır" (it fits without the link, D-083).

## D-144 A deleted program can be brought back with "Geri al" (2026-12-19)

- **Found while deleting a program as a student:** a deleted program
  moves to `silinen-programlar` in Kodevi's data folder (D-078), so it is
  not lost, but a student cannot find that folder and the note only said
  "… silindi.".
- **Now:** the note after a delete has a "Geri al" button. It moves the
  file back to where it was, unless a file with that name was made
  meanwhile, and the list refreshes. The delete question says the note
  will offer this.
- **How kept:** the Programlarım simulator test deletes a program, then
  presses Geri al and checks the file and the list.

## D-145 "Klasörde göster" after saving a picture or a PDF (2026-12-19)

- **Found while saving a flowchart as a student:** the note after saving
  named only the file. A student who clicked through the system save
  window could not tell where it went, and so could not attach it to
  homework.
- **Now:** the notes "Akış diyagramı kaydedildi: …" and "Kodun resmi
  kaydedildi: …" have a "Klasörde göster" button. On Windows it starts
  Explorer with the file picked (`explorer /select,"<yol>"`, the path in
  Explorer's own quotes); elsewhere it opens the folder with `xdg-open`.
  It runs only when the student presses it, like opening the license
  page (about.rs). If it fails, a note says the folder could not open.
- **Also:** a note's button sits under its words, so a long file name
  keeps the width.

## D-146 Find: say when Aa or ab hides a match; go-to-line past the end (2026-12-19)

- **Found while using the find bar as a student:** with "Büyük/küçük
  harfe dikkat et" (Aa) or "Yalnızca tam kelimeler" (ab) on, a search
  that matched only without them said just "Sonuç yok", while the word
  was on screen. In go-to-line, a number past the last line silently
  went to the last line.
- **Now:** when nothing is found and Aa or ab is on, Kodevi searches once
  more with both off (at most one match); if that finds something the
  note reads "Sonuç yok; Aa ve ab kapalıyken var". In go-to-line, a
  number past the end shows "Programda N satır var; son satıra
  gidilir." beside the box.
- **How kept:** a unit test for the second search.

## D-147 The tour says where programs are and how to see it again (2026-12-19)

- **Found while reading the first-start tour as a new student:** step 2
  said programs save themselves, but not where they show up; the tour
  could be opened again only from Tüm komutlar (F1), which it did not
  mention; and on the last step Geç and Başla did the same thing.
- **Now:** step 2 adds that programs stay in Programlarım on Başlangıç;
  step 3 adds that F1 finds every command, this tour too; the last step
  shows Geri and Başla only. Esc still closes the tour on any step.

## D-148 Sunum modu keeps Adım adım, with a bigger step card (2026-12-19)

- **Found while reading Sunum modu as a teacher:** the top bar swapped
  Adım adım for "Sunumdan çık", so stepping through a program in front
  of the class needed F10, which nothing on screen named. The step
  card's next line and values stayed at the small interface size.
- **Now:** Sunum modu shows "Sunumdan çık", Adım adım and Çalıştır; the
  bar fits at 1366×768 and at 125%. In Sunum modu the step card's code
  box and its variable lines are 18 px (the output is 20 px, D-054).

## D-149 Update notes: a likely reason, and what a portable copy can do (2026-12-19)

- **Found while reading Ayarlar's update words as a student:** a failed
  check said only that it failed and would be tried again; a copy not
  installed with the installer said updates do not work, but not how to
  get a new version.
- **Now:** the failed note adds that there may be no internet or that
  the school network may not allow it. The portable note adds that the
  new version can be downloaded from the page shown in "Kodevi
  hakkında" (the repository address). No new network request.

## D-150 "Vazgeç" everywhere for "do not do it" (2026-12-19)

- **Found while reading the asking windows as a student:** the windows
  that ask before an act said "İptal", while the flowchart forms, Hata
  Defteri, deleting a program and the find bar's go-to said "Vazgeç" for
  the same thing.
- **Now:** `onay.iptal` reads "Vazgeç", and the "Bazı programlar
  kaydedilemedi" text says "Yeniden denemek için Vazgeç'e bas." One word
  for one act, as in D-091.

## D-151 Alıştırmalar: a "Sıradaki" mark, and one word for solved (2026-12-19)

- **Found while reading the list as a student coming back:** solved
  exercises are marked, but nothing said which to try next, and the
  count said "tanesi tamam" on the list but "tanesini çözdün" on the
  start page.
- **Now:** the first unsolved exercise in the list's order (easiest
  first) shows "Sıradaki" in the accent colour; the list's count reads
  "{toplam} alıştırmadan {tamam} tanesini çözdün." like the start page.

## D-152 Own cards for a capital keyword and a lone else (2026-12-19)

- **Found while running common slips as a student:** `If x > 3:` and an
  `else:` or `elif` with no `if` block right above it both got only the
  general "Python bu satırı okuyamadı" card. Python itself only says
  "invalid syntax".
- **Now:** `sozdizimi/anahtar-buyuk-harf` names the word and its small
  form ("'If' değil, 'if'") and has a Düzelt fix that only lowers the
  first word, and only when the small form is one of Python's line
  words. `sozdizimi/else-yalniz` explains that `else` and `elif` follow
  an `if` block at the same indent. It has no Düzelt, because the right
  change depends on what the student meant (as in D-050: a wrong fix
  teaches the wrong thing).
- Both match the message "invalid syntax" exactly, so Python's own
  "Maybe you meant '=='" message still goes to its rule.

## D-153 Düzelt for a name that differs only in upper and lower case (2026-12-19)

- **Found while reading the wrong-name cards:** `calisma-zamani/isim-buyuk-harf`
  ("'Print' değil, 'print'") names the one right word, yet had no Düzelt.
  `calisma-zamani/isim-yazim` ("Bunu mu demek istedin?") is a guess.
- **Now:** the card keeps the rule's suggested name (`Card.suggestion`).
  For the case-only rule, Düzelt replaces exactly the part of the line
  that Python's columns mark, and only if that part is a whole name that
  differs from the suggestion in upper and lower case alone.
- `isim-yazim` keeps no Düzelt: as in D-050, a wrong fix teaches the
  wrong thing.

## D-154 "Yazım hatası" means a misspelling only (2026-12-19)

- **Found while reading the Hata Defteri:** its first group was "Yazım
  hataları" (meant: syntax errors), while cards for a misspelt name say
  "Büyük olasılıkla yazım hatası" and sit in the other group. To a
  student "yazım hatası" is a spelling mistake.
- **Now:** the groups are "Python'un okuyamadığı satırlar" and "Program
  çalışırken çıkan hatalar". The flowchart's and the preview's note for
  code that can't be read say "Python kodun bir satırını okuyamıyor",
  like the general card "Python bu satırı okuyamadı". "Yazım hatası" is
  left only where it means a misspelt name (and the Bul box's pattern).

## D-155 The guide finds loop entries by everyday words (2026-12-19)

- **Found while searching the Rehber as a student:** phrases like "kaç
  kere", "sonsuz döngü", "atla" or "listeyi dolaş" found nothing, and
  "kaç kez" found `count`.
- **Now:** `for`, `while`, `range`, `continue`, `type` and `print` have
  those phrases in `aranan`; a test keeps each finding its entry first.
  `while` also says what to do when the loop never ends: press Durdur.

## D-156 The step card says which time a line comes round (2026-12-19)

- **Found while stepping through a loop as a student:** the card said
  "12. adım · satır 6", but not which turn of the loop this was.
- **Now:** the step view counts, for this run, how many times it stopped
  at each line. From the second time on the card reads "12. adım · satır
  6 · bu satır 3. kez". It counts the line, not the loop, so a function
  called twice keeps counting; the words say "bu satır", which stays
  true either way.

## D-157 A finish line: docs/BITIS-CIZGISI.md (2026-12-19)

- **Asked by the owner:** a real finish line, "absolutely polished", with
  no time limit.
- **Now:** docs/BITIS-CIZGISI.md lists what that means item by item:
  every screen, what a student does start to end, errors and safety,
  speed, themes, small windows, installer and updates, docs, and the
  owner's part. An item is met only with named evidence. Its share of
  met items is the progress (36 % at the start: 31 of 85).
- **How rounds run from here:** each round closes items from the list
  and updates it. Items are added only for real gaps found while
  working. When every item in sections 1 to 8 is met, the rounds stop
  and the owner is told. Section 9 is the owner's.

## D-158 Short code stays whole; the step buttons share a row (2026-12-19)

- **Found in the round 102 picture pass:** short code in help text broke
  at its spaces ("`toplam`" / "`= 0`"), and at 1366×768 and 125 % the
  step card's two rows of buttons pushed the values out of sight.
- **Now:** code between backticks of up to 24 letters gets no-break
  spaces (error card and Hata Defteri). The step card has one row of
  buttons: "Sonraki adım" keeps its words (the main act, also F10);
  "Sonuna kadar" and "Durdur" are 40 px icon buttons with their names
  on hover, as the card's × already is (D-088).

## D-159 The error card says what to do before why (2026-12-19)

- **Found in the round 103 picture pass:** at 1366×768 and 125 % the error
  card showed Ne oldu? and Neden oldu?, and "Ne yapmalısın?" (the fix)
  was below the fold. In Akış adım adım the last value was half hidden.
  The stopped-with-an-error step card did not name the error.
- **Now:** the card reads Ne oldu?, Ne yapmalısın?, Neden oldu?, then the
  Yanlış/Doğru examples; its sections sit 2 px closer. When the card
  opens, the failing line moves to the editor's second row, so the card
  below it has the most room. The Hata Defteri keeps "Neden oldu?" first:
  it is read later, to learn, not to fix. The step card's lines sit 2 px
  closer, and its error view shows the error's name. Kodevi hakkında's
  link heading says "Kaynak kodu ve yeni sürümler", since Ayarlar sends
  the student there for new versions.

## D-160 Problems with files and the clipboard say why in Turkish (2026-12-19)

- **Found while looking for English on screen:** notes like "… kaydedilemedi:
  {hata}" were filled with the system's or a library's own words, which
  are English (or an "os error" number) whatever Windows' language.
- **Now:** `reason::io` turns an input/output error into a few Turkish
  words by its kind: not found, no permission, already there, disk full,
  read-only disk, open in another program (Windows codes 32 and 33),
  bad name, unreadable, out of memory, too slow. Anything else reads
  "beklenmedik bir sorun oldu (Windows hata kodu N)", which a teacher can
  still look up. Clipboard failures say the clipboard is busy. Picture
  and worker-thread failures use the existing "Kodevi'nin içinde
  beklenmedik bir sorun oldu" text. The uninstaller's failure points to
  Windows' Uygulamalar list. Python's own error message is not changed:
  it stays behind the card's "Python'un kendi mesajı".

## D-161 A note after Kodevi fails, and Düzelt and Kontrol et in F1 (2026-12-19)

- **Found:** when Kodevi failed with no unsaved work, the next start
  showed nothing, so the student did not know what had happened.
  The error card's Düzelt and an exercise's Kontrol et had no key.
- **Now:** on a failure Kodevi writes an empty mark file next to the
  recovery folder before anything else. The next start removes it and,
  when no work waits to come back, shows "Kodevi geçen sefer beklenmedik
  bir sorunla kapandı. Kaydedilmemiş bir çalışma kalmamıştı; programların
  yerinde." When work does wait, the existing recovery question says
  enough. F1 lists "Hatayı düzelt" (or "Düzeltmeyi uygula" with the
  preview open) while a fix is ready, and "Alıştırmayı kontrol et" in an
  exercise. No new shortcut key: F1 and a few letters reach both.

## D-162 The top bar, the ☰ menu and the flowchart in a small window (2026-12-19)

- **Found at 800×500 (and in Sunum modu up to about 1,250 px):** the top
  bar was wider than the window, so Çalıştır was cut and ☰ could not be
  reached; the ☰ menu ran past the bottom; when the step card opened,
  the narrower flowchart could hide the lit step.
- **Now:** below 1,000 px (1,260 px in Sunum modu) the bar drops the
  "Örnek"/"Kaydedildi" word and shows Adım adım (and Sunumdan çık) as
  icons with their names on pointing. Program names over 22 letters are
  cut with "…". The ☰ menu scrolls when it doesn't fit. When the
  flowchart changes size, the symbol last brought into view is brought
  back into view, unless the student has moved the chart since.
- **Why icons, not a second row:** a second row would take height from
  the code in the smallest window; the icons keep the bar one row, and
  F10 and the F1 list still name the action.

## D-163 While the student types, a run's output waits up to a second (2026-12-19)

- **Found:** on GitHub's Windows runner, typing while a program printed
  as fast as it could took about 60 ms a key (37 ms with the software
  renderer); Kodevi itself got each key 30–90 ms after it was sent, while
  none of its own steps took that long. The window was busy putting the
  Çıktı panel on the screen about 20 times a second (D-094), and each key
  waited behind that.
- **Now:** when a key came into the code in the last 0.3 s, the thread
  that gathers a run's output (`run::gathered`) holds it, and hands it
  over at most once a second. When typing stops, the panel catches up
  within 0.3 s. Nothing is dropped; the program itself is not slowed.
- **Also:** the gathering thread joins printed pieces that follow each
  other into one, and when such a piece has more lines than the panel
  keeps (1,000), the lines that would be dropped at once are counted, not
  made (`Output::skip_unseen`, only for text with no carriage return or
  colour code). A held second of output is then taken in as one step.
- **Cost:** while the student types during a fast-printing run, Çıktı
  moves once a second instead of 20 times. A question before `input()`
  can come up to a second late if the student is typing in the code at
  that moment.

## D-164 The window title no longer changes with every save (2026-12-19)

- **What:** the title is "program.kdv — Kodevi", without the "● " that
  marked unsaved work.
- **Why:** Kodevi saves by itself about every second and a half while the
  student types, so the title changed twice each time. On the Windows
  runner, with the graphics card renderer, the few keys over 16 ms all
  came just after such a save (rounds 24, 25 and 108), and not with the
  software renderer. The top bar already says "Kaydedildi". Whether this
  is the whole cause is measured in the installer job.

## D-165 About 100 MB is fine, and the installer stays unsigned (2026-12-20)

- **Decided by the owner:** about 100 MB of memory with the graphics
  card renderer is fine (it was over the 80 MB budget; D-089 kept it),
  and the installer is not signed.
- **So:** the README and docs/OKUL-BILGISAYARLARI.md keep telling
  schools how to get past Windows' "bilgisayarınızı korudu" warning
  (Ek bilgi → Yine de çalıştır). Finish line: 81 of 85.

## D-166 Kod önerileri: suggestions while typing code (2026-12-22)

- **Asked by the owner:** typing `in` should offer `int`, `input` and the
  like, as other editors do.
- **What:** after two letters a small list opens under the word, at most six
  rows, with one Turkish line on the selected one from Python Rehberi. Tab or
  Enter picks, ↑ ↓ move, Esc closes, Ctrl+Space asks for it. After `(` the
  way the function is written shows over the line. The code fields of the
  flowchart forms offer the program's names under the field (Tab picks;
  Enter still means Ekle there).
- **From where:** the Rehber's keywords and functions, `oneriler.toml` for
  what comes after a dot (math, random, time, turtle, methods, kinds of
  error; a test asks real Python whether each name exists), and the
  program's own names, read line by line without running anything
  (`kodevi_python::names`). A function's names are offered only inside it.
  No AI and no network. No new dependency.
- **Turkish words:** `yazdır` finds `print` through the Rehber's search
  words. At the start of a line only keywords and `print` are found this
  way: a new name such as `toplam` is often typed there.
- **Enter:** on a word typed in full (`break`, `sayi`) it makes a new line,
  so the list never takes an Enter meant for the program. A word that can't
  end a line, such as `in`, still picks.
- **Quiet:** nothing in texts, comments and numbers, nor where a new name is
  made up (`def`, `for`, `as`). A keyword gets a space, not a colon: the
  student types the colon, or learns it from the error card. Only `else`,
  `try` and `finally` come with it.
- **Ayarlar:** one more box. So that the page still fits at 125 %, the line
  under the small flowchart's box (D-120) went, and its label says "akış
  diyagramı" instead of "akış resmi".
