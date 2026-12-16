//! Validation, password dialogs, forms and event helpers as an app uses them.

use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind},
    layout::Rect,
    style::{Color, Modifier},
    widgets::Widget,
};
use tui_dialogs::{
    Dialog, DialogEvent, DialogState, Form, FormState, Input, InputState, Strength, Validator,
};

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
fn an_input_error_shows_under_the_field_in_the_error_colour() {
    let state = InputState::with_text("ab");
    let d = Dialog::new("t").input(
        Input::new(&state)
            .label("Name:")
            .error(Some("At least 3 characters")),
    );
    let (buf, r) = render(&d);
    let lines = rows(&buf, r);
    let at = lines
        .iter()
        .position(|l| l.contains("✖ At least 3"))
        .expect("error line");
    let y = r.y + u16::try_from(at).unwrap();
    let x = r.x + u16::try_from(lines[at].chars().position(|c| c == '✖').unwrap()).unwrap();
    assert_eq!(buf[(x, y)].fg, Color::Red);
    // The field itself is red too.
    assert_eq!(buf[(x, y - 1)].fg, Color::Red);
    // And it costs a row.
    let plain = Dialog::new("t").input(Input::new(&state).label("Name:"));
    assert_eq!(d.rect_in(AREA).height, plain.rect_in(AREA).height + 1);
}

#[test]
fn clearing_the_error_removes_the_row() {
    let state = InputState::new();
    let none: Option<&str> = None;
    let d = Dialog::new("t").input(Input::new(&state).error(none));
    assert_eq!(
        d.rect_in(AREA).height,
        Dialog::new("t")
            .input(Input::new(&state))
            .rect_in(AREA)
            .height
    );
}

#[test]
fn reveal_shows_the_real_text_of_a_masked_field() {
    let state = InputState::with_text("hunter2");
    let d = Dialog::new("t").input(Input::new(&state).masked());
    let (buf, r) = render(&d);
    assert!(!rows(&buf, r).join("\n").contains("hunter2"));
    let d = Dialog::new("t").input(Input::new(&state).masked().reveal(true));
    let (buf, r) = render(&d);
    assert!(rows(&buf, r).join("\n").contains("hunter2"));
}

#[test]
fn the_strength_meter_has_bars_a_name_and_a_colour() {
    let state = InputState::with_text("x");
    for (st, name, colour) in [
        (Strength::Weak, "Weak", Color::Red),
        (Strength::Fair, "Fair", Color::Yellow),
        (Strength::Strong, "Strong", Color::Green),
    ] {
        let d = Dialog::new("t").input(Input::new(&state).strength(st));
        let (buf, r) = render(&d);
        let lines = rows(&buf, r);
        let at = lines
            .iter()
            .position(|l| l.contains(name))
            .unwrap_or_else(|| panic!("{name}: {lines:?}"));
        let x = r.x + u16::try_from(lines[at].chars().position(|c| c == '█').unwrap()).unwrap();
        assert_eq!(buf[(x, r.y + u16::try_from(at).unwrap())].fg, colour);
        assert_eq!(lines[at].chars().filter(|c| *c == '█').count(), st.bars());
    }
}

#[test]
fn a_form_aligns_labels_and_focuses_one_field() {
    let (user, host) = (
        InputState::with_text("ada"),
        InputState::with_text("example.org"),
    );
    for focus in [0, 1] {
        let d = Dialog::new("Connect").form(
            Form::new([
                Input::new(&user).label("User:"),
                Input::new(&host).label("Hostname:"),
            ])
            .focus(focus),
        );
        let (buf, r) = render(&d);
        let lines = rows(&buf, r);
        // Both values start in the same column.
        let col = |needle: &str| {
            lines
                .iter()
                .find_map(|l| l.find(needle).map(|b| l[..b].chars().count()))
        };
        assert_eq!(col("ada"), col("example.org"), "{lines:?}");
        // Only the focused field shows a cursor cell.
        let reversed = (r.y..r.bottom())
            .filter(|&y| {
                (r.x..r.right()).any(|x| buf[(x, y)].modifier.contains(Modifier::REVERSED))
            })
            .count();
        assert_eq!(reversed, 1);
        let y_user =
            r.y + u16::try_from(lines.iter().position(|l| l.contains("ada")).unwrap()).unwrap();
        let on_user =
            (r.x..r.right()).any(|x| buf[(x, y_user)].modifier.contains(Modifier::REVERSED));
        assert_eq!(on_user, focus == 0);
    }
}

#[test]
fn form_gap_and_errors_add_rows() {
    let (a, b) = (InputState::new(), InputState::new());
    let base = Dialog::new("t").form(Form::new([Input::new(&a), Input::new(&b)]));
    let gapped = Dialog::new("t").form(Form::new([Input::new(&a), Input::new(&b)]).gap(1));
    let with_error = Dialog::new("t").form(Form::new([
        Input::new(&a).error(Some("bad")),
        Input::new(&b),
    ]));
    let h = |d: &Dialog| d.rect_in(AREA).height;
    assert_eq!((h(&gapped), h(&with_error)), (h(&base) + 1, h(&base) + 1));
}

#[test]
fn set_password_shows_strength_rule_and_mismatch() {
    let policy = Validator::password();
    let (weak, empty) = (InputState::with_text("abc"), InputState::new());
    let (buf, r) = render(&Dialog::set_password(
        "New password",
        &weak,
        &empty,
        0,
        false,
        &policy,
    ));
    let text = rows(&buf, r).join("\n");
    assert!(text.contains("Weak"), "{text}");
    assert!(text.contains("✖ At least 8 characters"), "{text}");
    assert!(
        !text.contains("do not match"),
        "nothing typed in the confirmation yet"
    );
    assert!(!text.contains("abc"), "masked");

    let (good, other) = (
        InputState::with_text("Sunny-Day-42"),
        InputState::with_text("Sunny-Day-4"),
    );
    let (buf, r) = render(&Dialog::set_password(
        "New password",
        &good,
        &other,
        1,
        false,
        &policy,
    ));
    let text = rows(&buf, r).join("\n");
    assert!(text.contains("Good"), "{text}");
    assert!(text.contains("✖ Passwords do not match"), "{text}");
    assert!(!text.contains("At least"), "{text}");

    let same = InputState::with_text("Sunny-Day-42");
    let (buf, r) = render(&Dialog::set_password(
        "New password",
        &good,
        &same,
        1,
        true,
        &policy,
    ));
    let text = rows(&buf, r).join("\n");
    assert!(!text.contains("✖"), "{text}");
    assert!(text.contains("Sunny-Day-42"), "revealed: {text}");
    assert!(policy.check_confirmed(good.value(), same.value()).is_ok());
}

#[test]
fn a_blank_untouched_password_dialog_is_calm() {
    let (a, b) = (InputState::new(), InputState::new());
    let (buf, r) = render(&Dialog::set_password(
        "New password",
        &a,
        &b,
        0,
        false,
        &Validator::password_strict(),
    ));
    let text = rows(&buf, r).join("\n");
    assert!(!text.contains('✖') && !text.contains("Weak"), "{text}");
}

#[test]
fn keys_drive_a_whole_dialog_without_hand_written_handling() {
    // A prompt: type, edit, Tab to the buttons is the app's call; Enter answers.
    let mut name = InputState::new();
    let mut buttons = DialogState::new(2);
    for k in [
        KeyCode::Char('A'),
        KeyCode::Char('d'),
        KeyCode::Char('a'),
        KeyCode::Backspace,
        KeyCode::Char('x'),
    ] {
        assert!(name.handle_key(KeyEvent::from(k)));
    }
    assert_eq!(name.value(), "Adx");
    assert_eq!(buttons.handle_key(KeyEvent::from(KeyCode::Tab)), None);
    assert_eq!(
        buttons.handle_key(KeyEvent::from(KeyCode::Enter)),
        Some(DialogEvent::Pressed(1))
    );
    let mut form = FormState::new(2);
    assert!(form.handle_key(KeyEvent::from(KeyCode::Tab)));
    assert_eq!(form.focus(), 1);
    assert!(!name.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)));
}

#[test]
fn a_click_on_a_button_selects_and_presses_it() {
    let d = Dialog::confirm("Quit", "Save first?");
    let mut state = DialogState::new(2);
    let rects = d.button_areas(AREA);
    let click = |kind, x, y| MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    };
    let down = MouseEventKind::Down(MouseButton::Left);
    assert_eq!(
        d.handle_mouse(&mut state, AREA, click(down, rects[1].x, rects[1].y)),
        Some(DialogEvent::Pressed(1))
    );
    assert_eq!(state.selected(), 1);
    assert_eq!(
        d.handle_mouse(&mut state, AREA, click(down, 0, 0)),
        None,
        "a click elsewhere"
    );
    assert_eq!(
        d.handle_mouse(
            &mut state,
            AREA,
            click(
                MouseEventKind::Up(MouseButton::Left),
                rects[0].x,
                rects[0].y
            )
        ),
        None
    );
    assert_eq!(state.selected(), 1);
}

#[test]
fn forms_and_errors_survive_tiny_areas() {
    let (a, b) = (InputState::with_text("abcdef"), InputState::new());
    let policy = Validator::password_strict();
    let dialogs = [
        Dialog::set_password("t", &a, &b, 0, false, &policy),
        Dialog::set_password("t", &a, &a, 1, true, &policy),
        Dialog::new("t").form(
            Form::new([
                Input::new(&a)
                    .label("long label:")
                    .error(Some("a very long error message")),
                Input::new(&b).strength(Strength::Good),
            ])
            .gap(2),
        ),
        Dialog::new("t").form(Form::new(Vec::new())),
    ];
    for d in &dialogs {
        for w in 0..9 {
            for h in 0..9 {
                Widget::render(
                    d,
                    Rect::new(1, 1, w, h),
                    &mut Buffer::empty(Rect::new(0, 0, 10, 10)),
                );
            }
        }
    }
}
