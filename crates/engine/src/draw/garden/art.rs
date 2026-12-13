//! The pictures of the Planting Key (design "The planting key"): the art of a variety's first plant copied as the key's own geometry, scaled into 0.45 inch, or a ring of the
//! variety's tint with the first letter of its name where the plant holds no art. **Writes it.**
//!
//! **What a plant shows.** Its members as [`Resolver::effective_members`] gives them, its master's where the plant holds none, and for a plant that is no group the plant itself. A member
//! is art when it fills something: it has a `FillPattern` and a `Geometry` section that is shown and filled. So the footprint (no fill) and the words under the art (no fill, no line)
//! are none of it, and members named `Footprint` or `Dates` are left out whatever they hold.
//!
//! **What a copy is.** One member for each art member, in the paint order from the back, in the member's colour and with no line. Each section is the area it fills, flattened to
//! straight sides and written as the files' compact form: a `RelMoveTo` row and one `PolylineTo` row, whose points are shares of the member's box, four decimals. Every copy's box is
//! the whole picture, and the art of all members is scaled together into it, keeping its shape.
//!
//! **A plant is from a file, and is not trusted.** The walk of a plant's tree, the sections, the rows, the constructor text, the path elements, the points of a member and the members of a
//! picture are all counted; a picture that passes a count is no picture, and the key draws the ring.

use std::sync::Arc;

use diacraft_doc::cells_of;
use diacraft_doc::{
    Cell, CellAddr, CellName, Links, MAX_SHAPE_DEPTH, Member, Resolved, Row, Section, SectionKey, Shape, ShapeRef, ShapeType, Sheet, SheetRef, Text,
    TextPart, Value,
};
use diacraft_geom::{Bound, GeomError, build_paths_bounded, rules};
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Size};

use crate::draw::Reader;
use crate::stencil::number_text;

/// The most points a member of a picture holds, over its sections.
pub(crate) const MAX_MEMBER_POINTS: usize = 2_000;
/// The most members a picture holds.
pub(crate) const MAX_PICTURE_MEMBERS: usize = 128;
/// The most shapes of a plant's tree that are looked at.
const MAX_WALKED: usize = 512;
/// The most `Geometry` sections a member may hold over its master and styles for them to be listed, and the most that are drawn.
const MAX_RAW_SECTIONS: usize = 64;
const MAX_SECTIONS: usize = 8;
/// The most rows of one section, and of all the sections of a picture.
const MAX_SECTION_ROWS: usize = 4_000;
const MAX_PICTURE_ROWS: usize = 20_000;
/// The most bytes of constructor cells (`A` of `PolylineTo`, `E` of `NURBSTo`) a picture reads.
const MAX_PICTURE_BYTES: usize = 512 * 1024;
/// The most elements the paths of a picture are built into, and the most spline work.
const MAX_PICTURE_ELEMENTS: usize = 60_000;
const MAX_PICTURE_WORK: u64 = 5_000_000;
/// The flattening of a curve, as a share of the picture's longer side.
const FLATNESS: f64 = 1.0 / 500.0;

/// One area of one colour of a picture.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Area {
    /// `#rrggbb`.
    fill: String,
    /// `FillForegndTrans`, from 0 to 1.
    transparency: f64,
    /// The closed outline of each section, in shares of the picture's box, x right and y up.
    rings: Vec<Vec<(f64, f64)>>,
}

impl Area {
    /// How many points the area's outlines hold.
    pub(crate) fn points(&self) -> usize {
        self.rings.iter().map(Vec::len).sum()
    }
}

/// What a picture may still read and build.
struct Spend {
    rows: usize,
    bytes: usize,
    elements: usize,
    work: u64,
}

/// A member of the plant that paints, with the paths its sections fill, on the page.
struct Painted {
    fill: String,
    transparency: f64,
    paths: Vec<BezPath>,
}

/// The picture of the plant at `plant`: its art, one [`Area`] for each member from the back to the front, scaled together into a square box. `None` for a plant with no art, and for
/// one whose art passes a cap.
pub(crate) fn picture(reader: &Reader<'_>, plant: &ShapeRef) -> Option<Vec<Area>> {
    let mut spend = Spend { rows: MAX_PICTURE_ROWS, bytes: MAX_PICTURE_BYTES, elements: MAX_PICTURE_ELEMENTS, work: MAX_PICTURE_WORK };
    let mut painted: Vec<Painted> = Vec::new();
    for at in members_of(reader, plant)? {
        let Some(found) = paint(reader, &at, &mut spend)? else { continue };
        if painted.len() >= MAX_PICTURE_MEMBERS {
            return None;
        }
        painted.push(found);
    }
    let bounds = painted.iter().flat_map(|p| p.paths.iter()).filter_map(finite_bounds).reduce(|a, b| a.union(b))?;
    let side = bounds.width().max(bounds.height());
    if !(side.is_finite() && side > 1e-9) {
        return None;
    }
    // The art in the square box of its longer side, centred: its shape is kept.
    let (left, bottom) = (bounds.x0 - (side - bounds.width()) * 0.5, bounds.y0 - (side - bounds.height()) * 0.5);
    let mut areas = Vec::with_capacity(painted.len());
    for p in painted {
        let rings: Vec<Vec<(f64, f64)>> = p.paths.iter().flat_map(|path| rings_of(path, side * FLATNESS, (left, bottom), side)).collect();
        if rings.is_empty() {
            continue;
        }
        areas.push(Area { fill: p.fill, transparency: p.transparency, rings: thinned(rings) });
    }
    (!areas.is_empty()).then_some(areas)
}

/// The shapes of the plant that may paint, in the paint order from the back: the members of the groups, at most [`MAX_WALKED`] looked at. The plant itself where it has no members.
/// `None` for a tree past the walk's cap.
fn members_of(reader: &Reader<'_>, plant: &ShapeRef) -> Option<Vec<ShapeRef>> {
    let res = reader.resolver();
    let mut out = Vec::new();
    // A stack of the shapes to look at, the next last.
    let mut stack = vec![plant.clone()];
    let mut walked = 0_usize;
    while let Some(at) = stack.pop() {
        walked += 1;
        if walked > MAX_WALKED {
            return None;
        }
        let Some(shape) = res.shape(&at) else { continue };
        if shape.del || matches!(shape.kind, ShapeType::Guide | ShapeType::Foreign) {
            continue;
        }
        let members = if at.path.len() < MAX_SHAPE_DEPTH { res.effective_members(&at).unwrap_or_default() } else { Vec::new() };
        if members.is_empty() {
            if !is_not_art(reader, &at) {
                out.push(at);
            }
            continue;
        }
        if walked.saturating_add(stack.len()).saturating_add(members.len()) > MAX_WALKED {
            return None;
        }
        stack.extend(members.into_iter().rev().map(|m| match m {
            Member::Local(child) | Member::Omitted(child) => child,
        }));
    }
    Some(out)
}

/// Whether the shape is the footprint or the words of a plant, by its name or its master's: `Footprint`, `Dates`, or one of them with a number after a dot.
fn is_not_art(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let res = reader.resolver();
    let named = |shape: Option<&Arc<Shape>>| {
        shape.and_then(|s| s.name_u.as_ref().or(s.name.as_ref())).map(|n| n.split('.').next().unwrap_or_default().trim().to_ascii_lowercase())
    };
    let own = named(res.shape(at));
    let name = own.or_else(|| res.master_step(at).ok().flatten().and_then(|step| named(res.shape(&step.shape))));
    matches!(name.as_deref(), Some("footprint" | "dates"))
}

/// What the shape paints. `None` when the picture's budget ran out (the whole picture is then none); `Some(None)` for a shape that paints nothing.
#[allow(clippy::option_option, reason = "the outer None stops the picture, the inner one passes the shape over")]
fn paint(reader: &Reader<'_>, at: &ShapeRef, spend: &mut Spend) -> Option<Option<Painted>> {
    let sheet = SheetRef::Shape(at.clone());
    // A shape with no fill pattern is read as the renderer reads it (the root style's), and one with none paints nothing.
    if number(reader, &sheet, "FillPattern").is_none_or(|p| p == 0.0) {
        return Some(None);
    }
    let Some(fill) = colour(reader, &sheet, "FillForegnd") else { return Some(None) };
    let res = reader.resolver();
    let keys = match res.effective_sections_within(&sheet, "Geometry", MAX_RAW_SECTIONS) {
        Some(Ok(keys)) => keys,
        Some(Err(_)) => return None,
        None => return Some(None),
    };
    let size = Size::new(reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let map = to_page(reader, at)?;
    let mut paths = Vec::new();
    for key in keys.iter().take(MAX_SECTIONS) {
        if let Some(path) = section_fill(reader, &sheet, key, size, spend)? {
            let mut path = path;
            path.apply_affine(map);
            paths.push(path);
        }
    }
    if paths.is_empty() {
        return Some(None);
    }
    let transparency = number(reader, &sheet, "FillForegndTrans").filter(|t| t.is_finite()).map_or(0.0, |t| t.clamp(0.0, 1.0));
    Some(Some(Painted { fill, transparency, paths }))
}

/// The area the section `key` fills, in the shape's own frame; `None` when the picture's budget ran out.
#[allow(clippy::option_option, reason = "the outer None stops the picture, the inner one passes the section over")]
fn section_fill(reader: &Reader<'_>, sheet: &SheetRef, key: &SectionKey, size: Size, spend: &mut Spend) -> Option<Option<BezPath>> {
    let flag = |name: &str| reader.addr_number(sheet, &CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
    if flag("NoShow") || flag("NoFill") {
        return Some(None);
    }
    let res = reader.resolver();
    let Some(raw) = res.rows_held(sheet, key) else { return Some(None) };
    if raw > MAX_SECTION_ROWS || raw > spend.rows {
        return None;
    }
    spend.rows -= raw;
    let Some(Ok(rows)) = res.effective_rows_within(sheet, key, raw) else { return Some(None) };
    let bytes: usize = rows
        .iter()
        .flat_map(|row| row.cells.iter())
        .filter(|(name, _)| matches!(name.as_str(), "A" | "E"))
        .filter_map(|(_, found)| found.value.cell?.value.as_ref())
        .map(|v| v.text().len())
        .sum();
    if bytes > spend.bytes {
        return None;
    }
    spend.bytes -= bytes;
    let (geom, _) = reader.worked().geom_rows(sheet, key, &rows);
    let bound = Bound { curve_work: spend.work, path_elements: spend.elements };
    let built = match build_paths_bounded(&geom, size, rules::FILL_RUN_JOIN, bound) {
        Ok(built) => built,
        // A section that would pass what the picture may build ends it. A section that cannot be drawn at all (a size that is no number) is passed over, as the page passes it over.
        Err(GeomError::PathTooLarge { .. } | GeomError::TooManyRows { .. } | GeomError::SplineWorkSpent) => return None,
        Err(GeomError::BadSize | GeomError::BadConstructor { .. }) => return Some(None),
    };
    spend.work = spend.work.saturating_sub(built.curve_work);
    spend.elements = spend.elements.saturating_sub(built.fill.elements().len());
    Some((!built.fill.elements().is_empty()).then_some(built.fill))
}

/// The map from the shape's own frame to the page: its pose and its groups' (three points carried through `Reader::to_page` fix an affine map).
fn to_page(reader: &Reader<'_>, at: &ShapeRef) -> Option<Affine> {
    let o = reader.to_page(at, (0.0, 0.0));
    let ex = reader.to_page(at, (1.0, 0.0));
    let ey = reader.to_page(at, (0.0, 1.0));
    let map = Affine::new([ex.0 - o.0, ex.1 - o.1, ey.0 - o.0, ey.1 - o.1, o.0, o.1]);
    map.as_coeffs().iter().all(|c| c.is_finite()).then_some(map)
}

/// The box round the points of a path, `None` where a point is no number or the path is empty.
fn finite_bounds(path: &BezPath) -> Option<Rect> {
    let mut found: Option<Rect> = None;
    for el in path.elements() {
        let points: &[Point] = match el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => &[*p],
            PathEl::QuadTo(a, p) => &[*a, *p],
            PathEl::CurveTo(a, b, p) => &[*a, *b, *p],
            PathEl::ClosePath => &[],
        };
        for p in points {
            if !p.is_finite() {
                return None;
            }
            found = Some(found.map_or_else(|| Rect::from_points(*p, *p), |r| r.union_pt(*p)));
        }
    }
    found
}

/// A share of the picture's box, held to four decimals and to the box.
fn share(offset: f64, side: f64) -> f64 {
    let k = offset / side;
    if k.is_finite() { (k.clamp(0.0, 1.0) * 10_000.0).round() / 10_000.0 } else { 0.0 }
}

/// The rings of a path, flattened to straight sides, in shares of the box of side `side` whose corner is `origin`: each a closed list of corners, its last the first again.
fn rings_of(path: &BezPath, tolerance: f64, origin: (f64, f64), side: f64) -> Vec<Vec<(f64, f64)>> {
    if finite_bounds(path).is_none() {
        return Vec::new();
    }
    let mut out: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut ring: Vec<(f64, f64)> = Vec::new();
    let mut add = |ring: &mut Vec<(f64, f64)>| {
        if let (Some(first), Some(last)) = (ring.first().copied(), ring.last().copied())
            && first != last
        {
            ring.push(first);
        }
        if ring.len() >= 4 {
            out.push(std::mem::take(ring));
        }
        ring.clear();
    };
    kurbo::flatten(path.elements().iter().copied(), tolerance, |el| match el {
        PathEl::MoveTo(p) => {
            add(&mut ring);
            ring.push((share(p.x - origin.0, side), share(p.y - origin.1, side)));
        }
        PathEl::LineTo(p) => {
            let next = (share(p.x - origin.0, side), share(p.y - origin.1, side));
            if ring.last() != Some(&next) {
                ring.push(next);
            }
        }
        PathEl::ClosePath => add(&mut ring),
        PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
    });
    add(&mut ring);
    out
}

/// The rings with at most [`MAX_MEMBER_POINTS`] points in all: every nth point is kept, with the first and the last of each ring.
fn thinned(rings: Vec<Vec<(f64, f64)>>) -> Vec<Vec<(f64, f64)>> {
    let total: usize = rings.iter().map(Vec::len).sum();
    if total <= MAX_MEMBER_POINTS {
        return rings;
    }
    // Each ring keeps its two ends besides every nth point of the rest, so the room the ends take is set aside first.
    let room = MAX_MEMBER_POINTS.saturating_sub(rings.len().saturating_mul(2)).max(1);
    let step = total.div_ceil(room).max(2);
    let mut kept_total = 0_usize;
    let mut out = Vec::with_capacity(rings.len());
    for ring in rings {
        let last = ring.len().saturating_sub(1);
        let kept: Vec<(f64, f64)> = ring.iter().enumerate().filter(|(i, _)| *i == last || i % step == 0).map(|(_, p)| *p).collect();
        kept_total = kept_total.saturating_add(kept.len());
        if kept_total > MAX_MEMBER_POINTS {
            break;
        }
        out.push(kept);
    }
    out
}

/// The cell `addr` of `sheet` as the renderer reads it: its own or its master's, and the root style's where neither holds a value. A formula with no saved value is kept, so that
/// it is worked out and not passed over for the root's value.
fn found<'a>(reader: &Reader<'a>, sheet: &SheetRef, addr: &CellAddr) -> Option<Resolved<'a>> {
    let res = reader.resolver();
    let found = res.resolve(sheet, addr)?;
    if found.holds_unsaved_formula() { Some(found) } else { Some(res.root_standin(sheet, addr, &found).unwrap_or(found)) }
}

/// The number a cell of `sheet` holds, as the renderer reads it.
fn number(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<f64> {
    let addr = CellAddr::direct(name);
    reader.worked().number_of(sheet, &addr, &found(reader, sheet, &addr)?)
}

/// The colour a cell of `sheet` holds, as `#rrggbb`: a colour, an index of the colour table, or what its formula works out to.
fn colour(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    let addr = CellAddr::direct(name);
    let text = reader.worked().text_of(sheet, &addr, &found(reader, sheet, &addr)?)?;
    let text = text.trim();
    let colour = if text.starts_with('#') {
        diacraft_color::Rgba::from_hex(text)?
    } else {
        let index = text.parse::<f64>().ok().filter(|n| (0.0..=100_000.0).contains(n) && n.fract() == 0.0)?;
        // The cast is exact: the index is held to a hundred thousand above.
        #[allow(clippy::cast_possible_truncation, reason = "the index is held to a hundred thousand")]
        let index = index as i64;
        reader.doc().color(index)?
    };
    Some(format!("#{:02x}{:02x}{:02x}", colour.r, colour.g, colour.b))
}

// ------------------------------------------------------------------------------------------------------------------------------ the shapes

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn plain(n: f64) -> Cell {
    constant(&number_text(n))
}

fn length(n: f64) -> Cell {
    plain(n).with_unit("IN")
}

/// A length that is a share of the shape's width or height.
fn of(side: &str, share: f64, size: f64) -> Cell {
    Cell::with_formula(&format!("{side}*{}", number_text(share)), Some(Value::from_text(&number_text(share * size)))).with_unit("IN")
}

fn row(ix: u32, row_type: &str, list: Vec<(&str, Cell)>) -> Arc<Row> {
    let cells = cells_of(list.into_iter().map(|(name, cell)| (CellName::new(name), cell)));
    Arc::new(Row { ix: Some(ix), row_type: Some(Arc::from(row_type)), cells, ..Row::default() })
}

fn geometry(ix: u32, no_fill: bool, no_line: bool, rows: Vec<Arc<Row>>) -> Arc<Section> {
    let flags = [("NoFill", no_fill), ("NoLine", no_line), ("NoShow", false)];
    let mut made = Section {
        cells: cells_of(flags.iter().map(|(name, on)| (CellName::new(name), plain(if *on { 1.0 } else { 0.0 })))),
        ..Section::new("Geometry", Some(ix))
    };
    for r in rows {
        made.append_row(r);
    }
    Arc::new(made)
}

/// The cells of a member of `w` by `h` drawing units centred at (`x`, `y`) of its group's frame.
pub(crate) fn placed_cells((x, y): (f64, f64), (w, h): (f64, f64)) -> Vec<(&'static str, Cell)> {
    vec![
        ("PinX", length(x)),
        ("PinY", length(y)),
        ("Width", length(w)),
        ("Height", length(h)),
        ("LocPinX", of("Width", 0.5, w)),
        ("LocPinY", of("Height", 0.5, h)),
        ("ShdwPattern", plain(0.0)),
    ]
}

/// A shape of the key's own with these cells, sections and text.
pub(crate) fn shape(id: u32, cells: Vec<(&str, Cell)>, sections: Vec<Arc<Section>>, text: Option<Vec<TextPart>>) -> Shape {
    let sheet = Sheet {
        links: Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells: cells_of(cells.into_iter().map(|(name, cell)| (CellName::new(name), cell))),
        sections,
        ..Sheet::default()
    };
    let text = text.map(|parts| Arc::new(Text { parts, ..Default::default() }));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), text, ..Shape::new(id) }
}

/// A box that fills its shape: `Geometry` section 0, filled or not and with a line or not.
pub(crate) fn rectangle((w, h): (f64, f64), no_fill: bool, no_line: bool) -> Arc<Section> {
    let corner = |side: &str, on: bool, size: f64| if on { of(side, 1.0, size) } else { length(0.0) };
    let corners = [(false, false), (true, false), (true, true), (false, true), (false, false)];
    let rows = (1_u32..)
        .zip(corners)
        .map(|(ix, (x, y))| row(ix, if ix == 1 { "MoveTo" } else { "LineTo" }, vec![("X", corner("Width", x, w)), ("Y", corner("Height", y, h))]))
        .collect();
    geometry(0, no_fill, no_line, rows)
}

/// The member that copies `area` into a picture box of side `side` centred at (`x`, `y`).
pub(crate) fn art_member(id: u32, area: &Area, centre: (f64, f64), side: f64) -> Shape {
    let mut own = placed_cells(centre, (side, side));
    own.extend([("FillPattern", plain(1.0)), ("FillForegnd", constant(&area.fill)), ("LinePattern", plain(0.0))]);
    if area.transparency > 0.0 {
        own.push(("FillForegndTrans", plain(area.transparency)));
    }
    let sections = (0_u32..)
        .zip(area.rings.iter())
        .filter_map(|(ix, ring)| {
            let (first, last) = (*ring.first()?, ring.len().checked_sub(1)?);
            let end = *ring.get(last)?;
            let mut text = String::from("POLYLINE(0,0");
            for p in ring.get(1..last)? {
                text.push(',');
                text.push_str(&number_text(p.0));
                text.push(',');
                text.push_str(&number_text(p.1));
            }
            text.push(')');
            let start = row(1, "RelMoveTo", vec![("X", plain(first.0)), ("Y", plain(first.1))]);
            let line = row(
                2,
                "PolylineTo",
                vec![("X", of("Width", end.0, side)), ("Y", of("Height", end.1, side)), ("A", constant(&text).with_unit("POLYLINE"))],
            );
            Some(geometry(ix, false, true, vec![start, line]))
        })
        .collect();
    shape(id, own, sections, None)
}

/// The picture of a variety whose plant holds no art: a ring of the tint with the first letter of its name, in a box of side `side` centred at (`x`, `y`).
pub(crate) fn ring_member(id: u32, tint: &str, letter: &str, centre: (f64, f64), side: f64) -> Shape {
    let mut own = placed_cells(centre, (side, side));
    own.extend([
        ("FillPattern", plain(0.0)),
        ("LinePattern", plain(1.0)),
        ("LineColor", constant(tint)),
        ("LineWeight", constant(&number_text(1.5 / 72.0)).with_unit("PT")),
        ("VerticalAlign", plain(1.0)),
        ("LeftMargin", length(0.0)),
        ("RightMargin", length(0.0)),
        ("TopMargin", length(0.0)),
        ("BottomMargin", length(0.0)),
        ("LockTextEdit", plain(1.0)),
    ]);
    let half = side * 0.5;
    let oval = row(
        1,
        "Ellipse",
        vec![
            ("X", of("Width", 0.5, side)),
            ("Y", of("Height", 0.5, side)),
            ("A", of("Width", 1.0, side)),
            ("B", length(half)),
            ("C", length(half)),
            ("D", of("Height", 1.0, side)),
        ],
    );
    let character = ix_section("Character", vec![("Size", points(16.0)), ("Style", plain(1.0)), ("Color", constant(tint))]);
    let paragraph = ix_section("Paragraph", vec![("HorzAlign", plain(1.0))]);
    shape(id, own, vec![geometry(0, true, false, vec![oval]), character, paragraph], Some(vec![TextPart::Chars(Arc::from(letter))]))
}

/// A cell holding a size in points.
pub(crate) fn points(pt: f64) -> Cell {
    constant(&number_text(pt / 72.0)).with_unit("PT")
}

/// A section keyed by index that holds one row, number 0.
fn ix_section(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Section> {
    let mut made = Section::new(name, None);
    made.append_row(Arc::new(Row { ix: Some(0), cells: cells_of(cells.into_iter().map(|(n, c)| (CellName::new(n), c))), ..Row::default() }));
    Arc::new(made)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_is_closed_and_in_the_box() {
        let mut path = BezPath::new();
        path.move_to((1.0, 1.0));
        path.line_to((3.0, 1.0));
        path.line_to((2.0, 3.0));
        path.close_path();
        let rings = rings_of(&path, 0.001, (1.0, 1.0), 2.0);
        assert_eq!(rings, vec![vec![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 0.0)]]);
    }

    #[test]
    fn a_path_that_holds_no_number_draws_no_ring() {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        path.line_to((f64::NAN, 1.0));
        path.line_to((1.0, 1.0));
        assert!(rings_of(&path, 0.001, (0.0, 0.0), 1.0).is_empty());
    }

    #[test]
    fn a_member_past_the_most_points_is_thinned_to_them() {
        let ring: Vec<(f64, f64)> = (0..10_000).map(|i| (f64::from(i) / 10_000.0, 0.5)).collect();
        let many = vec![ring.clone(), ring];
        let kept = thinned(many);
        let total: usize = kept.iter().map(Vec::len).sum();
        assert!(total <= MAX_MEMBER_POINTS && total > MAX_MEMBER_POINTS / 3, "{total}");
        assert_eq!(kept[0].last().copied(), Some((0.9999, 0.5)), "the last point is kept");
    }

    #[test]
    fn rings_that_are_all_ends_stop_at_the_most_points() {
        let triangle = vec![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 0.0)];
        let kept = thinned(vec![triangle; 3_000]);
        assert!(kept.iter().map(Vec::len).sum::<usize>() <= MAX_MEMBER_POINTS);
    }
}
