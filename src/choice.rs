#[cfg(feature = "crossterm")]
use ratatui::crossterm::event::KeyEvent;

/// Which row of a [`Choices`](crate::Choices) list the cursor is on, and which rows are
/// ticked (multi-select). Keep it in your app state and move it from your key handler.
///
/// ```
/// use tui_dialogs::ChoiceState;
/// let mut s = ChoiceState::new(3);
/// s.next();
/// s.toggle();
/// s.prev();
/// s.prev(); // wraps to the last
/// s.toggle();
/// assert_eq!(s.selected(), 2);
/// assert_eq!(s.checked(), [1, 2]);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChoiceState {
    selected: usize,
    checked: Vec<bool>,
}

impl ChoiceState {
    /// A state for a list of `len` rows, cursor on the first, nothing ticked.
    #[must_use]
    pub fn new(len: usize) -> Self {
        Self {
            selected: 0,
            checked: vec![false; len],
        }
    }

    /// Number of rows.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.checked.len()
    }

    /// Whether the list has no rows.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.checked.is_empty()
    }

    /// Row the cursor is on (`0` for an empty list).
    #[must_use]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    /// Cursor to the next row, wrapping.
    pub const fn next(&mut self) {
        if !self.checked.is_empty() {
            self.selected = (self.selected + 1) % self.checked.len();
        }
    }

    /// Cursor to the previous row, wrapping.
    pub const fn prev(&mut self) {
        if !self.checked.is_empty() {
            self.selected = (self.selected + self.checked.len() - 1) % self.checked.len();
        }
    }

    /// Cursor to the first row.
    pub const fn first(&mut self) {
        self.selected = 0;
    }

    /// Cursor to the last row.
    pub const fn last(&mut self) {
        self.selected = self.checked.len().saturating_sub(1);
    }

    /// Cursor to row `index` (ignored when out of range).
    pub const fn select(&mut self, index: usize) {
        if index < self.checked.len() {
            self.selected = index;
        }
    }

    /// Tick or untick the row under the cursor.
    pub fn toggle(&mut self) {
        if let Some(c) = self.checked.get_mut(self.selected) {
            *c = !*c;
        }
    }

    /// Whether row `index` is ticked.
    #[must_use]
    pub fn is_checked(&self, index: usize) -> bool {
        self.checked.get(index).copied().unwrap_or(false)
    }

    /// Tick or untick row `index` (ignored when out of range).
    pub fn set_checked(&mut self, index: usize, on: bool) {
        if let Some(c) = self.checked.get_mut(index) {
            *c = on;
        }
    }

    /// Indices of the ticked rows, in order.
    #[must_use]
    pub fn checked(&self) -> Vec<usize> {
        self.checked
            .iter()
            .enumerate()
            .filter_map(|(i, on)| on.then_some(i))
            .collect()
    }

    /// Change the number of rows; ticks of rows that remain are kept and the cursor is clamped.
    pub fn set_len(&mut self, len: usize) {
        self.checked.resize(len, false);
        self.selected = self.selected.min(len.saturating_sub(1));
    }
}

#[cfg(feature = "crossterm")]
impl ChoiceState {
    /// Move and tick from a key event: ↑/↓ (or `k`/`j`), PageUp/PageDown (five rows), Home/End
    /// and Space. Returns whether the key was used; Enter and Esc are left to you.
    ///
    /// ```
    /// use ratatui::crossterm::event::{KeyCode, KeyEvent};
    /// use tui_dialogs::ChoiceState;
    /// let mut s = ChoiceState::new(3);
    /// assert!(s.handle_key(KeyEvent::from(KeyCode::Down)));
    /// assert!(s.handle_key(KeyEvent::from(KeyCode::Char(' '))));
    /// assert_eq!((s.selected(), s.checked()), (1, vec![1]));
    /// ```
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        use ratatui::crossterm::event::{KeyCode, KeyEventKind};
        if key.kind == KeyEventKind::Release {
            return false;
        }
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => self.next(),
            KeyCode::Up | KeyCode::Char('k') => self.prev(),
            KeyCode::PageDown => (0..5).for_each(|_| self.step_down()),
            KeyCode::PageUp => (0..5).for_each(|_| self.step_up()),
            KeyCode::Home => self.first(),
            KeyCode::End => self.last(),
            KeyCode::Char(' ') => self.toggle(),
            _ => return false,
        }
        true
    }

    /// Down without wrapping (paging stops at the end).
    fn step_down(&mut self) {
        self.select((self.selected + 1).min(self.checked.len().saturating_sub(1)));
    }

    /// Up without wrapping.
    fn step_up(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_list_never_moves_or_panics() {
        let mut s = ChoiceState::new(0);
        s.next();
        s.prev();
        s.toggle();
        s.select(4);
        s.last();
        assert_eq!((s.selected(), s.checked()), (0, vec![]));
    }

    #[test]
    fn set_len_keeps_ticks_and_clamps_the_cursor() {
        let mut s = ChoiceState::new(5);
        s.select(4);
        s.toggle();
        s.set_checked(1, true);
        s.set_len(3);
        assert_eq!((s.selected(), s.checked()), (2, vec![1]));
        s.set_len(0);
        assert_eq!(s.selected(), 0);
    }

    #[cfg(feature = "crossterm")]
    #[test]
    fn keys_move_page_and_tick_without_panicking_on_empty_lists() {
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        let key = |c| KeyEvent::from(c);
        let mut s = ChoiceState::new(8);
        assert!(s.handle_key(key(KeyCode::PageDown)));
        assert_eq!(s.selected(), 5);
        assert!(s.handle_key(key(KeyCode::PageDown)));
        assert_eq!(s.selected(), 7, "paging stops at the end");
        assert!(s.handle_key(key(KeyCode::Home)) && s.selected() == 0);
        assert!(!s.handle_key(key(KeyCode::Enter)));
        let mut empty = ChoiceState::new(0);
        for c in [
            KeyCode::Down,
            KeyCode::PageUp,
            KeyCode::End,
            KeyCode::Char(' '),
        ] {
            empty.handle_key(key(c));
        }
    }
}
