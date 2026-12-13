//! The one builder of the eleven families (ours): what a master holds besides the generic build, from its facts ([`Org`]) and its family's look ([`super::look`]).
//!
//! * **A position** ([`position_sheet`], which `orgchart::decorate` calls, and [`finish`]) is a **group** (the position group contract): the group holds
//!   the marker `User.DiaCraftOrgPosition`, the five Shape Data fields of M10, the menu of M11 with its flyouts, the connection points of M7 and its own words, the title as a
//!   field of that data (`Prop.Title`; Spacious adds the department), with the text size, alignment, margins and block of M6, the block widened while the picture is hidden
//!   (`IF` formulas on the flag `User.DiaCraftOrgPictureHidden`, which the master holds at 1, as Delete Picture leaves it); its own cells `DisplayMode` 1, `SelectMode` 1 (the census: a first click
//!   selects the position, a second the member), `LockGroup` 1, `LockCalcWH` 1 (ours: the card is no box of its members) and `IsTextEditTarget` 1; and its card. **The name** is the `name` member's own text, the field
//!   `Sheet.5!Prop.Name`, and the `name` member is held by the band, a member that is a group drawing its own figure
//!   (revised 2026-11-30; the nine families other than Outline provisional). Each member, at every depth, holds its part (`User.DiaCraftOrgPart`), takes the band's or the frame's
//!   `Protection` cells and is posed by formulas of the group's size; the `name` member inside the band holds `LockMoveX`, `LockMoveY` and `LockRotate`
//!   and no `LockTextEdit` (the owner's ruling on Q48 (a) of 2026-12-07 unlocks it for typing where the reference types it). The Staff keeps its one line, the name, on the group. **Compact** holds its words on its
//!   `title` and `name` members, the group's own text hidden and `IsTextEditTarget` 0, and no data or menu.
//! * **The team frame, Multiple shapes and Three positions**: one shape each, drawn by the family; the frame shows its title and holds the hidden Theme row.
//! * **A title**: a group of two members, the rule and the words (an `.odg` save takes words on a member: the group's `IsTextEditTarget` is 0).
//! * **A reporting line**: DiaCraft's right-angle connector in the family's line ink.

use std::sync::Arc;

use diacraft_doc::{Cell, Links, Row, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value};

use super::actions::FLYOUT;
use super::data::{FIELDS, THEMES};
use super::look::{self, Design, Drawn, Figure, Fill, Member, Path, Place, Step, X};
use super::spec::{Block, Kind, Look, Org};
use crate::draw::relayout::org_group::PART_ROW;
use crate::draw::relayout::org_picture::HIDDEN_ROW;
use crate::formatting::Rgb;
use crate::stencil::dress::TEXT_FORMAT;
use crate::stencil::hooks::org::{band, name_field, name_on_member, position_text, shown_fields};
use crate::stencil::orgchart::marker_section;
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Units, flagged_section, length, number_text, plain, put, row};

/// The group's own sheet name in its members' formulas: the master's shape is `Sheet.5` (`MASTER_SHAPE_ID`), and a drop writes the instance's `ID` in its place.
const GROUP: &str = "Sheet.5!";

/// A formula of a length, which the build works out.
fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

fn flag(on: bool) -> Cell {
    plain(if on { 1.0 } else { 0.0 })
}

fn colour(c: Rgb) -> Cell {
    Cell::with_formula(&c.formula(), Some(Value::from_text(&c.hex())))
}

fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// The text of a coordinate: `Width*a+Height*b` of the sheet `of` (empty for the shape's own, `Sheet.5!` for the group's), `0` for none.
fn expr_of(of: &str, (w, h): X) -> String {
    let mut text = String::new();
    for (k, name) in [(w, "Width"), (h, "Height")] {
        if k == 0.0 {
            continue;
        }
        if text.is_empty() {
            if k < 0.0 {
                text.push('-');
            }
        } else {
            text.push(if k < 0.0 { '-' } else { '+' });
        }
        text.push_str(of);
        text.push_str(name);
        if k.abs() != 1.0 {
            text.push('*');
            text.push_str(&number_text(k.abs()));
        }
    }
    if text.is_empty() { "0".to_owned() } else { text }
}

fn at_of(of: &str, x: X) -> Cell {
    let text = expr_of(of, x);
    if text == "0" { length(0.0) } else { formula(&text) }
}

fn at(x: X) -> Cell {
    at_of("", x)
}

/// The `Geometry` sections of `paths`, numbered from 0.
fn geometry(paths: &[Path]) -> Vec<Section> {
    paths
        .iter()
        .enumerate()
        .map(|(n, path)| {
            let mut section = flagged_section(u32::try_from(n).unwrap_or(0), path.fill);
            if !path.line {
                put(&mut section.cells, "NoLine", plain(1.0));
            }
            for (k, step) in path.steps.iter().enumerate() {
                let ix = u32::try_from(k).unwrap_or(0).saturating_add(1);
                let made = match step {
                    Step::Move(x, y) => row(ix, Some("MoveTo"), vec![("X", at(*x)), ("Y", at(*y))]),
                    Step::Line(x, y) => row(ix, Some("LineTo"), vec![("X", at(*x)), ("Y", at(*y))]),
                    Step::Arc { to, via } => row(
                        ix,
                        Some("EllipticalArcTo"),
                        vec![("X", at(to.0)), ("Y", at(to.1)), ("A", at(via.0)), ("B", at(via.1)), ("C", plain(0.0)), ("D", plain(1.0))],
                    ),
                    Step::Ellipse { centre, right, top } => row(
                        ix,
                        Some("Ellipse"),
                        vec![("X", at(centre.0)), ("Y", at(centre.1)), ("A", at(right.0)), ("B", at(right.1)), ("C", at(top.0)), ("D", at(top.1))],
                    ),
                };
                section.append_row(made);
            }
            section
        })
        .collect()
}

/// Puts what `drawn` paints on a sheet: its paths (instead of the build's), its fill, line and shadow.
fn paint(drawn: &Drawn, sheet: &mut Sheet) {
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    for (n, section) in geometry(&drawn.paths).into_iter().enumerate() {
        sheet.insert_section(n, Arc::new(section));
    }
    let cells = &mut sheet.cells;
    match &drawn.fill {
        Fill::None => put(cells, "FillPattern", plain(0.0)),
        Fill::Solid(c) => {
            put(cells, "FillPattern", plain(1.0));
            put(cells, "FillForegnd", colour(*c));
        }
    }
    match drawn.line {
        Some((ink, pt, pattern)) => {
            put(cells, "LineColor", colour(ink));
            put(cells, "LineWeight", length(pt / 72.0));
            put(cells, "LinePattern", plain(f64::from(pattern)));
        }
        None => put(cells, "LinePattern", plain(0.0)),
    }
    if let Some((ink, offset)) = drawn.shadow {
        put(cells, "ShdwPattern", plain(1.0));
        put(cells, "ShdwForegnd", colour(ink));
        put(cells, "ShdwForegndTrans", plain(0.0));
        put(cells, "ShapeShdwType", plain(1.0));
        // A shadow's offset is a length on paper: the page's scale divided out, so the raised face looks the same at every drawing scale.
        let paper = "ThePage!PageScale/ThePage!DrawingScale";
        put(cells, "ShapeShdwOffsetX", formula(&format!("Height*{}*{paper}", number_text(offset))));
        put(cells, "ShapeShdwOffsetY", formula(&format!("-Height*{}*{paper}", number_text(offset))));
        put(cells, "ShapeShdwBlur", plain(0.0));
        put(cells, "ShapeShdwScaleFactor", plain(1.0));
    }
}

/// The text block, the alignment and the margins of M6.
fn text_cells(org: &Org, sheet: &mut Sheet) {
    let cells = &mut sheet.cells;
    put(cells, "VerticalAlign", plain(f64::from(org.align.1)));
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(org.margins) {
        put(cells, name, points(pt));
    }
    if let Some(Block { w, h, x, y, loc }) = org.block {
        let share = |of: &str, k: f64| if k == 1.0 { of.to_owned() } else { format!("{of}*{}", number_text(k)) };
        put(cells, "TxtWidth", formula(&share("Width", w)));
        put(cells, "TxtHeight", formula(&share("Height", h)));
        put(cells, "TxtPinX", formula(&share("Width", x)));
        put(cells, "TxtPinY", formula(&share("Height", y)));
        put(cells, "TxtLocPinX", formula(&share("TxtWidth", loc.0)));
        put(cells, "TxtLocPinY", formula(&share("TxtHeight", loc.1)));
    }
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(row(0, None, vec![("HorzAlign", plain(f64::from(org.align.0)))]));
    sheet.remove_sections(|s| s.name.as_str() == "Paragraph");
    sheet.insert_section(usize::MAX, Arc::new(paragraph));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a position's words and data

fn named(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut made = Row { name: Some(Arc::from(name)), ..Row::default() };
    for (cell, value) in cells {
        put(&mut made.cells, cell, value);
    }
    Arc::new(made)
}

/// The `Property` section of a position: the five fields of M10 in order.
fn property_section() -> Section {
    let mut section = Section::new("Property", None);
    for (i, f) in FIELDS.iter().enumerate() {
        section.append_row(named(
            f.row,
            vec![
                ("Value", string(f.value)),
                ("Label", string(f.label)),
                ("Prompt", string(f.prompt)),
                ("Type", plain(0.0)),
                ("Format", string("")),
                ("SortKey", string(&format!("{:04}", i + 1))),
                ("Invisible", plain(0.0)),
                ("Verify", plain(0.0)),
                ("Calendar", plain(0.0)),
            ],
        ));
    }
    section
}

/// The `Field` section: each field the words show, the value of its Shape Data.
fn field_section(org: &Org) -> Section {
    let mut section = Section::new("Field", None);
    for (ix, (text, shown)) in shown_fields(org.look, org.kind).into_iter().enumerate() {
        let ix = u32::try_from(ix).unwrap_or(0);
        section.append_row(row(
            ix,
            None,
            vec![
                ("Value", Cell::with_formula(&text, Some(Value::from_text(&shown))).with_unit("STR")),
                // The picture of a text: the text as it is (`FIELDPICTURE(37)`).
                ("Format", string(TEXT_FORMAT)),
                ("Type", plain(0.0)),
            ],
        ));
    }
    section
}

/// The `Character` section of the group: where the name is the `name` member's, the title (and Spacious's department) in one run at the size of M6 in the family's second ink;
/// else the name bold in the first ink and a second row for the lines below.
fn character_section(org: &Org, inks: (Rgb, Rgb)) -> Section {
    let mut section = Section::new("Character", None);
    if name_on_member(org.look, org.kind) {
        section.append_row(row(0, None, vec![("Size", length(org.text_pt / 72.0)), ("Style", plain(0.0)), ("Color", colour(inks.1))]));
        return section;
    }
    section.append_row(row(0, None, vec![("Size", length(org.text_pt / 72.0)), ("Style", plain(1.0)), ("Color", colour(inks.0))]));
    section.append_row(row(1, None, vec![("Size", length(org.text_pt / 72.0)), ("Style", plain(0.0)), ("Color", colour(inks.1))]));
    section
}

/// What a position's master holds on its group besides its figure (`orgchart::decorate`): its Shape Data, its fields and their formats, its marker, and its words.
pub(in crate::stencil) fn position_sheet(spec: &MasterSpec, org: &Org, sheet: &mut Sheet) -> Text {
    let design = look::position(org.look, org.kind, (spec.width, spec.height));
    // Owner 2026-11-25: a position is a shape people join, so a route goes round one dropped on it.
    put(&mut sheet.cells, "ObjType", plain(1.0));
    if org.look == Look::Compact {
        // The group's own word is hidden; the lines are the members'.
        put(&mut sheet.cells, "HideText", plain(1.0));
        sheet.insert_section(usize::MAX, Arc::new(character_section(org, design.card.text)));
    } else {
        sheet.insert_section(usize::MAX, Arc::new(property_section()));
        sheet.insert_section(usize::MAX, Arc::new(field_section(org)));
        sheet.insert_section(usize::MAX, Arc::new(character_section(org, design.card.text)));
    }
    let mut user = marker_section(org.kind.word().unwrap_or("Position"));
    if org.look != Look::Compact {
        // The flag Hide Picture writes, which the group's text block, the `name` member's and the frame read. The master holds it at 1, as Delete Picture leaves it: a
        // card with no picture gives its words the card, centred (the owner's ruling of 2026-12-08, against the reference's "No picture" layout, which keeps the words beside the empty
        // place of a picture); Insert Picture writes 0 first, and the words move beside the picture.
        user.append_row(named(HIDDEN_ROW, vec![("Value", plain(1.0))]));
    }
    sheet.insert_section(usize::MAX, Arc::new(user));
    position_text(org.look, org.kind)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a position's members

/// The `User` section of a member: its part.
pub(in crate::stencil) fn part_section(part: &str) -> Section {
    let mut section = Section::new("User", None);
    section.append_row(named(PART_ROW, vec![("Value", string(part))]));
    section
}

/// The member box of a figure, in the member's own `Width` and `Height`.
fn figure_path(figure: Figure, fill: bool, line: bool) -> Path {
    let (w, h, o) = ((1.0, 0.0), (0.0, 1.0), (0.0, 0.0));
    match figure {
        Figure::Rect => Path { fill, line, steps: vec![Step::Move(o, o), Step::Line(w, o), Step::Line(w, h), Step::Line(o, h), Step::Line(o, o)] },
        Figure::Ellipse => {
            Path { fill, line, steps: vec![Step::Ellipse { centre: ((0.5, 0.0), (0.0, 0.5)), right: (w, (0.0, 0.5)), top: ((0.5, 0.0), h) }] }
        }
        Figure::Rounded(r) => look::rounded(r, fill, line),
    }
}

/// The height of the Raised family's highlight strip, a share of the group's.
const STRIP: f64 = 0.08;

/// The `PinY` of the Raised family's highlight strip, in the group's terms: it stands where the group's control handle says, in the upper or the lower band of the face, so that it
/// never covers the words (ORS M8, M18). `None` for any other member.
fn strip_pin(member: &Member, org: &Org) -> Option<String> {
    (member.part == "look" && org.handle.is_some()).then(|| {
        let y = format!("{GROUP}Controls.MultiFormat.Y");
        format!("IF({y}>{GROUP}Height*0.5,MAX({GROUP}Height*0.8,MIN({GROUP}Height*0.92,{y})),MIN({GROUP}Height*0.2,MAX({GROUP}Height*0.08,{y})))")
    })
}

/// The lower left corner of a member in the group's box, as two expressions of the group's size (`Sheet.5!`): what a member it holds subtracts from its own pose (each
/// parent's `PinX-LocPinX`), written in the group's terms so that the member's formulas name no sheet but the group's.
fn corner(member: &Member, org: &Org) -> (String, String) {
    let (x0, y0, _, _) = member.region;
    let bottom = strip_pin(member, org).map_or_else(|| expr_of(GROUP, y0), |pin| format!("({pin})-{GROUP}Height*{}", number_text(STRIP * 0.5)));
    (expr_of(GROUP, x0), bottom)
}

/// A member of a position group: its pose tied to the group's size, its figure, fill and line, its part row, and on a Compact card its words. `first` is the group's
/// first direct member, M4's member 1 (the band, the box); on Stack it also holds `LockTextEdit` 1.
fn position_member(id: u32, member: &Member, org: &Org, first: bool) -> Shape {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let (x0, y0, x1, y1) = member.region;
    let mid = |a: X, b: X| ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
    let span = |a: X, b: X| (b.0 - a.0, b.1 - a.1);
    let (mut pin_y, mut height) = (at_of(GROUP, mid(y0, y1)), at_of(GROUP, span(y0, y1)));
    if let Some(strip) = strip_pin(member, org) {
        pin_y = formula(&strip);
        height = formula(&format!("{GROUP}Height*{}", number_text(STRIP)));
    }
    for (name, cell) in [("PinX", at_of(GROUP, mid(x0, x1))), ("PinY", pin_y), ("Width", at_of(GROUP, span(x0, x1))), ("Height", height)] {
        put(&mut sheet.cells, name, cell);
    }
    put(&mut sheet.cells, "LocPinX", formula("Width*0.5"));
    put(&mut sheet.cells, "LocPinY", formula("Height*0.5"));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(&mut sheet.cells, flat, plain(0.0));
    }
    let has_figure = member.fill.is_some() || member.line.is_some();
    let drawn = Drawn {
        paths: vec![figure_path(member.figure, member.fill.is_some(), member.line.is_some())],
        fill: member.fill.map_or(Fill::None, Fill::Solid),
        line: member.line.map(|(ink, pt)| (ink, pt, 1)),
        shadow: None,
        text: (Rgb(0, 0, 0), Rgb(0, 0, 0)),
    };
    paint(&drawn, &mut sheet);
    if !has_figure {
        // A member of words alone paints nothing, and its box keeps an `.odg` save from writing a placeholder.
        put(&mut sheet.cells, "FillPattern", plain(0.0));
    }
    if member.part == "frame" {
        picture_member(&mut sheet, member, org.look == Look::Round);
        // The picture member takes no typing and no formatting given to the group, and has no move lock.
        locks(&mut sheet, &["LockTextEdit", "LockFromGroupFormat"]);
    } else {
        // The band cannot be resized, moved, rotated or deleted on its own and keeps its proportions; the other families' direct members take the band's locks
        // (provisional). Stack's first member, M4's member 1 (the box), also holds `LockTextEdit` 1.
        locks(&mut sheet, &MEMBER_LOCKS);
        if org.look == Look::Stack && first {
            locks(&mut sheet, &["LockTextEdit"]);
        }
    }
    sheet.insert_section(usize::MAX, Arc::new(part_section(member.part)));
    let mut text = None;
    if let Some(words) = &member.words {
        put(&mut sheet.cells, "VerticalAlign", plain(1.0));
        for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
            put(&mut sheet.cells, name, points(0.0));
        }
        let mut characters = Section::new("Character", None);
        characters.append_row(row(0, None, vec![("Size", length(words.pt / 72.0)), ("Style", flag(words.bold)), ("Color", colour(words.ink))]));
        sheet.insert_section(usize::MAX, Arc::new(characters));
        let mut paragraph = Section::new("Paragraph", None);
        // Centred and middle.
        paragraph.append_row(row(0, None, vec![("HorzAlign", plain(1.0))]));
        sheet.insert_section(usize::MAX, Arc::new(paragraph));
        text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words.text))], ..Text::default() }));
    }
    let name: Arc<str> = Arc::from(member.part);
    Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), text, ..Shape::new(id) }
}

/// Makes a position's master shape its group: the card, the members, the group's own cells.
fn position(spec: &MasterSpec, org: &Org, shape: &mut Shape) {
    let design: Design = look::position(org.look, org.kind, (spec.width, spec.height));
    let place = look::place(org.look, org.kind, (spec.width, spec.height));
    let band = band(org.look, org.kind);
    // The members' `ID`s in pre-order: the band, then the `name` member it holds, then the next member.
    let mut next = MASTER_SHAPE_ID + 1;
    let mut members: Vec<Arc<Shape>> = Vec::with_capacity(design.members.len());
    for (n, member) in design.members.iter().enumerate() {
        let id = next;
        next += 1;
        let mut made = position_member(id, member, org, n == 0);
        if band == Some(n) {
            let mut at = corner(member, org);
            if let Some((across, _)) = place.rule {
                at.0 = rule_across(&mut made, member, across);
            }
            let name = name_member(next, &at, org, &place, design.card.text.0);
            next += 1;
            band_group(&mut made, name);
        } else if let (Some((across, _)), Kind::Staff, 0) = (place.rule, org.kind, n) {
            // The Staff's rule, its first member, runs under its words as the band's does.
            rule_across(&mut made, member, across);
        }
        members.push(Arc::new(made));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    paint(&design.card, sheet);
    text_cells(org, sheet);
    if org.look != Look::Compact {
        position_words(org, &place, sheet, "");
    }
    let compact = org.look == Look::Compact;
    // `LockCalcWH` 1 (ours): the card is the group's own figure, which its members do not fill, so an edit of a member (a field of the name refreshed) never refits the group to
    // its members' box (leaves such a group as it is).
    for (name, value) in
        [("DisplayMode", 1.0), ("SelectMode", 1.0), ("LockGroup", 1.0), ("LockCalcWH", 1.0), ("IsTextEditTarget", if compact { 0.0 } else { 1.0 })]
    {
        put(&mut sheet.cells, name, plain(value));
    }
    mark_rows(sheet, "Actions", &FLYOUT, "FlyoutChild", &plain(1.0).with_unit("BOOL"));
    if let Some(place) = org.handle {
        sheet.insert_section(usize::MAX, Arc::new(handle_section(place)));
    }
    match org.look {
        Look::Round => locks(sheet, &["LockAspect"]),
        Look::Compact => locks(sheet, &["LockWidth", "LockHeight", "LockRotate"]),
        _ => {}
    }
    *shape = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(members), ..shape.clone() };
}

/// `LockMoveX`, `LockMoveY` and `LockRotate` 1 on the `name` member inside the band. The name holds no `LockTextEdit`: the owner's ruling on Q48 (a) of 2026-12-07
/// unlocks it for typing where the reference types it. The cells only; what a move or a text edit does with them is the engine's.
fn inner_band_locks(sheet: &mut Sheet) {
    locks(sheet, &["LockMoveX", "LockMoveY", "LockRotate"]);
}

/// The locks of the band and of every direct member but the picture member (the other nine families provisional). The cells only: what DiaCraft enforces of
/// them is the owner's table.
const MEMBER_LOCKS: [&str; 7] = ["LockWidth", "LockHeight", "LockAspect", "LockMoveX", "LockMoveY", "LockRotate", "LockDelete"];

/// The picture member (revised 2026-11-30): it draws no frame (its `Geometry` hidden in every state), its picture box is its own box, and while
/// the group's flag `User.DiaCraftOrgPictureHidden` is 1 (Hide and Delete) it is 0 by 0. `keep_pin` is Round, whose member stays where it stands (its `PinX`, `PinY` and `LocPinY`
/// kept); the other nine move to `PinX` 0 and `PinY` half the card's height (the eight provisional). Back at its place when the flag is 0.
fn picture_member(sheet: &mut Sheet, member: &Member, keep_pin: bool) {
    for held in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Geometry") {
        put(&mut Arc::make_mut(held).cells, "NoShow", plain(1.0));
    }
    let (x0, y0, x1, y1) = member.region;
    let mid = |a: X, b: X| ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
    let span = |a: X, b: X| (b.0 - a.0, b.1 - a.1);
    let flag = format!("{GROUP}User.{HIDDEN_ROW}");
    let half = format!("{GROUP}Height*0.5");
    let shown_height = expr_of(GROUP, span(y0, y1));
    for (name, hidden, shown) in [("Width", "0", expr_of(GROUP, span(x0, x1))), ("Height", "0", shown_height.clone())] {
        put(&mut sheet.cells, name, formula(&format!("IF({flag}=1,{hidden},{shown})")));
    }
    if keep_pin {
        // The pin and the local pin's Y are kept. `LocPinY` carries the shown height, not the member's own, which is 0 while hidden.
        put(&mut sheet.cells, "LocPinY", formula(&format!("({shown_height})*0.5")));
    } else {
        for (name, hidden, shown) in [
            ("PinX", "0", expr_of(GROUP, mid(x0, x1))),
            ("PinY", half.as_str(), expr_of(GROUP, mid(y0, y1))),
            ("LocPinY", "0", "Height*0.5".to_owned()),
        ] {
            put(&mut sheet.cells, name, formula(&format!("IF({flag}=1,{hidden},{shown})")));
        }
    }
    for (name, cell) in [("ImgOffsetX", length(0.0)), ("ImgOffsetY", length(0.0)), ("ImgWidth", formula("Width")), ("ImgHeight", formula("Height"))] {
        put(&mut sheet.cells, name, cell);
    }
}

/// The Hide rule on the text block of a sheet: `TxtPinX`, `TxtWidth` and `TxtLocPinX` are `IF(<flag>=1,<the words' span>,<the block as it is>)`, `flag` the reference of the
/// group's `User.DiaCraftOrgPictureHidden` (its own on the group, `Sheet.5!` on a member). The span is the family's while the card shows no picture ([`Place::wide`]):
/// the whole width, or the width less a side panel, read through `of` (the sheet whose `Width` and `Height` it is: `""` the group's own, `Sheet.5!` from a member). A cell the sheet
/// does not hold is left.
fn hide_rule(sheet: &mut Sheet, flag: &str, wide: (X, X), of: &str) {
    let (pin, width) = if wide == ((0.0, 0.0), (1.0, 0.0)) {
        ("Width*0.5".to_owned(), "Width".to_owned())
    } else {
        let (l, r) = wide;
        (expr_of(of, ((l.0 + r.0) * 0.5, (l.1 + r.1) * 0.5)), expr_of(of, (r.0 - l.0, r.1 - l.1)))
    };
    for (name, wide) in [("TxtPinX", pin), ("TxtWidth", width), ("TxtLocPinX", "TxtWidth*0.5".to_owned())] {
        let Some(shown) = sheet.cells.get(&diacraft_doc::CellName::new(name)).and_then(|c| c.formula.text()).map(str::to_owned) else { continue };
        put(&mut sheet.cells, name, formula(&format!("IF({flag}=1,{wide},{shown})")));
    }
}

/// The block of a position's words across the card beside a shown picture: M6's block, its edges brought in where the family's own drawing ends the words sooner
/// ([`Place::beside`]), read through `of` as in [`hide_rule`]. → the `TxtPinX`, `TxtWidth` and `TxtLocPinX` formulas: M6's own where nothing is brought in.
fn beside_block(block: &Block, beside: (Option<X>, Option<X>), of: &str) -> [String; 3] {
    let share = |name: &str, k: f64| if k == 1.0 { name.to_owned() } else { format!("{name}*{}", number_text(k)) };
    if beside == (None, None) {
        return [share("Width", block.x), share("Width", block.w), share("TxtWidth", block.loc.0)];
    }
    let left = block.x - block.loc.0 * block.w;
    let edge = |at: f64, bound: Option<X>, most: &str| {
        let own = expr_of(of, (at, 0.0));
        bound.map_or_else(|| own.clone(), |b| format!("{most}({own},{})", expr_of(of, b)))
    };
    let (l, r) = (edge(left, beside.0, "MAX"), edge(left + block.w, beside.1, "MIN"));
    let width = format!("MAX({r}-({l}),0)");
    [l, width, "TxtWidth*0".to_owned()]
}

/// The words of a position's group or of its `name` member: the block beside a shown picture ([`beside_block`]), widened to the family's span while the card
/// shows none ([`hide_rule`]), and **centred while widened** (the owner's ruling of 2026-12-08: a card with no picture centres its words, against the reference's "No picture" layout),
/// M6's alignment beside a picture. On the group of a position with a `name` member, the title's block stands on the name's line, two lines high, its words at its foot, so a title of two
/// lines grows upward and never over the name. `of` is `""` on the group and `Sheet.5!` on the `name` member.
fn position_words(org: &Org, place: &Place, sheet: &mut Sheet, of: &str) {
    if let Some(block) = org.block {
        let [pin, width, loc] = beside_block(&block, place.beside, of);
        for (name, text) in [("TxtPinX", pin), ("TxtWidth", width), ("TxtLocPinX", loc)] {
            put(&mut sheet.cells, name, formula(&text));
        }
    }
    let share = |k: f64| format!("Height*{}", number_text(k));
    if of.is_empty() && name_on_member(org.look, org.kind) {
        let (bottom, top) = place.title;
        put(&mut sheet.cells, "VerticalAlign", plain(2.0));
        put(&mut sheet.cells, "TxtHeight", formula(&share(top - bottom)));
        put(&mut sheet.cells, "TxtPinY", formula(&share(bottom)));
        put(&mut sheet.cells, "TxtLocPinY", formula("TxtHeight*0"));
    } else if of.is_empty() && org.kind == Kind::Staff && org.look != Look::Compact {
        // The Staff's one line in the middle of its card, clear of the family's bars and strips and above a rule.
        let (bottom, top) = place.name;
        put(&mut sheet.cells, "VerticalAlign", plain(1.0));
        put(&mut sheet.cells, "TxtHeight", formula(&share(top - bottom)));
        put(&mut sheet.cells, "TxtPinY", formula(&share(bottom)));
        put(&mut sheet.cells, "TxtLocPinY", formula("TxtHeight*0"));
    }
    let flag = format!("{of}User.{HIDDEN_ROW}");
    hide_rule(sheet, &flag, place.wide, of);
    if org.align.0 != 1 {
        let centred = Cell::with_formula(&format!("IF({flag}=1,1,{})", org.align.0), Some(Value::from_text("1")));
        for held in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Paragraph") {
            for one in Arc::make_mut(held).rows.iter_mut() {
                put(&mut Arc::make_mut(one).cells, "HorzAlign", centred.clone());
            }
        }
    }
}

/// The rule under the name of a family that draws one: beside a shown picture it stands where [`look::position`] draws it, and while the card shows none it runs across
/// `across` (shares of the width), under the centred words. Writes the band's `PinX` and `Width` and → its left edge in the group, which the `name` member it holds subtracts.
fn rule_across(band: &mut Shape, member: &Member, across: (f64, f64)) -> String {
    let flag = format!("{GROUP}User.{HIDDEN_ROW}");
    let (x0, _, x1, _) = member.region;
    let wide = |k: f64| expr_of(GROUP, (k, 0.0));
    // A cell the same in both states is the one expression.
    let either = |wide: String, shown: X| {
        let shown = expr_of(GROUP, shown);
        if wide == shown { wide } else { format!("IF({flag}=1,{wide},{shown})") }
    };
    let sheet = Arc::make_mut(&mut band.sheet);
    put(&mut sheet.cells, "PinX", formula(&either(wide((across.0 + across.1) * 0.5), ((x0.0 + x1.0) * 0.5, (x0.1 + x1.1) * 0.5))));
    put(&mut sheet.cells, "Width", formula(&either(wide(across.1 - across.0), (x1.0 - x0.0, x1.1 - x0.1))));
    either(wide(across.0), x0)
}

/// Makes the band member a group that draws its own figure behind the `name` member it holds (revised 2026-11-30: Belt's Sheet.2): `DisplayMode` 1, a first click on
/// it then a second on its member (`SelectMode` 1), and no words of its own (`IsTextEditTarget` 0, the name being its member's).
fn band_group(band: &mut Shape, name: Shape) {
    let sheet = Arc::make_mut(&mut band.sheet);
    for (cell, value) in [("DisplayMode", 1.0), ("SelectMode", 1.0), ("IsTextEditTarget", 0.0)] {
        put(&mut sheet.cells, cell, plain(value));
    }
    *band = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(vec![Arc::new(name)]), ..band.clone() };
}

/// The `name` member `id`, held by the band whose lower left corner in the group is `band`: words only, across the card's whole width and one line high,
/// on the name's line under the title's block ([`Place::name`]), posed by the group's size less the band's place in the group; its text the field
/// `Sheet.5!Prop.Name` in bold in the family's first ink; its text block the group's in width, widened by the same Hide rule (provisional). Its formulas name the group's
/// sheet only: a reference to the band's would make every recalculation map each instance's members.
fn name_member(id: u32, band: &(String, String), org: &Org, place: &Place, ink: Rgb) -> Shape {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    // The name's line, just below the title's block.
    let (y0, y1) = place.name;
    let less = |at: String, by: &str| if by == "0" { at } else { format!("{at}-({by})") };
    let cells = [
        ("PinX", less(format!("{GROUP}Width*0.5"), &band.0)),
        ("PinY", less(format!("{GROUP}Height*{}", number_text((y0 + y1) * 0.5)), &band.1)),
        ("Width", format!("{GROUP}Width")),
        ("Height", format!("{GROUP}Height*{}", number_text(y1 - y0))),
        ("LocPinX", "Width*0.5".to_owned()),
        ("LocPinY", "Height*0.5".to_owned()),
    ];
    for (name, text) in cells {
        put(&mut sheet.cells, name, formula(&text));
    }
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(&mut sheet.cells, flat, plain(0.0));
    }
    let blank = Drawn { paths: vec![figure_path(Figure::Rect, false, false)], fill: Fill::None, line: None, shadow: None, text: (ink, ink) };
    paint(&blank, &mut sheet);
    put(&mut sheet.cells, "FillPattern", plain(0.0));
    // The words: one line in the width of the group's block, the whole width while the picture is hidden.
    put(&mut sheet.cells, "VerticalAlign", plain(1.0));
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(org.margins) {
        put(&mut sheet.cells, name, points(pt));
    }
    for (name, text) in [("TxtHeight", "Height"), ("TxtPinY", "Height*0.5"), ("TxtLocPinY", "TxtHeight*0.5")] {
        put(&mut sheet.cells, name, formula(text));
    }
    let mut characters = Section::new("Character", None);
    characters.append_row(row(0, None, vec![("Size", length(org.text_pt / 72.0)), ("Style", plain(1.0)), ("Color", colour(ink))]));
    sheet.insert_section(usize::MAX, Arc::new(characters));
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(row(0, None, vec![("HorzAlign", plain(f64::from(org.align.0)))]));
    sheet.insert_section(usize::MAX, Arc::new(paragraph));
    // The words in the group's width, beside a picture and widened while the card shows none.
    position_words(org, place, &mut sheet, GROUP);
    let (field, shown) = name_field(org.kind, GROUP);
    let mut fields = Section::new("Field", None);
    fields.append_row(row(
        0,
        None,
        vec![
            ("Value", Cell::with_formula(&field, Some(Value::from_text(&shown))).with_unit("STR")),
            ("Format", string(TEXT_FORMAT)),
            ("Type", plain(0.0)),
        ],
    ));
    sheet.insert_section(usize::MAX, Arc::new(fields));
    inner_band_locks(&mut sheet);
    sheet.insert_section(usize::MAX, Arc::new(part_section("name")));
    let text = Text { parts: vec![TextPart::Cp(0), TextPart::Fld { ix: 0, text: Arc::from(shown.as_str()) }], ..Text::default() };
    let name: Arc<str> = Arc::from("name");
    Shape {
        id,
        name: Some(Arc::clone(&name)),
        name_u: Some(name),
        kind: ShapeType::Shape,
        sheet: Arc::new(sheet),
        text: Some(Arc::new(text)),
        ..Shape::new(id)
    }
}

/// Puts `cell` in the named `rows` of a section of the sheet.
fn mark_rows(sheet: &mut Sheet, section: &str, rows: &[&str], cell: &str, value: &Cell) {
    for held in sheet.sections.iter_mut().filter(|s| s.name.as_str() == section) {
        let held = Arc::make_mut(held);
        for one in held.rows.iter_mut() {
            if one.name.as_deref().is_some_and(|n| rows.contains(&n)) {
                put(&mut Arc::make_mut(one).cells, cell, value.clone());
            }
        }
    }
}

/// The `Control` section of the Raised family's position: one handle, which sets the place of the highlight strip (ORS M8, M18). What its drag does in the reference was not seen.
fn handle_section((x, y): (f64, f64)) -> Section {
    let mut handle = Row { name: Some(Arc::from("MultiFormat")), ..Row::default() };
    for (cell, value) in [
        ("X", formula(&format!("Width*{}", number_text(x)))),
        ("Y", formula(&format!("Height*{}", number_text(y)))),
        ("XDyn", formula("Controls.MultiFormat")),
        ("YDyn", formula("Controls.MultiFormat.Y")),
        ("XCon", plain(0.0)),
        ("YCon", plain(0.0)),
        ("CanGlue", plain(1.0)),
        ("Prompt", string("")),
    ] {
        put(&mut handle.cells, cell, value);
    }
    let mut section = Section::new("Control", None);
    section.append_row(Arc::new(handle));
    section
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the other masters

/// The hidden Theme row of the team frame and the titles: DiaCraft's own style names (M12, "Ours").
fn theme_section() -> Section {
    let mut section = Section::new("Property", None);
    section.append_row(named(
        "Theme",
        vec![
            ("Value", string("Simple")),
            ("Label", string("Theme")),
            ("Prompt", string("The frame's or the title's style")),
            ("Type", plain(1.0)),
            ("Format", string(THEMES)),
            ("SortKey", string("")),
            ("Invisible", plain(1.0)),
            ("Verify", plain(0.0)),
            ("Calendar", plain(0.0)),
        ],
    ));
    section
}

/// The `Character` section of one size and ink, for a shape whose words are one run.
fn one_run(pt: f64, ink: Rgb) -> Section {
    let mut section = Section::new("Character", None);
    section.append_row(row(0, None, vec![("Size", length(pt / 72.0)), ("Color", colour(ink))]));
    section
}

fn locks(sheet: &mut Sheet, names: &[&str]) {
    for name in names {
        put(&mut sheet.cells, name, plain(1.0));
    }
}

/// A member of a title: the group's whole box, painting what `drawn` says, with the words `text` when it holds them.
fn title_member(id: u32, drawn: &Drawn, words: Option<(Text, Section, &Org)>) -> Shape {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, text) in [("PinX", "Sheet.5!Width*0.5"), ("PinY", "Sheet.5!Height*0.5"), ("Width", "Sheet.5!Width"), ("Height", "Sheet.5!Height")] {
        put(&mut sheet.cells, name, formula(&format!("GUARD({text})")));
    }
    put(&mut sheet.cells, "LocPinX", formula("Width*0.5"));
    put(&mut sheet.cells, "LocPinY", formula("Height*0.5"));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(&mut sheet.cells, flat, plain(0.0));
    }
    paint(drawn, &mut sheet);
    let mut text = None;
    if let Some((words, fields, org)) = words {
        text_cells(org, &mut sheet);
        sheet.insert_section(usize::MAX, Arc::new(one_run(org.text_pt, look::line_ink(org.look))));
        if !fields.rows.is_empty() {
            sheet.insert_section(usize::MAX, Arc::new(fields));
        }
        text = Some(Arc::new(words));
    }
    let name: Arc<str> = Arc::from(if text.is_some() { "Text" } else { "Rule" });
    Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), text, ..Shape::new(id) }
}

fn box_steps() -> Vec<Step> {
    vec![
        Step::Move((0.0, 0.0), (0.0, 0.0)),
        Step::Line((1.0, 0.0), (0.0, 0.0)),
        Step::Line((1.0, 0.0), (0.0, 1.0)),
        Step::Line((0.0, 0.0), (0.0, 1.0)),
        Step::Line((0.0, 0.0), (0.0, 0.0)),
    ]
}

/// A title: a group of the rule and the words, the words on the last member (the brief's trap for an `.odg` save).
fn title(org: &Org, shape: &mut Shape) {
    let mut fields = Section::new("Field", None);
    let mut parts = vec![TextPart::Chars(Arc::from("Company Name\n"))];
    if org.kind == Kind::TitleDate {
        fields.append_row(row(
            0,
            None,
            vec![("Value", Cell::with_formula("NOW()", Some(Value::from_text("0")))), ("Format", string("{<202>}")), ("Type", plain(5.0))],
        ));
        parts.push(TextPart::Fld { ix: 0, text: Arc::from("") });
    } else {
        parts.push(TextPart::Chars(Arc::from("Department Name")));
    }
    let words = Text { parts, ..Text::default() };
    let blank = Drawn {
        paths: vec![Path { fill: false, line: false, steps: box_steps() }],
        fill: Fill::None,
        line: None,
        shadow: None,
        text: (Rgb(0, 0, 0), Rgb(0, 0, 0)),
    };
    let rule = title_member(MASTER_SHAPE_ID + 1, &look::title_rule(org.look), None);
    let words = title_member(MASTER_SHAPE_ID + 2, &blank, Some((words, fields, org)));
    let sheet = Arc::make_mut(&mut shape.sheet);
    paint(&blank, sheet);
    put(&mut sheet.cells, "IsTextEditTarget", plain(0.0));
    locks(sheet, &["LockGroup"]);
    sheet.insert_section(usize::MAX, Arc::new(theme_section()));
    sheet.remove_sections(|s| matches!(s.name.as_str(), "Character" | "Paragraph"));
    *shape = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(vec![Arc::new(rule), Arc::new(words)]), text: None, ..shape.clone() };
}

/// The finisher of the family (`family::Family::finish`): what a master's shape holds besides the generic build and `orgchart::decorate`.
pub(super) fn finish(spec: &MasterSpec, org: &Org, _units: Units, shape: &mut Shape) {
    match org.kind {
        Kind::Title | Kind::TitleDate => title(org, shape),
        Kind::DynamicConnector | Kind::DottedLineReport | Kind::DirectAdditionalManager => {
            let sheet = Arc::make_mut(&mut shape.sheet);
            put(&mut sheet.cells, "LineColor", colour(look::line_ink(org.look)));
            locks(sheet, &["LockHeight"]);
            put(&mut sheet.cells, "VerticalAlign", plain(f64::from(org.align.1)));
            for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(org.margins) {
                put(&mut sheet.cells, name, points(pt));
            }
            sheet.remove_sections(|s| matches!(s.name.as_str(), "Character" | "Paragraph"));
            sheet.insert_section(usize::MAX, Arc::new(one_run(org.text_pt, Rgb(0, 0, 0))));
            let mut paragraph = Section::new("Paragraph", None);
            paragraph.append_row(row(0, None, vec![("HorzAlign", plain(f64::from(org.align.0)))]));
            sheet.insert_section(usize::MAX, Arc::new(paragraph));
        }
        Kind::TeamFrame | Kind::MultipleShapes | Kind::ThreePositions => {
            let drawn = match org.kind {
                Kind::TeamFrame => look::team_frame(org.look),
                Kind::MultipleShapes => look::multiple(org.look),
                _ => look::three(org.look),
            };
            let sheet = Arc::make_mut(&mut shape.sheet);
            paint(&drawn, sheet);
            text_cells(org, sheet);
            sheet.remove_sections(|s| s.name.as_str() == "Character");
            sheet.insert_section(usize::MAX, Arc::new(one_run(org.text_pt, drawn.text.0)));
            if org.kind == Kind::TeamFrame {
                sheet.insert_section(usize::MAX, Arc::new(theme_section()));
                shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(org.shows))], ..Text::default() }));
            } else {
                locks(sheet, &["LockTextEdit"]);
            }
        }
        _ => position(spec, org, shape),
    }
}
