//! System Wright II game core.
//!
//! Owns scenarios, blocks, moves, rule states and scoring. The same scenario
//! and moves must give the same result on every target (native, WebAssembly,
//! Tauri). Tests run without opening a UI.
//!
//! The first delivery step (the rule prototype) lives in this crate;
//! see `PROJECT_OVERVIEW.md`, section 7.
//!
//! # Domain model
//!
//! - A [`Palette`] lists the [`Block`] types a chapter offers.
//! - A chapter defines [`Zone`]s. Each zone holds an ordered chain of blocks;
//!   a [`Slot`] addresses one position in one chain.
//! - A [`Design`] is the player's current arrangement: one chain per zone.
//! - A [`Move`] turns one design into the next. [`Design::apply`] never
//!   changes the design it is called on, which is what makes undo and
//!   score differences straightforward.
//!
//! A design is judged by rules:
//! a [`Requirement`] is [`Satisfied`](RuleState::Satisfied),
//! [`Pending`](RuleState::Pending) or [`Violated`](RuleState::Violated);
//! a [`Restriction`] counts each offending block instance as one violation.
//! A [`RuleSet`] turns those into an [`Evaluation`]: the design's score and
//! whether the chapter is complete. A move is worth the score difference
//! between the evaluations after and before it.
//!
//! A [`Session`] is one attempt at a chapter. It plays moves, keeps the
//! history for undo and restarts with an empty design (F06). Each move comes
//! with an [`Explanation`]: the affected block, one sentence per rule whose
//! state changed and the relations still pending (F04). A [`SaveGame`]
//! keeps the player's progress between runs and resumes an attempt by
//! replaying its moves.
//!
//! A [`Design`] only checks that zones and positions exist. A [`Chapter`]
//! adds the hard limits the editor also enforces: the block must be in the
//! palette, the zone must accept it and its instance limit must not be
//! exceeded. Decoy blocks stay placeable so the game can explain them.

#![warn(missing_docs)]

mod block;
mod chapter;
mod design;
mod explain;
#[cfg(test)]
mod fixtures;
mod glossary;
mod id;
mod library;
mod markup;
mod moves;
mod robot;
mod rules;
mod save;
mod scenario;
mod scoring;
mod session;
mod text;
mod validate;

pub use block::{Block, Palette};
pub use chapter::{Chapter, ChapterText, Difficulty};
pub use design::{Design, Slot, Zone};
pub use explain::{Explanation, RequirementMessages, RestrictionMessages, RuleChange};
pub use glossary::{GLOSSARY_FORMAT_VERSION, Glossary, GlossaryEntry};
pub use id::{BlockId, RuleId, ZoneId};
pub use library::{ChapterStatus, LibraryFilter, TOPICS_FORMAT_VERSION, Topic};
pub use markup::{Emphasis, MarkupError, Span};
pub use moves::{Move, MoveError};
pub use rules::{
    Requirement, RequirementCategory, RequirementKind, Restriction, RestrictionKind, RuleState,
};
pub use save::{ChapterProgress, Resumed, SAVE_FORMAT_VERSION, SaveGame};
pub use scenario::ScenarioError;
pub use scoring::{
    Evaluation, PENDING_POINTS, RESTRICTION_POINTS, RequirementResult, RestrictionResult, RuleSet,
    SATISFIED_POINTS, VIOLATED_POINTS,
};
pub use session::{MoveOutcome, Session};
pub use validate::ValidationIssue;

/// Version of the scenario file format the core can read.
pub const SCENARIO_FORMAT_VERSION: u32 = 1;

const _: () = assert!(SCENARIO_FORMAT_VERSION >= 1);
