//! The home screen: continue where the player left off, or open a page of
//! the menu.

use game_core::ChapterStatus;
use leptos::prelude::*;

use crate::{AppState, Page, focus_on_load, status_label};

/// The menu's other pages: target, title, one line about it, test id.
const MENU: &[(Page, &str, &str, &str)] = &[
    (
        Page::Progress,
        "İlerleme",
        "Tamamlanan bölümler ve en iyi puanlar",
        "home-progress",
    ),
    (
        Page::Glossary,
        "Sözlük",
        "Vakalardaki terimlerin açıklamaları",
        "home-glossary",
    ),
    (
        Page::Help,
        "Nasıl oynanır",
        "Hamleler, puanlama ve klavye kısayolları",
        "home-help",
    ),
    (
        Page::About,
        "Hakkında",
        "System Wright II neyi öğretir, kimin için",
        "home-about",
    ),
    (
        Page::Settings,
        "Ayarlar",
        "Tema, metin boyutu, ipuçları",
        "home-settings",
    ),
];

#[component]
pub fn Home() -> impl IntoView {
    let state = use_context::<AppState>().expect("app state");
    let heading = NodeRef::new();
    focus_on_load(heading);

    // The chapter played last, or the first one for a new player.
    let last = state.last_chapter();
    let target = last.unwrap_or(0);
    let (title, id) = state.chapters.with_value(|chapters| {
        let text = &chapters[target].text;
        (text.title.clone(), text.id.clone())
    });
    let status = status_label(state.status(&id));
    let total = state.chapters.with_value(Vec::len);
    let completed = move || {
        state.chapters.with_value(|chapters| {
            chapters
                .iter()
                .filter(|chapter| state.status(&chapter.text.id) == ChapterStatus::Completed)
                .count()
        })
    };

    view! {
        <main class="page home" data-testid="home">
            <h1 node_ref=heading tabindex="-1">"System Wright II"</h1>
            <p class="tagline">
                "Bir vakadaki gereksinimleri oku, onları çalışan bir sistem tasarımına dönüştür."
            </p>
            <section class="continue" aria-labelledby="continue-heading">
                <h2 id="continue-heading" class="visually-hidden">"Kaldığın yer"</h2>
                <button
                    type="button"
                    class="primary"
                    data-testid="continue"
                    on:click=move |_| state.page.set(Page::Play(target))
                >
                    {if last.is_some() { "Devam et" } else { "İlk bölümle başla" }}
                </button>
                <p class="continue-chapter">
                    <span class="continue-title">{title}</span>
                    " · "
                    {status}
                </p>
            </section>
            <nav class="home-menu" aria-label="Menü">
                <button
                    type="button"
                    class="menu-card"
                    data-testid="home-library"
                    on:click=move |_| state.page.set(Page::Library)
                >
                    <span class="menu-title">"Bölümler"</span>
                    <span class="menu-text">
                        {move || format!("{total} bölüm · {} tamamlandı", completed())}
                    </span>
                </button>
                {MENU
                    .iter()
                    .map(|&(target, title, text, testid)| {
                        view! {
                            <button
                                type="button"
                                class="menu-card"
                                data-testid=testid
                                on:click=move |_| state.page.set(target)
                            >
                                <span class="menu-title">{title}</span>
                                <span class="menu-text">{text}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>
        </main>
    }
}
