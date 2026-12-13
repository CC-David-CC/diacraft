//! What a save to `.odg` may hold of the bevels and 3-D turns the shapes take from their theme, master or style sheet (`flatten/effects.rs`): **a sheet for each such shape,
//! charged by what it holds** against the memory the save has, as every other copy a save makes is, and refused in words past it. A cell that holds a text is copied whole for each shape, so a
//! small file could ask for any amount: a master with one text of 100,000 bytes and some dozens of shapes stand for it here. Every bound is of bytes held, never of time.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{Cell, CellAddr, Document, Owner, ShapeRef, SheetRef, Value};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use super::flatten::{Basis, Flat, Flattened, MAX_STEPS, Work, flatten_model, flatten_on, shown_by};
use super::save::seam::MEMORY;
use crate::Session;
use crate::formatting::{LookReader, look_eval_ctx};

/// The bytes of the one text, and the shapes that stand for the master that holds it: 40 MB, where the drawing holds 100 KB.
const TEXT: usize = 100_000;
const SHAPES: u32 = 400;

/// The memory the saves of these tests may hold: enough for the drawing and its file, and less than one sheet for each shape.
const ROOM: u64 = 30_000_000;

/// `shapes` instances of one master, a box that holds `cells`; an instance holds its place alone.
fn drawing(shapes: u32, cells: &str) -> Vec<u8> {
    let size = r#"<Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    let page: String = (0..shapes)
        .map(|k| shape_with(k + 10, r#" Master="1""#, &format!(r#"<Cell N="PinX" V="{}"/><Cell N="PinY" V="{}"/>"#, 1 + k % 8, 1 + k / 8 % 10)))
        .collect();
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Box").shapes(&shape_with(5, r#" Type="Shape""#, &format!("{size}{cells}"))))
        .page(PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&page))
        .build()
}

/// The drawing whose master holds the long text in an effect cell, with a bevel of the type `bevel` (none for `0`).
fn long_text(bevel: &str) -> Vec<u8> {
    let text = "m".repeat(TEXT);
    drawing(SHAPES, &format!(r#"<Cell N="BevelTopType" V="{bevel}"/><Cell N="BevelTopHeight" V="0.1"/><Cell N="BevelMaterialType" V="{text}"/>"#))
}

fn read(bytes: &[u8]) -> Document {
    diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).unwrap().0
}

/// The bytes of text the sheets of the shown effect cells hold.
fn text_held(flat: &Flat) -> u64 {
    flat.shown_effects.values().flat_map(|sheet| sheet.cells.iter()).filter_map(|(_, cell)| cell.value.as_ref()).map(|v| v.text().len() as u64).sum()
}

/// A session with the drawing open, from a file in a folder of its own.
fn opened(bytes: &[u8]) -> (Session, PathBuf) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("diacraft-engine-effects-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.vsdx");
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": path.to_str().unwrap() })).unwrap();
    (s, dir)
}

/// The sheets are charged with the copies of the flattening: the room that is the sum is enough, one byte less is not, and the same drawing with no bevel is saved in a room the sheets do not fit.
#[test]
fn the_effect_cells_the_shapes_show_are_charged_to_the_memory_of_the_save() {
    let before = Flattened::default();
    let flat = flatten_model(&read(&long_text("0")), &before, ROOM).expect("the drawing with no bevel");
    assert!(flat.shown_effects.is_empty(), "no shape shows a bevel");

    let doc = read(&long_text("1"));
    let mut counted = Work::new(MAX_STEPS, u64::MAX);
    let flat = flatten_on(&doc, Basis::Model, &before, &mut counted).unwrap();
    assert_eq!(flat.shown_effects.len(), SHAPES as usize, "every shape takes the bevel of its master");
    let held = text_held(&flat);
    assert!(held >= u64::from(SHAPES) * TEXT as u64, "the sheets hold the text once for each shape: {held} bytes");
    assert!(counted.charged >= held, "the sheets hold {held} bytes of text and the save was charged {} bytes", counted.charged);

    flatten_on(&doc, Basis::Model, &before, &mut Work::new(MAX_STEPS, counted.charged)).expect("the room that is the sum");
    for room in [counted.charged - 1, ROOM] {
        let refused = flatten_on(&doc, Basis::Model, &before, &mut Work::new(MAX_STEPS, room)).expect_err("more than the room");
        assert!(refused.contains("more memory than a save may"), "{refused}");
    }
}

/// A bevel of plain numbers costs a few kilobytes a shape, so a drawing a person makes is far inside the memory of a save (10,000 such shapes are some tens of megabytes of 2.9 GB).
#[test]
fn a_bevel_of_plain_numbers_costs_a_few_kilobytes_a_shape() {
    let cells = |bevel: &str| {
        let more: String = diacraft_odg::EXTRUSION_CELLS
            .iter()
            .filter(|name| !matches!(**name, "BevelTopType" | "RotationType"))
            .map(|name| format!(r#"<Cell N="{name}" V="{}"/>"#, if *name == "BevelDepthColor" { "#336699" } else { "0.0833333333333333" }))
            .collect();
        format!(r#"<Cell N="BevelTopType" V="{bevel}"/><Cell N="RotationType" V="{}"/>{more}"#, if bevel == "0" { "0" } else { "2" })
    };
    let shapes = 1_000;
    let charged = |bevel: &str| {
        let mut work = Work::new(MAX_STEPS, u64::MAX);
        let flat = flatten_on(&read(&drawing(shapes, &cells(bevel))), Basis::Model, &Flattened::default(), &mut work).unwrap();
        (flat.shown_effects.len(), work.charged)
    };
    let (none, without) = charged("0");
    let (all, with) = charged("1");
    assert_eq!((none, all), (0, shapes as usize));
    let each = with.saturating_sub(without) / u64::from(shapes);
    assert!((500..5_000).contains(&each), "{each} bytes for each shape");
}

/// **What the shapes showed when the drawing was read** (`WriteOptions::shown_effects_before`) is a second map of the same size, made for the same save: it is held to what the first left. The
/// drawing saved shows no bevel here and the one it was read as does, so the second map is the only one. A save from the model.
#[test]
fn what_the_shapes_showed_before_is_charged_to_the_memory_of_a_save_from_the_model() {
    let plain = Arc::new(read(&long_text("0")));
    let save = |bevel: &str| {
        let (s, dir) = opened(&long_text(bevel));
        MEMORY.set(Some(ROOM));
        let saved = super::save::save_model("file.save_as", &s, &plain, diacraft_odg::Variant::Drawing, Default::default());
        MEMORY.set(None);
        let _ = std::fs::remove_dir_all(dir);
        saved.map(|saved| saved.bytes.len()).map_err(|e| e.to_string())
    };
    save("0").expect("the control: no bevel before and none now");
    let refused = save("1").expect_err("a bevel on every shape before");
    assert!(refused.contains("more memory than a save may"), "{refused}");
}

/// The same for a save into an `.odg`: the drawing is saved as one, the bevel of the master is turned off, and the drawing is saved again.
#[test]
fn what_the_shapes_showed_before_is_charged_to_the_memory_of_a_save_into_an_odg() {
    let again = |bevel: &str| {
        let (mut s, dir) = opened(&long_text(bevel));
        s.execute("file.save_as", &json!({ "path": dir.join("a.odg").to_str().unwrap() })).unwrap();
        s.edit("Test edit", |doc: &mut Document| {
            let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
            let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
            for (name, value) in [("BevelTopType", "0"), ("BevelTopHeight", "0.2")] {
                Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text(value))).unwrap();
            }
            Ok(())
        })
        .unwrap();
        MEMORY.set(Some(ROOM));
        let saved = s.execute("file.save", &json!({})).map(|_| ()).map_err(|e| e.to_string());
        MEMORY.set(None);
        let _ = std::fs::remove_dir_all(dir);
        saved
    };
    again("0").expect("the control: no bevel before and none now");
    let refused = again("1").expect_err("a bevel on every shape before");
    assert!(refused.contains("more memory than a save may"), "{refused}");
}

/// The reader that works the cells out keeps an answer for each cell that follows the theme, and the walk asks none again past its shape: it lets them go, and so holds none for each shape.
#[test]
fn the_walk_keeps_no_answer_for_the_shapes_it_is_past() {
    let doc = read(&drawing(SHAPES, r#"<Cell N="BevelTopType" V="Themed" F="THEMEVAL()"/><Cell N="BevelTopHeight" V="Themed" F="THEMEVAL()"/>"#));
    let mut eval = look_eval_ctx();
    let look = LookReader::new(&doc, &mut eval);
    look.val(&SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), &CellAddr::direct("BevelTopType"));
    assert_eq!(look.answers_kept(), 1, "the reader keeps what it worked out");
    shown_by(&look, &doc, u64::MAX).unwrap();
    assert_eq!(look.answers_kept(), 0, "and the walk lets it go");
}
