//! Test fixtures: the sample chapter from PROJECT_OVERVIEW §5.
//!
//! The chapter is loaded from `scenarios/ticket-launch.json`, the same file
//! the game ships, so unit tests always run against the real content.

use crate::{Chapter, Design, Move, RuleSet, Slot};

pub const CHAIN: &str = "request-chain";
pub const RL: &str = "ip-rate-limiter";
pub const AUTH: &str = "authentication";
pub const ROUTE: &str = "route-to-ticket-service";
pub const CACHE: &str = "shared-response-cache";
pub const QUEUE: &str = "message-queue";
pub const RETRY: &str = "retry";

const TICKET_LAUNCH: &str = include_str!("../../../scenarios/ticket-launch.json");

/// A design whose request chain holds `blocks` in order.
pub fn chain_design(blocks: &[&str]) -> Design {
    blocks
        .iter()
        .enumerate()
        .fold(Design::empty([CHAIN.into()]), |design, (index, block)| {
            design
                .apply(&place(block, index))
                .expect("fixture chain is valid")
        })
}

/// The sample chapter: six blocks, each usable at most once, one request
/// chain that accepts all of them, K1-K5 and three forbidden blocks.
pub fn sample_chapter() -> Chapter {
    Chapter::from_json(TICKET_LAUNCH).expect("scenarios/ticket-launch.json loads")
}

/// The sample chapter's rules.
pub fn sample_rules() -> RuleSet {
    sample_chapter().rules
}

/// Inserts `block` into the request chain at `index`.
pub fn place(block: &str, index: usize) -> Move {
    Move::Place {
        block: block.into(),
        to: Slot::new(CHAIN, index),
    }
}

/// Removes the block at `index` from the request chain.
pub fn remove(index: usize) -> Move {
    Move::Remove {
        from: Slot::new(CHAIN, index),
    }
}

/// Moves a block within the request chain.
pub fn relocate(from: usize, to: usize) -> Move {
    Move::Relocate {
        from: Slot::new(CHAIN, from),
        to: Slot::new(CHAIN, to),
    }
}
