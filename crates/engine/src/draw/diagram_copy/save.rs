//! Save As draw.io: every page of a drawing as a draw.io file (M-OUT), by the mapping Copy as draw.io Diagram shares (`shape.rs`, `edge.rs`).
//!
//! The drawing is not changed. Pages are written in the drawing's order, background pages too, but a colour page goes back to a colour (`pages.rs`). A page's cells are written layer by layer
//! (`layers.rs`), each layer's in drawing order, a group's members right after it. Nothing is written when the writer refuses (W-R12).

use std::collections::HashMap;

use diacraft_doc::{Connect, Document, Owner, Page, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_mxfile::embed::Image;
use diacraft_mxfile::write::Shape as Kind;
use diacraft_mxfile::write_file::{BackgroundPage, File, FileCell, FileLimits, Page as FilePage, write_file, write_image_file};
use diacraft_sort::SharedSort as _;

use super::layers::Layers;
use super::outline;
use super::pages::{self, Sheet};
use super::shape::{Mapper, Node, parts_are_the_library_shapes};
use super::{PX, data, edge, picture, shape_refs, tied};
use crate::draw::Problem;
use crate::draw::page_setup::measurement_units;
use crate::draw::read::Reader;
use crate::drawiofile::Written;
use crate::shown;

/// The most bytes of addresses the pictures of a file come to together: the reader's budget for pictures (S-R37).
const PICTURE_BYTES: usize = 256 * 1024 * 1024;

/// The choices of a save.
#[derive(Clone, Debug, Default)]
pub struct DrawioOptions {
    pub compressed: bool,
    pub agent: String,
}

/// What a save gives.
#[derive(Clone, Debug)]
pub struct DrawioSave {
    pub bytes: Vec<u8>,
    /// The summary; `name` is left empty for the route to set (the file's name as the person typed it).
    pub written: Written,
    pub pages: usize,
    pub cells: usize,
}

/// Every page of `doc` as a draw.io file (M-OUT). The drawing is not changed.
pub fn save_drawio(doc: &Document, options: &DrawioOptions) -> Result<DrawioSave, Problem> {
    save_drawio_within(doc, options, &FileLimits::default())
}

/// [`save_drawio`] with the writer's caps given: for the tests that hold them small.
#[doc(hidden)]
pub fn save_drawio_within(doc: &Document, options: &DrawioOptions, limits: &FileLimits) -> Result<DrawioSave, Problem> {
    save_drawio_within_budgets(doc, options, limits, DrawingBudgets::default())
}

/// [`save_drawio_within`] with the drawing's budget of geometry rows given as well: for the tests that hold it small.
#[doc(hidden)]
pub fn save_drawio_within_rows(doc: &Document, options: &DrawioOptions, limits: &FileLimits, rows: usize) -> Result<DrawioSave, Problem> {
    save_drawio_within_budgets(doc, options, limits, DrawingBudgets { geometry: rows, ..DrawingBudgets::default() })
}

/// The drawing's budgets of rows for one write: the most `Geometry`, `Connection` and `Prop` rows
/// the write may read in all.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct DrawingBudgets {
    pub geometry: usize,
    pub points: usize,
    pub data: usize,
}

impl Default for DrawingBudgets {
    fn default() -> DrawingBudgets {
        DrawingBudgets { geometry: outline::DRAWING_ROWS, points: outline::DRAWING_POINT_ROWS, data: outline::DRAWING_DATA_ROWS }
    }
}

/// [`save_drawio_within`] written inside a picture of one of its pages (W-R14): the whole drawing in an SVG's `content` or a PNG's text chunk, `picture` being the export of that page.
#[doc(hidden)]
pub fn save_drawio_in_picture(doc: &Document, options: &DrawioOptions, limits: &FileLimits, picture: Image<'_>) -> Result<DrawioSave, Problem> {
    written_drawing(doc, options, limits, DrawingBudgets::default(), Some(picture))
}

/// [`save_drawio_within`] with all three drawing budgets given: for the tests that hold them small.
#[doc(hidden)]
pub fn save_drawio_within_budgets(
    doc: &Document,
    options: &DrawioOptions,
    limits: &FileLimits,
    budgets: DrawingBudgets,
) -> Result<DrawioSave, Problem> {
    written_drawing(doc, options, limits, budgets, None)
}

/// Every page of `doc` mapped to a file's cells and written, as a file or inside `picture`.
fn written_drawing(
    doc: &Document,
    options: &DrawioOptions,
    limits: &FileLimits,
    budgets: DrawingBudgets,
    picture: Option<Image<'_>>,
) -> Result<DrawioSave, Problem> {
    // A stencil holds masters and no page.
    if doc.pages.is_empty() && !doc.masters.is_empty() {
        return Err(Problem::failed("a stencil is not saved as a draw.io diagram"));
    }
    let reader = Reader::new(doc);
    let rows = outline::RowBudget::new(budgets.geometry);
    let point_rows = outline::RowBudget::new(budgets.points);
    let data_rows = outline::RowBudget::new(budgets.data);
    let colours: HashMap<u32, String> = doc.pages.iter().filter_map(|page| Some((page.id, pages::colour_page(&reader, page, &rows)?))).collect();
    let written_pages: Vec<&Page> = doc.pages.iter().map(|p| &**p).filter(|p| !colours.contains_key(&p.id)).collect();
    if written_pages.len() > limits.max_pages {
        return Err(Problem::failed(format!("the drawing has {} pages, and the file holds at most {}", written_pages.len(), limits.max_pages)));
    }
    let page_ids: data::PageIds = written_pages.iter().map(|p| (p.id, format!("p{}", p.id))).collect();
    let mut written = Written::default();
    let mut pictures = picture::Pictures::new(PICTURE_BYTES);
    // The time is the drawing's own, which a save has just given it and an export has not (W-R2).
    let modified = doc.props.modified.as_deref().map(str::to_owned);
    let mut file = File { agent: options.agent.clone(), modified, compressed: options.compressed, vars: data::vars(doc), pages: Vec::new() };
    let mut cells = 0usize;
    for page in &written_pages {
        let sheet = pages::sheet(&reader, page.id);
        if sheet.scale_lost {
            let name = shown(&page.name, 120);
            written.note("drawio_write_scale_dropped", || name);
        }
        let mapper = Mapper {
            reader: &reader,
            height: sheet.height,
            ids: HashMap::new(),
            refs: shape_refs(page),
            glue: HashMap::new(),
            glued_to: page.connects.iter().map(|connect| connect.to_sheet).collect(),
            boxes: HashMap::new(),
            page_ids: page_ids.clone(),
            pictures,
            written,
            rows: &rows,
            point_rows: &point_rows,
            data_rows: &data_rows,
        };
        let (made, back) = one_page(doc, page, mapper, limits)?;
        (pictures, written) = back;
        let (background, background_page) = backgrounds(&reader, page, &colours, &page_ids);
        let page_data = data::page_data(&reader, page.id, &mut written, &data_rows)?;
        cells = cells.saturating_add(made.1.len());
        file.pages.push(FilePage {
            id: format!("p{}", page.id),
            name: page.name.to_string(),
            units: measurement_units(&reader, page.id).code().to_owned(),
            width: PX * sheet.width / sheet.scale,
            height: PX * sheet.height / sheet.scale,
            scale: sheet.scale,
            background,
            background_page,
            data: page_data,
            layers: made.0,
            cells: made.1,
        });
    }
    if file.pages.is_empty() {
        // Never a file without a `diagram`.
        file.pages.push(FilePage { id: "p0".to_owned(), name: "Page-1".to_owned(), width: 850.0, height: 1100.0, scale: 1.0, ..FilePage::default() });
    }
    for comment in doc.comments.iter() {
        let text = shown(&comment.text, 120);
        written.note("drawio_write_comment_dropped", || text);
    }
    written.pages = file.pages.len() as u64;
    let pages = file.pages.len();
    let bytes = match picture {
        Some(picture) => write_image_file(&file, picture, limits),
        None => write_file(&file, limits),
    }
    .map_err(|e| Problem::failed(e.to_string()))?;
    Ok(DrawioSave { bytes, written, pages, cells })
}

/// The background of a page: the colour of a colour page it names, or a link to the background page it names.
fn backgrounds(
    reader: &Reader<'_>,
    page: &Page,
    colours: &HashMap<u32, String>,
    page_ids: &data::PageIds,
) -> (Option<String>, Option<BackgroundPage>) {
    let Some(back) = page.back_page.filter(|back| *back != page.id) else { return (None, None) };
    if let Some(colour) = colours.get(&back) {
        return (Some(colour.clone()), None);
    }
    let link = page_ids.get(&back).map(|id| {
        let sheet: Sheet = pages::sheet(reader, back);
        BackgroundPage { id: id.clone(), width: PX * sheet.width / sheet.scale, height: PX * sheet.height / sheet.scale }
    });
    (None, link)
}

/// One cell to write: its shape, its id, its parent's, and the layer the top-level shape it is in is written on.
struct Entry {
    node: Node,
    id: String,
    parent: String,
}

type Made = (Vec<diacraft_mxfile::write_file::Layer>, Vec<FileCell>);

/// The cell ids of the shapes of one page: `s<ID>`, and `s<ID>_<n>` for the n-th that repeats an `ID`, as instances that inherit their members repeat each one's.
#[derive(Default)]
struct CellIds {
    /// The shapes of each `ID` that have an id.
    taken: HashMap<u32, u32>,
    /// The id strings made, for the test that holds the cost to a count.
    #[cfg(test)]
    built: u64,
}

impl CellIds {
    fn take(&mut self, shape: u32) -> String {
        let n = self.taken.entry(shape).or_insert(0);
        *n = n.saturating_add(1);
        #[cfg(test)]
        {
            self.built += 1;
        }
        if *n == 1 { format!("s{shape}") } else { format!("s{shape}_{n}") }
    }
}

/// The layer cells and the cells of one page, and what the walk keeps between pages.
fn one_page<'d>(
    doc: &'d Document,
    page: &'d Page,
    mut mapper: Mapper<'_, 'd>,
    limits: &FileLimits,
) -> Result<(Made, (picture::Pictures<'d>, Written)), Problem> {
    let reader = mapper.reader;
    let owner = Owner::Page(page.id);
    let page_name = shown(&page.name, 120);
    let tops: Vec<(Node, &Shape)> = page
        .shapes
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.del && s.kind != ShapeType::Guide)
        .filter_map(|(k, s)| Some((Node::of(ShapeRef { owner, path: vec![u32::try_from(k).ok()?] }), &**s)))
        .collect();
    let sheets: Vec<(SheetRef, &Shape)> = tops.iter().map(|(node, s)| (node.sheet(), *s)).collect();
    let mut layers = Layers::read(doc, reader, page.id, &sheets, &mut mapper.written, &page_name)?;
    let mut places = Vec::with_capacity(tops.len());
    let mut highest = 0usize;
    let mut restacked = false;
    for (node, shape) in &tops {
        let (place, several) = layers.of(reader, &node.sheet(), shape)?;
        if several {
            mapper.count("drawio_write_layer_merged", shape);
        }
        restacked |= place < highest;
        highest = highest.max(place);
        places.push(place);
    }
    if restacked {
        let name = page_name.clone();
        mapper.written.note("drawio_write_order_changed", || name);
    }
    // The `Connect` rows first: a one-dimensional group that is glued is an edge, whose members are not written.
    for connect in page.connects.iter() {
        mapper.glue.entry(connect.from_sheet).or_default().push(Connect::clone(connect));
    }
    // Every cell and its id first, so that a connector names a shape written after it.
    let mut entries: Vec<Entry> = Vec::new();
    let mut ids = CellIds::default();
    let mut order: Vec<usize> = (0..tops.len()).collect();
    order.shared_sort_by_key(|i| places.get(*i).copied().unwrap_or(0));
    for i in order {
        let (Some((node, _)), Some(place)) = (tops.get(i), places.get(i)) else { continue };
        let mut stack: Vec<(Node, String)> = vec![(node.clone(), layers.parent(*place))];
        while let Some((node, parent)) = stack.pop() {
            let Some(shape) = reader.resolver().shape(node.at()) else { continue };
            if shape.del || shape.kind == ShapeType::Guide {
                continue;
            }
            if entries.len() >= limits.max_cells_per_page {
                return Err(Problem::failed(format!(
                    "the page \"{page_name}\" has more than the {} shapes a page of the file holds",
                    limits.max_cells_per_page
                )));
            }
            let id = ids.take(shape.id);
            if node.left_out.is_empty() {
                mapper.ids.entry(shape.id).or_insert_with(|| id.clone());
            }
            if node.base.path.len() > 1 || !node.left_out.is_empty() {
                // A member's own layer that is not its group's is not kept.
                let (own, several) = layers.of(reader, &node.sheet(), shape)?;
                let listed = shape.sheet.cell("LayerMember").is_some();
                if several || (listed && own != *place) {
                    mapper.count("drawio_write_layer_merged", shape);
                }
            }
            if edge::group_way(&mapper, &node, shape) != Some(edge::GroupWay::Line)
                && !parts_are_the_library_shapes(reader, &node.sheet(), shape)
                && let Some(members) = reader.resolver().effective_members(node.at())
            {
                for member in members.into_iter().rev() {
                    stack.push((node.child(member), id.clone()));
                }
            }
            entries.push(Entry { node, id, parent });
        }
    }
    // Only the rows of connectors that are written are kept.
    mapper.glue.retain(|from, _| mapper.ids.contains_key(from));
    let mut origins: HashMap<String, (f64, f64)> = HashMap::new();
    let mut cells = tied::Cells::default();
    for Entry { node, id, parent } in entries {
        let origin = origins.get(&parent).copied().unwrap_or((0.0, 0.0));
        let (cell, text_cell) = mapper.cell(&node, id, parent, origin)?;
        if let Kind::Vertex { x, y, .. } = &cell.cell.shape {
            origins.insert(cell.cell.id.clone(), (origin.0 + x, origin.1 + y));
        }
        cells.push(cell, text_cell);
    }
    Ok(((layers.cells, cells.finish()), (mapper.pictures, mapper.written)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Instances that inherit their members repeat a member's `ID` once each: the next suffix is found at once, not by trying the taken ones.
    #[test]
    fn a_repeated_id_takes_the_next_suffix_without_trying_the_taken_ones() {
        let mut ids = CellIds::default();
        let made: Vec<String> = (0..2_000).map(|_| ids.take(5)).collect();
        assert!(ids.built <= 2_000, "{} ids made for 2,000 shapes", ids.built);
        assert_eq!(made.first().map(String::as_str), Some("s5"));
        assert_eq!(made.get(1).map(String::as_str), Some("s5_2"));
        assert_eq!(made.last().map(String::as_str), Some("s5_2000"));
        assert_eq!(ids.take(6), "s6");
    }
}
