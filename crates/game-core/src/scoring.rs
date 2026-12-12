//! Scoring: the value of the current design (PROJECT_OVERVIEW §4).
//!
//! The score is not a running total of moves. It is recomputed from the
//! design every time, and a move is worth the difference between the score
//! after it and the score before it. Taking a block out and putting it back
//! therefore earns nothing, and a wrong move can push the total below zero.

use crate::{Design, Requirement, RequirementCategory, Restriction, RuleId, RuleState, Slot};

/// Points for a requirement in [`RuleState::Satisfied`].
pub const SATISFIED_POINTS: i32 = 10;
/// Points for a requirement in [`RuleState::Pending`].
pub const PENDING_POINTS: i32 = 0;
/// Points for a requirement in [`RuleState::Violated`].
pub const VIOLATED_POINTS: i32 = -15;
/// Points for each violation of a [`Restriction`].
pub const RESTRICTION_POINTS: i32 = -5;

impl RuleState {
    /// Points this state is worth.
    pub fn points(self) -> i32 {
        match self {
            Self::Satisfied => SATISFIED_POINTS,
            Self::Pending => PENDING_POINTS,
            Self::Violated => VIOLATED_POINTS,
        }
    }
}

/// The rules a chapter judges a design by.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleSet {
    /// Rules that must hold for the chapter to be complete.
    pub requirements: Vec<Requirement>,
    /// Rules whose every breach costs points.
    pub restrictions: Vec<Restriction>,
}

impl RuleSet {
    /// The highest score a design can reach: every requirement satisfied
    /// and no violation. A complete design always scores exactly this.
    pub fn max_score(&self) -> i32 {
        SATISFIED_POINTS * i32::try_from(self.requirements.len()).unwrap_or(i32::MAX)
    }

    /// How many requirements of each category `evaluation` satisfies, as
    /// `(category, satisfied, total)` in category order. Categories the
    /// chapter does not use are left out. `evaluation` must come from this
    /// rule set.
    pub fn progress_by_category(
        &self,
        evaluation: &Evaluation,
    ) -> Vec<(RequirementCategory, usize, usize)> {
        let mut progress: Vec<(RequirementCategory, usize, usize)> = Vec::new();
        for (rule, result) in self.requirements.iter().zip(&evaluation.requirements) {
            let category = rule.kind.category();
            let satisfied = usize::from(result.state == RuleState::Satisfied);
            match progress.iter_mut().find(|(known, ..)| *known == category) {
                Some((_, done, total)) => {
                    *done += satisfied;
                    *total += 1;
                }
                None => progress.push((category, satisfied, 1)),
            }
        }
        progress.sort_unstable_by_key(|(category, ..)| *category);
        progress
    }

    /// Judges `design` against every rule. Pure: the same design always
    /// gives the same evaluation, on every target.
    pub fn evaluate(&self, design: &Design) -> Evaluation {
        let requirements: Vec<_> = self
            .requirements
            .iter()
            .map(|rule| RequirementResult {
                id: rule.id.clone(),
                state: rule.evaluate(design),
            })
            .collect();
        let restrictions: Vec<_> = self
            .restrictions
            .iter()
            .map(|rule| RestrictionResult {
                id: rule.id.clone(),
                violations: rule.violations(design),
            })
            .collect();
        let score = requirements
            .iter()
            .map(RequirementResult::points)
            .sum::<i32>()
            + restrictions
                .iter()
                .map(RestrictionResult::points)
                .sum::<i32>();

        Evaluation {
            requirements,
            restrictions,
            score,
        }
    }
}

/// A requirement's state for one design.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementResult {
    /// The requirement.
    pub id: RuleId,
    /// Its state.
    pub state: RuleState,
}

impl RequirementResult {
    /// Points this result contributes to the score.
    pub fn points(&self) -> i32 {
        self.state.points()
    }
}

/// A restriction's violations for one design.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestrictionResult {
    /// The restriction.
    pub id: RuleId,
    /// One slot per violation; empty when the design respects it.
    pub violations: Vec<Slot>,
}

impl RestrictionResult {
    /// Points this result contributes to the score.
    pub fn points(&self) -> i32 {
        // A design holds far fewer blocks than i32::MAX.
        RESTRICTION_POINTS * i32::try_from(self.violations.len()).unwrap_or(i32::MAX)
    }
}

/// How a design stands against a chapter's rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    /// One result per requirement, in rule-set order.
    pub requirements: Vec<RequirementResult>,
    /// One result per restriction, in rule-set order.
    pub restrictions: Vec<RestrictionResult>,
    /// Total points of the design; may be negative.
    pub score: i32,
}

impl Evaluation {
    /// Whether the chapter is complete: every requirement is satisfied and
    /// no restriction is violated (F07).
    pub fn is_complete(&self) -> bool {
        self.requirements
            .iter()
            .all(|result| result.state == RuleState::Satisfied)
            && self.violation_count() == 0
    }

    /// Number of requirements the design satisfies.
    pub fn satisfied_count(&self) -> usize {
        self.requirements
            .iter()
            .filter(|result| result.state == RuleState::Satisfied)
            .count()
    }

    /// Number of restriction violations in the design.
    pub fn violation_count(&self) -> usize {
        self.restrictions
            .iter()
            .map(|result| result.violations.len())
            .sum()
    }

    /// Points a move earned: this evaluation's score minus the score
    /// `before` the move.
    pub fn score_change_from(&self, before: &Evaluation) -> i32 {
        self.score - before.score
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{AUTH, CACHE, QUEUE, RETRY, RL, ROUTE, chain_design, sample_rules};

    #[test]
    fn empty_design_scores_zero_and_is_incomplete() {
        let evaluation = sample_rules().evaluate(&chain_design(&[]));
        assert_eq!(evaluation.score, 0);
        assert!(!evaluation.is_complete());
        assert!(
            evaluation
                .requirements
                .iter()
                .all(|r| r.state == RuleState::Pending)
        );
    }

    #[test]
    fn states_and_violations_add_up_to_the_score() {
        // K1, K2 satisfied (+20), K4 violated (-15), cache and retry (-10).
        let evaluation = sample_rules().evaluate(&chain_design(&[AUTH, RL, CACHE, RETRY]));
        assert_eq!(evaluation.score, 20 - 15 - 10);
        assert_eq!(evaluation.violation_count(), 2);
    }

    #[test]
    fn total_can_go_below_zero() {
        let evaluation = sample_rules().evaluate(&chain_design(&[CACHE, QUEUE, RETRY]));
        assert_eq!(evaluation.score, -15);
    }

    #[test]
    fn removing_and_putting_back_a_block_earns_nothing() {
        let rules = sample_rules();
        let before = rules.evaluate(&chain_design(&[RL, AUTH]));
        let removed = rules.evaluate(&chain_design(&[RL]));
        let back = rules.evaluate(&chain_design(&[RL, AUTH]));

        let total = removed.score_change_from(&before) + back.score_change_from(&removed);
        assert_eq!(total, 0);
        assert_eq!(back, before);
    }

    #[test]
    fn complete_needs_every_requirement_and_no_violation() {
        let rules = sample_rules();
        assert!(
            rules
                .evaluate(&chain_design(&[RL, AUTH, ROUTE]))
                .is_complete()
        );
        // All requirements hold, but a forbidden block is still in place.
        assert!(
            !rules
                .evaluate(&chain_design(&[RL, AUTH, ROUTE, QUEUE]))
                .is_complete()
        );
        // No violation, but K3 and K5 are still pending.
        assert!(!rules.evaluate(&chain_design(&[RL, AUTH])).is_complete());
    }

    #[test]
    fn sample_game_log_scores() {
        // PROJECT_OVERVIEW §5, "Örnek oyun kaydı": (chain, change, total).
        let steps: [(&[&str], i32, i32); 6] = [
            (&[AUTH], 10, 10),
            (&[AUTH, RL], -5, 5),
            (&[RL, AUTH], 25, 30),
            (&[RL, AUTH, CACHE], -5, 25),
            (&[RL, AUTH], 5, 30),
            (&[RL, AUTH, ROUTE], 20, 50),
        ];

        let rules = sample_rules();
        let mut previous = rules.evaluate(&chain_design(&[]));
        for (index, (chain, change, total)) in steps.into_iter().enumerate() {
            let current = rules.evaluate(&chain_design(chain));
            assert_eq!(
                current.score_change_from(&previous),
                change,
                "change after {chain:?}"
            );
            assert_eq!(current.score, total, "total after {chain:?}");
            assert_eq!(
                current.is_complete(),
                index == 5,
                "completion after {chain:?}"
            );
            previous = current;
        }
    }

    #[test]
    fn complete_designs_reach_the_max_score() {
        let rules = sample_rules();
        assert_eq!(rules.max_score(), 50);
        let solved = rules.evaluate(&chain_design(&[RL, AUTH, ROUTE]));
        assert!(solved.is_complete());
        assert_eq!(solved.score, rules.max_score());
        assert_eq!(solved.satisfied_count(), 5);

        let partial = rules.evaluate(&chain_design(&[AUTH, RL, CACHE]));
        assert_eq!(partial.satisfied_count(), 2);
        assert_eq!(partial.violation_count(), 1);
        assert_eq!(
            rules.progress_by_category(&partial),
            [
                (RequirementCategory::Component, 2, 3),
                (RequirementCategory::Order, 0, 2)
            ]
        );
        assert_eq!(
            rules.progress_by_category(&solved),
            [
                (RequirementCategory::Component, 3, 3),
                (RequirementCategory::Order, 2, 2)
            ]
        );
        assert!(partial.score < rules.max_score());
    }
}
