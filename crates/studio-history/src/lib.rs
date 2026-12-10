//! Snapshot-based undo and redo history for document state.

/// Tracks the current state and the snapshots needed to undo or redo changes.
#[derive(Debug, Clone, PartialEq)]
pub struct History<T> {
    current: T,
    undo: Vec<T>,
    redo: Vec<T>,
}

impl<T: Clone + PartialEq> History<T> {
    /// Creates a history with an initial state and no available operations.
    pub fn new(initial: T) -> Self {
        Self {
            current: initial,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// Returns the current state.
    pub fn current(&self) -> &T {
        &self.current
    }

    /// Returns whether an earlier state can be restored.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Returns whether a later state can be restored.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Records a new state, clearing redo history when the state changes.
    pub fn record(&mut self, next: T) {
        if self.current == next {
            return;
        }

        self.undo.push(self.current.clone());
        self.current = next;
        self.redo.clear();
    }

    /// Restores the previous state. Returns false when no undo is available.
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };

        self.redo.push(self.current.clone());
        self.current = previous;
        true
    }

    /// Restores the next state. Returns false when no redo is available.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };

        self.undo.push(self.current.clone());
        self.current = next;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::History;

    #[test]
    fn starts_with_initial_state_and_empty_history() {
        let history = History::new("initial");

        assert_eq!(history.current(), &"initial");
        assert!(!history.can_undo());
        assert!(!history.can_redo());
    }

    #[test]
    fn records_changes_and_undoes_them() {
        let mut history = History::new(1);
        history.record(2);
        history.record(3);

        assert_eq!(*history.current(), 3);
        assert!(history.can_undo());
        assert!(history.undo());
        assert_eq!(*history.current(), 2);
        assert!(history.undo());
        assert_eq!(*history.current(), 1);
        assert!(!history.can_undo());
    }

    #[test]
    fn redoes_undone_changes() {
        let mut history = History::new(1);
        history.record(2);
        history.record(3);

        assert!(history.undo());
        assert!(history.undo());
        assert!(history.redo());
        assert_eq!(*history.current(), 2);
        assert!(history.redo());
        assert_eq!(*history.current(), 3);
        assert!(!history.can_redo());
    }

    #[test]
    fn recording_same_state_does_not_create_history() {
        let mut history = History::new(7);
        history.record(7);

        assert_eq!(*history.current(), 7);
        assert!(!history.can_undo());
        assert!(!history.can_redo());
    }

    #[test]
    fn new_change_after_undo_clears_redo_history() {
        let mut history = History::new(1);
        history.record(2);
        history.record(3);
        assert!(history.undo());

        history.record(4);

        assert_eq!(*history.current(), 4);
        assert!(history.can_undo());
        assert!(!history.can_redo());
        assert!(history.undo());
        assert_eq!(*history.current(), 2);
    }

    #[test]
    fn empty_undo_and_redo_are_safe_no_ops() {
        let mut history = History::new(1);

        assert!(!history.undo());
        assert!(!history.redo());
        assert_eq!(*history.current(), 1);
    }
}
