pub mod advanced;
pub mod basic;

use super::TEXT_SECONDARY;
use crate::app::Message;
use crate::config::AppConfig;
use iced::widget::{button, column, container, row, scrollable, space, text, toggler};
use iced::{Background, Border, Color, Element, Fill, Padding};

/// 基本设置窗口内容: 左侧"高级设置...", 右侧"重置"+"保存"
pub fn basic_window_view(draft: &AppConfig) -> Element<'_, Message> {
    let content = basic::view(draft);
    let footer = row![
        button(
            text(t!("settings.advancedSettings").to_string())
                .size(13)
                .color(Color::from_rgb(0.45, 0.65, 1.0))
                .center()
        )
        .on_press(Message::SwitchToAdvancedSettings)
        .padding(Padding::from([8, 16]))
        .style(ghost_button_style),
        space::horizontal(),
        button(
            text(t!("settings.reset").to_string())
                .size(13)
                .color(TEXT_SECONDARY)
                .center()
        )
        .on_press(Message::ResetSettings)
        .padding(Padding::from([8, 16]))
        .style(ghost_button_style),
        save_button(),
    ]
    .align_y(iced::Alignment::Center)
    .padding(Padding::from([12, 20]));
    window_shell(content, footer)
}

/// 高级设置窗口内容: 左侧"重置", 右侧"导入"+"导出"+"保存"
pub fn advanced_window_view(draft: &AppConfig) -> Element<'_, Message> {
    let content = advanced::view(draft);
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
        save_button(),
    ]
    .align_y(iced::Alignment::Center)
    .padding(Padding::from([12, 20]));
    window_shell(content, footer)
}

fn save_button<'a>() -> Element<'a, Message> {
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
    })
    .into()
}

fn separator() -> Element<'static, Message> {
    container(space::Space::new())
        .width(Fill)
        .height(1)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08))),
            ..Default::default()
        })
        .into()
}

/// 设置窗口通用外壳: 滚动内容区 + 分隔线 + 底部操作栏
fn window_shell<'a>(
    content: Element<'a, Message>,
    footer: iced::widget::Row<'a, Message>,
) -> Element<'a, Message> {
    container(
        column![scrollable(content).height(Fill), separator(), footer]
            .width(Fill)
            .height(Fill),
    )
    .width(Fill)
    .height(Fill)
    .padding(Padding {
        top: 8.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    })
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb(0.078, 0.078, 0.078))),
        ..Default::default()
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
    container(
        text(title.to_string())
            .size(14)
            .color(Color::from_rgb(0.9, 0.9, 0.9)),
    )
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
