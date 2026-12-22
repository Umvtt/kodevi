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

/// The side panels, opened from the activity bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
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
    /// İz tablosu: one row per step of a program run with F10.
    IzTablosu,
    /// Hızlı dene: one line of Python at a time.
    HizliDene,
}

/// Every screen that can be rendered with `kodevi --snapshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Başlangıç with a few programs in Programlarım.
    Baslangic,
    /// An example program open in the code view, bottom panel visible.
    Kod,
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
    /// The same stop in Kod mode: the step card beside the code.
    KodAdim,
    /// Adım adım çalıştır stopped by an error: the card keeps the values
    /// just before the failing line.
    AkisAdimHata,
    /// A new, empty program as a flowchart: Başla, Bitir and the big
    /// "İlk adımı ekle".
    AkisBos,
    /// A program waiting for an answer to `input()`.
    Girdi,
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
    /// The ☰ menu open over an example shown as a flowchart.
    Menu,
    /// The find and replace bar over an example.
    Bul,
    /// The question after a crash: restore the unsaved work?
    Kurtar,
    /// The command palette over an example, with a word typed.
    Komutlar,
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
    /// Kod önerileri: `in` typed in the code, the list open.
    KodOneri,
    /// Kod önerileri after a dot: what a list can do.
    KodOneriNokta,
    /// The line that says how the call being typed is written.
    KodIpucu,
    /// Kod önerileri under a field of the flowchart's form.
    AkisOneri,
    /// The Alıştırmalar panel: the list, three solved.
    Alistirmalar,
    /// One exercise beside its file, a sample that did not pass, a hint.
    Alistirma,
    /// An exercise solved with the flowchart only, before Koda uygula.
    AlistirmaAkis,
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
    /// A button on the note, if any.
    pub action: Option<NoticeAction>,
}

/// What a note's button does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeAction {
    /// "Geri al" for the program just deleted (D-144).
    Undo,
    /// "Klasörde göster" for a file just saved (D-145).
    Reveal(PathBuf),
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
    /// Başlangıç: delete [`Kodevi::home_delete`]?
    DeleteProgram,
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

/// How long a changed program waits before it saves itself.
pub const AUTOSAVE_DELAY: Duration = Duration::from_millis(1_500);

impl Screen {
    pub const ALL: [Screen; 37] = [
        Screen::Baslangic,
        Screen::Kod,
        Screen::Ayarlar,
        Screen::Akis,
        Screen::AkisEkle,
        Screen::AkisKaydet,
        Screen::AkisAdim,
        Screen::KodAdim,
        Screen::AkisAdimHata,
        Screen::AkisBos,
        Screen::Girdi,
        Screen::IzTablosu,
        Screen::HizliDene,
        Screen::AkisKontrol,
        Screen::AkisKalip,
        Screen::Guncelleme,
        Screen::Menu,
        Screen::Bul,
        Screen::Kurtar,
        Screen::Komutlar,
        Screen::Cikti,
        Screen::Hata,
        Screen::HataDefteri,
        Screen::Duzelt,
        Screen::SonCalisan,
        Screen::Rehber,
        Screen::RehberKart,
        Screen::KodOneri,
        Screen::KodOneriNokta,
        Screen::KodIpucu,
        Screen::AkisOneri,
        Screen::Alistirmalar,
        Screen::Alistirma,
        Screen::AlistirmaAkis,
        Screen::Sunum,
        Screen::Hakkinda,
        Screen::Tanitim,
    ];

    /// The name used on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Screen::Baslangic => "baslangic",
            Screen::Kod => "kod",
            Screen::Ayarlar => "ayarlar",
            Screen::Akis => "akis",
            Screen::AkisEkle => "akis-ekle",
            Screen::AkisKaydet => "akis-kaydet",
            Screen::AkisAdim => "akis-adim",
            Screen::KodAdim => "kod-adim",
            Screen::AkisAdimHata => "akis-adim-hata",
            Screen::AkisBos => "akis-bos",
            Screen::Girdi => "girdi",
            Screen::IzTablosu => "iz-tablosu",
            Screen::HizliDene => "hizli-dene",
            Screen::AkisKontrol => "akis-kontrol",
            Screen::AkisKalip => "akis-kalip",
            Screen::Guncelleme => "guncelleme",
            Screen::Menu => "menu",
            Screen::Bul => "bul",
            Screen::Kurtar => "kurtar",
            Screen::Komutlar => "komutlar",
            Screen::Cikti => "cikti",
            Screen::Hata => "hata",
            Screen::HataDefteri => "hata-defteri",
            Screen::Duzelt => "duzelt",
            Screen::SonCalisan => "son-calisan",
            Screen::Rehber => "rehber",
            Screen::RehberKart => "rehber-kart",
            Screen::KodOneri => "kod-oneri",
            Screen::KodOneriNokta => "kod-oneri-nokta",
            Screen::KodIpucu => "kod-ipucu",
            Screen::AkisOneri => "akis-oneri",
            Screen::Alistirmalar => "alistirmalar",
            Screen::Alistirma => "alistirma",
            Screen::AlistirmaAkis => "alistirma-akis",
            Screen::Sunum => "sunum",
            Screen::Hakkinda => "hakkinda",
            Screen::Tanitim => "tanitim",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }
}

/// The crash of the snapshot scenes: not-hesaplama.py given "doksan" for
/// the second mark.
fn not_hesaplama_error() -> kodevi_runner::PythonError {
    let file = "not-hesaplama.py";
    kodevi_runner::PythonError {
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
    /// What the last run printed, and how it ended.
    pub(crate) output: crate::run::Output,
    /// The program running now, if any.
    pub(crate) running: Option<ActiveRun>,
    /// Programlarım: where new programs are saved without asking.
    pub(crate) programs: Option<crate::programs::Folder>,
    /// Changed programs save themselves (off in tests and snapshots).
    autosave: bool,
    /// Documents whose quiet save is on its way.
    autosave_pending: HashSet<u64>,
    /// The ☰ menu is open.
    pub(crate) menu: bool,
    /// The new name being typed for the program, while renaming.
    pub(crate) rename: Option<String>,
    /// Başlangıç's Programlarım, newest first (read in the background).
    pub(crate) home: Vec<crate::programs::Program>,
    /// A program being renamed on Başlangıç: its file and the typed name.
    pub(crate) home_rename: Option<(PathBuf, String)>,
    /// The program [`Confirm::DeleteProgram`] asks about.
    pub(crate) home_delete: Option<PathBuf>,
    /// The program deleted last: where it went in the bin and where it
    /// came from, for "Geri al" (D-144).
    pub(crate) deleted: Option<(PathBuf, PathBuf)>,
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
    /// Kod önerileri (D-166).
    pub(crate) suggesting: crate::suggesting::Suggesting,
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
    /// When the student last typed into the code, for a run's output
    /// thread (D-163).
    typing: crate::run::Typing,
    /// Adım adım çalıştır: where the program is.
    pub(crate) step: Option<StepView>,
    /// İz tablosu of the last run step by step.
    pub(crate) trace: crate::trace::Trace,
}

/// The names in `after` that are new or hold another value than in
/// `before`.
fn changed_names(
    before: &[kodevi_runner::Variable],
    after: &[kodevi_runner::Variable],
) -> Vec<String> {
    after
        .iter()
        .filter(|v| {
            // The length too: an item added to a long list falls past
            // the shown items, so only the length tells it changed.
            !before.iter().any(|b| {
                b.name == v.name && b.value == v.value && b.kind == v.kind && b.length == v.length
            })
        })
        .map(|v| v.name.clone())
        .collect()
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
    /// Names in `variables` that are new or hold another value than at the
    /// step before, in the same function (D-110).
    pub changed: Vec<String>,
    /// How many steps so far.
    pub count: u32,
    /// Stopped at `line`, waiting for F10.
    pub waiting: bool,
    /// The program ended normally: Bitir is lit.
    pub finished: bool,
    /// The program stopped with an error at `line`; `variables` hold the
    /// values just before that line ran.
    pub crashed: bool,
    /// How many times each line (from 0) has been stopped at so far in
    /// this run, so the card can say "bu satır 3. kez" in a loop (D-156).
    pub visits: std::collections::BTreeMap<usize, u32>,
}

impl StepView {
    /// How many times the run has stopped at `line` so far, this time
    /// included; 0 when not known.
    pub fn visit(&self) -> u32 {
        self.visits.get(&self.line).copied().unwrap_or(0)
    }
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
    /// "Python'un kendi mesajı" is unfolded.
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
    /// Opens a side card (Başlangıç's Alıştırmalar and Hatalarım).
    OpenPanel(Panel),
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
    FileLoaded(PathBuf, Result<Loaded, OpenError>),
    /// Ctrl+S on the active file.
    Save,
    /// Ctrl+Shift+S on the active file.
    SaveAs,
    /// "Python dosyası olarak kaydet (.py)": Farklı kaydet with a `.py` name.
    SaveAsPython,
    SavePathPicked(u64, Option<PathBuf>),
    /// A save finished. The number is the editor's save mark.
    Saved(u64, u64, Result<Saved, String>),
    /// The quiet save of a changed program is due (D-076).
    AutoSave(u64),
    /// ☰: open (true) or close the menu.
    Menu(bool),
    /// A menu item: closes the menu, then does its message.
    MenuPick(Box<Message>),
    /// A click on the program's name in the top bar.
    RenameStart,
    RenameInput(String),
    /// Enter in the name field.
    RenameDone,
    /// Başlangıç's list of programs was read.
    HomeListed(Vec<crate::programs::Program>),
    /// Rename a program on Başlangıç: start, type, Enter.
    HomeRename(PathBuf),
    HomeRenameInput(String),
    HomeRenameDone,
    /// Delete a program on Başlangıç (asks first).
    HomeDelete(PathBuf),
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
    /// Everything that happened in the run since the window last looked,
    /// handled together so the window is laid out once for all of it.
    RunEvents(u64, Vec<kodevi_runner::Event>),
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
    /// Kod önerileri on or off.
    SetSuggestions(bool),
    /// A suggestion was clicked.
    SuggestPick(usize),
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
    /// "Geri al" on the notice of a deleted program.
    UndoDelete,
    /// "Klasörde göster" on the notice of a saved file.
    RevealFile(PathBuf),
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
    SelectBottomTab(BottomTab),
    ToggleBottomPanel,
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
        crate::acilis::mark("boot");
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
            let failed = recovery::failed_last_time(&root);
            let found = recovery::find(&root);
            // Kodevi itself failed last time: say so once. With copies to
            // recover, their window tells the rest (D-161).
            if failed && found.is_empty() {
                app.notice = Some(Notice::info(t!("kurtarma.beklenmedik")));
            }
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
        // Programlarım: changed programs save themselves there (D-076).
        app.autosave = true;
        app.programs = crate::programs::find(app.data_root.as_deref());
        if app.programs.as_ref().is_some_and(|f| f.fallback) && app.notice.is_none() {
            app.notice = Some(Notice::info(t!("programlar.belgeler-yok")));
        }
        tasks.push(app.refresh_home());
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
        crate::acilis::mark("boot-bitti");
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
        if let Some(on) = settings.kod_onerileri {
            self.suggesting.on = on;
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
        // Off unless the student turned it on (D-081); an old "off" stays off.
        self.preview = settings.onizleme == Some(true);
        self.settings_written = settings;
        let session: Session = state::load(&state::session_path(root));
        self.recent = session.son.clone();
        // One program at a time: the one in front last time comes back.
        // (Older sessions list several; a folder they name is not opened.)
        let paths: Vec<PathBuf> = session
            .etkin
            .and_then(|i| session.acik.get(i))
            .or(session.acik.last())
            .cloned()
            .into_iter()
            .collect();
        let active = (!paths.is_empty()).then_some(0);
        self.session_written = session;
        if paths.is_empty() {
            return Task::none();
        }
        self.session_loading = true;
        Task::perform(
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
        )
    }

    fn new(theme: ThemeKind) -> Self {
        Self {
            theme,
            theme_chosen: false,
            panel: None,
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
            bottom_open: false,
            code_size: style::metrics().code_font_size,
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
            preview: false,
            preview_pending: false,
            session_written: Session::default(),
            session_loading: false,
            start_file: None,
            quitting: false,
            editor_config: kodevi_editor::Config::default(),
            palette: None,
            large_pending: None,
            disk_pending: Vec::new(),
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
            typing: crate::run::Typing::default(),
            step: None,
            trace: crate::trace::Trace::default(),
            programs: None,
            autosave: false,
            autosave_pending: HashSet::new(),
            menu: false,
            rename: None,
            home: Vec::new(),
            home_rename: None,
            home_delete: None,
            deleted: None,
            risk_ok: HashSet::new(),
            risk_tips: true,
            suggesting: crate::suggesting::Suggesting::default(),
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
                | Screen::AkisAdimHata
                | Screen::AkisBos
                | Screen::IzTablosu
                | Screen::AkisKontrol
                | Screen::AkisKalip
                | Screen::AkisOneri
                | Screen::Menu
        ) {
            app.mode = Mode::Kod;
        }
        match screen {
            Screen::Baslangic => {
                let folder = PathBuf::from(r"C:\Users\ogrenci\Belgeler\Kodevi");
                let programs = [
                    ("Programım 3", 4),
                    ("Hesap makinesi", 1),
                    ("Tahmin oyunu", 2),
                ];
                app.home = programs
                    .into_iter()
                    .map(|(name, example)| crate::programs::Program {
                        path: folder.join(format!("{name}.kdv")),
                        name: name.to_string(),
                        changed: std::time::SystemTime::UNIX_EPOCH,
                        own: true,
                        picture: crate::programs::picture(crate::examples::all()[example].code),
                    })
                    .collect();
                app.solved = ["selam", "iki-sayi", "tek-cift"]
                    .into_iter()
                    .map(String::from)
                    .collect();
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
            Screen::Menu => {
                let _ = app.update(Message::OpenExample(4));
                let _ = app.update(Message::Menu(true));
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
            Screen::Cikti => {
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
                let error = not_hesaplama_error();
                app.output.push_error(&error.text);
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
                app.output.push_error(&error.text);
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
            Screen::KodOneri => app.type_in_new("sayi = in"),
            Screen::KodOneriNokta => app.type_in_new("adlar = [\"Ece\", \"Can\"]\nadlar."),
            Screen::KodIpucu => {
                app.type_in_new(
                    "toplam = 0\nfor sayi in range(1, 11):\n    toplam = toplam + round(",
                );
            }
            Screen::AkisOneri => {
                app.panel = None;
                let _ = app.update(Message::OpenExample(0));
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
                let _ = app.update(Message::Flow(FlowMessage::Click(None, Some(1))));
                let _ = app.update(Message::Flow(FlowMessage::Choose(FormKind::Karar)));
                let _ = app.update(Message::Flow(FlowMessage::Edit(
                    kodevi_akis::edit::Field::Cond,
                    "to".into(),
                )));
            }
            Screen::Hakkinda => {
                app.panel = Some(Panel::Ayarlar);
                let _ = app.update(Message::AboutOpen);
            }
            Screen::AkisBos => {
                app.panel = None;
                let _ = app.update(Message::NewFileIn(Mode::Akis));
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
            }
            Screen::Girdi => {
                use crate::run::Kind;
                let _ = app.update(Message::OpenExample(1));
                app.output.start();
                app.output.push(Kind::Out, "1. sınav notu: ");
                app.output.typed("85");
                app.output.push(Kind::Out, "2. sınav notu: ");
                app.output.waiting = true;
                // The second `input()` asks (line 4 of the example).
                app.output.asking = Some(3);
                app.output.input = "9".into();
                app.run_target = app.active_document().map(|doc| RunTarget {
                    doc: doc.id,
                    file: PathBuf::from("not-hesaplama.py"),
                    revision: doc.editor.revision(),
                    version: None,
                });
            }
            Screen::Tanitim => {
                // A first start: an empty program shown as a flowchart.
                let _ = app.update(Message::NewFileIn(Mode::Akis));
                // The canvas beside the Akış help card, as the real canvas
                // reports its size on its first frame.
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    1019.0, 698.0,
                ))));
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
            Screen::Ayarlar => {
                // As on an installed Kodevi: updates work and "Kodevi'yi
                // kaldır" is there, the longest Ayarlar a student sees.
                app.panel = Some(Panel::Ayarlar);
                app.update = UpdateState::Idle;
                app.can_uninstall = true;
            }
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
            Screen::AkisAdim | Screen::KodAdim => {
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
                // The fourth turn of the loop in faktoriyel_dongu(5): the
                // step before was the `for` line, with i still 3.
                app.step = Some(StepView {
                    doc: id,
                    line: 4,
                    function: "faktoriyel_dongu".into(),
                    variables: vec![
                        variable("n", "5"),
                        variable("sonuc", "6"),
                        variable("i", "3"),
                    ],
                    changed: Vec::new(),
                    count: 11,
                    waiting: true,
                    finished: false,
                    crashed: false,
                    // Line 6 ran for i = 2 and i = 3 already.
                    visits: [(5, 2), (4, 3)].into_iter().collect(),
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
            Screen::AkisAdimHata => {
                use crate::run::Kind;
                use kodevi_runner::{Event, Exit, Step, Variable};
                app.panel = None;
                let _ = app.update(Message::OpenExample(1));
                let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
                    962.0, 488.0,
                ))));
                let id = app.documents[0].id;
                app.run_target = Some(RunTarget {
                    doc: id,
                    file: PathBuf::from("not-hesaplama.py"),
                    revision: app.documents[0].editor.revision(),
                    version: None,
                });
                app.stepping = true;
                app.output.start();
                app.output.push(Kind::Out, "1. sınav notu: ");
                app.output.typed("85");
                app.output.push(Kind::Out, "2. sınav notu: ");
                app.output.typed("doksan");
                // Stopped before line 4, then F10 and "doksan": float() fails.
                app.step = Some(StepView {
                    doc: id,
                    line: 0,
                    function: String::new(),
                    variables: Vec::new(),
                    changed: Vec::new(),
                    count: 1,
                    waiting: true,
                    finished: false,
                    crashed: false,
                    visits: std::collections::BTreeMap::new(),
                });
                let _ = app.stepped(Step {
                    line: 4,
                    function: "<module>".into(),
                    variables: vec![Variable {
                        name: "sinav1".into(),
                        kind: "float".into(),
                        value: "85.0".into(),
                        length: None,
                    }],
                });
                let generation = app.run_generation;
                let _ = app.run_event(generation, Event::Error(not_hesaplama_error()));
                let _ = app.run_event(
                    generation,
                    Event::Exited(Exit {
                        code: Some(1),
                        elapsed: Duration::from_millis(4_180),
                        stopped: false,
                        memory_limit: false,
                    }),
                );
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
                    (
                        "int('on iki')",
                        Outcome::Error {
                            output: String::new(),
                            title: "'on iki' tam sayıya çevrilemez".into(),
                            kind: "ValueError".into(),
                            unknown: None,
                        },
                    ),
                    ("x = 5", Outcome::Printed(String::new())),
                    (
                        "x * 2",
                        Outcome::Error {
                            output: String::new(),
                            title: "'x' henüz tanımlanmadı".into(),
                            kind: "NameError".into(),
                            unknown: Some("x".into()),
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
                app.can_uninstall = true;
            }
        }
        // A real run opens the card under the program; so does a screen
        // that shows one.
        if app.output.status != crate::run::Status::Idle {
            app.bottom_open = true;
        }
        app
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let busy = crate::acilis::Busy::start(&message);
        let task = self.update_with_message(message);
        busy.finish();
        task
    }

    fn update_with_message(&mut self, message: Message) -> Task<Message> {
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
        if self.autosave {
            task = Task::batch([task, self.schedule_autosave()]);
        }
        task
    }

    /// Starts the quiet save of every changed program that has none on
    /// its way. While the student types, a program is saved at most once
    /// every [`AUTOSAVE_DELAY`].
    fn schedule_autosave(&mut self) -> Task<Message> {
        let due: Vec<u64> = self
            .documents
            .iter()
            .filter(|d| d.is_modified() && !self.autosave_pending.contains(&d.id))
            .map(|d| d.id)
            .collect();
        let mut tasks = Vec::new();
        for id in due {
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            let spawned = std::thread::Builder::new()
                .name("kodevi-kaydet".to_string())
                .spawn(move || {
                    std::thread::sleep(AUTOSAVE_DELAY);
                    let _ = sender.send(());
                });
            if spawned.is_ok() {
                self.autosave_pending.insert(id);
                tasks.push(Task::perform(receiver, move |_| Message::AutoSave(id)));
            }
        }
        Task::batch(tasks)
    }

    /// Finds Programlarım again when its folder went away while Kodevi was
    /// open (deleted, or Belgeler moved), and says so once when that means
    /// the fallback folder.
    fn check_programs(&mut self) {
        let Some(current) = self.programs.clone() else {
            return;
        };
        if current.path.is_dir() {
            return;
        }
        self.programs = crate::programs::recheck(&current, self.data_root.as_deref());
        if !current.fallback && self.programs.as_ref().is_some_and(|f| f.fallback) {
            self.notice = Some(Notice::info(t!("programlar.belgeler-yok")));
        }
    }

    /// Gives a program that has no file yet one in Programlarım. Returns
    /// whether it has a file now.
    fn give_path(&mut self, id: u64) -> bool {
        self.check_programs();
        let Some(folder) = self.programs.as_ref().map(|f| f.path.clone()) else {
            return self.document(id).is_some_and(|d| d.path.is_some());
        };
        let taken: Vec<PathBuf> = self
            .documents
            .iter()
            .filter(|d| d.id != id)
            .filter_map(|d| d.path.clone())
            .collect();
        let Some(doc) = self.document_mut(id) else {
            return false;
        };
        if doc.path.is_some() {
            return true;
        }
        let path = crate::programs::free_path(&folder, &doc.name, &taken);
        doc.name = files::display_name(&path);
        doc.path = Some(path);
        doc.example = None;
        doc.stamp = None;
        true
    }

    /// Gives a program a new name. A program with a file is renamed on
    /// disk; one without a file keeps the name for its first save.
    fn rename_program(&mut self, id: u64, typed: &str) {
        let Some(doc) = self.document(id) else {
            return;
        };
        match doc.path.clone() {
            Some(old) => {
                self.rename_path(&old, typed);
            }
            None => {
                let typed = typed.trim();
                if !typed.is_empty() {
                    let name = files::save_name(&crate::programs::clean(typed), false, false);
                    if let Some(doc) = self.document_mut(id) {
                        doc.name = name;
                    }
                }
            }
        }
    }

    /// Renames a program's file, keeping its extension, and follows it in
    /// an open program and the recent list. Says why when it cannot.
    fn rename_path(&mut self, old: &std::path::Path, typed: &str) -> Option<PathBuf> {
        let typed = typed.trim();
        let current = crate::programs::stem(&files::display_name(old));
        if typed.is_empty() || typed == current {
            return None;
        }
        let clean = crate::programs::clean(typed);
        let extension = old
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_else(|| files::KDV.to_string());
        let new = old.with_file_name(format!("{clean}.{extension}"));
        if new.exists() && !same_file(&new, old) {
            self.notice = Some(Notice::error(t!("ust.ad-var", ad = clean)));
            return None;
        }
        if let Err(error) = std::fs::rename(old, &new)
            && old.exists()
        {
            self.notice = Some(Notice::error(t!(
                "ust.ad-degismedi",
                hata = crate::reason::io(&error)
            )));
            return None;
        }
        self.recent.retain(|p| p != old);
        for doc in &mut self.documents {
            if doc.path.as_deref() == Some(old) {
                doc.name = files::display_name(&new);
                doc.path = Some(new.clone());
            }
        }
        self.remember(&new);
        Some(new)
    }

    /// Reads Başlangıç's list of programs in the background.
    fn refresh_home(&mut self) -> Task<Message> {
        if self.autosave {
            self.save_all_now();
        }
        self.check_programs();
        let folder = self.programs.as_ref().map(|f| f.path.clone());
        let recent = self.recent.clone();
        in_background(
            "programlar",
            move || Ok(crate::programs::list(folder.as_deref(), &recent)),
            |listed| Message::HomeListed(listed.unwrap_or_default()),
        )
    }

    /// Deletes the program [`Confirm::DeleteProgram`] asked about: it is
    /// closed if open, and its file moves to a bin in Kodevi's data folder
    /// (D-078).
    fn delete_program(&mut self) -> Task<Message> {
        let Some(path) = self.home_delete.take() else {
            return Task::none();
        };
        let open: Vec<u64> = self
            .documents
            .iter()
            .filter(|d| d.path.as_ref() == Some(&path))
            .map(|d| d.id)
            .collect();
        for id in open {
            self.close_document(id);
        }
        let bin = match (&self.data_root, &self.programs) {
            (Some(root), _) => root.join(crate::programs::BIN),
            (None, Some(folder)) => folder.path.join(crate::programs::BIN),
            (None, None) => return Task::none(),
        };
        let name = crate::programs::stem(&files::display_name(&path));
        match crate::programs::delete(&path, &bin) {
            Ok(target) => {
                self.recent.retain(|p| *p != path);
                self.deleted = Some((target, path));
                self.notice = Some(Notice {
                    action: Some(NoticeAction::Undo),
                    ..Notice::info(t!("baslangic.silindi", ad = name))
                });
            }
            Err(error) => {
                self.notice = Some(Notice::error(t!(
                    "baslangic.silinemedi",
                    ad = name,
                    hata = crate::reason::io(&error)
                )));
            }
        }
        self.refresh_home()
    }

    /// Puts the program deleted last back where it was (D-144).
    fn undo_delete(&mut self) -> Task<Message> {
        self.notice = None;
        let Some((from, to)) = self.deleted.take() else {
            return Task::none();
        };
        let name = crate::programs::stem(&files::display_name(&to));
        self.notice = Some(match crate::programs::restore(&from, &to) {
            Ok(()) => Notice::info(t!("baslangic.geri-geldi", ad = name)),
            Err(error) => Notice::error(t!(
                "baslangic.geri-alinamadi",
                ad = name,
                hata = crate::reason::io(&error)
            )),
        });
        self.refresh_home()
    }

    /// One program at a time: before another program comes to the front,
    /// the others are saved and closed. One that cannot be saved stays
    /// open behind, and closing Kodevi asks about it.
    fn leave_others(&mut self, keep: Option<u64>) {
        if self.autosave {
            self.save_all_now();
        }
        let gone: Vec<u64> = self
            .documents
            .iter()
            .filter(|d| Some(d.id) != keep && !d.is_modified())
            .map(|d| d.id)
            .collect();
        for id in gone {
            self.close_document(id);
        }
    }

    /// Saves every changed program now and waits for it (closing Kodevi).
    /// Returns whether everything is saved.
    fn save_all_now(&mut self) -> bool {
        let ids: Vec<u64> = self
            .documents
            .iter()
            .filter(|d| d.is_modified())
            .map(|d| d.id)
            .collect();
        for id in ids {
            if !self.give_path(id) {
                continue;
            }
            let Some(doc) = self.document_mut(id) else {
                continue;
            };
            let Some(path) = doc.path.clone() else {
                continue;
            };
            let (text, mark) = doc.editor.begin_save();
            let result = iced::futures::executor::block_on(files::save(
                path,
                text,
                doc.encoding,
                doc.line_ending,
            ));
            if let Ok(saved) = result {
                doc.editor.finish_save(mark);
                doc.stamp = Some(saved.stamp);
            }
        }
        !self.documents.iter().any(Document::is_modified)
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
            Message::OpenPanel(panel) => {
                if panel == Panel::Alistirmalar {
                    self.exercise_list = true;
                }
                self.panel = Some(panel);
            }
            Message::TogglePanel(panel) => {
                self.panel = if self.panel == Some(panel) {
                    None
                } else {
                    Some(panel)
                };
                // The Rehber opens ready to search, so it works without the
                // mouse (Enter then opens the first match).
                if self.panel == Some(Panel::Rehber) && self.guide_entry.is_none() {
                    return iced::widget::operation::focus(crate::view::guide::input_id());
                }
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
            Message::ShowWelcome => {
                match self.tabs.iter().position(|t| *t == Tab::Welcome) {
                    Some(index) => self.active_tab = index,
                    None => {
                        self.tabs.insert(0, Tab::Welcome);
                        self.active_tab = 0;
                    }
                }
                return self.refresh_home();
            }
            Message::HomeListed(programs) => self.home = programs,
            Message::HomeRename(path) => {
                let name = files::display_name(&path);
                self.home_rename = Some((path, crate::programs::stem(&name)));
                return iced::widget::operation::focus(crate::view::home_rename_id());
            }
            Message::HomeRenameInput(typed) => {
                if let Some((_, name)) = &mut self.home_rename {
                    *name = typed;
                }
            }
            Message::HomeRenameDone => {
                if let Some((path, typed)) = self.home_rename.take() {
                    self.rename_path(&path, &typed);
                    return self.refresh_home();
                }
            }
            Message::HomeDelete(path) => {
                self.home_rename = None;
                self.home_delete = Some(path);
                self.confirm = Some(Confirm::DeleteProgram);
            }
            Message::NewFileIn(mode) => {
                self.mode = mode;
                return self.update_inner(Message::NewFile);
            }
            Message::NewFile if self.programs.is_some() => {
                self.check_programs();
                let folder = self
                    .programs
                    .as_ref()
                    .map(|f| f.path.clone())
                    .unwrap_or_default();
                let taken: Vec<PathBuf> = self
                    .documents
                    .iter()
                    .map(|d| d.path.clone().unwrap_or_else(|| folder.join(&d.name)))
                    .collect();
                let name = crate::programs::new_name(&folder, &taken);
                self.add_document(format!("{name}.{}", files::KDV), "");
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
            Message::Editor(id, action) if self.suggestion_key(id, &action) => {
                self.hover = None;
                self.typing.typed();
            }
            Message::Editor(id, action) => {
                self.hover = None;
                if action.is_edit() {
                    self.typing.typed();
                }
                if matches!(action, Action::Type(_)) {
                    crate::acilis::key_typed();
                }
                let size = self.code_size;
                if let Some(doc) = self.documents.iter_mut().find(|d| d.id == id) {
                    let follow = follow(&action);
                    apply_action(doc, action, CodeMetrics::new(size));
                    match follow {
                        Follow::Typed(text) => self.suggesting.typed(doc, &text),
                        Follow::Deleted => self.suggesting.deleted(doc),
                        Follow::Asked => self.suggesting.asked(doc),
                        Follow::Nothing => self.suggesting.moved(),
                    }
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
            Message::FilePicked(Some(path)) | Message::FileDropped(path) => {
                return self.open_path(path);
            }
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
            Message::SaveAsPython => {
                if let Some(id) = self.active_document().map(|d| d.id) {
                    return self.save_as(id, true);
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
            Message::Saved(id, mark, result) => {
                crate::acilis::mark("kaydedildi");
                return self.saved(id, mark, result);
            }
            Message::Menu(open) => self.menu = open,
            Message::MenuPick(message) => {
                self.menu = false;
                return self.update_inner(*message);
            }
            Message::RenameStart => {
                if let Some(doc) = self.active_document() {
                    self.rename = Some(crate::programs::stem(&doc.name));
                    return iced::widget::operation::focus(crate::view::rename_id());
                }
            }
            Message::RenameInput(typed) => self.rename = Some(typed),
            Message::RenameDone => {
                if let (Some(typed), Some(id)) =
                    (self.rename.take(), self.active_document().map(|d| d.id))
                {
                    self.rename_program(id, &typed);
                }
            }
            Message::AutoSave(id) => {
                self.autosave_pending.remove(&id);
                let waiting = self.disk_pending.iter().any(|(d, _)| *d == id)
                    || matches!(self.confirm, Some(Confirm::DiskChanged));
                if self.autosave
                    && !waiting
                    && self.document(id).is_some_and(Document::is_modified)
                    && self.give_path(id)
                {
                    return self.save(id, false);
                }
            }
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
                Some(Confirm::DeleteProgram) => return self.delete_program(),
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
                Some(Confirm::DeleteProgram) => self.home_delete = None,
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
            Message::RunEvents(generation, events) => {
                let tasks: Vec<_> = events
                    .into_iter()
                    .map(|event| self.run_event(generation, event))
                    .collect();
                return Task::batch(tasks);
            }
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
                return self.check_disk();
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
            Message::SetSuggestions(on) => {
                self.suggesting.close();
                self.suggesting.on = on;
            }
            Message::SuggestPick(index) => {
                self.pick_suggestion(Some(index));
                return crate::code_view::focus_editor();
            }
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
            Message::UndoDelete => return self.undo_delete(),
            Message::RevealFile(path) => {
                self.notice = None;
                if let Err(error) = crate::about::reveal(&path) {
                    self.notice = Some(Notice::error(t!(
                        "bildirim.gosterilemedi",
                        hata = crate::reason::io(&error)
                    )));
                }
            }
            Message::Escape if self.suggestion_escape() => {}
            Message::Escape if self.menu => self.menu = false,
            Message::Escape if self.rename.is_some() => self.rename = None,
            Message::Escape if self.home_rename.is_some() => self.home_rename = None,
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
                if self.menu {
                    self.menu = false;
                    return Task::none();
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
                    // The save card and a Hazır kalıp close first, like
                    // their Vazgeç; the form under a kalıp stays open.
                    if self.flow.export.take().is_some() || self.flow.template.take().is_some() {
                        return Task::none();
                    }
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
            Message::CloseTab(index) => return self.request_close(index),
            Message::CloseActiveTab => return self.request_close(self.active_tab),
            Message::SelectBottomTab(tab) => {
                self.bottom_tab = tab;
                self.bottom_open = true;
                if tab == BottomTab::HizliDene {
                    return iced::widget::operation::focus(crate::view::quick_input_id());
                }
            }
            Message::ToggleBottomPanel => self.bottom_open = !self.bottom_open,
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
                    Some(
                        Confirm::Quit
                        | Confirm::Uninstall
                        | Confirm::About
                        | Confirm::DeleteProgram,
                    ) => Message::ConfirmCancel,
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
            Message::FocusNext if self.suggesting.field.is_some() => {
                return self.field_pick(None);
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
                    if result.as_ref().is_ok_and(crate::exercise::Report::solved) {
                        self.solved.insert(open.id.clone());
                    }
                    open.checking = false;
                    open.result = Some(result);
                }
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
                        hata = crate::reason::io(&error)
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
                                        .map_err(|e| crate::reason::io(&e))
                                })
                                .map(|_| path)
                        },
                        Message::CodeImageSaved,
                    );
                }
            }
            Message::CodeImageSaved(result) => {
                self.notice = Some(match result {
                    Ok(path) => Notice {
                        action: Some(NoticeAction::Reveal(path.clone())),
                        ..Notice::info(t!("kod-resmi.kaydedildi", ad = files::display_name(&path)))
                    },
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
                // unsaved work must be on disk before that. Programs are
                // saved as on a normal close, so the new version does not
                // open with "Kodevi geçen sefer düzgün kapanmadı" (D-130).
                if self.autosave {
                    self.save_all_now();
                }
                self.sync_state();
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
                crate::acilis::mark("kapatma-istegi");
                if self.autosave && !self.quitting {
                    self.save_all_now();
                }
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
                crate::acilis::mark("guncelleme-hazir");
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
        crate::acilis::mark("kapanis");
        match &self.updater {
            Some(updater) if updater.pending().is_some() => {
                crate::acilis::mark(match updater.apply_after_exit() {
                    Ok(()) => "kapanis-guncelleme-basladi",
                    Err(_) => "kapanis-guncelleme-hatasi",
                });
            }
            Some(_) => crate::acilis::mark("kapanis-guncelleme-yok"),
            None => crate::acilis::mark("kapanis-guncelleyici-yok"),
        }
        iced::exit()
    }

    /// Closes a tab, first asking about unsaved changes.
    fn request_close(&mut self, index: usize) -> Task<Message> {
        if let Some(Tab::Document(id)) = self.tabs.get(index).copied()
            && self.document(id).is_some_and(Document::is_modified)
        {
            // Programs save themselves: closing saves first, never asks.
            if self.autosave && self.give_path(id) {
                self.close_after_save = Some(id);
                return self.save(id, false);
            }
            self.active_tab = index;
            self.confirm = Some(Confirm::CloseTab(id));
            return Task::none();
        }
        self.close_tab(index);
        Task::none()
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
                self.notice = Some(Notice::info(t!("dosya.karisik-satir-sonu", ad = name)));
            }
        }
    }

    /// Saves a document; asks where first when it has no file yet or when
    /// `ask` is set (Farklı kaydet).
    fn save(&mut self, id: u64, ask: bool) -> Task<Message> {
        if !ask && self.autosave {
            self.give_path(id);
        }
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
            _ => self.save_as(id, false),
        }
    }

    /// Asks where to save. A new program is offered as `.kdv`, a `.py`
    /// file that was opened keeps `.py`, and `python` asks for `.py`.
    fn save_as(&mut self, id: u64, python: bool) -> Task<Message> {
        if !files::HAS_DIALOGS {
            self.notice = Some(Notice::error(t!("dosya.pencere-yok")));
            return Task::none();
        }
        let Some(doc) = self.document(id) else {
            return Task::none();
        };
        let opened_python = doc.path.as_deref().is_some_and(files::is_python);
        let name = files::save_name(&doc.name, python, opened_python);
        let folder = doc
            .path
            .as_ref()
            .and_then(|p| p.parent().map(PathBuf::from))
            .or_else(|| self.last_folder.clone());
        Task::perform(files::pick_save_path(name, folder), move |path| {
            Message::SavePathPicked(id, path)
        })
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
                doc.line_ending = saved.line_ending;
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
        let name = if [".py", ".kdv"].iter().any(|e| doc.name.ends_with(e)) {
            doc.name.clone()
        } else {
            files::save_name(&doc.name, false, false)
        };
        let text = doc.editor.rope().to_string();
        let folder = self.run_folder().join("kopya");
        let path = folder.join(name);
        match std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&path, text)) {
            Ok(()) => self.start_run(id, path),
            Err(e) => {
                self.cannot_run(t!("calistir.baslamadi", hata = crate::reason::io(&e)).to_string());
                Task::none()
            }
        }
    }

    /// Explains a crash and opens its card over the failing line.
    fn crashed(&mut self, error: &kodevi_runner::PythonError) {
        let Some(target) = self.run_target.clone() else {
            return;
        };
        // The student's files: the program's own folder.
        let folder = target.file.parent().map(PathBuf::from);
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
        crate::acilis::mark(&format!("hata-karti-{}", card.rule));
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
        // The card opens below the line: give it the room under the line.
        doc.show_line_at_top(line.saturating_sub(1), CodeMetrics::new(size));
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
                self.cannot_run(t!("calistir.baslamadi", hata = crate::reason::io(&e)).to_string());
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
                crate::acilis::mark("program-basladi");
                self.output.start();
                self.bottom_open = true;
                self.bottom_tab = BottomTab::Cikti;
                self.running = Some(ActiveRun { run });
                // A program prints one line at a time; what it printed is
                // handed over in groups (run::gathered), so the window is
                // not laid out again for every line and stays free for keys.
                Task::run(
                    crate::run::gathered(events, self.typing.clone()),
                    move |events| Message::RunEvents(generation, events),
                )
            }
            Err(e) => {
                self.cannot_run(t!("calistir.baslamadi", hata = crate::reason::io(&e)).to_string());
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
        let changed = self
            .step
            .as_ref()
            .filter(|before| count > 1 && before.function == step.function)
            .map(|before| changed_names(&before.variables, &step.variables))
            .unwrap_or_default();
        let mut visits = self
            .step
            .as_ref()
            .filter(|_| count > 1)
            .map(|before| before.visits.clone())
            .unwrap_or_default();
        *visits.entry(line).or_insert(0) += 1;
        self.step = Some(StepView {
            doc: target.doc,
            line,
            function: step.function,
            variables: step.variables,
            changed,
            count,
            waiting: true,
            finished: false,
            crashed: false,
            visits,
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
                // The step card stands beside the code; the cursor follows.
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
            Event::WaitingForInput { line } => {
                crate::acilis::mark("program-girdi-bekliyor");
                self.output.waiting = true;
                self.output.asking = line.and_then(|l| (l as usize).checked_sub(1));
                self.show_asking();
                // The answer is typed under the output.
                self.bottom_open = true;
                self.bottom_tab = BottomTab::Cikti;
                return iced::widget::operation::focus(crate::view::output_input_id());
            }
            Event::Error(error) => {
                self.output.push_error(&error.text);
                self.crashed(&error);
                self.output.error = Some(error);
            }
            Event::LongRunning => self.output.long_running = !self.output.waiting,
            Event::Step(step) => return self.stepped(step),
            Event::Exited(exit) => {
                self.running = None;
                let stepped = std::mem::replace(&mut self.stepping, false);
                // A program run step by step that ended normally lights
                // Bitir. One that crashed, also after Sonuna kadar, shows
                // the card at the failing line with the values at that
                // moment, so the student can see why (the error cards send
                // them there; D-100, D-101). Stopped, the card goes away.
                let finished = exit.code == Some(0)
                    && !exit.stopped
                    && !exit.memory_limit
                    && self.output.error.is_none();
                let crashed =
                    stepped && !exit.stopped && !exit.memory_limit && self.output.error.is_some();
                if crashed {
                    let at_error = self.crash_step();
                    self.step = at_error.or_else(|| {
                        let mut step = self.step.take()?;
                        step.crashed = true;
                        step.waiting = false;
                        Some(step)
                    });
                } else {
                    match &mut self.step {
                        Some(step) if finished => {
                            step.finished = true;
                            step.waiting = false;
                            step.variables.clear();
                        }
                        _ => self.step = None,
                    }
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
                crate::acilis::mark(match self.output.status {
                    Status::Finished(_) => "program-bitti-tamam",
                    Status::Stopped => "program-bitti-durduruldu",
                    Status::OutOfMemory => "program-bitti-bellek",
                    _ => "program-bitti-hata",
                });
            }
        }
        Task::none()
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
            kod_onerileri: (!self.suggesting.on).then_some(false),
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
            onizleme: self.preview.then_some(true),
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
            klasor: None,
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
            && self.document(open.doc).is_some()
        {
            let doc = open.doc;
            self.show_document(doc);
            return;
        }
        // An exercise worked on before goes on from its saved program.
        let saved = self
            .programs
            .as_ref()
            .map(|f| f.path.join(format!("{id}.{}", files::KDV)))
            .filter(|p| p.is_file())
            .and_then(|p| Some((std::fs::read_to_string(&p).ok()?, p)));
        let doc = match saved {
            Some((text, path)) => {
                let doc = self.add_document(format!("{id}.kdv"), &text);
                if let Some(d) = self.document_mut(doc) {
                    d.path = Some(path);
                }
                doc
            }
            None => self.add_document(format!("{id}.kdv"), &exercise.starting_code()),
        };
        self.exercise_generation += 1;
        self.exercise = Some(crate::exercise::Open {
            id: id.to_string(),
            doc,
            hints: 0,
            checking: false,
            drawing: false,
            result: None,
        });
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
                .map_err(|e| t!("calistir.baslamadi", hata = crate::reason::io(&e)))?;
            let file = folder
                .join("alistirma")
                .join(format!("{}.kdv", exercise.id));
            std::fs::create_dir_all(folder.join("alistirma"))
                .and_then(|()| std::fs::write(&file, &source))
                .map_err(|e| t!("calistir.baslamadi", hata = crate::reason::io(&e)))?;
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
            std::fs::create_dir_all(&folder)
                .map_err(|e| t!("calistir.baslamadi", hata = crate::reason::io(&e)))?;
            let wrapper = kodevi_runner::write_wrapper(&folder)
                .map_err(|e| t!("calistir.baslamadi", hata = crate::reason::io(&e)))?;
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
        self.leave_others(None);
        self.rename = None;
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
        let title = self.title_text();
        crate::acilis::title(&title);
        title
    }

    fn title_text(&self) -> String {
        match self.active() {
            Tab::Welcome => t!("uygulama.ad").to_string(),
            Tab::Document(_) => match self.active_document() {
                // No "●" for unsaved work: Kodevi saves by itself, and a
                // title that changes with every save made the window
                // stop for keys on the Windows runner (D-164).
                Some(doc) => format!("{} — {}", doc.name, t!("uygulama.ad")),
                None => t!("uygulama.ad").to_string(),
            },
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        crate::acilis::first_view();
        let busy = crate::acilis::Busy::named("Gorunum");
        let view = crate::olcum::timed(crate::view::workbench(self));
        busy.finish();
        view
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
    if modifiers.shift() && latin == Some('a') {
        return Some(Message::Flow(FlowMessage::ToggleMode));
    }
    if modifiers.shift() && latin == Some('z') {
        return Some(Message::Flow(FlowMessage::Redo));
    }
    if modifiers.shift() {
        let panel = match latin? {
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
        (Some('z'), _) => Some(Message::Flow(FlowMessage::Undo)),
        (Some('y'), _) => Some(Message::Flow(FlowMessage::Redo)),
        _ => None,
    }
}

impl Notice {
    pub fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: true,
            action: None,
        }
    }

    pub fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: false,
            action: None,
        }
    }
}

/// Applies one code-view action to a document and keeps the cursor in view.
/// What Kod önerileri does after an action in the code.
enum Follow {
    Typed(String),
    Deleted,
    Asked,
    Nothing,
}

fn follow(action: &Action) -> Follow {
    match action {
        Action::Type(text) => Follow::Typed(text.clone()),
        Action::Command(Command::Backspace) => Follow::Deleted,
        Action::Command(Command::Suggest) => Follow::Asked,
        _ => Follow::Nothing,
    }
}

/// Kod önerileri (see [`crate::suggesting`]).
impl Kodevi {
    /// A new program with `code` typed into it, for the pictures.
    fn type_in_new(&mut self, code: &str) {
        let _ = self.update(Message::NewFile);
        let Some(id) = self.active_document().map(|d| d.id) else {
            return;
        };
        let lines = code.split_inclusive('\n');
        for line in lines {
            // Whole lines at once, as pasted; the last one key by key.
            if line.ends_with('\n') {
                let _ = self.update(Message::Editor(id, Action::Paste(line.to_string())));
                continue;
            }
            for c in line.chars() {
                let _ = self.update(Message::Editor(id, Action::Type(c.to_string())));
            }
        }
    }

    /// Whether suggestions may be on screen: the code is what the student
    /// looks at, with nothing over it.
    pub(crate) fn suggestions_shown(&self) -> bool {
        self.mode == Mode::Kod
            && self.bar.is_none()
            && !self.menu
            && self.rename.is_none()
            && self.palette.is_none()
            && self.confirm.is_none()
    }

    /// Uses a key for the open list: Tab and Enter pick, ↑ and ↓ move.
    /// False when the key is for the code.
    fn suggestion_key(&mut self, id: u64, action: &Action) -> bool {
        let Action::Command(command) = action else {
            return false;
        };
        let shown = self.suggestions_shown();
        let Some(doc) = self.documents.iter().find(|d| d.id == id) else {
            return false;
        };
        let Some(open) = self
            .suggesting
            .open
            .as_ref()
            .filter(|o| shown && o.fits(doc))
        else {
            return false;
        };
        match command {
            Command::Tab => self.pick_suggestion(None),
            Command::Newline if open.enter_picks() => self.pick_suggestion(None),
            Command::Move(kodevi_editor::Motion::Down, false) => self.suggesting.step(true),
            Command::Move(kodevi_editor::Motion::Up, false) => self.suggesting.step(false),
            _ => return false,
        }
        true
    }

    fn pick_suggestion(&mut self, index: Option<usize>) {
        let size = self.code_size;
        let Some(id) = self.suggesting.open.as_ref().map(|o| o.doc) else {
            return;
        };
        if let Some(doc) = self.documents.iter_mut().find(|d| d.id == id) {
            self.suggesting.pick(doc, index);
            doc.reveal_cursor(CodeMetrics::new(size));
        }
    }

    /// Esc closes what is suggested first. False when nothing is.
    fn suggestion_escape(&mut self) -> bool {
        if self.mode == Mode::Akis {
            return self.suggesting.escape(None);
        }
        let shown = self.suggestions_shown();
        let doc = match self.active() {
            Tab::Document(id) => self.documents.iter().find(|d| d.id == id),
            Tab::Welcome => None,
        };
        self.suggesting.escape(doc.filter(|_| shown))
    }

    /// Writes a suggestion into the flowchart field it was made for.
    fn field_pick(&mut self, index: Option<usize>) -> Task<Message> {
        let form = &mut self.flow.form;
        let picked = self.suggesting.field_pick(index, |field| {
            form.as_mut().map(|form| form.field_mut(field).clone())
        });
        let (Some((field, text, cursor)), Some(form)) = (picked, form) else {
            return Task::none();
        };
        *form.field_mut(field) = text;
        form.error = None;
        let id = crate::view::flow::field_id(field);
        Task::batch([
            iced::widget::operation::focus(id.clone()),
            iced::widget::operation::move_cursor_to(id, cursor),
        ])
    }
}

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
            // Handled by the app after this.
            Command::Suggest => {}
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

/// The flowchart mode (see [`crate::flow`]).
impl Kodevi {
    fn flow_update(&mut self, message: FlowMessage) -> Task<Message> {
        // A field's suggestions last only while the field is typed in.
        if !matches!(
            message,
            FlowMessage::Edit(..)
                | FlowMessage::FieldPick(_)
                | FlowMessage::Move(_)
                | FlowMessage::Resized(_)
        ) {
            self.suggesting.field = None;
        }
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
                    doc.flow.placed(zoom, pan);
                }
            }
            FlowMessage::Resized(size) => {
                if let Some(doc) = self.active_document_mut() {
                    doc.flow.resized(size);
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
                let active = self.active();
                if let Some(form) = &mut self.flow.form {
                    let old = std::mem::replace(form.field_mut(field), text.clone());
                    form.error = None;
                    if let Tab::Document(id) = active
                        && let Some(doc) = self.documents.iter().find(|d| d.id == id)
                    {
                        self.suggesting.field_edited(field, &old, &text, doc);
                    }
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
            FlowMessage::FieldPick(index) => return self.field_pick(Some(index)),
            // ↑ and ↓ choose among a field's suggestions first.
            FlowMessage::Move(step) if self.suggesting.field_step(step > 0) => {}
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
                    // A homework title reads better without ".py" (D-128).
                    let name = std::path::Path::new(&doc.name)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&doc.name);
                    Some(match diagram.function {
                        None => name.to_string(),
                        Some(_) => format!("{name} · {}", diagram.title),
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
                    self.notice = Some(Notice {
                        action: Some(NoticeAction::Reveal(path.clone())),
                        ..Notice::info(t!("disa-aktar.kaydedildi", ad = files::display_name(&path)))
                    });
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
        crate::acilis::mark(match mode {
            Mode::Akis => "gorunum-akis",
            Mode::Kod => "gorunum-kod",
        });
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

    /// The step card of a program run step by step that crashed: at the
    /// failing line of the program that ran, with its frame's variables
    /// when the error happened. None when the error is not in that file
    /// (a syntax error, another file).
    fn crash_step(&self) -> Option<StepView> {
        let target = self.run_target.as_ref()?;
        let crash = self.crash.as_ref()?;
        let (doc, _) = crash.doc?;
        if doc != target.doc || crash.card.file_path.is_empty() {
            return None;
        }
        let error = self.output.error.as_ref()?;
        let frame = error
            .frames
            .iter()
            .rev()
            .find(|f| f.file == crash.card.file_path && f.line == crash.card.line)?;
        Some(StepView {
            doc,
            line: usize::try_from(frame.line).ok()?.checked_sub(1)?,
            function: frame.function.clone(),
            variables: frame.variables.clone(),
            changed: Vec::new(),
            count: self.step.as_ref().map_or(0, |s| s.count),
            waiting: false,
            finished: false,
            crashed: true,
            visits: std::collections::BTreeMap::new(),
        })
    }

    /// Adım adım çalıştır on this document.
    pub(crate) fn step_here(&self, doc: &Document) -> Option<&StepView> {
        self.step.as_ref().filter(|s| s.doc == doc.id)
    }

    /// The line of `doc` whose `input()` the running program waits on,
    /// while the text is still the one that runs.
    pub(crate) fn asking_line(&self, doc: &Document) -> Option<usize> {
        if !self.output.waiting {
            return None;
        }
        let target = self.run_target.as_ref()?;
        if target.doc != doc.id || target.revision != doc.editor.revision() {
            return None;
        }
        self.output
            .asking
            .filter(|&line| line < doc.editor.len_lines())
    }

    /// Brings the line that asks for input into view, in the code or as its
    /// symbol in the flowchart. While stepping, the step already showed it.
    fn show_asking(&mut self) {
        if self.step.is_some() {
            return;
        }
        let Some(doc) = self.active_document() else {
            return;
        };
        let Some(line) = self.asking_line(doc) else {
            return;
        };
        let id = doc.id;
        match self.mode {
            Mode::Akis => {
                let found = doc
                    .flow
                    .chart
                    .as_ref()
                    .and_then(|chart| chart.node_at_line(line));
                if let Some((diagram, node)) = found
                    && let Some(doc) = self.document_mut(id)
                {
                    if doc.flow.diagram != diagram {
                        doc.flow.diagram = diagram;
                        doc.flow.view = None;
                    }
                    doc.flow.reveal(node);
                }
            }
            Mode::Kod => {
                let size = self.code_size;
                if let Some(doc) = self.document_mut(id) {
                    doc.show_line(line, CodeMetrics::new(size));
                }
            }
        }
    }

    /// The flowchart symbol of the line that asks for input, in the
    /// diagram on show.
    pub(crate) fn asking_node(&self, doc: &Document) -> Option<usize> {
        if doc.flow.stale {
            return None;
        }
        let line = self.asking_line(doc)?;
        let (diagram, node) = doc.flow.chart.as_ref()?.node_at_line(line)?;
        (diagram == doc.flow.diagram).then_some(node)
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
/// Whether two paths are the same file (on Windows, `a.kdv` and `A.kdv`).
fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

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
                    kodevi_editor::file::save(&path, &bytes).map_err(|e| crate::reason::io(&e))
                })
                .map(|_| path);
            let _ = sender.send(result);
        });
    if spawned.is_err() {
        return Task::done(Message::Flow(FlowMessage::Exported(Err(
            crate::internal_problem(),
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
            crate::internal_problem(),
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

    /// Going round a loop step by step, the card counts how many times
    /// the run came to the line it stopped at (D-156).
    #[test]
    fn a_step_counts_the_times_its_line_comes_round() {
        use kodevi_runner::Step;
        let mut app = Kodevi::for_screen(ThemeKind::Gece, Screen::KodAdim);
        assert_eq!(app.step.as_ref().map(StepView::visit), Some(3));
        let step = |line: u32| Step {
            line,
            function: "faktoriyel_dongu".into(),
            variables: Vec::new(),
        };
        let _ = app.stepped(step(5));
        assert_eq!(app.step.as_ref().map(StepView::visit), Some(4));
        let _ = app.stepped(step(6));
        assert_eq!(app.step.as_ref().map(StepView::visit), Some(4));
        let _ = app.stepped(step(7));
        assert_eq!(app.step.as_ref().map(StepView::visit), Some(1));
    }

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

    /// A save that fails says why in Turkish words, never the system's
    /// English ones, and the work stays in the editor, not saved (D-160).
    #[test]
    fn a_failed_save_says_why_in_turkish_and_keeps_the_work() {
        let dir = std::env::temp_dir().join(format!("kodevi-ui-kayit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ödev.py");
        std::fs::write(&path, "x = 1\n").unwrap();
        let mut app = Kodevi::new(ThemeKind::Gece);
        let loaded = iced::futures::executor::block_on(files::load(path.clone()));
        let _ = app.update(Message::FileLoaded(path.clone(), loaded));
        let id = app.active_document().unwrap().id;
        let _ = app.update(Message::Editor(id, Action::Type("y = 2\n".into())));
        // The folder is gone by the time the save runs.
        std::fs::remove_dir_all(&dir).unwrap();
        let (text, mark) = app.document_mut(id).unwrap().editor.begin_save();
        let saved = iced::futures::executor::block_on(files::save(
            path.clone(),
            text,
            kodevi_editor::encoding::Encoding::Utf8,
            kodevi_editor::encoding::LineEnding::Lf,
        ));
        let _ = app.update(Message::Saved(id, mark, saved));
        let notice = app.notice.as_ref().expect("a notice");
        assert!(notice.error);
        assert!(notice.text.contains("kaydedilemedi"), "{}", notice.text);
        assert!(
            !notice.text.contains("os error") && !notice.text.contains("No such"),
            "{}",
            notice.text
        );
        assert!(app.document(id).unwrap().is_modified());
        assert!(
            app.document(id)
                .unwrap()
                .editor
                .rope()
                .to_string()
                .contains("y = 2")
        );
    }

    #[test]
    fn escape_closes_the_menu_and_the_flowchart_cards() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        let esc =
            |sim: &mut Simulator| sim.key(Key::Named(key::Named::Escape), Modifiers::empty(), None);
        let _ = sim.app.update(Message::OpenExample(0));
        let _ = sim.app.update(Message::Menu(true));
        esc(&mut sim);
        assert!(!sim.app.menu, "Esc closes the ☰ menu");

        let _ = sim.app.update(Message::Flow(FlowMessage::ExportOpen));
        assert!(sim.app.flow.export.is_some());
        esc(&mut sim);
        assert!(sim.app.flow.export.is_none(), "Esc closes the save card");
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
        // One program is open at a time, so each case opens its own file.
        let open = |app: &mut Kodevi, path: &PathBuf| {
            let loaded = iced::futures::executor::block_on(files::load(path.clone()));
            let _ = app.update(Message::FileLoaded(path.clone(), loaded));
            app.documents
                .iter()
                .find(|d| d.path.as_ref() == Some(path))
                .unwrap()
                .id
        };
        let check = |app: &Kodevi| {
            let files: Vec<_> = app
                .documents
                .iter()
                .filter_map(|d| Some((d.id, d.path.clone()?, d.stamp?)))
                .collect();
            iced::futures::executor::block_on(files::check_disk(files))
        };

        // Unchanged here: reloaded quietly. New text has another length, so
        // the stamp differs even with a coarse clock.
        let ida = open(&mut app, &a);
        std::fs::write(&a, "x = 22\n").unwrap();
        let changes = check(&app);
        assert_eq!(changes.len(), 1);
        let _ = app.update(Message::DiskChecked(changes));
        let doc_a = app.document(ida).unwrap();
        assert_eq!(doc_a.editor.rope().to_string(), "x = 22\n");
        assert!(!doc_a.is_modified());
        assert!(app.confirm.is_none());

        // Deleted: unsaved now, with a notice.
        let idc = open(&mut app, &c);
        std::fs::remove_file(&c).unwrap();
        let _ = app.update(Message::DiskChecked(check(&app)));
        assert!(app.document(idc).unwrap().is_modified());
        assert!(app.notice.as_ref().is_some_and(|n| n.error));

        // Changed here too: asked.
        let _ = app.update(Message::DismissNotice);
        let idb = open(&mut app, &b);
        let _ = app.update(Message::Editor(idb, Action::Type("# benim ".into())));
        std::fs::write(&b, "y = 333\n").unwrap();
        let _ = app.update(Message::DiskChecked(check(&app)));
        assert_eq!(app.confirm, Some(Confirm::DiskChanged));
        assert_eq!(app.active(), Tab::Document(idb));
        let _ = app.update(Message::ConfirmCancel);
        assert!(app.confirm.is_none());
        let doc_b = app.document(idb).unwrap();
        assert!(doc_b.editor.rope().to_string().starts_with("# benim "));
        assert!(doc_b.is_modified());
        // The same change is not asked about again.
        assert!(check(&app).iter().all(|c| c.0 != idb));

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

    /// Events handled together keep their order: the lines, then the end.
    #[test]
    fn run_events_handled_together_keep_their_order() {
        use crate::run::Status;
        use kodevi_runner::{Event, Exit};

        let mut app = Kodevi::new(ThemeKind::Gece);
        app.output.start();
        let generation = app.run_generation;
        let mut events: Vec<_> = (0..500).map(|i| Event::Output(format!("{i}\n"))).collect();
        events.push(Event::Exited(Exit {
            code: Some(0),
            elapsed: Duration::from_millis(30),
            stopped: false,
            memory_limit: false,
        }));
        let _ = app.update(Message::RunEvents(generation, events));
        let lines: Vec<String> = app
            .output
            .all_lines()
            .map(|line| line.pieces.iter().map(|(_, t)| t.as_str()).collect())
            .collect();
        assert_eq!(lines.len(), 500);
        assert_eq!(lines[0], "0");
        assert_eq!(lines[499], "499");
        assert_eq!(
            app.output.status,
            Status::Finished(Duration::from_millis(30))
        );
        assert!(app.running.is_none());
        // Another run's batch changes nothing.
        let _ = app.update(Message::RunEvents(
            generation + 1,
            vec![Event::Output("eski\n".into())],
        ));
        assert_eq!(app.output.all_lines().count(), 500);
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
        let _ = sim
            .app
            .update(event(Event::WaitingForInput { line: Some(1) }));
        assert!(sim.app.output.waiting);
        // The line that asks is lit (round 57).
        let asking = |sim: &Simulator| {
            let doc = sim.app.active_document().unwrap();
            sim.app.asking_line(doc)
        };
        assert_eq!(asking(&sim), Some(0));
        let _ = sim.app.update(Message::RunInput("Ayşe".into()));
        let _ = sim.app.update(Message::RunInputSubmit);
        assert!(!sim.app.output.waiting);
        assert_eq!(asking(&sim), None, "the answer ends the asking");
        assert_eq!(sim.app.output.lines.len(), 1, "the answer ends the line");
        // A line the runner could not tell, or one past the text, lights
        // nothing.
        let _ = sim.app.update(event(Event::WaitingForInput { line: None }));
        assert_eq!(asking(&sim), None);
        let _ = sim
            .app
            .update(event(Event::WaitingForInput { line: Some(9) }));
        assert_eq!(asking(&sim), None);
        let _ = sim.app.update(Message::RunInput(String::new()));
        let _ = sim.app.update(Message::RunInputSubmit);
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

        // Esc closes the card; Hata Defteri's row opens it again.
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
    fn an_exercise_opens_and_kontrol_et_marks_it_solved() {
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
        assert_eq!(sim.app.active_document().unwrap().name, "iki-sayi.kdv");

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
        // Another exercise gets its own file, in place of this one.
        sim.apply(Message::ExerciseOpen("selam".into()));
        assert_eq!(sim.app.tabs.len(), tabs);
        assert_eq!(sim.app.active_document().unwrap().name, "selam.kdv");

        // A late result from an older Kontrol et is dropped.
        sim.apply(Message::ExerciseChecked(0, Err("eski".into())));
        assert!(sim.app.exercise.as_ref().unwrap().result.is_none());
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
    fn baslangic_lists_renames_and_deletes_programs() {
        use crate::snapshot::simulator::Simulator;

        let root = crate::recovery::tests::temp_root("baslangic");
        let folder = root.join("Kodevi");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("Programım 1.kdv"), "print(1)\n").unwrap();
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(folder.join("Oyun.kdv"), "x = input()\nprint(x)\n").unwrap();
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.data_root = Some(root.clone());
        app.programs = Some(crate::programs::Folder {
            path: folder.clone(),
            fallback: false,
        });
        let mut sim = Simulator::new(app);

        // Newest first, each with a picture.
        sim.apply(Message::ShowWelcome);
        let names: Vec<&str> = sim.app.home.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Oyun", "Programım 1"]);
        assert!(sim.app.home.iter().all(|p| p.picture.is_some()));

        // Rename: the file and the open program follow.
        sim.apply(Message::OpenRecent(folder.join("Oyun.kdv")));
        let id = sim.app.active_document().unwrap().id;
        sim.apply(Message::ShowWelcome);
        sim.apply(Message::HomeRename(folder.join("Oyun.kdv")));
        sim.apply(Message::HomeRenameInput("Tahmin: oyunu".into()));
        sim.apply(Message::HomeRenameDone);
        assert!(folder.join("Tahmin oyunu.kdv").exists());
        assert!(!folder.join("Oyun.kdv").exists());
        assert_eq!(sim.app.document(id).unwrap().name, "Tahmin oyunu.kdv");
        assert!(sim.app.home.iter().any(|p| p.name == "Tahmin oyunu"));
        // A taken name is refused with a note.
        sim.apply(Message::HomeRename(folder.join("Tahmin oyunu.kdv")));
        sim.apply(Message::HomeRenameInput("Programım 1".into()));
        sim.apply(Message::HomeRenameDone);
        assert!(folder.join("Tahmin oyunu.kdv").exists());
        assert!(sim.app.notice.as_ref().is_some_and(|n| n.error));

        // Delete asks first; Vazgeç keeps it, Sil moves it to the bin and
        // closes it.
        sim.apply(Message::HomeDelete(folder.join("Tahmin oyunu.kdv")));
        assert_eq!(sim.app.confirm, Some(Confirm::DeleteProgram));
        sim.apply(Message::ConfirmCancel);
        assert!(folder.join("Tahmin oyunu.kdv").exists());
        sim.apply(Message::HomeDelete(folder.join("Tahmin oyunu.kdv")));
        sim.apply(Message::ConfirmDiscard);
        assert!(!folder.join("Tahmin oyunu.kdv").exists());
        assert!(
            root.join(crate::programs::BIN)
                .join("Tahmin oyunu.kdv")
                .exists()
        );
        assert!(sim.app.document(id).is_none());
        let names: Vec<&str> = sim.app.home.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Programım 1"]);

        // "Geri al" on the note puts it back (D-144).
        assert!(
            sim.app
                .notice
                .as_ref()
                .is_some_and(|n| n.action == Some(NoticeAction::Undo))
        );
        sim.apply(Message::UndoDelete);
        assert!(folder.join("Tahmin oyunu.kdv").exists());
        assert!(
            !root
                .join(crate::programs::BIN)
                .join("Tahmin oyunu.kdv")
                .exists()
        );
        assert!(
            sim.app
                .notice
                .as_ref()
                .is_some_and(|n| !n.error && n.action.is_none())
        );
        let mut names: Vec<&str> = sim.app.home.iter().map(|p| p.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["Programım 1", "Tahmin oyunu"]);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn programs_save_themselves_into_programlarim() {
        use crate::snapshot::simulator::Simulator;

        let root = crate::recovery::tests::temp_root("programlarim");
        let folder = root.join("Kodevi");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("Programım 1.kdv"), "print(1)\n").unwrap();
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.programs = Some(crate::programs::Folder {
            path: folder.clone(),
            fallback: false,
        });
        let mut sim = Simulator::new(app);

        // A new program gets the first free number, and no file until
        // something is written in it.
        sim.apply(Message::NewFile);
        sim.kod_modu();
        let id = sim.app.active_document().unwrap().id;
        assert_eq!(sim.app.document(id).unwrap().name, "Programım 2.kdv");
        assert!(!folder.join("Programım 2.kdv").exists());
        sim.type_text("print('merhaba')");
        assert!(sim.app.document(id).unwrap().is_modified());

        // The quiet save writes it there, without a dialog.
        sim.app.autosave = true;
        sim.apply(Message::AutoSave(id));
        let doc = sim.app.document(id).unwrap();
        assert!(!doc.is_modified());
        assert_eq!(doc.path.as_ref(), Some(&folder.join("Programım 2.kdv")));
        assert_eq!(
            std::fs::read_to_string(folder.join("Programım 2.kdv")).unwrap(),
            "print('merhaba')"
        );

        // A changed example becomes the student's own program.
        sim.app.autosave = false;
        sim.apply(Message::OpenExample(0));
        let example = sim.app.active_document().unwrap().id;
        sim.ctrl("a");
        sim.type_text("print(2)");
        sim.app.autosave = true;
        sim.apply(Message::AutoSave(example));
        let saved = folder.join("toplam-1-n.kdv");
        assert_eq!(
            sim.app.document(example).unwrap().path.as_ref(),
            Some(&saved)
        );
        assert_eq!(std::fs::read_to_string(&saved).unwrap(), "print(2)");

        // "Yeniden başlat ve güncelle" saves too (D-130).
        sim.app.autosave = false;
        sim.ctrl("a");
        sim.type_text("print(4)");
        sim.app.autosave = true;
        let _ = sim.app.update(Message::RestartToUpdate);
        assert_eq!(std::fs::read_to_string(&saved).unwrap(), "print(4)");

        // Closing Kodevi saves what changed and asks nothing.
        sim.app.autosave = false;
        sim.ctrl("a");
        sim.type_text("print(3)");
        sim.app.autosave = true;
        let _ = sim
            .app
            .update(Message::CloseRequested(window::Id::unique()));
        assert_eq!(sim.app.confirm, None);
        assert_eq!(std::fs::read_to_string(&saved).unwrap(), "print(3)");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_exercise_goes_on_from_its_saved_program() {
        let root = crate::recovery::tests::temp_root("alistirma-devam");
        let id = crate::exercise::built_in()[0].id.as_str();
        std::fs::write(root.join(format!("{id}.kdv")), "print('yarım')\n").unwrap();
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.programs = Some(crate::programs::Folder {
            path: root.clone(),
            fallback: false,
        });
        let _ = app.update(Message::ExerciseOpen(id.to_string()));
        let doc = app.active_document().unwrap();
        assert_eq!(doc.editor.rope().to_string(), "print('yarım')\n");
        assert_eq!(doc.path.as_ref(), Some(&root.join(format!("{id}.kdv"))));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_kdv_program_opens_runs_saves_and_comes_back_like_a_py_one() {
        use crate::snapshot::simulator::Simulator;
        use kodevi_runner::{Event, Step, Variable};

        let root = crate::recovery::tests::temp_root("kdv");
        let file = root.join("hesap makinesi.kdv");
        // Opening never runs it, even when it would write a file.
        std::fs::write(
            &file,
            "open('silinmesin.txt', 'w').write('x')\r\nprint('tamam')\r\n",
        )
        .unwrap();
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.data_root = Some(root.clone());
        app.recovery = Some(Recovery::start(&root).unwrap());
        app.start_file = Some(file.clone());
        app.session_loading = true;
        let mut sim = Simulator::new(app);
        sim.apply(Message::SessionLoaded(Vec::new(), None));
        let doc = sim.app.active_document().expect("the file is open");
        assert_eq!(doc.path.as_ref(), Some(&file));
        assert_eq!(doc.name, "hesap makinesi.kdv");
        assert!(matches!(sim.app.output.status, crate::run::Status::Idle));
        assert!(!root.join("silinmesin.txt").exists());
        assert!(sim.app.recent.contains(&file), "a recent file");

        // Çalıştır works, and the last working version is kept.
        sim.kod_modu();
        sim.apply(Message::Run);
        assert!(
            matches!(sim.app.output.status, crate::run::Status::Finished(_)),
            "{:?}",
            sim.app.output.status
        );
        assert!(root.join("silinmesin.txt").exists());

        // A crash opens the card on its line of the .kdv file.
        sim.ctrl("a");
        sim.type_text("notlar = [1, 2]\nprint(notlar[5])");
        let id = sim.app.active_document().unwrap().id;
        sim.apply(Message::Run);
        let crash = sim.app.crash.clone().expect("the crash was explained");
        assert_eq!(crash.card.line, 2);
        assert!(crash.last_working);
        // Running saved it first: UTF-8 without a BOM and with LF line
        // ends, though the file came with CRLF.
        let bytes = std::fs::read(&file).unwrap();
        assert_eq!(bytes, "notlar = [1, 2]\nprint(notlar[5])".as_bytes());
        // Son çalışan sürüme dön brings back the version that worked.
        sim.apply(Message::LastWorkingPreview);
        assert_eq!(sim.app.confirm, Some(Confirm::LastWorking));
        sim.apply(Message::LastWorkingApply);
        let text = sim.app.document(id).unwrap().editor.rope().to_string();
        assert_eq!(
            text.replace("\r\n", "\n"),
            "open('silinmesin.txt', 'w').write('x')\nprint('tamam')\n"
        );

        // Adım adım and İz tablosu work on it too (saved first, so the
        // step run starts at once; its events are sent by hand below).
        sim.apply(Message::Save);
        let _ = sim.app.update(Message::Step);
        assert!(sim.app.running.is_some());
        let generation = sim.app.run_generation;
        let _ = sim.app.update(Message::RunEvent(
            generation,
            Event::Step(Step {
                line: 1,
                function: "<module>".into(),
                variables: vec![Variable {
                    name: "n".into(),
                    kind: "int".into(),
                    value: "3".into(),
                    length: None,
                }],
            }),
        ));
        assert_eq!(sim.app.trace.rows.len(), 1);
        let _ = sim.app.update(Message::Stop);
        let _ = sim.app.update(Message::RunEvent(
            generation,
            Event::Exited(kodevi_runner::Exit {
                code: None,
                elapsed: Duration::from_millis(10),
                stopped: true,
                memory_limit: false,
            }),
        ));
        assert!(sim.app.running.is_none());

        // Unsaved changes wait in a recovery copy under the .kdv name.
        sim.type_text("# değişti");
        drop(sim);
        let found = crate::recovery::tests::find_after_crash(&root);
        assert!(
            found.files.iter().any(|f| f.meta.name == "hesap makinesi.kdv"
                && f.meta.path.as_ref() == Some(&file)),
            "{:?}",
            found.files.iter().map(|f| &f.meta.name).collect::<Vec<_>>()
        );
        let _ = std::fs::remove_dir_all(root);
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

    /// When a card opens beside the flowchart or the window gets smaller,
    /// the symbol last brought into view stays in view (D-162).
    #[test]
    fn the_shown_symbol_stays_in_view_when_the_chart_gets_smaller() {
        let mut app = Kodevi::for_screen(ThemeKind::Gece, Screen::Akis);
        let in_view = |app: &Kodevi, node: usize| {
            let doc = app.active_document().unwrap();
            let (_, layout) = doc.flow.current().unwrap();
            let b = layout.boxes.iter().find(|b| b.node == node).unwrap();
            let (zoom, pan) = doc.flow.transform();
            let (w, h) = (doc.flow.size.width, doc.flow.size.height);
            let (x, y) = (pan.x + b.x * zoom, pan.y + b.y * zoom);
            x >= 0.0 && y >= 0.0 && x + b.w * zoom <= w && y + b.h * zoom <= h
        };
        let node = {
            let doc = app.active_document().unwrap();
            let (_, layout) = doc.flow.current().unwrap();
            layout
                .boxes
                .iter()
                .max_by(|a, b| (a.x + a.w).total_cmp(&(b.x + b.w)))
                .unwrap()
                .node
        };
        app.active_document_mut().unwrap().flow.reveal(node);
        assert!(in_view(&app, node));
        let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
            300.0, 220.0,
        ))));
        assert!(
            in_view(&app, node),
            "still in view after the chart got smaller"
        );
        // Once the student moves the view, a new size leaves it alone.
        let _ = app.update(Message::Flow(FlowMessage::View(
            1.0,
            iced::Vector::new(5000.0, 0.0),
        )));
        let _ = app.update(Message::Flow(FlowMessage::Resized(iced::Size::new(
            280.0, 220.0,
        ))));
        assert_eq!(app.active_document().unwrap().flow.transform().1.x, 5000.0);
    }

    /// The error card's Düzelt and an exercise's Kontrol et are in the F1
    /// list too, so neither needs the mouse (D-161).
    #[test]
    fn duzelt_and_kontrol_et_are_in_the_command_list() {
        let mut app = Kodevi::for_screen(ThemeKind::Gece, Screen::Duzelt);
        let first = |app: &Kodevi, q: &str| {
            crate::palette::filtered(app, q)
                .first()
                .map(|e| (e.label.to_string(), e.message.clone()))
        };
        // The preview is open: the command applies it.
        let (label, message) = first(&app, "düzelt").expect("a command");
        assert_eq!(label, t!("komut.duzelt-uygula"));
        let _ = app.update(Message::CrashFixCancel);
        let (label, message_preview) = first(&app, "düzelt").expect("a command");
        assert_eq!(label, t!("komut.duzelt"));
        let _ = app.update(message_preview);
        let _ = app.update(message);
        let doc = app.active_document().unwrap();
        assert!(doc.editor.rope().to_string().contains("if not_ >= 50:"));

        let exercise = Kodevi::for_screen(ThemeKind::Gece, Screen::Alistirma);
        assert!(first(&exercise, "kontrol").is_some_and(|(l, _)| l == t!("komut.kontrol-et")));
        assert!(
            first(&Kodevi::new(ThemeKind::Gece), "kontrol")
                .is_none_or(|(l, _)| l != t!("komut.kontrol-et"))
        );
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
        assert!(crate::palette::filtered(&sim.app, "hizli dene").is_empty());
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

        // Buttons cannot take the keyboard, so their actions are here
        // (D-060, D-088): Hızlı dene, the bottom card; İz tablosu only
        // once a step run has rows.
        let run = |sim: &mut Simulator, words: &str| {
            let entry = crate::palette::filtered(&sim.app, words)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("no command for {words}"));
            sim.apply(entry.message);
        };
        assert!(crate::palette::filtered(&sim.app, "iz tablosu").is_empty());
        run(&mut sim, "hizli dene");
        assert!(sim.app.bottom_open && sim.app.bottom_tab == BottomTab::HizliDene);
        run(&mut sim, "alttaki kart");
        assert!(!sim.app.bottom_open);
        run(&mut sim, "alttaki kart");
        assert!(sim.app.bottom_open);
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

    /// The flowchart's homework title is the program's name without ".py"
    /// (D-128).
    #[test]
    fn the_export_title_leaves_out_the_extension() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::OpenExample(0));
        let _ = app.update(Message::Flow(FlowMessage::ExportOpen));
        let title = &app.flow.export.as_ref().expect("export form").header.title;
        assert!(!title.ends_with(".py"), "{title}");
        assert_eq!(format!("{title}.py"), app.active_document().unwrap().name);
    }

    /// Replace warns when some matches are written differently (D-127).
    #[test]
    fn replace_names_matches_written_another_way() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::NewFile);
        let id = app.documents[0].id;
        let _ = app.update(Message::Editor(
            id,
            Action::Type("sayi = 1\nprint(\"sayı\", sayi)".into()),
        ));
        let _ = app.update(Message::FindOpen(true));
        let _ = app.update(Message::FindQuery("sayi".into()));
        let loose = |app: &Kodevi| {
            let Some(crate::find::Bar::Find(find)) = &app.bar else {
                panic!("no find bar");
            };
            crate::find::loose_matches(app.active_document().unwrap(), find)
        };
        assert_eq!(loose(&app), Some((1, "sayı".to_string())));
        // With Aa on, only the exact word matches, so there is no warning.
        let _ = app.update(Message::FindToggle(crate::find::FindOption::CaseSensitive));
        assert_eq!(loose(&app), None);
    }

    /// F1 has "Kodevi'yi kapat", which goes the way of the window's ×.
    #[test]
    fn the_command_list_can_close_kodevi() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::NewFile);
        let id = app.documents[0].id;
        let _ = app.update(Message::Editor(id, Action::Type("x".into())));
        let close = crate::palette::filtered(&app, "çık")
            .into_iter()
            .next()
            .expect("a command for çık");
        assert_eq!(close.label, t!("komut.kapat"));
        let _ = app.update(close.message);
        assert_eq!(app.confirm, Some(Confirm::Quit));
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
        sim.apply(Message::TogglePanel(Panel::Alistirmalar));
        assert_eq!(sim.app.panel, Some(Panel::Alistirmalar));
        sim.click(150.0, 400.0);
        let before = text(&sim);
        sim.type_text("x");
        assert_eq!(text(&sim), before);

        // While a question is open, typing does not reach the text, and Esc
        // closes the question.
        sim.click(900.0, 500.0);
        sim.apply(Message::CloseRequested(window::Id::unique()));
        assert_eq!(sim.app.confirm, Some(Confirm::Quit));
        sim.type_text("y");
        assert_eq!(text(&sim), before);
        sim.key(Key::Named(key::Named::Escape), Modifiers::empty(), None);
        assert_eq!(sim.app.confirm, None);
        assert_eq!(text(&sim), before);
    }

    /// Kod önerileri with the real keyboard and mouse (D-166).
    #[test]
    fn suggestions_finish_a_word() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        let id = sim.app.documents[0].id;
        let text = |sim: &Simulator| sim.app.document(id).unwrap().editor.rope().to_string();
        let press = |sim: &mut Simulator, named: key::Named| {
            sim.key(Key::Named(named), Modifiers::empty(), None);
        };
        let open = |sim: &Simulator| {
            let doc = sim.app.document(id).unwrap();
            let open = sim.app.suggesting.open.as_ref()?;
            open.fits(doc)
                .then(|| open.found.items[open.selected].name.clone())
        };

        // Tab finishes the word, with the cursor between the brackets.
        sim.type_text("sayi = in");
        assert_eq!(open(&sim).as_deref(), Some("input"));
        press(&mut sim, key::Named::ArrowDown);
        assert_eq!(open(&sim).as_deref(), Some("int"));
        press(&mut sim, key::Named::Tab);
        assert_eq!(text(&sim), "sayi = int()");
        assert_eq!(open(&sim), None);
        assert!(sim.app.suggesting.hint.is_some(), "int(değer) is explained");
        // One Ctrl+Z puts back what was typed.
        sim.ctrl("z");
        assert_eq!(text(&sim), "sayi = in");
        sim.ctrl("y");
        sim.type_text("inp");
        press(&mut sim, key::Named::Enter);
        assert_eq!(text(&sim), "sayi = int(input())");
        press(&mut sim, key::Named::End);
        press(&mut sim, key::Named::Enter);

        // Enter after a word typed in full is a new line, not a pick.
        sim.type_text("sayilar = sayi\nbreak\n");
        assert_eq!(text(&sim), "sayi = int(input())\nsayilar = sayi\nbreak\n");

        // Esc closes the list and nothing else; typing on opens it again.
        sim.type_text("pr");
        assert!(open(&sim).is_some());
        press(&mut sim, key::Named::Escape);
        assert_eq!(open(&sim), None);
        press(&mut sim, key::Named::Tab);
        assert!(text(&sim).ends_with("\npr  "), "Tab indents again");
        for _ in 0..2 {
            press(&mut sim, key::Named::Backspace);
        }
        sim.type_text("i");
        assert_eq!(open(&sim).as_deref(), Some("print"));
        // Moving away closes it.
        press(&mut sim, key::Named::Home);
        assert_eq!(open(&sim), None);
        press(&mut sim, key::Named::End);

        // Ctrl+Space asks for it; a click on a row picks that one and the
        // keyboard stays in the code.
        sim.key(Key::Named(key::Named::Space), Modifiers::CTRL, None);
        assert_eq!(open(&sim).as_deref(), Some("print"));
        let doc = sim.app.document(id).unwrap();
        let m = CodeMetrics::new(sim.app.code_size);
        let bottom = 58.0 + m.padding + 4.0 * m.line_height;
        assert_eq!(doc.editor.len_lines(), 4);
        sim.click(150.0, bottom + 20.0);
        assert!(text(&sim).ends_with("\nprint()"), "{}", text(&sim));
        sim.type_text("5");
        assert!(text(&sim).ends_with("\nprint(5)"), "{}", text(&sim));

        // Nothing opens in a text, with several cursors, or when it is off.
        press(&mut sim, key::Named::End);
        sim.type_text("\nx = 'in");
        assert_eq!(open(&sim), None);
        press(&mut sim, key::Named::End);
        press(&mut sim, key::Named::Enter);
        sim.apply(Message::SetSuggestions(false));
        assert_eq!(sim.app.settings().kod_onerileri, Some(false));
        sim.type_text("pri");
        assert_eq!(open(&sim), None);
        sim.apply(Message::SetSuggestions(true));
        assert_eq!(sim.app.settings().kod_onerileri, None);
        sim.type_text("n");
        assert_eq!(open(&sim).as_deref(), Some("print"));
        // An open find bar moves the code, so the list waits.
        sim.ctrl("f");
        assert!(!sim.app.suggestions_shown());
    }

    /// The list stays inside the code view: over the line near the bottom.
    #[test]
    fn suggestions_open_over_the_line_near_the_bottom() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        let id = sim.app.documents[0].id;
        sim.type_text(&"\n".repeat(60));
        sim.type_text("pr");
        sim.key(Key::Named(key::Named::Tab), Modifiers::empty(), None);
        let text = sim.app.document(id).unwrap().editor.rope().to_string();
        assert!(text.ends_with("print()"));
        // Click where the list's first row is when it opens over the line.
        sim.type_text("in");
        let doc = sim.app.document(id).unwrap();
        let m = CodeMetrics::new(sim.app.code_size);
        let top = 58.0 + m.padding + 60.0 * m.line_height - doc.scroll.y;
        assert!(top > 500.0, "the cursor is near the bottom: {top}");
        sim.click(200.0, top - 120.0);
        let text = sim.app.document(id).unwrap().editor.rope().to_string();
        assert!(text.ends_with("print(input())"), "{:?}", &text[60..]);
    }

    /// The flowchart's fields suggest the program's own names.
    #[test]
    fn flowchart_fields_suggest_names() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};
        use kodevi_akis::edit::Field;

        let mut sim = Simulator::new(Kodevi::for_screen(ThemeKind::Gece, Screen::AkisOneri));
        let names = |sim: &Simulator| -> Vec<String> {
            sim.app
                .suggesting
                .field
                .iter()
                .flat_map(|f| f.items.iter().map(|i| i.name.clone()))
                .collect()
        };
        let cond = |sim: &Simulator| sim.app.flow.form.as_ref().unwrap().cond.clone();
        assert_eq!(names(&sim), ["toplam"]);
        sim.key(Key::Named(key::Named::Tab), Modifiers::empty(), None);
        assert_eq!(cond(&sim), "toplam");
        assert!(names(&sim).is_empty());
        // The field has the keyboard, with its cursor after the word.
        sim.type_text(" > n and to");
        assert_eq!(cond(&sim), "toplam > n and to");
        assert_eq!(names(&sim), ["toplam"]);
        sim.key(Key::Named(key::Named::Escape), Modifiers::empty(), None);
        assert!(names(&sim).is_empty());
        assert!(sim.app.flow.form.is_some(), "Esc closed only the names");
        // A question is a sentence, not code.
        let _ = sim.app.update(Message::Flow(FlowMessage::Edit(
            Field::Question,
            "top".into(),
        )));
        assert!(names(&sim).is_empty());
        // The place for a name offers names only.
        let _ = sim
            .app
            .update(Message::Flow(FlowMessage::Edit(Field::Var, "i".into())));
        assert!(!names(&sim).contains(&"if".to_string()));
    }

    #[test]
    fn typing_in_a_new_file() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::NewFile);
        let _ = app.update(Message::NewFile);
        // One program at a time: the untouched first one closes.
        let names: Vec<&str> = app.documents.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["adsız-2.kdv"]);
        let id = app.documents[0].id;
        for text in ["if x", ":"] {
            let _ = app.update(Message::Editor(id, Action::Type(text.into())));
        }
        let _ = app.update(Message::Editor(id, Action::Command(Command::Newline)));
        let _ = app.update(Message::Editor(id, Action::Type("ş".into())));
        let doc = app.document(id).unwrap();
        assert_eq!(doc.editor.rope().to_string(), "if x:\n    ş");
        assert!(doc.is_modified());
        // The title stays the same while typing and saving (D-164).
        assert_eq!(app.title(), format!("adsız-2.kdv — {}", t!("uygulama.ad")));
    }

    #[test]
    fn presentation_mode_is_one_key_and_leaves_the_settings_alone() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.panel = Some(Panel::Rehber);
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
        assert_eq!(app.panel, Some(Panel::Rehber));
    }

    #[test]
    fn the_rehber_opens_ready_to_search_and_enter_shows_the_first_match() {
        use crate::snapshot::simulator::Simulator;
        use iced::keyboard::{Key, Modifiers, key};

        let mut sim = Simulator::new(Kodevi::new(ThemeKind::Gece));
        sim.ctrl("n");
        sim.kod_modu();
        let id = sim.app.documents[0].id;
        sim.key(
            Key::Character("r".into()),
            Modifiers::CTRL | Modifiers::SHIFT,
            None,
        );
        assert_eq!(sim.app.panel, Some(Panel::Rehber));
        // Typing goes to the search field, not to the code.
        sim.type_text("range");
        assert_eq!(sim.app.guide_query, "range");
        assert_eq!(sim.app.document(id).unwrap().editor.rope().to_string(), "");
        sim.key(Key::Named(key::Named::Enter), Modifiers::empty(), None);
        let first = crate::guide::search("range")[0];
        assert_eq!(sim.app.guide_entry, Some(first));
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
        assert!(!sim.app.preview_shown(), "off by default in Kod mode");
        sim.apply(Message::PreviewToggle);
        assert!(sim.app.preview_shown());
        assert_eq!(sim.app.settings().onizleme, Some(true));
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
        assert_eq!(sim.app.settings().onizleme, None);
        sim.type_text("y");
        assert!(!current(&sim));
        sim.apply(Message::PreviewToggle);
        assert!(current(&sim), "shown again, up to date at once");
        assert_eq!(sim.app.settings().onizleme, Some(true));

        // Sunum modu shows only code and output.
        sim.apply(Message::TogglePresentation);
        assert!(!sim.app.preview_shown());
    }

    #[test]
    fn a_large_files_preview_waits_for_a_pause() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        app.preview = true;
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
        app.preview = true;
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

        // An empty program offers the big "+ İlk adımı ekle", which opens
        // the same form as the "+" on the arrow, and goes away once the
        // program has a step.
        let offers = |sim: &Simulator| {
            crate::view::flow::offers_first_step(&sim.app, sim.app.document(id).unwrap())
        };
        assert!(offers(&sim));

        // Başla → + → Bitir: the "+" adds an input step.
        sim.apply(Message::Flow(F::Click(None, Some(0))));
        assert!(!offers(&sim), "not while the form is open");
        sim.apply(Message::Flow(F::Choose(FormKind::Girdi)));
        sim.apply(Message::Flow(F::Edit(Field::Var, "yas".into())));
        sim.apply(Message::Flow(F::Edit(
            Field::Question,
            "Kaç yaşındasın? ".into(),
        )));
        sim.apply(Message::Flow(F::SetNumber(Some(NumberKind::Int))));
        sim.apply(Message::Flow(F::Apply));
        assert_eq!(text(&sim), "yas = int(input(\"Kaç yaşındasın? \"))\n");
        assert!(!offers(&sim), "the program has a step now");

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
        // With rows to show, F1 lists the table too (D-088).
        assert!(
            crate::palette::filtered(&sim.app, "iz tablosu")
                .iter()
                .any(|e| e.label == t!("komut.iz-tablosu"))
        );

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

        // Ending with an exit code and no error (sys.exit) takes the card away.
        let _ = sim.app.update(Message::Step);
        let generation = sim.app.run_generation;
        let event = |e| Message::RunEvent(generation, e);
        let _ = sim.app.update(event(step(14, "<module>", vec![])));
        let _ = sim.app.update(event(exited(1)));
        assert!(sim.app.step.is_none());

        // A crash keeps the card with the values just before the failing
        // line, since the error cards send the student there.
        let _ = sim.app.update(Message::Step);
        let generation = sim.app.run_generation;
        let event = |e| Message::RunEvent(generation, e);
        let int = |name: &str, value: &str| Variable {
            name: name.into(),
            kind: "int".into(),
            value: value.into(),
            length: None,
        };
        let _ = sim
            .app
            .update(event(step(14, "<module>", vec![int("sayi", "0")])));
        let _ = sim.app.update(Message::Step);
        let _ = sim
            .app
            .update(event(Event::Error(kodevi_runner::PythonError {
                kind: "ZeroDivisionError".into(),
                classes: vec!["ZeroDivisionError".into(), "ArithmeticError".into()],
                builtin: true,
                message: "division by zero".into(),
                frames: Vec::new(),
                skipped_frames: 0,
                text: "ZeroDivisionError: division by zero\n".into(),
                line: 0,
                column: 0,
                end_line: 0,
                end_column: 0,
                chain: Vec::new(),
            })));
        let _ = sim.app.update(event(exited(1)));
        let view = sim.app.step.clone().expect("the card stays after a crash");
        assert!(view.crashed && !view.finished && !view.waiting);
        assert_eq!(view.line, 13);
        assert_eq!(view.variables, vec![int("sayi", "0")]);
        assert!(!sim.app.step_waiting() && sim.app.running.is_none());
        let _ = sim.app.view();
        let _ = sim.app.update(Message::StepClose);
        assert!(sim.app.step.is_none());

        // After Sonuna kadar the card is gone; a crash later brings it back
        // at the failing line with the values Python reports for it.
        let _ = sim.app.update(Message::Step);
        let generation = sim.app.run_generation;
        let event = |e| Message::RunEvent(generation, e);
        let _ = sim.app.update(event(step(14, "<module>", vec![])));
        let _ = sim.app.update(Message::StepContinue);
        assert!(sim.app.step.is_none() && sim.app.stepping);
        let file = sim.app.run_target.as_ref().unwrap().file.clone();
        let _ = sim
            .app
            .update(event(Event::Error(kodevi_runner::PythonError {
                kind: "ZeroDivisionError".into(),
                classes: vec!["ZeroDivisionError".into(), "ArithmeticError".into()],
                builtin: true,
                message: "division by zero".into(),
                frames: vec![kodevi_runner::Frame {
                    file: file.to_string_lossy().into_owned(),
                    line: 6,
                    function: "faktoriyel_dongu".into(),
                    code: String::new(),
                    column: 0,
                    end_line: 6,
                    end_column: 0,
                    variables: vec![int("i", "3")],
                }],
                skipped_frames: 0,
                text: "ZeroDivisionError: division by zero\n".into(),
                line: 0,
                column: 0,
                end_line: 0,
                end_column: 0,
                chain: Vec::new(),
            })));
        let _ = sim.app.update(event(exited(1)));
        let view = sim
            .app
            .step
            .clone()
            .expect("the card comes back at the error");
        assert!(view.crashed && !view.waiting);
        assert_eq!((view.line, view.function.as_str()), (5, "faktoriyel_dongu"));
        assert_eq!(view.variables, vec![int("i", "3")]);
        let _ = sim.app.view();
        let _ = sim.app.update(Message::StepClose);

        // A crash in a run started with Çalıştır shows no step card.
        let _ = sim.app.update(Message::Run);
        let generation = sim.app.run_generation;
        let _ = sim.app.update(Message::RunEvent(
            generation,
            Event::Error(kodevi_runner::PythonError {
                kind: "ZeroDivisionError".into(),
                classes: vec!["ZeroDivisionError".into()],
                builtin: true,
                message: "division by zero".into(),
                frames: Vec::new(),
                skipped_frames: 0,
                text: "ZeroDivisionError: division by zero\n".into(),
                line: 0,
                column: 0,
                end_line: 0,
                end_column: 0,
                chain: Vec::new(),
            }),
        ));
        let _ = sim.app.update(Message::RunEvent(generation, exited(1)));
        assert!(sim.app.step.is_none());

        // In Kod mode the cursor goes to the line and the step card stands
        // beside the code.
        sim.kod_modu();
        let _ = sim.app.update(Message::Step);
        let generation = sim.app.run_generation;
        let _ = sim
            .app
            .update(Message::RunEvent(generation, step(10, "f", vec![])));
        assert!(sim.app.step_here(sim.app.document(doc).unwrap()).is_some());
        let _ = sim.app.view();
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
        // The program's name without ".py" (D-128).
        assert_eq!(
            format!("{}.py", form.header.title),
            sim.app.documents[0].name
        );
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
    fn the_palette_finds_turkish_words_and_puts_names_first() {
        let mut app = Kodevi::new(ThemeKind::Gece);
        let _ = app.update(Message::OpenExample(1));
        let first = |query: &str| {
            crate::palette::filtered(&app, query)
                .first()
                .map(|e| e.label)
                .unwrap_or_else(|| panic!("nothing for {query}"))
        };
        for (query, label) in [
            ("ara", t!("komut.bul")),
            ("geri", t!("komut.geri-al")),
            ("hata", t!("komut.hatalar")),
            ("tema", t!("komut.tema")),
            ("sil", t!("komut.satiri-sil")),
            ("başlat", t!("komut.calistir")),
            ("calistir", t!("komut.calistir")),
            ("kayıt", t!("komut.kaydet")),
            ("koyu", t!("komut.tema")),
            ("yakınlaştır", t!("komut.buyut")),
            ("değişken", t!("komut.adim-adim")),
            ("konsol", t!("komut.alt-kart-goster")),
            ("ekran görüntüsü", t!("komut.kod-resmi-kaydet")),
        ] {
            assert_eq!(first(query), label, "{query}");
        }
        // A word found only inside another ("sil" in "nasıl") drops out
        // when a command starts with it.
        assert!(
            crate::palette::filtered(&app, "sil")
                .iter()
                .all(|e| e.label != t!("komut.tanitim"))
        );
        // With nothing typed, every command is listed in order.
        assert_eq!(
            crate::palette::filtered(&app, "").len(),
            crate::palette::commands(&app).len()
        );
    }

    #[test]
    fn a_step_marks_the_values_that_are_new_or_changed() {
        let v = |name: &str, value: &str| kodevi_runner::Variable {
            name: name.into(),
            kind: "int".into(),
            value: value.into(),
            length: None,
        };
        let before = [v("n", "5"), v("i", "3")];
        let after = [v("n", "5"), v("i", "4"), v("sonuc", "6")];
        assert_eq!(changed_names(&before, &after), ["i", "sonuc"]);
        assert!(changed_names(&after, &after).is_empty());
        // An item added past the shown ones changes only the length.
        let list = |length: u64| kodevi_runner::Variable {
            name: "sayilar".into(),
            kind: "list".into(),
            value: "[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, …]".into(),
            length: Some(length),
        };
        assert_eq!(changed_names(&[list(11)], &[list(12)]), ["sayilar"]);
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
        let Outcome::Error {
            kind,
            title,
            unknown,
            ..
        } = tried(&mut sim, "x + 1")
        else {
            panic!("x should be unknown");
        };
        assert_eq!(kind, "NameError");
        assert!(!title.is_empty());
        assert_eq!(unknown.as_deref(), Some("x"));
        // The tip offers both lines together, and that works.
        let together = crate::quick::tip(&sim.app.quick.history, 3).unwrap().line;
        assert_eq!(together, "x = 5; x + 1");
        assert_eq!(tried(&mut sim, &together), Outcome::Printed("6".into()));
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
