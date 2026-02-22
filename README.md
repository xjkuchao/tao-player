<div align="center">

# Tao Player

**A cross-platform, high-performance multimedia player built with Rust and Tauri.**

[English](README.md) | [中文 (Chinese)](README_CN.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

</div>

## About

Tao Player is a modern, cross-platform multimedia player inspired by [PotPlayer](https://potplayer.daum.net/). It is built entirely with Rust (backend) and React + TypeScript (frontend), powered by the [Tauri](https://v2.tauri.app/) framework.

The multimedia decoding engine is provided by the [Tao](../tao) project — a pure Rust multimedia framework. Tao Player focuses on the application layer: playback control, user interface, window management, configuration, and user experience.

## Design Goals

- **Cross-Platform**: Consistent experience on Windows, macOS, and Linux.
- **High Performance**: Leveraging Rust's zero-cost abstractions and Tauri's lightweight architecture.
- **Modern UI**: Clean, responsive interface with dark theme support.
- **Configurable**: TOML-based configuration for window, logging, and playback settings.
- **AI-Driven Development**: Like the Tao project, this player is developed collaboratively with AI tools.

## Tech Stack

| Layer             | Technology                                   |
| ----------------- | -------------------------------------------- |
| Backend           | Rust + Tauri v2                              |
| Frontend          | React + TypeScript + Vite                    |
| Multimedia Engine | [Tao](../tao) (pure Rust)                    |
| Package Manager   | bun                                          |
| Configuration     | TOML                                         |
| Logging           | tracing (custom dual-output: console + file) |

## Features

- Window state persistence (remembers position, size, maximized state)
- TOML-based application configuration
- Structured logging with daily rotation, compression, and retention
- Cross-platform window management

## Quick Start

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [bun](https://bun.sh/)
- Linux: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, and other [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/#linux)

### Build & Run

```bash
# Install frontend dependencies
bun install

# Build and deploy to bin/
bash scripts/build.sh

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

- [PotPlayer](https://potplayer.daum.net/) — UI/UX inspiration
- [Tao](../tao) — Multimedia decoding engine
- [Tauri](https://v2.tauri.app/) — Application framework
- [FFmpeg](https://ffmpeg.org/) — Multimedia processing reference

## Contact

For inquiries, please contact: **xjkuchao@gmail.com** (Subject: Tao Player).

## License

This project is licensed under the MIT License — see the [LICENSE-MIT](LICENSE-MIT) file for details.
