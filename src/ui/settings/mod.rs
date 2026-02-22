pub mod advanced;
pub mod basic;

use super::{SVG_CLOSE, TEXT_PRIMARY, TEXT_SECONDARY};
use crate::app::Message;
use crate::config::AppConfig;
use iced::widget::{
    button, column, container, mouse_area, row, scrollable, space, svg, text, toggler,
};
use iced::{Background, Border, Color, Element, Fill, Padding};

const PANEL_WIDTH: f32 = 560.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Basic,
    Advanced,
}

pub fn view<'a>(draft: &'a AppConfig, tab: SettingsTab) -> Element<'a, Message> {
    let header = row![
        text(t!("settings.title").to_string())
            .size(18)
            .color(TEXT_PRIMARY),
        space::horizontal(),
        svg_close_button(Message::HideSettings),
    ]
    .align_y(iced::Alignment::Center)
    .padding(Padding::from([16, 20]));

    let tabs = row![
        tab_button(
            t!("settings.tabBasic").to_string(),
            tab == SettingsTab::Basic,
            SettingsTab::Basic,
        ),
        tab_button(
            t!("settings.tabAdvanced").to_string(),
            tab == SettingsTab::Advanced,
            SettingsTab::Advanced,
        ),
    ]
    .spacing(4)
    .padding(Padding::from([0, 20]));

    let content = match tab {
        SettingsTab::Basic => basic::view(draft),
        SettingsTab::Advanced => advanced::view(draft),
    };

    let footer = row![
        button(
            text(t!("settings.reset").to_string())
                .size(13)
                .color(TEXT_SECONDARY)
                .center()
        )
        .on_press(Message::ResetSettings)
        .padding(Padding::from([8, 16]))
        .style(ghost_button_style),
        space::horizontal(),
        button(
            text(t!("settings.import").to_string())
                .size(13)
                .color(TEXT_SECONDARY)
                .center()
        )
        .on_press(Message::ImportConfig)
        .padding(Padding::from([8, 16]))
        .style(ghost_button_style),
        button(
            text(t!("settings.export").to_string())
                .size(13)
                .color(TEXT_SECONDARY)
                .center()
        )
        .on_press(Message::ExportConfig)
        .padding(Padding::from([8, 16]))
        .style(ghost_button_style),
        button(
            text(t!("settings.save").to_string())
                .size(13)
                .color(Color::WHITE)
                .center()
                .width(60),
        )
        .on_press(Message::SaveSettings)
        .padding(Padding::from([8, 16]))
        .style(|_theme, status| button::Style {
            background: Some(Background::Color(match status {
                button::Status::Hovered => Color::from_rgb(0.28, 0.55, 0.97),
                button::Status::Pressed => Color::from_rgb(0.18, 0.45, 0.87),
                _ => Color::from_rgb(0.231, 0.510, 0.965),
            })),
            text_color: Color::WHITE,
            border: Border {
                radius: 6.0.into(),
                ..Default::default()
            },
            shadow: Default::default(),
            snap: true,
        }),
    ]
    .align_y(iced::Alignment::Center)
    .padding(Padding::from([12, 20]));

    let panel = container(
        column![header, tabs, scrollable(content).height(Fill), footer]
            .width(PANEL_WIDTH)
            .height(500),
    )
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(
            0.078, 0.078, 0.078, 0.98,
        ))),
        border: Border {
            radius: 12.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.1),
        },
        ..Default::default()
    });

    let centered = container(panel).width(Fill).height(Fill).center(Fill);

    mouse_area(centered).on_press(Message::HideSettings).into()
}

fn tab_button(label: String, active: bool, tab: SettingsTab) -> Element<'static, Message> {
    let color = if active { TEXT_PRIMARY } else { TEXT_SECONDARY };
    let bg = if active {
        Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08)))
    } else {
        None
    };

    button(text(label).size(13).color(color).center())
        .on_press(Message::SettingsTabChanged(tab))
        .padding(Padding::from([6, 14]))
        .style(move |_theme, status| button::Style {
            background: match status {
                button::Status::Hovered => {
                    Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.1)))
                }
                _ => bg,
            },
            text_color: color,
            border: Border {
                radius: 6.0.into(),
                ..Default::default()
            },
            shadow: Default::default(),
            snap: true,
        })
        .into()
}

fn ghost_button_style(_theme: &iced::Theme, status: button::Status) -> button::Style {
    button::Style {
        background: match status {
            button::Status::Hovered => {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08)))
            }
            _ => None,
        },
        text_color: TEXT_SECONDARY,
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.1),
        },
        shadow: Default::default(),
        snap: true,
    }
}

// ─── 通用设置控件 ────────────────────────────────────────

pub fn section_header(title: impl ToString) -> Element<'static, Message> {
    container(text(title.to_string()).size(14).color(TEXT_PRIMARY))
        .padding(Padding {
            top: 12.0,
            right: 0.0,
            bottom: 6.0,
            left: 0.0,
        })
        .into()
}

pub fn setting_row<'a>(
    label: impl ToString,
    control: Element<'a, Message>,
) -> Element<'a, Message> {
    row![
        text(label.to_string())
            .size(13)
            .color(TEXT_SECONDARY)
            .width(160),
        control,
    ]
    .align_y(iced::Alignment::Center)
    .spacing(12)
    .padding(Padding::from([4, 0]))
    .into()
}

pub fn setting_toggle<'a>(
    label: impl ToString,
    value: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    setting_row(
        label.to_string(),
        toggler(value).on_toggle(on_toggle).size(18).into(),
    )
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
