//! Library shapes drawn as DiaCraft's own masters (S-R50 to S-R56): the step of the engine
//! between the reader and the finish that makes each shape the reader marked an **instance of the master the key table names** (`diacraft_mxfile::library`).
//!
//! A `figure` row's shape needs no master: the reader draws its outline itself, counts it as drawn and puts no mark on it, so this step leaves it alone.
//!
//! The reader makes a shape with a `master` row as S-R13's stand-in (a box, with the file's fill, line and text, and its draw.io name in `User` rows) and marks it with three more `User` rows
//! ([`MARK_MASTER`] and the two after it), counted as drawn and not as a stand-in. [`swap_library_shapes`] reads the marks, in every path that reads a draw.io file (the window's open,
//! the command line, the MCP server and a paste, which all go through [`super::open`], [`super::read_unattended`] and `external::drawio`), and for each marked shape:
//!
//! * brings the master into the drawing **once** as a drop does (`stencil::ensure_master_in`), charged to the room the open has: a master that does not fit, or does not
//!   resolve, leaves its shapes as the stand-ins they were, and the count goes back to `drawio_shape_approximated` ([`back_to_stand_ins`]). **A master that is a group is charged with the
//!   members of every instance of it too**, before any is made: a file says each in a few bytes, and an instance lists members that hold outlines of their own ([`members_cost`]);
//! * makes the sheet an instance of it: `Master` names it, its `Type` is the master shape's, the stand-in's own `Geometry` sections go so that the master's outline shows, and every other
//!   local cell stays: the box and the pose, the fill, the line, `Rounding`, the text and its rows, the data, the locks, and the `User` rows `drawio_shape`, `drawio_icon` and
//!   `drawio_icon_key`. The marks go;
//! * **the text block**: a label in its box has the cells that place it (`TxtPinX` and the rest) and its margins (`LeftMargin` and the rest) taken off, so that the master's text block shows as the
//!   master has it: a block that is not the box (a BPMN event's under it, a C4 person's body) is not moved again by the file's spacing, which a save writes from where the block is, so that a
//!   label would slip down its shape with each save and reopen. A label outside the box or turned keeps them;
//! * **a frame turned by `direction`**: the reader gave an annotation the turned frame and kept the word in `User.drawio_turned`; this step gives the instance the block that keeps its label
//!   level there (`TxtAngle`, and for a quarter turn the master's two sizes of the block changed about), where the label is in its box;
//! * **the connection points**: a shape with a `points` list keeps its rows as its own, in place of the master's (the master's other rows are deleted
//!   here); a shape with the four standard rows loses them and has the master's, and a connector glued to one of the four is **glued to the master's row at the same place** (within 0.5 px, as
//!   the page sees them), or, when the master has none there, the row stays as the shape's own beside the master's; a row the reader added for a fixed end is kept in the same way;
//! * **the parts of a master that is a group** take neither the fill nor the line from their group, so each is given the file's, but for what its master shape sets itself: a face of
//!   a cube keeps its shade of the group's fill, and the eyes of a smiling face stay filled with the line colour ([`paint_parts`]);
//! * **a master that is a line** (the notched and the striped arrow) has its two ends put where the arrow's box has its tail and its tip, and is as high as the master draws it,
//!   so that its box, its text block and its connection points are a box's ([`lay_as_line`]);
//! * **the label is the shape's own**: a master that holds words of its own (a C4 shape's data) shows none of them on a shape with no label, and a master group whose name is on
//!   a member (a BPMN shape) takes the typing itself (`IsTextEditTarget` 1), so that the file's label stays the one that is edited and saved.
//!
//! **What it costs**: one pass over the pages' shapes to find the marks (nothing at all for a file the reader marked none in), one trial of each distinct master in a drawing of its own, and
//! for each mark a walk down its path to the shape. The members of the instances are listed with one index of the pages' shapes in use, so that a page is read a chunk at a time and not
//! whole for each instance. The positions of a master's rows are worked out only for the shapes whose standard rows a connector is glued to, in one reader of the
//! drawing for all of them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Connect, Connects, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Page, Row, Section, SectionKey, Shape, ShapeList, ShapeRef,
    ShapeType, Sheet, SheetRef, Text, Value,
};
use diacraft_mxfile::error::shown;
use diacraft_mxfile::library::{self, MARK_MASTER, MARK_POINTS, MARK_STANDARD_POINTS, MARK_TEXT, MARK_TEXT_INSIDE};
use diacraft_mxfile::report::{NAME_CHARS, warn};
use diacraft_mxfile::{OnConnector, Report};
use diacraft_sheetxml::model::held_bytes_of;

use crate::draw::page_index::{InUse, KeptPageIndex};
use crate::draw::{Reader, line_frame_cells, line_thickness};
use crate::stencil::{self, Units};

/// How near a row of the master must be to a row of the shape's own to take a connector's glue, in inches: 0.5 px at 100 px to the inch.
const WITHIN: f64 = 0.005;

/// The first row of the shape's own the four standard rows leave free: the rows the reader added for fixed ends come from it on.
const STANDARD_ROWS: u32 = 4;

/// The `ToPart` of a connect to the first row of a shape's connection points: row `ix` is `ToPart` 100 plus `ix`.
const TO_PART_BASE: u32 = 100;

/// The cells of the text block that place it in the box, and its margins, which a save writes with the block's place in the box.
const TEXT_PLACE_CELLS: [&str; 11] =
    ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtWidth", "TxtHeight", "TxtAngle", "LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// The master's own sizes of the text block of a Text Annotation, as formulas, and how a block level in a frame turned a quarter is sized: as wide as the shape is high. The master's
/// `TxtHeight` formula for the block's width, and its `TxtWidth` for the height.
const TURNED_BLOCK: [(&str, &str, f64); 2] = [("TxtWidth", "Height*1", 1.0), ("TxtHeight", "Width*0.9", 0.9)];

/// The cells of a fill and a line that a draw.io style gives a shape.
const PAINT_CELLS: [&str; 9] =
    ["FillForegnd", "FillForegndTrans", "FillBkgnd", "FillBkgndTrans", "FillPattern", "LineColor", "LineColorTrans", "LinePattern", "LineWeight"];

/// For each part of a master that is a group, by the `ID` of its shape in the master: the cells of [`PAINT_CELLS`] it does not take from the file.
type KeptPaint = HashMap<u32, Vec<&'static str>>;

/// How many connection rows a shape has of its own, as the reader marked it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Points {
    /// The four standard rows.
    Standard,
    /// The rows of a `points` list, or none.
    Listed,
}

/// A shape the reader marked.
struct Mark {
    /// The page's place in the drawing.
    page: usize,
    /// The shape's place in the page's tree: the position of each shape on the way down, from the page's own list.
    path: Vec<u32>,
    id: u32,
    /// The index of the master's id in [`Marks::targets`], and of the key and name in [`Marks::keys`].
    target: usize,
    key: usize,
    points: Points,
    inside: bool,
}

/// Every mark of a drawing, and the texts the marks name once each.
#[derive(Default)]
struct Marks {
    list: Vec<Mark>,
    targets: Vec<String>,
    /// The table key of a shape and its draw.io name, which the counts of the report name them by.
    keys: Vec<(String, String)>,
}

impl Marks {
    fn intern(table: &mut Vec<String>, text: &str) -> usize {
        match table.iter().position(|t| t == text) {
            Some(at) => at,
            None => {
                table.push(text.to_owned());
                table.len().saturating_sub(1)
            }
        }
    }
}

/// The text of the `User` row `name` of a sheet.
fn user_text(sheet: &Sheet, name: &str) -> Option<String> {
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "User" && s.ix.is_none())?;
    let row = section.rows.iter().find(|r| r.name.as_deref() == Some(name))?;
    row.cells.get("Value").and_then(|cell| cell.value.as_ref()).map(|v| v.text().to_owned())
}

/// How many quarter turns clockwise a shape's `User.drawio_turned` row says the frame the reader made of it is turned by: 1 for `south`, 2 for `west`, 3 for `north`, and 0 for no
/// row and for a row with any other text, which a file can hold.
fn turned_quarters(sheet: &Sheet) -> i32 {
    match user_text(sheet, library::TURNED_ROW).as_deref() {
        Some("south") => 1,
        Some("west") => 2,
        Some("north") => 3,
        _ => 0,
    }
}

/// Gives the instance of a master the text block that keeps its label level in a frame turned by `quarters` quarter turns, where the reader left the block to the master (a label in
/// its box). `TxtAngle` takes the frame's turn back: it is the turn for a shape with no flip or both, and the turn the other way for one, held to above −180 and up to 180 degrees. A
/// quarter turn also swaps the master's two sizes of the block, since the level block is as wide as the shape is high.
fn level_block(sheet: &mut Sheet, quarters: i32) {
    if quarters == 0 || sheet.cell("TxtAngle").is_some() {
        return;
    }
    let held = |sheet: &Sheet, name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let flipped = |sheet: &Sheet, name: &str| held(sheet, name).is_some_and(|v| v != 0.0);
    let one_flip = flipped(sheet, "FlipX") != flipped(sheet, "FlipY");
    let held_quarters = match (if one_flip { -quarters } else { quarters }).rem_euclid(4) {
        3 => -1,
        other => other,
    };
    if held_quarters != 0
        && let Some(turn) = Value::from_number(f64::from(held_quarters) * std::f64::consts::FRAC_PI_2)
    {
        // A sheet that has no room for the cell keeps the master's block.
        sheet.set_cell(&CellAddr::direct("TxtAngle"), Cell::constant(turn).with_unit("DEG")).ok();
    }
    if quarters % 2 != 0 {
        let (width, height) = (held(sheet, "Width").unwrap_or(0.0), held(sheet, "Height").unwrap_or(0.0));
        for (name, formula, share) in TURNED_BLOCK {
            let side = if formula.starts_with("Height") { height } else { width };
            sheet.set_cell(&CellAddr::direct(name), Cell::with_formula(formula, Value::from_number(side * share)).with_unit("IN")).ok();
        }
    }
}

/// The mark a shape carries, if the reader put one.
fn mark_of(shape: &Shape, page: usize, path: &[u32], marks: &mut Marks) -> Option<Mark> {
    let target = user_text(&shape.sheet, MARK_MASTER)?;
    let name = user_text(&shape.sheet, "drawio_shape")?;
    let icon = user_text(&shape.sheet, "drawio_icon");
    // The key as the table has it: a mark the table does not back is no mark (a drawing is never given one by a file, only by the reader).
    let row = library::find(&name, icon.as_deref())?;
    let points = if user_text(&shape.sheet, MARK_POINTS).as_deref() == Some(MARK_STANDARD_POINTS) { Points::Standard } else { Points::Listed };
    let inside = user_text(&shape.sheet, MARK_TEXT).as_deref() == Some(MARK_TEXT_INSIDE);
    let target = Marks::intern(&mut marks.targets, &target);
    let key = match marks.keys.iter().position(|(k, n)| k == row.key && *n == name) {
        Some(at) => at,
        None => {
            marks.keys.push((row.key.to_owned(), name));
            marks.keys.len().saturating_sub(1)
        }
    };
    Some(Mark { page, path: path.to_vec(), id: shape.id, target, key, points, inside })
}

fn collect(doc: &Document) -> Marks {
    fn walk(list: &ShapeList, page: usize, path: &mut Vec<u32>, marks: &mut Marks) {
        if path.len() >= MAX_SHAPE_DEPTH {
            return;
        }
        for (at, shape) in list.iter().enumerate() {
            let Ok(at) = u32::try_from(at) else { break };
            if shape.del {
                continue;
            }
            path.push(at);
            match mark_of(shape, page, path, marks) {
                Some(mark) => marks.list.push(mark),
                None => walk(&shape.children, page, path, marks),
            }
            path.pop();
        }
    }
    let mut marks = Marks::default();
    for (page, part) in doc.pages.iter().enumerate() {
        walk(&part.shapes, page, &mut Vec::new(), &mut marks);
    }
    marks
}

/// **The stencils whose files the swap of `doc`'s marks needs and that have not come yet** (the browser): each is asked for now, so that the window fetches it, waits and opens the
/// file again. Empty with a provider that reads its files itself (the desktop, the command line, MCP), once every file is here, and for a stencil that failed: its shapes stay stand-ins.
pub(crate) fn stencils_not_loaded(doc: &Document) -> Vec<&'static str> {
    if !stencil::store::waits_for_files() {
        return Vec::new();
    }
    let mut found: Vec<&'static str> = Vec::new();
    for target in collect(doc).targets {
        for id in stencil::store::files_of_master(&target) {
            match stencil::store::load_state(id) {
                stencil::store::LoadState::Idle => stencil::store::request(id),
                stencil::store::LoadState::Loading => {}
                stencil::store::LoadState::Ready | stencil::store::LoadState::Failed(_) => continue,
            }
            if !found.contains(&id) {
                found.push(id);
            }
        }
    }
    found
}

/// A master the drawing holds now, and what an instance of it needs to know of it.
struct Prepared {
    id: u32,
    kind: ShapeType,
    /// The `IX` of the rows of its shape's own `Connection` section.
    rows: Vec<u32>,
    /// Whether its shape has members, which an instance lists.
    grouped: bool,
    /// What each of them keeps of its own paint.
    parts: KeptPaint,
    /// For a master whose shape is a line: how thick it draws, in inches.
    line: Option<f64>,
    /// Whether its shape holds a text of its own (a C4 shape shows its data, the Text Annotation "Text"), which an instance with none would show.
    says: bool,
    /// Whether text typed on its shape goes to one of its members (`IsTextEditTarget` 0), as a BPMN master's goes to the member that holds its name.
    types_in_member: bool,
}

/// Notes for every shape below `shape` the paint cells it keeps: those it sets itself, and every fill cell when it is filled with a line colour.
fn kept_paint(shape: &Shape, depth: usize, out: &mut KeptPaint) {
    if depth >= MAX_SHAPE_DEPTH {
        return;
    }
    for part in shape.children.iter().filter(|c| !c.del) {
        let fill = part.sheet.cell("FillForegnd").and_then(|cell| cell.formula.text());
        let follows_line = fill.and_then(|formula| formula.rsplit('!').next()).is_some_and(|last| last.eq_ignore_ascii_case("LineColor"));
        let kept = PAINT_CELLS.into_iter().filter(|name| part.sheet.cell(name).is_some() || follows_line && name.starts_with("Fill")).collect();
        out.insert(part.id, kept);
        kept_paint(part, depth.saturating_add(1), out);
    }
}

/// The most bytes the members of one instance of the master `id` of `trial`, a drawing made for the count, add to a drawing that holds the master: the members as
/// `stencil::attach_members` lists them, each with every paint cell the file may give it ([`paint_parts`]).
fn members_cost(trial: &mut Document, id: u32, kind: &ShapeType, parts: &KeptPaint) -> Option<u64> {
    let page = trial.pages.get(0)?.id;
    let mut instance = Shape::new(1);
    (instance.master, instance.kind) = (Some(id), kind.clone());
    page_mut(trial, 0)?.push_shape(Arc::new(instance));
    let alone = held_bytes_of([&*trial], u64::MAX);
    // A refusal leaves an instance without its members in the drawing too, which then cost nothing.
    stencil::attach_members(trial, page, 1, id, 0).ok();
    let paint: Vec<(&'static str, Cell)> =
        PAINT_CELLS.into_iter().filter_map(|name| Some((name, Cell::constant(Value::from_number(1.0)?)))).collect();
    paint_below(&mut Arc::make_mut(page_mut(trial, 0)?.shapes.get_mut(0)?).children, &paint, parts, 0);
    Some(held_bytes_of([&*trial], u64::MAX).saturating_sub(alone))
}

/// The master `target` in `doc`, brought in once and charged to `left` (the bytes of room the open has for it) with the members of its `uses` instances, or `None` when it is no master of one
/// shape, does not resolve or does not fit. It is made in a drawing of its own first, to know what it costs and whether it is a master this step can make instances of.
fn prepare(doc: &mut Document, target: &str, uses: u64, units: Units, left: &mut u64) -> Option<Prepared> {
    // A stencil whose file the browser could not get is not asked for again by the open: its shapes stay stand-ins.
    if stencil::store::failure_of_master(target).is_some() {
        return None;
    }
    let spec = stencil::find_any(target)?;
    let mut trial = Document::new_blank();
    let base = held_bytes_of([&trial], u64::MAX);
    let trial_id = stencil::ensure_master_in(&mut trial, spec, units).ok()?;
    let cost = held_bytes_of([&trial], u64::MAX).saturating_sub(base);
    if cost > *left {
        return None;
    }
    let master = trial.master(trial_id)?;
    let mut live = master.shapes.iter().enumerate().filter(|(_, s)| !s.del);
    let (place, shape) = live.next()?;
    // A master of several shapes is dropped as a group of them, which an instance of one shape is not (S-R50).
    if live.next().is_some() {
        return None;
    }
    let rows = shape
        .sheet
        .section(&SectionKey::new("Connection", None))
        .map(|section| section.rows.iter().filter(|r| !r.del).filter_map(|r| r.ix).collect())
        .unwrap_or_default();
    let (kind, grouped) = (shape.kind.clone(), shape.children.iter().any(|c| !c.del));
    let says = shape.text.is_some();
    let typing = shape.sheet.cell("IsTextEditTarget").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let types_in_member = grouped && typing == Some(0.0);
    let mut parts = KeptPaint::new();
    kept_paint(shape, 0, &mut parts);
    let line = match shape.sheet.cell("BeginX") {
        Some(_) => {
            let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(trial_id), u32::try_from(place).ok()?));
            Some(line_thickness(&Reader::new(&trial), &sheet)?)
        }
        None => None,
    };
    let members = if grouped { members_cost(&mut trial, trial_id, &kind, &parts)? } else { 0 };
    let cost = cost.saturating_add(members.saturating_mul(uses));
    if cost > *left {
        return None;
    }
    let id = stencil::ensure_master_in(doc, spec, units).ok()?;
    *left = left.saturating_sub(cost);
    Some(Prepared { id, kind, rows, grouped, parts, line, says, types_in_member })
}

/// The shape at `path` in `list`, to change: every `Arc` on the way is made unique first.
fn navigate<'a>(list: &'a mut ShapeList, path: &[u32]) -> Option<&'a mut Arc<Shape>> {
    let (first, rest) = path.split_first()?;
    let shape = list.get_mut(usize::try_from(*first).ok()?)?;
    if rest.is_empty() { Some(shape) } else { navigate(&mut Arc::make_mut(shape).children, rest) }
}

/// The page `at` of the drawing, to change.
fn page_mut(doc: &mut Document, at: usize) -> Option<&mut Page> {
    doc.pages.get_mut(at).map(Arc::make_mut)
}

/// Gives the parts of the instance at `mark` the fill and the line the file gave the instance. Without this a half circle, which one part draws, shows in white with a black line.
fn paint_parts(doc: &mut Document, mark: &Mark, master: &Prepared) {
    let Some(page) = page_mut(doc, mark.page) else { return };
    let Some(slot) = navigate(&mut page.shapes, &mark.path) else { return };
    let shape = Arc::make_mut(slot);
    let given: Vec<(&'static str, Cell)> = PAINT_CELLS.into_iter().filter_map(|name| Some((name, shape.sheet.cell(name)?.clone()))).collect();
    paint_below(&mut shape.children, &given, &master.parts, 0);
}

/// [`paint_parts`] of the shapes of `list` and of those below them.
fn paint_below(list: &mut ShapeList, given: &[(&'static str, Cell)], parts: &KeptPaint, depth: usize) {
    if depth >= MAX_SHAPE_DEPTH {
        return;
    }
    for at in 0..list.len() {
        let Some(slot) = list.get_mut(at) else { break };
        let shape = Arc::make_mut(slot);
        let Some(kept) = shape.master_shape.and_then(|id| parts.get(&id)) else { continue };
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, cell) in given.iter().filter(|(name, _)| !kept.contains(name)) {
            // A cell the sheet has no room for leaves the part as its master draws it.
            sheet.set_cell(&CellAddr::direct(name), cell.clone()).ok();
        }
        paint_below(&mut shape.children, given, parts, depth.saturating_add(1));
    }
}

/// Takes the marks off a sheet.
fn strip_marks(sheet: &mut Sheet) {
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "User" && s.ix.is_none()) {
        Arc::make_mut(section).retain_rows(|row| !matches!(row.name.as_deref(), Some(MARK_MASTER | MARK_POINTS | MARK_TEXT)));
    }
}

/// A row of the shape's own `Connection` section as the reader made it: its key, and its place in the shape's own frame, in inches.
struct Own {
    row: Arc<Row>,
    ix: u32,
    at: (f64, f64),
}

fn own_rows(sheet: &Sheet) -> Vec<Own> {
    let Some(section) = sheet.section(&SectionKey::new("Connection", None)) else { return Vec::new() };
    section
        .rows
        .iter()
        .filter_map(|row| {
            let number = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number());
            Some(Own { ix: row.ix?, at: (number("X")?, number("Y")?), row: Arc::clone(row) })
        })
        .collect()
}

/// What is decided of a pending shape: its mark's place, the rows of its own it keeps, and the glue that moves (old row to new).
type Settled = (usize, Vec<Arc<Row>>, HashMap<u32, u32>);

/// What the swap of one shape leaves for the second part of the work: the rows of its own and which of them a connector is glued to.
struct Pending {
    mark: usize,
    own: Vec<Own>,
}

/// The `IX` of the rows of each marked shape that a connector of the page is glued to, by the shape's id.
fn glued_rows(part: &Page, ids: &HashSet<u32>) -> HashMap<u32, HashSet<u32>> {
    let mut out: HashMap<u32, HashSet<u32>> = HashMap::new();
    for connect in part.connects.iter().filter(|c| ids.contains(&c.to_sheet)) {
        if let Some(ix) = connect.to_part.and_then(|part| part.checked_sub(TO_PART_BASE)) {
            out.entry(connect.to_sheet).or_default().insert(ix);
        }
    }
    out
}

/// The `Connect` rows of a page with the rows of `moves` (shape id, and old row to new row) renumbered, and the connectors' own cells with them.
fn reglue(part: &mut Page, moves: &HashMap<u32, HashMap<u32, u32>>) {
    let mut renumbered: HashMap<u32, Vec<(u32, u32, u32)>> = HashMap::new();
    let connects: Vec<Connect> = part
        .connects
        .iter()
        .map(|c| {
            let mut c = c.clone();
            let old = c.to_part.and_then(|p| p.checked_sub(TO_PART_BASE));
            if let (Some(old), Some(new)) = (old, moves.get(&c.to_sheet).and_then(|m| old.and_then(|o| m.get(&o)))) {
                c.to_cell = Some(Arc::from(format!("Connections.X{}", u64::from(*new) + 1)));
                c.to_part = Some(TO_PART_BASE.saturating_add(*new));
                renumbered.entry(c.from_sheet).or_default().push((c.to_sheet, old, *new));
            }
            c
        })
        .collect();
    part.connects = Connects::from_vec(connects);
    if renumbered.is_empty() {
        return;
    }
    rewrite_connectors(&mut part.shapes, &renumbered, 0);
}

/// The text of the glue formula both cells of an end hold for row `ix` of the shape `id` (`PAR(PNT(...))`, as the reader writes it).
fn glue_formula(id: u32, ix: u32) -> String {
    let n = u64::from(ix) + 1;
    format!("PAR(PNT(Sheet.{id}!Connections.X{n},Sheet.{id}!Connections.Y{n}))")
}

/// Rewrites the glue formulas of the connectors listed in `renumbered` (connector id to its (shape, old row, new row) entries), through the whole tree of `list`.
fn rewrite_connectors(list: &mut ShapeList, renumbered: &HashMap<u32, Vec<(u32, u32, u32)>>, depth: usize) {
    if depth >= MAX_SHAPE_DEPTH {
        return;
    }
    for at in 0..list.len() {
        let Some(slot) = list.get(at) else { break };
        let wants = renumbered.get(&slot.id);
        if wants.is_none() && slot.children.is_empty() {
            continue;
        }
        let Some(slot) = list.get_mut(at) else { break };
        let shape = Arc::make_mut(slot);
        if let Some(wants) = wants {
            let sheet = Arc::make_mut(&mut shape.sheet);
            for (id, old, new) in wants {
                for name in ["BeginX", "BeginY", "EndX", "EndY"] {
                    let Some(cell) = sheet.cells.get(name) else { continue };
                    let FormulaSlot::Local(formula) = &cell.formula else { continue };
                    if &*formula.source == glue_formula(*id, *old).as_str() {
                        let mut changed: Cell = Cell::with_formula(&glue_formula(*id, *new), cell.value.clone());
                        changed.unit = cell.unit.clone();
                        // A cell the sheet cannot take (past a limit of the model) keeps the old glue, whose row the swap left where it was.
                        sheet.set_cell(&CellAddr::direct(name), changed).ok();
                    }
                }
            }
        }
        rewrite_connectors(&mut shape.children, renumbered, depth + 1);
    }
}

/// Turns the box of the stand-in `sheet` into the frame of a line that is `thick` high. The line runs from the middle of the side the arrow's tail is on to the middle of the side its
/// tip is on, and keeps a box: as long as the file's and as high as the master draws it. A box flipped across (`FlipX`, the file's `flipH`) is a line that runs the other way with
/// `FlipY` turned about, which puts every point of the frame where the box had it. The file's flip does not turn the label, but a line that runs the other way does, so the label's own
/// turn (`TxtAngle`) takes that back; a save reads the flip from it. → what a height in the frame is now of what it was, or `None` for a sheet that holds no box, whose shape stays the
/// stand-in.
fn lay_as_line(sheet: &mut Sheet, thick: f64) -> Option<f64> {
    let held = |name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let (x, y) = (held("PinX")?, held("PinY")?);
    let (width, height) = (held("Width")?, held("Height")?);
    let turn = held("Angle").unwrap_or(0.0);
    let (flip_x, flip_y) = (held("FlipX").is_some_and(|v| v != 0.0), held("FlipY").is_some_and(|v| v != 0.0));
    let along = if flip_x { -width / 2.0 } else { width / 2.0 };
    let (dx, dy) = (along * turn.cos(), along * turn.sin());
    let (begin, end) = ((x - dx, y - dy), (x + dx, y + dy));
    let length = |v: f64| Value::from_number(v).map(|v| Cell::constant(v).with_unit("IN"));
    let middle = Cell::with_formula("Height*0.5", Value::from_number(thick / 2.0)).with_unit("IN");
    let mut laid = vec![("BeginX", length(begin.0)?), ("BeginY", length(begin.1)?), ("EndX", length(end.0)?), ("EndY", length(end.1)?)];
    laid.extend(line_frame_cells(begin, end).into_iter().filter(|(name, _)| !matches!(*name, "Height" | "LocPinY")));
    laid.extend([("Height", length(thick)?), ("LocPinY", middle)]);
    if flip_x != flip_y {
        laid.push(("FlipY", Cell::constant(Value::from_number(1.0)?)));
    }
    // The label reads as it did in the box, which no flip turns: the box's `TxtAngle` already has the sign of the box's flips, and the line that runs the other way, with its one flip
    // put in the other cell, has the same label on the page when its turn is the box's plus the half turn of the way it runs.
    let was = held("TxtAngle").unwrap_or(0.0);
    let label = (was + if flip_x { std::f64::consts::PI } else { 0.0 }).rem_euclid(std::f64::consts::TAU);
    if (label - was).abs() > 1e-9 {
        laid.push(("TxtAngle", Cell::constant(Value::from_number(label)?).with_unit("DEG")));
    }
    sheet.remove_cell(&CellAddr::direct("FlipX"));
    sheet.remove_cell(&CellAddr::direct("FlipY"));
    for (name, cell) in laid {
        sheet.set_cell(&CellAddr::direct(name), cell).ok()?;
    }
    Some(if height > 0.0 { thick / height } else { 1.0 })
}

/// Makes the instance of the master of `master` from the stand-in `old`: all but its connection rows (those are [`connection`]'s). Beside it, the rows of the stand-in's own with their
/// places in the instance's frame. `None` for a master that is a line and a stand-in with no box to lay it in.
fn instance(old: &Shape, mark: &Mark, master: &Prepared) -> Option<(Shape, Vec<Own>)> {
    let mut shape = old.clone();
    shape.master = Some(master.id);
    shape.master_shape = None;
    shape.kind = master.kind.clone();
    // The shape's text is the cell's label, empty when the file's is: an empty text of its own, so that the master's does not show.
    if master.says && shape.text.is_none() {
        shape.text = Some(Arc::new(Text::default()));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The master's outline shows.
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    strip_marks(sheet);
    // The label is the shape's own, so typing on the shape writes it there and not into a member, where a save would no longer write the library shape.
    if master.types_in_member
        && let Some(on) = Value::from_number(1.0)
    {
        // A sheet that has no room for the cell sends typing to the member, as the master does.
        sheet.set_cell(&CellAddr::direct("IsTextEditTarget"), Cell::constant(on)).ok();
    }
    // A label in its box is where the master's text block puts it.
    if mark.inside {
        for name in TEXT_PLACE_CELLS {
            sheet.remove_cell(&CellAddr::direct(name));
        }
    }
    // A frame turned by `direction` has the block that keeps the label level in it.
    level_block(sheet, turned_quarters(&old.sheet));
    let mut own = own_rows(&old.sheet);
    if let Some(thick) = master.line {
        let higher = lay_as_line(sheet, thick)?;
        own.iter_mut().for_each(|point| point.at.1 *= higher);
    }
    Some((shape, own))
}

/// What a shape's `Connection` section is after the swap, as far as it can be said without the places of the master's rows. A shape with `points` keeps its rows and deletes the master's others; a shape with
/// the standard four and a master that has no rows keeps those rows a connector is glued to, and those the reader added; a shape with the standard four and a master that has rows is left with none
/// here, and [`Pending`] says what is left to do. → whether it is pending.
fn connection(sheet: &mut Sheet, mark: &Mark, master: &Prepared, glued: &HashSet<u32>) -> bool {
    let own = own_rows(sheet);
    match mark.points {
        Points::Listed => {
            // The rows are the shape's own, in place of the master's: the master's others are deleted here.
            let have: HashSet<u32> = own.iter().map(|o| o.ix).collect();
            let gone: Vec<u32> = master.rows.iter().copied().filter(|ix| !have.contains(ix)).collect();
            if gone.is_empty() {
                return false;
            }
            let gone: Vec<Arc<Row>> = gone.into_iter().map(|ix| Arc::new(Row { ix: Some(ix), del: true, ..Row::default() })).collect();
            put_rows_in(sheet, gone);
            false
        }
        Points::Standard => {
            let wanted = |ix: u32| ix >= STANDARD_ROWS || glued.contains(&ix);
            let Some(at) = sheet.sections.iter().position(|s| is_connection(s)) else { return false };
            if master.rows.is_empty() {
                // No row of the master's is near any: those a connector is glued to, and those the reader added, stay as the shape's own.
                if let Some(section) = sheet.sections.get_mut(at) {
                    Arc::make_mut(section).retain_rows(|row| row.ix.is_some_and(wanted));
                }
                if sheet.sections.get(at).is_some_and(|s| s.rows.is_empty()) {
                    sheet.remove_sections(is_connection);
                }
                false
            } else {
                // The master's rows show; what is kept of the shape's own is for the second part, which knows where they are.
                let keeps = own.iter().any(|o| wanted(o.ix));
                if let Some(section) = sheet.sections.get_mut(at) {
                    Arc::make_mut(section).retain_rows(|_| false);
                }
                if !keeps {
                    sheet.remove_sections(is_connection);
                }
                keeps
            }
        }
    }
}

/// The rows of a pending shape that are kept as its own and the glue that moves: for each row of the shape's own that a connector is glued to or that the reader added, the master's row within 0.5 px of
/// it (the glue goes there), else a row of the shape's own with an `IX` the master's rows leave free.
fn settle(own: &[Own], glued: &HashSet<u32>, master: &[(u32, (f64, f64))], places: &[(f64, f64)], free: u32) -> (Vec<Arc<Row>>, HashMap<u32, u32>) {
    let mut rows = Vec::new();
    let mut moves = HashMap::new();
    let mut next = free;
    for (own, place) in own.iter().zip(places) {
        if own.ix < STANDARD_ROWS && !glued.contains(&own.ix) {
            continue;
        }
        let near = master.iter().find(|(_, at)| (at.0 - place.0).hypot(at.1 - place.1) <= WITHIN);
        match near {
            Some((index, _)) => {
                moves.insert(own.ix, *index);
            }
            None => {
                let mut row = Arc::clone(&own.row);
                Arc::make_mut(&mut row).ix = Some(next);
                moves.insert(own.ix, next);
                next = next.saturating_add(1);
                rows.push(row);
            }
        }
    }
    (rows, moves)
}

/// The drawing's `Connection` section of the shape at `path` of `page`, with `rows` put in it, and the section taken away when it has none.
fn put_rows(doc: &mut Document, page: usize, path: &[u32], rows: Vec<Arc<Row>>) {
    let Some(part) = page_mut(doc, page) else { return };
    let Some(slot) = navigate(&mut part.shapes, path) else { return };
    let sheet = Arc::make_mut(&mut Arc::make_mut(slot).sheet);
    if rows.is_empty() {
        if sheet.sections.iter().any(|s| is_connection(s) && s.rows.is_empty()) {
            sheet.remove_sections(is_connection);
        }
        return;
    }
    put_rows_in(sheet, rows);
}

/// Whether a section is a sheet's `Connection` section.
fn is_connection(section: &Section) -> bool {
    section.name.as_str() == "Connection" && section.ix.is_none()
}

/// `rows` put after the others of the sheet's `Connection` section, which the sheet gets when it has none, by the writers that keep the places of what the section holds.
fn put_rows_in(sheet: &mut Sheet, rows: Vec<Arc<Row>>) {
    if !sheet.sections.iter().any(|s| is_connection(s)) {
        sheet.push_section(Arc::new(Section::new("Connection", None)));
    }
    if let Some(section) = sheet.sections.iter_mut().find(|s| is_connection(s)) {
        let section = Arc::make_mut(section);
        for row in rows {
            section.append_row(row);
        }
    }
}

/// Counts `n` shapes of `key` (the table's key) and `name` (the shape's draw.io name) as the stand-ins they are, and no longer as drawn: the counts and the cases of the two classes, and the
/// libraries of the stand-ins.
fn back_to_stand_ins(report: &mut Report, key: &str, name: &str, n: u64) {
    if n == 0 {
        return;
    }
    let drawn = report.warnings.get_mut(warn::LIBRARY_SHAPE_DRAWN).map(|noted| {
        noted.count = noted.count.saturating_sub(n);
        let label = shown(key, NAME_CHARS);
        take_case(&mut noted.cases, &label, n);
        noted.count
    });
    if drawn == Some(0) {
        report.warnings.remove(warn::LIBRARY_SHAPE_DRAWN);
    }
    let noted = report.warnings.entry(warn::SHAPE_APPROXIMATED).or_default();
    noted.count = noted.count.saturating_add(n);
    let label = shown(name, NAME_CHARS);
    add_case(&mut noted.cases, &label, n);
    if let Some(library) = library::library_of(name) {
        let library = shown(library, NAME_CHARS);
        match noted.parts.iter_mut().find(|(l, _)| *l == library) {
            Some((_, count)) => *count = count.saturating_add(n),
            None => noted.parts.push((library, n)),
        }
        noted.parts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        noted.parts.truncate(3);
    }
}

/// Takes `n` off the case `label count` of a class, and the case when none is left.
fn take_case(cases: &mut Vec<String>, label: &str, n: u64) {
    let Some(at) = cases.iter().position(|c| c.rsplit_once(' ').is_some_and(|(name, _)| name == label)) else { return };
    let left = cases.get(at).and_then(|c| c.rsplit_once(' ')).and_then(|(_, count)| count.parse::<u64>().ok()).unwrap_or(0).saturating_sub(n);
    if left == 0 {
        cases.remove(at);
    } else if let Some(case) = cases.get_mut(at) {
        *case = format!("{label} {left}");
    }
}

/// Adds `n` to the case `label count` of a class, or makes the case when the class has room for it (20 cases, the most the reader names).
fn add_case(cases: &mut Vec<String>, label: &str, n: u64) {
    match cases.iter().position(|c| c.rsplit_once(' ').is_some_and(|(name, _)| name == label)) {
        Some(at) => {
            let was = cases.get(at).and_then(|c| c.rsplit_once(' ')).and_then(|(_, count)| count.parse::<u64>().ok()).unwrap_or(0);
            if let Some(case) = cases.get_mut(at) {
                *case = format!("{label} {}", was.saturating_add(n));
            }
        }
        None if cases.len() < MOST_CASES => cases.push(format!("{label} {n}")),
        None => {}
    }
}

/// The most cases a class names.
const MOST_CASES: usize = 20;

/// A point on the top or the bottom of a box that became a line moved in with it, as thin as the master draws the arrow, and the reader wrote the path of a connector fixed there in
/// numbers. The finish is told to follow each connector on such a line from where it was to the ends it has now, as it follows a connector on a connector. One the finish routes
/// anyway needs nothing.
fn follow_the_lines(doc: &Document, report: &mut Report, marks: &[Mark], masters: &[Option<Prepared>]) {
    let is_line = |mark: &&Mark| masters.get(mark.target).and_then(Option::as_ref).is_some_and(|master| master.line.is_some());
    let lines: HashSet<(usize, u32)> = marks.iter().filter(is_line).map(|mark| (mark.page, mark.id)).collect();
    if lines.is_empty() {
        return;
    }
    let routed = report.to_route.iter().map(|next| (next.page, next.id));
    let known: HashSet<(u32, u32)> = routed.chain(report.on_connectors.iter().map(|on| (on.page, on.id))).collect();
    let mut found: BTreeMap<(u32, u32), [Option<u32>; 2]> = BTreeMap::new();
    for (page, part) in doc.pages.iter().enumerate() {
        let Ok(position) = u32::try_from(page) else { continue };
        for connect in part.connects.iter().filter(|c| lines.contains(&(page, c.to_sheet)) && !known.contains(&(position, c.from_sheet))) {
            let [begin, end] = found.entry((position, connect.from_sheet)).or_default();
            let at_end = connect.from_cell.as_deref().is_some_and(|cell| cell.starts_with("End"));
            *(if at_end { end } else { begin }) = Some(connect.to_sheet);
        }
    }
    // Before the connectors that may be on these.
    let mut first: Vec<OnConnector> = found.into_iter().map(|((page, id), targets)| OnConnector { page, id, targets }).collect();
    first.append(&mut report.on_connectors);
    report.on_connectors = first;
}

/// Makes each shape the reader marked an instance of its master (see the module documentation), within `room` bytes for the masters it brings in. Nothing for a file with no mark.
/// The counts of `report` follow what was made: a shape that stays a stand-in is counted as one.
pub fn swap_library_shapes(doc: &mut Document, report: &mut Report, room: u64) {
    if report.warnings.get(warn::LIBRARY_SHAPE_DRAWN).is_none_or(|noted| noted.count == 0) {
        return;
    }
    let marks = collect(doc);
    if marks.list.is_empty() {
        return;
    }
    let units = Units::of_drawing(Some(doc));
    let mut left = room.saturating_sub(report.model_bytes);
    let mut uses = vec![0_u64; marks.targets.len()];
    for mark in &marks.list {
        if let Some(count) = uses.get_mut(mark.target) {
            *count = count.saturating_add(1);
        }
    }
    // The masters, each brought in once.
    let masters: Vec<Option<Prepared>> = marks.targets.iter().zip(uses).map(|(target, uses)| prepare(doc, target, uses, units, &mut left)).collect();
    // The rows each marked shape of a page is glued to.
    let mut glued: HashMap<(usize, u32), HashSet<u32>> = HashMap::new();
    for page in 0..doc.pages.len() {
        let ids: HashSet<u32> = marks.list.iter().filter(|m| m.page == page).map(|m| m.id).collect();
        if ids.is_empty() {
            continue;
        }
        if let Some(part) = doc.pages.get(page) {
            for (id, rows) in glued_rows(part, &ids) {
                glued.insert((page, id), rows);
            }
        }
    }
    let none = HashSet::new();
    let mut failed: HashMap<usize, u64> = HashMap::new();
    let mut pending: Vec<Pending> = Vec::new();
    let mut moves: HashMap<usize, HashMap<u32, HashMap<u32, u32>>> = HashMap::new();
    for (at, mark) in marks.list.iter().enumerate() {
        let Some(part) = page_mut(doc, mark.page) else { continue };
        let Some(slot) = navigate(&mut part.shapes, &mark.path) else { continue };
        let stand_in: &Shape = slot;
        let made = masters.get(mark.target).and_then(Option::as_ref).and_then(|master| Some((master, instance(stand_in, mark, master)?)));
        let Some((master, (mut shape, own))) = made else {
            // The shape stays the stand-in it was.
            let mut shape = (**slot).clone();
            strip_marks(Arc::make_mut(&mut shape.sheet));
            *slot = Arc::new(shape);
            *failed.entry(mark.key).or_default() += 1;
            continue;
        };
        let rows = glued.get(&(mark.page, mark.id)).unwrap_or(&none);
        let waits = connection(Arc::make_mut(&mut shape.sheet), mark, master, rows);
        *slot = Arc::new(shape);
        if waits {
            pending.push(Pending { mark: at, own });
        }
    }
    // The places of the master's rows, for the shapes whose standard rows are glued to or added for.
    if !pending.is_empty() {
        let decided: Vec<Settled> = {
            let reader = Reader::new(doc);
            pending
                .iter()
                .filter_map(|p| {
                    let mark = marks.list.get(p.mark)?;
                    let master = masters.get(mark.target).and_then(Option::as_ref)?;
                    let part = doc.pages.get(mark.page)?;
                    let at = ShapeRef { owner: Owner::Page(part.id), path: mark.path.clone() };
                    let theirs: Vec<(u32, (f64, f64))> = reader.connection_points(&at).into_iter().map(|c| (c.index, (c.x, c.y))).collect();
                    let places: Vec<(f64, f64)> = p.own.iter().map(|o| reader.to_page(&at, o.at)).collect();
                    let used = glued.get(&(mark.page, mark.id)).unwrap_or(&none);
                    let free = master.rows.iter().copied().max().map_or(0, |highest| highest.saturating_add(1));
                    let (rows, shifts) = settle(&p.own, used, &theirs, &places, free);
                    Some((p.mark, rows, shifts))
                })
                .collect()
        };
        for (at, rows, shifts) in decided {
            let Some(mark) = marks.list.get(at) else { continue };
            put_rows(doc, mark.page, &mark.path, rows);
            moves.entry(mark.page).or_default().insert(mark.id, shifts);
        }
    }
    for (page, shifts) in moves {
        let shifts: HashMap<u32, HashMap<u32, u32>> = shifts.into_iter().filter(|(_, m)| m.iter().any(|(old, new)| old != new)).collect();
        if shifts.is_empty() {
            continue;
        }
        if let Some(part) = page_mut(doc, page) {
            reglue(part, &shifts);
        }
    }
    follow_the_lines(doc, report, &marks.list, &masters);
    // A shape that stayed a stand-in is counted as one.
    let mut again: Vec<(usize, u64)> = failed.into_iter().collect();
    again.sort_unstable();
    for (key, n) in again {
        if let Some((key, name)) = marks.keys.get(key) {
            back_to_stand_ins(report, key, name, n);
        }
    }
    // The members of an instance of a master of a group. Each asks the page's highest `ID` and where the instance is: an index answers for all of them, as a session's does for an edit.
    let kept = KeptPageIndex::default();
    let _pages_in_use = InUse::enter(&kept);
    for (mark, master) in marks.list.iter().filter_map(|m| masters.get(m.target).and_then(Option::as_ref).map(|p| (m, p))).filter(|(_, p)| p.grouped)
    {
        let Some(page) = doc.pages.get(mark.page).map(|p| p.id) else { continue };
        // A refusal leaves the instance without its members listed, which the resolver and the renderer take from the master.
        crate::stencil::attach_members(doc, page, mark.id, master.id, 0).ok();
        paint_parts(doc, mark, master);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use diacraft_doc::CellName;
    use diacraft_mxfile::{Limits, Read, read};

    const ANNOTATION: &str = "shape=mxgraph.flowchart.annotation_1;html=1;";

    /// A file of one page with `cells` on its first layer.
    fn page(cells: &str) -> String {
        format!(
            "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\" pageScale=\"1\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
        )
    }

    fn vertex(id: &str, style: &str, x: f64, y: f64) -> String {
        format!(
            "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"100\" height=\"100\" as=\"geometry\"/></mxCell>"
        )
    }

    fn connector(id: &str, style: &str, source: &str, target: &str) -> String {
        format!(
            "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\" source=\"{source}\" target=\"{target}\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"
        )
    }

    /// The reader's drawing of `style` on a shape joined by a connector with `end` to a plain shape, with the shape's mark made to name `master`.
    fn marked(style: &str, end: &str, master: &str) -> Read {
        let cells = [vertex("a", style, 100.0, 100.0), vertex("b", "", 400.0, 100.0), connector("e", end, "a", "b")].concat();
        let mut made = read(page(&cells).as_bytes(), &Limits::default()).expect("the file reads");
        let part = Arc::make_mut(made.doc.pages.get_mut(0).expect("a page"));
        for at in 0..part.shapes.len() {
            let shape = Arc::make_mut(part.shapes.get_mut(at).expect("a shape"));
            let sheet = Arc::make_mut(&mut shape.sheet);
            for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "User") {
                for row in Arc::make_mut(section).rows.iter_mut().filter(|r| r.name.as_deref() == Some(MARK_MASTER)) {
                    Arc::make_mut(row).cells.insert(CellName::new("Value"), Cell::constant(diacraft_doc::Value::from_text(master)));
                }
            }
        }
        made
    }

    /// The instance's connection points on the page, as `(IX, x, y)`.
    fn points(doc: &Document, id: u32) -> Vec<(u32, f64, f64)> {
        let page = doc.first_foreground_page().map(|p| p.id).expect("a page");
        crate::draw::connection_points(doc, page, id).into_iter().map(|p| (p.index, p.x, p.y)).collect()
    }

    /// The shape of the first page named `a`: the first one, in drawing order.
    fn first(doc: &Document) -> Arc<Shape> {
        doc.pages.get(0).and_then(|p| p.shapes.iter().next().cloned()).expect("a shape")
    }

    /// The `ToPart` of the begin of the connector of the page, glued to the shape `id`.
    fn begin_part(doc: &Document, id: u32) -> Option<u32> {
        doc.pages.get(0)?.connects.iter().find(|c| c.to_sheet == id && c.from_cell.as_deref() == Some("BeginX")).and_then(|c| c.to_part)
    }

    #[test]
    fn dlib_v19_every_row_of_the_key_table_resolves_to_a_master_of_one_shape_or_an_outline() {
        assert!(!library::rows().is_empty());
        for row in library::rows() {
            match row.kind {
                library::Kind::Master => {
                    let spec =
                        stencil::find_any(row.target).unwrap_or_else(|| panic!("{}: the master {} is no master of the engine", row.key, row.target));
                    let mut doc = Document::new_blank();
                    let id = stencil::ensure_master_in(&mut doc, spec, Units::Us).expect("the master is made");
                    let live = doc.master(id).map_or(0, |m| m.shapes.iter().filter(|s| !s.del).count());
                    assert_eq!(live, 1, "{}: the master {} is one shape", row.key, row.target);
                    // A master that is a line has two ends of its own, which the open lays at the tail and the tip of an arrow's box: right for the two arrows alone.
                    let shape = doc.master(id).and_then(|m| m.shapes.iter().find(|s| !s.del)).expect("the one shape");
                    let line = shape.sheet.cell("BeginX").is_some();
                    assert_eq!(line, ["arrows.notched", "arrows.striped"].contains(&row.target), "{}: whether {} is a line", row.key, row.target);
                }
                library::Kind::Figure => assert!(["ellipse"].contains(&row.target), "{}: {} is no outline of the reader's", row.key, row.target),
            }
        }
    }

    #[test]
    fn dlib_v7_a_fixed_end_on_a_standard_row_is_glued_to_the_masters_row_at_that_place() {
        let mut made = marked(ANNOTATION, "exitX=0.5;exitY=1;", "decision");
        swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
        let doc = &made.doc;
        let shape = first(doc);
        assert!(shape.master.is_some(), "an instance of the decision");
        assert!(shape.sheet.section(&SectionKey::new("Connection", None)).is_none(), "no row of its own: the master's show");
        // The bottom middle of the box, on the page.
        let page = doc.first_foreground_page().map(|p| p.id).expect("a page");
        let corners = crate::draw::shape_corners(doc, page, shape.id).expect("corners");
        let bottom = ((corners[0].0 + corners[1].0) / 2.0, (corners[0].1 + corners[1].1) / 2.0);
        let all = points(doc, shape.id);
        assert!(all.len() > 1, "the master has points of its own: {all:?}");
        let at = all.iter().find(|p| (p.1 - bottom.0).hypot(p.2 - bottom.1) < 0.005).expect("the master has a point at the bottom middle");
        assert_eq!(begin_part(doc, shape.id), Some(100 + at.0), "the begin is glued to that row");
    }

    #[test]
    fn dlib_v7_a_fixed_end_where_the_master_has_no_row_keeps_a_row_of_the_shapes_own_after_the_masters() {
        let mut made = marked(ANNOTATION, "exitX=0.25;exitY=0.25;", "decision");
        swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
        let doc = &made.doc;
        let shape = first(doc);
        let own: Vec<u32> =
            shape.sheet.section(&SectionKey::new("Connection", None)).map(|s| s.rows.iter().filter_map(|r| r.ix).collect()).unwrap_or_default();
        assert_eq!(own.len(), 1, "one row of its own");
        let all = points(doc, shape.id);
        let master_rows = u32::try_from(all.len()).expect("a few") - 1;
        assert!(own[0] >= master_rows, "{own:?} is past the master's {master_rows} rows");
        assert_eq!(begin_part(doc, shape.id), Some(100 + own[0]));
    }

    #[test]
    fn dlib_v8_a_list_of_points_replaces_the_masters_rows() {
        let mut made = marked("shape=mxgraph.flowchart.annotation_1;points=[[0.5,0]];", "", "decision");
        swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
        let shape = first(&made.doc);
        assert_eq!(points(&made.doc, shape.id).len(), 1, "the one point of the list, and none of the master's");
    }

    #[test]
    fn e6_a_master_the_room_cannot_take_leaves_the_shape_a_stand_in_and_counts_it_so() {
        let mut made = marked(ANNOTATION, "", "bpmn.text-annotation");
        assert_eq!(made.report.warnings.get(warn::LIBRARY_SHAPE_DRAWN).map(|n| n.count), Some(1));
        swap_library_shapes(&mut made.doc, &mut made.report, 0);
        assert_eq!(made.doc.masters.len(), 0, "no master was brought in");
        assert!(made.doc.pages.get(0).is_some_and(|p| p.shapes.iter().all(|s| s.master.is_none())));
        assert!(user_text(&first(&made.doc).sheet, MARK_MASTER).is_none(), "the marks are gone");
        assert_eq!(user_text(&first(&made.doc).sheet, "drawio_shape").as_deref(), Some("mxgraph.flowchart.annotation_1"), "the name stays");
        assert!(!made.report.warnings.contains_key(warn::LIBRARY_SHAPE_DRAWN), "nothing is counted as drawn");
        let stand_ins = made.report.warnings.get(warn::SHAPE_APPROXIMATED).expect("counted as a stand-in");
        assert_eq!(stand_ins.count, 1);
        assert_eq!(stand_ins.cases, ["mxgraph.flowchart.annotation_1 1"]);
        assert_eq!(stand_ins.parts, [("mxgraph.flowchart".to_owned(), 1)]);
    }

    /// An annotation turned by `direction` whose master is not brought stays the box it was read as, in the turned frame, and keeps the word in the one row for it.
    #[test]
    fn e6_a_turned_annotation_whose_master_is_not_brought_keeps_its_turned_frame_and_the_word() {
        let mut made = marked("shape=mxgraph.flowchart.annotation_1;html=1;direction=west;rotation=30;", "", "bpmn.text-annotation");
        swap_library_shapes(&mut made.doc, &mut made.report, 0);
        let shape = first(&made.doc);
        assert!(shape.master.is_none());
        assert_eq!(user_text(&shape.sheet, library::TURNED_ROW).as_deref(), Some("west"));
        assert_eq!(user_text(&shape.sheet, library::VALUES_ROW), None, "one of the two rows, never both");
        let angle = shape.sheet.cell("Angle").and_then(|cell| cell.value.as_ref()).and_then(Value::number).expect("an Angle");
        assert!((angle.to_degrees() - 150.0).abs() < 1e-6, "{angle}");
        assert!(made.report.warnings.contains_key(warn::SHAPE_APPROXIMATED), "counted as a stand-in");
    }

    /// The two sizes of the Text Annotation's text block are the formulas `level_block` changes about for a frame turned a quarter, so a change of the master shows here.
    #[test]
    fn the_text_annotations_block_sizes_are_the_two_formulas_a_turned_frame_changes_about() {
        let spec = stencil::find_any("bpmn.text-annotation").expect("the master");
        let mut doc = Document::new_blank();
        let id = stencil::ensure_master_in(&mut doc, spec, Units::Us).expect("the master is made");
        let master = doc.master(id).expect("the master");
        let shape = master.shapes.iter().find(|s| !s.del).expect("its shape");
        let formula = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.formula.text()).map(str::to_owned);
        for ((name, wanted, _), own) in TURNED_BLOCK.into_iter().zip(["TxtHeight", "TxtWidth"]) {
            assert_eq!(formula(own).as_deref(), Some(wanted), "the master's {own} is what a turned frame has as {name}");
        }
    }

    /// The block of a frame turned by quarters has `TxtAngle` that takes the turn back (the other way round under one flip), and a quarter turn swaps the master's two sizes.
    #[test]
    fn a_turned_frames_block_is_level_by_txt_angle_and_the_swapped_sizes() {
        let sheet_of = |flip_x: bool, flip_y: bool| {
            let mut sheet = Sheet::default();
            for (name, value) in [("Width", 0.6), ("Height", 1.0), ("FlipX", f64::from(u8::from(flip_x))), ("FlipY", f64::from(u8::from(flip_y)))] {
                sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_number(value).expect("a number"))).expect("room");
            }
            sheet
        };
        let degrees = |sheet: &Sheet| sheet.cell("TxtAngle").and_then(|cell| cell.value.as_ref()).and_then(Value::number).map(f64::to_degrees);
        for (quarters, flips, want) in [
            (1, (false, false), Some(90.0)),
            (2, (false, false), Some(180.0)),
            (3, (false, false), Some(-90.0)),
            (1, (true, false), Some(-90.0)),
            (2, (false, true), Some(180.0)),
            (3, (true, false), Some(90.0)),
            (1, (true, true), Some(90.0)),
            (0, (false, false), None),
        ] {
            let mut sheet = sheet_of(flips.0, flips.1);
            level_block(&mut sheet, quarters);
            assert_eq!(degrees(&sheet).map(f64::round), want, "{quarters} quarters, flips {flips:?}");
            let sizes = (sheet.cell("TxtWidth").and_then(|c| c.formula.text()), sheet.cell("TxtHeight").and_then(|c| c.formula.text()));
            let swapped = quarters % 2 == 1;
            assert_eq!(sizes, if swapped { (Some("Height*1"), Some("Width*0.9")) } else { (None, None) }, "{quarters} quarters");
        }
        // A block the reader gave a turn of its own (a label beside the box) is left as it is.
        let mut sheet = sheet_of(false, false);
        sheet.set_cell(&CellAddr::direct("TxtAngle"), Cell::constant(Value::from_number(0.5).expect("a number"))).expect("room");
        level_block(&mut sheet, 1);
        assert_eq!(degrees(&sheet).map(f64::round), Some(29.0));
        assert!(sheet.cell("TxtWidth").is_none());
    }

    /// The reader's drawing of `n` BPMN tasks, each of which the key table draws as an instance of a master that is a group.
    fn tasks(n: u32) -> Read {
        let cells: String = (0..n)
            .map(|i| vertex(&format!("t{i}"), "shape=mxgraph.bpmn.task;html=1;", f64::from(i % 20) * 120.0, f64::from(i / 20) * 120.0))
            .collect();
        read(page(&cells).as_bytes(), &Limits::default()).expect("the file reads")
    }

    /// How many shapes the first page holds, the members of its groups with them, and how many of its own shapes hold members.
    fn shapes_and_groups(doc: &Document) -> (usize, usize) {
        fn all(list: &ShapeList) -> usize {
            list.iter().map(|shape| 1 + all(&shape.children)).sum()
        }
        doc.pages.get(0).map(|part| (all(&part.shapes), part.shapes.iter().filter(|shape| !shape.children.is_empty()).count())).expect("a page")
    }

    /// The members of an instance are made without a read of the whole page for each: a file of many BPMN shapes would cost the square of their number (5,000 of them ran for minutes).
    /// What is read is the chunk of the page each instance stands in, and its own members.
    #[test]
    fn the_members_of_many_instances_are_made_without_a_read_of_the_page_for_each() {
        const TASKS: usize = 400;
        let mut made = tasks(400);
        let before = crate::draw::page_index::SHAPES_READ.with(std::cell::Cell::get);
        swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
        let read = crate::draw::page_index::SHAPES_READ.with(std::cell::Cell::get) - before;
        let (shapes, groups) = shapes_and_groups(&made.doc);
        assert_eq!(groups, TASKS, "every task lists its members");
        let most = 2 * (TASKS * diacraft_doc::CHUNK + shapes);
        assert!(read <= most, "{read} shapes were read to make {shapes}, and {most} are enough");
    }

    /// E6 holds for the members of the instances too: they are charged to the room of the open before any is made. A file whose shapes would pass it keeps them as the stand-ins they are,
    /// counted so, and the model stays inside the room; with the room for them every one is drawn.
    #[test]
    fn e6_the_members_of_the_instances_are_charged_to_the_room_before_they_are_made() {
        const TASKS: u32 = 200;
        let held = |doc: &Document| held_bytes_of([doc], u64::MAX);
        let grown = |n: u32| {
            let mut made = tasks(n);
            let before = held(&made.doc);
            swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
            held(&made.doc).saturating_sub(before)
        };
        // What the master and one instance take, and what each instance after it takes.
        let (first, two) = (grown(1), grown(2));
        let each = two.checked_sub(first).expect("a second instance takes room");
        assert!(each > 0, "an instance holds its members");

        let mut made = tasks(TASKS);
        let room = made.report.model_bytes + first + 20 * each;
        let most = held(&made.doc) + first + 20 * each;
        swap_library_shapes(&mut made.doc, &mut made.report, room);
        let after = held(&made.doc);
        assert!(after <= most, "the model holds {after} bytes, and the room was for {most}");
        assert_eq!(shapes_and_groups(&made.doc).1, 0, "the tasks are the stand-ins they were");
        assert!(made.doc.masters.is_empty(), "no master was brought in");
        assert!(!made.report.warnings.contains_key(warn::LIBRARY_SHAPE_DRAWN), "nothing is counted as drawn");
        assert_eq!(made.report.warnings.get(warn::SHAPE_APPROXIMATED).map(|noted| noted.count), Some(u64::from(TASKS)));

        let mut made = tasks(TASKS);
        let room = made.report.model_bytes + first + 2 * u64::from(TASKS) * each;
        swap_library_shapes(&mut made.doc, &mut made.report, room);
        assert_eq!(shapes_and_groups(&made.doc).1, 200, "every task is drawn when its members fit");
        assert_eq!(made.report.warnings.get(warn::LIBRARY_SHAPE_DRAWN).map(|noted| noted.count), Some(u64::from(TASKS)));
    }

    #[test]
    fn a_file_with_no_mark_is_left_alone() {
        let mut made = read(page(&vertex("a", "shape=cloud;", 0.0, 0.0)).as_bytes(), &Limits::default()).expect("reads");
        let before = made.doc.clone();
        swap_library_shapes(&mut made.doc, &mut made.report, u64::MAX);
        assert_eq!(made.doc, before);
    }
}
