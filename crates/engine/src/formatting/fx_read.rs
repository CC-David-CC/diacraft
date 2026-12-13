//! What `shape.formatting` says of a shape's reflection, glow, soft edges, bevel and 3-D rotation: each **only while it is active**, as the shadow is shown
//! only when a shape shows one.
//!
//! **Active**: a glow, reflection or soft edge with a size above 0, a bevel with a top or a bottom type other than 0, a 3-D turn with a `RotationType` other than 0. The cells
//! are read as the renderer reads them: found by inheritance, a theme marker asked of the theme (the bottom bevel and the 3-D turn have no theme entry
//! and read the root's).
//!
//! **What is not painted is not shown**: a shape that paints no fill and no line shows no glow, soft edges or bevel (they take its silhouette); its
//! reflection and its turn still show when it has words, which both take part in. **A group answers with its own cells**, which is what the commands write, whether
//! or not its own sheet paints anything.
//!
//! **Units** are the commands': percent, points and degrees.

use diacraft_doc::{CellAddr, ShapeRef, SheetRef};

use super::effects::rounded;
use super::look::{Reader, pattern_shown};
use super::{Rgb, holds_words_with};

/// A reflection as the controls show it: percent, percent, points, points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReflectionLook {
    pub transparency: f64,
    pub size: f64,
    pub blur: f64,
    pub distance: f64,
}

/// A glow as the controls show it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlowLook {
    pub colour: Rgb,
    /// Points.
    pub size: f64,
    /// Percent.
    pub transparency: f64,
}

/// A bevel as the controls show it: the types, material and light as the numbers the cells hold, the lengths in points, the angle in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BevelLook {
    pub top_type: u8,
    pub top_width: f64,
    pub top_height: f64,
    pub bottom_type: u8,
    pub bottom_width: f64,
    pub bottom_height: f64,
    pub depth_colour: Rgb,
    pub depth_size: f64,
    pub contour_colour: Rgb,
    pub contour_size: f64,
    pub material: u8,
    pub lighting: u8,
    pub lighting_angle: f64,
}

/// A 3-D turn as the controls show it: the type, degrees, and points above the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation3dLook {
    pub rotation_type: u8,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub perspective: f64,
    pub keep_text_flat: bool,
    pub distance_from_ground: f64,
}

/// The five effects of a shape beside its shadow, each `None` while it is not active.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectLooks {
    pub reflection: Option<ReflectionLook>,
    pub glow: Option<GlowLook>,
    /// The size in points.
    pub soft_edges: Option<f64>,
    pub bevel: Option<BevelLook>,
    pub rotation_3d: Option<Rotation3dLook>,
    /// What the cells of the five effects hold, active or not.
    pub fields: EffectFields,
}

/// The fields of the reflection, the glow, the soft edges, the bevel and the 3-D rotation, **read whether or not the effect is active** (a field of an effect that is
/// off writes its cell, and the Format Shape pane shows it there). Percent, points and degrees, as the controls show them. `shape.formatting` does not answer these: its
/// keys are `null` for an effect that is off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectFields {
    pub reflection: ReflectionLook,
    pub glow: GlowLook,
    /// The soft edges' size in points.
    pub soft_edges: f64,
    pub bevel: BevelLook,
    pub rotation_3d: Rotation3dLook,
}

impl Default for EffectFields {
    /// What a shape with no cell of these reads, as the renderer does: no size, a white glow, a white depth and a black contour.
    fn default() -> Self {
        EffectFields {
            reflection: ReflectionLook { transparency: 0.0, size: 0.0, blur: 0.0, distance: 0.0 },
            glow: GlowLook { colour: Rgb(255, 255, 255), size: 0.0, transparency: 0.0 },
            soft_edges: 0.0,
            bevel: BevelLook {
                top_type: 0,
                top_width: 0.0,
                top_height: 0.0,
                bottom_type: 0,
                bottom_width: 0.0,
                bottom_height: 0.0,
                depth_colour: Rgb(255, 255, 255),
                depth_size: 0.0,
                contour_colour: Rgb(0, 0, 0),
                contour_size: 0.0,
                material: 0,
                lighting: 0,
                lighting_angle: 0.0,
            },
            rotation_3d: Rotation3dLook {
                rotation_type: 0,
                x: 0.0,
                y: 0.0,
                z: 0.0,
                perspective: 0.0,
                keep_text_flat: false,
                distance_from_ground: 0.0,
            },
        }
    }
}

/// A cell's number as a table number: 0 for none, a number past the table capped.
fn table(n: f64) -> u8 {
    if n.is_finite() { n.round().clamp(0.0, 255.0) as u8 } else { 0 }
}

/// `BevelLightingAngle` in degrees. The cell holds degrees with no unit, but a cell a file gives the unit `DEG` holds radians. A theme's
/// answer is in degrees whatever unit the cell that asks for it carries.
pub(crate) fn lighting_angle(r: &Reader<'_, '_>, sheet: &SheetRef) -> f64 {
    let addr = CellAddr::direct("BevelLightingAngle");
    let held = r.num(sheet, &addr, 0.0);
    let radians = !r.reads_theme(sheet, &addr)
        && r.res.resolve(sheet, &addr).and_then(|found| found.value.cell).and_then(|cell| cell.unit.as_deref()) == Some("DEG");
    rounded(if radians { held.to_degrees() } else { held }, 2)
}

/// The effects of the shape at `at`, its own cells (and what it inherits), as they show.
pub(super) fn effect_looks(r: &Reader<'_, '_>, at: &ShapeRef) -> EffectLooks {
    let sheet = SheetRef::Shape(at.clone());
    let num = |name: &str, default: f64| r.num(&sheet, &CellAddr::direct(name), default);
    let colour = |name: &str, default: Rgb| r.colour(&sheet, &CellAddr::direct(name)).unwrap_or(default);
    let points = |name: &str| rounded(num(name, 0.0) * 72.0, 4);
    let percent = |name: &str| rounded(num(name, 0.0) * 100.0, 2);
    let degrees = |name: &str| rounded(num(name, 0.0).to_degrees(), 2);
    let group = r.doc().shape(at).is_some_and(|shape| !shape.children.is_empty());
    let painted = group || pattern_shown(num("FillPattern", 0.0)) != 0.0 || pattern_shown(num("LinePattern", 0.0)) != 0.0;
    // The words are asked for only where an effect that takes them is active and nothing is painted.
    let words = || holds_words_with(&r.res, at);

    let fields = EffectFields {
        reflection: ReflectionLook {
            transparency: percent("ReflectionTrans"),
            size: percent("ReflectionSize"),
            blur: points("ReflectionBlur"),
            distance: points("ReflectionDist"),
        },
        glow: GlowLook { colour: colour("GlowColor", Rgb(255, 255, 255)), size: points("GlowSize"), transparency: percent("GlowColorTrans") },
        soft_edges: points("SoftEdgesSize"),
        bevel: BevelLook {
            top_type: table(num("BevelTopType", 0.0)),
            top_width: points("BevelTopWidth"),
            top_height: points("BevelTopHeight"),
            bottom_type: table(num("BevelBottomType", 0.0)),
            bottom_width: points("BevelBottomWidth"),
            bottom_height: points("BevelBottomHeight"),
            depth_colour: colour("BevelDepthColor", Rgb(255, 255, 255)),
            depth_size: points("BevelDepthSize"),
            contour_colour: colour("BevelContourColor", Rgb(0, 0, 0)),
            contour_size: points("BevelContourSize"),
            material: table(num("BevelMaterialType", 0.0)),
            lighting: table(num("BevelLightingType", 0.0)),
            lighting_angle: lighting_angle(r, &sheet),
        },
        rotation_3d: Rotation3dLook {
            rotation_type: table(num("RotationType", 0.0)),
            x: degrees("RotationXAngle"),
            y: degrees("RotationYAngle"),
            z: degrees("RotationZAngle"),
            perspective: degrees("Perspective"),
            keep_text_flat: num("KeepTextFlat", 0.0) != 0.0,
            distance_from_ground: points("DistanceFromGround"),
        },
    };
    let glow = (painted && num("GlowSize", 0.0) > 0.0).then_some(fields.glow);
    let soft_edges = (painted && num("SoftEdgesSize", 0.0) > 0.0).then_some(fields.soft_edges);
    let bevel = (painted && (fields.bevel.top_type != 0 || fields.bevel.bottom_type != 0)).then_some(fields.bevel);
    let reflection = (num("ReflectionSize", 0.0) > 0.0 && (painted || words())).then_some(fields.reflection);
    let rotation_3d = (fields.rotation_3d.rotation_type != 0 && (painted || words())).then_some(fields.rotation_3d);
    EffectLooks { reflection, glow, soft_edges, bevel, rotation_3d, fields }
}
