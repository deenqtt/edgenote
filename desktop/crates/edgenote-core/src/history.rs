//! Bounded plain-text undo/redo snapshot stack matching `extension/lib/history.js`.

/// Default maximum number of history snapshots retained per note.
pub const DEFAULT_MAX_HISTORY: usize = 100;

/// Bounded linear undo/redo snapshot stack for a single note's plain-text content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoStack {
    max_size: usize,
    entries: Vec<String>,
    index: usize,
}

impl Default for UndoStack {
    fn default() -> Self {
        Self::new("", DEFAULT_MAX_HISTORY)
    }
}

impl UndoStack {
    /// Creates a stack seeded with `initial` and bounded to `max_size.max(2)` entries.
    pub fn new(initial: impl Into<String>, max_size: usize) -> Self {
        let capped = max_size.max(2);
        Self {
            max_size: capped,
            entries: vec![initial.into()],
            index: 0,
        }
    }

    /// Returns the snapshot at the current cursor position.
    pub fn current(&self) -> &str {
        &self.entries[self.index]
    }

    /// Returns `true` when at least one older snapshot is available to undo to.
    pub fn can_undo(&self) -> bool {
        self.index > 0
    }

    /// Returns `true` when at least one newer snapshot is available to redo to.
    pub fn can_redo(&self) -> bool {
        self.index + 1 < self.entries.len()
    }

    /// Pushes a new snapshot, discarding any redo branch and evicting oldest entries past `max_size`.
    /// Returns `false` if `value` equals the current snapshot.
    pub fn push(&mut self, value: impl Into<String>) -> bool {
        let value = value.into();
        if value == self.entries[self.index] {
            return false;
        }

        if self.index + 1 < self.entries.len() {
            self.entries.truncate(self.index + 1);
        }

        self.entries.push(value);

        if self.entries.len() > self.max_size {
            let overflow = self.entries.len() - self.max_size;
            self.entries.drain(0..overflow);
        }

        self.index = self.entries.len() - 1;
        true
    }

    /// Steps backward one snapshot and returns it, or `None` if at the oldest entry.
    pub fn undo(&mut self) -> Option<&str> {
        if !self.can_undo() {
            return None;
        }
        self.index -= 1;
        Some(&self.entries[self.index])
    }

    /// Steps forward one snapshot and returns it, or `None` if at the newest entry.
    pub fn redo(&mut self) -> Option<&str> {
        if !self.can_redo() {
            return None;
        }
        self.index += 1;
        Some(&self.entries[self.index])
    }

    /// Clears all history and seeds the stack with a single `initial` snapshot.
    pub fn reset(&mut self, initial: impl Into<String>) {
        self.entries.clear();
        self.entries.push(initial.into());
        self.index = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_initial_snapshot_and_cannot_undo_or_redo() {
        let mut stack = UndoStack::new("hello", DEFAULT_MAX_HISTORY);
        assert_eq!(stack.current(), "hello");
        assert!(!stack.can_undo());
        assert!(!stack.can_redo());
        assert_eq!(stack.undo(), None);
        assert_eq!(stack.redo(), None);
    }

    #[test]
    fn pushes_distinct_snapshots_and_supports_undo_and_redo() {
        let mut stack = UndoStack::new("", DEFAULT_MAX_HISTORY);
        assert!(stack.push("a"));
        assert!(stack.push("ab"));
        assert!(stack.push("abc"));

        assert_eq!(stack.current(), "abc");
        assert!(stack.can_undo());
        assert_eq!(stack.undo(), Some("ab"));
        assert_eq!(stack.undo(), Some("a"));
        assert_eq!(stack.undo(), Some(""));
        assert!(!stack.can_undo());
        assert_eq!(stack.undo(), None);

        assert!(stack.can_redo());
        assert_eq!(stack.redo(), Some("a"));
        assert_eq!(stack.redo(), Some("ab"));
        assert_eq!(stack.redo(), Some("abc"));
        assert!(!stack.can_redo());
        assert_eq!(stack.redo(), None);
    }

    #[test]
    fn ignores_duplicate_consecutive_snapshots() {
        let mut stack = UndoStack::new("same", DEFAULT_MAX_HISTORY);
        assert!(!stack.push("same"));
        assert!(!stack.can_undo());
    }

    #[test]
    fn clears_redo_branch_when_pushing_after_undo() {
        let mut stack = UndoStack::new("v1", DEFAULT_MAX_HISTORY);
        stack.push("v2");
        stack.push("v3");
        assert_eq!(stack.undo(), Some("v2"));
        assert!(stack.push("v2-branch"));
        assert!(!stack.can_redo());
        assert_eq!(stack.current(), "v2-branch");
        assert_eq!(stack.undo(), Some("v2"));
    }

    #[test]
    fn enforces_max_size_cap_and_minimum_two() {
        let mut stack = UndoStack::new("0", 3);
        stack.push("1");
        stack.push("2");
        stack.push("3");
        stack.push("4");

        assert_eq!(stack.current(), "4");
        assert_eq!(stack.undo(), Some("3"));
        assert_eq!(stack.undo(), Some("2"));
        assert_eq!(stack.undo(), None);

        // max_size < 2 is clamped to 2
        let mut min_stack = UndoStack::new("a", 0);
        min_stack.push("b");
        min_stack.push("c");
        assert_eq!(min_stack.undo(), Some("b"));
        assert_eq!(min_stack.undo(), None);
    }

    #[test]
    fn reset_replaces_history_with_single_snapshot() {
        let mut stack = UndoStack::new("first", DEFAULT_MAX_HISTORY);
        stack.push("second");
        stack.push("third");
        stack.undo();

        stack.reset("fresh");
        assert_eq!(stack.current(), "fresh");
        assert!(!stack.can_undo());
        assert!(!stack.can_redo());
        assert_eq!(stack.undo(), None);
        assert_eq!(stack.redo(), None);
    }
}
