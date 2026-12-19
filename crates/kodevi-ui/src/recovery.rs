//! Recovery copies of unsaved work.
//!
//! Every Kodevi window owns a session folder, `kurtarma/<time>-<pid>-<n>/`, in
//! Kodevi's data folder. While a file has unsaved changes, a worker thread
//! keeps a copy of its text there, written at most [`DELAY`] after a change.
//! The UI thread only hands over a clone of the rope (cheap: ropes share
//! their nodes), so typing never waits for the disk, and with no changes
//! nothing wakes up.
//!
//! The session holds a lock on `oturum.kilit` for as long as it runs. The
//! system releases the lock when the process dies, even after a power cut,
//! so at start a folder whose lock can be taken belongs to a Kodevi that did
//! not close properly. A clean exit deletes the session folder.
//!
//! Release builds abort on panic, so nothing is dropped then. A panic hook
//! asks the worker to write what it holds before the process ends.
//!
//! The same thread also writes Kodevi's small state files (settings, the
//! list of open files), so the UI thread never waits for a disk.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use kodevi_editor::Rope;
use kodevi_editor::encoding::{Encoding, LineEnding};

/// Longest time a change waits before its copy is written.
pub const DELAY: Duration = Duration::from_secs(2);

const FOLDER: &str = "kurtarma";
const LOCK: &str = "oturum.kilit";
const EXTENSION: &str = "kurtarma";
const MAGIC: &str = "kodevi-kurtarma 1";
/// Left in the recovery folder when Kodevi itself fails, so the next start
/// can say so (D-161). It holds nothing but its name.
const CRASH_MARK: &str = "beklenmedik-kapanis";
const SEPARATOR: &str = "\n---\n";

/// What is needed to reopen a file as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meta {
    pub name: String,
    /// `None` for a file that was never saved.
    pub path: Option<PathBuf>,
    pub encoding: Encoding,
    pub line_ending: LineEnding,
    /// Index into the example gallery, for an edited example.
    pub example: Option<usize>,
}

/// A copy found at start, from a Kodevi that did not close properly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recovered {
    pub meta: Meta,
    pub text: String,
}

/// The copies left by Kodevi windows that did not close properly.
#[derive(Debug, Clone, Default)]
pub struct Found {
    /// Their session folders, removed once the student decides.
    pub folders: Vec<PathBuf>,
    pub files: Vec<Recovered>,
}

impl Found {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

enum Job {
    Write {
        id: u64,
        text: Rope,
        meta: Meta,
    },
    Forget(u64),
    /// A small file to write soon, wherever it lives.
    File {
        path: PathBuf,
        bytes: Vec<u8>,
    },
    /// Removes these folders once the copies waiting now are written.
    RemoveAfterWrite(Vec<PathBuf>),
    /// Writes everything waiting now, then answers.
    WriteNow(Sender<()>),
}

/// The running session: its folder, its lock and its writer thread.
pub struct Recovery {
    /// Tells this session's panic slot apart from another one's.
    serial: u64,
    folder: PathBuf,
    sender: Option<Sender<Job>>,
    worker: Option<JoinHandle<()>>,
    lock: Option<File>,
}

impl std::fmt::Debug for Recovery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Recovery")
            .field("folder", &self.folder)
            .finish_non_exhaustive()
    }
}

impl Recovery {
    /// Starts a session folder under `root` (Kodevi's data folder).
    pub fn start(root: &Path) -> io::Result<Self> {
        Self::start_with_delay(root, DELAY)
    }

    /// [`Recovery::start`] with another wait before copies are written.
    fn start_with_delay(root: &Path, delay: Duration) -> io::Result<Self> {
        static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let serial = SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        // The serial keeps two sessions of one process apart even within the
        // same millisecond (tests start several).
        let folder = root
            .join(FOLDER)
            .join(format!("{stamp}-{}-{serial}", std::process::id()));
        fs::create_dir_all(&folder)?;
        let lock = File::create(folder.join(LOCK))?;
        lock.try_lock().map_err(io::Error::from)?;
        let (sender, receiver) = mpsc::channel();
        let worker_folder = folder.clone();
        let worker = std::thread::Builder::new()
            .name("kodevi-kurtarma".to_string())
            .spawn(move || work(&worker_folder, &receiver, delay))?;
        Ok(Self {
            serial,
            folder,
            sender: Some(sender),
            worker: Some(worker),
            lock: Some(lock),
        })
    }

    /// The text of a file with unsaved changes; written within [`DELAY`].
    pub fn write(&self, id: u64, text: Rope, meta: Meta) {
        self.send(Job::Write { id, text, meta });
    }

    /// Writes a small file at once, off the UI thread. Newer bytes for the
    /// same path replace older ones that were not written yet.
    pub fn write_file(&self, path: PathBuf, bytes: Vec<u8>) {
        self.send(Job::File { path, bytes });
    }

    /// The file was saved, its changes undone, or it was closed.
    pub fn forget(&self, id: u64) {
        self.send(Job::Forget(id));
    }

    /// Removes old session folders after the copies of their restored files
    /// have been written in this session, so no moment is left uncovered.
    pub fn remove_after_write(&self, mut folders: Vec<PathBuf>) {
        folders.retain(|f| *f != self.folder);
        self.send(Job::RemoveAfterWrite(folders));
    }

    /// Writes everything waiting now and returns once it is on disk.
    pub fn write_now(&self) {
        let (sender, receiver) = mpsc::channel();
        self.send(Job::WriteNow(sender));
        let _ = receiver.recv_timeout(Duration::from_secs(2));
    }

    /// Lets a panic hook write the waiting copies before the process ends.
    pub fn guard_panics(&self) {
        let Some(sender) = self.sender.clone() else {
            return;
        };
        if let (Some(parent), Ok(mut mark)) = (self.folder.parent(), CRASH_MARK_PATH.lock()) {
            *mark = Some(parent.join(CRASH_MARK));
        }
        let slot = PANIC_SENDER.get_or_init(|| Mutex::new(None));
        if let Ok(mut slot) = slot.lock() {
            *slot = Some((self.serial, sender));
        }
        static HOOK: std::sync::Once = std::sync::Once::new();
        HOOK.call_once(|| {
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                write_before_panic();
                previous(info);
            }));
        });
    }

    /// A clean exit: nothing is left unsaved that the student did not choose
    /// to throw away, so the session folder goes.
    pub fn finish(mut self) {
        self.stop();
        drop(self.lock.take());
        let _ = fs::remove_dir_all(&self.folder);
    }

    /// Ends the worker after it has written what it holds.
    fn stop(&mut self) {
        if let Some(slot) = PANIC_SENDER.get()
            && let Ok(mut slot) = slot.lock()
            && slot
                .as_ref()
                .is_some_and(|(serial, _)| *serial == self.serial)
        {
            *slot = None;
        }
        drop(self.sender.take());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }

    fn send(&self, job: Job) {
        if let Some(sender) = &self.sender {
            let _ = sender.send(job);
        }
    }

    #[cfg(test)]
    pub(crate) fn folder(&self) -> &Path {
        &self.folder
    }
}

impl Drop for Recovery {
    /// Without [`Recovery::finish`] the copies stay: this is the path of an
    /// unwinding panic, or of a test that plays a crash.
    fn drop(&mut self) {
        self.stop();
    }
}

/// The session whose copies a panic writes: its serial and its sender.
type PanicSlot = Mutex<Option<(u64, Sender<Job>)>>;

static PANIC_SENDER: OnceLock<PanicSlot> = OnceLock::new();
/// Where the crash mark goes: the recovery folder of this Kodevi's data.
static CRASH_MARK_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

fn write_before_panic() {
    if let Ok(mark) = CRASH_MARK_PATH.try_lock()
        && let Some(mark) = mark.as_ref()
    {
        let _ = fs::write(mark, b"");
    }
    let sender = PANIC_SENDER
        .get()
        .and_then(|slot| slot.try_lock().ok())
        .and_then(|slot| slot.as_ref().map(|(_, sender)| sender.clone()));
    if let Some(sender) = sender {
        let (done, wait) = mpsc::channel();
        if sender.send(Job::WriteNow(done)).is_ok() {
            let _ = wait.recv_timeout(Duration::from_secs(2));
        }
    }
}

/// The worker: collects the newest text per file and writes it once the
/// oldest waiting change is `delay` old.
fn work(folder: &Path, receiver: &mpsc::Receiver<Job>, delay: Duration) {
    let mut waiting: HashMap<u64, (Rope, Meta)> = HashMap::new();
    let mut files: HashMap<PathBuf, Vec<u8>> = HashMap::new();
    let mut remove: Vec<PathBuf> = Vec::new();
    let mut due: Option<Instant> = None;
    loop {
        let job = match due {
            Some(at) => match receiver.recv_timeout(at.saturating_duration_since(Instant::now())) {
                Ok(job) => Some(job),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            },
            None => match receiver.recv() {
                Ok(job) => Some(job),
                Err(_) => break,
            },
        };
        match job {
            Some(Job::Write { id, text, meta }) => {
                waiting.insert(id, (text, meta));
                due.get_or_insert_with(|| Instant::now() + delay);
            }
            Some(Job::File { path, bytes }) => {
                files.insert(path, bytes);
                due = Some(Instant::now());
            }
            Some(Job::Forget(id)) => {
                waiting.remove(&id);
                let _ = fs::remove_file(file_path(folder, id));
            }
            Some(Job::RemoveAfterWrite(folders)) => {
                remove.extend(folders);
                due.get_or_insert_with(|| Instant::now() + delay);
            }
            Some(Job::WriteNow(done)) => {
                write_all(folder, &mut waiting, &mut files, &mut remove);
                due = None;
                let _ = done.send(());
            }
            None => {
                write_all(folder, &mut waiting, &mut files, &mut remove);
                due = None;
            }
        }
    }
    write_all(folder, &mut waiting, &mut files, &mut remove);
}

fn write_all(
    folder: &Path,
    waiting: &mut HashMap<u64, (Rope, Meta)>,
    files: &mut HashMap<PathBuf, Vec<u8>>,
    remove: &mut Vec<PathBuf>,
) {
    for (path, bytes) in files.drain() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = kodevi_editor::file::save(&path, &bytes);
    }
    let mut all_written = true;
    for (id, (text, meta)) in waiting.drain() {
        let bytes = encode(&text, &meta);
        // A full disk or a missing folder must not stop the editor; the
        // next change tries again.
        all_written &= kodevi_editor::file::save(&file_path(folder, id), &bytes).is_ok();
    }
    if all_written {
        for old in remove.drain(..) {
            let _ = fs::remove_dir_all(old);
        }
    }
}

fn file_path(folder: &Path, id: u64) -> PathBuf {
    folder.join(format!("{id}.{EXTENSION}"))
}

/// The copies of every session folder under `root` whose Kodevi is gone.
/// Empty folders of such sessions are removed on the way.
pub fn find(root: &Path) -> Found {
    let mut found = Found::default();
    let Ok(entries) = fs::read_dir(root.join(FOLDER)) else {
        return found;
    };
    let mut folders: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    folders.sort();
    for folder in folders {
        // A Kodevi that is still open holds the lock.
        if let Ok(lock) = File::open(folder.join(LOCK))
            && lock.try_lock().is_err()
        {
            continue;
        }
        let mut files: Vec<(u64, Recovered)> = fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let path = entry.path();
                if path.extension()? != EXTENSION {
                    return None;
                }
                let id = path.file_stem()?.to_str()?.parse().ok()?;
                let bytes = fs::read(&path).ok()?;
                Some((id, decode(&bytes)?))
            })
            .collect();
        if files.is_empty() {
            let _ = fs::remove_dir_all(&folder);
            continue;
        }
        files.sort_by_key(|(id, _)| *id);
        found.files.extend(files.into_iter().map(|(_, f)| f));
        found.folders.push(folder);
    }
    found
}

/// Whether Kodevi itself failed last time (a crash mark under `root`). The
/// mark is removed, so it is told once.
pub fn failed_last_time(root: &Path) -> bool {
    let mark = root.join(FOLDER).join(CRASH_MARK);
    mark.exists() && fs::remove_file(&mark).is_ok()
}

/// Deletes the copies the student chose not to restore.
pub fn remove(found: &Found) {
    for folder in &found.folders {
        let _ = fs::remove_dir_all(folder);
    }
}

/// Kodevi's own data folder: next to the `current` folder of an installed
/// or portable Kodevi (updates keep it, uninstalling removes it), otherwise
/// the system's folder for app data.
pub fn data_folder() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    if dir.file_name().is_some_and(|n| n == "current")
        && let Some(root) = dir.parent()
        && root.join("Update.exe").is_file()
    {
        return Some(root.to_path_buf());
    }
    if cfg!(windows) {
        return std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Kodevi"));
    }
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .map(|d| d.join("kodevi"))
}

fn encoding_key(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Utf8 => "utf-8",
        Encoding::Utf8Bom => "utf-8-bom",
        Encoding::Utf16Le => "utf-16le",
        Encoding::Utf16Be => "utf-16be",
        Encoding::Windows1254 => "windows-1254",
    }
}

fn encoding_from_key(key: &str) -> Encoding {
    [
        Encoding::Utf8Bom,
        Encoding::Utf16Le,
        Encoding::Utf16Be,
        Encoding::Windows1254,
    ]
    .into_iter()
    .find(|e| encoding_key(*e) == key)
    .unwrap_or(Encoding::Utf8)
}

/// A small text header, then the text itself, always in UTF-8.
fn encode(text: &Rope, meta: &Meta) -> Vec<u8> {
    let one_line = |s: &str| !s.contains(['\n', '\r']);
    let mut out = String::with_capacity(text.len_bytes() + 200);
    out.push_str(MAGIC);
    out.push_str("\nad: ");
    out.push_str(&meta.name.replace(['\n', '\r'], " "));
    // A path that cannot be written on one line is dropped; the student
    // then saves the restored text with "Farklı kaydet".
    if let Some(path) = meta
        .path
        .as_ref()
        .and_then(|p| p.to_str())
        .filter(|p| one_line(p))
    {
        out.push_str("\nyol: ");
        out.push_str(path);
    }
    out.push_str("\nkodlama: ");
    out.push_str(encoding_key(meta.encoding));
    out.push_str("\nsatir-sonu: ");
    out.push_str(match meta.line_ending {
        LineEnding::Lf => "lf",
        LineEnding::CrLf => "crlf",
    });
    if let Some(example) = meta.example {
        out.push_str(&format!("\nornek: {example}"));
    }
    out.push_str(SEPARATOR);
    for chunk in text.chunks() {
        out.push_str(chunk);
    }
    out.into_bytes()
}

fn decode(bytes: &[u8]) -> Option<Recovered> {
    let all = std::str::from_utf8(bytes).ok()?;
    let (header, text) = all.split_once(SEPARATOR)?;
    let mut lines = header.lines();
    if lines.next()? != MAGIC {
        return None;
    }
    let mut meta = Meta {
        name: String::new(),
        path: None,
        encoding: Encoding::Utf8,
        line_ending: LineEnding::native(),
        example: None,
    };
    for line in lines {
        let Some((key, value)) = line.split_once(": ") else {
            continue;
        };
        match key {
            "ad" => meta.name = value.to_string(),
            "yol" => meta.path = Some(PathBuf::from(value)),
            "kodlama" => meta.encoding = encoding_from_key(value),
            "satir-sonu" => {
                meta.line_ending = if value == "crlf" {
                    LineEnding::CrLf
                } else {
                    LineEnding::Lf
                };
            }
            "ornek" => meta.example = value.parse().ok(),
            _ => {}
        }
    }
    if meta.name.is_empty() {
        meta.name = meta
            .path
            .as_deref()
            .map(crate::files::display_name)
            .unwrap_or_default();
    }
    Some(Recovered {
        meta,
        text: text.to_string(),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A fresh folder for one test.
    /// [`find`] after a session was dropped, as the next start sees it.
    ///
    /// Tests run in one process, next to tests that start Python. A child
    /// that is being started shares the open files of the whole process
    /// until it runs Python, the session lock included, so for a moment a
    /// crashed session can still look open. A real Kodevi looks for copies
    /// when it starts, before it runs anything, so only the tests wait.
    pub(crate) fn find_after_crash(root: &Path) -> Found {
        let start = std::time::Instant::now();
        loop {
            let found = find(root);
            if !found.is_empty() || start.elapsed() > Duration::from_secs(2) {
                return found;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub(crate) fn temp_root(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("kodevi-kurtarma-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn meta(name: &str) -> Meta {
        Meta {
            name: name.to_string(),
            path: Some(PathBuf::from("/okul/ödev/asal mı.py")),
            encoding: Encoding::Windows1254,
            line_ending: LineEnding::CrLf,
            example: None,
        }
    }

    #[test]
    fn header_and_text_round_trip() {
        let text = Rope::from_str("x = 'ğüşıöç'\n---\nprint(x)\n");
        let mut m = meta("asal mı.py");
        m.example = Some(3);
        let back = decode(&encode(&text, &m)).unwrap();
        assert_eq!(back.meta, m);
        assert_eq!(back.text, text.to_string());

        let mut no_path = meta("adsiz-1.py");
        no_path.path = None;
        no_path.encoding = Encoding::Utf8;
        let back = decode(&encode(&Rope::from_str(""), &no_path)).unwrap();
        assert_eq!(back.meta, no_path);
        assert_eq!(back.text, "");
        assert!(decode(b"something else\n---\nx").is_none());
    }

    #[test]
    fn a_crash_leaves_copies_and_a_clean_exit_does_not() {
        let root = temp_root("cokme");
        let session = Recovery::start(&root).unwrap();
        session.write(1, Rope::from_str("a = 1\n"), meta("bir.py"));
        session.write(2, Rope::from_str("b = 2\n"), meta("iki.py"));
        session.write(1, Rope::from_str("a = 10\n"), meta("bir.py"));
        session.write_now();
        // While it runs, another window must not offer its files.
        assert!(find(&root).is_empty());
        session.forget(2);
        // Dropped without `finish`: a crash.
        drop(session);

        let found = find_after_crash(&root);
        assert_eq!(found.folders.len(), 1);
        assert_eq!(found.files.len(), 1);
        assert_eq!(found.files[0].text, "a = 10\n");
        assert_eq!(found.files[0].meta.name, "bir.py");

        let clean = Recovery::start(&root).unwrap();
        clean.write(7, Rope::from_str("c"), meta("uc.py"));
        let folder = clean.folder().to_path_buf();
        clean.finish();
        assert!(!folder.exists());

        remove(&found);
        assert!(find(&root).is_empty());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn changes_are_written_after_the_delay_without_asking() {
        let root = temp_root("gecikme");
        let session = Recovery::start(&root).unwrap();
        session.write(5, Rope::from_str("x"), meta("x.py"));
        let file = file_path(session.folder(), 5);
        assert!(!file.exists());
        let start = Instant::now();
        // A busy test machine can be seconds late; only "not before the
        // delay" is what this test is about.
        while !file.exists() && start.elapsed() < DELAY + Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(file.exists());
        assert!(start.elapsed() >= DELAY - Duration::from_millis(100));
        session.finish();
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_panic_writes_the_waiting_copies_at_once() {
        let root = temp_root("panik");
        // The timer would wait a minute, so a file on disk right after the
        // panic was written by the hook. (Timing the panic itself is not
        // reliable: printing a backtrace on Windows can take seconds.)
        let session = Recovery::start_with_delay(&root, Duration::from_secs(60)).unwrap();
        session.guard_panics();
        session.write(9, Rope::from_str("kaybolmasin"), meta("p.py"));
        let file = file_path(session.folder(), 9);
        let caught = std::panic::catch_unwind(|| panic!("deneme"));
        assert!(caught.is_err());
        let back = decode(&fs::read(&file).unwrap()).unwrap();
        assert_eq!(back.text, "kaybolmasin");
        // The next start is told once that Kodevi itself failed (D-161).
        assert!(failed_last_time(&root));
        assert!(!failed_last_time(&root));
        session.finish();
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn old_folders_go_only_after_the_new_copies_are_written() {
        let root = temp_root("tasima");
        let old = Recovery::start(&root).unwrap();
        old.write(1, Rope::from_str("eski"), meta("e.py"));
        drop(old);
        let found = find_after_crash(&root);
        assert_eq!(found.files.len(), 1);

        // A long delay: on a busy machine the normal 2 s could pass before
        // the first check below.
        let session = Recovery::start_with_delay(&root, Duration::from_secs(60)).unwrap();
        session.write(1, Rope::from_str("eski"), meta("e.py"));
        session.remove_after_write(found.folders.clone());
        assert!(found.folders[0].exists());
        session.write_now();
        assert!(!found.folders[0].exists());
        assert!(file_path(session.folder(), 1).exists());
        session.finish();
        let _ = fs::remove_dir_all(root);
    }
}
