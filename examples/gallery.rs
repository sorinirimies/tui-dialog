//! A tour of the dialog's styling: `cargo run --example gallery`
//! (←/→ or h/l: button, Tab: next style, s: next size, q/Esc: quit).

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::Alignment,
    style::{Color, Style},
    text::Line,
    widgets::{BorderType, Borders, Paragraph},
};
use tui_dialogs::{Anchor, Button, Dialog, DialogSize, DialogState, DialogTheme, Size, Tone};

const STYLES: usize = 6;

fn dialog(style: usize) -> Dialog<'static> {
    match style {
        0 => Dialog::new("Delete file")
            .tone(Tone::Warning)
            .show_icon(true)
            .message("report.pdf will be removed for good.\nContinue?")
            .buttons(["Delete", "Cancel"])
            .hint("←/→ choose · Enter confirm"),
        1 => Dialog::new("Saved")
            .tone(Tone::Success)
            .show_icon(true)
            .border_type(BorderType::Rounded)
            .title_alignment(Alignment::Center)
            .body_alignment(Alignment::Center)
            .message("Your changes were written to disk.")
            .buttons(["OK"])
            .width(Size::Auto)
            .min_width(34),
        2 => Dialog::new("Connection lost")
            .tone(Tone::Error)
            .show_icon(true)
            .border_type(BorderType::Double)
            .message("The server did not answer after three tries. Check the network and retry.")
            .buttons([
                Button::new("Retry").selected_style(Style::new().fg(Color::Green)),
                Button::new("Quit").style(Style::new().fg(Color::Red)),
            ])
            .equal_buttons(true)
            .button_alignment(Alignment::Right)
            .width(Size::Percent(50)),
        3 => Dialog::new("Themed")
            .theme(
                DialogTheme::default()
                    .accent(Color::Rgb(189, 147, 249))
                    .background(Color::Rgb(40, 42, 54))
                    .foreground(Color::Rgb(248, 248, 242))
                    .muted(Color::Rgb(98, 114, 164)),
            )
            .border_type(BorderType::Thick)
            .message("One palette, every dialog.")
            .lines([Line::from("• accent, tones, muted, fg, bg")])
            .buttons(["Nice", "Meh"])
            .button_brackets("‹ ", " ›")
            .shadow(true)
            .hint("shadow + theme"),
        4 => Dialog::new("Toast")
            .tone(Tone::Info)
            .borders(Borders::LEFT)
            .padding(ratatui::widgets::Padding::new(2, 2, 0, 0))
            .message("Build finished in 12 s.")
            .width(Size::Auto)
            .anchor(Anchor::TopRight)
            .margin(1),
        _ => Dialog::untitled()
            .message("No title, dimmed backdrop, anchored at the bottom.")
            .buttons(["Got it"])
            .dim_backdrop(true)
            .anchor(Anchor::Bottom)
            .margin(2)
            .button_brackets(" ", " "),
    }
}

const SIZES: [DialogSize; 5] = [
    DialogSize::Small,
    DialogSize::Medium,
    DialogSize::Large,
    DialogSize::Huge,
    DialogSize::Full,
];

fn draw(frame: &mut Frame, style: usize, size: Option<usize>, state: &mut DialogState) {
    let area = frame.area();
    frame.render_widget(
        Paragraph::new("Tab: next style · ←/→: button · q: quit\n\nbackground text ".repeat(40)),
        area,
    );
    let mut d = dialog(style);
    if let Some(i) = size {
        d = d.size(SIZES[i]).anchor(Anchor::Center).message(format!(
            "Size {:?}: {}\n\nPress s for the next size.",
            SIZES[i],
            "The preset sets width and height; call width() or height() after it to adjust. "
                .repeat(3)
        ));
    }
    frame.render_stateful_widget(d, area, state);
}

fn main() -> Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal: &mut DefaultTerminal| {
        let (mut style, mut size, mut state) = (0, None::<usize>, DialogState::new(0));
        loop {
            terminal.draw(|f| draw(f, style, size, &mut state))?;
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Char('s') => size = Some(size.map_or(0, |i| (i + 1) % SIZES.len())),
                KeyCode::Tab => {
                    size = None;
                    style = (style + 1) % STYLES;
                    state = DialogState::new(0);
                }
                KeyCode::Right | KeyCode::Char('l') => state.next(),
                KeyCode::Left | KeyCode::Char('h') => state.prev(),
                _ => {}
            }
        }
    })
}
