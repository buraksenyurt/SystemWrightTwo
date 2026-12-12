//! "İlerleme": completed chapters overall and per topic, and every
//! chapter's status and best score, with a way into it.

use game_core::ChapterStatus;
use leptos::prelude::*;

use crate::{AppState, Page, difficulty_label, focus_on_load, status_label};

/// One chapter's row.
#[derive(Debug, Clone)]
struct Row {
    index: usize,
    title: String,
    topic: Option<String>,
    difficulty: Option<game_core::Difficulty>,
    status: ChapterStatus,
    best: Option<i32>,
    max: i32,
    attempt: Option<u32>,
}

fn rows(state: &AppState) -> Vec<Row> {
    state.chapters.with_value(|chapters| {
        chapters
            .iter()
            .enumerate()
            .map(|(index, chapter)| {
                let id = &chapter.text.id;
                Row {
                    index,
                    title: chapter.text.title.clone(),
                    topic: chapter.text.topic.clone(),
                    difficulty: chapter.text.difficulty,
                    status: state.status(id),
                    best: state.best_score(id),
                    max: chapter.rules.max_score(),
                    attempt: state.save.with(|save| save.chapter(id).map(|p| p.attempt)),
                }
            })
            .collect()
    })
}

/// `done` of `total` as text and as a bar that repeats it.
fn meter(label: String, done: usize, total: usize, testid: &'static str) -> impl IntoView {
    view! {
        <div class="meter" data-testid=testid>
            <span class="meter-label">{label}</span>
            <progress max=total.to_string() value=done.to_string() aria-hidden="true"></progress>
            <span class="meter-value">{format!("{done} / {total}")}</span>
        </div>
    }
}

#[component]
pub fn Progress() -> impl IntoView {
    let state = use_context::<AppState>().expect("app state");
    let heading = NodeRef::new();
    focus_on_load(heading);

    let rows = rows(&state);
    let done = |rows: &[&Row]| {
        rows.iter()
            .filter(|row| row.status == ChapterStatus::Completed)
            .count()
    };
    let all: Vec<&Row> = rows.iter().collect();
    let completed = done(&all);
    let best_total: i32 = rows.iter().filter_map(|row| row.best).sum();
    let max_total: i32 = rows.iter().map(|row| row.max).sum();

    let topics = state.topics.with_value(|topics| {
        topics
            .iter()
            .filter_map(|topic| {
                let in_topic: Vec<&Row> = rows
                    .iter()
                    .filter(|row| row.topic.as_deref() == Some(topic.id.as_str()))
                    .collect();
                (!in_topic.is_empty())
                    .then(|| (topic.title.clone(), done(&in_topic), in_topic.len()))
            })
            .collect::<Vec<_>>()
    });

    view! {
        <main class="page progress-page" data-testid="progress">
            <h1 node_ref=heading tabindex="-1">"İlerleme"</h1>
            <section class="progress-summary" aria-label="Özet">
                {meter("Tamamlanan bölüm".into(), completed, all.len(), "progress-total")}
                <p class="progress-points" data-testid="progress-points">
                    {format!("En iyi puanların toplamı: {best_total} / {max_total}")}
                </p>
            </section>

            <h2>"Konulara göre"</h2>
            <div class="progress-topics">
                {topics
                    .into_iter()
                    .map(|(title, done, total)| meter(title, done, total, "progress-topic"))
                    .collect_view()}
            </div>

            <h2>"Bölümler"</h2>
            <table class="progress-table" data-testid="progress-table">
                <thead>
                    <tr>
                        <th scope="col">"Bölüm"</th>
                        <th scope="col">"Zorluk"</th>
                        <th scope="col">"Durum"</th>
                        <th scope="col">"En iyi puan"</th>
                        <th scope="col">"Deneme"</th>
                    </tr>
                </thead>
                <tbody>
                    {rows
                        .into_iter()
                        .map(|row| {
                            let index = row.index;
                            view! {
                                <tr data-index=index.to_string()>
                                    <th scope="row">
                                        <button
                                            type="button"
                                            class="link"
                                            on:click=move |_| state.page.set(Page::Play(index))
                                        >
                                            {format!("{}. {}", index + 1, row.title)}
                                        </button>
                                    </th>
                                    <td>{row.difficulty.map(difficulty_label).unwrap_or("—")}</td>
                                    <td data-testid="progress-status">{status_label(row.status)}</td>
                                    <td class="points" data-testid="progress-best">
                                        {row.best.map_or_else(|| "—".to_owned(), |best| format!("{best} / {}", row.max))}
                                    </td>
                                    <td class="points">
                                        {row.attempt.map_or_else(|| "—".to_owned(), |attempt| attempt.to_string())}
                                    </td>
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
        </main>
    }
}
