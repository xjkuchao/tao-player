use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

/// 语言信息
#[derive(Debug, Clone)]
pub struct LanguageInfo {
    pub code: String,
    pub name: String,
}

struct I18nState {
    current_locale: String,
    translations: HashMap<String, HashMap<String, String>>,
    languages: Vec<LanguageInfo>,
}

static STATE: OnceLock<RwLock<I18nState>> = OnceLock::new();

// ── 内嵌翻译(编译时写入二进制, 单文件即可运行) ──

const EMBEDDED_EN_US: &str = include_str!("../locales/en-US.json");
const EMBEDDED_ZH_CN: &str = include_str!("../locales/zh-CN.json");

// ── 外置语言文件元数据字段 ──

const MAGIC_FIELD: &str = "_tao_i18n";
const LOCALE_FIELD: &str = "_locale";
const LOCALE_NAME_FIELD: &str = "_locale_name";
const FALLBACK_LOCALE: &str = "en-US";

/// t!() 宏: 根据当前语言查找翻译文本
#[macro_export]
macro_rules! t {
    ($key:expr) => {
        $crate::i18n::translate($key)
    };
}

/// 获取 locales 目录路径(可执行文件同目录下的 locales/)
fn locales_dir() -> std::path::PathBuf {
    let exe_locales = crate::config::exe_dir().join("locales");
    if exe_locales.is_dir() {
        return exe_locales;
    }
    if let Ok(cwd) = std::env::current_dir() {
        let cwd_locales = cwd.join("locales");
        if cwd_locales.is_dir() {
            return cwd_locales;
        }
    }
    exe_locales
}

/// 初始化 i18n 系统
///
/// 1. 加载内嵌的 en-US 和 zh-CN
/// 2. 扫描外部 locales 目录加载额外语言
/// 3. 用 en-US 补全所有语言的缺失字段
pub fn init(language: &str) {
    let mut translations: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut languages: Vec<LanguageInfo> = Vec::new();

    // ── 步骤 1: 加载内嵌翻译 ──
    if let Ok(map) = parse_flat_json(EMBEDDED_EN_US) {
        tracing::info!("加载内嵌语言: English (en-US, {} 条翻译)", map.len());
        translations.insert("en-US".to_string(), map);
        languages.push(LanguageInfo {
            code: "en-US".to_string(),
            name: "English".to_string(),
        });
    }
    if let Ok(map) = parse_flat_json(EMBEDDED_ZH_CN) {
        tracing::info!("加载内嵌语言: 简体中文 (zh-CN, {} 条翻译)", map.len());
        translations.insert("zh-CN".to_string(), map);
        languages.push(LanguageInfo {
            code: "zh-CN".to_string(),
            name: "简体中文".to_string(),
        });
    }

    // ── 步骤 2: 扫描外部语言文件 ──
    let dir = locales_dir();
    if dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_none_or(|e| e != "json") {
                    continue;
                }
                match load_external_language_file(&path) {
                    Ok((info, map)) => {
                        if translations.contains_key(&info.code) {
                            tracing::debug!(
                                "外部语言 {} ({}) 与内嵌语言冲突, 跳过",
                                info.name,
                                info.code
                            );
                            continue;
                        }
                        tracing::info!(
                            "加载外部语言: {} ({}, {} 条翻译)",
                            info.name,
                            info.code,
                            map.len()
                        );
                        translations.insert(info.code.clone(), map);
                        languages.push(info);
                    }
                    Err(reason) => {
                        tracing::debug!("跳过文件 {}: {reason}", path.display());
                    }
                }
            }
        }
    }

    // ── 步骤 3: 用 en-US 补全缺失字段 ──
    if let Some(fallback) = translations.get(FALLBACK_LOCALE).cloned() {
        for (code, map) in translations.iter_mut() {
            if code == FALLBACK_LOCALE {
                continue;
            }
            for (key, value) in &fallback {
                map.entry(key.clone()).or_insert_with(|| value.clone());
            }
        }
    }

    // 排序: zh-CN, en-US 置顶, 其余按代码字母序
    languages.sort_by(|a, b| {
        let priority = |code: &str| -> u8 {
            match code {
                "zh-CN" => 0,
                "en-US" => 1,
                _ => 2,
            }
        };
        priority(&a.code)
            .cmp(&priority(&b.code))
            .then(a.code.cmp(&b.code))
    });

    let locale = if translations.contains_key(language) {
        language.to_string()
    } else {
        FALLBACK_LOCALE.to_string()
    };

    tracing::info!("语言已设置为: {locale}");

    let _ = STATE.set(RwLock::new(I18nState {
        current_locale: locale,
        translations,
        languages,
    }));
}

/// 解析纯翻译 JSON(内嵌文件用, 无元数据字段)
fn parse_flat_json(json_str: &str) -> Result<HashMap<String, String>, String> {
    let json: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| format!("JSON 解析失败: {e}"))?;
    let obj = json
        .as_object()
        .ok_or_else(|| "不是 JSON 对象".to_string())?;
    let mut map = HashMap::new();
    for (key, value) in obj {
        if let Some(s) = value.as_str() {
            map.insert(key.clone(), s.to_string());
        }
    }
    Ok(map)
}

/// 加载并验证外部语言文件(必须含 _tao_i18n / _locale / _locale_name)
fn load_external_language_file(
    path: &Path,
) -> Result<(LanguageInfo, HashMap<String, String>), String> {
    let content = fs::read_to_string(path).map_err(|e| format!("读取失败: {e}"))?;

    let json: serde_json::Value =
        serde_json::from_str(&content).map_err(|e| format!("JSON 解析失败: {e}"))?;

    let obj = json
        .as_object()
        .ok_or_else(|| "不是 JSON 对象".to_string())?;

    if !obj.contains_key(MAGIC_FIELD) {
        return Err(format!("缺少标识字段 {MAGIC_FIELD}, 不是语言文件"));
    }

    let code = obj
        .get(LOCALE_FIELD)
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("缺少 {LOCALE_FIELD} 字段"))?
        .to_string();

    let name = obj
        .get(LOCALE_NAME_FIELD)
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("缺少 {LOCALE_NAME_FIELD} 字段"))?
        .to_string();

    let mut map = HashMap::new();
    for (key, value) in obj {
        if key.starts_with('_') {
            continue;
        }
        if let Some(s) = value.as_str() {
            map.insert(key.clone(), s.to_string());
        }
    }

    Ok((LanguageInfo { code, name }, map))
}

/// 翻译文本, 找不到时返回 key 本身
pub fn translate(key: &str) -> String {
    let state = match STATE.get() {
        Some(s) => s,
        None => return key.to_string(),
    };
    let guard = match state.read() {
        Ok(g) => g,
        Err(_) => return key.to_string(),
    };

    if let Some(map) = guard.translations.get(&guard.current_locale) {
        if let Some(value) = map.get(key) {
            return value.clone();
        }
    }

    if guard.current_locale != FALLBACK_LOCALE {
        if let Some(map) = guard.translations.get(FALLBACK_LOCALE) {
            if let Some(value) = map.get(key) {
                return value.clone();
            }
        }
    }

    key.to_string()
}

/// 运行时切换语言
pub fn set_language(code: &str) {
    if let Some(state) = STATE.get() {
        if let Ok(mut guard) = state.write() {
            if guard.translations.contains_key(code) {
                guard.current_locale = code.to_string();
                tracing::info!("语言已切换为: {code}");
            } else {
                tracing::warn!("不支持的语言: {code}");
            }
        }
    }
}

/// 获取当前语言代码
pub fn current_locale() -> String {
    STATE
        .get()
        .and_then(|s| s.read().ok())
        .map(|g| g.current_locale.clone())
        .unwrap_or_else(|| FALLBACK_LOCALE.to_string())
}

/// 获取所有可用语言列表
pub fn available_languages() -> Vec<LanguageInfo> {
    STATE
        .get()
        .and_then(|s| s.read().ok())
        .map(|g| g.languages.clone())
        .unwrap_or_default()
}
