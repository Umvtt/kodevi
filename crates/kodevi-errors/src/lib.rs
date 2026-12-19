//! Hata Yardımcısı: turns a Python error into a card in plain Turkish that
//! says where the problem is, why it happened and what to do.
//!
//! Knowledge lives in rule files (`rules/<category>/<id>.toml`), embedded
//! in the binary; see `docs/KURAL-YAZMA.md`. Checks that need logic are
//! detectors in [`detect`]. Everything here works offline and instantly.

pub mod check;
mod detect;
mod fix;
pub mod rule;
pub mod similar;

use std::collections::HashMap;
use std::path::Path;

use kodevi_runner::{Frame, PythonError};

pub use detect::DETECTORS;
pub use fix::{Fix, fix};
pub use rule::{Kind, Level, Severity};

/// What a rule sees.
pub struct Situation<'a> {
    pub error: &'a PythonError,
    /// The student's frame: the last one in the student's own files.
    pub frame: Option<&'a Frame>,
    /// The text of the failing part of the line, when Python knows it.
    pub expression: Option<String>,
    /// The source of the student's file, when Kodevi has it.
    pub source: Option<&'a str>,
    /// The rule's message groups.
    pub captures: HashMap<String, String>,
}

/// An explained error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    /// The rule that explained it.
    pub rule: String,
    pub severity: Severity,
    pub title: String,
    pub ne_oldu: String,
    pub neden: String,
    pub ne_yapmali: Vec<String>,
    pub yanlis: Option<String>,
    pub dogru: Option<String>,
    /// Only a generic card for the error's class matched: Kodevi says it
    /// has no special explanation yet.
    pub generic: bool,
    /// Where: the student's file name, line and the failing columns
    /// (characters from 1; 0 when unknown).
    pub file: String,
    /// The same file's full path, to find it among the open files.
    pub file_path: String,
    pub line: u32,
    pub column: u32,
    pub end_column: u32,
    /// For an error inside a function: how the program got there, in words.
    pub path: Option<String>,
    /// The name the card suggests in place of a wrong one (`print` for
    /// `Print`), when the rule found one.
    pub suggestion: Option<String>,
}

/// The rule id used when nothing else matched.
pub const UNKNOWN: &str = "genel/bilinmeyen";
/// For an exception class the student's program defines.
pub const OWN_CLASS: &str = "genel/kendi-hatasi";

/// Explains `error`. `folder` is the student's project folder (frames
/// outside it, such as the standard library's, are not "theirs");
/// `source` is the text of the file that failed, if Kodevi has it.
pub fn explain(error: &PythonError, folder: Option<&Path>, source: Option<&str>) -> Card {
    let frame = student_frame(error, folder);
    let expression = frame.and_then(failing_part);
    let mut situation = Situation {
        error,
        frame,
        expression,
        source,
        captures: HashMap::new(),
    };
    let (rules, _) = rule::all();

    let classes: Vec<&str> = if error.classes.is_empty() {
        vec![error.kind.as_str()]
    } else {
        error.classes.iter().map(String::as_str).collect()
    };
    let mut chosen = None;
    'classes: for (depth, class) in classes.iter().enumerate() {
        // A class the program made itself: its parents' rules would guess.
        if depth == 0 && !error.builtin {
            break;
        }
        for generic in [false, true] {
            for compiled in rules.iter().filter(|r| {
                r.rule.kind == Kind::Runtime
                    && r.rule.generic == generic
                    && r.rule.exception.as_deref() == Some(class)
            }) {
                if let Some(card) = try_rule(compiled, &mut situation) {
                    chosen = Some(card);
                    break 'classes;
                }
            }
        }
    }
    let mut card = chosen.unwrap_or_else(|| {
        let id = if error.builtin { UNKNOWN } else { OWN_CLASS };
        rules
            .iter()
            .find(|r| r.rule.id == id)
            .and_then(|r| try_rule(r, &mut situation))
            .unwrap_or_else(|| last_resort(error))
    });
    if let Some(frame) = frame {
        card.file = file_name(&frame.file);
        card.file_path.clone_from(&frame.file);
        card.line = frame.line;
        card.column = frame.column;
        card.end_column = if frame.end_line == frame.line {
            frame.end_column
        } else {
            0
        };
    } else if error.line > 0 {
        card.line = error.line;
        card.column = error.column;
        card.end_column = if error.end_line == error.line {
            error.end_column
        } else {
            0
        };
    }
    card.path = call_path(error, folder);
    card
}

fn try_rule(compiled: &rule::Compiled, s: &mut Situation<'_>) -> Option<Card> {
    let rule = &compiled.rule;
    s.captures.clear();
    if let Some(regex) = &compiled.regex {
        let found = regex.captures(&s.error.message)?;
        for name in regex.capture_names().flatten() {
            if let Some(value) = found.name(name) {
                s.captures
                    .insert(name.to_string(), value.as_str().to_string());
            }
        }
    }
    let mut values = built_in_values(s);
    values.extend(
        s.captures
            .iter()
            .map(|(name, value)| (name.clone(), shown_value(value))),
    );
    if let Some(detector) = &rule.detector {
        values.extend(detect::run(detector, s)?);
    }
    let fill = |text: &str| rule::fill(text, &values);
    Some(Card {
        rule: rule.id.clone(),
        severity: rule.severity,
        title: fill(&rule.title)?,
        ne_oldu: fill(&rule.ne_oldu)?,
        neden: fill(&rule.neden)?,
        ne_yapmali: rule
            .ne_yapmali
            .iter()
            .map(|step| fill(step))
            .collect::<Option<_>>()?,
        yanlis: rule.yanlis.clone(),
        dogru: rule.dogru.clone(),
        generic: rule.generic || rule.id == UNKNOWN,
        file: String::new(),
        file_path: String::new(),
        line: 0,
        column: 0,
        end_column: 0,
        path: None,
        suggestion: values.get("oneri").cloned(),
    })
}

/// The most letters of a value taken from Python's message that a card
/// shows; the whole message stays under "Python'un kendi mesajı".
const SHOWN_VALUE: usize = 40;

/// `value` cut to [`SHOWN_VALUE`] letters with "…", keeping its quotes, so a
/// very long input does not stretch the card's title.
fn shown_value(value: &str) -> String {
    let letters = value.chars().count();
    if letters <= SHOWN_VALUE {
        return value.to_string();
    }
    let quote = value
        .chars()
        .next()
        .filter(|q| (*q == '\'' || *q == '"') && value.ends_with(*q));
    match quote {
        Some(q) => {
            let inner: String = value.chars().skip(1).take(SHOWN_VALUE - 3).collect();
            format!("{q}{inner}…{q}")
        }
        None => {
            let start: String = value.chars().take(SHOWN_VALUE - 1).collect();
            format!("{start}…")
        }
    }
}

fn built_in_values(s: &Situation<'_>) -> HashMap<String, String> {
    let mut values = HashMap::from([
        ("mesaj".to_string(), s.error.message.clone()),
        ("hata".to_string(), s.error.kind.clone()),
    ]);
    if let Some(frame) = s.frame {
        values.insert("satir".into(), frame.line.to_string());
        values.insert("dosya".into(), file_name(&frame.file));
        values.insert("fonksiyon".into(), frame.function.clone());
        values.insert("kod".into(), frame.code.trim().to_string());
    } else if s.error.line > 0 {
        values.insert("satir".into(), s.error.line.to_string());
    }
    if let Some(expression) = &s.expression {
        values.insert("ifade".into(), expression.clone());
    }
    values
}

/// Used only if even the unknown-error rule file is missing.
fn last_resort(error: &PythonError) -> Card {
    Card {
        rule: UNKNOWN.to_string(),
        severity: Severity::Hata,
        title: error.kind.clone(),
        ne_oldu: error.message.clone(),
        neden: String::new(),
        ne_yapmali: Vec::new(),
        yanlis: None,
        dogru: None,
        generic: true,
        file: String::new(),
        file_path: String::new(),
        line: 0,
        column: 0,
        end_column: 0,
        path: None,
        suggestion: None,
    }
}

fn is_students(frame: &Frame, folder: Option<&Path>) -> bool {
    match folder {
        Some(folder) => Path::new(&frame.file).starts_with(folder),
        None => true,
    }
}

/// The last frame in the student's own files, else the last frame.
fn student_frame<'a>(error: &'a PythonError, folder: Option<&Path>) -> Option<&'a Frame> {
    error
        .frames
        .iter()
        .rev()
        .find(|f| is_students(f, folder))
        .or(error.frames.last())
}

/// The failing part of the line, from the frame's columns.
fn failing_part(frame: &Frame) -> Option<String> {
    if frame.column == 0 || frame.end_line != frame.line || frame.end_column <= frame.column {
        return None;
    }
    // `code` is the line without its leading spaces; columns count from
    // the start of the real line.
    let line = source_line(frame)?;
    let start = usize::try_from(frame.column - 1).ok()?;
    let end = usize::try_from(frame.end_column - 1).ok()?;
    let part: String = line.chars().skip(start).take(end - start).collect();
    (!part.trim().is_empty()).then(|| part.trim().to_string())
}

fn source_line(frame: &Frame) -> Option<String> {
    let text = std::fs::read_to_string(&frame.file).ok()?;
    let line = text
        .lines()
        .nth(usize::try_from(frame.line).ok()?.checked_sub(1)?)?;
    Some(line.to_string())
}

fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}

/// "`main.py` 12. satırda `toplam()` çağrıldı, hata onun içinde,
/// `ogrenci.py` 5. satırda oldu."
fn call_path(error: &PythonError, folder: Option<&Path>) -> Option<String> {
    let own: Vec<&Frame> = error
        .frames
        .iter()
        .filter(|f| is_students(f, folder))
        .collect();
    let [.., caller, failing] = own.as_slice() else {
        return None;
    };
    Some(format!(
        "{} {}. satırda {}() çağrıldı; hata onun içinde, {} {}. satırda oldu.",
        file_name(&caller.file),
        caller.line,
        failing.function,
        file_name(&failing.file),
        failing.line
    ))
}

#[cfg(test)]
mod tests;
