//! System Wright II UI, shown inside the Tauri desktop app.
//!
//! Client-side Leptos app built with Trunk (`trunk serve` in this folder).
//! The game core runs in the same WebAssembly module; the chapters are
//! embedded at build time, so the page needs no server and works offline.
//! Progress is saved in `localStorage` (see [`storage`]).
//!
//! The app opens on the home screen ([`home`]); a top bar ([`nav`]) leads
//! to the chapter library ([`library`]), the progress page ([`progress`]),
//! the help ([`help`]), about ([`about`]), settings ([`settings`]) and
//! glossary ([`glossary`]) pages, and back from a chapter ([`game`]).

mod about;
mod case_panel;
mod editor;
mod feedback;
mod game;
mod glossary;
mod help;
mod home;
mod library;
mod nav;
mod progress;
mod settings;
mod storage;
mod timer;
mod workspace;

use game_core::{Chapter, ChapterStatus, Difficulty, Glossary, SaveGame, Topic};
use leptos::prelude::*;

use about::About;
use game::Game;
use glossary::GlossaryPage;
use help::Help;
use home::Home;
use library::{Library, LibraryState};
use nav::TopBar;
use progress::Progress;
use settings::{Settings, SettingsPage};

/// The chapters, in the order the library numbers them, shipped inside the
/// WebAssembly module.
const CHAPTERS: &[&str] = &[
    include_str!("../../../scenarios/ticket-launch.json"),
    include_str!("../../../scenarios/order-confirmation.json"),
    include_str!("../../../scenarios/layered-discount.json"),
    include_str!("../../../scenarios/invoice-single-responsibility.json"),
    include_str!("../../../scenarios/payment-dependency-inversion.json"),
    include_str!("../../../scenarios/partition-stock.json"),
];

/// The library's topic groups, in order.
const TOPICS: &str = include_str!("../../../scenarios/topics.json");

/// Explanations of the case texts' bold terms.
const GLOSSARY: &str = include_str!("../../../scenarios/glossary.json");

/// A screen of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// The main menu.
    Home,
    /// The chapter library.
    Library,
    /// Completed chapters and best scores, overall and per topic.
    Progress,
    /// How to play: moves, scoring, when a case is solved, shortcuts.
    Help,
    /// What the game is for.
    About,
    /// Theme, text size, hints, resetting progress.
    Settings,
    /// The terms of the case texts, explained.
    Glossary,
    /// A chapter, by its index in [`CHAPTERS`].
    Play(usize),
}

/// What every screen can reach, provided as context by [`App`].
#[derive(Clone, Copy)]
pub struct AppState {
    /// Every chapter, in library order.
    pub chapters: StoredValue<Vec<Chapter>>,
    /// Topic groups, in library order.
    pub topics: StoredValue<Vec<Topic>>,
    /// Explanations of the case texts' bold terms.
    pub glossary: StoredValue<Glossary>,
    /// The player's progress; every change is stored by the game.
    pub save: RwSignal<SaveGame>,
    /// The player's settings; every change is applied and stored.
    pub settings: RwSignal<Settings>,
    /// The screen on view.
    pub page: RwSignal<Page>,
    /// Search and filters, kept while the player plays a chapter.
    pub library: LibraryState,
}

impl AppState {
    /// The index of the chapter played last, if it still exists.
    pub fn last_chapter(&self) -> Option<usize> {
        let last = self.save.with(|save| save.last_chapter.clone())?;
        self.chapters
            .with_value(|chapters| chapters.iter().position(|c| c.text.id == last))
    }

    /// How far the player is in the chapter with id `id`.
    pub fn status(&self, id: &str) -> ChapterStatus {
        self.save.with(|save| ChapterStatus::of(save.chapter(id)))
    }

    /// The best completed score in the chapter with id `id`.
    pub fn best_score(&self, id: &str) -> Option<i32> {
        self.save.with(|save| {
            save.chapter(id)
                .filter(|progress| progress.completed)
                .and_then(|progress| progress.best_score)
        })
    }
}

/// A chapter status in the player's words.
pub fn status_label(status: ChapterStatus) -> &'static str {
    match status {
        ChapterStatus::NotStarted => "Başlanmadı",
        ChapterStatus::InProgress => "Devam ediyor",
        ChapterStatus::Completed => "Tamamlandı",
    }
}

/// A difficulty in the player's words.
pub fn difficulty_label(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Beginner => "Giriş",
        Difficulty::Intermediate => "Orta",
        Difficulty::Advanced => "İleri",
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

/// Loads the content; on an error lists it instead of opening a broken
/// chapter.
fn load() -> Result<(Vec<Chapter>, Vec<Topic>, Glossary), String> {
    let chapters = CHAPTERS
        .iter()
        .map(|json| Chapter::from_json(json))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    let topics = Topic::list_from_json(TOPICS)?;
    let glossary = Glossary::from_json(GLOSSARY)?;
    Ok((chapters, topics, glossary))
}

#[component]
fn App() -> impl IntoView {
    match load() {
        Ok((chapters, topics, glossary)) => {
            let state = AppState {
                chapters: StoredValue::new(chapters),
                topics: StoredValue::new(topics),
                glossary: StoredValue::new(glossary),
                save: RwSignal::new(storage::load()),
                settings: RwSignal::new(storage::load_settings()),
                page: RwSignal::new(Page::Home),
                library: LibraryState::default(),
            };
            provide_context(state);
            // Apply the settings before the first frame, then on every
            // change, and keep them.
            state.settings.with_untracked(Settings::apply);
            Effect::new(move || {
                state.settings.with(|settings| {
                    settings.apply();
                    storage::store_settings(settings);
                });
            });
            let page = state.page;
            view! {
                <div class="app">
                    <TopBar />
                    {move || match page.get() {
                        Page::Home => view! { <Home /> }.into_any(),
                        Page::Library => view! { <Library /> }.into_any(),
                        Page::Progress => view! { <Progress /> }.into_any(),
                        Page::Help => view! { <Help /> }.into_any(),
                        Page::About => view! { <About /> }.into_any(),
                        Page::Settings => view! { <SettingsPage /> }.into_any(),
                        Page::Glossary => view! { <GlossaryPage /> }.into_any(),
                        // A new chapter gets a new Game: session, editor
                        // and panels, resumed from the save.
                        Page::Play(index) => {
                            let chapter = state
                                .chapters
                                .with_value(|chapters| chapters[index].clone());
                            view! { <Game chapter /> }.into_any()
                        }
                    }}
                </div>
            }
            .into_any()
        }
        Err(error) => view! {
            <main class="load-error">
                <h1>"Bölüm açılamadı"</h1>
                <pre>{error}</pre>
            </main>
        }
        .into_any(),
    }
}

/// Moves keyboard focus to a page's heading when the page opens, so screen
/// readers announce the new page.
pub fn focus_on_load(heading: NodeRef<leptos::html::H1>) {
    heading.on_load(|heading| {
        let _ = heading.focus();
    });
}
