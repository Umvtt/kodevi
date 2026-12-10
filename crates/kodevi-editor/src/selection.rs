//! Cursors and selections. There is always at least one.

/// One cursor with an optional selection. `anchor` is where the selection
/// started and `head` is where the cursor is; they are equal for a plain
/// cursor. `goal` is the column (on screen, tabs expanded) that up and down
/// keep moving towards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub anchor: usize,
    pub head: usize,
    pub goal: Option<usize>,
}

impl Selection {
    pub fn cursor(pos: usize) -> Self {
        Self::new(pos, pos)
    }

    pub fn new(anchor: usize, head: usize) -> Self {
        Self {
            anchor,
            head,
            goal: None,
        }
    }

    pub fn start(&self) -> usize {
        self.anchor.min(self.head)
    }

    pub fn end(&self) -> usize {
        self.anchor.max(self.head)
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    pub fn range(&self) -> std::ops::Range<usize> {
        self.start()..self.end()
    }

    fn overlaps(&self, other: &Selection) -> bool {
        if self.is_empty() || other.is_empty() {
            self.start() <= other.end() && other.start() <= self.end()
        } else {
            self.start() < other.end() && other.start() < self.end()
        }
    }

    fn merge(self, other: Selection) -> Selection {
        let start = self.start().min(other.start());
        let end = self.end().max(other.end());
        if self.anchor > self.head {
            Selection::new(end, start)
        } else {
            Selection::new(start, end)
        }
    }
}

/// All cursors of an editor, sorted by position, never overlapping. One of
/// them is the primary cursor: the one the view follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selections {
    ranges: Vec<Selection>,
    primary: usize,
}

impl Selections {
    pub fn single(selection: Selection) -> Self {
        Self {
            ranges: vec![selection],
            primary: 0,
        }
    }

    /// Sorts the selections and merges the ones that overlap. `primary` is
    /// an index into `ranges` as given.
    ///
    /// # Panics
    ///
    /// If `ranges` is empty.
    pub fn new(ranges: Vec<Selection>, primary: usize) -> Self {
        assert!(!ranges.is_empty(), "an editor always has a cursor");
        let primary = primary.min(ranges.len() - 1);
        let mut indexed: Vec<(usize, Selection)> = ranges.into_iter().enumerate().collect();
        indexed.sort_by_key(|(_, s)| (s.start(), s.end()));
        let mut merged: Vec<Selection> = Vec::with_capacity(indexed.len());
        let mut new_primary = 0;
        for (index, selection) in indexed {
            match merged.last_mut() {
                Some(last) if last.overlaps(&selection) => {
                    let goal = last.goal;
                    *last = last.merge(selection);
                    last.goal = goal;
                }
                _ => merged.push(selection),
            }
            if index == primary {
                new_primary = merged.len() - 1;
            }
        }
        Self {
            ranges: merged,
            primary: new_primary,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Selection> {
        self.ranges.iter()
    }

    pub fn as_slice(&self) -> &[Selection] {
        &self.ranges
    }

    pub fn len(&self) -> usize {
        self.ranges.len()
    }

    pub fn is_empty(&self) -> bool {
        false
    }

    pub fn primary(&self) -> Selection {
        self.ranges[self.primary]
    }

    pub fn primary_index(&self) -> usize {
        self.primary
    }

    /// True when no selection has selected text (only plain cursors).
    pub fn all_empty(&self) -> bool {
        self.ranges.iter().all(Selection::is_empty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorted_and_merged() {
        let s = Selections::new(
            vec![
                Selection::new(10, 14),
                Selection::cursor(2),
                Selection::new(12, 20),
                Selection::cursor(2),
            ],
            2,
        );
        assert_eq!(
            s.as_slice(),
            &[Selection::cursor(2), Selection::new(10, 20)]
        );
        assert_eq!(s.primary_index(), 1);
    }

    #[test]
    fn touching_selections_stay_apart() {
        let s = Selections::new(vec![Selection::new(0, 3), Selection::new(3, 6)], 0);
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn backwards_selection_keeps_direction() {
        let s = Selections::new(vec![Selection::new(8, 4), Selection::new(6, 2)], 0);
        assert_eq!(s.primary(), Selection::new(8, 2));
    }
}
