use std::borrow::Cow;

#[cfg(feature = "crossterm")]
use ratatui::crossterm::event::MouseEvent;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph, StatefulWidget, Widget},
};
use unicode_width::UnicodeWidthStr;

use crate::field::{Content, Palette};
use crate::{
    Anchor, Button, Choices, DialogSize, DialogState, DialogTheme, Form, Input, Progress, Size,
    Tone, wrap_text,
};

/// What goes in front of the title.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
enum Icon<'a> {
    #[default]
    None,
    Tone,
    Custom(Cow<'a, str>),
}

/// A modal dialog: frame, title, body, buttons and a hint line, all configurable.
///
/// It draws into the area you give it (placed by [`Anchor`], sized by [`Size`]), wipes what
/// is behind it, and is opaque. Use it as a [`Widget`] (first button selected) or as a
/// [`StatefulWidget`] with a [`DialogState`] that holds the selected button.
///
/// ```
/// use ratatui::{buffer::Buffer, layout::Rect, widgets::StatefulWidget};
/// use tui_dialogs::{Dialog, DialogState, Tone};
///
/// let dialog = Dialog::new("Delete file")
///     .tone(Tone::Warning)
///     .message("This cannot be undone. Continue?")
///     .buttons(["Delete", "Cancel"])
///     .hint("←/→ choose · Enter confirm · Esc cancel");
/// let mut state = DialogState::new(2);
/// state.next();
///
/// let area = Rect::new(0, 0, 80, 24);
/// let mut buf = Buffer::empty(area);
/// StatefulWidget::render(&dialog, area, &mut buf, &mut state);
/// assert_eq!(state.selected(), 1);
/// ```
#[derive(Debug, Clone)]
pub struct Dialog<'a> {
    title: Option<Line<'a>>,
    footer: Option<Line<'a>>,
    icon: Icon<'a>,
    tone: Tone,
    theme: DialogTheme,
    color: Option<ratatui::style::Color>,
    message: Option<Cow<'a, str>>,
    lines: Vec<Line<'a>>,
    content: Option<Content<'a>>,
    hint: Option<Line<'a>>,
    buttons: Vec<Button<'a>>,
    // Frame.
    borders: Borders,
    border_type: BorderType,
    border_style: Option<Style>,
    title_style: Option<Style>,
    title_alignment: Alignment,
    padding: Padding,
    // Text.
    style: Style,
    message_style: Style,
    body_alignment: Alignment,
    hint_style: Option<Style>,
    hint_alignment: Alignment,
    // Buttons.
    button_style: Style,
    selected_style: Option<Style>,
    button_alignment: Alignment,
    button_gap: u16,
    button_brackets: (Cow<'a, str>, Cow<'a, str>),
    equal_buttons: bool,
    // Geometry.
    width: Size,
    min_width: u16,
    max_width: Option<u16>,
    height: Size,
    min_height: u16,
    max_height: Option<u16>,
    scroll: u16,
    anchor: Anchor,
    margin: u16,
    offset: (i16, i16),
    // Effects.
    opaque: bool,
    dim_backdrop: bool,
    shadow: bool,
    shadow_style: Style,
}

/// Where the parts of a dialog ended up in an area.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Layout {
    rect: Rect,
    body: Rect,
    content: Option<Rect>,
    hint: Option<Rect>,
    buttons: Vec<Rect>,
}

impl<'a> Dialog<'a> {
    /// A dialog with a title: 60 columns wide, as tall as its content, centred, with a
    /// plain frame in the accent colour.
    #[must_use]
    pub fn new(title: impl Into<Line<'a>>) -> Self {
        Self {
            title: Some(title.into()),
            footer: None,
            icon: Icon::None,
            tone: Tone::default(),
            theme: DialogTheme::default(),
            color: None,
            message: None,
            lines: Vec::new(),
            content: None,
            hint: None,
            buttons: Vec::new(),
            borders: Borders::ALL,
            border_type: BorderType::Plain,
            border_style: None,
            title_style: None,
            title_alignment: Alignment::Left,
            padding: Padding::horizontal(1),
            style: Style::default(),
            message_style: Style::default(),
            body_alignment: Alignment::Left,
            hint_style: None,
            hint_alignment: Alignment::Center,
            button_style: Style::default(),
            selected_style: None,
            button_alignment: Alignment::Center,
            button_gap: 2,
            button_brackets: (Cow::Borrowed("[ "), Cow::Borrowed(" ]")),
            equal_buttons: false,
            width: Size::Fixed(60),
            min_width: 0,
            max_width: None,
            height: Size::Auto,
            min_height: 0,
            max_height: None,
            scroll: 0,
            anchor: Anchor::Center,
            margin: 0,
            offset: (0, 0),
            opaque: true,
            dim_backdrop: false,
            shadow: false,
            shadow_style: Style::new()
                .fg(ratatui::style::Color::DarkGray)
                .bg(ratatui::style::Color::Black),
        }
    }

    /// A dialog without a title.
    #[must_use]
    pub fn untitled() -> Self {
        let mut d = Self::new("");
        d.title = None;
        d
    }

    // ── Content ────────────────────────────────────────────────────────────

    /// Replaces the title.
    #[must_use]
    pub fn title(mut self, title: impl Into<Line<'a>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Text on the bottom border.
    #[must_use]
    pub fn footer(mut self, footer: impl Into<Line<'a>>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Body text. Wrapped to the dialog's width; `\n` starts a new line.
    #[must_use]
    pub fn message(mut self, message: impl Into<Cow<'a, str>>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Styled body lines, shown after the message and not wrapped (cut at the border).
    #[must_use]
    pub fn lines(mut self, lines: impl IntoIterator<Item = Line<'a>>) -> Self {
        self.lines = lines.into_iter().collect();
        self
    }

    /// A text field between the message and the buttons (see [`Input`]).
    #[must_use]
    pub fn input(mut self, input: Input<'a>) -> Self {
        self.content = Some(Content::Input(input));
        self
    }

    /// Several text fields between the message and the buttons (see [`Form`]).
    #[must_use]
    pub fn form(mut self, form: Form<'a>) -> Self {
        self.content = Some(Content::Form(form));
        self
    }

    /// A list to pick from between the message and the buttons (see [`Choices`]).
    #[must_use]
    pub fn choices(mut self, choices: Choices<'a>) -> Self {
        self.content = Some(Content::Choices(choices));
        self
    }

    /// A progress bar between the message and the buttons (see [`Progress`]).
    #[must_use]
    pub fn progress(mut self, progress: Progress) -> Self {
        self.content = Some(Content::Progress(progress));
        self
    }

    /// Key hint under the buttons, e.g. `Enter: ok · Esc: cancel`. A [`Line`] keeps its own
    /// span styles (e.g. bold keys); a string takes [`hint_style`](Self::hint_style).
    #[must_use]
    pub fn hint(mut self, hint: impl Into<Line<'a>>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// The buttons, left to right. Strings and [`Button`]s both work.
    #[must_use]
    pub fn buttons<B: Into<Button<'a>>>(mut self, buttons: impl IntoIterator<Item = B>) -> Self {
        self.buttons = buttons.into_iter().map(Into::into).collect();
        self
    }

    // ── Colours and tone ───────────────────────────────────────────────────

    /// What the dialog is about; picks the colour (and icon, see [`show_icon`](Self::show_icon)).
    #[must_use]
    pub const fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The app-wide colours (tones, muted text, foreground and background).
    #[must_use]
    pub const fn theme(mut self, theme: DialogTheme) -> Self {
        self.theme = theme;
        self
    }

    /// One accent colour for frame, title and selected button, instead of the tone's.
    #[must_use]
    pub const fn color(mut self, color: ratatui::style::Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Base style of the whole box (text and background); wins over the theme.
    #[must_use]
    pub const fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Style of the message text.
    #[must_use]
    pub const fn message_style(mut self, style: Style) -> Self {
        self.message_style = style;
        self
    }

    // ── Frame ──────────────────────────────────────────────────────────────

    /// Which sides have a border (default all).
    #[must_use]
    pub const fn borders(mut self, borders: Borders) -> Self {
        self.borders = borders;
        self
    }

    /// Border glyphs: plain, rounded, double, thick, …
    #[must_use]
    pub const fn border_type(mut self, border_type: BorderType) -> Self {
        self.border_type = border_type;
        self
    }

    /// Border style (default: the accent colour).
    #[must_use]
    pub const fn border_style(mut self, style: Style) -> Self {
        self.border_style = Some(style);
        self
    }

    /// Title style (default: bold in the accent colour).
    #[must_use]
    pub const fn title_style(mut self, style: Style) -> Self {
        self.title_style = Some(style);
        self
    }

    /// Where the title sits on the top border (default left).
    #[must_use]
    pub const fn title_alignment(mut self, alignment: Alignment) -> Self {
        self.title_alignment = alignment;
        self
    }

    /// Show the tone's icon in front of the title.
    #[must_use]
    pub fn show_icon(mut self, show: bool) -> Self {
        self.icon = if show { Icon::Tone } else { Icon::None };
        self
    }

    /// Your own text or emoji in front of the title.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Cow<'a, str>>) -> Self {
        self.icon = Icon::Custom(icon.into());
        self
    }

    /// Space between the border and the content (default one column left and right).
    #[must_use]
    pub const fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    // ── Text layout ────────────────────────────────────────────────────────

    /// Alignment of the body text (default left).
    #[must_use]
    pub const fn body_alignment(mut self, alignment: Alignment) -> Self {
        self.body_alignment = alignment;
        self
    }

    /// Style of the hint line (default: muted colour).
    #[must_use]
    pub const fn hint_style(mut self, style: Style) -> Self {
        self.hint_style = Some(style);
        self
    }

    /// Alignment of the hint line (default centre).
    #[must_use]
    pub const fn hint_alignment(mut self, alignment: Alignment) -> Self {
        self.hint_alignment = alignment;
        self
    }

    // ── Buttons ────────────────────────────────────────────────────────────

    /// Style of buttons that are not selected.
    #[must_use]
    pub const fn button_style(mut self, style: Style) -> Self {
        self.button_style = style;
        self
    }

    /// Style of the selected button (default: reversed bold accent colour).
    #[must_use]
    pub const fn selected_button_style(mut self, style: Style) -> Self {
        self.selected_style = Some(style);
        self
    }

    /// Where the button row sits (default centre).
    #[must_use]
    pub const fn button_alignment(mut self, alignment: Alignment) -> Self {
        self.button_alignment = alignment;
        self
    }

    /// Columns between buttons (default 2).
    #[must_use]
    pub const fn button_gap(mut self, gap: u16) -> Self {
        self.button_gap = gap;
        self
    }

    /// Text around each label (default `[ ` and ` ]`), e.g. `"<"`, `">"` or `" "`, `" "`.
    #[must_use]
    pub fn button_brackets(
        mut self,
        open: impl Into<Cow<'a, str>>,
        close: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.button_brackets = (open.into(), close.into());
        self
    }

    /// Give every button the width of the widest one.
    #[must_use]
    pub const fn equal_buttons(mut self, equal: bool) -> Self {
        self.equal_buttons = equal;
        self
    }

    // ── Geometry ───────────────────────────────────────────────────────────

    /// A ready-made width and height: [`DialogSize::Small`], `Medium` (default), `Large`,
    /// `Huge` or `Full`. Call `width`, `height`, `max_width`… after it to adjust.
    #[must_use]
    pub const fn size(mut self, size: DialogSize) -> Self {
        self.width = size.width();
        self.height = size.height();
        self.max_width = size.max_width();
        self
    }

    /// Skips this many body lines (for a long message in a fixed-height dialog). The
    /// buttons and hint stay put. Clamped so the last line is never scrolled past.
    #[must_use]
    pub const fn scroll(mut self, lines: u16) -> Self {
        self.scroll = lines;
        self
    }

    /// Width: [`Size::Fixed`] (default 60), a [`Size::Percent`] of the area, or [`Size::Auto`] to fit the content.
    #[must_use]
    pub const fn width(mut self, width: Size) -> Self {
        self.width = width;
        self
    }

    /// Never narrower than this many columns (unless the area is).
    #[must_use]
    pub const fn min_width(mut self, columns: u16) -> Self {
        self.min_width = columns;
        self
    }

    /// Never wider than this many columns.
    #[must_use]
    pub const fn max_width(mut self, columns: u16) -> Self {
        self.max_width = Some(columns);
        self
    }

    /// Height: [`Size::Auto`] (default) fits the content.
    #[must_use]
    pub const fn height(mut self, height: Size) -> Self {
        self.height = height;
        self
    }

    /// Never shorter than this many rows (unless the area is).
    #[must_use]
    pub const fn min_height(mut self, rows: u16) -> Self {
        self.min_height = rows;
        self
    }

    /// Never taller than this many rows; the body is cut.
    #[must_use]
    pub const fn max_height(mut self, rows: u16) -> Self {
        self.max_height = Some(rows);
        self
    }

    /// Where the dialog sits in the area (default centre).
    #[must_use]
    pub const fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Space kept free between the dialog and the edge of the area.
    #[must_use]
    pub const fn margin(mut self, margin: u16) -> Self {
        self.margin = margin;
        self
    }

    /// Moves the dialog by `(columns, rows)` from its anchor; it stays inside the area.
    #[must_use]
    pub const fn offset(mut self, columns: i16, rows: i16) -> Self {
        self.offset = (columns, rows);
        self
    }

    // ── Effects ────────────────────────────────────────────────────────────

    /// Wipe the cells behind the dialog first (default on). Off lets the screen show
    /// through wherever the dialog has no style of its own.
    #[must_use]
    pub const fn opaque(mut self, opaque: bool) -> Self {
        self.opaque = opaque;
        self
    }

    /// Dim everything in the area before drawing the dialog.
    #[must_use]
    pub const fn dim_backdrop(mut self, dim: bool) -> Self {
        self.dim_backdrop = dim;
        self
    }

    /// A drop shadow right of and below the dialog.
    #[must_use]
    pub const fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    /// Style of the shadow cells (default dark grey on black).
    #[must_use]
    pub const fn shadow_style(mut self, style: Style) -> Self {
        self.shadow_style = style;
        self
    }

    // ── Geometry queries ───────────────────────────────────────────────────

    /// The rectangle the dialog takes when drawn in `area`.
    #[must_use]
    pub fn rect_in(&self, area: Rect) -> Rect {
        self.layout(area).rect
    }

    /// The rectangle of every button when drawn in `area`, for mouse hit tests.
    #[must_use]
    pub fn button_areas(&self, area: Rect) -> Vec<Rect> {
        self.layout(area).buttons
    }

    /// Index of the button under the cell (`column`, `row`) when drawn in `area`.
    #[must_use]
    pub fn button_at(&self, area: Rect, column: u16, row: u16) -> Option<usize> {
        let pos = ratatui::layout::Position::new(column, row);
        self.layout(area)
            .buttons
            .iter()
            .position(|r| r.contains(pos))
    }

    /// Select and press the button a left click lands on, when drawn in `area`. Returns
    /// `Some(DialogEvent::Pressed(i))` on a click on button `i`, else `None`.
    #[cfg(feature = "crossterm")]
    #[must_use]
    pub fn handle_mouse(
        &self,
        state: &mut DialogState,
        area: Rect,
        mouse: MouseEvent,
    ) -> Option<crate::DialogEvent> {
        use ratatui::crossterm::event::{MouseButton, MouseEventKind};
        if mouse.kind != MouseEventKind::Down(MouseButton::Left) {
            return None;
        }
        let i = self.button_at(area, mouse.column, mouse.row)?;
        state.sync(self.buttons.len());
        state.select(i);
        Some(crate::DialogEvent::Pressed(i))
    }

    // ── Internals ──────────────────────────────────────────────────────────

    fn accent(&self) -> ratatui::style::Color {
        self.color.unwrap_or_else(|| self.theme.color(self.tone))
    }

    fn base_style(&self) -> Style {
        let mut s = Style::default();
        if let Some(fg) = self.theme.foreground_color() {
            s = s.fg(fg);
        }
        if let Some(bg) = self.theme.background_color() {
            s = s.bg(bg);
        }
        s.patch(self.style)
    }

    fn icon_text(&self) -> Option<&str> {
        match &self.icon {
            Icon::None => None,
            Icon::Tone => Some(self.tone.icon()),
            Icon::Custom(s) => Some(s),
        }
    }

    fn block(&self) -> Block<'a> {
        let accent = self.accent();
        let mut block = Block::new()
            .borders(self.borders)
            .border_type(self.border_type)
            .border_style(self.border_style.unwrap_or_else(|| Style::new().fg(accent)))
            .style(self.base_style());
        if let Some(title) = &self.title {
            let mut spans = Vec::new();
            if let Some(icon) = self.icon_text() {
                spans.push(ratatui::text::Span::raw(format!("{icon} ")));
            }
            spans.extend(title.spans.iter().cloned());
            let line = Line::from(spans).alignment(self.title_alignment);
            let style = self
                .title_style
                .unwrap_or_else(|| Style::new().fg(accent).add_modifier(Modifier::BOLD));
            block = block.title(line).title_style(style);
        }
        if let Some(footer) = &self.footer {
            block = block.title_bottom(footer.clone());
        }
        block
    }

    fn button_text(&self, button: &Button<'_>) -> String {
        format!(
            "{}{}{}",
            self.button_brackets.0,
            button.label(),
            self.button_brackets.1
        )
    }

    /// Widths of the buttons, equalised when asked.
    fn button_widths(&self) -> Vec<u16> {
        let widths: Vec<usize> = self
            .buttons
            .iter()
            .map(|b| self.button_text(b).width())
            .collect();
        let widest = widths.iter().copied().max().unwrap_or(0);
        widths
            .into_iter()
            .map(|w| clamp_u16(if self.equal_buttons { widest } else { w }))
            .collect()
    }

    fn button_row_width(&self) -> u16 {
        let widths = self.button_widths();
        let gaps = u16::try_from(widths.len().saturating_sub(1)).unwrap_or(u16::MAX);
        widths
            .iter()
            .fold(0u16, |a, w| a.saturating_add(*w))
            .saturating_add(gaps.saturating_mul(self.button_gap))
    }

    /// The body: the wrapped message, then the styled lines.
    fn body(&self, width: u16) -> Vec<Line<'a>> {
        let mut out = Vec::new();
        if let Some(m) = &self.message {
            for l in wrap_text(m, usize::from(width)) {
                out.push(Line::styled(l, self.message_style));
            }
        }
        out.extend(self.lines.iter().cloned());
        out
    }

    /// Columns the content wants when nothing limits it.
    fn natural_content_width(&self) -> u16 {
        let message = self
            .message
            .iter()
            .flat_map(|m| m.split('\n'))
            .map(UnicodeWidthStr::width)
            .max()
            .unwrap_or(0);
        let lines = self.lines.iter().map(Line::width).max().unwrap_or(0);
        let hint = self.hint.as_ref().map_or(0, Line::width);
        let field = self
            .content
            .as_ref()
            .map_or(0, |c| usize::from(c.natural_width()));
        let w = message
            .max(lines)
            .max(field)
            .max(hint)
            .max(usize::from(self.button_row_width()));
        clamp_u16(w)
    }

    /// Total columns and rows the frame and padding take.
    fn chrome(&self, block: &Block<'_>) -> (u16, u16) {
        let probe = Rect::new(0, 0, 1000, 1000);
        let inner = block.inner(probe);
        (
            (probe.width - inner.width)
                .saturating_add(self.padding.left)
                .saturating_add(self.padding.right),
            (probe.height - inner.height)
                .saturating_add(self.padding.top)
                .saturating_add(self.padding.bottom),
        )
    }

    fn outer_width(&self, area: Rect, chrome_w: u16) -> u16 {
        let title_w = self.title.as_ref().map_or(0, |t| t.width() + 4);
        let w = match self.width {
            Size::Auto => self
                .natural_content_width()
                .saturating_add(chrome_w)
                .max(clamp_u16(title_w)),
            other => other.resolve(area.width),
        };
        w.max(self.min_width)
            .min(self.max_width.unwrap_or(u16::MAX))
            .min(area.width)
    }

    fn layout(&self, area: Rect) -> Layout {
        let block = self.block();
        let (chrome_w, chrome_h) = self.chrome(&block);
        let w = self.outer_width(area, chrome_w);
        let content_w = w.saturating_sub(chrome_w);
        let body_h = clamp_u16(self.body(content_w).len());
        let field_h = self.content.as_ref().map_or(0, Content::height);
        let button_h = u16::from(!self.buttons.is_empty());
        let hint_h = u16::from(self.hint.is_some());

        // Sections are one blank row apart.
        let sections = [body_h, field_h, button_h, hint_h];
        let shown = clamp_u16(sections.iter().filter(|h| **h > 0).count());
        let rows = sections
            .iter()
            .fold(0u16, |a, h| a.saturating_add(*h))
            .saturating_add(shown.saturating_sub(1));
        let h = match self.height {
            Size::Auto => rows.saturating_add(chrome_h),
            other => other.resolve(area.height),
        };
        let h = h
            .max(self.min_height)
            .min(self.max_height.unwrap_or(u16::MAX))
            .min(area.height);

        let rect = self.anchor.place(area, w, h, self.margin, self.offset);
        let inner = block.inner(rect);
        let content = Rect::new(
            inner.x.saturating_add(self.padding.left),
            inner.y.saturating_add(self.padding.top),
            inner
                .width
                .saturating_sub(self.padding.left + self.padding.right),
            inner
                .height
                .saturating_sub(self.padding.top + self.padding.bottom),
        );
        self.place_parts(rect, content, [field_h, button_h, hint_h])
    }

    /// Stack hint, buttons and the field from the bottom of `content`, a blank row between
    /// them; the body gets what is left.
    fn place_parts(
        &self,
        rect: Rect,
        content: Rect,
        [field_h, button_h, hint_h]: [u16; 3],
    ) -> Layout {
        let mut bottom = content.bottom();
        let mut placed = false;
        // Reserve `rows` rows (plus the blank row above what is already placed).
        let mut take = |rows: u16| -> Option<Rect> {
            if rows == 0 {
                return None;
            }
            if placed {
                bottom = bottom.saturating_sub(1).max(content.y);
            }
            placed = true;
            let rows = rows.min(bottom - content.y);
            bottom -= rows;
            (rows > 0).then(|| Rect::new(content.x, bottom, content.width, rows))
        };
        let hint = take(hint_h);
        let button_row = take(button_h);
        let field = take(field_h);
        let buttons = button_row.map_or_else(Vec::new, |r| self.button_rects(content, r.y));
        let above = u16::from(placed && bottom > content.y);
        let body = Rect::new(
            content.x,
            content.y,
            content.width,
            bottom.saturating_sub(content.y).saturating_sub(above),
        );
        Layout {
            rect,
            body,
            content: field,
            hint,
            buttons,
        }
    }

    fn button_rects(&self, content: Rect, y: u16) -> Vec<Rect> {
        let total = self.button_row_width();
        let spare = content.width.saturating_sub(total);
        let mut x = content.x
            + match self.button_alignment {
                Alignment::Left => 0,
                Alignment::Center => spare / 2,
                Alignment::Right => spare,
            };
        let mut out = Vec::new();
        for w in self.button_widths() {
            let shown = w.min(content.right().saturating_sub(x));
            out.push(Rect::new(x, y, shown, 1));
            x = x
                .saturating_add(w)
                .saturating_add(self.button_gap)
                .min(content.right());
        }
        out
    }

    fn selected_style(&self) -> Style {
        self.selected_style.unwrap_or_else(|| {
            Style::new()
                .fg(self.accent())
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        })
    }

    fn render_buttons(&self, rects: &[Rect], selected: usize, buf: &mut Buffer) {
        for (i, (button, rect)) in self.buttons.iter().zip(rects).enumerate() {
            let style = if i == selected {
                self.selected_style().patch(button.selected())
            } else {
                self.button_style.patch(button.normal())
            };
            let text = self.button_text(button);
            let pad = usize::from(rect.width).saturating_sub(text.width());
            let left = pad / 2;
            let padded = format!("{}{text}{}", " ".repeat(left), " ".repeat(pad - left));
            buf.set_stringn(rect.x, rect.y, padded, usize::from(rect.width), style);
        }
    }

    fn render_shadow(&self, rect: Rect, area: Rect, buf: &mut Buffer) {
        let right = Rect::new(rect.right(), rect.y + 1, 2, rect.height);
        let below = Rect::new(rect.x + 2, rect.bottom(), rect.width, 1);
        for strip in [right, below] {
            buf.set_style(strip.intersection(area), self.shadow_style);
        }
    }

    fn draw(&self, area: Rect, buf: &mut Buffer, selected: usize) {
        if self.dim_backdrop {
            buf.set_style(area, Style::new().add_modifier(Modifier::DIM));
        }
        let l = self.layout(area);
        if l.rect.is_empty() {
            return;
        }
        if self.shadow {
            self.render_shadow(l.rect, area, buf);
        }
        if self.opaque {
            Clear.render(l.rect, buf);
        }
        buf.set_style(l.rect, self.base_style());
        self.block().render(l.rect, buf);
        let body = self.body(l.body.width);
        let max_scroll = clamp_u16(body.len()).saturating_sub(l.body.height);
        Paragraph::new(body)
            .alignment(self.body_alignment)
            .scroll((self.scroll.min(max_scroll), 0))
            .render(l.body, buf);
        if let (Some(content), Some(rect)) = (&self.content, l.content) {
            let pal = Palette {
                accent: self.accent(),
                muted: self.theme.muted_color(),
                error: self.theme.color(Tone::Error),
                warning: self.theme.color(Tone::Warning),
                success: self.theme.color(Tone::Success),
            };
            content.render(rect, buf, &pal);
        }
        if let (Some(hint), Some(rect)) = (&self.hint, l.hint) {
            let style = self
                .hint_style
                .unwrap_or_else(|| Style::new().fg(self.theme.muted_color()));
            Paragraph::new(hint.clone().patch_style(style))
                .alignment(self.hint_alignment)
                .render(rect, buf);
        }
        self.render_buttons(&l.buttons, selected, buf);
    }
}

fn clamp_u16(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

impl Widget for &Dialog<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.draw(area, buf, 0);
    }
}

impl Widget for Dialog<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Widget::render(&self, area, buf);
    }
}

impl StatefulWidget for &Dialog<'_> {
    type State = DialogState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut DialogState) {
        state.sync(self.buttons.len());
        self.draw(area, buf, state.selected());
    }
}

impl StatefulWidget for Dialog<'_> {
    type State = DialogState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut DialogState) {
        StatefulWidget::render(&self, area, buf, state);
    }
}
