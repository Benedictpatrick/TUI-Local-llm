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
    pub startup_error: Option<String>,

    pub sessions: Vec<SessionSummary>,
    pub session_cursor: usize,

    pub current_session_id: Option<i64>,
    pub current_model: String,
    pub messages: Vec<ChatMessage>,
    pub input: String,
    pub scroll: u16,

    pub streaming: bool,
    pub stream_buf: String,
    pub stream_rx: Option<UnboundedReceiver<StreamEvent>>,
    pub status: Option<String>,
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
            startup_error: None,
            sessions: Vec::new(),
            session_cursor: 0,
            current_session_id: None,
            current_model: String::new(),
            messages: Vec::new(),
            input: String::new(),
            scroll: 0,
            streaming: false,
            stream_buf: String::new(),
            stream_rx: None,
            status: None,
        }
    }

    pub async fn refresh_models(&mut self) {
        match self.client.list_models().await {
            Ok(models) => {
                self.models = models;
                self.startup_error = None;
                if self.model_cursor >= self.models.len() {
                    self.model_cursor = 0;
                }
            }
            Err(e) => {
                self.startup_error = Some(e.to_string());
            }
        }
    }

    pub fn refresh_sessions(&mut self) {
        if let Ok(sessions) = self.storage.list_sessions() {
            self.sessions = sessions;
            if self.session_cursor >= self.sessions.len() && !self.sessions.is_empty() {
                self.session_cursor = self.sessions.len() - 1;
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
                self.scroll = 0;
                self.status = None;
            }
            Err(e) => {
                self.status = Some(format!("Failed to load session: {e}"));
            }
        }
    }

    pub fn send_message(&mut self) {
        if self.input.trim().is_empty() || self.streaming {
            return;
        }
        let content = self.input.trim().to_string();
        self.input.clear();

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
        }

        changed
    }
}
