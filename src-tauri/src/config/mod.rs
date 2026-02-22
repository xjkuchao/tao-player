use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 应用全局配置
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AppConfig {
    #[serde(default)]
    pub window: WindowConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
}

/// 窗口配置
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
    #[serde(default = "default_true")]
    pub decorations: bool,
}

/// 日志配置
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

fn default_title() -> String {
    "Tao Player".to_string()
}
fn default_width() -> f64 {
    1280.0
}
fn default_height() -> f64 {
    720.0
}
fn default_min_width() -> f64 {
    640.0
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

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: default_title(),
            width: default_width(),
            height: default_height(),
            min_width: default_min_width(),
            min_height: default_min_height(),
            center: true,
            decorations: true,
        }
    }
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

    // 未找到则默认在可执行文件目录创建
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
        assert_eq!(config.window.width, 1280.0);
        assert_eq!(config.window.height, 720.0);
        assert!(config.window.center);
        assert_eq!(config.logging.level, "info");
        assert_eq!(config.logging.retention_days, 30);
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
"#,
        )
        .expect("写入测试配置失败");

        let config = load_or_create_default(&path).expect("加载部分配置失败");
        assert_eq!(config.window.title, "自定义标题");
        assert_eq!(config.window.width, 1920.0);
        assert_eq!(config.window.height, 720.0, "未指定字段应使用默认值");
    }
}
