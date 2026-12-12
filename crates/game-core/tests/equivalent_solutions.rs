//! F05: equivalent solutions are accepted.
//!
//! In `payment-request.json` the request logger has no order rule against
//! the rate limiter or authentication; it only has to run before routing.
//! Swapping it with either of them keeps every rule state and the score.
//! Swapping two blocks that do have an order between them does not.

use game_core::{Chapter, Design, Move, RuleState, Session, Slot};

const PAYMENT: &str = include_str!("data/payment-request.json");
const CHAIN: &str = "request-chain";
const LOG: &str = "request-logger";
const RL: &str = "ip-rate-limiter";
const AUTH: &str = "authentication";
const ROUTE: &str = "route-to-payment-service";

fn chapter() -> Chapter {
    Chapter::from_json(PAYMENT).unwrap()
}

fn design(chapter: &Chapter, chain: &[&str]) -> Design {
    chain
        .iter()
        .enumerate()
        .fold(chapter.empty_design(), |design, (index, block)| {
            let mv = Move::Place {
                block: (*block).into(),
                to: Slot::new(CHAIN, index),
            };
            chapter.apply(&design, &mv).unwrap()
        })
}

fn swap(first: usize) -> Move {
    // Moving the block at `first` one place right swaps it with its neighbour.
    Move::Relocate {
        from: Slot::new(CHAIN, first),
        to: Slot::new(CHAIN, first + 1),
    }
}

fn session_with(chain: &[&str]) -> Session {
    let mut session = Session::new(chapter());
    for (index, block) in chain.iter().enumerate() {
        session
            .play(&Move::Place {
                block: (*block).into(),
                to: Slot::new(CHAIN, index),
            })
            .unwrap();
    }
    session
}

#[test]
fn every_placement_of_the_free_block_is_an_equivalent_solution() {
    let chapter = chapter();
    let solutions = [
        [LOG, RL, AUTH, ROUTE],
        [RL, LOG, AUTH, ROUTE],
        [RL, AUTH, LOG, ROUTE],
    ];
    let evaluations: Vec<_> = solutions
        .iter()
        .map(|chain| chapter.rules.evaluate(&design(&chapter, chain)))
        .collect();

    for (chain, evaluation) in solutions.iter().zip(&evaluations) {
        assert!(evaluation.is_complete(), "{chain:?}");
        assert_eq!(evaluation.score, 70, "{chain:?}");
        assert_eq!(evaluation, &evaluations[0], "{chain:?}");
    }
}

#[test]
fn swapping_free_blocks_keeps_result_and_score() {
    // Logger <-> rate limiter, then logger <-> authentication.
    let mut session = session_with(&[LOG, RL, AUTH, ROUTE]);
    let before = session.evaluation().clone();
    assert!(before.is_complete());

    for position in [0, 1] {
        let outcome = session.play(&swap(position)).unwrap();
        assert_eq!(outcome.change, 0, "swap at {position}");
        assert!(outcome.complete, "swap at {position}");
        assert!(outcome.explanation.changes.is_empty(), "swap at {position}");
        assert_eq!(session.evaluation(), &before, "swap at {position}");
    }
    assert_eq!(
        session.design(),
        &design(&chapter(), &[RL, AUTH, LOG, ROUTE])
    );
}

#[test]
fn swapping_ordered_blocks_changes_the_result() {
    // Rate limiter <-> authentication breaks O1: the order is not free.
    let mut session = session_with(&[RL, AUTH, LOG, ROUTE]);
    let outcome = session.play(&swap(0)).unwrap();

    assert_eq!(outcome.change, -25);
    assert!(!outcome.complete);
    let changes: Vec<_> = outcome
        .explanation
        .changes
        .iter()
        .map(|change| change.rule().as_str())
        .collect();
    assert_eq!(changes, ["O1"]);
    let o1 = &session.evaluation().requirements[4];
    assert_eq!((o1.id.as_str(), o1.state), ("O1", RuleState::Violated));
}

#[test]
fn free_order_is_still_bounded_by_other_rules() {
    // The logger is free against the limiter and authentication, but not
    // against routing: after it, O3 is violated.
    let chapter = chapter();
    let evaluation = chapter
        .rules
        .evaluate(&design(&chapter, &[RL, AUTH, ROUTE, LOG]));
    assert!(!evaluation.is_complete());
    assert_eq!(evaluation.score, 70 - 25);
}
