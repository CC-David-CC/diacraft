//! The shapes a cross-functional flowchart is made of: the frame, the two lists (of lanes and of phases), a lane and a phase. Each is a shape with no master, made in
//! code like a container (`container.rs`), with the cells a ShapeSheet says make it what it is, and no picture of another application.
//!
//! (ours: the specifications name the parts, `CFF Container`, `Swimlane List`, `Phase List`, lanes and phases, and what each one is made of, a container or a list
//! And no cell of a look):
//!
//! * **The frame** is a container drawn with a plain outline and no heading; it holds the two lists (code 1) and is their box. **A structure with a style** (
//!   `draw/container/swimlane_style.rs`) draws more: the frame fills its bars and grows outside its lists for them, the lists take the inside's fill and each lane fills its label strip.
//! * **A list** is a shape typed `List` (`User.msvStructureType`) with no outline and no fill: it holds its members under code 2 (`DEPENDSON(2, ...)`, in their order) and is the box
//!   of them. Its direction is a row of ours, `User.DiaCraftListDirection`: 0 for members one under the next, 1 for members side by side.
//! * **A lane** is a container of the gallery's `strip-centre` look, the heading on its left side (the label runs up it) or its top. It holds the shapes dropped in it under code 1, and names its
//!   list under code 5. **A phase** is a container of the `phase` look: a dashed line where it begins and a divider under its label; its box is the band and the lanes' length across.
//! * **What each is** is a row of ours, `User.DiaCraftSwimlane`: `frame`, `lanes`, `phases`, `lane` or `phase`. A shape that has none is read from the file's own cells instead
//!   (`draw/container/lists.rs`): a list of lanes another program wrote is laid out too, and no row of ours is written into its shapes.
//! * **What each holds of `Rounding`**: 0, as the shape's own cell. The parts stand against one another (a lane under a lane, a phase beside a phase), and a theme with
//!   rounded corners would round each by itself and leave a notch in every join.
//! * **What each part of a cross-functional flowchart holds besides** (and M9, M12, M13): the
//!   specification's `User` rows (among them `msvShapeCategories`, `msvSDListDirection` and `visHeadingHeight`), no dynamic glue to it (`GlueType` 8), rotation, group and size calculation locked,
//!   its line (0.75 pt, 1 pt for a phase), 12 pt text with 4 pt margins, and no connection point but the frame's thirty. **A pool's parts hold the same** with BPMN's values
//!   (M10 to M13): the frame the pool's 40 Shape Data rows and its BPMN Attributes item, a lane the 14 rows of
//!   Pool / Lane and its Multi-Instance item.
//! * **What each holds of `ObjType`** (item 2): **the lane, the phase and both lists hold 4**, neither placeable nor routable, as the
//!   reference's swimlane and separator masters and the lists of a cross-functional flowchart hold, so no route goes round a lane and a glue to one writes nothing on it; **the frame holds 1**, as the
//!   reference's outer container does, so it is placeable. Each is the shape's own cell (these shapes have no master), written when DiaCraft makes the shape.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape, Value};

use diacraft_doc::{Row, Section};

use super::container::{
    BAND_ROW, HEADING_ROW, LOCK_ROW, MARGIN_ROW, Made, STYLE_ROW, Side, container_shape, drop_user_rows, find_style, put_user_rows,
};
use super::dress::{Dress, FieldDef, decorate};
use super::group_master::Factor;
use super::{MasterSpec, More, Outline, connections, length, plain, pool_data, put, xfunc};

/// The row that says what a shape is in a cross-functional flowchart.
pub(crate) const ROLE_ROW: &str = "DiaCraftSwimlane";
/// The row of a list that says which way its members run: 0 down the page, 1 across it.
pub(crate) const DIRECTION_ROW: &str = "DiaCraftListDirection";
/// The reference's cell of the way a list runs: 0 left to right, 1 right to left, 2 top to bottom, 3 bottom to top. The list of a
/// cross-functional flowchart that runs across the page says with it whether the flowchart runs from right to left.
pub(crate) const LIST_DIRECTION_ROW: &str = "msvSDListDirection";
/// The row of a frame that says its flowchart runs from right to left where no list of it runs across the page: horizontal lanes with no phases (ours).
pub(crate) const RIGHT_TO_LEFT_ROW: &str = "DiaCraftSwimlaneRightToLeft";

/// The roles, as the row holds them.
pub(crate) const FRAME: &str = "frame";
pub(crate) const LANES: &str = "lanes";
pub(crate) const PHASES: &str = "phases";
pub(crate) const LANE: &str = "lane";
pub(crate) const PHASE: &str = "phase";
/// A pool's frame: the frame of a structure of one list of lanes, with the pool's name in a strip on one side. Everything that treats a frame treats it as one.
pub(crate) const POOL: &str = "pool";
/// A list a call has put containers in, which is no part of any structure (`draw::container`, `keep_plain_lists`): its own row keeps it from reading as a list of lanes. No role is read from the word.
pub(crate) const NOT_A_PART: &str = "other";

/// The label a new lane has until a person types another, and a new phase.
pub const LANE_LABEL: &str = "Function";
pub const PHASE_LABEL: &str = "Phase";

/// The row of a frame that names the style of its structure (ours): one of [`FLOWCHART_STYLES`]' ids. A frame with none has no style,
/// and its look is the one it was drawn with.
pub const FLOWCHART_STYLE_ROW: &str = "DiaCraftSwimlaneStyle";

/// One of the Cross-Functional Flowchart tab's styles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowchartStyle {
    /// A stable lowercase id programs use (`swimlane.style {style}`).
    pub id: &'static str,
    /// The words the gallery shows under the tile: the descriptive names.
    pub name: &'static str,
    /// The title bar is down the frame's left side (the Side Title styles); across its top otherwise.
    pub side_title: bool,
    /// The inside is #7098AA; white (no fill) otherwise.
    pub fill: bool,
    /// The frame has its edge band on the other side (R260's "1" styles and the Side Title "2"s).
    pub edge: bool,
    /// Every edge of the frame and of each lane is a line of [`EDGE_INK`] (census answer: every one of the twelve).
    pub edge_line: bool,
    /// How wide each lane's title band is, in paper millimetres: `XF_BAND_MM`, and a fifth more in the "3"s ([`WIDE_BAND_MM`]).
    pub lane_band_mm: f64,
}

const fn flowchart(
    id: &'static str,
    name: &'static str,
    (side_title, fill): (bool, bool),
    (edge, edge_line): (bool, bool),
    lane_band_mm: f64,
) -> FlowchartStyle {
    FlowchartStyle { id, name, side_title, fill, edge, edge_line, lane_band_mm }
}

/// The lane title band of a "3" style, in paper millimetres: a fifth wider than `XF_BAND_MM`, ours by the proportion of 48 px to 40 (census answer; the band's
/// size in inches was not measured).
pub const WIDE_BAND_MM: f64 = 12.0;

/// The twelve tiles in the gallery's order, four rows of three (census answer): No Fill 1 to 3, with Fill 1 to 3, Side Title No Fill 1 to 3, Side Title with Fill 1 to 3.
/// * **Every tile draws a dark line, #0C445E, on every edge of the frame and of each lane** (census answer: a solid one-pixel core on all twelve), as thin as
///   DiaCraft's outline is.
/// * **An ordinary "2" differs from its "1"** by the frame's edge band: R260 reads its frame's near-left area in the inside colour, so it has none. Its lane bands, one pixel narrower, are
///   read as the same band.
/// * **A "3" is its "1" with lane title bands a fifth wider** (census answer: 48 px against 40): 12 mm against DiaCraft's 10 mm, [`WIDE_BAND_MM`].
pub const FLOWCHART_STYLES: [FlowchartStyle; 12] = [
    flowchart("no-fill-1", "Style No Fill 1", (false, false), (true, true), XF_BAND_MM),
    flowchart("no-fill-2", "Style No Fill 2", (false, false), (false, true), XF_BAND_MM),
    flowchart("no-fill-3", "Style No Fill 3", (false, false), (true, true), WIDE_BAND_MM),
    flowchart("fill-1", "Style with Fill 1", (false, true), (true, true), XF_BAND_MM),
    flowchart("fill-2", "Style with Fill 2", (false, true), (false, true), XF_BAND_MM),
    flowchart("fill-3", "Style with Fill 3", (false, true), (true, true), WIDE_BAND_MM),
    flowchart("side-no-fill-1", "Style Side Title No Fill 1", (true, false), (true, true), XF_BAND_MM),
    flowchart("side-no-fill-2", "Style Side Title No Fill 2", (true, false), (true, true), XF_BAND_MM),
    flowchart("side-no-fill-3", "Style Side Title No Fill 3", (true, false), (true, true), WIDE_BAND_MM),
    flowchart("side-fill-1", "Style Side Title with Fill 1", (true, true), (true, true), XF_BAND_MM),
    flowchart("side-fill-2", "Style Side Title with Fill 2", (true, true), (true, true), XF_BAND_MM),
    flowchart("side-fill-3", "Style Side Title with Fill 3", (true, true), (true, true), WIDE_BAND_MM),
];

/// The tiles in a row of the gallery (four rows of three).
pub const FLOWCHART_STYLE_COLUMNS: usize = 3;

/// The line on every edge of the frame and of each lane of every style, #0C445E (census answers).
pub const EDGE_INK: crate::formatting::Rgb = crate::formatting::Rgb(0x0C, 0x44, 0x5E);

/// The style a new structure has ("A new flowchart is Style No Fill 1").
pub const DEFAULT_FLOWCHART_STYLE: &str = "no-fill-1";

/// The inside of a "with Fill" style, #7098AA (as the census read it); a "No Fill" style's inside has no fill, and the page shows white.
pub const FILL_INK: crate::formatting::Rgb = crate::formatting::Rgb(0x70, 0x98, 0xAA);

/// The style with this id.
pub fn find_flowchart_style(id: &str) -> Option<&'static FlowchartStyle> {
    FLOWCHART_STYLES.iter().find(|s| s.id == id)
}

/// A lane's heading strip and margin, in paper millimetres (M18, M12).
pub(crate) const XF_BAND_MM: f64 = 10.0;
pub(crate) const XF_MARGIN_MM: f64 = 7.5;

/// The reference's cells that hold a cross-functional flowchart's margin (census):
/// the frame's `User.visMargins`, which the Margins menu marks, and each lane's `User.msvSDContainerMargin`, which takes the same length. The frame's own `User.msvSDContainerMargin`
/// stays 0. A new structure writes its starting margin (`Part::margin`) into both.
pub(crate) const FRAME_MARGIN_ROW: &str = "visMargins";
pub(crate) const LANE_MARGIN_ROW: &str = "msvSDContainerMargin";
/// The reference's cell of a frame's heading height (M12; census): a new frame's is 0.5 in in a US-units drawing and 10 mm in a
/// metric one, and **the frame's title bar is drawn as thick as it** (DiaCraft's reading: `draw/container/settings.rs`).
pub(crate) const FRAME_HEADING_ROW: &str = "visHeadingHeight";
/// The row of a list of phases that says how thick the band its phases' titles lie in is, in drawing units (ours): a structure made with a band of its own
/// (`swimlane.create {phase_band}`) writes it, and the layout reads it (`draw::container::lists`). A list with none has the usual band.
pub(crate) const PHASE_BAND_ROW: &str = "DiaCraftPhaseBand";

/// Gives the list of phases `shape` a band of its own, `band` drawing units thick.
pub(crate) fn keep_phase_band(shape: &mut Shape, band: f64) {
    put_user_rows(shape, vec![(PHASE_BAND_ROW, length(band))]);
}

/// Keeps on a phase how deep its title strip is. A layout that draws a phase's outline again reads it from the shape, and a phase that holds none gets the usual strip, so a strip of
/// another depth is kept here.
pub(crate) fn keep_strip(shape: &mut Shape, deep: f64) {
    put_user_rows(shape, vec![(BAND_ROW, length(deep))]);
}
/// The row a lane of a BPMN pool holds (M12): a pool's parts keep DiaCraft's own margin row.
pub(crate) const BPMN_POOL_ROW: &str = "BPMNPool";
/// The reference stencil file the parts name (M12), and a pool's (M12).
const STENCIL_FILE: &str = "xfunc_m.vss";
const POOL_STENCIL_FILE: &str = "bpmn_u.vssx";
const EXCLUDED: &str = "CFF Container;CFF List;Swimlane;Phase;NonCFF";

/// Whose part a shape is: a cross-functional flowchart's or a pool's, which hold the same rows with values of their own.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    CrossFunctional,
    Pool,
}

/// What a part is made with, in drawing units.
pub(crate) struct Part<'a> {
    pub id: u32,
    pub centre: (f64, f64),
    pub size: (f64, f64),
    /// The side of the box the label is on.
    pub side: Side,
    /// The label's strip, and the margin a Fit to Contents leaves round the members.
    pub band: f64,
    pub margin: f64,
    pub text: &'a str,
    /// Drawing units to a paper inch.
    pub inch: f64,
}

fn text_cell(t: &str) -> Cell {
    // A text a cell holds says `STR`; a quote in it is written twice.
    Cell::with_formula(&format!("\"{}\"", t.replace('"', "\"\"")), Some(Value::from_text(t))).with_unit("STR")
}

/// `TRUE` or `FALSE`, as a cell holds them.
fn truth(b: bool) -> Cell {
    Cell::constant(Value::from_text(if b { "1" } else { "0" })).with_unit("BOOL")
}

/// A length of `mm` paper millimetres on the part's page.
fn millimetres(part: &Part<'_>, mm: f64) -> Cell {
    length(mm / 25.4 * part.inch)
}

/// A length of `pt` paper points: a line's weight, a margin, a text size.
fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&super::number_text(pt / 72.0))).with_unit("PT")
}

/// Gives a part of a cross-functional flowchart what the specification says every one holds (M6, M9, M13): its `User` rows, no dynamic glue to it, rotation, group and size
/// calculation locked, its line, 4 pt margins, 12 pt text and no connection point.
fn as_cross_functional(shape: &mut Shape, weight_pt: f64, rows: Vec<(&str, Cell)>) {
    put_user_rows(shape, rows);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("GlueType", 8.0), ("LockRotate", 1.0), ("LockGroup", 1.0), ("LockCalcWH", 1.0)] {
        put(&mut sheet.cells, name, plain(value));
    }
    put(&mut sheet.cells, "LineWeight", points(weight_pt));
    for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(&mut sheet.cells, name, points(4.0));
    }
    shape.counted_sheet().remove_sections(|s| s.name.as_str() == "Connection");
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Character") {
        let section = Arc::make_mut(section);
        for row in section.rows.iter_mut() {
            put(&mut Arc::make_mut(row).cells, "Size", points(12.0));
        }
    }
}

/// `ObjType` 1: placeable, the frame's. The lane, the phase and the lists hold [`NEITHER`].
const PLACEABLE: f64 = 1.0;
/// `ObjType` 4: neither placeable nor routable (item 2).
const NEITHER: f64 = 4.0;

/// A container with no resizing of its own (the layout of the lists sizes it), the role `role` and the `ObjType` `obj_type`, as the shape's own cell.
fn made(part: &Part<'_>, style: &str, role: &'static str, obj_type: f64) -> Shape {
    let spec = find_style(style).unwrap_or(&super::container::STYLES[0]);
    let mut shape = container_shape(&Made {
        id: part.id,
        centre: part.centre,
        size: part.size,
        style: spec,
        side: part.side,
        band: part.band,
        margin: part.margin,
        resize: 0,
        heading: part.text,
    });
    put_user_rows(&mut shape, vec![(ROLE_ROW, text_cell(role))]);
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    cells.insert(CellName::new("ObjType"), plain(obj_type));
    // The parts of a structure stand against one another (a lane under a lane, a phase beside a phase), and a theme with rounded corners would round each by itself and leave a notch in every
    // join. A cell of the shape outranks its style, so each part holds its own `Rounding`, 0.
    put(cells, "Rounding", length(0.0));
    shape
}

/// The frame: a plain outline, no heading, holding the lists, with the thirty connection points of the specification.
pub(crate) fn frame_shape(part: &Part<'_>) -> Shape {
    let mut shape = made(part, "frame", FRAME, PLACEABLE);
    as_cross_functional(&mut shape, 0.75, frame_rows(part, Kind::CrossFunctional));
    // A cross-functional part holds its margin in the reference's cell alone.
    drop_user_rows(&mut shape, &[MARGIN_ROW]);
    with_frame_points(&mut shape, part);
    shape
}

/// The thirty connection points of a frame (M7).
fn with_frame_points(shape: &mut Shape, part: &Part<'_>) {
    let (width, height) = part.size;
    let places = connections(&MasterSpec {
        identity: (0, 0),
        id: "frame",
        name: "CFF Container",
        width,
        height,
        outline: Outline::Polygon(&[]),
        points: &xfunc::FRAME_POINTS,
        more: &More::NONE,
    });
    Arc::make_mut(&mut shape.sheet).insert_section(usize::MAX, Arc::new(places));
}

/// The `User` rows of a frame (M12, M12).
fn frame_rows(part: &Part<'_>, kind: Kind) -> Vec<(&'static str, Cell)> {
    let pool = kind == Kind::Pool;
    // A cross-functional frame's heading height and margin are its starting ones (0.5 in and 0.25 in in a US-units drawing, 10 mm and 7.5 mm in a metric
    // one, `draw::container::swimlane`); a pool's are BPMN's.
    let (band, margins) = if pool { (millimetres(part, 12.7), millimetres(part, 6.35)) } else { (length(part.band), length(part.margin)) };
    let mut rows = vec![
        ("msvShapeCategories", text_cell(if pool { "CFF Container;Pool" } else { "CFF Container;DoNotContain" })),
        ("msvStructureType", text_cell("Container")),
        ("msvSDContainerMargin", plain(0.0)),
        ("msvSDContainerResize", plain(2.0)),
        ("msvSDContainerNoHighlight", truth(true)),
        ("msvSDContainerNoRibbon", truth(true)),
        ("msvSDContainerStyle", plain(1.0)),
        ("visDirection", plain(0.0)),
        ("HeadingSide", plain(if pool { 1.0 } else { 0.0 })),
        ("msvSDContainerStyleCount", plain(6.0)),
        ("msvSDContainerRequiredCategories", text_cell("CFF List")),
        ("msvSDContainerExcludedCategories", text_cell("")),
        ("RTL", plain(0.0)),
        ("visMasterStencil", text_cell(if pool { POOL_STENCIL_FILE } else { STENCIL_FILE })),
        ("visRotateLabel", plain(0.0)),
        ("visHeadingText", plain(0.0)),
        ("visCFFStyle", plain(if pool { 7.0 } else { 1.0 })),
        // A cross-functional frame holds Lock Container on, as the reference's master does (census), and the lock is inert for the flowchart's own shapes
        // No row reads a pool's.
        ("msvSDContainerLocked", truth(!pool)),
        ("CFFVertical", plain(0.0)),
        ("numLanes", plain(0.0)),
        ("msvSDMembersOnHiddenLayer", truth(true)),
        ("visCFFHeadingPos", plain(if pool { 3.0 } else { 2.0 })),
        ("HeadingSpan", plain(0.0)),
        ("HeadingAlign", plain(0.0)),
        (FRAME_HEADING_ROW, band),
        ("visShowTitle", plain(1.0)),
        ("visShowPhase", plain(if pool { 0.0 } else { 1.0 })),
        (FRAME_MARGIN_ROW, margins),
        ("visAutoExpand", plain(0.0)),
    ];
    if !pool {
        rows.push((LOCK_ROW, plain(1.0)));
    }
    rows
}

/// A part's Shape Data rows, those it keeps hidden, and one menu row: what a pool's part holds of BPMN (M10, M11). The menu row has no effect DiaCraft runs on a part that has
/// no master.
fn with_data(shape: &mut Shape, data: &'static [FieldDef], hidden: &[&str], (row, menu): (&str, &str)) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let _ = decorate(&Dress { data, ..Dress::NONE }, sheet, Factor::Shape);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Property") {
        for held in Arc::make_mut(section).rows.iter_mut() {
            if held.name.as_deref().is_some_and(|n| hidden.contains(&n)) {
                put(&mut Arc::make_mut(held).cells, "Invisible", truth(true));
            }
        }
    }
    let mut actions = Section::new("Actions", None);
    let mut item = Row { name: Some(row.into()), ..Row::default() };
    put(&mut item.cells, "Menu", Cell::constant(Value::from_text(menu)).with_unit("STR"));
    actions.append_row(Arc::new(item));
    sheet.insert_section(usize::MAX, Arc::new(actions));
}

/// A lane of the list `list`: a strip look with its label on `part.side`.
pub(crate) fn lane_shape(part: &Part<'_>, list: u32) -> Shape {
    let mut shape = made(part, "strip-centre", LANE, NEITHER);
    let mut rows = lane_rows(part, list, Kind::CrossFunctional);
    rows.push((BAND_ROW, length(part.band)));
    as_cross_functional(&mut shape, 0.75, rows);
    drop_user_rows(&mut shape, &[MARGIN_ROW]);
    shape
}

/// The `User` rows of a lane of the list `list` (M12).
fn lane_rows(part: &Part<'_>, list: u32, kind: Kind) -> Vec<(&'static str, Cell)> {
    let pool = kind == Kind::Pool;
    // `HeadingSide` is 1 for a lane that lies across the page, its label at one end (the left, or the right in a flowchart that runs from right to left), and 0 for one that stands, its label
    // across its top.
    let side = if part.side.is_vertical() { 1.0 } else { 0.0 };
    let mut rows = vec![
        ("msvShapeCategories", text_cell(if pool { "Swimlane;Lane;DoNotContain" } else { "Swimlane;DoNotContain" })),
        ("msvStructureType", text_cell("Container")),
        // A lane's margin is the structure's; a pool's lane holds BPMN's.
        (LANE_MARGIN_ROW, if pool { millimetres(part, 6.35) } else { length(part.margin) }),
        ("msvSDContainerResize", plain(0.0)),
        ("msvSDContainerNoHighlight", truth(false)),
        ("msvSDContainerNoRibbon", truth(true)),
        ("msvSDContainerStyle", plain(1.0)),
        ("visDirection", plain(1.0)),
        ("HeadingSide", plain(side)),
        ("msvSDContainerStyleCount", plain(6.0)),
        ("msvSDContainerRequiredCategories", plain(0.0)),
        ("msvSDContainerExcludedCategories", text_cell(EXCLUDED)),
        ("RTL", plain(0.0)),
        ("visMasterStencil", text_cell(if pool { POOL_STENCIL_FILE } else { STENCIL_FILE })),
        ("visRotateLabel", plain(0.0)),
        ("visHeadingText", text_cell(part.text)),
        ("visCFFStyle", plain(if pool { 7.0 } else { 1.0 })),
        ("msvSDContainerLocked", truth(false)),
        ("msvLayoutIncludeSubshapes", truth(false)),
        ("msvSDMembersOnHiddenLayer", truth(true)),
        ("SwimlaneListGUID", text_cell(&format!("{{D1AC0007-0000-4000-9000-{list:012X}}}"))),
        ("visCFFSingleLaneShowAll", plain(if pool { 0.0 } else { 1.0 })),
        ("LineWeight", points(0.75)),
    ];
    if pool {
        rows.push((BPMN_POOL_ROW, truth(true)));
    }
    rows
}

/// A pool's frame: a container whose name is in a strip on `part.side`, **with a line between the strip and what the pool holds** (the `strip-centre` look). It is an outer
/// container of the structure, so it holds `ObjType` 1 ([`PLACEABLE`]) as the cross-functional frame does (the `made`, which every shape of this file is made by). It takes the
/// CFF Container's cells of BPMN Shapes: its `User` rows, 40 Shape Data rows, the BPMN Attributes item and thirty connection points.
pub(crate) fn pool_frame_shape(part: &Part<'_>) -> Shape {
    let mut shape = made(part, "strip-centre", POOL, PLACEABLE);
    as_cross_functional(&mut shape, 0.75, frame_rows(part, Kind::Pool));
    with_frame_points(&mut shape, part);
    with_data(&mut shape, &pool_data::DATA_POOL_FRAME, &pool_data::HIDDEN_POOL_FRAME, ("Row_1", "%BPMN Attributes..."));
    shape
}

/// A lane of the pool's list `list` (DD11): **no line between its label and its contents** (the `frame-centre` look: a box and a strip for the text), and `ObjType` 4, as
/// the reference's swimlanes hold ([`NEITHER`]), so that no route goes round it. It takes Pool / Lane's cells: its `User` rows, 14 Shape Data rows and the Multi-Instance item.
pub(crate) fn pool_lane_shape(part: &Part<'_>, list: u32) -> Shape {
    let mut shape = made(part, "frame-centre", LANE, NEITHER);
    as_cross_functional(&mut shape, 0.75, lane_rows(part, list, Kind::Pool));
    with_data(&mut shape, &pool_data::DATA_POOL, &pool_data::HIDDEN_POOL, ("Row_1", "Multi-Instance"));
    shape
}

/// The list of a pool's lanes: a list as a cross-functional flowchart's, which holds `ObjType` 4 already ([`bare_list`]), with the Swimlane List's cells of BPMN Shapes.
pub(crate) fn pool_list_shape(part: &Part<'_>, direction: f64) -> Shape {
    let mut shape = bare_list(part, LANES, direction);
    as_cross_functional(&mut shape, 0.75, list_rows(part, LANES, direction, Kind::Pool));
    shape
}

/// A phase: a dashed edge and a divider under its label.
pub(crate) fn phase_shape(part: &Part<'_>) -> Shape {
    let mut shape = made(part, "phase", PHASE, NEITHER);
    // `ListDirection` is 0 for the phases of lanes that lie across the page, their labels along the top, and 2 for the others.
    let direction = if part.side == Side::Top { 0.0 } else { 2.0 };
    let rows = vec![
        ("msvStructureType", text_cell("Container")),
        ("msvShapeCategories", text_cell("Phase;DoNotContain")),
        ("msvSDContainerExcludedCategories", text_cell(EXCLUDED)),
        ("msvSDContainerLocked", truth(false)),
        ("msvSDContainerNoHighlight", truth(true)),
        ("msvSDContainerNoRibbon", truth(true)),
        ("msvSDContainerMargin", millimetres(part, XF_MARGIN_MM)),
        ("msvSDContainerResize", plain(0.0)),
        ("msvSDMembersOnHiddenLayer", truth(true)),
        ("visCFFStyle", plain(1.0)),
        ("msvSDContainerStyle", plain(1.0)),
        ("msvLayoutIncludeSubshapes", truth(false)),
        ("ListDirection", plain(direction)),
        ("visShowPhase", plain(1.0)),
        ("visMasterStencil", text_cell(STENCIL_FILE)),
        ("LineWeight", points(0.75)),
        ("RTL", plain(0.0)),
        ("CFFVertical", plain(0.0)),
    ];
    as_cross_functional(&mut shape, 1.0, rows);
    shape
}

/// A list of lanes (`role` is `lanes`) or of phases (`phases`) of a cross-functional flowchart, its direction as [`bare_list`] takes it.
pub(crate) fn list_shape(part: &Part<'_>, role: &'static str, direction: f64) -> Shape {
    let mut shape = bare_list(part, role, direction);
    as_cross_functional(&mut shape, 0.75, list_rows(part, role, direction, Kind::CrossFunctional));
    shape
}

/// The `User` rows of a list (M12).
fn list_rows(part: &Part<'_>, role: &'static str, direction: f64, kind: Kind) -> Vec<(&'static str, Cell)> {
    let pool = kind == Kind::Pool;
    // `msvSDListDirection` is 2 for members one under the next and 0 for members side by side.
    let listed = if direction == 0.0 { 2.0 } else { 0.0 };
    let lanes = role == LANES;
    let heading = match (pool, lanes) {
        (true, _) => 12.7,
        (false, true) => XF_BAND_MM,
        (false, false) => 5.0,
    };
    let mut rows = vec![
        ("msvStructureType", text_cell("List")),
        ("msvSDContainerLocked", truth(false)),
        ("msvSDContainerMargin", plain(0.0)),
        ("msvSDContainerNoHighlight", truth(true)),
        ("msvSDContainerNoRibbon", truth(true)),
        ("msvSDContainerResize", plain(0.0)),
        ("msvShapeCategories", text_cell("CFF List;DoNotContain")),
        ("msvSDListRequiredCategories", text_cell(if lanes { "Swimlane" } else { "Phase" })),
        ("msvSDContainerStyle", plain(1.0)),
        ("msvSDListSpacing", millimetres(part, 0.0)),
        (LIST_DIRECTION_ROW, plain(listed)),
        ("msvSDListAlignment", plain(0.0)),
        ("msvSDListItemMaster", plain(0.0)),
        ("msvSDListNoReorder", plain(0.0)),
        ("msvLayoutIncludeSubshapes", truth(false)),
        ("msvSDMembersOnHiddenLayer", truth(true)),
        ("visHeadingHeight", millimetres(part, heading)),
        ("visMasterStencil", text_cell(if pool { POOL_STENCIL_FILE } else { STENCIL_FILE })),
    ];
    if lanes {
        rows.push(("msvSDContainerExcludedCategories", text_cell("CFF Container;CFF List;Phase;NonCFF")));
        rows.push(("visRotateLabel", plain(0.0)));
    } else {
        rows.push(("msvSDContainerRequiredCategories", text_cell("Phase")));
    }
    rows
}

/// Makes a list that runs across a flowchart from right to left say so.
pub(crate) fn run_right_to_left(list: &mut Shape) {
    put_user_rows(list, vec![(LIST_DIRECTION_ROW, plain(1.0))]);
}

/// A list: typed `List`, drawn with nothing, with its direction (0 down the page, 1 across it).
fn bare_list(part: &Part<'_>, role: &'static str, direction: f64) -> Shape {
    let mut shape = made(part, "frame", role, NEITHER);
    drop_user_rows(&mut shape, &[STYLE_ROW, HEADING_ROW]);
    put_user_rows(&mut shape, vec![("msvStructureType", text_cell("List")), (DIRECTION_ROW, plain(direction))]);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("LinePattern"), plain(0.0));
    sheet.cells.insert(CellName::new("FillPattern"), plain(0.0));
    shape
}
