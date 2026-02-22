use super::{BG_SURFACE, TEXT_PRIMARY, TEXT_SECONDARY};
use crate::app::Message;
use iced::widget::{button, container, mouse_area, row, space, text};
use iced::{Background, Border, Color, Element, Fill, Padding};

const BAR_HEIGHT: f32 = 36.0;
const BUTTON_SIZE: f32 = 36.0;

pub fn view(title: &str, fullscreen: bool) -> Element<'_, Message> {
    let title_text = text(title).size(13).color(TEXT_SECONDARY);

    let drag_area = mouse_area(
        container(row![title_text, space::horizontal()].width(Fill))
            .padding(Padding::from([0, 12]))
            .height(BAR_HEIGHT)
            .align_y(iced::Alignment::Center),
    )
    .on_press(Message::DragWindow);

    let minimize = window_button("\u{2212}", TEXT_PRIMARY, Message::Minimize);
    // 全屏时显示恢复图标, 窗口模式显示最大化图标
    let maximize_icon = if fullscreen { "\u{29C9}" } else { "\u{25A1}" };
    let maximize = window_button(maximize_icon, TEXT_PRIMARY, Message::ToggleMaximize);
    let close = window_button(
        "\u{00D7}",
        Color::from_rgb(1.0, 0.4, 0.4),
        Message::CloseWindow,
    );

    container(row![drag_area, minimize, maximize, close].height(BAR_HEIGHT))
        .style(|_theme| container::Style {
            background: Some(Background::Color(BG_SURFACE)),
            ..Default::default()
        })
        .into()
}

fn window_button(label: &str, color: Color, msg: Message) -> Element<'_, Message> {
    button(
        text(label)
            .size(16)
            .color(color)
            .center()
            .width(BUTTON_SIZE)
            .height(BAR_HEIGHT),
    )
    .on_press(msg)
    .padding(0)
    .width(BUTTON_SIZE)
    .style(move |_theme, status| button::Style {
        background: match status {
            button::Status::Hovered => {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08)))
            }
            button::Status::Pressed => {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.12)))
            }
            _ => None,
        },
        text_color: color,
        border: Border::default(),
        shadow: Default::default(),
        snap: true,
    })
    .into()
}
