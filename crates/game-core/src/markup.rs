//! Inline emphasis in the case text.
//!
//! Two markers, neither of which nests:
//!
//! - `**…**` marks a key term ([`Emphasis::Term`], shown bold);
//! - `==…==` marks a hint ([`Emphasis::Hint`], shown in colour).
//!
//! Markers never cross a paragraph break. Rule conditions are quoted from
//! the text without its markers ([`ChapterText::plain_case_text`]).
//!
//! [`ChapterText::plain_case_text`]: crate::ChapterText::plain_case_text

use std::fmt;

/// How a piece of case text is emphasised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emphasis {
    /// Ordinary text.
    Plain,
    /// A key term of the case.
    Term,
    /// A word or phrase that hints at a decision.
    Hint,
}

impl Emphasis {
    fn marker(self) -> &'static str {
        match self {
            Self::Plain => "",
            Self::Term => "**",
            Self::Hint => "==",
        }
    }
}

/// A run of case text with one emphasis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    /// The text, without markers.
    pub text: String,
    /// How it is emphasised.
    pub emphasis: Emphasis,
}

/// Why a paragraph's markers cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupError {
    /// A marker is opened but not closed in the same paragraph.
    Unclosed(&'static str),
    /// A marker is opened inside another one; markers do not nest.
    Nested(&'static str),
    /// A marker pair encloses no text.
    Empty(&'static str),
}

impl fmt::Display for MarkupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unclosed(marker) => write!(f, "`{marker}` is not closed in its paragraph"),
            Self::Nested(marker) => write!(f, "`{marker}` is opened inside another marker"),
            Self::Empty(marker) => write!(f, "`{marker}{marker}` encloses no text"),
        }
    }
}

/// Splits one paragraph into spans. Adjacent plain text is merged and empty
/// plain spans are left out.
pub(crate) fn parse(paragraph: &str) -> Result<Vec<Span>, MarkupError> {
    let mut spans = Vec::new();
    let mut current = Emphasis::Plain;
    let mut rest = paragraph;
    loop {
        let next = [Emphasis::Term, Emphasis::Hint]
            .into_iter()
            .filter_map(|emphasis| Some((rest.find(emphasis.marker())?, emphasis)))
            .min_by_key(|(at, _)| *at);
        let Some((at, marker)) = next else {
            if current != Emphasis::Plain {
                return Err(MarkupError::Unclosed(current.marker()));
            }
            push(&mut spans, rest, Emphasis::Plain);
            return Ok(spans);
        };
        let text = &rest[..at];
        rest = &rest[at + marker.marker().len()..];
        if current == Emphasis::Plain {
            push(&mut spans, text, Emphasis::Plain);
            current = marker;
        } else if marker == current {
            if text.trim().is_empty() {
                return Err(MarkupError::Empty(marker.marker()));
            }
            push(&mut spans, text, current);
            current = Emphasis::Plain;
        } else {
            return Err(MarkupError::Nested(marker.marker()));
        }
    }
}

fn push(spans: &mut Vec<Span>, text: &str, emphasis: Emphasis) {
    if text.is_empty() {
        return;
    }
    if emphasis == Emphasis::Plain
        && let Some(last) = spans.last_mut()
        && last.emphasis == Emphasis::Plain
    {
        last.text.push_str(text);
        return;
    }
    spans.push(Span {
        text: text.to_owned(),
        emphasis,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(text: &str, emphasis: Emphasis) -> Span {
        Span {
            text: text.into(),
            emphasis,
        }
    }

    #[test]
    fn plain_text_is_one_span() {
        assert_eq!(
            parse("Düz metin."),
            Ok(vec![span("Düz metin.", Emphasis::Plain)])
        );
        assert_eq!(parse(""), Ok(vec![]));
    }

    #[test]
    fn reads_terms_and_hints() {
        assert_eq!(
            parse("Bir **ağ geçidi** isteği ==hemen reddeder==."),
            Ok(vec![
                span("Bir ", Emphasis::Plain),
                span("ağ geçidi", Emphasis::Term),
                span(" isteği ", Emphasis::Plain),
                span("hemen reddeder", Emphasis::Hint),
                span(".", Emphasis::Plain),
            ])
        );
        assert_eq!(
            parse("**IP**==kota=="),
            Ok(vec![
                span("IP", Emphasis::Term),
                span("kota", Emphasis::Hint)
            ])
        );
    }

    #[test]
    fn rejects_broken_markers() {
        assert_eq!(parse("Bir **terim"), Err(MarkupError::Unclosed("**")));
        assert_eq!(parse("==a **b** c=="), Err(MarkupError::Nested("**")));
        assert_eq!(parse("Boş ** ** terim"), Err(MarkupError::Empty("**")));
    }
}
