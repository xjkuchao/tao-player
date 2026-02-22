mod config;
mod logging;

use config::AppConfig;
use std::path::Path;
use tauri::Manager;

/// 加载应用配置, 失败时回退默认值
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

/// 将相对日志路径解析为绝对路径(基于可执行文件所在目录)
fn resolve_log_directory(raw: &str) -> String {
    let path = Path::new(raw);
    if path.is_absolute() {
        return raw.to_string();
    }
    config::exe_dir().join(path).to_string_lossy().to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut app_config = load_config();
    app_config.logging.directory = resolve_log_directory(&app_config.logging.directory);

    if let Err(err) = logging::init(&app_config.logging) {
        eprintln!("初始化日志系统失败: {err}");
    }

    let window_config = app_config.window.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(move |app| {
            let win = app.get_webview_window("main").expect("找不到主窗口");

            win.set_title(&window_config.title)?;
            win.set_min_size(Some(tauri::LogicalSize::new(
                window_config.min_width,
                window_config.min_height,
            )))?;
            win.set_decorations(window_config.decorations)?;

            tracing::info!(
                "应用启动完成, 窗口: {}x{}",
                window_config.width,
                window_config.height
            );
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}
