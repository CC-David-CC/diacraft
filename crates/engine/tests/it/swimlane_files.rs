//! A cross-functional flowchart **saved and opened again in the three formats** (`.diacraft`, VSDX and `.odg`): from a new drawing (the model writers) and from a drawing read from a file and
//! saved in its own format (the splice). A lane and a list are cells: `User.msvStructureType` and the `DiaCraftSwimlane` and `DiaCraftListDirection` rows, the `Relationships` cell on both sides of
//! each tie (the order of a list's members is the formula's), and each shape's own geometry; a file holds them in the format's own way (VSDX: the User and Shape Layout sections; `.diacraft`: the
//! model; `.odg`: DiaCraft's markup beside the shapes, with the ties as cross-shape formulas).

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::container::{boxed, members, ties};
use crate::edit::{doc, drop_shape};
use crate::odg_build::Dir;
use crate::swimlane::{ids, role, structure, user_text};
use crate::{blank_session, run};

/// A page with a structure of three lanes and two phases, a shape in the second lane, the first lane's label rotated and its text typed. → the session
fn made() -> Session {
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 3, "phases": 2}));
    let lanes = ids(&r["lanes"]);
    drop_shape(&mut s, "rectangle", 4.0, 5.75);
    run(&mut s, "shape.set_text", json!({"id": lanes[0], "text": "Sales"}));
    run(&mut s, "swimlane.rotate_label", json!({"ids": [lanes[0]]}));
    run(&mut s, "swimlane.move", json!({"lane": lanes[2], "to": 0}));
    s
}

/// What the structure says of itself, the boxes and the ties of every shape, as one value to compare.
pub(crate) fn state(s: &mut Session) -> Json {
    let all: Vec<u32> = doc(s).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect();
    // To six places: an `.odg` writes a length to six.
    let six = |v: f64| (v * 1.0e6).round() / 1.0e6;
    let boxes: Vec<Json> = all
        .iter()
        .map(|id| {
            let b = boxed(doc(s), *id);
            json!([six(b.0), six(b.1), six(b.2), six(b.3)])
        })
        .collect();
    let formulas: Vec<Json> = all.iter().map(|id| json!(ties(doc(s), *id))).collect();
    let roles: Vec<Json> = all.iter().map(|id| json!(role(doc(s), *id))).collect();
    let mut st = structure(s);
    // The boxes are told to six places in `boxes`; the structure's own are rounded the same way here.
    for part in ["lanes", "phases"] {
        if let Some(list) = st[part].as_array_mut() {
            for p in list {
                p["rect"] = Json::Null;
                if let Some(t) = p["thickness"].as_f64() {
                    p["thickness"] = json!(six(t));
                }
                if let Some(w) = p["width"].as_f64() {
                    p["width"] = json!(six(w));
                }
            }
        }
    }
    st["rect"] = Json::Null;
    st["length"] = json!(six(st["length"].as_f64().unwrap_or(0.0)));
    json!({"structure": st, "boxes": boxes, "ties": formulas, "roles": roles})
}

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

#[test]
fn a_structure_comes_back_from_a_new_drawing_saved_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = made();
        let want = state(&mut s);
        let dir = Dir::new();
        let path = dir.path(&format!("lanes.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        let got = state(&mut back);
        assert_eq!(got["roles"], want["roles"], "{ext}: what each shape is");
        assert_eq!(got["ties"], want["ties"], "{ext}: both sides of each tie, a list's members in their order");
        assert_eq!(got["boxes"], want["boxes"], "{ext}: the boxes");
        assert_eq!(got["structure"], want["structure"], "{ext}: the structure, its orientation, the labels and their sides");
    }
}

#[test]
fn a_structure_read_from_a_file_is_laid_out_again_and_saved_in_its_own_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut first = made();
        let dir = Dir::new();
        let path = dir.path(&format!("source.{ext}"));
        run(&mut first, "file.save_as", json!({ "path": path }));
        // Read from the file: the lane list is in the order the file says; a lane is made thicker, a separator is dragged, the lanes are moved about and turned: no new shape.
        let mut s = reopened(&path);
        let st = structure(&mut s);
        let lanes: Vec<u32> = st["lanes"].as_array().unwrap().iter().map(|l| u32::try_from(l["id"].as_u64().unwrap()).unwrap()).collect();
        let phases: Vec<u32> = st["phases"].as_array().unwrap().iter().map(|l| u32::try_from(l["id"].as_u64().unwrap()).unwrap()).collect();
        run(&mut s, "swimlane.resize", json!({"id": lanes[1], "size": 2.0}));
        run(&mut s, "swimlane.resize", json!({"id": phases[0], "size": 2.0}));
        run(&mut s, "swimlane.move", json!({"lane": lanes[0], "to": 2}));
        run(&mut s, "swimlane.orientation", json!({"orientation": "vertical"}));
        let want = state(&mut s);
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        let got = state(&mut back);
        assert_eq!(got["ties"], want["ties"], "{ext}: the order after an edit in place");
        assert_eq!(got["boxes"], want["boxes"], "{ext}: the boxes after an edit in place");
        assert_eq!(got["structure"], want["structure"], "{ext}: the structure after an edit in place");
        // A lane laid out again after a shape went: no tie names the shape that is gone.
        let mut s = reopened(&path);
        // The shape is in the lane that was the second when the structure was made: the third now, since the last lane was moved to the front.
        let held = members(&mut s, lanes[2])[0];
        run(&mut s, "shape.delete", json!({"ids": [held]}));
        let want = state(&mut s);
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        assert_eq!(state(&mut back), want, "{ext}: a member deleted and saved in place");
    }
}

/// A flowchart that runs from right to left comes back so in each format, with the phase list's direction value and the page's routing; and the mirror back, saved
/// into the file, comes back too.
#[test]
fn a_flowchart_that_runs_from_right_to_left_comes_back_from_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = made();
        run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "left_to_right"}));
        run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
        let want = state(&mut s);
        assert_eq!(want["structure"]["direction"], "right_to_left");
        let phase_list = u32::try_from(want["structure"]["phase_list"].as_u64().unwrap()).unwrap();
        let dir = Dir::new();
        let path = dir.path(&format!("mirrored.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        let got = state(&mut back);
        assert_eq!(got["boxes"], want["boxes"], "{ext}: the boxes");
        assert_eq!(got["structure"], want["structure"], "{ext}: the direction and the labels' sides");
        assert_eq!(user_text(doc(&back), phase_list, "msvSDListDirection"), "1", "{ext}: the phase list's direction value");
        assert_eq!(run(&mut back, "page.routing", json!({}))["direction"], "right_to_left", "{ext}: the page's routing");
        run(&mut back, "swimlane.direction", json!({"direction": "left_to_right"}));
        let want = state(&mut back);
        run(&mut back, "file.save", json!({}));
        let mut again = reopened(&path);
        let got = state(&mut again);
        assert_eq!(got["boxes"], want["boxes"], "{ext}: the boxes after the mirror back, saved in place");
        assert_eq!(got["structure"], want["structure"], "{ext}: the structure after the mirror back");
        assert_eq!(user_text(doc(&again), phase_list, "msvSDListDirection"), "0", "{ext}");
    }
}

/// The lanes' formulas name shapes that are in the file, and the names the formulas give must be the shapes they named in the session: the structure state holds every formula, and each is told by the
/// `ID` of the shape it names, which the reopened drawing must give the same shape.
#[test]
fn a_lane_added_to_a_structure_read_from_a_file_is_saved_in_place_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut first = made();
        let dir = Dir::new();
        let path = dir.path(&format!("add.{ext}"));
        run(&mut first, "file.save_as", json!({ "path": path }));
        let before = std::fs::read(&path).unwrap();
        let mut s = reopened(&path);
        let new = u32::try_from(run(&mut s, "swimlane.insert", json!({}))["id"].as_u64().unwrap()).unwrap();
        assert_eq!(structure(&mut s)["lanes"].as_array().unwrap().len(), 4);
        let want = state(&mut s);
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        assert_eq!(state(&mut back), want, "{ext}: the new lane {new} after an edit in place");
        // A second lane into the drawing read again, saved and read once more: the numbers the first save gave still hold.
        run(&mut back, "swimlane.insert", json!({}));
        assert_eq!(structure(&mut back)["lanes"].as_array().unwrap().len(), 5);
        let want = state(&mut back);
        run(&mut back, "file.save", json!({}));
        let mut again = reopened(&path);
        assert_eq!(state(&mut again), want, "{ext}: a lane added after a reopen of the drawing with the added lane");
        // The undo of the insert, saved, writes the file's bytes (the insert was not saved).
        std::fs::write(&path, &before).unwrap();
        let mut undone = reopened(&path);
        run(&mut undone, "swimlane.insert", json!({}));
        run(&mut undone, "edit.undo", json!({}));
        run(&mut undone, "file.save", json!({}));
        // (A `.diacraft` or a VSDX save is written from the model, with a clock; an `.odg` splice of no edit is the file's own bytes.)
        if ext == "odg" {
            assert!(std::fs::read(&path).unwrap() == before, "{ext}: the undo saves the file's bytes");
        }
    }
}

/// The same right after a Save As: the drawing keeps the number of each shape it holds, and a lane inserted into the same session is saved into the file it made, twice over.
#[test]
fn a_lane_added_right_after_a_save_as_is_saved_into_the_file_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = made();
        let dir = Dir::new();
        let path = dir.path(&format!("after.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        for turn in 0..2 {
            run(&mut s, "swimlane.insert", json!({}));
            let want = state(&mut s);
            run(&mut s, "file.save", json!({}));
            let mut back = reopened(&path);
            assert_eq!(state(&mut back), want, "{ext}: insert {turn} after the save as");
        }
        // An undo after the save, saved again, is a drawing of three lanes more that is read as the session has it.
        run(&mut s, "edit.undo", json!({}));
        let want = state(&mut s);
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        assert_eq!(state(&mut back), want, "{ext}: an insert undone and saved");
    }
}

#[test]
fn an_odg_save_of_a_drawing_with_lanes_says_what_a_libreoffice_save_would_drop() {
    // OpenDocument has no list: the ties are cross-shape formulas and the settings are data DiaCraft keeps beside the shapes, and the save says so.
    let mut s = made();
    let dir = Dir::new();
    let path = dir.path("note.odg");
    let r = run(&mut s, "file.save_as", json!({ "path": path }));
    let notes = r["notes"].as_array().cloned().unwrap_or_default();
    assert!(
        notes.iter().any(|n| n["class"] == "libreoffice_would_drop" && n["cross_shape_formulas"].as_u64().unwrap_or(0) > 0),
        "the save note names the ties as cross-shape formulas: {r}"
    );
}

#[test]
fn a_template_drawing_saved_and_opened_again_in_each_format_keeps_its_lanes() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "template": "cross_functional_flowchart" }));
        let want = state(&mut s);
        let dir = Dir::new();
        let path = dir.path(&format!("template.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        assert_eq!(state(&mut back), want, "{ext}");
    }
}

/// What a style writes on the parts of the structure, as one value to compare: each part's fill, its colour, the frame's heading side and each lane's label colour, in the
/// page's order (back to front), which says that the list of lanes lies behind the phases.
fn looks(s: &mut Session) -> Json {
    let st = structure(s);
    let mut parts: Vec<u64> = ["frame", "lane_list", "phase_list"].iter().filter_map(|k| st[*k].as_u64()).collect();
    for list in ["lanes", "phases"] {
        parts.extend(st[list].as_array().into_iter().flatten().filter_map(|p| p["id"].as_u64()));
    }
    let d = doc(s);
    let page = d.pages.iter().find(|p| !p.background).unwrap();
    let res = diacraft_doc::Resolver::new(d);
    let text = |id: u32, addr: diacraft_doc::CellAddr| {
        let at = d.find_shape(diacraft_doc::Owner::Page(page.id), id).unwrap();
        res.resolve(&diacraft_doc::SheetRef::Shape(at), &addr)
            .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref().map(|v| v.text().to_ascii_uppercase())))
            .unwrap_or_default()
    };
    let rows: Vec<Json> = page
        .shapes
        .iter()
        .filter(|sh| parts.contains(&u64::from(sh.id)))
        .map(|sh| {
            let id = sh.id;
            json!([
                id,
                text(id, diacraft_doc::CellAddr::direct("FillPattern")),
                text(id, diacraft_doc::CellAddr::direct("FillForegnd")),
                text(id, diacraft_doc::CellAddr::in_row("User", None, diacraft_doc::RowKey::name("DiaCraftContainerHeading"), "Value")),
                text(id, diacraft_doc::CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Color")),
            ])
        })
        .collect();
    json!(rows)
}

#[test]
fn a_styled_structure_comes_back_from_each_format_with_its_style_its_fills_and_its_bars() {
    // A structure with a style is saved and opened again in `.diacraft`, VSDX and `.odg` with the style, the fills, the frame's bars and the order of its parts; and a style put on a
    // structure read from a file is saved in place.
    for style in ["side-fill-1", "fill-2"] {
        for ext in ["diacraft", "vsdx", "odg"] {
            let mut s = made();
            run(&mut s, "swimlane.style", json!({"style": style}));
            let (want, want_looks) = (state(&mut s), looks(&mut s));
            assert_eq!(want["structure"]["style"], style);
            let dir = Dir::new();
            let path = dir.path(&format!("styled.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = reopened(&path);
            assert_eq!(state(&mut back), want, "{ext} {style}: the structure, its boxes with the bars, and its style");
            assert_eq!(looks(&mut back), want_looks, "{ext} {style}: the fills, the title bar's side and the labels' colour");
            // In place: another style on the structure read from the file.
            run(&mut back, "swimlane.style", json!({"style": "no-fill-2"}));
            let (again, again_looks) = (state(&mut back), looks(&mut back));
            run(&mut back, "file.save", json!({}));
            let mut third = reopened(&path);
            assert_eq!(state(&mut third), again, "{ext} {style}: a style put on in place");
            assert_eq!(looks(&mut third), again_looks, "{ext} {style}: its fills in place");
        }
    }
}

/// The colour of the first `Character` row of shape `id` on the first page that is not a background (`#RRGGBB`, upper case), or nothing.
fn words_colour(s: &Session, id: u32) -> String {
    let d = doc(s);
    let page = d.pages.iter().find(|p| !p.background).unwrap();
    let at = d.find_shape(diacraft_doc::Owner::Page(page.id), id).unwrap();
    diacraft_doc::Resolver::new(d)
        .resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Color"))
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref().map(|v| v.text().to_ascii_uppercase())))
        .unwrap_or_default()
}

#[test]
fn a_title_typed_on_a_new_frame_comes_back_white_from_each_format_and_a_title_typed_in_place_too() {
    // The white of a title typed on a new frame is a cell, kept by `.diacraft`, VSDX and `.odg`; and a title typed on a frame read from a file, which held no words and so no
    // colour, is saved in place with its white.
    for ext in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = made();
        let frame = u32::try_from(structure(&mut s)["frame"].as_u64().unwrap()).unwrap();
        run(&mut s, "shape.set_text", json!({"id": frame, "text": "Hiring process"}));
        assert_eq!(words_colour(&s, frame), "#FFFFFF", "{ext}");
        let path = dir.path(&format!("titled.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let back = reopened(&path);
        assert_eq!(words_colour(&back, frame), "#FFFFFF", "{ext}: the title comes back white");
        // A frame saved with no words, its title typed on the drawing read from the file and saved in place.
        let mut empty = made();
        let path = dir.path(&format!("untitled.{ext}"));
        run(&mut empty, "file.save_as", json!({ "path": path }));
        let mut opened = reopened(&path);
        let frame = u32::try_from(structure(&mut opened)["frame"].as_u64().unwrap()).unwrap();
        run(&mut opened, "shape.set_text", json!({"id": frame, "text": "Hiring process"}));
        run(&mut opened, "file.save", json!({}));
        let again = reopened(&path);
        assert_eq!(words_colour(&again, frame), "#FFFFFF", "{ext}: a title typed in place comes back white");
    }
}
