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
