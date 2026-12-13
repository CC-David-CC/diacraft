//! The label of a connector.
//!
//! Our rule, a project rule; give the cells it writes. A connector's label
//!
//! * starts upright. A native Text Block handle turn keeps its heading on reroute. An explicit local angle turns with the shape's frame;
//! * starts halfway along the native route. Dragging its pin records the fraction along the route and signed distance left of the supporting leg.
//!   `TxtPinX/Y` hold that position in the connector frame. A file's unanchored label uses the middle leg (the longer central leg for an even count);
//! * has a **text background that hides the line under it**: `TextBkgnd` white (`#FFFFFF`) where the connector has none, painted as a rectangle
//!   hugging the text. White is the page colour of a new drawing; a background of another colour that the file chose is left.
//!
//! An explicit imported anchor replaces the middle-leg position with its share of the new route, signed distance and page offsets. A draw.io file's label has one
//! always, half along the route where the file says nothing else, so that it stays where the file put it; a drag of its text writes the anchor again, at the place it was dragged to.
//! A file connector with a text-angle formula or a nonzero local angle keeps that setting when its route changes, and so does a connector that holds an imported
//! anchor: a label a draw.io file laid along its line keeps its `ANGLEALONGPATH` formula, which follows the route by itself, and a turn a person gave it
//! afterwards is kept.
//!
//! **A pin that a formula drives keeps the formula**.
//! The number for `TxtPinX` or `TxtPinY` goes to the cell a `SETATREF` names, or to the control cell a plain reference reads (a connector master drives the pin from
//! its `TextPosition` control), so that the yellow handle goes with the text. Only a pin with no formula, or with the formula it is created with (`Width*0.5`,
//! `Height*0.5`), is written over. Any other formula, the file's or a person's, is kept and places the text.
//! **A cell that drives a pin is the handle a person drags**, so places it only when the route takes another shape in the connector's frame,
//! and never when the edit itself wrote it. A handle off the automatic places keeps its share of the route's length and its offset to the left of the way, as a label
//! dragged on a connector DiaCraft made does; one on an automatic place goes to the new one.
//! Is written for a connector DiaCraft made, whenever it is routed, and for a connector of a file only when it is routed again and has text
//! The text cells of a connector of a file that is not routed are not touched. A cell that already holds the value is not
//! written, and a cell a `GUARD` protects is left as it is.

use std::sync::Arc;

use diacraft_doc::{
    CellAddr, CellEdit, CellWrite, Document, FormulaSlot, Lookup, OdfShape, Owner, RowKey, SectionKey, Shape, ShapeRef, Sheet, SheetRef, Value,
    WriteOrigin,
};
use diacraft_formula::{Expr, Formula};
pub(crate) use diacraft_mxfile::Anchor as Anchored;

use super::Problem;
use super::connectors::Routed;
use super::read::Reader;
use super::reroute::SAME_ROUTE;
use super::route::P;
use crate::stencil::number_text;

/// The colour of a label's background.
const LABEL_BACKGROUND: &str = "#FFFFFF";

/// How far a cell may be from the value wanted and be left as it is.
const SAME: f64 = 1.0e-9;

/// How many `SETATREF` calls a pin is followed through (the page gives ten).
const MAX_PASSES: usize = 10;

/// The middle leg of a route and the middle of it, or the point itself for a route of no length.
pub(crate) fn middle_of(points: &[P]) -> Option<P> {
    let legs: Vec<(P, P)> = points.windows(2).filter_map(|w| Some((*w.first()?, *w.get(1)?))).collect();
    let length = |leg: &(P, P)| (leg.1.0 - leg.0.0).hypot(leg.1.1 - leg.0.1);
    let at = match legs.len() {
        0 => return points.first().copied(),
        n if n % 2 == 1 => n / 2,
        n => {
            let (a, b) = (n / 2 - 1, n / 2);
            if legs.get(b).map(length) > legs.get(a).map(length) { b } else { a }
        }
    };
    let (from, to) = *legs.get(at)?;
    Some(((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0))
}

/// An angle brought to the range from just over -pi to pi.
fn wrapped(a: f64) -> f64 {
    let turn = std::f64::consts::TAU;
    let r = a.rem_euclid(turn);
    if r > std::f64::consts::PI { r - turn } else { r }
}

/// The `TxtAngle` that nets the text upright with the connector's pose.
fn upright(angle: f64, flipped_once: bool) -> f64 {
    wrapped(if flipped_once { angle } else { -angle })
}

/// The `TxtAngle` to request on reroute. The importer's page-angle formula and the formula that lays a label along its line follow the connector by themselves.
fn routed_label_angle(formula: Option<&str>, angle: f64, flipped_once: bool) -> Option<f64> {
    let page_angle = formula
        .and_then(|source| source.strip_prefix("IF(FlipX=FlipY,1,-1)*("))
        .and_then(|source| source.strip_suffix(" deg-Angle)"))
        .is_some_and(|degrees| degrees.parse::<f64>().is_ok_and(f64::is_finite));
    (!page_angle && formula.and_then(along_path).is_none()).then(|| upright(angle, flipped_once))
}

/// The share of the path and the half turn, degrees, of the `TxtAngle` formula that lays a label along its line.
fn along_path(formula: &str) -> Option<(f64, f64)> {
    let rest = formula.strip_prefix(ALONG_PATH)?.strip_suffix(" deg")?;
    let (share, half) = rest.rsplit_once(")+")?;
    let number = |text: &str| text.parse::<f64>().ok().filter(|n| n.is_finite());
    Some((number(share)?, number(half)?))
}

/// The formula of a label laid along its line, up to its share of the path.
const ALONG_PATH: &str = "IF(FlipX=FlipY,0 deg,180 deg)+ANGLEALONGPATH(Geometry1.Path,";

/// The formula of a laid-along label after the connector's ends are swapped: the label is at the share `1 - f` of the path, which runs the other
/// way there, so it takes the other half turn to look as it did. `None` for any other formula.
pub(super) fn reversed_along_path(formula: &str) -> Option<String> {
    let (share, half) = along_path(formula)?;
    let share = ((1.0 - share) * 1e9).round() / 1e9;
    let half = (half + 180.0).rem_euclid(360.0);
    Some(format!("{ALONG_PATH}{share})+{half} deg"))
}

/// A file's explicit text angle belongs to the text block. Its formula can cancel the shape's turn
/// to give a page angle, or its local value can turn with the frame. Only the default (no setting
/// or a bare zero) adopts. Give that default a live upright formula so the next edit and a
/// save/reopen can distinguish it from a local constant. Native automatic angles keep their rule.
fn angle_edit(formula: Option<&str>, held: f64, routed: &Routed, ours: bool) -> Option<CellEdit> {
    if !ours && (formula.is_some() || held != 0.0) {
        return None;
    }
    let angle = routed_label_angle(formula, routed.pose.angle, routed.pose.flip_x != routed.pose.flip_y)?;
    if !held.is_finite() || !angle.is_finite() || wrapped(held - angle).abs() <= SAME {
        return None;
    }
    let value = Value::from_text(&number_text(angle));
    if ours {
        Some(CellEdit::Value(value))
    } else {
        Some(CellEdit::Formula { formula: diacraft_formula::parse("IF(FlipX=FlipY,1,-1)*(0 deg-Angle)").into(), value: Some(value) })
    }
}

#[derive(PartialEq, Eq)]
enum NativeAngle {
    Automatic,
    Authored,
    /// A numeric angle with no local-angle marker, such as one another program wrote. Record its intent once.
    LegacyLocal,
}

/// A handle turn installs a live heading formula. An explicit local turn sets the marker.
/// Consult the pre-edit frame only if neither records how the native label was turned.
fn native_angle_on_reroute(marker: Option<f64>, formula: Option<&str>, old_upright_delta: impl FnOnce() -> Option<f64>) -> NativeAngle {
    if marker == Some(1.0) || formula.is_some() {
        NativeAngle::Authored
    } else if old_upright_delta().is_some_and(|delta| delta.abs() > 1e-7) {
        NativeAngle::LegacyLocal
    } else {
        NativeAngle::Automatic
    }
}

/// Whether a `TextBkgnd` value paints nothing: absent, 0 or 255. A `#RRGGBB` and any other number is a colour.
fn paints_nothing(text: Option<&str>) -> bool {
    match text.map(str::trim) {
        None | Some("") => true,
        Some(t) if t.starts_with('#') => false,
        Some(t) => t.parse::<f64>().is_ok_and(|n| n == 0.0 || n == 255.0),
    }
}

/// Places the label of connector `id`, whose route has just been written. Nothing happens for a connector of a file without text. → the cells it wrote, for the caller to work out what
/// reads them.
pub(crate) fn place(
    doc: &mut Document,
    page: u32,
    id: u32,
    routed: &Routed,
    ours: bool,
    before: &Document,
) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let writes = {
        let reader = Reader::new(doc);
        let Some(at) = reader.find(page, id) else { return Ok(Vec::new()) };
        writes_for(&reader, &at, routed, ours, Some(&Reader::new(before)))
    };
    let changed = writes.iter().map(|(sheet, write)| (sheet.clone(), write.addr.clone())).collect();
    write(doc, writes)?;
    Ok(changed)
}

/// The cells the label of the connector at `at` is to be given for its route `routed`: none for a connector of a file without text, and none a cell holds
/// already. Read before anything is written, so that the labels of every connector an edit routed are worked out on one reading of the page (a label
/// reads its connector's own cells, which no other connector's route or label writes).
pub(crate) fn writes_for(reader: &Reader<'_>, at: &ShapeRef, routed: &Routed, ours: bool, before: Option<&Reader<'_>>) -> Vec<(SheetRef, CellWrite)> {
    let Some(shape) = reader.doc().shape(at) else { return Vec::new() };
    if !ours && shape.text.is_none() {
        return Vec::new();
    }
    let sheet = SheetRef::Shape(at.clone());
    let native = ours && native_text(reader, at, &sheet);
    let mut writes = Vec::new();
    let pins = PINS.map(|(name, creation)| (CellAddr::direct(name), pin_cell(reader, &sheet, name, creation)));
    let handles: Vec<&CellAddr> = pins.iter().filter_map(|(pin, to)| to.as_ref().filter(|to| *to != pin)).collect();
    let handle_stays = !handles.is_empty() && before.is_some_and(|old| handle_stays(old, reader, at, &sheet, routed, &handles));
    let centre = if !handles.is_empty() {
        // The handle's place is a person's or the file's: it goes with the route, and no anchor of the label's is read or recorded.
        match before.and_then(|old| legacy_position(old, &sheet)) {
            Some((fraction, left)) => native_point(&routed.points, fraction, left),
            None if native => native_point(&routed.points, 0.5, 0.0),
            None => middle_of(&routed.points),
        }
    } else if let Some(anchor) = Anchored::from_sheet(&shape.sheet) {
        anchor_in_parent(reader, at, routed, &anchor)
    } else if native {
        let ((fraction, left), record) =
            native_position_on_reroute(saved_position(&shape.sheet), shape.text.is_some(), || before.and_then(|old| legacy_position(old, &sheet)));
        if record {
            for (name, n) in [(FRACTION, fraction), (LEFT, left)] {
                writes.push((sheet.clone(), user_write(name, n)));
            }
        }
        native_point(&routed.points, fraction, left)
    } else {
        middle_of(&routed.points)
    };
    let Some(centre) = centre else { return Vec::new() };
    let local = routed.pose.down(centre);
    let formula =
        reader.resolver().resolve(&sheet, &CellAddr::direct("TxtAngle")).and_then(|found| found.formula.cell).and_then(|cell| cell.formula.text());
    let angle = if native {
        native_angle_on_reroute(user_number(&shape.sheet, LOCAL_ANGLE), formula, || {
            before.map(|old| {
                let pose = old.pose(&sheet);
                let automatic = upright(pose.angle, pose.flip_x != pose.flip_y);
                wrapped(old.number(&sheet, "TxtAngle") - automatic)
            })
        })
    } else {
        NativeAngle::Automatic
    };
    if angle == NativeAngle::LegacyLocal {
        writes.push((sheet.clone(), user_write(LOCAL_ANGLE, 1.0)));
    }
    let mut put = |addr: CellAddr, edit: CellEdit| {
        writes.push((sheet.clone(), CellWrite { addr, edit, origin: WriteOrigin::Drawing }));
    };
    // A native Text Block turn installs either a live heading formula or an explicitly local angle.
    // A connector of a draw.io file holds the route marker, so `ours` says nothing of its label: an imported anchor does, and what its text angle holds is kept.
    let from_file = !native && Anchored::from_sheet(&shape.sheet).is_some();
    if angle == NativeAngle::Automatic
        && let Some(edit) = angle_edit(formula, reader.number(&sheet, "TxtAngle"), routed, ours && !from_file)
    {
        put(CellAddr::direct("TxtAngle"), edit);
    }
    for ((pin, to), value) in pins.iter().zip([local.0, local.1]) {
        let Some(addr) = to.clone().filter(|to| to == pin || !handle_stays) else { continue };
        if value.is_finite() && (reader.addr_number(&sheet, &addr) - value).abs() > SAME {
            put(addr, CellEdit::Value(Value::from_text(&number_text(value))));
        }
    }
    // The block's turning centre is its middle, so that the pin above is where the text is centred.
    for (name, size) in [("TxtLocPinX", "TxtWidth"), ("TxtLocPinY", "TxtHeight")] {
        let half = reader.number(&sheet, size) / 2.0;
        if half.is_finite() && (reader.number(&sheet, name) - half).abs() > SAME {
            put(CellAddr::direct(name), CellEdit::Value(Value::from_text(&number_text(half))));
        }
    }
    // A background that is a formula and no saved value is what the formula works out to, so one that paints is kept and not written over.
    let addr = CellAddr::direct("TextBkgnd");
    let background = reader.resolver().resolve(&sheet, &addr).and_then(|found| reader.worked().text_of(&sheet, &addr, &found));
    if paints_nothing(background.as_deref()) {
        put(CellAddr::direct("TextBkgnd"), CellEdit::Value(Value::from_text(LABEL_BACKGROUND)));
    }
    writes
}

/// Whether leaves the cells `handles`, which drive the pins of the connector at `at`, as they are: the edit wrote one of them itself (a drag
/// of the handle, a cell write), or the route has the shape it had in the connector's frame, so that the handle, a place of that frame, is still on the same spot of it.
/// `old` reads the document as the command found it. A connector that was not there is placed.
fn handle_stays(old: &Reader<'_>, reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef, routed: &Routed, handles: &[&CellAddr]) -> bool {
    old.doc().shape(at).is_some() && (handles.iter().any(|addr| rewritten(old, reader, sheet, addr)) || same_course(old, sheet, routed))
}

/// Whether the cell at `addr` was written between `old` and `reader`: its formula is another, or, with none, its number. A recalculation changes neither.
fn rewritten(old: &Reader<'_>, reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> bool {
    match (held_formula(old, sheet, addr), held_formula(reader, sheet, addr)) {
        (None, None) => old.addr_number(sheet, addr).to_bits() != reader.addr_number(sheet, addr).to_bits(),
        (was, is) => was.as_ref().map(|f| &f.source) != is.as_ref().map(|f| &f.source),
    }
}

/// Whether `routed` is the route `old` has, each in its own frame: unchanged, or moved or turned as a whole. For a path that is not read as lines, whether the frame is
/// the one it was.
fn same_course(old: &Reader<'_>, sheet: &SheetRef, routed: &Routed) -> bool {
    let pose = old.pose(sheet);
    let Ok(Some(was)) = super::hand::base_route_within(old, sheet, &pose, super::hand::MAX_ROWS) else { return pose == routed.pose };
    let now = super::route::tidy_all(routed.points.clone());
    was.len() == now.len()
        && was.iter().zip(&now).all(|(a, b)| {
            let (a, b) = (pose.down(*a), routed.pose.down(*b));
            (a.0 - b.0).abs() < SAME_ROUTE && (a.1 - b.1).abs() < SAME_ROUTE
        })
}

/// The two cells of the text block's pin, across and up, each with the formula it is created with.
pub(super) const PINS: [(&str, &str); 2] = [("TxtPinX", "Width*0.5"), ("TxtPinY", "Height*0.5")];

/// The cell that takes the number for the pin `name` (`TxtPinX` or `TxtPinY`) of `sheet`, or `None` when the pin's formula is left to place the text.
///
/// The pin itself when it has no formula or the formula it is created with, `creation`. The cell a `SETATREF` names, followed through, and the control cell a plain
/// reference reads: either is written as a drag of the handle writes it. `None` for any other formula of the pin, and for a cell reached that holds `BOUND`, which is
/// kept whole.
pub(super) fn pin_cell(reader: &Reader<'_>, sheet: &SheetRef, name: &str, creation: &str) -> Option<CellAddr> {
    let pin = CellAddr::direct(name);
    let mut addr = pin.clone();
    for _ in 0..=MAX_PASSES {
        let Some(formula) = held_formula(reader, sheet, &addr) else { return Some(addr) };
        match &formula.ast {
            Ok(Expr::Call(call)) if call.qualifiers.is_empty() && call.is("SETATREF") => addr = own_cell(call.args.first()?.as_ref()?)?,
            Ok(target @ Expr::Ref(_)) if addr == pin => {
                addr = own_cell(target).filter(|cell| cell.section == Some(SectionKey::new("Control", None)))?;
            }
            _ if addr == pin => return (formula.source.trim() == creation).then_some(addr),
            Ok(Expr::Call(call)) if call.qualifiers.is_empty() && call.is("BOUND") => return None,
            _ => return Some(addr),
        }
    }
    None
}

/// The formula the cell at `addr` of `sheet` has, its own or inherited.
fn held_formula(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<Arc<Formula>> {
    match &reader.resolver().resolve(sheet, addr)?.formula.cell?.formula {
        FormulaSlot::Local(formula) => Some(formula.clone()),
        _ => None,
    }
}

/// The cell of the same shape that a reference names; `None` for anything else, a cell of another sheet too.
fn own_cell(expr: &Expr) -> Option<CellAddr> {
    match expr {
        Expr::Ref(_) => diacraft_calc::cell_address(&diacraft_formula::print(expr)).ok(),
        _ => None,
    }
}

const FRACTION: &str = "DiaCraftTextFraction";
const LEFT: &str = "DiaCraftTextLeft";
pub(super) const LOCAL_ANGLE: &str = "DiaCraftTextLocalAngle";

pub(super) fn user_value(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn user_write(name: &str, n: f64) -> CellWrite {
    CellWrite { addr: user_value(name), edit: CellEdit::Value(Value::from_text(&n.to_string())), origin: WriteOrigin::Drawing }
}

/// The writes of an imported anchor's four rows, the default one too, for a label laid along its line.
pub(super) fn anchor_writes(sheet: &SheetRef, anchor: &Anchored) -> impl Iterator<Item = (SheetRef, CellWrite)> {
    let values = [anchor.t, anchor.d, anchor.offset.0, anchor.offset.1];
    Anchored::ROWS.into_iter().zip(values).map(move |(row, value)| (sheet.clone(), user_write(row, value)))
}

/// A label can have its pin set with no drag inputs: its block resized by the handle, or moved by another program.
/// A pin at either automatic position has no distinguishable manual offset. Otherwise project the pin on the pre-edit route.
fn legacy_position(old: &Reader<'_>, sheet: &SheetRef) -> Option<(f64, f64)> {
    let pose = old.pose(sheet);
    let pin = pose.up((old.number(sheet, "TxtPinX"), old.number(sheet, "TxtPinY")));
    let Ok(Some(route)) = super::hand::base_route_within(old, sheet, &pose, super::hand::MAX_ROWS) else { return None };
    if [middle_of(&route), native_point(&route, 0.5, 0.0)].into_iter().flatten().any(|p| (p.0 - pin.0).hypot(p.1 - pin.1) < 1e-7) {
        return None;
    }
    project_pin(&route, pin)
}

fn user_number(sheet: &Sheet, name: &str) -> Option<f64> {
    let Lookup::Found(cell) = sheet.lookup(&user_value(name)) else { return None };
    cell.value.as_ref()?.number().filter(|v| cell.error.is_none() && v.is_finite())
}

/// The writes that turn the saved places of a label over for a shape whose ends are swapped: a dragged label's (native gestures)
/// and an imported one's anchor are a fraction of the route's length from the begin and an offset to the
/// left of the way, so the fraction `f` becomes `1 - f` and the offset changes its sign, and the next reroute puts the label where it was along the route. The anchor's move
/// on the page is no part of the way and stays. None for a shape with no saved place, and none a cell holds already.
pub(super) fn turned_over(sheet: &SheetRef, shape: &Sheet) -> Vec<(SheetRef, CellWrite)> {
    let [anchor_fraction, anchor_left, ..] = Anchored::ROWS;
    let dragged = saved_position(shape).map(|(fraction, left)| ([FRACTION, LEFT], fraction, left));
    let imported = Anchored::from_sheet(shape).map(|anchor| ([anchor_fraction, anchor_left], anchor.t, anchor.d));
    dragged
        .into_iter()
        .chain(imported)
        .flat_map(|([fraction_row, left_row], fraction, left)| [(fraction_row, fraction, 1.0 - fraction), (left_row, left, -left)])
        .filter(|(_, was, now)| (was - now).abs() > SAME)
        .map(|(name, _, now)| (sheet.clone(), user_write(name, now)))
        .collect()
}

fn saved_position(sheet: &Sheet) -> Option<(f64, f64)> {
    let t = user_number(sheet, FRACTION)?;
    (0.0..=1.0).contains(&t).then_some((t, user_number(sheet, LEFT)?))
}

/// Select the route fraction and side offset, and whether to record them. Read the old route
/// only for a label without a saved anchor. A later route can have a different closest leg.
fn native_position_on_reroute(saved: Option<P>, has_text: bool, legacy: impl FnOnce() -> Option<P>) -> (P, bool) {
    const MIDPOINT: P = (0.5, 0.0);
    if let Some(anchor) = saved {
        return (anchor, false);
    }
    if has_text { (legacy().unwrap_or(MIDPOINT), true) } else { (MIDPOINT, false) }
}

/// Whether the shape is in a frame DiaCraft gives a routed connector of its own: the Connector tool's chord in its own cells, or a frame that does not turn (the run of the ends, their rise,
/// or level), which an instance of a routed stencil master of that frame reads from its master (`stencil/link_frame.rs`).
fn own_frame(doc: &Document, shape: &Shape) -> bool {
    let angle = shape.sheet.cell("Angle").filter(|cell| cell.unit.is_none());
    let chord = angle.is_some_and(|cell| cell.formula.text() == Some("ATAN2(EndY-BeginY,EndX-BeginX)"));
    chord
        || shape
            .master
            .and_then(|master| doc.master(master))
            .and_then(|master| crate::stencil::builtin_of_master(master))
            .and_then(|spec| crate::stencil::link_frame::of(spec.id))
            .is_some_and(|link| {
                use crate::stencil::link_frame::Frame;
                matches!(link.frame, Frame::Run | Frame::Level(_) | Frame::Rise(_))
            })
}

/// The connector.add chord frame, with or without recorded label inputs, or the run, level or rise frame of a routed stencil master.
/// The draw.io chord has a degree unit and ODF connectors carry their source description.
/// The route marker alone also occurs on both kinds of imported connector.
pub(super) fn native_text(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef) -> bool {
    let Owner::Page(page) = at.owner else { return false };
    let Some(shape) = reader.doc().shape(at) else { return false };
    reader.is_routed(sheet)
        && own_frame(reader.doc(), shape)
        && !shape.ext.get().is_some_and(|ext| ext.odf != OdfShape::default())
        && super::style::path_style(reader, page, sheet) != super::style::PathStyle::Curved
}

/// Project the pin onto the nearest leg of the existing route in parent coordinates. Keep the
/// first leg on an equal distance, as point_on_route does at a vertex. Skip zero-length legs.
fn project_pin(points: &[P], pin: P) -> Option<(f64, f64)> {
    let mut walked = 0.0;
    let mut nearest = f64::INFINITY;
    let mut projection = None;
    for leg in points.windows(2) {
        let &[a, b] = leg else { continue };
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dy);
        if length == 0.0 {
            continue;
        }
        if !length.is_finite() {
            return None;
        }
        let (ux, uy) = (dx / length, dy / length);
        let (x, y) = (pin.0 - a.0, pin.1 - a.1);
        let along = (x * ux + y * uy).clamp(0.0, length);
        let gap = (x - along * ux).hypot(y - along * uy);
        if gap < nearest {
            nearest = gap;
            projection = Some((walked + along, ux * y - uy * x));
        }
        walked += length;
    }
    let (along, left) = projection?;
    (walked.is_finite() && left.is_finite()).then_some((along / walked, left))
}

/// The imported anchor of a connector of a draw.io file after its text was dragged to `pin`, a point of the connector's own frame, so that the next route keeps the text where it
/// was put: the share of the route nearest the pin, the distance to its left, and what is left over, past an end of the route say, as an offset on the page.
/// `None` for a connector with no imported anchor, for a native one (whose own rows [`position_after_drag`] gives) and for a route that is not read as lines.
pub(super) fn anchor_after_drag(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef, pin: P) -> Option<Anchored> {
    let shape = reader.doc().shape(at)?;
    if Anchored::from_sheet(&shape.sheet).is_none() || native_text(reader, at, sheet) {
        return None;
    }
    let pose = reader.pose(sheet);
    let Ok(Some(route)) = super::hand::base_route_within(reader, sheet, &pose, super::hand::MAX_ROWS) else { return None };
    let target = pose.up(pin);
    let (t, left) = project_pin(&route, target)?;
    // `anchored_point` measures the share in whole px, so what the rounding moves is in the offset too.
    let found = anchored_point(&route, &Anchored { t, d: left, offset: (0.0, 0.0) })?;
    let over = reader.parent_vector_to_page(at, (target.0 - found.0, target.1 - found.1));
    let (flip_x, flip_y) = reader.group_flips(at);
    let d = if flip_x != flip_y { -left } else { left };
    let tidy = |v: f64| if v.abs() < SAME { 0.0 } else { v };
    Some(Anchored { t, d: tidy(d), offset: (tidy(over.0), tidy(over.1)) }).filter(|anchor| anchor.offset.0.is_finite() && anchor.offset.1.is_finite())
}

pub(super) fn position_after_drag(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef, pin: P) -> Option<[(CellAddr, f64); 2]> {
    if !native_text(reader, at, sheet) {
        return None;
    }
    let pose = reader.pose(sheet);
    let Ok(Some(route)) = super::hand::base_route_within(reader, sheet, &pose, super::hand::MAX_ROWS) else { return None };
    let (t, d) = project_pin(&route, pose.up(pin))?;
    Some([(user_value(FRACTION), t), (user_value(LEFT), d)])
}

/// How many of draw.io's pixels make an inch: a label's distance along a route is a whole number of them (the mapping spec).
const PX_PER_INCH: f64 = 100.0;

/// The route is in the connector's parent frame. Carry page offsets into those axes and reverse the
/// signed left distance if the groups between that frame and the page mirror it.
fn anchor_in_parent(reader: &Reader<'_>, at: &ShapeRef, routed: &Routed, anchor: &Anchored) -> Option<P> {
    let (flip_x, flip_y) = reader.group_flips(at);
    let local = Anchored { t: anchor.t, d: if flip_x != flip_y { -anchor.d } else { anchor.d }, offset: reader.vector_from_page(at, anchor.offset) };
    anchored_point(&routed.points, &local)
}

/// The point of the polyline `points` that `anchor` names, and nothing for a route with no point. The distance along is `t` of the length **rounded to a whole px**, as the reader puts a
/// label where the file does; the point is `d` to the left of the leg that holds it, then `offset`. A route of no length has its label at its first point; a number that is not
/// finite is 0, and `t` is 0.5.
pub(crate) fn anchored_point(points: &[P], anchor: &Anchored) -> Option<P> {
    point_on_route(points, anchor, |length| (length * PX_PER_INCH).round() / PX_PER_INCH)
}

fn native_point(points: &[P], t: f64, d: f64) -> Option<P> {
    point_on_route(points, &Anchored { t, d, offset: (0.0, 0.0) }, |length| length)
}

fn point_on_route(points: &[P], anchor: &Anchored, distance: impl FnOnce(f64) -> f64) -> Option<P> {
    let first = *points.first()?;
    let legs = points.windows(2).filter_map(|leg| {
        let &[a, b] = leg else { return None };
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        (len > 0.0).then_some((a, b, len))
    });
    let total: f64 = legs.clone().map(|leg| leg.2).sum();
    let t = if anchor.t.is_finite() { anchor.t.clamp(0.0, 1.0) } else { 0.5 };
    if !total.is_finite() {
        return None;
    }
    let wanted = distance(t * total).clamp(0.0, total);
    // The first leg that reaches `wanted` holds the place (the corner between two belongs to the leg that ends there, and the start to the first). Every leg has a length.
    let mut walked = 0.0;
    let mut placed: Option<(P, P)> = None;
    for (a, b, len) in legs {
        if walked + len >= wanted {
            let f = ((wanted - walked) / len).clamp(0.0, 1.0);
            placed = Some(((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f), ((b.0 - a.0) / len, (b.1 - a.1) / len)));
            break;
        }
        walked += len;
    }
    let ((x, y), direction) = placed.unwrap_or((first, (0.0, 0.0)));
    let finite = |v: f64| if v.is_finite() { v } else { 0.0 };
    let (d, ox, oy) = (finite(anchor.d), finite(anchor.offset.0), finite(anchor.offset.1));
    // The left of the way, for a page whose y runs up: the direction turned a quarter the other way round.
    Some((x - direction.1 * d + ox, y + direction.0 * d + oy))
}

/// Places an imported label at its anchor along `routed` by writing `TxtPinX` and `TxtPinY` in the connector's frame.
/// The import supplies the text angle formula, size, local pin and background. None for a route with no point.
pub(crate) fn anchored_writes(reader: &Reader<'_>, at: &ShapeRef, routed: &Routed, anchor: &Anchored) -> Vec<(SheetRef, CellWrite)> {
    let Some(place) = anchor_in_parent(reader, at, routed, anchor) else { return Vec::new() };
    let sheet = SheetRef::Shape(at.clone());
    let local = routed.pose.down(place);
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    for (name, value) in [("TxtPinX", local.0), ("TxtPinY", local.1)] {
        if value.is_finite() && (reader.number(&sheet, name) - value).abs() > SAME {
            let write = CellWrite {
                addr: CellAddr::direct(name),
                edit: CellEdit::Value(Value::from_text(&number_text(value))),
                origin: WriteOrigin::Drawing,
            };
            writes.push((sheet.clone(), write));
        }
    }
    writes
}

/// Writes the cells of labels ([`writes_for`]), of one connector or of many, in one batch. A guarded cell is kept as it is (`WriteOutcome::KeptGuarded`): a label
/// that a file pinned stays where it is, and the edit goes on.
pub(crate) fn write(doc: &mut Document, writes: Vec<(SheetRef, CellWrite)>) -> Result<(), Problem> {
    if writes.is_empty() {
        return Ok(());
    }
    doc.write_batch(writes)?;
    Ok(())
}

/// For every finite connector angle and all four flip states, rerouting keeps the imported formulas, including the plain child rotations.
/// An absent formula, an unrelated formula and a non-finite degree literal request a replacement. The 22-byte prefix comparison fits in 24 unwinds.
#[cfg(kani)]
#[kani::proof]
#[kani::unwind(24)]
fn rerouting_preserves_imported_label_angle_formulas() {
    let angle: f64 = kani::any();
    kani::assume(angle.is_finite());
    let flip_x: bool = kani::any();
    let flip_y: bool = kani::any();
    let flipped_once = flip_x != flip_y;
    let preserves = |formula| routed_label_angle(Some(formula), angle, flipped_once).is_none();
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(0 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(-30 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(12.5 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(-75 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(-40 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(32.5 deg-Angle)"));

    assert!(!preserves("Angle/2"));
    assert!(!preserves("IF(FlipX=FlipY,1,-1)*(NaN deg-Angle)"));
    assert!(routed_label_angle(None, angle, flipped_once).is_some());
    kani::cover!(flipped_once && angle < 0.0, "a reflected connector with a negative rotation");
    kani::cover!(!flipped_once && angle > 0.0, "a connector with matching flips and a positive rotation");
}

#[cfg(kani)]
mod native_label_proofs;

#[cfg(kani)]
mod angle_edit_proofs {
    use super::*;
    use crate::draw::read::Pose;
    use std::cell::Cell;

    // A thread-local bit observes the stub call independently of its return value. With an atomic
    // bit, Kani 0.68 with debug info gave Ordering::Relaxed the same address as the writable bit.
    thread_local! {
        static AUTOMATIC: Cell<bool> = const { Cell::new(false) };
    }

    fn observe_automatic_rule(_: Option<&str>, _: f64, _: bool) -> Option<f64> {
        AUTOMATIC.set(true);
        None
    }

    /// The imported cell remains in its own frame. Its eventual page angle depends on the frame and the formula.
    #[kani::proof]
    #[kani::stub(routed_label_angle, observe_automatic_rule)]
    #[kani::unwind(2)]
    fn rerouting_keeps_explicit_imported_text_angles() {
        let held = f64::from_bits(kani::any());
        let angle = f64::from_bits(kani::any());
        kani::assume(held.is_finite() && angle.is_finite());
        let pose = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle, flip_x: kani::any(), flip_y: kani::any() };
        let routed = Routed { points: Vec::new(), pose, ours: kani::any() };
        let source = if kani::any() { "-40 deg-Angle" } else { "Angle/2" };
        let formula = kani::any::<bool>().then_some(source);
        let edit = angle_edit(formula, held, &routed, routed.ours);
        let automatic = AUTOMATIC.get();
        if routed.ours || (formula.is_none() && held == 0.0) {
            assert!(automatic);
        } else {
            assert!(!automatic);
            assert!(edit.is_none());
        }
        std::mem::forget(edit);
        let imported = !routed.ours;
        kani::cover!(imported & formula.is_some() & (held.to_bits() == 0), "formula with a positive zero cache");
        kani::cover!(imported & formula.is_some() & (held.to_bits() == (-0.0f64).to_bits()), "formula with a negative zero cache");
        kani::cover!(imported & formula.is_none() & (held < 0.0) & (angle == 0.0), "negative local constant in a level frame");
        kani::cover!(imported & formula.is_none() & (held > 0.0) & (angle != 0.0), "positive local constant in a turned frame");
        kani::cover!(imported & formula.is_none() & (held.to_bits() == 1), "smallest positive local constant");
        kani::cover!(imported & automatic & (held.to_bits() == 0), "bare positive zero takes the automatic rule");
        kani::cover!(imported & automatic & (held.to_bits() == (-0.0f64).to_bits()), "bare negative zero takes the automatic rule");
        // writes_for admits native labels here only after its separate automatic/authored decision.
        kani::cover!(routed.ours & formula.is_none() & automatic & (held != 0.0), "an automatic native label with a nonzero cached angle");
        kani::cover!(!automatic & pose.flip_x & !pose.flip_y, "horizontal flip only");
        kani::cover!(!automatic & !pose.flip_x & pose.flip_y, "vertical flip only");
        kani::cover!(!automatic & pose.flip_x & pose.flip_y, "both flips");
        kani::cover!(!automatic & !pose.flip_x & !pose.flip_y, "neither flip");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn rerouting_selects_the_automatic_text_angle_edit() {
        use crate::draw::read::Pose;
        for (flip_x, flip_y) in [(false, false), (true, false), (false, true), (true, true)] {
            for angle in [0.0, 1.0] {
                let pose = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle, flip_x, flip_y };
                for ours in [false, true] {
                    let routed = Routed { points: Vec::new(), pose, ours };
                    for held in [-0.0, 0.0, 0.25] {
                        let edit = angle_edit(None, held, &routed, ours);
                        if (!ours && held != 0.0) || (angle == 0.0 && held == 0.0) {
                            assert!(edit.is_none());
                            continue;
                        }
                        let expected = if flip_x != flip_y { angle } else { -angle };
                        let value = match edit {
                            Some(CellEdit::Value(value)) if ours => value,
                            Some(CellEdit::Formula { formula, value: Some(value) }) if !ours => {
                                assert!(formula.is_parsed());
                                assert_eq!(formula.source.as_ref(), "IF(FlipX=FlipY,1,-1)*(0 deg-Angle)");
                                value
                            }
                            other => panic!("unexpected angle edit for {ours:?}, {pose:?}, {held}: {other:?}"),
                        };
                        assert_eq!(value.text().parse::<f64>().unwrap(), expected);
                    }
                }
            }
        }
    }

    fn near(a: Option<P>, b: P) -> bool {
        a.is_some_and(|a| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9)
    }

    #[test]
    fn native_midpoint_uses_half_of_the_unrounded_total_length() {
        let route = [(0.0, 0.0), (1.0, 0.0), (1.0, 4.0), (6.003, 4.0)];
        assert!(near(native_point(&route, 0.5, 0.0), (1.0015, 4.0)));
    }

    #[test]
    fn a_displaced_pin_follows_the_normal_of_its_new_supporting_leg() {
        // Rounded measurements from the clean native gesture vectors, in inches.
        let source = (3.750, 6.100);
        let bend = |y| [source, (3.897638, source.1), (3.897638, y), (7.150, y)];
        let initial = bend(4.300);
        let (t, d) = project_pin(&initial, (4.885900, 4.602163)).unwrap();
        assert!((t - 0.564596).abs() < 1e-6 && (d - 0.302163).abs() < 1e-6);
        for (points, expected) in [
            (bend(5.000).to_vec(), (5.190683, 5.302163)),
            (vec![source, (7.150, 6.100)], (5.669627, 6.402163)),
            (bend(1.100).to_vec(), (4.199800, 1.505030)),
            (initial.to_vec(), (4.885900, 4.602163)),
        ] {
            let pin = native_point(&points, t, d).unwrap();
            assert!((pin.0 - expected.0).hypot(pin.1 - expected.1) < 3e-6, "{pin:?} {expected:?}");
        }
        let target = (7.150, 4.300);
        let (t, d) = project_pin(&[source, target], (5.807087, 5.487989)).unwrap();
        let pin = native_point(&[source, (target.0, 5.000)], t, d).unwrap();
        assert!((pin.0 - 5.739603).hypot(pin.1 - 5.899419) < 3e-6, "{pin:?}");
    }

    #[test]
    fn the_middle_leg_of_an_odd_number_of_legs_is_the_one_in_the_middle() {
        // A Z: out 1, across 4, in 1.
        assert!(near(middle_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 4.0), (2.0, 4.0)]), (1.0, 2.0)));
        // One straight leg: its middle.
        assert!(near(middle_of(&[(0.0, 0.0), (4.0, 0.0)]), (2.0, 0.0)));
    }

    #[test]
    fn of_an_even_number_the_longer_of_the_two_in_the_middle_and_the_first_if_they_are_as_long() {
        // An L, 5 then 3: the first. 3 then 5: the second.
        assert!(near(middle_of(&[(0.0, 0.0), (5.0, 0.0), (5.0, 3.0)]), (2.5, 0.0)));
        assert!(near(middle_of(&[(0.0, 0.0), (3.0, 0.0), (3.0, 5.0)]), (3.0, 2.5)));
        assert!(near(middle_of(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)]), (2.0, 0.0)));
        // Four legs: the second and third are the middle two.
        assert!(near(middle_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (6.0, 2.0), (6.0, 3.0)]), (3.5, 2.0)));
    }

    #[test]
    fn a_route_of_no_length_or_no_points_has_its_point_or_none() {
        assert!(near(middle_of(&[(1.0, 1.0), (1.0, 1.0)]), (1.0, 1.0)));
        assert!(near(middle_of(&[(2.0, 3.0)]), (2.0, 3.0)));
        assert_eq!(middle_of(&[]), None);
    }

    #[test]
    fn the_turn_that_makes_the_text_upright_is_the_negative_of_the_angle_and_its_positive_under_one_flip() {
        assert!((upright(0.5, false) + 0.5).abs() < 1e-12);
        assert!((upright(0.5, true) - 0.5).abs() < 1e-12);
        // Brought into range: minus three quarters of a turn is a quarter turn the other way.
        assert!((upright(-3.0 * std::f64::consts::FRAC_PI_2, false) + std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    }

    fn anchor(t: f64, d: f64, offset: P) -> Anchored {
        Anchored { t, d, offset }
    }

    #[test]
    fn an_anchor_is_a_share_along_the_way_and_a_distance_to_the_left_of_it_and_then_an_offset() {
        // A way east of four inches: half along, a tenth of an inch to the left, which is north on a page whose y runs up.
        let east = [(0.0, 0.0), (4.0, 0.0)];
        assert!(near(anchored_point(&east, &anchor(0.5, 0.1, (0.0, 0.0))), (2.0, 0.1)));
        // Drawn the other way the same share is the same place and the left of the way is south.
        let west = [(4.0, 0.0), (0.0, 0.0)];
        assert!(near(anchored_point(&west, &anchor(0.25, 0.1, (0.0, 0.0))), (3.0, -0.1)));
        // The offset is added on the page, whatever the way's direction.
        assert!(near(anchored_point(&east, &anchor(0.0, 0.0, (0.2, -0.05))), (0.2, -0.05)));
        // A bent way of two inches: three quarters along is half way up the second leg, and the left of a way going up is west.
        let bent = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
        assert!(near(anchored_point(&bent, &anchor(0.75, 0.1, (0.0, 0.0))), (0.9, 0.5)));
        // The corner belongs to the leg that ends there: the share a half of the bent way is the corner, seen from the first leg, going east.
        assert!(near(anchored_point(&bent, &anchor(0.5, 0.1, (0.0, 0.0))), (1.0, 0.1)));
    }

    #[test]
    fn the_distance_along_is_a_whole_px_of_a_hundred_to_the_inch() {
        // 2.236 inches is 223.6 px, half of it 111.8 px, which draw.io rounds to 112 px: 1.12 inches, and not 1.118.
        let way = [(0.0, 0.0), (2.236, 0.0)];
        assert!(near(anchored_point(&way, &anchor(0.5, 0.0, (0.0, 0.0))), (1.12, 0.0)));
    }

    #[test]
    fn a_share_out_of_range_or_no_number_and_a_way_that_is_nothing_are_read_as_they_are_elsewhere() {
        let way = [(0.0, 0.0), (4.0, 0.0)];
        assert!(near(anchored_point(&way, &anchor(-3.0, 0.0, (0.0, 0.0))), (0.0, 0.0)), "before the start is the start");
        assert!(near(anchored_point(&way, &anchor(9.0, 0.0, (0.0, 0.0))), (4.0, 0.0)), "past the end is the end");
        assert!(
            near(anchored_point(&way, &anchor(f64::NAN, f64::INFINITY, (f64::NAN, 0.0))), (2.0, 0.0)),
            "no number is the middle, no distance, no offset"
        );
        assert_eq!(anchored_point(&[], &anchor(0.5, 0.0, (0.0, 0.0))), None);
        assert!(
            near(anchored_point(&[(1.0, 2.0)], &anchor(0.5, 0.3, (0.1, 0.1))), (1.1, 2.1)),
            "one point is a way of no length: the point, then the offset"
        );
        assert!(near(anchored_point(&[(1.0, 2.0), (1.0, 2.0)], &anchor(0.5, 0.3, (0.0, 0.0))), (1.0, 2.0)), "and two that are one");
        // A leg of no length in front of the way is passed over, and the way's direction is the first leg that has one.
        let jog = [(0.0, 0.0), (0.0, 0.0), (0.0, 2.0)];
        assert!(near(anchored_point(&jog, &anchor(0.5, 0.1, (0.0, 0.0))), (-0.1, 1.0)));
    }

    #[test]
    fn a_background_of_0_255_or_nothing_paints_nothing_and_any_colour_is_kept() {
        for none in [None, Some(""), Some("0"), Some("255"), Some(" 0 ")] {
            assert!(paints_nothing(none), "{none:?}");
        }
        for colour in [Some("#FFFFFF"), Some("#000000"), Some("2"), Some("1")] {
            assert!(!paints_nothing(colour), "{colour:?}");
        }
    }
}
