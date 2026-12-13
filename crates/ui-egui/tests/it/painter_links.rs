//! The Format Painter passes an effect the theme gives on as a link with the theme (and its vectors; the
//! sketch's are). The painter is run as a person runs it, and what is checked is the cells the shape painted holds and what
//! `shape.formatting` says before and after the theme changes. The theme parts are composed here.

use diacraft_doc::{Cell, CellAddr, CellEdit, Lookup, Owner, SheetRef, Value as CellValue, WriteOrigin, splitmix64};
use diacraft_testkit::theme::{ThemeXml, effect, srgb_clr};
use diacraft_ui_egui::DiacraftApp;
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, shape_ids};
use crate::support::{Rest, Window, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// A top bevel of type 7 (`convex`), 6 points wide and high.
const BEVEL: &str = "<a:effectStyle><a:effectLst/><a:sp3d><a:bevelT w=\"76200\" h=\"76200\" prst=\"convex\"/></a:sp3d></a:effectStyle>";
/// A glow of 5 points.
const GLOW: &str = "<a:effectStyle><a:effectLst><a:glow rad=\"63500\"><a:srgbClr val=\"336699\"/></a:glow></a:effectLst></a:effectStyle>";

/// An effect entry with an outer shadow.
fn shadow() -> String {
    effect(Some((38_100, 25_400, 2_700_000, srgb_clr("203040", &[("alpha", 60_000)]).as_str())))
}

/// An effect entry with nothing.
fn nothing() -> String {
    effect(None)
}

const SCHEME_CELLS: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// A drawing whose page selects the theme numbered 40 of the two `parts`. The styles hold `sketch` beside their own cells: each cell the root holds as the constant given and the
/// `Theme` style as the theme's call, as the files of the reference application do (DiaCraft's own `Theme` style holds no sketch cell).
fn themed_window(parts: [ThemeXml; 2], sketch: &[(&str, &str)]) -> Window {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.execute("theme.apply", &json!({"theme": "tidepool", "page": 1})).unwrap();
    let parts = parts.map(|part| part.part());
    session
        .edit("test: the composed themes", |d| {
            for part in &parts {
                d.themes.push(part.clone());
            }
            let write = |d: &mut diacraft_doc::Document, sheet: &SheetRef, name: &str, cell: Cell| {
                d.write_cell(sheet, &CellAddr::direct(name), CellEdit::Cell(cell), WriteOrigin::Drawing)
                    .map(|_| ())
                    .map_err(|e| diacraft_engine::EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
            };
            for name in SCHEME_CELLS {
                write(d, &SheetRef::Page(1), name, Cell::constant(CellValue::from_text("40")))?;
            }
            let theme_style = SheetRef::Style(diacraft_engine::theme::theme_style_id(d).expect("the Theme style"));
            for (name, value) in sketch {
                write(d, &SheetRef::Style(0), name, Cell::constant(CellValue::from_text(value)))?;
                write(d, &theme_style, name, Cell::with_formula("THEMEVAL()", Some(CellValue::from_text("Themed"))))?;
            }
            Ok(())
        })
        .unwrap();
    let mut w =
        crate::support::fast_window(DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer()), WIDE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

/// A theme part numbered `scheme` whose six effect entries are `entry`.
fn effects(scheme: u32, entry: &str) -> ThemeXml {
    ThemeXml { scheme, effects: vec![entry.to_owned(); 6], ..ThemeXml::default() }
}

/// A window whose page reads theme 40, whose effect list holds `with` six times, and which holds theme 41 with `then` six times.
fn window_with_effects(with: &str, then: &str) -> Window {
    themed_window([effects(40, with), effects(41, then)], &[])
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn run(w: &mut Window, command: &str, mut params: Value) -> Value {
    if command.starts_with("shape.") || command.starts_with("sheet.") {
        params["page"] = json!(page_id(w));
    }
    let answer = w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    w.rest();
    answer
}

/// What `shape.formatting` says of shape `id` now.
fn look(w: &mut Window, id: u32) -> Value {
    run(w, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

/// What `sheet.cell` says of the cell `name` of shape `id`.
fn cell(w: &mut Window, id: u32, name: &str) -> Value {
    run(w, "sheet.cell", json!({"id": id, "cell": name}))
}

/// The cell `name` the shape `id` holds itself: its formula, or `""` for a constant. `None` where it holds none of its own and inherits it.
fn own(w: &Window, id: u32, name: &str) -> Option<String> {
    let d = w.state().session().document().unwrap();
    let shape = d.shape(&d.find_shape(Owner::Page(page_id(w)), id).unwrap()).unwrap();
    match shape.sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => Some(c.formula.text().unwrap_or_default().to_owned()),
        _ => None,
    }
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Two rectangles dropped side by side.
fn two_rectangles(w: &mut Window) -> (u32, u32) {
    drag_tile_to(w, "Rectangle", 3.0, 6.0);
    drag_tile_to(w, "Rectangle", 7.0, 6.0);
    let ids = shape_ids(w);
    (ids[0], ids[1])
}

/// The Format Painter from `source` onto `target`, as one undo step.
fn paint(w: &mut Window, source: u32, target: u32) {
    w.state_mut().select(&[source]);
    w.rest();
    let before = steps(w);
    run_command(w, "format.painter", json!({"on": true}));
    run_command(w, "format.painter", json!({"to": [target]}));
    w.rest();
    assert_eq!(steps(w), before + 1, "a paint is one undo step");
}

/// The page reads the theme numbered `scheme` in every family.
fn change_theme(w: &mut Window, scheme: &str) {
    for name in SCHEME_CELLS {
        run(w, "sheet.set_cell", json!({"cell": name, "formula": scheme}));
    }
}

const THEMEVAL: &str = "THEMEVAL()";

/// A top bevel the theme gives is painted as the theme's call: the target's own 0 is taken out, so that it reads the call its styles hold, and the bevel goes
/// when the theme gives none.
#[test]
fn a_themed_top_bevel_is_painted_as_a_theme_link() {
    let mut w = window_with_effects(BEVEL, &nothing());
    let (source, target) = two_rectangles(&mut w);
    run(&mut w, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    run(&mut w, "shape.bevel", json!({"ids": [target], "top": "none"}));
    let shown = look(&mut w, source)["bevel"].clone();
    assert_eq!((shown["top_type"].clone(), shown["top_width"].clone()), (json!(7), json!(6.0)), "the theme's bevel: {shown}");
    assert!(look(&mut w, target)["bevel"].is_null(), "the target holds BevelTopType 0 of its own");
    assert_eq!((own(&w, target, "BevelTopWidth"), own(&w, target, "BevelTopHeight")), (None, None));

    paint(&mut w, source, target);
    assert_eq!(own(&w, target, "BevelTopType"), None, "the 0 it held is out: its styles call the theme and it reads the call");
    assert_eq!((own(&w, target, "BevelTopWidth"), own(&w, target, "BevelTopHeight")), (None, None), "its styles call the theme already");
    assert_eq!(cell(&mut w, target, "QuickStyleEffectsMatrix")["value"], cell(&mut w, source, "QuickStyleEffectsMatrix")["value"]);
    assert_eq!(look(&mut w, target)["bevel"], shown, "it draws the source's bevel");

    change_theme(&mut w, "41");
    assert!(look(&mut w, source)["bevel"].is_null(), "the source follows the theme");
    assert!(look(&mut w, target)["bevel"].is_null(), "so does the target: {}", look(&mut w, target));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A themed shadow over a target that holds only `ShdwPattern` 0 takes that one cell out, so that it reads the call, and writes none of the other seven.
#[test]
fn a_themed_shadow_writes_only_the_cell_the_target_holds() {
    let mut w = window_with_effects(&shadow(), &nothing());
    let (source, target) = two_rectangles(&mut w);
    run(&mut w, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    run(&mut w, "shape.shadow", json!({"ids": [target], "on": false}));
    paint(&mut w, source, target);
    assert_eq!(own(&w, target, "ShdwPattern"), None, "the 0 it held is out: its styles call the theme");
    for name in ["ShdwForegnd", "ShdwForegndTrans", "ShapeShdwType", "ShapeShdwOffsetX", "ShapeShdwOffsetY", "ShapeShdwScaleFactor", "ShapeShdwBlur"]
    {
        assert_eq!(own(&w, target, name), None, "{name} is not written");
    }
    assert_eq!(look(&mut w, target)["shadow"], look(&mut w, source)["shadow"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A glow the theme gives goes with the theme on both shapes.
#[test]
fn a_themed_glow_is_painted_as_a_theme_link() {
    let mut w = window_with_effects(GLOW, &nothing());
    let (source, target) = two_rectangles(&mut w);
    run(&mut w, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    run(&mut w, "shape.glow", json!({"ids": [target], "size": 0}));
    assert_eq!(look(&mut w, source)["glow"]["size"], json!(5.0), "the theme's glow");
    paint(&mut w, source, target);
    assert_eq!(own(&w, target, "GlowSize"), None, "the 0 it held is out: its styles call the theme");
    assert_eq!(look(&mut w, target)["glow"], look(&mut w, source)["glow"]);
    change_theme(&mut w, "41");
    assert!(look(&mut w, source)["glow"].is_null() && look(&mut w, target)["glow"].is_null(), "neither draws a glow: {}", look(&mut w, target));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A glow and a bevel set by command are constants, and stay so on the shape painted after the theme changes.
#[test]
fn a_glow_and_a_bevel_set_by_hand_are_painted_as_constants() {
    let mut w = window_with_effects(GLOW, BEVEL);
    let (source, target) = two_rectangles(&mut w);
    run(&mut w, "shape.glow", json!({"ids": [source], "colour": "#ff0000", "size": 8, "transparency": 25}));
    run(
        &mut w,
        "shape.bevel",
        json!({"ids": [source], "top": "round", "top_width": 4, "top_height": 4, "contour_colour": "#00ff00",
        "contour_size": 1, "material": "metal", "lighting": "soft", "lighting_angle": 45}),
    );
    paint(&mut w, source, target);
    let (glow, bevel) = (look(&mut w, source)["glow"].clone(), look(&mut w, source)["bevel"].clone());
    assert_eq!((look(&mut w, target)["glow"].clone(), look(&mut w, target)["bevel"].clone()), (glow.clone(), bevel.clone()));
    change_theme(&mut w, "41");
    assert_eq!((look(&mut w, target)["glow"].clone(), look(&mut w, target)["bevel"].clone()), (glow, bevel), "constants do not follow the theme");
    for name in ["GlowSize", "GlowColor", "BevelTopType", "BevelTopWidth", "BevelMaterialType"] {
        assert!(own(&w, target, name).is_some_and(|f| f != THEMEVAL), "{name}: {:?}", own(&w, target, name));
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The bottom bevel and the 3-D rotation have no theme cell and are painted as constants.
#[test]
fn a_bottom_bevel_and_a_3d_rotation_are_painted_as_constants() {
    let mut w = window_with_effects(BEVEL, &nothing());
    let (source, target) = two_rectangles(&mut w);
    run(&mut w, "shape.bevel", json!({"ids": [source], "bottom": "relaxed_inset", "bottom_width": 4, "bottom_height": 2}));
    run(&mut w, "shape.rotation_3d", json!({"ids": [source], "x": 20, "perspective": 30}));
    paint(&mut w, source, target);
    for name in ["BevelBottomType", "BevelBottomWidth", "BevelBottomHeight", "RotationType", "RotationXAngle", "Perspective"] {
        assert!(own(&w, target, name).is_some_and(|f| f != THEMEVAL), "{name}: {:?}", own(&w, target, name));
    }
    assert_eq!(look(&mut w, target)["rotation_3d"], look(&mut w, source)["rotation_3d"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A source that asks the theme and gets nothing leaves the shape painted asking the theme too, so that both draw what a later theme gives. Nothing is written
/// where the shape painted asks it already.
#[test]
fn a_source_whose_theme_gives_no_effect_leaves_the_target_asking_the_theme() {
    let all = "<a:effectStyle><a:effectLst><a:glow rad=\"63500\"><a:srgbClr val=\"336699\"/></a:glow>\
<a:outerShdw blurRad=\"38100\" dist=\"25400\" dir=\"2700000\" rotWithShape=\"0\"><a:srgbClr val=\"203040\"/></a:outerShdw></a:effectLst>\
<a:sp3d><a:bevelT w=\"76200\" h=\"76200\" prst=\"convex\"/></a:sp3d></a:effectStyle>";
    let mut w = window_with_effects(&nothing(), all);
    let (source, target) = two_rectangles(&mut w);
    assert!(look(&mut w, source)["glow"].is_null() && look(&mut w, source)["shadow"].is_null());
    paint(&mut w, source, target);
    for name in ["ShdwPattern", "GlowSize", "ReflectionSize", "SoftEdgesSize", "BevelTopType"] {
        assert_eq!(own(&w, target, name), None, "{name} is not written: the shape asks the theme already");
    }
    change_theme(&mut w, "41");
    let (shown, painted) = (look(&mut w, source), look(&mut w, target));
    assert!(shown["glow"].is_object() && shown["bevel"].is_object() && shown["shadow"].is_object(), "the new theme's effects: {shown}");
    for key in ["shadow", "glow", "bevel"] {
        assert_eq!(painted[key], shown[key], "{key}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A sketch the drawing's switch gives, painted onto a shape that holds its own switch off: the switch and the seed are the target's own constants (the seed the one made
/// for it, as it holds none, and not the source's) and the four amounts are not, so it goes on following the drawing's amounts and stays sketched when the switch goes off.
#[test]
fn a_sketch_from_the_drawing_writes_the_switch_and_the_seed_and_the_amounts_go_on_following() {
    let mut w = edit_window(WIDE);
    let (source, target) = two_rectangles(&mut w);
    run(&mut w, "document.sketch", json!({"on": true}));
    run(&mut w, "shape.sketch", json!({"ids": [target], "on": false}));
    let drawn = look(&mut w, source);
    assert!(drawn["sketch"].is_object() && drawn.get("sketch_held").is_none(), "the source follows the switch: {drawn}");
    assert!(look(&mut w, target)["sketch"].is_null(), "the target holds its own 0 and stays plain");
    paint(&mut w, source, target);
    assert_eq!(own(&w, target, "SketchEnabled").as_deref(), Some(""), "a constant of its own");
    assert_eq!(own(&w, target, "SketchSeed").as_deref(), Some(""));
    let first = 1.0 + (splitmix64((u64::from(page_id(&w)) << 32) | u64::from(target)) % 65_535) as f64;
    assert_eq!(cell(&mut w, target, "SketchSeed")["value"], json!(first), "the seed made for the target, which held none");
    let (mut painted, mut shown) = (look(&mut w, target)["sketch"].clone(), look(&mut w, source)["sketch"].clone());
    assert_eq!(painted["seed"], json!(first));
    assert_ne!(shown["seed"], json!(first), "the source's is another: {shown}");
    painted["seed"] = Value::Null;
    shown["seed"] = Value::Null;
    assert_eq!(painted, shown, "drawn with the drawing's values");
    for name in ["SketchAmount", "SketchLineChange", "SketchFillChange", "SketchLineWeight"] {
        assert_eq!(own(&w, target, name), None, "{name} is the styles'");
    }
    // Painted again, the target keeps the seed it holds now.
    w.state_mut().select(&[source]);
    w.rest();
    run_command(&mut w, "format.painter", json!({"on": true}));
    run_command(&mut w, "format.painter", json!({"to": [target]}));
    w.rest();
    assert_eq!(cell(&mut w, target, "SketchSeed")["value"], json!(first), "its own, kept");
    run(&mut w, "document.sketch", json!({"on": true, "amount": 12}));
    for id in [source, target] {
        assert_eq!(look(&mut w, id)["sketch"]["amount"], json!(12.0), "shape {id} follows the drawing's amount");
    }
    let off = run(&mut w, "document.sketch", json!({"on": false}));
    assert_eq!(off["kept_own"], json!(1), "the target is counted: {off}");
    assert!(look(&mut w, source)["sketch"].is_null(), "the source follows the switch");
    assert!(look(&mut w, target)["sketch"].is_object(), "the target stays sketched");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A sketch a theme gives, the source's amounts its own calls of the theme: the target's amounts that held a value are taken out, so that they read the theme's call, the
/// others it asks the theme already, its own seed stays (and not the source's), and it stays sketched under a theme with no sketch, its amounts the new theme's.
#[test]
fn a_themed_sketch_is_painted_as_links_with_the_switch_and_the_seed_fixed() {
    // The first theme's line styles sketch from position 2 on, the second's none.
    let plain = "<vt:lineStyle><vt:lineEx rndg=\"0\" start=\"0\" startSize=\"2\" end=\"0\" endSize=\"2\" pattern=\"1\"/></vt:lineStyle>";
    let sketched = "<vt:lineStyle><vt:lineEx rndg=\"0\" start=\"0\" startSize=\"2\" end=\"0\" endSize=\"2\" pattern=\"1\"/>\
<vt:sketch numPts=\"9\" lnAmp=\"10000\" fillAmp=\"30000\" lnWeight=\"12700\"/></vt:lineStyle>";
    let mut lines = vec![sketched.to_owned(); 7];
    lines[0] = plain.to_owned();
    let with = ThemeXml { line_styles: lines, ..effects(40, &nothing()) };
    let without = ThemeXml { line_styles: vec![plain.to_owned(); 7], ..effects(41, &nothing()) };
    // The root's values are those a theme with no sketch answers with.
    let cells =
        [("SketchEnabled", "0"), ("SketchAmount", "5"), ("SketchLineChange", "0.14"), ("SketchFillChange", "0.1"), ("SketchLineWeight", "0.0416667")];
    let mut w = themed_window([with, without], &cells);
    let (source, target) = two_rectangles(&mut w);
    // Constants of its own first, so that the Quick Style puts the theme's call back as the source's own.
    run(&mut w, "shape.sketch", json!({"ids": [source], "amount": 4, "line": 20, "fill": 20, "weight": 1, "seed": 4321}));
    run(&mut w, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    for name in ["SketchAmount", "SketchLineChange", "SketchFillChange", "SketchLineWeight"] {
        assert_eq!(own(&w, source, name).as_deref(), Some(THEMEVAL), "{name}");
    }
    let drawn = look(&mut w, source)["sketch"].clone();
    assert_eq!(drawn["amount"], json!(9.0), "the theme's sketch: {drawn}");
    // The target is sketched on its own with a seed of its own, then off, and holds an amount of its own.
    run(&mut w, "shape.sketch", json!({"ids": [target], "seed": 777}));
    run(&mut w, "shape.sketch", json!({"ids": [target], "on": false}));
    run(&mut w, "shape.sketch", json!({"ids": [target], "amount": 20, "only": true}));
    assert_eq!(own(&w, target, "SketchLineChange").as_deref(), Some(""), "it holds the other amounts as values of its own too");

    paint(&mut w, source, target);
    assert_eq!(own(&w, target, "SketchEnabled").as_deref(), Some(""), "a constant of its own");
    assert_eq!(own(&w, target, "SketchSeed").as_deref(), Some(""));
    assert_eq!(cell(&mut w, target, "SketchSeed")["value"], json!(777.0), "its own seed, not the source's 4321");
    assert_eq!(cell(&mut w, source, "SketchSeed")["value"], json!(4321.0), "the source's is as it was");
    for name in ["SketchAmount", "SketchLineChange", "SketchFillChange", "SketchLineWeight"] {
        assert_eq!(own(&w, target, name), None, "{name}: the value it held is out, and its styles call the theme");
    }
    assert_eq!(cell(&mut w, target, "QuickStyleEffectsMatrix")["value"], cell(&mut w, source, "QuickStyleEffectsMatrix")["value"]);
    let mut painted = look(&mut w, target)["sketch"].clone();
    assert_eq!(painted["seed"], json!(777.0));
    painted["seed"] = drawn["seed"].clone();
    assert_eq!(painted, drawn);

    change_theme(&mut w, "41");
    assert!(look(&mut w, source)["sketch"].is_null(), "the source follows the theme, which draws no sketch");
    let kept = look(&mut w, target)["sketch"].clone();
    assert_eq!(
        (kept["amount"].clone(), kept["line"].clone(), kept["fill"].clone(), kept["weight"].clone()),
        (json!(5.0), json!(14.0), json!(10.0), json!(3.0)),
        "the target stays sketched, its amounts the new theme's: {kept}"
    );
    assert_eq!(w.state().ui_panics(), 0);
}
