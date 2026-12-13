//! Reading the geometry of one shape for an edit of its points: the sections and rows in the shape's own frame, where each row ends, what each cell holds that an edit would
//! overwrite (a `GUARD`, or a formula of another cell), and why the shape, a section or a row may not be edited at all.

use diacraft_doc::{CellAddr, Document, EffectiveRow, FormulaSlot, Resolved, RowKey, ShapeRef, SheetRef};
use diacraft_formula::Expr;
use diacraft_geom::GeomRow;
use kurbo::{Affine, Point, Size};

use crate::draw::pen::edit::{MAX_CONTINUED_ROWS, end_of};
use crate::draw::protect::{CLEAR_LOCK, name_of};
use crate::draw::shapeops::{CRow, MAX_SECTIONS_PER_SHAPE, carry, why_not};
use crate::draw::{Pose, Problem, Reader, require_shape, units_per_inch};

/// The most rows of one shape an edit reads or lists: the cap.
pub(crate) const MAX_ROWS: usize = MAX_CONTINUED_ROWS;

/// The cells of a row that an edit may write.
const WRITTEN: [&str; 6] = ["X", "Y", "A", "B", "C", "D"];

/// What a cell holds that an edit would overwrite and must not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Binding {
    /// A `GUARD` protects the cell from a drag in the drawing window.
    Guarded,
    /// The cell holds a formula of another cell (a control handle's, `Controls.X1`): writing it would cut the binding.
    Bound,
}

/// A row of a section, in the shape's own frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Vr {
    /// The row's `IX`.
    pub ix: u32,
    /// The row type `T` as the shape holds it.
    pub kind: String,
    /// Whether the row is one of the relative kinds (`RelMoveTo`, `RelLineTo`, `RelEllipticalArcTo`), which stay relative when written.
    pub rel: bool,
    /// The row, in absolute coordinates of the shape's own frame (`shape_ops::carry`).
    pub row: CRow,
    /// The cells of the row that hold a `GUARD` or a formula of another cell: (cell, what).
    pub held: Vec<(&'static str, Binding)>,
}

impl Vr {
    /// The first of `cells` this row holds a `GUARD` or a binding in, if any.
    pub(crate) fn held_in(&self, cells: &[&str]) -> Option<(&'static str, Binding)> {
        self.held.iter().find(|(name, _)| cells.contains(name)).copied()
    }

    /// Where the row ends, in the shape's frame.
    pub(crate) fn end(&self) -> Option<Point> {
        end_of(&self.row)
    }
}

/// A `Geometry` section.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sec {
    /// The section's `IX`.
    pub ix: u32,
    pub no_show: bool,
    /// A row the section holds is one this edit cannot read or keep (an `InfiniteLine`, a row of a type it does not know): the section is shown and not edited.
    pub unkept: Option<String>,
    pub rows: Vec<Vr>,
}

impl Sec {
    /// Whether the path ends where it began: a closing row on the first vertex (an `Ellipse` is whole).
    pub(crate) fn closed(&self) -> bool {
        if matches!(self.rows.as_slice(), [only] if matches!(only.row, CRow::Ellipse { .. })) {
            return true;
        }
        let (Some(first), Some(last)) = (self.rows.first().and_then(Vr::end), self.rows.last().and_then(Vr::end)) else { return false };
        let scale = 1.0 + first.x.abs().max(first.y.abs());
        self.rows.len() > 2 && first.distance(last) <= 1.0e-9 * scale
    }

    pub(crate) fn position(&self, row: u32) -> Option<usize> {
        self.rows.iter().position(|r| r.ix == row)
    }
}

/// What an edit reads of one shape.
#[derive(Clone, Debug)]
pub(crate) struct Model {
    pub id: u32,
    pub page: u32,
    pub at: ShapeRef,
    pub pose: Pose,
    /// `Width` and `Height`.
    pub size: (f64, f64),
    /// `LockCalcWH`: the frame is kept.
    pub keep_frame: bool,
    /// Drawing units to a paper inch on the page.
    pub k: f64,
    pub sections: Vec<Sec>,
    /// The shape has more rows than are read or listed.
    pub cut: bool,
    /// Why the shape is not edited at all, in words: a kind of shape, a lock, a layer, no geometry.
    pub reason: Option<String>,
}

impl Model {
    pub(crate) fn size(&self) -> Size {
        Size::new(self.size.0, self.size.1)
    }

    /// A point of the shape's own frame on the page.
    pub(crate) fn up(&self, p: Point) -> (f64, f64) {
        self.pose.up((p.x, p.y))
    }

    /// A point of the page in the shape's own frame.
    pub(crate) fn down(&self, p: (f64, f64)) -> Point {
        let q = self.pose.down(p);
        Point::new(q.0, q.1)
    }

    /// Refuses a shape that takes no edit at all, in words: a kind of shape, a lock, no geometry, or more rows than are read.
    pub(crate) fn require_shape(&self) -> Result<(), Problem> {
        match (&self.reason, self.cut) {
            (Some(why), _) => Err(Problem::failed(why.clone())),
            (None, true) => {
                Err(Problem::failed(format!("shape {} has more than {MAX_ROWS} rows, and a shape of more than {MAX_ROWS} is not edited", self.id)))
            }
            (None, false) => Ok(()),
        }
    }

    /// The row at place `at` of the section at place `si`.
    pub(crate) fn row(&self, si: usize, at: usize) -> Result<&Vr, Problem> {
        self.sections.get(si).and_then(|s| s.rows.get(at)).ok_or_else(|| Problem::failed("the row went away"))
    }

    /// A direction in the shape's own frame (radians) as it lies on the page: the shape's turn and flips applied.
    pub(crate) fn turn_of(&self, local: f64) -> f64 {
        let v = self.pose.up_vector((local.cos(), local.sin()));
        v.1.atan2(v.0)
    }

    /// A direction on the page (radians) in the shape's own frame: [`Model::turn_of`] the other way.
    pub(crate) fn frame_angle(&self, page: f64) -> f64 {
        let v = self.pose.down_vector((page.cos(), page.sin()));
        v.1.atan2(v.0)
    }

    /// The index of the section whose `IX` is `section`.
    pub(crate) fn section_at(&self, section: u32) -> Result<usize, Problem> {
        self.sections.iter().position(|s| s.ix == section).ok_or_else(|| Problem::bad(format!("shape {} has no section {section}", self.id)))
    }

    /// The section `section` and the place of its row `row`, in words when either is not there.
    pub(crate) fn locate(&self, section: u32, row: u32) -> Result<(usize, usize), Problem> {
        let si = self.section_at(section)?;
        let at = self.sections.get(si).and_then(|s| s.position(row));
        at.map(|at| (si, at)).ok_or_else(|| Problem::bad(format!("section {section} of shape {} has no row {row}", self.id)))
    }

    /// Why the shape, or its section `si`, takes no edit, in words: the whole shape first, then a hidden section, then rows this edit cannot keep, then the cap.
    pub(crate) fn refusal(&self, si: usize) -> Option<String> {
        if let Some(why) = &self.reason {
            return Some(why.clone());
        }
        if self.cut {
            return Some(format!("shape {} has more than {MAX_ROWS} rows, and a shape of more than {MAX_ROWS} is not edited", self.id));
        }
        let sec = self.sections.get(si)?;
        if sec.no_show {
            return Some(format!("section {} of shape {} is hidden (`NoShow`), so it takes no edit", sec.ix, self.id));
        }
        sec.unkept.clone()
    }

    /// The refusal for the section `si`, as a `Problem`.
    pub(crate) fn require(&self, si: usize) -> Result<(), Problem> {
        match self.refusal(si) {
            Some(why) => Err(Problem::failed(why)),
            None => Ok(()),
        }
    }

    /// The name of a cell of a row, as a formula writes it: `Geometry1.X3` for the `X` of the row `IX` 3 of the section `IX` 0.
    pub(crate) fn cell_name(&self, section: u32, row: u32, cell: &str) -> String {
        format!("Geometry{}.{cell}{row}", section.saturating_add(1))
    }

    /// Refuses an edit that would overwrite a cell of `row` of the section `si` that holds a `GUARD` or a formula of another cell, in words that name it.
    pub(crate) fn require_free(&self, si: usize, row: &Vr, cells: &[&str]) -> Result<(), Problem> {
        let Some((cell, how)) = row.held_in(cells) else { return Ok(()) };
        let section = self.sections.get(si).map_or(0, |s| s.ix);
        let name = self.cell_name(section, row.ix, cell);
        Err(Problem::failed(match how {
            Binding::Guarded => format!("{name} holds GUARD, so the drawing window does not change it: the edit is refused"),
            Binding::Bound => format!(
                "{name} holds a formula of another cell (a control handle's, say), so writing it would cut the binding: move that cell instead"
            ),
        }))
    }
}

/// What a formula holds that an edit may not overwrite: `GUARD` anywhere, else any name but `Width` and `Height`, else nothing.
fn binding_of(expr: &Expr) -> Option<Binding> {
    let mut found = None;
    let mut stack = vec![expr];
    let mut steps = 0_usize;
    while let Some(next) = stack.pop() {
        steps += 1;
        if steps > 100_000 {
            return Some(Binding::Bound);
        }
        match next {
            Expr::Ref(cell) => {
                let own = cell.qualifiers.is_empty()
                    && matches!(cell.path.as_slice(), [only] if only.index.is_none() && (only.name.eq_ignore_ascii_case("Width") || only.name.eq_ignore_ascii_case("Height")));
                if !own {
                    found = Some(Binding::Bound);
                }
            }
            Expr::Call(call) => {
                if call.is("GUARD") {
                    return Some(Binding::Guarded);
                }
                found = Some(Binding::Bound);
                stack.extend(call.args.iter().flatten());
            }
            Expr::Unary(_, inner) | Expr::Percent(inner) => stack.push(inner),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    found
}

/// What the formula a resolved cell holds is to an edit: `None` for a constant, or a formula of `Width` and `Height` only.
fn binding_in(found: &Resolved<'_>) -> Option<Binding> {
    let cell = found.formula.cell?;
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    match &formula.ast {
        Ok(expr) => binding_of(expr),
        // A formula that does not parse cannot be told from one that reads another cell.
        Err(_) => Some(Binding::Bound),
    }
}

fn held_cells(row: &EffectiveRow<'_>) -> Vec<(&'static str, Binding)> {
    WRITTEN
        .iter()
        .filter_map(|name| {
            let (_, found) = row.cells.iter().find(|(n, _)| n.as_str() == *name)?;
            binding_in(found).map(|how| (*name, how))
        })
        .collect()
}

/// What reading one row gave.
enum Read {
    Row(Box<Vr>),
    /// An `InfiniteLine`: read, and carried to no row.
    Infinite,
    /// A row the renderer leaves out, or one keyed by name.
    Unreadable,
}

/// A row as the shape's own frame has it.
fn read_row(reader: &Reader<'_>, sheet: &SheetRef, key: &diacraft_doc::SectionKey, row: &EffectiveRow<'_>, size: (f64, f64)) -> Read {
    let RowKey::Ix(ix) = row.key else { return Read::Unreadable };
    let (geom, left_out) = reader.worked().geom_rows(sheet, key, std::slice::from_ref(row));
    let ([one], 0) = (geom.as_slice(), left_out) else { return Read::Unreadable };
    let rel = matches!(one, GeomRow::RelMoveTo { .. } | GeomRow::RelLineTo { .. } | GeomRow::RelEllipticalArcTo { .. });
    let Some(crow) = carry(std::slice::from_ref(one), size, Affine::IDENTITY).into_iter().next() else { return Read::Infinite };
    let kind = row.row_type.as_deref().unwrap_or("").to_owned();
    Read::Row(Box::new(Vr { ix, kind, rel, row: crow, held: held_cells(row) }))
}

fn flag(reader: &Reader<'_>, sheet: &SheetRef, ix: Option<u32>, name: &str) -> bool {
    let n = reader.addr_number(sheet, &CellAddr::in_section("Geometry", ix, name));
    n != 0.0 && !n.is_nan()
}

/// Reads the sections of a section key list into the model.
fn read_sections(reader: &Reader<'_>, sheet: &SheetRef, keys: &[diacraft_doc::SectionKey], model: &mut Model) {
    let res = reader.resolver();
    let mut total = 0_usize;
    for key in keys {
        let mut sec = Sec { ix: key.ix.unwrap_or(0), no_show: flag(reader, sheet, key.ix, "NoShow"), unkept: None, rows: Vec::new() };
        let held = res.rows_held(sheet, key).unwrap_or(0);
        total = total.saturating_add(held);
        if total > MAX_ROWS {
            model.cut = true;
            model.sections.push(sec);
            continue;
        }
        let Some(Ok(effective)) = res.effective_rows_within(sheet, key, held) else {
            model.cut = true;
            model.sections.push(sec);
            continue;
        };
        for row in &effective {
            match read_row(reader, sheet, key, row, model.size) {
                Read::Row(vr) => sec.rows.push(*vr),
                Read::Infinite => {
                    sec.unkept =
                        Some(format!("section {} of shape {} holds an infinite line, which an edit of its points cannot keep", sec.ix, model.id))
                }
                Read::Unreadable => {
                    let named = match row.key {
                        RowKey::Ix(n) => format!("row {n}"),
                        RowKey::Name(_) => "a row keyed by name".to_owned(),
                    };
                    sec.unkept = Some(format!("{named} of section {} of shape {} cannot be read, so the section is not edited", sec.ix, model.id));
                }
            }
        }
        model.sections.push(sec);
    }
}

/// Reads shape `id` of page `page` for an edit of its points. A shape that is not there is a bad call; a shape that cannot be edited is read with its reason, so a query can
/// say it.
pub(crate) fn read(doc: &Document, page: u32, id: u32) -> Result<Model, Problem> {
    let at = require_shape(doc, page, id)?;
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let mut model = Model {
        id,
        page,
        pose: reader.pose(&sheet),
        size: (reader.number(&sheet, "Width"), reader.number(&sheet, "Height")),
        keep_frame: {
            let n = reader.number(&sheet, "LockCalcWH");
            n != 0.0 && !n.is_nan()
        },
        k: units_per_inch(doc, page),
        at: at.clone(),
        sections: Vec::new(),
        cut: false,
        reason: None,
    };
    if at.path.len() != 1 {
        model.reason = Some(format!("shape {id} is a member of a group: its points are edited on a shape of the page itself"));
        return Ok(model);
    }
    if let Some(why) = why_not(doc, page, id, &at)? {
        model.reason = Some(why);
        return Ok(model);
    }
    let locked = reader.number(&sheet, "LockVtxEdit");
    if locked != 0.0 && !locked.is_nan() {
        model.reason =
            Some(format!("{} is locked against editing its vertices (`LockVtxEdit`), so it was not changed{CLEAR_LOCK}", name_of(doc, &at, id)));
    }
    let keys = match reader.resolver().effective_sections_within(&sheet, "Geometry", MAX_SECTIONS_PER_SHAPE) {
        Some(Ok(keys)) => keys,
        Some(Err(n)) => {
            model.cut = true;
            model.reason.get_or_insert_with(|| format!("shape {id} has {n} paths, and a shape of more than {MAX_SECTIONS_PER_SHAPE} is not edited"));
            return Ok(model);
        }
        None => {
            model.reason.get_or_insert_with(|| format!("shape {id} has no geometry: it has no points to edit"));
            return Ok(model);
        }
    };
    if keys.is_empty() {
        model.reason.get_or_insert_with(|| format!("shape {id} has no geometry: it has no points to edit"));
        return Ok(model);
    }
    read_sections(&reader, &sheet, &keys, &mut model);
    Ok(model)
}
