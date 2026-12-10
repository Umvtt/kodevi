//! Changes to the text, and how positions move when the text changes.

use ropey::Rope;

/// Replace the `char` range `start..end` with `text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

impl Change {
    pub fn insert(at: usize, text: impl Into<String>) -> Self {
        Self {
            start: at,
            end: at,
            text: text.into(),
        }
    }

    pub fn delete(start: usize, end: usize) -> Self {
        Self {
            start,
            end,
            text: String::new(),
        }
    }

    fn is_noop(&self) -> bool {
        self.start == self.end && self.text.is_empty()
    }
}

/// Changes made together, all in the coordinates of the text before any of
/// them. They are sorted and never overlap.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeSet {
    changes: Vec<Change>,
}

impl ChangeSet {
    /// Sorts the changes and drops the ones that change nothing.
    ///
    /// # Panics
    ///
    /// In debug builds, if two changes overlap.
    pub fn new(mut changes: Vec<Change>) -> Self {
        changes.retain(|c| !c.is_noop());
        changes.sort_by_key(|c| (c.start, c.end));
        debug_assert!(
            changes.windows(2).all(|w| w[0].end <= w[1].start),
            "overlapping changes: {changes:?}"
        );
        Self { changes }
    }

    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// Applies the changes and returns the set that undoes them.
    pub fn apply(&self, rope: &mut Rope) -> ChangeSet {
        let mut inverse = Vec::with_capacity(self.changes.len());
        let mut delta: isize = 0;
        for c in &self.changes {
            let removed = rope.slice(c.start..c.end).to_string();
            let new_start = offset(c.start, delta);
            let inserted = c.text.chars().count();
            inverse.push(Change {
                start: new_start,
                end: new_start + inserted,
                text: removed,
            });
            delta += inserted as isize - (c.end - c.start) as isize;
        }
        for c in self.changes.iter().rev() {
            if c.start < c.end {
                rope.remove(c.start..c.end);
            }
            if !c.text.is_empty() {
                rope.insert(c.start, &c.text);
            }
        }
        ChangeSet { changes: inverse }
    }

    /// Where `pos` ends up after the changes. A position at an insertion
    /// point moves after the inserted text when `after` is true. A position
    /// inside a replaced range moves to the start of the new text, or to its
    /// end when it was at the end of the range.
    pub fn map(&self, pos: usize, after: bool) -> usize {
        let mut delta: isize = 0;
        for c in &self.changes {
            let inserted = c.text.chars().count();
            if pos < c.start {
                break;
            }
            let new_start = offset(c.start, delta);
            if pos > c.end {
                delta += inserted as isize - (c.end - c.start) as isize;
                continue;
            }
            if c.start == c.end {
                return if after {
                    new_start + inserted
                } else {
                    new_start
                };
            }
            return if pos == c.end {
                new_start + inserted
            } else {
                new_start
            };
        }
        offset(pos, delta)
    }
}

fn offset(pos: usize, delta: isize) -> usize {
    (pos as isize + delta).max(0) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_and_undo() {
        let mut rope = Rope::from_str("merhaba dünya");
        let set = ChangeSet::new(vec![
            Change {
                start: 8,
                end: 13,
                text: "Kodevi".into(),
            },
            Change::insert(0, "» "),
        ]);
        let inverse = set.apply(&mut rope);
        assert_eq!(rope.to_string(), "» merhaba Kodevi");
        inverse.apply(&mut rope);
        assert_eq!(rope.to_string(), "merhaba dünya");
    }

    #[test]
    fn noops_are_dropped() {
        let set = ChangeSet::new(vec![Change::insert(3, ""), Change::delete(2, 2)]);
        assert!(set.is_empty());
    }

    #[test]
    fn map_positions() {
        let set = ChangeSet::new(vec![Change::insert(2, "ab"), Change::delete(5, 7)]);
        assert_eq!(set.map(0, true), 0);
        assert_eq!(set.map(2, false), 2);
        assert_eq!(set.map(2, true), 4);
        assert_eq!(set.map(4, true), 6);
        assert_eq!(set.map(6, true), 7);
        assert_eq!(set.map(7, true), 7);
        assert_eq!(set.map(9, true), 9);
    }
}
