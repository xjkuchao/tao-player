#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
#[macro_use]
mod i18n;
mod app;
mod logging;
mod player;
mod shortcuts;
mod ui;

use config::AppConfig;
use std::path::Path;

fn load_config() -> AppConfig {
    let config_path = config::resolve_config_path();
    match config::load_or_create_default(&config_path) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("加载配置文件失败, 使用默认值: {err}");
            AppConfig::default()
        }
    }
}

fn resolve_log_directory(raw: &str) -> String {
    let path = Path::new(raw);
    if path.is_absolute() {
        return raw.to_string();
    }
    config::exe_dir().join(path).to_string_lossy().to_string()
}

fn main() -> iced::Result {
    let mut app_config = load_config();
    app_config.logging.directory = resolve_log_directory(&app_config.logging.directory);

    if let Err(err) = logging::init(&app_config.logging) {
        eprintln!("初始化日志系统失败: {err}");
    }

    i18n::init(&app_config.general.language);

    tracing::info!(
        "应用启动, 窗口: {}x{}, 语言: {}",
        app_config.window.width,
        app_config.window.height,
        i18n::current_locale()
    );

    app::run(app_config)
}
