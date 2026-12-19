//! The test corpora: real-looking student programs.
//!
//! - `tests/hata-corpus/*.py` each crash, and the first line names the rule
//!   that must explain it: `# beklenen: calisma-zamani/liste-sinir`.
//! - `tests/dogru-programlar/*.py` and `examples/*.py` are correct and must
//!   run without an error (the examples that open a window are run by
//!   kodevi-runner's tests instead).
//!
//! Lines `# girdi: ...` are typed for `input()`, in order.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kodevi_errors::check;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn programs(dir: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = std::fs::read_dir(root().join(dir))
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "py"))
        .map(|path| {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&path).unwrap())
        })
        .collect();
    found.sort();
    found
}

fn header<'a>(code: &'a str, key: &str) -> Vec<&'a str> {
    code.lines()
        .filter_map(|line| line.strip_prefix(key))
        .map(|rest| rest.strip_prefix(' ').unwrap_or(rest))
        .collect()
}

/// Whether `code` imports `turtle` or `tkinter`.
fn opens_a_window(code: &str) -> bool {
    code.lines().any(|line| {
        let words: Vec<&str> = line.split_whitespace().collect();
        matches!(words.as_slice(), ["import" | "from", module, ..] if ["turtle", "tkinter"].contains(module))
    })
}

fn python() -> PathBuf {
    check::python().expect("the corpus tests need Python on the PATH")
}

fn work(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("kodevi-corpus-{}-{name}", std::process::id()))
}

#[test]
fn every_crash_in_the_corpus_gets_its_rule() {
    let python = python();
    let cases = programs("tests/hata-corpus");
    assert!(cases.len() >= 30, "only {} programs", cases.len());
    let mut problems = Vec::new();
    for (name, code) in &cases {
        let Some(expected) = header(code, "# beklenen:").first().copied() else {
            problems.push(format!("{name}: no `# beklenen:` line"));
            continue;
        };
        let folder = work(name);
        let input = header(code, "# girdi:");
        match check::run_program(&python, &folder, code, &BTreeMap::new(), &input) {
            Ok(Some(error)) => {
                let card = kodevi_errors::explain(&error, Some(&folder), Some(code));
                if card.rule != expected {
                    problems.push(format!(
                        "{name}: explained by {} instead of {expected} ({}: {})",
                        card.rule, error.kind, error.message
                    ));
                }
                if card.line == 0 || card.title.is_empty() {
                    problems.push(format!("{name}: the card has no line or title"));
                }
            }
            Ok(None) => problems.push(format!("{name}: it ran without an error")),
            Err(e) => problems.push(format!("{name}: could not run: {e}")),
        }
        let _ = std::fs::remove_dir_all(&folder);
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn correct_programs_run_without_an_error() {
    let python = python();
    let mut cases = programs("tests/dogru-programlar");
    assert!(cases.len() >= 10, "only {} programs", cases.len());
    // Examples that open a window wait for it to close; the runner's tests
    // run those with a window that closes itself.
    cases.extend(
        programs("examples")
            .into_iter()
            .filter(|(_, code)| !opens_a_window(code)),
    );
    let mut problems = Vec::new();
    for (name, code) in &cases {
        let folder = work(name);
        let mut input = header(code, "# girdi:");
        let numbers: Vec<String> = (1..=100).map(|n| n.to_string()).collect();
        if input.is_empty() {
            // The examples ask for numbers (the guessing game until it is
            // right): 1, 2, 3...
            input = numbers.iter().map(String::as_str).collect();
        }
        match check::run_program(&python, &folder, code, &BTreeMap::new(), &input) {
            Ok(None) => {}
            Ok(Some(error)) => {
                problems.push(format!("{name}: {}: {}", error.kind, error.message));
            }
            Err(e) => problems.push(format!("{name}: could not run: {e}")),
        }
        let _ = std::fs::remove_dir_all(&folder);
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Every "Düzelt" fix the corpus gets must take its error away: after the
/// fix, Python either runs the program or stops somewhere else.
#[test]
fn every_fix_removes_its_error() {
    let python = python();
    let mut fixed = 0;
    let mut problems = Vec::new();
    for (name, code) in programs("tests/hata-corpus") {
        let folder = work(&format!("duzelt-{name}"));
        let input = header(&code, "# girdi:");
        let Ok(Some(error)) = check::run_program(&python, &folder, &code, &BTreeMap::new(), &input)
        else {
            continue;
        };
        let card = kodevi_errors::explain(&error, Some(&folder), Some(&code));
        let Some(fix) = kodevi_errors::fix(&card, &code) else {
            let _ = std::fs::remove_dir_all(&folder);
            continue;
        };
        fixed += 1;
        let mut lines: Vec<&str> = code.lines().collect();
        lines[fix.line as usize - 1] = &fix.after;
        let new = lines.join("\n") + "\n";
        match check::run_program(&python, &folder, &new, &BTreeMap::new(), &input) {
            Ok(Some(after))
                if after.kind == error.kind
                    && after.message == error.message
                    && after.line == error.line =>
            {
                problems.push(format!("{name}: still {}: {}", after.kind, after.message));
            }
            Ok(_) => {}
            Err(e) => problems.push(format!("{name}: could not run: {e}")),
        }
        let _ = std::fs::remove_dir_all(&folder);
    }
    assert!(fixed >= 40, "only {fixed} programs got a fix");
    assert!(problems.is_empty(), "{problems:#?}");
}

/// These rules' "Yanlış" and "Doğru" examples are whole programs: the
/// first shows that very error and the second runs (D-137). Most other
/// examples show only the key lines, so they are not run.
#[test]
fn whole_program_examples_show_their_error_and_its_fix() {
    const WHOLE: [&str; 8] = [
        "calisma-zamani/isim-tanimsiz",
        "calisma-zamani/int-donusum",
        "calisma-zamani/int-donusum-bos",
        "calisma-zamani/float-donusum",
        "calisma-zamani/float-donusum-bos",
        "calisma-zamani/liste-bos",
        "calisma-zamani/anahtar-yok",
        "calisma-zamani/listede-yok-bul",
    ];
    let python = python();
    let (rules, _) = kodevi_errors::rule::all();
    let mut problems = Vec::new();
    for id in WHOLE {
        let rule = &rules.iter().find(|r| r.rule.id == id).unwrap().rule;
        let (Some(wrong), Some(right)) = (&rule.yanlis, &rule.dogru) else {
            problems.push(format!("{id}: no yanlis and dogru"));
            continue;
        };
        let folder = work(&format!("ornek-{}", id.replace('/', "-")));
        let wrong = format!("{wrong}\n");
        match check::run_program(&python, &folder, &wrong, &BTreeMap::new(), &[]) {
            Ok(Some(error)) => {
                let card = kodevi_errors::explain(&error, Some(&folder), Some(&wrong));
                if card.rule != id {
                    problems.push(format!("{id}: yanlis gets {}", card.rule));
                }
            }
            Ok(None) => problems.push(format!("{id}: yanlis runs without an error")),
            Err(e) => problems.push(format!("{id}: could not run: {e}")),
        }
        let right = format!("{right}\n");
        match check::run_program(&python, &folder, &right, &BTreeMap::new(), &[]) {
            Ok(None) => {}
            Ok(Some(error)) => problems.push(format!(
                "{id}: dogru stops with {}: {}",
                error.kind, error.message
            )),
            Err(e) => problems.push(format!("{id}: could not run: {e}")),
        }
        let _ = std::fs::remove_dir_all(&folder);
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A name that differs from a defined one only in upper and lower case
/// gets a Düzelt fix that changes just that name, at the columns Python
/// gives (D-153).
#[test]
fn a_wrong_case_name_is_fixed_where_python_points() {
    let python = python();
    let cases = [
        ("Print(\"Merhaba\")\n", "print(\"Merhaba\")"),
        (
            "toplam = 3\nprint(\"Toplam:\", Toplam + 1)\n",
            "print(\"Toplam:\", toplam + 1)",
        ),
        ("def selam():\n    print(\"Selam\")\nSelam()\n", "selam()"),
    ];
    for (i, (code, after)) in cases.iter().enumerate() {
        let folder = work(&format!("buyuk-harf-duzelt-{i}"));
        let error = check::run_program(&python, &folder, code, &BTreeMap::new(), &[])
            .expect("python runs")
            .expect("an error");
        let card = kodevi_errors::explain(&error, Some(&folder), Some(code));
        assert_eq!(card.rule, "calisma-zamani/isim-buyuk-harf", "{code}");
        let fix = kodevi_errors::fix(&card, code).expect("a fix");
        assert_eq!(fix.after, *after, "{code}");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
