#[cfg(feature = "crossterm")]
use ratatui::crossterm::event::KeyEvent;

/// What the user did to a dialog, from [`DialogState::handle_key`] or
/// [`Dialog::handle_mouse`](crate::Dialog::handle_mouse).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DialogEvent {
    /// Enter (or a click) on the button with this index; `0` for a dialog without buttons.
    Pressed(usize),
    /// Esc.
    Cancelled,
}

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

    /// Move the selection and answer from a key event: ←/→, `h`/`l`, Tab and Shift-Tab choose,
    /// Enter presses, Esc cancels. Anything else gives `None`. Key releases are ignored.
    ///
    /// ```
    /// use ratatui::crossterm::event::{KeyCode, KeyEvent};
    /// use tui_dialogs::{DialogEvent, DialogState};
    /// let mut s = DialogState::new(2);
    /// assert_eq!(s.handle_key(KeyEvent::from(KeyCode::Right)), None);
    /// assert_eq!(s.handle_key(KeyEvent::from(KeyCode::Enter)), Some(DialogEvent::Pressed(1)));
    /// assert_eq!(s.handle_key(KeyEvent::from(KeyCode::Esc)), Some(DialogEvent::Cancelled));
    /// ```
    #[cfg(feature = "crossterm")]
    pub fn handle_key(&mut self, key: KeyEvent) -> Option<DialogEvent> {
        use ratatui::crossterm::event::{KeyCode, KeyEventKind};
        if key.kind == KeyEventKind::Release {
            return None;
        }
        match key.code {
            KeyCode::Right | KeyCode::Tab | KeyCode::Char('l') => self.next(),
            KeyCode::Left | KeyCode::BackTab | KeyCode::Char('h') => self.prev(),
            KeyCode::Enter => return Some(DialogEvent::Pressed(self.selected)),
            KeyCode::Esc => return Some(DialogEvent::Cancelled),
            _ => {}
        }
        None
    }

    /// Called by the dialog when rendering: a changed button count keeps the selection valid.
    pub(crate) const fn sync(&mut self, count: usize) {
        self.count = count;
        if self.selected >= count {
            self.selected = count.saturating_sub(1);
        }
    }
}

/// Which field of a [`Form`](crate::Form) has the focus. Keep it in your app state.
///
/// ```
/// use tui_dialogs::FormState;
/// let mut f = FormState::new(3);
/// f.prev();
/// assert_eq!(f.focus(), 2); // wraps
/// f.next();
/// assert_eq!(f.focus(), 0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FormState {
    focus: usize,
    count: usize,
}

impl FormState {
    /// A form of `count` fields, the first focused.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self { focus: 0, count }
    }

    /// Index of the focused field.
    #[must_use]
    pub const fn focus(&self) -> usize {
        self.focus
    }

    /// Number of fields.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Focus the next field, wrapping.
    pub const fn next(&mut self) {
        if self.count > 0 {
            self.focus = (self.focus + 1) % self.count;
        }
    }

    /// Focus the previous field, wrapping.
    pub const fn prev(&mut self) {
        if self.count > 0 {
            self.focus = (self.focus + self.count - 1) % self.count;
        }
    }

    /// Focus field `index` (ignored when out of range).
    pub const fn set_focus(&mut self, index: usize) {
        if index < self.count {
            self.focus = index;
        }
    }

    /// Move the focus from a key event: Tab and ↓ go on, Shift-Tab and ↑ go back. Returns
    /// whether the key was used.
    #[cfg(feature = "crossterm")]
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        use ratatui::crossterm::event::{KeyCode, KeyEventKind};
        if key.kind == KeyEventKind::Release {
            return false;
        }
        match key.code {
            KeyCode::Tab | KeyCode::Down => self.next(),
            KeyCode::BackTab | KeyCode::Up => self.prev(),
            _ => return false,
        }
        true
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

    #[test]
    fn empty_form_state_never_moves() {
        let mut f = FormState::new(0);
        f.next();
        f.prev();
        f.set_focus(2);
        assert_eq!(f.focus(), 0);
    }

    #[cfg(feature = "crossterm")]
    #[test]
    fn dialog_keys_choose_press_and_cancel() {
        use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
        let key = |c| KeyEvent::from(c);
        let mut s = DialogState::new(3);
        assert_eq!(s.handle_key(key(KeyCode::Char('h'))), None);
        assert_eq!(s.selected(), 2, "wraps left");
        assert_eq!(
            s.handle_key(key(KeyCode::Enter)),
            Some(DialogEvent::Pressed(2))
        );
        assert_eq!(
            DialogState::new(0).handle_key(key(KeyCode::Enter)),
            Some(DialogEvent::Pressed(0))
        );
        let release =
            KeyEvent::new_with_kind(KeyCode::Enter, KeyModifiers::NONE, KeyEventKind::Release);
        assert_eq!(s.handle_key(release), None);
    }

    #[cfg(feature = "crossterm")]
    #[test]
    fn form_keys_move_the_focus() {
        use ratatui::crossterm::event::{KeyCode, KeyEvent};
        let mut f = FormState::new(2);
        assert!(f.handle_key(KeyEvent::from(KeyCode::Tab)));
        assert_eq!(f.focus(), 1);
        assert!(f.handle_key(KeyEvent::from(KeyCode::Up)));
        assert!(!f.handle_key(KeyEvent::from(KeyCode::Char('x'))));
    }
}
