<div align="center">

# Tao Player

**纯 Rust 构建的跨平台高性能多媒体播放器。**

[English](README.md) | [中文 (Chinese)](README_CN.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

</div>

## 关于

Tao Player 是一款现代化的跨平台多媒体播放器, 以广泛的视频格式兼容性和高效播放性能为核心目标。完全使用 Rust 编写, 采用 [iced](https://iced.rs/) GUI 框架构建界面, 通过 [wgpu](https://wgpu.rs/) 实现硬件加速视频渲染。

多媒体编解码引擎由 [Tao](../tao) 项目提供 -- 一个纯 Rust 编写的多媒体处理框架, 编解码能力对标 FFmpeg。Tao Player 专注于应用层: 播放控制、用户界面、窗口管理、配置系统与用户体验。

## 设计目标

- **格式兼容**: 编解码能力对标 FFmpeg/PotPlayer, 广泛支持主流与非主流媒体格式。
- **高性能**: 利用 Rust 的零开销抽象, 实现低资源占用与流畅播放。视频通过自定义 wgpu 着色器(YUV→RGB)渲染。
- **跨平台**: Windows、macOS、Linux 三平台一致体验。
- **现代 UI**: 沉浸式无边框界面, 控制栏自动隐藏, 暗色主题, 命令面板, 参考 IINA 设计语言。
- **可配置**: 基于 TOML 的窗口、日志、播放、高级等全方位配置管理。
- **国际化**: 基于 `rust-i18n`, 内置中文/英文, 支持扩展更多语言。

## 技术栈

| 层级       | 技术                                  |
| ---------- | ------------------------------------- |
| 应用       | Rust (单一可执行文件)                 |
| GUI 框架   | iced 0.14 (wgpu 后端)                 |
| 视频渲染   | 自定义 wgpu 着色器 (YUV420p→RGB)      |
| 音频输出   | cpal                                  |
| 多媒体引擎 | [Tao](../tao) (纯 Rust)               |
| 国际化     | rust-i18n                             |
| 配置格式   | TOML                                  |
| 日志       | tracing (自定义双输出: 控制台 + 文件) |

## 功能特性

- 沉浸式无边框播放界面, 浮动控制栏
- 自定义 wgpu 着色器 GPU 加速 YUV→RGB 视频渲染
- cpal 音频输出, MediaClock 音视频同步
- Command Palette (Ctrl+K) 快捷指令面板
- 右键上下文菜单
- 右侧滑入式播放列表抽屉
- 设置面板(基础设置 + 高级设置)
- 窗口状态持久化(记住位置、大小、最大化状态)
- 基于 TOML 的应用配置系统
- 结构化日志, 支持按日期翻滚、历史压缩、过期清理
- 跨平台窗口管理

## 快速开始

### 前置条件

- [Python 3](https://python.org/) (构建脚本)
- [Rust](https://rustup.rs/) (最新稳定版)

### 构建与运行

```bash
# 构建并部署到 bin/
python scripts/build.py

# 运行
cd bin && ./TaoPlayer
```

也可以直接使用 Cargo:

```bash
cargo build --release
# 可执行文件: target/release/TaoPlayer
```

## 项目结构

```text
tao-player/
├── src/                    # Rust 源码(iced 应用)
│   ├── app.rs              # 应用状态、消息、更新、视图
│   ├── main.rs             # 入口(配置 + 日志 + i18n 初始化)
│   ├── config/             # 配置模块(TOML 读写)
│   ├── logging/            # 日志模块(tracing 双输出)
│   ├── player/             # 播放器核心(解码管线、音频、时钟)
│   ├── ui/                 # UI 组件(标题栏、控制栏、视频区等)
│   └── shaders/            # WGSL 着色器
├── locales/                # 国际化语言文件(JSON)
├── bin/                    # 运行目录(可执行文件 + 配置 + 日志)
├── scripts/                # 构建脚本
└── plans/                  # 开发计划
```

## 贡献

我们欢迎贡献! 请参阅 [贡献指南](CONTRIBUTING_CN.md)。

## 致谢与灵感

- [Tao](../tao) -- 多媒体编解码引擎
- [iced](https://iced.rs/) -- GUI 框架
- [wgpu](https://wgpu.rs/) -- GPU 渲染
- [cpal](https://github.com/RustAudio/cpal) -- 音频输出
- [FFmpeg](https://ffmpeg.org/) -- 多媒体处理参考
- [IINA](https://iina.io/) -- UI/UX 设计参考

## 联系方式

如有疑问, 请联系: **xjkuchao@gmail.com** (请注明: Tao Player)。

## 许可证

本项目采用 MIT 许可证 -- 详见 [LICENSE-MIT](LICENSE-MIT) 文件。
