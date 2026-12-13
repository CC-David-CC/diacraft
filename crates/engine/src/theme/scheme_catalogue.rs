//! The twelve effect and connector schemes that are not themes, 1201 to 1212, as data (the design of the theme schemes,
//! whose section 4 gives every number below; lengths are EMU, modifiers and alphas 100000ths, directions 60000ths of a
//! degree). **They are originals** (`docs/provenance.md`).
//!
//! A scheme names no colour of its own: each colour is the placeholder colour, the theme's light colour or black at an alpha, and the
//! theme's dark colour in the third font, which a scheme takes from the themes (`kit.rs` `fonts`), so that the words on a plain colour
//! keep reading. Its lists have the roles of the themes', so that every style variant gives a sensible look under every scheme.
//!
//! Each scheme is made into a whole theme part, of which only its lists are ever copied into a drawing: the colours and typefaces
//! the part is made with are placeholders no drawing sees.

use std::sync::Arc;

use diacraft_color::{ColorTransform as T, Rgba, SchemeSlot};
use diacraft_doc::{
    BevelEntry, CameraEntry, EffectEntry, FillEntry, FillProps, FillToRect, GlowEntry, GradientKind, LightRigEntry, LineEx, ReflectionEntry,
    Rotation3d, Scene3dEntry, SchemeId, ShadowEntry, Shape3dEntry, StyleLists, ThemeBase, ThemeColour, ThemeEntries, ThemeStop,
};
use diacraft_vsdx::{ThemeDef, theme_part_bytes};

use super::kit::{background_gradient_fills, connector_background_fills, fonts, gradient_of, line, line_extensions};
use super::schemes::OfferedScheme;

/// A colour of a scheme.
#[derive(Clone, Copy)]
enum Tone {
    /// `phClr`, with these modifiers.
    Ph(&'static [T]),
    /// `lt1`, with these modifiers.
    Light(&'static [T]),
    /// Black at this alpha: a neutral shadow.
    Black(i32),
}

impl Tone {
    fn colour(self) -> ThemeColour {
        match self {
            Tone::Ph(m) => ThemeColour { base: ThemeBase::Slot(SchemeSlot::PhClr), modifiers: m.to_vec() },
            Tone::Light(m) => ThemeColour { base: ThemeBase::Slot(SchemeSlot::Lt1), modifiers: m.to_vec() },
            Tone::Black(alpha) => ThemeColour { base: ThemeBase::Rgb(Rgba::BLACK), modifiers: vec![T::Alpha(alpha)] },
        }
    }
}

/// The stops of a gradient: each a place (0 to 1) and a colour.
type Stops = &'static [(f64, Tone)];

/// A fill of a scheme.
#[derive(Clone, Copy)]
enum Paint {
    Solid(Tone),
    /// A linear gradient at this angle, in degrees.
    Linear(f64, Stops),
    /// A circular path gradient with this focus rectangle.
    Radial(FillToRect, Stops),
}

impl Paint {
    fn entry(self) -> FillEntry {
        let stops = |s: Stops| s.iter().map(|&(pos, tone)| ThemeStop { pos, colour: tone.colour() }).collect();
        match self {
            Paint::Solid(tone) => FillEntry::Solid(tone.colour()),
            Paint::Linear(degrees, s) => gradient_of(stops(s), GradientKind::Linear { degrees }),
            Paint::Radial(focus, s) => gradient_of(stops(s), GradientKind::Circle { focus: Some(focus) }),
        }
    }
}

const TOP_CENTRE: FillToRect = FillToRect { l: 50_000, t: 0, r: 50_000, b: 100_000 };
const TOP_LEFT: FillToRect = FillToRect { l: 0, t: 0, r: 100_000, b: 100_000 };

/// What an effect entry holds.
#[derive(Clone, Copy)]
struct Fx {
    /// Radius and colour.
    glow: Option<(i64, Tone)>,
    /// Blur, distance, direction and colour.
    shadow: Option<(i64, i64, i64, Tone)>,
    /// Blur, start alpha, end position and distance.
    reflection: Option<(i64, i64, i64, i64)>,
    /// Radius.
    soft_edge: Option<i64>,
    /// Preset, width and height of the top bevel.
    bevel: Option<(&'static str, i64, i64)>,
}

/// An entry with no effect: an empty `a:effectLst`.
const NONE: Fx = Fx { glow: None, shadow: None, reflection: None, soft_edge: None, bevel: None };

const fn shadow(blur: i64, dist: i64, dir: i64, tone: Tone) -> Fx {
    Fx { shadow: Some((blur, dist, dir, tone)), ..NONE }
}

const fn glow(radius: i64, tone: Tone) -> Fx {
    Fx { glow: Some((radius, tone)), ..NONE }
}

const fn reflection(blur: i64, start_alpha: i64, end_pos: i64, dist: i64) -> Fx {
    Fx { reflection: Some((blur, start_alpha, end_pos, dist)), ..NONE }
}

const fn soft_edge(radius: i64) -> Fx {
    Fx { soft_edge: Some(radius), ..NONE }
}

const fn bevelled(entry: Fx, preset: &'static str, width: i64, height: i64) -> Fx {
    Fx { bevel: Some((preset, width, height)), ..entry }
}

/// How a scheme's bevels are lit and what they are made of.
#[derive(Clone, Copy)]
struct Surface {
    rig: &'static str,
    direction: &'static str,
    material: &'static str,
    /// The contour's width and colour.
    contour: Option<(i64, Tone)>,
}

impl Fx {
    /// The entry the theme part writes. A bevel carries its scheme's `surface` in an `a:scene3d` and an `a:sp3d`.
    fn entry(self, surface: Option<Surface>) -> EffectEntry {
        let bevel = self.bevel.zip(surface);
        EffectEntry {
            outer_shadow: self.shadow.map(|(blur_emu, dist_emu, dir, tone)| ShadowEntry {
                blur_emu,
                dist_emu,
                dir,
                scale_x: 1.0,
                scale_y: 1.0,
                skew_x: 0,
                skew_y: 0,
                colour: tone.colour(),
            }),
            has_inner_shadow: false,
            glow: self.glow.map(|(radius_emu, tone)| Box::new(GlowEntry { radius_emu, colour: tone.colour() })),
            soft_edge_emu: self.soft_edge,
            reflection: self.reflection.map(|(blur_emu, start_alpha, end_pos, dist_emu)| {
                // Every reflection is a mirror image below the shape, fading downwards.
                Box::new(ReflectionEntry {
                    blur_emu,
                    start_alpha,
                    start_pos: 0,
                    end_alpha: 0,
                    end_pos,
                    dist_emu,
                    dir: 5_400_000,
                    fade_dir: 5_400_000,
                    scale_x: 100_000,
                    scale_y: -100_000,
                    skew_x: 0,
                    skew_y: 0,
                    align: "bl".to_owned(),
                    rotate_with_shape: false,
                })
            }),
            scene3d: bevel.map(|(_, s)| {
                Box::new(Scene3dEntry {
                    camera: CameraEntry { preset: "orthographicFront".to_owned(), rotation: None },
                    light_rig: LightRigEntry { rig: s.rig.to_owned(), direction: s.direction.to_owned(), rotation: Some(Rotation3d::default()) },
                })
            }),
            sp3d: bevel.map(|((preset, width_emu, height_emu), s)| {
                Box::new(Shape3dEntry {
                    material: Some(s.material.to_owned()),
                    contour_width_emu: s.contour.map(|(width, _)| width),
                    bevel_top: Some(BevelEntry { width_emu, height_emu, preset: preset.to_owned() }),
                    contour_colour: s.contour.map(|(_, tone)| tone.colour()),
                    ..Shape3dEntry::default()
                })
            }),
        }
    }
}

/// The connector half of a scheme.
struct ConnectorHalf {
    /// The widths of lines 1 to 3.
    widths: [i64; 3],
    colour: Tone,
    cap: &'static str,
    rounding: i64,
    /// The size of both arrowheads, 0 to 6.
    arrow_size: u32,
    effects: [Fx; 3],
}

/// A scheme: an entry of the catalogue.
struct SchemeRecipe {
    id: &'static str,
    name: &'static str,
    number: u32,
    /// The six fills.
    fills: [Paint; 6],
    /// The widths of lines 1 to 5.
    widths: [i64; 5],
    edge: Tone,
    cap: &'static str,
    rounding: i64,
    surface: Option<Surface>,
    /// Effects 1, 3, 4 and 5. Entries 2 and 6 are empty in every scheme.
    effects: [Fx; 4],
    connector: ConnectorHalf,
}

/// The six fills of a scheme whose fills 1 and 6 are the plain colour and the light colour.
const fn fills(second: Paint, third: Paint, fourth: Paint, dark: &'static [T]) -> [Paint; 6] {
    [Paint::Solid(PH), second, third, fourth, Paint::Solid(Tone::Ph(dark)), Paint::Solid(Tone::Light(&[]))]
}

/// A solid fill of a tint of the colour.
const fn pale(tint: &'static [T]) -> Paint {
    Paint::Solid(Tone::Ph(tint))
}

const PH: Tone = Tone::Ph(&[]);

/// The deep shade of the colour Barkprint's shadows are printed in.
const BARK: Tone = Tone::Ph(&[T::Shade(40_000)]);

static RECIPES: [SchemeRecipe; 12] = [
    SchemeRecipe {
        id: "moonhalo",
        name: "Moonhalo",
        number: 1201,
        fills: fills(
            pale(&[T::Tint(30_000)]),
            Paint::Radial(FillToRect::CENTRE, &[(0.0, Tone::Ph(&[T::Tint(45_000)])), (1.0, PH)]),
            Paint::Radial(FillToRect::CENTRE, &[(0.0, PH), (1.0, Tone::Ph(&[T::Shade(75_000)]))]),
            &[T::Shade(70_000)],
        ),
        widths: [9_525, 15_875, 22_225, 12_700, 6_350],
        edge: Tone::Ph(&[T::Shade(85_000)]),
        cap: "rnd",
        rounding: 50_800,
        surface: None,
        effects: [
            shadow(76_200, 0, 0, Tone::Ph(&[T::Alpha(40_000)])),
            shadow(127_000, 0, 0, Tone::Ph(&[T::Alpha(50_000)])),
            shadow(177_800, 0, 0, Tone::Ph(&[T::Alpha(55_000)])),
            shadow(38_100, 0, 0, Tone::Ph(&[T::Alpha(45_000)])),
        ],
        connector: ConnectorHalf {
            widths: [9_525, 15_875, 22_225],
            colour: PH,
            cap: "rnd",
            rounding: 50_800,
            arrow_size: 1,
            effects: [shadow(50_800, 0, 0, Tone::Ph(&[T::Alpha(35_000)])), NONE, shadow(76_200, 0, 0, Tone::Ph(&[T::Alpha(45_000)]))],
        },
    },
    SchemeRecipe {
        id: "barkprint",
        name: "Barkprint",
        number: 1202,
        fills: fills(
            pale(&[T::Tint(60_000)]),
            Paint::Linear(90.0, &[(0.0, Tone::Ph(&[T::Tint(60_000)])), (1.0, PH)]),
            Paint::Linear(90.0, &[(0.0, PH), (1.0, Tone::Ph(&[T::Shade(60_000)]))]),
            &[T::Shade(60_000)],
        ),
        widths: [28_575, 38_100, 44_450, 28_575, 12_700],
        edge: Tone::Ph(&[T::Shade(35_000)]),
        cap: "sq",
        rounding: 0,
        surface: None,
        effects: [
            shadow(0, 38_100, 2_700_000, BARK),
            shadow(0, 57_150, 2_700_000, BARK),
            shadow(0, 76_200, 2_700_000, BARK),
            shadow(0, 25_400, 2_700_000, BARK),
        ],
        connector: ConnectorHalf {
            widths: [25_400, 34_925, 44_450],
            colour: Tone::Ph(&[T::Shade(35_000)]),
            cap: "sq",
            rounding: 0,
            arrow_size: 3,
            effects: [NONE, NONE, shadow(0, 19_050, 2_700_000, BARK)],
        },
    },
    SchemeRecipe {
        id: "mistpane",
        name: "Mistpane",
        number: 1203,
        fills: [
            Paint::Solid(Tone::Ph(&[T::Alpha(65_000)])),
            pale(&[T::Tint(40_000), T::Alpha(55_000)]),
            Paint::Linear(90.0, &[(0.0, Tone::Ph(&[T::Tint(50_000), T::Alpha(45_000)])), (1.0, Tone::Ph(&[T::Alpha(70_000)]))]),
            Paint::Linear(90.0, &[(0.0, Tone::Ph(&[T::Alpha(70_000)])), (1.0, Tone::Ph(&[T::Shade(70_000), T::Alpha(85_000)]))]),
            Paint::Solid(Tone::Ph(&[T::Shade(70_000), T::Alpha(80_000)])),
            Paint::Solid(Tone::Light(&[T::Alpha(60_000)])),
        ],
        widths: [6_350, 9_525, 15_875, 9_525, 6_350],
        edge: Tone::Ph(&[T::Shade(60_000)]),
        cap: "flat",
        rounding: 25_400,
        surface: None,
        effects: [
            NONE,
            shadow(76_200, 25_400, 5_400_000, Tone::Black(15_000)),
            shadow(127_000, 38_100, 5_400_000, Tone::Black(18_000)),
            shadow(38_100, 12_700, 5_400_000, Tone::Black(15_000)),
        ],
        connector: ConnectorHalf {
            widths: [6_350, 9_525, 15_875],
            colour: Tone::Ph(&[T::Shade(60_000), T::Alpha(80_000)]),
            cap: "flat",
            rounding: 25_400,
            arrow_size: 1,
            effects: [NONE, NONE, NONE],
        },
    },
    SchemeRecipe {
        id: "thistledown",
        name: "Thistledown",
        number: 1204,
        fills: fills(
            pale(&[T::Tint(35_000)]),
            Paint::Linear(90.0, &[(0.0, Tone::Ph(&[T::Tint(40_000)])), (1.0, PH)]),
            Paint::Linear(90.0, &[(0.0, PH), (1.0, Tone::Ph(&[T::Shade(85_000)]))]),
            &[T::Shade(75_000)],
        ),
        widths: [9_525, 12_700, 19_050, 12_700, 6_350],
        edge: Tone::Ph(&[T::Shade(80_000)]),
        cap: "rnd",
        rounding: 38_100,
        surface: None,
        effects: [
            shadow(101_600, 38_100, 5_400_000, Tone::Black(18_000)),
            shadow(152_400, 63_500, 5_400_000, Tone::Black(22_000)),
            shadow(228_600, 101_600, 5_400_000, Tone::Black(26_000)),
            shadow(50_800, 19_050, 5_400_000, Tone::Black(20_000)),
        ],
        connector: ConnectorHalf {
            widths: [12_700, 19_050, 25_400],
            colour: PH,
            cap: "rnd",
            rounding: 76_200,
            arrow_size: 2,
            effects: [shadow(50_800, 25_400, 5_400_000, Tone::Black(15_000)), NONE, shadow(76_200, 38_100, 5_400_000, Tone::Black(20_000))],
        },
    },
    SchemeRecipe {
        id: "fenlight",
        name: "Fenlight",
        number: 1205,
        fills: fills(
            pale(&[T::Tint(20_000)]),
            Paint::Linear(90.0, &[(0.0, Tone::Ph(&[T::Tint(20_000)])), (1.0, PH)]),
            Paint::Linear(90.0, &[(0.0, PH), (1.0, Tone::Ph(&[T::Shade(80_000)]))]),
            &[T::Shade(65_000)],
        ),
        widths: [12_700, 19_050, 25_400, 12_700, 6_350],
        edge: Tone::Ph(&[T::SatMod(120_000)]),
        cap: "rnd",
        rounding: 25_400,
        surface: None,
        effects: [
            glow(50_800, Tone::Ph(&[T::Alpha(40_000)])),
            glow(76_200, Tone::Ph(&[T::Alpha(45_000)])),
            glow(127_000, Tone::Ph(&[T::Alpha(50_000)])),
            glow(31_750, Tone::Ph(&[T::Alpha(50_000)])),
        ],
        connector: ConnectorHalf {
            widths: [15_875, 22_225, 31_750],
            colour: PH,
            cap: "rnd",
            rounding: 50_800,
            arrow_size: 2,
            effects: [glow(31_750, Tone::Ph(&[T::Alpha(35_000)])), NONE, glow(50_800, Tone::Ph(&[T::Alpha(40_000)]))],
        },
    },
    SchemeRecipe {
        id: "brookpebble",
        name: "Brookpebble",
        number: 1206,
        fills: fills(
            pale(&[T::Tint(45_000)]),
            Paint::Radial(TOP_CENTRE, &[(0.0, Tone::Ph(&[T::Tint(60_000)])), (1.0, PH)]),
            Paint::Radial(TOP_CENTRE, &[(0.0, PH), (1.0, Tone::Ph(&[T::Shade(70_000)]))]),
            &[T::Shade(70_000)],
        ),
        widths: [9_525, 15_875, 22_225, 9_525, 6_350],
        edge: Tone::Ph(&[T::Shade(65_000)]),
        cap: "rnd",
        rounding: 152_400,
        surface: Some(Surface { rig: "soft", direction: "t", material: "warmMatte", contour: None }),
        effects: [
            bevelled(shadow(50_800, 19_050, 5_400_000, Tone::Black(25_000)), "softRound", 50_800, 25_400),
            bevelled(shadow(76_200, 25_400, 5_400_000, Tone::Black(28_000)), "softRound", 76_200, 38_100),
            bevelled(shadow(114_300, 38_100, 5_400_000, Tone::Black(32_000)), "circle", 101_600, 63_500),
            bevelled(shadow(25_400, 12_700, 5_400_000, Tone::Black(25_000)), "softRound", 38_100, 19_050),
        ],
        connector: ConnectorHalf {
            widths: [15_875, 22_225, 31_750],
            colour: PH,
            cap: "rnd",
            rounding: 152_400,
            arrow_size: 2,
            effects: [NONE, NONE, shadow(38_100, 12_700, 5_400_000, Tone::Black(20_000))],
        },
    },
    SchemeRecipe {
        id: "riverglass",
        name: "Riverglass",
        number: 1207,
        fills: fills(
            Paint::Linear(270.0, &[(0.0, Tone::Ph(&[T::Tint(15_000)])), (1.0, Tone::Ph(&[T::Tint(40_000)]))]),
            Paint::Linear(270.0, &[(0.0, Tone::Ph(&[T::Tint(55_000)])), (1.0, PH)]),
            Paint::Linear(270.0, &[(0.0, PH), (1.0, Tone::Ph(&[T::Shade(80_000)]))]),
            &[T::Shade(70_000)],
        ),
        widths: [12_700, 15_875, 22_225, 12_700, 6_350],
        edge: Tone::Ph(&[T::Shade(70_000)]),
        cap: "flat",
        rounding: 19_050,
        surface: None,
        effects: [
            reflection(6_350, 45_000, 30_000, 0),
            reflection(12_700, 50_000, 50_000, 25_400),
            reflection(19_050, 55_000, 90_000, 50_800),
            reflection(0, 40_000, 22_000, 0),
        ],
        connector: ConnectorHalf {
            widths: [12_700, 15_875, 22_225],
            colour: Tone::Ph(&[T::Shade(70_000)]),
            cap: "flat",
            rounding: 19_050,
            arrow_size: 2,
            effects: [NONE, NONE, NONE],
        },
    },
    SchemeRecipe {
        id: "fogmeadow",
        name: "Fogmeadow",
        number: 1208,
        fills: fills(
            Paint::Radial(FillToRect::CENTRE, &[(0.0, Tone::Ph(&[T::Tint(45_000)])), (1.0, Tone::Ph(&[T::Tint(15_000)]))]),
            Paint::Radial(FillToRect::CENTRE, &[(0.0, PH), (1.0, Tone::Ph(&[T::Tint(25_000)]))]),
            Paint::Radial(FillToRect::CENTRE, &[(0.0, Tone::Ph(&[T::Shade(80_000)])), (1.0, Tone::Ph(&[T::Tint(60_000)]))]),
            &[T::Shade(75_000)],
        ),
        widths: [6_350, 9_525, 12_700, 9_525, 3_175],
        edge: Tone::Ph(&[T::Tint(50_000)]),
        cap: "rnd",
        rounding: 76_200,
        surface: None,
        effects: [soft_edge(31_750), soft_edge(63_500), soft_edge(127_000), soft_edge(19_050)],
        connector: ConnectorHalf {
            widths: [9_525, 12_700, 19_050],
            colour: Tone::Ph(&[T::Alpha(70_000)]),
            cap: "rnd",
            rounding: 76_200,
            arrow_size: 1,
            effects: [NONE, NONE, NONE],
        },
    },
    SchemeRecipe {
        id: "switchback",
        name: "Switchback",
        number: 1209,
        fills: fills(
            pale(&[T::Tint(10_000)]),
            Paint::Linear(0.0, &[(0.0, Tone::Ph(&[T::Tint(50_000)])), (1.0, PH)]),
            Paint::Linear(0.0, &[(0.0, PH), (1.0, Tone::Ph(&[T::Shade(75_000)]))]),
            &[T::Shade(70_000)],
        ),
        widths: [38_100, 44_450, 50_800, 25_400, 12_700],
        edge: PH,
        cap: "rnd",
        rounding: 114_300,
        surface: None,
        effects: [NONE, NONE, NONE, NONE],
        connector: ConnectorHalf {
            widths: [50_800, 63_500, 76_200],
            colour: PH,
            cap: "rnd",
            rounding: 152_400,
            arrow_size: 1,
            effects: [NONE, NONE, NONE],
        },
    },
    SchemeRecipe {
        id: "honeydusk",
        name: "Honeydusk",
        number: 1210,
        fills: fills(
            pale(&[T::Tint(40_000)]),
            Paint::Linear(135.0, &[(0.0, Tone::Ph(&[T::Tint(65_000)])), (1.0, PH)]),
            Paint::Linear(135.0, &[(0.0, PH), (1.0, Tone::Ph(&[T::Shade(75_000)]))]),
            &[T::Shade(65_000)],
        ),
        widths: [15_875, 22_225, 28_575, 15_875, 6_350],
        edge: Tone::Ph(&[T::Shade(60_000)]),
        cap: "flat",
        rounding: 25_400,
        surface: None,
        effects: [
            shadow(63_500, 38_100, 8_100_000, Tone::Ph(&[T::Shade(60_000), T::Alpha(40_000)])),
            shadow(88_900, 50_800, 8_100_000, Tone::Ph(&[T::Shade(60_000), T::Alpha(45_000)])),
            shadow(127_000, 76_200, 8_100_000, Tone::Ph(&[T::Shade(60_000), T::Alpha(50_000)])),
            shadow(31_750, 19_050, 8_100_000, Tone::Ph(&[T::Shade(60_000), T::Alpha(40_000)])),
        ],
        connector: ConnectorHalf {
            widths: [15_875, 22_225, 28_575],
            colour: PH,
            cap: "flat",
            rounding: 25_400,
            arrow_size: 2,
            effects: [
                shadow(38_100, 19_050, 8_100_000, Tone::Ph(&[T::Shade(60_000), T::Alpha(30_000)])),
                NONE,
                shadow(50_800, 25_400, 8_100_000, Tone::Ph(&[T::Shade(60_000), T::Alpha(35_000)])),
            ],
        },
    },
    SchemeRecipe {
        id: "pewtermark",
        name: "Pewtermark",
        number: 1211,
        fills: fills(
            pale(&[T::Tint(50_000)]),
            Paint::Linear(45.0, &[(0.0, Tone::Ph(&[T::Tint(70_000)])), (0.4, Tone::Ph(&[T::Tint(30_000)])), (1.0, Tone::Ph(&[T::Shade(85_000)]))]),
            Paint::Linear(45.0, &[(0.0, PH), (0.5, Tone::Ph(&[T::Tint(60_000)])), (1.0, Tone::Ph(&[T::Shade(60_000)]))]),
            &[T::Shade(55_000)],
        ),
        widths: [12_700, 19_050, 28_575, 12_700, 6_350],
        edge: Tone::Ph(&[T::Shade(45_000)]),
        cap: "flat",
        rounding: 12_700,
        surface: Some(Surface { rig: "threePt", direction: "t", material: "metal", contour: Some((9_525, Tone::Ph(&[T::Shade(45_000)]))) }),
        effects: [
            bevelled(shadow(25_400, 19_050, 2_700_000, Tone::Black(40_000)), "angle", 38_100, 19_050),
            bevelled(shadow(38_100, 25_400, 2_700_000, Tone::Black(42_000)), "angle", 63_500, 25_400),
            bevelled(shadow(50_800, 38_100, 2_700_000, Tone::Black(45_000)), "hardEdge", 76_200, 38_100),
            bevelled(shadow(12_700, 12_700, 2_700_000, Tone::Black(40_000)), "angle", 25_400, 12_700),
        ],
        connector: ConnectorHalf {
            widths: [19_050, 25_400, 34_925],
            colour: Tone::Ph(&[T::Shade(45_000)]),
            cap: "sq",
            rounding: 0,
            arrow_size: 3,
            effects: [NONE, NONE, shadow(25_400, 12_700, 2_700_000, Tone::Black(30_000))],
        },
    },
    SchemeRecipe {
        id: "dewbead",
        name: "Dewbead",
        number: 1212,
        fills: fills(
            Paint::Radial(TOP_LEFT, &[(0.0, Tone::Ph(&[T::Tint(15_000)])), (1.0, Tone::Ph(&[T::Tint(50_000)]))]),
            Paint::Radial(TOP_LEFT, &[(0.0, Tone::Ph(&[T::Tint(30_000)])), (1.0, PH)]),
            Paint::Radial(TOP_LEFT, &[(0.0, Tone::Ph(&[T::Tint(75_000)])), (1.0, Tone::Ph(&[T::Shade(65_000)]))]),
            &[T::Shade(65_000)],
        ),
        widths: [9_525, 12_700, 19_050, 9_525, 6_350],
        edge: Tone::Ph(&[T::Shade(70_000)]),
        cap: "rnd",
        rounding: 127_000,
        surface: Some(Surface { rig: "balanced", direction: "tl", material: "plastic", contour: None }),
        effects: [
            bevelled(shadow(63_500, 25_400, 5_400_000, Tone::Black(22_000)), "convex", 76_200, 50_800),
            bevelled(shadow(88_900, 38_100, 5_400_000, Tone::Black(25_000)), "convex", 101_600, 76_200),
            bevelled(shadow(127_000, 50_800, 5_400_000, Tone::Black(28_000)), "circle", 127_000, 101_600),
            bevelled(shadow(38_100, 12_700, 5_400_000, Tone::Black(22_000)), "convex", 50_800, 25_400),
        ],
        connector: ConnectorHalf {
            widths: [12_700, 19_050, 25_400],
            colour: PH,
            cap: "rnd",
            rounding: 127_000,
            arrow_size: 2,
            effects: [shadow(38_100, 12_700, 5_400_000, Tone::Black(18_000)), NONE, shadow(50_800, 19_050, 5_400_000, Tone::Black(22_000))],
        },
    },
];

impl SchemeRecipe {
    /// The lists of the two halves as the theme functions read them. A scheme has no background, no colour variant and no
    /// style variant.
    fn entries(&self) -> ThemeEntries {
        let [w1, w2, w3, w4, w5] = self.widths;
        let edged = |width: i64, dash: &str| line(width, self.cap, dash, FillEntry::Solid(self.edge.colour()));
        let lines = vec![
            edged(w1, "solid"),
            edged(w2, "solid"),
            edged(w3, "solid"),
            edged(w4, "dash"),
            edged(w5, "solid"),
            line(w1, self.cap, "solid", FillEntry::NoFill),
        ];
        let [first, medium, strong, tight] = self.effects.map(|e| e.entry(self.surface));
        let effects = vec![first, EffectEntry::default(), medium, strong, tight, EffectEntry::default()];
        let c = &self.connector;
        let (shape_fonts, connector_fonts) = fonts();
        let line_ex: Vec<Option<LineEx>> = line_extensions(self.rounding, 2, 6, Some(4), Some(6));
        ThemeEntries {
            background: None,
            colour_variants: Vec::new(),
            style_variants: Vec::new(),
            effect: StyleLists {
                fills: self.fills.iter().map(|p| Some(p.entry())).collect(),
                lines: lines.into_iter().map(Some).collect(),
                effects: effects.into_iter().map(Some).collect(),
            },
            connector: StyleLists {
                fills: vec![Some(FillEntry::Solid(PH.colour())); 3],
                lines: c.widths.iter().map(|&w| Some(line(w, c.cap, "solid", FillEntry::Solid(c.colour.colour())))).collect(),
                effects: c.effects.iter().map(|e| Some(e.entry(None))).collect(),
            },
            line_ex,
            connector_line_ex: line_extensions(c.rounding, c.arrow_size, 3, None, None),
            fill_props: vec![Some(FillProps { pattern: Some(1) }); 6],
            fonts: shape_fonts,
            connector_fonts,
        }
    }

    /// A theme part that holds the scheme's lists under its number. Its colours and typefaces are placeholders that no drawing gets.
    fn part(&self) -> Option<Arc<[u8]>> {
        let mut colours = [Rgba::BLACK; 12];
        colours[1] = Rgba::WHITE;
        let def = ThemeDef {
            name: self.name.to_owned(),
            // The GUID of the catalogue's pattern (`catalogue.rs`), which no reader looks at.
            scheme: SchemeId {
                scheme_enum: self.number,
                scheme_guid: Some(Arc::from(format!("{{D1AC4AF7-0000-4000-8000-{:012X}}}", self.number).as_str())),
            },
            colours,
            major_font: "Liberation Sans".to_owned(),
            minor_font: "Liberation Sans".to_owned(),
            entries: self.entries(),
            effect_background_fills: background_gradient_fills(60_000, 90.0),
            connector_background_fills: connector_background_fills(),
        };
        theme_part_bytes(&def).ok().map(Arc::from)
    }
}

/// The twelve schemes as the menus offer them, in the order of their numbers.
pub(super) fn offered() -> impl Iterator<Item = OfferedScheme> {
    RECIPES.iter().filter_map(|r| r.part().map(|part| OfferedScheme { id: r.id, name: r.name, number: r.number, kind: "scheme", part }))
}
