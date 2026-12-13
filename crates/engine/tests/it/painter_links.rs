//! What the effect commands do with a theme link, and what `shape.formatting` says of it (the sketch's
//!). The window's tests paint with it (`diacraft-ui-egui`, `painter_links.rs`); these are the commands. The theme part is composed here:
//! every entry of its effect list holds a glow.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::Session;
use diacraft_testkit::theme::ThemeXml;
use serde_json::{Value, json};

use crate::connect_walkglue::{cell_tag, page_xml};
use crate::edit::{doc, drop_shape};
use crate::edit_foreign::Dir;
use crate::format::local;
use crate::{blank_session, check_session, run};

const GLOW: &str = "<a:effectStyle><a:effectLst><a:glow rad=\"63500\"><a:srgbClr val=\"336699\"/></a:glow></a:effectLst></a:effectStyle>";

/// A drawing whose page selects a composed theme with a glow in every effect entry, and two rectangles dropped after that, which follow the `Theme` style.
fn made() -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": 1}));
    let part = ThemeXml { effects: vec![GLOW.to_owned(); 6], ..ThemeXml::default() }.part();
    s.edit("test: the composed theme", |d: &mut Document| {
        d.themes.push(part.clone());
        for name in ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"] {
            d.write_cell(
                &SheetRef::Page(1),
                &CellAddr::direct(name),
                CellEdit::Cell(Cell::constant(CellValue::from_text("40"))),
                WriteOrigin::Drawing,
            )
            .map_err(|e| diacraft_engine::EngineError::Internal { cmd: "test".into(), msg: e.to_string() })?;
        }
        Ok(())
    })
    .unwrap();
    let source = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let target = drop_shape(&mut s, "rectangle", 8.0, 4.0);
    (s, source, target)
}

fn look(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

fn formula(s: &Session, id: u32, cell: &str) -> Option<String> {
    local(doc(s), id, cell).map(|c| c.formula.text().unwrap_or_default().to_owned())
}

fn cells(link: &Value) -> Vec<&str> {
    link["cells"].as_array().map(|list| list.iter().filter_map(Value::as_str).collect()).unwrap_or_default()
}

/// Each effect whose cells call the theme is named with them and with the numbers the call reads; a drawing with no theme says nothing.
#[test]
fn shape_formatting_says_which_cells_of_each_effect_follow_the_theme() {
    let (mut s, source, _) = made();
    let seen = look(&mut s, source);
    let links = &seen["effects_theme"];
    assert_eq!(cells(&links["glow"]), ["GlowColor", "GlowColorTrans", "GlowSize"], "{seen}");
    assert_eq!(cells(&links["reflection"]), ["ReflectionBlur", "ReflectionDist", "ReflectionSize", "ReflectionTrans"]);
    assert_eq!(cells(&links["soft_edges"]), ["SoftEdgesSize"]);
    assert_eq!(
        cells(&links["bevel"]),
        [
            "BevelTopType",
            "BevelTopWidth",
            "BevelTopHeight",
            "BevelContourColor",
            "BevelContourSize",
            "BevelMaterialType",
            "BevelLightingType",
            "BevelLightingAngle"
        ]
    );
    assert!(links.get("sketch").is_none(), "DiaCraft's Theme style holds no sketch cell: {links}");
    assert_eq!(links["glow"]["quick"]["QuickStyleEffectsMatrix"], json!(100), "{links}");
    assert_eq!(links["glow"]["quick"]["ThemeIndex"], json!(65534));
    // The theme's entry has no shadow: the cell that says so is the theme's call, so the link is said.
    assert!(seen["shadow"].is_null(), "{seen}");
    assert!(cells(&seen["shadow_theme"]).contains(&"ShdwPattern"), "{seen}");

    let mut plain = blank_session();
    let id = drop_shape(&mut plain, "rectangle", 3.0, 4.0);
    let seen = look(&mut plain, id);
    assert!(seen.get("effects_theme").is_none() && seen.get("shadow_theme").is_none(), "{seen}");
}

/// A link writes nothing where the shape reads the theme already; over a value of its own, where its styles call the theme, it takes that value out, the setting beside it not
/// written, and is one undo step that gives the value back.
#[test]
fn a_link_takes_the_value_of_the_shapes_own_out_where_its_styles_call_the_theme_and_writes_nothing_where_it_asks_the_theme_already() {
    let (mut s, source, target) = made();
    let link = look(&mut s, source)["effects_theme"]["glow"].clone();
    let before = doc(&s).clone();
    let answer = run(&mut s, "shape.glow", json!({"ids": [target], "theme": link}));
    assert_eq!(answer["formatted"], json!(0), "the shape asks the theme in every cell: {answer}");
    assert_eq!(*doc(&s), before);

    run(&mut s, "shape.glow", json!({"ids": [target], "size": 0}));
    assert_eq!(formula(&s, target, "GlowSize").as_deref(), Some(""), "a value of its own, no call");
    let steps = s.history().map_or(0, |h| h.undo_len());
    let answer = run(&mut s, "shape.glow", json!({"ids": [target], "size": 11, "transparency": 50, "theme": link}));
    assert_eq!(answer["formatted"], json!(1), "{answer}");
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1);
    assert!(local(doc(&s), target, "GlowSize").is_none(), "the value it held is out: its styles call the theme, and it reads the call again");
    assert_eq!(formula(&s, target, "GlowColorTrans"), None, "nor the transparency, and the shape asked the theme there already");
    assert_eq!(look(&mut s, target)["glow"]["size"], json!(5.0));
    assert_eq!(run(&mut s, "shape.glow", json!({"ids": [target], "theme": link}))["formatted"], json!(0), "the same call again is no step");
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(local(doc(&s), target, "GlowSize").and_then(|c| c.value.and_then(|v| v.number())), Some(0.0), "one Undo gives the value back");
}

/// The shape painted holds `BevelTopType` 0 of its own, and its styles call the theme in the three cells of the top bevel: after the link it holds none of the three, in the
/// drawing and in the saved file, and one Undo gives the 0 back.
#[test]
fn a_top_bevel_link_over_a_value_of_the_shapes_own_leaves_it_no_cell_of_the_bevel_in_the_drawing_or_the_saved_file() {
    let (mut s, source, target) = made();
    let link = look(&mut s, source)["effects_theme"]["bevel"].clone();
    run(&mut s, "shape.bevel", json!({"ids": [target], "top": "none"}));
    let own = |s: &Session| ["BevelTopType", "BevelTopWidth", "BevelTopHeight"].map(|name| local(doc(s), target, name).is_some());
    assert_eq!(own(&s), [true, false, false], "the shape holds BevelTopType 0 and nothing else of the top bevel");
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("before.vsdx")}));
    let held = |name: &str| cell_tag(&page_xml(&dir.path("before.vsdx")), target, name).is_some();
    assert!(held("BevelTopType"), "the file the shape is saved in holds the 0");

    let steps = s.history().map_or(0, |h| h.undo_len());
    let answer = run(&mut s, "shape.bevel", json!({"ids": [target], "theme": link}));
    assert_eq!(answer["formatted"], json!(1), "{answer}");
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1, "one undo step");
    assert_eq!(own(&s), [false, false, false], "none of the three is the shape's own");
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "file.save_as", json!({"path": dir.path("after.vsdx")}));
    let xml = page_xml(&dir.path("after.vsdx"));
    for name in ["BevelTopType", "BevelTopWidth", "BevelTopHeight"] {
        assert!(cell_tag(&xml, target, name).is_none(), "{name} is not in the saved file: {:?}", cell_tag(&xml, target, name));
    }
    assert_eq!(run(&mut s, "shape.bevel", json!({"ids": [target], "theme": link}))["formatted"], json!(0), "the same call again is no step");

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(
        local(doc(&s), target, "BevelTopType").and_then(|c| c.value.and_then(|v| v.number())),
        Some(0.0),
        "one Undo gives BevelTopType 0 back"
    );
    assert_eq!(own(&s), [true, false, false]);
}

/// Where nothing the shape inherits calls the theme (a drawing with no theme), the cell is written as the call: ours, not read.
#[test]
fn a_link_writes_the_call_where_nothing_the_shape_inherits_calls_it() {
    let mut s = blank_session();
    let target = drop_shape(&mut s, "rectangle", 8.0, 4.0);
    run(&mut s, "shape.glow", json!({"ids": [target], "size": 0}));
    let link = json!({"cells": ["GlowSize"], "quick": {}});
    let answer = run(&mut s, "shape.glow", json!({"ids": [target], "theme": link}));
    assert_eq!(answer["formatted"], json!(1), "{answer}");
    assert_eq!(formula(&s, target, "GlowSize").as_deref(), Some("THEMEVAL()"), "no style calls the theme there: the call is written");
    assert_eq!(check_session(&s), Ok(()));
}

/// A master that calls the theme in the cell counts as well as a style: the shape's value is taken out.
#[test]
fn a_link_takes_the_value_out_where_the_masters_cell_calls_the_theme() {
    let mut s = blank_session();
    let target = drop_shape(&mut s, "rectangle", 8.0, 4.0);
    let master = {
        let d = doc(&s);
        d.shape(&d.find_shape(Owner::Page(1), target).unwrap()).unwrap().master.expect("a dropped shape has a master")
    };
    let inside = doc(&s).master(master).unwrap().shapes.iter().next().unwrap().id;
    s.edit("test: the master calls the theme", |d: &mut Document| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Master(master), inside).unwrap());
        let call = Cell::with_formula("THEMEVAL()", Some(CellValue::from_text("Themed")));
        d.write_cell(&sheet, &CellAddr::direct("GlowSize"), CellEdit::Cell(call), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| diacraft_engine::EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    run(&mut s, "shape.glow", json!({"ids": [target], "size": 0}));
    assert!(local(doc(&s), target, "GlowSize").is_some());
    let link = json!({"cells": ["GlowSize"], "quick": {}});
    assert_eq!(run(&mut s, "shape.glow", json!({"ids": [target], "theme": link}))["formatted"], json!(1));
    assert!(local(doc(&s), target, "GlowSize").is_none(), "the master's call is read again");
    assert_eq!(check_session(&s), Ok(()));
}

/// A cell that is guarded is not taken out: the call is refused in words and nothing changes.
#[test]
fn a_guarded_cell_is_not_taken_out() {
    let (mut s, source, target) = made();
    let link = look(&mut s, source)["effects_theme"]["glow"].clone();
    s.edit("test: a guarded cell", |d: &mut Document| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), target).unwrap());
        let guarded = Cell::with_formula("GUARD(0)", Some(CellValue::from_text("0")));
        d.write_cell(&sheet, &CellAddr::direct("GlowSize"), CellEdit::Cell(guarded), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| diacraft_engine::EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    let before = doc(&s).clone();
    let e = s.execute("shape.glow", &json!({"ids": [target], "theme": link})).expect_err("a guarded cell is not taken out");
    assert!(e.to_string().contains("GUARD"), "{e}");
    assert_eq!(*doc(&s), before);
}

/// Each command takes the cells of its own effect and no other, and a sketch link is for a sketch that is on.
#[test]
fn a_theme_link_naming_another_effects_cell_is_refused_in_words() {
    let (mut s, _, target) = made();
    let before = doc(&s).clone();
    let mut refuse = |command: &str, mut params: Value, words: &str| {
        params["ids"] = json!([target]);
        let e = s.execute(command, &params).expect_err(words);
        let msg = crate::bad_params_msg(&e).to_owned();
        assert!(msg.contains(words), "{command}: {msg}");
    };
    for (command, cell) in [
        ("shape.glow", "ShdwPattern"),
        ("shape.reflection", "GlowSize"),
        ("shape.soft_edges", "ReflectionSize"),
        ("shape.bevel", "BevelBottomType"),
        ("shape.sketch", "SketchEnabled"),
        ("shape.sketch", "SketchSeed"),
    ] {
        refuse(command, json!({"theme": {"cells": [cell]}}), cell);
    }
    refuse("shape.glow", json!({"theme": {"cells": ["GlowSize"], "quick": {"QuickStyleEffectsMatrix": 70000}}}), "QuickStyleEffectsMatrix");
    refuse("shape.bevel", json!({"theme": {"cells": vec!["BevelTopType"; 17]}}), "at most 16");
    refuse("shape.sketch", json!({"on": false, "theme": {"cells": ["SketchAmount"]}}), "on");
    refuse("shape.sketch", json!({"amount": 3, "from_style": ["seed"]}), "from_style");
    refuse("shape.sketch", json!({"amount": 3, "from_style": "amount"}), "from_style");
    assert_eq!(*doc(&s), before, "a refusal changes nothing");
}

/// `from_style`: an amount that comes from a style is not written where the shape reads the same from its own styles, and is written where it holds a value of its own or its
/// styles give another one.
#[test]
fn a_sketch_amount_from_a_style_is_written_only_where_the_shape_reads_another() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "document.sketch", json!({"on": true}));
    let drawn = look(&mut s, id)["sketch"].clone();
    let params = |amount: &Value| json!({"ids": [id], "only": true, "amount": amount, "line": drawn["line"], "from_style": ["amount", "line"]});

    let answer = run(&mut s, "shape.sketch", params(&drawn["amount"]));
    assert_eq!(answer["changed"], json!([]), "the styles give both: {answer}");

    run(&mut s, "shape.sketch", params(&json!(17)));
    assert_eq!(formula(&s, id, "SketchAmount").as_deref(), Some(""), "another amount than the styles' is the shape's own");
    assert_eq!(look(&mut s, id)["sketch"]["amount"], json!(17.0));
    assert_eq!(formula(&s, id, "SketchLineChange"), None);

    // The shape holds an amount of its own now: the style's value is written over it.
    run(&mut s, "shape.sketch", params(&drawn["amount"]));
    assert_eq!(look(&mut s, id)["sketch"]["amount"], drawn["amount"]);
    assert!(formula(&s, id, "SketchAmount").is_some());
    assert_eq!(check_session(&s), Ok(()));
}
