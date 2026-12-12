//! The chapter library: topics, chapter status and the search and filters
//! the player finds chapters with.
//!
//! Topics come from `scenarios/topics.json`; their order there is the
//! order of the library's groups. A chapter names its topic and difficulty
//! in its scenario file ([`ChapterText::topic`], [`ChapterText::difficulty`]).
//!
//! # `topics.json`
//!
//! ```json
//! {
//!   "format_version": 1,
//!   "topics": [
//!     { "id": "traffic", "title": "…", "description": "…" }
//!   ]
//! }
//! ```

use serde::Deserialize;

use crate::text::fold;
use crate::{ChapterProgress, ChapterText, Difficulty};

/// Version of the topics file format this core reads.
pub const TOPICS_FORMAT_VERSION: u32 = 1;

/// A group of chapters in the library.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topic {
    /// Stable identifier that scenario files refer to.
    pub id: String,
    /// Heading shown in the library.
    pub title: String,
    /// One sentence under the heading.
    pub description: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TopicsFile {
    format_version: u32,
    topics: Vec<Topic>,
}

impl Topic {
    /// Reads `topics.json`, in file order. Fails on another format version,
    /// a malformed file or a repeated id.
    pub fn list_from_json(json: &str) -> Result<Vec<Topic>, String> {
        let file: TopicsFile = serde_json::from_str(json).map_err(|error| error.to_string())?;
        if file.format_version != TOPICS_FORMAT_VERSION {
            return Err(format!(
                "topics format version {} is not supported (supported: {TOPICS_FORMAT_VERSION})",
                file.format_version
            ));
        }
        for (index, topic) in file.topics.iter().enumerate() {
            if file.topics[..index]
                .iter()
                .any(|other| other.id == topic.id)
            {
                return Err(format!("topic id `{}` is used more than once", topic.id));
            }
        }
        Ok(file.topics)
    }
}

/// Where the player stands in a chapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChapterStatus {
    /// No move saved and never completed.
    NotStarted,
    /// An attempt with moves is saved, and the chapter was never completed.
    InProgress,
    /// Completed in some attempt, whatever the current attempt shows.
    Completed,
}

impl ChapterStatus {
    /// Every status, in the order a player meets them.
    pub const ALL: [ChapterStatus; 3] = [Self::NotStarted, Self::InProgress, Self::Completed];

    /// The status saved `progress` gives a chapter.
    pub fn of(progress: Option<&ChapterProgress>) -> Self {
        match progress {
            Some(progress) if progress.completed => Self::Completed,
            Some(progress) if !progress.moves.is_empty() || progress.attempt > 1 => {
                Self::InProgress
            }
            _ => Self::NotStarted,
        }
    }
}

/// What the player searches and filters the library by. The default shows
/// every chapter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryFilter {
    /// Words that must all appear in the title or the learning goal.
    /// Case, Turkish dotted and dotless i and Turkish letters do not matter:
    /// `ogrenci` finds `Öğrenci`.
    pub query: String,
    /// Only chapters with this status.
    pub status: Option<ChapterStatus>,
    /// Only chapters with this difficulty.
    pub difficulty: Option<Difficulty>,
}

impl LibraryFilter {
    /// Whether the chapter `text`, with saved `progress`, passes the filter.
    pub fn matches(&self, text: &ChapterText, progress: Option<&ChapterProgress>) -> bool {
        if self
            .status
            .is_some_and(|status| status != ChapterStatus::of(progress))
        {
            return false;
        }
        if self.difficulty.is_some() && self.difficulty != text.difficulty {
            return false;
        }
        let haystack = fold(&format!("{} {}", text.title, text.learning_goal));
        fold(&self.query)
            .split_whitespace()
            .all(|word| haystack.contains(word))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Move;
    use crate::fixtures::{AUTH, place};

    fn text(title: &str, goal: &str, difficulty: Option<Difficulty>) -> ChapterText {
        ChapterText {
            title: title.into(),
            learning_goal: goal.into(),
            difficulty,
            ..ChapterText::default()
        }
    }

    fn progress(completed: bool, attempt: u32, moves: Vec<Move>) -> ChapterProgress {
        ChapterProgress {
            completed,
            best_score: completed.then_some(50),
            attempt,
            moves,
            assisted: false,
        }
    }

    #[test]
    fn reads_topics_in_file_order() {
        let topics = Topic::list_from_json(
            r#"{ "format_version": 1, "topics": [
                { "id": "b", "title": "B", "description": "" },
                { "id": "a", "title": "A", "description": "" } ] }"#,
        )
        .unwrap();
        let ids: Vec<_> = topics.iter().map(|topic| topic.id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
    }

    #[test]
    fn rejects_bad_topic_files() {
        for json in [
            r#"{ "format_version": 2, "topics": [] }"#,
            r#"{ "format_version": 1, "topics": [ { "id": "a" } ] }"#,
            r#"{ "format_version": 1, "topics": [
                { "id": "a", "title": "A", "description": "" },
                { "id": "a", "title": "B", "description": "" } ] }"#,
        ] {
            assert!(Topic::list_from_json(json).is_err(), "{json}");
        }
    }

    #[test]
    fn status_comes_from_the_save() {
        assert_eq!(ChapterStatus::of(None), ChapterStatus::NotStarted);
        let fresh = progress(false, 1, vec![]);
        assert_eq!(ChapterStatus::of(Some(&fresh)), ChapterStatus::NotStarted);
        let started = progress(false, 1, vec![place(AUTH, 0)]);
        assert_eq!(ChapterStatus::of(Some(&started)), ChapterStatus::InProgress);
        let restarted = progress(false, 2, vec![]);
        assert_eq!(
            ChapterStatus::of(Some(&restarted)),
            ChapterStatus::InProgress
        );
        let done = progress(true, 3, vec![]);
        assert_eq!(ChapterStatus::of(Some(&done)), ChapterStatus::Completed);
    }

    #[test]
    fn search_ignores_case_and_turkish_letters() {
        let chapter = text(
            "Öğrenci indirimi ve katmanlar",
            "Bir sorumluluğun hangi katmana ait olduğunu ayırt edebilmek",
            None,
        );
        let finds = |query: &str| {
            LibraryFilter {
                query: query.into(),
                ..LibraryFilter::default()
            }
            .matches(&chapter, None)
        };
        assert!(finds(""));
        assert!(finds("ogrenci"));
        assert!(finds("ÖĞRENCİ"));
        assert!(finds("  katman   sorumlu "));
        assert!(finds("AYIRT"));
        assert!(!finds("kuyruk"));
        assert!(!finds("katman kuyruk"));
    }

    #[test]
    fn filters_combine() {
        let chapter = text("Sipariş onayı", "Kuyruk", Some(Difficulty::Intermediate));
        let started = progress(false, 1, vec![place(AUTH, 0)]);
        let filter = |status, difficulty| LibraryFilter {
            query: "sipariş".into(),
            status,
            difficulty,
        };
        assert!(
            filter(
                Some(ChapterStatus::InProgress),
                Some(Difficulty::Intermediate)
            )
            .matches(&chapter, Some(&started))
        );
        assert!(!filter(Some(ChapterStatus::Completed), None).matches(&chapter, Some(&started)));
        assert!(!filter(None, Some(Difficulty::Beginner)).matches(&chapter, Some(&started)));
        // A chapter without a difficulty only shows when no difficulty is
        // chosen.
        let plain = text("Sipariş", "", None);
        assert!(filter(None, None).matches(&plain, None));
        assert!(!filter(None, Some(Difficulty::Beginner)).matches(&plain, None));
    }
}
