use ollie_tui::app::App;
use ollie_tui::ollama::{ChatMessage, OllamaClient, Role};
use ollie_tui::storage::Storage;
use ollie_tui::ui;
use ratatui::backend::TestBackend;
use ratatui::Terminal;

fn main() {
    let storage = Storage::open(":memory:").unwrap();
    let client = OllamaClient::new();
    let mut app = App::new(client, storage);
    app.screen = ollie_tui::app::Screen::Chat;
    app.current_model = "dolphin-llama3:latest".to_string();
    app.messages.push(ChatMessage {
        role: Role::User,
        content: "hi, can you show me a rust example?".to_string(),
    });
    app.messages.push(ChatMessage {
        role: Role::Assistant,
        content:
            "Sure thing!\n\n```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n\nThat's it."
                .to_string(),
    });
    app.streaming = true;
    app.stream_buf = "Still typing...".to_string();

    let backend = TestBackend::new(100, 35);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| ui::draw(f, &app)).unwrap();

    let buffer = terminal.backend().buffer();
    for row in 0..buffer.area.height {
        let mut line = String::new();
        for col in 0..buffer.area.width {
            let cell = buffer.cell((col, row)).unwrap();
            line.push_str(cell.symbol());
        }
        println!("{}", line.trim_end());
    }
}
