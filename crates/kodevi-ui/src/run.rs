//! What a run printed, for the Çıktı panel, and how the run ended.

use std::collections::VecDeque;
use std::time::Duration;

use kodevi_runner::PythonError;

/// Lines kept from one run. Older lines are dropped so an endless
/// `print` loop cannot fill the memory of a weak PC.
pub const MAX_LINES: usize = 1000;

/// Letters kept from one run in all. Drawing the panel takes longer the
/// more text it holds (about a quarter second for 300,000 letters on the
/// build machine), so older lines go once this is passed.
pub const MAX_CHARS: usize = 60_000;

/// Letters kept from one line; the rest of the line is left out and "…"
/// shows where. One `print("a" * 1_000_000)` would otherwise slow the
/// panel down by itself.
pub const MAX_LINE_CHARS: usize = 3_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// What the program printed.
    Out,
    /// What the program wrote to stderr, and Python's error text.
    Err,
    /// What the student typed for `input()`.
    Typed,
}

/// One line of output, made of pieces of different kinds (a prompt and
/// the answer typed after it).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line {
    pub pieces: Vec<(Kind, String)>,
    /// Letters in [`Line::pieces`].
    chars: usize,
    /// The line passed [`MAX_LINE_CHARS`] and ends in "…".
    cut: bool,
}

impl Line {
    fn push(&mut self, kind: Kind, text: &str) {
        if self.cut || text.is_empty() {
            return;
        }
        let room = MAX_LINE_CHARS - self.chars;
        let letters = text.chars().count();
        let text = if letters > room {
            self.cut = true;
            let end = text.char_indices().nth(room).map_or(text.len(), |(i, _)| i);
            format!("{}…", &text[..end])
        } else {
            text.to_string()
        };
        self.chars += letters.min(room);
        match self.pieces.last_mut() {
            Some((last, piece)) if *last == kind => piece.push_str(&text),
            _ => self.pieces.push((kind, text)),
        }
    }

    fn is_empty(&self) -> bool {
        self.pieces.iter().all(|(_, text)| text.is_empty())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Nothing has run yet.
    Idle,
    Running,
    Finished(Duration),
    Failed(Duration),
    Stopped,
    /// Stopped for using more memory than the limit.
    OutOfMemory,
}

#[derive(Debug, Clone)]
pub struct Output {
    pub lines: VecDeque<Line>,
    /// The line being written, until its newline arrives.
    pub current: Line,
    /// Some lines at the start were dropped ([`MAX_LINES`], [`MAX_CHARS`]).
    pub dropped: bool,
    /// Letters in [`Output::lines`].
    chars: usize,
    pub status: Status,
    /// The program called `input()` and waits.
    pub waiting: bool,
    /// The program has worked hard for a while without printing anything
    /// ([`kodevi_runner::Event::LongRunning`]); cleared when it prints.
    pub long_running: bool,
    /// The text in the input field.
    pub input: String,
    /// The unhandled error the run ended with, for the error helper (M3).
    pub error: Option<PythonError>,
    /// Shown instead of output when the run could not start.
    pub problem: Option<String>,
    /// How many of the last lines are Python's own error text. The output
    /// card shows the error's row instead of them; the raw text stays in
    /// the error card.
    pub error_lines: usize,
}

impl Default for Output {
    fn default() -> Self {
        Self {
            lines: VecDeque::new(),
            current: Line::default(),
            dropped: false,
            chars: 0,
            status: Status::Idle,
            waiting: false,
            long_running: false,
            input: String::new(),
            error: None,
            problem: None,
            error_lines: 0,
        }
    }
}

impl Output {
    /// Clears everything for a new run.
    pub fn start(&mut self) {
        *self = Self {
            status: Status::Running,
            ..Self::default()
        };
    }

    /// Adds text as it arrived. `\n` ends a line; a lone `\r` starts the
    /// line again (progress counters); `\r\n` is a newline.
    pub fn push(&mut self, kind: Kind, text: &str) {
        self.long_running = false;
        let text = strip_ansi(text);
        let mut rest = text.as_str();
        while let Some(at) = rest.find(['\n', '\r']) {
            self.current.push(kind, &rest[..at]);
            let tail = &rest[at..];
            if tail.starts_with("\r\n") || tail.starts_with('\n') {
                self.end_line();
                rest = &tail[if tail.starts_with("\r\n") { 2 } else { 1 }..];
            } else {
                self.current = Line::default();
                rest = &tail[1..];
            }
        }
        self.current.push(kind, rest);
    }

    /// Python's error text at the end of a run, on a line of its own.
    pub fn push_error(&mut self, text: &str) {
        if !self.current.is_empty() {
            self.push(Kind::Err, "\n");
        }
        let before = self.lines.len();
        self.push(Kind::Err, text);
        self.error_lines =
            self.lines.len().saturating_sub(before) + usize::from(!self.current.is_empty());
    }

    /// The student's answer to `input()`: shown after the prompt, then the
    /// line ends, as in a console.
    pub fn typed(&mut self, text: &str) {
        self.long_running = false;
        self.current.push(Kind::Typed, text);
        self.end_line();
    }

    fn end_line(&mut self) {
        let line = std::mem::take(&mut self.current);
        self.chars += line.chars;
        self.lines.push_back(line);
        while self.lines.len() > MAX_LINES || self.chars > MAX_CHARS {
            let Some(old) = self.lines.pop_front() else {
                break;
            };
            self.chars -= old.chars;
            self.dropped = true;
        }
    }

    /// All lines including the unfinished one.
    pub fn all_lines(&self) -> impl Iterator<Item = &Line> {
        self.lines
            .iter()
            .chain((!self.current.is_empty()).then_some(&self.current))
    }
}

/// Removes ANSI color and cursor codes (`ESC [ ... letter`), which some
/// programs print; they would show as garbage.
fn strip_ansi(text: &str) -> String {
    if !text.contains('\u{1b}') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        if chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() || c == '~' {
                    break;
                }
            }
        }
    }
    out
}

/// Seconds with a decimal comma, as Turkish writes them: "0,42".
pub fn seconds(duration: Duration) -> String {
    format!("{:.2}", duration.as_secs_f64()).replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(output: &Output) -> Vec<String> {
        output
            .all_lines()
            .map(|line| line.pieces.iter().map(|(_, t)| t.as_str()).collect())
            .collect()
    }

    #[test]
    fn the_error_text_is_counted_so_the_card_can_stand_in_for_it() {
        let mut output = Output::default();
        output.push(Kind::Out, "Adın? ");
        output.push_error(
            "Traceback (most recent call last):\n  File \"a.kdv\", line 1\nNameError: x\n",
        );
        // The unfinished prompt line ends first; the error is three lines.
        assert_eq!(output.lines.len(), 4);
        assert_eq!(output.error_lines, 3);
        output.start();
        assert_eq!(output.error_lines, 0);
    }

    #[test]
    fn lines_carriage_returns_colors_and_input() {
        let mut output = Output::default();
        output.start();
        output.push(Kind::Out, "bir\r\niki\nyüz");
        output.push(Kind::Out, "de 10\ryüzde 20\n");
        output.push(Kind::Out, "\u{1b}[31mkırmızı\u{1b}[0m\n");
        output.push(Kind::Out, "Adın ne? ");
        output.typed("Ayşe");
        output.push(Kind::Err, "uyarı");
        assert_eq!(
            text(&output),
            [
                "bir",
                "iki",
                "yüzde 20",
                "kırmızı",
                "Adın ne? Ayşe",
                "uyarı"
            ]
        );
        let prompt = &output.lines[4];
        assert_eq!(
            prompt.pieces,
            [
                (Kind::Out, "Adın ne? ".to_string()),
                (Kind::Typed, "Ayşe".to_string())
            ]
        );
    }

    #[test]
    fn old_lines_are_dropped() {
        let mut output = Output::default();
        for i in 0..MAX_LINES + 10 {
            output.push(Kind::Out, &format!("{i}\n"));
        }
        assert_eq!(output.lines.len(), MAX_LINES);
        assert!(output.dropped);
        assert_eq!(text(&output)[0], "10");
    }

    #[test]
    fn a_very_long_line_is_cut_and_long_output_keeps_its_end() {
        let mut output = Output::default();
        output.push(Kind::Out, &"ş".repeat(MAX_LINE_CHARS - 1));
        output.push(Kind::Out, "abc");
        output.push(Kind::Out, "def\nsonra\n");
        let lines = text(&output);
        assert_eq!(lines[0].chars().count(), MAX_LINE_CHARS + 1);
        assert!(lines[0].ends_with("şa…"), "cut once, with a mark");
        assert_eq!(lines[1], "sonra", "the next line starts fresh");

        let mut output = Output::default();
        let line = "x".repeat(1_000);
        for i in 0..200 {
            output.push(Kind::Out, &format!("{i} {line}\n"));
        }
        assert!(output.dropped);
        let kept: usize = output.lines.iter().map(|l| l.chars).sum();
        assert!(kept <= MAX_CHARS);
        assert!(text(&output).last().unwrap().starts_with("199 "));
    }

    #[test]
    fn seconds_use_a_decimal_comma() {
        assert_eq!(seconds(Duration::from_millis(420)), "0,42");
        assert_eq!(seconds(Duration::from_millis(12_345)), "12,35");
    }
}
