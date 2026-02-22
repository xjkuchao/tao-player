/// 支持的语言列表
pub const AVAILABLE_LOCALES: &[&str] = &["zh-CN", "en-US"];

/// 初始化 i18n, 设置应用语言
pub fn init(language: &str) {
    let locale = if AVAILABLE_LOCALES.contains(&language) {
        language
    } else {
        "zh-CN"
    };
    rust_i18n::set_locale(locale);
    tracing::info!("语言已设置为: {locale}");
}

/// 运行时切换语言
pub fn set_language(language: &str) {
    if AVAILABLE_LOCALES.contains(&language) {
        rust_i18n::set_locale(language);
        tracing::info!("语言已切换为: {language}");
    } else {
        tracing::warn!("不支持的语言: {language}, 保持当前语言");
    }
}
