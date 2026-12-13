//! At the command entry points: the effects a built-in master declares run through `shape.run_action`, one undo step each, and nothing a file or a lock forbids changes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_doc::{CellAddr, CellEdit, CellName, Document, Resolver, RowKey, SectionKey, SheetRef, WriteOrigin};
use serde_json::{Value, json};

use super::contract_tests::{MASTER, blank, drop, run};
use super::testing::declare;
use super::{Behaviour, Bound, Dialog, Handler, Literal, Local, RowBehaviour};
use crate::Session;
use crate::draw::{Problem, require_shape};
use crate::stencil::synthetic;

/// Whether the shape holds the named row of a section, its own or its master's.
pub(super) fn has_row(s: &Session, id: u32, section: &str, name: &str) -> bool {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(require_shape(doc, 1, id).unwrap());
    let rows = Resolver::new(doc).effective_row_keys(&sheet, &SectionKey::new(section, None));
    rows.is_some_and(|rows| rows.iter().any(|row| row.key == RowKey::name(name)))
}

/// Adds the named row to a named section of the shape, and the section first when the shape has none; a row the shape already holds is left as it is.
pub(super) fn add_row(s: &mut Session, id: u32, section: &str, name: &str) {
    if has_row(s, id, section, name) {
        return;
    }
    let sections = run(s, "sheet.sections", json!({"id": id}));
    let can_add = sections["can_add"].as_array().unwrap().iter().any(|v| v == section || v["section"] == section);
    if can_add {
        run(s, "sheet.add_section", json!({"id": id, "section": section}));
    }
    run(s, "sheet.add_row", json!({"id": id, "section": section, "name": name}));
}

pub(super) fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
}

/// The names of the rows the menu shows.
pub(super) fn menu_rows(s: &mut Session, id: u32) -> Vec<String> {
    run(s, "shape.actions", json!({"id": id}))["items"].as_array().unwrap().iter().map(|i| i["row"].as_str().unwrap().to_owned()).collect()
}

const KIND: Local = Local::User("Kind");
const LEG: Local = Local::User("Leg");

fn write_then_fail(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let at = require_shape(doc, page, id)?;
    crate::draw::write_length(doc, &SheetRef::Shape(at), "Width", 5.0)?;
    Err(Problem::failed("the handler stops half way"))
}

fn grow(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let at = require_shape(doc, page, id)?;
    crate::draw::write_length(doc, &SheetRef::Shape(at), "Width", 2.0)
}

const fn row(row: &'static str, behaviour: Behaviour) -> RowBehaviour {
    RowBehaviour { row, behaviour, formula: None }
}

static ROWS: [RowBehaviour; 12] = [
    row("SetDefaultSize", Behaviour::RestoreDefaultSize),
    row("KindA", Behaviour::Choose { cell: KIND, value: Literal::Number(0.0) }),
    row("KindB", Behaviour::Choose { cell: KIND, value: Literal::Number(1.0) }),
    row("KindC", Behaviour::Choose { cell: KIND, value: Literal::Number(2.0) }),
    row("HideText", Behaviour::Toggle { cell: Local::User("Hidden") }),
    row("Next", Behaviour::Step { cell: LEG, by: 1, low: 1, high: Bound::Cell(Local::User("Legs")), wrap: false }),
    row("Around", Behaviour::Step { cell: LEG, by: 1, low: 1, high: Bound::Fixed(3), wrap: true }),
    row("Arrows", Behaviour::Open(Dialog::LineEnds)),
    row("Details", Behaviour::Open(Dialog::ShapeData(&["Owner"]))),
    row("Half", Behaviour::Run(Handler { key: "half", word: "half", run: write_then_fail })),
    row("Grow", Behaviour::Run(Handler { key: "grow", word: "grow", run: grow })),
    RowBehaviour {
        row: "Marked",
        behaviour: Behaviour::Choose { cell: KIND, value: Literal::Number(2.0) },
        formula: Some("SETF(GETREF(User.Kind),2)"),
    },
];

/// A session with a dropped shape that holds every row of [`ROWS`] and the cells they read; the declaration lasts as long as the guards.
fn shape_with_rows(s: &mut Session) -> u32 {
    let id = drop(s, MASTER, 4.0, 5.0);
    for (name, value) in [("Kind", "0"), ("Hidden", "0"), ("Leg", "1"), ("Legs", "3"), ("DefaultWidth", "1 in"), ("DefaultHeight", "0.75 in")] {
        add_row(s, id, "User", name);
        set(s, id, &format!("User.{name}.Value"), value);
    }
    for r in &ROWS {
        add_row(s, id, "Actions", r.row);
        set(s, id, &format!("Actions.{}.Menu", r.row), r.row);
    }
    id
}

fn item(s: &mut Session, id: u32, row: &str) -> Value {
    run(s, "shape.actions", json!({"id": id}))["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["row"] == row)
        .cloned()
        .unwrap_or_else(|| panic!("{row} is not on the menu"))
}

fn choose(s: &mut Session, id: u32, row: &str) -> Value {
    run(s, "shape.run_action", json!({"id": id, "row": row}))
}

fn refused(s: &mut Session, id: u32, row: &str) -> String {
    let before = state(s);
    let error = s.execute("shape.run_action", &json!({"id": id, "row": row})).unwrap_err().to_string();
    assert_eq!(state(s), before, "a refusal changes nothing: {error}");
    error
}

/// Takes the `Checked` cell out of a menu row: the ShapeSheet command writes one into a row it adds, and a built-in master's row holds none unless its catalogue says so.
fn without_checked(s: &mut Session, id: u32, row: &str) {
    s.edit("take a cell out", |doc| {
        let at = require_shape(doc, 1, id).unwrap();
        let shape = crate::draw::shape_mut(doc, 1, &at.path).unwrap();
        let section = std::sync::Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new("Actions", None)).unwrap();
        for held in section.rows.iter_mut().filter(|held| held.name.as_deref() == Some(row)) {
            assert!(std::sync::Arc::make_mut(held).cells.remove(&CellName::new("Checked")).is_some(), "the added row held the cell");
        }
        Ok(())
    })
    .unwrap();
}

/// Writes a protection cell of a shape that holds none yet, which the ShapeSheet command does not list.
fn lock(s: &mut Session, id: u32, cell: &str, value: &str) {
    s.edit("set a lock", |doc| {
        let sheet = SheetRef::Shape(require_shape(doc, 1, id).unwrap());
        doc.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(diacraft_doc::Value::from_text(value)), WriteOrigin::Drawing).unwrap();
        Ok(())
    })
    .unwrap();
}

/// What a refusal or a no-change must leave alone: the history, the revision and every cell of the first page's shapes.
fn state(s: &Session) -> (usize, u64, String) {
    let doc = s.document().unwrap();
    (s.history().unwrap().undo_len(), s.revision(), format!("{:?}", doc.pages.get(0).unwrap().shapes.iter().collect::<Vec<_>>()))
}

pub(super) fn value(s: &Session, id: u32, cell: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(require_shape(doc, 1, id).unwrap());
    let addr: CellAddr = diacraft_calc::cell_address(cell).unwrap();
    let res = Resolver::new(doc);
    let found = res.resolve(&sheet, &addr).unwrap();
    crate::draw::worked::Worked::new(doc).number_of(&sheet, &addr, &found).unwrap()
}

fn size(s: &Session, id: u32) -> (f64, f64, f64, f64) {
    let f = crate::draw::shape_frame(s.document().unwrap(), 1, id).unwrap();
    (f.width, f.height, f.pin_x, f.pin_y)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn a_declared_row_is_on_the_menu_enabled_with_its_word() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    for (row, word) in [
        ("SetDefaultSize", "restore_default_size"),
        ("KindA", "choose"),
        ("HideText", "toggle"),
        ("Next", "step"),
        ("Arrows", "line_ends"),
        ("Details", "ask_shape_data"),
        ("Grow", "grow"),
    ] {
        let found = item(&mut s, id, row);
        assert_eq!(found["enabled"], true, "{found}");
        assert_eq!(found["effect"], word, "{found}");
        assert!(found["why"].is_null());
    }
    // A row that holds a `Checked` cell says what the cell says; one that holds none is checked while its cell holds its value.
    assert_eq!(item(&mut s, id, "KindA")["checked"], false);
    without_checked(&mut s, id, "KindA");
    without_checked(&mut s, id, "KindB");
    assert_eq!(item(&mut s, id, "KindA")["checked"], true, "the current choice is checked where the row holds no Checked cell");
    assert_eq!(item(&mut s, id, "KindB")["checked"], false);
    assert_eq!(choose(&mut s, id, "KindB")["changed"], true);
    assert_eq!(item(&mut s, id, "KindA")["checked"], false);
    assert_eq!(item(&mut s, id, "KindB")["checked"], true, "the check follows the cell, and no cell is made for it");
}

#[test]
fn a_choice_writes_its_cell_moves_the_check_and_is_one_undo_step() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    // A constant Checked cell follows the choice; a formula one is left as it is.
    set(&mut s, id, "Actions.KindA.Checked", "1");
    set(&mut s, id, "Actions.KindB.Checked", "0");
    set(&mut s, id, "Actions.KindC.Checked", "User.Kind=2");
    let steps = s.history().unwrap().undo_len();
    let answer = choose(&mut s, id, "KindB");
    assert_eq!(answer["effect"], "choose");
    assert_eq!(answer["changed"], true);
    assert_eq!(value(&s, id, "User.Kind.Value"), 1.0);
    assert_eq!(value(&s, id, "Actions.KindA.Checked"), 0.0);
    assert_eq!(value(&s, id, "Actions.KindB.Checked"), 1.0);
    assert_eq!(item(&mut s, id, "KindB")["checked"], true);
    assert_eq!(item(&mut s, id, "KindA")["checked"], false);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step for the cell and the checks");
    // The same choice again changes nothing and records no step.
    let before = state(&s);
    assert_eq!(choose(&mut s, id, "KindB")["changed"], false);
    assert_eq!(state(&s), before);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(value(&s, id, "User.Kind.Value"), 0.0);
    assert_eq!(value(&s, id, "Actions.KindA.Checked"), 1.0);
    // The formula Checked follows its own formula.
    choose(&mut s, id, "KindC");
    assert_eq!(item(&mut s, id, "KindC")["checked"], true);
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(require_shape(doc, 1, id).unwrap());
    let addr = diacraft_calc::cell_address("Actions.KindC.Checked").unwrap();
    let kept = Resolver::new(doc).resolve(&sheet, &addr).unwrap().formula.cell.unwrap().formula.text().map(str::to_owned);
    assert_eq!(kept.as_deref(), Some("User.Kind=2"), "the formula is preserved");
}

#[test]
fn a_toggle_turns_its_cell_over_and_back() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    set(&mut s, id, "Actions.HideText.Checked", "0");
    assert_eq!(choose(&mut s, id, "HideText")["changed"], true);
    assert_eq!(value(&s, id, "User.Hidden.Value"), 1.0);
    assert_eq!(item(&mut s, id, "HideText")["checked"], true);
    choose(&mut s, id, "HideText");
    assert_eq!(value(&s, id, "User.Hidden.Value"), 0.0);
    assert_eq!(item(&mut s, id, "HideText")["checked"], false);
}

#[test]
fn a_step_stays_in_its_bounds_and_takes_no_unbounded_value_from_a_file() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    choose(&mut s, id, "Next");
    choose(&mut s, id, "Next");
    assert_eq!(value(&s, id, "User.Leg.Value"), 3.0);
    let before = state(&s);
    assert_eq!(choose(&mut s, id, "Next")["changed"], false, "at the end, with no wrap");
    assert_eq!(state(&s), before);
    assert_eq!(choose(&mut s, id, "Around")["changed"], true);
    assert_eq!(value(&s, id, "User.Leg.Value"), 1.0, "wraps");
    // A hostile bound is held to the cap, and a hostile current value is brought inside it.
    set(&mut s, id, "User.Legs.Value", "1E300");
    set(&mut s, id, "User.Leg.Value", "1E200");
    choose(&mut s, id, "Next");
    assert_eq!(value(&s, id, "User.Leg.Value"), f64::from(super::MAX_STEP));
    set(&mut s, id, "User.Legs.Value", "\"many\"");
    assert!(refused(&mut s, id, "Next").contains("User.Legs"));
    set(&mut s, id, "User.Legs.Value", "0");
    assert!(refused(&mut s, id, "Next").contains("User.Legs"), "an upper end below the lower one");
}

#[test]
fn a_dialog_row_writes_nothing_and_says_what_a_window_would_open() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    let before = state(&s);
    let answer = choose(&mut s, id, "Arrows");
    assert_eq!(answer["opens"], "line_ends");
    let answer = choose(&mut s, id, "Details");
    assert_eq!(answer["opens"], "ask_shape_data");
    assert_eq!(answer["rows"], json!(["Owner"]));
    assert_eq!(state(&s), before);
}

#[test]
fn a_handler_runs_in_one_step_and_a_failed_one_leaves_nothing() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    assert!(refused(&mut s, id, "Half").contains("half way"));
    let steps = s.history().unwrap().undo_len();
    assert_eq!(choose(&mut s, id, "Grow")["changed"], true);
    assert!(near(size(&s, id).0, 2.0));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(choose(&mut s, id, "Grow")["changed"], false);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
}

#[test]
fn set_to_default_size_restores_the_size_about_the_pin_in_one_step() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    run(&mut s, "shape.resize", json!({"id": id, "x": 3.0, "y": 4.0, "width": 1.234, "height": 0.9}));
    let widened = size(&s, id);
    let steps = s.history().unwrap().undo_len();
    let answer = choose(&mut s, id, "SetDefaultSize");
    assert_eq!(answer["effect"], "restore_default_size");
    assert_eq!(answer["changed"], true);
    let restored = size(&s, id);
    assert!(near(restored.0, 1.0) && near(restored.1, 0.75), "{restored:?}");
    assert!(near(restored.2, widened.2) && near(restored.3, widened.3), "the pin stays: {widened:?} {restored:?}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(item(&mut s, id, "SetDefaultSize")["enabled"], true, "the row says when it shows; the effect hides nothing");
    run(&mut s, "edit.undo", json!({}));
    assert!(near(size(&s, id).0, 1.234));
}

#[test]
fn set_to_default_size_at_the_default_size_is_no_step() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    let before = state(&s);
    assert_eq!(choose(&mut s, id, "SetDefaultSize")["changed"], false);
    assert_eq!(state(&s), before);
}

#[test]
fn set_to_default_size_keeps_a_rotated_shape_about_its_pin() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    run(&mut s, "shape.rotate", json!({"ids": [id], "by": 30}));
    run(&mut s, "shape.resize", json!({"id": id, "x": 3.0, "y": 4.0, "width": 2.0, "height": 1.5}));
    let widened = size(&s, id);
    choose(&mut s, id, "SetDefaultSize");
    let restored = size(&s, id);
    assert!(near(restored.0, 1.0) && near(restored.1, 0.75));
    assert!(near(restored.2, widened.2) && near(restored.3, widened.3), "{widened:?} {restored:?}");
}

#[test]
fn set_to_default_size_refuses_locks_guards_and_hostile_defaults() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    run(&mut s, "shape.resize", json!({"id": id, "x": 3.0, "y": 4.0, "width": 2.0, "height": 1.0}));
    for (cell, on, off, word) in
        [("LockWidth", "1", "0", "LockWidth"), ("LockHeight", "1", "0", "LockHeight"), ("LockAspect", "1", "0", "LockAspect")]
    {
        lock(&mut s, id, cell, on);
        assert!(refused(&mut s, id, "SetDefaultSize").contains(word));
        lock(&mut s, id, cell, off);
    }
    // The second of the two sizes is guarded: the first is not written either.
    set(&mut s, id, "Height", "GUARD(1 in)");
    assert!(refused(&mut s, id, "SetDefaultSize").contains("GUARD"));
    set_forced(&mut s, id, "Height", "1 in");
    for (value, word) in [("0", "more than 0"), ("-1 in", "more than 0"), ("1E300", "User.DefaultWidth"), ("\"wide\"", "User.DefaultWidth")] {
        set(&mut s, id, "User.DefaultWidth.Value", value);
        assert!(refused(&mut s, id, "SetDefaultSize").contains(word), "{value}");
    }
    run(&mut s, "sheet.delete_row", json!({"id": id, "section": "User", "row": "DefaultWidth"}));
    assert!(refused(&mut s, id, "SetDefaultSize").contains("User.DefaultWidth"));
}

fn set_forced(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula, "force": true}));
}

#[test]
fn a_guarded_cell_or_a_missing_one_refuses_the_whole_edit() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    // The check of the second row is guarded: the choice writes the cell first and is refused whole.
    set(&mut s, id, "Actions.KindA.Checked", "1");
    set(&mut s, id, "Actions.KindB.Checked", "0");
    set(&mut s, id, "User.Kind.Value", "GUARD(0)");
    assert!(refused(&mut s, id, "KindB").contains("GUARD"));
    set_forced(&mut s, id, "User.Kind.Value", "0");
    assert!(near(value(&s, id, "Actions.KindA.Checked"), 1.0));
    run(&mut s, "sheet.delete_row", json!({"id": id, "section": "User", "row": "Hidden"}));
    assert!(refused(&mut s, id, "HideText").contains("User.Hidden"));
}

#[test]
fn a_rows_own_formula_keeps_a_declaration_from_running() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    // The formula the declaration writes runs it (and is not worked out).
    set(&mut s, id, "Actions.Marked.Action", "SETF(GETREF(User.Kind),2)");
    assert_eq!(choose(&mut s, id, "Marked")["changed"], true);
    assert_eq!(value(&s, id, "User.Kind.Value"), 2.0);
    // Any other formula is the file's: refused in words, nothing changes.
    for foreign in ["SETF(GETREF(User.Kind),7)", "SETF(GETREF(Width),9)", "RUNADDON(\"x\")", "DOCMD(64999)"] {
        set(&mut s, id, "Actions.KindA.Action", foreign);
        let shown = item(&mut s, id, "KindA");
        assert_eq!(shown["enabled"], false, "{shown}");
        assert!(refused(&mut s, id, "KindA").contains("cannot be chosen"), "{foreign}");
    }
    // A command DiaCraft knows runs as the row says it, and the declaration does not.
    set(&mut s, id, "Actions.KindA.Action", "DOCMD(1058)");
    assert_eq!(choose(&mut s, id, "KindA")["effect"], "flip_horizontal");
    assert_eq!(value(&s, id, "User.Kind.Value"), 2.0);
}

#[test]
fn hidden_disabled_and_read_only_rows_are_refused() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    set(&mut s, id, "Actions.KindB.Invisible", "1");
    assert!(!menu_rows(&mut s, id).contains(&"KindB".to_owned()));
    assert!(refused(&mut s, id, "KindB").contains("not on the shape's menu"));
    for cell in ["Disabled", "ReadOnly"] {
        set(&mut s, id, &format!("Actions.KindC.{cell}"), "1");
        assert_eq!(item(&mut s, id, "KindC")["enabled"], false);
        assert!(refused(&mut s, id, "KindC").contains("cannot be chosen"));
        set(&mut s, id, &format!("Actions.KindC.{cell}"), "0");
    }
}

#[test]
fn a_shape_that_is_no_instance_runs_no_declaration() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = drop(&mut s, "rectangle", 4.0, 5.0);
    add_row(&mut s, id, "Actions", "SetDefaultSize");
    set(&mut s, id, "Actions.SetDefaultSize.Menu", "Set to Default Size");
    let shown = item(&mut s, id, "SetDefaultSize");
    assert_eq!(shown["enabled"], false);
    assert!(refused(&mut s, id, "SetDefaultSize").contains("not yet known"));
}

#[test]
fn a_shape_on_a_locked_layer_is_refused() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    run(&mut s, "layer.add", json!({"page": 1, "name": "Kept"}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [id], "layers": ["Kept"]}));
    run(&mut s, "layer.set", json!({"page": 1, "layer": "Kept", "lock": true}));
    assert!(refused(&mut s, id, "KindB").contains("Kept"));
}

#[test]
fn a_declared_effect_survives_the_saves_that_keep_masters() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    for extension in ["diacraft", "vsdx", "odg"] {
        let mut s = blank();
        let id = shape_with_rows(&mut s);
        let dir = std::env::temp_dir().join(format!("diacraft-actions-{}-{extension}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("shapes.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path": path.to_str().unwrap()}));
        let shown = item(&mut again, id, "KindB");
        assert_eq!(shown["enabled"], true, "{extension}: {shown}");
        assert_eq!(choose(&mut again, id, "KindB")["changed"], true, "{extension}");
        assert_eq!(value(&again, id, "User.Kind.Value"), 1.0, "{extension}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

fn restore(s: &mut Session, id: u32) -> Result<Value, String> {
    s.execute("shape.restore_default_size", &json!({"id": id})).map_err(|e| e.to_string())
}

#[test]
fn the_direct_command_restores_a_hidden_rows_size_in_one_step_and_none_at_the_default() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    set(&mut s, id, "Actions.SetDefaultSize.Invisible", "1");
    run(&mut s, "shape.resize", json!({"id": id, "x": 3.0, "y": 4.0, "width": 1.234, "height": 0.75}));
    assert!(refused(&mut s, id, "SetDefaultSize").contains("not on the shape's menu"), "the menu keeps its refusal");
    let widened = size(&s, id);
    let steps = s.history().unwrap().undo_len();
    let answer = restore(&mut s, id).unwrap();
    assert_eq!(answer["effect"], "restore_default_size");
    assert_eq!(answer["changed"], true);
    assert!(answer.get("opens").is_none());
    let back = size(&s, id);
    assert!(near(back.0, 1.0) && near(back.1, 0.75) && near(back.2, widened.2) && near(back.3, widened.3), "{back:?}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    let before = state(&s);
    assert_eq!(restore(&mut s, id).unwrap()["changed"], false);
    assert_eq!(state(&s), before);
}

#[test]
fn the_direct_command_keeps_a_rows_stored_state_and_asks_for_a_declaring_master() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    let id = shape_with_rows(&mut s);
    run(&mut s, "shape.resize", json!({"id": id, "x": 3.0, "y": 4.0, "width": 2.0, "height": 1.0}));
    for (cell, on, off) in [("Disabled", "1", "0"), ("ReadOnly", "1", "0"), ("Action", "RUNADDON(\"x\")", "0"), ("Action", "DOCMD(1058)", "0")] {
        set(&mut s, id, &format!("Actions.SetDefaultSize.{cell}"), on);
        let before = state(&s);
        assert!(restore(&mut s, id).unwrap_err().contains("cannot be chosen"), "{cell} {on}");
        assert_eq!(state(&s), before);
        set(&mut s, id, &format!("Actions.SetDefaultSize.{cell}"), off);
    }
    lock(&mut s, id, "LockWidth", "1");
    let before = state(&s);
    assert!(restore(&mut s, id).unwrap_err().contains("LockWidth"));
    assert_eq!(state(&s), before);
    let plain = drop(&mut s, "rectangle", 7.0, 3.0);
    assert!(restore(&mut s, plain).unwrap_err().contains("no default size"));
}

/// On a scaled page a constant default size follows the factor the drop wrote, and a second run doubles nothing.
#[test]
fn set_to_default_size_follows_the_drop_scale_of_a_scaled_page() {
    let _catalogue = synthetic::install();
    let _declared = declare(MASTER, &ROWS, None);
    let mut s = blank();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "in", "drawing": 100, "drawing_unit": "in"}));
    let id = shape_with_rows(&mut s);
    let dropped = size(&s, id);
    assert!(dropped.0 > 50.0, "the drop is beyond the range of eight: {dropped:?}");
    run(&mut s, "shape.resize", json!({"id": id, "x": 1.0, "y": 1.0, "width": 3.0, "height": 2.0}));
    assert_eq!(restore(&mut s, id).unwrap()["changed"], true);
    let back = size(&s, id);
    assert!((back.0 - dropped.0).abs() < 1e-6 && (back.1 - dropped.1).abs() < 1e-6, "{dropped:?} {back:?}");
    assert_eq!(restore(&mut s, id).unwrap()["changed"], false);
}
