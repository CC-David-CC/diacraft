//! **Ducts that join** (item 6). DiaCraft's own way of doing what the support page describes, written in the cells of the
//! shapes, so that a file holds what the window shows and the drop or the move is one undo step.
//!
//! **When.** A duct of HVAC Ductwork that has connection points (not a line, a register or a piece of equipment), dropped or moved so that one of its points lies
//! within [`NEAR_PAPER`] of a point of another such duct on the page, on paper, joins it; of several, the nearest pair. A duct that holds the other already, or is held by it, is passed
//! over (a duct that follows another is moved with it, and is not joined again to it).
//!
//! **What is written.** With `A` the duct joined and `B` the duct that arrives, `i` and `j` their points:
//! * **it turns into place**: `B`'s `Angle` is `Sheet.A!Angle` plus the constant that makes its point face the other way from `A`'s (each point's `DirX`, `DirY`, as the page shows them);
//! * **it takes the size**: `B`'s duct width is `A`'s (`Prop.DuctWidth`): its `Height` where its width row follows its height, else the row itself; and its depth row the same
//!   where it does not follow the height;
//! * **it glues**: `B`'s `PinX` and `PinY` are formulas of `A`'s point `i` (`Sheet.A!PinX`, `Sheet.A!Connections.X<i>`, `Sheet.A!Angle`) less `B`'s own point `j` turned by its angle,
//!   so that `B` follows `A` when `A` moves, turns or is resized. A move of `B` itself writes its pin and lets go.
//!
//! Registers, grilles, diffusers and the equipment are never joined: their masters are not ducts.

use std::collections::HashMap;

use diacraft_calc::{Budget, CellAddress, EvalCtx, Value as Calc};
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, FormulaSlot, RowKey, ShapeRef, SheetRef, Value};

use crate::draw::{ConnectionPoint, Problem, Reader, settle, sheet_refs, write_cells};
use crate::stencil::{builtin_stencil, number_text, stencil_of_guid};

/// How near two connection points must be, in paper inches, for a duct to join another: a drop or a drag that lets go with its point on the other's (a snap puts it there).
const NEAR_PAPER: f64 = 0.08;

/// The most shapes of one edit looked at: a move of more ducts than this joins none (a move of a whole plan moves ducts that are joined already).
const MAX_ARRIVING: usize = 64;

/// The stencil of the ducts.
const STENCIL: &str = "hvac-ductwork.";

/// Each duct of HVAC Ductwork that joins, and its size rows that follow its height: what a join reads of the duct that arrives.
const DUCTS: [(&str, &[&str]); 16] = [
    ("branch-duct", WIDTH_DEPTH),
    ("straight-duct", WIDTH_DEPTH),
    ("vertical-duct", WIDTH_DEPTH),
    ("3-way-junction", WIDTH_DEPTH),
    ("beveled-junction", WIDTH_DEPTH),
    ("junction", WIDTH_DEPTH),
    ("miter-bend", &[]),
    ("tee-junction", &["DuctWidth", "DuctDepth", "DuctLength"]),
    ("variable-bend", &[]),
    ("y-junction", WIDTH_DEPTH),
    ("flexible-connection-1", WIDTH_DEPTH),
    ("flexible-connection-2", WIDTH_DEPTH),
    ("offset-transition", &["DuctWidth", "DuctLength"]),
    ("transition", &["DuctWidth", "DuctLength"]),
    ("damper-with-duct", WIDTH_DEPTH),
    ("vav-box", &[]),
];
const WIDTH_DEPTH: &[&str] = &["DuctWidth", "DuctDepth"];

/// The size rows of the master `id` that follow its height, when it is a duct that joins.
pub(super) fn ties(id: &str) -> Option<&'static [&'static str]> {
    let local = id.strip_prefix(STENCIL)?;
    DUCTS.iter().find(|(duct, _)| *duct == local).map(|(_, rows)| *rows)
}

/// The bytes the ducts' hook data takes in the program.
#[cfg(test)]
pub(super) fn table_bytes() -> usize {
    size_of_val(&DUCTS) + DUCTS.iter().map(|(id, rows)| id.len() + size_of_val(*rows)).sum::<usize>()
}

/// The master spec of a drawing master if it is a duct of HVAC Ductwork that joins: told by its identity (`BaseID`, else `UniqueID`) through the catalogue's table, no lookup by name.
fn duct_master(master: &diacraft_doc::Master) -> Option<&'static crate::stencil::MasterSpec> {
    let guid = master.raw.get("BaseID").or(master.unique_id.as_deref())?;
    let stencil = stencil_of_guid(guid).filter(|id| *id == "hvac-ductwork")?;
    let guid = guid.trim();
    let spec = builtin_stencil(stencil)?.masters().iter().find(|spec| spec.identities().iter().any(|own| own.eq_ignore_ascii_case(guid)))?;
    ties(spec.id).map(|_| spec)
}

/// Whether the top-level shape `id` of `page` is a duct that joins: found through the session's index of the page (`require_shape_indexed`), which reads the chunks an edit replaced
/// and not the whole list.
fn is_duct(doc: &Document, page: u32, id: u32) -> bool {
    let Ok(at) = crate::draw::require_shape_indexed(doc, page, id) else { return false };
    at.path.len() == 1 && doc.shape(&at).and_then(|shape| shape.master).and_then(|m| doc.master(m)).is_some_and(|m| duct_master(m.as_ref()).is_some())
}

/// A number a cell of a sheet works out to, if it is one.
fn evaluate(doc: &Document, sheet: &SheetRef, addr: CellAddr) -> Option<f64> {
    let mut ctx = EvalCtx::new(crate::measure::eval_options(), Budget::default());
    match diacraft_calc::evaluate(doc, &CellAddress::new(sheet.clone(), addr), &mut ctx) {
        Calc::Number(q) if q.stored.is_finite() => Some(q.stored),
        _ => None,
    }
}

fn row_value(row: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), "Value")
}

/// Whether the shape `a` holds a formula that names the shape `b` (`Sheet.<b>!`) in its pin or its angle.
fn holds(doc: &Document, a: &ShapeRef, b: u32) -> bool {
    let Some(shape) = doc.shape(a) else { return false };
    ["PinX", "PinY", "Angle"].iter().any(|name| {
        shape.sheet.cell(name).is_some_and(|cell| match &cell.formula {
            FormulaSlot::Local(formula) => sheet_refs(&formula.source).iter().any(|(_, _, id)| *id == b),
            _ => false,
        })
    })
}

/// A number written with every digit.
fn digits(n: f64) -> String {
    let text = format!("{n}");
    if text.contains('e') { number_text(n) } else { text }
}

/// The ducts `ids` of `page` that were dropped or moved join a duct their point arrived on: the caller's edit, which is then one undo step.
pub(super) fn arrive(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    if ids.is_empty() || ids.len() > MAX_ARRIVING {
        return Ok(());
    }
    // A drop or a move of no duct costs a look at the shapes it names (most edits of most drawings).
    if !ids.iter().any(|id| is_duct(doc, page, *id)) {
        return Ok(());
    }
    let Some(p) = doc.page(page) else { return Ok(()) };
    let mut known: HashMap<u32, Option<&'static crate::stencil::MasterSpec>> = HashMap::new();
    let ducts: Vec<(u32, ShapeRef, &'static crate::stencil::MasterSpec)> = p
        .shapes
        .iter()
        .enumerate()
        .filter_map(|(at, shape)| {
            let master = shape.master?;
            let spec = (*known.entry(master).or_insert_with(|| doc.master(master).and_then(|m| duct_master(m.as_ref()))))?;
            let at = u32::try_from(at).ok()?;
            Some((shape.id, ShapeRef { owner: diacraft_doc::Owner::Page(page), path: vec![at] }, spec))
        })
        .collect();
    if ducts.len() < 2 {
        return Ok(());
    }
    let near = NEAR_PAPER * crate::draw::units_per_inch(doc, page);
    // Each duct's points are read once for the call, and again after a join, which moves ducts.
    let mut points: HashMap<u32, Vec<ConnectionPoint>> = HashMap::new();
    for id in ids {
        let Some((_, b_at, b_spec)) = ducts.iter().find(|(d, ..)| d == id) else { continue };
        let found = {
            let reader = Reader::new(doc);
            let own = points.entry(*id).or_insert_with(|| reader.connection_points(b_at)).clone();
            let mut best: Option<(f64, u32, usize, usize)> = None;
            for (other, a_at, _) in ducts.iter().filter(|(d, ..)| d != id) {
                let theirs = points.entry(*other).or_insert_with(|| reader.connection_points(a_at));
                // This duct's nearest pair, if nearer than the best so far.
                let mut here = best;
                for (j, pb) in own.iter().enumerate() {
                    for (i, pa) in theirs.iter().enumerate() {
                        let d = (pa.x - pb.x).hypot(pa.y - pb.y);
                        if d <= near && here.is_none_or(|(least, ..)| d < least) {
                            here = Some((d, *other, i, j));
                        }
                    }
                }
                // Asked of a duct that would be chosen only: a duct that holds the other already, or is held by it, is passed over.
                if here != best && !holds(doc, b_at, *other) && !holds(doc, a_at, *id) {
                    best = here;
                }
            }
            best
        };
        if let Some((_, other, i, j)) = found {
            let (_, a_at, _) = ducts.iter().find(|(d, ..)| *d == other).ok_or_else(|| Problem::failed("the duct went away"))?;
            join(doc, page, (other, a_at.clone(), i), (*id, b_at.clone(), j), b_spec)?;
            points.clear();
        }
    }
    Ok(())
}

/// Joins the duct `b` by its point `j` to the duct `a` at its point `i`.
fn join(
    doc: &mut Document,
    page: u32,
    (a, a_at, i): (u32, ShapeRef, usize),
    (b, b_at, j): (u32, ShapeRef, usize),
    b_spec: &crate::stencil::MasterSpec,
) -> Result<(), Problem> {
    let before = doc.clone();
    let (a_sheet, b_sheet) = (SheetRef::Shape(a_at), SheetRef::Shape(b_at));
    let reader = Reader::new(doc);
    let (pa, pb) = (
        reader.connection_points(match &a_sheet {
            SheetRef::Shape(at) => at,
            _ => return Ok(()),
        }),
        reader.connection_points(match &b_sheet {
            SheetRef::Shape(at) => at,
            _ => return Ok(()),
        }),
    );
    let (Some(pa), Some(pb)) = (pa.get(i).copied(), pb.get(j).copied()) else { return Ok(()) };
    let (pose_a, pose_b) = (reader.pose(&a_sheet), reader.pose(&b_sheet));
    // The way B's point faces in B's frame, its flips kept (the page's way turned back by B's angle).
    let (s, c) = (-pose_b.angle).sin_cos();
    let local = (pb.dir_x * c - pb.dir_y * s, pb.dir_x * s + pb.dir_y * c);
    let turn = if pa.dir_x.hypot(pa.dir_y) > 1e-12 && local.0.hypot(local.1) > 1e-12 {
        (-pa.dir_y).atan2(-pa.dir_x) - local.1.atan2(local.0)
    } else {
        pose_b.angle
    };
    let offset = turn - pose_a.angle;
    let sign = |flip: bool| if flip { "-1" } else { "1" };
    let w = format!("Sheet.{a}!");
    let (ni, nj) = (i + 1, j + 1);
    let ax = format!("({}*({w}Connections.X{ni}-{w}LocPinX))", sign(pose_a.flip_x));
    let ay = format!("({}*({w}Connections.Y{ni}-{w}LocPinY))", sign(pose_a.flip_y));
    let bx = format!("({}*(Connections.X{nj}-LocPinX))", sign(pose_b.flip_x));
    let by = format!("({}*(Connections.Y{nj}-LocPinY))", sign(pose_b.flip_y));
    let pin_x = format!("{w}PinX+{ax}*COS({w}Angle)-{ay}*SIN({w}Angle)-({bx}*COS(Angle)-{by}*SIN(Angle))");
    let pin_y = format!("{w}PinY+{ax}*SIN({w}Angle)+{ay}*COS({w}Angle)-({bx}*SIN(Angle)+{by}*COS(Angle))");
    let angle = format!("{w}Angle+{}", digits(offset));
    let formula = |text: &str, unit: &str| CellEdit::Cell(Cell::with_formula(text, None).with_unit(unit));
    let mut writes = vec![
        (b_sheet.clone(), CellAddr::direct("Angle"), formula(&angle, "DEG")),
        (b_sheet.clone(), CellAddr::direct("PinX"), formula(&pin_x, "MM")),
        (b_sheet.clone(), CellAddr::direct("PinY"), formula(&pin_y, "MM")),
    ];
    // The size of the duct it joins (its width, and its depth where that does not follow the height).
    let tied = |row: &str| ties(b_spec.id).is_some_and(|rows| rows.contains(&row));
    if let Some(width) = evaluate(doc, &a_sheet, row_value("DuctWidth")) {
        if tied("DuctWidth") {
            writes.push((b_sheet.clone(), CellAddr::direct("Height"), CellEdit::Value(Value::from_text(&number_text(width)))));
        } else {
            writes.push((
                b_sheet.clone(),
                row_value("DuctWidth"),
                CellEdit::Cell(Cell::constant(Value::from_text(&number_text(width))).with_unit("MM")),
            ));
        }
    }
    if !tied("DuctDepth")
        && let Some(depth) = evaluate(doc, &a_sheet, row_value("DuctDepth"))
        && evaluate(doc, &b_sheet, row_value("DuctDepth")).is_some()
    {
        writes.push((b_sheet.clone(), row_value("DuctDepth"), CellEdit::Cell(Cell::constant(Value::from_text(&number_text(depth))).with_unit("MM"))));
    }
    write_cells(doc, writes)?;
    settle(doc, &before, page, &[b], &[])
}
