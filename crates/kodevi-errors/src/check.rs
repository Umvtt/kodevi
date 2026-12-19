//! `kodevi rules test`: checks every rule file, then runs each rule's
//! example program and makes sure the rule really explains it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use kodevi_runner::{BUSY_AFTER, Event, MEMORY_LIMIT, PythonError, Run, Spec};

use crate::rule::{self, BUILT_IN, Compiled, Kind};
use crate::{DETECTORS, OWN_CLASS, UNKNOWN};

/// What the check found.
#[derive(Debug, Default)]
pub struct Report {
    pub rules: usize,
    pub examples: usize,
    pub problems: Vec<String>,
}

/// Checks that need no Python: every file reads, every placeholder can be
/// filled, every detector exists, every text is there.
pub fn rules() -> Report {
    let (rules, problems) = rule::all();
    let mut report = Report {
        rules: rules.len(),
        ..Report::default()
    };
    for problem in problems {
        report
            .problems
            .push(format!("{}: {}", problem.file, problem.reason));
    }
    for compiled in rules {
        for problem in check_rule(compiled) {
            report
                .problems
                .push(format!("{}: {problem}", compiled.rule.id));
        }
    }
    for id in [UNKNOWN, OWN_CLASS] {
        if !rules.iter().any(|r| r.rule.id == id) {
            report.problems.push(format!("{id}: the file is missing"));
        }
    }
    report
}

fn check_rule(compiled: &Compiled) -> Vec<String> {
    let rule = &compiled.rule;
    let mut problems = Vec::new();
    let mut known: BTreeSet<&str> = BUILT_IN.iter().copied().collect();
    if let Some(regex) = &compiled.regex {
        known.extend(regex.capture_names().flatten());
    }
    if let Some(detector) = &rule.detector {
        match DETECTORS.iter().find(|(name, _)| name == detector) {
            Some((_, adds)) => known.extend(adds.iter().copied()),
            None => problems.push(format!("unknown detector \"{detector}\"")),
        }
    }
    for text in rule.texts() {
        for name in rule::placeholders(text) {
            if !known.contains(name) {
                problems.push(format!("{{{name}}} is never filled"));
            }
        }
    }
    for (field, text) in [
        ("title", &rule.title),
        ("ne_oldu", &rule.ne_oldu),
        ("neden", &rule.neden),
    ] {
        if text.trim().is_empty() {
            problems.push(format!("{field} is empty"));
        }
    }
    // Hata Defteri keeps no code, so it shows `defter` in place of a title
    // with a gap in it; a title that only starts with a line number reads
    // "Bir satırın…" there and needs none (D-109).
    let line_first = rule
        .title
        .strip_prefix('{')
        .and_then(|rest| rest.split_once("}. "))
        .is_some_and(|(_, rest)| rule::placeholders(rest).is_empty());
    match &rule.defter {
        Some(name) if name.trim().is_empty() || !rule::placeholders(name).is_empty() => {
            problems.push("defter must be plain words, with no {placeholder}".into());
        }
        None if !rule::placeholders(&rule.title).is_empty() && !line_first => {
            problems.push("a title with a {placeholder} needs a defter name".into());
        }
        _ => {}
    }
    // The notebook's "Ne yapabilirsin?" is the first step; when that one
    // needs the real error, `defter_ipucu` says it in plain words (D-131).
    let first_needs_error = rule
        .ne_yapmali
        .first()
        .is_some_and(|step| !rule::placeholders(step).is_empty());
    match &rule.defter_neden {
        Some(text) if text.trim().is_empty() || !rule::placeholders(text).is_empty() => {
            problems.push("defter_neden must be plain words, with no {placeholder}".into());
        }
        None if !rule::placeholders(&rule.neden).is_empty() => {
            problems.push("a neden with a {placeholder} needs a defter_neden".into());
        }
        _ => {}
    }
    match &rule.defter_ipucu {
        Some(tip) if tip.trim().is_empty() || !rule::placeholders(tip).is_empty() => {
            problems.push("defter_ipucu must be plain words, with no {placeholder}".into());
        }
        None if first_needs_error => {
            problems.push("a first step with a {placeholder} needs a defter_ipucu".into());
        }
        _ => {}
    }
    if rule.ne_yapmali.is_empty() || rule.ne_yapmali.iter().any(|s| s.trim().is_empty()) {
        problems.push("ne_yapmali needs at least one step, none empty".into());
    }
    if rule.kind == Kind::Runtime {
        let special = rule.id == UNKNOWN || rule.id == OWN_CLASS;
        if rule.exception.is_none() && !special {
            problems.push("a runtime rule needs exception".into());
        }
        if rule.ornek.is_none() && !rule.generic && !special {
            problems.push("needs an ornek that triggers it".into());
        }
    }
    if rule.yanlis.is_some() != rule.dogru.is_some() {
        problems.push("yanlis and dogru go together".into());
    }
    problems
}

/// Runs every rule's example with `python` in folders under `work`, and
/// checks that each built-in exception class has a generic rule.
pub fn examples(python: &Path, work: &Path) -> Report {
    let (rules, _) = rule::all();
    let mut report = Report::default();

    match exception_classes(python) {
        Ok(classes) => {
            for class in classes {
                let covered = rules.iter().any(|r| {
                    r.rule.generic
                        && r.rule.kind == Kind::Runtime
                        && r.rule.exception.as_deref() == Some(class.as_str())
                });
                if !covered {
                    report
                        .problems
                        .push(format!("{class}: no generic rule (rules/genel/...)"));
                }
            }
        }
        Err(e) => report
            .problems
            .push(format!("could not list Python's exception classes: {e}")),
    }

    for compiled in rules {
        let rule = &compiled.rule;
        let Some(code) = &rule.ornek else {
            continue;
        };
        if rule.kind != Kind::Runtime {
            continue;
        }
        report.examples += 1;
        let folder = work.join(rule.id.replace('/', "-"));
        match run_example(python, &folder, code, &rule.ornek_dosyalar) {
            Err(e) => report
                .problems
                .push(format!("{}: the example could not run: {e}", rule.id)),
            Ok(None) => report
                .problems
                .push(format!("{}: the example ran without an error", rule.id)),
            Ok(Some(error)) => {
                let card = crate::explain(&error, Some(&folder), Some(code));
                if card.rule != rule.id {
                    report.problems.push(format!(
                        "{}: the example was explained by {} ({}: {})",
                        rule.id, card.rule, error.kind, error.message
                    ));
                } else if card.line == 0 {
                    report
                        .problems
                        .push(format!("{}: the card has no line", rule.id));
                }
            }
        }
    }
    report
}

const EXAMPLE_FILE: &str = "ornek.py";

fn run_example(
    python: &Path,
    folder: &Path,
    code: &str,
    files: &std::collections::BTreeMap<String, String>,
) -> std::io::Result<Option<PythonError>> {
    run_program(python, folder, code, files, &[])
}

/// Runs `code` as `ornek.py` in a fresh `folder` with `files` next to it,
/// answering `input()` with `input` line by line, and returns the error it
/// ended with, if any. For the rule examples and the test corpora.
pub fn run_program(
    python: &Path,
    folder: &Path,
    code: &str,
    files: &std::collections::BTreeMap<String, String>,
    input: &[&str],
) -> std::io::Result<Option<PythonError>> {
    if folder.exists() {
        std::fs::remove_dir_all(folder)?;
    }
    std::fs::create_dir_all(folder)?;
    let file = folder.join(EXAMPLE_FILE);
    std::fs::write(&file, code)?;
    for (name, text) in files {
        std::fs::write(folder.join(name), text)?;
    }
    let wrapper = kodevi_runner::write_wrapper(&folder.join(".kodevi"))?;
    let (mut run, mut events) = Run::start(&Spec {
        python: python.to_path_buf(),
        wrapper,
        file,
        memory_limit: MEMORY_LIMIT,
        busy_after: BUSY_AFTER,
        step: false,
        check: false,
    })?;
    // Every answer goes in at once; after the last one `input()` sees the
    // end of the input.
    for line in input {
        run.send_line(line)?;
    }
    run.end_input();
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut found = None;
    while Instant::now() < deadline {
        match events.try_recv() {
            Ok(Event::Error(error)) => found = Some(error),
            Ok(Event::Exited(_)) => return Ok(found),
            Ok(_) => {}
            Err(e) if e.is_closed() => return Ok(found),
            Err(_) => std::thread::sleep(Duration::from_millis(5)),
        }
    }
    run.stop();
    Err(std::io::Error::other("it ran for more than 30 seconds"))
}

/// The exception classes Python itself defines, by name.
fn exception_classes(python: &Path) -> std::io::Result<Vec<String>> {
    let output = Command::new(python)
        .args([
            "-I",
            "-c",
            "import builtins\n\
             for n, v in vars(builtins).items():\n    \
             if isinstance(v, type) and issubclass(v, BaseException) \
             and not n.startswith('_') and v.__name__ == n:\n        print(n)",
        ])
        .output()?;
    if !output.status.success() {
        return Err(std::io::Error::other(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_string)
        .collect())
}

/// The Python to run examples with: `KODEVI_TEST_PYTHON`, else the one
/// Kodevi itself would use.
pub fn python() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("KODEVI_TEST_PYTHON") {
        return Some(path.into());
    }
    let exe = std::env::current_exe().ok();
    kodevi_runner::find_python(exe.as_deref().and_then(Path::parent)).map(|p| p.path)
}

/// Both checks, as `kodevi rules test` runs them.
pub fn everything() -> Report {
    let mut report = rules();
    let Some(python) = python() else {
        report
            .problems
            .push("Python was not found: set KODEVI_TEST_PYTHON or put it on the PATH".into());
        return report;
    };
    let work = work_folder();
    let examples = examples(&python, &work);
    let _ = std::fs::remove_dir_all(&work);
    report.examples = examples.examples;
    report.problems.extend(examples.problems);
    report
}

/// A folder for the examples' files under the system temp folder.
pub fn work_folder() -> PathBuf {
    std::env::temp_dir().join(format!("kodevi-kural-ornekleri-{}", std::process::id()))
}
