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

## Configuration

| Area | Methods |
|------|---------|
| Content | `title`, `footer`, `message`, `lines`, `hint`, `buttons` (strings or `Button` with its own style) |
| Colour | `tone` (`Accent`, `Info`, `Success`, `Warning`, `Error`), `color`, `theme` (`DialogTheme`: one palette for every dialog), `style`, `message_style` |
| Frame | `borders`, `border_type`, `border_style`, `title_style`, `title_alignment`, `show_icon`, `icon`, `padding` |
| Text | `body_alignment`, `hint_style`, `hint_alignment` |
| Buttons | `button_style`, `selected_button_style`, `button_alignment`, `button_gap`, `button_brackets`, `equal_buttons` |
| Size | `size` (presets `DialogSize::Small`, `Medium`, `Large`, `Huge`, `Full`), `width` / `height` (`Size::Auto`, `Fixed`, `Percent`), `min_width`, `max_width`, `min_height`, `max_height`, `scroll` |
| Place | `anchor` (nine positions), `margin`, `offset` |
| Effects | `opaque`, `dim_backdrop`, `shadow`, `shadow_style` |
| Mouse | `button_areas`, `button_at`, `rect_in` |

Also: `wrap_text` (width-aware word wrap), `fit` and `centered` (rectangles for your own popups).

Try it: `cargo run --example gallery` (←/→ buttons, Tab next style, s next size, q quits).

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
