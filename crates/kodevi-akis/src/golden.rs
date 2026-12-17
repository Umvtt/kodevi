//! Golden layout tests: the placed diagram of about twenty real programs is
//! written out as text in `golden/*.txt` and compared on every test run, so
//! a change to the layout shows up as a readable diff.
//!
//! After a deliberate layout change, write the files again with
//! `KODEVI_GOLDEN=write cargo test -p kodevi-akis golden` and look at the
//! diff before committing it.
//!
//! The same programs are also checked for things that must always hold:
//! symbols never overlap, and everything stays inside the picture.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::chart::{Diagram, chart};
use crate::layout::{Layout, Metrics, Words, layout};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("golden")
}

/// Every program the golden test covers: the example gallery, the correct
/// programs of the Hata Yardımcısı corpus, and a few extra programs that
/// show one kind of statement each.
fn programs() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (prefix, folder) in [
        ("ornek", root().join("examples")),
        ("dogru", root().join("tests/dogru-programlar")),
        ("ek", golden_dir().join("programlar")),
    ] {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(&folder)
            .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "py"))
            .collect();
        paths.sort();
        for path in paths {
            let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
            let source = std::fs::read_to_string(&path)
                .unwrap()
                .replace("\r\n", "\n");
            found.push((format!("{prefix}-{stem}"), source));
        }
    }
    found
}

/// A number rounded to one decimal, without a trailing ".0" fight between
/// platforms: `-0.0` prints as `0`.
fn n(value: f32) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    if rounded == 0.0 {
        "0".to_string()
    } else {
        format!("{rounded}")
    }
}

fn describe(diagram: &Diagram, l: &Layout, out: &mut String) {
    let _ = writeln!(
        out,
        "== {} ({} x {})",
        diagram.title,
        n(l.width),
        n(l.height)
    );
    for b in &l.boxes {
        let _ = write!(
            out,
            "box {} {:?} at {},{} size {}x{}: {}",
            b.node,
            diagram.nodes[b.node].shape,
            n(b.x),
            n(b.y),
            n(b.w),
            n(b.h),
            b.lines.join(" ↵ ")
        );
        if !b.note.is_empty() {
            let _ = write!(out, " (note: {})", b.note.join(" ↵ "));
        }
        out.push('\n');
    }
    for w in &l.wires {
        let points: Vec<String> = w
            .points
            .iter()
            .map(|&(x, y)| format!("{},{}", n(x), n(y)))
            .collect();
        let _ = writeln!(
            out,
            "wire{} {}",
            if w.arrow { " arrow" } else { "" },
            points.join(" ")
        );
    }
    for label in &l.labels {
        let _ = writeln!(out, "label {} at {},{}", label.text, n(label.x), n(label.y));
    }
    for s in &l.slots {
        let _ = writeln!(out, "slot {} at {},{}", s.slot, n(s.x), n(s.y));
    }
    for &(x, y) in &l.dots {
        let _ = writeln!(out, "dot {},{}", n(x), n(y));
    }
    for note in &l.notes {
        let _ = writeln!(
            out,
            "note {} {} at {},{} size {}x{}: {}",
            note.node,
            format!("{:?}", note.side).to_lowercase(),
            n(note.x),
            n(note.y),
            n(note.w),
            n(note.h),
            note.lines.join(" ↵ ")
        );
    }
}

/// Whether the straight line from `a` to `b` passes through the inside of
/// the rectangle (touching its border is fine).
fn crosses(a: (f32, f32), b: (f32, f32), x: f32, y: f32, w: f32, h: f32) -> bool {
    const EPS: f32 = 0.5;
    let (x0, x1) = (x + EPS, x + w - EPS);
    let (y0, y1) = (y + EPS, y + h - EPS);
    // Lines are horizontal or vertical.
    if (a.1 - b.1).abs() < 0.01 {
        let (l, r) = (a.0.min(b.0), a.0.max(b.0));
        a.1 > y0 && a.1 < y1 && r > x0 && l < x1
    } else {
        let (t, d) = (a.1.min(b.1), a.1.max(b.1));
        a.0 > x0 && a.0 < x1 && d > y0 && t < y1
    }
}

/// Rules every layout must follow, whatever the words.
fn check_rules(name: &str, diagram: &Diagram, l: &Layout) {
    const EPS: f32 = 0.5;
    let inside =
        |x: f32, y: f32| x >= -EPS && y >= -EPS && x <= l.width + EPS && y <= l.height + EPS;
    let at = format!("{name}: {}", diagram.title);
    assert_eq!(l.boxes.len(), diagram.nodes.len(), "{at}");
    for b in &l.boxes {
        assert!(
            b.w > 0.0 && b.h > 0.0,
            "{at}: symbol {} has no size",
            b.node
        );
        assert!(
            inside(b.x, b.y) && inside(b.x + b.w, b.y + b.h),
            "{at}: symbol {} sticks out of the picture",
            b.node
        );
    }
    for (i, a) in l.boxes.iter().enumerate() {
        for b in &l.boxes[i + 1..] {
            let w = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
            let h = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
            assert!(
                w <= EPS || h <= EPS,
                "{at}: symbols {} and {} overlap",
                a.node,
                b.node
            );
        }
    }
    for w in &l.wires {
        assert!(w.points.len() >= 2, "{at}: a line with one point");
        for &(x, y) in &w.points {
            assert!(inside(x, y), "{at}: a line leaves the picture at {x},{y}");
        }
    }
    // No line runs through a symbol: lines start and end on a symbol's
    // border, never cross its inside.
    for w in &l.wires {
        for pair in w.points.windows(2) {
            for b in &l.boxes {
                assert!(
                    !crosses(pair[0], pair[1], b.x, b.y, b.w, b.h),
                    "{at}: the line {:?} crosses symbol {} ({})",
                    w.points,
                    b.node,
                    diagram.nodes[b.node].turkish
                );
            }
        }
    }
    for label in &l.labels {
        assert!(
            inside(label.x, label.y),
            "{at}: label {} is outside",
            label.text
        );
    }
    for s in &l.slots {
        assert!(inside(s.x, s.y), "{at}: a + button is outside");
    }
    for (i, note) in l.notes.iter().enumerate() {
        let who = format!("{at}: the note of symbol {}", note.node);
        assert!(
            inside(note.x, note.y) && inside(note.x + note.w, note.y + note.h),
            "{who} sticks out of the picture"
        );
        let overlaps = |x: f32, y: f32, w: f32, h: f32| {
            let ow = (note.x + note.w).min(x + w) - note.x.max(x);
            let oh = (note.y + note.h).min(y + h) - note.y.max(y);
            ow > EPS && oh > EPS
        };
        for b in &l.boxes {
            assert!(
                !overlaps(b.x, b.y, b.w, b.h),
                "{who} covers symbol {}",
                b.node
            );
        }
        for other in &l.notes[i + 1..] {
            assert!(
                !overlaps(other.x, other.y, other.w, other.h),
                "{who} covers the note of symbol {}",
                other.node
            );
        }
        for w in &l.wires {
            for pair in w.points.windows(2) {
                assert!(
                    !crosses(pair[0], pair[1], note.x, note.y, note.w, note.h),
                    "{who} ({},{} {}x{}) is crossed by the line {:?}",
                    note.x,
                    note.y,
                    note.w,
                    note.h,
                    pair
                );
            }
        }
        for s in &l.slots {
            assert!(
                !(s.x > note.x && s.x < note.x + note.w && s.y > note.y && s.y < note.y + note.h),
                "{who} covers a + button"
            );
        }
        for other in &l.notes {
            if other.node != note.node {
                assert!(
                    !crosses(other.link[0], other.link[1], note.x, note.y, note.w, note.h),
                    "{who} is crossed by another note's line"
                );
            }
        }
        for label in &l.labels {
            assert!(
                !(label.x >= note.x
                    && label.x < note.x + note.w
                    && label.y >= note.y
                    && label.y < note.y + note.h),
                "{who} covers the label {}",
                label.text
            );
        }
    }
}

#[test]
fn golden_layouts_match() {
    let write = std::env::var("KODEVI_GOLDEN").is_ok_and(|v| v == "write");
    let programs = programs();
    assert!(
        programs.len() >= 20,
        "only {} programs for the golden test",
        programs.len()
    );
    let mut changed = Vec::new();
    for (name, source) in &programs {
        let c = chart(source);
        let mut text = format!(
            "# {name}: placed flowchart, Türkçe words. Written by the golden test; \
             see crates/kodevi-akis/src/golden.rs.\n"
        );
        for diagram in &c.diagrams {
            let l = layout(diagram, Words::Turkish, Metrics::default());
            check_rules(name, diagram, &l);
            check_rules(
                name,
                diagram,
                &layout(diagram, Words::Python, Metrics::default()),
            );
            describe(diagram, &l, &mut text);
        }
        let path = golden_dir().join(format!("{name}.txt"));
        if write {
            std::fs::write(&path, &text).unwrap();
            continue;
        }
        let expected = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        if expected != text {
            let first = expected
                .lines()
                .zip(text.lines())
                .find(|(a, b)| a != b)
                .map(|(a, b)| format!("\n  was: {a}\n  now: {b}"))
                .unwrap_or_else(|| " (a different number of lines)".to_string());
            changed.push(format!("{name}{first}"));
        }
    }
    assert!(
        changed.is_empty(),
        "the layout changed for {} program(s). If that was meant, run \
         KODEVI_GOLDEN=write cargo test -p kodevi-akis golden and check the diff.\n{}",
        changed.len(),
        changed.join("\n")
    );
}

/// The page height the split goldens use: short enough that most example
/// programs need two or three pages.
const PAGE: f32 = 600.0;

/// Tall diagrams cut into pages: what each page holds is written to
/// `golden/sayfalar/*.txt`, and every page must follow the rules.
#[test]
fn golden_page_splits_match() {
    let write = std::env::var("KODEVI_GOLDEN").is_ok_and(|v| v == "write");
    let folder = golden_dir().join("sayfalar");
    if write {
        std::fs::create_dir_all(&folder).unwrap();
    }
    let mut changed = Vec::new();
    let mut split_any = 0;
    for (name, source) in &programs() {
        let c = chart(source);
        let diagram = &c.diagrams[0];
        let l = layout(diagram, Words::Turkish, Metrics::default());
        let pages = crate::pages::split(&l, PAGE, PAGE);
        if pages.len() < 2 {
            continue;
        }
        split_any += 1;
        let mut text = format!(
            "# {name}: the main diagram cut into pages of at most {PAGE}. Written by \
             the golden test; see crates/kodevi-akis/src/golden.rs.\n"
        );
        let mut seen = Vec::new();
        for (i, page) in pages.iter().enumerate() {
            let at = format!("{name}, page {}", i + 1);
            check_page(&at, page);
            let _ = writeln!(text, "-- page {} of {}", i + 1, pages.len());
            describe(diagram, page, &mut text);
            for c in &page.connectors {
                let _ = writeln!(text, "connector {} at {},{}", c.number, n(c.x), n(c.y));
            }
            seen.extend(page.boxes.iter().map(|b| b.node));
            let numbers: Vec<usize> = page.connectors.iter().map(|c| c.number).collect();
            let expected: Vec<usize> = match i {
                0 => vec![1],
                _ if i + 1 == pages.len() => vec![i],
                _ => vec![i, i + 1],
            };
            assert_eq!(numbers, expected, "{at}: Bağlantı numbers");
        }
        seen.sort();
        assert_eq!(
            seen,
            (0..diagram.nodes.len()).collect::<Vec<_>>(),
            "{name}: every symbol on exactly one page"
        );
        let path = folder.join(format!("{name}.txt"));
        if write {
            std::fs::write(&path, &text).unwrap();
            continue;
        }
        let expected = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        if expected != text {
            changed.push(name.clone());
        }
    }
    assert!(
        split_any >= 5,
        "only {split_any} programs were cut into pages"
    );
    assert!(
        changed.is_empty(),
        "the page split changed for {}. If that was meant, run \
         KODEVI_GOLDEN=write cargo test -p kodevi-akis golden and check the diff.",
        changed.join(", ")
    );
}

/// Rules for one page: everything inside it, nothing on a Bağlantı circle,
/// and each circle sitting on a line.
fn check_page(at: &str, l: &Layout) {
    const EPS: f32 = 0.5;
    let inside =
        |x: f32, y: f32| x >= -EPS && y >= -EPS && x <= l.width + EPS && y <= l.height + EPS;
    for b in &l.boxes {
        assert!(
            inside(b.x, b.y) && inside(b.x + b.w, b.y + b.h),
            "{at}: symbol {} is cut off",
            b.node
        );
    }
    for note in &l.notes {
        assert!(
            inside(note.x, note.y) && inside(note.x + note.w, note.y + note.h),
            "{at}: a note is cut off"
        );
    }
    for w in &l.wires {
        assert!(w.points.len() >= 2, "{at}: a line with one point");
        for &(x, y) in &w.points {
            assert!(inside(x, y), "{at}: a line leaves the page at {x},{y}");
        }
    }
    let r = crate::layout::CONNECTOR_RADIUS;
    for c in &l.connectors {
        assert!(
            inside(c.x - r, c.y - r) && inside(c.x + r, c.y + r),
            "{at}: circle cut off"
        );
        for b in &l.boxes {
            let near_x = c.x + r > b.x && c.x - r < b.x + b.w;
            let near_y = c.y + r > b.y && c.y - r < b.y + b.h;
            assert!(
                !(near_x && near_y),
                "{at}: circle {} on symbol {}",
                c.number,
                b.node
            );
        }
        let on_line = l.wires.iter().any(|w| {
            w.points
                .iter()
                .any(|p| (p.0 - c.x).abs() < EPS && ((p.1 - c.y).abs() - r).abs() < EPS)
        });
        assert!(
            on_line,
            "{at}: circle {} is not at the end of a line",
            c.number
        );
    }
}

/// The layout of a 200-symbol program must take under 150 ms in a release
/// build (the goal in docs/PERFORMANS.md). A debug build is many times
/// slower, so there it only has to stay under 2 s, which still catches a
/// layout that suddenly grows much slower.
#[test]
fn a_200_symbol_layout_is_fast() {
    let code = crate::tests::big_program(200);
    let c = chart(&code);
    let symbols: usize = c.diagrams.iter().map(|d| d.nodes.len()).sum();
    assert!(symbols >= 200, "only {symbols} symbols");
    let limit = if cfg!(debug_assertions) {
        std::time::Duration::from_secs(2)
    } else {
        std::time::Duration::from_millis(150)
    };
    // The best of three runs, so a busy test machine doesn't fail it.
    let best = (0..3)
        .map(|_| {
            let t = std::time::Instant::now();
            for d in &c.diagrams {
                let _ = layout(d, Words::Turkish, Metrics::default());
            }
            t.elapsed()
        })
        .min()
        .unwrap();
    assert!(
        best < limit,
        "{symbols} symbols took {best:?} (limit {limit:?})"
    );
}

/// A very long program (5,000 symbols, about 5,700 lines) is turned into a
/// flowchart, chart and layout together, in under 250 ms in a release
/// build; it takes about 12 ms here, so this only catches a big slowdown.
/// A debug build only has to stay under 10 s.
#[test]
fn a_5000_symbol_program_charts_in_time() {
    let code = crate::tests::big_program(5000);
    let limit = if cfg!(debug_assertions) {
        std::time::Duration::from_secs(10)
    } else {
        std::time::Duration::from_millis(250)
    };
    let mut symbols = 0;
    let best = (0..3)
        .map(|_| {
            let t = std::time::Instant::now();
            let c = chart(&code);
            for d in &c.diagrams {
                let _ = layout(d, Words::Turkish, Metrics::default());
            }
            symbols = c.diagrams.iter().map(|d| d.nodes.len()).sum();
            t.elapsed()
        })
        .min()
        .unwrap();
    assert!(symbols >= 5000, "only {symbols} symbols");
    assert!(
        best < limit,
        "{symbols} symbols took {best:?} (limit {limit:?})"
    );
}
