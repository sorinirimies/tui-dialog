#![no_main]
//! Properties: every wrapped line fits the width (unless one glyph is wider than it),
//! wrapping loses no word characters, and a dialog renders into any area without panicking.

use libfuzzer_sys::fuzz_target;
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
use unicode_width::UnicodeWidthStr;

fuzz_target!(|data: (&str, u8, u8, u8)| {
    let (text, w, area_w, area_h) = data;
    let width = usize::from(w % 40);
    let lines = tui_dialogs::wrap_text(text, width);
    if width == 0 {
        assert!(lines.is_empty());
    }
    for l in &lines {
        assert!(l.width() <= width || l.chars().count() == 1, "{l:?} > {width}");
    }
    let squeeze = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    if width > 0 {
        assert_eq!(squeeze(&lines.concat()), squeeze(text));
    }
    // Validation and strength never panic, and a valid password has no problem to report.
    let strength = tui_dialogs::Strength::of(text);
    assert!(strength.bars() >= 1);
    let policy = tui_dialogs::Validator::password();
    assert_eq!(policy.is_valid(text), policy.check(text).is_empty());
    let area = Rect::new(0, 0, u16::from(area_w), u16::from(area_h));
    let dialog = tui_dialogs::Dialog::new("t").message(text.to_owned()).buttons(["a", "b"]).hint("h");
    dialog.render(area, &mut Buffer::empty(area));

    // The interactive rows: typed text, a cursor anywhere, a long list, any ratio.
    let mut input = tui_dialogs::InputState::with_text(text);
    for _ in 0..(w % 7) {
        input.left();
    }
    let mut choices = tui_dialogs::ChoiceState::new(usize::from(w));
    choices.select(usize::from(area_w));
    let items: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
    for d in [
        tui_dialogs::Dialog::prompt(text.to_owned(), text.to_owned(), &input),
        tui_dialogs::Dialog::password("p", text.to_owned(), &input),
        tui_dialogs::Dialog::choose_many(text.to_owned(), items, &choices),
        tui_dialogs::Dialog::progress_bar("p", f64::from(area_w) / 100.0 - 1.0),
        tui_dialogs::Dialog::busy("b", usize::from(area_h) * 31),
        tui_dialogs::Dialog::set_password(
            text.to_owned(),
            &input,
            &input,
            usize::from(w),
            w % 2 == 0,
            &tui_dialogs::Validator::password_strict(),
        ),
    ] {
        d.render(area, &mut Buffer::empty(area));
    }
});
