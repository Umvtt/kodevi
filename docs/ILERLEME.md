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
- [ ] Proposals written below for: hand drawing, the `.akis` format, drawn
      flowchart → code, "Koda uygula", Bağlantı/Açıklama symbols, multi-page
      PDF; Hata Defteri, Alıştırmalar, Ödev paketi, Hızlı dene, more
      languages, screen reader support; release 0.1.5.

## Questions for the owner

1. **"Trace mode" (B4):** did the spec mean a trace table (iz tablosu: one
   row per step, a column per variable, as in school exercises), or is
   Adım adım çalıştır with its variables card enough?
   Recommended: add an "İz tablosu" tab that fills in while stepping. It
   reuses the step messages Kodevi already gets, so it needs no new
   dependency.
2. **A button for the code picture (C4):** should "Kodu resim olarak
   kaydet" get a visible button (for example next to Kaydet, or in a
   right-click menu, which Kodevi does not have yet), or is the command
   palette enough?
   Recommended: keep it in the palette for now; add a right-click menu
   later with copy, paste and this command together.
3. **Full license texts of the Rust libraries (D1):** MIT and BSD ask that
   their license text travels with the program. Kodevi now ships the list
   (THIRD_PARTY_RUST.md) but not the texts. Making them needs a tool like
   `cargo about` installed in the release workflow.
   Recommended: add `cargo about` to the release workflow only (not to
   Kodevi itself) and ship its output as `licenses/rust.html`.

## Not tested

(filled in per item)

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

(filled in with section F)

## What I would do next

(filled in at the end)
