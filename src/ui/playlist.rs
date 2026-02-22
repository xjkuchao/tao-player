use super::{BG_SURFACE, SVG_CLOSE, TEXT_PRIMARY, TEXT_SECONDARY};
use crate::app::Message;
use iced::widget::{button, column, container, row, scrollable, space, svg, text};
use iced::{Background, Border, Color, Element, Fill, Padding};

pub const DRAWER_WIDTH: f32 = 280.0;

pub fn view(items: &[String], current_index: Option<usize>) -> Element<'_, Message> {
    let header = row![
        text(t!("playlist.title").to_string())
            .size(15)
            .color(TEXT_PRIMARY),
        space::horizontal(),
        svg_close_button(Message::TogglePlaylist),
    ]
    .align_y(iced::Alignment::Center)
    .padding(Padding::from([12, 16]));

    let item_list: Vec<Element<'_, Message>> = items
        .iter()
        .enumerate()
        .map(|(i, name)| playlist_item(name, current_index == Some(i), i))
        .collect();

    let content = if item_list.is_empty() {
        column![
            header,
            container(
                text(t!("playlist.empty").to_string())
                    .size(13)
                    .color(TEXT_SECONDARY)
            )
            .padding(Padding::from([24, 16]))
            .center_x(Fill),
        ]
    } else {
        column![
            header,
            scrollable(column(item_list).spacing(2).padding(Padding::from([0, 8]))),
        ]
    };

    let add_button = button(
        text(t!("playlist.addFile").to_string())
            .size(13)
            .color(TEXT_PRIMARY)
            .center()
            .width(Fill),
    )
    .width(Fill)
    .on_press(Message::OpenFile)
    .padding(Padding::from([8, 16]))
    .style(|_theme, status| button::Style {
        background: match status {
            button::Status::Hovered => {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08)))
            }
            _ => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.04))),
        },
        text_color: TEXT_PRIMARY,
        border: Border {
            radius: 6.0.into(),
            ..Default::default()
        },
        shadow: Default::default(),
        snap: true,
    });

    let footer = container(add_button).padding(Padding::from([8, 12]));

    container(
        column![content, space::vertical(), footer]
            .width(DRAWER_WIDTH)
            .height(Fill),
    )
    .style(|_theme| container::Style {
        background: Some(Background::Color(BG_SURFACE)),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
            ..Default::default()
        },
        ..Default::default()
    })
    .into()
}

fn playlist_item(name: &str, active: bool, index: usize) -> Element<'_, Message> {
    let display_name = name.rsplit(['/', '\\']).next().unwrap_or(name);

    let color = if active { TEXT_PRIMARY } else { TEXT_SECONDARY };
    let bg = if active {
        Some(Background::Color(Color::from_rgba(
            0.231, 0.510, 0.965, 0.2,
        )))
    } else {
        None
    };

    button(text(display_name).size(13).color(color).width(Fill))
        .width(Fill)
        .on_press(Message::SelectPlaylistItem(index))
        .padding(Padding::from([8, 12]))
        .style(move |_theme, status| button::Style {
            background: match status {
                button::Status::Hovered => {
                    Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08)))
                }
                _ => bg,
            },
            text_color: color,
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            shadow: Default::default(),
            snap: true,
        })
        .into()
}

fn svg_close_button(msg: Message) -> Element<'static, Message> {
    let handle = svg::Handle::from_memory(SVG_CLOSE);
    let icon = svg(handle)
        .width(10)
        .height(10)
        .content_fit(iced::ContentFit::Contain)
        .style(|_theme, _status| svg::Style {
            color: Some(TEXT_SECONDARY),
        });

    button(container(icon).center(28))
        .on_press(msg)
        .padding(0)
        .width(28)
        .height(28)
        .style(|_theme, status| button::Style {
            background: match status {
                button::Status::Hovered => {
                    Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08)))
                }
                _ => None,
            },
            text_color: Color::TRANSPARENT,
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            shadow: Default::default(),
            snap: true,
        })
        .into()
}
