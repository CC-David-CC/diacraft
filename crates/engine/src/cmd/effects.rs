//! Gradients, shadows and Quick Styles: `shape.gradient`, `shape.shadow`, `shape.quick_style` and `shape.quick_styles`, and the hand-drawn sketch of single
//! shapes: `shape.sketch`.
//!
//! The commands check their parameters and turn them into the types of [`crate::formatting`], which writes the cells (`formatting/effects.rs`, `quick.rs`). The
//! fill's and line's transparency, the pattern fill, the line cap and the compound line are parameters of `shape.format`, in `cmd/format.rs`. A shadow's lengths are
//! points on the paper and its angle degrees clockwise from the right, as the cells' words and the Format Shape pane's fields are. The window has no control
//! for the sketch of one shape: the ShapeSheet and `shape.sketch` are how it is set (`formatting/sketch.rs`).

use serde_json::{Value, json};

use super::params::{optional_whole, page_for, required_ids};
use super::{CommandSpec, has_document, optional_text};
use crate::Session;
use crate::error::{Result, bad, failed, shown};
use crate::formatting::{
    FxLook, GradientFormat, GradientKind, GradientLook, GradientTarget, MAX_GRADIENT_STOPS, QuickStyle, QuickTile, Rgb, SKETCH_MAX_AMOUNT,
    SKETCH_MAX_SEED, ShadowFormat, ShadowLook, SketchFormat, SketchFromStyle, SketchHeld, SketchLook, StopFormat, StopLook, THEME_NUMBER_CELLS,
    THEME_NUMBER_MAX, ThemeLink, ThemedEffect, format_gradient, format_quick_style, format_shadow, format_sketch, quick_tiles, shadow_preset,
};

/// The words of `LineCap` (what files draw, whatever MS-VSDX names them), in the order of the cell's numbers.
pub(super) const CAPS: [&str; 3] = ["round", "flat", "square"];
/// The words of `CompoundType`, in the order of the cell's numbers.
pub(super) const COMPOUNDS: [&str; 5] = ["single", "double", "thick_thin", "thin_thick", "triple"];

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.gradient",
            "Gradient Fill",
            ["Home", "Shape Styles"],
            None,
            "ids: array of whole numbers, the shapes to give the gradient (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why, a call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes); \
             target: text, optional, fill (the default) or line: which of the two gradients is set; \
             on: boolean, optional, false to turn the gradient off (its stops stay) and anything else given turns it on; \
             kind: text, optional, linear, radial, rectangular or path: the layout, and with it origin; \
             origin: text, optional, where a radial or rectangular gradient starts: center (the default), top_left, top_right, bottom_left or bottom_right, and for a radial one also top or bottom; \
             direction: whole number, optional, from 0 to 13: the layout and its origin as the cell FillGradientDir holds them (0 linear, 1 to 7 radial, 8 to 12 rectangular, 13 along the path), which kind and origin name; \
             angle: number, optional, degrees clockwise from the right as seen on the page, for a linear gradient (90 runs from the top to the bottom); \
             rotate_with_shape: boolean, optional, whether a fill's gradient turns with the shape (the default of a shape is true); \
             stops: array, optional, from 2 to 10 objects {position: number from 0 to 1, color: text #RRGGBB, transparency: number from 0 to 100, optional, 0 by default}, which replace the stops the shape has \
             (turned on with none given the shape keeps its own, or gets two: its colour and a lighter one)",
            has_document,
            shape_gradient
        ),
        cmd!(
            "shape.shadow",
            "Shadow",
            ["Home", "Shape Styles"],
            None,
            "ids: array of whole numbers, the shapes to give the shadow (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why, a call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes); \
             on: boolean, optional, false to take the shadow away (written on the shape even where it shows none) and anything else given turns it on; \
             preset: text, optional, a shadow to start from: none, bottom_right, bottom, bottom_left, right, center, left, top_right, top or top_left (the settings below replace the preset's); \
             color: text, optional, the colour of the shadow as #RRGGBB (black for a shadow that was off); \
             transparency: number, optional, from 0 (opaque) to 100 (clear), 60 for a shadow that was off; \
             size: number, optional, the size of the shadow in percent of the shape, from 0 to 200 (a number outside is held to the range), 100 for a shadow that was off; \
             blur: number, optional, in points on the paper from 0 to 100 (a number outside is held to the range), 4 for a shadow that was off; \
             angle: number, optional, degrees clockwise from the right as seen on the page (90 is straight down), 45 for a shadow that was off; \
             distance: number, optional, in points on the paper from 0 to 1000, 4 for a shadow that was off; \
             theme: object, optional, {cells, quick} as shape.formatting gives it in shadow_theme, how a shadow follows the theme, as the Format Painter passes it on: cells names the cells of the shadow that are the call THEMEVAL() \
             (ShdwForegnd, ShdwForegndTrans, ShdwPattern, ShapeShdwType, ShapeShdwOffsetX, ShapeShdwOffsetY, ShapeShdwScaleFactor, ShapeShdwBlur) and quick the whole numbers the call reads on the shape \
             (QuickStyleEffectsMatrix, QuickStyleShadowColor and the scheme cells such as ThemeIndex, from 0 to 65535). A cell named that the shape reads the theme in already is left as it is, one the shape holds a value in where its master or a style calls the theme is taken out so that it reads the call, and any other is written as the call. A number is written where the shape holds another, \
             and a setting given beside them for a cell named is not written to it. Turns the shadow on, and not together with on false or the preset none",
            has_document,
            shape_shadow
        ),
        cmd!(
            "shape.sketch",
            "Sketch",
            ["Home", "Shape Styles"],
            None,
            "ids: array of whole numbers, the shapes to give the hand-drawn sketch (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why, a call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes); \
             on: boolean, optional, false to turn the sketch off (only SketchEnabled is written, so the shape keeps its other settings) and anything else given turns it on; \
             amount: whole number, optional, the points of each segment that are moved, from 0 to 25 (a number outside is held to the range), 5 for a shape that holds none of its own; \
             line: number, optional, how far the points of the line move, in percent of the step between them from 0 to 100 (held to the range), 20 for a shape that holds none of its own; \
             fill: number, optional, the same for the outline of the fill, 20 for a shape that holds none of its own; \
             weight: number, optional, what the line is widened by, in points from 0 to 50 (held to the range), 0 for a shape that holds none of its own; \
             seed: whole number, optional, from 0 to 65535 (held to the range), which of the sketches is drawn, made from the ids of the page and the shape for a shape that holds none of its own or a 0; \
             new_seed: boolean, optional, true for the next seed after the one the shape holds, not together with seed; \
             only: boolean, optional, true to write only the cells of the settings given, with no default, as the Format Painter does. It writes no seed either, except with on true, which keeps the seed the shape holds and gives the first seed to a shape that holds none; \
             theme: object, optional, {cells, quick} as shape.formatting gives it in effects_theme.sketch, how the four amounts follow the theme, as the Format Painter passes them on: cells names the cells that are the call THEMEVAL() \
             (SketchAmount, SketchLineChange, SketchFillChange, SketchLineWeight) and quick the whole numbers the call reads on the shape \
             (QuickStyleEffectsMatrix, QuickStyleShadowColor and the scheme cells such as ThemeIndex, from 0 to 65535). A cell named that the shape reads the theme in already is left as it is, one the shape holds a value in where its master or a style calls the theme is taken out so that it reads the call, and any other is written as the call. \
             A number is written where the shape holds another, and a setting given beside them for a cell named is not written to it. Not together with on false; \
             from_style: array of text, optional, of amount, line, fill and weight, the settings given that come from a style of the shape they were read from, as the Format Painter sends them: \
             each is written only where the shape holds a value of its own there, or its master or styles give it another one",
            has_document,
            shape_sketch
        ),
        cmd!(
            "shape.quick_style",
            "Quick Styles",
            ["Home", "Shape Styles"],
            None,
            "ids: array of whole numbers, the shapes to put the style on (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why, a call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes); \
             row: whole number, optional, from 1 to 6: the row of the Theme Styles in the gallery, with column; \
             column: whole number, optional, from 1 to 7: the column of the Theme Styles, with row; \
             variant: whole number, optional, from 0 to 3: one of the four Variant Styles instead of row and column",
            has_document,
            shape_quick_style
        ),
        cmd!(
            query "shape.quick_styles",
            "Show Quick Styles",
            ["Home", "Shape Styles"],
            None,
            "ids: array of whole numbers, the shapes the styles are for (the first shape inside the first one named gives the look of every tile); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            shape_quick_styles
        ),
    ]
}

/// The number `p` gives for `key`, if it gives one: finite.
pub(super) fn optional_number(p: &Value, key: &str, cmd: &str) -> Result<Option<f64>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() => Ok(Some(n)),
            _ => Err(bad(cmd, format!("`{key}` must be a number"))),
        },
    }
}

/// A number in `from` to `to` (both included), if `p` gives one.
fn optional_in(p: &Value, key: &str, from: f64, to: f64, unit: &str, cmd: &str) -> Result<Option<f64>> {
    match optional_number(p, key, cmd)? {
        Some(n) if (from..=to).contains(&n) => Ok(Some(n)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be from {from} to {to}{unit}"))),
        None => Ok(None),
    }
}

/// The truth `p` gives for `key`, if it gives one.
pub(super) fn optional_bool(p: &Value, key: &str, cmd: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// A colour as `#RRGGBB`, if `p` gives one.
pub(super) fn optional_colour(p: &Value, key: &str, cmd: &str) -> Result<Option<Rgb>> {
    let Some(text) = optional_text(p, key, cmd)? else { return Ok(None) };
    Rgb::parse(text).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a colour like #3C78D8; not `{}`", shown(text))))
}

fn hex(c: Rgb) -> String {
    c.hex()
}

pub(super) fn target_page(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    page_for(doc, named, ids, cmd)
}

// ---- shape.gradient ----------------------------------------------------------------------------------------------------------------

/// The stops `p` gives: two to ten objects.
fn stops_of(p: &Value, cmd: &str) -> Result<Option<Vec<StopFormat>>> {
    let Some(value) = p.get("stops").filter(|v| !v.is_null()) else { return Ok(None) };
    let Some(list) = value.as_array() else { return Err(bad(cmd, "`stops` must be an array of {position, color, transparency}")) };
    if !(2..=MAX_GRADIENT_STOPS).contains(&list.len()) {
        return Err(bad(cmd, format!("`stops` must hold from 2 to {MAX_GRADIENT_STOPS} stops, not {}", list.len())));
    }
    let mut out = Vec::with_capacity(list.len());
    for (n, item) in list.iter().enumerate() {
        let at = |what: &str| format!("stop {n}: `{what}`");
        let position = item.get("position").and_then(Value::as_f64).filter(|v| (0.0..=1.0).contains(v));
        let position = position.ok_or_else(|| bad(cmd, format!("{} must be a number from 0 to 1", at("position"))))?;
        let colour = item.get("color").and_then(Value::as_str).and_then(Rgb::parse);
        let colour = colour.ok_or_else(|| bad(cmd, format!("{} must be a colour like #3C78D8", at("color"))))?;
        let transparency = match item.get("transparency") {
            None | Some(Value::Null) => 0.0,
            Some(v) => v
                .as_f64()
                .filter(|v| (0.0..=100.0).contains(v))
                .ok_or_else(|| bad(cmd, format!("{} must be a number from 0 to 100", at("transparency"))))?,
        };
        out.push(StopFormat { position, colour, transparency });
    }
    Ok(Some(out))
}

/// Sets a fill's or a line's gradient → `{page, target, formatted}`.
fn shape_gradient(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.gradient";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let target = match optional_text(p, "target", ID)? {
        None => GradientTarget::Fill,
        Some(word) => GradientTarget::from_word(word).ok_or_else(|| bad(ID, format!("`target` must be fill or line; not `{}`", shown(word))))?,
    };
    let kind = match optional_text(p, "kind", ID)? {
        None => None,
        Some(word) => Some(
            GradientKind::from_word(word)
                .ok_or_else(|| bad(ID, format!("`kind` must be linear, radial, rectangular or path; not `{}`", shown(word))))?,
        ),
    };
    let origin = optional_text(p, "origin", ID)?;
    let direction = match optional_whole(p, "direction", ID)? {
        None => None,
        Some(n) if n <= 13 => Some(n as u8),
        Some(_) => return Err(bad(ID, "`direction` must be a whole number from 0 to 13")),
    };
    if direction.is_some() && (kind.is_some() || origin.is_some()) {
        return Err(bad(ID, "give `direction`, or `kind` with `origin`, and not both"));
    }
    let dir = match (direction, kind, origin) {
        (Some(d), _, _) => Some(d),
        (None, Some(kind), origin) => Some(kind.dir_at(origin.unwrap_or("center")).ok_or_else(|| {
            bad(ID, format!("a {} gradient has no origin `{}`: see `origin` for the places it has", kind.word(), shown(origin.unwrap_or(""))))
        })?),
        (None, None, Some(_)) => return Err(bad(ID, "`origin` needs a `kind`: linear, radial, rectangular or path")),
        (None, None, None) => None,
    };
    let format = GradientFormat {
        on: optional_bool(p, "on", ID)?,
        dir,
        angle: optional_number(p, "angle", ID)?,
        rotate_with_shape: optional_bool(p, "rotate_with_shape", ID)?,
        stops: stops_of(p, ID)?,
    };
    if format.is_empty() {
        return Err(bad(ID, "nothing to set: give at least one of on, kind, direction, angle, rotate_with_shape or stops"));
    }
    if let Some(angle) = format.angle
        && angle.abs() > 360_000.0
    {
        return Err(bad(ID, "`angle` must be from -360000 to 360000 degrees"));
    }
    // A shape with LockFormat is passed over and listed, and a call every shape of which has it is refused.
    let (ids, passed) = super::protect::formattable(s, page, &ids, ID)?;
    let mut out = s.edit_if("Gradient", |doc| {
        let formatted = format_gradient(doc, page, &ids, target, &format).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "target": target.word(), "formatted": formatted }), formatted > 0))
    })?;
    super::protect::note(&passed, "formatted", &mut out);
    Ok(out)
}

// ---- shape.shadow ------------------------------------------------------------------------------------------------------------------

/// Sets a shadow → `{page, formatted}`.
fn shape_shadow(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.shadow";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let mut format = match optional_text(p, "preset", ID)? {
        None => ShadowFormat::default(),
        Some(word) => shadow_preset(word).ok_or_else(|| {
            bad(
                ID,
                format!(
                    "`preset` must be none, bottom_right, bottom, bottom_left, right, center, left, top_right, top or top_left; not `{}`",
                    shown(word)
                ),
            )
        })?,
    };
    let (size_from, size_to) = crate::formatting::SHADOW_SIZE_RANGE;
    let max = crate::formatting::SHADOW_MAX_POINTS;
    if let Some(on) = optional_bool(p, "on", ID)? {
        format.on = Some(on);
    }
    if let Some(c) = optional_colour(p, "color", ID)? {
        format.colour = Some(c);
    }
    if let Some(t) = optional_in(p, "transparency", 0.0, 100.0, " percent", ID)? {
        format.transparency = Some(t);
    }
    // The size and the blur are held to their documented ranges.
    if let Some(n) = optional_number(p, "size", ID)? {
        format.size = Some(n.clamp(size_from, size_to));
    }
    if let Some(n) = optional_number(p, "blur", ID)? {
        format.blur = Some(n.clamp(0.0, crate::formatting::SHADOW_MAX_BLUR_POINTS));
    }
    if let Some(n) = optional_in(p, "angle", -360_000.0, 360_000.0, " degrees", ID)? {
        format.angle = Some(n);
    }
    if let Some(n) = optional_in(p, "distance", 0.0, max, " points", ID)? {
        format.distance = Some(n);
    }
    format.theme = theme_param(p, ID, ThemedEffect::Shadow)?;
    if format.theme.is_some() && format.on == Some(false) {
        return Err(bad(ID, "`theme` is for a shadow that is on: it cannot be given with `on` false or the preset none"));
    }
    if format.is_empty() {
        return Err(bad(ID, "nothing to set: give at least one of on, preset, color, transparency, size, blur, angle, distance or theme"));
    }
    // A shape with LockFormat is passed over and listed, and a call every shape of which has it is refused.
    let (ids, passed) = super::protect::formattable(s, page, &ids, ID)?;
    let mut out = s.edit_if("Shadow", |doc| {
        let formatted = format_shadow(doc, page, &ids, &format).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "formatted": formatted }), formatted > 0))
    })?;
    super::protect::note(&passed, "formatted", &mut out);
    Ok(out)
}

/// The most cells and numbers a `theme` names: an effect has at most eight cells and the theme's call reads ten numbers.
const MAX_THEME_ENTRIES: usize = 16;

/// A whole number from 0 to [`THEME_NUMBER_MAX`] that `v` is.
fn theme_number(v: &Value) -> Option<u32> {
    let n = v.as_u64().or_else(|| v.as_f64().filter(|n| n.fract() == 0.0 && *n >= 0.0).map(|n| n as u64))?;
    u32::try_from(n).ok().filter(|n| *n <= THEME_NUMBER_MAX)
}

/// The `theme` a call gives: how the cells of `effect` follow the theme, checked against the cells the effect can link and the numbers the theme's call reads.
/// `None` where none is given or it names nothing.
pub(super) fn theme_param(p: &Value, cmd: &str, effect: ThemedEffect) -> Result<Option<ThemeLink>> {
    let Some(value) = p.get("theme").filter(|v| !v.is_null()) else { return Ok(None) };
    let Some(map) = value.as_object() else {
        let place = match effect {
            ThemedEffect::Shadow => "shadow_theme".to_owned(),
            other => format!("effects_theme.{}", other.key()),
        };
        return Err(bad(cmd, format!("`theme` must be an object {{cells, quick}}, as shape.formatting gives {place}")));
    };
    if let Some(key) = map.keys().find(|key| !matches!(key.as_str(), "cells" | "quick")) {
        return Err(bad(cmd, format!("`theme` holds cells and quick, not `{}`", shown(key))));
    }
    let (cells_of, words) = (effect.cells(), effect.words());
    let mut named: Vec<&str> = Vec::new();
    match map.get("cells") {
        None | Some(Value::Null) => {}
        Some(Value::Array(list)) if list.len() <= MAX_THEME_ENTRIES => {
            for item in list {
                let word = item.as_str().unwrap_or("");
                let cell = cells_of.iter().find(|cell| **cell == word).ok_or_else(|| {
                    bad(
                        cmd,
                        format!("`theme` cells names `{}`, which is no cell of the {words} the theme answers: {}", shown(word), cells_of.join(", ")),
                    )
                })?;
                named.push(*cell);
            }
        }
        Some(_) => return Err(bad(cmd, format!("`theme` cells must be an array of at most {MAX_THEME_ENTRIES} cell names of the {words}"))),
    }
    let mut numbers: Vec<(&'static str, u32)> = Vec::new();
    match map.get("quick") {
        None | Some(Value::Null) => {}
        Some(Value::Object(list)) if list.len() <= MAX_THEME_ENTRIES => {
            for (name, item) in list {
                let cell = THEME_NUMBER_CELLS.iter().find(|cell| **cell == name.as_str()).ok_or_else(|| {
                    bad(
                        cmd,
                        format!("`theme` quick names `{}`, which the theme's call does not read: {}", shown(name), THEME_NUMBER_CELLS.join(", ")),
                    )
                })?;
                let number = theme_number(item)
                    .ok_or_else(|| bad(cmd, format!("`theme` quick `{cell}` must be a whole number from 0 to {THEME_NUMBER_MAX}")))?;
                numbers.push((*cell, number));
            }
        }
        Some(_) => return Err(bad(cmd, format!("`theme` quick must be an object of at most {MAX_THEME_ENTRIES} numbers, by the name of the cell"))),
    }
    // In the order of the cells' own lists, each once.
    let cells: Vec<&'static str> = cells_of.iter().copied().filter(|cell| named.contains(cell)).collect();
    let quick: Vec<(&'static str, u32)> =
        THEME_NUMBER_CELLS.iter().copied().filter_map(|cell| numbers.iter().find(|(name, _)| *name == cell).copied()).collect();
    let link = ThemeLink { cells, quick };
    Ok((!link.is_empty()).then_some(link))
}

// ---- shape.sketch ------------------------------------------------------------------------------------------------------------------

/// A whole number `p` gives for `key`, if it gives one. It may lie outside `0` to `most`: the sketch's numbers are held to their ranges, not refused.
fn optional_counted(p: &Value, key: &str, most: f64, cmd: &str) -> Result<Option<f64>> {
    match optional_number(p, key, cmd)? {
        Some(n) if n.fract() != 0.0 => Err(bad(cmd, format!("`{key}` must be a whole number from 0 to {most}"))),
        other => Ok(other),
    }
}

/// The amounts `from_style` names: those the call gives that come from a style.
fn from_style_param(p: &Value, cmd: &str) -> Result<SketchFromStyle> {
    let mut out = SketchFromStyle::default();
    let Some(value) = p.get("from_style").filter(|v| !v.is_null()) else { return Ok(out) };
    let refused = || bad(cmd, "`from_style` must be an array of at most 4 of the settings amount, line, fill and weight");
    for item in value.as_array().filter(|list| list.len() <= 4).ok_or_else(refused)? {
        match item.as_str() {
            Some("amount") => out.amount = true,
            Some("line") => out.line = true,
            Some("fill") => out.fill = true,
            Some("weight") => out.weight = true,
            _ => return Err(refused()),
        }
    }
    Ok(out)
}

/// Sets the hand-drawn sketch of shapes → `{page, formatted, changed}`.
fn shape_sketch(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.sketch";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let format = SketchFormat {
        on: optional_bool(p, "on", ID)?,
        amount: optional_counted(p, "amount", SKETCH_MAX_AMOUNT, ID)?,
        line: optional_number(p, "line", ID)?,
        fill: optional_number(p, "fill", ID)?,
        weight: optional_number(p, "weight", ID)?,
        seed: optional_counted(p, "seed", SKETCH_MAX_SEED, ID)?,
        new_seed: optional_bool(p, "new_seed", ID)?.unwrap_or(false),
        only: optional_bool(p, "only", ID)?.unwrap_or(false),
        theme: theme_param(p, ID, ThemedEffect::Sketch)?,
        from_style: from_style_param(p, ID)?,
    };
    if format.seed.is_some() && format.new_seed {
        return Err(bad(ID, "give `seed` or `new_seed`, and not both"));
    }
    if format.theme.is_some() && format.on == Some(false) {
        return Err(bad(ID, "`theme` is for a sketch that is on: it cannot be given with `on` false"));
    }
    let settings = [format.amount, format.line, format.fill, format.weight, format.seed];
    if format.on.is_none() && !format.new_seed && format.theme.is_none() && settings.iter().all(Option::is_none) {
        return Err(bad(ID, "nothing to set: give at least one of on, amount, line, fill, weight, seed, new_seed or theme"));
    }
    // A shape with LockFormat is passed over and listed, and a call every shape of which has it is refused.
    let (ids, passed) = super::protect::formattable(s, page, &ids, ID)?;
    let mut out = s.edit_if("Sketch", |doc| {
        let changed = format_sketch(doc, page, &ids, &format).map_err(|problem| problem.into_engine(ID))?;
        let any = !changed.is_empty();
        Ok((json!({ "page": page, "formatted": changed.len(), "changed": changed }), any))
    })?;
    super::protect::note(&passed, "formatted", &mut out);
    Ok(out)
}

// ---- Quick Styles ------------------------------------------------------------------------------------------------------------------

/// Puts a Quick Style on shapes → `{page, formatted, matrix, colour}`.
fn shape_quick_style(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.quick_style";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let (row, column, variant) = (optional_whole(p, "row", ID)?, optional_whole(p, "column", ID)?, optional_whole(p, "variant", ID)?);
    let style = match (row, column, variant) {
        (Some(row), Some(column), None) => {
            QuickStyle::at(row, column).ok_or_else(|| bad(ID, "`row` must be from 1 to 6 and `column` from 1 to 7"))?
        }
        (None, None, Some(variant)) => QuickStyle::variant(variant).ok_or_else(|| bad(ID, "`variant` must be from 0 to 3"))?,
        (None, None, None) => return Err(bad(ID, "give `row` and `column` (a Theme Style), or `variant` (a Variant Style)")),
        (_, _, Some(_)) => return Err(bad(ID, "give `row` and `column`, or `variant`, and not both")),
        _ => return Err(bad(ID, "`row` and `column` go together: give both or neither")),
    };
    // A shape with LockFormat is passed over and listed, and a call every shape of which has it is refused.
    let (ids, passed) = super::protect::formattable(s, page, &ids, ID)?;
    let mut out = s.edit_if("Quick Style", |doc| {
        let formatted = format_quick_style(doc, page, &ids, style).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "formatted": formatted, "matrix": style.matrix, "colour": style.colour }), formatted > 0))
    })?;
    super::protect::note(&passed, "formatted", &mut out);
    Ok(out)
}

fn stop_json(stop: &StopLook) -> Value {
    json!({ "position": stop.position, "color": hex(stop.colour), "transparency": stop.transparency })
}

/// A gradient as the replies hold it.
pub(super) fn gradient_json(g: &GradientLook) -> Value {
    let kind = GradientKind::of_dir(g.dir);
    json!({
        "direction": g.dir,
        "kind": kind.word(),
        "origin": GradientKind::origin_of(g.dir),
        "angle": g.angle,
        "rotate_with_shape": g.rotate_with_shape,
        "stops": g.stops.iter().map(stop_json).collect::<Vec<_>>(),
    })
}

/// A shadow as the replies hold it.
pub(super) fn shadow_json(s: &ShadowLook) -> Value {
    json!({
        "color": hex(s.colour),
        "transparency": s.transparency,
        "size": s.size,
        "blur": s.blur,
        "angle": s.angle,
        "distance": s.distance,
        "kind": s.kind,
    })
}

/// A sketch a shape shows, as the replies hold it: the changes in percent, the weight in points.
fn sketch_json(s: &SketchLook) -> Value {
    json!({ "on": true, "amount": s.amount, "line": s.line, "fill": s.fill, "weight": s.weight, "seed": s.seed })
}

/// The sketch cells a shape holds itself or through its master, by the keys `shape.sketch` takes; `None` when it holds none.
fn held_json(held: &SketchHeld) -> Option<Value> {
    let numbers = [("amount", held.amount), ("line", held.line), ("fill", held.fill), ("weight", held.weight), ("seed", held.seed)];
    let mut out: serde_json::Map<String, Value> = numbers.into_iter().filter_map(|(key, value)| value.map(|v| (key.to_owned(), json!(v)))).collect();
    if let Some(on) = held.on {
        out.insert("on".to_owned(), json!(on));
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

/// How an effect follows the theme as the replies hold it: the cells that call `THEMEVAL()` and the numbers the call reads, which the effect's command takes as `theme`.
fn theme_json(link: &ThemeLink) -> Value {
    let quick: serde_json::Map<String, Value> = link.quick.iter().map(|(name, number)| ((*name).to_owned(), json!(number))).collect();
    json!({ "cells": link.cells, "quick": quick })
}

/// The fill's and line's transparency, pattern, gradients, cap, compound line, shadow and sketch, the keys `shape.formatting` adds to a shape's entry.
pub(super) fn fx_json(fx: &FxLook) -> Vec<(&'static str, Value)> {
    let mut out = vec![
        ("fill_pattern", json!(fx.fill_pattern)),
        ("fill_transparency", json!(fx.fill_transparency)),
        ("fill_background", fx.fill_background.map_or(Value::Null, |c| json!(hex(c)))),
        ("line_transparency", json!(fx.line_transparency)),
        ("line_cap", json!(CAPS.get(usize::from(fx.line_cap)).copied().unwrap_or("round"))),
        ("compound", json!(COMPOUNDS.get(usize::from(fx.compound)).copied().unwrap_or("single"))),
        ("gradient", fx.gradient.as_ref().map_or(Value::Null, gradient_json)),
        ("line_gradient", fx.line_gradient.as_ref().map_or(Value::Null, gradient_json)),
        ("shadow", fx.shadow.as_ref().map_or(Value::Null, shadow_json)),
        ("sketch", fx.sketch.as_ref().map_or(Value::Null, sketch_json)),
    ];
    // Said only where the shape holds a cell of the six itself or through its master: what the Format Painter copies.
    out.extend(held_json(&fx.sketch_held).map(|held| ("sketch_held", held)));
    // Said only of a shadow that takes a cell from the theme, drawn or switched off by the theme: what the Format Painter passes on as a link.
    out.extend(fx.shadow_theme.as_ref().map(|link| ("shadow_theme", theme_json(link))));
    out.extend(super::shape_effects::effects_json(&fx.effects));
    // The same for the other effects, each that has a cell the theme answers, by its name.
    if !fx.effect_themes.is_empty() {
        let links: serde_json::Map<String, Value> =
            fx.effect_themes.iter().map(|(effect, link)| (effect.key().to_owned(), theme_json(link))).collect();
        out.push(("effects_theme", Value::Object(links)));
    }
    out
}

fn tile_json(t: &QuickTile, place: Value) -> Value {
    let paint = |c: Option<Rgb>| c.map_or_else(|| "none".to_owned(), Rgb::hex);
    let mut out = json!({
        "matrix": t.style.matrix,
        "colour": t.style.colour,
        "fill": paint(t.fill),
        "line": paint(t.line),
        "weight": (t.weight * 1.0e4).round() / 1.0e4,
        "fill_transparency": t.fx.fill_transparency,
        "gradient": t.fx.gradient.as_ref().map_or(Value::Null, gradient_json),
        "shadow": t.fx.shadow.as_ref().map_or(Value::Null, shadow_json),
    });
    if let (Some(map), Some(extra)) = (out.as_object_mut(), place.as_object()) {
        for (k, v) in extra {
            map.insert(k.clone(), v.clone());
        }
    }
    out
}

/// The gallery of Quick Styles for a shape → `{page, current: {matrix, colour}, variants: [tile], styles: [tile]}`: the four Variant Styles and the Theme Styles row by
/// row (six rows of seven), each tile `{variant | row and column, matrix, colour, fill, line, weight, fill_transparency, gradient, shadow}` as the shape looks in it.
fn shape_quick_styles(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.quick_styles";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let look = quick_tiles(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
    let variants: Vec<Value> = look.variants.iter().enumerate().map(|(n, t)| tile_json(t, json!({ "variant": n }))).collect();
    let styles: Vec<Value> = look.styles.iter().enumerate().map(|(n, t)| tile_json(t, json!({ "row": n / 7 + 1, "column": n % 7 + 1 }))).collect();
    Ok(json!({ "page": page, "current": { "matrix": look.current.matrix, "colour": look.current.colour }, "variants": variants, "styles": styles }))
}

#[cfg(kani)]
mod kani_proofs {
    //! A number of a call's `theme`.
    use super::*;

    /// `theme_number` of **every** whole number a call can give, of either sign: itself from 0 to [`THEME_NUMBER_MAX`], none past it and none below 0.
    #[kani::proof]
    fn a_theme_number_given_as_a_whole_number_is_taken_from_0_to_65535() {
        let n: u64 = kani::any();
        // A `Value` is dropped by glue that can call itself (an array, an object): the values here are numbers, and are let go of without it.
        let whole = std::mem::ManuallyDrop::new(Value::from(n));
        let got = theme_number(&whole);
        assert!(got == (n <= u64::from(THEME_NUMBER_MAX)).then_some(n as u32));
        let negative: i64 = kani::any();
        kani::assume(negative < 0);
        let negative = std::mem::ManuallyDrop::new(Value::from(negative));
        assert!(theme_number(&negative).is_none());
        kani::cover!(got == Some(THEME_NUMBER_MAX), "the largest");
        kani::cover!(got.is_none(), "past the largest");
    }

    /// `theme_number` of **every** number a call can give with a point (JSON holds finite numbers only): a whole number from 0 to [`THEME_NUMBER_MAX`] is taken as
    /// itself, exactly; a fraction, a number below 0 and one past the largest are not.
    #[kani::proof]
    fn a_theme_number_given_with_a_point_is_taken_only_when_whole_and_from_0_to_65535() {
        let n: f64 = kani::any();
        kani::assume(n.is_finite());
        let Some(number) = serde_json::Number::from_f64(n) else { return };
        let value = std::mem::ManuallyDrop::new(Value::Number(number));
        let got = theme_number(&value);
        let whole_in_range = n.fract() == 0.0 && (0.0..=f64::from(THEME_NUMBER_MAX)).contains(&n);
        match got {
            Some(t) => {
                assert!(whole_in_range && f64::from(t) == n);
            }
            None => {
                assert!(!whole_in_range);
            }
        }
        kani::cover!(got == Some(0), "0");
        kani::cover!(n == 0.5, "a fraction");
        kani::cover!(n == 65_536.0, "past the largest");
    }
}
