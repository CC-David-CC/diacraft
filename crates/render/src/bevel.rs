//! What a bevel and a 3-D solid are drawn with: the profile of each bevel type, as the solid builder takes it, and the light on each face.
//!
//! A bevel's **profile** is the cross-section of DiaCraft's own that `diacraft_doc::bevel::profile` gives its type: a path from the outer edge to the flat face. `craft-effects` runs
//! a profile the other way, from the face's edge to the side wall, in shares counted from the face, so the points are turned round and complemented here.
//!
//! **The light** is the rig of `BevelLightingType`, its key lights turned clockwise about the view axis by `BevelLightingAngle`, and **the surface** is the material of
//! `BevelMaterialType`, both from `diacraft_doc::bevel`'s tables. A face shows its colour by the rig's ambient share and the material's diffuse share of each key by how square the key
//! strikes it, tinted warm or cool, plus a highlight: the material's specular share of each key, sharpened by its shininess about the direction half way between the light and the
//! viewer, in white, or in the face's own colour for metal. The light is fixed to the viewer, so a turned face is lit by where it then faces.
//!
//! The light, the material and the angle count with a bevel type or a 3-D turn. A flat shape with neither, and a bevel whose cells are 0, are lit with the Three Point rig on
//! Matte (the owner's ruling (a)). A number the tables do not have is drawn the same way, and said.

use craft_effects::{Bevel, BevelProfile, BevelShape};
use diacraft_color::Rgba;
use diacraft_doc::bevel as table;
use diacraft_doc::{CellAddr, SheetRef};

use crate::read::Cx;
use crate::style::{FillLook, GradientSpec, Stop};

/// The points of an inch: a bevel is built in points.
const POINTS: f64 = 72.0;

/// The deepest extrusion and the highest and widest bevel read, 1584 points in inches (the range of the cells).
pub(crate) const MAX_LENGTH: f64 = 1584.0 / 72.0;

/// What a warm and a cool light multiply the red, green and blue of a face by: DiaCraft's own.
const WARM: [f64; 3] = [1.0, 0.94, 0.84];
const COOL: [f64; 3] = [0.86, 0.93, 1.0];

/// How much the dark edge material takes from a face turned a right angle from the front, a wall: a face between is darkened by as much as it is turned.
const DARK_EDGE: f64 = 0.5;

/// How much of a wall shows under the soft edge material.
const SOFT_WALL: f64 = 0.5;

/// The pen a wireframe's edges are stroked with, in paper inches: 0.75 points.
pub(crate) const WIRE_PEN: f64 = 0.75 / 72.0;

/// A rig with no key and a material that changes nothing, for the tables to fall back on; they hold both.
const NO_RIG: table::Rig = table::Rig { key: None, second: None, ambient: 1.0, tint: table::Tint::None };
const NO_MATERIAL: table::Material =
    table::Material { diffuse: 1.0, specular: 0.0, shininess: 0.0, opacity: 1.0, warm: false, metal: false, surface: table::Surface::Shaded };

/// One bevel of a solid, read from its cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Edge {
    /// How high the bevel stands, in paper inches. It counts in the solid's depth whether or not a bevel is drawn.
    pub height: f64,
    /// The bevel to draw, in points: with a width and a height above 0.
    pub bevel: Option<Bevel>,
}

/// The bevel whose type, width and height are the cells `names` of the shape at `at`, or `None` when its type is 0.
pub(crate) fn edge(cx: &Cx<'_, '_>, at: &SheetRef, names: (&str, &str, &str)) -> Option<Edge> {
    let (kind, width, height) = names;
    let kind = bevel_type(cx.num(at, kind));
    if kind == 0 {
        return None;
    }
    let length = |name: &str| cx.num(at, name).clamp(0.0, MAX_LENGTH);
    let (width, height) = (length(width), length(height));
    let bevel = crate_profile(kind).filter(|_| width > 0.0 && height > 0.0).map(|profile| Bevel {
        shape: BevelShape::Custom(profile),
        width: width * POINTS,
        height: height * POINTS,
        repeat: 1,
        space: 0.0,
        inside: true,
        both_sides: false,
    });
    Some(Edge { height, bevel })
}

/// The bevel type a type cell's number `kind` is drawn as: the nearest whole number, and a type outside the cell's range at the range's end, 0 to [`table::PROFILES`]; 0 (no
/// bevel) for a number that is not one.
fn bevel_type(kind: f64) -> i64 {
    if kind.is_finite() { kind.round().clamp(0.0, table::PROFILES as f64) as i64 } else { 0 }
}

/// The profile of the type `kind` as `craft-effects` takes it: from the face's edge, (0, 0), to the side wall, (1, 1), each point a share of the width and of the height counted from the
/// face outward. The profile runs from the outer edge to the face, in shares counted from the outer edge and the foot, so it is read from its end and each share is taken from 1.
pub(crate) fn crate_profile(kind: i64) -> Option<BevelProfile> {
    let points = table::profile(kind)?;
    let turned: Vec<(f64, f64)> = points.iter().rev().map(|&(a, u)| ((1.0 - a).clamp(0.0, 1.0), (1.0 - u).clamp(0.0, 1.0))).collect();
    BevelProfile::new(&turned)
}

/// The number a lighting or a material cell holds: its whole number nearest, 0 for what is no number.
fn table_number(value: f64) -> i64 {
    // The cast holds a number past an `i64` at its end, which no table has.
    if value.is_finite() { value.round() as i64 } else { 0 }
}

/// What of the light and the material of the bevels of the shape at `at` is not drawn as its cells say: a number the tables do not have, which is drawn as 0 is.
pub(crate) fn left_out(cx: &Cx<'_, '_>, at: &SheetRef) -> Option<&'static str> {
    let known = |name: &str, has: fn(i64) -> bool| {
        let number = table_number(cx.num(at, name));
        number == 0 || has(number)
    };
    (!(known("BevelLightingType", |n| table::rig(n).is_some()) && known("BevelMaterialType", |n| table::material(n).is_some())))
        .then_some("a bevel lit by a light or a material of a number there is none of, which is drawn with the Three Point light and Matte")
}

/// `BevelLightingAngle` in degrees. The cell holds degrees with no unit, and radians where its unit says degrees; a theme answers in degrees whatever the unit
/// of the cell that asks it.
fn lighting_angle(cx: &Cx<'_, '_>, at: &SheetRef) -> f64 {
    let addr = CellAddr::direct("BevelLightingAngle");
    let held = cx.num_at(at, &addr, 0.0);
    let radians = cx.res.resolve(at, &addr).is_some_and(|found| {
        !found.reads_theme() && found.value.cell.and_then(|cell| cell.unit.as_deref()).is_some_and(|unit| unit.eq_ignore_ascii_case("DEG"))
    });
    if radians { held.to_degrees() } else { held }
}

/// How much light a face takes: the share of its colour it shows and the highlight added to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Light {
    pub share: f64,
    pub gloss: f64,
}

impl Light {
    /// A face that shows its colour as it is.
    const FULL: Light = Light { share: 1.0, gloss: 0.0 };

    /// The light halfway among `lights`: what is laid under faces of different light.
    pub(crate) fn mean(lights: &[Light]) -> Light {
        let count = lights.len().max(1) as f64;
        Light { share: lights.iter().map(|l| l.share).sum::<f64>() / count, gloss: lights.iter().map(|l| l.gloss).sum::<f64>() / count }
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// How the faces of a solid are lit: the rig, the material and the angle the rig is turned by, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shading {
    rig: table::Rig,
    material: table::Material,
    angle: f64,
}

impl Shading {
    /// The Three Point rig on Matte at angle 0 ((a)): what a bevel whose cells are 0 is lit with, and a flat shape with no bevel type.
    pub(crate) fn stand_in() -> Shading {
        Shading::of(0, 0, 0.0)
    }

    /// The rig of `BevelLightingType` `lighting` and the material of `BevelMaterialType` `material`, each the stand-in where the tables have no such number, with the rig turned by
    /// `angle` degrees.
    fn of(lighting: i64, material: i64, angle: f64) -> Shading {
        let rig = table::rig(lighting).or_else(|| table::rig(1)).unwrap_or(NO_RIG);
        let material = table::material(material).or_else(|| table::material(1)).unwrap_or(NO_MATERIAL);
        Shading { rig, material, angle }
    }

    /// The light the cells of the shape at `at` give a bevel.
    pub(crate) fn read(cx: &Cx<'_, '_>, at: &SheetRef) -> Shading {
        let number = |name: &str| table_number(cx.num(at, name));
        Shading::of(number("BevelLightingType"), number("BevelMaterialType"), lighting_angle(cx, at))
    }

    /// The light on a face whose unit `normal` is in view space (x right, y down, z toward the viewer). `along` is how much of the normal lies along the depth of the solid: 1 on the
    /// front or the back face, 0 on a wall.
    pub(crate) fn light(&self, normal: [f64; 3], along: f64) -> Light {
        if self.material.surface == table::Surface::Unshaded {
            return Light::FULL;
        }
        let (mut struck, mut gloss) = (0.0, 0.0);
        for key in self.rig.key.iter().chain(self.rig.second.iter()) {
            let toward = table::direction(key.azimuth + self.angle);
            let strike = dot(normal, toward);
            // A face turned from a key takes nothing of it, and one whose normal is no number takes the ambient share alone.
            if strike.is_nan() || strike <= 0.0 {
                continue;
            }
            struck += key.share * strike.min(1.0);
            if self.material.specular > 0.0 {
                // Half way between the light and the viewer, who is along z.
                let half = [toward[0], toward[1], toward[2] + 1.0];
                let length = dot(half, half).sqrt();
                if length > 0.0 {
                    gloss += self.material.specular * key.share * (dot(normal, half) / length).clamp(0.0, 1.0).powf(self.material.shininess);
                }
            }
        }
        let mut share = self.rig.ambient + self.material.diffuse * struck;
        if self.material.surface == table::Surface::DarkEdges {
            share *= 1.0 - DARK_EDGE * (1.0 - along.abs().min(1.0));
        }
        Light { share, gloss }
    }

    /// What the light multiplies the red, green and blue by: the rig's tint, and the warm of warm matte. An unshaded face keeps its colour.
    fn tint(&self) -> [f64; 3] {
        if self.material.surface == table::Surface::Unshaded {
            return [1.0; 3];
        }
        let rig = match self.rig.tint {
            table::Tint::None => [1.0; 3],
            table::Tint::Warm => WARM,
            table::Tint::Cool => COOL,
        };
        if self.material.warm { [rig[0] * WARM[0], rig[1] * WARM[1], rig[2] * WARM[2]] } else { rig }
    }

    /// The colour a face of `base` shows in the light `light`, as clear as the material is.
    pub(crate) fn colour(&self, base: Rgba, light: Light) -> Rgba {
        let held = |v: f64| if v.is_nan() { 0 } else { v.round().clamp(0.0, 255.0) as u8 };
        let [r, g, b] = self.tint();
        let channel = |value: u8, tint: f64| {
            let value = f64::from(value);
            // Metal's highlight is its own colour; any other material's is the light's.
            let shine = if self.material.metal { value } else { 255.0 };
            held((value * light.share + shine * light.gloss) * tint)
        };
        Rgba { r: channel(base.r, r), g: channel(base.g, g), b: channel(base.b, b), a: held(f64::from(base.a) * self.material.opacity) }
    }

    /// The colour of a wall of `base`: fainter where the material's edges are soft.
    pub(crate) fn wall(&self, base: Rgba, light: Light) -> Rgba {
        let colour = self.colour(base, light);
        if self.soft_walls() { Rgba { a: (f64::from(colour.a) * SOFT_WALL).round() as u8, ..colour } } else { colour }
    }

    /// The fill as the light shows it, every colour of it lit. A master's fill pattern keeps the colours of its own shapes.
    pub(crate) fn fill(&self, fill: &FillLook, light: Light) -> FillLook {
        let lit = |colour: Rgba| self.colour(colour, light);
        match fill {
            FillLook::None => FillLook::None,
            FillLook::Solid(colour) => FillLook::Solid(lit(*colour)),
            FillLook::Gradient(spec) => {
                let stops = spec.stops.iter().map(|stop| Stop { color: lit(stop.color), ..*stop }).collect();
                FillLook::Gradient(GradientSpec { stops, ..spec.clone() })
            }
            FillLook::Pattern { number, fore, back } => FillLook::Pattern { number: *number, fore: lit(*fore), back: lit(*back) },
            FillLook::Custom { used, fore } => FillLook::Custom { used: used.clone(), fore: lit(*fore) },
        }
    }

    /// Whether the faces hide what is behind them.
    pub(crate) fn opaque(&self) -> bool {
        self.material.opacity >= 1.0
    }

    /// Whether the walls fade (soft edges).
    pub(crate) fn soft_walls(&self) -> bool {
        self.material.surface == table::Surface::SoftEdges
    }

    /// Whether only the edges of the faces are drawn.
    pub(crate) fn wireframe(&self) -> bool {
        self.material.surface == table::Surface::Wireframe
    }
}

/// What lies over a picture on a lit face, whose own colours cannot be lit one by one: black where the light is dimmer than the picture, white where it is brighter, `None` where it is
/// neither.
pub(crate) fn veil(light: Light) -> Option<Rgba> {
    let (colour, strength) = if light.share < 1.0 { (Rgba::BLACK, 1.0 - light.share) } else { (Rgba::WHITE, light.share - 1.0) };
    let alpha = if strength.is_nan() { 0 } else { (strength.clamp(0.0, 1.0) * 255.0).round() as u8 };
    (alpha > 0).then_some(Rgba { a: alpha, ..colour })
}

/// The colour a bevel's faces are made of: the shape's own, or the middle of a gradient's stops. `None` for a shape with no fill, whose bevel has nothing to show.
pub(crate) fn base_colour(fill: &FillLook) -> Option<Rgba> {
    let opaque = |colour: Rgba| (colour.a > 0).then_some(colour);
    match fill {
        FillLook::None => None,
        FillLook::Solid(colour) => opaque(*colour),
        FillLook::Pattern { fore, .. } | FillLook::Custom { fore, .. } => opaque(*fore),
        FillLook::Gradient(spec) => {
            let count = spec.stops.len();
            if count == 0 {
                return None;
            }
            let mean = |channel: fn(&Rgba) -> u8| spec.stops.iter().map(|stop| u32::from(channel(&stop.color))).sum::<u32>() / count as u32;
            let (r, g, b, a) = (mean(|c| c.r), mean(|c| c.g), mean(|c| c.b), mean(|c| c.a));
            opaque(Rgba {
                r: u8::try_from(r).unwrap_or(u8::MAX),
                g: u8::try_from(g).unwrap_or(u8::MAX),
                b: u8::try_from(b).unwrap_or(u8::MAX),
                a: u8::try_from(a).unwrap_or(u8::MAX),
            })
        }
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! The bevel type a cell's number is drawn as. Its harness of the shade of a lit face (`shaded`) went with that function, which
    //! replaced by `Shading::colour`.
    //!
    //! The colour of a lit face (`Shading::colour`), the veil over a picture on it (`veil`) and the light on a face (`Shading::light`: its share
    //! and its gloss, and a normal that is no number). Each takes its rig and its material from the real tables, `diacraft_doc::bevel::rig` and `material`, by a symbolic number.
    //! The light's harnesses are split by the rig's keys (one, two, none) and by whether the material has a specular share: every rig and material at once took 400 to 500 s,
    //! past the 300 s `cargo xtask kani` gives a harness. Of the split ones, a rig of one key on a material with a specular share took 400 s, and the rig of two keys
    //! (`BevelLightingType` 13) on either kind of material 260 to 270 s, too near that limit: they are not kept (see below).
    //! **The direction of a key** is a sine and a cosine, which Kani over-approximates by any number from −1 to 1, so the laws of `light` are proved for a key from any
    //! direction, not only the one the rig and the angle give. **The sharpness of a highlight** is a power, `f64::powf`, whose model in Kani gives any number at all: the
    //! harnesses of `light` stub it by any number from 0 to 1 (`a_power_from_0_to_1`), which is what a power of a base from 0 to 1 to an exponent from 0 up is, and the stub
    //! asserts that every power `light` takes is of such a base and exponent. The length of the half-way direction, a square root, is stubbed by any finite number from 0 up
    //! (`a_root_from_0_up`, which asserts its square is a finite number from 0 up): the laws hold for any length.
    //!
    //! **Not proved here:** `Shading::light` of a face whose normal is a number, for a rig of one key on a material with a specular share, and for the rig of two keys (the
    //! times above; a normal that is no number is proved for every rig); `diacraft_doc::bevel::profile` (the round profiles are made by sines and cosines; the others are
    //! constants, and the unit tests read every one); `table_number` and `Light::mean` (one guard each: a number that is not finite is 0, and the mean of no light divides
    //! by 1).
    use super::*;

    /// A rig and a material picked from the real tables by a symbolic number each: every `BevelLightingType` (1 to 15) and `BevelMaterialType` (1 to 11) number they have,
    /// and 0 and one past each end, which `Shading::of` gives the stand-in for.
    fn any_shading(angle: f64) -> Shading {
        let (lighting, material): (i64, i64) = (kani::any(), kani::any());
        kani::assume((-1..=16).contains(&lighting) & (-1..=12).contains(&material));
        Shading::of(lighting, material, angle)
    }

    /// A component of a face's normal: any number from −1 to 1, or NaN.
    fn any_component() -> f64 {
        let v: f64 = kani::any();
        kani::assume(v.is_nan() || (-1.0..=1.0).contains(&v));
        v
    }

    /// The whole share of the rig's keys: what a face struck square by every key takes of them.
    fn keys_share(rig: &table::Rig) -> f64 {
        rig.key.map_or(0.0, |k| k.share) + rig.second.map_or(0.0, |k| k.share)
    }

    /// What `f64::powf` gives in the harnesses of `light`, for Kani's own model of a power gives any number at all: a number from 0 to 1, as every power of a base from 0 to 1
    /// to an exponent from 0 up is. It asserts that each power `light` takes is of such a base and exponent, so it stands for every call it replaces.
    fn a_power_from_0_to_1(base: f64, exponent: f64) -> f64 {
        assert!((0.0..=1.0).contains(&base) & (exponent >= 0.0) & exponent.is_finite());
        let power: f64 = kani::any();
        kani::assume((0.0..=1.0).contains(&power));
        power
    }

    /// `Shading::colour` for every rig and material of the tables, **every** colour, and every light whose share and gloss are each a number from 0 up or NaN (`light` gives
    /// numbers from 0 up, see below): no channel is made of a NaN (Kani's NaN checks hold: no product or sum in it makes one), and a share or a gloss that is NaN makes the red,
    /// green and blue 0, not a cast of a NaN; the alpha is the colour's own times the material's opacity, so never more than the colour's own, and the colour's own for an opaque
    /// material; a share up to 1 with no gloss never brightens a channel; an unshaded material in the full light keeps the colour's red, green and blue.
    #[kani::proof]
    fn a_lit_faces_colour_is_never_clearer_than_its_own_and_a_dim_light_never_brightens_it() {
        let shading = any_shading(0.0);
        let base = Rgba { r: kani::any(), g: kani::any(), b: kani::any(), a: kani::any() };
        let light = Light { share: kani::any(), gloss: kani::any() };
        let from_0_up = |v: f64| v.is_nan() || (v >= 0.0 && v.is_finite());
        kani::assume(from_0_up(light.share) & from_0_up(light.gloss));
        let got = shading.colour(base, light);
        assert!(got.a <= base.a);
        if shading.opaque() {
            assert!(got.a == base.a);
        }
        let pairs = [(base.r, got.r), (base.g, got.g), (base.b, got.b)];
        if light.share.is_nan() || light.gloss.is_nan() {
            assert!((got.r == 0) & (got.g == 0) & (got.b == 0));
        }
        if light.share <= 1.0 && light.gloss == 0.0 {
            assert!((pairs[0].1 <= pairs[0].0) & (pairs[1].1 <= pairs[1].0) & (pairs[2].1 <= pairs[2].0));
        }
        if shading.material.surface == table::Surface::Unshaded && light == Light::FULL {
            assert!((got.r == base.r) & (got.g == base.g) & (got.b == base.b));
        }
        kani::cover!(light.share.is_nan(), "a share that is no number");
        kani::cover!((light.share > 1.0) & (light.gloss > 0.0) & (got.r == 255), "a bright, glossy face");
        kani::cover!((got.a < base.a) & (got.r > 0), "a clear material");
        kani::cover!(shading.material.metal & (light.gloss > 0.0) & (got.g > 0), "a metal's highlight");
    }

    /// `veil` for **every** light, NaN and the infinities included: no veil exactly when the share is NaN or its alpha rounds to 0 (the share within half a step of 255 of 1);
    /// a veil is never clear, and it is black for a share below 1 and white above it; a share of 0 or less is opaque black, and one of 2 or more opaque white.
    #[kani::proof]
    fn a_pictures_veil_is_none_exactly_when_its_alpha_rounds_to_0() {
        let light = Light { share: kani::any(), gloss: kani::any() };
        let got = veil(light);
        let off = (light.share - 1.0).abs();
        assert!(got.is_none() == (light.share.is_nan() || off * 255.0 < 0.5));
        if let Some(colour) = got {
            assert!(colour.a > 0);
            let side = if light.share < 1.0 { Rgba::BLACK } else { Rgba::WHITE };
            assert!(colour == Rgba { a: colour.a, ..side });
            if light.share <= 0.0 {
                assert!(colour == Rgba::BLACK);
            }
            if light.share >= 2.0 {
                assert!(colour == Rgba::WHITE);
            }
        }
        kani::cover!(light.share.is_nan(), "a share that is no number");
        kani::cover!((light.share != 1.0) & got.is_none(), "a share too near 1 to veil");
        kani::cover!(got.is_some_and(|c| (c.a > 0) & (c.a < 255) & (c.r == 255)), "a faint white veil");
    }

    /// The `BevelLightingType` numbers of a rig of one key: 1 to 11, 14 and 15, and -1, 0 and 16, which take the stand-in rig (1).
    const ONE_KEY: [i64; 16] = [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14, 15, 16];
    /// The rig of no key.
    const NO_KEY: [i64; 1] = [12];
    /// The rigs of two keys and of none.
    const TWO_OR_NO_KEYS: [i64; 2] = [12, 13];
    /// The `BevelMaterialType` numbers of a material with no specular share: 1, 2 and 5 to 8, and -1, 0 and 12, which take the stand-in material (1).
    const MATTE: [i64; 9] = [-1, 0, 1, 2, 5, 6, 7, 8, 12];
    /// Every `BevelMaterialType` number of the table, and -1, 0 and 12.
    const EVERY_MATERIAL: [i64; 14] = [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

    /// One number of `list`, picked by a symbolic index.
    fn pick(list: &[i64]) -> i64 {
        let i: usize = kani::any();
        kani::assume(i < list.len());
        list[i]
    }

    /// What `f64::sqrt` gives in the harnesses of `light`: any finite number from 0 up, as the root of a finite number from 0 up is. It asserts that each root `light` takes
    /// is of such a number. (The laws of `light` hold for a half-way direction of any length, so the root's exact value is not needed, and its model is costly.)
    fn a_root_from_0_up(square: f64) -> f64 {
        assert!((square >= 0.0) & square.is_finite());
        let root: f64 = kani::any();
        kani::assume((root >= 0.0) & root.is_finite());
        root
    }

    /// A face of the rigs `lightings` and the materials `materials`, turned by any angle (NaN and the infinities too), with a normal whose components are each from −1 to 1
    /// or NaN and any `along`, and the light `light` gives it.
    fn lit_face(lightings: &[i64], materials: &[i64]) -> (Shading, Light) {
        let shading = Shading::of(pick(lightings), pick(materials), kani::any());
        let normal = [any_component(), any_component(), any_component()];
        (shading, shading.light(normal, kani::any()))
    }

    /// The laws of the light `got` of `shading` on a face whose normal is no NaN or is: an unshaded material gives the full light; for any other, the share is at least the
    /// rig's ambient one (half of it under dark edges), so never below 0, and at most the ambient one plus the material's diffuse share of the keys' whole share; the gloss is
    /// from 0 up to the material's specular share of the keys' whole share, and none for a material with no specular share.
    fn light_laws(shading: &Shading, got: Light) {
        let (rig, material) = (shading.rig, shading.material);
        if material.surface == table::Surface::Unshaded {
            assert!(got == Light::FULL);
            return;
        }
        let floor = if material.surface == table::Surface::DarkEdges { rig.ambient * (1.0 - DARK_EDGE) } else { rig.ambient };
        assert!(got.share >= floor);
        assert!(got.share >= 0.0);
        assert!(got.share <= rig.ambient + material.diffuse * keys_share(&rig));
        assert!(got.gloss >= 0.0);
        assert!(got.gloss <= material.specular * keys_share(&rig));
        if material.specular == 0.0 {
            assert!(got.gloss == 0.0);
        }
    }

    /// `Shading::light` (see `light_laws`) for every rig of one key and every material with no specular share, every angle, normal and `along`, with the key's direction
    /// from any sine and cosine (see the module's note).
    #[kani::proof]
    #[kani::unwind(3)]
    #[kani::stub(f64::powf, a_power_from_0_to_1)]
    #[kani::stub(f64::sqrt, a_root_from_0_up)]
    fn a_face_lit_by_one_key_on_a_matte_material_takes_its_ambient_light_up_to_the_keys() {
        let (shading, got) = lit_face(&ONE_KEY, &MATTE);
        light_laws(&shading, got);
        let ambient = shading.rig.ambient;
        kani::cover!(got.share > ambient + 0.1, "a face the key strikes");
        kani::cover!((shading.material.surface == table::Surface::DarkEdges) & (got.share < ambient), "a dark edge");
    }

    /// `Shading::light` (see `light_laws`) for the rig of no key and every material, every angle, normal and `along`: the share is the ambient one, darkened by at most half
    /// under dark edges, and there is no gloss.
    #[kani::proof]
    #[kani::unwind(3)]
    #[kani::stub(f64::powf, a_power_from_0_to_1)]
    #[kani::stub(f64::sqrt, a_root_from_0_up)]
    fn a_face_lit_by_no_key_takes_its_ambient_light_alone() {
        let (shading, got) = lit_face(&NO_KEY, &EVERY_MATERIAL);
        light_laws(&shading, got);
        if shading.material.surface != table::Surface::Unshaded {
            assert!((got.share <= shading.rig.ambient) & (got.gloss == 0.0));
        }
        kani::cover!((shading.material.surface == table::Surface::DarkEdges) & (got.share < shading.rig.ambient), "a dark edge");
    }

    /// `Shading::light` of a normal with a component that is no number, every other from −1 to 1 or NaN, for the rigs `lightings` and every material, angle and `along`: no
    /// key strikes it, so it takes the ambient share alone (darkened by at most half under dark edges) and no gloss; an unshaded material gives the full light.
    fn ambient_alone_for_a_nan_normal(lightings: &[i64]) -> (Shading, Light) {
        let shading = Shading::of(pick(lightings), pick(&EVERY_MATERIAL), kani::any());
        let mut normal = [any_component(), any_component(), any_component()];
        let nan: usize = kani::any();
        kani::assume(nan < 3);
        normal[nan] = f64::NAN;
        let got = shading.light(normal, kani::any());
        let (rig, material) = (shading.rig, shading.material);
        if material.surface == table::Surface::Unshaded {
            assert!(got == Light::FULL);
        } else {
            assert!(got.gloss == 0.0);
            if material.surface == table::Surface::DarkEdges {
                assert!((got.share >= rig.ambient * (1.0 - DARK_EDGE)) & (got.share <= rig.ambient));
            } else {
                assert!(got.share == rig.ambient);
            }
        }
        (shading, got)
    }

    /// `ambient_alone_for_a_nan_normal` for every rig of one key.
    #[kani::proof]
    #[kani::unwind(3)]
    #[kani::stub(f64::powf, a_power_from_0_to_1)]
    #[kani::stub(f64::sqrt, a_root_from_0_up)]
    fn a_normal_that_is_no_number_takes_the_ambient_light_of_one_key_alone() {
        let (shading, got) = ambient_alone_for_a_nan_normal(&ONE_KEY);
        kani::cover!((shading.material.surface == table::Surface::Shaded) & (got.share < 0.5), "a dim rig");
    }

    /// `ambient_alone_for_a_nan_normal` for the rigs of two keys and of none.
    #[kani::proof]
    #[kani::unwind(3)]
    #[kani::stub(f64::powf, a_power_from_0_to_1)]
    #[kani::stub(f64::sqrt, a_root_from_0_up)]
    fn a_normal_that_is_no_number_takes_the_ambient_light_of_two_keys_or_none_alone() {
        let (shading, got) = ambient_alone_for_a_nan_normal(&TWO_OR_NO_KEYS);
        kani::cover!((shading.rig.second.is_some()) & (got.share < 0.5), "the rig of two keys");
    }

    /// The bevel type for **every** number, NaN and both infinities included: 0 to 12; 0 for a number that is not one; a whole number from 0 to 12 is itself, and a number
    /// past either end of the range is that end.
    #[kani::proof]
    fn a_bevel_type_cell_of_any_number_is_drawn_as_a_type_from_0_to_12() {
        let kind: f64 = kani::any();
        let got = bevel_type(kind);
        assert!((0..=table::PROFILES).contains(&got));
        if !kind.is_finite() {
            assert!(got == 0);
        } else if kind <= 0.0 {
            assert!(got == 0);
        } else if kind >= table::PROFILES as f64 {
            assert!(got == table::PROFILES);
        } else {
            assert!((got as f64 - kind).abs() <= 0.5);
        }
        if kind.is_finite() && kind.fract() == 0.0 && (0.0..=table::PROFILES as f64).contains(&kind) {
            assert!(got as f64 == kind);
        }
        kani::cover!(kind.is_nan(), "not a number");
        kani::cover!((kind > 0.0) & (kind < 1.0), "a number below 1");
        kani::cover!(kind > 12.5, "past the range");
        kani::cover!(got == 7, "a type inside the range");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every profile of the table is one `craft-effects` takes, and it starts at the face's edge: a profile read from the wrong end would start at the outer edge.
    #[test]
    fn every_profile_is_one_the_solid_builder_takes_and_runs_from_the_face_outward() {
        for kind in 1..=table::PROFILES {
            let made = crate_profile(kind).expect("a profile the crate takes");
            let ours = table::profile(kind).expect("a profile");
            let points: Vec<(f64, f64)> = made.points().collect();
            assert_eq!(points.len(), ours.len(), "type {kind}");
            // The crate's first point is the table's last, taken from 1, and its last point is the table's first.
            let (a, u) = ours[ours.len() - 2];
            let (x, y) = points[1];
            assert!((x - (1.0 - a)).abs() < 1.0e-3 && (y - (1.0 - u)).abs() < 1.0e-3, "type {kind}: {points:?}");
        }
        assert!(crate_profile(0).is_none() && crate_profile(13).is_none());
    }

    /// The Three Point rig lights a face turned square to the viewer by 0.88 and one tilted toward its upper left key by more, one away by less.
    #[test]
    fn the_stand_in_rig_lights_a_flat_face_by_88_hundredths() {
        let shading = Shading::stand_in();
        let share = |n: [f64; 3]| shading.light(n, 1.0).share;
        assert!((share([0.0, 0.0, 1.0]) - 0.8803).abs() < 1.0e-3, "{}", share([0.0, 0.0, 1.0]));
        let slope = std::f64::consts::FRAC_1_SQRT_2;
        assert!(share([-slope, 0.0, slope]) > share([0.0, 0.0, 1.0]));
        assert!(share([slope, 0.0, slope]) < share([0.0, 0.0, 1.0]));
        assert_eq!(share([f64::NAN, 0.0, 1.0]), 0.35);
    }

    /// Every rig and material gives every face a light that is a number, and a colour.
    #[test]
    fn every_rig_and_material_lights_every_face_with_a_number() {
        let faces = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], [f64::NAN, f64::INFINITY, 0.0]];
        for lighting in -1..=16 {
            for material in -1..=12 {
                for angle in [0.0, 90.0, 359.9, 1.0e300] {
                    let shading = Shading::of(lighting, material, angle);
                    for normal in faces {
                        let light = shading.light(normal, normal[2]);
                        assert!(!light.share.is_nan() && !light.gloss.is_nan(), "{lighting} {material} {angle} {normal:?}: {light:?}");
                        let _ = shading.colour(Rgba::rgb(10, 200, 250), light);
                    }
                }
            }
        }
    }

    #[test]
    fn a_colour_is_taken_by_a_share_and_held_to_the_channels() {
        let matte = Shading::stand_in();
        let by = |share: f64| Light { share, gloss: 0.0 };
        assert_eq!(matte.colour(Rgba::rgb(100, 200, 250), by(0.5)), Rgba::rgb(50, 100, 125));
        assert_eq!(matte.colour(Rgba::rgb(100, 200, 250), by(2.0)), Rgba::rgb(200, 255, 255));
        assert_eq!(matte.colour(Rgba::rgba(100, 200, 250, 7), by(0.0)), Rgba::rgba(0, 0, 0, 7));
        assert_eq!(matte.colour(Rgba::rgb(100, 200, 250), by(f64::NAN)), Rgba::rgb(0, 0, 0));
    }
}
