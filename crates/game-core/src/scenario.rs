//! Scenario files: versioned JSON that describes one chapter.
//!
//! The file types here are separate from the domain types so the format can
//! evolve (v2, v3, ...) without changing the core. Loading happens in two
//! steps: read `format_version` alone and reject versions the core does not
//! support, then parse the whole file. Unknown fields are errors, so a typo
//! in a field name never passes silently.
//!
//! After parsing, the chapter is validated ([`Chapter::validate`]): unknown
//! block ids, contradicting orders, required blocks missing from the
//! palette and similar content problems reject the file before it opens.
//!
//! # Format, version 1
//!
//! ```json
//! {
//!   "format_version": 1,
//!   "id": "ticket-launch",
//!   "title": "…",
//!   "learning_goal": "…",
//!   "case_text": "First paragraph.\n\nSecond paragraph.",
//!   "task": "…",
//!   "topic": "traffic",
//!   "difficulty": "beginner",
//!   "palette": [
//!     { "id": "authentication", "name": "Authentication",
//!       "description": "…", "max_instances": 1 }
//!   ],
//!   "zones": [ { "id": "request-chain", "name": "…", "description": "…" } ],
//!   "requirements": [
//!     { "id": "K2", "type": "present", "block": "authentication",
//!       "zone": "request-chain",
//!       "messages": { "satisfied": "…", "pending": "…", "violated": "…" },
//!       "condition": "…" },
//!     { "id": "K4", "type": "before", "first": "ip-rate-limiter",
//!       "then": "authentication", "zone": "request-chain", "messages": { … } },
//!     { "id": "K6", "type": "placed_in", "block": "apply-discount",
//!       "zone": "business-layer", "messages": { … } }
//!   ],
//!   "restrictions": [
//!     { "id": "no-shared-cache", "type": "forbidden",
//!       "block": "shared-response-cache",
//!       "messages": { "violated": "…", "resolved": "…" },
//!       "condition": "…" },
//!     { "id": "one-cache", "type": "at_most", "block": "…", "max": 1,
//!       "messages": { … } }
//!   ]
//! }
//! ```
//!
//! `topic` (a topic id from `scenarios/topics.json`, see [`Topic`](crate::Topic))
//! and `difficulty` (`beginner`, `intermediate` or `advanced`) place the
//! chapter in the chapter library; both may be left out.
//! `max_instances`, a zone's `description` (shown under its name; default: a
//! fixed entry point) and `accepts` (a zone's accepted block ids) may be
//! left out: no limit, the default text, every block accepted. In `messages`, a sentence a rule can
//! never show (a `present` rule is never violated) may be left out.
//! `condition` is the case condition the rule checks, quoted word for word
//! from `case_text` without its emphasis markers (`**term**`, `==hint==`;
//! see [`Emphasis`](crate::Emphasis)); the chapter summary pairs each
//! decision with it (F07).

use std::error::Error;
use std::fmt;

use serde::Deserialize;

use crate::{
    Block, BlockId, Chapter, ChapterText, Difficulty, Palette, Requirement, RequirementKind,
    RequirementMessages, Restriction, RestrictionKind, RestrictionMessages, RuleId, RuleSet,
    SCENARIO_FORMAT_VERSION, ValidationIssue, Zone, ZoneId,
};

/// Why a scenario file could not be loaded.
#[derive(Debug)]
#[non_exhaustive]
pub enum ScenarioError {
    /// The file declares a format version the core cannot read.
    UnsupportedVersion {
        /// Version in the file.
        found: u32,
        /// Version the core reads.
        supported: u32,
    },
    /// The file is not valid JSON or does not match the format; the
    /// message names the line, column and field.
    Format(serde_json::Error),
    /// The file parses but its content has problems; all are listed.
    Invalid(Vec<ValidationIssue>),
}

impl fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion { found, supported } => write!(
                f,
                "scenario format version {found} is not supported; this build reads version {supported}"
            ),
            Self::Format(error) => write!(f, "invalid scenario file: {error}"),
            Self::Invalid(issues) => {
                write!(f, "scenario content has {} problem(s):", issues.len())?;
                for issue in issues {
                    write!(f, "\n- {issue}")?;
                }
                Ok(())
            }
        }
    }
}

impl Error for ScenarioError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Format(error) => Some(error),
            Self::UnsupportedVersion { .. } | Self::Invalid(_) => None,
        }
    }
}

impl Chapter {
    /// Loads a chapter from a scenario file's JSON text and validates it.
    pub fn from_json(json: &str) -> Result<Self, ScenarioError> {
        let Header { format_version } =
            serde_json::from_str(json).map_err(ScenarioError::Format)?;
        if format_version != SCENARIO_FORMAT_VERSION {
            return Err(ScenarioError::UnsupportedVersion {
                found: format_version,
                supported: SCENARIO_FORMAT_VERSION,
            });
        }
        let file: v1::ScenarioFile = serde_json::from_str(json).map_err(ScenarioError::Format)?;
        let chapter = Chapter::from(file);
        chapter.validate().map_err(ScenarioError::Invalid)?;
        Ok(chapter)
    }
}

#[derive(Deserialize)]
struct Header {
    format_version: u32,
}

mod v1 {
    use super::*;

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ScenarioFile {
        #[allow(dead_code, reason = "checked by Header before this parse")]
        format_version: u32,
        id: String,
        title: String,
        learning_goal: String,
        case_text: String,
        task: String,
        #[serde(default)]
        topic: Option<String>,
        #[serde(default)]
        difficulty: Option<Difficulty>,
        palette: Vec<BlockFile>,
        zones: Vec<ZoneFile>,
        #[serde(default)]
        requirements: Vec<RequirementFile>,
        #[serde(default)]
        restrictions: Vec<RestrictionFile>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct BlockFile {
        id: String,
        name: String,
        description: String,
        #[serde(default)]
        max_instances: Option<usize>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ZoneFile {
        id: String,
        name: String,
        #[serde(default)]
        description: Option<String>,
        #[serde(default)]
        accepts: Option<Vec<String>>,
    }

    // Internally tagged enums instead of `flatten`: serde ignores
    // `deny_unknown_fields` on structs with flattened fields.
    #[derive(Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
    enum RequirementFile {
        Present {
            id: String,
            block: String,
            zone: String,
            #[serde(default)]
            messages: RequirementMessagesFile,
            #[serde(default)]
            condition: String,
        },
        Before {
            id: String,
            first: String,
            then: String,
            zone: String,
            #[serde(default)]
            messages: RequirementMessagesFile,
            #[serde(default)]
            condition: String,
        },
        PlacedIn {
            id: String,
            block: String,
            zone: String,
            #[serde(default)]
            messages: RequirementMessagesFile,
            #[serde(default)]
            condition: String,
        },
    }

    #[derive(Deserialize, Default)]
    #[serde(deny_unknown_fields)]
    struct RequirementMessagesFile {
        #[serde(default)]
        satisfied: String,
        #[serde(default)]
        pending: String,
        #[serde(default)]
        violated: String,
    }

    #[derive(Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
    enum RestrictionFile {
        Forbidden {
            id: String,
            block: String,
            #[serde(default)]
            messages: RestrictionMessagesFile,
            #[serde(default)]
            condition: String,
        },
        AtMost {
            id: String,
            block: String,
            max: usize,
            #[serde(default)]
            messages: RestrictionMessagesFile,
            #[serde(default)]
            condition: String,
        },
    }

    #[derive(Deserialize, Default)]
    #[serde(deny_unknown_fields)]
    struct RestrictionMessagesFile {
        #[serde(default)]
        violated: String,
        #[serde(default)]
        resolved: String,
    }

    impl From<ScenarioFile> for Chapter {
        fn from(file: ScenarioFile) -> Self {
            Chapter {
                text: ChapterText {
                    id: file.id,
                    title: file.title,
                    learning_goal: file.learning_goal,
                    case_text: file.case_text,
                    task: file.task,
                    topic: file.topic,
                    difficulty: file.difficulty,
                },
                palette: Palette::new(file.palette.into_iter().map(Block::from).collect()),
                zones: file.zones.into_iter().map(Zone::from).collect(),
                rules: RuleSet {
                    requirements: file.requirements.into_iter().map(Into::into).collect(),
                    restrictions: file.restrictions.into_iter().map(Into::into).collect(),
                },
            }
        }
    }

    impl From<BlockFile> for Block {
        fn from(file: BlockFile) -> Self {
            Block {
                id: BlockId::new(file.id),
                name: file.name,
                description: file.description,
                max_instances: file.max_instances,
            }
        }
    }

    impl From<ZoneFile> for Zone {
        fn from(file: ZoneFile) -> Self {
            Zone {
                id: ZoneId::new(file.id),
                name: file.name,
                description: file.description,
                accepts: file
                    .accepts
                    .map(|ids| ids.into_iter().map(BlockId::new).collect()),
            }
        }
    }

    impl From<RequirementFile> for Requirement {
        fn from(file: RequirementFile) -> Self {
            let (id, kind, messages, condition) = match file {
                RequirementFile::Present {
                    id,
                    block,
                    zone,
                    messages,
                    condition,
                } => (
                    id,
                    RequirementKind::Present {
                        block: BlockId::new(block),
                        zone: ZoneId::new(zone),
                    },
                    messages,
                    condition,
                ),
                RequirementFile::Before {
                    id,
                    first,
                    then,
                    zone,
                    messages,
                    condition,
                } => (
                    id,
                    RequirementKind::Before {
                        first: BlockId::new(first),
                        then: BlockId::new(then),
                        zone: ZoneId::new(zone),
                    },
                    messages,
                    condition,
                ),
                RequirementFile::PlacedIn {
                    id,
                    block,
                    zone,
                    messages,
                    condition,
                } => (
                    id,
                    RequirementKind::PlacedIn {
                        block: BlockId::new(block),
                        zone: ZoneId::new(zone),
                    },
                    messages,
                    condition,
                ),
            };
            Requirement {
                id: RuleId::new(id),
                kind,
                messages: RequirementMessages {
                    satisfied: messages.satisfied,
                    pending: messages.pending,
                    violated: messages.violated,
                },
                condition,
            }
        }
    }

    impl From<RestrictionFile> for Restriction {
        fn from(file: RestrictionFile) -> Self {
            let (id, kind, messages, condition) = match file {
                RestrictionFile::Forbidden {
                    id,
                    block,
                    messages,
                    condition,
                } => (
                    id,
                    RestrictionKind::Forbidden {
                        block: BlockId::new(block),
                    },
                    messages,
                    condition,
                ),
                RestrictionFile::AtMost {
                    id,
                    block,
                    max,
                    messages,
                    condition,
                } => (
                    id,
                    RestrictionKind::AtMost {
                        block: BlockId::new(block),
                        max,
                    },
                    messages,
                    condition,
                ),
            };
            Restriction {
                id: RuleId::new(id),
                kind,
                messages: RestrictionMessages {
                    violated: messages.violated,
                    resolved: messages.resolved,
                },
                condition,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"{
        "format_version": 1,
        "id": "tiny",
        "title": "Tiny",
        "learning_goal": "",
        "case_text": "Use A.",
        "task": "",
        "palette": [ { "id": "a", "name": "A", "description": "" } ],
        "zones": [ { "id": "z", "name": "Z" } ],
        "requirements": [
            { "id": "R", "type": "present", "block": "a", "zone": "z",
              "messages": { "satisfied": "s", "pending": "p" },
              "condition": "Use A." }
        ]
    }"#;

    #[test]
    fn loads_a_minimal_file_with_defaults() {
        let chapter = Chapter::from_json(MINIMAL).unwrap();
        assert_eq!(chapter.text.id, "tiny");
        assert_eq!(chapter.palette.blocks()[0].max_instances, None);
        assert_eq!(chapter.zones[0].accepts, None);
        assert_eq!(chapter.zones[0].description, None);
        assert_eq!(chapter.rules.requirements.len(), 1);
        assert!(chapter.rules.restrictions.is_empty());
    }

    #[test]
    fn loads_placed_in_rules_and_zone_descriptions() {
        let json = MINIMAL
            .replace(
                r#""name": "Z" }"#,
                r#""name": "Z", "description": "Katman" }"#,
            )
            .replace(
                r#""type": "present", "block": "a", "zone": "z",
              "messages": { "satisfied": "s", "pending": "p" },"#,
                r#""type": "placed_in", "block": "a", "zone": "z",
              "messages": { "satisfied": "s", "pending": "p", "violated": "v" },"#,
            );
        let chapter = Chapter::from_json(&json).unwrap();
        assert_eq!(chapter.zones[0].description.as_deref(), Some("Katman"));
        assert_eq!(
            chapter.rules.requirements[0].kind,
            RequirementKind::PlacedIn {
                block: "a".into(),
                zone: "z".into()
            }
        );

        // Unlike `present`, the rule can be violated, so it needs that sentence.
        let json = json.replace(r#", "violated": "v""#, "");
        let error = Chapter::from_json(&json).unwrap_err();
        assert!(error.to_string().contains("violated"), "{error}");
    }

    #[test]
    fn rejects_unsupported_versions_before_reading_the_rest() {
        // A future file may have fields v1 does not know; the version error
        // must win over the format error.
        let json = r#"{ "format_version": 2, "something_new": true }"#;
        let error = Chapter::from_json(json).unwrap_err();
        assert!(matches!(
            error,
            ScenarioError::UnsupportedVersion {
                found: 2,
                supported: 1
            }
        ));
        assert_eq!(
            error.to_string(),
            "scenario format version 2 is not supported; this build reads version 1"
        );
    }

    #[test]
    fn missing_version_is_a_format_error() {
        let error = Chapter::from_json(r#"{ "id": "x" }"#).unwrap_err();
        assert!(matches!(error, ScenarioError::Format(_)));
        assert!(error.to_string().contains("format_version"), "{error}");
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let json = MINIMAL.replace(r#""task": """#, r#""task": "", "tsak": """#);
        let error = Chapter::from_json(&json).unwrap_err();
        assert!(error.to_string().contains("tsak"), "{error}");

        let json = MINIMAL.replace(r#""description": """#, r#""descripton": """#);
        let error = Chapter::from_json(&json).unwrap_err();
        assert!(error.to_string().contains("descripton"), "{error}");
    }

    #[test]
    fn unknown_fields_inside_rules_are_rejected() {
        let json = MINIMAL.replace(
            r#""zones""#,
            r#""restrictions": [ { "id": "R", "type": "forbidden", "block": "a", "mesages": {} } ], "zones""#,
        );
        let error = Chapter::from_json(&json).unwrap_err();
        assert!(error.to_string().contains("mesages"), "{error}");
    }

    #[test]
    fn unknown_rule_types_are_rejected() {
        let json = MINIMAL.replace(
            r#""zones""#,
            r#""requirements": [ { "id": "R", "type": "after", "block": "a", "zone": "z" } ], "zones""#,
        );
        let error = Chapter::from_json(&json).unwrap_err();
        assert!(error.to_string().contains("after"), "{error}");
    }

    #[test]
    fn content_problems_reject_the_file() {
        let json = MINIMAL.replace(r#""block": "a""#, r#""block": "b""#);
        let error = Chapter::from_json(&json).unwrap_err();
        assert!(matches!(&error, ScenarioError::Invalid(issues) if issues.len() == 1));
        assert_eq!(
            error.to_string(),
            "scenario content has 1 problem(s):\n- rule `R` requires block `b`, which is not in the palette"
        );
    }

    #[test]
    fn invalid_json_reports_line_and_column() {
        let error = Chapter::from_json("{\n  \"format_version\": 1,\n  oops\n}").unwrap_err();
        assert!(error.to_string().contains("line 3"), "{error}");
    }
}
