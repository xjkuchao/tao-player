use super::format_time;
use crate::app::Message;
use iced::widget::{button, column, container, row, slider, space, svg, text};
use iced::{Background, Border, Color, Element, Fill, Padding};

const BAR_BG: Color = Color::from_rgba(0.12, 0.12, 0.14, 0.75);
const BAR_RADIUS: f32 = 12.0;
const BAR_MAX_WIDTH: f32 = 540.0;

// ── IINA 风格 SVG 图标 (纯白填充) ──

const SVG_PLAY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><polygon points="5,2 21,12 5,22" fill="white"/></svg>"#;

const SVG_PAUSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="4" y="2" width="5.5" height="20" rx="1.2" fill="white"/><rect x="14.5" y="2" width="5.5" height="20" rx="1.2" fill="white"/></svg>"#;

const SVG_BACKWARD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><polygon points="12,4 2,12 12,20" fill="white"/><polygon points="22,4 12,12 22,20" fill="white"/></svg>"#;

const SVG_FORWARD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><polygon points="2,4 12,12 2,20" fill="white"/><polygon points="12,4 22,12 12,20" fill="white"/></svg>"#;

const SVG_VOLUME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M2,8.5 L6,8.5 L11.5,3.5 L11.5,20.5 L6,15.5 L2,15.5 Z" fill="white"/><path d="M15,8 C16.8,9.8 16.8,14.2 15,16" fill="none" stroke="white" stroke-width="1.8" stroke-linecap="round"/><path d="M18,5 C21.5,8.5 21.5,15.5 18,19" fill="none" stroke="white" stroke-width="1.8" stroke-linecap="round"/></svg>"#;

const SVG_VOLUME_LOW: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M2,8.5 L6,8.5 L11.5,3.5 L11.5,20.5 L6,15.5 L2,15.5 Z" fill="white"/><path d="M15,8 C16.8,9.8 16.8,14.2 15,16" fill="none" stroke="white" stroke-width="1.8" stroke-linecap="round"/></svg>"#;

const SVG_MUTE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M2,8.5 L6,8.5 L11.5,3.5 L11.5,20.5 L6,15.5 L2,15.5 Z" fill="white"/><line x1="15.5" y1="8.5" x2="21.5" y2="15.5" stroke="white" stroke-width="1.8" stroke-linecap="round"/><line x1="21.5" y1="8.5" x2="15.5" y2="15.5" stroke="white" stroke-width="1.8" stroke-linecap="round"/></svg>"#;

const SVG_SETTINGS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3" fill="none" stroke="white" stroke-width="1.8"/><path d="M12,1.5 L13.8,4.5 L10.2,4.5 Z" fill="white"/><path d="M12,22.5 L10.2,19.5 L13.8,19.5 Z" fill="white"/><path d="M1.5,12 L4.5,10.2 L4.5,13.8 Z" fill="white"/><path d="M22.5,12 L19.5,13.8 L19.5,10.2 Z" fill="white"/><path d="M4.6,4.6 L7.3,5.7 L5.7,7.3 Z" fill="white"/><path d="M19.4,19.4 L16.7,18.3 L18.3,16.7 Z" fill="white"/><path d="M19.4,4.6 L18.3,7.3 L16.7,5.7 Z" fill="white"/><path d="M4.6,19.4 L5.7,16.7 L7.3,18.3 Z" fill="white"/></svg>"#;

const SVG_PLAYLIST: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="3" y="4.5" width="18" height="2" rx="1" fill="white"/><rect x="3" y="11" width="18" height="2" rx="1" fill="white"/><rect x="3" y="17.5" width="18" height="2" rx="1" fill="white"/></svg>"#;

pub fn view(
    playing: bool,
    current_time: f64,
    duration: f64,
    volume: f32,
    muted: bool,
    opacity: f32,
) -> Element<'static, Message> {
    let progress_ratio = if duration > 0.0 {
        (current_time / duration) as f32
    } else {
        0.0
    };

    // ── 控制行: 音量 | 快退 播放 快进 | 设置 播放列表 ──
    let vol_svg = if muted || volume <= 0.0 {
        SVG_MUTE
    } else if volume < 0.5 {
        SVG_VOLUME_LOW
    } else {
        SVG_VOLUME
    };
    let vol_btn = svg_btn(vol_svg, 18.0, Message::ToggleMute, opacity);

    let display_volume = if muted { 0.0 } else { volume };
    let vol_slider = slider(0.0..=1.0, display_volume, Message::SetVolume)
        .step(0.01)
        .width(70)
        .style(move |_theme, _status| slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(Color::from_rgba(1.0, 1.0, 1.0, opacity)),
                    Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.25 * opacity)),
                ),
                width: 2.5,
                border: Border::default(),
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: 5.0 },
                background: Background::Color(Color::from_rgba(1.0, 1.0, 1.0, opacity)),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        });

    let play_svg = if playing { SVG_PAUSE } else { SVG_PLAY };
    let play_btn = svg_btn(play_svg, 24.0, Message::TogglePlay, opacity);
    let prev_btn = svg_btn(SVG_BACKWARD, 18.0, Message::SeekBackward, opacity);
    let next_btn = svg_btn(SVG_FORWARD, 18.0, Message::SeekForward, opacity);

    let settings_btn = svg_btn(SVG_SETTINGS, 18.0, Message::ToggleSettings, opacity);
    let playlist_btn = svg_btn(SVG_PLAYLIST, 18.0, Message::TogglePlaylist, opacity);

    let volume_section = row![vol_btn, vol_slider]
        .spacing(2)
        .align_y(iced::Alignment::Center);

    let playback_section = row![prev_btn, play_btn, next_btn]
        .spacing(12)
        .align_y(iced::Alignment::Center);

    let right_section = row![settings_btn, playlist_btn]
        .spacing(8)
        .align_y(iced::Alignment::Center);

    let control_row = row![
        volume_section,
        space::horizontal(),
        playback_section,
        space::horizontal(),
        right_section,
    ]
    .align_y(iced::Alignment::Center)
    .padding(Padding::from([0, 4]));

    // ── 进度行: 时间 | 进度条 | 时长 ──
    let time_current = text(format_time(current_time))
        .size(11)
        .color(Color::from_rgba(1.0, 1.0, 1.0, 0.8 * opacity));
    let time_duration =
        text(format_time(duration))
            .size(11)
            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.8 * opacity));

    let progress = slider(0.0..=1.0, progress_ratio, Message::SeekTo)
        .step(0.001)
        .width(Fill)
        .style(move |_theme, _status| slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(Color::from_rgba(1.0, 1.0, 1.0, opacity)),
                    Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.2 * opacity)),
                ),
                width: 2.5,
                border: Border::default(),
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Rectangle {
                    width: 3,
                    border_radius: 1.5.into(),
                },
                background: Background::Color(Color::from_rgba(1.0, 1.0, 1.0, opacity)),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        });

    let progress_row = row![time_current, progress, time_duration]
        .spacing(8)
        .align_y(iced::Alignment::Center);

    // ── 组合 ──
    let bar_content = column![control_row, progress_row]
        .spacing(6)
        .padding(Padding::from([10, 16]));

    let bar_bg = fade_color(BAR_BG, opacity);
    let bar_panel = container(bar_content)
        .max_width(BAR_MAX_WIDTH)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(bar_bg)),
            border: Border {
                radius: BAR_RADIUS.into(),
                ..Default::default()
            },
            ..Default::default()
        });

    container(bar_panel)
        .width(Fill)
        .align_x(iced::Alignment::Center)
        .padding(Padding {
            top: 0.0,
            right: 40.0,
            bottom: 36.0,
            left: 40.0,
        })
        .into()
}

fn fade_color(c: Color, opacity: f32) -> Color {
    Color {
        a: c.a * opacity,
        ..c
    }
}

fn svg_btn(
    svg_data: &'static [u8],
    size: f32,
    msg: Message,
    opacity: f32,
) -> Element<'static, Message> {
    let handle = svg::Handle::from_memory(svg_data);
    let icon = svg(handle)
        .width(size)
        .height(size)
        .content_fit(iced::ContentFit::Contain)
        .style(move |_theme, _status| svg::Style {
            color: Some(Color::from_rgba(1.0, 1.0, 1.0, opacity)),
        });

    let pad = ((size * 1.5 - size) / 2.0).max(2.0);

    button(container(icon).center(size + pad * 2.0))
        .on_press(msg)
        .padding(0)
        .style(move |_theme, _status| button::Style {
            background: None,
            text_color: Color::from_rgba(1.0, 1.0, 1.0, opacity),
            border: Border::default(),
            shadow: Default::default(),
            snap: true,
        })
        .into()
}
