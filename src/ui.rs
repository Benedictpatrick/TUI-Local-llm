use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

use crate::app::{App, Screen};
use crate::markdown::render_markdown;
use crate::ollama::Role;

pub fn draw(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::ModelPicker => draw_model_picker(frame, app),
        Screen::SessionPicker => draw_session_picker(frame, app),
        Screen::Chat => draw_chat(frame, app),
    }
}

fn draw_model_picker(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    let title = Paragraph::new("ollie — local Ollama TUI chat")
        .style(Style::default().add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(title, chunks[0]);

    if let Some(err) = &app.startup_error {
        let msg = Paragraph::new(vec![
            Line::from(Span::styled(
                "Could not connect to Ollama",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(err.as_str()),
            Line::from(""),
            Line::from("Press 'r' to retry, or 'q' to quit."),
        ])
        .wrap(Wrap { trim: true })
        .block(Block::default().borders(Borders::ALL).title("Error"));
        frame.render_widget(msg, chunks[1]);
    } else if app.models.is_empty() {
        let msg = Paragraph::new(
            "No models installed. Run `ollama pull llama3.2` (or any model) then press 'r' to retry.",
        )
        .wrap(Wrap { trim: true })
        .block(Block::default().borders(Borders::ALL).title("No models"));
        frame.render_widget(msg, chunks[1]);
    } else {
        let items: Vec<ListItem> = app
            .models
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let style = if i == app.model_cursor {
                    Style::default().fg(Color::Black).bg(Color::Cyan)
                } else {
                    Style::default()
                };
                let size_mb = m.size / 1_000_000;
                ListItem::new(format!("{}  ({} MB)", m.name, size_mb)).style(style)
            })
            .collect();
        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title("Select a model (↑/↓, Enter)"),
        );
        frame.render_widget(list, chunks[1]);
    }

    let footer = Paragraph::new("h: history   Enter: select   r: refresh   q: quit")
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[2]);
}

fn draw_session_picker(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    let title = Paragraph::new("Session history")
        .style(Style::default().add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(title, chunks[0]);

    if app.sessions.is_empty() {
        let msg = Paragraph::new("No saved sessions yet.")
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(msg, chunks[1]);
    } else {
        let items: Vec<ListItem> = app
            .sessions
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let style = if i == app.session_cursor {
                    Style::default().fg(Color::Black).bg(Color::Cyan)
                } else {
                    Style::default()
                };
                ListItem::new(format!("{}  [{}]  {}", s.title, s.model, s.updated_at)).style(style)
            })
            .collect();
        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title("↑/↓, Enter to resume"),
        );
        frame.render_widget(list, chunks[1]);
    }

    let footer = Paragraph::new("Esc: back   n: new chat   q: quit")
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[2]);
}

fn draw_chat(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    let (status, status_color) = if app.streaming {
        (
            "waiting for response... (Esc to cancel)".to_string(),
            Color::Yellow,
        )
    } else {
        (
            app.status
                .clone()
                .unwrap_or_else(|| "Ctrl+H: history   Esc: quit".to_string()),
            Color::Reset,
        )
    };
    let header = Paragraph::new(Line::from(vec![
        Span::raw(format!("model: {}   |   ", app.current_model)),
        Span::styled(status, Style::default().fg(status_color).add_modifier(Modifier::BOLD)),
    ]))
    .block(Block::default().borders(Borders::ALL).title("ollie"));
    frame.render_widget(header, chunks[0]);

    let mut lines: Vec<Line> = Vec::new();
    for msg in &app.messages {
        let (label, color) = match msg.role {
            Role::User => ("you", Color::Green),
            Role::Assistant => ("assistant", Color::Cyan),
            Role::System => ("system", Color::Yellow),
        };
        lines.push(Line::from(Span::styled(
            format!("── {label} ──"),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        )));
        lines.extend(render_markdown(&msg.content).lines);
        lines.push(Line::from(""));
    }
    if app.streaming || !app.stream_buf.is_empty() {
        lines.push(Line::from(Span::styled(
            "── assistant ──",
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )));
        lines.extend(render_markdown(&app.stream_buf).lines);
        if app.streaming {
            lines.push(Line::from(Span::styled(
                "▋",
                Style::default().fg(Color::Cyan),
            )));
        }
    }

    let total_lines = lines.len() as u16;
    let viewport_h = chunks[1].height.saturating_sub(2);
    let max_scroll = total_lines.saturating_sub(viewport_h);
    let scroll = max_scroll; // auto-scroll to bottom

    let chat = Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0))
        .block(Block::default().borders(Borders::ALL).title("chat"));
    frame.render_widget(chat, chunks[1]);

    let input_title = if app.streaming {
        "thinking..."
    } else {
        "message (Enter to send)"
    };
    let input = Paragraph::new(app.input.as_str())
        .block(Block::default().borders(Borders::ALL).title(input_title));
    frame.render_widget(input, chunks[2]);

    if !app.streaming {
        let cursor_x = chunks[2].x + 1 + app.input.len() as u16;
        let cursor_y = chunks[2].y + 1;
        frame.set_cursor_position((cursor_x.min(chunks[2].x + chunks[2].width.saturating_sub(2)), cursor_y));
    }
}

#[allow(dead_code)]
fn clamp_rect(r: Rect) -> Rect {
    r
}
