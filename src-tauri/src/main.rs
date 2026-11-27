// Venom Victory Launcher — prevents a console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    venom_victory_launcher_lib::run()
}
