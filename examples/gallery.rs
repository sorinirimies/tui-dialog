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

/// A stand-in app behind the dialog: a file list and a status bar.
fn backdrop(frame: &mut Frame) {
    use ratatui::layout::{Constraint, Layout};
    use ratatui::widgets::{Block, List, ListItem};
    let area = frame.area();
    let [main, bar] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);
    let files = [
        ("▸ src/", "dir"),
        ("  dialog.rs", "24 KB"),
        ("  state.rs", "3 KB"),
        ("  theme.rs", "5 KB"),
        ("  wrap.rs", "4 KB"),
        ("▸ examples/", "dir"),
        ("▸ tests/", "dir"),
        ("  Cargo.toml", "1 KB"),
        ("  README.md", "6 KB"),
        ("  report.pdf", "812 KB"),
        ("  notes.txt", "2 KB"),
        ("  todo.md", "1 KB"),
    ];
    let w = usize::from(main.width.saturating_sub(4));
    let items = files.iter().map(|(n, sz)| {
        let pad = w.saturating_sub(n.chars().count() + sz.len());
        ListItem::new(format!("{n}{}{sz}", " ".repeat(pad)))
    });
    frame.render_widget(
        List::new(items).style(Style::new().fg(Color::Gray)).block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(Color::DarkGray))
                .title(" my-project "),
        ),
        main,
    );
    frame.render_widget(
        Paragraph::new(" Tab style · s size · ←/→ button · q quit")
            .style(Style::new().fg(Color::Black).bg(Color::Gray)),
        bar,
    );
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
    backdrop(frame);
    let mut d = dialog(style);
    if let Some(i) = size {
        d = d.size(SIZES[i]).anchor(Anchor::Center).message(format!(
            "Size {:?}: width and height from one preset.",
            SIZES[i]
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
