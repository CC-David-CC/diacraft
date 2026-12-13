//! `shape.reflection`, `shape.glow`, `shape.soft_edges`, `shape.bevel` and `shape.rotation_3d`, through
//! `Session::execute` as the control channel calls them. Each command writes the cells a file holds,
//! as constants, on the shape named itself, and `shape.formatting` shows an effect only while it is active.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::formatting::{Rgb, Rotation3dFormat, format_rotation_3d, look_of};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape, id_of};
use crate::format::{fv, local, number};
use crate::odg_build::Dir;
use crate::protect::{lock, locked};
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

fn rectangle() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    (s, id)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The number the shape holds itself in `cell`, if it holds the cell.
fn held(s: &Session, id: u32, cell: &str) -> Option<f64> {
    local(doc(s), id, cell).map(|c| number(&c))
}

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

/// What `shape.formatting` says of shape `id`.
fn look(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

/// The words a call is refused in, which must change nothing.
fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let msg = bad_params_msg(&s.execute(command, &params).expect_err("must be refused")).to_owned();
    assert_eq!(snapshot(s), before, "a refusal changes nothing");
    msg
}

fn put(s: &mut Session, id: u32, cell: &str, text: &str) {
    s.edit("test: a cell", |d: &mut Document| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(CellValue::from_text(text)), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

/// The five commands, each with parameters that set one field of it.
fn one_field_each() -> [(&'static str, Value); 5] {
    [
        ("shape.reflection", json!({"size": 50})),
        ("shape.glow", json!({"size": 8})),
        ("shape.soft_edges", json!({"size": 5})),
        ("shape.bevel", json!({"top": "round"})),
        ("shape.rotation_3d", json!({"x": 30})),
    ]
}

fn with_ids(params: &Value, ids: &[u32]) -> Value {
    let mut out = params.clone();
    out["ids"] = json!(ids);
    out
}

// ---- what a field writes --------------------------------------------------------------------------------------------

#[test]
fn a_reflection_writes_shares_for_transparency_and_size_and_inches_for_blur_and_distance() {
    let (mut s, id) = rectangle();
    let r = run(&mut s, "shape.reflection", json!({"ids": [id], "transparency": 40, "size": 28, "blur": 7, "distance": 4}));
    assert_eq!(r, json!({"page": 1, "formatted": 1}));
    assert!(near(held(&s, id, "ReflectionTrans").unwrap(), 0.4));
    assert!(near(held(&s, id, "ReflectionSize").unwrap(), 0.28));
    assert!(near(held(&s, id, "ReflectionBlur").unwrap(), 7.0 / 72.0));
    assert!(near(held(&s, id, "ReflectionDist").unwrap(), 4.0 / 72.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_glow_writes_its_colour_and_inches_for_its_size() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.glow", json!({"ids": [id], "colour": "#3C78D8", "size": 5, "transparency": 60}));
    assert_eq!(fv(&local(doc(&s), id, "GlowColor").unwrap()), (Some("RGB(60,120,216)".to_owned()), "#3c78d8".to_owned()));
    assert!(near(held(&s, id, "GlowSize").unwrap(), 5.0 / 72.0));
    assert!(near(held(&s, id, "GlowColorTrans").unwrap(), 0.6));
}

#[test]
fn soft_edges_write_inches() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.soft_edges", json!({"ids": [id], "size": 5}));
    // The number for 5 points.
    assert!(near(held(&s, id, "SoftEdgesSize").unwrap(), 0.0694444));
}

#[test]
fn a_bevel_writes_each_field_to_its_own_cell_in_its_unit() {
    let (mut s, id) = rectangle();
    let params = json!({
        "ids": [id], "top": "angle", "top_width": 6, "top_height": 3, "bottom": "relaxed_inset", "bottom_width": 4.5, "bottom_height": 1.5,
        "depth_colour": "#808080", "depth_size": 12, "contour_colour": "#FF0000", "contour_size": 2,
        "material": "warm_matte", "lighting": "three_point", "lighting_angle": 45
    });
    run(&mut s, "shape.bevel", params);
    for (cell, want) in [
        ("BevelTopType", 5.0),
        ("BevelTopWidth", 6.0 / 72.0),
        ("BevelTopHeight", 3.0 / 72.0),
        ("BevelBottomType", 2.0),
        ("BevelBottomWidth", 4.5 / 72.0),
        ("BevelBottomHeight", 1.5 / 72.0),
        ("BevelDepthSize", 12.0 / 72.0),
        ("BevelContourSize", 2.0 / 72.0),
        ("BevelMaterialType", 2.0),
        ("BevelLightingType", 1.0),
        // Degrees in the cell, not radians.
        ("BevelLightingAngle", 45.0),
    ] {
        assert!(near(held(&s, id, cell).unwrap(), want), "{cell}: {:?}", held(&s, id, cell));
    }
    assert_eq!(fv(&local(doc(&s), id, "BevelDepthColor").unwrap()), (Some("RGB(128,128,128)".to_owned()), "#808080".to_owned()));
    assert_eq!(fv(&local(doc(&s), id, "BevelContourColor").unwrap()), (Some("RGB(255,0,0)".to_owned()), "#ff0000".to_owned()));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_lighting_angle_written_over_a_cell_that_shows_degrees_drops_the_unit_that_would_read_it_as_radians() {
    let (mut s, id) = rectangle();
    s.edit("test: a cell with a unit", |d: &mut Document| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        let cell = Cell::constant(CellValue::from_text("0.5")).with_unit("DEG");
        d.write_cell(&sheet, &CellAddr::direct("BevelLightingAngle"), CellEdit::Cell(cell), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    run(&mut s, "shape.bevel", json!({"ids": [id], "lighting_angle": 90}));
    let cell = local(doc(&s), id, "BevelLightingAngle").unwrap();
    assert_eq!((number(&cell), cell.unit.as_deref()), (90.0, None));
}

#[test]
fn a_rotation_writes_radians_for_its_angles_and_inches_for_the_distance_from_the_ground() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "x": 30, "y": 10, "z": 90, "keep_text_flat": true, "distance_from_ground": 36}));
    assert!(near(held(&s, id, "RotationXAngle").unwrap(), 30_f64.to_radians()));
    assert!(near(held(&s, id, "RotationYAngle").unwrap(), 10_f64.to_radians()));
    assert!(near(held(&s, id, "RotationZAngle").unwrap(), std::f64::consts::FRAC_PI_2));
    assert_eq!(held(&s, id, "KeepTextFlat"), Some(1.0));
    assert!(near(held(&s, id, "DistanceFromGround").unwrap(), 0.5), "36 pt is 0.5 in");
    // A field of an effect that is off writes its cell and nothing else.
    assert_eq!(held(&s, id, "RotationType"), None);
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "keep_text_flat": false}));
    assert_eq!(held(&s, id, "KeepTextFlat"), Some(0.0));
}

#[test]
fn a_field_of_an_effect_that_is_off_writes_its_own_cell_and_nothing_else() {
    for (command, params, cell, others) in [
        ("shape.glow", json!({"colour": "#FF0000"}), "GlowColor", ["GlowSize", "GlowColorTrans"]),
        ("shape.reflection", json!({"blur": 3}), "ReflectionBlur", ["ReflectionSize", "ReflectionDist"]),
        ("shape.bevel", json!({"top_width": 6}), "BevelTopWidth", ["BevelTopType", "BevelTopHeight"]),
    ] {
        let (mut s, id) = rectangle();
        run(&mut s, command, with_ids(&params, &[id]));
        assert!(local(doc(&s), id, cell).is_some(), "{command}: {cell}");
        for other in others {
            assert!(local(doc(&s), id, other).is_none(), "{command} wrote {other}");
        }
    }
}

/// A value outside the cell's documented range is clamped to it, in the cell's unit.
#[test]
fn a_value_outside_its_cells_documented_range_is_clamped_to_it() {
    let cases: [(&str, &str, Value, &str, f64); 26] = [
        // 200 pt of glow is 150.
        ("shape.glow", "size", json!(200), "GlowSize", 150.0 / 72.0),
        ("shape.glow", "size", json!(-3), "GlowSize", 0.0),
        ("shape.glow", "transparency", json!(120), "GlowColorTrans", 1.0),
        ("shape.reflection", "transparency", json!(101), "ReflectionTrans", 1.0),
        ("shape.reflection", "size", json!(300), "ReflectionSize", 1.0),
        ("shape.reflection", "blur", json!(1000), "ReflectionBlur", 100.0 / 72.0),
        ("shape.reflection", "distance", json!(500), "ReflectionDist", 100.0 / 72.0),
        ("shape.soft_edges", "size", json!(101), "SoftEdgesSize", 100.0 / 72.0),
        ("shape.bevel", "top_width", json!(2000), "BevelTopWidth", 1584.0 / 72.0),
        ("shape.bevel", "top_height", json!(1.0e308), "BevelTopHeight", 1584.0 / 72.0),
        ("shape.bevel", "bottom_width", json!(-1), "BevelBottomWidth", 0.0),
        ("shape.bevel", "bottom_height", json!(1585), "BevelBottomHeight", 1584.0 / 72.0),
        ("shape.bevel", "depth_size", json!(9999), "BevelDepthSize", 1584.0 / 72.0),
        ("shape.bevel", "contour_size", json!(9999), "BevelContourSize", 1584.0 / 72.0),
        ("shape.bevel", "lighting_angle", json!(720), "BevelLightingAngle", 359.9),
        ("shape.rotation_3d", "x", json!(400), "RotationXAngle", 359.9_f64.to_radians()),
        ("shape.rotation_3d", "y", json!(-30), "RotationYAngle", 0.0),
        ("shape.rotation_3d", "z", json!(360), "RotationZAngle", 359.9_f64.to_radians()),
        ("shape.rotation_3d", "perspective", json!(150), "Perspective", 120_f64.to_radians()),
        ("shape.rotation_3d", "perspective", json!(-5), "Perspective", 0.0),
        ("shape.rotation_3d", "distance_from_ground", json!(5000), "DistanceFromGround", 4000.0 / 72.0),
        ("shape.rotation_3d", "distance_from_ground", json!(-5000), "DistanceFromGround", -4000.0 / 72.0),
        // The shadow's documented ranges, which the same row names: size 0 to 200 percent and blur 0 to 100 points.
        ("shape.shadow", "size", json!(300), "ShapeShdwScaleFactor", 2.0),
        ("shape.shadow", "size", json!(-5), "ShapeShdwScaleFactor", 0.0),
        ("shape.shadow", "blur", json!(1001), "ShapeShdwBlur", 100.0 / 72.0),
        ("shape.shadow", "blur", json!(-1), "ShapeShdwBlur", 0.0),
    ];
    for (command, key, value, cell, want) in cases {
        let (mut s, id) = rectangle();
        let mut params = json!({"ids": [id]});
        params[key] = value.clone();
        run(&mut s, command, params);
        let got = held(&s, id, cell).unwrap_or_else(|| panic!("{command} {key} {value}: {cell} was not written"));
        assert!(near(got, want), "{command} {key} {value}: {cell} {got}, want {want}");
    }
}

#[test]
fn a_field_that_is_not_what_it_takes_is_refused_in_words() {
    let (mut s, id) = rectangle();
    for (command, params, words) in [
        ("shape.glow", json!({"size": "big"}), "`size` must be a number"),
        ("shape.glow", json!({"colour": "red"}), "`colour` must be a colour"),
        ("shape.reflection", json!({"blur": true}), "`blur` must be a number"),
        ("shape.soft_edges", json!({"size": [5]}), "`size` must be a number"),
        ("shape.bevel", json!({"depth_colour": 5}), "depth_colour"),
        ("shape.bevel", json!({"top": 4}), "top"),
        ("shape.bevel", json!({"material": "gold"}), "`material` must be"),
        ("shape.bevel", json!({"lighting": "disco"}), "`lighting` must be"),
        ("shape.bevel", json!({"reset": "yes"}), "`reset` must be true or false"),
        ("shape.rotation_3d", json!({"keep_text_flat": 1}), "`keep_text_flat` must be true or false"),
        ("shape.rotation_3d", json!({"x": "30"}), "`x` must be a number"),
        ("shape.rotation_3d", json!({"reset": 1}), "`reset` must be true or false"),
    ] {
        let msg = refused(&mut s, command, with_ids(&params, &[id]));
        assert!(msg.contains(words), "{command} {params}: {msg}");
    }
}

#[test]
fn a_call_with_nothing_to_set_is_refused_and_a_call_that_changes_nothing_is_no_undo_step() {
    let (mut s, id) = rectangle();
    for command in ["shape.reflection", "shape.glow", "shape.soft_edges", "shape.bevel", "shape.rotation_3d"] {
        let msg = refused(&mut s, command, json!({"ids": [id]}));
        assert!(msg.contains("nothing to set"), "{command}: {msg}");
    }
    // `reset: false` resets nothing, so there is still nothing to set.
    for command in ["shape.bevel", "shape.rotation_3d"] {
        let msg = refused(&mut s, command, json!({"ids": [id], "reset": false}));
        assert!(msg.contains("nothing to set"), "{command}: {msg}");
    }
    for (command, params) in one_field_each() {
        let params = with_ids(&params, &[id]);
        run(&mut s, command, params.clone());
        let steps = undo_steps(&s);
        assert_eq!(run(&mut s, command, params)["formatted"], 0, "{command}");
        assert_eq!(undo_steps(&s), steps, "{command}: the same again is no step");
    }
}

#[test]
fn a_call_is_one_undo_step_that_takes_every_cell_back() {
    for (command, params, label) in [
        ("shape.reflection", json!({"size": 50, "blur": 2}), "Reflection"),
        ("shape.glow", json!({"size": 8, "colour": "#ff0000"}), "Glow"),
        ("shape.soft_edges", json!({"size": 5}), "Soft Edges"),
        ("shape.bevel", json!({"reset": true}), "Bevel"),
        ("shape.rotation_3d", json!({"reset": true}), "3-D Rotation"),
    ] {
        let (mut s, id) = rectangle();
        let before = snapshot(&s);
        run(&mut s, command, with_ids(&params, &[id]));
        assert_eq!(undo_steps(&s), before.undo_steps + 1, "{command}");
        assert_eq!(s.history().unwrap().next_undo_label(), Some(label), "{command}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{command}: undone");
    }
}

#[test]
fn a_guarded_cell_refuses_the_whole_call() {
    let (mut s, id) = rectangle();
    let other = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "GlowSize", "formula": "GUARD(2 pt)"}));
    let before = snapshot(&s);
    let refusal = s.execute("shape.glow", &json!({"ids": [other, id], "size": 8})).expect_err("a GUARD cell is not written");
    assert!(refusal.to_string().contains("GUARD"), "{refusal}");
    assert_eq!(snapshot(&s), before, "neither shape is changed");
}

// ---- Perspective and RotationType ----------------------------------------------------------------------------

#[test]
fn a_perspective_on_a_parallel_shape_makes_it_a_perspective_one() {
    let (mut s, id) = rectangle();
    put(&mut s, id, "RotationType", "1");
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "perspective": 30}));
    assert_eq!(held(&s, id, "RotationType"), Some(2.0));
    // 30 degrees, which the vector writes 0.5235988 radians.
    assert!(near(held(&s, id, "Perspective").unwrap(), std::f64::consts::FRAC_PI_6), "{:?}", held(&s, id, "Perspective"));
    // A parallel view again writes Perspective 0 (no tile ships yet, so the tile's own write is given here).
    s.edit("test: a parallel tile", |d: &mut Document| {
        let tile = Rotation3dFormat { rotation_type: Some(1), ..Rotation3dFormat::default() };
        format_rotation_3d(d, 1, &[id], &tile).map(|_| ()).map_err(|e| e.into_engine("test"))
    })
    .unwrap();
    assert_eq!(held(&s, id, "RotationType"), Some(1.0));
    assert_eq!(held(&s, id, "Perspective"), Some(0.0));
}

#[test]
fn a_perspective_switches_a_type_of_none_parallel_or_oblique_and_a_perspective_of_none_switches_nothing() {
    for (before, perspective, want) in [(None, 20, Some(2.0)), (Some("0"), 20, Some(2.0)), (Some("3"), 20, Some(2.0)), (Some("2"), 20, Some(2.0))] {
        let (mut s, id) = rectangle();
        if let Some(before) = before {
            put(&mut s, id, "RotationType", before);
        }
        run(&mut s, "shape.rotation_3d", json!({"ids": [id], "perspective": perspective}));
        assert_eq!(held(&s, id, "RotationType"), want, "from {before:?}");
    }
    for before in [None, Some("1"), Some("5")] {
        let (mut s, id) = rectangle();
        if let Some(before) = before {
            put(&mut s, id, "RotationType", before);
        }
        run(&mut s, "shape.rotation_3d", json!({"ids": [id], "perspective": 0}));
        assert_eq!(held(&s, id, "RotationType"), before.map(|b| b.parse().unwrap()), "a perspective of 0 changes no type");
        assert_eq!(held(&s, id, "Perspective"), Some(0.0));
    }
}

#[test]
fn a_tile_writing_a_type_that_is_not_two_writes_perspective_none_even_over_a_value() {
    for kind in [0_u8, 1, 3, 4, 5, 6] {
        let (mut s, id) = rectangle();
        run(&mut s, "shape.rotation_3d", json!({"ids": [id], "perspective": 40}));
        s.edit("test: a tile", |d: &mut Document| {
            let tile = Rotation3dFormat { rotation_type: Some(kind), ..Rotation3dFormat::default() };
            format_rotation_3d(d, 1, &[id], &tile).map(|_| ()).map_err(|e| e.into_engine("test"))
        })
        .unwrap();
        assert_eq!((held(&s, id, "RotationType"), held(&s, id, "Perspective")), (Some(f64::from(kind)), Some(0.0)), "type {kind}");
    }
}

// ---- the bevel's names --------------------------------------------------------------------------------

#[test]
fn the_panes_bevel_names_are_the_table_numbers_for_the_top_and_the_bottom() {
    let names = [
        ("round", 1.0),
        ("relaxed_inset", 2.0),
        ("cross", 3.0),
        ("slant", 4.0),
        ("angle", 5.0),
        ("soft_round", 6.0),
        ("convex", 7.0),
        ("divot", 9.0),
        ("riblet", 10.0),
        ("hard_edge", 11.0),
        ("none", 0.0),
    ];
    for (name, want) in names {
        let (mut s, id) = rectangle();
        run(&mut s, "shape.bevel", json!({"ids": [id], "top": name, "bottom": name}));
        assert_eq!((held(&s, id, "BevelTopType"), held(&s, id, "BevelBottomType")), (Some(want), Some(want)), "{name}");
    }
}

#[test]
fn cutout_and_round_convex_are_refused_until_their_numbers_are_known() {
    let (mut s, id) = rectangle();
    for name in ["cutout", "round_convex", "Cutout", "art_deco", "circle", "8", "12"] {
        for key in ["top", "bottom"] {
            let msg = refused(&mut s, "shape.bevel", json!({"ids": [id], key: name}));
            assert!(msg.contains(&format!("`{key}` must be")) && msg.contains("round"), "{name}: {msg}");
        }
    }
}

#[test]
fn every_material_and_light_name_is_its_table_number() {
    let materials =
        ["matte", "warm_matte", "plastic", "metal", "dark_edge", "soft_edge", "flat", "wireframe", "powder", "translucent_powder", "clear"];
    let lights = [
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
    for (key, cell, names) in [("material", "BevelMaterialType", &materials[..]), ("lighting", "BevelLightingType", &lights[..])] {
        for (n, name) in names.iter().enumerate() {
            let (mut s, id) = rectangle();
            run(&mut s, "shape.bevel", json!({"ids": [id], key: name}));
            assert_eq!(held(&s, id, cell), Some(n as f64 + 1.0), "{key} {name}");
        }
    }
}

// ---- presets: only `none` until the tables are filled ----------------------------------------------------------------

#[test]
fn a_preset_that_waits_for_its_values_is_refused_and_writes_nothing() {
    let (mut s, id) = rectangle();
    for (command, word) in [
        ("shape.reflection", "tight_touching"),
        ("shape.glow", "glow_8_accent_3"),
        ("shape.soft_edges", "soft_2_5"),
        ("shape.rotation_3d", "parallel_isometric_left_down"),
        ("shape.rotation_3d", "oblique_top_left"),
        ("shape.glow", "everywhere"),
    ] {
        let msg = refused(&mut s, command, json!({"ids": [id], "preset": word}));
        assert!(msg.contains("`preset` must be none") && msg.contains(word), "{command}: {msg}");
    }
}

// ---- "No ..." and Reset -----------------------------------------------------------------------------------------------

#[test]
fn no_glow_writes_the_size_alone_and_keeps_the_colour_in_one_undo_step() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.glow", json!({"ids": [id], "size": 8, "colour": "#ff0000"}));
    let steps = undo_steps(&s);
    assert_eq!(run(&mut s, "shape.glow", json!({"ids": [id], "preset": "none"}))["formatted"], 1);
    assert_eq!(held(&s, id, "GlowSize"), Some(0.0));
    assert_eq!(fv(&local(doc(&s), id, "GlowColor").unwrap()), (Some("RGB(255,0,0)".to_owned()), "#ff0000".to_owned()));
    assert_eq!(undo_steps(&s), steps + 1);
    assert!(look(&mut s, id)["glow"].is_null());
    // A size again brings the glow back in its colour.
    run(&mut s, "shape.glow", json!({"ids": [id], "size": 8}));
    assert!(near(held(&s, id, "GlowSize").unwrap(), 8.0 / 72.0));
    assert_eq!(look(&mut s, id)["glow"]["colour"], json!("#ff0000"));
}

#[test]
fn no_reflection_no_soft_edges_and_no_bevel_write_their_own_cells_locally() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.reflection", json!({"ids": [id], "size": 50, "blur": 3, "distance": 4, "transparency": 20}));
    run(&mut s, "shape.soft_edges", json!({"ids": [id], "size": 5}));
    run(&mut s, "shape.bevel", json!({"ids": [id], "top": "round", "bottom": "cross", "top_width": 6, "depth_size": 12}));
    run(&mut s, "shape.reflection", json!({"ids": [id], "preset": "none"}));
    run(&mut s, "shape.soft_edges", json!({"ids": [id], "preset": "none"}));
    run(&mut s, "shape.bevel", json!({"ids": [id], "top": "none", "bottom": "none"}));
    assert_eq!(held(&s, id, "ReflectionSize"), Some(0.0));
    assert!(near(held(&s, id, "ReflectionBlur").unwrap(), 3.0 / 72.0), "the other cells of the kind stay");
    assert!(near(held(&s, id, "ReflectionDist").unwrap(), 4.0 / 72.0));
    assert!(near(held(&s, id, "ReflectionTrans").unwrap(), 0.2));
    assert_eq!(held(&s, id, "SoftEdgesSize"), Some(0.0));
    assert_eq!((held(&s, id, "BevelTopType"), held(&s, id, "BevelBottomType")), (Some(0.0), Some(0.0)));
    assert!(near(held(&s, id, "BevelTopWidth").unwrap(), 6.0 / 72.0), "the bevel's sizes stay");
    assert!(near(held(&s, id, "BevelDepthSize").unwrap(), 12.0 / 72.0));
}

/// A "No ..." writes the constant on a shape that holds none, so a theme effect of that kind no longer shows (the first half).
#[test]
fn a_no_item_writes_the_constant_on_a_shape_that_holds_nothing() {
    for (command, params, cell) in [
        ("shape.reflection", json!({"preset": "none"}), "ReflectionSize"),
        ("shape.glow", json!({"preset": "none"}), "GlowSize"),
        ("shape.soft_edges", json!({"preset": "none"}), "SoftEdgesSize"),
        ("shape.bevel", json!({"top": "none"}), "BevelTopType"),
        ("shape.rotation_3d", json!({"preset": "none"}), "RotationType"),
        ("shape.shadow", json!({"preset": "none"}), "ShdwPattern"),
        ("shape.shadow", json!({"on": false}), "ShdwPattern"),
    ] {
        let (mut s, id) = rectangle();
        assert!(local(doc(&s), id, cell).is_none(), "{cell}: nothing yet");
        let steps = undo_steps(&s);
        assert_eq!(run(&mut s, command, with_ids(&params, &[id]))["formatted"], 1, "{command} {params}");
        assert_eq!(held(&s, id, cell), Some(0.0), "{command} {params}");
        assert_eq!(undo_steps(&s), steps + 1);
        assert_eq!(run(&mut s, command, with_ids(&params, &[id]))["formatted"], 0, "{command}: and then nothing to change");
        assert_eq!(undo_steps(&s), steps + 1);
    }
}

#[test]
fn no_rotation_writes_the_type_the_three_angles_and_the_perspective() {
    let (mut s, id) = rectangle();
    run(
        &mut s,
        "shape.rotation_3d",
        json!({"ids": [id], "perspective": 30, "x": 20, "y": 10, "z": 5, "keep_text_flat": true, "distance_from_ground": 12}),
    );
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "preset": "none"}));
    for cell in ["RotationType", "RotationXAngle", "RotationYAngle", "RotationZAngle", "Perspective"] {
        assert_eq!(held(&s, id, cell), Some(0.0), "{cell}");
    }
    assert_eq!(held(&s, id, "KeepTextFlat"), Some(1.0), "the other cells of the kind stay");
    assert!(near(held(&s, id, "DistanceFromGround").unwrap(), 12.0 / 72.0));
}

#[test]
fn the_rotation_reset_writes_the_seven_cells_to_none() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "perspective": 30, "x": 20, "keep_text_flat": true, "distance_from_ground": 12}));
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "reset": true}));
    for cell in ["RotationType", "RotationXAngle", "RotationYAngle", "RotationZAngle", "Perspective", "KeepTextFlat", "DistanceFromGround"] {
        assert_eq!(held(&s, id, cell), Some(0.0), "{cell}");
    }
}

#[test]
fn the_bevel_reset_writes_its_thirteen_cells_to_none_with_the_two_colours_of_the_pane() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.bevel", json!({"ids": [id], "top": "round", "depth_colour": "#123456", "contour_colour": "#654321", "lighting_angle": 30}));
    run(&mut s, "shape.bevel", json!({"ids": [id], "reset": true}));
    for cell in [
        "BevelTopType",
        "BevelTopWidth",
        "BevelTopHeight",
        "BevelBottomType",
        "BevelBottomWidth",
        "BevelBottomHeight",
        "BevelDepthSize",
        "BevelContourSize",
        "BevelMaterialType",
        "BevelLightingType",
        "BevelLightingAngle",
    ] {
        assert_eq!(held(&s, id, cell), Some(0.0), "{cell}");
    }
    assert_eq!(fv(&local(doc(&s), id, "BevelDepthColor").unwrap()), (Some("RGB(255,255,255)".to_owned()), "#ffffff".to_owned()));
    assert_eq!(fv(&local(doc(&s), id, "BevelContourColor").unwrap()), (Some("RGB(0,0,0)".to_owned()), "#000000".to_owned()));
}

#[test]
fn a_field_given_with_a_no_item_or_a_reset_replaces_what_that_wrote() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.bevel", json!({"ids": [id], "reset": true, "top": "slant", "depth_size": 8}));
    assert_eq!(held(&s, id, "BevelTopType"), Some(4.0));
    assert!(near(held(&s, id, "BevelDepthSize").unwrap(), 8.0 / 72.0));
    assert_eq!(held(&s, id, "BevelBottomType"), Some(0.0));
    run(&mut s, "shape.glow", json!({"ids": [id], "preset": "none", "size": 4}));
    assert!(near(held(&s, id, "GlowSize").unwrap(), 4.0 / 72.0));
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "reset": true, "perspective": 20}));
    assert_eq!(held(&s, id, "RotationType"), Some(2.0));
    assert!(near(held(&s, id, "Perspective").unwrap(), 20_f64.to_radians()));
}

// ---- locks -----------------------------------------------------------------------------------------

/// Two shapes, one on a locked layer, and a glow preset: the call is refused in words and both shapes are unchanged.
#[test]
fn a_shape_on_a_locked_layer_refuses_the_whole_call() {
    let (mut s, a) = rectangle();
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [b], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    for (command, params) in [
        ("shape.glow", json!({"preset": "glow_5_accent_1"})),
        ("shape.reflection", json!({"size": 50})),
        ("shape.soft_edges", json!({"size": 5})),
        ("shape.bevel", json!({"top": "round"})),
        ("shape.rotation_3d", json!({"x": 30})),
    ] {
        let msg = refused(&mut s, command, with_ids(&params, &[a, b]));
        assert!(msg.contains("\"Frozen\"") && msg.contains("locked") && msg.contains(&format!("shape {b} ")), "{command}: {msg}");
    }
}

#[test]
fn a_shape_locked_against_formatting_is_passed_over_and_listed_and_a_call_of_only_such_shapes_is_refused() {
    for (command, params) in one_field_each() {
        let (mut s, a) = rectangle();
        let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
        lock(&mut s, a, "LockFormat", "1");
        // A failure in the words of the lock, and nothing changed (the lock's refusal is not a bad parameter).
        let words = crate::protect::refused(&mut s, command, with_ids(&params, &[a]));
        assert!(words.contains("is locked against formatting, so it was not formatted"), "{command}: {words}");
        let before = doc(&s).clone();
        let answer = run(&mut s, command, with_ids(&params, &[a, b]));
        assert_eq!((locked(&answer), answer["formatted"].as_u64()), (vec![u64::from(a)], Some(1)), "{command}: {answer}");
        assert_eq!(
            doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), a).unwrap()),
            before.shape(&before.find_shape(Owner::Page(1), a).unwrap()),
            "{command}"
        );
    }
}

// ---- groups ------------------------------------------------------------------------------------------------------------

#[test]
fn a_field_on_a_group_writes_the_groups_own_sheet_and_not_its_members() {
    for (command, params, cell) in [
        ("shape.reflection", json!({"size": 50}), "ReflectionSize"),
        ("shape.glow", json!({"size": 8}), "GlowSize"),
        ("shape.soft_edges", json!({"size": 5}), "SoftEdgesSize"),
        ("shape.bevel", json!({"top": "round"}), "BevelTopType"),
        ("shape.rotation_3d", json!({"x": 30}), "RotationXAngle"),
    ] {
        let (mut s, a) = rectangle();
        let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
        let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
        assert_eq!(run(&mut s, command, with_ids(&params, &[g]))["formatted"], 1, "{command}");
        assert!(held(&s, g, cell).is_some(), "{command}: the group's own sheet");
        for member in [a, b] {
            assert_eq!(held(&s, member, cell), None, "{command}: member {member}");
        }
    }
}

/// The shadow is formatted through a group's members, unlike the other five, until the reference is measured (owner ruling (a)): Shadow and No Shadow on a group go to
/// the members, and `shape.formatting` answers the group with its first member's shadow.
#[test]
fn a_shadow_on_a_group_goes_to_its_members_and_not_to_the_groups_sheet() {
    let (mut s, a) = rectangle();
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    assert_eq!(run(&mut s, "shape.shadow", json!({"ids": [g], "preset": "none"}))["formatted"], 2, "No Shadow writes on every member");
    for member in [a, b] {
        assert_eq!(held(&s, member, "ShdwPattern"), Some(0.0), "member {member}");
    }
    assert_eq!(run(&mut s, "shape.shadow", json!({"ids": [g], "preset": "bottom_right"}))["formatted"], 2);
    for member in [a, b] {
        assert_eq!(held(&s, member, "ShdwPattern"), Some(1.0), "member {member}");
    }
    assert_eq!(held(&s, g, "ShdwPattern"), None, "the group's own sheet is left alone");
    assert!(look(&mut s, g)["shadow"].is_object());
}

/// A command that changes no member's cell runs for a group with a member on a locked layer. None of the five changes one.
#[test]
fn an_effect_on_a_group_with_a_member_on_a_locked_layer_runs_since_no_member_is_edited() {
    let (mut s, a) = rectangle();
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [b], "layers": ["Frozen"]}));
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    for (command, params) in one_field_each() {
        assert_eq!(run(&mut s, command, with_ids(&params, &[g]))["formatted"], 1, "{command}");
    }
}

// ---- files ----------------------------------------------------------------------------------------------------------------------

/// What `shape.formatting` says of the five effects of the first shape of the first page.
fn five_effects(s: &mut Session) -> Vec<Value> {
    let id = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap().id;
    let shape = look(s, id);
    ["reflection", "glow", "soft_edges", "bevel", "rotation_3d"].iter().map(|key| shape[*key].clone()).collect()
}

/// What the five commands write comes back after a save and an open in each of the three formats, from a new drawing.
#[test]
fn the_five_effects_come_back_after_a_save_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut s, id) = rectangle();
        run(&mut s, "shape.reflection", json!({"ids": [id], "size": 50, "transparency": 40, "blur": 3, "distance": 2}));
        run(&mut s, "shape.glow", json!({"ids": [id], "size": 8, "colour": "#3C78D8", "transparency": 25}));
        run(&mut s, "shape.soft_edges", json!({"ids": [id], "size": 5}));
        let bevel =
            json!({"ids": [id], "top": "round", "top_width": 6, "top_height": 4, "material": "plastic", "lighting": "soft", "lighting_angle": 30});
        run(&mut s, "shape.bevel", bevel);
        run(&mut s, "shape.rotation_3d", json!({"ids": [id], "x": 30, "perspective": 45}));
        let want = five_effects(&mut s);
        assert!(want.iter().all(Value::is_object), "{want:?}");
        let dir = Dir::new();
        let path = dir.path(&format!("effects.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        assert_eq!(five_effects(&mut back), want, "{ext}");
    }
}

// ---- groups, again --------------------------------------------------------------------------------------------------------------

/// `shape.formatting` answers for a group's fill and line with its first member, but an effect of a group is the group's own, so it is what the
/// group's own sheet says.
#[test]
fn formatting_shows_a_groups_own_effects_and_not_a_members() {
    let (mut s, a) = rectangle();
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "shape.glow", json!({"ids": [a], "size": 3}));
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    assert!(look(&mut s, g)["glow"].is_null(), "the first member's glow is not the group's");
    run(&mut s, "shape.glow", json!({"ids": [g], "size": 8}));
    assert_eq!(look(&mut s, g)["glow"]["size"], json!(8.0));
}

#[test]
fn a_shape_that_is_not_on_the_page_is_refused() {
    let (mut s, id) = rectangle();
    for (command, params) in one_field_each() {
        let msg = refused(&mut s, command, with_ids(&params, &[id, 999]));
        assert!(msg.contains("999"), "{command}: {msg}");
    }
}

// ---- what `shape.formatting` shows -------------------------------------------------------------------------

#[test]
fn formatting_shows_each_effect_only_while_it_is_active() {
    let (mut s, id) = rectangle();
    let keys = ["reflection", "glow", "soft_edges", "bevel", "rotation_3d"];
    let before = look(&mut s, id);
    for key in keys {
        assert!(before.as_object().unwrap().contains_key(key), "{key} is a key of the look");
        assert!(before[key].is_null(), "{key}: nothing yet");
    }
    // A field alone on an effect that is off shows nothing.
    run(&mut s, "shape.glow", json!({"ids": [id], "colour": "#ff0000"}));
    run(&mut s, "shape.bevel", json!({"ids": [id], "top_width": 6}));
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "x": 30}));
    let off = look(&mut s, id);
    assert!(off["glow"].is_null() && off["bevel"].is_null() && off["rotation_3d"].is_null(), "{off}");

    run(&mut s, "shape.reflection", json!({"ids": [id], "size": 50, "transparency": 20, "blur": 3, "distance": 4}));
    run(&mut s, "shape.glow", json!({"ids": [id], "size": 8, "transparency": 40}));
    run(&mut s, "shape.soft_edges", json!({"ids": [id], "size": 2.5}));
    run(&mut s, "shape.bevel", json!({"ids": [id], "top": "slant", "material": "metal", "lighting": "harsh", "depth_size": 12}));
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "perspective": 30}));
    let on = look(&mut s, id);
    assert_eq!(on["reflection"], json!({"transparency": 20.0, "size": 50.0, "blur": 3.0, "distance": 4.0}));
    assert_eq!(on["glow"], json!({"colour": "#ff0000", "size": 8.0, "transparency": 40.0}));
    assert_eq!(on["soft_edges"], json!({"size": 2.5}));
    assert_eq!(
        on["bevel"],
        json!({
            "top": "slant", "top_type": 4, "top_width": 6.0, "top_height": 0.0,
            "bottom": "none", "bottom_type": 0, "bottom_width": 0.0, "bottom_height": 0.0,
            "depth_colour": "#ffffff", "depth_size": 12.0, "contour_colour": "#000000", "contour_size": 0.0,
            "material": "metal", "lighting": "harsh", "lighting_angle": 0.0
        })
    );
    assert_eq!(
        on["rotation_3d"],
        json!({"type": 2, "x": 30.0, "y": 0.0, "z": 0.0, "perspective": 30.0, "keep_text_flat": false, "distance_from_ground": 0.0})
    );
}

#[test]
fn a_bevel_number_with_no_name_is_shown_as_its_number() {
    let (mut s, id) = rectangle();
    put(&mut s, id, "BevelTopType", "8");
    put(&mut s, id, "BevelMaterialType", "99");
    let bevel = look(&mut s, id)["bevel"].clone();
    assert_eq!((bevel["top"].clone(), bevel["top_type"].clone()), (Value::Null, json!(8)));
    assert_eq!(bevel["material"], Value::Null);
}

/// What is not painted is not shown. A shape with no fill and no line shows no glow, soft edges or bevel; one with words still shows its reflection and its turn
/// (a reflection copies the text).
#[test]
fn a_shape_that_paints_nothing_shows_only_what_its_words_take_part_in() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.glow", json!({"ids": [id], "size": 8}));
    run(&mut s, "shape.soft_edges", json!({"ids": [id], "size": 5}));
    run(&mut s, "shape.reflection", json!({"ids": [id], "size": 50}));
    run(&mut s, "shape.bevel", json!({"ids": [id], "top": "round"}));
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "perspective": 30}));
    put(&mut s, id, "FillPattern", "0");
    put(&mut s, id, "LinePattern", "0");
    let bare = look(&mut s, id);
    for key in ["glow", "soft_edges", "bevel", "reflection", "rotation_3d"] {
        assert!(bare[key].is_null(), "{key}: {bare}");
    }
    run(&mut s, "shape.set_text", json!({"id": id, "text": "words"}));
    let worded = look(&mut s, id);
    assert!(worded["reflection"].is_object() && worded["rotation_3d"].is_object(), "{worded}");
    assert!(worded["glow"].is_null() && worded["soft_edges"].is_null() && worded["bevel"].is_null(), "{worded}");
}

// ---- what the Format Shape pane reads ---------------------------------------------------------------------------------

/// The 3-D fields read what the cells hold whether or not the effect shows, as the other effects' do: the pane shows a field of an effect that is off.
#[test]
fn the_bevel_and_rotation_fields_read_the_cells_of_an_effect_that_is_off() {
    let (mut s, id) = rectangle();
    let untouched = look_of(doc(&s), 1, &[id]).unwrap()[0].fx.effects.fields;
    assert_eq!((untouched.bevel.top_type, untouched.bevel.top_width, untouched.bevel.material), (0, 0.0, 0));
    assert_eq!((untouched.bevel.depth_colour, untouched.bevel.contour_colour), (Rgb(255, 255, 255), Rgb(0, 0, 0)), "depth white, contour black");
    assert_eq!((untouched.rotation_3d.rotation_type, untouched.rotation_3d.x, untouched.rotation_3d.keep_text_flat), (0, 0.0, false));

    run(
        &mut s,
        "shape.bevel",
        json!({"ids": [id], "top_width": 6, "bottom_height": 3, "depth_colour": "#102030", "depth_size": 12, "contour_size": 2,
               "material": "plastic", "lighting": "sunrise", "lighting_angle": 45}),
    );
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "x": 30, "y": 20, "z": 10, "keep_text_flat": true, "distance_from_ground": -4}));
    let shown = look(&mut s, id);
    assert!(shown["bevel"].is_null() && shown["rotation_3d"].is_null(), "no type, so neither effect shows: {shown}");

    let fields = look_of(doc(&s), 1, &[id]).unwrap()[0].fx.effects.fields;
    let b = fields.bevel;
    assert_eq!((b.top_type, b.top_width, b.bottom_height), (0, 6.0, 3.0));
    assert_eq!((b.depth_colour, b.depth_size, b.contour_size), (Rgb(16, 32, 48), 12.0, 2.0));
    assert_eq!((b.material, b.lighting, b.lighting_angle), (3, 8, 45.0));
    let t = fields.rotation_3d;
    assert_eq!((t.x, t.y, t.z), (30.0, 20.0, 10.0));
    assert_eq!((t.rotation_type, t.keep_text_flat, t.distance_from_ground, t.perspective), (0, true, -4.0, 0.0));
}

// ---- the selection of a turned shape --------------------------------------------------------------

#[test]
fn a_3d_turn_leaves_the_selection_frame_corners_and_connection_points_of_the_shape() {
    // "expect its selection frame 2 in by 1 in". Selection, handles, snapping and glue are worked from the cells, which a turn does not move.
    let (mut s, id) = rectangle();
    let read = |s: &Session| {
        let d = doc(s);
        (
            diacraft_engine::draw::shape_frame(d, 1, id),
            diacraft_engine::draw::shape_corners(d, 1, id),
            diacraft_engine::draw::connection_points(d, 1, id),
        )
    };
    let before = read(&s);
    run(&mut s, "shape.rotation_3d", json!({"ids": [id], "x": 60, "y": 20}));
    put(&mut s, id, "RotationType", "1");
    put(&mut s, id, "BevelDepthSize", "1");
    assert_eq!(read(&s), before);
}
