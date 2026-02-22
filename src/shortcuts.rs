use crate::app::Message;
use crate::config::ShortcutConfig;
use iced::keyboard;

/// 将 iced 键盘事件映射为应用消息
pub fn match_shortcut(
    key: &keyboard::Key,
    modifiers: &keyboard::Modifiers,
    config: &ShortcutConfig,
) -> Option<Message> {
    let key_str = format_key(key, modifiers)?;

    for (action, binding) in &config.bindings {
        if binding.eq_ignore_ascii_case(&key_str) {
            return action_to_message(action);
        }
    }
    None
}

fn format_key(key: &keyboard::Key, modifiers: &keyboard::Modifiers) -> Option<String> {
    let named = match key {
        keyboard::Key::Named(named) => match named {
            keyboard::key::Named::Space => "Space",
            keyboard::key::Named::Enter => "Enter",
            keyboard::key::Named::ArrowLeft => "ArrowLeft",
            keyboard::key::Named::ArrowRight => "ArrowRight",
            keyboard::key::Named::ArrowUp => "ArrowUp",
            keyboard::key::Named::ArrowDown => "ArrowDown",
            keyboard::key::Named::PageUp => "PageUp",
            keyboard::key::Named::PageDown => "PageDown",
            keyboard::key::Named::Escape => "Escape",
            keyboard::key::Named::F11 => "F11",
            _ => return None,
        },
        keyboard::Key::Character(c) => {
            let c = c.to_uppercase();
            let mut parts = Vec::new();
            if modifiers.control() {
                parts.push("Ctrl");
            }
            if modifiers.alt() {
                parts.push("Alt");
            }
            if modifiers.shift() {
                parts.push("Shift");
            }
            let result = if parts.is_empty() {
                c
            } else {
                format!("{}+{}", parts.join("+"), c)
            };
            return Some(result);
        }
        _ => return None,
    };

    let mut parts = Vec::new();
    if modifiers.control() {
        parts.push("Ctrl");
    }
    if modifiers.alt() {
        parts.push("Alt");
    }
    if modifiers.shift() {
        parts.push("Shift");
    }
    parts.push(named);
    Some(parts.join("+"))
}

fn action_to_message(action: &str) -> Option<Message> {
    match action {
        "play_pause" => Some(Message::TogglePlay),
        "seek_backward" => Some(Message::SeekBackward),
        "seek_forward" => Some(Message::SeekForward),
        "volume_up" => Some(Message::VolumeUp),
        "volume_down" => Some(Message::VolumeDown),
        "previous" => Some(Message::Previous),
        "next" => Some(Message::Next),
        "fullscreen" => Some(Message::ToggleFullscreen),
        "open_file" => Some(Message::OpenFile),
        "open_url" => Some(Message::OpenUrl),
        "always_on_top" => Some(Message::ToggleAlwaysOnTop),
        "command_palette" => Some(Message::ToggleCommandPalette),
        "settings" => Some(Message::ToggleSettings),
        _ => None,
    }
}
