//! Commands that work on whole lines: move, duplicate, delete, comment,
//! indent, dedent, go to line.

use crate::change::Change;
use crate::editor::Editor;
use crate::history::EditKind;
use crate::selection::{Selection, Selections};
use crate::text::leading_whitespace;
use crate::{ChangeSet, Indent, Position};

impl Editor {
    /// The lines the cursors are on, as sorted, merged `(first, last)`
    /// blocks. A selection that ends at the start of a line does not
    /// include that line.
    pub(crate) fn line_blocks(&self) -> Vec<(usize, usize)> {
        let mut blocks: Vec<(usize, usize)> = self
            .selections
            .iter()
            .map(|s| {
                let first = self.line_of(s.start());
                let mut last = self.line_of(s.end());
                if !s.is_empty() && last > first && s.end() == self.line_start(last) {
                    last -= 1;
                }
                (first, last)
            })
            .collect();
        blocks.sort_unstable();
        let mut merged: Vec<(usize, usize)> = Vec::with_capacity(blocks.len());
        for (first, last) in blocks {
            match merged.last_mut() {
                Some(prev) if first <= prev.1 + 1 => prev.1 = prev.1.max(last),
                _ => merged.push((first, last)),
            }
        }
        merged
    }

    fn lines_text(&self, first: usize, last: usize) -> String {
        self.slice(self.line_start(first)..self.line_end(last))
    }

    fn block_of(blocks: &[(usize, usize)], line: usize) -> usize {
        blocks
            .iter()
            .position(|&(a, b)| (a..=b).contains(&line))
            .unwrap_or(0)
    }

    /// Alt+↑ / Alt+↓.
    pub fn move_lines(&mut self, up: bool) {
        let blocks = self.line_blocks();
        let last_line = self.len_lines() - 1;
        if (up && blocks[0].0 == 0) || (!up && blocks[blocks.len() - 1].1 == last_line) {
            return;
        }
        let mut changes = Vec::new();
        let mut shifts = Vec::new();
        for &(first, last) in &blocks {
            let block = self.lines_text(first, last);
            if up {
                let other = self.line_string(first - 1);
                changes.push(Change {
                    start: self.line_start(first - 1),
                    end: self.line_end(last),
                    text: format!("{block}\n{other}"),
                });
                shifts.push(-(other.chars().count() as isize + 1));
            } else {
                let other = self.line_string(last + 1);
                changes.push(Change {
                    start: self.line_start(first),
                    end: self.line_end(last + 1),
                    text: format!("{other}\n{block}"),
                });
                shifts.push(other.chars().count() as isize + 1);
            }
        }
        let after = self
            .selections
            .iter()
            .map(|s| {
                let shift = shifts[Self::block_of(&blocks, self.line_of(s.start()))];
                let move_by = |p: usize| (p as isize + shift) as usize;
                Selection {
                    anchor: move_by(s.anchor),
                    head: move_by(s.head),
                    goal: s.goal,
                }
            })
            .collect();
        let primary = self.selections.primary_index();
        self.commit(
            ChangeSet::new(changes),
            Selections::new(after, primary),
            EditKind::Other,
            false,
        );
    }

    /// Shift+Alt+↑ / Shift+Alt+↓: copies the lines; the cursors go to the
    /// copy below (down) or stay on the upper one (up).
    pub fn duplicate_lines(&mut self, up: bool) {
        let blocks = self.line_blocks();
        let mut changes = Vec::new();
        let mut shifts = Vec::new();
        let mut delta: isize = 0;
        for &(first, last) in &blocks {
            let block = self.lines_text(first, last);
            let len = block.chars().count() as isize + 1;
            if up {
                changes.push(Change::insert(self.line_start(first), format!("{block}\n")));
                shifts.push(delta);
            } else {
                changes.push(Change::insert(self.line_end(last), format!("\n{block}")));
                shifts.push(delta + len);
            }
            delta += len;
        }
        let after = self
            .selections
            .iter()
            .map(|s| {
                let shift = shifts[Self::block_of(&blocks, self.line_of(s.start()))];
                let move_by = |p: usize| (p as isize + shift) as usize;
                Selection {
                    anchor: move_by(s.anchor),
                    head: move_by(s.head),
                    goal: s.goal,
                }
            })
            .collect();
        let primary = self.selections.primary_index();
        self.commit(
            ChangeSet::new(changes),
            Selections::new(after, primary),
            EditKind::Other,
            false,
        );
    }

    /// Ctrl+Shift+K: deletes the cursors' lines. Each block leaves one
    /// cursor on the line that takes its place, in the same column if it fits.
    pub fn delete_lines(&mut self) {
        let blocks = self.line_blocks();
        let last_line = self.len_lines() - 1;
        let mut changes = Vec::new();
        let mut after = Vec::new();
        let mut delta: isize = 0;
        for &(first, last) in &blocks {
            let column = self
                .selections
                .iter()
                .find(|s| (first..=last).contains(&self.line_of(s.head)))
                .map_or(0, |s| self.position(s.head).column);
            let (start, end, landing) = if last < last_line {
                (self.line_start(first), self.line_start(last + 1), last + 1)
            } else if first > 0 {
                (self.line_end(first - 1), self.len_chars(), first - 1)
            } else {
                (0, self.len_chars(), 0)
            };
            let new_start = (start as isize + delta) as usize;
            let cursor = if landing > last {
                new_start + column.min(self.line_len(landing))
            } else if landing < first {
                new_start - self.line_len(landing) + column.min(self.line_len(landing))
            } else {
                new_start
            };
            after.push(Selection::cursor(cursor));
            changes.push(Change::delete(start, end));
            delta -= (end - start) as isize;
        }
        let primary = self.selections.primary_index().min(after.len() - 1);
        self.commit(
            ChangeSet::new(changes),
            Selections::new(after, primary),
            EditKind::Other,
            false,
        );
    }

    /// Ctrl+/ (Ctrl+Shift+7 on a Turkish keyboard): comments the lines out
    /// with `# `, or removes the comment if every line already has one.
    pub fn toggle_comment(&mut self) {
        let mut changes = Vec::new();
        for (first, last) in self.line_blocks() {
            let lines: Vec<(usize, String)> = (first..=last)
                .map(|l| (l, self.line_string(l)))
                .filter(|(_, text)| !text.trim().is_empty())
                .collect();
            if lines.is_empty() {
                continue;
            }
            let all_commented = lines.iter().all(|(_, t)| t.trim_start().starts_with('#'));
            if all_commented {
                for (l, t) in &lines {
                    let indent = leading_whitespace(t).chars().count();
                    let after_hash: String = t.chars().skip(indent + 1).take(1).collect();
                    let remove = if after_hash == " " { 2 } else { 1 };
                    let start = self.line_start(*l) + indent;
                    changes.push(Change::delete(start, start + remove));
                }
            } else {
                let indent = lines
                    .iter()
                    .map(|(_, t)| leading_whitespace(t).chars().count())
                    .min()
                    .unwrap_or(0);
                for (l, _) in &lines {
                    changes.push(Change::insert(self.line_start(*l) + indent, "# "));
                }
            }
        }
        self.apply_mapped(changes);
    }

    /// Indents every non-empty selected line by one level.
    pub fn indent_lines(&mut self) {
        let unit = self.config.indent.text();
        let changes = self
            .line_blocks()
            .into_iter()
            .flat_map(|(a, b)| a..=b)
            .filter(|&l| self.line_len(l) > 0)
            .map(|l| Change::insert(self.line_start(l), unit.clone()))
            .collect();
        self.apply_mapped(changes);
    }

    /// Shift+Tab: removes one indentation level from every selected line.
    pub fn dedent_lines(&mut self) {
        let width = match self.config.indent {
            Indent::Spaces(n) => usize::from(n.max(1)),
            Indent::Tab => self.config.tab_width.max(1),
        };
        let changes = self
            .line_blocks()
            .into_iter()
            .flat_map(|(a, b)| a..=b)
            .filter_map(|l| {
                let text = self.line_string(l);
                let remove = if text.starts_with('\t') {
                    1
                } else {
                    text.chars().take(width).take_while(|&c| c == ' ').count()
                };
                (remove > 0)
                    .then(|| Change::delete(self.line_start(l), self.line_start(l) + remove))
            })
            .collect();
        self.apply_mapped(changes);
    }

    /// Ctrl+G: one cursor at the start of the code on `line` (counted from 0).
    pub fn go_to_line(&mut self, line: usize) {
        let line = line.min(self.len_lines() - 1);
        let indent = leading_whitespace(&self.line_string(line)).chars().count();
        let pos = self.char_index(Position {
            line,
            column: indent,
        });
        self.set_cursor(pos);
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::tests::{ed, show};

    #[test]
    fn move_lines_up_and_down() {
        let mut e = ed("a\nb|\nc");
        e.move_lines(true);
        assert_eq!(show(&e), "b|\na\nc");
        e.move_lines(true);
        assert_eq!(show(&e), "b|\na\nc");
        e.move_lines(false);
        e.move_lines(false);
        assert_eq!(show(&e), "a\nc\nb|");
        e.move_lines(false);
        assert_eq!(show(&e), "a\nc\nb|");
        let mut e = ed("«a\nb»\nc");
        e.move_lines(false);
        assert_eq!(show(&e), "c\n«a\nb»");
    }

    #[test]
    fn selection_ending_at_line_start_leaves_that_line() {
        let mut e = ed("«a\n»b\nc");
        e.move_lines(false);
        assert_eq!(show(&e), "b\n«a\n»c");
    }

    #[test]
    fn duplicate_lines() {
        let mut e = ed("x|\ny");
        e.duplicate_lines(false);
        assert_eq!(show(&e), "x\nx|\ny");
        let mut e = ed("x|\ny");
        e.duplicate_lines(true);
        assert_eq!(show(&e), "x|\nx\ny");
        let mut e = ed("a|\nb\nc|");
        e.duplicate_lines(false);
        assert_eq!(show(&e), "a\na|\nb\nc\nc|");
    }

    #[test]
    fn delete_lines() {
        let mut e = ed("bir\nik|i\nüç");
        e.delete_lines();
        assert_eq!(show(&e), "bir\nüç|");
        let mut e = ed("bir\niki\nü|ç");
        e.delete_lines();
        assert_eq!(show(&e), "bir\ni|ki");
        let mut e = ed("tek|");
        e.delete_lines();
        assert_eq!(show(&e), "|");
        let mut e = ed("a|\nb\nc|\nd");
        e.delete_lines();
        assert_eq!(show(&e), "b|\nd|");
    }

    #[test]
    fn toggle_comment() {
        let mut e = ed("«if x:\n    y = 1\n\n    print(y)»");
        e.toggle_comment();
        assert_eq!(
            e.rope().to_string(),
            "# if x:\n#     y = 1\n\n#     print(y)"
        );
        e.toggle_comment();
        assert_eq!(e.rope().to_string(), "if x:\n    y = 1\n\n    print(y)");
        let mut e = ed("    a = 1|");
        e.toggle_comment();
        assert_eq!(show(&e), "    # a = 1|");
        let mut e = ed("    #a|");
        e.toggle_comment();
        assert_eq!(show(&e), "    a|");
    }

    #[test]
    fn indent_and_dedent() {
        let mut e = ed("«a\n\nb»");
        e.indent_lines();
        assert_eq!(show(&e), "«    a\n\n    b»");
        e.dedent_lines();
        assert_eq!(show(&e), "«a\n\nb»");
        let mut e = ed("  x|");
        e.dedent_lines();
        assert_eq!(show(&e), "x|");
        let mut e = ed("\t\tx|");
        e.dedent_lines();
        assert_eq!(show(&e), "\tx|");
    }

    #[test]
    fn go_to_line() {
        let mut e = ed("|a\n    b");
        e.go_to_line(1);
        assert_eq!(show(&e), "a\n    |b");
        e.go_to_line(99);
        assert_eq!(show(&e), "a\n    |b");
    }
}
