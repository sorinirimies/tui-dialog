# tui-dialogs

[![CI](https://github.com/sorinirimies/tui-dialogs/actions/workflows/ci.yml/badge.svg)](https://github.com/sorinirimies/tui-dialogs/actions/workflows/ci.yml)
[![Security](https://github.com/sorinirimies/tui-dialogs/actions/workflows/security.yml/badge.svg)](https://github.com/sorinirimies/tui-dialogs/actions/workflows/security.yml)
[![Fuzz](https://github.com/sorinirimies/tui-dialogs/actions/workflows/fuzz.yml/badge.svg)](https://github.com/sorinirimies/tui-dialogs/actions/workflows/fuzz.yml)
[![crates.io](https://img.shields.io/crates/v/tui-dialogs.svg)](https://crates.io/crates/tui-dialogs)
[![docs.rs](https://img.shields.io/docsrs/tui-dialogs)](https://docs.rs/tui-dialogs)
[![Downloads](https://img.shields.io/crates/d/tui-dialogs)](https://crates.io/crates/tui-dialogs)
[![Install](https://img.shields.io/badge/install-cargo%20add%20tui--dialogs-orange?logo=rust)](https://crates.io/crates/tui-dialogs)
[![MSRV](https://img.shields.io/crates/msrv/tui-dialogs)](https://crates.io/crates/tui-dialogs)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/sorinirimies/tui-dialogs#license)

Configurable modal dialog widget for [Ratatui](https://ratatui.rs): a framed box with title,
word-wrapped message, styled lines, buttons and a hint line. It sizes itself to its content,
wipes what is behind it and is opaque.

## Install

```sh
cargo add tui-dialogs
```

## Previews

### Gallery: every style

![Gallery](examples/vhs/generated/gallery.gif)

### Size presets (`s` in the gallery)

![Sizes](examples/vhs/generated/sizes.gif)

### Typing, lists, ticks and progress

![Interactive](examples/vhs/generated/interactive.gif)

### Validation, password strength and a form

![Forms](examples/vhs/generated/forms.gif)

### Moving the button selection

![Buttons](examples/vhs/generated/buttons.gif)

Regenerate with `vhs examples/vhs/<name>.tape` (GIFs are stored in Git LFS).

## Use

```rust
use ratatui::{buffer::Buffer, layout::Rect, widgets::{BorderType, StatefulWidget}};
use tui_dialogs::{Anchor, Dialog, DialogState, Tone};

let dialog = Dialog::new("Delete file")
    .tone(Tone::Warning)
    .show_icon(true)
    .border_type(BorderType::Rounded)
    .message("report.pdf will be removed for good.\nContinue?")
    .buttons(["Delete", "Cancel"])
    .hint("←/→ choose · Enter confirm · Esc cancel")
    .anchor(Anchor::Center);

// Keep the state in your app; move it from your key handler.
let mut state = DialogState::new(2);
state.next();

let area = Rect::new(0, 0, 80, 24);
let mut buf = Buffer::empty(area);
// In a real app: frame.render_stateful_widget(&dialog, frame.area(), &mut state);
StatefulWidget::render(&dialog, area, &mut buf, &mut state);
assert_eq!(state.selected(), 1);
```

## Ready-made dialogs

One call each; every one returns a normal `Dialog`, so you can keep styling it.

| Constructor | What you get |
|-------------|--------------|
| `Dialog::info`, `success`, `warning`, `error` | message, tone colour and icon, *OK* |
| `Dialog::confirm` | *Yes* / *No* |
| `Dialog::yes_no_cancel` | *Yes* / *No* / *Cancel* |
| `Dialog::danger` | red, rounded, *Delete* / *Cancel* |
| `Dialog::prompt(title, label, &InputState)` | one-line text field, *OK* / *Cancel* |
| `Dialog::password(title, label, &InputState)` | the same, text shown as `•` |
| `Dialog::set_password(title, &pw, &confirm, focus, reveal, &policy)` | choose a password: strength meter, rules, confirmation |
| `Dialog::choose(title, items, &ChoiceState)` | pick one row |
| `Dialog::choose_many(title, items, &ChoiceState)` | tick several rows |
| `Dialog::progress_bar(title, ratio)` | a bar with a percentage |
| `Dialog::busy(title, tick)` | a moving bar and spinner for unknown work |
| `Dialog::toast(tone, message)` | small notice, top right, no buttons |

## Typing, lists and progress

The widgets are stateless: the text, the cursor and the ticks live in small state types you
keep in your app (`InputState`, `ChoiceState`, `DialogState`). Your key handler moves them,
the dialog only draws them.

```rust
use ratatui::{buffer::Buffer, layout::Rect, widgets::StatefulWidget};
use tui_dialogs::{ChoiceState, Dialog, DialogState, InputState};

let mut name = InputState::with_text("report.pdf");
name.insert('!');                       // from your key handler
name.left();

let mut files = ChoiceState::new(3);
files.next();
files.toggle();                         // Space ticks a row

let area = Rect::new(0, 0, 80, 24);
let mut buf = Buffer::empty(area);
let mut buttons = DialogState::new(2);

let rename = Dialog::prompt("Rename", "New name:", &name);
StatefulWidget::render(&rename, area, &mut buf, &mut buttons);

let pick = Dialog::choose_many("Archive", ["a.txt", "b.txt", "c.txt"], &files);
StatefulWidget::render(&pick, area, &mut buf, &mut buttons);
assert_eq!(files.checked(), [1]);
```

For a custom mix, put a field into any dialog: `.input(Input::new(&state).label("Name:").placeholder("…"))`,
`.choices(Choices::new(items, &state).multi(true).max_rows(8))` or `.progress(Progress::new(0.4))`.
A field sits between the message and the buttons.

## Validation and passwords

A `Validator` is a list of `Rule`s (`Required`, `MinLen`, `MaxLen`, `Uppercase`, `Lowercase`, `Digit`,
`Symbol`, `NoWhitespace`, `NotCommon`, or your own `Custom` check). It prints nothing: ask it for the
problems of the current text and pass the first one to `Input::error`, which turns the field red and
shows the message under it.

```rust
use tui_dialogs::{Dialog, Input, InputState, Rule, Strength, Validator};

let policy = Validator::password();           // 8+, a-z, A-Z, 0-9, not a common password
let strict = Validator::password_strict();    // 12+, plus a symbol, no spaces
let username = Validator::new().rule(Rule::Required).rule(Rule::MaxLen(16));

let typed = InputState::with_text("hunter2");
let error = policy.first_error(typed.value());          // Some("At least 8 characters")
let field = Input::new(&typed)
    .label("Password:")
    .masked()
    .strength(Strength::of(typed.value()))              // ███░ Good
    .error(error);
let dialog = Dialog::new("Sign up").input(field).buttons(["OK", "Cancel"]);
# let _ = (strict, username, dialog);
```

`Dialog::set_password(title, &password, &confirm, focus, reveal, &policy)` is the whole "choose a
password" dialog: two masked fields, a strength meter, the first broken rule, and
`Passwords do not match`. Check `policy.check_confirmed(pw, again)` before you accept it.
`Strength::of` estimates from the character classes, the length and the number of different
characters; it is a guide for the user, not a security guarantee.

`Form::new([Input, Input, …])` stacks several fields with their labels aligned and one focused
(`FormState` moves the focus); `Dialog::form(..)` puts it in a dialog.

## Key and mouse handling

With the default `crossterm` feature the state types take events, so you do not write the editing
yourself:

| Call | Does |
|---|---|
| `InputState::handle_key` | characters, Backspace, Delete, ←/→, Home/End, Ctrl+W/U/K/A/E; ignores key releases |
| `ChoiceState::handle_key` | ↑/↓ (`j`/`k`), PageUp/PageDown, Home/End, Space ticks |
| `FormState::handle_key` | Tab / ↓ and Shift-Tab / ↑ move the focus |
| `DialogState::handle_key` | ←/→ and Tab choose a button; Enter gives `DialogEvent::Pressed(i)`, Esc `Cancelled` |
| `Dialog::handle_mouse` | a left click on a button selects and presses it |

Turn the feature off (`default-features = false`) if you only want the widgets.

## Configuration

| Area | Methods |
|------|---------|
| Content | `title`, `footer`, `message`, `lines`, `hint` (string or styled `Line`), `buttons` (strings or `Button` with its own style), `input`, `form`, `choices`, `progress` |
| Colour | `tone` (`Accent`, `Info`, `Success`, `Warning`, `Error`), `color`, `theme` (`DialogTheme`: one palette for every dialog), `style`, `message_style` |
| Frame | `borders`, `border_type`, `border_style`, `title_style`, `title_alignment`, `show_icon`, `icon`, `padding` |
| Text | `body_alignment`, `hint_style`, `hint_alignment` |
| Buttons | `button_style`, `selected_button_style`, `button_alignment`, `button_gap`, `button_brackets`, `equal_buttons` |
| Size | `size` (presets `DialogSize::Small`, `Medium`, `Large`, `Huge`, `Full`), `width` / `height` (`Size::Auto`, `Fixed`, `Percent`), `min_width`, `max_width`, `min_height`, `max_height`, `scroll` |
| Place | `anchor` (nine positions), `margin`, `offset` |
| Effects | `opaque`, `dim_backdrop`, `shadow`, `shadow_style` |
| Mouse | `button_areas`, `button_at`, `rect_in` |

Also: `wrap_text` (width-aware word wrap), `fit` and `centered` (rectangles for your own popups).

Try it: `cargo run --example gallery` (Tab next dialog, PgDn next size, ←/→ buttons, ↑/↓ lists and form fields, Ctrl+R shows a password, Esc quits).

## Development

```sh
just              # list tasks
just check-all    # the quality gate: fmt, clippy, tests, versions, nu tests
just fuzz-all     # every cargo-fuzz target (nightly)
just audit deny   # supply chain
just update-deps  # cargo update (+ fuzz/) → gate → commit → push
just release 0.2.0       # bump, changelog, tag, push → Release workflow
just release-all 0.2.0   # … to GitHub and Gitea
```

Layout:

```text
src/              the library: dialog, button, state, theme, placement, wrapping
tests/            the public API as a user sees it
examples/         runnable examples (just example <name>)
fuzz/             cargo-fuzz targets (nightly), one per parser/decoder
scripts/          all tooling, Nushell only (justfile recipes run in nu too):
                  version, bump, release, remotes, CI helpers, quality gate —
                  each with tests in scripts/tests/
```

CI runs on GitHub **and** Gitea (a nu test keeps the two in sync): quality gate,
tests on macOS and Windows, MSRV, and three nightlies — lockfile
update + gate + push (GitHub 02:00, Gitea 02:30 UTC), `cargo audit` + `cargo deny`
(03:00), fuzzing every target (04:00). Dependabot keeps the GitHub actions current.
Commits follow [Conventional Commits](https://www.conventionalcommits.org);
`CHANGELOG.md` is generated by [git-cliff](https://git-cliff.org) — don't edit it by hand.

## License

MIT OR Apache-2.0
