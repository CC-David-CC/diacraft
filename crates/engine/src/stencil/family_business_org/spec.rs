//! How one master of the org chart stencils is written down for the finisher: its family, its kind (`hooks::org`, which a drop and the menu need too), and the fields of its spec the generic
//! build does not act on (the text of M6, the handle of M8).

#![allow(
    dead_code,
    reason = "the positions, the titles and the lines are built to the position group contract, which uses the rest of this vocabulary"
)]

pub(crate) use crate::stencil::hooks::org::{Kind, Look};

/// A text block of shares of the box `w` by `h`, its local pin at `loc` (shares of the block) standing at the shares `x`, `y` of the box (M6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Block {
    pub w: f64,
    pub h: f64,
    pub x: f64,
    pub y: f64,
    pub loc: (f64, f64),
}

/// The finisher's facts of one master.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Org {
    pub identity: (u16, u16),
    pub look: Look,
    pub kind: Kind,
    /// The text size in points (M6).
    pub text_pt: f64,
    /// `HorzAlign` and `VerticalAlign` (M6).
    pub align: (u8, u8),
    /// Left, right, top and bottom margins in points (M6).
    pub margins: [f64; 4],
    pub block: Option<Block>,
    /// The words the master shows on drop (M6), where it shows some.
    pub shows: &'static str,
    /// The control handle's place, in shares of the box (M8), for a master with one.
    pub handle: Option<(f64, f64)>,
}
