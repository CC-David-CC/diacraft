//! The model: a page's cells, repaired into a tree and styled, become the pages, layers, shapes, outlines, fill and groups of a
//! [`Document`], the ShapeSheet, in two passes that each visit every cell once and charge it.
//!
//! * **The first pass** ([`walk`]) takes the cells parents first, in drawing order: it gives each its id (from 1 across the page and its groups, the ids of connectors reserved), its
//!   style and colours, its box with a collapsed container's expansion, and takes in the extent of the drawing, from which [`pages`] makes the tiles: the grid the page is,
//!   and the origin of the y flip.
//! * **The connectors** ([`edges`]) are made between the two, one after another in drawing order: each end placed on its shape's outline ([`ends`], [`perimeter`]) and glued, the
//!   rows the connectors add to the connection points of a shape ([`points`]) kept for the shape's turn, the ends on other connectors ([`onto`]), the route ([`route`]), the line ends ([`arrows`]) and the labels ([`labels`]). They
//!   are in `built` when the second pass reaches their parents, which take them as members, with the shapes of their labels after them.
//! * **The second pass** ([`shapes`]) takes them children first, so that a group holds its members when it is made: each vertex becomes a [`Shape`] whose cells are the frame
//!   ([`groups`] measures it in its group's frame), the look ([`fill`], [`outlines`]) and the locks ([`protect`]), with the layers' rows ([`layers`]) on the page's sheet.
//!
//! **The document starts as [`Document::empty`] with the root style of a new drawing**, which every shape is linked to, as the shapes of every other reader are, so that a cell no
//! reader writes reads the same default in each. Every cell, row and section is counted in bytes by the sizes of the model's own types as it is made ([`cost`]), and a shape that
//! would pass [`Limits::max_model_bytes`] is refused in words: no page of a million cells is built whole.
//!
//! **The inline stencils** are [`stencil`], and **the pictures, background pages and page colours** are [`images`]. **The text and the data**
//! are [`text`] and [`data`]: the label as the shape's text with its fields, the properties, links, tooltip and tags as rows and cells, and the page's and the file's own data; what waits
//! for the last page (a link to a page that comes later, the count of pages) is [`fixups`], made right when the file is read.

mod arrows;
#[cfg(kani)]
pub(super) mod charge_proofs;
mod cost;
mod data;
mod edges;
mod ends;
mod fill;
mod fixups;
mod groups;
mod images;
mod kit;
mod labels;
mod layers;
pub mod library;
mod lookup;
mod onto;
mod outlines;
mod pages;
mod perimeter;
mod placeholders;
mod points;
mod protect;
mod route;
mod shapes;
mod stencil;
mod text;
mod walk;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellName, Cells, DocError, Document, ForeignData, FormulaSlot, Sheet, Text};
use diacraft_sort::SharedSort as _;

pub use onto::{MIDDLE_X, MIDDLE_Y};
pub(crate) use pages::{Names, page_name};
/// What the reader of inline stencils builds at most, which the writer of them holds to.
pub(crate) use stencil::{ARC_ROWS, MAX_FIGURES, MAX_STENCIL_ROWS, SIZE_RANGE};

use crate::cells::{Graph, Role};
use crate::decode;
use crate::error::{DrawioError, shown};
use crate::file::{Mxfile, PageSettings, PageSource};
use crate::limits::Limits;
use crate::report::{NAME_CHARS, Reading, page_case, warn};
use crate::style::StyleCache;
use groups::Frame;
use kit::Forms;

/// The shapes a read builds, in the order their cells' pages come, and what it counts as it builds them.
pub(crate) struct Builder {
    /// Each distinct style text, parsed once for the whole read.
    styles: StyleCache,
    /// Each formula of an outline, parsed once.
    parsed: HashMap<String, FormulaSlot>,
    /// What the model holds, in bytes, against the budget of memory.
    tally: cost::Tally,
    /// The stand-ins, by name (S-R13).
    approx: Approx,
    /// The library shapes marked to be drawn as DiaCraft's masters, by their key (S-R50).
    drawn: Approx,
    /// What the pictures keep, and the pages waiting for the last page to be put behind.
    pictures: images::State,
    /// The cells that turned on `glass`, `sketch`, `comic` and `rough`, in that order.
    effects: [u64; 4],
    /// The name of the page being built, for the cases of a warning.
    label: String,
    /// The inline stencils of the page being built, each decoded once.
    stencils: stencil::Stencils,
    /// The indexes of property lists that the placeholders of a page look names up in.
    lookups: lookup::Lookups,
    /// What waits for the last page: a link to a page that comes later, the count of pages.
    fixups: Vec<fixups::Fixup>,
    /// The pages read so far by the id the file gave them, with the name each has in the drawing: the first page of an id keeps it.
    page_names: HashMap<String, Arc<str>>,
    /// A read that only counts ([`crate::count`]) lets each shape go once it is charged: what it let go, in the bytes of the tally.
    let_go: Option<u64>,
    /// The drawing's root is charged ([`cost::BASE`]): with the first page.
    based: bool,
    /// The bytes of the text of a shape's or a page's properties that were charged when their rows were reserved ([`data`]), which the sheet that holds them is charged for again when it is
    /// made: the sheet's charge leaves them out, so that the text is paid for once.
    paid: usize,
}

/// The cells of a connector, or of a label of one, that a later label of the page may move ([`Builder::shift_edge_shape`]).
const MOVED: [&str; 6] = ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY"];

/// The refusal of a drawing past a limit of the model (`Document::check_limits`).
pub(crate) fn past_limits(e: DocError) -> DrawioError {
    DrawioError::too_complex(format!("The drawing is past a limit of the model: {e}."))
}

/// What one page's shapes need to know of the page.
struct PageFacts<'a> {
    /// The page's place among the drawing's pages, from 0 (the connectors to route name it).
    position: u32,
    layout: pages::Layout,
    /// The page has more than one layer, so that each shape names its own.
    layered: bool,
    /// Shapes on a hidden sole layer carry its visibility because the page has no layer row.
    hidden_sole_layer: bool,
    /// The page's `shadow="1"`.
    shadow: bool,
    /// The `def` values of the page, which `image=def(n)` names (S-R3).
    defs: &'a [String],
    /// What the text of the page's shapes needs.
    text: TextFacts<'a>,
}

/// What the text and data of a page's shapes need to know of the page: its cells, for the ancestors a placeholder looks through, the file's `vars`, the page's name and place, and
/// whether its model has `math` on.
struct TextFacts<'a> {
    graph: &'a Graph,
    vars: &'a [(String, String)],
    /// The page's name in the drawing.
    name: &'a str,
    /// The page's place among the pages, from 1: what `%pagenumber%` shows.
    number: usize,
    /// How many pages the drawing has so far: what `%pagecount%` shows until the last page is read.
    count: usize,
    math: bool,
    /// The page's `id` in the drawing.
    page_id: u32,
}

/// A shape on its way to being made: what a stub of a later task may add to (its text, a picture) before it is put together.
struct ShapeOut {
    id: u32,
    sheet: Sheet,
    text: Option<Arc<Text>>,
    foreign: Option<Arc<ForeignData>>,
    /// The rows the cell's properties became, for the fields of its text.
    props: data::Props,
}

/// The most distinct stand-in names counted apart; the rest are counted together.
const MAX_APPROX_NAMES: usize = 256;

/// The stand-ins of a read, counted by the name of the shape they stand for.
#[derive(Default)]
struct Approx {
    names: HashMap<Box<str>, u64>,
    /// The stand-ins by the library of their names, `mxgraph.<library>` ([`library::library_of`]); a name with none is in `count` only.
    libraries: HashMap<Box<str>, u64>,
    other: u64,
    count: u64,
}

impl Approx {
    /// Counts one stand-in for `name`, cut to the characters a case holds.
    fn add(&mut self, name: &str) {
        self.count = self.count.saturating_add(1);
        let cut = name.char_indices().nth(NAME_CHARS).and_then(|(i, _)| name.get(..i)).unwrap_or(name);
        if let Some(n) = self.names.get_mut(cut) {
            *n = n.saturating_add(1);
        } else if self.names.len() < MAX_APPROX_NAMES {
            self.names.insert(Box::from(cut), 1);
        } else {
            self.other = self.other.saturating_add(1);
        }
        if let Some(library) = library::library_of(cut) {
            if let Some(n) = self.libraries.get_mut(library) {
                *n = n.saturating_add(1);
            } else if self.libraries.len() < MAX_APPROX_NAMES {
                self.libraries.insert(Box::from(library), 1);
            }
        }
    }

    /// The `room` libraries with the most stand-ins, most first, then by name: each with its count.
    fn top_libraries(&self, room: usize) -> Vec<(String, u64)> {
        let mut ranked: Vec<(&str, u64)> = self.libraries.iter().map(|(name, n)| (&**name, *n)).collect();
        ranked.shared_sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        ranked.into_iter().take(room).map(|(name, n)| (shown(name, NAME_CHARS), n)).collect()
    }

    /// The `room` most frequent names with their counts, most first, then by name: each `name count`, the name escaped and cut.
    fn top(&self, room: usize) -> Vec<String> {
        let mut ranked: Vec<(&str, u64)> = self.names.iter().map(|(name, n)| (&**name, *n)).collect();
        ranked.shared_sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        ranked.into_iter().take(room).map(|(name, n)| format!("{} {n}", shown(name, NAME_CHARS))).collect()
    }
}

/// How many libraries the stand-ins' sentence names (S-R54).
const MOST_LIBRARIES_NAMED: usize = 3;

/// How many names a warning names: the style's rule too (S-R6).
const TOP_NAMED: usize = crate::style::TOP_IGNORED;

/// Adds `count` to the warning `class` of the report with `cases` among its cases, as many as there is room for.
fn note_counted(reading: &mut Reading<'_>, class: &'static str, count: u64, cases: Vec<String>) {
    if count == 0 {
        return;
    }
    let max = reading.limits.max_cases;
    let noted = reading.report.warnings.entry(class).or_default();
    noted.count = noted.count.saturating_add(count);
    for case in cases {
        if noted.cases.len() < max {
            noted.cases.push(case);
        }
    }
}

impl Builder {
    /// A builder for a new drawing: the drawing gets the root style of a new one, which every shape is linked to.
    pub(crate) fn new(doc: &mut Document, limits: &Limits) -> Builder {
        if doc.styles.is_empty()
            && let Some(root) = Document::new_blank().styles.get(0)
        {
            doc.styles.push(root.clone());
        }
        Builder {
            styles: StyleCache::new(),
            parsed: HashMap::new(),
            tally: cost::Tally::new(limits.max_model_bytes),
            approx: Approx::default(),
            drawn: Approx::default(),
            pictures: images::State::default(),
            effects: [0; 4],
            label: String::new(),
            stencils: stencil::Stencils::default(),
            lookups: lookup::Lookups::default(),
            fixups: Vec::new(),
            page_names: HashMap::new(),
            let_go: None,
            based: false,
            paid: 0,
        }
    }

    /// Makes this a read that only counts: [`Builder::let_go`] then holds each shape to the model's limits and drops what nothing later reads.
    pub(crate) fn count_only(&mut self) {
        self.let_go = Some(0);
    }

    /// In a read that only counts, drops from a sheet that was charged `charged` bytes all that nothing later in the read looks at, so that the read holds little more than the
    /// file does; in any other read, nothing. **Every charge is made before this**, so that the two reads count and refuse alike.
    ///
    /// What stays: the `Hyperlink` and `Field` sections, which a link to a later page and the count of pages are written into, and, of a shape that may be `moved`, the cells
    /// [`MOVED`]. The sheet is held to the model's limits here, since the check at the read's end no longer sees what was dropped.
    ///
    /// # Errors
    /// The sheet is past a limit of the model.
    pub(super) fn let_go(&mut self, sheet: &mut Sheet, charged: usize, moved: bool) -> Result<(), DrawioError> {
        let Some(gone) = self.let_go.as_mut() else { return Ok(()) };
        sheet.check_limits().map_err(past_limits)?;
        let mut kept = Cells::default();
        for name in MOVED.into_iter().filter(|_| moved) {
            if let Some(cell) = sheet.cells.remove(name) {
                kept.insert(CellName::new(name), cell);
            }
        }
        sheet.cells = kept;
        sheet.sections.retain(|section| matches!(section.name.as_str(), "Hyperlink" | "Field"));
        sheet.sections.shrink_to_fit();
        let (left, _) = cost::sheet(sheet);
        *gone = gone.saturating_add(u64::try_from(charged.saturating_sub(left)).unwrap_or(u64::MAX));
        Ok(())
    }

    fn forms(&mut self) -> Forms<'_> {
        Forms::new(&mut self.parsed, &mut self.tally)
    }

    /// Notes that the page `source` is in the drawing under `name`, for the links that name it by the id the file gave it: the first page of an id keeps it. An id too long to be
    /// named by a link is not kept.
    fn note_page(&mut self, id: &str, name: &str) -> Result<(), DrawioError> {
        if id.len() > data::MAX_PAGE_ID || self.page_names.contains_key(id) {
            return Ok(());
        }
        self.tally.charge(cost::text_bytes(id.len()).saturating_add(cost::text_bytes(name.len())).saturating_add(64))?;
        self.page_names.insert(id.to_owned(), Arc::from(name));
        Ok(())
    }

    /// Puts what a shape waits for the last page to give (a page's name for a link, the count of pages) in the list, held to the memory of the model.
    fn wait_for(&mut self, page: u32, shape: u32, what: fixups::What) -> Result<(), DrawioError> {
        self.tally.charge(fixups::bytes(&what))?;
        self.fixups.push(fixups::Fixup { page, shape, what });
        Ok(())
    }

    /// Builds the page `page_id` of `doc` from the page `source` the walk of the file gave (M-PAGE, M-LAYER, M-SHAPE, M-GEO, M-FILL, M-GROUP): its shapes, its layers and its sheet.
    /// `file` is the file's own data, which the placeholders of the page look names up in.
    ///
    /// # Errors
    /// A refusal in words: the page's work or the model's memory is past its budget, or a page has more layers than a section holds rows.
    pub(crate) fn page(
        &mut self,
        doc: &mut Document,
        reading: &mut Reading<'_>,
        page_id: u32,
        source: &PageSource,
        file: &Mxfile,
    ) -> Result<(), DrawioError> {
        self.label = decode::page_label(source.name.as_deref(), source.position);
        self.lookups.new_page();
        self.stencils.new_page(&source.defs);
        let graph = &source.graph;
        let at = doc.pages.iter().position(|p| p.id == page_id);
        let name: String = at.and_then(|at| doc.pages.get(at)).map(|p| p.name.to_string()).unwrap_or_default();
        if !self.based {
            self.tally.charge(cost::BASE)?;
            self.based = true;
        }
        self.tally.charge(cost::page(name.len()))?;
        self.note_page(&source.id, &name)?;
        let walk = self.walk(reading, graph)?;
        self.pictures.start_page(walk.ids);
        let plan = self.plan_layers(reading, graph)?;
        let text = TextFacts {
            graph,
            vars: &file.vars,
            name: &name,
            number: at.map_or(0, |n| n.saturating_add(1)),
            count: doc.pages.len(),
            math: source.settings.math,
            page_id,
        };
        let mut facts = PageFacts {
            position: at.and_then(|n| u32::try_from(n).ok()).unwrap_or(u32::MAX),
            layout: pages::layout(&source.settings, &walk.bounds),
            layered: plan.section.is_some(),
            hidden_sole_layer: plan.hidden_sole_layer,
            shadow: source.settings.shadow,
            defs: &source.defs,
            text,
        };
        let (top, connects) = self.build(reading, graph, &walk, &mut facts, &source.settings)?;
        self.page_level(reading, page_id, &source.id, &source.settings)?;
        let own = data::page(self, reading, graph)?;
        let Some(slot) = at.and_then(|at| doc.pages.get_mut(at)) else { return Ok(()) };
        let page = Arc::make_mut(slot);
        let mut sheet = pages::page_sheet(&page.sheet, &facts.layout);
        sheet.sections.extend(own);
        sheet.sections.extend(plan.section);
        sheet.fit_string_units();
        let (bytes, items) = cost::sheet(&sheet);
        reading.charge(crate::report::Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
        // The layers' rows and section were charged as they were made (`plan_layers`), and they are in the sheet now.
        let paid = std::mem::take(&mut self.paid);
        self.tally.charge(bytes.saturating_sub(plan.charged).saturating_sub(paid))?;
        self.tally.charge(cost::list(top.len()))?;
        if !connects.is_empty() {
            self.tally.charge(cost::connects_list())?;
        }
        page.sheet = Arc::new(sheet);
        page.shapes = diacraft_doc::ShapeList::from_vec(top);
        page.connects = diacraft_doc::Connects::from_vec(connects);
        Ok(())
    }

    /// The second pass: every vertex a shape, children first, and the shapes of the layers in order.
    fn build(
        &mut self,
        reading: &mut Reading<'_>,
        graph: &Graph,
        walk: &walk::Walk,
        facts: &mut PageFacts<'_>,
        settings: &PageSettings,
    ) -> Result<(Vec<Arc<diacraft_doc::Shape>>, Vec<diacraft_doc::Connect>), DrawioError> {
        let mut built: Vec<Option<Arc<diacraft_doc::Shape>>> = walk::filled(graph.len(), None)?;
        let mut spliced: HashMap<usize, Vec<Arc<diacraft_doc::Shape>>> = HashMap::new();
        let mut edges = edges::Page::new(walk.bounds);
        // The connectors first: the rows they add to the connection points of a shape are there when the shape is made.
        self.make_edges(reading, graph, walk, facts, (&mut built, &mut spliced), &mut edges)?;
        let initial = facts.layout;
        facts.layout = pages::layout(settings, &edges.bounds);
        // A label can extend the grid to the left or down. Only page-frame pins already built need moving:
        // vertices below use the final layout, and a group's members keep their local coordinates.
        let shift_x = (initial.origin.x - facts.layout.origin.x) / crate::geom::PX_PER_IN;
        let shift_y = facts.layout.height - initial.height + (facts.layout.origin.y - initial.origin.y) / crate::geom::PX_PER_IN;
        for id in walk.order.iter().rev() {
            reading.charge(crate::report::Unit::ModelCells, 1)?;
            let Some(cell) = graph.cell(*id) else { continue };
            let i = id.index();
            match cell.role {
                Role::Shape | Role::Port => {
                    let members = take_members(graph, *id, &mut built, &mut spliced);
                    let (Some(place), Some(Some(style)), Some(paints)) = (walk.places.get(i), walk.styles.get(i), walk.paints.get(i)) else {
                        // A cell below a connector: the connector pass made it its label, or counted it as left out.
                        continue;
                    };
                    let parent =
                        place.group.checked_sub(1).and_then(|g| walk.places.get(g as usize)).map(|g| Frame { rect: g.rect, rotation: g.rotation });
                    let connectors = graph.children(*id).iter().any(|k| graph.cell(*k).is_some_and(|c| c.role == Role::Connector));
                    let added = edges.take_added(i);
                    let input = shapes::Input { cell, cid: *id, style, paints: *paints, place: *place, parent, members, connectors, added };
                    let shape = self.make_shape(reading, input, facts)?;
                    if let Some(slot) = built.get_mut(i) {
                        *slot = Some(shape);
                    }
                }
                Role::Neither => {
                    let members = take_members(graph, *id, &mut built, &mut spliced);
                    spliced.insert(i, members);
                }
                Role::Connector if (shift_x != 0.0 || shift_y != 0.0) && walk.places.get(i).is_some_and(|p| p.group == 0) => {
                    for shape in built.get_mut(i).and_then(Option::as_mut).into_iter().chain(spliced.get_mut(&i).into_iter().flatten()) {
                        self.shift_edge_shape(reading, shape, shift_x, shift_y)?;
                    }
                }
                Role::Connector | Role::Label | Role::Layer | Role::Root | Role::Dropped => {}
            }
        }
        let mut top = Vec::new();
        for layer in graph.layers() {
            top.extend(take_members(graph, *layer, &mut built, &mut spliced));
        }
        Ok((top, edges.connects))
    }

    /// What a page holds besides its cells that a later task reads: its colour or picture behind. Its own data (the root cell's wrapper) is [`data::page`]'s.
    fn page_level(&mut self, reading: &mut Reading<'_>, page_id: u32, source_id: &str, settings: &PageSettings) -> Result<(), DrawioError> {
        images::page(self, reading, page_id, source_id, settings)
    }

    /// Notes a collapsed container that opens expanded.
    pub(super) fn note_expanded(&self, reading: &mut Reading<'_>, cell: &crate::cells::Cell) {
        let label = &self.label;
        reading.note_lazy(warn::CONTAINER_EXPANDED, || page_case(label, &cell.id));
    }

    /// Ends the read of the model: the keys the styles ignored, the stand-ins by name, the effects dropped and the bytes the model holds. Gives the bytes of the model that are
    /// still held, which a read that only counts has fewer of.
    ///
    /// # Errors
    /// The work of the last charge is past the read's budget.
    pub(crate) fn finish(mut self, doc: &mut Document, reading: &mut Reading<'_>, file: &Mxfile) -> Result<u64, DrawioError> {
        // The file's own properties, and what waited for the last page (a link to a page that came later, the count of pages).
        data::vars(&mut self, reading, doc, file)?;
        // The file's `modified` is the drawing's modified time, kept as the text it holds.
        if let Some(modified) = &file.modified {
            Arc::make_mut(&mut doc.props).modified = Some(Arc::from(modified.as_str()));
        }
        let waiting = std::mem::take(&mut self.fixups);
        fixups::apply(doc, &waiting, &self.page_names, reading)?;
        images::finish(&mut self, doc, reading)?;
        let Builder { styles, approx, drawn, effects, tally, let_go, .. } = self;
        styles.finish(reading)?;
        let room = TOP_NAMED.min(reading.limits.max_cases);
        note_counted(reading, warn::LIBRARY_SHAPE_DRAWN, drawn.count, drawn.top(room));
        note_counted(reading, warn::SHAPE_APPROXIMATED, approx.count, approx.top(room));
        if approx.count > 0 {
            reading.report.warnings.entry(warn::SHAPE_APPROXIMATED).or_default().parts = approx.top_libraries(MOST_LIBRARIES_NAMED);
        }
        let mut effect_cases: Vec<(&str, u64)> = ["glass", "sketch", "comic", "rough"].into_iter().zip(effects).filter(|(_, n)| *n > 0).collect();
        effect_cases.shared_sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        note_counted(
            reading,
            warn::EFFECT_DROPPED,
            effects.iter().fold(0u64, |sum, n| sum.saturating_add(*n)),
            effect_cases.iter().map(|(name, n)| format!("{name} {n}")).collect(),
        );
        reading.report.model_bytes = tally.bytes();
        Ok(tally.bytes().saturating_sub(let_go.unwrap_or(0)))
    }
}

/// The members a cell holds, taken from the shapes already made: its children that are shapes, in order, and the shapes of a child that is neither vertex nor edge, which is drawn
/// as nothing and hands its own to its parent where it stood.
fn take_members(
    graph: &Graph,
    id: crate::cells::CellId,
    built: &mut [Option<Arc<diacraft_doc::Shape>>],
    spliced: &mut HashMap<usize, Vec<Arc<diacraft_doc::Shape>>>,
) -> Vec<Arc<diacraft_doc::Shape>> {
    let mut out = Vec::new();
    for child in graph.children(id) {
        let Some(cell) = graph.cell(*child) else { continue };
        match cell.role {
            Role::Shape | Role::Port => out.extend(built.get_mut(child.index()).and_then(Option::take)),
            // A connector, and after it the shapes of its labels.
            Role::Connector => {
                out.extend(built.get_mut(child.index()).and_then(Option::take));
                out.extend(spliced.remove(&child.index()).unwrap_or_default());
            }
            Role::Neither => out.extend(spliced.remove(&child.index()).unwrap_or_default()),
            _ => {}
        }
    }
    out
}
