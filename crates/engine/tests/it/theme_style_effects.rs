//! DiaCraft's own `Theme` style holds the 16 theme effect cells,
//! so a theme's glow, reflection, soft edges and bevel reach a shape that follows it.
//! The schemes are the catalogue's own effect schemes and Tidepool is one of the catalogue's themes; every drawing is made in code.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Value as Calc};
use diacraft_doc::{CellAddr, Document, Owner, SheetRef};
use diacraft_engine::{Session, theme::theme_style_id};
use diacraft_render::SkipKind;
use serde_json::json;

use crate::edit::{doc, drop_shape};
use crate::format::{fv, render};
use crate::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

/// The 16 effect cells the `Theme` style holds with the theme's marker, in the order.
const EFFECT_CELLS: [&str; 16] = [
    "GlowColor",
    "GlowColorTrans",
    "GlowSize",
    "ReflectionTrans",
    "ReflectionSize",
    "ReflectionDist",
    "ReflectionBlur",
    "SoftEdgesSize",
    "BevelTopType",
    "BevelTopWidth",
    "BevelTopHeight",
    "BevelContourColor",
    "BevelContourSize",
    "BevelMaterialType",
    "BevelLightingType",
    "BevelLightingAngle",
];

/// A drawing of one rectangle, given Tidepool and then `scheme`'s effects when one is named.
fn themed(scheme: Option<&str>) -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    if let Some(scheme) = scheme {
        run(&mut s, "theme.effects", json!({"scheme": scheme}));
    }
    (s, id)
}

/// What a cell of a sheet works out to, the theme asked through its marker.
fn answer(d: &Document, sheet: SheetRef, cell: &str) -> Calc {
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    diacraft_calc::evaluate(d, &CellAddress::new(sheet, CellAddr::direct(cell)), &mut ctx)
}

fn of_shape(s: &Session, id: u32, cell: &str) -> Calc {
    let d = doc(s);
    answer(d, SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap()), cell)
}

fn number(v: Calc) -> f64 {
    match v {
        Calc::Number(q) => q.stored,
        other => panic!("not a number: {other:?}"),
    }
}

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-9, "{what}: {got}, expected {want}");
}

/// The 16 cells of the `Theme` style as the model holds them.
fn style_cells(d: &Document) -> Vec<(String, (Option<String>, String))> {
    let style = theme_style_id(d).expect("the Theme style");
    let sheet = &d.style(style).expect("the Theme style").sheet;
    EFFECT_CELLS.iter().map(|name| ((*name).to_owned(), sheet.cell(name).map_or_else(|| panic!("the Theme style holds no {name}"), fv))).collect()
}

// ---- V1: a glow --------------------------------------------------------------------------------------------------------------------------

#[test]
fn v1_a_fenlight_glow_reaches_a_shape_that_follows_the_theme_style() {
    let (s, id) = themed(Some("fenlight"));
    near(number(of_shape(&s, id, "GlowSize")) * 72.0, 4.0, "GlowSize");
    near(number(of_shape(&s, id, "GlowColorTrans")), 0.6, "GlowColorTrans");
    let mut s = s;
    let glow = run(&mut s, "shape.formatting", json!({"ids": [id]}))["shapes"][0]["glow"].clone();
    assert_eq!((glow["size"].clone(), glow["transparency"].clone()), (json!(4.0), json!(60.0)), "{glow}");
    let r = render(&s);
    assert_eq!(r.count(SkipKind::Glow), 0, "the glow is drawn: {:?}", r.skipped);
    assert_eq!(r.count(SkipKind::ThemeUnanswered), 0, "the theme answers every cell: {:?}", r.skipped);
    assert_eq!(check_session(&s), Ok(()));
}

// ---- V2: a bevel, a reflection and a soft edge -------------------------------------------------------------------------------------------

#[test]
fn v2_pewtermark_riverglass_and_fogmeadow_reach_the_shape_through_the_style() {
    let (s, id) = themed(Some("pewtermark"));
    assert_eq!(number(of_shape(&s, id, "BevelTopType")), 5.0, "BevelTopType");
    assert_eq!(number(of_shape(&s, id, "BevelMaterialType")), 4.0, "BevelMaterialType");
    assert_eq!(number(of_shape(&s, id, "BevelLightingType")), 1.0, "BevelLightingType");
    near(number(of_shape(&s, id, "BevelContourSize")) * 72.0, 0.75, "BevelContourSize");

    let (s, id) = themed(Some("riverglass"));
    near(number(of_shape(&s, id, "ReflectionSize")), 0.3, "ReflectionSize");
    near(number(of_shape(&s, id, "ReflectionTrans")), 0.55, "ReflectionTrans");

    let (s, id) = themed(Some("fogmeadow"));
    near(number(of_shape(&s, id, "SoftEdgesSize")) * 72.0, 2.5, "SoftEdgesSize");
    assert_eq!(check_session(&s), Ok(()));
}

// ---- V3: a theme with no effect beyond shadows -------------------------------------------------------------------------------------------

#[test]
fn v3_tidepools_effects_answer_the_roots_values_on_all_sixteen_cells() {
    let (s, id) = themed(None);
    let d = doc(&s);
    for (name, held) in style_cells(d) {
        assert_eq!(held, (Some("THEMEVAL()".to_owned()), "Themed".to_owned()), "{name}");
        let from_shape = of_shape(&s, id, &name);
        let from_root = answer(d, SheetRef::Style(0), &name);
        assert_eq!(from_shape, from_root, "{name} answers the root's value: {from_shape:?} is not {from_root:?}");
    }
    // The page draws as it did before the style held these cells: Tidepool's entry has no glow, reflection, soft edge or bevel, and no cell is left unanswered.
    let r = render(&s);
    assert_eq!(r.count(SkipKind::ThemeUnanswered), 0, "{:?}", r.skipped);
    assert_eq!(r.count(SkipKind::Glow), 0, "{:?}", r.skipped);
    assert_eq!(r.count(SkipKind::SoftEdges), 0, "{:?}", r.skipped);
    assert_eq!(check_session(&s), Ok(()));
}

// ---- V4: a save and an open --------------------------------------------------------------------------------------------------------------

#[test]
fn v4_the_sixteen_cells_and_their_marker_survive_a_vsdx_save_and_open() {
    let (mut s, _) = themed(Some("fenlight"));
    let dir = Dir::new();
    let path = dir.path("theme-effects.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let t = opened(&path);
    for (name, held) in style_cells(doc(&t)) {
        assert_eq!(held, (Some("THEMEVAL()".to_owned()), "Themed".to_owned()), "{name}");
    }
    assert_eq!(check_session(&t), Ok(()));
}
