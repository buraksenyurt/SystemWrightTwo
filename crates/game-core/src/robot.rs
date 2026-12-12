//! The robot: solves a chapter for a player who is stuck, starting
//! from the design they have.
//!
//! The solution comes from the rules, not from a stored answer: every
//! block a requirement names goes into its zone once, and each zone's
//! blocks are ordered so that every order requirement holds. Ties keep the
//! player's own order, then the palette's. The plan then changes as little
//! as it can: blocks already in the right order stay untouched (the
//! longest common subsequence of each chain and its target), forbidden and
//! unneeded blocks are taken out, misplaced ones are moved, and missing
//! ones are placed.

use std::collections::{BTreeMap, BTreeSet};

use crate::{BlockId, Chapter, Design, Move, RequirementKind, Slot, ZoneId};

/// A block instance, followed while the plan moves it.
type Token = usize;

impl Chapter {
    /// A complete design, ordered as close to `from` as the rules allow.
    /// `None` when the rules cannot all be met with one instance of each
    /// block they name (no chapter that passes the content tests).
    pub fn solution(&self, from: &Design) -> Option<Design> {
        // Blocks per zone, in the order the rules name them.
        let mut needed: BTreeMap<&ZoneId, Vec<&BlockId>> = BTreeMap::new();
        let mut edges: BTreeMap<&ZoneId, Vec<(&BlockId, &BlockId)>> = BTreeMap::new();
        for rule in &self.rules.requirements {
            let (zone, blocks) = match &rule.kind {
                RequirementKind::Present { block, zone }
                | RequirementKind::PlacedIn { block, zone } => (zone, vec![block]),
                RequirementKind::Before { first, then, zone } => {
                    edges.entry(zone).or_default().push((first, then));
                    (zone, vec![first, then])
                }
            };
            let list = needed.entry(zone).or_default();
            for block in blocks {
                if !list.contains(&block) {
                    list.push(block);
                }
            }
        }

        let palette_index = |block: &BlockId| {
            self.palette
                .blocks()
                .iter()
                .position(|entry| &entry.id == block)
                .unwrap_or(usize::MAX)
        };
        let mut chains = Vec::new();
        for zone in &self.zones {
            let blocks = needed.remove(&zone.id).unwrap_or_default();
            let edges = edges.remove(&zone.id).unwrap_or_default();
            let current = from.chain(&zone.id).unwrap_or_default();
            let key = |block: &BlockId| {
                (
                    current
                        .iter()
                        .position(|placed| placed == block)
                        .unwrap_or(usize::MAX),
                    palette_index(block),
                )
            };
            // Kahn's algorithm, always taking the free block with the
            // smallest key.
            let mut left = blocks;
            let mut chain = Vec::new();
            while !left.is_empty() {
                let next = left
                    .iter()
                    .copied()
                    .filter(|block| {
                        !edges
                            .iter()
                            .any(|(first, then)| then == block && left.contains(first))
                    })
                    .min_by_key(|block| key(block))?;
                left.retain(|block| *block != next);
                chain.push(next.clone());
            }
            chains.push((zone.id.clone(), chain));
        }
        if !needed.is_empty() {
            // A rule names a zone the chapter does not have.
            return None;
        }
        let solution = Design::from_chains(chains);
        self.rules
            .evaluate(&solution)
            .is_complete()
            .then_some(solution)
    }

    /// The moves that turn `from` into [`solution`](Self::solution), one
    /// block at a time, leaving blocks already in the right order where
    /// they are. Empty when `from` is the solution already. `None` when
    /// there is no solution or the chapter refuses one of the moves.
    pub fn robot_moves(&self, from: &Design) -> Option<Vec<Move>> {
        let target = self.solution(from)?;
        let zones: Vec<&ZoneId> = self.zones.iter().map(|zone| &zone.id).collect();

        // Every instance in `from` gets a token.
        let mut next_token = 0;
        let mut chains: BTreeMap<&ZoneId, Vec<(BlockId, Token)>> = BTreeMap::new();
        for zone in &zones {
            let chain = from
                .chain(zone)
                .unwrap_or_default()
                .iter()
                .map(|block| {
                    next_token += 1;
                    (block.clone(), next_token)
                })
                .collect();
            chains.insert(zone, chain);
        }

        // What fills each target position: an instance that stays, one that
        // moves there, or a new one (`None`).
        let mut fill: BTreeMap<&ZoneId, Vec<Option<Token>>> = BTreeMap::new();
        let mut kept = BTreeSet::new();
        for zone in &zones {
            let wanted = target.chain(zone).unwrap_or_default();
            let mut slots = vec![None; wanted.len()];
            for (at, to) in common_subsequence(&chains[zone], wanted) {
                let token = chains[zone][at].1;
                slots[to] = Some(token);
                kept.insert(token);
            }
            fill.insert(zone, slots);
        }
        let mut used = kept.clone();
        for zone in &zones {
            let wanted = target.chain(zone).unwrap_or_default();
            for (to, block) in wanted.iter().enumerate() {
                if fill[zone][to].is_some() {
                    continue;
                }
                let spare = zones
                    .iter()
                    .flat_map(|zone| &chains[zone])
                    .find(|(placed, token)| placed == block && !used.contains(token))
                    .map(|(_, token)| *token);
                if let Some(token) = spare {
                    used.insert(token);
                    fill.get_mut(zone)?[to] = Some(token);
                }
            }
        }

        let mut plan = Plan {
            chapter: self,
            design: from.clone(),
            moves: Vec::new(),
        };
        // First take out what the solution does not use, back to front so
        // the other positions stay valid.
        for zone in &zones {
            for at in (0..chains[zone].len()).rev() {
                if !used.contains(&chains[zone][at].1) {
                    chains.get_mut(zone)?.remove(at);
                    plan.play(Move::Remove {
                        from: Slot::new((*zone).clone(), at),
                    })?;
                }
            }
        }
        // Then fill every target position in order, each right after the
        // one before it.
        for zone in &zones {
            let wanted = target.chain(zone).unwrap_or_default();
            for (to, block) in wanted.iter().enumerate() {
                let token = fill[zone][to];
                if token.is_some_and(|token| kept.contains(&token)) {
                    continue;
                }
                let source = token.and_then(|token| locate(&chains, token));
                let item = match source {
                    Some((source_zone, at)) => chains.get_mut(source_zone)?.remove(at),
                    None => {
                        next_token += 1;
                        (block.clone(), next_token)
                    }
                };
                let index = match to.checked_sub(1) {
                    None => 0,
                    Some(before) => {
                        let anchor = fill[zone][before]?;
                        locate(&chains, anchor)?.1 + 1
                    }
                };
                let slot = Slot::new((*zone).clone(), index);
                let mv = match source {
                    Some((source_zone, at)) => Move::Relocate {
                        from: Slot::new(source_zone.clone(), at),
                        to: slot,
                    },
                    None => Move::Place {
                        block: block.clone(),
                        to: slot,
                    },
                };
                let token = item.1;
                chains.get_mut(zone)?.insert(index, item);
                fill.get_mut(zone)?[to] = Some(token);
                plan.play(mv)?;
            }
        }
        (plan.design == target).then_some(plan.moves)
    }
}

/// Moves checked against the chapter as they are planned.
struct Plan<'a> {
    chapter: &'a Chapter,
    design: Design,
    moves: Vec<Move>,
}

impl Plan<'_> {
    fn play(&mut self, mv: Move) -> Option<()> {
        self.design = self.chapter.apply(&self.design, &mv).ok()?;
        self.moves.push(mv);
        Some(())
    }
}

/// The zone and index of `token`.
fn locate<'a>(
    chains: &BTreeMap<&'a ZoneId, Vec<(BlockId, Token)>>,
    token: Token,
) -> Option<(&'a ZoneId, usize)> {
    chains.iter().find_map(|(zone, chain)| {
        chain
            .iter()
            .position(|(_, placed)| *placed == token)
            .map(|at| (*zone, at))
    })
}

/// Index pairs `(in chain, in wanted)` of a longest common subsequence.
fn common_subsequence(chain: &[(BlockId, Token)], wanted: &[BlockId]) -> Vec<(usize, usize)> {
    let (n, m) = (chain.len(), wanted.len());
    // lengths[i][j]: LCS length of chain[i..] and wanted[j..].
    let mut lengths = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lengths[i][j] = if chain[i].0 == wanted[j] {
                lengths[i + 1][j + 1] + 1
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut pairs) = (0, 0, Vec::new());
    while i < n && j < m {
        if chain[i].0 == wanted[j] {
            pairs.push((i, j));
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{
        AUTH, CACHE, RL, ROUTE, chain_design, place, relocate, remove, sample_chapter,
    };

    fn solve(chain: &[&str]) -> Vec<Move> {
        let chapter = sample_chapter();
        let from = chain_design(chain);
        let moves = chapter.robot_moves(&from).expect("a plan");
        let mut design = from;
        for mv in &moves {
            design = chapter.apply(&design, mv).unwrap();
        }
        assert!(
            chapter.rules.evaluate(&design).is_complete(),
            "{chain:?} → {moves:?}"
        );
        moves
    }

    #[test]
    fn solves_from_an_empty_design() {
        assert_eq!(solve(&[]), [place(RL, 0), place(AUTH, 1), place(ROUTE, 2)]);
    }

    #[test]
    fn leaves_a_solved_design_alone() {
        assert!(solve(&[RL, AUTH, ROUTE]).is_empty());
    }

    #[test]
    fn keeps_what_is_in_order_and_moves_the_rest() {
        // AUTH and ROUTE are in order; only RL moves to the front.
        assert_eq!(solve(&[AUTH, ROUTE, RL]), [relocate(2, 0)]);
        // Either block can stay here; one move puts the other in place.
        assert_eq!(solve(&[AUTH, RL]), [relocate(0, 1), place(ROUTE, 2)]);
    }

    #[test]
    fn takes_out_forbidden_blocks_first() {
        assert_eq!(solve(&[RL, CACHE, AUTH]), [remove(1), place(ROUTE, 2)]);
    }

    #[test]
    fn the_solution_keeps_the_players_order_where_rules_allow() {
        let chapter = sample_chapter();
        let solution = chapter.solution(&chain_design(&[ROUTE])).unwrap();
        assert_eq!(solution, chain_design(&[RL, AUTH, ROUTE]));
    }
}
