//! Containers: a frame that holds shapes, with a heading. The rules are in `docs/editing-commands.md` ("Containers").
//!
//! **The model is the ShapeSheet, and nothing else.** A container is a shape typed `User.msvStructureType` = `Container`; who it holds is its
//! `Relationships` cell, `DEPENDSON(1, Sheet.<id>!SheetRef(), ...)`, and each member names it back under 4 ([`ties`] keeps both sides true). Its settings are
//! `User.DiaCraftContainer*` rows ([`settings`]). Nothing here keeps a second list: `CONTAINERMEMBERCOUNT`, `CONTAINERCOUNT` and `CONTAINERSHEETREF` of `calc` read the same cells.
//!
//! * [`ties`] (`draw::ties`, **shared with the callouts**: one reader and one writer of the `Relationships` cell): the cell as a list of calls; a formula that is not one is refused in words and never rewritten.
//! * [`page`]: one read of a page, with the work charged: **one budget for a command** ([`MAX_WORK`], the edit's).
//! * [`membership`]: joining and leaving, the container a drop or a move puts a shape in.
//! * [`items`]: the classifier lists of UML Class: their layout, joining and leaving, the step after an edit, and `list.*`.
//! * [`fit`]: the box a container needs, Fit to Contents and the automatic resizing, the shapes on its edges; at most [`MAX_FITTED`] containers a command.
//! * [`settings`]: Margins, Automatic Resize, Lock and the heading's side.
//! * [`cycles`]: **membership is a tree**: no command makes a tie that closes a loop (`membership`'s `Graph::join` asks first), and a loop a file
//!   holds is broken when the file is read, in words, with nothing else changed.
//! * [`design`]: the fifteen decorative designs: a design container is a group whose members draw it, and a change between a design and an older
//!   style moves the heading's words between the container and its title member.
//!
//! **What every move, copy and delete does.** Moving a container moves what it holds ([`followers`], used by `draw::move_each`), copying it copies what it holds
//! ([`with_contents`]) and gives the copies ties among themselves ([`repair_copies`]), deleting it deletes what it holds, and a shape that is deleted leaves every tie it was named
//! in ([`release`]), so that a new shape that is given its `ID` after a save and a reopening is not taken for a member. A shape that is dropped, moved or pasted inside a container
//! joins it ([`arrive`]); a shape of a locked container cannot be moved out of it or deleted.
//!
//! A container on a locked layer is left as it is by the automatic steps, which pass over it and note it ([`locked_notes`]): it takes no
//! member, loses none and is not fitted. A command that would take a member out of it (Add Container round the member, Add to Underlying Container, Attach to Container Edge) is
//! refused in words; a disband of a container inside it does not give it the members. A container that holds a shape on a locked layer is not disbanded.
//!
//! **A container master**: an instance of a master of the container role has no `DiaCraftContainerStyle` row, so no command makes its outline again (every outline is made again only for a container that holds the row: `Settings::style`), and `container.style` and `container.heading` refuse it in words (`restyling`).
//!
//! Only the shapes of a page's own list are members: a member of a group is not, and a group is one shape. A turned or flipped container is not fitted.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, ShapeRef, ShapeType, SheetRef, TextPart};

pub(crate) mod cycles;
mod design;
mod fit;
mod items;
mod lists;
mod membership;
mod page;
mod settings;
pub mod swimlane;
pub mod swimlane_direction;
pub mod swimlane_style;

#[cfg(test)]
mod swimlane_tests;
#[cfg(test)]
mod tests;

pub use design::{MAX_DESIGN_MEMBERS, title_member};
pub use fit::{Fitted, MAX_FITTED};
pub use items::{ListDrag, ListInfo, ListKind, ListMover, ListPlace, MAX_DRAGGED, list_drag, list_info, list_kind, list_place};
// `lay_out_classifier` is what the masters' drop calls.
#[allow(unused_imports)]
pub(crate) use items::{Zone, lay_out_classifier};
pub(crate) use items::{classifier_lists_held, classifier_lists_of, follow_edit, insert_items, list_items, reorder_items};
pub use lists::{Dir, MAX_LIST_MEMBERS, MIN_INCHES, PHASE_BAND_INCHES};
pub(crate) use page::EditWork;
pub use page::MAX_WORK;
/// A box on the page (and, for the Kani harnesses of the crate, `crate::kani_proofs`).
pub(crate) use page::Rect;
pub use settings::{BAND_INCHES, DEFAULT_MARGIN_INCHES, MARGIN_PRESETS, MARGIN_SAME_INCHES, Resize};

use self::design::{Ids, Place};
use self::fit::refit;
use self::membership::{Graph, arrive as arrive_in, underlying};
use self::page::{Page, Unique, Work};
use self::settings::{Settings, heading_box, length_cell, number_cell, put as put_row, text_cell};
use super::shapes::{delete_shapes, page_stats};
use super::ties;
use super::worked::Worked;
use super::{Problem, checked, page_mut, require_page, settle, shape_mut};
use crate::stencil::container::designs::{self, Design, PADDING_UNITS, Parts, UNIT_INCHES};
use crate::stencil::container::{
    DEFAULT_STYLE, HEADING_ROW, MARGIN_ROW, Made, RESIZE_ROW, STYLE_ROW, STYLES, Side, container_shape, find_style, look, reference,
};
use crate::stencil::swimlane::{NOT_A_PART, ROLE_ROW};

pub use crate::stencil::container::designs::{DESIGNS, Design as DesignSpec};
pub use crate::stencil::container::{Frame, STYLES as GALLERY, Side as Heading, StyleSpec};

/// Whether the shape is the group of a design container (its own style row names a design).
pub(crate) fn is_design_group(shape: &diacraft_doc::Shape) -> bool {
    shape.kind == ShapeType::Group && design::design_of(shape).is_some()
}

/// The most characters of a heading [`describe`] says.
const MAX_TITLE_CHARS: usize = 1_024;

/// A look a container can have: an older style of the gallery, or one of the designs.
#[derive(Clone, Copy, Debug)]
enum Look {
    Older(&'static StyleSpec),
    Designed(&'static Design),
}

impl Look {
    fn find(id: &str) -> Option<Look> {
        find_style(id).map(Look::Older).or_else(|| designs::find(id).map(Look::Designed))
    }

    fn design(self) -> Option<&'static Design> {
        match self {
            Look::Older(_) => None,
            Look::Designed(d) => Some(d),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Look::Older(s) => s.id,
            Look::Designed(d) => d.id,
        }
    }
}

/// The refusal of a name that is no style, which lists both sets.
fn no_style(name: &str) -> Problem {
    let known: Vec<&str> = STYLES.iter().map(|s| s.id).chain(DESIGNS.iter().map(|d| d.id)).collect();
    Problem::bad(format!("no container style `{}`: the gallery has {}", crate::error::shown(name), known.join(", ")))
}

/// A container to add.
#[derive(Clone, Copy, Debug)]
pub struct Add<'a> {
    /// A style of the gallery (`DEFAULT_STYLE` when it is empty).
    pub style: &'a str,
    /// The heading text (empty for none).
    pub heading: &'a str,
    /// The shapes it goes round, which it then holds; none for an empty one dropped at `centre`.
    pub around: &'a [u32],
    /// The middle of an empty container, and its size, in drawing units.
    pub centre: (f64, f64),
    pub size: (f64, f64),
    /// The `ID` the session's high-water mark keeps new shapes above.
    pub above: u32,
}

/// A container that was added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Added {
    pub id: u32,
    /// The shapes it holds.
    pub members: Vec<u32>,
    pub style: &'static str,
    /// The container that took it, when it was made inside another.
    pub inside: Option<u32>,
    /// The containers that were fitted because of it.
    pub fitted: Vec<u32>,
    /// The containers on a locked layer it passed over: one it is inside does not take it, and is not fitted.
    pub locked: Vec<u32>,
    /// The highest `ID` given: the container's, or the last of the members of a design.
    pub highest: u32,
}

/// A refusal for a shape the page does not list at its top level.
fn not_here(id: u32) -> Problem {
    Problem::bad(format!("page has no shape {id} in its own list: a shape inside a group is not put in a container"))
}

/// Whether the shape is a list that a call puts members in: typed `List`, and no list of lanes or phases (`swimlane.insert` puts those in).
fn takes_by_call(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    Ok(page.typed(id) == Some("List") && lists::role(page, id)? == lists::Role::Other)
}

/// The refusal of a shape that a structure does not take by the categories they name.
fn not_admitted(page: &Page<'_>, target: u32, id: u32) -> Result<Problem, Problem> {
    let what = if page.typed(target) == Some("List") { "list" } else { "container" };
    let own = page.categories(id, "msvShapeCategories")?;
    if own.iter().any(|o| o.eq_ignore_ascii_case("DoNotContain")) {
        return Ok(Problem::failed(format!("shape {id} joins no container: its User.msvShapeCategories says DoNotContain")));
    }
    let required = page.categories(target, if what == "list" { "msvSDListRequiredCategories" } else { "msvSDContainerRequiredCategories" })?;
    let words = if required.is_empty() {
        format!("{what} {target} excludes a category shape {id} names")
    } else {
        format!(
            "{what} {target} takes only shapes of the categories {}, and shape {id} names none of them",
            crate::text::shown(&required.join(";"), 128)
        )
    };
    Ok(Problem::failed(words))
}

fn not_a_container(id: u32) -> Problem {
    Problem::bad(format!("shape {id} is not a container (`User.msvStructureType` is not `Container` and it holds no members)"))
}

fn locked_words(member: u32, container: u32, what: &str) -> Problem {
    Problem::failed(format!("shape {member} is a member of the locked container {container}, so it cannot be {what}: unlock the container first"))
}

/// The refusal of a command that would take the member `member` out of the container `container`, which is on the locked layer `layer`, so that it is `what`.
fn frozen_words(member: u32, container: u32, layer: &super::layers::Layer, what: &str) -> Problem {
    Problem::bad(format!(
        "container {container} is on layer {} (\"{}\"), which is locked, and shape {member} is a member of it: a container on a locked layer takes and loses no member, so the \
         shape cannot be {what}; unlock the layer first",
        layer.ix,
        crate::text::shown(&layer.name, 64)
    ))
}

/// Refuses a command that would take the shape `id` out of a container on a locked layer that it is in.
fn refuse_frozen_holder(page: &Page<'_>, id: u32, what: &str) -> Result<(), Problem> {
    for c in page.containers_of(id)? {
        if let Some(layer) = page.locked_layer(c)? {
            return Err(frozen_words(id, c, &layer, what));
        }
    }
    Ok(())
}

/// The words of a note for each container of `ids` (on page `page`) that a command passed over because it is on a locked layer: it was
/// left as it was. One walk of the page finds them.
pub fn locked_notes(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<String>, Problem> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found = super::scan::scan(doc, page, &wanted)?.found;
    let mut locks = super::layers::Locks::default();
    let worked = Worked::new(doc);
    let mut out = Vec::new();
    for id in ids {
        let Some(at) = found.get(id) else { continue };
        let Some(shape) = doc.shape(at) else { continue };
        if let Some(layer) = locks.of(&worked, page, shape, || SheetRef::Shape(at.clone()))? {
            out.push(format!(
                "container {id} is on layer {} (\"{}\"), which is locked, so it was left as it was: no shape joined or left it and it was not resized",
                layer.ix,
                crate::text::shown(&layer.name, 64)
            ));
        }
    }
    Ok(out)
}

/// The first locked container a shape is in that is not among `leaving`.
fn locked_holder(page: &Page<'_>, id: u32, leaving: &HashSet<u32>) -> Result<Option<u32>, Problem> {
    for c in page.containers_of(id)? {
        if !leaving.contains(&c) && lock_holds(page, c, id)? {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

/// Whether Lock Container of the container `container` holds the shape `id`, which it holds or which leaves it: it is on, and `id` is none of a flowchart's own shapes where
/// `container` is a flowchart's frame. **A cross-functional frame's lock is inert for its flowchart's shapes** (the frame holds it on as the reference's
/// master does, census, and the reference deletes the lanes and lists under it, census; owner ruling, 2026-12-06, Q-LOCKFRAME (a)). Every
/// rule that asks a holder's lock about a shape asks here.
fn lock_holds(page: &Page<'_>, container: u32, id: u32) -> Result<bool, Problem> {
    Ok(page.candidate(container)?.locked && !(is_flowchart_frame(page, container)? && of_a_flowchart(page, id)?))
}

/// Whether the container `container` takes no new member `id`: Lock Container is on. A part of a flowchart, a list, a lane or a phase, still joins a flowchart's frame; what a
/// lane holds does not.
fn lock_shuts_out(page: &Page<'_>, container: u32, id: u32) -> Result<bool, Problem> {
    Ok(page.candidate(container)?.locked && !(is_flowchart_frame(page, container)? && is_flowchart_part(page, id)?))
}

/// Whether the shape is the frame of a Cross-Functional Flowchart by its role: a frame, and not a BPMN pool's. A frame whose lists have gone is one still.
fn is_flowchart_frame(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    Ok(lists::role(page, id)? == lists::Role::Frame && !is_pool_frame(page, id)?)
}

/// Whether the frame is a BPMN pool's: a pool that DiaCraft made says so in its own row, and one from a file by the category `Pool` (M12).
fn is_pool_frame(page: &Page<'_>, frame: u32) -> Result<bool, Problem> {
    Ok(lists::is_pool(page, frame)? || page.categories(frame, "msvShapeCategories")?.iter().any(|word| word.eq_ignore_ascii_case("Pool")))
}

/// Whether the shape is a part of a flowchart: a list of lanes or of phases, a lane or a phase.
fn is_flowchart_part(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    Ok(matches!(lists::role(page, id)?, lists::Role::Lanes | lists::Role::Phases | lists::Role::Lane | lists::Role::Phase))
}

/// Whether the shape is one of a flowchart's own: a part ([`is_flowchart_part`]), or a shape that a part holds at any depth, such as a shape dropped in a lane or what a
/// container in a lane holds. Each holder is looked at once.
fn of_a_flowchart(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    let mut seen = HashSet::from([id]);
    let mut left = vec![id];
    while let Some(shape) = left.pop() {
        if is_flowchart_part(page, shape)? {
            return Ok(true);
        }
        for holder in page.containers_of(shape)?.into_iter().chain(page.list_of(shape)?) {
            if seen.insert(holder) {
                left.push(holder);
            }
        }
    }
    Ok(false)
}

/// The box of the shapes `members` made into a container's content: their box grown by `margin`. The heading is added by the look ([`Look::around`]).
fn box_round(page: &Page<'_>, members: &[u32], margin: f64) -> Result<Option<Rect>, Problem> {
    let mut all: Option<Rect> = None;
    for m in members {
        if let Some(b) = page.bounds(*m)? {
            all = Some(all.map_or(b, |a| a.union(b)));
        }
    }
    let Some(r) = all else { return Ok(None) };
    Ok(Some(Rect { x0: r.x0 - margin, y0: r.y0 - margin, x1: r.x1 + margin, y1: r.y1 + margin }))
}

impl Look {
    /// The box of a container of this look that holds `content`, its heading on `side`; `k` drawing units to a paper inch.
    fn around(self, content: Rect, side: Side, k: f64) -> Rect {
        match self {
            Look::Older(_) => {
                let mut need = content;
                let band = BAND_INCHES * k;
                match side {
                    Side::Top => need.y1 += band,
                    Side::Bottom => need.y0 -= band,
                    Side::Left => need.x0 -= band,
                    Side::Right => need.x1 += band,
                }
                need
            }
            Look::Designed(d) => heading_box(content, None, side, d.band.0, d.band.1 * UNIT_INCHES * k),
        }
    }
}

/// Adds a container (`container.add`): round the shapes `around`, or an empty one at `centre`. It is put at the back of the page, so that it draws behind what it holds.
pub fn add(doc: &mut Document, page: u32, req: Add<'_>) -> Result<Added, Problem> {
    let name = if req.style.is_empty() { DEFAULT_STYLE } else { req.style };
    let style = Look::find(name).ok_or_else(|| no_style(req.style))?;
    super::text_edit::check_text(req.heading)?;
    require_page(doc, page)?;
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    // A design is the group and its members.
    let made_shapes = style.design().map_or(1, |d| 1 + designs::part_names(d).len());
    if count.saturating_add(made_shapes) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let id = highest.max(req.above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    // A classifier list that is put in the container takes its items with it.
    let members = items::with_items(doc, page, req.around)?;
    let side = style.design().map_or(Side::Top, |d| d.side);
    let units = crate::stencil::Units::of_page(doc, page);
    let (k, margin, round) = {
        let p = Page::read(doc, page)?;
        for m in &members {
            if !p.has(*m) {
                return Err(not_here(*m));
            }
            if let Some(c) = locked_holder(&p, *m, &HashSet::new())? {
                return Err(locked_words(*m, c, "put in another container"));
            }
            refuse_frozen_holder(&p, *m, "put in another container")?;
        }
        let margin = match style {
            // A gallery style keeps the margin of the reference style it is nearest to.
            Look::Older(style) => reference::of(style.id).map_or(DEFAULT_MARGIN_INCHES, |r| r.margin_inches(units)) * p.k,
            Look::Designed(_) => PADDING_UNITS * UNIT_INCHES * p.k,
        };
        let round = if members.is_empty() { None } else { box_round(&p, &members, margin)?.map(|content| style.around(content, side, p.k)) };
        if !members.is_empty() && round.is_none() {
            return Err(Problem::failed("the shapes have no box to put a container round"));
        }
        (p.k, margin, round)
    };
    let (centre, size) = match round {
        Some(r) => (r.centre(), (r.width().max(1.0e-3), r.height().max(1.0e-3))),
        None => {
            let (cx, cy) = (checked("x", req.centre.0)?, checked("y", req.centre.1)?);
            let (w, h) = (checked("width", req.size.0)?, checked("height", req.size.1)?);
            if w <= 0.0 || h <= 0.0 {
                return Err(Problem::bad("`width` and `height` must be more than 0"));
            }
            ((cx, cy), (w, h))
        }
    };
    let mut ids = Ids::above(id);
    let shape = match style {
        Look::Older(style) => {
            let made = Made { id, centre, size, style, side, band: BAND_INCHES * k, margin, resize: Resize::Expand.number(), heading: req.heading };
            let mut shape = container_shape(&made);
            if let Some(reference) = reference::of(style.id) {
                reference.dress(&mut shape, size, units);
            }
            shape
        }
        Look::Designed(d) => design::new_container(
            &Parts { design: d, group: id, side, size, scale: k, ids: &[] },
            centre,
            margin,
            Resize::Expand.number(),
            req.heading,
            &mut ids,
        )?,
    };
    // At the back, behind what it holds (and behind everything else: a container is a background frame).
    page_mut(doc, page)
        .ok_or_else(|| Problem::failed("the page went away"))?
        .shapes
        .insert(0, Arc::new(shape))
        .map_err(|_| Problem::failed("the page's list of shapes is too long"))?;
    if style.design().is_some() {
        design::work_out(doc, page, 0)?;
    }
    let (inside, graph, passed) = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        // The shapes leave the containers they were in, a container's list once, and join the new one.
        let mut by_old: Vec<(u32, Vec<u32>)> = Vec::new();
        let mut at: HashMap<u32, usize> = HashMap::new();
        for m in &members {
            for c in graph.containers_of(&p, *m)? {
                let place = *at.entry(c).or_insert_with(|| {
                    by_old.push((c, Vec::new()));
                    by_old.len() - 1
                });
                if let Some((_, list)) = by_old.get_mut(place) {
                    list.push(*m);
                }
            }
        }
        for (c, list) in &by_old {
            graph.leave_many(&p, *c, list)?;
        }
        for m in &members {
            graph.join(&p, id, *m, None)?;
        }
        // The container it goes in is looked for with the shapes it holds now counted: read from the page alone, it held nothing yet, and a container it was put
        // round, under its middle, took it, so that each held the other.
        let inside = underlying(&p, &mut graph, id, None)?;
        if let Some(outer) = inside {
            graph.join(&p, outer, id, None)?;
        }
        (inside, graph, p.passed_over())
    };
    graph.write(doc, page)?;
    let fitted = match inside {
        Some(outer) => refit(doc, page, &[outer], false)?,
        None => Fitted::default(),
    }
    .passed(passed);
    Ok(Added { id, members, style: style.id(), inside, fitted: fitted.resized, locked: fitted.locked, highest: ids.highest() })
}

/// The units of the page [`design_sample`] makes: the boards' nominal container with 10 units round it.
pub const SAMPLE_UNITS: (f64, f64) = (260.0, 150.0);

/// A new drawing whose one page shows the design `id` on its own, with no words, on a page of [`SAMPLE_UNITS`] units: what a gallery tile is drawn from. It is the shape `container.add` makes, so a
/// tile cannot show a design the command does not make.
pub fn design_sample(id: &str) -> Result<Document, Problem> {
    let design = designs::find(id).ok_or_else(|| no_style(id))?;
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().map(|p| p.id).ok_or_else(|| Problem::failed("a new drawing has no page"))?;
    let (width, height) = (SAMPLE_UNITS.0 * UNIT_INCHES, SAMPLE_UNITS.1 * UNIT_INCHES);
    super::set_size(&mut doc, page, super::SizeChoice::Custom { width, height })?;
    let size = (designs::NOMINAL.0 * UNIT_INCHES, designs::NOMINAL.1 * UNIT_INCHES);
    add(&mut doc, page, Add { style: design.id, heading: "", around: &[], centre: (width / 2.0, height / 2.0), size, above: 0 })?;
    Ok(doc)
}

/// Checks that each of `ids` is a container of the page, and returns the page's read.
fn require_containers<'a>(doc: &'a Document, page: u32, ids: &[u32]) -> Result<Page<'a>, Problem> {
    let p = Page::read(doc, page)?;
    for id in ids {
        if !p.has(*id) {
            return Err(not_here(*id));
        }
        if !p.is_container(*id) {
            return Err(not_a_container(*id));
        }
    }
    Ok(p)
}

/// Fit to Contents (`container.fit`): each container is made the box that just holds its members.
pub fn fit(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Fitted, Problem> {
    require_containers(doc, page, ids)?;
    refit(doc, page, ids, true)
}

/// The places in the page's list of the containers `ids`.
fn places(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<usize>, Problem> {
    let p = require_containers(doc, page, ids)?;
    Ok(ids.iter().filter_map(|id| p.at(*id)).collect())
}

/// Automatic Resize (`container.auto_resize`): sets how the containers follow their members, and brings them to it now.
pub fn set_resize(doc: &mut Document, page: u32, ids: &[u32], mode: Resize) -> Result<Fitted, Problem> {
    let at = places(doc, page, ids)?;
    let before = doc.clone();
    for a in at {
        put_row(doc, page, a, RESIZE_ROW, number_cell(f64::from(mode.number())))?;
    }
    settle(doc, &before, page, ids, &[])?;
    refit(doc, page, ids, false)
}

/// Margins (`container.margin`): the room round the members, in drawing units. The containers are brought to it now by their setting.
///
/// **A cross-functional frame** (census) takes the length in its `User.visMargins` and gives
/// it to **every lane** of its structure, in each lane's `User.msvSDContainerMargin`; its own `User.msvSDContainerMargin` is not written, and stays 0. A lane named alone takes the length in its
/// own `msvSDContainerMargin` (ours: the census chose no length with a lane selected). **Any other container** takes the length in DiaCraft's own row, `User.DiaCraftContainerMargin`.
/// **A part that has the length already is not written** (within
/// [`MARGIN_SAME_INCHES`], the Margins menu's mark), so that the length marked changes nothing and is no undo step. **A lane on a locked layer is passed over**,
/// and noted: the command's own check reaches only the shapes it names, and a frame reaches its lanes.
pub fn set_margin(doc: &mut Document, page: u32, ids: &[u32], margin: f64) -> Result<Fitted, Problem> {
    let margin = checked("margin", margin)?;
    if margin < 0.0 {
        return Err(Problem::bad("`margin` must not be negative"));
    }
    let (writes, passed) = margin_writes(doc, page, ids, margin)?;
    let before = doc.clone();
    for (_, at, cell) in &writes {
        put_row(doc, page, *at, cell.map_or(MARGIN_ROW, lists::MarginCell::row), length_cell(margin))?;
    }
    // The containers named and the lanes written are brought to the margin by their setting.
    let mut touched = Unique::new();
    for id in ids.iter().copied().chain(writes.iter().map(|(id, ..)| *id)) {
        touched.push(id);
    }
    let touched = touched.into_vec();
    settle(doc, &before, page, &touched, &[])?;
    Ok(refit(doc, page, &touched, false)?.passed(passed))
}

/// A part Margins writes: its `ID`, its place in the page's list and the reference cell it holds its margin in; `None` for a container whose margin is DiaCraft's own row.
type MarginWrite = (u32, usize, Option<lists::MarginCell>);

/// What Margins writes: a part that has `margin` already is left out, and so is one on a locked layer. → the parts to write, and the parts passed over.
fn margin_writes(doc: &Document, page: u32, ids: &[u32], margin: f64) -> Result<(Vec<MarginWrite>, Vec<u32>), Problem> {
    let p = require_containers(doc, page, ids)?;
    let near = MARGIN_SAME_INCHES * p.k.abs();
    let mut seen = Unique::new();
    let mut out = Vec::new();
    for id in ids {
        let cell = lists::margin_cell(&p, *id)?;
        let mut parts = vec![(*id, cell)];
        // A frame gives its length to every lane of its structure.
        if cell == Some(lists::MarginCell::Frame)
            && let Some(s) = lists::structure_of(&p, *id)?
        {
            for lane in p.list_members_of(s.lanes)? {
                if lists::margin_cell(&p, lane)? == Some(lists::MarginCell::Lane) {
                    parts.push((lane, Some(lists::MarginCell::Lane)));
                }
            }
        }
        for (part, cell) in parts {
            if !seen.push(part) || (Settings::read(&p, part)?.margin - margin).abs() < near {
                continue;
            }
            if p.on_locked_layer(part)? {
                p.pass_over(part);
                continue;
            }
            if let Some(at) = p.at(part) {
                out.push((part, at, cell));
            }
        }
    }
    Ok((out, p.passed_over()))
}

/// Lock Container (`container.lock`): `locked` or, when `None`, the other way from the first container. A call that names a cross-functional flowchart's frame is refused whole,
/// whatever it asks ([`lock_fixed`]).
pub fn lock(doc: &mut Document, page: u32, ids: &[u32], locked: Option<bool>) -> Result<bool, Problem> {
    let (at, new) = {
        let p = require_containers(doc, page, ids)?;
        for id in ids {
            if lock_fixed(&p, *id)? {
                return Err(Problem::failed(format!("container {id} is the frame of a cross-functional flowchart, whose Lock Container is fixed")));
            }
        }
        let first = match ids.first() {
            Some(id) => Settings::read(&p, *id)?.locked,
            None => false,
        };
        (ids.iter().filter_map(|id| p.at(*id)).collect::<Vec<usize>>(), locked.unwrap_or(!first))
    };
    for a in at {
        for (row, cell) in settings::lock_cells(new) {
            put_row(doc, page, a, row, cell)?;
        }
    }
    Ok(new)
}

/// Puts the outline of `look` in place of the container's `Geometry` sections, where the first of them was.
fn put_geometry(counted: &mut diacraft_doc::Counted<'_>, geometry: Vec<diacraft_doc::Section>) {
    let place = counted.sheet.sections.iter().position(|s| s.name.as_str() == "Geometry").unwrap_or(counted.sheet.sections.len());
    counted.retain_sections(|s| s.name.as_str() != "Geometry");
    let place = place.min(counted.sheet.sections.len());
    for (n, section) in geometry.into_iter().enumerate() {
        counted.insert_section(place + n, Arc::new(section));
    }
}

/// Makes the outline of the container at `at` again for its size (the strip's divider and the brackets are shares of the box worked out for a size): its `Geometry` and
/// nothing else, so that the look and the settings the person gave stay (`look` says why the outline is shares).
pub(super) fn regeometry(
    doc: &mut Document,
    page: u32,
    at: usize,
    style: &StyleSpec,
    side: Side,
    size: (f64, f64),
    band: f64,
) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let new = look(style, side, size, band);
    let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
    put_geometry(&mut shape.counted_sheet(), new.geometry);
    Ok(())
}

/// Puts the look of `style` with the heading on `side` on the container at `at`, keeping its size, its text, its ties and its settings.
fn restyle(doc: &mut Document, page: u32, at: usize, style: &StyleSpec, side: Side, size: (f64, f64), band: f64) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let new = look(style, side, size, band);
    {
        let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
        let mut counted = shape.counted_sheet();
        for (name, cell) in new.cells {
            counted.set_cell(&diacraft_doc::CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
        put_geometry(&mut counted, new.geometry);
        // The heading's alignment is the style's; the other cells of its paragraph and characters are the person's.
        for section in new.text_sections.into_iter().filter(|s| s.name.as_str() == "Paragraph") {
            if let Some(row) = section.rows.first() {
                for (name, cell) in row.cells.iter() {
                    let addr = diacraft_doc::CellAddr::in_row("Paragraph", None, diacraft_doc::RowKey::Ix(0), name.as_str());
                    counted.set_cell(&addr, cell.clone()).map_err(|e| Problem::failed(e.to_string()))?;
                }
            }
        }
    }
    put_row(doc, page, at, STYLE_ROW, text_cell(style.id))?;
    put_row(doc, page, at, HEADING_ROW, number_cell(f64::from(side.number())))?;
    Ok(())
}

/// What a style or heading change needs of one container: where it is in the page's list, its `ID`, its size, the strip's thickness, the drawing units to a paper inch and its settings.
struct Restyle {
    at: usize,
    id: u32,
    size: (f64, f64),
    band: f64,
    scale: f64,
    settings: Settings,
}

impl Restyle {
    fn place(&self, page: u32, side: Side) -> Place {
        Place { page, at: self.at, id: self.id, size: self.size, side, scale: self.scale }
    }
}

/// Why the container `id` takes no design, if it takes none: a part of a swimlane has its own layout, an instance of a master keeps its master's look and a group that is not a
/// design's holds members of its own.
fn no_design(page: &Page<'_>, id: u32) -> Result<Option<Problem>, Problem> {
    if !matches!(lists::role(page, id)?, lists::Role::Other) {
        return Ok(Some(Problem::failed(format!(
            "shape {id} is part of a swimlane, which is laid out by its own rules: a design is for a container (an older container style applies to a swimlane)"
        ))));
    }
    let Some(shape) = page.shape_ref(id).and_then(|at| page.doc.shape(&at).cloned()) else { return Ok(None) };
    if shape.master.is_some() {
        return Ok(Some(Problem::failed(format!(
            "shape {id} is an instance of a master, so its look is its master's: a design would replace it, and it is left as its master draws it"
        ))));
    }
    if !shape.children.is_empty() && design::design_of(&shape).is_none() {
        return Ok(Some(Problem::failed(format!(
            "shape {id} is a group with shapes of its own: a design draws the container's members, so it is not put on this group"
        ))));
    }
    Ok(None)
}

/// What a style or heading change needs of each container: where it is in the page's list, its size and the strip's thickness.
fn restyling(doc: &Document, page: u32, ids: &[u32], need_style: bool) -> Result<Vec<Restyle>, Problem> {
    let p = require_containers(doc, page, ids)?;
    let mut out = Vec::new();
    for id in ids {
        let settings = Settings::read(&p, *id)?;
        // A container that has a master and no style row of the gallery draws its master's outline, which a style or a heading would replace by the gallery's.
        if settings.style.is_none() && p.shape_ref(*id).and_then(|at| p.doc.shape(&at)).is_some_and(|shape| shape.master.is_some()) {
            return Err(Problem::failed(format!(
                "shape {id} is an instance of a master and has no container style of the gallery, so its look is its master's: a style or a heading would replace it, and it is left as its master draws it"
            )));
        }
        if need_style && settings.style.is_none() {
            return Err(Problem::failed(format!(
                "shape {id} was not made from the container gallery, so its heading is part of its own drawing: choose a container style for it first (`container.style`)"
            )));
        }
        let (Some(at), Some(b), Some(sheet)) = (p.at(*id), p.bounds(*id)?, p.sheet(*id)) else { continue };
        if p.reader.pose(&sheet).is_turned_or_flipped() {
            return Err(Problem::failed(format!(
                "shape {id} is turned or flipped: a container's style is changed only when it is square to the page"
            )));
        }
        // A design's members are drawn again: words a person typed on one are not taken away.
        if settings.design.is_some()
            && let Some(shape) = p.shape_ref(*id).and_then(|at| p.doc.shape(&at))
        {
            design::check_member_words(shape)?;
        }
        // The strip the container holds of its own (a lane's `DiaCraftContainerBand`: 10 mm, or a "3" style's 12 mm), else the usual one: a heading turned keeps its strip.
        let band = if settings.band > 0.0 { settings.band } else { BAND_INCHES * p.k };
        out.push(Restyle { at, id: *id, size: (b.width(), b.height()), band, scale: p.k, settings });
    }
    Ok(out)
}

/// What a style change did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Styled {
    /// The containers whose look changed.
    pub styled: usize,
    /// The highest `ID` given to a new member of a design, `0` when none was.
    pub highest: u32,
}

/// Room for the members a change of design draws, on a page that holds at most [`MAX_SHAPES_PER_PAGE`] shapes: only what is more than the drawn members it replaces is new to the page.
/// → the `ID`s to give, above the page's and `above`.
fn member_ids(doc: &Document, page: u32, plan: &[Restyle], design: impl Fn(&Restyle) -> Option<&'static Design>, above: u32) -> Result<Ids, Problem> {
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let held = |at: usize| doc.page(page).and_then(|p| p.shapes.get(at)).map_or(0, |shape| design::drawn_members(shape));
    let more =
        plan.iter().filter_map(|r| design(r).map(|d| designs::part_names(d).len().saturating_sub(held(r.at)))).fold(0_usize, usize::saturating_add);
    if count.saturating_add(more) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes, and the designs would draw {more} members more")));
    }
    Ok(Ids::above(highest.max(above)))
}

/// A container style (`container.style`): the look of one of the gallery's styles, or of a design, on the containers, keeping their size, heading text, members and settings. A side the heading was
/// given stays; the old look's own side gives way to the new look's own. `above` is the `ID` the session's high-water mark keeps new members above.
pub fn set_style(doc: &mut Document, page: u32, ids: &[u32], style_id: &str, above: u32) -> Result<Styled, Problem> {
    let style = Look::find(style_id).ok_or_else(|| no_style(style_id))?;
    let plan = restyling(doc, page, ids, false)?;
    if style.design().is_some() {
        let p = require_containers(doc, page, ids)?;
        for r in &plan {
            if let Some(refusal) = no_design(&p, r.id)? {
                return Err(refusal);
            }
            if r.settings.design.is_none()
                && let Some(shape) = p.shape_ref(r.id).and_then(|at| p.doc.shape(&at).cloned())
            {
                design::check_fields(&shape, r.id)?;
            }
        }
    }
    // An older style puts a design's heading back on the container itself, where a field that reads the title's own cells would read the container's.
    if style.design().is_none() {
        let p = require_containers(doc, page, ids)?;
        for r in plan.iter().filter(|r| r.settings.design.is_some()) {
            if let Some(shape) = p.shape_ref(r.id).and_then(|at| p.doc.shape(&at)) {
                design::check_title_fields(shape, r.id)?;
            }
        }
    }
    let mut ids_to_give = member_ids(doc, page, &plan, |_| style.design(), above)?;
    let given = ids_to_give.highest();
    let before = doc.clone();
    for r in &plan {
        let side = design::side_after(r.settings.heading, r.settings.design, style.design());
        match (r.settings.design, style) {
            (None, Look::Older(older)) => restyle(doc, page, r.at, older, side, r.size, r.band)?,
            (_, Look::Designed(d)) => design::apply(doc, r.place(page, side), d, &mut ids_to_give)?,
            (Some(_), Look::Older(older)) => design::remove(doc, r.place(page, side), older, r.band)?,
        }
    }
    settle(doc, &before, page, ids, &[])?;
    // The containers the style changed: one that has the look already is as it was, and is not counted.
    let shape_at = |d: &Document, at: usize| d.page(page).and_then(|p| p.shapes.get(at)).cloned();
    let highest = if ids_to_give.highest() > given { ids_to_give.highest() } else { 0 };
    Ok(Styled { styled: plan.iter().filter(|r| shape_at(doc, r.at) != shape_at(&before, r.at)).count(), highest })
}

/// Heading Style (`container.heading`): the side the heading is on, or the next one round (`None`, Rotate Heading). The containers are brought to their setting. **The side a container's heading is on
/// already is no change**: nothing of it is drawn again (a person's colours on a design's parts stay), and the call that changes no container is no undo step.
pub fn set_heading(doc: &mut Document, page: u32, ids: &[u32], side: Option<Side>) -> Result<Fitted, Problem> {
    set_heading_above(doc, page, ids, side, 0).map(|(fitted, _)| fitted)
}

/// [`set_heading`] with the `ID` the session's high-water mark keeps new members of a design above. → what the fit did and the highest `ID` given (`0` when none was).
pub fn set_heading_above(doc: &mut Document, page: u32, ids: &[u32], side: Option<Side>, above: u32) -> Result<(Fitted, u32), Problem> {
    let mut plan = restyling(doc, page, ids, true)?;
    plan.retain(|r| side.is_none_or(|new| new != r.settings.heading));
    if plan.is_empty() {
        return Ok((Fitted::default(), 0));
    }
    let changing: Vec<u32> = plan.iter().map(|r| r.id).collect();
    let mut ids_to_give = member_ids(doc, page, &plan, |r| r.settings.design, above)?;
    let given = ids_to_give.highest();
    let before = doc.clone();
    for r in &plan {
        let new = side.unwrap_or_else(|| r.settings.heading.next());
        if let Some(d) = r.settings.design {
            design::apply(doc, r.place(page, new), d, &mut ids_to_give)?;
        } else {
            let style = r.settings.style.as_deref().and_then(find_style).ok_or_else(|| Problem::failed("a container's style went away"))?;
            restyle(doc, page, r.at, style, new, r.size, r.band)?;
        }
    }
    settle(doc, &before, page, &changing, &[])?;
    let highest = if ids_to_give.highest() > given { ids_to_give.highest() } else { 0 };
    Ok((refit(doc, page, &changing, false)?, highest))
}

/// Disband Container (`container.disband`): the containers go and the shapes they held stay, as members of the container that held the container, if one did and it is not on a
/// locked layer (one that is is passed over, and noted). A locked container is not disbanded, nor one that holds a shape on a locked layer, whose ties would
/// be rewritten. → how many containers went, and the containers on a locked layer passed over.
pub fn disband(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(usize, Vec<u32>), Problem> {
    let mut named = Unique::new();
    for id in ids {
        named.push(*id);
    }
    let gone: Vec<u32> = named.into_vec();
    let gone_set: HashSet<u32> = gone.iter().copied().collect();
    let (graph, passed) = {
        let p = require_containers(doc, page, &gone)?;
        let mut graph = Graph::new();
        for id in &gone {
            // A flowchart's frame holds the lock on, and it is inert for the lists a Disband releases.
            if Settings::read(&p, *id)?.locked && !is_flowchart_frame(&p, *id)? {
                return Err(Problem::failed(format!("container {id} is locked, so it cannot be disbanded: unlock it first")));
            }
            // A member on a locked layer would have its ties to the container rewritten.
            for m in p.members_of(*id)? {
                if let Some(layer) = p.locked_layer(m)? {
                    return Err(Problem::bad(format!(
                        "shape {m} is on layer {} (\"{}\"), which is locked, and it is a member of container {id}: a disband would rewrite its ties to the container, and a \
                         shape on a locked layer is not edited; unlock the layer first",
                        layer.ix,
                        crate::text::shown(&layer.name, 64)
                    )));
                }
            }
        }
        for id in &gone {
            let above = graph.containers_of(&p, *id)?.into_iter().find(|c| !gone_set.contains(c));
            let members = p.members_of(*id)?;
            graph.leave_many(&p, *id, &members)?;
            if let Some(a) = above {
                // A container on a locked layer takes no member: the shapes are left in none.
                if p.on_locked_layer(a)? {
                    p.pass_over(a);
                } else {
                    for m in &members {
                        graph.join(&p, a, *m, None)?;
                    }
                }
            }
            // The frame that goes leaves the containers it was in, a container on a locked layer too: no tie names a shape that is gone.
            for c in graph.containers_of(&p, *id)? {
                graph.leave(&p, c, *id)?;
            }
        }
        (graph, p.passed_over())
    };
    graph.write(doc, page)?;
    // Only the frames are taken out: what they held stays, and a connector glued to a frame is left with that end free.
    Ok((delete_shapes(doc, page, &gone)?, passed))
}

/// Select Contents (`container.select_contents`): the shapes the containers hold, each once (a query).
pub fn select_contents(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let p = require_containers(doc, page, ids)?;
    let mut out = Unique::new();
    for id in ids {
        for m in p.members_of(*id)? {
            out.push(m);
        }
    }
    Ok(out.into_vec())
}

/// Puts `members` at the end of the list `list`, in that order, on both sides (the wireframe bars and lists a drop fills, `stencil/hooks/wireframe_lists.rs`). The list and the
/// members are on `page`; nothing is laid out.
pub(crate) fn fill_list(doc: &mut Document, page: u32, list: u32, members: &[u32]) -> Result<(), Problem> {
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        for member in members {
            graph.list_put(&p, list, *member, None)?;
        }
        graph
    };
    graph.write(doc, page)?;
    // The members of a classifier list stand in the containers it is in.
    items::after_fill(doc, page, list, members)
}

/// [`fill_list`] for a list whose members are containers and that is no list of lanes (the outer list of a data graphics legend): the list is then given the role row that says it is no part
/// of a swimlane structure, as `add_member` gives one, so that a field container moved afterwards is not laid out as a lane.
pub(crate) fn fill_plain_list(doc: &mut Document, page: u32, list: u32, members: &[u32]) -> Result<(), Problem> {
    fill_list(doc, page, list, members)?;
    keep_plain_lists(doc, page, &[list])
}

/// Makes `member` a member of `container` on both sides (codes 1 and 4) and **nothing else**: the container is not fitted and nothing is laid out. It is what a command that builds a
/// whole structure of known places asks (Insert Legend); a loop, which no command may make, is refused in words.
pub(crate) fn tie_member(doc: &mut Document, page: u32, container: u32, member: u32) -> Result<(), Problem> {
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        graph.join(&p, container, member, None)?;
        graph
    };
    graph.write(doc, page)?;
    Ok(())
}

/// How a shape was put in a container by [`add_member`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Joined {
    pub shape: u32,
    pub container: u32,
}

/// Add to Underlying Container (`container.add_member`): each shape joins the container beneath it, or `container` when one is named. A shape that is in another container
/// leaves it. → the shapes that joined (one already in the container is left out), and the containers to fit.
pub fn add_member(doc: &mut Document, page: u32, ids: &[u32], container: Option<u32>) -> Result<(Vec<Joined>, Fitted), Problem> {
    // A classifier list takes the shapes at its end and is laid out.
    if let Some(c) = container
        && {
            let p = Page::read(doc, page)?;
            p.has(c) && items::is_classifier(&p, c)?
        }
    {
        let fresh = items::insert_items(doc, page, c, ids, None)?;
        return Ok((fresh.into_iter().map(|shape| Joined { shape, container: c }).collect(), Fitted::default()));
    }
    let mut joined: Vec<Joined> = Vec::new();
    // The lists a shape was put in: no fit follows (a list's members lie where they are).
    let mut listed: Vec<u32> = Vec::new();
    // The lists a shape was taken out of, to be laid out again.
    let mut left: Vec<u32> = Vec::new();
    let (graph, passed, moved) = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        // Whether the shapes go into a list the call names, which takes them in order and is not fitted.
        let mut into_list = false;
        if let Some(c) = container {
            if !p.has(c) {
                return Err(not_here(c));
            }
            if !p.takes_members(c)? {
                if !takes_by_call(&p, c)? {
                    return Err(not_a_container(c));
                }
                into_list = true;
            }
        }
        for id in ids {
            if !p.has(*id) {
                return Err(not_here(*id));
            }
            let target = match container {
                Some(c) => c,
                None => match underlying(&p, &mut graph, *id, None)? {
                    Some(c) => c,
                    // The one under it may be on a locked layer, which takes no member: the refusal says so.
                    None => return Err(none_under(&p, *id)?),
                },
            };
            // What the shape holds as the command has the ties now, the shapes it took a moment ago included.
            if graph.would_loop(&p, target, *id)? {
                return Err(membership::holds_words(*id, target));
            }
            if !p.admits(target, *id)? {
                return Err(not_admitted(&p, target, *id)?);
            }
            // A list of no lanes or phases takes the shape at its end: nothing lays it out, and its members move with it.
            if into_list {
                if p.candidate(target)?.locked {
                    return Err(Problem::failed(format!("list {target} is locked, so it takes no new member: unlock it first")));
                }
                if graph.ties(&p, *id)?.contains(crate::draw::ties::IN_LIST, target) {
                    continue;
                }
                // A shape is in one list: the one it was in loses it, so it is not changed under its lock or on a locked layer.
                for old in graph.ties(&p, *id)?.ids(crate::draw::ties::IN_LIST) {
                    if old == target || !p.has(old) {
                        continue;
                    }
                    if p.candidate(old)?.locked {
                        return Err(locked_words(*id, old, "moved to another list"));
                    }
                    if let Some(layer) = p.locked_layer(old)? {
                        return Err(frozen_words(*id, old, &layer, "moved to another list"));
                    }
                    left.push(old);
                }
                graph.list_put(&p, target, *id, None)?;
                joined.push(Joined { shape: *id, container: target });
                listed.push(target);
                continue;
            }
            if lock_shuts_out(&p, target, *id)? {
                return Err(Problem::failed(format!("container {target} is locked, so it takes no new member: unlock it first")));
            }
            let now = graph.containers_of(&p, *id)?;
            if now == [target] {
                continue;
            }
            for c in &now {
                if lock_holds(&p, *c, *id)? {
                    return Err(locked_words(*id, *c, "moved to another container"));
                }
                if let Some(layer) = p.locked_layer(*c)? {
                    return Err(frozen_words(*id, *c, &layer, "moved to another container"));
                }
                graph.leave(&p, *c, *id)?;
            }
            graph.join(&p, target, *id, None)?;
            joined.push(Joined { shape: *id, container: target });
        }
        // The items of a classifier that went into a container, or out of one, go with it.
        let moved: Vec<u32> = joined.iter().filter(|j| !listed.contains(&j.container)).map(|j| j.shape).collect();
        // A container on a locked layer the shapes were over, passed over for the one under it, is noted.
        (graph, p.passed_over(), moved)
    };
    graph.write(doc, page)?;
    keep_plain_lists(doc, page, &listed)?;
    items::sync_items(doc, page, &moved)?;
    // The lists a shape left close up.
    for old in &left {
        items::lay_out_classifier(doc, page, *old)?;
    }
    lists::after_delete(doc, page, &left)?;
    let mut to_fit = Unique::new();
    for j in joined.iter().filter(|j| !listed.contains(&j.container)) {
        to_fit.push(j.container);
    }
    let to_fit = to_fit.into_vec();
    let fitted = if to_fit.is_empty() { Fitted::default() } else { refit(doc, page, &to_fit, false)? };
    Ok((joined, fitted.passed(passed)))
}

/// A list a call put containers in is no list of lanes. Reads a list in no frame whose members are all containers as one, which a plain list becomes the
/// moment it takes its first container, so that it would refuse the next and be laid out as lanes. Each of `named` that reads so now (it was no list of lanes when it was named, or `add_member`
/// would have refused it) is given DiaCraft's role row, which says it is no part of a swimlane structure.
fn keep_plain_lists(doc: &mut Document, page: u32, named: &[u32]) -> Result<(), Problem> {
    let marks: Vec<usize> = {
        let p = Page::read(doc, page)?;
        let mut seen = Unique::new();
        let mut marks = Vec::new();
        for list in named {
            if seen.push(*list)
                && lists::role(&p, *list)? != lists::Role::Other
                && let Some(at) = p.at(*list)
            {
                marks.push(at);
            }
        }
        marks
    };
    for at in marks {
        put_row(doc, page, at, ROLE_ROW, text_cell(NOT_A_PART).with_unit("STR"))?;
    }
    Ok(())
}

/// The refusal of Add to Underlying Container for the shape `id`, under which no container lies that takes members: the words name the container on a locked layer that was passed
/// over, when one was.
fn none_under(page: &Page<'_>, id: u32) -> Result<Problem, Problem> {
    let frozen = page.passed_over().first().copied();
    let layer = match frozen {
        Some(c) => page.locked_layer(c)?.map(|l| (c, l)),
        None => None,
    };
    Ok(match layer {
        Some((c, layer)) => Problem::failed(format!(
            "no container that takes members lies under shape {id}: container {c} is on layer {} (\"{}\"), which is locked, and takes no member; unlock the layer first",
            layer.ix,
            crate::text::shown(&layer.name, 64)
        )),
        None => Problem::failed(format!("no container lies under shape {id}")),
    })
}

/// Attach a shape to a container's edge (`container.attach_edge`): `edge` is `left`, `right`, `top` or `bottom` (0 to 3). The shape becomes a member that sits on that edge,
/// its middle on the line, and stays there as the container is moved or resized (codes 7 to 10). → the shapes moved.
pub fn attach_edge(doc: &mut Document, page: u32, id: u32, container: u32, edge: usize) -> Result<Fitted, Problem> {
    if edge > 3 {
        return Err(Problem::bad("`edge` is left, right, top or bottom"));
    }
    let graph = {
        let p = Page::read(doc, page)?;
        if !p.has(id) {
            return Err(not_here(id));
        }
        if !p.has(container) || !p.takes_members(container)? {
            return Err(not_a_container(container));
        }
        let mut graph = Graph::new();
        if graph.would_loop(&p, container, id)? {
            return Err(Problem::bad(format!("shape {id} holds container {container}: a container is not attached to what it holds")));
        }
        if lock_shuts_out(&p, container, id)? {
            return Err(Problem::failed(format!("container {container} is locked, so it takes no new member: unlock it first")));
        }
        for c in graph.containers_of(&p, id)?.into_iter().filter(|c| *c != container) {
            if lock_holds(&p, c, id)? {
                return Err(locked_words(id, c, "moved to another container"));
            }
            if let Some(layer) = p.locked_layer(c)? {
                return Err(frozen_words(id, c, &layer, "moved to another container"));
            }
            graph.leave(&p, c, id)?;
        }
        graph.join(&p, container, id, Some(edge))?;
        graph
    };
    graph.write(doc, page)?;
    // Put it on the edge now: the shapes on the container's edges go to the edges the container has.
    let moves = {
        let p = Page::read(doc, page)?;
        let to = p.bounds(container)?.ok_or_else(|| Problem::failed("the container has no box"))?;
        fit::edge_moves(&p, container, &to)?
    };
    let mut out = Fitted::default();
    if !moves.is_empty() {
        super::shapes::move_each(doc, page, &moves)?;
        out.moved = moves.iter().map(|(m, _)| *m).collect();
    }
    Ok(out)
}

/// What a container says of itself, for the Container Format tab and the `container.info` query.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub id: u32,
    pub style: Option<String>,
    pub heading: Side,
    pub resize: Resize,
    /// In paper inches.
    pub margin: f64,
    pub locked: bool,
    pub members: Vec<u32>,
    /// The containers that hold it.
    pub inside: Vec<u32>,
    /// The heading's words, the first [`MAX_TITLE_CHARS`] characters of them.
    pub title: String,
    /// The shape that holds the heading's words: the title member of a design, else the container.
    pub text_shape: u32,
    /// Whether a design can be put on it.
    pub takes_designs: bool,
    /// For a container of a reference style that a drawing holds (a master of that universal name), the DiaCraft style nearest to it.
    pub nearest: Option<&'static str>,
    /// Whether a selection of it brings the Container Format tab: not for a container that holds `User.msvSDContainerNoRibbon` TRUE, a cross-functional flowchart's frame, lane or
    /// phase among them, nor for a UML classifier.
    pub format_tab: bool,
    /// Whether the window's container commands act on it: not on a list that holds the row, nor on a UML classifier, as before a change. The frame, a lane, a phase, a pool and every other
    /// container are acted on, though a selection of them brings no tab.
    pub window_acts: bool,
    /// Whether its Lock Container is fixed, so that `container.lock` refuses it: a cross-functional flowchart's frame.
    pub lock_fixed: bool,
}

/// The categories the shape `id` of page `page` names in `User.msvShapeCategories`, its own or its master's: what [`list_place`] takes of a shape being dragged.
/// Empty for a shape that is not in the page's own list (a group's member joins nothing), for a row it lacks and for a number. At most [`page::MAX_CATEGORIES`] words. The shape is
/// found by its `ID` among the page's top-level shapes: no sheet but its own is read.
pub fn shape_categories(doc: &Document, page: u32, id: u32) -> Result<Vec<String>, Problem> {
    let Some(shapes) = doc.page(page).map(|p| &p.shapes) else { return Ok(Vec::new()) };
    let Some(at) = shapes.iter().position(|s| s.id == id).and_then(|n| u32::try_from(n).ok()) else { return Ok(Vec::new()) };
    let sheet = SheetRef::Shape(ShapeRef { owner: diacraft_doc::Owner::Page(page), path: vec![at] });
    let work = page::Work::new();
    page::categories_of(&super::Reader::new(doc), &work, &sheet, "msvShapeCategories")
}

/// Whether a selection of the container `id` brings the Container Format tab, and whether the window's container commands act on it (seed
/// Census). → `(format_tab, window_acts)`.
///
/// **No tab** for a container that holds `User.msvSDContainerNoRibbon` TRUE, its own or inherited: the lists of a cross-functional flowchart, and its frame, lanes, phases and separators, a BPMN
/// pool and lane, a UML Activity's containers and a legend's containers all hold it. And none for a UML classifier, whatever its row says. A container with no such row, or with it FALSE, brings it.
///
/// **The commands act** on every container but a list (typed `List`) that holds the row and a UML classifier, as before a change: the frame, the lanes and the phases hold the row and bring
/// no tab, and the commands act on them all the same.
fn format_tab_and_acts(p: &Page<'_>, id: u32) -> Result<(bool, bool), Problem> {
    let no_ribbon = settings::no_ribbon(p, id)?;
    let classifier = items::is_classifier(p, id)?;
    let a_list = p.typed(id) == Some("List");
    Ok((!no_ribbon && !classifier, !(a_list && (no_ribbon || classifier))))
}

/// For each shape that is no container, the containers that hold it.
pub type HeldBy = Vec<(u32, Vec<u32>)>;

/// What each of `ids` is: a container's settings and members, and for a shape that is no container the containers that hold it (what the window lights when a member is
/// selected).
pub fn describe(doc: &Document, page: u32, ids: &[u32]) -> Result<(Vec<Info>, HeldBy), Problem> {
    let p = Page::read(doc, page)?;
    let mut out = Vec::new();
    let mut held_by: HeldBy = Vec::new();
    for id in ids {
        if p.has(*id) && !p.is_container(*id) {
            let holders = p.containers_of(*id)?;
            if !holders.is_empty() {
                held_by.push((*id, holders));
            }
            continue;
        }
        if !p.has(*id) {
            continue;
        }
        let s = Settings::read(&p, *id)?;
        let (format_tab, window_acts) = format_tab_and_acts(&p, *id)?;
        let (title, text_shape) = heading_of(&p, *id)?;
        let takes_designs = no_design(&p, *id)?.is_none();
        let nearest = if s.style.is_none() { nearest_style(&p, *id) } else { None };
        out.push(Info {
            id: *id,
            nearest,
            format_tab,
            window_acts,
            lock_fixed: lock_fixed(&p, *id)?,
            style: s.style.clone(),
            heading: s.heading,
            resize: s.resize,
            margin: if p.k > 0.0 { s.margin / p.k } else { s.margin },
            locked: s.locked,
            members: p.members_of(*id)?,
            inside: p.containers_of(*id)?,
            title,
            text_shape,
            takes_designs,
        });
    }
    Ok((out, held_by))
}

/// The style nearest to the master of container `id`, when the master is one of the reference gallery's styles (by its universal name, or its name).
fn nearest_style(page: &Page<'_>, id: u32) -> Option<&'static str> {
    let at = page.shape_ref(id)?;
    let master = page.doc.master(page.doc.shape(&at)?.master?)?;
    reference::nearest_style(master.name_u.as_deref().or(master.name.as_deref())?)
}

/// The words of the heading of container `id` and the shape that holds them: a design's title member, else the container, whose own words or its master's it shows.
fn heading_of(page: &Page<'_>, id: u32) -> Result<(String, u32), Problem> {
    let Some(at) = page.shape_ref(id) else { return Ok((String::new(), id)) };
    let Some(shape) = page.doc.shape(&at) else { return Ok((String::new(), id)) };
    let title = design::design_of(shape)
        .filter(|_| shape.kind == ShapeType::Group)
        .and_then(|_| design::title_place(shape))
        .and_then(|n| shape.children.get(n));
    let (parts, holder) = match title {
        Some(member) => (member.text.as_deref().map(|t| &t.parts), member.id),
        None => (shape.text.as_deref().or_else(|| super::text_edit::master_text(page.reader.resolver(), &at)).map(|t| &t.parts), id),
    };
    let mut words = String::new();
    let mut count = 0_usize;
    for part in parts.into_iter().flatten() {
        page.work.charge(1)?;
        if let TextPart::Chars(chars) = part {
            let room = MAX_TITLE_CHARS.saturating_sub(count);
            words.extend(chars.chars().take(room));
            count = count.saturating_add(chars.chars().take(room).count());
        }
    }
    Ok((words, holder))
}

/// What a move, a drop or a paste of `ids` did to membership, and the fitting that followed. A page none of whose shapes may be a container
/// is told by the session's index of its chunks and is not read (`page_index.rs`); any other is read whole. A shape of a locked container that was moved out of it is
/// refused in words. → the containers fitted, and those on a locked layer passed over, which the command notes.
pub(crate) fn arrive(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Fitted, Problem> {
    arrive_but(doc, page, ids, &HashSet::new())
}

/// [`arrive`] where the shapes `still` among `ids` did not go anywhere (a move's locks left them where they were): they join and leave nothing, and are counted among
/// the shapes moved for what the others are to them as before.
pub(crate) fn arrive_but(doc: &mut Document, page: u32, ids: &[u32], still: &HashSet<u32>) -> Result<Fitted, Problem> {
    arrive_with_zone(doc, page, ids, still, Zone::BoxAndBand, &HashMap::new())
}

/// [`arrive_but`] with the zone a classifier list takes a shape by named: a paste gives the box alone. `copies` names, for a duplicate, the shape each of `ids` was copied from:
/// a copy of an item of a classifier list joins that list right after its source, and takes no zone test (census answer).
pub(crate) fn arrive_with_zone(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    still: &HashSet<u32>,
    zone: Zone,
    copies: &HashMap<u32, u32>,
) -> Result<Fitted, Problem> {
    if ids.is_empty() || !super::page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(Fitted::default());
    }
    let (graph, affected, passed, arrived) = {
        let p = Page::read(doc, page)?;
        if p.containers.is_empty() {
            return Ok(Fitted::default());
        }
        let mut graph = Graph::new();
        // A member of a locked container stays in it, and where it is moved to must still be in it.
        let moved: HashSet<u32> = ids.iter().copied().collect();
        for id in ids {
            if !p.has(*id) {
                continue;
            }
            for c in p.containers_of(*id)? {
                if moved.contains(&c) {
                    continue;
                }
                if !lock_holds(&p, c, *id)? {
                    continue;
                }
                let (Some(me), Some(b)) = (p.bounds(*id)?, p.candidate(c)?.rect) else { continue };
                if !b.contains(me.centre()) {
                    return Err(locked_words(*id, c, "moved out of it"));
                }
            }
        }
        let (affected, arrived) = arrive_all(&p, &mut graph, ids, still, zone, copies)?;
        (graph, affected, p.passed_over(), arrived)
    };
    graph.write(doc, page)?;
    // Before the layouts: an item that went into another classifier is given its inside width again by that one's.
    items::restore_widths(doc, page, &arrived.left)?;
    for list in arrived.lists {
        items::lay_out_classifier(doc, page, list)?;
    }
    let fitted = if affected.is_empty() { Fitted::default().passed(passed) } else { refit(doc, page, &affected, false)?.passed(passed) };
    // A lane or a phase that was moved is put in its place in its list by where it lies, and the list is laid out again.
    lists::after_move(doc, page, ids)?;
    Ok(fitted)
}

/// Membership after a drop, a move or a paste of `ids`: first the classifier lists (a shape that joins one is its item and not a member of the container round it for its own
/// place), then the containers, then the items take the containers their classifier is in. → the containers whose members changed, and what the move did to the
/// classifiers.
fn arrive_all(
    p: &Page<'_>,
    graph: &mut Graph,
    ids: &[u32],
    still: &HashSet<u32>,
    zone: Zone,
    copies: &HashMap<u32, u32>,
) -> Result<(Vec<u32>, items::Arrived), Problem> {
    let classifiers = items::Classifiers::read(p)?;
    let arrived = items::arrive(p, &classifiers, graph, ids, still, zone, copies)?;
    let rest: Vec<u32> = ids.iter().copied().filter(|id| !arrived.items.contains(id)).collect();
    let mut affected = Unique::new();
    for c in arrive_in(p, graph, &rest, still)? {
        affected.push(c);
    }
    let mut follow: Vec<(u32, Vec<u32>)> = arrived.joined.clone();
    for id in ids {
        if let Some(items) = classifiers.items_of(*id) {
            follow.push((*id, items.to_vec()));
        }
    }
    for c in items::follow_containers(p, &classifiers, graph, &follow)? {
        affected.push(c);
    }
    // A classifier whose items changed is a different size: the containers it is in are fitted to it.
    for list in &arrived.lists {
        for c in graph.containers_of(p, *list)? {
            affected.push(c);
        }
    }
    Ok((affected.into_vec(), arrived))
}

/// The containers `ids` are in, for a caller that fits them after a change that took shapes out (a delete): containers that are not among `ids` themselves.
pub(crate) fn holding(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let p = Page::read(doc, page)?;
    if p.containers.is_empty() {
        return Ok(Vec::new());
    }
    let named: HashSet<u32> = ids.iter().copied().collect();
    let mut out = Unique::new();
    for id in ids {
        for c in p.containers_of(*id)? {
            if !named.contains(&c) {
                out.push(c);
            }
        }
    }
    // The lists that held a lane or a phase that goes are laid out again after it.
    for list in lists::holding_lists(&p, ids)? {
        if !named.contains(&list) {
            out.push(list);
        }
    }
    // So are the classifier lists that held an item that goes.
    let classifiers = items::Classifiers::read(&p)?;
    for list in items::lists_of_items(&p, &classifiers, ids) {
        if !named.contains(&list) {
            out.push(list);
        }
    }
    Ok(out.into_vec())
}

/// Fits containers after a change that took shapes out of them (a delete): each follows its own Automatic Resize setting. → what the fit did (a container on a locked layer is
/// passed over).
pub(crate) fn fit_after(doc: &mut Document, page: u32, containers: &[u32]) -> Result<Fitted, Problem> {
    if containers.is_empty() {
        return Ok(Fitted::default());
    }
    // A classifier list closes its gap first, then the containers that hold it are fitted to it.
    let mut fit = Unique::new();
    let mut classifiers = Vec::new();
    {
        let p = Page::read(doc, page)?;
        for c in containers {
            if p.has(*c) && items::is_classifier(&p, *c)? {
                classifiers.push(*c);
                for outer in p.containers_of(*c)? {
                    fit.push(outer);
                }
            } else {
                fit.push(*c);
            }
        }
    }
    for list in classifiers {
        items::lay_out_classifier(doc, page, list)?;
    }
    let fit = fit.into_vec();
    let fitted = refit(doc, page, &fit, false)?;
    lists::after_delete(doc, page, &fit)?;
    Ok(fitted)
}

/// A container's outline to make again for the size it was given.
struct Outline {
    at: usize,
    style: &'static StyleSpec,
    side: Side,
    size: (f64, f64),
    band: f64,
}

/// Fits the containers that hold shapes that `ids` changed in size (a resize): after a command that did not move them across a container's edge. The shapes on the edges of a
/// container that was resized by hand go to the edges. → what the fit did: the containers resized, and those on a locked layer passed over.
pub(crate) fn changed(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Fitted, Problem> {
    let (holders, own) = {
        let p = Page::read(doc, page)?;
        if p.containers.is_empty() {
            return Ok(Fitted::default());
        }
        let mut holders = Unique::new();
        let mut own: Vec<u32> = Vec::new();
        for id in ids {
            for c in p.containers_of(*id)? {
                holders.push(c);
            }
            if p.is_container(*id) {
                own.push(*id);
            }
        }
        (holders.into_vec(), own)
    };
    let mut fitted = Fitted::default();
    if !holders.is_empty() {
        fitted = refit(doc, page, &holders, false)?;
    }
    let mut moves: Vec<(u32, (f64, f64))> = Vec::new();
    let mut again: Vec<Outline> = Vec::new();
    {
        let p = Page::read(doc, page)?;
        for id in own {
            let Some(to) = p.bounds(id)? else { continue };
            moves.extend(fit::edge_moves(&p, id, &to)?);
            // The outline of a container of the gallery is made again for the size it was given.
            let settings = Settings::read(&p, id)?;
            if let (Some(style), Some(at)) = (settings.style.as_deref().and_then(find_style), p.at(id)) {
                again.push(Outline { at, style, side: settings.heading, size: (to.width(), to.height()), band: settings.band });
            }
        }
    }
    if !again.is_empty() {
        let before = doc.clone();
        for o in &again {
            regeometry(doc, page, o.at, o.style, o.side, o.size, o.band)?;
        }
        settle(doc, &before, page, ids, &[])?;
    }
    if !moves.is_empty() {
        super::shapes::move_each(doc, page, &moves)?;
    }
    // A lane resized makes the lanes after it make room, a phase takes from the next one, the length of the lanes follows the frame.
    lists::after_resize(doc, page, ids)?;
    Ok(fitted)
}

/// Whether the shape at `at` (`None` for one that is not on the page) holds members: its own or its master's `Relationships` has a call of code 1. A shape that is not at the
/// top of the page's list does not.
pub(crate) fn holds_members(reader: &super::Reader<'_>, at: Option<ShapeRef>) -> Result<bool, Problem> {
    let Some(at) = at else { return Ok(false) };
    if at.path.len() != 1 {
        return Ok(false);
    }
    let found = reader.resolver().resolve(&SheetRef::Shape(at), &diacraft_doc::CellAddr::direct("Relationships"));
    Ok(ties::Ties::of_cell(found.and_then(|f| f.formula.cell)).holds_parts())
}

/// `ids` and what the containers among them hold, nested ones too: what a copy or a delete of a container takes.
pub(crate) fn with_contents(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    require_page(doc, page)?;
    let work = Work::new();
    let mut any = false;
    {
        let reader = super::Reader::new(doc);
        // Where each shape named is, in one walk of the page, where a search for each walked the page from its top for each.
        let named = super::scan::Named::of(doc, page, ids.iter().copied())?;
        for id in ids {
            work.charge(4)?;
            if holds_members(&reader, named.get(*id).cloned())? {
                any = true;
                break;
            }
        }
    }
    if !any {
        return Ok(ids.to_vec());
    }
    let p = Page::read(doc, page)?;
    let mut out = Unique::new();
    for id in ids {
        out.push(*id);
    }
    let have: Vec<u32> = ids.iter().copied().filter(|id| p.has(*id)).collect();
    for m in p.contents(&have)? {
        out.push(m);
    }
    Ok(out.into_vec())
}

/// What a delete or a cut reads of the containers and the lists of a page (`draw::protect::deletable_with`, which holds the rule): one read of the page, its work charged.
pub(crate) struct Holders<'a>(Page<'a>);

impl<'a> Holders<'a> {
    pub(crate) fn read(doc: &'a Document, page: u32) -> Result<Holders<'a>, Problem> {
        require_page(doc, page)?;
        Ok(Holders(Page::read(doc, page)?))
    }

    /// What the shape `id` holds as a whole: a container's members, then a list's, each once, as a delete of it takes them. Empty for a shape that holds none and for an `ID`
    /// that is not a shape of the page's list.
    pub(crate) fn parts(&self, id: u32) -> Result<Vec<u32>, Problem> {
        self.0.parts_of(id)
    }

    /// Whether the shape is a list: typed `List`, or holding shapes as a list does (code 2 of its `Relationships`).
    pub(crate) fn is_list(&self, id: u32) -> Result<bool, Problem> {
        Ok(self.is_typed_list(id) || !self.0.list_members_of(id)?.is_empty())
    }

    /// Whether the shape's `User.msvStructureType` says `List`, whatever it holds ([`Holders::is_list`] also takes a shape that holds members as a list does and is typed nothing).
    pub(crate) fn is_typed_list(&self, id: u32) -> bool {
        self.0.typed(id) == Some("List")
    }

    /// Whether the shape is the frame of a Cross-Functional Flowchart or of a BPMN pool, with its lists or without them.
    pub(crate) fn is_frame(&self, id: u32) -> Result<bool, Problem> {
        Ok(lists::role(&self.0, id)? == lists::Role::Frame || is_pool_frame(&self.0, id)?)
    }

    /// The items of the list `id` alone, in the order it names them (code 2 of its `Relationships`): the lanes of a list of lanes. [`Holders::parts`] gives its members as a container
    /// (code 1) too, which a file holds for a shape that stands in one of the lanes.
    pub(crate) fn list_members_of(&self, id: u32) -> Result<Vec<u32>, Problem> {
        self.0.list_members_of(id)
    }

    /// Whether the container keeps what it holds when it is itself kept: a locked container (Lock Container) and one on a locked layer lose no member.
    /// A flowchart's frame keeps nothing of its flowchart by its Lock Container ([`lock_holds`]), which [`Holders::lock_holds`] asks of what it holds besides.
    pub(crate) fn keeps(&self, id: u32) -> Result<bool, Problem> {
        let locked = Settings::read(&self.0, id)?.locked && !is_flowchart_frame(&self.0, id)?;
        Ok(locked || self.0.on_locked_layer(id)?)
    }

    /// Whether Lock Container of `container` holds the shape `id` ([`lock_holds`]).
    pub(crate) fn lock_holds(&self, container: u32, id: u32) -> Result<bool, Problem> {
        lock_holds(&self.0, container, id)
    }

    /// Whether the shape is on a locked layer, which a flowchart's frame asked as one is asked for without Lock Container (`draw::protect`).
    pub(crate) fn on_locked_layer(&self, id: u32) -> Result<bool, Problem> {
        self.0.on_locked_layer(id)
    }

    /// Where the shape `id` is on the page.
    pub(crate) fn shape_ref(&self, id: u32) -> Option<ShapeRef> {
        self.0.shape_ref(id)
    }

    /// The frame of the Cross-Functional Flowchart whose list of lanes `list` is, with that structure's list of phases. `None` for any other shape, for a list in no frame and for
    /// a BPMN pool's frame: a pool that DiaCraft made says so in its own row, and one from a file by the category `Pool` of its frame (M12).
    pub(crate) fn flowchart_of(&self, list: u32) -> Result<Option<(u32, Option<u32>)>, Problem> {
        flowchart_of(&self.0, list)
    }

    /// The frame of the BPMN pool whose list of lanes `list` is, told as [`Holders::flowchart_of`] tells a pool. `None` for any other shape.
    pub(crate) fn pool_of(&self, list: u32) -> Result<Option<u32>, Problem> {
        let Some(structure) = lists::structure_of(&self.0, list)? else { return Ok(None) };
        let Some(frame) = structure.frame.filter(|_| structure.lanes == list) else { return Ok(None) };
        Ok(is_pool_frame(&self.0, frame)?.then_some(frame))
    }

    /// Whether the shape stands in a container or a list.
    pub(crate) fn stands_in_one(&self, id: u32) -> Result<bool, Problem> {
        Ok(!self.0.containers_of(id)?.is_empty() || self.0.list_of(id)?.is_some())
    }
}

/// [`Holders::flowchart_of`] on a page read.
fn flowchart_of(page: &Page<'_>, list: u32) -> Result<Option<(u32, Option<u32>)>, Problem> {
    let Some(structure) = lists::structure_of(page, list)? else { return Ok(None) };
    let Some(frame) = structure.frame.filter(|_| structure.lanes == list) else { return Ok(None) };
    Ok((!is_pool_frame(page, frame)?).then_some((frame, structure.phases)))
}

/// Whether the Lock Container of the container `id` is fixed, so that `container.lock` refuses it and the window offers none: the frame of a cross-functional flowchart, whose lock
/// the reference holds on and offers no command for (observed, census), and no BPMN pool's frame (owner ruling, 2026-12-06,
/// Q-LOCKFRAME (a)). The command, `container.info` and so the window ask here.
fn lock_fixed(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    if lists::role(page, id)? != lists::Role::Frame {
        return Ok(false);
    }
    let Some(structure) = lists::structure_of(page, id)? else { return Ok(false) };
    Ok(flowchart_of(page, structure.lanes)?.is_some_and(|(frame, _)| frame == id))
}

/// Refuses a delete or a cut (`what`: "deleted", "cut") that would take a member of a locked container off the page: what goes is `split`'s shapes and the `connectors` that a
/// delete takes with them. A container that goes is not asked about what it holds, so a locked container deleted with its members refuses nothing.
///
/// **Every shape that goes is asked about, the held ones too** (owner ruling, 2026-12-06, Q-LOCKEDGE (a)): a shape that a container which goes holds, and
/// that a locked container which stays holds as well, is not taken away, whether or not a connector is glued to what goes. The whole command is refused.
pub(crate) fn check_delete(doc: &Document, page: u32, split: &super::protect::Deletable, connectors: &[u32], what: &str) -> Result<(), Problem> {
    let p = Page::read(doc, page)?;
    if p.containers.is_empty() {
        return Ok(());
    }
    let leaving: Vec<u32> = split.taken().into_iter().chain(connectors.iter().copied()).collect();
    let going: HashSet<u32> = leaving.iter().copied().collect();
    let classifiers = items::Classifiers::read(&p)?;
    for id in &leaving {
        if let Some(c) = locked_holder(&p, *id, &going)? {
            return Err(locked_words(*id, c, what));
        }
        // An item of a classifier under Lock Container is not deleted or cut alone: the list loses no item.
        if let Some(list) = classifiers.holder_of(*id)
            && !going.contains(&list)
            && Settings::read(&p, list)?.locked
        {
            return Err(locked_words(*id, list, what));
        }
    }
    Ok(())
}

/// Rewrites the `Relationships` of the shapes at `hits` with the ties given.
fn write_back(doc: &mut Document, page: u32, hits: Vec<(usize, ties::Ties)>) -> Result<(), Problem> {
    for (at, mut ties) in hits {
        ties.drop_emptied(&[ties::MEMBERS]);
        let source = ties.print();
        let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
        let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
        let mut counted = shape.counted_sheet();
        if source == "SUM()" {
            counted.remove_cell(&diacraft_doc::CellAddr::direct("Relationships"));
        } else {
            let old = counted.sheet.cell("Relationships").cloned();
            let mut cell = diacraft_doc::Cell::with_formula(&source, Some(diacraft_doc::Value::from_text("0")));
            cell.unit = old.and_then(|c| c.unit);
            counted.set_cell(&diacraft_doc::CellAddr::direct("Relationships"), cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
    }
    Ok(())
}

/// After shapes were taken out: every tie that names one of them goes, on the shapes that stay, so that a new shape never takes a deleted one's place in a container. One walk
/// of the page's list.
pub(crate) fn release(doc: &mut Document, page: u32, gone: &BTreeSet<u32>) -> Result<(), Problem> {
    if gone.is_empty() {
        return Ok(());
    }
    let gone_set: HashSet<u32> = gone.iter().copied().collect();
    let hits: Vec<(usize, ties::Ties)> = {
        let Some(p) = doc.page(page) else { return Ok(()) };
        let work = Work::new();
        let mut hits = Vec::new();
        for (at, shape) in p.shapes.iter().enumerate() {
            work.charge(1)?;
            let Some(cell) = shape.sheet.cell("Relationships") else { continue };
            let diacraft_doc::FormulaSlot::Local(formula) = &cell.formula else { continue };
            work.charge(formula.source.len() / 64)?;
            if !super::remap::sheet_refs(&formula.source).iter().any(|(_, _, id)| gone.contains(id)) {
                continue;
            }
            // A formula that is not a list of ties is left as it is.
            let mut ties = ties::Ties::of_cell(Some(cell));
            if !ties.is_rewritable() {
                continue;
            }
            if ties.forget_many(&gone_set) {
                hits.push((at, ties));
            }
        }
        hits
    };
    write_back(doc, page, hits)
}

/// After a paste: the ties of the copies name only copies. A copy's ties were renumbered where they named a shape that was copied too (`remap`); a tie to a shape that was not
/// copied is taken out. `copies` is the `ID`s of the copies. The copies then join the container they were put inside (`arrive`). **A loop among the copies is broken**
/// (the copies of a tree are a tree, and a loop a library caller wrote by hand is not copied as one), and the notes say so; the copies are looked at again only
/// when some of them tie others. → the notes.
pub(crate) fn repair_copies(doc: &mut Document, page: u32, copies: &HashSet<u32>) -> Result<Vec<String>, Problem> {
    let (hits, linked) = {
        let Some(p) = doc.page(page) else { return Ok(Vec::new()) };
        let work = Work::new();
        let mut hits = Vec::new();
        let mut linked = false;
        for (at, shape) in p.shapes.iter().enumerate() {
            work.charge(1)?;
            if !copies.contains(&shape.id) {
                continue;
            }
            let Some(cell) = shape.sheet.cell("Relationships") else { continue };
            work.charge(cell.formula.text().map_or(0, str::len) / 64)?;
            let mut ties = ties::Ties::of_cell(Some(cell));
            if !ties.is_rewritable() {
                continue;
            }
            let all = ties.all_ids();
            let outside: HashSet<u32> = all.iter().copied().filter(|id| !copies.contains(id)).collect();
            // A copy that names a copy.
            linked |= all.len() > outside.len();
            if !outside.is_empty() && ties.forget_many(&outside) {
                hits.push((at, ties));
            }
        }
        (hits, linked)
    };
    write_back(doc, page, hits)?;
    if !linked {
        return Ok(Vec::new());
    }
    let broken = cycles::untangle_page(doc, page, Some(copies))?;
    Ok(if broken.is_empty() { Vec::new() } else { vec![cycles::loop_words(page, &broken)] })
}
