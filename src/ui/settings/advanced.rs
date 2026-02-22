use super::{section_header, setting_row, setting_toggle};
use crate::app::{Message, SettingsChange};
use crate::config::AppConfig;
use iced::widget::{column, pick_list, slider, text};
use iced::{Element, Padding};

pub fn view(config: &AppConfig) -> Element<'_, Message> {
    column![
        // ─── 解码器 ───
        section_header(t!("settings.advanced.decoder")),
        setting_row(
            t!("settings.advanced.decoder.video"),
            pick_list(
                vec!["auto".to_string()],
                Some(config.advanced.decoder.video_decoder.clone()),
                |v| Message::SettingChanged(SettingsChange::VideoDecoder(v)),
            )
            .into(),
        ),
        setting_row(
            t!("settings.advanced.decoder.audio"),
            pick_list(
                vec!["auto".to_string()],
                Some(config.advanced.decoder.audio_decoder.clone()),
                |v| Message::SettingChanged(SettingsChange::AudioDecoder(v)),
            )
            .into(),
        ),
        setting_row(
            t!("settings.advanced.decoder.hwStrategy"),
            pick_list(
                vec![
                    "prefer-hw".to_string(),
                    "software".to_string(),
                    "force-hw".to_string(),
                ],
                Some(config.advanced.decoder.hw_strategy.clone()),
                |v| Message::SettingChanged(SettingsChange::HwStrategy(v)),
            )
            .into(),
        ),
        setting_toggle(
            t!("settings.advanced.decoder.allowFrameDrop"),
            config.advanced.decoder.allow_frame_drop,
            |v| Message::SettingChanged(SettingsChange::AllowFrameDrop(v)),
        ),
        // ─── 滤镜 ───
        section_header(t!("settings.advanced.filter")),
        setting_row(
            t!("settings.advanced.filter.deinterlace"),
            pick_list(
                vec!["auto".to_string(), "off".to_string()],
                Some(config.advanced.filter.deinterlace.clone()),
                |v| Message::SettingChanged(SettingsChange::Deinterlace(v)),
            )
            .into(),
        ),
        setting_row(
            t!("settings.advanced.filter.sharpen"),
            column![
                slider(0.0..=1.0, config.advanced.filter.sharpen as f32, |v| {
                    Message::SettingChanged(SettingsChange::Sharpen(v as f64))
                })
                .step(0.01)
                .width(200),
                text(format!("{:.2}", config.advanced.filter.sharpen)).size(11),
            ]
            .spacing(4)
            .into(),
        ),
        setting_row(
            t!("settings.advanced.filter.denoise"),
            column![
                slider(0.0..=1.0, config.advanced.filter.denoise as f32, |v| {
                    Message::SettingChanged(SettingsChange::Denoise(v as f64))
                })
                .step(0.01)
                .width(200),
                text(format!("{:.2}", config.advanced.filter.denoise)).size(11),
            ]
            .spacing(4)
            .into(),
        ),
        // ─── 渲染 ───
        section_header(t!("settings.advanced.render")),
        setting_row(
            t!("settings.advanced.render.backend"),
            pick_list(
                vec!["auto".to_string()],
                Some(config.advanced.render.backend.clone()),
                |v| Message::SettingChanged(SettingsChange::RenderBackend(v)),
            )
            .into(),
        ),
        setting_row(
            t!("settings.advanced.render.colorSpace"),
            pick_list(
                vec!["auto".to_string()],
                Some(config.advanced.render.color_space.clone()),
                |v| Message::SettingChanged(SettingsChange::ColorSpace(v)),
            )
            .into(),
        ),
        // ─── 网络 ───
        section_header(t!("settings.advanced.network")),
        setting_row(
            t!("settings.advanced.network.bufferSize"),
            column![
                slider(512..=16384, config.advanced.network.buffer_size_kb, |v| {
                    Message::SettingChanged(SettingsChange::BufferSize(v))
                })
                .width(200),
                text(format!("{} KB", config.advanced.network.buffer_size_kb)).size(11),
            ]
            .spacing(4)
            .into(),
        ),
        setting_row(
            t!("settings.advanced.network.timeout"),
            column![
                slider(5..=120, config.advanced.network.timeout_seconds, |v| {
                    Message::SettingChanged(SettingsChange::Timeout(v))
                })
                .width(200),
                text(format!("{}s", config.advanced.network.timeout_seconds)).size(11),
            ]
            .spacing(4)
            .into(),
        ),
        // ─── 缓存 ───
        section_header(t!("settings.advanced.cache")),
        setting_row(
            t!("settings.advanced.cache.memoryLimit"),
            column![
                slider(64..=1024, config.advanced.cache.memory_limit_mb, |v| {
                    Message::SettingChanged(SettingsChange::MemoryLimit(v))
                })
                .width(200),
                text(format!("{} MB", config.advanced.cache.memory_limit_mb)).size(11),
            ]
            .spacing(4)
            .into(),
        ),
        // ─── 性能 ───
        section_header(t!("settings.advanced.performance")),
        setting_row(
            t!("settings.advanced.performance.decodeThreads"),
            column![
                slider(0..=16, config.advanced.performance.decode_threads, |v| {
                    Message::SettingChanged(SettingsChange::DecodeThreads(v))
                })
                .width(200),
                text(if config.advanced.performance.decode_threads == 0 {
                    t!("settings.advanced.performance.auto").to_string()
                } else {
                    config.advanced.performance.decode_threads.to_string()
                })
                .size(11),
            ]
            .spacing(4)
            .into(),
        ),
        setting_row(
            t!("settings.advanced.performance.preloadFrames"),
            column![
                slider(1..=32, config.advanced.performance.preload_frames, |v| {
                    Message::SettingChanged(SettingsChange::PreloadFrames(v))
                })
                .width(200),
                text(config.advanced.performance.preload_frames.to_string()).size(11),
            ]
            .spacing(4)
            .into(),
        ),
    ]
    .spacing(2)
    .padding(Padding::from([8, 20]))
    .into()
}
