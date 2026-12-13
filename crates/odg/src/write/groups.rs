//! New groups: a group of new shapes is written as a `draw:g` holding its members, each placed on the
//! page by the map of the groups around it (a group has no frame of its own in ODF, so the members' attributes are the page's).
//!
//! **What the reader gives back**: a group whose frame is the smallest upright box that holds its members, no turn and no flip, its pin at the
//! box's middle and `LocPinX`, `LocPinY` half its size by the formulas `Width*0.5` and `Height*0.5`; each member's cells then measured from the box's lower-left corner.
//! A `draw:g` has no frame, no angle and no pin of its own: ODF 1.3 Part 3 §10.3.15 (the schema's `draw-g` and `draw-g-attlist`, read 2026-11-20) gives it an id, a name, a
//! style, a z-index, the anchor and caption attributes every shape has, and **`svg:y` alone**, with no `svg:x`, `svg:width`, `svg:height` or `draw:transform`, and its content
//! is its members; one coordinate is no frame, and R43 gives the reading. So **a group the writer writes is one the reader rebuilds from its members, and it is the box of
//! them.**
//!
//! **A group whose frame is that box is written as it is, whatever the turn of its members**: the group's frame is compared to the box at [`FRAME_TOLERANCE`],
//! which is the precision of the frame cells a drawing handed to the writer holds (every one at nine places, which carries a turned member's corner to a few parts in a
//! hundred million), and not at the writer's own 1E-12, which no turned member's box ever met. **A group whose frame is not that box** (a size it was held to by
//! `LockCalcWH` after a member moved out, a margin, a pin set away from the middle) **is written as its members all the same, and the save says so in a note**
//! ([`crate::SaveNote::GroupFrameNotKept`]): the file has no place for the frame, and the reopened group is the box of its members. Its members are placed by its
//! map, so they are where the session has them on the page. A group with a cell of its own beyond the frame, or a section, has data, which DiaCraft's document file
//! carries (`ext::docfile`, `group` entries: written for the model's groups by the file's own plan). A group's own text is written in one more member, its face ([`Face`], ORG.GROUPS.ODG).
//!
//! **A turned or flipped group is written too**: a `draw:g` has no transform, so each member is written at its page pose ([`super::own::PageTurn`]), the face at
//! the group's page pose, and the group's page turn and flips ride in its entry as `turn` beside `box` and `frame` ([`KeptFrame`]). Where the turn has no place (a flat drawing, or a group whose
//! name is not its own) and there is no face, the members are written and the save says so. A flip of a group of the file in a save into the file is written too: its members are written by their
//! kinds (the bullet on flips). **Refused in words:** a frame that is not numbers.

use diacraft_doc::Shape;

use super::WriteError;
use super::compare::NewShape;
use super::own;
use crate::read::Affine;

/// How far a new group's frame may be from the box of its members and still be that box, inches: a millionth of an inch (25 nanometres, a four-hundredth of the
/// hundredth of a millimetre a path is written in). **The frame cells of a drawing handed to the writer are at nine places** (`flatten.rs` of the engine writes each
/// number so, and so does `shape.group`), so the group's size and pin are off the exact box by half a billionth each, and a member's box worked from its pin, its size
/// and its angle each so rounded is off by that and by a turn of half a billionth of a radian carried to its corners: a few parts in a hundred million at the size of a
/// page, a hundred times less than this. A frame within it reads back as the session's (the reader makes the box from what is written, at 1E-12).
pub(crate) const FRAME_TOLERANCE: f64 = 1e-6;

/// The part of the size of a group that its frame may be off its members' box by, beside [`FRAME_TOLERANCE`]: a billionth of the largest length the frame has (a member
/// turned by a rounded angle is off by that angle's half billionth of a radian times its distance from the turn, which grows with the size of the group, and a drawing
/// nested deeply carries the rounding of each level), so that a group a thousand inches wide is held to a millionth of that and not to a millionth of an inch.
pub(crate) const FRAME_RELATIVE: f64 = 1e-9;

/// How far a group's frame may be from the box of its members in a drawing whose group has the largest length `scale` (inches): [`FRAME_TOLERANCE`] or
/// [`FRAME_RELATIVE`] of the length, whichever is more. (A length that is not a number leaves [`FRAME_TOLERANCE`].)
pub(crate) fn tolerance(scale: f64) -> f64 {
    FRAME_TOLERANCE.max(FRAME_RELATIVE * scale)
}

/// A box as `(x0, y0, x1, y1)`, inches, y up.
type Box4 = (f64, f64, f64, f64);

/// What the members of a group take up, in the frame their cells are in (the group's own).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Span {
    /// No member yet.
    Empty,
    /// The smallest upright box that holds every member.
    Box(Box4),
    /// A member whose frame is not numbers.
    Unreadable,
}

impl Span {
    /// The span of both.
    pub(crate) fn join(self, other: Span) -> Span {
        match (self, other) {
            (Span::Unreadable, _) | (_, Span::Unreadable) => Span::Unreadable,
            (Span::Empty, s) | (s, Span::Empty) => s,
            (Span::Box((a, b, c, d)), Span::Box((e, f, g, h))) => Span::Box((a.min(e), b.min(f), c.max(g), d.max(h))),
        }
    }

    /// The span in the parent's frame, by the map `map` of the group's own frame to it: the box of the corners of the box carried over (a group's place in the group round
    /// it is those four points). `Unreadable` when the map is not numbers.
    pub(crate) fn carried(self, map: Option<Affine>) -> Span {
        match (self, map) {
            (Span::Empty, _) => Span::Empty,
            (Span::Unreadable, _) | (Span::Box(_), None) => Span::Unreadable,
            (Span::Box((x0, y0, x1, y1)), Some(m)) => [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                .iter()
                .map(|&(x, y)| {
                    let p = m.apply(x, y);
                    Span::Box((p.0, p.1, p.0, p.1))
                })
                .fold(Span::Empty, Span::join),
        }
    }
}

/// The box a shape takes up in its parent's frame: its frame turned, or for a 1-D shape its two ends. `None` for a cell that is not a number.
pub(crate) fn extent(shape: &Shape) -> Option<Box4> {
    if shape.sheet.cell("BeginX").is_some() {
        let [a, b] = own::ends(&shape.sheet, &Affine::IDENTITY)?;
        return Some((a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)));
    }
    let pose = own::pose_2d(&shape.sheet, &Affine::IDENTITY)?;
    let [a, b, c, d] = pose.lin;
    let (w, h) = pose.size;
    let (ex, ey) = (((a.abs() * w) + (c.abs() * h)) / 2.0, ((b.abs() * w) + (d.abs() * h)) / 2.0);
    Some((pose.centre.0 - ex, pose.centre.1 - ey, pose.centre.0 + ex, pose.centre.1 + ey))
}

/// What `shape` takes up in its parent's frame, as the reader counts it: its extent for a leaf, and for a group the box of its members carried by its own place. A stack of the shapes still to
/// look at, so no input makes the walk recurse; one step for each shape.
pub(crate) fn span_of(shape: &Shape, steps: &mut u64) -> Span {
    // The shapes still to look at, each with the map of the groups between it and `shape`'s parent.
    let mut stack: Vec<(&Shape, Option<Affine>)> = vec![(shape, Some(Affine::IDENTITY))];
    let mut out = Span::Empty;
    while let Some((here, map)) = stack.pop() {
        *steps = steps.saturating_add(1);
        if here.children.is_empty() {
            out = out.join(extent(here).map_or(Span::Unreadable, Span::Box).carried(map));
        } else {
            let inner = map.zip(own::local_to_parent(&here.sheet)).map(|(m, l)| own::compose(&m, &l));
            stack.extend(here.children.iter().map(|c| (&**c, inner)));
        }
    }
    out
}

/// What the members of each new group take up in the group's own frame, for the list of new shapes `news` (a group is followed by its members, so a member's place is
/// after its group's): **the shapes that the reader would find inside the group, to the leaves.** A member that is a group counts by the box of its own members (carried
/// by its map), and not by its own frame, which the file does not keep: the reader makes each group's frame from its members, so the frame of a group round it is the box of
/// theirs. One pass from the last shape to the first, each shape once, so the cost is the number of shapes and no more. Gives one entry for each new shape (the span of a
/// shape that holds no member is [`Span::Empty`]), or none at all when the list holds no member of a group.
pub(crate) fn spans_inside(news: &[NewShape], steps: &mut u64) -> Result<Vec<Span>, WriteError> {
    if news.iter().all(|n| n.parent.is_none() && n.shape.children.is_empty()) {
        return Ok(Vec::new());
    }
    let mut inside: Vec<Span> = Vec::new();
    inside.try_reserve_exact(news.len()).map_err(|_| WriteError::Limit { what: "memory for the new shapes of a page", max: news.len() as u64 })?;
    inside.resize(news.len(), Span::Empty);
    // The members of a new group that are shapes of the file, moved into it: they are no new shape, and count in its box from the model.
    let new_ids: std::collections::HashSet<u32> = news.iter().map(|n| n.shape.id).collect();
    for (k, n) in news.iter().enumerate() {
        for member in n.shape.children.iter().filter(|m| !new_ids.contains(&m.id)) {
            let span = span_of(member, steps);
            if let Some(slot) = inside.get_mut(k) {
                *slot = slot.join(span);
            }
        }
    }
    for (k, n) in news.iter().enumerate().rev() {
        *steps = steps.saturating_add(1);
        let Some(parent) = n.parent else { continue };
        let span = if n.shape.children.is_empty() {
            extent(&n.shape).map_or(Span::Unreadable, Span::Box)
        } else {
            inside.get(k).copied().unwrap_or(Span::Empty).carried(own::local_to_parent(&n.shape.sheet))
        };
        if let Some(slot) = inside.get_mut(parent) {
            *slot = slot.join(span);
        }
    }
    Ok(inside)
}

/// Whether a group of the model was read with an automatic graphic style of its own (`draw:style-name`, held by the reader): the model writer writes that style back with the group
/// As it writes a shape's, and the cells the style gives the group are the markup's.
///
/// **The one answer is [`super::shapes::AsRead::of_group`]'s**: the group names a style when its record is not `Ok(None)`, so a group whose name the writer refuses (a character XML
/// 1.0 does not allow) is a styled group, as the markup sees it (it refuses the save), and the document file and the markup never tell two groups apart.
pub(crate) fn names_a_style(shape: &Shape) -> bool {
    !matches!(super::shapes::AsRead::of_group(shape), Ok(None))
}

/// The cells of a group that its own style says (the model path: [`names_a_style`]): **the cells the reader reads back from the style the writer writes**, which are no data of DiaCraft's for
/// the group, and so no entry of the document file is made for them (`ext::docfile`). The same cells [`super::shapes`] writes natively for a shape of the file, but those a file's colour
/// or number spells back as they are (a cell with a formula, or a colour the file does not spell as the cell does, is carried beside the style, as an entry says).
pub(crate) fn style_cells(shape: &Shape) -> Vec<&'static str> {
    if !names_a_style(shape) {
        return Vec::new();
    }
    let (_, mut ops, mut names) = super::shapes::native_style_as(&shape.sheet, &[], true, true);
    super::held::graphic_ops_said(shape, &mut ops, &mut names);
    names.retain(|name| shape.sheet.cells.get(*name).is_some_and(|cell| crate::ext::native::style_reproduced_read(name, cell)));
    names
}

/// The words of the refusal of a group's text that no face can hold (ORG.GROUPS.ODG): the face is a custom shape on the group's frame, so the words of a group whose frame is no lengths
/// above 0 have no place in the file; they are refused, and never dropped.
pub(crate) const WORDS_GROUP_TEXT_NO_FACE: &str = "a text on a group whose frame has no size (a group's text is written in one more member on the group's frame, which such a group does not have in the file: give the group a size, or put the text on a shape beside it)";

/// The words of the refusal of a new picture that holds members (a picture is written as a frame holding the picture, and a group as a `draw:g` holding its members: the
/// shape cannot be both).
pub(crate) const WORDS_PICTURE_GROUP: &str =
    "a new picture that is a group (a picture is written as a frame and a group as its members: take the members out of the picture)";

/// The words of the refusal of a new line or connector that holds members (a one-dimensional shape is written as a line or a connector, and a group as its members: the
/// shape cannot be both, and the ends of a `draw:g` are nobody's).
pub(crate) const WORDS_LINE_GROUP: &str = "a new line or connector that is a group (a one-dimensional shape is written as a line or a connector and a group as its members: take the members out of it)";

/// The angle and the two flips a group's sheet holds, as numbers (a cell that is not there, or not a number, is 0).
pub(crate) fn turn_of_sheet(sheet: &diacraft_doc::Sheet) -> [f64; 3] {
    ["Angle", "FlipX", "FlipY"].map(|name| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0))
}

/// Whether `cell` is one the model gained at 0 for a turn cell (`Angle`, `FlipX`, `FlipY`) that the file's group (`base`) lacks: a constant 0 and nothing else on it. The
/// reader makes these cells only when they are not 0, so a group that holds one at 0 turns no more than one that holds none ([`turn_of_sheet`] reads both as 0), and the
/// cell is no change of the group's frame.
fn is_turn_gained_at_zero(base: &diacraft_doc::Sheet, name: &str, cell: &diacraft_doc::Cell) -> bool {
    ["Angle", "FlipX", "FlipY"].contains(&name)
        && base.cell(name).is_none()
        && matches!(cell.formula, diacraft_doc::FormulaSlot::Absent)
        && cell.error.is_none()
        && cell.raw.is_empty()
        && cell.extra.is_none()
        && cell.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0)
}

/// Whether `cell` is an `Angle` the model gained that the file's group lacks, a plain number and nothing else on it: **a turn, which is written** (its members turned, its entry's `turn`).
fn is_plain_turn_gained(base: &diacraft_doc::Sheet, name: &str, cell: &diacraft_doc::Cell) -> bool {
    name == "Angle"
        && base.cell(name).is_none()
        && matches!(cell.formula, diacraft_doc::FormulaSlot::Absent)
        && cell.error.is_none()
        && cell.raw.is_empty()
        && cell.extra.is_none()
        && cell.value.as_ref().and_then(diacraft_doc::Value::number).is_some_and(f64::is_finite)
}

/// Whether a group's change (`delta`, from the sheet `base` the file's group has) holds an edit of a frame cell that the file cannot say (`moved` says the group changed lists in this save, so a
/// formula Group or Add to Group gave it of its frame or pose rides in its entry): a cell of the frame given a formula
/// or other content, one set as a number to put the pin elsewhere, or one taken out. The frame is the box of the members and no entry of the document file carries it, so
/// such an edit would be written nowhere. **A turn cell the model gained at 0 is not one** ([`is_turn_gained_at_zero`]): it is the turn the file's group has, and the
/// change that holds it beside another cell is saved. **Nor is a size that goes back to the master's formula** ([`is_size_gone_back_to_the_master`]).
pub(crate) fn frame_cell_edited(base: &diacraft_doc::Sheet, delta: &own::Tier2Delta, moved: bool) -> bool {
    delta.cells.iter().any(|(name, cell)| {
        own::POSE_CELLS.contains(&name.as_str())
            && !(moved && rides_as_frame_formula(name.as_str(), cell))
            && !is_turn_gained_at_zero(base, name.as_str(), cell)
            && !is_plain_turn_gained(base, name.as_str(), cell)
            && !is_size_gone_back_to_the_master(base, name.as_str(), cell)
            && !had_a_riding_formula(base, name.as_str())
    }) || delta.removed_cells.iter().any(|name| own::POSE_CELLS.contains(&name.as_str()))
}

/// Whether the file's group holds a formula of its own in the frame cell `name` ([`rides_as_frame_formula`]): its entry carries it, so a change of it, to a number (a move
/// or a resize of a member group) or to another formula, is written: the entry is made again from the model, and the members are moved to the values.
fn had_a_riding_formula(base: &diacraft_doc::Sheet, name: &str) -> bool {
    base.cell(name).is_some_and(|cell| rides_as_frame_formula(name, cell))
}

/// Whether the frame or pose cell `name` of a group holds a formula that the markup cannot say and that the reader does not make: such a cell rides, formula and value, in the group's
/// entry of DiaCraft's document file (item 5). **The local pin at the middle**, `Width*0.5` and `Height*0.5`, is what the reader makes for a group, and
/// rides in no entry; a plain number rides in none either.
pub(crate) fn rides_as_frame_formula(name: &str, cell: &diacraft_doc::Cell) -> bool {
    let diacraft_doc::FormulaSlot::Local(formula) = &cell.formula else { return false };
    !matches!((name, &*formula.source), ("LocPinX", "Width*0.5") | ("LocPinY", "Height*0.5"))
}

/// **Whether a group whose frame cells have these numbers is read back on the frame the session has** (the member formulas' bullet; the owner's Q36 (a), 2026-12-05):
/// every group is, by the box of its members, its face, its turn or the frame its entry (a flat drawing: its style) keeps, **but one whose frame is not numbers or is past what the reader reads**.
/// The numbers are the group's `Width`, `Height`, `LocPinX`, `LocPinY`, `PinX` and `PinY`. The engine asks this of every group round a member, and keeps the member's formulas only where it holds, so
/// that the writer and the engine judge alike.
#[must_use]
pub fn group_frame_reads_back([width, height, loc_x, loc_y, pin_x, pin_y]: [f64; 6]) -> bool {
    [width, height, loc_x, loc_y, pin_x, pin_y].iter().all(|v| v.is_finite() && v.abs() <= MOST_FRAME_NUMBER) && width >= 0.0 && height >= 0.0
}

/// Whether `cell` is the group's `Width` or `Height` gone from the number the file's group has back to the master's formula (after an `.odg` reopen a change of a plant's
/// spacing clears the size, so that the master's formula shows again). It is a resize: the members' box says the size, and a read gives the number again, as it did before.
fn is_size_gone_back_to_the_master(base: &diacraft_doc::Sheet, name: &str, cell: &diacraft_doc::Cell) -> bool {
    ["Width", "Height"].contains(&name)
        && base.cell(name).is_some_and(|had| matches!(had.formula, diacraft_doc::FormulaSlot::Absent))
        && matches!(cell.formula, diacraft_doc::FormulaSlot::Inherit)
        && cell.error.is_none()
        && cell.raw.is_empty()
        && cell.extra.is_none()
        && cell.value.as_ref().and_then(diacraft_doc::Value::number).is_some()
}

/// Whether the shape's own text holds anything: characters, or a field or a mark.
pub(crate) fn holds_text(shape: &Shape) -> bool {
    shape.text.as_ref().is_some_and(|t| t.parts.iter().any(|p| !matches!(p, diacraft_doc::TextPart::Chars(c) if c.is_empty())))
}

/// The local name of the attribute of DiaCraft's extension that marks the automatic style of a group's face, the one more member that holds the group's own figure and words
/// (`diacraft:face`), and its two values: `1` for a face that holds the group's figure (and its words, when it has any), `text` for one that holds its words alone.
pub(crate) const FACE_ATTR: &str = "face";
pub(crate) const FACE_VALUE: &str = "1";
pub(crate) const FACE_TEXT_VALUE: &str = "text";

/// What a face's own style says it holds ([`FACE_ATTR`]): the group's figure (`1`), or its words alone (`text`, ORG.GROUPS.ODG).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceMark {
    /// `diacraft:face="1"`: the group's own figure, its words too when it has any.
    Figure,
    /// `diacraft:face="text"`: the group's words, on a custom shape with no fill and no line.
    Text,
}

impl FaceMark {
    /// The mark an attribute's value says, `None` for a value that is neither.
    pub(crate) fn of(value: &str) -> Option<FaceMark> {
        match value {
            FACE_VALUE => Some(FaceMark::Figure),
            FACE_TEXT_VALUE => Some(FaceMark::Text),
            _ => None,
        }
    }

    /// The attribute's value.
    pub(crate) fn value(self) -> &'static str {
        match self {
            FaceMark::Figure => FACE_VALUE,
            FaceMark::Text => FACE_TEXT_VALUE,
        }
    }
}

/// The sections of a shape's text rows: what a face's words are formatted by, and ride with them (ORG.GROUPS.ODG).
pub(crate) const TEXT_SECTIONS: [&str; 4] = ["Character", "Paragraph", "Tabs", "Field"];

/// The path of a text face, which draws nothing (its style has no fill and no line): the rectangle of its frame, so that another program sets the words in the frame.
pub(crate) const TEXT_FACE_PATH: &str = "M 0 0 L 21600 0 21600 21600 0 21600 Z N";

/// **The face of a group: the one more member that holds the figure the group draws itself and its own words** (ORG.GROUPS.ODG): a `draw:g` holds no
/// geometry and no text, so a group's own `Geometry` (a face's disc and mouth, a cylinder's body, a ribbon's panels) and its own words (an org chart position's name and title) were drawn by
/// DiaCraft alone, and other programs drew only the members. The member is a custom shape on the group's frame whose path is that `Geometry` (or, for a group that draws none, the frame's
/// rectangle with no fill and no line), whose text is the group's, and whose own automatic style carries [`FACE_ATTR`]; it is placed first when the group draws its members over its own
/// drawing (`DisplayMode` 1) and last otherwise. **The entry still carries the group's `Geometry`** (and the frame it keeps), and DiaCraft's reader reads a group that has an
/// entry by it, as before; the words are read from the face for every group, since they are the file's own (tier 1), with DiaCraft's data of them on the face's style beside them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Face {
    /// The member is the group's first, behind its members (`DisplayMode` 1); otherwise its last.
    pub behind: bool,
    /// The member's `draw:enhanced-path`, in the view box `0 0 21600 21600` (`geometry::drawn_outline`), for a face that holds the group's figure; `None` for a text face ([`TEXT_FACE_PATH`]).
    pub path: Option<String>,
    /// The rows the path was made from, which its making walked.
    pub rows: usize,
    /// The face holds the group's words.
    pub words: bool,
}

impl Face {
    /// What the face's own style says it holds.
    pub(crate) fn mark(&self) -> FaceMark {
        if self.path.is_some() { FaceMark::Figure } else { FaceMark::Text }
    }
}

/// The face of the group `shape`, when the writer writes one ([`Face`]), judged by `figure` (the shape the caller resolved for the group, [`super::WriteOptions::group_figures`]: its sheet the
/// group's frame, look, text block and text rows, its text the group's words) or, when there is none, by the group itself: **a two-dimensional group, turned or flipped or not (its face is written at the group's page pose), of a frame that is
/// lengths above 0, that draws a figure of its own or holds words of its own.** It draws a figure when its `DisplayMode` is not 0 (none is 2, the members over nothing)
/// **and its own `Geometry` sections a custom shape's path draws** (`geometry::drawn_outline`: each coordinate as its value is, since the rows ride in the
/// entry; an `EllipticalArcTo` the path cannot draw, or a section past what a path holds, gives none, and the entry alone carries the figure, as before). It holds words when its text holds
/// anything ([`holds_text`]), whatever its `DisplayMode`: the words are never dropped. `None` for any other shape: one with no members, or a 1-D one.
pub(crate) fn face_of(shape: &Shape, figure: Option<&Shape>) -> Option<Face> {
    let source = figure.unwrap_or(shape);
    let sheet = &*source.sheet;
    if shape.children.is_empty() || sheet.cell("BeginX").is_some() {
        return None;
    }
    let pose = own::pose_2d(sheet, &Affine::IDENTITY)?;
    let (w, h) = pose.size;
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return None;
    }
    let mode = sheet.cell("DisplayMode").and_then(|c| c.value.as_ref()?.number()).unwrap_or(2.0);
    let drawn = if mode != 0.0 && sheet.sections.iter().any(|s| s.name.as_str() == "Geometry") {
        super::geometry::drawn_outline(sheet).ok().map(|outline| (outline.path, outline.rows))
    } else {
        None
    };
    let words = words_of(shape, figure).is_some();
    if drawn.is_none() && !words {
        return None;
    }
    let (path, rows) = drawn.map_or((None, 0), |(path, rows)| (Some(path), rows));
    Some(Face { behind: mode == 1.0, path, rows, words })
}

/// The shape whose text and text rows a group's face holds: the caller's resolved figure when its text holds anything (an instance's words and rows merged with its master's), else the
/// group itself when its own text does; `None` for a group that holds no words.
pub(crate) fn words_of<'s>(shape: &'s Shape, figure: Option<&'s Shape>) -> Option<&'s Shape> {
    figure.filter(|f| holds_text(f)).or_else(|| holds_text(shape).then_some(shape))
}

/// The cells of a group's text block and of its margins and alignment that its face says and a read gives back (`read`'s `FACE_TEXT_CELLS`), each with the length of the frame a
/// share of it names, for a cell that has one.
const BLOCK_SAID: [(&str, Option<&str>); 6] = [
    ("TxtPinX", Some("Width")),
    ("TxtPinY", Some("Height")),
    ("TxtWidth", Some("Width")),
    ("TxtHeight", Some("Height")),
    ("TxtAngle", None),
    ("VerticalAlign", None),
];

/// Whether `cell` is a number a face's own markup says back: no formula, or a share of the length `axis` of the frame (`Width`, `Height*0.75`), which the read gives again by its
/// own formula of the same share.
fn is_said(cell: &diacraft_doc::Cell, axis: Option<&str>) -> bool {
    let Some(text) = cell.formula.text() else { return true };
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    axis.is_some_and(|axis| text == axis || text.strip_prefix(axis).and_then(|t| t.strip_prefix('*')).is_some_and(|k| k.parse::<f64>().is_ok()))
}

/// Takes the cells of the group's block that its face says into the sheet a read rebuilds (`native`), so that a flat drawing, which has no document file, holds no data for
/// them (the face carries the pose and the block).
pub(crate) fn block_said_into(sheet: &diacraft_doc::Sheet, native: &mut diacraft_doc::Sheet) {
    for (name, axis) in BLOCK_SAID {
        if let Some(cell) = sheet.cells.get(name)
            && is_said(cell, axis)
        {
            // A write the sheet refuses (a full list of cells) leaves the cell as data, which a flat file refuses by name.
            let _ = native.set_cell(&diacraft_doc::CellAddr::direct(name), cell.clone());
        }
    }
}

/// **The groups of `page` turned or flipped on the page whose face says their words and their block** (a face with words, whose block is the whole frame or a rectangle its
/// `draw:text-areas` says). One walk of the page, a step each, which stops past `room`.
pub(crate) fn said_by_faces(page: &diacraft_doc::Page, figures: &super::GroupFigures, steps: &mut u64, room: u64) -> std::collections::HashSet<u32> {
    let mut out = std::collections::HashSet::new();
    if page.shapes.iter().all(|s| s.children.is_empty()) {
        return out;
    }
    let mut stack: Vec<(&Shape, Option<own::PageTurn>)> = page.shapes.iter().map(|s| (&**s, Some(own::PageTurn::NONE))).collect();
    while let Some((shape, above)) = stack.pop() {
        *steps = steps.saturating_add(1);
        if *steps > room {
            break;
        }
        if shape.children.is_empty() {
            continue;
        }
        let turn = above.and_then(|turn| turn.then(&shape.sheet));
        stack.extend(shape.children.iter().map(|c| (&**c, turn)));
        if turn.is_none_or(own::PageTurn::is_upright) {
            continue;
        }
        let figure = figures.get(&(page.id, shape.id)).map(|f| &**f);
        if !face_of(shape, figure).is_some_and(|face| face.words) {
            continue;
        }
        let Some(words) = words_of(shape, figure) else { continue };
        let sheet = &words.sheet;
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
        let whole = [("TxtWidth", "Width", 1.0), ("TxtHeight", "Height", 1.0), ("TxtPinX", "Width", 0.5), ("TxtPinY", "Height", 0.5)]
            .into_iter()
            .all(|(name, axis, share)| number(name).is_none_or(|v| number(axis).is_some_and(|a| (v - a * share).abs() <= 1e-9)));
        if whole || super::geometry::face_text_area(sheet).is_some() {
            out.insert(shape.id);
        }
    }
    out
}

/// The connectors glued to `group` among `list` (`(group, connector)`, sorted: [`super::compare::PageDiff::glued_to_groups`]): the first [`super::MOST_GLUED_NAMED`] of
/// them, and how many there are.
pub(crate) fn glued_to(list: &[(u32, u32)], group: u32) -> (Vec<u32>, usize) {
    let (from, to) = (list.partition_point(|(g, _)| *g < group), list.partition_point(|(g, _)| *g <= group));
    let found = list.get(from..to).unwrap_or_default();
    (found.iter().take(super::MOST_GLUED_NAMED).map(|(_, connector)| *connector).collect(), found.len())
}

/// How near two numbers of the frame `(w, h)` and of the box `(x0, y0, x1, y1)` of its members are one, [`tolerance`] of the largest length either has.
fn near_in(a: f64, b: f64, (w, h): (f64, f64), (x0, y0, x1, y1): Box4) -> bool {
    (a - b).abs() <= tolerance(w.abs().max(h.abs()).max((x1 - x0).abs()).max((y1 - y0).abs()))
}

/// Whether a frame of the size `(w, h)` is the box `(x0, y0, x1, y1)` that its members take up in its own frame, whose origin is the box's lower-left corner, **wherever its local pin is**: the frame is
/// then where another program draws the group, and where its connectors end on it.
fn is_members_box(size: (f64, f64), b: Box4) -> bool {
    let (x0, y0, x1, y1) = b;
    near_in(x0, 0.0, size, b) && near_in(y0, 0.0, size, b) && near_in(x1, size.0, size, b) && near_in(y1, size.1, size, b)
}

/// Whether the frame cells of a group whose sheet is `sheet` are what the reader rebuilds from the box `(x0, y0, x1, y1)` its members take up in its own frame, whose
/// origin is the box's lower-left corner: the box of the members runs from the origin to the group's size `(w, h)`, and the pin is at its middle, **at [`tolerance`]**.
/// A group that is not the box is one whose frame a `draw:g` cannot keep.
pub(crate) fn frame_is_box(sheet: &diacraft_doc::Sheet, (w, h): (f64, f64), b: Box4) -> bool {
    // The pin at the box's middle, which the pin cells say: the local pin is half the size, and the frame's cells are the box's.
    let local = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
    let pin_at_the_middle =
        local("LocPinX").is_some_and(|v| near_in(v, w / 2.0, (w, h), b)) && local("LocPinY").is_some_and(|v| near_in(v, h / 2.0, (w, h), b));
    is_members_box((w, h), b) && pin_at_the_middle
}

/// Whether a new group's frame is what the reader rebuilds from the markup the group is written as (see the module's words): `Ok(true)` when it is the box of its
/// members, with its pin at the box's middle, **at [`tolerance`]**; `Ok(false)` when it is not, which is written as its members all the same and said in a note
/// And the reason in words when the group cannot be written at all. `inside` is what the members take up in the group's frame ([`spans_inside`]).
pub(crate) fn check_frame(group: &NewShape, inside: Span) -> Result<bool, WriteError> {
    // A picture that holds members is no group: its picture would be left out of a `draw:g`. It was refused by its frame, which is nothing like its members' box (and was
    // saved with its picture told as left out when the frame happened to be); a frame that is not the box is no refusal now, so it is refused here.
    if super::shapes::is_new_picture(&group.shape) {
        return Err(WriteError::Unsupported(WORDS_PICTURE_GROUP));
    }
    // A one-dimensional shape that holds members is no group either: its ends are what a line or a connector is, and a `draw:g` has none; the reader gives back a group
    // with a frame, whose moves and ends the session's shape does not follow, and a second save of it is refused.
    if group.shape.sheet.cell("BeginX").is_some() {
        return Err(WriteError::Unsupported(WORDS_LINE_GROUP));
    }
    let sheet = &*group.shape.sheet;
    let pose = own::pose_2d(sheet, &group.outer).ok_or(WriteError::Unsupported("a new group whose frame is not numbers"))?;
    // Its words are written in its face, on its frame: a frame of no size has no place for them.
    let (w, h) = pose.size;
    if holds_text(&group.shape) && !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return Err(WriteError::Unsupported(WORDS_GROUP_TEXT_NO_FACE));
    }
    match inside {
        Span::Box(b) => Ok(frame_is_box(sheet, pose.size, b)),
        Span::Unreadable => Err(WriteError::Unsupported("a new group with a member whose frame is not numbers")),
        Span::Empty => Err(WriteError::Unsupported("a new group with no members")),
    }
}

/// A number of a kept frame as its entry writes it: to a trillionth of an inch, with no negative zero. A number of a million inches or more, or one that is not finite, is as it is.
fn trillionth(v: f64) -> f64 {
    let rounded = (v * 1e12).round() / 1e12;
    let kept = if rounded.is_finite() && v.abs() < 1e6 { rounded } else { v };
    if kept == 0.0 { 0.0 } else { kept }
}

/// The name of the attribute of a group's entry in DiaCraft's document file that holds the box its members take up in its own frame: `x0 y0 x1 y1`, inches.
pub(crate) const ATTR_MEMBERS_BOX: &str = "box";

/// The name of the attribute of a group's entry that holds the frame the entry keeps: `Width Height LocPinX LocPinY`, inches.
pub(crate) const ATTR_FRAME: &str = "frame";

/// The name of the attribute of a group's entry that holds its turn and flips on the page (item 5): `a fx fy`, the page turn in radians as the shortest text
/// that reads back as it, then the page `FlipX` and `FlipY` as `0` or `1`. It rides beside `box` and `frame` and never as a cell of the entry's sheet: the reader needs the
/// page turn before it measures the members, and a group's `Angle`, `FlipX` and `FlipY` cells say its turn in the group round it, not on the page.
pub(crate) const ATTR_TURN: &str = "turn";

/// The attribute of a group's entry that says which standard glue id (0 top, 1 right, 2 bottom, 3 left) each of the group's first four connection rows is on (
/// item 5): four numbers, the id of row 0 first. Written for a group whose rows are the four side middles in another order than DiaCraft's basic shapes have them.
pub(crate) const ATTR_SIDES: &str = "sides";

/// The text of [`ATTR_SIDES`] for `sides`: the ids, each in decimal, separated by a space.
pub(crate) fn sides_text(sides: [u32; 4]) -> String {
    format!("{} {} {} {}", sides[0], sides[1], sides[2], sides[3])
}

/// The ids a [`ATTR_SIDES`] value says: four numbers below 4, each once (a permutation of the four sides); nothing else reads.
pub(crate) fn parse_sides(text: &str) -> Option<[u32; 4]> {
    let mut out = [0u32; 4];
    let mut seen = [false; 4];
    let mut words = text.split_ascii_whitespace();
    for slot in &mut out {
        let id: u32 = words.next()?.parse().ok()?;
        let taken = seen.get_mut(usize::try_from(id).ok()?)?;
        if std::mem::replace(taken, true) {
            return None;
        }
        *slot = id;
    }
    words.next().is_none().then_some(out)
}

/// The largest turn a `turn` attribute may hold, radians.
const MOST_TURN: f64 = 1e6;

/// How far a carried turn read again may be from the one the session holds and be it still (radians): a save of what was read writes the same turn.
const SAME_TURN: f64 = 1e-12;

/// The largest number a kept frame's attribute may hold, inches: a frame past it is no drawing's, and an entry that holds one keeps no frame.
const MOST_FRAME_NUMBER: f64 = 1e9;

/// How far a number of a kept frame read again may be from the one the session holds and still be it, as a part of its size and an inch: a billionth. The box of a group's
/// members read again is worked from the members' places, which the file holds within [`super::lengths::TOLERANCE`] of the session's; a few such roundings add up past that
/// figure but stay far below a billionth.
const SAME_FRAME_NUMBER: f64 = 1e-9;

/// **A group's frame that is not the box of its members, kept in DiaCraft's document file**. A `draw:g` has no frame, and the reader makes a group's frame the
/// box of its members, so a group whose frame is something else (its own geometry drawn wider than its members, as a face's disc round its two eyes; a margin; a pin set away
/// from the middle) read back as that box, and the figure it draws itself was drawn in the wrong frame. The group's entry keeps the frame: the box its members take up in its own frame,
/// which is also **the stamp the frame is read by** (the reader rebuilds that box from the members it finds, and keeps the frame only while the box is the same size: another program
/// that moved or resized a member made another group, and the box wins), and the group's size and local pin. Other programs read the group as its members, as before: the frame is
/// DiaCraft's alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KeptFrame {
    /// The box the members take up in the group's own frame, `(x0, y0, x1, y1)`.
    pub members: Box4,
    /// The group's `Width` and `Height`.
    pub size: (f64, f64),
    /// The group's `LocPinX` and `LocPinY`.
    pub pin: (f64, f64),
    /// The group's turn and flips on the page, when it is turned or flipped there.
    pub turn: Option<own::PageTurn>,
}

impl KeptFrame {
    /// The attributes of the group's entry that hold it ([`ATTR_MEMBERS_BOX`], [`ATTR_FRAME`], and [`ATTR_TURN`] for a turned or flipped group), each number as the shortest text that
    /// reads back as it.
    pub(crate) fn attrs(&self) -> Vec<(String, String)> {
        // **Each number to a trillionth of an inch** (ORG.GROUPS.ODG): the box is worked out again from the members a file gives back, whose places carry the last bits of their sums, so
        // `0.14` came back as `0.1400000000000003` and a save of what was read wrote the entry again, an edit of nothing. The reader holds the stamp to a billionth ([`SAME_FRAME_NUMBER`]).
        // The turn is not rounded: its text is the shortest that reads back as the number.
        let (x0, y0, x1, y1) = self.members;
        let ((w, h), (lx, ly)) = (self.size, self.pin);
        let [x0, y0, x1, y1, w, h, lx, ly] = [x0, y0, x1, y1, w, h, lx, ly].map(trillionth);
        let mut out = vec![(ATTR_MEMBERS_BOX.to_owned(), format!("{x0} {y0} {x1} {y1}")), (ATTR_FRAME.to_owned(), format!("{w} {h} {lx} {ly}"))];
        if let Some(turn) = self.turn {
            let (fx, fy) = turn.mirrors();
            let angle = own::wrap_turn(turn.angle);
            out.push((ATTR_TURN.to_owned(), format!("{angle} {} {}", u8::from(fx), u8::from(fy))));
        }
        out
    }

    /// The frame the attribute values say: four numbers each for the box and the frame, finite and within [`MOST_FRAME_NUMBER`], a box whose far corner is not before its near one and a size
    /// that is not below 0, and the turn when there is a `turn` ([`parse_turn`]). `None` for anything else (a file another program or a person changed), which keeps no frame.
    pub(crate) fn parse(members: &str, frame: &str, turn: Option<&str>) -> Option<KeptFrame> {
        let [x0, y0, x1, y1] = four_numbers(members)?;
        let [w, h, lx, ly] = four_numbers(frame)?;
        let turn = match turn {
            Some(text) => Some(parse_turn(text)?),
            None => None,
        };
        (x1 >= x0 && y1 >= y0 && w >= 0.0 && h >= 0.0).then_some(KeptFrame { members: (x0, y0, x1, y1), size: (w, h), pin: (lx, ly), turn })
    }

    /// Whether the box of the members the reader rebuilt, `(w, h)`, is the size of the one the frame was written beside, at [`tolerance`]: the stamp the frame is kept by.
    pub(crate) fn fits(&self, (w, h): (f64, f64)) -> bool {
        let (x0, y0, x1, y1) = self.members;
        let (mw, mh) = (x1 - x0, y1 - y0);
        let tol = tolerance(w.abs().max(h.abs()).max(mw.abs()).max(mh.abs()));
        (w - mw).abs() <= tol && (h - mh).abs() <= tol
    }
}

/// The three words of a `turn` attribute: a finite turn of at most [`MOST_TURN`] radians, then the two flips as exactly `0` or `1`, and nothing more.
fn parse_turn(text: &str) -> Option<own::PageTurn> {
    let mut words = text.split_ascii_whitespace();
    let angle: f64 = words.next()?.parse().ok().filter(|a: &f64| a.is_finite() && a.abs() <= MOST_TURN)?;
    let mut flip = || match words.next()? {
        "0" => Some(1.0),
        "1" => Some(-1.0),
        _ => None,
    };
    let flips = (flip()?, flip()?);
    words.next().is_none().then_some(own::PageTurn { angle: own::wrap_turn(angle), flips })
}

/// Four numbers separated by white space, each finite and within [`MOST_FRAME_NUMBER`], and nothing more.
fn four_numbers(text: &str) -> Option<[f64; 4]> {
    let mut out = [0.0; 4];
    let mut words = text.split_ascii_whitespace();
    for slot in &mut out {
        let v: f64 = words.next()?.parse().ok()?;
        if !v.is_finite() || v.abs() > MOST_FRAME_NUMBER {
            return None;
        }
        *slot = v;
    }
    words.next().is_none().then_some(out)
}

/// Whether two values of the attribute `key` of a group's entry say the same: the same text, or, for the two attributes of a kept frame, four numbers each that are the same within
/// [`SAME_FRAME_NUMBER`] (the box of the members of a group read again is a few roundings from the session's, and that is no change of the group), or, for a turn, the turn within
/// [`SAME_TURN`] radian and the same flips.
pub(crate) fn same_entry_value(key: &str, a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    if key == ATTR_TURN {
        return matches!((parse_turn(a), parse_turn(b)), (Some(p), Some(q)) if p.flips == q.flips && own::wrap_turn(p.angle - q.angle).abs() <= SAME_TURN);
    }
    if key != ATTR_MEMBERS_BOX && key != ATTR_FRAME {
        return false;
    }
    match (four_numbers(a), four_numbers(b)) {
        (Some(p), Some(q)) => p.iter().zip(q.iter()).all(|(x, y)| (x - y).abs() <= SAME_FRAME_NUMBER * (1.0 + x.abs().max(y.abs()))),
        _ => false,
    }
}

/// Whether two lists of attributes of a group's entry say the same: the same names in the same order, each value the same by [`same_entry_value`].
pub(crate) fn same_entry_attrs(a: &[(String, String)], b: &[(String, String)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|((ka, va), (kb, vb))| ka == kb && same_entry_value(ka, va, vb))
}

/// A group of a page whose frame is not the box of its members and that DiaCraft's document file (a flat drawing: its own style) keeps ([`frames_off_box`]).
pub(crate) struct FrameOff<'a> {
    /// The group.
    pub shape: &'a Shape,
    /// The frame its entry keeps.
    pub frame: KeptFrame,
}

/// **The groups of `page` whose frame is not the box of their members** (the test, [`frame_is_box`], at [`tolerance`]) **and that DiaCraft's document file keeps the frame of**
/// A two-dimensional group whose frame and whose members' frames are numbers. **A group that is turned or flipped on the page is kept whatever its frame is** (its turn is in
/// its entry). An upright, unflipped one is kept while its frame is not the box. **Since the owner's ruling Q36 (a), 2026-12-05, every such group keeps its frame**, whether a connector is glued to it
/// (its connection points read back on the kept frame, and another program ends the connector on the box of the members, as it does for a UML classifier's local pin at its bottom left corner)
/// and whatever its name: one whose name is not its own is keyed by its place (`nth`, `ext::docfile`). The box is the leaves' (a member group counts by its own members, carried by its own
/// place), as [`spans_inside`] finds it for new groups and the reader rebuilds it. One walk of the page, **a step for each shape, counted in `steps`**; none for a page whose top level holds no group.
/// **The walk stops once `steps` is past `room`** and finds nothing: the caller's charge of the steps then says it was over (CodeRabbit s3-05 #9).
pub(crate) fn frames_off_box<'a>(page: &'a diacraft_doc::Page, steps: &mut u64, room: u64) -> Vec<FrameOff<'a>> {
    if page.shapes.iter().all(|s| s.children.is_empty()) {
        return Vec::new();
    }
    // The page's shapes in pre-order, each with the place of its group (a member comes after its group) and its turn and flips on the page.
    let mut nodes: Vec<(&Shape, Option<usize>, Option<own::PageTurn>)> = Vec::new();
    let mut stack: Vec<(&Shape, Option<usize>)> = page.shapes.iter().rev().map(|s| (&**s, None)).collect();
    while let Some((shape, parent)) = stack.pop() {
        *steps = steps.saturating_add(1);
        if *steps > room {
            return Vec::new();
        }
        let at = nodes.len();
        let above = parent.map_or(Some(own::PageTurn::NONE), |p| nodes.get(p).and_then(|(_, _, turn)| *turn));
        nodes.push((shape, parent, above.and_then(|turn| turn.then(&shape.sheet))));
        stack.extend(shape.children.iter().rev().map(|c| (&**c, Some(at))));
    }
    // What the members of each group take up in its frame, to the leaves: last to first, so a group's members are done before it.
    let mut inside = vec![Span::Empty; nodes.len()];
    for (i, (shape, parent, _)) in nodes.iter().enumerate().rev() {
        let Some(parent) = *parent else { continue };
        let span = if shape.children.is_empty() {
            extent(shape).map_or(Span::Unreadable, Span::Box)
        } else {
            inside.get(i).copied().unwrap_or(Span::Empty).carried(own::local_to_parent(&shape.sheet))
        };
        if let Some(slot) = inside.get_mut(parent) {
            *slot = slot.join(span);
        }
    }
    let mut out = Vec::new();
    for (i, (shape, _, turn)) in nodes.iter().enumerate() {
        if shape.children.is_empty() || shape.sheet.cell("BeginX").is_some() {
            continue;
        }
        let Some(Span::Box(b)) = inside.get(i).copied() else { continue };
        let Some(turn) = *turn else { continue };
        let turned = !turn.is_upright();
        let Some(pose) = own::pose_2d(&shape.sheet, &Affine::IDENTITY) else { continue };
        if !turned && frame_is_box(&shape.sheet, pose.size, b) {
            continue;
        }
        let number = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
        let (Some(lx), Some(ly)) = (number("LocPinX"), number("LocPinY")) else { continue };
        let frame = KeptFrame { members: b, size: pose.size, pin: (lx, ly), turn: turned.then_some(turn) };
        // A frame the entry could not say, or the reader would not read back, is none to keep.
        let said = frame.attrs();
        let of = |key: &str| said.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str());
        if KeptFrame::parse(of(ATTR_MEMBERS_BOX).unwrap_or_default(), of(ATTR_FRAME).unwrap_or_default(), of(ATTR_TURN)).is_none() {
            continue;
        }
        out.push(FrameOff { shape, frame });
    }
    out
}

/// The frames of the groups of `page` that the file keeps, by the group's `ID` ([`frames_off_box`]): the save says nothing of such a frame, which is read back as the session has it.
pub(crate) fn kept_frames(page: &diacraft_doc::Page, steps: &mut u64) -> std::collections::HashMap<u32, KeptFrame> {
    frames_off_box(page, steps, u64::MAX).into_iter().map(|f| (f.shape.id, f.frame)).collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    #[test]
    fn a_kept_frames_numbers_are_written_to_a_trillionth_so_its_members_box_read_again_writes_the_same_text() {
        let frame = |members| super::KeptFrame { members, size: (1.625, 0.875), pin: (0.8125, 0.4375), turn: None };
        let saved = frame((0.0, 0.13999999999999996, 1.625, 0.7350000000000001)).attrs();
        let read_again = frame((4.440892098500626e-16, 0.1400000000000003, 1.6250000000000004, 0.7350000000000003)).attrs();
        assert_eq!(saved, read_again);
        assert_eq!(saved[0].1, "0 0.14 1.625 0.735");
        assert_eq!(frame((-0.0, -1e-15, 2.0, 3.0)).attrs()[0].1, "0 0 2 3", "no negative zero");
        assert!(super::trillionth(f64::NAN).is_nan());
    }

    use diacraft_doc::{Cell, CellExtra, CellName, RawAttrs, Sheet, Value};

    use super::*;

    /// **The walk of a page's shapes for the groups whose frame is not the box of their members stops at the room it is given** (CodeRabbit s3-05 #9): it does not grow past it.
    #[test]
    fn the_walk_for_the_frames_off_their_box_stops_at_its_room() {
        let mut group = diacraft_doc::Shape::new(1);
        group.kind = diacraft_doc::ShapeType::Group;
        group.children = (2..102).map(|id| Arc::new(diacraft_doc::Shape::new(id))).collect();
        let mut page = diacraft_doc::Page::new(0, "Page");
        page.shapes.push(Arc::new(group));
        let mut steps = 0;
        let found = frames_off_box(&page, &mut steps, 10);
        assert!(found.is_empty() && steps == 11, "{} found, {steps} steps for a room of 10", found.len());
        // With room, every shape is walked once.
        let mut steps = 0;
        let _ = frames_off_box(&page, &mut steps, u64::MAX);
        assert_eq!(steps, 101);
    }

    fn number(v: f64) -> Cell {
        Cell::constant(Value::from_number(v).unwrap_or_else(|| Value::from_text("0")))
    }

    fn delta(cells: Vec<(&str, Cell)>, removed: &[&str]) -> own::Tier2Delta {
        let mut d = own::Tier2Delta::default();
        for (name, cell) in cells {
            d.cells.insert(CellName::new(name), cell);
        }
        d.removed_cells = removed.iter().map(|n| (*n).to_owned()).collect();
        d
    }

    fn frame() -> Sheet {
        let mut sheet = Sheet::default();
        for name in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"] {
            sheet.cells.insert(CellName::new(name), number(1.0));
        }
        sheet
    }

    /// A group's `Width` or `Height` that goes from a number back to the master's formula is a resize, which the members' box says. Nothing else is.
    #[test]
    fn a_width_or_height_gone_back_to_the_masters_formula_is_a_resize_and_no_other_frame_cell_is() {
        use diacraft_doc::FormulaSlot;
        let base = frame();
        let inherited = |v: f64| {
            let mut cell = number(v);
            cell.formula = FormulaSlot::Inherit;
            cell
        };
        assert!(!frame_cell_edited(&base, &delta(vec![("Width", inherited(2.0)), ("Height", inherited(3.0))], &[]), false));
        for name in ["PinX", "PinY", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"] {
            assert!(frame_cell_edited(&base, &delta(vec![(name, inherited(0.0))], &[]), false), "{name}");
        }
        let mut bad = inherited(2.0);
        bad.error = Some(Arc::from("#REF!"));
        assert!(frame_cell_edited(&base, &delta(vec![("Width", bad)], &[]), false), "an error");
        let mut bad = inherited(2.0);
        bad.raw = RawAttrs::from_pairs([("X", "1")]);
        assert!(frame_cell_edited(&base, &delta(vec![("Width", bad)], &[]), false), "an attribute");
        let mut bad = inherited(2.0);
        bad.value = Some(Value::from_text("wide"));
        assert!(frame_cell_edited(&base, &delta(vec![("Width", bad)], &[]), false), "no number");
        assert!(frame_cell_edited(&Sheet::default(), &delta(vec![("Width", inherited(2.0))], &[]), false), "a cell the file's group does not have");
        assert!(frame_cell_edited(&base, &delta(vec![], &["Width"]), false), "taken out");
    }

    /// A turn cell the model gained at 0 is no edit of the group's frame, and every other change of a pose cell is.
    #[test]
    fn a_turn_cell_gained_at_zero_is_no_frame_edit_and_any_other_change_of_a_frame_cell_is() {
        let base = frame();
        // Gained at 0, a constant and nothing else: the turn the file's group has.
        for turn in ["Angle", "FlipX", "FlipY"] {
            assert!(!frame_cell_edited(&base, &delta(vec![(turn, number(0.0))], &[]), false), "{turn} at 0");
        }
        assert!(!frame_cell_edited(&base, &delta(vec![("Angle", number(0.0)), ("FlipX", number(0.0)), ("FlipY", number(0.0))], &[]), false));
        // A cell that is no pose cell, or no change at all.
        assert!(!frame_cell_edited(&base, &delta(vec![("Comment", Cell::constant(Value::from_text("hi")))], &[]), false));
        assert!(!frame_cell_edited(&base, &own::Tier2Delta::default(), false));
        // A turn that is not 0, a value that is no number, a cell with a formula, an error, an attribute or content of its own.
        assert!(!frame_cell_edited(&base, &delta(vec![("Angle", number(0.5))], &[]), false), "a turn is written");
        assert!(frame_cell_edited(&base, &delta(vec![("FlipX", number(1.0))], &[]), false), "a flip");
        assert!(frame_cell_edited(&base, &delta(vec![("Angle", Cell::constant(Value::from_text("none")))], &[]), false), "no number");
        let mut with = number(0.0);
        with.formula = diacraft_doc::FormulaSlot::NoFormula;
        assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false), "a formula slot");
        let mut with = number(0.0);
        with.error = Some(Arc::from("#REF!"));
        assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false), "an error");
        let mut with = number(0.0);
        with.raw = RawAttrs::from_pairs([("X", "1")]);
        assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false), "an attribute");
        let mut with = number(0.0);
        with.extra = Some(Arc::new(CellExtra { text: Some(Arc::from("t")), ..CellExtra::default() }));
        assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false), "content");
        // A cell the file's group has too is not gained: a change of it is an edit (a formula, or a pin set as a number).
        let mut had = frame();
        had.cells.insert(CellName::new("Angle"), number(0.0));
        assert!(frame_cell_edited(&had, &delta(vec![("Angle", number(0.0))], &[]), false), "present in both");
        // The other pose cells at 0 are not turn cells, and a cell taken out is an edit whatever it is.
        for name in ["PinX", "LocPinX", "Width", "BeginX", "BeginY", "EndX", "EndY"] {
            assert!(frame_cell_edited(&base, &delta(vec![(name, number(0.0))], &[]), false), "{name} at 0");
        }
        for name in ["LocPinX", "Angle", "FlipY"] {
            assert!(frame_cell_edited(&base, &delta(Vec::new(), &[name]), false), "{name} taken out");
        }
        assert!(!frame_cell_edited(&base, &delta(Vec::new(), &["Comment"]), false), "a cell of no frame taken out");
        // One cell that is an edit among the cells gained at 0 makes the change one.
        assert!(frame_cell_edited(&base, &delta(vec![("Angle", number(0.0)), ("PinX", number(0.0))], &[]), false));
    }

    /// The span of both: nothing is the other, a member that is not numbers makes the whole so, and two boxes are the box of both (each edge the nearer of the two).
    #[test]
    fn two_spans_join_into_the_box_of_both_and_a_member_that_is_not_numbers_spoils_the_whole() {
        let a = Span::Box((1.0, 2.0, 5.0, 6.0));
        let b = Span::Box((0.0, 3.0, 4.0, 9.0));
        assert_eq!(a.join(b), Span::Box((0.0, 2.0, 5.0, 9.0)));
        assert_eq!(b.join(a), Span::Box((0.0, 2.0, 5.0, 9.0)));
        assert_eq!(Span::Empty.join(a), a);
        assert_eq!(a.join(Span::Empty), a);
        assert_eq!(Span::Empty.join(Span::Empty), Span::Empty);
        assert_eq!(Span::Unreadable.join(a), Span::Unreadable);
        assert_eq!(a.join(Span::Unreadable), Span::Unreadable);
        assert_eq!(Span::Unreadable.join(Span::Empty), Span::Unreadable);
        assert_eq!(Span::Empty.join(Span::Unreadable), Span::Unreadable);
    }

    /// A span carried into a parent's frame: nothing stays nothing, a member that is not numbers stays so and so does a box with no map, and a box by a map is the box of
    /// its four corners (a shift moves it, a quarter turn about the origin swaps its sides).
    #[test]
    fn a_span_carried_into_the_parents_frame_is_the_box_of_its_corners_by_the_map() {
        let b = Span::Box((1.0, 2.0, 5.0, 6.0));
        let shift = Affine { e: 10.0, f: 20.0, ..Affine::IDENTITY };
        assert_eq!(Span::Empty.carried(Some(shift)), Span::Empty);
        assert_eq!(Span::Empty.carried(None), Span::Empty);
        assert_eq!(Span::Unreadable.carried(Some(shift)), Span::Unreadable);
        assert_eq!(Span::Unreadable.carried(None), Span::Unreadable);
        assert_eq!(b.carried(None), Span::Unreadable, "a map that is not numbers");
        assert_eq!(b.carried(Some(shift)), Span::Box((11.0, 22.0, 15.0, 26.0)));
        assert_eq!(b.carried(Some(Affine::IDENTITY)), b);
        let quarter = Affine { a: 0.0, b: 1.0, c: -1.0, d: 0.0, e: 0.0, f: 0.0 };
        assert_eq!(b.carried(Some(quarter)), Span::Box((-6.0, 1.0, -2.0, 5.0)), "x' = -y and y' = x");
    }

    fn a_group(local_pin: f64) -> NewShape {
        let mut shape = Shape::new(7);
        shape.kind = diacraft_doc::ShapeType::Group;
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, v) in [("PinX", 1.0), ("PinY", 1.0), ("Width", 2.0), ("Height", 2.0), ("LocPinX", local_pin), ("LocPinY", local_pin)] {
            sheet.cells.insert(CellName::new(name), number(v));
        }
        NewShape {
            shape: Arc::new(shape),
            after: crate::write::compare::Anchor::First,
            parent: None,
            in_group: None,
            outer: Affine::IDENTITY,
            outer_turn: crate::write::own::PageTurn::NONE,
            at: diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(0), 0),
        }
    }

    /// What `check_frame` says of a group by what its members take up: the words when there is nothing, or a member is not numbers (the pass that finds the span never
    /// gives a group with members an empty one, so those are the words of a bug that is said and not a crash), `Ok(true)` for the box with the pin at its middle, and `Ok(false)` for
    /// a frame that is not the box and for a pin elsewhere.
    #[test]
    fn check_frame_says_words_for_no_span_and_a_member_that_is_not_numbers_and_tells_the_box_from_what_is_not() {
        let refused = |g: &NewShape, span: Span| match check_frame(g, span) {
            Err(WriteError::Unsupported(words)) => words,
            other => panic!("not refused: {other:?}"),
        };
        let g = a_group(1.0);
        assert_eq!(refused(&g, Span::Empty), "a new group with no members");
        assert_eq!(refused(&g, Span::Unreadable), "a new group with a member whose frame is not numbers");
        assert!(matches!(check_frame(&g, Span::Box((0.0, 0.0, 2.0, 2.0))), Ok(true)), "the box, the pin at the middle");
        assert!(matches!(check_frame(&g, Span::Box((0.0, 0.0, 2.0, 2.5))), Ok(false)), "a frame that is not the box");
        assert!(matches!(check_frame(&a_group(0.5), Span::Box((0.0, 0.0, 2.0, 2.0))), Ok(false)), "a pin that is not at the middle");
    }
}
