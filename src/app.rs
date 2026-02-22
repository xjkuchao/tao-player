use crate::config::{self, AppConfig};
use crate::i18n;
use crate::player::{self, DecodedFrame, PipelineCommand, PipelineHandle};
use crate::ui::context_menu::{self, ContextAction};
use crate::{shortcuts, ui};
use iced::event::Event;
use iced::widget::{container, mouse_area, row, stack};
use iced::{keyboard, mouse, window, Element, Fill, Point, Size, Subscription, Task, Theme};
use std::sync::Arc;
use std::time::Duration;

pub struct App {
    config: AppConfig,
    window_id: Option<window::Id>,

    // 播放器状态
    playing: bool,
    volume: f32,
    muted: bool,
    current_time: f64,
    duration: f64,

    // UI 状态
    controls_visible: bool,
    controls_opacity: f32,
    mouse_idle_ticks: u32,
    maximized: bool,
    cursor_position: Point,

    // 窗口尺寸: window_size 跟踪实际大小, config 只记录用户手动调整的大小
    window_size: Size,
    skip_next_resize: bool,

    // 右键菜单
    context_menu_visible: bool,
    context_menu_position: Point,
    context_menu_lang_submenu: bool,

    // 命令面板
    command_palette_visible: bool,
    command_palette_query: String,
    command_palette_selected: usize,

    // 播放列表
    playlist_visible: bool,
    playlist_items: Vec<String>,
    playlist_current: Option<usize>,

    // 设置窗口(独立 OS 窗口)
    settings_window_id: Option<window::Id>,
    advanced_window_id: Option<window::Id>,
    settings_draft: AppConfig,

    // 视频管线
    pipeline: Option<PipelineHandle>,
    current_frame: Option<Arc<DecodedFrame>>,

    // 纯音频模式
    audio_title: String,
    audio_artist: String,
}

#[derive(Debug, Clone)]
pub enum Message {
    // 窗口控制
    Minimize,
    ToggleMaximize,
    CloseWindow,
    DragWindow,
    ToggleFullscreen,
    ToggleAlwaysOnTop,

    // 播放控制
    TogglePlay,
    SetVolume(f32),
    ToggleMute,
    SeekTo(f32),
    SeekForward,
    SeekBackward,
    VolumeUp,
    VolumeDown,
    Previous,
    Next,
    OpenFile,
    OpenUrl,

    // UI 事件
    AutoHideTick,
    ControlsFadeTick,
    CursorMoved(window::Id, Point),
    TryResizeDrag(window::Id),

    // 右键菜单
    ShowContextMenu(window::Id),
    HideContextMenu,
    ContextMenuAction(ContextAction),
    ContextMenuShowLangSubmenu,

    // 命令面板
    ToggleCommandPalette,
    HideCommandPalette,
    CommandPaletteInput(String),
    CommandPaletteConfirm,
    CommandPaletteNav(i32),

    // 播放列表
    TogglePlaylist,
    SelectPlaylistItem(usize),

    // 设置(独立窗口)
    OpenSettings,
    SwitchToAdvancedSettings,
    SettingChanged(SettingsChange),
    SaveSettings,
    ResetSettings,
    ImportConfig,
    ExportConfig,

    // 窗口生命周期
    WindowCloseRequested(window::Id),
    WindowClosed(window::Id),

    // 视频管线
    FileLoaded(String),
    FrameTick,

    // 窗口状态
    RestoreMaximized,
    WindowResized(window::Id, Size),
    WindowMoved(window::Id, Point),

    // 键盘事件
    KeyPressed(keyboard::Key, keyboard::Modifiers),
}

#[derive(Debug, Clone)]
pub enum SettingsChange {
    // 常规
    Language(String),
    Theme(String),
    CheckUpdates(bool),
    // 播放
    DefaultVolume(u32),
    AutoPlay(bool),
    ResumePosition(bool),
    LoopMode(String),
    // 视频
    HwAccel(bool),
    AspectRatio(String),
    // 音频
    Normalize(bool),
    VolumeBoost(u32),
    // 字幕
    AutoLoadSubtitle(bool),
    Encoding(String),
    FontSize(u32),
    // 高级 - 解码器
    VideoDecoder(String),
    AudioDecoder(String),
    HwStrategy(String),
    AllowFrameDrop(bool),
    // 高级 - 滤镜
    Deinterlace(String),
    Sharpen(f64),
    Denoise(f64),
    // 高级 - 渲染
    RenderBackend(String),
    ColorSpace(String),
    // 高级 - 网络
    BufferSize(u32),
    Timeout(u32),
    // 高级 - 缓存
    MemoryLimit(u32),
    // 高级 - 性能
    DecodeThreads(u32),
    PreloadFrames(u32),
}

pub fn run(config: AppConfig) -> iced::Result {
    let position = match (config.window.x, config.window.y) {
        (Some(x), Some(y)) => window::Position::Specific(Point::new(x as f32, y as f32)),
        _ => window::Position::Centered,
    };

    let icon = load_window_icon();

    let window_settings = window::Settings {
        decorations: false,
        size: Size::new(config.window.width as f32, config.window.height as f32),
        min_size: Some(Size::new(
            config.window.min_width as f32,
            config.window.min_height as f32,
        )),
        position,
        icon,
        exit_on_close_request: false,
        ..Default::default()
    };

    iced::daemon(
        move || {
            let volume = config.playback.default_volume as f32 / 100.0;
            let maximized = config.window.maximized;
            let (main_id, open_task) = window::open(window_settings.clone());
            let mut tasks = vec![open_task.discard()];
            if maximized {
                tasks.push(Task::done(Message::RestoreMaximized));
            }
            (
                App {
                    config: config.clone(),
                    window_id: Some(main_id),
                    playing: false,
                    volume,
                    muted: false,
                    current_time: 0.0,
                    duration: 0.0,
                    controls_visible: true,
                    controls_opacity: 1.0,
                    mouse_idle_ticks: 0,
                    maximized,
                    cursor_position: Point::ORIGIN,
                    window_size: Size::new(config.window.width as f32, config.window.height as f32),
                    skip_next_resize: false,
                    context_menu_visible: false,
                    context_menu_position: Point::ORIGIN,
                    context_menu_lang_submenu: false,
                    command_palette_visible: false,
                    command_palette_query: String::new(),
                    command_palette_selected: 0,
                    playlist_visible: false,
                    playlist_items: Vec::new(),
                    playlist_current: None,
                    settings_window_id: None,
                    advanced_window_id: None,
                    settings_draft: config.clone(),
                    pipeline: None,
                    current_frame: None,
                    audio_title: String::new(),
                    audio_artist: String::new(),
                },
                Task::batch(tasks),
            )
        },
        App::update,
        App::view,
    )
    .title(App::title)
    .theme(Theme::Dark)
    .subscription(App::subscription)
    .run()
}

fn load_window_icon() -> Option<window::Icon> {
    const ICON_SIZE: u32 = 256;
    let svg_data = include_bytes!("../assets/logo.svg");
    let tree = resvg::usvg::Tree::from_data(svg_data, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(ICON_SIZE, ICON_SIZE)?;
    let sx = ICON_SIZE as f32 / tree.size().width();
    let sy = ICON_SIZE as f32 / tree.size().height();
    let scale = sx.min(sy);
    let dx = (ICON_SIZE as f32 - tree.size().width() * scale) / 2.0;
    let dy = (ICON_SIZE as f32 - tree.size().height() * scale) / 2.0;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(dx, dy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    window::icon::from_rgba(pixmap.data().to_vec(), ICON_SIZE, ICON_SIZE).ok()
}

impl App {
    fn title(&self, id: window::Id) -> String {
        if Some(id) == self.settings_window_id {
            t!("settings.title")
        } else if Some(id) == self.advanced_window_id {
            t!("settings.tabAdvanced")
        } else {
            self.config.window.title.clone()
        }
    }

    fn window_task(&self, f: impl FnOnce(window::Id) -> Task<Message>) -> Task<Message> {
        match self.window_id {
            Some(id) => f(id),
            None => Task::none(),
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Minimize => self.window_task(|id| window::minimize(id, true)),
            Message::ToggleMaximize => {
                self.maximized = !self.maximized;
                let mode = if self.maximized {
                    window::Mode::Fullscreen
                } else {
                    window::Mode::Windowed
                };
                self.window_task(|id| window::set_mode(id, mode))
            }
            Message::CloseWindow => {
                self.save_window_state();
                iced::exit()
            }
            Message::RestoreMaximized => {
                self.window_task(|id| window::set_mode(id, window::Mode::Fullscreen))
            }
            Message::DragWindow => self.window_task(window::drag),
            Message::ToggleFullscreen => self.update(Message::ToggleMaximize),
            Message::ToggleAlwaysOnTop => Task::none(),

            Message::TogglePlay => {
                self.playing = !self.playing;
                if !self.playing {
                    self.controls_visible = true;
                    self.controls_opacity = 1.0;
                }
                if let Some(ref handle) = self.pipeline {
                    handle.clock.set_paused(!self.playing);
                    let cmd = if self.playing {
                        PipelineCommand::Resume
                    } else {
                        PipelineCommand::Pause
                    };
                    handle.send_command(cmd);
                }
                self.close_overlays();
                Task::none()
            }
            Message::SetVolume(v) => {
                self.volume = v;
                if self.muted && v > 0.0 {
                    self.muted = false;
                }
                if let Some(ref handle) = self.pipeline {
                    handle.clock.set_volume(v);
                    handle.clock.set_muted(self.muted);
                }
                Task::none()
            }
            Message::ToggleMute => {
                self.muted = !self.muted;
                if let Some(ref handle) = self.pipeline {
                    handle.clock.set_muted(self.muted);
                }
                Task::none()
            }
            Message::SeekTo(ratio) => {
                self.current_time = ratio as f64 * self.duration;
                Task::none()
            }
            Message::SeekForward => {
                self.current_time = (self.current_time + 5.0).min(self.duration);
                Task::none()
            }
            Message::SeekBackward => {
                self.current_time = (self.current_time - 5.0).max(0.0);
                Task::none()
            }
            Message::VolumeUp => {
                self.volume = (self.volume + 0.05).min(1.0);
                Task::none()
            }
            Message::VolumeDown => {
                self.volume = (self.volume - 0.05).max(0.0);
                Task::none()
            }
            Message::Previous | Message::Next => Task::none(),
            Message::OpenFile => {
                self.close_overlays();
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(
                        "Media",
                        &[
                            // 视频容器
                            "mp4", "m4v", "mkv", "webm", "avi", "mov", "wmv", "flv", "f4v", "mpg",
                            "mpeg", "mpe", "m2v", "mpv", "mp2", "m2ts", "mts", "ts", "vob", "ogv",
                            "ogm", "3gp", "3g2", "asf", "rm", "rmvb", "divx", "dv", "mxf", "gxf",
                            "nut", "swf", // 音频格式
                            "mp3", "flac", "wav", "aac", "m4a", "ogg", "opus", "wma", "ape",
                            "alac", "aiff", "aif", "ac3", "dts", "eac3", "mka", "wv", "tta", "tak",
                            "spx", "ra", "mpc", "mp2", "mp1", "amr", "awb", "caf", "snd", "au",
                            "w64", "rf64",
                        ],
                    )
                    .add_filter("All", &["*"])
                    .pick_file()
                {
                    return self.update(Message::FileLoaded(path.to_string_lossy().to_string()));
                }
                Task::none()
            }
            Message::OpenUrl => {
                self.close_overlays();
                Task::none()
            }
            Message::FileLoaded(path) => {
                tracing::info!("打开文件: {path}");
                if let Some(ref handle) = self.pipeline {
                    handle.send_command(PipelineCommand::Stop);
                }
                self.pipeline = None;
                self.current_frame = None;

                match player::pipeline::open(std::path::Path::new(&path)) {
                    Ok(handle) => {
                        handle.clock.set_volume(self.volume);
                        handle.clock.set_muted(self.muted);
                        self.duration = handle.info.duration;
                        self.current_time = 0.0;
                        self.playing = true;

                        // 提取元数据
                        self.extract_metadata(&handle.info.metadata, &path);

                        let has_video = handle.info.has_video;
                        let video_w = handle.info.width;
                        let video_h = handle.info.height;

                        self.pipeline = Some(handle);
                        self.playlist_items.push(path);
                        self.playlist_current = Some(self.playlist_items.len() - 1);

                        if !self.maximized {
                            if has_video && video_w > 0 && video_h > 0 {
                                let mut w =
                                    (video_w as f32).max(self.config.window.min_width as f32);
                                let h = (video_h as f32).max(self.config.window.min_height as f32);
                                if self.playlist_visible {
                                    w += ui::playlist::DRAWER_WIDTH;
                                }
                                self.skip_next_resize = true;
                                return self.window_task(|id| window::resize(id, Size::new(w, h)));
                            } else if !has_video {
                                let mut w = 420.0_f32;
                                let h = 420.0_f32;
                                if self.playlist_visible {
                                    w += ui::playlist::DRAWER_WIDTH;
                                }
                                self.skip_next_resize = true;
                                return self.window_task(|id| window::resize(id, Size::new(w, h)));
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("打开文件失败: {e}");
                    }
                }
                Task::none()
            }
            Message::FrameTick => {
                if let Some(ref handle) = self.pipeline {
                    if handle.info.has_video {
                        while let Ok(frame) = handle.frame_rx.try_recv() {
                            self.current_time = frame.pts;
                            self.current_frame = Some(Arc::new(frame));
                        }
                    } else {
                        self.current_time = handle.clock.current_time_secs();
                    }
                }
                Task::none()
            }
            Message::WindowResized(win_id, size) => {
                if Some(win_id) != self.window_id {
                    return Task::none();
                }
                self.window_size = size;
                if self.skip_next_resize {
                    self.skip_next_resize = false;
                } else if !self.maximized {
                    let mut w = size.width as f64;
                    if self.playlist_visible {
                        w = (w - ui::playlist::DRAWER_WIDTH as f64)
                            .max(self.config.window.min_width);
                    }
                    self.config.window.width = w;
                    self.config.window.height = size.height as f64;
                }
                Task::none()
            }
            Message::WindowMoved(win_id, pos) => {
                if Some(win_id) != self.window_id {
                    return Task::none();
                }
                if !self.maximized {
                    self.config.window.x = Some(pos.x as f64);
                    self.config.window.y = Some(pos.y as f64);
                }
                Task::none()
            }

            Message::AutoHideTick => {
                if self.playing && !self.has_overlay() {
                    self.mouse_idle_ticks += 1;
                    if self.mouse_idle_ticks >= 3 {
                        self.controls_visible = false;
                    }
                }
                Task::none()
            }
            Message::ControlsFadeTick => {
                let target = if self.controls_visible { 1.0_f32 } else { 0.0 };
                let diff = target - self.controls_opacity;
                if diff.abs() < 0.01 {
                    self.controls_opacity = target;
                } else {
                    // 淡入 ~200ms, 淡出 ~400ms (步长基于 20ms 间隔)
                    let speed = if diff > 0.0 { 0.10 } else { 0.05 };
                    self.controls_opacity += speed * diff.signum();
                    self.controls_opacity = self.controls_opacity.clamp(0.0, 1.0);
                }
                Task::none()
            }
            Message::CursorMoved(win_id, pos) => {
                if Some(win_id) != self.window_id {
                    return Task::none();
                }
                self.cursor_position = pos;
                self.mouse_idle_ticks = 0;
                self.controls_visible = true;

                if self.context_menu_visible {
                    let geom = context_menu::compute_geometry(
                        self.context_menu_position.x,
                        self.context_menu_position.y,
                        self.window_size.width,
                        self.window_size.height,
                    );

                    let on_trigger = pos.x >= geom.menu_x
                        && pos.x <= geom.menu_x + geom.menu_width
                        && pos.y >= geom.lang_trigger_top
                        && pos.y <= geom.lang_trigger_bottom;

                    let on_submenu = self.context_menu_lang_submenu
                        && pos.x >= geom.submenu_x
                        && pos.x <= geom.submenu_x + geom.submenu_width
                        && pos.y >= geom.submenu_y
                        && pos.y <= geom.submenu_y + geom.submenu_height;

                    // 在触发项与子菜单之间的过渡区域也保持子菜单可见
                    let in_gap = self.context_menu_lang_submenu
                        && pos.y >= geom.lang_trigger_top
                        && pos.y <= geom.lang_trigger_bottom
                        && pos.x >= geom.menu_x
                        && pos.x <= geom.submenu_x + geom.submenu_width;

                    self.context_menu_lang_submenu = on_trigger || on_submenu || in_gap;
                }

                Task::none()
            }
            Message::TryResizeDrag(win_id) => {
                if Some(win_id) != self.window_id {
                    return Task::none();
                }
                if self.maximized {
                    return Task::none();
                }
                if let Some(dir) = self.detect_resize_direction() {
                    return self.window_task(|id| window::drag_resize(id, dir));
                }
                Task::none()
            }

            // 右键菜单
            Message::ShowContextMenu(win_id) => {
                if Some(win_id) != self.window_id {
                    return Task::none();
                }
                self.context_menu_visible = true;
                self.context_menu_position = self.cursor_position;
                self.context_menu_lang_submenu = false;
                self.command_palette_visible = false;
                Task::none()
            }
            Message::HideContextMenu => {
                self.context_menu_visible = false;
                self.context_menu_lang_submenu = false;
                Task::none()
            }
            Message::ContextMenuShowLangSubmenu => {
                self.context_menu_lang_submenu = true;
                Task::none()
            }
            Message::ContextMenuAction(action) => {
                self.context_menu_visible = false;
                match action {
                    ContextAction::OpenFile => self.update(Message::OpenFile),
                    ContextAction::OpenUrl => self.update(Message::OpenUrl),
                    ContextAction::TogglePlay => self.update(Message::TogglePlay),
                    ContextAction::ToggleFullscreen => self.update(Message::ToggleFullscreen),
                    ContextAction::ToggleAlwaysOnTop => self.update(Message::ToggleAlwaysOnTop),
                    ContextAction::Settings => self.update(Message::OpenSettings),
                    ContextAction::About => Task::none(),
                    ContextAction::ChangeLanguage(code) => {
                        i18n::set_language(&code);
                        self.config.general.language = code;
                        self.settings_draft.general.language = self.config.general.language.clone();
                        let config_path = config::resolve_config_path();
                        if let Err(err) = config::save_config(&config_path, &self.config) {
                            tracing::error!("保存配置失败: {err}");
                        }
                        Task::none()
                    }
                }
            }

            // 命令面板
            Message::ToggleCommandPalette => {
                self.command_palette_visible = !self.command_palette_visible;
                self.context_menu_visible = false;
                if self.command_palette_visible {
                    self.command_palette_query.clear();
                    self.command_palette_selected = 0;
                }
                Task::none()
            }
            Message::HideCommandPalette => {
                self.command_palette_visible = false;
                Task::none()
            }
            Message::CommandPaletteInput(query) => {
                self.command_palette_query = query;
                self.command_palette_selected = 0;
                Task::none()
            }
            Message::CommandPaletteConfirm => {
                let filtered = ui::command_palette::filter_commands(&self.command_palette_query);
                if let Some(cmd) = filtered.get(self.command_palette_selected) {
                    let action = cmd.action.clone();
                    self.command_palette_visible = false;
                    self.update(action)
                } else {
                    Task::none()
                }
            }
            Message::CommandPaletteNav(delta) => {
                let count = ui::command_palette::filter_commands(&self.command_palette_query).len();
                if count > 0 {
                    let current = self.command_palette_selected as i32;
                    let next = (current + delta).rem_euclid(count as i32) as usize;
                    self.command_palette_selected = next;
                }
                Task::none()
            }

            // 播放列表
            Message::TogglePlaylist => {
                self.playlist_visible = !self.playlist_visible;
                self.close_overlays();
                let drawer_w = ui::playlist::DRAWER_WIDTH;
                if self.maximized {
                    return Task::none();
                }
                let cur_w = self.window_size.width;
                let cur_h = self.window_size.height;
                let new_w = if self.playlist_visible {
                    cur_w + drawer_w
                } else {
                    (cur_w - drawer_w).max(self.config.window.min_width as f32)
                };
                self.skip_next_resize = true;
                self.window_task(|id| window::resize(id, Size::new(new_w, cur_h)))
            }
            Message::SelectPlaylistItem(index) => {
                self.playlist_current = Some(index);
                Task::none()
            }

            // 设置窗口(独立 OS 窗口)
            Message::OpenSettings => {
                self.close_overlays();
                if let Some(id) = self.settings_window_id {
                    return window::gain_focus(id);
                }
                if self.advanced_window_id.is_none() {
                    self.settings_draft = self.config.clone();
                }
                let (id, task) = window::open(window::Settings {
                    size: Size::new(560.0, 580.0),
                    min_size: Some(Size::new(480.0, 400.0)),
                    position: window::Position::Centered,
                    icon: load_window_icon(),
                    ..Default::default()
                });
                self.settings_window_id = Some(id);
                task.discard()
            }
            Message::SwitchToAdvancedSettings => {
                // 关闭基本设置窗口, 打开高级设置窗口(保留同一份 draft)
                let close_task = if let Some(id) = self.settings_window_id.take() {
                    window::close(id)
                } else {
                    Task::none()
                };
                if let Some(id) = self.advanced_window_id {
                    return Task::batch([close_task, window::gain_focus(id)]);
                }
                let (id, open_task) = window::open(window::Settings {
                    size: Size::new(560.0, 620.0),
                    min_size: Some(Size::new(480.0, 400.0)),
                    position: window::Position::Centered,
                    icon: load_window_icon(),
                    ..Default::default()
                });
                self.advanced_window_id = Some(id);
                Task::batch([close_task, open_task.discard()])
            }
            Message::SettingChanged(change) => {
                apply_settings_change(&mut self.settings_draft, change);
                Task::none()
            }
            Message::SaveSettings => {
                self.config = self.settings_draft.clone();
                i18n::set_language(&self.config.general.language);
                let config_path = config::resolve_config_path();
                if let Err(err) = config::save_config(&config_path, &self.config) {
                    tracing::error!("保存配置失败: {err}");
                }
                Task::none()
            }
            Message::ResetSettings => {
                self.settings_draft = AppConfig::default();
                Task::none()
            }
            Message::ImportConfig => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("TOML", &["toml"])
                    .pick_file()
                {
                    match config::load_or_create_default(&path) {
                        Ok(imported) => self.settings_draft = imported,
                        Err(err) => tracing::error!("导入配置失败: {err}"),
                    }
                }
                Task::none()
            }
            Message::ExportConfig => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("TOML", &["toml"])
                    .set_file_name("config.toml")
                    .save_file()
                {
                    if let Err(err) = config::save_config(&path, &self.settings_draft) {
                        tracing::error!("导出配置失败: {err}");
                    }
                }
                Task::none()
            }

            // 窗口生命周期
            Message::WindowCloseRequested(id) => {
                if Some(id) == self.settings_window_id {
                    self.settings_window_id = None;
                    window::close(id)
                } else if Some(id) == self.advanced_window_id {
                    self.advanced_window_id = None;
                    window::close(id)
                } else {
                    self.save_window_state();
                    iced::exit()
                }
            }
            Message::WindowClosed(id) => {
                if Some(id) == self.settings_window_id {
                    self.settings_window_id = None;
                } else if Some(id) == self.advanced_window_id {
                    self.advanced_window_id = None;
                }
                Task::none()
            }

            // 键盘事件
            Message::KeyPressed(key, modifiers) => {
                // Escape 关闭所有覆盖层
                if matches!(key, keyboard::Key::Named(keyboard::key::Named::Escape))
                    && self.has_overlay()
                {
                    self.close_overlays();
                    return Task::none();
                }
                // 命令面板打开时的键盘导航
                if self.command_palette_visible {
                    if let keyboard::Key::Named(named) = &key {
                        return match named {
                            keyboard::key::Named::ArrowUp => {
                                self.update(Message::CommandPaletteNav(-1))
                            }
                            keyboard::key::Named::ArrowDown => {
                                self.update(Message::CommandPaletteNav(1))
                            }
                            _ => Task::none(),
                        };
                    }
                    return Task::none();
                }
                // 全局快捷键
                if let Some(msg) =
                    shortcuts::match_shortcut(&key, &modifiers, &self.config.shortcuts)
                {
                    return self.update(msg);
                }
                Task::none()
            }
        }
    }

    fn view(&self, id: window::Id) -> Element<'_, Message> {
        // 设置窗口
        if Some(id) == self.settings_window_id {
            return ui::settings::basic_window_view(&self.settings_draft);
        }
        if Some(id) == self.advanced_window_id {
            return ui::settings::advanced_window_view(&self.settings_draft);
        }

        // 纯音频模式使用音频封面视图, 否则使用视频渲染视图
        let main_view: Element<'_, Message> = if self.is_audio_only() {
            ui::audio_cover::view(&self.audio_title, &self.audio_artist)
        } else {
            ui::video_area::view(&self.current_frame)
        };

        let mut video_layers: Vec<Element<'_, Message>> =
            vec![container(main_view).width(Fill).height(Fill).into()];

        // 全屏时标题栏仅在鼠标靠近顶部时显示; 窗口模式跟随 controls_opacity
        let show_top_bar = if self.maximized {
            self.controls_opacity > 0.0 && self.cursor_position.y < 60.0
        } else {
            self.controls_opacity > 0.0
        };

        if show_top_bar {
            let top_layer = container(ui::top_bar::view(
                &self.config.window.title,
                self.maximized,
                self.controls_opacity,
            ))
            .width(Fill)
            .height(Fill)
            .align_y(iced::Alignment::Start);
            video_layers.push(top_layer.into());
        }

        if self.controls_opacity > 0.0 {
            let bottom_layer = container(ui::bottom_bar::view(
                self.playing,
                self.current_time,
                self.duration,
                self.volume,
                self.muted,
                self.controls_opacity,
            ))
            .width(Fill)
            .height(Fill)
            .align_y(iced::Alignment::End);
            video_layers.push(bottom_layer.into());
        }

        let video_stack: Element<'_, Message> = stack(video_layers).width(Fill).height(Fill).into();

        // 主布局: 视频区(含控制栏叠加) + 可选播放列表
        let main_content: Element<'_, Message> = if self.playlist_visible {
            row![
                video_stack,
                ui::playlist::view(&self.playlist_items, self.playlist_current)
            ]
            .width(Fill)
            .height(Fill)
            .into()
        } else {
            video_stack
        };

        // 全局覆盖层(右键菜单/命令面板/设置)
        let mut layers: Vec<Element<'_, Message>> = vec![main_content];

        if self.context_menu_visible {
            layers.push(ui::context_menu::view(
                self.context_menu_position.x,
                self.context_menu_position.y,
                self.window_size.width,
                self.window_size.height,
                self.context_menu_lang_submenu,
            ));
        }

        if self.command_palette_visible {
            layers.push(ui::command_palette::view(
                &self.command_palette_query,
                self.command_palette_selected,
            ));
        }

        let content = stack(layers).width(Fill).height(Fill);

        if !self.maximized {
            if let Some(dir) = self.detect_resize_direction() {
                let cursor = Self::direction_to_cursor(dir);
                return mouse_area(content).interaction(cursor).into();
            }
        }

        content.into()
    }

    fn subscription(&self) -> Subscription<Message> {
        let tick = iced::time::every(Duration::from_secs(1)).map(|_| Message::AutoHideTick);

        let events = iced::event::listen_with(|event, status, win_id| match &event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                Some(Message::CursorMoved(win_id, *position))
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                Some(Message::ShowContextMenu(win_id))
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if matches!(status, iced::event::Status::Ignored) =>
            {
                Some(Message::TryResizeDrag(win_id))
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if matches!(status, iced::event::Status::Ignored) =>
            {
                Some(Message::KeyPressed(key.clone(), *modifiers))
            }
            Event::Window(window::Event::Resized(size)) => {
                Some(Message::WindowResized(win_id, *size))
            }
            Event::Window(window::Event::Moved(pos)) => Some(Message::WindowMoved(win_id, *pos)),
            Event::Window(window::Event::FileDropped(path)) => {
                Some(Message::FileLoaded(path.to_string_lossy().to_string()))
            }
            Event::Window(window::Event::CloseRequested) => {
                Some(Message::WindowCloseRequested(win_id))
            }
            _ => None,
        });

        let window_close = window::close_events().map(Message::WindowClosed);

        let mut subs = vec![tick, events, window_close];

        if self.pipeline.is_some() && self.playing {
            subs.push(iced::time::every(Duration::from_millis(16)).map(|_| Message::FrameTick));
        }

        let target_opacity = if self.controls_visible { 1.0_f32 } else { 0.0 };
        if (self.controls_opacity - target_opacity).abs() > 0.01 {
            subs.push(
                iced::time::every(Duration::from_millis(20)).map(|_| Message::ControlsFadeTick),
            );
        }

        Subscription::batch(subs)
    }

    fn close_overlays(&mut self) {
        self.context_menu_visible = false;
        self.context_menu_lang_submenu = false;
        self.command_palette_visible = false;
    }

    fn has_overlay(&self) -> bool {
        self.context_menu_visible || self.command_palette_visible
    }

    /// 检测光标是否在窗口边缘, 返回对应的 resize 方向
    fn detect_resize_direction(&self) -> Option<window::Direction> {
        const EDGE: f32 = 6.0;
        let x = self.cursor_position.x;
        let y = self.cursor_position.y;
        let w = self.window_size.width;
        let h = self.window_size.height;

        let left = x < EDGE;
        let right = x > w - EDGE;
        let top = y < EDGE;
        let bottom = y > h - EDGE;

        match (left, right, top, bottom) {
            (true, _, true, _) => Some(window::Direction::NorthWest),
            (_, true, true, _) => Some(window::Direction::NorthEast),
            (true, _, _, true) => Some(window::Direction::SouthWest),
            (_, true, _, true) => Some(window::Direction::SouthEast),
            (true, _, _, _) => Some(window::Direction::West),
            (_, true, _, _) => Some(window::Direction::East),
            (_, _, true, _) => Some(window::Direction::North),
            (_, _, _, true) => Some(window::Direction::South),
            _ => None,
        }
    }

    fn direction_to_cursor(dir: window::Direction) -> mouse::Interaction {
        match dir {
            window::Direction::North | window::Direction::South => {
                mouse::Interaction::ResizingVertically
            }
            window::Direction::East | window::Direction::West => {
                mouse::Interaction::ResizingHorizontally
            }
            window::Direction::NorthWest | window::Direction::SouthEast => {
                mouse::Interaction::ResizingDiagonallyDown
            }
            window::Direction::NorthEast | window::Direction::SouthWest => {
                mouse::Interaction::ResizingDiagonallyUp
            }
        }
    }

    /// 保存窗口位置、大小、最大化状态到配置文件
    fn save_window_state(&self) {
        let mut cfg = self.config.clone();
        cfg.window.maximized = self.maximized;
        let config_path = config::resolve_config_path();
        if let Err(err) = config::save_config(&config_path, &cfg) {
            tracing::error!("保存窗口状态失败: {err}");
        }
    }

    /// 从元数据和文件路径提取标题/艺术家
    fn extract_metadata(&mut self, metadata: &[(String, String)], path: &str) {
        let find = |key: &str| {
            metadata
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v.clone())
        };

        self.audio_title = find("title").unwrap_or_else(|| {
            std::path::Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(path)
                .to_string()
        });

        self.audio_artist = find("artist")
            .or_else(|| find("album_artist"))
            .unwrap_or_else(|| t!("audio.unknownArtist"));
    }

    fn is_audio_only(&self) -> bool {
        self.pipeline.as_ref().is_some_and(|h| !h.info.has_video)
    }
}

fn apply_settings_change(draft: &mut AppConfig, change: SettingsChange) {
    match change {
        SettingsChange::Language(v) => draft.general.language = v,
        SettingsChange::Theme(v) => draft.general.theme = v,
        SettingsChange::CheckUpdates(v) => draft.general.check_updates = v,
        SettingsChange::DefaultVolume(v) => draft.playback.default_volume = v,
        SettingsChange::AutoPlay(v) => draft.playback.auto_play = v,
        SettingsChange::ResumePosition(v) => draft.playback.resume_position = v,
        SettingsChange::LoopMode(v) => draft.playback.loop_mode = v,
        SettingsChange::HwAccel(v) => draft.video.hw_accel = v,
        SettingsChange::AspectRatio(v) => draft.video.aspect_ratio = v,
        SettingsChange::Normalize(v) => draft.audio.normalize = v,
        SettingsChange::VolumeBoost(v) => draft.audio.volume_boost = v,
        SettingsChange::AutoLoadSubtitle(v) => draft.subtitle.auto_load = v,
        SettingsChange::Encoding(v) => draft.subtitle.encoding = v,
        SettingsChange::FontSize(v) => draft.subtitle.font_size = v,
        SettingsChange::VideoDecoder(v) => draft.advanced.decoder.video_decoder = v,
        SettingsChange::AudioDecoder(v) => draft.advanced.decoder.audio_decoder = v,
        SettingsChange::HwStrategy(v) => draft.advanced.decoder.hw_strategy = v,
        SettingsChange::AllowFrameDrop(v) => draft.advanced.decoder.allow_frame_drop = v,
        SettingsChange::Deinterlace(v) => draft.advanced.filter.deinterlace = v,
        SettingsChange::Sharpen(v) => draft.advanced.filter.sharpen = v,
        SettingsChange::Denoise(v) => draft.advanced.filter.denoise = v,
        SettingsChange::RenderBackend(v) => draft.advanced.render.backend = v,
        SettingsChange::ColorSpace(v) => draft.advanced.render.color_space = v,
        SettingsChange::BufferSize(v) => draft.advanced.network.buffer_size_kb = v,
        SettingsChange::Timeout(v) => draft.advanced.network.timeout_seconds = v,
        SettingsChange::MemoryLimit(v) => draft.advanced.cache.memory_limit_mb = v,
        SettingsChange::DecodeThreads(v) => draft.advanced.performance.decode_threads = v,
        SettingsChange::PreloadFrames(v) => draft.advanced.performance.preload_frames = v,
    }
}
