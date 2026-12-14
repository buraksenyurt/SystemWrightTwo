//! Content tests for every scenario in `scenarios/` (PROJECT_OVERVIEW §6).
//!
//! Each `<name>.json` has a `<name>.checks.json` next to it with at least
//! one valid solution and at least one mistake whose reason is written
//! down. Every design is built move by move through the chapter, so the
//! palette, zone and instance limits apply as in the game.
//!
//! Files are embedded with `include_str!` so the tests also run on wasm32,
//! which has no file system. A native-only test makes sure no scenario in
//! the folder is missing from the list.

use std::collections::{BTreeMap, BTreeSet};

use game_core::{Chapter, Design, Glossary, Move, RuleState, Slot, Topic};
use serde::Deserialize;

/// (scenario file, scenario JSON, checks JSON)
const SCENARIOS: &[(&str, &str, &str)] = &[
    (
        "ticket-launch.json",
        include_str!("../../../scenarios/ticket-launch.json"),
        include_str!("../../../scenarios/ticket-launch.checks.json"),
    ),
    (
        "order-confirmation.json",
        include_str!("../../../scenarios/order-confirmation.json"),
        include_str!("../../../scenarios/order-confirmation.checks.json"),
    ),
    (
        "layered-discount.json",
        include_str!("../../../scenarios/layered-discount.json"),
        include_str!("../../../scenarios/layered-discount.checks.json"),
    ),
    (
        "invoice-single-responsibility.json",
        include_str!("../../../scenarios/invoice-single-responsibility.json"),
        include_str!("../../../scenarios/invoice-single-responsibility.checks.json"),
    ),
    (
        "payment-dependency-inversion.json",
        include_str!("../../../scenarios/payment-dependency-inversion.json"),
        include_str!("../../../scenarios/payment-dependency-inversion.checks.json"),
    ),
    (
        "partition-stock.json",
        include_str!("../../../scenarios/partition-stock.json"),
        include_str!("../../../scenarios/partition-stock.checks.json"),
    ),
];

/// The library's topics; every scenario belongs to one of them.
const TOPICS: &str = include_str!("../../../scenarios/topics.json");

/// Explanations of the case texts' terms.
const GLOSSARY: &str = include_str!("../../../scenarios/glossary.json");

/// JSON files in `scenarios/` that are not scenarios. Only the folder
/// check reads them, and it does not run on wasm32.
#[cfg(not(target_family = "wasm"))]
const NOT_SCENARIOS: &[&str] = &["topics.json", "glossary.json"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Checks {
    scenario: String,
    solutions: Vec<Solution>,
    mistakes: Vec<Mistake>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Solution {
    name: String,
    design: BTreeMap<String, Vec<String>>,
    score: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mistake {
    name: String,
    why: String,
    design: BTreeMap<String, Vec<String>>,
    score: i32,
    /// Rules that are violated (requirements) or have violations
    /// (restrictions) in this design, and no others.
    broken: BTreeSet<String>,
}

fn build(chapter: &Chapter, zones: &BTreeMap<String, Vec<String>>, case: &str) -> Design {
    let mut design = chapter.empty_design();
    for (zone, blocks) in zones {
        for (index, block) in blocks.iter().enumerate() {
            let mv = Move::Place {
                block: block.as_str().into(),
                to: Slot::new(zone.as_str(), index),
            };
            design = chapter
                .apply(&design, &mv)
                .unwrap_or_else(|error| panic!("{case}: cannot place {block}: {error}"));
        }
    }
    design
}

fn broken_rules(chapter: &Chapter, design: &Design) -> BTreeSet<String> {
    let evaluation = chapter.rules.evaluate(design);
    let violated = evaluation
        .requirements
        .iter()
        .filter(|result| result.state == RuleState::Violated)
        .map(|result| result.id.to_string());
    let restricted = evaluation
        .restrictions
        .iter()
        .filter(|result| !result.violations.is_empty())
        .map(|result| result.id.to_string());
    violated.chain(restricted).collect()
}

#[test]
fn every_scenario_passes_its_content_checks() {
    for (file, scenario, checks) in SCENARIOS {
        let chapter =
            Chapter::from_json(scenario).unwrap_or_else(|error| panic!("{file}: {error}"));
        let checks: Checks =
            serde_json::from_str(checks).unwrap_or_else(|error| panic!("{file} checks: {error}"));
        assert_eq!(&checks.scenario, file, "checks file names another scenario");
        assert!(
            !checks.solutions.is_empty(),
            "{file}: needs at least one solution"
        );
        assert!(
            !checks.mistakes.is_empty(),
            "{file}: needs at least one mistake"
        );

        for solution in &checks.solutions {
            let case = format!("{file} / {}", solution.name);
            let design = build(&chapter, &solution.design, &case);
            let evaluation = chapter.rules.evaluate(&design);
            assert!(
                evaluation.is_complete(),
                "{case}: solution does not complete the chapter"
            );
            assert_eq!(evaluation.score, solution.score, "{case}: score");
        }

        for mistake in &checks.mistakes {
            let case = format!("{file} / {}", mistake.name);
            assert!(
                !mistake.why.trim().is_empty(),
                "{case}: write down why it is wrong"
            );
            assert!(
                !mistake.broken.is_empty(),
                "{case}: name the rules it breaks"
            );
            let design = build(&chapter, &mistake.design, &case);
            let evaluation = chapter.rules.evaluate(&design);
            assert!(
                !evaluation.is_complete(),
                "{case}: mistake completes the chapter"
            );
            assert_eq!(evaluation.score, mistake.score, "{case}: score");
            assert_eq!(
                broken_rules(&chapter, &design),
                mistake.broken,
                "{case}: broken rules"
            );
        }
    }
}

#[test]
fn every_scenario_has_a_known_topic_and_a_difficulty() {
    let topics = Topic::list_from_json(TOPICS).expect("scenarios/topics.json loads");
    for (file, scenario, _) in SCENARIOS {
        let chapter = Chapter::from_json(scenario).unwrap();
        let topic = chapter.text.topic.as_deref();
        assert!(
            topics.iter().any(|known| Some(known.id.as_str()) == topic),
            "{file}: topic {topic:?} is not in topics.json"
        );
        assert!(chapter.text.difficulty.is_some(), "{file}: no difficulty");
    }
    for topic in &topics {
        assert!(
            !topic.title.trim().is_empty() && !topic.description.trim().is_empty(),
            "topic `{}` needs a title and a description",
            topic.id
        );
    }
}

#[test]
fn every_glossary_entry_appears_in_some_case() {
    let glossary = Glossary::from_json(GLOSSARY).expect("scenarios/glossary.json loads");
    let cases: Vec<String> = SCENARIOS
        .iter()
        .map(|(_, scenario, _)| Chapter::from_json(scenario).unwrap().text.plain_case_text())
        .collect();
    for entry in glossary.entries() {
        assert!(
            cases.iter().any(|case| glossary.occurs_in(entry, case)),
            "glossary entry `{}`: no stem appears in any case text",
            entry.id
        );
    }
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn every_scenario_in_the_folder_is_listed() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenarios");
    let mut on_disk: Vec<String> = std::fs::read_dir(&folder)
        .expect("scenarios folder exists")
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".json") && !name.ends_with(".checks.json"))
        .filter(|name| !NOT_SCENARIOS.contains(&name.as_str()))
        .collect();
    on_disk.sort();
    let mut listed: Vec<String> = SCENARIOS
        .iter()
        .map(|(file, ..)| file.to_string())
        .collect();
    listed.sort();
    assert_eq!(
        on_disk, listed,
        "add new scenarios and their checks to SCENARIOS"
    );
}

#[test]
fn chapters_count_progress_by_category() {
    use game_core::RequirementCategory::{Component, Order, Placement};
    let chapter = |id: &str| {
        let (_, json, _) = SCENARIOS
            .iter()
            .find(|(name, ..)| name.starts_with(id))
            .unwrap();
        Chapter::from_json(json).unwrap()
    };
    let order = chapter("order-confirmation");
    let empty = order.rules.evaluate(&Design::default());
    assert_eq!(
        order.rules.progress_by_category(&empty),
        [(Component, 0, 5), (Order, 0, 4)]
    );
    let layered = chapter("layered-discount");
    let empty = layered.rules.evaluate(&Design::default());
    assert_eq!(
        layered.rules.progress_by_category(&empty),
        [(Placement, 0, 6)]
    );
}

/// The robot solves every chapter from an empty design, from every
/// known mistake and from a design holding every palette block it can,
/// and leaves a known solution alone.
#[test]
fn the_robot_solves_every_chapter_from_any_start() {
    for (file, scenario, checks) in SCENARIOS {
        let chapter = Chapter::from_json(scenario).unwrap();
        let checks: Checks = serde_json::from_str(checks).unwrap();
        let mut starts = vec![("empty".to_owned(), chapter.empty_design())];
        for mistake in &checks.mistakes {
            starts.push((mistake.name.clone(), build(&chapter, &mistake.design, file)));
        }
        // Every palette block, in the first zone that takes it.
        let mut crowded = chapter.empty_design();
        for block in chapter.palette.blocks() {
            for zone in &chapter.zones {
                let mv = Move::Place {
                    block: block.id.clone(),
                    to: Slot::new(zone.id.clone(), 0),
                };
                if let Ok(design) = chapter.apply(&crowded, &mv) {
                    crowded = design;
                    break;
                }
            }
        }
        starts.push(("every block".to_owned(), crowded));

        for (name, start) in starts {
            let case = format!("{file} / from {name}");
            let moves = chapter
                .robot_moves(&start)
                .unwrap_or_else(|| panic!("{case}: no plan"));
            let mut design = start;
            for mv in &moves {
                design = chapter
                    .apply(&design, mv)
                    .unwrap_or_else(|error| panic!("{case}: {mv:?}: {error}"));
            }
            let evaluation = chapter.rules.evaluate(&design);
            assert!(evaluation.is_complete(), "{case}: not solved");
            assert_eq!(evaluation.score, chapter.rules.max_score(), "{case}: score");
        }
        for solution in &checks.solutions {
            let design = build(&chapter, &solution.design, file);
            assert_eq!(
                chapter.robot_moves(&design).as_deref(),
                Some(&[][..]),
                "{file} / {}: a solution needs no moves",
                solution.name
            );
        }
    }
}
