# AGENTS.md

A simple, open format for guiding coding agents on the Yuhuo project — a Linux desktop application
that proxies YouTube live chat comments to local keyboard events.

## Project Overview

Yuhuo monitors YouTube live chat via the Data API v3, detects runs of consecutive identical
symbols from a configurable allowed set (e.g., `??`, `!!`), and simulates a keyboard key press
when a threshold is reached. It runs as a system-tray application with a settings UI.

## Build and Test Commands

| Command | Purpose |
|---------|---------|
| `cargo check` | Fast type-check without full build |
| `cargo build` | Debug build |
| `cargo build --release` | Release build (uses mimalloc, see M-MIMALLOC-APPS) |
| `cargo test` | Run all unit tests |
| `cargo test -- --nocapture` | Run tests with stdout visible |
| `cargo test <name>` | Run a specific test |
| `cargo clippy` | Lint with clippy |
| `cargo fmt` | Format code |

## Project Structure

```
src/
├── main.rs        Entry point — initialises logging, config, tray, eframe
├── app.rs         eframe App implementation — state machine, orchestration
├── config.rs      TOML config load/save via XDG config directory
├── debug.rs       Debug Console — live comment log with match highlighting
├── youtube.rs     YouTube Data API v3 client (live chat polling)
├── processor.rs   Comment scanning — consecutive same-symbol detection
├── input.rs       Keyboard simulation via enigo
├── tray.rs        System tray icon (X11, pure Rust via `tray` crate)
├── settings.rs    Egui settings window
└── errors.rs      Error types for YouTube API operations
```

## Microsoft Rust Guidelines Applied (M-*)

### Design with AI (M-DESIGN-FOR-AI)
- Strong types used throughout (no primitive obsession)
- All public items have docs with examples
- Thorough test coverage on core logic

### Errors (M-APP-ERROR)
- Application uses `anyhow::Result` for error handling
- Library-style error type (`YoutubeError`) implements `std::error::Error`
- Panics only on programming bugs (M-PANIC-ON-BUG, M-PANIC-IS-STOP)

### Documentation (M-CANONICAL-DOCS, M-FIRST-DOC-SENTENCE)
- Module-level `//!` docs on each file
- First summary sentence ≤ 15 words
- Public functions document Errors/Panics where applicable

### Logging (M-LOG-STRUCTURED)
- `tracing` crate with structured events
- Event names follow `<component>.<operation>.<state>` hierarchy
- Named properties on all events
- Sensitive data (API keys) never logged

### Names (M-CONCISE-NAMES)
- No "Manager", "Service", "Factory" weasel words
- Type names describe what they ARE, not what role they play

### Safety (M-UNSAFE, M-UNSOUND)
- Zero `unsafe` code in this project
- All code is sound — safe Rust throughout

### Public API (M-PUBLIC-DEBUG, M-PUBLIC-DISPLAY)
- All public types implement `Debug`
- Error types implement `Display`

## Code Style Guidelines

- Rust 2021 edition, `cargo fmt` for formatting
- Imports: standard library → external crates → internal modules (blank-line separated)
- Use `expect()` only for infallible operations (with reason string)
- Prefer `anyhow::bail!()` over `panic!()` for error conditions
- Functions should be focused and ≤ 50 lines where practical
- Prefer free functions over associated functions (M-REGULAR-FN)
- Lint overrides use `#[expect()]` with `reason` (M-LINT-OVERRIDE-EXPECT)

## Concurrency Model

- **Main thread**: eframe event loop (egui UI rendering, tray event polling, comment processing)
- **Background thread**: Tokio current-thread runtime (YouTube API polling)
- **Communication**: `tokio::sync::mpsc` channel (sender in background, receiver in main thread)
- **Cancellation**: `Arc<AtomicBool>` flag checked in the polling loop
- **Config sharing**: Config is cloned on settings save; polling thread is restarted

## Configuration

- Stored as TOML in `$XDG_CONFIG_HOME/yuhuo/config.toml` (via `directories` crate)
- Fields: `youtube_api_key`, `video_id`, `allowed_symbols`, `consecutive_count`
- Auto-creates default config on first run
- Settings are edited via the egui settings window

## YouTube API Notes

- Uses YouTube Data API v3 (`/v3/liveChat/messages` endpoint)
- Requires a valid API key from Google Cloud Console
- Supports video ID or full YouTube URL (URL is resolved to video ID via `url` crate)
- Polling respects the server-provided `pollingIntervalMillis`
- HTTP client has 30-second timeout

## Key Dependencies

- `tray 0.1` — System tray via pure Rust X11 (no GTK)
- `enigo 0.6` — Keyboard input simulation
- `eframe 0.34` — Egui framework (OpenGL backend)
- `reqwest 0.12` — HTTP client with rustls TLS
- `tokio 1` — Async runtime for YouTube polling
- `serde 1` + `toml 0.8` — Config serialization

## Testing

- Unit tests are colocated with source as `mod tests`
- Core logic (`processor.rs`) has comprehensive table-driven tests
- Config round-trip tests verify serialization/deserialization
- Integration tests for YouTube require an API key (skipped in CI)
- Run `cargo test` before any commit

## Security

- `config.toml` is created in a private XDG config directory (0700 permissions)
- API key field uses password-mode text input in the settings UI
- API key is never printed in logs (structured logging omits sensitive fields)
- `.env` is not used — config is managed through the settings UI only
- No secrets in `AGENTS.md` or source code
