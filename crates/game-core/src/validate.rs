//! Content validation: problems a chapter must not have before it opens
//! (PROJECT_OVERVIEW §6, "İçerik doğrulama").
//!
//! The scenario format only checks shape. Validation checks meaning: every
//! identifier a rule or zone mentions exists, orders do not contradict each
//! other, and the chapter can actually be completed. All problems are
//! collected so an author can fix them in one pass.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;

use crate::{
    BlockId, Chapter, MarkupError, Requirement, RequirementKind, RestrictionKind, RuleId,
    RuleState, ZoneId,
};

/// One problem in a chapter's content.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValidationIssue {
    /// Two palette blocks share an identifier.
    DuplicateBlock(BlockId),
    /// Two zones share an identifier.
    DuplicateZone(ZoneId),
    /// Two rules (requirements or restrictions) share an identifier.
    DuplicateRule(RuleId),
    /// A requirement needs a block the palette does not offer, so it can
    /// never be satisfied.
    RequiredBlockNotInPalette {
        /// The requirement.
        rule: RuleId,
        /// The missing block.
        block: BlockId,
    },
    /// A restriction mentions a block the palette does not offer.
    UnknownBlock {
        /// The restriction.
        rule: RuleId,
        /// The unknown block.
        block: BlockId,
    },
    /// A zone's `accepts` list mentions a block the palette does not offer.
    UnknownAcceptedBlock {
        /// The zone.
        zone: ZoneId,
        /// The unknown block.
        block: BlockId,
    },
    /// A requirement refers to a zone the chapter does not define.
    UnknownZone {
        /// The requirement.
        rule: RuleId,
        /// The unknown zone.
        zone: ZoneId,
    },
    /// Order requirements in a zone form a cycle (A before B, B before A),
    /// so they can never all be satisfied.
    OrderCycle {
        /// Zone the orders apply to.
        zone: ZoneId,
        /// Requirements that form the cycle, in rule-set order.
        rules: Vec<RuleId>,
    },
    /// A requirement needs a block in a zone that does not accept it.
    RequiredBlockRejected {
        /// The requirement.
        rule: RuleId,
        /// The block.
        block: BlockId,
        /// The zone that refuses it.
        zone: ZoneId,
    },
    /// A requirement needs a block that a restriction forbids, so the
    /// chapter cannot be completed without a violation.
    RequiredBlockForbidden {
        /// The requirement.
        rule: RuleId,
        /// The block.
        block: BlockId,
        /// The restriction that forbids it.
        restriction: RuleId,
    },
    /// The chapter has no requirements, so it would be complete at once.
    NoRequirements,
    /// A rule lacks a sentence for a change it can make (F04).
    MissingMessage {
        /// The rule.
        rule: RuleId,
        /// Which sentence: `satisfied`, `pending`, `violated` or `resolved`.
        message: &'static str,
    },
    /// A rule does not say which case condition it checks (F07).
    MissingCondition(RuleId),
    /// A rule's condition is not a word-for-word quote from the case text,
    /// so the summary could not point the player back to the case (F07).
    ConditionNotInCase(RuleId),
    /// A case paragraph's emphasis markers cannot be read.
    CaseMarkup {
        /// The paragraph, numbered from 1.
        paragraph: usize,
        /// What is wrong.
        error: MarkupError,
    },
}

impl fmt::Display for ValidationIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateBlock(block) => write!(f, "block id `{block}` is used more than once"),
            Self::DuplicateZone(zone) => write!(f, "zone id `{zone}` is used more than once"),
            Self::DuplicateRule(rule) => write!(f, "rule id `{rule}` is used more than once"),
            Self::RequiredBlockNotInPalette { rule, block } => write!(
                f,
                "rule `{rule}` requires block `{block}`, which is not in the palette"
            ),
            Self::UnknownBlock { rule, block } => {
                write!(f, "rule `{rule}` mentions unknown block `{block}`")
            }
            Self::UnknownAcceptedBlock { zone, block } => {
                write!(f, "zone `{zone}` accepts unknown block `{block}`")
            }
            Self::UnknownZone { rule, zone } => {
                write!(f, "rule `{rule}` refers to unknown zone `{zone}`")
            }
            Self::OrderCycle { zone, rules } => {
                let rules: Vec<_> = rules.iter().map(RuleId::as_str).collect();
                write!(
                    f,
                    "order rules {} contradict each other in zone `{zone}`",
                    rules.join(", ")
                )
            }
            Self::RequiredBlockRejected { rule, block, zone } => write!(
                f,
                "rule `{rule}` needs block `{block}` in zone `{zone}`, which does not accept it"
            ),
            Self::RequiredBlockForbidden {
                rule,
                block,
                restriction,
            } => write!(
                f,
                "rule `{rule}` needs block `{block}`, but rule `{restriction}` forbids it"
            ),
            Self::NoRequirements => f.write_str("chapter has no requirements"),
            Self::MissingMessage { rule, message } => {
                write!(f, "rule `{rule}` has no `{message}` message")
            }
            Self::MissingCondition(rule) => write!(f, "rule `{rule}` has no `condition`"),
            Self::ConditionNotInCase(rule) => write!(
                f,
                "rule `{rule}`: `condition` is not quoted word for word from the case text"
            ),
            Self::CaseMarkup { paragraph, error } => {
                write!(f, "case paragraph {paragraph}: {error}")
            }
        }
    }
}

impl Chapter {
    /// Every content problem of the chapter, in a stable order; `Ok` when
    /// there is none.
    pub fn validate(&self) -> Result<(), Vec<ValidationIssue>> {
        let mut issues = Vec::new();
        self.check_duplicates(&mut issues);
        self.check_references(&mut issues);
        self.check_order_cycles(&mut issues);
        self.check_solvable(&mut issues);
        self.check_messages(&mut issues);
        self.check_conditions(&mut issues);
        if issues.is_empty() {
            Ok(())
        } else {
            Err(issues)
        }
    }

    fn check_duplicates(&self, issues: &mut Vec<ValidationIssue>) {
        let mut seen = HashSet::new();
        for block in self.palette.blocks() {
            if !seen.insert(&block.id) {
                issues.push(ValidationIssue::DuplicateBlock(block.id.clone()));
            }
        }
        let mut seen = HashSet::new();
        for zone in &self.zones {
            if !seen.insert(&zone.id) {
                issues.push(ValidationIssue::DuplicateZone(zone.id.clone()));
            }
        }
        let mut seen = HashSet::new();
        let rule_ids = self
            .rules
            .requirements
            .iter()
            .map(|rule| &rule.id)
            .chain(self.rules.restrictions.iter().map(|rule| &rule.id));
        for id in rule_ids {
            if !seen.insert(id) {
                issues.push(ValidationIssue::DuplicateRule(id.clone()));
            }
        }
    }

    fn check_references(&self, issues: &mut Vec<ValidationIssue>) {
        for zone in &self.zones {
            for block in zone.accepts.iter().flatten() {
                if !self.palette.contains(block) {
                    issues.push(ValidationIssue::UnknownAcceptedBlock {
                        zone: zone.id.clone(),
                        block: block.clone(),
                    });
                }
            }
        }
        for rule in &self.rules.requirements {
            for block in rule.blocks() {
                if !self.palette.contains(block) {
                    issues.push(ValidationIssue::RequiredBlockNotInPalette {
                        rule: rule.id.clone(),
                        block: block.clone(),
                    });
                }
            }
            let zone = requirement_zone(rule);
            if self.zone(zone).is_none() {
                issues.push(ValidationIssue::UnknownZone {
                    rule: rule.id.clone(),
                    zone: zone.clone(),
                });
            }
        }
        for rule in &self.rules.restrictions {
            if !self.palette.contains(rule.block()) {
                issues.push(ValidationIssue::UnknownBlock {
                    rule: rule.id.clone(),
                    block: rule.block().clone(),
                });
            }
        }
    }

    fn check_order_cycles(&self, issues: &mut Vec<ValidationIssue>) {
        // Order edges per zone: first -> then, with the rule that adds it.
        let mut edges: BTreeMap<&ZoneId, Vec<(&BlockId, &BlockId, &RuleId)>> = BTreeMap::new();
        for rule in &self.rules.requirements {
            if let RequirementKind::Before { first, then, zone } = &rule.kind {
                edges.entry(zone).or_default().push((first, then, &rule.id));
            }
        }

        for (zone, edges) in edges {
            let reach = reachability(&edges);
            let reaches = |from: &BlockId, to: &BlockId| {
                reach.get(from).is_some_and(|targets| targets.contains(to))
            };
            // An edge is on a cycle when its target leads back to its source.
            // Group such edges by the set of blocks that reach each other.
            let mut cycles: BTreeMap<BTreeSet<&BlockId>, Vec<RuleId>> = BTreeMap::new();
            for (first, then, rule) in &edges {
                if first == then || reaches(then, first) {
                    let component: BTreeSet<_> = reach[first]
                        .iter()
                        .copied()
                        .filter(|block| reaches(block, first))
                        .chain([*first])
                        .collect();
                    cycles.entry(component).or_default().push((*rule).clone());
                }
            }
            for rules in cycles.into_values() {
                issues.push(ValidationIssue::OrderCycle {
                    zone: zone.clone(),
                    rules,
                });
            }
        }
    }

    fn check_solvable(&self, issues: &mut Vec<ValidationIssue>) {
        if self.rules.requirements.is_empty() {
            issues.push(ValidationIssue::NoRequirements);
        }
        for rule in &self.rules.requirements {
            let zone = requirement_zone(rule);
            for block in rule.blocks() {
                if let Some(target) = self.zone(zone)
                    && !target.accepts(block)
                {
                    issues.push(ValidationIssue::RequiredBlockRejected {
                        rule: rule.id.clone(),
                        block: block.clone(),
                        zone: zone.clone(),
                    });
                }
                for restriction in &self.rules.restrictions {
                    let forbids = match &restriction.kind {
                        RestrictionKind::Forbidden { block: forbidden } => forbidden == block,
                        RestrictionKind::AtMost {
                            block: limited,
                            max,
                        } => limited == block && *max == 0,
                    };
                    if forbids {
                        issues.push(ValidationIssue::RequiredBlockForbidden {
                            rule: rule.id.clone(),
                            block: block.clone(),
                            restriction: restriction.id.clone(),
                        });
                    }
                }
            }
        }
    }

    fn check_messages(&self, issues: &mut Vec<ValidationIssue>) {
        for rule in &self.rules.requirements {
            // A presence rule is never violated, so it needs no such sentence.
            let reachable: &[RuleState] = match rule.kind {
                RequirementKind::Present { .. } => &[RuleState::Satisfied, RuleState::Pending],
                RequirementKind::Before { .. } | RequirementKind::PlacedIn { .. } => &[
                    RuleState::Satisfied,
                    RuleState::Pending,
                    RuleState::Violated,
                ],
            };
            for state in reachable {
                if rule.messages.for_state(*state).trim().is_empty() {
                    issues.push(ValidationIssue::MissingMessage {
                        rule: rule.id.clone(),
                        message: state_name(*state),
                    });
                }
            }
        }
        for rule in &self.rules.restrictions {
            let messages = [
                ("violated", &rule.messages.violated),
                ("resolved", &rule.messages.resolved),
            ];
            for (name, text) in messages {
                if text.trim().is_empty() {
                    issues.push(ValidationIssue::MissingMessage {
                        rule: rule.id.clone(),
                        message: name,
                    });
                }
            }
        }
    }
}

impl Chapter {
    fn check_conditions(&self, issues: &mut Vec<ValidationIssue>) {
        // Line breaks and repeated spaces do not matter for a quote.
        let normalize = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        for (paragraph, error) in self.text.markup_errors() {
            issues.push(ValidationIssue::CaseMarkup { paragraph, error });
        }
        // Conditions quote the text the player reads, without markers.
        let case = normalize(&self.text.plain_case_text());
        let rules = self
            .rules
            .requirements
            .iter()
            .map(|rule| (&rule.id, &rule.condition))
            .chain(
                self.rules
                    .restrictions
                    .iter()
                    .map(|rule| (&rule.id, &rule.condition)),
            );
        for (id, condition) in rules {
            let condition = normalize(condition);
            if condition.is_empty() {
                issues.push(ValidationIssue::MissingCondition(id.clone()));
            } else if !case.contains(&condition) {
                issues.push(ValidationIssue::ConditionNotInCase(id.clone()));
            }
        }
    }
}

fn requirement_zone(rule: &Requirement) -> &ZoneId {
    match &rule.kind {
        RequirementKind::Present { zone, .. }
        | RequirementKind::Before { zone, .. }
        | RequirementKind::PlacedIn { zone, .. } => zone,
    }
}

fn state_name(state: RuleState) -> &'static str {
    match state {
        RuleState::Satisfied => "satisfied",
        RuleState::Pending => "pending",
        RuleState::Violated => "violated",
    }
}

/// For each block, every block reachable from it along one or more edges.
fn reachability<'a>(
    edges: &[(&'a BlockId, &'a BlockId, &RuleId)],
) -> BTreeMap<&'a BlockId, BTreeSet<&'a BlockId>> {
    let mut next: BTreeMap<&BlockId, BTreeSet<&BlockId>> = BTreeMap::new();
    for (first, then, _) in edges {
        next.entry(first).or_default().insert(then);
        next.entry(then).or_default();
    }
    next.keys()
        .map(|&start| {
            let mut seen = BTreeSet::new();
            let mut stack: Vec<_> = next[start].iter().copied().collect();
            while let Some(block) = stack.pop() {
                if seen.insert(block) {
                    stack.extend(next[block].iter().copied());
                }
            }
            (start, seen)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{AUTH, CACHE, CHAIN, RL, ROUTE, sample_chapter};
    use crate::{Block, Requirement, RequirementMessages, Restriction, RestrictionMessages, Zone};

    /// A sentence of the sample case text, usable as any rule's condition.
    const CASE_QUOTE: &str = "Bu akışta ortak yanıt önbelleği kullanılmayacak.";

    fn messages() -> RequirementMessages {
        RequirementMessages {
            satisfied: "s".into(),
            pending: "p".into(),
            violated: "v".into(),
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
            messages: messages(),
            condition: CASE_QUOTE.into(),
        }
    }

    fn issues(chapter: &Chapter) -> Vec<ValidationIssue> {
        chapter.validate().unwrap_err()
    }

    #[test]
    fn sample_chapter_is_valid() {
        assert_eq!(sample_chapter().validate(), Ok(()));
    }

    #[test]
    fn reports_unknown_block_ids() {
        let mut chapter = sample_chapter();
        chapter.rules.restrictions.push(Restriction {
            id: "no-lb".into(),
            kind: RestrictionKind::Forbidden {
                block: "load-balancer".into(),
            },
            messages: RestrictionMessages {
                violated: "v".into(),
                resolved: "r".into(),
            },
            condition: CASE_QUOTE.into(),
        });
        chapter.zones[0].accepts = Some(vec![RL.into(), AUTH.into(), ROUTE.into(), "cdn".into()]);

        assert_eq!(
            issues(&chapter),
            [
                ValidationIssue::UnknownAcceptedBlock {
                    zone: CHAIN.into(),
                    block: "cdn".into()
                },
                ValidationIssue::UnknownBlock {
                    rule: "no-lb".into(),
                    block: "load-balancer".into()
                },
            ]
        );
    }

    #[test]
    fn reports_required_blocks_missing_from_the_palette() {
        let mut chapter = sample_chapter();
        chapter.palette = crate::Palette::new(
            chapter
                .palette
                .blocks()
                .iter()
                .filter(|block| block.id.as_str() != ROUTE)
                .cloned()
                .collect(),
        );
        assert_eq!(
            issues(&chapter),
            [
                ValidationIssue::RequiredBlockNotInPalette {
                    rule: "K3".into(),
                    block: ROUTE.into()
                },
                ValidationIssue::RequiredBlockNotInPalette {
                    rule: "K5".into(),
                    block: ROUTE.into()
                },
            ]
        );
    }

    #[test]
    fn reports_contradicting_orders() {
        let mut chapter = sample_chapter();
        // K4: RL before AUTH, K5: AUTH before ROUTE; X closes the loop.
        chapter.rules.requirements.push(before("X", ROUTE, RL));
        assert_eq!(
            issues(&chapter),
            [ValidationIssue::OrderCycle {
                zone: CHAIN.into(),
                rules: vec!["K4".into(), "K5".into(), "X".into()]
            }]
        );
        assert_eq!(
            issues(&chapter)[0].to_string(),
            "order rules K4, K5, X contradict each other in zone `request-chain`"
        );
    }

    #[test]
    fn separate_cycles_and_self_orders_are_reported_separately() {
        let mut chapter = sample_chapter();
        chapter.rules.requirements.push(before("Y", AUTH, RL));
        chapter.rules.requirements.push(before("Z", CACHE, CACHE));
        let cycles: Vec<_> = issues(&chapter)
            .into_iter()
            .filter_map(|issue| match issue {
                ValidationIssue::OrderCycle { rules, .. } => Some(rules),
                _ => None,
            })
            .collect();
        assert_eq!(
            cycles,
            [vec!["K4".into(), "Y".into()], vec![RuleId::from("Z")]]
        );
    }

    #[test]
    fn orders_in_different_zones_do_not_form_a_cycle() {
        let mut chapter = sample_chapter();
        chapter.zones.push(Zone {
            id: "other".into(),
            name: "Other".into(),
            description: None,
            accepts: None,
        });
        let mut reverse = before("Y", AUTH, RL);
        reverse.kind = RequirementKind::Before {
            first: AUTH.into(),
            then: RL.into(),
            zone: "other".into(),
        };
        chapter.rules.requirements.push(reverse);
        assert_eq!(chapter.validate(), Ok(()));
    }

    #[test]
    fn reports_duplicates_and_unknown_zones() {
        let mut chapter = sample_chapter();
        let first = chapter.palette.blocks()[0].clone();
        let mut blocks = chapter.palette.blocks().to_vec();
        blocks.push(first);
        chapter.palette = crate::Palette::new(blocks);
        chapter.zones.push(chapter.zones[0].clone());
        let mut copy = chapter.rules.requirements[0].clone();
        copy.kind = RequirementKind::Present {
            block: RL.into(),
            zone: "nowhere".into(),
        };
        chapter.rules.requirements.push(copy);

        assert_eq!(
            issues(&chapter),
            [
                ValidationIssue::DuplicateBlock(RL.into()),
                ValidationIssue::DuplicateZone(CHAIN.into()),
                ValidationIssue::DuplicateRule("K1".into()),
                ValidationIssue::UnknownZone {
                    rule: "K1".into(),
                    zone: "nowhere".into()
                },
            ]
        );
    }

    #[test]
    fn reports_unsolvable_chapters() {
        let mut chapter = sample_chapter();
        chapter.zones[0].accepts = Some(vec![RL.into(), ROUTE.into()]);
        chapter.rules.restrictions.push(Restriction {
            id: "no-route".into(),
            kind: RestrictionKind::AtMost {
                block: ROUTE.into(),
                max: 0,
            },
            messages: RestrictionMessages {
                violated: "v".into(),
                resolved: "r".into(),
            },
            condition: CASE_QUOTE.into(),
        });
        let found = issues(&chapter);
        assert!(found.contains(&ValidationIssue::RequiredBlockRejected {
            rule: "K2".into(),
            block: AUTH.into(),
            zone: CHAIN.into()
        }));
        assert!(found.contains(&ValidationIssue::RequiredBlockForbidden {
            rule: "K3".into(),
            block: ROUTE.into(),
            restriction: "no-route".into()
        }));

        let empty = Chapter {
            palette: crate::Palette::new(vec![Block {
                id: AUTH.into(),
                name: "Authentication".into(),
                description: String::new(),
                max_instances: None,
            }]),
            ..Chapter::default()
        };
        assert_eq!(issues(&empty), [ValidationIssue::NoRequirements]);
    }

    #[test]
    fn reports_missing_messages_only_for_reachable_changes() {
        let mut chapter = sample_chapter();
        // K1 is a presence rule: an empty "violated" sentence is fine.
        assert!(chapter.rules.requirements[0].messages.violated.is_empty());
        chapter.rules.requirements[3].messages.violated = " ".into();
        chapter.rules.restrictions[0].messages.resolved.clear();
        assert_eq!(
            issues(&chapter),
            [
                ValidationIssue::MissingMessage {
                    rule: "K4".into(),
                    message: "violated"
                },
                ValidationIssue::MissingMessage {
                    rule: "no-shared-cache".into(),
                    message: "resolved"
                },
            ]
        );
    }

    #[test]
    fn reports_conditions_that_are_missing_or_not_quoted_from_the_case() {
        let mut chapter = sample_chapter();
        chapter.rules.requirements[0].condition = "  ".into();
        // Rewording is not quoting.
        chapter.rules.restrictions[0].condition = "Ortak önbellek kullanılmamalı.".into();
        // Line breaks inside a quote are fine.
        chapter.rules.restrictions[1].condition =
            "Ekip bu uç noktada\nasenkron işlemeye izin vermiyor.".into();
        assert_eq!(
            issues(&chapter),
            [
                ValidationIssue::MissingCondition("K1".into()),
                ValidationIssue::ConditionNotInCase("no-shared-cache".into()),
            ]
        );
    }

    #[test]
    fn conditions_ignore_markers_and_broken_markers_are_reported() {
        let mut chapter = sample_chapter();
        chapter.text.case_text = chapter.text.case_text.replace(
            "Bu akışta ortak yanıt önbelleği kullanılmayacak.",
            "Bu akışta **ortak yanıt önbelleği** ==kullanılmayacak==.",
        );
        assert_eq!(chapter.validate(), Ok(()));

        chapter.text.case_text.push_str("\n\nSon ==ipucu");
        assert_eq!(
            issues(&chapter),
            [ValidationIssue::CaseMarkup {
                paragraph: 12,
                error: MarkupError::Unclosed("==")
            }]
        );
    }
}
