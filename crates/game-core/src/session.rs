//! A player's attempt at a chapter: current design, score and history (F06).

use crate::{Chapter, Design, Evaluation, Explanation, Move, MoveError, RuleSet};

/// One attempt at a chapter.
///
/// Every successful move pushes the previous design and its evaluation onto
/// a history stack, so [`undo`](Session::undo) brings back the arrangement
/// and the score together. A move that fails leaves the session unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    chapter: Chapter,
    current: Snapshot,
    history: Vec<Snapshot>,
    /// The moves that led to `current`, one per `history` entry.
    moves: Vec<Move>,
    attempt: u32,
    /// Whether the robot played in this attempt.
    assisted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    design: Design,
    evaluation: Evaluation,
}

/// What a successful move did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveOutcome {
    /// Points the move earned: score after minus score before.
    pub change: i32,
    /// Score after the move.
    pub total: i32,
    /// Whether the chapter is complete after the move.
    pub complete: bool,
    /// Affected block, one sentence per changed rule and pending relations
    /// (F04).
    pub explanation: Explanation,
}

impl Session {
    /// Opens the first attempt: an empty design with one chain per zone.
    pub fn new(chapter: Chapter) -> Self {
        let current = Snapshot::empty(&chapter);
        Self {
            chapter,
            current,
            history: Vec::new(),
            moves: Vec::new(),
            attempt: 1,
            assisted: false,
        }
    }

    /// Continues a saved attempt: replays `moves` in attempt `attempt`, so
    /// design, score and undo history are as they were. Also returns each
    /// move's outcome, oldest first.
    ///
    /// Fails with the first move the chapter no longer accepts, for example
    /// after the scenario changed.
    pub fn resume(
        chapter: Chapter,
        attempt: u32,
        moves: &[Move],
    ) -> Result<(Self, Vec<MoveOutcome>), MoveError> {
        let mut session = Self::new(chapter);
        session.attempt = attempt.max(1);
        let outcomes = moves
            .iter()
            .map(|mv| session.play(mv))
            .collect::<Result<_, _>>()?;
        Ok((session, outcomes))
    }

    /// The moves of this attempt that undo can still take back, oldest
    /// first. Replaying them on an empty design gives the current one.
    pub fn moves(&self) -> &[Move] {
        &self.moves
    }

    /// The current design.
    pub fn design(&self) -> &Design {
        &self.current.design
    }

    /// The current design's evaluation.
    pub fn evaluation(&self) -> &Evaluation {
        &self.current.evaluation
    }

    /// The current score.
    pub fn score(&self) -> i32 {
        self.current.evaluation.score
    }

    /// The rules this session judges designs by.
    pub fn rules(&self) -> &RuleSet {
        &self.chapter.rules
    }

    /// The chapter being played.
    pub fn chapter(&self) -> &Chapter {
        &self.chapter
    }

    /// Attempt number, starting at 1 and increased by every restart.
    pub fn attempt(&self) -> u32 {
        self.attempt
    }

    /// Whether the robot played in this attempt. Undo does not clear it:
    /// the player has seen the solution. Only a restart does.
    pub fn assisted(&self) -> bool {
        self.assisted
    }

    /// Records that the robot plays in this attempt.
    pub fn mark_assisted(&mut self) {
        self.assisted = true;
    }

    /// The robot's moves from the current design to a solution; see
    /// [`Chapter::robot_moves`].
    pub fn robot_moves(&self) -> Option<Vec<Move>> {
        self.chapter.robot_moves(&self.current.design)
    }

    /// Whether there is a move to undo in this attempt.
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// Applies a move if the chapter allows it. On error nothing
    /// changes: design, score and history stay as they were.
    pub fn play(&mut self, mv: &Move) -> Result<MoveOutcome, MoveError> {
        let design = self.chapter.apply(&self.current.design, mv)?;
        let evaluation = self.chapter.rules.evaluate(&design);
        let block = match mv {
            Move::Place { block, .. } => Some(block),
            Move::Remove { from } | Move::Relocate { from, .. } => {
                self.current.design.block_at(from)
            }
        };
        let outcome = MoveOutcome {
            change: evaluation.score_change_from(&self.current.evaluation),
            total: evaluation.score,
            complete: evaluation.is_complete(),
            explanation: self
                .chapter
                .rules
                .explain(&self.current.evaluation, &evaluation, block),
        };
        let previous = std::mem::replace(&mut self.current, Snapshot { design, evaluation });
        self.history.push(previous);
        self.moves.push(mv.clone());
        Ok(outcome)
    }

    /// Restores the design and score from before the last move. Returns
    /// `false`, changing nothing, when there is no move to undo.
    pub fn undo(&mut self) -> bool {
        match self.history.pop() {
            Some(previous) => {
                self.current = previous;
                self.moves.pop();
                true
            }
            None => false,
        }
    }

    /// Starts a new attempt: empty design, zero score, empty history.
    pub fn restart(&mut self) {
        self.current = Snapshot::empty(&self.chapter);
        self.history.clear();
        self.moves.clear();
        self.attempt += 1;
        self.assisted = false;
    }
}

impl Snapshot {
    fn empty(chapter: &Chapter) -> Self {
        let design = chapter.empty_design();
        let evaluation = chapter.rules.evaluate(&design);
        Self { design, evaluation }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{
        AUTH, CACHE, RL, ROUTE, chain_design, place, relocate, remove, sample_chapter,
    };
    use crate::{RuleChange, RuleState};

    fn session() -> Session {
        Session::new(sample_chapter())
    }

    /// The moves of the sample game log, PROJECT_OVERVIEW §5.
    fn sample_moves() -> [Move; 6] {
        [
            place(AUTH, 0),
            place(RL, 1),
            relocate(1, 0),
            place(CACHE, 2),
            remove(2),
            place(ROUTE, 2),
        ]
    }

    #[test]
    fn new_session_starts_empty_with_zero_score() {
        let session = session();
        assert!(session.design().is_empty());
        assert_eq!(session.score(), 0);
        assert_eq!(session.attempt(), 1);
        assert!(!session.can_undo());
    }

    #[test]
    fn play_reports_change_and_total() {
        let expected = [(10, 10), (-5, 5), (25, 30), (-5, 25), (5, 30), (20, 50)];
        let mut session = session();
        for (mv, (change, total)) in sample_moves().iter().zip(expected) {
            let outcome = session.play(mv).unwrap();
            assert_eq!((outcome.change, outcome.total), (change, total), "{mv:?}");
            assert_eq!(outcome.total, session.score());
        }
        assert_eq!(session.design(), &chain_design(&[RL, AUTH, ROUTE]));
        assert!(session.evaluation().is_complete());
    }

    #[test]
    fn sample_game_log_explanations() {
        // PROJECT_OVERVIEW §5: affected block, (rule, points) per changed
        // rule in order, and relations still waiting after each move.
        type Step = (
            &'static str,
            &'static [(&'static str, i32)],
            &'static [&'static str],
        );
        let expected: [Step; 6] = [
            (AUTH, &[("K2", 10)], &["K4", "K5"]),
            (RL, &[("K1", 10), ("K4", -15)], &[]),
            (RL, &[("K4", 25)], &[]),
            (CACHE, &[("no-shared-cache", -5)], &[]),
            (CACHE, &[("no-shared-cache", 5)], &[]),
            (ROUTE, &[("K3", 10), ("K5", 10)], &[]),
        ];

        let mut session = session();
        for (mv, (block, changes, waiting)) in sample_moves().iter().zip(expected) {
            let outcome = session.play(mv).unwrap();
            let explanation = &outcome.explanation;
            assert_eq!(explanation.block, Some(block.into()), "{mv:?}");
            let actual: Vec<_> = explanation
                .changes
                .iter()
                .map(|c| (c.rule().as_str(), c.points()))
                .collect();
            assert_eq!(actual, changes, "{mv:?}");
            let actual: Vec<_> = explanation.waiting.iter().map(|r| r.as_str()).collect();
            assert_eq!(actual, waiting, "{mv:?}");
            assert_eq!(explanation.points(), outcome.change, "{mv:?}");
            assert!(explanation.changes.iter().all(|c| !c.message().is_empty()));
        }
    }

    #[test]
    fn second_move_of_the_log_explains_each_rule_separately() {
        let mut session = session();
        session.play(&place(AUTH, 0)).unwrap();
        let outcome = session.play(&place(RL, 1)).unwrap();

        let sentences: Vec<_> = outcome
            .explanation
            .changes
            .iter()
            .map(|c| (c.points(), c.message()))
            .collect();
        assert_eq!(
            sentences,
            [
                (10, "Kota denetimi eklendi."),
                (
                    -15,
                    "Bu sırada kota dışı trafik hâlâ kimlik hizmetini meşgul ediyor."
                ),
            ]
        );
    }

    #[test]
    fn removing_a_block_reports_the_relations_it_leaves_pending() {
        let mut session = session();
        for mv in &sample_moves()[..3] {
            session.play(mv).unwrap();
        }
        // [RL, AUTH] -> [RL]: K2 and K4 go back to pending.
        let outcome = session.play(&remove(1)).unwrap();
        let changes: Vec<_> = outcome
            .explanation
            .changes
            .iter()
            .map(|c| match c {
                RuleChange::Requirement { rule, from, to, .. } => (rule.as_str(), *from, *to),
                RuleChange::Restriction { .. } => unreachable!(),
            })
            .collect();
        assert_eq!(
            changes,
            [
                ("K2", RuleState::Satisfied, RuleState::Pending),
                ("K4", RuleState::Satisfied, RuleState::Pending),
            ]
        );
        // K5 was pending before and still is.
        let waiting: Vec<_> = outcome
            .explanation
            .waiting
            .iter()
            .map(|r| r.as_str())
            .collect();
        assert_eq!(waiting, ["K5"]);
        assert_eq!(outcome.change, -20);
    }

    #[test]
    fn undo_restores_design_and_score_together() {
        let mut session = session();
        let mut seen = vec![(session.design().clone(), session.score())];
        for mv in sample_moves() {
            session.play(&mv).unwrap();
            seen.push((session.design().clone(), session.score()));
        }

        // Walk back through every step of the log.
        seen.pop();
        while let Some((design, score)) = seen.pop() {
            assert!(session.undo());
            assert_eq!(session.design(), &design);
            assert_eq!(session.score(), score);
            assert_eq!(session.evaluation(), &session.rules().evaluate(&design));
        }
        assert!(!session.can_undo());
        assert!(!session.undo());
        assert_eq!(session.score(), 0);
    }

    #[test]
    fn failed_move_changes_nothing() {
        let mut session = session();
        session.play(&place(AUTH, 0)).unwrap();
        let before = session.clone();

        assert!(session.play(&remove(3)).is_err());
        assert_eq!(session, before);

        // The only undo step is still the successful move.
        assert!(session.undo());
        assert!(!session.can_undo());
    }

    #[test]
    fn move_the_chapter_forbids_changes_nothing() {
        let mut session = session();
        session.play(&place(AUTH, 0)).unwrap();
        let before = session.clone();

        for mv in [place(AUTH, 1), place("load-balancer", 0)] {
            assert!(session.play(&mv).is_err(), "{mv:?}");
            assert_eq!(session, before, "{mv:?}");
        }
    }

    #[test]
    fn restart_opens_a_new_empty_attempt() {
        let mut session = session();
        for mv in &sample_moves()[..3] {
            session.play(mv).unwrap();
        }
        assert_eq!(session.score(), 30);

        session.restart();
        assert!(session.design().is_empty());
        assert_eq!(session.score(), 0);
        assert_eq!(session.attempt(), 2);
        assert!(!session.can_undo());
        assert_eq!(
            session.evaluation(),
            &session.rules().evaluate(session.design())
        );
    }

    #[test]
    fn moves_follow_play_undo_and_restart() {
        let mut session = session();
        let moves = sample_moves();
        for mv in &moves {
            session.play(mv).unwrap();
        }
        assert_eq!(session.moves(), moves);
        session.undo();
        assert_eq!(session.moves(), &moves[..5]);
        assert!(session.play(&place("load-balancer", 0)).is_err());
        assert_eq!(session.moves(), &moves[..5]);
        session.restart();
        assert!(session.moves().is_empty());
    }

    #[test]
    fn resume_replays_design_score_history_and_attempt() {
        let mut played = session();
        let moves = sample_moves();
        let outcomes: Vec<_> = moves.iter().map(|mv| played.play(mv).unwrap()).collect();

        let (mut resumed, replayed) = Session::resume(sample_chapter(), 3, &moves).unwrap();
        assert_eq!(replayed, outcomes);
        assert_eq!(resumed.design(), played.design());
        assert_eq!(resumed.score(), 50);
        assert_eq!(resumed.attempt(), 3);
        assert!(resumed.undo());
        assert_eq!(resumed.score(), 30);
    }

    #[test]
    fn resume_fails_on_a_move_the_chapter_rejects() {
        let moves = [place(AUTH, 0), place(AUTH, 1)];
        assert!(Session::resume(sample_chapter(), 1, &moves).is_err());
    }
}
