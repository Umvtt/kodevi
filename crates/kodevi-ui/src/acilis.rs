//! Start-up timings for the developer tests (round 15), and the steps of
//! closing with a downloaded update (round 17), of running a program
//! (round 18), of the error help card it shows (round 19) and of
//! switching to the flowchart (round 20).
//!
//! Only when the environment variable `KODEVI_ACILIS_SURELERI` names a
//! file, Kodevi appends one line per step to it: the step, milliseconds
//! since `main` began, and the wall clock in milliseconds since 1970 (so a
//! test can compare it with the process start time). Nothing is written
//! otherwise, and nothing ever leaves the computer.

use std::io::Write;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const VARIABLE: &str = "KODEVI_ACILIS_SURELERI";

static BEGAN: OnceLock<Instant> = OnceLock::new();
static FIRST_VIEW: AtomicBool = AtomicBool::new(false);
static FIRST_FLOWCHART: AtomicBool = AtomicBool::new(false);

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
    }
}
