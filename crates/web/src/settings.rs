//! The settings page and the settings it edits: theme, case text
//! size, hint highlighting, the chapter timer, and resetting progress.
//!
//! Settings are stored apart from the save (see [`storage`](crate::storage))
//! and applied to the page as attributes on `<html>`: `data-theme` (absent:
//! follow the system) and `data-case-size` (absent: normal). `style.css`
//! and the Blockly adapter read those.

use game_core::SaveGame;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::timer::Stopwatches;
use crate::{AppState, focus_on_load, storage};

/// Colour theme.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Follow the operating system.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// Font size of the case text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CaseSize {
    /// Smaller than the rest of the page.
    Small,
    /// The page's size.
    #[default]
    Normal,
    /// Larger.
    Large,
    /// Largest.
    XLarge,
}

/// Everything the settings page changes. Missing or unknown fields fall
/// back to their defaults, so an old or broken value never stops the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Colour theme.
    pub theme: Theme,
    /// Case text size.
    pub case_size: CaseSize,
    /// Whether hints in the case text are highlighted.
    pub hints: bool,
    /// Whether the chapter header shows the elapsed time. Hidden, it still
    /// counts, so turning it back on shows the real time.
    pub timer: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            case_size: CaseSize::Normal,
            hints: true,
            timer: true,
        }
    }
}

impl Settings {
    /// Reads stored settings; anything unreadable gives the defaults.
    pub fn from_json(json: &str) -> Self {
        serde_json::from_str(json).unwrap_or_default()
    }

    /// The settings as JSON.
    pub fn to_json(self) -> String {
        serde_json::to_string(&self).expect("settings always serialize")
    }

    /// Sets the `<html>` attributes `style.css` and the editor read.
    pub fn apply(&self) {
        let Some(root) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element())
        else {
            return;
        };
        let set = |name: &str, value: Option<&str>| {
            let _ = match value {
                Some(value) => root.set_attribute(name, value),
                None => root.remove_attribute(name),
            };
        };
        set(
            "data-theme",
            match self.theme {
                Theme::System => None,
                Theme::Light => Some("light"),
                Theme::Dark => Some("dark"),
            },
        );
        set(
            "data-case-size",
            match self.case_size {
                CaseSize::Small => Some("small"),
                CaseSize::Normal => None,
                CaseSize::Large => Some("large"),
                CaseSize::XLarge => Some("x-large"),
            },
        );
    }
}

const THEMES: [(Theme, &str, &str); 3] = [
    (Theme::System, "system", "Sistem"),
    (Theme::Light, "light", "Açık"),
    (Theme::Dark, "dark", "Koyu"),
];

const SIZES: [(CaseSize, &str, &str); 4] = [
    (CaseSize::Small, "small", "Küçük"),
    (CaseSize::Normal, "normal", "Normal"),
    (CaseSize::Large, "large", "Büyük"),
    (CaseSize::XLarge, "x-large", "Çok büyük"),
];

/// A group of radio buttons for one setting.
fn choice<T: Copy + PartialEq + Send + Sync + 'static>(
    legend: &'static str,
    name: &'static str,
    options: &'static [(T, &'static str, &'static str)],
    get: impl Fn(&Settings) -> T + Copy + Send + Sync + 'static,
    put: impl Fn(&mut Settings, T) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let settings = use_context::<AppState>().expect("app state").settings;
    view! {
        <fieldset class="setting" data-testid=format!("setting-{name}")>
            <legend>{legend}</legend>
            {options
                .iter()
                .map(|&(value, id, label)| {
                    view! {
                        <label class="choice">
                            <input
                                type="radio"
                                name=name
                                value=id
                                prop:checked=move || settings.with(|s| get(s) == value)
                                on:change=move |_| settings.update(|s| put(s, value))
                            />
                            {label}
                        </label>
                    }
                })
                .collect_view()}
        </fieldset>
    }
}

#[component]
pub fn SettingsPage() -> impl IntoView {
    let state = use_context::<AppState>().expect("app state");
    let settings = state.settings;
    let heading = NodeRef::new();
    focus_on_load(heading);
    let reset_done = RwSignal::new(false);

    let reset = move |_| {
        let confirmed = window()
            .confirm_with_message(
                "Bütün bölümlerdeki ilerlemen silinsin mi? Tamamlanan bölümler, en iyi puanlar, \
                 yarım kalan tasarımlar ve süreler silinir; bu geri alınamaz. Ayarlar korunur.",
            )
            .unwrap_or(false);
        if confirmed {
            state.save.set(SaveGame::default());
            state.save.with_untracked(storage::store);
            storage::store_timers(&Stopwatches::default());
            reset_done.set(true);
        }
    };

    view! {
        <main class="page settings-page" data-testid="settings">
            <h1 node_ref=heading tabindex="-1">"Ayarlar"</h1>
            <p class="settings-note">"Değişiklikler hemen uygulanır ve bu bilgisayarda saklanır."</p>

            {choice("Tema", "theme", &THEMES, |s| s.theme, |s, v| s.theme = v)}

            {choice("Vaka metni boyutu", "case-size", &SIZES, |s| s.case_size, |s, v| s.case_size = v)}
            <p class="case-preview" data-testid="case-preview">
                "Kotayı aşan istekler ağ geçidinde "
                <span data-emphasis="hint" class:hint=move || settings.with(|s| s.hints)>
                    "hemen reddedilecek"
                </span>
                " ve "
                <strong class="term">"kimlik hizmetine"</strong>
                " hiç ulaşmayacak."
            </p>

            <fieldset class="setting">
                <legend>"İpuçları"</legend>
                <label class="choice">
                    <input
                        type="checkbox"
                        data-testid="setting-hints"
                        prop:checked=move || settings.with(|s| s.hints)
                        on:change=move |event| settings.update(|s| s.hints = event_target_checked(&event))
                    />
                    "Vaka metnindeki ipuçlarını vurgula"
                </label>
                <p class="setting-help">
                    "Kapalıyken ipuçları düz metin olarak görünür ve bölümler daha zorlaşır. "
                    "Kalın yazılan terimler her zaman kalır."
                </p>
            </fieldset>

            <fieldset class="setting">
                <legend>"Süre"</legend>
                <label class="choice">
                    <input
                        type="checkbox"
                        data-testid="setting-timer"
                        prop:checked=move || settings.with(|s| s.timer)
                        on:change=move |event| settings.update(|s| s.timer = event_target_checked(&event))
                    />
                    "Bölüm ekranında geçen süreyi göster"
                </label>
                <p class="setting-help">
                    "Kapalıyken süre başlıkta görünmez ama sayılmaya devam eder; "
                    "bölüm özetinde yine yazar."
                </p>
            </fieldset>

            <fieldset class="setting danger">
                <legend>"İlerleme"</legend>
                <p class="setting-help">
                    "Bütün bölümlerdeki tamamlanma, en iyi puan, yarım kalan tasarımları ve "
                    "süreleri siler."
                </p>
                <button type="button" class="danger" data-testid="reset-progress" on:click=reset>
                    "İlerlemeyi sıfırla"
                </button>
                <p class="setting-status" role="status" data-testid="reset-status">
                    {move || reset_done.get().then_some("İlerleme sıfırlandı.")}
                </p>
            </fieldset>
        </main>
    }
}
