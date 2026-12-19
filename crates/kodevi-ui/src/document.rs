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
    /// Width of each line, in character cells.
    line_widths: Vec<u32>,
    states_revision: Option<u64>,
    /// Width of the longest line, in character cells.
    pub widest_line: usize,
    /// The program as a flowchart.
    pub flow: crate::flow::FlowDoc,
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
            line_widths: Vec::new(),
            states_revision: None,
            widest_line: 0,
            flow: crate::flow::FlowDoc::default(),
        };
        doc.refresh();
        doc
    }

    /// Brings the highlighter states and the widest line up to date after
    /// the text changed. Only the changed lines are done again, and the
    /// highlighter stops as soon as its state matches the old one past the
    /// change, so a key press costs the same in a short or a long file.
    pub fn refresh(&mut self) {
        let revision = self.editor.revision();
        if self.states_revision == Some(revision) {
            return;
        }
        match self.editor.take_dirty() {
            Some(dirty) if self.states_revision.is_some() => self.refresh_changed(dirty),
            _ => self.refresh_all(),
        }
        self.widest_line = self.line_widths.iter().copied().max().unwrap_or(0) as usize;
        self.states_revision = Some(revision);
    }

    fn refresh_all(&mut self) {
        let lines = self.editor.len_lines();
        self.line_states.clear();
        self.line_states.reserve(lines);
        self.line_widths.clear();
        self.line_widths.reserve(lines);
        let mut state = LineState::default();
        for line in 0..lines {
            self.line_states.push(state);
            self.line_widths.push(self.width_of(line));
            state = self.state_after(line, state);
        }
    }

    /// Redoes lines from the first changed one. Lines after the change are
    /// the old lines moved by `delta`; their stored states are reused once
    /// the highlighter state agrees with them again.
    fn refresh_changed(&mut self, dirty: kodevi_editor::Dirty) {
        let total = self.editor.len_chars();
        let new_lines = self.editor.len_lines();
        let old_lines = self.line_states.len();
        let delta = new_lines as isize - old_lines as isize;
        let first = self.editor.line_of(dirty.from.min(total));
        let last = self
            .editor
            .line_of(total.saturating_sub(dirty.suffix))
            .max(first);
        // Old line number of a new line after the changed lines.
        let old_of = |line: usize| (line as isize - delta).clamp(0, old_lines as isize) as usize;
        if first >= old_lines {
            return self.refresh_all();
        }

        let widths: Vec<u32> = (first..=last.min(new_lines - 1))
            .map(|line| self.width_of(line))
            .collect();
        let old_last = old_of(last).max(first).min(old_lines - 1);
        self.line_widths.splice(first..=old_last, widths);

        let mut states = Vec::new();
        let mut state = self.line_states[first];
        let mut line = first;
        let mut old_end = old_lines;
        loop {
            state = self.state_after(line, state);
            line += 1;
            if line >= new_lines {
                break;
            }
            if line > last {
                let old = old_of(line);
                if old < old_lines && self.line_states[old] == state {
                    old_end = old;
                    break;
                }
            }
            states.push(state);
        }
        let old_start = (first + 1).min(old_end);
        self.line_states.splice(old_start..old_end, states);
        debug_assert_eq!(self.line_states.len(), new_lines);
        debug_assert_eq!(self.line_widths.len(), new_lines);
    }

    fn width_of(&self, line: usize) -> u32 {
        let tab = self.editor.config.tab_width;
        kodevi_editor::text::visual_width(self.editor.line(line).chars(), tab) as u32
    }

    /// The highlighter state at the end of `line`, given the one at its start.
    fn state_after(&self, line: usize, state: LineState) -> LineState {
        // Only the carried state is needed here; tokens are made again for
        // the visible lines when drawing.
        let text: std::borrow::Cow<'_, str> = self.editor.line(line).into();
        highlight_line(&text, state).1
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

    /// Scrolls so `line` (from 0) sits in the upper part of the view, with
    /// room below it for the error card. Does nothing when it is already
    /// there.
    pub fn show_line(&mut self, line: usize, metrics: CodeMetrics) {
        if self.viewport.height <= 0.0 {
            return;
        }
        let top = line as f32 * metrics.line_height;
        let comfortable = self.scroll.y..self.scroll.y + self.viewport.height * 0.4;
        if !comfortable.contains(&top) {
            self.scroll.y = (top - self.viewport.height * 0.2).max(0.0);
            self.scroll.x = 0.0;
            self.clamp_scroll(metrics);
        }
    }

    /// Scrolls `line` (from 0) up to just below the top, one line under
    /// it, so a card opening below the line has the most room (D-159).
    pub fn show_line_at_top(&mut self, line: usize, metrics: CodeMetrics) {
        if self.viewport.height <= 0.0 {
            return;
        }
        self.scroll.y = (line.saturating_sub(1) as f32 * metrics.line_height).max(0.0);
        self.scroll.x = 0.0;
        self.clamp_scroll(metrics);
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

#[cfg(test)]
mod refresh_tests {
    use super::*;
    use kodevi_editor::{Selection, Selections};

    /// After random edits, undos and redos, the incremental refresh must give
    /// the same states and widths as starting from scratch.
    #[test]
    fn incremental_refresh_matches_a_full_one() {
        let mut seed: u64 = 0xF00D;
        let mut next = move |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) as usize) % n.max(1)
        };
        let start = "def f(x):\n    s = '''uzun\nmetin'''\n    return x  # yorum\n\nprint(\"a\")\n";
        let mut doc = Document::new(1, "x.py".into(), start);
        for round in 0..800 {
            let len = doc.editor.len_chars();
            let a = next(len + 1);
            let b = next(len + 1);
            if next(3) == 0 {
                doc.editor.toggle_cursor(a);
            } else {
                doc.editor
                    .set_selections(Selections::single(Selection::new(a, b)));
            }
            match next(9) {
                0 => doc.editor.type_char(['x', '\'', '"', '#', '\t'][next(5)]),
                1 => doc.editor.insert_text("'''"),
                2 => doc.editor.newline(),
                3 => doc.editor.backspace(),
                4 => doc.editor.paste("\"\"\"\nçok satır\n\"\"\"\n"),
                5 => {
                    doc.editor.undo();
                }
                6 => {
                    doc.editor.redo();
                }
                7 => doc.editor.delete_lines(),
                _ => doc.editor.toggle_comment(),
            }
            if next(3) == 0 {
                continue;
            }
            doc.refresh();
            let mut full = Document::new(2, "y.py".into(), &doc.editor.rope().to_string());
            full.refresh();
            assert_eq!(doc.line_states, full.line_states, "round {round}");
            assert_eq!(doc.line_widths, full.line_widths, "round {round}");
            assert_eq!(doc.widest_line, full.widest_line, "round {round}");
        }
    }
}

#[cfg(test)]
mod speed {
    use super::*;
    use std::time::Instant;

    /// `cargo test --release -p kodevi-ui document::speed -- --ignored --nocapture`
    #[test]
    #[ignore = "timing, run by hand in release mode"]
    fn refresh_after_one_key() {
        for mb in [1usize, 10, 30] {
            let line = "    toplam = toplam + sayı * 2  # Türkçe yorum\n";
            let text = line.repeat(mb * 1024 * 1024 / line.len());
            let t = Instant::now();
            let mut doc = Document::new(1, "x.py".into(), &text);
            let open = t.elapsed();
            doc.editor.go_to_line(10);
            doc.editor.type_char('a');
            let t = Instant::now();
            doc.refresh();
            println!(
                "{mb} MB: open {open:?}, refresh after one key {:?}",
                t.elapsed()
            );
        }
    }
}
