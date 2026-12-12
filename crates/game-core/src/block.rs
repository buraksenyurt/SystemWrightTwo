//! Block types and the palette the player picks them from.

use crate::BlockId;

/// A block type offered in the palette.
///
/// Names stay in English (`IP Rate Limiter`); descriptions are player-facing
/// text in the scenario's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// Identifier used by designs, moves and rules.
    pub id: BlockId,
    /// Display name.
    pub name: String,
    /// One-sentence responsibility shown in the palette (F02).
    pub description: String,
    /// Hard limit on instances in a design, enforced on every move;
    /// `None` means unlimited. Exceeding it is impossible, not penalised.
    pub max_instances: Option<usize>,
}

/// The block types a chapter offers, in display order.
///
/// A palette contains both the blocks a solution needs and decoys that look
/// plausible but break the case's conditions (F02). Duplicate identifiers
/// are reported by scenario validation; until then [`get`]
/// returns the first match.
///
/// [`get`]: Palette::get
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Palette {
    blocks: Vec<Block>,
}

impl Palette {
    /// Creates a palette with the given blocks, keeping their order.
    pub fn new(blocks: Vec<Block>) -> Self {
        Self { blocks }
    }

    /// All blocks in display order.
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// The block with the given identifier, if the palette offers it.
    pub fn get(&self, id: &BlockId) -> Option<&Block> {
        self.blocks.iter().find(|block| &block.id == id)
    }

    /// Whether the palette offers a block with the given identifier.
    pub fn contains(&self, id: &BlockId) -> bool {
        self.get(id).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(id: &str, name: &str) -> Block {
        Block {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            max_instances: Some(1),
        }
    }

    #[test]
    fn keeps_display_order_and_finds_blocks() {
        let palette = Palette::new(vec![
            block("ip-rate-limiter", "IP Rate Limiter"),
            block("authentication", "Authentication"),
        ]);

        let names: Vec<_> = palette.blocks().iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["IP Rate Limiter", "Authentication"]);
        assert_eq!(
            palette
                .get(&"authentication".into())
                .map(|b| b.name.as_str()),
            Some("Authentication")
        );
        assert!(!palette.contains(&"retry".into()));
    }
}
