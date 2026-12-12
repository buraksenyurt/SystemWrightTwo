//! Rules a chapter checks against the player's design.
//!
//! PROJECT_OVERVIEW §4 distinguishes two kinds:
//!
//! - A [`Requirement`] must hold for the chapter to be complete. Each one is
//!   in exactly one [`RuleState`].
//! - A [`Restriction`] is never "satisfied"; it counts violations. Every
//!   offending block instance is one independent violation.
//!
//! Rules only describe the design; points for each state and violation are
//! assigned by scoring.

use crate::{BlockId, Design, RequirementMessages, RestrictionMessages, RuleId, Slot, ZoneId};

/// State of a requirement for one design.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleState {
    /// The design meets the requirement.
    Satisfied,
    /// A block the requirement needs is missing, so it cannot be judged yet.
    Pending,
    /// The blocks are present but the design breaks the requirement.
    Violated,
}

/// A rule that must hold for the chapter to be complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    /// Identifier used in explanations and scenario files (`K1`, ...).
    pub id: RuleId,
    /// What the rule checks.
    pub kind: RequirementKind,
    /// Sentences shown when the requirement changes state (F04).
    pub messages: RequirementMessages,
    /// The case condition the rule checks, quoted from the case text. The
    /// chapter summary pairs each decision with it (F07).
    pub condition: String,
}

/// What a [`Requirement`] checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequirementKind {
    /// `block` appears in `zone`.
    ///
    /// Never [`Violated`](RuleState::Violated): a missing block leaves the
    /// rule [`Pending`](RuleState::Pending).
    Present {
        /// Block that must appear.
        block: BlockId,
        /// Zone it must appear in.
        zone: ZoneId,
    },
    /// In `zone`, every `first` comes before every `then`.
    ///
    /// [`Pending`](RuleState::Pending) until both blocks are in the zone.
    Before {
        /// Block that must run first.
        first: BlockId,
        /// Block that must run after it.
        then: BlockId,
        /// Zone whose chain gives the order.
        zone: ZoneId,
    },
    /// `block` is placed in `zone` and nowhere else.
    ///
    /// Unlike [`Present`](RequirementKind::Present), putting the block in
    /// another zone is a mistake: the rule is
    /// [`Violated`](RuleState::Violated) while any instance is outside
    /// `zone`, and [`Pending`](RuleState::Pending) while there is none.
    /// For chapters where the question is *where* a responsibility
    /// belongs (a layer, a class, a module).
    PlacedIn {
        /// Block that must be placed.
        block: BlockId,
        /// The only zone it belongs in.
        zone: ZoneId,
    },
}

/// What a requirement asks of the design, for counting progress by kind:
/// one block can meet several requirements, and order requirements
/// need no block of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RequirementCategory {
    /// A block must be in the design ([`RequirementKind::Present`]).
    Component,
    /// Two blocks must be in a given order ([`RequirementKind::Before`]).
    Order,
    /// A block must be in one zone only ([`RequirementKind::PlacedIn`]).
    Placement,
}

impl RequirementKind {
    /// The category this kind of requirement counts under.
    pub fn category(&self) -> RequirementCategory {
        match self {
            Self::Present { .. } => RequirementCategory::Component,
            Self::Before { .. } => RequirementCategory::Order,
            Self::PlacedIn { .. } => RequirementCategory::Placement,
        }
    }
}

impl Requirement {
    /// The requirement's state for `design`.
    pub fn evaluate(&self, design: &Design) -> RuleState {
        match &self.kind {
            RequirementKind::Present { block, zone } => {
                if positions(design, zone, block).is_empty() {
                    RuleState::Pending
                } else {
                    RuleState::Satisfied
                }
            }
            RequirementKind::Before { first, then, zone } => {
                let firsts = positions(design, zone, first);
                let thens = positions(design, zone, then);
                match (firsts.iter().max(), thens.iter().min()) {
                    (Some(last_first), Some(earliest_then)) if last_first < earliest_then => {
                        RuleState::Satisfied
                    }
                    (Some(_), Some(_)) => RuleState::Violated,
                    _ => RuleState::Pending,
                }
            }
            RequirementKind::PlacedIn { block, zone } => {
                let mut slots = design.slots_of(block).peekable();
                if slots.peek().is_none() {
                    RuleState::Pending
                } else if slots.all(|slot| &slot.zone == zone) {
                    RuleState::Satisfied
                } else {
                    RuleState::Violated
                }
            }
        }
    }

    /// Blocks the requirement talks about, in the order it names them.
    pub fn blocks(&self) -> Vec<&BlockId> {
        match &self.kind {
            RequirementKind::Present { block, .. } | RequirementKind::PlacedIn { block, .. } => {
                vec![block]
            }
            RequirementKind::Before { first, then, .. } => vec![first, then],
        }
    }
}

/// A rule whose every breach counts as an independent violation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restriction {
    /// Identifier used in explanations and scenario files.
    pub id: RuleId,
    /// What the rule forbids.
    pub kind: RestrictionKind,
    /// Sentences shown when violations appear or go away (F04).
    pub messages: RestrictionMessages,
    /// The case condition the rule checks, quoted from the case text. The
    /// chapter summary pairs each decision with it (F07).
    pub condition: String,
}

/// What a [`Restriction`] forbids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestrictionKind {
    /// `block` must not appear anywhere; each instance is a violation.
    Forbidden {
        /// Block the case rules out.
        block: BlockId,
    },
    /// At most `max` instances of `block`; each one beyond it is a violation.
    ///
    /// This is the soft limit that costs points. A hard limit the editor
    /// enforces, such as "at most one of each" in the sample chapter, is a
    /// move constraint.
    AtMost {
        /// Block that is limited.
        block: BlockId,
        /// Instances allowed without a violation.
        max: usize,
    },
}

impl Restriction {
    /// One slot per violation, zone by zone and front to back.
    ///
    /// For [`AtMost`](RestrictionKind::AtMost) the instances beyond the
    /// limit are the later ones.
    pub fn violations(&self, design: &Design) -> Vec<Slot> {
        match &self.kind {
            RestrictionKind::Forbidden { block } => design.slots_of(block).collect(),
            RestrictionKind::AtMost { block, max } => design.slots_of(block).skip(*max).collect(),
        }
    }

    /// The block the restriction talks about.
    pub fn block(&self) -> &BlockId {
        match &self.kind {
            RestrictionKind::Forbidden { block } | RestrictionKind::AtMost { block, .. } => block,
        }
    }
}

fn positions(design: &Design, zone: &ZoneId, block: &BlockId) -> Vec<usize> {
    design
        .chain(zone)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .filter(|(_, placed)| *placed == block)
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Move;

    const CHAIN: &str = "request-chain";
    const OTHER: &str = "side-zone";
    const RL: &str = "ip-rate-limiter";
    const AUTH: &str = "authentication";
    const ROUTE: &str = "route-to-ticket-service";
    const CACHE: &str = "shared-response-cache";
    const QUEUE: &str = "message-queue";
    const RETRY: &str = "retry";

    use RuleState::{Pending, Satisfied, Violated};

    fn design(chain: &[&str]) -> Design {
        zoned(&[(CHAIN, chain)])
    }

    fn zoned(zones: &[(&str, &[&str])]) -> Design {
        let mut design = Design::empty([CHAIN.into(), OTHER.into()]);
        for (zone, blocks) in zones {
            for (index, block) in blocks.iter().enumerate() {
                design = design
                    .apply(&Move::Place {
                        block: (*block).into(),
                        to: Slot::new(*zone, index),
                    })
                    .unwrap();
            }
        }
        design
    }

    fn present(id: &str, block: &str) -> Requirement {
        Requirement {
            id: id.into(),
            kind: RequirementKind::Present {
                block: block.into(),
                zone: CHAIN.into(),
            },
            messages: Default::default(),
            condition: String::new(),
        }
    }

    fn before(id: &str, first: &str, then: &str) -> Requirement {
        Requirement {
            id: id.into(),
            kind: RequirementKind::Before {
                first: first.into(),
                then: then.into(),
                zone: CHAIN.into(),
            },
            messages: Default::default(),
            condition: String::new(),
        }
    }

    fn forbidden(block: &str) -> Restriction {
        Restriction {
            id: format!("no-{block}").as_str().into(),
            kind: RestrictionKind::Forbidden {
                block: block.into(),
            },
            messages: Default::default(),
            condition: String::new(),
        }
    }

    fn indices(slots: Vec<Slot>) -> Vec<usize> {
        slots.into_iter().map(|slot| slot.index).collect()
    }

    #[test]
    fn present_is_pending_until_the_block_is_in_the_zone() {
        let rule = present("K2", AUTH);
        assert_eq!(rule.evaluate(&design(&[])), Pending);
        assert_eq!(rule.evaluate(&design(&[RL])), Pending);
        assert_eq!(rule.evaluate(&zoned(&[(OTHER, &[AUTH])])), Pending);
        assert_eq!(rule.evaluate(&design(&[RL, AUTH])), Satisfied);
    }

    #[test]
    fn placed_in_is_violated_while_the_block_is_in_another_zone() {
        let rule = Requirement {
            id: "K6".into(),
            kind: RequirementKind::PlacedIn {
                block: AUTH.into(),
                zone: CHAIN.into(),
            },
            messages: Default::default(),
            condition: String::new(),
        };
        assert_eq!(rule.evaluate(&design(&[RL])), Pending);
        assert_eq!(rule.evaluate(&zoned(&[(OTHER, &[AUTH])])), Violated);
        assert_eq!(rule.evaluate(&design(&[RL, AUTH])), Satisfied);
        // One instance in the right zone does not excuse another elsewhere.
        assert_eq!(
            rule.evaluate(&zoned(&[(CHAIN, &[AUTH]), (OTHER, &[AUTH])])),
            Violated
        );
        assert_eq!(rule.blocks(), vec![&BlockId::from(AUTH)]);
    }

    #[test]
    fn before_is_pending_until_both_blocks_are_in_the_zone() {
        let rule = before("K4", RL, AUTH);
        assert_eq!(rule.evaluate(&design(&[])), Pending);
        assert_eq!(rule.evaluate(&design(&[AUTH])), Pending);
        assert_eq!(rule.evaluate(&design(&[RL])), Pending);
        assert_eq!(
            rule.evaluate(&zoned(&[(CHAIN, &[AUTH]), (OTHER, &[RL])])),
            Pending
        );
    }

    #[test]
    fn before_checks_order_once_both_blocks_are_placed() {
        let rule = before("K4", RL, AUTH);
        assert_eq!(rule.evaluate(&design(&[RL, AUTH])), Satisfied);
        assert_eq!(rule.evaluate(&design(&[RL, CACHE, AUTH])), Satisfied);
        assert_eq!(rule.evaluate(&design(&[AUTH, RL])), Violated);
    }

    #[test]
    fn before_with_repeated_blocks_needs_every_first_ahead_of_every_then() {
        let rule = before("K4", RL, AUTH);
        assert_eq!(rule.evaluate(&design(&[RL, RL, AUTH, AUTH])), Satisfied);
        assert_eq!(rule.evaluate(&design(&[RL, AUTH, RL])), Violated);
        assert_eq!(rule.evaluate(&design(&[AUTH, RL, AUTH])), Violated);
    }

    #[test]
    fn independent_blocks_can_swap_without_changing_states() {
        // F05: two blocks with no order between them.
        let rules = [before("A", RL, ROUTE), before("B", AUTH, ROUTE)];
        let one = design(&[RL, AUTH, ROUTE]);
        let other = design(&[AUTH, RL, ROUTE]);
        for rule in &rules {
            assert_eq!(rule.evaluate(&one), Satisfied);
            assert_eq!(rule.evaluate(&other), rule.evaluate(&one));
        }
    }

    #[test]
    fn forbidden_counts_every_instance_in_every_zone() {
        let rule = forbidden(CACHE);
        assert!(rule.violations(&design(&[RL, AUTH])).is_empty());
        assert_eq!(indices(rule.violations(&design(&[RL, CACHE]))), [1]);

        let everywhere = zoned(&[(CHAIN, &[CACHE, RL, CACHE]), (OTHER, &[CACHE])]);
        let slots = rule.violations(&everywhere);
        assert_eq!(
            slots,
            [
                Slot::new(CHAIN, 0),
                Slot::new(CHAIN, 2),
                Slot::new(OTHER, 0)
            ]
        );
        assert_eq!(rule.block().as_str(), CACHE);
    }

    #[test]
    fn at_most_counts_the_instances_beyond_the_limit() {
        let rule = Restriction {
            id: "max-auth".into(),
            kind: RestrictionKind::AtMost {
                block: AUTH.into(),
                max: 1,
            },
            messages: Default::default(),
            condition: String::new(),
        };
        assert!(rule.violations(&design(&[])).is_empty());
        assert!(rule.violations(&design(&[AUTH])).is_empty());
        assert_eq!(
            indices(rule.violations(&design(&[AUTH, RL, AUTH, AUTH]))),
            [2, 3]
        );
    }

    #[test]
    fn sample_game_log_rule_states() {
        // PROJECT_OVERVIEW §5: K1-K5 and the three forbidden blocks, after
        // each move of the sample game log.
        let requirements = [
            present("K1", RL),
            present("K2", AUTH),
            present("K3", ROUTE),
            before("K4", RL, AUTH),
            before("K5", AUTH, ROUTE),
        ];
        let restrictions = [forbidden(CACHE), forbidden(QUEUE), forbidden(RETRY)];

        let steps: [(&[&str], [RuleState; 5], usize); 6] = [
            (&[AUTH], [Pending, Satisfied, Pending, Pending, Pending], 0),
            (
                &[AUTH, RL],
                [Satisfied, Satisfied, Pending, Violated, Pending],
                0,
            ),
            (
                &[RL, AUTH],
                [Satisfied, Satisfied, Pending, Satisfied, Pending],
                0,
            ),
            (
                &[RL, AUTH, CACHE],
                [Satisfied, Satisfied, Pending, Satisfied, Pending],
                1,
            ),
            (
                &[RL, AUTH],
                [Satisfied, Satisfied, Pending, Satisfied, Pending],
                0,
            ),
            (&[RL, AUTH, ROUTE], [Satisfied; 5], 0),
        ];

        for (chain, states, violations) in steps {
            let design = design(chain);
            let actual: Vec<_> = requirements.iter().map(|r| r.evaluate(&design)).collect();
            assert_eq!(actual, states, "requirements for {chain:?}");
            let count: usize = restrictions
                .iter()
                .map(|r| r.violations(&design).len())
                .sum();
            assert_eq!(count, violations, "violations for {chain:?}");
        }
    }

    #[test]
    fn rules_name_their_blocks() {
        assert_eq!(
            before("K5", AUTH, ROUTE).blocks(),
            [&AUTH.into(), &ROUTE.into()]
        );
        assert_eq!(present("K3", ROUTE).blocks(), [&ROUTE.into()]);
    }
}
