//! The glossary: the page listing every term, and the explanation a
//! bold term of the case text opens.

use game_core::GlossaryEntry;
use leptos::ev::KeyboardEvent;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::{AppState, Page, focus_on_load};

/// Every term in alphabetical order, under its first letter, with a search
/// box and the chapters each term appears in.
#[component]
pub fn GlossaryPage() -> impl IntoView {
    let state = use_context::<AppState>().expect("app state");
    let heading = NodeRef::new();
    focus_on_load(heading);
    let query = RwSignal::new(String::new());

    // (letter, entries) groups of the entries the search finds.
    let groups = Memo::new(move |_| {
        let mut groups: Vec<(char, Vec<GlossaryEntry>)> = Vec::new();
        state.glossary.with_value(|glossary| {
            for entry in query.with(|query| glossary.search(query)) {
                let letter = entry.term.chars().next().unwrap_or(' ');
                match groups.last_mut() {
                    Some((last, entries)) if *last == letter => entries.push(entry.clone()),
                    _ => groups.push((letter, vec![entry.clone()])),
                }
            }
        });
        groups
    });
    let found = move || groups.with(|groups| groups.iter().map(|(_, e)| e.len()).sum::<usize>());

    view! {
        <main class="page glossary-page" data-testid="glossary">
            <h1 node_ref=heading tabindex="-1">"Sözlük"</h1>
            <p class="settings-note">
                "Vakalarda kalın yazılan terimlerin kısa açıklamaları. Vaka metninde bir terime "
                "tıklayarak ya da Enter'a basarak açıklamasını orada da görebilirsin."
            </p>
            <label class="glossary-search">
                "Ara "
                <input
                    type="search"
                    data-testid="glossary-search"
                    prop:value=move || query.get()
                    on:input=move |event| query.set(event_target_value(&event))
                />
            </label>
            <p class="glossary-count" role="status" data-testid="glossary-count">
                {move || match found() {
                    0 => "Aramana uyan terim yok.".to_owned(),
                    count => format!("{count} terim"),
                }}
            </p>
            {move || {
                groups
                    .get()
                    .into_iter()
                    .map(|(letter, entries)| {
                        view! {
                            <section class="glossary-group">
                                <h2>{letter.to_string()}</h2>
                                <dl>
                                    {entries.into_iter().map(|entry| view! { <Entry entry /> }).collect_view()}
                                </dl>
                            </section>
                        }
                    })
                    .collect_view()
            }}
        </main>
    }
}

/// One term, its explanation and the chapters it appears in.
#[component]
fn Entry(entry: GlossaryEntry) -> impl IntoView {
    let state = use_context::<AppState>().expect("app state");
    let chapters: Vec<(usize, String)> = state.glossary.with_value(|glossary| {
        state.chapters.with_value(|chapters| {
            chapters
                .iter()
                .enumerate()
                .filter(|(_, chapter)| glossary.occurs_in(&entry, &chapter.text.plain_case_text()))
                .map(|(index, chapter)| (index, chapter.text.title.clone()))
                .collect()
        })
    });
    view! {
        <div class="glossary-entry" data-testid=format!("glossary-{}", entry.id)>
            <dt>{entry.term}</dt>
            <dd>
                <p>{entry.definition}</p>
                <p class="glossary-chapters">
                    "Geçtiği bölümler: "
                    {chapters
                        .into_iter()
                        .enumerate()
                        .map(|(position, (index, title))| {
                            view! {
                                {(position > 0).then_some(", ")}
                                <button
                                    type="button"
                                    class="link"
                                    on:click=move |_| state.page.set(Page::Play(index))
                                >
                                    {title}
                                </button>
                            }
                        })
                        .collect_view()}
                </p>
            </dd>
        </div>
    }
}

/// A bold term of the case text that has a glossary entry: a button that
/// opens its explanation below the line. Enter or a click opens and closes
/// it; Esc, or moving the focus elsewhere, closes it.
#[component]
pub fn TermLink(
    text: String,
    entry: GlossaryEntry,
    /// The number of this term in the case text; ids depend on it.
    number: usize,
    /// The term whose explanation is open; one at a time.
    open: RwSignal<Option<usize>>,
) -> impl IntoView {
    let button = NodeRef::<html::Button>::new();
    let popup = NodeRef::<html::Span>::new();
    let is_open = move || open.get() == Some(number);
    let popup_id = format!("term-popup-{number}");
    let title_id = format!("term-title-{number}");
    let labelled_by = title_id.clone();
    // Below the term's last line, measured when the explanation opens.
    let top = RwSignal::new(String::new());

    let close = move |refocus: bool| {
        if open.get_untracked() == Some(number) {
            open.set(None);
            if refocus && let Some(button) = button.get_untracked() {
                let _ = button.focus();
            }
        }
    };
    let toggle = move |_| {
        if is_open() {
            close(false);
        } else {
            if let Some(button) = button.get_untracked() {
                let below = button.offset_top() + button.offset_height() + 4;
                top.set(format!("{below}px"));
            }
            open.set(Some(number));
        }
    };
    let on_key = move |event: KeyboardEvent| {
        if event.key() == "Escape" && is_open() {
            event.prevent_default();
            event.stop_propagation();
            close(true);
        }
    };
    // Focus moves into the explanation when it opens, so a screen reader
    // reads it and Esc reaches it.
    Effect::new(move || {
        if is_open()
            && let Some(popup) = popup.get()
        {
            let _ = popup.focus();
        }
    });
    let on_focus_out = move |event: web_sys::FocusEvent| {
        let target = event
            .related_target()
            .and_then(|target| target.dyn_into::<web_sys::Node>().ok());
        let inside = |node: Option<web_sys::Node>| {
            target
                .as_ref()
                .is_some_and(|target| node.is_some_and(|node| node.contains(Some(target))))
        };
        let in_popup = inside(popup.get_untracked().map(Into::into));
        let on_button = inside(button.get_untracked().map(Into::into));
        if !in_popup && !on_button {
            close(false);
        }
    };

    let term = entry.term.clone();
    view! {
        <strong class="term">
            <button
                type="button"
                class="term-link"
                node_ref=button
                data-glossary=entry.id.clone()
                aria-expanded=move || is_open().to_string()
                aria-controls=popup_id.clone()
                on:click=toggle
                on:keydown=on_key
            >
                {text}
            </button>
        </strong>
        <span
            class="term-popup"
            id=popup_id
            role="dialog"
            aria-labelledby=labelled_by
            tabindex="-1"
            node_ref=popup
            hidden=move || !is_open()
            style:top=move || top.get()
            data-testid="term-popup"
            on:keydown=on_key
            on:focusout=on_focus_out
        >
            <span class="term-popup-title" id=title_id>
                {term}
            </span>
            <span class="term-popup-text">{entry.definition}</span>
            <button type="button" class="term-popup-close" on:click=move |_| close(true)>
                "Kapat"
            </button>
        </span>
    }
}
