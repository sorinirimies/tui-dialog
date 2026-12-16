//! The interactive rows a [`Dialog`](crate::Dialog) can carry between its message and its
//! buttons: a text [`Input`], a [`Form`] of several, a list of [`Choices`] and a [`Progress`] bar.

use std::borrow::Cow;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::{ChoiceState, InputState, Strength};

/// Colours the dialog hands to its content.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Palette {
    pub accent: Color,
    pub muted: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
}

fn clamp_u16(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

fn char_width(c: char) -> usize {
    c.width().unwrap_or(0)
}

// ── Input ───────────────────────────────────────────────────────────────────

/// A one-line text field with a label, a placeholder and an optional mask (passwords).
/// The text lives in an [`InputState`] you own.
///
/// ```
/// use tui_dialogs::{Dialog, Input, InputState};
/// let name = InputState::with_text("Ada");
/// let dialog = Dialog::new("Rename")
///     .input(Input::new(&name).label("Name:").placeholder("type a name"))
///     .buttons(["OK", "Cancel"]);
/// # let _ = dialog;
/// ```
#[derive(Debug, Clone)]
pub struct Input<'a> {
    state: &'a InputState,
    label: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    mask: Option<char>,
    reveal: bool,
    focused: bool,
    error: Option<Cow<'a, str>>,
    strength: Option<Strength>,
    style: Style,
}

impl<'a> Input<'a> {
    /// A field showing `state`.
    #[must_use]
    pub const fn new(state: &'a InputState) -> Self {
        Self {
            state,
            label: Cow::Borrowed(""),
            placeholder: Cow::Borrowed(""),
            mask: None,
            reveal: false,
            focused: true,
            error: None,
            strength: None,
            style: Style::new(),
        }
    }

    /// Text before the field, e.g. `Name:`.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Dim text shown while the field is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Show `mask` instead of every character (a password field).
    #[must_use]
    pub const fn mask(mut self, mask: char) -> Self {
        self.mask = Some(mask);
        self
    }

    /// Mask the text with `•`.
    #[must_use]
    pub const fn masked(self) -> Self {
        self.mask('•')
    }

    /// Show the real text although the field is masked (a "show password" toggle).
    #[must_use]
    pub const fn reveal(mut self, reveal: bool) -> Self {
        self.reveal = reveal;
        self
    }

    /// Whether this field has the cursor (default yes). In a [`Form`] only one does.
    #[must_use]
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// A problem with the text: the field turns red and the message shows under it.
    /// `None` clears it. Get the message from a [`Validator`](crate::Validator).
    #[must_use]
    pub fn error(mut self, error: Option<impl Into<Cow<'a, str>>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Show a four-bar strength meter under the field (see [`Strength::of`]).
    #[must_use]
    pub const fn strength(mut self, strength: Strength) -> Self {
        self.strength = Some(strength);
        self
    }

    /// Style of the field (default underlined).
    #[must_use]
    pub const fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    fn label_width(&self) -> u16 {
        if self.label.is_empty() {
            0
        } else {
            clamp_u16(self.label.width() + 1)
        }
    }

    pub(crate) fn natural_width(&self) -> u16 {
        let msg = self.error.as_ref().map_or(0, |e| e.width() + 2);
        self.label_width().saturating_add(24).max(clamp_u16(msg))
    }

    pub(crate) fn height(&self) -> u16 {
        1 + u16::from(self.error.is_some()) + u16::from(self.strength.is_some())
    }

    pub(crate) fn render(&self, area: Rect, buf: &mut Buffer, pal: &Palette) {
        self.render_in(area, buf, pal, self.label_width());
    }

    /// `label_cols` is how many columns the label column takes (a form aligns its fields).
    pub(crate) fn render_in(&self, area: Rect, buf: &mut Buffer, pal: &Palette, label_cols: u16) {
        if area.is_empty() {
            return;
        }
        let lw = if label_cols == 0 {
            0
        } else {
            label_cols.min(area.width / 2)
        };
        let label_color = if self.error.is_some() {
            pal.error
        } else {
            pal.accent
        };
        if lw > 0 {
            buf.set_stringn(
                area.x,
                area.y,
                &self.label,
                usize::from(lw - 1),
                Style::new().fg(label_color),
            );
        }
        let field = Rect::new(area.x + lw, area.y, area.width - lw, 1);
        if field.is_empty() {
            return;
        }
        let mut base = Style::new().add_modifier(Modifier::UNDERLINED);
        if self.error.is_some() {
            base = base.fg(pal.error);
        }
        buf.set_style(field, base.patch(self.style));

        let mask = if self.reveal { None } else { self.mask };
        let chars: Vec<char> = self
            .state
            .value()
            .chars()
            .map(|c| mask.unwrap_or(c))
            .collect();
        let cur = self.state.cursor().min(chars.len());
        let cols = usize::from(field.width);
        // Scroll so that the cursor cell (one column) stays visible.
        let mut span: usize = chars[..cur].iter().copied().map(char_width).sum();
        let mut start = 0;
        while start < cur && span + 1 > cols {
            span -= char_width(chars[start]);
            start += 1;
        }
        if chars.is_empty() {
            buf.set_stringn(
                field.x,
                field.y,
                &self.placeholder,
                cols,
                Style::new().fg(pal.muted).add_modifier(Modifier::DIM),
            );
        } else {
            let shown: String = chars[start..].iter().collect();
            buf.set_stringn(field.x, field.y, shown, cols, Style::new());
        }
        if self.focused {
            let cx = field.x + clamp_u16(span);
            let cw = chars.get(cur).map_or(1, |c| char_width(*c).max(1));
            let cw = clamp_u16(cw).min(field.right().saturating_sub(cx));
            buf.set_style(
                Rect::new(cx, field.y, cw, 1),
                Style::new().add_modifier(Modifier::REVERSED),
            );
        }

        let mut y = area.y + 1;
        if let Some(e) = &self.error {
            if y < area.bottom() {
                let text = format!("✖ {e}");
                let style = Style::new().fg(pal.error);
                buf.set_stringn(field.x, y, text, usize::from(field.width), style);
            }
            y += 1;
        }
        if let Some(st) = self.strength
            && y < area.bottom()
        {
            let color = match st {
                Strength::Weak => pal.error,
                Strength::Fair => pal.warning,
                Strength::Good | Strength::Strong => pal.success,
            };
            let bar: String = (0..4)
                .map(|i| if i < st.bars() { '█' } else { '░' })
                .collect();
            buf.set_stringn(field.x, y, &bar, 4, Style::new().fg(color));
            let name = st.to_string();
            let room = usize::from(field.width.saturating_sub(5));
            buf.set_stringn(field.x + 5, y, name, room, Style::new().fg(color));
        }
    }
}

// ── Form ────────────────────────────────────────────────────────────────────

/// Several [`Input`]s stacked, their labels aligned in one column, one of them focused (it
/// alone shows the cursor). Move the focus with [`FormState`](crate::FormState).
///
/// ```
/// use tui_dialogs::{Dialog, Form, FormState, Input, InputState};
/// let (user, host) = (InputState::with_text("ada"), InputState::new());
/// let focus = FormState::new(2);
/// let dialog = Dialog::new("Connect")
///     .form(Form::new([
///         Input::new(&user).label("User:"),
///         Input::new(&host).label("Host:").placeholder("example.org"),
///     ]).focus(focus.focus()))
///     .buttons(["Connect", "Cancel"]);
/// # let _ = dialog;
/// ```
#[derive(Debug, Clone)]
pub struct Form<'a> {
    fields: Vec<Input<'a>>,
    focus: usize,
    gap: u16,
}

impl<'a> Form<'a> {
    /// A form of `fields`, the first focused, no gap between them.
    #[must_use]
    pub fn new(fields: impl IntoIterator<Item = Input<'a>>) -> Self {
        Self {
            fields: fields.into_iter().collect(),
            focus: 0,
            gap: 0,
        }
    }

    /// The focused field (`0`-based; clamped).
    #[must_use]
    pub const fn focus(mut self, index: usize) -> Self {
        self.focus = index;
        self
    }

    /// Blank rows between the fields (default 0).
    #[must_use]
    pub const fn gap(mut self, rows: u16) -> Self {
        self.gap = rows;
        self
    }

    fn label_cols(&self) -> u16 {
        self.fields
            .iter()
            .map(Input::label_width)
            .max()
            .unwrap_or(0)
    }

    pub(crate) fn natural_width(&self) -> u16 {
        let widest = self
            .fields
            .iter()
            .map(|f| f.natural_width().saturating_sub(f.label_width()))
            .max();
        self.label_cols().saturating_add(widest.unwrap_or(0))
    }

    pub(crate) fn height(&self) -> u16 {
        let rows: u16 = self
            .fields
            .iter()
            .map(Input::height)
            .fold(0, u16::saturating_add);
        let gaps = clamp_u16(self.fields.len().saturating_sub(1)).saturating_mul(self.gap);
        rows.saturating_add(gaps)
    }

    pub(crate) fn render(&self, area: Rect, buf: &mut Buffer, pal: &Palette) {
        let lw = self.label_cols();
        let focus = self.focus.min(self.fields.len().saturating_sub(1));
        let mut y = area.y;
        for (i, f) in self.fields.iter().enumerate() {
            if y >= area.bottom() {
                break;
            }
            let h = f.height().min(area.bottom() - y);
            let field = f.clone().focused(i == focus);
            field.render_in(Rect::new(area.x, y, area.width, h), buf, pal, lw);
            y = y.saturating_add(h).saturating_add(self.gap);
        }
    }
}

// ── Choices ─────────────────────────────────────────────────────────────────

/// A list of rows to pick from: one (the highlighted row) or several (`multi`, ticked with
/// the space bar via [`ChoiceState::toggle`]). Long lists scroll and show `▲`/`▼`.
///
/// ```
/// use tui_dialogs::{ChoiceState, Choices, Dialog};
/// let state = ChoiceState::new(3);
/// let dialog = Dialog::new("Open with")
///     .choices(Choices::new(["Editor", "Viewer", "Terminal"], &state).max_rows(5))
///     .buttons(["Open", "Cancel"]);
/// # let _ = dialog;
/// ```
#[derive(Debug, Clone)]
pub struct Choices<'a> {
    items: Vec<Cow<'a, str>>,
    state: &'a ChoiceState,
    multi: bool,
    max_rows: u16,
    style: Style,
    selected_style: Option<Style>,
}

impl<'a> Choices<'a> {
    /// A list of `items` with the cursor and ticks of `state`.
    #[must_use]
    pub fn new<S: Into<Cow<'a, str>>>(
        items: impl IntoIterator<Item = S>,
        state: &'a ChoiceState,
    ) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            state,
            multi: false,
            max_rows: 6,
            style: Style::new(),
            selected_style: None,
        }
    }

    /// Show a `[x]` box in front of every row (several rows can be ticked).
    #[must_use]
    pub const fn multi(mut self, multi: bool) -> Self {
        self.multi = multi;
        self
    }

    /// Most rows shown at once (default 6); the list scrolls beyond that.
    #[must_use]
    pub const fn max_rows(mut self, rows: u16) -> Self {
        self.max_rows = rows;
        self
    }

    /// Style of rows that are not under the cursor.
    #[must_use]
    pub const fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Style of the row under the cursor (default: reversed bold accent colour).
    #[must_use]
    pub const fn selected_style(mut self, style: Style) -> Self {
        self.selected_style = Some(style);
        self
    }

    fn selected(&self) -> usize {
        self.state
            .selected()
            .min(self.items.len().saturating_sub(1))
    }

    pub(crate) fn natural_width(&self) -> u16 {
        let widest = self.items.iter().map(|i| i.width()).max().unwrap_or(0);
        clamp_u16(widest + 2 + if self.multi { 4 } else { 0 } + 1)
    }

    pub(crate) fn height(&self) -> u16 {
        clamp_u16(self.items.len()).min(self.max_rows)
    }

    pub(crate) fn render(&self, area: Rect, buf: &mut Buffer, pal: &Palette) {
        let rows = usize::from(self.height().min(area.height));
        if rows == 0 || area.width == 0 {
            return;
        }
        let sel = self.selected();
        let offset = (sel + 1).saturating_sub(rows);
        let selected_style = self.selected_style.unwrap_or_else(|| {
            Style::new()
                .fg(pal.accent)
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        });
        for r in 0..rows {
            let i = offset + r;
            let y = area.y + clamp_u16(r);
            let on_cursor = i == sel;
            let tick = if !self.multi {
                ""
            } else if self.state.is_checked(i) {
                "[x] "
            } else {
                "[ ] "
            };
            let text = format!(
                "{} {tick}{}",
                if on_cursor { '›' } else { ' ' },
                self.items[i]
            );
            let row = Rect::new(area.x, y, area.width, 1);
            buf.set_style(row, self.style);
            buf.set_stringn(row.x, y, text, usize::from(row.width), Style::new());
            if on_cursor {
                buf.set_style(row, selected_style);
            }
        }
        let more = Style::new().fg(pal.muted);
        let x = area.right() - 1;
        if offset > 0 {
            buf.set_stringn(x, area.y, "▲", 1, more);
        }
        if offset + rows < self.items.len() {
            buf.set_stringn(x, area.y + clamp_u16(rows) - 1, "▼", 1, more);
        }
    }
}

// ── Progress ────────────────────────────────────────────────────────────────

const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// A progress bar: a known `ratio` (0 to 1) with a percentage, or a busy bar for work of
/// unknown length that moves on every `tick` you pass (count your redraws).
///
/// ```
/// use tui_dialogs::{Dialog, Progress};
/// let known = Dialog::new("Copying").progress(Progress::new(0.4));
/// let unknown = Dialog::new("Working").progress(Progress::busy(12));
/// # let _ = (known, unknown);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Progress {
    ratio: Option<f64>,
    tick: usize,
    percent: bool,
    filled: Option<Style>,
    empty: Option<Style>,
}

impl Progress {
    /// A bar `ratio` full; values outside `0..=1` (and NaN) are clamped.
    #[must_use]
    pub const fn new(ratio: f64) -> Self {
        let r = if ratio.is_nan() {
            0.0
        } else {
            ratio.clamp(0.0, 1.0)
        };
        Self {
            ratio: Some(r),
            tick: 0,
            percent: true,
            filled: None,
            empty: None,
        }
    }

    /// A moving bar for work of unknown length, with a spinner; `tick` is the frame number.
    #[must_use]
    pub const fn busy(tick: usize) -> Self {
        Self {
            ratio: None,
            tick,
            percent: false,
            filled: None,
            empty: None,
        }
    }

    /// Show the percentage after the bar (default on for a known ratio).
    #[must_use]
    pub const fn percent(mut self, show: bool) -> Self {
        self.percent = show;
        self
    }

    /// Style of the filled part (default accent colour).
    #[must_use]
    pub const fn filled_style(mut self, style: Style) -> Self {
        self.filled = Some(style);
        self
    }

    /// Style of the empty part (default muted colour).
    #[must_use]
    pub const fn empty_style(mut self, style: Style) -> Self {
        self.empty = Some(style);
        self
    }

    const WIDTH: u16 = 32;
    const HEIGHT: u16 = 1;

    pub(crate) fn render(&self, area: Rect, buf: &mut Buffer, pal: &Palette) {
        if area.is_empty() {
            return;
        }
        let filled = self.filled.unwrap_or_else(|| Style::new().fg(pal.accent));
        let empty = self.empty.unwrap_or_else(|| Style::new().fg(pal.muted));
        let mut x = area.x;
        let mut cols = usize::from(area.width);
        if self.ratio.is_none() && cols > 3 {
            buf.set_stringn(x, area.y, SPINNER[self.tick % SPINNER.len()], 1, filled);
            x += 2;
            cols -= 2;
        }
        let label = match (self.ratio, self.percent) {
            (Some(r), true) => format!(" {:>3}%", (r * 100.0).round() as u32),
            _ => String::new(),
        };
        let bar = cols.saturating_sub(label.width());
        if bar == 0 {
            return;
        }
        let (start, len) = match self.ratio {
            Some(r) => (0, ((r * bar as f64).round() as usize).min(bar)),
            None => {
                // A window a quarter of the bar wide that bounces from end to end.
                let win = (bar / 4).max(1);
                let travel = bar - win;
                let step = self.tick.checked_rem(2 * travel).unwrap_or(0);
                (
                    if step <= travel {
                        step
                    } else {
                        2 * travel - step
                    },
                    win,
                )
            }
        };
        for i in 0..bar {
            let on = i >= start && i < start + len;
            let (glyph, style) = if on { ("█", filled) } else { ("░", empty) };
            buf.set_stringn(x + clamp_u16(i), area.y, glyph, 1, style);
        }
        buf.set_stringn(
            x + clamp_u16(bar),
            area.y,
            &label,
            label.width(),
            Style::new(),
        );
    }
}

// ── The slot ────────────────────────────────────────────────────────────────

/// What sits between the message and the buttons.
#[derive(Debug, Clone)]
pub(crate) enum Content<'a> {
    Input(Input<'a>),
    Form(Form<'a>),
    Choices(Choices<'a>),
    Progress(Progress),
}

impl Content<'_> {
    pub(crate) fn height(&self) -> u16 {
        match self {
            Self::Input(c) => c.height(),
            Self::Form(c) => c.height(),
            Self::Choices(c) => c.height(),
            Self::Progress(_) => Progress::HEIGHT,
        }
    }

    pub(crate) fn natural_width(&self) -> u16 {
        match self {
            Self::Input(c) => c.natural_width(),
            Self::Form(c) => c.natural_width(),
            Self::Choices(c) => c.natural_width(),
            Self::Progress(_) => Progress::WIDTH,
        }
    }

    pub(crate) fn render(&self, area: Rect, buf: &mut Buffer, pal: &Palette) {
        match self {
            Self::Input(c) => c.render(area, buf, pal),
            Self::Form(c) => c.render(area, buf, pal),
            Self::Choices(c) => c.render(area, buf, pal),
            Self::Progress(c) => c.render(area, buf, pal),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAL: Palette = Palette {
        accent: Color::Cyan,
        muted: Color::DarkGray,
        error: Color::Red,
        warning: Color::Yellow,
        success: Color::Green,
    };

    fn row(buf: &Buffer, y: u16, w: u16) -> String {
        (0..w).map(|x| buf[(x, y)].symbol()).collect()
    }

    #[test]
    fn input_scrolls_to_keep_the_cursor_visible() {
        let state = InputState::with_text("abcdefghij");
        let mut buf = Buffer::empty(Rect::new(0, 0, 6, 1));
        Input::new(&state).render(Rect::new(0, 0, 6, 1), &mut buf, &PAL);
        // 6 columns: the last 5 chars and the cursor cell.
        assert_eq!(row(&buf, 0, 6), "fghij ");
        assert!(buf[(5, 0)].modifier.contains(Modifier::REVERSED));
    }

    #[test]
    fn input_masks_and_shows_the_placeholder() {
        let secret = InputState::with_text("abc");
        let mut buf = Buffer::empty(Rect::new(0, 0, 12, 1));
        Input::new(&secret)
            .label("Pw:")
            .masked()
            .render(Rect::new(0, 0, 12, 1), &mut buf, &PAL);
        assert_eq!(row(&buf, 0, 12).trim_end(), "Pw: •••");
        let empty = InputState::new();
        let mut buf = Buffer::empty(Rect::new(0, 0, 12, 1));
        Input::new(&empty)
            .placeholder("name")
            .render(Rect::new(0, 0, 12, 1), &mut buf, &PAL);
        assert_eq!(row(&buf, 0, 12).trim_end(), "name");
    }

    #[test]
    fn choices_scroll_with_the_cursor_and_mark_more() {
        let mut state = ChoiceState::new(10);
        state.select(7);
        let list = Choices::new((0..10).map(|i| format!("item{i}")), &state).max_rows(3);
        assert_eq!(list.height(), 3);
        let mut buf = Buffer::empty(Rect::new(0, 0, 12, 3));
        list.render(Rect::new(0, 0, 12, 3), &mut buf, &PAL);
        assert!(row(&buf, 0, 12).contains("item5"));
        assert!(row(&buf, 2, 12).starts_with("› item7"));
        assert_eq!(buf[(11, 0)].symbol(), "▲");
        assert_eq!(buf[(11, 2)].symbol(), "▼");
    }

    #[test]
    fn multi_choices_show_ticks() {
        let mut state = ChoiceState::new(2);
        state.set_checked(1, true);
        let list = Choices::new(["a", "b"], &state).multi(true);
        let mut buf = Buffer::empty(Rect::new(0, 0, 12, 2));
        list.render(Rect::new(0, 0, 12, 2), &mut buf, &PAL);
        assert!(row(&buf, 0, 12).contains("[ ] a"));
        assert!(row(&buf, 1, 12).contains("[x] b"));
    }

    #[test]
    fn choices_survive_a_state_that_is_shorter_than_the_items() {
        let state = ChoiceState::new(0);
        let list = Choices::new(["a", "b"], &state);
        let mut buf = Buffer::empty(Rect::new(0, 0, 8, 2));
        list.render(Rect::new(0, 0, 8, 2), &mut buf, &PAL);
    }

    #[test]
    fn progress_fills_in_proportion_and_clamps() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 15, 1));
        Progress::new(0.5).render(Rect::new(0, 0, 15, 1), &mut buf, &PAL);
        // 15 - "  50%" = 10 bar cells, half filled.
        assert_eq!(row(&buf, 0, 15), "█████░░░░░  50%");
        for r in [-3.0, 7.0, f64::NAN, f64::INFINITY] {
            let mut buf = Buffer::empty(Rect::new(0, 0, 14, 1));
            Progress::new(r).render(Rect::new(0, 0, 14, 1), &mut buf, &PAL);
        }
    }

    #[test]
    fn busy_bar_bounces_inside_the_bar() {
        for tick in 0..60 {
            let mut buf = Buffer::empty(Rect::new(0, 0, 20, 1));
            Progress::busy(tick).render(Rect::new(0, 0, 20, 1), &mut buf, &PAL);
            let line = row(&buf, 0, 20);
            assert_eq!(line.chars().filter(|c| *c == '█').count(), 4, "{line:?}");
        }
    }

    #[test]
    fn tiny_areas_do_not_panic() {
        let (i, c) = (InputState::with_text("abc"), ChoiceState::new(3));
        for w in 0..5 {
            for h in 0..3 {
                let a = Rect::new(0, 0, w, h);
                let mut buf = Buffer::empty(Rect::new(0, 0, 6, 4));
                Input::new(&i).label("long label").render(a, &mut buf, &PAL);
                Choices::new(["a", "b", "c"], &c).render(a, &mut buf, &PAL);
                Progress::new(0.5).render(a, &mut buf, &PAL);
                Progress::busy(3).render(a, &mut buf, &PAL);
            }
        }
    }
}
