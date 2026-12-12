//! Moves the player makes and the errors applying them can produce.

use std::error::Error;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{BlockId, Slot, ZoneId};

/// One completed edit of the design (F03).
///
/// The editor turns a finished drag, or a confirmed keyboard action, into
/// exactly one move. Cancelled drags and scrolling produce no move.
///
/// Moves are saved with the player's progress (see [`SaveGame`](crate::SaveGame)),
/// so their serialized shape is part of the save format.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Move {
    /// Inserts `block` at `to`. The index may equal the chain length, which
    /// appends to the end.
    Place {
        /// Block to insert.
        block: BlockId,
        /// Where to insert it.
        to: Slot,
    },
    /// Takes the block at `from` out of the design.
    Remove {
        /// Position of the block to remove.
        from: Slot,
    },
    /// Moves the block at `from` to `to`, within a zone or across zones.
    ///
    /// `to.index` is read after the block has been taken out: in the chain
    /// `[A, B, C]`, moving `A` to the end is `from: 0, to: 2`.
    Relocate {
        /// Current position of the block.
        from: Slot,
        /// Position it ends up at.
        to: Slot,
    },
}

/// Why a move could not be applied. The design is left unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MoveError {
    /// The design has no zone with this identifier.
    UnknownZone(ZoneId),
    /// The slot's index is outside the zone's chain.
    SlotOutOfRange {
        /// The slot that was asked for.
        slot: Slot,
        /// Length of the chain when the slot was checked.
        len: usize,
    },
    /// The chapter's palette has no such block.
    UnknownBlock(BlockId),
    /// The design already holds the block's maximum number of instances.
    InstanceLimit {
        /// The block.
        block: BlockId,
        /// Instances the chapter allows.
        max: usize,
    },
    /// The target zone does not accept the block.
    ZoneRejects {
        /// The block.
        block: BlockId,
        /// The zone that refuses it.
        zone: ZoneId,
    },
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownZone(zone) => write!(f, "unknown zone `{zone}`"),
            Self::SlotOutOfRange { slot, len } => write!(
                f,
                "position {} is out of range in zone `{}` (length {len})",
                slot.index, slot.zone
            ),
            Self::UnknownBlock(block) => write!(f, "block `{block}` is not in the palette"),
            Self::InstanceLimit { block, max } => {
                write!(f, "block `{block}` can be used at most {max} time(s)")
            }
            Self::ZoneRejects { block, zone } => {
                write!(f, "zone `{zone}` does not accept block `{block}`")
            }
        }
    }
}

impl Error for MoveError {}
