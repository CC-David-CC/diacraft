use crate::{native_common::Dir, run, session_with_history, snapshot};
use diacraft_engine::Session;
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::json;
#[test]
fn opens_clean_without_source() {
    let dir = Dir::new();
    let input = encoded(&[rect("a", 0., 0., 96., 48.)]);
    let path = dir.write("test.json", &input);
    let mut s = Session::new();
    let r = run(&mut s, "file.open", json!({"path":path}));
    assert_eq!(r["file"]["variant"], "excalidraw");
    assert_eq!(r["file"]["form"], "scene");
    assert_eq!(r["file"]["new_from_import"], true);
    assert_eq!(r["history"], json!({"undo":0,"redo":0}));
    assert!(s.source().is_none());
    assert!(!s.is_dirty());
    assert_eq!(std::fs::read(path).unwrap(), input);
    let e = s.execute("file.save", &json!({})).unwrap_err().to_string();
    assert!(e.contains("file.save_as"), "{e}");
}
#[test]
fn read_failure_restores_previous_snapshot() {
    let mut s = session_with_history();
    let dir = Dir::new();
    let mut e = rect("a", 0., 0., 96., 48.);
    e["x"] = json!(2_000_000);
    let path = dir.write("bad.json", &encoded(&[e]));
    let before = snapshot(&s);
    let e = s.execute("file.open", &json!({"path":path})).unwrap_err().to_string();
    assert!(e.contains("scenejson_bad_number"), "{e}");
    assert_eq!(snapshot(&s), before);
}
#[test]
fn save_as_to_another_path_preserves_import_source() {
    let dir = Dir::new();
    let input = encoded(&[rect("a", 0., 0., 96., 48.)]);
    let path = dir.write("test.excalidraw", &input);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    run(&mut s, "file.save_as", json!({"path":dir.path("out.diacraft")}));
    assert_eq!(std::fs::read(path).unwrap(), input);
}

#[test]
fn damaged_recognized_json_keeps_its_reader_refusal() {
    let dir = Dir::new();
    let mut s = session_with_history();
    let before = snapshot(&s);
    let broken = br#"{"type":"excalidraw","version":2,"elements":["#;
    let path = dir.write("broken.json", broken);
    let e = s.execute("file.open", &json!({"path":path})).unwrap_err().to_string();
    assert_eq!(e, "`file.open` failed: this file is damaged (scenejson_malformed): the scene JSON is damaged or has conflicting fields");
    assert_eq!(snapshot(&s), before);
    let unattended = diacraft_engine::scenejsonfile::read_unattended(broken, "broken.json").unwrap_err();
    assert_eq!(unattended, "this file is damaged (scenejson_malformed): the scene JSON is damaged or has conflicting fields");
}

#[test]
fn the_card_lists_the_gravest_scene_note_first() {
    let dir = Dir::new();
    let mut sketch = rect("s", 0., 0., 96., 48.);
    sketch["roughness"] = json!(1);
    let mut unknown = rect("u", 200., 0., 96., 48.);
    unknown["type"] = json!("hexagon");
    let zero = rect("z", 400., 0., 0., 0.);
    let path = dir.write("order.json", &encoded(&[sketch, unknown, zero]));
    let mut s = Session::new();
    let r = run(&mut s, "file.open", json!({"path":path}));
    let imported = diacraft_engine::import::Imported::from_json(&r["imported"]).unwrap();
    let classes: Vec<&str> = imported.notes.iter().map(|n| n.class.as_str()).collect();
    assert_eq!(
        classes,
        ["scenejson_element_dropped", "scenejson_degenerate_shape", "scenejson_sketch_approximated"],
        "the gravest note is said first, whatever the class's name"
    );
    let warnings: Vec<String> = r["file"]["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect();
    let card = diacraft_engine::import::words(&imported);
    assert_eq!(warnings, card[1..].to_vec());
    assert!(warnings[0].contains("unknown type"), "{warnings:?}");
    assert!(warnings[2].contains("sketch appearance"), "{warnings:?}");
}

#[test]
fn grouped_scene_moves_undoes_reopens_and_ungroups_in_native_coordinates() {
    use diacraft_doc::{ShapeList, ShapeType};
    use std::collections::BTreeMap;
    fn number(s: &diacraft_doc::Sheet, n: &str) -> f64 {
        s.cells.get(n).unwrap().value.as_ref().unwrap().number().unwrap()
    }
    fn walk(shapes: &ShapeList, x: f64, y: f64, out: &mut BTreeMap<u32, (f64, f64)>) {
        for s in shapes {
            let px = x + number(&s.sheet, "PinX");
            let py = y + number(&s.sheet, "PinY");
            if s.kind == ShapeType::Group {
                walk(&s.children, px - number(&s.sheet, "LocPinX"), py - number(&s.sheet, "LocPinY"), out);
            } else {
                out.insert(s.id, (px, py));
            }
        }
    }
    fn positions(s: &Session) -> BTreeMap<u32, (f64, f64)> {
        let mut p = BTreeMap::new();
        walk(&s.document().unwrap().pages.get(0).unwrap().shapes, 0., 0., &mut p);
        p
    }
    let dir = Dir::new();
    let mut a = rect("a", 0., 0., 96., 48.);
    let mut b = rect("b", 96., 0., 96., 48.);
    a["groupIds"] = json!(["g", "outer"]);
    b["groupIds"] = json!(["g", "outer"]);
    let mut c = rect("c", 240., 96., 96., 48.);
    c["groupIds"] = json!(["outer"]);
    let path = dir.write("groups.json", &encoded(&[a, b, c]));
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    let before = positions(&s);
    assert_eq!(s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id, 5);
    run(&mut s, "shape.move", json!({"ids":[5],"dx":1.,"dy":0.5}));
    let moved = positions(&s);
    for (id, (x, y)) in &before {
        assert_eq!(moved[id], (x + 1., y + 0.5));
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(positions(&s), before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(positions(&s), moved);
    let saved = dir.path("groups.diacraft");
    run(&mut s, "file.save_as", json!({"path":saved}));
    let mut reopened = Session::new();
    run(&mut reopened, "file.open", json!({"path":saved}));
    assert_eq!(positions(&reopened), moved);
    run(&mut reopened, "shape.ungroup", json!({"ids":[5]}));
    assert_eq!(positions(&reopened), moved);
    assert_eq!(reopened.document().unwrap().pages.get(0).unwrap().shapes.len(), 2);
    run(&mut reopened, "shape.ungroup", json!({"ids":[4]}));
    assert_eq!(positions(&reopened), moved);
    assert_eq!(reopened.document().unwrap().pages.get(0).unwrap().shapes.len(), 3);
}

#[test]
fn connected_scene_endpoint_follows_native_target_edits_and_reopen() {
    fn number(s: &diacraft_doc::Sheet, n: &str) -> f64 {
        s.cells.get(n).unwrap().value.as_ref().unwrap().number().unwrap()
    }
    fn end(s: &Session) -> (f64, f64) {
        let d = s.document().unwrap();
        let reference = d.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
        let sheet = &d.shape(&reference).unwrap().sheet;
        (number(sheet, "EndX"), number(sheet, "EndY"))
    }
    fn follows(s: &Session) {
        fn visit(shapes: &diacraft_doc::ShapeList, origin: (f64, f64), angle: f64) -> Option<(f64, f64)> {
            for shape in shapes {
                let s = &shape.sheet;
                let (ps, pc) = angle.sin_cos();
                let x = number(s, "PinX");
                let y = number(s, "PinY");
                let pin = (origin.0 + x * pc - y * ps, origin.1 + x * ps + y * pc);
                let own = s.cells.get("Angle").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.);
                let theta = angle + own;
                let (sin, cos) = theta.sin_cos();
                let lx = number(s, "LocPinX");
                let ly = number(s, "LocPinY");
                let base = (pin.0 - lx * cos + ly * sin, pin.1 - lx * sin - ly * cos);
                if shape.id == 2 {
                    let row = s.sections.iter().find(|s| s.name.as_str() == "Connection").unwrap().rows.first().unwrap();
                    let x = row.cells.get("X").unwrap().value.as_ref().unwrap().number().unwrap();
                    let y = row.cells.get("Y").unwrap().value.as_ref().unwrap().number().unwrap();
                    return Some((base.0 + x * cos - y * sin, base.1 + x * sin + y * cos));
                }
                if let Some(p) = visit(&shape.children, base, theta) {
                    return Some(p);
                }
            }
            None
        }
        let expected = visit(&s.document().unwrap().pages.get(0).unwrap().shapes, (0., 0.), 0.).unwrap();
        let actual = end(s);
        assert!((actual.0 - expected.0).abs() < 1e-7 && (actual.1 - expected.1).abs() < 1e-7, "{actual:?} vs {expected:?}");
    }
    let dir = Dir::new();
    let mut a = rect("wire", 0., 0., 192., 96.);
    a["type"] = json!("arrow");
    a["points"] = json!([[0, 0], [96, 0], [192, 96]]);
    a["endBinding"] = json!({"elementId":"target","fixedPoint":[0.,0.5],"mode":"orbit"});
    let bytes = encoded(&[a, rect("target", 240., 48., 96., 96.), rect("peer", 240., 48., 48., 48.)]);
    let path = dir.write("connected.json", &bytes);
    let mut s = Session::new();
    let opened = run(&mut s, "file.open", json!({"path":path}));
    assert_eq!(opened["imported"]["routed"], 0);
    let (x, y) = end(&s);
    // Half the default 2 px stroke is outside the target's box, so the page starts that much further left and lower.
    assert!((x - (2.25 + 1. / 96.)).abs() < 1e-9 && (y - (0.75 + 1. / 96.)).abs() < 1e-9);
    follows(&s);
    for (command, params) in [
        ("shape.move", json!({"ids":[2],"dx":0.25,"dy":0.5})),
        ("shape.rotate", json!({"ids":[2],"angle":30})),
        ("shape.resize", json!({"id":2,"x":3.,"y":1.,"width":2.,"height":1.5})),
    ] {
        run(&mut s, command, params);
        follows(&s);
        let after = end(&s);
        run(&mut s, "edit.undo", json!({}));
        follows(&s);
        run(&mut s, "edit.redo", json!({}));
        follows(&s);
        assert_eq!(end(&s), after);
    }
    run(&mut s, "shape.group", json!({"ids":[2,3]}));
    follows(&s);
    run(&mut s, "shape.rotate", json!({"ids":[4],"angle":15}));
    follows(&s);
    let saved = dir.path("connected.diacraft");
    run(&mut s, "file.save_as", json!({"path":saved}));
    let mut reopened = Session::new();
    run(&mut reopened, "file.open", json!({"path":saved}));
    follows(&reopened);
    run(&mut reopened, "shape.move", json!({"ids":[2],"dx":0.5,"dy":0.}));
    follows(&reopened);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn bound_label_remains_editable_and_follows_owner_after_reopen() {
    fn pin(s: &Session) -> (f64, f64) {
        let d = s.document().unwrap();
        let r = d.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
        let cells = &d.shape(&r).unwrap().sheet.cells;
        let n = |k| cells.get(k).unwrap().value.as_ref().unwrap().number().unwrap();
        (n("PinX"), n("PinY"))
    }
    for kind in ["rectangle", "arrow"] {
        let dir = Dir::new();
        let mut t = rect("text", 36., 36., 24., 24.);
        t["type"] = json!("text");
        t["text"] = json!("λ label");
        t["containerId"] = json!("owner");
        let mut o = rect("owner", 0., 0., 96., 96.);
        o["type"] = json!(kind);
        if kind == "arrow" {
            o["points"] = json!([[0, 0], [96, 0], [96, 96]]);
        }
        let path = dir.write("labels.json", &encoded(&[t, o]));
        let mut s = Session::new();
        run(&mut s, "file.open", json!({"path":path}));
        let before = pin(&s);
        run(&mut s, "shape.set_text", json!({"id":1,"text":"changed λ"}));
        run(&mut s, "shape.move", json!({"ids":[2],"dx":0.5,"dy":0.25}));
        let after = pin(&s);
        if kind == "rectangle" {
            assert!((after.0 - before.0 - 0.5).abs() < 1e-7);
            assert!((after.1 - before.1 - 0.25).abs() < 1e-7);
        } else {
            assert_ne!(after, before);
        }
        let calc = diacraft_calc::recalc_all(s.document().unwrap(), &Default::default());
        assert!(calc.differed.iter().all(|x| !x.sheet.ends_with("shape:1") || !matches!(x.cell.as_str(), "PinX" | "PinY")), "{:?}", calc.differed);
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(pin(&s), before);
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(pin(&s), after);
        run(&mut s, "shape.group", json!({"ids":[1,2]}));
        let saved = dir.path("labels.diacraft");
        run(&mut s, "file.save_as", json!({"path":saved}));
        let mut r = Session::new();
        run(&mut r, "file.open", json!({"path":saved}));
        let before = pin(&r);
        run(&mut r, "shape.move", json!({"ids":[2],"dx":0.25,"dy":0.}));
        if kind == "rectangle" {
            assert!((pin(&r).0 - before.0 - 0.25).abs() < 1e-7);
        } else {
            assert_ne!(pin(&r), before);
        }
        let calc = diacraft_calc::recalc_all(r.document().unwrap(), &Default::default());
        assert!(calc.differed.iter().all(|x| !x.sheet.ends_with("shape:1") || !matches!(x.cell.as_str(), "PinX" | "PinY")), "{:?}", calc.differed);
    }
}

#[test]
fn freehand_native_roundtrip_retains_vector_resizing() {
    let dir = Dir::new();
    let mut e = rect("stroke", 0., 0., 96., 96.);
    e["type"] = json!("freedraw");
    e["points"] = json!([[0, 0], [48, 96], [96, 0]]);
    let path = dir.write("stroke.json", &encoded(&[e]));
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    let saved = dir.path("stroke.diacraft");
    run(&mut s, "file.save_as", json!({"path":saved}));
    let mut r = Session::new();
    run(&mut r, "file.open", json!({"path":saved}));
    run(&mut r, "shape.resize", json!({"id":1,"x":1.,"y":1.,"width":2.,"height":3.}));
    let d = r.document().unwrap();
    let sh = d.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert!(sh.foreign.is_none());
    let g = sh.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    assert_eq!(g.rows.len(), 3);
    assert_eq!(g.rows.last().unwrap().cells.get("X").unwrap().value.as_ref().unwrap().number(), Some(2.));
    assert_eq!(g.rows.get(1).unwrap().cells.get("Y").unwrap().value.as_ref().unwrap().number(), Some(0.));
}

#[test]
fn embedded_images_survive_writers_and_render() {
    use diacraft_testkit::scenejson_media::{b64, jpeg, png};
    for (mime, bytes) in [("image/png", png()), ("image/jpeg", jpeg())] {
        let dir = Dir::new();
        let mut e = rect("image", 0., 0., 96., 96.);
        e["type"] = json!("image");
        e["fileId"] = json!("pic");
        let scene=serde_json::to_vec(&json!({"type":"excalidraw","version":2,"elements":[e],"files":{"pic":{"mimeType":mime,"dataURL":format!("data:{mime};base64,{}",b64(&bytes))}}})).unwrap();
        let path = dir.write("image.json", &scene);
        let mut s = Session::new();
        run(&mut s, "file.open", json!({"path":path}));
        for ext in ["diacraft", "vsdx", "odg"] {
            let out = dir.path(&format!("image.{ext}"));
            run(&mut s, "file.save_as", json!({"path":out}));
            let mut r = Session::new();
            run(&mut r, "file.open", json!({"path":out}));
            let sh = r.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap();
            assert_eq!(sh.foreign.as_ref().unwrap().picture.as_ref().unwrap().bytes.as_ref(), bytes);
        }
        let out = dir.path("image.png");
        run(&mut s, "file.export", json!({"path":out,"page":1}));
        let encoded = std::fs::read(out).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(encoded)).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut pixels).unwrap();
        let stride = frame.color_type.samples();
        let at = ((frame.height / 2 * frame.width + frame.width / 2) as usize) * stride;
        let rgb = &pixels[at..at + 3];
        if mime == "image/png" {
            assert_eq!(rgb, [30, 120, 210]);
        } else {
            assert!(rgb.iter().all(|v| (i16::from(*v) - 128).abs() < 4), "{rgb:?}");
        }
    }
}

#[test]
fn frame_and_background_survive_native_save_and_export() {
    let dir = Dir::new();
    let mut f = rect("frame", 0., 0., 96., 96.);
    f["type"] = json!("frame");
    f["name"] = json!("Frame name");
    let mut c = rect("child", 192., 192., 48., 48.);
    c["frameId"] = json!("frame");
    let input = serde_json::to_vec(
        &json!({"type":"excalidraw","version":2,"elements":[c,f],"appState":{"viewBackgroundColor":"#123456","scrollX":999,"zoom":{"value":100}}}),
    )
    .unwrap();
    let path = dir.write("frames.json", &input);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    let d = s.document().unwrap();
    assert_eq!(d.pages.get(0).unwrap().shapes.get(0).unwrap().children.len(), 2);
    assert_eq!(d.background_chain(1).len(), 1);
    let saved = dir.path("frames.diacraft");
    run(&mut s, "file.save_as", json!({"path":saved}));
    let mut r = Session::new();
    run(&mut r, "file.open", json!({"path":saved}));
    assert_eq!(r.document().unwrap().background_chain(1).len(), 1);
    run(&mut r, "shape.move", json!({"ids":[3],"dx":0.25,"dy":0.5}));
    run(&mut r, "edit.undo", json!({}));
    run(&mut r, "edit.redo", json!({}));
    let out = dir.path("frames.png");
    let result = run(&mut r, "file.export", json!({"path":out,"page":1}));
    assert_eq!(result["skipped"], json!([]));
    let mut reader = png::Decoder::new(std::io::Cursor::new(std::fs::read(out).unwrap())).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut pixels).unwrap();
    assert_eq!(&pixels[..3], &[18, 52, 86]);
}

#[test]
fn mixed_scene_has_one_model_with_expected_notes_and_relationships() {
    fn count(shapes: &diacraft_doc::ShapeList) -> (usize, usize, usize) {
        let mut n = (0, 0, 0);
        for s in shapes {
            n.0 += 1;
            n.1 += usize::from(s.text.is_some());
            n.2 += usize::from(s.foreign.is_some());
            let child = count(&s.children);
            n.0 += child.0;
            n.1 += child.1;
            n.2 += child.2;
        }
        n
    }
    let dir = Dir::new();
    let bytes = diacraft_testkit::scenejson::mixed();
    let path = dir.write("mixed.json", &bytes);
    let mut s = Session::new();
    let opened = run(&mut s, "file.open", json!({"path":path}));
    assert_eq!(opened["imported"]["routed"], 0);
    let d = s.document().unwrap();
    let page = d.page(1).unwrap();
    assert_eq!(page.shapes.len(), 16);
    assert_eq!(count(&page.shapes), (23, 5, 3));
    assert_eq!(page.connects.len(), 2);
    assert_eq!(d.background_chain(1).len(), 1);
    let notes = opened["imported"]["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| (n["class"].as_str().unwrap().to_owned(), n["count"].as_u64().unwrap()))
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(notes.get("scenejson_binding_approximated"), Some(&2));
    assert_eq!(notes.get("scenejson_label_approximated"), Some(&3));
    assert_eq!(notes.get("scenejson_group_flattened"), Some(&1));
    assert_eq!(notes.get("scenejson_frame_clipping_approximated"), Some(&1));
    assert_eq!(notes.get("scenejson_font_substituted"), Some(&4));
    assert_eq!(notes.get("scenejson_freehand_approximated"), Some(&1));
    assert_eq!(notes.get("scenejson_pressure_approximated"), Some(&1));
    assert_eq!(notes.get("scenejson_fill_approximated"), Some(&1));
    // Every element but the frame: one says `roughness` 1 and the rest leave it out, which means 1 too.
    assert_eq!(notes.get("scenejson_sketch_approximated"), Some(&19));
    let saved = dir.path("mixed.diacraft");
    run(&mut s, "file.save_as", json!({"path":saved}));
    let mut r = Session::new();
    run(&mut r, "file.open", json!({"path":saved}));
    assert_eq!(count(&r.document().unwrap().page(1).unwrap().shapes), (23, 5, 3));
    assert_eq!(r.document().unwrap().page(1).unwrap().connects.len(), 2);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

fn exported_scene_pixels(elements: &[serde_json::Value]) -> (u32, u32, Vec<u8>) {
    let dir = Dir::new();
    let path = dir.write("review.json", &encoded(elements));
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    let out = dir.path("review.png");
    run(&mut s, "file.export", json!({"path":out,"page":1}));
    let mut decoder = png::Decoder::new(std::io::Cursor::new(std::fs::read(out).unwrap())).read_info().unwrap();
    let mut pixels = vec![0; decoder.output_buffer_size().unwrap()];
    let info = decoder.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    let rgb = match info.color_type {
        png::ColorType::Rgb => pixels,
        png::ColorType::Rgba => pixels
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| {
                p[..3].iter().map(|c| ((u32::from(*c) * u32::from(p[3]) + 255 * (255 - u32::from(p[3])) + 127) / 255) as u8).collect::<Vec<_>>()
            })
            .collect(),
        other => panic!("unexpected export colour type {other:?}"),
    };
    (info.width, info.height, rgb)
}
#[test]
fn review_pen_taps_have_visible_coloured_ink() {
    for points in [json!([[0, 0]]), json!([[0, 0], [0, 0]])] {
        let mut e = rect("tap", 0., 0., 0., 0.);
        e["type"] = json!("freedraw");
        e["points"] = points;
        e["strokeColor"] = json!("#ff0000");
        e["strokeWidth"] = json!(12);
        e["opacity"] = json!(50);
        let (w, h, pixels) = exported_scene_pixels(&[e]);
        let reds = pixels.as_chunks::<3>().0.iter().filter(|p| p[0] > 240 && p[1] > 80 && p[1] < 200 && p[2] == p[1]).count();
        assert!(reds > 30, "no translucent red dot in {w}x{h}: {reds}");
    }
}
#[test]
fn review_transparent_text_leaves_no_visible_glyphs() {
    for colour in ["transparent", "#000000"] {
        let mut e = rect("text", 0., 0., 180., 50.);
        e["type"] = json!("text");
        e["text"] = json!("Visible control");
        e["fontSize"] = json!(30);
        e["strokeColor"] = json!(colour);
        let (_, _, pixels) = exported_scene_pixels(&[e]);
        let ink = pixels.as_chunks::<3>().0.iter().filter(|p| p.iter().any(|v| *v < 240)).count();
        assert_eq!(ink > 0, colour != "transparent", "colour {colour}: {ink} ink pixels");
    }
}
#[test]
fn review_inactive_frame_conversion_keeps_native_world_pose_after_group_and_reopen() {
    let dir = Dir::new();
    let mut s = crate::blank_session();
    let a = run(&mut s, "shape.drop", json!({"master":"rectangle","page":1,"x":4.,"y":4.}))["id"].as_u64().unwrap() as u32;
    let b = run(&mut s, "shape.drop", json!({"master":"ellipse","page":1,"x":7.,"y":6.}))["id"].as_u64().unwrap() as u32;
    run(&mut s, "sheet.set_cell", json!({"id":a,"cell":"PinX","formula":"IF(TRUE,4,PNTX(PAR(PNT(0,0))))"}));
    run(&mut s, "sheet.set_cell", json!({"id":a,"cell":"PinY","formula":"IF(TRUE,4,PNTY(LOC(PNT(0,0))))"}));
    let corners = |s: &Session| diacraft_engine::draw::shape_corners(s.document().unwrap(), 1, a).unwrap();
    let before = corners(&s);
    run(&mut s, "shape.group", json!({"ids":[a,b]}));
    for (got, want) in corners(&s).iter().zip(&before) {
        assert!((got.0 - want.0).abs() < 1e-7 && (got.1 - want.1).abs() < 1e-7, "{got:?} != {want:?}");
    }
    let all = diacraft_calc::recalc_all(s.document().unwrap(), &Default::default());
    assert!(all.differed.iter().all(|v| !matches!(v.cell.as_str(), "PinX" | "PinY")), "{:?}", all.differed);
    let path = dir.path("ordinary.diacraft");
    run(&mut s, "file.save_as", json!({"path":path}));
    let mut again = Session::new();
    run(&mut again, "file.open", json!({"path":path}));
    for (got, want) in corners(&again).iter().zip(&before) {
        assert!((got.0 - want.0).abs() < 1e-7 && (got.1 - want.1).abs() < 1e-7, "{got:?} != {want:?}");
    }
}

#[test]
fn review_wide_strokes_fit_the_exported_page() {
    let mut e = rect("wide", 0., 0., 96., 96.);
    e["strokeWidth"] = json!(100);
    e["strokeColor"] = json!("#ff0000");
    let (w, h, pixels) = exported_scene_pixels(&[e]);
    assert!(w >= 244 && h >= 244, "wide stroke clipped by {w}x{h} page");
    assert!(pixels.as_chunks::<3>().0.iter().any(|p| p[0] > 240 && p[1] < 20 && p[2] < 20));
    assert!(pixels[..(w * 3) as usize].iter().all(|c| *c == 255), "keep margin outside painted bounds");
}

#[test]
fn explicit_save_as_uses_the_selected_destination_format() {
    let dir = Dir::new();
    let input = encoded(&[rect("a", 0., 0., 96., 48.)]);
    for name in ["scene.json", "scene.diacraft"] {
        let path = dir.write(name, &input);
        let mut s = Session::new();
        run(&mut s, "file.open", json!({"path":path}));
        let result = s.execute("file.save_as", &json!({"path":path}));
        if name.ends_with(".json") {
            let error = result.unwrap_err().to_string();
            assert!(error.contains("the file name must end in"), "{error}");
            assert_eq!(std::fs::read(path).unwrap(), input);
        } else {
            result.unwrap();
            assert_ne!(std::fs::read(&path).unwrap(), input);
            let mut reopened = Session::new();
            run(&mut reopened, "file.open", json!({"path":path}));
            assert!(reopened.source().is_some());
        }
    }
}

#[test]
fn coloured_background_saves_as_odg_and_reopens() {
    let dir = Dir::new();
    let input = serde_json::to_vec(&json!({"type":"excalidraw","version":2,
        "elements":[rect("a",0.,0.,96.,48.)], "appState":{"viewBackgroundColor":"#123456"}}))
    .unwrap();
    let path = dir.write("coloured.json", &input);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    for ext in ["odg", "diacraft", "vsdx"] {
        run(&mut s, "file.save_as", json!({"path":dir.path(&format!("coloured.{ext}"))}));
    }
    let mut again = Session::new();
    run(&mut again, "file.open", json!({"path":dir.path("coloured.odg")}));
    assert!(again.document().unwrap().pages.iter().any(|p| p.background), "the page colour comes back as a background page");
}

#[test]
fn duplicated_coloured_pages_resize_their_backgrounds_independently() {
    let dir = Dir::new();
    let input = serde_json::to_vec(&json!({"type":"excalidraw","version":2,
        "elements":[rect("a",0.,0.,96.,48.)], "appState":{"viewBackgroundColor":"#123456"}}))
    .unwrap();
    let path = dir.write("coloured.json", &input);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    run(&mut s, "page.size", json!({"page":1,"width":2.5,"height":3.5}));
    let copy = run(&mut s, "page.duplicate", json!({"id":1}))["id"].as_u64().unwrap() as u32;
    run(&mut s, "page.size", json!({"page":1,"width":1.,"height":1.}));
    fn background_size(s: &Session, page: u32) -> (f64, f64) {
        let back = &s.document().unwrap().background_chain(page)[0];
        let sheet = &back.shapes.get(0).unwrap().sheet;
        let value = |key| sheet.cells.get(key).unwrap().value.as_ref().unwrap().number().unwrap();
        (value("Width"), value("Height"))
    }
    assert_eq!(background_size(&s, copy), (2.5, 3.5));
    assert_eq!(background_size(&s, 1), (1., 1.));
    run(&mut s, "page.size", json!({"page":copy,"width":4.5,"height":5.5}));
    assert_eq!(background_size(&s, copy), (4.5, 5.5));
    assert_eq!(background_size(&s, 1), (1., 1.));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(background_size(&s, copy), (2.5, 3.5));
    run(&mut s, "edit.redo", json!({}));
    let saved = dir.path("copies.diacraft");
    run(&mut s, "file.save_as", json!({"path":saved}));
    run(&mut s, "file.open", json!({"path":saved}));
    assert_eq!(background_size(&s, copy), (4.5, 5.5));
    assert_eq!(background_size(&s, 1), (1., 1.));
}

fn scene_with_offset_label(kind: &str) -> Session {
    let dir = Dir::new();
    let mut label = rect("label", 132., if kind == "arrow" { -12. } else { 36. }, 24., 24.);
    label["type"] = json!("text");
    label["text"] = json!("label");
    label["containerId"] = json!("owner");
    let mut owner = rect("owner", 0., 0., 96., if kind == "arrow" { 0. } else { 96. });
    owner["type"] = json!(kind);
    if kind == "arrow" {
        owner["points"] = json!([[0, 0], [96, 0]]);
    }
    let path = dir.write("offset.json", &encoded(&[label, owner]));
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    s
}
fn scene_world_pin(s: &Session, id: u32) -> (f64, f64) {
    fn walk(shapes: &diacraft_doc::ShapeList, id: u32, origin: (f64, f64), angle: f64) -> Option<(f64, f64)> {
        for shape in shapes {
            let n = |key| shape.sheet.cells.get(key).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.);
            let (sin, cos) = angle.sin_cos();
            let pin = (origin.0 + n("PinX") * cos - n("PinY") * sin, origin.1 + n("PinX") * sin + n("PinY") * cos);
            if shape.id == id {
                return Some(pin);
            }
            let turn = angle + n("Angle");
            let (sin, cos) = turn.sin_cos();
            let child_origin = (pin.0 - n("LocPinX") * cos + n("LocPinY") * sin, pin.1 - n("LocPinX") * sin - n("LocPinY") * cos);
            if let Some(p) = walk(&shape.children, id, child_origin, turn) {
                return Some(p);
            }
        }
        None
    }
    walk(&s.document().unwrap().page(1).unwrap().shapes, id, (0., 0.), 0.).unwrap()
}
#[test]
fn offset_label_rotates_with_its_arrow() {
    let mut s = scene_with_offset_label("arrow");
    let label = scene_world_pin(&s, 1);
    let owner = scene_world_pin(&s, 2);
    run(&mut s, "shape.rotate", json!({"ids":[2],"angle":90}));
    let after = scene_world_pin(&s, 1);
    assert!((after.0 - (owner.0 - label.1 + owner.1)).abs() < 1e-7);
    assert!((after.1 - (owner.1 + label.0 - owner.0)).abs() < 1e-7);
}
#[test]
fn offset_label_keeps_world_pose_when_rotated_group_is_ungrouped() {
    let mut s = scene_with_offset_label("arrow");
    run(&mut s, "shape.group", json!({"ids":[1,2]}));
    run(&mut s, "shape.rotate", json!({"ids":[3],"angle":90}));
    let before = scene_world_pin(&s, 1);
    run(&mut s, "shape.ungroup", json!({"ids":[3]}));
    let after = scene_world_pin(&s, 1);
    assert!((after.0 - before.0).abs() < 1e-7 && (after.1 - before.1).abs() < 1e-7, "{before:?} vs {after:?}");
}
#[test]
fn moving_owner_and_label_together_keeps_the_attachment() {
    for kind in ["rectangle", "arrow"] {
        let mut s = scene_with_offset_label(kind);
        let before = scene_world_pin(&s, 1);
        run(&mut s, "shape.move", json!({"ids":[1,2],"dx":1.,"dy":0.}));
        run(&mut s, "shape.move", json!({"ids":[2],"dx":1.,"dy":0.}));
        let after = scene_world_pin(&s, 1);
        assert!((after.0 - before.0 - 2.).abs() < 1e-7 && (after.1 - before.1).abs() < 1e-7, "{kind}: {before:?} vs {after:?}");
    }
}
#[test]
fn renumbering_does_not_redirect_imported_page_colour() {
    let dir = Dir::new();
    let input = serde_json::to_vec(&json!({"type":"excalidraw","version":2,
        "elements":[rect("a",0.,0.,96.,48.)],"appState":{"viewBackgroundColor":"#123456"}}))
    .unwrap();
    let mut s = Session::new();
    let path = dir.write("colour.json", &input);
    run(&mut s, "file.open", json!({"path":path}));
    run(&mut s, "page.size", json!({"page":1,"width":2.5,"height":3.5}));
    let added = run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap();
    run(&mut s, "page.move", json!({"id":added,"to":0,"renumber":true}));
    run(&mut s, "page.size", json!({"page":1,"width":4.5,"height":5.5}));
    let back = &s.document().unwrap().background_chain(1)[0];
    let n = |key| back.shapes.get(0).unwrap().sheet.cells.get(key).unwrap().value.as_ref().unwrap().number().unwrap();
    assert_eq!((n("Width"), n("Height")), (4.5, 5.5));
}

fn colour_scene_for_aliases() -> Session {
    let dir = Dir::new();
    let bytes = serde_json::to_vec(
        &json!({"type":"excalidraw","version":2,"elements":[rect("a",0.,0.,96.,48.)],"appState":{"viewBackgroundColor":"#123456"}}),
    )
    .unwrap();
    let path = dir.write("alias.json", &bytes);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    s
}
fn colour_width(s: &Session, page: u32) -> f64 {
    s.document().unwrap().background_chain(page)[0].shapes.get(0).unwrap().sheet.cells.get("Width").unwrap().value.as_ref().unwrap().number().unwrap()
}
#[test]
fn adding_a_numeric_page_name_cannot_steal_an_imported_background() {
    let mut s = colour_scene_for_aliases();
    let added = run(&mut s, "page.add", json!({"name":"1"}))["id"].as_u64().unwrap();
    run(&mut s, "page.move", json!({"id":added,"to":0}));
    run(&mut s, "page.size", json!({"page":1,"width":4.5,"height":5.5}));
    assert_eq!(colour_width(&s, 1), 4.5);
}
#[test]
fn renaming_pages_cannot_steal_a_copied_background() {
    let mut s = colour_scene_for_aliases();
    let copy = run(&mut s, "page.duplicate", json!({"id":1}));
    let id = copy["id"].as_u64().unwrap();
    let name = copy["name"].as_str().unwrap();
    run(&mut s, "page.rename", json!({"id":id,"name":"Copied"}));
    run(&mut s, "page.rename", json!({"id":1,"name":name}));
    run(&mut s, "page.size", json!({"page":id,"width":4.5,"height":5.5}));
    assert_eq!(colour_width(&s, id as u32), 4.5);
}
#[test]
fn a_glued_route_label_keeps_its_attachment_when_both_targets_move() {
    let dir = Dir::new();
    let mut label = rect("label", 132., -12., 24., 24.);
    label["type"] = json!("text");
    label["text"] = json!("label");
    label["containerId"] = json!("owner");
    let mut owner = rect("owner", 0., 0., 96., 0.);
    owner["type"] = json!("arrow");
    owner["points"] = json!([[0, 0], [96, 0]]);
    owner["startBinding"] = json!({"elementId":"left"});
    owner["endBinding"] = json!({"elementId":"right"});
    let bytes = encoded(&[label, owner, rect("left", -48., -48., 48., 96.), rect("right", 96., -48., 48., 96.)]);
    let path = dir.write("glued.json", &bytes);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    let before = scene_world_pin(&s, 1);
    run(&mut s, "shape.move", json!({"ids":[1,2,3,4],"dx":1.,"dy":0.}));
    run(&mut s, "shape.move", json!({"ids":[3,4],"dx":1.,"dy":0.}));
    let after = scene_world_pin(&s, 1);
    assert!((after.0 - before.0 - 2.).abs() < 1e-7 && (after.1 - before.1).abs() < 1e-7, "{before:?} vs {after:?}");
}
#[test]
fn deep_leaf_moves_do_not_pay_for_unmoved_ancestor_prefixes() {
    let dir = Dir::new();
    let mut elements = Vec::new();
    let groups = (0..64).map(|i| format!("g{i}")).collect::<Vec<_>>();
    for i in 0..100 {
        let mut label = rect(&format!("t{i}"), i as f64 * 192. + 36., 36., 24., 24.);
        label["type"] = json!("text");
        label["text"] = json!("label");
        label["containerId"] = json!(format!("o{i}"));
        label["groupIds"] = json!(groups);
        let mut owner = rect(&format!("o{i}"), i as f64 * 192., 0., 96., 96.);
        owner["groupIds"] = json!(groups);
        elements.extend([label, owner]);
    }
    let path = dir.write("deep.json", &encoded(&elements));
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    let before = scene_world_pin(&s, 1);
    run(&mut s, "shape.move", json!({"ids":(1..=200).collect::<Vec<_>>(),"dx":1.,"dy":0.}));
    run(&mut s, "shape.move", json!({"ids":[2],"dx":1.,"dy":0.}));
    let after = scene_world_pin(&s, 1);
    assert!((after.0 - before.0 - 2.).abs() < 1e-7);
}

/// Runs the ignored child below under the system region `locale` names, and gives the code of the units the scene's page shows in.
fn region_child(locale: &str) -> String {
    let exe = std::env::current_exe().expect("the path of this test binary");
    let out = std::process::Command::new(&exe)
        .args(["--exact", "scenejson_open::units_under_a_system_region", "--ignored", "--nocapture", "--test-threads=1"])
        .env("LC_ALL", locale)
        .env("LC_MEASUREMENT", "")
        .env("DIACRAFT_NO_PREFS", "1")
        .output()
        .expect("run this test binary");
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "the child {exe:?} under {locale} failed:\nstdout:\n{stdout}\nstderr:\n{stderr}");
    stdout
        .lines()
        .find_map(|line| line.find("UNITS ").map(|at| line[at + 6..].trim().to_owned()))
        .unwrap_or_else(|| panic!("the child {exe:?} under {locale} said no units:\nstdout:\n{stdout}\nstderr:\n{stderr}"))
}

/// The system's measurement region decides a scene page's units, as it decides a draw.io page's: a metric system shows the page in millimetres, and a US one in inches.
#[test]
fn a_scene_page_measures_in_the_regions_units() {
    for (locale, want) in [("pt_PT.UTF-8", "MM"), ("en_US.UTF-8", "IN_F")] {
        assert_eq!(region_child(locale), want, "a scene imported under {locale}");
    }
}

#[test]
#[ignore = "run by a_scene_page_measures_in_the_regions_units with a locale in the environment"]
fn units_under_a_system_region() {
    let dir = Dir::new();
    let input = encoded(&[rect("a", 0., 0., 96., 48.)]);
    let path = dir.write("region.json", &input);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let setup = run(&mut s, "page.setup", json!({}));
    println!("UNITS {}", setup["units"]["code"].as_str().unwrap_or("none"));
}

#[test]
fn a_damaged_scene_opens_and_the_card_counts_each_repair() {
    let dir = Dir::new();
    let mut dup = rect("a", 200., 0., 96., 48.);
    dup["locked"] = json!(true);
    let mut flipped = rect("f", 500., 100., -100., -50.);
    flipped["x"] = json!(500);
    let mut line = rect("l", 0., 100., 96., 48.);
    line["type"] = json!("line");
    let mut odd = rect("o", 0., 300., 96., 48.);
    odd["type"] = json!("hexagon");
    let scene =
        serde_json::to_vec(&json!({"type":"excalidraw","version":7,"elements":[rect("a", 0., 0., 96., 48.), dup, flipped, line, odd]})).unwrap();
    let path = dir.write("damaged.excalidraw", &scene);
    let mut s = Session::new();
    let r = run(&mut s, "file.open", json!({"path":path}));
    assert_eq!(r["file"]["variant"], "excalidraw");
    let imported = diacraft_engine::import::Imported::from_json(&r["imported"]).unwrap();
    let classes: Vec<&str> = imported.notes.iter().map(|n| n.class.as_str()).collect();
    for class in ["scenejson_id_repaired", "scenejson_size_repaired", "scenejson_path_repaired", "scenejson_element_dropped"] {
        assert!(classes.contains(&class), "{class} in {classes:?}");
    }
    assert!(!classes.contains(&"scenejson_lock_approximated"), "{classes:?}");
    let words = diacraft_engine::import::words(&imported).join(" ");
    for part in ["new id", "negative size", "two default points", "unknown type"] {
        assert!(words.contains(part), "{part} in {words}");
    }
    assert_eq!(s.document().unwrap().pages.get(0).unwrap().shapes.len(), 4);
}

#[test]
fn the_card_says_what_rounded_corners_and_a_clipboard_of_the_interface_are() {
    let dir = Dir::new();
    let mut rounded = rect("a", 0., 0., 200., 100.);
    rounded["roundness"] = json!({"type":3});
    let clipboard = serde_json::to_vec(&json!({"type":"excalidraw-api/clipboard","elements":[rounded]})).unwrap();
    let path = dir.write("clip.json", &clipboard);
    let mut s = Session::new();
    let r = run(&mut s, "file.open", json!({"path":path}));
    assert_eq!(r["file"]["variant"], "excalidraw");
    assert_eq!(r["file"]["form"], "clipboard");
    let imported = diacraft_engine::import::Imported::from_json(&r["imported"]).unwrap();
    let words = diacraft_engine::import::words(&imported).join(" ");
    assert!(words.contains("rounded corners drawn as circular arcs"), "{words}");
    assert!(!words.contains("curved routes"), "{words}");
    let shape = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    let rounding = shape.sheet.cells.get("Rounding").unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((rounding - 25. / 96.).abs() < 1e-9, "{rounding}");
}

#[test]
fn an_older_scene_opens_with_its_corners_font_label_and_ends() {
    let dir = Dir::new();
    let mut boxed = rect("box", 0., 0., 200., 100.);
    boxed["strokeSharpness"] = json!("round");
    boxed["boundElements"] = json!([{"id":"label","type":"text"}]);
    let mut label = rect("label", 50., 40., 100., 20.);
    label["type"] = json!("text");
    label["text"] = json!("Old file");
    label["font"] = json!("20px Virgil");
    let mut wire = rect("wire", 0., 150., 100., 0.);
    wire["type"] = json!("arrow");
    wire["points"] = json!([[0, 0], [100, 0]]);
    wire["strokeStyle"] = json!("dashed");
    wire["endArrowhead"] = json!("bar");
    let path = dir.write("old.excalidraw", &encoded(&[boxed, label, wire]));
    let mut s = Session::new();
    let r = run(&mut s, "file.open", json!({"path":path}));
    let imported = diacraft_engine::import::Imported::from_json(&r["imported"]).unwrap();
    let count = |class: &str| imported.notes.iter().find(|n| n.class == class).map_or(0, |n| n.count);
    assert_eq!(count("scenejson_sketch_approximated"), 3);
    assert_eq!(count("scenejson_corner_approximated"), 1);
    assert_eq!(count("scenejson_arrow_approximated"), 1);
    assert_eq!(count("scenejson_label_approximated"), 1);
    let shapes = &s.document().unwrap().pages.get(0).unwrap().shapes;
    let number = |at: usize, cell: &str| shapes.get(at).unwrap().sheet.cells.get(cell).unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((number(0, "Rounding") - 25. / 96.).abs() < 1e-9);
    assert!((number(2, "LineWeight") - 2.5 / 96.).abs() < 1e-9);
    let text = shapes.get(1).unwrap();
    assert!(text.sheet.cells.get("PinX").unwrap().formula.text().is_some_and(|f| f.contains("Sheet.1!")), "the label follows its box");
    let character = text.sheet.sections.iter().find(|s| s.name.as_str() == "Character").unwrap();
    assert_eq!(character.rows.first().unwrap().cells.get("Font").unwrap().value.as_ref().unwrap().text(), "Virgil");
}

#[test]
fn a_part_of_an_ellipse_is_drawn_as_a_wedge() {
    let mut e = rect("pie", 0., 0., 192., 192.);
    e["type"] = json!("ellipse");
    e["arc"] = json!({"start":0,"sweep":std::f64::consts::FRAC_PI_2});
    e["strokeColor"] = json!("#ff0000");
    e["backgroundColor"] = json!("#ff0000");
    e["roughness"] = json!(0);
    let (w, h, pixels) = exported_scene_pixels(&[e]);
    let red = |x: f64, y: f64| {
        let at = ((f64::from(h) * y) as usize * w as usize + (f64::from(w) * x) as usize) * 3;
        pixels[at] > 200 && pixels[at + 1] < 60 && pixels[at + 2] < 60
    };
    // A quarter turn clockwise from three o'clock fills the lower right quarter, and nothing else.
    assert!(red(0.65, 0.65), "lower right of {w}x{h}");
    for (x, y) in [(0.35, 0.35), (0.65, 0.35), (0.35, 0.65)] {
        assert!(!red(x, y), "{x} {y} of {w}x{h}");
    }
}
