//! The player's progress, settings and chapter stopwatches in `localStorage`.
//!
//! The desktop app's WebView keeps `localStorage` in the app's data folder,
//! so they outlive the window. The save's format and rules live in
//! [`SaveGame`], the settings' in [`Settings`], the stopwatches' in
//! [`Stopwatches`]; this module only reads and writes the strings. Without
//! storage (blocked, full) the game still plays, it just does not remember.

use game_core::SaveGame;

use crate::settings::Settings;
use crate::timer::Stopwatches;

/// The key the save is stored under.
const SAVE_KEY: &str = "systemwright.save";

/// The key the settings are stored under, apart from the save so that
/// resetting progress keeps them.
const SETTINGS_KEY: &str = "systemwright.settings";

/// The key the chapters' stopwatches are stored under. They change every
/// second, so they stay out of the save that every move rewrites.
const TIMERS_KEY: &str = "systemwright.timers";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn read(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

fn write(key: &str, value: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(key, value);
    }
}

/// The saved progress, or an empty save.
pub fn load() -> SaveGame {
    read(SAVE_KEY).map_or_else(SaveGame::default, |json| SaveGame::from_json(&json))
}

/// Writes `save`, replacing the previous one. Failures are ignored.
pub fn store(save: &SaveGame) {
    write(SAVE_KEY, &save.to_json());
}

/// The saved settings, or the defaults.
pub fn load_settings() -> Settings {
    read(SETTINGS_KEY).map_or_else(Settings::default, |json| Settings::from_json(&json))
}

/// Writes `settings`. Failures are ignored.
pub fn store_settings(settings: &Settings) {
    write(SETTINGS_KEY, &settings.to_json());
}

/// The stored stopwatches, or none.
pub fn load_timers() -> Stopwatches {
    read(TIMERS_KEY).map_or_else(Stopwatches::default, |json| Stopwatches::from_json(&json))
}

/// Writes `timers`. Failures are ignored.
pub fn store_timers(timers: &Stopwatches) {
    write(TIMERS_KEY, &timers.to_json());
}
