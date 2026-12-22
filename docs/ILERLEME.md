# İlerleme (work log)

The owner's work list from 2026-12-15, worked through in priority order while
the owner is away. Each ticked item says what was done, its commit, and what
could not be tested. Nothing here publishes a release: the `version` in the
root `Cargo.toml` stays as it is.

## Task list

### A. Repair and keep up to date
- [x] Dependabot PR #4 (toml 0.9→1.2, rfd 0.15→0.17, resvg 0.45→0.51): make
      the same bumps on main, fix xtask, check tr.toml and the rules still
      parse, Windows CI (rfd file dialogs) passes. The PR is left for the owner.
      Done in f3f0c51: xtask needed one change (usvg's `from_data` takes
      resolvers now); the app icon renders pixel-identical. All 6 CI jobs
      green, including Windows. No release (the version did not change).
      PR #4 can be closed by the owner, since main already has it.
      Not tested: opening and saving files with the new dialogs by hand.
- [x] Note that PR #3 (GitHub Actions bumps) is green and waits for the owner.
      Checked 2026-12-15: all checks green, mergeable. Left for the owner.

### B. Hata Yardımcısı gaps
- [x] Grow tests/hata-corpus to 150+ snippets, each naming its rule; fix or
      add rules where snippets show gaps.
      Now 168 snippets (was 34). Syntax errors had only the two generic cards,
      so a new folder `rules/sozdizimi/` has 27 rules (missing colon, `else if`,
      `=` in a condition, brackets, quotes, indentation, curly quotes, Turkish
      or other-language words, `&&`/`++`, keywords as names...) and one new
      runtime rule (`pop()` on an empty list); 5 new detectors (D-049).
      Found a real bug on the way: "unexpected indent" and "unindent does not
      match" showed no card at all (Python sends -1 as a column); fixed in
      877a85f. All snippets pass on Python 3.13, 3.14 and 3.15 (Linux).
      Not tested: Windows hand testing of the new cards.
- [x] "Düzelt": one-click fixes with a before/after preview where the fix is
      certain; one undo restores everything.
      A Düzelt button on the error card for 14 kinds of syntax error (missing
      `:`, `else if`, `=` in a condition, indent, brackets, quotes, curly
      quotes, `print x`, `&&`/`++`, Turkish keywords, `def f:`). It opens a
      "Şimdi / Düzeltince" preview of the one line; Uygula changes it as one
      undo step (D-050). A corpus test applies every fix and runs Python
      again to check the error is gone. Also fixed: syntax-error cards showed
      no file name ("Hata · , 2. satır"). New snapshot screen `duzelt`.
      Not tested: by hand on Windows.
- [x] First card of a new kind of error: "İlk kez karşılaştın, normal."
      Kinds seen are remembered locally only.
      The card's first line says "İlk kez karşılaştın, normal. Herkes bir gün
      bu hatayı görür." the first time a kind of error (its rule) appears.
      Repeats say nothing at all. The rule ids are kept in `ayarlar.toml` on
      this computer only (D-051). Not tested: by hand on Windows.
- [x] Find out what "trace mode" meant in the spec; ask instead of guessing
      if the variables/call view does not cover it.
      The original spec is not in the repo, and no doc or commit says "trace
      mode". Adım adım çalıştır (D-045) shows the current line and the
      variables at each step, but not their history. Added a question below
      instead of guessing.

### C. Extras
- [x] Son çalışan sürüme dön: last 20 versions of each file in the app data
      folder, versions that ran without error marked, one-click restore with
      preview and undo.
      Each run of a saved file keeps its text in `surumler/` (20 per file,
      same text kept once); a clean run marks it. The Çıktı header (after a
      failed run) and the command palette offer it; a box shows the changed lines, Uygula is one
      Ctrl+Z (D-052, screen `son-calisan`). Unsaved files (examples, new
      files) get no versions. Not tested by hand on Windows.
- [x] Python Rehberi: offline Turkish mini reference (~100 keywords and
      built-ins), searchable, reused in hover cards.
      112 entries in `crates/kodevi-ui/rehber.toml` (keywords, built-ins,
      text/list/dict/set methods, operators, math, random, time, turtle).
      Rehber panel in the activity bar and Ctrl+Shift+R; resting the mouse
      on a name in the code for 0.6 s shows a short card (D-053, screens
      `rehber`, `rehber-kart`). A test runs every example and checks its
      printed output. Turtle examples are not run (they open a window). Not
      tested by hand on Windows.
- [x] Sunum modu: projector mode with one shortcut.
      F11 (or the command palette) hides the activity bar, side panel and
      status bar, makes the code at least 24 px and the output 20 px. F11,
      Esc or the "Sunumdan çık" button goes back; the normal code size is
      what stays in the settings (D-054, screen `sunum`). The window does
      not go full screen. Not tested on a real projector or by hand on
      Windows.
- [x] Kodu resim olarak kaydet: code → PNG with colours and line numbers,
      plus Kopyala.
      Two commands in the palette: "Kodu resim olarak kaydet" and "Kodu
      resim olarak kopyala". The selected lines (whole lines, with their
      real line numbers) or the whole file, on the light theme at 2×, with
      the file name above; at most 200 lines (D-055). Tests check the size,
      that the code is drawn and the PNG header. Copying uses the same
      Windows clipboard code as the flowchart; not tested by hand on
      Windows or pasted into Word here. There is no button for it yet,
      only the command palette (see the question below).
- [x] "Kodevi hakkında" page: version, MIT license, open-source credits,
      repository link.
      A box opened from a button at the bottom of Ayarlar and from the
      command palette: version, one line on the MIT license, the repository
      link with "Bağlantıyı kopyala" (copied, not opened: Kodevi opens no
      web pages), and the credits read from THIRD_PARTY_NOTICES.md at build
      time, with its few English words in Turkish (D-056, screen
      `hakkinda`). Not tested by hand on Windows.
- [x] A calm, short success message when a program ends without error.
      Already there: the Çıktı header shows "Program bitti • 1,2 sn" in
      green (screen `sunum` shows it). Nothing added, no confetti.

### D. Polish and release readiness
- [x] THIRD_PARTY_NOTICES.md checked against the real dependency tree.
      `cargo tree` for the Windows program: 281 Rust libraries, all under
      licenses in deny.toml's allow-list (one is "Apache-2.0 OR
      GPL-2.0-only", used as Apache-2.0). New `cargo xtask notices` writes
      THIRD_PARTY_RUST.md (name, version, license); `cargo xtask check`
      fails when it is out of date. The installer (pack.ps1) now also ships
      THIRD_PARTY_RUST.md and the font and icon license texts in
      `licenses/`; this runs in CI's Windows update test, not by hand.
      The full license texts of the Rust libraries are not shipped: that
      needs a tool such as cargo-about (question 3 below) (D-057).
- [x] Automated check: no English text in the UI, installer, update screens
      or exports.
      New test `crates/kodevi-i18n/tests/turkish_only.rs`: no common
      English word in any tr.toml text (all screens, update messages,
      dialogs and export labels come from there; Python code, quoted text,
      key and product names allowed), and no English sentence as an error
      reason in kodevi-ui. It found 9 such reasons (for example "the copy
      stopped" after "Panoya kopyalanamadı:"); they now say "Kodevi'nin
      içinde beklenmedik bir sorun oldu." The installer has no text of its
      own (Velopack shows only the splash picture); Velopack's own rare
      error boxes and Windows system messages are outside Kodevi's control
      and not checked.
- [x] turtle and tkinter work in the bundled Python; example and test.
      Two new examples: "Renkli yıldız" (turtle, kaplumbaga-yildiz.py) and
      "Tıklama sayacı" (tkinter, tiklama-sayaci.py), on the welcome screen
      and in the file panel. New runner test runs both through the limited
      runner with every Tk window closing itself after 6 s; on Windows CI
      it uses the bundled Python and must pass there (D-058). Not tested
      here: this Linux machine's Python has no tkinter, so the test skipped
      locally; it runs only in Windows CI. Not checked by hand that the
      windows look right or that clicking works.
- [x] Example gallery shows each example's flowchart; first-launch
      onboarding (3 short steps at most, skippable).
      Each example tile on Hoş geldin now has a small picture of the
      example's flowchart (main program) on the right. The first start
      shows a 3-step tour (Akış/Kod, Çalıştır and Hata Yardımcısı, F1 and
      Rehber) with Geç, Geri and İleri; Esc or a click outside also skips
      it. It is shown once, saved as `tanitim = true` in the settings, and
      can be opened again from the command list ("Kısa tanıtımı göster").
      If copies to recover are offered at that start, the tour waits for
      the next start (D-059). New screen snapshot `tanitim`. Esc on any
      question now does what Vazgeç does (before it only closed the box).
      Not tested by hand on Windows; tested with unit tests and snapshots.
- [x] Performance pass against docs/PERFORMANS.md.
      New timing tests (run by hand) for working out a flowchart and for a
      whole flowchart frame. Found and fixed: Kod mode worked out the
      flowchart after every key (17 ms in a 5,700-line file); now only Akış
      mode does. Example pictures are cached. Numbers are in PERFORMANS.md.
      Not measured: cold start, memory and idle CPU in a real Windows
      window, and old school PCs.
- [x] Accessibility pass: contrast, keyboard-only use, focus order, visible
      focus.
      Contrast: the theme test now also checks the flowchart symbols in all
      three themes (each symbol's colour against the canvas ≥ 3:1, text on
      its fill ≥ 4.5:1, text on the lit "running" and "error" symbols
      ≥ 4.5:1). It found grey notes on lit symbols at 3.6–4.5:1; they are
      now drawn in the normal text colour. Keyboard: Enter answers every
      question with its highlighted button; Tab and Shift+Tab move between
      the fields of the flowchart forms (the code editor keeps Tab for
      indenting); F1 gained Durdur, Akış/Kod, Dışa aktar, Python/Türkçe
      sözcükler, Hatalar, Hoş geldin and Güncellemeleri denetle, so every
      button's action can be reached without a mouse. Visible focus: text
      fields show a focus ring. Limit: iced buttons cannot take the
      keyboard focus, so Tab does not walk through buttons; their actions
      are in F1 or have a shortcut (D-060). Not tested by hand or with a
      screen reader; tested with unit tests and the simulator.
- [x] CONTRIBUTING.md, issue templates, 5 "good first issue" ideas (below).
      CONTRIBUTING.md (Turkish, with a short English part) explains how to
      report a bug, suggest something, write a rule, build and check.
      Issue forms: "Hata bildir" and "Öneri" in .github/ISSUE_TEMPLATE,
      both asking people to keep students' personal data out. They add the
      labels "hata" and "öneri"; those labels do not exist on GitHub yet
      and I did not create them (repo settings are the owner's), so GitHub
      will open the issues without a label until they are made. No issues
      were opened. The forms were not tried on GitHub.
- [x] README: screenshots and a short feature list.
      README now has a "Neler yapabilir?" list of what Kodevi does today
      (the old list promised hand drawing, which is not built), a table of
      four screenshots and a GIF. The GIF is a slideshow of seven snapshot
      pictures (Gündüz theme), not a screen recording, made with ffmpeg:
      `ffmpeg -framerate 0.4 -i f%d.png -vf "scale=1024:-1:flags=lanczos,
      split[a][b];[a]palettegen=max_colors=128[p];[b][p]paletteuse=dither=none"
      -loop 0 docs/ekran-goruntuleri/kodevi-tanitim.gif`
      with f0…f6 = hosgeldin, akis, akis-ekle, akis-adim, kod, hata, duzelt.
      It is not made again by `cargo xtask snapshots`, so it goes stale when
      the screens change. Not checked on GitHub's page.

### E. Flowchart, only the parts that need no owner decision
- [x] Small flowchart preview beside the code in Kod mode, synced with the
      cursor.
      A 260 px panel on the right of the code shows the diagram the cursor
      is in (main program or a function), with the cursor's symbol framed
      and kept in the middle. Clicking a symbol moves the cursor to its
      line. It is on by default; the × button or F1 ("Koddaki akış
      önizlemesini gizle/göster") hides it, and the choice is saved
      (`onizleme = false`). Hidden in Sunum modu. Files up to 1,500 lines
      update it with every key, larger ones at most every 300 ms (D-061).
      Every Kod-mode screenshot changed. Tested with unit tests, the
      simulator and snapshots; the click was tested on the picture's
      maths, not with a real mouse, and not by hand on Windows.
- [x] PNG export: size choice (normal / büyük) and a transparent background.
      When "Resim" is picked, the save card shows "Boyut: Normal / Büyük
      (afiş için)" and "Saydam arka plan". Normal is 2x, Büyük 4x; a
      picture is never made bigger than 40 million pixels, so a huge
      diagram comes out smaller instead of failing. A transparent PNG has
      straight (not premultiplied) colours so edges look clean in other
      programs. Both choices are remembered (`png_boyutu`, `png_saydam`).
      "Panoya kopyala" always copies normal size on white, since pasted
      transparent pictures look wrong in many programs (D-062). Known
      limit: the header text stays dark, so on a dark page it is hard to
      read. Tested with unit tests and by viewing the files; not tested by
      pasting into Word or on Windows.
- [x] Golden-picture layout tests for ~20 programs, and a 200-symbol layout
      speed test (under 150 ms, release build).
      23 programs (the 8 examples, the 10 correct corpus programs and 5 new
      small ones in `crates/kodevi-akis/golden/programlar`: elif chain,
      while with break/continue, try/except/finally, match/case, nested
      loops). Each placed diagram is written as text in
      `crates/kodevi-akis/golden/*.txt` (every symbol, line, label and +
      button with its position), so a layout change shows as a readable
      diff; `KODEVI_GOLDEN=write cargo test -p kodevi-akis golden` writes
      them again. I chose text over PNG pictures so the test doesn't depend
      on fonts or the renderer and gives the same result on Linux and
      Windows (checked: debug and release builds give the same files). The
      test also checks, in both Türkçe and Python words, that symbols never
      overlap and nothing leaves the picture; all 23 pass. The speed test
      runs in release on every CI run: 0.29 ms for 205 symbols here.

### F. Needs the owner: proposals only (not built)
- [x] Proposals written below for: hand drawing, the `.akis` format, drawn
      flowchart → code, "Koda uygula", Bağlantı/Açıklama symbols, multi-page
      PDF; Hata Defteri, Alıştırmalar, Ödev paketi, Hızlı dene, more
      languages, screen reader support; release 0.1.5.
      Written only; nothing in this section was built. Each proposal ends
      with what I recommend and what the owner has to decide. Questions 4
      to 7 below come from them.

## Questions for the owner

No open questions from round 1. New ones are under "Round 2" below.

### Answered (owner, 2026-12-15)

1. **Trace mode (B4):** yes, add an "İz tablosu" while stepping (round 2 B).
2. **A button for the code picture (C4):** the command palette is enough
   for now.
3. **Full license texts of the Rust libraries (D1):** yes, `cargo about`
   in CI and release only, shipped as `licenses/rust.html` (round 2 A).
4. **Release 0.1.5:** not yet. The owner tests on a real Windows PC first.
5. **Hand drawing and drawn flowchart → code:** keep D-043. No hand
   drawing, no `.akis` format, no free drawing → code.
6. **Alıştırmalar and Ödev paketi:** start with 10 built-in exercises.
   Drafts are written here; the owner reviews them later (round 2 D).
7. **Screen reader support:** wait for iced. No AccessKit.

## Not tested

Collected from the items above. These need a real Windows PC or a person:

- Real hand testing on Windows 10 and 11 (the CI only builds and runs the
  tests there), on an old or slow school PC, and at 125 % and 150 % scaling.
- Pasting a copied flowchart or a PNG into Word, and printing the PDF.
- Real mouse clicks on the small preview beside the code (tested only on
  the picture's maths).
- A screen reader (Kodevi has no screen reader support yet).
- The GitHub issue forms and how GitHub shows the README and the GIF.
- The update check against a real release (CI has its own end-to-end test).

## Good first issue ideas

Not opened as issues; the owner can copy them when ready.

1. **New Hata Yardımcısı rule for `range(input())`:** Python says
   "'str' object cannot be interpreted as an integer". Write
   `rules/calisma-zamani/` rule that says to wrap `input()` in `int(...)`
   (see docs/KURAL-YAZMA.md and `ondalik-tamsayi-yerine.toml`, which does
   the same for `float`). No Rust needed; `cargo run -p kodevi-app -- rules
   test` checks it.
2. **A new example program:** add a short program to `examples/` (for
   example adding up a shopping list; there is already a multiplication
   table), its name and description in `tr.toml`
   (`[ornek]`), and its entry in `crates/kodevi-ui/src/examples.rs`. The
   test `every_example_has_a_flowchart_to_show` checks its flowchart.
3. **A new Hazır kalıp:** add a small template (for example "sayıların
   ortalaması") to `crates/kodevi-ui/src/templates.rs` with its text in
   `tr.toml` (`[kalip]`).
4. **Proofread the texts:** read `crates/kodevi-i18n/locales/tr.toml`
   against docs/YAZIM-KILAVUZU.md and fix words that break the guide
   (terms used two ways, English words with a good Turkish one).
5. **A one-page guide for teachers:** a short Turkish page in `docs/` on
   using Kodevi in a first lesson (open an example, run it, read an error
   card, look at the flowchart), with screenshots already in
   `docs/ekran-goruntuleri`.

## Proposals (section F)

Nothing here is built. "Cost" is a rough size: small (a day), medium (a
few days), large (a week or more).

### Flowchart

1. **Hand drawing** (draw symbols freely and connect them). This is what
   flowchart tools like Flowgorithm do, but it breaks D-043: a drawing
   with free arrows can be impossible to turn into Python (an arrow
   jumping into the middle of a loop). Kodevi's "+" points already let a
   student build a diagram step by step and always get working code.
   Cost: large, and it needs a second editor and a file format.
   Recommended: don't build it. If teachers ask for it, the closest safe
   step is proposal 4.
2. **The `.akis` format.** Only needed if diagrams can hold things code
   can't (hand drawing, free layout, comments placed anywhere). D-043 says
   no `.akis`; a `.py` file is enough today. Cost: medium.
   Recommended: no, unless proposal 1 is chosen.
3. **Drawn flowchart → code.** Kodevi already does this in the safe way:
   every "+" and every edit writes Python lines. A converter for free
   drawings would have to reject many drawings with errors that confuse
   beginners. Recommended: no (same reason as proposal 1).
4. **"Koda uygula"** for exercises: the student draws the answer with the
   "+" points in a locked "drawing only" view (code hidden), then presses
   Koda uygula to see and run the Python. Good for lessons that teach the
   flowchart before Python. Builds on existing parts; no new dependency.
   Cost: medium. Recommended: yes, together with Alıştırmalar (8).
5. **Bağlantı (connector) and Açıklama (comment) symbols.** Bağlantı
   circles are only needed when a diagram is split over pages (6).
   Açıklama could show a `# comment` line next to its step. Cost: small
   each. Recommended: Açıklama yes (comments are already in the code);
   Bağlantı only with 6.
6. **Multi-page PDF.** Today a tall diagram is shrunk onto one A4 page
   (D-044). Splitting it at a straight part of the main line and adding
   numbered Bağlantı circles at the cut keeps it readable. Cost: medium.
   Recommended: yes, after 0.1.5; most homework fits one page.

### Learning

7. **Hata Defteri** (error notebook): a list of the kinds of error met on
   this computer, each opening the card that explains it. It can be built
   on the `gorulen-hatalar` list from D-051, which already keeps only rule
   ids on this PC. Must never be sent anywhere, and needs a "Defteri
   temizle" button for shared computers. Cost: small to medium.
   Recommended: yes.
8. **Alıştırmalar** (exercises): short tasks with sample inputs and the
   output to expect; Kodevi runs the student's program on them in the
   limited runner and says which ones pass. Cost: medium to large.
   Recommended: yes, with built-in exercises first (see question 6).
9. **Ödev paketi** (homework package): one file a teacher hands out with
   the task, a start file and the checks, and the student's file to hand
   back. Needs a file format and thought about cheating and privacy (no
   names inside unless the student types them). Cost: large.
   Recommended: after Alıştırmalar, using the same exercise format.
10. **Hızlı dene** (quick try): a one-line Python box (like a REPL) for
    trying `len("merhaba")` without a file. Must run in the same limited
    runner. Cost: medium. Recommended: maybe; the Python Rehberi
    already shows small examples with their real output.

### Reach

11. **More languages** (English first). Every text is already in
    `tr.toml` through `t!`, so the work is a second catalog, a language
    choice in Ayarlar, and translating the Hata Yardımcısı rules and the
    flowchart words ("Oku", "Yaz", "Evet", "Hayır"). Cost: medium, mostly
    translation. Recommended: later; Kodevi's point is Turkish first.
12. **Screen reader support.** As far as I know, iced 0.14 does not tell
    screen readers what is on screen, so Kodevi can't be read aloud yet.
    Options: wait for iced to add it, or add AccessKit ourselves (a new
    dependency, which needs the owner's OK). The keyboard work in D6 is
    the part that helps today. Recommended: wait (question 7).
13. **Release 0.1.5.** The owner decides (question 4).

## What I would do next

1. Test the current main on a real Windows PC, ideally a slow school one,
   with the checks in "Not tested", then release 0.1.5 (owner).
2. Answer questions 1 to 7; the recommended defaults are written next to
   each.
3. Build Alıştırmalar with "Koda uygula" (proposals 4 and 8): the biggest
   step for using Kodevi in a real lesson.
4. Then Hata Defteri (7) and the multi-page PDF (6).

## Round 2

Started 2026-12-15 from the owner's round 2 list. Round 1 above stays as
it was. Same hard rules; CI must be green before the next push.

### A. Make round 1 safe to release
- [x] Fresh-eyes review of round 1 (`git log 4243554..HEAD`): Düzelt, Son
      çalışan sürüme dön, the Kod-mode preview on big files, the first-start
      tour. Fix what is found, with a test for each fix.
      Found and fixed (each with a test):
      - Düzelt: after the student edited the file, Uygula silently did
        nothing. Now the button is hidden once the text changed, and a late
        press says why. A fix never touched the wrong line: it is applied
        only while the text is exactly as it was when the program ran.
      - Son çalışan sürüme dön: the same file opened with other letter case
        (Windows ignores case, `Ödev.py` vs `ödev.py`) lost its history and
        started over. Now one history. Turkish letters and spaces in names
        were already fine (folders are named by a hash), now tested.
      - Son çalışan sürüme dön: files over 1 MB get no versions, so 20 copies
        of a huge file can't fill the disk; two long texts that differ
        almost everywhere get no line preview instead of a ~36 MB table.
      - Kod-mode preview: files over 20,000 lines get no preview (it took
        about 0.25 s per refresh at 57,000 lines here, more on a school PC);
        the panel says so (D-063).
      - First-start tour: no bug found. It waits when recovery copies are
        offered and shows again only until finished or skipped.
      Not tested: on Windows by hand, with a really slow PC.
- [x] docs/TEST-LISTESI.md: a short Turkish hand-test checklist for a real
      Windows PC before 0.1.5.
      34 checkbox lines in 9 groups, each saying what to do and what to look
      for, covering every point in the owner's list plus 125 %/150 % scaling
      and the portable zip. Names and shortcuts were checked against
      tr.toml; the list itself has not been tried on Windows.
- [x] `cargo about` in CI: `licenses/rust.html` in the installer and
      Portable.zip, linked from Kodevi hakkında, proven by the normal CI run.
      cargo-about 0.9.3 is installed only inside the CI installer job and
      the release job (`cargo install --locked`), never for normal builds.
      about.toml uses deny.toml's allow-list (a test keeps the two equal)
      and only what is built into kodevi.exe for Windows. pack.ps1 takes
      `-RustLicenses`; the Windows end-to-end test fails unless the page is
      in the installed program and in Portable.zip. Kodevi hakkında shows
      "Lisans metinlerini aç" when the page is next to kodevi.exe and opens
      it with Windows' own program for .html files (D-064).
      Tried here: the page is made on Linux for the Windows target (about
      250 KB, 10 licenses, no Kodevi crate in it). Not tested: the button
      on a real Windows PC (it needs an installed Kodevi), and the release
      job itself (no release was made, as asked).
- [x] README GIF: a documented way to make it again, without making ffmpeg
      a requirement for builds or CI.
      `cargo xtask gif` copies the seven Gündüz snapshots (hosgeldin, akis,
      akis-ekle, akis-adim, kod, hata, duzelt) and runs the same ffmpeg
      command as round 1. Only this command needs ffmpeg; it says how to
      get it when it is missing. Written in docs/MIMARI.md. A test checks
      the seven frames are real snapshot screens with committed pictures.
      Tried here on Linux: it made a GIF byte for byte the same as the one
      in the repository. Not tested: on Windows.

### B. İz tablosu (trace table)
- [x] An "İz tablosu" tab next to the variables card while stepping: one row
      per step (step, line, one column per simple variable), new values
      highlighted, capped rows. Snapshot and tests.
      A bottom-panel tab "İz tablosu" next to Değişkenler, and an "İz
      tablosu" link on the step card in Akış mode. Built only from the step
      messages. Columns for int, float, bool, str, None and complex values;
      a function's variables get their own column ("n (kare)"). Values over
      24 characters are cut with "…", new values are bold on a colored
      cell, the current step's row is shaded, the newest 500 rows are kept
      and the summary says how many older ones were dropped. Column titles
      stay put while rows scroll. Stretch goal done: "Kopyala" copies the
      table as tab-separated text for a spreadsheet. In Kod mode a step no
      longer switches away from İz tablosu. The table stays after the run
      ends and is cleared when the next run starts (D-065). New snapshot
      `iz-tablosu`; every screen with the bottom panel was redrawn (the new
      tab), and the README GIF with `cargo xtask gif`.
      Not tested: with a real stepping run by hand on Windows (the test
      feeds step events by hand), pasting the copied table into Excel.

### C. Hata Defteri
- [x] A private, local notebook of the kinds of error met on this PC, built
      on `gorulen-hatalar`: grouped, counted, last seen, opens the
      explanation; a gentle weekly line; "Defteri temizle". Snapshot and
      tests.
      In the Hatalar side panel, under the last crash: "Hata Defteri", one
      row per kind (rule id) in three groups (Yazım hataları, Çalışırken
      çıkan hatalar, Diğer), most frequent first, with "4 kez · son: dün".
      A row opens the rule's own Neden oldu, one Ne yapabilirsin step and
      its Yanlış/Doğru example, with placeholders that need a real error
      shown as "…" (titles that start with a line number read "Bir
      satırın…"). The weekly line counts kinds met in the last 7 days and
      how many were new, never the number of mistakes. "Defteri temizle"
      asks once more and also resets the first-time notes. Stored in
      ayarlar.toml as `[hata-defteri."<rule>"]` with a count and first/last
      day only; nothing is sent. docs/OKUL-BILGISAYARLARI.md says so
      (D-066). New snapshot `hata-defteri`.
      Not tested: by hand on Windows; the day comes from the clock in UTC,
      so between midnight and 03:00 in Türkiye "bugün" is the day before.

### D. Alıştırmalar (exercises) + Koda uygula
- [x] Exercise file format (TOML) documented in docs/ALISTIRMA-YAZMA.md.
      One file per exercise in `alistirmalar/`: id, baslik, seviye,
      taslak, gorev, optional baslangic, 2 or 3 ipuclari, `[[ornek]]` (shown)
      and `[[kontrol]]` (hidden) cases with girdi lines and cikti. The
      checker gives all input at once, prints no `input()` prompts during a
      check, compares without trailing spaces, and stops a case after 4 s
      or 20 000 characters (D-067). Runner gained `run_to_end` and a
      `check` mode; both have tests with real Python.
- [x] 10 built-in exercises (drafts for the owner to review).
      **Drafts, waiting for the owner:** 01 Selam ver, 02 İki sayının
      toplamı, 03 Dikdörtgenin alanı ve çevresi, 04 Tek mi, çift mi?,
      05 Notun durumu, 06 Üç sayının en büyüğü, 07 Geri sayım, 08 Bir
      sayının çarpım tablosu, 09 Rakamların toplamı, 10 Sesli harfleri
      say. Each has 2 samples, 3 to 9 hidden checks (boundaries included)
      and 3 hints. A test runs each example answer in
      `alistirmalar/ornek-cozumler/` through the real checker, and another
      makes sure no hint contains a line of the answer (it caught two).
      Not tested: on Windows (CI will run the same tests there).
- [x] Alıştırmalar panel: task beside a new file, "Kontrol et" in the
      limited runner, "İpucu", local progress, kind time-outs.
      A new activity-bar button (graduation cap, Lucide) and Ctrl+Shift+L,
      also in the command palette. The list groups the exercises by level
      and marks solved ones; choosing one opens `<id>.py` as a new file and
      shows the task, the samples, Kontrol et and İpucu (one hint at a
      time). Kontrol et saves the text to the run folder and checks it on a
      background thread; the same "risky code" note as Çalıştır comes
      first. A failed sample shows the input, the expected and the actual
      output; a failed hidden check shows only its input and a tip to try
      unusual inputs. Endless loops, too much output, too much memory, an
      extra `input()` and a crash each get their own kind sentence. Solved
      ids are kept in `ayarlar.toml` as `alistirmalar-cozulen`. Going back
      to the list and in again keeps the same file. New snapshots
      `alistirmalar` and `alistirma`; every screen was redrawn for the new
      button, and the README GIF with `cargo xtask gif`. A test drives the
      panel with real Python: a wrong answer, then a right one.
      Not tested: by hand on Windows; on a slow school PC the 4-second
      limit may need to be longer (see questions).
- [x] "Koda uygula": start an exercise in a drawing-only view, then show
      and run the Python.
      "Akış diyagramıyla çöz" on an open exercise locks that file in Akış
      mode: the Kod switch, Ctrl+Shift+A and "Kodda göster" give a note,
      the side card hides the Python preview and "Python olarak düzenle",
      and the "+" chooser has no Python symbol. "Koda uygula" opens the
      code and runs it. Other files are not affected (D-068). New snapshot
      `alistirma-akis`; a test covers the lock, another tab and the run.
      Not tested: by hand on Windows. A symbol that only exists as code
      (for example one pasted earlier) still opens the Python form when
      picked; with a new exercise file that does not happen.

### E. Flowchart small wins
- [x] Açıklama: a `# comment` line shown as a note beside its step, in both
      views and in export.
      A comment at the end of a step's line, or on the lines right above it
      with the same indentation, is drawn beside the step in an open
      bracket with a dashed line, in Türkçe and Python words, on screen and
      in PNG, PDF and SVG. The comment lines at the top of the file go
      beside Başla; a comment above a `def` goes beside the function's
      Başla. Code turned off with `#` (`# print(x)`) and `#!`/`coding:`
      lines are left out. Notes go right; decisions and loop heads get
      theirs on the left (their way out is on the right); `break` and
      `continue` get theirs below. Golden program `ek-aciklama` and new
      golden rules: a note never covers a symbol, another note, a label or
      a "+" button and no line crosses it (D-069). Not tested: by hand on
      Windows. A comment above `else:` has no symbol to go beside and is
      not shown. Lines of `break`/`continue` that already cross other
      symbols (older layout) can still cross things beside them.
- [x] Multi-page PDF: split a tall diagram at a straight part of the main
      line with numbered Bağlantı circles. Golden tests for the split.
      When one A4 page would show the diagram below 60 %, the PDF gets
      upright pages as wide as the page allows. A cut goes only where
      nothing but the main line is drawn (never inside a loop, a branch or
      beside a note); the line ends in a numbered circle and starts again
      from the same number on the next page. A part with no cut in it
      stays on one page, drawn smaller; a very short page is joined to its
      neighbor. The header is on page 1 only; the footer says "Sayfa 1/3".
      New `kodevi-akis::pages`, golden files `golden/sayfalar/` (12
      programs) with rules (every symbol on exactly one page, circles in
      pairs and on the line, nothing cut off), PDF test for 4 pages and a
      correct object table (D-070). Not tested: printing, and opening the
      file in Adobe Reader or Edge (checked with pdftoppm here). A diagram
      wider than the page at 60 % is still one shrunk page; PNG and SVG
      stay one picture. Functions' diagrams are cut the same way.

### F. Only if all of the above is done
- [x] Hızlı dene: a one-line Python box in the bottom panel, in the limited
      runner, with a short history.
      A fifth bottom-panel tab with a one-line box, Dene and Temizle. Enter
      runs the line in the limited runner (3 s, memory limit); a value is
      shown with `repr` like Python's prompt, errors with Kodevi's Turkish
      title. The last 20 lines stay in a list (memory only); clicking one
      puts it back in the box. Each line runs alone: variables are not
      kept (owner question 3). `input()` is refused with a note; a line
      that deletes files or runs programs is not run while the İpucu
      tips are on (D-071). New snapshot `hizli-dene`; an app test runs
      real lines (value, `print`, statement, NameError, SyntaxError,
      `input()`, endless loop, risky line, reuse, clear). Also fixed: the
      small flowchart beside the code drew its text over the bottom panel.
      Not tested: by hand on Windows, and how slow each line feels on an
      old school PC (every line starts Python again, about 0.1 to 0.5 s).
- [x] Ödev paketi: a written proposal only.
      In docs/ODEV-PAKETI.md: one ZIP file a teacher hands out (the
      exercise format plus a start file), the same file handed back with
      the student's code and the last Kontrol et result, and a teacher
      table that checks a folder of hand-ins in the limited runner. Covers
      privacy (no names unless typed, as with the PDF header), why checks
      cannot really be hidden offline, safe ZIP reading, and cost (large).
      Three owner questions are in that file. Nothing built.

### Questions for the owner (round 2)

All answered 2026-12-16: the owner took the recommended default for each
(see Round 3).

1. **The 10 exercises are drafts.** Are the topics, wording and level right
   for the class? Recommended default: keep them as they are and change
   any you don't like in `alistirmalar/`.
2. **Time limit per check is 4 seconds.** Fine on a normal PC; an old
   school PC that starts Python slowly may need more. Recommended default:
   4 s, raise it if a correct answer ever times out.
3. **Hızlı dene forgets variables between lines.** `x = 5` then `x * 2`
   gives a NameError, unlike Python's own prompt. Keeping them means a
   long-lived Python process (more to keep safe) or running earlier lines
   again (their prints and random values repeat). Recommended default:
   keep it as it is; the empty tab says each line runs alone.

### Done in round 2 (commits on main)

- A1 to A4: `074dad4`, `27a2f44`, `04ba9f1`, `cdd0a5d` (plus `15ce1ce`).
- B İz tablosu: `0b8777b` (D-065).
- C Hata Defteri: `90e5925` (D-066).
- D Alıştırmalar: `c28640a` format, checker and 10 drafts (D-067; its
  Windows test fixed in `25d1353`),
  `718b6b8` panel, `a01ad1f` Koda uygula (D-068).
- E Açıklama notes: `735b80b` (D-069); multi-page PDF: `98d1836` (D-070).
- Fix, side flowchart text over the bottom panel: `640e517`.
- F Hızlı dene: `6d59ce9` (D-071); Ödev paketi proposal: this commit.

No version change and no release: `version` in Cargo.toml is still 0.1.4.

### Not tested (round 2)

Each item above has its own "Not tested" note. Together:

- Nothing was tried by hand on Windows; Windows was covered only by CI
  (unit tests, snapshots and the installer test). docs/TEST-LISTESI.md has
  a short list to try on a real school PC (new sections: İz tablosu, Hata
  Defteri, Alıştırmalar, Açıklama notları, Çok sayfalı PDF, Hızlı dene).
- Speed on an old school PC: Kontrol et (one Python start per case) and
  Hızlı dene (one per line).
- The multi-page PDF was checked with pdftoppm only, not printed and not
  opened in Adobe Reader or Edge.
- The 10 exercises were solved by tests with model answers, not by a
  student.

### What I would do next (round 2)

1. Try docs/TEST-LISTESI.md on a real Windows PC (best: a school PC), then
   decide on releasing 0.1.5.
2. Review the 10 draft exercises and drop `taslak = true` from the ones
   that are fine.
3. Answer the questions above and in docs/ODEV-PAKETI.md; if Ödev paketi
   is a yes, build it on the exercise format.
4. Small leftovers from the notes: a comment above `else:` has no place to
   go; old `break`/`continue` lines can cross other symbols; a very wide
   diagram is still one shrunk PDF page.

## Release 0.1.5

Released 2026-12-16 on the owner's yes, as the one exception to "never
change the version". Commit `d25df7d` ("Release 0.1.5": CHANGELOG heading,
version 0.1.4 → 0.1.5 in Cargo.toml and Cargo.lock, nothing else). Before
it: `b0beba5` merged and reordered the release notes (no round 3 entry),
and all 6 CI jobs were green on it, including the Windows installer and
auto-update test. Locally: fmt, clippy, all tests and `cargo xtask check`
passed (cargo-deny and cargo-audit are not installed here; CI ran both).

**In it (short):** Alıştırmalar with Kontrol et and Koda uygula, Adım adım
çalıştır with İz tablosu, homework export (PNG, PDF over several pages,
SVG, Kopyala), syntax-error cards and Düzelt, Hata Defteri, flowchart
checks and Hazır kalıplar, the side flowchart, Açıklama notları, Son
çalışan sürüme dön, Python Rehberi, Hızlı dene, Sunum modu, code
pictures, the welcome tour and examples, Kodevi hakkında with licenses.

**Checks after the release (all passed, 2026-12-16):**
- Release workflow and the update-channel job both finished green; nothing
  was pushed to main while they ran.
- Release v0.1.5 is published (not a draft), marked latest, and its tag
  points at `d25df7d`.
- Its assets are exactly Kodevi-win-Setup.exe (34.5 MB; 0.1.4: 34.1 MB)
  and Kodevi-win-Portable.zip (27.0 MB; 0.1.4: 26.6 MB).
- The update channel feed that installed copies read
  (`.../releases/download/guncellemeler/releases.win.json`), downloaded
  from the public address, lists 0.1.5 (full and delta packages) as the
  newest version.
- Portable.zip opens without errors and holds `current/kodevi.exe`, the
  bundled Python (`current/python/python.exe`, `python315.dll`, tkinter)
  and `current/licenses/rust.html`.
- The release page text is exactly the 0.1.5 CHANGELOG section, in
  Turkish, with no names or internal details.

**Not tested:** nothing was tried by hand on Windows. Installing 0.1.5,
and an installed 0.1.4 updating itself to 0.1.5, were not tried on a real
computer (CI's end-to-end test covers install and update with a local
feed). docs/TEST-LISTESI.md is still for the owner.

## Release 0.1.6

Released 2026-12-16 on the owner's word "release", after round 3 was
finished, so the homework packages reach students. Commit `ba7f3f8`
("Release 0.1.6": CHANGELOG heading, version 0.1.5 → 0.1.6 in Cargo.toml
and Cargo.lock, nothing else). Before it: `5483e54` made the teacher entry
point to the guide on the project page, and all 6 CI jobs were green on
it, including the Windows installer and auto-update test. Locally: fmt,
clippy, all tests and `cargo xtask check` passed (cargo-deny and
cargo-audit are not installed here; CI ran both).

**In it (short):** Ödev paketi for students (open a package, solve it,
make the hand-in file) and the two teacher F1 commands (make a package,
check a folder of hand-ins).

**Checks after the release (all passed, 2026-12-16):**
- The Release workflow, with its update-channel job, finished green;
  nothing was pushed to main while it ran.
- Release v0.1.6 is published (not a draft), marked latest, and its tag
  points at `ba7f3f8`.
- Its assets are exactly Kodevi-win-Setup.exe (34.6 MB; 0.1.5: 34.5 MB)
  and Kodevi-win-Portable.zip (27.0 MB; 0.1.5: 27.0 MB).
- The update channel feed (`.../releases/download/guncellemeler/
  releases.win.json`), downloaded from the public address, lists 0.1.6
  (full and delta packages) as the newest version.
- Portable.zip opens without errors and holds `current/kodevi.exe`, the
  bundled Python (`current/python/python.exe`, `python315.dll`) and
  `current/licenses/rust.html`.
- The release page text is exactly the 0.1.6 CHANGELOG section, in
  Turkish, with no names or internal details.

**Not tested:** nothing was tried by hand on Windows, including
installing 0.1.6, an installed 0.1.5 updating itself, and the homework
package windows (open, save, folder). docs/TEST-LISTESI.md is still for
the owner.

## Release 0.1.7

Released 2026-12-17 on the owner's word "You can release if everything is
fully checked and tested, and ready to release", after round 9. Commit
`658541f` ("Release 0.1.7": CHANGELOG heading, version 0.1.6 → 0.1.7 in
Cargo.toml and Cargo.lock, nothing else). Before it: all 7 CI jobs were
green on round 8 (`39158d1`) and round 9 (`d7b77ba`), including the
Windows installer, auto-update and real-window test. Locally: fmt, clippy
(Linux and Windows), 346 tests and `cargo xtask check` passed (cargo-deny
and cargo-audit are not installed here; CI ran both).

**In it (short):** rounds 4 to 9: `.kdv` program files, the teacher
features and Ödev paketi removed, a much simpler screen, safer Kontrol et
and Hızlı dene, and everything fitting 1366×768 at 125 % with 40 px
buttons.

**Checks after the release (all passed, 2026-12-17):**
- The Release workflow, with its update-channel job, finished green;
  nothing was pushed to main while it ran. CI on the release commit is
  green too.
- Release v0.1.7 is published (not a draft), marked latest, and its tag
  points at `658541f`.
- Its assets are exactly Kodevi-win-Setup.exe (34.5 MB; 0.1.6: 34.6 MB)
  and Kodevi-win-Portable.zip (27.0 MB; 0.1.6: 27.0 MB).
- The update channel feed, downloaded from the public address, lists
  0.1.7 (full and delta packages) as the newest version.
- Portable.zip opens without errors and holds `current/kodevi.exe`, the
  bundled Python (`current/python/python.exe`, `python315.dll`) and
  `current/licenses/rust.html`.
- The release page text is exactly the 0.1.7 CHANGELOG section.

**Not tested:** nothing was tried by hand on a real Windows PC, including
installing 0.1.7 and an installed 0.1.6 updating itself.
docs/TEST-LISTESI.md is still for the owner.

## Round 3

Started 2026-12-16. The owner took the recommended answer to all 6 open
questions. Same hard rules as rounds 1 and 2; CI green before the next push.

### Answered (owner, 2026-12-16)

1. **The 10 exercises:** keep them as they are (still marked drafts; the
   owner changes any in `alistirmalar/`).
2. **Exercise check time limit:** stays 4 s.
3. **Hızlı dene:** keeps forgetting variables between lines.
4. **ZIP for Ödev paketi:** the recommendation was the `zip` crate, but
   the hard rules allow no new dependency. Built instead with Kodevi's own
   small ZIP code (files stored without compression, D-072). New question 1
   below.
5. **Teacher view:** in the same app, behind F1 commands, not on the main
   screen.
6. **Hidden checks:** no real hiding; the teacher may keep extra checks in
   an `ek-kontrol.toml` that is never handed out.

### Ödev paketi (from docs/ODEV-PAKETI.md)
- [x] Package file: write and read `.kodevi-odev` safely (size and entry
      limits, no `..` or absolute paths), without a new dependency.
      New `kodevi-ui::package`: a ZIP of a few named text files stored
      without compression, with its own CRC-32 (D-072). Only six fixed
      names are accepted; compressed, encrypted or foreign ZIPs, cut-off
      files and wrong CRCs are refused, never a crash (tests cut and flip
      every byte of a package). Checked that `unzip -t` and Python's
      `zipfile` read the files Kodevi writes. Not tested: Windows
      Explorer's own ZIP view (it should open them like any ZIP).
- [x] Student: open a package (Dosya aç, drag), solve it in the
      Alıştırmalar panel, Kontrol et, "Teslim dosyası oluştur" with an
      optional name form that is never saved (`4187b78`). A package opens
      like an exercise with its due date; it never counts as a solved
      built-in exercise, even with the same id. The hand-in is offered as
      `<name>-teslim.kodevi-odev` beside the package and holds the code,
      the last Kontrol et and, only if typed, name, class and number; the
      form closes after saving, so nothing typed stays. Dosya aç has a
      "Kodevi ödev paketi" file type (only for opening, not for saving).
      Kodevi had no command-line file opening before, so that was not
      added; double-click needs question 2 below. Test: opens, checks,
      hands in, reads the file back, and checks settings hold no name;
      snapshot `odev-paketi`. Not tested: the Windows Open/Save dialogs.
- [x] Teacher (F1): "Öğretmen: Ödev paketi oluştur" from the open
      exercise, or from the `.toml` exercise file in front; "Öğretmen:
      Teslimleri kontrol et" for a folder of hand-ins, with
      `ek-kontrol.toml` (`13cd78a`). The table shows the typed name (or
      the file name), class, number, the student's own result, and after
      Kontrol et the samples, checks and extra checks passed; every case
      runs, not only up to the first failure. Checks start only on a
      press, one file at a time, in the limited runner; code that deletes
      files or runs programs is not run and says so. "Kodu aç" opens the
      answer as a new unsaved file that is not run. Tests: making a
      package, a folder with good, wrong, risky and non-hand-in files,
      broken `ek-kontrol.toml`; snapshot `ogretmen-teslimler`. Not
      tested: the Windows folder picker; a folder with many hand-ins on a
      slow school computer.
- [x] A short teacher guide in Turkish (docs/OGRETMEN.md: making,
      handing out, checking, what is not hidden, `ek-kontrol.toml`),
      hand-test lines in docs/TEST-LISTESI.md and the changelog entry
      (`75a34c4`).

### Questions for the owner (round 3)

**Answered (owner, 2026-12-16): the recommended answer for all three.**
Kodevi keeps its own ZIP code; double-click opening waits for a later
round, after the Windows hand-test; the teacher commands stay in F1.
None of these needs a code change now.

1. **ZIP: keep Kodevi's own code or add the `zip` crate later?** The
   hard rules allow no new dependency, so Kodevi reads and writes its own
   small, strict ZIP subset (D-072). Recommended: keep it; it only has to
   read files Kodevi wrote, and it refuses anything else. Revisit only if
   teachers need packages made by other tools.
2. **Double-click to open a `.kodevi-odev`?** That needs a file type
   registered by the installer (registry entries, and removing them on
   uninstall), which Kodevi does not do today. Recommended: yes, in a
   later round, as its own small change with a Windows hand-test.
   Until then students use Dosya aç or drag the file onto Kodevi.
3. **Teacher view placement:** it is two F1 commands, as you chose. If
   teachers can't find them, a line on Hoş geldin could point to the
   guide. Recommended: wait for a teacher's feedback first.

### Not tested (round 3)

- Nothing was tried by hand on Windows: the Open, Save and folder dialogs,
  drag and drop of a package, and Windows Explorer's ZIP view of a
  package (it should open like any ZIP; `unzip` and Python's `zipfile`
  read it here).
- Checking many hand-ins on a slow school computer (each case may take up
  to 4 s).


## Round 4

The owner's round 4 list (2026-12-16): safety review of what students
already have, more Windows testing in CI, small fixes, then additions.
Same hard rules: no version change or release, no new dependencies, no
telemetry, made-up names only, push to main one item at a time with CI
green. Version stays 0.1.6.

### A. Safety review of what students already have (0.1.5 / 0.1.6)
- [x] `.kodevi-odev` reader (2414c63). Already safe: only exact file names
      are read, nothing is written to disk, sizes and the number of entries
      are capped, compressed entries are refused. Fixed: text in the due
      date, student fields and summary could be very long or carry hidden
      or right-to-left characters that change how a line looks; one start
      field skipped the text limit; the id had no length limit. Now cleaned
      and capped. Fuzz-style test: thousands of broken and random packages,
      none crash. Effect on 0.1.5/0.1.6 users: low, display only.
- [x] "Teslimleri kontrol et" (2ae7afc). Already safe: nothing runs before
      the press; each hand-in runs in the limited runner. Fixed: all
      hand-ins ran in one shared folder, so files one program left behind
      could change the next one's result; now each gets a fresh empty
      folder. A stuck hand-in could take 30 cases × 4 s; now its remaining
      cases are skipped after two time-outs and count as not passed (the table says so).
- [x] Hızlı dene and Kontrol et (1ca9033, 7df0e31). **Serious, see below.**
      Real limits are now in docs/GUVENLIK.md.
- [x] Fixes each have a test. Also f777623: the clipboard on Windows is
      now retried when another program holds it.

**Serious finding, for a possible quick 0.1.7:** in 0.1.5 and 0.1.6, code
run by Kontrol et and Hızlı dene could write, change or delete files as
the logged-in user, start programs and use the network. Students run
their own code, so the main risk is a teacher pressing Kontrol et or
"Teslimleri kontrol et" on a hand-in from someone else. Fixed in
1ca9033: in those two modes Python's audit hooks now stop opening files
for writing, deleting, renaming, starting programs and network use.
Honest limits: this is a guard inside Python, not an operating-system
sandbox; a determined program might find a way around it. The memory
limit (1 GB) is checked about every 150 ms, not enforced by Windows, so a
very fast allocation can go a little over before it is stopped. Normal
Çalıştır (F5) is unchanged, because students need to write files there.

### B. More Windows testing in CI
- [x] Real-window smoke test (ee3bb05, D-073), green on its first run. The
      installer job now starts the installed Kodevi three times: with an
      example program, the same on one CPU core, and with a `.kodevi-odev`.
      Each time it saves a screenshot, checks it is not blank, checks
      Windows says the window answers, measures memory and idle CPU, then
      closes the window and checks a clean exit. Numbers (GitHub Windows
      runner, 4 cores, 2026-12-16):

      | Run | Window after | Memory in use | Idle CPU (10 s) |
      | --- | --- | --- | --- |
      | example, first start after install | 2.2 s | 100 MB | 0 % |
      | same, 1 core | 0.19 s | 99 MB | 0 % |
      | ödev paketi | 0.25 s | 103 MB | 0 % |

      Budgets (section 13): start < 2 s, memory < 80 MB, idle ≈ 0 %. Idle CPU
      meets it. Start meets it after the first start. **Memory is about
      20 MB over.** Details in docs/PERFORMANS.md.
- [x] `.kodevi-odev` from the command line (ee3bb05): `kodevi file.py` or
      `kodevi package.kodevi-odev` opens that file after the last session;
      nothing runs. This is a command-line argument only, not a double-click
      file type (that was on the "not to do" list).
- [x] Exported PDFs in Linux CI (2123636): a new job checks all 7 sample
      PDFs (including the student-details one and the new landscape one)
      with `qpdf --check` and renders each with `pdftoppm`; any warning
      fails the job. qpdf and poppler are installed only inside that job.

### C. Small fixes from earlier notes
Moved to round 5 section E by the owner (2026-12-16); they were already
built, so they are ticked there.

### D. Hata Yardımcısı from the exercises / E. 10 more draft exercises
Dropped by the owner (2026-12-16, round 5: "Drop the rest of round 4").
Both were built locally (a "likely mistake" line after a failed Kontrol et,
65 more corpus programs with 3 new rules, exercises 11–20) but **not pushed**;
nothing of them is on main.

### Questions for the owner (round 4)

1. **Quick 0.1.7 for the Kontrol et safety fix?** Recommended: yes, after
   you hand-test it. 0.1.6 lets code run by Kontrol et or Hızlı dene change
   or delete files on the computer. Everything on main since 0.1.6 would go
   out with it.
2. **Memory at start is about 100 MB (budget 80 MB).** Recommended: look
   into it after the simpler app of round 5, since that removes a lot.

### Not tested (round 4)

- Nothing was hand-tested on a real Windows PC or a school PC. The real
  window ran only on a GitHub cloud runner.
- I could not open the CI screenshots myself (the download is blocked in
  my environment); the test only checks they are not blank (300+ colours).
- The safety guard was tested with the runner's tests (writing, deleting,
  starting programs, network), not with a deliberately clever attack.

Round 4 stopped here; the rest continues in round 5.

## Round 5

The owner's direction (2026-12-16): students' programs are saved as `.kdv`
files, all teacher features are removed, and the app must feel much, much
simpler: one thing at a time, big clear buttons, almost no technical words,
for beginners aged about 12–15 on weak school PCs. Same hard rules: no
version change or release, no new dependencies, no telemetry, made-up
names only, push to main one step at a time with CI green. Version stays
0.1.6.

### A. Remove all teacher features
- [x] Done in ea37cbf (CI green). Ödev paketi is gone completely: reader
      and writer, Dosya aç filter, drag and drop, command line, Teslim
      dosyası oluştur, teacher F1 commands, the hand-in screen,
      `ek-kontrol.toml`, custom exercise `.toml` files, the e2e package test,
      the `.gitattributes` line, the `odev-paketi` and `ogretmen-teslimler`
      screens, docs/OGRETMEN.md, docs/ODEV-PAKETI.md, their texts and teacher
      wording in README and CONTRIBUTING. The 10 built-in Alıştırmalar,
      Kontrol et with its locked-down runner and Hızlı dene's limits stay.
      A `.kodevi-odev` file gets the normal "can't open" note. D-074 and a
      CHANGELOG line. Not tested: dropping an old package file on the real
      Windows window.

### B. `.kdv`: Kodevi's own program file
- [x] Done in 7454958 and 75e32d5 (both CI green). New programs, saved
      examples and exercise answers are `.kdv`; Farklı kaydet offers `.kdv`
      first and `.py`; an opened `.py` saves back to `.py`; "Python dosyası
      olarak kaydet (.py)". Run, Adım adım, tracebacks, Hata Yardımcısı,
      İz tablosu, Son çalışan, recovery and recent files work for `.kdv`,
      with tests. The installer registers `.kdv` for the current user only
      and removes it on uninstall; portable registers nothing; the Windows
      e2e job checks the keys and opens a `.kdv` with `start` in the real
      window. Opening never runs it. docs/KDV-BICIMI.md and D-075.
      Not tested by hand: the order of types in the real Windows save
      dialog, the icon refresh in Explorer (only seen through CI), and
      `import` of another `.kdv` from a program (not possible, written in
      KDV-BICIMI.md).

### C. A much simpler app
- [x] docs/SADE-TASARIM.md first: each screen now, after, and what moves
      (cdc5a6b).
- [x] No VS Code parts: left icon bar, file tree and "Klasör aç", search
      panel, breadcrumb, status bar, file tabs, bottom panel tabs. Ctrl+F
      stays. One program at a time: opening another saves and closes the
      open one (D-077).
- [x] One simple top bar: logo, program name (click to rename on disk),
      quiet "Kaydedildi", Akış diyagramı | Kod switch, Adım adım, Çalıştır,
      and a ☰ menu for everything else, with key badges only there. New
      screen `menu`; `ara`, `klasor` and `kaydet` screens removed.
      Checklist on the new frame (akis, kod, menu, alistirma, gece and
      gunduz at 1366×768 100%): top bar has 6 clickable things, Çalıştır is
      the only strong colour, everything is 1–2 clicks away, bar buttons are
      40 px. Still failing (later steps): the Akış toolbar repeats Adım adım
      and has Türkçe/Python and Dışa aktar (C5), Kod shows the small
      flowchart (C6), Başlangıç is still the old Hoş geldin (C3). Not
      tested: 125% scale on a real screen, renaming on a real Windows disk.
- [x] Autosave, "Programım N" names in a Kodevi folder in Belgeler, quiet
      "Kaydedildi", Ctrl+S still works, recovery copies stay (cdc5a6b,
      D-076). Belgeler is read from Windows' own record, so a OneDrive
      Belgeler is found; if it is missing or read-only, programs go to
      Kodevi's own folder with a one-time note. Tests: saving into
      Programlarım, an exercise going on from its saved answer, the
      fallback. Not tested: a real OneDrive or network Belgeler on Windows,
      and the save timing by hand.
- [x] Başlangıç (home) instead of Hoş geldin: Yeni program, Programlarım
      with pictures, Örnekler, Alıştırmalar; rename and delete there;
      Hatalarım link (D-078). Delete moves the file to
      `silinen-programlar` in Kodevi's data folder rather than removing it.
      Recent files from elsewhere show too, without rename and delete.
      Screen `hosgeldin` is now `baslangic`. Checklist: "Yeni program" is
      the one strong button and the first thing read; nothing technical;
      cards are 40 px targets or bigger; Örnekler and Alıştırmalar need a
      scroll at 1366×768. Not tested: a Belgeler folder with many programs
      on a slow PC (the pictures are worked out in the background), and
      deleting across drives (OneDrive) on Windows.
- [x] Output only when it matters; error cards there; variables and İz
      tablosu inside the Adım adım card; Hızlı dene only if it fits the ☰
      menu. Output and error cards already opened only after a run (C2);
      now the Değişkenler tab is gone and the variables live in the Adım
      adım card in both modes, with plain type names ("tam sayı", "yazı").
      In Kod mode the card stands beside the code. "Tabloyu göster" opens
      İz tablosu. Hızlı dene stays in ☰. New snapshot `kod-adim` (before:
      none; after: kod-adim-*.png; also akis-adim-*.png). D-079.
      Checklist: the card's main button is the one strong button; buttons
      are 40 px; nothing wraps at 100 % and 125 %. Not tested: stepping a
      program with dozens of variables (the card scrolls).
- [x] Akış toolbar slimmed; the side card shows only the plain field.
      The toolbar is gone; a slim row of Ana program and functions shows
      only when the program has functions. The wheel zooms (Shift + wheel
      and dragging move); a small corner box has Geri al, −, %, +, Sığdır.
      Türkçe/Python is in Ayarlar, Dışa aktar only in ☰, Adım adım only in
      the top bar and step card. The side card lost "Python kodu" and
      "Kodda göster"; its buttons are 40 px. D-080. Before: akis-*.png
      from 03201e9; after: akis-*.png, akis-ekle-*.png, akis-adim-*.png.
      Checklist: outside the diagram there are the 7 top-bar controls
      plus 4 quiet corner buttons and the side card; one strong colour;
      no technical words. The corner box can cover a symbol at the
      bottom right until the diagram is moved. Not tested by hand: the
      wheel on a real mouse and a touchpad on Windows (owner question
      below).
- [x] Kod mode calm: the small flowchart beside the code off by default.
      Off unless turned on in Ayarlar; an old "off" stays off. Tests
      updated. D-081. Checklist (kod-*.png): only code and the top bar.
- [x] Ayarlar: one simple page, about 6 choices; old settings files still
      read without errors. Tema, Yazı boyutu, Akış diyagramındaki sözler,
      Kod görünümü, Güncellemeler, Kodevi'yi kaldır; fits at 1366×768
      without a scroll. Indentation, auto-close, the risky-code İpucu and
      Kodevi hakkında left the page (values kept). New test
      `an_old_settings_file_still_reads`. D-081. Before/after:
      ayarlar-*.png. Not tested: a real 0.1.6 settings file on Windows.
- [x] Words: no jargon on screen; shortcut badges only in ☰ and F1.
      Tooltips and the tour lost shortcut keys; texts naming the removed
      Dosyalar panel, tabs and "disk" were rewritten; "UTF-8/kodlama"
      became plain words. Ctrl+Z stays in the undo notices and F11/Esc in
      Sunum modu, where they are the way out.
- [x] First-start tour: at most 3 steps. Still 3; texts now point to
      Başlangıç and ☰ instead of the old panels.
- [x] F1 command list stays as the keyboard way to everything. Unchanged;
      its names for the small flowchart and Başlangıç were updated.
- [x] README, screenshots, GIF, TEST-LISTESI and SCREENS updated
      (190270b). SCREENS and Screen::ALL have 32 screens (new `menu`,
      `kod-adim`, `akis-bos`, `girdi`); all pictures rendered again in the
      three themes; the GIF has 8 frames. Also in this step: the output
      card no longer prints Python's English traceback after a crash; a
      plain row opens the error card instead (D-082).

### D. Additions
- [x] A calm "Program bitti" line; an obvious, big input box under the
      question (D-082). Muted end line ("Program bitti." or "Program
      durduruldu."); the answer box sits right under the question with an
      accent border and a Gönder button. New snapshot `girdi`. Also fixed:
      the snapshots with output never opened the output card, so their
      pictures showed no output since C2.
- [x] An empty program shows Başla → Bitir and one big "+ İlk adımı ekle"
      (D-082). New snapshot `akis-bos`; tested in the flowchart test.
- [x] Programlarım survives a missing or moved Belgeler folder (D-082). At
      start this was already handled (C1 fallback); now also while Kodevi
      is open: the folder is made again, or the fallback is used with one
      notice. Test `a_folder_that_goes_away_is_found_again`. Not tested on
      a real OneDrive or network Belgeler.

### E. Leftovers moved from round 4
- [x] Hata Defteri uses local time for "bugün" (a5e6eb2): the computer's
      own UTC offset, read once at start from Python, Türkiye's time until
      then; no new dependency. Not tested around midnight on Windows.
- [x] Comment above `else:` / `elif` shown beside that branch (55729cd):
      the else comment goes beside the first step of that branch; `elif`
      already worked; golden test for both.
- [x] `break`/`continue` lines no longer cross other symbols (67fa382); a
      golden rule checks no line crosses a symbol in every golden program.
- [x] Very wide flowchart → landscape PDF pages (ba1cc4d). Known limit: the
      first page can hold only a few steps when the next row is wide.
      Splitting sideways was not done (not simple and safe enough).
- [x] Exported PDFs checked in Linux CI (2123636): every sample PDF goes
      through `qpdf --check` (version checked to be 11.9.x, Ubuntu 24.04's
      package) and `pdftoppm`; any warning fails the job.

### Questions for the owner (round 5)

1. **Mouse wheel on the flowchart.** You asked for zoom on the wheel, so
   the plain wheel now zooms and Shift + wheel (or dragging) moves the
   diagram. Some students may expect the wheel to scroll a tall
   diagram. Recommended: keep it as it is and see how students use it
   at the hand test; switching back is a one-line change.

### Not tested (round 5)

Written per item above and gathered in the summary below.

### Round 5 summary

All of A–E is done and on main; the version is still 0.1.6 (no release).

**Commits (all CI green unless noted):** ea37cbf (A), 7454958 and
75e32d5 (B), cdc5a6b (autosave, D-076), 1052454 (top bar and ☰, D-077),
fbf7d0e (Başlangıç, D-078; its CI failed only in cargo-deny because Docker
Hub refused the runner), c338355 (CI: cargo-deny installed as a plain
binary, so a Docker Hub outage can no longer fail the build), 03201e9
(step card, D-079), c7c9384 (flowchart screen, D-080), a727c49 (Ayarlar,
Kod calm, words, D-081), c7cc6e0 (Program bitti, answer box, İlk adımı
ekle, Belgeler, D-082), and 190270b (error row in the output,
README, GIF, test list).

**Before / after pictures** (docs/ekran-goruntuleri, each in gece, gunduz
and yuksek-kontrast): `hosgeldin` → `baslangic`; `akis`, `akis-ekle`,
`akis-adim` (toolbar and Python box gone); `kod` (no small flowchart);
`ayarlar` (one page); `menu` (new); `kod-adim`, `akis-bos`, `girdi` (new);
`cikti`, `hata`, `duzelt`, `sunum`, `son-calisan` (now show the output
card, which the pictures had lost since C2; the error is a plain row);
`ara`, `klasor`, `kaydet`, `odev-paketi`, `ogretmen-teslimler` removed.
The README GIF now has 8 frames: baslangic, akis-bos, akis-ekle,
akis-adim, kod, girdi, hata, duzelt.

**Simplicity checklist per screen** (looked at the 1366×768 100 %
pictures; 5 s = what to press is obvious; 7 = at most about 7 clickable
things outside the diagram or code; one colour; plain words; 2 clicks;
40 px):

| Screen | Result |
| --- | --- |
| baslangic | Pass. "Yeni program" is the one strong button. Örnekler and Alıştırmalar need a scroll at 1366×768. Program cards are many targets, but each is one program. |
| akis-bos / akis | Pass. Top bar (6) plus "İlk adımı ekle"; corner box is quiet. |
| akis-ekle | Pass. Side card has the plain fields and 40 px buttons. |
| akis-adim | Pass. One strong "Sonraki adım"; with the output card open the diagram area is small and the corner box can cover the lowest symbol. |
| kod | Pass. Only code and the top bar. |
| kod-adim | Pass. Card beside the code, one strong button. |
| girdi | Pass. The answer box is right under the question, outlined, with Gönder. |
| cikti / sunum | Pass. Calm "Program bitti." line. |
| hata / duzelt | Pass now: no English traceback in the output, a plain row that opens the card. The card itself keeps "Ham Python çıktısı" (one click, folded). |
| ayarlar | Pass. Six choices, no scroll. |
| menu (☰) | Mixed: 11 items with key badges. Accepted, since it is the one place for everything else and is one click away. |
| alistirma | Mixed: two strong buttons (Çalıştır and Kontrol et), the card's buttons are smaller than 40 px, and the card needs a scroll once a check fails. |
| tanitim | Pass. Three steps, plain words. |

125 % scale was checked for the top bar and the step card only; the other
screens were not rendered at 125 %.

**What was removed:** every teacher feature and Ödev paketi; the left icon
bar, file tree, Klasör aç, search panel, breadcrumb, status bar, file tabs
and bottom-panel tabs; the Akış toolbar (Türkçe/Python moved to Ayarlar,
Dışa aktar to ☰); the "Python kodu" box and "Kodda göster" on the side
card; the Değişkenler tab (now in the step card); the small flowchart in
Kod mode by default; four Ayarlar rows (indentation, auto-close, risky-code
İpucu, Kodevi hakkında button); shortcut keys in tooltips and the tour;
Python's raw traceback in the output card.

**Not tested (round 5):** nothing by hand on a real Windows PC this round.
In particular: the real save dialog's type order and the `.kdv` icon in
Explorer (seen only through CI); autosave timing; a OneDrive, network or
USB Belgeler, and Belgeler going away while Kodevi is open; renaming and
deleting programs on a real disk and across drives; the mouse wheel on a
real mouse and touchpad; 125 % scale on most screens; the Gönder button
and focus in the real window; a real 0.1.6 settings file.

**Questions:** see "Questions for the owner (round 5)" above (one
question, about the mouse wheel).

**Next steps I'd suggest:**
1. Hand-test round 5 on a school PC with docs/TEST-LISTESI.md, then decide
   on a 0.1.7 release (owner's call).
2. Let the Örnekler/Alıştırmalar cards on Başlangıç fit without a scroll
   at 1366×768 (smaller cards or "Tümünü gör").
3. Keep the corner zoom box from covering the lowest symbol (move the
   diagram up when they overlap).
4. A calmer exercise card: one strong button, 40 px buttons, less to
   scroll.

## Round 6

The owner's direction (2026-12-17): go on without waiting, built from the
round 5 next steps; no release (version stays 0.1.6), same hard rules and
conventions as round 5. The round 5 question about the mouse wheel takes
its recommended answer: the plain wheel keeps zooming the flowchart.

- [x] Başlangıç: Örnekler and Alıştırmalar fit at 1366×768 without a
      scroll (smaller cards or "Tümünü gör"). Buttons beside the greeting,
      shorter program cards, Alıştırmalar before Örnekler: every heading
      shows at 100 % and 125 % (D-083).
- [x] Flowchart: the corner zoom box never covers a step. The buttons are
      now a slim column beside the drawing (D-083).
- [x] A calmer exercise card: one strong button, 40 px buttons, less to
      scroll. Outlined Kontrol et / İpucu / Koda uygula, 40 px buttons and
      list rows (D-083).
- [x] Every screen checked at 1366×768 and 125 %; fix what overflows.
      Also: the output card takes 3 of 10 parts of the height, and Ayarlar
      fits down to the update button at 125 % (D-083).
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 6 summary.

### Not tested (round 6)

- Nothing here was tried on a real Windows PC or with Windows' own 125 %
  setting; the 125 % look comes from snapshots drawn at 1093×614 logical
  pixels with scale 1.25.
- Ayarlar on an installed Kodevi (with "Kodevi'yi kaldır") was not drawn;
  that row may need a short scroll at 125 %.

### Round 6 summary

**Commits (CI green):** d707755 (all five items: output card height, zoom
column, Başlangıç, exercise card, Ayarlar; D-083, CHANGELOG, TEST-LISTESI,
pictures and GIF).

**Before / after:** at 125 % the output card used to take about half the
screen; now the program keeps about 70 %. The zoom box no longer floats
over the diagram. Başlangıç showed only Programlarım and the top of
Örnekler; now all three headings show. Ayarlar ended at the update
version line; now the update button shows too.

**Simplicity checklist per changed screen** (1366×768 at 100 % and 125 %,
gece / gunduz / yuksek-kontrast):

| Screen | 5-second rule | ≤ 7 things, 1 strong colour | No technical words | ≤ 2 clicks | 40 px | 1366×768 / 125 % |
| --- | --- | --- | --- | --- | --- | --- |
| baslangic | yes | cards are a list; 1 filled | yes | yes | yes | yes |
| akis, akis-ekle, akis-adim | yes | Çalıştır plus the side card's Ekle/Değiştir (see next steps) | yes | yes | yes | yes |
| alistirma, alistirma-akis | yes | yes, only Çalıştır | yes | yes | yes | yes, the hint text scrolls |
| ayarlar | yes | yes | yes | yes | yes | yes down to the update button |
| cikti, girdi | yes | yes | yes | yes | yes | yes |

**What was removed:** the floating zoom box over the diagram, and the
filled "Türkçe/Python" and exercise buttons.

**Not tested (round 6):** see "Not tested (round 6)" above.

**Questions:** none new. The mouse wheel keeps zooming (round 5 default).

**Next steps I'd suggest:**
1. Hand-test rounds 5 and 6 on a school PC with docs/TEST-LISTESI.md,
   then decide on a 0.1.7 release (owner's call).
2. Draw Ayarlar as on an installed Kodevi (with "Kodevi'yi kaldır") in
   the snapshots, and make it fit at 125 % too.
3. The "Yeni sürüm hazır" note's buttons are under 40 px; make them 40 px.
4. On the flowchart, the side card's Ekle/Değiştir is filled next to
   Çalıştır; keep one filled button per screen.
5. Exercise samples take a lot of room; show each sample on one short row.

## Round 7

Started on the owner's standing word (2026-12-17: go on without waiting;
releases wait for the owner). Built from the round 6 next steps 2–5; step
1 (hand test and 0.1.7) is the owner's. No release, version stays 0.1.6,
same hard rules and conventions.

- [x] Ayarlar drawn as on an installed Kodevi (with "Kodevi'yi kaldır") in
      the snapshots, and it fits at 125 %. "Kodevi'yi kaldır…" is a quiet
      button under the update button (D-084).
- [x] The "Yeni sürüm hazır" note's buttons are 40 px tall; its × is gone
      because "Sonra" does the same (D-084).
- [x] Flowchart: one filled button per screen (the side card's Ekle and
      Değiştir next to Çalıştır). All side-card buttons are outlined and
      40 px (D-084).
- [x] Exercise samples take less room: one small Girdi / Çıktı table
      (D-084).
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 7 summary.

### Not tested (round 7)

- Nothing was tried on a real Windows PC. The 125 % look comes from
  snapshots at 1093×614 with scale 1.25.
- With an update ready, Ayarlar at 125 % needs a short scroll for the last
  button; not changed.

### Round 7 summary

**Commits (CI green):** 1889358 (all four items; D-084, CHANGELOG,
TEST-LISTESI, pictures and GIF).

**Before / after:** the flowchart side card had a filled Ekle / Değiştir /
Sonraki adım next to the filled Çalıştır; now only Çalıştır is filled.
Ayarlar on an installed Kodevi had a fourth group for uninstalling, cut
off at 125 %; now it is one quiet button and the page fits. Each exercise
sample took a heading and two boxes; now all samples share one small
table.

**Simplicity checklist per changed screen** (1366×768 at 100 % and 125 %,
gece / gunduz / yuksek-kontrast):

| Screen | 5-second rule | ≤ 7 things, 1 strong colour | No technical words | ≤ 2 clicks | 40 px | 1366×768 / 125 % |
| --- | --- | --- | --- | --- | --- | --- |
| akis, akis-ekle, akis-kalip, akis-kaydet | yes | yes, only Çalıştır | yes | yes | yes | yes |
| akis-adim, kod-adim | yes | yes, only Çalıştır | yes | yes | yes | yes |
| ayarlar | yes | yes | yes | yes | yes | yes |
| guncelleme | yes | the note's button is filled (it is the one thing to do) | yes | yes | yes | Ayarlar needs a short scroll |
| alistirma, alistirma-akis | yes | yes | yes | yes | yes | yes |

**What was removed:** the uninstall group's title and text in Ayarlar (the
question still says the programs stay), the × on the update note, and the
"Örnek N" headings in the exercise card.

**Not tested (round 7):** see "Not tested (round 7)" above.

**Questions:** none new.

**Next steps I'd suggest:**
1. Hand-test rounds 5 to 7 on a school PC with docs/TEST-LISTESI.md,
   then decide on a 0.1.7 release (owner's call).
2. The pop-up boxes (save question, delete question, tour) still have
   buttons under 40 px; make them 40 px.
3. The error card's Düzelt and other buttons: check the 40 px rule and
   the one filled button there.
4. A snapshot of the exercise card after a wrong answer at 125 %, so the
   result box is checked too.

## Round 8

Started on the owner's standing word (2026-12-17: go on without waiting;
releases wait for the owner). Built from the round 7 next steps 2–4; step
1 (hand test and 0.1.7) is the owner's. No release, version stays 0.1.6,
same hard rules and conventions.

- [x] Pop-up boxes (save question, delete question, tour and the rest):
      buttons 40 px tall. Also the flowchart notes, Hata Defteri's Temizle
      question, the guide's back button and Son çalışan sürüm (D-085).
- [x] Error card: buttons 40 px tall, one filled button. The buttons now
      stay in view under the scrolling text; at 125 % they were below the
      fold before.
- [x] A snapshot of the exercise card after a wrong answer, checked at
      125 %. The existing "alistirma" screen already shows it; the result
      was below the fold, so it now comes right under Kontrol et.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 8 summary.

### Not tested (round 8)

- Nothing was tried by hand on Windows. The pop-ups, the error card and
  the exercise card were checked only in pictures Kodevi draws itself
  (gece, gunduz and yuksek-kontrast, 1366×768 at 100 % and 125 %).
- The error card's room is worked out from the editor's size; the
  pictures now measure the editor first, but a real window being resized
  while the card is open was not tried.

### Round 8 summary

**What changed:** pop-up boxes, the error card, the flowchart notes, Hata
Defteri's Temizle question, the guide's back button and Son çalışan
sürüm have 40 px buttons. The error card's buttons stay in view under its
scrolling text (at 125 % they were below the fold). After Kontrol et the
exercise result comes right under the buttons. Snapshots do one layout
pass first, so the pictures place the error card as the real app does.
Decision D-085.

**Checks:** clippy (Linux and Windows) clean, 346 tests passed, xtask
check passed, all 96 pictures and the GIF re-drawn.

**Simplicity checklist per changed screen** (1366×768 at 100 % and 125 %):

| Screen | 5-second rule | ≤ 7 things, 1 strong colour | No technical words | ≤ 2 clicks | 40 px | 1366×768 / 125 % |
| --- | --- | --- | --- | --- | --- | --- |
| kurtar, hakkinda, tanitim | yes | yes, one filled button in the box | yes | yes | yes | yes |
| hata, duzelt | yes | one filled button in the card | "Ham Python çıktısı" stays hidden until asked | yes | yes | yes, buttons now in view |
| son-calisan, hata-defteri, rehber-kart | yes | yes | yes | yes | yes | yes |
| alistirma | yes | yes, only Çalıştır | yes | yes | yes | yes, result now in view |

**What was removed:** nothing; the error card's single scrolling box is
now text that scrolls with the buttons fixed under it.

**Not tested (round 8):** see "Not tested (round 8)" above.

**Questions:** none new.

**Next steps I'd suggest:**
1. Hand-test rounds 5 to 8 on a school PC with docs/TEST-LISTESI.md,
   then decide on a 0.1.7 release (owner's call).
2. Every screen at 125 % in all three themes: fix anything cut off or
   below the fold.
3. The last small targets: the code preview's × and the guide's related
   word buttons are under 40 px.
4. High contrast: check by numbers that outlined buttons with accent
   words are easy to read.

## Round 9

Started on the owner's standing word (2026-12-17: go on without waiting;
releases wait for the owner). Built from the round 8 next steps 2–4; step
1 (hand test and 0.1.7) is the owner's. No release, version stays 0.1.6,
same hard rules and conventions.

- [x] Every screen at 125 % in gece, gunduz and yuksek-kontrast: fix
      anything cut off or below the fold. Nothing blocking found: every
      button and field is in view. Some panels are just short at 125 %
      (see Round 10).
- [x] The code preview's × and the guide's related word buttons: 40 px.
      Also the whole find bar, Satıra git, Hızlı dene, İz tablosu's
      Kopyala, the typing-ahead field and Rehber's "Örneği kopyala"
      (D-086).
- [x] High contrast: contrast numbers for outlined buttons with accent
      words, fixed where under 4.5 : 1. Accent words were already held to
      4.5 : 1 on every surface by the test; the button edge is now held
      to 3 : 1 in Yüksek kontrast too, and passes. Nothing needed fixing.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 9 summary.

### Not tested (round 9)

- Nothing was tried by hand on Windows. The 40 px find bar, Hızlı dene,
  İz tablosu and Rehber were checked only in pictures Kodevi draws itself
  (gece, gunduz and yuksek-kontrast, 1366×768 at 100 % and 125 %).
- Typing in the taller find and replace fields with a real keyboard and
  IME was not tried.

### Round 9 summary

**What changed:** the last buttons and fields under 40 px are now 40 px:
the find bar, Satıra git, Hızlı dene, İz tablosu's Kopyala, the
typing-ahead field, Rehber's "Örneği kopyala" and related words, and the
code preview's ×. Yüksek kontrast's button edges are now checked by the
test. Round 8's pictures were partly wrong because of a snapshot bug
(no Rehber card, flowchart and menu pictures shifted); fixed, and they
match round 7's again (D-086).

**Simplicity check (1366×768, 100 % and 125 %, all three themes):**

| Screens | 5 s | ≤ 7 things, one strong colour | No tech words | 2 clicks | 40 px | Fits |
|---|---|---|---|---|---|---|
| bul | yes | yes | yes | yes | yes, now | yes |
| hizli-dene, iz-tablosu | yes | yes | yes | yes | yes, now | yes, short panel at 125 % |
| rehber, rehber-kart | yes | yes | yes | yes | yes, now | yes |
| all others | yes | yes | yes | yes | yes | yes |

**What was removed:** nothing.

**Not tested (round 9):** see "Not tested (round 9)" above.

**Questions:** none new.

**Next steps I'd suggest:**
1. Hand-test rounds 5 to 9 on a school PC with docs/TEST-LISTESI.md.
2. At 125 %, Hızlı dene's history and İz tablosu show only a few rows:
   give the bottom panel more room when one of them is open.
3. Gece and Gündüz button edges are soft (about 1.5 : 1); after a hand
   test, decide whether a stronger edge looks better.

## Round 10

Started on the owner's standing word (2026-12-17). Built from the round 9
next steps 2–3; step 1 is the owner's. No release after 0.1.7, same hard
rules and conventions.

- [x] At 125 %, give the bottom panel more room while Hızlı dene or
      İz tablosu is open, so more rows show. Four tenths instead of three:
      about 5 lines of history and 4 table rows at 125 %, up from 2 (D-087).
- [x] Gece and Gündüz: measure a stronger button edge and show both in
      pictures; keep the soft one unless the new one is clearly better.
      A 3 : 1 edge outlines every card and field too and looks busier, so
      the soft one stays (D-087).
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 10 summary.

### Not tested (round 10)

- Nothing was tried by hand on Windows; the taller bottom card was
  checked only in pictures Kodevi draws itself (all three themes,
  1366×768 at 100 % and 125 %).
- The stronger edge was judged only from pictures, by me; the owner may
  see it differently on a real screen.

### Round 10 summary

**What changed:** Hızlı dene and İz tablosu get more room, so a small or
125 % screen shows more rows. Button edges in Gece and Gündüz were
compared with a stronger version and kept as they are.

**Simplicity check:** no change in buttons or words; all screens still
pass as in round 9. hizli-dene and iz-tablosu now show more rows at
125 %.

**What was removed:** nothing.

**Not tested (round 10):** see "Not tested (round 10)" above.

**Questions:** none new.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Keyboard only: walk every screen with Tab and Enter, and make sure the
   focus ring is always visible and the order makes sense.
3. Screen reader names: check that every icon-only button (×, arrows,
   Aa, ab, .*, the menu) has a Turkish name a screen reader can read.

## Round 11

Started on the owner's standing word (2026-12-17). Built from the round
10 next steps 2–3; step 1 is the owner's. No release, version stays
0.1.7, same hard rules and conventions.

- [x] Keyboard only: every screen with Tab and Enter; focus ring always
      visible, order makes sense. Buttons in iced 0.14 cannot take the
      focus (D-060), so instead every button's action is now reachable
      from F1 or a shortcut: Hızlı dene, the bottom card and İz tablosu
      were missing and are added, with a test (D-088).
- [x] Every icon-only button has a Turkish name for screen readers.
      Not possible: iced 0.14 has no screen reader support and adding it
      is a new dependency. Instead every icon-only button has a Turkish
      name on hover; two were missing and are added (D-088).
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 11 summary.

### Not tested (round 11)

- Nothing was tried by hand on Windows. The new F1 commands are covered
  by a test; the hover names were checked only in the code, since
  pictures do not show hover.
- Screen readers (Narrator, NVDA) still cannot read Kodevi's buttons.

### Round 11 summary

**What changed:** Hızlı dene, the bottom card and İz tablosu can be
opened from F1. The side panel's and the error card's × show their name
on hover, and the error card's × and the step card's "Tabloyu göster"
are 40 px.

**What could not be done:** real Tab focus on buttons and screen reader
names; both need things iced 0.14 does not have (D-088).

**Simplicity check:** no new buttons on screen; all screens still pass
as in round 9.

**What was removed:** nothing.

**Not tested (round 11):** see "Not tested (round 11)" above.

**Questions:** none new.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Words: read every Turkish sentence in the app for technical words
   and long sentences, and make them simpler where a 12-year-old would
   stop.
3. The first-run tour: check each of its steps at 125 % in all three
   themes, so nothing it points at is hidden.

## Round 12

Started on the owner's standing word (2026-12-17). Built from the round
11 next steps 2–3; step 1 is the owner's. No release, version stays
0.1.7, same hard rules and conventions.

- [x] Words: every Turkish sentence checked for technical words and
      long sentences; simpler where needed. The app's own words
      (locales/tr.toml) have no sentence over 16 words and no technical
      words left. In the error helper's 159 rules, the three longest
      sentences were split or simplified; Python words students learn in
      class (modül, import, `None`) stay.
- [x] First-run tour: every step at 125 % in all three themes. All three
      steps fit, with their text and buttons in view. Nothing to fix.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 12 summary.

### Not tested (round 12)

- Nothing was tried by hand on Windows. Tour steps 2 and 3 were checked
  in pictures made with a throwaway local change (not committed); only
  step 1 is in the committed pictures.
- Whether a 12-year-old understands every error text was judged only by
  me, not by a student.

### Round 12 summary

**What changed:** three error helper explanations are shorter. Nothing
else needed changing: the app's words and the first-run tour already
pass at 125 %.

**Simplicity check:** no change on screen; all screens still pass as in
round 9.

**What was removed:** nothing.

**Not tested (round 12):** see "Not tested (round 12)" above.

**Questions:** none new.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Speed: open a very long program (about 5,000 lines) and switch to
   Akış diyagramı; measure it with a test and fix anything slow.
3. Exercises: the same wording check as round 12 for the 20 exercises'
   texts and hints.

## Round 13

Started on the owner's standing word (2026-12-17). Built from the round
12 next steps 2–3; step 1 is the owner's. No release, version stays
0.1.7, same hard rules and conventions.

- [x] Speed: a 5,000-line program opens and shows as a flowchart in
      time; a test measures it. A 4,200-line program (3,502 symbols)
      opens and lays out as a flowchart in about 12 ms; the first frame
      takes about 40 ms, later frames about 31 ms. A new online check
      keeps a 5,000-symbol chart under 250 ms (it takes about 12 ms).
      Nothing was slow, so nothing needed fixing.
- [x] Exercises: wording check of the exercises' texts and hints. There
      are 10 on main, not 20 (11–20 were dropped in round 5). No
      sentence has 17 words or more. One hint said "ifade"; it now says
      "işlem". One long hint was split in two. Python words the
      exercises teach (değişken, döngü, `input()`) stay.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 13 summary.

### Not tested (round 13)

- Nothing was tried by hand on Windows. The flowchart frame times come
  from a throwaway local test on the cloud computer (not committed),
  not from a school PC.
- Whether a 12-year-old understands the exercise hints was judged only
  by me.

### Round 13 summary

**What changed:** a new online check that a very long program still
shows as a flowchart quickly; two exercise hints use simpler words.

**Simplicity check:** no change on screen; all screens still pass as in
round 9.

**What was removed:** nothing.

**Not tested (round 13):** see "Not tested (round 13)" above.

**Questions:** none new.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Memory at start: about 100 MB, about 20 MB over the 80 MB budget.
   Find what uses it and cut what can go without a new dependency.

## Round 14

Started on the owner's standing word (2026-12-17). Built from the round
13 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Memory at start: find what uses the memory and cut what can go.
      The installer job opened the real window three ways. Kodevi itself
      uses about 30 MB (31 MB with the software renderer); about 70 MB
      is the graphics card renderer. Limiting it to DX12 saves only
      3 MB. Software drawing alone would meet the budget but would make
      the flowchart and scrolling stutter on weak PCs, so the graphics
      card renderer stays (D-089). The installer job now measures the
      software renderer on every run, which also checks that it works
      on Windows.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 14 summary. No
      picture or app text changed, so CHANGELOG has nothing new;
      TEST-LISTESI asks for the memory number from Task Manager.

### Not tested (round 14)

- The numbers come from a GitHub Windows runner, which has no graphics
  card; a school PC with one may use more or less. Nothing was tried by
  hand.
- How smooth the software renderer would be on a weak PC was not
  measured; the stutter is judged from the cloud numbers in
  PERFORMANS.md.

### Round 14 summary

**What changed:** nothing in the app. The memory at start is explained
(D-089) and measured on every run.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 14):** see "Not tested (round 14)" above.

**Questions:** none. The choice to keep the graphics card renderer is
written in D-089 and can be changed later if a school PC shows a
problem.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md, including
   the new memory line (owner).
2. First start after installing takes 2–3 s on the runner (budget 2 s;
   later starts 0.3 s). Find out what the first start waits for.

## Round 15

Started on the owner's standing word (2026-12-17). Built from the round
14 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] First start: find out why the first start after installing takes
      2–3 s and shorten it if Kodevi is the cause. Kodevi now notes when
      each start-up step begins (only when the installer job asks).
      Kodevi's own work takes 30–70 ms. The wait is the window library
      reading every font installed on the computer before the first
      picture: 2.9–3.9 s on a cold start, about 10 ms later. Kodevi now
      starts that reading at once, beside the window and graphics card
      set-up (D-090). The reading itself cannot be skipped without
      changing the window library. Later starts take 0.3 s.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 15 summary. No
      picture or app text changed and the gain could not be measured
      cleanly, so CHANGELOG has nothing new; TEST-LISTESI asks for the
      first and second start times.

### Not tested (round 15)

- All times come from a GitHub Windows runner, whose cold font reading
  varied from 2.9 to 3.9 s between runs; a school PC with a hard disk
  may take longer. Nothing was tried by hand.
- How much the font change saves on a cold start with the graphics card
  renderer could not be shown: the runner's numbers vary more than the
  saving.

### Round 15 summary

**What changed:** fonts are read beside the window set-up on start; the
installer job notes each start-up step. One failed online check (two
timing lines written at once) was fixed on the first try.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 15):** see "Not tested (round 15)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md, including
   the start times and the memory line (owner).
2. Real-window typing check: in the installer job, type Turkish letters
   (ğ ü ş ı ö ç İ) into the real Windows window and check that the saved
   program has them, so part of the hand test runs on every change.

## Round 16

Started on the owner's standing word (2026-12-17). Built from the round
15 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Real-window typing: type Turkish letters into the real Windows
      window in the installer job and check the saved program has them.
      The installer job now opens a program, switches to Kod, types
      "# ğüşıöç İĞÜŞÖÇ @~₺", presses Enter and Ctrl+S, and checks that
      this line is the saved program's first line. It passed on both
      runs. A picture of the window after typing is kept with the job's
      files (pencere-yazma.png).
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 16 summary. No
      app code or picture changed, so CHANGELOG has nothing new.
      TEST-LISTESI asks for the same letters typed on a real Turkish Q
      keyboard, which the check does not cover.

### Not tested (round 16)

- The letters go into the window as finished characters, the way
  Windows passes on text from any keyboard layout. The Turkish Q
  keyboard itself (AltGr for @, ~ and ₺) was not used; that stays a hand
  test.
- On the first run the later step "the window applies 0.1.8 when closed"
  failed once: the window closed but no update was started. A re-run of
  the same commit passed. The cause was not found. The test closes the
  window within a split second of the download finishing, which a
  student would not do; this may be a timing edge in the test or in
  Kodevi. Not seen in any earlier run.

### Round 16 summary

**What changed:** the installer job types Turkish letters into the real
window and checks the saved file. Nothing in the app changed.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 16):** see "Not tested (round 16)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Update on close: find out why the update was not started once when
   the window closed right after the download finished. Make the test
   wait for Kodevi's own "update ready" state before closing, and make
   sure closing at any moment either applies the update or leaves it for
   the next close.

## Round 17

Started on the owner's standing word (2026-12-17). Built from the round
16 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Update on close: find out why the update was not started once
      when the window closed right after the download. Kodevi now notes,
      only when the installer job asks, when it knows the update is
      ready, when the close arrives and whether it started the update.
      The test waits for Kodevi's own "ready" before closing, and prints
      these steps and the packages folder. In both runs since, the close
      started the update and 0.1.8 was installed. The round 16 failure
      did not come back, so its cause is still not known; if it comes
      back, the printed steps show which step was missed.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 17 summary. No
      picture or app text changed, so CHANGELOG and TEST-LISTESI have
      nothing new.

### Not tested (round 17)

- The round 16 failure was seen once in four runs and not since; two
  green runs do not prove it is gone.
- The updater's log says it could not wait for Kodevi to close ("Access
  is denied") and went on at once. On the runner Kodevi had already
  closed. On a slow PC the updater would stop Kodevi itself; Kodevi has
  saved everything before it starts the updater, so no work is lost,
  but this was not tried.
- One online check failed on my own mistake (the test asked a folder
  for its size); fixed on the second try.

### Round 17 summary

**What changed:** when the installer job asks, Kodevi notes the steps of
closing with a downloaded update; the test waits for Kodevi's own
"ready" and prints those steps. Nothing a student sees changed.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 17):** see "Not tested (round 17)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Real-window run: in the installer job, run the example program in
   the real window, type an answer to its question, and check that
   Kodevi notes the program ended well, so writing and running a
   program are both checked on real Windows on every change.

## Round 18

Started on the owner's standing word (2026-12-17). Built from the round
17 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Real-window run: in the installer job, open the example program,
      press F5, type an answer to its question and check that Kodevi
      notes the program ended well. Kodevi writes these notes only when
      the installer job asks. It passed on Windows: the question came,
      the typed 7 reached the program and it ended well. A picture of
      the window after the run is kept with the job's files
      (pencere-calistirma.png).
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 18 summary. No
      picture or app text changed, so CHANGELOG and TEST-LISTESI have
      nothing new.

### Not tested (round 18)

- The check knows the program ended well, not what it printed; the
  printed lines are only in the picture. The run uses the Python on the
  GitHub runner, not a school PC's.
- One online check failed on the round 16 typing check: it read the
  saved program while Kodevi was still writing it. It now reads again;
  fixed on the second try.

### Round 18 summary

**What changed:** the installer job runs a program in the real window
and answers its question. Kodevi notes when a program asks a question
and how it ended, only when the job asks. Nothing a student sees
changed.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 18):** see "Not tested (round 18)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Real-window mistake: in the installer job, run a program with a
   mistake in the real window and check that Kodevi notes the error help
   card was shown, so the error help is checked on real Windows too.

## Round 19

Started on the owner's standing word (2026-12-17). Built from the round
18 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Real-window mistake: in the installer job, run a program that uses
      a name with no value and check that Kodevi notes the program ended
      with an error and showed the error help card. Kodevi writes these
      notes only when the installer job asks. It passed on Windows on
      the first try; the card was the one for a name with no value
      (calisma-zamani/isim-tanimsiz). A picture of the window with the
      card is kept with the job's files (pencere-calistirma-hata.png).
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 19 summary. No
      picture or app text changed, so CHANGELOG and TEST-LISTESI have
      nothing new.

### Not tested (round 19)

- The check knows a card was shown and which rule made it, not how the
  card looks; that is only in the picture. One kind of mistake was
  tried; the other rules are checked by `kodevi rules test` without a
  window.

### Round 19 summary

**What changed:** the installer job runs a program with a mistake in
the real window and checks that the error help card is shown. Kodevi
notes which card it showed, only when the job asks. Nothing a student
sees changed.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 19):** see "Not tested (round 19)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Real-window flowchart: in the installer job, switch the real window
   to Akış diyagramı and back, and check that Kodevi notes the
   flowchart was drawn and the code is unchanged.

## Round 20

Started on the owner's standing word (2026-12-17). Built from the round
19 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Real-window flowchart: in the installer job, switch the real
      window to Akış diyagramı and back, check that Kodevi notes the
      flowchart was drawn with the program's shapes, and that the
      program file is unchanged afterwards. Kodevi writes these notes
      only when the installer job asks. It passed on Windows on the
      first try: 5 shapes, back to Kod, file unchanged. A picture of the
      flowchart is kept with the job's files (pencere-akis.png).
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 20 summary. No
      picture or app text changed, so CHANGELOG and TEST-LISTESI have
      nothing new.

### Not tested (round 20)

- The check knows the flowchart was drawn and how many shapes it has,
  not how it looks; that is only in the picture. Adding a shape with
  the mouse in the real window is not checked.

### Round 20 summary

**What changed:** the installer job switches the real window to the
flowchart and back and checks the program file is unchanged. Kodevi
notes the view switches and the first flowchart drawing, only when the
job asks. Nothing a student sees changed.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 20):** see "Not tested (round 20)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Real-window long program: in the installer job, open a 5,000-line
   program in the real window, switch to the flowchart, and write down
   how long the first drawing takes on Windows (only written down, not
   checked against a limit at first).

## Round 21

Started on the owner's standing word (2026-12-17). Built from the round
20 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Real-window long program: in the installer job, open a 5,000-line
      program in the real window, switch to the flowchart, and write
      down how long the first chart takes to paint on Windows. Only
      written down, not checked against a limit. On the runner: 68 ms
      from the switch to the first chart painted (4,377 shapes on the
      page); the example program: 2 ms. Switching back left the file
      unchanged. Written in PERFORMANS.md. The flowchart check now also
      waits for Kodevi to say which view it shows before it switches
      again, so a slow chart cannot make it switch twice.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 21 summary. No
      picture or app text changed, so CHANGELOG and TEST-LISTESI have
      nothing new.

### Not tested (round 21)

- "Painted" means drawn into the window's picture; the time until the
  picture reaches the screen is not measured. One run on a fast
  computer; a school PC will be slower.

### Round 21 summary

**What changed:** the installer job times the first flowchart of a
5,000-line program in the real window (68 ms). Kodevi notes the first
chart after it is painted. Nothing a student sees changed.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 21):** see "Not tested (round 21)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Real-window typing speed: in the installer job, type 200 keys into
   the 5,000-line program in the real window and write down how long
   Kodevi takes per key, to check the 16 ms budget on Windows.

## Round 22

Started on the owner's standing word (2026-12-17). Built from the round
21 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Real-window typing speed: in the installer job, type 200 keys, one
      about every 60 ms, into a short program and into the 5,000-line
      program in the real window, and write down how long Kodevi takes
      from getting each key to drawing the code again (average and
      slowest), to check the 16 ms budget on Windows. Kodevi notes this
      only when the test asks for it. Only written down, not checked
      against a limit; a lost key or a hang fails. On the runner: the
      5,000-line program 0.3 ms on average, slowest 1.6 ms; the short
      program 0.2 ms, slowest 1.3 ms. All 200 keys reached the saved
      file both times. Written in PERFORMANS.md.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 22 summary. No
      picture or app text changed, so CHANGELOG and TEST-LISTESI have
      nothing new.

### Not tested (round 22)

- The time is Kodevi's own work only: from the moment Kodevi gets a key
  to the moment it has drawn the code into the window's picture. The
  time Windows takes to hand the key over, and the time the graphics
  card takes to put the picture on the screen, are not in it. One run
  on a fast computer; a school PC will be slower.

### Round 22 summary

**What changed:** the installer job types 200 keys into a short program
and into the 5,000-line program in the real window and writes down
Kodevi's time per key: 0.3 ms on average and 1.6 ms at most in the long
program, well inside 16 ms. Nothing a student sees changed.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 22):** see "Not tested (round 22)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Key to screen: in the installer job, also count the time from the
   test sending a key to Kodevi drawing it, so the time Windows takes
   to hand the key over is in the number too.

## Round 23

Started on the owner's standing word (2026-12-17). Built from the round
22 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Key to drawn code: in the installer job, also count the time from
      the test sending each key to Kodevi drawing it, so the time Windows
      takes to hand the key over is in the number too. Kodevi notes each
      draw that ends a key's time, with the wall clock, only when the
      test asks for it. Only written down, not checked against a limit.
      On the runner: the 5,000-line program 1.4 ms on average, but 5 of
      200 keys took 17–44 ms; the short program 0.8 ms, 1 key took 21 ms.
      Kodevi's own work stayed under 1.3 ms for every key, so those keys
      waited before Kodevi got them. The test names the slow keys. Written
      in PERFORMANS.md.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 23 summary. No
      picture or app text changed, so CHANGELOG and TEST-LISTESI have
      nothing new.

### Not tested (round 23)

- What held up the few slow keys: Kodevi busy with other work (for
  example the small flowchart beside the code), Windows, or the test
  script itself pausing between reading the clock and sending the key.
  The clocks give whole milliseconds. The time the graphics card takes
  to put the picture on the screen is still not in it. One run on a fast
  computer.

### Round 23 summary

**What changed:** the installer job now also times each key from the
moment the test sends it. Most keys take 1–2 ms, but a few keys in the
5,000-line program took 17–44 ms, longer than one frame. Kodevi's own
work for each key stays under 1.3 ms, so those keys waited before Kodevi
got them. Nothing a student sees changed.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 23):** see "Not tested (round 23)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Find what holds up the slow keys: when the test asks, have Kodevi
   note any other work that keeps it busy for more than 8 ms, and when
   each key reaches it, then fix the cause if it is Kodevi's.

## Round 24

Started on the owner's standing word (2026-12-17). Built from the round
23 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Find what holds up the slow keys: when the test asks, Kodevi notes
      every message it handles and every view it builds that takes more
      than 8 ms (by the message's name only), when each key reaches it,
      each save, each change of the window title, and any of its own
      notes that took over 8 ms to write. The installer job prints them
      beside the slow keys. Found, over 4 runs: no message, view or note
      took over 8 ms; each slow key (2–11 of 200, 17–62 ms) was sent
      10–80 ms after an auto-save. The window title loses its ● at each
      save, so I kept the title still while auto-save is on (3b0cd6c):
      the keys still waited, so the title was not the cause, and that
      change was taken back (b7a9ea7). Not fixed: the wait happens
      outside the parts of Kodevi that are timed.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 24 summary. No
      picture or app text changed in the end, so CHANGELOG and
      TEST-LISTESI have nothing new.

### Not tested (round 24)

- Where the wait after a save happens: drawing the whole window, putting
  the picture on the screen, or Windows itself (the save writes the file
  and makes sure it is on the disk). Only on the GitHub runner, which may
  behave differently from a school PC.

### Round 24 summary

**What changed:** the installer job now prints what Kodevi was doing
around each slow key. The slow keys come just after an auto-save, and
none of Kodevi's own steps takes over 8 ms then, so the wait is
somewhere not yet timed. A try at keeping the window title still did not
help and was taken back. Nothing a student sees changed.

**Simplicity check:** no change on screen.

**What was removed:** nothing.

**Not tested (round 24):** see "Not tested (round 24)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Time the whole picture after a save: when the test asks, note how
   long laying out and drawing the whole window takes and how far apart
   the pictures come, to tell whether the wait after a save is Kodevi
   drawing or Windows.

## Round 25

Started on the owner's standing word (2026-12-18). Built from the round
24 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Time the whole picture after a save: when the test asks, note when
      laying out the whole window, drawing it, or handling its events
      takes more than 8 ms, through a see-through wrapper around the
      window that changes nothing on screen (f4e1457). A third typing
      pass uses the software renderer (f6c4e33). Found: none of these
      took over 8 ms, and with the software renderer the waits were
      bigger (5.8 ms on average, slowest 152 ms, 15 of 200 keys over
      16 ms), still right after each save. So the wait is in putting the
      new picture on the screen after the top bar changed.
- [x] Keep the top bar still: each auto-save made "Kaydedildi" appear or
      go, and the Kod/Akış switch moved sideways by half the word's
      width every 1.5 s while typing. The word now always takes the room
      of the longest word (5d53c85). Next Windows run: software renderer
      0.8 ms on average, slowest 15 ms, no key over 16 ms; graphics card
      renderer 1.2–1.8 ms on average, 4–8 of 200 keys still 17–42 ms,
      still just after a save. Helped a lot with the software renderer;
      not fixed with the graphics card one.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 25 summary. The
      pictures moved the Kod/Akış switch a few pixels to the right on
      every screen. CHANGELOG has one bullet. TEST-LISTESI: nothing new.

### Not tested (round 25)

- Why a few keys still wait 17–42 ms after a save with the graphics card
  renderer. Only one run after the fix; the numbers move between runs.
- Only on the GitHub runner, which may behave differently from a school
  PC. Nobody looked at the real window by eye.

### Round 25 summary

**What changed:** the Kod/Akış switch at the top no longer jumps sideways
every time auto-save finishes while you type. With the software
renderer, the slow keys after a save are gone in the test; with the
graphics card, a few still wait up to about 40 ms.

**Simplicity check:** same number of things on screen, nothing new to
press, fits 1366×768. The switch sits a few pixels further right.

**What was removed:** nothing.

**Not tested (round 25):** see "Not tested (round 25)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Look-over of every screen: go through all 32 pictures at 1366×768 at
   100 % and 125 % and fix anything that is out of line, uneven or
   cramped (the owner asked early on for the screens to look neater).
   The last few rounds were about speed, so this goes back to how
   Kodevi looks.

## Round 26

Started on the owner's standing word (2026-12-18). Built from the round
25 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Look over every screen at 1366×768 at 100 % and 125 % against the
      simplicity checklist. Found: (1) every side panel's title started
      further left than its content; (2) Rehber's example code broke a
      long line in two, which reads as two lines of Python; (3) on the
      start screen, Programlarım used 4 columns and Örnekler 3, so the
      cards did not line up; (4) in Kodevi hakkında, the last licence
      name touched the scroll bar.
- [x] Fixed all four: the panel title has the same left room as the
      content; Rehber code keeps each line whole and scrolls sideways
      when too long; Programlarım uses the same columns as Örnekler;
      the licence list keeps clear of its scroll bar. Pictures checked
      again at 125 % (night) and 100 % (day).
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 26 summary. Every
      picture rendered again; CHANGELOG has three bullets; TEST-LISTESI:
      nothing new to hand-test beyond its look-over items.

### Not tested (round 26)

- Only self-rendered pictures; nobody looked at the real window. The
  sideways scroll in Rehber's code box was not tried with a mouse.

### Round 26 summary

**What changed:** side panel titles line up with their content, Rehber
code no longer breaks long lines, and the start screen's program and
example cards line up in the same columns.

**Simplicity check:** nothing new to press; same number of things on
each screen; fits 1366×768 at 100 % and 125 %.

**What was removed:** nothing.

**Not tested (round 26):** see "Not tested (round 26)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Look-over part two: the same check for the day and high-contrast
   themes at 125 %, and for the smallest window (1024×640), fixing what
   is out of line there.

## Round 27

Started on the owner's standing word (2026-12-18). Built from the round
26 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Look over every screen in the day and high-contrast themes at
      125 %, and in the smallest window (1024×640) at 100 %. Found:
      (1) an empty tick box (Ayarlar, Diyagramı kaydet) had an edge that
      could hardly be seen, worst in Yüksek Kontrast; (2) the flowchart
      does not cut off its text at its edge, so a long Açıklama note
      could draw over the zoom buttons beside it; (3) the test pictures
      never told the flowchart how big its area is, so the 1024×640
      pictures placed the diagram as if the area were wider.
- [x] Fixed: tick boxes have one style with a clear edge in every theme
      (the quiet text color, accent when ticked or under the mouse); the
      flowchart area keeps everything it draws inside itself (a new
      see-through wrapper, `clip.rs`); the test pictures now give the
      flowchart its size, as the real window does on its first frame.
      The 1366×768 pictures stayed the same apart from the tick boxes.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 27 summary. All
      pictures rendered again; CHANGELOG has two bullets; TEST-LISTESI:
      nothing new.

### Not tested (round 27)

- Only self-rendered pictures with the software renderer. Whether the
  graphics card renderer also cuts off a long note at the diagram's edge
  was not seen by eye.

### Round 27 summary

**What changed:** empty tick boxes are easy to see in every theme, and a
long note in the flowchart no longer runs over the zoom buttons.

**Simplicity check:** nothing new to press; same number of things on
each screen; fits 1366×768 at 100 % and 125 %, and 1024×640.

**What was removed:** nothing.

**Not tested (round 27):** see "Not tested (round 27)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Keyboard look-over: go through the main screens with only the Tab
   key and check that the focused thing is always clearly marked and
   that the order makes sense, fixing what is missing.

## Round 28

Started on the owner's standing word (2026-12-18). Built from the round
27 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Keyboard look-over: go through the start screen, Kod, Akış
      diyagramı, the side panels and the dialogs with only the Tab key,
      and list where the focused thing is not clearly marked or the
      order does not make sense. Found:
      - Buttons cannot take the keyboard in iced 0.14, so Tab only moves
        between text fields. This was already known (D-060, D-088): the
        button actions are in the command list (F1), and question boxes
        answer to Enter and Esc. A button that can take the keyboard
        would need a new widget of our own; left for later.
      - The start screen's rename field had the plain look, without the
        coloured ring that every other text field shows while typing.
      - The Python Rehberi could not be used without the mouse: opening
        it with Ctrl+Shift+R left the keyboard in the code, and Enter in
        its search field did nothing.
      - All other text fields (find and replace, Satıra git, the command
        list, Hızlı dene, the answer field, the flowchart's forms, the
        top-bar rename) have the ring and do something on Enter.
- [x] Fix the listed problems, smallest change first: the rename field
      has the same ring as the others; opening the Rehber puts the
      keyboard in its search field, and Enter opens the first match. A
      test drives this with keys only.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 28 summary.

### Not tested (round 28)

- Only with the simulated keyboard in the tests and self-rendered
  pictures. Whether the Rehber's search field really gets the keyboard
  in a real window on Windows was not tried by hand.
- No picture shows the start screen while a name is being changed, so
  the rename field's new ring was not seen in a picture; it uses the
  same look as the other fields, which were.

### Round 28 summary

**What changed:** the Python Rehberi works from the keyboard (Ctrl+Shift+R,
type, Enter), and the start screen's rename field shows the same
coloured ring as every other field.

**Simplicity check:** nothing new to press; same number of things on
each screen; fits 1366×768 at 100 % and 125 %.

**What was removed:** nothing.

**Not tested (round 28):** see "Not tested (round 28)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Wording look-over: read every button, title and message on the start
   screen, Kod, Akış diyagramı, the side panels and the dialogs, and
   shorten anything long or technical so a 12-year-old understands it.

## Round 29

Started on the owner's standing word (2026-12-18). Built from the round
28 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Wording look-over: read every button, title and message in
      `crates/kodevi-i18n/locales/tr.toml` and list what is long,
      technical or named two ways. Found:
      - The error side panel had two names: "Hatalar" on the panel,
        "Hatalarım" on the start screen and in the command list
        ("Hatalarım'ı aç ya da kapat").
      - The command list said "Yeni dosya" and "Dosya aç" where the menu
        and the start screen say "Yeni program" and "Aç".
      - A Python string was "yazı" in the variable type label and the
        flowchart's Girdi form, but "metin" in the writing guide, the
        Rehber, the error rules and the exercises.
      - The writing guide said "ondalıklı sayı"; the app says "ondalık
        sayı" everywhere.
      - Three messages used words a 12-year-old would not know: "karışık
        satır sonları … CRLF olacak", "Geçersiz ifade" and "Ham Python
        çıktısı".
      - Left as is: "Hata Defteri" stays as the heading of the list
        inside Hatalarım, since it names the list, not the panel.
- [x] Fix the listed problems, smallest change first: one word each
      (D-091), and plainer words for the three messages. "dosya" still
      finds Yeni program and Aç in the command list.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 29 summary.

### Not tested (round 29)

- No picture shows the line-ending note or the regex error; their new
  words were only read in the text file.
- Whether "metin" matches the words a teacher uses in class was not
  asked; it follows the writing guide.
- The first push failed one Linux check: the auto-save recovery test
  waited at most 6 s for a copy that is written after 2 s, and the busy
  test machine was later than that. The test now waits up to 22 s; it
  still checks that nothing is written before the 2 s. Code unchanged.

### Round 29 summary

**What changed:** each thing has one name on every screen (Hatalarım,
Yeni program, Aç, metin), and three messages use plain words.

**Simplicity check:** nothing new to press; same number of things on
each screen; fits 1366×768 at 100 % and 125 %.

**What was removed:** the second names; the line-ending type (CRLF/LF)
from the note.

**Not tested (round 29):** see "Not tested (round 29)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Empty and first-time look-over: open each side panel, tab and dialog
   with nothing in it yet (no programs, no errors, no exercises solved,
   empty flowchart) and make sure each says in one line what to do
   first.

## Round 30

Started on the owner's standing word (2026-12-18). Built from the round
29 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Empty and first-time look-over: each side panel, bottom tab and
      dialog with nothing in it yet (no programs, no errors, no exercises
      solved, empty flowchart, empty output and Hızlı dene) and list
      where it does not say in one line what to do first. Rendered with
      a throw-away test (not kept) at 1366×768. Found:
      - A new program in Kod was a blank white page with only a line
        number: nothing said to type code there and press Çalıştır.
      - Rehber with no match said only that nothing was found, with no
        next step, and the line sat 8 px left of the search field and
        the entries.
      - Empty Hatalarım named "Hata Yardımcısı", a name the student never
        sees anywhere else.
      - Fine as they are: the start screen without programs, the empty
        flowchart (its own hint and İlk adımı ekle), Alıştırmalar with
        none solved, Hızlı dene's first line. The output card stays
        hidden until something runs, by design.
- [x] Fix the listed problems, smallest change first:
      - An empty program shows one faint line on line 1: "Python kodunu
        buraya yaz, sonra Çalıştır'a bas." It is drawn in the interface's
        letters, not the code font, so it does not read as code (in
        Yüksek Kontrast the faint colour is still bright). It is not text
        in the file and goes away with the first letter typed.
      - Rehber's "nothing found" adds "Başka bir kelime dene: print,
        döngü, liste." and lines up with the entries.
      - Empty Hatalarım says "Kodevi" instead of "Hata Yardımcısı".
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 30 summary.

### Not tested (round 30)

- No kept picture shows an empty program; the hint was seen in the
  throw-away pictures in all three themes, at 100 % and 125 %, only with
  the software renderer.
- Whether a student tries to delete the faint hint as if it were text
  was not tried with a person.

### Round 30 summary

**What changed:** a new, empty program says what to do first; the
Rehber says what to try when nothing matches.

**Simplicity check:** nothing new to press; the hint is one faint line
that leaves with the first letter; fits 1366×768 at 100 % and 125 %.

**What was removed:** the name "Hata Yardımcısı" from the empty
Hatalarım panel.

**Not tested (round 30):** see "Not tested (round 30)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Small-window look-over: render every screen at 1024×640 and at
   1280×720 at 125 %, and fix anything cut off, overlapping or
   scrolled out of reach.

## Round 31

Started on the owner's standing word (2026-12-18). Built from the round
30 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Small-window look-over: render every screen at 1024×640 and at
      1280×720 at 125 %, and list anything cut off, overlapping or
      scrolled out of reach. All 32 screens, Gündüz theme, both sizes,
      looked at one by one. Found:
      - İz tablosu: with the rows scrolled, the top row is half hidden
        right under the column titles with nothing between them, so it
        looks as if the row and the titles overlap.
      - Fine as they are (each scrolls with a visible bar, and every
        button stays in view): the start screen's example cards, the
        flowchart help card's Şekiller list, Alıştırmalar' result
        cards, Hatalarım's last entry, the step card's Değişkenler at
        1024×640, the error card's text at 1024×640 (its buttons stay
        put) and Hakkında's thank-you list.
      - Long code lines in Sunum modu at 1024×640 run past the right
        edge, the same as long lines in the normal Kod view; lines are
        not wrapped, by design. Left as it is.
      - Nothing found cut off without a way to scroll to it, and no
        dialog or menu larger than the window.
- [x] Fix the listed problems, smallest change first:
      - İz tablosu draws a thin line under the column titles, as wide
        as the table, so a half-scrolled row reads as scrolled.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 31 summary.

### Not tested (round 31)

- All pictures come from the software renderer, not a real Windows
  window; Windows' own window frame and taskbar take more room on a
  real 1366×768 or 1280×720 screen.
- Scrolling itself (wheel, dragging the bar) at these sizes was not
  tried by hand; only the still pictures were looked at.
- The new line under the İz tablosu titles is faint in Gündüz on
  purpose; whether it is enough on a dim school projector is not known.

### Round 31 summary

**What changed:** the İz tablosu has a thin line under its column
titles. The rest of the small-window look-over found nothing cut off
for good: what does not fit scrolls.

**Simplicity check:** nothing new to press; one thin line; fits
1024×640, 1280×720 at 125 % and 1366×768 at 100 % and 125 %.

**What was removed:** nothing.

**Not tested (round 31):** see "Not tested (round 31)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Dark-theme look-over: render every screen in Gece and Yüksek
   Kontrast at 1366×768 and fix any text, line or icon that is too
   faint or too loud next to the rest.

## Round 32

Started on the owner's standing word (2026-12-18). Built from the round
31 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Dark-theme look-over: render every screen in Gece and Yüksek
      Kontrast at 1366×768 and list any text, line or icon that is too
      faint or too loud next to the rest. All 32 screens in both themes
      looked at, and the theme's colors measured against each other.
      Found:
      - The flowchart's undo arrow, when there is nothing to undo, was
        drawn in the line color: about 1.3:1 on the canvas in Gece, so
        it nearly vanished, and light grey in Yüksek Kontrast, so it
        looked available. Every other unavailable button is dimmed to
        half instead.
      - Fine as they are: interface and code text (already checked by
        the contrast test for every theme), the flowchart shapes and
        their words, the find highlight, the error underline, the
        "son çalışan sürüm" changes, the dimmed screen behind dialogs.
        The Gündüz preview in Ayarlar is a bright tile in the dark
        themes; it shows what Gündüz looks like, so it stays.
- [x] Fix the listed problems, smallest change first:
      - An unavailable flowchart tool is drawn half way between the
        text color and the canvas: visible but plainly off in all
        three themes. Mixed by hand, because an icon's tint ignores a
        see-through color in the software renderer.
- [x] Pictures, TEST-LISTESI, CHANGELOG and the round 32 summary.

### Not tested (round 32)

- Pictures come from the software renderer only. Whether the Windows
  (wgpu) renderer also ignores a see-through icon tint was not checked,
  so other unavailable buttons may show their icons brighter than their
  words there; their words are dimmed either way.
- The colors were judged on one screen, not on a school projector.

### Round 32 summary

**What changed:** the flowchart's undo arrow is dimmed, not hidden or
bright, when there is nothing to undo.

**Simplicity check:** nothing new to press; one icon changes shade;
fits 1366×768 at 100 % and 125 %.

**What was removed:** nothing.

**Not tested (round 32):** see "Not tested (round 32)" above.

**Questions:** none.

**Next steps I'd suggest:**
1. Hand-test 0.1.7 on a school PC with docs/TEST-LISTESI.md (owner).
2. Words look-over: read every message, hint and error text in
   locales/tr.toml once more for words a 12-year-old might not know,
   and replace them with plainer ones.

## Round 33

Started on the owner's standing word (2026-12-18). Built from the round
32 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Words look-over: read every message, hint and error text in
      locales/tr.toml once more and list words a 12-year-old might not
      know. Also read the error card rules (rules/) for the same words.
      Found: "dışa aktar" (command list), "özyineleme" (Faktöriyel
      example), "Özyinelemeli" first in the RecursionError card and
      "kodlama" in the generic UnicodeDecodeError card. Kept on purpose:
      school words (girinti, değişken, fonksiyon, parametre, metot,
      modül), file format names (PNG, PDF, SVG, each with a plain line
      under it), "panoya kopyala" (Windows' own words) and the rare
      generic cards about bytes and weak references, which a beginner
      almost never meets.
- [x] Replace them with plainer words, smallest change first.
      komut.disa-aktar is now "Akış diyagramını resim ya da PDF olarak
      kaydet" (the command list still finds it by "dışa aktar");
      ornek.faktoriyel-aciklama is "Döngüyle ve kendini çağıran
      fonksiyonla." (kept to two lines like the other example cards);
      RecursionError puts "Kendini çağıran" first and
      "özyinelemeli" in brackets, like the specific rule already did;
      UnicodeDecodeError says "biçim" like the specific UTF-8 rule.
- [x] TEST-LISTESI, CHANGELOG and the round 33 summary.

### Not tested (round 33)

- The new words were only seen in the software-rendered pictures and
  the automatic tests, not in a real window on Windows.
- Whether a 12-year-old really finds the new words plainer: only the
  owner or a student can tell.

### Round 33 summary

- **What changed:** four texts use plainer words (command list entry,
  Faktöriyel example line, two error cards). The command list also
  answers to "dışa aktar", so the old word still finds it.
- **Simplicity check:** no new buttons or screens; the texts are shorter
  or say what happens ("resim ya da PDF olarak kaydet") instead of a
  technical verb.
- **What was removed:** the words "dışa aktar" (from what the student
  reads), "özyineleme" as a first word, and "kodlama" from one card.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md.
  2. Next round: a keyboard look-over. Try every screen with only the
     keyboard (Tab, Enter, Esc, the shortcuts in F1) and fix any place
     where a key does nothing or does something surprising.

## Round 34

Started on the owner's standing word (2026-12-18). Built from the round
33 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Keyboard look-over: list every shortcut and what Enter and Esc do
      on each screen. Read `shortcut`, `escape` and the Escape and
      ConfirmEnter handlers in app.rs. Every question box (also the
      tour and Hakkında) answers Enter and Esc; the palette, find bar,
      Satıra git, rename fields, Sunum and the flowchart form close with
      Esc; F1, F3, F5, F10, F11 and the Ctrl shortcuts match by Latin
      letter, so Turkish Q and F keyboards work the same.
- [x] Find keys that do nothing or something surprising. Found: Esc did
      nothing on the ☰ menu, and in the flowchart Esc dropped the picked
      symbol but left the save card (Resim / PDF olarak kaydet) open.
      With a Hazır kalıp open, Esc closed the whole chooser instead of
      going back to the list, unlike its Vazgeç.
- [x] Fix them, smallest change first. Esc now closes the ☰ menu (after
      the palette, before the find bar), and in the flowchart it closes
      the save card or the kalıp first, the same as their Vazgeç. Test
      `escape_closes_the_menu_and_the_flowchart_cards`. Left as it is on
      purpose: Esc does not close a side panel (Ayarlar, Hatalarım,
      Rehber, Alıştırmalar), because Esc in the code is also used to drop
      extra cursors and a panel vanishing then would surprise more.
- [x] TEST-LISTESI, CHANGELOG and the round 34 summary.

### Not tested (round 34)

- The keys were checked with the app's key simulator in tests, not on a
  real Windows keyboard. Whether Windows sends Esc to Kodevi while the ☰
  menu is open was not checked by hand.
- Buttons can't take the keyboard focus in iced 0.14, so moving between
  buttons with Tab is still not possible; that is a limit of the
  library, not changed here.

### Round 34 summary

- **What changed:** Esc closes the ☰ menu and the flowchart save card;
  with a Hazır kalıp open it goes back to the list.
- **Simplicity check:** no new buttons; one more way out for a key
  students already press to "get out".
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md.
  2. Next round: an empty and odd input look-over. Run each example and
     exercise check with empty input, a very long line and Turkish
     letters, and make sure every message Kodevi shows still reads well
     and nothing overflows its card.

## Round 35

Started on the owner's standing word (2026-12-18). Built from the round
34 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Odd input look-over: try the exercise checks and the messages
      Kodevi shows with empty input, a very long line and Turkish
      letters. Rendered the Alıştırma screen's result card (a failed
      sample) with a temporary, uncommitted change to its snapshot setup:
      a 280-letter Turkish line with no spaces as input and output, an
      empty input and empty output with an 80-word expected line, and a
      60-line output.
- [x] List any message that reads badly or overflows its card. Found: a
      long line with no spaces ran past the right edge of its box (cut
      off under the border); 60 lines of output made one very tall box
      that pushed the hint and the rest out of sight. Empty input and
      empty output read well ("(hiçbir şey yazmadı)"); Turkish letters
      draw fine.
- [x] Fix them, smallest change first. The Girdi, Beklenen and Programın
      yazdığı boxes now break a long word anywhere
      (`Wrapping::WordOrGlyph`) and show at most 12 lines: 11 lines and
      "… ve N satır daha" (new key `alistirma.daha-satir`). Test
      `a_long_output_is_cut_with_a_count`. Re-rendered and looked at
      both cases.
- [x] TEST-LISTESI, CHANGELOG and the round 35 summary.

### Not tested (round 35)

- Seen only in software-rendered pictures and a unit test, not in a real
  window on Windows.
- Only the Alıştırma result card was tried with odd input; the Çıktı
  panel and the error cards were not part of this round.

### Round 35 summary

- **What changed:** the exercise result boxes wrap very long lines and
  stop after 12 lines with a count of the rest.
- **Simplicity check:** no new buttons; the card stays short enough that
  the hint under it is still in reach.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md.
  2. Next round: the same odd input look-over for the Çıktı panel and
     the Hata Yardımcısı cards (a very long error line, a file name with
     Turkish letters and spaces, a very long variable name).

## Round 36

Started on the owner's standing word (2026-12-18). Built from the round
35 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Odd input look-over for the Çıktı panel and the Hata Yardımcısı
      cards: a very long output line, a file name with Turkish letters
      and spaces, a very long variable name. Rendered the Çıktı and Hata
      screens with a temporary, uncommitted change to their snapshot
      setup: a 280-letter Turkish line with no spaces printed, the same
      text typed where a number was asked, and the file named
      "Ödev Çalışmam 3.py".
- [x] List anything that reads badly or overflows. Found: the long
      printed line ran off the right edge of the Çıktı panel; the long
      value in the error title ran under the card's × button and off the
      card, and the same in "Ne oldu?" and in the error row under the
      output. The Turkish file name with spaces reads fine.
- [x] Fix them, smallest change first. The Çıktı text breaks a long word
      anywhere (`Wrapping::WordOrGlyph`). The Hata Yardımcısı shows a
      value taken from Python's message cut to 40 letters with "…",
      keeping its quotes (kodevi-errors `shown_value`); only the card's
      words change, the message, Python'un kendi mesajı and the copied
      report keep the whole value. The card's title, its marked texts,
      the error row and the variable lines also wrap, for a very long
      code line or variable. Test
      `a_very_long_value_is_cut_on_the_card_but_kept_in_the_message`.
- [x] TEST-LISTESI, CHANGELOG and the round 36 summary.

### Not tested (round 36)

- Seen only in software-rendered pictures and unit tests, not in a real
  window on Windows.
- A very long variable name in the card's variable list was not drawn
  (the Hata screen's error shows no variable list); its line now wraps
  like the rest, untried.
- Whether wrapping a very long output line makes the Çıktı panel slow
  with thousands of such lines was not measured.

### Round 36 summary

- **What changed:** long lines stay inside the Çıktı panel and the error
  card; a very long value is shortened with "…" in the card's words.
- **Simplicity check:** no new buttons; the card's title stays one or two
  lines and clear of its close button.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md.
  2. Next round: a speed check of the Çıktı panel. Time a program that
     prints 5,000 long lines with the snapshot renderer and a test, and
     if drawing slows down, keep only the last part of the output on
     screen with a line saying how much was left out.

## Round 37

Started on the owner's standing word (2026-12-18). Built from the round
36 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Speed check of the Çıktı panel: find how much output it keeps and
      time drawing 5,000 long lines. It kept the last 1,000 lines but had
      no limit on letters. Timed whole `--snapshot cikti` runs with a
      temporary, uncommitted change that prints N lines of W letters:
      1,000 × 300 letters 0.30 s, one line of 1,000,000 letters 1.1 s,
      of 5,000,000 letters 5.1 s (an ordinary 1,000 × 40 letters 0.08 s).
- [x] If drawing is slow, show only the last part with a line saying how
      much was left out. The panel now keeps at most 60,000 letters and
      3,000 per line (D-092): older lines go with the existing "En eski
      satırlar silindi." line, a too-long line ends in "…". The same
      runs now take 0.10 s, 0.07 s and 0.07 s. Test
      `a_very_long_line_is_cut_and_long_output_keeps_its_end`.
      PERFORMANS.md has the numbers.
- [x] TEST-LISTESI, CHANGELOG and the round 37 summary.

### Not tested (round 37)

- Timed only with the software snapshot renderer on the build machine
  (start-up included), not in a real window or with the graphics card
  renderer, and not while a program is still printing.
- Whether students miss the cut part of a very long line was not asked;
  "Python'un kendi mesajı" and exercise checks are not affected.

### Round 37 summary

- **What changed:** the Çıktı panel holds at most 60,000 letters and
  3,000 per line, so a program that prints a lot no longer slows it down.
- **Simplicity check:** no new buttons; the existing "En eski satırlar
  silindi." line and a "…" say what was left out.
- **What was removed:** nothing a student would normally see.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md.
  2. Next round: time the Çıktı panel in the real window on the Windows
     runner (installer job) while a program prints without stopping, and
     write the numbers into PERFORMANS.md.

## Round 38

Started on the owner's standing word (2026-12-18). Built from the round
37 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Time the Çıktı panel in the real window on the Windows runner
      while a program prints without stopping. The installer job now
      runs a program that prints 20,000 lines and then one
      1,000,000-letter line, and writes down from Kodevi's own notes how
      long it ran in the window and which steps kept the window busy
      over 8 ms (`Test-OutputTiming`; Kodevi notes `program-basladi`
      only when a test asks for timings). First result (commit 1dcea74):
      21.2 s in the window, with 558 steps over 8 ms, all of them laying
      out the window (30 to 35 ms each).
- [x] Handle everything the program printed since the window last looked
      as one message, so the window is laid out once for all of it, not
      once per printed line (at most 4,096 at once). Test
      `run_events_handled_together_keep_their_order`.
- [x] Measure again on the Windows runner and write the numbers into
      PERFORMANS.md: 0.35 s in the window, 8 layouts over 8 ms (the
      slowest 27 ms). D-093.
- [x] TEST-LISTESI, CHANGELOG and the round 38 summary.

### Not tested (round 38)

- Measured only on the GitHub Windows runner, once before and once
  after, not on a school computer or the owner's laptop.
- Not timed with the software renderer, or for a program that never
  stops (only the existing Durdur check in TEST-LISTESI).
- The runner's own artifact files could not be read from the build
  machine; the numbers come from the job log.

### Round 38 summary

- **What changed:** a program that prints thousands of lines now ends
  quickly in the window too: 20,000 lines took 21.2 s before and 0.35 s
  now, on the online Windows test machine. The installer job measures
  this on every push.
- **Simplicity check:** nothing on screen changed.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md.
  2. Next round: time typing in the code while a program is still
     printing (does the window stay quick to answer keys), on the
     Windows runner, and fix it if keys wait.

## Round 39

Started on the owner's standing word (2026-12-18). Built from the round
38 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Time typing in the code while a program is still printing, on the
      Windows runner. `Test-KeyTiming` can now start the program with F5
      first and stop it with Shift+F5 after the keys; the new run types
      200 keys while a program prints as fast as it can. Nothing locks
      the code during a run, and all 200 keys were saved. First result
      (commit 0557dc7): 67.1 ms on average from sending a key to the
      drawn code (1–2 ms with nothing running), the slowest 108 ms; 395
      window steps over 8 ms, nearly all laying out the window.
- [x] Fix it if keys wait. A helper thread (`run::gathered`) now hands
      the run's output to the window at once after a quiet moment and
      otherwise at most every 50 ms (D-094, in place of the
      `ready_chunks` of D-093). Tests
      `events_are_gathered_in_order_and_end_with_the_run` and
      `a_line_after_a_quiet_moment_comes_at_once`. Result (commit
      03784d3): the window's own long steps fell from 395 to 43, and the
      20,000-line program took 0.26 s. **The keys did not get faster:
      64.9 ms on average, the slowest 124 ms.** Kodevi gets each key
      45–62 ms after it is sent, so the wait is before Kodevi's own work.
      Not fixed this round.
- [x] PERFORMANS.md, TEST-LISTESI and the round 39 summary.

### Not tested (round 39)

- Why the keys reach Kodevi late while a program prints: the busy
  Python program (already at below-normal priority), the pipe readers,
  or Windows handing the keys over late on a loaded runner. Not measured
  apart yet.
- Measured only on the GitHub Windows runner, not on a school computer.
- On the Windows build job, two older timing tests of the runner
  (`a_quiet_busy_program_is_reported_as_long_running` and
  `a_sleeping_or_waiting_program_is_not_long_running`) failed once
  because Python took more than their 1 s to print its first line; that
  code did not change this round, and the job was run again.

### Round 39 summary

- **What changed:** while a program prints without stopping, the window
  does about a tenth of the work it did. Typing during that is still
  about 65 ms per key on the online Windows machine.
- **Simplicity check:** nothing on screen changed.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md.
  2. Next round: find where the keys wait while a program runs, by
     typing on the Windows runner while a program only computes (prints
     nothing) and while it prints slowly, and fix what is Kodevi's.

## Round 40

Started on the owner's standing word (2026-12-18). Built from the round
39 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Find where keys wait while a program runs. Two more real-window
      typing checks on the Windows runner (commit c37eef6): a program
      that only does sums, 1.4 ms per key (as with nothing running); a
      program that prints ten lines a second, 13.4 ms; a program that
      prints as fast as it can, 79 ms. So the wait comes from the
      output, not from a busy program.
- [x] Fix what is Kodevi's. The Çıktı panel was one paragraph of up to
      60,000 letters, laid out again in full for every new group of
      lines. Each line is now its own paragraph, kept by its number in
      the run, so only new lines are laid out (D-095). Test
      `a_line_keeps_its_number_when_older_lines_go`. Three Çıktı
      snapshots changed: the calm last line sits a pixel or two higher;
      looked at. Result: ten lines a second 6–9.5 ms per key; as fast as
      it can still 63–82 ms over three runs (the runner's numbers move a
      lot from run to run).
- [x] Same fast-printing check with the software renderer (commit
      028e44b; my first try copied a program the check before had typed
      into, so it failed, and was fixed): 37 ms per key. The runner has
      no graphics card, so the graphics card renderer draws in software
      there; most of what is left is drawing, not Kodevi's work.
- [x] PERFORMANS.md, DECISIONS.md and the round 40 summary.

### Not tested (round 40)

- Not measured on a computer with a real graphics card, where drawing
  should be much faster; the 63–82 ms is from a runner without one.
- The runner's numbers move a lot between runs (for example 255–635 ms
  for the 20,000-line program), so small changes cannot be told apart.
- Once, the PDF check failed because GitHub's own package server
  refused a download; it passed on the next push with no change to it.

### Round 40 summary

- **What changed:** the Çıktı panel now lays out only the new lines, so
  typing while a program prints slowly is quicker (13 ms to 6–9.5 ms per
  key on the online Windows machine). With a program printing as fast as
  it can, typing still waits, mostly for drawing on that machine.
- **Simplicity check:** nothing on screen changed apart from the last
  line's height.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; the line
     about typing while `while True: print("x")` runs tells whether it
     is quick on a real PC.
  2. Next round: when Windows offers only its software graphics driver
     (no real graphics card, as on the runner and on some school PCs),
     check whether Kodevi should draw with its own software renderer
     instead, by timing both on the runner.

## Round 41

Started on the owner's standing word (2026-12-18). Built from the round
40 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Find how to tell that Windows offers only its software graphics
      driver. New `kodevi --cizim-denetimi` lists the adapters wgpu sees
      (through iced, no new dependency). On the runner: only "Microsoft
      Basic Render Driver", a software adapter; asking takes 27–31 ms,
      the whole short process 0.13–0.18 s (commit 250875e).
- [x] Time both renderers there. Graphics card renderer on the stand-in
      against Kodevi's software renderer: memory 96–102 MB against
      30–31 MB, window 0.32–0.39 s against 0.07–0.13 s, typing with
      nothing running 1.2 ms both, typing while a program prints as
      fast as it can 63–85 ms against 35–37 ms, first flowchart of the
      5,000-line program 83 ms against 52 ms. The software renderer is
      as good or better in every one.
- [x] Use it there (D-096, commit 3aecd62). Five seconds after start,
      on Windows and when nobody chose a renderer, Kodevi runs the check
      in the background and keeps the answer in `cizim.txt` in its data
      folder. With only a software adapter, the next start starts itself
      again with the software renderer and leaves. A renderer set by
      hand is left alone. `--yazilim-cizimi` now also leaves at once.
      Four unit tests. The installer job keeps the graphics card
      renderer for every window it measures and tests the switch in two
      new windows: the first start writes `yalniz-yazilim`, the second
      moves by itself and uses 31 MB.
- [x] The installer job's "window after" for the moved start counted
      the test's own 2-second waits; it now looks every 50 ms.
- [x] DECISIONS.md (D-096), PERFORMANS.md, CHANGELOG.md,
      OKUL-BILGISAYARLARI.md and the round 41 summary.

### Not tested (round 41)

- Not run on a PC with a real graphics card, where the check should say
  "kart" and change nothing, and where how long the check takes is not
  known. Only the runner, which has no graphics card, was measured.
- Not seen that a graphics driver installed later brings the graphics
  card renderer back (the runner cannot add one).
- Not timed: panning the flowchart in each renderer; only the first
  paint was.

### Round 41 summary

- **What changed:** on a Windows PC with no real graphics card (or no
  driver for it), Kodevi notices on its first start and draws with its
  own lighter software mode from the second start on. On the online
  Windows machine this used 31 MB instead of 99 MB and made typing
  twice as quick while a program printed.
- **Simplicity check:** nothing new on screen and nothing to set; the
  student does not see the change.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md. On a PC
     with a graphics card, `cizim.txt` in Kodevi's folder should say
     `kart` after the first start.
  2. Next round: the first start after installing still takes 2–4 s on
     the runner (round 15, D-090). Find what is left of that time and
     cut what is Kodevi's.

## Round 42

Started on the owner's standing word (2026-12-18). Built from the round
41 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Find what still takes 2–4 s on a cold first start. Kodevi's own
      work is done by 50–80 ms; the rest is the window library reading
      Windows' font files one after another (2.4–2.5 s), and, with the
      graphics card renderer, that renderer's own cold set-up.
- [x] Read the fonts ahead (D-097, commit 6537a9c): the small parts the
      font list needs, on eight threads, before the font list is built.
      Five unit tests (a bundled font's tables are found, a collection's
      faces, damaged files, file types, reading the bundled fonts).
- [x] The installer job's first, cold window is now a software-drawing
      one (`soguk-yazilim`, commit 3b1e4b2): that is the cold start a PC
      with no graphics card sees after Windows starts (D-096).
- [x] Measured both ways in the same order: 1.73 s with, 2.46 s without
      (commit b84f5d5 turned it off for that one run; turned back on).
- [x] DECISIONS.md (D-097), PERFORMANS.md, CHANGELOG.md and the round
      42 summary.

### Not tested (round 42)

- One run each way; the runner's cold numbers move between runs, so the
  0.7 s gain is rough.
- Not measured on a real school PC or a PC with a hard disk (not an
  SSD), where reading several files at once may help more or less.
- With the graphics card renderer, the cold window still waits for that
  renderer's own set-up, which Kodevi cannot shorten.

### Round 42 summary

- **What changed:** right after a PC starts, Kodevi's first window opens
  sooner: 1.7 s instead of 2.5 s on the online Windows machine.
- **Simplicity check:** nothing on screen changed.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; start
     Kodevi right after turning the PC on and note how long the window
     takes.
  2. Next round: look over the Rehber (help) pages and the start screen
     with a student's eyes for words or steps that are unclear, and fix
     what is found (the speed work of rounds 37–42 is done for now).

## Round 43

Started on the owner's standing word (2026-12-18). Built from the round
42 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read every Rehber entry and the Başlangıç page as a student would.
- [x] Rehber examples were cut off at the side: 39 of 112 were wider
      than the panel. The Rehber panel is now 368 px (other panels stay
      264 px), 11 examples are shorter, and a test keeps every line at
      42 characters or fewer (D-098).
- [x] Clearer words: yield, next, int and round (D-098).
- [x] Başlangıç: the group holding Alıştırmalar and Hatalarım is headed
      "Öğren" (it was "Alıştırmalar", the same as its first card).
- [x] Pictures re-rendered and looked at: Rehber at 100% and 125%, and
      Başlangıç. 370 tests pass.

### Not tested (round 43)

- Only on self-rendered pictures; no real window.
- The 42-character limit is measured on the bundled code font at 100%
  and 125%; at the largest text size from Ayarlar a long example may
  scroll sideways again.
- With the Rehber and the small flowchart beside the code both open on
  a 1366×768 screen at 125%, the code has about 100 px less room.

### Round 43 summary

- **What changed:** every Python Rehberi example now shows in full; a
  few help sentences use plainer words; Başlangıç's middle group is
  called "Öğren".
- **Simplicity check:** nothing added; one heading renamed.
- **What was removed:** sideways scrolling in Rehber examples.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; open
     ☰ → Python Rehberi and look at a few examples.
  2. Next round: read the error explanations (Hata Yardımcısı cards)
     with a student's eyes and fix unclear words or steps the same way.

## Round 44

Started on the owner's standing word (2026-12-18). Built from the round
43 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read all 159 error rules (calisma-zamani, sozdizimi, genel) as a
      student would.
- [x] 20 rules pointed to a "Değişkenler sekmesi" that no longer exists;
      they now point to the Değişkenler list of Adım adım (D-099).
- [x] 14 rules pointed to "Ham Python çıktısı"; they now name the card's
      own "Python'un kendi mesajı" part (D-099).
- [x] "öğe" became "eleman" everywhere (rules and the card's variable
      line), matching the Rehber; added to YAZIM-KILAVUZU.md.
- [x] int and float conversion cards: the first step says to run again
      and type the number in digits.
- [x] KURAL-YAZMA.md: name only places Kodevi has, with their on-screen
      names. Error card pictures re-rendered and looked at. 370 tests
      pass.

### Not tested (round 44)

- Only on self-rendered pictures; the new wording was not shown to a
  student.
- Adım adım works with programs that ask for input, but a student who
  follows "Adım adım çalıştır" for an error deep in a long loop has to
  press Sonraki adım many times; Sonuna kadar stops at the error only if
  it does today (not checked this round).

### Round 44 summary

- **What changed:** error cards no longer send students to a tab or a
  name that does not exist; one word for list items everywhere.
- **Simplicity check:** wording only.
- **What was removed:** two old names ("Değişkenler sekmesi", "Ham
  Python çıktısı") and the word "öğe".
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; make an
     error on purpose (divide by 0) and follow the card's steps.
  2. Next round: check what Adım adım does when the program hits an
     error (does the card and the Değişkenler list show the values at
     that moment?), and make it so, since the error cards now send
     students there.

## Round 45

Started on the owner's standing word (2026-12-18). Built from the round
44 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Checked what Adım adım does when the program stops with an error:
      the step card and its Değişkenler list disappeared.
- [x] The card now stays, red, "Program hata ile durdu", with the values
      just before the failing line, "Hatayı açıkla" (Akış only), Baştan
      başla and Kapat (D-100).
- [x] Simulator test for the crash; new snapshot screen `akis-adim-hata`
      (before: none; after: akis-adim-hata-*.png). Looked at it in
      Gündüz and Gece at 100 % and Gündüz at 125 %.
- [x] TEST-LISTESI.md: one new line for the owner's hand test.

### Not tested (round 45)

- Only with hand-fed events and self-rendered pictures; not with a real
  Python crash in a real window. The real runner sends the error before
  the exit, which is the order the test uses.
- A crash inside a function called from the line: the card shows the
  last line inside that function, which is right, but not checked with
  a real program.

### Round 45 summary

- **What changed:** when a program run step by step crashes, the card
  stays and shows the values at that moment.
- **Simplicity check:** no new button on the screen except "Hatayı
  açıkla", which already existed in Akış's side card.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; run
     not-hesaplama.py step by step and type "doksan".
  2. Next round: make reaching a late error by stepping less tedious
     (today a crash deep in a loop needs many Sonraki adım presses, and
     Sonuna kadar loses the card); look for a simple way, such as
     Sonuna kadar keeping the card when the program crashes.

## Round 46

Started on the owner's standing word (2026-12-18). Built from the round
45 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Checked Sonuna kadar followed by a crash: the step card was gone,
      so a late error in a loop could only be reached with the card by
      pressing Sonraki adım many times.
- [x] A run started with Adım adım now shows the red card at a crash
      also after Sonuna kadar, at the failing line, with the values when
      the error happened (D-101). The card's sentence says so.
- [x] Simulator test extended (Sonuna kadar then a crash; a crash after
      Çalıştır shows no step card). `akis-adim-hata` re-rendered and
      looked at. TEST-LISTESI.md has one more line.

### Not tested (round 46)

- Only with hand-fed events and self-rendered pictures, not with a real
  Python crash in a real window.
- An error inside a second file the program imports: the card falls back
  to the last step's line and values (or no card after Sonuna kadar);
  not checked with a real program.

### Round 46 summary

- **What changed:** Sonuna kadar is now a one-press way to reach a late
  error with the Adım adım card open; the card shows values at the
  moment of the error.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md (the two new
     Adım adım lines).
  2. Next round: look at the Alıştırmalar (exercises) with a student's
     eyes: does each one say clearly what to write, and do the checks'
     messages say what was wrong in plain words?

## Round 47

Started on the owner's standing word (2026-12-18). Built from the round
46 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read all 10 exercises and every Kontrol et message as a student
      would. Prompts in input() are fine: they are not printed while
      checking.
- [x] An error during a check now shows the error card's Turkish title
      instead of Python's class name (D-102).
- [x] The hint under a failed hidden check fits every exercise; "kontrol"
      used everywhere instead of "durum".
- [x] Two task texts made clearer (dikdörtgen, rakamların toplamı).
- [x] Looked at the exercise card with an error result in a picture made
      for this check (not kept as a snapshot screen).

### Not tested (round 47)

- Only on self-rendered pictures and the existing check test (which runs
  real Python); not shown to a student.
- Titles of rules that need the program's text fall back to a general
  title in this message; the full card after Çalıştır has the exact one.

### Round 47 summary

- **What changed:** Kontrol et's messages speak Turkish when the program
  crashes, and the hidden-check hint fits every exercise.
- **Simplicity check:** wording and one line more in the error message;
  no new button.
- **What was removed:** Python's English class name from the message.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; in an
     exercise, type a word where a number is asked and press Kontrol et.
  2. Next round: when a sample check fails with a wrong output, point
     to the first line that differs, since a missing space or comma is
     hard to see by eye.

## Round 48

Started on the owner's standing word (2026-12-18). Built from the round
47 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] A wrong sample output now gets one sentence that names the first
      difference: line, text before it, expected and written character
      (D-103).
- [x] Missing and extra lines get their own sentence; one-line outputs
      that differ from the start get none.
- [x] Unit test for the difference; looked at the card with a missing
      space in a picture made for this check (the kept `alistirma`
      screen differs from the start, so it shows no sentence).

### Not tested (round 48)

- Only on self-rendered pictures and the unit test; not shown to a
  student.
- Characters that look alike (Turkish ı and i, two kinds of quotes) are
  named as they are; a student may still not see the difference.

### Round 48 summary

- **What changed:** Kontrol et says where a wrong sample output first
  differs.
- **Simplicity check:** one sentence, only when it adds something.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; in Selam
     ver, leave out the comma and press Kontrol et.
  2. Next round: look at Hızlı dene (quick try) with a student's eyes:
     are its messages and its result clear when the answer is wrong?

## Round 49

Started on the owner's standing word (2026-12-18). Built from the round
48 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Tried 25 lines a beginner might type in Hızlı dene, right and
      wrong, through the real runner. Most errors already had a clear
      Turkish title; three results gave no clue (D-104).
- [x] A name made on an earlier line: a tip says lines are not
      remembered and offers both lines joined with `;`.
- [x] A function without `()` and `range(5)`: a tip offers the line
      with `()` or inside `list()`.
- [x] A line of several statements shows its last value, so the joined
      line works (`x = 5; x + 1` shows 6).
- [x] The empty-history text mentions `;`. The kept `hizli-dene` screen
      now shows the first tip; looked at it in two themes.

### Not tested (round 49)

- Only on self-rendered pictures and tests; not shown to a student.
- The check for "an earlier line made this name" reads the text simply;
  unusual lines (`(a, b) = …` across brackets, `with … as x`, `x: int =
  5`) get no tip, which is the same as before.

### Round 49 summary

- **What changed:** Hızlı dene explains three results that puzzled a
  beginner, with a line to try, and joined lines show their last value.
- **Simplicity check:** one muted sentence and one line, only for those
  three cases.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; in Hızlı
     dene, type `x = 5`, then `x * 2`, and press the suggested line.
  2. Next round: read the Rehber (guide) pages as a student: does each
     example run as shown, and do the words match what the app does now?

## Round 50

Started on the owner's standing word (2026-12-18). Built from the round
49 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read all 112 Rehber entries as a student. Every example is
      already run by the tests, so the check was the words and the
      search. The words read well; two entries got one more sentence
      (`range`, `int`).
- [x] Tried 50 searches a student might type, in Turkish. Search was
      the weak part: "eğer" put `return` first, and "yazdır", "klavye",
      "uzunluk", "aralık", "liste ekle" found nothing (D-105).
- [x] 40 entries got Turkish search words; word-start matches come
      first; matches only inside other words drop out when something
      better is found; several words match together.
- [x] Looked at the `range` page and an "eğer" search in pictures made
      for this check; the kept Rehber screens do not change.

### Not tested (round 50)

- Only on tests and self-rendered pictures; not shown to a student.
- The search words are my guess at what a student types; some will be
  missing.

### Round 50 summary

- **What changed:** Rehber search understands the Turkish words a
  student types, and two entries say one more useful thing.
- **Simplicity check:** no new screen or button; the search words are
  not shown.
- **What was removed:** the noise of matches inside other words.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; in Rehber,
     search `eğer` and `liste ekle`.
  2. Next round: read the F1 command list (palette) as a student: do
     Turkish words find the commands, and are the command names clear?

## Round 51

Started on the owner's standing word (2026-12-18). Built from the round
50 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read all 42 command names and tried 60 searches a student might
      type. The names read well; finding them did not (D-106).
- [x] Results are ranked (whole words, then word starts, the name before
      the extra words); matches only inside another word drop out when
      something better is found.
- [x] Loose Turkish folding: `calistir` and `başlat` work. Fixed
      Çalıştır's extra word, which was written without Turkish letters.
- [x] Added a few extra words (kayıt, koyu, renk, yakınlaştır, değişken,
      konsol, ekran görüntüsü, tab); no command added or renamed.

### Not tested (round 51)

- Only on tests; not shown to a student. The list looks the same, so no
  picture changed.
- There is still no command to close Kodevi; "çıkış" and "kapat" find
  nothing. Closing the window works as usual.

### Round 51 summary

- **What changed:** F1 puts the command a student means at the top and
  understands more Turkish words.
- **Simplicity check:** no new command or screen.
- **What was removed:** the noise of matches inside other words.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md; press F1
     and type `ara`, `geri`, `calistir`.
  2. Next round: read the start page (Başlangıç) as a first-time
     student: is it clear what to press first, and do the example cards
     say what each one teaches?

## Round 52

Started on the owner's standing word (2026-12-18). Built from the round
51 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the start page as a first-time student, in a picture made
      with no programs. The first line asked to continue where they
      left off, and nothing pointed to the examples (D-107).
- [x] With no programs, the first line and the empty Programlarım text
      point to the examples and name the first one to open.
- [x] Every example card line now says what the example teaches, in one
      short form; the titles already say what the programs do.
- [x] Looked at the empty start page and the kept `baslangic` screen.

### Not tested (round 52)

- Only on self-rendered pictures; not shown to a student.
- The empty-page text is one long line at 1366×768; at other sizes it
  wraps, which I did not look at.

### Round 52 summary

- **What changed:** a first-time student is told where to start, and the
  example cards say what each one teaches.
- **Simplicity check:** text only; no new button or badge.
- **What was removed:** "kaldığın yerden devam et" for students with
  nothing to continue.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md with a new
     Windows user, so Programlarım is empty.
  2. Next round: read the Ayarlar (settings) panel as a student: is
     every setting clear, and does each one show its effect right away?


## Round 53

Started on the owner's standing word (2026-12-18). Built from the round
52 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read every Ayarlar setting as a student. Tema shows its effect at
      once; the size buttons change only the code and showed nothing on
      the start page; Türkçe / Python did not say what it changes
      (D-108).
- [x] The size title says "Kodun yazı boyutu", and a code sample at the
      chosen size sits between − and + instead of "15 px".
- [x] Under Türkçe / Python, one line shows how a step reads ("Yaz: x"
      or "print(x)"), taken from a real chart.
- [x] Shortened the small-chart checkbox to one line, so the panel still
      fits at 1366×768 at 125 % with "Kodevi'yi kaldır…" shown.
- [x] Looked at the panel at 100 % and 125 %, and at the largest code
      size with Python words.

### Not tested (round 53)

- Only on self-rendered pictures; not shown to a student.
- At 125 % the panel's scroll bar shows although everything fits; I did
  not check whether it showed before this round.

### Round 53 summary

- **What changed:** the size and diagram-words settings show what they
  change, right inside the panel.
- **Simplicity check:** no new setting or button; the number was
  replaced by the sample.
- **What was removed:** "15 px" and the second line of the small-chart
  checkbox.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: press + and −
     in Ayarlar and switch Türkçe / Python.
  2. Next round: read the Hatalarım panel as a student: does each saved
     error say what went wrong and how to fix it, and can they find the
     line again?

## Round 54

Started on the owner's standing word (2026-12-18). Built from the round
53 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Hatalarım panel as a student. 43 of 159 error names
      showed "'…'" where the real name was, like "'…' henüz
      tanımlanmadı" (D-109).
- [x] Gave those 43 rules a short `defter` name with no gaps; the
      notebook shows it in place of the title.
- [x] The rule check now asks for `defter` when a title has a
      placeholder; checked that it fails when one is removed.
- [x] Added `defter` to docs/KURAL-YAZMA.md.
- [x] Finding the line again: left out on purpose, because the notebook
      keeps no code or file names (D-051).

### Not tested (round 54)

- Only on self-rendered pictures; not shown to a student.
- The 43 names are my wording; a teacher might prefer other words.

### Round 54 summary

- **What changed:** every error in Hata Defteri has a whole name.
- **Simplicity check:** one optional field in rule files; nothing new on
  screen.
- **What was removed:** the "'…'" gaps in notebook names.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: make a
     NameError, then open Hatalarım.
  2. Next round: read the Adım adım (step by step) view as a student:
     does each step say what changed, and are its buttons clear?

## Round 55

Started on the owner's standing word (2026-12-18). Built from the round
54 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Adım adım card as a student, in code and in the
      flowchart. The place ("12. adım · satır 6") and the buttons read
      well; nothing showed which value the last step changed (D-110).
- [x] A variable that is new or changed since the step before ends with
      "· yeni değer". Not marked on the first step or right after going
      into another function.
- [x] The kept step screens now start from the `for` line with `i = 3`,
      so they show `i = 4 · yeni değer`.
- [x] Looked at both step screens.

### Not tested (round 55)

- Only on self-rendered pictures and a unit test; not run step by step
  in a real window.
- A value whose text form is cut at 200 characters may change without
  being marked, if the change is past the cut.

### Round 55 summary

- **What changed:** the step card shows which value just changed.
- **Simplicity check:** two words on one line; no new button.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: run
     Faktöriyel with Adım adım and press Sonraki adım a few times.
  2. Next round: read the Çıktı panel and the input line as a student:
     is it clear where to type when the program asks something, and what
     each message there means?

## Round 56

Started on the owner's standing word (2026-12-18). Built from the round
55 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Çıktı panel and the input line as a student, in the
      `girdi` and `cikti` screens and the panel's texts. The answer box,
      its hint and "Gönder" read well.
- [x] "Girişi bitir", shown during every run, used a word a student does
      not use and did not say when to press it. It now says
      "Yazacaklarım bitti", with a hint on hover (D-111).
- [x] Noted that the editor does not show which `input()` line waits.

### Not tested (round 56)

- The button shows only while a real program runs, so no kept screen
  has it; I checked that it builds, not how it looks.
- The hover hint is not seen in any picture.

### Round 56 summary

- **What changed:** one button's words, and a hint for it.
- **Simplicity check:** no new button.
- **What was removed:** the word "Girişi" from the screen.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: run a
     program and hold the mouse over "Yazacaklarım bitti".
  2. Next round: when a program waits for an answer, light the
     `input()` line in the code and the flowchart, so the student sees
     which line is asking.

## Round 57

Started on the owner's standing word (2026-12-18). Built from the round
56 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] The runner now says which line of the student's file called
      `input()` (the nearest call from that file, so an `input()` inside
      a function names the line in the function).
- [x] While the program waits, that line is lit in the code (a tinted
      band with a bar at its start, its number in the accent colour) and
      its symbol is lit in the flowchart and in the small flowchart
      beside the code. The line is brought into view (D-112).
- [x] The Çıktı panel's status says "4. satır senden bir şey yazmanı
      bekliyor" when the line is known.
- [x] Nothing is lit once the text is edited during the run, or when the
      line is unknown or past the end of the file.

### Not tested (round 57)

- The real runner sends the line (checked by the runner test with real
  Python), and the app's handling is checked by a test, but no real
  window was watched while a program waited.
- The flowchart lighting was seen only in a temporary picture, not in a
  kept screen; the kept `girdi` screen shows the code view.
- Bringing the line into view was not seen in a picture.
- An `input()` inside a function was not tried with real Python.

### Round 57 summary

- **What changed:** the line that asks for an answer is lit.
- **Simplicity check:** no new button or setting; the same light the
  step-by-step run uses in the flowchart.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: run Not
     hesaplama and look at line 4 while it asks.
  2. Next round: read the Hata Yardımcısı card as a student for three
     common first errors (a missing `:`, a wrong indent, a misspelt
     name): does each say plainly what to change, on which line?

## Round 58

Started on the owner's standing word (2026-12-18). Built from the round
57 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Ran 14 small wrong programs with real Python (a missing `:` after
      `if`, `for`, `def`, `else` and `while`; a line not indented under
      `if` and `for`; a line indented for no reason; a wrong unindent; a
      misspelt variable and function; `Print`; a name never set; a text
      without quotes) and read each card as a student.
- [x] The `:` and indent cards say plainly what to change and on which
      line. Their reason now also names `elif`.
- [x] The misspelt-name card always added "Python büyük ve küçük harfi
      ayırır: `Print` ile `print` farklıdır", even for `toplm`, where
      case is not the problem; and its step named no line. The step now
      says "Bunu mu demek istedin: 'toplam'? 2. satırda yazımı düzelt."
- [x] A name that differs only in upper and lower case (`Print`,
      `Toplam`) gets its own card: "'Print' değil, 'print'", with one
      step "1. satırda 'Print' yerine 'print' yaz." (D-113).

### Not tested (round 58)

- No kept screen shows these cards; I read the card texts from real
  Python runs, not in the window.
- Only Python on this machine was used; other versions may word the
  messages differently (the rules match the same words as before).

### Round 58 summary

- **What changed:** two name-error cards say exactly what to change.
- **Simplicity check:** one card lost a line; the new card has one step.
- **What was removed:** the upper/lower case tip from the misspelt-name
  card.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: run
     `Print("merhaba")` and read the card.
  2. Next round: read the five most common run-time error cards as a
     student (a text plus a number, `int()` of a word, a list index too
     big, dividing by zero, a missing argument): does each say what to
     change, on which line?

## Round 59

Started on the owner's standing word (2026-12-18). Built from the round
58 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Ran 14 small programs with real Python (a text plus a number, a
      number plus a text, an `input()` answer plus 1, `int()` of "beş"
      and "2.5", `float()` of "2,5", a list index one too big, also in a
      loop, dividing by 0 and by an answer of 0, missing and extra
      arguments) and read each card as a student.
- [x] The `int()`, `float()`, list and division cards were clear.
- [x] A missing-argument card showed Python's English list: "'a' and
      'b'", "'a', 'b', and 'c'". A new detector writes it in Turkish:
      "'a' ve 'b'", "'a', 'b' ve 'c'". Its step now names the line and
      the missing names (D-114).
- [x] The text-plus-number card only said to turn the number into text,
      also when the text came from `input()` and the student wanted a
      sum. It now names the line and adds a step for that case.
- [x] The extra-argument card's step names the line.

### Not tested (round 59)

- No kept screen shows these cards; I read the card texts from real
  Python runs, not in the window.
- Only Python on this machine was used; another version may word the
  list of missing names differently, and then the card shows the names
  as Python wrote them only if the detector can still read them.

### Round 59 summary

- **What changed:** three error cards say on which line to change what.
- **Simplicity check:** one step added to one card; no new screen.
- **What was removed:** English words on the missing-argument card.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: call a
     function with two values missing and read the card.
  2. Next round: read the Kontroller notes in the flowchart (the quiet
     badges on symbols) as a student: does each say what to change?

## Round 60

Started on the owner's standing word (2026-12-18). Built from the round
59 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the three Kontroller notes (a step never reached, a `while
      True` with no way out, a loop whose condition never changes) as a
      student, in the `akis-kontrol` screen and the note texts.
- [x] With Türkçe words on the symbols they read well.
- [x] With Python words on the symbols, the notes still spoke in the
      Türkçe words: "Hemen üstündeki “Döndür: x” adımı", "“Hep
      tekrarla” döngüsü", "örneğin “i ← i + 1”", while the symbols said
      `return x`, `while True` and `i = i + 1`. The notes now use the
      same words as the symbols (D-115).

### Not tested (round 60)

- The Python-words note was seen only in a temporary picture; the kept
  `akis-kontrol` screen uses Türkçe words and did not change.
- The "never reached" and "never ends" notes in Python words were
  checked by tests, not in a picture.

### Round 60 summary

- **What changed:** the flowchart notes use the words the symbols show.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open a
     `while` loop that never changes its counter with Python words on.
  2. Next round: read the Hazır kalıplar list (ready patterns) as a
     student: does each name and line say what it does, and is the added
     code easy to change?

## Round 61

Started on the owner's standing word (2026-12-18). Built from the round
60 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the six Hazır kalıplar (name, line, steps) in the chooser and
      the preview as a student.
- [x] The lines mixed a type label with how the program works, and "Hep
      tekrarla" did not match the symbol with Python words. Each line
      now says what the program does.
- [x] "1'den n'e" is now "1'den n'ye", as in the example file;
      "Sayaçla tekrarla" is now "Koşul doğru oldukça tekrarla", so it
      reads unlike "1'den 10'a kadar yaz".
- [x] The preview names the one place to change after adding (D-116);
      the multiply and smallest-number changes were run in real Python.

### Not tested (round 61)

- The chooser list was seen only in a temporary picture; the kept
  `akis-kalip` screen shows the preview.
- Following each change line by hand in the app was not tried; only two
  of the six were run as edited Python.

### Round 61 summary

- **What changed:** clearer pattern names and lines, and a "change it"
  line in the preview.
- **Simplicity check:** one more short line in the preview; no new
  button or setting.
- **What was removed:** the type labels in front of the pattern lines.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: add "1'den
     n'ye kadar topla", follow its change line and run it.
  2. Next round: read the Rehber cards (the help guide) as a student: is
     each card short, in plain words, and does its example run?

## Round 62

Started on the owner's standing word (2026-12-18). Built from the round
61 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the 112 Python Rehberi entries as a student. Their examples
      already run with the real Python in the tests, so none was broken.
- [x] The hover card shows only the summary, and for `range`, `randint`,
      `append`, `sort` and `==` the usual mistake was only in the panel.
      Those summaries now hold it (D-117).
- [x] `else` no longer mentions `for` and `while ... else`.

### Not tested (round 62)

- Only the `range` hover was seen in a picture; the other changed
  summaries were checked by the test, not on screen.

### Round 62 summary

- **What changed:** the hover card names the usual trap for five words.
- **Simplicity check:** no new field, button or setting; the card is the
  same size.
- **What was removed:** the `for`/`while ... else` note.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: rest the
     mouse on `range` and `append`.
  2. Next round: read the Alıştırmalar list and one exercise card as a
     student: is the task clear, and does the hint help without giving
     the answer?

## Round 63

Started on the owner's standing word (2026-12-18). Built from the round
62 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Alıştırmalar list and all ten exercises (task, examples,
      hints) as a student. Each task gives the exact output, and the
      hints go from a nudge to the method without writing the program.
- [x] Nothing told the student that the question inside `input()` is
      left out of the check. The card now says so under the examples
      (D-118).

### Not tested (round 63)

- Seen only in the `alistirma` picture (Tek mi, çift mi?); the other
  exercises show the same line by the same code.

### Round 63 summary

- **What changed:** one short line on the exercise card.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: solve "Selam
     ver" with a question inside `input()`.
  2. Next round: read the start screen (Merhaba) as a first-time student:
     is it clear what to press first, and is anything on it not needed?

## Round 64

Started on the owner's standing word (2026-12-18). Built from the round
63 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the start screen as a first-time student. The first step is
      clear (the empty Programlarım line names the first example).
- [x] On day one the Alıştırmalar card said "0 tanesini çözdün" and
      Hatalarım promised errors that were not there. Both now have a
      first-day line (D-119).

### Not tested (round 64)

- Seen in pictures only: the kept `baslangic` screen (no errors yet)
  shows the new Hatalarım line, and the screens with the start screen
  behind a panel (Ayarlar, Hakkında, Kurtar, Güncelleme, Alıştırmalar)
  show both first-day lines.
- No unit test: the two lines are chosen in the view.

### Round 64 summary

- **What changed:** two first-day lines on the start screen.
- **Simplicity check:** no new card, button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open Kodevi
     on a fresh account and read the Öğren cards.
  2. Next round: read the Ayarlar panel as a student: does each setting
     say what it changes, and is any setting not needed?

## Round 65

Started on the owner's standing word (2026-12-18). Built from the round
64 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read Ayarlar as a student. Tema, code size and the flowchart words
      each show their effect; the box "Kodun yanında akış resmi" did not
      say what the picture is.
- [x] A short line under the box says it, in place of the one-item title
      "Kod görünümü" (D-120). The page got shorter: at 125 % on 1366×768
      everything, "Kodevi'yi kaldır…" included, now fits.
- [x] A line about the daily update check was tried and left out: it
      pushed the update button off the page at 125 %.

### Not tested (round 65)

- Checked in pictures at 100 % and 125 %, not on a real Windows screen.

### Round 65 summary

- **What changed:** one line under the code-side flowchart box; one
  title fewer.
- **Simplicity check:** the page has less on it than before.
- **What was removed:** the "Kod görünümü" title.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open Ayarlar
     at 125 % scale.
  2. Next round: read the ☰ menu as a student: is each item's name clear,
     and is any item not needed?

## Round 66

Started on the owner's standing word (2026-12-18). Built from the round
65 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the ☰ menu as a student, with a program open and on
      Başlangıç.
- [x] With a program open there was no way to the exercises but going
      back to Başlangıç. Alıştırmalar is now in ☰ (D-121).
- [x] "Hızlı dene" now says "(tek satır Python)".
- [x] Kodevi hakkında had the warning icon; it now has an "i".
- [x] A plain "Kaydet" was weighed and not added: programs save
      themselves and Ctrl+S still works.

### Not tested (round 66)

- Checked in pictures at 100 % and 125 % (the menu fits), not on a real
  Windows screen.

### Round 66 summary

- **What changed:** one more menu item, a clearer name, a better icon.
- **Simplicity check:** one item added; it opens a card that was already
  there.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open
     Alıştırmalar from ☰ with a program open.
  2. Next round: read the Hızlı dene tab as a student: is it clear what
     to type and what comes back?

## Round 67

Started on the owner's standing word (2026-12-18). Built from the round
66 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read Hızlı dene as a student: the empty-box text, results, errors
      and the three tips of D-104 are clear.
- [x] After `x = 5` nothing said that the next line forgets x; the
      student found out from an error. A tip now shows right under the
      assignment, with `x = 5; x` to try (D-122).

### Not tested (round 67)

- Seen in the `hizli-dene` picture and checked by the unit test; the
  suggested line was not pressed in a real window.

### Round 67 summary

- **What changed:** one more Hızlı dene tip.
- **Simplicity check:** no new button or setting; the tip looks like the
  others.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: type `x = 5`
     in Hızlı dene.
  2. Next round: read the Adım adım (step-by-step) card as a student: is
     it clear what each button does and what the variable table shows?

## Round 68

Started on the owner's standing word (2026-12-19). Built from the round
67 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Adım adım card as a student in Akış and Kod mode. The
      buttons, "yeni değer" and the variables read well.
- [x] In Kod mode the card did not say that the lit line is about to
      run; with `sonuc = 6` beside `sonuc *= i` that was a guess. The card
      now shows "Şimdi çalışacak:" with the line, as in Akış (D-123).

### Not tested (round 68)

- Seen in the `kod-adim` picture; no unit test checks the card's text.

### Round 68 summary

- **What changed:** one line of the step card in Kod mode.
- **Simplicity check:** the two modes now show the same card.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: step the
     factorial example in Kod mode.
  2. Next round: read the iz tablosu (Tabloyu göster) as a student: do
     its columns and rows say what changed at each step?

## Round 69

Started on the owner's standing word (2026-12-19). Built from the round
68 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the iz tablosu as a student. The columns (Adım, Satır, the
      variables) and the coloured new values are clear.
- [x] Nothing said that a row's values are from before its line runs,
      so `toplam = toplam + i` with toplam 0 looked wrong. The line above
      the table now says it (D-124).

### Not tested (round 69)

- Seen in the `iz-tablosu` picture only.

### Round 69 summary

- **What changed:** one sentence above the iz tablosu.
- **Simplicity check:** nothing added to the table.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open the iz
     tablosu while stepping.
  2. Next round: read the "Son çalışan sürüme dön" (go back to the last
     version that ran) dialog as a student: is it clear what it restores
     and that nothing is lost?

## Round 70

Started on the owner's standing word (2026-12-19). Built from the round
69 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read "Son çalışan sürüme dön" as a student: it names the file,
      when it last ran without an error, how many lines change, and that
      Ctrl+Z undoes it.
- [x] The red "-" and green "+" lines were not explained. The text now
      says red lines go and green lines come back (D-125).

### Not tested (round 70)

- Seen in the `son-calisan` picture only.

### Round 70 summary

- **What changed:** half a sentence in one dialog.
- **Simplicity check:** nothing added to the dialog's layout.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: break a line
     and go back to the last version that ran.
  2. Next round: read the Tüm komutlar (F1) list as a student: does each
     command's name say what it does, and are the most useful ones easy
     to find?

## Round 71

Started on the owner's standing word (2026-12-19). Built from the round
70 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the F1 list as a student. Most names say what they do, and
      the search words find them in Turkish.
- [x] There was no way to close Kodevi from it (an open item since
      earlier rounds). "Kodevi'yi kapat" is added and goes the way of
      the window's × (D-126).
- [x] The two flowchart-words commands now use Ayarlar's words.
- [x] The ☰ menu's Alıştırmalar (added in round 66) now shows its
      Ctrl+Shift+L key.
- [x] Tried "Hızlı dene (tek satır Python)" in F1 too and took it back:
      it pushed the line commands down for "satır".

### Not tested (round 71)

- Closing from F1 was checked by an app test and the `komutlar` and
  `menu` pictures, not in a real window.

### Round 71 summary

- **What changed:** one new command, two renamed, one key shown.
- **Simplicity check:** no new button; F1 gained one row.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: close
     Kodevi from F1 with an unsaved change.
  2. Next round: read the Bul (Ctrl+F) and Bul ve değiştir bars as a
     student: are the buttons and the count clear?

## Round 72

Started on the owner's standing word (2026-12-19). Built from the round
71 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read Bul and Bul ve değiştir as a student: the count, the arrows,
      the three toggles (with their tips) and the buttons are clear.
- [x] Without Aa, "sayi" also matched "sayı" in a comment and in two
      strings, and Tümünü değiştir would have changed them too with no
      word. A line under the replace row now says so (D-127).

### Not tested (round 72)

- Seen in the `bul` picture and checked by an app test; not tried in a
  real window.

### Round 72 summary

- **What changed:** one warning line under Bul ve değiştir, only when
  it applies.
- **Simplicity check:** no new button; the line is gone when nothing is
  written differently.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: find "sayi"
     with Ctrl+H in the prime example.
  2. Next round: read the "Kodu resim olarak kaydet" and "Resim ya da
     PDF olarak kaydet" windows as a student: is it clear what is saved
     and where?

## Round 73

Started on the owner's standing word (2026-12-19). Built from the round
72 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read "Diyagramı kaydet" (Resim, PDF, SVG) and the code-picture
      messages as a student. Each format says what it is for, and the
      privacy line says the name is not kept.
- [x] The homework title started as "toplam-1-n.py". It now starts
      without ".py" (D-128).

### Not tested (round 73)

- Checked by an app test and the `akis-kaydet` picture; a printed PDF
  was not looked at.

### Round 73 summary

- **What changed:** the export title's starting text.
- **Simplicity check:** nothing added.
- **What was removed:** ".py" from the starting title.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open the
     flowchart save window on an example.
  2. Next round: read the Kurtar (recovered work) window and the
     "Değişiklikler kaydedilsin mi?" question as a student: is it clear
     what each button keeps or drops?

## Round 74

Started on the owner's standing word (2026-12-19). Built from the round
73 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the recovered-work window and the "kaydedilsin mi?" questions
      as a student. The save questions say what is lost.
- [x] In the recovered-work window, "Kopyaları sil" could read as
      deleting the programs, and "Sonra karar ver" did not say what
      happens. The text now says both; the button is "Son hâlleri sil"
      (D-129).

### Not tested (round 74)

- Seen in the `kurtar` picture; a real crash and restart on Windows was
  not tried (it is on TEST-LISTESI).

### Round 74 summary

- **What changed:** two sentences and one button name.
- **Simplicity check:** same three buttons.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: close Kodevi
     from Task Manager with unsaved work and open it again.
  2. Next round: read the update messages (the corner note and the
     Ayarlar lines) as a student: is it clear what happens and when?

## Round 75

Started on the owner's standing word (2026-12-19). Built from the round
74 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the update note and the Ayarlar update lines as a student.
- [x] "Yeniden başlat ve güncelle" wrote only the recovery copies, so
      the new version would greet the student with "Kodevi geçen sefer
      düzgün kapanmadı". It now saves the programs and settings first,
      and the note says so (D-130).
- [x] Ayarlar now names the version that is ready.

### Not tested (round 75)

- The save before restarting is checked by an app test; a real update
  with unsaved work on Windows was not tried (it is on TEST-LISTESI).

### Round 75 summary

- **What changed:** the restart button saves first; two texts.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md when the next
     version is out: type something and press "Yeniden başlat ve
     güncelle".
  2. Next round: read the Hata Defteri (Hatalarım) page as a student: do
     its groups and lines help, and can a student find the error they
     just had?

## Round 76

Started on the owner's standing word (2026-12-19). Built from the round
75 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read Hatalarım (Hata Defteri) as a student: the week line, the two
      groups, the counts and "son: bugün" are clear.
- [x] "Ne yapabilirsin?" often showed a side note, or nothing, because
      the main fix of 34 rules names the student's own line. Each of
      those rules now has a plain `defter_ipucu`, and the rule check
      requires one (D-131).

### Not tested (round 76)

- Seen in the `hata-defteri` picture for one rule; the other 33 tips
  were read in their files, not on screen.

### Round 76 summary

- **What changed:** 34 notebook tips and one new rule field.
- **Simplicity check:** the page looks the same; only its words changed.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open a
     NameError in Hatalarım.
  2. Next round: give "Neden oldu?" in Hata Defteri the same treatment:
     find the rules whose `neden` shows "…" there and say it in plain
     words.

## Round 77

Started on the owner's standing word (2026-12-19). Built from the round
76 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Found the 18 rules whose `neden` showed "…" in Hata Defteri.
- [x] Each now has a plain `defter_neden`, and the rule check requires
      one when `neden` has a placeholder (D-132).
- [x] The notebook test now checks every rule's name, reason and tip.

### Not tested (round 77)

- The 18 reasons were read in their files and checked by the test; none
  of them is in a kept screen, so none was seen on screen.

### Round 77 summary

- **What changed:** 18 notebook reasons and one rule field.
- **Simplicity check:** the page looks the same.
- **What was removed:** the "…" gaps.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: run
     `x = null` and open it in Hatalarım.
  2. Next round: read the example programs (Örnekler) as a student: does
     each one's first comment say what it does, and does it run without
     surprises?

## Round 78

Started on the owner's standing word (2026-12-19). Built from the round
77 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read and ran the eight examples as a student. Their first comments
      say what they do, and normal inputs give normal results.
- [x] Faktöriyel with 2000: the number is too long to print. At the top
      of a program this broke the wrapper's error report (no card at
      all) and would break Adım adım; inside a function it got the
      general ValueError card. Both fixed, with a new rule (D-133).
- [x] Faktöriyel with 1200: the recursion card said the function never
      stops; it now says a big number can need too many calls.

### Not tested (round 78)

- Checked with the real Python 3.13 here (runner test, corpus, rule
  example), not with the bundled Python on Windows.
- Adım adım with a very long number was not stepped through in a real
  window; the same function makes its variable list.

### Round 78 summary

- **What changed:** the wrapper lists long numbers by length; one new
  rule; one rule's title and text.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: type 2000
     and 1200 into the Faktöriyel example.
  2. Next round: try the other examples with unusual input as a student
     (letters, an empty line, a negative number) and read each card.

## Round 79

Started on the owner's standing word (2026-12-19). Built from the round
78 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Ran the five examples that ask for input with letters ("on",
      "doksan", "elli", "yedi"), an empty line, a decimal ("3.5", "7.0",
      "85,5") and a negative number, and read each card with the real
      Python 3.13.
- [x] An empty line in Not hesaplama (it uses `float`) got the card
      "'' sayıya çevrilemez", which said the text has letters or spaces.
      A new rule answers it like the `int` one already did (D-134).
- [x] Faktöriyel with -3 printed 1 for both ways. The example now says
      negative numbers have no factorial (D-134).
- [x] The other cards read right: letters and decimals for `int`, the
      comma for `float`, and closed input for Sayı tahmin. 1'den n'ye
      toplam with -5 prints 0, which is the true sum of nothing.

### Not tested (round 79)

- Checked with the real Python 3.13 here (corpus, rule example, a
  one-off probe), not with the bundled Python on Windows.

### Round 79 summary

- **What changed:** one new rule; the Faktöriyel example checks for a
  negative number.
- **Simplicity check:** no new button or setting; the example grew by
  three short lines.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: press Enter
     without a number in Not hesaplama, and type -3 into Faktöriyel.
  2. Next round: read the exercise checker's messages as a student
     (wrong output, an extra space, a missing line) and fix what is
     unclear.

## Round 80

Started on the owner's standing word (2026-12-19). Built from the round
79 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the checker's messages for a wrong output, an extra space,
      a missing line, an extra line, a never-ending loop and an error.
      Most already said where and what (D-103).
- [x] A wrong capital letter ("merhaba" for "Merhaba") only said the
      line differs from its start. It now says only the upper and lower
      case letters differ (D-135). The Turkish I and İ count as
      different letters, not as a case difference.
- [x] `print("Merhaba,", ad, "!")` gives "Merhaba, Deniz !". The
      message named the space but not why. A grey line under it now
      says print puts a space between its parts and how to join them
      with + (D-135).

### Not tested (round 80)

- The new lines were checked by unit tests and a 125% picture made
  with a temporary scene, not by a real check in a real window.

### Round 80 summary

- **What changed:** two new sentences in the checker's message.
- **Simplicity check:** no new button or setting; the tip shows only
  for that one kind of difference.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: answer an
     exercise with a wrong capital letter, and with print("…", ad, "!").
  2. Next round: read the step-by-step screen (Adım adım) with a list
     and a text variable as a student, and fix what is unclear.

## Round 81

Started on the owner's standing word (2026-12-19). Built from the round
80 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Adım adım variable list with a text, a list and a range,
      as a student.
- [x] A text's length said "metin, 5 eleman"; it now says "metin, 5
      karakter". A range showed its English name; it now reads "sayı
      aralığı" (D-136).
- [x] An item appended to a list longer than ten items changed only the
      hidden tail, so the list was not marked "yeni değer". The length
      now counts as a change (D-136).
- [x] "· yeni değer" broke across two lines on a long row; it now
      moves to the next line as one piece.

### Not tested (round 81)

- Checked with unit tests and pictures made from a temporary scene, not
  by stepping a real program in a real window.

### Round 81 summary

- **What changed:** two words in the variable list, and one more way a
  value counts as changed.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: step
     through a program with a text and a long list.
  2. Next round: read the Hatalarım notebook as a student after a few
     different errors, and fix what is unclear.

## Round 82

Started on the owner's standing word (2026-12-19). Built from the round
81 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Hata Defteri after a few different errors, as a student.
      The list, the weekly line, the "Neden oldu?" and "Ne
      yapabilirsin?" parts read clearly.
- [x] The most common errors (a name not yet given a value, a text that
      is not a number, an empty input, an empty list, a missing key, a
      value not in a list) had no "Yanlış" and "Doğru" example, so the
      notebook had nothing concrete to look back at. Eight rules now
      have a short pair; the error card shows it too (D-137).
- [x] A new corpus test runs each of those eight pairs with real Python:
      "Yanlış" must give that very card, and "Doğru" must run.

### Not tested (round 82)

- Checked with the real Python 3.13 here, not with the bundled Python
  on Windows.
- The other rules' examples show only the key lines, so they are not
  run by the new test.

### Round 82 summary

- **What changed:** eight rules have a wrong-and-right example.
- **Simplicity check:** no new button or setting; the error card grows
  by the two example boxes, below the steps, as on other cards.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: write
     `print(sonuc)` and run it, then open the entry in Hatalarım.
  2. Next round: read the flowchart editor's add (+) menu as a student
     who has never seen a flowchart, and fix what is unclear.

## Round 83

Started on the owner's standing word (2026-12-19). Built from the round
82 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the + menu and each new-step form as a student who has never
      drawn a flowchart. The shape names, their one-line descriptions
      and the field hints read clearly.
- [x] A condition written with one `=` (`n = 0`) or with a Turkish word
      (`n > 0 ve n < 100`) was accepted, then broke the code, and the
      diagram fell back to "Kodda bir yazım hatası var". The Karar and
      Döngü forms now say what to write instead before adding (D-138).

### Not tested (round 83)

- Checked with unit tests and a 125% picture made from a temporary
  scene, not by typing in a real window.

### Round 83 summary

- **What changed:** two new messages under the condition box.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: add a Karar
     with `sayi = 0`, then with `sayi > 0 ve sayi < 10`.
  2. Next round: read the Kod view's hover help (rehber) for the words a
     beginner uses first (print, input, if, for, while) as a student.

## Round 84

Started on the owner's standing word (2026-12-19). Built from the round
83 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Python Rehberi entries a beginner meets first (print,
      input, if, elif, else, for, while, range, int, float, str, len,
      ==, %) as a student. Most read clearly.
- [x] input's "Çıktısı" read "Adın ne? Merhaba Deniz", without the typed
      answer, so it did not match what the Çıktı panel shows. It now
      reads "Adın ne? Deniz" then "Merhaba Deniz"; the test takes the
      typed lines out before comparing with Python's output (D-139).
- [x] There was no entry for `=` itself, the first sign a beginner
      writes. A new entry says it gives the right side's value to the
      name on the left, is not the maths equals sign, and points to ==.
      Searching "atama" or "değer ver" finds it (D-139).

### Not tested (round 84)

- Checked with the guide tests (each example run with real Python 3.13)
  and pictures made from a temporary scene, not in a real window.

### Round 84 summary

- **What changed:** one entry's output, one new entry.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open
     Python Rehberi and search "atama", then open input.
  2. Next round: read the Hızlı dene (one-line try) answers for the
     slips a beginner makes there (a whole if, print without
     parentheses, a Turkish word) and fix what is unclear.

## Round 85

Started on the owner's standing word (2026-12-19). Built from the round
84 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Tried a beginner's slips in Hızlı dene with the real runner and
      read each answer: print without brackets, a missing colon, an open
      quote, `Print`, `yazdır`, a number plus a text and `x == 5` already
      got the same clear titles as in a file.
- [x] `eğer 3 > 2: print(1)` and `için …` got only "Python bu satırı
      okuyamadı". The rules that read the line looked at the script that
      compiles the typed line, not at the line itself. Hızlı dene now
      keeps only the typed line's own frames, so these name the Turkish
      word as in a file (D-140).
- [x] `3,5 + 1` printed `(3, 6)` with no word, though the student meant
      3.5. A tip now says Python writes decimals with a point and offers
      `3.5 + 1` (D-140).
- [x] `0.1 + 0.2` printed `0.30000000000000004`. A tip now says the
      small difference is normal and offers `round(0.1 + 0.2, 2)`
      (D-140).
- [x] A one-line `if … else …` still gets the general title; it is rare
      in one line and left as it is.

### Not tested (round 85)

- Checked with unit tests, the real runner with Python 3.13 here and a
  125% picture made from a temporary scene, not in a real window.

### Round 85 summary

- **What changed:** syntax errors in Hızlı dene read the typed line; two
  new tips.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: type
     `3,5 + 1`, `0.1 + 0.2` and `eğer 3 > 2: print(1)` into Hızlı dene.
  2. Next round: read the Çıktı panel as a student during a long run
     (a loop that prints a lot, a program waiting for input, a stop),
     and fix what is unclear.

## Round 86

Started on the owner's standing word (2026-12-19). Built from the round
85 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Çıktı panel's words for a run that waits for input, one
      that stops, one that runs out of memory and one that runs long.
      They read clearly.
- [x] A loop that prints forever never went quiet, so the "uzun süredir
      çalışıyor" note with its Durdur button never came. Now, while a
      program runs and has printed more than the panel keeps (a thousand
      lines), the same kind of note says it may be an endless loop, with
      Durdur beside it (D-141).
- [x] "En eski satırlar silindi." could read as if the program deleted
      something. It now says the oldest lines are not shown because the
      output grew long (D-141).

### Not tested (round 86)

- Checked with a picture made from a temporary scene at 125%, not with
  a real endless loop in a real window.

### Round 86 summary

- **What changed:** one note while a program prints a lot, one line
  reworded.
- **Simplicity check:** no new button or setting; the note reuses the
  long-run note and its Durdur button.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: run
     `while True: print(1)` and look at the bottom of Çıktı.
  2. Next round: read the step-by-step flowchart view (Adım adım in
     Akış) as a student with a loop and an if, and fix what is unclear.

## Round 87

Started on the owner's standing word (2026-12-19). Built from the round
86 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Stepped through the Faktöriyel loop and an if in the Akış view as
      a student. The lit shape, the step count and the variables read
      clearly.
- [x] At a Karar, a while or a for's head the card said "Şimdi
      çalışacak:", though nothing runs there: Python only looks at the
      condition or takes the next value. The card now says "Şimdi
      bakılacak koşul:" (with which way it goes) or "Şimdi döngünün
      başı:" (with when the loop ends), in both Akış and Kod (D-142).

### Not tested (round 87)

- Checked with pictures made from a temporary scene at 100% and 125%,
  not by stepping a real program in a real window.

### Round 87 summary

- **What changed:** the step card's label and one line for conditions
  and loop heads.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: step
     through Faktöriyel to the for line and to an if.
  2. Next round: read the Ayarlar page's font size and theme choices as
     a student on a small screen, and fix what is unclear.

## Round 88

Started on the owner's standing word (2026-12-19). Built from the round
87 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read Ayarlar at 125% as a student and pressed + until the code
      size stopped growing. The theme, flowchart words, small chart and
      update choices read clearly.
- [x] At the largest (and smallest) size the + (−) button still looked
      pressable but did nothing. It now turns off at its limit (D-143).
- [x] Once the size was changed, Ayarlar had no way back to the first
      size (only Ctrl+0, which the page did not mention). An "İlk
      boyutuna dön (Ctrl+0)" link now shows under the size row, only
      when the size differs from the first one (D-143).

### Not tested (round 88)

- Checked with a picture made from a temporary scene at 125%, not by
  clicking in a real window.
- With the link shown, Ayarlar at 125% is one line taller and
  "Kodevi'yi kaldır" moves below the fold; the page scrolls.

### Round 88 summary

- **What changed:** the size buttons turn off at their limits; one link.
- **Simplicity check:** no new setting; the link shows only after a
  change.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: press +
     in Ayarlar until it turns off, then press "İlk boyutuna dön".
  2. Next round: read the welcome page's Programlarım cards as a student
     with many programs (names, delete, rename), and fix what is unclear.

## Round 89

Started on the owner's standing word (2026-12-19). Built from the round
88 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read Programlarım as a student with several programs, renamed one
      and deleted one. The cards, the rename box and the taken-name note
      read clearly.
- [x] A deleted program moved to a bin inside Kodevi's data folder
      (D-078), which a student cannot find, so a wrong press had no way
      back. The "… silindi." note now has a "Geri al" button that puts
      the program back where it was, and the delete question says so
      (D-144).

### Not tested (round 89)

- Checked with the Programlarım simulator test (delete, then Geri al)
  and a 125% picture made from a temporary scene, not in a real window.

### Round 89 summary

- **What changed:** "Geri al" on the note after a delete.
- **Simplicity check:** no new screen or setting; the button lives on
  the note that already shows.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: delete a
     program from Programlarım, then press Geri al.
  2. Next round: read the export (Kaydet: PNG, PDF, SVG) dialog as a
     student who hands in a flowchart, and fix what is unclear.

## Round 90

Started on the owner's standing word (2026-12-19). Built from the round
89 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the "Diyagramı kaydet" panel as a student handing in a
      flowchart: Resim, PDF and SVG each say what they are for, and the
      name fields and the privacy line read clearly.
- [x] After saving, the note said only "Akış diyagramı kaydedildi:
      toplam-1-n-akis.png". A student who clicked through the save
      window quickly could not find the file to attach it. The note (and
      the one for "Kodu resim olarak kaydet") now has a "Klasörde
      göster" button that opens the folder with the file picked (D-145).
- [x] Notes with a button now put the button under the words, so a long
      file name keeps the note's whole width (also "Geri al", D-144).

### Not tested (round 90)

- Opening the folder was not tried: there is no window here. On Windows
  it runs `explorer /select,"…"`; elsewhere it opens the folder.
- The note was checked with a 125% picture made from a temporary scene.

### Round 90 summary

- **What changed:** "Klasörde göster" on the saved-file notes; the note's
  button moved under its words.
- **Simplicity check:** no new screen or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: save a
     flowchart as PNG, then press "Klasörde göster".
  2. Next round: read the find bar (Ctrl+F) and go-to-line (Ctrl+G) as a
     student, and fix what is unclear.

## Round 91

Started on the owner's standing word (2026-12-19). Built from the round
90 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the find bar (Ctrl+F, Ctrl+H) and go-to-line (Ctrl+G) as a
      student with a match, no match and a line past the end. The
      buttons' tips, the count and the replace note read clearly.
- [x] With Aa (or ab) on, "Sayi" in a file that has only "sayi" said
      "Sonuç yok", though the student can see the word. It now says
      "Sonuç yok; Aa ve ab kapalıyken var" when turning them off would
      find it (D-146).
- [x] Typing 50 in a 17-line program went to the last line with no word.
      A short line beside the box now says "Programda 17 satır var; son
      satıra gidilir." (D-146).

### Not tested (round 91)

- Checked with a unit test and 125% pictures made from a temporary
  scene, not by typing in a real window. At 125% the find note takes
  two short lines.

### Round 91 summary

- **What changed:** one "Sonuç yok" variant, one go-to-line note.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: search with
     Aa on for a word written in lower case, and go to line 999.
  2. Next round: read the first-start tour (Tanıtım) as a brand-new
     student, and fix what is unclear.

## Round 92

Started on the owner's standing word (2026-12-19). Built from the round
91 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the three-step tour at the first start as a brand-new student.
      Each step is short and points at a real button.
- [x] Step 2 said programs save themselves, but not where to find them.
      It now adds "ve Başlangıç'taki Programlarım'da durur." (D-147).
- [x] Once closed, the tour could only come back from Tüm komutlar, and
      nothing said so. Step 3 now ends "F1 ile her komutu arayabilirsin;
      bu tanıtım da orada." (D-147).
- [x] On the last step Geç sat beside Başla, and both just close the
      tour. Geç is gone from the last step (D-147).

### Not tested (round 92)

- Checked with 125% pictures of steps 2 and 3 made from a temporary
  scene, not at a real first start.

### Round 92 summary

- **What changed:** two sentences in the tour, and no Geç on its last
  step.
- **Simplicity check:** no new step or button.
- **What was removed:** Geç on the last step.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open the
     tour with F1 and go through it.
  2. Next round: read Sunum modu (F11) as a teacher showing a program to
     the class, and fix what is unclear.

## Round 93

Started on the owner's standing word (2026-12-19). Built from the round
92 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read Sunum modu (F11) as a teacher showing a program to the class:
      big code, big output, Sunumdan çık and Çalıştır in the top bar.
- [x] The Adım adım button was gone in Sunum modu (Sunumdan çık took its
      place), though stepping through a program is what a teacher most
      often shows; only F10 still worked. Adım adım now stays beside
      Sunumdan çık; the bar fits at 125% (D-148).
- [x] The step card's "Şimdi çalışacak" line and its values stayed at the
      normal small size. In Sunum modu they are now 18 px (D-148).

### Not tested (round 93)

- Checked with 100% and 125% pictures made from a temporary scene, not
  on a classroom projector. At 125% the step card scrolls to show all
  the values.

### Round 93 summary

- **What changed:** Adım adım in Sunum modu; bigger step-card code and
  values there.
- **Simplicity check:** no new button: the same Adım adım as outside
  Sunum modu.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: press F11,
     then Adım adım, and read the card from a few metres away.
  2. Next round: read the update notes (Güncellemeler) as a student when
     a new version is found, downloading and ready, and fix what is
     unclear.

## Round 94

Started on the owner's standing word (2026-12-19). Built from the round
93 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the update words on Ayarlar and the "Yeni sürüm hazır" card
      as a student. Checking, up to date, ready and could-not-apply read
      clearly (D-130 already says programs are saved first).
- [x] "Şu an güncelleme denetlenemedi" gave no likely reason. It now adds
      "internet yok ya da okul ağı izin vermiyor olabilir" (D-149).
- [x] A copy not installed with the installer (the portable zip) said
      only that updates work with the installer. It now adds where the
      new version can be downloaded: the page in Kodevi hakkında (D-149).

### Not tested (round 94)

- Checked with 125% pictures of Ayarlar made from a temporary scene, not
  on a school network or a portable copy.

### Round 94 summary

- **What changed:** two update sentences.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: turn the
     internet off and press "Güncellemeleri denetle".
  2. Next round: read the "düzgün kapanmadı" recovery window and the
     "Son çalışan sürüme dön" preview as a student, and fix what is
     unclear.

## Round 95

Started on the owner's standing word (2026-12-19). Built from the round
94 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the "Kaydedilmemiş çalışman kurtarıldı" window and the "Son
      çalışan sürüme dön" preview as a student. Both say what happens,
      what is kept and how to take it back (D-129, D-125).
- [x] The windows that ask before something (Son çalışan sürüme dön,
      Kodevi'yi kaldır, a file changed on disk, …) said "İptal", while
      forms, the notebook and deleting a program said "Vazgeç" for the
      same act. All say "Vazgeç" now, as in D-091 (D-150).

### Not tested (round 95)

- Checked with the snapshot pictures, not in a real window.

### Round 95 summary

- **What changed:** one word in the asking windows.
- **Simplicity check:** no new button or setting.
- **What was removed:** the word "İptal".
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open "Son
     çalışan sürüme dön" and close it with Vazgeç.
  2. Next round: read the exercise list (Alıştırmalar) as a student who
     has solved some, and fix what is unclear.

## Round 96

Started on the owner's standing word (2026-12-19). Built from the round
95 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Alıştırmalar list as a student who solved three and comes
      back the next day. Levels and "Tamamlandı" marks read clearly.
- [x] Nothing pointed at where to go on. The first unsolved exercise,
      easiest first, is now marked "Sıradaki" (D-151).
- [x] The list said "10 alıştırmadan 3 tanesi tamam." while the start
      page said "… 3 tanesini çözdün." Both say "çözdün" now (D-151).

### Not tested (round 96)

- Checked with the snapshot pictures and a 125% picture, not in a real
  window.

### Round 96 summary

- **What changed:** a "Sıradaki" mark; one count sentence.
- **Simplicity check:** no new button or setting.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: solve the
     first exercise and look at the list.
  2. Next round: read the Kod view's line-end hints (the small notes
     beside a wrong line while typing) as a student, and fix what is
     unclear.

## Round 97

Started on the owner's standing word (2026-12-19). Built from the round
96 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Looked for the "line-end hints while typing" the round 96 step
      named. Kod has none by design: a mistake shows after Çalıştır,
      on the error card and its Düzelt fix. So this round read those
      instead, for the slips a student makes while typing.
- [x] Ran 24 common slips with real Python (missing `:`, `=` in a
      condition, `print "x"`, `eğer`, open quote or bracket, indents,
      `else if`, `&&`, `Print`, a misspelt name, text + number, ...).
      22 got a clear card, most with a Düzelt fix.
- [x] `If x > 3:` (a capital keyword) got only the general card. It now
      has its own card "'If' değil, 'if'" and a Düzelt fix that writes
      the word in small letters (D-152).
- [x] `else:` with no `if` right above it (no `if` at all, or a line
      between the `if` block and `else`) got only the general card. It
      now has its own card that says what `else` and `elif` need (D-152).
      No Düzelt: the right fix depends on what the student meant.

### Not tested (round 97)

- The new cards were checked with real Python in the test corpus and
  their texts read in the test output, not in a real window. No screen
  layout changed.

### Round 97 summary

- **What changed:** two new error cards, one new Düzelt fix.
- **Simplicity check:** no new button or setting; two fewer "Python bu
  satırı okuyamadı" cards.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: write
     `If` in place of `if`, run, and press Düzelt.
  2. Next round: try the misspelt-name cards (`Print`, `isimm`) and see
     whether a Düzelt fix is safe there too, since the card already
     names the one right word.

## Round 98

Started on the owner's standing word (2026-12-19). Built from the round
97 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the two wrong-name cards as a student. "'Print' değil,
      'print'" names the one right word, so pressing Düzelt is safe.
      "'isimm' diye bir şey bulamadım" asks "Bunu mu demek istedin:
      'isim'?": it is a guess, so it stays without Düzelt.
- [x] Added Düzelt for the case-only card (D-153). It changes just the
      name Python points at, at Python's own columns, and only when that
      name differs from the defined one in upper and lower case alone.
- [x] Checked with real Python: `Print(...)`, `Toplam` inside a print
      and a call to `Selam()` for `def selam()` each get the right line,
      and the whole corpus still says every fix takes its error away.
- [x] Looked at a preview picture of the "Print" card with its Düzelt
      preview (not kept as a screen; the Düzelt screen stays the missing
      `:` one).

### Not tested (round 98)

- Checked with real Python in the tests and a preview picture, not in a
  real window.

### Round 98 summary

- **What changed:** Düzelt for a name written with the wrong capital
  letters.
- **Simplicity check:** no new button or setting; the card already had
  the place for Düzelt.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: write
     `Print("Merhaba")`, run, and press Düzelt.
  2. Next round: read the Hata defteri (the error notebook) as a student
     after a week of mistakes, and fix what is unclear.

## Round 99

Started on the owner's standing word (2026-12-19). Built from the round
98 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Hata Defteri as a student after a week with a missing
      `:`, an indent mistake and an undefined name. Counts, days and
      the weekly line read clearly.
- [x] The first group was called "Yazım hataları". To a student that
      means spelling mistakes, but a misspelt name ("Büyük olasılıkla
      yazım hatası", says its card) sits in the other group. The groups
      now read "Python'un okuyamadığı satırlar" and "Program çalışırken
      çıkan hatalar", like the card "Python bu satırı okuyamadı" (D-154).
- [x] The flowchart's note for code it can't read and the small preview
      note also said "Kodda bir yazım hatası var". Both now say "Python
      kodun bir satırını okuyamıyor" (D-154). "halini" is "hâlini" there,
      as in the preview note.

### Not tested (round 99)

- Checked with the snapshot pictures (the notebook at 100% and 125%,
  and a preview of the flowchart note), not in a real window.

### Round 99 summary

- **What changed:** clearer names for the notebook's two groups and for
  the "code can't be read" notes.
- **Simplicity check:** words only; nothing added.
- **What was removed:** the double meaning of "yazım hatası".
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open
     Hatalarım after a few mistakes and read the group names.
  2. Next round: read the Rehber (the guide) as a student looking up
     `while` and `range`, and fix what is unclear.

## Round 100

Started on the owner's standing word (2026-12-19). Built from the round
99 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Read the Rehber's `for`, `while`, `range` and `break` entries as a
      student. Clear, with examples and their output.
- [x] Searched the guide with 48 everyday phrases. Most found the right
      entry; these found nothing or the wrong one: "kaç kere", "kaç kez"
      (gave `count`), "1'den 10'a", "sonsuz döngü", "döngü bitmiyor",
      "tekrar et", "atla", "sıradakine geç", "listeyi dolaş", "metin mi
      sayı mı", "yan yana yaz". Each now finds its entry first (D-155).
- [x] `while` said a loop with no way out never ends, but not what to do
      then. It now adds "öyle olursa Durdur'a bas."

### Not tested (round 100)

- Checked with a search test and a preview picture of the `while` entry,
  not in a real window.

### Round 100 summary

- **What changed:** more everyday search words in the guide; one added
  sentence for `while`.
- **Simplicity check:** words only; nothing added to the screen.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: search the
     Rehber for "kaç kere" and "sonsuz döngü".
  2. Next round: read the Adım adım (step by step) view as a student
     going through a loop, and fix what is unclear.

## Round 101

Started on the owner's standing word (2026-12-19). Built from the round
100 next step 2; step 1 is the owner's. No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Went through the `for` loop of faktoriyel.py in Adım adım as a
      student. The card says what runs next, what a loop head means and
      which values changed.
- [x] Inside the loop, "12. adım · satır 6" did not say which time round
      the loop this was; a student has to count. The card now adds "bu
      satır 3. kez" when the run comes to a line again (D-156). The first
      time it says nothing more, as before.

### Not tested (round 101)

- Checked with a test of the count and the snapshot pictures at 100%
  and 125%, not in a real window or with a real step-by-step run.

### Round 101 summary

- **What changed:** the step card counts how many times its line came
  round.
- **Simplicity check:** a few words on an existing line; no new button.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: open
     faktoriyel.py, press Adım adım, give 5 and step through the loop.
  2. Next round: read the İz tablosu (the trace table) as a student
     after a loop, and fix what is unclear.

## The finish line (from round 102)

The owner asked for a finish line (2026-12-19). It is in
docs/BITIS-CIZGISI.md (D-157). From round 102 on, each round closes
items from that list and updates its count; the "next step 2" of each
round names the items it will take. At the start: 31 of 85 items met
(36 %). The round 101 next step 2 (İz tablosu) is covered by the
`iz-tablosu` screen item.

## Round 102

Started on the owner's standing word (2026-12-19). Built from the finish
line (docs/BITIS-CIZGISI.md, section 1). No release, version stays 0.1.7,
same hard rules and conventions.

- [x] Looked at 20 screens in four pictures each: 1366×768 at 100 % in
      Gündüz, Gece and Yüksek kontrast, and at 125 % in Gündüz.
- [x] Short code in the help text broke at its spaces ("örneğin `toplam`"
      on one line, "`= 0`" on the next). Code of up to 24 letters now
      stays on one line, in the error card and the Hata Defteri (D-158).
- [x] At 125 % the step card in Kod, Akış and İz tablosu showed almost
      none of the values, the part a student watches. Its three buttons
      now share one row: "Sonraki adım" with its words, "Sonuna kadar"
      and "Durdur" as 40 px icons with their names on hover (D-158). In
      Kod and İz tablosu all three values now show at 125 %; in Akış the
      last one is half under the fold.
- [x] 17 screens meet the finish line now (each read as a student in an
      earlier round, named in the list). Still open from this look: the
      error card (at 125 % "Ne yapmalısın?" is below the fold) and Akış
      adım adım (see above).

### Not tested (round 102)

- Pictures only, not a real window. The hover names of the two icon
  buttons were not seen in a picture.

### Round 102 summary

- **What changed:** short code keeps together; the step card's buttons
  share one row.
- **Simplicity check:** two button labels moved to hover names; nothing
  added.
- **What was removed:** the second row of step buttons.
- **Not tested:** see above.
- **Questions:** none.
- **Finish line:** 48 of 85 items met (56 %), up from 31.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: step through
     a loop at 125 % and point at the two small buttons.
  2. Next round: the error card at 125 % and Akış adım adım, then the
     pictures of the screens not looked at yet (akis-ekle, akis-kaydet,
     akis-adim-hata, akis-bos, akis-kontrol, akis-kalip, kurtar, menu,
     komutlar, son-calisan, rehber-kart, alistirma, alistirma-akis,
     hakkinda).

## Round 103

Started on the owner's standing word (2026-12-19). Built from the round
102 next step 2 (finish line, section 1). No release, version stays
0.1.7, same hard rules and conventions.

- [x] Error card at 125 %: "Ne yapmalısın?" was below the fold. The card
      now reads Ne oldu?, Ne yapmalısın?, then Neden oldu?, a little
      tighter, so the fix shows without scrolling; when it opens, the
      failing line moves up to the second row of the editor (D-159).
- [x] Akış adım adım at 125 %: the last value was half under the fold.
      The step card's lines sit a little closer; all values show (D-159).
- [x] Looked at the 14 screens not checked yet, in four pictures each,
      and read the four never read as a student (akis-bos, akis-adim-hata,
      alistirma-akis, hakkinda).
- [x] When a program stopped with an error while stepping, the card said
      "Program hata ile durdu" and the line, but not which error. It now
      shows the error's name too ("'doksan' sayıya çevrilemez") (D-159).
- [x] Kodevi hakkında's link heading said "Kaynak kodu", while Ayarlar
      sends the student there for new versions. It reads "Kaynak kodu ve
      yeni sürümler" now (D-159).
- [x] All 33 screens meet the finish line (section 1 done).

### Not tested (round 103)

- Pictures only, not a real window. The move of the failing line to the
  editor's second row was not seen in a picture (the snapshot opens the
  card before the editor has a size).

### Round 103 summary

- **What changed:** the error card's order; tighter step card; the error
  name on the step card; one heading in Kodevi hakkında.
- **Simplicity check:** nothing added to the screen but the error's name.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Finish line:** 64 of 85 items met (75 %), up from 48.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: make an error
     at 125 % and read the card without scrolling.
  2. Next round: section 2 and 3 of the finish line: `input()` inside a
     function with real Python, and every message a student sees is
     Turkish.

## Round 104

Started on the owner's standing word (2026-12-19). Built from the round
103 next step 2 (finish line, sections 2 and 3). No release, version
stays 0.1.7, same hard rules and conventions.

- [x] `input()` inside a function, with real Python: the run waits on
      the function's own line, the answer comes back through `return`,
      Adım adım goes into the function and stops at the asking line, and
      a wrong answer ("on beş" to `int(input(...))`) gets the right card.
      New runner test and corpus program.
- [x] Durdur on an open tkinter window: a new runner test starts the
      tkinter example, waits, presses Durdur and checks the run ends.
      It runs with the bundled Python on GitHub's Windows runner (skipped
      on a Python without Tk, as here).
- [x] Looked for English text that can reach the screen. Windows' and
      the libraries' own error words went into the notes for saving,
      renaming, deleting, running and copying ("… kaydedilemedi:
      Access is denied. (os error 5)"). A new `reason` module turns them
      into Turkish reasons ("diskte yer kalmadı", "dosya başka bir
      programda açık; o programı kapatıp yeniden dene"); an unknown one
      reads "beklenmedik bir sorun oldu (Windows hata kodu N)". The
      uninstaller's failure now points to Windows' Uygulamalar list
      instead of quoting the installer's English words (D-160).
- [x] A failed save keeps the work in the editor and says why in Turkish
      (new test).

### Not tested (round 104)

- The Tk tests did not run here (no Tk); they run on the Windows runner.
- The Windows-only reasons (a file open in another program) were not
  seen; the mapping is tested by kind, not on Windows.

### Round 104 summary

- **What changed:** Turkish reasons for file, folder and clipboard
  problems; new tests for `input()` in a function, Durdur on a Tk window
  and a failed save.
- **Simplicity check:** no new screen or button.
- **What was removed:** Windows' and the libraries' English words from
  notes.
- **Not tested:** see above.
- **Questions:** none.
- **Finish line:** 69 of 85 items met (81 %), up from 64.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: save a
     program into a folder you then delete, and read the note.
  2. Next round: section 3's last item (a Turkish note when Kodevi
     itself fails) and section 5 (the largest code size, keyboard only).

## Round 105

Started on the owner's standing word (2026-12-19). Built from the round
104 next step 2 (finish line, sections 3 and 5). No release, version
stays 0.1.7, same hard rules and conventions.

- [x] If Kodevi itself fails: unsaved work was already written at once
      and offered back on the next start. When nothing was unsaved, the
      next start said nothing at all, so the student could not tell what
      happened. Kodevi now leaves a small mark when it fails, and the
      next start reads it and says in one Turkish line that Kodevi closed
      unexpectedly and that the programs are where they were (D-161).
- [x] The largest code size (Ctrl++ to the top), at 100 % and 125 %:
      looked at Kod, Akış diyagramı, the error card, the step card,
      Düzelt and Çıktı. Nothing overlaps; long lines scroll sideways and
      long cards scroll, with their buttons in view. No change needed.
- [x] Keyboard only: every main action already had a key, except the
      error card's Düzelt and an exercise's Kontrol et. Both are now in
      the F1 command list (with Düzelt, the list offers "Düzeltmeyi
      uygula" once the preview is open). Tab does not stop on plain
      buttons in iced 0.14; the finish-line item now says what works.

### Not tested (round 105)

- A real crash on Windows was not made; the mark is tested with a panic
  in a test.

### Round 105 summary

- **What changed:** a Turkish note on the start after Kodevi failed;
  Düzelt and Kontrol et in the F1 list.
- **Simplicity check:** no new screen or button.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Finish line:** 72 of 85 items met (84 %), up from 69.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: press F1,
     type "düzelt" while an error card is open.
  2. Next round: section 6 (800×500 window, 150 %) and section 8
     (README).

## Round 106

Started on the owner's standing word (2026-12-19). Built from the round
105 next step 2 (finish line, sections 6 and 8). No release, version
stays 0.1.7, same hard rules and conventions.

- [x] README: the Turkish part said 0.1.6 and left out Alıştırmalar, the
      Hata Defteri, Hızlı dene, the İz tablosu and saving the code as a
      picture. Both parts now say 0.1.7 and list them.
- [x] Drew all 33 screens at the smallest window, 800×500. Three
      problems:
      - The top bar ran off the right edge: Çalıştır was cut and ☰ was
        out of reach. Below 1,000 px the bar now drops the quiet
        "Örnek"/"Kaydedildi" word and shows Adım adım as its icon (the
        name shows on pointing). In Sunum modu the same happens below
        1,260 px, and Sunumdan çık becomes an ✕. A program name over 22
        letters is cut with "…" in the bar; a click shows it whole.
      - When the step card opened beside the flowchart, the chart got
        narrower but stayed where it was, so the lit step could end up
        out of view. Now, when the chart changes size, the symbol last
        brought into view is brought into view again, unless the student
        has moved the chart since.
      - The ☰ menu's last items (Tüm komutlar, Kodevi hakkında) were
        below the window. The menu now scrolls when it doesn't fit.
- [x] Drew all 33 screens at 1366×768 and 150 %: they work with the
      changes above.

### Not tested (round 106)

- Checked in pictures only; a real 800×500 window on Windows was not used.

### Round 106 summary

- **What changed:** the top bar fits small windows; the lit step stays
  in view; the ☰ menu scrolls; README up to date.
- **Simplicity check:** no new screen or button.
- **What was removed:** at small widths, the "Örnek"/"Kaydedildi" word
  and Adım adım's label.
- **Not tested:** see above.
- **Questions:** none.
- **Finish line:** 76 of 85 items met (89 %), up from 72.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md: make the
     window as small as it goes and press Adım adım.
  2. Next round: section 7 (the installer job checks that an update
     keeps settings and programs, and that uninstalling keeps the
     programs).

## Round 107

Started on the owner's standing word (2026-12-19). Built from the round
106 next step 2 (finish line, section 7). No release, version stays
0.1.7, same hard rules and conventions.

- [x] The installer job (packaging/e2e-update-test.ps1) now chooses the
      Gece theme and code size 18 in ayarlar.toml and puts a program in
      Belgeler\Kodevi before the update. After the update it checks the
      theme, the code size and the program, byte for byte; after
      uninstalling it checks the program is still there, then removes it.

### Not tested (round 107)

- Only on GitHub's Windows runner; a real school PC's update was not seen.

### Round 107 summary

- **What changed:** the installer job checks that updates and
  uninstalling keep the student's work.
- **Simplicity check:** no change to the app.
- **What was removed:** nothing.
- **Not tested:** see above.
- **Questions:** none.
- **Finish line:** 78 of 85 items met (91 %), up from 76.
- **Next steps:**
  1. Owner: hand-test on Windows from docs/TEST-LISTESI.md.
  2. Next round: section 4, the three speed items (keys with the
     graphics card renderer, typing while a program prints, the first
     start after the computer starts).

## Round 108

Started on the owner's standing word (2026-12-19). Built from the round
107 next step 2 (finish line, section 4). No release, version stays
0.1.7, same hard rules and conventions.

- [x] Typing while a program prints as fast as it can: on the Windows
      runner each key took about 60 ms (37 ms in software). Kodevi got
      each key late because the window was busy putting the Çıktı panel
      on the screen about 20 times a second. While the student types into
      the code, the output now waits and is taken in at most once a
      second; when typing stops, the panel catches up within 0.3 s
      (D-163). Printed pieces are joined, and lines the panel would drop
      at once are only counted (`Output::skip_unseen`). Result: 2.7 ms on
      average with either renderer, as quick as typing with nothing
      running.
- [x] The few slow keys right after an auto-save: the window title no
      longer changes with every save (no "● ", D-164). It helped a little
      (4–6 slow keys of 200 instead of 5–8). The rest needs a real PC: the
      runner has no graphics card.
- [x] The first start after the computer starts can't be measured on the
      runner; it is left for the school-PC test in section 9.

### Not tested (round 108)

- Measured on GitHub's runner only; no real graphics card, no school PC.

### Round 108 summary

- **What changed:** typing stays quick while a program prints fast; the
  window title stays the same while typing.
- **Simplicity check:** no new screen or button.
- **What was removed:** the "● " in the window title.
- **Not tested:** see above.
- **Questions:** none.
- **Finish line:** 79 of 85 items met (92 %), up from 78. Claude's part:
  79 of 81; the two left need a real PC.
- **Next steps:**
  1. Owner: on a real school PC, go through docs/TEST-LISTESI.md, and
     write down the first start time after turning the PC on and whether
     typing ever feels slow.

## Release 0.1.8 (2026-12-20)

On the owner's word ("Release", 2026-12-20). One release; no others
after it without the owner's yes.

- ed2afba "Release 0.1.8": version 0.1.8, CHANGELOG section "0.1.8
  (2026-12-20)" with everything since 0.1.7 (rounds 10 to 108).
- Checked: v0.1.8 is the latest release, with Kodevi-win-Setup.exe and
  Kodevi-win-Portable.zip (the zip opens and holds kodevi.exe, Python
  and the licences); the update feed offers 0.1.8 (full and delta); the
  release text is the CHANGELOG section; all 7 CI jobs green on the
  release commit.
- Not hand-tested on a real Windows PC: that is the owner's test
  (docs/TEST-LISTESI.md).
- The owner decided on 2026-12-20: about 100 MB is fine, no signing
  (D-165). Finish line: 81 of 85; left: the real-PC tests.

## Owner's test of 0.1.8 (2026-12-21)

- The owner tested 0.1.8 on a real Windows PC and found it good. Marked
  on the finish line: the hand tests in docs/TEST-LISTESI.md, and typing
  on a real PC with its own graphics (no key times were written down).
- Finish line: 83 of 85 (97 %). Left, both on a school computer: how
  long the first start after turning the PC on takes (under 2 s is the
  aim), and the memory there.

## Kod önerileri (2026-12-22)

The owner asked for suggestions while typing code (`in` → `int`, `input`).
No release; version stays 0.1.8 until the owner says so (D-166).

- [x] The list in the code: Python's words, the program's own names, what
      comes after a dot, modules after `import`, kinds of error after
      `except`, and Turkish words (`yazdır` → `print`), each with one
      Turkish line on what it does. Tab, Enter, ↑ ↓, Esc, Ctrl+Space, mouse.
- [x] How a function is written, over the line, while its brackets are typed.
- [x] The program's names under the code fields of the flowchart forms.
- [x] "Kod yazarken öneri göster" in Ayarlar and in F1, on by default.
- [x] Four new screens (`kod-oneri`, `kod-oneri-nokta`, `kod-ipucu`,
      `akis-oneri`), looked at in the three themes and at 125 %.
- [x] Speed: the program's names are read once per line, not for every key
      (docs/PERFORMANS.md).

Found on the way: one more box in Ayarlar pushed "Kodevi'yi kaldır…" out of
the page at 125 %; the small flowchart's box now says in its label what the
line under it said.

### Not tested

- By hand on Windows: the keyboard (Ctrl+Space, Turkish letters while the
  list is open) and how it feels on a slow school PC. Lines for it are at
  the end of docs/TEST-LISTESI.md.
- The time to draw the open list in the real window.

## Release 0.1.9 (2026-12-22)

On the owner's word ("Release 0.1.9"). One release; no others after it
without the owner's yes.

- bb83016 "Release 0.1.9": Kod önerileri (D-166).
- Checked: v0.1.9 is the latest release, with Kodevi-win-Setup.exe and
  Kodevi-win-Portable.zip (the zip opens and holds kodevi.exe, Python and
  the licences); the update feed offers 0.1.9; the release text is the
  CHANGELOG section; all CI and release jobs green on the release commit.
- Not hand-tested on a real Windows PC (docs/TEST-LISTESI.md, the last
  lines).
