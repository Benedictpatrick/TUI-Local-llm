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

On launch you'll see a searchable list of your installed models. Just start typing to filter, pick one to start a new chat.

**Model picker**

| Key | Action |
|---|---|
| type | filter models by name |
| `↑` / `↓` | move selection |
| `Enter` | select model / start chat |
| `Ctrl+H` | open chat history |
| `Ctrl+R` | retry connecting to Ollama |
| `Esc` | clear search, or quit if search is empty |

**Chat**

| Key | Action |
|---|---|
| `Enter` | send message |
| `Alt+Enter` | insert a newline without sending |
| `←` `→` `Home` `End` `Backspace` `Delete` | edit the input like a normal text field |
| `PageUp` / `PageDown` | scroll chat history up/down |
| `Ctrl+H` | open chat history browser |
| `Esc` | cancel an in-flight response, or quit if idle |

**Session history**

| Key | Action |
|---|---|
| `↑` / `↓` | move selection |
| `Enter` | resume session |
| `r` | rename session (type new title, `Enter` to save, `Esc` to cancel) |
| `d` | delete session |
| `n` | start a new chat |
| `Esc` | back |

Chat history lives in `~/.ollie/history.db` (SQLite).

## How it works

- `src/ollama.rs` — thin async client for Ollama's local REST API (`/api/tags`, streaming `/api/chat`)
- `src/storage.rs` — SQLite-backed session/message persistence
- `src/markdown.rs` — markdown → styled terminal text, with `syntect`-powered code highlighting
- `src/theme.rs` — shared dark-mode color palette and panel styling
- `src/app.rs` / `src/ui.rs` — app state machine and [ratatui](https://ratatui.rs) rendering
- `src/main.rs` — terminal setup and the event loop

## License

MIT
