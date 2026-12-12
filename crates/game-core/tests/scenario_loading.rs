//! A second scenario, unrelated to the sample chapter, loads from JSON and
//! plays through the public API only: new cases need no core changes.

use game_core::{Chapter, Move, MoveError, RuleState, Session, Slot};

const CATALOG: &str = include_str!("data/catalog-page.json");

fn place(block: &str, zone: &str, index: usize) -> Move {
    Move::Place {
        block: block.into(),
        to: Slot::new(zone, index),
    }
}

#[test]
fn second_scenario_loads() {
    let chapter = Chapter::from_json(CATALOG).unwrap();
    assert_eq!(chapter.text.id, "catalog-page");
    assert_eq!(chapter.palette.blocks().len(), 4);
    assert_eq!(chapter.zones.len(), 2);
    assert_eq!(chapter.rules.requirements.len(), 4);
    assert_eq!(chapter.rules.restrictions.len(), 2);
}

#[test]
fn second_scenario_plays_to_completion() {
    let mut session = Session::new(Chapter::from_json(CATALOG).unwrap());

    // The edge zone only accepts the rate limiter.
    assert_eq!(
        session.play(&place("route-to-catalog", "edge", 0)),
        Err(MoveError::ZoneRejects {
            block: "route-to-catalog".into(),
            zone: "edge".into()
        })
    );

    // Route first, then the cache in front of it: C3 goes violated, then satisfied.
    session
        .play(&place("route-to-catalog", "read-path", 0))
        .unwrap();
    let outcome = session
        .play(&place("response-cache", "read-path", 1))
        .unwrap();
    assert_eq!(outcome.change, 10 - 15);
    let outcome = session
        .play(&Move::Relocate {
            from: Slot::new("read-path", 1),
            to: Slot::new("read-path", 0),
        })
        .unwrap();
    assert_eq!(outcome.change, 25);
    assert_eq!(
        outcome.explanation.changes[0].message(),
        "Önbellekteki yanıt servise gitmeden dönüyor."
    );

    // Unlimited block, soft limit of one: the second limiter costs 5.
    session.play(&place("rate-limiter", "edge", 0)).unwrap();
    let outcome = session.play(&place("rate-limiter", "edge", 1)).unwrap();
    assert_eq!(outcome.change, -5);
    assert!(!outcome.complete);

    let outcome = session
        .play(&Move::Remove {
            from: Slot::new("edge", 1),
        })
        .unwrap();
    assert_eq!(outcome.change, 5);
    assert!(outcome.complete);
    assert_eq!(session.score(), 40);
    assert!(
        session
            .evaluation()
            .requirements
            .iter()
            .all(|r| r.state == RuleState::Satisfied)
    );
}
