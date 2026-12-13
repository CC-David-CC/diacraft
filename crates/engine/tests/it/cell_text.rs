//! A `Value` cell whose value is held as the text of its element is read as that value, and written back as it was.
//!
//! The file of the vector: a master whose `Prop.Name` is `GUARD(SHAPETEXT(TheText))` cached empty, and instances that hold `Prop.Name` as `F` `Inh`, no `V`, and the value as the
//! text of the cell's element. Every input is built in code.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::connect_walkglue::page_xml;
use crate::run;
use crate::stencil_open::Dir;

/// The master of the vector: `Prop.Name` is `GUARD(SHAPETEXT(TheText))`, cached empty; or `SHAPETEXT(TheText)`, which a person's edit may write over.
fn master(guarded: bool) -> MasterSpec {
    let formula = if guarded { "GUARD(SHAPETEXT(TheText))" } else { "SHAPETEXT(TheText)" };
    let cells = format!(
        r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/>
<Section N="Property"><Row N="Name"><Cell N="Value" V="" U="STR" F="{formula}"/></Row></Section>"#
    );
    MasterSpec::new(1, "Named").shapes(&shape(1, &cells))
}

/// An instance (`id`) whose `Prop.Name` is `F` `Inh` and holds `held` as the text of its element, with `own` as its own text.
fn instance(id: u32, held: &str, own: &str) -> String {
    let cells = format!(
        r#"<Cell N="PinX" V="{id}"/><Cell N="PinY" V="2"/><Section N="Property"><Row N="Name"><Cell N="Value" F="Inh">{held}</Cell></Row></Section><Text>{own}</Text>"#
    );
    shape_with(id, r#" Type="Shape" Master="1""#, &cells)
}

fn file(guarded: bool, instances: &[String]) -> Vec<u8> {
    VsdxBuilder::new().master(master(guarded)).page(PageSpec::new(1, "Page-1").shapes(&instances.concat())).build()
}

fn opened(dir: &Dir, name: &str, bytes: &[u8]) -> (Session, String) {
    let path = dir.write(name, bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    (s, path)
}

fn name_of(s: &mut Session, id: u32) -> String {
    let cell = run(s, "sheet.cell", json!({"page": 1, "id": id, "cell": "Prop.Name.Value"}));
    cell["value"].as_str().map(str::to_owned).unwrap_or_else(|| panic!("{cell}"))
}

fn listed(s: &mut Session, id: u32) -> String {
    let data = run(s, "shapedata.list", json!({"id": id, "page": 1}));
    let field = data["fields"].as_array().unwrap().iter().find(|f| f["row"] == json!("Name")).unwrap_or_else(|| panic!("{data}"));
    field["value"].as_str().map(str::to_owned).unwrap_or_else(|| panic!("{field}"))
}

#[test]
fn shapetext_v6_an_opened_file_reads_the_held_text_with_a_line_feed_for_each_line_end() {
    // The bytes `Seats left`, CR LF, `?`: one line feed. The same for a line feed alone and for a carriage return alone. The instance's own text is the same two lines.
    let two_lines = "Seats left\n?\n";
    let file = file(
        true,
        &[
            instance(10, "Seats left\r\n?", two_lines),
            instance(11, "Seats left\n?", two_lines),
            instance(12, "Seats left\r?", two_lines),
            instance(13, "Seats left", "Other\n"),
        ],
    );
    let dir = Dir::new();
    let (mut s, _) = opened(&dir, "named.vsdx", &file);
    for id in [10, 11, 12] {
        assert_eq!(name_of(&mut s, id), "Seats left\n?", "shape {id} in the ShapeSheet");
        assert_eq!(listed(&mut s, id), "Seats left\n?", "shape {id} in Shape Data");
    }
    // A held text of one line and an instance text that differs: the held value wins, not the instance's text.
    assert_eq!(name_of(&mut s, 13), "Seats left");
    assert_eq!(listed(&mut s, 13), "Seats left");
}

#[test]
fn a_save_writes_the_cell_as_it_was_read_with_its_text_and_no_v() {
    let dir = Dir::new();
    let (mut s, _) = opened(&dir, "named.vsdx", &file(true, &[instance(10, "Seats left\r\n?", "Own words\n")]));
    let saved = dir.path("saved.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let xml = page_xml(&saved);
    let at = xml.find(r#"<Cell N="Value""#).unwrap_or_else(|| panic!("{xml}"));
    let tag = &xml[at..at + xml[at..].find("</Cell>").unwrap()];
    assert!(tag.contains(r#"F="Inh""#) && tag.contains(">Seats left"), "{tag}");
    assert!(!tag.contains(" V="), "no V is added to a cell that had none: {tag}");
    // And it reads back as the value it was.
    let (mut again, _) = opened(&dir, "again.vsdx", &std::fs::read(&saved).unwrap());
    assert_eq!(name_of(&mut again, 10), "Seats left\n?");
}

#[test]
fn an_edit_of_the_value_is_written_once_as_v_and_the_old_text_goes() {
    let dir = Dir::new();
    let (mut s, path) = opened(&dir, "named.vsdx", &file(false, &[instance(10, "Seats left\r\n?", "Own words\n")]));
    run(&mut s, "shapedata.set", json!({"id": 10, "row": "Name", "value": "Gone"}));
    assert_eq!(name_of(&mut s, 10), "Gone");
    // A save into the file patches its tree; Save As writes the model whole. Both write `V` and no text.
    run(&mut s, "file.save", json!({}));
    let xml = page_xml(&path);
    assert!(xml.contains(r#"V="Gone""#), "{xml}");
    assert!(!xml.contains("Seats left"), "the old text is not written beside the new value: {xml}");
    let saved = dir.path("saved.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let xml = page_xml(&saved);
    assert!(xml.contains(r#"V="Gone""#) && !xml.contains("Seats left"), "{xml}");
    let (mut again, _) = opened(&dir, "again.vsdx", &std::fs::read(&saved).unwrap());
    assert_eq!(name_of(&mut again, 10), "Gone");
}

#[test]
fn a_save_with_an_edit_elsewhere_keeps_the_cell_and_its_text_as_the_file_had_them() {
    let dir = Dir::new();
    let (mut s, path) = opened(&dir, "named.vsdx", &file(true, &[instance(10, "Seats left\r\n?", "Own words\n"), instance(11, "Kept", "x\n")]));
    run(&mut s, "shape.move", json!({"ids": [11], "dx": 1.0, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    let xml = page_xml(&path);
    assert!(xml.contains(">Seats left"), "{xml}");
    assert!(!xml.contains(r#"V="Seats left"#), "{xml}");
    assert!(xml.contains(">Kept</Cell>"), "{xml}");
    assert!(!xml.contains(r#"V="Kept""#), "{xml}");
}
