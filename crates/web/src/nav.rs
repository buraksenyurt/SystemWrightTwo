//! The top bar: always on screen, it leads to the home screen and the
//! menu's pages from anywhere, a chapter included.

use leptos::prelude::*;

use crate::{AppState, Page};

/// The menu's pages after the home screen, in bar order.
pub const ITEMS: &[(Page, &str, &str)] = &[
    (Page::Library, "Bölümler", "nav-library"),
    (Page::Progress, "İlerleme", "nav-progress"),
    (Page::Glossary, "Sözlük", "nav-glossary"),
    (Page::Help, "Nasıl oynanır", "nav-help"),
    (Page::About, "Hakkında", "nav-about"),
    (Page::Settings, "Ayarlar", "nav-settings"),
];

#[component]
pub fn TopBar() -> impl IntoView {
    let page = use_context::<AppState>().expect("app state").page;
    view! {
        <header class="top-bar">
            <nav aria-label="Ana menü">
                <button
                    type="button"
                    class="brand"
                    data-testid="nav-home"
                    aria-current=move || (page.get() == Page::Home).then_some("page")
                    on:click=move |_| page.set(Page::Home)
                >
                    "System Wright II"
                </button>
                <ul>
                    {ITEMS
                        .iter()
                        .map(|&(target, label, testid)| {
                            view! {
                                <li>
                                    <button
                                        type="button"
                                        data-testid=testid
                                        aria-current=move || (page.get() == target).then_some("page")
                                        on:click=move |_| page.set(target)
                                    >
                                        {label}
                                    </button>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </nav>
        </header>
    }
}
