//! The website's pages made from the help tree (design section 11.1): `cargo xtask help --write` writes each published topic as the page at its `path`, and
//! `cargo xtask help check` fails on a page that is not what its topic makes.
//!
//! **Where a page's parts come from.** Its words are the topic's. Its head's other tags, its masthead, closing section and footer are those of `site/browser.html`, so
//! that a change to the pages' frame is made in one place; and what `cargo xtask site --write` keeps in step (canonical address, social tags, structured data,
//! repository and app links) is made by the [`Finish`] the command gives, which is that very code.
//!
//! **Where the pages are.** A topic's page is `site/<path>.html`, `help/<id>` when the header has no `path` (the help home, `home`, is `help/index`). The guides' index is the
//! topic at `guides/index`: its first list says which guides there are and their order; the pages under `guides/` take their place, route and next guide from it.
//!
//! **Published ids.** Each id that was ever published is a line of `help/published.txt`; the write appends the new ones, and refuses a topic that was published and now says
//! `site: no`, since its address would stop working.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::Path;

use diacraft_help::tables::Sections;
use diacraft_help::{Block, Span, Target, Text, Topic, host, md, parse};

use super::check;
use super::keys::Keys;
use super::site_html::{Context, attribute, escape, words};

/// Gives a page as the site's own generator keeps it: `(the page, its name under `site/`)`.
pub type Finish<'a> = dyn Fn(&str, &str) -> Result<String, String> + 'a;

/// One page of the website.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// Its file under `site/`, with `/`.
    pub name: String,
    /// Its text.
    pub html: String,
}

/// What the tree makes.
#[derive(Debug)]
pub struct Built {
    /// The pages, in the order of their names.
    pub pages: Vec<Page>,
    /// `help/published.txt` with the ids that are published now.
    published: String,
    /// Why nothing may be written: a published topic that stops being published.
    refused: Vec<String>,
}

/// The mark of a page this module made, on its `<html>` element.
pub const MARK: &str = "data-generated=\"help\"";
/// The page whose frame every generated page takes.
const TEMPLATE_PAGE: &str = "site/browser.html";
/// The folder of the site's pictures and fonts, named by their hashes.
const HASHED: &str = "site/assets/hashed";
/// What follows the name of a page in its `<title>`.
const SUFFIX: &str = " · DiaCraft";
/// The longest `<title>` the site keeps: what a result of a search shows whole.
const MAX_TITLE: usize = 60;
/// The most bytes of a file of the site that is read.
const MAX_PAGE_BYTES: u64 = 1_000_000;
/// The most files of the site that are looked at.
const MAX_SITE_FILES: usize = 10_000;
/// The accessible names of the guides' tables (the section's heading names any other table).
const TABLE_NAMES: [(&str, &str, &str); 3] = [
    ("file-formats", "another-format", "What each drawing can be saved as"),
    ("command-line", "read-the-result", "Exit statuses"),
    ("native-format", "what-it-keeps", "The entries of a .diacraft file"),
];
/// The words of a small number.
const NUMBERS: [&str; 11] = ["none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];

/// What a published topic's page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The guides' index.
    Guides,
    /// A guide.
    Guide,
    /// The help home.
    Home,
    /// A topic's page.
    Topic,
}

/// A published topic and its page.
struct Source {
    /// The topic's file, from the root of the repository.
    file: String,
    topic: Topic,
    /// The page's file under `site/`.
    name: String,
    /// The page's address on the site.
    address: String,
    kind: Kind,
}

/// A picture or font of the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Its address on the site.
    pub address: String,
    /// Its width in pixels (0 for a font).
    pub width: u32,
    /// Its height in pixels (0 for a font).
    pub height: u32,
}

/// The site's pictures (and fonts) by the name before their hash.
#[derive(Debug, Default)]
pub struct Pictures {
    pictures: BTreeMap<String, Picture>,
    fonts: BTreeMap<String, String>,
}

impl Pictures {
    /// The picture `name`.
    pub fn get(&self, name: &str) -> Option<&Picture> {
        self.pictures.get(name)
    }

    /// Reads the folder of the files named by their hashes.
    fn read(root: &Path) -> Result<Pictures, String> {
        let mut out = Pictures::default();
        let folder = root.join(HASHED);
        let entries = std::fs::read_dir(&folder).map_err(|e| format!("help: cannot list {HASHED}: {e}"))?;
        let mut names: Vec<String> = entries.filter_map(Result::ok).filter_map(|e| e.file_name().into_string().ok()).collect();
        names.sort();
        for name in names.into_iter().take(MAX_SITE_FILES) {
            let mut parts = name.rsplitn(3, '.');
            let (Some(extension), Some(_hash), Some(stem)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let address = format!("/assets/hashed/{name}");
            match extension {
                "webp" => {
                    let (width, height) =
                        webp_size(&head_of(&folder.join(&name), 32)?).ok_or_else(|| format!("help: {HASHED}/{name}: not a WebP picture"))?;
                    if out.pictures.insert(stem.to_owned(), Picture { address, width, height }).is_some() {
                        return Err(format!("help: {HASHED}: two pictures are named `{stem}`"));
                    }
                }
                "woff2" => {
                    out.fonts.insert(stem.to_owned(), address);
                }
                _ => {}
            }
        }
        Ok(out)
    }

    /// The preload of the font `name`.
    fn preload(&self, name: &str) -> Result<String, String> {
        let address = self.fonts.get(name).ok_or_else(|| format!("help: {HASHED} has no font `{name}`"))?;
        Ok(format!("  <link rel=\"preload\" href=\"{address}\" as=\"font\" type=\"font/woff2\" crossorigin=\"anonymous\" />\n"))
    }
}

/// The width and height of a WebP picture, from the first bytes of its file.
fn webp_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WEBP" {
        return None;
    }
    let le = |from: usize, len: usize| -> Option<u32> { Some(bytes.get(from..from + len)?.iter().rev().fold(0u32, |n, &b| (n << 8) | u32::from(b))) };
    match bytes.get(12..16)? {
        b"VP8X" => Some((le(24, 3)? + 1, le(27, 3)? + 1)),
        b"VP8L" if bytes.get(20) == Some(&0x2f) => {
            let bits = le(21, 4)?;
            Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
        }
        b"VP8 " if bytes.get(23..26)? == [0x9d, 0x01, 0x2a] => Some((le(26, 2)? & 0x3fff, le(28, 2)? & 0x3fff)),
        _ => None,
    }
}

/// The first `len` bytes of a file (fewer when it is shorter).
fn head_of(path: &Path, len: u64) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    std::fs::File::open(path).and_then(|f| f.take(len).read_to_end(&mut out)).map_err(|e| format!("help: cannot read {}: {e}", path.display()))?;
    Ok(out)
}

/// A file of the site as text, `None` when it is not there.
fn read_page(path: &Path) -> Result<Option<String>, String> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("help: cannot read {}: {e}", path.display())),
    };
    let mut out = String::new();
    file.take(MAX_PAGE_BYTES + 1).read_to_string(&mut out).map_err(|e| format!("help: cannot read {}: {e}", path.display()))?;
    if out.len() as u64 > MAX_PAGE_BYTES {
        return Err(format!("help: {} is over {MAX_PAGE_BYTES} bytes", path.display()));
    }
    Ok(Some(out))
}

// ------------------------------------------------------------------------------------------------ the frame

/// The parts of the template page that every page takes.
struct Frame {
    /// The lines of its head.
    head: Vec<String>,
    /// From `<body>` to the masthead: the link that skips to the content.
    opening: String,
    masthead: String,
    closing: String,
    footer: String,
}

/// The whole lines of `html` from the one that holds `open` to the one that holds the first `close` after it.
fn region<'a>(html: &'a str, open: &str, close: &str) -> Result<&'a str, String> {
    let missing = || format!("help: {TEMPLATE_PAGE} has no `{open}` … `{close}`");
    let at = html.find(open).ok_or_else(missing)?;
    let start = html.get(..at).and_then(|before| before.rfind('\n')).map_or(0, |n| n + 1);
    let end = at + html.get(at..).and_then(|rest| rest.find(close)).ok_or_else(missing)? + close.len();
    let end = html.get(end..).and_then(|rest| rest.find('\n')).map_or(html.len(), |n| end + n + 1);
    html.get(start..end).ok_or_else(missing)
}

impl Frame {
    fn read(root: &Path) -> Result<Frame, String> {
        let html = read_page(&root.join(TEMPLATE_PAGE))?.ok_or_else(|| format!("help: the template page {TEMPLATE_PAGE} is missing"))?;
        let head = region(&html, "<head>", "</head>")?;
        let head: Vec<String> = head.lines().map(str::to_owned).filter(|l| !matches!(l.trim(), "<head>" | "</head>")).collect();
        let masthead = region(&html, "<header class=\"mast mast-ruled\">", "</header>")?;
        let body = region(&html, "<body>", "<body>")?;
        let from = html.find(body).map_or(0, |at| at + body.len());
        let to = html.find(masthead).unwrap_or(from);
        Ok(Frame {
            head,
            opening: html.get(from..to).unwrap_or_default().to_owned(),
            masthead: masthead.to_owned(),
            closing: region(&html, "<section class=\"closing closing-slim\"", "</section>")?.to_owned(),
            footer: region(&html, "<footer class=\"mast\">", "</footer>")?.to_owned(),
        })
    }

    /// The head of a page: the template's, with the page's own title, description, social words and preloads, and no social card or data of the template's (the site's
    /// finishing makes the page's own).
    fn head(&self, title: &str, description: &str, preloads: &str) -> String {
        let (title, description) = (escape(title), attribute(description));
        let title_attr = title.replace('"', "&quot;");
        let mut out = String::new();
        let mut in_data = false;
        let mut preloaded = false;
        for line in &self.head {
            let text = line.trim_start();
            if in_data {
                in_data = !text.starts_with("</script>");
                continue;
            }
            let new = if text.starts_with("<title>") {
                Some(format!("  <title>{title}</title>"))
            } else if text.starts_with("<meta name=\"description\"") {
                Some(format!("  <meta name=\"description\" content=\"{description}\" />"))
            } else if text.starts_with("<link rel=\"canonical\"") {
                Some("  <link rel=\"canonical\" href=\"\" />".to_owned())
            } else if text.starts_with("<meta property=\"og:title\"") {
                Some(format!("  <meta property=\"og:title\" content=\"{title_attr}\" />"))
            } else if text.starts_with("<meta property=\"og:description\"") {
                Some(format!("  <meta property=\"og:description\" content=\"{description}\" />"))
            } else if text.starts_with("<meta property=\"og:url\"") {
                Some("  <meta property=\"og:url\" content=\"\" />".to_owned())
            } else if text.starts_with("<meta name=\"twitter:") {
                continue;
            } else if text.starts_with("<script type=\"application/ld+json\"") {
                in_data = !text.contains("</script>");
                continue;
            } else if text.starts_with("<link rel=\"preload\"") || text.starts_with("<link rel=\"stylesheet\"") {
                if !preloaded {
                    out.push_str(preloads);
                    preloaded = true;
                }
                if text.starts_with("<link rel=\"preload\"") {
                    continue;
                }
                Some(line.clone())
            } else {
                Some(line.clone())
            };
            if let Some(new) = new {
                out.push_str(&new);
                out.push('\n');
            }
        }
        out
    }
}

// ------------------------------------------------------------------------------------------------ the build

/// The body of a topic: what comes before its first section, and its sections (each a heading of level 2 and what follows).
struct Body<'a> {
    lead: Option<&'a Text>,
    before: &'a [Block],
    sections: Vec<Section<'a>>,
}

struct Section<'a> {
    heading: &'a Text,
    anchor: &'a str,
    blocks: &'a [Block],
}

fn body(topic: &Topic) -> Body<'_> {
    let blocks = topic.doc.blocks.as_slice();
    let lead = match blocks.first() {
        Some(Block::Para(text)) => Some(text),
        _ => None,
    };
    let starts: Vec<usize> = blocks.iter().enumerate().filter(|(_, b)| matches!(b, Block::Heading { level: 2, .. })).map(|(n, _)| n).collect();
    let first = starts.first().copied().unwrap_or(blocks.len());
    let before = blocks.get(usize::from(lead.is_some())..first).unwrap_or_default();
    let mut sections = Vec::new();
    for (n, &at) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(blocks.len());
        if let Some(Block::Heading { text, anchor, .. }) = blocks.get(at) {
            sections.push(Section { heading: text, anchor, blocks: blocks.get(at + 1..end).unwrap_or_default() });
        }
    }
    Body { lead, before, sections }
}

/// One stop of a list of places: where it goes, its name and its words.
struct Stop {
    href: String,
    name: String,
    text: String,
}

/// The stops of a section of an index: a list whose every item is a link followed by words.
fn stops(section: &Section<'_>, cx: &Context<'_>) -> Result<Vec<Stop>, String> {
    let wrong = || format!("the section `{}` of an index is one list, each item a link and then words about it", section.anchor);
    let [Block::List(list)] = section.blocks else { return Err(wrong()) };
    list.items
        .iter()
        .map(|item| {
            let (first, rest) = item.text.spans.split_first().ok_or_else(wrong)?;
            let Span::Link { target, text } = first else { return Err(wrong()) };
            // The link's address as the same words would read it, from the markup of an empty link.
            let linked = cx.inlines(&[Span::Link { target: target.clone(), text: Vec::new() }]);
            let href = linked.split("href=\"").nth(1).and_then(|s| s.split('"').next()).ok_or_else(wrong)?.to_owned();
            Ok(Stop { href, name: cx.inlines(text), text: cx.inlines(rest).trim().to_owned() })
        })
        .collect()
}

/// A section of stops: the route of the guides, or a list of places.
fn route(out: &mut String, id: &str, heading: &str, nav: &str, stops: &[Stop], first: &str) {
    let _ = writeln!(out, "    <section class=\"wrap lost-way\" aria-labelledby=\"{}\">", attribute(id));
    let _ = writeln!(out, "      <h2 id=\"{}\">{heading}</h2>", attribute(id));
    let count = if stops.len() == 5 { String::new() } else { format!(" route-{}", stops.len()) };
    let _ = writeln!(out, "      <nav class=\"route{count}\" aria-label=\"{}\">", attribute(nav));
    for (n, stop) in stops.iter().enumerate() {
        let go = if n == 0 { first } else { "Read" };
        let _ = writeln!(
            out,
            "          <a class=\"stop\" href=\"{}\"><span class=\"stop-name\">{}</span><span class=\"stop-text\">{}</span><span class=\"stop-go\">{go} <span class=\"arrow\" aria-hidden=\"true\"></span></span></a>",
            stop.href, stop.name, stop.text
        );
    }
    let _ = writeln!(out, "      </nav>");
    let _ = writeln!(out, "    </section>");
}

/// The head of a page: where it is, its heading, its lead, and for a guide the route of the guides.
fn page_head(out: &mut String, crumb: &str, h1: &str, lead: Option<&str>, route: &str) {
    let _ = writeln!(out, "    <header class=\"page-head\">");
    let _ = writeln!(out, "      <div class=\"wrap page-head-inner\">");
    let _ = writeln!(out, "        <div class=\"page-title\">");
    let _ = writeln!(out, "          <p class=\"label label-wire crumb\">{crumb}</p>");
    let _ = writeln!(out, "          <h1>{h1}</h1>");
    if let Some(lead) = lead {
        let _ = writeln!(out, "          <p class=\"lead\">{lead}</p>");
    }
    let _ = writeln!(out, "        </div>");
    out.push_str(route);
    let _ = writeln!(out, "      </div>");
    let _ = writeln!(out, "    </header>");
}

fn crumb(href: &str, name: &str, here: &str) -> String {
    format!("<a href=\"{href}\">{name}</a><i aria-hidden=\"true\">/</i><span>{here}</span>")
}

/// A title with its last word kept with the arrow that follows it.
fn arrowed(title: &str) -> String {
    let arrow = "<span class=\"arrow\" aria-hidden=\"true\"></span>";
    match title.rsplit_once(' ') {
        Some((head, last)) => format!("{} <span class=\"nowrap\">{} {arrow}</span>", escape(head), escape(last)),
        None => format!("<span class=\"nowrap\">{} {arrow}</span>", escape(title)),
    }
}

/// The heading of a page: `h1` of the header with its emphasis, else the title.
fn h1(topic: &Topic, cx: &Context<'_>) -> Result<String, String> {
    let Some(source) = &topic.header.site.h1 else { return Ok(escape(&topic.header.title)) };
    let mut problems = Vec::new();
    let spans = md::parse_inlines(source, 0, &mut problems);
    let plain = spans.iter().all(|s| match s {
        Span::Text(_) => true,
        Span::Em(inner) => inner.iter().all(|s| matches!(s, Span::Text(_))),
        _ => false,
    });
    if !problems.is_empty() || !plain {
        return Err("`h1` holds words and `*emphasis*` only".to_owned());
    }
    Ok(cx.inlines(&spans))
}

/// Everything one page needs of the tree.
struct Tree<'a> {
    sources: &'a BTreeMap<String, Source>,
    /// The ids of the guides, in the order of their index.
    guides: Vec<String>,
    sections: Sections,
}

/// The ids of the guides: the topics the first list of the guides' index links, which must be the published pages under `guides/`.
fn guide_order(sources: &BTreeMap<String, Source>) -> Result<Vec<String>, String> {
    let guides: Vec<&Source> = sources.values().filter(|s| s.kind == Kind::Guide).collect();
    let index = sources.values().find(|s| s.kind == Kind::Guides);
    let Some(index) = index else {
        return match guides.first() {
            Some(first) => Err(format!("{}: a guide needs the guides' index, a published topic with `path: guides/index`", first.file)),
            None => Ok(Vec::new()),
        };
    };
    let listed: Vec<String> = body(&index.topic)
        .sections
        .first()
        .and_then(|s| s.blocks.iter().find_map(|b| if let Block::List(list) = b { Some(list) } else { None }))
        .map(|list| {
            list.items
                .iter()
                .filter_map(|item| match item.text.spans.first() {
                    Some(Span::Link { target: Target::Topic { id, .. }, .. }) => Some(id.clone()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    for id in &listed {
        if !sources.get(id).is_some_and(|s| s.kind == Kind::Guide) {
            return Err(format!("{}: the index lists `{id}`, which is no published guide (a topic with `path: guides/<name>`)", index.file));
        }
    }
    if let Some(missing) = guides.iter().find(|g| !listed.contains(&g.topic.header.id)) {
        return Err(format!("{}: the guide `{}` is not in the first list of the index {}", missing.file, missing.topic.header.id, index.file));
    }
    Ok(listed)
}

/// The inside of `<main>` for a page, before its closing section.
fn main_of(source: &Source, tree: &Tree<'_>, cx: &Context<'_>) -> Result<String, String> {
    let topic = &source.topic;
    let parts = body(topic);
    let lead = parts.lead.map(|t| cx.inlines(&t.spans));
    let heading = h1(topic, cx)?;
    let mut out = String::new();
    match source.kind {
        Kind::Guides => {
            page_head(&mut out, &crumb("/", "DiaCraft", "Guides"), &heading, lead.as_deref(), "");
            for (n, section) in parts.sections.iter().enumerate() {
                let words = cx.inlines(&section.heading.spans);
                let label = if n == 0 { "Drawing guides".to_owned() } else { self::words(&section.heading.spans) };
                let first = if n == 0 { "Start here" } else { "Read" };
                route(&mut out, section.anchor, &words, &label, &stops(section, cx)?, first);
            }
        }
        Kind::Home => home(&mut out, source, tree, cx, &parts, &heading, lead.as_deref())?,
        Kind::Guide | Kind::Topic => article(&mut out, source, tree, cx, &parts, &heading, lead.as_deref())?,
    }
    Ok(out)
}

/// The help home: its words, then each section of the help with the published topics it lists, and the sections beside them as the page's contents.
fn home(
    out: &mut String,
    source: &Source,
    tree: &Tree<'_>,
    cx: &Context<'_>,
    parts: &Body<'_>,
    heading: &str,
    lead: Option<&str>,
) -> Result<(), String> {
    page_head(out, &crumb("/", "DiaCraft", "Help"), heading, lead, "");
    let listed: Vec<_> = tree
        .sections
        .sections()
        .iter()
        .map(|s| (md::slug(&s.title), s.title.as_str(), s.topics.iter().filter_map(|id| tree.sources.get(id)).collect::<Vec<_>>()))
        .filter(|(.., topics)| !topics.is_empty())
        .collect();
    out.push_str("    <div class=\"wrap doc\">\n      <article class=\"prose\">\n");
    if !parts.before.is_empty() {
        before(out, cx, parts.before, &source.topic.header.title)?;
    }
    for (anchor, title, topics) in &listed {
        let _ = writeln!(out, "        <section id=\"{}\">\n          <h2>{}</h2>\n          <ul>", attribute(anchor), escape(title));
        for topic in topics {
            let header = &topic.topic.header;
            let _ = writeln!(out, "            <li><a href=\"{}\">{}</a>: {}</li>", topic.address, escape(&header.title), escape(&header.summary));
        }
        out.push_str("          </ul>\n        </section>\n");
    }
    out.push_str("      </article>\n");
    contents(out, listed.iter().map(|(anchor, title, _)| (anchor.as_str(), escape(title))));
    out.push_str("    </div>\n");
    Ok(())
}

/// The blocks before a page's first section. They are no section: the numbers of the sections are those of the list beside them.
fn before(out: &mut String, cx: &Context<'_>, blocks: &[Block], label: &str) -> Result<(), String> {
    out.push_str("        <div class=\"intro\">\n");
    cx.blocks(blocks, "          ", label, out)?;
    out.push_str("        </div>\n");
    Ok(())
}

/// The list of a page's sections beside them: each its anchor and its heading, already markup.
fn contents<'a>(out: &mut String, sections: impl Iterator<Item = (&'a str, String)>) {
    let items: String =
        sections.map(|(anchor, heading)| format!("            <li><a href=\"#{}\"><span>{heading}</span></a></li>\n", attribute(anchor))).collect();
    if !items.is_empty() {
        out.push_str("      <aside class=\"rail\">\n        <nav class=\"toc\" aria-label=\"On this page\">\n          <p class=\"label\">On this page</p>\n          <ol>\n");
        out.push_str(&items);
        out.push_str("          </ol>\n        </nav>\n      </aside>\n");
    }
}

/// A guide or a help topic: its head, its sections with their contents beside them, and for a guide the next one.
fn article(
    out: &mut String,
    source: &Source,
    tree: &Tree<'_>,
    cx: &Context<'_>,
    parts: &Body<'_>,
    heading: &str,
    lead: Option<&str>,
) -> Result<(), String> {
    let topic = &source.topic;
    let id = topic.header.id.as_str();
    let place = tree.guides.iter().position(|g| g == id);
    let count = tree.guides.len();
    match (source.kind, place) {
        (Kind::Guide, Some(n)) => {
            let mut nav = String::from("        <nav class=\"head-route\" aria-label=\"Drawing guides\">\n          <ol>\n");
            for guide in tree.guides.iter().filter_map(|g| tree.sources.get(g)) {
                let current = if guide.topic.header.id == id { " aria-current=\"page\"" } else { "" };
                let _ = writeln!(
                    nav,
                    "            <li><a href=\"{}\"{current}><span>{}</span></a></li>",
                    guide.address,
                    escape(&guide.topic.header.title)
                );
            }
            nav.push_str("          </ol>\n        </nav>\n");
            page_head(out, &crumb("/guides/", "Guides", &format!("{} of {count}", n + 1)), heading, lead, &nav);
        }
        _ => {
            let section =
                tree.sections.sections().iter().find(|s| s.topics.iter().any(|t| t == id)).map_or(topic.header.title.as_str(), |s| &s.title);
            page_head(out, &crumb("/help/", "Help", &escape(section)), heading, lead, "");
        }
    }
    out.push_str("    <div class=\"wrap doc\">\n      <article class=\"prose\">\n");
    if !parts.before.is_empty() {
        before(out, cx, parts.before, &topic.header.title)?;
    }
    for section in &parts.sections {
        let label = TABLE_NAMES
            .iter()
            .find(|(topic, anchor, _)| *topic == id && *anchor == section.anchor)
            .map_or_else(|| words(&section.heading.spans), |(.., name)| (*name).to_owned());
        let _ = writeln!(out, "        <section id=\"{}\">", attribute(section.anchor));
        let _ = writeln!(out, "          <h2>{}</h2>", cx.inlines(&section.heading.spans));
        cx.blocks(section.blocks, "          ", &label, out)?;
        out.push_str("        </section>\n");
    }
    out.push_str("      </article>\n");
    contents(out, parts.sections.iter().map(|s| (s.anchor, cx.inlines(&s.heading.spans))));
    out.push_str("    </div>\n");
    if let (Kind::Guide, Some(n)) = (source.kind, place) {
        let next = tree.guides.get(n + 1).and_then(|g| tree.sources.get(g));
        let (href, label, title) = match next {
            Some(next) => (next.address.clone(), format!("Next guide · {} of {count}", n + 2), next.topic.header.title.clone()),
            None => {
                let all = NUMBERS.get(count).map_or_else(|| count.to_string(), |n| (*n).to_owned());
                ("/#download".to_owned(), format!("You have read all {all}"), "Download DiaCraft".to_owned())
            }
        };
        out.push_str("    <nav class=\"pager\" aria-label=\"More guides\">\n      <div class=\"wrap\">\n");
        let _ = writeln!(out, "        <a href=\"{href}\"><span class=\"label\">{label}</span><b>{}</b></a>", arrowed(&title));
        let _ = writeln!(out, "        <a href=\"/guides/\"><span class=\"label\">Overview</span><b>{}</b></a>", arrowed("All guides"));
        out.push_str("      </div>\n    </nav>\n");
    }
    Ok(())
}

/// The whole page of `source`, before the site's finishing.
fn render(source: &Source, tree: &Tree<'_>, cx: &Context<'_>, frame: &Frame, pictures: &Pictures) -> Result<String, String> {
    let header = &source.topic.header;
    let title = format!("{}{SUFFIX}", header.site.seo_title.as_deref().unwrap_or(&header.title));
    let length = title.chars().count();
    if length > MAX_TITLE {
        return Err(format!(
            "the page's title is {length} characters with `{SUFFIX}`, and a result shows {MAX_TITLE} characters: shorten `seo_title`"
        ));
    }
    let description = header.site.description.as_deref().unwrap_or_default();
    let mut preloads = pictures.preload("besley-roman")?;
    if source.kind == Kind::Guides {
        preloads.push_str(&pictures.preload("besley-italic")?);
        preloads.push_str(&pictures.preload("martian-mono")?);
    }
    let mut out = format!("<!DOCTYPE html>\n<html lang=\"en\" {MARK}>\n<head>\n{}</head>\n<body>\n", frame.head(&title, description, &preloads));
    out.push_str(&frame.opening);
    out.push_str(&frame.masthead);
    out.push_str("  <main id=\"main\">\n");
    out.push_str(&main_of(source, tree, cx)?);
    out.push_str(&frame.closing);
    out.push_str("  </main>\n");
    out.push_str(&frame.footer);
    out.push_str("</body>\n</html>\n");
    Ok(out)
}

/// The published topics with their pages, and for every topic of the tree whether it is published.
type Published = (BTreeMap<String, Source>, BTreeMap<String, bool>);

/// The published topics of the tree, each with its page.
fn sources(tree: &check::Tree) -> Result<Published, String> {
    let mut sources = BTreeMap::new();
    let mut every = BTreeMap::new();
    let mut names = BTreeSet::new();
    for (file, text) in &tree.topics {
        let unread = || format!("{file}: the topic does not read cleanly: run `cargo xtask help check`");
        let parsed = parse(text).map_err(|_| unread())?;
        if !parsed.problems.is_empty() {
            return Err(unread());
        }
        let topic = parsed.topic;
        let id = topic.header.id.clone();
        every.insert(id.clone(), topic.header.site.publish);
        if !topic.header.site.publish {
            continue;
        }
        let path = topic.header.site.path_or_default(&id);
        let kind = match path.as_str() {
            "guides/index" => Kind::Guides,
            "help/index" => Kind::Home,
            p if p.starts_with("guides/") && p.split('/').count() == 2 => Kind::Guide,
            p if p.starts_with("help/") && p.split('/').count() == 2 => Kind::Topic,
            _ => return Err(format!("{file}: a page of the help is under help/ or guides/, and `{path}` is not")),
        };
        let name = format!("{path}.html");
        let address = path.strip_suffix("index").filter(|p| p.ends_with('/')).map_or_else(|| format!("/{name}"), |folder| format!("/{folder}"));
        if !names.insert(name.clone()) {
            return Err(format!("{file}: another topic has the page `{path}` too"));
        }
        sources.insert(id, Source { file: file.clone(), topic, name, address, kind });
    }
    if let Some(page) = sources.values().find(|s| s.kind == Kind::Topic)
        && !sources.values().any(|s| s.kind == Kind::Home)
    {
        return Err(format!("{}: the help pages hang under the help home: publish the topic `home` (a `description`, and no `site: no`)", page.file));
    }
    Ok((sources, every))
}

/// The ids of `published.txt` and the new text with what is published now, and why nothing may be written.
fn published(old: &str, sources: &BTreeMap<String, Source>, every: &BTreeMap<String, bool>) -> (String, Vec<String>) {
    let listed: BTreeSet<&str> = old.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let refused = listed
        .iter()
        .filter(|id| every.get(**id) == Some(&false))
        .map(|id| {
            format!(
                "{}/published.txt: the topic `{id}` was published and now says `site: no`: its address would stop working, so publish it",
                host::HELP_TREE
            )
        })
        .collect();
    let mut text = old.to_owned();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for id in sources.keys().filter(|id| !listed.contains(id.as_str())) {
        text.push_str(id);
        text.push('\n');
    }
    (text, refused)
}

/// Makes every page of the help tree at `root`.
pub fn build(root: &Path, keys: &Keys, finish: &Finish<'_>) -> Result<Built, String> {
    let read = check::read_tree(root)?;
    if let Some(first) = read.unreadable.first() {
        return Err(format!("help: {first}"));
    }
    let (sources, every) = sources(&read)?;
    let (published, refused) = published(read.published.as_deref().unwrap_or_default(), &sources, &every);
    let mut pages = Vec::new();
    if !sources.is_empty() {
        let frame = Frame::read(root)?;
        let pictures = Pictures::read(root)?;
        let links: BTreeMap<String, String> = sources.iter().map(|(id, s)| (id.clone(), s.address.clone())).collect();
        let cx = Context { keys, links: &links, pictures: &pictures };
        let tree =
            Tree { guides: guide_order(&sources)?, sources: &sources, sections: Sections::parse(read.sections.as_deref().unwrap_or_default()).0 };
        for source in sources.values() {
            let page = render(source, &tree, &cx, &frame, &pictures).and_then(|raw| finish(&raw, &source.name));
            let html = page.map_err(|e| format!("{}: {e}", source.file))?;
            pages.push(Page { name: source.name.clone(), html });
        }
    }
    pages.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Built { pages, published, refused })
}

/// The pages of `site/` that carry the mark and that `built` does not make.
fn orphans(root: &Path, built: &Built) -> Result<Vec<String>, String> {
    let made: BTreeSet<&str> = built.pages.iter().map(|p| p.name.as_str()).collect();
    let site = root.join("site");
    let mut folders = vec![(site.clone(), 0usize)];
    let mut found = Vec::new();
    let mut seen = 0usize;
    while let Some((folder, depth)) = folders.pop() {
        let entries = std::fs::read_dir(&folder).map_err(|e| format!("help: cannot list {}: {e}", folder.display()))?;
        for entry in entries.filter_map(Result::ok) {
            seen += 1;
            if seen > MAX_SITE_FILES {
                return Err(format!("help: site/ has more than {MAX_SITE_FILES} files"));
            }
            let path = entry.path();
            let kind = entry.file_type().map_err(|e| format!("help: cannot read {}: {e}", path.display()))?;
            if kind.is_dir() && depth < 4 {
                folders.push((path, depth + 1));
            } else if kind.is_file() && path.extension().is_some_and(|e| e == "html") {
                let Ok(relative) = path.strip_prefix(&site) else { continue };
                let name = relative.to_string_lossy().replace('\\', "/");
                if !made.contains(name.as_str()) && String::from_utf8_lossy(&head_of(&path, 256)?).contains(MARK) {
                    found.push(name);
                }
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Writes the pages and `help/published.txt`. Nothing is deleted: a page no topic makes any more is named, for the person to remove.
pub fn write(root: &Path, keys: &Keys, finish: &Finish<'_>) -> Result<(), String> {
    let built = build(root, keys, finish)?;
    if !built.refused.is_empty() {
        return Err(format!("help: nothing is written:\n  {}", built.refused.join("\n  ")));
    }
    let site = root.join("site");
    let mut changed = 0usize;
    for page in &built.pages {
        let path = site.join(&page.name);
        if read_page(&path)?.as_deref() == Some(page.html.as_str()) {
            continue;
        }
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|e| format!("help: cannot make {}: {e}", folder.display()))?;
        }
        std::fs::write(&path, &page.html).map_err(|e| format!("help: cannot write {}: {e}", path.display()))?;
        println!("help: wrote site/{}", page.name);
        changed += 1;
    }
    let list = root.join(host::HELP_TREE).join("published.txt");
    if read_page(&list)?.as_deref() != Some(built.published.as_str()) {
        std::fs::write(&list, &built.published).map_err(|e| format!("help: cannot write {}: {e}", list.display()))?;
        println!("help: wrote {}/published.txt", host::HELP_TREE);
    }
    for name in orphans(root, &built)? {
        println!("help: site/{name} was made from a topic, and no topic makes it now: delete it");
    }
    println!("help: {} pages, {changed} written; now run `cargo xtask site --write`", built.pages.len());
    Ok(())
}

/// One line for each page that is not what the tree makes, and for what the tree refuses: empty when the site is current.
pub fn verify(root: &Path, keys: &Keys, finish: &Finish<'_>) -> Result<Vec<String>, String> {
    let built = build(root, keys, finish)?;
    let mut found = built.refused.clone();
    for page in &built.pages {
        if read_page(&root.join("site").join(&page.name))?.as_deref() != Some(page.html.as_str()) {
            found.push(format!("site/{}: is not what its topic makes: run `cargo xtask help --write`", page.name));
        }
    }
    let list = format!("{}/published.txt", host::HELP_TREE);
    if read_page(&root.join(&list))?.as_deref() != Some(built.published.as_str()) {
        found.push(format!("{list}: does not list every published topic: run `cargo xtask help --write`"));
    }
    for name in orphans(root, &built)? {
        found.push(format!("site/{name}: was made from a topic, and no topic makes it now: delete it"));
    }
    Ok(found)
}
