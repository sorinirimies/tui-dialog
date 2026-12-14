//! A tour of the dialogs: `cargo run --example gallery`
//!
//! Tab / Shift-Tab: next / previous dialog · PgDn: next size preset · Esc: quit.
//! Inside a dialog: ←/→ pick a button, ↑/↓ move in a list, Space ticks a row,
//! and type into the text fields (there ↑/↓ pick the button).

use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, List, ListItem, Padding, Paragraph},
};
use tui_dialogs::{
    Anchor, Button, ChoiceState, Dialog, DialogSize, DialogState, DialogTheme, InputState, Size,
    Tone,
};

const NAMES: [&str; 15] = [
    "Confirm",
    "Saved",
    "Error",
    "Themed",
    "Toast",
    "Untitled",
    "Rename",
    "Password",
    "Open with",
    "Select files",
    "Progress",
    "Busy",
    "Danger",
    "Yes/No/Cancel",
    "Info",
];
const SIZES: [DialogSize; 5] = [
    DialogSize::Small,
    DialogSize::Medium,
    DialogSize::Large,
    DialogSize::Huge,
    DialogSize::Full,
];
const FILES: [&str; 9] = [
    "report.pdf",
    "notes.txt",
    "todo.md",
    "Cargo.toml",
    "README.md",
    "photo.png",
    "backup.zip",
    "draft.docx",
    "data.csv",
];

struct App {
    style: usize,
    size: Option<usize>,
    buttons: DialogState,
    name: InputState,
    secret: InputState,
    open_with: ChoiceState,
    files: ChoiceState,
    tick: usize,
}

impl App {
    fn new() -> Self {
        Self {
            style: 0,
            size: None,
            buttons: DialogState::new(0),
            name: InputState::with_text("report.pdf"),
            secret: InputState::new(),
            open_with: ChoiceState::new(4),
            files: ChoiceState::new(FILES.len()),
            tick: 0,
        }
    }

    fn goto(&mut self, style: usize) {
        self.style = style % NAMES.len();
        self.size = None;
        self.buttons = DialogState::new(0);
    }

    fn typing(&self) -> bool {
        matches!(self.style, 6 | 7)
    }

    fn input(&mut self) -> &mut InputState {
        if self.style == 6 {
            &mut self.name
        } else {
            &mut self.secret
        }
    }

    fn list(&mut self) -> Option<&mut ChoiceState> {
        match self.style {
            8 => Some(&mut self.open_with),
            9 => Some(&mut self.files),
            _ => None,
        }
    }

    fn dialog(&self) -> Dialog<'_> {
        let d = match self.style {
            0 => Dialog::confirm(
                "Delete file",
                "report.pdf will be removed for good.\nContinue?",
            )
            .hint("←/→ choose · Enter confirm"),
            1 => Dialog::success("Saved", "Your changes were written to disk.")
                .border_type(BorderType::Rounded)
                .title_alignment(Alignment::Center)
                .body_alignment(Alignment::Center)
                .width(Size::Auto)
                .min_width(34),
            2 => Dialog::error(
                "Connection lost",
                "The server did not answer after three tries. Check the network and retry.",
            )
            .border_type(BorderType::Double)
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
            4 => Dialog::toast(Tone::Info, "Build finished in 12 s."),
            5 => Dialog::untitled()
                .message("No title, dimmed backdrop, anchored at the bottom.")
                .buttons(["Got it"])
                .dim_backdrop(true)
                .anchor(Anchor::Bottom)
                .margin(2)
                .button_brackets(" ", " "),
            6 => Dialog::prompt("Rename file", "New name:", &self.name)
                .hint("type · ←/→ cursor · ↑/↓ button"),
            7 => Dialog::password("Authentication", "Password:", &self.secret)
                .message("Enter your password to continue.")
                .hint("the text is never shown"),
            8 => Dialog::choose(
                "Open with",
                ["Editor", "Viewer", "Terminal", "File manager"],
                &self.open_with,
            )
            .hint("↑/↓ choose · Enter open"),
            9 => Dialog::choose_many("Select files", FILES, &self.files)
                .message("Which files should be archived?")
                .hint("Space ticks · ↑/↓ move"),
            10 => Dialog::progress_bar("Copying", (self.tick % 50) as f64 / 49.0)
                .message("Copying 24 files to backup/"),
            11 => Dialog::busy("Working", self.tick).message("Indexing the project…"),
            12 => {
                Dialog::danger("Delete permanently", "This cannot be undone.").hint("Esc cancels")
            }
            13 => Dialog::yes_no_cancel("Unsaved changes", "Save before closing?"),
            _ => Dialog::info("About", "tui-dialogs: dialogs for Ratatui."),
        };
        match self.size {
            Some(i) => d.size(SIZES[i]).anchor(Anchor::Center),
            None => d,
        }
    }
}

/// A stand-in app behind the dialog: a file list and a status bar.
fn backdrop(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let [main, bar] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);
    let files = [
        ("▸ src/", "dir"),
        ("  dialog.rs", "24 KB"),
        ("  field.rs", "14 KB"),
        ("  state.rs", "3 KB"),
        ("  theme.rs", "5 KB"),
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
            Block::new()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(Color::DarkGray))
                .padding(Padding::ZERO)
                .title(" my-project "),
        ),
        main,
    );
    let size = app
        .size
        .map_or(String::new(), |i| format!(" · {:?}", SIZES[i]));
    frame.render_widget(
        Paragraph::new(format!(
            " Tab: next · PgDn: size · Esc: quit   [{}/{}] {}{size}",
            app.style + 1,
            NAMES.len(),
            NAMES[app.style]
        ))
        .style(Style::new().fg(Color::Black).bg(Color::Gray)),
        bar,
    );
}

fn draw(frame: &mut Frame, app: &mut App) {
    backdrop(frame, app);
    let dialog = app.dialog();
    let mut state = app.buttons;
    frame.render_stateful_widget(dialog, frame.area(), &mut state);
    app.buttons = state;
}

/// Returns `false` to quit.
fn key(app: &mut App, code: KeyCode, mods: KeyModifiers) -> bool {
    let typing = app.typing();
    match code {
        KeyCode::Esc => return false,
        KeyCode::Char('c') if mods.contains(KeyModifiers::CONTROL) => return false,
        KeyCode::Char('q') if !typing => return false,
        KeyCode::Tab => app.goto(app.style + 1),
        KeyCode::BackTab => app.goto(app.style + NAMES.len() - 1),
        KeyCode::PageDown => app.size = Some(app.size.map_or(0, |i| (i + 1) % SIZES.len())),
        KeyCode::PageUp => app.size = None,
        KeyCode::Char(' ') if app.list().is_some() => {
            if let Some(l) = app.list() {
                l.toggle();
            }
        }
        KeyCode::Char(c) if typing => app.input().insert(c),
        KeyCode::Backspace if typing => app.input().backspace(),
        KeyCode::Delete if typing => app.input().delete(),
        KeyCode::Home if typing => app.input().home(),
        KeyCode::End if typing => app.input().end(),
        KeyCode::Left if typing => app.input().left(),
        KeyCode::Right if typing => app.input().right(),
        KeyCode::Down if typing => app.buttons.next(),
        KeyCode::Up if typing => app.buttons.prev(),
        KeyCode::Down if app.list().is_some() => {
            if let Some(l) = app.list() {
                l.next();
            }
        }
        KeyCode::Up if app.list().is_some() => {
            if let Some(l) = app.list() {
                l.prev();
            }
        }
        KeyCode::Right | KeyCode::Char('l') => app.buttons.next(),
        KeyCode::Left | KeyCode::Char('h') => app.buttons.prev(),
        _ => {}
    }
    true
}

fn main() -> Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal: &mut DefaultTerminal| {
        let mut app = App::new();
        loop {
            terminal.draw(|f| draw(f, &mut app))?;
            if !event::poll(Duration::from_millis(100))? {
                app.tick += 1;
                continue;
            }
            if let Event::Key(k) = event::read()?
                && k.kind == KeyEventKind::Press
                && !key(&mut app, k.code, k.modifiers)
            {
                return Ok(());
            }
        }
    })
}
