//! Typing, deleting and the clipboard, with Python-aware behavior:
//! auto-indent after `:`, smart Backspace, auto-closed brackets and quotes.

use crate::editor::{Edit, Editor, Indent};
use crate::history::EditKind;
use crate::text::{self, is_word_char, leading_whitespace, normalize_newlines};

const PAIRS: [(char, char); 5] = [('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')];

/// After a line that starts with one of these, the next line is one level less indented.
const DEDENT_AFTER: [&str; 5] = ["return", "pass", "break", "continue", "raise"];

fn closer(open: char) -> Option<char> {
    PAIRS.iter().find(|p| p.0 == open).map(|p| p.1)
}

fn is_closer(c: char) -> bool {
    matches!(c, ')' | ']' | '}')
}

fn is_quote(c: char) -> bool {
    c == '"' || c == '\''
}

/// A bracket or quote is closed automatically only when what follows makes
/// it likely that the student is starting something new.
fn closes_before(next: Option<char>) -> bool {
    next.is_none_or(|c| c.is_whitespace() || is_closer(c) || matches!(c, ',' | ':' | ';'))
}

impl Editor {
    /// Types one character at every cursor.
    pub fn type_char(&mut self, c: char) {
        if c == '\n' || c == '\r' {
            self.newline();
            return;
        }
        let auto = self.config.auto_close;
        let edits = self
            .selections
            .iter()
            .map(|s| {
                let range = s.range();
                if !s.is_empty() {
                    if auto && let Some(close) = closer(c) {
                        let inner = self.slice(range.clone());
                        let len = inner.chars().count();
                        return Edit {
                            start: range.start,
                            end: range.end,
                            text: format!("{c}{inner}{close}"),
                            anchor: 1,
                            head: 1 + len,
                        };
                    }
                    return Edit::replace(range, c.to_string(), 1);
                }
                let pos = s.head;
                let next = self.char_at(pos);
                let prev = self.char_before(pos);
                if auto && (is_closer(c) || is_quote(c)) && next == Some(c) {
                    return Edit::skip(pos, 1);
                }
                if auto
                    && let Some(close) = closer(c)
                    && closes_before(next)
                    && (!is_quote(c) || prev.is_none_or(|p| !is_word_char(p) && p != c))
                {
                    return Edit::replace(pos..pos, format!("{c}{close}"), 1);
                }
                Edit::replace(pos..pos, c.to_string(), 1)
            })
            .collect();
        // A new word starts a new undo step: undo removes one word at a time.
        let merge = self
            .last_typed
            .is_some_and(|p| !(is_word_char(c) && !is_word_char(p)));
        self.apply_edits(edits, EditKind::Typing, merge);
        self.last_typed = Some(c);
    }

    /// Inserts text at every cursor as one step (text from an input method,
    /// or a drop). Use [`Editor::paste`] for the clipboard.
    pub fn insert_text(&mut self, text: &str) {
        let mut chars = text.chars();
        if let (Some(c), None) = (chars.next(), chars.clone().next()) {
            self.type_char(c);
            return;
        }
        let text = normalize_newlines(text).into_owned();
        let len = text.chars().count();
        let edits = self
            .selections
            .iter()
            .map(|s| Edit::replace(s.range(), text.clone(), len))
            .collect();
        self.apply_edits(edits, EditKind::Other, false);
    }

    /// Enter: a new line indented like this one, one level deeper after a
    /// line ending with `:`, one level less after `return`, `pass`, and the
    /// like. Between `(` and `)` the closing bracket goes to its own line.
    pub fn newline(&mut self) {
        let unit = self.config.indent.text();
        let edits = self
            .selections
            .iter()
            .map(|s| {
                let line = self.line_of(s.start());
                let line_start = self.line_start(line);
                let before = self.slice(line_start..s.start());
                let indent = leading_whitespace(&before).to_string();
                let code = text::code_part(&before).trim_end();
                let mut new_indent = indent.clone();
                if code.ends_with(':') {
                    new_indent.push_str(&unit);
                } else {
                    let first = code.trim_start();
                    if DEDENT_AFTER.iter().any(|w| {
                        first.strip_prefix(w).is_some_and(|rest| {
                            rest.chars().next().is_none_or(|c| !is_word_char(c))
                        })
                    }) {
                        new_indent = remove_one_level(&new_indent, self.config.indent);
                    }
                }
                let between = match (
                    self.char_before(s.start()).and_then(closer),
                    self.char_at(s.end()),
                ) {
                    (Some(close), Some(next)) => is_closer(close) && close == next,
                    _ => false,
                };
                if between {
                    let inner = format!("{indent}{unit}");
                    let text = format!("\n{inner}\n{indent}");
                    let cursor = 1 + inner.chars().count();
                    Edit::replace(s.range(), text, cursor)
                } else {
                    let text = format!("\n{new_indent}");
                    let cursor = text.chars().count();
                    Edit::replace(s.range(), text, cursor)
                }
            })
            .collect();
        self.apply_edits(edits, EditKind::Other, false);
    }

    /// Backspace. In leading spaces it removes one indentation level; between
    /// an auto-closed pair like `(|)` it removes both.
    pub fn backspace(&mut self) {
        let auto = self.config.auto_close;
        let unit = match self.config.indent {
            Indent::Spaces(n) => usize::from(n.max(1)),
            Indent::Tab => 1,
        };
        let edits = self
            .selections
            .iter()
            .map(|s| {
                if !s.is_empty() {
                    return Edit::replace(s.range(), "", 0);
                }
                let pos = s.head;
                if pos == 0 {
                    return Edit::skip(0, 0);
                }
                let line_start = self.line_start(self.line_of(pos));
                let column = pos - line_start;
                let before = self.slice(line_start..pos);
                if column > 0 && before.chars().all(|c| c == ' ') {
                    let remove = (column - 1) % unit + 1;
                    return Edit::replace(pos - remove..pos, "", 0);
                }
                let prev = self.char_before(pos);
                if auto
                    && prev.and_then(closer).is_some()
                    && prev.and_then(closer) == self.char_at(pos)
                {
                    return Edit::replace(pos - 1..pos + 1, "", 0);
                }
                Edit::replace(pos - 1..pos, "", 0)
            })
            .collect();
        self.apply_edits(edits, EditKind::Deleting, true);
    }

    /// The Delete key.
    pub fn delete_forward(&mut self) {
        let len = self.len_chars();
        let edits = self
            .selections
            .iter()
            .map(|s| {
                if s.is_empty() {
                    Edit::replace(s.head..(s.head + 1).min(len), "", 0)
                } else {
                    Edit::replace(s.range(), "", 0)
                }
            })
            .collect();
        self.apply_edits(edits, EditKind::Deleting, true);
    }

    /// Ctrl+Backspace.
    pub fn delete_word_back(&mut self) {
        let edits = self
            .selections
            .iter()
            .map(|s| {
                if s.is_empty() {
                    Edit::replace(self.word_left(s.head)..s.head, "", 0)
                } else {
                    Edit::replace(s.range(), "", 0)
                }
            })
            .collect();
        self.apply_edits(edits, EditKind::Other, false);
    }

    /// Ctrl+Delete.
    pub fn delete_word_forward(&mut self) {
        let edits = self
            .selections
            .iter()
            .map(|s| {
                if s.is_empty() {
                    Edit::replace(s.head..self.word_right(s.head), "", 0)
                } else {
                    Edit::replace(s.range(), "", 0)
                }
            })
            .collect();
        self.apply_edits(edits, EditKind::Other, false);
    }

    /// Tab: indents the selected lines when a selection spans lines,
    /// otherwise inserts spaces up to the next indentation stop.
    pub fn tab(&mut self) {
        let spans_lines = self
            .selections
            .iter()
            .any(|s| self.line_of(s.start()) != self.line_of(s.end()));
        if spans_lines {
            self.indent_lines();
            return;
        }
        let edits = self
            .selections
            .iter()
            .map(|s| {
                let text = match self.config.indent {
                    Indent::Tab => "\t".to_string(),
                    Indent::Spaces(n) => {
                        let n = usize::from(n.max(1));
                        " ".repeat(n - self.visual_column(s.start()) % n)
                    }
                };
                let len = text.chars().count();
                Edit::replace(s.range(), text, len)
            })
            .collect();
        self.apply_edits(edits, EditKind::Other, false);
    }

    // ---- Clipboard --------------------------------------------------------

    /// Ctrl+C. With no text selected it copies the cursors' whole lines.
    pub fn copy(&self) -> Option<String> {
        if self.selections.all_empty() {
            let mut lines: Vec<usize> = self
                .selections
                .iter()
                .map(|s| self.line_of(s.head))
                .collect();
            lines.dedup();
            let text: String = lines
                .iter()
                .map(|&l| format!("{}\n", self.line(l)))
                .collect();
            return Some(text);
        }
        Some(self.selected_text())
    }

    /// Ctrl+X. With no text selected it cuts the cursors' whole lines.
    pub fn cut(&mut self) -> Option<String> {
        let text = self.copy()?;
        if self.selections.all_empty() {
            self.delete_lines();
        } else {
            let edits = self
                .selections
                .iter()
                .map(|s| Edit::replace(s.range(), "", 0))
                .collect();
            self.apply_edits(edits, EditKind::Other, false);
        }
        Some(text)
    }

    /// Ctrl+V. When the clipboard has one line per cursor, each cursor gets
    /// its own line.
    pub fn paste(&mut self, text: &str) {
        let text = normalize_newlines(text).into_owned();
        let count = self.selections.len();
        let pieces: Vec<&str> = text
            .strip_suffix('\n')
            .unwrap_or(&text)
            .split('\n')
            .collect();
        let spread = count > 1 && pieces.len() == count;
        let edits = self
            .selections
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let piece = if spread { pieces[i] } else { text.as_str() };
                let len = piece.chars().count();
                Edit::replace(s.range(), piece, len)
            })
            .collect();
        self.apply_edits(edits, EditKind::Other, false);
    }

    /// The cursors after an edit, for tests in other modules.
    #[cfg(test)]
    pub(crate) fn cursor_positions(&self) -> Vec<crate::Selection> {
        self.selections.as_slice().to_vec()
    }
}

fn remove_one_level(indent: &str, unit: Indent) -> String {
    if let Some(rest) = indent.strip_suffix('\t') {
        return rest.to_string();
    }
    let n = match unit {
        Indent::Spaces(n) => usize::from(n.max(1)),
        Indent::Tab => 4,
    };
    let spaces = indent.chars().rev().take_while(|&c| c == ' ').count();
    let remove = if spaces % n == 0 {
        n.min(spaces)
    } else {
        spaces % n
    };
    indent[..indent.len() - remove].to_string()
}

#[cfg(test)]
mod tests {
    use crate::editor::tests::{ed, show};

    fn typed(start: &str, keys: &str) -> String {
        let mut e = ed(start);
        for c in keys.chars() {
            e.type_char(c);
        }
        show(&e)
    }

    #[test]
    fn brackets_close_and_skip() {
        assert_eq!(typed("|", "print("), "print(|)");
        assert_eq!(typed("|", "print()"), "print()|");
        assert_eq!(typed("|", "a[1]"), "a[1]|");
        assert_eq!(typed("|x", "("), "(|x");
        assert_eq!(typed("|", "{"), "{|}");
    }

    #[test]
    fn quotes_close_carefully() {
        assert_eq!(typed("print(|)", "\"Merhaba\""), "print(\"Merhaba\"|)");
        assert_eq!(typed("|", "'"), "'|'");
        assert_eq!(typed("it|", "'"), "it'|");
        assert_eq!(typed("|", "\"\"\""), "\"\"\"|");
    }

    #[test]
    fn typing_wraps_a_selection() {
        assert_eq!(typed("«ad»", "("), "(«ad»)");
        assert_eq!(typed("«ad»", "\""), "\"«ad»\"");
        assert_eq!(typed("«ad»", "x"), "x|");
    }

    #[test]
    fn auto_close_can_be_turned_off() {
        let mut e = ed("|");
        e.config.auto_close = false;
        e.type_char('(');
        assert_eq!(show(&e), "(|");
    }

    #[test]
    fn enter_indents_for_python() {
        let mut e = ed("for i in range(3):|");
        e.newline();
        assert_eq!(show(&e), "for i in range(3):\n    |");
        e.insert_text("print(i)");
        e.newline();
        assert_eq!(show(&e), "for i in range(3):\n    print(i)\n    |");
        let mut e = ed("def f():\n    return 1|");
        e.newline();
        assert_eq!(show(&e), "def f():\n    return 1\n|");
        let mut e = ed("if x:  # yorum: |");
        e.newline();
        assert_eq!(show(&e), "if x:  # yorum: \n    |");
        let mut e = ed("    returned = 1|");
        e.newline();
        assert_eq!(show(&e), "    returned = 1\n    |");
    }

    #[test]
    fn enter_between_brackets() {
        let mut e = ed("x = [|]");
        e.newline();
        assert_eq!(show(&e), "x = [\n    |\n]");
        let mut e = ed("s = \"|\"");
        e.newline();
        assert_eq!(show(&e), "s = \"\n|\"");
    }

    #[test]
    fn backspace_removes_an_indent_level() {
        let mut e = ed("if x:\n        |");
        e.backspace();
        assert_eq!(show(&e), "if x:\n    |");
        let mut e = ed("      |");
        e.backspace();
        assert_eq!(show(&e), "    |");
        let mut e = ed("    a|");
        e.backspace();
        assert_eq!(show(&e), "    |");
        let mut e = ed("f(|)");
        e.backspace();
        assert_eq!(show(&e), "f|");
        let mut e = ed("|x");
        e.backspace();
        assert_eq!(show(&e), "|x");
    }

    #[test]
    fn delete_keys() {
        let mut e = ed("ab|c");
        e.delete_forward();
        assert_eq!(show(&e), "ab|");
        e.delete_forward();
        assert_eq!(show(&e), "ab|");
        let mut e = ed("print(sayı)|");
        e.delete_word_back();
        assert_eq!(show(&e), "print(sayı|");
        e.delete_word_back();
        assert_eq!(show(&e), "print(|");
        let mut e = ed("|sayı = 1");
        e.delete_word_forward();
        assert_eq!(show(&e), "| = 1");
    }

    #[test]
    fn tab_goes_to_the_next_stop() {
        let mut e = ed("ab|");
        e.tab();
        assert_eq!(show(&e), "ab  |");
        let mut e = ed("«a\nb»");
        e.tab();
        assert_eq!(show(&e), "«    a\n    b»");
    }

    #[test]
    fn typing_undoes_word_by_word() {
        let mut e = ed("|");
        for c in "merhaba dünya".chars() {
            e.type_char(c);
        }
        e.undo();
        assert_eq!(show(&e), "merhaba |");
        e.undo();
        assert_eq!(show(&e), "|");
        e.redo();
        e.redo();
        assert_eq!(show(&e), "merhaba dünya|");
    }

    #[test]
    fn moving_the_cursor_ends_an_undo_step() {
        let mut e = ed("|");
        e.type_char('a');
        e.move_cursors(crate::Motion::Left, false);
        e.type_char('b');
        e.undo();
        assert_eq!(show(&e), "|a");
    }

    #[test]
    fn backspaces_undo_together() {
        let mut e = ed("abc|");
        e.backspace();
        e.backspace();
        e.undo();
        assert_eq!(show(&e), "abc|");
    }

    #[test]
    fn multiple_cursors_type_together() {
        let mut e = ed("a|\nb|");
        for c in "=1".chars() {
            e.type_char(c);
        }
        assert_eq!(show(&e), "a=1|\nb=1|");
        e.backspace();
        assert_eq!(show(&e), "a=|\nb=|");
    }

    #[test]
    fn clipboard() {
        let mut e = ed("bir\nik|i\nüç");
        assert_eq!(e.copy().as_deref(), Some("iki\n"));
        assert_eq!(e.cut().as_deref(), Some("iki\n"));
        assert_eq!(show(&e), "bir\nüç|");
        let mut e = ed("«bir» iki");
        assert_eq!(e.cut().as_deref(), Some("bir"));
        e.move_cursors(crate::Motion::DocumentEnd, false);
        e.paste(" bir\r\n");
        assert_eq!(show(&e), " iki bir\n|");
        let mut e = ed("x|\ny|");
        e.paste("1\n2\n");
        assert_eq!(show(&e), "x1|\ny2|");
        assert_eq!(e.cursor_positions().len(), 2);
    }
}
