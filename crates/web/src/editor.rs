//! The Blockly editor and its link to the game core (F02, F03).
//!
//! `blockly-adapter/adapter.js` draws the blocks and reports each finished
//! edit as the chains it now shows. This module turns that into one
//! [`Move`](game_core::Move) with [`Design::move_to`] and plays it. If no
//! single move explains the change, or the chapter rejects it, the editor
//! is redrawn from the session's design, so the two never disagree. The
//! same happens when undo or restart changes the session (F06).
//!
//! The robot works the other way round: the adapter glides each of
//! its moves in, and only then does the core play the move.

use std::collections::BTreeMap;

use game_core::{BlockId, Design, Move, Session, ZoneId};
use leptos::html;
use leptos::prelude::*;
use serde::Deserialize;

use crate::feedback::PlayedMove;
use serde_json::json;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/blockly-adapter/adapter.js")]
extern "C" {
    type EditorHandle;

    #[wasm_bindgen(js_name = mountEditor)]
    fn mount_editor(
        element: &web_sys::HtmlElement,
        config: &str,
        on_edit: &js_sys::Function,
        on_undo: &js_sys::Function,
    ) -> EditorHandle;

    #[wasm_bindgen(method)]
    fn render(this: &EditorHandle, chains: &str);

    #[wasm_bindgen(method)]
    fn animate(
        this: &EditorHandle,
        moves: &str,
        on_step: &js_sys::Function,
        on_done: &js_sys::Function,
    );

    #[wasm_bindgen(method)]
    fn dispose(this: &EditorHandle);
}

/// What the adapter reports after a finished edit.
#[derive(Deserialize)]
struct Edit {
    /// The block the player last moved; a hint for ambiguous changes.
    block: Option<String>,
    /// Every zone's chain, front to back.
    chains: BTreeMap<String, Vec<String>>,
}

/// The editor, filling its container. Plays each finished edit on `session`
/// and appends what it did to `played`. Whenever the session's design
/// changes some other way (undo, restart), the editor is redrawn from it.
/// `Ctrl+Z` in the editor calls `on_undo`. Moves put into `robot` are
/// animated and played one by one; `robot` is emptied after the last.
#[component]
pub fn Editor(
    session: RwSignal<Session>,
    played: RwSignal<Vec<PlayedMove>>,
    on_undo: Callback<()>,
    robot: RwSignal<Option<Vec<Move>>>,
) -> impl IntoView {
    let container = NodeRef::<html::Div>::new();
    // Blockly objects live in JavaScript and stay on this thread.
    let mounted = StoredValue::new_local(None::<Mounted>);
    // The design the editor shows, as far as the core knows.
    let shown = StoredValue::new(None::<Design>);

    let redraw = move |design: &Design| {
        mounted.with_value(|mounted| {
            if let Some(mounted) = mounted {
                mounted.handle.render(&chains_json(design));
                shown.set_value(Some(design.clone()));
            }
        });
    };

    container.on_load(move |element| {
        let config = session.with_untracked(editor_config);
        let on_edit = Closure::<dyn FnMut(String)>::new(move |edit: String| {
            let after = parse_edit(&edit);
            if let Some((after, _)) = &after {
                shown.set_value(Some(after.clone()));
            }
            if !after.is_some_and(|(after, hint)| play(session, played, &after, hint.as_ref())) {
                session.with_untracked(|s| redraw(s.design()));
            }
        });
        let on_undo_js = Closure::<dyn FnMut()>::new(move || on_undo.run(()));
        let handle = mount_editor(
            &element,
            &config,
            on_edit.as_ref().unchecked_ref(),
            on_undo_js.as_ref().unchecked_ref(),
        );
        mounted.set_value(Some(Mounted {
            handle,
            _on_edit: on_edit,
            _on_undo: on_undo_js,
        }));
        // Show the session's design, which is not empty after a remount.
        session.with_untracked(|s| redraw(s.design()));
    });

    // The robot: the adapter animates each move, then the core plays it.
    // The callbacks stay alive until the next run or the unmount; dropping
    // them from inside `on_done` would free a running closure.
    let robot_callbacks = StoredValue::new_local(None::<RobotCallbacks>);
    Effect::new(move || {
        let Some(moves) = robot.get() else {
            return;
        };
        let steps = moves.clone();
        let on_step = Closure::<dyn FnMut(u32)>::new(move |index: u32| {
            let Some(mv) = steps.get(index as usize) else {
                return;
            };
            let Ok(after) = session.with_untracked(|s| s.chapter().apply(s.design(), mv)) else {
                return;
            };
            // The editor already shows it: no redraw.
            shown.set_value(Some(after));
            let mut outcome = None;
            session.update(|session| outcome = session.play(mv).ok());
            if let Some(outcome) = outcome {
                played.update(|played| {
                    played.push(PlayedMove {
                        mv: mv.clone(),
                        outcome,
                    })
                });
            }
        });
        let on_done = Closure::<dyn FnMut()>::new(move || robot.set(None));
        mounted.with_value(|mounted| {
            if let Some(mounted) = mounted {
                let json = serde_json::to_string(&moves).expect("moves serialize");
                mounted.handle.animate(
                    &json,
                    on_step.as_ref().unchecked_ref(),
                    on_done.as_ref().unchecked_ref(),
                );
            }
        });
        robot_callbacks.set_value(Some(RobotCallbacks {
            _on_step: on_step,
            _on_done: on_done,
        }));
    });

    // Undo and restart change the design without the editor: redraw it.
    Effect::new(move || {
        session.with(|s| {
            if shown.with_value(|shown| shown.as_ref() != Some(s.design())) {
                redraw(s.design());
            }
        });
    });

    on_cleanup(move || {
        if let Some(mounted) = mounted.try_update_value(Option::take).flatten() {
            mounted.handle.dispose();
        }
    });

    view! { <div class="editor" data-testid="editor" node_ref=container></div> }
}

/// The adapter and the callbacks it holds, kept alive while mounted.
struct Mounted {
    handle: EditorHandle,
    _on_edit: Closure<dyn FnMut(String)>,
    _on_undo: Closure<dyn FnMut()>,
}

/// The robot's callbacks, kept alive while it runs.
struct RobotCallbacks {
    _on_step: Closure<dyn FnMut(u32)>,
    _on_done: Closure<dyn FnMut()>,
}

/// The design the adapter now shows and the block it says was moved.
fn parse_edit(edit: &str) -> Option<(Design, Option<BlockId>)> {
    let edit = serde_json::from_str::<Edit>(edit).ok()?;
    let after = Design::from_chains(edit.chains.into_iter().map(|(zone, blocks)| {
        (
            ZoneId::from(zone.as_str()),
            blocks
                .iter()
                .map(|block| BlockId::from(block.as_str()))
                .collect(),
        )
    }));
    Some((after, edit.block.as_deref().map(BlockId::from)))
}

/// Plays the single move that leads to `after`. Returns whether the session
/// now holds `after`; `false` means the editor must be redrawn.
fn play(
    session: RwSignal<Session>,
    played: RwSignal<Vec<PlayedMove>>,
    after: &Design,
    hint: Option<&BlockId>,
) -> bool {
    let Some(mv) = session.with_untracked(|s| s.design().move_to(after, hint)) else {
        // Nothing changed, or more than one block did.
        return session.with_untracked(|s| s.design() == after);
    };
    let mut outcome = None;
    session.update(|session| outcome = session.play(&mv).ok());
    let Some(outcome) = outcome else {
        return false;
    };
    played.update(|played| played.push(PlayedMove { mv, outcome }));
    true
}

/// The palette and zones in the shape `mountEditor` reads.
fn editor_config(session: &Session) -> String {
    let chapter = session.chapter();
    json!({
        "blocks": chapter.palette.blocks().iter().map(|block| json!({
            "id": block.id.to_string(),
            "name": block.name,
            "description": block.description,
            "max_instances": block.max_instances,
        })).collect::<Vec<_>>(),
        "zones": chapter.zones.iter().map(|zone| json!({
            "id": zone.id.to_string(),
            "name": zone.name,
            "description": zone.description,
            "accepts": zone.accepts.as_ref().map(|ids| ids.iter().map(ToString::to_string).collect::<Vec<_>>()),
        })).collect::<Vec<_>>(),
    })
    .to_string()
}

/// A design as `render` reads it: zone id to block ids.
fn chains_json(design: &Design) -> String {
    let chains: BTreeMap<String, Vec<String>> = design
        .zones()
        .map(|zone| {
            let blocks = design.chain(zone).unwrap_or_default();
            (
                zone.to_string(),
                blocks.iter().map(ToString::to_string).collect(),
            )
        })
        .collect();
    json!(chains).to_string()
}
