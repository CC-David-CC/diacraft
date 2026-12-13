//! What the General family registers of its 163 masters, a transcription of `/`: the display names of the masters it adds, what the catalogue knows
//! of each master by its identity (sizes by units, menu rows, the count of connection points and what nobody knows), its search words and the Shape Data of the perspective solids.

use crate::draw::actions::{Behaviour, Bound, Dialog, Literal, Local};
use crate::stencil::dress::{Dress, FieldDef, FieldKind, More};
use crate::stencil::{ActionRow, Catalog, Outline, Points, Size, Sizes, mm};

/// The placeholder outline of a figure: the family's finisher writes the geometry.
pub(in crate::stencil) const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

static DEPTH_10_DATA: [FieldDef; 1] =
    [FieldDef { row: "Depth", label: "Depth", kind: FieldKind::FixedList("10%;20%;30%;40%;50%;60%;70%;80%;90%;100%"), value: "10%", prompt: "" }];
static DEPTH_10_DRESS: Dress = Dress { obj_type: Some(1), data: &DEPTH_10_DATA, ..Dress::NONE };
/// A solid of the perspective stencil: a shape people join, with its depth as Shape Data (10% on drop).
pub(in crate::stencil) static DEPTH_10: More = More { dress: Some(&DEPTH_10_DRESS), ..More::NONE };

static DEPTH_20_DATA: [FieldDef; 1] =
    [FieldDef { row: "Depth", label: "Depth", kind: FieldKind::FixedList("10%;20%;30%;40%;50%;60%;70%;80%;90%;100%"), value: "20%", prompt: "" }];
static DEPTH_20_DRESS: Dress = Dress { obj_type: Some(1), data: &DEPTH_20_DATA, ..Dress::NONE };
/// A solid of the perspective stencil: a shape people join, with its depth as Shape Data (20% on drop).
pub(in crate::stencil) static DEPTH_20: More = More { dress: Some(&DEPTH_20_DRESS), ..More::NONE };

/// The display names of the 145 masters the family adds.
pub(in crate::stencil) static MASTER_NAMES: [(&str, &str); 145] = [
    ("semi_circle", "Semi Circle"),
    ("semi_ellipse", "Semi Ellipse"),
    ("pointed_oval", "Pointed Oval"),
    ("drop", "Drop"),
    ("donut", "Donut"),
    ("center_drag_circle", "Center Drag Circle"),
    ("rotated_triangle", "Rotated Triangle"),
    ("heptagon", "Heptagon"),
    ("decagon", "Decagon"),
    ("star_4", "4-Point Star"),
    ("star_7", "7-Point Star"),
    ("star_16", "16-Point Star"),
    ("star_24", "24-Point Star"),
    ("star_32", "32-Point Star"),
    ("rounded_rectangle", "Rounded Rectangle"),
    ("round_corner_rectangle", "Round Corner Rectangle"),
    ("single_round_corner_rectangle", "Single Round Corner Rectangle"),
    ("round_same_side_corner_rectangle", "Round Same Side Corner Rectangle"),
    ("round_diagonal_corner_rectangle", "Round Diagonal Corner Rectangle"),
    ("snip_corner_rectangle", "Snip Corner Rectangle"),
    ("single_snip_corner_rectangle", "Single Snip Corner Rectangle"),
    ("snip_same_side_corner_rectangle", "Snip Same Side Corner Rectangle"),
    ("snip_diagonal_corner_rectangle", "Snip Diagonal Corner Rectangle"),
    ("snip_and_round_single_corner_rectangle", "Snip and Round Single Corner Rectangle"),
    ("snip_and_round_corner_rectangle", "Snip and Round Corner Rectangle"),
    ("cube", "Cube"),
    ("can", "Can"),
    ("cone", "Cone"),
    ("inverted_cone", "Inverted Cone"),
    ("pyramid", "Pyramid"),
    ("funnel", "Funnel"),
    ("frame", "Frame"),
    ("frame_corner", "Frame Corner"),
    ("l_shape", "L Shape"),
    ("diagonal_stripe", "Diagonal Stripe"),
    ("plaque", "Plaque"),
    ("chevron", "Chevron"),
    ("gear", "Gear"),
    ("no_symbol", "No Symbol"),
    ("left_parenthesis", "Left Parenthesis"),
    ("right_parenthesis", "Right Parenthesis"),
    ("left_brace", "Left Brace"),
    ("right_brace", "Right Brace"),
    ("decorative.folded-corner", "Folded Corner"),
    ("decorative.smiling-face", "Smiling Face"),
    ("decorative.neutral-face", "Neutral Face"),
    ("decorative.frowning-face", "Frowning Face"),
    ("decorative.sun", "Sun"),
    ("decorative.moon", "Moon"),
    ("decorative.cloud", "Cloud"),
    ("decorative.down-ribbon", "Down Ribbon"),
    ("decorative.curved-up-ribbon", "Curved Up Ribbon"),
    ("decorative.curved-down-ribbon", "Curved Down Ribbon"),
    ("decorative.vertical-scroll", "Vertical Scroll"),
    ("decorative.horizontal-scroll", "Horizontal Scroll"),
    ("decorative.wave", "Wave"),
    ("decorative.double-wave", "Double Wave"),
    ("blocks.box", "Box"),
    ("blocks.circle", "Circle"),
    ("blocks.diamond", "Diamond"),
    ("blocks.layered-box", "Layered Box"),
    ("blocks.3d-box", "3-D box"),
    ("blocks.3d-circle", "3-D Circle"),
    ("blocks.button", "Button"),
    ("blocks.auto-height-box", "Auto-height box"),
    ("blocks.auto-size-box", "Auto-size box"),
    ("blocks.arrow-box", "Arrow box"),
    ("blocks.double-arrow-box", "Double Arrow Box"),
    ("blocks.quad-arrow-box", "Quad Arrow Box"),
    ("blocks.1d-single", "1-D single"),
    ("blocks.1d-double", "1-D double"),
    ("blocks.1d-single-open", "1-D single, open"),
    ("blocks.2d-single", "2-D single"),
    ("blocks.2d-double", "2-D double"),
    ("blocks.2d-single-open", "2-D single, open"),
    ("blocks.curved-arrow", "Curved arrow"),
    ("blocks.open-closed-bar", "Open/closed bar"),
    ("blocks.concentric-layer-1", "Concentric layer 1"),
    ("blocks.concentric-layer-2", "Concentric layer 2"),
    ("blocks.concentric-layer-3", "Concentric layer 3"),
    ("blocks.concentric-center", "Concentric center"),
    ("blocks.partial-layer-1", "Partial layer 1"),
    ("blocks.partial-layer-2", "Partial layer 2"),
    ("blocks.partial-layer-3", "Partial layer 3"),
    ("blocks.partial-layer-4", "Partial layer 4"),
    ("blocks-raised.square-block", "Square block"),
    ("blocks-raised.circle", "Circle"),
    ("blocks-raised.frame", "Frame"),
    ("blocks-raised.horizontal-bar", "Horizontal bar"),
    ("blocks-raised.vertical-bar", "Vertical bar"),
    ("blocks-raised.left-arrow", "Left arrow"),
    ("blocks-raised.right-arrow", "Right arrow"),
    ("blocks-raised.up-arrow", "Up arrow"),
    ("blocks-raised.down-arrow", "Down arrow"),
    ("blocks-raised.left-right-arrow", "Left / right arrow"),
    ("blocks-raised.up-down-arrow", "Up / down arrow"),
    ("blocks-raised.left-arrow-open", "Left arrow, open"),
    ("blocks-raised.right-arrow-open", "Right arrow, open"),
    ("blocks-raised.up-arrow-open", "Up arrow, open"),
    ("blocks-raised.down-arrow-open", "Down arrow, open"),
    ("blocks-raised.elbow-1", "Elbow 1"),
    ("blocks-raised.elbow-2", "Elbow 2"),
    ("blocks-raised.elbow-3", "Elbow 3"),
    ("blocks-raised.elbow-4", "Elbow 4"),
    ("blocks-perspective.block", "Block"),
    ("blocks-perspective.shallow-block", "Shallow block"),
    ("blocks-perspective.circle", "Circle"),
    ("blocks-perspective.hole", "Hole"),
    ("blocks-perspective.arrow-left", "Arrow, left"),
    ("blocks-perspective.arrow-right", "Arrow, right"),
    ("blocks-perspective.arrow-up", "Arrow, up"),
    ("blocks-perspective.arrow-down", "Arrow, down"),
    ("blocks-perspective.left-right-arrow", "Left / right arrow"),
    ("blocks-perspective.up-down-arrow", "Up / down arrow"),
    ("blocks-perspective.1d-left-right-arrow", "1-D Left / right arrow"),
    ("blocks-perspective.1d-up-down-arrow", "1-D Up / down arrow"),
    ("blocks-perspective.elbow-1", "Elbow 1"),
    ("blocks-perspective.elbow-2", "Elbow 2"),
    ("blocks-perspective.elbow-3", "Elbow 3"),
    ("blocks-perspective.elbow-4", "Elbow 4"),
    ("blocks-perspective.wireframe-block-1", "Wireframe block 1"),
    ("blocks-perspective.wireframe-block-2", "Wireframe block 2"),
    ("blocks-perspective.vanishing-point", "Vanishing point"),
    ("graph-math.venn-diagram-shape", "Venn Diagram Shape"),
    ("graph-math.pie-slice", "Pie Slice"),
    ("graph-math.pie-arc", "Pie Arc"),
    ("graph-math.multi-line", "Multi-Line"),
    ("graph-math.plus", "Plus"),
    ("graph-math.minus", "Minus"),
    ("graph-math.multiplication-sign", "Multiplication Sign"),
    ("graph-math.division-sign", "Division Sign"),
    ("graph-math.equals-sign", "Equals Sign"),
    ("graph-math.not-equals", "Not Equals"),
    ("venn.venn-diagram-shape", "Venn Diagram Shape"),
    ("venn.square-venn-diagram", "Square Venn diagram"),
    ("venn.2-sets-venn-diagram", "2-sets Venn diagram"),
    ("venn.2-sets-venn-with-caption", "2-sets Venn diagram with captions"),
    ("venn.2-sets-square-venn-diagram", "2-sets Square Venn diagram"),
    ("venn.3-sets-venn-diagram", "3-sets Venn diagram"),
    ("venn.3-sets-venn-with-caption", "3-sets Venn diagram with captions"),
    ("venn.union-of-2-sets", "Union of 2 sets"),
    ("venn.intersection-of-2-sets", "Intersection of 2 sets"),
    ("venn.difference-of-2-sets", "Difference of 2 sets"),
    ("venn.complement-of-2-sets", "Complement of 2 sets"),
    ("venn.onion-diagram", "Onion Diagram"),
];

const RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    points: Points::Observed(5),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const SQUARE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.5 }, metric: mm(40.0, 40.0) },
    points: Points::Observed(4),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const ELLIPSE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 2.25, height: 1.5 }, metric: mm(60.0, 40.0) },
    points: Points::Observed(5),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const CIRCLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.5 }, metric: mm(40.0, 40.0) },
    points: Points::Observed(9),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const SEMI_CIRCLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(38.1, 19.05)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const SEMI_ELLIPSE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.8, 12.7)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const POINTED_OVAL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(21.21, 45.21)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DROP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.83, 31.75)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const DONUT: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 1.25 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(8),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const CENTER_DRAG_CIRCLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.75, height: 0.0 }, metric: mm(19.0, 0.0) },
    points: Points::Observed(9),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const TRIANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.3 }, metric: mm(40.0, 40.0) },
    points: Points::Observed(4),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const RIGHT_TRIANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    points: Points::Observed(4),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const ROTATED_TRIANGLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DIAMOND: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    points: Points::Observed(4),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const PARALLELOGRAM: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    points: Points::Observed(4),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const TRAPEZOID: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    points: Points::Observed(4),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const PENTAGON: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    points: Points::Observed(6),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const HEXAGON: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.5 }, metric: mm(40.0, 40.0) },
    points: Points::Observed(7),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const HEPTAGON: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.5 }, metric: mm(40.0, 40.0) },
    points: Points::Observed(8),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const OCTAGON: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.5 }, metric: mm(40.0, 40.0) },
    points: Points::Observed(9),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const DECAGON: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(10),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const STAR_4: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 1.25 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(8),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const DECORATIVE_STAR_5: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 1.25 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(10),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const DECORATIVE_STAR_6: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(12),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const STAR_7: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(14),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const STAR_16: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 1.25 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(32),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const STAR_24: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(48),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const STAR_32: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(64),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const ROUNDED_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    actions: &[
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToSnip", "Top Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("TopRightToSnip", "Top Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("BottomLeftToSnip", "Bottom Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("UnLockCornersHorizontally", "UnLock Corners Horizontally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("UnLockCornersVertically", "UnLock Corners Vertically")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("LockCornersDiagonally", "Lock Corners Diagonally").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const ROUND_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    actions: &[
        ActionRow::new("LockCornersHorizontally", "Lock Corners Horizontally").does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("LockCornersDiagonally", "Lock Corners Diagonally").does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToSnip", "Top Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("TopRightToSnip", "Top Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("BottomLeftToSnip", "Bottom Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SINGLE_ROUND_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 30.0)) },
    actions: &[
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToSnip", "Top Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("TopRightToSnip", "Top Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("BottomLeftToRounded", "Bottom Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("LockCornersHorizontally", "Lock Corners Horizontally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("LockCornersDiagonally", "Lock Corners Diagonally").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const ROUND_SAME_SIDE_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    actions: &[
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToSnip", "Top Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("TopRightToSnip", "Top Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("BottomLeftToRounded", "Bottom Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("UnLockCornersHorizontally", "UnLock Corners Horizontally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("LockCornersDiagonally", "Lock Corners Diagonally").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const ROUND_DIAGONAL_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    actions: &[
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToSnip", "Top Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("TopRightToRounded", "Top Right To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomLeftToRounded", "Bottom Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("LockCornersHorizontally", "Lock Corners Horizontally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("UnLockCornersDiagonally", "UnLock Corners Diagonally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SNIP_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 30.0)) },
    actions: &[
        ActionRow::new("LockCornersHorizontally", "Lock Corners Horizontally").does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("LockCornersDiagonally", "Lock Corners Diagonally").does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToRounded", "Top Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("TopRightToRounded", "Top Right To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomLeftToRounded", "Bottom Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomRightToRounded", "Bottom Right To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SINGLE_SNIP_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 30.0)) },
    actions: &[
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToSnip", "Top Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("TopRightToRounded", "Top Right To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomLeftToRounded", "Bottom Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("LockCornersHorizontally", "Lock Corners Horizontally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("LockCornersDiagonally", "Lock Corners Diagonally").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SNIP_SAME_SIDE_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    actions: &[
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToRounded", "Top Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("TopRightToRounded", "Top Right To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomLeftToRounded", "Bottom Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("UnLockCornersHorizontally", "UnLock Corners Horizontally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("LockCornersDiagonally", "Lock Corners Diagonally").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SNIP_DIAGONAL_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 30.0)) },
    actions: &[
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToSnip", "Top Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("TopRightToRounded", "Top Right To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomLeftToRounded", "Bottom Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("LockCornersHorizontally", "Lock Corners Horizontally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("UnLockCornersDiagonally", "UnLock Corners Diagonally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SNIP_AND_ROUND_SINGLE_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    actions: &[
        ActionRow::new("CornerType", "Corner Type").hidden(),
        ActionRow::new("TopLeftToSnip", "Top Left To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("TopRightToRounded", "Top Right To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomLeftToRounded", "Bottom Left To Rounded")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("LockCornersHorizontally", "Lock Corners Horizontally")
            .hidden()
            .does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("LockCornersDiagonally", "Lock Corners Diagonally").hidden().does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SNIP_AND_ROUND_CORNER_RECTANGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    actions: &[
        ActionRow::new("CornerType", "Corner Type"),
        ActionRow::new("TopLeftToSnip", "Top Left To Snip")
            .does(Behaviour::Choose { cell: Local::User("CTypeTopLeftSnip"), value: Literal::Bool(true) }),
        ActionRow::new("TopRightToRounded", "Top Right To Rounded")
            .does(Behaviour::Choose { cell: Local::User("CTypeTopRightSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomLeftToRounded", "Bottom Left To Rounded")
            .does(Behaviour::Choose { cell: Local::User("CTypeBotLeftSnip"), value: Literal::Bool(false) }),
        ActionRow::new("BottomRightToSnip", "Bottom Right To Snip")
            .does(Behaviour::Choose { cell: Local::User("CTypeBotRightSnip"), value: Literal::Bool(true) }),
        ActionRow::new("LockCornersHorizontally", "Lock Corners Horizontally").does(Behaviour::Toggle { cell: Local::User("CornerLockHoriz") }),
        ActionRow::new("LockCornersVertically", "Lock Corners Vertically").does(Behaviour::Toggle { cell: Local::User("CornerLockVert") }),
        ActionRow::new("LockCornersDiagonally", "Lock Corners Diagonally").does(Behaviour::Toggle { cell: Local::User("CornerLockDiag") }),
    ],
    points: Points::Observed(8),
    unknown: &[
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const CUBE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    points: Points::Observed(6),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const CAN: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 1.25 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(5),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const CONE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(22.72, 37.87)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const INVERTED_CONE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.4, 35.63)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PYRAMID: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(34.54, 32.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FUNNEL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(38.1, 37.59)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FRAME: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    points: Points::Observed(4),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const FRAME_CORNER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(6),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const L_SHAPE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(6),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DIAGONAL_STRIPE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 1.25 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(4),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const PLAQUE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_CROSS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    actions: &[ActionRow::new("ScaleBarsIndependently", "Scale Bars Independently").does(Behaviour::Toggle { cell: Local::User("LockBars") })],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const CHEVRON: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 1.25 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(4),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GEAR: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.5 }, metric: mm(38.1, 38.1) },
    points: Points::Observed(8),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const NO_SYMBOL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const LEFT_PARENTHESIS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 40.0)) },
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const RIGHT_PARENTHESIS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 40.0)) },
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const LEFT_BRACE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.4, height: 1.5 }, metric: mm(10.0, 40.0) },
    points: Points::Observed(3),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const RIGHT_BRACE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.4, height: 1.5 }, metric: mm(10.0, 40.0) },
    points: Points::Observed(3),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const DECORATIVE_FOLDED_CORNER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_SMILING_FACE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_NEUTRAL_FACE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_FROWNING_FACE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_HEART: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(8),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const DECORATIVE_LIGHTNING_BOLT: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 1.25 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(11),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const DECORATIVE_SUN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_MOON: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_CLOUD: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.3531, height: 0.7874 }, metric: mm(40.0, 30.0) },
    points: Points::Observed(11),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const DECORATIVE_RIBBON: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(75.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_DOWN_RIBBON: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(75.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_CURVED_UP_RIBBON: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(75.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_CURVED_DOWN_RIBBON: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(75.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_VERTICAL_SCROLL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_HORIZONTAL_SCROLL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_WAVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(75.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const DECORATIVE_DOUBLE_WAVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(75.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_BOX: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 30.0) },
    points: Points::Observed(6),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_CIRCLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.5 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(5),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_DIAMOND: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(5),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_LAYERED_BOX: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(44.27, 29.15)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_3D_BOX: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 30.0)) },
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_3D_CIRCLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(29.15, 29.15)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_BUTTON: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 0.75 }, metric: mm(40.0, 20.0) },
    points: Points::Observed(4),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_AUTO_HEIGHT_BOX: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    points: Points::Observed(5),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_AUTO_SIZE_BOX: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(32.0, 14.0)) },
    points: Points::Observed(5),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_ARROW_BOX: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_DOUBLE_ARROW_BOX: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    points: Points::Observed(6),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_QUAD_ARROW_BOX: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_1D_SINGLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 0.0 }, metric: mm(30.0, 0.0) },
    actions: &[ActionRow::new("OpenTail", "Open Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(true) })],
    points: Points::Observed(0),
    unknown: &["what its shortcut-menu items do (DiaCraft's reading of their labels is ours)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_1D_DOUBLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 0.0)) },
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_1D_SINGLE_OPEN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 0.0)) },
    actions: &[ActionRow::new("CloseTail", "Close Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(false) })],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_2D_SINGLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[ActionRow::new("OpenTail", "Open Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(true) })],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_2D_DOUBLE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 0.5 }, metric: mm(30.0, 20.0) },
    points: Points::Observed(0),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_2D_SINGLE_OPEN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[ActionRow::new("CloseTail", "Close Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(false) })],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_CURVED_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.0, 20.0)) },
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_OPEN_CLOSED_BAR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 10.0)) },
    actions: &[
        ActionRow::new("OpenLeftEndOnly", "Open Left End Only").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(1.0) }),
        ActionRow::new("OpenRightEndOnly", "Open Right End Only")
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(2.0) }),
        ActionRow::new("OpenBothEnds", "Open Both Ends").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(0.0) }),
        ActionRow::new("CloseBothEnds", "Close Both Ends")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(3.0) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_CONCENTRIC_LAYER_1: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 2.0, height: 2.0 }, metric: mm(80.0, 80.0) },
    points: Points::Observed(9),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_CONCENTRIC_LAYER_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(60.0, 60.0)) },
    points: Points::Observed(9),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_CONCENTRIC_LAYER_3: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 1.0 }, metric: mm(40.0, 40.0) },
    points: Points::Observed(9),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_CONCENTRIC_CENTER: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.5, height: 0.5 }, metric: mm(20.0, 20.0) },
    points: Points::Observed(5),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_PARTIAL_LAYER_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 0.0)) },
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PARTIAL_LAYER_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 0.0)) },
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PARTIAL_LAYER_3: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PARTIAL_LAYER_4: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_SQUARE_BLOCK: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 1.0 }, metric: mm(25.0, 25.0) },
    actions: &[
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &["what its shortcut-menu items do (DiaCraft's reading of their labels is ours)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const BLOCKS_RAISED_CIRCLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    actions: &[
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_FRAME: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    actions: &[
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_HORIZONTAL_BAR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 10.0)) },
    actions: &[
        ActionRow::new("OpenLeftEndOnly", "Open Left End Only").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(1.0) }),
        ActionRow::new("OpenRightEndOnly", "Open Right End Only")
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(2.0) }),
        ActionRow::new("OpenBothEnds", "Open Both Ends").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(0.0) }),
        ActionRow::new("CloseBothEnds", "Close Both Ends")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(3.0) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_VERTICAL_BAR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 10.0)) },
    actions: &[
        ActionRow::new("OpenTopEndOnly", "Open Top End Only").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(1.0) }),
        ActionRow::new("OpenBottomEndOnly", "Open Bottom End Only")
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(2.0) }),
        ActionRow::new("OpenBothEnds", "Open Both Ends").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(0.0) }),
        ActionRow::new("CloseBothEnds", "Close Both Ends")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(3.0) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_LEFT_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("OpenTail", "Open Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(true) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_RIGHT_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("OpenTail", "Open Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(true) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_UP_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("OpenTail", "Open Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(true) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_DOWN_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("OpenTail", "Open Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(true) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_LEFT_RIGHT_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_UP_DOWN_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_LEFT_ARROW_OPEN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("CloseTail", "Close Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(false) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_RIGHT_ARROW_OPEN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("CloseTail", "Close Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(false) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_UP_ARROW_OPEN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("CloseTail", "Close Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(false) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_DOWN_ARROW_OPEN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("CloseTail", "Close Tail").does(Behaviour::Choose { cell: Local::User("OpenTail"), value: Literal::Bool(false) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_ELBOW_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    actions: &[
        ActionRow::new("OpenBottomEnd", "Open Bottom End").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(1.0) }),
        ActionRow::new("OpenRightEnd", "Open Right End").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(2.0) }),
        ActionRow::new("OpenBothEnds", "Open Both Ends").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(0.0) }),
        ActionRow::new("CloseBothEnds", "Close Both Ends")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(3.0) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_ELBOW_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    actions: &[
        ActionRow::new("OpenLeftEnd", "Open Left End").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(1.0) }),
        ActionRow::new("OpenBottomEnd", "Open Bottom End").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(2.0) }),
        ActionRow::new("OpenBothEnds", "Open Both Ends").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(0.0) }),
        ActionRow::new("CloseBothEnds", "Close Both Ends")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(3.0) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_ELBOW_3: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    actions: &[
        ActionRow::new("OpenTopEnd", "Open Top End").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(1.0) }),
        ActionRow::new("OpenRightEnd", "Open Right End").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(2.0) }),
        ActionRow::new("OpenBothEnds", "Open Both Ends").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(0.0) }),
        ActionRow::new("CloseBothEnds", "Close Both Ends")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(3.0) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_RAISED_ELBOW_4: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    actions: &[
        ActionRow::new("OpenTopEnd", "Open Top End").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(1.0) }),
        ActionRow::new("OpenLeftEnd", "Open Left End").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(2.0) }),
        ActionRow::new("OpenBothEnds", "Open Both Ends").does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(0.0) }),
        ActionRow::new("CloseBothEnds", "Close Both Ends")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("OpenEnd"), value: Literal::Number(3.0) }),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_BLOCK: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.0 }, metric: mm(40.0, 25.0) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(5),
    unknown: &[
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_SHALLOW_BLOCK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_10_DATA,
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_CIRCLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_HOLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_ARROW_LEFT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_ARROW_RIGHT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_ARROW_UP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_ARROW_DOWN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_LEFT_RIGHT_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_UP_DOWN_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_1D_LEFT_RIGHT_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 0.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_1D_UP_DOWN_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 0.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_ELBOW_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_ELBOW_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_ELBOW_3: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_ELBOW_4: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    actions: &[
        ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"]))),
        ActionRow::new("AutomaticShadow", "Automatic Shadow")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(true) }),
        ActionRow::new("ManualShadow", "Manual Shadow").does(Behaviour::Choose { cell: Local::User("AutoShadow"), value: Literal::Bool(false) }),
    ],
    data: &DEPTH_20_DATA,
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_WIREFRAME_BLOCK_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    actions: &[ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"])))],
    data: &DEPTH_20_DATA,
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_WIREFRAME_BLOCK_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    actions: &[ActionRow::new("SetDepth", "Set Depth...").does(Behaviour::Open(Dialog::ShapeData(&["Depth"])))],
    data: &DEPTH_20_DATA,
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const BLOCKS_PERSPECTIVE_VANISHING_POINT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(0.0, 0.0)) },
    actions: &[ActionRow::new("AllowDeletion", "Allow Deletion").does(Behaviour::Choose { cell: Local::User("Locked"), value: Literal::Bool(false) })],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GRAPH_MATH_VENN_DIAGRAM_SHAPE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(8),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GRAPH_MATH_PIE_SLICE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GRAPH_MATH_PIE_ARC: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 1.25 }, metric: mm(30.0, 30.0) },
    points: Points::Observed(4),
    unknown: &["what dragging its control handles does beyond what is read", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GRAPH_MATH_MULTI_LINE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.118, height: 0.0 }, metric: mm(36.77, 0.0) },
    actions: &[
        ActionRow::new("AddPoint", "Add Point").does(Behaviour::Step {
            cell: Local::User("VertexCount"),
            by: 1,
            low: 3,
            high: Bound::Fixed(10),
            wrap: false,
        }),
        ActionRow::new("RemovePoint", "Remove Point").does(Behaviour::Step {
            cell: Local::User("VertexCount"),
            by: -1,
            low: 3,
            high: Bound::Fixed(10),
            wrap: false,
        }),
        ActionRow::new("ChangetoCurve", "Change to Curve"),
        ActionRow::new("Changeto2DLine", "Change to 2D Line").does(Behaviour::Choose { cell: Local::User("DrawType"), value: Literal::Number(2.0) }),
        ActionRow::new("Changeto2DArrow", "Change to 2D Arrow")
            .does(Behaviour::Choose { cell: Local::User("DrawType"), value: Literal::Number(3.0) }),
        ActionRow::new("ChangetoStraight", "Change to Straight").hidden(),
        ActionRow::new("Changeto1DLine", "Change to 1D Line")
            .hidden()
            .does(Behaviour::Choose { cell: Local::User("DrawType"), value: Literal::Number(1.0) }),
    ],
    points: Points::Observed(10),
    unknown: &[
        "what dragging its control handles does beyond what is read",
        "what its shortcut-menu items do (DiaCraft's reading of their labels is ours)",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GRAPH_MATH_PLUS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GRAPH_MATH_MINUS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GRAPH_MATH_MULTIPLICATION_SIGN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GRAPH_MATH_DIVISION_SIGN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GRAPH_MATH_EQUALS_SIGN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(6),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GRAPH_MATH_NOT_EQUALS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(6),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_VENN_DIAGRAM_SHAPE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(63.5, 63.5)) },
    points: Points::Observed(8),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_SQUARE_VENN_DIAGRAM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(84.0, 84.0)) },
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_2_SETS_VENN_DIAGRAM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(100.0, 65.0)) },
    points: Points::Observed(10),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_2_SETS_VENN_WITH_CAPTION: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(100.0, 65.0)) },
    points: Points::Observed(10),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_2_SETS_SQUARE_VENN_DIAGRAM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(125.0, 85.0)) },
    points: Points::Observed(6),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_3_SETS_VENN_DIAGRAM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(114.0, 114.0)) },
    points: Points::Observed(6),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_3_SETS_VENN_WITH_CAPTION: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(114.0, 114.0)) },
    points: Points::Observed(6),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_UNION_OF_2_SETS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(100.0, 65.0)) },
    points: Points::Observed(10),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_INTERSECTION_OF_2_SETS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(100.0, 65.0)) },
    points: Points::Observed(10),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_DIFFERENCE_OF_2_SETS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(100.0, 65.0)) },
    points: Points::Observed(10),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VENN_COMPLEMENT_OF_2_SETS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(100.0, 65.0)) },
    points: Points::Observed(10),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does beyond what is read",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VENN_ONION_DIAGRAM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(100.0, 100.0)) },
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};

/// What the catalogue knows of each master the family draws, by identity: 163 masters.
/// What the catalogue knows of the masters of Basic Shapes (series 1, and the moved stars and cross of series 4).
#[cfg(not(feature = "stencil-tables"))]
pub(in crate::stencil) static CATALOG: [((u16, u16), &Catalog); 58] = [
    ((1, 1), &RECTANGLE),
    ((1, 2), &SQUARE),
    ((1, 3), &ELLIPSE),
    ((1, 4), &CIRCLE),
    ((1, 13), &SEMI_CIRCLE),
    ((1, 14), &SEMI_ELLIPSE),
    ((1, 15), &POINTED_OVAL),
    ((1, 16), &DROP),
    ((1, 17), &DONUT),
    ((1, 18), &CENTER_DRAG_CIRCLE),
    ((1, 5), &TRIANGLE),
    ((1, 6), &RIGHT_TRIANGLE),
    ((1, 19), &ROTATED_TRIANGLE),
    ((1, 7), &DIAMOND),
    ((1, 11), &PARALLELOGRAM),
    ((1, 12), &TRAPEZOID),
    ((1, 56), &PENTAGON),
    ((1, 9), &HEXAGON),
    ((1, 20), &HEPTAGON),
    ((1, 10), &OCTAGON),
    ((1, 21), &DECAGON),
    ((1, 22), &STAR_4),
    ((4, 1), &DECORATIVE_STAR_5),
    ((4, 24), &DECORATIVE_STAR_6),
    ((1, 23), &STAR_7),
    ((1, 24), &STAR_16),
    ((1, 25), &STAR_24),
    ((1, 26), &STAR_32),
    ((1, 27), &ROUNDED_RECTANGLE),
    ((1, 28), &ROUND_CORNER_RECTANGLE),
    ((1, 29), &SINGLE_ROUND_CORNER_RECTANGLE),
    ((1, 30), &ROUND_SAME_SIDE_CORNER_RECTANGLE),
    ((1, 31), &ROUND_DIAGONAL_CORNER_RECTANGLE),
    ((1, 32), &SNIP_CORNER_RECTANGLE),
    ((1, 33), &SINGLE_SNIP_CORNER_RECTANGLE),
    ((1, 34), &SNIP_SAME_SIDE_CORNER_RECTANGLE),
    ((1, 35), &SNIP_DIAGONAL_CORNER_RECTANGLE),
    ((1, 36), &SNIP_AND_ROUND_SINGLE_CORNER_RECTANGLE),
    ((1, 37), &SNIP_AND_ROUND_CORNER_RECTANGLE),
    ((1, 38), &CUBE),
    ((1, 39), &CAN),
    ((1, 40), &CONE),
    ((1, 41), &INVERTED_CONE),
    ((1, 42), &PYRAMID),
    ((1, 43), &FUNNEL),
    ((1, 44), &FRAME),
    ((1, 45), &FRAME_CORNER),
    ((1, 46), &L_SHAPE),
    ((1, 47), &DIAGONAL_STRIPE),
    ((1, 48), &PLAQUE),
    ((4, 26), &DECORATIVE_CROSS),
    ((1, 49), &CHEVRON),
    ((1, 50), &GEAR),
    ((1, 51), &NO_SYMBOL),
    ((1, 52), &LEFT_PARENTHESIS),
    ((1, 53), &RIGHT_PARENTHESIS),
    ((1, 54), &LEFT_BRACE),
    ((1, 55), &RIGHT_BRACE),
];

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) static CATALOG: [((u16, u16), &Catalog); 163] = [
    ((1, 1), &RECTANGLE),
    ((1, 2), &SQUARE),
    ((1, 3), &ELLIPSE),
    ((1, 4), &CIRCLE),
    ((1, 13), &SEMI_CIRCLE),
    ((1, 14), &SEMI_ELLIPSE),
    ((1, 15), &POINTED_OVAL),
    ((1, 16), &DROP),
    ((1, 17), &DONUT),
    ((1, 18), &CENTER_DRAG_CIRCLE),
    ((1, 5), &TRIANGLE),
    ((1, 6), &RIGHT_TRIANGLE),
    ((1, 19), &ROTATED_TRIANGLE),
    ((1, 7), &DIAMOND),
    ((1, 11), &PARALLELOGRAM),
    ((1, 12), &TRAPEZOID),
    ((1, 56), &PENTAGON),
    ((1, 9), &HEXAGON),
    ((1, 20), &HEPTAGON),
    ((1, 10), &OCTAGON),
    ((1, 21), &DECAGON),
    ((1, 22), &STAR_4),
    ((4, 1), &DECORATIVE_STAR_5),
    ((4, 24), &DECORATIVE_STAR_6),
    ((1, 23), &STAR_7),
    ((1, 24), &STAR_16),
    ((1, 25), &STAR_24),
    ((1, 26), &STAR_32),
    ((1, 27), &ROUNDED_RECTANGLE),
    ((1, 28), &ROUND_CORNER_RECTANGLE),
    ((1, 29), &SINGLE_ROUND_CORNER_RECTANGLE),
    ((1, 30), &ROUND_SAME_SIDE_CORNER_RECTANGLE),
    ((1, 31), &ROUND_DIAGONAL_CORNER_RECTANGLE),
    ((1, 32), &SNIP_CORNER_RECTANGLE),
    ((1, 33), &SINGLE_SNIP_CORNER_RECTANGLE),
    ((1, 34), &SNIP_SAME_SIDE_CORNER_RECTANGLE),
    ((1, 35), &SNIP_DIAGONAL_CORNER_RECTANGLE),
    ((1, 36), &SNIP_AND_ROUND_SINGLE_CORNER_RECTANGLE),
    ((1, 37), &SNIP_AND_ROUND_CORNER_RECTANGLE),
    ((1, 38), &CUBE),
    ((1, 39), &CAN),
    ((1, 40), &CONE),
    ((1, 41), &INVERTED_CONE),
    ((1, 42), &PYRAMID),
    ((1, 43), &FUNNEL),
    ((1, 44), &FRAME),
    ((1, 45), &FRAME_CORNER),
    ((1, 46), &L_SHAPE),
    ((1, 47), &DIAGONAL_STRIPE),
    ((1, 48), &PLAQUE),
    ((4, 26), &DECORATIVE_CROSS),
    ((1, 49), &CHEVRON),
    ((1, 50), &GEAR),
    ((1, 51), &NO_SYMBOL),
    ((1, 52), &LEFT_PARENTHESIS),
    ((1, 53), &RIGHT_PARENTHESIS),
    ((1, 54), &LEFT_BRACE),
    ((1, 55), &RIGHT_BRACE),
    ((4, 9), &DECORATIVE_FOLDED_CORNER),
    ((4, 10), &DECORATIVE_SMILING_FACE),
    ((4, 11), &DECORATIVE_NEUTRAL_FACE),
    ((4, 12), &DECORATIVE_FROWNING_FACE),
    ((4, 25), &DECORATIVE_HEART),
    ((4, 6), &DECORATIVE_LIGHTNING_BOLT),
    ((4, 13), &DECORATIVE_SUN),
    ((4, 14), &DECORATIVE_MOON),
    ((4, 15), &DECORATIVE_CLOUD),
    ((4, 23), &DECORATIVE_RIBBON),
    ((4, 16), &DECORATIVE_DOWN_RIBBON),
    ((4, 17), &DECORATIVE_CURVED_UP_RIBBON),
    ((4, 18), &DECORATIVE_CURVED_DOWN_RIBBON),
    ((4, 19), &DECORATIVE_VERTICAL_SCROLL),
    ((4, 20), &DECORATIVE_HORIZONTAL_SCROLL),
    ((4, 21), &DECORATIVE_WAVE),
    ((4, 22), &DECORATIVE_DOUBLE_WAVE),
    ((320, 1), &BLOCKS_BOX),
    ((320, 2), &BLOCKS_CIRCLE),
    ((320, 3), &BLOCKS_DIAMOND),
    ((320, 4), &BLOCKS_LAYERED_BOX),
    ((320, 5), &BLOCKS_3D_BOX),
    ((320, 6), &BLOCKS_3D_CIRCLE),
    ((320, 7), &BLOCKS_BUTTON),
    ((320, 8), &BLOCKS_AUTO_HEIGHT_BOX),
    ((320, 9), &BLOCKS_AUTO_SIZE_BOX),
    ((320, 10), &BLOCKS_ARROW_BOX),
    ((320, 11), &BLOCKS_DOUBLE_ARROW_BOX),
    ((320, 12), &BLOCKS_QUAD_ARROW_BOX),
    ((320, 13), &BLOCKS_1D_SINGLE),
    ((320, 14), &BLOCKS_1D_DOUBLE),
    ((320, 15), &BLOCKS_1D_SINGLE_OPEN),
    ((320, 16), &BLOCKS_2D_SINGLE),
    ((320, 17), &BLOCKS_2D_DOUBLE),
    ((320, 18), &BLOCKS_2D_SINGLE_OPEN),
    ((320, 19), &BLOCKS_CURVED_ARROW),
    ((320, 20), &BLOCKS_OPEN_CLOSED_BAR),
    ((320, 21), &BLOCKS_CONCENTRIC_LAYER_1),
    ((320, 22), &BLOCKS_CONCENTRIC_LAYER_2),
    ((320, 23), &BLOCKS_CONCENTRIC_LAYER_3),
    ((320, 24), &BLOCKS_CONCENTRIC_CENTER),
    ((320, 25), &BLOCKS_PARTIAL_LAYER_1),
    ((320, 26), &BLOCKS_PARTIAL_LAYER_2),
    ((320, 27), &BLOCKS_PARTIAL_LAYER_3),
    ((320, 28), &BLOCKS_PARTIAL_LAYER_4),
    ((321, 1), &BLOCKS_RAISED_SQUARE_BLOCK),
    ((321, 2), &BLOCKS_RAISED_CIRCLE),
    ((321, 3), &BLOCKS_RAISED_FRAME),
    ((321, 4), &BLOCKS_RAISED_HORIZONTAL_BAR),
    ((321, 5), &BLOCKS_RAISED_VERTICAL_BAR),
    ((321, 6), &BLOCKS_RAISED_LEFT_ARROW),
    ((321, 7), &BLOCKS_RAISED_RIGHT_ARROW),
    ((321, 8), &BLOCKS_RAISED_UP_ARROW),
    ((321, 9), &BLOCKS_RAISED_DOWN_ARROW),
    ((321, 10), &BLOCKS_RAISED_LEFT_RIGHT_ARROW),
    ((321, 11), &BLOCKS_RAISED_UP_DOWN_ARROW),
    ((321, 12), &BLOCKS_RAISED_LEFT_ARROW_OPEN),
    ((321, 13), &BLOCKS_RAISED_RIGHT_ARROW_OPEN),
    ((321, 14), &BLOCKS_RAISED_UP_ARROW_OPEN),
    ((321, 15), &BLOCKS_RAISED_DOWN_ARROW_OPEN),
    ((321, 16), &BLOCKS_RAISED_ELBOW_1),
    ((321, 17), &BLOCKS_RAISED_ELBOW_2),
    ((321, 18), &BLOCKS_RAISED_ELBOW_3),
    ((321, 19), &BLOCKS_RAISED_ELBOW_4),
    ((322, 1), &BLOCKS_PERSPECTIVE_BLOCK),
    ((322, 2), &BLOCKS_PERSPECTIVE_SHALLOW_BLOCK),
    ((322, 3), &BLOCKS_PERSPECTIVE_CIRCLE),
    ((322, 4), &BLOCKS_PERSPECTIVE_HOLE),
    ((322, 5), &BLOCKS_PERSPECTIVE_ARROW_LEFT),
    ((322, 6), &BLOCKS_PERSPECTIVE_ARROW_RIGHT),
    ((322, 7), &BLOCKS_PERSPECTIVE_ARROW_UP),
    ((322, 8), &BLOCKS_PERSPECTIVE_ARROW_DOWN),
    ((322, 9), &BLOCKS_PERSPECTIVE_LEFT_RIGHT_ARROW),
    ((322, 10), &BLOCKS_PERSPECTIVE_UP_DOWN_ARROW),
    ((322, 11), &BLOCKS_PERSPECTIVE_1D_LEFT_RIGHT_ARROW),
    ((322, 12), &BLOCKS_PERSPECTIVE_1D_UP_DOWN_ARROW),
    ((322, 13), &BLOCKS_PERSPECTIVE_ELBOW_1),
    ((322, 14), &BLOCKS_PERSPECTIVE_ELBOW_2),
    ((322, 15), &BLOCKS_PERSPECTIVE_ELBOW_3),
    ((322, 16), &BLOCKS_PERSPECTIVE_ELBOW_4),
    ((322, 17), &BLOCKS_PERSPECTIVE_WIREFRAME_BLOCK_1),
    ((322, 18), &BLOCKS_PERSPECTIVE_WIREFRAME_BLOCK_2),
    ((322, 19), &BLOCKS_PERSPECTIVE_VANISHING_POINT),
    ((323, 1), &GRAPH_MATH_VENN_DIAGRAM_SHAPE),
    ((323, 2), &GRAPH_MATH_PIE_SLICE),
    ((323, 3), &GRAPH_MATH_PIE_ARC),
    ((323, 4), &GRAPH_MATH_MULTI_LINE),
    ((323, 5), &GRAPH_MATH_PLUS),
    ((323, 6), &GRAPH_MATH_MINUS),
    ((323, 7), &GRAPH_MATH_MULTIPLICATION_SIGN),
    ((323, 8), &GRAPH_MATH_DIVISION_SIGN),
    ((323, 9), &GRAPH_MATH_EQUALS_SIGN),
    ((323, 10), &GRAPH_MATH_NOT_EQUALS),
    ((324, 1), &VENN_VENN_DIAGRAM_SHAPE),
    ((324, 2), &VENN_SQUARE_VENN_DIAGRAM),
    ((324, 3), &VENN_2_SETS_VENN_DIAGRAM),
    ((324, 4), &VENN_2_SETS_VENN_WITH_CAPTION),
    ((324, 5), &VENN_2_SETS_SQUARE_VENN_DIAGRAM),
    ((324, 6), &VENN_3_SETS_VENN_DIAGRAM),
    ((324, 7), &VENN_3_SETS_VENN_WITH_CAPTION),
    ((324, 8), &VENN_UNION_OF_2_SETS),
    ((324, 9), &VENN_INTERSECTION_OF_2_SETS),
    ((324, 10), &VENN_DIFFERENCE_OF_2_SETS),
    ((324, 11), &VENN_COMPLEMENT_OF_2_SETS),
    ((324, 12), &VENN_ONION_DIAGRAM),
];

/// The search words of a master the family draws, by its id; none for any other.
pub(in crate::stencil) fn words(id: &str) -> &'static str {
    match id {
        "rectangle" => "box, block, oblong",
        "square" => "box, block, equal sides",
        "ellipse" => "oval, round",
        "circle" => "round, ring, disc, node",
        "semi_circle" => "half circle, arch, dome",
        "semi_ellipse" => "half ellipse, dome, arch",
        "pointed_oval" => "lens, leaf, almond, vesica",
        "drop" => "droplet, tear, water, liquid",
        "donut" => "ring, annulus, washer, hole",
        "center_drag_circle" => "circle by radius, compass, centre",
        "triangle" => "triangle, delta, warning, apex",
        "right_triangle" => "right angle, slope, ramp",
        "rotated_triangle" => "triangle, pointing left, play, direction",
        "diamond" => "rhombus, lozenge, decision",
        "parallelogram" => "slant, skew, rhomboid, input",
        "trapezoid" => "trapezium, frustum, hopper",
        "pentagon" => "five sides, polygon, home plate",
        "hexagon" => "six sides, polygon, honeycomb, cell",
        "heptagon" => "seven sides, polygon",
        "octagon" => "eight sides, polygon, stop",
        "decagon" => "ten sides, polygon",
        "star_4" => "star, sparkle, compass",
        "decorative.star-5" => "star, rating, favourite",
        "decorative.star-6" => "star, hexagram",
        "star_7" => "star, badge",
        "star_16" => "star, seal, burst",
        "star_24" => "star, seal, burst",
        "star_32" => "star, seal, rosette",
        "rounded_rectangle" => "round corners, button, pill, soft box",
        "round_corner_rectangle" => "round corners, box",
        "single_round_corner_rectangle" => "one round corner, tab, box",
        "round_same_side_corner_rectangle" => "tab, folder tab, round top",
        "round_diagonal_corner_rectangle" => "diagonal round corners, leaf box",
        "snip_corner_rectangle" => "bevel, cut corners, octagonal box",
        "single_snip_corner_rectangle" => "cut corner, card, ticket",
        "snip_same_side_corner_rectangle" => "tab, cut top corners",
        "snip_diagonal_corner_rectangle" => "diagonal cut corners",
        "snip_and_round_single_corner_rectangle" => "cut and round corners, tab",
        "snip_and_round_corner_rectangle" => "cut and round corners",
        "cube" => "box, block, 3-D, cuboid, package",
        "can" => "cylinder, drum, tank, database, storage",
        "cone" => "cone, peak, funnel",
        "inverted_cone" => "cone, funnel, hopper, filter",
        "pyramid" => "pyramid, tetrahedron, 3-D",
        "funnel" => "funnel, filter, pipeline",
        "frame" => "border, picture frame, outline box",
        "frame_corner" => "corner, bracket, crop mark",
        "l_shape" => "L, corner, angle",
        "diagonal_stripe" => "stripe, sash, band",
        "plaque" => "plaque, badge, label, nameplate",
        "decorative.cross" => "plus, cross, junction, add",
        "chevron" => "chevron, step, arrow, process",
        "gear" => "cog, gear, settings, mechanism",
        "no_symbol" => "no, forbidden, prohibited, ban",
        "left_parenthesis" => "bracket, parenthesis, group",
        "right_parenthesis" => "bracket, parenthesis, group",
        "left_brace" => "brace, curly bracket, group",
        "right_brace" => "brace, curly bracket, group",
        "decorative.folded-corner" => "note, page, dog-ear, sticky",
        "decorative.smiling-face" => "smiley, happy, face, emoji",
        "decorative.neutral-face" => "face, neutral, emoji",
        "decorative.frowning-face" => "frown, sad, face, emoji",
        "decorative.heart" => "heart, love, like",
        "decorative.lightning-bolt" => "lightning, bolt, power, electricity",
        "decorative.sun" => "sun, weather, day, bright",
        "decorative.moon" => "moon, crescent, night",
        "decorative.cloud" => "cloud, weather, network, internet",
        "decorative.ribbon" => "ribbon, banner, title",
        "decorative.down-ribbon" => "ribbon, banner, title",
        "decorative.curved-up-ribbon" => "ribbon, curved banner",
        "decorative.curved-down-ribbon" => "ribbon, curved banner",
        "decorative.vertical-scroll" => "scroll, parchment, proclamation",
        "decorative.horizontal-scroll" => "scroll, parchment, banner",
        "decorative.wave" => "wave, flag, water",
        "decorative.double-wave" => "wave, double wave, flag",
        "blocks.box" => "block, box, module, unit",
        "blocks.circle" => "round block, node",
        "blocks.diamond" => "diamond, junction, decision",
        "blocks.layered-box" => "stack, layers, multiple, instances",
        "blocks.3d-box" => "3-D, cuboid, block, depth",
        "blocks.3d-circle" => "3-D, disc, cylinder, puck",
        "blocks.button" => "button, bevel, raised, key",
        "blocks.auto-height-box" => "text box, auto height, note",
        "blocks.auto-size-box" => "text box, auto size, label",
        "blocks.arrow-box" => "arrow box, output, pointer",
        "blocks.double-arrow-box" => "arrow box, in and out",
        "blocks.quad-arrow-box" => "four arrows, hub, cross arrows",
        "blocks.1d-single" => "block arrow, 1-D, stretch",
        "blocks.1d-double" => "double arrow, block arrow, two-way",
        "blocks.1d-single-open" => "open tail, block arrow",
        "blocks.2d-single" => "block arrow, 2-D, direction",
        "blocks.2d-double" => "double arrow, block arrow",
        "blocks.2d-single-open" => "open tail, block arrow",
        "blocks.curved-arrow" => "curved arrow, bend, return",
        "blocks.open-closed-bar" => "bar, pipe, open end",
        "blocks.concentric-layer-1" => "ring, layer, concentric, onion",
        "blocks.concentric-layer-2" => "ring, layer, concentric",
        "blocks.concentric-layer-3" => "ring, layer, concentric",
        "blocks.concentric-center" => "core, centre, disc",
        "blocks.partial-layer-1" => "sector, quarter ring, partial",
        "blocks.partial-layer-2" => "sector, quarter ring",
        "blocks.partial-layer-3" => "sector, quarter ring",
        "blocks.partial-layer-4" => "sector, quarter disc",
        "blocks-raised.square-block" => "raised, block, 3-D, button",
        "blocks-raised.circle" => "raised, disc, round block",
        "blocks-raised.frame" => "raised frame, border",
        "blocks-raised.horizontal-bar" => "bar, raised, pipe, horizontal",
        "blocks-raised.vertical-bar" => "bar, raised, vertical",
        "blocks-raised.left-arrow" => "arrow, raised, left",
        "blocks-raised.right-arrow" => "arrow, raised, right",
        "blocks-raised.up-arrow" => "arrow, raised, up",
        "blocks-raised.down-arrow" => "arrow, raised, down",
        "blocks-raised.left-right-arrow" => "double arrow, raised, two-way",
        "blocks-raised.up-down-arrow" => "double arrow, raised, vertical",
        "blocks-raised.left-arrow-open" => "arrow, open tail, raised",
        "blocks-raised.right-arrow-open" => "arrow, open tail, raised",
        "blocks-raised.up-arrow-open" => "arrow, open tail, raised",
        "blocks-raised.down-arrow-open" => "arrow, open tail, raised",
        "blocks-raised.elbow-1" => "elbow, corner, bend, raised",
        "blocks-raised.elbow-2" => "elbow, corner, bend, raised",
        "blocks-raised.elbow-3" => "elbow, corner, bend, raised",
        "blocks-raised.elbow-4" => "elbow, corner, bend, raised",
        "blocks-perspective.block" => "perspective, 3-D, block, depth",
        "blocks-perspective.shallow-block" => "perspective, slab, thin block",
        "blocks-perspective.circle" => "perspective, cylinder, disc",
        "blocks-perspective.hole" => "hole, pit, opening, perspective",
        "blocks-perspective.arrow-left" => "arrow, left, perspective",
        "blocks-perspective.arrow-right" => "arrow, right, perspective",
        "blocks-perspective.arrow-up" => "arrow, up, perspective",
        "blocks-perspective.arrow-down" => "arrow, down, perspective",
        "blocks-perspective.left-right-arrow" => "double arrow, perspective",
        "blocks-perspective.up-down-arrow" => "double arrow, vertical, perspective",
        "blocks-perspective.1d-left-right-arrow" => "1-D, double arrow, perspective",
        "blocks-perspective.1d-up-down-arrow" => "1-D, double arrow, perspective",
        "blocks-perspective.elbow-1" => "elbow, corner, perspective",
        "blocks-perspective.elbow-2" => "elbow, corner, perspective",
        "blocks-perspective.elbow-3" => "elbow, corner, perspective",
        "blocks-perspective.elbow-4" => "elbow, corner, perspective",
        "blocks-perspective.wireframe-block-1" => "wireframe, transparent, perspective",
        "blocks-perspective.wireframe-block-2" => "wireframe, perspective, hidden edges",
        "blocks-perspective.vanishing-point" => "vanishing point, perspective, vp",
        "graph-math.venn-diagram-shape" => "venn, set, overlap, circle",
        "graph-math.pie-slice" => "pie, slice, wedge, sector, chart",
        "graph-math.pie-arc" => "arc, ring segment, donut chart",
        "graph-math.multi-line" => "polyline, line, path, band, arrow",
        "graph-math.plus" => "plus, add, sum",
        "graph-math.minus" => "minus, subtract",
        "graph-math.multiplication-sign" => "times, multiply, x",
        "graph-math.division-sign" => "divide, obelus",
        "graph-math.equals-sign" => "equals, equal",
        "graph-math.not-equals" => "not equal, unequal",
        "venn.venn-diagram-shape" => "venn, set, circle, overlap",
        "venn.square-venn-diagram" => "venn, set, square",
        "venn.2-sets-venn-diagram" => "venn, two sets, overlap",
        "venn.2-sets-venn-with-caption" => "venn, two sets, caption, label",
        "venn.2-sets-square-venn-diagram" => "venn, squares, two sets",
        "venn.3-sets-venn-diagram" => "venn, three sets, overlap",
        "venn.3-sets-venn-with-caption" => "venn, three sets, caption",
        "venn.union-of-2-sets" => "union, set operation, or",
        "venn.intersection-of-2-sets" => "intersection, set operation, and",
        "venn.difference-of-2-sets" => "difference, set operation, minus",
        "venn.complement-of-2-sets" => "complement, set operation, not",
        "venn.onion-diagram" => "onion, nested, layers, concentric",
        _ => "",
    }
}
