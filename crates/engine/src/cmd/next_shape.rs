//! The formatting the next shapes drawn take (owner ruling Q31, 2026-11-29): `document.next_format` sets it and `document.next_formatting`
//! shows it. The rules (to 3) are in `formatting/next.rs`.
//!
//! **Our rule, after the census's Undo Bold, Undo Fill Color and Undo Font Size: each press is one undo step named after the control**: the step takes the name of the one control
//! the keys given belong to (`bold` Bold, `fill` Fill Color, `size` Font Size, `align` with `left` Align Left, and the rest in [`label_of`]), `label` names it outright (a window's Increase Font
//! Size), and keys of several controls make a step named Format.

use serde_json::{Value, json};

use super::format::{look_json, shape_format_of, text_format_of};
use super::params::{optional_whole, units_per_inch};
use super::{CommandSpec, has_document, optional_text};
use crate::Session;
use crate::error::{Result, bad, failed};
use crate::formatting::{ShapeFormat, format_next_shape, next_cells, next_shape_look};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "document.next_format",
            "Format the Next Shape",
            ["Home", "Font"],
            None,
            "page: whole number, optional, the page whose theme a theme colour is picked from and whose scale a rounding is in (default: the first page that is not a background); \
                 label: text, optional, the name of the undo step (default: the name of the control the keys belong to, as Bold, Fill Color or Font Size, and Format for keys of several); \
                 font: text, optional, the name of the face; \
                 size: number, optional, the size in points, more than 0 and at most 1000; \
                 bold: boolean, optional; \
                 italic: boolean, optional; \
                 underline: boolean, optional; \
                 strike: boolean, optional; \
                 color: text, optional, the colour of the text as #RRGGBB, a colour of the page's theme as theme:accent2 (with a shade as theme:accent2:40), or default; \
                 align: text, optional, left, center, right, justify or distributed; \
                 valign: text, optional, top, middle or bottom; \
                 bullet: whole number, optional, 0 for no bullet and 1 to 7 for the marks of the table; \
                 indent: text, optional, increase or decrease, a quarter inch to the next multiple from the next shape's indent; \
                 case: text, optional, normal, all_caps, initial_caps or small_caps; \
                 direction: text, optional, ltr or rtl; \
                 vertical: boolean, optional, true to run the text down the block and false across; \
                 fill: text, optional, the fill as a colour #RRGGBB, none, a colour of the page's theme as theme:accent2, or default; \
                 line: text, optional, the line as a colour #RRGGBB, none, a theme colour as for fill, or default; \
                 weight: number, optional, the thickness of the line in points on the paper, more than 0 and at most 1000; \
                 pattern: whole number, optional, the line pattern from 0 (no line) to 23; \
                 begin_arrow: whole number, optional, the line end at the start of the line from 0 (none) to 45; \
                 end_arrow: whole number, optional, the line end at the end of the line from 0 (none) to 45; \
                 begin_arrow_size: whole number, optional, from 0 (very small) to 6 (colossal), 2 being medium; \
                 end_arrow_size: whole number, optional, from 0 (very small) to 6 (colossal), 2 being medium; \
                 begin_marker: text, optional, one of DiaCraft's line ends by its id (see shape.line_styles), not with begin_arrow; \
                 end_marker: text, optional, one of DiaCraft's line ends by its id, not with end_arrow; \
                 dash_style: text, optional, one of DiaCraft's dash styles by its id, not with pattern; \
                 rounding: number, optional, the radius that rounds the corners in inches, from 0 to 100; \
                 fill_transparency: number, optional, from 0 (opaque) to 100 (clear) percent; \
                 line_transparency: number, optional, from 0 to 100 percent; \
                 fill_pattern: whole number, optional, the fill pattern from 1 (solid) to 24; \
                 fill_background: text, optional, the colour between the marks of a pattern as #RRGGBB; \
                 line_cap: text, optional, round, flat or square; \
                 compound: text, optional, single, double, thick_thin, thin_thick or triple",
            has_document,
            next_format
        ),
        cmd!(
            query "document.next_formatting",
            "Show the Next Shape's Formatting",
            ["Home", "Font"],
            None,
            "page: whole number, optional, the page the next shape would be drawn on (default: the first page that is not a background)",
            has_document,
            next_formatting
        ),
    ]
}

/// The name of the control a key of `document.next_format` belongs to, with its value where the control is one of several that share the key.
fn label_of_key(key: &str, value: &Value) -> Option<&'static str> {
    let word = value.as_str().map(str::trim).unwrap_or_default().to_ascii_lowercase();
    Some(match key {
        "font" => "Font",
        "size" => "Font Size",
        "bold" => "Bold",
        "italic" => "Italic",
        "underline" => "Underline",
        "strike" => "Strikethrough",
        "color" => "Font Color",
        "case" => "Change Case",
        "align" => match word.as_str() {
            "left" => "Align Left",
            "center" => "Center",
            "right" => "Align Right",
            "justify" => "Justify",
            _ => "Distributed",
        },
        "valign" => match word.as_str() {
            "top" => "Align Top",
            "bottom" => "Align Bottom",
            _ => "Align Middle",
        },
        "bullet" => "Bullets",
        "indent" => {
            if word == "decrease" {
                "Decrease Indent"
            } else {
                "Increase Indent"
            }
        }
        "direction" => {
            if word == "rtl" {
                "Right-to-Left"
            } else {
                "Left-to-Right"
            }
        }
        "vertical" => "Vertical Text",
        "fill" => "Fill Color",
        "line" => "Line Color",
        "weight" => "Line Weight",
        "pattern" | "dash_style" => "Dashes",
        "begin_arrow" | "end_arrow" | "begin_arrow_size" | "end_arrow_size" | "begin_marker" | "end_marker" => "Arrows",
        "fill_transparency" | "line_transparency" => "Transparency",
        "fill_pattern" | "fill_background" => "Fill Pattern",
        "line_cap" | "compound" => "Line",
        "rounding" => "Rounding",
        _ => return None,
    })
}

/// The name of the undo step of `document.next_format` with `p`.
fn label_of(p: &Value) -> &'static str {
    let mut found: Option<&'static str> = None;
    if let Value::Object(map) = p {
        for (key, value) in map {
            let Some(label) = label_of_key(key, value) else { continue };
            match found {
                Some(seen) if seen != label => return "Format",
                _ => found = Some(label),
            }
        }
    }
    found.unwrap_or("Format")
}

/// The page `p` names, or the first page that is not a background.
fn page_of(s: &Session, p: &Value, cmd: &str) -> Result<u32> {
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    match optional_whole(p, "page", cmd)? {
        Some(page) if doc.page(page).is_some() => Ok(page),
        Some(page) => Err(bad(cmd, format!("there is no page {page}"))),
        None => doc.first_foreground_page().map(|page| page.id).ok_or_else(|| failed(cmd, "the drawing has no page")),
    }
}

/// How many cells the next shape holds: 0 where nothing was set.
fn cells_held(s: &Session) -> usize {
    s.document().map_or(0, |doc| next_cells(doc).len())
}

/// Sets what the next shapes drawn take → `{page, label, changed, cells}`: the name of the undo step, whether the drawing changed (a press that sets what the next shape has already changes
/// nothing and makes no step), and how many cells the next shape holds.
fn next_format(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document.next_format";
    let page = page_of(s, p, ID)?;
    let shape = shape_format_of(s, p, page, ID)?;
    let text = text_format_of(p, ID)?;
    if shape == ShapeFormat::default() && text.is_empty() {
        return Err(bad(
            ID,
            "nothing to format: give at least one of font, size, bold, italic, underline, strike, color, align, valign, bullet, indent, case, direction, vertical, fill, line, weight, pattern, begin_arrow, end_arrow, begin_arrow_size, end_arrow_size, begin_marker, end_marker, dash_style, rounding, fill_transparency, line_transparency, fill_pattern, fill_background, line_cap or compound",
        ));
    }
    let label = match optional_text(p, "label", ID)? {
        Some(given) => {
            diacraft_doc::check_text(given).map_err(|problem| bad(ID, format!("`label` {problem}")))?;
            given.to_owned()
        }
        None => label_of(p).to_owned(),
    };
    let follow = s.apply_theme_to_new_shapes();
    let changed = s.edit_if(&label, |doc| {
        let changed = format_next_shape(doc, page, &shape, &text, follow).map_err(|problem| problem.into_engine(ID))?;
        Ok((changed, changed))
    })?;
    Ok(json!({ "page": page, "label": label, "changed": changed, "cells": cells_held(s) }))
}

/// What the next shape drawn on a page looks like → `{page, cells, formatting}`: `formatting` holds what `shape.formatting` gives for a shape (its `id` aside), for the shape the Rectangle tool
/// would draw on the page now; `cells` is how many cells the next shape holds (0 where nothing was set). Nothing is changed and nothing is recorded.
fn next_formatting(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document.next_formatting";
    let page = page_of(s, p, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let look = next_shape_look(doc, page, s.apply_theme_to_new_shapes()).map_err(|problem| problem.into_engine(ID))?;
    let mut formatting = look_json(&look, units_per_inch(doc, page));
    if let Value::Object(map) = &mut formatting {
        map.remove("id");
    }
    Ok(json!({ "page": page, "cells": cells_held(s), "formatting": formatting }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_is_named_after_its_control() {
        assert_eq!(label_of(&json!({"bold": true})), "Bold");
        assert_eq!(label_of(&json!({"fill": "#ff0000", "page": 1})), "Fill Color");
        assert_eq!(label_of(&json!({"size": 18})), "Font Size");
        assert_eq!(label_of(&json!({"align": "left"})), "Align Left");
        assert_eq!(label_of(&json!({"valign": "bottom"})), "Align Bottom");
        assert_eq!(label_of(&json!({"indent": "decrease"})), "Decrease Indent");
        assert_eq!(label_of(&json!({"begin_arrow": 4, "begin_arrow_size": 2})), "Arrows");
        assert_eq!(label_of(&json!({"bold": true, "fill": "#ff0000"})), "Format");
        assert_eq!(label_of(&json!({})), "Format");
    }

    #[test]
    fn every_key_of_the_doc_but_page_and_label_names_a_control() {
        let spec = specs().into_iter().find(|spec| spec.id == "document.next_format").map(|spec| spec.params).unwrap_or_default();
        let keys: Vec<&str> = spec.split(';').filter_map(|entry| entry.trim().split(':').next()).collect();
        assert_eq!(keys.first().copied(), Some("page"));
        assert_eq!(keys.get(1).copied(), Some("label"));
        assert_eq!(keys.len(), 34, "{keys:?}");
        for key in keys.iter().skip(2) {
            assert!(label_of_key(key, &json!("left")).is_some(), "{key} names no control");
        }
    }
}
