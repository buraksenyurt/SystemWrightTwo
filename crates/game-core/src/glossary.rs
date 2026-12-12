//! The glossary: short explanations of the terms the case texts mark
//! bold, linked from the text and listed on their own page.
//!
//! Turkish adds suffixes to words (`kimlik hizmetine`, `kimlik hizmetinde`),
//! so an entry does not list every spelling; it lists **stems** that must
//! start a word of the bold term. Matching ignores case and Turkish letters.
//! A stem stops before a letter that softens under a suffix: `önbelle` for
//! `önbellek` / `önbelleğe`, `takli` for `taklit` / `taklidi`.
//! When several entries match one term, the stem that appears first wins,
//! and among those the longest.
//!
//! # `glossary.json`
//!
//! ```json
//! {
//!   "format_version": 1,
//!   "entries": [
//!     { "id": "rate-limiting", "term": "Kota (rate limiting)",
//!       "stems": ["kota"], "definition": "…" }
//!   ]
//! }
//! ```

use serde::Deserialize;

use crate::text::{fold, starts_word, turkish_sort_key};

/// Version of the glossary file format this core reads.
pub const GLOSSARY_FORMAT_VERSION: u32 = 1;

/// One term and its explanation.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlossaryEntry {
    /// Stable identifier.
    pub id: String,
    /// The term as the glossary page lists it.
    pub term: String,
    /// Word stems a bold term must contain to link here.
    pub stems: Vec<String>,
    /// One to three sentences, in the player's language.
    pub definition: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GlossaryFile {
    format_version: u32,
    entries: Vec<GlossaryEntry>,
}

/// Every glossary entry, in Turkish alphabetical order of their terms.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Glossary {
    entries: Vec<GlossaryEntry>,
    /// Folded stems, one list per entry, in entry order.
    stems: Vec<Vec<String>>,
}

impl Glossary {
    /// Reads `glossary.json`. Fails on another format version, a malformed
    /// file, a repeated id, an empty term, definition or stem, or a stem
    /// that two entries share.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let file: GlossaryFile = serde_json::from_str(json).map_err(|error| error.to_string())?;
        if file.format_version != GLOSSARY_FORMAT_VERSION {
            return Err(format!(
                "glossary format version {} is not supported (supported: {GLOSSARY_FORMAT_VERSION})",
                file.format_version
            ));
        }
        let mut entries = file.entries;
        entries.sort_by_cached_key(|entry| turkish_sort_key(&entry.term));
        let stems: Vec<Vec<String>> = entries
            .iter()
            .map(|entry| entry.stems.iter().map(|stem| fold(stem.trim())).collect())
            .collect();
        for (index, entry) in entries.iter().enumerate() {
            if entries[..index].iter().any(|other| other.id == entry.id) {
                return Err(format!("glossary id `{}` is used more than once", entry.id));
            }
            if entry.term.trim().is_empty() || entry.definition.trim().is_empty() {
                return Err(format!(
                    "glossary entry `{}` needs a term and a definition",
                    entry.id
                ));
            }
            if stems[index].is_empty() || stems[index].iter().any(String::is_empty) {
                return Err(format!(
                    "glossary entry `{}` has an empty stem list or stem",
                    entry.id
                ));
            }
            for stem in &stems[index] {
                if let Some(other) = (0..index).find(|&other| stems[other].contains(stem)) {
                    return Err(format!(
                        "stem `{stem}` belongs to both `{}` and `{}`",
                        entries[other].id, entry.id
                    ));
                }
            }
        }
        Ok(Self { entries, stems })
    }

    /// Every entry, in Turkish alphabetical order.
    pub fn entries(&self) -> &[GlossaryEntry] {
        &self.entries
    }

    /// The entry with id `id`.
    pub fn get(&self, id: &str) -> Option<&GlossaryEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// The entry a bold term of the case text links to, if any.
    pub fn entry_for(&self, term: &str) -> Option<&GlossaryEntry> {
        let term = fold(term);
        let term = term.as_str();
        self.stems
            .iter()
            .enumerate()
            .flat_map(|(index, stems)| {
                stems.iter().filter_map(move |stem| {
                    starts_word(term, stem).map(|at| (at, std::cmp::Reverse(stem.len()), index))
                })
            })
            .min()
            .map(|(_, _, index)| &self.entries[index])
    }

    /// Whether one of `entry`'s stems starts a word of `text`.
    pub fn occurs_in(&self, entry: &GlossaryEntry, text: &str) -> bool {
        let text = fold(text);
        self.entries
            .iter()
            .position(|known| known.id == entry.id)
            .is_some_and(|index| {
                self.stems[index]
                    .iter()
                    .any(|stem| starts_word(&text, stem).is_some())
            })
    }

    /// Entries whose term or definition contains every word of `query`,
    /// ignoring case and Turkish letters; all entries for an empty query.
    pub fn search(&self, query: &str) -> Vec<&GlossaryEntry> {
        let words: Vec<String> = fold(query).split_whitespace().map(str::to_owned).collect();
        self.entries
            .iter()
            .filter(|entry| {
                let text = fold(&format!("{} {}", entry.term, entry.definition));
                words.iter().all(|word| text.contains(word.as_str()))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{ "format_version": 1, "entries": [
        { "id": "sunum", "term": "Sunum katmanı", "stems": ["sunum katman"], "definition": "HTTP'ye özgü işler." },
        { "id": "katmanli", "term": "Katmanlı mimari", "stems": ["katmanli", "sunum, is ve veri"], "definition": "Katmanlara ayırmak." },
        { "id": "gateway", "term": "Ağ geçidi", "stems": ["ag gecid"], "definition": "İsteklerin giriş kapısı." },
        { "id": "zincir", "term": "İstek zinciri", "stems": ["istek zincir"], "definition": "Sırayla çalışan adımlar." },
        { "id": "cache", "term": "Önbellek", "stems": ["önbelle"], "definition": "Yanıtları saklar." }
    ] }"#;

    fn glossary() -> Glossary {
        Glossary::from_json(SAMPLE).unwrap()
    }

    fn linked(term: &str) -> Option<String> {
        glossary().entry_for(term).map(|entry| entry.id.clone())
    }

    #[test]
    fn lists_entries_in_turkish_order() {
        let terms: Vec<_> = glossary()
            .entries()
            .iter()
            .map(|e| e.term.clone())
            .collect();
        assert_eq!(
            terms,
            [
                "Ağ geçidi",
                "İstek zinciri",
                "Katmanlı mimari",
                "Önbellek",
                "Sunum katmanı"
            ]
        );
    }

    #[test]
    fn links_inflected_terms_by_stem() {
        assert_eq!(linked("ortak bir önbellekte").as_deref(), Some("cache"));
        assert_eq!(linked("ONBELLEĞE").as_deref(), Some("cache"));
        assert_eq!(linked("Sunum katmanı").as_deref(), Some("sunum"));
        assert_eq!(linked("üç katmanlı bir yapı").as_deref(), Some("katmanli"));
        assert_eq!(linked("KDV oranı").as_deref(), None);
        // A stem must start a word.
        assert_eq!(linked("bulutönbellek").as_deref(), None);
    }

    #[test]
    fn the_first_and_then_the_longest_stem_wins() {
        // Both stems appear; the gateway comes first in the term.
        assert_eq!(
            linked("ağ geçidindeki istek zincirini").as_deref(),
            Some("gateway")
        );
        // "sunum" stems of two entries start at the same place.
        assert_eq!(
            linked("sunum, iş ve veri erişimi").as_deref(),
            Some("katmanli")
        );
    }

    #[test]
    fn searches_terms_and_definitions() {
        let ids = |query: &str| {
            glossary()
                .search(query)
                .iter()
                .map(|entry| entry.id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("").len(), 5);
        assert_eq!(ids("GECIDI"), ["gateway"]);
        assert_eq!(ids("sırayla"), ["zincir"]);
        assert!(ids("kuyruk").is_empty());
    }

    #[test]
    fn rejects_bad_glossaries() {
        let entry = |id: &str, stems: &str, definition: &str| {
            format!(
                r#"{{ "id": "{id}", "term": "T", "stems": {stems}, "definition": "{definition}" }}"#
            )
        };
        let file = |entries: &[String]| {
            format!(
                r#"{{ "format_version": 1, "entries": [{}] }}"#,
                entries.join(",")
            )
        };
        for json in [
            r#"{ "format_version": 2, "entries": [] }"#.to_owned(),
            file(&[entry("a", r#"["x"]"#, "d"), entry("a", r#"["y"]"#, "d")]),
            file(&[entry("a", r#"["x"]"#, " ")]),
            file(&[entry("a", "[]", "d")]),
            file(&[entry("a", r#"[" "]"#, "d")]),
            // Folded, these are the same stem.
            file(&[
                entry("a", r#"["önbellek"]"#, "d"),
                entry("b", r#"["ONBELLEK"]"#, "d"),
            ]),
        ] {
            assert!(Glossary::from_json(&json).is_err(), "{json}");
        }
    }
}
