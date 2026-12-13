//! `DOCLASTSAVE()` gives the last save time of a drawing, or its creation time when it was never saved,
//! and **every save of a changed drawing records its time** as the drawing's modified time, in the file and in the drawing
//! that is open, for every format (the owner's ruling of 2026-12-08); a Save with no change keeps the bytes. The text a function reads is worked
//! out on a drop and after an edit, and an opened file's instance is read through the reader hook. Every input is built in code and
//! the clock is the test's.

use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::odg_build::{Dir as OdgDir, Drawing, id_of, open_bytes_in, package, part_of, rect};
use crate::run;
use crate::stencil_open::{CT_STENCIL, Dir, LOOK, box_cells, ids};

/// 2030-04-05 12:00 UTC.
const NOW: i64 = 1_901_620_800;
const MADE: &str = "2030-04-05T12:00:00Z";
/// 2031-05-01 08:00 UTC.
const LATER: i64 = 1_935_388_800;
const LATER_TEXT: &str = "2031-05-01T08:00:00Z";

fn session_at(offset: i64) -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(NOW + offset));
    s
}

fn modified(s: &Session) -> Option<String> {
    s.document().unwrap().props.modified.as_deref().map(str::to_owned)
}

fn time(hour: u32) -> Option<String> {
    Some(format!("2030-04-05T{hour:02}:00:00Z"))
}

/// The date a saved file holds as its modified time: `docProps/core.xml` of a VSDX file, `meta.xml` of an `.odg`.
fn file_date(path: &str) -> Option<String> {
    let bytes = std::fs::read(path).unwrap();
    let (part, open, close) = if path.ends_with(".vsdx") {
        ("/docProps/core.xml", "<dcterms:modified xsi:type=\"dcterms:W3CDTF\">", "</dcterms:modified>")
    } else {
        ("meta.xml", "<dc:date", "</dc:date>")
    };
    let text = if path.ends_with(".vsdx") {
        let package = Package::read(&bytes, &Limits::default()).unwrap();
        String::from_utf8(package.part(part).unwrap().to_vec()).unwrap()
    } else {
        part_of(&bytes, part)
    };
    let at = text.find(open)?;
    let rest = &text[at..];
    let from = rest.find('>')? + 1;
    let to = rest.find(close)?;
    rest.get(from..to).map(str::to_owned)
}

/// Opens `path` again and says the modified time the drawing then has.
fn reopened(path: &str) -> Option<String> {
    let mut s = session_at(0);
    run(&mut s, "file.open", json!({"path": path}));
    modified(&s)
}

fn drop_box(s: &mut Session, x: f64) {
    run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 3.0}));
}

fn move_shape(s: &mut Session, id: u64) {
    run(s, "shape.move", json!({"ids": [id], "dx": 1.0, "dy": 0.0}));
}

/// `DOCLASTSAVE()` worked out now in the open drawing, as the hour and minute of its day: 1230 is 12:30.
fn saved_at(s: &mut Session) -> Option<f64> {
    run(s, "sheet.evaluate", json!({"page": 1, "formula": "HOUR(DOCLASTSAVE())*100+MINUTE(DOCLASTSAVE())"}))["value"].as_f64()
}

/// A VSDX drawing last saved on 2031-03-07 at 20:05:09, with one rectangle (shape 1).
fn dated_vsdx() -> Vec<u8> {
    let core = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dcterms:modified xsi:type="dcterms:W3CDTF">2031-03-07T20:05:09Z</dcterms:modified></cp:coreProperties>"#;
    let cells = format!("{LOOK}{}", box_cells(1.0, 0.5));
    // A page with a size, which an `.odg` is written for.
    let sheet = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;
    VsdxBuilder::new().core(core).page(PageSpec::new(1, "Page-1").sheet(sheet).shapes(&shape(1, &cells))).build()
}

/// The modified time the saved file at `path` holds: the file's own text for a VSDX, `.odg` or draw.io file, and the drawing a `.diacraft` file opens as.
fn held_date(path: &str) -> Option<String> {
    if path.ends_with(".diacraft") {
        return reopened(path);
    }
    if path.ends_with(".drawio") {
        let text = std::fs::read_to_string(path).unwrap();
        return text.split_once(" modified=\"")?.1.split_once('"').map(|(date, _)| date.to_owned());
    }
    file_date(path)
}

// ---- the save records its time, for every format -------------------------------------------------------------------------------------------

#[test]
fn every_save_of_a_changed_drawing_records_its_time_and_a_save_with_no_change_keeps_the_bytes() {
    for name in ["a.diacraft", "a.vsdx", "a.odg"] {
        let dir = Dir::new();
        let path = dir.path(name);
        let mut s = session_at(0);
        run(&mut s, "file.new", json!({}));
        drop_box(&mut s, 2.0);
        assert_eq!(modified(&s), None, "{name}: never saved");
        // The first save, an hour after the drawing was made.
        s.pin_clock(Some(NOW + 3_600));
        run(&mut s, "file.save_as", json!({"path": path}));
        assert_eq!(modified(&s), time(13), "{name}: the open drawing records the save");
        assert!(!s.is_dirty(), "{name}: and is saved");
        assert_eq!(reopened(&path), time(13), "{name}: the file holds it");
        if !name.ends_with(".diacraft") {
            assert_eq!(file_date(&path).as_deref(), Some("2030-04-05T13:00:00Z"), "{name}");
        }
        // A Save with no change, later: the bytes and the time stay.
        let bytes = std::fs::read(&path).unwrap();
        s.pin_clock(Some(NOW + 7_200));
        run(&mut s, "file.save", json!({}));
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}: an unchanged Save writes nothing new");
        assert_eq!(modified(&s), time(13), "{name}");
        // A change, saved again: the new time, in the file and in the drawing.
        drop_box(&mut s, 5.0);
        s.pin_clock(Some(NOW + 10_800));
        run(&mut s, "file.save", json!({}));
        assert_eq!(modified(&s), time(15), "{name}: the changed drawing's save");
        assert_eq!(reopened(&path), time(15), "{name}: the file holds the new time");
        // Undo takes the shape back and not the time of the save; redo brings the saved drawing back.
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(modified(&s), time(15), "{name}: no undo takes a save back");
        assert!(s.is_dirty(), "{name}: the shape is gone again");
        run(&mut s, "edit.redo", json!({}));
        assert!(!s.is_dirty(), "{name}: the drawing the file holds");
        assert_eq!(modified(&s), time(15), "{name}");
    }
}

#[test]
fn a_save_of_a_drawing_that_was_opened_records_the_time_when_it_was_changed() {
    for name in ["a.diacraft", "a.vsdx", "a.odg"] {
        let dir = Dir::new();
        let path = dir.path(name);
        let mut made = session_at(0);
        run(&mut made, "file.new", json!({}));
        drop_box(&mut made, 2.0);
        run(&mut made, "file.save_as", json!({"path": path}));
        let mut s = session_at(3_600);
        run(&mut s, "file.open", json!({"path": path}));
        let bytes = std::fs::read(&path).unwrap();
        run(&mut s, "file.save", json!({}));
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}: opened and saved with no change");
        assert_eq!(modified(&s), time(12), "{name}");
        drop_box(&mut s, 5.0);
        run(&mut s, "file.save", json!({}));
        assert_eq!(modified(&s), time(13), "{name}");
        assert_eq!(reopened(&path), time(13), "{name}");
    }
}

#[test]
fn a_drawing_of_an_opendocument_file_saved_with_a_change_gets_a_date_and_a_flat_one_too() {
    for (name, flat) in [("a.odg", false), ("a.fodg", true)] {
        let dir = OdgDir::new();
        let drawing = Drawing::new().page(&rect("A", (1.0, 1.0, 2.0, 1.0), ""));
        let bytes = if flat { drawing.flat_bytes() } else { drawing.bytes() };
        let mut s = open_bytes_in(&dir, name, &bytes);
        s.pin_clock(Some(NOW + 3_600));
        let id = id_of(s.document().unwrap(), 0, "A");
        move_shape(&mut s, u64::from(id));
        run(&mut s, "file.save", json!({}));
        assert_eq!(modified(&s), time(13), "{name}");
        let text = String::from_utf8_lossy(&dir.read(name)).into_owned();
        let written = if flat { text } else { part_of(&dir.read(name), "meta.xml") };
        assert!(written.contains("2030-04-05T13:00:00Z</dc:date>"), "{name}: {written}");
        assert_eq!(reopened(&dir.path(name)), time(13), "{name}");
        // The next Save, with no change, is the same bytes.
        let before = dir.read(name);
        s.pin_clock(Some(NOW + 7_200));
        run(&mut s, "file.save", json!({}));
        assert_eq!(dir.read(name), before, "{name}");
    }
}

#[test]
fn doclastsave_v6_v7_a_new_drawing_takes_the_time_of_each_save_that_changed_it() {
    let dir = Dir::new();
    let path = dir.path("a.diacraft");
    let mut s = session_at(0);
    run(&mut s, "file.new", json!({}));
    run(&mut s, "sheet.add_section", json!({"document": true, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"document": true, "section": "User", "name": "Saved"}));
    run(&mut s, "sheet.set_cell", json!({"document": true, "cell": "User.Saved", "formula": "DOCLASTSAVE()"}));
    drop_box(&mut s, 2.0);
    assert_eq!(saved_at(&mut s), Some(1200.0), "never saved: the creation time");
    let steps = s.history().unwrap().undo_len();
    s.pin_clock(Some(NOW + 1_800));
    run(&mut s, "file.save_as", json!({"path": path}));
    assert_eq!(modified(&s).as_deref(), Some("2030-04-05T12:30:00Z"));
    assert_eq!((s.is_dirty(), s.history().unwrap().undo_len()), (false, steps), "a save is no change and no undo step");
    assert_eq!(saved_at(&mut s), Some(1230.0));
    let mut other = session_at(7_200);
    run(&mut other, "file.open", json!({"path": path}));
    assert_eq!(saved_at(&mut other), Some(1230.0), "and in a new session");
    // A Save with no edit writes nothing new, and a Save after an edit writes the new time.
    let bytes = std::fs::read(&path).unwrap();
    s.pin_clock(Some(NOW + 3_600));
    run(&mut s, "file.save", json!({}));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(modified(&s).as_deref(), Some("2030-04-05T12:30:00Z"));
    drop_box(&mut s, 5.0);
    s.pin_clock(Some(NOW + 5_400));
    run(&mut s, "file.save", json!({}));
    assert_eq!(modified(&s).as_deref(), Some("2030-04-05T13:30:00Z"));
    assert_eq!(reopened(&path).as_deref(), Some("2030-04-05T13:30:00Z"));
    assert_eq!(saved_at(&mut s), Some(1330.0));
}

#[test]
fn doclastsave_v8_every_save_as_records_the_time_with_an_edit_and_without() {
    for edit in [true, false] {
        for name in ["b.odg", "b.drawio", "b.vsdx", "b.diacraft"] {
            let dir = Dir::new();
            let source = dir.write("a.vsdx", &dated_vsdx());
            let mut s = session_at(0);
            run(&mut s, "file.open", json!({"path": source}));
            assert_eq!(modified(&s).as_deref(), Some("2031-03-07T20:05:09Z"));
            if edit {
                move_shape(&mut s, 1);
            }
            s.pin_clock(Some(LATER));
            let path = dir.path(name);
            run(&mut s, "file.save_as", json!({"path": path}));
            assert_eq!(modified(&s).as_deref(), Some(LATER_TEXT), "{name}, edit {edit}: the open drawing");
            assert_eq!(held_date(&path).as_deref(), Some(LATER_TEXT), "{name}, edit {edit}: the file");
            assert!(!s.is_dirty(), "{name}, edit {edit}");
            // A Save into that file with no edit writes the same bytes.
            let bytes = std::fs::read(&path).unwrap();
            s.pin_clock(Some(LATER + 3_600));
            run(&mut s, "file.save", json!({}));
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}, edit {edit}");
        }
    }
}

#[test]
fn vsdx_v35_a_changed_drawing_saved_into_its_file_takes_the_time_of_the_save() {
    let dir = Dir::new();
    let path = dir.write("a.vsdx", &dated_vsdx());
    let mut s = session_at(0);
    run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(saved_at(&mut s), Some(2005.0));
    s.pin_clock(Some(LATER));
    run(&mut s, "file.save", json!({}));
    assert_eq!(file_date(&path).as_deref(), Some("2031-03-07T20:05:09Z"), "a Save with no edit records no time");
    move_shape(&mut s, 1);
    run(&mut s, "file.save", json!({}));
    assert_eq!(file_date(&path).as_deref(), Some(LATER_TEXT));
    assert_eq!((modified(&s).as_deref(), saved_at(&mut s)), (Some(LATER_TEXT), Some(800.0)));
    // And a Save with no edit after it writes the same bytes.
    let bytes = std::fs::read(&path).unwrap();
    s.pin_clock(Some(LATER + 3_600));
    run(&mut s, "file.save", json!({}));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn odg_v67_a_save_writes_dc_date_and_keeps_the_rest_of_meta_xml() {
    let dir = OdgDir::new();
    let drawing = Drawing::new()
        .meta("<dc:date>2024-02-03T04:05:06</dc:date><meta:creation-date>2023-01-01T10:00:00</meta:creation-date><meta:editing-cycles>7</meta:editing-cycles>")
        .page(&rect("A", (1.0, 1.0, 2.0, 1.0), ""));
    let held = drawing.meta_xml();
    let mut s = open_bytes_in(&dir, "a.odg", &drawing.bytes());
    s.pin_clock(Some(LATER));
    run(&mut s, "file.save", json!({}));
    assert_eq!(part_of(&dir.read("a.odg"), "meta.xml"), held, "a Save with no edit");
    run(&mut s, "file.save_as", json!({"path": dir.path("b.odg")}));
    assert_eq!(part_of(&dir.read("b.odg"), "meta.xml"), held.replace("2024-02-03T04:05:06", LATER_TEXT), "a Save As with no edit: dc:date alone");
    assert_eq!(modified(&s).as_deref(), Some(LATER_TEXT));
    let id = id_of(s.document().unwrap(), 0, "A");
    move_shape(&mut s, u64::from(id));
    s.pin_clock(Some(LATER + 3_600));
    run(&mut s, "file.save", json!({}));
    let meta = part_of(&dir.read("b.odg"), "meta.xml");
    for part in [
        "<dc:date>2031-05-01T09:00:00Z</dc:date>",
        "<meta:creation-date>2023-01-01T10:00:00</meta:creation-date>",
        "<meta:editing-cycles>7</meta:editing-cycles>",
    ] {
        assert!(meta.contains(part), "{part}: {meta}");
    }
    // A package with no meta.xml gets one that holds the time.
    let parts = vec![("content.xml".to_owned(), drawing.content_xml().into_bytes()), ("styles.xml".to_owned(), drawing.styles_xml().into_bytes())];
    let mut s = open_bytes_in(&dir, "bare.odg", &package("application/vnd.oasis.opendocument.graphics", parts));
    s.pin_clock(Some(LATER));
    let id = id_of(s.document().unwrap(), 0, "A");
    move_shape(&mut s, u64::from(id));
    run(&mut s, "file.save", json!({}));
    let meta = part_of(&dir.read("bare.odg"), "meta.xml");
    assert!(meta.contains("2031-05-01T08:00:00Z</dc:date>"), "{meta}");
    assert_eq!(reopened(&dir.path("bare.odg")).as_deref(), Some(LATER_TEXT), "the date reads back as the drawing's");
    // And the drawing saves again after a further edit.
    move_shape(&mut s, u64::from(id));
    run(&mut s, "file.save", json!({}));
}

#[test]
fn drawio_v40_the_file_holds_the_time_of_the_save_and_the_time_of_a_draw_io_file_is_read() {
    let dir = Dir::new();
    let path = dir.path("a.drawio");
    let mut s = session_at(0);
    run(&mut s, "file.new", json!({}));
    drop_box(&mut s, 2.0);
    s.pin_clock(Some(NOW + 1_800));
    run(&mut s, "file.save_as", json!({"path": path}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(r#"<mxfile host="DiaCraft" modified="2030-04-05T12:30:00Z" agent="DiaCraft "#), "{text:.200}");
    assert_eq!(modified(&s).as_deref(), Some("2030-04-05T12:30:00Z"));
    let bytes = std::fs::read(&path).unwrap();
    s.pin_clock(Some(NOW + 3_600));
    run(&mut s, "file.save", json!({}));
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "a Save with no edit");
    let mut other = session_at(7_200);
    run(&mut other, "file.open", json!({"path": path}));
    assert_eq!(saved_at(&mut other), Some(1230.0));
    let theirs = dir.write(
        "theirs.drawio",
        br#"<mxfile host="app.diagrams.net" modified="2024-01-15T10:30:00.000Z" agent="x" version="24.0.0"><diagram id="a" name="Page-1"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="A" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"#,
    );
    let mut read = session_at(0);
    run(&mut read, "file.open", json!({"path": theirs}));
    assert_eq!(modified(&read).as_deref(), Some("2024-01-15T10:30:00.000Z"));
    assert_eq!(saved_at(&mut read), Some(1030.0));
}

// ---- DOCLASTSAVE in a cell -----------------------------------------------------------------------------------------------------------------------

/// The stencil: saved in 2016, with a master whose `User.Year` is `YEAR(DOCLASTSAVE())`, cached 2016.
fn year_stencil() -> Vec<u8> {
    let core = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dcterms:modified xsi:type="dcterms:W3CDTF">2016-03-21T15:50:20Z</dcterms:modified></cp:coreProperties>"#;
    let inner =
        format!(r#"{LOOK}{}<Section N="User"><Row N="Year"><Cell N="Value" V="2016" F="YEAR(DOCLASTSAVE())"/></Row></Section>"#, box_cells(1.0, 0.5));
    VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .core(core)
        .master(MasterSpec::new(1, "Age").attrs(&ids(11, 12)).shapes(&shape(5, &inner)))
        .page(PageSpec::new(1, "Page-1").without_part())
        .build()
}

fn user_year(s: &mut Session, id: u64) -> Value {
    run(s, "sheet.cell", json!({"page": 1, "id": id, "cell": "User.Year.Value"}))
}

#[test]
fn doclastsave_v3_a_drop_into_a_drawing_never_saved_works_the_year_out() {
    let dir = Dir::new();
    let stencil = dir.write("age.vssx", &year_stencil());
    let mut s = session_at(0);
    run(&mut s, "file.new", json!({}));
    assert_eq!(s.document().unwrap().props.created.as_deref(), Some(MADE));
    run(&mut s, "stencil.open", json!({"path": stencil}));
    let id = run(&mut s, "shape.drop", json!({"master": "Age", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0}))["id"].as_u64().unwrap();
    let cell = user_year(&mut s, id);
    assert_eq!(cell["value"].as_f64(), Some(2030.0), "the drawing's creation year, not the master's cache: {cell}");
    let tried = run(&mut s, "sheet.evaluate", json!({"page": 1, "id": id, "formula": "YEAR(DOCLASTSAVE())"}));
    assert_eq!((tried["worked_out"].as_bool(), tried["value"].as_f64()), (Some(true), Some(2030.0)), "{tried}");
}

#[test]
fn a_cell_worked_out_after_a_save_takes_the_time_of_that_save() {
    let dir = Dir::new();
    let stencil = dir.write("age.vssx", &year_stencil());
    let mut s = session_at(0);
    run(&mut s, "file.new", json!({}));
    run(&mut s, "stencil.open", json!({"path": stencil}));
    // Saved a year and a day after it was made.
    s.pin_clock(Some(NOW + 366 * 86_400));
    run(&mut s, "file.save_as", json!({"path": dir.path("a.diacraft")}));
    let id = run(&mut s, "shape.drop", json!({"master": "Age", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0}))["id"].as_u64().unwrap();
    assert_eq!(user_year(&mut s, id)["value"].as_f64(), Some(2031.0));
}

/// A VSDX template whose one shape (5) has a field that reads `DOCLASTSAVE()` to the minute.
fn field_template() -> Vec<u8> {
    let body = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="0.5"/>
<Section N="Field"><Row IX="0"><Cell N="Value" V="2000-01-02T03:04:05" F="DOCLASTSAVE()" U="DATE"/><Cell N="Format" V="{{yyyy-MM-dd HH:mm}}" U="STR"/><Cell N="Type" V="5"/></Row></Section>
<Text><fld IX="0">2000-01-02 03:04</fld></Text>"#;
    let template = diacraft_vsdx::Variant::from_extension("vstx").unwrap().content_type();
    VsdxBuilder::new().document_type(template).page(PageSpec::new(1, "Page-1").shapes(&shape(5, body))).build()
}

#[test]
fn a_field_of_a_drawing_never_saved_keeps_showing_its_creation_time() {
    let dir = Dir::new();
    let template = dir.write("a.vstx", &field_template());
    let mut s = session_at(0);
    run(&mut s, "file.new", json!({"template": template}));
    s.pin_clock(Some(NOW + 60));
    run(&mut s, "text.update_fields", json!({}));
    let shown = run(&mut s, "sheet.cell", json!({"page": 1, "id": 5, "cell": "Fields.Value"}));
    assert_eq!(shown["value"], json!("2030-04-05T12:00:00"), "{shown}");
}

// ---- SHAPETEXT through a drop and an edit -----------------------------------------------------------------------------------------------------

/// The stencil: a master whose `Prop.Name` is `GUARD(SHAPETEXT(TheText))`, cached empty.
fn name_stencil() -> Vec<u8> {
    let inner = format!(
        r#"{LOOK}{}<Section N="Property"><Row N="Name"><Cell N="Value" V="" U="STR" F="GUARD(SHAPETEXT(TheText))"/></Row></Section>"#,
        box_cells(1.0, 0.5)
    );
    VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(MasterSpec::new(1, "Named").attrs(&ids(13, 14)).shapes(&shape_with(5, r#" Type="Shape""#, &inner)))
        .page(PageSpec::new(1, "Page-1").without_part())
        .build()
}

#[test]
fn shapetext_v5_a_dropped_instance_gives_the_text_it_is_given_with_its_line_break() {
    let dir = Dir::new();
    let stencil = dir.write("named.vssx", &name_stencil());
    let mut s = session_at(0);
    run(&mut s, "file.new", json!({}));
    run(&mut s, "stencil.open", json!({"path": stencil}));
    let id = run(&mut s, "shape.drop", json!({"master": "Named", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0}))["id"].as_u64().unwrap();
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Check seat\nstock"}));
    let cell = run(&mut s, "sheet.cell", json!({"page": 1, "id": id, "cell": "Prop.Name.Value"}));
    assert_eq!(cell["value"], json!("Check seat\r\nstock"), "{cell}");
}

// ---- an opened file: an instance's cell is worked out on the instance, not read from its master's cache -------------------------------
//
// A file is opened and read, with no edit and no recalculation: a reader works the cell out on the instance, whose value is only its master's cache
// (`Resolved::needs_working_out`).

/// A separator (page `ID` 20, master 1) whose heading member (21) has its own text, a swimlane (30) and a process shape (40, master 2) that holds no
/// `Prop.Stage` of its own and names 30 and 20 as its containers. The master's `User.Title` is `SHAPETEXT` of the heading member, cached `cache`; group 20 holds its own `User.Title`
/// row, `F` `Inh` with the value `own`, when it is given one.
fn phased(cache: &str, own: Option<&str>, heading: &str) -> Vec<u8> {
    let separator = format!(
        r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>
<Section N="User"><Row N="msvShapeCategories"><Cell N="Value" V="Phase;DoNotContain" U="STR"/></Row><Row N="msvStructureType"><Cell N="Value" V="Container" U="STR"/></Row>
<Row N="Title"><Cell N="Value" V="{cache}" U="STR" F="SHAPETEXT(Sheet.6!TheText)"/></Row></Section>
<Shapes><Shape ID="6" Type="Shape"><Cell N="PinX" V="1"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="2"/><Cell N="Height" V="0.25"/></Shape></Shapes>"#
    );
    let process = r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/>
<Section N="Property"><Row N="Stage"><Cell N="Value" V="" U="STR" F="IFERROR(CONTAINERSHEETREF(1,&quot;Phase&quot;)!User.Title,&quot;&quot;)"/></Row></Section>"#;
    let title =
        own.map_or_else(String::new, |v| format!(r#"<Section N="User"><Row N="Title"><Cell N="Value" V="{v}" U="STR" F="Inh"/></Row></Section>"#));
    let group = format!(
        r#"<Shape ID="20" Type="Group" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="4"/>{title}<Shapes><Shape ID="21" Type="Shape" MasterShape="6"><Text>{heading}
</Text></Shape></Shapes></Shape>"#
    );
    let page = format!(
        "{group}{}{}",
        shape(
            30,
            r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Section N="User"><Row N="msvShapeCategories"><Cell N="Value" V="Swimlane" U="STR"/></Row></Section>"#
        ),
        shape_with(
            40,
            r#" Type="Shape" Master="2""#,
            r#"<Cell N="PinX" V="5"/><Cell N="PinY" V="4"/><Cell N="Relationships" V="0" F="SUM(DEPENDSON(4,Sheet.30!SheetRef(),Sheet.20!SheetRef()))"/>"#
        )
    );
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Separator").shapes(&shape_with(5, r#" Type="Group""#, &separator)))
        .master(MasterSpec::new(2, "Process").shapes(&shape(1, process)))
        .page(PageSpec::new(1, "Page-1").shapes(&page))
        .build()
}

/// Amended: the separator holds its own heading row, as a file holds it once the heading was typed.
fn phased_file() -> Vec<u8> {
    phased("", Some("Design"), "Design")
}

#[test]
fn containersheetref_v5_an_opened_file_shows_the_phase_heading() {
    let dir = Dir::new();
    let path = dir.write("phased.vsdx", &phased_file());
    let mut s = session_at(0);
    run(&mut s, "file.open", json!({"path": path}));
    let cell = run(&mut s, "sheet.cell", json!({"page": 1, "id": 40, "cell": "Prop.Stage.Value"}));
    assert_eq!(cell["value"], json!("Design"), "{cell}");
}

/// The cell `name` of shape `id` of page 1, as `sheet.cell` gives it.
fn page_cell(s: &mut Session, id: u64, name: &str) -> Value {
    run(s, "sheet.cell", json!({"page": 1, "id": id, "cell": name}))["value"].clone()
}

/// The `Value` of the `User` row `row` that shape `id` of page 1 holds itself: whether its formula is `Inh`, and its text.
fn own_user_row(s: &Session, id: u32, row: &str) -> Option<(bool, String)> {
    let d = s.document().unwrap();
    let at = d.find_shape(diacraft_doc::Owner::Page(1), id)?;
    let held =
        d.shape(&at)?.sheet.section(&diacraft_doc::SectionKey::new("User", None))?.row(&diacraft_doc::RowKey::name(row))?.cells.get("Value")?.clone();
    Some((matches!(held.formula, diacraft_doc::FormulaSlot::Inherit), held.value.as_ref()?.text().to_owned()))
}

#[test]
fn containersheetref_v6_an_opened_file_reads_the_container_as_it_holds_it_and_an_edit_gives_it_its_own_row() {
    let dir = Dir::new();
    // The separator holds no `User.Title` row of its own: its master's cache is `Stage`, and the heading member's own text is `Build`.
    let path = dir.write("phased6.vsdx", &phased("Stage", None, "Build"));
    let mut s = session_at(0);
    run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(page_cell(&mut s, 20, "User.Title.Value"), json!("Stage"), "the cell the container holds: the master's cache");
    assert_eq!(page_cell(&mut s, 40, "Prop.Stage.Value"), json!("Stage"), "the lookup reads it as held");
    assert!(!s.is_dirty(), "reading changed nothing");
    // An edit of the heading's text works the cell out and gives the container its own row.
    run(&mut s, "shape.set_text", json!({"id": 21, "text": "Ship"}));
    assert_eq!(page_cell(&mut s, 20, "User.Title.Value"), json!("Ship"));
    assert_eq!(page_cell(&mut s, 40, "Prop.Stage.Value"), json!("Ship"));
    assert_eq!(own_user_row(&s, 20, "Title"), Some((true, "Ship".to_owned())), "the container holds its own row");
    let saved = dir.path("saved6.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": saved}));
    assert_eq!(
        own_user_row(&back, 20, "Title"),
        Some((true, "Ship".to_owned())),
        "the saved file holds group 20's own `User.Title` row, `F` `Inh` with `V` `Ship`"
    );
    assert_eq!(page_cell(&mut back, 40, "Prop.Stage.Value"), json!("Ship"));
}

/// A master whose `Prop.Name` is `GUARD(SHAPETEXT(TheText))` cached empty with a text of its own, an instance (10) with its own
/// text and `Prop.Name` as `F` `Inh` with no value, and one (11) with no text.
fn named_file() -> Vec<u8> {
    let master = r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/>
<Section N="Property"><Row N="Name"><Cell N="Value" V="" U="STR" F="GUARD(SHAPETEXT(TheText))"/></Row></Section><Text>Master words
</Text>"#;
    let inh = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Section N="Property"><Row N="Name"><Cell N="Value" F="Inh"/></Row></Section>"#;
    let page = format!(
        "{}{}",
        shape_with(10, r#" Type="Shape" Master="1""#, &format!("{inh}<Text>Check seat\nstock\n</Text>")),
        shape_with(11, r#" Type="Shape" Master="1""#, inh)
    );
    VsdxBuilder::new().master(MasterSpec::new(1, "Named").shapes(&shape(1, master))).page(PageSpec::new(1, "Page-1").shapes(&page)).build()
}

#[test]
fn shapetext_v5_an_opened_file_keeps_the_value_the_file_holds() {
    // By the owner's ruling of 2026-12-09: `SHAPETEXT` is no call that answers for an instance in an opened file. A cell that calls it and holds no value of its own reads its master's
    // cache, whatever the text of the instance is.
    let dir = Dir::new();
    let path = dir.write("named.vsdx", &named_file());
    let mut s = session_at(0);
    run(&mut s, "file.open", json!({"path": path}));
    for id in [10, 11] {
        let cell = run(&mut s, "sheet.cell", json!({"page": 1, "id": id, "cell": "Prop.Name.Value"}));
        assert_eq!(cell["value"], json!(""), "shape {id}: {cell}");
    }
}

#[test]
fn shapetext_v5_a_text_edit_of_an_opened_instance_works_the_cell_out_and_gives_the_instance_its_own() {
    let dir = Dir::new();
    let path = dir.write("named.vsdx", &named_file());
    let mut s = session_at(0);
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "shape.set_text", json!({"id": 11, "text": "Check seat\nstock"}));
    let cell = run(&mut s, "sheet.cell", json!({"page": 1, "id": 11, "cell": "Prop.Name.Value"}));
    assert_eq!(cell["value"], json!("Check seat\r\nstock"), "{cell}");
    let d = s.document().unwrap();
    let at = d.find_shape(diacraft_doc::Owner::Page(1), 11).unwrap();
    let held = d
        .shape(&at)
        .unwrap()
        .sheet
        .section(&diacraft_doc::SectionKey::new("Property", None))
        .and_then(|sec| sec.row(&diacraft_doc::RowKey::name("Name"))?.cells.get("Value").cloned());
    let held = held.expect("the instance holds its own `Prop.Name` after the edit");
    assert_eq!(held.value.as_ref().map(|v| v.text().to_owned()), Some("Check seat\r\nstock".to_owned()));
    // The other instance, whose text no edit changed, still holds none.
    assert_eq!(run(&mut s, "sheet.cell", json!({"page": 1, "id": 10, "cell": "Prop.Name.Value"}))["value"], json!(""));
}

#[test]
fn doclastsave_an_opened_files_instance_shows_the_files_last_save_year() {
    let core = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dcterms:modified xsi:type="dcterms:W3CDTF">2031-03-07T20:05:09Z</dcterms:modified></cp:coreProperties>"#;
    let master = r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Section N="User"><Row N="Year"><Cell N="Value" V="2016" F="YEAR(DOCLASTSAVE())"/></Row></Section>"#;
    let file = VsdxBuilder::new()
        .core(core)
        .master(MasterSpec::new(1, "Age").shapes(&shape(1, master)))
        .page(PageSpec::new(1, "Page-1").shapes(&shape_with(10, r#" Type="Shape" Master="1""#, r#"<Cell N="PinX" V="2"/>"#)))
        .build();
    let dir = Dir::new();
    let path = dir.write("age.vsdx", &file);
    let mut s = session_at(0);
    run(&mut s, "file.open", json!({"path": path}));
    let cell = run(&mut s, "sheet.cell", json!({"page": 1, "id": 10, "cell": "User.Year.Value"}));
    assert_eq!(cell["value"].as_f64(), Some(2031.0), "{cell}");
}
