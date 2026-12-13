//! The Blocks listing: its own masters, then the thirteen connectors and lines it shares with Connectors (positions 29 to 41).
//!
//! * Our rule: a shared connector is one master with one identity, Connectors'. What Blocks' own measurements say differently is written on the instance a drop from Blocks
//!   makes and never on the master: the 0.75 pt line, no layer, the US length of the Double tree square, the handle, point, text and menu places of the connectors that have them,
//!   and the fill. The six closed-body figures (Dotted line, Mid-arrow, Mid-arrow dotted, Arced arrow, Dot & arrow, Double arrowhead) drop filled white; the other seven drop with No Fill.
//!   The cells are written by `hooks::blocks`, which a drop reaches with no table.

use crate::stencil::hooks::blocks::{SHARED_WITH_BLOCKS, TREE_METRIC_MM, TREE_US_IN, blocks_copy};
use crate::stencil::meta::{Size, Sizes};
use crate::stencil::{Context, Member};

/// What differs in Blocks for a shared connector: no layer, and the instance's own cells.
const SHARED: Context = Context { layers: Some(&[]), instance: Some(blocks_copy), ..Context::NONE };

static COPY: Context = SHARED;

/// The Double tree square also has a US length of its own.
static TREE_SQUARE: Context = Context {
    sizes: Some(Sizes::Observed {
        us: Some(Size { width: TREE_US_IN, height: 0.0 }),
        metric: Some(Size { width: TREE_METRIC_MM / 25.4, height: 0.0 }),
    }),
    ..SHARED
};

/// A shared connector as Blocks lists it.
const fn shared(at: usize) -> Member {
    Member::with(SHARED_WITH_BLOCKS[at], &COPY)
}

/// Blocks' listing in the order of its spec.
pub(in crate::stencil) static MEMBERS: [Member; 41] = [
    Member::of("blocks.box"),
    Member::of("blocks.circle"),
    Member::of("blocks.diamond"),
    Member::of("blocks.layered-box"),
    Member::of("blocks.3d-box"),
    Member::of("blocks.3d-circle"),
    Member::of("blocks.button"),
    Member::of("blocks.auto-height-box"),
    Member::of("blocks.auto-size-box"),
    Member::of("blocks.arrow-box"),
    Member::of("blocks.double-arrow-box"),
    Member::of("blocks.quad-arrow-box"),
    Member::of("blocks.1d-single"),
    Member::of("blocks.1d-double"),
    Member::of("blocks.1d-single-open"),
    Member::of("blocks.2d-single"),
    Member::of("blocks.2d-double"),
    Member::of("blocks.2d-single-open"),
    Member::of("blocks.curved-arrow"),
    Member::of("blocks.open-closed-bar"),
    Member::of("blocks.concentric-layer-1"),
    Member::of("blocks.concentric-layer-2"),
    Member::of("blocks.concentric-layer-3"),
    Member::of("blocks.concentric-center"),
    Member::of("blocks.partial-layer-1"),
    Member::of("blocks.partial-layer-2"),
    Member::of("blocks.partial-layer-3"),
    Member::of("blocks.partial-layer-4"),
    Member::with(SHARED_WITH_BLOCKS[0], &TREE_SQUARE),
    shared(1),
    shared(2),
    shared(3),
    shared(4),
    shared(5),
    shared(6),
    shared(7),
    shared(8),
    shared(9),
    shared(10),
    shared(11),
    shared(12),
];
