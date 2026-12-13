//! What an older file writes another way, read as the source editor reads it when it loads one.
use crate::{
    ImportError,
    model::family_number,
    scene::{Corner, Element},
    setting::Setting,
    work::Budget,
};

/// Rewrite the old spellings of an element into the fields the rest of the reader takes.
pub(crate) fn upgrade(e: &mut Element, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    sharpness(e);
    font(e, budget)
}

/// `strokeSharpness` `round`, written where a newer file has a `roundness` object: type 1 on rectangles, pictures and embeds, type 2 on the rest.
fn sharpness(e: &mut Element) {
    let round = matches!(&e.sharpness, Setting::Text(s) if s == "round");
    if !round || !matches!(e.roundness, Setting::Missing | Setting::Null) {
        return;
    }
    let kind = if matches!(e.kind.as_str(), "rectangle" | "image" | "iframe" | "embeddable") { 1. } else { 2. };
    e.roundness = Setting::Object;
    e.corner = Corner { kind: Some(kind), value: None };
}

/// The `font` of an older text, such as "20px Virgil", which gives its size and family in place of `fontSize` and `fontFamily`.
/// One that does not say both is counted, and those two fields stand.
fn font(e: &mut Element, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    if e.kind != "text" {
        return Ok(());
    }
    let read = match &e.font {
        Setting::Missing | Setting::Null => return Ok(()),
        Setting::Text(font) => size_and_family(font),
        _ => None,
    };
    if let Some((size, family)) = read {
        e.font_size = Setting::Number(size);
        e.font_family = family;
    } else if !e.deleted {
        budget.note("style_defaulted", &e.id)?;
    }
    Ok(())
}

/// The pixels and the family of "<pixels>px <family>". A family the editor has no number for stays a name, as a custom family is.
fn size_and_family(font: &str) -> Option<(f64, Setting)> {
    let (pixels, name) = font.split_once("px ")?;
    let pixels = pixels.trim().parse::<f64>().ok()?;
    let name = name.trim();
    let family = family_number(name).map_or_else(|| Setting::Text(name.to_owned()), Setting::Number);
    Some((pixels, family))
}
