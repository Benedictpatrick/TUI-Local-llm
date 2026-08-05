use std::io;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use ollie_tui::app::{App, ModelPickerMode, Screen};
use ollie_tui::ollama::OllamaClient;
use ollie_tui::storage::Storage;
use ollie_tui::ui;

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
        if app.streaming {
            app.tick_spinner();
        }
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
            KeyCode::Esc => {
                if !app.model_filter.is_empty() {
                    app.model_filter.clear();
                    app.model_cursor = 0;
                } else if app.model_picker_mode == ModelPickerMode::SwitchModel {
                    app.model_picker_mode = ModelPickerMode::NewSession;
                    app.screen = Screen::Chat;
                } else {
                    app.should_quit = true;
                }
                Action::None
            }
            KeyCode::Char('r') if modifiers.contains(KeyModifiers::CONTROL) => {
                Action::RefreshModels
            }
            KeyCode::F(2) => {
                app.refresh_sessions();
                app.screen = Screen::SessionPicker;
                Action::None
            }
            KeyCode::Char('h') if modifiers.contains(KeyModifiers::CONTROL) => {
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
                let count = app.filtered_model_indices().len();
                if app.model_cursor + 1 < count {
                    app.model_cursor += 1;
                }
                Action::None
            }
            KeyCode::Enter => {
                let indices = app.filtered_model_indices();
                if let Some(&i) = indices.get(app.model_cursor) {
                    let name = app.models[i].name.clone();
                    match app.model_picker_mode {
                        ModelPickerMode::NewSession => app.start_new_session(name),
                        ModelPickerMode::SwitchModel => app.switch_model(name),
                    }
                }
                Action::None
            }
            KeyCode::Backspace => {
                app.model_filter_backspace();
                Action::None
            }
            KeyCode::Char(c) => {
                app.model_filter_push(c);
                Action::None
            }
            _ => Action::None,
        },
        Screen::SessionPicker => {
            if app.session_rename_buf.is_some() {
                match code {
                    KeyCode::Esc => app.cancel_rename_session(),
                    KeyCode::Enter => app.commit_rename_session(),
                    KeyCode::Backspace => {
                        if let Some(buf) = app.session_rename_buf.as_mut() {
                            buf.pop();
                        }
                    }
                    KeyCode::Char(c) => {
                        if let Some(buf) = app.session_rename_buf.as_mut() {
                            buf.push(c);
                        }
                    }
                    _ => {}
                }
                return Action::None;
            }
            match code {
                KeyCode::Char('q') => app.should_quit = true,
                KeyCode::Esc => app.screen = Screen::ModelPicker,
                KeyCode::Char('n') => app.screen = Screen::ModelPicker,
                KeyCode::Char('d') => app.delete_selected_session(),
                KeyCode::Char('r') => app.start_rename_session(),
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
                KeyCode::F(2) => {
                    app.refresh_sessions();
                    app.screen = Screen::SessionPicker;
                }
                KeyCode::Char('h') if modifiers.contains(KeyModifiers::CONTROL) => {
                    app.refresh_sessions();
                    app.screen = Screen::SessionPicker;
                }
                KeyCode::Enter if modifiers.contains(KeyModifiers::ALT) => {
                    app.input_newline();
                }
                KeyCode::Up if !app.slash_matches().is_empty() => app.slash_menu_up(),
                KeyCode::Down if !app.slash_matches().is_empty() => app.slash_menu_down(),
                KeyCode::Tab if !app.slash_matches().is_empty() => app.slash_menu_down(),
                KeyCode::Enter if !app.slash_matches().is_empty() => app.execute_selected_slash(),
                KeyCode::Enter => app.send_message(),
                KeyCode::Backspace => app.input_backspace(),
                KeyCode::Delete => app.input_delete_forward(),
                KeyCode::Left => app.input_move_left(),
                KeyCode::Right => app.input_move_right(),
                KeyCode::Home => app.input_home(),
                KeyCode::End => app.input_end(),
                KeyCode::PageUp => app.scroll_up(6),
                KeyCode::PageDown => app.scroll_down(6),
                KeyCode::Up if modifiers.contains(KeyModifiers::CONTROL) => app.scroll_up(2),
                KeyCode::Down if modifiers.contains(KeyModifiers::CONTROL) => app.scroll_down(2),
                KeyCode::Char(c) => app.input_insert(c),
                _ => {}
            }
            Action::None
        }
    }
}
