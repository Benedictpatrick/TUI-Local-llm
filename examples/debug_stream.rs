use ollie_tui::ollama::{ChatMessage, OllamaClient, Role, StreamEvent};
use tokio::sync::mpsc::unbounded_channel;

#[tokio::main]
async fn main() {
    let client = OllamaClient::new();
    let (tx, mut rx) = unbounded_channel();
    let messages = vec![ChatMessage {
        role: Role::User,
        content: "say hi in one word".into(),
    }];
    tokio::spawn(async move {
        client
            .stream_chat("dolphin-llama3:latest", messages, tx)
            .await;
    });

    while let Some(event) = rx.recv().await {
        match event {
            StreamEvent::Token(t) => print!("{t}"),
            StreamEvent::Done => {
                println!("\n[DONE]");
                break;
            }
            StreamEvent::Error(e) => {
                println!("\n[ERROR] {e}");
                break;
            }
        }
    }
}
