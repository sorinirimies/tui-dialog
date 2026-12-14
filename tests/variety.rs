//! The ready-made dialogs and the interactive content rows, as a user sees them.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier},
    widgets::{StatefulWidget, Widget},
};
use tui_dialogs::{ChoiceState, Choices, Dialog, DialogSize, DialogState, Input, InputState, Tone};

const AREA: Rect = Rect::new(0, 0, 80, 24);

fn render(d: &Dialog) -> (Buffer, Rect) {
    let mut buf = Buffer::empty(AREA);
    let r = d.rect_in(AREA);
    Widget::render(d, AREA, &mut buf);
    (buf, r)
}

fn rows(buf: &Buffer, r: Rect) -> Vec<String> {
    (r.y..r.bottom())
        .map(|y| (r.x..r.right()).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn notices_have_their_tone_icon_and_an_ok_button() {
    for (d, tone, icon) in [
        (Dialog::info("T", "m"), Tone::Info, "ℹ"),
        (Dialog::success("T", "m"), Tone::Success, "✔"),
        (Dialog::warning("T", "m"), Tone::Warning, "⚠"),
        (Dialog::error("T", "m"), Tone::Error, "✖"),
    ] {
        let (buf, r) = render(&d);
        let lines = rows(&buf, r);
        assert!(lines[0].contains(&format!("{icon} T")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("[ OK ]")), "{lines:?}");
        assert_eq!(buf[(r.x, r.y)].fg, tone.color());
    }
}

#[test]
fn question_dialogs_offer_the_right_buttons() {
    let labels = |d: &Dialog| d.button_areas(AREA).len();
    assert_eq!(labels(&Dialog::confirm("T", "m")), 2);
    assert_eq!(labels(&Dialog::yes_no_cancel("T", "m")), 3);
    let (buf, r) = render(&Dialog::danger("T", "m"));
    let text = rows(&buf, r).join("\n");
    assert!(text.contains("[ Delete ]") && text.contains("[ Cancel ]"));
    assert!(text.contains('╭'), "danger has a rounded frame");
}

#[test]
fn prompt_shows_label_text_and_the_cursor() {
    let state = InputState::with_text("Ada");
    let d = Dialog::prompt("Rename", "Name:", &state);
    let (buf, r) = render(&d);
    let lines = rows(&buf, r);
    let line = lines.iter().find(|l| l.contains("Name:")).unwrap();
    assert!(line.contains("Name: Ada"), "{line:?}");
    // The cursor is a reversed cell right after the text.
    let y = r.y + u16::try_from(lines.iter().position(|l| l == line).unwrap()).unwrap();
    let col = line.split("Ada").next().unwrap().chars().count() + 3;
    let x = r.x + u16::try_from(col).unwrap();
    assert!(buf[(x, y)].modifier.contains(Modifier::REVERSED));
}

#[test]
fn password_never_shows_the_text() {
    let state = InputState::with_text("hunter2");
    let (buf, r) = render(&Dialog::password("Auth", "Password:", &state));
    let text = rows(&buf, r).join("\n");
    assert!(!text.contains("hunter2"));
    assert!(text.contains("•••••••"));
}

#[test]
fn choose_lists_rows_and_highlights_the_cursor() {
    let mut state = ChoiceState::new(3);
    state.next();
    let d = Dialog::choose("Open with", ["Editor", "Viewer", "Terminal"], &state);
    let (buf, r) = render(&d);
    let lines = rows(&buf, r);
    let at = lines
        .iter()
        .position(|l| l.contains("› Viewer"))
        .expect("cursor row");
    let y = r.y + u16::try_from(at).unwrap();
    assert!(buf[(r.x + 3, y)].modifier.contains(Modifier::REVERSED));
    assert!(lines.iter().any(|l| l.contains("Editor")));
}

#[test]
fn choose_many_shows_ticks() {
    let mut state = ChoiceState::new(2);
    state.toggle();
    let (buf, r) = render(&Dialog::choose_many("Pick", ["a", "b"], &state));
    let text = rows(&buf, r).join("\n");
    assert!(text.contains("[x] a") && text.contains("[ ] b"), "{text}");
}

#[test]
fn a_long_list_is_capped_and_scrolls() {
    let mut state = ChoiceState::new(50);
    state.select(40);
    let items: Vec<String> = (0..50).map(|i| format!("row{i}")).collect();
    let d = Dialog::new("Many")
        .choices(Choices::new(items, &state).max_rows(4))
        .buttons(["OK"]);
    // border + 4 rows + blank + buttons + border
    assert_eq!(d.rect_in(AREA).height, 8);
    let text = rows(&render(&d).0, d.rect_in(AREA)).join("\n");
    assert!(text.contains("row40") && !text.contains("row0 "), "{text}");
}

#[test]
fn progress_dialogs_draw_a_bar() {
    let (buf, r) = render(&Dialog::progress_bar("Copying", 0.5).message("12 of 24 files"));
    let text = rows(&buf, r).join("\n");
    assert!(
        text.contains('█') && text.contains('░') && text.contains("50%"),
        "{text}"
    );
    let (buf, r) = render(&Dialog::busy("Working", 3));
    let text = rows(&buf, r).join("\n");
    assert!(text.contains('█') && !text.contains('%'), "{text}");
}

#[test]
fn content_sits_between_message_and_buttons() {
    let state = InputState::new();
    let d = Dialog::new("t")
        .message("hello")
        .input(Input::new(&state))
        .buttons(["OK"])
        .hint("keys");
    // border + msg + blank + field + blank + buttons + blank + hint + border
    assert_eq!(d.rect_in(AREA).height, 9);
    let lines = rows(&render(&d).0, d.rect_in(AREA));
    let order: Vec<usize> = ["hello", "[ OK ]", "keys"]
        .iter()
        .map(|t| lines.iter().position(|l| l.contains(t)).unwrap())
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{lines:?}");
}

#[test]
fn toast_is_small_top_right_and_untitled() {
    let d = Dialog::toast(Tone::Success, "Saved");
    let r = d.rect_in(AREA);
    assert_eq!(r.right(), AREA.right() - 1);
    assert_eq!(r.y, 1);
    assert_eq!(r.height, 1);
    let (buf, r) = render(&d);
    assert_eq!(buf[(r.x, r.y)].fg, Color::Green);
    assert!(rows(&buf, r)[0].contains("Saved"));
}

#[test]
fn presets_keep_working_with_the_builder_afterwards() {
    let d = Dialog::danger("Delete", "Gone for good")
        .size(DialogSize::Large)
        .tone(Tone::Warning);
    assert_eq!(d.rect_in(AREA).width, 80);
    let mut state = DialogState::new(0);
    StatefulWidget::render(&d, AREA, &mut Buffer::empty(AREA), &mut state);
    assert_eq!(state.count(), 2);
}

#[test]
fn nothing_panics_on_tiny_areas() {
    let (i, c) = (InputState::with_text("abc"), ChoiceState::new(4));
    let dialogs = [
        Dialog::prompt("t", "label:", &i),
        Dialog::password("t", "p:", &i),
        Dialog::choose("t", ["a", "b", "c", "d"], &c),
        Dialog::choose_many("t", ["a", "b"], &c),
        Dialog::progress_bar("t", 0.3).message("m").hint("h"),
        Dialog::busy("t", 7),
        Dialog::toast(Tone::Info, "x"),
        Dialog::yes_no_cancel("t", "m"),
    ];
    for d in &dialogs {
        for w in 0..8 {
            for h in 0..8 {
                let a = Rect::new(1, 1, w, h);
                Widget::render(d, a, &mut Buffer::empty(Rect::new(0, 0, 10, 10)));
            }
        }
    }
}
