//! An open file: its text engine, where it lives on disk, how it is encoded,
//! and how far it is scrolled.

use std::path::PathBuf;

use iced::{Size, Vector};
use kodevi_editor::Editor;
use kodevi_editor::encoding::{Encoding, LineEnding};
use kodevi_editor::file::FileStamp;
use kodevi_python::highlight::{LineState, highlight_line};

/// Sizes of the code view that the window and the app must agree on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CodeMetrics {
    /// Width of one character cell (the code font is monospaced).
    pub advance: f32,
    pub line_height: f32,
    /// Space between the line numbers and the code, and above the first line.
    pub padding: f32,
}

impl CodeMetrics {
    pub fn new(font_size: f32) -> Self {
        let m = crate::style::metrics();
        Self {
            // JetBrains Mono glyphs are 0.6 em wide.
            advance: font_size * 0.6,
            line_height: (font_size * m.code_line_height).round(),
            padding: m.space(2),
        }
    }

    /// Width of the line-number column for a file with `lines` lines.
    pub fn gutter(&self, lines: usize) -> f32 {
        let digits = lines.to_string().len().max(2) as f32;
        (digits * self.advance + crate::style::metrics().space(8)).round()
    }
}

#[derive(Debug)]
pub struct Document {
    pub id: u64,
    pub editor: Editor,
    /// `None` until the file is saved for the first time.
    pub path: Option<PathBuf>,
    /// The file name shown on the tab.
    pub name: String,
    pub encoding: Encoding,
    pub line_ending: LineEnding,
    /// What the file looked like on disk when it was last read or written.
    pub stamp: Option<FileStamp>,
    /// Opened from the example gallery (index into `examples::all`).
    pub example: Option<usize>,
    /// Scroll offset of the code view, in pixels.
    pub scroll: Vector,
    /// Size of the code view, as the view last reported it.
    pub viewport: Size,
    /// Highlighter state at the start of each line.
    line_states: Vec<LineState>,
    states_revision: Option<u64>,
    /// Width of the longest line, in character cells.
    pub widest_line: usize,
}

impl Document {
    pub fn new(id: u64, name: String, text: &str) -> Self {
        let mut doc = Self {
            id,
            editor: Editor::new(text),
            path: None,
            name,
            encoding: Encoding::Utf8,
            line_ending: LineEnding::native(),
            stamp: None,
            example: None,
            scroll: Vector::ZERO,
            viewport: Size::ZERO,
            line_states: Vec::new(),
            states_revision: None,
            widest_line: 0,
        };
        doc.refresh();
        doc
    }

    /// Brings the highlighter states and the widest line up to date after
    /// the text changed. One pass over the text; cheap even for 5,000 lines.
    pub fn refresh(&mut self) {
        let revision = self.editor.revision();
        if self.states_revision == Some(revision) {
            return;
        }
        let lines = self.editor.len_lines();
        self.line_states.clear();
        self.line_states.reserve(lines);
        let mut state = LineState::default();
        let mut widest = 0;
        let tab = self.editor.config.tab_width;
        for line in 0..lines {
            self.line_states.push(state);
            let text = self.editor.line(line);
            widest = widest.max(kodevi_editor::text::visual_width(text.chars(), tab));
            // Only the carried state is needed here; tokens are made again
            // for the visible lines when drawing.
            let owned: std::borrow::Cow<'_, str> = text.into();
            state = highlight_line(&owned, state).1;
        }
        self.widest_line = widest;
        self.states_revision = Some(revision);
    }

    /// The highlighter state at the start of `line`.
    pub fn line_state(&self, line: usize) -> LineState {
        self.line_states.get(line).copied().unwrap_or_default()
    }

    pub fn is_modified(&self) -> bool {
        self.editor.is_modified()
    }

    /// Keeps the scroll offset inside the text.
    pub fn clamp_scroll(&mut self, metrics: CodeMetrics) {
        let lines = self.editor.len_lines() as f32;
        // The last line may scroll up to the middle of the view.
        let max_y =
            (lines * metrics.line_height + metrics.padding - self.viewport.height / 2.0).max(0.0);
        let text_width = self.viewport.width - metrics.gutter(self.editor.len_lines());
        let max_x = (self.widest_line as f32 * metrics.advance + metrics.padding * 4.0
            - text_width)
            .max(0.0);
        self.scroll.y = self.scroll.y.clamp(0.0, max_y);
        self.scroll.x = self.scroll.x.clamp(0.0, max_x);
    }

    /// Scrolls just enough to show the primary cursor.
    pub fn reveal_cursor(&mut self, metrics: CodeMetrics) {
        if self.viewport.height <= 0.0 {
            return;
        }
        let head = self.editor.selections().primary().head;
        let line = self.editor.line_of(head) as f32;
        let top = line * metrics.line_height;
        let bottom = top + metrics.line_height + metrics.padding * 2.0;
        if top < self.scroll.y {
            self.scroll.y = top;
        } else if bottom > self.scroll.y + self.viewport.height {
            self.scroll.y = bottom - self.viewport.height;
        }
        let x = self.editor.visual_column(head) as f32 * metrics.advance;
        let width =
            self.viewport.width - metrics.gutter(self.editor.len_lines()) - metrics.padding * 2.0;
        if x < self.scroll.x {
            self.scroll.x = (x - metrics.advance * 4.0).max(0.0);
        } else if x > self.scroll.x + width {
            self.scroll.x = x - width + metrics.advance * 4.0;
        }
        self.clamp_scroll(metrics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_follow_triple_quoted_strings() {
        let mut doc = Document::new(1, "a.py".into(), "x = '''\nmetin\n'''\ny = 1\n");
        assert_eq!(doc.line_state(0), LineState::Normal);
        assert_ne!(doc.line_state(1), LineState::Normal);
        assert_eq!(doc.line_state(3), LineState::Normal);
        doc.editor.set_cursor(0);
        doc.editor.delete_forward();
        doc.refresh();
        assert_eq!(doc.widest_line, 6);
    }

    #[test]
    fn reveal_scrolls_to_the_cursor() {
        let text = "satır\n".repeat(200);
        let mut doc = Document::new(1, "a.py".into(), &text);
        let metrics = CodeMetrics::new(14.0);
        doc.viewport = Size::new(800.0, 400.0);
        doc.editor.go_to_line(150);
        doc.reveal_cursor(metrics);
        let line_top = 150.0 * metrics.line_height;
        assert!(doc.scroll.y <= line_top);
        assert!(doc.scroll.y + 400.0 >= line_top + metrics.line_height);
        doc.editor.go_to_line(0);
        doc.reveal_cursor(metrics);
        assert_eq!(doc.scroll.y, 0.0);
    }
}
