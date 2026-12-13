//! A document's print header and footer. The retained root element is the edit's single source of truth.

use std::sync::Arc;

use diacraft_color::Rgba;

use crate::document::Document;
use crate::raw::{Placed, RawAttrs, RawElement, RawNode};
use crate::snap_words::{MAIN_NAMESPACE, is_other_namespace, namespace_attribute};

/// The file format's six positions, each ordered left, centre and right.
const SLOT_NAMES: [[&str; 3]; 2] = [["HeaderLeft", "HeaderCenter", "HeaderRight"], ["FooterLeft", "FooterCenter", "FooterRight"]];
pub const MAX_SLOT_CHARS: usize = 128;
pub const MAX_FACE_CHARS: usize = 128;
pub const MAX_MARGIN: f64 = 10.0;
pub const MAX_FONT_POINTS: u32 = 144;

/// The root element of the document part, under which the reader keeps the root's namespace declarations.
const ROOT: &str = "VisioDocument"; // brand-ok: the root element the format defines
const ELEMENT: &str = "HeaderFooter";
const FONT: &str = "HeaderFooterFont";
const COLOR: &str = "HeaderFooterColor";
const MARGINS: [&str; 2] = ["HeaderMargin", "FooterMargin"];
/// A margin's attribute naming the unit a dialog shows it in, and the word for inches, which a drawing with no unit of length measures in.
const UNIT: &str = "Unit";
const INCHES: &str = "IN";
/// The order of a `HeaderFooter`'s children, in which a new child takes its place.
const CHILD_ORDER: [&str; 9] =
    ["HeaderMargin", "FooterMargin", "HeaderLeft", "HeaderCenter", "HeaderRight", "FooterLeft", "FooterCenter", "FooterRight", FONT];
/// The root's children that come before a `HeaderFooter` (with the four the model holds in fields); every other element, ours
/// (`DataTransferInfo`, `PublishSettings`) or another namespace's, comes after it.
const BEFORE_HEADER: [&str; 2] = ["DocumentSettings", "EventList"];

/// What the document prints, bounded without changing any source XML.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintHeaderFooter {
    pub text: [[String; 3]; 2],
    /// In paper inches from the upper or lower edge, respectively.
    pub margins: [f64; 2],
    pub font_family: String,
    pub font_points: u32,
    pub bold: bool,
    pub italic: bool,
    pub color: Rgba,
}

impl Default for PrintHeaderFooter {
    fn default() -> Self {
        Self {
            text: Default::default(),
            margins: [0.25, 0.25],
            font_family: String::new(),
            font_points: 10,
            bold: false,
            italic: false,
            color: Rgba::rgb(0, 0, 0),
        }
    }
}

/// A partial edit; absent settings and other raw attributes and children stay as the file holds them.
#[derive(Clone, Debug, Default)]
pub struct HeaderFooterEdit {
    pub text: [[Option<String>; 3]; 2],
    pub margins: [Option<f64>; 2],
    pub font_family: Option<String>,
    pub font_points: Option<u32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub color: Option<Rgba>,
    /// The unit code (`MM`, `IN`) the drawing measures in, which a margin DiaCraft writes names when the file gave it no `Unit`; none is inches.
    pub unit: Option<String>,
}

impl HeaderFooterEdit {
    fn changes(&self, before: &PrintHeaderFooter) -> bool {
        self.text.iter().flatten().zip(before.text.iter().flatten()).any(|(a, b)| a.as_ref().is_some_and(|a| a != b))
            || self.margins.iter().zip(before.margins).any(|(a, b)| a.is_some_and(|a| a != b))
            || self.font_family.as_ref().is_some_and(|name| name != &before.font_family)
            || self.font_points.is_some_and(|points| points != before.font_points)
            || self.bold.is_some_and(|bold| bold != before.bold)
            || self.italic.is_some_and(|italic| italic != before.italic)
            || self.color.is_some_and(|color| color != before.color)
    }
}

fn name_is(el: &RawElement, name: &str, parent: Option<&RawAttrs>, root: Option<&RawAttrs>) -> bool {
    if el.name.rsplit(':').next() != Some(name) {
        return false;
    }
    let declaration = namespace_attribute(&el.name);
    let namespace = el
        .attrs
        .get(&declaration)
        .or_else(|| parent.and_then(|attrs| attrs.get(&declaration)))
        .or_else(|| root.and_then(|attrs| attrs.get(&declaration)));
    !namespace.is_some_and(is_other_namespace)
}

pub(crate) fn is_header_footer(node: &RawNode, root: Option<&RawAttrs>) -> bool {
    matches!(node, RawNode::Element(el) if name_is(el, ELEMENT, None, root))
}

fn find<'a>(node: &'a RawElement, name: &str, root: Option<&RawAttrs>) -> Option<&'a RawElement> {
    node.children.iter().find_map(|child| match child {
        RawNode::Element(el) if name_is(el, name, Some(&node.attrs), root) => Some(el),
        _ => None,
    })
}

fn text(el: &RawElement, limit: usize) -> String {
    el.children
        .iter()
        .filter_map(|child| match child {
            RawNode::Text(t) => Some(t.chars()),
            _ => None,
        })
        .flatten()
        .take(limit)
        .collect()
}

/// The child `name` of a `HeaderFooter`, made in its place of [`CHILD_ORDER`] when the element has none: before the first of its own children that comes later.
fn get_or_make<'a>(parent: &'a mut RawElement, name: &str, root: Option<&RawAttrs>) -> Option<&'a mut RawElement> {
    let found = parent.children.iter().position(|node| matches!(node, RawNode::Element(el) if name_is(el, name, Some(&parent.attrs), root)));
    let position = match found {
        Some(at) => at,
        None => {
            let rank = CHILD_ORDER.iter().position(|n| *n == name).unwrap_or(CHILD_ORDER.len());
            let later = |node: &RawNode| match node {
                RawNode::Element(el) => CHILD_ORDER.iter().skip(rank.saturating_add(1)).any(|n| name_is(el, n, Some(&parent.attrs), root)),
                _ => false,
            };
            let at = parent.children.iter().position(later).unwrap_or(parent.children.len());
            let qname = parent.name.rsplit_once(':').map_or_else(|| name.to_owned(), |(prefix, _)| format!("{prefix}:{name}"));
            parent.children.insert(at, RawNode::Element(RawElement { name: Arc::from(qname), attrs: RawAttrs::new(), children: Vec::new() }));
            at
        }
    };
    match parent.children.get_mut(position)? {
        RawNode::Element(el) => Some(el),
        _ => None,
    }
}

fn replace_text(parent: &mut RawElement, name: &str, value: &str, root: Option<&RawAttrs>) {
    if let Some(el) = get_or_make(parent, name, root) {
        let first = el.children.iter().position(|node| matches!(node, RawNode::Text(_))).unwrap_or(0);
        el.children.retain(|node| !matches!(node, RawNode::Text(_)));
        if !value.is_empty() {
            el.children.insert(first.min(el.children.len()), RawNode::Text(Arc::from(value)));
        }
    }
}

/// Writes a margin DiaCraft sets: its number in inches, which a margin always is, with the drawing's unit `unit` as `Unit`
/// unless the file gave the element a `Unit`, which then stays (it names the unit a dialog shows).
fn set_margin(parent: &mut RawElement, name: &str, inches: f64, unit: &str, root: Option<&RawAttrs>) {
    replace_text(parent, name, &inches.to_string(), root);
    if let Some(margin) = get_or_make(parent, name, root)
        && margin.attrs.get(UNIT).is_none()
    {
        margin.attrs.push(UNIT, unit);
    }
}

fn replace_attr(el: &mut RawElement, name: &str, value: &str) {
    if el.attrs.get(name).is_some() {
        el.attrs = RawAttrs::from_pairs(el.attrs.iter().map(|(key, old)| (key, if key == name { value } else { old })));
    } else {
        el.attrs.push(name, value);
    }
}

/// The index of the root's `HeaderFooter` among its kept children, made in its place when there is none.
fn header_footer_at(nodes: &mut Vec<Placed>, root: Option<&RawAttrs>) -> usize {
    if let Some(at) = nodes.iter().position(|entry| is_header_footer(&entry.node, root)) {
        return at;
    }
    let attrs = RawAttrs::from_pairs([("xmlns", MAIN_NAMESPACE)]);
    let el = RawElement { name: Arc::from(ELEMENT), attrs, children: Vec::new() };
    // The colour and font tables, the styles and the document sheet are the typed children (four, or as many as the file had: `after` counts those read).
    // The new element stands after the last of them, before the first kept element of that group that follows it; with none, last, after all four.
    let last = nodes.iter().map(|entry| entry.after).max().unwrap_or(0);
    let next = nodes.iter().position(|entry| entry.after == last && follows_header(&entry.node, root));
    let (at, after) = next.map_or((nodes.len(), last.max(4)), |at| (at, last));
    nodes.insert(at, Placed { after, node: RawNode::Element(el) });
    at
}

/// The size in points a font's `Height` says: the format stores a signed logical height, which DiaCraft reads and writes at 72 to the inch (**ours**). A
/// height of no size the model takes is none.
fn points_of_height(height: i32) -> Option<u32> {
    Some(height.unsigned_abs()).filter(|points| (1..=MAX_FONT_POINTS).contains(points))
}

/// The `Height` DiaCraft writes for a size: negative, as a character height.
fn height_of_points(points: u32) -> String {
    format!("-{points}")
}

/// Whether a kept child of the root comes after a `HeaderFooter` ([`BEFORE_HEADER`]).
fn follows_header(node: &RawNode, root: Option<&RawAttrs>) -> bool {
    match node {
        RawNode::Element(el) => !BEFORE_HEADER.iter().any(|name| name_is(el, name, None, root)),
        _ => false,
    }
}

fn root_attrs(ext: &crate::Ext<crate::OdfDoc>) -> Option<&RawAttrs> {
    ext.get()?.vsdx.0.iter().find(|(name, _)| name.as_ref() == ROOT).map(|(_, kept)| &kept.raw)
}

impl Document {
    /// Namespace declarations preserved from the document part: a foreign lookalike is not print settings.
    pub(crate) fn header_root_attrs(&self) -> Option<&RawAttrs> {
        root_attrs(&self.ext)
    }

    /// The editable settings held by the document's retained HeaderFooter element.
    pub fn print_header_footer(&self) -> PrintHeaderFooter {
        let root = self.header_root_attrs();
        let el = self.passthrough.iter().find_map(|p| match &p.node {
            RawNode::Element(el) if name_is(el, ELEMENT, None, root) => Some(el),
            _ => None,
        });
        let mut settings = PrintHeaderFooter::default();
        let Some(el) = el else { return settings };
        for (office_row, row) in SLOT_NAMES.iter().zip(&mut settings.text) {
            for (name, value) in office_row.iter().zip(row) {
                if let Some(slot) = find(el, name, root) {
                    *value = text(slot, MAX_SLOT_CHARS);
                }
            }
        }
        for (name, margin) in MARGINS.iter().zip(&mut settings.margins) {
            if let Some(value) =
                find(el, name, root).and_then(|el| text(el, 48).trim().parse::<f64>().ok()).filter(|v| (0.0..=MAX_MARGIN).contains(v))
            {
                *margin = value;
            }
        }
        if let Some(font) = find(el, FONT, root) {
            if let Some(family) = font.attrs.get("FaceName") {
                settings.font_family = family.chars().take(MAX_FACE_CHARS).collect();
            }
            if let Some(points) = font.attrs.get("Height").and_then(|raw| raw.parse::<i32>().ok()).and_then(points_of_height) {
                settings.font_points = points;
            }
            settings.bold = font.attrs.get("Weight").and_then(|v| v.parse::<i32>().ok()).is_some_and(|weight| weight >= 600);
            settings.italic = font.attrs.get("Italic").and_then(|v| v.parse::<u8>().ok()).is_some_and(|italic| italic > 0);
        }
        if let Some(color) = el.attrs.get(COLOR).and_then(Rgba::from_hex) {
            settings.color = color;
        }
        settings
    }

    /// Applies a validated edit, retaining the siblings, foreign children and untouched parts in place.
    pub fn edit_print_header_footer(&mut self, edit: &HeaderFooterEdit) -> bool {
        let before = self.print_header_footer();
        if !edit.changes(&before) {
            return false;
        }
        let root = root_attrs(&self.ext);
        let nodes = self.passthrough.nodes_mut();
        let made = !nodes.iter().any(|entry| is_header_footer(&entry.node, root));
        let position = header_footer_at(nodes, root);
        let Some(Placed { node: RawNode::Element(el), .. }) = nodes.get_mut(position) else { return false };
        let unit = edit.unit.as_deref().unwrap_or(INCHES);
        for ((names, row), old) in SLOT_NAMES.iter().zip(&edit.text).zip(&before.text) {
            for ((name, value), old) in names.iter().zip(row).zip(old) {
                if let Some(value) = value.as_deref().filter(|v| *v != old.as_str()) {
                    replace_text(el, name, value, root);
                }
            }
        }
        // A HeaderFooter DiaCraft makes holds both margins, the one not set as shown; in one read from a file, a margin
        // not set stays as read, or absent.
        for ((name, value), old) in MARGINS.iter().zip(edit.margins).zip(before.margins) {
            match value.filter(|v| *v != old) {
                Some(value) => set_margin(el, name, value, unit, root),
                None if made => set_margin(el, name, old, unit, root),
                None => {}
            }
        }
        if let Some(color) = edit.color.filter(|color| *color != before.color) {
            replace_attr(el, COLOR, &rgb_hex(color));
        }
        let family = edit.font_family.as_deref().filter(|v| *v != before.font_family);
        let points = edit.font_points.filter(|v| *v != before.font_points);
        let bold = edit.bold.filter(|v| *v != before.bold);
        let italic = edit.italic.filter(|v| *v != before.italic);
        if (family.is_some() || points.is_some() || bold.is_some() || italic.is_some())
            && let Some(font) = get_or_make(el, FONT, root)
        {
            if let Some(family) = family {
                replace_attr(font, "FaceName", family);
            }
            if let Some(points) = points {
                replace_attr(font, "Height", &height_of_points(points));
            }
            if let Some(bold) = bold {
                replace_attr(font, "Weight", if bold { "700" } else { "400" });
            }
            if let Some(italic) = italic {
                replace_attr(font, "Italic", if italic { "1" } else { "0" });
            }
        }
        true
    }
}

/// The format's RGB spelling.
pub fn rgb_hex(color: Rgba) -> String {
    format!("#{}", color.hex().to_ascii_lowercase())
}

#[cfg(kani)]
mod kani_proofs;
