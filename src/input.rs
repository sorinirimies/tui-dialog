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
}
