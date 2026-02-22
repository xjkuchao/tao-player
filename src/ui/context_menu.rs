use super::{TEXT_PRIMARY, TEXT_SECONDARY};
use crate::app::Message;
use iced::widget::{button, column, container, mouse_area, row, space, text};
use iced::{Background, Border, Color, Element, Fill, Padding};

const MENU_WIDTH: f32 = 220.0;

#[derive(Debug, Clone)]
pub enum ContextAction {
    OpenFile,
    OpenUrl,
    TogglePlay,
    ToggleFullscreen,
    ToggleAlwaysOnTop,
    Settings,
    About,
}

struct MenuItem {
    label: String,
    shortcut: &'static str,
    action: ContextAction,
}

fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem {
            label: t!("contextMenu.openFile").to_string(),
            shortcut: "Ctrl+O",
            action: ContextAction::OpenFile,
        },
        MenuItem {
            label: t!("contextMenu.openUrl").to_string(),
            shortcut: "Ctrl+U",
            action: ContextAction::OpenUrl,
        },
        MenuItem {
            label: t!("contextMenu.playPause").to_string(),
            shortcut: "Space",
            action: ContextAction::TogglePlay,
        },
        MenuItem {
            label: t!("contextMenu.fullscreen").to_string(),
            shortcut: "Enter",
            action: ContextAction::ToggleFullscreen,
        },
        MenuItem {
            label: t!("contextMenu.alwaysOnTop").to_string(),
            shortcut: "Ctrl+T",
            action: ContextAction::ToggleAlwaysOnTop,
        },
        MenuItem {
            label: t!("contextMenu.settings").to_string(),
            shortcut: "Ctrl+,",
            action: ContextAction::Settings,
        },
        MenuItem {
            label: t!("contextMenu.about").to_string(),
            shortcut: "",
            action: ContextAction::About,
        },
    ]
}

pub fn view(
    cursor_x: f32,
    cursor_y: f32,
    window_width: f32,
    window_height: f32,
) -> Element<'static, Message> {
    let items = menu_items();
    let item_count = items.len() as f32;
    let menu_height = item_count * 33.0 + 8.0;

    let items: Vec<Element<'static, Message>> = items
        .into_iter()
        .map(|item| menu_item(item.label, item.shortcut, item.action))
        .collect();

    let menu = container(column(items).spacing(2).padding(Padding::from(4)))
        .width(MENU_WIDTH)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(
                0.118, 0.118, 0.118, 0.95,
            ))),
            border: Border {
                radius: 8.0.into(),
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.1),
            },
            ..Default::default()
        });

    let x = if cursor_x + MENU_WIDTH > window_width {
        (cursor_x - MENU_WIDTH).max(0.0)
    } else {
        cursor_x.max(0.0)
    };
    let y = if cursor_y + menu_height > window_height {
        (cursor_y - menu_height).max(0.0)
    } else {
        cursor_y.max(0.0)
    };

    let positioned = column![
        space::Space::new().height(y),
        row![space::Space::new().width(x), menu],
    ];

    mouse_area(
        container(positioned)
            .width(Fill)
            .height(Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                ..Default::default()
            }),
    )
    .on_press(Message::HideContextMenu)
    .into()
}

fn menu_item(
    label: String,
    shortcut: &'static str,
    action: ContextAction,
) -> Element<'static, Message> {
    let label_text = text(label).size(13).color(TEXT_PRIMARY);
    let shortcut_text = text(shortcut).size(11).color(TEXT_SECONDARY);

    let content = row![label_text, space::horizontal(), shortcut_text]
        .align_y(iced::Alignment::Center)
        .padding(Padding::from([0, 8]));

    button(content)
        .width(Fill)
        .on_press(Message::ContextMenuAction(action))
        .padding(Padding::from([6, 8]))
        .style(|_theme, status| button::Style {
            background: match status {
                button::Status::Hovered => Some(Background::Color(Color::from_rgba(
                    0.231, 0.510, 0.965, 0.5,
                ))),
                _ => None,
            },
            text_color: TEXT_PRIMARY,
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            shadow: Default::default(),
            snap: true,
        })
        .into()
}
