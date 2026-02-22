use super::{SVG_CHECK, TEXT_PRIMARY, TEXT_SECONDARY};
use crate::app::Message;
use crate::i18n;
use iced::widget::{button, column, container, mouse_area, row, space, stack, svg, text};
use iced::{Background, Border, Color, Element, Fill, Padding};

const MENU_WIDTH: f32 = 220.0;
const SUBMENU_WIDTH: f32 = 180.0;
const ITEM_HEIGHT: f32 = 33.0;
const SEPARATOR_HEIGHT: f32 = 9.0;
const MENU_ITEM_COUNT: f32 = 7.0;
const COLUMN_SPACING: f32 = 2.0;
const COLUMN_PADDING: f32 = 4.0;

/// 精确计算主菜单高度: 7 items + separator + lang trigger + 间距 + 内边距
fn compute_main_menu_height() -> f32 {
    let child_count = MENU_ITEM_COUNT + 2.0;
    MENU_ITEM_COUNT * ITEM_HEIGHT
        + SEPARATOR_HEIGHT
        + ITEM_HEIGHT
        + (child_count - 1.0) * COLUMN_SPACING
        + COLUMN_PADDING * 2.0
}

/// 菜单布局几何信息, 用于鼠标位置命中测试
pub struct MenuGeometry {
    pub menu_x: f32,
    pub menu_width: f32,
    pub lang_trigger_top: f32,
    pub lang_trigger_bottom: f32,
    pub submenu_x: f32,
    pub submenu_y: f32,
    pub submenu_width: f32,
    pub submenu_height: f32,
}

/// 计算菜单和子菜单的布局位置, 供 CursorMoved 做命中测试
pub fn compute_geometry(
    cursor_x: f32,
    cursor_y: f32,
    window_width: f32,
    window_height: f32,
) -> MenuGeometry {
    let main_menu_height = compute_main_menu_height();

    let x = if cursor_x + MENU_WIDTH > window_width {
        (cursor_x - MENU_WIDTH).max(0.0)
    } else {
        cursor_x.max(0.0)
    };
    let y = if cursor_y + main_menu_height > window_height {
        (cursor_y - main_menu_height).max(0.0)
    } else {
        cursor_y.max(0.0)
    };

    // "切换语言" 在 column 中的 y 偏移:
    // padding(4) + 7 items * (ITEM_HEIGHT + spacing) + separator(SEPARATOR_HEIGHT) + spacing
    let lang_trigger_y_offset = COLUMN_PADDING
        + MENU_ITEM_COUNT * (ITEM_HEIGHT + COLUMN_SPACING)
        + SEPARATOR_HEIGHT
        + COLUMN_SPACING;
    let lang_trigger_top = y + lang_trigger_y_offset;
    let lang_trigger_bottom = lang_trigger_top + ITEM_HEIGHT;

    // 子菜单位置(与 view() 中相同的计算)
    let lang_count = i18n::available_languages().len() as f32;
    let submenu_height = lang_count * ITEM_HEIGHT + (lang_count - 1.0) * 2.0 + 8.0;

    let sub_x = if x + MENU_WIDTH + SUBMENU_WIDTH > window_width {
        (x - SUBMENU_WIDTH + 4.0).max(0.0)
    } else {
        x + MENU_WIDTH - 4.0
    };

    let lang_item_y = y + main_menu_height - ITEM_HEIGHT - 4.0;
    let sub_y = if lang_item_y + submenu_height > window_height {
        (window_height - submenu_height).max(0.0)
    } else {
        lang_item_y
    };

    MenuGeometry {
        menu_x: x,
        menu_width: MENU_WIDTH,
        lang_trigger_top,
        lang_trigger_bottom,
        submenu_x: sub_x,
        submenu_y: sub_y,
        submenu_width: SUBMENU_WIDTH,
        submenu_height,
    }
}

const SVG_CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><polyline points="4,2 8,6 4,10" fill="none" stroke="white" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

#[derive(Debug, Clone)]
pub enum ContextAction {
    OpenFile,
    OpenUrl,
    TogglePlay,
    ToggleFullscreen,
    ToggleAlwaysOnTop,
    Settings,
    About,
    ChangeLanguage(String),
}

struct MenuItem {
    label: String,
    shortcut: &'static str,
    action: ContextAction,
}

fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem {
            label: t!("contextMenu.openFile"),
            shortcut: "Ctrl+O",
            action: ContextAction::OpenFile,
        },
        MenuItem {
            label: t!("contextMenu.openUrl"),
            shortcut: "Ctrl+U",
            action: ContextAction::OpenUrl,
        },
        MenuItem {
            label: t!("contextMenu.playPause"),
            shortcut: "Space",
            action: ContextAction::TogglePlay,
        },
        MenuItem {
            label: t!("contextMenu.fullscreen"),
            shortcut: "Enter",
            action: ContextAction::ToggleFullscreen,
        },
        MenuItem {
            label: t!("contextMenu.alwaysOnTop"),
            shortcut: "Ctrl+T",
            action: ContextAction::ToggleAlwaysOnTop,
        },
        MenuItem {
            label: t!("contextMenu.settings"),
            shortcut: "Ctrl+,",
            action: ContextAction::Settings,
        },
        MenuItem {
            label: t!("contextMenu.about"),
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
    lang_submenu_visible: bool,
) -> Element<'static, Message> {
    let base_items = menu_items();
    let main_menu_height = compute_main_menu_height();

    let mut items: Vec<Element<'static, Message>> = base_items
        .into_iter()
        .map(|item| menu_item(item.label, item.shortcut, item.action))
        .collect();

    items.push(separator());
    items.push(language_trigger_item());

    let menu = container(
        column(items)
            .spacing(COLUMN_SPACING)
            .padding(Padding::from(COLUMN_PADDING as u16)),
    )
    .width(MENU_WIDTH)
    .style(panel_style);

    // 主菜单定位
    let x = if cursor_x + MENU_WIDTH > window_width {
        (cursor_x - MENU_WIDTH).max(0.0)
    } else {
        cursor_x.max(0.0)
    };
    let y = if cursor_y + main_menu_height > window_height {
        (cursor_y - main_menu_height).max(0.0)
    } else {
        cursor_y.max(0.0)
    };

    let main_layer = column![
        space::Space::new().height(y),
        row![space::Space::new().width(x), menu],
    ];

    let content: Element<'static, Message> = if lang_submenu_visible {
        let languages = i18n::available_languages();
        let current_locale = i18n::current_locale();

        let lang_items: Vec<Element<'static, Message>> = languages
            .iter()
            .map(|lang| language_item(&lang.name, &lang.code, lang.code == current_locale))
            .collect();

        let lang_count = lang_items.len() as f32;
        let submenu_height = lang_count * ITEM_HEIGHT + (lang_count - 1.0) * 2.0 + 8.0;

        let submenu = container(
            column(lang_items)
                .spacing(COLUMN_SPACING)
                .padding(Padding::from(COLUMN_PADDING as u16)),
        )
        .width(SUBMENU_WIDTH)
        .style(panel_style);

        // 子菜单水平方向: 优先在主菜单右侧, 空间不足则左侧
        let sub_x = if x + MENU_WIDTH + SUBMENU_WIDTH > window_width {
            (x - SUBMENU_WIDTH + 4.0).max(0.0)
        } else {
            x + MENU_WIDTH - 4.0
        };

        // 子菜单垂直方向: 与 "切换语言" 项对齐(最后一项)
        let lang_item_y = y + main_menu_height - ITEM_HEIGHT - 4.0;
        let sub_y = if lang_item_y + submenu_height > window_height {
            (window_height - submenu_height).max(0.0)
        } else {
            lang_item_y
        };

        let sub_layer = column![
            space::Space::new().height(sub_y),
            row![space::Space::new().width(sub_x), submenu],
        ];

        stack![main_layer, sub_layer].into()
    } else {
        main_layer.into()
    };

    mouse_area(
        container(content)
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

fn panel_style(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(
            0.118, 0.118, 0.118, 0.95,
        ))),
        border: Border {
            radius: 8.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.1),
        },
        ..Default::default()
    }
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
        .height(ITEM_HEIGHT)
        .on_press(Message::ContextMenuAction(action))
        .padding(Padding::from([6, 8]))
        .style(item_button_style)
        .into()
}

fn separator() -> Element<'static, Message> {
    container(
        container(space::Space::new())
            .width(Fill)
            .height(1)
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.1))),
                ..Default::default()
            }),
    )
    .height(SEPARATOR_HEIGHT)
    .padding(Padding::from([4, 12]))
    .into()
}

/// "切换语言 >" 触发项, hover 时通过 CursorMoved 命中测试展开子菜单
fn language_trigger_item() -> Element<'static, Message> {
    let label_text = text(t!("contextMenu.language"))
        .size(13)
        .color(TEXT_PRIMARY);

    let handle = svg::Handle::from_memory(SVG_CHEVRON_RIGHT);
    let arrow = svg(handle)
        .width(10)
        .height(10)
        .content_fit(iced::ContentFit::Contain)
        .style(|_theme, _status| svg::Style {
            color: Some(TEXT_SECONDARY),
        });

    let content = row![label_text, space::horizontal(), arrow]
        .align_y(iced::Alignment::Center)
        .padding(Padding::from([0, 8]));

    button(content)
        .width(Fill)
        .height(ITEM_HEIGHT)
        .on_press(Message::ContextMenuShowLangSubmenu)
        .padding(Padding::from([6, 8]))
        .style(item_button_style)
        .into()
}

fn language_item(name: &str, code: &str, is_current: bool) -> Element<'static, Message> {
    let check_icon: Element<'static, Message> = if is_current {
        let handle = svg::Handle::from_memory(SVG_CHECK);
        svg(handle)
            .width(12)
            .height(12)
            .content_fit(iced::ContentFit::Contain)
            .style(|_theme, _status| svg::Style {
                color: Some(TEXT_PRIMARY),
            })
            .into()
    } else {
        space::Space::new().width(12).height(12).into()
    };

    let label_text = text(name.to_owned()).size(13).color(TEXT_PRIMARY);

    let content = row![check_icon, label_text]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .padding(Padding::from([0, 8]));

    let action = ContextAction::ChangeLanguage(code.to_string());

    button(content)
        .width(Fill)
        .height(ITEM_HEIGHT)
        .on_press(Message::ContextMenuAction(action))
        .padding(Padding::from([6, 8]))
        .style(item_button_style)
        .into()
}

fn item_button_style(_theme: &iced::Theme, status: button::Status) -> button::Style {
    button::Style {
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
    }
}
