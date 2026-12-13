//! DiaCraft SVG export: a page of a document written as an SVG file.
//!
//! [`export_page`] draws a page through the same walk the window uses (`diacraft_render`), onto a writer that implements the renderer's
//! `Target`, so the file shows what the window shows and the list of what was left out or drawn by a stand-in is the window's too
//! ([`Exported::skipped`]).
//!
//! **What the file holds.** Every fill and outline is a `<path>` in CSS pixels (96 to the inch by default) with the page's transform applied.
//! Gradients are `linearGradient` and `radialGradient`, clips are `clipPath`, a blurred shadow is a group with a Gaussian blur filter, a
//! picture is an `<image>` with a PNG in a data URI, and the paper is a white rectangle (`SvgOptions::paper`).
//!
//! **Text is text where the font allows it** (`text.rs`): a run whose letters are one glyph each is a `<text>` element naming the face, with
//! the x of every letter, so a viewer that has the face draws what we laid out and the letters can be selected and searched. Anything else
//! (ligatures, joined and right-to-left scripts, a letter the face lacks) is outlines, and counted as `TextAsOutlines`. A bold or italic the
//! face lacks, which the renderer makes up, stays text that asks for weight 700 and italic. [`TextMode::AsOutlines`] writes every letter as outlines, for a file that must look the same on any machine.
//!
//! **Alt text.** The file says what the SVG standard says it with. A shape that is drawn is a `<g>` whose first child is a `<title>` holding the shape's alt text title
//! and next a `<desc>` holding its description, written as they are and escaped, and holding the shape's drawing and its members' (a group's `<g>` holds its members'). A shape with no alt text at all
//! has its name as the `<title>` and no `<desc>`, and one with no name writes no group. The root `<svg>` has the page's title as its `<title>` when the page has one (else the export's title option),
//! and the page's description as its `<desc>`. A title or description of white space only is never written. An export of the same page with no alt text and no names is the file it was.
//!
//! **Not in the file:** the grid, rulers, guides and selection, and shapes of a layer that is hidden.
//!
//! **A web page** (`html.rs`): [`export_html`] writes pages as inline SVG in one self-contained `.html` file, with the links the caller checked and the rows of the shape
//! data it read. A page's picture there is this writer's own, with its ids prefixed and its shapes' links around them; an SVG file written without a prefix is what it always was.
//!
//! **Hostile input.** A drawing is as hostile as the file it came from. The walk bounds the shapes, rows, glyphs and time (the export's
//! limits, `diacraft_render::export::export_limits`), every path is checked against the coordinates a file may hold before it is written, a
//! path that reaches far past the page is cut to it (straight sides) or left out and counted, and the file is held to
//! [`diacraft_render::export::MAX_EXPORT_BYTES`].
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod html;
#[cfg(kani)]
mod kani_proofs;
mod num;
pub mod read;
mod target;
mod text;

use diacraft_color::Rgba;
use diacraft_doc::{Document, SheetRef};
use diacraft_render::export::{MAX_EXPORT_BYTES, PageLayout, draw_page_within, export_limits};
use diacraft_render::{Limits, Renderer};

use crate::target::SvgTarget;

pub use diacraft_render::export::{ExportError, Exported, TextMode};
pub use html::{
    CONTENT_POLICY, DataRow, DataValue, HtmlExported, HtmlLinks, HtmlOptions, HtmlPage, MAX_CELL_CHARS, PageLink, allowed_href, export_html,
};

/// What [`export_page`] is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct SvgOptions {
    /// CSS pixels to a paper inch: the file's size is the page's size in inches times this. 96 is CSS's own.
    pub px_per_inch: f64,
    /// The colour of the page's paper, drawn first; `None` leaves the page transparent.
    pub paper: Option<Rgba>,
    pub text: TextMode,
    /// The `<title>` of the file.
    pub title: Option<String>,
    /// The most bytes of the file: past it the export fails ([`ExportError::TooLarge`]) and stops growing. At most
    /// [`diacraft_render::export::MAX_EXPORT_BYTES`], which is the default.
    pub max_bytes: usize,
}

impl Default for SvgOptions {
    fn default() -> SvgOptions {
        SvgOptions { px_per_inch: 96.0, paper: Some(Rgba::WHITE), text: TextMode::AsText, title: None, max_bytes: MAX_EXPORT_BYTES }
    }
}

/// Writes `page` of `doc` as SVG.
///
/// The renderer is the caller's: it holds the fonts the text is laid out in and what it keeps between pages. Its paper colour and limits
/// are put back as they were. Never panics: a bug in drawing is an [`ExportError::Bug`], and nothing is written.
pub fn export_page(renderer: &mut Renderer, doc: &Document, page: u32, options: &SvgOptions) -> Result<Exported, ExportError> {
    export_page_within(renderer, doc, page, options, export_limits())
}

/// [`export_page`] drawn within `limits`.
pub fn export_page_within(renderer: &mut Renderer, doc: &Document, page: u32, options: &SvgOptions, limits: Limits) -> Result<Exported, ExportError> {
    let layout = PageLayout::of(doc, page, options.px_per_inch)?;
    // The page's alt text is the file's own title and description; a page with no title leaves the `<title>` to the option.
    let alt = diacraft_doc::alt_text::read_in(doc, &SheetRef::Page(page));
    let title = if alt.title.has_text() { Some(alt.title.text) } else { options.title.as_deref() };
    write(renderer, doc, page, layout, options, limits, (title, Some(alt.description.text)))
}

/// Writes the part of `page` that `layout` maps to the file (its `to_px` takes paper inches to CSS pixels and its size is the file's), drawn within `limits`.
/// `options.px_per_inch` is not used, and the file's title is `options.title` alone: the page's alt text is the page's, not a part's.
pub fn export_area(
    renderer: &mut Renderer,
    doc: &Document,
    page: u32,
    layout: PageLayout,
    options: &SvgOptions,
    limits: Limits,
) -> Result<Exported, ExportError> {
    if doc.page(page).is_none() {
        return Err(ExportError::NoSuchPage(page));
    }
    write(renderer, doc, page, layout, options, limits, (options.title.as_deref(), None))
}

/// The file of `page` through `layout`, with `said`, its title and description.
fn write(
    renderer: &mut Renderer,
    doc: &Document,
    page: u32,
    layout: PageLayout,
    options: &SvgOptions,
    limits: Limits,
    said: (Option<&str>, Option<&str>),
) -> Result<Exported, ExportError> {
    let cap = options.max_bytes.min(MAX_EXPORT_BYTES);
    let mut target = SvgTarget::new(layout.to_px, (layout.width, layout.height), options.text, cap);
    let (width, height) = layout.whole();
    let skipped = draw_page_within(renderer, doc, page, options.paper, &mut target, limits)?;
    let svg = target.finish(said.0, said.1)?;
    if svg.len() > cap {
        return Err(ExportError::TooLarge(format!("the file would pass {cap} bytes")));
    }
    Ok(Exported { bytes: svg.into_bytes(), width, height, skipped })
}
