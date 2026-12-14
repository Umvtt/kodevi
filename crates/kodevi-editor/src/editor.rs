//! The editor: text, cursors, history, and the commands that move cursors.
//! Typing commands are in `typing.rs`, line commands in `lines.rs`.

use std::ops::Range;

use ropey::{Rope, RopeSlice};

use crate::change::{Change, ChangeSet};
use crate::history::{EditKind, History};
use crate::search::{self, Query, SearchError};
use crate::selection::{Selection, Selections};
use crate::text::{self, CharClass, class, normalize_newlines};

/// What one indentation level is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Indent {
    Spaces(u8),
    Tab,
}

impl Indent {
    pub fn text(self) -> String {
        match self {
            Indent::Spaces(n) => " ".repeat(usize::from(n.max(1))),
            Indent::Tab => "\t".into(),
        }
    }
}

/// Editor settings that change how commands behave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub indent: Indent,
    /// How wide a tab is drawn, in columns.
    pub tab_width: usize,
    /// Close `() [] {} "" ''` automatically.
    pub auto_close: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            indent: Indent::Spaces(4),
            tab_width: 4,
            auto_close: true,
        }
    }
}

/// A line and a `char` column, both counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

/// Where a cursor command moves the cursors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    WordLeft,
    WordRight,
    /// To the first non-space character, or to column 0 if already there.
    Home,
    End,
    DocumentStart,
    DocumentEnd,
    /// Up or down by this many lines.
    PageUp(usize),
    PageDown(usize),
}

/// One edit made for one cursor: replace `start..end` with `text`, then put
/// the cursor's anchor and head at these offsets from `start` in the new text.
pub(crate) struct Edit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub anchor: usize,
    pub head: usize,
}

impl Edit {
    /// Replace and put a plain cursor `cursor` chars into the new text.
    pub fn replace(range: Range<usize>, text: impl Into<String>, cursor: usize) -> Self {
        Self {
            start: range.start,
            end: range.end,
            text: text.into(),
            anchor: cursor,
            head: cursor,
        }
    }

    /// Change nothing, just move the cursor `by` chars forward from `at`.
    pub fn skip(at: usize, by: usize) -> Self {
        Self::replace(at..at, "", by)
    }
}

/// Bracket matching gives up after this many characters, so a huge file
/// never stalls a key press.
const BRACKET_SCAN_LIMIT: usize = 50_000;

/// Find and replace stops after this many matches.
pub const MAX_MATCHES: usize = 10_000;

/// The part of the text that changed since [`Editor::take_dirty`] was last
/// called: the first `from` characters and the last `suffix` characters are
/// the same as before. Lets a highlighter redo only the changed lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dirty {
    pub from: usize,
    pub suffix: usize,
}

impl Dirty {
    /// Adds a change set that was just applied. `done` is what `apply`
    /// returned: its ranges are in the new text, of length `len`.
    fn add(dirty: &mut Option<Dirty>, done: &ChangeSet, len: usize) {
        let (Some(first), Some(last)) = (done.changes().first(), done.changes().last()) else {
            return;
        };
        let new = Dirty {
            from: first.start,
            suffix: len.saturating_sub(last.end),
        };
        *dirty = Some(match *dirty {
            Some(old) => Dirty {
                from: old.from.min(new.from),
                suffix: old.suffix.min(new.suffix),
            },
            None => new,
        });
    }
}

pub struct Editor {
    pub(crate) text: Rope,
    pub(crate) selections: Selections,
    pub(crate) history: History,
    pub config: Config,
    revision: u64,
    saved: u64,
    /// The last character typed, while typing continues the same step.
    pub(crate) last_typed: Option<char>,
    dirty: Option<Dirty>,
}

impl std::fmt::Debug for Editor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Editor")
            .field("chars", &self.len_chars())
            .field("lines", &self.len_lines())
            .field("selections", &self.selections)
            .field("revision", &self.revision)
            .finish_non_exhaustive()
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new("")
    }
}

impl Editor {
    /// An editor holding `text`, with the cursor at the start. Line endings
    /// are turned into `\n`.
    pub fn new(text: &str) -> Self {
        Self {
            text: Rope::from_str(&normalize_newlines(text)),
            selections: Selections::single(Selection::cursor(0)),
            history: History::new(),
            config: Config::default(),
            revision: 0,
            saved: 0,
            last_typed: None,
            dirty: None,
        }
    }

    /// What changed since the last call; `None` when nothing did.
    pub fn take_dirty(&mut self) -> Option<Dirty> {
        self.dirty.take()
    }

    // ---- Reading ----------------------------------------------------------

    pub fn rope(&self) -> &Rope {
        &self.text
    }

    pub fn len_chars(&self) -> usize {
        self.text.len_chars()
    }

    /// The number of lines. Text that ends with a newline has an empty last
    /// line, as in every editor.
    pub fn len_lines(&self) -> usize {
        self.text.len_lines()
    }

    /// Line `line` without its `\n`.
    pub fn line(&self, line: usize) -> RopeSlice<'_> {
        let start = self.text.line_to_char(line);
        start_slice(&self.text, start, self.line_end(line))
    }

    pub fn line_string(&self, line: usize) -> String {
        self.line(line).to_string()
    }

    /// The number of `char`s in line `line`, without its `\n`.
    pub fn line_len(&self, line: usize) -> usize {
        self.line_end(line) - self.line_start(line)
    }

    pub fn line_start(&self, line: usize) -> usize {
        self.text.line_to_char(line.min(self.len_lines() - 1))
    }

    /// The position just before line `line`'s `\n`.
    pub fn line_end(&self, line: usize) -> usize {
        let line = line.min(self.len_lines() - 1);
        if line + 1 < self.len_lines() {
            self.text.line_to_char(line + 1) - 1
        } else {
            self.text.len_chars()
        }
    }

    pub fn line_of(&self, pos: usize) -> usize {
        self.text.char_to_line(pos.min(self.len_chars()))
    }

    pub fn position(&self, pos: usize) -> Position {
        let pos = pos.min(self.len_chars());
        let line = self.text.char_to_line(pos);
        Position {
            line,
            column: pos - self.text.line_to_char(line),
        }
    }

    /// The `char` index of `position`, clamped to the text.
    pub fn char_index(&self, position: Position) -> usize {
        let line = position.line.min(self.len_lines() - 1);
        self.line_start(line) + position.column.min(self.line_len(line))
    }

    pub(crate) fn char_at(&self, pos: usize) -> Option<char> {
        (pos < self.len_chars()).then(|| self.text.char(pos))
    }

    pub(crate) fn char_before(&self, pos: usize) -> Option<char> {
        (pos > 0 && pos <= self.len_chars()).then(|| self.text.char(pos - 1))
    }

    pub fn slice(&self, range: Range<usize>) -> String {
        self.text.slice(range).to_string()
    }

    /// The screen column of `pos` on its line, tabs expanded.
    pub fn visual_column(&self, pos: usize) -> usize {
        let start = self.line_start(self.line_of(pos));
        text::visual_width(self.text.slice(start..pos).chars(), self.config.tab_width)
    }

    pub fn selections(&self) -> &Selections {
        &self.selections
    }

    /// The text of every selection, joined with `\n`; empty selections are left out.
    pub fn selected_text(&self) -> String {
        self.selections
            .iter()
            .filter(|s| !s.is_empty())
            .map(|s| self.slice(s.range()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Counts every change to the text, undo included. Caches can compare it.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    // ---- Saving and history ----------------------------------------------

    /// True when the text differs from the last save (or from the start).
    pub fn is_modified(&self) -> bool {
        self.history.current_id() != self.saved
    }

    /// Call after the text was written to disk.
    pub fn mark_saved(&mut self) {
        // Typing after a save must not grow the saved step.
        self.history.close();
        self.last_typed = None;
        self.saved = self.history.current_id();
    }

    /// Marks the text as different from the file on disk, with no save
    /// point anywhere in the history: used for text brought back from a
    /// recovery copy. Undoing every step does not make it "saved" either.
    pub fn mark_unsaved(&mut self) {
        self.saved = u64::MAX;
    }

    /// Starts a save that runs in the background: returns the text to
    /// write and a mark for [`Editor::finish_save`]. Edits made while the
    /// file is being written stay "not saved".
    pub fn begin_save(&mut self) -> (String, u64) {
        self.history.close();
        self.last_typed = None;
        (self.text.to_string(), self.history.current_id())
    }

    /// The text from [`Editor::begin_save`] with this mark is on disk now.
    pub fn finish_save(&mut self, mark: u64) {
        self.saved = mark;
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn undo(&mut self) -> bool {
        let mut dirty = self.dirty;
        let Some(selections) = self.history.undo(&mut self.text, |done, rope| {
            Dirty::add(&mut dirty, done, rope.len_chars());
        }) else {
            return false;
        };
        self.dirty = dirty;
        self.after_history(selections);
        true
    }

    pub fn redo(&mut self) -> bool {
        let mut dirty = self.dirty;
        let Some(selections) = self.history.redo(&mut self.text, |done, rope| {
            Dirty::add(&mut dirty, done, rope.len_chars());
        }) else {
            return false;
        };
        self.dirty = dirty;
        self.after_history(selections);
        true
    }

    fn after_history(&mut self, selections: Selections) {
        self.revision += 1;
        self.last_typed = None;
        self.selections = self.clamp(selections);
    }

    /// Replaces the whole text in one undo step, keeping the cursor's line
    /// and column where possible (for "reload from disk").
    pub fn replace_all_text(&mut self, text: &str) {
        let primary = self.position(self.selections.primary().head);
        let change = Change {
            start: 0,
            end: self.len_chars(),
            text: normalize_newlines(text).into_owned(),
        };
        let set = ChangeSet::new(vec![change]);
        let before = self.selections.clone();
        let inverse = set.apply(&mut self.text);
        Dirty::add(&mut self.dirty, &inverse, self.text.len_chars());
        self.revision += 1;
        let cursor = Selection::cursor(self.char_index(primary));
        self.selections = Selections::single(cursor);
        self.history.record(
            set,
            inverse,
            before,
            self.selections.clone(),
            EditKind::Other,
            false,
        );
        self.last_typed = None;
    }

    /// Replaces the characters in `range` with `text` as one undo step and
    /// puts a single cursor at `cursor` (a position in the new text). Used
    /// for changes made outside the code view, such as from the flowchart.
    pub fn replace_text(&mut self, range: std::ops::Range<usize>, text: &str, cursor: usize) {
        let len = self.len_chars();
        let change = Change {
            start: range.start.min(len),
            end: range.end.min(len),
            text: normalize_newlines(text).into_owned(),
        };
        self.commit(
            ChangeSet::new(vec![change]),
            Selections::single(Selection::cursor(cursor)),
            EditKind::Other,
            false,
        );
        self.history.close();
    }

    // ---- Applying edits ---------------------------------------------------

    /// Applies one edit per cursor. Edits must come in cursor order; an edit
    /// that overlaps the one before it is dropped.
    pub(crate) fn apply_edits(&mut self, edits: Vec<Edit>, kind: EditKind, merge: bool) {
        let mut delta: isize = 0;
        let mut changes = Vec::with_capacity(edits.len());
        let mut after = Vec::with_capacity(edits.len());
        let mut last_end = 0;
        for edit in edits {
            if edit.start < last_end {
                continue;
            }
            last_end = edit.end;
            let new_start = (edit.start as isize + delta) as usize;
            after.push(Selection::new(
                new_start + edit.anchor,
                new_start + edit.head,
            ));
            let inserted = edit.text.chars().count();
            delta += inserted as isize - (edit.end - edit.start) as isize;
            changes.push(Change {
                start: edit.start,
                end: edit.end,
                text: edit.text,
            });
        }
        if after.is_empty() {
            return;
        }
        let primary = self.selections.primary_index();
        self.commit(
            ChangeSet::new(changes),
            Selections::new(after, primary),
            kind,
            merge,
        );
    }

    /// Applies changes and moves every cursor along with the text.
    pub(crate) fn apply_mapped(&mut self, changes: Vec<Change>) {
        let set = ChangeSet::new(changes);
        let after: Vec<Selection> = self
            .selections
            .iter()
            .map(|s| {
                if s.is_empty() {
                    Selection::cursor(set.map(s.head, true))
                } else if s.anchor < s.head {
                    Selection::new(set.map(s.anchor, false), set.map(s.head, true))
                } else {
                    Selection::new(set.map(s.anchor, true), set.map(s.head, false))
                }
            })
            .collect();
        let primary = self.selections.primary_index();
        self.commit(set, Selections::new(after, primary), EditKind::Other, false);
    }

    pub(crate) fn commit(
        &mut self,
        set: ChangeSet,
        after: Selections,
        kind: EditKind,
        merge: bool,
    ) {
        if set.is_empty() {
            self.set_selections(after);
            return;
        }
        let before = self.selections.clone();
        let inverse = set.apply(&mut self.text);
        Dirty::add(&mut self.dirty, &inverse, self.text.len_chars());
        self.revision += 1;
        self.selections = self.clamp(after);
        self.history
            .record(set, inverse, before, self.selections.clone(), kind, merge);
        if kind != EditKind::Typing {
            self.last_typed = None;
        }
    }

    fn clamp(&self, selections: Selections) -> Selections {
        let len = self.len_chars();
        let ranges = selections
            .iter()
            .map(|s| Selection {
                anchor: s.anchor.min(len),
                head: s.head.min(len),
                goal: s.goal,
            })
            .collect();
        Selections::new(ranges, selections.primary_index())
    }

    // ---- Cursors ----------------------------------------------------------

    /// Replaces the cursors. The next edit starts a new undo step.
    pub fn set_selections(&mut self, selections: Selections) {
        self.selections = self.clamp(selections);
        self.history.close();
        self.last_typed = None;
    }

    /// One cursor at `pos` (a mouse click).
    pub fn set_cursor(&mut self, pos: usize) {
        self.set_selections(Selections::single(Selection::cursor(pos)));
    }

    /// Selects `range` with the cursor at its end.
    pub fn select_range(&mut self, range: Range<usize>) {
        self.set_selections(Selections::single(Selection::new(range.start, range.end)));
    }

    /// Moves the primary cursor's head to `pos`, keeping its anchor (drag or Shift+click).
    pub fn extend_to(&mut self, pos: usize) {
        let primary = self.selections.primary();
        self.set_selections(Selections::single(Selection::new(primary.anchor, pos)));
    }

    /// Adds a cursor at `pos` (Alt+click). Clicking an existing cursor
    /// removes it, unless it is the only one.
    pub fn toggle_cursor(&mut self, pos: usize) {
        let mut ranges: Vec<Selection> = self.selections.as_slice().to_vec();
        if ranges.len() > 1
            && let Some(i) = ranges.iter().position(|s| s.is_empty() && s.head == pos)
        {
            ranges.remove(i);
            let primary = ranges.len() - 1;
            self.set_selections(Selections::new(ranges, primary));
            return;
        }
        ranges.push(Selection::cursor(pos));
        let primary = ranges.len() - 1;
        self.set_selections(Selections::new(ranges, primary));
    }

    pub fn select_all(&mut self) {
        self.select_range(0..self.len_chars());
    }

    /// Keeps only the primary cursor (Esc). Returns false if there was
    /// nothing to drop.
    pub fn collapse_to_primary(&mut self) -> bool {
        if self.selections.len() == 1 {
            return false;
        }
        self.set_selections(Selections::single(self.selections.primary()));
        true
    }

    /// The word, the run of punctuation, or the run of spaces at `pos`.
    pub fn word_at(&self, pos: usize) -> Range<usize> {
        let pos = pos.min(self.len_chars());
        let kind = match (self.char_at(pos), self.char_before(pos)) {
            (Some(c), _) if class(c) == CharClass::Word => CharClass::Word,
            (_, Some(c)) if class(c) == CharClass::Word => CharClass::Word,
            (Some(c), _) if class(c) != CharClass::Newline => class(c),
            (_, Some(c)) if class(c) != CharClass::Newline => class(c),
            _ => return pos..pos,
        };
        let mut start = pos;
        while self.char_before(start).is_some_and(|c| class(c) == kind) {
            start -= 1;
        }
        let mut end = pos;
        while self.char_at(end).is_some_and(|c| class(c) == kind) {
            end += 1;
        }
        start..end
    }

    /// Selects the word at `pos` (double-click).
    pub fn select_word_at(&mut self, pos: usize) {
        let range = self.word_at(pos);
        self.select_range(range);
    }

    /// Selects line `line` with its newline (triple-click).
    pub fn select_line(&mut self, line: usize) {
        let start = self.line_start(line);
        let end = if line + 1 < self.len_lines() {
            self.line_start(line + 1)
        } else {
            self.len_chars()
        };
        self.select_range(start..end);
    }

    /// Ctrl+D: with a plain cursor, selects the word under it; with a
    /// selection, also selects the next place the same text appears.
    pub fn select_next_occurrence(&mut self) {
        let primary = self.selections.primary();
        if primary.is_empty() {
            let range = self.word_at(primary.head);
            if range.is_empty() {
                return;
            }
            let mut ranges = self.selections.as_slice().to_vec();
            ranges[self.selections.primary_index()] = Selection::new(range.start, range.end);
            let primary = self.selections.primary_index();
            self.set_selections(Selections::new(ranges, primary));
            return;
        }
        let needle = self.slice(primary.range());
        let haystack = self.text.to_string();
        let taken: Vec<Range<usize>> = self.selections.iter().map(Selection::range).collect();
        let from_byte = self.text.char_to_byte(primary.end());
        let found = haystack[from_byte..]
            .match_indices(&needle)
            .map(|(i, _)| i + from_byte)
            .chain(haystack[..from_byte].match_indices(&needle).map(|(i, _)| i))
            .map(|byte| {
                let start = self.text.byte_to_char(byte);
                start..start + needle.chars().count()
            })
            .find(|r| !taken.contains(r));
        if let Some(range) = found {
            let mut ranges = self.selections.as_slice().to_vec();
            ranges.push(Selection::new(range.start, range.end));
            let primary = ranges.len() - 1;
            self.set_selections(Selections::new(ranges, primary));
        }
    }

    /// Moves every cursor. With `extend`, selections grow instead (Shift).
    pub fn move_cursors(&mut self, motion: Motion, extend: bool) {
        let ranges: Vec<Selection> = self
            .selections
            .iter()
            .map(|&s| self.moved(s, motion, extend))
            .collect();
        let primary = self.selections.primary_index();
        self.set_selections(Selections::new(ranges, primary));
    }

    fn moved(&self, s: Selection, motion: Motion, extend: bool) -> Selection {
        if !extend && !s.is_empty() {
            match motion {
                Motion::Left => return Selection::cursor(s.start()),
                Motion::Right => return Selection::cursor(s.end()),
                _ => {}
            }
        }
        let (head, goal) = match motion {
            Motion::Up => self.vertical(s, -1),
            Motion::Down => self.vertical(s, 1),
            Motion::PageUp(n) => self.vertical(s, -(n.max(1) as isize)),
            Motion::PageDown(n) => self.vertical(s, n.max(1) as isize),
            other => (self.target(s.head, other), None),
        };
        if extend {
            Selection {
                anchor: s.anchor,
                head,
                goal,
            }
        } else {
            Selection {
                anchor: head,
                head,
                goal,
            }
        }
    }

    fn vertical(&self, s: Selection, lines: isize) -> (usize, Option<usize>) {
        let goal = s.goal.unwrap_or_else(|| self.visual_column(s.head));
        let line = self.line_of(s.head) as isize + lines;
        if line < 0 {
            return (0, Some(goal));
        }
        if line as usize >= self.len_lines() {
            return (self.len_chars(), Some(goal));
        }
        let line = line as usize;
        let column = text::column_at_visual(self.line(line).chars(), goal, self.config.tab_width)
            .min(self.line_len(line));
        (self.line_start(line) + column, Some(goal))
    }

    fn target(&self, pos: usize, motion: Motion) -> usize {
        match motion {
            Motion::Left => pos.saturating_sub(1),
            Motion::Right => (pos + 1).min(self.len_chars()),
            Motion::WordLeft => self.word_left(pos),
            Motion::WordRight => self.word_right(pos),
            Motion::Home => {
                let line = self.line_of(pos);
                let start = self.line_start(line);
                let indent = text::leading_whitespace(&self.line_string(line))
                    .chars()
                    .count();
                if pos == start + indent {
                    start
                } else {
                    start + indent
                }
            }
            Motion::End => self.line_end(self.line_of(pos)),
            Motion::DocumentStart => 0,
            Motion::DocumentEnd => self.len_chars(),
            Motion::Up | Motion::Down | Motion::PageUp(_) | Motion::PageDown(_) => pos,
        }
    }

    pub(crate) fn word_left(&self, mut pos: usize) -> usize {
        if self.char_before(pos) == Some('\n') {
            return pos - 1;
        }
        while self
            .char_before(pos)
            .is_some_and(|c| class(c) == CharClass::Space)
        {
            pos -= 1;
        }
        if let Some(kind) = self.char_before(pos).map(class)
            && kind != CharClass::Newline
        {
            while self.char_before(pos).is_some_and(|c| class(c) == kind) {
                pos -= 1;
            }
        }
        pos
    }

    pub(crate) fn word_right(&self, mut pos: usize) -> usize {
        if self.char_at(pos) == Some('\n') {
            return pos + 1;
        }
        while self
            .char_at(pos)
            .is_some_and(|c| class(c) == CharClass::Space)
        {
            pos += 1;
        }
        if let Some(kind) = self.char_at(pos).map(class)
            && kind != CharClass::Newline
        {
            while self.char_at(pos).is_some_and(|c| class(c) == kind) {
                pos += 1;
            }
        }
        pos
    }

    /// The bracket that matches the one at or just before `pos`.
    pub fn matching_bracket(&self, pos: usize) -> Option<(usize, usize)> {
        let at = [Some(pos), pos.checked_sub(1)]
            .into_iter()
            .flatten()
            .find(|&p| self.char_at(p).is_some_and(|c| "()[]{}".contains(c)))?;
        let c = self.char_at(at)?;
        let (open, close, forward) = match c {
            '(' => ('(', ')', true),
            '[' => ('[', ']', true),
            '{' => ('{', '}', true),
            ')' => ('(', ')', false),
            ']' => ('[', ']', false),
            _ => ('{', '}', false),
        };
        let mut depth = 0usize;
        if forward {
            let end = (at + BRACKET_SCAN_LIMIT).min(self.len_chars());
            for (i, ch) in self.text.slice(at..end).chars().enumerate() {
                if ch == open {
                    depth += 1;
                } else if ch == close {
                    depth -= 1;
                    if depth == 0 {
                        return Some((at, at + i));
                    }
                }
            }
        } else {
            let start = at.saturating_sub(BRACKET_SCAN_LIMIT);
            let slice = self.text.slice(start..=at);
            let mut chars = slice.chars_at(slice.len_chars());
            let mut i = at + 1;
            while let Some(ch) = chars.prev() {
                i -= 1;
                if ch == close {
                    depth += 1;
                } else if ch == open {
                    depth -= 1;
                    if depth == 0 {
                        return Some((i, at));
                    }
                }
            }
        }
        None
    }

    // ---- Search -----------------------------------------------------------

    /// Every match of `query`, as `char` ranges, at most [`MAX_MATCHES`].
    pub fn find(&self, query: &Query) -> Result<Vec<Range<usize>>, SearchError> {
        search::find_all(&self.text.to_string(), query, MAX_MATCHES)
    }

    /// Replaces one match (the "Değiştir" button).
    pub fn replace_range(&mut self, query: &Query, range: Range<usize>, replacement: &str) {
        let found = self.slice(range.clone());
        let text = search::expand(&found, query, replacement);
        let len = text.chars().count();
        self.set_selections(Selections::single(Selection::cursor(range.start)));
        self.apply_edits(
            vec![Edit::replace(range, text, len)],
            EditKind::Other,
            false,
        );
    }

    /// Replaces every match in one undo step and returns how many there were.
    pub fn replace_all(&mut self, query: &Query, replacement: &str) -> Result<usize, SearchError> {
        let ranges = self.find(query)?;
        let changes: Vec<Change> = ranges
            .iter()
            .map(|r| Change {
                start: r.start,
                end: r.end,
                text: search::expand(&self.slice(r.clone()), query, replacement),
            })
            .collect();
        let count = changes.len();
        if count > 0 {
            self.apply_mapped(changes);
        }
        Ok(count)
    }
}

fn start_slice(rope: &Rope, start: usize, end: usize) -> RopeSlice<'_> {
    rope.slice(start..end)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An editor from text with `|` marking cursors and `[`…`]` marking
    /// selections (`[` is the anchor).
    pub(crate) fn ed(marked: &str) -> Editor {
        let mut text = String::new();
        let mut ranges = Vec::new();
        let mut anchor = None;
        let mut count = 0;
        for c in marked.chars() {
            match c {
                '|' => ranges.push(Selection::cursor(count)),
                '«' => anchor = Some(count),
                '»' => ranges.push(Selection::new(anchor.take().unwrap(), count)),
                _ => {
                    text.push(c);
                    count += 1;
                }
            }
        }
        let mut editor = Editor::new(&text);
        if !ranges.is_empty() {
            let primary = ranges.len() - 1;
            editor.set_selections(Selections::new(ranges, primary));
        }
        editor
    }

    /// The text with cursors and selections marked as in [`ed`].
    pub(crate) fn show(editor: &Editor) -> String {
        let text: Vec<char> = editor.rope().chars().collect();
        let mut out = String::new();
        for i in 0..=text.len() {
            for s in editor.selections().iter() {
                if s.is_empty() && s.head == i {
                    out.push('|');
                } else if !s.is_empty() && s.end() == i {
                    out.push('»');
                }
            }
            for s in editor.selections().iter() {
                if !s.is_empty() && s.start() == i {
                    out.push('«');
                }
            }
            if let Some(&c) = text.get(i) {
                out.push(c);
            }
        }
        out
    }

    #[test]
    fn lines_and_positions() {
        let e = Editor::new("ab\r\nçd\n");
        assert_eq!(e.len_lines(), 3);
        assert_eq!(e.line_string(1), "çd");
        assert_eq!(e.line_len(2), 0);
        assert_eq!(e.position(4), Position { line: 1, column: 1 });
        assert_eq!(e.char_index(Position { line: 0, column: 9 }), 2);
        assert_eq!(e.char_index(Position { line: 9, column: 0 }), 6);
    }

    #[test]
    fn horizontal_moves() {
        let mut e = ed("a|b");
        e.move_cursors(Motion::Right, false);
        assert_eq!(show(&e), "ab|");
        e.move_cursors(Motion::Right, false);
        assert_eq!(show(&e), "ab|");
        let mut e = ed("«ab»c");
        e.move_cursors(Motion::Left, false);
        assert_eq!(show(&e), "|abc");
        let mut e = ed("a|bc");
        e.move_cursors(Motion::Right, true);
        e.move_cursors(Motion::Right, true);
        assert_eq!(show(&e), "a«bc»");
    }

    #[test]
    fn word_moves_know_turkish_letters() {
        let mut e = ed("|öğrenci_adı = 'Ayşe'");
        e.move_cursors(Motion::WordRight, false);
        assert_eq!(show(&e), "öğrenci_adı| = 'Ayşe'");
        e.move_cursors(Motion::WordRight, false);
        assert_eq!(show(&e), "öğrenci_adı =| 'Ayşe'");
        e.move_cursors(Motion::WordRight, false);
        assert_eq!(show(&e), "öğrenci_adı = '|Ayşe'");
        e.move_cursors(Motion::WordLeft, false);
        assert_eq!(show(&e), "öğrenci_adı = |'Ayşe'");
        let mut e = ed("a\n|b");
        e.move_cursors(Motion::WordLeft, false);
        assert_eq!(show(&e), "a|\nb");
    }

    #[test]
    fn up_and_down_keep_the_goal_column() {
        let mut e = ed("abcdef\nab\nabcd|ef");
        e.move_cursors(Motion::Up, false);
        assert_eq!(show(&e), "abcdef\nab|\nabcdef");
        e.move_cursors(Motion::Up, false);
        assert_eq!(show(&e), "abcd|ef\nab\nabcdef");
        e.move_cursors(Motion::Up, false);
        assert_eq!(show(&e), "|abcdef\nab\nabcdef");
        let mut e = ed("ab|\ncd");
        e.move_cursors(Motion::Down, false);
        e.move_cursors(Motion::Down, false);
        assert_eq!(show(&e), "ab\ncd|");
    }

    #[test]
    fn up_and_down_count_tabs_as_wide() {
        let mut e = ed("\tx\nabcd|e");
        e.config.indent = Indent::Tab;
        e.move_cursors(Motion::Up, false);
        assert_eq!(show(&e), "\t|x\nabcde");
    }

    #[test]
    fn smart_home() {
        let mut e = ed("    print(x)|");
        e.move_cursors(Motion::Home, false);
        assert_eq!(show(&e), "    |print(x)");
        e.move_cursors(Motion::Home, false);
        assert_eq!(show(&e), "|    print(x)");
        e.move_cursors(Motion::Home, false);
        assert_eq!(show(&e), "    |print(x)");
        e.move_cursors(Motion::End, true);
        assert_eq!(show(&e), "    «print(x)»");
    }

    #[test]
    fn double_and_triple_click() {
        let mut e = ed("sayı = 12");
        e.select_word_at(2);
        assert_eq!(show(&e), "«sayı» = 12");
        e.select_word_at(4);
        assert_eq!(show(&e), "«sayı» = 12");
        e.select_word_at(5);
        assert_eq!(show(&e), "sayı «=» 12");
        let mut e = ed("a\nbc\nd");
        e.select_line(1);
        assert_eq!(show(&e), "a\n«bc\n»d");
    }

    #[test]
    fn ctrl_d_selects_next_occurrences() {
        let mut e = ed("x = x|\nprint(x)");
        e.select_next_occurrence();
        assert_eq!(show(&e), "x = «x»\nprint(x)");
        e.select_next_occurrence();
        assert_eq!(show(&e), "x = «x»\nprint(«x»)");
        e.select_next_occurrence();
        assert_eq!(show(&e), "«x» = «x»\nprint(«x»)");
        e.select_next_occurrence();
        assert_eq!(e.selections().len(), 3);
    }

    #[test]
    fn alt_click_toggles_cursors() {
        let mut e = ed("|abc");
        e.toggle_cursor(2);
        assert_eq!(show(&e), "|ab|c");
        e.toggle_cursor(2);
        assert_eq!(show(&e), "|abc");
        e.toggle_cursor(0);
        assert_eq!(show(&e), "|abc");
        e.toggle_cursor(3);
        assert!(e.collapse_to_primary());
        assert_eq!(show(&e), "abc|");
        assert!(!e.collapse_to_primary());
    }

    #[test]
    fn brackets_match_both_ways() {
        let e = Editor::new("f(a[1], (b))");
        assert_eq!(e.matching_bracket(1), Some((1, 11)));
        assert_eq!(e.matching_bracket(12), Some((1, 11)));
        assert_eq!(e.matching_bracket(4), Some((3, 5)));
        assert_eq!(e.matching_bracket(0), None);
        assert_eq!(Editor::new("((").matching_bracket(0), None);
    }

    #[test]
    fn modified_follows_undo_and_save() {
        let mut e = ed("|");
        assert!(!e.is_modified());
        e.type_char('a');
        assert!(e.is_modified());
        e.mark_saved();
        assert!(!e.is_modified());
        e.type_char('b');
        assert!(e.is_modified());
        e.undo();
        assert!(!e.is_modified());
        e.undo();
        assert!(e.is_modified());
        e.redo();
        assert!(!e.is_modified());
    }

    #[test]
    fn recovered_text_stays_unsaved() {
        let mut e = Editor::new("x = 1");
        e.mark_unsaved();
        assert!(e.is_modified());
        e.type_char('a');
        e.undo();
        assert!(e.is_modified());
        e.mark_saved();
        assert!(!e.is_modified());
    }

    #[test]
    fn typing_during_a_background_save_stays_unsaved() {
        let mut e = ed("|");
        e.type_char('a');
        let (text, mark) = e.begin_save();
        assert_eq!(text, "a");
        e.type_char('b');
        e.finish_save(mark);
        assert!(e.is_modified());
        e.undo();
        assert!(!e.is_modified());
    }

    #[test]
    fn replace_all_is_one_undo_step() {
        let mut e = ed("|elma armut elma");
        let query = Query::plain("elma");
        assert_eq!(e.replace_all(&query, "kiraz").unwrap(), 2);
        assert_eq!(e.rope().to_string(), "kiraz armut kiraz");
        e.undo();
        assert_eq!(e.rope().to_string(), "elma armut elma");
    }

    #[test]
    fn reload_keeps_the_cursor_line() {
        let mut e = ed("a\nbc|d\ne");
        e.replace_all_text("a\r\nxyz\r\n");
        assert_eq!(show(&e), "a\nxy|z\n");
        e.undo();
        assert_eq!(e.rope().to_string(), "a\nbcd\ne");
    }

    /// Random edits, then undo everything: the text must be back as it was,
    /// and redo must bring every edit back.
    #[test]
    fn undo_and_redo_are_exact() {
        let mut seed: u64 = 0x5EED;
        let mut next = move |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) as usize) % n.max(1)
        };
        let start = "def f(x):\n    return x * 2\n\nprint(f(3))\n";
        let mut e = Editor::new(start);
        let mut states = vec![e.rope().to_string()];
        for _ in 0..400 {
            let len = e.len_chars();
            let a = next(len + 1);
            let b = next(len + 1);
            if next(3) == 0 {
                e.toggle_cursor(a);
            } else {
                e.set_selections(Selections::single(Selection::new(a, b)));
            }
            match next(9) {
                0 => e.type_char(['x', ' ', '(', '"', ':', 'ş'][next(6)]),
                1 => e.newline(),
                2 => e.backspace(),
                3 => e.delete_forward(),
                4 => e.tab(),
                5 => e.toggle_comment(),
                6 => e.move_lines(next(2) == 0),
                7 => e.duplicate_lines(next(2) == 0),
                _ => e.paste("a\nb"),
            }
            e.history.close();
            if states.last() != Some(&e.rope().to_string()) {
                states.push(e.rope().to_string());
            }
        }
        while e.undo() {}
        assert_eq!(e.rope().to_string(), start);
        while e.redo() {}
        assert_eq!(&e.rope().to_string(), states.last().unwrap());
    }

    /// Outside the reported dirty region the text is the same as before,
    /// over random edits, undos and redos taken one or several at a time.
    #[test]
    fn the_dirty_region_covers_every_change() {
        let mut seed: u64 = 0xD1E7;
        let mut next = move |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) as usize) % n.max(1)
        };
        let mut e = Editor::new("def f(x):\n    return x * 2\n\nprint(f(3))\n");
        let mut before: Vec<char> = e.rope().chars().collect();
        assert_eq!(e.take_dirty(), None);
        for round in 0..600 {
            let len = e.len_chars();
            let a = next(len + 1);
            let b = next(len + 1);
            if next(3) == 0 {
                e.toggle_cursor(a);
            } else {
                e.set_selections(Selections::single(Selection::new(a, b)));
            }
            match next(10) {
                0 => e.type_char(['x', '(', '"', 'ş'][next(4)]),
                1 => e.newline(),
                2 => e.backspace(),
                3 => e.toggle_comment(),
                4 => e.move_lines(next(2) == 0),
                5 => e.paste("a\nb"),
                6 => {
                    e.undo();
                }
                7 => {
                    e.redo();
                }
                8 => e.delete_lines(),
                _ => e.replace_all_text("yeni\nmetin"),
            }
            // Sometimes several edits pile up before the region is read.
            if round % 3 == 0 {
                continue;
            }
            let after: Vec<char> = e.rope().chars().collect();
            match e.take_dirty() {
                None => assert_eq!(after, before, "round {round}"),
                Some(d) => {
                    assert!(d.from + d.suffix <= after.len(), "round {round}: {d:?}");
                    assert_eq!(
                        after[..d.from],
                        before[..d.from.min(before.len())],
                        "round {round}"
                    );
                    assert_eq!(
                        after[after.len() - d.suffix..],
                        before[before.len() - d.suffix.min(before.len())..],
                        "round {round}"
                    );
                }
            }
            before = after;
        }
    }
}

#[cfg(test)]
mod speed {
    use super::*;
    use std::time::Instant;

    /// Prints how long typing and loading take; run with
    /// `cargo test --release -p kodevi-editor speed -- --ignored --nocapture`.
    /// docs/PERFORMANS.md has the budgets.
    #[test]
    #[ignore = "timing, run by hand in release mode"]
    fn typing_and_loading() {
        let line = "    toplam = toplam + sayı * 2  # Türkçe yorum\n";
        let text = line.repeat(5_000);
        let start = Instant::now();
        let mut e = Editor::new(&text);
        let load = start.elapsed();
        e.go_to_line(2_500);
        let mut worst = std::time::Duration::ZERO;
        for c in "print(f'{toplam}')".chars().cycle().take(2_000) {
            let t = Instant::now();
            e.type_char(c);
            worst = worst.max(t.elapsed());
        }
        let mb = "x = 'ğüşıöç'\n".repeat(1024 * 1024 / 16);
        let t = Instant::now();
        let decoded = crate::encoding::decode(mb.as_bytes()).unwrap();
        let big = Editor::new(&decoded.text);
        let open_mb = t.elapsed();
        // The find bar searches again after every edit while it is open.
        let t = Instant::now();
        let found = e.find(&Query::plain("toplam")).unwrap().len();
        let find_5000 = t.elapsed();
        let t = Instant::now();
        let found_mb = big.find(&Query::plain("ı")).unwrap().len();
        let find_mb = t.elapsed();
        println!(
            "5000-line load {load:?}, worst key {worst:?}, 1 MB decode+load {open_mb:?} ({} lines)",
            big.len_lines()
        );
        println!(
            "find in 5000 lines {find_5000:?} ({found} matches), \
             in 1 MB {find_mb:?} ({found_mb} matches, capped)"
        );
    }
}
