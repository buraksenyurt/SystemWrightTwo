//! System Wright II desktop app.
//!
//! A Tauri 2 window around the web UI. The built page (`crates/web/dist`:
//! the WebAssembly game core, Blockly and the chapter) is embedded in the
//! executable, so the game opens and plays without a network connection.

// No console window next to the game in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("the Tauri application failed to start");
}
