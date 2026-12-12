//! The design area: the Blockly editor in its own panel.

use game_core::{Move, Session};
use leptos::prelude::*;

use crate::editor::Editor;
use crate::feedback::PlayedMove;

/// The panel that holds the editor. Blockly scrolls its own workspace, so
/// the panel itself does not scroll.
#[component]
pub fn Workspace(
    session: RwSignal<Session>,
    played: RwSignal<Vec<PlayedMove>>,
    on_undo: Callback<()>,
    robot: RwSignal<Option<Vec<Move>>>,
    on_robot: Callback<()>,
) -> impl IntoView {
    let running = move || robot.with(Option::is_some);
    view! {
        <section class="workspace" data-testid="workspace" aria-labelledby="workspace-heading">
            <div class="workspace-heading">
                <h2 id="workspace-heading">"Tasarım"</h2>
                <KeyboardHelp />
                <button
                    type="button"
                    class="robot-button"
                    data-testid="robot"
                    title="Robot, blokları tek tek doğru yerlerine taşıyarak vakayı çözer"
                    disabled=move || running() || session.with(|s| s.evaluation().is_complete())
                    on:click=move |_| on_robot.run(())
                >
                    {move || if running() { "Robot çalışıyor…" } else { "Robota çözdür" }}
                </button>
            </div>
            // While the robot works the editor takes no input.
            <div class="editor-frame" prop:inert=running data-robot=move || running().to_string()>
                <Editor session played on_undo robot />
            </div>
        </section>
    }
}

/// The keys of Blockly's keyboard navigation that the game uses,
/// in the order a player needs them. Shown here and on the help page.
const KEYS: &[(&str, &str)] = &[
    ("T", "Palete git"),
    ("W", "Tasarım alanına git"),
    ("Ok tuşları", "Bloklar arasında gez; taşırken hedefi seç"),
    ("Ctrl+J", "Bloğun açıklamasını göster"),
    ("Enter", "Paletteki bloğu al; taşımayı onayla"),
    ("M", "Yerleştirilmiş bloğu taşımaya başla"),
    ("Esc", "Taşımayı iptal et"),
    ("Delete", "Bloğu zincirden çıkar"),
    ("Ctrl+Z", "Son hamleyi geri al"),
];

/// A disclosure listing the editor's keyboard shortcuts (F03, §6).
#[component]
fn KeyboardHelp() -> impl IntoView {
    view! {
        <details class="keyboard-help" data-testid="keyboard-help">
            <summary>"Klavye kısayolları"</summary>
            <div class="keyboard-help-panel">
                <ShortcutList />
            </div>
        </details>
    }
}

/// The editor's keyboard shortcuts and how moving with them works.
#[component]
pub fn ShortcutList() -> impl IntoView {
    view! {
        <dl class="shortcut-list">
            {KEYS
                .iter()
                .map(|(key, action)| {
                    view! {
                        <dt>
                            <kbd>{*key}</kbd>
                        </dt>
                        <dd>{*action}</dd>
                    }
                })
                .collect_view()}
        </dl>
        <p class="shortcut-note">
            "Taşırken hedef konum ekran okuyucuya duyurulur. "
            "Zincirin dışına bırakılan blok çıkarılır."
        </p>
    }
}
