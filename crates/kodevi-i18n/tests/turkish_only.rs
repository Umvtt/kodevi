//! Students see only Turkish. Two checks keep English out of the app:
//!
//! - no text in `locales/tr.toml` (every screen, update message, dialog
//!   and export label comes from there) uses a common English word;
//! - the interface code does not build reasons for error messages out of
//!   English sentences (`Err("the copy stopped")` would show as
//!   "Panoya kopyalanamadı: the copy stopped").
//!
//! Python code, key names (Enter, Tab), product names (Python, Word, Docs)
//! and anything in quotes, backticks or `{placeholders}` are allowed.

use std::fs;
use std::path::{Path, PathBuf};

use kodevi_i18n::catalog::catalog;

/// Common English words that are not also Turkish words. "Program", "not",
/// "no" (numara) and "for" (in Python text) are left out on purpose.
const ENGLISH: &[&str] = &[
    "the",
    "and",
    "you",
    "your",
    "file",
    "files",
    "error",
    "errors",
    "click",
    "open",
    "save",
    "cancel",
    "settings",
    "please",
    "with",
    "update",
    "download",
    "loading",
    "failed",
    "warning",
    "select",
    "copy",
    "paste",
    "delete",
    "new",
    "run",
    "stop",
    "stopped",
    "close",
    "search",
    "find",
    "replace",
    "help",
    "about",
    "version",
    "button",
    "yes",
    "is",
    "are",
    "this",
    "that",
    "from",
    "done",
    "back",
    "next",
    "previous",
    "start",
    "finish",
    "exit",
    "quit",
    "undo",
    "redo",
    "show",
    "hide",
    "window",
    "line",
    "lines",
    "column",
    "code",
    "output",
    "value",
    "name",
    "type",
    "empty",
    "unknown",
    "invalid",
    "missing",
    "found",
    "success",
    "check",
    "ready",
    "restart",
    "install",
    "uninstall",
    "remove",
    "keep",
    "discard",
    "could",
    "cannot",
    "without",
    "thread",
    "picture",
    "broken",
    "data",
    "will",
    "have",
    "has",
    "was",
    "were",
    "been",
    "of",
    "to",
];

/// Catalog keys whose text is a Python program, not a sentence.
fn is_code(key: &str) -> bool {
    key.ends_with("-kod")
}

/// The text without what may be English: quoted or back-ticked parts and
/// placeholders.
fn prose(text: &str) -> String {
    let mut out = String::new();
    let mut closing: Option<char> = None;
    for c in text.chars() {
        match closing {
            Some(end) if c == end => closing = None,
            Some(_) => {}
            None => match c {
                '`' => closing = Some('`'),
                '"' => closing = Some('"'),
                '“' => closing = Some('”'),
                '{' => closing = Some('}'),
                _ => out.push(c),
            },
        }
    }
    out
}

/// The English words in `text`, lowercased.
fn english_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphabetic())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .filter(|word| ENGLISH.contains(&word.as_str()))
        .collect()
}

#[test]
fn the_catalog_has_no_english() {
    let problems: Vec<String> = catalog()
        .entries()
        .filter(|(key, _)| !is_code(key))
        .filter_map(|(key, text)| {
            let words = english_words(&prose(text));
            (!words.is_empty()).then(|| format!("{key}: {words:?} in {text:?}"))
        })
        .collect();
    assert!(
        problems.is_empty(),
        "English in tr.toml:\n{}",
        problems.join("\n")
    );
}

#[test]
fn error_reasons_in_the_interface_are_not_english() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../kodevi-ui/src");
    let mut problems = Vec::new();
    for file in rust_files(&root) {
        let source = fs::read_to_string(&file).expect("readable source");
        // Unit tests at the end of a file are not shown to students.
        let code = source.split("\n#[cfg(test)]").next().unwrap_or("");
        for (index, line) in code.lines().enumerate() {
            let reason = line.contains("Err(") || line.contains("ok_or");
            if !reason {
                continue;
            }
            for literal in literals(line) {
                let words = english_words(&literal);
                if words.len() >= 2 || (words.len() == 1 && literal.contains(' ')) {
                    problems.push(format!("{}:{}: {literal:?}", file.display(), index + 1));
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "English error reasons (use t! or crate::internal_problem()):\n{}",
        problems.join("\n")
    );
}

#[test]
fn the_checks_see_english() {
    assert_eq!(english_words("Dosya kaydedildi."), Vec::<String>::new());
    assert_eq!(english_words("The file was saved"), ["the", "file", "was"]);
    assert_eq!(prose("`print` ile \"hello world\" yaz {ad}"), " ile  yaz ");
    assert_eq!(
        literals(r#"Err("the copy stopped".into()), "x\"y""#),
        ["the copy stopped", "x\\\"y"]
    );
}

/// The string literals on one line of Rust.
fn literals(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    let mut escaped = false;
    for c in line.chars() {
        match &mut current {
            Some(text) => {
                if escaped {
                    text.push(c);
                    escaped = false;
                } else if c == '\\' {
                    text.push(c);
                    escaped = true;
                } else if c == '"' {
                    out.push(current.take().unwrap_or_default());
                } else {
                    text.push(c);
                }
            }
            None if c == '"' => current = Some(String::new()),
            None => {}
        }
    }
    out
}

fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).expect("readable folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    files.sort();
    files
}
