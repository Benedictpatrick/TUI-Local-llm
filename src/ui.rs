use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Clear, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::app::{App, Screen, SLASH_COMMANDS};
use crate::markdown::render_markdown;
use crate::ollama::Role;
use crate::theme;

/// Renders one chat turn as a background-tinted "bubble": a role header
/// followed by its (already markdown-rendered) content lines padded out
/// to `inner_width` so the tint reads as a full-width card.
fn push_bubble(
    lines: &mut Vec<Line<'static>>,
    role: Role,
    content: &str,
    inner_width: usize,
    thinking: Option<(&'static str, &'static str, Color)>,
) {
    let (icon, label, fg, bg) = match role {
        Role::User => (
            theme::ICON_USER,
            "you",
            theme::USER_BUBBLE_FG,
            theme::USER_BUBBLE_BG,
        ),
        Role::Assistant => (
            theme::ICON_ASSISTANT,
            "assistant",
            theme::ASSISTANT_BUBBLE_FG,
            theme::ASSISTANT_BUBBLE_BG,
        ),
        Role::System => (
            theme::ICON_SYSTEM,
            "system",
            theme::SYSTEM_BUBBLE_FG,
            theme::SYSTEM_BUBBLE_BG,
        ),
    };

    lines.push(Line::from(vec![
        Span::styled(
            format!("╭ {icon} "),
            Style::default().fg(fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            label.to_string(),
            Style::default().fg(fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" ─", Style::default().fg(fg)),
    ]));

    if content.is_empty() {
        if let Some((glyph, verb, pulse)) = thinking {
            lines.push(tint_line(
                Line::from(vec![
                    Span::styled(
                        glyph,
                        Style::default().fg(pulse).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!(" {verb}…"),
                        Style::default().fg(pulse).add_modifier(Modifier::BOLD),
                    ),
                ]),
                bg,
                inner_width,
            ));
        }
    } else {
        for line in render_markdown(content).lines {
            lines.push(tint_line(line, bg, inner_width));
        }
        if let Some((glyph, _, pulse)) = thinking {
            lines.push(tint_line(
                Line::from(Span::styled(glyph, Style::default().fg(pulse))),
                bg,
                inner_width,
            ));
        }
    }
    lines.push(Line::from(""));
}

fn tint_line(line: Line<'static>, bg: Color, inner_width: usize) -> Line<'static> {
    let mut width = 0usize;
    let mut spans: Vec<Span<'static>> = Vec::with_capacity(line.spans.len() + 1);
    spans.push(Span::styled(" ", Style::default().bg(bg)));
    for span in line.spans {
        width += UnicodeWidthStr::width(span.content.as_ref());
        let style = if span.style.bg.is_none() {
            span.style.bg(bg)
        } else {
            span.style
        };
        spans.push(Span::styled(span.content, style));
    }
    let pad = inner_width.saturating_sub(width + 1);
    if pad > 0 {
        spans.push(Span::styled(" ".repeat(pad), Style::default().bg(bg)));
    }
    Line::from(spans)
}

pub fn draw(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::ModelPicker => draw_model_picker(frame, app),
        Screen::SessionPicker => draw_session_picker(frame, app),
        Screen::Chat => draw_chat(frame, app),
    }
}

fn footer_line(hints: &[(&str, &str)]) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, (key, desc)) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("   ", theme::footer_hint()));
        }
        spans.push(Span::styled(key.to_string(), theme::key_hint()));
        spans.push(Span::styled(format!(" {desc}"), theme::footer_hint()));
    }
    Line::from(spans)
}

fn draw_model_picker(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    let title_text = match app.model_picker_mode {
        crate::app::ModelPickerMode::NewSession => "ollie — local Ollama TUI chat".to_string(),
        crate::app::ModelPickerMode::SwitchModel => {
            format!("Switch model (currently: {})", app.current_model)
        }
    };
    let title = Paragraph::new(Span::styled(
        title_text,
        Style::default()
            .add_modifier(Modifier::BOLD)
            .fg(theme::HEADING),
    ))
    .block(theme::panel_active(""));
    frame.render_widget(title, chunks[0]);

    let search_label = if app.model_filter.is_empty() {
        "type to search models".to_string()
    } else {
        app.model_filter.clone()
    };
    let search = Paragraph::new(Span::styled(search_label, Style::default().fg(theme::TEXT)))
        .block(theme::panel("search"));
    frame.render_widget(search, chunks[1]);

    if let Some(err) = &app.startup_error {
        let msg = Paragraph::new(vec![
            Line::from(Span::styled(
                "Could not connect to Ollama",
                Style::default()
                    .fg(theme::ERROR)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(err.as_str(), Style::default().fg(theme::TEXT))),
            Line::from(""),
            Line::from(Span::styled(
                "Press 'r' to retry, or 'q' to quit.",
                Style::default().fg(theme::MUTED),
            )),
        ])
        .wrap(Wrap { trim: true })
        .block(theme::panel("error"));
        frame.render_widget(msg, chunks[2]);
    } else if app.models.is_empty() {
        let msg = Paragraph::new(Span::styled(
            "No models installed. Run `ollama pull llama3.2` (or any model) then press 'r' to retry.",
            Style::default().fg(theme::TEXT),
        ))
        .wrap(Wrap { trim: true })
        .block(theme::panel("no models"));
        frame.render_widget(msg, chunks[2]);
    } else {
        let indices = app.filtered_model_indices();
        if indices.is_empty() {
            let msg = Paragraph::new(Span::styled(
                "No models match your search.",
                Style::default().fg(theme::MUTED),
            ))
            .block(theme::panel("select a model"));
            frame.render_widget(msg, chunks[2]);
        } else {
            let items: Vec<ListItem> = indices
                .iter()
                .enumerate()
                .map(|(row, &i)| {
                    let m = &app.models[i];
                    let size_mb = m.size / 1_000_000;
                    let style = if row == app.model_cursor {
                        theme::selected()
                    } else {
                        Style::default().fg(theme::TEXT)
                    };
                    ListItem::new(format!("  {}   ({} MB)", m.name, size_mb)).style(style)
                })
                .collect();
            let list = List::new(items).block(theme::panel_active("select a model  ↑/↓ · Enter"));
            frame.render_widget(list, chunks[2]);
        }
    }

    let footer = Paragraph::new(footer_line(&[
        ("type", "search"),
        ("enter", "select"),
        ("f2", "history"),
        ("ctrl+r", "refresh"),
        ("esc", "clear/quit"),
    ]))
    .block(theme::panel(""));
    frame.render_widget(footer, chunks[3]);
}

fn draw_session_picker(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    let title = Paragraph::new(Span::styled(
        "Session history",
        Style::default()
            .add_modifier(Modifier::BOLD)
            .fg(theme::HEADING),
    ))
    .block(theme::panel_active(""));
    frame.render_widget(title, chunks[0]);

    if app.sessions.is_empty() {
        let msg = Paragraph::new(Span::styled(
            "No saved sessions yet.",
            Style::default().fg(theme::MUTED),
        ))
        .block(theme::panel(""));
        frame.render_widget(msg, chunks[1]);
    } else {
        let items: Vec<ListItem> = app
            .sessions
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let selected = i == app.session_cursor;
                let style = if selected {
                    theme::selected()
                } else {
                    Style::default().fg(theme::TEXT)
                };
                let label = if selected {
                    if let Some(buf) = &app.session_rename_buf {
                        format!("  {buf}▏  [{}]  {}", s.model, s.updated_at)
                    } else {
                        format!("  {}  [{}]  {}", s.title, s.model, s.updated_at)
                    }
                } else {
                    format!("  {}  [{}]  {}", s.title, s.model, s.updated_at)
                };
                ListItem::new(label).style(style)
            })
            .collect();
        let list = List::new(items).block(theme::panel_active("↑/↓ · Enter to resume"));
        frame.render_widget(list, chunks[1]);
    }

    let footer = if app.session_rename_buf.is_some() {
        Paragraph::new(footer_line(&[("enter", "save"), ("esc", "cancel")]))
    } else {
        Paragraph::new(footer_line(&[
            ("enter", "resume"),
            ("r", "rename"),
            ("d", "delete"),
            ("n", "new chat"),
            ("esc", "back"),
        ]))
    }
    .block(theme::panel(""));
    frame.render_widget(footer, chunks[2]);
}

fn draw_chat(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let input_height = (app.input_str().lines().count().max(1) as u16 + 2).min(8);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(input_height),
        ])
        .split(area);

    let header_tail = if app.streaming {
        vec![
            Span::styled(
                theme::spinner_frame(app.spinner_tick).to_string(),
                Style::default()
                    .fg(theme::WARNING)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" generating… ", Style::default().fg(theme::WARNING)),
            Span::styled("(Esc to cancel)", theme::footer_hint()),
        ]
    } else {
        vec![Span::styled(
            app.status
                .clone()
                .unwrap_or_else(|| "F2: history   Esc: quit".to_string()),
            Style::default()
                .fg(theme::MUTED)
                .add_modifier(Modifier::BOLD),
        )]
    };
    let mut header_spans = vec![
        Span::styled(
            format!("model: {}", app.current_model),
            Style::default().fg(theme::TEXT),
        ),
        Span::styled("   |   ", theme::footer_hint()),
    ];
    header_spans.extend(header_tail);
    let header = Paragraph::new(Line::from(header_spans)).block(theme::panel_active("ollie"));
    frame.render_widget(header, chunks[0]);

    let inner_width = chunks[1].width.saturating_sub(2) as usize;

    let mut lines: Vec<Line> = Vec::new();
    for msg in &app.messages {
        push_bubble(
            &mut lines,
            msg.role.clone(),
            &msg.content,
            inner_width,
            None,
        );
    }
    if app.streaming || !app.stream_buf.is_empty() {
        let thinking = app.streaming.then(|| {
            (
                theme::thinking_glyph(app.spinner_tick),
                app.thinking_verb,
                theme::thinking_pulse(app.spinner_tick),
            )
        });
        push_bubble(
            &mut lines,
            Role::Assistant,
            &app.stream_buf,
            inner_width,
            thinking,
        );
    }

    let total_lines = lines.len() as u16;
    let viewport_h = chunks[1].height.saturating_sub(2);
    let max_scroll = total_lines.saturating_sub(viewport_h);
    let scroll = if app.chat_auto_scroll {
        max_scroll
    } else {
        max_scroll.saturating_sub(app.chat_scroll.min(max_scroll))
    };

    let chat_title = if app.chat_auto_scroll {
        "chat".to_string()
    } else {
        "chat  (scrolled up — PgDn to jump to bottom)".to_string()
    };
    let chat = Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0))
        .block(theme::panel(&chat_title));
    frame.render_widget(chat, chunks[1]);

    let input_title = if app.streaming {
        "thinking..."
    } else {
        "message  ·  Enter to send  ·  Alt+Enter for newline"
    };
    let input_text = app.input_str();
    let input = Paragraph::new(Text::from(
        input_text
            .split('\n')
            .map(|l| {
                Line::from(Span::styled(
                    l.to_string(),
                    Style::default().fg(theme::TEXT),
                ))
            })
            .collect::<Vec<_>>(),
    ))
    .wrap(Wrap { trim: false })
    .block(theme::panel_active(input_title));
    frame.render_widget(input, chunks[2]);

    if !app.streaming {
        // Locate cursor row/col within the (possibly multi-line) input text.
        let mut row = 0u16;
        let mut col = 0u16;
        for (i, ch) in app.input.iter().enumerate() {
            if i == app.input_cursor {
                break;
            }
            if *ch == '\n' {
                row += 1;
                col = 0;
            } else {
                col += 1;
            }
        }
        let cursor_x = (chunks[2].x + 1 + col).min(chunks[2].x + chunks[2].width.saturating_sub(2));
        let cursor_y =
            (chunks[2].y + 1 + row).min(chunks[2].y + chunks[2].height.saturating_sub(2));
        frame.set_cursor_position((cursor_x, cursor_y));
    }

    draw_slash_menu(frame, app, chunks[2]);
}

/// Floating autocomplete popup for `/` commands, anchored just above the input box.
fn draw_slash_menu(frame: &mut Frame, app: &App, input_area: Rect) {
    let matches = app.slash_matches();
    if matches.is_empty() {
        return;
    }

    let popup_height = matches.len() as u16 + 2;
    let popup_width = 56u16.min(input_area.width);
    let popup_y = input_area.y.saturating_sub(popup_height);
    let popup = Rect {
        x: input_area.x,
        y: popup_y,
        width: popup_width,
        height: popup_height,
    };

    let items: Vec<ListItem> = matches
        .iter()
        .enumerate()
        .map(|(row, &idx)| {
            let (name, desc) = SLASH_COMMANDS[idx];
            let style = if row == app.slash_cursor {
                theme::selected()
            } else {
                Style::default().fg(theme::TEXT)
            };
            ListItem::new(format!(" {name:<8} {desc}")).style(style)
        })
        .collect();
    let list = List::new(items).block(theme::panel_active("commands  ↑/↓ · Tab · Enter"));

    frame.render_widget(Clear, popup);
    frame.render_widget(list, popup);
}
