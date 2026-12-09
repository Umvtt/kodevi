//! The application state, its messages and how they change the state.
//! Drawing lives in [`crate::view`].

use iced::keyboard::{self, Key, key};
use iced::{Element, Subscription, Task, Theme};
use kodevi_i18n::t;
use kodevi_theme::ThemeKind;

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
}

impl Screen {
    pub const ALL: [Screen; 5] = [
        Screen::Hosgeldin,
        Screen::Kod,
        Screen::Ara,
        Screen::Ayarlar,
        Screen::Akis,
    ];

    /// The name used on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Screen::Hosgeldin => "hosgeldin",
            Screen::Kod => "kod",
            Screen::Ara => "ara",
            Screen::Ayarlar => "ayarlar",
            Screen::Akis => "akis",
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
}

#[derive(Debug, Clone, Copy)]
pub enum SizeChange {
    Larger,
    Smaller,
    Reset,
}

impl Kodevi {
    /// Starts the app and asks Windows for its light or dark setting.
    pub fn boot() -> (Self, Task<Message>) {
        (
            Self::new(ThemeKind::Gece),
            iced::system::theme().map(Message::SystemMode),
        )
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
        }
        Task::none()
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
        keyboard::listen().filter_map(shortcut)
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
}
