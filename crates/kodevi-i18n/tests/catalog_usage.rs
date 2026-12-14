//! Checks that the code and the Turkish catalog agree:
//!
//! - every key used with `t!(...)` exists in `locales/tr.toml`,
//! - every key in the catalog is used somewhere,
//! - the placeholders passed in the code are exactly the ones in the text.
//!
//! The scan reads the `src` folders of every crate except this one (whose
//! own tests and examples would otherwise count as real use).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use kodevi_i18n::catalog::{catalog, placeholders};

/// One `t!(...)` call found in the source code.
#[derive(Debug)]
struct Usage {
    key: String,
    args: BTreeSet<String>,
    location: String,
}

#[test]
fn code_and_catalog_agree() {
    let usages = scan_workspace();
    let mut problems = Vec::new();
    let mut used: BTreeMap<&str, usize> = BTreeMap::new();

    for usage in &usages {
        *used.entry(usage.key.as_str()).or_default() += 1;
        let Some(text) = catalog().get(&usage.key) else {
            problems.push(format!(
                "{}: key `{}` is missing from tr.toml",
                usage.location, usage.key
            ));
            continue;
        };
        let expected = placeholders(text).expect("checked when the catalog is parsed");
        if expected != usage.args {
            problems.push(format!(
                "{}: key `{}` needs placeholders {:?} but the code gives {:?}",
                usage.location, usage.key, expected, usage.args
            ));
        }
    }
    for (key, _) in catalog().entries() {
        if !used.contains_key(key) {
            problems.push(format!("tr.toml: key `{key}` is never used in the code"));
        }
    }
    assert!(
        problems.is_empty(),
        "text catalog problems:\n{}",
        problems.join("\n")
    );
}

#[test]
fn scanner_reads_calls() {
    let source = r#"
        let a = t!("bir.anahtar");
        let b = t!(
            "iki.anahtar",
            ad = isim, satir = f(1, 2),
        );
        // A `t!(` inside a string must not count: "t!(\"yok\")"
        if c == '"' || c == '\'' { f::<'a>(); }
        let c = t!("uc.anahtar");
    "#;
    let found = scan_source(source, "test.rs");
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(found[2].key, "uc.anahtar");
    assert_eq!(found[0].key, "bir.anahtar");
    assert!(found[0].args.is_empty());
    assert_eq!(found[1].key, "iki.anahtar");
    assert_eq!(found[1].args.iter().collect::<Vec<_>>(), ["ad", "satir"]);
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scan_workspace() -> Vec<Usage> {
    let crates = workspace_root().join("crates");
    let mut usages = Vec::new();
    let mut entries: Vec<_> = fs::read_dir(&crates)
        .expect("crates folder")
        .flatten()
        .collect();
    entries.sort_by_key(|e| e.path());
    for entry in entries {
        if entry.file_name() == "kodevi-i18n" {
            continue;
        }
        let src = entry.path().join("src");
        if src.is_dir() {
            scan_dir(&src, &mut usages);
        }
    }
    usages
}

fn scan_dir(dir: &Path, usages: &mut Vec<Usage>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .expect("readable folder")
        .flatten()
        .collect();
    entries.sort_by_key(|e| e.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            scan_dir(&path, usages);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let source = fs::read_to_string(&path).expect("readable source file");
            usages.extend(scan_source(&source, &path.display().to_string()));
        }
    }
}

/// Finds `t!("key")` and `t!("key", name = value, ...)` calls.
///
/// This is a small hand-written scanner, not a Rust parser: it skips string
/// literals and comments, and splits the arguments on top-level commas. The
/// keys must be literal strings, which the `t!` macro enforces anyway.
fn scan_source(source: &str, file: &str) -> Vec<Usage> {
    let bytes = source.as_bytes();
    let mut usages = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => i = skip_string(bytes, i),
            b'\'' => i = skip_char(source, i),
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b't' if source[i..].starts_with("t!(") && (i == 0 || !is_ident_byte(bytes[i - 1])) => {
                let line = source[..i].matches('\n').count() + 1;
                let (usage, end) = read_call(source, i + 3, format!("{file}:{line}"));
                usages.extend(usage);
                i = end;
            }
            _ => i += 1,
        }
    }
    usages
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Returns the index just after the char literal (`'"'`, `'\''`) that starts
/// at `start`, or just after the quote when it starts a lifetime (`'a`).
fn skip_char(source: &str, start: usize) -> usize {
    let rest = &source[start + 1..];
    let len = if let Some(escaped) = rest.strip_prefix('\\') {
        escaped.find('\'').map(|end| end + 1)
    } else {
        rest.chars()
            .next()
            .filter(|c| rest[c.len_utf8()..].starts_with('\''))
            .map(char::len_utf8)
    };
    len.map_or(start + 1, |len| start + 1 + len + 1)
}

/// Returns the index just after the string literal that starts at `start`.
fn skip_string(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    i
}

/// Reads the arguments of a `t!(` call whose arguments start at `start`.
fn read_call(source: &str, start: usize, location: String) -> (Option<Usage>, usize) {
    let bytes = source.as_bytes();
    let mut depth = 1;
    let mut i = start;
    let mut parts = Vec::new();
    let mut part_start = start;
    while i < bytes.len() && depth > 0 {
        match bytes[i] {
            b'"' => {
                i = skip_string(bytes, i);
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    parts.push(&source[part_start..i]);
                }
            }
            b',' if depth == 1 => {
                parts.push(&source[part_start..i]);
                part_start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    let mut parts = parts.into_iter().map(str::trim).filter(|p| !p.is_empty());
    let Some(key) = parts
        .next()
        .and_then(|k| k.strip_prefix('"')?.strip_suffix('"'))
    else {
        return (None, i);
    };
    let args = parts
        .filter_map(|p| p.split_once('=').map(|(name, _)| name.trim().to_string()))
        .collect();
    (
        Some(Usage {
            key: key.to_string(),
            args,
            location,
        }),
        i,
    )
}
