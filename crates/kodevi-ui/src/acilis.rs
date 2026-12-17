//! Start-up timings for the developer tests (round 15), and the steps of
//! closing with a downloaded update (round 17), of running a program
//! (round 18), of the error help card it shows (round 19), of
//! switching to the flowchart (round 20) and how long a typed key takes to
//! be drawn (rounds 22 and 23).
//!
//! Only when the environment variable `KODEVI_ACILIS_SURELERI` names a
//! file, Kodevi appends one line per step to it: the step, milliseconds
//! since `main` began, and the wall clock in milliseconds since 1970 (so a
//! test can compare it with the process start time). Nothing is written
//! otherwise, and nothing ever leaves the computer.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const VARIABLE: &str = "KODEVI_ACILIS_SURELERI";

static BEGAN: OnceLock<Instant> = OnceLock::new();
static FIRST_VIEW: AtomicBool = AtomicBool::new(false);
static FIRST_FLOWCHART: AtomicBool = AtomicBool::new(false);
static ENABLED: OnceLock<bool> = OnceLock::new();
static TYPING: Mutex<Typing> = Mutex::new(Typing {
    waiting: None,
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
    let wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        // One write per line, so two threads cannot mix their lines.
        let line = format!("{step} {since_main} {wall}\n");
        let _ = file.write_all(line.as_bytes());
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
        mark(&format!("yazi-cizildi-{typed}"));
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
    }
}
