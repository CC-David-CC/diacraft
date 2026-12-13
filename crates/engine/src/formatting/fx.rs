//! Reflection, glow, soft edges, bevel and 3-D rotation: what `shape.reflection`, `shape.glow`,
//! `shape.soft_edges`, `shape.bevel` and `shape.rotation_3d` write. The readings the controls show are in `fx_read.rs`.
//!
//! **A field writes its own cell as a constant in the cell's unit**: lengths in inches on paper (a person reads points), transparency and size as shares 0 to 1,
//! the angles of the 3-D rotation and `Perspective` in radians, `BevelLightingAngle` in degrees (with no unit, so that no `DEG` left on the cell
//! reads the number as radians), the bevel's profiles, material and light as their table numbers. A value is clamped to the cell's documented range. **A field of an effect
//! that is off writes its cell and nothing else** (a glow colour with no size stays unseen). **A theme link** (`theme`, the reflection, glow, soft edges and bevel;
//! `theme_link.rs`) makes the cells it names the call `THEMEVAL()` in place of a field's constant.
//!
//! **A preset is a set of fields** ([`ReflectionFormat`] and the others), so "No ..." is a set of fields too, and a tile is one when its values are known:
//! **no tile ships with values we made up**, so the tile tables are empty and the only word the commands take is `none`. "No ..." and Reset write their constants
//! even on a shape that holds nothing, so a theme effect of that kind no longer shows there.
//!
//! **`Perspective` and `RotationType` go together**: a perspective above 0 on a shape whose type is not 2 writes `RotationType` 2
//! ([`perspective_takes_type`]; ours for the oblique types 3 to 6, where the row names 0 and 1 and the file format requires no perspective), and a type
//! that is not 2 writes `Perspective` 0. A perspective of 0 changes no type.
//!
//! **A group is written itself**: a group's own effect uses its own geometry, and its members keep theirs. This is unlike the fill, the line and the shadow, which a
//! group gets through its members.

use diacraft_doc::{CellAddr, Document, ShapeRef, SheetRef};

use super::effects::{radians_within_turn, rounded};
use super::look::{Reader, eval_ctx};
use super::theme_link::{ThemeLink, linked, plan_theme_link};
use super::{Edits, MAX_TARGETS, New, Rgb};
use crate::draw::Problem;

/// The most a glow reaches, in points (MS-VSDX gives 0 to 150 pt).
pub const GLOW_MAX_POINTS: f64 = 150.0;
/// The most a reflection's blur and distance are, in points.
pub const REFLECTION_MAX_POINTS: f64 = 100.0;
/// The most a soft edge fades, in points.
pub const SOFT_EDGES_MAX_POINTS: f64 = 100.0;
/// The most a bevel's width, height, depth or contour is, in points.
pub const BEVEL_MAX_POINTS: f64 = 1_584.0;
/// The most an angle is, in degrees (0 to 359.9).
pub const ANGLE_MAX_DEGREES: f64 = 359.9;
/// The most a perspective is, in degrees.
pub const PERSPECTIVE_MAX_DEGREES: f64 = 120.0;
/// The most a shape is lifted off or sunk below the ground plane, in points.
pub const GROUND_MAX_POINTS: f64 = 4_000.0;

// ---- the names of the pane -------------------------------------------------------------------------------------------------------

/// The bevel names the commands take, with the numbers of `BevelTopType` and `BevelBottomType`. **Cutout and Round Convex are not in it**: which of the numbers 8
/// and 12 each is, no source says.
const BEVELS: [(&str, u8); 11] = [
    ("none", 0),
    ("round", 1),
    ("relaxed_inset", 2),
    ("cross", 3),
    ("slant", 4),
    ("angle", 5),
    ("soft_round", 6),
    ("convex", 7),
    ("divot", 9),
    ("riblet", 10),
    ("hard_edge", 11),
];
/// The materials, in the order of their numbers from 1.
const MATERIALS: [&str; 11] =
    ["matte", "warm_matte", "plastic", "metal", "dark_edge", "soft_edge", "flat", "wireframe", "powder", "translucent_powder", "clear"];
/// The lights, in the order of their numbers from 1.
const LIGHTS: [&str; 15] = [
    "three_point",
    "balance",
    "soft",
    "harsh",
    "flood",
    "contrasting",
    "morning",
    "sunrise",
    "sunset",
    "chilly",
    "freezing",
    "flat",
    "two_point",
    "glow",
    "bright_room",
];

/// The words of the bevels, `none` first, for a refusal.
pub fn bevel_words() -> impl Iterator<Item = &'static str> {
    BEVELS.iter().map(|(word, _)| *word)
}

/// The words of the materials.
pub fn material_words() -> impl Iterator<Item = &'static str> {
    MATERIALS.into_iter()
}

/// The words of the lights.
pub fn lighting_words() -> impl Iterator<Item = &'static str> {
    LIGHTS.into_iter()
}

/// The number of a bevel word.
pub fn bevel_type(word: &str) -> Option<u8> {
    BEVELS.iter().find(|(name, _)| name.eq_ignore_ascii_case(word)).map(|(_, n)| *n)
}

/// The word of a bevel number: `None` for 8, 12 and any number the table does not have.
pub fn bevel_word(number: u8) -> Option<&'static str> {
    BEVELS.iter().find(|(_, n)| *n == number).map(|(word, _)| *word)
}

/// The number of a word in a list whose first is 1.
fn number_in(words: &[&str], word: &str) -> Option<u8> {
    words.iter().position(|name| name.eq_ignore_ascii_case(word)).and_then(|at| u8::try_from(at.checked_add(1)?).ok())
}

/// The word of a number of a list whose first is 1.
fn word_in(words: &[&'static str], number: u8) -> Option<&'static str> {
    usize::from(number).checked_sub(1).and_then(|at| words.get(at).copied())
}

/// The number of a material word.
pub fn material_type(word: &str) -> Option<u8> {
    number_in(&MATERIALS, word)
}

/// The word of a material number.
pub fn material_word(number: u8) -> Option<&'static str> {
    word_in(&MATERIALS, number)
}

/// The number of a lighting word.
pub fn lighting_type(word: &str) -> Option<u8> {
    number_in(&LIGHTS, word)
}

/// The word of a lighting number.
pub fn lighting_word(number: u8) -> Option<&'static str> {
    word_in(&LIGHTS, number)
}

// ---- the fields ------------------------------------------------------------------------------------------------------------------

/// What `shape.reflection` writes; a field left `None` is left alone. Transparency and size are percent, blur and distance points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReflectionFormat {
    pub transparency: Option<f64>,
    pub size: Option<f64>,
    pub blur: Option<f64>,
    pub distance: Option<f64>,
}

/// What `shape.glow` writes: a size in points, a colour, a transparency in percent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlowFormat {
    pub colour: Option<Rgb>,
    pub size: Option<f64>,
    pub transparency: Option<f64>,
}

/// What `shape.soft_edges` writes: a size in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoftEdgesFormat {
    pub size: Option<f64>,
}

/// What `shape.bevel` writes. Widths, heights and sizes are points, the types, material and light are table numbers, the angle degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BevelFormat {
    pub top_type: Option<u8>,
    pub top_width: Option<f64>,
    pub top_height: Option<f64>,
    pub bottom_type: Option<u8>,
    pub bottom_width: Option<f64>,
    pub bottom_height: Option<f64>,
    pub depth_colour: Option<Rgb>,
    pub depth_size: Option<f64>,
    pub contour_colour: Option<Rgb>,
    pub contour_size: Option<f64>,
    pub material: Option<u8>,
    pub lighting: Option<u8>,
    pub lighting_angle: Option<f64>,
}

/// What `shape.rotation_3d` writes. `rotation_type` is the file's number (0 none, 1 parallel, 2 perspective, 3 to 6 oblique), the angles and the perspective degrees, the
/// distance from the ground points. Only a tile, "No Rotation" and Reset give a type; a perspective gives one by the coupling.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rotation3dFormat {
    pub rotation_type: Option<u8>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub z: Option<f64>,
    pub perspective: Option<f64>,
    pub keep_text_flat: Option<bool>,
    pub distance_from_ground: Option<f64>,
}

impl ReflectionFormat {
    /// "No Reflection".
    pub const NONE: ReflectionFormat = ReflectionFormat { transparency: None, size: Some(0.0), blur: None, distance: None };

    pub fn is_empty(&self) -> bool {
        *self == ReflectionFormat::default()
    }

    /// `self` with every field `over` gives in place of its own.
    pub fn replaced_by(self, over: ReflectionFormat) -> ReflectionFormat {
        ReflectionFormat {
            transparency: over.transparency.or(self.transparency),
            size: over.size.or(self.size),
            blur: over.blur.or(self.blur),
            distance: over.distance.or(self.distance),
        }
    }
}

impl GlowFormat {
    /// "No Glow": the size alone (the colour stays).
    pub const NONE: GlowFormat = GlowFormat { colour: None, size: Some(0.0), transparency: None };

    pub fn is_empty(&self) -> bool {
        *self == GlowFormat::default()
    }

    pub fn replaced_by(self, over: GlowFormat) -> GlowFormat {
        GlowFormat { colour: over.colour.or(self.colour), size: over.size.or(self.size), transparency: over.transparency.or(self.transparency) }
    }
}

impl SoftEdgesFormat {
    /// "No Soft Edges".
    pub const NONE: SoftEdgesFormat = SoftEdgesFormat { size: Some(0.0) };

    pub fn is_empty(&self) -> bool {
        *self == SoftEdgesFormat::default()
    }

    pub fn replaced_by(self, over: SoftEdgesFormat) -> SoftEdgesFormat {
        SoftEdgesFormat { size: over.size.or(self.size) }
    }
}

impl BevelFormat {
    /// 3-D Format's Reset: every cell of the section to 0, but the two colours, which go to the pane's own on a new shape (depth white, contour black).
    pub const RESET: BevelFormat = BevelFormat {
        top_type: Some(0),
        top_width: Some(0.0),
        top_height: Some(0.0),
        bottom_type: Some(0),
        bottom_width: Some(0.0),
        bottom_height: Some(0.0),
        depth_colour: Some(Rgb(255, 255, 255)),
        depth_size: Some(0.0),
        contour_colour: Some(Rgb(0, 0, 0)),
        contour_size: Some(0.0),
        material: Some(0),
        lighting: Some(0),
        lighting_angle: Some(0.0),
    };

    pub fn is_empty(&self) -> bool {
        *self == BevelFormat::default()
    }

    pub fn replaced_by(self, over: BevelFormat) -> BevelFormat {
        BevelFormat {
            top_type: over.top_type.or(self.top_type),
            top_width: over.top_width.or(self.top_width),
            top_height: over.top_height.or(self.top_height),
            bottom_type: over.bottom_type.or(self.bottom_type),
            bottom_width: over.bottom_width.or(self.bottom_width),
            bottom_height: over.bottom_height.or(self.bottom_height),
            depth_colour: over.depth_colour.or(self.depth_colour),
            depth_size: over.depth_size.or(self.depth_size),
            contour_colour: over.contour_colour.or(self.contour_colour),
            contour_size: over.contour_size.or(self.contour_size),
            material: over.material.or(self.material),
            lighting: over.lighting.or(self.lighting),
            lighting_angle: over.lighting_angle.or(self.lighting_angle),
        }
    }
}

impl Rotation3dFormat {
    /// "No Rotation": the type, the three angles and the perspective.
    pub const NONE: Rotation3dFormat = Rotation3dFormat {
        rotation_type: Some(0),
        x: Some(0.0),
        y: Some(0.0),
        z: Some(0.0),
        perspective: Some(0.0),
        keep_text_flat: None,
        distance_from_ground: None,
    };
    /// 3-D Rotation's Reset: the seven cells of the section.
    pub const RESET: Rotation3dFormat = Rotation3dFormat { keep_text_flat: Some(false), distance_from_ground: Some(0.0), ..Rotation3dFormat::NONE };

    pub fn is_empty(&self) -> bool {
        *self == Rotation3dFormat::default()
    }

    /// `self` (a preset or a Reset) with every field `over` gives in place of its own. A perspective above 0 in `over` takes the type away from `self`: the coupling gives it one.
    pub fn replaced_by(self, over: Rotation3dFormat) -> Rotation3dFormat {
        let takes_type = over.perspective.is_some_and(|p| p > 0.0);
        Rotation3dFormat {
            rotation_type: over.rotation_type.or(if takes_type { None } else { self.rotation_type }),
            x: over.x.or(self.x),
            y: over.y.or(self.y),
            z: over.z.or(self.z),
            perspective: over.perspective.or(self.perspective),
            keep_text_flat: over.keep_text_flat.or(self.keep_text_flat),
            distance_from_ground: over.distance_from_ground.or(self.distance_from_ground),
        }
    }
}

// ---- the presets --------------------------------------------------------------------------------------------------------

/// The tiles of the Reflection gallery, by the words `shape.reflection` takes for `preset`. **Empty until the reference's values are measured**: no tile ships
/// with values we made up.
pub const REFLECTION_TILES: &[(&str, ReflectionFormat)] = &[];
/// The tiles of the Glow gallery. A tile's colour will be the theme accent's formula or the accent's colour now, as the measurement says.
pub const GLOW_TILES: &[(&str, GlowFormat)] = &[];
/// The tiles of the Soft Edges gallery.
pub const SOFT_EDGES_TILES: &[(&str, SoftEdgesFormat)] = &[];
/// What a tile of the bevel galleries brings besides the type: the width and the height, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BevelTile {
    pub width: f64,
    pub height: f64,
}

/// The widths and heights of the bevel tiles, by the bevel's word. A tile serves the top and the bottom gallery.
pub const BEVEL_TILES: &[(&str, BevelTile)] = &[];
/// The tiles of the 3-D Rotation gallery.
pub const ROTATION_3D_TILES: &[(&str, Rotation3dFormat)] = &[];

fn tile<T: Copy>(tiles: &[(&str, T)], word: &str) -> Option<T> {
    tiles.iter().find(|(name, _)| name.eq_ignore_ascii_case(word)).map(|(_, format)| *format)
}

/// The fields a word of `shape.reflection`'s `preset` is: `none`, or a tile.
pub fn reflection_preset(word: &str) -> Option<ReflectionFormat> {
    if word.eq_ignore_ascii_case("none") { Some(ReflectionFormat::NONE) } else { tile(REFLECTION_TILES, word) }
}

/// [`reflection_preset`] for `shape.glow`.
pub fn glow_preset(word: &str) -> Option<GlowFormat> {
    if word.eq_ignore_ascii_case("none") { Some(GlowFormat::NONE) } else { tile(GLOW_TILES, word) }
}

/// [`reflection_preset`] for `shape.soft_edges`.
pub fn soft_edges_preset(word: &str) -> Option<SoftEdgesFormat> {
    if word.eq_ignore_ascii_case("none") { Some(SoftEdgesFormat::NONE) } else { tile(SOFT_EDGES_TILES, word) }
}

/// [`reflection_preset`] for `shape.rotation_3d`.
pub fn rotation_3d_preset(word: &str) -> Option<Rotation3dFormat> {
    if word.eq_ignore_ascii_case("none") { Some(Rotation3dFormat::NONE) } else { tile(ROTATION_3D_TILES, word) }
}

/// What a bevel's name brings besides its type: the tile of the name, if one has been measured. A gallery of the window uses it, the command takes widths and heights as fields.
pub fn bevel_tile(word: &str) -> Option<BevelTile> {
    tile(BEVEL_TILES, word)
}

// ---- writing ----------------------------------------------------------------------------------------------------------------------

/// `value` held to `from` to `to`. A number that is not finite counts as 0, held in the same range (the commands refuse one before it comes here).
fn held(value: f64, from: f64, to: f64) -> f64 {
    if value.is_finite() { value.clamp(from, to) } else { 0.0_f64.clamp(from, to) }
}

/// Points, held to `0` to `most`, as the inches a cell holds.
fn inches(points: f64, most: f64) -> New {
    New::number(rounded(held(points, 0.0, most) / 72.0, 9))
}

/// A percent, held to 0 to 100, as the share a cell holds.
fn share_cell(percent: f64) -> New {
    New::number(rounded(held(percent, 0.0, 100.0) / 100.0, 6))
}

/// Degrees, held to `0` to `most`, as the radians a cell holds.
fn radians(degrees: f64, most: f64) -> New {
    New::number(radians_within_turn(held(degrees, 0.0, most)))
}

/// The shapes `ids` of a page **themselves**, each once, a group as a group, in the order they are named. A shape that is not on the page is refused.
///
/// **The one place that says where the five effects of a group go.** The shadow's is `format_shadow`, which goes through the members (owner ruling (a), until the
/// reference is measured). `look.rs` reads a group's five effects from the group to match.
fn own_sheets(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<ShapeRef>, Problem> {
    if ids.len() > MAX_TARGETS {
        return Err(Problem::failed(format!("more than {MAX_TARGETS} shapes are named")));
    }
    let named = crate::draw::Named::of(doc, page, ids.iter().copied())?;
    let mut seen = std::collections::HashSet::with_capacity(ids.len());
    let mut shapes = Vec::with_capacity(ids.len());
    for id in ids {
        if seen.insert(*id) {
            shapes.push(named.require(*id)?);
        }
    }
    Ok(shapes)
}

/// The writes of one shape. A cell the theme link names is the call `THEMEVAL()`, written after the settings, and no setting's constant.
struct Writes<'a> {
    doc: &'a Document,
    sheet: SheetRef,
    link: Option<&'a ThemeLink>,
    edits: &'a mut Edits,
}

impl Writes<'_> {
    fn set(&mut self, cell: &str, new: Option<New>) {
        if let Some(new) = new
            && !linked(self.link, cell)
        {
            self.edits.put(self.doc, &self.sheet, CellAddr::direct(cell), &new);
        }
    }
}

/// Writes `plan` for each of the shapes `ids` of a page ([`own_sheets`]), and the theme link `theme` where one is given, in one set of edits. → how many shapes were written to.
/// The document is not touched when that is none, and nothing changes when a shape is not on the page.
fn write_effects(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    theme: Option<&ThemeLink>,
    mut plan: impl FnMut(&mut Writes<'_>, &Reader<'_, '_>),
) -> Result<usize, Problem> {
    let shapes = own_sheets(doc, page, ids)?;
    let mut edits = Edits::default();
    let mut formatted = 0_usize;
    {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        for at in shapes {
            edits.begin();
            let before = edits.len();
            let mut writes = Writes { doc, sheet: SheetRef::Shape(at), link: theme, edits: &mut edits };
            plan(&mut writes, &reader);
            if let Some(link) = theme {
                plan_theme_link(doc, &reader, &writes.sheet, link, writes.edits);
            }
            formatted = formatted.saturating_add(usize::from(edits.len() > before));
        }
    }
    if edits.is_empty() {
        return Ok(0);
    }
    edits.apply(doc, page)?;
    Ok(formatted)
}

/// Sets the reflection cells of the shapes `ids` of a page, with the theme link `theme`. → how many shapes were written to.
pub fn format_reflection(doc: &mut Document, page: u32, ids: &[u32], f: &ReflectionFormat, theme: Option<&ThemeLink>) -> Result<usize, Problem> {
    write_effects(doc, page, ids, theme, |w, _| {
        w.set("ReflectionTrans", f.transparency.map(share_cell));
        w.set("ReflectionSize", f.size.map(share_cell));
        w.set("ReflectionBlur", f.blur.map(|n| inches(n, REFLECTION_MAX_POINTS)));
        w.set("ReflectionDist", f.distance.map(|n| inches(n, REFLECTION_MAX_POINTS)));
    })
}

/// Sets the glow cells of the shapes `ids` of a page, with the theme link `theme`.
pub fn format_glow(doc: &mut Document, page: u32, ids: &[u32], f: &GlowFormat, theme: Option<&ThemeLink>) -> Result<usize, Problem> {
    write_effects(doc, page, ids, theme, |w, _| {
        w.set("GlowColor", f.colour.map(New::Colour));
        w.set("GlowSize", f.size.map(|n| inches(n, GLOW_MAX_POINTS)));
        w.set("GlowColorTrans", f.transparency.map(share_cell));
    })
}

/// Sets the soft edges cell of the shapes `ids` of a page, with the theme link `theme`.
pub fn format_soft_edges(doc: &mut Document, page: u32, ids: &[u32], f: &SoftEdgesFormat, theme: Option<&ThemeLink>) -> Result<usize, Problem> {
    write_effects(doc, page, ids, theme, |w, _| {
        w.set("SoftEdgesSize", f.size.map(|n| inches(n, SOFT_EDGES_MAX_POINTS)));
    })
}

/// Sets the bevel cells of the shapes `ids` of a page, with the theme link `theme`.
pub fn format_bevel(doc: &mut Document, page: u32, ids: &[u32], f: &BevelFormat, theme: Option<&ThemeLink>) -> Result<usize, Problem> {
    write_effects(doc, page, ids, theme, |w, _| {
        let whole = |n: u8| New::whole(u32::from(n));
        let size = |n: f64| inches(n, BEVEL_MAX_POINTS);
        w.set("BevelTopType", f.top_type.map(whole));
        w.set("BevelTopWidth", f.top_width.map(size));
        w.set("BevelTopHeight", f.top_height.map(size));
        w.set("BevelBottomType", f.bottom_type.map(whole));
        w.set("BevelBottomWidth", f.bottom_width.map(size));
        w.set("BevelBottomHeight", f.bottom_height.map(size));
        w.set("BevelDepthColor", f.depth_colour.map(New::Colour));
        w.set("BevelDepthSize", f.depth_size.map(size));
        w.set("BevelContourColor", f.contour_colour.map(New::Colour));
        w.set("BevelContourSize", f.contour_size.map(size));
        w.set("BevelMaterialType", f.material.map(whole));
        w.set("BevelLightingType", f.lighting.map(whole));
        // Degrees, and no unit: a `DEG` left on the cell would read the number as radians.
        w.set("BevelLightingAngle", f.lighting_angle.map(|n| New::unitless(rounded(held(n, 0.0, ANGLE_MAX_DEGREES), 4))));
    })
}

/// Whether a perspective given to a shape of the type `kind` writes it `RotationType` 2: every type but 2.
fn perspective_takes_type(kind: i64) -> bool {
    kind != 2
}

/// Sets the 3-D rotation cells of the shapes `ids` of a page, with the coupling of `Perspective` and `RotationType`.
pub fn format_rotation_3d(doc: &mut Document, page: u32, ids: &[u32], f: &Rotation3dFormat) -> Result<usize, Problem> {
    write_effects(doc, page, ids, None, |w, reader| {
        let angle = |n: f64| radians(n, ANGLE_MAX_DEGREES);
        let mut kind = f.rotation_type;
        let mut perspective = f.perspective;
        match (kind, perspective) {
            // A type that is not 2 holds no perspective, whatever else is given.
            (Some(t), _) if t != 2 => perspective = Some(0.0),
            // A perspective on a shape of another type makes it a perspective one.
            (None, Some(p)) if p > 0.0 => {
                let now = reader.num(&w.sheet, &CellAddr::direct("RotationType"), 0.0).round() as i64;
                if perspective_takes_type(now) {
                    kind = Some(2);
                }
            }
            _ => {}
        }
        w.set("RotationType", kind.map(|t| New::whole(u32::from(t))));
        w.set("RotationXAngle", f.x.map(angle));
        w.set("RotationYAngle", f.y.map(angle));
        w.set("RotationZAngle", f.z.map(angle));
        w.set("Perspective", perspective.map(|n| radians(n, PERSPECTIVE_MAX_DEGREES)));
        w.set("KeepTextFlat", f.keep_text_flat.map(|b| New::whole(u32::from(b))));
        w.set("DistanceFromGround", f.distance_from_ground.map(|n| New::number(rounded(held(n, -GROUND_MAX_POINTS, GROUND_MAX_POINTS) / 72.0, 9))));
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// A tile's word: lower case, digits and `_`, no two alike, and never `none`, which is the item that removes the kind.
    fn words_are_well_formed<T>(tiles: &[(&str, T)], kind: &str) {
        let mut seen = std::collections::HashSet::new();
        for (word, _) in tiles {
            assert!(!word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'), "{kind}: `{word}`");
            assert!(*word != "none" && seen.insert(*word), "{kind}: `{word}` is taken");
        }
    }

    /// **Every tile name parses** (the seed's rule for the tables A1 leaves empty): what a later fill of a table adds is checked by this.
    #[test]
    fn every_tile_name_is_a_word_its_preset_reads() {
        words_are_well_formed(REFLECTION_TILES, "reflection");
        words_are_well_formed(GLOW_TILES, "glow");
        words_are_well_formed(SOFT_EDGES_TILES, "soft edges");
        words_are_well_formed(BEVEL_TILES, "bevel");
        words_are_well_formed(ROTATION_3D_TILES, "3-D rotation");
        for (word, format) in REFLECTION_TILES {
            assert_eq!(reflection_preset(word), Some(*format), "{word}");
        }
        for (word, format) in GLOW_TILES {
            assert_eq!(glow_preset(word), Some(*format), "{word}");
        }
        for (word, format) in SOFT_EDGES_TILES {
            assert_eq!(soft_edges_preset(word), Some(*format), "{word}");
        }
        for (word, size) in BEVEL_TILES {
            assert!(bevel_type(word).is_some_and(|n| n != 0), "{word} is no bevel name");
            assert_eq!(bevel_tile(word), Some(*size), "{word}");
        }
        for (word, format) in ROTATION_3D_TILES {
            assert_eq!(rotation_3d_preset(word), Some(*format), "{word}");
        }
    }

    /// Until the reference's values are measured, every gallery holds only its "No ..." item.
    #[test]
    fn no_tile_ships_with_values_that_were_not_measured() {
        assert!(
            REFLECTION_TILES.is_empty()
                && GLOW_TILES.is_empty()
                && SOFT_EDGES_TILES.is_empty()
                && BEVEL_TILES.is_empty()
                && ROTATION_3D_TILES.is_empty()
        );
        for none in [
            reflection_preset("none").is_some(),
            glow_preset("NONE").is_some(),
            soft_edges_preset("none").is_some(),
            rotation_3d_preset("none").is_some(),
        ] {
            assert!(none);
        }
        assert!(glow_preset("glow_5_accent_1").is_none());
    }

    /// The numbers of the words of the pane, both ways.
    #[test]
    fn the_words_of_the_pane_and_their_numbers_go_both_ways() {
        for (word, n) in BEVELS {
            assert_eq!((bevel_type(word), bevel_word(n)), (Some(n), Some(word)));
        }
        for n in [8, 12, 13, u8::MAX] {
            assert_eq!(bevel_word(n), None, "{n}");
        }
        for (at, word) in MATERIALS.iter().enumerate() {
            let n = u8::try_from(at + 1).unwrap();
            assert_eq!((material_type(word), material_word(n)), (Some(n), Some(*word)));
        }
        for (at, word) in LIGHTS.iter().enumerate() {
            let n = u8::try_from(at + 1).unwrap();
            assert_eq!((lighting_type(word), lighting_word(n)), (Some(n), Some(*word)));
        }
        assert_eq!((material_word(0), material_word(12), lighting_word(0), lighting_word(16)), (None, None, None, None));
    }

    /// A number that is not finite never reaches a cell: `held` answers a number in range.
    #[test]
    fn a_number_that_is_not_finite_is_held_in_range() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let got = held(value, 1.0, 5.0);
            assert!(got.is_finite() && (1.0..=5.0).contains(&got), "{value} {got}");
        }
        assert_eq!((held(-1.0, 0.0, 10.0), held(11.0, 0.0, 10.0), held(5.0, 0.0, 10.0)), (0.0, 10.0, 5.0));
    }
}
