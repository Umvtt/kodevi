# Performance

Budgets from the brief (section 13) and what has been measured so far.
**Everything below was measured on a fast cloud VM, not on a school PC.**
Real numbers from old hardware will come from `kodevi --bench` (not built yet).

| What | Budget | Measured (0.1.0) | Where |
| --- | --- | --- | --- |
| Typing delay, 5,000-line file | < 16 ms | 9.7 ms median, 14.5 ms worst (software renderer, iced text editor) | Phase 0 spike, Linux VM |
| Opening a 5,000-line (150 KB) file | — | 70 ms load + 71 ms first frame | Phase 0 spike |
| Flowchart pan, 200 symbols | 60 fps, never < 30 | 18.9 ms median (≈ 53 fps) without caching | Phase 0 spike |
| Memory after spike tests | < 80 MB at start | 87 MB after all spike tests (not a start measurement) | Phase 0 spike |
| Typing, 5,000-line file, text engine only (`kodevi-editor`, 2,000 keys) | < 16 ms | 0.023 ms worst key, drawing not included | `cargo test --release -p kodevi-editor speed -- --ignored --nocapture`, Linux VM |
| Opening a 1 MB file, decode + rope (engine only) | < 300 ms | 4.4 ms | same test |
| Find in file, every key while the find bar is open | < 16 ms | 1.3 ms in 5,000 lines; 8 ms in 1 MB (10,000 matches, the cap) | same test |
| Highlighter update after one key (`Document::refresh`) | < 16 ms | before: 25 ms in 1 MB, 275 ms in 10 MB (whole file every key); now incremental: 10 µs in 1 MB, 63 µs in 10 MB, 0.3 ms in 30 MB | `cargo test --release -p kodevi-ui document::speed -- --ignored --nocapture` |
| Opening a 10 MB file (document only) | — | 400 ms | same test |
| Flowchart worked out from the code (`chart` + `layout`) | < 16 ms per key | 2 ms for 200 symbols; 4.4 ms for 1,000; 17 ms for 5,000 symbols (5,700 lines) | `cargo test --release -p kodevi-akis speed -- --ignored --nocapture`, Linux VM |
| Flowchart layout alone, 200 symbols (checked on every CI run) | < 150 ms | 0.29 ms for 205 symbols; 1 ms for 1,000; 5 ms for 5,000 | `a_200_symbol_layout_is_fast` (release in CI; a debug build only has to stay under 2 s) |
| Flowchart from a 5,000-symbol program (`chart` + `layout`, checked on every CI run) | < 250 ms | about 12 ms (5,007 symbols, 5,720 lines) | `a_5000_symbol_program_charts_in_time` (release in CI; a debug build only has to stay under 10 s), Linux VM, 2026-12-17 |
| Typing in Kod mode, big file | < 16 ms | before 0.1.5: the flowchart was worked out again after every key in Kod mode too (17 ms extra at 5,700 lines); now only in Akış mode and for the small preview beside the code: files up to 1,500 lines refresh it with every key (a few ms, see the row above), larger ones at most every 300 ms, so a key never pays the 17 ms | same test; `a_large_files_preview_waits_for_a_pause` |
| Whole 1366×768 frame with a 200-symbol flowchart, software, nothing cached (pan) | 60 fps | 22–26 ms median; the same frame with an empty program takes 20 ms, so the flowchart itself costs about 3–6 ms (the rest is the whole window and starting the renderer, which a real window does once) | `cargo test --release -p kodevi-ui app::speed -- --ignored --nocapture`, Linux VM |
| A 4,200-line program opened as a flowchart, then whole 1366×768 frames, software | — | 12 ms to open and lay out (3,502 symbols); 40 ms first frame, then about 31 ms | a throwaway release test (not committed), Linux VM, 2026-12-17 |
| Switching a 5,000-line program to Akış diyagramı in the real window | — | 68 ms from the switch to the first chart painted (4,377 shapes on the page); the 5-shape example: 2 ms. Painted means drawn into the window's picture, not yet shown on the screen | installer job, real window, graphics card renderer, GitHub Windows runner, 2026-12-17 (round 21; only written down) |
| Typing in Kod mode in the real window, 200 keys about 60 ms apart | < 16 ms | Kodevi's own work per key, from getting the key to drawing the code again: 5,000-line program 0.3 ms on average, slowest 1.6 ms; short program 0.2 ms, slowest 1.3 ms. Not included: Windows handing the key over and the graphics card putting the picture on the screen | installer job, real window, graphics card renderer, GitHub Windows runner, 2026-12-17 (round 22; only written down) |
| Typing in Kod mode in the real window, counted from the test sending each key | < 16 ms | 5,000-line program: 1.4 ms on average, but 5 of 200 keys took 17–44 ms; short program: 0.8 ms on average, 1 key took 21 ms. Kodevi's own work stayed under 1.3 ms for every key (row above), so the slow keys waited before Kodevi got them. Round 24: each slow key came 10–80 ms after an auto-save, and no message, view or timing note of Kodevi's took over 8 ms then; what waits is not known yet. Round 25: after keeping the top bar still, 4–8 of 200 keys still took 17–42 ms, still just after a save. Times are whole milliseconds | installer job, real window, graphics card renderer, GitHub Windows runner, 2026-12-17 (round 23; only written down) |
| Same, with the software renderer | < 16 ms | 5,000-line program: before keeping the top bar still, 5.8 ms on average, slowest 152 ms, 15 of 200 keys over 16 ms, all just after a save; after (5d53c85), 0.8 ms on average, slowest 15 ms, none over 16 ms. One run each | installer job, real window, software renderer, GitHub Windows runner, 2026-12-18 (round 25; only written down) |
| Whole 1366×768 frame with a full Çıktı panel, software | — | before the limits of D-092: 1,000 lines × 300 letters 0.30 s, one 1,000,000-letter line 1.1 s, one 5,000,000-letter line 5.1 s; after: 0.10 s, 0.07 s, 0.07 s; 1,000 lines × 40 letters 0.08 s either way. Whole `--snapshot` run, start-up included | a throwaway change to the Çıktı snapshot (not committed), release build, Linux VM, 2026-12-18 (round 37) |
| A program that prints 20,000 lines and then one 1,000,000-letter line, in the real window | — | Before D-093 (commit 1dcea74): **21.2 s** from F5 until the window had handled the end, with 558 window layouts over 8 ms (30–35 ms each). After (commit f731364): **0.35 s**, 8 layouts over 8 ms (the slowest 27 ms). From Kodevi's own notes (`program-basladi` to `program-bitti-tamam`). | Real installed window on a GitHub Windows runner, graphics card renderer, 2026-12-18 (round 38); installer job `Test-OutputTiming`, line in the job log and `pencere-olcumleri.txt` |
| Typing 200 keys into the code while a program prints without stopping, in the real window | Each key drawn within one frame (16 ms) | Before D-094 (commit 0557dc7): 67.1 ms on average from sending the key to the drawn code, the slowest 108 ms; Kodevi got each key 36–70 ms after it was sent; 395 window steps over 8 ms. After (commit 03784d3): 64.9 ms, the slowest 124 ms; Kodevi got each key 45–62 ms after it was sent; 43 steps over 8 ms. From Kodevi's getting the key to the drawn code: 10.8 ms before, 7.5 ms after. **Over the budget, and the wait is before Kodevi gets the key.** With nothing running, the same test is 1–2 ms. Round 40, one paragraph per output line (D-095, commits 39505da and 028e44b): fast printing 63–82 ms over three runs, and **37 ms with the software renderer** (the runner has no graphics card); a program that prints ten lines a second 13.4 ms before, 6–9.5 ms after; a program that only does sums 1.4–1.9 ms. | Real installed window on a GitHub Windows runner, graphics card renderer, 2026-12-18 (round 39); installer job `Test-KeyTiming 'cikti-akarken'`, lines in the job log |
| Cold start, memory at start, idle CPU | < 2 s, < 80 MB, ≈ 0 % | Real installed window on a GitHub Windows runner (4 cores), 2026-12-16: first start after install 2.2 s to a window, later starts 0.19–0.25 s; memory 99–103 MB in use (103–134 MB private); idle CPU 0 % of one core over 10 s. Also on 1 core: 0.19 s, 99 MB, 0 %. **Memory is about 20 MB over the budget.** 2026-12-17 (round 14), same runner: 96–101 MB with the graphics card renderer (97 MB with DX12 alone); **31 MB in use (11 MB private) with the software renderer**, window after 76 ms. So Kodevi itself is well under the budget; about 70 MB is the graphics card renderer (D-089). Round 15, start-up steps: Kodevi's own work 30–70 ms; a cold first start is the computer's fonts being read before the first picture, 2.9–3.9 s on the runner, now beside the window set-up (D-090); first start 4.0 s, later starts 0.28–0.32 s. Round 41 (D-096): the runner offers only Windows' software stand-in, so from the second start Kodevi draws in software by itself: **31 MB in use (12 MB private)**, first picture 59 ms after the new copy starts; the first start still uses the graphics card renderer (99 MB, 0.32 s) and finds this out 5 s in. Round 42 (D-097), cold start with the software renderer, first window of the job: **1.73 s with the fonts read ahead, 2.46 s without** (one run each, same order); a warm start with the graphics card renderer after it, 0.65–0.69 s. | Installer job, `packaging/e2e-update-test.ps1` step 1b; numbers in the job log and `pencere-olcumleri.txt` in the `kodevi-kurulum` artifact |
| Typing 200 keys while a program prints as fast as it can, after D-163 and D-164 | < 16 ms | 2.7 ms on average from sending the key to the drawn code with either renderer (was 59.6 ms with the graphics card renderer in the same job before D-163); 5–6 of 200 keys took 19–39 ms. With nothing running in the same job: 1.1–1.7 ms on average, 2–6 keys over 16 ms, about one each auto-save | installer job, real window, GitHub Windows runner, 2026-12-19 (round 108) |
| Kod önerileri, every key while the list is on (D-166) | < 16 ms | 0.1 ms on average, about 4 ms at worst in a 5,000-line program (the first word on a line reads the program's names; before they were kept for the line: 4.3 ms on average, 18 ms at worst). Drawing not included | `cargo test --release -p kodevi-ui suggestions_are_quick -- --ignored --nocapture`, Linux VM, 2026-12-22 |

Notes:
- The spike numbers include rasterizing the whole 1366×768 frame in software
  every time, which is the worst case.
- The canvas needs geometry caching and culling in M5 to be safe on weak PCs.
- An edit that changes how every later line is coloured (typing `'''` near
  the top of a big file) still redoes the rest of the file once.
- Performance pass (0.1.5 work, 2026-12-15): the flowchart is worked out
  only in Akış mode; the example pictures on Başlangıç are drawn once and
  kept (redrawn only for a new theme). Culling more of the flowchart while
  panning was not needed: drawing it is a small part of a frame.
- Real-window numbers (round 4): "window after" is the time from starting
  the program until Windows reports its window with a title, not until the
  first picture is fully drawn. The picture is checked a moment later (more
  than 300 colours, so not blank). The first start after install is slower
  because nothing is in the disk cache yet. The runner is a fast cloud
  machine; a school PC will be slower. One core is set with process
  affinity right after start, so the first few milliseconds still ran on
  all cores.
- Memory at start (about 100 MB) is over the 80 MB budget. Round 14 found
  why: with the software renderer the same window uses 31 MB, so about
  70 MB is the graphics card renderer (wgpu and Windows' graphics
  drivers; the cloud runner has no graphics card, so Windows draws with
  its software stand-in). Kept on purpose (D-089). The installer job now
  writes the software renderer's number on every run.
- Still not measured: anything on old hardware.
