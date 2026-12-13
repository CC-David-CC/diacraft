//! A whole draw.io file, written (W-R1 to W-R13): the `mxfile` element and a `diagram` for each page, each page's model as its XML or
//! compressed (W-R4), the root, the layers and the cells with their wrappers and geometry (W-R6 to W-R11). The caller says what every cell is; this module says how
//! it is written. It is the file beside the selection writer of [`crate::write`], and shares its cell, its escaping, its numbers and its style strings.
//!
//! **W-R12, the budgets: it never writes a file its own reader refuses**. The pages and the cells of every page are counted before anything is written; each
//! attribute is measured as it will be written before it is, and the page's and the file's bytes, elements and XML items are held as the text grows, so that nothing
//! past a cap is held. A compressed page is measured as the reader measures it (the percent-encoded text it inflates to), and is written as stored blocks where
//! DEFLATE would pass the reader's ratio.
//!
//! The reader's budgets of work ([`crate::Limits::max_read_work`]) and of memory ([`crate::Limits::max_model_bytes`]) count what it walks and what it makes, which only a
//! read can tell: an outline of a few hundred bytes can read back as many rows. So every file is read back by the reader itself before it is given, and refused in the
//! reader's words when the reader refuses it.
//!
//! **W-R13, the same file gives the same bytes**: no time, no random id, and nothing written in an order that a hash map chooses.

use std::collections::{HashMap, HashSet};
use std::io::Write as _;

use diacraft_container::inflate::ratio_exceeded;
use flate2::Compression;
use flate2::write::DeflateEncoder;

use crate::decode::keep_char;
use crate::embed::{self, Image};
use crate::error::{shown, size_words};
use crate::limits::{MAX_RATIO, RATIO_FLOOR};
use crate::report::NAME_CHARS;
use crate::write::{Cell, MAX_CELLS, Point, Shape, WriteError, encode_component, escape, escaped_len, number, share, style};

/// A whole draw.io file (W-R1 to W-R6).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct File {
    /// `agent` (W-R2): "DiaCraft <version>".
    pub agent: String,
    /// `modified` (W-R2): the drawing's modified time; left out when the drawing holds none.
    pub modified: Option<String>,
    /// The compressed form (W-R4).
    pub compressed: bool,
    /// `vars`: name and text, in order. Written as a JSON object when not empty.
    pub vars: Vec<(String, String)>,
    pub pages: Vec<Page>,
}

/// One page of the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// `p<ID>` (W-R3).
    pub id: String,
    pub name: String,
    /// `diacraftUnits` (W-R3): the code of the page's measurement units; the default is `IN`, Inches (decimal), which a cell with no unit holds.
    pub units: String,
    /// `pageWidth`, `pageHeight` in px and `pageScale`.
    pub width: f64,
    pub height: f64,
    pub scale: f64,
    /// `background`: `#RRGGBB`.
    pub background: Option<String>,
    /// `backgroundImage`'s page link.
    pub background_page: Option<BackgroundPage>,
    /// The page's data: the root cell's wrapper properties (W-R6). Names are held by W-R9 here too.
    pub data: Vec<(String, String)>,
    /// In order; the first is `1` (W-R6). Empty means one layer `1` with no name.
    pub layers: Vec<Layer>,
    /// In the order they are written (W-R6): each after its parent.
    pub cells: Vec<FileCell>,
}

impl Default for Page {
    fn default() -> Self {
        Page {
            id: String::new(),
            name: String::new(),
            units: "IN".to_owned(),
            width: 0.0,
            height: 0.0,
            scale: 0.0,
            background: None,
            background_page: None,
            data: Vec::new(),
            layers: Vec::new(),
            cells: Vec::new(),
        }
    }
}

/// A background page's link.
#[derive(Clone, Debug, PartialEq)]
pub struct BackgroundPage {
    /// The background page's `p<ID>`.
    pub id: String,
    pub width: f64,
    pub height: f64,
}

/// A layer of a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// `1`, `L2`, `L3`, … (W-R6).
    pub id: String,
    /// Empty: no `value` written.
    pub name: String,
    pub visible: bool,
    pub locked: bool,
}

/// A cell of a page: the selection writer's cell and what a file holds beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct FileCell {
    /// Its id (`s<ID>`), parent, label, style, link and shape: the selection writer's cell.
    pub cell: Cell,
    pub wrapper: Wrapper,
    /// A connector's label place (W-R11); `None` for a shape, or a label at (0, 0) with no offset.
    pub label_place: Option<LabelPlace>,
    /// `visible="0"` when false.
    pub visible: bool,
}

/// What a wrapper carries beside the link, which stays in `cell.link` (W-R8). A cell is wrapped when it has a link or any of these.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wrapper {
    pub tooltip: Option<String>,
    pub link_new_window: bool,
    pub placeholders: bool,
    /// Name and value, in order; names are held again by W-R9.
    pub properties: Vec<(String, String)>,
}

/// Where a connector's label is (W-R11).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LabelPlace {
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
}

/// The caps (W-R12). `Default` is the reader's own (`crate::Limits::default()`): 1,000 pages, the model's shape cap,
/// 32 MiB an attribute, 64 MiB a page, 256 MiB all pages and the file, 2,000,000 elements and 6,000,000 XML items a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileLimits {
    pub max_pages: usize,
    /// The root and the layers counted.
    pub max_cells_per_page: usize,
    /// As written, escapes included.
    pub max_attr_bytes: usize,
    pub max_page_bytes: usize,
    pub max_file_bytes: usize,
    /// The elements of a page's model, which the reader counts and refuses past.
    pub max_page_elements: usize,
    /// The items of a page's XML tree: elements and attributes.
    pub max_page_items: usize,
    /// The steps of work a read of the file may take: the reader's own budget.
    pub max_read_work: u64,
    /// The bytes the model a read of the file builds may hold: the reader's own budget of memory.
    pub max_model_bytes: u64,
    /// The bytes of the file an SVG picture holds in its `content` (W-R14).
    pub max_svg_content: usize,
}

impl Default for FileLimits {
    fn default() -> Self {
        let limits = crate::Limits::default();
        let size = |bytes: u64| usize::try_from(bytes).unwrap_or(usize::MAX);
        FileLimits {
            max_pages: limits.max_pages,
            max_cells_per_page: limits.max_shapes_per_page,
            max_attr_bytes: limits.max_attr_bytes,
            max_page_bytes: size(limits.max_page_text),
            max_file_bytes: size(limits.max_file_text.min(limits.max_file_bytes)),
            max_page_elements: limits.max_page_elements,
            max_page_items: limits.max_page_items,
            max_read_work: limits.max_read_work,
            max_model_bytes: limits.max_model_bytes,
            max_svg_content: limits.max_svg_content,
        }
    }
}

/// Why a file was refused (W-R12): each says what passed which cap, in words, by `Display`. A page is named by its name, cut and escaped; a value of the file's
/// own attributes has no page, and an empty name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileWriteError {
    TooManyPages {
        pages: usize,
        cap: usize,
    },
    TooManyCells {
        page: String,
        cells: usize,
        cap: usize,
    },
    AttributeTooLarge {
        page: String,
        cap: usize,
    },
    PageTooLarge {
        page: String,
        cap: usize,
    },
    FileTooLarge {
        cap: usize,
    },
    /// A page holds more elements, or more XML items, than the reader takes.
    TooManyElements {
        page: String,
        cap: usize,
    },
    /// The reader refuses the file that was written, with its class and in its words: its budgets of work and of memory above all.
    ReadBackRefused {
        class: &'static str,
        reason: String,
    },
    /// The file is larger than the `content` of an SVG picture holds (W-R14).
    ContentTooLarge {
        cap: usize,
    },
    /// The picture of the page is not one that can hold the file.
    PictureUnreadable,
}

impl std::fmt::Display for FileWriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let size = |cap: usize| size_words(u64::try_from(cap).unwrap_or(u64::MAX));
        match self {
            FileWriteError::TooManyPages { pages, cap } => {
                write!(f, "a diagram holds at most {cap} pages, and this drawing has {pages}")
            }
            FileWriteError::TooManyCells { page, cells, cap } => write!(
                f,
                "the page \"{page}\" holds {cells} cells (its shapes, its connectors, its layers and its root), more than the {cap} a page of a diagram holds"
            ),
            FileWriteError::AttributeTooLarge { page, cap } if page.is_empty() => {
                write!(f, "a value of the drawing's own data is larger than the {} a diagram holds", size(*cap))
            }
            FileWriteError::AttributeTooLarge { page, cap } => {
                write!(f, "a value on the page \"{page}\" is larger than the {} a diagram holds", size(*cap))
            }
            FileWriteError::PageTooLarge { page, cap } => {
                write!(f, "the page \"{page}\" would be larger than the {} a page of a diagram holds", size(*cap))
            }
            FileWriteError::FileTooLarge { cap } => write!(f, "the diagram would be larger than the {} its file holds", size(*cap)),
            FileWriteError::TooManyElements { page, cap } => {
                write!(f, "the page \"{page}\" would hold more than {cap} parts, more than a page of a diagram is read with")
            }
            FileWriteError::ReadBackRefused { reason, .. } => write!(f, "the diagram would be refused when it is opened: {reason}"),
            FileWriteError::ContentTooLarge { cap } => write!(f, "the diagram would be larger than the {} an SVG picture of it holds", size(*cap)),
            FileWriteError::PictureUnreadable => write!(f, "the picture of the page could not hold the diagram"),
        }
    }
}

impl std::error::Error for FileWriteError {}

/// A text of XML as it grows, within the caps: the file's, or one page's model.
struct Out<'a> {
    text: String,
    limits: &'a FileLimits,
    /// The page being written, as a sentence names it. Empty outside a page.
    page: String,
    /// Where the page's text began, while a page's caps are held.
    start: Option<usize>,
    elements: usize,
    items: usize,
}

impl<'a> Out<'a> {
    fn new(limits: &'a FileLimits) -> Self {
        Out { text: String::new(), limits, page: String::new(), start: None, elements: 0, items: 0 }
    }

    /// The caps of a page hold from here.
    fn begin_page(&mut self, name: &str) {
        self.page = shown(name, NAME_CHARS);
        self.start = Some(self.text.len());
        (self.elements, self.items) = (0, 0);
    }

    fn end_page(&mut self) {
        self.page.clear();
        self.start = None;
    }

    /// The caps as the text stands, with `more` bytes about to be added.
    fn fits(&self, more: usize) -> Result<(), FileWriteError> {
        let size = self.text.len().saturating_add(more);
        if let Some(start) = self.start {
            if size.saturating_sub(start) > self.limits.max_page_bytes {
                return Err(FileWriteError::PageTooLarge { page: self.page.clone(), cap: self.limits.max_page_bytes });
            }
            let too_many = [(self.elements, self.limits.max_page_elements), (self.items, self.limits.max_page_items)];
            if let Some((_, cap)) = too_many.into_iter().find(|(count, cap)| count > cap) {
                return Err(FileWriteError::TooManyElements { page: self.page.clone(), cap });
            }
        }
        if size > self.limits.max_file_bytes {
            return Err(FileWriteError::FileTooLarge { cap: self.limits.max_file_bytes });
        }
        Ok(())
    }

    /// Markup that is not an element or an attribute.
    fn raw(&mut self, markup: &str) -> Result<(), FileWriteError> {
        self.fits(markup.len())?;
        self.text.push_str(markup);
        Ok(())
    }

    /// `<name`, one element and one item.
    fn open(&mut self, name: &str) -> Result<(), FileWriteError> {
        self.elements = self.elements.saturating_add(1);
        self.items = self.items.saturating_add(1);
        self.raw("<")?;
        self.raw(name)
    }

    /// ` name="value"`: measured as it will be written, and refused before it is held.
    fn attr(&mut self, name: &str, value: &str) -> Result<(), FileWriteError> {
        let length = escaped_len(value);
        if length > self.limits.max_attr_bytes || name.len() > self.limits.max_attr_bytes {
            return Err(FileWriteError::AttributeTooLarge { page: self.page.clone(), cap: self.limits.max_attr_bytes });
        }
        self.items = self.items.saturating_add(1);
        self.fits(name.len().saturating_add(length).saturating_add(4))?;
        self.text.push(' ');
        self.text.push_str(name);
        self.text.push_str("=\"");
        escape(&mut self.text, value);
        self.text.push('"');
        Ok(())
    }

    /// A point of a connector's geometry, with its role.
    fn point(&mut self, point: Point, role: Option<&str>) -> Result<(), FileWriteError> {
        self.open("mxPoint")?;
        self.attr("x", &number(point.0))?;
        self.attr("y", &number(point.1))?;
        if let Some(role) = role {
            self.attr("as", role)?;
        }
        self.raw("/>")
    }

    /// The properties of a wrapper, their names held by W-R9, in the order given.
    fn properties(&mut self, properties: &[(String, String)]) -> Result<(), FileWriteError> {
        let mut names = Names::default();
        for (name, value) in properties {
            let held = names.take(name);
            self.attr(&held, value)?;
        }
        Ok(())
    }

    /// The root cell `0`, a wrapper when the page has data (W-R6).
    fn root_cell(&mut self, data: &[(String, String)]) -> Result<(), FileWriteError> {
        if data.is_empty() {
            self.open("mxCell")?;
            self.attr("id", "0")?;
            return self.raw("/>");
        }
        self.open("UserObject")?;
        self.attr("label", "")?;
        self.properties(data)?;
        self.attr("id", "0")?;
        self.raw(">")?;
        self.open("mxCell")?;
        self.raw("/></UserObject>")
    }

    /// The layers, or the one layer of a page that names none (W-R6).
    fn layers(&mut self, layers: &[Layer]) -> Result<(), FileWriteError> {
        if layers.is_empty() {
            self.open("mxCell")?;
            self.attr("id", "1")?;
            self.attr("parent", "0")?;
            return self.raw("/>");
        }
        for layer in layers {
            self.open("mxCell")?;
            self.attr("id", &layer.id)?;
            if !layer.name.is_empty() {
                self.attr("value", &layer.name)?;
            }
            if layer.locked {
                self.attr("style", "locked=1;")?;
            }
            self.attr("parent", "0")?;
            if !layer.visible {
                self.attr("visible", "0")?;
            }
            self.raw("/>")?;
        }
        Ok(())
    }

    /// One model of `cells` under the layer `1`, held to the caps of a page.
    fn cells_model(&mut self, cells: &[FileCell]) -> Result<(), FileWriteError> {
        self.begin_page("");
        // The model, its root, the root cell and the layer are elements the reader counts as the cells' are.
        self.open("mxGraphModel")?;
        self.raw(">")?;
        self.open("root")?;
        self.raw(">")?;
        self.root_cell(&[])?;
        self.layers(&[])?;
        for cell in cells {
            self.cell(cell)?;
        }
        self.raw("</root></mxGraphModel>")
    }

    /// A shape or a connector (W-R8), wrapped in a `UserObject` when it has a link, a tooltip, placeholders or properties.
    fn cell(&mut self, held: &FileCell) -> Result<(), FileWriteError> {
        let (cell, wrapper) = (&held.cell, &held.wrapper);
        let wrapped = cell.link.is_some() || wrapper.tooltip.is_some() || wrapper.placeholders || !wrapper.properties.is_empty();
        if wrapped {
            self.open("UserObject")?;
            self.attr("label", &cell.label)?;
            if let Some(tooltip) = &wrapper.tooltip {
                self.attr("tooltip", tooltip)?;
            }
            if let Some(link) = &cell.link {
                self.attr("link", link)?;
                if wrapper.link_new_window {
                    self.attr("linkTarget", "_blank")?;
                }
            }
            if wrapper.placeholders {
                self.attr("placeholders", "1")?;
            }
            self.properties(&wrapper.properties)?;
            self.attr("id", &cell.id)?;
            self.raw(">")?;
            self.open("mxCell")?;
        } else {
            self.open("mxCell")?;
            self.attr("id", &cell.id)?;
            // A shape with no text gets no value.
            if !cell.label.is_empty() {
                self.attr("value", &cell.label)?;
            }
        }
        self.attr("style", &style(&cell.style))?;
        match &cell.shape {
            Shape::Vertex { .. } => self.attr("vertex", "1")?,
            Shape::Edge { .. } => self.attr("edge", "1")?,
            Shape::Label { .. } => {
                self.attr("vertex", "1")?;
                self.attr("connectable", "0")?;
            }
        }
        self.attr("parent", &cell.parent)?;
        if let Shape::Edge { source, target, .. } = &cell.shape {
            for (role, end) in [("source", source), ("target", target)] {
                if let Some(end) = end {
                    self.attr(role, end)?;
                }
            }
        }
        if !held.visible {
            self.attr("visible", "0")?;
        }
        self.raw(">")?;
        self.geometry(held)?;
        self.raw("</mxCell>")?;
        if wrapped {
            self.raw("</UserObject>")?;
        }
        Ok(())
    }

    /// W-R11.
    fn geometry(&mut self, held: &FileCell) -> Result<(), FileWriteError> {
        self.open("mxGeometry")?;
        match &held.cell.shape {
            Shape::Vertex { x, y, width, height } => {
                for (name, value) in [("x", *x), ("y", *y), ("width", width.max(0.0)), ("height", height.max(0.0))] {
                    self.attr(name, &number(value))?;
                }
                self.attr("as", "geometry")?;
                self.raw("/>")
            }
            Shape::Edge { source_point, target_point, points, .. } => {
                let place = held.label_place.unwrap_or_default();
                // A label at the middle of the path with no distance from it, and one with no offset, write nothing, as the numbers are written.
                let at = (number(place.x), number(place.y));
                if at.0 != "0" || at.1 != "0" {
                    self.attr("x", &at.0)?;
                    self.attr("y", &at.1)?;
                }
                self.attr("relative", "1")?;
                self.attr("as", "geometry")?;
                self.raw(">")?;
                self.point(*source_point, Some("sourcePoint"))?;
                self.point(*target_point, Some("targetPoint"))?;
                if !points.is_empty() {
                    self.open("Array")?;
                    self.attr("as", "points")?;
                    self.raw(">")?;
                    for point in points {
                        self.point(*point, None)?;
                    }
                    self.raw("</Array>")?;
                }
                if number(place.dx) != "0" || number(place.dy) != "0" {
                    self.point((place.dx, place.dy), Some("offset"))?;
                }
                self.raw("</mxGeometry>")
            }
            Shape::Label { x, y, offset, size } => {
                let at = (number(*x), number(*y));
                if at.0 != "0" || at.1 != "0" {
                    self.attr("x", &at.0)?;
                    self.attr("y", &at.1)?;
                }
                for (name, value) in [("width", size.0), ("height", size.1)] {
                    let value = number(value.max(0.0));
                    if value != "0" {
                        self.attr(name, &value)?;
                    }
                }
                self.attr("relative", "1")?;
                self.attr("as", "geometry")?;
                self.raw(">")?;
                if number(offset.0) != "0" || number(offset.1) != "0" {
                    self.point(*offset, Some("offset"))?;
                }
                self.raw("</mxGeometry>")
            }
        }
    }

    /// A page's `mxGraphModel` (W-R5, W-R6).
    fn model(&mut self, page: &Page) -> Result<(), FileWriteError> {
        self.open("mxGraphModel")?;
        self.attr("page", "1")?;
        self.attr("pageScale", &share(page.scale))?;
        self.attr("pageWidth", &number(page.width))?;
        self.attr("pageHeight", &number(page.height))?;
        if let Some(colour) = &page.background {
            self.attr("background", colour)?;
        }
        if let Some(back) = &page.background_page {
            let mut json = String::from("{\"src\":");
            json_string(&mut json, &format!("data:page/id,{}", back.id));
            json.push_str(",\"width\":");
            json.push_str(&number(back.width));
            json.push_str(",\"height\":");
            json.push_str(&number(back.height));
            json.push('}');
            self.attr("backgroundImage", &json)?;
        }
        self.raw(">")?;
        self.open("root")?;
        self.raw(">")?;
        self.root_cell(&page.data)?;
        self.layers(&page.layers)?;
        for cell in &page.cells {
            self.cell(cell)?;
        }
        self.raw("</root></mxGraphModel>")
    }

    /// `<diagram id="…" name="…" diacraftUnits="…">` (W-R3).
    fn diagram_start(&mut self, page: &Page) -> Result<(), FileWriteError> {
        self.open("diagram")?;
        self.attr("id", &page.id)?;
        self.attr("name", &page.name)?;
        self.attr(crate::file::UNITS_ATTRIBUTE, &page.units)?;
        self.raw(">")
    }

    /// A plain page: the model inside its `diagram`, whose bytes are the page's.
    fn plain_page(&mut self, page: &Page) -> Result<(), FileWriteError> {
        self.begin_page(&page.name);
        self.diagram_start(page)?;
        // The reader counts the elements of the model alone.
        self.elements = 0;
        self.model(page)?;
        self.raw("</diagram>")?;
        self.end_page();
        Ok(())
    }

    /// A compressed page (W-R4). `decoded` is the bytes of the percent-encoded texts of the pages so far, which is what the reader sums.
    fn compressed_page(&mut self, page: &Page, decoded: &mut usize) -> Result<(), FileWriteError> {
        let limits = self.limits;
        let mut model = Out::new(limits);
        model.begin_page(&page.name);
        model.model(page)?;
        let too_large = || FileWriteError::PageTooLarge { page: model.page.clone(), cap: limits.max_page_bytes };
        let encoded = encode_component(&model.text, limits.max_page_bytes).map_err(|_| too_large())?;
        *decoded = decoded.saturating_add(encoded.len());
        if *decoded > limits.max_file_bytes {
            return Err(FileWriteError::FileTooLarge { cap: limits.max_file_bytes });
        }
        // Writing to a `Vec` does not fail; were it to, the page could not be written.
        let packed = deflate(encoded.as_bytes()).ok_or_else(too_large)?;
        self.page = model.page.clone();
        self.diagram_start(page)?;
        self.raw(&base64(&packed))?;
        self.raw("</diagram>")?;
        self.end_page();
        Ok(())
    }
}

/// The file's bytes (W-R1 to W-R13). Pure: no time, no randomness.
pub fn write_file(file: &File, limits: &FileLimits) -> Result<Vec<u8>, FileWriteError> {
    let bytes = made(file, limits)?;
    // W-R12: never a file the reader refuses. It is counted as the reader will count it.
    read_back(&bytes, limits)?;
    Ok(bytes)
}

/// The file's bytes, written within the caps and not yet read back.
fn made(file: &File, limits: &FileLimits) -> Result<Vec<u8>, FileWriteError> {
    // W-R12: what is counted is counted before anything is written.
    if file.pages.len() > limits.max_pages {
        return Err(FileWriteError::TooManyPages { pages: file.pages.len(), cap: limits.max_pages });
    }
    for page in &file.pages {
        // R38 counts the root cell and the layers as cells.
        let cells = page.cells.len().saturating_add(page.layers.len().max(1)).saturating_add(1);
        if cells > limits.max_cells_per_page {
            return Err(FileWriteError::TooManyCells { page: shown(&page.name, NAME_CHARS), cells, cap: limits.max_cells_per_page });
        }
    }
    let mut out = Out::new(limits);
    out.open("mxfile")?;
    out.attr("host", "DiaCraft")?;
    if let Some(modified) = &file.modified {
        out.attr("modified", modified)?;
    }
    out.attr("agent", &file.agent)?;
    out.attr("compressed", if file.compressed { "true" } else { "false" })?;
    if file.pages.len() > 1 {
        out.attr("pages", &file.pages.len().to_string())?;
    }
    if !file.vars.is_empty() {
        out.attr("vars", &json_object(&file.vars))?;
    }
    out.raw(">")?;
    let mut decoded = 0usize;
    for page in &file.pages {
        if file.compressed {
            out.compressed_page(page, &mut decoded)?;
        } else {
            out.plain_page(page)?;
        }
    }
    out.raw("</mxfile>")?;
    Ok(out.text.into_bytes())
}

/// The drawing as an image, `picture` with the whole file inside (W-R14): the file as [`write_file`] makes it, put into the picture, and the image read back whole as an open
/// reads it (W-R12), so that a written image reopens as the drawing a `.drawio` file would.
///
/// # Errors
/// What [`write_file`] refuses; a file past the cap of an SVG's `content`, an image past the cap of a file, and a picture that cannot hold the file.
pub fn write_image_file(file: &File, picture: Image<'_>, limits: &FileLimits) -> Result<Vec<u8>, FileWriteError> {
    let image = embed::wrap(&made(file, limits)?, picture, limits)?;
    read_back(&image, limits)?;
    Ok(image)
}

/// Refuses a written file that the reader refuses, held to the budgets of work and of memory of `limits`: its other limits are its own, which the writer holds as it writes. The
/// read is the counting one ([`crate::count`]): the same charges and refusals as an open, and a drawing that is let go as it is counted, so that a save does not hold a second
/// drawing beside the one that is open.
fn read_back(bytes: &[u8], limits: &FileLimits) -> Result<(), FileWriteError> {
    let reader = crate::Limits {
        max_read_work: limits.max_read_work,
        max_model_bytes: limits.max_model_bytes,
        max_svg_content: limits.max_svg_content,
        ..crate::Limits::default()
    };
    crate::count(bytes, &reader).map(drop).map_err(|e| FileWriteError::ReadBackRefused { class: e.class, reason: e.words })
}

/// The XML of one model (`mxGraphModel`, its root cell `0` and its layer `1` first) holding `cells` as a page of a file writes them, wrappers and geometry too (W-R8 to W-R11),
/// at most `max_bytes` bytes: what Copy as draw.io Diagram puts on the clipboard. The caps are a page's (W-R12), with `max_bytes` for its bytes.
pub fn write_cells_model(cells: &[FileCell], max_bytes: usize) -> Result<String, WriteError> {
    if cells.len() > MAX_CELLS {
        return Err(WriteError::TooManyCells(cells.len()));
    }
    let limits = FileLimits { max_attr_bytes: max_bytes, max_page_bytes: max_bytes, max_file_bytes: max_bytes, ..FileLimits::default() };
    let mut out = Out::new(&limits);
    // Every cap that a model alone can pass is a size: the model is too large for what holds it.
    out.cells_model(cells).map_err(|_| WriteError::TooLarge(max_bytes))?;
    Ok(out.text)
}

/// `text` as a JSON string, the characters XML cannot hold left out (what is left below U+0020 is the tab, the line feed and the return).
fn json_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars().filter(|c| keep_char(*c)) {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Names and texts as a JSON object, in order, with no white space.
fn json_object(pairs: &[(String, String)]) -> String {
    let mut out = String::from("{");
    for (at, (name, value)) in pairs.iter().enumerate() {
        if at > 0 {
            out.push(',');
        }
        json_string(&mut out, name);
        out.push(':');
        json_string(&mut out, value);
    }
    out.push('}');
    out
}

/// `data` as a raw DEFLATE stream that this crate's reader takes: stored blocks where compressing would pass the reader's ratio of output to input.
pub(crate) fn deflate(data: &[u8]) -> Option<Vec<u8>> {
    let at = |level: Compression| {
        let mut encoder = DeflateEncoder::new(Vec::new(), level);
        encoder.write_all(data).ok()?;
        encoder.finish().ok()
    };
    let packed = at(Compression::default())?;
    let length = |bytes: &[u8]| u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if ratio_exceeded(length(data), length(&packed), RATIO_FLOOR, MAX_RATIO) {
        return at(Compression::none());
    }
    Some(packed)
}

/// Standard Base64 (RFC 4648 §4) with its padding and no line breaks.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3).saturating_mul(4));
    for chunk in bytes.chunks(3) {
        let byte = |at: usize| u32::from(chunk.get(at).copied().unwrap_or(0));
        let bits = (byte(0) << 16) | (byte(1) << 8) | byte(2);
        let symbol = |shift: u32| char::from(ALPHABET.get(((bits >> shift) & 63) as usize).copied().unwrap_or(b'A'));
        out.push(symbol(18));
        out.push(symbol(12));
        out.push(if chunk.len() > 1 { symbol(6) } else { '=' });
        out.push(if chunk.len() > 2 { symbol(0) } else { '=' });
    }
    out
}

/// The wrapper's own attributes, which no property may take (W-R9).
const WRAPPER_ATTRIBUTES: [&str; 7] = ["id", "label", "tooltip", "link", "linkTarget", "placeholders", "tags"];

/// Whether XML takes `c` as a name by itself (`alone`), or else as a character that follows another in one.
fn xml_takes(c: char, alone: bool) -> bool {
    // An `a` and the character: a name is one of the two, with the `a` in front or without it.
    let mut buffer = [b'a'; 5];
    let Some(room) = buffer.get_mut(1..) else { return false };
    let end = c.encode_utf8(room).len().saturating_add(1);
    let name = buffer.get(usize::from(alone)..end).and_then(|bytes| std::str::from_utf8(bytes).ok());
    name.is_some_and(diacraft_container::xml::is_name)
}

/// `name` as a name XML takes (W-R9): the other characters as `_`, a leading `_` where it does not start with a letter or `_`, or starts with `xml`.
fn clean_name(name: &str) -> String {
    let mut out: String =
        name.chars().map(|c| if matches!(c, '_' | '-' | '.') || (c.is_alphanumeric() && xml_takes(c, false)) { c } else { '_' }).collect();
    if out.is_empty() {
        return "_".to_owned();
    }
    let starts = out.chars().next().is_some_and(|c| c == '_' || (c.is_alphabetic() && xml_takes(c, true)));
    let reserved = out.as_bytes().get(..3).is_some_and(|start| start.eq_ignore_ascii_case(b"xml"));
    if !starts || reserved {
        out.insert(0, '_');
    }
    out
}

/// `base`, or `base_2`, `base_3` and so on, the first that is free (W-R9), looking from the number `from`; and the number to look from next. `held` is how many names
/// `taken` can say yes to, so that one of the next `held + 1` numbers is free.
fn free_name(base: &str, from: usize, taken: impl Fn(&str) -> bool, held: usize) -> (String, usize) {
    if !WRAPPER_ATTRIBUTES.contains(&base) && !taken(base) {
        return (base.to_owned(), from);
    }
    let last = from.saturating_add(held);
    let number = (from..last).find(|n| !taken(&format!("{base}_{n}"))).unwrap_or(last);
    (format!("{base}_{number}"), number.saturating_add(1))
}

/// The property names of one wrapper as they are taken: what is taken, and for each base the number to try next, so that a wrapper of one name many times over is
/// not looked through again for each.
#[derive(Default)]
struct Names {
    taken: HashSet<String>,
    next: HashMap<String, usize>,
}

impl Names {
    fn take(&mut self, name: &str) -> String {
        let base = clean_name(name);
        let from = self.next.get(&base).copied().unwrap_or(2);
        let (held, next) = free_name(&base, from, |name| self.taken.contains(name), self.taken.len());
        self.next.insert(base, next);
        self.taken.insert(held.clone());
        held
    }
}

/// W-R9's name for `name`, given the names already taken in this wrapper (for the mapping's own use and the tests).
pub fn property_name(name: &str, taken: &[String]) -> String {
    let held: HashSet<&str> = taken.iter().map(String::as_str).collect();
    free_name(&clean_name(name), 2, |name| held.contains(name), held.len()).0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 4648 §10's vectors.
    #[test]
    fn base64_is_the_standards() {
        for (bytes, text) in
            [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")]
        {
            assert_eq!(base64(bytes.as_bytes()), text);
        }
        assert_eq!(base64(&[0xFB, 0xEF, 0xFF]), "++//");
    }

    #[test]
    fn the_selections_model_counts_its_own_four_elements_toward_the_caps() {
        let cell = FileCell {
            cell: Cell {
                id: "2".to_owned(),
                parent: "1".to_owned(),
                label: String::new(),
                style: Vec::new(),
                link: None,
                shape: Shape::Vertex { x: 0.0, y: 0.0, width: 1.0, height: 1.0 },
            },
            wrapper: Wrapper::default(),
            label_place: None,
            visible: true,
        };
        let cells = [cell];
        let model = |limits: &FileLimits| Out::new(limits).cells_model(&cells);
        // The model, its root, the root cell and the layer, then the cell and its geometry.
        let elements = |max_page_elements| FileLimits { max_page_elements, ..FileLimits::default() };
        assert_eq!(model(&elements(5)), Err(FileWriteError::TooManyElements { page: String::new(), cap: 5 }));
        assert_eq!(model(&elements(6)), Ok(()));
        // The same four and their three attributes, then the cell's four attributes and the geometry's five.
        let items = |max_page_items| FileLimits { max_page_items, ..FileLimits::default() };
        assert_eq!(model(&items(17)), Err(FileWriteError::TooManyElements { page: String::new(), cap: 17 }));
        assert_eq!(model(&items(18)), Ok(()));
    }

    #[test]
    fn the_first_free_number_is_taken_and_one_is_always_free() {
        // The names held are exactly `base` and the numbers up to the last one looked at before it.
        let taken = |name: &str| ["n", "n_2", "n_3"].contains(&name);
        assert_eq!(free_name("n", 2, taken, 3), ("n_4".to_owned(), 5));
        assert_eq!(free_name("m", 2, taken, 3), ("m".to_owned(), 2));
    }
}
