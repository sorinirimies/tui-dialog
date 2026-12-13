use std::borrow::Cow;

use ratatui::style::Style;

/// One button of a [`Dialog`](crate::Dialog): a label and an optional style of its own
/// (on top of the dialog's button styles), e.g. a red *Delete*.
///
/// ```
/// use ratatui::style::{Color, Style};
/// use tui_dialogs::Button;
/// let b = Button::new("Delete").style(Style::new().fg(Color::Red));
/// assert_eq!(b.label(), "Delete");
/// let plain: Button = "Cancel".into();
/// assert_eq!(plain.label(), "Cancel");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button<'a> {
    label: Cow<'a, str>,
    style: Style,
    selected_style: Style,
}

impl<'a> Button<'a> {
    /// A button with `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            style: Style::default(),
            selected_style: Style::default(),
        }
    }

    /// Style when not selected, patched over the dialog's button style.
    #[must_use]
    pub const fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Style when selected, patched over the dialog's selected-button style.
    #[must_use]
    pub const fn selected_style(mut self, style: Style) -> Self {
        self.selected_style = style;
        self
    }

    /// The label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    pub(crate) const fn normal(&self) -> Style {
        self.style
    }

    pub(crate) const fn selected(&self) -> Style {
        self.selected_style
    }
}

impl<'a> From<&'a str> for Button<'a> {
    fn from(s: &'a str) -> Self {
        Self::new(s)
    }
}

impl From<String> for Button<'_> {
    fn from(s: String) -> Self {
        Self::new(s)
    }
}
