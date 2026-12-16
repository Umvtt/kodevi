//! Kodevi's quiet auto-update, built on Velopack.
//!
//! - [`startup`] must run first thing in `main`: Velopack uses it to run
//!   install, update and uninstall hooks.
//! - [`Updater`] checks for a new version, downloads it in the background,
//!   and applies it when the student agrees (or when Kodevi closes).
//!
//! The only network request Kodevi makes lives here; it is documented in
//! `docs/AG-ISTEKLERI.md`. Integrity checks are described in
//! `docs/GUVENLIK.md`.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::{Duration, SystemTime};

pub mod file_type;
pub mod shortcut;

use velopack::sources::{FileSource, HttpSource, UpdateSource};
use velopack::{UpdateCheck, UpdateManager, VelopackApp, VelopackAsset, VelopackAssetFeed};

/// Where updates come from: the assets of the "guncellemeler" GitHub release,
/// a fixed update channel. Each version's own release then holds only the
/// files people download (Setup.exe, Portable.zip). The channel is filled
/// only when a person publishes a version (`.github/workflows/guncelleme-kanali.yml`).
/// A plain download address (not the GitHub API) avoids the API's per-IP
/// rate limit, which a whole classroom behind one school IP would hit.
pub const FEED_URL: &str = "https://github.com/Umvtt/kodevi/releases/download/guncellemeler";

/// Overrides [`FEED_URL`] with a local folder or another address. Used by the
/// end-to-end update test and by schools that mirror updates on their own server.
pub const FEED_ENV: &str = "KODEVI_GUNCELLEME_ADRESI";

/// Kodevi checks for updates at most this often on its own.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// Runs Velopack's install, update and uninstall hooks. Call it first in
/// `main`, before anything else; during installation it exits the process.
///
/// Downloaded updates are not applied automatically at startup: Kodevi asks
/// the student first (see [`Updater::pending`]).
pub fn startup() {
    let app = VelopackApp::build().set_auto_apply_on_startup(false);
    // The hooks run from the installed `kodevi.exe`; the update hook also
    // gives Kodevis installed before the entry existed their entry.
    #[cfg(windows)]
    let app = app
        .on_after_install_fast_callback(|_| add_shortcut())
        .on_after_update_fast_callback(|_| add_shortcut())
        .on_before_uninstall_fast_callback(|_| {
            shortcut::remove();
            file_type::remove();
        });
    let mut app = app;
    app.run();
}

/// The Start menu entry and the `.kdv` file type, for this student only.
#[cfg(windows)]
fn add_shortcut() {
    if let Some(root) = install_root() {
        shortcut::add(&root);
        file_type::add(&root);
    }
}

/// The folder that holds `Update.exe` and `current`, for an installed or
/// portable Kodevi.
fn install_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.parent()?.to_path_buf())
}

/// Starts Velopack's uninstaller for this Kodevi. Kodevi should exit right
/// after: the uninstaller stops what still runs from its folder. Files the
/// student saved elsewhere are never touched.
pub fn uninstall() -> Result<(), UninstallError> {
    let root = install_root().ok_or(UninstallError::NotInstalled)?;
    let update = root.join("Update.exe");
    if !update.is_file() {
        return Err(UninstallError::NotInstalled);
    }
    if root.join(".portable").exists() {
        return Err(UninstallError::Portable);
    }
    std::process::Command::new(update)
        .args(["--silent", "uninstall"])
        .spawn()
        .map(drop)
        .map_err(|e| UninstallError::Failed(e.to_string()))
}

/// Why [`uninstall`] did not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UninstallError {
    /// Not installed with the installer (for example `cargo run`).
    NotInstalled,
    /// The portable copy: deleting its folder removes it.
    Portable,
    Failed(String),
}

/// Whether [`uninstall`] can work for this Kodevi, for showing its button.
pub fn can_uninstall() -> bool {
    install_root()
        .is_some_and(|root| root.join("Update.exe").is_file() && !root.join(".portable").exists())
}

/// Why an update step did not work.
#[derive(Debug)]
pub enum UpdateError {
    /// Kodevi is not installed with the installer (for example `cargo run`),
    /// so there is nothing to update.
    NotInstalled,
    /// No internet, a school filter, or a server error. Kodevi stays quiet
    /// and tries again later.
    Failed(String),
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UpdateError::NotInstalled => write!(f, "Kodevi is not installed with the installer"),
            UpdateError::Failed(reason) => write!(f, "update failed: {reason}"),
        }
    }
}

impl std::error::Error for UpdateError {}

/// The result of a successful check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckOutcome {
    /// Kodevi is already the newest version.
    UpToDate,
    /// A newer version was downloaded and is ready to apply.
    Ready { version: String },
}

/// Checks, downloads and applies updates for an installed Kodevi.
#[derive(Clone)]
pub struct Updater {
    manager: UpdateManager,
}

impl std::fmt::Debug for Updater {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Updater")
            .field("version", &self.current_version())
            .finish()
    }
}

impl Updater {
    /// Connects to the update feed. Fails with [`UpdateError::NotInstalled`]
    /// when Kodevi was not installed by the installer.
    pub fn new() -> Result<Self, UpdateError> {
        // An empty variable counts as unset, so a half-cleared setting never
        // turns into "update from the current folder".
        let feed = std::env::var(FEED_ENV)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| FEED_URL.to_string());
        let source = PrivateSource::new(&feed);
        let manager =
            UpdateManager::new(source, None, None).map_err(|_| UpdateError::NotInstalled)?;
        Ok(Self { manager })
    }

    /// The installed version, for example `0.1.0`.
    pub fn current_version(&self) -> String {
        self.manager.get_current_version_as_string()
    }

    /// The clock that limits automatic checks. Its file sits in Kodevi's
    /// install folder (`%LocalAppData%\Kodevi`), next to the `current`
    /// folder: updates keep it and uninstalling removes it.
    pub fn clock(&self) -> Option<CheckClock> {
        let exe = std::env::current_exe().ok()?;
        let root = exe.parent()?.parent()?;
        Some(CheckClock::new(root.join("son-guncelleme-denetimi.txt")))
    }

    /// A version that was downloaded earlier and waits to be applied.
    pub fn pending(&self) -> Option<String> {
        self.manager
            .get_update_pending_restart()
            .map(|asset| asset.Version)
    }

    /// Checks for a newer version and downloads it. Safe to call from a
    /// worker thread; it blocks while downloading.
    pub fn check_and_download(&self) -> Result<CheckOutcome, UpdateError> {
        let failed = |e: velopack::Error| UpdateError::Failed(e.to_string());
        match self.manager.check_for_updates().map_err(failed)? {
            UpdateCheck::RemoteIsEmpty | UpdateCheck::NoUpdateAvailable => {
                Ok(CheckOutcome::UpToDate)
            }
            UpdateCheck::UpdateAvailable(info) => {
                self.manager.download_updates(&info, None).map_err(failed)?;
                Ok(CheckOutcome::Ready {
                    version: info.TargetFullRelease.Version.clone(),
                })
            }
        }
    }

    /// Closes Kodevi, applies the downloaded update and starts Kodevi again.
    /// Does not return when it works.
    pub fn restart_and_apply(&self) -> Result<(), UpdateError> {
        let asset = self.pending_asset()?;
        self.manager
            .apply_updates_and_restart(asset)
            .map_err(|e| UpdateError::Failed(e.to_string()))
    }

    /// Applies the downloaded update right after Kodevi closes, without
    /// starting it again. Call it just before exiting. The next start is the
    /// new version.
    pub fn apply_after_exit(&self) -> Result<(), UpdateError> {
        let asset = self.pending_asset()?;
        self.manager
            .wait_exit_then_apply_updates(asset, true, false, Vec::<String>::new())
            .map_err(|e| UpdateError::Failed(e.to_string()))
    }

    fn pending_asset(&self) -> Result<VelopackAsset, UpdateError> {
        self.manager
            .get_update_pending_restart()
            .ok_or_else(|| UpdateError::Failed("no downloaded update".to_string()))
    }
}

/// An update source that never sends Velopack's per-install "staging id".
///
/// Velopack adds a random, stable id to every feed request so a developer can
/// roll an update out to a percentage of users. Kodevi has one channel and no
/// tracking, so the id is left empty. The request still says which version is
/// installed (`localVersion`) and the app name (`id=Kodevi`); neither says
/// anything about the student.
struct PrivateSource {
    inner: Box<dyn UpdateSource>,
}

impl PrivateSource {
    fn new(feed: &str) -> Self {
        let inner: Box<dyn UpdateSource> =
            if feed.starts_with("https://") || feed.starts_with("http://") {
                Box::new(HttpSource::new(feed))
            } else {
                Box::new(FileSource::new(feed))
            };
        Self { inner }
    }
}

impl UpdateSource for PrivateSource {
    fn get_release_feed(
        &self,
        channel: &str,
        app: &velopack::bundle::Manifest,
        _staged_user_id: &str,
    ) -> Result<VelopackAssetFeed, velopack::Error> {
        self.inner.get_release_feed(channel, app, "")
    }

    fn download_release_entry(
        &self,
        asset: &VelopackAsset,
        local_file: &Path,
        progress: Option<Sender<i16>>,
    ) -> Result<(), velopack::Error> {
        self.inner
            .download_release_entry(asset, local_file, progress)
    }
}

/// Remembers when Kodevi last checked successfully, so it checks at most
/// once every [`CHECK_INTERVAL`]. The file holds one number: seconds since 1970.
pub struct CheckClock {
    path: PathBuf,
}

impl CheckClock {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Whether an automatic check is due now.
    pub fn is_due(&self, now: SystemTime) -> bool {
        is_due(self.last(), now)
    }

    /// Records a successful check. Errors are ignored: at worst Kodevi checks
    /// again on the next start.
    pub fn record(&self, now: SystemTime) {
        let seconds = now
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        if let Some(folder) = self.path.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let _ = std::fs::write(&self.path, seconds.to_string());
    }

    fn last(&self) -> Option<SystemTime> {
        let text = std::fs::read_to_string(&self.path).ok()?;
        let seconds: u64 = text.trim().parse().ok()?;
        SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(seconds))
    }
}

/// An automatic check is due when there was none yet, when the last one was
/// at least [`CHECK_INTERVAL`] ago, or when the clock went backwards.
pub fn is_due(last: Option<SystemTime>, now: SystemTime) -> bool {
    match last {
        None => true,
        Some(last) => match now.duration_since(last) {
            Ok(elapsed) => elapsed >= CHECK_INTERVAL,
            Err(_) => true,
        },
    }
}

/// How long to wait before retrying after a failed check: 15 minutes, then
/// 1 hour, then every 4 hours.
pub fn retry_delay(failures: u32) -> Duration {
    match failures {
        0 | 1 => Duration::from_secs(15 * 60),
        2 => Duration::from_secs(60 * 60),
        _ => Duration::from_secs(4 * 60 * 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_at_most_daily() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        assert!(is_due(None, now));
        assert!(!is_due(Some(now - Duration::from_secs(3600)), now));
        assert!(is_due(Some(now - CHECK_INTERVAL), now));
        // A clock that moved backwards must not block checks forever.
        assert!(is_due(Some(now + Duration::from_secs(3600)), now));
    }

    #[test]
    fn clock_survives_missing_and_broken_files() {
        let folder =
            std::env::temp_dir().join(format!("kodevi-update-test-{}", std::process::id()));
        let clock = CheckClock::new(folder.join("son-denetim.txt"));
        let now = SystemTime::now();
        assert!(clock.is_due(now), "no file yet");
        clock.record(now);
        assert!(!clock.is_due(now));
        std::fs::write(folder.join("son-denetim.txt"), "bozuk").unwrap();
        assert!(clock.is_due(now), "a broken file means check again");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn retries_slow_down() {
        assert!(retry_delay(1) < retry_delay(2));
        assert!(retry_delay(2) < retry_delay(3));
        assert_eq!(retry_delay(3), retry_delay(10));
    }

    #[test]
    fn not_installed_is_reported_not_panicked() {
        // `cargo test` runs outside an installed Kodevi.
        assert!(matches!(Updater::new(), Err(UpdateError::NotInstalled)));
    }
}
