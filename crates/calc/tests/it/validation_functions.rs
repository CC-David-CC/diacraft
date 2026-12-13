//! The twelve validation functions on a small drawing, and that they are unknown functions
//! everywhere but in a validation evaluation.
//!
//! The page (ID 1): shape 1 `S` and shape 2 `P` (two-dimensional), connector 3 glued from `S` (begin) to `P` (end), connector 4 glued at its begin to `P` with its end free, shape 5 a
//! container of 1 and 2, shape 6 a callout of 1, shape 7 a list of 1. `S` is on the layer `Flowchart`.

use diacraft_calc::{Budget, CellError, EvalOptions, EvalResult, Value, evaluate_text, evaluate_text_with};
use diacraft_doc::{CellAddr, CellEdit, Connect, Document, Owner, RowKey, SheetRef, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use crate::relationships;

fn connector(id: u32) -> ShapeBuilder {
    ShapeBuilder::new(id).cell("BeginX", "1").cell("BeginY", "1").cell("EndX", "2").cell("EndY", "1")
}

fn user(s: ShapeBuilder, row: &str, value: &str) -> ShapeBuilder {
    s.row_cell("User", None, RowKey::name(row), "Value", value)
}

fn glue(from: u32, end: &str, to: u32) -> Connect {
    Connect { from_sheet: from, from_cell: Some(end.into()), to_sheet: to, to_cell: Some("PinX".into()), ..Connect::default() }
}

fn drawing() -> Document {
    let mut doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new()
                .name("P1")
                .shape(ShapeBuilder::new(1).formula("Relationships", &relationships(&[(3, &[6]), (4, &[5])]), "0").cell("LayerMember", "0"))
                .shape(ShapeBuilder::new(2))
                .shape(connector(3))
                .shape(connector(4).cell("EndX", "9"))
                .shape(user(ShapeBuilder::new(5), "msvStructureType", "Container").formula("Relationships", &relationships(&[(1, &[1, 2])]), "0"))
                .shape(user(ShapeBuilder::new(6), "msvStructureType", "Callout").formula("Relationships", &relationships(&[(6, &[1])]), "0"))
                .shape(user(ShapeBuilder::new(7), "msvStructureType", "List").formula("Relationships", &relationships(&[(2, &[1])]), "0")),
        )
        .build();
    let mut page = (**doc.pages.iter().next().unwrap()).clone();
    page.connects.push(glue(3, "BeginX", 1));
    page.connects.push(glue(3, "EndX", 2));
    page.connects.push(glue(4, "BeginX", 2));
    doc.pages = doc.pages.iter().map(|_| std::sync::Arc::new(page.clone())).collect();
    let layer =
        |cell: &str, value: &str| (CellAddr::in_row("Layer", None, RowKey::Ix(0), cell), CellEdit::Value(diacraft_doc::Value::from_text(value)));
    for (addr, edit) in [layer("Name", "Flowchart"), layer("NameUniv", "Flowchart")] {
        doc.write_cell(&SheetRef::Page(1), &addr, edit, WriteOrigin::AutomationForce).unwrap();
    }
    doc
}

fn shape(doc: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap())
}

fn validating() -> EvalOptions {
    EvalOptions { validation: true, ..EvalOptions::default() }
}

fn on(doc: &Document, sheet: &SheetRef, text: &str) -> Value {
    match evaluate_text_with(doc, sheet, None, text, &validating(), &Budget::default()).result {
        EvalResult::Value(v) => v,
        other => panic!("{text}: {other:?}"),
    }
}

fn number(v: &Value) -> f64 {
    match v {
        Value::Number(q) => q.stored,
        other => panic!("not a number: {other:?}"),
    }
}

fn count(doc: &Document, id: u32, set: &str) -> f64 {
    number(&on(doc, &shape(doc, id), &format!("AGGCOUNT({set})")))
}

#[test]
fn role_is_0_for_an_element_1_for_a_connector_2_for_a_container_or_list_and_4_for_a_callout() {
    let doc = drawing();
    for (id, role) in [(1, 0.0), (2, 0.0), (3, 1.0), (4, 1.0), (5, 2.0), (6, 4.0), (7, 2.0)] {
        assert_eq!(number(&on(&doc, &shape(&doc, id), "ROLE()")), role, "shape {id}");
    }
    assert_eq!(on(&doc, &SheetRef::Page(1), "ROLE()"), Value::Error(CellError::Ref), "a page has no role");
    assert_eq!(on(&doc, &SheetRef::Document, "ROLE()"), Value::Error(CellError::Ref), "the document has none");
}

#[test]
fn a_connector_glued_at_both_ends_one_end_and_none_says_so_by_the_two_dimensional_shapes_it_holds() {
    let doc = drawing();
    // The connector rule: a connector with exactly one two-dimensional shape at each end.
    assert_eq!((count(&doc, 3, "GLUEDSHAPES(4)"), count(&doc, 3, "GLUEDSHAPES(5)")), (1.0, 1.0));
    assert_eq!((count(&doc, 4, "GLUEDSHAPES(4)"), count(&doc, 4, "GLUEDSHAPES(5)")), (1.0, 0.0), "the end of connector 4 is free");
    assert_eq!(count(&doc, 3, "GLUEDSHAPES(3)"), 2.0);
    assert_eq!(count(&doc, 4, "GLUEDSHAPES(3)"), 1.0);
    // The shape at the begin of connector 3 is S (ID 1).
    assert_eq!(count(&doc, 3, "FILTERSET(GLUEDSHAPES(4),\"ID()=1\")"), 1.0);
}

#[test]
fn a_shape_holds_the_connectors_glued_to_it_by_the_end_that_is_glued() {
    let doc = drawing();
    // S: connector 3 begins at S, so it is outgoing; none ends at S.
    assert_eq!((count(&doc, 1, "GLUEDSHAPES(0)"), count(&doc, 1, "GLUEDSHAPES(1)"), count(&doc, 1, "GLUEDSHAPES(2)")), (1.0, 0.0, 1.0));
    // P: connector 3 ends at P (incoming) and connector 4 begins at P (outgoing).
    assert_eq!((count(&doc, 2, "GLUEDSHAPES(0)"), count(&doc, 2, "GLUEDSHAPES(1)"), count(&doc, 2, "GLUEDSHAPES(2)")), (2.0, 1.0, 1.0));
    // A two-dimensional shape is glued to no two-dimensional shape.
    assert_eq!(count(&doc, 2, "GLUEDSHAPES(3)"), 0.0);
}

#[test]
fn connected_shapes_leave_out_the_connectors_and_the_shape_itself() {
    let doc = drawing();
    // S has an outgoing connection (to P) and no incoming one; P an incoming one (from S) and a connector that leads nowhere.
    assert_eq!((count(&doc, 1, "CONNECTEDSHAPES(0)"), count(&doc, 1, "CONNECTEDSHAPES(1)"), count(&doc, 1, "CONNECTEDSHAPES(2)")), (1.0, 0.0, 1.0));
    assert_eq!((count(&doc, 2, "CONNECTEDSHAPES(0)"), count(&doc, 2, "CONNECTEDSHAPES(1)"), count(&doc, 2, "CONNECTEDSHAPES(2)")), (1.0, 1.0, 0.0));
    assert_eq!(count(&doc, 2, "FILTERSET(CONNECTEDSHAPES(1),\"ID()=1\")"), 1.0, "P is connected from S");
}

#[test]
fn containers_lists_callouts_and_the_containers_a_shape_is_in() {
    let doc = drawing();
    assert_eq!(count(&doc, 5, "CONTAINERMEMBERS()"), 2.0);
    assert_eq!(count(&doc, 7, "LISTMEMBERS()"), 1.0);
    assert_eq!(count(&doc, 7, "CONTAINERMEMBERS()"), 1.0, "a list's members are a container's too");
    assert_eq!(count(&doc, 1, "CALLOUTS()"), 1.0);
    assert_eq!(count(&doc, 1, "PARENTCONTAINERS()"), 1.0);
    assert_eq!(count(&doc, 2, "PARENTCONTAINERS()"), 0.0);
    assert_eq!(count(&doc, 1, "ONBOUNDARYOF()"), 0.0);
}

#[test]
fn the_shapes_of_a_page_are_the_top_level_ones_of_the_targets_page() {
    let doc = drawing();
    assert_eq!(number(&on(&doc, &SheetRef::Page(1), "AGGCOUNT(SHAPESONPAGE())")), 7.0);
    assert_eq!(count(&doc, 3, "SHAPESONPAGE()"), 7.0);
    assert_eq!(on(&doc, &SheetRef::Document, "AGGCOUNT(SHAPESONPAGE())"), Value::Error(CellError::Ref));
}

#[test]
fn filterset_keeps_the_members_for_which_its_text_is_true_in_their_own_sheet() {
    let doc = drawing();
    assert_eq!(number(&on(&doc, &SheetRef::Page(1), "AGGCOUNT(FILTERSET(SHAPESONPAGE(),\"ROLE()=1\"))")), 2.0);
    assert_eq!(number(&on(&doc, &SheetRef::Page(1), "AGGCOUNT(FILTERSET(SHAPESONPAGE(),\"HASCATEGORY(\"\"Nothing\"\")\"))")), 0.0);
    // A text that cannot be worked out leaves its member out.
    assert_eq!(number(&on(&doc, &SheetRef::Page(1), "AGGCOUNT(FILTERSET(SHAPESONPAGE(),\"1+\"))")), 0.0);
}

#[test]
fn a_shape_is_on_a_layer_by_its_layer_member_list_and_a_page_has_the_layer_by_its_table() {
    let doc = drawing();
    let flow = |id: u32| on(&doc, &shape(&doc, id), "ONLAYER(\"Flowchart\")");
    assert_eq!((flow(1), flow(2)), (Value::Bool(true), Value::Bool(false)));
    assert_eq!(on(&doc, &shape(&doc, 1), "ONLAYER(\"flowchart\")"), Value::Bool(true), "without regard to letter case");
    assert_eq!(on(&doc, &shape(&doc, 1), "ONLAYER(\"Other\")"), Value::Bool(false));
    assert_eq!(on(&doc, &SheetRef::Page(1), "ONLAYER(\"Flowchart\")"), Value::Bool(true));
    assert_eq!(on(&doc, &SheetRef::Document, "ONLAYER(\"Flowchart\")"), Value::Error(CellError::Ref));
}

#[test]
fn a_set_is_taken_by_aggcount_and_filterset_only() {
    let doc = drawing();
    let page = SheetRef::Page(1);
    assert_eq!(on(&doc, &page, "AGGCOUNT(3)"), Value::Error(CellError::Value));
    assert_eq!(on(&doc, &page, "AGGCOUNT(\"x\")"), Value::Error(CellError::Value));
    assert_eq!(on(&doc, &page, "FILTERSET(4,\"TRUE\")"), Value::Error(CellError::Value));
    assert_eq!(on(&doc, &shape(&doc, 3), "GLUEDSHAPES(9)"), Value::Error(CellError::Value), "a direction from 0 to 5");
    assert_eq!(on(&doc, &shape(&doc, 3), "GLUEDSHAPES(1.5)"), Value::Error(CellError::Value));
    assert_eq!(on(&doc, &shape(&doc, 1), "CONNECTEDSHAPES(3)"), Value::Error(CellError::Value), "a direction from 0 to 2");
    // A set is no number, no text and no Boolean.
    assert_eq!(on(&doc, &shape(&doc, 1), "GLUEDSHAPES(0)+1"), Value::Error(CellError::Value));
}

#[test]
fn outside_a_validation_evaluation_each_is_an_unknown_function() {
    let doc = drawing();
    for call in [
        "ROLE()",
        "ONLAYER(\"Flowchart\")",
        "GLUEDSHAPES(0)",
        "CONNECTEDSHAPES(0)",
        "CONTAINERMEMBERS()",
        "LISTMEMBERS()",
        "CALLOUTS()",
        "PARENTCONTAINERS()",
        "ONBOUNDARYOF()",
        "SHAPESONPAGE()",
        "AGGCOUNT(1)",
        "FILTERSET(1,\"TRUE\")",
    ] {
        let name = call.split('(').next().unwrap();
        match evaluate_text(&doc, &shape(&doc, 1), None, call, &Budget::default()).result {
            EvalResult::Value(Value::Unsupported(n)) => assert_eq!(&*n, name, "{call}"),
            other => panic!("{call}: {other:?}"),
        }
    }
}

#[test]
fn a_filter_that_loops_through_nested_filtersets_ends_at_the_budget() {
    // A FILTERSET inside a FILTERSET over every shape.
    let doc = drawing();
    let quoted = |text: &str| format!("\"{}\"", text.replace('"', "\"\""));
    let level3 = "TRUE";
    let level2 = format!("AGGCOUNT(FILTERSET(SHAPESONPAGE(),{}))>0", quoted(level3));
    let level1 = format!("AGGCOUNT(FILTERSET(SHAPESONPAGE(),{}))>0", quoted(&level2));
    let nest = format!("AGGCOUNT(FILTERSET(SHAPESONPAGE(),{}))", quoted(&level1));
    let nest = nest.as_str();
    let small = evaluate_text_with(&doc, &SheetRef::Page(1), None, nest, &validating(), &Budget::with_steps(120));
    assert!(small.budget_exhausted, "{small:?}");
    // With room, a text three levels deep is worked out, or ends at the depth rule: it never runs away.
    let big = evaluate_text_with(&doc, &SheetRef::Page(1), None, nest, &validating(), &Budget::default());
    assert!(matches!(big.result, EvalResult::Value(_)), "{big:?}");
}

#[test]
fn a_property_a_shape_lacks_makes_a_filter_not_apply_and_one_it_has_raises_a_test() {
    // Filter `Prop.Cost>0` on a shape without `Prop.Cost` does not work out; with the row, a test `Prop.Cost>0` is TRUE for a positive cost.
    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new().shape(ShapeBuilder::new(1)).shape(ShapeBuilder::new(2).row_cell("Property", None, RowKey::name("Cost"), "Value", "5")),
        )
        .build();
    let without = on(&doc, &shape(&doc, 1), "Prop.Cost>0");
    assert!(matches!(without, Value::Error(_)), "{without:?}");
    assert_eq!(on(&doc, &shape(&doc, 2), "Prop.Cost>0"), Value::Bool(true));
}
