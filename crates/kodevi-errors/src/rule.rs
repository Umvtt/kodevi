//! Rule files: what they hold, how they are read, and how their texts are
//! filled in.

use std::collections::HashMap;
use std::sync::OnceLock;

use regex_lite::Regex;
use serde::Deserialize;

mod files {
    include!(concat!(env!("OUT_DIR"), "/rule_files.rs"));
}

/// When a rule applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// The program crashed with an exception.
    Runtime,
    /// Python could not read the code (M4: also while typing).
    Syntax,
    /// Found by reading the code without running it (M4).
    Static,
    /// The program runs but probably does the wrong thing (M4).
    Behavior,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Hata,
    Uyari,
    Ipucu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    #[default]
    Baslangic,
    Orta,
}

/// One rule file, as written.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub kind: Kind,
    pub severity: Severity,
    #[serde(default)]
    pub level: Level,
    /// For runtime rules: the exception class (or a parent class).
    #[serde(default)]
    pub exception: Option<String>,
    /// Must match the whole message; named groups become placeholders.
    #[serde(default)]
    pub message_regex: Option<String>,
    /// A check written in Rust that adds placeholders; when it finds
    /// nothing, the rule does not apply.
    #[serde(default)]
    pub detector: Option<String>,
    /// The card for every error of `exception` that no other rule explains.
    #[serde(default)]
    pub generic: bool,
    /// Rules for the same class are tried highest first (a precise rule
    /// before a broad one for the same message); equal ones in file order.
    #[serde(default)]
    pub priority: i32,
    pub title: String,
    /// The name in Hata Defteri, which keeps no code: needed when `title`
    /// has a placeholder, so the notebook never shows "'…'" (D-109).
    #[serde(default)]
    pub defter: Option<String>,
    /// The step Hata Defteri shows, when the first step has a
    /// placeholder: plain words that fit any error of this kind (D-131).
    #[serde(default)]
    pub defter_ipucu: Option<String>,
    /// The "Neden oldu?" Hata Defteri shows, when `neden` has a
    /// placeholder: the same reason in plain words (D-132).
    #[serde(default)]
    pub defter_neden: Option<String>,
    pub ne_oldu: String,
    pub neden: String,
    pub ne_yapmali: Vec<String>,
    #[serde(default)]
    pub yanlis: Option<String>,
    #[serde(default)]
    pub dogru: Option<String>,
    /// A program that triggers this rule; `kodevi rules test` runs it.
    #[serde(default)]
    pub ornek: Option<String>,
    /// Other files the example needs next to it, by name.
    #[serde(default)]
    pub ornek_dosyalar: std::collections::BTreeMap<String, String>,
}

/// A rule ready to match.
#[derive(Debug)]
pub struct Compiled {
    pub rule: Rule,
    pub regex: Option<Regex>,
}

/// A rule file that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub file: String,
    pub reason: String,
}

/// Placeholders every runtime card can use.
pub const BUILT_IN: &[&str] = &[
    "satir",
    "dosya",
    "fonksiyon",
    "kod",
    "mesaj",
    "hata",
    "ifade",
];

/// Every rule that could be read, in file order, and the files that could
/// not. Reading happens once.
pub fn all() -> &'static (Vec<Compiled>, Vec<Problem>) {
    static RULES: OnceLock<(Vec<Compiled>, Vec<Problem>)> = OnceLock::new();
    RULES.get_or_init(|| load(files::RULE_FILES))
}

pub fn load(files: &[(&str, &str)]) -> (Vec<Compiled>, Vec<Problem>) {
    let mut rules = Vec::new();
    let mut problems = Vec::new();
    for (file, text) in files {
        let problem = |reason: String| Problem {
            file: (*file).to_string(),
            reason,
        };
        let rule: Rule = match toml::from_str(text) {
            Ok(rule) => rule,
            Err(e) => {
                problems.push(problem(e.to_string()));
                continue;
            }
        };
        let expected = file.trim_end_matches(".toml");
        if rule.id != expected {
            problems.push(problem(format!(
                "id is \"{}\" but the file says \"{expected}\"",
                rule.id
            )));
            continue;
        }
        let regex = match &rule.message_regex {
            None => None,
            Some(pattern) => match Regex::new(&format!("^(?s:{pattern})$")) {
                Ok(regex) => Some(regex),
                Err(e) => {
                    problems.push(problem(format!("message_regex: {e}")));
                    continue;
                }
            },
        };
        rules.push(Compiled { rule, regex });
    }
    // Stable: equal priorities keep file order.
    rules.sort_by_key(|r| std::cmp::Reverse(r.rule.priority));
    (rules, problems)
}

/// Every `{name}` in a text.
pub fn placeholders(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            break;
        };
        let name = &after[..end];
        if !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            found.push(name);
        }
        rest = &after[end + 1..];
    }
    found
}

/// Fills `{name}`s; `None` when one has no value, so a half-filled card is
/// never shown.
pub fn fill(text: &str, values: &HashMap<String, String>) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) if placeholders(&rest[start..start + end + 2]).len() == 1 => {
                let name = &after[..end];
                out.push_str(values.get(name)?);
                rest = &after[end + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Some(out)
}

impl Rule {
    /// Every text a student sees, for filling and checking.
    pub fn texts(&self) -> Vec<&str> {
        let mut texts = vec![self.title.as_str(), &self.ne_oldu, &self.neden];
        texts.extend(self.ne_yapmali.iter().map(String::as_str));
        texts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_found_and_filled() {
        assert_eq!(
            placeholders("'{ad}' {satir}. satırda {x}"),
            ["ad", "satir", "x"]
        );
        assert_eq!(placeholders("sozluk = {'a': 1} ve {}"), Vec::<&str>::new());
        let values = HashMap::from([("ad".to_string(), "toplm".to_string())]);
        assert_eq!(
            fill("'{ad}' yok; {'a': 1}", &values).as_deref(),
            Some("'toplm' yok; {'a': 1}")
        );
        assert_eq!(fill("{oneri}", &values), None);
    }

    #[test]
    fn a_bad_file_is_reported_not_loaded() {
        let (rules, problems) = load(&[
            (
                "a/b.toml",
                "id = \"a/b\"\nkind = \"runtime\"\nseverity = \"hata\"\ntitle = \"t\"\nne_oldu = \"o\"\nneden = \"n\"\nne_yapmali = [\"y\"]\n",
            ),
            (
                "a/c.toml",
                "id = \"a/yanlis\"\nkind = \"runtime\"\nseverity = \"hata\"\ntitle = \"t\"\nne_oldu = \"o\"\nneden = \"n\"\nne_yapmali = [\"y\"]\n",
            ),
            ("a/d.toml", "id = \"a/d\"\nkind = \"uydurma\"\n"),
        ]);
        assert_eq!(rules.len(), 1);
        assert_eq!(problems.len(), 2);
    }
}
