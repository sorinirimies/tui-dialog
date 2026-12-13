use ratatui::style::Color;

use crate::Tone;

/// App-wide colours of every dialog: one value you build once from your own palette
/// and hand to each [`Dialog`](crate::Dialog) with `.theme(..)`.
///
/// ```
/// use ratatui::style::Color;
/// use tui_dialogs::DialogTheme;
/// let t = DialogTheme::default().error(Color::Rgb(255, 85, 85)).background(Color::Rgb(30, 30, 40));
/// assert_eq!(t.color(tui_dialogs::Tone::Error), Color::Rgb(255, 85, 85));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogTheme {
    accent: Color,
    info: Color,
    success: Color,
    warning: Color,
    error: Color,
    muted: Color,
    foreground: Option<Color>,
    background: Option<Color>,
}

impl Default for DialogTheme {
    fn default() -> Self {
        Self {
            accent: Tone::Accent.color(),
            info: Tone::Info.color(),
            success: Tone::Success.color(),
            warning: Tone::Warning.color(),
            error: Tone::Error.color(),
            muted: Color::DarkGray,
            foreground: None,
            background: None,
        }
    }
}

impl DialogTheme {
    /// The colour a [`Tone`] has in this theme.
    #[must_use]
    pub const fn color(&self, tone: Tone) -> Color {
        match tone {
            Tone::Accent => self.accent,
            Tone::Info => self.info,
            Tone::Success => self.success,
            Tone::Warning => self.warning,
            Tone::Error => self.error,
        }
    }

    /// Colour of the hint line and other secondary text.
    #[must_use]
    pub const fn muted_color(&self) -> Color {
        self.muted
    }

    /// Text colour of the dialog body, if the theme sets one.
    #[must_use]
    pub const fn foreground_color(&self) -> Option<Color> {
        self.foreground
    }

    /// Background colour of the dialog, if the theme sets one.
    #[must_use]
    pub const fn background_color(&self) -> Option<Color> {
        self.background
    }

    /// Colour of [`Tone::Accent`].
    #[must_use]
    pub const fn accent(mut self, c: Color) -> Self {
        self.accent = c;
        self
    }

    /// Colour of [`Tone::Info`].
    #[must_use]
    pub const fn info(mut self, c: Color) -> Self {
        self.info = c;
        self
    }

    /// Colour of [`Tone::Success`].
    #[must_use]
    pub const fn success(mut self, c: Color) -> Self {
        self.success = c;
        self
    }

    /// Colour of [`Tone::Warning`].
    #[must_use]
    pub const fn warning(mut self, c: Color) -> Self {
        self.warning = c;
        self
    }

    /// Colour of [`Tone::Error`].
    #[must_use]
    pub const fn error(mut self, c: Color) -> Self {
        self.error = c;
        self
    }

    /// Colour of the hint line.
    #[must_use]
    pub const fn muted(mut self, c: Color) -> Self {
        self.muted = c;
        self
    }

    /// Body text colour.
    #[must_use]
    pub const fn foreground(mut self, c: Color) -> Self {
        self.foreground = Some(c);
        self
    }

    /// Dialog background colour (also makes the box opaque in colour, not just in text).
    #[must_use]
    pub const fn background(mut self, c: Color) -> Self {
        self.background = Some(c);
        self
    }
}
