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
    /// It stopped with an error: Kodevi's short Turkish title for it, and
    /// Python's class name.
    Error {
        output: String,
        title: String,
        kind: String,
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
/// shown with `repr` unless it is `None`), else as statements.
pub fn script(code: &str) -> String {
    format!(
        "_kod = \"{}\"\n\
         _yer = {{\"__name__\": \"__main__\", \"__builtins__\": __builtins__}}\n\
         try:\n    _derlenmis = compile(_kod, \"<hizli-dene>\", \"eval\")\n\
         except SyntaxError:\n    _derlenmis = None\n\
         if _derlenmis is None:\n    exec(compile(_kod, \"<hizli-dene>\", \"exec\"), _yer)\n\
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
        return Outcome::Failed(e.to_string());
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
        Err(e) => Outcome::Failed(e.to_string()),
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
            title: kodevi_errors::explain(error, None, Some(code)).title,
            kind: error.kind.clone(),
        },
        None => Outcome::Printed(output),
    }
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
        assert_eq!(plain("None").unwrap(), "");
    }
}
