use ratatui::style::Color;

/// What a dialog is about; picks the frame colour and the default icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tone {
    /// Neutral accent (the default).
    #[default]
    Accent,
    /// Information.
    Info,
    /// Something worked.
    Success,
    /// Needs attention, e.g. a confirmation.
    Warning,
    /// Something failed.
    Error,
}

impl Tone {
    /// The default frame colour of the tone.
    #[must_use]
    pub const fn color(self) -> Color {
        match self {
            Self::Accent => Color::Cyan,
            Self::Info => Color::Blue,
            Self::Success => Color::Green,
            Self::Warning => Color::Yellow,
            Self::Error => Color::Red,
        }
    }

    /// A one-cell icon for the title.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Accent => "◆",
            Self::Info => "ℹ",
            Self::Success => "✔",
            Self::Warning => "⚠",
            Self::Error => "✖",
        }
    }
}
