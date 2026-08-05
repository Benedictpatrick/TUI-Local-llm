use std::sync::Arc;

use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use crate::ollama::{ChatMessage, ModelInfo, OllamaClient, Role, StreamEvent};
use crate::storage::{SessionSummary, Storage};

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Screen {
    ModelPicker,
    SessionPicker,
    Chat,
}

pub struct App {
    pub screen: Screen,
    pub should_quit: bool,

    pub client: Arc<OllamaClient>,
    pub storage: Storage,

    pub models: Vec<ModelInfo>,
    pub model_cursor: usize,
    pub model_filter: String,
    pub startup_error: Option<String>,

    pub sessions: Vec<SessionSummary>,
    pub session_cursor: usize,
    pub session_rename_buf: Option<String>,

    pub current_session_id: Option<i64>,
    pub current_model: String,
    pub messages: Vec<ChatMessage>,

    pub input: Vec<char>,
    pub input_cursor: usize,

    pub chat_scroll: u16,
    pub chat_auto_scroll: bool,

    pub streaming: bool,
    pub stream_buf: String,
    pub stream_rx: Option<UnboundedReceiver<StreamEvent>>,
    pub status: Option<String>,
    pub spinner_tick: usize,
    pub thinking_verb: &'static str,
}

impl App {
    pub fn new(client: OllamaClient, storage: Storage) -> Self {
        Self {
            screen: Screen::ModelPicker,
            should_quit: false,
            client: Arc::new(client),
            storage,
            models: Vec::new(),
            model_cursor: 0,
            model_filter: String::new(),
            startup_error: None,
            sessions: Vec::new(),
            session_cursor: 0,
            session_rename_buf: None,
            current_session_id: None,
            current_model: String::new(),
            messages: Vec::new(),
            input: Vec::new(),
            input_cursor: 0,
            chat_scroll: 0,
            chat_auto_scroll: true,
            streaming: false,
            stream_buf: String::new(),
            stream_rx: None,
            status: None,
            spinner_tick: 0,
            thinking_verb: "Thinking",
        }
    }

    pub fn tick_spinner(&mut self) {
        self.spinner_tick = self.spinner_tick.wrapping_add(1);
    }

    // ---------- models ----------

    pub async fn refresh_models(&mut self) {
        match self.client.list_models().await {
            Ok(models) => {
                self.models = models;
                self.startup_error = None;
                if self.model_cursor >= self.filtered_model_indices().len() {
                    self.model_cursor = 0;
                }
            }
            Err(e) => {
                self.startup_error = Some(e.to_string());
            }
        }
    }

    /// Indices into `self.models` that match the current filter (case-insensitive substring).
    pub fn filtered_model_indices(&self) -> Vec<usize> {
        if self.model_filter.is_empty() {
            return (0..self.models.len()).collect();
        }
        let needle = self.model_filter.to_lowercase();
        self.models
            .iter()
            .enumerate()
            .filter(|(_, m)| m.name.to_lowercase().contains(&needle))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn model_filter_push(&mut self, c: char) {
        self.model_filter.push(c);
        self.model_cursor = 0;
    }

    pub fn model_filter_backspace(&mut self) {
        self.model_filter.pop();
        self.model_cursor = 0;
    }

    // ---------- sessions ----------

    pub fn refresh_sessions(&mut self) {
        if let Ok(sessions) = self.storage.list_sessions() {
            self.sessions = sessions;
            if self.session_cursor >= self.sessions.len() {
                self.session_cursor = self.sessions.len().saturating_sub(1);
            }
        }
    }

    pub fn start_new_session(&mut self, model: String) {
        let title = "New chat".to_string();
        match self.storage.create_session(&title, &model) {
            Ok(id) => {
                self.current_session_id = Some(id);
                self.current_model = model;
                self.messages.clear();
                self.screen = Screen::Chat;
                self.chat_scroll = 0;
                self.chat_auto_scroll = true;
                self.status = None;
            }
            Err(e) => {
                self.status = Some(format!("Failed to create session: {e}"));
            }
        }
    }

    pub fn resume_session(&mut self, summary: &SessionSummary) {
        match self.storage.load_messages(summary.id) {
            Ok(msgs) => {
                self.current_session_id = Some(summary.id);
                self.current_model = summary.model.clone();
                self.messages = msgs;
                self.screen = Screen::Chat;
                self.chat_scroll = 0;
                self.chat_auto_scroll = true;
                self.status = None;
            }
            Err(e) => {
                self.status = Some(format!("Failed to load session: {e}"));
            }
        }
    }

    pub fn delete_selected_session(&mut self) {
        if let Some(summary) = self.sessions.get(self.session_cursor).cloned() {
            if let Err(e) = self.storage.delete_session(summary.id) {
                self.status = Some(format!("Failed to delete session: {e}"));
                return;
            }
            self.refresh_sessions();
        }
    }

    pub fn start_rename_session(&mut self) {
        if let Some(summary) = self.sessions.get(self.session_cursor) {
            self.session_rename_buf = Some(summary.title.clone());
        }
    }

    pub fn cancel_rename_session(&mut self) {
        self.session_rename_buf = None;
    }

    pub fn commit_rename_session(&mut self) {
        if let (Some(buf), Some(summary)) = (
            self.session_rename_buf.take(),
            self.sessions.get(self.session_cursor),
        ) {
            let title = if buf.trim().is_empty() {
                "New chat".to_string()
            } else {
                buf.trim().to_string()
            };
            let _ = self.storage.rename_session(summary.id, &title);
            self.refresh_sessions();
        }
    }

    // ---------- input editing ----------

    pub fn input_str(&self) -> String {
        self.input.iter().collect()
    }

    pub fn input_insert(&mut self, c: char) {
        self.input.insert(self.input_cursor, c);
        self.input_cursor += 1;
    }

    pub fn input_newline(&mut self) {
        self.input_insert('\n');
    }

    pub fn input_backspace(&mut self) {
        if self.input_cursor > 0 {
            self.input_cursor -= 1;
            self.input.remove(self.input_cursor);
        }
    }

    pub fn input_delete_forward(&mut self) {
        if self.input_cursor < self.input.len() {
            self.input.remove(self.input_cursor);
        }
    }

    pub fn input_move_left(&mut self) {
        if self.input_cursor > 0 {
            self.input_cursor -= 1;
        }
    }

    pub fn input_move_right(&mut self) {
        if self.input_cursor < self.input.len() {
            self.input_cursor += 1;
        }
    }

    pub fn input_home(&mut self) {
        self.input_cursor = 0;
    }

    pub fn input_end(&mut self) {
        self.input_cursor = self.input.len();
    }

    pub fn input_clear(&mut self) {
        self.input.clear();
        self.input_cursor = 0;
    }

    // ---------- chat scrolling ----------

    /// `chat_scroll` counts lines scrolled *up* from the bottom (0 = pinned to bottom).
    pub fn scroll_up(&mut self, lines: u16) {
        self.chat_scroll = self.chat_scroll.saturating_add(lines);
        self.chat_auto_scroll = false;
    }

    pub fn scroll_down(&mut self, lines: u16) {
        self.chat_scroll = self.chat_scroll.saturating_sub(lines);
        if self.chat_scroll == 0 {
            self.chat_auto_scroll = true;
        }
    }

    // ---------- chat ----------

    pub fn send_message(&mut self) {
        let content = self.input_str().trim().to_string();
        if content.is_empty() || self.streaming {
            return;
        }
        self.input_clear();
        self.chat_auto_scroll = true;
        self.chat_scroll = 0;

        let user_msg = ChatMessage {
            role: Role::User,
            content: content.clone(),
        };
        self.messages.push(user_msg.clone());
        if let Some(session_id) = self.current_session_id {
            let _ = self.storage.append_message(session_id, &user_msg);
        }

        let (tx, rx) = unbounded_channel();
        self.stream_rx = Some(rx);
        self.streaming = true;
        self.stream_buf.clear();
        self.thinking_verb = crate::theme::random_verb();

        let client = self.client.clone();
        let model = self.current_model.clone();
        let history = self.messages.clone();
        tokio::spawn(async move {
            client.stream_chat(&model, history, tx).await;
        });
    }

    /// Cancels the in-flight request. The spawned task keeps running to completion
    /// in the background, but its output is dropped since the receiver goes away.
    pub fn cancel_stream(&mut self) {
        self.streaming = false;
        self.stream_rx = None;
        self.stream_buf.clear();
        self.status = Some("Cancelled.".to_string());
    }

    /// Drains any pending stream events without blocking. Returns true if UI state changed.
    pub fn poll_stream(&mut self) -> bool {
        let mut changed = false;
        let mut finished = false;
        let mut error: Option<String> = None;

        if let Some(rx) = self.stream_rx.as_mut() {
            while let Ok(event) = rx.try_recv() {
                changed = true;
                match event {
                    StreamEvent::Token(tok) => {
                        self.stream_buf.push_str(&tok);
                    }
                    StreamEvent::Done => {
                        finished = true;
                    }
                    StreamEvent::Error(e) => {
                        error = Some(e);
                        finished = true;
                    }
                }
            }
        }

        if finished {
            self.streaming = false;
            self.stream_rx = None;
            if let Some(e) = error {
                self.status = Some(e);
            } else if !self.stream_buf.is_empty() {
                let msg = ChatMessage {
                    role: Role::Assistant,
                    content: std::mem::take(&mut self.stream_buf),
                };
                self.messages.push(msg.clone());
                if let Some(session_id) = self.current_session_id {
                    let _ = self.storage.append_message(session_id, &msg);
                }
            }
            self.chat_auto_scroll = true;
            self.chat_scroll = 0;
        }

        changed
    }
}
