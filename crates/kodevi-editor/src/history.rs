//! Undo and redo, in natural steps: typing a word, a run of deletes, or one
//! command is one step.

use std::collections::VecDeque;

use ropey::Rope;

use crate::change::ChangeSet;
use crate::selection::Selections;

/// How many steps a file keeps. A student will not reach it, and it keeps
/// memory bounded for a file that is edited all day.
pub(crate) const LIMIT: usize = 10_000;

/// What kind of edit a step is; only steps of the same kind merge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditKind {
    Typing,
    Deleting,
    Other,
}

struct Step {
    forward: ChangeSet,
    inverse: ChangeSet,
}

struct Group {
    id: u64,
    steps: Vec<Step>,
    before: Selections,
    after: Selections,
}

pub(crate) struct History {
    undo: VecDeque<Group>,
    redo: Vec<Group>,
    next_id: u64,
    /// The kind of the last group while it can still grow.
    open: Option<EditKind>,
}

impl History {
    pub(crate) fn new() -> Self {
        Self {
            undo: VecDeque::new(),
            redo: Vec::new(),
            next_id: 1,
            open: None,
        }
    }

    pub(crate) fn record(
        &mut self,
        forward: ChangeSet,
        inverse: ChangeSet,
        before: Selections,
        after: Selections,
        kind: EditKind,
        merge: bool,
    ) {
        self.redo.clear();
        let step = Step { forward, inverse };
        if merge
            && self.open == Some(kind)
            && kind != EditKind::Other
            && let Some(group) = self.undo.back_mut()
        {
            group.steps.push(step);
            group.after = after;
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.undo.push_back(Group {
            id,
            steps: vec![step],
            before,
            after,
        });
        if self.undo.len() > LIMIT {
            self.undo.pop_front();
        }
        self.open = (kind != EditKind::Other).then_some(kind);
    }

    /// The next edit starts a new step.
    pub(crate) fn close(&mut self) {
        self.open = None;
    }

    /// Undoes the last group. `applied` sees each change set as applied,
    /// with ranges in the new text.
    pub(crate) fn undo(
        &mut self,
        rope: &mut Rope,
        mut applied: impl FnMut(&ChangeSet, &Rope),
    ) -> Option<Selections> {
        let group = self.undo.pop_back()?;
        for step in group.steps.iter().rev() {
            let done = step.inverse.apply(rope);
            applied(&done, rope);
        }
        let before = group.before.clone();
        self.redo.push(group);
        self.open = None;
        Some(before)
    }

    pub(crate) fn redo(
        &mut self,
        rope: &mut Rope,
        mut applied: impl FnMut(&ChangeSet, &Rope),
    ) -> Option<Selections> {
        let group = self.redo.pop()?;
        for step in &group.steps {
            let done = step.forward.apply(rope);
            applied(&done, rope);
        }
        let after = group.after.clone();
        self.undo.push_back(group);
        self.open = None;
        Some(after)
    }

    pub(crate) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub(crate) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Names the current state: equal ids mean equal text.
    pub(crate) fn current_id(&self) -> u64 {
        self.undo.back().map_or(0, |g| g.id)
    }
}
