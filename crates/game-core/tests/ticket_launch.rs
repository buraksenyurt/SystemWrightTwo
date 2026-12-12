//! Golden test: the sample game log of PROJECT_OVERVIEW §5, played on the
//! shipped `scenarios/ticket-launch.json`.
//!
//! Each step checks the score change, the total, completion, the affected
//! block, the relations still waiting and every sentence shown to the
//! player, exactly as the table in the overview lists them.

use game_core::{Chapter, Move, Session, Slot};

const TICKET_LAUNCH: &str = include_str!("../../../scenarios/ticket-launch.json");
const CHAIN: &str = "request-chain";

fn place(block: &str, index: usize) -> Move {
    Move::Place {
        block: block.into(),
        to: Slot::new(CHAIN, index),
    }
}

struct Step {
    mv: Move,
    block: &'static str,
    change: i32,
    total: i32,
    sentences: &'static [(&'static str, i32)],
    waiting: &'static [&'static str],
}

#[test]
fn sample_game_log() {
    let steps = [
        Step {
            mv: place("authentication", 0),
            block: "authentication",
            change: 10,
            total: 10,
            sentences: &[(
                "Hesaba özel bilgilere erişim için kimlik denetimini ekledin.",
                10,
            )],
            waiting: &["K4", "K5"],
        },
        Step {
            mv: place("ip-rate-limiter", 1),
            block: "ip-rate-limiter",
            change: -5,
            total: 5,
            sentences: &[
                ("Kota denetimi eklendi.", 10),
                (
                    "Bu sırada kota dışı trafik hâlâ kimlik hizmetini meşgul ediyor.",
                    -15,
                ),
            ],
            waiting: &[],
        },
        Step {
            mv: Move::Relocate {
                from: Slot::new(CHAIN, 1),
                to: Slot::new(CHAIN, 0),
            },
            block: "ip-rate-limiter",
            change: 25,
            total: 30,
            sentences: &[(
                "Kota dışı istekler artık kimlik hizmetine ulaşmadan eleniyor.",
                25,
            )],
            waiting: &[],
        },
        Step {
            mv: place("shared-response-cache", 2),
            block: "shared-response-cache",
            change: -5,
            total: 25,
            sentences: &[(
                "Bu uç nokta kişiye özel yanıt veriyor. Ortak yanıt önbelleği vaka koşulunu ihlal ediyor.",
                -5,
            )],
            waiting: &[],
        },
        Step {
            mv: Move::Remove {
                from: Slot::new(CHAIN, 2),
            },
            block: "shared-response-cache",
            change: 5,
            total: 30,
            sentences: &[("Ortak önbelleği kaldırarak ihlali giderdin.", 5)],
            waiting: &[],
        },
        Step {
            mv: place("route-to-ticket-service", 2),
            block: "route-to-ticket-service",
            change: 20,
            total: 50,
            sentences: &[
                ("Yönlendirmeyi ekledin.", 10),
                ("Servise ulaşmadan önce kimlik denetimini sağladın.", 10),
            ],
            waiting: &[],
        },
    ];

    let mut session = Session::new(Chapter::from_json(TICKET_LAUNCH).unwrap());
    let last = steps.len() - 1;
    for (index, step) in steps.iter().enumerate() {
        let n = index + 1;
        let outcome = session.play(&step.mv).unwrap();
        assert_eq!(outcome.change, step.change, "step {n}: change");
        assert_eq!(outcome.total, step.total, "step {n}: total");
        assert_eq!(outcome.complete, index == last, "step {n}: complete");

        let explanation = &outcome.explanation;
        assert_eq!(
            explanation.block.as_ref().map(|b| b.as_str()),
            Some(step.block),
            "step {n}: block"
        );
        let sentences: Vec<_> = explanation
            .changes
            .iter()
            .map(|change| (change.message(), change.points()))
            .collect();
        assert_eq!(sentences, step.sentences, "step {n}: sentences");
        let waiting: Vec<_> = explanation.waiting.iter().map(|r| r.as_str()).collect();
        assert_eq!(waiting, step.waiting, "step {n}: waiting");
    }

    // Undo walks the log back to an empty design and zero score.
    for _ in &steps {
        assert!(session.undo());
    }
    assert!(session.design().is_empty());
    assert_eq!(session.score(), 0);
}
