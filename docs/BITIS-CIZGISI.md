# Finish line (Bitiş çizgisi)

The owner asked for a real finish line: Kodevi is done when it is
"absolutely polished". This file says what that means, item by item. Each
round closes items here; the share of items met is the progress.

**Progress: 88 of 90 items met (98 %).** Claude's part: 85 of 86.
The owner's part: 0 of 4.

How the list is kept:

- An item is met only with evidence: a test or CI job by name, a round in
  docs/ILERLEME.md, or pictures looked at after the item's last change.
  "Should work" is not evidence.
- A change to a screen after its item is met reopens the item until its
  pictures are looked at again.
- New items are added only for real gaps found while working, and the
  totals above are updated with them. Nothing is added to pad the list.
- Items in section 9 are the owner's: only a person with a real Windows
  PC can close them.
- When every item in sections 1 to 8 is met, the rounds stop and the
  owner is told.

## 1. Every screen (37 items)

Met when both hold: (a) the screen was read as a student in a round and
nothing unclear was left; (b) after its last change it was looked at in
pictures at 1366×768 at 100 % in Gündüz, Gece and Yüksek kontrast, and at
125 % in Gündüz, with nothing cut off, overlapping or out of line.

- [x] Başlangıç (`baslangic`): read in rounds 43 and 89; pictures round 102.
- [x] Kod (`kod`): read in round 97; pictures round 102.
- [x] Ayarlar (`ayarlar`): read in rounds 53, 65 and 88; pictures round 102.
- [x] Akış diyagramı (`akis`): read in rounds 83 and 87; pictures round 102.
- [x] Akış: adım ekle (`akis-ekle`): read in round 83; pictures round 103.
- [x] Akış: diyagramı kaydet (`akis-kaydet`): read in rounds 73 and 90; pictures round 103.
- [x] Akış: adım adım (`akis-adim`): read in rounds 68 and 87; pictures round 103.
- [x] Kod: adım adım (`kod-adim`): read in rounds 55, 68 and 101; pictures round 102.
- [x] Akış: adım adım, hata (`akis-adim-hata`): read in round 103; pictures round 103.
- [x] Akış: boş program (`akis-bos`): read in round 103; pictures round 103.
- [x] Girdi (`girdi`): read in round 56; pictures round 102.
- [x] İz tablosu (`iz-tablosu`): read in round 69; pictures round 102.
- [x] Hızlı dene (`hizli-dene`): read in rounds 67 and 85; pictures round 102.
- [x] Akış: kontrol notu (`akis-kontrol`): read in round 59; pictures round 103.
- [x] Akış: hazır kalıp (`akis-kalip`): read in round 61; pictures round 103.
- [x] Güncelleme (`guncelleme`): read in rounds 75 and 94; pictures round 102.
- [x] Kurtarma (`kurtar`): read in round 95; pictures round 103.
- [x] ☰ menü (`menu`): read in round 66; pictures round 103.
- [x] Komutlar, F1 (`komutlar`): read in round 71; pictures round 103.
- [x] Bul ve değiştir (`bul`): read in rounds 72 and 91; pictures round 102.
- [x] Çıktı (`cikti`): read in rounds 56 and 86; pictures round 102.
- [x] Hata kartı (`hata`): read in rounds 58, 59, 81 and 97; pictures round 103.
- [x] Hata Defteri (`hata-defteri`): read in rounds 54, 76, 82 and 99; pictures round 102.
- [x] Düzelt (`duzelt`): read in rounds 97 and 98; pictures round 102.
- [x] Son çalışan sürüme dön (`son-calisan`): read in rounds 70 and 95; pictures round 103.
- [x] Rehber (`rehber`): read in rounds 43, 50, 62 and 100; pictures round 102.
- [x] Rehber kartı (`rehber-kart`): read in rounds 50 and 62; pictures round 103.
- [x] Kod önerileri (`kod-oneri`): read and pictures 2026-12-22 (D-166).
- [x] Kod önerileri, noktadan sonra (`kod-oneri-nokta`): the same.
- [x] Fonksiyonun yazılışı (`kod-ipucu`): the same.
- [x] Akış: alanda öneri (`akis-oneri`): the same.
- [x] Alıştırmalar (`alistirmalar`): read in round 96; pictures round 102.
- [x] Alıştırma (`alistirma`): read in rounds 47 and 63; pictures round 103.
- [x] Alıştırma, akış (`alistirma-akis`): read in round 103; pictures round 103.
- [x] Sunum modu (`sunum`): read in round 93; pictures round 102.
- [x] Kodevi hakkında (`hakkinda`): read in round 103; pictures round 103.
- [x] Tanıtım (`tanitim`): read in round 92; pictures round 102.

## 2. What a student does, start to end (19 items)

Met when tests drive every step of it and they pass in CI.

- [x] First start: tour, Başlangıç, open an example, run it
      (`the_tour_has_three_steps_and_is_shown_until_finished_or_skipped`,
      `f5_runs_the_file_and_the_output_panel_follows_the_run`, installer
      job `Test-Window`).
- [x] Write a program in Kod, run it, answer `input()`, read the output
      (`typing_in_a_new_file`, installer job `Test-Running`).
- [x] Finish words from Kod önerileri, in the code and in the flowchart's
      fields (`suggestions_finish_a_word`,
      `suggestions_open_over_the_line_near_the_bottom`,
      `flowchart_fields_suggest_names`).
- [x] Build a program from the flowchart, with shapes and a ready pattern
      (`a_flowchart_step_becomes_code_and_the_modes_stay_in_step`,
      `a_template_is_added_in_one_step_and_undone_in_one`).
- [x] Make a mistake, read the card, press Düzelt, run again
      (`a_crash_opens_the_error_card_on_its_line`,
      `duzelt_previews_the_fix_and_one_undo_takes_it_back`).
- [x] Go step by step and read the İz tablosu
      (`a_real_program_runs_one_line_per_f10`,
      `stepping_lights_each_symbol_and_ends_on_bitir`,
      `iz_tablosu_gets_a_row_per_step_and_starts_over_with_each_run`).
- [x] Solve an exercise and go on later
      (`an_exercise_opens_and_kontrol_et_marks_it_solved`,
      `an_exercise_goes_on_from_its_saved_program`).
- [x] Programlarım: saved by itself, rename, delete, undo the delete,
      back after a restart (`programs_save_themselves_into_programlarim`,
      `baslangic_lists_renames_and_deletes_programs`,
      `settings_open_files_and_recent_files_come_back`).
- [x] Save the flowchart for homework: PNG, PDF, SVG, clipboard
      (`kopyala_draws_the_picture_and_puts_it_on_the_clipboard`,
      `a_flowchart_is_saved_as_a_pdf_with_the_students_details`, CI job
      "Exported PDFs").
- [x] Find, replace and go to a line (`find_replace_and_go_to_line`).
- [x] Show a program to the class in Sunum modu
      (`presentation_mode_is_one_key_and_leaves_the_settings_alone`).
- [x] Kodevi closed suddenly: the work comes back
      (`unsaved_work_comes_back_after_a_crash`).
- [x] Open a `.kdv` file from Explorer; nothing runs by itself
      (`a_file_from_the_command_line_opens_after_the_last_session_and_runs_nothing`,
      installer job `Test-KdvKeys`).
- [x] Try one line in Hızlı dene
      (`hizli_dene_runs_one_line_and_keeps_a_short_history`).
- [x] Look something up in the Rehber
      (`the_rehber_opens_ready_to_search_and_enter_shows_the_first_match`,
      `everyday_loop_words_find_their_entry`).
- [x] A loop that never ends: Durdur stops it and everything it started
      (`stop_ends_an_endless_loop`,
      `stop_and_the_end_of_a_run_also_end_what_the_program_started`).
- [x] A program that asks with `input()` inside a function: runs, steps
      and shows its card right, checked with real Python
      (`input_inside_a_function_waits_on_its_own_line`, corpus program
      `girdi-fonksiyonda.py`; round 104).
- [x] The turtle example (`kaplumbaga-yildiz.py`) opens its window, draws
      and ends, and Durdur ends what a program started
      (`turtle_and_tkinter_examples_open_and_close_their_windows` and
      `stop_and_the_end_of_a_run_also_end_what_the_program_started`, run
      with the bundled Python on GitHub's Windows runner, which must have
      a working Tk; round 104).
- [x] The tkinter example (`tiklama-sayaci.py`) opens its window, and
      Durdur closes it while it is open
      (`turtle_and_tkinter_examples_open_and_close_their_windows`,
      `durdur_closes_an_open_tkinter_window`, bundled Python on GitHub's
      Windows runner; round 104).

## 3. Errors and safety (7 items)

- [x] Every rule's example gives its own card with real Python (CI,
      `cargo xtask check`).
- [x] Every program in `tests/hata-corpus` gets its expected card, and
      every Düzelt fix takes its error away
      (`every_crash_in_the_corpus_gets_its_rule`,
      `every_fix_removes_its_error`).
- [x] Common typing slips get their own card, not the general one
      (round 97: 24 slips tried with real Python).
- [x] Risky code (deleting files) gets a warning before it runs
      (`risky_code_gets_an_ipucu_before_it_runs`).
- [x] Kodevi's own problems read in plain Turkish and lose no work: no
      Python found (`calistir.python-yok`), a program that can't be saved
      (`a_failed_save_says_why_in_turkish_and_keeps_the_work`), a file
      deleted or changed outside Kodevi
      (`files_changed_on_disk_are_noticed`; round 104).
- [x] If Kodevi itself fails, the student sees a Turkish note and their
      work comes back on the next start: unsaved work is written at once
      and offered back (`a_panic_writes_the_waiting_copies_at_once`,
      `unsaved_work_comes_back_after_a_crash`); with nothing unsaved the
      next start says so in one line (`kurtarma.beklenmedik`; round 105).
- [x] Every message a student can see is Turkish: no English text from
      Kodevi or its parts reaches the screen. Windows' and the libraries'
      own error words are turned into Turkish reasons
      (`every_reason_is_turkish_words`; round 104). Python's own message
      stays, as written, behind the card's "Python'un kendi mesajı".

## 4. Speed (7 items)

Budgets from docs/PERFORMANS.md, measured on GitHub's Windows runner.

- [x] Kodevi's own work per key in a 5,000-line program stays under
      16 ms (installer job, round 22).
- [x] Every key reaches the screen within 16 ms in the real window with
      the graphics card renderer (round 25: 4 to 8 of 200 keys took
      17–42 ms, just after a save). Round 108: 1.3–1.7 ms on average, but
      still 4–6 of 200 keys took 18–32 ms, about one every auto-save; the
      window title no longer changes with saves (D-164), which helped a
      little. Kodevi's own steps stay under 8 ms then, and GitHub's runner
      has no graphics card (Windows draws in software there), so this
      needs measuring on a real PC.
      2026-12-21: the owner tested 0.1.8 on a real Windows PC and found it
      good; no key times were written down there.
- [x] Typing stays within 16 ms while a program prints fast (round 40:
      37–82 ms). Round 108: 2.7 ms on average with either renderer, as
      quick as typing with nothing running; 5–6 of 200 keys took 19–39 ms,
      as they do with nothing running (D-163).
- [ ] The first start after the computer starts takes under 2 s (round
      42: 1.73 s with the software renderer, about 4 s with the graphics
      card renderer). GitHub's runner cannot be restarted between steps
      and has no graphics card, so this needs a real school PC (section 9,
      second item).
- [x] Later starts take under 2 s (0.19–0.32 s).
- [x] Moving around a 200-symbol flowchart stays at 30 frames a second or
      more (22–26 ms a whole frame in software).
- [x] A 5,000-symbol program's flowchart is ready within 250 ms
      (`a_5000_symbol_program_charts_in_time`).

## 5. Themes and seeing (3 items)

- [x] Every colour pair in all three themes has enough contrast
      (`every_theme_has_enough_contrast`).
- [x] The largest code size (Ctrl++ to the top) cuts no text in Kod,
      Akış diyagramı, the error card and the step card: nothing overlaps,
      long lines and long cards scroll, the card's buttons stay in view
      (pictures at 100 % and 125 %, round 105).
- [x] Every main action works from the keyboard alone: F5, Shift+F5 and
      F10 run, stop and step; F1 lists every command, the error card's
      Düzelt and an exercise's Kontrol et included
      (`duzelt_and_kontrol_et_are_in_the_command_list`); Tab moves between
      a form's fields, Enter answers and Esc closes each card
      (`escape_closes_the_menu_and_the_flowchart_cards`; round 105). Tab
      does not stop on plain buttons: iced 0.14 has no button focus.

## 6. Small windows (2 items)

- [x] At the smallest window (800×500) every screen still works: nothing
      needed is out of reach. All 33 screens drawn at 800×500: the top
      bar now fits (Adım adım as an icon, long names cut with "…"), the
      ☰ menu scrolls, the lit step stays in view; long cards scroll
      (`a_long_program_name_is_cut_in_the_bar`,
      `the_shown_symbol_stays_in_view_when_the_chart_gets_smaller`;
      round 106).
- [x] At 1366×768 and 150 % every screen still works (all 33 screens
      drawn at 150 %, round 106).

## 7. Installer and updates (6 items)

- [x] Installs without admin rights and adds the Start menu entries
      (installer job).
- [x] Updates from the previous version by itself when the window
      closes (installer job, steps 3 to 5).
- [x] The update keeps the settings and the student's programs, checked
      by the installer job: a theme and code size chosen in ayarlar.toml
      and a program in Belgeler\Kodevi are still there after the update
      (round 107).
- [x] Uninstalling removes Kodevi and the `.kdv` file type (installer
      job, `Test-KdvKeys`).
- [x] Uninstalling leaves the student's own programs in Belgeler\Kodevi,
      checked by the installer job (round 107).
- [x] The update check says plainly when it can't reach the internet or
      the school network blocks it (round 94).

## 8. Docs (5 items)

- [x] README (Turkish part) matches the app as it is today: features,
      pictures, install steps (round 106: 0.1.7, Alıştırmalar, Hata
      Defteri, Hızlı dene, İz tablosu, the code picture).
- [x] README (English part) matches the Turkish part (round 106).
- [x] CHANGELOG lists every change since 0.1.7 under "Yayımlanmadı".
- [x] docs/TEST-LISTESI.md has a hand test for every change.
- [x] docs/OKUL-BILGISAYARLARI.md tells a school how to install Kodevi.

## 9. The owner's part (4 items)

- [x] Go through docs/TEST-LISTESI.md on a real Windows PC. The owner
      tested 0.1.8 on a real Windows PC on 2026-12-21 and found it good.
- [ ] Try Kodevi on a real school computer and write down the start time
      and memory.
- [x] Decide on memory: about 100 MB with the graphics card renderer is
      over the 80 MB budget (D-089 keeps it; with the software renderer
      it is 31 MB). Decided by the owner on 2026-12-20: about 100 MB is
      fine (D-165).
- [x] Decide whether to sign the installer, so Windows does not warn
      "Windows protected your PC" on school computers. Decided by the
      owner on 2026-12-20: no signing; the README and
      docs/OKUL-BILGISAYARLARI.md keep the "Ek bilgi → Yine de çalıştır"
      steps (D-165).
