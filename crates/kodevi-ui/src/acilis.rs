//! Start-up timings for the developer tests (round 15), and the steps of
//! closing with a downloaded update (round 17), of running a program
//! (round 18), of the error help card it shows (round 19), of
//! switching to the flowchart (round 20), how long a typed key takes to
//! be drawn (rounds 22 and 23), and any step that keeps the window busy
//! for long, each save, each change of the window title, and each of
//! these notes that took long to write (round 24), and laying out,
//! drawing and handling events for the whole window (round 25, see
//! `olcum`).
//!
//! Only when the environment variable `KODEVI_ACILIS_SURELERI` names a
//! file, Kodevi appends one line per step to it: the step, milliseconds
//! since `main` began, and the wall clock in milliseconds since 1970 (so a
//! test can compare it with the process start time). Nothing is written
//! otherwise, and nothing ever leaves the computer.

use std::fmt;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The environment variable that names the timings file.
pub const VARIABLE: &str = "KODEVI_ACILIS_SURELERI";

static BEGAN: OnceLock<Instant> = OnceLock::new();
static FIRST_VIEW: AtomicBool = AtomicBool::new(false);
static FIRST_FLOWCHART: AtomicBool = AtomicBool::new(false);
static ENABLED: OnceLock<bool> = OnceLock::new();
static TITLE: Mutex<String> = Mutex::new(String::new());
static TYPING: Mutex<Typing> = Mutex::new(Typing {
    waiting: None,
    arrived: 0,
    typed: 0,
    draws: 0,
    total_us: 0,
    slowest_us: 0,
    written: false,
});

/// How many typed keys are timed before the result is written down.
pub const TYPING_SAMPLE: u32 = 200;

/// The oldest key typed into the code and not yet drawn, how many keys
/// were typed, how many draws ended a key's time, and the times so far.
/// Two quick keys can share one draw; they count as one time.
struct Typing {
    waiting: Option<Instant>,
    /// The wall clock when the oldest waiting key arrived, in ms.
    arrived: u128,
    typed: u32,
    draws: u32,
    total_us: u128,
    slowest_us: u128,
    written: bool,
}

fn enabled() -> bool {
    *ENABLED.get_or_init(|| std::env::var_os(VARIABLE).is_some())
}

/// Called first thing in `main`.
pub fn begin() {
    let _ = BEGAN.set(Instant::now());
    mark("main");
}

/// Appends `step` to the timings file, if one was asked for.
pub fn mark(step: &str) {
    let Some(path) = std::env::var_os(VARIABLE) else {
        return;
    };
    let since_main = BEGAN.get().map_or(0, |t| t.elapsed().as_millis());
    let wall = wall_ms();
    let began = Instant::now();
    append(&path, &format!("{step} {since_main} {wall}\n"));
    // Writing a note can itself keep the window waiting, for example while
    // another file is being saved (round 24): note that too.
    let took = began.elapsed();
    if took > BUSY {
        let since_main = BEGAN.get().map_or(0, |t| t.elapsed().as_millis());
        let line = format!(
            "mesgul-NotYazma-{}ms {since_main} {}\n",
            took.as_millis(),
            wall_ms()
        );
        append(&path, &line);
    }
}

fn append(path: &std::ffi::OsStr, line: &str) {
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        // One write per line, so two threads cannot mix their lines.
        let _ = file.write_all(line.as_bytes());
    }
}

fn wall_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

/// A step that kept the window busy longer than this is written down.
const BUSY: Duration = Duration::from_millis(8);

/// Times one step of the window, such as handling one message or building
/// the view. Does nothing unless a test asked for timings.
pub struct Busy(Option<(Instant, String)>);

impl Busy {
    /// Starts timing the step called `what`. Only the first word of its
    /// debug text is kept (the message's name), and the rest is never
    /// formatted, so a message that carries a whole file stays cheap.
    pub fn start(what: &dyn fmt::Debug) -> Self {
        if !enabled() {
            return Self(None);
        }
        let mut name = Name(String::new());
        let _ = fmt::write(&mut name, format_args!("{what:?}"));
        Self(Some((Instant::now(), name.0)))
    }

    /// Starts timing a step with a fixed name.
    pub fn named(name: &str) -> Self {
        if !enabled() {
            return Self(None);
        }
        Self(Some((Instant::now(), name.to_string())))
    }

    /// Ends the step, and writes it down if it took longer than [`BUSY`].
    pub fn finish(self) {
        if let Some((began, name)) = self.0 {
            let took = began.elapsed();
            if took > BUSY {
                mark(&format!("mesgul-{name}-{}ms", took.as_millis()));
            }
        }
    }
}

/// Keeps letters, digits and `_` up to the first other character.
struct Name(String);

impl fmt::Write for Name {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for c in text.chars() {
            if !(c.is_ascii_alphanumeric() || c == '_') || self.0.len() >= 40 {
                return Err(fmt::Error);
            }
            self.0.push(c);
        }
        Ok(())
    }
}

/// Called with the window title each time Kodevi works it out. Marks
/// when it changes, since Windows redraws the title bar then.
pub fn title(title: &str) {
    if !enabled() {
        return;
    }
    let changed = TITLE.lock().is_ok_and(|mut last| {
        let changed = !last.is_empty() && *last != title;
        if *last != title {
            *last = title.to_string();
        }
        changed
    });
    if changed {
        mark("baslik-degisti");
    }
}

/// Marks the first time the window's content is built.
pub fn first_view() {
    if !FIRST_VIEW.swap(true, Ordering::Relaxed) {
        mark("ilk-gorunum");
    }
}

/// Marks the first time a flowchart is drawn, with its number of shapes.
pub fn first_flowchart(shapes: usize) {
    if !FIRST_FLOWCHART.swap(true, Ordering::Relaxed) {
        mark(&format!("akis-cizildi-{shapes}"));
    }
}

/// Called when a key types text into the code, before it is applied.
pub fn key_typed() {
    if !enabled() {
        return;
    }
    if let Ok(mut typing) = TYPING.lock() {
        typing.typed += 1;
        if typing.waiting.is_none() {
            typing.waiting = Some(Instant::now());
            typing.arrived = wall_ms();
        }
    }
}

/// Called when the code is drawn. The first draw after a typed key ends
/// that key's time. Writes one line per such draw with the number of keys
/// typed so far, and once `TYPING_SAMPLE` typed keys are drawn, one line
/// with the number of keys, the average and the slowest time in
/// microseconds.
pub fn code_drawn() {
    if !enabled() {
        return;
    }
    let Ok(mut typing) = TYPING.lock() else {
        return;
    };
    let Some(at) = typing.waiting.take() else {
        return;
    };
    let us = at.elapsed().as_micros();
    typing.draws += 1;
    typing.total_us += us;
    typing.slowest_us = typing.slowest_us.max(us);
    let typed = typing.typed;
    let arrived = typing.arrived;
    let summary = (typed >= TYPING_SAMPLE && !typing.written).then(|| {
        typing.written = true;
        let average = typing.total_us / u128::from(typing.draws);
        format!(
            "yazi-{typed}-ortalama-{average}us-en-yavas-{}us",
            typing.slowest_us
        )
    });
    drop(typing);
    // With the wall clock, so a test can add the time Windows took to hand
    // the keys over (round 23).
    if typed <= TYPING_SAMPLE {
        mark(&format!("yazi-cizildi-{typed}-geldi-{arrived}"));
    }
    if let Some(step) = summary {
        mark(&step);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn nothing_is_written_without_the_variable() {
        // The variable is never set in tests, so this must do nothing.
        assert!(std::env::var_os(super::VARIABLE).is_none());
        super::begin();
        super::mark("deneme");
        super::first_view();
        super::first_flowchart(3);
        super::key_typed();
        super::code_drawn();
        assert_eq!(super::TYPING.lock().map(|t| t.typed).unwrap_or(1), 0);
        super::Busy::start(&"deneme").finish();
        super::Busy::named("deneme").finish();
        super::title("deneme");
    }

    #[test]
    fn a_step_is_named_by_its_first_word_only() {
        #[derive(Debug)]
        #[allow(dead_code)]
        enum Example {
            FileLoaded(String),
            Save,
        }
        let mut name = super::Name(String::new());
        let _ = std::fmt::write(
            &mut name,
            format_args!("{:?}", Example::FileLoaded("x".repeat(100_000))),
        );
        assert_eq!(name.0, "FileLoaded");
        let mut name = super::Name(String::new());
        let _ = std::fmt::write(&mut name, format_args!("{:?}", Example::Save));
        assert_eq!(name.0, "Save");
    }
}
