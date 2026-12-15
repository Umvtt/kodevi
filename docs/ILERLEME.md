# İlerleme (work log)

The owner's work list from 2026-12-15, worked through in priority order while
the owner is away. Each ticked item says what was done, its commit, and what
could not be tested. Nothing here publishes a release: the `version` in the
root `Cargo.toml` stays as it is.

## Task list

### A. Repair and keep up to date
- [ ] Dependabot PR #4 (toml 0.9→1.2, rfd 0.15→0.17, resvg 0.45→0.51): make
      the same bumps on main, fix xtask, check tr.toml and the rules still
      parse, Windows CI (rfd file dialogs) passes. The PR is left for the owner.
- [ ] Note that PR #3 (GitHub Actions bumps) is green and waits for the owner.

### B. Hata Yardımcısı gaps
- [ ] Grow tests/hata-corpus to 150+ snippets, each naming its rule; fix or
      add rules where snippets show gaps.
- [ ] "Düzelt": one-click fixes with a before/after preview where the fix is
      certain; one undo restores everything.
- [ ] First card of a new kind of error: "İlk kez karşılaştın, normal."
      Kinds seen are remembered locally only.
- [ ] Find out what "trace mode" meant in the spec; ask instead of guessing
      if the variables/call view does not cover it.

### C. Extras
- [ ] Son çalışan sürüme dön: last 20 versions of each file in the app data
      folder, versions that ran without error marked, one-click restore with
      preview and undo.
- [ ] Python Rehberi: offline Turkish mini reference (~100 keywords and
      built-ins), searchable, reused in hover cards.
- [ ] Sunum modu: projector mode with one shortcut.
- [ ] Kodu resim olarak kaydet: code → PNG with colours and line numbers,
      plus Kopyala.
- [ ] "Kodevi hakkında" page: version, MIT license, open-source credits,
      repository link.
- [ ] A calm, short success message when a program ends without error.

### D. Polish and release readiness
- [ ] THIRD_PARTY_NOTICES.md checked against the real dependency tree.
- [ ] Automated check: no English text in the UI, installer, update screens
      or exports.
- [ ] turtle and tkinter work in the bundled Python; example and test.
- [ ] Example gallery shows each example's flowchart; first-launch
      onboarding (3 short steps at most, skippable).
- [ ] Performance pass against docs/PERFORMANS.md.
- [ ] Accessibility pass: contrast, keyboard-only use, focus order, visible
      focus.
- [ ] CONTRIBUTING.md, issue templates, 5 "good first issue" ideas (below).
- [ ] README: screenshots and a short feature list.

### E. Flowchart, only the parts that need no owner decision
- [ ] Small flowchart preview beside the code in Kod mode, synced with the
      cursor.
- [ ] PNG export: size choice (normal / büyük) and a transparent background.
- [ ] Golden-picture layout tests for ~20 programs, and a 200-symbol layout
      speed test (under 150 ms, release build).

### F. Needs the owner: proposals only (not built)
- [ ] Proposals written below for: hand drawing, the `.akis` format, drawn
      flowchart → code, "Koda uygula", Bağlantı/Açıklama symbols, multi-page
      PDF; Hata Defteri, Alıştırmalar, Ödev paketi, Hızlı dene, more
      languages, screen reader support; release 0.1.5.

## Questions for the owner

(none yet)

## Not tested

(filled in per item)

## Good first issue ideas

(filled in with item D7)

## Proposals (section F)

(filled in with section F)

## What I would do next

(filled in at the end)
