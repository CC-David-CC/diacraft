//! The styles of a cross-functional flowchart (owner ruling 2026-11-30, CFF Q3 (a)): the twelve tiles of the Cross-Functional Flowchart tab's
//! Style gallery, put on a structure's frame, lists and lanes in one step (`swimlane.style`). `docs/editing-commands.md` ("Swimlanes") has the rules.
//!
//! * The row is ours. A structure's style is the `User.DiaCraftSwimlaneStyle` row of its frame, one of [`FLOWCHART_STYLES`]' ids. **A new structure is Style No Fill 1**
//!   ("A new flowchart is Style No Fill 1"). A frame with no such row (a pool's, or one of another program) has no style, and keeps the look it was drawn with
//!   until a person applies one.
//! * Our rule: a shape has one fill, and the table has two inks on a part, the bars #115472 and the inside white or #7098AA. **The frame fills its bars and nothing else**: its
//!   title bar (its heading strip, as thick as it is, across the top for the four ordinary styles and down the left for the four Side Title ones) and, for a style with one, an edge band a third as
//!   thick on the other of the two sides. **The inside is the lists' fill**: none for a No Fill style (the page shows white) and #7098AA for a with Fill one; the list of lanes lies behind the
//!   phases, so that the separators stay seen. **Each lane fills its label strip** #115472, its outline taking no fill (`NoFill` 1, so that a click inside still selects it), and its label is white.
//! * Our rule, `lists.rs`: the frame grows outside its lists for its bars, as a pool's frame does for its name strip, so that no lane or phase moves.
//! * **What tells the styles apart** (R260 as measured by census answer): **every style draws a line of #0C445E on every edge of the frame and of each lane** (`EDGE_INK`, as thin as
//!   DiaCraft's outline is); an ordinary "2" has no edge band (the frame's near-left area takes the inside colour); **a "3" is its "1" with lane title bands a fifth wider**
//!   (12 mm against 10: each lane's band is the style's, through its strip and its text block). The edge band's thickness is ours (R260 read its colour and no size).
//! * **A style keeps the unit the structure is drawn at**: a lane's title band is scaled from the one it has by the two styles' bands, so that a structure dropped on a scaled
//!   page, whose lanes are measured in the master's inches, stays in them when a person applies a style. A frame with no style takes the paper inch.
//! * A style is **one undo step** ("Apply Style", the command's), and the style a structure has already makes none. A pool keeps BPMN's look, and a structure another program drew keeps its own cells.

use diacraft_doc::{CellAddr, Document, Lookup, RowKey, ShapeRef, SheetRef};

use super::lists::{Anchor, Role, Trigger, direction, is_pool, own_role, relayout, right_to_left};
use super::page::Page;
use super::settings::{length_cell, number_cell, put as put_row, text_cell};
use super::{restyle, restyling};
use crate::draw::{Problem, Reader, shape_mut};
use crate::stencil::container::{BAND_ROW, STYLE_ROW};
use crate::stencil::container::{BAR_TEXT, Bars, FRAME_BAR_EDGE_STYLE, FRAME_BAR_STYLE, LANE_BAR_STYLE, Side, colour, find_style};
use crate::stencil::swimlane::FLOWCHART_STYLE_ROW;

pub use crate::stencil::container::BAR_INK;
pub use crate::stencil::swimlane::{
    DEFAULT_FLOWCHART_STYLE, EDGE_INK, FILL_INK, FLOWCHART_STYLE_COLUMNS, FLOWCHART_STYLES, FlowchartStyle, find_flowchart_style,
};

/// The words of a style that is none: the table's ids.
pub fn unknown_words(word: &str) -> String {
    let ids: Vec<&str> = FLOWCHART_STYLES.iter().map(|s| s.id).collect();
    format!("`style` is one of {}, not `{}`", ids.join(", "), crate::error::shown(word))
}

/// The style the frame `frame` names in its own row, if it names one of the table's. The read is charged.
pub(super) fn style_of(page: &Page<'_>, frame: u32) -> Result<Option<&'static FlowchartStyle>, Problem> {
    page.work.charge(4)?;
    let Some(sheet) = page.sheet(frame) else { return Ok(None) };
    let addr = CellAddr::in_row("User", None, RowKey::name(FLOWCHART_STYLE_ROW), "Value");
    let Some(found) = page.reader.resolver().resolve(&sheet, &addr) else { return Ok(None) };
    if found.value.cell.is_none() {
        return Ok(None);
    }
    Ok(page.reader.worked().text_of(&sheet, &addr, &found).and_then(|t| find_flowchart_style(t.trim())))
}

/// A text as a `User` row holds one: the string as the formula, the text as the value, and the unit `STR` (a VSDX says `U="STR"` on a text cell).
fn words(text: &str) -> diacraft_doc::Cell {
    text_cell(text).with_unit("STR")
}

/// Writes a cell of the shape `id` of the page's own list.
fn put_cell(doc: &mut Document, page: u32, at: usize, addr: &CellAddr, cell: diacraft_doc::Cell) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
    shape.counted_sheet().set_cell(addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// The words on a filled bar are white: the first `Character` row's `Color`, **on a shape that shows words**. A shape with none (a frame with no title, a lane whose label was cleared) is given no
/// format, which no character would carry: an `.odg` holds no format of a text with no character, and a save in place refuses one. Its words take the colour of the row they are typed
/// with.
fn white_words(doc: &mut Document, page: u32, at: usize) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let shows = crate::draw::shape_mut(doc, page, &[index])
        .and_then(|shape| shape.text.as_ref().map(|t| crate::draw::text_edit::shows_something(&t.parts)))
        .unwrap_or(false);
    if !shows {
        return Ok(());
    }
    // A constant, as a text's colour is held: an `.odg` saved in place writes no formula of a run's cell (tier 2).
    let white = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&BAR_TEXT.hex()));
    put_cell(doc, page, at, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"), white)
}

/// Whether the look the shape's own style row names fills a bar. The row is read as the picture reads it: a formula with no saved value is worked out (a file may hold one).
fn fills_a_bar(doc: &Document, at: &ShapeRef) -> bool {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::in_row("User", None, RowKey::name(STYLE_ROW), "Value");
    let found = reader.resolver().resolve(&sheet, &addr);
    let style = found.and_then(|found| reader.worked().text_of(&sheet, &addr, &found)).and_then(|id| find_style(id.trim()));
    style.is_some_and(|style| style.bars != Bars::None)
}

/// (DiaCraft's reading, the style's text colour: R260 leaves the title's colour open). **The words typed on a part whose look fills its bar** (a
/// cross-functional frame's title bar, a lane's label strip: a look whose `Bars` are some) **are white**, as [`white_words`] makes the words of a part a style is put on. A style puts no colour on a
/// part with no words, and a new structure wears Style No Fill 1 from the start, when its frame has none: so the colour goes on when the words come. A text set on such a part
/// (`draw::text_edit`'s `set_text` and `set_text_range`, in the same edit) whose first `Character` row holds no colour of its own takes [`BAR_TEXT`], a constant as `white_words` writes it; a
/// colour the person gave stays, and a part with no bar (a phase, a frame with no style) is not touched. The row is one its characters use, so an `.odg` saved in place
/// writes it.
pub(crate) fn words_on_bars(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let colour_at = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    let Some(shape) = doc.shape(at) else { return Ok(()) };
    let shows = shape.text.as_ref().is_some_and(|t| crate::draw::text_edit::shows_something(&t.parts));
    if !shows || !matches!(shape.sheet.lookup(&colour_at), Lookup::Missing) || !fills_a_bar(doc, at) {
        return Ok(());
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let white = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&BAR_TEXT.hex()));
    shape.counted_sheet().set_cell(&colour_at, white).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// The line of every edge of the frame and the lanes, #0C445E (every style's); a style whose row says none keeps the look's own ink (`restyle` wrote it).
fn edge_line(doc: &mut Document, page: u32, at: usize, style: &FlowchartStyle) -> Result<(), Problem> {
    if !style.edge_line {
        return Ok(());
    }
    put_cell(doc, page, at, &CellAddr::direct("LineColor"), colour(EDGE_INK))
}

/// [`restyle`] that keeps the shape's own `LineWeight`: the parts of a cross-functional flowchart hold the specification's (0.75 pt), which a look's own weight would replace.
fn restyle_keeping(
    doc: &mut Document,
    page: u32,
    at: usize,
    look: &crate::stencil::container::StyleSpec,
    side: Side,
    size: (f64, f64),
    band: f64,
) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let weight = doc.page(page).and_then(|p| p.shapes.get(at)).and_then(|shape| shape.sheet.cell("LineWeight").cloned());
    restyle(doc, page, at, look, side, size, band)?;
    if let Some(weight) = weight {
        let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
        shape.counted_sheet().set_cell(&CellAddr::direct("LineWeight"), weight).map_err(|e| Problem::failed(e.to_string()))?;
    }
    Ok(())
}

/// Puts the list of lanes behind the list of phases and the phases (its fill is the inside, and a phase's separator runs across the lanes), keeping every other shape's
/// place. A structure whose list of lanes lies behind them already is left as it is.
fn lanes_behind_phases(doc: &mut Document, page: u32, lanes: u32, phases: &[u32]) -> Result<(), Problem> {
    let (from, to) = {
        let p = Page::read(doc, page)?;
        let Some(from) = p.at(lanes) else { return Ok(()) };
        match phases.iter().filter_map(|id| p.at(*id)).min() {
            Some(first) if first < from => (from, first),
            _ => return Ok(()),
        }
    };
    let list = crate::draw::page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let moved = list.edit_shapes(|shapes| match shapes.remove(from) {
        Some(shape) => shapes.insert(to, shape).is_ok(),
        None => false,
    });
    if moved { Ok(()) } else { Err(Problem::failed("the list of lanes could not be put behind the phases")) }
}

/// The inside's fill on the list of lanes or of phases at `at` of the page's list: none for a No Fill style.
fn fill_inside(doc: &mut Document, page: u32, at: usize, style: &FlowchartStyle) -> Result<(), Problem> {
    put_cell(doc, page, at, &CellAddr::direct("FillPattern"), number_cell(if style.fill { 1.0 } else { 0.0 }))?;
    if style.fill {
        put_cell(doc, page, at, &CellAddr::direct("FillForegnd"), colour(FILL_INK))?;
    }
    Ok(())
}

/// The look of the style on each of `lanes`: its label strip filled on the side it has, as thick as `band` says from the strip the lane has now (the style's: its strip, its text
/// block and its `DiaCraftContainerBand` row, which the layout and Rotate Lane Label read again), its label white and the style's edge line.
fn style_lanes(doc: &mut Document, page: u32, lanes: &[u32], style: &FlowchartStyle, band: impl Fn(f64) -> f64) -> Result<(), Problem> {
    for r in restyling(doc, page, lanes, false)? {
        let band = band(r.settings.band);
        restyle_keeping(doc, page, r.at, &LANE_BAR_STYLE, r.settings.heading, r.size, band)?;
        put_row(doc, page, r.at, BAND_ROW, length_cell(band))?;
        put_row(doc, page, r.at, STYLE_ROW, words(LANE_BAR_STYLE.id))?;
        white_words(doc, page, r.at)?;
        edge_line(doc, page, r.at, style)?;
    }
    Ok(())
}

/// The thickness of a lane's title band of `style`, in drawing units where a paper inch is `inch` of them.
fn lane_band(style: &FlowchartStyle, inch: f64) -> f64 {
    style.lane_band_mm / 25.4 * inch
}

/// Puts the style `style` on the structure that `target` is a part of (the page's first when none): its frame, its lists and its lanes, and lays it out
/// again so that the frame holds its bars. A pool and a structure another program drew are refused in words.
pub fn apply(doc: &mut Document, page: u32, target: Option<u32>, style: &FlowchartStyle) -> Result<(), Problem> {
    let inch = crate::draw::units_per_inch(doc, page);
    apply_in_unit(doc, page, target, style, inch)
}

/// [`apply`] whose lane title bands are measured in `inch` drawing units to an inch where the structure has none yet: the paper inch for a command, and a master's own inch for a drop on a
/// page of another scale (`swimlane::create_in_unit`), whose lanes are drawn at the master's measure.
pub(super) fn apply_in_unit(doc: &mut Document, page: u32, target: Option<u32>, style: &FlowchartStyle, inch: f64) -> Result<(), Problem> {
    let (s, phases, lanes, was, backwards) = {
        let p = Page::read(doc, page)?;
        let s = super::swimlane::structure_for(&p, target)?;
        let frame = s.frame.ok_or_else(|| Problem::failed(format!("the list of lanes {} is in no frame, so it has no style to change", s.lanes)))?;
        if is_pool(&p, frame)? {
            return Err(Problem::failed(format!("shape {frame} is a pool, which keeps BPMN's look: the styles are a cross-functional flowchart's")));
        }
        if own_role(&p, frame)?.is_none() {
            return Err(Problem::failed(format!(
                "the cross-functional flowchart of frame {frame} was drawn by another program, and its look is its own cells': a style is put on a flowchart DiaCraft made"
            )));
        }
        let mut phases: Vec<u32> = s.phases.into_iter().collect();
        if let Some(list) = s.phases {
            phases.extend(p.list_members_of(list)?);
        }
        let lanes = p.list_members_of(s.lanes)?;
        let was = style_of(&p, frame)?;
        // A structure that runs from right to left has a side title down its right edge.
        let backwards = match direction(&p, s.lanes)? {
            Some(dir) => right_to_left(&p, &s, dir)?,
            None => false,
        };
        (s, phases, lanes, was, backwards)
    };
    let frame = s.frame.ok_or_else(|| Problem::failed("the structure lost its frame"))?;
    lanes_behind_phases(doc, page, s.lanes, &phases)?;
    // The frame: its bars, the title bar on the style's side.
    let side = match (style.side_title, backwards) {
        (true, true) => Side::Right,
        (true, false) => Side::Left,
        (false, _) => Side::Top,
    };
    let look = if style.edge { &FRAME_BAR_EDGE_STYLE } else { &FRAME_BAR_STYLE };
    for r in restyling(doc, page, &[frame], false)? {
        restyle_keeping(doc, page, r.at, look, side, r.size, r.settings.band)?;
        put_row(doc, page, r.at, STYLE_ROW, words(look.id))?;
        put_row(doc, page, r.at, FLOWCHART_STYLE_ROW, words(style.id))?;
        white_words(doc, page, r.at)?;
        edge_line(doc, page, r.at, style)?;
    }
    // The inside: the lists' fill.
    let places: Vec<usize> = {
        let p = Page::read(doc, page)?;
        std::iter::once(s.lanes).chain(s.phases).filter_map(|id| p.at(id)).collect()
    };
    for at in places {
        fill_inside(doc, page, at, style)?;
    }
    // Each lane: its label strip filled, on the side it has.
    if !lanes.is_empty() {
        // A styled structure's strips are scaled from those it has, which keeps the unit it was drawn at; one with no style takes `inch`.
        style_lanes(doc, page, &lanes, style, |now| match was {
            Some(was) if now.is_finite() && now > 0.0 => now * style.lane_band_mm / was.lane_band_mm,
            _ => lane_band(style, inch),
        })?;
    }
    relayout(doc, page, &s, Trigger::Lanes, Anchor::List)?;
    Ok(())
}

/// The style of the structure `target` is a part of (the page's first when none), as its frame names it: what `swimlane.style` compares with the style asked for, so that the style a structure has
/// already is no change and no undo step.
pub fn style_of_structure(doc: &Document, page: u32, target: Option<u32>) -> Result<Option<&'static FlowchartStyle>, Problem> {
    let p = Page::read(doc, page)?;
    let s = super::swimlane::structure_for(&p, target)?;
    match s.frame {
        Some(frame) if !is_pool(&p, frame)? => style_of(&p, frame),
        _ => Ok(None),
    }
}

/// What a part added to a styled structure takes from the structure's style: **the part added, and nothing of the parts there already**, whose colours, fills and strips are what the
/// person made them. A new lane takes the lane look, with the strip `strip` it was given from the lane beside it (the style's own at the page's scale when there is no lane to take one from); a new
/// list of phases takes the inside's fill; a new phase takes nothing. Nothing for a structure with no style.
pub(super) fn follow(doc: &mut Document, page: u32, part: u32, strip: Option<f64>) -> Result<(), Problem> {
    let (style, role, at) = {
        let p = Page::read(doc, page)?;
        let Some(s) = super::lists::structure_of(&p, part)? else { return Ok(()) };
        let Some(frame) = s.frame else { return Ok(()) };
        if is_pool(&p, frame)? {
            return Ok(());
        }
        let Some(style) = style_of(&p, frame)? else { return Ok(()) };
        (style, super::lists::role(&p, part)?, p.at(part))
    };
    match role {
        Role::Lane => {
            let band = strip.unwrap_or_else(|| lane_band(style, crate::draw::units_per_inch(doc, page)));
            style_lanes(doc, page, &[part], style, |_| band)
        }
        Role::Phases => at.map_or(Ok(()), |at| fill_inside(doc, page, at, style)),
        _ => Ok(()),
    }
}

/// The size of the drawing [`sample`] makes, in inches.
pub const SAMPLE_WIDTH: f64 = 3.6;
pub const SAMPLE_HEIGHT: f64 = 2.4;

/// A drawing of a structure of two lanes and two phases with no words, wearing the style `id` by the very change `swimlane.style` makes: what the Style gallery draws its pictures of, so that a tile
/// cannot show a look the command does not make.
pub fn sample(id: &str) -> Result<Document, Problem> {
    let style = find_flowchart_style(id).ok_or_else(|| Problem::bad(unknown_words(id)))?;
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().map(|p| p.id).ok_or_else(|| Problem::failed("a new drawing has no page"))?;
    crate::draw::set_size(&mut doc, page, crate::draw::SizeChoice::Custom { width: SAMPLE_WIDTH, height: SAMPLE_HEIGHT })?;
    let k = crate::draw::units_per_inch(&doc, page);
    let made = super::swimlane::create(
        &mut doc,
        page,
        super::swimlane::Create {
            dir: super::Dir::Down,
            lanes: 2,
            phases: 2,
            left: 0.35 * k,
            top: (SAMPLE_HEIGHT - 0.7) * k,
            length: 3.0 * k,
            thickness: 0.75 * k,
            lane_label: "",
            phase_label: "",
            lane_labels: &[],
            thicknesses: &[],
            margin: None,
            phase_band: None,
            above: 0,
        },
    )?;
    if style.id != DEFAULT_FLOWCHART_STYLE {
        apply(&mut doc, page, Some(made.frame), style)?;
    }
    Ok(doc)
}
