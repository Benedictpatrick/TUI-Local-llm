use anyhow::{anyhow, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc::UnboundedSender;

const BASE_URL: &str = "http://localhost:11434";

#[derive(Debug, Clone, Deserialize)]
pub struct ModelInfo {
    pub name: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Deserialize)]
struct TagsResponse {
    models: Vec<ModelInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Role {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
    #[serde(rename = "system")]
    System,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::User => "user",
            Role::Assistant => "assistant",
            Role::System => "system",
        }
    }

    pub fn from_db_str(s: &str) -> Role {
        match s {
            "assistant" => Role::Assistant,
            "system" => Role::System,
            _ => Role::User,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct ChatChunk {
    #[serde(default)]
    message: Option<ChatChunkMessage>,
    #[serde(default)]
    done: bool,
}

#[derive(Debug, Deserialize)]
struct ChatChunkMessage {
    #[serde(default)]
    content: String,
}

/// Events pushed from the streaming task into the app's event loop.
pub enum StreamEvent {
    Token(String),
    Done,
    Error(String),
}

pub struct OllamaClient {
    http: reqwest::Client,
}

impl Default for OllamaClient {
    fn default() -> Self {
        Self::new()
    }
}

impl OllamaClient {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::new(),
        }
    }

    /// Lists locally installed models. Returns a friendly error if Ollama isn't reachable.
    pub async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        let resp = self
            .http
            .get(format!("{BASE_URL}/api/tags"))
            .send()
            .await
            .map_err(|_| {
                anyhow!(
                    "Could not connect to Ollama at {BASE_URL}. Is it running? Try `ollama serve`."
                )
            })?;

        if !resp.status().is_success() {
            return Err(anyhow!("Ollama returned an error: HTTP {}", resp.status()));
        }

        let parsed: TagsResponse = resp.json().await?;
        Ok(parsed.models)
    }

    /// Streams a chat completion, pushing tokens through `tx` as they arrive.
    pub async fn stream_chat(
        &self,
        model: &str,
        messages: Vec<ChatMessage>,
        tx: UnboundedSender<StreamEvent>,
    ) {
        let body = ChatRequest {
            model,
            messages: &messages,
            stream: true,
        };

        let resp = match self
            .http
            .post(format!("{BASE_URL}/api/chat"))
            .json(&body)
            .send()
            .await
        {
            Ok(r) => r,
            Err(_) => {
                let _ = tx.send(StreamEvent::Error(format!(
                    "Could not reach Ollama at {BASE_URL}. Is `ollama serve` running?"
                )));
                return;
            }
        };

        if !resp.status().is_success() {
            let _ = tx.send(StreamEvent::Error(format!(
                "Ollama returned HTTP {} for model '{model}'.",
                resp.status()
            )));
            return;
        }

        let mut stream = resp.bytes_stream();
        let mut buf: Vec<u8> = Vec::new();

        while let Some(chunk) = stream.next().await {
            let bytes = match chunk {
                Ok(b) => b,
                Err(e) => {
                    let _ = tx.send(StreamEvent::Error(format!("Stream error: {e}")));
                    return;
                }
            };
            buf.extend_from_slice(&bytes);

            // Ollama sends newline-delimited JSON objects.
            while let Some(pos) = buf.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = buf.drain(..=pos).collect();
                let line = &line[..line.len().saturating_sub(1)];
                if line.is_empty() {
                    continue;
                }
                match serde_json::from_slice::<ChatChunk>(line) {
                    Ok(parsed) => {
                        if let Some(msg) = parsed.message {
                            if !msg.content.is_empty() {
                                let _ = tx.send(StreamEvent::Token(msg.content));
                            }
                        }
                        if parsed.done {
                            let _ = tx.send(StreamEvent::Done);
                            return;
                        }
                    }
                    Err(e) => {
                        let _ =
                            tx.send(StreamEvent::Error(format!("Failed to parse response: {e}")));
                        return;
                    }
                }
            }
        }

        let _ = tx.send(StreamEvent::Done);
    }
}
