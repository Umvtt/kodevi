//! The test corpora: real-looking student programs.
//!
//! - `tests/hata-corpus/*.py` each crash, and the first line names the rule
//!   that must explain it: `# beklenen: calisma-zamani/liste-sinir`.
//! - `tests/dogru-programlar/*.py` and `examples/*.py` are correct and must
//!   run without an error.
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
    cases.extend(programs("examples"));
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
