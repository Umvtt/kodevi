//! The application state, its messages and how they change the state.
//! Drawing lives in [`crate::view`].

use std::time::{Duration, SystemTime};

use iced::keyboard::{self, Key, key};
use iced::{Element, Subscription, Task, Theme, window};
use kodevi_i18n::t;
use kodevi_theme::ThemeKind;
use kodevi_update::{CheckOutcome, Updater};

use crate::style;

/// The side panels, opened from the activity bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Dosyalar,
    Ara,
    Akis,
    Hatalar,
    Ayarlar,
}

/// An open tab in the editor area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Welcome,
    /// A bundled example program, by index into [`crate::examples::all`].
    Example(usize),
}

/// The tabs of the bottom panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottomTab {
    Cikti,
    Hatalar,
    Degiskenler,
}

/// Every screen that can be rendered with `kodevi --snapshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Welcome tab with the file panel open.
    Hosgeldin,
    /// An example program open in the code view, bottom panel visible.
    Kod,
    /// The search panel with a query.
    Ara,
    /// The settings panel.
    Ayarlar,
    /// The flowchart panel (empty state for now).
    Akis,
    /// A downloaded update: the prompt card and the settings panel.
    Guncelleme,
}

/// Where the automatic update stands. Shown in the status bar, in the
/// settings panel and, when an update is ready, in a prompt card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateState {
    /// Kodevi was not installed with the installer (for example `cargo run`).
    Unavailable,
    /// Waiting for the next check.
    Idle,
    Checking,
    UpToDate,
    /// A new version is downloaded and waits to be applied.
    Ready {
        version: String,
    },
    /// The last check failed (no internet, a school filter). Kodevi retries
    /// on its own, more slowly each time.
    Failed,
}

/// How long Kodevi waits after starting before the automatic check, so the
/// check never slows down the first seconds.
const STARTUP_CHECK_DELAY: Duration = Duration::from_secs(3);

impl Screen {
    pub const ALL: [Screen; 6] = [
        Screen::Hosgeldin,
        Screen::Kod,
        Screen::Ara,
        Screen::Ayarlar,
        Screen::Akis,
        Screen::Guncelleme,
    ];

    /// The name used on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Screen::Hosgeldin => "hosgeldin",
            Screen::Kod => "kod",
            Screen::Ara => "ara",
            Screen::Ayarlar => "ayarlar",
            Screen::Akis => "akis",
            Screen::Guncelleme => "guncelleme",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }
}

/// The whole app state.
#[derive(Debug)]
pub struct Kodevi {
    pub(crate) theme: ThemeKind,
    /// Set once the student picks a theme, so the Windows setting no longer
    /// overrides it.
    theme_chosen: bool,
    pub(crate) panel: Option<Panel>,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) active_tab: usize,
    pub(crate) bottom_tab: BottomTab,
    pub(crate) bottom_open: bool,
    pub(crate) code_size: f32,
    pub(crate) search: String,
    pub(crate) update: UpdateState,
    /// Whether the "new version ready" card is on screen.
    pub(crate) update_prompt: bool,
    /// Set when applying a downloaded update did not work.
    pub(crate) update_apply_failed: bool,
    updater: Option<Updater>,
    update_failures: u32,
    /// Bumped by every new check, so a result from an older, slower check
    /// is ignored and retries never pile up.
    update_generation: u32,
}

#[derive(Debug, Clone)]
pub enum Message {
    /// An activity bar item was clicked: open its panel, or close it if open.
    TogglePanel(Panel),
    OpenExample(usize),
    SelectTab(usize),
    CloseTab(usize),
    CloseActiveTab,
    NextTab,
    SelectBottomTab(BottomTab),
    ToggleBottomPanel,
    SearchChanged(String),
    CodeSize(SizeChange),
    ThemeSelected(ThemeKind),
    NextTheme,
    /// Windows told us whether it uses light or dark mode.
    SystemMode(iced::theme::Mode),
    /// The student asked for an update check.
    CheckUpdates,
    /// A background check finished. The number is the check's generation.
    UpdateChecked(u32, Result<CheckOutcome, String>),
    ShowUpdatePrompt,
    HideUpdatePrompt,
    RestartToUpdate,
    /// The window's close button was pressed.
    CloseRequested(window::Id),
}

#[derive(Debug, Clone, Copy)]
pub enum SizeChange {
    Larger,
    Smaller,
    Reset,
}

impl Kodevi {
    /// Starts the app, asks Windows for its light or dark setting and, for
    /// an installed Kodevi, starts the update check.
    ///
    /// An update downloaded in an earlier session is offered right away.
    /// Otherwise Kodevi checks a few seconds after starting, at most once a day.
    pub fn boot() -> (Self, Task<Message>) {
        let mut app = Self::new(ThemeKind::Gece);
        let mut tasks = vec![iced::system::theme().map(Message::SystemMode)];
        if let Ok(updater) = Updater::new() {
            let pending = updater.pending();
            let due = updater
                .clock()
                .is_none_or(|clock| clock.is_due(SystemTime::now()));
            app.updater = Some(updater);
            app.update = UpdateState::Idle;
            if let Some(version) = pending {
                app.update = UpdateState::Ready { version };
                app.update_prompt = true;
            } else if due {
                tasks.push(app.check_later(STARTUP_CHECK_DELAY));
            }
        }
        (app, Task::batch(tasks))
    }

    fn new(theme: ThemeKind) -> Self {
        Self {
            theme,
            theme_chosen: false,
            panel: Some(Panel::Dosyalar),
            tabs: vec![Tab::Welcome],
            active_tab: 0,
            bottom_tab: BottomTab::Cikti,
            bottom_open: true,
            code_size: style::metrics().code_font_size,
            search: String::new(),
            update: UpdateState::Unavailable,
            update_prompt: false,
            update_apply_failed: false,
            updater: None,
            update_failures: 0,
            update_generation: 0,
        }
    }

    /// A fixed state for a screen, used for snapshots and tests.
    pub fn for_screen(theme: ThemeKind, screen: Screen) -> Self {
        let mut app = Self::new(theme);
        match screen {
            Screen::Hosgeldin => {}
            Screen::Kod => {
                let _ = app.update(Message::OpenExample(4));
            }
            Screen::Ara => {
                app.panel = Some(Panel::Ara);
                app.search = "toplam".to_string();
            }
            Screen::Ayarlar => app.panel = Some(Panel::Ayarlar),
            Screen::Akis => app.panel = Some(Panel::Akis),
            Screen::Guncelleme => {
                app.panel = Some(Panel::Ayarlar);
                app.update = UpdateState::Ready {
                    version: "0.2.0".to_string(),
                };
                app.update_prompt = true;
            }
        }
        app
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TogglePanel(panel) => {
                self.panel = if self.panel == Some(panel) {
                    None
                } else {
                    Some(panel)
                };
            }
            Message::OpenExample(index) => {
                let tab = Tab::Example(index);
                match self.tabs.iter().position(|t| *t == tab) {
                    Some(existing) => self.active_tab = existing,
                    None => {
                        self.tabs.push(tab);
                        self.active_tab = self.tabs.len() - 1;
                    }
                }
            }
            Message::SelectTab(index) => {
                if index < self.tabs.len() {
                    self.active_tab = index;
                }
            }
            Message::CloseTab(index) => self.close_tab(index),
            Message::CloseActiveTab => self.close_tab(self.active_tab),
            Message::NextTab => {
                if !self.tabs.is_empty() {
                    self.active_tab = (self.active_tab + 1) % self.tabs.len();
                }
            }
            Message::SelectBottomTab(tab) => {
                self.bottom_tab = tab;
                self.bottom_open = true;
            }
            Message::ToggleBottomPanel => self.bottom_open = !self.bottom_open,
            Message::SearchChanged(text) => self.search = text,
            Message::CodeSize(change) => {
                let m = style::metrics();
                self.code_size = match change {
                    SizeChange::Larger => (self.code_size + 1.0).min(m.code_font_max),
                    SizeChange::Smaller => (self.code_size - 1.0).max(m.code_font_min),
                    SizeChange::Reset => m.code_font_size,
                };
            }
            Message::ThemeSelected(kind) => {
                self.theme = kind;
                self.theme_chosen = true;
            }
            Message::NextTheme => {
                let all = ThemeKind::ALL;
                let index = all.iter().position(|k| *k == self.theme).unwrap_or(0);
                self.theme = all[(index + 1) % all.len()];
                self.theme_chosen = true;
            }
            Message::SystemMode(mode) => {
                if !self.theme_chosen {
                    self.theme = match mode {
                        iced::theme::Mode::Light => ThemeKind::Gunduz,
                        _ => ThemeKind::Gece,
                    };
                }
            }
            Message::CheckUpdates => {
                if self.updater.is_some()
                    && !matches!(
                        self.update,
                        UpdateState::Checking | UpdateState::Ready { .. }
                    )
                {
                    self.update = UpdateState::Checking;
                    return self.check_later(Duration::ZERO);
                }
            }
            Message::UpdateChecked(generation, result) => {
                return self.update_checked(generation, result);
            }
            Message::ShowUpdatePrompt => {
                self.update_prompt = matches!(self.update, UpdateState::Ready { .. });
            }
            Message::HideUpdatePrompt => self.update_prompt = false,
            Message::RestartToUpdate => {
                // On success this closes Kodevi and starts the new version.
                if let Some(updater) = &self.updater
                    && updater.restart_and_apply().is_err()
                {
                    self.update_apply_failed = true;
                }
            }
            Message::CloseRequested(_) => {
                // A downloaded update is applied quietly once Kodevi has
                // closed, so the next start is the new version. Velopack's
                // own record is asked, not `self.update`: the download may
                // have finished a moment before its result reached the UI.
                if let Some(updater) = &self.updater
                    && updater.pending().is_some()
                {
                    let _ = updater.apply_after_exit();
                }
                return iced::exit();
            }
        }
        Task::none()
    }

    fn update_checked(
        &mut self,
        generation: u32,
        result: Result<CheckOutcome, String>,
    ) -> Task<Message> {
        if generation != self.update_generation || matches!(self.update, UpdateState::Ready { .. })
        {
            return Task::none();
        }
        let record = |updater: &Option<Updater>| {
            if let Some(clock) = updater.as_ref().and_then(Updater::clock) {
                clock.record(SystemTime::now());
            }
        };
        match result {
            Ok(CheckOutcome::Ready { version }) => {
                record(&self.updater);
                self.update_failures = 0;
                self.update = UpdateState::Ready { version };
                self.update_prompt = true;
                Task::none()
            }
            Ok(CheckOutcome::UpToDate) => {
                record(&self.updater);
                self.update_failures = 0;
                self.update = UpdateState::UpToDate;
                self.check_later(kodevi_update::CHECK_INTERVAL)
            }
            Err(_) => {
                self.update_failures += 1;
                self.update = UpdateState::Failed;
                self.check_later(kodevi_update::retry_delay(self.update_failures))
            }
        }
    }

    /// Checks for an update on a worker thread after `delay`, downloading it
    /// when there is one. The window never waits for the network.
    fn check_later(&mut self, delay: Duration) -> Task<Message> {
        let Some(updater) = self.updater.clone() else {
            return Task::none();
        };
        self.update_generation = self.update_generation.wrapping_add(1);
        let generation = self.update_generation;
        let (sender, receiver) = iced::futures::channel::oneshot::channel();
        let spawned = std::thread::Builder::new()
            .name("kodevi-guncelleme".to_string())
            .spawn(move || {
                std::thread::sleep(delay);
                let result = updater.check_and_download().map_err(|e| e.to_string());
                let _ = sender.send(result);
            });
        if spawned.is_err() {
            return Task::none();
        }
        Task::perform(receiver, move |result| {
            Message::UpdateChecked(
                generation,
                result.unwrap_or_else(|_| Err("check thread stopped".to_string())),
            )
        })
    }

    /// The installed version, or the built one when Kodevi is not installed.
    pub(crate) fn installed_version(&self) -> String {
        self.updater
            .as_ref()
            .map(Updater::current_version)
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string())
    }

    /// Closes a tab. The welcome tab comes back when the last tab closes, so
    /// the editor area is never an empty grey box.
    fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            self.tabs.push(Tab::Welcome);
        }
        if self.active_tab > index || self.active_tab >= self.tabs.len() {
            self.active_tab = self.active_tab.saturating_sub(1);
        }
    }

    pub fn active(&self) -> Tab {
        self.tabs
            .get(self.active_tab)
            .copied()
            .unwrap_or(Tab::Welcome)
    }

    pub fn theme_kind(&self) -> ThemeKind {
        self.theme
    }

    pub fn theme(&self) -> Theme {
        style::iced_theme(self.theme)
    }

    pub fn title(&self) -> String {
        match self.active() {
            Tab::Welcome => t!("uygulama.ad").to_string(),
            Tab::Example(i) => format!(
                "{} — {}",
                crate::examples::all()[i].file_name,
                t!("uygulama.ad")
            ),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        crate::view::workbench(self)
    }

    /// Keyboard shortcuts. Keys are matched by their Latin letter, so they
    /// work the same on Turkish Q and Turkish F keyboards. No shortcut uses
    /// Ctrl+Alt, which is AltGr on Turkish keyboards.
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            keyboard::listen().filter_map(shortcut),
            window::close_requests().map(Message::CloseRequested),
        ])
    }
}

fn shortcut(event: keyboard::Event) -> Option<Message> {
    let keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    if !modifiers.command() || modifiers.alt() {
        return None;
    }
    if let Key::Named(key::Named::Tab) = key {
        return Some(Message::NextTab);
    }
    let latin = key.to_latin(physical_key);
    let typed = match &key {
        Key::Character(c) => c.chars().next(),
        _ => None,
    };
    if modifiers.shift() {
        let panel = match latin? {
            'e' => Panel::Dosyalar,
            'f' => Panel::Ara,
            'a' => Panel::Akis,
            'm' => Panel::Hatalar,
            _ => return None,
        };
        return Some(Message::TogglePanel(panel));
    }
    match (latin, typed) {
        (_, Some('+')) | (Some('='), _) => Some(Message::CodeSize(SizeChange::Larger)),
        (_, Some('-')) | (Some('-'), _) => Some(Message::CodeSize(SizeChange::Smaller)),
        (Some('0'), _) => Some(Message::CodeSize(SizeChange::Reset)),
        (Some(','), _) => Some(Message::TogglePanel(Panel::Ayarlar)),
        (Some('j'), _) => Some(Message::ToggleBottomPanel),
        (Some('w'), _) => Some(Message::CloseActiveTab),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_open_once_and_closing_the_last_brings_back_welcome() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::OpenExample(2));
        let _ = app.update(Message::OpenExample(2));
        assert_eq!(app.tabs, [Tab::Welcome, Tab::Example(2)]);
        assert_eq!(app.active(), Tab::Example(2));
        let _ = app.update(Message::CloseTab(1));
        let _ = app.update(Message::CloseTab(0));
        assert_eq!(app.tabs, [Tab::Welcome]);
        assert_eq!(app.active(), Tab::Welcome);
    }

    #[test]
    fn code_size_stays_in_range() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        for _ in 0..50 {
            let _ = app.update(Message::CodeSize(SizeChange::Larger));
        }
        assert_eq!(app.code_size, style::metrics().code_font_max);
        let _ = app.update(Message::CodeSize(SizeChange::Reset));
        assert_eq!(app.code_size, style::metrics().code_font_size);
    }

    #[test]
    fn system_mode_only_applies_until_the_student_chooses() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::SystemMode(iced::theme::Mode::Light));
        assert_eq!(app.theme, ThemeKind::Gunduz);
        let _ = app.update(Message::ThemeSelected(ThemeKind::YuksekKontrast));
        let _ = app.update(Message::SystemMode(iced::theme::Mode::Light));
        assert_eq!(app.theme, ThemeKind::YuksekKontrast);
    }

    #[test]
    fn a_downloaded_update_opens_the_prompt_and_stays_in_the_status_bar() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.update = UpdateState::Checking;
        let _ = app.update(Message::UpdateChecked(
            0,
            Ok(CheckOutcome::Ready {
                version: "0.2.0".to_string(),
            }),
        ));
        assert!(app.update_prompt);
        let _ = app.update(Message::HideUpdatePrompt);
        assert!(!app.update_prompt);
        assert!(matches!(app.update, UpdateState::Ready { .. }));
        let _ = app.update(Message::ShowUpdatePrompt);
        assert!(app.update_prompt);
        // A later result must not undo a ready update.
        let _ = app.update(Message::UpdateChecked(0, Err("ağ yok".to_string())));
        assert!(matches!(app.update, UpdateState::Ready { .. }));
    }

    #[test]
    fn stale_or_failed_checks_never_show_the_prompt() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.update = UpdateState::Checking;
        let _ = app.update(Message::UpdateChecked(7, Ok(CheckOutcome::UpToDate)));
        assert_eq!(app.update, UpdateState::Checking, "old generation ignored");
        let _ = app.update(Message::UpdateChecked(0, Err("ağ yok".to_string())));
        assert_eq!(app.update, UpdateState::Failed);
        assert!(!app.update_prompt);
        let _ = app.update(Message::ShowUpdatePrompt);
        assert!(!app.update_prompt, "nothing to offer");
    }

    #[test]
    fn without_the_installer_checks_do_nothing() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::CheckUpdates);
        assert_eq!(app.update, UpdateState::Unavailable);
    }
}
