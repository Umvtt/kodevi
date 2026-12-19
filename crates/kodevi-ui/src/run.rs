//! What a run printed, for the Çıktı panel, and how the run ended.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use iced::futures::StreamExt;
use iced::futures::channel::mpsc::{TryRecvError, UnboundedReceiver, unbounded};
use kodevi_runner::{Event, PythonError};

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
    /// How many lines were dropped from the start so far, so each line
    /// keeps the same number while the panel shows it (round 40).
    gone: u64,
    pub status: Status,
    /// The program called `input()` and waits.
    pub waiting: bool,
    /// The line (from 0) of the student's file whose `input()` it waits
    /// on, when the runner could tell (round 57).
    pub asking: Option<usize>,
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
            gone: 0,
            status: Status::Idle,
            waiting: false,
            asking: None,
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
        let text = strip_ansi(self.skip_unseen(text));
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

    /// A big piece of plain text (a fast-printing program's output, taken
    /// in at once, D-163) with more lines than the panel keeps: the lines
    /// that would be dropped as soon as they were made are only counted,
    /// not made. Returns the part to add as usual.
    fn skip_unseen<'t>(&mut self, text: &'t str) -> &'t str {
        // A carriage return or a colour code changes lines already made.
        if text.contains(['\r', '\u{1b}']) {
            return text;
        }
        let newlines = text.bytes().filter(|&b| b == b'\n').count();
        let Some(skip) = newlines.checked_sub(MAX_LINES).filter(|&n| n > 0) else {
            return text;
        };
        let Some((at, _)) = text.match_indices('\n').nth(skip - 1) else {
            return text;
        };
        // Every line kept so far goes, the unfinished one ends with the
        // first skipped piece, and `skip` lines are made and dropped.
        self.gone += self.lines.len() as u64 + skip as u64;
        self.lines.clear();
        self.chars = 0;
        self.current = Line::default();
        self.dropped = true;
        &text[at + 1..]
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
            self.gone += 1;
            self.dropped = true;
        }
    }

    /// All lines including the unfinished one.
    pub fn all_lines(&self) -> impl Iterator<Item = &Line> {
        self.lines
            .iter()
            .chain((!self.current.is_empty()).then_some(&self.current))
    }

    /// [`Output::all_lines`] with each line's number in the run, which
    /// stays the same when older lines are dropped and when the unfinished
    /// line ends, so the panel lays out only the lines that changed.
    pub fn numbered_lines(&self) -> impl Iterator<Item = (u64, &Line)> {
        (self.gone..).zip(self.all_lines())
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

/// While a program keeps printing, the window takes in what it printed
/// at most this often, so it stays free for the keys (round 39).
pub const GATHER: Duration = Duration::from_millis(50);

/// At most this many events go to the window at once.
const GATHER_MAX: usize = 4_096;

/// While the student types (a key in the last [`TYPING`]), the window
/// takes in what a run printed at most this often, so a busy Çıktı panel
/// does not keep the keys waiting (round 108, D-163).
pub const HOLD: Duration = Duration::from_millis(1_000);
/// A key this recent counts as typing.
pub const TYPING: Duration = Duration::from_millis(300);
/// At most this many events go at once after a hold.
const HOLD_MAX: usize = 65_536;

/// A group of output stops growing at this many bytes.
const GATHER_BYTES: usize = 8 << 20;

/// Adds `event` to `group`, joining printed text to the text just before
/// it, so a program that prints line by line becomes a few big pieces
/// (D-163). Returns the bytes of text added.
fn add(group: &mut Vec<Event>, event: Event) -> usize {
    match (group.last_mut(), event) {
        (Some(Event::Output(text)), Event::Output(more))
        | (Some(Event::Stderr(text)), Event::Stderr(more)) => {
            text.push_str(&more);
            more.len()
        }
        (_, event) => {
            let bytes = match &event {
                Event::Output(text) | Event::Stderr(text) => text.len(),
                _ => 0,
            };
            group.push(event);
            bytes
        }
    }
}

/// When the student last typed into the code, shared with the thread
/// that gathers a run's output.
#[derive(Debug, Clone)]
pub struct Typing(Arc<(Instant, AtomicU64)>);

impl Default for Typing {
    fn default() -> Self {
        Self(Arc::new((Instant::now(), AtomicU64::new(0))))
    }
}

impl Typing {
    /// A key was typed now.
    pub fn typed(&self) {
        let (start, at) = &*self.0;
        let ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        at.store(ms.saturating_add(1), Ordering::Relaxed);
    }

    /// Whether a key came within [`TYPING`].
    pub fn now(&self) -> bool {
        let (start, at) = &*self.0;
        let last = at.load(Ordering::Relaxed);
        last != 0 && {
            let ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
            ms.saturating_add(1).saturating_sub(last) < TYPING.as_millis() as u64
        }
    }
}

/// Hands a run's events to the window in groups: what is there is sent at
/// once if nothing was sent in the last [`GATHER`], and otherwise waits
/// until then, so a program that prints without stopping is taken in about
/// 20 times a second while a single line or a question still shows at once.
/// The order is kept, and the groups end when the run's events end.
/// While the student types, groups wait up to [`HOLD`] (D-163).
pub fn gathered(
    mut events: UnboundedReceiver<Event>,
    typing: Typing,
) -> UnboundedReceiver<Vec<Event>> {
    let (sender, groups) = unbounded();
    std::thread::spawn(move || {
        // Long enough ago that the first group goes at once.
        let mut sent: Option<Instant> = None;
        while let Some(first) = iced::futures::executor::block_on(events.next()) {
            let mut group = Vec::new();
            let mut bytes = add(&mut group, first);
            let mut ended = false;
            loop {
                let since = sent.map(|at| at.elapsed());
                let hold = since.is_some_and(|since| since < HOLD) && typing.now();
                let max = if hold { HOLD_MAX } else { GATHER_MAX };
                while group.len() < max && bytes < GATHER_BYTES {
                    match events.try_recv() {
                        Ok(event) => bytes += add(&mut group, event),
                        Err(TryRecvError::Closed) => {
                            ended = true;
                            break;
                        }
                        Err(TryRecvError::Empty) => break,
                    }
                }
                let wait = since.map_or(Duration::ZERO, |since| GATHER.saturating_sub(since));
                if ended || group.len() >= max || bytes >= GATHER_BYTES || (wait.is_zero() && !hold)
                {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            sent = Some(Instant::now());
            if sender.unbounded_send(group).is_err() || ended {
                return;
            }
        }
    });
    groups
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

    fn next_group(groups: &mut UnboundedReceiver<Vec<Event>>) -> Option<Vec<Event>> {
        iced::futures::executor::block_on(groups.next())
    }

    fn texts(group: &[Event]) -> Vec<&str> {
        group
            .iter()
            .map(|event| match event {
                Event::Output(text) | Event::Stderr(text) => text.as_str(),
                _ => "?",
            })
            .collect()
    }

    #[test]
    fn events_are_gathered_in_order_and_end_with_the_run() {
        let (sender, events) = unbounded();
        for i in 0..1000 {
            sender.unbounded_send(Event::Output(i.to_string())).unwrap();
        }
        sender
            .unbounded_send(Event::Stderr("uyarı".into()))
            .unwrap();
        sender.unbounded_send(Event::Output("a".into())).unwrap();
        let mut groups = gathered(events, Typing::default());
        // Everything that was already there comes as one group, the
        // printed pieces joined, in order.
        let first = next_group(&mut groups).unwrap();
        let joined: String = (0..1000).map(|i| i.to_string()).collect();
        assert_eq!(texts(&first), [joined.as_str(), "uyarı", "a"]);
        assert!(matches!(first[1], Event::Stderr(_)));
        // A line soon after waits for the rest of the 50 ms, but comes.
        let at = Instant::now();
        sender.unbounded_send(Event::Output("son".into())).unwrap();
        let second = next_group(&mut groups).unwrap();
        assert_eq!(texts(&second), ["son"]);
        assert!(at.elapsed() >= GATHER / 2, "{:?}", at.elapsed());
        drop(sender);
        assert!(next_group(&mut groups).is_none());
    }

    #[test]
    fn a_big_piece_of_output_ends_as_if_taken_line_by_line() {
        let text: String = (0..MAX_LINES * 3 + 7)
            .map(|i| format!("satır {i}\n"))
            .collect();
        let mut by_line = Output::default();
        by_line.start();
        by_line.push(Kind::Out, "önce\nyarım ");
        for line in text.split_inclusive('\n') {
            by_line.push(Kind::Out, line);
        }
        by_line.push(Kind::Out, "son");
        let mut at_once = Output::default();
        at_once.start();
        at_once.push(Kind::Out, "önce\nyarım ");
        at_once.push(Kind::Out, &format!("{text}son"));
        let numbered = |o: &Output| -> Vec<(u64, String)> {
            o.numbered_lines()
                .map(|(n, line)| (n, line.pieces.iter().map(|(_, t)| t.as_str()).collect()))
                .collect()
        };
        assert_eq!(numbered(&at_once), numbered(&by_line));
        assert_eq!(at_once.dropped, by_line.dropped);
        assert_eq!(at_once.chars, by_line.chars);
        assert!(at_once.dropped);
    }

    #[test]
    fn output_waits_while_the_student_types() {
        let (sender, events) = unbounded();
        let typing = Typing::default();
        let mut groups = gathered(events, typing.clone());
        sender.unbounded_send(Event::Output("a".into())).unwrap();
        assert_eq!(texts(&next_group(&mut groups).unwrap()), ["a"]);
        // A key now and then: the next line waits, but no longer than HOLD.
        let at = Instant::now();
        sender.unbounded_send(Event::Output("b".into())).unwrap();
        let keys = std::thread::spawn(move || {
            while at.elapsed() < HOLD * 2 {
                typing.typed();
                std::thread::sleep(Duration::from_millis(60));
            }
        });
        assert_eq!(texts(&next_group(&mut groups).unwrap()), ["b"]);
        let waited = at.elapsed();
        assert!(waited >= HOLD / 2, "{waited:?}");
        assert!(waited < HOLD * 2, "{waited:?}");
        keys.join().unwrap();
        // Typing stopped: a line comes as before.
        std::thread::sleep(TYPING + GATHER);
        let at = Instant::now();
        sender.unbounded_send(Event::Output("c".into())).unwrap();
        assert_eq!(texts(&next_group(&mut groups).unwrap()), ["c"]);
        assert!(at.elapsed() < GATHER, "{:?}", at.elapsed());
    }

    #[test]
    fn a_line_after_a_quiet_moment_comes_at_once() {
        let (sender, events) = unbounded();
        let mut groups = gathered(events, Typing::default());
        sender.unbounded_send(Event::Output("a".into())).unwrap();
        assert_eq!(texts(&next_group(&mut groups).unwrap()), ["a"]);
        std::thread::sleep(GATHER * 2);
        let at = Instant::now();
        sender.unbounded_send(Event::Output("b".into())).unwrap();
        assert_eq!(texts(&next_group(&mut groups).unwrap()), ["b"]);
        assert!(at.elapsed() < GATHER, "{:?}", at.elapsed());
    }

    #[test]
    fn a_line_keeps_its_number_when_older_lines_go() {
        let mut output = Output::default();
        output.start();
        output.push(Kind::Out, "yarim");
        let (number, _) = output.numbered_lines().next().unwrap();
        assert_eq!(number, 0);
        // The unfinished line keeps its number when it ends.
        output.push(Kind::Out, "\n");
        assert_eq!(output.numbered_lines().next().unwrap().0, 0);
        for i in 1..=MAX_LINES + 5 {
            output.push(Kind::Out, &format!("{i}\n"));
        }
        assert!(output.dropped);
        let (number, line) = output.numbered_lines().next().unwrap();
        assert_eq!(line.pieces[0].1, number.to_string());
        let (last, line) = output.numbered_lines().last().unwrap();
        assert_eq!(last, (MAX_LINES + 5) as u64);
        assert_eq!(line.pieces[0].1, last.to_string());
    }
}
