//! The pictures of a copy: the PNG, SVG, PDF and EMF a window offers other
//! programs beside the shapes (the EMF, CLIP.EMF).
//!
//! Our rule. **A picture is of the copy as it was taken.** A copy keeps, beside its shapes, a view of its drawing that shares what the drawing
//! holds: for shapes named, a page of those shapes alone, with the page's sheet (its scale and layers), the drawing's masters, styles, themes, colours and
//! faces; for a copy of a whole page, the page and the backgrounds behind it. No shape the copy does not hold is on it, so none can show, however it lies between
//! or over the others. A picture asked for later, after the drawing changed, is of the view, and the same copy gives the same picture. A member of a group
//! copied alone is carried out of its groups on the view, as a paste carries it. A copy read from another drawing (a paste's) has no picture.
//!
//! **Size.** A picture of shapes is the box of what they draw (strokes, line ends, shadows, text and pictures included, cut to what clips them) and a pixel of
//! margin on each side, in whole pixels at 96 to the inch, transparent around them. A picture of a page is the page on white paper, as `file.export` writes it.
//! The PNG, SVG, PDF and EMF of one copy are of the same box: the EMF's frame is the PNG's pixels at 96 to the inch.
//!
//! **Bounds.** A bitmap is refused past 16,384 pixels a side or 16,000,000 pixels, before it is made; a PDF or an EMF past 200 inches
//! (an EMF also past the caps, in their words); a picture of shapes farther than
//! 40,000 inches from the page's corner; any picture past the bytes its budget names (a bitmap's pixels only where they are given as they are,
//! [`ClipboardPicture::raster`], not where a PNG or a TIFF is made from them), and a drawing the renderer cannot finish within its time and counts
//! (the format is refused, never given in part). The pictures of one write of the clipboard take at most [`PICTURE_TIME`] in all, so that a copy, and a cut
//! that waits for it, are not held for long.

use std::collections::HashSet;
use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use diacraft_color::Rgba;
use diacraft_doc::{Comments, Connect, Document, Owner, Page, ShapeList, ShapeRef, SharedVec};
use diacraft_fonts::FontDb;
use diacraft_render::export::{ExportError, Exported, PageLayout, TextMode, encode_png, export_limits, unpremultiply};
use diacraft_render::{Limits, Parallel, Renderer, SkipKind, Skipped, View, default_threads, page_paper_size};
use kurbo::Affine;
// std's `Instant` panics in the browser, where the web build makes these pictures for its clipboard; elsewhere it is std's.
use web_time::Instant;

use super::{Clipboard, Entry, carry_out};
use crate::draw::Problem;
use crate::draw::arrange::Rect;
use crate::draw::lift::{Affine as LiftBy, Lift};
use crate::draw::read::units_per_inch;

mod extent;

/// The pixels to the inch of every picture of a copy.
pub const PICTURE_PPI: f64 = 96.0;
/// The most pixels along a side of a bitmap of a copy (the renderer's own limit).
pub const MAX_PICTURE_SIDE: u32 = 16_384;
/// The most pixels of a bitmap of a copy: 64,000,000 bytes of RGBA, so that a Windows bitmap of it fits the 64 MiB a format of the clipboard may hold.
pub const MAX_PICTURE_PIXELS: u64 = 16_000_000;
/// The longest the pictures of one write of the clipboard take to make, all of them together: below the three seconds a window waits for a copy before it
/// says that a cut cannot go with it.
pub const PICTURE_TIME: Duration = Duration::from_secs(2);
/// The longest side of a PDF's page, in inches: 14,400 units of 1/72 inch.
const MAX_PDF_INCHES: f64 = 200.0;
/// The farthest from the page's lower-left corner that a picture of shapes reaches, in inches.
const MAX_REACH_INCHES: f64 = 40_000.0;

/// What a picture is given to be made in: the time it should be done by, and the most bytes it may be.
#[derive(Clone, Copy, Debug)]
pub struct PictureBudget {
    pub deadline: Instant,
    pub max_bytes: usize,
}

/// Why a picture was not made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PictureError {
    /// The shapes draw nothing.
    Nothing,
    /// The picture is past a bound on its size.
    TooLarge(String),
    /// The picture was not finished in its time.
    TooSlow(String),
    /// Drawing or writing it failed.
    Failed(String),
}

impl fmt::Display for PictureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PictureError::Nothing => write!(f, "the shapes draw nothing"),
            PictureError::TooLarge(why) => write!(f, "the picture is too large: {why}"),
            PictureError::TooSlow(why) => write!(f, "the picture took too long to draw: {why}"),
            PictureError::Failed(why) => write!(f, "the picture could not be made: {why}"),
        }
    }
}

impl std::error::Error for PictureError {}

/// A bitmap in straight (not premultiplied) RGBA8, row by row from the top.
#[derive(Clone, Debug)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// What a picture is of.
#[derive(Debug)]
enum Scope {
    /// A whole page, with the backgrounds behind it.
    Page,
    /// The shapes copied, alone: the members carried out of their groups (their place among the view's shapes, and the map), the ends a cut or paste of them
    /// keeps glued, and the box that holds them, in drawing units.
    Shapes { lifts: Vec<(u32, LiftBy)>, glued: HashSet<(u32, bool)>, bounds: Rect },
}

/// What a copy keeps for its pictures: taken when the copy is made, shared with the drawing, and never changed.
#[derive(Debug)]
pub(super) struct Taken {
    /// The page, and the backgrounds behind it for a whole page, in a drawing that holds what their shapes use.
    view: Document,
    page: u32,
    scope: Scope,
}

/// `doc` with the pages `pages` and none of what a picture does not read.
fn view_of(doc: &Document, pages: Vec<Arc<Page>>) -> Document {
    let mut view = doc.clone();
    view.pages = SharedVec::new();
    for page in pages {
        view.pages.push(page);
    }
    view.comments = Comments::new();
    view.parts = SharedVec::new();
    view
}

impl Taken {
    /// The view of a copy of the shapes `entries` of page `page`, with the rows `connects` between them.
    pub(super) fn of_shapes(doc: &Document, page: u32, entries: &[Entry], connects: &[Connect], bounds: Rect) -> Option<Taken> {
        let held = doc.page(page)?;
        let copied: HashSet<u32> = entries.iter().map(|e| e.shape.id).collect();
        // A page made for the pictures alone: the shapes copied, the page's sheet, and the rows between two of them.
        let alone = Page {
            sheet: Arc::clone(&held.sheet),
            shapes: ShapeList::from_vec(entries.iter().map(|e| Arc::clone(&e.shape)).collect()),
            connects: connects.iter().filter(|c| copied.contains(&c.to_sheet)).cloned().collect(),
            ..Page::new(held.id, "Clipboard")
        };
        let lifts = entries.iter().enumerate().filter_map(|(k, e)| Some((u32::try_from(k).ok()?, e.lifted_by?))).collect();
        // As a paste keeps them: the ends glued to a shape that is copied too.
        let glued = alone.connects.iter().filter_map(|c| Some((c.from_sheet, super::end_of(c.from_cell.as_deref())?))).collect();
        Some(Taken { view: view_of(doc, vec![Arc::new(alone)]), page, scope: Scope::Shapes { lifts, glued, bounds } })
    }

    /// The view of a copy of the whole page `page`.
    pub(super) fn of_page(doc: &Document, page: u32) -> Option<Taken> {
        let held = doc.pages.iter().find(|p| p.id == page)?;
        let mut pages = vec![Arc::clone(held)];
        pages.extend(doc.background_chain(page).into_iter().cloned());
        Some(Taken { view: view_of(doc, pages), page, scope: Scope::Page })
    }
}

/// A part of the paper a picture covers: whole pixels for shapes, the page for a page.
#[derive(Clone, Copy, Debug)]
struct Area {
    left: f64,
    bottom: f64,
    right: f64,
    top: f64,
}

impl Area {
    /// The layout of the area at `units` to the inch.
    fn layout(&self, units: f64) -> PageLayout {
        let to_px = Affine::new([units, 0.0, 0.0, -units, -self.left * units, self.top * units]);
        PageLayout { to_px, width: (self.right - self.left) * units, height: (self.top - self.bottom) * units }
    }

    /// The size in whole pixels of a bitmap of the area.
    fn pixels(&self) -> (f64, f64) {
        (((self.right - self.left) * PICTURE_PPI - 1.0e-6).ceil().max(1.0), ((self.top - self.bottom) * PICTURE_PPI - 1.0e-6).ceil().max(1.0))
    }
}

/// What has been made of a copy's pictures, kept for the formats that share it.
#[derive(Default)]
struct Made {
    /// The view with the members carried out of their groups.
    view: Option<Arc<Document>>,
    area: Option<Area>,
    raster: Option<Arc<Raster>>,
    png: Option<Arc<[u8]>>,
    /// For each write whose pictures are being made, its deadline and when its pictures have to be done ([`until`]): the clones of a copy share this,
    /// and a format of one write does not give another its time again.
    bursts: Vec<(Instant, Instant)>,
    /// The faces the pictures are drawn in, found before the first of them is timed.
    fonts: Option<Arc<FontDb>>,
}

struct Shared {
    taken: Arc<Taken>,
    made: Mutex<Made>,
    /// The dots to the inch of the display the EMF is made for: set by the window, 96 when it is not.
    logical_dpi: AtomicU32,
}

/// The pictures of a copy. Cheap to clone; the clones share what has been made.
#[derive(Clone)]
pub struct ClipboardPicture(Arc<Shared>);

impl fmt::Debug for ClipboardPicture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClipboardPicture").field("page", &self.0.taken.page).finish_non_exhaustive()
    }
}

/// A bitmap of `width` by `height` pixels is within the bounds of one, or why not.
fn within_bitmap(width: f64, height: f64) -> Result<(), PictureError> {
    let side = f64::from(MAX_PICTURE_SIDE);
    if !(width.is_finite() && height.is_finite()) || width > side || height > side || width * height > MAX_PICTURE_PIXELS as f64 {
        return Err(PictureError::TooLarge(format!(
            "a bitmap of {width:.0} by {height:.0} pixels is past {MAX_PICTURE_SIDE} on a side or {MAX_PICTURE_PIXELS} pixels"
        )));
    }
    Ok(())
}

/// Why a drawing that left something out is no picture: a part of one is never given.
fn complete(skipped: &[Skipped]) -> Result<(), PictureError> {
    for skip in skipped {
        let what = format!("{} ({})", skip.count, skip.first);
        match skip.kind {
            SkipKind::FrameBudget | SkipKind::TextBudget | SkipKind::Cancelled => {
                return Err(PictureError::TooSlow(format!("not all of it was drawn in time: {what}")));
            }
            SkipKind::ShapeLimit
            | SkipKind::RowLimit
            | SkipKind::WorkLimit
            | SkipKind::TextCharBudget
            | SkipKind::OutOfRange
            | SkipKind::ViewRefused => {
                return Err(PictureError::TooLarge(format!("the drawing is past what is drawn: {what}")));
            }
            SkipKind::Recovered | SkipKind::ShapeFailed | SkipKind::NoSuchPage => {
                return Err(PictureError::Failed(format!("drawing it failed: {what}")));
            }
            _ => {}
        }
    }
    Ok(())
}

fn from_export(why: ExportError) -> PictureError {
    match why {
        ExportError::TooLarge(what) => PictureError::TooLarge(what),
        other => PictureError::Failed(other.to_string()),
    }
}

/// `bytes` within the budget's bytes.
fn within_bytes<T: AsRef<[u8]>>(bytes: T, budget: &PictureBudget) -> Result<T, PictureError> {
    let len = bytes.as_ref().len();
    if len > budget.max_bytes {
        return Err(PictureError::TooLarge(format!("{len} bytes are past the {} the clipboard takes", budget.max_bytes)));
    }
    Ok(bytes)
}

/// The most writes of one copy whose times are kept ([`until`]): while so many have not reached their deadlines, another is refused.
const MAX_BURSTS: usize = 8;

/// When the pictures being made for `budget` have to be done: [`PICTURE_TIME`] after the first of its deadline, or the deadline.
fn until(made: &mut Made, budget: &PictureBudget) -> Result<Instant, PictureError> {
    until_at(made, budget, Instant::now())
}

/// [`until`] at the time `now`.
fn until_at(made: &mut Made, budget: &PictureBudget, now: Instant) -> Result<Instant, PictureError> {
    let late = || PictureError::TooSlow("no time was left to draw it".to_owned());
    let held = made.bursts.iter().find(|(deadline, _)| *deadline == budget.deadline).map(|(_, until)| *until);
    let until = match held {
        Some(until) => until,
        None => {
            // A write whose deadline has passed is refused here, before it can take a place.
            if budget.deadline <= now {
                return Err(late());
            }
            // A kept write past its deadline is refused with or without what is kept of it: its place is free. No other place is given up, since a write
            // that was forgotten would be given its time again.
            made.bursts.retain(|(deadline, _)| *deadline > now);
            if made.bursts.len() >= MAX_BURSTS {
                return Err(PictureError::Failed(format!("{MAX_BURSTS} other writes of the copy have not reached their deadlines")));
            }
            let until = now.checked_add(PICTURE_TIME).map_or(budget.deadline, |end| end.min(budget.deadline));
            made.bursts.push((budget.deadline, until));
            until
        }
    };
    if now >= until { Err(late()) } else { Ok(until) }
}

/// A renderer that draws in `fonts` on `paper` and stops at `until`.
fn renderer(fonts: Arc<FontDb>, paper: Option<Rgba>, until: Instant) -> (Renderer, Limits) {
    let mut renderer = Renderer::with_shared_fonts(fonts);
    let left = until.saturating_duration_since(Instant::now());
    let limits = Limits { frame_time: Some(left), text_time: Some(left), label_time: Some(left), ..export_limits() };
    renderer.set_limits(limits);
    renderer.set_paper(paper);
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    (renderer, limits)
}

impl Shared {
    /// What has been made, with the faces found: the machine's, as the window and `file.export` draw in them, which the scan may still be finding.
    fn made(&self) -> MutexGuard<'_, Made> {
        // A panic while a picture was made leaves what was made before it, which stands.
        let mut made = self.made.lock().unwrap_or_else(PoisonError::into_inner);
        made.fonts.get_or_insert_with(crate::measure::renderer_fonts);
        made
    }

    fn renderer(&self, made: &mut Made, paper: Option<Rgba>, until: Instant) -> (Renderer, Limits) {
        let fonts = Arc::clone(made.fonts.get_or_insert_with(crate::measure::renderer_fonts));
        renderer(fonts, paper, until)
    }

    /// The view with the members of groups carried out of them.
    fn view(&self, made: &mut Made) -> Result<Arc<Document>, PictureError> {
        if let Some(view) = &made.view {
            return Ok(Arc::clone(view));
        }
        let mut view = self.taken.view.clone();
        if let Scope::Shapes { lifts, glued, .. } = &self.taken.scope
            && !lifts.is_empty()
        {
            let page = self.taken.page;
            let items: Vec<Lift> = lifts
                .iter()
                .map(|(place, by)| {
                    let at = ShapeRef { owner: Owner::Page(page), path: vec![*place] };
                    Lift { id: view.shape(&at).map_or(0, |s| s.id), at, by: *by }
                })
                .collect();
            carry_out(&mut view, page, &items, &vec![true; items.len()], glued).map_err(|why: Problem| PictureError::Failed(why.message))?;
        }
        let view = Arc::new(view);
        made.view = Some(Arc::clone(&view));
        Ok(view)
    }

    /// The part of the paper the pictures cover.
    fn area(&self, made: &mut Made, until: Instant) -> Result<Area, PictureError> {
        if let Some(area) = made.area {
            return Ok(area);
        }
        let view = self.view(made)?;
        let page = self.taken.page;
        let area = match &self.taken.scope {
            Scope::Page => {
                let (width, height) = page_paper_size(&view, page).ok_or_else(|| PictureError::Failed("the page has no size".to_owned()))?;
                Area { left: 0.0, bottom: 0.0, right: width, top: height }
            }
            Scope::Shapes { bounds, .. } => {
                reach(bounds, units_per_inch(&view, page))?;
                let (mut renderer, _) = self.renderer(made, None, until);
                let mut ink = extent::Extent::new();
                complete(&renderer.draw_onto(&view, page, &mut ink))?;
                let [x0, y0, x1, y1] = ink.whole_pixels().ok_or(PictureError::Nothing)?;
                let area = Area { left: x0 / PICTURE_PPI, bottom: -y1 / PICTURE_PPI, right: x1 / PICTURE_PPI, top: -y0 / PICTURE_PPI };
                if [area.left, area.bottom, area.right, area.top].iter().any(|c| c.abs() > MAX_REACH_INCHES) {
                    return Err(PictureError::TooLarge("the shapes draw far past the page".to_owned()));
                }
                area
            }
        };
        made.area = Some(area);
        Ok(area)
    }

    fn paper(&self) -> Option<Rgba> {
        matches!(self.taken.scope, Scope::Page).then_some(Rgba::WHITE)
    }

    /// The name of the page, for a picture of the whole of it.
    fn title(&self, view: &Document) -> Option<String> {
        view.page(self.taken.page).map(|p| p.name.to_string())
    }

    fn raster(&self, made: &mut Made, budget: &PictureBudget) -> Result<Arc<Raster>, PictureError> {
        if let Some(raster) = &made.raster {
            return Ok(Arc::clone(raster));
        }
        self.estimate()?;
        let until = until(made, budget)?;
        let area = self.area(made, until)?;
        let (width, height) = area.pixels();
        within_bitmap(width, height)?;
        let view = self.view(made)?;
        let layout = area.layout(PICTURE_PPI);
        let view_px = View { to_px: layout.to_px, width: width as u32, height: height as u32 };
        let (mut renderer, _) = self.renderer(made, self.paper(), until);
        // The picture of a whole page is the PNG `file.export` writes of it: thin outlines at the drawing's own coordinates, not snapped to pixels.
        if matches!(self.taken.scope, Scope::Page) {
            renderer.set_snap_strokes(false);
        }
        let rendered = renderer.render(&view, self.taken.page, &view_px);
        complete(&rendered.skipped)?;
        let rgba = unpremultiply(&rendered.rgba_premul);
        let raster = Arc::new(Raster { width: rendered.width, height: rendered.height, rgba });
        made.raster = Some(Arc::clone(&raster));
        Ok(raster)
    }

    /// Whether a bitmap can be made at all, as the copy's own boxes say, before anything is drawn.
    fn estimate(&self) -> Result<(), PictureError> {
        match &self.taken.scope {
            Scope::Page => {
                let (width, height) =
                    page_paper_size(&self.taken.view, self.taken.page).ok_or_else(|| PictureError::Failed("the page has no size".to_owned()))?;
                within_bitmap((width * PICTURE_PPI).ceil(), (height * PICTURE_PPI).ceil())
            }
            Scope::Shapes { bounds, .. } => {
                let k = units_per_inch(&self.taken.view, self.taken.page);
                reach(bounds, k)?;
                within_bitmap(((bounds.x1 - bounds.x0) / k * PICTURE_PPI).floor(), ((bounds.y1 - bounds.y0) / k * PICTURE_PPI).floor())
            }
        }
    }
}

/// The box `bounds`, in drawing units of which `k` make an inch, is within what a picture reaches.
fn reach(bounds: &Rect, k: f64) -> Result<(), PictureError> {
    let far = [bounds.x0, bounds.y0, bounds.x1, bounds.y1].iter().any(|c| !(c / k).is_finite() || (c / k).abs() > MAX_REACH_INCHES);
    if far { Err(PictureError::TooLarge(format!("the shapes lie more than {MAX_REACH_INCHES:.0} inches from the page's corner"))) } else { Ok(()) }
}

impl ClipboardPicture {
    pub(super) fn of(clipboard: &Clipboard) -> Option<ClipboardPicture> {
        let taken = Arc::clone(clipboard.contents.taken.as_ref()?);
        Some(ClipboardPicture::from_taken(taken))
    }

    fn from_taken(taken: Arc<Taken>) -> ClipboardPicture {
        ClipboardPicture(Arc::new(Shared { taken, made: Mutex::new(Made::default()), logical_dpi: AtomicU32::new(96) }))
    }

    /// The pictures of the whole page `page` of `doc` (Copy Page as Picture): the page on its paper with the backgrounds behind it, as a copy of the
    /// whole page makes them, for **any** page: a page with no shape, a background page, a page that is not on view. No copy is made and nothing
    /// of the drawing changes; the pictures are of the page as it is now, and a later change to the drawing does not reach them. `None` when no page has the id.
    pub fn of_page(doc: &Document, page: u32) -> Option<ClipboardPicture> {
        Taken::of_page(doc, page).map(|taken| ClipboardPicture::from_taken(Arc::new(taken)))
    }

    /// Whether the pictures are of a whole page, on its paper.
    pub fn is_whole_page(&self) -> bool {
        matches!(self.0.taken.scope, Scope::Page)
    }

    /// Whether a bitmap of the copy can be made at all, as its own boxes say, without drawing anything.
    pub fn check_raster(&self) -> Result<(), PictureError> {
        self.0.estimate()
    }

    /// The paper the pictures cover, in inches from the page's lower-left corner: (left, bottom, right, top).
    pub fn area(&self, budget: &PictureBudget) -> Result<(f64, f64, f64, f64), PictureError> {
        let mut made = self.0.made();
        let until = until(&mut made, budget)?;
        let a = self.0.area(&mut made, until)?;
        Ok((a.left, a.bottom, a.right, a.top))
    }

    /// The bitmap of the copy, at 96 pixels to the inch, refused when its pixels, 4 bytes each, are past the budget's bytes: for a format that holds them
    /// as they are.
    pub fn raster(&self, budget: &PictureBudget) -> Result<Arc<Raster>, PictureError> {
        let raster = self.bitmap(budget)?;
        within_bytes(raster.rgba.as_slice(), budget)?;
        Ok(raster)
    }

    /// The bitmap of [`ClipboardPicture::raster`] with its pixels not held to the budget's bytes: for what is encoded from it, or only measures it, and
    /// holds its own bytes to them. It is within [`MAX_PICTURE_PIXELS`] all the same.
    pub fn bitmap(&self, budget: &PictureBudget) -> Result<Arc<Raster>, PictureError> {
        let mut made = self.0.made();
        self.0.raster(&mut made, budget)
    }

    /// The PNG of the copy.
    pub fn png(&self, budget: &PictureBudget) -> Result<Arc<[u8]>, PictureError> {
        let mut made = self.0.made();
        if let Some(png) = &made.png {
            return within_bytes(Arc::clone(png), budget);
        }
        let raster = self.0.raster(&mut made, budget)?;
        // The bitmap may have been made for an earlier format or write: no encoding starts after this write's time.
        until(&mut made, budget)?;
        let png: Arc<[u8]> = encode_png(raster.width, raster.height, &raster.rgba, Some(PICTURE_PPI)).map_err(from_export)?.into();
        let png = within_bytes(png, budget)?;
        made.png = Some(Arc::clone(&png));
        Ok(png)
    }

    /// The SVG of the copy: CSS pixels, 96 to the inch.
    pub fn svg(&self, budget: &PictureBudget) -> Result<Vec<u8>, PictureError> {
        let mut made = self.0.made();
        let until = until(&mut made, budget)?;
        let area = self.0.area(&mut made, until)?;
        let view = self.0.view(&mut made)?;
        let (mut renderer, limits) = self.0.renderer(&mut made, self.0.paper(), until);
        let options = diacraft_svg::SvgOptions {
            paper: self.0.paper(),
            text: TextMode::AsText,
            title: self.0.title(&view),
            max_bytes: budget.max_bytes,
            ..diacraft_svg::SvgOptions::default()
        };
        let exported: Result<Exported, ExportError> = match self.0.taken.scope {
            Scope::Page => diacraft_svg::export_page_within(&mut renderer, &view, self.0.taken.page, &options, limits),
            Scope::Shapes { .. } => {
                let options = diacraft_svg::SvgOptions { title: None, ..options };
                diacraft_svg::export_area(&mut renderer, &view, self.0.taken.page, area.layout(PICTURE_PPI), &options, limits)
            }
        };
        let exported = exported.map_err(from_export)?;
        complete(&exported.skipped)?;
        within_bytes(exported.bytes, budget)
    }

    /// Sets the dots to the inch of the display the EMF is made for (owner ruling Q44 (b)): the window's scale times 96 on Windows.
    /// The EMF's size does not change with it.
    pub fn set_logical_dpi(&self, dpi: u32) {
        self.0.logical_dpi.store(dpi, Ordering::Relaxed);
    }

    /// The EMF of the copy (CLIP.EMF): twips on a reference device of 96 to the inch, so its frame is the PNG's size, and EMF+ Dual: EMF+
    /// records beside the GDI records, so that a reader of EMF+ keeps each line's exact caps and joins and each see-through fill. Refused in the
    /// words of past a cap of the writer; [`PictureError::Nothing`] when nothing is drawn.
    pub fn emf(&self, budget: &PictureBudget) -> Result<Vec<u8>, PictureError> {
        let mut made = self.0.made();
        let until = until(&mut made, budget)?;
        let area = self.0.area(&mut made, until)?;
        let view = self.0.view(&mut made)?;
        let (mut renderer, limits) = self.0.renderer(&mut made, self.0.paper(), until);
        let options = diacraft_emf::EmfOptions {
            paper: self.0.paper(),
            text: TextMode::AsText,
            max_bytes: budget.max_bytes.min(diacraft_emf::limits::MAX_BYTES),
            // EMF+ records beside the GDI records, always on the clipboard (owner ruling 2026-11-30, Q42 (c)).
            dual: true,
            logical_dpi: self.0.logical_dpi.load(Ordering::Relaxed),
        };
        let emf_area = diacraft_emf::EmfArea { left: area.left, bottom: area.bottom, right: area.right, top: area.top };
        let exported = diacraft_emf::export_area(&mut renderer, &view, self.0.taken.page, &emf_area, &options, limits)
            .map_err(|why| if diacraft_emf::is_nothing_drawn(&why) { PictureError::Nothing } else { from_export(why) })?;
        complete(&exported.skipped)?;
        within_bytes(exported.bytes, budget)
    }

    /// The PDF of the copy.
    pub fn pdf(&self, budget: &PictureBudget) -> Result<Vec<u8>, PictureError> {
        let mut made = self.0.made();
        let until = until(&mut made, budget)?;
        let area = self.0.area(&mut made, until)?;
        let (width, height) = (area.right - area.left, area.top - area.bottom);
        if !(width <= MAX_PDF_INCHES && height <= MAX_PDF_INCHES) {
            return Err(PictureError::TooLarge(format!("{width:.0} by {height:.0} inches are past the {MAX_PDF_INCHES:.0} of a PDF page")));
        }
        let view = self.0.view(&mut made)?;
        let (mut renderer, limits) = self.0.renderer(&mut made, self.0.paper(), until);
        let options = diacraft_pdf::PdfOptions {
            paper: self.0.paper(),
            text: TextMode::AsText,
            title: self.0.title(&view),
            ..diacraft_pdf::PdfOptions::default()
        };
        let exported: Result<Exported, ExportError> = match self.0.taken.scope {
            Scope::Page => diacraft_pdf::export_page_within(&mut renderer, &view, self.0.taken.page, &options, limits),
            Scope::Shapes { .. } => {
                let options = diacraft_pdf::PdfOptions { title: None, ..options };
                let layout = area.layout(diacraft_pdf::POINTS_PER_INCH);
                diacraft_pdf::export_area(&mut renderer, &view, self.0.taken.page, layout, &options, limits)
            }
        };
        let exported = exported.map_err(from_export)?;
        complete(&exported.skipped)?;
        within_bytes(exported.bytes, budget)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn budget(deadline: Instant) -> PictureBudget {
        PictureBudget { deadline, max_bytes: 1 }
    }

    /// `ms` milliseconds after `start`. The tests of the times give [`until_at`] its clock, so that a busy host changes none of their answers.
    fn after(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn the_pictures_of_one_write_share_its_time_and_the_next_write_has_its_own() {
        let mut made = Made::default();
        let start = Instant::now();
        let write = after(start, 60_000);
        let first = until_at(&mut made, &budget(write), start).unwrap();
        assert_eq!(first, start + PICTURE_TIME);
        assert_eq!(until_at(&mut made, &budget(write), after(start, 1_500)).unwrap(), first, "the next format of the write shares it");
        let later = after(start, 1_800);
        assert_eq!(until_at(&mut made, &budget(after(write, 1_000)), later).unwrap(), later + PICTURE_TIME, "another write starts its own time");
        // A write that has less than the pictures' time keeps its own end.
        let short = after(later, 50);
        assert_eq!(until_at(&mut made, &budget(short), later).unwrap(), short);
        // The time of a write that has run out is not given again.
        assert!(matches!(until_at(&mut made, &budget(write), first), Err(PictureError::TooSlow(_))));
        assert!(matches!(until_at(&mut made, &budget(start), later), Err(PictureError::TooSlow(_))), "its deadline has passed");
    }

    #[test]
    fn another_writes_format_between_two_formats_of_one_write_does_not_give_the_first_its_time_again() {
        let mut made = Made::default();
        let start = Instant::now();
        let first_write = after(start, 60_000);
        let other_write = after(first_write, 1_000);
        let first = until_at(&mut made, &budget(first_write), start).unwrap();
        until_at(&mut made, &budget(other_write), after(start, 100)).unwrap();
        assert_eq!(until_at(&mut made, &budget(first_write), after(start, 200)).unwrap(), first, "the first write keeps the time it started with");
    }

    /// As many writes as the table keeps, all asking for their first format at `start`: their deadlines, a minute off and a second apart, and their times.
    fn full(made: &mut Made, start: Instant) -> Vec<(Instant, Instant)> {
        (0..MAX_BURSTS as u64)
            .map(|n| {
                let deadline = after(start, 60_000 + 1_000 * n);
                (deadline, until_at(made, &budget(deadline), start).unwrap())
            })
            .collect()
    }

    #[test]
    fn a_write_past_its_deadline_does_not_take_a_running_writes_place() {
        let mut made = Made::default();
        let start = Instant::now();
        let (first_write, first) = full(&mut made, start)[0];
        let now = after(start, 100);
        assert!(matches!(until_at(&mut made, &budget(start), now), Err(PictureError::TooSlow(_))));
        assert_eq!(until_at(&mut made, &budget(first_write), now).unwrap(), first, "the first write keeps the time it started with");
    }

    #[test]
    fn a_write_more_than_are_kept_is_refused_until_one_of_them_passes_its_deadline() {
        let mut made = Made::default();
        let start = Instant::now();
        let (first_write, first) = full(&mut made, start)[0];
        let more = budget(after(start, 90_000));
        let answer = until_at(&mut made, &more, after(start, 100));
        assert_eq!(until_at(&mut made, &budget(first_write), after(start, 200)).unwrap(), first, "the first write keeps the time it started with");
        assert!(matches!(answer, Err(PictureError::Failed(_))), "{answer:?}");
        // The first write's deadline passes: its place is free.
        let later = after(first_write, 1);
        assert_eq!(until_at(&mut made, &more, later).unwrap(), later + PICTURE_TIME);
    }

    /// The pictures of a copy of a blank page.
    fn page_picture() -> ClipboardPicture {
        let taken = Arc::new(Taken { view: Document::new_blank(), page: 1, scope: Scope::Page });
        ClipboardPicture(Arc::new(Shared { taken, made: Mutex::new(Made::default()), logical_dpi: AtomicU32::new(96) }))
    }

    #[test]
    fn a_png_not_made_yet_does_not_start_encoding_after_the_writes_cutoff() {
        let picture = page_picture();
        picture.0.made().raster = Some(Arc::new(Raster { width: 1, height: 1, rgba: vec![0; 4] }));
        let spent = PictureBudget { deadline: Instant::now(), max_bytes: 1 << 20 };
        let answer = picture.png(&spent);
        assert!(matches!(answer, Err(PictureError::TooSlow(_))), "{answer:?}");
    }

    #[test]
    fn a_drawing_that_left_something_out_is_refused_and_a_stand_in_is_not() {
        let skip = |kind| vec![Skipped { kind, count: 3, first: "shape 1".to_owned() }];
        for kind in [SkipKind::FrameBudget, SkipKind::TextBudget, SkipKind::Cancelled] {
            assert!(matches!(complete(&skip(kind)), Err(PictureError::TooSlow(_))), "{kind:?}");
        }
        for kind in
            [SkipKind::ShapeLimit, SkipKind::RowLimit, SkipKind::WorkLimit, SkipKind::TextCharBudget, SkipKind::OutOfRange, SkipKind::ViewRefused]
        {
            assert!(matches!(complete(&skip(kind)), Err(PictureError::TooLarge(_))), "{kind:?}");
        }
        for kind in [SkipKind::Recovered, SkipKind::ShapeFailed, SkipKind::NoSuchPage] {
            assert!(matches!(complete(&skip(kind)), Err(PictureError::Failed(_))), "{kind:?}");
        }
        for kind in [SkipKind::FaceStandIn, SkipKind::TextAsOutlines, SkipKind::ShadowApproximate, SkipKind::Guide] {
            assert_eq!(complete(&skip(kind)), Ok(()), "{kind:?}");
        }
        assert_eq!(complete(&[]), Ok(()));
    }

    #[test]
    fn a_bitmap_is_within_its_sides_and_its_pixels() {
        let side = f64::from(MAX_PICTURE_SIDE);
        assert_eq!(within_bitmap(side, 1.0), Ok(()));
        assert_eq!(within_bitmap(4_000.0, 4_000.0), Ok(()));
        for (w, h) in [(side + 1.0, 1.0), (1.0, side + 1.0), (4_001.0, 4_000.0), (f64::INFINITY, 1.0), (f64::NAN, 1.0)] {
            assert!(matches!(within_bitmap(w, h), Err(PictureError::TooLarge(_))), "{w} {h}");
        }
    }
}
