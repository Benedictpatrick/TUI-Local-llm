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
