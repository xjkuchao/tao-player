<div align="center">

# Tao Player

**A cross-platform, high-performance multimedia player built with Rust and Tauri.**

[English](README.md) | [中文 (Chinese)](README_CN.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

</div>

## About

Tao Player is a modern, cross-platform multimedia player focused on broad video format compatibility and efficient playback performance. It is built entirely with Rust (backend) and React + TypeScript (frontend), powered by the [Tauri](https://v2.tauri.app/) framework.

The multimedia decoding engine is provided by the [Tao](../tao) project — a pure Rust multimedia framework with codec capabilities on par with FFmpeg. Tao Player focuses on the application layer: playback control, user interface, window management, configuration, and user experience.

## Design Goals

- **Format Compatibility**: Codec capabilities targeting FFmpeg/PotPlayer level support for mainstream and niche media formats.
- **High Performance**: Leveraging Rust's zero-cost abstractions and Tauri's lightweight architecture for low resource usage and smooth playback.
- **Cross-Platform**: Consistent experience on Windows, macOS, and Linux.
- **Modern UI**: Immersive interface with frosted-glass controls, auto-hide behavior, and dark theme, inspired by IINA's design language.
- **Configurable**: TOML-based configuration for window, logging, and playback settings.
- **Internationalization**: Built-in Chinese/English support, extensible to more languages.

## Tech Stack

| Layer                | Technology                                   |
| -------------------- | -------------------------------------------- |
| Backend              | Rust + Tauri v2                              |
| Frontend             | React + TypeScript + Vite                    |
| Multimedia Engine    | [Tao](../tao) (pure Rust)                    |
| Styling              | Tailwind CSS v4                              |
| State Management     | Zustand                                      |
| Internationalization | react-i18next                                |
| Package Manager      | bun                                          |
| Configuration        | TOML                                         |
| Logging              | tracing (custom dual-output: console + file) |

## Features

- Immersive frameless playback interface with floating frosted-glass controls
- Command Palette (Ctrl+K) for quick actions
- Slide-in playlist drawer
- Window state persistence (remembers position, size, maximized state)
- TOML-based application configuration
- Structured logging with daily rotation, compression, and retention
- Cross-platform window management

## Quick Start

### Prerequisites

- [Python 3](https://python.org/) (build script)
- [Rust](https://rustup.rs/) (latest stable)
- [bun](https://bun.sh/)
- Linux: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, and other [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/#linux)

### Build & Run

```bash
# Install frontend dependencies
bun install

# Build and deploy to bin/
python scripts/build.py

# Run
cd bin && ./TaoPlayer
```

### Development (with hot-reload)

For manual frontend development with hot-reload:

```bash
bun run tauri dev
```

## Project Structure

```text
tao-player/
├── src/                # Frontend (React + TypeScript)
│   ├── components/     # UI components
│   ├── stores/         # Zustand state management
│   ├── i18n/           # Internationalization language files
│   └── hooks/          # Custom hooks
├── src-tauri/          # Backend (Rust + Tauri)
│   └── src/
│       ├── config/     # Configuration module
│       └── logging/    # Logging module
├── bin/                # Runtime directory (binary + config + logs)
├── scripts/            # Build scripts
└── plans/              # Development plans
```

## Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md).

## Credits & Inspiration

- [Tao](../tao) — Multimedia decoding engine
- [Tauri](https://v2.tauri.app/) — Application framework
- [FFmpeg](https://ffmpeg.org/) — Multimedia processing reference
- [IINA](https://iina.io/) — UI/UX design inspiration

## Contact

For inquiries, please contact: **xjkuchao@gmail.com** (Subject: Tao Player).

## License

This project is licensed under the MIT License — see the [LICENSE-MIT](LICENSE-MIT) file for details.
