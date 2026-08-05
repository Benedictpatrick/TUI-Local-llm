use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, BorderType, Borders};

pub const BG: Color = Color::Rgb(17, 19, 27);
pub const SURFACE: Color = Color::Rgb(24, 27, 38);
pub const ACCENT: Color = Color::Rgb(122, 162, 247);
pub const ACCENT_ALT: Color = Color::Rgb(187, 154, 247);
pub const SUCCESS: Color = Color::Rgb(158, 206, 106);
pub const WARNING: Color = Color::Rgb(224, 175, 104);
pub const ERROR: Color = Color::Rgb(247, 118, 142);
pub const MUTED: Color = Color::Rgb(86, 95, 137);
pub const TEXT: Color = Color::Rgb(192, 202, 245);
pub const HEADING: Color = Color::Rgb(125, 207, 255);

pub const USER_BUBBLE_BG: Color = Color::Rgb(26, 36, 30);
pub const USER_BUBBLE_FG: Color = Color::Rgb(158, 206, 106);
pub const ASSISTANT_BUBBLE_BG: Color = Color::Rgb(24, 28, 42);
pub const ASSISTANT_BUBBLE_FG: Color = Color::Rgb(122, 162, 247);
pub const SYSTEM_BUBBLE_BG: Color = Color::Rgb(38, 33, 22);
pub const SYSTEM_BUBBLE_FG: Color = Color::Rgb(224, 175, 104);
pub const CODE_BG: Color = Color::Rgb(15, 17, 26);

pub const ICON_USER: &str = "◆";
pub const ICON_ASSISTANT: &str = "✦";
pub const ICON_SYSTEM: &str = "▪";

const SPINNER_FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

pub fn spinner_frame(tick: usize) -> char {
    SPINNER_FRAMES[tick % SPINNER_FRAMES.len()]
}

pub fn panel(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(MUTED))
        .title_style(Style::default().fg(HEADING).add_modifier(Modifier::BOLD))
        .title(format!(" {title} "))
}

pub fn panel_active(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(ACCENT))
        .title_style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD))
        .title(format!(" {title} "))
}

pub fn selected() -> Style {
    Style::default()
        .fg(BG)
        .bg(ACCENT)
        .add_modifier(Modifier::BOLD)
}

pub fn footer_hint() -> Style {
    Style::default().fg(MUTED)
}

pub fn key_hint() -> Style {
    Style::default().fg(ACCENT_ALT).add_modifier(Modifier::BOLD)
}
