//! What a shape's fill, line and shadow cells say, read for drawing.
//!
//! Every value is the saved one, found by inheritance (`read.rs`). A cell the document does not hold anywhere reads the caller's default,
//! which for the cells of a root style is the root's value in every real file.

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, RowKey, SectionKey, SheetRef};

use crate::dash_styles::{DASH_ROW, DashStyle, dash_style};
use crate::layers::LayerColour;
use crate::limits::MAX_GRADIENT_STOPS;
use crate::read::Cx;
use crate::sketch;
use crate::skips::SkipKind;
use crate::three_d::{self, Turn};

/// The sense of a linear gradient's angle, as the sign of `sin a` in the direction of
/// travel `(cos a, SIGN * sin a)` in the frame's own x right, y up. `-1.0` is the project rule: the angle grows **clockwise** as seen on
/// the page, so 90 degrees runs from the top to the bottom with the first stop at the top. **This is the one sign to flip, if a render
/// disagrees.** `+1.0` would run the angle counterclockwise.
pub(crate) const GRADIENT_ANGLE_SIGN: f64 = -1.0;

/// How far a shadow's blur reaches: the cell `ShapeShdwBlur` is read as 1.5 standard deviations (a
/// project rule, thin: it pairs value lists and ties no shadow to a cell), so the Gaussian's deviation is the cell over this. **Change it here**
/// if a render disagrees.
pub(crate) const SHADOW_BLUR_DEVIATIONS: f64 = 1.5;

/// A colour stop of a gradient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stop {
    pub pos: f64,
    pub color: Rgba,
}

/// A gradient's cells (`FillGradientDir`, `FillGradientAngle`, the rows of `FillGradient`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GradientSpec {
    /// 0 linear, 1 to 7 radial, 8 to 12 rectangular, 13 along the path.
    pub dir: u8,
    /// Radians.
    pub angle: f64,
    pub stops: Vec<Stop>,
    /// `RotateGradientWithShape`: the gradient's frame is the shape's own.
    pub rotate_with_shape: bool,
    /// A linear gradient whose bands are square to the angle on the page, opposite corners of the box at 0 and 1, as LibreOffice draws another
    /// program's `draw:gradient` (`odf_gradient.rs`). Otherwise it is laid out in the box's unit square.
    pub square_bands: bool,
}

/// What the inside of a shape paints.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum FillLook {
    None,
    Solid(Rgba),
    Gradient(GradientSpec),
    /// A hatch or stipple (2 to 24): the marks in `fore`, the ground in `back`.
    Pattern {
        number: u8,
        fore: Rgba,
        back: Rgba,
    },
    /// 254, a master as the pattern: the name the cell's `USE` holds, if it holds one, and the foreground, which is painted when the master cannot be drawn and whose
    /// transparency is laid over the tile (`custom_pattern.rs`).
    Custom {
        used: Option<std::sync::Arc<str>>,
        fore: Rgba,
    },
}

/// What the outline paints.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LineLook {
    /// Paper inches.
    pub weight: f64,
    pub color: Rgba,
    pub pattern: i64,
    pub cap: u8,
    pub rounding: f64,
    pub begin_arrow: i64,
    pub end_arrow: i64,
    pub begin_size: i64,
    pub end_size: i64,
    /// The name the pattern's `USE` holds when the pattern is a master (254 and `USE("Name")`): which master the line is drawn with (`custom_pattern.rs`).
    pub pattern_use: Option<std::sync::Arc<str>>,
    /// The name each end's `USE` holds when the end is a master (254 and `USE("Name")`): which master the end is drawn from (`custom_end.rs`).
    pub begin_use: Option<std::sync::Arc<str>>,
    pub end_use: Option<std::sync::Arc<str>>,
    pub compound: u8,
    pub gradient: Option<GradientSpec>,
    /// DiaCraft's dash style the shape holds, drawn in place of the pattern's list while the pattern reads the style's stand-in (`dash_styles.rs`: the cells win).
    pub dash: Option<&'static DashStyle>,
    /// Whether a layer's colour paints the line: a line end with colours of its own then takes it too.
    pub layered: bool,
}

impl LineLook {
    /// Whether the line asks for a mark at either end; what its numbers draw, if anything, is `ends::plan`'s to say.
    pub(crate) fn has_ends(&self) -> bool {
        self.begin_arrow != 0 || self.end_arrow != 0
    }
}

/// The kind of shadow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShadowKind {
    /// Type 1 (and a page's 0): the outline moved.
    Simple,
    /// Type 2: the outline leaned.
    Oblique,
    /// Type 3: inside the outline.
    Inner,
}

/// A shadow, with the page defaults already in.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShadowLook {
    pub kind: ShadowKind,
    /// Paper inches, along the page's axes, y up.
    pub offset: (f64, f64),
    pub scale: f64,
    /// Radians clockwise from straight up.
    pub oblique: f64,
    pub color: Rgba,
    /// Paper inches.
    pub blur: f64,
    /// `ShapeShdwShow`.
    pub show: u8,
}

/// The largest glow drawn, 150 points, in inches.
const MAX_GLOW: f64 = 150.0 / 72.0;

/// The widest soft edges drawn, 100 points, in inches.
const MAX_SOFT_EDGES: f64 = 100.0 / 72.0;

/// The farthest a reflection is moved down and the widest it is blurred, 100 points, in inches (the range of `ReflectionDist` and `ReflectionBlur`).
const MAX_REFLECTION: f64 = 100.0 / 72.0;

/// A reflection that shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ReflectionLook {
    /// How far below its mirror line it fades to nothing, as a share of the height of the shape's box: above 0, at most 1.
    pub size: f64,
    /// How far it is moved down, in paper inches.
    pub dist: f64,
    /// `ReflectionBlur` in paper inches: the Gaussian's deviation is this over 1.5.
    pub blur: f64,
    /// 1 less `ReflectionTrans`, above 0.
    pub opacity: f64,
}

/// The effects of a shape beyond its shadow, as far as each is active.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EffectsLook {
    /// `SketchEnabled`: while it is on, no other effect draws.
    pub sketch: bool,
    /// `ReflectionSize` above 0, with a transparency below 1.
    pub reflection: Option<ReflectionLook>,
    /// `BevelTopType` or `BevelBottomType` other than 0.
    pub bevel: bool,
    /// A 3-D turn: `RotationType` other than 0.
    pub turned: bool,
    /// What the turn draws, and what of it is left out.
    pub turn: Turn,
    pub glow: Option<GlowLook>,
    /// The width of the soft edges, in paper inches.
    pub soft_edges: Option<f64>,
}

/// A glow that shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GlowLook {
    /// How far it reaches, in paper inches.
    pub size: f64,
    /// Its colour, opaque: the transparency is `opacity`.
    pub color: Rgba,
    /// 1 less `GlowColorTrans`, above 0.
    pub opacity: f64,
}

/// The straight-alpha colour with `trans` (0 opaque, 1 clear) applied.
pub(crate) fn with_trans(color: Rgba, trans: f64) -> Rgba {
    let alpha = if trans.is_finite() { (1.0 - trans).clamp(0.0, 1.0) } else { 1.0 };
    Rgba { a: (f64::from(color.a) * alpha).round().clamp(0.0, 255.0) as u8, ..color }
}

/// A byte from a number of a cell that holds a whole number in 0 to 255: anything else reads `default`.
fn byte(n: f64, default: i64) -> i64 {
    if n.is_finite() && n.abs() < 1.0e9 { n.round() as i64 } else { default }
}

/// The number a pattern cell (`LinePattern`, `FillPattern`) holds, for the table of its own: a whole number, which a row of the table may be for, or a fraction, which no table has a row for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PatternNumber {
    Whole(i64),
    Fraction,
}

/// The pattern number of the cell number `n`: **a fraction is a fraction and is not rounded to the whole number beside it** (a fraction takes the rule of
/// a number outside the list, which draws solid; it paints the foreground). A number that is not finite, or past a billion, reads `default`.
fn pattern_number(n: f64, default: i64) -> PatternNumber {
    if !(n.is_finite() && n.abs() < 1.0e9) {
        PatternNumber::Whole(default)
    } else if n.fract() != 0.0 {
        PatternNumber::Fraction
    } else {
        PatternNumber::Whole(n as i64)
    }
}

/// The number a fraction is read as, in a match on a pattern number: one no table has a row for (nor does a whole -1), so it is told with the numbers outside the tables.
const NO_ROW: i64 = -1;

pub(crate) struct Looks;

impl Looks {
    /// The fill of the shape at `at`. `layer` is the colour override of a shape that is on exactly one layer with a colour.
    pub(crate) fn fill(cx: &Cx<'_, '_>, at: &SheetRef, layer: Option<&LayerColour>, who: &dyn Fn() -> String) -> FillLook {
        let raw = cx.num_or(at, "FillPattern", 0.0);
        let pattern = match pattern_number(raw, 1) {
            PatternNumber::Whole(n) => n,
            PatternNumber::Fraction => NO_ROW,
        };
        if pattern == 0 {
            return FillLook::None;
        }
        // A layer's colour paints a fill white, in place of any pattern or gradient.
        if let Some(l) = layer {
            return FillLook::Solid(with_trans(Rgba::WHITE, l.trans));
        }
        let fore = with_trans(cx.colour(at, "FillForegnd").unwrap_or(Rgba::WHITE), cx.num(at, "FillForegndTrans"));
        let back = with_trans(cx.colour(at, "FillBkgnd").unwrap_or(Rgba::BLACK), cx.num(at, "FillBkgndTrans"));
        if cx.flag(at, "FillGradientEnabled", false) {
            let dir = byte(cx.num(at, "FillGradientDir"), 0);
            let angle = cx.num_or(at, "FillGradientAngle", std::f64::consts::FRAC_PI_2);
            let rotate = cx.flag(at, "RotateGradientWithShape", true);
            let stops = gradient_stops(cx, at, "FillGradient");
            let stops = if stops.is_empty() { vec![Stop { pos: 0.0, color: fore }, Stop { pos: 1.0, color: back }] } else { stops };
            let dir = dir.clamp(0, 13) as u8;
            let square_bands = dir == 0 && crate::odf_gradient::of_the_file(cx, at);
            return FillLook::Gradient(GradientSpec { dir, angle, stops, rotate_with_shape: rotate, square_bands });
        }
        match pattern {
            1 => FillLook::Solid(fore),
            2..=24 => {
                cx.note(SkipKind::PatternApproximate, || format!("{}: fill pattern {pattern}", who()));
                FillLook::Pattern { number: pattern as u8, fore, back }
            }
            25..=40 => FillLook::Gradient(legacy_gradient(pattern, fore, back)),
            // The frame draws the master the `USE` names, or paints the foreground and says why (`custom_pattern.rs`).
            254 => FillLook::Custom { used: crate::custom_end::used_name(cx, at, "FillPattern"), fore },
            // A number outside MS-VSDX's list, and a fraction, paint the foreground, and the frame says so.
            _ => {
                cx.note(SkipKind::PatternOutsideTable, || format!("{}: fill pattern {raw}", who()));
                FillLook::Solid(fore)
            }
        }
    }

    /// The line of the shape at `at`, or `None` for a line that is not drawn (`LinePattern` 0). **A number outside the table, a fraction among them, is a solid line** (pattern 1) and the
    /// frame says so; 254, a master as the pattern, says its own (`frame.rs`).
    pub(crate) fn line(cx: &Cx<'_, '_>, at: &SheetRef, layer: Option<&LayerColour>, who: &dyn Fn() -> String) -> Option<LineLook> {
        let raw = cx.num_or(at, "LinePattern", 0.0);
        let pattern = match pattern_number(raw, 1) {
            PatternNumber::Whole(n) => n,
            PatternNumber::Fraction => NO_ROW,
        };
        if pattern == 0 {
            return None;
        }
        let pattern = if matches!(pattern, 1..=23 | 254) {
            pattern
        } else {
            cx.note(SkipKind::PatternOutsideTable, || format!("{}: line pattern {raw}", who()));
            1
        };
        let color = match layer {
            Some(l) => with_trans(l.color, l.trans),
            None => with_trans(cx.colour(at, "LineColor").unwrap_or(Rgba::BLACK), cx.num(at, "LineColorTrans")),
        };
        // `LineWeight` is a thickness on paper. The root's value is 0.75 points, or 0.01 inch in a few files.
        let weight = cx.num_or(at, "LineWeight", 0.01).max(0.0);
        let gradient = (layer.is_none() && cx.flag(at, "LineGradientEnabled", false)).then(|| GradientSpec {
            dir: byte(cx.num(at, "LineGradientDir"), 0).clamp(0, 13) as u8,
            angle: cx.num_or(at, "LineGradientAngle", std::f64::consts::FRAC_PI_2),
            stops: gradient_stops(cx, at, "LineGradient"),
            rotate_with_shape: true,
            square_bands: false,
        });
        let (begin_arrow, end_arrow) = (byte(cx.num(at, "BeginArrow"), 0), byte(cx.num(at, "EndArrow"), 0));
        Some(LineLook {
            weight,
            color,
            pattern,
            cap: byte(cx.num(at, "LineCap"), 0).clamp(0, 2) as u8,
            rounding: cx.num(at, "Rounding").max(0.0),
            begin_arrow,
            end_arrow,
            begin_size: byte(cx.num_or(at, "BeginArrowSize", 2.0), 2),
            end_size: byte(cx.num_or(at, "EndArrowSize", 2.0), 2),
            pattern_use: if pattern == 254 { crate::custom_end::used_name(cx, at, "LinePattern") } else { None },
            begin_use: if begin_arrow == 254 { crate::custom_end::used_name(cx, at, "BeginArrow") } else { None },
            end_use: if end_arrow == 254 { crate::custom_end::used_name(cx, at, "EndArrow") } else { None },
            compound: byte(cx.num(at, "CompoundType"), 0).clamp(0, 4) as u8,
            gradient: gradient.filter(|g| !g.stops.is_empty()),
            dash: named_dash(cx, at, pattern),
            layered: layer.is_some(),
        })
    }

    /// The effects of the shape at `at`. A size outside its cell's range is drawn at the range's end, and the cell is kept; one that
    /// is not a number reads as 0. The colour of a glow with none of its own is white. Effects stay as they are under a layer's
    /// colour, as a shadow does.
    pub(crate) fn effects(cx: &Cx<'_, '_>, at: &SheetRef) -> EffectsLook {
        let size = |name: &str, most: f64| Some(cx.num(at, name)).filter(|n| *n > 0.0).map(|n| n.min(most));
        let glow = size("GlowSize", MAX_GLOW).and_then(|size| {
            let trans = cx.num(at, "GlowColorTrans").clamp(0.0, 1.0);
            let color = cx.colour(at, "GlowColor").unwrap_or(Rgba::WHITE);
            (trans < 1.0).then_some(GlowLook { size, color: Rgba { a: u8::MAX, ..color }, opacity: 1.0 - trans })
        });
        // The other cells of a reflection are read only where there is one. A number cell that is not finite reads as 0 (`Cx::num`).
        let reflection = size("ReflectionSize", 1.0).and_then(|size| {
            let opacity = 1.0 - cx.num(at, "ReflectionTrans").clamp(0.0, 1.0);
            let within = |name: &str| cx.num(at, name).clamp(0.0, MAX_REFLECTION);
            (opacity > 0.0).then(|| ReflectionLook { size, dist: within("ReflectionDist"), blur: within("ReflectionBlur"), opacity })
        });
        // The cells of a turn are read only where there is one.
        let kind = cx.num(at, "RotationType");
        let bevel = cx.num(at, "BevelTopType") != 0.0 || cx.num(at, "BevelBottomType") != 0.0;
        EffectsLook {
            sketch: cx.flag(at, "SketchEnabled", false),
            reflection,
            bevel,
            turned: kind != 0.0,
            turn: if kind != 0.0 || bevel { three_d::read(cx, at, kind) } else { Turn::default() },
            glow,
            soft_edges: size("SoftEdgesSize", MAX_SOFT_EDGES),
        }
    }

    /// The sketch cells of the shape at `at`, clamped as a drawing uses them. Read only for a shape whose sketch is on, so that a page
    /// with no sketch asks no theme for them.
    pub(crate) fn sketch(cx: &Cx<'_, '_>, at: &SheetRef) -> sketch::Cells {
        sketch::Cells::clamped(
            cx.num_or(at, "SketchAmount", 5.0),
            cx.num(at, "SketchLineChange"),
            cx.num(at, "SketchFillChange"),
            cx.num(at, "SketchLineWeight"),
            cx.num(at, "SketchSeed"),
        )
    }

    /// The shadow of the shape at `at` on the page `page`, or `None` when none shows. The page's cells stand in for the shape's five where
    /// its `ShapeShdwType` is 0.
    pub(crate) fn shadow(cx: &Cx<'_, '_>, at: &SheetRef, page: &SheetRef, layer: Option<&LayerColour>) -> Option<ShadowLook> {
        if cx.num(at, "ShdwPattern") == 0.0 {
            return None;
        }
        let own_type = byte(cx.num(at, "ShapeShdwType"), 0);
        let (kind_number, offset, oblique, scale) = if own_type == 0 {
            // The page's default; a page type of 0 draws as a simple shadow. A scale of 0 or missing reads 1.
            let scale = cx.num(page, "ShdwScaleFactor");
            (
                byte(cx.num(page, "ShdwType"), 0),
                (cx.num(page, "ShdwOffsetX"), cx.num(page, "ShdwOffsetY")),
                cx.num(page, "ShdwObliqueAngle"),
                if scale == 0.0 { 1.0 } else { scale },
            )
        } else {
            (
                own_type,
                (cx.num(at, "ShapeShdwOffsetX"), cx.num(at, "ShapeShdwOffsetY")),
                cx.num(at, "ShapeShdwObliqueAngle"),
                cx.num_or(at, "ShapeShdwScaleFactor", 1.0),
            )
        };
        let kind = match kind_number {
            2 => ShadowKind::Oblique,
            3 => ShadowKind::Inner,
            _ => ShadowKind::Simple,
        };
        // Shadows stay as they are under a layer's colour.
        let _ = layer;
        let color = with_trans(cx.colour(at, "ShdwForegnd").unwrap_or(Rgba::BLACK), cx.num(at, "ShdwForegndTrans"));
        Some(ShadowLook {
            kind,
            offset,
            scale,
            oblique,
            color,
            blur: cx.num(at, "ShapeShdwBlur").max(0.0),
            show: byte(cx.num(at, "ShapeShdwShow"), 0).clamp(0, 2) as u8,
        })
    }
}

/// DiaCraft's dash style of a line drawn in pattern `pattern`: the id its `User.DiaCraftDash` row holds, while the pattern is the style's stand-in. Only a dashed pattern (2 to 23) is looked
/// at, so a solid line costs no lookup.
fn named_dash(cx: &Cx<'_, '_>, at: &SheetRef, pattern: i64) -> Option<&'static DashStyle> {
    if !(2..=23).contains(&pattern) {
        return None;
    }
    let id = cx.text_at(at, &CellAddr::in_row("User", None, RowKey::name(DASH_ROW), "Value"))?;
    dash_style(&id).filter(|style| i64::from(style.stand_in) == pattern)
}

/// The stops of a `FillGradient` or `LineGradient` section, merged along the chain, at most ten, in position order.
/// A row whose colour reads as nothing (a themed row past its list) is dropped.
fn gradient_stops(cx: &Cx<'_, '_>, at: &SheetRef, section: &str) -> Vec<Stop> {
    let key = SectionKey::new(section, None);
    let Some(rows) = cx.res.effective_rows(at, &key) else {
        return Vec::new();
    };
    let mut stops = Vec::new();
    for row in rows.iter().take(MAX_GRADIENT_STOPS) {
        let cell = |name: &str| CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: diacraft_doc::CellName::new(name) };
        let Some(color) = cx.colour_at(at, &cell("GradientStopColor")) else {
            continue;
        };
        let trans = cx.num_at(at, &cell("GradientStopColorTrans"), 0.0);
        let pos = cx.num_at(at, &cell("GradientStopPosition"), 0.0).clamp(0.0, 1.0);
        stops.push(Stop { pos, color: with_trans(color, trans) });
    }
    // A stable sort keeps equal positions in row order, which gives a hard edge.
    stops.sort_by(|a, b| a.pos.total_cmp(&b.pos));
    stops
}

/// The gradient a legacy pattern number 25 to 40 stands for: the two fill colours, or ground, foreground, ground for 26
/// and 29.
fn legacy_gradient(pattern: i64, fore: Rgba, back: Rgba) -> GradientSpec {
    use std::f64::consts::{FRAC_PI_2, PI};
    let (dir, angle) = match pattern {
        25 => (0, 0.0),
        26 | 27 => (0, PI),
        28 | 29 => (0, FRAC_PI_2),
        30 => (0, 3.0 * FRAC_PI_2),
        31 => (12, 0.0),
        32 => (11, 0.0),
        33 => (9, 0.0),
        34 => (8, 0.0),
        35 => (10, 0.0),
        36 => (7, 0.0),
        37 => (6, 0.0),
        38 => (2, 0.0),
        39 => (1, 0.0),
        _ => (3, 0.0),
    };
    let stops = if matches!(pattern, 26 | 29) {
        vec![Stop { pos: 0.0, color: back }, Stop { pos: 0.5, color: fore }, Stop { pos: 1.0, color: back }]
    } else {
        vec![Stop { pos: 0.0, color: fore }, Stop { pos: 1.0, color: back }]
    };
    GradientSpec { dir, angle, stops, rotate_with_shape: true, square_bands: false }
}
