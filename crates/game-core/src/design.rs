//! Zones, slots and the player's design.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{BlockId, Move, MoveError, ZoneId};

/// A region of the workspace that holds an ordered chain of blocks, such as
/// the request chain after the fixed entry point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zone {
    /// Identifier used by slots and rules.
    pub id: ZoneId,
    /// Player-facing name.
    pub name: String,
    /// What the zone is, shown under its name (for example "Katman");
    /// `None` shows the default, a fixed entry point.
    pub description: Option<String>,
    /// Blocks the zone accepts; `None` accepts every palette block.
    pub accepts: Option<Vec<BlockId>>,
}

impl Zone {
    /// Whether the zone accepts the block.
    pub fn accepts(&self, block: &BlockId) -> bool {
        self.accepts
            .as_ref()
            .is_none_or(|accepted| accepted.contains(block))
    }
}

/// One position in one zone's chain, counted from 0.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Slot {
    /// Zone the position belongs to.
    pub zone: ZoneId,
    /// Position in the zone's chain.
    pub index: usize,
}

impl Slot {
    /// Creates a slot.
    pub fn new(zone: impl Into<ZoneId>, index: usize) -> Self {
        Self {
            zone: zone.into(),
            index,
        }
    }
}

/// The player's current arrangement: one ordered chain of blocks per zone.
///
/// A design is a value. [`apply`](Design::apply) returns a new design and
/// leaves the original untouched, so history and score differences can keep
/// earlier designs around.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Design {
    // BTreeMap keeps iteration order identical on every target.
    chains: BTreeMap<ZoneId, Vec<BlockId>>,
}

impl Design {
    /// An empty design with one empty chain per zone.
    pub fn empty(zones: impl IntoIterator<Item = ZoneId>) -> Self {
        Self {
            chains: zones.into_iter().map(|zone| (zone, Vec::new())).collect(),
        }
    }

    /// A design with the given chains, zone by zone.
    pub fn from_chains(chains: impl IntoIterator<Item = (ZoneId, Vec<BlockId>)>) -> Self {
        Self {
            chains: chains.into_iter().collect(),
        }
    }

    /// The single move that turns `self` into `after`, if there is one.
    ///
    /// Editors that report the design they show, rather than the edit that
    /// produced it, use this to recover the move (F03). `hint` names the
    /// block the editor saw moving; it is tried first, which settles
    /// ambiguous cases such as two neighbours swapping places. Returns
    /// `None` when the designs are equal or differ by more than one move.
    pub fn move_to(&self, after: &Design, hint: Option<&BlockId>) -> Option<Move> {
        if self == after {
            return None;
        }
        let mut candidates: Vec<&BlockId> = hint.into_iter().collect();
        for block in self.chains.values().chain(after.chains.values()).flatten() {
            if !candidates.contains(&block) {
                candidates.push(block);
            }
        }
        candidates.into_iter().find_map(|block| {
            let mut moves = Vec::new();
            for to in after.slots_of(block) {
                if self.count(block) < after.count(block) {
                    moves.push(Move::Place {
                        block: block.clone(),
                        to: to.clone(),
                    });
                }
                for from in self.slots_of(block) {
                    moves.push(Move::Relocate {
                        from,
                        to: to.clone(),
                    });
                }
            }
            moves.extend(self.slots_of(block).map(|from| Move::Remove { from }));
            moves
                .into_iter()
                .find(|mv| self.apply(mv).is_ok_and(|next| &next == after))
        })
    }

    /// Zones of the design, in identifier order.
    pub fn zones(&self) -> impl Iterator<Item = &ZoneId> {
        self.chains.keys()
    }

    /// The chain of a zone, or `None` if the design has no such zone.
    pub fn chain(&self, zone: &ZoneId) -> Option<&[BlockId]> {
        self.chains.get(zone).map(Vec::as_slice)
    }

    /// The block at a slot, if there is one.
    pub fn block_at(&self, slot: &Slot) -> Option<&BlockId> {
        self.chains.get(&slot.zone)?.get(slot.index)
    }

    /// Every place the block appears, zone by zone and front to back.
    pub fn slots_of<'a>(&'a self, block: &'a BlockId) -> impl Iterator<Item = Slot> + 'a {
        self.chains.iter().flat_map(move |(zone, chain)| {
            chain
                .iter()
                .enumerate()
                .filter(move |(_, placed)| *placed == block)
                .map(move |(index, _)| Slot::new(zone.clone(), index))
        })
    }

    /// How many times the block appears across all zones.
    pub fn count(&self, block: &BlockId) -> usize {
        self.slots_of(block).count()
    }

    /// Whether no zone holds any block.
    pub fn is_empty(&self) -> bool {
        self.chains.values().all(Vec::is_empty)
    }

    /// Applies a move and returns the resulting design.
    ///
    /// `self` is never changed, whether the move succeeds or not.
    pub fn apply(&self, mv: &Move) -> Result<Design, MoveError> {
        let mut next = self.clone();
        match mv {
            Move::Place { block, to } => next.insert(to, block.clone())?,
            Move::Remove { from } => {
                next.take(from)?;
            }
            Move::Relocate { from, to } => {
                // Check the target zone first so a bad target reports the
                // zone error rather than an index error after removal.
                next.chain_mut(&to.zone)?;
                let block = next.take(from)?;
                next.insert(to, block)?;
            }
        }
        Ok(next)
    }

    fn chain_mut(&mut self, zone: &ZoneId) -> Result<&mut Vec<BlockId>, MoveError> {
        self.chains
            .get_mut(zone)
            .ok_or_else(|| MoveError::UnknownZone(zone.clone()))
    }

    fn insert(&mut self, slot: &Slot, block: BlockId) -> Result<(), MoveError> {
        let chain = self.chain_mut(&slot.zone)?;
        if slot.index > chain.len() {
            return Err(MoveError::SlotOutOfRange {
                slot: slot.clone(),
                len: chain.len(),
            });
        }
        chain.insert(slot.index, block);
        Ok(())
    }

    fn take(&mut self, slot: &Slot) -> Result<BlockId, MoveError> {
        let chain = self.chain_mut(&slot.zone)?;
        if slot.index >= chain.len() {
            return Err(MoveError::SlotOutOfRange {
                slot: slot.clone(),
                len: chain.len(),
            });
        }
        Ok(chain.remove(slot.index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHAIN: &str = "request-chain";
    const RL: &str = "ip-rate-limiter";
    const AUTH: &str = "authentication";
    const ROUTE: &str = "route-to-ticket-service";
    const CACHE: &str = "shared-response-cache";

    fn empty() -> Design {
        Design::empty([CHAIN.into()])
    }

    fn place(block: &str, index: usize) -> Move {
        Move::Place {
            block: block.into(),
            to: Slot::new(CHAIN, index),
        }
    }

    fn remove(index: usize) -> Move {
        Move::Remove {
            from: Slot::new(CHAIN, index),
        }
    }

    fn relocate(from: usize, to: usize) -> Move {
        Move::Relocate {
            from: Slot::new(CHAIN, from),
            to: Slot::new(CHAIN, to),
        }
    }

    fn chain(design: &Design) -> Vec<&str> {
        design
            .chain(&CHAIN.into())
            .unwrap()
            .iter()
            .map(BlockId::as_str)
            .collect()
    }

    #[test]
    fn empty_design_has_one_empty_chain_per_zone() {
        let design = Design::empty(["b".into(), "a".into()]);
        let zones: Vec<_> = design.zones().map(ZoneId::as_str).collect();
        assert_eq!(zones, ["a", "b"]);
        assert!(design.is_empty());
        assert_eq!(design.chain(&"missing".into()), None);
    }

    #[test]
    fn place_inserts_at_index_or_appends() {
        let design = empty()
            .apply(&place(AUTH, 0))
            .and_then(|d| d.apply(&place(ROUTE, 1)))
            .and_then(|d| d.apply(&place(RL, 0)))
            .unwrap();
        assert_eq!(chain(&design), [RL, AUTH, ROUTE]);
        assert!(!design.is_empty());
    }

    #[test]
    fn remove_takes_the_block_out() {
        let design = empty()
            .apply(&place(RL, 0))
            .and_then(|d| d.apply(&place(AUTH, 1)))
            .and_then(|d| d.apply(&remove(0)))
            .unwrap();
        assert_eq!(chain(&design), [AUTH]);
    }

    #[test]
    fn relocate_reads_target_index_after_removal() {
        let start = empty()
            .apply(&place(RL, 0))
            .and_then(|d| d.apply(&place(AUTH, 1)))
            .and_then(|d| d.apply(&place(ROUTE, 2)))
            .unwrap();

        assert_eq!(
            chain(&start.apply(&relocate(0, 2)).unwrap()),
            [AUTH, ROUTE, RL]
        );
        assert_eq!(
            chain(&start.apply(&relocate(2, 0)).unwrap()),
            [ROUTE, RL, AUTH]
        );
        assert_eq!(start.apply(&relocate(1, 1)).unwrap(), start);
    }

    #[test]
    fn relocate_moves_between_zones() {
        let start = Design::empty(["a".into(), "b".into()])
            .apply(&Move::Place {
                block: AUTH.into(),
                to: Slot::new("a", 0),
            })
            .unwrap();
        let moved = start
            .apply(&Move::Relocate {
                from: Slot::new("a", 0),
                to: Slot::new("b", 0),
            })
            .unwrap();
        assert_eq!(moved.chain(&"a".into()), Some(&[][..]));
        assert_eq!(moved.block_at(&Slot::new("b", 0)), Some(&AUTH.into()));
    }

    #[test]
    fn apply_never_changes_the_original_design() {
        let original = empty().apply(&place(AUTH, 0)).unwrap();
        let snapshot = original.clone();

        let next = original.apply(&place(RL, 0)).unwrap();
        assert_ne!(next, original);
        assert!(original.apply(&remove(5)).is_err());
        assert!(original.apply(&relocate(0, 9)).is_err());

        assert_eq!(original, snapshot);
    }

    #[test]
    fn invalid_slots_are_rejected() {
        let one = empty().apply(&place(AUTH, 0)).unwrap();

        assert_eq!(
            one.apply(&place(RL, 2)),
            Err(MoveError::SlotOutOfRange {
                slot: Slot::new(CHAIN, 2),
                len: 1
            })
        );
        assert_eq!(
            one.apply(&remove(1)),
            Err(MoveError::SlotOutOfRange {
                slot: Slot::new(CHAIN, 1),
                len: 1
            })
        );
        // After taking the only block out the chain is empty, so 1 is too far.
        assert_eq!(
            one.apply(&relocate(0, 1)),
            Err(MoveError::SlotOutOfRange {
                slot: Slot::new(CHAIN, 1),
                len: 0
            })
        );
        assert_eq!(
            one.apply(&Move::Remove {
                from: Slot::new("nowhere", 0)
            }),
            Err(MoveError::UnknownZone("nowhere".into()))
        );
        assert_eq!(
            one.apply(&Move::Relocate {
                from: Slot::new(CHAIN, 7),
                to: Slot::new("nowhere", 0)
            }),
            Err(MoveError::UnknownZone("nowhere".into()))
        );
    }

    #[test]
    fn design_allows_repeated_blocks() {
        // Limits such as "at most one of each" are rules, not
        // properties of the design.
        let design = empty()
            .apply(&place(CACHE, 0))
            .and_then(|d| d.apply(&place(CACHE, 1)))
            .unwrap();
        assert_eq!(design.count(&CACHE.into()), 2);
        let slots: Vec<_> = design.slots_of(&CACHE.into()).map(|s| s.index).collect();
        assert_eq!(slots, [0, 1]);
    }

    #[test]
    fn sample_game_log_chains_are_reachable_with_moves() {
        // The chains after each move in PROJECT_OVERVIEW §5.
        let steps: [(Move, &[&str]); 6] = [
            (place(AUTH, 0), &[AUTH]),
            (place(RL, 1), &[AUTH, RL]),
            (relocate(1, 0), &[RL, AUTH]),
            (place(CACHE, 2), &[RL, AUTH, CACHE]),
            (remove(2), &[RL, AUTH]),
            (place(ROUTE, 2), &[RL, AUTH, ROUTE]),
        ];

        let mut design = empty();
        for (mv, expected) in steps {
            design = design.apply(&mv).unwrap();
            assert_eq!(chain(&design), expected, "after {mv:?}");
        }
    }

    fn design(blocks: &[&str]) -> Design {
        Design::from_chains([(
            CHAIN.into(),
            blocks.iter().map(|&block| block.into()).collect(),
        )])
    }

    #[test]
    fn move_to_recovers_each_kind_of_move() {
        let before = design(&[RL, AUTH]);
        let cases = [
            (design(&[RL, AUTH, ROUTE]), place(ROUTE, 2)),
            (design(&[CACHE, RL, AUTH]), place(CACHE, 0)),
            (design(&[AUTH]), remove(0)),
            (design(&[RL]), remove(1)),
        ];
        for (after, expected) in cases {
            assert_eq!(before.move_to(&after, None), Some(expected.clone()));
            assert_eq!(before.apply(&expected), Ok(after));
        }
        let before = design(&[RL, AUTH, ROUTE]);
        assert_eq!(
            before.move_to(&design(&[AUTH, ROUTE, RL]), Some(&RL.into())),
            Some(relocate(0, 2))
        );
    }

    #[test]
    fn move_to_uses_the_hint_for_swaps() {
        // Swapping neighbours is one relocation of either block; the hint
        // decides which block the explanation is about.
        let before = design(&[RL, AUTH]);
        let after = design(&[AUTH, RL]);
        assert_eq!(
            before.move_to(&after, Some(&RL.into())),
            Some(relocate(0, 1))
        );
        assert_eq!(
            before.move_to(&after, Some(&AUTH.into())),
            Some(relocate(1, 0))
        );
        // A wrong hint falls back to any block that explains the change.
        assert!(before.move_to(&after, Some(&CACHE.into())).is_some());
    }

    #[test]
    fn move_to_finds_nothing_for_equal_designs_or_several_moves() {
        let before = design(&[RL, AUTH, ROUTE]);
        assert_eq!(before.move_to(&before, Some(&RL.into())), None);
        // Dragging a stack of two blocks out is two removals.
        assert_eq!(before.move_to(&design(&[RL]), Some(&AUTH.into())), None);
        assert_eq!(before.move_to(&design(&[ROUTE, AUTH, RL]), None), None);
        assert_eq!(before.move_to(&empty(), None), None);
    }
}
