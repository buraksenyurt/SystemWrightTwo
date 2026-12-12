//! Explanations shown to the player after each move (F04).
//!
//! Every rule whose state changed gets its own sentence and points, in
//! rule-set order, so a move that earns +10 on one rule and −15 on another
//! is explained as two sentences. Relations that still wait for a block are
//! listed separately as pending.

use crate::{BlockId, Evaluation, RuleId, RuleSet, RuleState};

/// Player-facing sentences of a requirement, one for each state it can
/// enter. Written in the scenario's language.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RequirementMessages {
    /// Shown when the requirement becomes satisfied.
    pub satisfied: String,
    /// Shown when the requirement goes back to pending.
    pub pending: String,
    /// Shown when the requirement becomes violated.
    pub violated: String,
}

impl RequirementMessages {
    /// The sentence for entering `state`.
    pub fn for_state(&self, state: RuleState) -> &str {
        match state {
            RuleState::Satisfied => &self.satisfied,
            RuleState::Pending => &self.pending,
            RuleState::Violated => &self.violated,
        }
    }
}

/// Player-facing sentences of a restriction. Written in the scenario's
/// language.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RestrictionMessages {
    /// Shown when a move adds violations.
    pub violated: String,
    /// Shown when a move removes violations.
    pub resolved: String,
}

/// How one rule changed in a move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleChange {
    /// A requirement moved from one state to another.
    Requirement {
        /// The requirement.
        rule: RuleId,
        /// State before the move.
        from: RuleState,
        /// State after the move.
        to: RuleState,
        /// Points the change is worth.
        points: i32,
        /// Sentence for the new state.
        message: String,
    },
    /// A restriction's violation count changed.
    Restriction {
        /// The restriction.
        rule: RuleId,
        /// Violations before the move.
        from: usize,
        /// Violations after the move.
        to: usize,
        /// Points the change is worth.
        points: i32,
        /// "Violated" or "resolved" sentence.
        message: String,
    },
}

impl RuleChange {
    /// The rule that changed.
    pub fn rule(&self) -> &RuleId {
        match self {
            Self::Requirement { rule, .. } | Self::Restriction { rule, .. } => rule,
        }
    }

    /// Points the change is worth.
    pub fn points(&self) -> i32 {
        match self {
            Self::Requirement { points, .. } | Self::Restriction { points, .. } => *points,
        }
    }

    /// The sentence shown to the player.
    pub fn message(&self) -> &str {
        match self {
            Self::Requirement { message, .. } | Self::Restriction { message, .. } => message,
        }
    }
}

/// What a move did, in terms the player can read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Explanation {
    /// The block the move placed, removed or moved.
    pub block: Option<BlockId>,
    /// Every rule whose state changed, in rule-set order.
    pub changes: Vec<RuleChange>,
    /// Requirements that mention the block and are still pending: relations
    /// that cannot be judged until another block is placed.
    pub waiting: Vec<RuleId>,
}

impl Explanation {
    /// Sum of the changes' points; equals the move's score change.
    pub fn points(&self) -> i32 {
        self.changes.iter().map(RuleChange::points).sum()
    }
}

impl RuleSet {
    /// Explains the move that turned `before` into `after`.
    ///
    /// Both evaluations must come from this rule set. `block` is the block
    /// the move touched.
    pub fn explain(
        &self,
        before: &Evaluation,
        after: &Evaluation,
        block: Option<&BlockId>,
    ) -> Explanation {
        debug_assert_eq!(before.requirements.len(), self.requirements.len());
        debug_assert_eq!(after.requirements.len(), self.requirements.len());
        debug_assert_eq!(before.restrictions.len(), self.restrictions.len());
        debug_assert_eq!(after.restrictions.len(), self.restrictions.len());

        let mut changes = Vec::new();
        let mut waiting = Vec::new();

        let requirements = self
            .requirements
            .iter()
            .zip(&before.requirements)
            .zip(&after.requirements);
        for ((rule, old), new) in requirements {
            if old.state != new.state {
                changes.push(RuleChange::Requirement {
                    rule: rule.id.clone(),
                    from: old.state,
                    to: new.state,
                    points: new.points() - old.points(),
                    message: rule.messages.for_state(new.state).to_owned(),
                });
            } else if new.state == RuleState::Pending
                && block.is_some_and(|block| rule.blocks().contains(&block))
            {
                waiting.push(rule.id.clone());
            }
        }

        let restrictions = self
            .restrictions
            .iter()
            .zip(&before.restrictions)
            .zip(&after.restrictions);
        for ((rule, old), new) in restrictions {
            let (from, to) = (old.violations.len(), new.violations.len());
            if from != to {
                let message = if to > from {
                    &rule.messages.violated
                } else {
                    &rule.messages.resolved
                };
                changes.push(RuleChange::Restriction {
                    rule: rule.id.clone(),
                    from,
                    to,
                    points: new.points() - old.points(),
                    message: message.clone(),
                });
            }
        }

        Explanation {
            block: block.cloned(),
            changes,
            waiting,
        }
    }
}
