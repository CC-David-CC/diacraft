//! Page designs: the 25 page backgrounds and the 24 borders with titles of DiaCraft's own, put on a page as real shapes (`page.design_background`, `page.design_border`, `page.design_title`;
//! `docs/editing-commands.md`, "Page designs"). The shapes are ordinary cells, so a person edits them, a save holds them and a resize draws them again.
//!
//! * Our rule. A design belongs to one *design page*: a background page (`VBackground-N`) that holds the background and the border of the pages
//!   that name it, one of each at most. The page names it (`BackPage`). A design page is found by the marks of its shapes and by nothing else.
//! * Our rule. A design is drawn on a logical page of 400 by 300 units, `U` = `MIN(PageWidth/400, PageHeight/300)`. A share of the page's width or height stretches with the
//!   page; a stroke, a title band or a cut corner is a number of units (the strokes and the title are paper lengths: the scale of the page is divided out).
//! * Our rule. Every length of every shape is a formula of the page's cells (`ThePage!PageWidth`), so that a page that changes size draws its design again.
//! * Our rule. Every shape a design makes holds the `User` row `DiaCraftDecor`: `background:<id>`, `border:<id>`, `title:<id>` (the title words) or `ground:<family>:<id>`
//!   (the sheet of paper, or the gradient, under it all). The ground is under the background, the background under the border, and a person's own shapes are over all of them.
//! * `documented`. A design page takes the size and the drawing scale of the largest page, by area on paper, that names it directly or through other backgrounds. The
//!   change is part of the edit that made it ([`follow_pages`]), so one undo takes both back.
//! * Our rule (a pick creates a background page and No Background removes the assignment). A person's own background stays: the design page names it
//!   as its own background, so it is drawn under the design (a design page over one has no plain paper ground, which would hide it; a coloured or gradient ground is the design, and is
//!   drawn). Taking the design off gives the page that background back, and removes a design page that is left with no shape and that no page names.
//! * Our rule. A design page that another page names is copied before it changes for one page (a design or its title words), so that the other page keeps what it had. A change
//!   made on the design page itself changes it for all.
//! * Our rule. A change of one family leaves the shapes of the other as they are. The title words go from a border to the next (characters and fields; the formatting runs of
//!   the old shape are not carried).
//! * [`gallery`]: what the galleries take from the reference galleries. A design is one page-sized group of its pieces, a
//!   background is locked, a border holds a footer of the page number and the date and the Hide Footer item, and a design a drawing holds by the reference's name is the page's design.
//! * The Sketch Paper is the last background: a paper ground, 140 fibres in one shape and 160 specks in one shape, scattered by a fixed seed. Its group, its ground and
//!   its two shapes hold `SketchEnabled` 0 of their own, so the sketch of a theme or of the drawing's styles leaves the texture plain.
//! * Our rule (Background Color). A colour picked is written into the ground of the page's background design ([`ground_of`],
//!   [`set_ground_colour`]): a solid ground's fill, a gradient ground's first ink (its second stays), a theme colour as the formula, and `default` the design's own first ink. A design
//!   page another page names is copied first (provisional until the census says what the reference application does). A tile chosen again draws the ground again.

mod backgrounds;
mod borders;
mod gallery;
mod kit;
mod shape;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MAX_SHAPES_PER_PAGE, Page, Shape, TextPart, Value};
use diacraft_sort::SharedSort as _;

use self::shape::{Fill, Piece, TitleBox, TitleWords, piece_shape, title_shape};
use super::page_setup::{follow_size, size_cells};
use super::pages::background_name;
use super::shapes::page_stats;
use super::{Problem, delete_shapes, page_mut, read_setup, require_page, set_text};
use super::{add_background_page, duplicate_page, set_background};

pub use backgrounds::SKETCH_PAPER;
pub(crate) use gallery::declared_rows;
pub use gallery::{BACKGROUND_KEYS, BORDER_KEYS};
pub use shape::Ink;

/// The width of the page [`sample`] makes, in inches; it is 3 inches high.
pub const SAMPLE_WIDTH: f64 = 4.0;
/// The name of the `User` row that marks a shape of a design.
pub const MARK_ROW: &str = "DiaCraftDecor";
/// The words a new title shows.
pub const DEFAULT_TITLE: &str = "Title";

/// The two families of designs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Background,
    Border,
}

impl Family {
    fn word(self) -> &'static str {
        match self {
            Family::Background => "background",
            Family::Border => "border",
        }
    }

    /// The folder of the design boards this family was drawn from.
    pub fn board_group(self) -> &'static str {
        match self {
            Family::Background => "page-backgrounds",
            Family::Border => "borders-and-titles",
        }
    }
}

/// What stands under a background design's shapes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Ground {
    Paper,
    Mist,
    Linear { from: Ink, to: Ink },
    RadialTopRight { from: Ink, to: Ink },
}

impl Ground {
    /// Whether the ground is plain paper, which a design page over a person's background leaves out.
    fn is_plain_paper(self) -> bool {
        matches!(self, Ground::Paper)
    }

    /// Its first ink: the fill of a solid ground, the first colour of a gradient. What Background Color's Use Default gives back.
    fn first_ink(self) -> Ink {
        match self {
            Ground::Paper => Ink::Paper,
            Ground::Mist => Ink::Mist,
            Ground::Linear { from, .. } | Ground::RadialTopRight { from, .. } => from,
        }
    }

    fn piece(self) -> Piece {
        let fill = match self {
            Ground::Paper => Fill::Solid(Ink::Paper),
            Ground::Mist => Fill::Solid(Ink::Mist),
            Ground::Linear { from, to } => Fill::Gradient { from, to, dir: 0, angle: 0.0 },
            // `FillGradientDir` 6: radial from the top right.
            Ground::RadialTopRight { from, to } => Fill::Gradient { from, to, dir: 6, angle: 0.0 },
        };
        let mut path = kit::rectangle();
        path.stroked = false;
        Piece { frame: kit::page(), paths: vec![path], fill: Some(fill), line: None }
    }
}

/// One design.
#[derive(Debug)]
pub struct Design {
    /// Its stable id: its name in lower case with dashes.
    pub id: &'static str,
    pub name: &'static str,
    /// The inks of its board: every fill and line of its shapes is one of them.
    pub inks: &'static [Ink],
    ground: Ground,
    draw: fn() -> Vec<Piece>,
    /// Where its title stands: borders have one.
    title: Option<fn() -> TitleBox>,
}

/// The designs of a family that were drawn from the boards, which come first in it: twelve designs a board.
const BOARD_DESIGNS: usize = 24;

/// The designs of a family, in board order; the Sketch Paper stands last among the backgrounds.
pub fn designs(family: Family) -> &'static [Design] {
    match family {
        Family::Background => &backgrounds::BACKGROUNDS,
        Family::Border => &borders::BORDERS,
    }
}

/// The design of a family with this id.
pub fn design(family: Family, id: &str) -> Option<&'static Design> {
    designs(family).iter().find(|d| d.id == id)
}

/// The board a design was drawn from, and its row and column on it (twelve designs a board, four across): the `index` is its place among the family's. `None` for a design drawn from no
/// board (the Sketch Paper).
pub fn board_place(family: Family, index: usize) -> Option<(String, usize, usize)> {
    (index < BOARD_DESIGNS).then(|| {
        let board = format!("{}/folio-a-0{}", family.board_group(), index / 12 + 1);
        (board, index % 12 / 4 + 1, index % 4 + 1)
    })
}

/// What the mark of a shape says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layer<'a> {
    Ground(Family, &'a str),
    Background(&'a str),
    Border(&'a str),
    Title(&'a str),
}

fn parse_mark(text: &str) -> Option<Layer<'_>> {
    let (kind, rest) = text.split_once(':')?;
    match kind {
        "background" => Some(Layer::Background(rest)),
        "border" => Some(Layer::Border(rest)),
        "title" => Some(Layer::Title(rest)),
        "ground" => {
            let (family, id) = rest.split_once(':')?;
            match family {
                "background" => Some(Layer::Ground(Family::Background, id)),
                "border" => Some(Layer::Ground(Family::Border, id)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// What the `User.DiaCraftDecor` cell of a shape says.
fn mark_of(shape: &Shape) -> Option<&str> {
    let user = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let row = user.rows.iter().find(|r| r.name.as_deref() == Some(MARK_ROW))?;
    row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text())
}

/// Whether the shape is one a background design made: one of its shapes or its ground (the marks `background:` and `ground:`).
pub(crate) fn is_background_design(shape: &Shape) -> bool {
    mark_of(shape).is_some_and(|mark| mark.starts_with("background:") || mark.starts_with("ground:"))
}

/// The `SketchEnabled` 0 a background design's shape holds, so that neither a theme nor `document.sketch` draws it by hand.
pub(crate) fn sketch_off_cell() -> Cell {
    Cell::constant(Value::from_text("0")).with_unit("BOOL")
}

/// **The one rule of what keeps a background design plain**: a shape of one that holds no `SketchEnabled` gets 0 ([`sketch_off_cell`]), and one that holds a value keeps it. Whatever makes
/// such a shape calls this once the shape has its mark.
pub(crate) fn hold_sketch_off(shape: &mut Shape) {
    if is_background_design(shape) && shape.sheet.cell("SketchEnabled").is_none() {
        // A direct cell of a name the model holds: the write cannot be refused.
        let _ = Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct("SketchEnabled"), sketch_off_cell());
    }
}

fn layer_of(shape: &Shape) -> Option<Layer<'_>> {
    mark_of(shape).and_then(parse_mark)
}

/// What a shape of a design page is: its mark, or the reference's design it is an instance of.
fn layer_in<'a>(doc: &Document, shape: &'a Shape) -> Option<Layer<'a>> {
    layer_of(shape).or_else(|| {
        gallery::imported(doc, shape).map(|(family, key)| match family {
            Family::Background => Layer::Background(key),
            Family::Border => Layer::Border(key),
        })
    })
}

fn is_design_page(doc: &Document, page: &Page) -> bool {
    page.background && page.shapes.iter().any(|s| layer_in(doc, s).is_some())
}

/// The design page of `page`: the page itself when it is one, else the one it names.
fn host_of(doc: &Document, page: u32) -> Option<u32> {
    let found = doc.page(page)?;
    if is_design_page(doc, found) {
        return Some(page);
    }
    found.back_page.filter(|back| doc.page(*back).is_some_and(|p| is_design_page(doc, p)))
}

/// The designs a design page holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Layers {
    background: Option<String>,
    border: Option<String>,
}

impl Layers {
    fn of(&self, family: Family) -> Option<&str> {
        match family {
            Family::Background => self.background.as_deref(),
            Family::Border => self.border.as_deref(),
        }
    }

    fn with(mut self, family: Family, id: Option<&str>) -> Layers {
        let id = id.map(str::to_owned);
        match family {
            Family::Background => self.background = id,
            Family::Border => self.border = id,
        }
        self
    }

    fn is_empty(&self) -> bool {
        self.background.is_none() && self.border.is_none()
    }
}

fn layers_of(doc: &Document, host: u32) -> Layers {
    let mut layers = Layers::default();
    let Some(page) = doc.page(host) else { return layers };
    for shape in page.shapes.iter() {
        let (family, id) = match layer_in(doc, shape) {
            Some(Layer::Background(id) | Layer::Ground(Family::Background, id)) => (Family::Background, id),
            Some(Layer::Border(id) | Layer::Title(id)) => (Family::Border, id),
            _ => continue,
        };
        if layers.of(family).is_none() {
            layers = layers.with(family, Some(id));
        }
    }
    layers
}

/// What `page` shows of the designs, as the commands answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The page `page` names as its background, or `page` itself when it is the design page.
    pub background_page: Option<u32>,
    pub background: Option<String>,
    pub border: Option<String>,
    /// The title words (characters only).
    pub title: Option<String>,
}

/// What the page shows of the designs.
pub fn shown(doc: &Document, page: u32) -> Shown {
    let host = host_of(doc, page);
    let layers = host.map_or_else(Layers::default, |h| layers_of(doc, h));
    let background_page = host.filter(|h| *h == page).or_else(|| doc.page(page).and_then(|p| p.back_page));
    let title = host.and_then(|h| title_words(doc, h)).map(|words| {
        words
            .parts
            .iter()
            .filter_map(|part| match part {
                TextPart::Chars(text) => Some(text.as_ref()),
                TextPart::Fld { text, .. } => Some(text.as_ref()),
                _ => None,
            })
            .collect()
    });
    Shown { background_page, background: layers.background, border: layers.border, title }
}

/// The title shape of a design page: one of its own, or a member of its border.
fn title_of(doc: &Document, host: u32) -> Option<&Shape> {
    let is_title = |s: &Shape| matches!(layer_of(s), Some(Layer::Title(_)));
    let shapes = &doc.page(host)?.shapes;
    shapes.iter().map(Arc::as_ref).find(|s| is_title(s)).or_else(|| {
        shapes
            .iter()
            .filter(|s| s.kind == diacraft_doc::ShapeType::Group && matches!(layer_of(s), Some(Layer::Border(_))))
            .find_map(|group| group.children.iter().map(Arc::as_ref).find(|s| is_title(s)))
    })
}

/// The title shape of a design page.
fn title_id(doc: &Document, host: u32) -> Option<u32> {
    title_of(doc, host).map(|s| s.id)
}

/// The words of the title shape of a design page, with the `Field` section their fields read.
fn title_words(doc: &Document, host: u32) -> Option<TitleWords> {
    let shape = title_of(doc, host)?;
    let parts = shape
        .text
        .as_ref()
        .map_or_else(Vec::new, |text| text.parts.iter().filter(|part| matches!(part, TextPart::Chars(_) | TextPart::Fld { .. })).cloned().collect());
    let fields = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Field").map(Arc::clone);
    Some(TitleWords { parts, fields })
}

/// What a change of a design did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Applied {
    pub changed: bool,
    /// The design page that was drawn on, when shapes were made.
    pub drawn_on: Option<u32>,
    /// The highest `ID` given on it.
    pub highest: u32,
}

const UNCHANGED: Applied = Applied { changed: false, drawn_on: None, highest: 0 };

/// The pages other than `page` that name `host` as their background.
fn others_name(doc: &Document, host: u32, page: u32) -> bool {
    doc.pages.iter().any(|p| p.id != page && p.back_page == Some(host))
}

/// The ids of the shapes of `page` for which `keep` is false, among those a design made.
fn design_shapes(doc: &Document, page: u32, goes: impl Fn(Layer<'_>) -> bool) -> Vec<u32> {
    doc.page(page).map_or_else(Vec::new, |p| p.shapes.iter().filter(|s| layer_in(doc, s).is_some_and(&goes)).map(|s| s.id).collect())
}

/// Takes every design off the page: `host` is its design page.
fn clear(doc: &mut Document, page: u32, host: u32) -> Result<Applied, Problem> {
    let under = doc.page(host).and_then(|p| p.back_page);
    if host != page && others_name(doc, host, page) {
        set_background(doc, page, under)?;
        return Ok(Applied { changed: true, ..UNCHANGED });
    }
    let made = design_shapes(doc, host, |_| true);
    if !made.is_empty() {
        delete_shapes(doc, host, &made)?;
    }
    if host != page && doc.page(host).is_some_and(|p| p.shapes.is_empty()) {
        set_background(doc, page, under)?;
        super::delete_page(doc, host)?;
    }
    Ok(Applied { changed: true, ..UNCHANGED })
}

/// The design page to draw on for `page`: its own, a copy of a shared one, or a new one.
fn target_page(doc: &mut Document, page: u32, host: Option<u32>) -> Result<u32, Problem> {
    match host {
        Some(host) if host == page => Ok(host),
        Some(host) if others_name(doc, host, page) => {
            let copy = duplicate_page(doc, host)?.id;
            // A copy of a design page is named as a new one is, not after the page it was copied from.
            if let Some(name) = background_name(doc) {
                doc.rename_page(copy, &name).map_err(|e| Problem::failed(e.to_string()))?;
            }
            set_background(doc, page, Some(copy))?;
            Ok(copy)
        }
        Some(host) => Ok(host),
        None => {
            let under = doc.page(page).and_then(|p| p.back_page);
            let made = add_background_page(doc, None)?;
            follow_size(doc, made, page)?;
            set_background(doc, made, under)?;
            set_background(doc, page, Some(made))?;
            Ok(made)
        }
    }
}

/// Where a shape stands in the order of a design page: the ground, the background, the border and its title, then a person's own.
fn rank(layer: Option<Layer<'_>>) -> u8 {
    match layer {
        Some(Layer::Ground(..)) => 0,
        Some(Layer::Background(_)) => 1,
        Some(Layer::Border(_)) => 2,
        Some(Layer::Title(_)) => 3,
        None => 4,
    }
}

/// Draws the designs `want` on the design page `target`, where the family `changed` is the one that changes. `page` is the page the design is for, whose number a border's
/// footer shows. The design is one page-sized group of its pieces; a background's ground is its first member, and the paper under a border alone stands by itself under it.
fn redraw(doc: &mut Document, target: u32, page_for: u32, changed: Family, want: &Layers, above: u32) -> Result<Applied, Problem> {
    let page = doc.page(target).ok_or_else(|| Problem::failed("the design page went away"))?;
    let under = page.back_page.is_some();
    // The paper under a border with no background design: left out over a person's background. A background design's ground is its own.
    let paper: Option<String> = match (&want.background, &want.border) {
        (None, Some(id)) if !under => Some(format!("ground:border:{id}")),
        _ => None,
    };
    let keeps_paper = paper.as_ref().is_some_and(|mark| page.shapes.iter().any(|s| mark_of(s) == Some(mark.as_str())));
    // Holds by the group: a change of the border leaves the background's group, and its ground with a person's colour, as they are; a background chosen,
    // the same one included, takes its group away and draws its ground again.
    let words = if changed == Family::Border { title_words(doc, target) } else { None };

    let gone = design_shapes(doc, target, |layer| match layer {
        Layer::Ground(Family::Border, _) => !keeps_paper,
        // A ground of the background that stands by itself (a drawing made before a change) goes with its background.
        Layer::Ground(Family::Background, _) | Layer::Background(_) => changed == Family::Background,
        Layer::Border(_) | Layer::Title(_) => changed == Family::Border,
    });
    if !gone.is_empty() {
        delete_shapes(doc, target, &gone)?;
    }

    let number = gallery::page_number(doc, page_for);
    let setup = read_setup(doc, target)?;
    let size = (setup.drawing_width, setup.drawing_height);
    let k = setup.units_per_inch;
    let (highest, count) = page_stats(doc, target).ok_or_else(|| Problem::failed("the design page went away"))?;
    let mut next = highest.max(above);
    let mut take = || -> Result<u32, Problem> {
        next = next.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the design page"))?;
        Ok(next)
    };
    let mut made: Vec<Shape> = Vec::new();
    let mut members_made = 0_usize;
    if let Some(mark) = paper.as_ref().filter(|_| !keeps_paper) {
        made.push(piece_shape(take()?, &Ground::Paper.piece(), mark, size, k));
    }
    if let Some(id) = want.of(changed)
        && let Some(chosen) = design(changed, id)
    {
        let mark = format!("{}:{}", changed.word(), chosen.id);
        let group = take()?;
        let mut members: Vec<Shape> = Vec::new();
        // A background's ground, unless it is plain paper over a person's background.
        if changed == Family::Background && !(under && chosen.ground.is_plain_paper()) {
            members.push(piece_shape(take()?, &chosen.ground.piece(), &format!("ground:background:{}", chosen.id), size, k));
        }
        for piece in (chosen.draw)() {
            members.push(piece_shape(take()?, &piece, &mark, size, k));
        }
        if let Some(place) = chosen.title {
            for which in [gallery::Footer::PageNumber, gallery::Footer::Date] {
                members.push(gallery::footer_shape(take()?, group, which, chosen, number, size, k));
            }
            // The title is the last member: typing on the border goes to it.
            let words = words.unwrap_or_else(|| TitleWords { parts: vec![TextPart::Chars(Arc::from(DEFAULT_TITLE))], fields: None });
            members.push(title_shape(take()?, &place(), &words, &format!("title:{}", chosen.id), size, k));
        }
        members_made = members.len();
        members.iter_mut().for_each(hold_sketch_off);
        made.push(gallery::design_group(group, changed, &mark, members, size));
    }
    made.iter_mut().for_each(hold_sketch_off);
    if count.saturating_add(made.len()).saturating_add(members_made) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let highest = next;
    // The place of each shape in the order: a shape the page holds as the design layer it is (a design by the reference's name too), a new one by its mark.
    let ranks: HashMap<u32, u8> = doc
        .page(target)
        .map(|p| p.shapes.iter().map(|s| (s.id, rank(layer_in(doc, s)))).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .chain(made.iter().map(|s| (s.id, rank(layer_of(s)))))
        .collect();
    let page = page_mut(doc, target).ok_or_else(|| Problem::failed("the design page went away"))?;
    // The page's own writer moves what a file keeps among the shapes with the shapes it followed.
    page.edit_shapes(|list| {
        let mut shapes: Vec<Arc<Shape>> = list.iter().cloned().collect();
        shapes.extend(made.into_iter().map(Arc::new));
        // A stable sort keeps the order within each layer, and a person's own shapes in theirs.
        shapes.shared_sort_by_key(|s| ranks.get(&s.id).copied().unwrap_or(4));
        *list = diacraft_doc::ShapeList::from_vec(shapes);
    });
    Ok(Applied { changed: true, drawn_on: Some(target), highest })
}

/// Gives `page` the design `id` of a family, or takes the family's design off when `id` is `None`. `above` is the session's high-water mark of shape ids for the pages concerned.
pub fn set_design(doc: &mut Document, page: u32, family: Family, id: Option<&str>, above: u32) -> Result<Applied, Problem> {
    require_page(doc, page)?;
    if let Some(id) = id
        && design(family, id).is_none()
    {
        return Err(Problem::bad(format!("there is no {} design `{}` (see page.designs)", family.word(), crate::error::shown(id))));
    }
    let host = host_of(doc, page);
    let have = host.map_or_else(Layers::default, |h| layers_of(doc, h));
    if id.is_none() && have.of(family).is_none() {
        return Ok(UNCHANGED);
    }
    let want = have.with(family, id);
    if want.is_empty() {
        let Some(host) = host else { return Ok(UNCHANGED) };
        return clear(doc, page, host);
    }
    let target = target_page(doc, page, host)?;
    redraw(doc, target, page, family, &want, above)
}

/// The ground of a page's background design, as Background Color paints it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroundOf {
    /// The design page the ground is drawn on: the page itself when it is one, else the one it names.
    pub host: u32,
    /// The `ID` of the ground shape.
    pub shape: u32,
    /// The design's own first ink: what Use Default gives back.
    pub ink: Ink,
    /// The colour the ground's fill shows now (its first ink) as `#rrggbb`, when its cell holds a colour.
    pub colour: Option<String>,
}

/// The shape of `shapes` marked `mark`: one at the top of the page (a ground drawn before a change), else a member of a design's group, where a background's
/// ground is.
fn marked<'a>(shapes: &'a diacraft_doc::ShapeList, mark: &str) -> Option<&'a Shape> {
    let is = |s: &Shape| mark_of(s) == Some(mark);
    shapes.iter().map(Arc::as_ref).find(|s| is(s)).or_else(|| {
        shapes.iter().filter(|s| s.kind == diacraft_doc::ShapeType::Group).find_map(|group| group.children.iter().map(Arc::as_ref).find(|s| is(s)))
    })
}

/// The ground Background Color paints on `page`: the ground shape of the background design the page shows. Refused in words when the page shows no background design, and when
/// the design has no ground (a design over a background page of the drawing's own leaves its plain paper out; a person may have deleted it).
pub fn ground_of(doc: &Document, page: u32) -> Result<GroundOf, Problem> {
    require_page(doc, page)?;
    let host = host_of(doc, page);
    let shown = host.and_then(|h| layers_of(doc, h).background.map(|id| (h, id)));
    let Some((host, id)) = shown else {
        return Err(Problem::failed(format!(
            "page {page} shows no background design: choose one in Design, Backgrounds (page.design_background) before giving it a background colour"
        )));
    };
    let chosen = design(Family::Background, &id)
        .ok_or_else(|| Problem::failed(format!("the background design `{}` of page {page} is not one of DiaCraft's", crate::error::shown(&id))))?;
    let mark = format!("ground:background:{id}");
    let ground = doc.page(host).and_then(|p| marked(&p.shapes, &mark)).ok_or_else(|| {
        Problem::failed(format!(
            "the background design of page {page} has no ground to colour: a design over a background page of the drawing's own leaves its paper out, so as not to hide that page"
        ))
    })?;
    let colour = ground
        .sheet
        .cell("FillForegnd")
        .and_then(|cell| cell.value.as_ref())
        .and_then(|value| crate::formatting::Rgb::parse(value.text()))
        .map(crate::formatting::Rgb::hex);
    Ok(GroundOf { host, shape: ground.id, ink: chosen.ground.first_ink(), colour })
}

/// Gives the ground of the page's background design the colour `paint`: a colour, a colour of the theme, or `default` for the design's own first ink. A design page that another
/// page names is copied first when the change is for one page; on the design page's own tab it changes for all. → whether anything changed: the colour the ground has already
/// makes no copy and no change.
pub fn set_ground_colour(doc: &mut Document, page: u32, paint: crate::formatting::Paint) -> Result<bool, Problem> {
    use crate::formatting::{Paint, Rgb};
    let ground = ground_of(doc, page)?;
    let paint = match paint {
        Paint::Default => {
            let (r, g, b) = ground.ink.rgb();
            Paint::Colour(Rgb(r, g, b))
        }
        Paint::None => {
            return Err(Problem::bad("a background colour cannot be none: choose No Background in the Backgrounds gallery to take the design off"));
        }
        other => other,
    };
    // Tried on a copy of the drawing, which shares everything but what is written: a colour the ground has makes no copy of a shared design page.
    let mut tried = doc.clone();
    if !crate::formatting::paint_first_ink(&mut tried, ground.host, ground.shape, paint)? {
        return Ok(false);
    }
    let target = target_page(doc, page, Some(ground.host))?;
    if target == ground.host {
        *doc = tried;
        return Ok(true);
    }
    // A copy of a design page keeps the ids of its shapes, so the ground is the same id there.
    crate::formatting::paint_first_ink(doc, target, ground.shape, paint)?;
    Ok(true)
}

/// The design page of `page` and its title shape.
pub fn title_target(doc: &Document, page: u32) -> Option<(u32, u32)> {
    let host = host_of(doc, page)?;
    title_id(doc, host).map(|id| (host, id))
}

/// Sets the title words of the border design of `page`, copying a design page other pages share before it changes for this one. → whether anything changed.
pub fn set_title(doc: &mut Document, page: u32, text: &str) -> Result<bool, Problem> {
    require_page(doc, page)?;
    let (host, id) = title_target(doc, page)
        .ok_or_else(|| Problem::failed(format!("page {page} has no border design to give a title: apply one with page.design_border")))?;
    // The words the title holds already make no copy and no change: tried on a copy of the drawing, which shares everything but what is written.
    let mut tried = doc.clone();
    if !set_text(&mut tried, host, id, text)? {
        return Ok(false);
    }
    // A copy of a design page keeps the ids of its shapes, so the title is the same id there.
    let host = target_page(doc, page, Some(host))?;
    set_text(doc, host, id, text)
}

/// A new drawing whose first page, [`SAMPLE_WIDTH`] by 3 inches, shows the design `id` of `family`: what a gallery tile is drawn from. A title is left empty.
pub fn sample(family: Family, id: &str) -> Result<Document, Problem> {
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().map(|p| p.id).ok_or_else(|| Problem::failed("a new drawing has no page"))?;
    super::set_size(&mut doc, page, super::SizeChoice::Custom { width: SAMPLE_WIDTH, height: SAMPLE_WIDTH * 0.75 })?;
    set_design(&mut doc, page, family, Some(id), 0)?;
    if family == Family::Border {
        set_title(&mut doc, page, "")?;
        hide_footer_words(&mut doc, page);
    }
    Ok(doc)
}

/// Leaves the words of the footer of the border of `page` out of a picture (a tile shows no words): its members' `HideText` 1.
fn hide_footer_words(doc: &mut Document, page: u32) {
    let Some(host) = host_of(doc, page) else { return };
    let mut places: Vec<[u32; 2]> = Vec::new();
    if let Some(found) = doc.page(host) {
        for (at, shape) in found.shapes.iter().enumerate() {
            if !matches!(layer_of(shape), Some(Layer::Border(_))) {
                continue;
            }
            for (inner, member) in shape.children.iter().enumerate() {
                if mark_of(member).is_some_and(|m| m.starts_with("footer:"))
                    && let (Ok(at), Ok(inner)) = (u32::try_from(at), u32::try_from(inner))
                {
                    places.push([at, inner]);
                }
            }
        }
    }
    for path in places {
        if let Some(member) = super::shape_mut(doc, host, &path) {
            let cell = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")).with_unit("BOOL");
            // `HideText` is a cell every shape may hold: the model refuses no write of it.
            let _ = Arc::make_mut(&mut member.sheet).set_cell(&diacraft_doc::CellAddr::direct("HideText"), cell);
        }
    }
}

/// For each design page, the pages, background pages among them, that name it, directly or through other backgrounds.
fn users(doc: &Document) -> HashMap<u32, Vec<u32>> {
    // Only a page some page names can be used, so only those are looked into.
    let named: HashSet<u32> = doc.pages.iter().filter_map(|p| p.back_page).collect();
    let design_pages: HashSet<u32> = doc.pages.iter().filter(|p| named.contains(&p.id) && is_design_page(doc, p)).map(|p| p.id).collect();
    let mut found: HashMap<u32, Vec<u32>> = HashMap::new();
    if design_pages.is_empty() {
        return found;
    }
    let backs: HashMap<u32, Option<u32>> = doc.pages.iter().map(|p| (p.id, p.back_page)).collect();
    for page in doc.pages.iter() {
        let mut seen = HashSet::from([page.id]);
        let mut at = page.back_page;
        while let Some(back) = at {
            if !seen.insert(back) {
                break;
            }
            if design_pages.contains(&back) {
                found.entry(back).or_default().push(page.id);
            }
            at = backs.get(&back).copied().flatten();
        }
    }
    found
}

/// The page of `pages` that is largest on paper (the first of the largest).
fn largest(doc: &Document, pages: &[u32]) -> Option<u32> {
    let mut best: Option<(u32, f64)> = None;
    for id in pages {
        let Ok(setup) = read_setup(doc, *id) else { continue };
        let area = setup.width * setup.height;
        if area.is_finite() && best.is_none_or(|(_, most)| area > most) {
            best = Some((*id, area));
        }
    }
    best.map(|(id, _)| id)
}

/// Whether an edit may have changed the size of a page or which pages name which: a page added, taken away or moved, a background changed, or a page sheet written. An edit of shapes alone
/// writes no page sheet (a page grown by Auto Size does), and each list of pages shares its sheets with the drawing the edit found.
fn pages_may_differ(after: &Document, before: &Document) -> bool {
    after.pages.len() != before.pages.len()
        || after
            .pages
            .iter()
            .zip(before.pages.iter())
            .any(|(a, b)| a.id != b.id || a.back_page != b.back_page || a.background != b.background || !Arc::ptr_eq(&a.sheet, &b.sheet))
}

/// After an edit, gives each design page the size and scale of the largest page that uses it, when the edit changed what that is. `before` is the drawing as the edit
/// found it.
pub(crate) fn follow_pages(after: &mut Document, before: &Document) -> Result<(), Problem> {
    if !pages_may_differ(after, before) {
        return Ok(());
    }
    let using = users(after);
    if using.is_empty() {
        return Ok(());
    }
    let was = users(before);
    let mut ids: Vec<u32> = using.keys().copied().collect();
    // A design page that names another is sized before it: what follows it reads its new size. Every page that uses the one above uses the one under too, so the page above has the fewer.
    ids.sort_unstable_by_key(|id| (using.get(id).map_or(0, Vec::len), *id));
    for id in ids {
        let Some(from) = using.get(&id).and_then(|pages| largest(after, pages)) else { continue };
        let (want, now) = (size_cells(after, from), size_cells(after, id));
        if want.is_none() || want == now {
            continue;
        }
        // An edit that touched neither the page followed nor this page leaves a size a file gave it.
        let want_before = was.get(&id).and_then(|pages| largest(before, pages)).and_then(|from| size_cells(before, from));
        if want == want_before && now == size_cells(before, id) {
            continue;
        }
        follow_size(after, id, from)?;
    }
    Ok(())
}
