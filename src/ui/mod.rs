pub mod audio_cover;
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

pub const SVG_CLOSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><line x1="2" y1="2" x2="10" y2="10" stroke="white" stroke-width="1.2" stroke-linecap="round"/><line x1="10" y1="2" x2="2" y2="10" stroke="white" stroke-width="1.2" stroke-linecap="round"/></svg>"#;

pub const SVG_CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><polyline points="2,6 5,9 10,3" fill="none" stroke="white" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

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
