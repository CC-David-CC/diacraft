//! A sketch percentage typed in the ShapeSheet: `SketchLineChange` and `SketchFillChange` are typed and shown in percent, on
//! half-percent steps from 0 to 100. The first three values are census ask 5's reading of the reference: `0.3` shows 0.5 %, `30%` shows 30 % and `0.004` shows 0 %.

use diacraft_doc::{Cell, CellAddr, CellEdit, FormulaSlot, Lookup, Owner, SheetRef, Value as Held, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::odg_build::Dir;
use crate::{blank_session, run};

const CHANGES: [&str; 2] = ["SketchLineChange", "SketchFillChange"];

/// A rectangle on page 1 of a blank drawing.
fn rectangle() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    (s, id)
}

/// `sheet.set_cell`, which the ShapeSheet window and its formula bar send for what a person types.
fn type_into(s: &mut Session, id: u32, cell: &str, text: &str) -> Value {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": text}))
}

fn read(s: &mut Session, id: u32, cell: &str) -> Value {
    run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": cell}))
}

/// The cell the shape holds itself.
fn held(s: &Session, id: u32, name: &str) -> Cell {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    match shape.sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(cell) => cell.clone(),
        other => panic!("shape {id} holds no {name}: {other:?}"),
    }
}

fn number(cell: &Cell) -> f64 {
    cell.value.as_ref().and_then(Held::number).unwrap_or_else(|| panic!("{cell:?} holds no number"))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-12
}

/// Writes a cell as a file holds it, which is not what a person types.
fn file_holds(s: &mut Session, id: u32, name: &str, cell: Cell) {
    s.edit("test: a cell as a file holds it", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        d.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Cell(cell), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

/// On a shape that holds no sketch cell yet, and on one `shape.sketch` gave its values (which hold no unit).
#[test]
fn the_three_typed_values_show_as_the_reference_shows_them() {
    for sketched in [false, true] {
        let (mut s, id) = rectangle();
        if sketched {
            run(&mut s, "shape.sketch", json!({"ids": [id], "on": true}));
        }
        for cell in CHANGES {
            for (typed, shown, share) in [("0.3", "0.5%", 0.005), ("30%", "30%", 0.3), ("0.004", "0%", 0.0)] {
                let answer = type_into(&mut s, id, cell, typed);
                assert_eq!(
                    (answer["shown"].clone(), answer["formula"].clone(), answer["unit"].clone()),
                    (json!(shown), json!(shown), json!("PER")),
                    "{cell} typed {typed}, sketched {sketched}: {answer}"
                );
                assert_eq!(read(&mut s, id, cell)["shown"], json!(shown), "{cell} typed {typed}");
                let kept = held(&s, id, cell);
                assert!(near(number(&kept), share), "{cell} typed {typed} keeps the share: {kept:?}");
                assert_eq!(kept.unit.as_deref(), Some("PER"), "{kept:?}");
                assert!(matches!(kept.formula, FormulaSlot::Absent), "a typed number is a value with no formula: {kept:?}");
            }
        }
    }
}

/// The nearest half percent, a tie going up, held to 0 to 100. A text that rounds to what the cell holds is no change.
#[test]
fn a_typed_percentage_goes_to_the_nearest_half_percent_within_its_range() {
    let (mut s, id) = rectangle();
    for (typed, shown) in
        [("0.25", "0.5%"), ("0.75", "1%"), ("12.3%", "12.5%"), ("12.2", "12%"), ("=14", "14%"), ("100", "100%"), ("150%", "100%"), ("-5", "0%")]
    {
        assert_eq!(type_into(&mut s, id, "SketchLineChange", typed)["shown"], json!(shown), "typed {typed}");
    }
    assert_eq!(type_into(&mut s, id, "SketchLineChange", "0.3")["changed"], json!(true));
    assert_eq!(type_into(&mut s, id, "SketchLineChange", "0.4")["changed"], json!(false), "0.4 % is 0.5 % too");
}

#[test]
fn a_batch_of_typed_percentages_follows_the_same_rule() {
    let (mut s, id) = rectangle();
    run(
        &mut s,
        "sheet.set_cells",
        json!({"writes": [
            {"id": id, "page": 1, "cell": "SketchLineChange", "formula": "0.3"},
            {"id": id, "page": 1, "cell": "SketchFillChange", "formula": "0.004"},
        ]}),
    );
    assert!(near(number(&held(&s, id, "SketchLineChange")), 0.005));
    assert!(near(number(&held(&s, id, "SketchFillChange")), 0.0));
}

/// A formula typed, and a value a file holds, are kept as they are: no rounding. They read as percentages the same way.
#[test]
fn a_formula_and_a_files_value_are_kept_and_shown_in_percent() {
    let (mut s, id) = rectangle();
    // A share with no unit, off the half-percent step, and one with the unit a file writes.
    file_holds(&mut s, id, "SketchLineChange", Cell::constant(Held::from_text("0.1234")));
    file_holds(&mut s, id, "SketchFillChange", Cell::constant(Held::from_text("0.14")).with_unit("PER"));
    assert_eq!(read(&mut s, id, "SketchLineChange")["shown"], json!("12.34%"));
    assert_eq!(read(&mut s, id, "SketchFillChange")["shown"], json!("14%"));
    assert!(near(number(&held(&s, id, "SketchLineChange")), 0.1234), "reading rewrites nothing");
    let answer = type_into(&mut s, id, "SketchFillChange", "=30%*0.41");
    assert_eq!((answer["formula"].clone(), answer["shown"].clone()), (json!("30%*0.41"), json!("12.3%")), "{answer}");
}

/// The rounding is for what is typed and never for what a file holds: values off a half-percent step stay as they are through a save and an open in each format DiaCraft
/// writes. (The legacy binary `.vsd` format is only read, and is older than these cells.)
#[test]
fn a_value_off_the_step_read_from_a_file_is_not_rounded() {
    let dir = Dir::new();
    let (mut s, id) = rectangle();
    let off_step = [("SketchLineChange", 0.1234, "12.34%"), ("SketchFillChange", 0.003, "0.3%")];
    file_holds(&mut s, id, "SketchLineChange", Cell::constant(Held::from_text("0.1234")));
    file_holds(&mut s, id, "SketchFillChange", Cell::constant(Held::from_text("0.003")).with_unit("PER"));
    for file in ["off.vsdx", "off.diacraft", "off.odg"] {
        let path = dir.path(file);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut open = Session::isolated();
        run(&mut open, "file.open", json!({"path": path}));
        let page = doc(&open).pages.get(0).unwrap();
        let (page, id) = (page.id, page.shapes.get(0).unwrap().id);
        for (name, share, shown) in off_step {
            let d = doc(&open);
            let shape = d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
            let Lookup::Found(kept) = shape.sheet.lookup(&CellAddr::direct(name)) else { panic!("{file}: no {name}") };
            assert!((number(kept) - share).abs() < 1.0e-9, "{file}: {name} is read as it is: {kept:?}");
            let view = run(&mut open, "sheet.cell", json!({"id": id, "page": page, "cell": name}));
            assert_eq!(view["shown"], json!(shown), "{file}: {view}");
        }
    }
}

#[test]
fn a_sketch_percentage_never_set_reads_zero_percent() {
    let (mut s, id) = rectangle();
    for cell in CHANGES {
        let view = read(&mut s, id, cell);
        assert_eq!((view["shown"].clone(), view["default"]["shown"].clone()), (json!("0%"), json!("0%")), "{cell}: {view}");
    }
}

/// `SketchAmount` is a count and not a percentage, and every other percentage cell is as it was.
#[test]
fn the_sketch_amount_and_other_percentage_cells_are_as_they_were() {
    let (mut s, id) = rectangle();
    let amount = type_into(&mut s, id, "SketchAmount", "0.3");
    assert_eq!((amount["shown"].clone(), amount["unit"].clone()), (json!("0.3000"), Value::Null), "{amount}");
    assert!(near(number(&held(&s, id, "SketchAmount")), 0.3));
    file_holds(&mut s, id, "FillForegndTrans", Cell::constant(Held::from_text("0.1")).with_unit("PER"));
    let transparency = type_into(&mut s, id, "FillForegndTrans", "0.3");
    assert_eq!(transparency["shown"], json!("0.3000%"), "{transparency}");
    assert!(near(number(&held(&s, id, "FillForegndTrans")), 0.003));
}
