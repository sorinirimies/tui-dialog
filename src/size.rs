/// How wide or tall a [`Dialog`](crate::Dialog) is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Size {
    /// As much as the content needs.
    #[default]
    Auto,
    /// This many columns or rows.
    Fixed(u16),
    /// This percentage (0–100) of the area.
    Percent(u16),
}

impl Size {
    /// The length in `available` cells; [`Size::Auto`] gives `available`.
    ///
    /// ```
    /// use tui_dialogs::Size;
    /// assert_eq!(Size::Percent(50).resolve(80), 40);
    /// assert_eq!(Size::Fixed(10).resolve(80), 10);
    /// ```
    #[must_use]
    pub fn resolve(self, available: u16) -> u16 {
        match self {
            Self::Auto => available,
            Self::Fixed(n) => n,
            Self::Percent(p) => u16::try_from(u32::from(available) * u32::from(p.min(100)) / 100)
                .unwrap_or(available),
        }
    }
}

/// A ready-made width and height for a [`Dialog`](crate::Dialog); see
/// [`Dialog::size`](crate::Dialog::size). Set `width` or `height` afterwards to tweak one side.
///
/// ```
/// use tui_dialogs::{DialogSize, Size};
/// assert_eq!(DialogSize::Small.width(), Size::Fixed(40));
/// assert_eq!(DialogSize::Large.height(), Size::Percent(60));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DialogSize {
    /// 40 columns, as tall as the content: a toast or a short question.
    Small,
    /// 60 columns, as tall as the content (the default).
    #[default]
    Medium,
    /// 80 columns, 60 % of the height: a message with details.
    Large,
    /// 90 % of the width (at most 120 columns by default), 80 % of the height: a log or a report.
    Huge,
    /// The whole area.
    Full,
}

impl DialogSize {
    /// The width of the preset.
    #[must_use]
    pub const fn width(self) -> Size {
        match self {
            Self::Small => Size::Fixed(40),
            Self::Medium => Size::Fixed(60),
            Self::Large => Size::Fixed(80),
            Self::Huge => Size::Percent(90),
            Self::Full => Size::Percent(100),
        }
    }

    /// The height of the preset.
    #[must_use]
    pub const fn height(self) -> Size {
        match self {
            Self::Small | Self::Medium => Size::Auto,
            Self::Large => Size::Percent(60),
            Self::Huge => Size::Percent(80),
            Self::Full => Size::Percent(100),
        }
    }

    /// The widest the preset gets on a very wide terminal, if it is capped.
    #[must_use]
    pub const fn max_width(self) -> Option<u16> {
        match self {
            Self::Huge => Some(120),
            _ => None,
        }
    }
}
