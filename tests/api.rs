//! The public API as a user of the crate sees it.

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    widgets::{BorderType, StatefulWidget, Widget},
};
use tui_dialogs::{Anchor, Button, Dialog, DialogState, DialogTheme, Size, Tone};

const AREA: Rect = Rect::new(0, 0, 80, 24);

fn text(buf: &Buffer, rect: Rect) -> Vec<String> {
    (rect.y..rect.bottom())
        .map(|y| {
            (rect.x..rect.right())
                .map(|x| buf[(x, y)].symbol())
                .collect()
        })
        .collect()
}

#[test]
fn height_follows_content_not_the_terminal() {
    let d = Dialog::new("t").message("a\nb");
    assert_eq!(d.rect_in(Rect::new(0, 0, 100, 30)).height, 4);
    assert_eq!(d.rect_in(Rect::new(0, 0, 300, 90)).height, 4);
}

#[test]
fn buttons_and_hint_add_rows() {
    let d = Dialog::new("t").message("a").buttons(["Ok"]).hint("h");
    // border + body + blank + buttons + blank + hint + border
    assert_eq!(d.rect_in(AREA).height, 7);
}

#[test]
fn message_wraps_to_the_width() {
    let d = Dialog::new("t")
        .width(Size::Fixed(12))
        .message("one two three four");
    // inner width 12-2-2 = 8: "one two" / "three" / "four"
    assert_eq!(d.rect_in(AREA).height, 5);
}

#[test]
fn auto_width_fits_the_content() {
    let d = Dialog::new("t").width(Size::Auto).message("hello");
    assert_eq!(d.rect_in(AREA).width, 5 + 4);
    let long = Dialog::new("t")
        .width(Size::Auto)
        .max_width(20)
        .message("x".repeat(100));
    assert_eq!(long.rect_in(AREA).width, 20);
}

#[test]
fn never_exceeds_the_area_or_max_height() {
    let d = Dialog::new("t").message("x\n".repeat(40)).max_height(12);
    assert_eq!(d.rect_in(AREA).height, 12);
    let tiny = Rect::new(0, 0, 20, 4);
    let r = d.rect_in(tiny);
    assert!(r.width <= 20 && r.height <= 4);
}

#[test]
fn anchor_margin_and_offset_place_the_box() {
    let d = Dialog::new("t")
        .width(Size::Fixed(10))
        .anchor(Anchor::TopLeft)
        .margin(2);
    let r = d.rect_in(AREA);
    assert_eq!((r.x, r.y), (2, 2));
    let moved = d.offset(3, 1).rect_in(AREA);
    assert_eq!((moved.x, moved.y), (5, 3));
}

#[test]
fn is_opaque_and_framed_in_the_tone_colour() {
    let mut buf = Buffer::empty(AREA);
    for y in 0..AREA.height {
        buf.set_string(0, y, "X".repeat(80), Style::default());
    }
    let d = Dialog::new("Hi").tone(Tone::Error).message("body");
    let r = d.rect_in(AREA);
    Widget::render(&d, AREA, &mut buf);
    assert_eq!(buf[(r.x, r.y)].fg, Color::Red);
    assert_eq!(buf[(r.x + 2, r.y + 1)].symbol(), "b");
    // The cell right of the text is blank, not stale "X".
    assert_eq!(buf[(r.x + 8, r.y + 1)].symbol(), " ");
}

#[test]
fn theme_background_fills_the_box() {
    let theme = DialogTheme::default().background(Color::Rgb(1, 2, 3));
    let d = Dialog::new("t").theme(theme).message("x");
    let mut buf = Buffer::empty(AREA);
    let r = d.rect_in(AREA);
    Widget::render(&d, AREA, &mut buf);
    assert_eq!(buf[(r.x + 1, r.y + 1)].bg, Color::Rgb(1, 2, 3));
}

#[test]
fn border_type_and_icon_show_up() {
    let d = Dialog::new("Warn")
        .tone(Tone::Warning)
        .show_icon(true)
        .border_type(BorderType::Rounded);
    let mut buf = Buffer::empty(AREA);
    let r = d.rect_in(AREA);
    Widget::render(&d, AREA, &mut buf);
    let rows = text(&buf, r);
    assert!(rows[0].starts_with('╭'), "{rows:?}");
    assert!(rows[0].contains("⚠ Warn"), "{rows:?}");
}

#[test]
fn selected_button_is_highlighted_and_state_follows() {
    let d = Dialog::new("t").buttons(["Yes", "No"]);
    let mut state = DialogState::new(0);
    state.next(); // no buttons known yet: stays 0
    let mut buf = Buffer::empty(AREA);
    StatefulWidget::render(&d, AREA, &mut buf, &mut state);
    assert_eq!(state.count(), 2);
    state.next();
    let mut buf = Buffer::empty(AREA);
    StatefulWidget::render(&d, AREA, &mut buf, &mut state);
    let rects = d.button_areas(AREA);
    assert!(
        buf[(rects[1].x, rects[1].y)]
            .modifier
            .contains(Modifier::REVERSED)
    );
    assert!(
        !buf[(rects[0].x, rects[0].y)]
            .modifier
            .contains(Modifier::REVERSED)
    );
}

#[test]
fn button_hit_test_and_per_button_style() {
    let d = Dialog::new("t")
        .buttons([
            Button::new("Delete").style(Style::new().fg(Color::Red)),
            "Cancel".into(),
        ])
        .button_alignment(Alignment::Left);
    let rects = d.button_areas(AREA);
    assert_eq!(rects.len(), 2);
    assert_eq!(d.button_at(AREA, rects[1].x, rects[1].y), Some(1));
    assert_eq!(d.button_at(AREA, 0, 0), None);
    let mut buf = Buffer::empty(AREA);
    StatefulWidget::render(&d, AREA, &mut buf, &mut DialogState::new(2));
    assert_eq!(buf[(rects[0].x + 2, rects[0].y)].symbol(), "D");
    assert_eq!(buf[(rects[1].x + 2, rects[1].y)].fg, Color::Reset);
}

#[test]
fn equal_buttons_share_a_width() {
    let d = Dialog::new("t")
        .buttons(["Ok", "Cancel"])
        .equal_buttons(true);
    let r = d.button_areas(AREA);
    assert_eq!(r[0].width, r[1].width);
}

#[test]
fn dim_backdrop_and_shadow_touch_outside_cells() {
    let d = Dialog::new("t")
        .width(Size::Fixed(20))
        .dim_backdrop(true)
        .shadow(true);
    let mut buf = Buffer::empty(AREA);
    let r = d.rect_in(AREA);
    Widget::render(&d, AREA, &mut buf);
    assert!(buf[(0, 0)].modifier.contains(Modifier::DIM));
    assert_eq!(buf[(r.right(), r.y + 1)].bg, Color::Black);
}

#[test]
fn tiny_areas_do_not_panic() {
    let d = Dialog::new("title")
        .message("some text")
        .buttons(["A", "B"])
        .hint("h")
        .shadow(true);
    for w in 0..8 {
        for h in 0..8 {
            let a = Rect::new(1, 1, w, h);
            let mut buf = Buffer::empty(Rect::new(0, 0, 10, 10));
            StatefulWidget::render(&d, a, &mut buf, &mut DialogState::new(2));
        }
    }
}

#[test]
fn styled_hint_keeps_its_spans() {
    use ratatui::text::{Line, Span};
    let hint = Line::from(vec![
        Span::styled("y", Style::new().fg(Color::Green)),
        Span::raw(" yes"),
    ]);
    let d = Dialog::new("t").hint(hint);
    let mut buf = Buffer::empty(AREA);
    let r = d.rect_in(AREA);
    Widget::render(&d, AREA, &mut buf);
    let found = (r.x..r.right()).any(|x| {
        let c = &buf[(x, r.bottom() - 2)];
        c.symbol() == "y" && c.fg == Color::Green
    });
    assert!(found);
}

#[test]
fn size_presets_set_width_and_height() {
    use tui_dialogs::DialogSize;
    let area = Rect::new(0, 0, 200, 50);
    let at = |s| Dialog::new("t").message("x").size(s).rect_in(area);
    assert_eq!(at(DialogSize::Small).width, 40);
    assert_eq!(at(DialogSize::Medium).width, 60);
    assert_eq!(at(DialogSize::Large), Rect::new(60, 10, 80, 30));
    assert_eq!(at(DialogSize::Huge).width, 120); // 90 % of 200, capped
    assert_eq!(at(DialogSize::Huge).height, 40);
    assert_eq!(at(DialogSize::Full), area);
    // A preset can be adjusted afterwards.
    let r = Dialog::new("t")
        .size(DialogSize::Large)
        .height(Size::Fixed(9))
        .rect_in(area);
    assert_eq!((r.width, r.height), (80, 9));
}

#[test]
fn scroll_moves_the_body_and_is_clamped() {
    let lines = (0..30)
        .map(|i| format!("line{i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let d = Dialog::new("t")
        .message(lines)
        .height(Size::Fixed(8))
        .width(Size::Fixed(20));
    let first = |d: &Dialog| {
        let mut buf = Buffer::empty(AREA);
        let r = d.rect_in(AREA);
        Widget::render(d, AREA, &mut buf);
        text(&buf, r)[1].clone()
    };
    assert!(first(&d).contains("line0"));
    assert!(first(&d.clone().scroll(5)).contains("line5"));
    // Past the end: the last line stays visible.
    assert!(first(&d.scroll(500)).contains("line24"));
}

#[test]
fn every_preset_survives_tiny_areas() {
    use tui_dialogs::DialogSize;
    for s in [
        DialogSize::Small,
        DialogSize::Medium,
        DialogSize::Large,
        DialogSize::Huge,
        DialogSize::Full,
    ] {
        let d = Dialog::new("t")
            .size(s)
            .message("hello")
            .buttons(["a"])
            .hint("h");
        for w in 0..6 {
            let a = Rect::new(0, 0, w, w);
            Widget::render(&d, a, &mut Buffer::empty(Rect::new(0, 0, 8, 8)));
        }
    }
}
