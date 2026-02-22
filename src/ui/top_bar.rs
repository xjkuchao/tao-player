use super::{BG_SURFACE, SVG_CLOSE, TEXT_SECONDARY};
use crate::app::Message;
use iced::widget::{button, container, mouse_area, row, space, svg, text};
use iced::{Background, Border, Color, Element, Fill, Padding};

const BAR_HEIGHT: f32 = 36.0;
const BUTTON_SIZE: f32 = 36.0;
const ICON_SIZE: f32 = 12.0;

const SVG_MINIMIZE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><line x1="1.5" y1="6" x2="10.5" y2="6" stroke="white" stroke-width="1.2" stroke-linecap="round"/></svg>"#;

const SVG_MAXIMIZE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><rect x="1.5" y="1.5" width="9" height="9" rx="1.2" fill="none" stroke="white" stroke-width="1.2"/></svg>"#;

const SVG_RESTORE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><rect x="3" y="0.8" width="8" height="8" rx="1.2" fill="none" stroke="white" stroke-width="1.1"/><rect x="0.8" y="3" width="8" height="8" rx="1.2" fill="none" stroke="white" stroke-width="1.1"/></svg>"#;

fn fade_color(c: Color, opacity: f32) -> Color {
    Color {
        a: c.a * opacity,
        ..c
    }
}

pub fn view(title: &str, fullscreen: bool, opacity: f32) -> Element<'_, Message> {
    let title_text = text(title)
        .size(13)
        .color(fade_color(TEXT_SECONDARY, opacity));

    let drag_area = mouse_area(
        container(row![title_text, space::horizontal()].width(Fill))
            .padding(Padding::from([0, 12]))
            .height(BAR_HEIGHT)
            .align_y(iced::Alignment::Center),
    )
    .on_press(Message::DragWindow);

    let icon_color = Color::from_rgba(1.0, 1.0, 1.0, 0.85 * opacity);
    let close_color = Color::from_rgba(1.0, 0.4, 0.4, opacity);

    let minimize = svg_window_button(SVG_MINIMIZE, icon_color, Message::Minimize, opacity);
    let maximize_svg = if fullscreen {
        SVG_RESTORE
    } else {
        SVG_MAXIMIZE
    };
    let maximize = svg_window_button(maximize_svg, icon_color, Message::ToggleMaximize, opacity);
    let close = svg_window_button(SVG_CLOSE, close_color, Message::CloseWindow, opacity);

    let bg = fade_color(BG_SURFACE, opacity);
    container(row![drag_area, minimize, maximize, close].height(BAR_HEIGHT))
        .style(move |_theme| container::Style {
            background: Some(Background::Color(bg)),
            ..Default::default()
        })
        .into()
}

fn svg_window_button(
    svg_data: &'static [u8],
    color: Color,
    msg: Message,
    opacity: f32,
) -> Element<'static, Message> {
    let handle = svg::Handle::from_memory(svg_data);
    let icon = svg(handle)
        .width(ICON_SIZE)
        .height(ICON_SIZE)
        .content_fit(iced::ContentFit::Contain)
        .style(move |_theme, _status| svg::Style { color: Some(color) });

    button(container(icon).center(BUTTON_SIZE))
        .on_press(msg)
        .padding(0)
        .width(BUTTON_SIZE)
        .height(BAR_HEIGHT)
        .style(move |_theme, status| button::Style {
            background: match status {
                button::Status::Hovered => Some(Background::Color(Color::from_rgba(
                    1.0,
                    1.0,
                    1.0,
                    0.08 * opacity,
                ))),
                button::Status::Pressed => Some(Background::Color(Color::from_rgba(
                    1.0,
                    1.0,
                    1.0,
                    0.12 * opacity,
                ))),
                _ => None,
            },
            text_color: Color::TRANSPARENT,
            border: Border::default(),
            shadow: Default::default(),
            snap: true,
        })
        .into()
}
