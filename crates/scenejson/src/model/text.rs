//! Editable plain text and its native paragraph and character cells.
use super::{
    cells::{put, text},
    styles::{choice, number},
};
use crate::{ImportError, scene::Element, setting::Setting, work::Budget};
use diacraft_doc::{Row, Section, Shape, Text, TextPart};
use std::sync::Arc;
/// The font family number: 5 when the file leaves it out, `None` for a custom family named by a string.
fn family(e: &Element) -> Option<f64> {
    match e.font_family {
        Setting::Missing | Setting::Null => Some(5.),
        Setting::Number(n) => Some(n),
        _ => None,
    }
}
/// The font families the source editor has a number for.
const FAMILIES: [(u8, &str); 9] = [
    (1, "Virgil"),
    (2, "Helvetica"),
    (3, "Cascadia"),
    (5, "Excalifont"),
    (6, "Nunito"),
    (7, "Lilita One"),
    (8, "Comic Shanns"),
    (9, "Liberation Sans"),
    (10, "Assistant"),
];
/// The number of the family called `name`.
pub(crate) fn family_number(name: &str) -> Option<f64> {
    FAMILIES.iter().find(|(_, known)| *known == name).map(|(number, _)| f64::from(*number))
}
pub(super) fn font(e: &Element) -> Option<&'static str> {
    let wanted = family(e)?;
    FAMILIES.iter().find(|(number, _)| f64::from(*number).to_bits() == wanted.to_bits()).map(|(_, name)| *name)
}
/// The line height, in font sizes, of a text that names none: the family's own.
fn own_line_height(e: &Element) -> f64 {
    match family(e) {
        Some(2. | 7. | 9.) => 1.15,
        Some(3.) => 1.2,
        _ => 1.25,
    }
}
pub(super) fn apply(shape: &mut Shape, e: &Element, b: &mut Budget<'_>) -> Result<(), ImportError> {
    if e.kind != "text" {
        return Ok(());
    }
    let content = match (&e.original_text, &e.text) {
        (Some(original), Some(saved)) if original != saved => {
            b.note("text_wrap_approximated", &e.id)?;
            saved.as_str()
        }
        (Some(original), _) => original.as_str(),
        (_, Some(saved)) => saved.as_str(),
        _ => "",
    };
    b.model(u64::try_from(content.len()).map_err(|_| ImportError::limit())?.saturating_mul(8) + 8192)?;
    let clean = sanitize(content);
    if clean != content {
        b.note("text_sanitized", &e.id)?;
    }
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(clean))], ..Default::default() }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for g in &mut sheet.sections {
        if g.name.as_str() == "Geometry" {
            let g = Arc::make_mut(g);
            put(&mut g.cells, "NoLine", 1., None, b)?;
            put(&mut g.cells, "NoFill", 1., None, b)?;
        }
    }
    let mut chars = Section::new("Character", None);
    let mut r = Row { ix: Some(0), ..Default::default() };
    let size = number(&e.font_size, 20., 1., 10000., b)? / 96.;
    put(&mut r.cells, "Size", size, Some("PT"), b)?;
    if let Some(f) = font(e) {
        text(&mut r.cells, "Font", f, b)?;
    }
    if font(e).is_none() {
        b.note("font_substituted", &e.id)?;
    }
    let colour = sheet.cells.get("LineColor").and_then(|c| c.value.as_ref()).map(|v| v.text()).unwrap_or("#000000");
    text(&mut r.cells, "Color", colour, b)?;
    let trans = sheet.cells.get("LineColorTrans").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.);
    put(&mut r.cells, "ColorTrans", trans, None, b)?;
    chars.rows.push(Arc::new(r));
    sheet.push_section(Arc::new(chars));
    let mut paras = Section::new("Paragraph", None);
    let mut r = Row { ix: Some(0), ..Default::default() };
    let align = match choice(&e.text_align, "left", &["left", "center", "right"], b)? {
        "center" => 1.,
        "right" => 2.,
        _ => 0.,
    };
    put(&mut r.cells, "HorzAlign", align, None, b)?;
    let lh = match e.line_height {
        Setting::Null => own_line_height(e),
        _ => number(&e.line_height, own_line_height(e), 0.1, 10., b)?,
    };
    put(&mut r.cells, "SpLine", -lh, None, b)?;
    paras.rows.push(Arc::new(r));
    sheet.push_section(Arc::new(paras));
    let align = match choice(&e.vertical_align, "top", &["top", "middle", "bottom"], b)? {
        "middle" => 1.,
        "bottom" => 2.,
        _ => 0.,
    };
    put(&mut sheet.cells, "VerticalAlign", align, None, b)?;
    for n in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(&mut sheet.cells, n, 0., Some("IN"), b)?;
    }
    Ok(())
}
pub(super) fn sanitize(s: &str) -> String {
    s.chars().map(kept).collect()
}

/// The character a text keeps in place of `c`: `c` itself when a drawing file can hold it, else U+FFFD.
fn kept(c: char) -> char {
    if matches!(c, '\t' | '\n' | '\r') || c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}' { c } else { '\u{fffd}' }
}

#[cfg(kani)]
mod kani_proofs;
