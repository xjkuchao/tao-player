pub mod bottom_bar;
pub mod command_palette;
pub mod context_menu;
pub mod playlist;
pub mod settings;
pub mod top_bar;
pub mod video_area;

use iced::Color;

pub const BG_PRIMARY: Color = Color::from_rgb(0.039, 0.039, 0.039);
pub const BG_SURFACE: Color = Color::from_rgba(0.078, 0.078, 0.078, 0.85);
pub const TEXT_PRIMARY: Color = Color::from_rgb(0.894, 0.894, 0.906);
pub const TEXT_SECONDARY: Color = Color::from_rgb(0.631, 0.631, 0.667);
#[allow(dead_code)]
pub const ACCENT: Color = Color::from_rgb(0.231, 0.510, 0.965);

pub fn format_time(seconds: f64) -> String {
    let total = seconds as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}
