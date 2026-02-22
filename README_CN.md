<div align="center">

# Tao Player

**基于 Rust + Tauri 构建的跨平台高性能多媒体播放器。**

[English](README.md) | [中文 (Chinese)](README_CN.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

</div>

## 关于

Tao Player 是一款现代化的跨平台多媒体播放器, 对标 [PotPlayer](https://potplayer.daum.net/)。后端使用 Rust, 前端使用 React + TypeScript, 基于 [Tauri](https://v2.tauri.app/) 框架构建。

多媒体编解码引擎由 [Tao](../tao) 项目提供 -- 一个纯 Rust 编写的多媒体处理框架。Tao Player 专注于应用层: 播放控制、用户界面、窗口管理、配置系统与用户体验。

## 设计目标

- **跨平台**: Windows、macOS、Linux 三平台一致体验。
- **高性能**: 利用 Rust 的零开销抽象与 Tauri 的轻量架构。
- **现代 UI**: 简洁、响应式界面, 支持暗色主题。
- **可配置**: 基于 TOML 的窗口、日志、播放等配置管理。
- **AI 驱动开发**: 与 Tao 项目一样, 本播放器由 AI 工具协作开发。

## 技术栈

| 层级       | 技术                                  |
| ---------- | ------------------------------------- |
| 后端       | Rust + Tauri v2                       |
| 前端       | React + TypeScript + Vite             |
| 多媒体引擎 | [Tao](../tao) (纯 Rust)               |
| 包管理器   | bun                                   |
| 配置格式   | TOML                                  |
| 日志       | tracing (自定义双输出: 控制台 + 文件) |

## 功能特性

- 窗口状态持久化(记住位置、大小、最大化状态)
- 基于 TOML 的应用配置系统
- 结构化日志, 支持按日期翻滚、历史压缩、过期清理
- 跨平台窗口管理

## 快速开始

### 前置条件

- [Rust](https://rustup.rs/) (最新稳定版)
- [bun](https://bun.sh/)
- Linux: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev` 及其他 [Tauri 依赖](https://v2.tauri.app/start/prerequisites/#linux)

### 构建与运行

```bash
# 安装前端依赖
bun install

# 构建并部署到 bin/
bash scripts/build.sh

# 运行
cd bin && ./TaoPlayer
```

### 开发模式(热加载)

人工开发前端时可使用热加载模式:

```bash
bun run tauri dev
```

## 项目结构

```text
tao-player/
├── src/                # 前端 (React + TypeScript)
├── src-tauri/          # 后端 (Rust + Tauri)
│   └── src/
│       ├── config/     # 配置模块
│       └── logging/    # 日志模块
├── bin/                # 运行目录 (可执行文件 + 配置 + 日志)
├── scripts/            # 构建脚本
└── plans/              # 开发计划
```

## 贡献

我们欢迎贡献! 请参阅 [贡献指南](CONTRIBUTING_CN.md)。

## 致谢与灵感

- [PotPlayer](https://potplayer.daum.net/) -- UI/UX 参考
- [Tao](../tao) -- 多媒体编解码引擎
- [Tauri](https://v2.tauri.app/) -- 应用框架
- [FFmpeg](https://ffmpeg.org/) -- 多媒体处理参考

## 联系方式

如有疑问, 请联系: **xjkuchao@gmail.com** (请注明: Tao Player)。

## 许可证

本项目采用 MIT 许可证 -- 详见 [LICENSE-MIT](LICENSE-MIT) 文件。
