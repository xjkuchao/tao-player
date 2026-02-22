// 在 Release 模式下禁止 Windows 控制台窗口
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tao_player_lib::run()
}
