use super::{BG_PRIMARY, TEXT_PRIMARY, TEXT_SECONDARY};
use crate::app::Message;
use iced::widget::{center, column, container, svg, text, Space};
use iced::{gradient, Background, Border, Color, Element, Fill, Padding, Radians};

const COVER_SIZE: f32 = 180.0;
const COVER_RADIUS: f32 = 18.0;
const ICON_SIZE: f32 = 90.0;
const COVER_BG: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.06);

const SVG_MUSIC_NOTE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M46 6 C46 6 46 40 46 40 C44 37 40 35 36 35 C30 35 25 39 25 44 C25 49 30 53 36 53 C42 53 46 49 46 44 L46 18 L54 14 L54 4 Z" fill="white" opacity="0.9"/><path d="M30 14 C30 14 30 46 30 46 C28 43 24 41 20 41 C14 41 9 45 9 50 C9 55 14 59 20 59 C26 59 30 55 30 50 L30 24 L38 20 L38 10 Z" fill="white" opacity="0.55"/></svg>"#;

/// 纯音频播放时的封面+信息视图
pub fn view(title: &str, artist: &str) -> Element<'static, Message> {
    let handle = svg::Handle::from_memory(SVG_MUSIC_NOTE);
    let icon = svg(handle)
        .width(ICON_SIZE)
        .height(ICON_SIZE)
        .content_fit(iced::ContentFit::Contain);

    let cover_box = container(center(icon).width(COVER_SIZE).height(COVER_SIZE)).style(|_theme| {
        container::Style {
            background: Some(Background::Color(COVER_BG)),
            border: Border {
                radius: COVER_RADIUS.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    });

    let title_text = text(title.to_owned()).size(16).color(TEXT_PRIMARY).center();

    let artist_text = text(artist.to_owned())
        .size(13)
        .color(TEXT_SECONDARY)
        .center();

    let content = column![
        cover_box,
        Space::new().height(20),
        title_text,
        Space::new().height(4),
        artist_text,
    ]
    .align_x(iced::Alignment::Center)
    .width(Fill);

    let bg_gradient = gradient::Linear::new(Radians(std::f32::consts::PI))
        .add_stop(0.0, Color::from_rgb(0.06, 0.06, 0.10))
        .add_stop(0.5, Color::from_rgb(0.04, 0.04, 0.06))
        .add_stop(1.0, BG_PRIMARY);

    // 底部留 130px 给控制栏, 顶部留 46px 给标题栏, 内容在剩余区域居中
    container(center(content).width(Fill).height(Fill))
        .width(Fill)
        .height(Fill)
        .padding(Padding {
            top: 46.0,
            right: 24.0,
            bottom: 130.0,
            left: 24.0,
        })
        .style(move |_theme| container::Style {
            background: Some(Background::Gradient(bg_gradient.into())),
            ..Default::default()
        })
        .into()
}
