//! A chapter: what the player can place, where, and how it is judged.

use crate::markup::{self, Emphasis, MarkupError, Span};
use crate::{BlockId, Design, Move, MoveError, Palette, RuleSet, Zone, ZoneId};

/// Everything the core needs to play one chapter.
///
/// Besides the rules that score a design, a chapter decides which moves
/// are allowed at all (PROJECT_OVERVIEW §4): the editor prevents physically
/// impossible combinations, and the core rejects them too, so tests and the
/// desktop build never depend on the editor. A teaching mistake, such
/// as a decoy block, stays placeable so the game can explain it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Chapter {
    /// Identifier, title and player-facing text.
    pub text: ChapterText,
    /// Blocks the player can pick.
    pub palette: Palette,
    /// Zones blocks can be placed in.
    pub zones: Vec<Zone>,
    /// Rules that score a design.
    pub rules: RuleSet,
}

/// A chapter's identifier and the text shown to the player, in the
/// scenario's language.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChapterText {
    /// Stable identifier, for example `ticket-launch`.
    pub id: String,
    /// Title shown in the case panel.
    pub title: String,
    /// What the player should be able to explain after the chapter.
    pub learning_goal: String,
    /// The case (about 500 words); a blank line separates paragraphs and
    /// `**term**` and `==hint==` mark emphasis (see [`Emphasis`]). See
    /// [`paragraphs`](ChapterText::paragraphs).
    pub case_text: String,
    /// The task sentence shown under the case.
    pub task: String,
    /// Id of the topic the chapter belongs to in the chapter library (see
    /// [`Topic`](crate::Topic)); `None` lists it under "other".
    pub topic: Option<String>,
    /// How hard the chapter is, if the author said so.
    pub difficulty: Option<Difficulty>,
}

/// How hard a chapter is, as the chapter library shows and filters it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    /// For players new to the topic.
    Beginner,
    /// Needs the basics of the topic.
    Intermediate,
    /// Combines several ideas or hides the key condition well.
    Advanced,
}

impl Difficulty {
    /// Every difficulty, easiest first.
    pub const ALL: [Difficulty; 3] = [Self::Beginner, Self::Intermediate, Self::Advanced];
}

impl ChapterText {
    /// The case text split into paragraphs of [`Span`]s: blank lines
    /// separate paragraphs, single line breaks inside a paragraph become
    /// spaces. A paragraph whose markers cannot be read (validation reports
    /// it) is shown as it is written.
    pub fn paragraphs(&self) -> Vec<Vec<Span>> {
        self.raw_paragraphs()
            .map(|paragraph| {
                markup::parse(&paragraph).unwrap_or_else(|_| {
                    vec![Span {
                        text: paragraph,
                        emphasis: Emphasis::Plain,
                    }]
                })
            })
            .collect()
    }

    /// The case text without markers, its paragraphs joined by a space:
    /// what rule conditions are quoted from.
    pub fn plain_case_text(&self) -> String {
        self.paragraphs()
            .iter()
            .map(|spans| {
                spans
                    .iter()
                    .map(|span| span.text.as_str())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The first marker problem of each paragraph, numbered from 1.
    pub(crate) fn markup_errors(&self) -> Vec<(usize, MarkupError)> {
        self.raw_paragraphs()
            .enumerate()
            .filter_map(|(index, paragraph)| Some((index + 1, markup::parse(&paragraph).err()?)))
            .collect()
    }

    fn raw_paragraphs(&self) -> impl Iterator<Item = String> {
        self.case_text
            .split("\n\n")
            .map(|paragraph| paragraph.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|paragraph| !paragraph.is_empty())
    }
}

impl Chapter {
    /// An empty design with one chain per zone.
    pub fn empty_design(&self) -> Design {
        Design::empty(self.zones.iter().map(|zone| zone.id.clone()))
    }

    /// The zone with the given identifier.
    pub fn zone(&self, id: &ZoneId) -> Option<&Zone> {
        self.zones.iter().find(|zone| &zone.id == id)
    }

    /// Applies `mv` to `design` if the chapter allows it.
    ///
    /// Checks, in order: the block is in the palette, the target zone
    /// accepts it, and placing it stays within its instance limit. Missing
    /// zones and positions are reported by [`Design::apply`]. On error
    /// `design` is unchanged.
    pub fn apply(&self, design: &Design, mv: &Move) -> Result<Design, MoveError> {
        match mv {
            Move::Place { block, to } => {
                let entry = self
                    .palette
                    .get(block)
                    .ok_or_else(|| MoveError::UnknownBlock(block.clone()))?;
                self.check_zone(block, &to.zone)?;
                if let Some(max) = entry.max_instances
                    && design.count(block) >= max
                {
                    return Err(MoveError::InstanceLimit {
                        block: block.clone(),
                        max,
                    });
                }
            }
            Move::Relocate { from, to } => {
                // Moving keeps the count; only the target zone matters. A
                // missing source slot is reported by Design::apply.
                if let Some(block) = design.block_at(from) {
                    self.check_zone(block, &to.zone)?;
                }
            }
            Move::Remove { .. } => {}
        }
        design.apply(mv)
    }

    fn check_zone(&self, block: &BlockId, zone: &ZoneId) -> Result<(), MoveError> {
        match self.zone(zone) {
            Some(target) if !target.accepts(block) => Err(MoveError::ZoneRejects {
                block: block.clone(),
                zone: zone.clone(),
            }),
            // An unknown zone is reported by Design::apply.
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{AUTH, CACHE, CHAIN, RL, ROUTE, place, relocate, sample_chapter};
    use crate::{Block, Slot};

    const SIDE: &str = "side-zone";

    /// The sample chapter plus a zone that only accepts the cache.
    fn two_zone_chapter() -> Chapter {
        let mut chapter = sample_chapter();
        chapter.zones.push(Zone {
            id: SIDE.into(),
            name: "Side".into(),
            description: None,
            accepts: Some(vec![CACHE.into()]),
        });
        chapter
    }

    fn build(chapter: &Chapter, moves: &[Move]) -> Design {
        moves.iter().fold(chapter.empty_design(), |design, mv| {
            chapter.apply(&design, mv).unwrap()
        })
    }

    #[test]
    fn case_text_splits_into_paragraphs() {
        let text = ChapterText {
            case_text: "Birinci  paragraf\nsürüyor.\n\n\n\nİkinci.\n\n  \n".into(),
            ..ChapterText::default()
        };
        let plain = |text: &str| Span {
            text: text.into(),
            emphasis: Emphasis::Plain,
        };
        assert_eq!(
            text.paragraphs(),
            [
                vec![plain("Birinci paragraf sürüyor.")],
                vec![plain("İkinci.")]
            ]
        );
        assert_eq!(sample_chapter().text.paragraphs().len(), 11);
    }

    #[test]
    fn case_text_markers_become_spans_and_leave_the_plain_text() {
        let text = ChapterText {
            case_text: "Önce **kota**,\nsonra ==kimlik==.\n\nBir **açık işaret".into(),
            ..ChapterText::default()
        };
        assert_eq!(
            text.paragraphs()[0],
            [
                Span {
                    text: "Önce ".into(),
                    emphasis: Emphasis::Plain
                },
                Span {
                    text: "kota".into(),
                    emphasis: Emphasis::Term
                },
                Span {
                    text: ", sonra ".into(),
                    emphasis: Emphasis::Plain
                },
                Span {
                    text: "kimlik".into(),
                    emphasis: Emphasis::Hint
                },
                Span {
                    text: ".".into(),
                    emphasis: Emphasis::Plain
                },
            ]
        );
        // A broken paragraph is shown as written.
        assert_eq!(text.paragraphs()[1][0].text, "Bir **açık işaret");
        assert_eq!(
            text.plain_case_text(),
            "Önce kota, sonra kimlik. Bir **açık işaret"
        );
        assert_eq!(text.markup_errors(), [(2, MarkupError::Unclosed("**"))]);
    }

    #[test]
    fn allowed_moves_behave_like_design_apply() {
        let chapter = sample_chapter();
        let design = build(&chapter, &[place(AUTH, 0), place(RL, 0), place(ROUTE, 2)]);
        assert_eq!(
            chapter.apply(&design, &relocate(0, 1)),
            design.apply(&relocate(0, 1))
        );
    }

    #[test]
    fn rejects_blocks_outside_the_palette() {
        let chapter = sample_chapter();
        let empty = chapter.empty_design();
        assert_eq!(
            chapter.apply(&empty, &place("load-balancer", 0)),
            Err(MoveError::UnknownBlock("load-balancer".into()))
        );
    }

    #[test]
    fn rejects_a_second_instance_but_allows_it_after_removal() {
        let chapter = sample_chapter();
        let design = build(&chapter, &[place(AUTH, 0)]);
        assert_eq!(
            chapter.apply(&design, &place(AUTH, 1)),
            Err(MoveError::InstanceLimit {
                block: AUTH.into(),
                max: 1
            })
        );

        let removed = chapter
            .apply(
                &design,
                &Move::Remove {
                    from: Slot::new(CHAIN, 0),
                },
            )
            .unwrap();
        assert!(chapter.apply(&removed, &place(AUTH, 0)).is_ok());
    }

    #[test]
    fn decoys_stay_placeable() {
        // Forbidden blocks cost points but are not move errors.
        let chapter = sample_chapter();
        assert!(
            chapter
                .apply(&chapter.empty_design(), &place(CACHE, 0))
                .is_ok()
        );
    }

    #[test]
    fn blocks_without_a_limit_can_repeat() {
        let mut chapter = sample_chapter();
        chapter.palette = crate::Palette::new(vec![Block {
            id: AUTH.into(),
            name: "Authentication".into(),
            description: String::new(),
            max_instances: None,
        }]);
        build(&chapter, &[place(AUTH, 0), place(AUTH, 1), place(AUTH, 2)]);
    }

    #[test]
    fn rejects_zones_that_do_not_accept_the_block() {
        let chapter = two_zone_chapter();
        let design = build(&chapter, &[place(AUTH, 0)]);

        let into_side = Move::Place {
            block: RL.into(),
            to: Slot::new(SIDE, 0),
        };
        assert_eq!(
            chapter.apply(&design, &into_side),
            Err(MoveError::ZoneRejects {
                block: RL.into(),
                zone: SIDE.into()
            })
        );

        let moved = Move::Relocate {
            from: Slot::new(CHAIN, 0),
            to: Slot::new(SIDE, 0),
        };
        assert_eq!(
            chapter.apply(&design, &moved),
            Err(MoveError::ZoneRejects {
                block: AUTH.into(),
                zone: SIDE.into()
            })
        );

        let cache_to_side = Move::Place {
            block: CACHE.into(),
            to: Slot::new(SIDE, 0),
        };
        assert!(chapter.apply(&design, &cache_to_side).is_ok());
    }

    #[test]
    fn relocating_a_block_at_its_limit_is_allowed() {
        let chapter = sample_chapter();
        let design = build(&chapter, &[place(AUTH, 0), place(RL, 1)]);
        assert!(chapter.apply(&design, &relocate(1, 0)).is_ok());
    }

    #[test]
    fn structural_errors_still_come_from_the_design() {
        let chapter = sample_chapter();
        let empty = chapter.empty_design();
        assert_eq!(
            chapter.apply(&empty, &place(AUTH, 3)),
            Err(MoveError::SlotOutOfRange {
                slot: Slot::new(CHAIN, 3),
                len: 0
            })
        );
        assert_eq!(
            chapter.apply(
                &empty,
                &Move::Place {
                    block: AUTH.into(),
                    to: Slot::new("nowhere", 0)
                }
            ),
            Err(MoveError::UnknownZone("nowhere".into()))
        );
    }
}
