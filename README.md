# Yuhuo

**Linux-only.** Windows and macOS are not supported.

A Linux desktop application that proxies YouTube live chat comments to local
keyboard events. Runs as a system-tray application with a settings UI.

Detects runs of consecutive identical symbols from a configurable allowed set
(e.g., `??`, `!!`) and simulates a keyboard key press when a threshold is
reached.

## Features

- **YouTube Live Chat polling** — monitors any YouTube live stream via the Data
  API v3
- **Symbol detection** — configurable allowed symbols and consecutive-count
  threshold
- **Keyboard simulation** — presses the matched key via `enigo`
- **System tray** — pure-Rust X11 tray icon (no GTK dependency)
- **Settings UI** — egui-based window for configuring API key, video ID, symbols
- **Debug Console** — in-app live feed showing every comment and match result
- **Structured logging** — `tracing`-based with configurable `RUST_LOG` filter

## Quick Start

```sh
git clone <repository-url>
cd yuhuo
cargo run --release
```

On first run the app creates a default config at `~/.config/yuhuo/config.toml`.
Configure your YouTube API key and video ID in the Settings window, and
monitoring will begin automatically.

## Dependencies

### Runtime

| Dependency   | Required by | Notes                        |
| ------------ | ----------- | ---------------------------- |
| X11          | `tray`, `eframe`, `enigo` | Wayland not supported        |
| OpenGL       | `eframe`    | Used by egui renderer        |
| `libXdo`     | `enigo`     | Keyboard simulation          |

### Build-time

- **Rust** 2021 edition — install via [rustup](https://rustup.rs/)
- **C compiler toolchain** — `gcc`/`g++` or `clang` (for linking native crates)

### Installing system libraries

**Debian / Ubuntu / Mint:**
```sh
sudo apt install build-essential libgl1-mesa-dev libx11-dev libxcb1-dev libxdo-dev
```

**Arch / Manjaro / EndeavourOS:**
```sh
sudo pacman -S base-devel mesa libx11 libxcb libxdo
```

**Fedora:**
```sh
sudo dnf install gcc-c++ mesa-libGL-devel libX11-devel libxcb-devel libxdo-devel
```

## Build

### Commands

```sh
# Type-check (fast)
cargo check

# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Lint
cargo clippy

# Format
cargo fmt
```

The release binary is at `target/release/yuhuo` (~29 MB).

## Install as System Application

### 1. Install the binary system-wide

```sh
sudo cp target/release/yuhuo /usr/local/bin/
```

### 2. Create a desktop entry (app menu launcher)

Write `/usr/share/applications/yuhuo.desktop`:

```ini
[Desktop Entry]
Name=Yuhuo
Comment=Proxy YouTube live chat comments to keyboard events
Exec=/usr/local/bin/yuhuo
Icon=yuhuo
Terminal=false
Type=Application
Categories=Utility;
```

### 3. Add an application icon

Generate a PNG icon from the built-in tray icon data, or create a simple
128×128 icon and place it at `/usr/share/icons/hicolor/128x128/apps/yuhuo.png`:

```sh
# Example: create a minimal blue-circle icon (requires ImageMagick)
convert -size 128x128 xc:transparent \
  -fill '#44AAFF' -draw 'circle 64,64 64,10' \
  /usr/share/icons/hicolor/128x128/apps/yuhuo.png
```

After these steps, Yuhuo appears in your application menu and can be
launched from your desktop environment.

### Uninstall

```sh
sudo rm /usr/local/bin/yuhuo
sudo rm /usr/share/applications/yuhuo.desktop
sudo rm /usr/share/icons/hicolor/128x128/apps/yuhuo.png
rm -rf ~/.config/yuhuo
```

## Configuration

Config is stored as TOML at `$XDG_CONFIG_HOME/yuhuo/config.toml`
(typically `~/.config/yuhuo/config.toml`). A default config is auto-created on
first run.

### Fields

| Field               | Type   | Default    | Description                            |
| ------------------- | ------ | ---------- | -------------------------------------- |
| `youtube_api_key`   | string | `""`       | YouTube Data API v3 key                |
| `video_id`          | string | `""`       | YouTube video ID or full URL           |
| `allowed_symbols`   | string | `"?!.wha"` | Characters that can trigger key presses |
| `consecutive_count` | int    | `2`        | Minimum run length to trigger          |

### YouTube API Key

1. Go to [Google Cloud Console](https://console.cloud.google.com/)
2. Create a new project (or select existing)
3. Enable the **YouTube Data API v3**
4. Create an API key (Credentials → Create Credentials → API Key)
5. Restrict the key to YouTube Data API v3 (recommended)
6. Enter the key in Yuhuo's Settings window

### Video ID

Yuhuo accepts either:
- A bare video ID: `dQw4w9WgXcQ`
- A full YouTube URL: `https://www.youtube.com/watch?v=dQw4w9WgXcQ`

The stream must be **currently live** — the app resolves the live chat ID from
the video metadata at connection time.

## Usage

1. Start Yuhuo: `cargo run --release` (or run the binary directly)
2. Configure API key and video ID via the Settings window
3. Yuhuo will connect to the live stream and start monitoring
4. When chat comments contain enough consecutive allowed symbols, the
   corresponding key is pressed

### Tray Controls

- **Left-click** — open Settings
- **Right-click** — open Settings

### Status Bar

The top bar shows:
- Status indicator (● Monitoring / ○ Idle)
- Comment count (total received)
- Key press count (total triggered)
- **Debug** button — toggles the Debug Console
- **Settings** button — opens configuration
- **Quit** — stops monitoring and exits

## Debug Console

The Debug Console (toggled via the **Debug ▸** button in the status bar)
provides a real-time, scrollable log of all incoming YouTube comments and
their processing results.

### What it shows

- **Every comment** received from the live chat, with a timestamp
- **Match indicator** — highlighted in green when a comment triggers a key
  press (shows the matched symbol and run length)
- **Auto-scroll** — the log automatically scrolls to the latest entry
- **Clear button** — empties the log

### Why use it

- Verify that Yuhuo is receiving comments from the correct stream
- See exactly which comments are triggering key presses and why
- Debug symbol configuration and threshold tuning
- Understand the live chat activity in real-time

## How It Works

```text
┌───────────┐     ┌──────────────────┐     ┌─────────────┐
│  YouTube   │────▶│  Polling Thread  │────▶│  Comment     │
│  Live Chat │     │  (Tokio runtime) │     │  Channel     │
└───────────┘     └──────────────────┘     │  (mpsc)      │
                                           └──────┬──────┘
                                                  │
                                                  ▼
                                         ┌──────────────────┐
                                         │  Main Thread     │
                                         │  (eframe event   │
                                         │   loop)          │
                                         │                  │
                                         │  ┌────────────┐  │
                                         │  │ Processor   │──│──▶ Key press
                                         │  │ (symbol     │  │   (enigo)
                                         │  │  detection) │  │
                                         │  └────────────┘  │
                                         │         │        │
                                         │         ▼        │
                                         │  ┌────────────┐  │
                                         │  │ Debug      │  │
                                         │  │ Console    │  │
                                         │  └────────────┘  │
                                         └──────────────────┘
```

### Architecture

- **Main thread**: eframe event loop — egui UI rendering, tray event polling,
  comment processing, debug console updates
- **Background thread**: Tokio current-thread runtime — YouTube API polling,
  sends comments through an `mpsc` channel
- **No `unsafe` code** — fully safe Rust throughout

### Key Crates

| Crate     | Purpose                           |
| --------- | --------------------------------- |
| `eframe`  | GUI framework (egui/OpenGL)       |
| `tray`    | System tray (pure Rust X11)       |
| `enigo`   | Keyboard input simulation         |
| `reqwest` | HTTP client (rustls TLS)          |
| `tokio`   | Async runtime for YouTube polling |
| `tracing` | Structured event logging          |

## Project Structure

```
src/
├── main.rs       Entry point — initializes logging, config, tray, eframe
├── app.rs        eframe App — state machine, orchestration
├── config.rs     TOML config load/save via XDG config directory
├── debug.rs      Debug Console — live comment log with match highlighting
├── youtube.rs    YouTube Data API v3 client (live chat polling)
├── processor.rs  Comment scanning — consecutive same-symbol detection
├── input.rs      Keyboard simulation via enigo
├── tray.rs       System tray icon (X11, pure Rust)
├── settings.rs   Egui settings window
└── errors.rs     Error types for YouTube API operations
```

## Testing

```sh
cargo test                          # All tests
cargo test -- --nocapture           # With stdout visible
cargo test <test_name>              # Specific test
```

Core logic (`processor.rs`) has comprehensive table-driven tests. Config
round-trip tests verify serialization. YouTube API integration tests require
an API key and are skipped in CI.

## License

MIT
