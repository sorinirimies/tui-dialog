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
