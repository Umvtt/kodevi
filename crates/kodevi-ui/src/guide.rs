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
    /// Turkish words a student may search with: "eğer", "yazdır".
    pub aranan: Vec<String>,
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
/// a Turkish search word, names starting with it, then words of the other
/// fields that start with it, then any place it appears (only when nothing
/// starts with it). A query of several words that is not found as a whole
/// matches entries holding every word (see D-105). An empty query lists
/// them all.
pub fn search(query: &str) -> Vec<usize> {
    let query = fold_case(query.trim());
    if query.is_empty() {
        return (0..entries().len()).collect();
    }
    let words: Vec<&str> = query.split_whitespace().collect();
    let mut scored: Vec<(u8, usize)> = entries()
        .iter()
        .enumerate()
        .filter_map(|(index, e)| {
            let name = fold_case(&e.ad);
            let wanted: Vec<String> = e.aranan.iter().map(|w| fold_case(w)).collect();
            let summary = fold_case(&format!("{} {} {}", e.ozet, e.tur, e.kullanim));
            let more = fold_case(&e.aciklama);
            let score = if name == query {
                0
            } else if wanted.contains(&query) {
                1
            } else if name.starts_with(&query) {
                2
            } else if wanted.iter().any(|w| starts_a_word(w, &query)) {
                3
            } else if name.contains(&query) {
                4
            } else if starts_a_word(&summary, &query) {
                5
            } else if starts_a_word(&more, &query) {
                6
            } else if summary.contains(&query) || wanted.iter().any(|w| w.contains(&query)) {
                7
            } else if more.contains(&query) {
                8
            } else if words.len() > 1 && {
                let all = format!("{name} {} {summary} {more}", wanted.join(" "));
                words.iter().all(|word| starts_a_word(&all, word))
            } {
                9
            } else {
                return None;
            };
            Some((score, index))
        })
        .collect();
    scored.sort();
    // Found inside other words only ("eğer" in "değer"): kept only when
    // nothing better was found.
    if scored.first().is_some_and(|&(score, _)| score <= 6) {
        scored.retain(|&(score, _)| !(7..=8).contains(&score));
    }
    scored.into_iter().map(|(_, index)| index).collect()
}

/// Whether `part` appears in `text` at the start of a word.
fn starts_a_word(text: &str, part: &str) -> bool {
    text.match_indices(part).any(|(at, _)| {
        text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric())
    })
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
            for word in &e.aranan {
                assert_eq!(word.trim(), word, "{}: spaces around {word}", e.ad);
                assert!(!word.is_empty(), "{}: empty search word", e.ad);
            }
            for other in &e.ilgili {
                assert!(find(other).is_some(), "{}: no entry {other}", e.ad);
            }
        }
    }

    /// The hover card shows only the summary (D-053), so the usual trap of
    /// these words is in it, not only in the panel (D-117).
    #[test]
    fn the_hover_summary_holds_the_usual_trap() {
        for (word, trap) in [
            ("range", "dahil değil"),
            ("randint", "ikisi de dahil"),
            ("append", "döndürmez"),
            ("sort", "döndürmez"),
            ("==", "tek = "),
            ("input", "metin"),
        ] {
            let entry = &entries()[find(word).unwrap()];
            assert!(entry.ozet.contains(trap), "{word}: {}", entry.ozet);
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
        // Turkish words a student types: a search word comes first, and a
        // word inside another ("eğer" in "değer") comes after.
        for (query, entry) in [
            ("eğer", "if"),
            ("yazdır", "print"),
            ("klavye", "input"),
            ("uzunluk", "len"),
            ("liste", "list"),
            ("kare kök", "math"),
            ("aralık", "range"),
            ("rastgele", "random"),
        ] {
            assert_eq!(first(query), Some(entry), "{query}");
        }
        assert!(search("eğer").iter().all(|&i| entries()[i].ad != "return"));
        assert!(search("kök").iter().any(|&i| entries()[i].ad == "math"));
        // Several words are found together.
        assert!(
            search("liste ekle")
                .iter()
                .any(|&i| entries()[i].ad == "append")
        );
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
            // The entry shows each typed line after its question, as the
            // Çıktı panel does; Python's own output has none of them.
            let mut expected = expected.replace("\r\n", "\n");
            for line in input.lines() {
                expected = expected.replacen(&format!("{line}\n"), "", 1);
            }
            if !out.status.success() || !stderr.is_empty() || stdout != expected {
                problems.push(format!(
                    "{}: printed {stdout:?}, expected {expected:?} {stderr}",
                    e.ad
                ));
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// Everyday words a student types for loops find the right entry
    /// first (D-155).
    #[test]
    fn everyday_loop_words_find_their_entry() {
        let first = |q: &str| search(q).first().map(|&i| entries()[i].ad.as_str());
        assert_eq!(first("kaç kere"), Some("range"));
        assert_eq!(first("kaç kez"), Some("range"));
        assert_eq!(first("1'den 10'a"), Some("range"));
        assert_eq!(first("sonsuz döngü"), Some("while"));
        assert_eq!(first("döngü bitmiyor"), Some("while"));
        assert_eq!(first("atla"), Some("continue"));
        assert_eq!(first("listeyi dolaş"), Some("for"));
        assert_eq!(first("metin mi sayı mı"), Some("type"));
        assert_eq!(first("yan yana yaz"), Some("print"));
        assert!(search("tekrar et").len() >= 2);
    }
}
