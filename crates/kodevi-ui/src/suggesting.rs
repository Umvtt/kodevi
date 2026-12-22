//! Kod önerileri at work: when the list opens and closes, what is picked
//! in it, and how a pick is written into the program or a flowchart field.
//! What is suggested is decided in [`crate::suggest`].

use std::borrow::Cow;
use std::ops::Range;
use std::rc::Rc;

use kodevi_akis::edit::Field;
use kodevi_python::highlight::LineState;
use kodevi_python::names::{Name, names};

use crate::document::Document;
use crate::suggest::{self, Around, Call, Found, Item, Options};

/// How many lately picked words are remembered while Kodevi is open.
const RECENT: usize = 12;
/// How many suggestions a flowchart field shows.
pub const IN_FIELD: usize = 4;

/// The open list.
#[derive(Debug, Clone)]
pub struct Open {
    pub doc: u64,
    /// The text and cursor it was made for: after any other change it no
    /// longer fits, and is not shown.
    revision: u64,
    head: usize,
    pub found: Found,
    pub selected: usize,
    /// ↑ or ↓ was used, so Enter surely means the selected one.
    moved: bool,
    forced: bool,
}

impl Open {
    pub fn fits(&self, doc: &Document) -> bool {
        self.doc == doc.id
            && self.revision == doc.editor.revision()
            && doc.editor.selections().len() == 1
            && doc.editor.selections().primary().is_empty()
            && doc.editor.selections().primary().head == self.head
    }

    /// Where the word being typed starts.
    pub fn start(&self) -> usize {
        self.head - self.found.typed.chars().count()
    }

    /// Whether Enter picks (or, on a word typed in full, makes a new line).
    pub fn enter_picks(&self) -> bool {
        self.moved || !self.found.whole
    }

    /// The items to show, so that the selected one is among them.
    pub fn window(&self) -> Range<usize> {
        let count = self.found.items.len();
        let first = (self.selected + 1).saturating_sub(suggest::VISIBLE);
        first..(first + suggest::VISIBLE).min(count)
    }
}

/// How the call being typed is written.
#[derive(Debug, Clone)]
pub struct Hint {
    doc: u64,
    revision: u64,
    head: usize,
    /// The place of the call's open bracket.
    pub open: usize,
    pub call: Call,
}

impl Hint {
    pub fn fits(&self, doc: &Document) -> bool {
        self.doc == doc.id
            && self.revision == doc.editor.revision()
            && doc.editor.selections().primary().head == self.head
    }
}

/// The suggestions under a flowchart field.
#[derive(Debug, Clone)]
pub struct InField {
    pub field: Field,
    /// The field's text they were made for, and the word's bytes in it.
    text: String,
    word: Range<usize>,
    pub items: Vec<Item>,
    pub selected: usize,
}

/// Which line the names were read for. They stay the same while that line
/// is typed, so a key in a long program does not read it all again.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Key {
    doc: u64,
    line: usize,
    lines: usize,
    /// Characters outside the line.
    rest: usize,
    /// Where the line's code starts: it says which block it is in.
    indent: usize,
}

type Names = Option<(Key, Rc<Vec<Name>>)>;

#[derive(Debug)]
pub struct Suggesting {
    /// "Kod yazarken öneri göster" in Ayarlar.
    pub on: bool,
    pub open: Option<Open>,
    pub hint: Option<Hint>,
    pub field: Option<InField>,
    recent: Vec<String>,
    names: Names,
    /// The call whose hint was closed with Esc: document and bracket.
    closed_hint: Option<(u64, usize)>,
}

impl Default for Suggesting {
    fn default() -> Self {
        Self {
            on: true,
            open: None,
            hint: None,
            field: None,
            recent: Vec::new(),
            names: None,
            closed_hint: None,
        }
    }
}

fn names_of(doc: &Document, at: Option<usize>) -> Vec<Name> {
    names(doc.editor.rope().lines().map(Cow::<str>::from), at)
}

/// The names the line at the cursor can use.
fn names_at(cached: &mut Names, doc: &Document, line: usize) -> Rc<Vec<Name>> {
    let editor = &doc.editor;
    let key = Key {
        doc: doc.id,
        line,
        lines: editor.len_lines(),
        rest: editor.len_chars() - editor.line_len(line),
        indent: editor
            .line(line)
            .chars()
            .take_while(|c| matches!(c, ' ' | '\t'))
            .count(),
    };
    match cached {
        Some((known, names)) if *known == key => names.clone(),
        _ => {
            let names = Rc::new(names_of(doc, Some(line)));
            *cached = Some((key, names.clone()));
            names
        }
    }
}

/// The cursor's line, cut at the cursor.
fn around(doc: &Document) -> (usize, String, String) {
    let editor = &doc.editor;
    let head = editor.selections().primary().head;
    let line = editor.line_of(head);
    let before = editor.slice(editor.line_start(line)..head);
    let after = editor.slice(head..editor.line_end(line));
    (line, before, after)
}

impl Suggesting {
    pub fn close(&mut self) {
        self.open = None;
        self.hint = None;
        self.field = None;
    }

    /// Esc: closes the list, then the hint. False when neither is open.
    pub fn escape(&mut self, doc: Option<&Document>) -> bool {
        if self.field.take().is_some() {
            return true;
        }
        let Some(doc) = doc else { return false };
        if self.open.take().is_some_and(|open| open.fits(doc)) {
            return true;
        }
        match self.hint.take() {
            Some(hint) if hint.fits(doc) => {
                self.closed_hint = Some((hint.doc, hint.open));
                true
            }
            _ => false,
        }
    }

    /// The cursor moved, or the text changed another way: the names are read
    /// again when they are next needed.
    pub fn moved(&mut self) {
        self.names = None;
    }

    /// The student typed `text` in the code.
    pub fn typed(&mut self, doc: &Document, text: &str) {
        let looks = text
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
        let forced = self.open.take().is_some_and(|o| o.forced) && !text.contains('.');
        if self.on && looks {
            self.look(doc, forced);
        }
        self.update_hint(doc);
    }

    /// A letter was deleted: an open list follows it.
    pub fn deleted(&mut self, doc: &Document) {
        if let Some(open) = self.open.take()
            && self.on
        {
            self.look(doc, open.forced);
            if self
                .open
                .as_ref()
                .is_some_and(|o| o.found.typed.is_empty() && !o.forced)
            {
                self.open = None;
            }
        }
        if self.hint.is_some() {
            self.update_hint(doc);
        }
    }

    /// Ctrl+Space.
    pub fn asked(&mut self, doc: &Document) {
        self.open = None;
        self.closed_hint = None;
        self.look(doc, true);
        self.update_hint(doc);
    }

    fn look(&mut self, doc: &Document, forced: bool) {
        let selections = doc.editor.selections();
        if selections.len() != 1 || !selections.primary().is_empty() {
            return;
        }
        let head = selections.primary().head;
        let (line, before, after) = around(doc);
        let cached = &mut self.names;
        let found = suggest::suggest(
            Around {
                before: &before,
                after: &after,
                state: doc.line_state(line),
                program: true,
            },
            Options {
                line,
                recent: &self.recent,
                auto_close: doc.editor.config.auto_close,
                forced,
            },
            || names_at(cached, doc, line),
        );
        self.open = found.map(|found| Open {
            doc: doc.id,
            revision: doc.editor.revision(),
            head,
            found,
            selected: 0,
            moved: false,
            forced,
        });
    }

    fn update_hint(&mut self, doc: &Document) {
        let old = self.hint.take();
        if !self.on || doc.editor.selections().len() != 1 {
            return;
        }
        let head = doc.editor.selections().primary().head;
        let (line, before, after) = around(doc);
        // Cheap first: most lines have no open bracket.
        if !before.contains('(') {
            return;
        }
        let cached = &mut self.names;
        let call = suggest::call(
            Around {
                before: &before,
                after: &after,
                state: doc.line_state(line),
                program: true,
            },
            line,
            |byte| {
                let at = doc.editor.line_start(line) + before[..byte].chars().count();
                old.as_ref()
                    .filter(|o| o.doc == doc.id && o.open == at)
                    .map(|o| o.call.clone())
            },
            || names_at(cached, doc, line),
        );
        let Some(call) = call else { return };
        let open = doc.editor.line_start(line) + before[..call.open].chars().count();
        if self.closed_hint == Some((doc.id, open)) {
            return;
        }
        // A new call can be closed again; so can the same one later.
        if old.is_none_or(|o| o.open != open) {
            self.closed_hint = None;
        }
        self.hint = Some(Hint {
            doc: doc.id,
            revision: doc.editor.revision(),
            head,
            open,
            call,
        });
    }

    /// ↑ or ↓ in the list.
    pub fn step(&mut self, down: bool) {
        if let Some(open) = &mut self.open {
            let count = open.found.items.len();
            open.selected = next(open.selected, count, down);
            open.moved = true;
        }
    }

    /// Writes a suggestion into the program, as one undo step.
    pub fn pick(&mut self, doc: &mut Document, index: Option<usize>) {
        let Some(open) = self.open.take().filter(|o| o.fits(doc)) else {
            return;
        };
        let Some(item) = open.found.items.get(index.unwrap_or(open.selected)) else {
            return;
        };
        let start = open.start();
        let text = format!("{}{}", item.name, item.tail);
        let cursor = start + text.chars().count() - item.back;
        doc.editor.replace_text(start..open.head, &text, cursor);
        doc.refresh();
        self.remember(&item.name);
        self.closed_hint = None;
        self.update_hint(doc);
    }

    fn remember(&mut self, name: &str) {
        self.recent.retain(|r| r != name);
        self.recent.insert(0, name.to_string());
        self.recent.truncate(RECENT);
    }

    // ---- Flowchart fields ------------------------------------------------

    /// The student changed a flowchart field from `old` to `new`.
    pub fn field_edited(&mut self, field: Field, old: &str, new: &str, doc: &Document) {
        self.field = None;
        // Questions and texts are Turkish sentences, not code.
        if !self.on || matches!(field, Field::Question | Field::Words) {
            return;
        }
        // The field does not tell where its cursor is; it is at the end of
        // what changed.
        let same_end = old
            .chars()
            .rev()
            .zip(new.chars().rev())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a.len_utf8())
            .sum::<usize>();
        let shorter = old.len().min(new.len());
        let same_start = old
            .chars()
            .zip(new.chars())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a.len_utf8())
            .sum::<usize>();
        let caret = new.len() - same_end.min(shorter - same_start.min(shorter));
        let Some((before, after)) = new.split_at_checked(caret) else {
            return;
        };
        let found = suggest::suggest(
            Around {
                before,
                after,
                state: LineState::Normal,
                program: field == Field::Line,
            },
            Options {
                line: 0,
                recent: &self.recent,
                auto_close: true,
                // One letter is enough for the short fields.
                forced: before
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric()),
            },
            || {
                let mut names = names_of(doc, None);
                // The field may be in any function: every name counts.
                for name in &mut names {
                    name.scope = None;
                }
                Rc::new(names)
            },
        );
        let Some(found) = found else { return };
        let start = caret - found.typed.len();
        let mut items = found.items;
        if field == Field::Var {
            // A place for a name: only names that are already there.
            items.retain(|i| i.kind == suggest::Kind::OwnVariable);
        } else if field != Field::Line {
            // A value or a condition never starts with these.
            const VALUES: [&str; 8] = ["and", "or", "not", "in", "is", "True", "False", "None"];
            items.retain(|i| i.kind != suggest::Kind::Keyword || VALUES.contains(&i.name.as_str()));
        }
        // One letter alone brings only the student's own names.
        if found.typed.chars().count() < 2 {
            items.retain(|i| {
                matches!(
                    i.kind,
                    suggest::Kind::OwnVariable | suggest::Kind::OwnFunction | suggest::Kind::Method
                )
            });
        }
        items.truncate(IN_FIELD);
        if !items.is_empty() {
            self.field = Some(InField {
                field,
                text: new.to_string(),
                word: start..caret,
                items,
                selected: 0,
            });
        }
    }

    /// ↑ or ↓ under a field. False when nothing is suggested there.
    pub fn field_step(&mut self, down: bool) -> bool {
        let Some(open) = &mut self.field else {
            return false;
        };
        open.selected = next(open.selected, open.items.len(), down);
        true
    }

    /// Writes a suggestion into a field's text, and gives the field and the
    /// place for its cursor.
    pub fn field_pick(
        &mut self,
        index: Option<usize>,
        value: impl FnOnce(Field) -> Option<String>,
    ) -> Option<(Field, String, usize)> {
        let open = self.field.take()?;
        let mut text = value(open.field).filter(|text| *text == open.text)?;
        let item = open.items.get(index.unwrap_or(open.selected))?;
        let new = format!("{}{}", item.name, item.tail);
        let cursor = text[..open.word.start].chars().count() + new.chars().count() - item.back;
        text.replace_range(open.word, &new);
        self.remember(&item.name);
        Some((open.field, text, cursor))
    }
}

/// The item after or before `at`, going round at the ends.
fn next(at: usize, count: usize, down: bool) -> usize {
    match (count, down) {
        (0, _) => 0,
        (_, true) => (at + 1) % count,
        (_, false) => (at + count - 1) % count,
    }
}
