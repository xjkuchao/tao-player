use super::{TEXT_PRIMARY, TEXT_SECONDARY};
use crate::app::Message;
use iced::widget::{
    button, column, container, mouse_area, row, scrollable, space, text, text_input,
};
use iced::{Background, Border, Color, Element, Fill, Padding};

const PALETTE_WIDTH: f32 = 480.0;
const ITEM_HEIGHT: f32 = 36.0;

#[derive(Debug, Clone)]
pub struct PaletteCommand {
    pub label: String,
    pub shortcut: &'static str,
    pub action: Message,
}

pub fn commands() -> Vec<PaletteCommand> {
    vec![
        PaletteCommand {
            label: t!("commandPalette.openFile").to_string(),
            shortcut: "Ctrl+O",
            action: Message::OpenFile,
        },
        PaletteCommand {
            label: t!("commandPalette.openUrl").to_string(),
            shortcut: "Ctrl+U",
            action: Message::OpenUrl,
        },
        PaletteCommand {
            label: t!("commandPalette.playPause").to_string(),
            shortcut: "Space",
            action: Message::TogglePlay,
        },
        PaletteCommand {
            label: t!("commandPalette.fullscreen").to_string(),
            shortcut: "Enter",
            action: Message::ToggleFullscreen,
        },
        PaletteCommand {
            label: t!("commandPalette.alwaysOnTop").to_string(),
            shortcut: "Ctrl+T",
            action: Message::ToggleAlwaysOnTop,
        },
        PaletteCommand {
            label: t!("commandPalette.playlist").to_string(),
            shortcut: "",
            action: Message::TogglePlaylist,
        },
        PaletteCommand {
            label: t!("commandPalette.settings").to_string(),
            shortcut: "Ctrl+,",
            action: Message::ToggleSettings,
        },
    ]
}

pub fn filter_commands(query: &str) -> Vec<PaletteCommand> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return commands();
    }
    commands()
        .into_iter()
        .filter(|cmd| cmd.label.to_lowercase().contains(&query))
        .collect()
}

pub fn view(query: &str, selected_index: usize) -> Element<'_, Message> {
    let filtered = filter_commands(query);

    let placeholder = t!("commandPalette.placeholder").to_string();
    let search_input = text_input(&placeholder, query)
        .on_input(Message::CommandPaletteInput)
        .on_submit(Message::CommandPaletteConfirm)
        .padding(Padding::from([10, 14]))
        .size(14)
        .style(|_theme, _status| text_input::Style {
            background: Background::Color(Color::from_rgb(0.1, 0.1, 0.1)),
            border: Border {
                radius: 0.0.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            icon: TEXT_SECONDARY,
            placeholder: TEXT_SECONDARY,
            value: TEXT_PRIMARY,
            selection: Color::from_rgba(0.231, 0.510, 0.965, 0.3),
        });

    let items: Vec<Element<'_, Message>> = filtered
        .into_iter()
        .enumerate()
        .map(|(i, cmd)| {
            let is_selected = i == selected_index;
            palette_item(cmd.label, cmd.shortcut, cmd.action, is_selected)
        })
        .collect();

    let results = if items.is_empty() {
        column![text(t!("commandPalette.noMatch").to_string())
            .size(13)
            .color(TEXT_SECONDARY)]
        .padding(Padding::from([12, 14]))
    } else {
        column(items).spacing(2).padding(Padding::from(4))
    };

    let palette =
        container(column![search_input, scrollable(results).height(300)].width(PALETTE_WIDTH))
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgba(
                    0.098, 0.098, 0.098, 0.98,
                ))),
                border: Border {
                    radius: 12.0.into(),
                    width: 1.0,
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.1),
                },
                ..Default::default()
            });

    let centered = container(
        column![
            space::vertical(),
            container(palette).center_x(Fill),
            space::vertical(),
            space::vertical(),
        ]
        .align_x(iced::Alignment::Center),
    )
    .width(Fill)
    .height(Fill);

    mouse_area(centered)
        .on_press(Message::HideCommandPalette)
        .into()
}

fn palette_item(
    label: String,
    shortcut: &'static str,
    action: Message,
    selected: bool,
) -> Element<'static, Message> {
    let label_text = text(label).size(13).color(TEXT_PRIMARY);
    let shortcut_text = text(shortcut).size(11).color(TEXT_SECONDARY);

    let content = row![label_text, space::horizontal(), shortcut_text]
        .height(ITEM_HEIGHT)
        .align_y(iced::Alignment::Center)
        .padding(Padding::from([0, 10]));

    let bg = if selected {
        Some(Background::Color(Color::from_rgba(
            0.231, 0.510, 0.965, 0.3,
        )))
    } else {
        None
    };

    button(content)
        .width(Fill)
        .on_press(action)
        .padding(Padding::from([0, 4]))
        .style(move |_theme, status| button::Style {
            background: match status {
                button::Status::Hovered => Some(Background::Color(Color::from_rgba(
                    0.231, 0.510, 0.965, 0.4,
                ))),
                _ => bg,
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
