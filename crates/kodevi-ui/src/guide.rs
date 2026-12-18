//! Python Rehberi: a short Turkish reference of Python's keywords,
//! built-ins and common methods, kept in `rehber.toml` and built into the
//! program, so it works without the internet.
//!
//! Every entry's example is run by the tests, and its output must match
//! what the entry says it prints.

use std::sync::OnceLock;

use kodevi_i18n::fold_case;
use serde::Deserialize;

const DATA: &str = include_str!("../rehber.toml");

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Entry {
    /// The word as written in code: `print`, `append`, `//`.
    pub ad: String,
    /// "fonksiyon", "anahtar kelime", "liste metodu"…
    pub tur: String,
    /// How it is written: `liste.append(eleman)`.
    pub kullanim: String,
    /// One line on what it does.
    pub ozet: String,
    /// One or two sentences more.
    pub aciklama: String,
    /// A small program that uses it.
    pub ornek: String,
    /// What is typed for the example's `input()`s, if any.
    pub girdi: Option<String>,
    /// What the example prints. `None` for examples that open a window.
    pub cikti: Option<String>,
    /// The example opens a window (turtle) and prints nothing.
    pub pencere: bool,
    /// Other entries worth reading, by `ad`.
    pub ilgili: Vec<String>,
}

#[derive(Deserialize)]
struct File {
    madde: Vec<Entry>,
}

/// Every entry, in the file's order.
pub fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        toml::from_str::<File>(DATA)
            .map(|file| file.madde)
            .unwrap_or_default()
    })
}

/// The entry for a word as written in code.
pub fn find(word: &str) -> Option<usize> {
    entries().iter().position(|e| e.ad == word)
}

/// Entries matching what the student typed, best first: the name itself,
/// names starting with it, names containing it, then the other fields.
/// An empty query lists them all.
pub fn search(query: &str) -> Vec<usize> {
    let query = fold_case(query.trim());
    if query.is_empty() {
        return (0..entries().len()).collect();
    }
    let mut scored: Vec<(u8, usize)> = entries()
        .iter()
        .enumerate()
        .filter_map(|(index, e)| {
            let name = fold_case(&e.ad);
            let score = if name == query {
                0
            } else if name.starts_with(&query) {
                1
            } else if name.contains(&query) {
                2
            } else if fold_case(&e.ozet).contains(&query)
                || fold_case(&e.tur).contains(&query)
                || fold_case(&e.kullanim).contains(&query)
            {
                3
            } else if fold_case(&e.aciklama).contains(&query) {
                4
            } else {
                return None;
            };
            Some((score, index))
        })
        .collect();
    scored.sort();
    scored.into_iter().map(|(_, index)| index).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guide_has_about_a_hundred_complete_entries() {
        let all = entries();
        assert!(all.len() >= 100, "only {} entries", all.len());
        let mut names = std::collections::HashSet::new();
        for e in all {
            assert!(names.insert(e.ad.as_str()), "{} twice", e.ad);
            for (field, value) in [
                ("tur", &e.tur),
                ("kullanim", &e.kullanim),
                ("ozet", &e.ozet),
                ("aciklama", &e.aciklama),
                ("ornek", &e.ornek),
            ] {
                assert!(!value.trim().is_empty(), "{}: empty {field}", e.ad);
            }
            assert!(
                e.cikti.is_some() != e.pencere,
                "{}: needs cikti or pencere",
                e.ad
            );
        }
        for e in all {
            for other in &e.ilgili {
                assert!(find(other).is_some(), "{}: no entry {other}", e.ad);
            }
        }
    }

    /// The Rehber panel is sized for 42 characters (`GUIDE_WIDTH` in
    /// view/panels.rs), so no example has to scroll sideways.
    #[test]
    fn every_example_fits_the_panel() {
        for e in entries() {
            for line in e.ornek.lines().chain(e.kullanim.lines()) {
                let length = line.chars().count();
                assert!(length <= 42, "{}: {length} characters: {line}", e.ad);
            }
        }
    }

    #[test]
    fn search_puts_the_name_first_and_folds_turkish_letters() {
        let first = |q: &str| search(q).first().map(|&i| entries()[i].ad.as_str());
        assert_eq!(first("print"), Some("print"));
        assert_eq!(first("PRİNT"), Some("print"));
        assert_eq!(first("app"), Some("append"));
        // Words of the summary find entries too.
        assert!(search("karekök").iter().any(|&i| entries()[i].ad == "math"));
        assert!(search("zzzz").is_empty());
        assert_eq!(search("").len(), entries().len());
    }

    /// Runs every example and compares what it prints.
    #[test]
    fn every_example_prints_what_its_entry_says() {
        use std::io::Write;
        use std::process::{Command, Stdio};

        let python = kodevi_errors::check::python().expect("this test needs Python");
        let mut problems = Vec::new();
        for (index, e) in entries().iter().enumerate() {
            let Some(expected) = &e.cikti else { continue };
            let dir =
                std::env::temp_dir().join(format!("kodevi-rehber-{}-{index}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let file = dir.join("ornek.py");
            std::fs::write(&file, &e.ornek).unwrap();
            // The same flags as the runner: `-I` ignores PYTHON* variables,
            // so UTF-8 output (Turkish letters on Windows) needs `-X utf8`.
            let mut child = Command::new(&python)
                .args(["-I", "-X", "utf8"])
                .arg(&file)
                .current_dir(&dir)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let input = e.girdi.clone().unwrap_or_default();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(input.as_bytes())
                .unwrap();
            let out = child.wait_with_output().unwrap();
            let _ = std::fs::remove_dir_all(&dir);
            let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
            let stderr = String::from_utf8_lossy(&out.stderr);
            let expected = expected.replace("\r\n", "\n");
            if !out.status.success() || !stderr.is_empty() || stdout != expected {
                problems.push(format!(
                    "{}: printed {stdout:?}, expected {expected:?} {stderr}",
                    e.ad
                ));
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }
}
