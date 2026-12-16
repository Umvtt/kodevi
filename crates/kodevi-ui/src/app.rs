//! The application state, its messages and how they change the state.
//! Drawing lives in [`crate::view`].

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use iced::keyboard::{self, Key, key};
use iced::{Element, Subscription, Task, Theme, window};
use kodevi_akis::layout::Words;
use kodevi_i18n::t;
use kodevi_theme::ThemeKind;
use kodevi_update::{CheckOutcome, Updater};

use crate::code_view::{Action, Command};
use crate::document::{CodeMetrics, Document};
use crate::files::{self, DiskChange, Loaded, OpenError, Saved};
use crate::find::{Bar, FindOption};
use crate::flow::{
    ExportField, ExportForm, ExportPrefs, FlowMessage, FlowUi, Form, FormKind, Mode, NodeRef, Pick,
};
use crate::recovery::{self, Found, Recovery};
use crate::state::{self, Session, Settings};
use crate::style;
use crate::tree::{self, Listing, Tree};

/// The side panels, opened from the activity bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Dosyalar,
    Ara,
    Hatalar,
    Ayarlar,
    /// Python Rehberi.
    Rehber,
    Alistirmalar,
}

/// An open tab in the editor area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Welcome,
    /// An open file, by [`Document::id`].
    Document(u64),
}

/// The tabs of the bottom panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottomTab {
    Cikti,
    Hatalar,
    Degiskenler,
    /// İz tablosu: one row per step of a program run with F10.
    IzTablosu,
    /// Hızlı dene: one line of Python at a time.
    HizliDene,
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
    /// An example program as a flowchart, one symbol picked.
    Akis,
    /// The flowchart's "+" clicked: the form for a new Karar.
    AkisEkle,
    /// The Dışa aktar card, PDF chosen, the header half filled in.
    AkisKaydet,
    /// Adım adım çalıştır stopped inside a function: its symbol lit, the
    /// step card with the variables.
    AkisAdim,
    /// İz tablosu in the bottom panel after a few steps of a loop.
    IzTablosu,
    /// Hızlı dene in the bottom panel with a few lines tried.
    HizliDene,
    /// Kontroller: a loop whose counter never grows, its note in the side
    /// card.
    AkisKontrol,
    /// The "+" chooser's Hazır kalıplar: one looked at before it is added.
    AkisKalip,
    /// A downloaded update: the prompt card and the settings panel.
    Guncelleme,
    /// An edited example being closed: the "save changes?" question.
    Kaydet,
    /// The find and replace bar over an example.
    Bul,
    /// The question after a crash: restore the unsaved work?
    Kurtar,
    /// The command palette over an example, with a word typed.
    Komutlar,
    /// An open folder in the file panel, a file from it in the editor.
    Klasor,
    /// A finished run in the Çıktı panel: a question, the answer, an error.
    Cikti,
    /// The same crash explained: the error card over the failing line.
    Hata,
    /// The Hatalar panel with Hata Defteri, one entry open to its lesson.
    HataDefteri,
    /// A missing colon: the error card with Düzelt's preview open.
    Duzelt,
    /// "Son çalışan sürüme dön" with its preview of what changes.
    SonCalisan,
    /// Python Rehberi open on `for`.
    Rehber,
    /// The Rehber's card over `range` in the code.
    RehberKart,
    /// The Alıştırmalar panel: the list, three solved.
    Alistirmalar,
    /// One exercise beside its file, a sample that did not pass, a hint.
    Alistirma,
    /// An exercise solved with the flowchart only, before Koda uygula.
    AlistirmaAkis,
    /// An Ödev paketi beside its file, solved, with the Teslim form open.
    OdevPaketi,
    /// Öğretmen: the hand-ins of a folder, some checked.
    OgretmenTeslimler,
    /// Sunum modu after a run, for the projector.
    Sunum,
    /// "Kodevi hakkında".
    Hakkinda,
    /// The first-start tour, step one.
    Tanitim,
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

/// A short message in a card at the bottom of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub text: String,
    pub error: bool,
}

/// A question that must be answered before Kodevi goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirm {
    /// Closing a tab with unsaved changes.
    CloseTab(u64),
    /// Closing the window with unsaved files.
    Quit,
    /// Copies of unsaved work from a Kodevi that did not close properly.
    Recover,
    /// A file over 10 MB: open it anyway?
    OpenLarge,
    /// A file with unsaved changes was also changed by another program.
    DiskChanged,
    /// Ayarlar → Kodevi'yi kaldır.
    Uninstall,
    /// "Son çalışan sürüme dön": the preview in [`Kodevi::restore`].
    LastWorking,
    /// "Kodevi hakkında": version, license, credits.
    About,
    /// The short tour at the first start: step 0, 1 or 2 of [`TOUR_STEPS`].
    Tour(u8),
}

/// How many steps the first-start tour has (kept short on purpose).
pub const TOUR_STEPS: u8 = 3;

/// Files up to this many lines get their Kod mode preview worked out on
/// every change; larger ones after [`PREVIEW_DELAY`].
pub const PREVIEW_NOW_LINES: usize = 1_500;
pub const PREVIEW_DELAY: Duration = Duration::from_millis(300);
/// Files longer than this get no Kod-mode preview: working out their
/// flowchart takes long enough (about 0.25 s for 57,000 lines on a fast
/// computer) to make typing stutter on a school PC.
pub const PREVIEW_MAX_LINES: usize = 20_000;

/// How long Kodevi waits after starting before the automatic check, so the
/// check never slows down the first seconds.
const STARTUP_CHECK_DELAY: Duration = Duration::from_secs(3);

impl Screen {
    pub const ALL: [Screen; 33] = [
        Screen::Hosgeldin,
        Screen::Kod,
        Screen::Ara,
        Screen::Ayarlar,
        Screen::Akis,
        Screen::AkisEkle,
        Screen::AkisKaydet,
        Screen::AkisAdim,
        Screen::IzTablosu,
        Screen::HizliDene,
        Screen::AkisKontrol,
        Screen::AkisKalip,
        Screen::Guncelleme,
        Screen::Kaydet,
        Screen::Bul,
        Screen::Kurtar,
        Screen::Komutlar,
        Screen::Klasor,
        Screen::Cikti,
        Screen::Hata,
        Screen::HataDefteri,
        Screen::Duzelt,
        Screen::SonCalisan,
        Screen::Rehber,
        Screen::RehberKart,
        Screen::Alistirmalar,
        Screen::Alistirma,
        Screen::AlistirmaAkis,
        Screen::OdevPaketi,
        Screen::OgretmenTeslimler,
        Screen::Sunum,
        Screen::Hakkinda,
        Screen::Tanitim,
    ];

    /// The name used on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Screen::Hosgeldin => "hosgeldin",
            Screen::Kod => "kod",
            Screen::Ara => "ara",
            Screen::Ayarlar => "ayarlar",
            Screen::Akis => "akis",
            Screen::AkisEkle => "akis-ekle",
            Screen::AkisKaydet => "akis-kaydet",
            Screen::AkisAdim => "akis-adim",
            Screen::IzTablosu => "iz-tablosu",
            Screen::HizliDene => "hizli-dene",
            Screen::AkisKontrol => "akis-kontrol",
            Screen::AkisKalip => "akis-kalip",
            Screen::Guncelleme => "guncelleme",
            Screen::Kaydet => "kaydet",
            Screen::Bul => "bul",
            Screen::Kurtar => "kurtar",
            Screen::Komutlar => "komutlar",
            Screen::Klasor => "klasor",
            Screen::Cikti => "cikti",
            Screen::Hata => "hata",
            Screen::HataDefteri => "hata-defteri",
            Screen::Duzelt => "duzelt",
            Screen::SonCalisan => "son-calisan",
            Screen::Rehber => "rehber",
            Screen::RehberKart => "rehber-kart",
            Screen::Alistirmalar => "alistirmalar",
            Screen::Alistirma => "alistirma",
            Screen::AlistirmaAkis => "alistirma-akis",
            Screen::OdevPaketi => "odev-paketi",
            Screen::OgretmenTeslimler => "ogretmen-teslimler",
            Screen::Sunum => "sunum",
            Screen::Hakkinda => "hakkinda",
            Screen::Tanitim => "tanitim",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }
}

/// The smallest code size in Sunum modu: readable from the back of a
/// classroom on a projector.
const PRESENTING_CODE_SIZE: f32 = 24.0;

/// What Sunum modu goes back to when it ends.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Presenting {
    code_size: f32,
    panel: Option<Panel>,
}

/// A program with a classic mistake: the counter never grows.
const SAYAC: &str = "sayi = int(input(\"Kaça kadar sayayım? \"))\ni = 1\nwhile i <= sayi:\n    print(i)\nprint(\"Bitti\")\n";

/// A program with a missing colon, for Düzelt's picture.
/// [`NOT_KONTROL`] as it last ran without an error, and after a few edits
/// that broke it.
const NOT_KONTROL_CALISAN: &str = "not_ = int(input(\"Notun: \"))\nif not_ >= 50:\n    print(\"Geçtin, tebrikler!\")\nelse:\n    print(\"Bir dahakine olur.\")\n";
const NOT_KONTROL_BOZUK: &str = "not_ = int(input(\"Notun: \"))\nif not_ >= 50:\n    print(\"Geçtin, tebrikler!\"\nelse\n    print(\"Bir dahakine olur.\")\n";
const NOT_KONTROL: &str = "not_ = int(input(\"Notun: \"))\nif not_ >= 50\n    print(\"Geçtin, tebrikler!\")\nelse:\n    print(\"Bir dahakine olur.\")\n";

/// The whole app state.
#[derive(Debug)]
pub struct Kodevi {
    pub(crate) theme: ThemeKind,
    /// Set once the student picks a theme, so the Windows setting no longer
    /// overrides it.
    theme_chosen: bool,
    pub(crate) panel: Option<Panel>,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) documents: Vec<Document>,
    next_document: u64,
    pub(crate) notice: Option<Notice>,
    pub(crate) confirm: Option<Confirm>,
    /// Close this document's tab once its save succeeds.
    close_after_save: Option<u64>,
    /// Where the last file was opened or saved; dialogs start there.
    last_folder: Option<PathBuf>,
    /// The find or go-to-line bar above the code, when open.
    pub(crate) bar: Option<Bar>,
    pub(crate) active_tab: usize,
    pub(crate) bottom_tab: BottomTab,
    pub(crate) bottom_open: bool,
    pub(crate) code_size: f32,
    pub(crate) search: String,
    /// What is typed in the Rehber's search field.
    pub(crate) guide_query: String,
    /// The Rehber entry open, by index in [`crate::guide::entries`].
    pub(crate) guide_entry: Option<usize>,
    /// The Rehber card shown over a word the mouse rests on.
    pub(crate) hover: Option<Hover>,
    /// Set while Sunum modu is on: what to go back to when it ends.
    pub(crate) presenting: Option<Presenting>,
    /// The code picture waiting for its file name.
    code_image: Option<crate::code_image::Snippet>,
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
    /// This window's recovery copies; `None` in tests and snapshots, or when
    /// the data folder cannot be written.
    recovery: Option<Recovery>,
    /// The version offered by [`Confirm::LastWorking`].
    pub(crate) restore: Option<Restore>,
    /// The revision of each document whose copy was last handed over.
    recovery_sent: HashMap<u64, u64>,
    /// Copies left by an earlier Kodevi, waiting for the student's answer.
    pub(crate) recovery_found: Option<Found>,
    /// Kodevi's data folder, where settings and the session are kept.
    data_root: Option<PathBuf>,
    /// Kinds of error (rule ids) met before; see [`Crash::first`].
    seen_errors: std::collections::BTreeSet<String>,
    /// Hata Defteri (see [`crate::notebook`]).
    pub(crate) notebook: crate::notebook::Notebook,
    /// The notebook entry opened to its lesson.
    pub(crate) notebook_open: Option<String>,
    /// "Defteri temizle" was pressed once and waits for the second press.
    pub(crate) notebook_clearing: bool,
    /// The exercise open in the Alıştırmalar panel.
    pub(crate) exercise: Option<crate::exercise::Open>,
    /// The panel shows the list, though an exercise is still open.
    pub(crate) exercise_list: bool,
    /// Alıştırmalar solved on this computer, by id.
    pub(crate) solved: std::collections::BTreeSet<String>,
    /// Tells a late Kontrol et result from the current one.
    exercise_generation: u64,
    /// Öğretmen: making a package or checking hand-ins, shown in the
    /// Alıştırmalar panel (see [`crate::teacher`]).
    pub(crate) teacher: Option<crate::teacher::Teacher>,
    /// Tells a late hand-in check from the current one.
    teacher_generation: u64,
    /// Hızlı dene (see [`crate::quick`]).
    pub(crate) quick: crate::quick::Quick,
    /// Recently opened or saved files, newest first.
    pub(crate) recent: Vec<PathBuf>,
    /// What was last written to the settings and session files.
    settings_written: Settings,
    /// The small flowchart beside the code in Kod mode (on unless hidden).
    pub(crate) preview: bool,
    /// A delayed preview refresh is on its way (large files, see
    /// [`PREVIEW_NOW_LINES`]).
    preview_pending: bool,
    /// Whether the student has finished or skipped the first-start tour.
    /// Starts true, so tests and snapshots never see it; the saved
    /// settings decide at a real start.
    tour_seen: bool,
    session_written: Session,
    /// The files of the last session are still loading; the session file
    /// must not be overwritten with an empty list meanwhile.
    session_loading: bool,
    /// A file named on the command line, opened once the session has loaded.
    start_file: Option<PathBuf>,
    /// Set once Kodevi has started closing.
    quitting: bool,
    /// Indent and auto-close, the same for every open file.
    pub(crate) editor_config: kodevi_editor::Config,
    /// The command palette, when open.
    pub(crate) palette: Option<crate::palette::Palette>,
    /// The large file waiting for [`Confirm::OpenLarge`], and its size.
    pub(crate) large_pending: Option<(PathBuf, u64)>,
    /// Files changed on disk while they had unsaved changes here, asked
    /// about one after the other ([`Confirm::DiskChanged`]).
    pub(crate) disk_pending: Vec<(u64, Loaded)>,
    /// The folder open in the file panel.
    pub(crate) tree: Option<Tree>,
    /// What the last run printed, and how it ended.
    pub(crate) output: crate::run::Output,
    /// The program running now, if any.
    pub(crate) running: Option<ActiveRun>,
    /// Bumped by every run, so events from an older run are ignored.
    run_generation: u64,
    /// Run this document once its save succeeds (Çalıştır saves first).
    run_after_save: Option<u64>,
    /// The İpucu shown instead of running code that deletes files or runs
    /// commands, until it is answered.
    pub(crate) risk_tip: Option<RiskTip>,
    /// Documents whose risky code the student chose to run anyway; not
    /// asked again until Kodevi restarts.
    risk_ok: HashSet<u64>,
    /// Settings: show [`RiskTip`]s at all.
    pub(crate) risk_tips: bool,
    /// Installed with the installer (not portable): Ayarlar offers
    /// Kodevi'yi kaldır.
    pub(crate) can_uninstall: bool,
    /// Tells apart Kodevis in one process (tests), so their run folders
    /// never mix.
    instance: u64,
    /// The document and file of the last run.
    run_target: Option<RunTarget>,
    /// The last run's crash, explained by the Hata Yardımcısı.
    pub(crate) crash: Option<Crash>,
    /// Akış diyagramı or Kod, for every open program.
    pub(crate) mode: Mode,
    /// What the flowchart symbols say.
    pub(crate) words: Words,
    /// What is picked in the flowchart, and its form.
    pub(crate) flow: FlowUi,
    /// The choices of the last flowchart export.
    pub(crate) export_prefs: ExportPrefs,
    /// The run being started (or going) stops before every line.
    pub(crate) stepping: bool,
    /// Adım adım çalıştır: where the program is.
    pub(crate) step: Option<StepView>,
    /// İz tablosu of the last run step by step.
    pub(crate) trace: crate::trace::Trace,
}

/// Where a program run step by step is, for the lit symbol and the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepView {
    pub doc: u64,
    /// The line about to run, from 0.
    pub line: usize,
    /// `<module>` or the function's name.
    pub function: String,
    pub variables: Vec<kodevi_runner::Variable>,
    /// How many steps so far.
    pub count: u32,
    /// Stopped at `line`, waiting for F10.
    pub waiting: bool,
    /// The program ended normally: Bitir is lit.
    pub finished: bool,
}

#[derive(Debug, Clone)]
struct RunTarget {
    doc: u64,
    file: PathBuf,
    /// The document's revision when it started, to know whether the
    /// crash's lines still match the text.
    revision: u64,
    /// The version kept of the text that ran (see [`crate::versions`]).
    version: Option<u64>,
}

/// A Rehber card over a word in the code.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Hover {
    pub doc: u64,
    /// Index in [`crate::guide::entries`].
    pub entry: usize,
    /// Where the mouse is, in the window.
    pub point: iced::Point,
}

/// The Rehber entry for the word at character `at`, if it is code (not in
/// a string or a comment) and the Rehber has it.
fn hover_entry(editor: &kodevi_editor::Editor, at: usize) -> Option<usize> {
    use kodevi_python::highlight::{TokenKind, highlight};
    if at >= editor.len_chars() {
        return None;
    }
    let line = editor.line_of(at);
    let text = editor.line_string(line);
    let text = text.trim_end_matches(['\r', '\n']);
    let chars: Vec<char> = text.chars().collect();
    let column = at - editor.line_start(line);
    let word = |c: char| c.is_alphanumeric() || c == '_';
    if column >= chars.len() || !word(chars[column]) {
        return None;
    }
    let start = (0..column)
        .rev()
        .take_while(|&i| word(chars[i]))
        .last()
        .unwrap_or(column);
    let end = (column..chars.len())
        .take_while(|&i| word(chars[i]))
        .last()?
        + 1;
    let name: String = chars[start..end].iter().collect();
    // The token at that place, by byte offset.
    let byte = chars[..column].iter().map(|c| c.len_utf8()).sum::<usize>();
    let tokens = highlight(&editor.rope().to_string())
        .into_iter()
        .nth(line)
        .unwrap_or_default();
    let kind = tokens
        .iter()
        .find(|t| t.start <= byte && byte < t.end)
        .map_or(TokenKind::Plain, |t| t.kind);
    if matches!(kind, TokenKind::String | TokenKind::Comment) {
        return None;
    }
    crate::guide::find(&name)
}

/// A version to go back to, with the preview of what changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Restore {
    pub doc: u64,
    /// The document's revision when the preview was made.
    pub revision: u64,
    pub version: crate::versions::Version,
    pub lines: Vec<crate::versions::Line>,
    /// Lines that change in all.
    pub changed: usize,
}

/// A crash and its card.
#[derive(Debug, Clone)]
pub(crate) struct Crash {
    pub card: kodevi_errors::Card,
    /// The open document the failing line is in, with its revision then.
    pub doc: Option<(u64, u64)>,
    /// The floating card is on screen.
    pub open: bool,
    /// "Ham Python çıktısı" is unfolded.
    pub raw: bool,
    /// "Düzelt": a one-line fix, when the error has a certain one.
    pub fix: Option<kodevi_errors::Fix>,
    /// The fix's before/after preview is open.
    pub fix_open: bool,
    /// The first time the student meets this kind of error.
    pub first: bool,
    /// The file has a version that ran without an error.
    pub last_working: bool,
}

/// See [`Kodevi::instance`].
static NEXT_INSTANCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RiskTip {
    pub doc: u64,
    pub risk: kodevi_python::risky::Risk,
}

/// A program started with Çalıştır. Dropping it stops the program.
#[derive(Debug)]
pub(crate) struct ActiveRun {
    run: kodevi_runner::Run,
}

#[derive(Debug, Clone)]
pub enum Message {
    /// An activity bar item was clicked: open its panel, or close it if open.
    TogglePanel(Panel),
    OpenExample(usize),
    /// Ctrl+N: an empty, unsaved Python file.
    NewFile,
    /// Something happened in a document's code view.
    Editor(u64, Action),
    /// Ctrl+O.
    OpenFile,
    FilePicked(Option<PathBuf>),
    /// A file or folder was dropped on the window.
    FileDropped(PathBuf),
    /// "Klasör aç": asks for a folder to show in the file panel.
    OpenFolder,
    FolderPicked(Option<PathBuf>),
    /// A folder of the open tree was read.
    DirListed(PathBuf, Option<Listing>),
    /// A folder row was clicked: expand or collapse it.
    TreeToggle(PathBuf),
    /// A file row was clicked.
    TreeOpen(PathBuf),
    /// Closes the open folder (not its files).
    CloseFolder,
    FileLoaded(PathBuf, Result<Loaded, OpenError>),
    /// Ctrl+S on the active file.
    Save,
    /// Ctrl+Shift+S on the active file.
    SaveAs,
    SavePathPicked(u64, Option<PathBuf>),
    /// A save finished. The number is the editor's save mark.
    Saved(u64, u64, Result<Saved, String>),
    /// Answers to [`Confirm`].
    ConfirmSave,
    ConfirmDiscard,
    ConfirmCancel,
    /// The files that were open last time, loaded in the background.
    SessionLoaded(Vec<(PathBuf, Result<Loaded, OpenError>)>, Option<usize>),
    /// A file in the welcome tab's recent list was clicked.
    OpenRecent(PathBuf),
    /// "Aç" in the large-file question.
    OpenLargeAnyway,
    /// F5 or the Çalıştır button: saves, then runs the file in front.
    Run,
    /// Shift+F5 or the Durdur button.
    Stop,
    /// F10 or Adım adım: starts a run that stops before every line, or
    /// runs the line it stopped at.
    Step,
    /// Sonuna kadar (F5 while stepping): runs on without stopping.
    StepContinue,
    /// Closes the Adım adım card after the program ended.
    StepClose,
    /// Something happened in the run with this number.
    RunEvent(u64, kodevi_runner::Event),
    /// The input line under the output.
    RunInput(String),
    RunInputSubmit,
    /// "Girişi bitir": the next `input()` gets end of input.
    RunInputEnd,
    /// Ctrl+Shift+P or F1.
    PaletteOpen,
    PaletteQuery(String),
    /// Up or down in the palette's list.
    PaletteMove(isize),
    /// Runs the command at this place in the filtered list.
    PaletteRun(usize),
    PaletteClose,
    /// Settings: what Tab inserts.
    SetIndent(kodevi_editor::Indent),
    /// Settings: close brackets and quotes automatically.
    SetAutoClose(bool),
    /// Settings: show an İpucu before running risky code.
    SetRiskTips(bool),
    /// Settings: Kodevi'yi kaldır (asks first).
    UninstallAsk,
    /// Answers to the [`RiskTip`].
    RiskRunAnyway,
    RiskCancel,
    RiskNeverShow,
    /// Close the error card (Esc does too).
    CrashClose,
    /// Open the error card and show its line (from the Hatalar tab).
    CrashShow,
    /// "Satıra git": put the cursor on the failing part.
    CrashGoToLine,
    CrashCopyReport,
    CrashToggleRaw,
    /// "Düzelt": show the fix's preview.
    CrashFixPreview,
    /// The preview's Vazgeç.
    CrashFixCancel,
    /// The preview's Uygula: change the line, as one undo step.
    CrashFixApply,
    /// "Son çalışan sürüme dön": show what would change.
    LastWorkingPreview,
    /// Its Uygula: put that version in the editor, as one undo step.
    LastWorkingApply,
    /// The window came to the front: look for files changed on disk.
    WindowFocused,
    DiskChecked(Vec<(u64, DiskChange)>),
    /// Answers to [`Confirm::DiskChanged`].
    DiskReload,
    DiskKeepMine,
    /// Answers to [`Confirm::Recover`].
    RecoverRestore,
    RecoverDiscard,
    DismissNotice,
    /// Esc: closes the question box, or else the find bar.
    Escape,
    /// Ctrl+F (false) or Ctrl+H (true).
    FindOpen(bool),
    FindQuery(String),
    ReplaceText(String),
    FindToggle(FindOption),
    FindNext,
    FindPrevious,
    ReplaceOne,
    ReplaceAll,
    /// Ctrl+G.
    GoToOpen,
    GoToInput(String),
    GoToSubmit,
    CloseBar,
    SelectTab(usize),
    CloseTab(usize),
    CloseActiveTab,
    NextTab,
    SelectBottomTab(BottomTab),
    ToggleBottomPanel,
    SearchChanged(String),
    /// The Rehber's search field changed.
    GuideQuery(String),
    /// Open a Rehber entry.
    GuideShow(usize),
    /// Back to the Rehber's list.
    GuideBack,
    /// "Örneği kopyala".
    GuideCopy(String),
    /// Sunum modu on or off (F11).
    TogglePresentation,
    /// "Kodu resim olarak kaydet": asks where to save the picture.
    CodeImageSave,
    CodeImagePath(Option<PathBuf>),
    CodeImageSaved(Result<PathBuf, String>),
    /// Opens "Kodevi hakkında".
    AboutOpen,
    /// The first-start tour: shown again from the command palette.
    TourStart,
    TourNext,
    TourBack,
    /// Enter while a question is shown: its highlighted (primary) button.
    ConfirmEnter,
    /// Shows or hides the flowchart preview beside the code.
    PreviewToggle,
    /// The delayed preview refresh for a large file.
    PreviewRefresh,
    /// A click on a symbol in the preview: the cursor goes to this line.
    PreviewGoTo(usize),
    /// Tab and Shift+Tab: the next or previous text field.
    FocusNext,
    FocusPrevious,
    /// Copies the repository link from "Kodevi hakkında".
    AboutCopyLink,
    /// Opens `licenses/rust.html` next to kodevi.exe.
    AboutOpenLicenses,
    /// Copies İz tablosu as tab-separated text.
    TraceCopy,
    /// Opens (or closes) a Hata Defteri entry's lesson.
    NotebookToggle(String),
    /// "Defteri temizle": the first press asks, the second clears.
    NotebookClear,
    NotebookKeep,
    /// Opens an exercise beside a new file (or shows its file again).
    ExerciseOpen(String),
    /// Back to the list of exercises.
    ExerciseList,
    /// From the list back to the open exercise.
    ExerciseShow,
    /// Shows the next hint.
    ExerciseHint,
    /// Kontrol et: runs the answer against every case.
    ExerciseCheck,
    /// Solve with the flowchart only: Kod mode is closed for the file.
    ExerciseDraw,
    /// Koda uygula: show the Python the flowchart wrote and run it.
    ExerciseApply,
    ExerciseChecked(u64, Result<crate::exercise::Report, String>),
    /// A `.kodevi-odev` file was read, or why it could not be.
    PackageLoaded(Result<(PathBuf, Box<crate::package::Package>), String>),
    /// Starts the open package again in a new file.
    PackageRestart,
    /// Opens the Teslim form.
    PackageForm,
    PackageFormEdit(crate::package::StudentField, String),
    PackageFormCancel,
    /// Kaydet in the Teslim form: asks where to save the hand-in file.
    PackageHandIn,
    PackageHandInPath(Option<PathBuf>),
    PackageHandInSaved(Result<PathBuf, String>),
    /// F1 "Ödev paketi oluştur".
    TeacherMake,
    TeacherDue(String),
    /// Kaydet… in the package form.
    TeacherSave,
    TeacherSavePath(Option<PathBuf>),
    TeacherSaved(Result<PathBuf, String>),
    /// F1 "Teslimleri kontrol et": asks for the folder of hand-ins.
    TeacherHandIns,
    TeacherFolder(Option<PathBuf>),
    TeacherScanned(Result<crate::teacher::HandIns, String>),
    /// Kontrol et on one hand-in, or Hepsini kontrol et.
    TeacherCheck(usize),
    TeacherCheckAll,
    TeacherChecked(u64, usize, crate::teacher::Outcome),
    /// Opens a hand-in's code as a new file that is not run.
    TeacherOpenCode(usize),
    TeacherClose,
    /// The Hızlı dene box changed.
    QuickInput(String),
    /// Runs the line in the Hızlı dene box.
    QuickRun,
    /// A line finished: its generation, the line and what it did.
    QuickDone(u64, String, crate::quick::Outcome),
    /// Puts a line of the history back in the box.
    QuickReuse(usize),
    /// Empties the Hızlı dene history.
    QuickClear,
    /// "Kodu resim olarak kopyala".
    CodeImageCopy,
    CodeImageCopied(Result<(), String>),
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
    /// Something in the flowchart mode.
    Flow(FlowMessage),
    /// A new, empty program shown in this mode (the welcome screen).
    NewFileIn(Mode),
    /// The logo: the Hoş geldin tab, opened again if it was closed.
    ShowWelcome,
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
        Self::boot_with(None)
    }

    /// Like [`Kodevi::boot`], then opens `start` (a program or an ödev
    /// paketi given on the command line) once the last session has loaded.
    /// Opening never runs anything.
    pub fn boot_with(start: Option<PathBuf>) -> (Self, Task<Message>) {
        let mut app = Self::new(ThemeKind::Gece);
        app.start_file = start;
        let app_folder = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from));
        if let Some(python) = kodevi_runner::find_python(app_folder.as_deref()) {
            crate::clock::learn_in_background(&python.path);
        }
        let mut tasks = vec![iced::system::theme().map(Message::SystemMode)];
        if let Ok(updater) = Updater::new() {
            let pending = updater.pending();
            let due = updater
                .clock()
                .is_none_or(|clock| clock.is_due(SystemTime::now()));
            app.updater = Some(updater);
            app.update = UpdateState::Idle;
            app.can_uninstall = kodevi_update::can_uninstall();
            if let Some(version) = pending {
                app.update = UpdateState::Ready { version };
                app.update_prompt = true;
            } else if due {
                tasks.push(app.check_later(STARTUP_CHECK_DELAY));
            }
        }
        if let Some(root) = recovery::data_folder() {
            tasks.push(app.restore_state(&root));
            // Look before starting this window's own session.
            let found = recovery::find(&root);
            if let Ok(session) = Recovery::start(&root) {
                session.guard_panics();
                app.recovery = Some(session);
            }
            app.offer_recovery(found);
            // Copies to recover come first; the tour waits for next time.
            if !app.tour_seen && app.confirm.is_none() {
                app.confirm = Some(Confirm::Tour(0));
            }
        }
        // A file from the command line; Hoş geldin stays behind it in case
        // the file cannot be opened.
        if !app.session_loading
            && let Some(path) = app.start_file.take()
        {
            tasks.push(app.open_path(path));
        // Nothing to reopen: start straight on an empty program, shown as
        // a flowchart (D-043). Hoş geldin is one click away on the logo.
        } else if app.documents.is_empty() && !app.session_loading {
            let _ = app.update(Message::NewFile);
            app.tabs.retain(|t| *t != Tab::Welcome);
            app.active_tab = app.tabs.len().saturating_sub(1);
        }
        (app, Task::batch(tasks))
    }

    /// Applies the saved settings and starts loading the files that were
    /// open last time.
    fn restore_state(&mut self, root: &std::path::Path) -> Task<Message> {
        self.data_root = Some(root.to_path_buf());
        let settings: Settings = state::load(&state::settings_path(root));
        if let Some(theme) = settings
            .tema
            .as_deref()
            .and_then(|key| ThemeKind::ALL.into_iter().find(|t| t.key() == key))
        {
            self.theme = theme;
            self.theme_chosen = true;
        }
        if let Some(size) = settings.kod_boyutu {
            let m = style::metrics();
            self.code_size = size.clamp(m.code_font_min, m.code_font_max);
        }
        match settings.girinti.as_deref() {
            Some("2") => self.editor_config.indent = kodevi_editor::Indent::Spaces(2),
            Some("sekme") => self.editor_config.indent = kodevi_editor::Indent::Tab,
            _ => {}
        }
        if let Some(on) = settings.otomatik_kapat {
            self.editor_config.auto_close = on;
        }
        if let Some(on) = settings.riskli_kod_ipucu {
            self.risk_tips = on;
        }
        if let Some(mode) = settings.gorunum.as_deref().and_then(Mode::from_key) {
            self.mode = mode;
        }
        if let Some(words) = settings
            .akis_yazi
            .as_deref()
            .and_then(crate::flow::words_from_key)
        {
            self.words = words;
        }
        let prefs = &mut self.export_prefs;
        if let Some(format) = settings
            .disa_aktar
            .as_deref()
            .and_then(crate::flow::format_from_key)
        {
            prefs.format = format;
        }
        if let Some(on) = settings.disa_aktar_baslik {
            prefs.with_header = on;
        }
        if let Some(size) = settings
            .png_boyutu
            .as_deref()
            .and_then(crate::export::PngSize::from_key)
        {
            prefs.png.size = size;
        }
        if let Some(on) = settings.png_saydam {
            prefs.png.transparent = on;
        }
        self.seen_errors.clone_from(&settings.gorulen_hatalar);
        self.notebook.clone_from(&settings.hata_defteri);
        self.solved.clone_from(&settings.alistirmalar_cozulen);
        self.tour_seen = settings.tanitim == Some(true);
        self.preview = settings.onizleme != Some(false);
        self.settings_written = settings;
        let session: Session = state::load(&state::session_path(root));
        self.recent = session.son.clone();
        let paths = session.acik.clone();
        let active = session.etkin;
        // A folder that is gone (a USB stick taken out) is simply not shown.
        let folder = match &session.klasor {
            Some(root) if root.is_dir() => self.open_folder(root.clone()),
            _ => Task::none(),
        };
        self.session_written = session;
        if paths.is_empty() {
            return folder;
        }
        self.session_loading = true;
        let load = Task::perform(
            async move {
                let mut loaded = Vec::with_capacity(paths.len());
                for path in paths {
                    // Large files reopen: the student agreed to them before.
                    let result = files::load_large(path.clone()).await;
                    loaded.push((path, result));
                }
                loaded
            },
            move |loaded| Message::SessionLoaded(loaded, active),
        );
        Task::batch([load, folder])
    }

    fn new(theme: ThemeKind) -> Self {
        Self {
            theme,
            theme_chosen: false,
            panel: Some(Panel::Dosyalar),
            tabs: vec![Tab::Welcome],
            documents: Vec::new(),
            next_document: 1,
            notice: None,
            confirm: None,
            close_after_save: None,
            last_folder: None,
            bar: None,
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
            recovery: None,
            recovery_sent: HashMap::new(),
            recovery_found: None,
            data_root: None,
            seen_errors: std::collections::BTreeSet::new(),
            notebook: crate::notebook::Notebook::new(),
            notebook_open: None,
            notebook_clearing: false,
            exercise: None,
            exercise_list: false,
            solved: std::collections::BTreeSet::new(),
            exercise_generation: 0,
            teacher: None,
            teacher_generation: 0,
            quick: crate::quick::Quick::default(),
            restore: None,
            guide_query: String::new(),
            guide_entry: None,
            hover: None,
            presenting: None,
            code_image: None,
            recent: Vec::new(),
            settings_written: Settings::default(),
            tour_seen: true,
            preview: true,
            preview_pending: false,
            session_written: Session::default(),
            session_loading: false,
            start_file: None,
            quitting: false,
            editor_config: kodevi_editor::Config::default(),
            palette: None,
            large_pending: None,
            disk_pending: Vec::new(),
            tree: None,
            output: crate::run::Output::default(),
            running: None,
            run_generation: 0,
            run_after_save: None,
            risk_tip: None,
            run_target: None,
            crash: None,
            mode: Mode::default(),
            words: Words::default(),
            flow: FlowUi::default(),
            export_prefs: ExportPrefs::default(),
            stepping: false,
            step: None,
            trace: crate::trace::Trace::default(),
            risk_ok: HashSet::new(),
            risk_tips: true,
            can_uninstall: false,
            instance: NEXT_INSTANCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        }
    }

    /// A fixed state for a screen, used for snapshots and tests.
    pub fn for_screen(theme: ThemeKind, screen: Screen) -> Self {
        let mut app = Self::new(theme);
        // The screens about code features show the code; the flowchart has
        // its own screens.
        if !matches!(
            screen,
            Screen::Akis
                | Screen::AkisEkle
                | Screen::AkisKaydet
                | Screen::AkisAdim
                | Screen::IzTablosu
                | Screen::AkisKontrol
                | Screen::AkisKalip
        ) {
            app.mode = Mode::Kod;
        }
        match screen {
            Screen::Hosgeldin => {
                app.recent = vec![
                    PathBuf::from(r"C:\Users\ogrenci\Belgeler\Python\odev-3.py"),
                    PathBuf::from(r"D:\okul\proje\oyun.py"),
                ];
            }
            Screen::Kod => {
                let _ = app.update(Message::OpenExample(4));
                if let Some(doc) = app.documents.last_mut() {
                    // The cursor inside a call, so bracket matching shows.
                    doc.editor.go_to_line(5);
                    doc.editor.move_cursors(kodevi_editor::Motion::End, false);
                    doc.editor.move_cursors(kodevi_editor::Motion::Left, false);
                    doc.editor.move_cursors(kodevi_editor::Motion::Left, false);
                }
            }
            Screen::Kaydet => {
                let _ = app.update(Message::OpenExample(4));
                let id = app.documents[0].id;
                let _ = app.update(Message::Editor(id, Action::Type("#".into())));
                let _ = app.update(Message::CloseActiveTab);
            }
            Screen::Bul => {
                let _ = app.update(Message::OpenExample(4));
                let _ = app.update(Message::FindOpen(true));
                let _ = app.update(Message::FindQuery("sayi".into()));
                let _ = app.update(Message::ReplaceText("n".into()));
                let _ = app.update(Message::FindNext);
            }
            Screen::Komutlar => {
                let _ = app.update(Message::OpenExample(4));
                let _ = app.update(Message::PaletteOpen);
                let _ = app.update(Message::PaletteQuery("satır".into()));
                let _ = app.update(Message::PaletteMove(1));
            }
            Screen::Kurtar => {
                let file = |name: &str| recovery::Recovered {
                    meta: recovery::Meta {
                        name: name.to_string(),
                        path: None,
                        encoding: kodevi_editor::encoding::Encoding::Utf8,
                        line_ending: kodevi_editor::encoding::LineEnding::CrLf,
                        example: None,
                    },
                    text: String::new(),
                };
                app.offer_recovery(Found {
                    folders: Vec::new(),
                    files: vec![file("odev-3.py"), file("adsiz-1.py")],
                });
            }
            Screen::Klasor => {
                let root = PathBuf::from(r"D:\okul\python-odevleri");
                let entry = |dir: &PathBuf, name: &str, is_dir: bool| tree::Entry {
                    path: dir.join(name),
                    name: name.to_string(),
                    is_dir,
                };
                let hafta = root.join("3-hafta");
                let mut tree = Tree::new(root.clone());
                tree.listings.insert(
                    root.clone(),
                    Listing {
                        entries: vec![
                            entry(&root, "1-hafta", true),
                            entry(&root, "2-hafta", true),
                            entry(&root, "3-hafta", true),
                            entry(&root, "notlar.txt", false),
                        ],
                        cut: false,
                    },
                );
                tree.expanded.insert(hafta.clone());
                tree.listings.insert(
                    hafta.clone(),
                    Listing {
                        entries: vec![
                            entry(&hafta, "resimler", true),
                            entry(&hafta, "hesap-makinesi.py", false),
                            entry(&hafta, "not-ortalamasi.py", false),
                            entry(&hafta, "veriler.csv", false),
                        ],
                        cut: false,
                    },
                );
                app.tree = Some(tree);
                let _ = app.update(Message::OpenExample(4));
                if let Some(doc) = app.documents.last_mut() {
                    let path = hafta.join("not-ortalamasi.py");
                    doc.name = files::display_name(&path);
                    doc.path = Some(path);
                    doc.example = None;
                }
            }
            Screen::Cikti => {
                use crate::run::Kind;
                let _ = app.update(Message::OpenExample(1));
                app.output.start();
                app.output.push(Kind::Out, "1. sınav notu: ");
                app.output.typed("85");
                app.output.push(Kind::Out, "2. sınav notu: ");
                app.output.typed("doksan");
                app.output.push(
                    Kind::Err,
                    "Traceback (most recent call last):\n  File \"not-hesaplama.py\", line 4, in <module>\n    sinav2 = float(input(\"2. sınav notu: \"))\nValueError: could not convert string to float: 'doksan'\n",
                );
                app.output.status = crate::run::Status::Failed(Duration::from_millis(4_180));
            }
            Screen::Alistirmalar => {
                app.panel = Some(Panel::Alistirmalar);
                for id in ["selam", "iki-sayi", "dikdortgen"] {
                    app.solved.insert(id.into());
                }
            }
            Screen::Alistirma => {
                use crate::exercise::{CaseRef, Problem, ProblemKind, Report};
                app.mode = crate::flow::Mode::Kod;
                app.solved.insert("selam".into());
                let _ = app.update(Message::ExerciseOpen("tek-cift".into()));
                let _ = app.update(Message::ExerciseHint);
                let code = "sayi = int(input(\"Sayı: \"))\nif sayi % 2 == 1:\n    print(\"Çift\")\nelse:\n    print(\"Tek\")\n";
                if let Some(doc) = app.active_document_mut() {
                    let config = doc.editor.config;
                    *doc = Document::new(doc.id, doc.name.clone(), code);
                    doc.editor.config = config;
                }
                if let Some(open) = &mut app.exercise {
                    open.result = Some(Ok(Report {
                        passed: 0,
                        total: 6,
                        problem: Some(Problem {
                            case: CaseRef {
                                sample: true,
                                number: 1,
                            },
                            input: vec!["4".into()],
                            kind: ProblemKind::Wrong {
                                expected: Some("Çift".into()),
                                got: "Tek".into(),
                            },
                        }),
                    }));
                }
            }
            Screen::AlistirmaAkis => {
                let _ = app.update(Message::ExerciseOpen("tek-cift".into()));
                let code = "sayi = int(input(\"Sayı: \"))\nif sayi % 2 == 0:\n    print(\"Çift\")\nelse:\n    print(\"Tek\")\n";
                if let Some(doc) = app.active_document_mut() {
                    let config = doc.editor.config;
                    *doc = Document::new(doc.id, doc.name.clone(), code);
                    doc.editor.config = config;
                }
                let _ = app.update(Message::ExerciseDraw);
            }
            Screen::OdevPaketi => {
                use crate::exercise::Report;
                use crate::package::{Package, StudentField};
                app.mode = crate::flow::Mode::Kod;
                if let Some(exercise) = crate::exercise::find("tek-cift") {
                    let package = Package::new(exercise.clone(), Some("19.12.2026".into()));
                    app.open_package(PathBuf::from("ödev-3.kodevi-odev"), package);
                }
                let code = "sayi = int(input(\"Sayı: \"))\nif sayi % 2 == 0:\n    print(\"Çift\")\nelse:\n    print(\"Tek\")\n";
                if let Some(doc) = app.active_document_mut() {
                    let config = doc.editor.config;
                    *doc = Document::new(doc.id, doc.name.clone(), code);
                    doc.editor.config = config;
                }
                if let Some(open) = &mut app.exercise {
                    open.result = Some(Ok(Report {
                        passed: 6,
                        total: 6,
                        problem: None,
                    }));
                }
                let _ = app.update(Message::PackageForm);
                for (field, value) in [
                    (StudentField::Ad, "Deniz Yılmaz"),
                    (StudentField::Sinif, "9-B"),
                ] {
                    let _ = app.update(Message::PackageFormEdit(field, value.into()));
                }
            }
            Screen::OgretmenTeslimler => {
                use crate::package::{Package, Student, Summary};
                use crate::teacher::{HandIns, Item, Outcome, Tally, Teacher};
                app.mode = crate::flow::Mode::Kod;
                let _ = app.update(Message::OpenExample(0));
                if let Some(exercise) = crate::exercise::find("tek-cift") {
                    let package = Package::new(exercise.clone(), Some("19.12.2026".into()));
                    let item = |file: &str, ad: &str, sinif: &str, gecen: usize, result| {
                        let bytes = package.write_hand_in(
                            "print('Çift')\n",
                            Some(Summary {
                                gecen,
                                toplam: 6,
                                surum: "0.1.5".into(),
                                tarih: "2026-12-18".into(),
                            }),
                            &Student {
                                ad: ad.into(),
                                sinif: sinif.into(),
                                no: String::new(),
                            },
                        );
                        Item {
                            path: PathBuf::from(file),
                            package: Package::read(&bytes).map_err(|_| String::new()),
                            result,
                        }
                    };
                    let tally = |ornek, kontrol| Tally {
                        samples: (ornek, 2),
                        checks: (kontrol, 4),
                        extra: (0, 0),
                        skipped: 0,
                    };
                    app.teacher = Some(Teacher::HandIns(HandIns {
                        folder: PathBuf::from("Teslimler 9-B"),
                        extra: None,
                        items: vec![
                            item(
                                "ada-teslim.kodevi-odev",
                                "Ada Demir",
                                "9-B",
                                6,
                                Some(Outcome::Done(tally(2, 4))),
                            ),
                            item(
                                "bora-teslim.kodevi-odev",
                                "Bora Şahin",
                                "9-B",
                                3,
                                Some(Outcome::Done(tally(1, 2))),
                            ),
                            item("teslim-3.kodevi-odev", "", "", 0, None),
                        ],
                        cut: false,
                        checking: None,
                        all: false,
                    }));
                    app.panel = Some(Panel::Alistirmalar);
                }
            }
            Screen::HataDefteri => {
                use crate::notebook::{Day, Entry};
                let _ = app.update(Message::OpenExample(0));
                app.panel = Some(Panel::Hatalar);
                let today = Day::today();
                let day = |ago: i64| Day(today.0 - ago).key();
                for (rule, sayi, ilk, son) in [
                    ("sozdizimi/iki-nokta-eksik", 4, 12, 0),
                    ("sozdizimi/girinti-bekleniyor", 2, 9, 1),
                    ("calisma-zamani/isim-tanimsiz", 3, 3, 0),
                    ("calisma-zamani/int-donusum", 1, 10, 10),
                ] {
                    app.notebook.insert(
                        rule.into(),
                        Entry {
                            sayi,
                            ilk: day(ilk),
                            son: day(son),
                        },
                    );
                }
                app.notebook_open = Some("calisma-zamani/isim-tanimsiz".into());
            }
            Screen::Hata => {
                use crate::run::Kind;
                let _ = app.update(Message::OpenExample(1));
                let id = app.documents[0].id;
                app.output.start();
                app.output.push(Kind::Out, "1. sınav notu: ");
                app.output.typed("85");
                app.output.push(Kind::Out, "2. sınav notu: ");
                app.output.typed("doksan");
                app.output.status = crate::run::Status::Failed(Duration::from_millis(4_180));
                let file = "not-hesaplama.py";
                let error = kodevi_runner::PythonError {
                    kind: "ValueError".into(),
                    classes: vec!["ValueError".into(), "Exception".into(), "BaseException".into()],
                    builtin: true,
                    message: "could not convert string to float: 'doksan'".into(),
                    frames: vec![kodevi_runner::Frame {
                        file: file.into(),
                        line: 4,
                        function: "<module>".into(),
                        code: "sinav2 = float(input(\"2. sınav notu: \"))".into(),
                        column: 10,
                        end_line: 4,
                        end_column: 41,
                        variables: vec![kodevi_runner::Variable {
                            name: "sinav1".into(),
                            kind: "float".into(),
                            value: "85.0".into(),
                            length: None,
                        }],
                    }],
                    skipped_frames: 0,
                    text: "Traceback (most recent call last):\n  File \"not-hesaplama.py\", line 4, in <module>\n    sinav2 = float(input(\"2. sınav notu: \"))\nValueError: could not convert string to float: 'doksan'\n".into(),
                    line: 0,
                    column: 0,
                    end_line: 0,
                    end_column: 0,
                    chain: Vec::new(),
                };
                app.output.push(Kind::Err, &error.text);
                app.run_target = Some(RunTarget {
                    doc: id,
                    file: PathBuf::from(file),
                    revision: app.documents[0].editor.revision(),
                    version: None,
                });
                app.crashed(&error);

                app.output.error = Some(error);
            }
            Screen::Duzelt => {
                use crate::run::Kind;
                app.panel = None;
                let id = app.add_document("not-kontrol.py".into(), NOT_KONTROL);
                app.show_document(id);
                app.output.start();
                app.output.status = crate::run::Status::Failed(Duration::from_millis(120));
                let text = "  File \"not-kontrol.py\", line 2\n    if not_ >= 50\n                 ^\nSyntaxError: expected ':'\n";
                let error = kodevi_runner::PythonError {
                    kind: "SyntaxError".into(),
                    classes: vec![
                        "SyntaxError".into(),
                        "Exception".into(),
                        "BaseException".into(),
                    ],
                    builtin: true,
                    message: "expected ':'".into(),
                    frames: Vec::new(),
                    skipped_frames: 0,
                    text: text.into(),
                    line: 2,
                    column: 14,
                    end_line: 2,
                    end_column: 15,
                    chain: Vec::new(),
                };
                app.output.push(Kind::Err, &error.text);
                app.run_target = Some(RunTarget {
                    doc: id,
                    file: PathBuf::from("not-kontrol.py"),
                    revision: app.document(id).map_or(0, |d| d.editor.revision()),
                    version: None,
                });
                app.crashed(&error);
                app.output.error = Some(error);
                let _ = app.update(Message::CrashFixPreview);
            }
            Screen::SonCalisan => {
                app.panel = None;
                let id = app.add_document("not-kontrol.py".into(), NOT_KONTROL_BOZUK);
                app.show_document(id);
                app.offer_version(
                    id,
                    crate::versions::Version {
                        no: 3,
                        // Ten minutes ago, so the picture says the same
                        // every day.
                        time: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map_or(0, |d| d.as_secs())
                            .saturating_sub(600),
                        text: NOT_KONTROL_CALISAN.into(),
                    },
                );
            }
            Screen::Rehber => {
                let _ = app.update(Message::OpenExample(4));
                let _ = app.update(Message::GuideShow(
                    crate::guide::find("for").unwrap_or_default(),
                ));
            }
            Screen::RehberKart => {
                let _ = app.update(Message::OpenExample(4));
                if let Some(doc) = app.documents.last() {
                    // `range` on line 6, where it is drawn at 1366×768.
                    let line = doc.editor.line_start(5);
                    let column = doc.editor.line_string(5).find("range").unwrap_or(0);
                    let id = doc.id;
                    let _ = app.update(Message::Editor(
                        id,
                        Action::Hover(Some((line + column + 2, iced::Point::new(570.0, 222.0)))),
                    ));
                }
            }
            Screen::Hakkinda => {
                app.panel = Some(Panel::Ayarlar);
                let _ = app.update(Message::AboutOpen);
            }
            Screen::Tanitim => {
                // A first start: an empty program shown as a flowchart.
                let _ = app.update(Message::NewFileIn(Mode::Akis));
                app.tabs.retain(|t| *t != Tab::Welcome);
                app.active_tab = app.tabs.len().saturating_sub(1);
                let _ = app.update(Message::TourStart);
            }
            Screen::Sunum => {
                use crate::run::Kind;
                let _ = app.update(Message::OpenExample(1));
                app.output.start();
                app.output.push(Kind::Out, "1. sınav notu: ");
                app.output.typed("85");
                app.output.push(Kind::Out, "2. sınav notu: ");
                app.output.typed("90");
                app.output.push(Kind::Out, "Proje notu: ");
                app.output.typed("78");
                app.output.push(Kind::Out, "Ortalaman: 84.33 (İyi)\n");
                app.output.status = crate::run::Status::Finished(Duration::from_millis(6_240));
                let _ = app.update(Message::TogglePresentation);
                app.notice = None;
            }
            Screen::Ara => {
                app.panel = Some(Panel::Ara);
                app.search = "toplam".to_string();
            }
            Screen::Ayarlar => app.panel = Some(Panel::Ayarlar),
            Screen::Akis => {
                app.panel = None;
                let _ = app.update(Message::OpenExample(2));
                // The canvas size at 1366×768 with the side panel closed.
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
                // The decision in the loop picked, its form open.
                let node = app.documents.last().and_then(|doc| {
                    let (diagram, _) = doc.flow.current()?;
                    diagram
                        .nodes
                        .iter()
                        .position(|n| n.python.starts_with("if "))
                });
                if let Some(node) = node {
                    let _ = app.update(Message::Flow(FlowMessage::Click(Some(node), None)));
                    if let Some(doc) = app.documents.last_mut() {
                        doc.flow.reveal(node);
                    }
                }
            }
            Screen::AkisEkle => {
                app.panel = None;
                let _ = app.update(Message::OpenExample(0));
                // The canvas size at 1366×768 with the side panel closed.
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
                let _ = app.update(Message::Flow(FlowMessage::Click(None, Some(1))));
                let _ = app.update(Message::Flow(FlowMessage::Choose(FormKind::Karar)));
                let _ = app.update(Message::Flow(FlowMessage::Edit(
                    kodevi_akis::edit::Field::Cond,
                    "n > 0".into(),
                )));
            }
            Screen::AkisKaydet => {
                app.panel = None;
                let _ = app.update(Message::OpenExample(0));
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
                let _ = app.update(Message::Flow(FlowMessage::ExportOpen));
                let _ = app.update(Message::Flow(FlowMessage::ExportFormat(
                    crate::export::Format::Png,
                )));
                let _ = app.update(Message::Flow(FlowMessage::ExportEdit(
                    ExportField::Class,
                    "9-A".into(),
                )));
                // A fixed date, so the picture does not change every day.
                let _ = app.update(Message::Flow(FlowMessage::ExportEdit(
                    ExportField::Date,
                    "14.12.2026".into(),
                )));
            }
            Screen::AkisAdim => {
                use crate::run::Kind;
                use kodevi_runner::{Step, Variable};
                app.panel = None;
                let _ = app.update(Message::OpenExample(5));
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
                let id = app.documents[0].id;
                app.run_target = Some(RunTarget {
                    doc: id,
                    file: PathBuf::from("faktoriyel.py"),
                    revision: app.documents[0].editor.revision(),
                    version: None,
                });
                app.stepping = true;
                let variable = |name: &str, value: &str| Variable {
                    name: name.into(),
                    kind: "int".into(),
                    value: value.into(),
                    length: None,
                };
                // The fourth turn of the loop in faktoriyel_dongu(5).
                app.step = Some(StepView {
                    doc: id,
                    line: 0,
                    function: String::new(),
                    variables: Vec::new(),
                    count: 11,
                    waiting: true,
                    finished: false,
                });
                let _ = app.stepped(Step {
                    line: 6,
                    function: "faktoriyel_dongu".into(),
                    variables: vec![
                        variable("n", "5"),
                        variable("sonuc", "6"),
                        variable("i", "4"),
                    ],
                });
                app.output.start();
                app.output.push(Kind::Out, "Faktöriyeli alınacak sayı: ");
                app.output.typed("5");
            }
            Screen::IzTablosu => {
                use crate::run::Kind;
                use kodevi_runner::{Step, Variable};
                app.panel = None;
                let _ = app.update(Message::OpenExample(0));
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
                let id = app.documents[0].id;
                app.run_target = Some(RunTarget {
                    doc: id,
                    file: PathBuf::from("toplam-1-n.py"),
                    revision: app.documents[0].editor.revision(),
                    version: None,
                });
                app.stepping = true;
                let int = |name: &str, value: i32| Variable {
                    name: name.into(),
                    kind: "int".into(),
                    value: value.to_string(),
                    length: None,
                };
                // toplam-1-n.py with n = 4, stopped before the last turn adds 4.
                let mut steps = vec![(3, vec![]), (4, vec![int("n", 4)])];
                let mut toplam = 0;
                steps.push((6, vec![int("n", 4), int("toplam", 0)]));
                for i in 1..=4 {
                    steps.push((7, vec![int("n", 4), int("toplam", toplam), int("i", i)]));
                    if i < 4 {
                        toplam += i;
                        steps.push((6, vec![int("n", 4), int("toplam", toplam), int("i", i)]));
                    }
                }
                for (line, variables) in steps {
                    let _ = app.stepped(Step {
                        line,
                        function: "<module>".into(),
                        variables,
                    });
                }
                app.output.start();
                app.output.push(Kind::Out, "Kaça kadar toplayalım? ");
                app.output.typed("4");
                app.bottom_open = true;
                app.bottom_tab = BottomTab::IzTablosu;
            }
            Screen::HizliDene => {
                use crate::quick::{Entry, Outcome};
                let _ = app.update(Message::OpenExample(1));
                let tried = [
                    ("2 + 3 * 4", Outcome::Printed("14".into())),
                    ("'merhaba'.upper()", Outcome::Printed("'MERHABA'".into())),
                    ("len('Kodevi')", Outcome::Printed("6".into())),
                    (
                        "int('on iki')",
                        Outcome::Error {
                            output: String::new(),
                            title: "'on iki' tam sayıya çevrilemez".into(),
                            kind: "ValueError".into(),
                        },
                    ),
                ];
                for (code, outcome) in tried {
                    app.quick.push(Entry {
                        code: code.into(),
                        outcome,
                    });
                }
                app.quick.input = "[n * n for n in range(5)]".into();
                app.bottom_open = true;
                app.bottom_tab = BottomTab::HizliDene;
            }
            Screen::AkisKontrol => {
                app.panel = None;
                let id = app.add_document("sayac.py".into(), SAYAC);
                app.show_document(id);
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
            }
            Screen::AkisKalip => {
                app.panel = None;
                let _ = app.update(Message::NewFileIn(Mode::Akis));
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
                let _ = app.update(Message::Flow(FlowMessage::Click(None, Some(0))));
                let _ = app.update(Message::Flow(FlowMessage::Template(3)));
            }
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
        let task = self.update_inner(message);
        // An exercise solved with the flowchart keeps its code hidden, even
        // when its tab comes back to the front in Kod mode.
        if self.mode == Mode::Kod && self.drawing_locked() {
            self.mode = Mode::Akis;
        }
        // Only Akış mode shows the flowchart. In Kod mode it is not worked
        // out on every key: in a 5,000-line file that alone took 17 ms
        // (docs/PERFORMANS.md). Switching to Akış draws it at once.
        let mut task = task;
        if self.mode == Mode::Akis {
            self.refresh_flow();
        } else if self.preview_shown() {
            task = Task::batch([task, self.refresh_preview()]);
        }
        self.refresh_find();
        self.sync_recovery();
        self.sync_state();
        task
    }

    /// Whether the flowchart preview is beside the code now.
    pub(crate) fn preview_shown(&self) -> bool {
        self.preview && self.mode == Mode::Kod && self.presenting.is_none()
    }

    /// Keeps the Kod mode preview up to date. Files up to
    /// [`PREVIEW_NOW_LINES`] lines are worked out at once (a few ms); larger
    /// ones at most every [`PREVIEW_DELAY`], so typing stays quick.
    fn refresh_preview(&mut self) -> Task<Message> {
        let words = self.words;
        let Some(doc) = self.active_document() else {
            return Task::none();
        };
        if doc.editor.len_lines() > PREVIEW_MAX_LINES
            || doc.flow.is_current(doc.editor.revision(), words)
        {
            return Task::none();
        }
        if doc.editor.len_lines() <= PREVIEW_NOW_LINES {
            self.refresh_flow();
            return Task::none();
        }
        if self.preview_pending {
            return Task::none();
        }
        self.preview_pending = true;
        let (sender, receiver) = iced::futures::channel::oneshot::channel();
        let spawned = std::thread::Builder::new()
            .name("kodevi-onizleme".to_string())
            .spawn(move || {
                std::thread::sleep(PREVIEW_DELAY);
                let _ = sender.send(());
            });
        if spawned.is_err() {
            self.preview_pending = false;
            self.refresh_flow();
            return Task::none();
        }
        Task::perform(receiver, |_| Message::PreviewRefresh)
    }

    fn update_inner(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TogglePanel(panel) => {
                self.panel = if self.panel == Some(panel) {
                    None
                } else {
                    Some(panel)
                };
            }
            Message::OpenExample(index) => {
                if let Some(doc) = self.documents.iter().find(|d| d.example == Some(index)) {
                    let id = doc.id;
                    self.show_document(id);
                } else {
                    let example = &crate::examples::all()[index];
                    let id = self.add_document(example.file_name.to_string(), example.code);
                    if let Some(doc) = self.document_mut(id) {
                        doc.example = Some(index);
                    }
                }
            }
            Message::Flow(message) => return self.flow_update(message),
            Message::ShowWelcome => match self.tabs.iter().position(|t| *t == Tab::Welcome) {
                Some(index) => self.active_tab = index,
                None => {
                    self.tabs.insert(0, Tab::Welcome);
                    self.active_tab = 0;
                }
            },
            Message::NewFileIn(mode) => {
                self.mode = mode;
                return self.update_inner(Message::NewFile);
            }
            Message::NewFile => {
                let number = (1..)
                    .find(|n| {
                        let name = t!("dosya.adsiz", sayi = n);
                        !self.documents.iter().any(|d| d.name == name)
                    })
                    .unwrap_or(1);
                self.add_document(t!("dosya.adsiz", sayi = number), "");
            }
            Message::Editor(id, Action::Hover(rest)) => {
                self.hover = rest.and_then(|(at, point)| {
                    let doc = self.document(id)?;
                    let entry = hover_entry(&doc.editor, at)?;
                    Some(Hover {
                        doc: id,
                        entry,
                        point,
                    })
                });
            }
            Message::Editor(id, action) => {
                self.hover = None;
                let size = self.code_size;
                if let Some(doc) = self.document_mut(id) {
                    apply_action(doc, action, CodeMetrics::new(size));
                }
            }
            Message::OpenFile => {
                if !files::HAS_DIALOGS {
                    self.notice = Some(Notice::error(t!("dosya.pencere-yok")));
                    return Task::none();
                }
                return Task::perform(
                    files::pick_file(self.last_folder.clone()),
                    Message::FilePicked,
                );
            }
            Message::FileDropped(path) if path.is_dir() => {
                self.panel = Some(Panel::Dosyalar);
                return self.open_folder(path);
            }
            Message::FilePicked(Some(path)) | Message::FileDropped(path) => {
                return self.open_path(path);
            }
            Message::OpenFolder => {
                if !files::HAS_DIALOGS {
                    self.notice = Some(Notice::error(t!("dosya.pencere-yok")));
                    return Task::none();
                }
                let start = self
                    .tree
                    .as_ref()
                    .map(|t| t.root.clone())
                    .or_else(|| self.last_folder.clone());
                return Task::perform(files::pick_folder(start), Message::FolderPicked);
            }
            Message::FolderPicked(Some(path)) => {
                self.panel = Some(Panel::Dosyalar);
                return self.open_folder(path);
            }
            Message::FolderPicked(None) => {}
            Message::DirListed(dir, listing) => self.dir_listed(dir, listing),
            Message::TreeToggle(dir) => {
                if let Some(tree) = &mut self.tree {
                    if tree.expanded.remove(&dir) {
                        return Task::none();
                    }
                    tree.expanded.insert(dir.clone());
                    return list_dirs(vec![dir]);
                }
            }
            Message::TreeOpen(path) => return self.open_path(path),
            Message::CloseFolder => self.tree = None,
            Message::FilePicked(None) => {}
            Message::FileLoaded(path, result) => self.file_loaded(path, result),
            Message::Save => {
                if let Some(id) = self.active_document().map(|d| d.id) {
                    return self.save(id, false);
                }
            }
            Message::SaveAs => {
                if let Some(id) = self.active_document().map(|d| d.id) {
                    return self.save(id, true);
                }
            }
            Message::SavePathPicked(id, Some(path)) => {
                self.last_folder = path.parent().map(PathBuf::from);
                if let Some(doc) = self.document_mut(id) {
                    doc.name = files::display_name(&path);
                    doc.path = Some(path);
                    doc.example = None;
                    doc.stamp = None;
                }
                return self.save(id, false);
            }
            Message::SavePathPicked(id, None) => {
                if self.close_after_save == Some(id) {
                    self.close_after_save = None;
                }
            }
            Message::Saved(id, mark, result) => return self.saved(id, mark, result),
            Message::ConfirmSave => {
                if let Some(Confirm::CloseTab(id)) = self.confirm.take() {
                    self.close_after_save = Some(id);
                    return self.save(id, false);
                }
            }
            Message::ConfirmDiscard => match self.confirm.take() {
                Some(Confirm::CloseTab(id)) => self.close_document(id),
                Some(Confirm::Quit) => return self.quit(),
                Some(Confirm::Uninstall) => return self.uninstall(),
                Some(
                    Confirm::Recover
                    | Confirm::OpenLarge
                    | Confirm::DiskChanged
                    | Confirm::LastWorking
                    | Confirm::About
                    | Confirm::Tour(_),
                )
                | None => {}
            },
            // For the recovery question this means "later": the copies stay
            // and are offered again at the next start.
            Message::ConfirmCancel => match self.confirm.take() {
                // Esc or a click outside keeps the student's text.
                Some(Confirm::DiskChanged) => self.answer_disk_change(false),
                Some(Confirm::Recover) => self.recovery_found = None,
                Some(Confirm::OpenLarge) => self.large_pending = None,
                Some(Confirm::LastWorking) => self.restore = None,
                // Geç, Esc or a click outside: the tour is not shown again.
                Some(Confirm::Tour(_)) => self.tour_seen = true,
                _ => {}
            },
            Message::RecoverRestore => self.restore_recovered(),
            Message::SessionLoaded(loaded, active) => {
                self.session_loading = false;
                // Reopening must not reorder the recent list.
                let recent = self.recent.clone();
                let mut ids = Vec::new();
                for (path, result) in loaded {
                    // A file that was moved or deleted since is skipped.
                    if result.is_ok() {
                        self.file_loaded(path.clone(), result);
                    }
                    ids.push(
                        self.documents
                            .iter()
                            .find(|d| d.path.as_ref() == Some(&path))
                            .map(|d| d.id),
                    );
                }
                self.recent = recent;
                if let Some(Some(id)) = active.and_then(|i| ids.get(i)).copied() {
                    self.show_document(id);
                }
                if let Some(path) = self.start_file.take() {
                    return self.open_path(path);
                }
            }
            Message::OpenRecent(path) => return self.open_path(path),
            Message::Run if self.step_waiting() => {
                return self.update_inner(Message::StepContinue);
            }
            Message::Run => {
                self.stepping = false;
                self.step = None;
                // F5 again while the İpucu is shown means "run anyway".
                let active = self.active_document().map(|doc| doc.id);
                if self
                    .risk_tip
                    .as_ref()
                    .is_some_and(|tip| Some(tip.doc) == active)
                {
                    return self.update_inner(Message::RiskRunAnyway);
                }
                return self.run_active();
            }
            Message::Stop => {
                if let Some(active) = &self.running {
                    active.run.stop();
                }
            }
            Message::Step => {
                if self.step_waiting() {
                    if let Some(active) = &mut self.running
                        && active.run.step().is_ok()
                        && let Some(step) = &mut self.step
                    {
                        step.waiting = false;
                    }
                    return Task::none();
                }
                if self.running.is_some() {
                    return Task::none();
                }
                self.stepping = true;
                self.step = None;
                return self.run_active();
            }
            Message::StepContinue => {
                if self.step_waiting()
                    && let Some(active) = &mut self.running
                    && active.run.run_free().is_ok()
                {
                    self.step = None;
                }
            }
            Message::StepClose => self.step = None,
            Message::RunEvent(generation, event) => return self.run_event(generation, event),
            Message::RunInput(text) => self.output.input = text,
            Message::RunInputSubmit => {
                if let Some(active) = &mut self.running {
                    let line = std::mem::take(&mut self.output.input);
                    if active.run.send_line(&line).is_ok() {
                        self.output.typed(&line);
                        self.output.waiting = false;
                    }
                }
            }
            Message::RunInputEnd => {
                if let Some(active) = &mut self.running {
                    active.run.end_input();
                    self.output.waiting = false;
                }
            }
            Message::WindowFocused => {
                return Task::batch([self.check_disk(), self.relist_tree()]);
            }
            Message::PaletteOpen => {
                if self.confirm.is_some() {
                    return Task::none();
                }
                self.palette = Some(crate::palette::Palette::default());
                return crate::palette::focus_input();
            }
            Message::PaletteQuery(query) => {
                if let Some(palette) = &mut self.palette {
                    palette.query = query;
                    palette.selected = 0;
                    return crate::palette::reveal(0);
                }
            }
            Message::PaletteMove(delta) => {
                if let Some(palette) = &self.palette {
                    let count = crate::palette::filtered(self, &palette.query).len();
                    let selected = palette
                        .selected
                        .saturating_add_signed(delta)
                        .min(count.saturating_sub(1));
                    if let Some(palette) = &mut self.palette {
                        palette.selected = selected;
                    }
                    return crate::palette::reveal(selected);
                }
            }
            Message::PaletteRun(index) => {
                let Some(palette) = self.palette.take() else {
                    return Task::none();
                };
                let Some(entry) = crate::palette::filtered(self, &palette.query)
                    .into_iter()
                    .nth(index)
                else {
                    self.palette = Some(palette);
                    return Task::none();
                };
                // The editor gets the keyboard back first; a command that
                // opens its own field (find, go to line) then takes it.
                let focus = if self.active_document().is_some() {
                    crate::code_view::focus_editor()
                } else {
                    Task::none()
                };
                let task = self.update_inner(entry.message);
                return Task::batch([focus, task]);
            }
            Message::PaletteClose => {
                if self.palette.take().is_some() && self.active_document().is_some() {
                    return crate::code_view::focus_editor();
                }
            }
            Message::SetIndent(indent) => {
                self.editor_config.indent = indent;
                self.apply_editor_config();
            }
            Message::SetAutoClose(on) => {
                self.editor_config.auto_close = on;
                self.apply_editor_config();
            }
            Message::SetRiskTips(on) => self.risk_tips = on,
            Message::UninstallAsk => {
                if self.confirm.is_none() {
                    self.confirm = Some(Confirm::Uninstall);
                }
            }
            Message::RiskRunAnyway => {
                if let Some(tip) = self.risk_tip.take() {
                    self.risk_ok.insert(tip.doc);
                    return self.run_active();
                }
            }
            Message::RiskCancel => self.risk_tip = None,
            Message::CrashClose => {
                if let Some(crash) = &mut self.crash {
                    crash.open = false;
                }
            }
            Message::CrashShow => {
                if let Some(crash) = &mut self.crash {
                    crash.open = true;
                }
                return self.crash_go_to_line(false);
            }
            Message::CrashGoToLine => return self.crash_go_to_line(true),
            Message::CrashFixPreview => {
                let ready = self.crash_fix_ready();
                if let Some(crash) = &mut self.crash {
                    crash.fix_open = ready;
                }
            }
            Message::CrashFixCancel => {
                if let Some(crash) = &mut self.crash {
                    crash.fix_open = false;
                }
            }
            Message::CrashFixApply => return self.apply_crash_fix(),
            Message::LastWorkingPreview => self.preview_last_working(),
            Message::LastWorkingApply => return self.apply_last_working(),
            Message::CrashToggleRaw => {
                if let Some(crash) = &mut self.crash {
                    crash.raw = !crash.raw;
                }
            }
            Message::CrashCopyReport => {
                if let (Some(crash), Some(error)) = (&self.crash, &self.output.error) {
                    let report = crate::view::error_card::report(&crash.card, error);
                    self.notice = Some(Notice::info(t!("hata-karti.kopyalandi")));
                    return iced::clipboard::write(report);
                }
            }
            Message::RiskNeverShow => {
                self.risk_tip = None;
                self.risk_tips = false;
            }
            Message::DiskChecked(changes) => self.disk_checked(changes),
            Message::DiskReload => self.answer_disk_change(true),
            Message::DiskKeepMine => self.answer_disk_change(false),
            Message::OpenLargeAnyway => {
                self.confirm = None;
                if let Some((path, _)) = self.large_pending.take() {
                    let key = path.clone();
                    return Task::perform(files::load_large(path), move |result| {
                        Message::FileLoaded(key.clone(), result)
                    });
                }
            }
            Message::RecoverDiscard => {
                if let Some(found) = self.recovery_found.take() {
                    recovery::remove(&found);
                }
                self.confirm = None;
            }
            Message::DismissNotice => self.notice = None,
            Message::Escape => {
                // The same as Vazgeç or a click outside the question.
                if self.confirm.is_some() {
                    return self.update_inner(Message::ConfirmCancel);
                }
                if let Some(crash) = &mut self.crash
                    && crash.open
                {
                    crash.open = false;
                    return Task::none();
                }
                if self.palette.is_some() {
                    return self.update_inner(Message::PaletteClose);
                }
                if self.bar.take().is_some() {
                    return crate::code_view::focus_editor();
                }
                if self.presenting.is_some()
                    && !(self.mode == Mode::Akis && self.active_document().is_some())
                {
                    return self.update_inner(Message::TogglePresentation);
                }
                if self.mode == Mode::Akis && self.active_document().is_some() {
                    if self.flow.form.take().is_some() {
                        self.flow.ask_delete = false;
                        if matches!(self.flow.pick, Pick::Slot(_)) {
                            self.flow.pick = Pick::None;
                        }
                    } else {
                        self.flow.pick = Pick::None;
                    }
                }
            }
            Message::CloseBar => {
                self.bar = None;
                return crate::code_view::focus_editor();
            }
            Message::FindOpen(replace) => {
                let selected = self.active_document().map(|d| d.editor.selected_text());
                return self.open_find(replace, selected);
            }
            Message::FindQuery(text) => {
                if let Some(Bar::Find(find)) = &mut self.bar {
                    find.query.text = text;
                    find.stale = true;
                }
            }
            Message::ReplaceText(text) => {
                if let Some(Bar::Find(find)) = &mut self.bar {
                    find.replacement = text;
                }
            }
            Message::FindToggle(option) => {
                if let Some(Bar::Find(find)) = &mut self.bar {
                    find.toggle(option);
                }
            }
            Message::FindNext => self.find_step(true),
            Message::FindPrevious => self.find_step(false),
            Message::ReplaceOne => self.replace_one(),
            Message::ReplaceAll => self.replace_all(),
            Message::GoToOpen => {
                if self.active_document().is_some() {
                    self.bar = Some(Bar::GoTo(String::new()));
                    return crate::find::focus_input();
                }
            }
            Message::GoToInput(text) => {
                if let Some(Bar::GoTo(value)) = &mut self.bar {
                    *value = text.chars().filter(char::is_ascii_digit).take(7).collect();
                }
            }
            Message::GoToSubmit => {
                let line = match &self.bar {
                    Some(Bar::GoTo(value)) => value.parse::<usize>().ok(),
                    _ => None,
                };
                if let Some(line) = line {
                    let size = self.code_size;
                    if let Some(doc) = self.active_document_mut() {
                        doc.editor.go_to_line(line.saturating_sub(1));
                        doc.reveal_cursor(CodeMetrics::new(size));
                    }
                    self.bar = None;
                    return crate::code_view::focus_editor();
                }
            }
            Message::SelectTab(index) => {
                if index < self.tabs.len() {
                    self.active_tab = index;
                }
            }
            Message::CloseTab(index) => self.request_close(index),
            Message::CloseActiveTab => self.request_close(self.active_tab),
            Message::NextTab => {
                if !self.tabs.is_empty() {
                    self.active_tab = (self.active_tab + 1) % self.tabs.len();
                }
            }
            Message::SelectBottomTab(tab) => {
                self.bottom_tab = tab;
                self.bottom_open = true;
                if tab == BottomTab::HizliDene {
                    return iced::widget::operation::focus(crate::view::quick_input_id());
                }
            }
            Message::ToggleBottomPanel => self.bottom_open = !self.bottom_open,
            Message::SearchChanged(text) => self.search = text,
            Message::GuideQuery(text) => {
                self.guide_query = text;
                self.guide_entry = None;
            }
            Message::GuideShow(index) => {
                self.panel = Some(Panel::Rehber);
                self.guide_entry = Some(index);
            }
            Message::GuideBack => {
                self.guide_entry = None;
                return iced::widget::operation::focus(crate::view::guide::input_id());
            }
            Message::GuideCopy(code) => {
                self.notice = Some(Notice::info(t!("rehber.kopyalandi")));
                return iced::clipboard::write(code);
            }
            Message::TogglePresentation => {
                if let Some(before) = self.presenting.take() {
                    self.code_size = before.code_size;
                    if self.panel.is_none() {
                        self.panel = before.panel;
                    }
                    self.notice = None;
                } else {
                    self.presenting = Some(Presenting {
                        code_size: self.code_size,
                        panel: self.panel.take(),
                    });
                    let m = style::metrics();
                    self.code_size = self
                        .code_size
                        .max(PRESENTING_CODE_SIZE)
                        .min(m.code_font_max);
                    self.notice = Some(Notice::info(t!("sunum.acik")));
                }
                self.hover = None;
            }
            Message::AboutOpen => {
                self.palette = None;
                self.confirm = Some(Confirm::About);
            }
            Message::ConfirmEnter => {
                let primary = match self.confirm {
                    Some(Confirm::CloseTab(_)) => Message::ConfirmSave,
                    Some(Confirm::OpenLarge) => Message::OpenLargeAnyway,
                    Some(Confirm::DiskChanged) => Message::DiskKeepMine,
                    Some(Confirm::LastWorking) => Message::LastWorkingApply,
                    Some(Confirm::Recover) => Message::RecoverRestore,
                    Some(Confirm::Tour(_)) => Message::TourNext,
                    // Here the highlighted button is the safe one: Vazgeç
                    // or Kapat.
                    Some(Confirm::Quit | Confirm::Uninstall | Confirm::About) => {
                        Message::ConfirmCancel
                    }
                    None => return Task::none(),
                };
                return self.update_inner(primary);
            }
            Message::PreviewToggle => {
                self.palette = None;
                self.preview = !self.preview;
            }
            Message::PreviewRefresh => {
                self.preview_pending = false;
                let short = self
                    .active_document()
                    .is_some_and(|d| d.editor.len_lines() <= PREVIEW_MAX_LINES);
                if self.preview_shown() && short {
                    self.refresh_flow();
                }
            }
            Message::PreviewGoTo(line) => {
                let size = self.code_size;
                if let Some(doc) = self.active_document_mut() {
                    doc.editor.go_to_line(line);
                    doc.reveal_cursor(CodeMetrics::new(size));
                }
                return crate::code_view::focus_editor();
            }
            Message::FocusNext => return iced::widget::operation::focus_next(),
            Message::FocusPrevious => return iced::widget::operation::focus_previous(),
            Message::TourStart => {
                self.palette = None;
                self.confirm = Some(Confirm::Tour(0));
            }
            Message::TourNext => {
                if let Some(Confirm::Tour(step)) = self.confirm {
                    if step + 1 < TOUR_STEPS {
                        self.confirm = Some(Confirm::Tour(step + 1));
                    } else {
                        self.confirm = None;
                        self.tour_seen = true;
                    }
                }
            }
            Message::TourBack => {
                if let Some(Confirm::Tour(step)) = self.confirm {
                    self.confirm = Some(Confirm::Tour(step.saturating_sub(1)));
                }
            }
            Message::NotebookToggle(rule) => {
                self.notebook_open = if self.notebook_open.as_ref() == Some(&rule) {
                    None
                } else {
                    Some(rule)
                };
            }
            Message::NotebookClear => {
                if self.notebook_clearing {
                    self.notebook.clear();
                    // The "first time" notes start over too: the student
                    // asked Kodevi to forget what it has seen.
                    self.seen_errors.clear();
                    self.notebook_open = None;
                    self.notebook_clearing = false;
                    self.notice = Some(Notice::info(t!("defter.temizlendi")));
                } else {
                    self.notebook_clearing = true;
                }
            }
            Message::NotebookKeep => self.notebook_clearing = false,
            Message::ExerciseOpen(id) => self.open_exercise(&id),
            Message::ExerciseList => self.exercise_list = true,
            Message::ExerciseShow => {
                self.exercise_list = false;
                if let Some(doc) = self.exercise.as_ref().map(|o| o.doc)
                    && self.document(doc).is_some()
                {
                    self.show_document(doc);
                }
            }
            Message::ExerciseHint => {
                if let Some(open) = &mut self.exercise {
                    let hints = open.exercise().map_or(0, |e| e.ipuclari.len());
                    open.hints = (open.hints + 1).min(hints);
                }
            }
            Message::ExerciseCheck => return self.check_exercise(),
            Message::ExerciseDraw => {
                if let Some(open) = &mut self.exercise {
                    open.drawing = true;
                    let doc = open.doc;
                    self.show_document(doc);
                    return self.set_mode(Mode::Akis);
                }
            }
            Message::ExerciseApply => {
                if let Some(open) = &mut self.exercise
                    && open.drawing
                {
                    open.drawing = false;
                    let doc = open.doc;
                    self.show_document(doc);
                    let shown = self.set_mode(Mode::Kod);
                    return Task::batch([shown, self.update_inner(Message::Run)]);
                }
            }
            Message::ExerciseChecked(generation, result) => {
                if generation == self.exercise_generation
                    && let Some(open) = &mut self.exercise
                {
                    // A package is not one of the built-in exercises, even when
                    // it shares an id with one.
                    if open.package.is_none()
                        && result.as_ref().is_ok_and(crate::exercise::Report::solved)
                    {
                        self.solved.insert(open.id.clone());
                    }
                    open.checking = false;
                    open.result = Some(result);
                }
            }
            Message::PackageLoaded(Ok((path, package))) => self.open_package(path, *package),
            Message::PackageLoaded(Err(why)) => self.notice = Some(Notice::error(why)),
            Message::PackageRestart => {
                if let Some(from) = self.exercise.as_ref().and_then(|o| o.package.as_deref()) {
                    let (path, package) = (from.path.clone(), from.package.clone());
                    self.exercise = None;
                    self.open_package(path, package);
                }
            }
            Message::PackageForm => {
                if let Some(from) = self
                    .exercise
                    .as_mut()
                    .and_then(|o| o.package.as_deref_mut())
                {
                    from.form = Some(crate::package::Student::default());
                }
            }
            Message::PackageFormEdit(field, value) => {
                if let Some(student) = self
                    .exercise
                    .as_mut()
                    .and_then(|o| o.package.as_deref_mut())
                    .and_then(|from| from.form.as_mut())
                {
                    student.set(field, value);
                }
            }
            Message::PackageFormCancel => {
                if let Some(from) = self
                    .exercise
                    .as_mut()
                    .and_then(|o| o.package.as_deref_mut())
                {
                    from.form = None;
                }
            }
            Message::PackageHandIn => {
                let Some(from) = self.exercise.as_ref().and_then(|o| o.package.as_deref()) else {
                    return Task::none();
                };
                if !files::HAS_DIALOGS {
                    self.notice = Some(Notice::error(t!("dosya.pencere-yok")));
                    return Task::none();
                }
                let folder = from.path.parent().map(Path::to_path_buf);
                let name = crate::package::hand_in_name(&from.path, &from.package.exercise.id);
                return Task::perform(
                    files::pick_export_path(
                        t!("odev.teslim-pencere"),
                        name,
                        folder,
                        t!("odev.dosya-turu"),
                        crate::package::EXTENSION,
                    ),
                    Message::PackageHandInPath,
                );
            }
            Message::PackageHandInPath(None) => {}
            Message::PackageHandInPath(Some(path)) => return self.save_hand_in(path),
            Message::PackageHandInSaved(Ok(path)) => {
                // The form is closed so the name typed in it is gone.
                if let Some(from) = self
                    .exercise
                    .as_mut()
                    .and_then(|o| o.package.as_deref_mut())
                {
                    from.form = None;
                }
                self.notice = Some(Notice::info(t!(
                    "odev.teslim-kaydedildi",
                    ad = files::display_name(&path)
                )));
            }
            Message::PackageHandInSaved(Err(why)) => {
                self.notice = Some(Notice::error(t!("odev.teslim-olmadi", neden = why)));
            }
            Message::TeacherMake => {
                let in_front = self.active_document().map(|doc| {
                    let is_toml = doc.path.as_ref().is_some_and(|p| {
                        p.extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
                    }) || doc.name.to_lowercase().ends_with(".toml");
                    (doc.editor.rope().to_string(), is_toml)
                });
                let open = self.exercise.as_ref().and_then(|o| o.exercise());
                match crate::teacher::source(
                    in_front.as_ref().map(|(text, _)| text.as_str()),
                    in_front.as_ref().is_some_and(|(_, toml)| *toml),
                    open,
                ) {
                    Ok(exercise) => {
                        self.teacher = Some(crate::teacher::Teacher::Make(crate::teacher::Maker {
                            exercise,
                            due: String::new(),
                            busy: false,
                        }));
                        self.panel = Some(Panel::Alistirmalar);
                    }
                    Err(why) => self.notice = Some(Notice::error(why)),
                }
            }
            Message::TeacherDue(due) => {
                if let Some(crate::teacher::Teacher::Make(maker)) = &mut self.teacher {
                    maker.due = due.chars().take(40).collect();
                }
            }
            Message::TeacherSave => {
                let Some(crate::teacher::Teacher::Make(maker)) = &mut self.teacher else {
                    return Task::none();
                };
                if maker.busy {
                    return Task::none();
                }
                if !files::HAS_DIALOGS {
                    self.notice = Some(Notice::error(t!("dosya.pencere-yok")));
                    return Task::none();
                }
                maker.busy = true;
                let name = format!("{}.{}", maker.exercise.id, crate::package::EXTENSION);
                return Task::perform(
                    files::pick_export_path(
                        t!("ogretmen.paket-pencere"),
                        name,
                        self.last_folder.clone(),
                        t!("odev.dosya-turu"),
                        crate::package::EXTENSION,
                    ),
                    Message::TeacherSavePath,
                );
            }
            Message::TeacherSavePath(path) => {
                let Some(crate::teacher::Teacher::Make(maker)) = &mut self.teacher else {
                    return Task::none();
                };
                let Some(path) = path else {
                    maker.busy = false;
                    return Task::none();
                };
                maker.busy = true;
                let due = Some(maker.due.trim().to_string());
                let bytes = crate::package::Package::new(maker.exercise.clone(), due).write();
                return in_background(
                    "kodevi-paket",
                    move || {
                        kodevi_editor::file::save(&path, &bytes)
                            .map_err(|e| e.to_string())
                            .map(|_| path)
                    },
                    Message::TeacherSaved,
                );
            }
            Message::TeacherSaved(result) => {
                if let Some(crate::teacher::Teacher::Make(maker)) = &mut self.teacher {
                    maker.busy = false;
                }
                match result {
                    Ok(path) => {
                        if let Some(folder) = path.parent() {
                            self.last_folder = Some(folder.to_path_buf());
                        }
                        self.teacher = None;
                        self.notice = Some(Notice::info(t!(
                            "ogretmen.paket-kaydedildi",
                            ad = files::display_name(&path)
                        )));
                    }
                    Err(why) => {
                        self.notice = Some(Notice::error(t!("ogretmen.paket-olmadi", neden = why)));
                    }
                }
            }
            Message::TeacherHandIns => {
                if !files::HAS_DIALOGS {
                    self.notice = Some(Notice::error(t!("dosya.pencere-yok")));
                    return Task::none();
                }
                return Task::perform(
                    files::pick_folder(self.last_folder.clone()),
                    Message::TeacherFolder,
                );
            }
            Message::TeacherFolder(None) => {}
            Message::TeacherFolder(Some(folder)) => {
                return in_background(
                    "kodevi-teslimler",
                    move || crate::teacher::scan(&folder),
                    Message::TeacherScanned,
                );
            }
            Message::TeacherScanned(Ok(hand_ins)) => {
                self.last_folder = Some(hand_ins.folder.clone());
                self.teacher_generation += 1;
                self.teacher = Some(crate::teacher::Teacher::HandIns(hand_ins));
                self.panel = Some(Panel::Alistirmalar);
            }
            Message::TeacherScanned(Err(why)) => self.notice = Some(Notice::error(why)),
            Message::TeacherCheck(index) => return self.check_hand_in(index, false),
            Message::TeacherCheckAll => {
                let next = match &self.teacher {
                    Some(crate::teacher::Teacher::HandIns(h)) if h.checking.is_none() => h
                        .items
                        .iter()
                        .position(|i| i.code().is_some() && i.result.is_none()),
                    _ => None,
                };
                if let Some(index) = next {
                    return self.check_hand_in(index, true);
                }
            }
            Message::TeacherChecked(generation, index, outcome) => {
                let Some(crate::teacher::Teacher::HandIns(hand_ins)) = &mut self.teacher else {
                    return Task::none();
                };
                if generation != self.teacher_generation || hand_ins.checking != Some(index) {
                    return Task::none();
                }
                hand_ins.checking = None;
                if let Some(item) = hand_ins.items.get_mut(index) {
                    item.result = Some(outcome);
                }
                if hand_ins.all {
                    let next = hand_ins
                        .items
                        .iter()
                        .position(|i| i.code().is_some() && i.result.is_none());
                    match next {
                        Some(next) => return self.check_hand_in(next, true),
                        None => hand_ins.all = false,
                    }
                }
            }
            Message::TeacherOpenCode(index) => {
                let found = match &self.teacher {
                    Some(crate::teacher::Teacher::HandIns(h)) => {
                        h.items.get(index).and_then(|item| {
                            let stem = item
                                .path
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("teslim")
                                .to_string();
                            item.code()
                                .map(|code| (format!("{stem}.py"), code.to_string()))
                        })
                    }
                    _ => None,
                };
                if let Some((name, code)) = found {
                    let doc = self.add_document(name, &code);
                    self.show_document(doc);
                }
            }
            Message::TeacherClose => {
                self.teacher = None;
                self.teacher_generation += 1;
            }
            Message::QuickInput(line) => self.quick.input = line,
            Message::QuickRun => return self.quick_run(),
            Message::QuickDone(generation, code, outcome) => {
                if generation == self.quick.generation && self.quick.running {
                    self.quick.running = false;
                    self.quick.push(crate::quick::Entry { code, outcome });
                    return iced::widget::operation::focus(crate::view::quick_input_id());
                }
            }
            Message::QuickReuse(index) => {
                if let Some(entry) = self.quick.history.get(index)
                    && !self.quick.running
                {
                    self.quick.input = entry.code.clone();
                    return iced::widget::operation::focus(crate::view::quick_input_id());
                }
            }
            Message::QuickClear => {
                if !self.quick.running {
                    self.quick.history.clear();
                }
            }
            Message::TraceCopy => {
                if self.trace.is_empty() {
                    return Task::none();
                }
                self.notice = Some(Notice::info(t!("iz.kopyalandi")));
                return iced::clipboard::write(self.trace.to_text(t!("iz.adim"), t!("iz.satir")));
            }
            Message::AboutOpenLicenses => {
                if let Some(path) = crate::about::rust_licenses()
                    && let Err(error) = crate::about::open(path)
                {
                    self.notice = Some(Notice::error(t!(
                        "hakkinda.acilamadi",
                        hata = error.to_string()
                    )));
                }
            }
            Message::AboutCopyLink => {
                self.notice = Some(Notice::info(t!("hakkinda.kopyalandi")));
                return iced::clipboard::write(env!("CARGO_PKG_REPOSITORY").to_string());
            }
            Message::CodeImageSave => {
                let Some(snippet) = self.code_snippet() else {
                    return Task::none();
                };
                if !files::HAS_DIALOGS {
                    self.notice = Some(Notice::error(t!("dosya.pencere-yok")));
                    return Task::none();
                }
                let folder = self
                    .active_document()
                    .and_then(|doc| doc.path.as_ref())
                    .and_then(|p| p.parent().map(Path::to_path_buf))
                    .or_else(|| self.last_folder.clone());
                let name = snippet.file_name();
                self.code_image = Some(snippet);
                return Task::perform(
                    files::pick_export_path(
                        t!("kod-resmi.pencere-baslik"),
                        name,
                        folder,
                        t!("disa-aktar.png-dosyasi"),
                        "png",
                    ),
                    Message::CodeImagePath,
                );
            }
            Message::CodeImagePath(path) => {
                let snippet = self.code_image.take();
                if let (Some(path), Some(snippet)) = (path, snippet) {
                    return in_background(
                        "kodevi-kod-resmi",
                        move || {
                            crate::code_image::png(&snippet)
                                .and_then(|bytes| {
                                    kodevi_editor::file::save(&path, &bytes)
                                        .map_err(|e| e.to_string())
                                })
                                .map(|_| path)
                        },
                        Message::CodeImageSaved,
                    );
                }
            }
            Message::CodeImageSaved(result) => {
                self.notice = Some(match result {
                    Ok(path) => {
                        Notice::info(t!("kod-resmi.kaydedildi", ad = files::display_name(&path)))
                    }
                    Err(reason) => Notice::error(t!("kod-resmi.olmadi", neden = reason)),
                });
            }
            Message::CodeImageCopy => {
                let Some(snippet) = self.code_snippet() else {
                    return Task::none();
                };
                return in_background(
                    "kodevi-kod-kopyala",
                    move || {
                        let picture = crate::code_image::picture(&snippet)?;
                        let png = picture.png(false)?;
                        crate::clipboard::copy(&picture, &png)
                    },
                    Message::CodeImageCopied,
                );
            }
            Message::CodeImageCopied(result) => {
                self.notice = Some(match result {
                    Ok(()) => Notice::info(t!("kod-resmi.kopyalandi")),
                    Err(reason) => Notice::error(t!("disa-aktar.kopyalanamadi", neden = reason)),
                });
            }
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
                // On success this closes Kodevi and starts the new version;
                // unsaved work must be on disk before that.
                if let Some(session) = &self.recovery {
                    session.write_now();
                }
                if let Some(updater) = &self.updater
                    && updater.restart_and_apply().is_err()
                {
                    self.update_apply_failed = true;
                }
            }
            Message::CloseRequested(_) => {
                if !self.quitting && self.documents.iter().any(Document::is_modified) {
                    self.confirm = Some(Confirm::Quit);
                    return Task::none();
                }
                return self.quit();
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
                result.unwrap_or_else(|_| Err(crate::internal_problem())),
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
        if let Tab::Document(id) = self.tabs[index] {
            self.documents.retain(|d| d.id != id);
        }
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            self.tabs.push(Tab::Welcome);
        }
        if self.active_tab > index || self.active_tab >= self.tabs.len() {
            self.active_tab = self.active_tab.saturating_sub(1);
        }
    }

    /// Closes the window. A downloaded update is applied quietly once
    /// Kodevi has closed, so the next start is the new version. Velopack's
    /// own record is asked, not `self.update`: the download may have
    /// finished a moment before its result reached the UI.
    fn quit(&mut self) -> Task<Message> {
        // A second close request while closing (a double click on X) must
        // not apply the update twice.
        if self.quitting {
            return iced::exit();
        }
        self.quitting = true;
        self.sync_state();
        // Nothing unsaved is left that the student did not choose to drop.
        if let Some(session) = self.recovery.take() {
            session.finish();
        }
        self.recovery_sent.clear();
        if let Some(updater) = &self.updater
            && updater.pending().is_some()
        {
            let _ = updater.apply_after_exit();
        }
        iced::exit()
    }

    /// Closes a tab, first asking about unsaved changes.
    fn request_close(&mut self, index: usize) {
        if let Some(Tab::Document(id)) = self.tabs.get(index).copied()
            && self.document(id).is_some_and(Document::is_modified)
        {
            self.active_tab = index;
            self.confirm = Some(Confirm::CloseTab(id));
            return;
        }
        self.close_tab(index);
    }

    fn close_document(&mut self, id: u64) {
        if let Some(index) = self.tabs.iter().position(|t| *t == Tab::Document(id)) {
            self.close_tab(index);
        }
    }

    /// Opens a file from disk, or shows it if it is already open.
    fn open_path(&mut self, path: PathBuf) -> Task<Message> {
        if let Some(id) = self
            .documents
            .iter()
            .find(|d| d.path.as_ref() == Some(&path))
            .map(|d| d.id)
        {
            self.show_document(id);
            return Task::none();
        }
        if crate::package::is_package(&path) {
            return in_background(
                "kodevi-odev",
                move || crate::package::load(&path).map(|package| (path, Box::new(package))),
                Message::PackageLoaded,
            );
        }
        let key = path.clone();
        Task::perform(files::load(path), move |result| {
            Message::FileLoaded(key.clone(), result)
        })
    }

    fn file_loaded(&mut self, path: PathBuf, result: Result<Loaded, OpenError>) {
        let name = files::display_name(&path);
        let loaded = match result {
            Ok(loaded) => loaded,
            Err(OpenError::TooLarge { megabytes }) => {
                self.large_pending = Some((path, megabytes));
                self.confirm = Some(Confirm::OpenLarge);
                return;
            }
            Err(error) => {
                let text = match error {
                    OpenError::TooLarge { megabytes } | OpenError::Huge { megabytes } => {
                        t!("dosya.cok-buyuk", ad = name, mb = megabytes)
                    }
                    OpenError::NotText => t!("dosya.metin-degil", ad = name),
                    OpenError::Io(message) => t!("dosya.acilamadi", ad = name, hata = message),
                };
                self.notice = Some(Notice::error(text));
                // A recent file that cannot be opened any more leaves the list.
                self.recent.retain(|p| *p != path);
                return;
            }
        };
        if let Some(doc) = self
            .documents
            .iter()
            .find(|d| d.path.as_ref() == Some(&path))
        {
            let id = doc.id;
            self.show_document(id);
            return;
        }
        self.last_folder = path.parent().map(PathBuf::from);
        self.remember(&path);
        let decoded = loaded.decoded;
        let id = self.add_document(name.clone(), &decoded.text);
        if let Some(doc) = self.document_mut(id) {
            doc.path = Some(loaded.path);
            doc.encoding = decoded.encoding;
            doc.line_ending = decoded
                .line_ending
                .unwrap_or(kodevi_editor::encoding::LineEnding::native());
            doc.stamp = Some(loaded.stamp);
            if decoded.mixed_line_endings {
                let kind = doc.line_ending.label();
                self.notice = Some(Notice::info(t!(
                    "dosya.karisik-satir-sonu",
                    ad = name,
                    tur = kind
                )));
            }
        }
    }

    /// Saves a document; asks where first when it has no file yet or when
    /// `ask` is set (Farklı kaydet).
    fn save(&mut self, id: u64, ask: bool) -> Task<Message> {
        let folder = self.last_folder.clone();
        let Some(doc) = self.document_mut(id) else {
            return Task::none();
        };
        match (&doc.path, ask) {
            (Some(path), false) => {
                let path = path.clone();
                let (text, mark) = doc.editor.begin_save();
                Task::perform(
                    files::save(path, text, doc.encoding, doc.line_ending),
                    move |result| Message::Saved(id, mark, result),
                )
            }
            _ => {
                if !files::HAS_DIALOGS {
                    self.notice = Some(Notice::error(t!("dosya.pencere-yok")));
                    return Task::none();
                }
                let mut name = doc.name.clone();
                if !name.contains('.') {
                    name.push_str(".py");
                }
                let folder = doc
                    .path
                    .as_ref()
                    .and_then(|p| p.parent().map(PathBuf::from))
                    .or(folder);
                Task::perform(files::pick_save_path(name, folder), move |path| {
                    Message::SavePathPicked(id, path)
                })
            }
        }
    }

    fn saved(&mut self, id: u64, mark: u64, result: Result<Saved, String>) -> Task<Message> {
        let Some(doc) = self.document_mut(id) else {
            return Task::none();
        };
        match result {
            Ok(saved) => {
                doc.editor.finish_save(mark);
                doc.stamp = Some(saved.stamp);
                doc.encoding = saved.encoding;
                let name = doc.name.clone();
                self.last_folder = saved.path.parent().map(PathBuf::from);
                self.remember(&saved.path);
                if saved.switched_to_utf8 {
                    self.notice = Some(Notice::info(t!("dosya.utf8-kaydedildi", ad = name)));
                }
                if self.close_after_save == Some(id) {
                    self.close_after_save = None;
                    self.close_document(id);
                }
                let mut tasks = Vec::new();
                if self.run_after_save == Some(id) {
                    self.run_after_save = None;
                    tasks.push(self.start_run(id, saved.path.clone()));
                }
                // A new file saved into the open folder shows up in it.
                if let (Some(tree), Some(parent)) = (&self.tree, saved.path.parent())
                    && tree.expanded.contains(parent)
                {
                    tasks.push(list_dirs(vec![parent.to_path_buf()]));
                }
                return Task::batch(tasks);
            }
            Err(message) => {
                let name = doc.name.clone();
                self.close_after_save = None;
                self.run_after_save = None;
                self.notice = Some(Notice::error(t!(
                    "dosya.kaydedilemedi",
                    ad = name,
                    hata = message
                )));
            }
        }
        Task::none()
    }

    /// Çalıştır: runs the file in front. A file with unsaved changes is
    /// saved first; a file that was never saved (a new file, an example)
    /// runs from a copy in Kodevi's data folder.
    fn run_active(&mut self) -> Task<Message> {
        self.risk_tip = None;
        let Some(doc) = self.active_document() else {
            return Task::none();
        };
        let id = doc.id;
        if self.risk_tips && !self.risk_ok.contains(&id) {
            let source = doc.editor.rope().to_string();
            if let Some(risk) = kodevi_python::risky::find(&source).into_iter().next() {
                self.risk_tip = Some(RiskTip { doc: id, risk });
                self.bottom_open = true;
                self.bottom_tab = BottomTab::Cikti;
                return Task::none();
            }
        }
        if let Some(path) = doc.path.clone() {
            if doc.is_modified() {
                self.run_after_save = Some(id);
                return self.save(id, false);
            }
            return self.start_run(id, path);
        }
        let name = if doc.name.ends_with(".py") {
            doc.name.clone()
        } else {
            format!("{}.py", doc.name)
        };
        let text = doc.editor.rope().to_string();
        let folder = self.run_folder().join("kopya");
        let path = folder.join(name);
        match std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&path, text)) {
            Ok(()) => self.start_run(id, path),
            Err(e) => {
                self.cannot_run(t!("calistir.baslamadi", hata = e).to_string());
                Task::none()
            }
        }
    }

    /// Explains a crash and opens its card over the failing line.
    fn crashed(&mut self, error: &kodevi_runner::PythonError) {
        let Some(target) = self.run_target.clone() else {
            return;
        };
        // The student's files: the open folder when the program is in it,
        // else the program's own folder.
        let folder = match &self.tree {
            Some(tree) if target.file.starts_with(&tree.root) => Some(tree.root.clone()),
            _ => target.file.parent().map(PathBuf::from),
        };
        let source = std::fs::read_to_string(&target.file).ok();
        let mut card = kodevi_errors::explain(error, folder.as_deref(), source.as_deref());
        // A syntax error has no frame, so the card does not know the file's
        // name: it is the file that ran.
        if card.file.is_empty()
            && let Some(doc) = self.document(target.doc)
        {
            card.file.clone_from(&doc.name);
        }
        let failing = PathBuf::from(&card.file_path);
        let doc = if card.file_path.is_empty() || failing == target.file {
            self.document(target.doc).map(|d| (d.id, target.revision))
        } else {
            self.documents
                .iter()
                .find(|d| d.path.as_deref() == Some(failing.as_path()))
                .map(|d| (d.id, d.editor.revision()))
        };
        // The fix is made from the text in the editor, if it is still the
        // text that ran.
        let fix = doc.and_then(|(id, revision)| {
            let d = self.document(id)?;
            (d.editor.revision() == revision)
                .then(|| kodevi_errors::fix(&card, &d.editor.rope().to_string()))
                .flatten()
        });
        let first = self.seen_errors.insert(card.rule.clone());
        crate::notebook::record(
            &mut self.notebook,
            &card.rule,
            crate::notebook::Day::today(),
        );
        let last_working = self.last_working(target.doc).is_some();
        self.crash = Some(Crash {
            card,
            doc,
            open: doc.is_some(),
            raw: false,
            fix,
            fix_open: false,
            first,
            last_working,
        });
        let _ = self.crash_go_to_line(false);
    }

    /// Keeps the text of a saved file about to run as its newest version.
    /// Copies of unsaved files (examples, new files) are not kept.
    fn record_version(&self, doc: u64, file: &Path) -> Option<u64> {
        let root = self.data_root.as_ref()?;
        let doc = self.document(doc)?;
        if doc.path.as_deref() != Some(file) {
            return None;
        }
        crate::versions::record(root, file, &doc.editor.rope().to_string()).ok()
    }

    /// The run ended without an error: its version is one that worked.
    fn mark_version_worked(&self) {
        if let (Some(root), Some(target)) = (&self.data_root, &self.run_target)
            && let Some(no) = target.version
        {
            let _ = crate::versions::mark_worked(root, &target.file, no);
        }
    }

    /// The newest version of a saved document that ran without an error and
    /// differs from its text now.
    fn last_working(&self, doc: u64) -> Option<crate::versions::Version> {
        let root = self.data_root.as_ref()?;
        let doc = self.document(doc)?;
        let path = doc.path.as_ref()?;
        crate::versions::last_working(root, path, &doc.editor.rope().to_string())
    }

    /// "Son çalışan sürüme dön": asks with a preview of the change, or says
    /// there is nothing to go back to.
    fn preview_last_working(&mut self) {
        let Some(id) = self.active_document().map(|d| d.id) else {
            return;
        };
        match self.last_working(id) {
            Some(version) => self.offer_version(id, version),
            None => {
                self.notice = Some(Notice::info(t!("surum.yok")));
            }
        }
    }

    /// Opens [`Confirm::LastWorking`] for `version` of document `id`.
    pub(crate) fn offer_version(&mut self, id: u64, version: crate::versions::Version) {
        let Some(doc) = self.document(id) else {
            return;
        };
        let (lines, changed) =
            crate::versions::changes(&doc.editor.rope().to_string(), &version.text);
        self.restore = Some(Restore {
            doc: id,
            revision: doc.editor.revision(),
            version,
            lines,
            changed,
        });
        self.confirm = Some(Confirm::LastWorking);
    }

    /// The preview's Uygula: the whole text becomes that version, as one
    /// undo step, if the text did not change meanwhile.
    fn apply_last_working(&mut self) -> Task<Message> {
        if self.confirm == Some(Confirm::LastWorking) {
            self.confirm = None;
        }
        let Some(restore) = self.restore.take() else {
            return Task::none();
        };
        let Some(doc) = self.document_mut(restore.doc) else {
            return Task::none();
        };
        if doc.editor.revision() != restore.revision {
            return Task::none();
        }
        doc.editor.replace_all_text(&restore.version.text);
        if let Some(crash) = &mut self.crash {
            crash.open = false;
            crash.fix_open = false;
        }
        self.notice = Some(Notice::info(t!("surum.donuldu")));
        crate::code_view::focus_editor()
    }

    /// Whether the crash has a "Düzelt" fix that still fits: its file is
    /// open and unchanged since the program ran. After any edit the line
    /// numbers may have moved, so the fix is no longer offered.
    pub(crate) fn crash_fix_ready(&self) -> bool {
        let Some(crash) = self.crash.as_ref() else {
            return false;
        };
        let (Some((id, revision)), Some(_)) = (crash.doc, crash.fix.as_ref()) else {
            return false;
        };
        self.document(id)
            .is_some_and(|d| d.editor.revision() == revision)
    }

    /// "Düzelt" → Uygula: replaces the failing line with the fix as one
    /// undo step, if the line is still as it was.
    fn apply_crash_fix(&mut self) -> Task<Message> {
        if !self.crash_fix_ready() {
            if let Some(crash) = &mut self.crash {
                crash.fix_open = false;
            }
            self.notice = Some(Notice::info(t!("hata-karti.duzeltme-eski")));
            return Task::none();
        }
        let Some(crash) = self.crash.as_ref() else {
            return Task::none();
        };
        let (Some((id, revision)), Some(fix)) = (crash.doc, crash.fix.clone()) else {
            return Task::none();
        };
        let Some(doc) = self.document_mut(id) else {
            return Task::none();
        };
        let line = fix.line as usize - 1;
        let editor = &mut doc.editor;
        if editor.revision() != revision
            || line >= editor.len_lines()
            || editor.line_string(line).trim_end_matches(['\r', '\n']) != fix.before
        {
            return Task::none();
        }
        let start = editor.line_start(line);
        let end = start + fix.before.chars().count();
        let cursor = start + fix.after.chars().count();
        editor.replace_text(start..end, &fix.after, cursor);
        if let Some(crash) = &mut self.crash {
            crash.open = false;
            crash.fix_open = false;
        }
        self.notice = Some(Notice::info(t!("hata-karti.duzeltildi", satir = fix.line)));
        crate::code_view::focus_editor()
    }

    /// The crash's document and failing range (character positions), while
    /// the text is still as it was when the program ran.
    pub(crate) fn crash_range(&self, doc: &Document) -> Option<std::ops::Range<usize>> {
        let crash = self.crash.as_ref()?;
        let (id, revision) = crash.doc?;
        if id != doc.id || doc.editor.revision() != revision || crash.card.line == 0 {
            return None;
        }
        let editor = &doc.editor;
        let line = usize::try_from(crash.card.line).ok()?.checked_sub(1)?;
        if line >= editor.len_lines() {
            return None;
        }
        let (start, end) = (editor.line_start(line), editor.line_end(line));
        let column = |c: u32| {
            usize::try_from(c)
                .ok()
                .and_then(|c| c.checked_sub(1))
                .map(|c| (start + c).min(end))
        };
        match (column(crash.card.column), column(crash.card.end_column)) {
            (Some(a), Some(b)) if a < b => Some(a..b),
            _ => {
                // The whole line, without its indentation.
                let text = editor.line_string(line);
                let indent = text.chars().take_while(|c| c.is_whitespace()).count();
                (start + indent < end).then_some(start + indent..end)
            }
        }
    }

    /// Shows the crash's line in its document; `cursor` also moves the
    /// cursor there and focuses the editor.
    fn crash_go_to_line(&mut self, cursor: bool) -> Task<Message> {
        let Some((id, _)) = self.crash.as_ref().and_then(|c| c.doc) else {
            return Task::none();
        };
        let Some(index) = self.tabs.iter().position(|t| *t == Tab::Document(id)) else {
            return Task::none();
        };
        self.active_tab = index;
        let range = self.document(id).and_then(|doc| self.crash_range(doc));
        let line: usize = self.crash.as_ref().map_or(0, |c| c.card.line as usize);
        let size = self.code_size;
        let Some(doc) = self.document_mut(id) else {
            return Task::none();
        };
        match range {
            Some(range) if cursor => doc.editor.set_cursor(range.start),
            _ if cursor => doc.editor.go_to_line(line.saturating_sub(1)),
            _ => {}
        }
        doc.show_line(line.saturating_sub(1), CodeMetrics::new(size));
        if cursor {
            crate::code_view::focus_editor()
        } else {
            Task::none()
        }
    }

    /// Starts Velopack's uninstaller and closes Kodevi; it was asked first
    /// ([`Confirm::Uninstall`]).
    fn uninstall(&mut self) -> Task<Message> {
        match kodevi_update::uninstall() {
            Ok(()) => {
                self.running = None;
                iced::exit()
            }
            Err(error) => {
                self.notice = Some(Notice::error(crate::uninstall::problem(&error)));
                Task::none()
            }
        }
    }

    /// Where the wrapper script and copies of unsaved files go.
    /// Without a data folder (development, tests) each Kodevi gets its own
    /// folder, so two of them never run each other's copies.
    fn run_folder(&self) -> PathBuf {
        match &self.data_root {
            Some(root) => root.join("calistir"),
            None => std::env::temp_dir().join("kodevi").join(format!(
                "calistir-{}-{}",
                std::process::id(),
                self.instance
            )),
        }
    }

    fn cannot_run(&mut self, problem: String) {
        self.output = crate::run::Output::default();
        self.output.problem = Some(problem);
        self.bottom_open = true;
        self.bottom_tab = BottomTab::Cikti;
    }

    /// Starts `file`, stopping a run that is still going.
    fn start_run(&mut self, doc: u64, file: PathBuf) -> Task<Message> {
        self.running = None;
        self.crash = None;
        self.trace.clear();
        let version = self.record_version(doc, &file);
        self.run_target = Some(RunTarget {
            doc,
            file: file.clone(),
            revision: self.document(doc).map_or(0, |d| d.editor.revision()),
            version,
        });
        self.run_generation += 1;
        let generation = self.run_generation;
        let app_folder = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from));
        let Some(python) = kodevi_runner::find_python(app_folder.as_deref()) else {
            self.cannot_run(t!("calistir.python-yok").to_string());
            return Task::none();
        };
        let wrapper = match kodevi_runner::write_wrapper(&self.run_folder()) {
            Ok(wrapper) => wrapper,
            Err(e) => {
                self.cannot_run(t!("calistir.baslamadi", hata = e).to_string());
                return Task::none();
            }
        };
        let spec = kodevi_runner::Spec {
            python: python.path,
            wrapper,
            file,
            memory_limit: kodevi_runner::MEMORY_LIMIT,
            busy_after: kodevi_runner::BUSY_AFTER,
            step: self.stepping,
            check: false,
        };
        match kodevi_runner::Run::start(&spec) {
            Ok((run, events)) => {
                self.output.start();
                self.bottom_open = true;
                self.bottom_tab = BottomTab::Cikti;
                self.running = Some(ActiveRun { run });
                Task::run(events, move |event| Message::RunEvent(generation, event))
            }
            Err(e) => {
                self.cannot_run(t!("calistir.baslamadi", hata = e).to_string());
                Task::none()
            }
        }
    }

    /// A program run step by step is stopped at a line, waiting for F10.
    pub(crate) fn step_waiting(&self) -> bool {
        self.running.is_some() && self.step.as_ref().is_some_and(|s| s.waiting)
    }

    /// The program stopped before a line: light its symbol and show it.
    fn stepped(&mut self, step: kodevi_runner::Step) -> Task<Message> {
        let Some(target) = self.run_target.clone() else {
            return Task::none();
        };
        let line = (step.line as usize).saturating_sub(1);
        // A line with no symbol of its own (a `def`, `import`, `global`) is
        // gone over: the student would see a step with nothing lit.
        let symbol = self.document(target.doc).map(|doc| {
            doc.flow
                .chart
                .as_ref()
                .is_none_or(|chart| chart.node_at_line(line).is_some())
        });
        if symbol == Some(false)
            && let Some(active) = &mut self.running
            && active.run.step().is_ok()
        {
            return Task::none();
        }
        let count = self.step.as_ref().map_or(0, |s| s.count) + 1;
        if count == 1 {
            self.trace.clear();
        }
        self.trace
            .push(count, line, &step.function, &step.variables);
        self.step = Some(StepView {
            doc: target.doc,
            line,
            function: step.function,
            variables: step.variables,
            count,
            waiting: true,
            finished: false,
        });
        self.output.long_running = false;
        if self.active_document().map(|d| d.id) != Some(target.doc) {
            return Task::none();
        }
        match self.mode {
            Mode::Akis => {
                let found = self.document(target.doc).and_then(|doc| {
                    let chart = doc.flow.chart.as_ref()?;
                    chart.node_at_line(line)
                });
                if let Some((diagram, node)) = found
                    && let Some(doc) = self.document_mut(target.doc)
                {
                    if doc.flow.diagram != diagram {
                        doc.flow.diagram = diagram;
                        doc.flow.view = None;
                    }
                    doc.flow.reveal(node);
                }
            }
            Mode::Kod => {
                // No side card in Kod: the variables go to their tab,
                // unless the student is watching İz tablosu.
                self.bottom_open = true;
                if self.bottom_tab != BottomTab::IzTablosu {
                    self.bottom_tab = BottomTab::Degiskenler;
                }
                let size = self.code_size;
                if let Some(doc) = self.document_mut(target.doc) {
                    doc.editor.go_to_line(line);
                    doc.reveal_cursor(CodeMetrics::new(size));
                }
            }
        }
        Task::none()
    }

    fn run_event(&mut self, generation: u64, event: kodevi_runner::Event) -> Task<Message> {
        use crate::run::{Kind, Status};
        use kodevi_runner::Event;
        if generation != self.run_generation {
            return Task::none();
        }
        match event {
            Event::Output(text) => self.output.push(Kind::Out, &text),
            Event::Stderr(text) => self.output.push(Kind::Err, &text),
            Event::WaitingForInput => {
                self.output.waiting = true;
                // The answer is typed under the output.
                self.bottom_open = true;
                self.bottom_tab = BottomTab::Cikti;
                return iced::widget::operation::focus(crate::view::output_input_id());
            }
            Event::Error(error) => {
                if !self.output.current.pieces.is_empty() {
                    self.output.push(Kind::Err, "\n");
                }
                self.output.push(Kind::Err, &error.text);
                self.crashed(&error);
                self.output.error = Some(error);
            }
            Event::LongRunning => self.output.long_running = !self.output.waiting,
            Event::Step(step) => return self.stepped(step),
            Event::Exited(exit) => {
                self.running = None;
                self.stepping = false;
                // A program run step by step that ended normally lights
                // Bitir; stopped or crashed, the card goes away.
                let finished = exit.code == Some(0)
                    && !exit.stopped
                    && !exit.memory_limit
                    && self.output.error.is_none();
                match &mut self.step {
                    Some(step) if finished => {
                        step.finished = true;
                        step.waiting = false;
                        step.variables.clear();
                    }
                    _ => self.step = None,
                }
                self.output.waiting = false;
                self.output.long_running = false;
                self.output.status = if exit.memory_limit {
                    if !self.output.current.pieces.is_empty() {
                        self.output.push(Kind::Err, "\n");
                    }
                    self.output.push(Kind::Err, t!("calistir.bellek-aciklama"));
                    Status::OutOfMemory
                } else if exit.stopped {
                    Status::Stopped
                } else if exit.code == Some(0) && self.output.error.is_none() {
                    self.mark_version_worked();
                    Status::Finished(exit.elapsed)
                } else {
                    Status::Failed(exit.elapsed)
                };
            }
        }
        Task::none()
    }

    /// Shows `root` in the file panel, replacing the folder open before.
    fn open_folder(&mut self, root: PathBuf) -> Task<Message> {
        self.last_folder = Some(root.clone());
        let tree = Tree::new(root);
        let task = list_dirs(tree.to_list());
        self.tree = Some(tree);
        task
    }

    fn dir_listed(&mut self, dir: PathBuf, listing: Option<Listing>) {
        let Some(tree) = &mut self.tree else {
            return;
        };
        // A late answer for a folder closed meanwhile is dropped.
        if !tree.expanded.contains(&dir) {
            return;
        }
        match listing {
            Some(listing) => {
                tree.listings.insert(dir, listing);
            }
            None if dir == tree.root => {
                let name = tree.name();
                self.tree = None;
                self.notice = Some(Notice::error(t!("dosyalar.klasor-okunamadi", ad = name)));
            }
            // A subfolder that was deleted or cannot be read closes.
            None => {
                tree.expanded.remove(&dir);
                tree.listings.remove(&dir);
            }
        }
    }

    /// Reads the open folders again, for files added or removed outside.
    fn relist_tree(&self) -> Task<Message> {
        match &self.tree {
            Some(tree) => list_dirs(tree.to_list()),
            None => Task::none(),
        }
    }

    /// Starts a background look at the open files on disk.
    fn check_disk(&self) -> Task<Message> {
        let files: Vec<_> = self
            .documents
            .iter()
            .filter_map(|d| Some((d.id, d.path.clone()?, d.stamp?)))
            .collect();
        if files.is_empty() {
            return Task::none();
        }
        Task::perform(files::check_disk(files), Message::DiskChecked)
    }

    fn disk_checked(&mut self, changes: Vec<(u64, DiskChange)>) {
        for (id, change) in changes {
            let Some(doc) = self.document_mut(id) else {
                continue;
            };
            match change {
                DiskChange::Changed(loaded) => {
                    // Kodevi's own save may have finished meanwhile.
                    if doc.stamp == Some(loaded.stamp) {
                        continue;
                    }
                    if doc.editor.rope() == loaded.decoded.text.as_str() {
                        doc.stamp = Some(loaded.stamp);
                    } else if doc.is_modified() {
                        if !self.disk_pending.iter().any(|(p, _)| *p == id) {
                            self.disk_pending.push((id, loaded));
                        }
                    } else {
                        let name = doc.name.clone();
                        self.reload(id, loaded);
                        self.notice = Some(Notice::info(t!("disk.yeniden-yuklendi", ad = name)));
                    }
                }
                DiskChange::Deleted => {
                    if doc.stamp.is_none() {
                        continue;
                    }
                    // Unsaved now: closing asks, and saving writes it again.
                    doc.stamp = None;
                    doc.editor.mark_unsaved();
                    let name = doc.name.clone();
                    self.notice = Some(Notice::error(t!("disk.silindi", ad = name)));
                }
            }
        }
        self.ask_next_disk_change();
    }

    /// Answers the question about the first changed file, then asks about
    /// the next one.
    fn answer_disk_change(&mut self, reload: bool) {
        self.confirm = None;
        if !self.disk_pending.is_empty() {
            let (id, loaded) = self.disk_pending.remove(0);
            if reload {
                self.reload(id, loaded);
            } else if let Some(doc) = self.document_mut(id) {
                // The new stamp stops the same change from being asked about
                // again; the next save writes the student's text.
                doc.stamp = Some(loaded.stamp);
            }
        }
        self.ask_next_disk_change();
    }

    fn ask_next_disk_change(&mut self) {
        if self.confirm.is_none() && !self.disk_pending.is_empty() {
            let (id, _) = &self.disk_pending[0];
            self.show_document(*id);
            self.confirm = Some(Confirm::DiskChanged);
        }
    }

    /// Puts the disk's version of a file into its tab, as one edit that
    /// Ctrl+Z undoes.
    fn reload(&mut self, id: u64, loaded: Loaded) {
        let Some(doc) = self.document_mut(id) else {
            return;
        };
        doc.editor.replace_all_text(&loaded.decoded.text);
        doc.editor.mark_saved();
        doc.encoding = loaded.decoded.encoding;
        if let Some(ending) = loaded.decoded.line_ending {
            doc.line_ending = ending;
        }
        doc.stamp = Some(loaded.stamp);
        doc.refresh();
    }

    /// Puts a file first in the recent list.
    fn remember(&mut self, path: &std::path::Path) {
        let mut session = Session {
            son: std::mem::take(&mut self.recent),
            ..Session::default()
        };
        session.remember(path);
        self.recent = session.son;
    }

    /// The code for a picture: the selected lines, or the whole file. Says
    /// so and gives nothing when it is too long for one picture.
    fn code_snippet(&mut self) -> Option<crate::code_image::Snippet> {
        let doc = self.active_document()?;
        let snippet = crate::code_image::Snippet::from_editor(&doc.name, &doc.editor);
        if snippet.line_count() > crate::code_image::MAX_LINES {
            self.notice = Some(Notice::error(t!(
                "kod-resmi.cok-uzun",
                sinir = crate::code_image::MAX_LINES
            )));
            return None;
        }
        Some(snippet)
    }

    /// The code size outside Sunum modu, which is the one kept in the
    /// settings.
    fn normal_code_size(&self) -> f32 {
        self.presenting.map_or(self.code_size, |p| p.code_size)
    }

    /// The settings as they should be on disk now. Values equal to the
    /// default are left out.
    fn settings(&self) -> Settings {
        let default = kodevi_editor::Config::default();
        let config = self.editor_config;
        let prefs = &self.export_prefs;
        let defaults = ExportPrefs::default();
        Settings {
            tema: self.theme_chosen.then(|| self.theme.key().to_string()),
            kod_boyutu: (self.normal_code_size() != style::metrics().code_font_size)
                .then_some(self.normal_code_size()),
            girinti: (config.indent != default.indent).then(|| match config.indent {
                kodevi_editor::Indent::Tab => "sekme".to_string(),
                kodevi_editor::Indent::Spaces(n) => n.to_string(),
            }),
            otomatik_kapat: (config.auto_close != default.auto_close).then_some(config.auto_close),
            riskli_kod_ipucu: (!self.risk_tips).then_some(false),
            gorunum: (self.mode != Mode::default()).then(|| self.mode.key().to_string()),
            akis_yazi: (self.words != Words::default())
                .then(|| crate::flow::words_key(self.words).to_string()),
            disa_aktar: (prefs.format != defaults.format)
                .then(|| crate::flow::format_key(prefs.format).to_string()),
            disa_aktar_baslik: (prefs.with_header != defaults.with_header)
                .then_some(prefs.with_header),
            png_boyutu: (prefs.png.size != defaults.png.size)
                .then(|| prefs.png.size.key().to_string()),
            png_saydam: prefs.png.transparent.then_some(true),
            gorulen_hatalar: self.seen_errors.clone(),
            hata_defteri: self.notebook.clone(),
            alistirmalar_cozulen: self.solved.clone(),
            tanitim: self.tour_seen.then_some(true),
            onizleme: (!self.preview).then_some(false),
        }
    }

    fn apply_editor_config(&mut self) {
        for doc in &mut self.documents {
            doc.editor.config = self.editor_config;
        }
    }

    /// The open files and the recent list as they should be on disk now.
    fn session(&self) -> Session {
        let mut acik = Vec::new();
        let mut etkin = None;
        for (index, tab) in self.tabs.iter().enumerate() {
            if let Tab::Document(id) = tab
                && let Some(path) = self.document(*id).and_then(|d| d.path.clone())
            {
                if index == self.active_tab {
                    etkin = Some(acik.len());
                }
                acik.push(path);
            }
        }
        Session {
            acik,
            etkin,
            son: self.recent.clone(),
            klasor: self.tree.as_ref().map(|t| t.root.clone()),
        }
    }

    /// Writes the settings and session files when they changed. The writes
    /// happen on the recovery writer's thread.
    fn sync_state(&mut self) {
        let (Some(writer), Some(root)) = (&self.recovery, &self.data_root) else {
            return;
        };
        let settings = self.settings();
        if settings != self.settings_written {
            writer.write_file(state::settings_path(root), state::to_bytes(&settings));
            self.settings_written = settings;
        }
        if !self.session_loading {
            let session = self.session();
            if session != self.session_written {
                writer.write_file(state::session_path(root), state::to_bytes(&session));
                self.session_written = session;
            }
        }
    }

    /// Asks about copies an earlier Kodevi left behind.
    fn offer_recovery(&mut self, found: Found) {
        if !found.is_empty() {
            self.recovery_found = Some(found);
            self.confirm = Some(Confirm::Recover);
        }
    }

    /// Opens the recovered copies as unsaved files. The old copies are
    /// removed only after this window has written its own.
    fn restore_recovered(&mut self) {
        self.confirm = None;
        let Some(found) = self.recovery_found.take() else {
            return;
        };
        let count = found.files.len();
        for file in found.files {
            // The file may already be open again from the last session: its
            // tab gets the recovered text, as one step that Ctrl+Z undoes.
            let open = file.meta.path.as_ref().and_then(|path| {
                self.documents
                    .iter()
                    .find(|d| d.path.as_ref() == Some(path) && !d.is_modified())
                    .map(|d| d.id)
            });
            if let Some(id) = open {
                if let Some(doc) = self.document_mut(id) {
                    doc.editor.replace_all_text(&file.text);
                    doc.refresh();
                }
                self.show_document(id);
                continue;
            }
            let id = self.add_document(file.meta.name, &file.text);
            if let Some(doc) = self.document_mut(id) {
                doc.path = file.meta.path;
                doc.encoding = file.meta.encoding;
                doc.line_ending = file.meta.line_ending;
                doc.example = file.meta.example;
                doc.editor.mark_unsaved();
            }
        }
        self.sync_recovery();
        if let Some(session) = &self.recovery {
            session.remove_after_write(found.folders);
        }
        self.notice = Some(Notice::info(t!("kurtarma.geri-geldi", sayi = count)));
    }

    /// Hands the text of every changed file to the recovery writer, and
    /// tells it to drop the copies of files that are saved or closed.
    fn sync_recovery(&mut self) {
        let Some(session) = &self.recovery else {
            return;
        };
        for doc in &self.documents {
            if doc.is_modified() {
                let revision = doc.editor.revision();
                if self.recovery_sent.get(&doc.id) != Some(&revision) {
                    session.write(
                        doc.id,
                        doc.editor.rope().clone(),
                        recovery::Meta {
                            name: doc.name.clone(),
                            path: doc.path.clone(),
                            encoding: doc.encoding,
                            line_ending: doc.line_ending,
                            example: doc.example,
                        },
                    );
                    self.recovery_sent.insert(doc.id, revision);
                }
            } else if self.recovery_sent.remove(&doc.id).is_some() {
                session.forget(doc.id);
            }
        }
        let documents = &self.documents;
        self.recovery_sent.retain(|id, _| {
            let open = documents.iter().any(|d| d.id == *id);
            if !open {
                session.forget(*id);
            }
            open
        });
    }

    /// The file in front is an exercise being solved with the flowchart
    /// only, so Kod mode stays closed for it.
    pub(crate) fn drawing_locked(&self) -> bool {
        self.exercise.as_ref().is_some_and(|open| {
            open.drawing && self.active_document().is_some_and(|doc| doc.id == open.doc)
        })
    }

    /// Opens `id` in the Alıştırmalar panel with a new file beside it, or
    /// shows its file again if it is still open.
    fn open_exercise(&mut self, id: &str) {
        let Some(exercise) = crate::exercise::find(id) else {
            return;
        };
        self.panel = Some(Panel::Alistirmalar);
        self.exercise_list = false;
        if let Some(open) = &self.exercise
            && open.id == id
            && open.package.is_none()
            && self.document(open.doc).is_some()
        {
            let doc = open.doc;
            self.show_document(doc);
            return;
        }
        let doc = self.add_document(format!("{id}.py"), &exercise.starting_code());
        self.exercise_generation += 1;
        self.exercise = Some(crate::exercise::Open {
            id: id.to_string(),
            doc,
            hints: 0,
            checking: false,
            drawing: false,
            result: None,
            package: None,
        });
    }

    /// Opens a handed-out package in the Alıştırmalar panel with a new file
    /// beside it, or shows its file again if it is still open.
    fn open_package(&mut self, path: PathBuf, package: crate::package::Package) {
        self.panel = Some(Panel::Alistirmalar);
        self.exercise_list = false;
        if let Some(open) = &self.exercise
            && open.package.as_ref().is_some_and(|from| from.path == path)
            && self.document(open.doc).is_some()
        {
            let doc = open.doc;
            self.show_document(doc);
            return;
        }
        if let Some(folder) = path.parent() {
            self.last_folder = Some(folder.to_path_buf());
        }
        let id = package.exercise.id.clone();
        let doc = self.add_document(format!("{id}.py"), &package.starting_code());
        self.exercise_generation += 1;
        self.exercise = Some(crate::exercise::Open {
            id,
            doc,
            hints: 0,
            checking: false,
            drawing: false,
            result: None,
            package: Some(Box::new(crate::exercise::FromPackage {
                package,
                path,
                form: None,
            })),
        });
    }

    /// Checks one hand-in in the limited runner, off the UI thread. Code
    /// that deletes files or runs programs is not run.
    fn check_hand_in(&mut self, index: usize, all: bool) -> Task<Message> {
        use crate::teacher::{Outcome, Teacher};
        use iced::futures::channel::oneshot;
        let folder = self.run_folder();
        let app_folder = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from));
        let generation = self.teacher_generation;
        let Some(Teacher::HandIns(hand_ins)) = &mut self.teacher else {
            return Task::none();
        };
        if hand_ins.checking.is_some() {
            return Task::none();
        }
        let Some(item) = hand_ins.items.get(index) else {
            return Task::none();
        };
        let (Ok(package), Some(code)) = (&item.package, item.code()) else {
            return Task::none();
        };
        hand_ins.all = all;
        hand_ins.checking = Some(index);
        if !kodevi_python::risky::find(code).is_empty() {
            return Task::done(Message::TeacherChecked(generation, index, Outcome::Risky));
        }
        let exercise = package.exercise.clone();
        let extra = match &hand_ins.extra {
            Some(Ok(cases)) => cases.clone(),
            _ => Vec::new(),
        };
        let code = code.to_string();
        let (sender, receiver) = oneshot::channel();
        std::thread::spawn(move || {
            let run = (|| {
                let python = kodevi_runner::find_python(app_folder.as_deref())
                    .ok_or_else(|| t!("calistir.python-yok").to_string())?;
                let wrapper = kodevi_runner::write_wrapper(&folder)
                    .map_err(|e| t!("calistir.baslamadi", hata = e))?;
                // A fresh folder for every hand-in, so nothing one student's
                // program left behind (a file named like a module) can change
                // how the next one runs.
                let file = crate::teacher::fresh_folder(&folder.join("teslim"))
                    .and_then(|dir| {
                        let file = dir.join("cevap.py");
                        std::fs::write(&file, &code).map(|()| file)
                    })
                    .map_err(|e| t!("calistir.baslamadi", hata = e))?;
                crate::exercise::check_all(&exercise, &extra, &python.path, &wrapper, &file)
            })();
            let _ = sender.send(match run {
                Ok(tally) => Outcome::Done(tally),
                Err(why) => Outcome::Failed(why),
            });
        });
        Task::perform(
            async move {
                receiver
                    .await
                    .unwrap_or_else(|_| Outcome::Failed(t!("alistirma.durdu").to_string()))
            },
            move |outcome| Message::TeacherChecked(generation, index, outcome),
        )
    }

    /// Writes the hand-in file: the package with the student's code, their
    /// last Kontrol et and what they typed in the form.
    fn save_hand_in(&mut self, path: PathBuf) -> Task<Message> {
        let Some(open) = &self.exercise else {
            return Task::none();
        };
        let Some(from) = open.package.as_deref() else {
            return Task::none();
        };
        let Some(doc) = self.document(open.doc) else {
            return Task::none();
        };
        let code = doc.editor.rope().to_string();
        let summary = match &open.result {
            Some(Ok(report)) => Some(crate::package::Summary {
                gecen: report.passed,
                toplam: report.total,
                surum: env!("CARGO_PKG_VERSION").to_string(),
                tarih: crate::notebook::Day::today().key(),
            }),
            _ => None,
        };
        let student = from.form.clone().unwrap_or_default();
        let bytes = from.package.write_hand_in(&code, summary, &student);
        in_background(
            "kodevi-teslim",
            move || {
                kodevi_editor::file::save(&path, &bytes)
                    .map_err(|e| e.to_string())
                    .map(|_| path)
            },
            Message::PackageHandInSaved,
        )
    }

    /// Kontrol et: the exercise's file, saved to the run folder, against
    /// every case, off the UI thread.
    fn check_exercise(&mut self) -> Task<Message> {
        use iced::futures::channel::oneshot;
        let Some(open) = &self.exercise else {
            return Task::none();
        };
        let Some(exercise) = open.exercise().cloned() else {
            return Task::none();
        };
        let Some(doc) = self.document(open.doc) else {
            return Task::none();
        };
        if open.checking {
            return Task::none();
        }
        let id = doc.id;
        let source = doc.editor.rope().to_string();
        // The same İpucu as Çalıştır before code that touches files.
        if self.risk_tips
            && !self.risk_ok.contains(&id)
            && let Some(risk) = kodevi_python::risky::find(&source).into_iter().next()
        {
            self.show_document(id);
            self.risk_tip = Some(RiskTip { doc: id, risk });
            self.bottom_open = true;
            self.bottom_tab = BottomTab::Cikti;
            return Task::none();
        }
        let folder = self.run_folder();
        let app_folder = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from));
        let prepared = (|| {
            let python = kodevi_runner::find_python(app_folder.as_deref())
                .ok_or_else(|| t!("calistir.python-yok").to_string())?;
            let wrapper = kodevi_runner::write_wrapper(&folder)
                .map_err(|e| t!("calistir.baslamadi", hata = e))?;
            let file = folder.join("alistirma").join(format!("{}.py", exercise.id));
            std::fs::create_dir_all(folder.join("alistirma"))
                .and_then(|()| std::fs::write(&file, &source))
                .map_err(|e| t!("calistir.baslamadi", hata = e))?;
            Ok::<_, String>((python.path, wrapper, file))
        })();
        self.exercise_generation += 1;
        let generation = self.exercise_generation;
        let Some(open) = &mut self.exercise else {
            return Task::none();
        };
        open.result = None;
        let (python, wrapper, file) = match prepared {
            Ok(ready) => ready,
            Err(why) => {
                open.result = Some(Err(why));
                return Task::none();
            }
        };
        open.checking = true;
        let (sender, receiver) = oneshot::channel();
        std::thread::spawn(move || {
            let _ = sender.send(crate::exercise::check(&exercise, &python, &wrapper, &file));
        });
        Task::perform(
            async move {
                receiver
                    .await
                    .unwrap_or_else(|_| Err(t!("alistirma.durdu").to_string()))
            },
            move |result| Message::ExerciseChecked(generation, result),
        )
    }

    /// Hızlı dene: the line in the box, in the limited runner, off the UI
    /// thread. A line that touches files is not run.
    fn quick_run(&mut self) -> Task<Message> {
        use crate::quick::{Entry, Outcome};
        use iced::futures::channel::oneshot;
        let code = self.quick.input.trim().to_string();
        if self.quick.running || code.is_empty() || code.chars().count() > crate::quick::MAX_LINE {
            return Task::none();
        }
        if self.risk_tips && !kodevi_python::risky::find(&code).is_empty() {
            self.quick.input.clear();
            self.quick.push(Entry {
                code,
                outcome: Outcome::Risky,
            });
            return Task::none();
        }
        let folder = self.run_folder().join("hizli-dene");
        let app_folder = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from));
        let prepared = (|| {
            let python = kodevi_runner::find_python(app_folder.as_deref())
                .ok_or_else(|| t!("calistir.python-yok").to_string())?;
            std::fs::create_dir_all(&folder).map_err(|e| t!("calistir.baslamadi", hata = e))?;
            let wrapper = kodevi_runner::write_wrapper(&folder)
                .map_err(|e| t!("calistir.baslamadi", hata = e))?;
            Ok::<_, String>((python.path, wrapper, folder.join("satir.py")))
        })();
        let (python, wrapper, file) = match prepared {
            Ok(ready) => ready,
            Err(why) => {
                self.quick.input.clear();
                self.quick.push(Entry {
                    code,
                    outcome: Outcome::Failed(why),
                });
                return Task::none();
            }
        };
        self.quick.generation += 1;
        let generation = self.quick.generation;
        self.quick.running = true;
        self.quick.input.clear();
        let (sender, receiver) = oneshot::channel();
        let line = code.clone();
        std::thread::spawn(move || {
            let _ = sender.send(crate::quick::run(&line, &python, &wrapper, &file));
        });
        Task::perform(
            async move {
                receiver
                    .await
                    .unwrap_or_else(|_| Outcome::Failed(t!("hizli.durdu").to_string()))
            },
            move |outcome| Message::QuickDone(generation, code.clone(), outcome),
        )
    }

    fn add_document(&mut self, name: String, text: &str) -> u64 {
        let id = self.next_document;
        self.next_document += 1;
        let mut doc = Document::new(id, name, text);
        doc.editor.config = self.editor_config;
        self.documents.push(doc);
        self.tabs.push(Tab::Document(id));
        self.active_tab = self.tabs.len() - 1;
        id
    }

    fn show_document(&mut self, id: u64) {
        if let Some(index) = self.tabs.iter().position(|t| *t == Tab::Document(id)) {
            self.active_tab = index;
        }
    }

    pub(crate) fn document(&self, id: u64) -> Option<&Document> {
        self.documents.iter().find(|d| d.id == id)
    }

    fn document_mut(&mut self, id: u64) -> Option<&mut Document> {
        self.documents.iter_mut().find(|d| d.id == id)
    }

    fn active_document_mut(&mut self) -> Option<&mut Document> {
        match self.active() {
            Tab::Document(id) => self.document_mut(id),
            Tab::Welcome => None,
        }
    }

    fn open_find(&mut self, replace: bool, selected: Option<String>) -> Task<Message> {
        if self.active_document().is_none() {
            return Task::none();
        }
        let mut find = match self.bar.take() {
            Some(Bar::Find(find)) => find,
            _ => crate::find::FindBar::default(),
        };
        find.show_replace = replace;
        if let Some(text) = selected.filter(|t| !t.is_empty() && !t.contains('\n')) {
            find.query.text = text;
        }
        find.stale = true;
        self.bar = Some(Bar::Find(find));
        crate::find::focus_input()
    }

    /// Recomputes the matches when the query or the text changed.
    fn refresh_find(&mut self) {
        let Some(Bar::Find(find)) = &mut self.bar else {
            return;
        };
        let Some(doc) = (match self.tabs.get(self.active_tab) {
            Some(Tab::Document(id)) => self.documents.iter().find(|d| d.id == *id),
            _ => None,
        }) else {
            find.matches.clear();
            return;
        };
        let key = (doc.id, doc.editor.revision());
        if !find.stale && find.computed_for == Some(key) {
            return;
        }
        find.stale = false;
        find.computed_for = Some(key);
        match doc.editor.find(&find.query) {
            Ok(matches) => {
                find.matches = matches;
                find.invalid = false;
            }
            Err(_) => {
                find.matches.clear();
                find.invalid = true;
            }
        }
    }

    /// Selects the next (or previous) match after the cursor, wrapping around.
    fn find_step(&mut self, forward: bool) {
        self.refresh_find();
        let size = self.code_size;
        let Some(Bar::Find(find)) = &self.bar else {
            return;
        };
        let matches = find.matches.clone();
        let Some(doc) = self.active_document_mut() else {
            return;
        };
        if matches.is_empty() {
            return;
        }
        let primary = doc.editor.selections().primary();
        let target = if forward {
            matches
                .iter()
                .find(|m| m.start >= primary.end() && **m != primary.range())
                .or(matches.first())
        } else {
            matches
                .iter()
                .rev()
                .find(|m| m.end <= primary.start() && **m != primary.range())
                .or(matches.last())
        };
        if let Some(range) = target {
            doc.editor.select_range(range.clone());
            doc.reveal_cursor(CodeMetrics::new(size));
        }
    }

    fn replace_one(&mut self) {
        let Some(Bar::Find(find)) = &self.bar else {
            return;
        };
        let (query, replacement) = (find.query.clone(), find.replacement.clone());
        let matches = find.matches.clone();
        if let Some(doc) = self.active_document_mut() {
            let primary = doc.editor.selections().primary().range();
            if matches.contains(&primary) {
                doc.editor.replace_range(&query, primary, &replacement);
                doc.refresh();
            }
        }
        if let Some(Bar::Find(find)) = &mut self.bar {
            find.stale = true;
        }
        self.find_step(true);
    }

    fn replace_all(&mut self) {
        let Some(Bar::Find(find)) = &self.bar else {
            return;
        };
        let (query, replacement) = (find.query.clone(), find.replacement.clone());
        let mut replaced = 0;
        if let Some(doc) = self.active_document_mut()
            && let Ok(count) = doc.editor.replace_all(&query, &replacement)
        {
            doc.refresh();
            replaced = count;
        }
        if let Some(Bar::Find(find)) = &mut self.bar {
            find.stale = true;
            find.replaced = Some(replaced);
        }
    }

    /// The document in the active tab.
    pub(crate) fn active_document(&self) -> Option<&Document> {
        match self.active() {
            Tab::Document(id) => self.document(id),
            Tab::Welcome => None,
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
            Tab::Document(_) => match self.active_document() {
                Some(doc) => format!(
                    "{}{} — {}",
                    if doc.is_modified() { "● " } else { "" },
                    doc.name,
                    t!("uygulama.ad")
                ),
                None => t!("uygulama.ad").to_string(),
            },
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        crate::view::workbench(self)
    }

    /// Keyboard shortcuts. Keys are matched by their Latin letter, so they
    /// work the same on Turkish Q and Turkish F keyboards. No shortcut uses
    /// Ctrl+Alt, which is AltGr on Turkish keyboards.
    pub fn subscription(&self) -> Subscription<Message> {
        let palette_keys = if self.palette.is_some() {
            iced::event::listen_with(|event, _, _| match event {
                iced::Event::Keyboard(key) => palette_key(&key),
                _ => None,
            })
        } else {
            Subscription::none()
        };
        // Enter answers a question with its highlighted button, so every
        // question can be answered without the mouse (Esc is Vazgeç).
        let confirm_keys = if self.confirm.is_some() {
            iced::event::listen_with(|event, _, _| match event {
                iced::Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(key::Named::Enter),
                    modifiers,
                    ..
                }) if modifiers.is_empty() => Some(Message::ConfirmEnter),
                _ => None,
            })
        } else {
            Subscription::none()
        };
        Subscription::batch([
            palette_keys,
            confirm_keys,
            keyboard::listen().filter_map(shortcut),
            window::close_requests().map(Message::CloseRequested),
            iced::event::listen_with(|event, _, _| match event {
                iced::Event::Window(window::Event::FileDropped(path)) => {
                    Some(Message::FileDropped(path))
                }
                iced::Event::Window(window::Event::Focused) => Some(Message::WindowFocused),
                iced::Event::Keyboard(key) => escape(&key),
                _ => None,
            }),
        ])
    }
}

/// Up and down move through the command palette's list while it is open,
/// even though its text field has the keyboard.
pub(crate) fn palette_key(event: &keyboard::Event) -> Option<Message> {
    match event {
        keyboard::Event::KeyPressed {
            key: Key::Named(key::Named::ArrowUp),
            ..
        } => Some(Message::PaletteMove(-1)),
        keyboard::Event::KeyPressed {
            key: Key::Named(key::Named::ArrowDown),
            ..
        } => Some(Message::PaletteMove(1)),
        _ => None,
    }
}

/// Esc closes the question box or the find bar even when a text field or
/// the editor used the key, so this one looks at every key press.
pub(crate) fn escape(event: &keyboard::Event) -> Option<Message> {
    match event {
        keyboard::Event::KeyPressed {
            key: Key::Named(key::Named::Escape),
            modifiers,
            ..
        } if modifiers.is_empty() => Some(Message::Escape),
        _ => None,
    }
}

pub(crate) fn shortcut(event: keyboard::Event) -> Option<Message> {
    let keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    if key == Key::Named(key::Named::F1) {
        return Some(Message::PaletteOpen);
    }
    if key == Key::Named(key::Named::F11) && modifiers.is_empty() {
        return Some(Message::TogglePresentation);
    }
    if key == Key::Named(key::Named::F10) && modifiers.is_empty() {
        return Some(Message::Step);
    }
    if key == Key::Named(key::Named::F5) {
        return Some(if modifiers.shift() {
            Message::Stop
        } else {
            Message::Run
        });
    }
    if key == Key::Named(key::Named::F3) {
        return Some(if modifiers.shift() {
            Message::FindPrevious
        } else {
            Message::FindNext
        });
    }
    if key == Key::Named(key::Named::Tab) && !modifiers.command() && !modifiers.alt() {
        // Tab moves between the text fields of a form (the flowchart's
        // symbol and picture forms); the code editor keeps its own Tab.
        return Some(if modifiers.shift() {
            Message::FocusPrevious
        } else {
            Message::FocusNext
        });
    }
    if modifiers.is_empty() {
        // Only keys no widget used get here: in the flowchart they move
        // between symbols and delete the picked one.
        return match key {
            Key::Named(key::Named::ArrowUp) => Some(Message::Flow(FlowMessage::Move(-1))),
            Key::Named(key::Named::ArrowDown) => Some(Message::Flow(FlowMessage::Move(1))),
            Key::Named(key::Named::Delete) => Some(Message::Flow(FlowMessage::Delete)),
            _ => None,
        };
    }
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
    if modifiers.shift() && latin == Some('s') {
        return Some(Message::SaveAs);
    }
    if modifiers.shift() && latin == Some('p') {
        return Some(Message::PaletteOpen);
    }
    if modifiers.shift() && latin == Some('o') {
        return Some(Message::OpenFolder);
    }
    if modifiers.shift() && latin == Some('a') {
        return Some(Message::Flow(FlowMessage::ToggleMode));
    }
    if modifiers.shift() && latin == Some('z') {
        return Some(Message::Flow(FlowMessage::Redo));
    }
    if modifiers.shift() {
        let panel = match latin? {
            'e' => Panel::Dosyalar,
            'f' => Panel::Ara,
            'm' => Panel::Hatalar,
            'r' => Panel::Rehber,
            'l' => Panel::Alistirmalar,
            _ => return None,
        };
        return Some(Message::TogglePanel(panel));
    }
    match (latin, typed) {
        (Some('n'), _) => Some(Message::NewFile),
        (Some('o'), _) => Some(Message::OpenFile),
        (Some('f'), _) => Some(Message::FindOpen(false)),
        (Some('h'), _) => Some(Message::FindOpen(true)),
        (Some('g'), _) => Some(Message::GoToOpen),
        (Some('s'), _) => Some(Message::Save),
        (_, Some('+')) | (Some('='), _) => Some(Message::CodeSize(SizeChange::Larger)),
        (_, Some('-')) | (Some('-'), _) => Some(Message::CodeSize(SizeChange::Smaller)),
        (Some('0'), _) => Some(Message::CodeSize(SizeChange::Reset)),
        (Some(','), _) => Some(Message::TogglePanel(Panel::Ayarlar)),
        (Some('j'), _) => Some(Message::ToggleBottomPanel),
        (Some('z'), _) => Some(Message::Flow(FlowMessage::Undo)),
        (Some('y'), _) => Some(Message::Flow(FlowMessage::Redo)),
        (Some('w'), _) => Some(Message::CloseActiveTab),
        _ => None,
    }
}

impl Notice {
    pub fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: true,
        }
    }

    pub fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: false,
        }
    }
}

/// Applies one code-view action to a document and keeps the cursor in view.
fn apply_action(doc: &mut Document, action: Action, metrics: CodeMetrics) {
    let editor = &mut doc.editor;
    let mut reveal = true;
    match action {
        Action::Click {
            at,
            count,
            extend,
            add,
        } => match count {
            _ if add => editor.toggle_cursor(at),
            _ if extend => editor.extend_to(at),
            2 => editor.select_word_at(at),
            3 => {
                let line = editor.line_of(at);
                editor.select_line(line);
            }
            _ => editor.set_cursor(at),
        },
        Action::Drag(at) => editor.extend_to(at),
        Action::Scroll(by) => {
            doc.scroll += by;
            reveal = false;
        }
        Action::ScrollTo(fraction) => {
            let content =
                editor.len_lines() as f32 * metrics.line_height + doc.viewport.height / 2.0;
            doc.scroll.y = fraction * content;
            reveal = false;
        }
        Action::Resize(size) => doc.viewport = size,
        // Handled by the app before it gets here.
        Action::Hover(_) => reveal = false,
        Action::Type(text) => editor.insert_text(&text),
        Action::Paste(text) => editor.paste(&text),
        Action::Cut => {
            let _ = editor.cut();
        }
        Action::Command(command) => match command {
            Command::Move(motion, extend) => editor.move_cursors(motion, extend),
            Command::Newline => editor.newline(),
            Command::Backspace => editor.backspace(),
            Command::Delete => editor.delete_forward(),
            Command::DeleteWordBack => editor.delete_word_back(),
            Command::DeleteWordForward => editor.delete_word_forward(),
            Command::Tab => editor.tab(),
            Command::Dedent => editor.dedent_lines(),
            Command::SelectAll => editor.select_all(),
            Command::Undo => {
                editor.undo();
            }
            Command::Redo => {
                editor.redo();
            }
            Command::MoveLines(up) => editor.move_lines(up),
            Command::DuplicateLines(up) => editor.duplicate_lines(up),
            Command::DeleteLines => editor.delete_lines(),
            Command::ToggleComment => editor.toggle_comment(),
            Command::SelectNext => editor.select_next_occurrence(),
            Command::SingleCursor => {
                editor.collapse_to_primary();
            }
        },
    }
    doc.refresh();
    if reveal {
        doc.reveal_cursor(metrics);
    } else {
        doc.clamp_scroll(metrics);
    }
}

/// Reads these folders in the background, each answering on its own.
fn list_dirs(dirs: Vec<PathBuf>) -> Task<Message> {
    Task::batch(dirs.into_iter().map(|dir| {
        Task::perform(tree::list(dir), |(dir, listing)| {
            Message::DirListed(dir, listing)
        })
    }))
}

/// The flowchart mode (see [`crate::flow`]).
impl Kodevi {
    fn flow_update(&mut self, message: FlowMessage) -> Task<Message> {
        match message {
            FlowMessage::SetMode(mode) => return self.set_mode(mode),
            FlowMessage::ToggleMode => {
                // With no file open there is nothing to switch: the shortcut
                // starts a new flowchart, as the Hoş geldin card says.
                if self.active_document().is_none() {
                    return self.update_inner(Message::NewFileIn(Mode::Akis));
                }
                let mode = match self.mode {
                    Mode::Akis => Mode::Kod,
                    Mode::Kod => Mode::Akis,
                };
                return self.set_mode(mode);
            }
            FlowMessage::ShowDiagram(index) => {
                if let Some(doc) = self.active_document_mut() {
                    doc.flow.diagram = index;
                    doc.flow.view = None;
                }
                self.flow.pick = Pick::None;
                self.flow.form = None;
                self.flow.ask_delete = false;
            }
            FlowMessage::Click(node, slot) => {
                self.flow.ask_delete = false;
                self.flow.export = None;
                self.flow.template = None;
                let editable = self.active_document().is_some_and(|d| !d.flow.stale);
                match (node, slot) {
                    (_, Some(slot)) if editable => {
                        self.flow.pick = Pick::Slot(slot);
                        self.flow.form = None;
                    }
                    (Some(node), _) => self.pick_node(node),
                    _ => {
                        self.flow.pick = Pick::None;
                        self.flow.form = None;
                    }
                }
            }
            FlowMessage::Open(node) => {
                let target = self.active_document().and_then(|doc| {
                    let (diagram, _) = doc.flow.current()?;
                    let name = diagram.nodes.get(node)?.calls.as_ref()?;
                    doc.flow
                        .chart
                        .as_ref()?
                        .diagrams
                        .iter()
                        .position(|d| d.function.as_ref() == Some(name))
                });
                match target {
                    Some(index) => {
                        return self.flow_update(FlowMessage::ShowDiagram(index));
                    }
                    None => self.pick_node(node),
                }
            }
            FlowMessage::View(zoom, pan) => {
                if let Some(doc) = self.active_document_mut() {
                    doc.flow.view = Some((zoom, pan));
                }
            }
            FlowMessage::Resized(size) => {
                if let Some(doc) = self.active_document_mut() {
                    doc.flow.size = size;
                }
            }
            FlowMessage::ZoomIn | FlowMessage::ZoomOut => {
                let factor = if matches!(message, FlowMessage::ZoomIn) {
                    1.2
                } else {
                    1.0 / 1.2
                };
                if let Some(doc) = self.active_document_mut() {
                    let center =
                        iced::Point::new(doc.flow.size.width / 2.0, doc.flow.size.height / 2.0);
                    doc.flow.zoom_at(factor, center);
                }
            }
            FlowMessage::Fit => {
                if let Some(doc) = self.active_document_mut() {
                    doc.flow.view = None;
                }
            }
            FlowMessage::SetWords(words) => self.words = words,
            FlowMessage::Choose(kind) => {
                let editing = self.flow.form.as_ref().is_some_and(|f| f.editing);
                let mut form = Form::new(kind);
                if editing {
                    // "Python olarak düzenle": the symbol's code in one line.
                    form.editing = true;
                    form.line = self
                        .picked_node()
                        .map(|n| n.python.clone())
                        .unwrap_or_default();
                }
                self.flow.form = Some(form);
            }
            FlowMessage::SetLoop(kind) => {
                if let Some(form) = &mut self.flow.form {
                    form.loop_kind = kind;
                    form.error = None;
                }
            }
            FlowMessage::SetNumber(number) => {
                if let Some(form) = &mut self.flow.form {
                    form.number = number;
                }
            }
            FlowMessage::Edit(field, text) => {
                if let Some(form) = &mut self.flow.form {
                    *form.field_mut(field) = text;
                    form.error = None;
                }
            }
            FlowMessage::Apply => self.flow_apply(),
            FlowMessage::Template(index) => {
                if matches!(self.flow.pick, Pick::Slot(_)) {
                    self.flow.template = Some(index);
                }
            }
            FlowMessage::TemplateAdd => self.template_add(),
            FlowMessage::Delete => {
                if self.mode != Mode::Akis {
                    return Task::none();
                }
                let Some(node) = self.picked_node() else {
                    return Task::none();
                };
                let Some(target) = node.target.as_ref().filter(|t| !t.inline) else {
                    return Task::none();
                };
                if target.kind.is_compound() {
                    self.flow.ask_delete = true;
                } else {
                    self.flow_delete();
                }
            }
            FlowMessage::DeleteConfirmed => self.flow_delete(),
            FlowMessage::Cancel => {
                self.flow.ask_delete = false;
                if self.flow.export.take().is_some() || self.flow.template.take().is_some() {
                    return Task::none();
                }
                if matches!(self.flow.pick, Pick::Slot(_)) {
                    self.flow.pick = Pick::None;
                    self.flow.form = None;
                } else {
                    // Back to the symbol as it is.
                    self.flow.form = self.picked_form();
                }
            }
            FlowMessage::ShowInCode => return self.set_mode(Mode::Kod),
            FlowMessage::ShowLine(line) => {
                if let Some(doc) = self.active_document_mut() {
                    doc.editor.go_to_line(line);
                }
                return self.set_mode(Mode::Kod);
            }
            FlowMessage::ShowCrash => {
                self.mode = Mode::Kod;
                return self.update_inner(Message::CrashShow);
            }
            FlowMessage::Move(step) => {
                if self.mode != Mode::Akis {
                    return Task::none();
                }
                let next = self.active_document().and_then(|doc| {
                    let (diagram, layout) = doc.flow.current()?;
                    let mut order: Vec<_> = layout.boxes.iter().collect();
                    order.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
                    let current = match self.flow.pick {
                        Pick::Node(r) => r.find(diagram),
                        _ => None,
                    };
                    let at = current.and_then(|n| order.iter().position(|b| b.node == n));
                    let index = match at {
                        Some(i) => i.checked_add_signed(step)?,
                        None if step > 0 => 0,
                        None => order.len().checked_sub(1)?,
                    };
                    order.get(index).map(|b| b.node)
                });
                if let Some(node) = next {
                    self.pick_node(node);
                    if let Some(doc) = self.active_document_mut() {
                        doc.flow.reveal(node);
                    }
                }
            }
            FlowMessage::Undo | FlowMessage::Redo => {
                let undo = matches!(message, FlowMessage::Undo);
                if let Some(doc) = self.active_document_mut() {
                    if undo {
                        doc.editor.undo();
                    } else {
                        doc.editor.redo();
                    }
                    doc.refresh();
                }
            }
            FlowMessage::ExportOpen => {
                let title = self.active_document().and_then(|doc| {
                    let (diagram, _) = doc.flow.current()?;
                    Some(match diagram.function {
                        None => doc.name.clone(),
                        Some(_) => format!("{} · {}", doc.name, diagram.title),
                    })
                });
                let Some(title) = title else {
                    return Task::none();
                };
                let prefs = &self.export_prefs;
                self.flow.pick = Pick::None;
                self.flow.form = None;
                self.flow.ask_delete = false;
                self.flow.export = Some(ExportForm {
                    format: prefs.format,
                    with_header: prefs.with_header,
                    png: prefs.png,
                    header: crate::export::Header {
                        title,
                        name: prefs.name.clone(),
                        class: prefs.class.clone(),
                        number: prefs.number.clone(),
                        date: crate::export::today(),
                    },
                    busy: false,
                });
            }
            FlowMessage::ExportFormat(format) => {
                if let Some(form) = &mut self.flow.export {
                    form.format = format;
                    self.export_prefs.format = format;
                }
            }
            FlowMessage::ExportPngSize(size) => {
                if let Some(form) = &mut self.flow.export {
                    form.png.size = size;
                    self.export_prefs.png.size = size;
                }
            }
            FlowMessage::ExportTransparent(on) => {
                if let Some(form) = &mut self.flow.export {
                    form.png.transparent = on;
                    self.export_prefs.png.transparent = on;
                }
            }
            FlowMessage::ExportHeader(on) => {
                if let Some(form) = &mut self.flow.export {
                    form.with_header = on;
                    self.export_prefs.with_header = on;
                }
            }
            FlowMessage::ExportEdit(field, value) => {
                if let Some(form) = &mut self.flow.export {
                    *form.field_mut(field) = value.clone();
                    let prefs = &mut self.export_prefs;
                    match field {
                        ExportField::Name => prefs.name = value,
                        ExportField::Class => prefs.class = value,
                        ExportField::Number => prefs.number = value,
                        ExportField::Title | ExportField::Date => {}
                    }
                }
            }
            FlowMessage::ExportSave => {
                let Some(format) = self
                    .flow
                    .export
                    .as_ref()
                    .filter(|f| !f.busy)
                    .map(|f| f.format)
                else {
                    return Task::none();
                };
                let Some((name, folder)) = self.active_document().and_then(|doc| {
                    let (diagram, _) = doc.flow.current()?;
                    let name = export_name(&doc.name, diagram.function.as_deref(), format);
                    let folder = doc
                        .path
                        .as_ref()
                        .and_then(|p| p.parent().map(std::path::Path::to_path_buf));
                    Some((name, folder))
                }) else {
                    return Task::none();
                };
                if !files::HAS_DIALOGS {
                    self.notice = Some(Notice::error(t!("dosya.pencere-yok")));
                    return Task::none();
                }
                if let Some(form) = &mut self.flow.export {
                    form.busy = true;
                }
                let folder = folder.or_else(|| self.last_folder.clone());
                let (kind, extension) = match format {
                    crate::export::Format::Png => (t!("disa-aktar.png-dosyasi"), "png"),
                    crate::export::Format::Pdf => (t!("disa-aktar.pdf-dosyasi"), "pdf"),
                    crate::export::Format::Svg => (t!("disa-aktar.svg-dosyasi"), "svg"),
                };
                return Task::perform(
                    files::pick_export_path(
                        t!("disa-aktar.pencere-baslik"),
                        name,
                        folder,
                        kind,
                        extension,
                    ),
                    |path| Message::Flow(FlowMessage::ExportPath(path)),
                );
            }
            FlowMessage::ExportPath(None) => {
                if let Some(form) = &mut self.flow.export {
                    form.busy = false;
                }
            }
            FlowMessage::ExportPath(Some(path)) => {
                let Some(form) = self.flow.export.clone() else {
                    return Task::none();
                };
                let Some((diagram, layout)) = self
                    .active_document()
                    .and_then(|doc| doc.flow.current())
                    .map(|(d, l)| (d.clone(), l.clone()))
                else {
                    return Task::none();
                };
                return export_in_background(form, diagram, layout, path);
            }
            FlowMessage::ExportCopy => {
                let Some(form) = self.flow.export.clone().filter(|f| !f.busy) else {
                    return Task::none();
                };
                let Some((diagram, layout)) = self
                    .active_document()
                    .and_then(|doc| doc.flow.current())
                    .map(|(d, l)| (d.clone(), l.clone()))
                else {
                    return Task::none();
                };
                if let Some(form) = &mut self.flow.export {
                    form.busy = true;
                }
                return copy_in_background(form, diagram, layout);
            }
            FlowMessage::Copied(result) => {
                if let Some(form) = &mut self.flow.export {
                    form.busy = false;
                }
                self.notice = Some(match result {
                    Ok(()) => Notice::info(t!("disa-aktar.kopyalandi").to_string()),
                    Err(reason) => Notice::error(t!("disa-aktar.kopyalanamadi", neden = reason)),
                });
            }
            FlowMessage::Exported(result) => match result {
                Ok(path) => {
                    self.flow.export = None;
                    self.notice = Some(Notice::info(t!(
                        "disa-aktar.kaydedildi",
                        ad = files::display_name(&path)
                    )));
                }
                Err(reason) => {
                    if let Some(form) = &mut self.flow.export {
                        form.busy = false;
                    }
                    self.notice = Some(Notice::error(t!("disa-aktar.olmadi", neden = reason)));
                }
            },
        }
        Task::none()
    }

    /// Switches between the flowchart and the code, keeping the place: the
    /// picked symbol's line in the code, the cursor's symbol in the chart.
    fn set_mode(&mut self, mode: Mode) -> Task<Message> {
        if self.mode == mode {
            return Task::none();
        }
        if mode == Mode::Kod && self.drawing_locked() {
            self.notice = Some(Notice::info(t!("alistirma.kilitli")));
            return Task::none();
        }
        self.mode = mode;
        let size = self.code_size;
        match mode {
            Mode::Kod => {
                if let Some(doc) = self.active_document_mut() {
                    let line = doc.editor.line_of(doc.editor.selections().primary().head);
                    doc.show_line(line, CodeMetrics::new(size));
                }
                crate::code_view::focus_editor()
            }
            Mode::Akis => {
                self.bar = None;
                self.refresh_flow();
                let found = self.active_document().and_then(|doc| {
                    let chart = doc.flow.chart.as_ref().filter(|_| !doc.flow.stale)?;
                    let line = doc.editor.line_of(doc.editor.selections().primary().head);
                    chart.node_at_line(line)
                });
                if let Some((diagram, node)) = found {
                    if let Some(doc) = self.active_document_mut() {
                        doc.flow.diagram = diagram;
                    }
                    self.pick_node(node);
                    if let Some(doc) = self.active_document_mut() {
                        doc.flow.reveal(node);
                    }
                }
                Task::none()
            }
        }
    }

    /// Picks a symbol of the current diagram, opens its form and puts the
    /// code's cursor on its line.
    fn pick_node(&mut self, node: usize) {
        let Some(doc) = self.active_document_mut() else {
            return;
        };
        let Some((diagram, _)) = doc.flow.current() else {
            return;
        };
        let reference = NodeRef::of(diagram, node);
        let line = diagram.nodes[node].target.as_ref().map(|t| t.first);
        if let Some(line) = line {
            doc.editor.go_to_line(line);
        }
        self.flow.pick = Pick::Node(reference);
        self.flow.ask_delete = false;
        self.flow.form = self.picked_form();
    }

    /// The picked symbol of the active document's diagram.
    pub(crate) fn picked_node(&self) -> Option<&kodevi_akis::chart::Node> {
        let doc = self.active_document()?;
        let (diagram, _) = doc.flow.current()?;
        match self.flow.pick {
            Pick::Node(r) => r.find(diagram).map(|n| &diagram.nodes[n]),
            _ => None,
        }
    }

    /// The form for the picked symbol, if it can be changed here.
    fn picked_form(&self) -> Option<Form> {
        let editable = self.active_document().is_some_and(|d| !d.flow.stale);
        let node = self.picked_node()?;
        if !editable || node.target.as_ref().is_none_or(|t| t.inline) {
            return None;
        }
        Form::of(node)
    }

    /// Writes the form into the code: a new step at the picked "+", or the
    /// picked symbol changed.
    fn flow_apply(&mut self) {
        let Some(form) = self.flow.form.clone() else {
            return;
        };
        let pick = self.flow.pick;
        let Some(doc) = self.active_document_mut() else {
            return;
        };
        if doc.flow.stale {
            return;
        }
        let Some(chart) = doc.flow.chart.as_ref() else {
            return;
        };
        let source = doc.editor.rope().to_string();
        match crate::flow::edit_for(chart, doc.flow.diagram, pick, &form, &source) {
            Err(invalid) => {
                if let Some(form) = &mut self.flow.form {
                    form.error = Some(invalid);
                }
            }
            Ok(None) => {}
            Ok(Some(edit)) => {
                doc.editor
                    .replace_text(edit.start..edit.end, &edit.text, edit.start);
                doc.editor.go_to_line(edit.line);
                doc.refresh();
                self.flow.pick = Pick::Node(NodeRef::Line(edit.line));
                self.flow.form = None;
                self.refresh_flow();
                self.flow.form = self.picked_form();
                if let Some(node) = self.active_document().and_then(|doc| {
                    let (diagram, _) = doc.flow.current()?;
                    NodeRef::Line(edit.line).find(diagram)
                }) && let Some(doc) = self.active_document_mut()
                {
                    doc.flow.reveal(node);
                }
            }
        }
    }

    /// Adds the Hazır kalıp looked at on the picked arrow, as one edit (one
    /// Geri al), and picks its first symbol.
    fn template_add(&mut self) {
        let (Some(index), Pick::Slot(slot)) = (self.flow.template, self.flow.pick) else {
            return;
        };
        let Some(template) = crate::templates::all().into_iter().nth(index) else {
            return;
        };
        let Some(doc) = self.active_document_mut() else {
            return;
        };
        if doc.flow.stale {
            return;
        }
        let Some(chart) = doc.flow.chart.as_ref() else {
            return;
        };
        let Some(slot) = chart
            .diagrams
            .get(doc.flow.diagram)
            .and_then(|d| d.slots.get(slot))
        else {
            return;
        };
        let source = doc.editor.rope().to_string();
        let edit = kodevi_akis::edit::insert(&source, slot, &template.step(), &chart.indent_unit);
        doc.editor
            .replace_text(edit.start..edit.end, &edit.text, edit.start);
        doc.editor.go_to_line(edit.line);
        doc.refresh();
        self.flow.template = None;
        self.flow.form = None;
        self.flow.pick = Pick::Node(NodeRef::Line(edit.line));
        self.refresh_flow();
        self.flow.form = self.picked_form();
        if let Some(node) = self.active_document().and_then(|doc| {
            let (diagram, _) = doc.flow.current()?;
            NodeRef::Line(edit.line).find(diagram)
        }) && let Some(doc) = self.active_document_mut()
        {
            doc.flow.reveal(node);
        }
    }

    fn flow_delete(&mut self) {
        self.flow.ask_delete = false;
        let target = self
            .picked_node()
            .and_then(|n| n.target.clone())
            .filter(|t| !t.inline);
        let Some(target) = target else { return };
        let Some(doc) = self.active_document_mut() else {
            return;
        };
        if doc.flow.stale {
            return;
        }
        let source = doc.editor.rope().to_string();
        let edit = kodevi_akis::edit::delete(&source, &target);
        doc.editor
            .replace_text(edit.start..edit.end, &edit.text, edit.start);
        doc.refresh();
        self.flow.pick = Pick::None;
        self.flow.form = None;
        self.notice = Some(Notice::info(t!("akis.silindi")));
    }

    /// Draws the active program's flowchart again when its text changed,
    /// and keeps the pick on the same symbol where it can.
    fn refresh_flow(&mut self) {
        let words = self.words;
        let Some(doc) = self.active_document_mut() else {
            return;
        };
        let (id, revision) = (doc.id, doc.editor.revision());
        let editor = &doc.editor;
        doc.flow
            .refresh(revision, words, || editor.rope().to_string());
        if self.flow.seen == Some((id, revision)) {
            return;
        }
        let same_doc = self.flow.seen.is_some_and(|(d, _)| d == id);
        self.flow.seen = Some((id, revision));
        self.flow.ask_delete = false;
        if !same_doc {
            self.flow.pick = Pick::None;
            self.flow.form = None;
            return;
        }
        match self.flow.pick {
            Pick::Slot(_) => {
                self.flow.pick = Pick::None;
                self.flow.form = None;
            }
            Pick::Node(_) => {
                if self.picked_node().is_none() {
                    self.flow.pick = Pick::None;
                    self.flow.form = None;
                } else if self.flow.form.as_ref().is_none_or(|f| f.editing) {
                    self.flow.form = self.picked_form();
                }
            }
            Pick::None => {}
        }
    }

    /// The symbol where the last run crashed, in the active document's
    /// diagram on screen.
    pub(crate) fn crash_node(&self, doc: &Document) -> Option<usize> {
        let crash = self.crash.as_ref()?;
        let (id, revision) = crash.doc?;
        if id != doc.id || doc.editor.revision() != revision || doc.flow.stale {
            return None;
        }
        let line = usize::try_from(crash.card.line).ok()?.checked_sub(1)?;
        let chart = doc.flow.chart.as_ref()?;
        let (diagram, node) = chart.node_at_line(line)?;
        (diagram == doc.flow.diagram).then_some(node)
    }

    /// Whether Kodevi was installed with its updater (not a test build).
    pub(crate) fn can_update(&self) -> bool {
        self.updater.is_some()
    }

    /// Adım adım çalıştır on this document.
    pub(crate) fn step_here(&self, doc: &Document) -> Option<&StepView> {
        self.step.as_ref().filter(|s| s.doc == doc.id)
    }
}

/// The file name an export suggests: `toplam-akis.png`, or with the
/// function's name for its diagram: `toplam-faktoriyel-akis.pdf`.
fn export_name(document: &str, function: Option<&str>, format: crate::export::Format) -> String {
    let stem = document.rsplit_once('.').map_or(document, |(stem, _)| stem);
    match function {
        Some(function) => format!("{stem}-{function}-akis.{}", format.extension()),
        None => format!("{stem}-akis.{}", format.extension()),
    }
}

/// Runs `work` on a worker thread named `name`: drawing a picture can take a
/// moment on a weak computer.
fn in_background<T: Send + 'static>(
    name: &str,
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
    done: fn(Result<T, String>) -> Message,
) -> Task<Message> {
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name(name.to_string())
        .spawn(move || {
            let _ = sender.send(work());
        });
    if spawned.is_err() {
        return Task::done(done(Err(crate::internal_problem())));
    }
    Task::perform(receiver, move |result| {
        done(result.unwrap_or_else(|_| Err(crate::internal_problem())))
    })
}

/// Draws and writes the export on a worker thread: the PDF of a big
/// diagram can take a moment on a weak computer.
fn export_in_background(
    form: ExportForm,
    diagram: kodevi_akis::chart::Diagram,
    layout: kodevi_akis::layout::Layout,
    path: PathBuf,
) -> Task<Message> {
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name("kodevi-disa-aktar".to_string())
        .spawn(move || {
            let header = form.with_header.then_some(&form.header);
            let result = crate::export::export(form.format, &diagram, &layout, header, form.png)
                .and_then(|bytes| {
                    kodevi_editor::file::save(&path, &bytes).map_err(|e| e.to_string())
                })
                .map(|_| path);
            let _ = sender.send(result);
        });
    if spawned.is_err() {
        return Task::done(Message::Flow(FlowMessage::Exported(Err(
            "no worker thread".to_string(),
        ))));
    }
    Task::perform(receiver, |result| {
        Message::Flow(FlowMessage::Exported(
            result.unwrap_or_else(|_| Err(crate::internal_problem())),
        ))
    })
}

/// Draws the picture and puts it on the clipboard off the UI thread.
fn copy_in_background(
    form: ExportForm,
    diagram: kodevi_akis::chart::Diagram,
    layout: kodevi_akis::layout::Layout,
) -> Task<Message> {
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name("kodevi-kopyala".to_string())
        .spawn(move || {
            let header = form.with_header.then_some(&form.header);
            // The clipboard always gets the normal picture on white: a
            // see-through one shows black in some programs.
            let normal = crate::export::PngOptions::default();
            let result =
                crate::export::picture(&diagram, &layout, header, normal).and_then(|picture| {
                    let png = picture.png(false)?;
                    crate::clipboard::copy(&picture, &png)
                });
            let _ = sender.send(result);
        });
    if spawned.is_err() {
        return Task::done(Message::Flow(FlowMessage::Copied(Err(
            "no worker thread".to_string()
        ))));
    }
    Task::perform(receiver, |result| {
        Message::Flow(FlowMessage::Copied(
            result.unwrap_or_else(|_| Err(crate::internal_problem())),
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_open_once_and_closing_the_last_brings_back_welcome() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::OpenExample(2));
        let _ = app.update(Message::OpenExample(2));
        assert_eq!(app.tabs, [Tab::Welcome, Tab::Document(1)]);
        assert_eq!(app.active(), Tab::Document(1));
        assert_eq!(app.documents.len(), 1);
        let _ = app.update(Message::CloseTab(1));
        let _ = app.update(Message::CloseTab(0));
        assert_eq!(app.tabs, [Tab::Welcome]);
        assert_eq!(app.active(), Tab::Welcome);
        assert!(app.documents.is_empty());
    }

    #[test]
    fn open_edit_save_and_close() {
        let dir = std::env::temp_dir().join(format!("kodevi-ui-app-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ödev.py");
        // An old Windows-1254 file with CRLF line endings.
        std::fs::write(&path, b"ad = 'Ay\xFEe'\r\n").unwrap();
        let run = |task: Task<Message>| drop(task);

        let mut app = Kodevi::new(ThemeKind::Gece);
        let loaded = iced::futures::executor::block_on(files::load(path.clone()));
        let _ = app.update(Message::FileLoaded(path.clone(), loaded));
        let doc = app.active_document().unwrap();
        assert_eq!(doc.name, "ödev.py");
        assert_eq!(doc.editor.rope().to_string(), "ad = 'Ayşe'\n");
        assert_eq!(doc.encoding, kodevi_editor::encoding::Encoding::Windows1254);
        let id = doc.id;

        // Opening the same file again shows the open tab.
        run(app.update(Message::FilePicked(Some(path.clone()))));
        assert_eq!(app.documents.len(), 1);

        let _ = app.update(Message::Editor(
            id,
            Action::Command(Command::Move(kodevi_editor::Motion::DocumentEnd, false)),
        ));
        let _ = app.update(Message::Editor(id, Action::Type("ğ".into())));
        // Closing asks first.
        let _ = app.update(Message::CloseActiveTab);
        assert_eq!(app.confirm, Some(Confirm::CloseTab(id)));
        let _ = app.update(Message::ConfirmCancel);
        assert_eq!(app.documents.len(), 1);

        // Save: the editor's text goes to disk in the file's own encoding.
        let (text, mark) = app.document_mut(id).unwrap().editor.begin_save();
        let saved = iced::futures::executor::block_on(files::save(
            path.clone(),
            text,
            kodevi_editor::encoding::Encoding::Windows1254,
            kodevi_editor::encoding::LineEnding::CrLf,
        ));
        let _ = app.update(Message::Saved(id, mark, saved));
        assert!(!app.document(id).unwrap().is_modified());
        assert_eq!(std::fs::read(&path).unwrap(), b"ad = 'Ay\xFEe'\r\n\xF0");

        let _ = app.update(Message::CloseActiveTab);
        assert_eq!(app.confirm, None);
        assert!(app.documents.is_empty());

        // A file that is not text is refused with a message.
        let binary = dir.join("resim.png");
        std::fs::write(&binary, b"\x89PNG\0\0").unwrap();
        let loaded = iced::futures::executor::block_on(files::load(binary.clone()));
        let _ = app.update(Message::FileLoaded(binary, loaded));
        assert!(app.notice.as_ref().is_some_and(|n| n.error));
        assert!(app.documents.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn find_replace_and_go_to_line() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        sim.type_text("isim = 'Ayşe'\nprint(İSİM)\nprint(isim)");
        let id = sim.app.documents[0].id;
        let text = |sim: &Simulator| sim.app.document(id).unwrap().editor.rope().to_string();

        sim.ctrl("h");
        sim.type_text("isim");
        let Some(Bar::Find(find)) = &sim.app.bar else {
            panic!("find bar is open");
        };
        assert_eq!(find.matches.len(), 3, "Turkish-aware: İSİM matches isim");
        // Typing went to the find field, not into the code.
        assert!(text(&sim).ends_with("print(isim)"));

        let _ = sim
            .app
            .update(Message::FindToggle(FindOption::CaseSensitive));
        let _ = sim.app.update(Message::ReplaceText("ad".into()));
        let _ = sim.app.update(Message::ReplaceAll);
        assert_eq!(text(&sim), "ad = 'Ayşe'\nprint(İSİM)\nprint(ad)");

        // Esc closes the bar, and the keyboard goes back to the code.
        sim.key(Key::Named(key::Named::Escape), Modifiers::empty(), None);
        assert!(sim.app.bar.is_none());
        sim.ctrl("g");
        sim.type_text("2");
        sim.key(Key::Named(key::Named::Enter), Modifiers::empty(), None);
        assert!(sim.app.bar.is_none());
        let doc = sim.app.document(id).unwrap();
        assert_eq!(
            doc.editor
                .position(doc.editor.selections().primary().head)
                .line,
            1
        );
        sim.type_text("#");
        assert!(text(&sim).contains("\n#print(İSİM)"));
    }

    #[test]
    fn unsaved_work_comes_back_after_a_crash() {
        let root = crate::recovery::tests::temp_root("uygulama");
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.recovery = Some(Recovery::start(&root).unwrap());
        let _ = app.update(Message::NewFile);
        let id = app.documents[0].id;
        let _ = app.update(Message::Editor(id, Action::Type("x = 1".into())));
        let name = app.documents[0].name.clone();
        // A crash: the window goes away without quitting.
        drop(app);

        let mut app = Kodevi::new(ThemeKind::Gece);
        let found = crate::recovery::tests::find_after_crash(&root);
        app.recovery = Some(Recovery::start(&root).unwrap());
        app.offer_recovery(found);
        assert_eq!(app.confirm, Some(Confirm::Recover));
        // "Later" keeps the copies for the next start.
        let _ = app.update(Message::ConfirmCancel);
        assert!(app.confirm.is_none());
        drop(app);

        let mut app = Kodevi::new(ThemeKind::Gece);
        let found = crate::recovery::tests::find_after_crash(&root);
        let old_folders = found.folders.clone();
        // Only the crashed window's folder: the "later" window had nothing
        // unsaved, so its empty folder was cleaned up.
        assert_eq!(old_folders.len(), 1);
        app.recovery = Some(Recovery::start(&root).unwrap());
        app.offer_recovery(found);
        let _ = app.update(Message::RecoverRestore);
        assert!(app.confirm.is_none());
        let doc = app.active_document().unwrap();
        assert_eq!(doc.editor.rope().to_string(), "x = 1");
        assert_eq!(doc.name, name);
        assert!(doc.is_modified());
        assert!(app.notice.is_some());
        app.recovery.as_ref().unwrap().write_now();
        assert!(old_folders.iter().all(|f| !f.exists()));

        // A clean exit leaves nothing behind.
        let _ = app.quit();
        assert!(recovery::find(&root).is_empty());
        let left = std::fs::read_dir(root.join("kurtarma")).unwrap().count();
        assert_eq!(left, 0);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_folder_opens_in_the_file_panel_and_comes_back() {
        let root = crate::recovery::tests::temp_root("klasor");
        let project = root.join("proje");
        std::fs::create_dir_all(project.join("veriler")).unwrap();
        std::fs::write(project.join("ana.py"), "print(1)\n").unwrap();
        let listed = |dir: &PathBuf| {
            let (dir, listing) = iced::futures::executor::block_on(tree::list(dir.clone()));
            Message::DirListed(dir, listing)
        };

        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.restore_state(&root);
        app.recovery = Some(Recovery::start(&root).unwrap());
        app.panel = None;
        let _ = app.update(Message::FileDropped(project.clone()));
        assert_eq!(app.panel, Some(Panel::Dosyalar));
        let _ = app.update(listed(&project));
        let names = |app: &Kodevi| -> Vec<String> {
            app.tree
                .as_ref()
                .unwrap()
                .rows()
                .iter()
                .map(|r| match r.item {
                    tree::Item::Entry(e) => e.name.clone(),
                    other => format!("{other:?}"),
                })
                .collect()
        };
        assert_eq!(names(&app), ["veriler", "ana.py"]);

        // Expanding an empty folder, then collapsing it.
        let veriler = project.join("veriler");
        let _ = app.update(Message::TreeToggle(veriler.clone()));
        let _ = app.update(listed(&veriler));
        assert_eq!(names(&app), ["veriler", "Empty", "ana.py"]);
        let _ = app.update(Message::TreeToggle(veriler.clone()));
        // A listing that arrives after collapsing is dropped.
        let _ = app.update(listed(&veriler));
        assert_eq!(names(&app), ["veriler", "ana.py"]);

        // A file saved into the folder from elsewhere shows after focus.
        std::fs::write(project.join("yeni.py"), "").unwrap();
        let _ = app.update(Message::WindowFocused);
        let _ = app.update(listed(&project));
        assert_eq!(names(&app), ["veriler", "ana.py", "yeni.py"]);

        // Clicking a file opens it.
        let ana = project.join("ana.py");
        let task = app.update(Message::TreeOpen(ana.clone()));
        drop(task);
        let loaded = iced::futures::executor::block_on(files::load(ana.clone()));
        let _ = app.update(Message::FileLoaded(ana.clone(), loaded));
        assert_eq!(app.active_document().unwrap().path.as_ref(), Some(&ana));
        let _ = app.quit();

        // The folder comes back at the next start.
        let mut app = Kodevi::new(ThemeKind::Gece);
        drop(app.restore_state(&root));
        assert_eq!(app.tree.as_ref().unwrap().root, project);

        // A folder deleted meanwhile closes with a message.
        std::fs::remove_dir_all(&project).unwrap();
        let _ = app.update(listed(&project));
        assert!(app.tree.is_none());
        assert!(app.notice.as_ref().unwrap().error);
        let _ = app.update(Message::CloseFolder);
        let _ = app.quit();

        // A folder that is gone at start is not shown.
        let mut app = Kodevi::new(ThemeKind::Gece);
        drop(app.restore_state(&root));
        assert!(app.tree.is_none());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn settings_open_files_and_recent_files_come_back() {
        let root = crate::recovery::tests::temp_root("oturum");
        let first = root.join("bir.py");
        let second = root.join("iki.py");
        std::fs::write(&first, "a = 1\n").unwrap();
        std::fs::write(&second, "b = 2\n").unwrap();
        let load = |path: &PathBuf| {
            (
                path.clone(),
                iced::futures::executor::block_on(files::load(path.clone())),
            )
        };

        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.restore_state(&root);
        app.recovery = Some(Recovery::start(&root).unwrap());
        for path in [&first, &second] {
            let (path, loaded) = load(path);
            let _ = app.update(Message::FileLoaded(path, loaded));
        }
        let _ = app.update(Message::SelectTab(1));
        let _ = app.update(Message::ThemeSelected(ThemeKind::YuksekKontrast));
        let _ = app.update(Message::CodeSize(SizeChange::Larger));
        let _ = app.update(Message::SetIndent(kodevi_editor::Indent::Tab));
        let _ = app.update(Message::SetAutoClose(false));
        // Already open files follow the change.
        assert!(
            app.documents
                .iter()
                .all(|d| d.editor.config == app.editor_config)
        );
        let size = app.code_size;
        let _ = app.quit();

        let mut app = Kodevi::new(ThemeKind::Gece);
        let task = app.restore_state(&root);
        drop(task);
        assert_eq!(app.theme, ThemeKind::YuksekKontrast);
        assert_eq!(app.code_size, size);
        assert_eq!(app.editor_config.indent, kodevi_editor::Indent::Tab);
        assert!(!app.editor_config.auto_close);
        // New files get the settings too.
        let _ = app.update(Message::NewFile);
        let id = app.documents.last().unwrap().id;
        let _ = app.update(Message::Editor(id, Action::Type("(".into())));
        let _ = app.update(Message::Editor(id, Action::Command(Command::Tab)));
        assert_eq!(app.document(id).unwrap().editor.rope().to_string(), "(\t");
        let _ = app.update(Message::CloseActiveTab);
        let _ = app.update(Message::ConfirmDiscard);
        assert_eq!(app.recent, vec![second.clone(), first.clone()]);
        // Windows' light mode no longer overrides the chosen theme.
        let _ = app.update(Message::SystemMode(iced::theme::Mode::Light));
        assert_eq!(app.theme, ThemeKind::YuksekKontrast);

        // The first file was deleted meanwhile: it is skipped.
        std::fs::remove_file(&first).unwrap();
        let _ = app.update(Message::SessionLoaded(
            vec![load(&first), load(&second)],
            Some(0),
        ));
        assert_eq!(app.documents.len(), 1);
        assert_eq!(app.documents[0].path.as_ref(), Some(&second));
        // The front tab was the deleted file, so the file that did open is
        // in front.
        assert_eq!(app.active(), Tab::Document(app.documents[0].id));
        assert_eq!(app.recent, vec![second.clone(), first.clone()]);

        // Opening a recent file that is gone shows an error and drops it.
        let _ = app.update(Message::FileLoaded(first.clone(), load(&first).1));
        assert!(app.notice.as_ref().is_some_and(|n| n.error));
        assert_eq!(app.recent, vec![second.clone()]);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_recovered_copy_of_an_open_file_goes_into_its_tab() {
        let root = crate::recovery::tests::temp_root("ayni-dosya");
        let path = root.join("odev.py");
        std::fs::write(&path, "x = 1\n").unwrap();
        let mut app = Kodevi::new(ThemeKind::Gece);
        let loaded = iced::futures::executor::block_on(files::load(path.clone()));
        let _ = app.update(Message::FileLoaded(path.clone(), loaded));
        let id = app.documents[0].id;
        app.offer_recovery(Found {
            folders: Vec::new(),
            files: vec![recovery::Recovered {
                meta: recovery::Meta {
                    name: "odev.py".into(),
                    path: Some(path.clone()),
                    encoding: kodevi_editor::encoding::Encoding::Utf8,
                    line_ending: kodevi_editor::encoding::LineEnding::Lf,
                    example: None,
                },
                text: "x = 2\n".into(),
            }],
        });
        let _ = app.update(Message::RecoverRestore);
        assert_eq!(app.documents.len(), 1);
        let doc = app.document(id).unwrap();
        assert_eq!(doc.editor.rope().to_string(), "x = 2\n");
        assert!(doc.is_modified());
        // Ctrl+Z goes back to what is on disk.
        let _ = app.update(Message::Editor(id, Action::Command(Command::Undo)));
        let doc = app.document(id).unwrap();
        assert_eq!(doc.editor.rope().to_string(), "x = 1\n");
        assert!(!doc.is_modified());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_large_file_opens_only_after_asking() {
        let root = crate::recovery::tests::temp_root("buyuk-dosya");
        let path = root.join("veri.txt");
        let line = "1;2;3;4;5;6;7;8;9\n";
        let size = kodevi_editor::file::LARGE_FILE as usize + line.len();
        std::fs::write(&path, line.repeat(size / line.len())).unwrap();
        let load = || iced::futures::executor::block_on(files::load(path.clone()));

        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::FileLoaded(path.clone(), load()));
        assert_eq!(app.confirm, Some(Confirm::OpenLarge));
        assert_eq!(app.large_pending, Some((path.clone(), 11)));
        assert!(app.documents.is_empty());
        let _ = app.update(Message::ConfirmCancel);
        assert!(app.large_pending.is_none());
        assert!(app.documents.is_empty());

        let _ = app.update(Message::FileLoaded(path.clone(), load()));
        let _ = app.update(Message::OpenLargeAnyway);
        assert!(app.confirm.is_none());
        assert!(app.large_pending.is_none());
        // The returned task loads it with permission. Building an 11 MB
        // document is slow in a debug build, so only the read is checked.
        let loaded = iced::futures::executor::block_on(files::load_large(path.clone()));
        assert!(loaded.is_ok());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn files_changed_on_disk_are_noticed() {
        let root = crate::recovery::tests::temp_root("disk");
        let [a, b, c] = ["a.py", "b.py", "c.py"].map(|n| root.join(n));
        for path in [&a, &b, &c] {
            std::fs::write(path, "x = 1\n").unwrap();
        }
        let mut app = Kodevi::new(ThemeKind::Gece);
        for path in [&a, &b, &c] {
            let loaded = iced::futures::executor::block_on(files::load(path.clone()));
            let _ = app.update(Message::FileLoaded(path.clone(), loaded));
        }
        let id = |app: &Kodevi, path: &PathBuf| {
            app.documents
                .iter()
                .find(|d| d.path.as_ref() == Some(path))
                .unwrap()
                .id
        };
        let (ida, idb, idc) = (id(&app, &a), id(&app, &b), id(&app, &c));
        let _ = app.update(Message::Editor(idb, Action::Type("# benim ".into())));
        // Another program: new text (another length, so the stamp differs
        // even with a coarse clock) and a deleted file.
        std::fs::write(&a, "x = 22\n").unwrap();
        std::fs::write(&b, "y = 333\n").unwrap();
        std::fs::remove_file(&c).unwrap();
        let check = |app: &Kodevi| {
            let files: Vec<_> = app
                .documents
                .iter()
                .filter_map(|d| Some((d.id, d.path.clone()?, d.stamp?)))
                .collect();
            iced::futures::executor::block_on(files::check_disk(files))
        };
        let changes = check(&app);
        assert_eq!(changes.len(), 3);
        let _ = app.update(Message::DiskChecked(changes));

        // Unchanged here: reloaded quietly, and Ctrl+Z goes back.
        let doc_a = app.document(ida).unwrap();
        assert_eq!(doc_a.editor.rope().to_string(), "x = 22\n");
        assert!(!doc_a.is_modified());
        // Deleted: unsaved now, with a notice.
        assert!(app.document(idc).unwrap().is_modified());
        assert!(app.notice.as_ref().is_some_and(|n| n.error));
        // Changed here too: asked, with its tab in front.
        assert_eq!(app.confirm, Some(Confirm::DiskChanged));
        assert_eq!(app.active(), Tab::Document(idb));
        let _ = app.update(Message::ConfirmCancel);
        assert!(app.confirm.is_none());
        let doc_b = app.document(idb).unwrap();
        assert!(doc_b.editor.rope().to_string().starts_with("# benim "));
        assert!(doc_b.is_modified());
        // The same change is not asked about again.
        assert!(check(&app).is_empty());

        // Next time the student takes the disk's version.
        std::fs::write(&b, "y = 4444\n").unwrap();
        let _ = app.update(Message::DiskChecked(check(&app)));
        assert_eq!(app.confirm, Some(Confirm::DiskChanged));
        let _ = app.update(Message::DiskReload);
        let doc_b = app.document(idb).unwrap();
        assert_eq!(doc_b.editor.rope().to_string(), "y = 4444\n");
        assert!(!doc_b.is_modified());
        let _ = app.update(Message::Editor(idb, Action::Command(Command::Undo)));
        assert!(
            app.document(idb)
                .unwrap()
                .editor
                .rope()
                .to_string()
                .starts_with("# benim ")
        );
        let _ = std::fs::remove_dir_all(root);
    }

    /// The command palette, driven by real key events.
    #[test]
    fn f5_runs_the_file_and_the_output_panel_follows_the_run() {
        use crate::run::Status;
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};
        use kodevi_runner::{Event, Exit};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        // Nothing to run without a file.
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        assert!(sim.app.running.is_none());

        // A real run: the simulator runs the task until the program ends.
        sim.ctrl("n");
        sim.kod_modu();
        sim.type_text("print('merhaba')");
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        assert!(sim.app.running.is_none(), "{:?}", sim.app.output.problem);
        assert!(
            matches!(sim.app.output.status, Status::Finished(_)),
            "{:?} {:?}",
            sim.app.output.status,
            sim.app.output.all_lines().collect::<Vec<_>>()
        );
        assert_eq!(sim.app.bottom_tab, BottomTab::Cikti);
        let printed: Vec<String> = sim
            .app
            .output
            .all_lines()
            .map(|l| l.pieces.iter().map(|(_, t)| t.as_str()).collect())
            .collect();
        assert_eq!(printed, ["merhaba"]);
        // A file that was never saved runs from a copy.
        let name = sim.app.active_document().unwrap().name.clone();
        let copy = sim.app.run_folder().join("kopya").join(&name);
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "print('merhaba')");

        // An unhandled error.
        sim.ctrl("n");
        sim.type_text("print(1 / 0)");
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        assert!(matches!(sim.app.output.status, Status::Failed(_)));
        assert_eq!(
            sim.app.output.error.as_ref().unwrap().kind,
            "ZeroDivisionError"
        );

        // A program that waits for input: its events are fed by hand here,
        // because the simulator would wait for the end of the run.
        sim.ctrl("n");
        sim.type_text("ad = input('Adın? ')");
        let _ = sim.app.update(Message::Run);
        assert!(sim.app.running.is_some());
        assert_eq!(sim.app.output.status, Status::Running);
        let generation = sim.app.run_generation;
        let event = |e| Message::RunEvent(generation, e);
        let _ = sim.app.update(event(Event::Output("Adın? ".into())));
        let _ = sim.app.update(event(Event::WaitingForInput));
        assert!(sim.app.output.waiting);
        let _ = sim.app.update(Message::RunInput("Ayşe".into()));
        let _ = sim.app.update(Message::RunInputSubmit);
        assert!(!sim.app.output.waiting);
        assert_eq!(sim.app.output.lines.len(), 1, "the answer ends the line");
        let _ = sim.app.update(event(Event::Exited(Exit {
            code: Some(0),
            elapsed: Duration::from_millis(420),
            stopped: false,
            memory_limit: false,
        })));
        assert!(sim.app.running.is_none());
        assert_eq!(
            sim.app.output.status,
            Status::Finished(Duration::from_millis(420))
        );

        // Running again clears the output; Shift+F5 stops.
        let _ = sim.app.update(Message::Run);
        assert!(sim.app.output.lines.is_empty());
        let generation = sim.app.run_generation;
        // A quiet, busy program gets the "uzun süredir" notice until it
        // prints again.
        let _ = sim
            .app
            .update(Message::RunEvent(generation, Event::LongRunning));
        assert!(sim.app.output.long_running);
        let _ = sim
            .app
            .update(Message::RunEvent(generation, Event::Output(".".into())));
        assert!(!sim.app.output.long_running);
        let _ = sim
            .app
            .update(Message::RunEvent(generation, Event::LongRunning));
        assert!(sim.app.output.long_running);
        // An event from the older run is ignored.
        let _ = sim.app.update(Message::RunEvent(
            generation - 1,
            Event::Output("eski".into()),
        ));
        assert!(
            !sim.app
                .output
                .all_lines()
                .any(|line| line.pieces.iter().any(|(_, text)| text.contains("eski")))
        );
        sim.key(Key::Named(key::Named::F5), Modifiers::SHIFT, None);
        assert!(
            sim.app.running.is_some(),
            "stopping waits for the exit event"
        );
        let _ = sim.app.update(Message::RunEvent(
            generation,
            Event::Exited(Exit {
                code: None,
                elapsed: Duration::from_millis(10),
                stopped: true,
                memory_limit: false,
            }),
        ));
        assert_eq!(sim.app.output.status, Status::Stopped);

        // A saved file with changes is saved before it runs.
        let dir = crate::recovery::tests::temp_root("calistir");
        let path = dir.join("program.py");
        std::fs::write(&path, "print(1)\n").unwrap();
        let loaded = iced::futures::executor::block_on(files::load(path.clone()));
        let _ = sim.app.update(Message::FileLoaded(path, loaded));
        sim.type_text("#");
        let id = sim.app.active_document().unwrap().id;
        let _ = sim.app.update(Message::Run);
        assert_eq!(sim.app.run_after_save, Some(id));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_crash_opens_the_error_card_on_its_line() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        sim.type_text("notlar = [80, 95, 70]\nsira = 3\nprint(notlar[sira])");
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        let crash = sim.app.crash.clone().expect("the crash was explained");
        assert_eq!(crash.card.rule, "calisma-zamani/liste-sinir");
        assert_eq!(crash.card.line, 3);
        assert!(crash.open);
        assert!(crash.card.neden.contains("0 ile 2"), "{}", crash.card.neden);
        let doc = sim.app.active_document().unwrap();
        let text = doc.editor.rope().to_string();
        let range = sim
            .app
            .crash_range(doc)
            .expect("the failing part is marked");
        let marked: String = text.chars().skip(range.start).take(range.len()).collect();
        assert_eq!(marked, "notlar[sira]");
        // The card is drawn over the code, and the tabs keep the facts.
        let _ = sim.app.view();
        let _ = sim.app.update(Message::SelectBottomTab(BottomTab::Hatalar));
        let _ = sim.app.view();
        let _ = sim
            .app
            .update(Message::SelectBottomTab(BottomTab::Degiskenler));
        let _ = sim.app.view();

        // Esc closes the card; the Hatalar tab opens it again.
        sim.key(Key::Named(key::Named::Escape), Modifiers::empty(), None);
        assert!(!sim.app.crash.as_ref().unwrap().open);
        let _ = sim.app.update(Message::CrashShow);
        assert!(sim.app.crash.as_ref().unwrap().open);
        // Satıra git puts the cursor on the failing part.
        let _ = sim.app.update(Message::CrashGoToLine);
        let doc = sim.app.active_document().unwrap();
        assert_eq!(doc.editor.selections().primary().head, range.start);
        // The report holds the card and Python's text.
        let report = crate::view::error_card::report(
            &sim.app.crash.as_ref().unwrap().card,
            sim.app.output.error.as_ref().unwrap(),
        );
        assert!(report.contains("Ne yapmalısın?") && report.contains("IndexError"));

        // Once the text changes the lines may not match: no mark, no card.
        sim.type_text("#");
        let doc = sim.app.active_document().unwrap();
        assert_eq!(sim.app.crash_range(doc), None);
        assert!(crate::view::error_card::floating(&sim.app, doc, 0.0).is_none());

        // A run that works clears the crash.
        sim.ctrl("a");
        sim.type_text("print('tamam')");
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        assert!(sim.app.crash.is_none());
    }

    #[test]
    fn duzelt_previews_the_fix_and_one_undo_takes_it_back() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        sim.type_text("x = 7\nif x > 5\n    print(x)");
        let before = sim.app.active_document().unwrap().editor.rope().to_string();
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        let crash = sim.app.crash.clone().expect("the crash was explained");
        assert_eq!(crash.card.rule, "sozdizimi/iki-nokta-eksik");
        let fix = crash.fix.expect("a missing colon has a fix");
        assert_eq!(fix.after, "if x > 5:");
        assert!(!crash.fix_open);

        // Düzelt shows the preview; Vazgeç closes it and changes nothing.
        let _ = sim.app.update(Message::CrashFixPreview);
        assert!(sim.app.crash.as_ref().unwrap().fix_open);
        let _ = sim.app.view();
        let _ = sim.app.update(Message::CrashFixCancel);
        assert!(!sim.app.crash.as_ref().unwrap().fix_open);
        let _ = sim.app.update(Message::CrashFixPreview);
        let _ = sim.app.update(Message::CrashFixApply);
        let doc = sim.app.active_document().unwrap();
        assert_eq!(
            doc.editor.rope().to_string(),
            "x = 7\nif x > 5:\n    print(x)"
        );
        assert!(!sim.app.crash.as_ref().unwrap().open);

        // One undo restores everything.
        sim.ctrl("z");
        let doc = sim.app.active_document().unwrap();
        assert_eq!(doc.editor.rope().to_string(), before);

        // After an edit the line numbers may have moved: the fix is not
        // offered any more, and a late Uygula changes nothing and says why.
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        assert!(sim.app.crash_fix_ready());
        let _ = sim.app.update(Message::CrashFixPreview);
        sim.key(Key::Named(key::Named::Home), Modifiers::CTRL, None);
        sim.type_text("y = 1\n");
        assert!(!sim.app.crash_fix_ready());
        let edited = sim.app.active_document().unwrap().editor.rope().to_string();
        let _ = sim.app.update(Message::CrashFixApply);
        let doc = sim.app.active_document().unwrap();
        assert_eq!(doc.editor.rope().to_string(), edited);
        assert!(!sim.app.crash.as_ref().unwrap().fix_open);
        assert_eq!(
            sim.app.notice.as_ref().map(|n| n.text.clone()),
            Some(t!("hata-karti.duzeltme-eski").to_string())
        );
        let _ = sim.app.view();

        // An error without a certain fix gets no Düzelt.
        sim.ctrl("a");
        sim.type_text("print(1 / 0)");
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        assert!(sim.app.crash.as_ref().unwrap().fix.is_none());
    }

    #[test]
    fn the_first_card_of_a_kind_says_it_is_normal() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        sim.type_text("print(1 / 0)");
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        let crash = sim.app.crash.clone().unwrap();
        assert!(crash.first);
        let _ = sim.app.view();
        // The same kind again: no note, and nothing else is said about it.
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        assert!(!sim.app.crash.as_ref().unwrap().first);
        // Only rule ids are remembered, in the settings file.
        let settings = sim.app.settings();
        assert_eq!(
            settings.gorulen_hatalar.iter().collect::<Vec<_>>(),
            [&crash.card.rule]
        );
        let text = String::from_utf8(state::to_bytes(&settings)).unwrap();
        assert!(text.contains("gorulen-hatalar"), "{text}");
        assert!(!state::to_bytes(&Settings::default()).starts_with(b"gorulen"));
    }

    #[test]
    fn an_exercise_opens_beside_a_new_file_and_kontrol_et_marks_it_solved() {
        use crate::exercise::ProblemKind;
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::Modifiers;

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.key(
            iced::keyboard::Key::Character("l".into()),
            Modifiers::CTRL | Modifiers::SHIFT,
            None,
        );
        assert_eq!(sim.app.panel, Some(Panel::Alistirmalar));
        sim.apply(Message::ExerciseOpen("iki-sayi".into()));
        let doc = sim.app.exercise.as_ref().unwrap().doc;
        assert_eq!(sim.app.active_document().unwrap().id, doc);
        assert_eq!(sim.app.active_document().unwrap().name, "iki-sayi.py");

        // Hints stop at the last one.
        for _ in 0..5 {
            sim.apply(Message::ExerciseHint);
        }
        assert_eq!(sim.app.exercise.as_ref().unwrap().hints, 3);

        let write = |sim: &mut Simulator, code: &str| {
            let doc = sim.app.active_document_mut().unwrap();
            let config = doc.editor.config;
            *doc = Document::new(doc.id, doc.name.clone(), code);
            doc.editor.config = config;
        };
        write(
            &mut sim,
            "a = input('a: ')\nb = input('b: ')\nprint(a + b)\n",
        );
        sim.apply(Message::ExerciseCheck);
        let open = sim.app.exercise.as_ref().unwrap();
        assert!(!open.checking);
        let report = open.result.clone().unwrap().unwrap();
        assert!(matches!(
            report.problem.unwrap().kind,
            ProblemKind::Wrong { .. }
        ));
        assert!(sim.app.solved.is_empty());

        write(
            &mut sim,
            "a = int(input('a: '))\nb = int(input('b: '))\nprint(a + b)\n",
        );
        sim.apply(Message::ExerciseCheck);
        let report = sim.app.exercise.as_ref().unwrap().result.clone().unwrap();
        assert!(report.unwrap().solved());
        assert!(sim.app.solved.contains("iki-sayi"));
        let text = String::from_utf8(state::to_bytes(&sim.app.settings())).unwrap();
        assert!(
            text.contains("alistirmalar-cozulen = [\"iki-sayi\"]"),
            "{text}"
        );

        // Back to the list and in again: the same file, not a new one.
        let tabs = sim.app.tabs.len();
        sim.apply(Message::ExerciseList);
        assert!(sim.app.exercise_list);
        sim.apply(Message::ShowWelcome);
        sim.apply(Message::ExerciseOpen("iki-sayi".into()));
        assert!(!sim.app.exercise_list);
        assert_eq!(sim.app.tabs.len(), tabs);
        assert_eq!(sim.app.exercise.as_ref().unwrap().doc, doc);
        assert_eq!(sim.app.active_document().unwrap().id, doc);
        // Another exercise gets its own file.
        sim.apply(Message::ExerciseOpen("selam".into()));
        assert_eq!(sim.app.tabs.len(), tabs + 1);

        // A late result from an older Kontrol et is dropped.
        sim.apply(Message::ExerciseChecked(0, Err("eski".into())));
        assert!(sim.app.exercise.as_ref().unwrap().result.is_none());
    }

    #[test]
    fn an_odev_paketi_opens_as_an_exercise_and_hands_in_without_keeping_the_name() {
        use crate::package::{Package, StudentField};
        use crate::snapshot::simulator::Simulator;

        let dir = std::env::temp_dir().join(format!("kodevi-odev-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ödev-1.kodevi-odev");
        let exercise = crate::exercise::find("iki-sayi").unwrap().clone();
        std::fs::write(
            &path,
            Package::new(exercise, Some("20.12.2026".into())).write(),
        )
        .unwrap();

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.apply(Message::FileDropped(path.clone()));
        assert_eq!(sim.app.panel, Some(Panel::Alistirmalar));
        let open = sim.app.exercise.as_ref().unwrap();
        let from = open.package.as_deref().unwrap();
        assert_eq!(from.path, path);
        assert_eq!(from.package.due.as_deref(), Some("20.12.2026"));
        let doc = open.doc;
        assert_eq!(sim.app.active_document().unwrap().name, "iki-sayi.py");
        let tabs = sim.app.tabs.len();
        // Opening the same file again shows the same tab.
        sim.apply(Message::FileDropped(path.clone()));
        assert_eq!(sim.app.tabs.len(), tabs);

        let code = "a = int(input('a: '))\nb = int(input('b: '))\nprint(a + b)\n";
        {
            let doc = sim.app.active_document_mut().unwrap();
            let config = doc.editor.config;
            *doc = Document::new(doc.id, doc.name.clone(), code);
            doc.editor.config = config;
        }
        sim.apply(Message::ExerciseCheck);
        let report = sim.app.exercise.as_ref().unwrap().result.clone().unwrap();
        assert!(report.unwrap().solved());
        // A package is not a built-in exercise, though it has the same id.
        assert!(sim.app.solved.is_empty());

        sim.apply(Message::PackageForm);
        sim.apply(Message::PackageFormEdit(
            StudentField::Ad,
            "Deniz Yılmaz".into(),
        ));
        sim.apply(Message::PackageFormEdit(StudentField::No, "17".into()));
        let out = dir.join("ödev-1-teslim.kodevi-odev");
        sim.apply(Message::PackageHandInPath(Some(out.clone())));
        let back = Package::read(&std::fs::read(&out).unwrap()).unwrap();
        let hand_in = back.hand_in.unwrap();
        assert_eq!(hand_in.code, code);
        assert_eq!(hand_in.student.ad, "Deniz Yılmaz");
        assert_eq!(hand_in.student.no, "17");
        let summary = hand_in.summary.unwrap();
        assert_eq!(summary.gecen, summary.toplam);
        assert!(summary.toplam > 0);
        // The form closes, and nothing typed in it is kept.
        let from = sim
            .app
            .exercise
            .as_ref()
            .unwrap()
            .package
            .as_deref()
            .unwrap();
        assert!(from.form.is_none());
        let settings = String::from_utf8(state::to_bytes(&sim.app.settings())).unwrap();
        assert!(!settings.contains("Deniz"), "{settings}");

        // The list leads back to the package; a built-in one opens apart.
        sim.apply(Message::ExerciseList);
        sim.apply(Message::ExerciseShow);
        assert!(!sim.app.exercise_list);
        assert_eq!(sim.app.active_document().unwrap().id, doc);
        sim.apply(Message::ExerciseOpen("iki-sayi".into()));
        assert_eq!(sim.app.tabs.len(), tabs + 1);
        assert!(sim.app.exercise.as_ref().unwrap().package.is_none());

        // A file that is not a package says so and changes nothing else.
        let bad = dir.join("bozuk.kodevi-odev");
        std::fs::write(&bad, b"PK not really").unwrap();
        sim.apply(Message::FileDropped(bad));
        assert!(sim.app.notice.is_some());
        assert!(sim.app.exercise.as_ref().unwrap().package.is_none());
        assert_eq!(sim.app.tabs.len(), tabs + 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_teacher_makes_a_package_and_checks_hand_ins_only_on_press() {
        use crate::package::{Package, Student};
        use crate::snapshot::simulator::Simulator;
        use crate::teacher::{Outcome, Teacher};

        let dir = std::env::temp_dir().join(format!("kodevi-ogretmen-app-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));

        // Nothing to make a package from yet.
        sim.apply(Message::TeacherMake);
        assert!(sim.app.teacher.is_none());
        assert!(sim.app.notice.is_some());
        sim.apply(Message::ExerciseOpen("tek-cift".into()));
        sim.apply(Message::TeacherMake);
        assert!(matches!(&sim.app.teacher, Some(Teacher::Make(m)) if m.exercise.id == "tek-cift"));
        sim.apply(Message::TeacherDue("20.12.2026".into()));
        let made = dir.join("tek-cift.kodevi-odev");
        sim.apply(Message::TeacherSavePath(Some(made.clone())));
        assert!(sim.app.teacher.is_none());
        let package = Package::read(&std::fs::read(&made).unwrap()).unwrap();
        assert_eq!(package.due.as_deref(), Some("20.12.2026"));
        assert!(package.hand_in.is_none());

        let hand_in = |name: &str, code: &str| {
            let student = Student {
                ad: name.into(),
                ..Student::default()
            };
            std::fs::write(
                dir.join(format!("{name}-teslim.kodevi-odev")),
                package.write_hand_in(code, None, &student),
            )
            .unwrap();
        };
        hand_in(
            "Ada",
            "s = int(input())\nprint('Çift' if s % 2 == 0 else 'Tek')\n",
        );
        hand_in("Bora", "input()\nprint('Çift')\n");
        hand_in("Cem", "import os\nos.remove('x')\n");
        sim.apply(Message::TeacherFolder(Some(dir.clone())));
        let Some(Teacher::HandIns(hand_ins)) = &sim.app.teacher else {
            panic!("no table");
        };
        // The handed-out package itself is listed, but has no answer.
        assert_eq!(hand_ins.items.len(), 4);
        assert!(hand_ins.items.iter().all(|i| i.result.is_none()));

        sim.apply(Message::TeacherCheckAll);
        let Some(Teacher::HandIns(hand_ins)) = &sim.app.teacher else {
            panic!("no table");
        };
        assert!(hand_ins.checking.is_none());
        let result = |name: &str| {
            hand_ins
                .items
                .iter()
                .find(|i| i.file_name().starts_with(name))
                .unwrap()
                .result
                .clone()
        };
        assert!(matches!(result("Ada"), Some(Outcome::Done(t)) if t.all_passed()));
        assert!(matches!(result("Bora"), Some(Outcome::Done(t)) if !t.all_passed()));
        assert_eq!(result("Cem"), Some(Outcome::Risky));
        assert_eq!(result("tek-cift"), None);

        // Kodu aç: a new file with the answer, not run.
        let tabs = sim.app.tabs.len();
        sim.apply(Message::TeacherOpenCode(1));
        assert_eq!(sim.app.tabs.len(), tabs + 1);
        assert_eq!(sim.app.active_document().unwrap().name, "Bora-teslim.py");
        assert!(sim.app.active_document().unwrap().path.is_none());
        assert!(sim.app.running.is_none());
        sim.apply(Message::TeacherClose);
        assert!(sim.app.teacher.is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn koda_uygula_keeps_the_code_hidden_until_pressed_then_runs_it() {
        use crate::snapshot::simulator::Simulator;

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.apply(Message::ExerciseOpen("selam".into()));
        sim.apply(Message::Flow(FlowMessage::SetMode(Mode::Kod)));
        assert_eq!(sim.app.mode, Mode::Kod);
        let doc = sim.app.exercise.as_ref().unwrap().doc;
        sim.apply(Message::ExerciseDraw);
        assert_eq!(sim.app.mode, Mode::Akis);
        assert!(sim.app.drawing_locked());

        // Neither the switch nor the shortcut opens the code.
        sim.apply(Message::Flow(FlowMessage::SetMode(Mode::Kod)));
        assert_eq!(sim.app.mode, Mode::Akis);
        assert!(sim.app.notice.is_some());
        sim.apply(Message::Flow(FlowMessage::ToggleMode));
        assert_eq!(sim.app.mode, Mode::Akis);

        // Another tab may use Kod mode; coming back hides the code again.
        sim.apply(Message::ShowWelcome);
        sim.apply(Message::Flow(FlowMessage::SetMode(Mode::Kod)));
        assert_eq!(sim.app.mode, Mode::Kod);
        let index = sim
            .app
            .tabs
            .iter()
            .position(|t| *t == Tab::Document(doc))
            .unwrap();
        sim.apply(Message::SelectTab(index));
        assert_eq!(sim.app.mode, Mode::Akis);

        // Koda uygula: the code shows and runs.
        let doc = sim.app.active_document_mut().unwrap();
        let config = doc.editor.config;
        *doc = Document::new(doc.id, doc.name.clone(), "print('Merhaba, Deniz!')\n");
        doc.editor.config = config;
        sim.apply(Message::ExerciseApply);
        assert_eq!(sim.app.mode, Mode::Kod);
        assert!(!sim.app.drawing_locked());
        assert!(!sim.app.exercise.as_ref().unwrap().drawing);
        let printed: String = sim
            .app
            .output
            .all_lines()
            .flat_map(|line| line.pieces.iter().map(|(_, piece)| piece.as_str()))
            .collect();
        assert!(printed.contains("Merhaba, Deniz!"), "{printed}");
    }

    #[test]
    fn hata_defteri_counts_each_kind_and_clears_on_the_second_press() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        sim.type_text("print(1 / 0)");
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        let rule = sim.app.crash.as_ref().unwrap().card.rule.clone();
        let today = crate::notebook::Day::today().key();
        let entry = sim.app.notebook[&rule].clone();
        assert_eq!(
            (entry.sayi, entry.ilk, entry.son),
            (2, today.clone(), today)
        );
        assert_eq!(sim.app.notebook.len(), 1);

        // Kept in the settings file with the rule id, a count and days only.
        let text = String::from_utf8(state::to_bytes(&sim.app.settings())).unwrap();
        assert!(text.contains("[hata-defteri.\""), "{text}");
        assert!(!text.contains("print"), "{text}");

        // The panel draws, an entry opens to its lesson and closes again.
        sim.apply(Message::TogglePanel(Panel::Hatalar));
        assert_eq!(sim.app.panel, Some(Panel::Hatalar));
        let _ = sim.app.view();
        sim.apply(Message::NotebookToggle(rule.clone()));
        assert_eq!(sim.app.notebook_open.as_ref(), Some(&rule));
        let _ = sim.app.view();
        sim.apply(Message::NotebookToggle(rule.clone()));
        assert_eq!(sim.app.notebook_open, None);

        // "Defteri temizle" asks first; Vazgeç keeps everything.
        sim.apply(Message::NotebookClear);
        assert!(sim.app.notebook_clearing && !sim.app.notebook.is_empty());
        let _ = sim.app.view();
        sim.apply(Message::NotebookKeep);
        assert!(!sim.app.notebook_clearing && !sim.app.notebook.is_empty());
        sim.apply(Message::NotebookClear);
        sim.apply(Message::NotebookClear);
        assert!(sim.app.notebook.is_empty() && sim.app.seen_errors.is_empty());
        let _ = sim.app.view();
        // The next card of that kind is a first one again.
        sim.key(Key::Named(key::Named::F5), Modifiers::empty(), None);
        assert!(sim.app.crash.as_ref().unwrap().first);
        assert_eq!(sim.app.notebook[&rule].sayi, 1);
    }

    #[test]
    fn a_file_from_the_command_line_opens_after_the_last_session_and_runs_nothing() {
        use crate::snapshot::simulator::Simulator;

        let root = crate::recovery::tests::temp_root("komut-satiri");
        let file = root.join("odev.py");
        std::fs::write(&file, "open('silinmesin.txt', 'w').write('x')\n").unwrap();
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.data_root = Some(root.clone());
        app.start_file = Some(file.clone());
        app.session_loading = true;
        let mut sim = Simulator::new(app);
        sim.apply(Message::SessionLoaded(Vec::new(), None));
        assert!(sim.app.start_file.is_none());
        let id = sim
            .app
            .documents
            .iter()
            .find(|d| d.path.as_ref() == Some(&file))
            .map(|d| d.id)
            .expect("the file is open");
        assert_eq!(sim.app.tabs[sim.app.active_tab], Tab::Document(id));
        assert!(matches!(sim.app.output.status, crate::run::Status::Idle));
        assert!(!root.join("silinmesin.txt").exists());
    }

    #[test]
    fn going_back_to_the_last_working_version_is_one_undo_step() {
        use crate::snapshot::simulator::Simulator;

        let root = crate::recovery::tests::temp_root("son-calisan");
        let file = root.join("ders.py");
        std::fs::write(&file, "print('tamam')\n").unwrap();
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.data_root = Some(root.clone());
        let mut sim = Simulator::new(app);
        sim.apply(Message::OpenRecent(file.clone()));
        sim.kod_modu();
        // Nothing has run yet, so there is nothing to go back to.
        sim.apply(Message::LastWorkingPreview);
        assert_eq!(sim.app.confirm, None);
        assert_eq!(
            sim.app.notice.as_ref().map(|n| n.text.as_str()),
            Some(t!("surum.yok"))
        );
        sim.apply(Message::Run);
        assert!(
            matches!(sim.app.output.status, crate::run::Status::Finished(_)),
            "{:?}",
            sim.app.output.status
        );

        sim.ctrl("a");
        sim.type_text("x = = 1");
        sim.apply(Message::Run);
        let crash = sim.app.crash.clone().expect("a syntax error");
        assert!(crash.last_working);
        let _ = sim.app.view();

        sim.apply(Message::LastWorkingPreview);
        assert_eq!(sim.app.confirm, Some(Confirm::LastWorking));
        let restore = sim.app.restore.clone().unwrap();
        assert_eq!(restore.changed, 1);
        let _ = sim.app.view();
        sim.apply(Message::LastWorkingApply);
        assert_eq!(sim.app.confirm, None);
        let text = |sim: &Simulator| sim.app.documents[0].editor.rope().to_string();
        assert_eq!(text(&sim), "print('tamam')\n");
        let id = sim.app.documents[0].id;
        sim.apply(Message::Editor(id, Action::Command(Command::Undo)));
        assert_eq!(text(&sim), "x = = 1");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn uninstalling_asks_first_and_explains_when_it_cannot() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        assert!(!app.can_uninstall, "not installed in tests");
        let _ = app.update(Message::UninstallAsk);
        assert_eq!(app.confirm, Some(Confirm::Uninstall));
        let _ = app.update(Message::ConfirmCancel);
        assert_eq!(app.confirm, None);
        // A test build has no Update.exe next to it, so nothing starts and
        // the reason is shown.
        let _ = app.update(Message::UninstallAsk);
        let _ = app.update(Message::ConfirmDiscard);
        assert_eq!(app.confirm, None);
        assert_eq!(
            app.notice.as_ref().map(|n| n.text.as_str()),
            Some(t!("kaldir.kurulu-degil"))
        );
    }

    #[test]
    fn risky_code_gets_an_ipucu_before_it_runs() {
        use crate::snapshot::simulator::Simulator;
        use kodevi_python::risky::RiskKind;

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        sim.type_text("import os; os.remove('yok.txt')");
        // Tasks are dropped here: nothing really runs.
        let _ = sim.app.update(Message::Run);
        let tip = sim.app.risk_tip.clone().expect("an İpucu instead of a run");
        assert_eq!((tip.risk.kind, tip.risk.line), (RiskKind::Deletes, 1));
        assert!(sim.app.running.is_none());
        assert_eq!(sim.app.bottom_tab, BottomTab::Cikti);
        let _ = sim.app.update(Message::RiskCancel);
        assert!(sim.app.risk_tip.is_none());
        assert!(sim.app.running.is_none());

        // F5 again while it is shown runs the code, and this file is not
        // asked about again.
        let _ = sim.app.update(Message::Run);
        assert!(sim.app.risk_tip.is_some());
        let _ = sim.app.update(Message::Run);
        assert!(sim.app.risk_tip.is_none());
        assert!(sim.app.running.is_some() || sim.app.output.problem.is_some());
        let _ = sim.app.update(Message::Stop);
        let _ = sim.app.update(Message::Run);
        assert!(sim.app.risk_tip.is_none());

        // Another file asks again; "bir daha gösterme" turns tips off and
        // is remembered in the settings.
        sim.ctrl("n");
        sim.type_text("import subprocess");
        let _ = sim.app.update(Message::Run);
        assert_eq!(
            sim.app.risk_tip.as_ref().map(|tip| tip.risk.kind),
            Some(RiskKind::RunsCommands)
        );
        let _ = sim.app.update(Message::RiskNeverShow);
        assert!(!sim.app.risk_tips);
        assert_eq!(sim.app.settings().riskli_kod_ipucu, Some(false));
        let _ = sim.app.update(Message::Run);
        assert!(sim.app.risk_tip.is_none());
        sim.app.running = None;
    }

    #[test]
    fn the_command_palette_finds_and_runs_commands() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        // Without a file only general commands are listed.
        sim.key(Key::Named(key::Named::F1), Modifiers::empty(), None);
        assert!(sim.app.palette.is_some(), "F1 opens the palette");
        assert!(crate::palette::filtered(&sim.app, "kaydet").is_empty());
        sim.key(Key::Named(key::Named::Escape), Modifiers::empty(), None);
        assert!(sim.app.palette.is_none(), "Esc closes it");

        sim.ctrl("n");
        sim.kod_modu();
        let id = sim.app.documents[0].id;
        sim.type_text("x = 1");
        sim.key(
            Key::Character("p".into()),
            Modifiers::CTRL | Modifiers::SHIFT,
            None,
        );
        assert!(sim.app.palette.is_some(), "Ctrl+Shift+P opens the palette");
        // Typing goes to the palette, not to the code. Case and the dotless
        // ı do not matter.
        sim.type_text("YORUM");
        assert_eq!(sim.app.palette.as_ref().unwrap().query, "YORUM");
        assert_eq!(
            sim.app.document(id).unwrap().editor.rope().to_string(),
            "x = 1"
        );
        sim.key(Key::Named(key::Named::Enter), Modifiers::empty(), None);
        assert!(sim.app.palette.is_none());
        assert_eq!(
            sim.app.document(id).unwrap().editor.rope().to_string(),
            "# x = 1"
        );
        // The editor has the keyboard again.
        sim.type_text("!");
        assert!(
            sim.app
                .document(id)
                .unwrap()
                .editor
                .rope()
                .to_string()
                .contains('!')
        );

        // Arrows choose; "satir" finds "Satıra git" and the line commands.
        sim.key(Key::Named(key::Named::F1), Modifiers::empty(), None);
        sim.type_text("satir");
        let found: Vec<_> = crate::palette::filtered(&sim.app, "satir")
            .iter()
            .map(|e| e.label)
            .collect();
        assert!(found.contains(&t!("komut.satira-git")));
        let go_to = found
            .iter()
            .position(|l| *l == t!("komut.satira-git"))
            .unwrap();
        for _ in 0..go_to {
            sim.key(Key::Named(key::Named::ArrowDown), Modifiers::empty(), None);
        }
        assert_eq!(sim.app.palette.as_ref().unwrap().selected, go_to);
        sim.key(Key::Named(key::Named::Enter), Modifiers::empty(), None);
        assert!(matches!(sim.app.bar, Some(Bar::GoTo(_))), "Satıra git ran");
    }

    #[test]
    fn discarding_recovered_copies_deletes_them() {
        let root = crate::recovery::tests::temp_root("silme");
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.recovery = Some(Recovery::start(&root).unwrap());
        let _ = app.update(Message::NewFile);
        let id = app.documents[0].id;
        let _ = app.update(Message::Editor(id, Action::Type("y".into())));
        drop(app);

        let mut app = Kodevi::new(ThemeKind::Gece);
        app.offer_recovery(crate::recovery::tests::find_after_crash(&root));
        let _ = app.update(Message::RecoverDiscard);
        assert!(app.confirm.is_none());
        assert!(app.documents.is_empty());
        assert!(recovery::find(&root).is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn quitting_with_unsaved_files_asks() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::NewFile);
        let id = app.documents[0].id;
        let _ = app.update(Message::Editor(id, Action::Type("x".into())));
        let _ = app.update(Message::CloseRequested(window::Id::unique()));
        assert_eq!(app.confirm, Some(Confirm::Quit));
        let _ = app.update(Message::ConfirmCancel);
        assert_eq!(app.confirm, None);
        assert!(!app.quitting);

        let _ = app.update(Message::CloseRequested(window::Id::unique()));
        let _ = app.update(Message::ConfirmDiscard);
        assert!(app.quitting);
        // Clicking X again while closing does not ask again.
        let _ = app.update(Message::CloseRequested(window::Id::unique()));
        assert!(app.confirm.is_none());
    }

    /// The real widget tree, driven by keyboard and mouse events.
    #[test]
    fn keyboard_and_mouse_reach_the_editor() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        assert_eq!(sim.app.documents.len(), 1, "Ctrl+N opens a new file");
        let id = sim.app.documents[0].id;
        let text = |sim: &Simulator| sim.app.document(id).unwrap().editor.rope().to_string();

        sim.type_text("for i in range(3):\nprint(i, 'ğüş')");
        assert_eq!(text(&sim), "for i in range(3):\n    print(i, 'ğüş')");
        let doc = sim.app.document(id).unwrap();
        assert!(doc.viewport.width > 500.0, "the view reported its size");

        // AltGr on a Turkish keyboard arrives as Ctrl+Alt with text.
        sim.key(
            Key::Character("{".into()),
            Modifiers::CTRL | Modifiers::ALT,
            Some("{"),
        );
        assert!(text(&sim).ends_with("'ğüş'){}"));

        sim.ctrl("z");
        assert_eq!(text(&sim), "for i in range(3):\n    print(i, 'ğüş')");

        // Copy a whole line with nothing selected, paste it at the end.
        sim.ctrl("c");
        assert_eq!(sim.clipboard.0.as_deref(), Some("    print(i, 'ğüş')\n"));
        sim.key(Key::Named(key::Named::End), Modifiers::CTRL, None);
        sim.type_text("\n");
        sim.ctrl("v");
        assert!(text(&sim).ends_with("    print(i, 'ğüş')\n"));

        // A click far below the text puts the cursor at the end; a click in
        // the side panel takes the focus away, so typing does nothing.
        sim.click(900.0, 500.0);
        let end = sim.app.document(id).unwrap().editor.len_chars();
        assert_eq!(
            sim.app
                .document(id)
                .unwrap()
                .editor
                .selections()
                .primary()
                .head,
            end
        );
        sim.click(150.0, 400.0);
        let before = text(&sim);
        sim.type_text("x");
        assert_eq!(text(&sim), before);

        // Ctrl+W is not the editor's: it asks about the unsaved file. While
        // the question is open, typing does not reach the text, and Esc
        // closes the question.
        sim.click(900.0, 500.0);
        sim.ctrl("w");
        assert_eq!(sim.app.confirm, Some(Confirm::CloseTab(id)));
        let before = text(&sim);
        sim.type_text("y");
        assert_eq!(text(&sim), before);
        sim.key(Key::Named(key::Named::Escape), Modifiers::empty(), None);
        assert_eq!(sim.app.confirm, None);
        sim.ctrl("w");
        let _ = sim.app.update(Message::ConfirmDiscard);
        assert!(sim.app.documents.is_empty());
    }

    #[test]
    fn typing_in_a_new_file() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::NewFile);
        let _ = app.update(Message::NewFile);
        let names: Vec<&str> = app.documents.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["adsız-1.py", "adsız-2.py"]);
        let id = app.documents[1].id;
        for text in ["if x", ":"] {
            let _ = app.update(Message::Editor(id, Action::Type(text.into())));
        }
        let _ = app.update(Message::Editor(id, Action::Command(Command::Newline)));
        let _ = app.update(Message::Editor(id, Action::Type("ş".into())));
        let doc = app.document(id).unwrap();
        assert_eq!(doc.editor.rope().to_string(), "if x:\n    ş");
        assert!(doc.is_modified());
        assert!(app.title().starts_with("● adsız-2.py"));
    }

    #[test]
    fn presentation_mode_is_one_key_and_leaves_the_settings_alone() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.panel = Some(Panel::Dosyalar);
        let normal = app.code_size;
        let message = shortcut(keyboard::Event::KeyPressed {
            key: Key::Named(key::Named::F11),
            modified_key: Key::Named(key::Named::F11),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        assert!(matches!(message, Some(Message::TogglePresentation)));
        let _ = app.update(Message::TogglePresentation);
        assert!(app.presenting.is_some());
        assert!(app.code_size >= PRESENTING_CODE_SIZE);
        assert_eq!(app.panel, None);
        assert_eq!(app.settings().kod_boyutu, None);
        let _ = app.update(Message::Escape);
        assert!(app.presenting.is_none());
        assert_eq!(app.code_size, normal);
        assert_eq!(app.panel, Some(Panel::Dosyalar));
    }

    #[test]
    fn the_tour_has_three_steps_and_is_shown_until_finished_or_skipped() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.tour_seen = false;
        assert_eq!(app.settings().tanitim, None);
        let _ = app.update(Message::TourStart);
        assert_eq!(app.confirm, Some(Confirm::Tour(0)));
        let _ = app.update(Message::TourBack);
        assert_eq!(app.confirm, Some(Confirm::Tour(0)));
        let _ = app.update(Message::TourNext);
        let _ = app.update(Message::TourNext);
        assert_eq!(app.confirm, Some(Confirm::Tour(2)));
        let _ = app.update(Message::TourBack);
        assert_eq!(app.confirm, Some(Confirm::Tour(1)));
        assert!(!app.tour_seen);
        let _ = app.update(Message::TourNext);
        let _ = app.update(Message::TourNext);
        assert_eq!(app.confirm, None);
        assert_eq!(app.settings().tanitim, Some(true));

        // Geç (or Esc, or a click outside) ends it at once.
        app.tour_seen = false;
        let _ = app.update(Message::TourStart);
        let _ = app.update(Message::Escape);
        assert_eq!(app.confirm, None);
        assert!(app.tour_seen);
    }

    #[test]
    fn the_kod_preview_follows_the_code_and_moves_the_cursor() {
        use crate::snapshot::simulator::Simulator;

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        assert!(sim.app.preview_shown(), "on by default in Kod mode");
        sim.type_text("x = 1\nif x > 0:\n    print(x)");
        let id = sim.app.documents[0].id;
        let current = |sim: &Simulator| {
            let doc = sim.app.document(id).unwrap();
            doc.flow.is_current(doc.editor.revision(), sim.app.words)
        };
        // A small file's preview is worked out with every key.
        assert!(current(&sim));
        let doc = sim.app.document(id).unwrap();
        let chart = doc.flow.chart.as_ref().expect("a chart");
        assert!(
            chart.diagrams[0]
                .nodes
                .iter()
                .any(|n| n.python == "print(x)")
        );

        // A click on a symbol moves the cursor to its line.
        sim.apply(Message::PreviewGoTo(1));
        let doc = sim.app.document(id).unwrap();
        assert_eq!(
            doc.editor.line_of(doc.editor.selections().primary().head),
            1
        );

        // Hidden: not worked out any more, and remembered.
        sim.apply(Message::PreviewToggle);
        assert!(!sim.app.preview_shown());
        assert_eq!(sim.app.settings().onizleme, Some(false));
        sim.type_text("y");
        assert!(!current(&sim));
        sim.apply(Message::PreviewToggle);
        assert!(current(&sim), "shown again, up to date at once");
        assert_eq!(sim.app.settings().onizleme, None);

        // Sunum modu shows only code and output.
        sim.apply(Message::TogglePresentation);
        assert!(!sim.app.preview_shown());
    }

    #[test]
    fn a_large_files_preview_waits_for_a_pause() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let big = "x = 1\n".repeat(PREVIEW_NOW_LINES + 10);
        let id = app.add_document("buyuk.py".into(), &big);
        let _ = app.update(Message::Flow(FlowMessage::SetMode(Mode::Kod)));
        let doc = app.document_mut(id).unwrap();
        doc.editor.replace_text(0..0, "y = 2\n", 0);
        doc.refresh();
        let current = |app: &Kodevi| {
            let doc = app.document(id).unwrap();
            doc.flow.is_current(doc.editor.revision(), app.words)
        };
        let _ = app.update(Message::DismissNotice);
        assert!(!current(&app), "not on this key");
        assert!(app.preview_pending);
        let _ = app.update(Message::PreviewRefresh);
        assert!(current(&app));
        assert!(!app.preview_pending);
    }

    #[test]
    fn a_very_long_files_preview_stays_off() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let huge = "x = 1\n".repeat(PREVIEW_MAX_LINES + 10);
        let id = app.add_document("cok-buyuk.py".into(), &huge);
        let _ = app.update(Message::Flow(FlowMessage::SetMode(Mode::Kod)));
        let doc = app.document_mut(id).unwrap();
        doc.editor.replace_text(0..0, "y = 2\n", 0);
        doc.refresh();
        let _ = app.update(Message::DismissNotice);
        assert!(!app.preview_pending, "no timer for a file this long");
        let _ = app.update(Message::PreviewRefresh);
        let doc = app.document(id).unwrap();
        assert!(!doc.flow.is_current(doc.editor.revision(), app.words));
        // The panel says why instead of showing an old drawing.
        let _ = app.view();
    }

    #[test]
    fn tab_moves_between_the_fields_of_a_form() {
        use crate::flow::FlowMessage as F;
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.apply(Message::OpenExample(0));
        sim.apply(Message::Flow(F::ExportOpen));
        sim.apply(Message::Flow(F::ExportHeader(true)));
        let header = |sim: &Simulator| {
            let h = &sim.app.flow.export.as_ref().expect("the card").header;
            [
                h.title.clone(),
                h.name.clone(),
                h.class.clone(),
                h.number.clone(),
                h.date.clone(),
            ]
        };
        let tab = |sim: &mut Simulator, modifiers| {
            sim.key(Key::Named(key::Named::Tab), modifiers, None);
        };
        // Which field the typed text went into.
        let typed_into = |sim: &mut Simulator, text: &str| {
            let before = header(sim);
            sim.type_text(text);
            let after = header(sim);
            let changed: Vec<usize> = (0..5).filter(|&i| before[i] != after[i]).collect();
            assert_eq!(changed.len(), 1, "{before:?} → {after:?}");
            assert!(after[changed[0]].ends_with(text), "{after:?}");
            changed[0]
        };

        // The card's fields come in order: Başlık, Ad, Sınıf, No, Tarih.
        // Tab until the first field has the focus.
        let mut first = None;
        for _ in 0..12 {
            tab(&mut sim, Modifiers::empty());
            let before = header(&sim);
            sim.type_text("x");
            if header(&sim) != before {
                first = Some(());
                break;
            }
        }
        assert!(first.is_some(), "Tab reaches a field of the card");
        let a = typed_into(&mut sim, "y");
        tab(&mut sim, Modifiers::empty());
        let b = typed_into(&mut sim, "z");
        assert_eq!(b, a + 1, "Tab goes to the next field");
        tab(&mut sim, Modifiers::SHIFT);
        let c = typed_into(&mut sim, "w");
        assert_eq!(c, a, "Shift+Tab goes back");

        // In the code editor Tab still indents.
        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        sim.type_text("x");
        tab(&mut sim, Modifiers::empty());
        sim.type_text("y");
        let id = sim.app.documents[0].id;
        let code = sim.app.document(id).unwrap().editor.rope().to_string();
        assert!(
            code.starts_with('x') && code.ends_with('y') && code.len() > 2,
            "{code:?}"
        );
    }

    #[test]
    fn enter_answers_a_question_with_its_highlighted_button() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::TourStart);
        let _ = app.update(Message::ConfirmEnter);
        assert_eq!(app.confirm, Some(Confirm::Tour(1)));
        // For quitting and uninstalling the highlighted button is Vazgeç.
        app.confirm = Some(Confirm::Uninstall);
        let _ = app.update(Message::ConfirmEnter);
        assert_eq!(app.confirm, None);
        app.confirm = Some(Confirm::About);
        let _ = app.update(Message::ConfirmEnter);
        assert_eq!(app.confirm, None);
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

    #[test]
    fn a_flowchart_step_becomes_code_and_the_modes_stay_in_step() {
        use crate::flow::{FlowMessage as F, FormKind};
        use crate::snapshot::simulator::Simulator;
        use kodevi_akis::edit::Field;
        use kodevi_akis::label::NumberKind;

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        // With nothing open, Ctrl+Shift+A starts a flowchart (the Hoş geldin
        // card shows this shortcut).
        sim.key(
            iced::keyboard::Key::Character("a".into()),
            iced::keyboard::Modifiers::CTRL | iced::keyboard::Modifiers::SHIFT,
            None,
        );
        assert_eq!(sim.app.documents.len(), 1, "a new file");
        assert_eq!(sim.app.mode, Mode::Akis, "a new file opens as a flowchart");
        let id = sim.app.documents[0].id;
        let text = |sim: &Simulator| sim.app.document(id).unwrap().editor.rope().to_string();

        // Başla → + → Bitir: the "+" adds an input step.
        sim.apply(Message::Flow(F::Click(None, Some(0))));
        sim.apply(Message::Flow(F::Choose(FormKind::Girdi)));
        sim.apply(Message::Flow(F::Edit(Field::Var, "yas".into())));
        sim.apply(Message::Flow(F::Edit(
            Field::Question,
            "Kaç yaşındasın? ".into(),
        )));
        sim.apply(Message::Flow(F::SetNumber(Some(NumberKind::Int))));
        sim.apply(Message::Flow(F::Apply));
        assert_eq!(text(&sim), "yas = int(input(\"Kaç yaşındasın? \"))\n");

        // A decision under it, and an output in its Evet branch.
        let slots = sim
            .app
            .document(id)
            .unwrap()
            .flow
            .current()
            .unwrap()
            .0
            .slots
            .len();
        sim.apply(Message::Flow(F::Click(None, Some(slots - 1))));
        sim.apply(Message::Flow(F::Choose(FormKind::Karar)));
        sim.apply(Message::Flow(F::Edit(Field::Cond, "yas >= 18".into())));
        sim.apply(Message::Flow(F::Apply));
        assert_eq!(
            text(&sim),
            "yas = int(input(\"Kaç yaşındasın? \"))\nif yas >= 18:\n    pass\n"
        );
        // The empty Evet branch has a "+" that takes the place of `pass`.
        let (diagram, _) = sim.app.document(id).unwrap().flow.current().unwrap();
        let slot = diagram
            .slots
            .iter()
            .position(|s| s.replace)
            .expect("a pass slot");
        sim.apply(Message::Flow(F::Click(None, Some(slot))));
        sim.apply(Message::Flow(F::Choose(FormKind::Cikti)));
        sim.apply(Message::Flow(F::Edit(
            Field::Words,
            "Oy verebilirsin".into(),
        )));
        sim.apply(Message::Flow(F::Apply));
        let with_output = text(&sim);
        assert_eq!(
            with_output,
            "yas = int(input(\"Kaç yaşındasın? \"))\nif yas >= 18:\n    print(\"Oy verebilirsin\")\n"
        );

        // Ctrl+Z in the flowchart takes back exactly one step, Ctrl+Y redoes it.
        sim.ctrl("z");
        assert!(text(&sim).ends_with("    pass\n"), "{:?}", text(&sim));
        sim.ctrl("y");
        assert_eq!(text(&sim), with_output);

        // Pick the decision, switch to Kod: the cursor is on its line.
        let node = sim
            .app
            .document(id)
            .unwrap()
            .flow
            .chart
            .as_ref()
            .unwrap()
            .node_at_line(1);
        let (_, decision) = node.expect("line 2 is the decision");
        sim.apply(Message::Flow(F::Click(Some(decision), None)));
        sim.kod_modu();
        let doc = sim.app.document(id).unwrap();
        assert_eq!(
            doc.editor.line_of(doc.editor.selections().primary().head),
            1
        );

        // Move the cursor to the print line and come back: it is picked.
        sim.key(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowDown),
            iced::keyboard::Modifiers::empty(),
            None,
        );
        sim.key(
            iced::keyboard::Key::Character("a".into()),
            iced::keyboard::Modifiers::CTRL | iced::keyboard::Modifiers::SHIFT,
            None,
        );
        assert_eq!(sim.app.mode, Mode::Akis);
        assert!(
            matches!(sim.app.flow.pick, Pick::Node(NodeRef::Line(2))),
            "the print symbol is picked: {:?}",
            sim.app.flow.pick
        );
    }

    #[test]
    fn iz_tablosu_gets_a_row_per_step_and_starts_over_with_each_run() {
        use crate::snapshot::simulator::Simulator;
        use kodevi_runner::{Event, Exit, Step, Variable};

        let int = |name: &str, value: &str| Variable {
            name: name.into(),
            kind: "int".into(),
            value: value.into(),
            length: None,
        };
        let step = |line, variables| {
            Event::Step(Step {
                line,
                function: "<module>".into(),
                variables,
            })
        };
        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.apply(Message::OpenExample(0));
        let _ = sim.app.update(Message::Step);
        assert!(sim.app.running.is_some() && sim.app.trace.is_empty());
        let generation = sim.app.run_generation;
        let event = |e| Message::RunEvent(generation, e);
        let _ = sim.app.update(event(step(3, vec![])));
        let _ = sim.app.update(event(step(4, vec![int("n", "3")])));
        let _ = sim
            .app
            .update(event(step(6, vec![int("n", "3"), int("toplam", "0")])));
        assert_eq!(sim.app.trace.rows.len(), 3);
        let names: Vec<_> = sim
            .app
            .trace
            .columns
            .iter()
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(names, ["n", "toplam"]);
        assert_eq!(sim.app.trace.rows[2].line, 6);

        // The link on the step card opens the tab; it draws.
        sim.apply(Message::SelectBottomTab(BottomTab::IzTablosu));
        assert!(sim.app.bottom_open && sim.app.bottom_tab == BottomTab::IzTablosu);
        let _ = sim.app.view();

        // In Kod mode a step shows Değişkenler, but not over İz tablosu.
        sim.kod_modu();
        let _ = sim.app.update(event(step(
            7,
            vec![int("n", "3"), int("toplam", "0"), int("i", "1")],
        )));
        assert_eq!(sim.app.bottom_tab, BottomTab::IzTablosu);
        assert_eq!(sim.app.trace.rows.len(), 4);
        let _ = sim.app.update(Message::TraceCopy);
        assert!(sim.app.notice.is_some());

        // The run ends; the table stays to look at, then a new run clears it.
        let _ = sim.app.update(event(Event::Exited(Exit {
            code: Some(0),
            elapsed: Duration::from_millis(30),
            stopped: false,
            memory_limit: false,
        })));
        assert_eq!(sim.app.trace.rows.len(), 4);
        let _ = sim.app.update(Message::Step);
        assert!(sim.app.trace.is_empty());
        let _ = sim.app.update(Message::Stop);
    }

    #[test]
    fn stepping_lights_each_symbol_and_ends_on_bitir() {
        use crate::run::Status;
        use crate::snapshot::simulator::Simulator;
        use kodevi_runner::{Event, Exit, Step, Variable};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.apply(Message::OpenExample(5));
        assert_eq!(sim.app.mode, crate::flow::Mode::Akis);
        let doc = sim.app.documents[0].id;
        let at = |app: &Kodevi, line: usize| {
            let doc = app.document(doc).unwrap();
            doc.flow.chart.as_ref().unwrap().node_at_line(line).unwrap()
        };
        let exited = |code| {
            Event::Exited(Exit {
                code: Some(code),
                elapsed: Duration::from_millis(30),
                stopped: false,
                memory_limit: false,
            })
        };
        let step = |line, function: &str, variables| {
            Event::Step(Step {
                line,
                function: function.into(),
                variables,
            })
        };

        // F10 starts a run that stops before each line. The events are fed by
        // hand: the real program waits for F10 and the simulator would wait
        // for its end.
        let _ = sim.app.update(Message::Step);
        assert!(sim.app.running.is_some() && sim.app.stepping);
        let generation = sim.app.run_generation;
        let event = |e| Message::RunEvent(generation, e);
        let _ = sim.app.update(event(step(14, "<module>", vec![])));
        let view = sim.app.step.clone().expect("stopped at the first line");
        assert_eq!((view.line, view.count), (13, 1));
        assert!(view.waiting && sim.app.step_waiting());
        let (diagram, _) = at(&sim.app, 13);
        assert_eq!(sim.app.document(doc).unwrap().flow.diagram, diagram);

        // F10 again lets it go one line; the card waits for the next stop.
        let _ = sim.app.update(Message::Step);
        assert!(!sim.app.step.as_ref().unwrap().waiting);

        // A stop inside a function opens that function's diagram.
        let n = Variable {
            name: "n".into(),
            kind: "int".into(),
            value: "5".into(),
            length: None,
        };
        let _ = sim
            .app
            .update(event(step(4, "faktoriyel_dongu", vec![n.clone()])));
        let view = sim.app.step.clone().unwrap();
        assert_eq!((view.line, view.count), (3, 2));
        assert_eq!(view.function, "faktoriyel_dongu");
        assert_eq!(view.variables, [n]);
        let (diagram, _) = at(&sim.app, 3);
        assert_ne!(diagram, 0, "the function has its own diagram");
        assert_eq!(sim.app.document(doc).unwrap().flow.diagram, diagram);

        // F5 while stopped runs on to the end without stopping.
        let _ = sim.app.update(Message::Run);
        assert!(sim.app.step.is_none());
        assert!(sim.app.running.is_some(), "the same run goes on");
        let _ = sim.app.update(event(exited(0)));
        assert!(sim.app.running.is_none() && !sim.app.stepping);
        assert!(matches!(sim.app.output.status, Status::Finished(_)));

        // Stepped to the end, the card stays with Bitir lit.
        let _ = sim.app.update(Message::Step);
        let generation = sim.app.run_generation;
        let event = |e| Message::RunEvent(generation, e);
        let _ = sim.app.update(event(step(14, "<module>", vec![])));
        let _ = sim.app.update(event(exited(0)));
        let view = sim.app.step.clone().expect("the finished card");
        assert!(view.finished && !view.waiting && view.variables.is_empty());
        assert!(!sim.app.step_waiting());
        let _ = sim.app.update(Message::StepClose);
        assert!(sim.app.step.is_none());

        // A crash takes the card away: the error card explains it.
        let _ = sim.app.update(Message::Step);
        let generation = sim.app.run_generation;
        let event = |e| Message::RunEvent(generation, e);
        let _ = sim.app.update(event(step(14, "<module>", vec![])));
        let _ = sim.app.update(event(exited(1)));
        assert!(sim.app.step.is_none());

        // In Kod mode the cursor goes to the line and the variables to
        // their tab.
        sim.kod_modu();
        let _ = sim.app.update(Message::Step);
        let generation = sim.app.run_generation;
        let _ = sim
            .app
            .update(Message::RunEvent(generation, step(10, "f", vec![])));
        assert_eq!(sim.app.bottom_tab, BottomTab::Degiskenler);
        let editor = &sim.app.document(doc).unwrap().editor;
        assert_eq!(editor.line_of(editor.selections().primary().head), 9);
        let _ = sim.app.update(Message::Stop);
    }

    #[test]
    fn a_real_program_runs_one_line_per_f10() {
        use crate::run::Status;
        use iced::futures::StreamExt;
        use iced_runtime::Action;

        let mut app = Kodevi::new(ThemeKind::Gece);
        let code = "def kare(a):\n    return a * a\n\nx = 2\ny = kare(x) + 2\nprint(y)\n";
        let doc = app.add_document("adim.py".into(), code);
        app.show_document(doc);
        let task = app.update(Message::Step);
        let mut events = iced_runtime::task::into_stream(task).expect("a run");
        let mut next = |app: &mut Kodevi| loop {
            match iced::futures::executor::block_on(events.next()) {
                Some(Action::Output(message)) => {
                    let _ = app.update(message);
                    return true;
                }
                Some(_) => {}
                None => return false,
            }
        };
        // Each F10 lets one line run. The `def` line has no symbol, so it is
        // gone over; the call goes into the function.
        let mut lines = Vec::new();
        while next(&mut app) {
            if app.running.is_none() {
                break;
            }
            if app.step_waiting() {
                let step = app.step.as_ref().unwrap();
                lines.push(step.line);
                if step.line == 1 {
                    assert_eq!(step.function, "kare");
                    let names: Vec<_> = step.variables.iter().map(|v| v.name.as_str()).collect();
                    assert_eq!(names, ["a"]);
                }
                if step.line == 5 {
                    let y = step.variables.iter().find(|v| v.name == "y");
                    assert_eq!(y.map(|v| v.value.as_str()), Some("6"));
                }
                let _ = app.update(Message::Step);
            }
        }
        assert_eq!(lines, [3, 4, 1, 5]);
        assert!(
            matches!(app.output.status, Status::Finished(_)),
            "{:?}",
            app.output.status
        );
        assert!(app.step.as_ref().is_some_and(|s| s.finished));
    }

    #[test]
    fn a_counter_that_never_grows_gets_a_note_until_it_is_fixed() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};
        use kodevi_akis::check::Check;

        let mut sim = Simulator::new(Kodevi::for_screen(ThemeKind::Gece, Screen::AkisKontrol));
        let doc = sim.app.active_document().unwrap().id;
        let findings = sim.app.document(doc).unwrap().flow.findings().to_vec();
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(
            findings[0].kind,
            Check::Unchanged {
                names: vec!["i".into(), "sayi".into()]
            }
        );
        // "Şekli göster" picks the loop; "Kodda göster" goes to its line.
        sim.apply(Message::Flow(FlowMessage::Click(
            Some(findings[0].node),
            None,
        )));
        assert!(
            sim.app
                .picked_node()
                .is_some_and(|n| n.python == "while i <= sayi")
        );
        sim.apply(Message::Flow(FlowMessage::ShowLine(2)));
        assert_eq!(sim.app.mode, Mode::Kod);

        // The student adds the missing step: the note goes away.
        if let Some(doc) = sim.app.document_mut(doc) {
            doc.editor.go_to_line(3);
        }
        sim.key(Key::Named(key::Named::End), Modifiers::empty(), None);
        sim.type_text("\ni += 1");
        let text = sim.app.document(doc).unwrap().editor.rope().to_string();
        assert!(text.contains("    print(i)\n    i += 1\n"), "{text}");
        // Back in Akış mode the chart is drawn again, without the note.
        sim.apply(Message::Flow(FlowMessage::SetMode(Mode::Akis)));
        assert_eq!(sim.app.document(doc).unwrap().flow.findings(), []);
    }

    #[test]
    fn a_template_is_added_in_one_step_and_undone_in_one() {
        use crate::flow::FlowMessage as F;
        use crate::snapshot::simulator::Simulator;

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.key(
            iced::keyboard::Key::Character("a".into()),
            iced::keyboard::Modifiers::CTRL | iced::keyboard::Modifiers::SHIFT,
            None,
        );
        let id = sim.app.documents[0].id;
        let text = |sim: &Simulator| sim.app.document(id).unwrap().editor.rope().to_string();

        // A template is looked at first: nothing changes yet.
        sim.apply(Message::Flow(F::Click(None, Some(0))));
        sim.apply(Message::Flow(F::Template(3)));
        assert_eq!(sim.app.flow.template, Some(3));
        assert_eq!(text(&sim), "");
        sim.apply(Message::Flow(F::TemplateAdd));
        let toplam = crate::templates::all()[3].code.clone();
        assert_eq!(text(&sim), format!("{toplam}\n"));
        assert_eq!(sim.app.flow.template, None);
        // Its first symbol is picked, and the diagram has every step.
        assert!(
            sim.app
                .picked_node()
                .is_some_and(|n| n.python.starts_with("n = int(input(")),
            "{:?} {:?}",
            sim.app.flow.pick,
            sim.app.picked_node().map(|n| &n.python)
        );
        let nodes = sim
            .app
            .document(id)
            .unwrap()
            .flow
            .current()
            .unwrap()
            .0
            .nodes
            .len();
        assert_eq!(nodes, 2 + 5, "Başla, Bitir and five steps");

        // Inside the loop, with the loop's indentation; Geri al takes it all
        // back at once.
        let body_slot = {
            let (diagram, _) = sim.app.document(id).unwrap().flow.current().unwrap();
            diagram
                .slots
                .iter()
                .position(|s| s.indent == "    " && s.line == 4)
                .expect("the slot after the loop body")
        };
        sim.apply(Message::Flow(F::Click(None, Some(body_slot))));
        sim.apply(Message::Flow(F::Template(1)));
        sim.apply(Message::Flow(F::TemplateAdd));
        assert!(
            text(&sim).contains(
                "    toplam = toplam + i\n    for i in range(1, 11):\n        print(i)\n"
            ),
            "{}",
            text(&sim)
        );
        sim.apply(Message::Flow(F::Undo));
        assert_eq!(text(&sim), format!("{toplam}\n"));

        // Vazgeç closes the look without adding.
        sim.apply(Message::Flow(F::Click(None, Some(0))));
        sim.apply(Message::Flow(F::Template(0)));
        sim.apply(Message::Flow(F::Cancel));
        assert_eq!(sim.app.flow.template, None);
        assert_eq!(text(&sim), format!("{toplam}\n"));
    }

    #[test]
    fn kopyala_draws_the_picture_and_puts_it_on_the_clipboard() {
        use crate::flow::FlowMessage as F;
        use crate::snapshot::simulator::Simulator;

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.apply(Message::OpenExample(0));
        sim.apply(Message::Flow(F::ExportOpen));
        // The simulator runs the background task to its end.
        sim.apply(Message::Flow(F::ExportCopy));
        let form = sim.app.flow.export.clone().expect("the card stays open");
        assert!(!form.busy);
        let notice = sim.app.notice.clone().expect("a notice");
        if cfg!(windows) {
            assert!(!notice.error, "{}", notice.text);
            assert!(notice.text.contains("Ctrl+V"), "{}", notice.text);
        } else {
            // No picture clipboard off Windows: said plainly.
            assert!(notice.error);
            assert!(
                notice.text.contains(t!("disa-aktar.pano-yok")),
                "{}",
                notice.text
            );
        }
    }

    #[test]
    fn a_flowchart_is_saved_as_a_pdf_with_the_students_details() {
        use crate::export::Format;
        use crate::flow::FlowMessage as F;
        use crate::snapshot::simulator::Simulator;

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.apply(Message::OpenExample(0));
        sim.apply(Message::Flow(F::ExportOpen));
        let form = sim.app.flow.export.clone().expect("the card opens");
        assert_eq!(form.header.title, sim.app.documents[0].name);
        assert_eq!(form.header.date.len(), "14.12.2026".len());
        sim.apply(Message::Flow(F::ExportFormat(Format::Pdf)));
        sim.apply(Message::Flow(F::ExportEdit(
            ExportField::Name,
            "Deniz Yılmaz".into(),
        )));
        sim.apply(Message::Flow(F::ExportEdit(
            ExportField::Class,
            "9-B".into(),
        )));

        // The save dialog's answer: the file is drawn and written off the
        // UI thread, then the card closes with a notice.
        let dir = crate::recovery::tests::temp_root("disa-aktar");
        let path = dir.join("toplam-akis.pdf");
        sim.apply(Message::Flow(F::ExportPath(Some(path.clone()))));
        assert!(
            sim.app.flow.export.is_none(),
            "{:?}",
            sim.app.notice.as_ref().map(|n| &n.text)
        );
        assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF-1.4"));
        // CI checks this file with qpdf and pdftoppm too (ci.yml).
        if let Some(folder) = std::env::var_os("KODEVI_PDF_KOPYA") {
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::copy(
                &path,
                std::path::Path::new(&folder).join("ogrenci-bilgili.pdf"),
            )
            .unwrap();
        }
        let notice = sim.app.notice.clone().expect("a notice");
        assert!(
            !notice.error && notice.text.contains("toplam-akis.pdf"),
            "{}",
            notice.text
        );

        // The format is saved for next time. The name is kept only while
        // Kodevi is open: the next student on a shared computer must not
        // see it.
        let settings = sim.app.settings();
        assert_eq!(settings.disa_aktar.as_deref(), Some("pdf"));
        let written = String::from_utf8(crate::state::to_bytes(&settings)).unwrap();
        assert!(
            !written.contains("Deniz") && !written.contains("9-B"),
            "{written}"
        );
        sim.apply(Message::Flow(F::ExportOpen));
        let again = sim.app.flow.export.clone().unwrap();
        assert_eq!(again.format, Format::Pdf);
        assert_eq!(again.header.name, "Deniz Yılmaz");
        // Vazgeç closes it.
        sim.apply(Message::Flow(F::Cancel));
        assert!(sim.app.flow.export.is_none());

        // A function's diagram gets its name in the file name.
        assert_eq!(
            export_name("toplam.py", None, Format::Png),
            "toplam-akis.png"
        );
        assert_eq!(
            export_name("ödev 3.py", Some("faktoriyel"), Format::Svg),
            "ödev 3-faktoriyel-akis.svg"
        );
        assert_eq!(
            export_name("Adsız 1", None, Format::Pdf),
            "Adsız 1-akis.pdf"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn hizli_dene_runs_one_line_and_keeps_a_short_history() {
        use crate::quick::Outcome;
        use crate::snapshot::simulator::Simulator;

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.apply(Message::SelectBottomTab(BottomTab::HizliDene));
        assert!(sim.app.bottom_open && sim.app.bottom_tab == BottomTab::HizliDene);
        let tried = |sim: &mut Simulator, line: &str| -> Outcome {
            sim.apply(Message::QuickInput(line.into()));
            sim.apply(Message::QuickRun);
            assert!(!sim.app.quick.running);
            assert!(sim.app.quick.input.is_empty());
            let last = sim.app.quick.history.back().unwrap();
            assert_eq!(last.code, line.trim());
            last.outcome.clone()
        };
        assert_eq!(tried(&mut sim, "2 + 3 * 4"), Outcome::Printed("14".into()));
        assert_eq!(
            tried(&mut sim, " 'ş' * 3 "),
            Outcome::Printed("'şşş'".into())
        );
        assert_eq!(tried(&mut sim, "x = 5"), Outcome::Printed(String::new()));
        // Nothing is remembered between lines.
        let Outcome::Error { kind, title, .. } = tried(&mut sim, "x + 1") else {
            panic!("x should be unknown");
        };
        assert_eq!(kind, "NameError");
        assert!(!title.is_empty());
        let Outcome::Error { kind, .. } = tried(&mut sim, "print(1") else {
            panic!("a syntax error");
        };
        assert_eq!(kind, "SyntaxError");
        assert_eq!(tried(&mut sim, "input('ad: ')"), Outcome::WantsInput);
        assert_eq!(tried(&mut sim, "while True: pass"), Outcome::TimedOut);
        // Code that deletes files is not run while the tips are on.
        assert_eq!(
            tried(&mut sim, "import os; os.remove('yok.txt')"),
            Outcome::Risky
        );

        // A line of the history goes back to the box.
        sim.apply(Message::QuickReuse(0));
        assert_eq!(sim.app.quick.input, "2 + 3 * 4");
        sim.apply(Message::QuickClear);
        assert!(sim.app.quick.history.is_empty());
        // A late result is dropped.
        sim.apply(Message::QuickDone(0, "eski".into(), Outcome::TimedOut));
        assert!(sim.app.quick.history.is_empty());
    }
}

#[cfg(test)]
mod speed {
    use std::time::Instant;

    use super::*;

    /// A program of about 200 flowchart symbols.
    fn big_program() -> String {
        (0..29)
            .map(|i| {
                format!(
                    "sayi{i} = int(input(\"Sayı {i}: \"))\ntoplam{i} = 0\n\
                     for k in range(sayi{i}):\n    if k % 2 == 0:\n        \
                     toplam{i} = toplam{i} + k\n    else:\n        print(\"tek\", k)\n\
                     print(\"Toplam:\", toplam{i})\n"
                )
            })
            .collect()
    }

    /// One whole 1366×768 frame of a 200-symbol flowchart, drawn in
    /// software with nothing cached: the worst case of a pan.
    ///
    /// `cargo test --release -p kodevi-ui app::speed -- --ignored --nocapture`
    #[test]
    #[ignore = "timing, run by hand in release mode"]
    fn flowchart_frame_while_panning() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.mode = Mode::Akis;
        let id = app.add_document("buyuk.py".into(), &big_program());
        app.show_document(id);
        let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
            962.0, 488.0,
        ))));
        let nodes = app
            .document(id)
            .and_then(|d| d.flow.current())
            .map_or(0, |(d, _)| d.nodes.len());
        let theme = app.theme();
        let size = iced::Size::new(1366.0, 768.0);
        // The same frame with an empty program: what the rest of the window
        // and the renderer's start cost.
        let mut empty = Kodevi::new(ThemeKind::Gece);
        empty.mode = Mode::Akis;
        let _ = empty.update(Message::NewFile);
        let mut times = Vec::new();
        for _ in 0..20 {
            let t = Instant::now();
            let _ =
                crate::snapshot::draw(empty.view(), &theme, size, 1.0, theme.palette().background);
            times.push(t.elapsed());
        }
        times.sort();
        println!("empty program: median {:?}", times[times.len() / 2]);
        for zoom in [1.0, 0.5, 0.25] {
            let mut times = Vec::new();
            for step in 0..20 {
                let pan = iced::Vector::new(40.0, -(step as f32) * 120.0);
                let _ = app.update(Message::Flow(FlowMessage::View(zoom, pan)));
                let t = Instant::now();
                let _ = crate::snapshot::draw(
                    app.view(),
                    &theme,
                    size,
                    1.0,
                    theme.palette().background,
                );
                times.push(t.elapsed());
            }
            times.sort();
            println!(
                "{nodes} symbols at {:.0} %: median {:?}, worst {:?}",
                zoom * 100.0,
                times[times.len() / 2],
                times[times.len() - 1]
            );
        }
    }
}
