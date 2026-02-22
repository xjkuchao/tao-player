use crate::config::{self, AppConfig};
use tauri::Manager;

/// 获取当前完整配置
#[tauri::command]
pub fn get_settings(app: tauri::AppHandle) -> Result<AppConfig, String> {
    let config = app.state::<std::sync::Mutex<AppConfig>>();
    let config = config.lock().map_err(|e| format!("锁定配置失败: {e}"))?;
    Ok(config.clone())
}

/// 保存完整配置
#[tauri::command]
pub fn save_settings(app: tauri::AppHandle, settings: AppConfig) -> Result<(), String> {
    let config_path = config::resolve_config_path();
    config::save_config(&config_path, &settings).map_err(|e| format!("保存配置失败: {e}"))?;

    let state = app.state::<std::sync::Mutex<AppConfig>>();
    let mut current = state.lock().map_err(|e| format!("锁定配置失败: {e}"))?;
    *current = settings;

    Ok(())
}

/// 重置为默认配置
#[tauri::command]
pub fn reset_settings(app: tauri::AppHandle) -> Result<AppConfig, String> {
    let default_config = AppConfig::default();
    let config_path = config::resolve_config_path();
    config::save_config(&config_path, &default_config)
        .map_err(|e| format!("保存默认配置失败: {e}"))?;

    let state = app.state::<std::sync::Mutex<AppConfig>>();
    let mut current = state.lock().map_err(|e| format!("锁定配置失败: {e}"))?;
    *current = default_config.clone();

    Ok(default_config)
}

/// 导出配置到指定路径
#[tauri::command]
pub fn export_config(app: tauri::AppHandle, path: String) -> Result<(), String> {
    let state = app.state::<std::sync::Mutex<AppConfig>>();
    let config = state.lock().map_err(|e| format!("锁定配置失败: {e}"))?;
    let dest = std::path::Path::new(&path);
    config::save_config(dest, &config).map_err(|e| format!("导出配置失败: {e}"))
}

/// 从指定路径导入配置
#[tauri::command]
pub fn import_config(app: tauri::AppHandle, path: String) -> Result<AppConfig, String> {
    let src = std::path::Path::new(&path);
    let imported = config::load_or_create_default(src).map_err(|e| format!("导入配置失败: {e}"))?;

    let config_path = config::resolve_config_path();
    config::save_config(&config_path, &imported).map_err(|e| format!("保存导入配置失败: {e}"))?;

    let state = app.state::<std::sync::Mutex<AppConfig>>();
    let mut current = state.lock().map_err(|e| format!("锁定配置失败: {e}"))?;
    *current = imported.clone();

    Ok(imported)
}
