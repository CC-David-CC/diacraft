//! A drawing as one web page: the engine's half of the export, which `file.export` with an
//! `.html` name and `diacraft-cli export --out x.html` both run.
//!
//! The SVG crate writes the file ([`diacraft_svg::export_html`]) and sits below the engine, so it cannot know which address a click follows or what a shape's data shows. **This module
//! decides both, and hands the writer only what it checked**:
//!
//! * **The pages** ([`Pick`]): every page that is not a background, in the order the tabs show them, or the pages a list names (in that same order, each once). A drawing whose pages are
//!   all backgrounds exports its first page, as `file.export` picks one for a picture. A background page is drawn behind the pages that use it and is never a page of its own.
//! * **The links**: a shape's default `Hyperlink` row (`Default`, else the first by `SortKey` and then by order) wraps its drawing. The row is resolved by
//!   [`links::resolve`], the rule a click follows, and an address of the web, FTP or mail is written again from what it checked and passes [`links::check_opening`] as the window's last look
//!   does. A link of this drawing is `#page-<id>` or `#shape-<page>-<id>` **when that page is in the file**. Every other address is not written: the shape is drawn plain and the link is
//!   counted in [`WebPage::links_refused`]. The shape's other `Hyperlink` rows (those not hidden) are rows of its "Shape data" table, a link each by the same rules.
//! * **The shape data**: the rows of the `Property` section that are not hidden, read by the reader every other route uses ([`shapedata`], through [`Worked`], so a cell that
//!   holds a formula and no saved value shows what the formula works out to), each as its shape, its label and the value it shows. A shape whose layers are all hidden is left out of the
//!   table, as it is out of the drawing.
//!
//! **Hostile input.** Every walk of a page is bounded by the model's own caps (`MAX_SHAPES_PER_PAGE`, `MAX_SHAPE_DEPTH`), a list of page ids by [`MAX_PAGE_LIST`], and the rows of the data
//! table by [`MAX_DATA_ROWS`] rows and [`MAX_DATA_BYTES`] bytes for the whole file: past either a row is left out and counted in [`WebPage::data_rows_left_out`], never dropped without a word.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Page, Resolver, Shape, ShapeRef, SheetRef, TextPart};
use diacraft_render::export::{TextMode, export_limits};
use diacraft_render::{Renderer, Skipped};
use diacraft_svg::{DataRow, DataValue, HtmlLinks, HtmlOptions, HtmlPage, PageLink, export_html};

use crate::draw::layers;
use crate::draw::links::{self, Link, Target};
use crate::draw::shapedata;

/// The most page ids a list may name: more than any drawing has pages.
pub const MAX_PAGE_LIST: usize = 100_000;

/// The most rows the data tables of one file hold in all.
pub const MAX_DATA_ROWS: usize = 100_000;

/// The most bytes of text the rows of the data tables hold in all (what is read of the drawing, before it is escaped): past it a row is left out and counted, as past
/// [`MAX_DATA_ROWS`]. The file itself is held to its own cap as well.
pub const MAX_DATA_BYTES: usize = 64 * 1024 * 1024;

/// The most characters of the text a shape is named by in the data table, when it has neither an alt text title nor a name.
const NAME_FROM_TEXT_CHARS: usize = 80;

/// The most characters of a link's title or of a shape's name in the table.
const MAX_NAME_CHARS: usize = 256;

/// Which pages of the drawing go in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick<'a> {
    /// Every page that is not a background, in order.
    All,
    /// The pages with these ids, in the order the drawing numbers them.
    Only(&'a [u32]),
}

/// What a web page is made of.
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub pick: Pick<'a>,
    /// The file's title and heading: the caller settles it ([`default_title`] is what a caller with no title of its own gives).
    pub title: &'a str,
    /// Whether each page has its "Shape data" table.
    pub details: bool,
    pub text: TextMode,
}

/// A finished web page and what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct WebPage {
    /// The file.
    pub bytes: Vec<u8>,
    /// The pages in the file, in order: each `ID` and name.
    pub pages: Vec<(u32, String)>,
    /// How many links were written (a shape's default link, and its other links in the data table).
    pub links_written: usize,
    /// How many links were not: an address no click follows, a link of this drawing to a page that is not in the file, or a row that could not be read.
    pub links_refused: usize,
    /// The rows of the data tables.
    pub data_rows: usize,
    /// The rows left out because the tables hold [`MAX_DATA_ROWS`].
    pub data_rows_left_out: usize,
    /// What was left out or drawn by a stand-in, as the SVG export counts it.
    pub skipped: Vec<Skipped>,
}

/// Why no web page was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// What the caller asked for is wrong: the words say what.
    Bad(String),
    /// The drawing could not be written as asked.
    Failed(String),
}

/// The title of a web page whose caller gave none: the name of the drawing's file without its type (`plan` of `plan.vsdx`, and of `plan.drawio.svg`), else the drawing's own title when it has
/// one, else the name of the first page of the file.
pub fn default_title(path: Option<&Path>, doc: &Document, first_page: &str) -> String {
    let from_file = path.and_then(|p| p.file_name()).and_then(|n| n.to_str()).map(stem).filter(|s| !s.trim().is_empty());
    if let Some(name) = from_file {
        return crate::text::shown(name, MAX_NAME_CHARS);
    }
    let title = doc.title.trim();
    if !title.is_empty() && title != "Untitled" {
        return crate::text::shown(title, MAX_NAME_CHARS);
    }
    crate::text::shown(first_page, MAX_NAME_CHARS)
}

/// A file's name without its type: a diagram inside a picture (`.drawio.svg`, `.drawio.png`) has two dots in its type.
fn stem(name: &str) -> &str {
    for double in [".drawio.svg", ".drawio.png"] {
        if let Some(at) = name.len().checked_sub(double.len())
            && let Some(end) = name.get(at..)
            && end.eq_ignore_ascii_case(double)
        {
            return name.get(..at).unwrap_or(name);
        }
    }
    Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or(name)
}

/// The pages `pick` chooses: their `ID`s and names, in the order the drawing numbers them.
pub fn pick_pages(doc: &Document, pick: Pick<'_>) -> Result<Vec<(u32, String)>, Failure> {
    match pick {
        Pick::All => {
            let pages: Vec<(u32, String)> = doc.numbered_pages().filter(|p| !p.background).map(|p| (p.id, p.name.to_string())).collect();
            if !pages.is_empty() {
                return Ok(pages);
            }
            // Every page is a background page, so the first page stands in, as it does for a picture.
            doc.first_foreground_page().map(|p| vec![(p.id, p.name.to_string())]).ok_or_else(|| Failure::Bad("the drawing has no pages".to_owned()))
        }
        Pick::Only(ids) => {
            if ids.is_empty() {
                return Err(Failure::Bad("`pages` names no page: give page ids, or `all`".to_owned()));
            }
            if ids.len() > MAX_PAGE_LIST {
                return Err(Failure::Bad(format!("`pages` names more than {MAX_PAGE_LIST} pages")));
            }
            let wanted: HashSet<u32> = ids.iter().copied().collect();
            for id in &wanted {
                if doc.page(*id).is_none() {
                    return Err(Failure::Bad(format!("no page has id {id}")));
                }
            }
            let mut seen = HashSet::new();
            let pages: Vec<(u32, String)> =
                doc.numbered_pages().filter(|p| wanted.contains(&p.id) && seen.insert(p.id)).map(|p| (p.id, p.name.to_string())).collect();
            if pages.is_empty() { Err(Failure::Bad("`pages` names no page of the drawing".to_owned())) } else { Ok(pages) }
        }
    }
}

/// What the walk of the pages gathers.
#[derive(Default)]
struct Gathered {
    links: HtmlLinks,
    written: usize,
    refused: usize,
    rows: usize,
    /// The bytes of text the rows hold.
    bytes: usize,
    left_out: usize,
}

/// Writes the pages `request` picks of `doc` as one web page, drawn by `renderer` (its faces and its threads are the caller's).
pub fn make(doc: &Document, renderer: &mut Renderer, request: &Request<'_>) -> Result<WebPage, Failure> {
    let chosen = pick_pages(doc, request.pick)?;
    let in_file: HashSet<u32> = chosen.iter().map(|(id, _)| *id).collect();
    let mut gathered = Gathered::default();
    let mut pages: Vec<HtmlPage> = Vec::with_capacity(chosen.len());
    // One resolver for every shape of every page, so that what it builds is built once.
    let res = Resolver::new(doc);
    for (id, name) in &chosen {
        let data = match doc.page(*id) {
            Some(page) => gather_page(doc, &res, page, &in_file, request.details, &mut gathered),
            None => Vec::new(),
        };
        pages.push(HtmlPage { id: *id, name: name.clone(), data });
    }
    let options = HtmlOptions {
        title: request.title.to_owned(),
        lang: diacraft_doc::lang::stated_language(doc).map(|tag| tag.as_str().to_owned()),
        px_per_inch: 96.0,
        paper: Some(Rgba::WHITE),
        text: request.text,
        details: request.details,
        max_bytes: diacraft_render::export::MAX_EXPORT_BYTES,
    };
    let links = Arc::new(std::mem::take(&mut gathered.links));
    let made = export_html(renderer, doc, &pages, &links, &options, export_limits()).map_err(|e| Failure::Failed(e.to_string()))?;
    let refused = gathered.refused.saturating_add(made.dropped_links);
    let written = gathered.written.saturating_sub(made.dropped_links);
    Ok(WebPage {
        bytes: made.bytes,
        pages: chosen,
        links_written: written,
        links_refused: refused,
        data_rows: gathered.rows,
        data_rows_left_out: gathered.left_out,
        skipped: made.skipped,
    })
}

/// What the walk of a page reads with: the drawing, the one resolver, the pages that are in the file and whether the tables are wanted.
struct Walk<'a, 'd> {
    doc: &'a Document,
    res: &'a Resolver<'d>,
    in_file: &'a HashSet<u32>,
    details: bool,
}

/// The name a shape has in the data table, worked out when the first row needs it.
struct Namer<'a, 'd> {
    res: &'a Resolver<'d>,
    at: &'a ShapeRef,
    shape: &'a Shape,
    named: Option<String>,
}

impl Namer<'_, '_> {
    fn get(&mut self) -> String {
        let (res, at, shape) = (self.res, self.at, self.shape);
        self.named.get_or_insert_with(|| shape_name(res, at, shape)).clone()
    }
}

/// Reads the links and the shape data of every shape of `page` into `gathered`, and gives the page's table.
fn gather_page(doc: &Document, res: &Resolver<'_>, page: &Page, in_file: &HashSet<u32>, details: bool, gathered: &mut Gathered) -> Vec<DataRow> {
    let walk = Walk { doc, res, in_file, details };
    let owner = Owner::Page(page.id);
    // The shapes whose layers are all hidden are not drawn, so their rows are not in the table either; a group's members go by their own lists.
    let standing = layers::page_standing(doc, page.id).unwrap_or_default();
    let mut rows: Vec<DataRow> = Vec::new();
    // Depth first, in document order: the stack pops the last pushed first, so each level is pushed in reverse.
    let mut pending: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
    for (at, shape) in page.shapes.iter().enumerate().collect::<Vec<_>>().into_iter().rev() {
        pending.push((ShapeRef::top(owner, u32::try_from(at).unwrap_or(u32::MAX)), shape));
    }
    let mut visited = 0usize;
    while let Some((at, shape)) = pending.pop() {
        visited += 1;
        if visited > MAX_SHAPES_PER_PAGE {
            break;
        }
        if shape.del {
            continue;
        }
        if !standing.get(&shape.id).is_some_and(|standing| standing.hidden) {
            walk.shape(page.id, &at, shape, gathered, &mut rows);
        }
        if at.path.len() < MAX_SHAPE_DEPTH {
            for (i, child) in shape.children.iter().enumerate().collect::<Vec<_>>().into_iter().rev() {
                pending.push((at.child(u32::try_from(i).unwrap_or(u32::MAX)), child));
            }
        }
    }
    rows
}

impl Walk<'_, '_> {
    /// One shape: its default link, its other links and its shape data.
    fn shape(&self, page: u32, at: &ShapeRef, shape: &Shape, gathered: &mut Gathered, rows: &mut Vec<DataRow>) {
        let mut namer = Namer { res: self.res, at, shape, named: None };
        self.links(page, at, shape.id, &mut namer, gathered, rows);
        if self.details {
            self.data(at, &mut namer, gathered, rows);
        }
    }

    /// The links of one shape: the default one wraps its drawing, the others are rows of its table, and what is not written is counted.
    fn links(&self, page: u32, at: &ShapeRef, id: u32, namer: &mut Namer<'_, '_>, gathered: &mut Gathered, rows: &mut Vec<DataRow>) {
        let found = match links::read_links_with(self.doc, self.res, at) {
            Ok(found) => found,
            // A shape whose links cannot be read (too many rows, too much text) is one link that could not be written.
            Err(_) => {
                gathered.refused = gathered.refused.saturating_add(1);
                return;
            }
        };
        let default = default_link(&found);
        for (i, link) in found.iter().enumerate() {
            let is_default = Some(i) == default;
            // A link a person cannot reach (hidden in the shape's menu) and that is not the shape's own is not listed.
            if !is_default && link.invisible {
                continue;
            }
            let Some((made, anchor)) = checked(self.doc, link, self.in_file) else {
                gathered.refused = gathered.refused.saturating_add(1);
                continue;
            };
            if let Some((anchor_page, anchor_shape)) = anchor {
                gathered.links.add_anchor(anchor_page, anchor_shape);
            }
            gathered.written = gathered.written.saturating_add(1);
            if is_default {
                gathered.links.set_link(page, id, made);
            } else if self.details {
                let said = if link.description.trim().is_empty() { link.address.trim().to_owned() } else { link.description.trim().to_owned() };
                let said = if said.is_empty() { made.href.clone() } else { said };
                let value = DataValue::Link { text: crate::text::shown(&said, MAX_NAME_CHARS), href: made.href, new_window: made.new_window };
                push_row(gathered, rows, DataRow { shape: namer.get(), label: "Link".to_owned(), value });
            }
        }
    }

    /// The rows of the shape's data that are shown.
    fn data(&self, at: &ShapeRef, namer: &mut Namer<'_, '_>, gathered: &mut Gathered, rows: &mut Vec<DataRow>) {
        let Ok(listed) = shapedata::read_sheet_with(self.doc, self.res, &SheetRef::Shape(at.clone())) else { return };
        for field in listed.fields.iter().filter(|f| !f.invisible) {
            let label = if field.label.trim().is_empty() { field.row.clone() } else { field.label.clone() };
            push_row(gathered, rows, DataRow { shape: namer.get(), label, value: DataValue::Text(field.shown.clone()) });
        }
    }
}

/// Adds a row, or counts it left out when the tables are full.
fn push_row(gathered: &mut Gathered, rows: &mut Vec<DataRow>, row: DataRow) {
    let text = match &row.value {
        DataValue::Text(text) => text.len(),
        DataValue::Link { text, href, .. } => text.len().saturating_add(href.len()),
    };
    let size = row.shape.len().saturating_add(row.label.len()).saturating_add(text);
    if gathered.rows >= MAX_DATA_ROWS || gathered.bytes.saturating_add(size) > MAX_DATA_BYTES {
        gathered.left_out = gathered.left_out.saturating_add(1);
        return;
    }
    gathered.rows += 1;
    gathered.bytes = gathered.bytes.saturating_add(size);
    rows.push(row);
}

/// The link a shape's drawing carries: the one marked `Default`, else the first by `SortKey` and then by order among those that are not hidden, else the first.
fn default_link(found: &[Link]) -> Option<usize> {
    found.iter().position(|l| l.default).or_else(|| links::menu_order(found).first().copied()).or_else(|| (!found.is_empty()).then_some(0))
}

/// What a link is written as, or `None` when it is not written, and the shape it points at, when it points at one.
fn checked(doc: &Document, link: &Link, in_file: &HashSet<u32>) -> Option<(PageLink, Option<(u32, u32)>)> {
    let title: String = link.description.trim().chars().take(MAX_NAME_CHARS).collect();
    match links::resolve(doc, link).ok()? {
        Target::Web { url } | Target::Mail { url } => {
            // The window's last look at an address, as a click gives it: written as a follow writes it.
            links::check_opening(&url).ok()?;
            Some((PageLink { href: url, title, new_window: link.new_window }, None))
        }
        Target::Page { page } => in_file.contains(&page).then(|| (PageLink { href: format!("#page-{page}"), title, new_window: false }, None)),
        Target::Shape { page, shape } => {
            in_file.contains(&page).then(|| (PageLink { href: format!("#shape-{page}-{shape}"), title, new_window: false }, Some((page, shape))))
        }
    }
}

/// What a shape is called in the data table: its alt text title, else its name, else the first characters of its text, else `Sheet.<id>`.
fn shape_name(res: &Resolver<'_>, at: &ShapeRef, shape: &Shape) -> String {
    let alt = diacraft_doc::alt_text::read(res, &SheetRef::Shape(at.clone()));
    let title = alt.title.text.trim();
    if alt.title.has_text() && !title.is_empty() {
        return title.chars().take(MAX_NAME_CHARS).collect();
    }
    let named = shape.name.as_deref().filter(|n| !n.trim().is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.trim().is_empty()));
    if let Some(name) = named {
        return name.trim().chars().take(MAX_NAME_CHARS).collect();
    }
    let text = first_text(shape);
    if !text.is_empty() {
        return text;
    }
    format!("Sheet.{}", shape.id)
}

/// The first [`NAME_FROM_TEXT_CHARS`] characters of the shape's own text, with each run of white space (a line break too) as one space.
fn first_text(shape: &Shape) -> String {
    let Some(text) = &shape.text else { return String::new() };
    let mut out = String::new();
    let mut counted = 0usize;
    let mut space = false;
    'parts: for part in &text.parts {
        let piece: &str = match part {
            TextPart::Chars(s) => s,
            TextPart::Fld { text, .. } => text,
            _ => continue,
        };
        for c in piece.chars() {
            if c.is_whitespace() || c.is_control() {
                space = !out.is_empty();
                continue;
            }
            if space {
                out.push(' ');
                counted += 1;
                space = false;
            }
            if counted >= NAME_FROM_TEXT_CHARS {
                break 'parts;
            }
            out.push(c);
            counted += 1;
        }
    }
    out
}
