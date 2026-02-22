use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// 应用全局配置
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AppConfig {
    #[serde(default)]
    pub window: WindowConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(default)]
    pub general: GeneralConfig,
    #[serde(default)]
    pub playback: PlaybackConfig,
    #[serde(default)]
    pub video: VideoConfig,
    #[serde(default)]
    pub audio: AudioConfig,
    #[serde(default)]
    pub subtitle: SubtitleConfig,
    #[serde(default)]
    pub shortcuts: ShortcutConfig,
    #[serde(default)]
    pub advanced: AdvancedConfig,
}

// ─── 窗口配置 ────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WindowConfig {
    #[serde(default = "default_title")]
    pub title: String,
    #[serde(default = "default_width")]
    pub width: f64,
    #[serde(default = "default_height")]
    pub height: f64,
    #[serde(default = "default_min_width")]
    pub min_width: f64,
    #[serde(default = "default_min_height")]
    pub min_height: f64,
    #[serde(default = "default_true")]
    pub center: bool,
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub maximized: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: default_title(),
            width: default_width(),
            height: default_height(),
            min_width: default_min_width(),
            min_height: default_min_height(),
            center: true,
            x: None,
            y: None,
            maximized: false,
        }
    }
}

// ─── 日志配置 ────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default = "default_log_directory")]
    pub directory: String,
    #[serde(default = "default_log_prefix")]
    pub file_prefix: String,
    #[serde(default = "default_retention_days")]
    pub retention_days: i64,
    #[serde(default = "default_true")]
    pub compress_history: bool,
    #[serde(default = "default_cleanup_interval")]
    pub cleanup_interval_seconds: u64,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            directory: default_log_directory(),
            file_prefix: default_log_prefix(),
            retention_days: default_retention_days(),
            compress_history: true,
            cleanup_interval_seconds: default_cleanup_interval(),
        }
    }
}

// ─── 常规设置 ────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GeneralConfig {
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_true")]
    pub check_updates: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            language: default_language(),
            theme: default_theme(),
            check_updates: true,
        }
    }
}

// ─── 播放设置 ────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PlaybackConfig {
    #[serde(default = "default_volume")]
    pub default_volume: u32,
    #[serde(default)]
    pub auto_play: bool,
    #[serde(default = "default_true")]
    pub resume_position: bool,
    #[serde(default = "default_loop_mode")]
    pub loop_mode: String,
    #[serde(default = "default_speed")]
    pub default_speed: f64,
}

impl Default for PlaybackConfig {
    fn default() -> Self {
        Self {
            default_volume: default_volume(),
            auto_play: false,
            resume_position: true,
            loop_mode: default_loop_mode(),
            default_speed: default_speed(),
        }
    }
}

// ─── 视频设置 ────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VideoConfig {
    #[serde(default = "default_true")]
    pub hw_accel: bool,
    #[serde(default = "default_aspect_ratio")]
    pub aspect_ratio: String,
    #[serde(default = "default_screenshot_path")]
    pub screenshot_path: String,
}

impl Default for VideoConfig {
    fn default() -> Self {
        Self {
            hw_accel: true,
            aspect_ratio: default_aspect_ratio(),
            screenshot_path: default_screenshot_path(),
        }
    }
}

// ─── 音频设置 ────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AudioConfig {
    #[serde(default = "default_audio_device")]
    pub output_device: String,
    #[serde(default)]
    pub normalize: bool,
    #[serde(default = "default_volume_boost")]
    pub volume_boost: u32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            output_device: default_audio_device(),
            normalize: false,
            volume_boost: default_volume_boost(),
        }
    }
}

// ─── 字幕设置 ────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SubtitleConfig {
    #[serde(default = "default_true")]
    pub auto_load: bool,
    #[serde(default = "default_encoding")]
    pub encoding: String,
    #[serde(default = "default_subtitle_font")]
    pub font: String,
    #[serde(default = "default_subtitle_size")]
    pub font_size: u32,
    #[serde(default = "default_subtitle_color")]
    pub color: String,
}

impl Default for SubtitleConfig {
    fn default() -> Self {
        Self {
            auto_load: true,
            encoding: default_encoding(),
            font: default_subtitle_font(),
            font_size: default_subtitle_size(),
            color: default_subtitle_color(),
        }
    }
}

// ─── 快捷键设置 ──────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ShortcutConfig {
    #[serde(default = "default_shortcuts")]
    pub bindings: HashMap<String, String>,
}

impl Default for ShortcutConfig {
    fn default() -> Self {
        Self {
            bindings: default_shortcuts(),
        }
    }
}

// ─── 高级设置 ────────────────────────────────────────────

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AdvancedConfig {
    #[serde(default)]
    pub decoder: DecoderConfig,
    #[serde(default)]
    pub filter: FilterConfig,
    #[serde(default)]
    pub render: RenderConfig,
    #[serde(default)]
    pub network: NetworkConfig,
    #[serde(default)]
    pub cache: CacheConfig,
    #[serde(default)]
    pub performance: PerformanceConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DecoderConfig {
    #[serde(default = "default_auto")]
    pub video_decoder: String,
    #[serde(default = "default_auto")]
    pub audio_decoder: String,
    #[serde(default = "default_hw_strategy")]
    pub hw_strategy: String,
    #[serde(default = "default_true")]
    pub allow_frame_drop: bool,
}

impl Default for DecoderConfig {
    fn default() -> Self {
        Self {
            video_decoder: default_auto(),
            audio_decoder: default_auto(),
            hw_strategy: default_hw_strategy(),
            allow_frame_drop: true,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FilterConfig {
    #[serde(default = "default_auto")]
    pub deinterlace: String,
    #[serde(default)]
    pub sharpen: f64,
    #[serde(default)]
    pub denoise: f64,
}

impl Default for FilterConfig {
    fn default() -> Self {
        Self {
            deinterlace: default_auto(),
            sharpen: 0.0,
            denoise: 0.0,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RenderConfig {
    #[serde(default = "default_auto")]
    pub backend: String,
    #[serde(default = "default_auto")]
    pub color_space: String,
    #[serde(default = "default_auto")]
    pub scale_algorithm: String,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            backend: default_auto(),
            color_space: default_auto(),
            scale_algorithm: default_auto(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NetworkConfig {
    #[serde(default = "default_buffer_size")]
    pub buffer_size_kb: u32,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u32,
    #[serde(default)]
    pub proxy: String,
    #[serde(default = "default_user_agent")]
    pub user_agent: String,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            buffer_size_kb: default_buffer_size(),
            timeout_seconds: default_timeout(),
            proxy: String::new(),
            user_agent: default_user_agent(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CacheConfig {
    #[serde(default = "default_cache_memory")]
    pub memory_limit_mb: u32,
    #[serde(default)]
    pub disk_cache_path: String,
    #[serde(default = "default_cache_disk")]
    pub disk_cache_limit_mb: u32,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            memory_limit_mb: default_cache_memory(),
            disk_cache_path: String::new(),
            disk_cache_limit_mb: default_cache_disk(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PerformanceConfig {
    #[serde(default)]
    pub decode_threads: u32,
    #[serde(default = "default_auto")]
    pub gpu_selection: String,
    #[serde(default = "default_auto")]
    pub frame_drop_policy: String,
    #[serde(default = "default_preload_frames")]
    pub preload_frames: u32,
}

impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            decode_threads: 0,
            gpu_selection: default_auto(),
            frame_drop_policy: default_auto(),
            preload_frames: default_preload_frames(),
        }
    }
}

// ─── 默认值函数 ──────────────────────────────────────────

fn default_title() -> String {
    "Tao Player".to_string()
}
fn default_width() -> f64 {
    800.0
}
fn default_height() -> f64 {
    800.0
}
fn default_min_width() -> f64 {
    480.0
}
fn default_min_height() -> f64 {
    480.0
}
fn default_true() -> bool {
    true
}
fn default_log_level() -> String {
    "info".to_string()
}
fn default_log_directory() -> String {
    "logs".to_string()
}
fn default_log_prefix() -> String {
    "tao-player".to_string()
}
fn default_retention_days() -> i64 {
    30
}
fn default_cleanup_interval() -> u64 {
    3600
}
fn default_language() -> String {
    "zh-CN".to_string()
}
fn default_theme() -> String {
    "dark".to_string()
}
fn default_volume() -> u32 {
    80
}
fn default_loop_mode() -> String {
    "sequential".to_string()
}
fn default_speed() -> f64 {
    1.0
}
fn default_aspect_ratio() -> String {
    "auto".to_string()
}
fn default_screenshot_path() -> String {
    "screenshots".to_string()
}
fn default_audio_device() -> String {
    "default".to_string()
}
fn default_volume_boost() -> u32 {
    100
}
fn default_encoding() -> String {
    "auto".to_string()
}
fn default_subtitle_font() -> String {
    "default".to_string()
}
fn default_subtitle_size() -> u32 {
    24
}
fn default_subtitle_color() -> String {
    "#ffffff".to_string()
}
fn default_auto() -> String {
    "auto".to_string()
}
fn default_hw_strategy() -> String {
    "prefer-hw".to_string()
}
fn default_buffer_size() -> u32 {
    4096
}
fn default_timeout() -> u32 {
    30
}
fn default_user_agent() -> String {
    "TaoPlayer/0.1".to_string()
}
fn default_cache_memory() -> u32 {
    256
}
fn default_cache_disk() -> u32 {
    1024
}
fn default_preload_frames() -> u32 {
    8
}

fn default_shortcuts() -> HashMap<String, String> {
    let mut m = HashMap::new();
    m.insert("play_pause".into(), "Space".into());
    m.insert("seek_backward".into(), "ArrowLeft".into());
    m.insert("seek_forward".into(), "ArrowRight".into());
    m.insert("volume_up".into(), "ArrowUp".into());
    m.insert("volume_down".into(), "ArrowDown".into());
    m.insert("previous".into(), "PageUp".into());
    m.insert("next".into(), "PageDown".into());
    m.insert("fullscreen".into(), "Enter".into());
    m.insert("open_file".into(), "Ctrl+O".into());
    m.insert("open_url".into(), "Ctrl+U".into());
    m.insert("always_on_top".into(), "Ctrl+T".into());
    m.insert("command_palette".into(), "Ctrl+K".into());
    m.insert("settings".into(), "Ctrl+,".into());
    m
}

// ─── 配置文件操作 ────────────────────────────────────────

/// 加载配置文件, 不存在则创建默认配置
pub fn load_or_create_default(config_path: &Path) -> Result<AppConfig> {
    if config_path.exists() {
        let content = std::fs::read_to_string(config_path)
            .with_context(|| format!("读取配置文件失败: {}", config_path.display()))?;
        let config: AppConfig = toml::from_str(&content)
            .with_context(|| format!("解析配置文件失败: {}", config_path.display()))?;
        Ok(config)
    } else {
        let config = AppConfig::default();
        save_config(config_path, &config)?;
        Ok(config)
    }
}

/// 保存配置到文件
pub fn save_config(config_path: &Path, config: &AppConfig) -> Result<()> {
    if let Some(parent) = config_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("创建配置目录失败: {}", parent.display()))?;
    }
    let content = toml::to_string_pretty(config).context("序列化配置失败")?;
    std::fs::write(config_path, content)
        .with_context(|| format!("写入配置文件失败: {}", config_path.display()))?;
    Ok(())
}

/// 获取可执行文件所在目录(所有相对路径的基准)
pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|pp| pp.to_path_buf()))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
}

/// 获取配置文件路径
///
/// 优先从可执行文件所在目录查找, 其次当前工作目录
pub fn resolve_config_path() -> PathBuf {
    let candidates = [
        Some(exe_dir().join("config.toml")),
        std::env::current_dir().ok().map(|p| p.join("config.toml")),
    ];

    for candidate in candidates.into_iter().flatten() {
        if candidate.exists() {
            return candidate;
        }
    }

    exe_dir().join("config.toml")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.window.title, "Tao Player");
        assert_eq!(config.window.width, 800.0);
        assert_eq!(config.general.language, "zh-CN");
        assert_eq!(config.playback.default_volume, 80);
        assert!(config.video.hw_accel);
        assert!(config.subtitle.auto_load);
        assert_eq!(
            config.shortcuts.bindings.get("play_pause").unwrap(),
            "Space"
        );
        assert_eq!(config.advanced.decoder.hw_strategy, "prefer-hw");
    }

    #[test]
    fn test_load_or_create_default() {
        let dir = TempDir::new().expect("创建临时目录失败");
        let path = dir.path().join("config.toml");

        let config = load_or_create_default(&path).expect("加载配置失败");
        assert_eq!(config.window.title, "Tao Player");
        assert!(path.exists(), "配置文件应被自动创建");

        let config2 = load_or_create_default(&path).expect("再次加载配置失败");
        assert_eq!(config2.window.width, config.window.width);
    }

    #[test]
    fn test_partial_config() {
        let dir = TempDir::new().expect("创建临时目录失败");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
[window]
title = "自定义标题"
width = 1920

[general]
language = "en-US"
"#,
        )
        .expect("写入测试配置失败");

        let config = load_or_create_default(&path).expect("加载部分配置失败");
        assert_eq!(config.window.title, "自定义标题");
        assert_eq!(config.window.width, 1920.0);
        assert_eq!(config.window.height, 800.0, "未指定字段应使用默认值");
        assert_eq!(config.general.language, "en-US");
        assert_eq!(config.general.theme, "dark", "未指定字段应使用默认值");
    }
}
