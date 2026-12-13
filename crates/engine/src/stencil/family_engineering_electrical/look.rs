//! **What the electrical engineering family writes on a master besides its figure**: the observed look of each master (its line, text, text block, angle on drop,
//! layout cells and frame, spec fields M6, M8, M12 and M13) and the finisher that puts the facts, the look and the drawing on a master's shape.
//!
//! * Our rule: a figure is drawn in millimetres of the box the master drops at in the drawing's units (the US size where the spec records one, else the metric
//!   one), and written as shares of the box, so that a resize reshapes it; a side of no length (a line drawn as a flat box) takes fixed lengths that follow the drop scale.
//! * Our rule: a master the reference ships as a group is a group of DiaCraft's own members: the figure, the words the picture holds, and last the member
//!   that holds the master's own text (the `.odg` writer's rule for a group's words), to which the group sends typing (`IsTextEditTarget` 0). A two-dimensional master is one
//!   shape; a one-dimensional master is one shape too, whatever the reference's members (no one-dimensional group, the `.odg` rule), and so is a group the spec turns on
//!   drop (the `.odg` writer keeps no turned group).
//! * Our rule: a figure's outlines draw no fill and its solid marks (dots, arrowheads, bars) take the line's colour, so the figure follows a line colour or a
//!   theme as one ink; a one-dimensional master drops with no fill of its own and draws its marks as outlines.
//! * Our rule: the text block sits where the spec places it, its pin on the "Reposition Text" handle where the master has one, and it is at least wide and
//!   tall enough for a short label in the master's text size, so a label does not wrap letter by letter on a small symbol. Where the spec says the text stays level when the
//!   shape turns, `TxtAngle` is the shape's angle turned back.
//! * Our rule: the text a master shows on drop as one inserted field is a field of its `Label` Shape Data row, so the reference designator (C1) shows
//!   under the symbol and follows the row.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Row, RowKey, Rows, Section, Shape, Sheet, Text, TextPart, Value};

use super::kit::{self, Cv};
use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::family_general::figure::{self, E, Facts, Member, UserValue, f, mm as fixed_mm, own_inches};
use crate::stencil::group_master::{Factor, drop_factor};
use crate::stencil::meta::Units;
use crate::stencil::number_text;

/// What a master shows as its text on drop (M6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Words {
    None,
    /// One inserted field: the `Label` row.
    Label,
    Text(&'static str),
}

/// How the spec's public-description check ends for the master's look (M18): the order the looks are built in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Class {
    /// A familiar symbol drawn in its conventional form ((a)), with no check line.
    Conventional,
    /// A public page describes the symbol, and the look follows it.
    Checked,
    /// DiaCraft's own form from first principles: a public page describes the device or the parts of the convention.
    FirstPrinciples,
    /// No public description found: DiaCraft's own composition.
    Own,
}

/// The kinds of the connection points (M7): `Type` 0 inward, 1 outward, 2 both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Kinds {
    Inward,
    Outward,
    Both,
    /// The last this many are inward and outward, the rest inward.
    LastBoth(u8),
}

/// The look the spec observes of a master (M6, M8, M10, M12, M13).
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Look {
    pub line_pt: f64,
    pub line_pattern: u8,
    pub fill_pattern: u8,
    pub text_pt: f64,
    pub words: Words,
    /// The value of the `Label` row, the designator the label field shows on drop.
    pub label: Option<&'static str>,
    /// `HorzAlign`: 0 left, 1 centred, 2 right.
    pub halign: u8,
    /// `VerticalAlign`: 0 top, 1 middle, 2 bottom.
    pub valign: u8,
    pub margins_pt: f64,
    /// The text block: the pin's x and y and the block's width and height, in shares of the box.
    pub block: Option<(f64, f64, f64, f64)>,
    /// The text stays level when the shape turns.
    pub level_text: bool,
    pub lock_text_edit: bool,
    /// The angle the shape drops at, in degrees.
    pub angle_deg: f64,
    pub obj_type: u8,
    pub glue_type: u8,
    /// The words the reference's members show on drop, `None` for a field.
    #[allow(dead_code, reason = "a transcription of the spec that the builders read where the picture holds words")]
    pub member_words: &'static [Option<&'static str>],
    pub kinds: Kinds,
    #[allow(
        dead_code,
        reason = "how the spec's public-description check ends: the order the looks are built in, which the family's tests and report count"
    )]
    pub class: Class,
    pub resize_mode: Option<u8>,
    /// The Shape Data rows the spec reads as hidden.
    pub hidden_rows: &'static [&'static str],
    /// A handle's place on a side of no length, in inches: the handle, the axis (`x` or `y`) and the place.
    pub handles_in: &'static [(u8, &'static str, f64)],
}

/// A master of the family: what its spec records and how it looks.
#[derive(Debug)]
pub(in crate::stencil) struct Ee {
    pub facts: Facts,
    pub look: Look,
}

impl Ee {
    pub(in crate::stencil) fn one_d(&self) -> bool {
        self.facts.one_d()
    }

    /// Whether DiaCraft builds the master as a group: a master the reference ships as a group, but one it turns on drop, which is one shape (the `.odg`
    /// writer keeps no turned group).
    pub(in crate::stencil) fn group(&self) -> bool {
        matches!(self.facts.kind, figure::Kind::Group(_)) && self.look.angle_deg == 0.0
    }

    /// The box the master drops at in `units`, in millimetres: for a one-dimensional master its length and the height its frame reads.
    pub(in crate::stencil) fn box_mm(&self, units: Units) -> (f64, f64) {
        match (units, self.facts.us_in) {
            (Units::Us, Some((w, h, _))) if !self.one_d() => (w * MM_PER_INCH, h * MM_PER_INCH),
            (Units::Us, Some((w, _, _))) => (w * MM_PER_INCH, self.facts.metric_mm.1),
            _ => self.facts.metric_mm,
        }
    }
}

/// The builder table of a stencil: the builder of master `id`, `None` for the placeholder.
pub(in crate::stencil) type Builders = fn(&str) -> Option<fn(&mut Cv)>;

const MM_PER_INCH: f64 = 25.4;

/// A cell of a length in points.
fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// A cell of a plain number.
fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A cell of a text.
fn text(t: &str) -> Cell {
    Cell::constant(Value::from_text(t)).with_unit("STR")
}

/// The `User` row of a value the spec reads (M12): a length in millimetres, inches or points, a boolean or a number; `None` for a text, which [`finish`] writes as a string.
fn user_value(value: &str) -> Option<UserValue> {
    let value = value.trim();
    let length = |n: f64| UserValue::Length(if n == 0.0 { E::N(0.0) } else { f(fixed_mm(n)) });
    if let Some(n) = value.strip_suffix(" mm").and_then(|n| n.trim().parse::<f64>().ok()) {
        return Some(length(n));
    }
    if let Some(n) = value.strip_suffix(" in").and_then(|n| n.trim().parse::<f64>().ok()) {
        return Some(length(n * MM_PER_INCH));
    }
    if let Some(n) = value.strip_suffix(" pt").and_then(|n| n.trim().parse::<f64>().ok()) {
        return Some(length(n / 72.0 * MM_PER_INCH));
    }
    match value {
        "TRUE" => Some(UserValue::Flag(true)),
        "FALSE" => Some(UserValue::Flag(false)),
        _ => value.parse::<f64>().ok().map(|n| UserValue::Number(E::N(n))),
    }
}

/// The row of the master's "Reposition Text" handle, if it has one.
fn text_handle(facts: &Facts, tips: &[&str]) -> Option<String> {
    let at = tips.iter().position(|tip| *tip == "Reposition Text")?;
    Some(facts.handles.get(at).and_then(|h| h.name).map_or_else(|| format!("Row_{}", at + 1), str::to_owned))
}

/// The least width of a text block, in inches, and the share of a line a block's height adds to the text size.
const LEAST_WIDTH_IN: f64 = 0.5;
const LINE: f64 = 1.25;

/// The text block's cells: each cell's name and formula, none for a block that is the whole box.
fn text_block(ee: &Ee, (w_mm, h_mm): (f64, f64), tips: &[&str]) -> Vec<(&'static str, String)> {
    let look = &ee.look;
    let Some((x, y, bw, bh)) = look.block else { return Vec::new() };
    let handle = text_handle(&ee.facts, tips);
    let (w_in, h_in) = (w_mm / MM_PER_INCH, h_mm / MM_PER_INCH);
    let least_h = look.text_pt / 72.0 * LINE + 2.0 * look.margins_pt / 72.0;
    let n = number_text;
    // The least side is held by the formula, not only as the part drops: a part made narrower keeps it (a fixed length, which follows the drop scale).
    // A side of the box of a run is signed, and the spec's share of it is signed with it.
    let side = |of: &str, share: f64, size: f64, least: f64| {
        let least = fixed_mm(least * MM_PER_INCH);
        if size != 0.0 { format!("MAX({of}*{},{least})", n(share)) } else { least }
    };
    let width = side("Width", bw, w_in, LEAST_WIDTH_IN);
    let height = side("Height", bh, h_in, least_h);
    let place = |of: &str, share: f64, size: f64| if size != 0.0 { format!("{of}*{}", n(share)) } else { "0".to_owned() };
    let (pin_x, pin_y) = match handle {
        Some(row) => (format!("Controls.{row}"), format!("Controls.{row}.Y")),
        None => (place("Width", x, w_in), place("Height", y, h_in)),
    };
    let hang = match look.valign {
        0 => "TxtHeight",
        1 => "TxtHeight*0.5",
        _ => "0",
    };
    vec![
        ("TxtPinX", pin_x),
        ("TxtPinY", pin_y),
        ("TxtWidth", width),
        ("TxtHeight", height),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", hang.to_owned()),
    ]
}

const MARGINS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// The member of a group that holds the master's own text: it draws nothing and holds the words, their size, margins and block.
fn text_member(ee: &Ee, block: &[(&'static str, String)]) -> Member {
    let look = &ee.look;
    let mut member = Member::new("Text", vec![kit::unpainted_box()]);
    member.text = match look.words {
        Words::Text(words) => Some(words),
        Words::None | Words::Label => None,
    };
    member.text_height = Some(look.text_pt / 72.0);
    for name in MARGINS {
        member = member.cell(name, points(look.margins_pt));
    }
    for (name, formula) in block {
        // A member reads the group's handles, and a fixed length follows the group's drop scale (the member has none of its own).
        let formula = formula
            .replace("Controls.", &format!("Sheet.{MASTER_SHAPE_ID}!Controls."))
            .replace(drop_factor(Factor::Shape), drop_factor(Factor::Group));
        member = member.cell(name, Cell::with_formula(&formula, None).with_unit("IN"));
    }
    member
}

/// The cells a member takes from the group: its line and the ink of its marks.
fn inked(member: Member, solid: bool) -> Member {
    let g = |cell: &str| Cell::with_formula(&format!("Sheet.{MASTER_SHAPE_ID}!{cell}"), None);
    let member = member
        .cell("LineWeight", g("LineWeight").with_unit("PT"))
        .cell("LineColor", g("LineColor"))
        .cell("LinePattern", g("LinePattern"))
        .cell("FillForegnd", g("LineColor"));
    if solid { member.cell("FillPattern", plain(1.0)) } else { member.cell("FillPattern", plain(0.0)) }
}

/// Builds the master of `ee` on `shape`: the spec's facts and look, and the figure its builder draws.
pub(in crate::stencil) fn finish(ee: &'static Ee, builders: Builders, units: Units, shape: &mut Shape) {
    let look = &ee.look;
    let box_mm = ee.box_mm(units);
    let tips = super::tables::tips(ee.facts.id);
    let mut cv = Cv::new(ee, box_mm);
    match builders(ee.facts.id) {
        Some(build) => build(&mut cv),
        None => kit::placeholder(&mut cv),
    }
    let drawn = cv.finish();
    let mut pen = figure::Pen::new(&ee.facts);
    let solid = drawn.paths.iter().any(|p| p.fill);
    if ee.one_d() {
        // A line drops with no fill of its own.
        pen.number("FillPattern", 0.0);
    } else {
        pen.number(
            "FillPattern",
            if ee.group() {
                f64::from(look.fill_pattern)
            } else if solid {
                1.0
            } else {
                0.0
            },
        );
    }
    pen.line_points(look.line_pt);
    pen.number("LinePattern", f64::from(look.line_pattern.max(1)));
    pen.set("FillForegnd", Cell::with_formula("LineColor", None));
    if look.obj_type != 0 {
        pen.number("ObjType", f64::from(look.obj_type));
    }
    if look.glue_type != 0 {
        pen.number("GlueType", f64::from(look.glue_type));
    }
    if look.lock_text_edit {
        pen.number("LockTextEdit", 1.0);
    }
    if let Some(mode) = look.resize_mode {
        pen.number("ResizeMode", f64::from(mode));
    }
    let mut texts = Vec::new();
    for (name, value) in ee.facts.user {
        match user_value(value) {
            Some(v) => pen.user(name, v),
            None => texts.push((*name, *value)),
        }
    }
    for (at, axis, inches) in look.handles_in {
        let at = usize::from(*at);
        let Some(handle) = ee.facts.handles.get(at) else { continue };
        let (x, y) = if *axis == "x" { (own_inches(*inches), E::H(handle.y)) } else { (E::W(handle.x), own_inches(*inches)) };
        pen.handle_at(at, x, y);
    }
    for (at, x, y) in drawn.points {
        pen.point_at(at, x, y);
    }
    let block = text_block(ee, box_mm, tips);
    let group = ee.group();
    if group {
        let figure_member = inked(Member::new("Figure", drawn.paths), solid);
        pen.member(figure_member);
        for word in drawn.words {
            pen.member(inked(word, false));
        }
        pen.member(text_member(ee, &block));
        pen.number("IsTextEditTarget", 0.0);
    } else {
        pen.paths = drawn.paths;
        pen.text_points(look.text_pt);
        if let Words::Text(words) = look.words {
            pen.words(words);
        }
        for name in MARGINS {
            pen.set(name, points(look.margins_pt));
        }
        for (name, formula) in block {
            pen.length(name, formula);
        }
    }
    figure::apply(pen, shape);
    if group && let Some(last) = shape.children.len().checked_sub(1).and_then(|at| shape.children.get_mut(at)) {
        let member = Arc::make_mut(last);
        if look.words == Words::Label {
            label_field(&mut member.text, Arc::make_mut(&mut member.sheet), look.label.unwrap_or(""), true);
        }
        paragraph(Arc::make_mut(&mut member.sheet), look.halign, look.valign);
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in texts {
        put(sheet, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), text(value));
    }
    prompts(ee, tips, sheet);
    if !group {
        paragraph(sheet, look.halign, look.valign);
    }
    for row in look.hidden_rows {
        put(sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Invisible"), plain(1.0));
    }
    point_kinds(ee, sheet);
    if look.angle_deg != 0.0 {
        put(sheet, &CellAddr::direct("Angle"), plain(look.angle_deg.to_radians()));
    }
    if look.level_text {
        put(sheet, &CellAddr::direct("TxtAngle"), Cell::with_formula("-Angle", None));
    }
    if ee.one_d() {
        figure::frame(&ee.facts, units, shape);
    }
}

/// The text of a member that shows the group's `Label` row: a `Field` row whose value is the row, and the text that shows it.
fn label_field(text_of: &mut Option<Arc<Text>>, sheet: &mut Sheet, shown: &str, in_member: bool) {
    let formula = if in_member { format!("Sheet.{MASTER_SHAPE_ID}!Prop.Label") } else { "Prop.Label".to_owned() };
    let cells = [
        (CellName::new("Value"), Cell::with_formula(&formula, Some(Value::from_text(shown))).with_unit("STR")),
        (CellName::new("Format"), Cell::constant(Value::from_text("")).with_unit("STR")),
        (CellName::new("Type"), plain(0.0)),
    ];
    let row = Arc::new(Row { ix: Some(0), cells: cells.into_iter().collect(), ..Row::default() });
    sheet.remove_sections(|s| s.name.as_str() == "Field");
    sheet.push_section(Arc::new(Section { rows: Rows::from(vec![row]), ..Section::new("Field", None) }));
    *text_of = Some(Arc::new(Text { parts: vec![TextPart::Cp(0), TextPart::Fld { ix: 0, text: Arc::from(shown) }], ..Text::default() }));
}

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// Each control handle's tip (its row's `Prompt`), as the spec reads it (M8).
fn prompts(ee: &Ee, tips: &[&str], sheet: &mut Sheet) {
    for (at, (handle, tip)) in ee.facts.handles.iter().zip(tips).enumerate() {
        let row = handle.name.map_or_else(|| format!("Row_{}", at + 1), str::to_owned);
        put(sheet, &CellAddr::in_row("Control", None, RowKey::name(&row), "Prompt"), text(tip));
    }
}

/// The text's alignment: the first paragraph row's `HorzAlign`, and the block's `VerticalAlign`.
fn paragraph(sheet: &mut Sheet, halign: u8, valign: u8) {
    put(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), plain(f64::from(halign)));
    put(sheet, &CellAddr::direct("VerticalAlign"), plain(f64::from(valign)));
}

/// The kinds of the connection points the spec reads as outward, or inward and outward (M7).
fn point_kinds(ee: &Ee, sheet: &mut Sheet) {
    let count = ee.facts.points.len();
    let kind_of = |at: usize| match ee.look.kinds {
        Kinds::Inward => None,
        Kinds::Outward => Some(1.0),
        Kinds::Both => Some(2.0),
        Kinds::LastBoth(n) => (at >= count.saturating_sub(usize::from(n))).then_some(2.0),
    };
    for at in 0..count {
        if let Some(kind) = kind_of(at) {
            let ix = u32::try_from(at).unwrap_or(u32::MAX);
            put(sheet, &CellAddr::in_row("Connection", None, RowKey::Ix(ix), "Type"), plain(kind));
        }
    }
}
