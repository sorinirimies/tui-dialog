/// Which button of a [`Dialog`](crate::Dialog) is selected. Keep it in your app state
/// and move it from your key handler; rendering keeps `count` in step with the dialog.
///
/// ```
/// use tui_dialogs::DialogState;
/// let mut s = DialogState::new(2);
/// s.next();
/// assert_eq!(s.selected(), 1);
/// s.next();
/// assert_eq!(s.selected(), 0); // wraps
/// s.prev();
/// assert_eq!(s.selected(), 1);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DialogState {
    selected: usize,
    count: usize,
}

impl DialogState {
    /// A state for a dialog with `count` buttons, first one selected.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self { selected: 0, count }
    }

    /// Index of the selected button (always `< count`, `0` without buttons).
    #[must_use]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    /// Number of buttons.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Select the next button, wrapping around.
    pub const fn next(&mut self) {
        if self.count > 0 {
            self.selected = (self.selected + 1) % self.count;
        }
    }

    /// Select the previous button, wrapping around.
    pub const fn prev(&mut self) {
        if self.count > 0 {
            self.selected = (self.selected + self.count - 1) % self.count;
        }
    }

    /// Select button `index` (ignored when out of range).
    pub const fn select(&mut self, index: usize) {
        if index < self.count {
            self.selected = index;
        }
    }

    /// Called by the dialog when rendering: a changed button count keeps the selection valid.
    pub(crate) const fn sync(&mut self, count: usize) {
        self.count = count;
        if self.selected >= count {
            self.selected = count.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_never_moves() {
        let mut s = DialogState::new(0);
        s.next();
        s.prev();
        s.select(3);
        assert_eq!(s.selected(), 0);
    }

    #[test]
    fn sync_clamps_the_selection() {
        let mut s = DialogState::new(5);
        s.select(4);
        s.sync(2);
        assert_eq!((s.selected(), s.count()), (1, 2));
        s.sync(0);
        assert_eq!(s.selected(), 0);
    }

    #[test]
    fn select_ignores_out_of_range() {
        let mut s = DialogState::new(2);
        s.select(1);
        s.select(9);
        assert_eq!(s.selected(), 1);
    }
}
