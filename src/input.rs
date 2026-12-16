#[cfg(feature = "crossterm")]
use ratatui::crossterm::event::KeyEvent;

/// The text of an [`Input`](crate::Input) and the cursor in it. Keep it in your app state
/// and feed it from your key handler (`insert` for characters, `backspace`, `left`, …).
///
/// The cursor counts `char`s, not grapheme clusters.
///
/// ```
/// use tui_dialogs::InputState;
/// let mut s = InputState::default();
/// for c in "helo".chars() {
///     s.insert(c);
/// }
/// s.left();
/// s.insert('l');
/// assert_eq!(s.value(), "hello");
/// s.home();
/// s.delete();
/// assert_eq!(s.value(), "ello");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InputState {
    text: String,
    /// Cursor position in chars, `0..=len`.
    cursor: usize,
    max_len: Option<usize>,
}

impl InputState {
    /// An empty input.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An input that starts with `text`, cursor at the end.
    #[must_use]
    pub fn with_text(text: impl Into<String>) -> Self {
        let text = text.into();
        let cursor = text.chars().count();
        Self {
            text,
            cursor,
            max_len: None,
        }
    }

    /// Refuse to grow beyond `chars` characters.
    #[must_use]
    pub const fn max_len(mut self, chars: usize) -> Self {
        self.max_len = Some(chars);
        self
    }

    /// The text.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.text
    }

    /// Whether the text is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Cursor position in characters (`0` is before the first one).
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Byte offset of char index `i`.
    fn byte(&self, i: usize) -> usize {
        self.text
            .char_indices()
            .nth(i)
            .map_or(self.text.len(), |(b, _)| b)
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    /// Insert `c` at the cursor. Control characters and a full input are ignored.
    pub fn insert(&mut self, c: char) {
        if c.is_control() || self.max_len.is_some_and(|m| self.len() >= m) {
            return;
        }
        let at = self.byte(self.cursor);
        self.text.insert(at, c);
        self.cursor += 1;
    }

    /// Insert every character of `s` (a paste); newlines and other control characters are skipped.
    pub fn insert_str(&mut self, s: &str) {
        for c in s.chars() {
            self.insert(c);
        }
    }

    /// Delete the character before the cursor.
    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.cursor -= 1;
        let at = self.byte(self.cursor);
        self.text.remove(at);
    }

    /// Delete the character under the cursor.
    pub fn delete(&mut self) {
        if self.cursor < self.len() {
            let at = self.byte(self.cursor);
            self.text.remove(at);
        }
    }

    /// Delete the word before the cursor (Ctrl+W).
    pub fn delete_word(&mut self) {
        while self.cursor > 0 && self.char_before().is_some_and(char::is_whitespace) {
            self.backspace();
        }
        while self.cursor > 0 && self.char_before().is_some_and(|c| !c.is_whitespace()) {
            self.backspace();
        }
    }

    /// Delete everything before the cursor (Ctrl+U).
    pub fn delete_to_start(&mut self) {
        let at = self.byte(self.cursor);
        self.text.drain(..at);
        self.cursor = 0;
    }

    /// Delete everything from the cursor on (Ctrl+K).
    pub fn delete_to_end(&mut self) {
        let at = self.byte(self.cursor);
        self.text.truncate(at);
    }

    fn char_before(&self) -> Option<char> {
        self.cursor
            .checked_sub(1)
            .and_then(|i| self.text.chars().nth(i))
    }

    /// Cursor one character left.
    pub const fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    /// Cursor one character right.
    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.len());
    }

    /// Cursor to the start.
    pub const fn home(&mut self) {
        self.cursor = 0;
    }

    /// Cursor to the end.
    pub fn end(&mut self) {
        self.cursor = self.len();
    }

    /// Remove all text.
    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
    }

    /// Replace the text; the cursor goes to the end.
    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.cursor = self.len();
    }

    /// Take the text out, leaving the input empty.
    pub fn take(&mut self) -> String {
        self.cursor = 0;
        std::mem::take(&mut self.text)
    }
}

#[cfg(feature = "crossterm")]
impl InputState {
    /// Edit the text from a key event: characters, Backspace, Delete, ←/→, Home/End, and
    /// Ctrl+W (word), Ctrl+U (to start), Ctrl+K (to end), Ctrl+A / Ctrl+E (start / end).
    /// Returns whether the key was used; Enter, Esc, Tab and ↑/↓ are left to you. Key releases
    /// are ignored (Windows sends them).
    ///
    /// ```
    /// use ratatui::crossterm::event::{KeyCode, KeyEvent};
    /// use tui_dialogs::InputState;
    /// let mut s = InputState::new();
    /// assert!(s.handle_key(KeyEvent::from(KeyCode::Char('h'))));
    /// assert!(s.handle_key(KeyEvent::from(KeyCode::Char('i'))));
    /// assert!(!s.handle_key(KeyEvent::from(KeyCode::Enter)));
    /// assert_eq!(s.value(), "hi");
    /// ```
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        use ratatui::crossterm::event::{KeyCode, KeyEventKind, KeyModifiers};
        if key.kind == KeyEventKind::Release {
            return false;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if key.modifiers.contains(KeyModifiers::ALT) {
            return false;
        }
        match key.code {
            KeyCode::Char('w') if ctrl => self.delete_word(),
            KeyCode::Char('u') if ctrl => self.delete_to_start(),
            KeyCode::Char('k') if ctrl => self.delete_to_end(),
            KeyCode::Char('a') if ctrl => self.home(),
            KeyCode::Char('e') if ctrl => self.end(),
            KeyCode::Char(_) if ctrl => return false,
            KeyCode::Char(c) => self.insert(c),
            KeyCode::Backspace => self.backspace(),
            KeyCode::Delete => self.delete(),
            KeyCode::Left => self.left(),
            KeyCode::Right => self.right(),
            KeyCode::Home => self.home(),
            KeyCode::End => self.end(),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_at_the_cursor_with_multibyte_chars() {
        let mut s = InputState::with_text("héllo");
        s.home();
        s.right();
        s.delete();
        assert_eq!(s.value(), "hllo");
        s.insert('é');
        s.end();
        s.backspace();
        assert_eq!(s.value(), "héll");
        assert_eq!(s.cursor(), 4);
    }

    #[test]
    fn controls_and_max_len_are_refused() {
        let mut s = InputState::new().max_len(3);
        s.insert_str("a\nb\tcde");
        assert_eq!(s.value(), "abc");
    }

    #[test]
    fn delete_word_eats_trailing_space_then_the_word() {
        let mut s = InputState::with_text("one two  ");
        s.delete_word();
        assert_eq!(s.value(), "one ");
        s.delete_word();
        assert_eq!(s.value(), "");
        s.delete_word();
    }

    #[test]
    fn movement_is_clamped_and_take_empties() {
        let mut s = InputState::with_text("ab");
        s.right();
        s.right();
        assert_eq!(s.cursor(), 2);
        s.home();
        s.left();
        assert_eq!(s.cursor(), 0);
        assert_eq!(s.take(), "ab");
        assert!(s.is_empty());
        assert_eq!(s.cursor(), 0);
    }

    #[test]
    fn delete_to_start_and_end_split_at_the_cursor() {
        let mut s = InputState::with_text("héllo wörld");
        s.home();
        for _ in 0..5 {
            s.right();
        }
        s.delete_to_end();
        assert_eq!(s.value(), "héllo");
        s.left();
        s.delete_to_start();
        assert_eq!(s.value(), "o");
        assert_eq!(s.cursor(), 0);
    }

    #[cfg(feature = "crossterm")]
    #[test]
    fn handle_key_edits_and_ignores_the_rest() {
        use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
        let mut s = InputState::new();
        let key = |c| KeyEvent::from(c);
        for c in "one two".chars() {
            assert!(s.handle_key(key(KeyCode::Char(c))));
        }
        let ctrl = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
        assert!(s.handle_key(ctrl('w')));
        assert_eq!(s.value(), "one ");
        assert!(s.handle_key(ctrl('u')));
        assert!(s.is_empty());
        assert!(
            !s.handle_key(ctrl('c')),
            "unknown control chords are left alone"
        );
        assert!(!s.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT)));
        assert!(!s.handle_key(key(KeyCode::Enter)) && !s.handle_key(key(KeyCode::Tab)));
        let release = KeyEvent::new_with_kind(
            KeyCode::Char('z'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        );
        assert!(!s.handle_key(release));
        assert!(s.is_empty());
    }
}
