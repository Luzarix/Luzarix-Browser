//! The manager executable.

// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    luzarix_browser_manager::run();
}
