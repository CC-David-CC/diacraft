//! `Resolved::inherits_instance_cache`: **a value a shape takes from its master or a style is not its own answer** where the formula calls a function whose answer is
//! the shape's. A reader works such a cell
//! out on the shape (`needs_working_out`), as it does a cell that holds a formula and no value; `SHAPETEXT` is no such call (the owner's ruling of 2026-12-09).

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef, Value};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};

fn call(formula: &str, cached: &str) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(cached)))
}

fn x() -> CellAddr {
    CellAddr::direct("FillForegnd")
}

fn shape() -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0))
}

/// An instance of a master whose one shape holds `held` in `FillForegnd`; the instance holds `own` there.
fn doc(held: Cell, own: Option<Cell>) -> Document {
    let mut instance = ShapeBuilder::new(1).master(1);
    if let Some(own) = own {
        instance = instance.set(x(), own);
    }
    DocBuilder::new().master(1, MasterBuilder::new().shape(ShapeBuilder::new(5).set(x(), held))).page(1, PageBuilder::new().shape(instance)).build()
}

/// Whether the instance's cell is an inherited cache, and whether a reader works it out.
fn read(doc: &Document, sheet: &SheetRef) -> (bool, bool) {
    let found = Resolver::new(doc).resolve(sheet, &x()).unwrap();
    (found.inherits_instance_cache(), found.needs_working_out())
}

#[test]
fn a_cache_a_master_saved_for_one_of_the_listed_calls_is_not_the_instances() {
    for formula in [
        "THEMEVAL()",
        "themeval(\"FillColor\",RGB(1,2,3))",
        "GUARD(MSOTINT(THEMEVAL(),10))",
        "DOCLASTSAVE()",
        "CONTAINERSHEETREF(1,\"Phase\")!User.A",
    ] {
        assert_eq!(read(&doc(call(formula, "1"), None), &shape()), (true, true), "{formula}");
        // `F="Inh"` with no value of its own: the value is still the master's.
        assert_eq!(read(&doc(call(formula, "1"), Some(Cell::inherited(None))), &shape()), (true, true), "{formula}, an Inh cell with no value");
    }
}

#[test]
fn a_value_of_the_shapes_own_a_marker_another_formula_and_a_constant_stand() {
    let own = Cell::inherited(Some(Value::from_text("2")));
    assert_eq!(read(&doc(call("THEMEVAL()", "1"), Some(own)), &shape()), (false, false), "its own value");
    assert_eq!(read(&doc(call("THEMEVAL()", "Themed"), None), &shape()), (false, false), "the marker has its own reading");
    assert_eq!(read(&doc(call("GUARD(Width*0.5)", "1"), None), &shape()), (false, false), "a formula of none of them");
    // `SHAPETEXT` is not one of them (the owner's ruling of 2026-12-09): an instance's cell that calls it keeps the value its file holds.
    assert_eq!(read(&doc(call("GUARD(SHAPETEXT(TheText))", "1"), None), &shape()), (false, false), "the shape's text is no call that answers for it");
    assert_eq!(read(&doc(Cell::constant(Value::from_text("1")), None), &shape()), (false, false), "a constant");
    // A master shape's own cell is its own answer.
    let master = SheetRef::Shape(ShapeRef::top(Owner::Master(1), 0));
    assert_eq!(read(&doc(call("THEMEVAL()", "1"), None), &master), (false, false), "the sheet that holds the formula");
}

#[test]
fn a_cache_a_style_saved_is_not_the_shapes_and_a_formula_with_no_value_is_worked_out_as_before() {
    let style = StyleBuilder::new().set(x(), call("THEMEVAL()", "1"));
    let shape_on_it = ShapeBuilder::new(1).links(None, Some(1), None);
    let doc_style = DocBuilder::new().style(1, style).page(1, PageBuilder::new().shape(shape_on_it)).build();
    assert_eq!(read(&doc_style, &shape()), (true, true));
    let unsaved = doc(Cell::with_formula("1+1", None), None);
    assert_eq!(read(&unsaved, &shape()), (false, true), "no value anywhere: worked out, and no cache");
}
