//! How a master of the building services, plant and security stencils is written down for the finisher: the fields of its spec that the generic build does not act on (the text
//! block, alignment and margins of M6, the handles of M8, the hidden Shape Data rows of M10, the kinds of its connection points of M7, the flips its menu turns, its duct facts) and
//! the look of a one-dimensional master.

use crate::stencil::{ConnectorLook, FieldText, LineEnd, Route};

/// One control handle (M8): its row, its place (shares of the box; `y` in inches on the master's paper where the spec gives inches), its behaviour codes, whether it glues,
/// and its tip.
#[derive(Clone, Copy, Debug)]
pub(super) struct Handle {
    pub row: &'static str,
    pub x: f64,
    pub y: f64,
    pub y_inches: bool,
    pub xcon: u8,
    pub ycon: u8,
    pub glue: bool,
    pub tip: &'static str,
}

/// A master that sizes itself from its Shape Data or keeps a size of its own in drawing units: the row that sets its width and its height (`None`: the size alone), the
/// size in drawing units it stands for and the least size it keeps, in millimetres.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sized {
    pub width_row: Option<&'static str>,
    pub height_row: Option<&'static str>,
    pub size_mm: (f64, f64),
    pub least_mm: (f64, f64),
    /// The size of the US variant, in inches of drawing units, where the spec records one.
    pub us_in: Option<(f64, f64)>,
}

/// What a master of HVAC Ductwork holds of the duct behaviours.
#[derive(Clone, Copy, Debug)]
pub(super) struct Duct {
    /// The size rows that follow the shape's `Width` or `Height` (the rows the tester read at the dropped size), as `(row, cell)`.
    pub ties: &'static [(&'static str, &'static str)],
    /// Whether it shows its size as a label (its `User.HideTB2Text` says when it is hidden).
    pub label: bool,
    /// Whether a drop or a move of it onto another duct's connection point joins them.
    #[cfg_attr(not(test), allow(dead_code, reason = "the join reads the hooks' own list (`hooks::duct_join`), which a test holds to this field"))]
    pub joins: bool,
}

/// The finisher's facts of one master.
#[derive(Clone, Copy, Debug)]
pub(super) struct Extra {
    pub identity: (u16, u16),
    /// `HorzAlign` and `VerticalAlign` (M6).
    pub align: (u8, u8),
    /// Left, right, top and bottom margins in points (M6).
    pub margins: [f64; 4],
    /// The text block (M6): its pin's place and its width and height, as shares of the box.
    pub block: Option<[f64; 4]>,
    pub handles: &'static [Handle],
    /// The Shape Data rows the shape keeps hidden (M10).
    pub hidden_data: &'static [&'static str],
    /// The `User` cell a menu item turns over to mirror the drawing across, left to right (`FlipX`) and top to bottom (`FlipY`).
    pub flip_x: Option<&'static str>,
    pub flip_y: Option<&'static str>,
    pub sized: Option<Sized>,
    /// The `Type` of each connection point, in order (0 inward, 1 outward, 2 both: M7); empty where every point is inward.
    pub point_types: &'static [u8],
    pub duct: Option<Duct>,
}

/// The look of a one-dimensional master that draws its own figure along its line: no ends, the pattern and weight its spec gives (M13).
pub(super) const fn line_look(pattern: u8, weight_pt: f64) -> ConnectorLook {
    ConnectorLook {
        begin: LineEnd::None,
        end: LineEnd::None,
        pattern,
        guard_pattern: false,
        route: Route::Page,
        weight_pt: Some(weight_pt),
        compound: None,
    }
}

/// The text of a duct that shows its size: its width by its depth, and a diameter sign before the width of a round duct, in millimetres.
pub(super) static DUCT_SIZE: [FieldText; 1] = [FieldText {
    formula: "IF(User.DuctShape=1,\"\u{d8}\"&FORMAT(Prop.DuctWidth,\"<,MM>0\"),FORMAT(Prop.DuctWidth,\"<,MM>0\")&\" x \"&FORMAT(Prop.DuctDepth,\"<,MM>0\"))",
    shown: "600 x 600",
    char_row: 0,
    line_after: false,
}];
