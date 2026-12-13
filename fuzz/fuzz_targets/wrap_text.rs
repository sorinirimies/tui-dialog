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
    let dialog = tui_dialogs::Dialog::new("t").message(text.to_owned()).buttons(["a", "b"]).hint("h");
    let area = Rect::new(0, 0, u16::from(area_w), u16::from(area_h));
    let mut buf = Buffer::empty(area);
    dialog.render(area, &mut buf);
});
