//! The chapter library: every chapter, grouped by topic, with a
//! search box and status and difficulty filters. Built for a hundred
//! chapters and more, where a drop-down list no longer works.

use game_core::{ChapterStatus, Difficulty, LibraryFilter};
use leptos::prelude::*;

use crate::{AppState, Page, difficulty_label, focus_on_load, status_label};

/// The library's search and filters. They live in [`AppState`], so they
/// are still set when the player comes back from a chapter.
#[derive(Debug, Clone, Copy)]
pub struct LibraryState {
    query: RwSignal<String>,
    status: RwSignal<Option<ChapterStatus>>,
    difficulty: RwSignal<Option<Difficulty>>,
}

impl Default for LibraryState {
    fn default() -> Self {
        Self {
            query: RwSignal::new(String::new()),
            status: RwSignal::new(None),
            difficulty: RwSignal::new(None),
        }
    }
}

impl LibraryState {
    fn filter(&self) -> LibraryFilter {
        LibraryFilter {
            query: self.query.get(),
            status: self.status.get(),
            difficulty: self.difficulty.get(),
        }
    }

    fn clear(&self) {
        self.query.set(String::new());
        self.status.set(None);
        self.difficulty.set(None);
    }
}

fn status_value(status: ChapterStatus) -> &'static str {
    match status {
        ChapterStatus::NotStarted => "not-started",
        ChapterStatus::InProgress => "in-progress",
        ChapterStatus::Completed => "completed",
    }
}

fn difficulty_value(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Beginner => "beginner",
        Difficulty::Intermediate => "intermediate",
        Difficulty::Advanced => "advanced",
    }
}

/// One chapter as the library lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Card {
    index: usize,
    id: String,
    title: String,
    goal: String,
    difficulty: Option<Difficulty>,
}

/// A topic heading and the chapters under it that pass the filter.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Group {
    id: String,
    title: String,
    description: String,
    cards: Vec<Card>,
}

/// The groups to show: topics in file order, then chapters whose topic is
/// unknown under "Diğer". Empty groups are left out.
fn groups(state: &AppState, filter: &LibraryFilter) -> Vec<Group> {
    let cards: Vec<(Option<String>, Card)> = state.save.with(|save| {
        state.chapters.with_value(|chapters| {
            chapters
                .iter()
                .enumerate()
                .filter(|(_, chapter)| {
                    filter.matches(&chapter.text, save.chapter(&chapter.text.id))
                })
                .map(|(index, chapter)| {
                    let text = &chapter.text;
                    (
                        text.topic.clone(),
                        Card {
                            index,
                            id: text.id.clone(),
                            title: text.title.clone(),
                            goal: text.learning_goal.clone(),
                            difficulty: text.difficulty,
                        },
                    )
                })
                .collect()
        })
    });
    let mut groups: Vec<Group> = state.topics.with_value(|topics| {
        topics
            .iter()
            .map(|topic| Group {
                id: topic.id.clone(),
                title: topic.title.clone(),
                description: topic.description.clone(),
                cards: cards
                    .iter()
                    .filter(|(id, _)| id.as_deref() == Some(topic.id.as_str()))
                    .map(|(_, card)| card.clone())
                    .collect(),
            })
            .collect()
    });
    let other: Vec<Card> = cards
        .iter()
        .filter(|(id, _)| !groups.iter().any(|group| id.as_deref() == Some(&group.id)))
        .map(|(_, card)| card.clone())
        .collect();
    groups.push(Group {
        id: "other".into(),
        title: "Diğer".into(),
        description: String::new(),
        cards: other,
    });
    groups.retain(|group| !group.cards.is_empty());
    groups
}

#[component]
pub fn Library() -> impl IntoView {
    let state = use_context::<AppState>().expect("app state");
    let filters = state.library;
    let heading = NodeRef::new();
    focus_on_load(heading);

    let shown = Memo::new(move |_| groups(&state, &filters.filter()));
    let count = move || shown.with(|groups| groups.iter().map(|g| g.cards.len()).sum::<usize>());
    let total = state.chapters.with_value(Vec::len);

    let on_status = move |event| {
        let value = event_target_value(&event);
        filters.status.set(
            ChapterStatus::ALL
                .into_iter()
                .find(|status| status_value(*status) == value),
        );
    };
    let on_difficulty = move |event| {
        let value = event_target_value(&event);
        filters.difficulty.set(
            Difficulty::ALL
                .into_iter()
                .find(|difficulty| difficulty_value(*difficulty) == value),
        );
    };

    view! {
        <main class="page library" data-testid="library">
            <h1 node_ref=heading tabindex="-1">"Bölümler"</h1>
            <div class="library-filters" role="search">
                <label>
                    "Ara "
                    <input
                        type="search"
                        data-testid="library-search"
                        placeholder="Başlık ya da öğrenme hedefi"
                        prop:value=move || filters.query.get()
                        on:input=move |event| filters.query.set(event_target_value(&event))
                    />
                </label>
                <label>
                    "Durum "
                    <select
                        data-testid="library-status"
                        prop:value=move || filters.status.get().map_or("", status_value)
                        on:change=on_status
                    >
                        <option value="">"Tümü"</option>
                        {ChapterStatus::ALL
                            .into_iter()
                            .map(|status| {
                                view! { <option value=status_value(status)>{status_label(status)}</option> }
                            })
                            .collect_view()}
                    </select>
                </label>
                <label>
                    "Zorluk "
                    <select
                        data-testid="library-difficulty"
                        prop:value=move || filters.difficulty.get().map_or("", difficulty_value)
                        on:change=on_difficulty
                    >
                        <option value="">"Tümü"</option>
                        {Difficulty::ALL
                            .into_iter()
                            .map(|difficulty| {
                                view! {
                                    <option value=difficulty_value(difficulty)>
                                        {difficulty_label(difficulty)}
                                    </option>
                                }
                            })
                            .collect_view()}
                    </select>
                </label>
                <p class="library-count" data-testid="library-count" aria-live="polite">
                    {move || format!("{} / {total} bölüm", count())}
                </p>
            </div>
            {move || {
                if count() == 0 {
                    return view! {
                        <div class="library-empty" data-testid="library-empty">
                            <p>"Aramana ve süzgeçlere uyan bölüm yok."</p>
                            <button type="button" on:click=move |_| filters.clear()>
                                "Süzgeçleri temizle"
                            </button>
                        </div>
                    }
                    .into_any();
                }
                shown
                    .get()
                    .into_iter()
                    .map(|group| {
                        let heading_id = format!("topic-{}", group.id);
                        let labelled_by = heading_id.clone();
                        view! {
                            <section class="topic" data-topic=group.id aria-labelledby=labelled_by>
                                <h2 id=heading_id>{group.title}</h2>
                                {(!group.description.is_empty())
                                    .then(|| view! { <p class="topic-description">{group.description}</p> })}
                                <ul class="chapter-cards">
                                    {group.cards.into_iter().map(|card| view! { <ChapterCard card /> }).collect_view()}
                                </ul>
                            </section>
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </main>
    }
}

#[component]
fn ChapterCard(card: Card) -> impl IntoView {
    let state = use_context::<AppState>().expect("app state");
    let status = state.status(&card.id);
    let best = state.best_score(&card.id);
    let max = state
        .chapters
        .with_value(|chapters| chapters[card.index].rules.max_score());
    let status_text = match (status, best) {
        (ChapterStatus::Completed, Some(best)) => format!("Tamamlandı · en iyi {best}/{max}"),
        (status, _) => status_label(status).to_owned(),
    };
    let status_class = match status {
        ChapterStatus::NotStarted => "chapter-state",
        ChapterStatus::InProgress => "chapter-state in-progress",
        ChapterStatus::Completed => "chapter-state completed",
    };
    let index = card.index;
    view! {
        <li>
            <button
                type="button"
                class="chapter-card"
                data-testid="chapter-card"
                data-chapter=card.id
                data-index=index.to_string()
                on:click=move |_| state.page.set(Page::Play(index))
            >
                <span class="chapter-card-head">
                    <span class="chapter-number">{format!("{}.", index + 1)}</span>
                    <span class="chapter-title">{card.title}</span>
                </span>
                <span class="chapter-goal">{card.goal}</span>
                <span class="chapter-tags">
                    {card
                        .difficulty
                        .map(|difficulty| {
                            view! {
                                <span class="tag difficulty" data-testid="chapter-difficulty">
                                    {difficulty_label(difficulty)}
                                </span>
                            }
                        })}
                    <span class=status_class data-testid="chapter-state">{status_text}</span>
                </span>
            </button>
        </li>
    }
}
