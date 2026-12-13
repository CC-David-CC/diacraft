//! Convert to Group of an SVG picture (the owner's rulings of 2026-12-05).
//!
//! **What it makes.** Each SVG picture named is read by the reader a paste uses (`diacraft_svg::read`) and replaced by one new group holding the shapes it made, in the SVG's order, its groups kept as
//! groups inside. The reader's viewport is laid on the picture's image box (`ImgOffsetX`, `ImgOffsetY`, `ImgWidth`, `ImgHeight`), stretched on each axis as the stand-in stretches the SVG, so that every
//! shape stands where the picture showed it; line weights and text sizes are scaled by the smaller of the two axes' scales. The group's frame is the picture's, so a turned or flipped picture gives a
//! group turned or flipped the same way. A cropped picture gives the whole of its SVG, and a note says that what the crop hid shows again. The shapes are brought into the drawing as a paste brings
//! another drawing's.
//!
//! **What the picture carried goes to the group**: its place in the stacking order, its layers, its Shape Data, user and hyperlink rows, its tooltip, text and protection cells, and
//! what reached it by its `ID` reaches the group, as for Change Shape (`change_ids.rs`): the glue of connectors, the formulas that named it, the ties of containers, lists and callouts and the anchors
//! of comments.
//!
//! **A plain shape** ((B); what the reference application does with a rectangle, with two and with a line): a shape that is no picture, group or guide,
//! is in no group, comes from no master and is no connector becomes a group that holds no members, in place: its kind changes and nothing else of it, so it has the same `ID`, name, place in the
//! stacking order, cells, geometry, text and style. A line stays one-dimensional, with its two ends. Several named become as many groups, each of its own, in the one step. The reference was read only
//! for these and for an instance of a master: the others stay refused in words that name them until it is read for them. A plain shape named with a picture of an SVG is left as it is.
//!
//! **An instance of a master** ((B): the reference application asks first, since converting it breaks its link to its master) is converted only when the call says so with
//! `break_master`: it is given what its master gave it ([`super::local::unlink_master`]), loses the link and becomes a group as a plain shape does. Without it the shape is left, in words that say so.
//! The window asks the person and then says so ([`breaks_a_master`]).
//!
//! **Left as it is**: a shape that is no SVG picture, a picture on a locked layer, one with `LockDelete` and one inside a group whose `LockGroup` is on, each with the words of
//! why. A call that converts nothing is refused in the words of the first. A picture with content that has no editable form, and one the reader will not read, refuses the whole call.
//!
//! **What it costs.** At most [`MAX_PICTURES`] pictures and [`MAX_BYTES`] of SVG in one call; the shapes and path segments of all of them together are held to the reader's budgets for one read
//! (10,000 shapes and 100,000 segments), and nothing is written until every picture has been read.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::cells_of;
use diacraft_doc::standin::Original;
use diacraft_doc::{
    Cell, CellAddr, Document, Links, MAX_SHAPES_PER_PAGE, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeList, ShapeRef, ShapeType, Sheet,
    SheetRef, Source, Value,
};
use diacraft_svg::read::{Limits, Note, NoteKind, ReadError, Selection, Stretch, read as read_svg, read_stretched};

use super::change::kept_cell;
use super::change_ids::{self, Move};
use super::connector_split::is_connector;
use super::group::{MAX_GROUP_DEPTH, levels};
use super::layers::{self, Locks};
use super::local::unlink_master;
use super::protect::{self, Lock, Passed, Why, passed_words};
use super::read::Reader;
use super::scan::Named;
use super::settle::{commit, settle};
use super::worked::Worked;
use super::{Problem, require_page, shape_mut};

/// The most pictures one call converts.
pub const MAX_PICTURES: usize = 1_024;

/// The most bytes of SVG one call reads, all its pictures together (the same picture shown twice counts twice, as it is read twice): four times the most one SVG may be.
pub const MAX_BYTES: u64 = 4 * Limits::CEILING.max_input_bytes as u64;

/// A picture or a plain shape that became a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    /// The `ID` it had.
    pub picture: u32,
    /// The `ID` of the group that takes its place: the same for a plain shape, which keeps its own.
    pub group: u32,
    /// How many shapes the group holds, at every depth: none for a plain shape.
    pub shapes: usize,
}

/// What a conversion did.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Outcome {
    pub converted: Vec<Converted>,
    /// The shapes left as they are, each with the words of why.
    pub skipped: Vec<(u32, String)>,
    /// What was drawn differently, once for each kind with a count, and what else the person should know.
    pub notes: Vec<String>,
    /// The highest `ID` given on the page.
    pub highest: u32,
}

/// Cells of a picture's frame, which the group takes.
const FRAME: [&str; 10] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY", "ResizeMode"];

/// The other cells of a picture that the group takes: its layers, its tooltip, the block of its text and its protection cells.
const CARRIED: [&str; 38] = [
    "LayerMember",
    "Comment",
    "TxtPinX",
    "TxtPinY",
    "TxtLocPinX",
    "TxtLocPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtAngle",
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
    "VerticalAlign",
    "TextBkgnd",
    "TextBkgndTrans",
    "TextDirection",
    "LockWidth",
    "LockHeight",
    "LockAspect",
    "LockMoveX",
    "LockMoveY",
    "LockRotate",
    "LockBegin",
    "LockEnd",
    "LockDelete",
    "LockSelect",
    "LockFormat",
    "LockCustProp",
    "LockTextEdit",
    "LockVtxEdit",
    "LockCrop",
    "LockGroup",
    "LockCalcWH",
    "LockReplace",
    "LockFromGroupFormat",
    "LockThemeColors",
    "LockThemeEffects",
];

/// The sections of a picture whose rows the group takes.
const ROWS: [&str; 3] = ["Property", "User", "Hyperlink"];

/// The sections that style a picture's text, which go with it.
const TEXT_SECTIONS: [&str; 4] = ["Character", "Paragraph", "Tabs", "Field"];

/// The most rows of one section that are carried.
const MAX_ROWS: usize = 1_024;

/// Closer than this to the box the picture's own crop is no crop.
const SAME: f64 = 1.0e-6;

/// What a shape named is.
enum Kind {
    Svg(Arc<diacraft_doc::Media>),
    /// A plain shape, with its name: converted when no picture of an SVG is named with it ((B)).
    Plain(String),
    /// A plain shape that is an instance of a master, with its name: converted as a plain shape is when the call breaks the link.
    Instance(String),
    /// Left as it is.
    Skip(Skip),
}

/// Why a shape is left as it is.
struct Skip {
    /// The words `skipped` gives it beside a picture that is converted.
    says: String,
    /// The words it is given when no picture is named, when they say more than `says`: they name the case it is ((B)). A call that converts nothing is refused in these.
    refuses: Option<String>,
    /// Whether a Protection lock is the why (a call that is refused whole for one ends as every refusal by a lock ends: [`protect::CLEAR_LOCK`]).
    by_protection: bool,
}

impl Skip {
    fn new(says: String) -> Skip {
        Skip { says, refuses: None, by_protection: false }
    }

    /// A shape that is no picture and cannot be turned into a group, with the case `why`.
    fn not_picture(name: &str, why: &str) -> Skip {
        Skip { refuses: Some(format!("{PLAIN_ONLY}; {why}")), ..Skip::new(format!("{name} is not a picture")) }
    }
}

/// The words that begin why a shape that is no picture is not turned into a group ((B)).
const PLAIN_ONLY: &str = "Convert to Group takes plain shapes drawn on the page";

/// Why the shape at `at`, which holds no picture, is not turned into a group: `None` for a plain shape, what the reference application was read to convert.
fn not_plain(reader: &Reader<'_>, shape: &Shape, at: &ShapeRef, name: &str) -> Option<String> {
    if shape.kind == ShapeType::Group || !shape.children.is_empty() {
        Some(format!("{name} is a group already"))
    } else if shape.kind == ShapeType::Guide {
        Some(format!("{name} is a guide"))
    } else if shape.kind != ShapeType::Shape || shape.foreign.is_some() {
        Some(format!("{name} is an object, not a plain shape"))
    } else if at.path.len() > 1 {
        Some(format!("{name} is in a group"))
    } else if reader.is_one_d(&SheetRef::Shape(at.clone())) && is_connector(reader, &SheetRef::Shape(at.clone())) {
        Some(format!("{name} is a connector"))
    } else {
        None
    }
}

/// The word of the format of a picture that is not an SVG, with its article.
fn format_words(media: &diacraft_doc::Media) -> String {
    if diacraft_doc::standin::is_webp(&media.bytes) {
        return "a WebP".to_owned();
    }
    match super::pictures::inspect(&media.bytes).map(|info| info.format.word().to_ascii_uppercase()) {
        // "an EMF" is read letter by letter; the others begin with a consonant sound.
        Ok(word) if word == "EMF" => format!("an {word}"),
        Ok(word) => format!("a {word}"),
        Err(_) => "a picture of another type".to_owned(),
    }
}

fn classify(doc: &Document, reader: &Reader<'_>, worked: &Worked<'_>, locks: &mut Locks, page: u32, id: u32, at: &ShapeRef) -> Result<Kind, Problem> {
    let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let name = protect::name_of(doc, at, id);
    // A shape on a locked layer is left as it is whatever it is, in the words of the lock, as every command that names shapes does.
    if let Some(layer) = locks.of(worked, page, shape, || SheetRef::Shape(at.clone()))? {
        return Ok(Kind::Skip(Skip::new(layers::locked_words(id, &layer))));
    }
    let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) else {
        return Ok(match not_plain(reader, shape, at, &name) {
            Some(why) => Kind::Skip(Skip::not_picture(&name, &why)),
            None if shape.master.is_some() || shape.master_shape.is_some() => Kind::Instance(name),
            None => Kind::Plain(name),
        });
    };
    if Original::of_media(media) != Some(Original::Svg) {
        let word = format_words(media);
        return Ok(Kind::Skip(Skip::new(format!("the picture {name} is {word}: Convert to Group converts only SVG pictures"))));
    }
    let sheet = SheetRef::Shape(at.clone());
    let passed = if protect::is_on(reader, &sheet, Lock::Delete) {
        // The convert takes the picture away, as a delete does: the words `shape.delete` gives.
        Some((Passed { id, name: name.clone(), why: Why::Own(Lock::Delete) }, "deleted"))
    } else {
        // A picture inside a group whose members are locked.
        protect::locked_group_above(doc, reader, at).map(|group| (Passed { id, name: name.clone(), why: Why::InGroup { group } }, "converted"))
    };
    if let Some((passed, done)) = passed {
        return Ok(Kind::Skip(Skip { by_protection: true, ..Skip::new(passed_words(&[passed], done).unwrap_or_default()) }));
    }
    Ok(Kind::Svg(Arc::clone(media)))
}

/// B: turns each of the plain shapes into a group of no members: its kind changes and nothing else of it, but an instance first loses its master, keeping what it gave.
fn convert_plain(doc: &mut Document, page: u32, plain: &[(u32, ShapeRef)], outcome: &mut Outcome) -> Result<(), Problem> {
    let mut changed = Vec::new();
    for (id, at) in plain {
        if doc.shape(at).is_some_and(|shape| shape.master.is_some() || shape.master_shape.is_some()) {
            changed.extend(unlink_master(doc, page, at)?);
        }
        shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?.kind = ShapeType::Group;
        outcome.converted.push(Converted { picture: *id, group: *id, shapes: 0 });
    }
    if !changed.is_empty() {
        commit(doc, page, &Changes { cells: changed, ..Changes::default() })?;
    }
    Ok(())
}

/// What each shape of `ids` (distinct, on `page`) is.
fn kinds_of(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef, Kind)>, Problem> {
    let named = Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let worked = Worked::new(doc);
    let mut locks = Locks::default();
    let mut kinds = Vec::with_capacity(ids.len());
    for id in ids {
        let at = named.require(*id)?;
        let kind = classify(doc, &reader, &worked, &mut locks, page, *id, &at)?;
        kinds.push((*id, at, kind));
    }
    Ok(kinds)
}

/// Whether Convert to Group of the shapes `ids` of `page` with `break_master` would break one of them from its master, which the window asks the person about first. Never with a
/// picture of an SVG among them, since the call then converts pictures; and no for shapes that cannot be looked at, which the command refuses in its own words.
pub fn breaks_a_master(doc: &Document, page: u32, ids: &[u32]) -> bool {
    let ids = super::scan::distinct(ids);
    if ids.len() > MAX_PICTURES {
        return false;
    }
    kinds_of(doc, page, &ids).is_ok_and(|kinds| {
        !kinds.iter().any(|(_, _, kind)| matches!(kind, Kind::Svg(_))) && kinds.iter().any(|(_, _, kind)| matches!(kind, Kind::Instance(_)))
    })
}

/// One picture read, and where its shapes go.
struct Read {
    id: u32,
    at: ShapeRef,
    selection: Selection,
    /// Where the lower-left corner of the image box is in the picture's own frame.
    offset: (f64, f64),
    cropped: bool,
}

/// The words of a read that gives no shapes.
fn cannot(name: &str, why: &ReadError) -> Problem {
    let words = match why {
        ReadError::Unsupported { features } => {
            let kinds: Vec<&str> = features.iter().map(|f| f.words()).collect();
            let list = match kinds.split_last() {
                Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
                _ => kinds.join(", "),
            };
            format!("its SVG uses {list}, which has no editable form, so it stays a picture")
        }
        ReadError::Empty => "its SVG draws nothing".to_owned(),
        why => why.to_string(),
    };
    Problem::failed(format!("the picture {name} cannot be converted: {words}"))
}

/// What the call has read, of the budgets it shares among its pictures.
#[derive(Default)]
struct Spent {
    bytes: u64,
    shapes: u64,
    segments: u64,
}

impl Spent {
    fn check(&self) -> Result<(), Problem> {
        let limits = Limits::CEILING;
        let most = |what: &str, got: u64, max: usize| {
            Problem::failed(format!("the pictures make {got} {what} between them, and Convert to Group makes at most {max} in one step"))
        };
        if self.shapes > limits.max_shapes as u64 {
            return Err(most("shapes", self.shapes, limits.max_shapes));
        }
        if self.segments > limits.max_path_segments as u64 {
            return Err(most("path segments", self.segments, limits.max_path_segments));
        }
        Ok(())
    }
}

/// The number of a cell of the picture, 0 when it holds none.
fn number(reader: &Reader<'_>, at: &ShapeRef, name: &str) -> f64 {
    reader.number(&SheetRef::Shape(at.clone()), name)
}

/// Reads the picture at `at` and lays its shapes on its image box.
fn read_one(doc: &Document, page: u32, id: u32, at: ShapeRef, media: &diacraft_doc::Media, spent: &mut Spent) -> Result<Read, Problem> {
    let name = protect::name_of(doc, &at, id);
    spent.bytes = spent.bytes.saturating_add(media.bytes.len() as u64);
    if spent.bytes > MAX_BYTES {
        return Err(Problem::failed(format!(
            "the pictures hold more than {} MiB of SVG between them, and Convert to Group reads no more in one step: convert fewer at a time",
            MAX_BYTES / (1024 * 1024)
        )));
    }
    let reader = Reader::new(doc);
    let (width, height) = (number(&reader, &at, "Width"), number(&reader, &at, "Height"));
    let given = |name: &str, whole: f64| {
        let v = number(&reader, &at, name);
        if v.is_finite() && v > 0.0 { v } else { whole }
    };
    let image = (given("ImgWidth", width), given("ImgHeight", height));
    let offset = (number(&reader, &at, "ImgOffsetX"), number(&reader, &at, "ImgOffsetY"));
    if !(image.0 > 0.0 && image.1 > 0.0 && offset.0.is_finite() && offset.1.is_finite()) {
        return Err(Problem::failed(format!("the picture {name} cannot be converted: it has no size")));
    }
    let cropped = offset.0 < -SAME || offset.1 < -SAME || offset.0 + image.0 > width + SAME || offset.1 + image.1 > height + SAME;
    // Drawing units to a paper inch: line weights and text are on paper, and the box is in drawing units.
    let k = super::units_per_inch(doc, page);
    let first = read_svg(&media.bytes, &Limits::default()).map_err(|why| cannot(&name, &why))?;
    spent.shapes = spent.shapes.saturating_add(first.work.shapes);
    spent.segments = spent.segments.saturating_add(first.work.path_segments);
    spent.check()?;
    let (sx, sy) = (image.0 / first.size.0, image.1 / first.size.1);
    let (px, py) = (sx / k, sy / k);
    if !(sx.is_finite() && sy.is_finite() && sx > 0.0 && sy > 0.0 && px > 0.0 && py > 0.0) {
        return Err(Problem::failed(format!("the picture {name} cannot be converted: its size is not one its SVG can be laid on")));
    }
    let close = |a: f64| (a - 1.0).abs() < 1.0e-9;
    let selection = if close(sx) && close(sy) && close(px) && close(py) {
        first
    } else {
        let stretch = Stretch { x: sx, y: sy, lengths: px.min(py), fine: px.max(py) };
        read_stretched(&media.bytes, &Limits::default(), stretch).map_err(|why| cannot(&name, &why))?
    };
    Ok(Read { id, at, selection, offset, cropped })
}

/// A copy of the picture's cell `name` for the group: its own as it is, one it inherits as the value it has.
fn carried_cell(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Option<Cell> {
    let found = res.resolve(sheet, &CellAddr::direct(name))?;
    if found.formula.source == Source::Local {
        return found.formula.cell.cloned();
    }
    kept_cell(&found)
}

/// The rows of `name` the picture has, each cell its own as it is and one it inherits as the value it has.
fn carried_rows(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Option<Section> {
    let key = SectionKey::new(name, None);
    let rows = res.effective_rows_within(sheet, &key, MAX_ROWS).and_then(Result::ok)?;
    if rows.is_empty() {
        return None;
    }
    let mut section = Section::new(name, None);
    for row in rows {
        let cells = cells_of(row.cells.iter().filter_map(|(n, found)| kept_cell(found).map(|c| (n.clone(), c))));
        let mut made = Row { cells, row_type: row.row_type.clone(), ..Row::default() };
        match &row.key {
            RowKey::Name(n) => made.name = Some(Arc::clone(n)),
            RowKey::Ix(ix) => made.ix = Some(*ix),
        }
        section.rows.push(Arc::new(made));
    }
    Some(section)
}

/// The group that takes the picture's place: the picture's frame, what it carried and `members`, holding the picture's `ID` until what named it is followed.
fn group_of(doc: &Document, at: &ShapeRef, id: u32, members: Vec<Arc<Shape>>) -> Result<Shape, Problem> {
    let picture = doc.shape(at).ok_or_else(|| Problem::failed("the picture went away"))?;
    let res = Resolver::new(doc);
    let of = SheetRef::Shape(at.clone());
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for name in FRAME.iter().chain(CARRIED.iter()) {
        if let Some(cell) = carried_cell(&res, &of, name) {
            sheet.set_cell(&CellAddr::direct(name), cell)?;
        }
    }
    for name in ROWS {
        if let Some(section) = carried_rows(&res, &of, name) {
            sheet.sections.push(Arc::new(section));
        }
    }
    if picture.text.is_some() {
        sheet.sections.extend(picture.sheet.sections.iter().filter(|s| TEXT_SECTIONS.contains(&s.name.as_str())).cloned());
    }
    sheet.check_limits()?;
    Ok(Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), children: ShapeList::from_vec(members), text: picture.text.clone(), ..Shape::new(id) })
}

/// How many shapes are at and below `shape`.
fn count_below(shapes: &[Arc<Shape>]) -> usize {
    let mut count = 0_usize;
    let mut stack: Vec<&Shape> = shapes.iter().map(Arc::as_ref).collect();
    while let Some(shape) = stack.pop() {
        count = count.saturating_add(1);
        stack.extend(shape.children.iter().map(Arc::as_ref));
    }
    count
}

/// Moves the shapes at the top of a read by `offset`, from the read's page into the picture's frame.
fn offset_members(members: &mut [Arc<Shape>], offset: (f64, f64)) -> Result<(), Problem> {
    for member in members {
        let member = Arc::make_mut(member);
        let sheet = Arc::make_mut(&mut member.sheet);
        for (name, by) in [("PinX", offset.0), ("PinY", offset.1)] {
            let held = sheet.cell(name).cloned().ok_or_else(|| Problem::failed("a shape of the SVG has no pin"))?;
            let at = held.value.as_ref().and_then(Value::number).ok_or_else(|| Problem::failed("a shape of the SVG has no pin"))?;
            let moved = super::checked(name, at + by)?;
            let mut cell = Cell::constant(Value::from_text(&crate::stencil::number_text(moved)));
            cell.unit.clone_from(&held.unit);
            sheet.set_cell(&CellAddr::direct(name), cell)?;
        }
    }
    Ok(())
}

/// The cells of the frames the groups hold, so that what reads one is worked out again.
fn frame_changes(doc: &Document, groups: &[ShapeRef]) -> Vec<(SheetRef, CellAddr)> {
    groups
        .iter()
        .filter(|at| doc.shape(at).is_some())
        .flat_map(|at| FRAME.iter().map(|name| (SheetRef::Shape(at.clone()), CellAddr::direct(name))))
        .collect()
}

/// Converts the SVG pictures among `ids` of `page` into groups. The new groups and their shapes take `ID`s above `above` and above every `ID` of the page. A
/// refusal leaves the document as it was (the caller edits a copy). `break_master` lets an instance of a master be converted, losing its link.
pub fn convert_to_group(doc: &mut Document, page: u32, ids: &[u32], above: u32, break_master: bool) -> Result<Outcome, Problem> {
    require_page(doc, page)?;
    let ids = super::scan::distinct(ids);
    if ids.is_empty() {
        return Err(Problem::bad("`ids` must name a shape at least"));
    }
    if ids.len() > MAX_PICTURES {
        return Err(Problem::bad(format!("`ids` names {} shapes, and at most {MAX_PICTURES} are converted at once", ids.len())));
    }
    let mut outcome = Outcome::default();
    let kinds = kinds_of(doc, page, &ids)?;
    // With a picture of an SVG named, the call converts pictures; with none, plain shapes.
    let pictures = kinds.iter().any(|(_, _, kind)| matches!(kind, Kind::Svg(_)));
    // Whether the first shape left as it is was left for a Protection lock.
    let mut first_by_protection: Option<bool> = None;
    let mut wanted: Vec<(u32, ShapeRef, Arc<diacraft_doc::Media>)> = Vec::new();
    let mut plain: Vec<(u32, ShapeRef)> = Vec::new();
    for (id, at, kind) in kinds {
        let skip = match kind {
            Kind::Svg(media) => {
                wanted.push((id, at, media));
                continue;
            }
            Kind::Plain(_) if !pictures => {
                plain.push((id, at));
                continue;
            }
            Kind::Instance(_) if !pictures && break_master => {
                plain.push((id, at));
                continue;
            }
            Kind::Instance(name) => Skip {
                refuses: Some(format!(
                    "{name} was made from a master, and Convert to Group breaks its link to the master: pass break_master true to do that"
                )),
                ..Skip::new(format!("{name} is not a picture"))
            },
            Kind::Plain(name) => Skip::new(format!("{name} is not a picture")),
            Kind::Skip(skip) => skip,
        };
        first_by_protection = first_by_protection.or(Some(skip.by_protection));
        let says = match skip.refuses {
            Some(case) if !pictures => case,
            _ => skip.says,
        };
        outcome.skipped.push((id, says));
    }
    if !plain.is_empty() {
        convert_plain(doc, page, &plain, &mut outcome)?;
        return Ok(outcome);
    }
    if wanted.is_empty() {
        // Refused in the words of the first shape left as it is, as `hyperlink.add` refuses when it adds to none; for a Protection lock, as every refusal by one ends.
        let words = outcome.skipped.first().map_or_else(|| "nothing was converted".to_owned(), |(_, words)| words.clone());
        return Err(if first_by_protection == Some(true) { Problem::failed(format!("{words}{}", protect::CLEAR_LOCK)) } else { Problem::bad(words) });
    }
    // Every picture is read before anything is written.
    let mut spent = Spent::default();
    let mut reads = Vec::with_capacity(wanted.len());
    for (id, at, media) in wanted {
        reads.push(read_one(doc, page, id, at, &media, &mut spent)?);
    }
    let before = doc.clone();
    let mut notes: BTreeMap<NoteKind, u32> = BTreeMap::new();
    let mut floor = above;
    let mut moves: Vec<Move> = Vec::with_capacity(reads.len());
    let mut groups: Vec<ShapeRef> = Vec::with_capacity(reads.len());
    for read in &reads {
        for Note { kind, count } in &read.selection.notes {
            let held = notes.entry(*kind).or_default();
            *held = held.saturating_add(*count);
        }
        let (highest, count) = super::page_stats(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
        let group_id = highest.max(floor).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        let copy = super::copy_shapes(&read.selection.document, read.selection.page, &read.selection.ids)?;
        let fragment = copy.to_fragment()?;
        let reservation = crate::memory::reserve_read_brief();
        let limits = diacraft_native::Limits {
            max_memory: reservation.bytes().min(crate::nativefile::open::READ_BUDGET),
            ..diacraft_native::fragment::limits()
        };
        let clip = super::Clipboard::from_fragment(&fragment, &limits)?;
        let first = group_id.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        let mut brought = super::clipboard::bring_shapes(doc, page, &clip, first)?;
        floor = brought.highest.max(group_id);
        offset_members(&mut brought.shapes, read.offset)?;
        let shapes = count_below(&brought.shapes);
        if count.saturating_add(shapes) > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        let name = doc.shape(&read.at).and_then(|s| s.name_u.clone().or_else(|| s.name.clone()));
        let mut group = group_of(doc, &read.at, read.id, brought.shapes)?;
        if read.at.path.len().saturating_sub(1).saturating_add(levels(&group)) > MAX_GROUP_DEPTH {
            return Err(Problem::failed(format!("shapes are nested too deeply to convert here (at most {MAX_GROUP_DEPTH} levels)")));
        }
        // A formula that named the picture by its name names the group by `Sheet.<id>`, which a name of that form is read as: the name is held while the formulas are followed, and then taken off.
        if name.is_some() {
            group.name_u = Some(Arc::from(format!("Sheet.{group_id}")));
        }
        *shape_mut(doc, page, &read.at.path).ok_or_else(|| Problem::failed("the picture went away"))? = group;
        moves.push(Move { at: read.at.clone(), was: read.id, now: group_id, name });
        groups.push(read.at.clone());
        outcome.converted.push(Converted { picture: read.id, group: group_id, shapes });
        outcome.highest = floor;
        outcome.notes.extend(brought.notes);
    }
    change_ids::renumber(doc, page, &moves)?;
    for at in &groups {
        if let Some(group) = shape_mut(doc, page, &at.path) {
            group.name_u = None;
        }
    }
    let changed = frame_changes(doc, &groups);
    commit(doc, page, &Changes { cells: changed, ..Changes::default() })?;
    let touched: Vec<u32> = outcome.converted.iter().map(|c| c.group).collect();
    settle(doc, &before, page, &touched, &[])?;
    for (kind, count) in notes {
        outcome.notes.push(format!("{} ({count})", kind.words()));
    }
    if reads.iter().any(|r| r.cropped) {
        outcome.notes.push("the picture was cropped: what the crop hid shows again".to_owned());
    }
    Ok(outcome)
}
