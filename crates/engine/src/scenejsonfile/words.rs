//! Bounded scene import notes in the shared report and card.
use diacraft_scenejson::Report;
use diacraft_sort::SharedSort as _;

use crate::import::{CASES_KEPT, Imported, MAX_NOTES, Note};

/// The classes in the order their notes are said, most important first, as draw.io's `SAYS` is its order: what was left out, then what was drawn without something, then what was
/// approximated. The names are the class without the reader's `scenejson_` prefix. A class this table does not name is said after every class of it, in the report's order.
const ORDER: &[&str] = &[
    "element_dropped",
    "elements_missing",
    "image_unavailable",
    "stroke_dropped",
    "link_dropped",
    "binding_unresolved",
    "frame_membership_unresolved",
    "label_detached",
    "label_owner_conflict",
    "label_inconsistent",
    "id_repaired",
    "size_repaired",
    "path_repaired",
    "geometry_defaulted",
    "degenerate_shape",
    "group_flattened",
    "label_position_clamped",
    "image_mime_mismatch",
    "style_defaulted",
    "text_sanitized",
    "font_substituted",
    "text_wrap_approximated",
    "sketch_approximated",
    "fill_approximated",
    "frame_clipping_approximated",
    "frame_coupling_approximated",
    "page_background_approximated",
    "image_opacity_approximated",
    "image_crop_approximated",
    "freehand_approximated",
    "pressure_approximated",
    "label_approximated",
    "binding_approximated",
    "curve_approximated",
    "corner_approximated",
    "arrow_approximated",
    "element_approximated",
    "sticky_approximated",
];

/// Where a class stands in the order of the notes: its place in the table, and after every class of it a class the table does not have.
fn rank(class: &str) -> usize {
    let class = class.strip_prefix("scenejson_").unwrap_or(class);
    ORDER.iter().position(|name| *name == class).unwrap_or(ORDER.len())
}

pub(super) fn from_report(name: &str, r: &Report) -> Imported {
    let mut notes: Vec<Note> = r
        .notes
        .iter()
        .map(|(class, n)| Note {
            class: class.clone(),
            count: n.count,
            cases: n.cases.iter().take(CASES_KEPT).cloned().collect(),
            libraries: Vec::new(),
        })
        .collect();
    // The order of the notes, before the most the field holds is kept, so that a class that matters is never cut in favour of one that does not.
    notes.shared_sort_by(|a, b| rank(&a.class).cmp(&rank(&b.class)));
    notes.truncate(MAX_NOTES);
    Imported { name: crate::shown(name, 64), notes, routed: 0, left_unrouted: 0 }
}
pub(crate) fn sentence(n: &Note) -> Option<String> {
    // What follows a count of one, and what follows any other count.
    let (one, more) = match n.class.strip_prefix("scenejson_")? {
        "sketch_approximated" => ("sketch appearance drawn with clean geometry", "sketch appearances drawn with clean geometry"),
        "fill_approximated" => ("patterned fill drawn with a solid background colour", "patterned fills drawn with a solid background colour"),
        "style_defaulted" => ("invalid appearance value replaced with the default", "invalid appearance values replaced with defaults"),
        "font_substituted" => ("text element using a fallback font", "text elements using a fallback font"),
        "text_wrap_approximated" => ("text element keeping the saved line breaks", "text elements keeping the saved line breaks"),
        "text_sanitized" => ("text element with invalid control characters replaced", "text elements with invalid control characters replaced"),
        "link_dropped" => ("link with an unsupported address left out", "links with unsupported addresses left out"),
        "degenerate_shape" => ("zero-sized closed shape given a minimum size", "zero-sized closed shapes given a minimum size"),
        "group_flattened" => (
            "group with conflicting or interleaved membership left ungrouped to preserve drawing order",
            "groups with conflicting or interleaved membership left ungrouped to preserve drawing order",
        ),
        "frame_clipping_approximated" => (
            "frame kept as an editable named boundary; contents outside it remain visible",
            "frames kept as editable named boundaries; contents outside them remain visible",
        ),
        // Counted once for a frame, however many members it has.
        "frame_coupling_approximated" => (
            "frame's memberships left separate to preserve existing groups and drawing order",
            "frame memberships left separate to preserve existing groups and drawing order",
        ),
        "frame_membership_unresolved" => {
            ("element kept without a frame because the named frame is missing", "elements kept without a frame because the named frame is missing")
        }
        "page_background_approximated" => (
            "transparent page background using the normal paper and export settings",
            "transparent page backgrounds using the normal paper and export settings",
        ),
        "image_opacity_approximated" => (
            "picture keeping embedded alpha; separate picture opacity is not applied",
            "pictures keeping embedded alpha; separate picture opacity is not applied",
        ),
        "image_unavailable" => (
            "image shown as an editable placeholder because embedded pixels are missing or unsupported",
            "images shown as editable placeholders because embedded pixels are missing or unsupported",
        ),
        "image_mime_mismatch" => (
            "embedded image identified by its actual bytes instead of its MIME label",
            "embedded images identified by their actual bytes instead of their MIME label",
        ),
        "image_crop_approximated" => ("cropped image shown whole inside its saved frame", "cropped images shown whole inside their saved frame"),
        "freehand_approximated" => ("freehand stroke drawn as an editable clean path", "freehand strokes drawn as editable clean paths"),
        "pressure_approximated" => ("pressure-sensitive stroke drawn at a fixed width", "pressure-sensitive strokes drawn at a fixed width"),
        "label_approximated" => (
            "editable label following its owner with native geometry; text layout may differ",
            "editable labels following their owners with native geometry; text layout may differ",
        ),
        "label_detached" => (
            "label kept as free text because its owner has no usable geometry",
            "labels kept as free text because their owners have no usable geometry",
        ),
        "label_inconsistent" => (
            "stale reverse label reference ignored in favour of the text owner",
            "stale reverse label references ignored in favour of the text owner",
        ),
        "binding_approximated" => (
            "endpoint attached with a native connection point; binding movement may differ",
            "endpoints attached with native connection points; binding movement may differ",
        ),
        "binding_unresolved" => {
            ("endpoint left free because its target could not be attached", "endpoints left free because their targets could not be attached")
        }
        "curve_approximated" => (
            "curved route drawn through its saved points as straight segments",
            "curved routes drawn through their saved points as straight segments",
        ),
        // Counted once for a shape, which has several corners.
        "corner_approximated" => ("shape's rounded corners drawn as circular arcs", "rounded corners drawn as circular arcs"),
        "arrow_approximated" => ("line end drawn with a native substitute", "line ends drawn with a native substitute"),
        "element_approximated" => ("embedded element shown as a labelled rectangle", "embedded elements shown as labelled rectangles"),
        "sticky_approximated" => (
            "sticky note drawn as a filled rectangle; its label stays free text",
            "sticky notes drawn as filled rectangles; their labels stay free text",
        ),
        "element_dropped" => ("element of an unknown type left out", "elements of an unknown type left out"),
        "elements_missing" => ("scene with no elements opened as an empty drawing", "scenes with no elements opened as an empty drawing"),
        "id_repaired" => {
            ("element given a new id because its own was missing or repeated", "elements given a new id because theirs was missing or repeated")
        }
        "geometry_defaulted" => ("element with a missing position or size set to 0", "elements with a missing position or size set to 0"),
        "size_repaired" => ("element with a negative size turned positive", "elements with a negative size turned positive"),
        "path_repaired" => (
            "line or arrow with fewer than two points given two default points",
            "lines and arrows with fewer than two points given two default points",
        ),
        "stroke_dropped" => ("freehand stroke with no points left out", "freehand strokes with no points left out"),
        "label_position_clamped" => ("label position held within 0 to 1", "label positions held within 0 to 1"),
        "label_owner_conflict" => {
            ("label listed by two shapes kept with the shape it names", "labels listed by two shapes kept with the shape they name")
        }
        _ => return None,
    };
    Some(format!("{} {}.", n.count, if n.count == 1 { one } else { more }))
}
