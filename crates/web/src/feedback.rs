//! The feedback panel: what each move did and why (F04).
//!
//! The latest move is shown in full: the affected block, the score change,
//! one sentence with its points per rule whose state changed, and the
//! relations still waiting for another block. Earlier moves of the attempt
//! stay listed below it. Rule states always carry a text label; colour only
//! repeats it.

use game_core::{Move, MoveOutcome, RestrictionKind, RuleChange, RuleState, Session};
use leptos::prelude::*;

use crate::timer;

/// One move of the attempt and its result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayedMove {
    /// The move as the core played it.
    pub mv: Move,
    /// Score change, total and explanation.
    pub outcome: MoveOutcome,
}

/// A note about the last undo or restart. It belongs to the attempt as it
/// was then and disappears with the next move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    text: &'static str,
    moves: usize,
}

impl Notice {
    /// A note for the current state of `played`.
    pub fn new(text: &'static str, played: RwSignal<Vec<PlayedMove>>) -> Self {
        Self {
            text,
            moves: played.with_untracked(Vec::len),
        }
    }
}

/// A rule state as shown to the player: text first, colour as a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Badge {
    Satisfied,
    Broken,
    Waiting,
    Violation,
    Resolved,
    Kept,
}

impl Badge {
    fn label(self) -> &'static str {
        match self {
            Self::Satisfied => "Sağlandı",
            Self::Broken => "Bozuldu",
            Self::Waiting => "Bekliyor",
            Self::Violation => "İhlal",
            Self::Resolved => "Giderildi",
            Self::Kept => "Uyuldu",
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Satisfied | Self::Resolved | Self::Kept => "badge good",
            Self::Broken | Self::Violation => "badge bad",
            Self::Waiting => "badge waiting",
        }
    }

    fn of(change: &RuleChange) -> Self {
        match change {
            RuleChange::Requirement { to, .. } => match to {
                RuleState::Satisfied => Self::Satisfied,
                RuleState::Violated => Self::Broken,
                RuleState::Pending => Self::Waiting,
            },
            RuleChange::Restriction { from, to, .. } if to > from => Self::Violation,
            RuleChange::Restriction { .. } => Self::Resolved,
        }
    }
}

/// Points with an explicit sign and a real minus: `+10`, `−15`, `0`.
pub fn signed(points: i32) -> String {
    match points {
        0 => "0".into(),
        p if p > 0 => format!("+{p}"),
        p => format!("−{}", p.unsigned_abs()),
    }
}

/// One line of the panel: a badge, a sentence and, for changes, its points.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    badge: Badge,
    text: String,
    points: Option<i32>,
}

/// Everything the panel shows about one move, in player-facing words.
#[derive(Debug, Clone, PartialEq, Eq)]
struct MoveView {
    number: usize,
    headline: String,
    change: i32,
    total: i32,
    complete: bool,
    changes: Vec<Line>,
    waiting: Vec<Line>,
}

fn describe(session: &Session, number: usize, played: &PlayedMove) -> MoveView {
    let chapter = session.chapter();
    let explanation = &played.outcome.explanation;
    let block = explanation
        .block
        .as_ref()
        .map(|id| {
            chapter
                .palette
                .get(id)
                .map_or_else(|| id.to_string(), |block| block.name.clone())
        })
        .unwrap_or_else(|| "Blok".into());
    let action = match played.mv {
        Move::Place { .. } => "eklendi",
        Move::Remove { .. } => "çıkarıldı",
        Move::Relocate { .. } => "taşındı",
    };
    let changes = explanation
        .changes
        .iter()
        .map(|change| Line {
            badge: Badge::of(change),
            text: change.message().to_owned(),
            points: Some(change.points()),
        })
        .collect();
    let waiting = explanation
        .waiting
        .iter()
        .filter_map(|id| {
            let rule = chapter.rules.requirements.iter().find(|r| &r.id == id)?;
            Some(Line {
                badge: Badge::Waiting,
                text: rule.messages.pending.clone(),
                points: None,
            })
        })
        .collect();
    MoveView {
        number,
        headline: format!("{block} {action}"),
        change: played.outcome.change,
        total: played.outcome.total,
        // A robot solution is not a completed chapter.
        complete: played.outcome.complete && !session.assisted(),
        changes,
        waiting,
    }
}

fn line_view(line: Line) -> impl IntoView {
    view! {
        <li class="rule-line">
            <span class=line.badge.class()>{line.badge.label()}</span>
            <span class="rule-text">{line.text}</span>
            {line.points.map(|p| view! { <span class="rule-points">{format!("({})", signed(p))}</span> })}
        </li>
    }
}

/// The latest move in full.
fn latest_view(view_: MoveView) -> impl IntoView {
    let quiet = view_.changes.is_empty();
    view! {
        <article class="move latest" data-testid="latest-move">
            <h3>
                <span class="move-number">{format!("{}. hamle", view_.number)}</span>
                " "
                <span data-testid="move-headline">{view_.headline}</span>
            </h3>
            <p class="move-score" data-testid="move-score">
                {format!("Puan farkı: {} · Toplam: {}", signed(view_.change), view_.total)}
            </p>
            <ul class="rule-lines" data-testid="move-changes">
                {view_.changes.into_iter().map(line_view).collect_view()}
            </ul>
            <Show when=move || quiet>
                <p class="hint">"Bu hamle hiçbir kuralın durumunu değiştirmedi."</p>
            </Show>
            <Show when={
                let any = !view_.waiting.is_empty();
                move || any
            }>
                <h4>"Bekleyen ilişkiler"</h4>
            </Show>
            <ul class="rule-lines" data-testid="move-waiting">
                {view_.waiting.into_iter().map(line_view).collect_view()}
            </ul>
            <Show when=move || view_.complete>
                <p class="complete" data-testid="chapter-complete">"Bölüm tamamlandı."</p>
            </Show>
        </article>
    }
}

/// An earlier move, one line.
fn earlier_view(view_: MoveView) -> impl IntoView {
    view! {
        <li class="move earlier">
            {format!(
                "{}. hamle: {} ({}, toplam {})",
                view_.number,
                view_.headline,
                signed(view_.change),
                view_.total,
            )}
        </li>
    }
}

/// One row of the chapter summary: a case condition and the decision that
/// meets it.
struct SummaryRow {
    condition: String,
    badge: Badge,
    decision: String,
}

/// F07: why the chapter is complete, one row per rule in rule-set order.
/// Requirements are met by a placement or an order, shown with the
/// sentence the player saw for it; restrictions are kept by leaving their
/// block out (or within its limit).
fn summary_rows(session: &Session) -> Vec<SummaryRow> {
    let chapter = session.chapter();
    let evaluation = session.evaluation();
    let name = |id: &game_core::BlockId| {
        chapter
            .palette
            .get(id)
            .map_or_else(|| id.to_string(), |block| block.name.clone())
    };
    let requirements = chapter
        .rules
        .requirements
        .iter()
        .zip(&evaluation.requirements)
        .map(|(rule, result)| SummaryRow {
            condition: rule.condition.clone(),
            badge: match result.state {
                RuleState::Satisfied => Badge::Satisfied,
                RuleState::Pending => Badge::Waiting,
                RuleState::Violated => Badge::Broken,
            },
            decision: rule.messages.for_state(result.state).to_owned(),
        });
    let restrictions = chapter
        .rules
        .restrictions
        .iter()
        .zip(&evaluation.restrictions)
        .map(|(rule, result)| {
            let kept = result.violations.is_empty();
            SummaryRow {
                condition: rule.condition.clone(),
                badge: if kept { Badge::Kept } else { Badge::Violation },
                decision: match (&rule.kind, kept) {
                    (RestrictionKind::Forbidden { block }, true) => {
                        format!("{} kullanılmadı.", name(block))
                    }
                    (RestrictionKind::AtMost { block, max }, true) => {
                        format!("{} en fazla {max} kez kullanıldı.", name(block))
                    }
                    (_, false) => rule.messages.violated.clone(),
                },
            }
        });
    requirements.chain(restrictions).collect()
}

/// `time` is the attempt's elapsed seconds, `None` when it was not fully
/// measured. A robot solution never shows one: its time does not count.
fn summary_view(session: &Session, moves: usize, time: Option<u64>) -> impl IntoView + use<> {
    let rows = summary_rows(session);
    let assisted = session.assisted();
    view! {
        <section class="summary" data-testid="summary" aria-labelledby="summary-heading">
            <h3 id="summary-heading">"Bölüm özeti"</h3>
            <p class="summary-result">
                {if assisted {
                    format!(
                        "Robot vakayı {moves} hamlede, {} puanla çözdü ({}. deneme). Bu deneme \
                         tamamlanmış sayılmaz ve süresi geçerli sayılmaz; aşağıda her kararın \
                         vakadaki dayanağını görebilirsin.",
                        session.score(),
                        session.attempt(),
                    )
                } else {
                    format!(
                        "Bölüm {moves} hamlede, {} puanla tamamlandı ({}. deneme).",
                        session.score(),
                        session.attempt(),
                    )
                }}
                {time
                    .filter(|_| !assisted)
                    .map(|secs| {
                        view! {
                            " "
                            <span data-testid="summary-time">
                                {format!("Süre: {}.", timer::clock(secs))}
                            </span>
                        }
                    })}
            </p>
            <table class="summary-table">
                <thead>
                    <tr>
                        <th scope="col">"Vaka koşulu"</th>
                        <th scope="col">"Durum"</th>
                        <th scope="col">"Kararın"</th>
                    </tr>
                </thead>
                <tbody>
                    {rows
                        .into_iter()
                        .map(|row| {
                            view! {
                                <tr>
                                    <td class="condition">{row.condition}</td>
                                    <td>
                                        <span class=row.badge.class()>{row.badge.label()}</span>
                                    </td>
                                    <td>{row.decision}</td>
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
        </section>
    }
}

/// The panel under the editor.
#[component]
pub fn FeedbackPanel(
    session: RwSignal<Session>,
    played: RwSignal<Vec<PlayedMove>>,
    notice: RwSignal<Option<Notice>>,
    /// The attempt's elapsed seconds for the summary; `None` when unknown.
    time: Signal<Option<u64>>,
) -> impl IntoView {
    let views = move || {
        let played = played.get();
        session.with_untracked(|session| {
            played
                .iter()
                .enumerate()
                .map(|(index, mv)| describe(session, index + 1, mv))
                .collect::<Vec<_>>()
        })
    };

    view! {
        <section
            class="feedback"
            data-testid="feedback"
            aria-labelledby="feedback-heading"
            tabindex="0"
        >
            <h2 id="feedback-heading">"Geri bildirim"</h2>
            {move || {
                session
                    .with(|s| s.evaluation().is_complete())
                    .then(|| {
                        let moves = played.with(Vec::len);
                        let time = time.get();
                        session.with(|s| summary_view(s, moves, time))
                    })
            }}
            // Announces the latest move to screen readers as it changes.
            <div aria-live="polite" aria-atomic="true">
                {move || {
                    notice
                        .get()
                        .filter(|notice| notice.moves == played.with(Vec::len))
                        .map(|notice| {
                            view! {
                                <p class="notice" data-testid="notice">
                                    {notice.text}
                                </p>
                            }
                        })
                }}
                {move || {
                    let mut views = views();
                    match views.pop() {
                        None => view! {
                            <p class="hint">
                                "Paletten bir blok seçip giriş noktasının altına bırak. "
                                "Her hamleden sonra sonucu burada görürsün."
                            </p>
                        }
                        .into_any(),
                        Some(latest) => latest_view(latest).into_any(),
                    }
                }}
            </div>
            {move || {
                let mut views = views();
                views.pop();
                (!views.is_empty())
                    .then(|| {
                        view! {
                            <h3 class="earlier-heading">"Önceki hamleler"</h3>
                            <ol class="earlier-moves" reversed>
                                {views.into_iter().rev().map(earlier_view).collect_view()}
                            </ol>
                        }
                    })
            }}
        </section>
    }
}
