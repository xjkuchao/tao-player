use super::{section_header, setting_row, setting_toggle};
use crate::app::{Message, SettingsChange};
use crate::config::AppConfig;
use crate::i18n;
use iced::widget::{column, pick_list, slider, text, text_input};
use iced::{Element, Padding};

pub fn view(config: &AppConfig) -> Element<'_, Message> {
    column![
        // ─── 常规 ───
        section_header(t!("settings.general")),
        setting_row(t!("settings.general.language"), {
            let langs = i18n::available_languages();
            let options: Vec<String> = langs.iter().map(|l| l.name.clone()).collect();
            let selected = langs
                .iter()
                .find(|l| l.code == config.general.language)
                .map(|l| l.name.clone());
            pick_list(options, selected, |name| {
                let code = i18n::available_languages()
                    .iter()
                    .find(|l| l.name == name)
                    .map(|l| l.code.clone())
                    .unwrap_or(name);
                Message::SettingChanged(SettingsChange::Language(code))
            })
            .into()
        },),
        setting_row(
            t!("settings.general.theme"),
            pick_list(
                vec!["dark".to_string(), "light".to_string()],
                Some(config.general.theme.clone()),
                |v| Message::SettingChanged(SettingsChange::Theme(v)),
            )
            .into(),
        ),
        setting_toggle(
            t!("settings.general.checkUpdates"),
            config.general.check_updates,
            |v| { Message::SettingChanged(SettingsChange::CheckUpdates(v)) }
        ),
        // ─── 播放 ───
        section_header(t!("settings.playback")),
        setting_row(
            t!("settings.playback.defaultVolume"),
            column![
                slider(0..=100, config.playback.default_volume, |v| {
                    Message::SettingChanged(SettingsChange::DefaultVolume(v))
                })
                .width(200),
                text(format!("{}%", config.playback.default_volume)).size(11),
            ]
            .spacing(4)
            .into(),
        ),
        setting_toggle(
            t!("settings.playback.autoPlay"),
            config.playback.auto_play,
            |v| { Message::SettingChanged(SettingsChange::AutoPlay(v)) }
        ),
        setting_toggle(
            t!("settings.playback.resumePosition"),
            config.playback.resume_position,
            |v| Message::SettingChanged(SettingsChange::ResumePosition(v)),
        ),
        setting_row(
            t!("settings.playback.loopMode"),
            pick_list(
                vec![
                    "sequential".to_string(),
                    "single".to_string(),
                    "list".to_string(),
                    "shuffle".to_string(),
                ],
                Some(config.playback.loop_mode.clone()),
                |v| Message::SettingChanged(SettingsChange::LoopMode(v)),
            )
            .into(),
        ),
        // ─── 视频 ───
        section_header(t!("settings.video")),
        setting_toggle(t!("settings.video.hwAccel"), config.video.hw_accel, |v| {
            Message::SettingChanged(SettingsChange::HwAccel(v))
        }),
        setting_row(
            t!("settings.video.aspectRatio"),
            pick_list(
                vec![
                    "auto".to_string(),
                    "16:9".to_string(),
                    "4:3".to_string(),
                    "21:9".to_string(),
                ],
                Some(config.video.aspect_ratio.clone()),
                |v| Message::SettingChanged(SettingsChange::AspectRatio(v)),
            )
            .into(),
        ),
        // ─── 音频 ───
        section_header(t!("settings.audio")),
        setting_toggle(
            t!("settings.audio.normalize"),
            config.audio.normalize,
            |v| { Message::SettingChanged(SettingsChange::Normalize(v)) }
        ),
        setting_row(
            t!("settings.audio.volumeBoost"),
            column![
                slider(50..=200, config.audio.volume_boost, |v| {
                    Message::SettingChanged(SettingsChange::VolumeBoost(v))
                })
                .width(200),
                text(format!("{}%", config.audio.volume_boost)).size(11),
            ]
            .spacing(4)
            .into(),
        ),
        // ─── 字幕 ───
        section_header(t!("settings.subtitle")),
        setting_toggle(
            t!("settings.subtitle.autoLoad"),
            config.subtitle.auto_load,
            |v| { Message::SettingChanged(SettingsChange::AutoLoadSubtitle(v)) }
        ),
        setting_row(
            t!("settings.subtitle.encoding"),
            pick_list(
                vec![
                    "auto".to_string(),
                    "UTF-8".to_string(),
                    "GBK".to_string(),
                    "Big5".to_string(),
                ],
                Some(config.subtitle.encoding.clone()),
                |v| Message::SettingChanged(SettingsChange::Encoding(v)),
            )
            .into(),
        ),
        setting_row(
            t!("settings.subtitle.fontSize"),
            column![
                slider(12..=48, config.subtitle.font_size, |v| {
                    Message::SettingChanged(SettingsChange::FontSize(v))
                })
                .width(200),
                text(format!("{}px", config.subtitle.font_size)).size(11),
            ]
            .spacing(4)
            .into(),
        ),
        // ─── 快捷键 ───
        section_header(t!("settings.shortcuts")),
        shortcut_display(&config.shortcuts.bindings),
    ]
    .spacing(2)
    .padding(Padding::from([8, 20]))
    .into()
}

fn shortcut_display(bindings: &std::collections::HashMap<String, String>) -> Element<'_, Message> {
    let mut sorted: Vec<_> = bindings.iter().collect();
    sorted.sort_by_key(|(k, _)| k.as_str());

    let items: Vec<Element<'_, Message>> = sorted
        .into_iter()
        .map(|(action, key)| {
            setting_row(
                action_label(action),
                text_input("", key)
                    .padding(Padding::from([4, 8]))
                    .size(12)
                    .width(120)
                    .into(),
            )
        })
        .collect();

    column(items).spacing(2).into()
}

fn action_label(action: &str) -> String {
    match action {
        "play_pause" => t!("shortcuts.playPause"),
        "seek_backward" => t!("shortcuts.seekBackward"),
        "seek_forward" => t!("shortcuts.seekForward"),
        "volume_up" => t!("shortcuts.volumeUp"),
        "volume_down" => t!("shortcuts.volumeDown"),
        "previous" => t!("shortcuts.previous"),
        "next" => t!("shortcuts.next"),
        "fullscreen" => t!("shortcuts.fullscreen"),
        "open_file" => t!("shortcuts.openFile"),
        "open_url" => t!("shortcuts.openUrl"),
        "always_on_top" => t!("shortcuts.alwaysOnTop"),
        "command_palette" => t!("shortcuts.commandPalette"),
        "settings" => t!("shortcuts.settings"),
        _ => return action.to_string(),
    }
    .to_string()
}
