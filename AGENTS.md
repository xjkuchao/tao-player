# AGENTS.md

Tao Player 统一 AI 开发规范, 适用于所有 AI 工具。

## 1. 总体原则

- 项目定位: 跨平台高性能多媒体播放器, 基于 Rust + Tauri 构建。以广泛的视频格式兼容性和高效播放性能为核心目标, 编解码能力对标 FFmpeg/PotPlayer。
- 多媒体引擎由 [tao](../tao) 项目提供, 本项目专注于播放器应用层。
- 技术栈: Rust + Tauri(后端) / React + TypeScript + Vite + bun(前端)。
- 规则优先级: 安全与正确性 > 用户体验 > 跨平台兼容 > 性能 > 开发效率。

## 2. 语言规范

- **重要**: 项目内容统一使用中文(注释、日志、错误信息、AI 输出、文档), 标点用英文标点。
- 所有标识符(变量/函数/类型/文件名/目录名)只能使用英文。
- UI 文本通过 i18n(`t()`)引用, 禁止硬编码。
- 提交信息使用中文。

## 3. 项目结构

```text
tao-player/
├── scripts/build.py        # 跨平台构建脚本
├── bin/                     # 运行目录(可执行文件+配置+日志)
│   ├── TaoPlayer            # 编译产物(不入 Git)
│   ├── config.toml          # 运行时配置(入 Git)
│   └── logs/                # 日志(不入 Git)
├── src/                     # 前端(React + TypeScript)
│   ├── components/          # UI 组件
│   ├── stores/              # Zustand 状态管理
│   ├── hooks/               # 自定义 hooks
│   ├── styles/              # 全局样式与设计令牌
│   └── i18n/                # 国际化(语言文件 + 初始化)
├── src-tauri/               # Tauri 后端(Rust)
│   └── src/
│       ├── config/          # 配置模块
│       └── logging/         # 日志模块
├── plans/                   # 执行计划
└── tests/                   # Rust 集成测试
```

- 依赖方向: 前端 -> Tauri Commands -> Rust 后端 -> tao 引擎。
- 播放管线: `文件/URL -> Demuxer -> Decoder -> 音视频同步 -> 输出`。
- 严禁在根目录随意新增文件。允许: 项目配置文件、`README.md`/`AGENTS.md`/`LESSONS_LEARNED.md`、`LICENSE*`。

## 4. 构建与调试

```bash
python scripts/build.py        # 构建(Tauri CLI 编译前端+后端, 部署到 bin/)
cd bin && ./TaoPlayer          # 运行
cd bin && timeout 10 ./TaoPlayer  # AI 调试(带超时)
bun run tauri dev              # 人工热加载开发(AI 禁用)
```

**注意**: 必须通过 Tauri CLI 构建(`bun run tauri build --no-bundle`), 不能直接 `cargo build --release`, 否则运行时会尝试连接开发服务器。

## 5. 前端规范

### 5.1 代码组织

- 组件按功能域分文件, 状态管理用 Zustand(`src/stores/`), 业务逻辑不写在组件内。
- 样式用 Tailwind CSS v4, 通过 `@tailwindcss/vite` 集成, 设计令牌在 `src/styles/app.css` 的 `@theme` 中定义。
- 与后端交互统一通过 `@tauri-apps/api` 的 `invoke`, 封装在 hooks/service 层。
- TypeScript 启用 `strict`, 禁止 `any`, Props 必须显式接口。

### 5.2 UI/UX

- 沉浸式设计: 内容即 UI, 默认隐藏, 悬停显露。参考 IINA 设计语言。
- 无边框窗口(`decorations: false`), 自定义 TopBar + `data-tauri-drag-region`。
- 控制栏: `backdrop-filter: blur()` 毛玻璃 + 渐变遮罩, 静止 3 秒自动隐藏。
- 默认暗色主题, 响应式布局, Command Palette(Ctrl+K)。
- 图标: Lucide React, 交互组件: Radix UI 原语, 动画: Motion(`motion/react`)。

### 5.3 国际化(i18n)

- 使用 `react-i18next` + `i18next`, 初始化在 `src/i18n/index.ts`。
- 语言文件: `src/i18n/locales/{语言代码}.json`(内置 `zh-CN`、`en-US`, 默认中文)。
- **所有界面文本必须用 `t()` 引用翻译 key, 禁止硬编码。**
- key 用点分命名空间(如 `contextMenu.openFile`)。新增文本须同时更新所有语言文件。
- 添加新语言: 新建语言文件 + 在 `src/i18n/index.ts` 注册。
- 技术性标识(快捷键、倍速、比例)无需翻译。

## 6. Rust 后端规范

- Tauri Commands 在 `src-tauri/src/commands/` 按功能域分文件, 命名 `{动词}_{名词}`。
- 重量级操作(文件打开、解码)必须 async, 不阻塞 UI。
- 错误类型用 `thiserror`, Command 返回 `Result<T, String>` 或可序列化错误。
- 前后端数据结构 `#[derive(Serialize, Deserialize)]`。
- 核心状态用 `Arc<Mutex<>>` 或 Tauri State, 确保线程安全。
- 禁止无依据 `unwrap()/expect()`, 禁止 `todo!()` 进入可执行路径。
- `unsafe` 必须有 `// SAFETY:` 注释。
- `rustfmt` 行宽 100, 缩进 4 空格。

## 7. Tauri 规范

- 事件命名: `{模块}:{动作}`(如 `player:state-changed`), 高频事件需限频。
- 窗口: `tauri.conf.json` 定义默认值, `config.toml` 控制运行时属性, `tauri-plugin-window-state` 持久化。
- 配置: TOML 格式, 从可执行文件目录加载, 不存在时自动生成, 所有字段有 `Default`。

## 8. 日志规范

- Rust 用 `tracing`, 前端用 `console.warn/error`。日志内容中文。
- 级别: `error`(不可恢复) / `warn`(可恢复) / `info`(生命周期) / `debug`(内部状态) / `trace`(每帧)。
- 禁止热路径用 `info!` 以上, 禁止正常流程记为 `error!/warn!`。
- 双输出: Console(彩色 debug) + File(无 ANSI), 日期翻滚, 历史压缩(flate2), 过期清理(默认 30 天)。

## 9. 质量与安全

- 所有 I/O 显式处理错误, 禁止吞错。媒体解码错误降级(跳帧/静音), 不崩溃。
- 禁止保留调试代码(`println!`/`console.log`/调试分支/未使用导入)。
- 禁止硬编码密钥/令牌/密码, 禁止提交敏感文件。
- 所有外部输入必须校验。Tauri CSP 严格配置, 文件系统访问用 allowlist 限制。
- 注释用中文, 公开 API 用 `///`(Rust) 或 JSDoc(TS)。`unsafe` 必须 `// SAFETY:`。

## 10. 性能规范

- 视频渲染路径减少分配, 优先借用与复用, 大数据零拷贝。
- 音视频同步精度毫秒级。热路径避免多余分支与格式化开销。
- 前端合理使用 `memo`/`useMemo`/`useCallback`, 性能优化需可测量。

## 11. 测试规范

- 测试文件: `tests/{feature}_test.rs`, 函数: `test_{component}_{scenario}`。
- 单元测试(`#[cfg(test)]`) + 集成测试(`tests/`)。
- 测试数据来源: 代码内构造 > 固定远程 URL。禁止依赖本地临时文件。
- 大型测试用 `#[ignore]` 并说明触发条件。

## 12. 跨平台规范

- Windows/macOS/Linux 功能一致。平台特有行为通过 Tauri API 抽象。
- 平台相关代码用 `#[cfg(target_os = "...")]` 隔离。
- 路径用 `std::path::PathBuf`, 禁止硬编码分隔符。

## 13. 提交规范

完成功能后必须按序执行以下全部检查, 全部通过后方可提交代码。

### 前端(TypeScript) — 5 项

1. `bun run format` — Prettier 格式化
2. `bun run stylelint` — CSS/Tailwind 风格检查 + 修复
3. `bun run typecheck` — TypeScript 类型检查
4. `bun run eslint` — ESLint 代码质量检查(导入排序/未使用导入等)
5. `bun run build` — 构建验证

快捷命令: `bun run check` (合并执行 format + stylelint + typecheck + eslint)

### Rust 后端 — 5 项

1. `cargo fmt --all -- --check` — 格式化检查
2. `cargo clippy --workspace --all-targets --all-features -- -D warnings` — Lint 检查
3. `cargo check --workspace --all-targets --all-features` — 编译检查
4. `cargo test --workspace --all-targets --all-features --no-fail-fast` — 测试
5. 有 fix 需求时先 `cargo clippy --fix`, 再重新检查

### 提交信息

格式: `feat/fix/refactor/style/chore/test/docs/ui: 中文描述`。仅包含本轮任务相关文件。

## 14. 执行计划

多步骤或跨模块任务须在 `plans/` 写计划文件(`{模块}_{描述}.md`), 含: 背景目标、分步任务、依赖、验收标准、进度标记。

## 15. 冲突优先级

安全与稳定性 > 用户体验 > 跨平台兼容 > 架构一致性 > 性能 > 开发效率。
