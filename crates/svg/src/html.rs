//! A drawing written as one web page.
//!
//! [`export_html`] writes **one self-contained `.html` file**: every page it is given as an inline `<svg>` drawn as the SVG export draws a page ([`crate::export_page`]'s walk, its
//! background pages behind), a list of links to the pages when there is more than one, and under each page a closed "Shape data" table. Nothing is loaded from anywhere, and no script
//! is written.
//!
//! **What the file holds and what it never holds.** `<!DOCTYPE html>`, a `<meta>` content policy that forbids every fetch but pictures from `data:` addresses and the page's own
//! style, one `<style>` element of our own neutral rules, and the sections. **No `<script>`, no `on…` attribute, no `<iframe>`, `<object>`, `<embed>` or `<link>`, and no `href` or `src`
//! that is not a `data:` picture, an anchor of the file or an address of a link the caller checked** ([`allowed_href`] is the writer's own last look at it). Every text from the drawing is
//! escaped for the place it stands in, and an id is made of numbers only (`page-3`, `shape-3-17`).
//!
//! **Ids are unique in the whole file.** The SVG writer numbers its gradients, clips, masks and filters from 1 in every picture, so a page's picture is written with the prefix
//! `p<page id>-` ([`SvgTarget::inline`]) and every `url(#…)` names its own page's definition.
//!
//! **Who decides what is safe.** This crate sits below the engine, which alone knows which address a click follows: the caller gives the links it has already checked
//! ([`HtmlLinks`]), keyed by page and shape, and the rows of the shape data. The writer only escapes, places and bounds them.
//!
//! **Hostile input.** The file is held to [`HtmlOptions::max_bytes`] (at most [`MAX_EXPORT_BYTES`]) as a whole: a page that would pass it fails the export in words and nothing is
//! written. A cell of the data table is cut at [`MAX_CELL_CHARS`] characters.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Document, SheetRef};
use diacraft_render::export::{ExportError, MAX_EXPORT_BYTES, PageLayout, TextMode, draw_page_within};
use diacraft_render::{Limits, Renderer, Skipped};

use crate::num::escape;
use crate::target::SvgTarget;

/// The most characters of one cell of the data table: a longer text is cut where a character ends, and ends in an ellipsis.
pub const MAX_CELL_CHARS: usize = 2_000;

/// The most bytes of the address of a link: a longer one is not written.
const MAX_HREF_BYTES: usize = 8_192 + 64;

/// What a link on a shape goes to, as the caller checked it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageLink {
    /// An address a click follows (`http`, `https`, `ftp`, `ftps` or `mailto`, written again from what was checked), or an anchor of the file: `#page-<id>` or `#shape-<page>-<id>`.
    pub href: String,
    /// The link's `Description`, the title the link is given.
    pub title: String,
    /// Whether the link asks for a window of its own (`NewWindow`): written as `target="_blank"` for an address, and never for an anchor of the file.
    pub new_window: bool,
}

/// The links of the shapes of a web page and the shapes they point at, keyed by the page's `ID` and the shape's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HtmlLinks {
    by_shape: HashMap<(u32, u32), PageLink>,
    anchors: HashSet<(u32, u32)>,
}

impl HtmlLinks {
    /// No links and no anchors.
    pub fn new() -> HtmlLinks {
        HtmlLinks::default()
    }

    /// Wraps shape `shape` of page `page` in `link` (a second link for the same shape replaces the first).
    pub fn set_link(&mut self, page: u32, shape: u32, link: PageLink) {
        self.by_shape.insert((page, shape), link);
    }

    /// Gives shape `shape` of page `page` an id (`shape-<page>-<shape>`), for a link that points at it.
    pub fn add_anchor(&mut self, page: u32, shape: u32) {
        self.anchors.insert((page, shape));
    }

    /// The link of shape `shape` of page `page`, if it has one.
    pub fn link_of(&self, page: u32, shape: u32) -> Option<&PageLink> {
        self.by_shape.get(&(page, shape))
    }

    /// Whether a link points at shape `shape` of page `page`.
    pub fn is_anchor(&self, page: u32, shape: u32) -> bool {
        self.anchors.contains(&(page, shape))
    }

    /// How many shapes have a link.
    pub fn len(&self) -> usize {
        self.by_shape.len()
    }

    /// Whether no shape has a link.
    pub fn is_empty(&self) -> bool {
        self.by_shape.is_empty()
    }
}

/// What a row of the data table shows in its Value column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataValue {
    /// A text, as it is shown.
    Text(String),
    /// A link of the shape that is not the one its drawing carries: its text, and where it goes (the caller checked it, as for [`PageLink`]).
    Link { text: String, href: String, new_window: bool },
}

/// One row of a page's "Shape data" table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataRow {
    /// The shape: its alt text title, else its name, else the first characters of its text.
    pub shape: String,
    pub label: String,
    pub value: DataValue,
}

/// One page of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HtmlPage {
    /// The page's `ID`: the section is `page-<id>`.
    pub id: u32,
    /// The page's name, the section's heading and its entry in the list of pages.
    pub name: String,
    /// The rows of the "Shape data" table; with no rows (or with [`HtmlOptions::details`] off) the page has no table.
    pub data: Vec<DataRow>,
}

/// What [`export_html`] is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct HtmlOptions {
    /// The `<title>` of the file and its heading.
    pub title: String,
    /// The language the drawing states (`en`, `pt-BR`), for the `lang` of the `<html>` element: written only when it is a tag of letters, digits and hyphens.
    pub lang: Option<String>,
    /// CSS pixels to a paper inch: 96 is CSS's own.
    pub px_per_inch: f64,
    /// The colour of every page's paper; `None` leaves the pages transparent.
    pub paper: Option<Rgba>,
    pub text: TextMode,
    /// Whether each page has its "Shape data" table (when it has rows).
    pub details: bool,
    /// The most bytes of the file: past it the export fails ([`ExportError::TooLarge`]). At most [`MAX_EXPORT_BYTES`].
    pub max_bytes: usize,
}

impl Default for HtmlOptions {
    fn default() -> HtmlOptions {
        HtmlOptions {
            title: String::new(),
            lang: None,
            px_per_inch: 96.0,
            paper: Some(Rgba::WHITE),
            text: TextMode::AsText,
            details: true,
            max_bytes: MAX_EXPORT_BYTES,
        }
    }
}

/// A finished web page.
#[derive(Clone, Debug, PartialEq)]
pub struct HtmlExported {
    /// The file: UTF-8 with no byte order mark.
    pub bytes: Vec<u8>,
    /// What was left out or drawn by a stand-in in any page, by kind (the counts added, the first as the first page that had it said it).
    pub skipped: Vec<Skipped>,
    /// How many links the writer left out because the address is none a web page may hold (the caller checks them too, so this is 0 in practice).
    pub dropped_links: usize,
}

/// Whether `href` is an address a web page may hold in a link: an anchor of the file (`#` and letters, digits and hyphens) or an address of one of the schemes a click follows, with no
/// control character, space, quote, angle bracket, backslash or backtick, and no longer than an address is held. The caller's own check is stricter; this is the writer's last look.
pub fn allowed_href(href: &str) -> bool {
    if href.len() > MAX_HREF_BYTES {
        return false;
    }
    if href.chars().any(|c| c.is_control() || c.is_whitespace() || matches!(c, '"' | '<' | '>' | '\\' | '`')) {
        return false;
    }
    if let Some(name) = href.strip_prefix('#') {
        return !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    }
    let lower = href.to_ascii_lowercase();
    ["http://", "https://", "ftp://", "ftps://", "mailto:"].iter().any(|scheme| lower.starts_with(scheme) && lower.len() > scheme.len())
}

/// `text` cut to [`MAX_CELL_CHARS`] characters, with an ellipsis when it was cut.
fn cell(text: &str) -> String {
    match text.char_indices().nth(MAX_CELL_CHARS) {
        Some((at, _)) => format!("{}…", text.get(..at).unwrap_or_default()),
        None => text.to_owned(),
    }
}

/// A language tag as the `lang` attribute takes it: letters, digits and hyphens, at most 35 characters, starting with a letter.
fn lang_attr(lang: Option<&str>) -> Option<&str> {
    let tag = lang?.trim();
    let ok = !tag.is_empty()
        && tag.len() <= 35
        && tag.starts_with(|c: char| c.is_ascii_alphabetic())
        && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    ok.then_some(tag)
}

/// The rules of the page: DiaCraft's own, neutral ones (no colour from the drawing, no font to fetch).
const STYLE: &str = "body{font-family:system-ui,sans-serif;margin:0 auto;max-width:80rem;padding:1rem 1.25rem;line-height:1.45;color:#1b1b1b;background:#fff}\
h1{font-size:1.6rem;margin:.25rem 0 .75rem}\
h2{font-size:1.2rem;margin:2rem 0 .5rem}\
nav ul{list-style:none;display:flex;flex-wrap:wrap;gap:.35rem 1.25rem;margin:0;padding:0}\
a{color:#0b57d0}\
svg{display:block;max-width:100%;height:auto;border:1px solid #c8c8c8}\
details{margin-top:.75rem}\
summary{cursor:pointer;font-weight:600}\
table{border-collapse:collapse;width:100%;margin-top:.5rem;font-size:.9rem}\
th,td{border:1px solid #c8c8c8;padding:.25rem .5rem;text-align:left;vertical-align:top}\
th{background:#f1f1f1}\
@media print{section{break-after:page}svg{border:0}nav{display:none}}";

/// The content policy: nothing is fetched, a picture may be a `data:` address, and the page's own style applies.
pub const CONTENT_POLICY: &str = "default-src 'none'; img-src data:; style-src 'unsafe-inline'";

/// Writes `pages` of `doc` as one web page.
///
/// The renderer is the caller's, as for [`crate::export_page`]: it holds the fonts. Each page is drawn within `limits` by the walk the window uses, its background pages behind it; the
/// shapes of `links` are wrapped in their link. Never panics: a bug in drawing is an [`ExportError::Bug`] and nothing is written. `pages` must not be empty.
pub fn export_html(
    renderer: &mut Renderer,
    doc: &Document,
    pages: &[HtmlPage],
    links: &Arc<HtmlLinks>,
    options: &HtmlOptions,
    limits: Limits,
) -> Result<HtmlExported, ExportError> {
    if pages.is_empty() {
        return Err(ExportError::Encode("the web page has no pages".to_owned()));
    }
    let cap = options.max_bytes.min(MAX_EXPORT_BYTES);
    let too_large = || ExportError::TooLarge(format!("the web page would pass {cap} bytes"));
    let title = if options.title.trim().is_empty() { "Drawing" } else { options.title.as_str() };
    let mut out = String::with_capacity(8 * 1024);
    out.push_str("<!DOCTYPE html>\n");
    match lang_attr(options.lang.as_deref()) {
        Some(tag) => {
            let _ = writeln!(out, "<html lang=\"{}\">", escape(tag));
        }
        None => out.push_str("<html>\n"),
    }
    out.push_str("<head>\n<meta charset=\"utf-8\">\n");
    // The policy holds no character an attribute needs escaped (its quotes are single).
    let _ = writeln!(out, "<meta http-equiv=\"Content-Security-Policy\" content=\"{CONTENT_POLICY}\">");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    let _ = writeln!(out, "<title>{}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n<h1>{}</h1>", escape(title), escape(title));
    if pages.len() > 1 {
        out.push_str("<nav aria-label=\"Pages\">\n<ul>\n");
        for page in pages {
            let _ = writeln!(out, "<li><a href=\"#page-{}\">{}</a></li>", page.id, escape(&page.name));
        }
        out.push_str("</ul>\n</nav>\n");
    }
    out.push_str("<main>\n");
    let mut skipped: Vec<Skipped> = Vec::new();
    let mut dropped = 0usize;
    for page in pages {
        if out.len() > cap {
            return Err(too_large());
        }
        let layout = PageLayout::of(doc, page.id, options.px_per_inch)?;
        let room = cap.saturating_sub(out.len());
        let mut target =
            SvgTarget::inline(layout.to_px, (layout.width, layout.height), options.text, room, format!("p{}-", page.id), Arc::clone(links));
        let walked = draw_page_within(renderer, doc, page.id, options.paper, &mut target, limits)?;
        // The page's own alt text is the picture's title and description; a page with no title is named by its name.
        let alt = diacraft_doc::alt_text::read_in(doc, &SheetRef::Page(page.id));
        let said = if alt.title.has_text() { alt.title.text } else { page.name.as_str() };
        // A page whose picture passes what is left of the file's room fails the whole export, in the file's own words.
        let (svg, lost) = target.finish_with(Some(said), Some(alt.description.text)).map_err(|e| match e {
            ExportError::TooLarge(_) => too_large(),
            other => other,
        })?;
        dropped = dropped.saturating_add(lost);
        merge(&mut skipped, walked);
        let _ = writeln!(out, "<section id=\"page-{}\">\n<h2>{}</h2>", page.id, escape(&page.name));
        out.push_str(&svg);
        if options.details && !page.data.is_empty() && !write_table(&mut out, &page.data, cap) {
            return Err(too_large());
        }
        out.push_str("</section>\n");
    }
    out.push_str("</main>\n</body>\n</html>\n");
    if out.len() > cap {
        return Err(too_large());
    }
    Ok(HtmlExported { bytes: out.into_bytes(), skipped, dropped_links: dropped })
}

/// Adds `more` to `into`: the counts of one kind are added, and the first of a kind is the earliest.
fn merge(into: &mut Vec<Skipped>, more: Vec<Skipped>) {
    for item in more {
        match into.iter_mut().find(|have| have.kind == item.kind) {
            Some(have) => have.count = have.count.saturating_add(item.count),
            None => into.push(item),
        }
    }
}

/// The closed "Shape data" element of a page: a table of Shape, Label and Value. `false` as soon as the file passes `cap` bytes: a row is escaped and appended only while there is room,
/// so a table of many large rows never grows the file far past its cap before the export stops.
fn write_table(out: &mut String, rows: &[DataRow], cap: usize) -> bool {
    out.push_str("<details>\n<summary>Shape data</summary>\n<table>\n<thead><tr><th scope=\"col\">Shape</th><th scope=\"col\">Label</th><th scope=\"col\">Value</th></tr></thead>\n<tbody>\n");
    for row in rows {
        if out.len() > cap {
            return false;
        }
        let _ = write!(out, "<tr><td>{}</td><td>{}</td><td>", escape(&cell(&row.shape)), escape(&cell(&row.label)));
        match &row.value {
            DataValue::Text(text) => out.push_str(&escape(&cell(text))),
            DataValue::Link { text, href, new_window } if allowed_href(href) => {
                let _ = write!(out, "<a href=\"{}\" rel=\"noopener noreferrer\"", escape(href));
                if *new_window && !href.starts_with('#') {
                    out.push_str(" target=\"_blank\"");
                }
                let _ = write!(out, ">{}</a>", escape(&cell(text)));
            }
            // An address the writer does not take is shown as text, and is no link.
            DataValue::Link { text, .. } => out.push_str(&escape(&cell(text))),
        }
        out.push_str("</td></tr>\n");
    }
    out.push_str("</tbody>\n</table>\n</details>\n");
    out.len() <= cap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_taken_only_of_the_schemes_a_click_follows_and_the_anchors_of_the_file() {
        for yes in ["https://example.org/a?b=1&c=2", "http://x.y", "ftp://h/f", "FTPS://h/f", "mailto:a@b.c?subject=hi", "#page-3", "#shape-3-17"] {
            assert!(allowed_href(yes), "{yes}");
        }
        for no in [
            "",
            "#",
            "javascript:alert(1)",
            "data:text/html,x",
            "file:///etc/passwd",
            "//host/x",
            "https://",
            "https://a b",
            "https://a\"b",
            "https://a<b",
            "https://a\\b",
            "https://a\u{7}b",
            "#a b",
            "#page_3",
            "mailto:",
        ] {
            assert!(!allowed_href(no), "{no:?}");
        }
        assert!(!allowed_href(&format!("https://{}", "a".repeat(9_000))));
    }

    #[test]
    fn a_language_is_a_tag_of_letters_digits_and_hyphens() {
        assert_eq!(lang_attr(Some("pt-BR")), Some("pt-BR"));
        assert_eq!(lang_attr(Some(" en ")), Some("en"));
        let long = "a".repeat(40);
        for bad in ["", "9x", "en\"onload=1", "en US", long.as_str()] {
            assert_eq!(lang_attr(Some(bad)), None, "{bad:?}");
        }
        assert_eq!(lang_attr(None), None);
    }

    #[test]
    fn a_long_cell_is_cut_where_a_character_ends() {
        let long = "é".repeat(MAX_CELL_CHARS + 5);
        let cut = cell(&long);
        assert_eq!(cut.chars().count(), MAX_CELL_CHARS + 1);
        assert!(cut.ends_with('…'));
        assert_eq!(cell("short"), "short");
    }

    #[test]
    fn the_counts_of_a_kind_are_added_and_the_first_kept() {
        use diacraft_render::SkipKind;
        let one = |count, first: &str| Skipped { kind: SkipKind::TextAsOutlines, count, first: first.to_owned() };
        let mut all = vec![one(2, "first")];
        merge(&mut all, vec![one(3, "second"), Skipped { kind: SkipKind::Guide, count: 1, first: "g".to_owned() }]);
        assert_eq!(all.len(), 2);
        assert_eq!((all[0].count, all[0].first.as_str()), (5, "first"));
    }
}
