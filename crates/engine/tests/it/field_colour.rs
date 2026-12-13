//! A field whose value is a colour shows the number that names the colour: 0 to 23 for the fixed palette,
//! else the `IX` of the `ColorEntry` of the drawing's `Colors` list that holds it. A colour no entry holds shows what the field showed.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, ColorEntry, Owner, Resolver, RowKey, TextPart, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::stencil_open::Dir;
use crate::{blank_session, check_session, run};

const KEY: u32 = 1;

fn constant(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

fn field(cell: &str) -> CellAddr {
    CellAddr::in_row("Field", None, RowKey::Ix(0), cell)
}

fn entry(ix: u32, rgb: &str) -> ColorEntry {
    ColorEntry { ix, rgb: Arc::from(rgb) }
}

/// A blank drawing given the colour table, the masters and, on its first page, `shapes`.
fn session_with(colors: Vec<ColorEntry>, masters: Vec<(u32, MasterBuilder)>, shapes: Vec<ShapeBuilder>) -> Session {
    let mut page = PageBuilder::new();
    for shape in shapes {
        page = page.shape(shape);
    }
    let mut built = DocBuilder::new().page(1, page);
    for (id, master) in masters {
        built = built.master(id, master);
    }
    let built = built.build();
    let mut s = blank_session();
    s.edit("test: the vectors", |d| {
        d.colors = Arc::new(colors);
        d.masters = built.masters.clone();
        let into = Arc::make_mut(d.pages.get_mut(0).unwrap());
        for shape in built.pages.get(0).unwrap().shapes.iter() {
            into.shapes.push(Arc::clone(shape));
        }
        Ok(())
    })
    .unwrap();
    s
}

/// What the shape `id` of page 1 shows, characters and fields' results in order.
fn shown(s: &Session, id: u32) -> String {
    let d = s.document().unwrap();
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    shown_parts_with(&Resolver::new(d), &at)
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn svg_text(s: &mut Session, dir: &Dir, name: &str) -> String {
    let path = dir.path(name);
    run(s, "file.export", json!({"path": path, "page": 1}));
    std::fs::read_to_string(path).unwrap()
}

/// The shape: its text is one field with `Value` formula `FillForegnd`, `Type` 0 and no `Format`, and `FillForegnd` is `fill`.
fn v5_shape(fill: &str) -> ShapeBuilder {
    ShapeBuilder::new(5)
        .cell("PinX", "2")
        .cell("PinY", "2")
        .cell("Width", "2")
        .cell("Height", "1")
        .cell("FillForegnd", fill)
        .set(field("Value"), Cell::with_formula("FillForegnd", Some(Value::from_text(fill))))
        .set(field("Type"), constant("0"))
        .text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("<missing>") }])
}

fn v5_colors() -> Vec<ColorEntry> {
    vec![entry(24, "#FFFFFF"), entry(57, "#245887")]
}

#[test]
fn field_v5_a_field_that_reads_a_colour_of_the_table_shows_its_ix() {
    let dir = Dir::new();
    let mut s = session_with(v5_colors(), vec![], vec![v5_shape("#245887")]);
    run(&mut s, "text.update_fields", json!({}));
    assert_eq!(shown(&s, 5), "57");
    let svg = svg_text(&mut s, &dir, "v5.svg");
    assert!(svg.contains(">57<") && !svg.contains("#245887</") && !svg.contains("missing"), "{svg}");
    // The cache of the cell keeps the colour: only what is shown is its number.
    let cell = run(&mut s, "sheet.cell", json!({"id": 5, "page": 1, "cell": "Fields.Value"}));
    assert!(cell.to_string().to_ascii_lowercase().contains("#245887"), "{cell}");
    check_session(&s).unwrap();
}

#[test]
fn field_v5_a_colour_of_the_fixed_palette_shows_the_palettes_number() {
    let mut s = session_with(v5_colors(), vec![], vec![v5_shape("#FF0000")]);
    run(&mut s, "text.update_fields", json!({}));
    assert_eq!(shown(&s, 5), "2");
}

#[test]
fn a_field_of_a_colour_no_entry_holds_keeps_what_it_showed() {
    let mut s = session_with(v5_colors(), vec![], vec![v5_shape("#123456")]);
    run(&mut s, "text.update_fields", json!({}));
    assert_eq!(shown(&s, 5), "<missing>", "No number names it, and the words stand");
}

#[test]
fn a_field_that_reads_a_colour_written_as_a_number_shows_the_number() {
    let mut s = session_with(v5_colors(), vec![], vec![v5_shape("57")]);
    run(&mut s, "text.update_fields", json!({}));
    assert_eq!(shown(&s, 5), "57");
}

#[test]
fn a_custom_field_that_reads_a_colour_inserted_by_a_command_shows_its_number() {
    let mut s = session_with(
        v5_colors(),
        vec![],
        vec![ShapeBuilder::new(5).cell("PinX", "2").cell("PinY", "2").cell("Width", "2").cell("Height", "1").cell("FillForegnd", "#245887")],
    );
    let added = run(&mut s, "text.insert_field", json!({"id": 5, "category": "custom", "formula": "FillForegnd"}));
    assert_eq!(added["shown"], json!("57"), "{added}");
    assert_eq!(shown(&s, 5), "57");
}

/// The master **Key**: one shape whose text is one field with the stored characters `<missing>`, a plain-number `Format` and `Type` 2.
fn key_master() -> MasterBuilder {
    let shape = ShapeBuilder::new(6)
        .cell("Width", "1")
        .cell("Height", "0.5")
        .cell("PinX", "0.5")
        .cell("PinY", "0.25")
        .set(field("Value"), Cell::with_formula("User.Swatch", Some(Value::from_text("0"))))
        .set(field("Format"), constant("0").with_unit("STR"))
        .set(field("Type"), constant("2"))
        .text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("<missing>") }]);
    MasterBuilder::new().name("Key").shape(shape)
}

/// An instance of **Key** whose own `Field` row 0 caches the colour `cached`, with the unit `unit`.
fn key_instance(id: u32, y: &str, cached: &str, unit: Option<&str>) -> ShapeBuilder {
    let value = Cell::inherited(Some(Value::from_text(cached)));
    let value = match unit {
        Some(u) => value.with_unit(u),
        None => value,
    };
    ShapeBuilder::new(id).master(KEY).cell("PinX", "2").cell("PinY", y).set(field("Value"), value)
}

/// The book files' case (what was seen): inherited fields whose instance cache is a colour of the document's table.
#[test]
fn inherited_fields_that_cache_a_colour_show_the_colour_entrys_ix() {
    let dir = Dir::new();
    let colors = vec![entry(208, "#245887"), entry(96, "#92D050"), entry(99, "#FFC000"), entry(35, "#7030A0")];
    let shapes = vec![
        key_instance(40, "8", "#245887", Some("COLOR")),
        key_instance(41, "7", "#92d050", Some("COLOR")),
        key_instance(42, "6", "#FFC000", None),
        key_instance(43, "5", "#7030A0", Some("COLOR")),
        key_instance(44, "4", "#123456", Some("COLOR")),
        key_instance(45, "3", "#000000", Some("COLOR")),
    ];
    let mut s = session_with(colors, vec![(KEY, key_master())], shapes);
    for (id, want) in [(40, "208"), (41, "96"), (42, "99"), (43, "35"), (44, "<missing>"), (45, "0")] {
        assert_eq!(shown(&s, id), want, "shape {id}");
    }
    let svg = svg_text(&mut s, &dir, "key.svg");
    for want in [">208<", ">96<", ">99<", ">35<"] {
        assert!(svg.contains(want), "{want}: {svg}");
    }
    // A save to VSDX and a reopen show the same, with no text written into the instances.
    let path = dir.path("key.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    assert_eq!(shown(&back, 40), "208");
    assert!(back.document().unwrap().pages.get(0).unwrap().shapes.iter().all(|shape| shape.text.is_none()));
    check_session(&back).unwrap();
}
