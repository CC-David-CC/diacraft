//! The effect cells a theme answers (`shape-effects.md`): the vectors of
//! and the marker half, the table of row by row, and what stands where an entry says
//! nothing.
//!
//! A themed cell is made as files hold one: the formula `THEMEVAL()` beside the saved value `Themed`. The theme part is the composed one of
//! `diacraft_testkit::theme` with the entries this file is about put in.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Value};
use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use diacraft_testkit::theme::{ThemeXml, scheme_clr, srgb_clr, style_variant};

use crate::{E, mismatch};

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// EMU in an inch.
const EMU: f64 = 914_400.0;

/// The 21 cells a theme can answer.
const THEMED: [&str; 21] = [
    "GlowColor",
    "GlowColorTrans",
    "GlowSize",
    "ReflectionBlur",
    "ReflectionDist",
    "ReflectionSize",
    "ReflectionTrans",
    "SoftEdgesSize",
    "SketchAmount",
    "SketchEnabled",
    "SketchFillChange",
    "SketchLineChange",
    "SketchLineWeight",
    "BevelTopType",
    "BevelTopWidth",
    "BevelTopHeight",
    "BevelContourColor",
    "BevelContourSize",
    "BevelMaterialType",
    "BevelLightingType",
    "BevelLightingAngle",
];

/// The seven cells of the 3-D rotation, which keep the root.
const ROTATION: [&str; 7] =
    ["RotationXAngle", "RotationYAngle", "RotationZAngle", "RotationType", "Perspective", "DistanceFromGround", "KeepTextFlat"];

/// An `a:effectStyle` of an effect list (`list` holds the `a:effectLst`'s children) and what follows the list (`a:scene3d`, `a:sp3d`).
fn effect(list: &str, after: &str) -> String {
    format!("<a:effectStyle><a:effectLst>{list}</a:effectLst>{after}</a:effectStyle>")
}

fn glow(rad: i64, colour: &str) -> String {
    effect(&format!("<a:glow rad=\"{rad}\">{colour}</a:glow>"), "")
}

fn scene3d(rig: &str, rev: i64) -> String {
    format!(
        "<a:scene3d><a:camera prst=\"orthographicFront\"/><a:lightRig rig=\"{rig}\" dir=\"t\"><a:rot lat=\"0\" lon=\"0\" rev=\"{rev}\"/></a:lightRig></a:scene3d>"
    )
}

/// A `vt:lineStyle` that holds a `vt:sketch` with these attributes.
fn sketched(attrs: &str) -> String {
    format!(
        "<vt:lineStyle><vt:lineEx rndg=\"0\" start=\"0\" startSize=\"2\" end=\"0\" endSize=\"2\" pattern=\"1\"/><vt:sketch {attrs}/></vt:lineStyle>"
    )
}

/// A `vt:lineStyle` with no sketch.
fn plain_line() -> String {
    "<vt:lineStyle><vt:lineEx rndg=\"0\" start=\"0\" startSize=\"2\" end=\"0\" endSize=\"2\" pattern=\"1\"/></vt:lineStyle>".to_owned()
}

/// A theme whose effect list is `effects` (entry 1 first), the rest as the composed theme.
fn with_effects(effects: Vec<String>) -> ThemeXml {
    ThemeXml { effects, ..ThemeXml::default() }
}

/// A theme whose one effect entry is `entry`, six times over, so that any of the six numbers picks it.
fn one_entry(entry: String) -> ThemeXml {
    with_effects(vec![entry; 6])
}

/// The shape selects the composed theme: every scheme cell 40, and the effect matrix `matrix`.
fn on_theme(sb: ShapeBuilder, matrix: &str) -> ShapeBuilder {
    FIVE.iter().fold(sb, |s, n| s.cell(n, "40")).cell("QuickStyleEffectsMatrix", matrix)
}

/// The cells `names` hold `THEMEVAL()` beside the marker.
fn themed(sb: ShapeBuilder, names: &[&str]) -> ShapeBuilder {
    names.iter().fold(sb, |s, n| s.formula(n, "THEMEVAL()", "Themed"))
}

/// A root style holding a number of its own in every effect cell, none the default.
fn root(r: StyleBuilder) -> StyleBuilder {
    [
        ("GlowColor", "#0a0b0c"),
        ("GlowColorTrans", "0.11"),
        ("GlowSize", "0.21"),
        ("ReflectionBlur", "0.31"),
        ("ReflectionDist", "0.41"),
        ("ReflectionSize", "0.51"),
        ("ReflectionTrans", "0.61"),
        ("SoftEdgesSize", "0.71"),
        ("SketchAmount", "7"),
        ("SketchEnabled", "0"),
        ("SketchFillChange", "0.12"),
        ("SketchLineChange", "0.13"),
        ("SketchLineWeight", "0.14"),
        ("SketchSeed", "99"),
        ("BevelTopType", "0"),
        ("BevelTopWidth", "0.15"),
        ("BevelTopHeight", "0.16"),
        ("BevelBottomType", "0"),
        ("BevelContourColor", "#0d0e0f"),
        ("BevelContourSize", "0.17"),
        ("BevelMaterialType", "0"),
        ("BevelLightingType", "0"),
        ("BevelLightingAngle", "5"),
        ("RotationXAngle", "0"),
        ("RotationYAngle", "0"),
        ("RotationZAngle", "0"),
        ("RotationType", "0"),
        ("Perspective", "0"),
        ("DistanceFromGround", "0"),
        ("KeepTextFlat", "0"),
    ]
    .iter()
    .fold(r, |r, (n, v)| r.cell(n, v))
}

fn at(name: &str) -> CellAddress {
    CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), CellAddr::direct(name))
}

fn evaluate(doc: &Document, name: &str) -> Value {
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    Evaluator::new(doc, &mut ctx).evaluate(&at(name))
}

/// The document of one themed shape over `theme`, with the root of [`root`].
fn doc(theme: &ThemeXml, setup: impl FnOnce(ShapeBuilder) -> ShapeBuilder) -> Document {
    let shape = setup(ShapeBuilder::new(1));
    let mut doc = DocBuilder::new().root(root).page(1, PageBuilder::new().shape(shape)).build();
    doc.themes.push(theme.part());
    doc
}

/// The themed cell `name` of a shape that picks entry `matrix` of `theme`.
fn answer(theme: &ThemeXml, matrix: &str, name: &str) -> Value {
    evaluate(&doc(theme, |s| themed(on_theme(s, matrix), &[name])), name)
}

fn check(id: &str, got: Value, want: E) {
    if let Some(why) = mismatch(&got, &want) {
        panic!("{id}: {why}");
    }
}

fn length(emu: i64) -> E {
    E::Any(emu as f64 / EMU)
}

fn number(v: f64) -> E {
    E::Any(v)
}

fn col(hex: &str) -> E {
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
    E::Col(byte(0), byte(2), byte(4))
}

/// The root's value of a cell: what a cell takes where the entry says nothing.
fn root_value(name: &str) -> Value {
    let d = doc(&ThemeXml::default(), |s| s);
    let at = CellAddress::new(SheetRef::Style(0), CellAddr::direct(name));
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    Evaluator::new(&d, &mut ctx).evaluate(&at)
}

fn check_root(id: &str, got: Value, name: &str) {
    assert_eq!(got, root_value(name), "{id}: {name} is not the root's");
}

#[test]
fn themefx_v1_matrix_0_is_the_root_and_the_variant_picks_the_entry() {
    // Matrix 0: the root's value, whatever the theme holds.
    let theme = with_effects(vec![glow(63_500, &srgb_clr("ff0000", &[])); 6]);
    check("THEMEFX", answer(&theme, "0", "GlowSize"), number(0.21));
    // Matrix 100: the first `vt:varStyle` of the variant has `effectIdx` 3, and only entry 3 holds a glow.
    let mut effects = vec![effect("", ""); 6];
    effects[2] = glow(63_500, &srgb_clr("ff0000", &[]));
    let theme = ThemeXml { effects, style_variants: Some(vec![style_variant(1, &[(1, 1, 3, 1)])]), ..ThemeXml::default() };
    check("THEMEFX", answer(&theme, "100", "GlowSize"), length(63_500));
    // 63500 EMU is 5 pt.
    check("THEMEFX", answer(&theme, "100", "GlowSize"), number(5.0 / 72.0));
}

#[test]
fn themefx_v2_a_reflection_by_its_attributes_and_drawingmls_defaults() {
    let theme = one_entry(effect("<a:reflection blurRad=\"88900\" stA=\"30000\" endPos=\"28000\"/>", ""));
    check("THEMEFX", answer(&theme, "1", "ReflectionBlur"), length(88_900));
    check("THEMEFX", answer(&theme, "1", "ReflectionSize"), number(0.28));
    check("THEMEFX", answer(&theme, "1", "ReflectionTrans"), number(0.7));
    check("THEMEFX", answer(&theme, "1", "ReflectionDist"), number(0.0));
    // An empty reflection: `endPos` 100000 and `stA` 100000 by default, so the whole size and no transparency.
    let bare = one_entry(effect("<a:reflection/>", ""));
    check("THEMEFX", answer(&bare, "1", "ReflectionSize"), number(1.0));
    check("THEMEFX", answer(&bare, "1", "ReflectionTrans"), number(0.0));
    check("THEMEFX", answer(&bare, "1", "ReflectionBlur"), number(0.0));
    let far = one_entry(effect("<a:reflection dist=\"12700\"/>", ""));
    check("THEMEFX", answer(&far, "1", "ReflectionDist"), length(12_700));
}

#[test]
fn themefx_v3_a_bevel_a_material_and_a_light_by_drawingmls_names() {
    let bare = one_entry(effect("", "<a:sp3d><a:bevelT/></a:sp3d>"));
    check("THEMEFX", answer(&bare, "1", "BevelTopType"), number(1.0));
    check("THEMEFX", answer(&bare, "1", "BevelTopWidth"), length(76_200));
    check("THEMEFX", answer(&bare, "1", "BevelTopHeight"), length(76_200));
    let art = one_entry(effect("", "<a:sp3d><a:bevelT w=\"25400\" h=\"38100\" prst=\"artDeco\"/></a:sp3d>"));
    check("THEMEFX", answer(&art, "1", "BevelTopType"), number(12.0));
    check("THEMEFX", answer(&art, "1", "BevelTopWidth"), length(25_400));
    check("THEMEFX", answer(&art, "1", "BevelTopHeight"), length(38_100));
    let soft = one_entry(effect("", "<a:sp3d prstMaterial=\"softEdge\"/>"));
    check("THEMEFX", answer(&soft, "1", "BevelMaterialType"), number(6.0));
    let lit = one_entry(effect("", &scene3d("twoPt", 2_700_000)));
    check("THEMEFX", answer(&lit, "1", "BevelLightingType"), number(13.0));
    check("THEMEFX", answer(&lit, "1", "BevelLightingAngle"), number(45.0));
}

#[test]
fn themefx_r3_every_bevel_material_and_light_name_gives_its_number() {
    let presets = [
        ("angle", 5),
        ("artDeco", 12),
        ("circle", 1),
        ("convex", 7),
        ("coolSlant", 4),
        ("cross", 3),
        ("divot", 9),
        ("hardEdge", 11),
        ("relaxedInset", 2),
        ("riblet", 10),
        ("slope", 8),
        ("softRound", 6),
    ];
    for (name, want) in presets {
        let theme = one_entry(effect("", &format!("<a:sp3d><a:bevelT prst=\"{name}\"/></a:sp3d>")));
        check(&format!("BevelTopType {name}"), answer(&theme, "1", "BevelTopType"), number(f64::from(want)));
    }
    let materials = [
        ("clear", 11),
        ("dkEdge", 5),
        ("flat", 7),
        ("legacyWireframe", 8),
        ("matte", 1),
        ("metal", 4),
        ("plastic", 3),
        ("powder", 9),
        ("softEdge", 6),
        ("translucentPowder", 10),
        ("warmMatte", 2),
    ];
    for (name, want) in materials {
        let theme = one_entry(effect("", &format!("<a:sp3d prstMaterial=\"{name}\"/>")));
        check(&format!("BevelMaterialType {name}"), answer(&theme, "1", "BevelMaterialType"), number(f64::from(want)));
    }
    let rigs = [
        ("balanced", 2),
        ("brightRoom", 15),
        ("chilly", 10),
        ("contrasting", 6),
        ("flat", 12),
        ("flood", 5),
        ("freezing", 11),
        ("glow", 14),
        ("harsh", 4),
        ("morning", 7),
        ("soft", 3),
        ("sunrise", 8),
        ("sunset", 9),
        ("threePt", 1),
        ("twoPt", 13),
    ];
    for (name, want) in rigs {
        let theme = one_entry(effect("", &scene3d(name, 0)));
        check(&format!("BevelLightingType {name}"), answer(&theme, "1", "BevelLightingType"), number(f64::from(want)));
    }
}

#[test]
fn themefx_r3_what_an_absent_element_or_an_unlisted_name_gives() {
    // An `a:sp3d` with no `prstMaterial` is the schema's `warmMatte`, 2; no `a:sp3d` is 0. No `a:scene3d` is no light.
    let colours = one_entry(effect("", "<a:sp3d/>"));
    check("BEVELMATERIALTYPE", answer(&colours, "1", "BevelMaterialType"), number(2.0));
    let nothing = one_entry(effect("", ""));
    check("BEVELMATERIALTYPE", answer(&nothing, "1", "BevelMaterialType"), number(0.0));
    check("THEMEFX", answer(&nothing, "1", "BevelLightingType"), number(0.0));
    check("THEMEFX", answer(&nothing, "1", "BevelTopType"), number(0.0));
    // Every other cell takes the root's value where the entry has no element of its kind.
    for name in THEMED {
        if matches!(name, "BevelMaterialType" | "BevelLightingType" | "BevelTopType" | "SketchEnabled") {
            continue;
        }
        check_root("THEMEFX", answer(&nothing, "1", name), name);
    }
    // `contourW` is DrawingML's 0 where an `a:sp3d` does not state it.
    check("THEMEFX", answer(&colours, "1", "BevelContourSize"), number(0.0));
    // A name the table does not hold is never made into a number: the root's.
    let odd = one_entry(effect("", "<a:sp3d prstMaterial=\"legacyMatte\"/>"));
    check_root("THEMEFX", answer(&odd, "1", "BevelMaterialType"), "BevelMaterialType");
    let odd = one_entry(effect("", &scene3d("legacyFlat1", 0)));
    check_root("THEMEFX", answer(&odd, "1", "BevelLightingType"), "BevelLightingType");
    let odd = one_entry(effect("", "<a:sp3d><a:bevelT prst=\"notAPreset\"/></a:sp3d>"));
    check_root("THEMEFX", answer(&odd, "1", "BevelTopType"), "BevelTopType");
}

#[test]
fn themefx_v4_a_sketch_by_the_line_style_at_the_next_position() {
    // Entry 1 reads the `vt:lineStyle` at position 2.
    let line_styles = vec![plain_line(), sketched("numPts=\"9\" lnAmp=\"10000\" fillAmp=\"10000\" lnWeight=\"3175\""), plain_line()];
    let theme = ThemeXml { line_styles, ..ThemeXml::default() };
    check("THEMEFX", answer(&theme, "1", "SketchEnabled"), number(1.0));
    check("THEMEFX", answer(&theme, "1", "SketchAmount"), number(9.0));
    check("THEMEFX", answer(&theme, "1", "SketchLineChange"), number(0.1));
    check("THEMEFX", answer(&theme, "1", "SketchFillChange"), number(0.1));
    check("THEMEFX", answer(&theme, "1", "SketchLineWeight"), length(3_175));
    check("THEMEFX", answer(&theme, "1", "SketchLineWeight"), number(0.25 / 72.0));
    // Position 3 has none: not a sketch, whatever the root says of the rest.
    check("THEMEFX", answer(&theme, "2", "SketchEnabled"), number(0.0));
    check_root("THEMEFX", answer(&theme, "2", "SketchAmount"), "SketchAmount");
    check_root("THEMEFX", answer(&theme, "2", "SketchLineWeight"), "SketchLineWeight");
    // `numPts` is 5 where the part states none; the other attributes it leaves out are the root's.
    let bare = ThemeXml { line_styles: vec![plain_line(), sketched("")], ..ThemeXml::default() };
    check("THEMEFX", answer(&bare, "1", "SketchEnabled"), number(1.0));
    check("THEMEFX", answer(&bare, "1", "SketchAmount"), number(5.0));
    check_root("THEMEFX", answer(&bare, "1", "SketchLineChange"), "SketchLineChange");
    check_root("THEMEFX", answer(&bare, "1", "SketchFillChange"), "SketchFillChange");
    check_root("THEMEFX", answer(&bare, "1", "SketchLineWeight"), "SketchLineWeight");
    // A part with no `vt:lineStyles`, or too few of them, has no sketch.
    let none = ThemeXml { line_styles: Vec::new(), ..ThemeXml::default() };
    check("THEMEFX", answer(&none, "1", "SketchEnabled"), number(0.0));
    check("THEMEFX", answer(&theme, "5", "SketchEnabled"), number(0.0));
    // The seed is not a theme cell: the root's.
    check_root("THEMEFX", answer(&theme, "1", "SketchSeed"), "SketchSeed");
}

#[test]
fn sketchenabled_v1_the_marker_over_an_entry_with_a_sketch_reads_1() {
    let theme = ThemeXml { line_styles: vec![plain_line(), sketched("numPts=\"3\"")], ..ThemeXml::default() };
    check("SKETCHENABLED", answer(&theme, "1", "SketchEnabled"), number(1.0));
}

#[test]
fn sketch_v11_the_connector_schemes_list_answers_a_connector_and_quickstyletype_3() {
    // The only `vt:sketch` is in the entry the connector scheme's line styles pick for matrix 1.
    let theme = ThemeXml { connector_line_styles: vec![plain_line(), sketched(""), plain_line(), plain_line()], ..ThemeXml::default() };
    let connector = |s: ShapeBuilder| themed(on_theme(s, "1").cell("BeginX", "0").cell("QuickStyleType", "0"), &["SketchEnabled"]);
    check("SKETCH", evaluate(&doc(&theme, connector), "SketchEnabled"), number(1.0));
    let rectangle = |s: ShapeBuilder| themed(on_theme(s, "1"), &["SketchEnabled"]);
    check("SKETCH", evaluate(&doc(&theme, rectangle), "SketchEnabled"), number(0.0));
    let typed = |s: ShapeBuilder| themed(on_theme(s, "1").cell("QuickStyleType", "3"), &["SketchEnabled"]);
    check("SKETCH", evaluate(&doc(&theme, typed), "SketchEnabled"), number(1.0));
    // And `QuickStyleType` 2 sends a connector back to the effect scheme.
    let two = |s: ShapeBuilder| themed(on_theme(s, "1").cell("BeginX", "0").cell("QuickStyleType", "2"), &["SketchEnabled"]);
    check("SKETCH", evaluate(&doc(&theme, two), "SketchEnabled"), number(0.0));
}

#[test]
fn themefx_v5_a_cell_the_table_does_not_hold_reads_the_root_and_never_an_error() {
    let theme = one_entry(effect("", "<a:sp3d><a:bevelT/><a:bevelB/></a:sp3d>"));
    check("THEMEFX", answer(&theme, "1", "BevelBottomType"), number(0.0));
    for name in ["BevelBottomWidth", "BevelBottomHeight", "BevelDepthColor", "BevelDepthSize", "SketchSeed"] {
        assert!(!matches!(answer(&theme, "1", name), Value::Error(_) | Value::Unsupported(_)), "{name}");
    }
}

#[test]
fn themefx_v6_colours_alone_make_no_bevel_and_a_local_value_beats_the_theme() {
    let colours = one_entry(effect(
        "",
        "<a:sp3d><a:extrusionClr><a:srgbClr val=\"102030\"/></a:extrusionClr><a:contourClr><a:srgbClr val=\"405060\"/></a:contourClr></a:sp3d>",
    ));
    check("THEMEFX", answer(&colours, "1", "BevelTopType"), number(0.0));
    let beveled = one_entry(effect("", "<a:sp3d><a:bevelT/></a:sp3d>"));
    let local = doc(&beveled, |s| on_theme(s, "1").cell("BevelTopType", "0"));
    check("THEMEFX", evaluate(&local, "BevelTopType"), number(0.0));
}

#[test]
fn themefx_v7_a_theme_glow_is_worked_out_and_the_rotation_cells_keep_the_root() {
    let theme = one_entry(glow(63_500, &srgb_clr("ff0000", &[])));
    check("THEMEFX", answer(&theme, "1", "GlowSize"), length(63_500));
    for name in ROTATION {
        check_root("THEMEFX", answer(&theme, "1", name), name);
    }
    check("THEMEFX", answer(&theme, "1", "RotationXAngle"), number(0.0));
}

#[test]
fn themefx_r3_the_glows_colour_and_its_transparency_and_the_contour_colour() {
    // A named colour, and `1 - alpha` for the transparency; a colour with no alpha is opaque.
    let theme = one_entry(glow(12_700, &srgb_clr("336699", &[("alpha", 40_000)])));
    check("THEMEFX", answer(&theme, "1", "GlowColor"), col("336699"));
    check("THEMEFX", answer(&theme, "1", "GlowColorTrans"), number(0.6));
    let opaque = one_entry(glow(12_700, &scheme_clr("accent3", &[])));
    check("THEMEFX", answer(&opaque, "1", "GlowColor"), col("214365"));
    check("THEMEFX", answer(&opaque, "1", "GlowColorTrans"), number(0.0));
    // `phClr` is what the shadow's Quick Style colour picks, as the shadow in the same entry takes it: accent 3 of the variant is colour 104.
    let placeholder = one_entry(glow(12_700, &scheme_clr("phClr", &[])));
    let picked = doc(&placeholder, |s| themed(on_theme(s, "1").cell("QuickStyleShadowColor", "4"), &["GlowColor"]));
    check("THEMEFX", evaluate(&picked, "GlowColor"), col("214365"));
    let contour = one_entry(effect("", "<a:sp3d contourW=\"25400\"><a:contourClr><a:schemeClr val=\"accent1\"/></a:contourClr></a:sp3d>"));
    check("THEMEFX", answer(&contour, "1", "BevelContourColor"), col("204060"));
    check("THEMEFX", answer(&contour, "1", "BevelContourSize"), length(25_400));
}

#[test]
fn themefx_r1_the_numbers_past_a_list_and_a_scheme_of_0_take_the_root() {
    let theme = one_entry(glow(63_500, &srgb_clr("ff0000", &[])));
    for matrix in ["0", "7", "99", "104"] {
        check_root("THEMEFX", answer(&theme, matrix, "GlowSize"), "GlowSize");
    }
    // The effect scheme of 0 is no list.
    let no_scheme = doc(&theme, |s| themed(on_theme(s, "1").cell("EffectSchemeIndex", "0"), &["GlowSize"]));
    check_root("SEL", evaluate(&no_scheme, "GlowSize"), "GlowSize");
    // The soft edge's radius, by the same route.
    let soft = one_entry(effect("<a:softEdge rad=\"31750\"/>", ""));
    check("THEMEFX", answer(&soft, "1", "SoftEdgesSize"), length(31_750));
}

#[test]
fn themefx_r1_a_connector_reads_the_connector_schemes_effect_list() {
    let theme = ThemeXml {
        effects: vec![glow(12_700, &srgb_clr("ff0000", &[])); 3],
        connector_effects: vec![glow(25_400, &srgb_clr("00ff00", &[])); 3],
        ..ThemeXml::default()
    };
    let connector = |s: ShapeBuilder| themed(on_theme(s, "1").cell("BeginX", "0"), &["GlowSize"]);
    check("THEMEFX", evaluate(&doc(&theme, connector), "GlowSize"), length(25_400));
    check("THEMEFX", answer(&theme, "1", "GlowSize"), length(12_700));
}

#[test]
fn themefx_the_lists_of_the_pages_own_theme_answer_before_the_first_part_with_the_number() {
    // Two parts carry the effect scheme number 40; the page's theme is 41, whose lists are the second part's.
    let first = one_entry(glow(12_700, &srgb_clr("ff0000", &[])));
    let own = one_entry(glow(38_100, &srgb_clr("0000ff", &[])));
    // The second part is the first's twin but for its theme number and its glow.
    let mut own = own.part();
    std::sync::Arc::make_mut(&mut own).theme_scheme_id.as_mut().expect("a theme number").scheme_enum = 41;
    let shape = themed(on_theme(ShapeBuilder::new(1), "1").cell("ThemeIndex", "41"), &["GlowSize"]);
    let mut d = DocBuilder::new().root(root).page(1, PageBuilder::new().shape(shape)).build();
    d.themes.push(first.part());
    d.themes.push(own);
    check("", evaluate(&d, "GlowSize"), length(38_100));
}

#[test]
fn themeval_every_effect_name_is_answered_from_the_theme() {
    let entry = effect(
        "<a:glow rad=\"12700\"><a:srgbClr val=\"336699\"><a:alpha val=\"75000\"/></a:srgbClr></a:glow><a:reflection blurRad=\"25400\" stA=\"60000\" endPos=\"50000\" dist=\"38100\"/><a:softEdge rad=\"50800\"/>",
        &format!(
            "{}<a:sp3d contourW=\"63500\" prstMaterial=\"metal\"><a:bevelT w=\"76200\" h=\"88900\" prst=\"cross\"/><a:contourClr><a:srgbClr val=\"778899\"/></a:contourClr></a:sp3d>",
            scene3d("sunset", 5_400_000)
        ),
    );
    let theme = ThemeXml {
        effects: vec![entry; 6],
        line_styles: vec![plain_line(), sketched("numPts=\"4\" lnAmp=\"20000\" fillAmp=\"30000\" lnWeight=\"6350\"")],
        ..ThemeXml::default()
    };
    let call = |formula: String| {
        let (mut d, probe) = crate::probe(|s| on_theme(s, "1"), &formula);
        d.themes.push(theme.part());
        let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
        Evaluator::new(&d, &mut ctx).evaluate(&probe)
    };
    let named = |name: &str| call(format!("THEMEVAL(\"{name}\")"));
    for (name, want) in [
        ("GlowSize", length(12_700)),
        ("GlowColorTrans", number(0.25)),
        ("GlowTransparency", number(0.25)),
        ("ReflectionBlur", length(25_400)),
        ("ReflectionDist", length(38_100)),
        ("ReflectionSize", number(0.5)),
        ("ReflectionTrans", number(0.4)),
        ("SoftEdgesSize", length(50_800)),
        ("BevelTopType", number(3.0)),
        ("BevelTopWidth", length(76_200)),
        ("BevelTopHeight", length(88_900)),
        ("BevelContourSize", length(63_500)),
        ("BevelMaterial", number(4.0)),
        ("BevelLighting", number(9.0)),
        ("BevelLightingType", number(9.0)),
        ("BevelLightingAngle", number(90.0)),
        ("SketchEnabled", number(1.0)),
        ("SketchAmount", number(4.0)),
        ("SketchLineChange", number(0.2)),
        ("SketchFillChange", number(0.3)),
        ("SketchLineWeight", length(6_350)),
        // Names match without regard to case.
        ("glowsize", length(12_700)),
    ] {
        check(name, named(name), want);
    }
    check("GlowColor", named("GlowColor"), col("336699"));
    check("BevelContourColor", named("BevelContourColor"), col("778899"));
    // A default stands only where no theme is selected.
    check("THEMEVAL", call("THEMEVAL(\"GlowSize\",99)".to_owned()), length(12_700));
}

#[test]
fn themefx_with_no_theme_selected_the_cells_read_the_root() {
    let theme = one_entry(glow(63_500, &srgb_clr("ff0000", &[])));
    for name in THEMED {
        let d = doc(&theme, |s| themed(s.cell("ColorSchemeIndex", "0").cell("QuickStyleEffectsMatrix", "1"), &[name]));
        check_root("THEMEVAL", evaluate(&d, name), name);
    }
}

#[test]
fn themefx_a_hostile_entry_gives_a_finite_number_or_the_root() {
    let huge = "999999999999999999";
    let theme = one_entry(effect(
        &format!("<a:glow rad=\"{huge}\"><a:srgbClr val=\"336699\"/></a:glow><a:reflection stA=\"{huge}\" endPos=\"{huge}\" blurRad=\"{huge}\"/>"),
        &scene3d("threePt", 999_999_999_999),
    ));
    for name in ["GlowSize", "ReflectionBlur", "ReflectionSize", "ReflectionTrans", "BevelLightingAngle"] {
        let Value::Number(q) = answer(&theme, "1", name) else { panic!("{name}: no number") };
        assert!(q.stored.is_finite(), "{name}");
    }
    check("THEMEFX", answer(&theme, "1", "ReflectionSize"), number(1.0));
    check("THEMEFX", answer(&theme, "1", "ReflectionTrans"), number(0.0));
    let sketch = ThemeXml { line_styles: vec![plain_line(), sketched("numPts=\"-1\" lnAmp=\"x\" fillAmp=\"\"")], ..ThemeXml::default() };
    check("THEMEFX", answer(&sketch, "1", "SketchEnabled"), number(1.0));
    check("THEMEFX", answer(&sketch, "1", "SketchAmount"), number(5.0));
    check_root("THEMEFX", answer(&sketch, "1", "SketchLineChange"), "SketchLineChange");
}
