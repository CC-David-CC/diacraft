//! A label tied to a connector's route, written back as one of that connector's label cells (backwards).
//!
//! The draw.io reader makes each label cell beside a connector's text a text shape whose pin is `PNTX(PAR(POINTALONGPATH(Sheet.<c>!Geometry1.Path,<t>,<d>)))` (and `PNTY(...)`), plus its
//! offset. A shape that still holds that pin and stands beside a connector that is written as an edge is written as a child of the edge, so that it follows the connector in the program
//! that opens the file. A shape a person moved holds a value there and is an ordinary shape again; so is one the page past its tied labels placed by value (`drawio_label_not_tied`).
//!
//! **A label with a fill or a line of its own keeps them as an approximate box** (the owner's ruling of 2026-12-10): its fill is the cell's `labelBackgroundColor` and its line the
//! cell's `labelBorderColor`, which the reader reads back as the box. What of them a label has no place for (a pattern, a weight, a transparency, a shadow) is counted.
//!
//! **Work.** A shape's two pin formulas are read once; its connector's box is found once for all its labels (`Mapper::boxes`).

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, FormulaSlot, Shape, ShapeRef, ShapeType, SheetRef, TextPart};
use diacraft_formula::{BinaryOp, CellRef, Expr, Qualifier, Segment, UnaryOp};
use diacraft_mxfile::write::{Cell, Shape as Kind, number};
use diacraft_mxfile::write_file::FileCell;

use super::shape::{Drawn, Mapper, Node, Place, paint};
use super::{PX, edge, text};
use crate::draw::shown_parts_with;

/// The longest formula of a pin that is read.
const MAX_FORMULA: usize = 2_048;

/// The most `Geometry` sections of a label that are looked at.
const MAX_SECTIONS: usize = 1_024;

/// The width of the line round a box that the reader gives a `labelBorderColor`, inches, and how far a line may be from it and not be counted.
const BORDER_WEIGHT: (f64, f64) = (0.01, 0.0025);

/// The `Width` and `Height` formulas of a box that is as big as its text, as the reader writes them: such a box is written with no size, which draws it round the words again.
const SIZE_OF_TEXT: [(&str, &str); 2] = [("Width", "TEXTWIDTH(TheText)"), ("Height", "TEXTHEIGHT(TheText,Width)")];

/// Where the label cell of a tied label goes.
pub(super) struct Tied {
    /// The cell id of its connector.
    parent: String,
    shape: Kind,
    /// The `rotation` it needs, if any.
    rotation: Option<f64>,
    /// Whether the box has a width, which wraps its text.
    wraps: bool,
    paint: Paint,
}

/// The colours of the fill and the line a label draws, `#RRGGBB`, and whether the box loses something of them.
#[derive(Default)]
struct Paint {
    fill: Option<String>,
    line: Option<String>,
    approximated: bool,
}

/// What the formula of one pin of a tied label says.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pin {
    /// The connector's `ID`.
    connector: u32,
    /// The share of the connector's path from its begin, 0 to 1.
    share: f64,
    /// The distance to the left of the way of travel, in the connector's own frame.
    left: f64,
    /// What is added to the point along this axis, in the frame of the label's parent.
    added: f64,
}

/// The label cell of the shape of `node`, when it is a tied label. `wrapped` says whether its cell has a wrapper: a reader drops a label cell that has neither text nor wrapper.
pub(super) fn of(mapper: &mut Mapper<'_, '_>, node: &Node, shape: &Shape, wrapped: bool) -> Option<Tied> {
    let reader = mapper.reader;
    let sheet = node.sheet();
    if !node.left_out.is_empty() || shape.kind != ShapeType::Shape || !shape.children.is_empty() || shape.foreign.is_some() || reader.is_one_d(&sheet)
    {
        return None;
    }
    let x = pin(&shape.sheet.cells.get("PinX")?.formula, "PNTX")?;
    let y = pin(&shape.sheet.cells.get("PinY")?.formula, "PNTY")?;
    if (x.connector, x.share, x.left) != (y.connector, y.share, y.left) {
        return None;
    }
    // A label and its connector stand in one list: the page's, or one group's.
    let connector = mapper.refs.get(&x.connector)?.clone();
    if connector.owner != node.base.owner || outer(&connector) != outer(&node.base) || connector == node.base {
        return None;
    }
    if (!wrapped && !has_text(mapper, node))
        || mapper.glued_to.contains(&shape.id)
        || layers_of(mapper, &sheet) != layers_of(mapper, &SheetRef::Shape(connector.clone()))
    {
        return None;
    }
    let parent = mapper.ids.get(&x.connector)?.clone();
    if !mapper.is_edge(x.connector) {
        return None;
    }
    let paint = paint_of(mapper, &sheet)?;
    if paint.approximated {
        mapper.count("drawio_write_effect_dropped", shape);
    }
    // The distance is to the left of the way in the connector's own frame: a mirrored connector has that side on its right on the page.
    let left = if reader.is_mirrored(&connector) { -x.left } else { x.left };
    let added = reader.parent_vector_to_page(node.at(), (x.added, y.added));
    let of_its_text = SIZE_OF_TEXT.iter().all(|&(name, formula)| shape.sheet.cells.get(name).and_then(|cell| cell.formula.text()) == Some(formula));
    let (width, height) = if of_its_text { (0.0, 0.0) } else { (mapper.n(&sheet, "Width").abs(), mapper.n(&sheet, "Height").abs()) };
    let turn = edge::clockwise(node.turn(reader).to_degrees());
    // A label with no `rotation` takes the turn of the group its connector is in, so a level one in a turned group says 0.
    let group_turned = outer(&node.base).is_some_and(|at| edge::clockwise(Node::of(at).turn(reader).to_degrees()) != 0.0);
    Some(Tied {
        parent,
        shape: Kind::Label { x: 2.0 * x.share - 1.0, y: left * PX, offset: (added.0 * PX, -added.1 * PX), size: (width * PX, height * PX) },
        rotation: (turn != 0.0 || group_turned).then_some(turn),
        wraps: width > 0.0,
        paint,
    })
}

impl<'d> Mapper<'_, 'd> {
    /// The label cell of a tied label.
    pub(super) fn tied_label(&mut self, place: Place<'_, 'd>, label: text::Label, tied: Tied) -> Drawn {
        let Place { id, sheet, .. } = place;
        let mut style: Vec<(&'static str, String)> = vec![("edgeLabel", String::new())];
        style.extend(label.style);
        // The fill is behind the words; a background of the words' own stands only where there is no fill.
        if let Some(fill) = tied.paint.fill {
            style.retain(|(key, _)| *key != "labelBackgroundColor");
            style.push(("labelBackgroundColor", fill));
        }
        if let Some(line) = tied.paint.line {
            style.push(("labelBorderColor", line));
        }
        if tied.wraps {
            style.push(("whiteSpace", "wrap".to_owned()));
        }
        if let Some(rotation) = tied.rotation {
            style.push(("rotation", number(rotation)));
        }
        self.locks(&sheet, &mut style);
        let visible = !self.is_hidden(&sheet);
        (Cell { id, parent: tied.parent, label: label.value, style, link: None, shape: tied.shape }, None, visible)
    }
}

/// The shape that holds `at`, `None` for a shape of the page itself.
fn outer(at: &ShapeRef) -> Option<ShapeRef> {
    let (_, outer) = at.path.split_last()?;
    (!outer.is_empty()).then(|| ShapeRef { owner: at.owner, path: outer.to_vec() })
}

/// What the formula of a pin of a tied label says, `component` being `PNTX` or `PNTY`. `None` for any other formula.
fn pin(formula: &FormulaSlot, component: &str) -> Option<Pin> {
    let FormulaSlot::Local(formula) = formula else { return None };
    if formula.source.len() > MAX_FORMULA {
        return None;
    }
    let (point, added) = match formula.ast.as_ref().ok()? {
        Expr::Binary(BinaryOp::Add, point, by) => (&**point, literal(by)?),
        Expr::Binary(BinaryOp::Sub, point, by) => (&**point, -literal(by)?),
        point => (point, 0.0),
    };
    let Expr::Call(along) = only_argument(only_argument(point, component)?, "PAR")? else { return None };
    if !along.qualifiers.is_empty() || !along.is("POINTALONGPATH") {
        return None;
    }
    let [Some(Expr::Ref(path)), Some(share), Some(left)] = along.args.as_slice() else { return None };
    let share = literal(share).filter(|share| (0.0..=1.0).contains(share))?;
    Some(Pin { connector: path_owner(path)?, share, left: literal(left)?, added })
}

/// The one argument of the call of `name`, with no qualifier.
fn only_argument<'a>(expr: &'a Expr, name: &str) -> Option<&'a Expr> {
    let Expr::Call(call) = expr else { return None };
    if !call.qualifiers.is_empty() || !call.is(name) {
        return None;
    }
    let [Some(one)] = call.args.as_slice() else { return None };
    Some(one)
}

/// A number written as one, with its sign.
fn literal(expr: &Expr) -> Option<f64> {
    let n = match expr {
        Expr::Number(n) => n.quantity()?.stored,
        Expr::Unary(sign, inner) => {
            let Expr::Number(n) = &**inner else { return None };
            let n = n.quantity()?.stored;
            if *sign == UnaryOp::Minus { -n } else { n }
        }
        _ => return None,
    };
    n.is_finite().then_some(n)
}

/// The `ID` of the shape a reference `Sheet.<id>!Geometry1.Path` names.
fn path_owner(path: &CellRef) -> Option<u32> {
    let [Qualifier::Path(sheet)] = path.qualifiers.as_slice() else { return None };
    let [word, id] = sheet.as_slice() else { return None };
    let [section, field] = path.path.as_slice() else { return None };
    let named = |segment: &Segment, name: &str| segment.index.is_none() && segment.name.eq_ignore_ascii_case(name);
    if !named(word, "Sheet") || id.index.is_some() || !named(section, "Geometry1") || !named(field, "Path") {
        return None;
    }
    id.name.parse().ok()
}

/// Whether the shape shows any text: a character, or a field.
fn has_text(mapper: &Mapper<'_, '_>, node: &Node) -> bool {
    shown_parts_with(mapper.reader.resolver(), node.at()).iter().any(|part| match part {
        TextPart::Chars(chars) => !chars.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    })
}

/// The fill and the line the shape draws. `None` for a shape with more `Geometry` sections than are looked at, which stays a shape.
fn paint_of(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> Option<Paint> {
    let reader = mapper.reader;
    let Some(Ok(keys)) = reader.resolver().effective_sections_within(sheet, "Geometry", MAX_SECTIONS) else { return None };
    // Whether some shown section is not told to leave the fill or the line out.
    let draws = |left_out: &str| {
        keys.iter().any(|key| {
            let flag = |name: &str| reader.addr_number(sheet, &CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
            !flag("NoShow") && !flag(left_out)
        })
    };
    let n = |name: &str| mapper.n(sheet, name);
    let (fill_pattern, line_pattern) = (n("FillPattern"), n("LinePattern"));
    let filled = fill_pattern != 0.0 && draws("NoFill");
    let lined = line_pattern != 0.0 && draws("NoLine");
    let fill_lost = filled && (fill_pattern != 1.0 || n("FillForegndTrans") > 0.0 || n("FillGradientEnabled") != 0.0);
    let line_lost = lined && (line_pattern != 1.0 || n("LineColorTrans") > 0.0 || (n("LineWeight") - BORDER_WEIGHT.0).abs() > BORDER_WEIGHT.1);
    Some(Paint {
        fill: filled.then(|| paint(reader, sheet, "FillForegnd").unwrap_or_else(|| "#FFFFFF".to_owned())),
        line: lined.then(|| paint(reader, sheet, "LineColor").unwrap_or_else(|| "#000000".to_owned())),
        approximated: fill_lost || line_lost || (filled || lined) && n("ShdwPattern") != 0.0,
    })
}

/// The layers a shape is on, as its `LayerMember` says them.
fn layers_of(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> String {
    let found = mapper.reader.resolver().resolve(sheet, &CellAddr::direct("LayerMember"));
    found.and_then(|found| found.value.cell).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default()
}

/// The cells of a page, or of a copy, in the order they are written: each tied label right after its connector's cell and that connector's own label cell, wherever its shape stood, so that a
/// reader takes the connector's text before the others.
#[derive(Default)]
pub(super) struct Cells {
    cells: Vec<FileCell>,
    /// The tied labels, by their connector's cell id.
    tied: BTreeMap<String, Vec<FileCell>>,
}

impl Cells {
    /// A shape's cell, and the label cell that follows it for a connector whose text is turned.
    pub(super) fn push(&mut self, cell: FileCell, text_cell: Option<FileCell>) {
        if matches!(cell.cell.shape, Kind::Label { .. }) {
            self.tied.entry(cell.cell.parent.clone()).or_default().push(cell);
            return;
        }
        self.cells.push(cell);
        if let Some(text_cell) = text_cell {
            self.cells.push(text_cell);
        }
    }

    pub(super) fn finish(mut self) -> Vec<FileCell> {
        if self.tied.is_empty() {
            return self.cells;
        }
        let mut out = Vec::with_capacity(self.cells.len());
        let mut cells = std::mem::take(&mut self.cells).into_iter().peekable();
        while let Some(cell) = cells.next() {
            let edge = matches!(cell.cell.shape, Kind::Edge { .. }).then(|| cell.cell.id.clone());
            out.push(cell);
            let Some(edge) = edge else { continue };
            if let Some(own) = cells.next_if(|next| matches!(next.cell.shape, Kind::Label { .. }) && next.cell.parent == edge) {
                out.push(own);
            }
            out.extend(self.tied.remove(&edge).unwrap_or_default());
        }
        // Every tied label names an edge that is written. Nothing is lost if one did not.
        out.extend(self.tied.into_values().flatten());
        out
    }
}
