//! The twelve effect and connector schemes of the catalogue (the design of the theme schemes):
//! the data, what `theme.list`, `theme.effects` and `theme.connectors` make of it, what a shape and a connector then draw with, and
//! what a save keeps. **The tables below are the design's, written out here on their own**, so that a slip of a number in the catalogue shows.
//! The drawings are made in code; no file from another application is used.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Value as Calc};
use diacraft_color::{ColorTransform, Rgba, SchemeSlot};
use diacraft_doc::{
    BevelEntry, CellAddr, Document, EffectEntry, FillEntry, FillToRect, GradientKind, LineEx, Owner, ReflectionEntry, Rotation3d, SheetRef,
    StyleLists, Theme, ThemeBase, ThemeColour,
};
use diacraft_engine::theme::{self, OfferedScheme};
use diacraft_engine::{EngineError, Session};
use diacraft_opc::xml::{El, XmlLimits, parse_with};
use diacraft_vsdx::read_theme_part;
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::format::render;
use crate::{blank_session, check_session, run, snapshot};

// ---- the design's tables --------------------------------------------------------------------------------------------------------------

/// The light rig's `rig` and `dir`, the material and the contour (width and colour) of a scheme's bevels.
type Light = (&'static str, &'static str, &'static str, Option<(i64, &'static str)>);

/// What the design says of one scheme. A colour is `ph`, `lt1` or `black`, with `ti` (tint), `sh` (shade), `sm` (saturation) and `a` (alpha)
/// in 100000ths. A fill is a colour, or `lin<degrees>[stop colour|...]`, or `centre[..]`, `top[..]` or `topleft[..]` for a path gradient. An
/// effect is `-` for none, or `glow rad colour`, `shadow blur/distance/direction colour`, `reflection blur/stA/endPos/distance`, `soft rad`
/// and `bevel preset widthxheight`, joined by ` + `.
struct Want {
    id: &'static str,
    name: &'static str,
    number: u32,
    fills: [&'static str; 6],
    widths: [i64; 5],
    edge: &'static str,
    cap: &'static str,
    rounding: i64,
    /// Absent for a scheme with no bevel.
    light: Option<Light>,
    effects: [&'static str; 6],
    connector_widths: [i64; 3],
    connector_colour: &'static str,
    connector_cap: &'static str,
    connector_rounding: i64,
    arrow_size: u32,
    connector_effects: [&'static str; 3],
}

const NONE: &str = "-";

#[rustfmt::skip]
const WANT: [Want; 12] = [
    Want {
        id: "moonhalo", name: "Moonhalo", number: 1201,
        fills: ["ph", "ph ti30000", "centre[0 ph ti45000|1 ph]", "centre[0 ph|1 ph sh75000]", "ph sh70000", "lt1"],
        widths: [9_525, 15_875, 22_225, 12_700, 6_350], edge: "ph sh85000", cap: "rnd", rounding: 50_800, light: None,
        effects: ["shadow 76200/0/0 ph a40000", NONE, "shadow 127000/0/0 ph a50000", "shadow 177800/0/0 ph a55000", "shadow 38100/0/0 ph a45000", NONE],
        connector_widths: [9_525, 15_875, 22_225], connector_colour: "ph", connector_cap: "rnd", connector_rounding: 50_800, arrow_size: 1,
        connector_effects: ["shadow 50800/0/0 ph a35000", NONE, "shadow 76200/0/0 ph a45000"],
    },
    Want {
        id: "barkprint", name: "Barkprint", number: 1202,
        fills: ["ph", "ph ti60000", "lin90[0 ph ti60000|1 ph]", "lin90[0 ph|1 ph sh60000]", "ph sh60000", "lt1"],
        widths: [28_575, 38_100, 44_450, 28_575, 12_700], edge: "ph sh35000", cap: "sq", rounding: 0, light: None,
        effects: [
            "shadow 0/38100/2700000 ph sh40000", NONE, "shadow 0/57150/2700000 ph sh40000", "shadow 0/76200/2700000 ph sh40000",
            "shadow 0/25400/2700000 ph sh40000", NONE,
        ],
        connector_widths: [25_400, 34_925, 44_450], connector_colour: "ph sh35000", connector_cap: "sq", connector_rounding: 0, arrow_size: 3,
        connector_effects: [NONE, NONE, "shadow 0/19050/2700000 ph sh40000"],
    },
    Want {
        id: "mistpane", name: "Mistpane", number: 1203,
        fills: [
            "ph a65000", "ph ti40000 a55000", "lin90[0 ph ti50000 a45000|1 ph a70000]", "lin90[0 ph a70000|1 ph sh70000 a85000]",
            "ph sh70000 a80000", "lt1 a60000",
        ],
        widths: [6_350, 9_525, 15_875, 9_525, 6_350], edge: "ph sh60000", cap: "flat", rounding: 25_400, light: None,
        effects: [
            NONE, NONE, "shadow 76200/25400/5400000 black a15000", "shadow 127000/38100/5400000 black a18000",
            "shadow 38100/12700/5400000 black a15000", NONE,
        ],
        connector_widths: [6_350, 9_525, 15_875], connector_colour: "ph sh60000 a80000", connector_cap: "flat", connector_rounding: 25_400, arrow_size: 1,
        connector_effects: [NONE, NONE, NONE],
    },
    Want {
        id: "thistledown", name: "Thistledown", number: 1204,
        fills: ["ph", "ph ti35000", "lin90[0 ph ti40000|1 ph]", "lin90[0 ph|1 ph sh85000]", "ph sh75000", "lt1"],
        widths: [9_525, 12_700, 19_050, 12_700, 6_350], edge: "ph sh80000", cap: "rnd", rounding: 38_100, light: None,
        effects: [
            "shadow 101600/38100/5400000 black a18000", NONE, "shadow 152400/63500/5400000 black a22000",
            "shadow 228600/101600/5400000 black a26000", "shadow 50800/19050/5400000 black a20000", NONE,
        ],
        connector_widths: [12_700, 19_050, 25_400], connector_colour: "ph", connector_cap: "rnd", connector_rounding: 76_200, arrow_size: 2,
        connector_effects: ["shadow 50800/25400/5400000 black a15000", NONE, "shadow 76200/38100/5400000 black a20000"],
    },
    Want {
        id: "fenlight", name: "Fenlight", number: 1205,
        fills: ["ph", "ph ti20000", "lin90[0 ph ti20000|1 ph]", "lin90[0 ph|1 ph sh80000]", "ph sh65000", "lt1"],
        widths: [12_700, 19_050, 25_400, 12_700, 6_350], edge: "ph sm120000", cap: "rnd", rounding: 25_400, light: None,
        effects: ["glow 50800 ph a40000", NONE, "glow 76200 ph a45000", "glow 127000 ph a50000", "glow 31750 ph a50000", NONE],
        connector_widths: [15_875, 22_225, 31_750], connector_colour: "ph", connector_cap: "rnd", connector_rounding: 50_800, arrow_size: 2,
        connector_effects: ["glow 31750 ph a35000", NONE, "glow 50800 ph a40000"],
    },
    Want {
        id: "brookpebble", name: "Brookpebble", number: 1206,
        fills: ["ph", "ph ti45000", "top[0 ph ti60000|1 ph]", "top[0 ph|1 ph sh70000]", "ph sh70000", "lt1"],
        widths: [9_525, 15_875, 22_225, 9_525, 6_350], edge: "ph sh65000", cap: "rnd", rounding: 152_400,
        light: Some(("soft", "t", "warmMatte", None)),
        effects: [
            "shadow 50800/19050/5400000 black a25000 + bevel softRound 50800x25400", NONE,
            "shadow 76200/25400/5400000 black a28000 + bevel softRound 76200x38100",
            "shadow 114300/38100/5400000 black a32000 + bevel circle 101600x63500",
            "shadow 25400/12700/5400000 black a25000 + bevel softRound 38100x19050", NONE,
        ],
        connector_widths: [15_875, 22_225, 31_750], connector_colour: "ph", connector_cap: "rnd", connector_rounding: 152_400, arrow_size: 2,
        connector_effects: [NONE, NONE, "shadow 38100/12700/5400000 black a20000"],
    },
    Want {
        id: "riverglass", name: "Riverglass", number: 1207,
        fills: ["ph", "lin270[0 ph ti15000|1 ph ti40000]", "lin270[0 ph ti55000|1 ph]", "lin270[0 ph|1 ph sh80000]", "ph sh70000", "lt1"],
        widths: [12_700, 15_875, 22_225, 12_700, 6_350], edge: "ph sh70000", cap: "flat", rounding: 19_050, light: None,
        effects: [
            "reflection 6350/45000/30000/0", NONE, "reflection 12700/50000/50000/25400", "reflection 19050/55000/90000/50800",
            "reflection 0/40000/22000/0", NONE,
        ],
        connector_widths: [12_700, 15_875, 22_225], connector_colour: "ph sh70000", connector_cap: "flat", connector_rounding: 19_050, arrow_size: 2,
        connector_effects: [NONE, NONE, NONE],
    },
    Want {
        id: "fogmeadow", name: "Fogmeadow", number: 1208,
        fills: [
            "ph", "centre[0 ph ti45000|1 ph ti15000]", "centre[0 ph|1 ph ti25000]", "centre[0 ph sh80000|1 ph ti60000]", "ph sh75000", "lt1",
        ],
        widths: [6_350, 9_525, 12_700, 9_525, 3_175], edge: "ph ti50000", cap: "rnd", rounding: 76_200, light: None,
        effects: ["soft 31750", NONE, "soft 63500", "soft 127000", "soft 19050", NONE],
        connector_widths: [9_525, 12_700, 19_050], connector_colour: "ph a70000", connector_cap: "rnd", connector_rounding: 76_200, arrow_size: 1,
        connector_effects: [NONE, NONE, NONE],
    },
    Want {
        id: "switchback", name: "Switchback", number: 1209,
        fills: ["ph", "ph ti10000", "lin0[0 ph ti50000|1 ph]", "lin0[0 ph|1 ph sh75000]", "ph sh70000", "lt1"],
        widths: [38_100, 44_450, 50_800, 25_400, 12_700], edge: "ph", cap: "rnd", rounding: 114_300, light: None,
        effects: [NONE; 6],
        connector_widths: [50_800, 63_500, 76_200], connector_colour: "ph", connector_cap: "rnd", connector_rounding: 152_400, arrow_size: 1,
        connector_effects: [NONE; 3],
    },
    Want {
        id: "honeydusk", name: "Honeydusk", number: 1210,
        fills: ["ph", "ph ti40000", "lin135[0 ph ti65000|1 ph]", "lin135[0 ph|1 ph sh75000]", "ph sh65000", "lt1"],
        widths: [15_875, 22_225, 28_575, 15_875, 6_350], edge: "ph sh60000", cap: "flat", rounding: 25_400, light: None,
        effects: [
            "shadow 63500/38100/8100000 ph sh60000 a40000", NONE, "shadow 88900/50800/8100000 ph sh60000 a45000",
            "shadow 127000/76200/8100000 ph sh60000 a50000", "shadow 31750/19050/8100000 ph sh60000 a40000", NONE,
        ],
        connector_widths: [15_875, 22_225, 28_575], connector_colour: "ph", connector_cap: "flat", connector_rounding: 25_400, arrow_size: 2,
        connector_effects: ["shadow 38100/19050/8100000 ph sh60000 a30000", NONE, "shadow 50800/25400/8100000 ph sh60000 a35000"],
    },
    Want {
        id: "pewtermark", name: "Pewtermark", number: 1211,
        fills: [
            "ph", "ph ti50000", "lin45[0 ph ti70000|0.4 ph ti30000|1 ph sh85000]", "lin45[0 ph|0.5 ph ti60000|1 ph sh60000]", "ph sh55000", "lt1",
        ],
        widths: [12_700, 19_050, 28_575, 12_700, 6_350], edge: "ph sh45000", cap: "flat", rounding: 12_700,
        light: Some(("threePt", "t", "metal", Some((9_525, "ph sh45000")))),
        effects: [
            "shadow 25400/19050/2700000 black a40000 + bevel angle 38100x19050", NONE,
            "shadow 38100/25400/2700000 black a42000 + bevel angle 63500x25400",
            "shadow 50800/38100/2700000 black a45000 + bevel hardEdge 76200x38100",
            "shadow 12700/12700/2700000 black a40000 + bevel angle 25400x12700", NONE,
        ],
        connector_widths: [19_050, 25_400, 34_925], connector_colour: "ph sh45000", connector_cap: "sq", connector_rounding: 0, arrow_size: 3,
        connector_effects: [NONE, NONE, "shadow 25400/12700/2700000 black a30000"],
    },
    Want {
        id: "dewbead", name: "Dewbead", number: 1212,
        fills: [
            "ph", "topleft[0 ph ti15000|1 ph ti50000]", "topleft[0 ph ti30000|1 ph]", "topleft[0 ph ti75000|1 ph sh65000]", "ph sh65000", "lt1",
        ],
        widths: [9_525, 12_700, 19_050, 9_525, 6_350], edge: "ph sh70000", cap: "rnd", rounding: 127_000,
        light: Some(("balanced", "tl", "plastic", None)),
        effects: [
            "shadow 63500/25400/5400000 black a22000 + bevel convex 76200x50800", NONE,
            "shadow 88900/38100/5400000 black a25000 + bevel convex 101600x76200",
            "shadow 127000/50800/5400000 black a28000 + bevel circle 127000x101600",
            "shadow 38100/12700/5400000 black a22000 + bevel convex 50800x25400", NONE,
        ],
        connector_widths: [12_700, 19_050, 25_400], connector_colour: "ph", connector_cap: "rnd", connector_rounding: 127_000, arrow_size: 2,
        connector_effects: ["shadow 38100/12700/5400000 black a18000", NONE, "shadow 50800/19050/5400000 black a22000"],
    },
];

// ---- the data in the design's words ---------------------------------------------------------------------------------------------------

fn colour(c: &ThemeColour) -> String {
    let mut out = match c.base {
        ThemeBase::Slot(SchemeSlot::PhClr) => "ph".to_owned(),
        ThemeBase::Slot(SchemeSlot::Lt1) => "lt1".to_owned(),
        ThemeBase::Slot(SchemeSlot::Dk1) => "dk1".to_owned(),
        ThemeBase::Rgb(rgb) if rgb == Rgba::BLACK => "black".to_owned(),
        other => format!("{other:?}"),
    };
    for m in &c.modifiers {
        let (word, v) = match *m {
            ColorTransform::Tint(v) => ("ti", v),
            ColorTransform::Shade(v) => ("sh", v),
            ColorTransform::SatMod(v) => ("sm", v),
            ColorTransform::Alpha(v) => ("a", v),
            other => panic!("a modifier the design does not use: {other:?}"),
        };
        out.push_str(&format!(" {word}{v}"));
    }
    out
}

fn fill(f: &FillEntry) -> String {
    match f {
        FillEntry::Solid(c) => colour(c),
        FillEntry::Gradient(g) => {
            assert_eq!(g.rotate_with_shape, Some(true), "a gradient turns with its shape");
            let stops: Vec<String> = g.stops.iter().map(|s| format!("{} {}", s.pos, colour(&s.colour))).collect();
            let kind = match g.kind {
                GradientKind::Linear { degrees } => format!("lin{degrees}"),
                GradientKind::Circle { focus } => match focus {
                    Some(FillToRect::CENTRE) => "centre".to_owned(),
                    Some(FillToRect { l: 50_000, t: 0, r: 50_000, b: 100_000 }) => "top".to_owned(),
                    Some(FillToRect { l: 0, t: 0, r: 100_000, b: 100_000 }) => "topleft".to_owned(),
                    other => format!("circle {other:?}"),
                },
                other => format!("{other:?}"),
            };
            format!("{kind}[{}]", stops.join("|"))
        }
        other => format!("{other:?}"),
    }
}

fn effect(e: &EffectEntry) -> String {
    assert!(!e.has_inner_shadow, "no scheme writes an inner shadow");
    let mut out = Vec::new();
    if let Some(g) = &e.glow {
        out.push(format!("glow {} {}", g.radius_emu, colour(&g.colour)));
    }
    if let Some(s) = &e.outer_shadow {
        assert_eq!((s.scale_x, s.scale_y, s.skew_x, s.skew_y), (1.0, 1.0, 0, 0), "no scheme skews or scales a shadow");
        out.push(format!("shadow {}/{}/{} {}", s.blur_emu, s.dist_emu, s.dir, colour(&s.colour)));
    }
    if let Some(r) = &e.reflection {
        // The rest of a reflection is one for all: down, mirrored, no fade past the end.
        let same = ReflectionEntry {
            blur_emu: r.blur_emu,
            start_alpha: r.start_alpha,
            end_pos: r.end_pos,
            dist_emu: r.dist_emu,
            start_pos: 0,
            end_alpha: 0,
            dir: 5_400_000,
            fade_dir: 5_400_000,
            scale_x: 100_000,
            scale_y: -100_000,
            skew_x: 0,
            skew_y: 0,
            align: "bl".to_owned(),
            rotate_with_shape: false,
        };
        assert_eq!(**r, same);
        out.push(format!("reflection {}/{}/{}/{}", r.blur_emu, r.start_alpha, r.end_pos, r.dist_emu));
    }
    if let Some(radius) = e.soft_edge_emu {
        out.push(format!("soft {radius}"));
    }
    if let Some(shape) = &e.sp3d {
        let BevelEntry { width_emu, height_emu, preset } = shape.bevel_top.as_ref().expect("a bevel entry has a top bevel");
        out.push(format!("bevel {preset} {width_emu}x{height_emu}"));
        assert_eq!((shape.bevel_bottom.is_none(), shape.extrusion_height_emu, shape.z_emu), (true, None, None), "no depth and no bottom bevel");
    }
    assert_eq!(e.scene3d.is_some(), e.sp3d.is_some(), "a bevel brings its scene and a scene its bevel");
    if out.is_empty() { NONE.to_owned() } else { out.join(" + ") }
}

fn fills(l: &StyleLists) -> Vec<String> {
    l.fills.iter().map(|f| fill(f.as_ref().unwrap())).collect()
}

fn effects(l: &StyleLists) -> Vec<String> {
    l.effects.iter().map(|e| effect(e.as_ref().unwrap())).collect()
}

fn scheme(id: &str) -> &'static OfferedScheme {
    theme::find_scheme(id).unwrap_or_else(|| panic!("no scheme {id}"))
}

/// The part the catalogue holds for a scheme, read as the model holds one.
fn part_of(id: &str) -> Theme {
    read_theme_part("theme.xml", scheme(id).part_bytes())
}

// ---- the catalogue --------------------------------------------------------------------------------------------------------------------

#[test]
fn the_menus_offer_the_five_themes_and_then_the_twelve_schemes_in_order() {
    let offered = theme::offered_schemes();
    assert_eq!(offered.len(), 17);
    let (themes, schemes) = offered.split_at(5);
    assert!(themes.iter().all(|s| s.kind == "theme"));
    let got: Vec<(&str, &str, u32, &str)> = schemes.iter().map(|s| (s.id, s.name, s.number, s.kind)).collect();
    let want: Vec<(&str, &str, u32, &str)> = WANT.iter().map(|w| (w.id, w.name, w.number, "scheme")).collect();
    assert_eq!(got, want);
    // theme.list shows the same, with a kind for each.
    let mut s = blank_session();
    let r = run(&mut s, "theme.list", json!({}));
    let listed: Vec<(String, String)> =
        r["schemes"].as_array().unwrap().iter().map(|e| (e["id"].as_str().unwrap().to_owned(), e["kind"].as_str().unwrap().to_owned())).collect();
    assert_eq!(listed, offered.iter().map(|e| (e.id.to_owned(), e.kind.to_owned())).collect::<Vec<_>>());
    // A scheme is not a theme: the Themes gallery does not list one.
    assert_eq!(r["themes"].as_array().unwrap().len(), 5);
}

#[test]
fn ids_names_and_numbers_are_unique_among_themes_schemes_and_colour_sets() {
    let mut ids = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut numbers = BTreeSet::new();
    for t in theme::catalogue() {
        assert!(ids.insert(t.id.to_owned()) && names.insert(t.name.to_ascii_lowercase()) && numbers.insert(t.scheme()), "{}", t.id);
    }
    for set in theme::color_sets() {
        assert!(ids.insert(set.id().to_owned()) && names.insert(set.name().to_ascii_lowercase()) && numbers.insert(set.scheme()), "{}", set.id());
    }
    for w in &WANT {
        assert!(ids.insert(w.id.to_owned()) && names.insert(w.name.to_ascii_lowercase()) && numbers.insert(w.number), "{}", w.id);
        assert!((1201..=1212).contains(&w.number), "{}", w.id);
    }
}

#[test]
fn each_scheme_holds_the_numbers_of_the_design() {
    for w in &WANT {
        let part = part_of(w.id);
        let e = &part.entries;
        // The part carries the scheme's number as its effect and its connector scheme, with a GUID in the catalogue's pattern.
        let guid = format!("{{D1AC4AF7-0000-4000-8000-{:012X}}}", w.number);
        for id in [&part.effect_scheme_id, &part.connector_scheme_id] {
            let id = id.as_ref().unwrap();
            assert_eq!((id.scheme_enum, id.scheme_guid.as_deref()), (w.number, Some(guid.as_str())), "{}", w.id);
        }
        let shape = e.lists(false);
        assert_eq!(fills(shape), w.fills, "{}", w.id);
        assert_eq!(effects(shape), w.effects, "{}", w.id);
        for (i, line) in shape.lines.iter().enumerate() {
            let line = line.as_ref().unwrap();
            let width = if i == 5 { w.widths[0] } else { w.widths[i] };
            assert_eq!(line.width_emu, Some(width), "{} line {}", w.id, i + 1);
            assert_eq!(
                (line.cap.as_deref(), line.compound.as_deref(), line.dash.as_deref()),
                (Some(w.cap), Some("sng"), Some(if i == 3 { "dash" } else { "solid" })),
                "{} line {}",
                w.id,
                i + 1
            );
            let paint = line.fill.as_ref().unwrap();
            if i == 5 {
                assert_eq!(paint, &FillEntry::NoFill, "{}", w.id);
            } else {
                assert_eq!(fill(paint), w.edge, "{} line {}", w.id, i + 1);
            }
        }
        let connector = e.lists(true);
        assert_eq!(fills(connector), ["ph"; 3], "{}", w.id);
        assert_eq!(effects(connector), w.connector_effects, "{}", w.id);
        for (i, line) in connector.lines.iter().enumerate() {
            let line = line.as_ref().unwrap();
            assert_eq!(
                (line.width_emu, line.cap.as_deref(), line.compound.as_deref(), line.dash.as_deref()),
                (Some(w.connector_widths[i]), Some(w.connector_cap), Some("sng"), Some("solid")),
                "{} connector line {}",
                w.id,
                i + 1
            );
            assert_eq!(fill(line.fill.as_ref().unwrap()), w.connector_colour, "{}", w.id);
        }
        // `vt:lineEx`: the scheme's rounding, no ends, and arrowheads of the size it gives; position 1 belongs to no entry.
        let line_ex = |rounding: i64, size: u32, pattern: u32| {
            Some(LineEx {
                rounding_emu: Some(rounding),
                start: Some(0),
                start_size: Some(size),
                end: Some(0),
                end_size: Some(size),
                pattern: Some(pattern),
                sketch: None,
            })
        };
        // Dashed for line 4 and none for line 6, one place ahead.
        let shapes: Vec<Option<LineEx>> = [1, 1, 1, 1, 2, 1, 0].into_iter().map(|pattern| line_ex(w.rounding, 2, pattern)).collect();
        assert_eq!(e.line_ex, shapes, "{}", w.id);
        assert_eq!(e.connector_line_ex, vec![line_ex(w.connector_rounding, w.arrow_size, 1); 4], "{}", w.id);
        // The scene, the light and the surface of a bevel.
        for entry in shape.effects.iter().flatten() {
            let Some(three_d) = &entry.sp3d else { continue };
            let (rig, direction, material, contour) = w.light.unwrap_or_else(|| panic!("{}: a bevel and no light", w.id));
            let scene = entry.scene3d.as_ref().unwrap();
            assert_eq!((scene.camera.preset.as_str(), scene.camera.rotation), ("orthographicFront", None), "{}", w.id);
            assert_eq!(
                (scene.light_rig.rig.as_str(), scene.light_rig.direction.as_str(), scene.light_rig.rotation),
                (rig, direction, Some(Rotation3d::default())),
                "{}",
                w.id
            );
            assert_eq!(three_d.material.as_deref(), Some(material), "{}", w.id);
            assert_eq!(
                (three_d.contour_width_emu, three_d.contour_colour.as_ref().map(colour)),
                (contour.map(|c| c.0), contour.map(|c| c.1.to_owned())),
                "{}",
                w.id
            );
        }
    }
}

#[test]
fn each_scheme_has_the_lists_of_a_theme_and_names_no_colour_of_its_own() {
    for w in &WANT {
        let part = part_of(w.id);
        let e = &part.entries;
        assert_eq!(
            (e.effect.fills.len(), e.effect.lines.len(), e.effect.effects.len(), e.line_ex.len(), e.fill_props.len(), e.fonts.len()),
            (6, 6, 6, 7, 6, 6),
            "{}",
            w.id
        );
        assert_eq!(
            (e.connector.fills.len(), e.connector.lines.len(), e.connector.effects.len(), e.connector_line_ex.len(), e.connector_fonts.len()),
            (3, 3, 3, 4, 3),
            "{}",
            w.id
        );
        // `a:bgFillStyleLst` is not read into the model: three of each, counted in the part itself.
        let root = parse_with(scheme(w.id).part_bytes(), &XmlLimits::default()).unwrap();
        let elements = root.child("themeElements").unwrap();
        let background = |scheme: &El| scheme.child("bgFillStyleLst").unwrap().elements().count();
        assert_eq!(background(elements.child("fmtScheme").unwrap()), 3, "{}", w.id);
        let connector = elements.child("extLst").unwrap().elements().find_map(|ext| ext.child("fmtConnectorScheme")).unwrap();
        assert_eq!(background(connector), 3, "{}", w.id);
        assert_eq!(elements.child("fmtScheme").unwrap().attr("name"), Some(w.name), "{}", w.id);
        assert_eq!(connector.attr("name"), Some(w.name), "{}", w.id);
        // Lines 1 to 3 and 5 are solid, and a line end is never given.
        for (i, ex) in e.line_ex.iter().chain(&e.connector_line_ex).enumerate() {
            let ex = ex.unwrap();
            assert_eq!((ex.start, ex.end), (Some(0), Some(0)), "{} {i}", w.id);
        }
        for n in [1, 2, 3, 5] {
            assert_eq!(e.line_ex[n].unwrap().pattern, Some(1), "{} line {n}", w.id);
        }
        // The fonts are the themes' own: the shape's colour twice, the theme's dark colour for the words on a plain colour, then its light one.
        let fonts: Vec<String> = e.fonts.iter().flatten().filter_map(|f| f.colour.as_ref()).map(colour).collect();
        assert_eq!(fonts, ["ph", "ph", "dk1", "lt1", "lt1", "lt1"], "{}", w.id);
        // No colour is a fixed one but black: the placeholder, `lt1` or black, and `dk1` in that third font alone.
        let text: Vec<String> = [&e.effect, &e.connector]
            .iter()
            .flat_map(|l| {
                let lines = l.lines.iter().flatten().filter_map(|l| l.fill.as_ref()).filter(|f| **f != FillEntry::NoFill).map(fill);
                fills(l).into_iter().chain(lines).chain(effects(l))
            })
            .chain(e.connector_fonts.iter().flatten().filter_map(|f| f.colour.as_ref()).map(colour))
            .collect();
        for t in text {
            assert!(!t.contains("Rgb") && !t.contains("Slot") && !t.contains("dk1"), "{}: {t}", w.id);
        }
    }
}

/// FNV-1a 64 of the bytes: a pin of a part's content that needs no hashing crate.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Id, length and FNV-1a 64 of the part of each scheme: what a drawing saved with a scheme holds lists of.
const PINNED_PARTS: [(&str, usize, u64); 12] = [
    ("moonhalo", 9_952, 7_784_220_187_321_952_059),
    ("barkprint", 9_773, 13_510_433_035_915_217_993),
    ("mistpane", 9_785, 10_729_553_533_269_562_391),
    ("thistledown", 9_906, 15_223_453_075_192_936_260),
    ("fenlight", 9_504, 14_356_131_444_182_063_709),
    ("brookpebble", 10_742, 4_891_205_649_768_505_881),
    ("riverglass", 9_685, 10_853_447_467_878_935_682),
    ("fogmeadow", 9_495, 4_550_149_806_006_924_499),
    ("switchback", 8_710, 12_268_487_068_171_221_919),
    ("honeydusk", 10_054, 16_930_082_449_307_070_643),
    ("pewtermark", 11_334, 574_040_719_299_706_344),
    ("dewbead", 11_145, 9_290_096_331_808_761_197),
];

#[test]
fn the_parts_of_the_twelve_schemes_are_the_bytes_pinned() {
    let got: Vec<(&str, usize, u64)> = WANT.iter().map(|w| (w.id, scheme(w.id).part_bytes().len(), fnv(scheme(w.id).part_bytes()))).collect();
    assert_eq!(got, PINNED_PARTS.to_vec());
}

// ---- a page takes a scheme ------------------------------------------------------------------------------------------------------------

/// A Tidepool page with a rectangle that follows the `Theme` style.
fn themed() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    (s, id)
}

fn numbers(s: &Session, page: u32) -> [u32; 7] {
    theme::selection_of(doc(s), page).unwrap().numbers()
}

/// The theme part of the drawing that a page of theme `primary` with these effect and connector schemes reads.
fn composite(d: &Document, effects: u32, connectors: u32) -> Arc<Theme> {
    let found: Vec<Arc<Theme>> = d
        .themes
        .iter()
        .filter(|t| {
            [&t.theme_scheme_id, &t.effect_scheme_id, &t.connector_scheme_id].map(|id| id.as_ref().map_or(0, |i| i.scheme_enum))
                == [1001, effects, connectors]
        })
        .cloned()
        .collect();
    assert_eq!(found.len(), 1, "one part with theme 1001, effects {effects} and connectors {connectors}");
    found[0].clone()
}

#[test]
fn the_effects_of_a_scheme_are_written_into_the_pages_own_theme_part() {
    for w in &WANT {
        let (mut s, _) = themed();
        let steps = s.history().unwrap().undo_len();
        let before = snapshot(&s).document;
        let r = run(&mut s, "theme.effects", json!({"scheme": w.id}));
        assert_eq!((r["changed_pages"].clone(), r["theme_added"].clone()), (json!([1]), json!(true)), "{}: {r}", w.id);
        assert_eq!(numbers(&s, 1), [1001, 1001, w.number, 1001, 1001, 0, 0], "{}", w.id);
        let made = composite(doc(&s), w.number, 1001);
        let (own, data) = (&theme::find("tidepool").unwrap().def.entries, part_of(w.id).entries);
        assert_eq!((&made.entries.effect, &made.entries.line_ex), (&data.effect, &data.line_ex), "{}", w.id);
        assert_eq!((&made.entries.fill_props, &made.entries.fonts), (&data.fill_props, &data.fonts), "{}", w.id);
        assert_eq!((&made.entries.connector, &made.entries.connector_line_ex), (&own.connector, &own.connector_line_ex), "{}", w.id);
        assert_eq!((&made.entries.colour_variants, &made.entries.style_variants), (&own.colour_variants, &own.style_variants), "{}", w.id);
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{}: one step", w.id);
        assert_eq!(check_session(&s), Ok(()));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(numbers(&s, 1)[2], 1001, "{}", w.id);
        assert_eq!(snapshot(&s).document, before, "{}", w.id);
    }
}

/// The number the theme functions answer for the cell `name` of shape `id` of page 1.
fn answer(d: &Document, id: u32, name: &str) -> f64 {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    match diacraft_calc::evaluate(d, &CellAddress::new(SheetRef::Shape(at), CellAddr::direct(name)), &mut ctx) {
        Calc::Number(q) => q.stored,
        other => panic!("{name} of shape {id}: {other:?}"),
    }
}

const EMU_PER_INCH: f64 = 914_400.0;

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got}, expected {want}");
}

#[test]
fn the_connectors_of_a_scheme_change_the_connector_and_not_the_box() {
    for w in &WANT {
        let (mut s, a) = themed();
        let b = drop_shape(&mut s, "legacy.rectangle", 7.0, 4.0);
        let c = run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap() as u32;
        let box_cells = ["LineWeight", "Rounding", "ShapeShdwBlur", "ShapeShdwOffsetX", "FillForegndTrans"];
        let before: Vec<f64> = box_cells.iter().map(|n| answer(doc(&s), a, n)).collect();
        run(&mut s, "theme.connectors", json!({"scheme": w.id}));
        assert_eq!(numbers(&s, 1), [1001, 1001, 1001, w.number, 1001, 0, 0], "{}", w.id);
        near(answer(doc(&s), c, "LineWeight"), w.connector_widths[0] as f64 / EMU_PER_INCH, w.id);
        near(answer(doc(&s), c, "Rounding"), w.connector_rounding as f64 / EMU_PER_INCH, w.id);
        near(answer(doc(&s), c, "EndArrowSize"), f64::from(w.arrow_size), w.id);
        assert_eq!(box_cells.iter().map(|n| answer(doc(&s), a, n)).collect::<Vec<_>>(), before, "{}: the box is as it was", w.id);
    }
}

#[test]
fn the_effect_of_a_default_page_shows_what_the_design_says_it_draws_today() {
    let after = |id: &str| {
        let (mut s, shape) = themed();
        run(&mut s, "theme.effects", json!({"scheme": id}));
        (s, shape)
    };
    let pt = 1.0 / 72.0;
    let diagonal = 3.0 * pt * std::f64::consts::FRAC_1_SQRT_2;
    let (s, a) = after("moonhalo");
    near(answer(doc(&s), a, "ShapeShdwBlur"), 6.0 * pt, "halo blur");
    near(answer(doc(&s), a, "ShapeShdwOffsetX"), 0.0, "halo x");
    near(answer(doc(&s), a, "ShapeShdwOffsetY"), 0.0, "halo y");
    near(answer(doc(&s), a, "ShdwForegndTrans"), 0.6, "halo transparency");
    let (s, a) = after("barkprint");
    near(answer(doc(&s), a, "ShapeShdwOffsetX"), diagonal, "print x");
    near(answer(doc(&s), a, "ShapeShdwOffsetY"), -diagonal, "print y");
    near(answer(doc(&s), a, "ShapeShdwBlur"), 0.0, "print blur");
    near(answer(doc(&s), a, "ShdwForegndTrans"), 0.0, "print is opaque");
    near(answer(doc(&s), a, "LineWeight"), 2.25 * pt, "print line");
    let (s, a) = after("thistledown");
    near(answer(doc(&s), a, "ShapeShdwOffsetY"), -3.0 * pt, "float y");
    near(answer(doc(&s), a, "ShapeShdwOffsetX"), 0.0, "float x");
    let (s, a) = after("honeydusk");
    near(answer(doc(&s), a, "ShapeShdwOffsetX"), -diagonal, "dusk x");
    near(answer(doc(&s), a, "ShapeShdwOffsetY"), -diagonal, "dusk y");
    let (s, a) = after("mistpane");
    near(answer(doc(&s), a, "FillForegndTrans"), 0.45, "frosted fill");
    let (s, a) = after("riverglass");
    near(answer(doc(&s), a, "FillGradientEnabled"), 1.0, "water fill");
    near(answer(doc(&s), a, "FillGradientAngle"), 270.0_f64.to_radians(), "water fill angle");
}

#[test]
fn a_mist_connector_is_see_through() {
    let (mut s, a) = themed();
    let b = drop_shape(&mut s, "legacy.rectangle", 7.0, 4.0);
    let c = run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap() as u32;
    run(&mut s, "theme.connectors", json!({"scheme": "mistpane"}));
    near(answer(doc(&s), c, "LineColorTrans"), 0.2, "mist connector");
}

#[test]
fn no_scheme_leaves_a_themed_cell_unanswered_in_any_variant() {
    for w in &WANT {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
        let b = drop_shape(&mut s, "ellipse", 7.0, 4.0);
        run(&mut s, "shape.set_text", json!({"id": a, "text": "Start"}));
        run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
        run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
        run(&mut s, "theme.effects", json!({"scheme": w.id}));
        run(&mut s, "theme.connectors", json!({"scheme": w.id}));
        for variant in 0..4 {
            run(&mut s, "theme.variant", json!({"variant": variant}));
            let noted = format!("{:?}", render(&s).skipped);
            assert!(!noted.contains("ThemeUnanswered"), "{} variant {variant}: {noted}", w.id);
        }
    }
}

// ---- refusals -------------------------------------------------------------------------------------------------------------------------

fn words(e: &EngineError) -> String {
    match e {
        EngineError::Failed { msg, .. } | EngineError::BadParams { msg, .. } => msg.clone(),
        EngineError::Disabled { reason, .. } => reason.clone(),
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

#[test]
fn a_scheme_is_refused_as_a_theme() {
    let (mut s, _) = themed();
    let before = snapshot(&s);
    for (command, params) in [("theme.apply", json!({"theme": "fenlight"})), ("theme.preview", json!({"theme": "Fenlight"}))] {
        let e = s.execute(command, &params).unwrap_err();
        assert!(matches!(e, EngineError::BadParams { .. }), "{command}: {e:?}");
        assert_eq!(words(&e), "Fenlight is an effect and connector scheme, not a theme: use theme.effects or theme.connectors", "{command}");
        assert_eq!(snapshot(&s), before, "{command}");
    }
    // The window's preview asks the session the same.
    let asked = theme::PreviewRequest::Theme { id: "moonhalo".to_owned(), variant: 0 };
    let Err(e) = s.preview_theme(1, &asked) else { panic!("a scheme is previewed as a theme") };
    assert!(words(&e).contains("not a theme"), "{e}");
}

#[test]
fn a_scheme_needs_a_page_with_a_theme() {
    let mut s = blank_session();
    drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let before = snapshot(&s);
    for command in ["theme.effects", "theme.connectors"] {
        let e = s.execute(command, &json!({"scheme": "fenlight"})).unwrap_err();
        assert!(words(&e).contains("no theme"), "{command}: {e}");
        assert_eq!(snapshot(&s), before, "{command}");
    }
}

#[test]
fn the_preview_of_a_scheme_changes_nothing_and_a_pointer_finds_it_by_any_case() {
    let (mut s, a) = themed();
    let before = snapshot(&s);
    let r = run(&mut s, "theme.preview", json!({"effects": "BARKPRINT", "ids": [a]}));
    assert_eq!((r["scheme"].clone(), r["changed_pages"].clone()), (Value::from("barkprint"), json!([1])), "{r}");
    assert_eq!(snapshot(&s), before);
}

// ---- the files ------------------------------------------------------------------------------------------------------------------------

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-theme-schemes-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The bytes of every theme part of a `.vsdx`, sorted.
fn theme_parts(path: &str) -> Vec<Vec<u8>> {
    let package = diacraft_opc::Package::read(&std::fs::read(path).unwrap(), &diacraft_opc::Limits::default()).unwrap();
    let mut out: Vec<Vec<u8>> =
        package.parts().filter(|name| name.to_ascii_lowercase().contains("/theme/theme")).map(|name| package.part(name).unwrap().to_vec()).collect();
    out.sort();
    out
}

#[test]
fn a_page_that_took_a_scheme_comes_back_from_every_format() {
    let dir = Dir::new();
    for w in &WANT {
        let (mut s, a) = themed();
        run(&mut s, "theme.effects", json!({"scheme": w.id}));
        run(&mut s, "theme.connectors", json!({"scheme": w.id}));
        let (selected, held) = (numbers(&s, 1), composite(doc(&s), w.number, w.number));
        assert_eq!(held.entries.effect, part_of(w.id).entries.effect, "{}", w.id);
        assert_eq!(held.entries.connector, part_of(w.id).entries.connector, "{}", w.id);
        let width = answer(doc(&s), a, "LineWeight");
        for ext in ["vsdx", "diacraft", "odg"] {
            let path = dir.path(&format!("{}.{ext}", w.id));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut t = opened(&path);
            let page = doc(&t).pages.get(0).unwrap().id;
            assert_eq!(numbers(&t, page), selected, "{} {ext}", w.id);
            let back = composite(doc(&t), w.number, w.number);
            assert_eq!(back.bytes, held.bytes, "{} {ext}", w.id);
            assert_eq!(back.entries, held.entries, "{} {ext}", w.id);
            if ext != "odg" {
                // A reader of an `.odg` numbers the shapes its own way; the other two keep them.
                assert_eq!(answer(doc(&t), a, "LineWeight"), width, "{} {ext}", w.id);
            }
            // Saved again with no edit, the parts are the same bytes.
            let again = dir.path(&format!("again-{}.{ext}", w.id));
            run(&mut t, "file.save_as", json!({"path": again}));
            if ext == "vsdx" {
                assert_eq!(theme_parts(&again), theme_parts(&path), "{}", w.id);
            }
            let u = opened(&again);
            assert_eq!(composite(doc(&u), w.number, w.number).bytes, held.bytes, "{} {ext}", w.id);
        }
    }
}
