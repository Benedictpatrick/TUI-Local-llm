use std::io;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use ollie::app::{App, Screen};
use ollie::ollama::OllamaClient;
use ollie::storage::Storage;
use ollie::ui;

const TICK_RATE: Duration = Duration::from_millis(50);

#[tokio::main]
async fn main() -> Result<()> {
    let storage = Storage::open_default()?;
    let client = OllamaClient::new();
    let mut app = App::new(client, storage);
    app.refresh_models().await;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run(&mut terminal, &mut app).await;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

enum Action {
    None,
    RefreshModels,
}

async fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> Result<()> {
    loop {
        app.poll_stream();
        terminal.draw(|f| ui::draw(f, app))?;

        if event::poll(TICK_RATE)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match handle_key(app, key.code, key.modifiers) {
                        Action::RefreshModels => {
                            app.startup_error = None;
                            app.refresh_models().await;
                        }
                        Action::None => {}
                    }
                }
            }
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> Action {
    match app.screen {
        Screen::ModelPicker => match code {
            KeyCode::Char('q') => {
                app.should_quit = true;
                Action::None
            }
            KeyCode::Char('r') => Action::RefreshModels,
            KeyCode::Char('h') => {
                app.refresh_sessions();
                app.screen = Screen::SessionPicker;
                Action::None
            }
            KeyCode::Up => {
                if app.model_cursor > 0 {
                    app.model_cursor -= 1;
                }
                Action::None
            }
            KeyCode::Down => {
                if app.model_cursor + 1 < app.models.len() {
                    app.model_cursor += 1;
                }
                Action::None
            }
            KeyCode::Enter => {
                if let Some(model) = app.models.get(app.model_cursor).cloned() {
                    app.start_new_session(model.name);
                }
                Action::None
            }
            _ => Action::None,
        },
        Screen::SessionPicker => {
            match code {
                KeyCode::Char('q') => app.should_quit = true,
                KeyCode::Esc => app.screen = Screen::ModelPicker,
                KeyCode::Char('n') => app.screen = Screen::ModelPicker,
                KeyCode::Up => {
                    if app.session_cursor > 0 {
                        app.session_cursor -= 1;
                    }
                }
                KeyCode::Down => {
                    if app.session_cursor + 1 < app.sessions.len() {
                        app.session_cursor += 1;
                    }
                }
                KeyCode::Enter => {
                    if let Some(summary) = app.sessions.get(app.session_cursor).cloned() {
                        app.resume_session(&summary);
                    }
                }
                _ => {}
            }
            Action::None
        }
        Screen::Chat => {
            match code {
                KeyCode::Esc => {
                    if app.streaming {
                        app.cancel_stream();
                    } else {
                        app.should_quit = true;
                    }
                }
                KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                    app.should_quit = true;
                }
                KeyCode::Char('h') if modifiers.contains(KeyModifiers::CONTROL) => {
                    app.refresh_sessions();
                    app.screen = Screen::SessionPicker;
                }
                KeyCode::Enter => app.send_message(),
                KeyCode::Backspace => {
                    app.input.pop();
                }
                KeyCode::Char(c) => {
                    app.input.push(c);
                }
                _ => {}
            }
            Action::None
        }
    }
}
