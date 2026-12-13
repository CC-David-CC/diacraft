//! What the model changed since it was read, without a byte of the file: the model as it is against the model as the file reads (the
//! baseline), page by page and shape by shape (the design's "Source trees and baseline").
//!
//! **The two models are matched by the element each shape came from, not by `ID`.** The index the caller holds maps a shape of the model as it
//! is to the ordinal of its element in the file (`ShapeIndex`), and reading the file again maps the baseline's shapes to the same ordinals; so a
//! second save, whose model keeps the `ID`s of the first while the file's elements were renumbered by a delete, matches each shape to the shape
//! of the file it is. A shape of the model that the index does not know is a new shape, which a later task writes (a refusal here); a shape of
//! the baseline that no shape of the model matches is deleted.
//!
//! **What is compared**, for each pair: everything but the pose cells ([`own::rest_same`]), and a difference is a change the writer does not
//! yet write and refuses, by the words of its family; then the pose, worked out on the page through every group around the shape (a group moved
//! moves its members); then, for a connector, its route (`Geometry` section 0). The page's own fields, the page's connections and the
//! document's other parts must be the same too. A shape that no cell of its own or of a group around it changed costs one comparison and no
//! arithmetic.
//!
//! **Order.** The shapes of a level (a page, or a group) are compared in the order of the model, which is drawing order: the same shapes in
//! another order is a reorder, found by comparing the two lists restricted to the shapes they share.

use std::collections::{HashMap, HashSet};

use diacraft_doc::cells_of;
use diacraft_doc::{Connect, Document, Page, Shape, ShapeList, ShapeType, Sheet};
use diacraft_sort::SharedSort as _;

use super::own::{self, Frame, PageTurn, Pose};
use super::route::{self, Route};
use super::stylemap::{CellVal, PAGE_CELLS, PageEdit, StyleEdit};
use super::{WriteError, WriteWork};
use crate::index::{PageShapes, PageSource, ShapeIndex};
use crate::limits::Limits;
use crate::read::Affine;
use crate::read::units::LenUnit;

/// What changed of a shape's frame.
#[derive(Clone, Debug)]
pub(crate) enum FrameChange {
    None,
    /// The frame moved by this much (inches, y up), the same size and turn.
    Translate {
        dx: f64,
        dy: f64,
    },
    /// The size, the turn or the flips changed: the pose now, and the turn the file's `rotate` holds (the model's, and minus it beside one mirror of the geometry).
    Reshape {
        pose: Pose,
        angle: f64,
    },
    /// The ends of a segment, on the page, inches, y up.
    Ends([(f64, f64); 2]),
}

/// What a save says of the flips of a 2-D shape of the file whose frame it writes again (the bullet on flips): for a shape whose flips on the page
/// changed, and for one turned or resized while flipped.
#[derive(Clone, Debug)]
pub(crate) struct Flip {
    /// The shape's flips on the page now, and those the file had (`FlipX`, `FlipY`; for a member of a group, the product of its own and those round it).
    pub now: (bool, bool),
    pub was: (bool, bool),
    /// The shape's turn on the page now, radians, its flips undone.
    pub turn: f64,
    /// The turn it had in the file (radians, its flips undone), and the size of its frame there (inches).
    pub was_turn: f64,
    pub was_size: (f64, f64),
    /// What the shape of the file kept as children: the solids of a 3-D scene, which its turn is fitted to (`write::scene_turn`).
    pub scene_children: diacraft_doc::Passthrough,
    /// The frame round the shape: what a read of the file gives is in its axes.
    pub outer: PageTurn,
    /// The turn of the shape's text (`TxtAngle`, degrees), `None` when it is no number.
    pub text_turn: Option<f64>,
    /// The glue points of the model for the frame it has now, every one written again: for a shape written as a custom shape in place of its plain element.
    pub points: Option<PointsEdit>,
    /// The change of the frame of the shape without its flips: what is written of an element that says none of its own (the bullet on flips, item 6).
    pub bare: FrameChange,
}

impl Flip {
    /// Whether the flips on the page are other than the file's.
    pub(crate) fn changed(&self) -> bool {
        self.now != self.was
    }

    /// Which of the two flips on the page, x and y, are other than the file's.
    pub(crate) fn toggled(&self) -> (bool, bool) {
        (self.now.0 != self.was.0, self.now.1 != self.was.1)
    }

    /// Whether the shape is turned now or was turned in the file: a callout or a 3-D scene of the file that is turned has its turn in DiaCraft's data (the bullet on objects written again,
    /// items 5 and 6), and its frame is written upright.
    pub(crate) fn turned(&self) -> bool {
        [self.turn, self.was_turn].iter().any(|t| super::own::wrap_turn(*t).abs() > 1e-9)
    }
}

/// An end of a connector of the file glued to one of the four standard points of a shape whose flips changed, or of a group whose side ids changed: its glue id is written again (the ids
/// beside exactly one flip, and the ids of a group's sides).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Renumber {
    /// The ordinal of the connector's element, and which end.
    pub ord: u32,
    pub start: bool,
    /// The ordinal of the element it is glued to, and the row of the point.
    pub target: u32,
    pub row: u32,
    /// The id the end is named by now, when the group it is glued to is numbered by the sides its rows are on and the file numbered it another way (or the other way round): written as it is.
    /// `None` for an end whose id follows from the flips of its shape.
    pub id: Option<u32>,
}

/// A change of a shape that remains.
#[derive(Debug)]
pub(crate) struct ShapeDiff {
    pub ord: u32,
    /// The `ID` the shape has in the model as it is.
    pub id: u32,
    /// The shape is a segment (the baseline has its ends).
    pub one_d: bool,
    /// The shape is a connector (the baseline has its route cells).
    pub connector: bool,
    pub group: bool,
    pub frame: FrameChange,
    pub route: Option<Route>,
    /// The corners of the route the file holds, when `route` is a route the save does not write (a hop: `Route::Unreadable`): the index the save gives keeps them, so
    /// that the next save compares the model's route with the file's.
    pub file_route: Option<Vec<(f64, f64)>>,
    /// The style cells that changed, when the shape was restyled.
    pub style: Option<StyleEdit>,
    /// The paragraphs that changed, when the shape's text was edited.
    pub text: Option<super::text::TextEdit>,
    /// The outline, when it was edited: the sheet it is written from, and the modifiers a handle changed.
    pub geo: Option<own::GeoEdit>,
    /// The title and the description, when one changed: the elements `svg:title` and `svg:desc` to write.
    pub alt: Option<super::alt::AltEdit>,
    /// What DiaCraft's extension carries of the shape and what this change does to it: present for every changed shape, since a change of the pose,
    /// the text or the names is also a change of the tier 2 that holds the old one.
    pub tier2: Option<own::Tier2Edit>,
    /// A shape of the file the model turned, to whose glue points connectors of the model are glued: which kinds of point ([`TurnedGlue`]). `None` for a
    /// shape whose turn is the file's, or that nothing is glued to.
    pub turned_glue: Option<TurnedGlue>,
    /// The `draw:layer` to write on the shape of the file: the layer the save declares that the model put the shape on. `None` keeps the
    /// layer the file named, its list riding in DiaCraft's data.
    pub layer: Option<String>,
    /// The shape's own sheet in the model, and the map of the groups around it to the page: a segment the file holds as a polyline or a path is written from them.
    pub sheet: std::sync::Arc<diacraft_doc::Sheet>,
    pub outer: Affine,
    /// The connection points the model now has, when they are other than the file's: the glue points the save writes into the shape's element so that another program has a point to
    /// attach a connector to (CPDOUBLE.ODG).
    pub glue_rows: Option<PointsEdit>,
    /// What the save says of the shape's flips ([`Flip`]): `None` for a shape whose frame is not written again.
    pub flip: Option<Flip>,
    /// What the save does to the shape's ODF extrusion: its bevel and 3-D turn changed.
    pub extrusion: Option<super::extrude::ExtrusionEdit>,
    /// The cells the shape shows an extrusion by, and showed when the file was read or saved: its own sheet, or what its theme, master or style sheet give it ([`super::WriteOptions::shown_effects`]).
    pub shown: std::sync::Arc<Sheet>,
    pub shown_before: std::sync::Arc<Sheet>,
    /// The shape takes some of the extrusion it shows from its theme, master or style sheet, now: its data then holds a record of it.
    pub inherited: bool,
}

/// What the model did to the connection points of a shape of the file (CPDOUBLE.ODG): the rows as glue points, as the model has them now, and as the file has them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PointsEdit {
    pub now: Vec<super::geometry::GluePoint>,
    pub was: Vec<super::geometry::GluePoint>,
    /// The shape's size, turn and mirrors in the model, with the box of a plain frame: where its glue point elements are written, in the page's axes for a shape that is turned or mirrored,
    /// as LibreOffice places them ([`super::geometry::GlueFrame`]). The box is the one of a custom shape or a rectangle; the writer of the elements judges the shape's own.
    /// `None` for a shape whose width or height is no length above 0: no element is written for it.
    pub frame: Option<super::geometry::GlueFrame>,
    /// **The shape is turned or flipped other than the file has it**: a `draw:glue-point` element of the file is in the page's axes, so it is the row it made only in the turn and
    /// the flips the shape was read with, and a turn made since leaves it where it was, to be read back as another place than the row's. No element is then kept: each row past the geometry's
    /// own points is written its own, for the shape's frame as it is.
    pub moved: bool,
}

/// The glue points to write for a shape of the file whose connection rows the model changed: `None` for a shape whose rows are the file's (the same number of rows, each with the same
/// `X`, `Y`, `DirX` and `DirY`), or whose rows cannot be written as glue points ([`super::geometry::glue_points_of`]). The rows are compared as cells, not as shares of the frame: a resize
/// changes the shares of rows that are lengths and is no change of the rows.
fn points_edit(
    (file, file_turn): (&diacraft_doc::Shape, PageTurn),
    (model, model_turn): (&diacraft_doc::Shape, PageTurn),
    steps: &mut u64,
) -> Option<PointsEdit> {
    let rows = |shape: &diacraft_doc::Shape| shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection").map(|s| s.rows.clone());
    let (was_rows, now_rows) = (rows(file), rows(model));
    let (was_rows, now_rows) = (was_rows.unwrap_or_default(), now_rows?);
    *steps = steps.saturating_add(was_rows.len().max(now_rows.len()) as u64);
    let number = |row: &diacraft_doc::Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()?.number());
    let same = was_rows.len() == now_rows.len()
        && was_rows.iter().zip(&now_rows).all(|(a, b)| {
            a.ix == b.ix
                && ["X", "Y", "DirX", "DirY"].iter().all(|name| match (number(a, name), number(b, name)) {
                    (Some(p), Some(q)) => (p - q).abs() <= 1e-12 * (1.0 + p.abs().max(q.abs())),
                    (None, None) => true,
                    _ => false,
                })
        });
    // A line has a length and no height: LibreOffice measures a `draw:glue-point` of a `draw:line` in the box of its two ends on the page.
    let frame_of = |sheet: &diacraft_doc::Sheet, turn: super::own::PageTurn| {
        if sheet.cell("BeginX").is_some() {
            super::geometry::GlueFrame::of_line(sheet, turn)
        } else {
            super::geometry::GlueFrame::on_page(sheet, turn, crate::read::Boxed::Frame)
        }
    };
    let frame = frame_of(&model.sheet, model_turn);
    // A turn or a flip the session made since the file was read: the elements the file holds are in the old page axes (the cells the reader gave the shape are the file's).
    let was_frame = frame_of(&file.sheet, file_turn);
    let moved = match (&frame, &was_frame) {
        (Some(now), Some(was)) => {
            let turned = now.place.angle - was.place.angle;
            now.place.flip != was.place.flip || turned.sin().abs() > 1e-9 || turned.cos() < 0.0
        }
        _ => false,
    };
    // A shape with no element of the file's has none to write again for a turn. The rows of a line DiaCraft's data carries hold no element, but the line itself does.
    let held = was_rows.iter().any(|r| r.ext.get().and_then(|e| e.odf.held.as_ref()).is_some_and(|h| h.group == diacraft_doc::HeldGroup::Glue))
        || (model.sheet.cell("BeginX").is_some() && holds_glue_element(file));
    if same && !(moved && held) {
        return None;
    }
    let now = super::geometry::glue_points_of(&model.sheet)?;
    let was = super::geometry::glue_points_of(&file.sheet).unwrap_or_default();
    Some(PointsEdit { now, was, frame, moved: moved && held })
}

/// Whether the element the shape was read from holds a `draw:glue-point` child.
fn holds_glue_element(shape: &diacraft_doc::Shape) -> bool {
    shape.ext.get().is_some_and(|data| {
        data.odf.kept.kept.iter().any(|placed| {
            matches!(&placed.node, diacraft_doc::RawNode::Element(e) if e.name.rsplit_once(':').map_or(&*e.name, |(_, local)| local) == "glue-point")
        })
    })
}

/// **Whether the `Connection` rows of a shape of the file ride in DiaCraft's data for its pose**: its turn or flips on the page are not the file's, or it is a polygon, a
/// polyline or a path turned on the page and resized, and a read of the markup the save writes would give other rows than the model's:
///
/// * a polygon's, a polyline's or a path's rows: its standard rows are on the box its outline takes up on the page, which does not turn with the shape, and on its frame
///   once it is written as a custom shape for a flip; its `draw:glue-point` elements are not written again;
/// * the rows of the `draw:glue-point` elements of a shape of any other kind but a custom shape, a rectangle, an ellipse and a circle (a text frame, a picture): the elements stay where the file
///   had them, in the page's axes of the pose it had;
/// * those of a custom shape, a rectangle, an ellipse or a circle, whose elements are written again for the pose ([`super::glue`]), when the rows leave a gap, so that no element is written
///   ([`super::geometry::glue_points_of`]), or when a row's way out is no direction along the page's axes, which is written `auto` and reads as none (the ways out).
fn connection_rows_ride(pair: &Pair<'_>, steps: &mut u64) -> bool {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if live_connection(&d.sheet).is_none() {
        return false;
    }
    let Ok(read) = super::shapes::AsRead::of(b) else { return false };
    let frame = |sheet: &diacraft_doc::Sheet, turn: Option<PageTurn>| {
        super::geometry::GlueFrame::on_page(sheet, turn.unwrap_or(PageTurn::NONE), crate::read::Boxed::Frame)
    };
    let (Some(was), Some(now)) = (frame(&b.sheet, pair.base.own_turn), frame(&d.sheet, pair.doc.own_turn)) else { return false };
    let was = PoseWas { angle: was.place.angle, flip: was.place.flip, size: was.size };
    rows_ride(&d.sheet, &read.element, was, &now, steps)
}

/// The `Connection` section of a sheet that has a row that is not deleted.
fn live_connection(sheet: &diacraft_doc::Sheet) -> Option<&diacraft_doc::Section> {
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Connection")?;
    section.rows.iter().any(|r| !r.del).then_some(&**section)
}

/// How a shape stood when its file was read: its turn and flips on the page and its size. What [`rows_ride`] judges the pose it has now against.
#[derive(Clone, Copy, Debug)]
pub(super) struct PoseWas {
    pub angle: f64,
    pub flip: (bool, bool),
    pub size: (f64, f64),
}

/// [`connection_rows_ride`]'s judgement, **the one both writers use** (the model writer has no shape of a file to compare with, and takes the pose from what the shape was read
/// with): `sheet` is the shape's now, `element` the local name of the element it was read from, `was` its pose then and `now` its frame on the page.
pub(super) fn rows_ride(sheet: &diacraft_doc::Sheet, element: &str, was: PoseWas, now: &super::geometry::GlueFrame, steps: &mut u64) -> bool {
    let Some(section) = live_connection(sheet) else { return false };
    *steps = steps.saturating_add(section.rows.len() as u64);
    let outline = is_outline(element);
    let turned = now.place.angle - was.angle;
    let posed = now.place.flip != was.flip || turned.sin().abs() > 1e-9 || turned.cos() < 0.0;
    // A resize of an outline that is turned on the page: the box its outline takes up there is not its old box stretched.
    let other = |p: f64, q: f64| (p - q).abs() > 1e-9 * (1.0 + p.abs().max(q.abs()));
    let resized = outline && now.place.angle.sin().abs() > 1e-9 && (other(now.size.0, was.size.0) || other(now.size.1, was.size.1));
    if !posed && !resized {
        return false;
    }
    if outline {
        return true;
    }
    let held = |row: &diacraft_doc::Row| row.ext.get().and_then(|e| e.odf.held.as_ref()).is_some_and(|h| h.group == diacraft_doc::HeldGroup::Glue);
    if !section.rows.iter().any(|row| held(row)) {
        return false;
    }
    if !matches!(element, "custom-shape" | "rect" | "ellipse" | "circle") {
        return true;
    }
    let Some(points) = super::geometry::glue_points_of(sheet) else { return true };
    section.rows.iter().zip(&points).any(|(row, point)| {
        held(row)
            && point.way.is_some_and(|way| {
                let (x, y) = now.place.page_direction(way);
                x != 0.0 && y != 0.0
            })
    })
}

/// The glue points of a turned shape of the file that connectors are glued to: LibreOffice places a `draw:glue-point` in the page's axes, from the box the shape
/// takes up on the page (`read::connectors::Place`), and the standard points of a polygon, a polyline or a path on the box of its outline, so a turn the file does not
/// say moves them elsewhere than the model's rows, which turn with the shape. The save refuses such a turn in words (`plan::apply_shape`). The writer has the inverse of that placement now
/// ([`super::geometry::GlueFrame`]) and writes the elements of the rows it adds at the shape's turn; but a turn made in the session leaves the elements the file held where
/// the file had them, in the page's axes of the turn it had, so the refusal stays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TurnedGlue {
    /// A connector is glued to a row a `draw:glue-point` of the file made (a row with a held glue point).
    pub elements: bool,
    /// A connector is glued to one of the four standard rows.
    pub standard: bool,
    /// A connector is glued to a standard row of a polygon, a polyline or a path that the file turned off the page's axes: the row is on the box the turned outline took
    /// up on the page, not on the shape's frame, where LibreOffice puts the standard points of the custom shape a flip writes it as.
    pub outline_turned: bool,
}

/// Whether an element is one whose standard glue points LibreOffice puts on the box its outline takes up on the page.
pub(super) fn is_outline(element: &str) -> bool {
    matches!(element, "polygon" | "polyline" | "path")
}

/// Whether a turn (radians) is none of the page's quarter turns, so that the box a shape takes up on the page is not its frame.
pub(super) fn off_the_quarter_turns(angle: f64) -> bool {
    let quarters = angle / std::f64::consts::FRAC_PI_2;
    (quarters - quarters.round()).abs() > 1e-9
}

/// Whether the turn and the flips `now` put a shape on the page otherwise than those `was` did (radians, `FlipX`, `FlipY`): two flips are a half turn, so they are compared as one map.
pub(super) fn turn_or_flips_changed(was: (f64, (bool, bool)), now: (f64, (bool, bool))) -> bool {
    let one = |(angle, (x, y)): (f64, (bool, bool))| (if x { angle + std::f64::consts::PI } else { angle }, x != y);
    let ((was, was_mirrored), (now, now_mirrored)) = (one(was), one(now));
    was_mirrored != now_mirrored || (now - was).sin().abs() > 1e-9 || (now - was).cos() < 0.0
}

/// How a save names a standard point of a polygon, a polyline or a path, once the shape's turn or flips are not those its file had.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NamedPoint {
    /// On the outline's own element: LibreOffice puts the point on the box the turned outline takes up on the page.
    Outline,
    /// A standard point of the custom shape a flip writes: LibreOffice puts it at a side middle of the frame, where the row is not when the file turned the outline off the quarter turns.
    FrameSide { turned_outline: bool },
    /// A glue point of the custom shape's own: LibreOffice puts it where the row is while that is inside the box the turned frame takes up on the page, and moves it to that box otherwise
    /// (measured with LibreOffice 26.8.3.1: 24 connector ends, each within 0.002 cm of this).
    Listed { inside: bool },
}

/// **Whether LibreOffice would end a connector elsewhere than the session does** at a standard point of a polygon, a polyline or a path whose turn or flips changed: the one rule of both writers,
/// which refuse the save in the turned-glue words when it would.
pub(super) fn standard_point_moves(point: NamedPoint) -> bool {
    match point {
        NamedPoint::Outline => true,
        NamedPoint::FrameSide { turned_outline } => turned_outline,
        NamedPoint::Listed { inside } => !inside,
    }
}

/// The words of the refusal of such a turn.
pub(crate) const WORDS_TURNED_GLUE: &str = "a turn of a shape of the file whose connectors are glued to a glue point that LibreOffice places on the box the shape takes up on the page (a glue point the file gives as a draw:glue-point, or a standard one of a polygon, a polyline or a path): it would put the point elsewhere once the shape is turned";

/// What an end of a connector is glued to: the shape's `ID` in the model as it is, and the part of it, **as `ToPart` says it** (3 for the whole shape, 100 and the row for a connection
/// point).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlueTo {
    pub target: u32,
    pub part: u32,
    /// The element the shape is: the ordinal of its element in the file, or, for a shape the model made, its `ID`.
    pub at: Joined,
}

/// One end of a connector of the file that the model glues otherwise than the file does: glued to another shape or point, glued anew, or taken off its shape. The
/// glue of a connector the model made is not one: it is written with the connector ([`PageDiff::new_connects`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlueEdit {
    /// The ordinal of the connector's element.
    pub ord: u32,
    /// The begin of the connector (`true`) or its end.
    pub start: bool,
    /// What the end is glued to now: `None` for a free end.
    pub to: Option<GlueTo>,
}

/// A level whose shapes are in another order than they were: the parent's ordinal (0 for the page) and the shapes' ordinals, those the model
/// still has, in the order the baseline had them and in the order the model has.
#[derive(Debug)]
pub(crate) struct Level {
    pub parent: u32,
    pub was: Vec<u32>,
    pub now: Vec<u32>,
}

/// What one page changed.
#[derive(Debug)]
pub(crate) struct PageDiff {
    /// The page's place in the model.
    pub page_at: usize,
    /// The place of the page's entry in the index the caller holds, and so in the file as it was read; `None` for a page the model added, whose
    /// element the save makes: its `source` is then a place after those of the file's pages, which no scan holds.
    pub held_at: Option<usize>,
    pub source: PageSource,
    /// The page's height in inches (the flip) and the unit of its width.
    pub height: f64,
    /// The page's width in inches.
    pub width: f64,
    /// The height the page had in the file, which differs from `height` when the page was resized: a shape that keeps its `PinY` then keeps its
    /// distance from the bottom, and its `svg:y` is written anew.
    pub height_was: f64,
    pub unit: LenUnit,
    /// The page's size, margins or orientation edited: what is written into its layout.
    pub size: Option<PageEdit>,
    /// How many shape elements the page holds in the file.
    pub elements: u32,
    pub shapes: Vec<ShapeDiff>,
    /// The ordinals of the baseline's modelled shapes that the model no longer has, in order.
    pub deleted: Vec<u32>,
    pub levels: Vec<Level>,
    /// The ends of connectors of the file whose glue the model changed, sorted by connector and end: an end taken off its shape, glued to another one or glued anew.
    pub glue: Vec<GlueEdit>,
    /// Each shape of the model as it is, by `ID` and the ordinal of its element.
    pub survivors: Vec<(u32, u32)>,
    /// The shapes the model has put on the page that the file lacks, in the model's order, each with the shape it follows.
    pub new: Vec<NewShape>,
    /// The connections of the new shapes: a new connector's two ends.
    pub new_connects: Vec<Connect>,
    /// The layers of the page, which a new shape is written on (R8 `draw:layer`).
    pub layers: super::layers::PageLayers,
    /// The ends of connectors of the file whose glue ids are written again for the flips of what they are glued to.
    pub renumber: Vec<Renumber>,
    /// The groups of the file that this save changed something under (a member's pose, a member taken away, the group's own) and whose frame, as the model has it, is not
    /// the box of their members: the file holds such a group as its members and the reader gives the box, so each is told in a note ([`crate::SaveNote::GroupFrameNotKept`]).
    /// Their `ID`s, in the order the page holds them. (A new group is judged where it is written.)
    pub unkept: Vec<u32>,
    /// The frames of the groups of the page whose frame is not the box of their members and that the file keeps (and the owner's Q36 (a), `groups::kept_frames`): a package in the
    /// group's entry, a new group of a flat drawing on its own style. Their frame is read back as the session has it, so the save says nothing of it. By the group's `ID`; found for a page that has a
    /// group to tell in a note or a new group, none for the others.
    pub kept_frames: HashMap<u32, super::groups::KeptFrame>,
    /// The connectors glued to a group (to the group itself, and not to a member) as `(group, connector)`, sorted and with no pair twice: found for a page that has a
    /// group to tell in a note, none for the others.
    pub glued_to_groups: Vec<(u32, u32)>,
    /// The flips on the page, x and y, of each shape that an end the save glues anew or a new connector is glued to and that has a flip, by `ID`: its standard glue points may be numbered another
    /// way round (`write::shapes::glue_id`).
    pub target_flips: HashMap<u32, (bool, bool)>,
    /// For a page of the file with a layer set of its own (a `draw:layer-set` of its `draw:page` or master page), the layers of that set whose `Visible`, `Print` or `Lock` the
    /// model changed, with their new flags: written on the set's `draw:layer` elements as the document's set has them written (`layers::reflagged`).
    pub layer_flags: Vec<super::layers::NewLayer>,
    /// The page's comments as a save writes them, when they are not what the file's annotations read as (`comments.rs`).
    pub comments: Option<super::comments::CommentEdit>,
    /// The new shapes the page's comments are on, by `ID`: they keep their `ID`s in the file, as a shape another names does.
    pub tied: Vec<u32>,
    /// The groups of the file whose own figure the save writes again, writes anew or takes out (`groups::Face`), in the order the page holds them.
    pub faces: Vec<FaceEdit>,
    /// The shapes of the file that this save gives their `ID`s, by `ID`: those a formula of a new shape names, the targets of the new connections, and those the
    /// writing before this one found the file would number otherwise than the model does ([`super::named`]). A shape of the file that holds its number already is in the set all the same: its style is left as it is.
    pub stamped: HashSet<u32>,
    /// The groups among [`PageDiff::stamped`]: their numbers ride in DiaCraft's document file, and not on a style.
    pub stamped_groups: Vec<u32>,
    /// The page's tree as the model has it, when the save moves a shape of the file into or out of a group, or puts a new shape into a group of the file: the lists the
    /// elements are put into (`regroup.rs`). `None` for every other page, whose elements keep their lists.
    pub regroup: Option<super::regroup::Tree>,
}

/// What a save does to the figure a group of the file draws itself: the element is written again from the model when the group, a group round it or the
/// page changed, written anew for a group of the file that has none (one that gains a figure, or whose figure's element is gone while its entry still carries the rows), and taken out when the group draws none now.
#[derive(Clone, Debug)]
pub(crate) struct FaceEdit {
    /// The ordinal of the group's element.
    pub group: u32,
    /// The ordinal of the figure's element in the file, when it has one.
    pub file: Option<u32>,
    /// The figure as the model has it; `None` takes the element out.
    pub now: Option<FaceNow>,
}

/// A face of a group as the model has it ([`FaceEdit::now`]).
#[derive(Clone, Debug)]
pub(crate) struct FaceNow {
    /// The group as the model has it (its layer, its own text and sheet), and the figure the caller resolved for it ([`super::WriteOptions::group_figures`]), when it did.
    pub group: std::sync::Arc<diacraft_doc::Shape>,
    pub figure: Option<std::sync::Arc<diacraft_doc::Shape>>,
    /// The map of the groups round the group to the page, and the turn and flips of that frame on the page.
    pub outer: Affine,
    pub outer_turn: PageTurn,
    pub face: super::groups::Face,
}

/// What a new shape follows in the model's top level: nothing, a shape of the file by its ordinal, or an earlier new shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Anchor {
    First,
    Ord(u32),
    New(usize),
}

/// A shape the model has and the file lacks, and what it follows.
#[derive(Clone, Debug)]
pub(crate) struct NewShape {
    pub shape: std::sync::Arc<Shape>,
    /// What it follows in the top level. A member of a new group follows nothing: it is written inside the group's element, in the group's order.
    pub after: Anchor,
    /// The new group this shape is a member of, by its place in the list of new shapes: the group is written with its members inside it.
    pub parent: Option<usize>,
    /// The group of the file this shape is put into, by the ordinal of its element: `None` for a shape of the page's top level or of a new group.
    pub in_group: Option<u32>,
    /// The map from the shape's own frame to the page's: the identity for a shape of the top level, and the groups' around it for a member of a new group.
    pub outer: Affine,
    /// The turn and flips of that frame on the page: what a member's markup is worked out from, which the map's determinant alone cannot say.
    pub outer_turn: PageTurn,
    /// Where the shape is in the model: its page and its place among the shapes of the page and the members of the groups around it (the alt text it takes from its master
    /// is read from there).
    pub at: diacraft_doc::ShapeRef,
}

/// The shapes of the model's page the file lacks, in order, each after the one before it in the model; a new group is followed by its members the file lacks, deepest last, in
/// the pre-order the reader numbers them in. **A shape of the file inside a new group is not one of them**: its element is moved into the group's, and so are
/// those inside the groups of the file, where new shapes are looked for too.
fn news_of(doc: &Page, held: &PageShapes, replaced: &HashSet<u32>) -> Result<Vec<NewShape>, WriteError> {
    let mut out: Vec<NewShape> = Vec::new();
    let mut previous = Anchor::First;
    for (index, s) in doc.shapes.iter().enumerate() {
        let at = diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(doc.id), u32::try_from(index).unwrap_or(u32::MAX));
        match held.ordinal(s.id).filter(|_| !replaced.contains(&s.id)) {
            Some(o) => {
                previous = Anchor::Ord(o);
                if !s.children.is_empty() {
                    push_new(
                        &mut out,
                        ToPut { shape: s, place: Place::Held(o), after: Anchor::First, outer: Some((Affine::IDENTITY, PageTurn::NONE)), at },
                        held,
                    )?;
                }
            }
            None => {
                let top = out.len();
                push_new(
                    &mut out,
                    ToPut { shape: s, place: Place::Top, after: previous, outer: Some((Affine::IDENTITY, PageTurn::NONE)), at },
                    held,
                )?;
                previous = Anchor::New(top);
            }
        }
    }
    Ok(out)
}

/// The groups of the model's page that the file holds as groups and of whose members the model keeps none: their members were all made again (the Planting Key's, when it shows
/// other parts). Such a group is written as a new group where it stood and the file's goes, so no element of the file is moved or edited. A group that keeps one member of the file's is not
/// one: a member added to it is still refused.
fn replaced_groups(doc: &Page, base: &Page, held: &PageShapes, limits: &Limits, work: &mut WriteWork) -> Result<HashSet<u32>, WriteError> {
    let mut out = HashSet::new();
    let mut groups: Option<HashSet<u32>> = None;
    for shape in doc.shapes.iter().filter(|s| !s.children.is_empty() && held.ordinal(s.id).is_some()) {
        let mut pending: Vec<&diacraft_doc::Shape> = shape.children.iter().map(|c| &**c).collect();
        let mut all_new = true;
        while let Some(member) = pending.pop() {
            work.charge_compared(limits)?;
            if held.ordinal(member.id).is_some() {
                all_new = false;
                break;
            }
            pending.extend(member.children.iter().map(|c| &**c));
        }
        if all_new && groups.get_or_insert_with(|| base.shapes.iter().filter(|s| !s.children.is_empty()).map(|s| s.id).collect()).contains(&shape.id)
        {
            out.insert(shape.id);
        }
    }
    Ok(out)
}

/// Where a shape still to put is.
#[derive(Clone, Copy)]
enum Place {
    /// On the page's top level, a shape the file lacks.
    Top,
    /// A member of the new group at this place in the list of new shapes.
    Member(usize),
    /// In the group of the file whose element is numbered so, a shape the file lacks.
    InFile(u32),
    /// A shape of the file, whose element is numbered so, looked through for new shapes it holds: it is no new shape.
    Held(u32),
}

/// A shape still to put: the shape, where it is, what it follows, the map of the groups around it (and its turn and flips on the page) and where it is in the model.
struct ToPut<'a> {
    shape: &'a std::sync::Arc<Shape>,
    place: Place,
    after: Anchor,
    /// `None` below a group of the file whose frame is not numbers: a new shape there cannot be placed.
    outer: Option<(Affine, PageTurn)>,
    at: diacraft_doc::ShapeRef,
}

/// Puts the new shapes of `first`'s subtree in `out`, each with the map of the groups around it: a stack of the members still to put, so no input makes the walk recurse.
fn push_new<'a>(out: &mut Vec<NewShape>, first: ToPut<'a>, held: &PageShapes) -> Result<(), WriteError> {
    let starved = |held: usize| WriteError::Limit { what: "memory for the new shapes of a page", max: held as u64 };
    // The shapes to put, the last first.
    let mut stack: Vec<ToPut<'a>> = vec![first];
    while let Some(ToPut { shape, place, after, outer, at: here }) = stack.pop() {
        let at = out.len();
        let new = match place {
            Place::Held(_) => None,
            Place::Top => Some((None, None)),
            Place::Member(group) => Some((Some(group), None)),
            Place::InFile(group) => Some((None, Some(group))),
        };
        let words = WriteError::Unsupported("a new group whose frame is not numbers");
        if let Some((parent, in_group)) = new {
            let (outer, outer_turn) = outer.ok_or(words.clone())?;
            out.try_reserve(1).map_err(|_| starved(at))?;
            out.push(NewShape { shape: std::sync::Arc::clone(shape), after, parent, in_group, outer, outer_turn, at: here.clone() });
        }
        if shape.children.is_empty() {
            continue;
        }
        // The members are in the group's own frame: the map of the group takes them to the page.
        let inner = outer.and_then(|(map, turn)| Some((own::compose(&map, &own::local_to_parent(&shape.sheet)?), turn.then(&shape.sheet)?)));
        if new.is_some() && inner.is_none() {
            return Err(words);
        }
        stack.try_reserve(shape.children.len()).map_err(|_| starved(at))?;
        stack.extend(shape.children.iter().enumerate().rev().filter_map(|(i, member)| {
            let place = match (held.ordinal(member.id), place) {
                // A shape of the file is no new shape wherever it is: it is only looked through.
                (Some(o), _) if !member.children.is_empty() => Place::Held(o),
                (Some(_), _) => return None,
                (None, Place::Held(o)) => Place::InFile(o),
                (None, _) => Place::Member(at),
            };
            let mut path = here.path.clone();
            path.push(u32::try_from(i).unwrap_or(u32::MAX));
            Some(ToPut { shape: member, place, after: Anchor::First, outer: inner, at: diacraft_doc::ShapeRef { owner: here.owner, path } })
        }));
    }
    Ok(())
}

impl PageDiff {
    /// How much taller the page is than the file had it, inches (negative for a shorter one): the distance from the top a shape of the file keeps is as it was, and its
    /// y, up from the bottom, is `grew_by` more.
    pub(crate) fn grew_by(&self) -> f64 {
        self.height - self.height_was
    }

    /// Whether the page changed at all.
    pub(crate) fn any(&self) -> bool {
        !self.shapes.is_empty()
            || !self.deleted.is_empty()
            || !self.levels.is_empty()
            || !self.glue.is_empty()
            || self.size.is_some()
            || !self.new.is_empty()
            || !self.layer_flags.is_empty()
            || self.comments.is_some()
            || !self.faces.is_empty()
            || self.regroup.is_some()
    }
}

/// What the model changed.
#[derive(Debug, Default)]
pub(crate) struct Diff {
    /// One entry for each page of the model, in its order.
    pub pages: Vec<PageDiff>,
    /// The packaged drawing's document properties have changed.
    pub metadata: bool,
    /// What the model did to the pages: which it added, took away, moved and renamed.
    pub structure: super::structure::Structure,
    /// What the save does to DiaCraft's document file, when the model holds other document-level data than the file does.
    pub docfile: Option<crate::ext::docfile::Change>,
    /// The style sheets the model has that the file lacks, written as common styles of `styles.xml`, and the names shapes' parents are written with (`newstyles.rs`).
    pub styles: super::newstyles::Plan,
    /// The layers of the model's pages that no page of the file reads, which the save adds to the document's layer set of `styles.xml` (`layers::new_layers`).
    pub new_layers: Vec<super::layers::NewLayer>,
    /// The layers of the document's layer set whose `Visible`, `Print` or `Lock` the model changed, with their new flags: the save writes their `draw:display` and
    /// `draw:protected` (`layers::reflagged`).
    pub layer_flags: Vec<super::layers::NewLayer>,
    /// The pages' master pages and layouts as the save leaves them, with what it does to the master pages of background pages (`pages.rs`, `backgrounds.rs`).
    pub pages_plan: super::pages::PagesPlan,
}

impl Diff {
    pub(crate) fn any(&self) -> bool {
        self.metadata
            || self.pages.iter().any(PageDiff::any)
            || self.docfile.is_some()
            || self.structure.any()
            || !self.styles.is_empty()
            || !self.new_layers.is_empty()
            || !self.layer_flags.is_empty()
            || self.pages_plan.back.any()
    }
}

/// The list a shape of the model is in: the page, the group of the file whose element has this ordinal, or a group the save writes anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Home {
    Page,
    File(u32),
    New,
}

/// A shape of one of the two models, with where it is.
struct Node<'a> {
    shape: &'a Shape,
    ord: u32,
    id: u32,
    /// The index in the list of nodes of the shape's group, when it has one that is a node (a group the save writes anew is none).
    parent: Option<usize>,
    home: Home,
    /// The map to the page of the group that holds it (the identity for a top-level shape), with the turn and flips of that map and of the shape's own on the page.
    outer: Affine,
    outer_turn: PageTurn,
    own_turn: Option<PageTurn>,
}

/// The page's unit: the unit its width cell was read in.
pub(super) fn page_unit(page: &Page) -> LenUnit {
    match page.sheet.cell("PageWidth").and_then(|c| c.unit.as_deref()) {
        Some("MM") => LenUnit::Mm,
        Some("IN") => LenUnit::In,
        Some("PT") => LenUnit::Pt,
        Some("P") => LenUnit::Pc,
        _ => LenUnit::Cm,
    }
}

/// A shape the walk has still to look at: the shape, the node of its group when its group is one, the list it is in, and the map and turn to the page of the groups around it.
type ToWalk<'a> = (&'a Shape, Option<usize>, Home, Affine, PageTurn);

/// Every shape of a level and below, in pre-order, each with its ordinal by `ordinal`. A shape the index does not know is `Err(id)`, but with `skip_unknown`, which looks through it:
/// a shape of the model's page the file lacks is a new shape (`news_of` takes it), whose members may be shapes of the file put into it.
fn walk<'a>(
    shapes: &'a ShapeList,
    ordinal: &dyn Fn(u32) -> Option<u32>,
    skip_unknown: bool,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Result<Vec<Node<'a>>, u32>, WriteError> {
    // The lists of the walk are as long as the shapes of the level and below: grown by `try_reserve`, an error and not an abort.
    let starved = |held: usize| WriteError::Limit { what: "memory for the walk of a page", max: held as u64 };
    let mut out: Vec<Node<'a>> = Vec::new();
    // The pending shapes, last first.
    let mut stack: Vec<ToWalk<'a>> = Vec::new();
    stack.try_reserve_exact(shapes.len()).map_err(|_| starved(shapes.len()))?;
    stack.extend(shapes.iter().map(|s| (&**s, None, Home::Page, Affine::IDENTITY, PageTurn::NONE)));
    stack.reverse();
    while let Some((shape, parent, home, outer, outer_turn)) = stack.pop() {
        let found = ordinal(shape.id);
        // A member of a new group that is new itself is no node and no step.
        if found.is_some() || home != Home::New {
            work.charge_compared(limits)?;
        }
        let own = own::local_to_parent(&shape.sheet).map(|m| own::compose(&outer, &m));
        let own_turn = outer_turn.then(&shape.sheet);
        let (below, inside) = match found {
            Some(ord) => {
                let at = out.len();
                out.try_reserve(1).map_err(|_| starved(at))?;
                out.push(Node { shape, ord, id: shape.id, parent, home, outer, outer_turn, own_turn });
                (Some(at), Home::File(ord))
            }
            None if skip_unknown => (None, Home::New),
            None => return Ok(Err(shape.id)),
        };
        let before = stack.len();
        stack.try_reserve(shape.children.len()).map_err(|_| starved(before))?;
        let (map, turn) = (own.unwrap_or(Affine::IDENTITY), own_turn.unwrap_or(PageTurn::NONE));
        stack.extend(shape.children.iter().map(|c| (&**c, below, inside, map, turn)));
        stack[before..].reverse();
    }
    Ok(Ok(out))
}

/// Whether a group stands where the file has it on the page, whatever frame its cells are measured in: the same size, turn, flips and centre.
fn same_page_pose(base: &Node<'_>, doc: &Node<'_>) -> bool {
    let pose = |n: &Node<'_>| own::pose_2d(&n.shape.sheet, &n.outer);
    let flips = |n: &Node<'_>| own::page_flips(&n.shape.sheet, n.outer_turn);
    matches!((pose(base), pose(doc)), (Some(a), Some(b)) if pose_rounded(&a, &b)) && flips(base) == flips(doc)
}

/// Whether two page poses differ by no more than the rounding of cells measured in another frame: the engine keeps the cells of a group's members to nine places, each in the frame of
/// the group around it, so a shape that was not moved is off the file's by that much once its frame is another. A length is held to [`super::groups::tolerance`], a turn to a hundred millionth.
fn pose_rounded(old: &Pose, new: &Pose) -> bool {
    let lengths = [(old.centre.0, new.centre.0), (old.centre.1, new.centre.1), (old.size.0, new.size.0), (old.size.1, new.size.1)];
    lengths.iter().all(|&(a, b)| rounded(a, b)) && old.lin.iter().zip(&new.lin).all(|(a, b)| (a - b).abs() <= 1e-8)
}

/// [`pose_rounded`] for the two ends of a line or a connector.
fn ends_rounded(old: &[(f64, f64); 2], new: &[(f64, f64); 2]) -> bool {
    old.iter().zip(new).all(|(p, q)| rounded(p.0, q.0) && rounded(p.1, q.1))
}

fn rounded(a: f64, b: f64) -> bool {
    let off = (a - b).abs();
    off.is_finite() && off <= super::groups::tolerance(a.abs().max(b.abs()))
}

/// Whether the cells that make a shape's place are the same cells in both sheets: the same value, or number, of each.
fn pose_cells_same(a: &diacraft_doc::Sheet, b: &diacraft_doc::Sheet) -> bool {
    own::POSE_CELLS.iter().all(|name| match (a.cell(name), b.cell(name)) {
        (None, None) => true,
        (Some(x), Some(y)) => {
            x.formula == y.formula && (x.value == y.value || x.value.as_ref().and_then(|v| v.number()) == y.value.as_ref().and_then(|v| v.number()))
        }
        _ => false,
    })
}

/// The words of the refusal of a flat drawing's group that something names when the save cannot leave its number as it is: a flat document has no document file, which is where a group's `ID` is kept.
const WORDS_FLAT_GROUP_ID: &str = "a formula or a connection names a group of a flat drawing whose number the save would move (a flat document has no document file to keep a group's ID in; a package keeps it)";

/// The change of one shape that remains, or `None` when it is the same to a save.
struct Pair<'a> {
    base: &'a Node<'a>,
    doc: &'a Node<'a>,
    /// Where a shape's fill pattern is looked for when its own sheet holds none.
    fills: &'a Fills<'a>,
    /// A cell of the pose of a group around the shape changed, or a cell of its own pose did: the pose must be worked out.
    pose_may_differ: bool,
    /// How much the page's height grew (inches): the y of every shape on it is written against another height.
    dh: f64,
    /// The baseline shape's own style carries tier 2 in the file: what the extension holds follows an edit of the shape.
    in_file: bool,
    /// The baseline shape was read as a copy of another (its style carries an `ID` an earlier shape carries): it holds none of the data its style carries.
    copy: bool,
    /// What the model did to the glue of this connector's two ends, the begin first: `None` for an end whose glue is as the file has it, `Some(None)` for one taken off its shape and
    /// `Some(Some(to))` for one glued to `to` now. The formulas of the end cells of such an end changed with it, and the connections say so.
    glue: [Option<Option<GlueTo>>; 2],
    /// The tier-2 items of the baseline shape that tier 3 found stale when the file was read (`PageShapes::stale`).
    stale: &'a [crate::ext::fingerprint::Key],
    /// The native outputs of the baseline shape's markup that its tier-2 items rest on, as the file had them (`PageShapes::natives`).
    natives: Option<crate::ext::tier3::Natives>,
    /// The index the caller holds for the page: which routes a save kept ([`PageShapes::kept_route`]).
    held: &'a PageShapes,
    /// The shape is given its `ID` by this save (`PageDiff::stamped`): its style carries it, whatever else the save does to it.
    stamp: bool,
    /// The shape, or a group around it, is moved into or out of a group by this save.
    moved: bool,
    /// The save may have measured the shape's cells again without moving it: it is `moved`, or the page is regrouped and a group around it was fitted again. A page pose within the rounding
    /// of that is the file's ([`pose_rounded`]).
    remeasured: bool,
    /// The page of the model the shape is on, and where its shapes are: what a changed shadow is worked out from.
    page: &'a Page,
    places: &'a super::shadow::Places,
    resolver: &'a diacraft_doc::Resolver<'a>,
}

fn classify(pair: &Pair<'_>, work: &mut WriteWork) -> Result<Option<ShapeDiff>, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let one_d = b.sheet.cell("BeginX").is_some();
    let connector = b.sheet.cell("ShapeRouteStyle").is_some();
    let palette = |index: i64| pair.fills.palette(index);
    let (style, text, geo, delta, alt) = match own::shape_change(b, d, connector, &palette, &mut work.cells_compared, &mut work.memory_room) {
        own::ShapeChange::Same => (None, None, None, None, None),
        own::ShapeChange::Edit { style, text, geo, delta, alt } => (style, text, geo, delta, alt),
        own::ShapeChange::Refuse(words) => return Err(WriteError::Unsupported(words)),
        own::ShapeChange::Memory => {
            return Err(WriteError::Limit {
                what: "bytes of memory a save holds (the model and the file read again beside it)",
                max: work.memory_cap,
            });
        }
    };
    // A fill colour set, or a gradient turned off, states `draw:fill` as the model's fill pattern says (class F4).
    let style = style.map(|mut edit| {
        own::decide_fill(&mut edit, &d.sheet, |cell| pair.fills.number(&d.sheet, cell, &mut work.cells_compared));
        // The numbers a line end's attributes are worked out from, the shape's own or its line style's.
        own::decide_line_end(&mut edit, &d.sheet, |cell| pair.fills.line_number(&d.sheet, cell, &mut work.cells_compared));
        edit
    });
    // **A changed shadow is written as the shape shows it now**, after its master, its style sheet and its page's default. A group's shadow is not the element's.
    let shadow = d.kind != ShapeType::Group && super::shadow::differs(&b.sheet, &d.sheet);
    let style = match shadow.then(|| pair.places.at(pair.page, d.id)).flatten() {
        Some(at) => {
            let shown = super::shadow::shown(pair.resolver, &at, &d.sheet);
            let mut edit = style.unwrap_or_default();
            super::shadow::edit(&b.sheet, &shown, &mut edit);
            (!edit.is_empty()).then_some(edit)
        }
        None => style,
    };
    // The formula of a connector's end cell is the glue's: it changes when the glue does, and then the connection says so. A formula set on an end with the glue as
    // it was is not written (the file would rebuild the end from its glue), so it is refused in words and not dropped.
    // **An end is judged by its own glue**: the other end of a connector whose one end was glued anew keeps the rule.
    if connector {
        let held: Vec<&&'static str> =
            END_PAIRS.iter().zip(&pair.glue).filter(|(_, glue)| glue.is_none()).flat_map(|(cells, _)| cells.iter()).collect();
        if !own::pose_extras_same(&b.sheet, &d.sheet, held) {
            return Err(WriteError::Unsupported(WORDS_END_FORMULA));
        }
    }
    // **What the file's glue rebuilds is not carried**: the cells of an end that is glued to a point by the formula the reader gives it, or glued to no point (or to none)
    // and a plain place, are what the reader makes of the glue and the end's place written in the file. A copy in DiaCraft's extension would name a shape by the `ID` it has in the
    // session, which the file may number otherwise, so it is left out of what an edit carries and out of what the style carried before.
    let rebuilt: Vec<&'static str> = if connector { rebuilt_end_cells(&d.sheet, &pair.glue) } else { Vec::new() };
    let delta = delta.and_then(|mut carried| {
        for name in &rebuilt {
            carried.cells.remove(*name);
            carried.removed_cells.retain(|n| n != name);
        }
        (!carried.is_empty()).then_some(carried)
    });
    let group = d.kind == ShapeType::Group;
    // A group's own text is written in its face (ORG.GROUPS.ODG, `face_edit`): `own::shape_change` gives a group no text edit.
    // A turn or a flip of a group of the file is written (the bullet on flips item 5): its members are written by their kinds, as any shape whose page pose changed is, and the
    // group's entry's `turn` follows.
    if group {
        let words = WriteError::Unsupported("a position, size or turn cell that is not a number");
        pair.base.own_turn.ok_or(words.clone())?;
        pair.doc.own_turn.ok_or(words)?;
    }
    // A group's own data (its cells beyond what the markup says) belongs in DiaCraft's document file, keyed by the page and the group's `draw:name` and number
    // The file's entries are made from the model, so a change to it is the file's, and no edit of the group's element. **Its name
    // is the key**, and a change to it is not written (the entry is found by it, and the element's `draw:name` is not regenerated for a group): refused in words.
    if group && delta.as_ref().is_some_and(|d| d.fields) {
        return Err(WriteError::Unsupported(WORDS_GROUP_NAME));
    }
    // A group's frame cells are what the reader rebuilds from the box of its members: no entry of the document file carries them (`ext::docfile::GROUP_FRAME`), so
    // a change of one that is more than a move or a resize (the place of the pin in the box given as a number, a formula set on a frame cell) would be written nowhere
    // and read back as the box's centre, with the save saying nothing: refused in words, as the turn of a group is.
    // (A turn cell the model gained at 0 is the turn the file's group has: it is no pin, and is not refused here.)
    if group && delta.as_ref().is_some_and(|d| super::groups::frame_cell_edited(&b.sheet, d, pair.moved)) {
        return Err(WriteError::Unsupported(WORDS_GROUP_PIN));
    }
    let delta = if group { None } else { delta };
    // **A group's own outline is no edit of its element**: a `draw:g` holds no geometry, and the group's `Geometry` sections are its own data, which its entry in
    // DiaCraft's document file carries from the model, as it carries the rest of the group's sections. A resize of a group that draws a figure of its own (a face's disc, a cylinder's body,
    // a ribbon's panel) changes that figure's values, which reached `Editor::outline` with the group's element and were refused there. A modifier's change is left as it was, and its
    // members' outlines are their own elements' edits, as before.
    let geo = if group { geo.filter(|g| !g.modifiers.is_empty()).map(|g| own::GeoEdit { outline: false, ..g }) } else { geo };
    // **An outline the file's path does not give back rides in DiaCraft's data** (ORG.GROUPS.ODG): a custom shape's section a formula hides or a coordinate a formula gives is written as the
    // path its values draw, and its sections are carried, formulas and all.
    let custom = || super::shapes::AsRead::of(b).is_ok_and(|read| read.element == "custom-shape");
    // (A line with no end is written by where it stands on the page, which is not asked here: its rows ride, as any the path does not give back. An outline the save cannot write is refused there.)
    let delta = if geo.as_ref().is_some_and(|g| g.outline) && custom() && !super::geometry::file_outline(&d.sheet).is_ok_and(|(_, reader)| reader) {
        let mut carried = delta.unwrap_or_default();
        own::geometry_into_delta(&b.sheet, &d.sheet, &mut carried, &mut work.cells_compared);
        (!carried.is_empty()).then_some(carried)
    } else {
        delta
    };
    // **The flips of a line or a connector are not written** (its ends say where it is): a change of them rides in DiaCraft's data, which the reader gives back (the bullet on flips, item 4).
    let delta = if one_d { with_segment_flips(&b.sheet, &d.sheet, delta) } else { delta };
    let frame = if group || !pair.pose_may_differ { FrameChange::None } else { frame_change(pair, one_d)? };
    let flip = match &frame {
        FrameChange::Reshape { pose, .. } if !group && !one_d => Some(flip_of(pair, pose)?),
        _ => None,
    };
    // The route is written in the page's coordinates (`svg:d`), so a connector whose ends moved (it was moved itself, or its glue was) has it written again
    // even when its own route, in its frame, is as it was (a Data Flow moved after its first save was drawn where it had been).
    // **Rows that spell the route another way are no new route** (the milestone-1 rerun's W1): a connector no edit touched has its rows rebuilt in the
    // engine's form by a later rebuild of line jumps (a hop taken away, a point on a leg dropped), and writing that would draw it elsewhere (its `draw:line-skew` goes
    // with a route written anew). The ends being as they were, its rows are compared by the corners of the route on the page ([`route::corners`]).
    // **A change of the page's height is no edit of a connector**: it keeps `PinY`, so every shape and every connector end moves down the
    // page together and the route cells, which are measured from the page's bottom, stay as they are. The connector keeps its own path through it, shifted by what the page
    // grew (`plan.rs`, `apply_shape`: the file's path is a fixed distance from the page's top), so a route whose corners are the file's is no route to write. **And it is not
    // named again**: a connector whose rows and ends are as they were is routed by nothing, whatever the page's height did; a route the save kept for a hop
    // was said in the save that kept it, and a path with two subpaths, which reads as a route with a second `MoveTo`, is no hop and was never to be said.
    let rows_same = own::route_same(&b.sheet, &d.sheet, &mut work.cells_compared);
    let ends_moved = ends_moved(pair, &frame);
    // **The route the file holds is what the model's is compared with, and that is not always the baseline's**: a save that kept the file's path (a hop, said) left the
    // model as the baseline and the file as it was, so a route that lost its hop is the baseline's by its corners and not the file's.
    let mut file_route = None;
    let route = if !connector || (rows_same && !ends_moved) {
        None
    } else if ends_moved {
        let route = doc_route(pair);
        if matches!(route, Route::Unreadable) {
            file_route = file_route_of(pair, &mut work.cells_compared);
        }
        Some(route)
    } else {
        let held = file_route_of(pair, &mut work.cells_compared);
        let route = spelled_route(pair, held.as_deref(), &mut work.cells_compared);
        if matches!(route, Some(Route::Unreadable)) {
            file_route = held;
        }
        route
    };
    // A segment of the fixed geometry's route style (16) that lost an end's glue is a change even when no cell of it did (the shape it was glued to was deleted: the end keeps the place it had):
    // the file may hold it as a polyline, whose glue DiaCraft's data carries, and that edit takes it out (`Tier2Edit::unglued`). For any other it is an edit that writes nothing.
    let fixed_unglued = pair.glue.iter().any(|end| matches!(end, Some(None)))
        && b.sheet.cell("ShapeRouteStyle").and_then(|c| c.value.as_ref()?.number()) == Some(16.0);
    // The connection points the model changed, as glue points of the file (CPDOUBLE.ODG).
    // (A connector's points are carried in DiaCraft's data, LibreOffice dropping the glue points of a `draw:connector`; a `draw:line` keeps them.)
    let glue_rows = if group || (one_d && connector) {
        None
    } else {
        points_edit((b, pair.base.own_turn.unwrap_or(PageTurn::NONE)), (d, pair.doc.own_turn.unwrap_or(PageTurn::NONE)), &mut work.cells_compared)
    };
    // **The connection points of a shape whose pose changed ride in DiaCraft's data where its markup would give them back elsewhere** ([`connection_rows_ride`]): the
    // `Connection` section whole, as an edit of a row is carried (the glue rows), so that a read with DiaCraft's data has the rows the session has.
    let delta = if !group && !one_d && connection_rows_ride(pair, &mut work.cells_compared) {
        let mut carried = delta.unwrap_or_default();
        for section in d.sheet.sections.iter().filter(|s| s.name.as_str() == "Connection") {
            if !carried.sections.iter().any(|s| s.name == section.name && s.ix == section.ix) {
                carried.sections.push(std::sync::Arc::clone(section));
            }
        }
        Some(carried)
    } else {
        delta
    };
    // **A bevel or a turn is judged by what the shape shows**: its own cells, or its theme's, master's or style sheet's, which can change while no cell of the shape does.
    // A line, a dimension line and a group's face are written with no extrusion: their effect cells are DiaCraft's data only.
    let key = (pair.page.id, pair.doc.id);
    let inherited = work.shown.contains_key(&key);
    let shown = work.shown.get(&key).map_or_else(|| std::sync::Arc::clone(&d.sheet), std::sync::Arc::clone);
    let shown_before = work.shown_before.get(&key).map_or_else(|| std::sync::Arc::clone(&b.sheet), std::sync::Arc::clone);
    let extrusion = (!one_d && !group).then(|| super::extrude::edit_of((&b.sheet, &shown_before), (&d.sheet, &shown))).flatten();
    let delta = super::extrude::with_sides(delta, extrusion, b, d);
    if matches!(frame, FrameChange::None)
        && route.is_none()
        && style.is_none()
        && text.is_none()
        && geo.is_none()
        && delta.is_none()
        && alt.is_none()
        && glue_rows.is_none()
        && !fixed_unglued
        && !pair.stamp
        // (The perspective's viewpoint moves with a size, which is a change of the frame above.)
        && matches!(extrusion, None | Some(super::extrude::ExtrusionEdit::Viewpoint))
    {
        return Ok(None);
    }
    // Only a shape that carries tier 2 in the file, or whose edit adds some, has the extension looked at: the edit of any other costs what it did.
    // A copy has no tier 2 of its own: an edit that adds some gives it one, and an edit of its style (which names the style of the shape it is a copy of) gives it
    // a style that does not repeat the other shape's `ID` and data.
    let copy_edit = pair.copy && (delta.is_some() || style.is_some() || text.is_some());
    // A shape written again for its flips may carry something the new markup does not say (`write::flip`), which the plan puts in: the edit of its data is there for it. **So does a callout or a
    // 3-D scene that is turned**: its frame is written upright, and the turn is DiaCraft's data.
    let turned_in_data = flip.as_ref().is_some_and(Flip::turned) && super::shapes::AsRead::of(b).is_ok_and(|read| read.turns_in_data());
    let flipped = flip.as_ref().is_some_and(Flip::changed) || turned_in_data;
    // An extrusion written from values the shape takes from elsewhere gives it data, for the record.
    let recorded = inherited && extrusion.is_some();
    let mut tier2 = (delta.is_some() || pair.in_file || copy_edit || flipped || pair.stamp || shadow || recorded).then(|| own::Tier2Edit {
        id: pair.doc.id,
        copy: pair.copy,
        model: std::sync::Arc::new(d.clone()),
        delta: delta.unwrap_or_default(),
        stale: pair.stale.to_vec(),
        outline: own::OutlineWrite::of(geo.as_ref()),
        natives: pair.natives.clone(),
        unglued: [false; 2],
        rebuilt,
        retext: text.is_some(),
        stamp: pair.stamp,
        extruded: Vec::new(),
        record: None,
        shadow,
    });
    // A dimension line of the page written from its second point to its first holds its ends in DiaCraft's data; one written in their own order holds none (the bullet on flips, item 6).
    // (A member of a group is measured as its markup says, whatever is carried.)
    if let Some(edit) = tier2.as_mut().filter(|_| matches!(frame, FrameChange::Ends(_)) && crate::read::is_dimension_line(&b.sheet)) {
        let other_order = pair.doc.parent.is_none() && own::page_flips(&d.sheet, pair.doc.outer_turn).is_some_and(|(x, y)| x != y);
        for name in END_PAIRS.into_iter().flatten() {
            if other_order {
                let key = diacraft_doc::CellName::new(name);
                own::carry(&mut edit.delta, &key, d.sheet.cells.get(&key));
            } else {
                edit.rebuilt.push(name);
            }
        }
    }
    Ok(Some(ShapeDiff {
        ord: pair.doc.ord,
        id: pair.doc.id,
        one_d,
        connector,
        group,
        frame,
        route,
        file_route,
        style,
        text,
        geo,
        alt,
        tier2,
        turned_glue: None,
        layer: None,
        sheet: std::sync::Arc::clone(&d.sheet),
        outer: pair.doc.outer,
        glue_rows,
        flip,
        extrusion,
        shown,
        shown_before,
        inherited,
    }))
}

/// The flips of a 2-D shape of the file whose frame is written again, `pose` being the pose it has now ([`Flip`]).
fn flip_of(pair: &Pair<'_>, pose: &Pose) -> Result<Flip, WriteError> {
    let words = WriteError::Unsupported("a position, size or turn cell that is not a number");
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    let was = own::page_flips(b, pair.base.outer_turn).ok_or(words.clone())?;
    let now = own::page_flips(d, pair.doc.outer_turn).ok_or(words)?;
    let turn = own::turn_of(&own::unflipped(pose, now)).ok_or(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame"))?;
    let mirrors = |f: (f64, f64)| (f.0 == -1.0, f.1 == -1.0);
    let text_turn = own::cell_number(d, "TxtAngle").map(f64::to_degrees).filter(|t| t.is_finite());
    let points = (was != now)
        .then(|| {
            let frame = super::geometry::GlueFrame::on_page(d, pair.doc.own_turn.unwrap_or(PageTurn::NONE), crate::read::Boxed::Frame);
            Some(PointsEdit { now: super::geometry::glue_points_of(d)?, was: Vec::new(), frame: Some(frame?), moved: true })
        })
        .flatten();
    let old = own::pose_2d(b, &pair.base.outer).ok_or(WriteError::Unsupported("a position, size or turn cell that is not a number"))?;
    let was_turn = own::turn_of(&own::unflipped(&old, was)).ok_or(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame"))?;
    let bare = match own::frame(&own::unflipped(&old, was), &own::unflipped(pose, now)) {
        Frame::Same if pair.dh == 0.0 => FrameChange::None,
        Frame::Same => FrameChange::Translate { dx: 0.0, dy: -pair.dh },
        Frame::Translate { dx, dy } => FrameChange::Translate { dx, dy: dy - pair.dh },
        Frame::Reshape(bare) => {
            let angle = own::turn_of(&bare).ok_or(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame"))?;
            FrameChange::Reshape { pose: bare, angle }
        }
    };
    let scene_children = pair.base.shape.ext.get().map(|data| data.odf.kept.kept.clone()).unwrap_or_default();
    Ok(Flip {
        now: mirrors(now),
        was: mirrors(was),
        turn,
        was_turn,
        was_size: old.size,
        scene_children,
        outer: pair.doc.outer_turn,
        text_turn,
        points,
        bare,
    })
}

/// What DiaCraft's data has to say of a change of a line's or a connector's `FlipX` and `FlipY`, added to the change `delta`.
fn with_segment_flips(was: &diacraft_doc::Sheet, now: &diacraft_doc::Sheet, delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    let changed: Vec<&str> = ["FlipX", "FlipY"].into_iter().filter(|name| own::cell_number(was, name) != own::cell_number(now, name)).collect();
    if changed.is_empty() {
        return delta;
    }
    let mut delta = delta.unwrap_or_default();
    for name in changed {
        let cell = diacraft_doc::CellName::new(name);
        own::carry(&mut delta, &cell, now.cells.get(&cell));
    }
    Some(delta)
}

/// The cells of a connector's two ends, the begin's first: the cells the glue of an end feeds (`own::END_CELLS`, by end).
const END_PAIRS: [[&str; 2]; 2] = [["BeginX", "BeginY"], ["EndX", "EndY"]];

/// The cells of the ends of a connector whose glue the model changed (`glue`: the begin's, then the end's) that the file's glue rebuilds, so that nothing of them is carried: for an end
/// glued to a connection point, a cell holding the formula the reader gives an end glued there ([`crate::read::glue_formula`]); for an end glued to the whole of a shape or to nothing,
/// a plain value; in either case with no error, no attribute of its own and no content beside the value. A cell that is otherwise (a formula of the person's own) is carried as before.
fn rebuilt_end_cells(sheet: &diacraft_doc::Sheet, glue: &[Option<Option<GlueTo>>; 2]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (cells, now) in END_PAIRS.iter().zip(glue) {
        let Some(now) = now else { continue };
        for name in cells {
            let Some(cell) = sheet.cell(name) else { continue };
            let plain = cell.error.is_none() && cell.raw.is_empty() && cell.extra.is_none();
            let formula_ok = match now {
                Some(GlueTo { target, part, .. }) if *part >= 100 => {
                    cell.formula.text() == Some(crate::read::glue_formula(*target, *part - 100).as_str())
                }
                _ => matches!(cell.formula, diacraft_doc::FormulaSlot::Absent),
            };
            if plain && formula_ok {
                out.push(*name);
            }
        }
    }
    out
}

/// The words of the refusal of a change of a group's frame cells that is neither a move nor a resize.
pub(crate) const WORDS_GROUP_PIN: &str = "a change of a group's pin that is neither a move nor a resize (the place of its pin in its box set as a number, or a formula on one of its frame cells): a group's frame is the box of its members, which the file holds in the members' places and has no place for a pin of another place";

/// The words of the refusal of a change to a group's name or its master link.
pub(crate) const WORDS_GROUP_NAME: &str = "a change to a group's name or master link (the name is the key DiaCraft's document file finds the group's data by, and a group's element has no style to carry a link)";

/// The words of the refusal of a formula set on the end of a connector whose glue is as it was.
pub(crate) const WORDS_END_FORMULA: &str = "a formula or another attribute set on the end of a connector whose glue is as it was (the ends of a connector are rebuilt from its glue; a formula of their own is not written yet)";

/// The most style sheets a fill cell is looked for through for one shape.
const MOST_STYLE_STEPS: usize = 64;

/// Where a fill cell (`FillPattern`, `FillGradientEnabled`) of a shape that holds none of its own is found: the drawing's style sheets by `ID`, indexed the first
/// time one is asked for (a restyle of a colour on a shape whose styles state no fill), with each sheet looked at counted in the steps the comparison is held to.
pub(crate) struct Fills<'a> {
    document: &'a Document,
    by_id: std::cell::OnceCell<HashMap<u32, usize>>,
}

impl<'a> Fills<'a> {
    pub(crate) fn new(document: &'a Document) -> Fills<'a> {
        Fills { document, by_id: std::cell::OnceCell::new() }
    }

    /// The colour an index of the fixed palette or of the document's table names, as `#rrggbb`.
    pub(crate) fn palette(&self, index: i64) -> Option<String> {
        self.document.color(index).map(|c| format!("#{}", c.hex().to_ascii_lowercase()))
    }

    /// The number the model draws a shape with in the fill cell `cell` when its own sheet holds none: the first of its fill style sheet, that sheet's parent and
    /// so on that holds one, ending at the root (style 0). `None` when no sheet in the chain does, or the chain is longer than [`MOST_STYLE_STEPS`] (a cycle).
    /// The index costs one step for each style sheet, once, and each sheet looked at one.
    pub(crate) fn number(&self, sheet: &diacraft_doc::Sheet, cell: &str, steps: &mut u64) -> Option<f64> {
        self.chain_number(sheet, cell, steps, |links| links.fill)
    }

    /// [`Fills::number`] for a cell of the line family (a line end's, the weight): found through the `LineStyle` link and the sheets above it.
    pub(crate) fn line_number(&self, sheet: &diacraft_doc::Sheet, cell: &str, steps: &mut u64) -> Option<f64> {
        self.chain_number(sheet, cell, steps, |links| links.line)
    }

    fn chain_number(
        &self,
        sheet: &diacraft_doc::Sheet,
        cell: &str,
        steps: &mut u64,
        link_of: fn(&diacraft_doc::Links) -> Option<u32>,
    ) -> Option<f64> {
        let index = self.by_id.get_or_init(|| {
            *steps = steps.saturating_add(self.document.styles.len() as u64);
            self.document.styles.iter().enumerate().map(|(at, style)| (style.id, at)).collect()
        });
        let number = |s: &diacraft_doc::Sheet| s.cell(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
        let mut link = link_of(&sheet.links).unwrap_or(0);
        for _ in 0..MOST_STYLE_STEPS {
            *steps = steps.saturating_add(1);
            let style = index.get(&link).and_then(|at| self.document.styles.get(*at))?;
            if let Some(n) = number(&style.sheet) {
                return Some(n);
            }
            if link == 0 {
                return None;
            }
            link = link_of(&style.sheet.links).unwrap_or(0);
        }
        None
    }
}

/// The route a connector has in the model: its `Geometry` section 0 on the page, or [`Route::Unreadable`].
fn doc_route(pair: &Pair<'_>) -> Route {
    route::of(&pair.doc.shape.sheet, &pair.doc.outer).map_or(Route::Unreadable, Route::Path)
}

/// Whether the ends of a connector are elsewhere on the page than the baseline had them: its own cells, or those of a group around it, moved them. **A change of the
/// page's height moves none** (the ends are in the model's measure, up from the page's bottom, and a height edit keeps `PinY`): the frame is `Ends` for it all the same, to
/// have the ends written against the new height, and this is what tells the two apart.
fn ends_moved(pair: &Pair<'_>, frame: &FrameChange) -> bool {
    let FrameChange::Ends(now) = frame else { return false };
    own::ends(&pair.base.shape.sheet, &pair.base.outer).is_none_or(|was| !own::same_ends(&was, now))
}

/// The corners of the route the **file** holds of the connector, **in the page as this save leaves it**: those the index kept when a save kept the file's path
/// ([`PageShapes::kept_route`]), else the baseline's (the file as it was read, or the model as a save wrote its route). `None` for a route that has none (a curve, a route
/// that is no path). The rows looked at are counted in `steps`.
///
/// **The corners are the same whatever the page's height does**: the file's path is a fixed distance from the page's top, and a save that changes the height shifts every
/// path it keeps by the change (`plan.rs`, `apply_shape`), so the corners, which are measured from the page's bottom, are where they were. (Before
/// the path stayed where it was, and the corners were raised by the page's growth, the blocker.) The page's width needs no care
/// either: `svg:x` is from the left edge.
fn file_route_of(pair: &Pair<'_>, steps: &mut u64) -> Option<Vec<(f64, f64)>> {
    pair.held.kept_route(pair.base.id).or_else(|| route::corners(&pair.base.shape.sheet, &pair.base.outer, steps))
}

/// What a connector whose ends are as they were makes of its route, when its rows differ between the models (a connector whose rows are the baseline's is no concern of this:
/// its path is the file's, whatever the page's height did, [`classify`]): **nothing** when the corners of its route on the page are the same as those of the route the file
/// holds, `file` (the rows are the engine's spelling of the file's route, or the route without a hop it had), unless the model's route has a hop now, which the `.odg` has no
/// place for: that is said, and the file's own path is kept ([`Route::Unreadable`]). A route whose corners differ, or of which either side has none (a curve, a route
/// that is no path), is the model's route as it stands. The rows looked at are counted in `steps`.
fn spelled_route(pair: &Pair<'_>, file: Option<&[(f64, f64)]>, steps: &mut u64) -> Option<Route> {
    let route = doc_route(pair);
    match (file, route::corners(&pair.doc.shape.sheet, &pair.doc.outer, steps)) {
        (Some(was), Some(now)) if route::same_corners(was, &now) => matches!(route, Route::Unreadable).then_some(route),
        _ => Some(route),
    }
}

/// The change of a shape's frame between the two models.
fn frame_change(pair: &Pair<'_>, one_d: bool) -> Result<FrameChange, WriteError> {
    let words = WriteError::Unsupported("a position, size or turn cell that is not a number");
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    if one_d {
        let (old, new) = (own::ends(b, &pair.base.outer).ok_or(words.clone())?, own::ends(d, &pair.doc.outer).ok_or(words)?);
        let new = if pair.remeasured && ends_rounded(&old, &new) { old } else { new };
        // A dimension line says one flip on the page by the order of its points (the bullet on flips, item 6).
        let measure = crate::read::is_dimension_line(b);
        let one = |sheet: &diacraft_doc::Sheet, outer: PageTurn| measure && own::page_flips(sheet, outer).is_some_and(|(x, y)| x != y);
        let (was, now) = (one(b, pair.base.outer_turn), one(d, pair.doc.outer_turn));
        let ends = if now { [new[1], new[0]] } else { new };
        return Ok(if own::same_ends(&old, &new) && pair.dh == 0.0 && was == now { FrameChange::None } else { FrameChange::Ends(ends) });
    }
    let (old, new) = (own::pose_2d(b, &pair.base.outer).ok_or(words.clone())?, own::pose_2d(d, &pair.doc.outer).ok_or(words)?);
    let new = if pair.remeasured && pose_rounded(&old, &new) { old } else { new };
    // The flips as the page shows them (a member of a flipped group has mirrors its own cells do not say). A change of them writes the frame whole, whatever else changed (the bullet on
    // flips): even a change that leaves the linear part as it was (both flips and a half turn more) changes the mirrors.
    let was = own::page_flips(b, pair.base.outer_turn).unwrap_or((1.0, 1.0));
    let flips = own::page_flips(d, pair.doc.outer_turn).unwrap_or((1.0, 1.0));
    let flipped = was != flips;
    // A page that grew by `dh` puts every shape that keeps its `PinY` lower by `dh`, down the page: the shift the model sees is `dh` less.
    let reshaped = match own::frame(&old, &new) {
        Frame::Same if !flipped => return Ok(if pair.dh == 0.0 { FrameChange::None } else { FrameChange::Translate { dx: 0.0, dy: -pair.dh } }),
        Frame::Translate { dx, dy } if !flipped => return Ok(FrameChange::Translate { dx, dy: dy - pair.dh }),
        Frame::Reshape(pose) => pose,
        Frame::Same | Frame::Translate { .. } => new,
    };
    // The turn written is the turn of the frame, **not counting the flips**: they are the mirrors of the shape's geometry (`draw:mirror-horizontal`, `draw:mirror-vertical`), which
    // mirror the shape inside its frame before the transform turns it. A shape flipped both ways has a linear part that is itself a turn of half a turn
    // more than its `Angle`, and writing that turn beside the mirrors turned the shape half a turn too far (the milestone-1 class F5). The turn the file holds beside one mirror is
    // minus the model's (`read::turn_beside_mirrors`).
    match own::turn_of(&own::unflipped(&reshaped, flips)) {
        Some(angle) => Ok(FrameChange::Reshape { pose: reshaped, angle: crate::read::turn_beside_mirrors(angle, flips.0 == -1.0, flips.1 == -1.0) }),
        None => Err(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame")),
    }
}

/// The document's fields besides its pages that a save does not write. **In a package, what DiaCraft's document file carries is not among them** (masters, themes,
/// the document's sheet, the colour table and DiaCraft's own data: `ext::docfile`); in a flat drawing (`flat`), which has no such file, the first four are
/// (a change of them is refused in words and never dropped), and DiaCraft's own data is the flat extension's, which the caller compares. The font table is
/// in neither: a drawing read from an `.odg` has an empty one
/// (the file's own faces are declarations the styles name, not a table), and the engine adds a name to it when a run is given a font; the font a run names is
/// written as a `style:font-face` declaration beside the text style that names it, so a name in the table changes nothing that is written, and
/// a save that refused it refused what it could write.
fn document_same(doc: &Document, base: &Document, flat: bool, file: &[crate::ext::docfile::NativeStyle], steps: &mut u64, model_path: bool) -> bool {
    doc.version == base.version
        && (!flat || (doc.title == base.title && props_same(&doc.props, &base.props)))
        // In a package a style sheet added last is carried (`newstyles.rs`); in a flat drawing, which has no document file for what it holds, the styles are
        // compared whole.
        && (if flat { super::newstyles::styles_same(doc, base) } else { super::newstyles::plan(doc, base, file, steps, model_path).is_ok() })
        // The package's document file carries Snap & Glue words and the print header/footer; those settings are compared by its own writer;
        // a flat drawing has no such file, so its whole `passthrough` is.
        && (if flat { doc.passthrough == base.passthrough } else { doc.same_but_snap_and_print_settings(base) })
        // A flat drawing has no document file (a package entry): what that file carries has no place in it, and a change of it is refused. DiaCraft's own data
        // (`diacraft`) is no part of this either way: the document file carries it in a package, and a flat drawing's extension is the save's to write.
        && (!flat
            || (doc.masters == base.masters
                && doc.themes == base.themes
                && doc.colors == base.colors
                && own::sheet_same(&doc.sheet, &base.sheet, steps)))
}

/// **What a refusal of a change of the document's own fields says it is** (the one sentence for all of them hid that 1,404 refusals were a core property written as an empty element, not
/// the masters the sentence named): for a package, the first of the document's own fields that [`document_same`] compares and that differs. Every sentence keeps the words "the document's own fields", which
/// callers and tests look for, and is no longer than it must be: the banner of a flat file cuts a long cause and with it the way out. **A flat drawing keeps the sentence that was said of all of them** (its
/// banner holds the way out after it, and what a flat file's change is, its masters, is what the sentence names), and so does a difference none of the fields below is (the Snap & Glue words and the styles
/// are compared as `document_same` does).
fn document_difference(doc: &Document, base: &Document, flat: bool) -> &'static str {
    if flat {
        "a change of the document's own fields, styles or masters"
    } else if doc.version != base.version {
        "a change of the document's own fields (its version)"
    } else if doc.title != base.title {
        "a change of the document's own fields (its title)"
    } else if !props_same(&doc.props, &base.props) {
        "a change of the document's own fields (a property)"
    } else if !doc.same_but_snap_and_print_settings(base) {
        "a change of the document's own fields (the elements of its root)"
    } else {
        "a change of the document's own fields, styles or masters"
    }
}

/// **Whether the document's properties are those of the file, as far as an `.odg` holds them**: every field but the version of the program that wrote the file
/// (`app_version`, a VSDX file's `AppVersion`), which is the producer's, as the generator is. No `.odg` holds another program's version: the model writer leaves it out and the reader
/// of an `.odg` gives none, so a drawing of a VSDX file saved as an `.odg` keeps the version its VSDX file said while the file the save wrote reads with none, and comparing it refused the next
/// save of that drawing, with no edit, as "a change of the document's own fields (a property)". No save writes it and no edit sets it, so leaving it out of the comparison loses nothing a save
/// could have kept. **`modified` is left out for the same reason**: the time of the last save is the save's to write (`WriteOptions::modified`) and no edit sets it, and a drawing
/// that records the time of its last save must save again though the file's own reading does not give it back. **Every other field is compared**: the destructuring names them all, so that a field added to [`diacraft_doc::DocProps`] is compared until it is ruled out by name.
fn props_same(doc: &diacraft_doc::DocProps, base: &diacraft_doc::DocProps) -> bool {
    let diacraft_doc::DocProps {
        subject,
        creator,
        last_modified_by,
        keywords,
        description,
        category,
        company,
        manager,
        hyperlink_base,
        app_version: _,
        created,
        modified: _,
        last_printed,
        language,
        custom,
    } = doc;
    *subject == base.subject
        && *creator == base.creator
        && *last_modified_by == base.last_modified_by
        && *keywords == base.keywords
        && *description == base.description
        && *category == base.category
        && *company == base.company
        && *manager == base.manager
        && *hyperlink_base == base.hyperlink_base
        && *created == base.created
        && *last_printed == base.last_printed
        && *language == base.language
        && (custom == &base.custom || custom.iter().map(super::model::meta::odf_custom).eq(base.custom.iter().map(super::model::meta::odf_custom)))
}

/// The page's fields besides its shapes and its connections.
#[cfg(test)]
fn page_same(doc: &Page, base: &Page, steps: &mut u64) -> bool {
    page_fields_same(doc, base, &[], steps)
}

/// The page's fields a save does not write besides what DiaCraft's document file carries: its name, background, back page, relationship, attributes and
/// unknown nodes. In a package the page's `ID`, its `NameU` and its sheet are carried (the file holds what the markup does not say; a page's size, margins and
/// orientation are written into its layout by [`page_edit`]); a flat drawing has no such file, so they are compared too (`flat`).
fn page_fields_carried(doc: &Page, base: &Page, flat: bool, steps: &mut u64) -> bool {
    if flat {
        return page_fields_same(doc, base, &PAGE_CELLS, steps);
    }
    // The name is not compared: a page under another name is a rename, which the save writes (`structure`).
    same_page_markup(doc, base)
}

/// Whether the model's page has the page's own fields the file's page has but for its name, its `ID`, its cells and the page it names as its background: whether it is that page, as far as what the
/// file holds of a page's element says (its background, its relationship, the attributes of its element and the nodes it keeps). A change of the background page a page names is written
/// (the master page it names, and DiaCraft's document file).
pub(crate) fn same_page_markup(doc: &Page, base: &Page) -> bool {
    doc.background == base.background
        && doc.rel_id == base.rel_id
        && doc.raw == base.raw
        && own::passthrough_same(&doc.passthrough, &base.passthrough)
        && own::page_kept_same(doc, base)
}

/// The page's fields besides its shapes and connections, and but for the cells named in `skip` (a save of a package compares the page's fields by
/// [`page_fields_carried`] and its sheet by what the document file carries; a flat drawing's save compares them all).
fn page_fields_same(doc: &Page, base: &Page, skip: &[&str], steps: &mut u64) -> bool {
    doc.id == base.id
        && doc.name == base.name
        && doc.name_u == base.name_u
        && doc.background == base.background
        && doc.back_page == base.back_page
        && doc.rel_id == base.rel_id
        && (if skip.is_empty() { own::sheet_same(&doc.sheet, &base.sheet, steps) } else { own::sheet_same_but(&doc.sheet, &base.sheet, skip, steps) })
        && doc.raw == base.raw
        && own::passthrough_same(&doc.passthrough, &base.passthrough)
        && own::page_kept_same(doc, base)
}

/// The model's changes since it was read: `doc` against `base`, matched through `held` (the index the caller holds) and `fresh` (the index
/// reading the file again gives). The document's other fields, each page's, and the pages in the same order are compared first.
pub(crate) fn compare(
    doc: &Document,
    base: &Document,
    held: &ShapeIndex,
    fresh: &ShapeIndex,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Diff, WriteError> {
    compare_with(doc, base, held, fresh, false, limits, work)
}

/// [`compare`], where `flat` says the drawing is a flat one: its document's own DiaCraft data is the save's to write (the flat extension), a
/// change of it is no refusal and no part of the difference, and the caller compares it; and it has no document file, so what that file carries is compared and a
/// change of it is refused ([`document_same`], [`page_fields_carried`]).
pub(crate) fn compare_with(
    doc: &Document,
    base: &Document,
    held: &ShapeIndex,
    fresh: &ShapeIndex,
    flat: bool,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Diff, WriteError> {
    if !document_same(doc, base, flat, &work.file_styles, &mut work.cells_compared, work.model_path) {
        // A change of the style sheets that is not a sheet added last says what is wrong with it.
        if !flat && let Err(words) = super::newstyles::plan(doc, base, &work.file_styles, &mut work.cells_compared, work.model_path) {
            return Err(WriteError::Unsupported(words));
        }
        return Err(WriteError::Unsupported(document_difference(doc, base, flat)));
    }
    // The two indexes are of the file: as many entries as the file has pages.
    if held.pages() != base.pages.len() || fresh.pages() != base.pages.len() {
        return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
    }
    let structure = super::structure::of(doc, base, held, fresh, flat, limits, work)?;
    let metadata = !flat && (doc.title != base.title || !props_same(&doc.props, &base.props));
    let mut diff = Diff { structure, metadata, ..Diff::default() };
    // The layers the model's pages have that no page of the file reads (a layer added in DiaCraft): the save declares them in the document's layer set, so that another
    // program sees them. A flat drawing carries no page's layers, and is given none.
    // Only a page whose rows are not the very rows its markup gives it can hold such a layer: a save that changed no page's layers looks at none of them (the cost).
    if !flat {
        let key = diacraft_doc::SectionKey::new("Layer", None);
        let mut changed: Vec<&diacraft_doc::Section> = Vec::new();
        // The sections of the pages that read the document's layer set (a page of the file with no set of its own, and a page the save adds), in the model's order, each with
        // the section the page had when the drawing was read (a row is changed when it is not what the page had).
        let mut reading: Vec<(&diacraft_doc::Section, Option<&diacraft_doc::Section>)> = Vec::new();
        for (at, page) in doc.pages.iter().enumerate() {
            let Some(section) = page.sheet.section(&key) else { continue };
            let matched = diff.structure.matched.get(at).copied().flatten();
            let markup = match matched {
                Some(h) => work.file_layers.get(h).cloned().flatten(),
                None => work.new_page_layers.clone(),
            };
            if matched.is_none_or(|h| !fresh.page(h).is_some_and(|p| p.own_layers())) {
                reading.push((section, matched.and_then(|h| read_layers(base, held, h))));
            }
            // One step for each row compared; no copy is made.
            work.charge_steps(section.rows.len())?;
            if !markup.is_some_and(|m| std::sync::Arc::ptr_eq(&m, section) || *m == **section) {
                changed.push(section);
            }
        }
        if !changed.is_empty() {
            let mut declared: HashSet<String> = HashSet::new();
            super::layers::names_of(work.new_page_layers.clone().as_deref(), &mut declared, work)?;
            for section in work.file_layers.clone().iter().flatten() {
                super::layers::names_of(Some(section), &mut declared, work)?;
            }
            diff.new_layers = super::layers::new_layers(&changed, &declared, work)?;
            // The layers the document's set declares whose flags the model changed: their `draw:display` and `draw:protected` are written, the row that changed
            // deciding. The model writer's package was made with the layer set the model asks for (`model/layer_set.rs` decided it, and no row of a drawing with no
            // file is a changed one): its splice writes none again.
            if !work.model_path {
                diff.layer_flags = super::layers::reflagged(&reading, work.new_page_layers.clone().as_deref(), work)?;
            }
        }
    }
    let fills = Fills::new(doc);
    // The comments of the model and of the file, by the page each is on, once.
    let (doc_comments, base_comments) = (super::comments::ByPage::of(&doc.comments, work)?, super::comments::ByPage::of(&base.comments, work)?);
    let mut added = 0usize;
    for (at, d) in doc.pages.iter().enumerate() {
        let Some(h) = diff.structure.matched.get(at).copied().flatten() else {
            // A page the file lacks: compared with a page of its own with no shapes, so that every shape of it is a new shape, written with the page. A background page is a master page, which has
            // no element among the pages.
            let blank = Page { sheet: std::sync::Arc::clone(&d.sheet), ..Page::new(d.id, &d.name) };
            let source = if d.background {
                PageSource::MasterPage(usize::MAX)
            } else {
                added += 1;
                PageSource::Page(diff.structure.elements.saturating_add(added - 1))
            };
            let none = PageShapes::new(source);
            // The layers the reader gives a shape on a page the save adds are the document's, with those the save adds to it.
            let markup = work.new_page_layers.clone();
            let mut page = compare_page(&fills, at, (d, &blank), (&none, &none), &none, (None, markup, &diff.new_layers), limits, work)?;
            page.held_at = None;
            let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
            let ties = super::comments::Ties { held: &none, fresh: &none, new: &new_ids, deleted: &[], restructured: true };
            (page.comments, page.tied) = super::comments::edit_for(&doc_comments, d.id, &base_comments, None, &ties, work)?;
            diff.pages.push(page);
            continue;
        };
        let Some(b) = base.pages.get(h) else { return Err(WriteError::Mismatch("the index does not hold the pages of the drawing")) };
        // The page's `ID` in the file as it was read: its comments in the baseline are on it.
        let base_page_id = b.id;
        let (Some(held_page), Some(fresh_page)) = (held.page(h), fresh.page(h)) else {
            return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
        };
        // A page a save made or changed is compared with the model as that save had it, not with the file read again, which gives
        // back more than the save wrote of a new shape and the master page a resized page was moved to.
        let saved = held_page.saved();
        let b: &Page = saved.map_or(&**b, |p| &**p);
        if !page_fields_carried(d, b, flat, &mut work.cells_compared) {
            return Err(WriteError::Unsupported("a change of a page's own fields, size or layers"));
        }
        let size = page_edit(d, b, &mut work.cells_compared)?;
        if held_page.source != fresh_page.source {
            return Err(WriteError::Mismatch("the index does not say where the pages came from"));
        }
        // The index of a file holds as many shape elements, and kept ones, as reading the file again finds.
        if held_page.elements() != fresh_page.elements()
            || held_page.kept().len() != fresh_page.kept().len()
            || held_page.faces().len() != fresh_page.faces().len()
        {
            return Err(WriteError::Mismatch("the index is not the file's: it holds other shape elements than the file does"));
        }
        // A background page's size is its layout's, which the page that names its master page shares: the plan of the pages refuses an edit of it that
        // the page does not make with it (`pages::plan`).
        // The shapes of the saved page are the model's, by the `ID`s the held index knows; the file's own numbering is the same elements.
        let indexes = if saved.is_some() { (held_page, held_page) } else { (held_page, fresh_page) };
        // The layers the markup of the page gives it (its own layer set, else the document's, with those the save adds to it), which a shape's `draw:layer` is resolved against.
        let markup = work.file_layers.get(h).cloned().flatten();
        let added: &[super::layers::NewLayer] = if fresh_page.own_layers() { &[] } else { &diff.new_layers };
        // A page with a layer set of its own has the flags the model changed written in that set, as the document's set has: its own rows against what it had.
        let own_flags = match (fresh_page.own_layers() && !flat, d.sheet.section(&diacraft_doc::SectionKey::new("Layer", None))) {
            (true, Some(section)) if !markup.as_ref().is_some_and(|m| std::sync::Arc::ptr_eq(m, section) || **m == **section) => {
                super::layers::reflagged(&[(&**section, read_layers(base, held, h))], markup.as_deref(), work)?
            }
            _ => Vec::new(),
        };
        let mut page = compare_page(&fills, at, (d, b), indexes, fresh_page, (size, markup, added), limits, work)?;
        // A flat drawing has no document file to keep a group's `ID` in.
        if flat && !page.stamped_groups.is_empty() {
            return Err(WriteError::Unsupported(WORDS_FLAT_GROUP_ID));
        }
        page.held_at = Some(h);
        page.layer_flags = own_flags;
        let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
        let restructured = !page.new.is_empty() || !page.deleted.is_empty() || !page.levels.is_empty() || page.regroup.is_some();
        let ties = super::comments::Ties { held: held_page, fresh: fresh_page, new: &new_ids, deleted: &page.deleted, restructured };
        (page.comments, page.tied) = super::comments::edit_for(&doc_comments, d.id, &base_comments, Some(base_page_id), &ties, work)?;
        diff.pages.push(page);
    }
    Ok(diff)
}

/// The shapes of `page`, whose place in the model is `at`, as the new shapes of a page the file lacks (what a master page the save writes holds), each placed against the height the
/// page's sheet gives.
pub(super) fn page_as_new(
    doc: &Document,
    at: usize,
    page: &Page,
    new_layers: &[super::layers::NewLayer],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<PageDiff, WriteError> {
    let fills = Fills::new(doc);
    let blank = Page { sheet: std::sync::Arc::clone(&page.sheet), ..Page::new(page.id, &page.name) };
    let none = PageShapes::new(PageSource::MasterPage(usize::MAX));
    let markup = work.new_page_layers.clone();
    let mut diff = compare_page(&fills, at, (page, &blank), (&none, &none), &none, (None, markup, new_layers), limits, work)?;
    diff.held_at = None;
    Ok(diff)
}

/// The `Layer` section the page `h` of the file had when the drawing was read, DiaCraft's data included: the model a save made or changed the page with, when one did (Ruling
///), else the baseline's page.
fn read_layers<'b>(base: &'b Document, held: &'b ShapeIndex, h: usize) -> Option<&'b diacraft_doc::Section> {
    let page: &Page = match held.page(h).and_then(|p| p.saved()) {
        Some(saved) => saved,
        None => base.pages.get(h)?,
    };
    page.sheet.section(&diacraft_doc::SectionKey::new("Layer", None)).map(|s| &**s)
}

/// The nodes of the model as it is and of the baseline, and the ordinals the baseline's modelled shapes have.
struct Nodes<'a> {
    doc: Vec<Node<'a>>,
    base: Vec<Node<'a>>,
    /// The baseline node of each ordinal.
    by_ord: HashMap<u32, usize>,
}

fn nodes_of<'a>(
    doc: &'a Page,
    base: &'a Page,
    indexes: (&PageShapes, &PageShapes),
    replaced: &HashSet<u32>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Nodes<'a>, WriteError> {
    let (held, fresh) = indexes;
    // A group written anew is walked as a new shape is: it is no node (`news_of` takes it).
    let doc_nodes = match walk(&doc.shapes, &|id| held.ordinal(id).filter(|_| !replaced.contains(&id)), true, limits, work)? {
        Ok(nodes) => nodes,
        Err(_) => return Err(WriteError::Mismatch("a shape of the drawing could not be walked")),
    };
    let base_nodes = match walk(&base.shapes, &|id| fresh.ordinal(id), false, limits, work)? {
        Ok(nodes) => nodes,
        Err(_) => return Err(WriteError::Mismatch("the file holds a shape its index does not")),
    };
    let by_ord: HashMap<u32, usize> = base_nodes.iter().enumerate().map(|(i, n)| (n.ord, i)).collect();
    if by_ord.len() != base_nodes.len() {
        return Err(WriteError::Mismatch("two shapes of the file have one element"));
    }
    let doc_ords: HashSet<u32> = doc_nodes.iter().map(|n| n.ord).collect();
    if doc_ords.len() != doc_nodes.len() {
        return Err(WriteError::Mismatch("two shapes of the drawing have one element"));
    }
    Ok(Nodes { doc: doc_nodes, base: base_nodes, by_ord })
}

/// The page cells that differ between the model's page and the file's, with their values: `None` when the page's size, margins and orientation are
/// as they were. A cell that holds a formula is refused (its formula is tier 2).
pub(crate) fn page_edit(doc: &Page, base: &Page, steps: &mut u64) -> Result<Option<PageEdit>, WriteError> {
    let mut changes: Vec<(&'static str, Option<CellVal>)> = Vec::new();
    for name in PAGE_CELLS {
        *steps = steps.saturating_add(1);
        if own::one_cell_same(&doc.sheet, &base.sheet, name) {
            continue;
        }
        let value = doc.sheet.cell(name).map(CellVal::of).transpose().map_err(WriteError::Unsupported)?;
        changes.push((name, value));
    }
    if changes.is_empty() {
        return Ok(None);
    }
    let number = |p: &Page| p.sheet.cell("PageHeight").and_then(|c| c.value.as_ref()?.number());
    let (height_was, height_now) = (number(base), number(doc));
    let words = WriteError::Unsupported("a page with no height");
    super::stylemap::page_ops(&changes).map_err(WriteError::Unsupported)?;
    Ok(Some(PageEdit { changes, height_was: height_was.ok_or(words.clone())?, height_now: height_now.ok_or(words)? }))
}

#[allow(clippy::too_many_arguments)]
fn compare_page(
    fills: &Fills<'_>,
    at: usize,
    (doc, base): (&Page, &Page),
    indexes: (&PageShapes, &PageShapes),
    tier2_in_file: &PageShapes,
    (size, markup, added): (Option<PageEdit>, Option<std::sync::Arc<diacraft_doc::Section>>, &[super::layers::NewLayer]),
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<PageDiff, WriteError> {
    let height_was =
        base.sheet.cell("PageHeight").and_then(|c| c.value.as_ref()?.number()).ok_or(WriteError::Unsupported("a page with no height"))?;
    let height = size.as_ref().map_or(height_was, |s| s.height_now);
    let mut page = PageDiff {
        page_at: at,
        held_at: None,
        source: indexes.1.source,
        height,
        width: doc.sheet.cell("PageWidth").and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0),
        height_was,
        size,
        unit: page_unit(base),
        elements: indexes.1.elements(),
        shapes: Vec::new(),
        deleted: Vec::new(),
        levels: Vec::new(),
        glue: Vec::new(),
        survivors: Vec::new(),
        new: Vec::new(),
        new_connects: Vec::new(),
        layers: super::layers::PageLayers::default(),
        unkept: Vec::new(),
        kept_frames: HashMap::new(),
        glued_to_groups: Vec::new(),
        target_flips: HashMap::new(),
        renumber: Vec::new(),
        layer_flags: Vec::new(),
        comments: None,
        tied: Vec::new(),
        faces: Vec::new(),
        stamped: HashSet::new(),
        stamped_groups: Vec::new(),
        regroup: None,
    };
    let replaced = replaced_groups(doc, base, indexes.0, limits, work)?;
    let nodes = nodes_of(doc, base, indexes, &replaced, limits, work)?;
    // What the page lost and gained besides its shapes' own cells, before the shapes are compared: the shapes the model deleted, the levels it reordered, the new
    // shapes, and the glue that went (a connector's end formulas change with it).
    page.deleted = deleted(&nodes);
    page.levels = levels(&nodes);
    page.new = news_of(doc, indexes.0, &replaced)?;
    // The layers a new shape is written on are looked at only for a page that gains a shape.
    if !page.new.is_empty() {
        page.layers = super::layers::PageLayers::of(markup.as_deref(), &doc.sheet, added, work)?;
    }
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    (page.glue, page.new_connects) = glue_edits(doc, base, indexes, &page.deleted, &new_ids, work)?;
    // **The shapes of the file that something names get their `ID`s**: those a formula of a new shape or a new connection names, and those the writing before
    // this one found the file numbers otherwise than the model does. A save that puts, takes away or moves a shape moves places, and the reader numbers by place.
    // The lists of the nodes the model holds as the file has them: a node whose list is another is one that Group, Ungroup, Add to Group or Remove from Group moved.
    let mut moved = vec![false; nodes.doc.len()];
    for (i, d) in nodes.doc.iter().enumerate() {
        let b = nodes.by_ord.get(&d.ord).and_then(|b| nodes.base.get(*b));
        moved[i] = b.is_none_or(|b| b.home != d.home) || d.parent.is_some_and(|p| moved.get(p).copied().unwrap_or(false));
    }
    let regrouped = nodes.doc.iter().any(|d| nodes.by_ord.get(&d.ord).and_then(|b| nodes.base.get(*b)).is_some_and(|b| b.home != d.home))
        || page.new.iter().any(|n| n.in_group.is_some());
    if !page.new.is_empty() || !page.deleted.is_empty() || !page.levels.is_empty() || regrouped {
        work.moved_pages.insert(at);
    }
    if regrouped {
        page.regroup = Some(super::regroup::Tree::of(doc, indexes.0, &replaced, &page.new, work)?);
    }
    page.stamped = super::named::wanted_of_new(&page, work, limits)?;
    page.stamped.extend(work.stamps.range((at, 0)..=(at, u32::MAX)).map(|(_, id)| *id));
    // The shapes of the file only: a new shape is given its number when it is written, and a shape the model deleted is no shape.
    page.stamped
        .retain(|id| !new_ids.contains(id) && indexes.0.ordinal(*id).is_some() && !page.deleted.contains(&indexes.0.ordinal(*id).unwrap_or(0)));
    // The flips of the shapes connectors are glued to anew: one look at each shape of the page, when any is.
    if !page.new_connects.is_empty() || page.glue.iter().any(|g| g.to.is_some()) {
        let glued_to = page.glue.iter().filter_map(|g| g.to.map(|to| to.target));
        let targets: HashSet<u32> = page.new_connects.iter().map(|c| c.to_sheet).chain(glued_to).collect();
        // The flips as the page shows them (R38 under R60: a target's glue ids are numbered by its page flips).
        let flips = |sheet: &diacraft_doc::Sheet, outer: PageTurn| own::page_flips(sheet, outer).map(|(x, y)| (x == -1.0, y == -1.0));
        work.order_steps = work.order_steps.saturating_add((nodes.doc.len() + page.new.len()) as u64);
        let of_file = nodes.doc.iter().map(|n| (n.id, &*n.shape.sheet, n.outer_turn));
        let of_new = page.new.iter().map(|n| (n.shape.id, &*n.shape.sheet, n.outer_turn));
        page.target_flips = of_file
            .chain(of_new)
            .filter(|(id, _, _)| targets.contains(id))
            .filter_map(|(id, sheet, outer)| flips(sheet, outer).filter(|f| *f != (false, false)).map(|f| (id, f)))
            .collect();
    }
    // What the model did to each end of the connectors whose glue it changed, by the connector's ordinal.
    let mut glue_of: HashMap<u32, [Option<Option<GlueTo>>; 2]> = HashMap::new();
    for edit in &page.glue {
        glue_of.entry(edit.ord).or_default()[usize::from(!edit.start)] = Some(edit.to);
    }
    // The shapes read as copies, by `ID`, indexed once (each is one look, charged as the page's other lookups are).
    work.order_steps = work.order_steps.saturating_add(tier2_in_file.copies().len() as u64);
    let copies: HashSet<u32> = tier2_in_file.copies().iter().copied().collect();
    let mut changed_own = vec![false; nodes.doc.len()];
    let mut changed_above = vec![false; nodes.doc.len()];
    // The rows each shape has connectors glued to, by `ID`: made from the page's connections the first time a turned shape asks.
    let mut glued_rows: Option<HashMap<u32, Vec<u32>>> = None;
    // The page's layers, made for a page that gains a shape, and else when a shape of the file is put on a layer the save declares.
    let mut layers_made = !page.new.is_empty();
    // Where the shapes of the page are, found when a changed shadow first asks.
    let places = super::shadow::Places::default();
    let resolver = diacraft_doc::Resolver::new(fills.document);
    for (i, d) in nodes.doc.iter().enumerate() {
        page.survivors.push((d.id, d.ord));
        let Some(&bi) = nodes.by_ord.get(&d.ord) else { return Err(WriteError::Mismatch("a shape of the drawing is not in the file")) };
        let b = nodes.base.get(bi).ok_or(WriteError::Mismatch("a shape of the drawing is not in the file"))?;
        changed_own[i] = !pose_cells_same(&b.shape.sheet, &d.shape.sheet);
        changed_above[i] = d.parent.is_some_and(|p| changed_above.get(p).copied().unwrap_or(false) || changed_own.get(p).copied().unwrap_or(false));
        let dh = page.grew_by();
        let in_file = tier2_in_file.has_tier2(b.id);
        let copy = copies.contains(&b.id);
        let pair = Pair {
            base: b,
            doc: d,
            fills,
            // The cells of a shape moved into or out of a group are another frame's, whatever they say: its page pose is worked out through each side's map of the groups around it.
            pose_may_differ: changed_own[i] || changed_above[i] || dh != 0.0 || moved[i],
            dh,
            in_file,
            copy,
            glue: glue_of.get(&d.ord).copied().unwrap_or_default(),
            stale: tier2_in_file.stale(b.id),
            natives: tier2_in_file.natives(b.id),
            held: indexes.0,
            stamp: d.shape.children.is_empty() && page.stamped.contains(&d.id),
            moved: moved[i],
            remeasured: moved[i] || (regrouped && changed_above[i]),
            page: doc,
            places: &places,
            resolver: &resolver,
        };
        if !d.shape.children.is_empty() && page.stamped.contains(&d.id) {
            page.stamped_groups.push(d.id);
            work.stamped_groups.insert((doc.id, d.id));
        }
        if let Some(mut change) = classify(&pair, work)? {
            // A turn or a flip that DiaCraft's data carries for a member of a turned or flipped group is written as the page shows it (the reader takes it
            // back into the group's frame with the markup's).
            // (A line or a connector is left as it is: the reader takes no turn of the group off its flips, which its markup does not say.)
            if let Some(edit) = change.tier2.as_mut().filter(|_| !change.one_d) {
                if d.outer_turn != own::PageTurn::NONE {
                    edit.delta.read_as = cells_of(
                        ["Angle", "FlipX", "FlipY"]
                            .into_iter()
                            .filter_map(|name| edit.delta.cells.get_key_value(name))
                            .map(|(n, c)| (n.clone(), c.clone())),
                    );
                }
                crate::ext::native::turn_cells_on_page(&mut edit.delta.cells, d.outer_turn);
            }
            if d.parent.is_some() && change.tier2.as_ref().is_some_and(|t| crate::ext::member_positions::any_formula(&t.delta.cells)) {
                work.member_positions = true;
            }
            // The ends of this shape that lost their glue: a segment the file holds as a polyline carries its glue in DiaCraft's data, which the edit of its tier 2 takes them out of.
            if let Some(edit) = change.tier2.as_mut() {
                for lost in page.glue.iter().filter(|e| e.to.is_none()) {
                    if lost.ord == d.ord {
                        edit.unglued[usize::from(!lost.start)] = true;
                    }
                }
            }
            if matches!(change.frame, FrameChange::Reshape { .. }) && !change.group {
                change.turned_glue = turned_glue(doc, &pair, &mut glued_rows, work);
            }
            // **Plan **: a shape of the file that the model put on a layer the save itself declares gets its `draw:layer` written, so that another
            // program shows it on that layer; every other shape of the file keeps the layer it named. A group (`draw:g`) has no `draw:layer`.
            if !added.is_empty() && !change.group && !own::one_cell_same(&b.shape.sheet, &d.shape.sheet, "LayerMember") {
                if !layers_made {
                    page.layers = super::layers::PageLayers::of(markup.as_deref(), &doc.sheet, added, work)?;
                    layers_made = true;
                }
                let layer = page.layers.of_shape(&d.shape.sheet);
                work.order_steps = work.order_steps.saturating_add(added.len() as u64);
                if added.iter().any(|l| l.name == layer.name) {
                    change.layer = Some(layer.name);
                }
            }
            page.shapes.push(change);
        }
        // The figure a group of the file draws itself.
        if !d.shape.children.is_empty() {
            let stands = pair.remeasured && dh == 0.0 && same_page_pose(b, d);
            let figured = Pair { pose_may_differ: pair.pose_may_differ && !stands, ..pair };
            if let Some(edit) = face_edit(&figured, (indexes.1.face_of_group(d.ord), work.figures.get(&(doc.id, d.id)).cloned()), work)? {
                page.faces.push(edit);
            }
        }
    }
    page.renumber = renumbered(doc, indexes.0, &page.shapes, &page.glue, &new_ids, work)?;
    // A figure written is on the group's layer, which the page's layers name.
    if !page.faces.is_empty() && !layers_made {
        page.layers = super::layers::PageLayers::of(markup.as_deref(), &doc.sheet, added, work)?;
    }
    // The groups of the file the edit changed something under, whose frame is not the box of their members; and what is glued to the groups a note is made of.
    let figures = std::sync::Arc::clone(&work.figures);
    let changes = Changes { own: &changed_own, deleted: &page.deleted, new: &page.new, moved: regrouped };
    page.unkept = unkept_in_file(&nodes, &changes, (page.page_at, tier2_in_file), (&figures, doc.id), work);
    if !page.unkept.is_empty() || page.new.iter().any(|n| !n.shape.children.is_empty()) {
        page.glued_to_groups = glued_to_groups(doc, &nodes, &page.new);
        page.kept_frames = super::groups::kept_frames(doc, &mut work.order_steps);
    }
    Ok(page)
}

/// The ends of connectors of the file glued to a standard point of a shape of `changes` whose flips changed, but those the save glues anew anyway (`glue`) and those of new connectors:
/// one pass of the page's connections, when any shape's flips changed.
fn renumbered(
    doc: &Page,
    held: &PageShapes,
    changes: &[ShapeDiff],
    glue: &[GlueEdit],
    new_ids: &HashSet<u32>,
    work: &mut WriteWork,
) -> Result<Vec<Renumber>, WriteError> {
    let flipped: HashMap<u32, u32> =
        changes.iter().filter(|c| !c.group && c.flip.as_ref().is_some_and(Flip::changed)).map(|c| (c.id, c.ord)).collect();
    if flipped.is_empty() && !held.has_sides() && work.sides.is_empty() {
        return Ok(Vec::new());
    }
    work.charge_steps(doc.connects.len().saturating_add(glue.len()))?;
    let anew: HashSet<(u32, bool)> = glue.iter().map(|g| (g.ord, g.start)).collect();
    let mut out = Vec::new();
    for c in doc.connects.iter().filter(|c| !new_ids.contains(&c.from_sheet)) {
        let Some(row) = c.to_part.and_then(|part| part.checked_sub(100)).filter(|row| *row < 4) else { continue };
        let (Some(start), Some(ord)) = (end_named(c.from_cell.as_deref()), held.ordinal(c.from_sheet)) else { continue };
        if anew.contains(&(ord, start)) {
            continue;
        }
        // A group numbered by its sides now and by the fixed map in the file, or the other way round, or by other sides: the end is named by the id it has now.
        let id = side_id_changed(held, (&work.sides, doc.id), c.to_sheet, row);
        let target = if id.is_some() { held.ordinal(c.to_sheet) } else { flipped.get(&c.to_sheet).copied() };
        let Some(target) = target else { continue };
        out.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the connections of a page", max: out.len() as u64 })?;
        out.push(Renumber { ord, start, target, row, id });
    }
    Ok(out)
}

/// The glue id the row `row` of the shape `group` is named by now (`now`: the sides the save gives the groups of the page `page`, else the fixed map) when the file named it another way
/// (`held`: the sides its entry gave, else the fixed map): `None` when the two agree, as they do for every shape that is no group with its sides said.
fn side_id_changed(held: &PageShapes, (now, page): (&super::GroupSides, u32), group: u32, row: u32) -> Option<u32> {
    let at = usize::try_from(row).ok()?;
    let fixed = || super::shapes::glue_id(row, false);
    let was = held.sides(group).and_then(|sides| sides.get(at).copied()).unwrap_or_else(fixed);
    let is = now.get(&(page, group)).and_then(|sides| sides.get(at).copied()).unwrap_or_else(fixed);
    (was != is).then_some(is)
}

/// What a save does to the figure the group of `pair` draws itself ([`FaceEdit`]), whose element in the file is `file`: **nothing for a group that no cell of its own, of a group round it or
/// of the page changed** (a save with no edit writes the file's bytes), the element written again (or anew) from the model for one that changed and draws a figure now, and taken out for one that
/// changed and draws none. The group's cells are compared as a save compares a shape's ([`own::shape_change`]), its pose with the rest.
fn face_edit(
    pair: &Pair<'_>,
    (file, figure): (Option<u32>, Option<std::sync::Arc<diacraft_doc::Shape>>),
    work: &mut WriteWork,
) -> Result<Option<FaceEdit>, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let now = super::groups::face_of(d, figure.as_deref());
    if file.is_none() && now.is_none() && super::groups::words_of(d, figure.as_deref()).is_none() {
        return Ok(None);
    }
    let palette = |index: i64| pair.fills.palette(index);
    // The group's own text is no edit of the group's element (`own::shape_change` gives a group none): its words changing is a change of its face (ORG.GROUPS.ODG).
    let same = matches!(own::shape_change(b, d, false, &palette, &mut work.cells_compared, &mut work.memory_room), own::ShapeChange::Same)
        && crate::ext::text_same(b.text.as_ref(), d.text.as_ref());
    if same && !pair.pose_may_differ {
        return Ok(None);
    }
    // Words that no face can hold (a group whose frame has no size) are refused, and never dropped.
    if now.is_none() && super::groups::words_of(d, figure.as_deref()).is_some() {
        return Err(WriteError::Unsupported(super::groups::WORDS_GROUP_TEXT_NO_FACE));
    }
    Ok(Some(FaceEdit {
        group: pair.doc.ord,
        file,
        now: now.map(|face| FaceNow { group: std::sync::Arc::new(d.clone()), figure, outer: pair.doc.outer, outer_turn: pair.doc.outer_turn, face }),
    }))
}

/// What connectors are glued to of a shape of the file the model turned ([`TurnedGlue`]): `None` when its turn is the file's, or no connector is glued to a row of it. The
/// page's connections are put in `glued` by the shape they glue to once, on the first ask (one pass, counted), and each ask is then one look.
fn turned_glue(doc: &Page, pair: &Pair<'_>, glued: &mut Option<HashMap<u32, Vec<u32>>>, work: &mut WriteWork) -> Option<TurnedGlue> {
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    let (old, new) = (own::pose_2d(b, &pair.base.outer)?, own::pose_2d(d, &pair.doc.outer)?);
    if old.lin.iter().zip(&new.lin).all(|(x, y)| (x - y).abs() <= 1e-9) {
        return None;
    }
    let map = glued.get_or_insert_with(|| {
        work.order_steps = work.order_steps.saturating_add(doc.connects.len() as u64);
        let mut map: HashMap<u32, Vec<u32>> = HashMap::new();
        for c in &doc.connects {
            if let Some(row) = c.to_part.and_then(|p| p.checked_sub(100)) {
                map.entry(c.to_sheet).or_default().push(row);
            }
        }
        map
    });
    let rows = map.get(&pair.doc.id)?;
    let held = |row: u32| {
        b.sections
            .iter()
            .filter(|s| s.name.as_str() == "Connection")
            .flat_map(|s| s.rows.iter())
            .any(|r| r.ix == Some(row) && r.ext.get().and_then(|e| e.odf.held.as_ref()).is_some_and(|h| h.group == diacraft_doc::HeldGroup::Glue))
    };
    work.order_steps = work.order_steps.saturating_add(rows.len() as u64);
    let standard = rows.iter().any(|r| *r < 4);
    // The file turned the shape off the quarter turns: an outline's standard rows are on the box the turned outline takes up on the page.
    let off_axes = pair.base.own_turn.is_some_and(|t| off_the_quarter_turns(t.angle));
    let outline_turned = standard && off_axes && super::shapes::AsRead::of(pair.base.shape).is_ok_and(|read| is_outline(&read.element));
    let glue = TurnedGlue { elements: rows.iter().any(|r| held(*r)), standard, outline_turned };
    (glue != TurnedGlue::default()).then_some(glue)
}

/// The `ID`s of the groups of the file whose frame is not the box of their members, **among the groups that this save changed something under**: a member (at any depth)
/// whose pose cells differ from the file's, a member the model took away, or the group's own pose cells. The file holds a group as its members and the reader gives the box
/// of them, so a group the model holds to a size (`LockCalcWH`, a margin) has a frame the file does not keep, which a member that moved or turned makes a different box from
/// the one the last save wrote (the frame is then off by what the member moved). A group that nothing under it changed is not looked at: a note said so when it was written,
/// and a page edited elsewhere says nothing of it. One pass over the page's nodes, last to first (a member comes after its group), each once, **counted in `steps`**; none
/// when nothing changed a pose or took a shape away. The boxes are the leaves' (a member group counts by its own members' box, carried by its own place, and not by its own
/// frame), as for a new group ([`super::groups::spans_inside`]); a group whose frame or whose members' are not numbers is no group to tell of (the comparison refuses what it
/// cannot write).
fn unkept_in_file(
    nodes: &Nodes<'_>,
    changes: &Changes<'_>,
    (page, file): (usize, &PageShapes),
    (figures, page_id): (&super::GroupFigures, u32),
    work: &mut WriteWork,
) -> Vec<u32> {
    use super::groups::{Span, extent, frame_is_box};
    let n = nodes.doc.len();
    let (changed_own, deleted) = (changes.own, changes.deleted);
    let moves = changes.moved;
    if n == 0 || (deleted.is_empty() && !moves && !changed_own.iter().any(|c| *c)) {
        return Vec::new();
    }
    // Something at or under a node changed: its own pose, or a shape the model took away from it.
    let mut below = vec![false; n];
    if !deleted.is_empty() {
        let doc_at: HashMap<u32, usize> = nodes.doc.iter().enumerate().map(|(i, node)| (node.ord, i)).collect();
        for ord in deleted {
            let parent = nodes.by_ord.get(ord).and_then(|b| nodes.base.get(*b)).and_then(|b| b.parent).and_then(|p| nodes.base.get(p)).map(|p| p.ord);
            if let Some(at) = parent.and_then(|o| doc_at.get(&o)).copied()
                && let Some(slot) = below.get_mut(at)
            {
                *slot = true;
            }
        }
    }
    let mut inside = vec![Span::Empty; n];
    if moves {
        let doc_at: HashMap<u32, usize> = nodes.doc.iter().enumerate().map(|(i, node)| (node.ord, i)).collect();
        // A group of the file that lost a member to another list, or gained one, changed under it.
        for node in &nodes.doc {
            let Some(was) = nodes.by_ord.get(&node.ord).and_then(|b| nodes.base.get(*b)) else { continue };
            if was.home == node.home {
                continue;
            }
            for home in [was.home, node.home] {
                if let Home::File(group) = home
                    && let Some(slot) = doc_at.get(&group).and_then(|at| below.get_mut(*at))
                {
                    *slot = true;
                }
            }
        }
        // A new shape in a group of the file counts in its box, and changed it.
        for new in changes.new {
            let Some(at) = new.in_group.and_then(|group| doc_at.get(&group)).copied() else { continue };
            work.group_boxes = work.group_boxes.saturating_add(1);
            if let Some(slot) = inside.get_mut(at) {
                *slot = slot.join(super::groups::span_of(&new.shape, &mut work.group_boxes));
            }
            if let Some(slot) = below.get_mut(at) {
                *slot = true;
            }
        }
    }
    for (i, node) in nodes.doc.iter().enumerate().rev() {
        work.group_boxes = work.group_boxes.saturating_add(1);
        let Some(parent) = node.parent else { continue };
        let span = if node.shape.children.is_empty() {
            extent(node.shape).map_or(Span::Unreadable, Span::Box)
        } else {
            inside.get(i).copied().unwrap_or(Span::Empty).carried(own::local_to_parent(&node.shape.sheet))
        };
        if let Some(slot) = inside.get_mut(parent) {
            *slot = slot.join(span);
        }
        if (changed_own.get(i).copied().unwrap_or(false) || below.get(i).copied().unwrap_or(false))
            && let Some(slot) = below.get_mut(parent)
        {
            *slot = true;
        }
    }
    let mut out = Vec::new();
    for (i, node) in nodes.doc.iter().enumerate() {
        if node.shape.children.is_empty() || !(changed_own.get(i).copied().unwrap_or(false) || below.get(i).copied().unwrap_or(false)) {
            continue;
        }
        // Even an untouched sibling's group-relative output can change when the box of its group changes.
        if file.marked_groups.contains(&node.ord) {
            work.member_positions = true;
            work.member_group_edits.insert((page, node.id));
        }
        // A one-dimensional group has ends and no frame to compare: it is no group the reader rebuilds.
        if node.shape.sheet.cell("BeginX").is_some() {
            continue;
        }
        let (Some(Span::Box(b)), Some(pose)) = (inside.get(i).copied(), own::pose_2d(&node.shape.sheet, &Affine::IDENTITY)) else { continue };
        // A group with a face keeps its frame all the same: the face is written on it, and the reader puts the group back on it (ORG.GROUPS.ODG). A turned or flipped
        // group whose turn has no place in the file is told too, whatever its frame is (the plan keeps the note off a group whose entry keeps its turn).
        if (!frame_is_box(&node.shape.sheet, pose.size, b) || !node.own_turn.is_some_and(PageTurn::is_upright))
            && super::groups::face_of(node.shape, figures.get(&(page_id, node.id)).map(|f| &**f)).is_none()
        {
            out.push(node.id);
        }
    }
    out
}

/// The connectors glued to a group of the page, to the group itself, as `(group, connector)` sorted and with no pair twice (a connector glued by both ends is one): for the
/// groups of the file in `nodes` and the new groups in `new`. One pass over the page's connections.
fn glued_to_groups(doc: &Page, nodes: &Nodes<'_>, new: &[NewShape]) -> Vec<(u32, u32)> {
    let groups: HashSet<u32> = nodes
        .doc
        .iter()
        .filter(|n| !n.shape.children.is_empty())
        .map(|n| n.id)
        .chain(new.iter().filter(|n| !n.shape.children.is_empty()).map(|n| n.shape.id))
        .collect();
    let mut out: Vec<(u32, u32)> = doc.connects.iter().filter(|c| groups.contains(&c.to_sheet)).map(|c| (c.to_sheet, c.from_sheet)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The ordinals of the baseline's modelled shapes the model no longer has.
fn deleted(nodes: &Nodes<'_>) -> Vec<u32> {
    let doc: HashSet<u32> = nodes.doc.iter().map(|n| n.ord).collect();
    let mut out: Vec<u32> = nodes.base.iter().map(|n| n.ord).filter(|o| !doc.contains(o)).collect();
    out.sort_unstable();
    out
}

/// The levels whose shapes the model has in another order than the baseline had them.
fn levels(nodes: &Nodes<'_>) -> Vec<Level> {
    let group = |list: &[Node<'_>]| {
        let mut by_parent: HashMap<u32, Vec<u32>> = HashMap::new();
        for n in list {
            let parent = match n.home {
                Home::Page => 0,
                Home::File(ord) => ord,
                // A member of a new group is in no level of the file's.
                Home::New => continue,
            };
            by_parent.entry(parent).or_default().push(n.ord);
        }
        by_parent
    };
    let (was, now) = (group(&nodes.base), group(&nodes.doc));
    let mut out = Vec::new();
    for (parent, current) in &now {
        let Some(before) = was.get(parent) else { continue };
        let kept: HashSet<u32> = current.iter().copied().collect();
        let before: Vec<u32> = before.iter().copied().filter(|o| kept.contains(o)).collect();
        if before != *current {
            out.push(Level { parent: *parent, was: before, now: current.clone() });
        }
    }
    out.shared_sort_by_key(|l| l.parent);
    out
}

/// What the save changed under the groups of a page, for [`unkept_in_file`].
struct Changes<'a> {
    /// By node: the cells of its pose differ from the file's.
    own: &'a [bool],
    deleted: &'a [u32],
    new: &'a [NewShape],
    /// A shape moved into or out of a group, or a new shape was put into a group of the file.
    moved: bool,
}

/// What the comparison of a page's connections gives: the ends of connectors of the file whose glue the model changed, and the new shapes' own connections.
type GlueChanges = (Vec<GlueEdit>, Vec<Connect>);

/// A shape a connection joins to: the ordinal of its element in the file, or, for a shape the model made, its `ID`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Joined {
    Ord(u32),
    New(u32),
}

/// A connection told by the elements it joins and not by their `ID`s (an `ID` the file and the model number alike and a save may renumber): the connector's ordinal, the cell and part it
/// is from, the shape it joins to, and the cell and part it is to.
type Join = (u32, Option<std::sync::Arc<str>>, Option<u32>, Joined, Option<std::sync::Arc<str>>, Option<u32>);

/// The end of a connector a connection is from: `Some(true)` for the begin (`BeginX`, `BeginY`), `Some(false)` for the end, `None` for any other cell.
pub(crate) fn end_named(from_cell: Option<&str>) -> Option<bool> {
    match from_cell {
        Some("BeginX" | "BeginY") => Some(true),
        Some("EndX" | "EndY") => Some(false),
        _ => None,
    }
}

/// What a connection is glued to, as `ToPart` says it: 3 for the whole shape, 100 and the row for a connection point. Any other part is no glue the file can say.
fn glue_part(to_part: Option<u32>) -> Option<u32> {
    to_part.filter(|part| *part == 3 || *part >= 100)
}

/// The ends of connectors of the file that the model glues otherwise than the file does, and the connections of the new connectors.
///
/// The model's connections that come from a connector the model made are that connector's own, written with it. The others are compared with the file's, **by the elements they join**
/// (the index maps a shape of the model to its element, and the file read again maps the baseline's shapes to theirs), end by end: an end whose connections are the file's is as it was;
/// one that has none now was taken off its shape (a shape the model deleted among them: its connector ends free); one that has one now, other than the file's, is glued to a new
/// place. **Two places for one end** (two rows for the begin that name different shapes or parts) is no glue the file can say and is refused in words. **A group of the file written anew**
/// (`replaced_groups`) is in `new_ids` although the index holds it: its element goes and another is made in its place, so an end glued to it is glued anew, to the new one ( the file's connections are the model's even when only that changed).
///
/// The work is a pass over the model's connections and the file's, each end a look in an index made once, and **counted** in the page's steps.
fn glue_edits(
    doc: &Page,
    base: &Page,
    indexes: (&PageShapes, &PageShapes),
    deleted: &[u32],
    new_ids: &HashSet<u32>,
    work: &mut WriteWork,
) -> Result<GlueChanges, WriteError> {
    let starved = |held: usize| WriteError::Limit { what: "memory for the connections of a page", max: held as u64 };
    work.charge_steps(doc.connects.len())?;
    let new_connects: Vec<Connect> = doc.connects.iter().filter(|c| new_ids.contains(&c.from_sheet)).cloned().collect();
    let mine: Vec<&Connect> = doc.connects.iter().filter(|c| !new_ids.contains(&c.from_sheet)).collect();
    let onto_new = mine.iter().any(|c| new_ids.contains(&c.to_sheet));
    if !onto_new && mine.len() == base.connects.len() && mine.iter().zip(base.connects.iter()).all(|(a, b)| *a == b) {
        return Ok((Vec::new(), new_connects));
    }
    work.charge_steps(mine.len().saturating_add(base.connects.len()).saturating_mul(2))?;
    let (held, fresh) = indexes;
    // The model's connections, with the `ID` of the shape each joins to.
    let mut now: Vec<(Join, u32)> = Vec::new();
    now.try_reserve_exact(mine.len()).map_err(|_| starved(mine.len()))?;
    for c in &mine {
        let Some(from) = held.ordinal(c.from_sheet) else {
            return Err(WriteError::Unsupported("a connection from a shape the file does not hold"));
        };
        let to = match held.ordinal(c.to_sheet).filter(|_| !new_ids.contains(&c.to_sheet)) {
            Some(ord) => Joined::Ord(ord),
            None if new_ids.contains(&c.to_sheet) => Joined::New(c.to_sheet),
            None => return Err(WriteError::Unsupported("a connection to a shape the file does not hold")),
        };
        now.push(((from, c.from_cell.clone(), c.from_part, to, c.to_cell.clone(), c.to_part), c.to_sheet));
    }
    // The file's: the connections whose two shapes the reader models (every one the reader made).
    let mut before: HashSet<Join> = HashSet::new();
    before.try_reserve(base.connects.len()).map_err(|_| starved(base.connects.len()))?;
    for c in base.connects.iter() {
        if let (Some(from), Some(to)) = (fresh.ordinal(c.from_sheet), fresh.ordinal(c.to_sheet)) {
            before.insert((from, c.from_cell.clone(), c.from_part, Joined::Ord(to), c.to_cell.clone(), c.to_part));
        }
    }
    let kept: HashSet<&Join> = now.iter().map(|(join, _)| join).collect();
    let dead: HashSet<u32> = deleted.iter().copied().collect();
    // The ends a connection was lost from or gained on, by the connector's ordinal and the end (the begin first): a connector the model deleted has nothing to write.
    let mut touched: std::collections::BTreeSet<(u32, bool)> = std::collections::BTreeSet::new();
    let unknown = || WriteError::Unsupported("a connection of a kind the writer does not know");
    for join in before.iter().filter(|join| !kept.contains(join)) {
        if !dead.contains(&join.0) {
            touched.insert((join.0, end_named(join.1.as_deref()).ok_or_else(unknown)?));
        }
    }
    for (join, _) in now.iter().filter(|(join, _)| !before.contains(join)) {
        touched.insert((join.0, end_named(join.1.as_deref()).ok_or_else(unknown)?));
    }
    // What each end is glued to, in the file and in the model, by the connector's ordinal and the end. An end the file glues to two places is the reader's to have read once.
    let mut glued_now: HashMap<(u32, bool), (Joined, u32, u32)> = HashMap::new();
    glued_now.try_reserve(touched.len()).map_err(|_| starved(touched.len()))?;
    for (join, id) in &now {
        let Some(start) = end_named(join.1.as_deref()) else { continue };
        if !touched.contains(&(join.0, start)) {
            continue;
        }
        let part = glue_part(join.5).ok_or_else(unknown)?;
        let here = (join.3, part, *id);
        if glued_now.insert((join.0, start), here).is_some_and(|earlier| (earlier.0, earlier.1) != (here.0, here.1)) {
            return Err(WriteError::Unsupported("a connector end glued to two places (the file says one shape and one point for an end)"));
        }
    }
    let mut glued_before: HashMap<(u32, bool), (Joined, u32)> = HashMap::new();
    glued_before.try_reserve(touched.len()).map_err(|_| starved(touched.len()))?;
    for join in &before {
        let Some(start) = end_named(join.1.as_deref()) else { continue };
        if touched.contains(&(join.0, start))
            && let Some(part) = glue_part(join.5)
        {
            glued_before.entry((join.0, start)).or_insert((join.3, part));
        }
    }
    let mut out = Vec::new();
    out.try_reserve_exact(touched.len()).map_err(|_| starved(touched.len()))?;
    for (ord, start) in touched {
        match glued_now.get(&(ord, start)) {
            None => out.push(GlueEdit { ord, start, to: None }),
            Some(&(joined, part, target)) => {
                if glued_before.get(&(ord, start)) == Some(&(joined, part)) {
                    // The same shape and part: only a spelling of the connection changed.
                    continue;
                }
                // (A shape the model made is named, and its points numbered, as for a new connector's end: the writer has made it by then.)
                out.push(GlueEdit { ord, start, to: Some(GlueTo { target, part, at: joined }) });
            }
        }
    }
    // A connector's begin before its end, as a new connector's ends are named.
    out.sort_unstable_by_key(|e| (e.ord, !e.start));
    Ok((out, new_connects))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use diacraft_doc::{Cell, CellName, Document, Sheet, Value};

    use super::*;

    fn sheet(cells: &[(&str, Cell)]) -> Sheet {
        let mut sheet = Sheet::default();
        for (name, cell) in cells {
            sheet.cells.insert(CellName::new(name), cell.clone());
        }
        sheet
    }

    fn number(n: f64) -> Cell {
        Cell::constant(Value::from_number(n).unwrap_or_else(|| Value::from_text("0")))
    }

    #[test]
    fn a_length_is_off_by_rounding_only_when_both_are_finite_and_near() {
        assert!(rounded(1.0, 1.0 + 5e-10));
        assert!(!rounded(1.0, 1.001));
        assert!(rounded(1e7, 1e7 + 5e-3), "a large length is held to a part of its size");
        assert!(!rounded(1.0, f64::INFINITY));
        assert!(!rounded(f64::NAN, 1.0));
    }

    #[test]
    fn the_page_unit_is_the_unit_its_width_cell_was_read_in() {
        let page = |unit: Option<&str>| {
            let mut page = Page::new(0, "p");
            let cell = Cell { unit: unit.map(Arc::from), ..Cell::new() };
            Arc::make_mut(&mut page.sheet).cells.insert(CellName::new("PageWidth"), cell);
            page
        };
        let units =
            [(Some("MM"), LenUnit::Mm), (Some("IN"), LenUnit::In), (Some("PT"), LenUnit::Pt), (Some("P"), LenUnit::Pc), (Some("CM"), LenUnit::Cm)];
        for (unit, expected) in units {
            assert_eq!(page_unit(&page(unit)), expected, "{unit:?}");
        }
        assert_eq!(page_unit(&page(None)), LenUnit::Cm);
        assert_eq!(page_unit(&Page::new(0, "no width")), LenUnit::Cm, "a page with no width cell");
    }

    #[test]
    fn a_recalculation_of_a_page_s_or_the_document_s_sheet_is_no_edit_and_a_changed_formula_or_constant_is() {
        // L10: a cell with a formula is the same whatever the calculation made of it (its cached value); one without is the same by value.
        let formula = |f: &str, v: &str| Cell::read(Some(f), Some(v), None, None, &mut 1_000);
        let page = |cell: Cell| {
            let mut page = Page::new(0, "p");
            Arc::make_mut(&mut page.sheet).cells.insert(CellName::new("PageScale"), cell);
            page
        };
        let (mut steps, base) = (0u64, page(formula("Width*2", "2")));
        assert!(page_same(&page(formula("Width*2", "9")), &base, &mut steps), "another cached value of the same formula");
        assert!(steps > 0, "what is compared is counted");
        assert!(!page_same(&page(formula("Width*3", "2")), &base, &mut steps), "another formula");
        assert!(!page_same(&page(number(2.0)), &base, &mut steps), "a formula taken away");
        assert!(page_same(&page(number(2.0)), &page(number(2.0)), &mut steps));
        assert!(!page_same(&page(number(3.0)), &page(number(2.0)), &mut steps), "a constant is the same only by its value");
        assert!(page_same(&page(Cell::constant(Value::from_text("2.0"))), &page(number(2.0)), &mut steps), "the same number written another way");
        // The document's sheet the same way.
        let doc = |cell: Cell| {
            let mut doc = Document::empty();
            Arc::make_mut(&mut doc.sheet).cells.insert(CellName::new("DocLangID"), cell);
            doc
        };
        assert!(own::sheet_same(&doc(formula("1+1", "2")).sheet, &doc(formula("1+1", "3")).sheet, &mut steps));
        assert!(!own::sheet_same(&doc(formula("1+2", "2")).sheet, &doc(formula("1+1", "2")).sheet, &mut steps));
        assert!(!own::sheet_same(&doc(number(2.0)).sheet, &doc(number(3.0)).sheet, &mut steps));
        // In a package the document's own cells are carried by DiaCraft's document file: no refusal of a save.
        assert!(document_same(&doc(number(2.0)), &doc(number(3.0)), false, &[], &mut steps, false));
        // A flat drawing has no document file: its cells are compared, a change of them is refused.
        assert!(document_same(&doc(formula("1+1", "2")), &doc(formula("1+1", "3")), true, &[], &mut steps, false));
        assert!(!document_same(&doc(formula("1+2", "2")), &doc(formula("1+1", "2")), true, &[], &mut steps, false));
        assert!(!document_same(&doc(number(2.0)), &doc(number(3.0)), true, &[], &mut steps, false));
    }

    #[test]
    fn a_pose_is_the_same_by_value_or_by_number_and_by_every_cell() {
        let pose = |x: Cell, y: Cell| sheet(&[("PinX", x), ("PinY", y)]);
        let a = pose(number(1.0), number(2.0));
        assert!(pose_cells_same(&a, &a.clone()), "a sheet is the same as itself");
        assert!(pose_cells_same(&Sheet::default(), &Sheet::default()), "no pose cell in either");
        // The same number written another way is the same pose; another number is not, in either cell.
        let text = |t: &str| Cell::constant(Value::from_text(t));
        assert!(pose_cells_same(&a, &pose(text("1.0"), number(2.0))));
        assert!(pose_cells_same(&a, &pose(number(1.0), text("2.00"))));
        assert!(!pose_cells_same(&a, &pose(number(1.5), number(2.0))));
        assert!(!pose_cells_same(&a, &pose(number(1.0), number(2.5))));
        // A cell in one and not in the other, either way round.
        assert!(!pose_cells_same(&a, &sheet(&[("PinX", number(1.0))])));
        assert!(!pose_cells_same(&sheet(&[("PinX", number(1.0))]), &a));
        // A cell that is not a pose cell is no part of the comparison.
        assert!(pose_cells_same(&sheet(&[("Fill", number(1.0))]), &sheet(&[("Fill", number(2.0))])));
        // The same value under another formula is another pose.
        let formula = |f: &str| Cell::read(Some(f), Some("1"), None, None, &mut 1_000);
        assert!(pose_cells_same(&sheet(&[("PinX", formula("Width*0.5"))]), &sheet(&[("PinX", formula("Width*0.5"))])));
        assert!(!pose_cells_same(&sheet(&[("PinX", formula("Width*0.5"))]), &sheet(&[("PinX", formula("Width*0.25"))])));
    }

    /// A style sheet `id` holding `cells`, whose line link is `line` and fill link `fill`.
    fn style(id: u32, line: Option<u32>, fill: Option<u32>, cells: &[(&str, f64)]) -> Arc<diacraft_doc::Style> {
        let cells: Vec<(&str, Cell)> = cells.iter().map(|(n, v)| (*n, number(*v))).collect();
        let mut sheet = sheet(&cells);
        sheet.links.line = line;
        sheet.links.fill = fill;
        Arc::new(diacraft_doc::Style { id, sheet: Arc::new(sheet), ..diacraft_doc::Style::default() })
    }

    #[test]
    fn a_line_cell_is_found_through_the_line_links_and_a_fill_cell_through_the_fill_links() {
        let mut document = Document::empty();
        for s in [
            style(0, None, None, &[("LineWeight", 0.01), ("FillPattern", 1.0)]),
            style(5, Some(6), Some(7), &[]),
            style(6, Some(0), Some(0), &[("LineWeight", 0.03)]),
            style(7, Some(0), Some(0), &[("FillPattern", 2.0)]),
            style(8, Some(9), Some(9), &[]),
            style(9, Some(8), Some(8), &[]),
        ] {
            document.styles.push(s);
        }
        let fills = Fills::new(&document);
        let mut on = sheet(&[]);
        on.links.line = Some(5);
        on.links.fill = Some(5);
        let mut steps = 0u64;
        // The weight is the line chain's (5, then 6), the pattern the fill chain's (5, then 7): the two chains are not one.
        assert_eq!(fills.line_number(&on, "LineWeight", &mut steps), Some(0.03));
        assert_eq!(fills.number(&on, "FillPattern", &mut steps), Some(2.0));
        assert_eq!(fills.line_number(&on, "FillPattern", &mut steps), Some(1.0), "the root holds it, at the end of the line chain");
        assert_eq!(fills.number(&on, "LineWeight", &mut steps), Some(0.01), "and the weight at the end of the fill chain");
        // No sheet in the chain holds it; the root is where a chain ends; a link to no sheet ends it.
        assert_eq!(fills.line_number(&on, "BeginArrow", &mut steps), None);
        let mut unlinked = sheet(&[]);
        unlinked.links.line = Some(99);
        assert_eq!(fills.line_number(&unlinked, "LineWeight", &mut steps), None);
        // No link is the root's.
        assert_eq!(fills.line_number(&sheet(&[]), "LineWeight", &mut steps), Some(0.01));
        // A chain that goes round is followed to the cap, and no further.
        let mut round = sheet(&[]);
        round.links.line = Some(8);
        let mut counted = 0u64;
        assert_eq!(fills.line_number(&round, "LineWeight", &mut counted), None);
        assert_eq!(counted, MOST_STYLE_STEPS as u64);
    }

    #[test]
    fn a_palette_index_is_the_colour_the_document_names_by_it() {
        let document = Document::empty();
        let fills = Fills::new(&document);
        let named = fills.palette(0);
        assert!(named.is_some(), "the fixed palette names index 0");
        // The schema's colour is `#` and six hexadecimal digits (`Rgba::hex` gives the six, in capitals, and no hash): the palette hands the writer what it writes.
        let colour = document.color(0).unwrap();
        assert_eq!(named, Some(format!("#{:02x}{:02x}{:02x}", colour.r, colour.g, colour.b)));
        assert!(named.as_deref().is_some_and(|n| n.len() == 7 && n.starts_with('#')));
        assert_eq!(fills.palette(1_000_000), None, "an index no table holds");
    }
}
