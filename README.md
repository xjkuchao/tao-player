<div align="center">

# Tao Player

**A cross-platform, high-performance multimedia player built entirely in Rust.**

[English](README.md) | [中文 (Chinese)](README_CN.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

</div>

## About

Tao Player is a modern, cross-platform multimedia player focused on broad video format compatibility and efficient playback performance. It is built entirely in Rust, using the [iced](https://iced.rs/) GUI framework for its interface and [wgpu](https://wgpu.rs/) for hardware-accelerated video rendering.

The multimedia decoding engine is provided by the [Tao](../tao) project — a pure Rust multimedia framework with codec capabilities on par with FFmpeg. Tao Player focuses on the application layer: playback control, user interface, window management, configuration, and user experience.

## Design Goals

- **Format Compatibility**: Codec capabilities targeting FFmpeg/PotPlayer level support for mainstream and niche media formats.
- **High Performance**: Leveraging Rust's zero-cost abstractions for low resource usage and smooth playback. Video rendered via custom wgpu shader (YUV→RGB).
- **Cross-Platform**: Consistent experience on Windows, macOS, and Linux.
- **Modern UI**: Immersive frameless interface with auto-hide controls, dark theme, and command palette, inspired by IINA's design language.
- **Configurable**: TOML-based configuration for window, logging, playback, and advanced settings.
- **Internationalization**: Built-in Chinese/English support via `rust-i18n`, extensible to more languages.

## Tech Stack

| Layer                | Technology                                   |
| -------------------- | -------------------------------------------- |
| Application          | Rust (single binary)                         |
| GUI Framework        | iced 0.14 (wgpu backend)                     |
| Video Rendering      | Custom wgpu shader (YUV420p→RGB)             |
| Audio Output         | cpal                                         |
| Multimedia Engine    | [Tao](../tao) (pure Rust)                    |
| Internationalization | rust-i18n                                    |
| Configuration        | TOML                                         |
| Logging              | tracing (custom dual-output: console + file) |

## Features

- Immersive frameless playback interface with floating controls
- Custom wgpu shader for GPU-accelerated YUV→RGB video rendering
- Audio output with A/V synchronization via MediaClock
- Command Palette (Ctrl+K) for quick actions
- Right-click context menu
- Slide-in playlist drawer
- Settings panel with basic and advanced configuration
- Window state persistence (remembers position, size, maximized state)
- TOML-based application configuration
- Structured logging with daily rotation, compression, and retention
- Cross-platform window management

## Quick Start

### Prerequisites

- [Python 3](https://python.org/) (build script)
- [Rust](https://rustup.rs/) (latest stable)

### Build & Run

```bash
# Build and deploy to bin/
python scripts/build.py

# Run
cd bin && ./TaoPlayer
```

Or build directly with Cargo:

```bash
cargo build --release
# Binary at target/release/TaoPlayer
```

## Project Structure

```text
tao-player/
├── src/                    # Rust source (iced application)
│   ├── app.rs              # App state, messages, update, view
│   ├── main.rs             # Entry point (config + logging + i18n init)
│   ├── config/             # Configuration module (TOML)
│   ├── logging/            # Logging module (tracing dual-output)
│   ├── player/             # Player core (decode pipeline, audio, clock)
│   ├── ui/                 # UI components (top_bar, bottom_bar, video, etc.)
│   └── shaders/            # WGSL shaders
├── locales/                # i18n language files (JSON)
├── bin/                    # Runtime directory (binary + config + logs)
├── scripts/                # Build scripts
└── plans/                  # Development plans
```

## Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md).

## Credits & Inspiration

- [Tao](../tao) — Multimedia decoding engine
- [iced](https://iced.rs/) — GUI framework
- [wgpu](https://wgpu.rs/) — GPU rendering
- [cpal](https://github.com/RustAudio/cpal) — Audio output
- [FFmpeg](https://ffmpeg.org/) — Multimedia processing reference
- [IINA](https://iina.io/) — UI/UX design inspiration

## Contact

For inquiries, please contact: **xjkuchao@gmail.com** (Subject: Tao Player).

## License

This project is licensed under the MIT License — see the [LICENSE-MIT](LICENSE-MIT) file for details.
