//! The case text and the task, in their own scrollable panel (F01).

use game_core::{ChapterText, Emphasis, Span};
use leptos::prelude::*;

use crate::AppState;
use crate::glossary::TermLink;

/// Shows the case and the task. Hiding the panel keeps it mounted, so its
/// content and the rest of the page are untouched when it opens again.
#[component]
pub fn CasePanel(text: ChapterText, open: RwSignal<bool>) -> impl IntoView {
    let paragraphs = text.paragraphs();
    // The term whose glossary explanation is open, by its number.
    let open_term = RwSignal::new(None::<usize>);
    let mut terms = 0;
    let paragraphs: Vec<_> = paragraphs
        .into_iter()
        .map(|spans| {
            spans
                .into_iter()
                .map(|span| {
                    if span.emphasis == Emphasis::Term {
                        terms += 1;
                    }
                    span_view(span, terms, open_term)
                })
                .collect_view()
        })
        .collect();

    view! {
        // tabindex makes the scrollable region reachable from the keyboard.
        <section
            id="case-panel"
            class="case-panel"
            data-testid="case-panel"
            aria-labelledby="case-heading"
            tabindex="0"
            hidden=move || !open.get()
        >
            <h2 id="case-heading">"Vaka"</h2>
            {paragraphs
                .into_iter()
                .map(|spans| view! { <p>{spans}</p> })
                .collect_view()}
            <h2>"Görev"</h2>
            <p class="task" data-testid="task">{text.task}</p>
        </section>
    }
}

/// Key terms are bold, and those in the glossary open their explanation;
/// hints are highlighted (a background as well as a
/// colour), unless the player turned hints off in the settings: then
/// they read as plain text.
fn span_view(span: Span, number: usize, open: RwSignal<Option<usize>>) -> AnyView {
    match span.emphasis {
        Emphasis::Plain => span.text.into_any(),
        Emphasis::Term => {
            let glossary = use_context::<AppState>().expect("app state").glossary;
            match glossary.with_value(|glossary| glossary.entry_for(&span.text).cloned()) {
                Some(entry) => view! { <TermLink text=span.text entry number open /> }.into_any(),
                None => view! { <strong class="term">{span.text}</strong> }.into_any(),
            }
        }
        Emphasis::Hint => {
            let settings = use_context::<AppState>().expect("app state").settings;
            view! {
                <span data-emphasis="hint" class:hint=move || settings.with(|s| s.hints)>
                    {span.text}
                </span>
            }
            .into_any()
        }
    }
}
