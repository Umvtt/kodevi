//! Runs a student's Python program in a separate process.
//!
//! Kodevi never starts the student's file directly: it starts Python on
//! `kodevi_runner.py`, which runs the file (see that script). The program's
//! output streams back as [`Event`]s; messages from the wrapper (input
//! wanted, an unhandled error) arrive on stderr behind a per-run nonce, so
//! nothing the program prints can be taken for one.
//!
//! Nothing here runs unless the student pressed Çalıştır.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use serde::Deserialize;

/// The wrapper script, shipped inside Kodevi and written next to the data
/// folder before a run.
pub const WRAPPER: &str = include_str!("kodevi_runner.py");
const WRAPPER_NAME: &str = "kodevi_runner.py";

/// Start of every wrapper message on stderr, before the nonce.
const RECORD: char = '\u{1e}';

/// How long to wait for the last output after the process ended, in case a
/// program it started still holds the pipes open.
const DRAIN: Duration = Duration::from_millis(500);

/// A program using more memory than this is stopped, so a runaway list can
/// never freeze a school PC with 2 GB of memory.
pub const MEMORY_LIMIT: usize = 1 << 30;

/// How often the memory use is looked at, in waits of 15 ms.
const MEMORY_EVERY: u32 = 10;

/// How long a program may work hard without printing anything before
/// [`Event::LongRunning`] says it may be stuck in an endless loop.
pub const BUSY_AFTER: Duration = Duration::from_secs(5);

/// A Python that can run programs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Python {
    pub path: PathBuf,
    /// The copy that ships with Kodevi (not one found on the system).
    pub bundled: bool,
}

/// Finds Python: the copy next to Kodevi first, then one on the `PATH`.
pub fn find_python(app_folder: Option<&Path>) -> Option<Python> {
    if let Some(folder) = app_folder {
        let bundled = if cfg!(windows) {
            folder.join("python").join("python.exe")
        } else {
            folder.join("python").join("bin").join("python3")
        };
        if bundled.is_file() {
            return Some(Python {
                path: bundled,
                bundled: true,
            });
        }
    }
    let names: &[&str] = if cfg!(windows) {
        &["python.exe", "python3.exe"]
    } else {
        &["python3", "python"]
    };
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        // Windows' "python.exe" in WindowsApps only opens the Microsoft
        // Store; it cannot run programs.
        .filter(|dir| !dir.to_string_lossy().contains("WindowsApps"))
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|candidate| candidate.is_file())
        .map(|path| Python {
            path,
            bundled: false,
        })
}

/// Writes the wrapper into `folder` (when missing or different) and returns
/// its path.
pub fn write_wrapper(folder: &Path) -> io::Result<PathBuf> {
    std::fs::create_dir_all(folder)?;
    let path = folder.join(WRAPPER_NAME);
    if std::fs::read_to_string(&path).ok().as_deref() != Some(WRAPPER) {
        std::fs::write(&path, WRAPPER)?;
    }
    Ok(path)
}

/// Something that happened in a run, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Text the program printed (stdout). Not split into lines.
    Output(String),
    /// Text written to stderr that is not a wrapper message.
    Stderr(String),
    /// The program called `input()` and waits for a line. `line` is the
    /// line of the student's file that asked (counted from 1), when the
    /// call came from that file.
    WaitingForInput { line: Option<u32> },
    /// The program stopped on an unhandled error.
    Error(PythonError),
    /// The program has used the processor for [`Spec::busy_after`] without
    /// printing anything: it may be in an endless loop. Sent again only
    /// after it prints something and goes quiet once more.
    LongRunning,
    /// Adım adım çalıştır: the program is about to run `line` and waits
    /// for [`Run::step`] or [`Run::run_free`].
    Step(Step),
    /// The last event of every run.
    Exited(Exit),
}

/// Where a program stepped through stopped, and what its variables hold.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Step {
    /// The line about to run, from 1.
    pub line: u32,
    /// `<module>` for the main program, or the function's name.
    pub function: String,
    /// The variables of that function (of the program at the top level).
    #[serde(default)]
    pub variables: Vec<Variable>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exit {
    pub code: Option<i32>,
    pub elapsed: Duration,
    /// Ended by [`Run::stop`].
    pub stopped: bool,
    /// Stopped because it used more than the memory limit.
    pub memory_limit: bool,
}

/// An unhandled error, as the wrapper reported it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PythonError {
    /// The exception's class name, such as `ZeroDivisionError`.
    #[serde(rename = "type")]
    pub kind: String,
    /// The class and its parents, the class first: `FileNotFoundError`,
    /// `OSError`, `Exception`, `BaseException`.
    #[serde(default)]
    pub classes: Vec<String>,
    /// Python defines the class (not the student's program).
    #[serde(default = "yes")]
    pub builtin: bool,
    pub message: String,
    /// Innermost last, without the wrapper's own frames. Deep recursion
    /// sends only the first and the last frames.
    #[serde(default)]
    pub frames: Vec<Frame>,
    /// How many frames in the middle were left out.
    #[serde(default)]
    pub skipped_frames: u32,
    /// Python's usual traceback text.
    pub text: String,
    /// For a syntax error: where Python stopped reading. Columns count
    /// characters from 1.
    #[serde(default)]
    pub line: u32,
    #[serde(default)]
    pub column: u32,
    #[serde(default)]
    pub end_line: u32,
    #[serde(default)]
    pub end_column: u32,
    /// The earlier errors this one happened while handling, innermost
    /// cause first.
    #[serde(default)]
    pub chain: Vec<Chained>,
}

fn yes() -> bool {
    true
}

/// An earlier error in a chain ("During handling of the above
/// exception...").
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Chained {
    #[serde(rename = "type")]
    pub kind: String,
    pub message: String,
}

/// A variable of a failing frame, copied safely by the wrapper.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Variable {
    pub name: String,
    /// The type's name, such as `list`.
    #[serde(rename = "type")]
    pub kind: String,
    /// A short text form, at most 200 characters. The student's own
    /// objects show only their type.
    pub value: String,
    /// For text and collections.
    #[serde(default)]
    pub length: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Frame {
    pub file: String,
    pub line: u32,
    pub function: String,
    #[serde(default)]
    pub code: String,
    /// The part of the line that failed (Python 3.11 and newer); columns
    /// count characters from 1, 0 when unknown.
    #[serde(default)]
    pub column: u32,
    #[serde(default)]
    pub end_line: u32,
    #[serde(default)]
    pub end_column: u32,
    /// The frame's variables when the error happened.
    #[serde(default)]
    pub variables: Vec<Variable>,
}

/// What to run.
#[derive(Debug, Clone)]
pub struct Spec {
    pub python: PathBuf,
    /// From [`write_wrapper`].
    pub wrapper: PathBuf,
    /// The student's file; it also decides the working folder.
    pub file: PathBuf,
    /// In bytes; normally [`MEMORY_LIMIT`].
    pub memory_limit: usize,
    /// Normally [`BUSY_AFTER`].
    pub busy_after: Duration,
    /// Adım adım çalıştır: stop before every line of the file and send
    /// [`Event::Step`].
    pub step: bool,
    /// Alıştırma kontrolü: `input()` prints no prompt, so only the
    /// program's answers are compared. Not with [`Spec::step`].
    pub check: bool,
}

/// A running program. Dropping it stops the program.
#[derive(Debug)]
pub struct Run {
    child: Arc<Mutex<Child>>,
    /// On Windows, the Job Object holding the program and everything it
    /// starts; closing it ends them all.
    job: Arc<Mutex<Option<limits::Job>>>,
    stdin: Option<ChildStdin>,
    stopped: Arc<AtomicBool>,
    /// The start of the wrapper's commands: the record separator and this
    /// run's nonce.
    control: String,
}

impl Run {
    /// Starts the program. Events arrive on the returned stream until
    /// [`Event::Exited`], after which it ends.
    pub fn start(spec: &Spec) -> io::Result<(Run, UnboundedReceiver<Event>)> {
        let nonce = nonce();
        let mut command = Command::new(&spec.python);
        // -I: ignore PYTHON* variables and the user's site folder; -X utf8
        // and -u: UTF-8, unbuffered; -B: no __pycache__ in the student's
        // folder. Paths are separate arguments, never one command string.
        command
            .args(["-I", "-X", "utf8", "-u", "-B"])
            .arg(&spec.wrapper)
            .arg(&nonce)
            .arg(&spec.file)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if spec.step {
            command.arg("adim");
        } else if spec.check {
            command.arg("kontrol");
        }
        let control = format!("{RECORD}{nonce}");
        if let Some(folder) = spec.file.parent() {
            command.current_dir(folder);
        }
        clean_environment(&mut command);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
            // No console window, and a little less CPU than the editor, so
            // an endless loop never makes typing slow.
            command.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
        }

        let started = Instant::now();
        let mut child = command.spawn()?;
        // Python takes tens of milliseconds to start, long before the
        // student's code could start another program.
        let job = Arc::new(Mutex::new(limits::job_for(&child)));
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let child = Arc::new(Mutex::new(child));
        let stopped = Arc::new(AtomicBool::new(false));
        let (events, receiver) = unbounded();

        // When the program last wrote anything, in milliseconds since it
        // started.
        let heard = Arc::new(AtomicU64::new(0));
        let (done, readers_done) = mpsc::channel();
        if let Some(stdout) = stdout {
            let events = events.clone();
            let done = done.clone();
            let heard = Arc::clone(&heard);
            thread::spawn(move || {
                read_stream(stdout, |text| {
                    heard.store(millis(started.elapsed()), Ordering::SeqCst);
                    let _ = events.unbounded_send(Event::Output(text));
                });
                let _ = done.send(());
            });
        }
        if let Some(stderr) = stderr {
            let events = events.clone();
            let done = done.clone();
            let heard = Arc::clone(&heard);
            thread::spawn(move || {
                let mut parser = StderrParser::new(nonce);
                read_stream(stderr, |text| {
                    heard.store(millis(started.elapsed()), Ordering::SeqCst);
                    parser.push(&text, &events);
                });
                parser.finish(&events);
                let _ = done.send(());
            });
        }
        drop(done);

        let waiter_child = Arc::clone(&child);
        let waiter_job = Arc::clone(&job);
        let waiter_stopped = Arc::clone(&stopped);
        let watch = Watch {
            memory_limit: spec.memory_limit,
            busy_after: spec.busy_after,
            started,
            heard,
            events: events.clone(),
        };
        thread::spawn(move || {
            let over = AtomicBool::new(false);
            let code = wait(&waiter_child, &waiter_job, &watch, &over);
            let elapsed = started.elapsed();
            // Nothing the program started stays running after it.
            close_job(&waiter_job);
            let deadline = Instant::now() + DRAIN;
            for _ in 0..2 {
                let left = deadline.saturating_duration_since(Instant::now());
                if readers_done.recv_timeout(left).is_err() {
                    break;
                }
            }
            let _ = events.unbounded_send(Event::Exited(Exit {
                code,
                elapsed,
                stopped: waiter_stopped.load(Ordering::SeqCst),
                memory_limit: over.load(Ordering::SeqCst),
            }));
        });

        Ok((
            Run {
                child,
                job,
                stdin,
                stopped,
                control,
            },
            receiver,
        ))
    }

    /// Sends one line to the program's `input()`.
    pub fn send_line(&mut self, line: &str) -> io::Result<()> {
        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?;
        stdin.write_all(line.as_bytes())?;
        stdin.write_all(b"\n")?;
        stdin.flush()
    }

    /// Adım adım çalıştır: runs the line the program stopped at, then stops
    /// again before the next one.
    pub fn step(&mut self) -> io::Result<()> {
        let command = format!("{}adim", self.control);
        self.send_line(&command)
    }

    /// Adım adım çalıştır: runs on to the end without stopping.
    pub fn run_free(&mut self) -> io::Result<()> {
        let command = format!("{}devam", self.control);
        self.send_line(&command)
    }

    /// Ends the input: the next `input()` raises `EOFError`.
    pub fn end_input(&mut self) {
        self.stdin = None;
    }

    /// Stops the program (Durdur).
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Ok(mut child) = self.child.lock() {
            let _ = child.kill();
        }
        close_job(&self.job);
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        if let Ok(mut child) = self.child.lock()
            && matches!(child.try_wait(), Ok(None))
        {
            self.stopped.store(true, Ordering::SeqCst);
            let _ = child.kill();
        }
        close_job(&self.job);
    }
}

/// Closes the run's job, which ends every process still in it.
fn close_job(job: &Mutex<Option<limits::Job>>) {
    if let Ok(mut job) = job.lock() {
        let _ = job.take();
    }
}

/// What the waiting thread keeps an eye on.
struct Watch {
    memory_limit: usize,
    busy_after: Duration,
    started: Instant,
    /// See `heard` in [`Run::start`].
    heard: Arc<AtomicU64>,
    events: UnboundedSender<Event>,
}

fn millis(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

/// Decides when a quiet program has been busy long enough for
/// [`Event::LongRunning`]: it counts the processor time used since the
/// program last wrote something, so a program sleeping or waiting for
/// `input()` is never reported.
#[derive(Debug, Default)]
struct Quiet {
    /// The `heard` value this quiet stretch started at.
    since: u64,
    /// Processor time used when it started, once known.
    cpu_at_start: Option<Duration>,
    told: bool,
}

impl Quiet {
    /// `heard` and `now` are milliseconds since the start. True when the
    /// event should be sent now.
    fn look(&mut self, heard: u64, now: u64, cpu: Option<Duration>, busy_after: Duration) -> bool {
        if heard != self.since || self.cpu_at_start.is_none() {
            if heard != self.since {
                self.told = false;
            }
            self.since = heard;
            self.cpu_at_start = cpu;
            return false;
        }
        let (Some(cpu), Some(at_start)) = (cpu, self.cpu_at_start) else {
            return false;
        };
        let quiet = Duration::from_millis(now.saturating_sub(self.since));
        // Half a processor's time: a loop on a busy school PC still counts.
        if !self.told && quiet >= busy_after && cpu.saturating_sub(at_start) >= busy_after / 2 {
            self.told = true;
            return true;
        }
        false
    }
}

/// Waits for the process without holding the lock between looks, so
/// [`Run::stop`] can always take it. Stops the program when it uses more
/// than the memory limit, and says so in `over`; sends
/// [`Event::LongRunning`].
fn wait(
    child: &Mutex<Child>,
    job: &Mutex<Option<limits::Job>>,
    watch: &Watch,
    over: &AtomicBool,
) -> Option<i32> {
    let mut looks = 0u32;
    let mut quiet = Quiet::default();
    loop {
        {
            let Ok(mut child) = child.lock() else {
                return None;
            };
            match child.try_wait() {
                Ok(Some(status)) => return status.code(),
                Ok(None) => {}
                Err(_) => return None,
            }
            looks += 1;
            if looks.is_multiple_of(MEMORY_EVERY) {
                if !over.load(Ordering::SeqCst)
                    && limits::memory(&child).is_some_and(|used| used > watch.memory_limit)
                {
                    over.store(true, Ordering::SeqCst);
                    let _ = child.kill();
                }
                let cpu = limits::cpu_time(&child, job);
                let heard = watch.heard.load(Ordering::SeqCst);
                let now = millis(watch.started.elapsed());
                if quiet.look(heard, now, cpu, watch.busy_after) {
                    let _ = watch.events.unbounded_send(Event::LongRunning);
                }
            }
        }
        thread::sleep(Duration::from_millis(15));
    }
}

/// Windows: a Job Object per run, and the memory a process has committed.
#[cfg(windows)]
mod limits {
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use std::time::Duration;

    pub type Job = win32job::Job;

    /// A job that ends all its processes when closed, holding `child`.
    /// `None` when Windows refuses (the run still works, Durdur then ends
    /// only the program itself).
    pub fn job_for(child: &Child) -> Option<Job> {
        let mut info = win32job::ExtendedLimitInfo::new();
        info.limit_kill_on_job_close();
        let job = Job::create_with_limit_info(&info).ok()?;
        job.assign_process(child.as_raw_handle() as isize).ok()?;
        Some(job)
    }

    /// Private committed memory, in bytes.
    pub fn memory(child: &Child) -> Option<usize> {
        win32job::utils::get_process_memory_info(child.as_raw_handle() as isize)
            .ok()
            .map(|counters| counters.private_usage)
    }

    /// Processor time used by every process in the job so far.
    pub fn cpu_time(_child: &Child, job: &std::sync::Mutex<Option<Job>>) -> Option<Duration> {
        let job = job.lock().ok()?;
        let info = job.as_ref()?.query_basic_and_io_accounting_info().ok()?;
        Some(info.total_user_time + info.total_kernel_time)
    }
}

/// Elsewhere (development, Linux CI): no job; memory from `/proc`.
#[cfg(not(windows))]
mod limits {
    use std::process::Child;
    use std::time::Duration;

    #[derive(Debug)]
    pub struct Job;

    pub fn job_for(_child: &Child) -> Option<Job> {
        None
    }

    /// Resident memory, in bytes (Linux only).
    pub fn memory(child: &Child) -> Option<usize> {
        let statm = std::fs::read_to_string(format!("/proc/{}/statm", child.id())).ok()?;
        let pages: usize = statm.split_whitespace().nth(1)?.parse().ok()?;
        Some(pages * 4096)
    }

    /// Processor time the program itself used (Linux only; Linux counts
    /// it in hundredths of a second).
    pub fn cpu_time(child: &Child, _job: &std::sync::Mutex<Option<Job>>) -> Option<Duration> {
        let stat = std::fs::read_to_string(format!("/proc/{}/stat", child.id())).ok()?;
        // The name in brackets may hold spaces; fields 14 and 15 count
        // from just after it.
        let mut fields = stat.rsplit_once(')')?.1.split_whitespace().skip(11);
        let user: u64 = fields.next()?.parse().ok()?;
        let system: u64 = fields.next()?.parse().ok()?;
        Some(Duration::from_millis((user + system) * 10))
    }
}

/// Only what Python and a GUI window need; nothing else from Kodevi's
/// environment reaches the student's program.
fn clean_environment(command: &mut Command) {
    const KEEP: &[&str] = &[
        "SYSTEMROOT",
        "SYSTEMDRIVE",
        "WINDIR",
        "TEMP",
        "TMP",
        "USERPROFILE",
        "HOMEDRIVE",
        "HOMEPATH",
        "APPDATA",
        "LOCALAPPDATA",
        "PATH",
        "PATHEXT",
        "COMSPEC",
        "NUMBER_OF_PROCESSORS",
        "PROCESSOR_ARCHITECTURE",
        "HOME",
        "LANG",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
    ];
    command.env_clear();
    for (name, value) in std::env::vars_os() {
        let upper = name.to_string_lossy().to_ascii_uppercase();
        if KEEP.contains(&upper.as_str()) {
            command.env(name, value);
        }
    }
}

/// A random hex string, new for every run.
fn nonce() -> String {
    let part = || {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default(),
        );
        hasher.finish()
    };
    format!("{:016x}{:016x}", part(), part())
}

/// Reads until the end, handing over text as it arrives. A UTF-8 character
/// split across reads waits for its other bytes.
fn read_stream(mut stream: impl Read, mut emit: impl FnMut(String)) {
    let mut buffer = [0u8; 8192];
    let mut pending = Vec::new();
    loop {
        let read = match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        pending.extend_from_slice(&buffer[..read]);
        let valid = match std::str::from_utf8(&pending) {
            Ok(_) => pending.len(),
            Err(e) if e.error_len().is_none() => e.valid_up_to(),
            // Invalid bytes (not a cut character): show them replaced.
            Err(_) => pending.len(),
        };
        if valid > 0 {
            let text = String::from_utf8_lossy(&pending[..valid]).into_owned();
            pending.drain(..valid);
            emit(text);
        }
    }
    if !pending.is_empty() {
        emit(String::from_utf8_lossy(&pending).into_owned());
    }
}

/// Splits stderr into the program's own text and the wrapper's messages.
struct StderrParser {
    marker: String,
    partial: String,
}

impl StderrParser {
    fn new(nonce: String) -> Self {
        Self {
            marker: format!("{RECORD}{nonce}"),
            partial: String::new(),
        }
    }

    fn push(&mut self, text: &str, events: &UnboundedSender<Event>) {
        self.partial.push_str(text);
        while let Some(end) = self.partial.find('\n') {
            let line: String = self.partial.drain(..=end).collect();
            self.line(&line, events);
        }
        // Text without a message start can be shown before its line ends.
        if !self.partial.is_empty() && !self.partial.contains(RECORD) {
            let text = std::mem::take(&mut self.partial);
            let _ = events.unbounded_send(Event::Stderr(text));
        }
    }

    fn line(&self, line: &str, events: &UnboundedSender<Event>) {
        let Some(at) = line.find(&self.marker) else {
            let _ = events.unbounded_send(Event::Stderr(line.to_string()));
            return;
        };
        if at > 0 {
            let _ = events.unbounded_send(Event::Stderr(line[..at].to_string()));
        }
        let json = line[at + self.marker.len()..].trim_end();
        if let Some(event) = message(json) {
            let _ = events.unbounded_send(event);
        }
    }

    fn finish(mut self, events: &UnboundedSender<Event>) {
        if !self.partial.is_empty() {
            let rest = std::mem::take(&mut self.partial);
            self.line(&rest, events);
        }
    }
}

fn message(json: &str) -> Option<Event> {
    #[derive(Deserialize)]
    struct Kind {
        t: String,
    }
    #[derive(Deserialize)]
    struct Input {
        line: Option<u32>,
    }
    match serde_json::from_str::<Kind>(json).ok()?.t.as_str() {
        "input" => serde_json::from_str::<Input>(json)
            .ok()
            .map(|input| Event::WaitingForInput { line: input.line }),
        "error" => serde_json::from_str(json).ok().map(Event::Error),
        "step" => serde_json::from_str(json).ok().map(Event::Step),
        _ => None,
    }
}

mod to_end;
pub use to_end::{Ending, Finished, run_to_end};

#[cfg(test)]
mod tests;
