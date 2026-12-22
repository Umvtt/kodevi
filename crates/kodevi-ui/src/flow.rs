//! The flowchart mode (Akış diyagramı): what it remembers and how its
//! messages change the program.
//!
//! The Python text stays the only truth (D-043). The flowchart is drawn from
//! it, and every change made in the flowchart is a text edit on the same
//! document, so switching to Kod shows it at once and Ctrl+Z takes it back.

use std::path::PathBuf;

use iced::{Point, Size, Vector};
use kodevi_akis::chart::{Chart, Diagram, Node, Role};
use kodevi_akis::check::Finding;
use kodevi_akis::edit::{self, Field, Invalid, Step};
use kodevi_akis::label::NumberKind;
use kodevi_akis::layout::{Layout, Metrics, Words, layout};
use kodevi_akis::parse::Kind;

use crate::export::{Format, Header};

/// The two ways to look at a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// The flowchart, the default (D-043).
    #[default]
    Akis,
    /// The code editor.
    Kod,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Mode::Akis => "akis",
            Mode::Kod => "kod",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "akis" => Some(Mode::Akis),
            "kod" => Some(Mode::Kod),
            _ => None,
        }
    }
}

pub fn words_key(words: Words) -> &'static str {
    match words {
        Words::Turkish => "turkce",
        Words::Python => "python",
    }
}

pub fn words_from_key(key: &str) -> Option<Words> {
    match key {
        "turkce" => Some(Words::Turkish),
        "python" => Some(Words::Python),
        _ => None,
    }
}

/// The smallest and largest zoom.
pub const ZOOM_MIN: f32 = 0.4;
pub const ZOOM_MAX: f32 = 2.0;
/// Space kept around a fitted diagram, in pixels.
const FIT_PAD: f32 = 16.0;

/// A document's flowchart: drawn from its text and how it is looked at.
#[derive(Debug, Default)]
pub struct FlowDoc {
    /// The text revision and words the chart and layouts were made for.
    key: Option<(u64, Words)>,
    /// What is on screen. When the code has a syntax problem this is the
    /// last chart of good code (if there was one).
    pub chart: Option<Chart>,
    /// Kontroller: the notes on each diagram of `chart` (D-046).
    pub checks: Vec<Vec<Finding>>,
    pub layouts: Vec<Layout>,
    layout_words: Option<Words>,
    /// The first line with a syntax problem, while there is one.
    pub broken: Option<usize>,
    /// The chart on screen is not the current text's (or the text has a
    /// problem): changes from the flowchart are off until it is fixed.
    pub stale: bool,
    /// Which diagram is shown (0 is the main program).
    pub diagram: usize,
    /// Zoom and where the diagram's top-left corner is on the canvas.
    /// `None` until placed (the first view fits it to the window).
    pub view: Option<(f32, Vector)>,
    /// The canvas size, as last reported.
    pub size: Size,
    /// The symbol last brought into view, until the student moves the
    /// view: when the canvas changes size (a card opens beside it, the
    /// window shrinks), it is brought into view again (D-162).
    revealed: Option<usize>,
}

/// The notes on every diagram of a chart.
fn checks(chart: &Chart) -> Vec<Vec<Finding>> {
    let functions: std::collections::HashSet<&str> = chart
        .diagrams
        .iter()
        .filter_map(|d| d.function.as_deref())
        .collect();
    chart
        .diagrams
        .iter()
        .map(|d| kodevi_akis::check::check(d, &functions))
        .collect()
}

impl FlowDoc {
    /// Draws the chart again if the text or the words changed.
    pub fn refresh(&mut self, revision: u64, words: Words, text: impl FnOnce() -> String) {
        if self.key == Some((revision, words)) {
            return;
        }
        let text_changed = self.key.is_none_or(|(r, _)| r != revision);
        self.key = Some((revision, words));
        if text_changed {
            let chart = kodevi_akis::chart::chart(&text());
            match chart.problems.first() {
                None => {
                    self.chart = Some(chart);
                    self.broken = None;
                    self.stale = false;
                    self.layout_words = None;
                }
                Some(problem) => {
                    self.broken = Some(problem.line);
                    self.stale = true;
                    if self.chart.is_none() {
                        self.chart = Some(chart);
                        self.layout_words = None;
                    }
                }
            }
        }
        if self.layout_words != Some(words) {
            self.layout_words = Some(words);
            // Made with the layouts: whenever the chart changes.
            self.checks = self.chart.as_ref().map_or_else(Vec::new, checks);
            self.layouts = self
                .chart
                .iter()
                .flat_map(|c| &c.diagrams)
                .map(|d| layout(d, words, Metrics::default()))
                .collect();
        }
        let count = self.layouts.len();
        if self.diagram >= count {
            self.diagram = 0;
        }
    }

    /// The notes on the diagram shown.
    pub fn findings(&self) -> &[Finding] {
        self.checks.get(self.diagram).map_or(&[], Vec::as_slice)
    }

    /// Whether the chart is already the one for this text and these words.
    pub fn is_current(&self, revision: u64, words: Words) -> bool {
        self.key == Some((revision, words))
    }

    pub fn current(&self) -> Option<(&Diagram, &Layout)> {
        let chart = self.chart.as_ref()?;
        Some((
            chart.diagrams.get(self.diagram)?,
            self.layouts.get(self.diagram)?,
        ))
    }

    /// Zoom and offset that show the whole diagram, or at least its full
    /// width at a readable size, from the top.
    pub fn fit(&self) -> (f32, Vector) {
        let Some((_, l)) = self.current() else {
            return (1.0, Vector::new(FIT_PAD, FIT_PAD));
        };
        fit(l, self.size)
    }

    /// The zoom and offset in use: the placed ones, or a fit.
    pub fn transform(&self) -> (f32, Vector) {
        self.view.unwrap_or_else(|| self.fit())
    }

    /// A new canvas size: the symbol last brought into view stays in view.
    pub fn resized(&mut self, size: Size) {
        if size == self.size {
            return;
        }
        self.size = size;
        if self.view.is_some()
            && let Some(node) = self.revealed
        {
            self.reveal(node);
        }
    }

    /// The student moved or zoomed the view: leave it where they put it.
    pub fn placed(&mut self, zoom: f32, pan: Vector) {
        self.view = Some((zoom, pan));
        self.revealed = None;
    }

    /// Zooms by `factor` around `at` (a point on the canvas).
    pub fn zoom_at(&mut self, factor: f32, at: Point) {
        let (zoom, pan) = self.transform();
        let new = (zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        let ratio = new / zoom;
        let pan = Vector::new(at.x - (at.x - pan.x) * ratio, at.y - (at.y - pan.y) * ratio);
        self.view = Some((new, pan));
    }

    /// Scrolls so that a node is in view, without moving if it already is.
    pub fn reveal(&mut self, node: usize) {
        self.revealed = Some(node);
        let Some((_, l)) = self.current() else { return };
        let Some(b) = l.boxes.iter().find(|b| b.node == node) else {
            return;
        };
        let (zoom, mut pan) = self.transform();
        let (w, h) = (self.size.width, self.size.height);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let top = pan.y + b.y * zoom;
        let bottom = pan.y + (b.y + b.h) * zoom;
        if top < FIT_PAD {
            pan.y += FIT_PAD - top;
        } else if bottom > h - FIT_PAD {
            pan.y -= bottom - (h - FIT_PAD);
        }
        let left = pan.x + b.x * zoom;
        let right = pan.x + (b.x + b.w) * zoom;
        if left < FIT_PAD {
            pan.x += FIT_PAD - left;
        } else if right > w - FIT_PAD {
            pan.x -= right - (w - FIT_PAD);
        }
        self.view = Some((zoom, pan));
    }
}

pub fn fit(l: &Layout, size: Size) -> (f32, Vector) {
    if size.width <= 0.0 || size.height <= 0.0 {
        return (1.0, Vector::new(FIT_PAD, FIT_PAD));
    }
    let zw = (size.width - 2.0 * FIT_PAD) / l.width;
    let zh = (size.height - 2.0 * FIT_PAD) / l.height;
    let mut zoom = zw.min(zh).min(1.0);
    // A long program: keep the text readable and let the student scroll.
    if zoom < 0.75 {
        zoom = zw.clamp(0.6, 1.0);
    }
    let zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
    let x = ((size.width - l.width * zoom) / 2.0).max(FIT_PAD);
    (zoom, Vector::new(x, FIT_PAD))
}

/// What is picked in the flowchart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pick {
    #[default]
    None,
    /// A symbol, by the first line of its statement (stable while the
    /// student adds steps elsewhere), or by index for Başla and Bitir.
    Node(NodeRef),
    /// A "+" on an arrow, by slot index.
    Slot(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeRef {
    Line(usize),
    Index(usize),
}

impl NodeRef {
    pub fn of(diagram: &Diagram, node: usize) -> Self {
        match &diagram.nodes[node].target {
            Some(t) => NodeRef::Line(t.first),
            None => NodeRef::Index(node),
        }
    }

    pub fn find(self, diagram: &Diagram) -> Option<usize> {
        match self {
            NodeRef::Index(i) => (i < diagram.nodes.len()).then_some(i),
            NodeRef::Line(line) => diagram
                .nodes
                .iter()
                .position(|n| n.target.as_ref().is_some_and(|t| t.first == line)),
        }
    }
}

/// The kinds of steps a student can add, as the chooser shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormKind {
    Girdi,
    Cikti,
    Islem,
    Karar,
    Dongu,
    Kod,
}

impl FormKind {
    pub const ALL: [FormKind; 6] = [
        FormKind::Girdi,
        FormKind::Cikti,
        FormKind::Islem,
        FormKind::Karar,
        FormKind::Dongu,
        FormKind::Kod,
    ];
}

/// The three ways to repeat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopKind {
    /// `for i in range(...)`.
    Sayarak,
    /// `while koşul`.
    Kosullu,
    /// `for x in liste`.
    Her,
}

/// The form in the side card, for a new step or a picked symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub kind: FormKind,
    pub loop_kind: LoopKind,
    pub number: Option<NumberKind>,
    pub var: String,
    pub question: String,
    pub words: String,
    pub value: String,
    pub cond: String,
    pub from: String,
    pub to: String,
    pub items: String,
    pub line: String,
    pub error: Option<Invalid>,
    /// Changing a symbol (not adding one).
    pub editing: bool,
}

impl Form {
    pub fn new(kind: FormKind) -> Self {
        Self {
            kind,
            loop_kind: LoopKind::Sayarak,
            number: None,
            var: if kind == FormKind::Dongu {
                "i".into()
            } else {
                String::new()
            },
            question: String::new(),
            words: String::new(),
            value: String::new(),
            cond: String::new(),
            from: "1".into(),
            to: "10".into(),
            items: String::new(),
            line: String::new(),
            error: None,
            editing: false,
        }
    }

    /// The form for an existing symbol.
    pub fn of(node: &Node) -> Option<Self> {
        let target = node.target.as_ref()?;
        let step = Step::read(&node.python, target.kind);
        let mut form = match step {
            Step::Input {
                var,
                question,
                number,
            } => Form {
                var,
                question,
                number,
                ..Form::new(FormKind::Girdi)
            },
            Step::Output { words, value } => Form {
                words,
                value,
                ..Form::new(FormKind::Cikti)
            },
            Step::Assign { var, value } => Form {
                var,
                value,
                ..Form::new(FormKind::Islem)
            },
            Step::If { cond } => Form {
                cond,
                ..Form::new(FormKind::Karar)
            },
            Step::While { cond } => Form {
                cond,
                loop_kind: LoopKind::Kosullu,
                ..Form::new(FormKind::Dongu)
            },
            Step::Count { var, from, to } => Form {
                var,
                from,
                to,
                loop_kind: LoopKind::Sayarak,
                ..Form::new(FormKind::Dongu)
            },
            Step::Each { var, items } => Form {
                var,
                items,
                loop_kind: LoopKind::Her,
                ..Form::new(FormKind::Dongu)
            },
            Step::Code { line } => Form {
                line,
                ..Form::new(FormKind::Kod)
            },
            // `read` never gives several lines.
            Step::Lines { lines } => Form {
                line: lines.join(" "),
                ..Form::new(FormKind::Kod)
            },
        };
        form.editing = true;
        Some(form)
    }

    pub fn step(&self) -> Step {
        match self.kind {
            FormKind::Girdi => Step::Input {
                var: self.var.clone(),
                question: self.question.clone(),
                number: self.number,
            },
            FormKind::Cikti => Step::Output {
                words: self.words.clone(),
                value: self.value.clone(),
            },
            FormKind::Islem => Step::Assign {
                var: self.var.clone(),
                value: self.value.clone(),
            },
            FormKind::Karar => Step::If {
                cond: self.cond.clone(),
            },
            FormKind::Dongu => match self.loop_kind {
                LoopKind::Sayarak => Step::Count {
                    var: self.var.clone(),
                    from: self.from.clone(),
                    to: self.to.clone(),
                },
                LoopKind::Kosullu => Step::While {
                    cond: self.cond.clone(),
                },
                LoopKind::Her => Step::Each {
                    var: self.var.clone(),
                    items: self.items.clone(),
                },
            },
            FormKind::Kod => Step::Code {
                line: self.line.clone(),
            },
        }
    }

    pub fn field_mut(&mut self, field: Field) -> &mut String {
        match field {
            Field::Var => &mut self.var,
            Field::Question => &mut self.question,
            Field::Words => &mut self.words,
            Field::Value => &mut self.value,
            Field::Cond => &mut self.cond,
            Field::From => &mut self.from,
            Field::To => &mut self.to,
            Field::Items => &mut self.items,
            Field::Line => &mut self.line,
        }
    }

    /// The code the form will write, as a preview.
    pub fn preview(&self, kind: Option<Kind>) -> String {
        let step = self.step();
        let mut code = step.code();
        if kind == Some(Kind::Elif)
            && let Some(cond) = code.strip_prefix("if ")
        {
            code = format!("elif {cond}");
        }
        if step.is_block() {
            code.push(':');
        }
        code
    }
}

/// Messages of the flowchart mode.
#[derive(Debug, Clone)]
pub enum FlowMessage {
    /// The Akış diyagramı / Kod switch.
    SetMode(Mode),
    /// Ctrl+Shift+A.
    ToggleMode,
    /// A diagram tab (main program or a function).
    ShowDiagram(usize),
    /// A click on the canvas: a symbol, a "+", or empty space.
    Click(Option<usize>, Option<usize>),
    /// A double click on a symbol: an Alt program opens its function.
    Open(usize),
    /// Panning or zooming with the mouse.
    View(f32, Vector),
    Resized(Size),
    ZoomIn,
    ZoomOut,
    Fit,
    SetWords(Words),
    /// The chooser: the kind of step to add.
    Choose(FormKind),
    /// The chooser: look at a Hazır kalıp.
    Template(usize),
    /// Add the Hazır kalıp looked at.
    TemplateAdd,
    SetLoop(LoopKind),
    SetNumber(Option<NumberKind>),
    Edit(Field, String),
    /// A suggestion under the field was clicked.
    FieldPick(usize),
    /// Ekle / Kaydet.
    Apply,
    /// Sil (asks first for a decision or loop).
    Delete,
    DeleteConfirmed,
    /// Vazgeç: close the form.
    Cancel,
    /// Kodda göster: switch to Kod at the picked symbol.
    ShowInCode,
    /// Koda git: switch to Kod at a line (a syntax problem).
    ShowLine(usize),
    /// The crash marker's button: open the error card in Kod.
    ShowCrash,
    /// Arrow keys: the symbol above or below.
    Move(isize),
    Undo,
    Redo,
    /// The Dışa aktar button: the card for saving the picture.
    ExportOpen,
    ExportFormat(Format),
    ExportHeader(bool),
    ExportPngSize(crate::export::PngSize),
    ExportTransparent(bool),
    ExportEdit(ExportField, String),
    /// "Kaydet…": asks where.
    ExportSave,
    /// Dışa aktar card: the picture to the clipboard.
    ExportCopy,
    Copied(Result<(), String>),
    /// The answer of the save dialog.
    ExportPath(Option<PathBuf>),
    /// The file was written, or why not.
    Exported(Result<PathBuf, String>),
}

/// The Dışa aktar card.
#[derive(Debug, Clone, Default)]
pub struct ExportForm {
    pub format: Format,
    pub with_header: bool,
    pub png: crate::export::PngOptions,
    pub header: Header,
    /// Waiting for the save dialog or the file.
    pub busy: bool,
}

/// A text field of the Dışa aktar card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportField {
    Title,
    Name,
    Class,
    Number,
    Date,
}

impl ExportForm {
    pub fn field_mut(&mut self, field: ExportField) -> &mut String {
        match field {
            ExportField::Title => &mut self.header.title,
            ExportField::Name => &mut self.header.name,
            ExportField::Class => &mut self.header.class,
            ExportField::Number => &mut self.header.number,
            ExportField::Date => &mut self.header.date,
        }
    }
}

/// What the last export used, so the next one is ready. The format and
/// the header choice are saved in the settings; the name, class and number
/// only live while Kodevi is open, because school computers are shared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPrefs {
    pub format: Format,
    pub with_header: bool,
    pub png: crate::export::PngOptions,
    pub name: String,
    pub class: String,
    pub number: String,
}

impl Default for ExportPrefs {
    fn default() -> Self {
        Self {
            format: Format::Png,
            with_header: true,
            png: crate::export::PngOptions::default(),
            name: String::new(),
            class: String::new(),
            number: String::new(),
        }
    }
}

pub fn format_key(format: Format) -> &'static str {
    format.extension()
}

pub fn format_from_key(key: &str) -> Option<Format> {
    Format::ALL.into_iter().find(|f| f.extension() == key)
}

/// What the flowchart side card shows, shared by all documents.
#[derive(Debug, Clone, Default)]
pub struct FlowUi {
    pub pick: Pick,
    pub form: Option<Form>,
    /// "Sil" was pressed on a decision or loop: asking first.
    pub ask_delete: bool,
    /// The document and text revision the pick belongs to.
    pub seen: Option<(u64, u64)>,
    /// The Dışa aktar card is open.
    pub export: Option<ExportForm>,
    /// A Hazır kalıp looked at in the chooser, before it is added.
    pub template: Option<usize>,
}

/// A symbol's role in words for the side card ("Girdi", "Karar"...).
pub fn role_is_block(role: Role) -> bool {
    matches!(
        role,
        Role::If
            | Role::Elif
            | Role::While
            | Role::For
            | Role::Try
            | Role::With
            | Role::Case
            | Role::Except
    )
}

/// Applies a form at the picked place: the text edit for the document.
pub fn edit_for(
    chart: &Chart,
    diagram: usize,
    pick: Pick,
    form: &Form,
    source: &str,
) -> Result<Option<edit::TextEdit>, Invalid> {
    let step = form.step();
    step.check()?;
    let Some(d) = chart.diagrams.get(diagram) else {
        return Ok(None);
    };
    Ok(match pick {
        Pick::Slot(s) => d
            .slots
            .get(s)
            .map(|slot| edit::insert(source, slot, &step, &chart.indent_unit)),
        Pick::Node(r) => r
            .find(d)
            .and_then(|n| d.nodes[n].target.as_ref())
            .filter(|t| !t.inline)
            .map(|t| edit::replace(source, t, &step)),
        Pick::None => None,
    })
}
