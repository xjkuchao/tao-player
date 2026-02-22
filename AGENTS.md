# AGENTS.md

本文件是 Tao Player 项目的统一 AI 开发规范, 适用于 VSCode, Cursor, Windsurf, Claude Code, Codex 等所有工具。
目标是在不依赖工具特定机制的前提下, 提供一致、可执行、可审计的开发规则。

## 1. 总体原则

- 项目定位: 跨平台高性能多媒体播放器, 对标 PotPlayer, 基于 Rust + Tauri 构建。
- 多媒体引擎: 核心编解码、解封装、滤镜等多媒体能力由 [tao](../tao) 项目提供, 本项目不重复实现编解码逻辑, 专注于播放器应用层功能。
- 技术栈:
    - 后端: Rust(Tauri 后端, 负责媒体管线、文件 I/O、系统交互)。
    - 前端: React + TypeScript(Tauri WebView, 负责 UI 渲染与用户交互)。
    - 构建工具: Vite + bun。
- 开发风格: 模块化、可测试、可维护、跨平台一致。
- 规则优先级: 安全与正确性 > 用户体验 > 跨平台兼容 > 性能 > 开发效率。

## 2. 语言规范

- 重要: 项目内容统一使用中文, 包括:
    - 代码注释
    - 控制台日志
    - 错误信息
    - AI 过程输出
    - 文档内容
- 标点使用英文标点。
- 代码标识符(变量/函数/类型等)使用英文, Rust 遵循 Rust 命名惯例, 前端遵循对应框架惯例。
- 重要: 项目里所有文件夹名称、文件名称, 以及源代码内变量名、函数名、类型名、模块名等标识都只能使用英文。
- UI 界面文本默认中文, 需支持 i18n 国际化扩展。
- 提交信息使用中文。

## 3. 项目结构与职责

```text
tao-player/
├── Cargo.toml              # Rust workspace 根配置
├── AGENTS.md
├── package.json             # 前端依赖与脚本
├── config.toml              # (不入库) 开发时可选, 正式配置在 bin/config.toml
├── index.html               # 前端入口 HTML
├── vite.config.ts           # Vite 构建配置
├── tsconfig.json            # TypeScript 配置
├── scripts/                 # 构建与工具脚本
│   └── build.sh             # 构建脚本: 编译前端+后端, 部署到 bin/
├── bin/                     # 运行目录(可执行文件+配置+日志)
│   ├── TaoPlayer            # 编译产物(不入 Git)
│   ├── config.toml          # 运行时配置(入 Git)
│   └── logs/                # 日志输出(不入 Git)
│       └── tao-player.YYYY-MM-DD.log
├── src/                     # 前端源码(React + TypeScript)
│   ├── App.tsx              # 应用根组件
│   ├── App.css              # 应用样式
│   ├── main.tsx             # 前端入口
│   └── ...                  # 后续扩展: components/, hooks/, stores/ 等
├── src-tauri/               # Tauri 后端(Rust)
│   ├── Cargo.toml           # crate 配置, 二进制名 TaoPlayer
│   ├── tauri.conf.json      # Tauri 配置
│   ├── build.rs             # Tauri 构建脚本
│   ├── capabilities/        # Tauri 权限声明
│   ├── icons/               # 应用图标
│   └── src/
│       ├── main.rs          # 应用入口
│       ├── lib.rs           # Tauri 初始化、插件注册、窗口配置
│       ├── config/          # 应用配置模块(TOML 加载、类型定义)
│       │   └── mod.rs
│       └── logging/         # 日志模块(Console+File 双输出, 翻滚/压缩/清理)
│           ├── mod.rs
│           └── task.rs
├── plans/                   # 执行计划
├── data/                    # 临时产物(不入 Git)
└── tests/                   # Rust 集成测试
```

- 依赖方向:
    - 前端 -> Tauri Commands -> 后端 Rust -> tao 引擎。
    - 前端不直接调用 tao, 全部通过 Tauri Commands 桥接。
- 播放管线:
    - `文件/URL -> tao Demuxer -> tao Decoder -> 音视频同步 -> 音频输出/视频渲染`。

## 4. 构建与调试流程

### 4.1 构建

使用 `scripts/build.sh` 一键构建:

```bash
bash scripts/build.sh
```

流程: `bun run build`(前端编译到 dist/) -> `cargo build -p tao-player`(Rust 编译, 嵌入前端) -> 拷贝 `TaoPlayer` 和 `config.toml` 到 `bin/`。

重要: 不使用 `bun run tauri dev` 进行 AI 自动化调试。`tauri dev` 会启动 Vite dev server + Cargo 两个进程, 存在端口冲突、进程残留、输出混合等问题, 不适合 AI 工作流。

### 4.2 运行与调试

```bash
# 从 bin 目录运行
cd bin && ./TaoPlayer

# 带超时保护运行(AI 调试推荐)
cd bin && timeout 10 ./TaoPlayer

# 查看日志
cat bin/logs/tao-player.*.log
```

- 所有路径(config.toml、logs/)基于可执行文件所在目录自动解析。
- AI 调试时直接观察 console 输出或读取 `bin/logs/` 下的日志文件。

### 4.3 手动开发(人工编写前端代码)

人工开发前端时可使用 `bun run tauri dev` 享受热加载:

```bash
bun run tauri dev
```

此模式仅供人工交互使用, AI 不应使用此流程。

### 4.4 bin/ 目录约定

- `bin/TaoPlayer` -- 编译产物, 不入 Git。
- `bin/config.toml` -- 运行时配置, 入 Git(作为默认配置模板)。
- `bin/logs/` -- 运行时日志, 不入 Git。
- 其他运行时产物(窗口状态缓存等)均不入 Git。

## 5. 代码组织规则

### 5.1 通用规则

- 模块化设计, 单一函数建议不超过 50 行。
- 复杂逻辑必须拆分子模块, 每个子模块职责单一。
- 公共类型集中定义, 避免跨处散落。
- 严禁在根目录随意新增文件。

允许的根目录文件类型:

- 项目配置: `Cargo.toml`, `.rustfmt.toml`, `.gitignore`, `package.json`, `tsconfig.json`, `vite.config.ts`, `config.toml` 等
- 核心文档: `README.md`, `AGENTS.md`, `LESSONS_LEARNED.md`
- 许可证: `LICENSE*`

文件放置要求:

- 执行计划: `plans/`
- 构建脚本: `scripts/`
- Rust 集成测试: `tests/`
- 临时产物: `data/`

### 5.2 Rust 后端规则

- Tauri Commands 放在 `src-tauri/src/commands/`, 按功能域分文件。
- 每个 Command 函数签名清晰, 入参和返回值使用明确的序列化类型。
- 播放器状态管理集中在 `player/` 模块, 使用状态机模式。
- 平台相关代码使用 `#[cfg(target_os = "...")]` 隔离。
- 新增功能模块在 `src-tauri/src/` 下创建独立子目录。

### 5.3 前端规则

- 组件按功能域分目录, 每个组件一个文件(或一个目录含 `index.tsx` + 样式)。
- 状态管理与 UI 渲染分离, 业务逻辑不写在组件内部。
- 样式优先使用 CSS Modules 或 Tailwind CSS, 避免全局样式污染。
- 所有与后端交互通过 `@tauri-apps/api` 的 `invoke` 调用, 集中封装在 hooks 或 service 层。

## 6. 执行计划与协作

- 涉及多步骤或跨模块任务时, 必须在 `plans/` 写计划文件。
- 命名: `{功能模块}_{任务描述}.md`。
- 计划必须包含:
    - 背景与目标
    - 分步任务与预期产出
    - 依赖与前置条件
    - 验收标准
    - 进度标记(支持断点续执行)
- 计划内容需可被其他 AI 工具直接接续执行。

## 7. Rust 编码规范

### 7.1 类型与 API

- 所有公开函数参数和返回值必须显式类型。
- 后端错误统一定义应用级错误类型, 推荐 `thiserror`。
- Tauri Command 返回值使用 `Result<T, String>` 或自定义可序列化错误类型。
- 前后端传递的数据结构必须 `#[derive(Serialize, Deserialize)]`。

### 7.2 安全与并发

- 播放器核心状态使用 `Arc<Mutex<>>` 或 Tauri State 管理, 确保线程安全。
- 禁止无依据 `unwrap()/expect()`。
- 禁止 `todo!()` 进入可执行路径。
- `unsafe` 代码必须有 `// SAFETY:` 注释。
- 异步操作使用 `tokio`, 避免阻塞主线程。

### 7.3 格式化

- 使用 `rustfmt`, 行宽上限 100, 缩进 4 空格。

## 8. 前端编码规范

### 8.1 TypeScript

- 启用 `strict` 模式, 禁止 `any` 类型(确有必要时用 `unknown` + 类型守卫)。
- 组件 Props 必须显式定义 TypeScript 接口。
- 事件处理函数命名: `handleXxx` 或 `onXxx`。

### 8.2 UI/UX

- 播放器界面要求现代、简洁、高效, 参考 PotPlayer 交互范式。
- 必须支持键盘快捷键操作(播放/暂停、音量、进度、全屏等)。
- 必须支持暗色主题, 推荐默认暗色。
- 响应式布局, 适配不同窗口尺寸。
- 控制栏自动隐藏/显示, 全屏模式下鼠标移动触发显示。

### 8.3 样式与资源

- 样式文件与组件就近放置。
- 图标使用 SVG 或图标库, 禁止使用位图图标。
- 颜色、间距等设计令牌集中定义, 确保全局一致。

## 9. Tauri 开发规范

### 9.1 Commands

- Command 函数使用 `#[tauri::command]` 宏。
- 异步 Command 使用 `async` 标记。
- Command 命名: `{动词}_{名词}`, 如 `open_file`, `get_playback_state`, `seek_to`。
- 重量级操作(文件打开、解码等)必须异步执行, 不得阻塞 UI。

### 9.2 事件系统

- 后端向前端推送状态变化使用 Tauri Event 系统。
- 事件命名: `{模块}:{动作}`, 如 `player:state-changed`, `player:progress`。
- 高频事件(如播放进度)需控制推送频率, 避免前端压力过大。

### 9.3 窗口管理

- 主窗口配置在 `tauri.conf.json` 中定义 fallback 默认值。
- 运行时窗口属性由 `config.toml` 控制(标题、尺寸、居中等)。
- 窗口状态持久化使用 `tauri-plugin-window-state`(记住位置、大小、最大化状态)。
- 全屏切换使用 Tauri Window API。

### 9.4 配置系统

- 格式: TOML, 文件名 `config.toml`。
- 位置: 运行时从可执行文件所在目录加载; 不存在时自动生成默认配置。
- 所有配置字段提供 `Default` 实现, 支持部分配置(缺失字段用默认值补充)。
- 配置结构定义在 `src-tauri/src/config/mod.rs`。

## 10. 日志规范

- Rust 后端统一使用 `tracing` 记录日志。
- 前端使用 `console.warn/error` 配合 Tauri 日志插件。
- 日志内容必须中文。
- 日志实现参考 tao 项目 `src/logging/`, 代码位于 `src-tauri/src/logging/`。

### 10.1 级别定义(强制)

- `error!`: 不可恢复错误, 功能无法继续。
- `warn!`: 可恢复异常或降级路径。
- `info!`: 关键生命周期事件(应用启动/关闭、文件打开、播放开始/结束)。
- `debug!`: 内部状态与决策。
- `trace!`: 高频热路径细节(每帧/每包)。

禁止事项:

- 热路径(帧渲染、音频回调)使用 `info!` 及以上级别。
- 将正常流程(如播放结束)记为 `error!/warn!`。
- 输出超长或大块二进制日志。

### 10.2 输出与文件

- 双输出层: Console(stdout, ANSI 彩色, debug 级别) + File(非阻塞写入, 无 ANSI)。
- 日志目录: 可执行文件所在目录下 `logs/`(通过 config.toml 配置)。
- 文件命名: `tao-player.{YYYY-MM-DD}.log`。
- 日期翻滚: 午夜自动切换到新文件。
- 历史压缩: 非当天 `.log` 文件自动压缩为 `.log.gz`(flate2)。
- 过期清理: 超过 `retention_days`(默认 30 天)的日志自动删除。
- 未来计划: 正式版 Windows 考虑日志记录到 `%APPDATA%` 下。
- AI 调试时优先读取日志文件, 不依赖终端滚动输出。

## 11. 错误处理规范

- 所有 I/O 操作必须显式处理错误, 禁止吞错。
- 文件不存在、格式不支持等用户可理解的错误, 需通过 UI 友好提示。
- 后端错误传递到前端时, 需包含可读的中文错误描述。
- 媒体解码错误应降级处理(跳帧/静音), 不应直接崩溃。

## 12. 测试规范

### 12.1 基本规则

- Rust 测试文件命名: `tests/{feature}_test.rs`。
- 测试函数命名: `test_{component}_{scenario}`。
- 每个断言都应包含失败说明。
- 复杂测试逻辑需要分步注释。

### 12.2 测试分层

- 单元测试: 各模块内 `#[cfg(test)]`, 测试纯逻辑(状态机、播放列表操作等)。
- 集成测试: `tests/` 目录, 测试后端模块间协作。

### 12.3 测试数据

- 重要: 单元测试和集成测试禁止依赖 `data/` 目录中的本地临时文件。
- 测试数据的合法来源(按优先级):
    1. 代码内自构造的测试数据。
    2. 固定可达的远程 URL。
- `plans/` 下的快速原型验证脚本不受此限制。

### 12.4 性能与稳定性

- 避免长时间测试影响 CI 与迭代速度。
- 大型测试可使用 `#[ignore]` 并说明触发条件。

## 13. 测试文件与临时文件管理

- 临时文件统一放入 `data/`。
- `data/` 下内容不提交 Git。
- 临时文件命名建议: `tmp_{feature}_{pid}.{ext}`。
- 测试结束后应主动清理临时产物。

## 14. 注释规范

- 所有注释使用中文。
- 公开 API 使用 `///` 文档注释(Rust)或 JSDoc(TypeScript)。
- crate 级说明使用 `//!`。
- `unsafe` 代码必须有 `// SAFETY:`。
- 临时方案明确 `TODO:` 与后续处理方向。

## 15. 代码质量规范

- 单次变更必须完整、可编译、可测试。
- 禁止保留调试代码:
    - 临时 `println!/eprintln!/console.log`
    - 调试分支
    - 未使用变量/函数/导入
- 禁止引入与任务无关改动。
- 禁止重复实现已有能力。
- 优先修复根因, 避免表层补丁。

## 16. 性能规范

- 视频渲染路径减少不必要分配, 优先借用与复用。
- 音视频同步精度要求毫秒级。
- 热路径(帧渲染、音频回调)避免多余分支与格式化开销。
- 大数据传递优先零拷贝方案。
- 前端避免不必要的重渲染, 合理使用 memo/useMemo/useCallback。
- 性能优化需可测量。

## 17. 安全规范

- 禁止在代码中硬编码密钥、令牌、密码、证书。
- 禁止提交敏感文件和本地配置。
- 所有外部输入(文件路径/URL/用户输入)必须做校验与清理。
- Tauri CSP(Content Security Policy)必须严格配置。
- 文件系统访问使用 Tauri 允许列表(allowlist)限制范围。

## 18. 提交流程规范

提交前必须按顺序执行:

### Rust 检查:

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
3. `cargo check --workspace --all-targets --all-features`
4. `cargo test --workspace --all-targets --all-features --no-fail-fast`

### 前端检查:

5. `bun run build` (确保前端构建通过)

提交信息格式:

- `feat: ...`
- `fix: ...`
- `refactor: ...`
- `style: ...`
- `chore: ...`
- `test: ...`
- `docs: ...`
- `ui: ...` (纯 UI/交互变更)

要求:

- 提交信息必须中文、简洁、准确。
- 提交范围仅包含本轮任务相关文件。
- 每完成一轮可验证功能变更, 应及时提交。

## 19. 跨平台兼容规范

- 必须在 Windows、macOS、Linux 三平台保持功能一致。
- 平台特有行为(文件对话框、全屏、系统托盘)通过 Tauri API 抽象, 禁止直接调用平台原生 API(除非 Tauri 不支持)。
- 平台相关 Rust 代码使用条件编译隔离:
    ```rust
    #[cfg(target_os = "windows")]
    #[cfg(target_os = "macos")]
    #[cfg(target_os = "linux")]
    ```
- 文件路径处理使用 `std::path::PathBuf`, 禁止硬编码路径分隔符。
- 测试需覆盖多平台差异点。

## 20. 冲突处理规则

当规则出现重叠或冲突时按以下优先级执行:

1. 安全与稳定性
2. 用户体验
3. 跨平台兼容性
4. 架构一致性
5. 性能
6. 开发效率

若无法自动判定, 在变更说明中记录取舍依据。
