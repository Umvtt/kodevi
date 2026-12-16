//! The local clock, without a new dependency.
//!
//! Rust's standard library only knows UTC, and asking Windows for the time
//! zone needs `unsafe` code, which Kodevi forbids. So Kodevi starts on
//! Türkiye's time (UTC+3 all year since 2016) and, once at start, asks the
//! Python it already has for the computer's own offset. The answer is used
//! for "bugün"/"dün" in the Hata Defteri and for dates Kodevi writes.

use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

/// Türkiye's offset from UTC, in seconds: the guess until Python answers.
const TURKIYE: i64 = 3 * 3600;

/// The largest offset any place on Earth uses (UTC−12 to UTC+14).
const MAX_OFFSET: i64 = 14 * 3600;

static OFFSET: AtomicI64 = AtomicI64::new(TURKIYE);

/// Seconds since 1970-01-01 on the local clock.
pub fn local_seconds() -> i64 {
    let utc = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    utc + OFFSET.load(Ordering::Relaxed)
}

/// Days since 1970-01-01 on the local clock.
pub fn local_days() -> i64 {
    local_seconds().div_euclid(86_400)
}

/// The offset Python printed, if it is a believable one.
fn parse(text: &str) -> Option<i64> {
    let offset: i64 = text.trim().parse().ok()?;
    (offset.abs() <= MAX_OFFSET && offset % 60 == 0).then_some(offset)
}

/// Asks `python` for the computer's offset from UTC and keeps it. Runs a
/// fixed one-line program (never the student's), in a thread of its own;
/// on any failure the Türkiye guess stays.
pub fn learn_in_background(python: &Path) {
    let python = python.to_path_buf();
    let _ = std::thread::Builder::new()
        .name("kodevi-saat".into())
        .spawn(move || {
            if let Some(offset) = ask(&python) {
                OFFSET.store(offset, Ordering::Relaxed);
            }
        });
}

fn ask(python: &Path) -> Option<i64> {
    let mut command = std::process::Command::new(python);
    command
        .args(["-I", "-c", "import time; print(time.localtime().tm_gmtoff)"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .current_dir(std::env::temp_dir());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.stdout(std::process::Stdio::piped()).spawn().ok()?;
    // A healthy Python answers in well under a second.
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let output = child.wait_with_output().ok()?;
    parse(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_believable_offsets_are_kept() {
        assert_eq!(parse("10800\n"), Some(10_800));
        assert_eq!(parse("-18000"), Some(-18_000));
        assert_eq!(parse("19800\r\n"), Some(19_800)); // UTC+5:30
        assert_eq!(parse("0"), Some(0));
        assert_eq!(parse("50401"), None);
        assert_eq!(parse("90000"), None);
        assert_eq!(parse("yarın"), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn python_tells_the_offset() {
        let Some(python) = kodevi_runner::find_python(None) else {
            return;
        };
        let offset = ask(&python.path).expect("python answers");
        assert!(offset.abs() <= MAX_OFFSET);
    }

    #[test]
    fn the_local_day_is_never_more_than_one_off_utc() {
        let utc = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
            / 86_400;
        assert!((local_days() - utc).abs() <= 1);
    }
}
