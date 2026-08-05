use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use std::sync::OnceLock;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style as SynStyle, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

use crate::theme;

fn syntax_set() -> &'static SyntaxSet {
    static SET: OnceLock<SyntaxSet> = OnceLock::new();
    SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

fn theme_set() -> &'static ThemeSet {
    static SET: OnceLock<ThemeSet> = OnceLock::new();
    SET.get_or_init(ThemeSet::load_defaults)
}

fn syn_to_ratatui(color: syntect::highlighting::Color) -> Color {
    Color::Rgb(color.r, color.g, color.b)
}

fn highlight_code(code: &str, lang: &str) -> Vec<Line<'static>> {
    let ss = syntax_set();
    let ts = theme_set();
    let syntax = ss
        .find_syntax_by_token(lang)
        .unwrap_or_else(|| ss.find_syntax_plain_text());
    let theme = &ts.themes["base16-ocean.dark"];
    let mut highlighter = HighlightLines::new(syntax, theme);

    let mut lines = Vec::new();
    for line in LinesWithEndings::from(code) {
        let ranges: Vec<(SynStyle, &str)> = highlighter
            .highlight_line(line, ss)
            .unwrap_or_default();
        let mut spans: Vec<Span<'static>> = vec![Span::styled(
            "  ",
            Style::default().bg(theme::CODE_BG),
        )];
        spans.extend(ranges.into_iter().map(|(style, text)| {
            Span::styled(
                text.trim_end_matches('\n').to_string(),
                Style::default()
                    .fg(syn_to_ratatui(style.foreground))
                    .bg(theme::CODE_BG),
            )
        }));
        lines.push(Line::from(spans));
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "  ",
            Style::default().bg(theme::CODE_BG),
        )));
    }
    lines
}

fn code_pill(lang: &str) -> Line<'static> {
    let label = if lang.is_empty() { "code" } else { lang };
    Line::from(vec![
        Span::styled("╭─", Style::default().fg(theme::MUTED)),
        Span::styled(
            format!(" {label} "),
            Style::default()
                .fg(theme::BG)
                .bg(theme::ACCENT_ALT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "─".repeat(6),
            Style::default().fg(theme::MUTED),
        ),
    ])
}

fn code_footer() -> Line<'static> {
    Line::from(Span::styled(
        format!("╰{}", "─".repeat(9)),
        Style::default().fg(theme::MUTED),
    ))
}

/// Renders a markdown message body into styled ratatui `Text`, syntax-highlighting
/// fenced code blocks by their language tag.
pub fn render_markdown(source: &str) -> Text<'static> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = Parser::new_ext(source, options);

    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut current: Vec<Span<'static>> = Vec::new();
    let mut style_stack: Vec<Style> = vec![Style::default()];
    let mut in_code_block = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();
    let mut list_depth: usize = 0;

    macro_rules! flush_line {
        () => {
            lines.push(Line::from(std::mem::take(&mut current)));
        };
    }

    for event in parser {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                in_code_block = true;
                code_buf.clear();
                code_lang = match kind {
                    CodeBlockKind::Fenced(lang) => lang.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                if !current.is_empty() {
                    flush_line!();
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                lines.push(code_pill(&code_lang));
                lines.extend(highlight_code(&code_buf, &code_lang));
                lines.push(code_footer());
            }
            Event::Text(text) => {
                if in_code_block {
                    code_buf.push_str(&text);
                } else {
                    let style = *style_stack.last().unwrap();
                    current.push(Span::styled(text.to_string(), style));
                }
            }
            Event::Code(text) => {
                current.push(Span::styled(
                    format!(" {text} "),
                    Style::default().fg(theme::WARNING).bg(theme::CODE_BG),
                ));
            }
            Event::SoftBreak => {
                current.push(Span::raw(" "));
            }
            Event::HardBreak => {
                flush_line!();
            }
            Event::Start(Tag::Strong) => {
                let s = style_stack.last().unwrap().add_modifier(Modifier::BOLD);
                style_stack.push(s);
            }
            Event::End(TagEnd::Strong) => {
                style_stack.pop();
            }
            Event::Start(Tag::Emphasis) => {
                let s = style_stack.last().unwrap().add_modifier(Modifier::ITALIC);
                style_stack.push(s);
            }
            Event::End(TagEnd::Emphasis) => {
                style_stack.pop();
            }
            Event::Start(Tag::Heading { level, .. }) => {
                if !current.is_empty() {
                    flush_line!();
                }
                let prefix = match level {
                    HeadingLevel::H1 => "# ",
                    HeadingLevel::H2 => "## ",
                    _ => "### ",
                };
                current.push(Span::styled(
                    prefix,
                    Style::default()
                        .fg(theme::HEADING)
                        .add_modifier(Modifier::BOLD),
                ));
                style_stack.push(
                    Style::default()
                        .fg(theme::HEADING)
                        .add_modifier(Modifier::BOLD),
                );
            }
            Event::End(TagEnd::Heading(_)) => {
                style_stack.pop();
                flush_line!();
            }
            Event::Start(Tag::Item) => {
                if !current.is_empty() {
                    flush_line!();
                }
                current.push(Span::raw("  ".repeat(list_depth.saturating_sub(1))));
                current.push(Span::styled("• ", Style::default().fg(theme::ACCENT_ALT)));
            }
            Event::End(TagEnd::Item) => {
                flush_line!();
            }
            Event::Start(Tag::List(_)) => {
                list_depth += 1;
            }
            Event::End(TagEnd::List(_)) => {
                list_depth = list_depth.saturating_sub(1);
            }
            Event::Start(Tag::Paragraph) => {}
            Event::End(TagEnd::Paragraph) => {
                flush_line!();
            }
            Event::Start(Tag::BlockQuote(_)) => {
                current.push(Span::styled("┃ ", Style::default().fg(theme::MUTED)));
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                flush_line!();
            }
            _ => {}
        }
    }
    if !current.is_empty() {
        flush_line!();
    }

    Text::from(lines)
}
