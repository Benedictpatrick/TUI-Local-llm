# ollie 🦙

[![CI](https://github.com/Benedictpatrick/TUI-Local-llm/actions/workflows/ci.yml/badge.svg)](https://github.com/Benedictpatrick/TUI-Local-llm/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/ollie-tui.svg)](https://crates.io/crates/ollie-tui)
[![Release](https://img.shields.io/github/v/release/Benedictpatrick/TUI-Local-llm)](https://github.com/Benedictpatrick/TUI-Local-llm/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A fast, polished terminal UI for chatting with your local [Ollama](https://ollama.com) models — the TUI, chat history, and syntax highlighting that the stock `ollama run` CLI doesn't give you.

- **Streaming responses** — tokens render live as the model generates them, with an animated spinner while it thinks
- **Chat bubbles** — each turn renders as a color-tinted, icon-labeled card (`◆ you` / `✦ assistant`), not a wall of plain text
- **Model picker** — type to search your installed models, pick one to start a chat
- **Auto-saved history** — every conversation is saved to a local SQLite DB and browsable/resumable, rename or delete sessions right from the list (`F2`)
- **Markdown + syntax highlighting** — headers, lists, bold/italic, and fenced code blocks in their own highlighted panel
- **100% local** — talks only to `http://localhost:11434`, no cloud API keys, no telemetry

## Requirements

- [Ollama](https://ollama.com) installed and running (`ollama serve`, or the desktop app)
- At least one model pulled, e.g. `ollama pull llama3.2`
- Rust 1.75+ (stable)

## Install

**Option 1 — download a prebuilt binary** (no Rust needed)

Grab the archive for your OS from the [latest release](https://github.com/Benedictpatrick/TUI-Local-llm/releases/latest), unpack it, and run the `ollie` (or `ollie.exe`) binary.

**Option 2 — via cargo** (if you have Rust installed)

```bash
cargo install ollie-tui
ollie
```

**Option 3 — build from source**

```bash
git clone https://github.com/Benedictpatrick/TUI-Local-llm.git
cd TUI-Local-llm
cargo run --release
```

## Usage

On launch you'll see a searchable list of your installed models. Just start typing to filter, pick one to start a new chat.

**Model picker**

| Key | Action |
|---|---|
| type | filter models by name |
| `↑` / `↓` | move selection |
| `Enter` | select model / start chat |
| `F2` | open chat history |
| `Ctrl+R` | retry connecting to Ollama |
| `Esc` | clear search, or quit if search is empty |

**Chat**

| Key | Action |
|---|---|
| `Enter` | send message |
| `Alt+Enter` | insert a newline without sending |
| `←` `→` `Home` `End` `Backspace` `Delete` | edit the input like a normal text field |
| `PageUp` / `PageDown` | scroll chat history up/down |
| `F2` | open chat history browser |
| `Esc` | cancel an in-flight response, or quit if idle |

Type `/` in the input to open a command palette:

| Command | Action |
|---|---|
| `/exit` | quit ollie |
| `/clear` | start a fresh chat in the current session |
| `/model` | switch to a different model, keeping your chat history |
| `/help` | list all commands in-chat |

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

### Dev tools

- `cargo run --example debug_stream` — exercises the Ollama streaming client standalone (no TUI), useful when diagnosing connection issues
- `cargo run --example debug_render` — renders the chat screen to a headless buffer and prints it, useful for checking layout changes without a live terminal

## How it works

- `src/ollama.rs` — thin async client for Ollama's local REST API (`/api/tags`, streaming `/api/chat`)
- `src/storage.rs` — SQLite-backed session/message persistence
- `src/markdown.rs` — markdown → styled terminal text, with `syntect`-powered code highlighting
- `src/theme.rs` — shared dark-mode color palette and panel styling
- `src/app.rs` / `src/ui.rs` — app state machine and [ratatui](https://ratatui.rs) rendering
- `src/main.rs` — terminal setup and the event loop

## License

MIT
