//! Shapes: the second pass over a page's cells, children before their parents, makes each vertex a [`Shape`] of the model.
//!
//! * **Its frame**: `Type` `Group` when it has members (child vertices or connectors), else `Shape`; the `ID` the first pass gave it and no name; `Width` and `Height`
//!   0.01 inch to the px, `LocPinX` and `LocPinY` the formulas `Width*0.5` and `Height*0.5`, `PinX` and `PinY` the centre of its box (the page's, with its y flipped, or its group's
//!   frame, [`groups`](super::groups)); `Angle` −`rotation` (less its group's), `FlipX` and `FlipY` when set, and for a group neither (its outline is mirrored).
//! * **Its look**: [`fill`](super::fill) (fill, line, shadow), [`outlines`](super::outlines) (the `Geometry` sections and the corner), [`protect`](super::protect) (the locks).
//! * **A turned annotation** (S-R57): a library shape whose row says `turns` and whose `direction` is `south`, `west` or `north` has its frame turned by it ([`Turned`]): its sides
//!   are swapped for `south` and `north`, `Angle` is the turn and the file's `rotation` together, the flips change places for those two, and the direction is kept in `User.drawio_turned`. The
//!   cell's box stays where it is: the pin is the middle of it.
//! * **A hidden cell** (`visible="0"`) is kept hidden: `NoShow` 1 on each of its sections and `HideText` 1, unless it is a child of a container that was folded.
//! * **A stand-in** (S-R13): a shape the table does not name is the box, counted by its name (`drawio_shape_approximated`), with the name kept in a `User` row `drawio_shape` and the
//!   icon it names (`resIcon`, `prIcon`, `grIcon`) in `drawio_icon`, with the key it came from in `drawio_icon_key` (M-KEEP). A block arrow keeps its `direction`, `dy` and `notch` too
//!   (`library::ARROW_VALUES_ROW`), and a BPMN or C4 shape the values that drew it (`library::VALUES_ROW`).
//! * The effects that have no place (`glass`, `sketch`, `comic`, `rough`) are counted, one for each a cell turns on, and the shape is drawn plain.
//! * **A picture** (M-IMAGE, [`images`](super::images)): a `shape=image` is a `Foreign` shape, and an `image` on another shape makes it a group of itself and the picture.
//!
//! Each shape is charged to the model after it is made, by what its sheet holds, before the next is begun: the read goes past its budget of memory by one shape at the most.

use std::sync::Arc;

use diacraft_doc::{Links, Shape, ShapeList, ShapeType, Sheet};

use super::fill::{self, Opts};
use super::groups::{self, Frame};
use super::kit::{self, angle, length, plain, put, round9, text};
use super::library::{self, MARK_MASTER, MARK_POINTS, MARK_STANDARD_POINTS, MARK_TEXT, MARK_TEXT_INSIDE, MARK_TEXT_OWN, TURNED_ROW};
use super::outlines::{self, Box2, Ctx, Family, Marks};
use super::points::{self, Added};
use super::text::{self, Block, TextIn, Turn};
use super::walk::Place;
use super::{Builder, PageFacts, ShapeOut, cost, data, images, protect, stencil};
use crate::cells::{Cell, CellId};
use crate::decode::keep_char;
use crate::error::DrawioError;
use crate::geom::PX_PER_IN;
use crate::report::{Reading, Unit};
use crate::style::{Direction, Key, Paints, Style};

/// What a shape is made from.
pub(super) struct Input<'a> {
    pub(super) cell: &'a Cell,
    /// The cell's place in the page's list.
    pub(super) cid: CellId,
    pub(super) style: &'a Style,
    pub(super) paints: Paints,
    pub(super) place: Place,
    /// The group whose frame the shape is measured in, with its box and turn; `None` for a shape on the page.
    pub(super) parent: Option<Frame>,
    /// The members the shape holds, built already.
    pub(super) members: Vec<Arc<Shape>>,
    /// Whether any child of the shape is a connector: a connector is a member, so the shape is a group.
    pub(super) connectors: bool,
    /// The connection points the connectors of the page add to the shape, for the fixed ends that name a place it has no row at.
    pub(super) added: Vec<Added>,
}

/// Every shape is linked to the root style, as the shapes of real files are, so that the look it does not set is read from it (a shape with no link reads none).
pub(super) const ROOT_LINKS: Links = Links { line: Some(0), fill: Some(0), text: Some(0) };

/// The most characters of a shape's name that a `User` row keeps.
const KEPT_NAME_CHARS: usize = 256;

/// What the writing of one shape's cells shares.
struct Cx<'a> {
    cell: &'a Cell,
    style: &'a Style,
    paints: Paints,
    place: Place,
    parent: Option<Frame>,
    page: &'a PageFacts<'a>,
    group: bool,
    hidden: bool,
    /// How `direction` turns the shape's frame, for the one kind of shape that is turned so.
    turned: Option<Turned>,
}

impl Cx<'_> {
    /// The cell's size in px as its frame has it: its box, with the sides swapped for a frame turned a quarter.
    fn frame_px(&self) -> (f64, f64) {
        let (w, h) = (self.place.rect.width, self.place.rect.height);
        self.turned.map_or((w, h), |turned| turned.size((w, h)))
    }

    /// The flips the frame holds: the file's `flipH` and `flipV`, changed about for a frame turned a quarter; none for a group, whose outline is mirrored.
    fn flips(&self) -> (bool, bool) {
        if self.group {
            return (false, false);
        }
        let file = (self.style.flag(Key::FlipH), self.style.flag(Key::FlipV));
        self.turned.map_or(file, |turned| turned.flips(file))
    }

    /// The direction that turns the shape's outline inside its box: none for a shape whose frame is turned, which is built in the turned frame.
    fn direction(&self) -> Direction {
        if self.turned.is_some() { Direction::East } else { self.style.direction() }
    }
}

/// How the `direction` of an annotation that opens as its master turns its frame: a number of quarter turns clockwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Turned {
    /// 1 for `south`, 2 for `west`, 3 for `north`.
    quarters: u8,
}

impl Turned {
    /// How the style of a vertex turns its frame: `Some` for a shape the key table draws by a row that `turns` whose `direction` is one of the three that turn, a vertex with no member and
    /// no picture (`group`); `None` for every other shape and for a `direction` that turns nothing (a word that is none of the four reads as `east`, S-R5).
    pub(super) fn of(style: &Style, group: bool) -> Option<Turned> {
        let quarters = match style.direction() {
            Direction::East => return None,
            Direction::South => 1,
            Direction::West => 2,
            Direction::North => 3,
        };
        // A name that has no such row is left at once: this runs for each end of a connector too.
        library::find(style.text(Key::Shape)?, icon_of(style).map(|(_, icon)| icon)).filter(|row| row.turns())?;
        library_row(style, group).filter(|row| row.kind == library::Kind::Master && row.turns())?;
        Some(Turned { quarters })
    }

    /// The frame's size for the cell's `(w, h)`: the sides change places for a quarter turn or three.
    pub(super) fn size(self, (w, h): (f64, f64)) -> (f64, f64) {
        if self.quarters % 2 == 1 { (h, w) } else { (w, h) }
    }

    /// The frame's flips `(FlipX, FlipY)` for the file's `(flipH, flipV)`: draw.io changes them about for a quarter turn or three, mirrors, and then turns.
    pub(super) fn flips(self, (h, v): (bool, bool)) -> (bool, bool) {
        if self.quarters % 2 == 1 { (v, h) } else { (h, v) }
    }

    /// The turn in degrees, clockwise on the page.
    pub(super) fn degrees(self) -> f64 {
        f64::from(self.quarters) * 90.0
    }

    /// The quarter turns clockwise.
    pub(super) fn quarters(self) -> u8 {
        self.quarters
    }

    /// The word of the file's `direction` that this is, as `User.drawio_turned` keeps it.
    fn word(self) -> &'static str {
        match self.quarters {
            1 => "south",
            2 => "west",
            _ => "north",
        }
    }
}

/// An angle in degrees held to above −180 and up to 180, the way a frame's `Angle` is held when a direction turns it.
fn held(degrees: f64) -> f64 {
    let turn = degrees.rem_euclid(360.0);
    if turn > 180.0 { turn - 360.0 } else { turn }
}

/// `text` as a `User` row keeps it: at most [`KEPT_NAME_CHARS`] characters, none that XML cannot hold.
fn kept(text: &str) -> String {
    text.chars().take(KEPT_NAME_CHARS).filter(|c| keep_char(*c)).collect()
}

/// The icon a style names by `resIcon`, `prIcon` or `grIcon`, with the key that names it.
fn icon_of(style: &Style) -> Option<(Key, &str)> {
    [Key::ResIcon, Key::PrIcon, Key::GrIcon].into_iter().find_map(|key| style.text(key).map(|icon| (key, icon)))
}

/// Keeps the draw.io name of a library shape beside its cells (M-KEEP): `User.drawio_shape`, and the icon that names it with the key that held it.
fn keep_names(sheet: &mut Sheet, style: &Style) {
    let Some(name) = style.text(Key::Shape) else { return };
    kit::user_row(sheet, "drawio_shape", &kept(name));
    if let Some((key, icon)) = icon_of(style) {
        kit::user_row(sheet, "drawio_icon", &kept(icon));
        kit::user_row(sheet, "drawio_icon_key", key.name());
    }
}

/// The row of the key table that the vertex of `style` is drawn by, or `None` (S-R50): its shape, with the icon it names if any, has a row whose condition the
/// style's values meet (a row with none asks that `direction` not turn the shape inside its box), and the cell holds no member (`group`) and no picture.
fn library_row(style: &Style, group: bool) -> Option<&'static library::Row> {
    if group || style.text(Key::Image).is_some() {
        return None;
    }
    library::choose(style.text(Key::Shape)?, icon_of(style).map(|(_, icon)| icon), |name| library_value(style, name))
}

/// What the style of a library shape gives the key `name`, of those that choose its master or draw it (`direction`, `dy`, `notch`, `outline`, `symbol`, `bpmnShapeType`).
fn library_value<'s>(style: &'s Style, name: &str) -> Option<&'s str> {
    match name {
        // As the reader reads it: a word that is none of the four turns nothing.
        "direction" => style.text(Key::Direction),
        // The older form of a BPMN gateway is chosen by `outline=none`: the word is a value of its own.
        "outline" => style.written_value(name),
        _ => style.own_value(name),
    }
}

/// What a box keeps of the key `name` for the save: as [`library_value`], but a `none` as it was written.
fn box_value<'s>(style: &'s Style, name: &str) -> Option<&'s str> {
    match name {
        "direction" => style.text(Key::Direction),
        _ => style.written_value(name),
    }
}

/// The `figure` row that draws the vertex of `style`, and the family of the outline of it names. The reader draws such a vertex as that family throughout: its
/// outline, and the outline a connector's end is moved to.
pub(super) fn figure_of(style: &Style, group: bool) -> Option<(&'static library::Row, Family)> {
    // A name with no `figure` row is left at once: this runs for each end of a connector too, and a name whose master the style's values choose costs a walk of the style.
    library::find(style.text(Key::Shape)?, icon_of(style).map(|(_, icon)| icon)).filter(|row| row.kind == library::Kind::Figure)?;
    let row = library_row(style, group).filter(|row| row.kind == library::Kind::Figure)?;
    let family = Family::of(Some(row.target));
    (family != Family::Stand).then_some((row, family))
}

impl Builder {
    /// Makes the shape of `input` (M-GEO, M-FILL, M-PROTECT), charges it and its place to the model, and gives it.
    pub(super) fn make_shape(&mut self, reading: &mut Reading<'_>, input: Input<'_>, page: &PageFacts<'_>) -> Result<Arc<Shape>, DrawioError> {
        let Input { cell, cid, style, paints, place, parent, mut members, connectors, added } = input;
        let inner = !members.is_empty() || connectors;
        let picture = images::plan(self, reading, cell, style, page.defs)?;
        // A picture shape that holds nothing is the picture itself; any other cell with a picture is a group of itself and the picture.
        let whole = picture.is_some() && !inner && Family::of(style.text(Key::Shape)) == Family::Image;
        let group = inner || (picture.is_some() && !whole);
        let hidden = page.hidden_sole_layer || (!cell.visible && !place.shown);
        let turned = Turned::of(style, group);
        let cx = Cx { cell, style, paints, place, parent, page, group, hidden, turned };
        let mut out = ShapeOut {
            id: place.id,
            sheet: Sheet { links: ROOT_LINKS, ..Sheet::default() },
            text: None,
            foreign: None,
            props: data::Props::default(),
        };
        self.frame(&mut out.sheet, &cx)?;
        if page.layered {
            put(&mut out.sheet.cells, "LayerMember", text(&place.layer.to_string()));
        }
        self.look(reading, &mut out.sheet, &cx)?;
        self.connection_points(reading, &mut out.sheet, &cx, &added)?;
        protect::write(&mut out.sheet, style);
        if hidden {
            put(&mut out.sheet.cells, "HideText", plain(1.0));
        }
        self.count_effects(style);
        // The data, then the picture, whose address joins the data's link, and the text, whose fields read the rows the data made.
        data::write(self, reading, &mut out, page, (cell, cid))?;
        if let Some(picture) = picture {
            let size = (round9(place.rect.width / PX_PER_IN), round9(place.rect.height / PX_PER_IN));
            let how = images::Placing { whole, hidden, layer: page.layered.then_some(place.layer) };
            images::apply(self, reading, &mut out, picture, style, size, how, &mut members)?;
        }
        self.write_text(reading, &mut out, page, &cx, cid)?;
        // A text a cell holds says `STR`, as every cell the engine writes does (a program that reads the unit takes a text with none for a number).
        out.sheet.fit_string_units();
        let (bytes, items) = cost::sheet(&out.sheet);
        reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
        let paid = std::mem::take(&mut self.paid);
        self.tally.charge(bytes.saturating_sub(paid).saturating_add(cost::shape(members.len())))?;
        self.let_go(&mut out.sheet, bytes, false)?;
        let kind = match (&out.foreign, group) {
            (Some(_), _) => ShapeType::Foreign,
            (None, true) => ShapeType::Group,
            (None, false) => ShapeType::Shape,
        };
        Ok(Arc::new(Shape {
            kind,
            sheet: Arc::new(out.sheet),
            text: out.text,
            foreign: out.foreign,
            children: ShapeList::from_vec(members),
            ..Shape::new(out.id)
        }))
    }

    /// The text of the shape (M-TEXT): its own box is the text block, or the header of a swimlane.
    fn write_text(
        &mut self,
        reading: &mut Reading<'_>,
        out: &mut ShapeOut,
        page: &PageFacts<'_>,
        cx: &Cx<'_>,
        cid: CellId,
    ) -> Result<(), DrawioError> {
        let rect = cx.place.rect;
        let header = (Family::of(cx.style.text(Key::Shape)) == Family::Swimlane).then(|| cx.style.header_size());
        // The label is placed in the cell's box, in the frame the box is turned and mirrored into.
        let turn = Turn { quarters: cx.turned.map_or(0, Turned::quarters), flip: cx.flips() };
        let block = Block::Own { w: round9(rect.width / PX_PER_IN), h: round9(rect.height / PX_PER_IN), header, turn };
        text::write(self, reading, out, page, TextIn { cell: cx.cell, cid, style: cx.style, paints: &cx.paints, block, own: true })
    }

    /// The `Connection` section: the four standard rows, or a row for each point of `points`, or none, and the rows the connectors add. A shape of more rows than the model's budget
    /// has room for is refused before its rows are made.
    fn connection_points(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, cx: &Cx<'_>, added: &[Added]) -> Result<(), DrawioError> {
        let base = stencil::base(self, reading, cx.style, cx.cell.connectable)?;
        let rows = base.count().saturating_add(added.len());
        if rows == 0 {
            return Ok(());
        }
        // A `points` list is read in one pass over its text, which is charged; its rows are checked against the budget before they are made.
        let text_len = cx.style.text(Key::Points).map_or(0, str::len);
        reading.charge(Unit::StyleBytes, u64::try_from(text_len).unwrap_or(u64::MAX))?;
        if !self.tally.fits(rows.saturating_mul(cost::POINT_ROW_BYTES)) {
            return Err(DrawioError::too_much_memory(self.tally.max()));
        }
        let (frame_w, frame_h) = cx.frame_px();
        let (w, h) = (round9(frame_w / PX_PER_IN), round9(frame_h / PX_PER_IN));
        if let Some(section) = points::section(&mut self.forms(), &base, added, w, h)? {
            sheet.sections.push(section);
        }
        Ok(())
    }

    /// The frame cells: the size, the pin and the turn.
    fn frame(&mut self, sheet: &mut Sheet, cx: &Cx<'_>) -> Result<(), DrawioError> {
        let rect = cx.place.rect;
        let (frame_w, frame_h) = cx.frame_px();
        let (w, h) = (round9(frame_w / PX_PER_IN), round9(frame_h / PX_PER_IN));
        let (x, y) = match &cx.parent {
            Some(group) => groups::member_pin(group, &rect),
            None => groups::page_pin(cx.page.layout.origin, cx.page.layout.height, &rect),
        };
        put(&mut sheet.cells, "Width", length(w));
        put(&mut sheet.cells, "Height", length(h));
        put(&mut sheet.cells, "LocPinX", self.forms().length("Width*0.5", w * 0.5)?);
        put(&mut sheet.cells, "LocPinY", self.forms().length("Height*0.5", h * 0.5)?);
        put(&mut sheet.cells, "PinX", length(x));
        put(&mut sheet.cells, "PinY", length(y));
        // A member's turn is its own less its group's; a turn the other way on the model's y-up page.
        let turn = cx.place.rotation - cx.parent.map_or(0.0, |g| g.rotation);
        match cx.turned {
            // The direction's turn is added to the file's, and `Angle` is held as a turned frame's is.
            Some(turned) => {
                let total = held(-(turn + turned.degrees()));
                if total != 0.0 && total.is_finite() {
                    put(&mut sheet.cells, "Angle", angle(total.to_radians()));
                }
            }
            None if turn != 0.0 && turn.is_finite() => put(&mut sheet.cells, "Angle", angle((-turn).to_radians())),
            None => {}
        }
        // A group's flips are in its outline.
        let (flip_x, flip_y) = cx.flips();
        for (on, name) in [(flip_x, "FlipX"), (flip_y, "FlipY")] {
            if on {
                put(&mut sheet.cells, name, plain(1.0));
            }
        }
        Ok(())
    }

    /// Fill, line and shadow, the outline and the corner of the shape (M-GEO, M-FILL).
    fn look(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, cx: &Cx<'_>) -> Result<(), DrawioError> {
        let style = cx.style;
        // A library shape that a `figure` row of the key table draws is that outline, and no stand-in.
        let figure = figure_of(style, cx.group);
        let family = figure.map_or_else(|| stencil::family(self, style), |(_, family)| family);
        let look = fill::write(sheet, style, &cx.paints, Opts { page_shadow: cx.page.shadow, dot: family == Family::Waypoint });
        let (frame_w, frame_h) = cx.frame_px();
        let (w_in, h_in) = (round9(frame_w / PX_PER_IN), round9(frame_h / PX_PER_IN));
        let (paths, drawn_as) = self.paths(reading, cx, family, look)?;
        if paths.is_empty() {
            return Ok(());
        }
        let marks = Marks { no_fill: !look.fill, no_line: !look.line, hidden: cx.hidden };
        let size = Box2 { w: w_in, h: h_in, quarter: matches!(cx.direction(), Direction::South | Direction::North) };
        sheet.sections.extend(outlines::sections(&mut self.forms(), &paths, size, marks)?);
        if let Some(rounding) = outlines::rounding(&mut self.forms(), drawn_as, style, w_in, h_in)? {
            put(&mut sheet.cells, "Rounding", rounding);
        }
        if family == Family::Stand {
            self.stand_in(sheet, cx);
        } else if let Some((row, _)) = figure {
            // Drawn, and saved back under its name.
            self.drawn.add(row.key);
            keep_names(sheet, style);
        }
        Ok(())
    }

    /// The paths of the shape: the table's for its name or its stencil's (M-STENCIL), the box for a stand-in, a picture's frame and a stencil that cannot be drawn; none for a group that draws nothing, which has
    /// no `Geometry` section. A swimlane whose body has a colour of its own loses it, and says so. Beside them, the family whose corners the outline has: a
    /// stencil that cannot be drawn is the default shape (S-R14), which `rounded=1` rounds as a stand-in's box.
    fn paths(
        &mut self,
        reading: &mut Reading<'_>,
        cx: &Cx<'_>,
        family: Family,
        look: fill::Look,
    ) -> Result<(Vec<outlines::Path>, Family), DrawioError> {
        let style = cx.style;
        let (frame_w, frame_h) = cx.frame_px();
        let body_filled = family == Family::Swimlane && cx.paints.swimlane_fill.is_some() && cx.paints.swimlane_fill == cx.paints.fill;
        if family == Family::Swimlane && cx.paints.swimlane_fill.is_some() && !body_filled {
            let label = &self.label;
            reading.note_lazy(super::warn::SWIMLANE_FILL_DROPPED, || crate::report::page_case(label, &cx.cell.id));
        }
        let ctx = Ctx { style, w: frame_w, h: frame_h, direction: cx.direction(), body_filled };
        let flip = if cx.group { (style.flag(Key::FlipH), style.flag(Key::FlipV)) } else { (false, false) };
        let drawn = if family == Family::Stencil { stencil::outline(self, reading, cx.cell, &ctx, flip)? } else { None };
        let drawn_as = if family == Family::Stencil && drawn.is_none() { Family::Stand } else { family };
        let paths = drawn.unwrap_or_else(|| outlines::paths(family, &ctx, flip));
        // A group whose style removes fill and line draws nothing: it has no Geometry section.
        if cx.group && family == Family::Box && !look.fill && !look.line {
            return Ok((Vec::new(), drawn_as));
        }
        Ok((paths, drawn_as))
    }

    /// Keeps the name of a stand-in beside it (M-KEEP) and counts it (S-R13). A library shape that has a `master` row of the key table ([`library`]) and meets S-R50's conditions is marked
    /// for the engine's step after the read, which makes it an instance of the row's master (S-R50): it is counted as drawn, not as a stand-in, and keeps the same `User` rows, with the
    /// marks that step reads (transient: it removes them).
    fn stand_in(&mut self, sheet: &mut Sheet, cx: &Cx<'_>) {
        let style = cx.style;
        let Some(name) = style.text(Key::Shape) else { return };
        let mapped = library_row(style, cx.group).filter(|row| row.kind == library::Kind::Master);
        match mapped {
            Some(row) => self.drawn.add(row.key),
            None => self.approx.add(name),
        }
        keep_names(sheet, style);
        // A frame turned by `direction` keeps the word, so that a save says it again.
        if let Some(turned) = cx.turned {
            kit::user_row(sheet, TURNED_ROW, turned.word());
        }
        // What a save needs of the style beside the name: of a block arrow, a BPMN or a C4 shape that stays a box, what drew it; of one drawn as a master, the word that chose it where
        // several would have.
        let kept = match mapped {
            Some(row) => row.kept_values(|key| library_value(style, key)).map(|values| (library::VALUES_ROW, values)),
            None => library::arrow_values(name, |key| library_value(style, key))
                .map(|values| (library::ARROW_VALUES_ROW, values))
                .or_else(|| library::box_values(name, |key| box_value(style, key)).map(|values| (library::VALUES_ROW, values))),
        };
        if let Some((row, values)) = kept {
            kit::user_row(sheet, row, &values);
        }
        if let Some(row) = mapped {
            kit::user_row(sheet, MARK_MASTER, row.target);
            let rows = match points::Base::of(style, cx.cell.connectable) {
                points::Base::Standard => MARK_STANDARD_POINTS.to_owned(),
                other => other.count().to_string(),
            };
            kit::user_row(sheet, MARK_POINTS, &rows);
            kit::user_row(sheet, MARK_TEXT, if text::label_in_box(style) { MARK_TEXT_INSIDE } else { MARK_TEXT_OWN });
        }
    }

    /// Counts each effect key a cell turns on.
    fn count_effects(&mut self, style: &Style) {
        for (slot, key) in self.effects.iter_mut().zip([Key::Glass, Key::Sketch, Key::Comic, Key::Rough]) {
            if style.flag(key) {
                *slot = slot.saturating_add(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_a_user_row_keeps_is_cut_and_holds_nothing_xml_cannot() {
        assert_eq!(kept("mxgraph.a\u{1}b\u{FFFE}c"), "mxgraph.abc");
        assert_eq!(kept(&"x".repeat(1_000)).chars().count(), KEPT_NAME_CHARS);
        assert_eq!(kept("caf\u{e9}\t"), "caf\u{e9}\t");
    }
}
