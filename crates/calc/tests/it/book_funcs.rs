//! The three functions a comparison of the book example files found answering wrongly:
//! `DOCLASTSAVE()` in any cell gives the last save
//! time, or the creation time of a drawing never saved; `SHAPETEXT` gives the text the shape shows, its master's included; and a shape held by a phase
//! separator finds the separator's heading text. The inputs are built in code from the specs' vectors.

use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, commit};
use diacraft_doc::{CellAddr, DocProps, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use crate::relationships;

/// The `User` row cell `Value`.
fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// The Shape Data row cell `Value`.
fn prop(name: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(name), "Value")
}

/// Shape `path` of page 1.
fn on_page(path: &[u32]) -> SheetRef {
    let mut at = ShapeRef::top(Owner::Page(1), path[0]);
    at.path.extend_from_slice(&path[1..]);
    SheetRef::Shape(at)
}

/// What the formula of the cell works out to on its shape, with the cells it reads worked out as well.
fn worked(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> String {
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    let value = Evaluator::new(doc, &mut ctx).evaluate_worked_out(&CellAddress::new(sheet.clone(), addr.clone()));
    format!("{value:?}")
}

fn text_of(value: &str) -> String {
    format!("{:?}", Some(diacraft_calc::Value::text(value)))
}

/// The number the cell holds after a recalculation, as the resolver finds it.
fn held(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    let found = Resolver::new(doc).resolve(sheet, addr)?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn dated(mut doc: Document, created: Option<&str>, modified: Option<&str>) -> Document {
    doc.props = Arc::new(DocProps { created: created.map(Arc::from), modified: modified.map(Arc::from), ..DocProps::default() });
    doc
}

#[test]
fn doclastsave_gives_the_creation_time_of_a_drawing_never_saved() {
    // No `modified` property, and the creation time stands for it.
    let shape = ShapeBuilder::new(1).row_formula("User", None, RowKey::name("Saved"), "Value", "DOCLASTSAVE()", "0");
    let doc = dated(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build(), Some("2030-04-05T12:00:00Z"), None);
    let mut ctx = EvalCtx::default();
    let value = Evaluator::new(&doc, &mut ctx).evaluate(&CellAddress::new(on_page(&[0]), user("Saved")));
    let want = diacraft_calc::iso_to_serial("2030-04-05T12:00:00").unwrap();
    assert!(matches!(&value, diacraft_calc::Value::Number(q) if crate::close(q.stored, want) && q.unit == diacraft_units::Unit::Date), "{value:?}");
}

#[test]
fn doclastsave_v3_a_never_saved_drawing_gives_a_new_instance_the_creation_year() {
    // The master's cache is the stencil's own year, 2016; the instance holds no cell, so the recalculation gives it the drawing's.
    let master =
        MasterBuilder::new().shape(ShapeBuilder::new(1).row_formula("User", None, RowKey::name("Year"), "Value", "YEAR(DOCLASTSAVE())", "2016"));
    let page = PageBuilder::new().shape(ShapeBuilder::new(10).master(1));
    let mut doc = dated(DocBuilder::new().master(1, master).page(1, page).build(), Some("2030-04-05T12:00:00Z"), None);
    commit(&mut doc, &Budget::default(), EvalOptions::default());
    assert_eq!(held(&doc, &on_page(&[0]), &user("Year")).as_deref(), Some("2030"));
}

#[test]
fn doclastsave_v4_a_saved_drawing_works_out_shape_data_and_scratch_cells() {
    let shape = ShapeBuilder::new(1).row_formula("Property", None, RowKey::name("Year"), "Value", "YEAR(DOCLASTSAVE())", "2016").row_formula(
        "Scratch",
        None,
        RowKey::Ix(0),
        "A",
        "MONTH(DOCLASTSAVE())",
        "1",
    );
    let mut doc =
        dated(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build(), Some("2029-01-01T00:00:00Z"), Some("2031-03-07T20:05:09Z"));
    commit(&mut doc, &Budget::default(), EvalOptions::default());
    assert_eq!(held(&doc, &on_page(&[0]), &prop("Year")).as_deref(), Some("2031"));
    assert_eq!(held(&doc, &on_page(&[0]), &CellAddr::in_row("Scratch", None, RowKey::Ix(0), "A")).as_deref(), Some("3"));
}

/// The drawing: a master whose shape holds `Prop.Name` as `GUARD(SHAPETEXT(TheText))` with the cache `""` and its own text, and an
/// instance that leaves `Prop.Name` to it (`F` `Inh`, no value), with `own` as its own text.
fn name_tag(own: Option<&str>) -> Document {
    let master = MasterBuilder::new().shape(ShapeBuilder::new(1).text("Master words\n").row_formula(
        "Property",
        None,
        RowKey::name("Name"),
        "Value",
        "GUARD(SHAPETEXT(TheText))",
        "",
    ));
    let mut instance = ShapeBuilder::new(10).master(1).row_inh("Property", None, RowKey::name("Name"), "Value", None);
    if let Some(own) = own {
        instance = instance.text(own);
    }
    DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build()
}

#[test]
fn shapetext_v5_gives_the_instances_own_text_with_its_line_break() {
    let doc = name_tag(Some("Check seat\nstock\n"));
    assert_eq!(worked(&doc, &on_page(&[0]), &prop("Name")), text_of("Check seat\r\nstock"));
}

#[test]
fn shapetext_v5_gives_the_masters_text_to_an_instance_with_none_of_its_own() {
    let doc = name_tag(None);
    assert_eq!(worked(&doc, &on_page(&[0]), &prop("Name")), text_of("Master words"));
}

#[test]
fn shapetext_of_a_shape_that_shows_no_text_is_empty() {
    let shape = ShapeBuilder::new(1).row_formula("User", None, RowKey::name("T"), "Value", "SHAPETEXT(TheText)", "kept");
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    assert_eq!(worked(&doc, &on_page(&[0]), &user("T")), text_of(""));
}

#[test]
fn shapetext_of_a_masters_text_with_a_field_stays_unsupported() {
    // A field in a text is not worked (is not built), whether the text is the shape's own or its master's.
    use diacraft_doc::TextPart;
    let master = MasterBuilder::new().shape(ShapeBuilder::new(1).text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("Kite") }]));
    let instance = ShapeBuilder::new(10).master(1).row_formula("User", None, RowKey::name("T"), "Value", "SHAPETEXT(TheText)", "kept");
    let doc = DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build();
    assert!(worked(&doc, &on_page(&[0]), &user("T")).contains("Unsupported(\"SHAPETEXT\")"));
}

/// The drawing: a separator group (page `ID` 20, an instance of master 1) whose heading member (21) has its own text, a
/// swimlane (30), and a process shape (40, an instance of master 2) that leaves `Prop.Stage` to its master.
///
/// The separator's master holds `User.Title` as `SHAPETEXT` of the heading member, cached `cache`; group 20 holds its own row of it, `F` `Inh` with the value `own`, when it is given
/// one.
fn phased(heading: &str, cache: &str, own: Option<&str>) -> Document {
    let separator = MasterBuilder::new().shape(
        ShapeBuilder::new(5)
            .group()
            .row_cell("User", None, RowKey::name("msvShapeCategories"), "Value", "Phase;DoNotContain")
            .row_cell("User", None, RowKey::name("msvStructureType"), "Value", "Container")
            .row_formula("User", None, RowKey::name("Title"), "Value", "SHAPETEXT(Sheet.6!TheText)", cache)
            .child(ShapeBuilder::new(6)),
    );
    let process = MasterBuilder::new().shape(ShapeBuilder::new(1).row_formula(
        "Property",
        None,
        RowKey::name("Stage"),
        "Value",
        r#"IFERROR(CONTAINERSHEETREF(1,"Phase")!User.Title,"")"#,
        "",
    ));
    let mut group = ShapeBuilder::new(20).master(1).group().child(ShapeBuilder::new(21).master_shape(6).text(heading));
    if let Some(own) = own {
        group = group.row_inh("User", None, RowKey::name("Title"), "Value", Some(own));
    }
    let page = PageBuilder::new()
        .shape(group)
        .shape(ShapeBuilder::new(30).row_cell("User", None, RowKey::name("msvShapeCategories"), "Value", "Swimlane"))
        .shape(ShapeBuilder::new(40).master(2).formula("Relationships", &relationships(&[(4, &[30, 20])]), "0"));
    DocBuilder::new().master(1, separator).master(2, process).page(1, page).build()
}

#[test]
fn containersheetref_v5_a_shape_in_a_phase_finds_the_heading_text() {
    // The separator holds its own heading row, as a file holds it once the heading was typed: the lookup reads it as held.
    let doc = phased("Design\n", "", Some("Design"));
    assert_eq!(worked(&doc, &on_page(&[2]), &prop("Stage")), text_of("Design"));
}

#[test]
fn containersheetref_v6_a_lookup_reads_the_cell_the_container_holds_and_not_the_cell_worked_out() {
    // The separator holds no row of its own: its master's cache is the text of the master's own heading, and the heading member's text is another. The cell is read as held.
    let doc = phased("Build\n", "Stage", None);
    assert_eq!(worked(&doc, &on_page(&[2]), &prop("Stage")), text_of("Stage"));
    // The cell itself, asked of the separator, is worked out as itself: it is no operand of anything.
    assert_eq!(worked(&doc, &on_page(&[0]), &user("Title")), text_of("Build"));
}

#[test]
fn containersheetref_v5_the_recalculation_gives_the_instance_the_heading_text() {
    let mut doc = phased("Design\n", "", None);
    commit(&mut doc, &Budget::default(), EvalOptions::default());
    assert_eq!(held(&doc, &on_page(&[2]), &prop("Stage")).as_deref(), Some("Design"));
    // The separator's own title is the heading's text too.
    assert_eq!(held(&doc, &on_page(&[0]), &user("Title")).as_deref(), Some("Design"));
}

// ----: a cell that reads a cell that is worked out on the instance is worked out too ----------------------------------------------------------------

/// The gauge in one group (5): `Prop.Joined`, `Prop.Tenure` (a call of `DOCLASTSAVE()`), `User.Shown` (its text) and `User.Share` (a clamp of it), each a cache of the
/// master's, and an instance of it (10) that holds `own` of the cells.
fn gauge(own: &[(&str, &str, &str)]) -> Document {
    let master = MasterBuilder::new().shape(
        ShapeBuilder::new(5)
            .set(prop("Joined"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("2020-01-01T00:00:00")).with_unit("DATE"))
            .row_formula("Property", None, RowKey::name("Tenure"), "Value", "(DOCLASTSAVE()-Prop.Joined)/365.25ED", "0.2")
            .row_formula("User", None, RowKey::name("Shown"), "Value", "FORMAT(Prop.Tenure,\"0.0\")", "0.2")
            .row_formula("User", None, RowKey::name("Share"), "Value", "MIN(1,MAX(0,Prop.Tenure/10))", "0.02")
            .row_formula("User", None, RowKey::name("Plain"), "Value", "Width*2", "7"),
    );
    let mut instance = ShapeBuilder::new(10).master(1);
    for (section, row, value) in own {
        instance = instance.row_inh(section, None, RowKey::name(row), "Value", Some(value));
    }
    dated(
        DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build(),
        Some("2020-03-14T00:00:00Z"),
        Some("2030-04-05T12:00:00Z"),
    )
}

/// What the evaluator says of the cell: whether a reader works it out on the instance, and what it works out to.
fn asked(doc: &Document, addr: &CellAddr) -> (bool, String) {
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    let mut ev = Evaluator::new(doc, &mut ctx);
    let sheet = on_page(&[0]);
    let found = Resolver::new(doc).resolve(&sheet, addr).expect("the cell is found");
    let at = CellAddress::new(sheet.clone(), addr.clone());
    (ev.needs_working_out(&at, &found), format!("{:?}", ev.evaluate_worked_out(&at)))
}

#[test]
fn doclastsave_2_a_cell_that_reads_a_worked_out_cell_is_worked_out_on_the_instance_too() {
    let doc = gauge(&[]);
    // The cell that calls the function: the first question says so.
    assert!(asked(&doc, &prop("Tenure")).0);
    // The text that formats it, and the share that clamps it: each reads it, directly or through the cell between.
    assert_eq!(asked(&doc, &user("Shown")), (true, text_of("10.3")));
    let (works, share) = asked(&doc, &user("Share"));
    assert!(works && share.contains("1.0"), "{works} {share}");
    // A cell that reads nothing of it is read as saved.
    assert!(!asked(&doc, &user("Plain")).0);
}

#[test]
fn doclastsave_2_the_chain_stops_at_a_value_the_instance_holds_and_a_reader_reads_what_it_holds() {
    // The instance holds `Prop.Tenure` itself: the cells that read it follow the value it holds and are not worked out.
    let doc = gauge(&[("Property", "Tenure", "3")]);
    assert!(!asked(&doc, &user("Shown")).0, "the cell that formats it reads as saved");
    assert!(!asked(&doc, &user("Share")).0);
    // A cell that holds a value of its own is the end of the chain too: `Shown` is the file's, and `Share` still follows the call.
    let doc = gauge(&[("User", "Shown", "7.7")]);
    assert!(!asked(&doc, &user("Shown")).0, "its own value stands");
    assert!(asked(&doc, &user("Share")).0, "and the cell that does not read it is still worked out");
}

#[test]
fn doclastsave_2_a_cell_that_reads_one_of_the_cells_read_as_held_gets_what_the_reader_gets_for_it() {
    // `Shown` is worked out on the instance, so what reads it through the sheet is `10.3`; the instance's own `Tenure` of 3 is a value it holds, and `Shown`, which reads it, stays the
    // master's cache: the reading of an operand is the reader's reading of the cell.
    let doc = gauge(&[("Property", "Tenure", "3")]);
    assert_eq!(asked(&doc, &user("Shown")).1, text_of("3.0"), "the operand `Tenure` is read as the instance holds it: 3");
}

#[test]
fn doclastsave_2_a_drop_works_out_the_cells_that_call_a_function_that_answers_for_the_shape() {
    // The gauge's instance: the cell that calls `DOCLASTSAVE()` is named, and the cells that read it are not (the commit finds them as the readers of the first).
    let doc = gauge(&[]);
    let named = diacraft_calc::answering_cells(&doc, &ShapeRef::top(Owner::Page(1), 0));
    assert_eq!(named, vec![(on_page(&[0]), prop("Tenure"))]);
    // A shape that is no instance of anything names none.
    let plain = DocBuilder::new().page(1, PageBuilder::new().shape(ShapeBuilder::new(1))).build();
    assert!(diacraft_calc::answering_cells(&plain, &ShapeRef::top(Owner::Page(1), 0)).is_empty());
}
