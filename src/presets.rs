//! Ready-made dialogs for the usual cases. Each returns a normal [`Dialog`], so everything
//! can still be changed afterwards.

use std::borrow::Cow;

use ratatui::{text::Line, widgets::Borders};

use crate::{
    Anchor, ChoiceState, Choices, Dialog, DialogSize, Form, Input, InputState, Progress, Size,
    Strength, Tone, Validator,
};

macro_rules! notice {
    ($(#[$doc:meta])* $name:ident, $tone:expr) => {
        $(#[$doc])*
        #[must_use]
        pub fn $name(title: impl Into<Line<'a>>, message: impl Into<Cow<'a, str>>) -> Self {
            Self::new(title)
                .tone($tone)
                .show_icon(true)
                .message(message)
                .buttons(["OK"])
        }
    };
}

impl<'a> Dialog<'a> {
    notice!(
        /// A message with an *OK* button, in the info colour.
        info,
        Tone::Info
    );
    notice!(
        /// A message with an *OK* button, in the success colour.
        success,
        Tone::Success
    );
    notice!(
        /// A message with an *OK* button, in the warning colour.
        warning,
        Tone::Warning
    );
    notice!(
        /// A message with an *OK* button, in the error colour.
        error,
        Tone::Error
    );

    /// A question with *Yes* and *No* buttons.
    ///
    /// ```
    /// use tui_dialogs::Dialog;
    /// let d = Dialog::confirm("Quit", "Save changes first?");
    /// # let _ = d;
    /// ```
    #[must_use]
    pub fn confirm(title: impl Into<Line<'a>>, message: impl Into<Cow<'a, str>>) -> Self {
        Self::new(title)
            .tone(Tone::Warning)
            .show_icon(true)
            .message(message)
            .buttons(["Yes", "No"])
    }

    /// A question with *Yes*, *No* and *Cancel* buttons.
    #[must_use]
    pub fn yes_no_cancel(title: impl Into<Line<'a>>, message: impl Into<Cow<'a, str>>) -> Self {
        Self::confirm(title, message).buttons(["Yes", "No", "Cancel"])
    }

    /// A destructive action: error colour, *Delete* and *Cancel* buttons, rounded frame.
    #[must_use]
    pub fn danger(title: impl Into<Line<'a>>, message: impl Into<Cow<'a, str>>) -> Self {
        Self::new(title)
            .tone(Tone::Error)
            .show_icon(true)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .message(message)
            .buttons(["Delete", "Cancel"])
    }

    /// A text field with *OK* and *Cancel*; `label` goes before the field.
    #[must_use]
    pub fn prompt(
        title: impl Into<Line<'a>>,
        label: impl Into<Cow<'a, str>>,
        state: &'a InputState,
    ) -> Self {
        Self::new(title)
            .input(Input::new(state).label(label))
            .buttons(["OK", "Cancel"])
    }

    /// Like [`prompt`](Self::prompt), with the text hidden behind `•`.
    #[must_use]
    pub fn password(
        title: impl Into<Line<'a>>,
        label: impl Into<Cow<'a, str>>,
        state: &'a InputState,
    ) -> Self {
        Self::new(title)
            .tone(Tone::Warning)
            .input(Input::new(state).label(label).masked())
            .buttons(["OK", "Cancel"])
    }

    /// Choose a new password: two masked fields (the password and its confirmation), a strength
    /// meter, and the first broken rule of `policy` under the password once something is typed.
    /// The confirmation shows `Passwords do not match` until it equals the password. `focus` is
    /// 0 or 1 (see [`FormState`](crate::FormState)); `reveal` shows the real text.
    ///
    /// Check [`Validator::check_confirmed`] before accepting the dialog.
    ///
    /// ```
    /// use tui_dialogs::{Dialog, InputState, Validator};
    /// let (pw, again) = (InputState::with_text("hunter2"), InputState::new());
    /// let d = Dialog::set_password("New password", &pw, &again, 0, false, &Validator::password());
    /// # let _ = d;
    /// ```
    #[must_use]
    pub fn set_password(
        title: impl Into<Line<'a>>,
        password: &'a InputState,
        confirm: &'a InputState,
        focus: usize,
        reveal: bool,
        policy: &Validator,
    ) -> Self {
        let typed = !password.is_empty();
        let problem = typed
            .then(|| policy.first_error(password.value()))
            .flatten();
        let mismatch = (!confirm.is_empty() && confirm.value() != password.value())
            .then_some("Passwords do not match");
        let mut first = Input::new(password)
            .label("Password:")
            .masked()
            .reveal(reveal);
        if typed {
            first = first.strength(Strength::of(password.value()));
        }
        let first = first.error(problem);
        let second = Input::new(confirm)
            .label("Repeat:")
            .masked()
            .reveal(reveal)
            .error(mismatch);
        Self::new(title)
            .tone(Tone::Warning)
            .form(Form::new([first, second]).focus(focus).gap(1))
            .buttons(["OK", "Cancel"])
    }

    /// A list to choose one row from, with *OK* and *Cancel*.
    #[must_use]
    pub fn choose<S: Into<Cow<'a, str>>>(
        title: impl Into<Line<'a>>,
        items: impl IntoIterator<Item = S>,
        state: &'a ChoiceState,
    ) -> Self {
        Self::new(title)
            .choices(Choices::new(items, state))
            .buttons(["OK", "Cancel"])
    }

    /// A list to tick several rows in, with *OK* and *Cancel*.
    #[must_use]
    pub fn choose_many<S: Into<Cow<'a, str>>>(
        title: impl Into<Line<'a>>,
        items: impl IntoIterator<Item = S>,
        state: &'a ChoiceState,
    ) -> Self {
        Self::new(title)
            .choices(Choices::new(items, state).multi(true))
            .buttons(["OK", "Cancel"])
    }

    /// A progress bar `ratio` (0 to 1) full, no buttons.
    #[must_use]
    pub fn progress_bar(title: impl Into<Line<'a>>, ratio: f64) -> Self {
        Self::new(title).progress(Progress::new(ratio))
    }

    /// A moving bar for work of unknown length, no buttons; `tick` is your frame counter.
    #[must_use]
    pub fn busy(title: impl Into<Line<'a>>, tick: usize) -> Self {
        Self::new(title).progress(Progress::busy(tick))
    }

    /// A small notice in the top-right corner: a bar in the tone's colour, no title, no buttons.
    ///
    /// ```
    /// use tui_dialogs::{Dialog, Tone};
    /// let d = Dialog::toast(Tone::Success, "Saved");
    /// # let _ = d;
    /// ```
    #[must_use]
    pub fn toast(tone: Tone, message: impl Into<Cow<'a, str>>) -> Self {
        Self::untitled()
            .tone(tone)
            .borders(Borders::LEFT)
            .padding(ratatui::widgets::Padding::horizontal(1))
            .message(message)
            .size(DialogSize::Small)
            .width(Size::Auto)
            .anchor(Anchor::TopRight)
            .margin(1)
    }
}
