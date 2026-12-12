//! One chapter on screen: the case, the editor and the feedback (F01–F07).

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use game_core::{Chapter, Move, RequirementCategory, Session};
use leptos::prelude::*;

use crate::AppState;
use crate::case_panel::CasePanel;
use crate::feedback::{FeedbackPanel, Notice, PlayedMove};
use crate::storage;
use crate::timer::{self, Stopwatch};
use crate::workspace::Workspace;

/// How often the header looks at the stopwatch. Shorter than a second so
/// the shown second turns over close to the real one.
const TICK: Duration = Duration::from_millis(250);

/// One chapter on screen: header, case panel and workspace side by side.
///
/// The session lives here, above both panels, so scrolling, hiding or
/// showing the case never touches the design or the score (F01).
/// Opening another chapter replaces this Game. The attempt is resumed from
/// the save, and every change of the session is saved again.
#[component]
pub fn Game(chapter: Chapter) -> impl IntoView {
    let state = use_context::<AppState>().expect("app state");
    let save = state.save;
    let settings = state.settings;
    let id: Arc<str> = chapter.text.id.as_str().into();
    let title = chapter.text.title.clone();
    let text = chapter.text.clone();
    let resumed = save.with_untracked(|save| save.resume(chapter));
    let session = RwSignal::new(resumed.session);
    let case_open = RwSignal::new(true);
    // Moves played in this attempt, oldest first (F04).
    let played = RwSignal::new(
        resumed
            .played
            .into_iter()
            .map(|(mv, outcome)| PlayedMove { mv, outcome })
            .collect::<Vec<_>>(),
    );
    // A note about the last undo, restart or restore, shown until the next
    // move.
    let notice = RwSignal::new(None::<Notice>);
    if resumed.discarded {
        notice.set(Some(Notice::new(
            "Kayıtlı tasarım bölümün güncel haliyle uyuşmadığı için boş bir tasarımla başladın.",
            played,
        )));
    } else if !played.with_untracked(Vec::is_empty) {
        notice.set(Some(Notice::new(
            "Kaldığın yerden devam ediyorsun.",
            played,
        )));
    }

    // Save every change of the session: moves, undo, restart. The first run
    // also records this chapter as the last one played.
    Effect::new(move || {
        session.with(|session| save.update(|save| save.record(session)));
        save.with_untracked(storage::store);
    });

    // Moves the robot still has to play; `None` when it is idle.
    let robot = RwSignal::new(None::<Vec<Move>>);
    let running = move || robot.with(Option::is_some);

    // F06: undo loads the previous design and score together.
    let undo = Callback::new(move |()| {
        if running() {
            return;
        }
        let mut undone = false;
        session.update(|session| undone = session.undo());
        if undone {
            played.update(|played| {
                played.pop();
            });
            notice.set(Some(Notice::new("Son hamle geri alındı.", played)));
        }
    });
    // The robot: finishes the case from the current design, one
    // visible move at a time. The attempt then no longer counts as solved
    // by the player.
    let on_robot = Callback::new(move |()| {
        if running() {
            return;
        }
        let Some(moves) = session.with_untracked(Session::robot_moves) else {
            notice.set(Some(Notice::new("Robot bu tasarımı çözemedi.", played)));
            return;
        };
        if !confirm(
            "Robot vakayı senin için çözsün mü? Blokları tek tek doğru yerlerine taşır. \
             Bu deneme tamamlanmış sayılmaz; kendin çözmek için sonra \"Yeniden başlat\"a basabilirsin.",
        ) {
            return;
        }
        session.update(Session::mark_assisted);
        robot.set(Some(moves));
    });
    // When the robot is done, say what it means for the attempt.
    let was_running = StoredValue::new(false);
    Effect::new(move || {
        let now = running();
        if was_running.get_value() && !now {
            notice.set(Some(Notice::new(
                "Robot vakayı çözdü. Bu deneme tamamlanmış sayılmaz; kendin çözmek için \
                 \"Yeniden başlat\"a bas.",
                played,
            )));
        }
        was_running.set_value(now);
    });

    // The stopwatch of this attempt, resumed from storage. It lives outside
    // the reactive graph so the cleanup below can still store it while the
    // Game's signals are being disposed.
    let watch = Arc::new(Mutex::new(Stopwatch::resume(
        storage::load_timers().get(&id),
        session.with_untracked(Session::attempt),
        session.with_untracked(Session::can_undo),
    )));
    let store_watch = {
        let watch = Arc::clone(&watch);
        move |now: f64| {
            let current = *watch.lock().unwrap_or_else(PoisonError::into_inner);
            let mut timers = storage::load_timers();
            timers.put(&id, current, now);
            storage::store_timers(&timers);
        }
    };
    let elapsed = RwSignal::new(
        watch
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .elapsed_secs(js_sys::Date::now()),
    );
    // It counts while the case is unsolved and the robot has not played; a
    // restart (a new attempt number) starts it again from zero. Undo keeps
    // the attempt, so it keeps the time.
    Effect::new({
        let watch = Arc::clone(&watch);
        let store_watch = store_watch.clone();
        move || {
            let (attempt, counts) = session.with(|session| {
                (
                    session.attempt(),
                    !session.evaluation().is_complete() && !session.assisted(),
                )
            });
            let now = js_sys::Date::now();
            let secs = {
                let mut watch = watch.lock().unwrap_or_else(PoisonError::into_inner);
                if watch.attempt != attempt {
                    *watch = Stopwatch::new(attempt);
                }
                if counts {
                    watch.start(now);
                } else {
                    watch.stop(now);
                }
                watch.elapsed_secs(now)
            };
            elapsed.set(secs);
            store_watch(now);
        }
    });
    // Each new second is shown and stored, so closing the app loses at
    // most one.
    let tick = set_interval_with_handle(
        {
            let watch = Arc::clone(&watch);
            let store_watch = store_watch.clone();
            move || {
                let now = js_sys::Date::now();
                let secs = {
                    let watch = watch.lock().unwrap_or_else(PoisonError::into_inner);
                    watch.is_running().then(|| watch.elapsed_secs(now))
                };
                if let Some(secs) = secs
                    && secs != elapsed.get_untracked()
                {
                    elapsed.set(secs);
                    store_watch(now);
                }
            }
        },
        TICK,
    )
    .ok();
    // Leaving the chapter for another screen pauses the stopwatch.
    on_cleanup({
        let watch = Arc::clone(&watch);
        move || {
            if let Some(tick) = tick {
                tick.clear();
            }
            let now = js_sys::Date::now();
            watch
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .stop(now);
            store_watch(now);
        }
    });
    // The time the summary shows: none when the stopwatch missed the start
    // of the attempt.
    let summary_time = Signal::derive(move || {
        let secs = elapsed.get();
        let partial = watch.lock().unwrap_or_else(PoisonError::into_inner).partial;
        (!partial).then_some(secs)
    });

    // F06: restart opens a new attempt with an empty design and zero score.
    let restart = move |_| {
        let started = session.with_untracked(Session::can_undo);
        if started && !confirm("Bölüm baştan başlasın mı? Bu denemedeki hamleler silinir.") {
            return;
        }
        session.update(Session::restart);
        played.set(Vec::new());
        notice.set(Some(Notice::new("Yeni deneme başladı.", played)));
    };
    view! {
        <div class="game" class:case-closed=move || !case_open.get()>
            <header class="game-header">
                <h1 data-testid="chapter-title">{title}</h1>
                <p class="attempt" data-testid="attempt">
                    "Deneme " {move || session.with(Session::attempt)}
                </p>
                // role="timer" is never announced on its own, so the
                // ticking does not interrupt a screen reader.
                <Show when=move || settings.with(|s| s.timer)>
                    <p class="timer" role="timer" data-testid="timer">
                        "Süre " {move || timer::clock(elapsed.get())}
                    </p>
                </Show>
                <p class="score" aria-live="polite">
                    <span data-testid="score">"Puan: " {move || session.with(Session::score)}</span>
                    <span class="max-score" data-testid="max-score">
                        " / " {move || session.with(|s| s.rules().max_score())}
                    </span>
                </p>
                <SolvedStatus session />
                <button
                    type="button"
                    data-testid="undo"
                    aria-keyshortcuts="Control+Z"
                    title="Son hamleyi geri al (Ctrl+Z)"
                    disabled=move || running() || !session.with(Session::can_undo)
                    on:click=move |_| undo.run(())
                >
                    "Geri al"
                </button>
                <button
                    type="button"
                    data-testid="restart"
                    disabled=running
                    on:click=restart
                >
                    "Yeniden başlat"
                </button>
                <button
                    type="button"
                    class="toggle-case"
                    data-testid="toggle-case"
                    aria-controls="case-panel"
                    aria-expanded=move || case_open.get().to_string()
                    on:click=move |_| case_open.update(|open| *open = !*open)
                >
                    {move || if case_open.get() { "Vakayı gizle" } else { "Vakayı göster" }}
                </button>
            </header>
            <CasePanel text open=case_open />
            <Workspace session played on_undo=undo robot on_robot />
            <FeedbackPanel session played notice time=summary_time />
        </div>
    }
}

/// Whether the case is solved, always in view: solved, or how many case
/// conditions of each kind the design meets and how many violations it
/// has. Counting by kind shows that order conditions need no block
/// of their own. Text says it; colour only repeats it.
#[component]
fn SolvedStatus(session: RwSignal<Session>) -> impl IntoView {
    let status = move || {
        session.with(|session| {
            let evaluation = session.evaluation();
            if evaluation.is_complete() {
                let text = if session.assisted() {
                    "✓ Robot çözdü"
                } else {
                    "✓ Vaka çözüldü"
                };
                return (true, text.to_owned());
            }
            let mut parts: Vec<String> = session
                .rules()
                .progress_by_category(evaluation)
                .into_iter()
                .map(|(category, satisfied, total)| {
                    format!("{} {satisfied}/{total}", category_label(category))
                })
                .collect();
            let violations = evaluation.violation_count();
            if violations > 0 {
                parts.push(format!("{violations} ihlal"));
            }
            (false, parts.join(" · "))
        })
    };
    view! {
        <p
            class="chapter-status"
            class:solved=move || status().0
            data-testid="chapter-status"
            role="status"
            title="Sağlanan koşullar, türlerine göre. Bir blok birden çok koşulu sağlayabilir; \
                   sıra koşulları yeni blok istemez."
        >
            {move || status().1}
        </p>
    }
}

/// A requirement category in the player's words, as the header counts it.
pub fn category_label(category: RequirementCategory) -> &'static str {
    match category {
        RequirementCategory::Component => "Bileşen",
        RequirementCategory::Order => "Sıra",
        RequirementCategory::Placement => "Yerleşim",
    }
}

/// Asks the player to confirm; `true` when there is no window to ask in.
fn confirm(message: &str) -> bool {
    window().confirm_with_message(message).unwrap_or(true)
}
