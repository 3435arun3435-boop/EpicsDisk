// Prevents extra console window on Windows release & GUI runs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    nexadesk_desktop_lib::run();
}
