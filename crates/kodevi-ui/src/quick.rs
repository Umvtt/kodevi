//! Hızlı dene: one line of Python run in the limited runner, with a short
//! history (see D-071).
//!
//! Each line runs on its own, in a new limited process: a value it gives
//! is shown with `repr`, like Python's own prompt. Nothing is remembered
//! between lines, and `input()` cannot be answered.

use std::collections::VecDeque;
use std::path::Path;
use std::time::Duration;

use kodevi_runner::{Ending, Finished, Spec};

/// How many lines the history keeps.
pub const HISTORY: usize = 20;
/// A line gets this long before it is stopped.
pub const TIME_LIMIT: Duration = Duration::from_secs(3);
/// More printed than this stops the line.
pub const MAX_OUTPUT: usize = 10_000;
/// A line longer than this is not run.
pub const MAX_LINE: usize = 2_000;

/// What one line did.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// It ended without an error; what it printed, the value last.
    Printed(String),
    /// It stopped with an error: Kodevi's short Turkish title for it,
    /// Python's class name, and for a `NameError` the unknown name.
    Error {
        output: String,
        title: String,
        kind: String,
        unknown: Option<String>,
    },
    /// It touches files or the computer; it was not run.
    Risky,
    TimedOut,
    TooMuchOutput,
    MemoryLimit,
    /// It called `input()`.
    WantsInput,
    /// It could not be started (no Python, no run folder).
    Failed(String),
}

/// One line of the history.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub code: String,
    pub outcome: Outcome,
}

/// The tab's state.
#[derive(Debug, Default)]
pub struct Quick {
    /// What is typed in the box.
    pub input: String,
    /// Oldest first, at most [`HISTORY`].
    pub history: VecDeque<Entry>,
    /// A line is running; the box waits.
    pub running: bool,
    /// Tells a late result from the current one.
    pub generation: u64,
}

impl Quick {
    pub fn push(&mut self, entry: Entry) {
        self.history.push_back(entry);
        while self.history.len() > HISTORY {
            self.history.pop_front();
        }
    }
}

/// The script that runs `code`: tried as an expression first (its value
/// shown with `repr` unless it is `None`), then as one line of Python's own
/// prompt (so `x = 5; x + 1` shows 6), else as plain statements.
pub fn script(code: &str) -> String {
    format!(
        "_kod = \"{}\"\n\
         _yer = {{\"__name__\": \"__main__\", \"__builtins__\": __builtins__}}\n\
         try:\n    _derlenmis = compile(_kod, \"<hizli-dene>\", \"eval\")\n\
         except SyntaxError:\n    _derlenmis = None\n\
         if _derlenmis is None:\n    \
         try:\n        _satir = compile(_kod, \"<hizli-dene>\", \"single\")\n    \
         except SyntaxError:\n        _satir = compile(_kod, \"<hizli-dene>\", \"exec\")\n    \
         exec(_satir, _yer)\n\
         else:\n    _deger = eval(_derlenmis, _yer)\n    if _deger is not None:\n        print(repr(_deger))\n",
        escape(code)
    )
}

/// `code` as the inside of a Python string in double quotes, ASCII only,
/// so the file reads the same with any encoding.
fn escape(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    for c in code.chars() {
        if c.is_ascii_graphic() && c != '\\' && c != '"' || c == ' ' {
            out.push(c);
        } else {
            out.push_str(&format!("\\U{:08x}", u32::from(c)));
        }
    }
    out
}

/// Runs `code` in the limited runner. Blocking.
pub fn run(code: &str, python: &Path, wrapper: &Path, file: &Path) -> Outcome {
    if let Err(e) = std::fs::write(file, script(code)) {
        return Outcome::Failed(crate::reason::io(&e));
    }
    let spec = Spec {
        python: python.to_path_buf(),
        wrapper: wrapper.to_path_buf(),
        file: file.to_path_buf(),
        memory_limit: kodevi_runner::MEMORY_LIMIT,
        busy_after: kodevi_runner::BUSY_AFTER,
        step: false,
        // No prompt from input(): it is refused anyway.
        check: true,
    };
    match kodevi_runner::run_to_end(&spec, &[], TIME_LIMIT, MAX_OUTPUT) {
        Ok(finished) => judge(code, &finished),
        Err(e) => Outcome::Failed(crate::reason::io(&e)),
    }
}

/// What `finished` means for the student.
pub fn judge(code: &str, finished: &Finished) -> Outcome {
    match finished.ending {
        Ending::TimedOut => return Outcome::TimedOut,
        Ending::TooMuchOutput => return Outcome::TooMuchOutput,
        Ending::MemoryLimit => return Outcome::MemoryLimit,
        Ending::Finished => {}
    }
    if finished.wanted_more_input(0) {
        return Outcome::WantsInput;
    }
    let output = finished.output.trim_end_matches('\n').to_string();
    match &finished.error {
        Some(error) => Outcome::Error {
            output,
            title: kodevi_errors::explain(&own_frames(error), None, Some(code)).title,
            kind: error.kind.clone(),
            unknown: unknown_name(&error.kind, &error.message),
        },
        None => Outcome::Printed(output),
    }
}

/// The error with only the typed line's own frames: a syntax error then
/// points at the typed line, not at the script that compiles it, so the
/// rules that read the line (`eğer` for `if`) find it (D-140).
fn own_frames(error: &kodevi_runner::PythonError) -> kodevi_runner::PythonError {
    let mut error = error.clone();
    error.frames.retain(|frame| frame.file == "<hizli-dene>");
    error
}

/// The name in a `NameError`'s message: `name 'x' is not defined`.
fn unknown_name(kind: &str, message: &str) -> Option<String> {
    if kind != "NameError" {
        return None;
    }
    let (name, _) = message.strip_prefix("name '")?.split_once('\'')?;
    is_name(name).then(|| name.to_string())
}

fn is_name(word: &str) -> bool {
    let mut chars = word.chars();
    chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && chars.all(|c| c.is_alphanumeric() || c == '_')
}

/// A short tip under a result that often puzzles a beginner, with a line
/// to try instead (see D-104).
#[derive(Debug, Clone, PartialEq)]
pub struct Tip {
    pub words: String,
    pub line: String,
}

/// The tip for the history's line `index`, if it needs one.
pub fn tip(history: &VecDeque<Entry>, index: usize) -> Option<Tip> {
    let entry = history.get(index)?;
    let code = entry.code.trim();
    match &entry.outcome {
        // The name was made on an earlier line, which is not remembered.
        Outcome::Error {
            unknown: Some(name),
            ..
        } => {
            let earlier = history
                .iter()
                .take(index)
                .rev()
                .find(|e| matches!(e.outcome, Outcome::Printed(_)) && defines(&e.code, name))?;
            let earlier = earlier.code.trim();
            if earlier.contains('\n') || code.contains('\n') {
                return None;
            }
            Some(Tip {
                words: kodevi_i18n::t!("hizli.unutur", ad = name).to_string(),
                line: format!("{earlier}; {code}"),
            })
        }
        // A function written without its parentheses shows only itself.
        Outcome::Printed(output)
            if [
                "<built-in method ",
                "<bound method ",
                "<function ",
                "<built-in function ",
            ]
            .iter()
            .any(|start| output.starts_with(start))
                && code.ends_with(|c: char| c.is_alphanumeric() || c == '_')
                && !code.contains('\n') =>
        {
            Some(Tip {
                words: kodevi_i18n::t!("hizli.parantez").to_string(),
                line: format!("{code}()"),
            })
        }
        // A lone `x = 5` is forgotten before the next line; say so before
        // the student meets the NameError (D-122).
        Outcome::Printed(output) if output.is_empty() => {
            let name = lone_assignment(code)?;
            Some(Tip {
                words: kodevi_i18n::t!("hizli.yalnizca-bu-satir", ad = name).to_string(),
                line: format!("{code}; {name}"),
            })
        }
        // range(5) shows itself, not its numbers.
        Outcome::Printed(output)
            if output.starts_with("range(")
                && code.starts_with("range(")
                && code.ends_with(')') =>
        {
            Some(Tip {
                words: kodevi_i18n::t!("hizli.range").to_string(),
                line: format!("list({code})"),
            })
        }
        // `3,5 + 1` is two numbers, (3, 6): the Turkish decimal comma
        // (D-140).
        Outcome::Printed(output) if output.starts_with('(') && !code.contains('\n') => Some(Tip {
            words: kodevi_i18n::t!("hizli.virgul").to_string(),
            line: decimal_points(code)?,
        }),
        // 0.1 + 0.2 shows 0.30000000000000004 (D-140).
        Outcome::Printed(output) if long_decimal(output) && is_expression(code) => Some(Tip {
            words: kodevi_i18n::t!("hizli.ondalik").to_string(),
            line: format!("round({code}, 2)"),
        }),
        _ => None,
    }
}

/// `code` with each comma between two digits, outside strings, made a
/// decimal point; `None` when there is none.
fn decimal_points(code: &str) -> Option<String> {
    let chars: Vec<char> = code.chars().collect();
    let mut quote: Option<char> = None;
    let mut changed = false;
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == ','
                && i > 0
                && chars[i - 1].is_ascii_digit()
                && chars.get(i + 1).is_some_and(char::is_ascii_digit) =>
            {
                out.push('.');
                changed = true;
                continue;
            }
            None => {}
        }
        out.push(c);
    }
    changed.then_some(out)
}

/// A decimal number with a long tail of digits, as float sums leave.
fn long_decimal(output: &str) -> bool {
    let number = output.strip_prefix('-').unwrap_or(output);
    let Some((whole, part)) = number.split_once('.') else {
        return false;
    };
    !whole.is_empty()
        && whole.chars().all(|c| c.is_ascii_digit())
        && part.len() >= 12
        && part.chars().all(|c| c.is_ascii_digit())
}

/// One expression: no `;`, no new line and no `=` that gives a value.
fn is_expression(code: &str) -> bool {
    !code.contains(['\n', ';']) && lone_assignment(code).is_none() && !defines_anything(code)
}

/// Whether `code` starts with a statement word or print, or gives a
/// value with `=`.
fn defines_anything(code: &str) -> bool {
    let first = code.split_whitespace().next().unwrap_or("");
    if ["for", "while", "if", "def", "import", "from"].contains(&first)
        || code.starts_with("print(")
    {
        return true;
    }
    let chars: Vec<char> = code.chars().collect();
    chars.iter().enumerate().any(|(i, &c)| {
        let before = i.checked_sub(1).map(|k| chars[k]);
        c == '=' && !matches!(before, Some('=' | '!' | '<' | '>')) && chars.get(i + 1) != Some(&'=')
    })
}

/// Whether `code` gives `name` a value: `name = …`, `a, name = …`,
/// `name += …`, `for name in …`, `def name(`, `import name`.
fn defines(code: &str, name: &str) -> bool {
    code.split(['\n', ';']).any(|statement| {
        let statement = statement.trim();
        let mut words = statement.split_whitespace();
        match words.next() {
            Some("for") => {
                let rest = statement["for".len()..].trim_start();
                let targets = rest.split(" in ").next().unwrap_or("");
                return listed(targets, name);
            }
            Some("def" | "class") => {
                let rest = statement.split_whitespace().nth(1).unwrap_or("");
                return rest.split(['(', ':']).next() == Some(name);
            }
            Some("import") => {
                return statement["import".len()..].split(',').any(|part| {
                    let part = part.trim();
                    part.rsplit(" as ").next().map(str::trim) == Some(name)
                        || part.split('.').next() == Some(name)
                });
            }
            Some("from") => {
                return statement.split_once(" import ").is_some_and(|(_, names)| {
                    names
                        .split(',')
                        .any(|part| part.rsplit(" as ").next().map(str::trim) == Some(name))
                });
            }
            _ => {}
        }
        let Some(left) = assigned_part(statement) else {
            return false;
        };
        listed(left, name)
    })
}

/// The name a one-statement line like `x = 5` gives a value to; not for
/// `x += 1`, `a, b = …`, or a line with `;` or a line break.
fn lone_assignment(code: &str) -> Option<&str> {
    if code.contains([';', '\n']) {
        return None;
    }
    let (raw, _) = code.split_once('=')?;
    if raw.trim_end().ends_with(['+', '-', '*', '/', '%']) {
        return None;
    }
    let name = assigned_part(code)?.trim();
    is_name(name).then_some(name)
}

/// The part before the first `=` that assigns (not `==`, `<=`, `>=`, `!=`),
/// without an operator like `+` in `+=`.
fn assigned_part(statement: &str) -> Option<&str> {
    let bytes = statement.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'(' || b == b'[' || b == b'"' || b == b'\'' {
            return None;
        }
        if b != b'=' {
            continue;
        }
        let before = i.checked_sub(1).map(|j| bytes[j]);
        let after = bytes.get(i + 1).copied();
        if after == Some(b'=') || matches!(before, Some(b'=' | b'<' | b'>' | b'!')) {
            return None;
        }
        let left = statement[..i].trim_end_matches(['+', '-', '*', '/', '%']);
        return Some(left);
    }
    None
}

/// Whether `name` is one of the comma-separated names in `targets`.
fn listed(targets: &str, name: &str) -> bool {
    targets
        .split(',')
        .any(|part| part.trim().trim_matches(['(', ')']).trim() == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_kept_in_ascii() {
        assert_eq!(
            escape("print(\"ç\")"),
            "print(\\U00000022\\U000000e7\\U00000022)"
        );
        assert_eq!(escape("a\\b"), "a\\U0000005cb");
        assert!(script("1 + 1").is_ascii());
    }

    #[test]
    fn a_puzzling_result_gets_a_tip() {
        let entry = |code: &str, outcome: Outcome| Entry {
            code: code.into(),
            outcome,
        };
        let unknown = |name: &str| Outcome::Error {
            output: String::new(),
            title: String::new(),
            kind: "NameError".into(),
            unknown: Some(name.into()),
        };
        let printed = |out: &str| Outcome::Printed(out.into());
        let history: VecDeque<Entry> = [
            entry("x = 5", printed("")),
            entry("2 + 2", printed("4")),
            entry("x * 2", unknown("x")),
            entry("y * 2", unknown("y")),
            entry(
                "'a'.upper",
                printed("<built-in method upper of str object at 0x1>"),
            ),
            entry("range(5)", printed("range(0, 5)")),
            entry("'a'.upper()", printed("'A'")),
        ]
        .into();
        let line = |index: usize| tip(&history, index).map(|t| t.line);
        assert_eq!(line(2).as_deref(), Some("x = 5; x * 2"));
        assert_eq!(line(3), None);
        assert_eq!(line(4).as_deref(), Some("'a'.upper()"));
        assert_eq!(line(5).as_deref(), Some("list(range(5))"));
        assert_eq!(line(6), None);
        let more: VecDeque<Entry> = [
            entry("3,5 + 1", printed("(3, 6)")),
            entry("0.1 + 0.2", printed("0.30000000000000004")),
            entry("print(0.1 + 0.2)", printed("0.30000000000000004")),
            entry("'3,5', 1", printed("('3,5', 1)")),
            entry("7 / 2", printed("3.5")),
        ]
        .into();
        let more_line = |index: usize| tip(&more, index).map(|t| t.line);
        assert_eq!(more_line(0).as_deref(), Some("3.5 + 1"));
        assert_eq!(more_line(1).as_deref(), Some("round(0.1 + 0.2, 2)"));
        assert_eq!(more_line(2), None);
        assert_eq!(more_line(3), None);
        assert_eq!(more_line(4), None);
        assert_eq!(line(0).as_deref(), Some("x = 5; x"));
        assert_eq!(lone_assignment("toplam += 1"), None);
        assert_eq!(lone_assignment("a, b = 1, 2"), None);
        assert_eq!(lone_assignment("x = 5; y = 2"), None);
        assert_eq!(lone_assignment("x == 5"), None);
        assert_eq!(lone_assignment("print(x = 5)"), None);
        assert_eq!(lone_assignment("sayı = 3"), Some("sayı"));

        assert!(defines("a, b = 1, 2", "b"));
        assert!(defines("toplam += 1", "toplam"));
        assert!(defines("for i in range(3): print(i)", "i"));
        assert!(defines("import math", "math"));
        assert!(defines("from math import sqrt as kok", "kok"));
        assert!(defines("def selam(): return 1", "selam"));
        assert!(!defines("x == 5", "x"));
        assert!(!defines("print(x = 5)", "x"));
        assert!(!defines("xy = 5", "x"));

        assert_eq!(
            unknown_name("NameError", "name 'sayı' is not defined").as_deref(),
            Some("sayı")
        );
        assert_eq!(unknown_name("TypeError", "name 'x' is not defined"), None);
    }

    #[test]
    fn the_history_keeps_the_last_lines() {
        let mut quick = Quick::default();
        for n in 0..HISTORY + 5 {
            quick.push(Entry {
                code: n.to_string(),
                outcome: Outcome::Printed(String::new()),
            });
        }
        assert_eq!(quick.history.len(), HISTORY);
        assert_eq!(quick.history[0].code, "5");
    }

    /// Runs the script with a real Python, without the runner, to check
    /// what it prints. Skipped without Python.
    fn plain(code: &str) -> Option<String> {
        let python = kodevi_errors::check::python()?;
        let folder = std::env::temp_dir().join(format!("kodevi-hizli-{}", std::process::id()));
        std::fs::create_dir_all(&folder).ok()?;
        let file = folder.join(format!("t{}.py", code.len()));
        std::fs::write(&file, script(code)).ok()?;
        let out = std::process::Command::new(python)
            .arg("-X")
            .arg("utf8")
            .arg(&file)
            .output()
            .ok()?;
        Some(String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"))
    }

    #[test]
    fn an_expression_shows_its_value_and_a_statement_runs() {
        let Some(sum) = plain("2 + 3 * 4") else {
            return;
        };
        assert_eq!(sum, "14\n");
        assert_eq!(plain("\"şeker\".upper()").unwrap(), "'ŞEKER'\n");
        assert_eq!(plain("print(\"merhaba\")").unwrap(), "merhaba\n");
        assert_eq!(plain("x = 5; print(x * 2)").unwrap(), "10\n");
        assert_eq!(plain("x = 5; x + 1").unwrap(), "6\n");
        assert_eq!(plain("for i in range(2): print(i)").unwrap(), "0\n1\n");
        assert_eq!(plain("x = 1\nprint(x)").unwrap(), "1\n");
        assert_eq!(plain("None").unwrap(), "");
    }

    /// A syntax error names the typed line's own slip, as in a file
    /// (D-140). Skipped without Python.
    #[test]
    fn a_turkish_keyword_is_named_here_too() {
        let Some(python) = kodevi_errors::check::python() else {
            return;
        };
        let folder = std::env::temp_dir().join(format!("kodevi-hizli-tr-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let wrapper = kodevi_runner::write_wrapper(&folder.join(".kodevi")).unwrap();
        let file = folder.join("t.py");
        match run("eğer 3 > 2: print(1)", &python, &wrapper, &file) {
            Outcome::Error { title, .. } => assert!(title.contains("'eğer'"), "{title}"),
            other => panic!("{other:?}"),
        }
        let _ = std::fs::remove_dir_all(&folder);
    }
}
