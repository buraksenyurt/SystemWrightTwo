//! The player's saved progress.
//!
//! The UI keeps one [`SaveGame`] as JSON (in the desktop app's
//! `localStorage`). Per chapter it holds whether the chapter was ever
//! completed, the best completed score, and the attempt in progress as the
//! moves played in it; it also remembers the last chapter played. Chapters
//! are keyed by their scenario id, so reordering the chapter list keeps
//! progress.
//!
//! An attempt the robot played in is marked `"assisted": true`; it
//! never marks the chapter completed. The field is left out when false, so
//! saves without it read as before.
//!
//! An attempt is saved as moves rather than as a design, so resuming it
//! ([`SaveGame::resume`]) replays them through the core and brings back
//! the design, the score and the undo history together.
//!
//! # Format, version 1
//!
//! ```json
//! {
//!   "version": 1,
//!   "last_chapter": "ticket-launch",
//!   "chapters": {
//!     "ticket-launch": {
//!       "completed": true,
//!       "best_score": 50,
//!       "attempt": 2,
//!       "moves": [
//!         { "type": "place", "block": "authentication",
//!           "to": { "zone": "request-chain", "index": 0 } }
//!       ]
//!     }
//!   }
//! }
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Chapter, Move, MoveOutcome, Session};

/// Version of the save format this core reads and writes.
pub const SAVE_FORMAT_VERSION: u32 = 1;

/// Everything saved about the player's progress.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveGame {
    version: u32,
    /// Id of the chapter played last.
    #[serde(default)]
    pub last_chapter: Option<String>,
    /// Progress per chapter id.
    #[serde(default)]
    pub chapters: BTreeMap<String, ChapterProgress>,
}

/// Saved progress in one chapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterProgress {
    /// Whether the chapter was completed in any attempt.
    #[serde(default)]
    pub completed: bool,
    /// Highest score of a completed design, if the chapter was completed.
    #[serde(default)]
    pub best_score: Option<i32>,
    /// Number of the attempt in progress.
    #[serde(default = "first_attempt")]
    pub attempt: u32,
    /// Moves of the attempt in progress, oldest first.
    #[serde(default)]
    pub moves: Vec<Move>,
    /// Whether the robot played in the attempt in progress.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub assisted: bool,
}

fn first_attempt() -> u32 {
    1
}

/// A chapter opened from the save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumed {
    /// The session to play on.
    pub session: Session,
    /// The saved moves and their outcomes, oldest first; empty when nothing
    /// was saved or the save could not be replayed.
    pub played: Vec<(Move, MoveOutcome)>,
    /// Saved moves were dropped because the chapter no longer accepts them.
    pub discarded: bool,
}

impl Default for SaveGame {
    fn default() -> Self {
        Self {
            version: SAVE_FORMAT_VERSION,
            last_chapter: None,
            chapters: BTreeMap::new(),
        }
    }
}

impl SaveGame {
    /// Reads a save. Anything unreadable, or from another format version,
    /// gives an empty save: a broken save must never stop the game.
    pub fn from_json(json: &str) -> Self {
        serde_json::from_str::<Self>(json)
            .ok()
            .filter(|save| save.version == SAVE_FORMAT_VERSION)
            .unwrap_or_default()
    }

    /// The save as JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a save always serializes")
    }

    /// Saved progress in the chapter with id `chapter`.
    pub fn chapter(&self, chapter: &str) -> Option<&ChapterProgress> {
        self.chapters.get(chapter)
    }

    /// Records `session`'s current state as the chapter's attempt in
    /// progress and as the last chapter played. A complete design marks the
    /// chapter completed and may raise its best score, unless the robot
    /// played in the attempt; neither is lowered by undo or restart.
    pub fn record(&mut self, session: &Session) {
        let id = session.chapter().text.id.clone();
        let progress = self
            .chapters
            .entry(id.clone())
            .or_insert_with(|| ChapterProgress {
                completed: false,
                best_score: None,
                attempt: 1,
                moves: Vec::new(),
                assisted: false,
            });
        progress.attempt = session.attempt();
        progress.moves = session.moves().to_vec();
        progress.assisted = session.assisted();
        // A design the robot finished is not the player's.
        if session.evaluation().is_complete() && !session.assisted() {
            progress.completed = true;
            progress.best_score = progress.best_score.max(Some(session.score()));
        }
        self.last_chapter = Some(id);
    }

    /// Opens `chapter` where the save left it. When the saved moves no
    /// longer apply (the scenario changed), the attempt starts empty and
    /// [`Resumed::discarded`] is set; completion and best score stay.
    pub fn resume(&self, chapter: Chapter) -> Resumed {
        let Some(progress) = self.chapter(&chapter.text.id) else {
            return Resumed {
                session: Session::new(chapter),
                played: Vec::new(),
                discarded: false,
            };
        };
        match Session::resume(chapter.clone(), progress.attempt, &progress.moves) {
            Ok((mut session, outcomes)) => {
                if progress.assisted {
                    session.mark_assisted();
                }
                Resumed {
                    session,
                    played: progress.moves.iter().cloned().zip(outcomes).collect(),
                    discarded: false,
                }
            }
            Err(_) => Resumed {
                session: Session::resume(chapter, progress.attempt, &[])
                    .expect("no moves always resume")
                    .0,
                played: Vec::new(),
                discarded: true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{AUTH, RL, ROUTE, place, relocate, sample_chapter};

    const ID: &str = "ticket-launch";

    fn played(moves: &[Move]) -> Session {
        let mut session = Session::new(sample_chapter());
        for mv in moves {
            session.play(mv).unwrap();
        }
        session
    }

    fn solution() -> [Move; 3] {
        [place(AUTH, 0), place(RL, 0), place(ROUTE, 2)]
    }

    #[test]
    fn records_the_attempt_and_the_last_chapter() {
        let mut save = SaveGame::default();
        save.record(&played(&[place(AUTH, 0)]));
        assert_eq!(save.last_chapter.as_deref(), Some(ID));
        let progress = save.chapter(ID).unwrap();
        assert_eq!(progress.moves, [place(AUTH, 0)]);
        assert_eq!(progress.attempt, 1);
        assert!(!progress.completed);
        assert_eq!(progress.best_score, None);
    }

    #[test]
    fn completion_and_best_score_survive_undo_and_restart() {
        let mut save = SaveGame::default();
        let mut session = played(&solution());
        save.record(&session);
        assert_eq!(save.chapter(ID).unwrap().best_score, Some(50));

        session.undo();
        save.record(&session);
        session.restart();
        save.record(&session);
        let progress = save.chapter(ID).unwrap();
        assert!(progress.completed);
        assert_eq!(progress.best_score, Some(50));
        assert_eq!(progress.attempt, 2);
        assert!(progress.moves.is_empty());
    }

    #[test]
    fn a_lower_completed_score_keeps_the_best() {
        let mut save = SaveGame::default();
        save.record(&played(&solution()));
        // A higher best from an earlier attempt is not lowered by a later,
        // lower-scoring completion.
        save.chapters.get_mut(ID).unwrap().best_score = Some(70);
        save.record(&played(&solution()));
        assert_eq!(save.chapter(ID).unwrap().best_score, Some(70));
    }

    #[test]
    fn round_trips_through_json_and_resumes() {
        let mut save = SaveGame::default();
        let session = played(&[place(AUTH, 0), place(RL, 1), relocate(1, 0)]);
        save.record(&session);

        let loaded = SaveGame::from_json(&save.to_json());
        assert_eq!(loaded, save);
        let resumed = loaded.resume(sample_chapter());
        assert!(!resumed.discarded);
        assert_eq!(resumed.session.design(), session.design());
        assert_eq!(resumed.session.score(), session.score());
        assert_eq!(resumed.played.len(), 3);
        assert_eq!(resumed.played[2].1.total, session.score());
    }

    #[test]
    fn a_robot_solution_is_not_a_completion() {
        let mut save = SaveGame::default();
        let mut session = played(&[place(AUTH, 0)]);
        session.mark_assisted();
        for mv in session.robot_moves().unwrap() {
            session.play(&mv).unwrap();
        }
        assert!(session.evaluation().is_complete());
        save.record(&session);
        let progress = save.chapter(ID).unwrap();
        assert!(!progress.completed);
        assert_eq!(progress.best_score, None);
        assert!(progress.assisted);

        // The mark survives a reload, and a restart clears it.
        let mut resumed = SaveGame::from_json(&save.to_json())
            .resume(sample_chapter())
            .session;
        assert!(resumed.assisted());
        resumed.restart();
        save.record(&resumed);
        assert!(!save.chapter(ID).unwrap().assisted);
        assert!(!save.to_json().contains("assisted"), "left out when false");
    }

    #[test]
    fn unknown_chapters_start_fresh() {
        let resumed = SaveGame::default().resume(sample_chapter());
        assert!(resumed.session.design().is_empty());
        assert!(resumed.played.is_empty());
        assert!(!resumed.discarded);
    }

    #[test]
    fn moves_that_no_longer_apply_are_discarded() {
        let mut save = SaveGame::default();
        save.record(&played(&solution()));
        let progress = save.chapters.get_mut(ID).unwrap();
        progress.attempt = 4;
        progress.moves.push(place("removed-block", 0));

        let resumed = save.resume(sample_chapter());
        assert!(resumed.discarded);
        assert!(resumed.session.design().is_empty());
        assert_eq!(resumed.session.attempt(), 4);
        assert!(resumed.played.is_empty());
        assert!(save.chapter(ID).unwrap().completed);
    }

    #[test]
    fn broken_or_foreign_saves_read_as_empty() {
        for json in ["", "not json", "[]", r#"{"version": 2, "chapters": {}}"#] {
            assert_eq!(SaveGame::from_json(json), SaveGame::default(), "{json}");
        }
        let minimal = SaveGame::from_json(r#"{"version": 1}"#);
        assert_eq!(minimal, SaveGame::default());
    }

    #[test]
    fn moves_use_the_documented_shape() {
        let json = serde_json::to_value(place(AUTH, 0)).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "type": "place",
                "block": "authentication",
                "to": { "zone": "request-chain", "index": 0 }
            })
        );
    }
}
