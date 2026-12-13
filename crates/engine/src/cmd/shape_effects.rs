//! `shape.reflection`, `shape.glow`, `shape.soft_edges`, `shape.bevel` and `shape.rotation_3d`, beside
//! `shape.shadow` in `effects.rs`. The commands check their parameters and turn them into the fields of [`crate::formatting`], which writes the cells (`formatting/fx.rs`).
//!
//! Lengths are points on the paper, shares percent and angles degrees, as the pane shows them. A number outside the range of its cell is **clamped** to it, a value of
//! the wrong kind is refused. A preset is a word: `none`, or, once the reference's values are measured, a tile's.
//!
//! **Locks**: a shape on a locked layer refuses the whole call (the registry's rule), and a shape with `LockFormat` is treated as every format command
//! treats it (passed over and listed, a call of only such shapes refused).

use diacraft_doc::Document;
use serde_json::{Map, Value, json};

use super::effects::{optional_bool, optional_colour, optional_number, target_page, theme_param};
use super::params::required_ids;
use super::{CommandSpec, has_document, optional_text};
use crate::Session;
use crate::draw::Problem;
use crate::error::{Result, bad, shown};
use crate::formatting::{
    BevelFormat, BevelLook, EffectLooks, GlowFormat, ReflectionFormat, Rotation3dFormat, SoftEdgesFormat, ThemedEffect, bevel_type, bevel_word,
    bevel_words, format_bevel, format_glow, format_reflection, format_rotation_3d, format_soft_edges, glow_preset, lighting_type, lighting_word,
    lighting_words, material_type, material_word, material_words, reflection_preset, rotation_3d_preset, soft_edges_preset,
};

/// What the params docs say of the shapes named and their page, the same for the five. The doc is split on `;` into one entry for each parameter, so no description holds one.
macro_rules! ids_doc {
    () => {
        "ids: array of whole numbers, the shapes to set it on (a group is written itself, and its members keep their own). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why, a call of only such shapes is refused in words, and a shape on a locked layer refuses the whole call; \
         page: whole number, optional, the id of the page (default: the first page holding all the shapes); "
    };
}

/// The `theme` entry of the params docs of the four effects a theme answers: the key of `effects_theme` that gives it and the cells it may name.
macro_rules! theme_doc {
    ($effect:literal, $cells:literal) => {
        concat!(
            "; theme: object, optional, {cells, quick} as shape.formatting gives it in effects_theme.",
            $effect,
            ", how the effect follows the theme, as the Format Painter passes it on: cells names the cells that are the call THEMEVAL() (",
            $cells,
            ") and quick the whole numbers the call reads on the shape (QuickStyleEffectsMatrix, QuickStyleShadowColor and the scheme cells such as ThemeIndex, from 0 to 65535). A cell named that the shape reads the theme in already is left as it is, one the shape holds a value in where its master or a style calls the theme is taken out so that it reads the call, and any other is written as the call. A number is written where the shape holds another, and a setting given beside them for a cell named is not written to it"
        )
    };
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.reflection",
            "Reflection",
            ["Home", "Shape Styles"],
            None,
            concat!(
                ids_doc!(),
                "preset: text, optional, none to take the reflection away (no other preset is available yet), and the settings below replace what it wrote; \
                 transparency: number, optional, how clear the mirror copy is where it starts, in percent from 0 (opaque) to 100; \
                 size: number, optional, how much of the shape the copy shows, in percent from 0 (none) to 100; \
                 blur: number, optional, in points on the paper from 0 to 100; \
                 distance: number, optional, the gap below the shape in points on the paper from 0 to 100. A number outside its range is held to it",
                theme_doc!("reflection", "ReflectionBlur, ReflectionDist, ReflectionSize, ReflectionTrans")
            ),
            has_document,
            shape_reflection
        ),
        cmd!(
            "shape.glow",
            "Glow",
            ["Home", "Shape Styles"],
            None,
            concat!(
                ids_doc!(),
                "preset: text, optional, none to take the glow away (no other preset is available yet), and the settings below replace what it wrote; \
                 colour: text, optional, the colour of the glow as #RRGGBB; \
                 size: number, optional, how far the glow reaches in points on the paper from 0 (none) to 150; \
                 transparency: number, optional, how clear the colour is, in percent from 0 (opaque) to 100. A number outside its range is held to it",
                theme_doc!("glow", "GlowColor, GlowColorTrans, GlowSize")
            ),
            has_document,
            shape_glow
        ),
        cmd!(
            "shape.soft_edges",
            "Soft Edges",
            ["Home", "Shape Styles"],
            None,
            concat!(
                ids_doc!(),
                "preset: text, optional, none to take the soft edges away (no other preset is available yet), and the size replaces what it wrote; \
                 size: number, optional, how wide the faded band is in points on the paper from 0 (none) to 100. A number outside its range is held to it",
                theme_doc!("soft_edges", "SoftEdgesSize")
            ),
            has_document,
            shape_soft_edges
        ),
        cmd!(
            "shape.bevel",
            "Bevel",
            ["Home", "Shape Styles"],
            None,
            concat!(
                ids_doc!(),
                "top: text, optional, the top bevel: none, round, relaxed_inset, cross, slant, angle, soft_round, convex, divot, riblet or hard_edge; \
                 top_width: number, optional, in points from 0 to 1584; \
                 top_height: number, optional, in points from 0 to 1584; \
                 bottom: text, optional, the bottom bevel, as top; \
                 bottom_width: number, optional, in points from 0 to 1584; \
                 bottom_height: number, optional, in points from 0 to 1584; \
                 depth_colour: text, optional, the colour of the sides as #RRGGBB; \
                 depth_size: number, optional, how deep the shape is in points from 0 to 1584; \
                 contour_colour: text, optional, the colour of the outline round the faces as #RRGGBB; \
                 contour_size: number, optional, in points from 0 to 1584; \
                 material: text, optional, matte, warm_matte, plastic, metal, dark_edge, soft_edge, flat, wireframe, powder, translucent_powder or clear; \
                 lighting: text, optional, three_point, balance, soft, harsh, flood, contrasting, morning, sunrise, sunset, chilly, freezing, flat, two_point, glow or bright_room; \
                 lighting_angle: number, optional, in degrees from 0 to 359.9; \
                 reset: boolean, optional, true to set every 3-D Format cell to none, the depth white and the contour black, before the settings given. A number outside its range is held to it",
                theme_doc!(
                    "bevel",
                    "BevelTopType, BevelTopWidth, BevelTopHeight, BevelContourColor, BevelContourSize, BevelMaterialType, BevelLightingType, BevelLightingAngle"
                )
            ),
            has_document,
            shape_bevel
        ),
        cmd!(
            "shape.rotation_3d",
            "3-D Rotation",
            ["Home", "Shape Styles"],
            None,
            concat!(
                ids_doc!(),
                "preset: text, optional, none to take the 3-D rotation away (no other preset is available yet), and the settings below replace what it wrote; \
                 x: number, optional, the turn about the vertical axis in degrees from 0 to 359.9; \
                 y: number, optional, the turn about the horizontal axis in degrees from 0 to 359.9; \
                 z: number, optional, the turn about the view axis in degrees from 0 to 359.9; \
                 perspective: number, optional, the field of view in degrees from 0 to 120, which above 0 makes the rotation a perspective one; \
                 keep_text_flat: boolean, optional, true to leave the text out of the turn; \
                 distance_from_ground: number, optional, in points from -4000 to 4000; \
                 reset: boolean, optional, true to set every 3-D Rotation cell to none before the settings given. A number outside its range is held to it"
            ),
            has_document,
            shape_rotation_3d
        ),
    ]
}

/// The shapes a call names and their page.
fn named(s: &Session, p: &Value, cmd: &str) -> Result<(Vec<u32>, u32)> {
    let ids = required_ids(p, "ids", cmd)?;
    let page = target_page(s, p, &ids, cmd)?;
    Ok((ids, page))
}

/// The fields `preset`'s word gives (none for a call without one), or the refusal of a word that is no preset.
fn preset_of<T: Default>(p: &Value, cmd: &str, read: fn(&str) -> Option<T>) -> Result<T> {
    match optional_text(p, "preset", cmd)? {
        None => Ok(T::default()),
        Some(word) => read(word).ok_or_else(|| bad(cmd, format!("`preset` must be none (no other preset is available yet); not `{}`", shown(word)))),
    }
}

/// A word of `key` read by `read`, refused with the list `words` gives.
fn word_of(p: &Value, key: &str, cmd: &str, read: fn(&str) -> Option<u8>, words: impl Iterator<Item = &'static str>) -> Result<Option<u8>> {
    let Some(word) = optional_text(p, key, cmd)? else { return Ok(None) };
    match read(word) {
        Some(number) => Ok(Some(number)),
        None => Err(bad(cmd, format!("`{key}` must be one of {}; not `{}`", words.collect::<Vec<_>>().join(", "), shown(word)))),
    }
}

fn nothing_to_set(cmd: &str, of: &str) -> crate::EngineError {
    bad(cmd, format!("nothing to set: give at least one of {of}"))
}

/// Writes one effect to the shapes, past the locks, as one undo step named `label` → `{page, formatted}`.
fn apply(
    s: &mut Session,
    page: u32,
    ids: &[u32],
    cmd: &str,
    label: &str,
    write: impl Fn(&mut Document, &[u32]) -> std::result::Result<usize, Problem>,
) -> Result<Value> {
    // A shape with LockFormat is passed over and listed, and a call every shape of which has it is refused.
    let (ids, passed) = super::protect::formattable(s, page, ids, cmd)?;
    let mut out = s.edit_if(label, |doc| {
        let formatted = write(doc, &ids).map_err(|problem| problem.into_engine(cmd))?;
        Ok((json!({ "page": page, "formatted": formatted }), formatted > 0))
    })?;
    super::protect::note(&passed, "formatted", &mut out);
    Ok(out)
}

fn shape_reflection(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.reflection";
    let (ids, page) = named(s, p, ID)?;
    let preset: ReflectionFormat = preset_of(p, ID, reflection_preset)?;
    let format = preset.replaced_by(ReflectionFormat {
        transparency: optional_number(p, "transparency", ID)?,
        size: optional_number(p, "size", ID)?,
        blur: optional_number(p, "blur", ID)?,
        distance: optional_number(p, "distance", ID)?,
    });
    let theme = theme_param(p, ID, ThemedEffect::Reflection)?;
    if format.is_empty() && theme.is_none() {
        return Err(nothing_to_set(ID, "preset, transparency, size, blur, distance or theme"));
    }
    apply(s, page, &ids, ID, "Reflection", |doc, ids| format_reflection(doc, page, ids, &format, theme.as_ref()))
}

fn shape_glow(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.glow";
    let (ids, page) = named(s, p, ID)?;
    let preset: GlowFormat = preset_of(p, ID, glow_preset)?;
    let format = preset.replaced_by(GlowFormat {
        colour: optional_colour(p, "colour", ID)?,
        size: optional_number(p, "size", ID)?,
        transparency: optional_number(p, "transparency", ID)?,
    });
    let theme = theme_param(p, ID, ThemedEffect::Glow)?;
    if format.is_empty() && theme.is_none() {
        return Err(nothing_to_set(ID, "preset, colour, size, transparency or theme"));
    }
    apply(s, page, &ids, ID, "Glow", |doc, ids| format_glow(doc, page, ids, &format, theme.as_ref()))
}

fn shape_soft_edges(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.soft_edges";
    let (ids, page) = named(s, p, ID)?;
    let preset: SoftEdgesFormat = preset_of(p, ID, soft_edges_preset)?;
    let format = preset.replaced_by(SoftEdgesFormat { size: optional_number(p, "size", ID)? });
    let theme = theme_param(p, ID, ThemedEffect::SoftEdges)?;
    if format.is_empty() && theme.is_none() {
        return Err(nothing_to_set(ID, "preset, size or theme"));
    }
    apply(s, page, &ids, ID, "Soft Edges", |doc, ids| format_soft_edges(doc, page, ids, &format, theme.as_ref()))
}

fn shape_bevel(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.bevel";
    let (ids, page) = named(s, p, ID)?;
    let base = if optional_bool(p, "reset", ID)? == Some(true) { BevelFormat::RESET } else { BevelFormat::default() };
    let format = base.replaced_by(BevelFormat {
        top_type: word_of(p, "top", ID, bevel_type, bevel_words())?,
        top_width: optional_number(p, "top_width", ID)?,
        top_height: optional_number(p, "top_height", ID)?,
        bottom_type: word_of(p, "bottom", ID, bevel_type, bevel_words())?,
        bottom_width: optional_number(p, "bottom_width", ID)?,
        bottom_height: optional_number(p, "bottom_height", ID)?,
        depth_colour: optional_colour(p, "depth_colour", ID)?,
        depth_size: optional_number(p, "depth_size", ID)?,
        contour_colour: optional_colour(p, "contour_colour", ID)?,
        contour_size: optional_number(p, "contour_size", ID)?,
        material: word_of(p, "material", ID, material_type, material_words())?,
        lighting: word_of(p, "lighting", ID, lighting_type, lighting_words())?,
        lighting_angle: optional_number(p, "lighting_angle", ID)?,
    });
    let theme = theme_param(p, ID, ThemedEffect::Bevel)?;
    if format.is_empty() && theme.is_none() {
        return Err(nothing_to_set(
            ID,
            "top, bottom, their widths and heights, depth_colour, depth_size, contour_colour, contour_size, material, lighting, lighting_angle, reset or theme",
        ));
    }
    apply(s, page, &ids, ID, "Bevel", |doc, ids| format_bevel(doc, page, ids, &format, theme.as_ref()))
}

fn shape_rotation_3d(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.rotation_3d";
    let (ids, page) = named(s, p, ID)?;
    let base = if optional_bool(p, "reset", ID)? == Some(true) { Rotation3dFormat::RESET } else { Rotation3dFormat::default() };
    let preset: Rotation3dFormat = preset_of(p, ID, rotation_3d_preset)?;
    let format = base.replaced_by(preset).replaced_by(Rotation3dFormat {
        rotation_type: None,
        x: optional_number(p, "x", ID)?,
        y: optional_number(p, "y", ID)?,
        z: optional_number(p, "z", ID)?,
        perspective: optional_number(p, "perspective", ID)?,
        keep_text_flat: optional_bool(p, "keep_text_flat", ID)?,
        distance_from_ground: optional_number(p, "distance_from_ground", ID)?,
    });
    if format.is_empty() {
        return Err(nothing_to_set(ID, "preset, x, y, z, perspective, keep_text_flat, distance_from_ground or reset"));
    }
    apply(s, page, &ids, ID, "3-D Rotation", |doc, ids| format_rotation_3d(doc, page, ids, &format))
}

// ---- what `shape.formatting` says -------------------------------------------------------------------------------------------------

fn bevel_json(b: &BevelLook) -> Value {
    let mut out = Map::new();
    let mut put = |key: &str, value: Value| {
        out.insert(key.to_owned(), value);
    };
    put("top", json!(bevel_word(b.top_type)));
    put("top_type", json!(b.top_type));
    put("top_width", json!(b.top_width));
    put("top_height", json!(b.top_height));
    put("bottom", json!(bevel_word(b.bottom_type)));
    put("bottom_type", json!(b.bottom_type));
    put("bottom_width", json!(b.bottom_width));
    put("bottom_height", json!(b.bottom_height));
    put("depth_colour", json!(b.depth_colour.hex()));
    put("depth_size", json!(b.depth_size));
    put("contour_colour", json!(b.contour_colour.hex()));
    put("contour_size", json!(b.contour_size));
    put("material", json!(material_word(b.material)));
    put("lighting", json!(lighting_word(b.lighting)));
    put("lighting_angle", json!(b.lighting_angle));
    Value::Object(out)
}

/// The keys `shape.formatting` adds for the five effects, each `null` while its effect is not active.
pub(super) fn effects_json(fx: &EffectLooks) -> Vec<(&'static str, Value)> {
    vec![
        (
            "reflection",
            fx.reflection.map_or(Value::Null, |r| json!({"transparency": r.transparency, "size": r.size, "blur": r.blur, "distance": r.distance})),
        ),
        ("glow", fx.glow.map_or(Value::Null, |g| json!({"colour": g.colour.hex(), "size": g.size, "transparency": g.transparency}))),
        ("soft_edges", fx.soft_edges.map_or(Value::Null, |size| json!({"size": size}))),
        ("bevel", fx.bevel.as_ref().map_or(Value::Null, bevel_json)),
        (
            "rotation_3d",
            fx.rotation_3d.map_or(Value::Null, |t| {
                json!({
                    "type": t.rotation_type, "x": t.x, "y": t.y, "z": t.z, "perspective": t.perspective, "keep_text_flat": t.keep_text_flat,
                    "distance_from_ground": t.distance_from_ground
                })
            }),
        ),
    ]
}
