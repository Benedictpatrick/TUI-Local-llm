# ollie 🦙

A fast, polished terminal UI for chatting with your local [Ollama](https://ollama.com) models — the TUI, chat history, and syntax highlighting that the stock `ollama run` CLI doesn't give you.

- **Streaming responses** — tokens render live as the model generates them
- **Model picker** — pick from any model you've already pulled locally
- **Auto-saved history** — every conversation is saved to a local SQLite DB and browsable/resumable (`Ctrl+H`)
- **Markdown + syntax highlighting** — headers, lists, bold/italic, and highlighted fenced code blocks render right in your terminal
- **100% local** — talks only to `http://localhost:11434`, no cloud API keys, no telemetry

## Requirements

- [Ollama](https://ollama.com) installed and running (`ollama serve`, or the desktop app)
- At least one model pulled, e.g. `ollama pull llama3.2`
- Rust 1.75+ (stable)

## Install & run

```bash
git clone <your-repo-url>
cd ollie
cargo run --release
```

Or install it globally:

```bash
cargo install --path .
ollie
```

## Usage

On launch you'll see a list of your installed models. Pick one to start a new chat.

| Key | Action |
|---|---|
| `↑` / `↓` | Move selection (model/session picker) |
| `Enter` | Select model / send message / resume session |
| `Ctrl+H` | Open chat history browser (from a chat) |
| `h` | Open chat history browser (from model picker) |
| `Esc` | Quit / back |
| `q` | Quit (from picker screens) |
| `r` | Retry connecting to Ollama |

Chat history lives in `~/.ollie/history.db` (SQLite).

## How it works

- `src/ollama.rs` — thin async client for Ollama's local REST API (`/api/tags`, streaming `/api/chat`)
- `src/storage.rs` — SQLite-backed session/message persistence
- `src/markdown.rs` — markdown → styled terminal text, with `syntect`-powered code highlighting
- `src/app.rs` / `src/ui.rs` — app state machine and [ratatui](https://ratatui.rs) rendering
- `src/main.rs` — terminal setup and the event loop

## License

MIT
