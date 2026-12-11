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
| Cold start, memory at start, idle CPU | < 2 s, < 80 MB, ≈ 0 % | Not measured yet (no real window in this environment) | — |

Notes:
- The spike numbers include rasterizing the whole 1366×768 frame in software
  every time, which is the worst case.
- The canvas needs geometry caching and culling in M5 to be safe on weak PCs.
- An edit that changes how every later line is coloured (typing `'''` near
  the top of a big file) still redoes the rest of the file once.
