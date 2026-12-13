//! Unit tests of the container model: the work a command may do is one budget, a spent budget is an error and never an answer, and a listing of many members asks a set.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, ShapeType, Sheet, Value};
use diacraft_testkit::fixtures::blank_document;

use super::membership::{Graph, underlying};
use super::page::{EditWork, PROBES, Page};
use super::{Add, Document, Heading, add, arrive, page_mut, select_contents, set_heading, with_contents};

/// A document with a container (the shape 1, the box 0 to 10 by 0 to 10) and a loose shape (the shape 2, the box 4 to 5 by 4 to 5) inside it that is not a member.
fn container_and_a_shape() -> Document {
    let mut doc = blank_document();
    let added = add(&mut doc, 1, Add { style: "frame", heading: "", around: &[], centre: (5.0, 5.0), size: (10.0, 10.0), above: 0 }).unwrap();
    assert_eq!(added.id, 1);
    let mut shape = diacraft_doc::Shape::new(2);
    shape.kind = ShapeType::Shape;
    let mut sheet = Sheet::default();
    for (name, v) in [("PinX", 4.5), ("PinY", 4.5), ("Width", 1.0), ("Height", 1.0), ("LocPinX", 0.5), ("LocPinY", 0.5), ("Angle", 0.0)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&v.to_string())).with_unit("IN"));
    }
    shape.sheet = Arc::new(sheet);
    page_mut(&mut doc, 1).unwrap().shapes.push(Arc::new(shape));
    doc
}

#[test]
fn a_spent_budget_stops_a_membership_step_in_words_and_changes_nothing() {
    // The edit's budget is shared by every read of it: with too little, the step is refused and the document is as it was, and the shape is not taken for one that is in no
    // container.
    let mut doc = container_and_a_shape();
    let before = doc.clone();
    let _edit = EditWork::enter_with(12);
    let e = arrive(&mut doc, 1, &[2]).unwrap_err();
    assert!(e.message.contains("steps of work in one command"), "{}", e.message);
    assert_eq!(doc, before);
}

#[test]
fn with_enough_work_the_same_step_puts_the_shape_in_the_container() {
    let mut doc = container_and_a_shape();
    arrive(&mut doc, 1, &[2]).unwrap();
    let p = Page::read(&doc, 1).unwrap();
    assert_eq!(p.members_of(1).unwrap(), [2]);
}

#[test]
fn the_container_a_shape_is_under_is_never_none_for_want_of_work() {
    let doc = container_and_a_shape();
    let _edit = EditWork::enter_with(60);
    let page = Page::read(&doc, 1).unwrap();
    let mut answers = 0;
    loop {
        match underlying(&page, &mut Graph::new(), 2, None) {
            Ok(Some(c)) => {
                assert_eq!(c, 1);
                answers += 1;
            }
            Ok(None) => panic!("a spent budget was read as no container after {answers} answers"),
            Err(e) => {
                assert!(e.message.contains("steps of work in one command"), "{}", e.message);
                break;
            }
        }
        assert!(answers < 100, "the budget never ran out");
    }
    assert!(answers >= 1, "the first answer was had before the budget ran out");
}

#[test]
fn every_listing_of_many_members_asks_a_set_and_not_the_list() {
    const N: u32 = 20_000;
    let mut doc = container_and_a_shape();
    // A container that names N shapes, which are on the page.
    let names: Vec<String> = (10..10 + N).map(|k| format!("Sheet.{k}!SheetRef()")).collect();
    {
        let page = page_mut(&mut doc, 1).unwrap();
        for k in 10..10 + N {
            let mut shape = diacraft_doc::Shape::new(k);
            shape.kind = ShapeType::Shape;
            page.shapes.push(Arc::new(shape));
        }
        let first = page.shapes.get_mut(0).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(first).sheet);
        sheet.cells.insert(
            CellName::new("Relationships"),
            Cell::with_formula(&format!("SUM(DEPENDSON(1,{}))", names.join(",")), Some(Value::from_text("0"))),
        );
    }
    let p = Page::read(&doc, 1).unwrap();
    PROBES.with(|c| c.set(0));
    let members = p.members_of(1).unwrap();
    let held = p.contents(&[1]).unwrap();
    let listed = select_contents(&doc, 1, &[1]).unwrap();
    let with = with_contents(&doc, 1, &[1]).unwrap();
    assert_eq!((members.len(), held.len(), listed.len(), with.len()), (N as usize, N as usize, N as usize, N as usize + 1));
    let probes = PROBES.with(|c| c.get());
    assert!(
        probes <= 4 * N as usize + 16,
        "{probes} probes for {N} shapes listed a few times: one for each shape each time, not a search of the list"
    );
}

#[test]
fn a_loop_of_a_thousand_containers_put_in_by_hand_is_not_fitted_and_its_plan_is_one_walk() {
    // No command makes a loop, and the fit stays bounded with one all the same: each container is looked at once, and the one named is left alone.
    const N: u32 = 1_000;
    let mut doc = blank_document();
    {
        let page = page_mut(&mut doc, 1).unwrap();
        for id in 1..=N {
            let mut shape = diacraft_doc::Shape::new(id);
            shape.kind = ShapeType::Shape;
            let mut sheet = Sheet::default();
            let (x, y) = (f64::from(id % 50) * 2.0, f64::from(id / 50) * 2.0);
            for (name, v) in [("PinX", x), ("PinY", y), ("Width", 1.0), ("Height", 1.0), ("LocPinX", 0.5), ("LocPinY", 0.5), ("Angle", 0.0)] {
                sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&v.to_string())).with_unit("IN"));
            }
            let (next, before) = (id % N + 1, if id == 1 { N } else { id - 1 });
            let ring = format!("SUM(DEPENDSON(1,Sheet.{next}!SheetRef()),DEPENDSON(4,Sheet.{before}!SheetRef()))");
            sheet.cells.insert(CellName::new("Relationships"), Cell::with_formula(&ring, Some(Value::from_text("0"))));
            // The automatic resizing is None: only the one named is fitted, by the command.
            let none = diacraft_doc::CellAddr::in_row("User", None, diacraft_doc::RowKey::name("DiaCraftContainerResize"), "Value");
            sheet.set_cell(&none, Cell::constant(Value::from_text("0"))).unwrap();
            shape.sheet = Arc::new(sheet);
            page.shapes.push(Arc::new(shape));
        }
    }
    let before = doc.clone();
    let _edit = EditWork::enter();
    let fitted = super::fit(&mut doc, 1, &[1]).unwrap();
    assert!(fitted.resized.is_empty() && fitted.skipped.contains(&1), "a container in a loop is left alone: {fitted:?}");
    assert_eq!(doc, before);
    let spent = super::MAX_WORK - super::page::Work::new().left();
    assert!(spent <= 64 * N as usize, "{spent} steps for a loop of {N}: each container is looked at once");
}

#[test]
fn a_margin_is_what_the_cell_holds_or_the_default_and_never_negative_or_not_finite() {
    use super::settings::chosen_margin;
    assert_eq!(chosen_margin(Some(0.5), 0.1), 0.5);
    assert_eq!(chosen_margin(None, 0.1), 0.1);
    // A number below 0 is 0, and one that is no finite number is 0.
    assert_eq!(chosen_margin(Some(-1.0), 0.1), 0.0);
    assert_eq!(chosen_margin(Some(f64::INFINITY), 0.1), 0.0);
    assert_eq!(chosen_margin(None, f64::NAN), 0.0);
}

#[test]
fn the_categories_a_dragged_shape_names_are_read_from_its_cells_and_a_member_of_a_group_names_none() {
    let mut doc = blank_document();
    let drop =
        |doc: &mut Document, master: &str, x: f64| crate::draw::drop_shape(doc, 1, crate::stencil::find_master(master).unwrap(), x, 4.0).unwrap().id;
    let member = drop(&mut doc, "uml-class.member", 2.0);
    let separator = drop(&mut doc, "uml-class.separator", 4.0);
    let rectangle = drop(&mut doc, "rectangle", 6.0);
    assert_eq!(super::shape_categories(&doc, 1, member).unwrap(), ["Member"]);
    assert_eq!(super::shape_categories(&doc, 1, separator).unwrap(), ["Separator"]);
    assert!(super::shape_categories(&doc, 1, rectangle).unwrap().is_empty());
    let class = drop(&mut doc, "uml-class.class", 8.0);
    let part = doc.page(1).unwrap().shapes.iter().find(|s| s.id == class).unwrap().children.iter().next().unwrap().id;
    assert!(super::shape_categories(&doc, 1, part).unwrap().is_empty(), "a member of a group is not in the page's own list");
    assert!(super::shape_categories(&doc, 1, 9_999).unwrap().is_empty());
    assert!(super::shape_categories(&doc, 77, member).unwrap().is_empty(), "no such page");
}

/// `count` classes dropped on a blank page with the items the drop makes, and their `ID`s.
fn classes(count: u32) -> (Document, Vec<u32>) {
    let mut doc = blank_document();
    let spec = crate::stencil::find_master("uml-class.class").unwrap();
    let ids = (0..count)
        .map(|n| {
            let id = crate::draw::drop_shape(&mut doc, 1, spec, f64::from(n % 10) * 3.0, f64::from(n / 10) * 3.0).unwrap().id;
            crate::stencil::hooks::uml_items(&mut doc, 1, id, spec.id, id).unwrap();
            id
        })
        .collect();
    (doc, ids)
}

/// The containers among `ids` of page `page` that bring no Container Format tab, in the order asked.
fn without_tab(doc: &Document, page: u32, ids: &[u32]) -> Vec<u32> {
    super::describe(doc, page, ids).map(|(all, _)| all.into_iter().filter(|c| !c.format_tab).map(|c| c.id).collect()).unwrap_or_default()
}

#[test]
fn classifiers_among_the_shapes_asked_about_bring_no_format_tab_and_a_container_does() {
    let (mut doc, ids) = classes(2);
    let container =
        add(&mut doc, 1, Add { style: "frame", heading: "", around: &[], centre: (40.0, 40.0), size: (5.0, 5.0), above: 100 }).unwrap().id;
    let rectangle = crate::draw::drop_shape(&mut doc, 1, crate::stencil::find_master("rectangle").unwrap(), 50.0, 50.0).unwrap().id;
    let asked = [ids[1], container, rectangle, ids[0], 9_999];
    assert_eq!(without_tab(&doc, 1, &asked), [ids[1], ids[0]]);
    assert!(super::describe(&doc, 1, &[container]).unwrap().0.first().is_some_and(|c| c.format_tab));
    assert!(without_tab(&doc, 7, &asked).is_empty(), "no such page");
}

#[test]
fn asking_about_many_classes_reads_the_page_once() {
    let (mut doc, ids) = classes(60);
    // Shapes that are no classifier, so that the page is large: a read of it for each class asked about would show.
    for id in 10_000..12_000 {
        let mut shape = diacraft_doc::Shape::new(id);
        shape.kind = ShapeType::Shape;
        page_mut(&mut doc, 1).unwrap().shapes.push(Arc::new(shape));
    }
    let reads = |ids: &[u32], found: usize| {
        diacraft_doc::work::reset();
        assert_eq!(without_tab(&doc, 1, ids).len(), found);
        diacraft_doc::work::list_reads()
    };
    let (one, all) = (reads(&ids[..1], 1), reads(&ids, 60));
    assert!(
        all < one + 59 * 200,
        "{all} list reads for 60 classes against {one} for one on a page of {}: one read of the page",
        doc.page(1).unwrap().shapes.len()
    );
}

// ---- the first CodeRabbit pass of 0.2.6 ----------------------------------------------------------------------------------------------------------

#[test]
fn reading_a_long_category_row_is_charged_by_its_length() {
    // s1-00 #6: the words are split and parsed by their bytes, so the budget pays by their bytes.
    const LEN: usize = 64 * 1024;
    let mut doc = container_and_a_shape();
    let row = "12345;".repeat(LEN / 6);
    {
        let page = page_mut(&mut doc, 1).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(1).unwrap());
        let addr = diacraft_doc::CellAddr::in_row("User", None, diacraft_doc::RowKey::name("msvShapeCategories"), "Value");
        Arc::make_mut(&mut shape.sheet).set_cell(&addr, Cell::constant(Value::from_text(&row))).unwrap();
    }
    let p = Page::read(&doc, 1).unwrap();
    let before = p.work.left();
    assert_eq!(p.categories(2, "msvShapeCategories").unwrap(), Vec::<String>::new());
    let spent = before - p.work.left();
    assert!(spent >= row.len() / 16, "{spent} steps for {} bytes", row.len());
}

#[test]
fn asking_a_shape_for_its_categories_is_charged_by_the_rows_bytes() {
    // p2-02 #13: `shape_categories` parses the row through the same charged read as the page's own categories.
    const LEN: usize = 64 * 1024;
    let mut doc = container_and_a_shape();
    let row = "12345;".repeat(LEN / 6);
    {
        let page = page_mut(&mut doc, 1).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(1).unwrap());
        let addr = diacraft_doc::CellAddr::in_row("User", None, diacraft_doc::RowKey::name("msvShapeCategories"), "Value");
        Arc::make_mut(&mut shape.sheet).set_cell(&addr, Cell::constant(Value::from_text(&row))).unwrap();
    }
    let _edit = super::page::EditWork::enter_with(8);
    let outcome = super::shape_categories(&doc, 1, 2);
    assert!(outcome.is_err(), "the row's {} bytes are charged: {outcome:?}", row.len());
}

/// [`container_and_a_shape`] with a container of the design `marsh-header` (its `ID`) and enough shapes of one group that the page holds as many as a page may.
fn a_full_page_with_a_designed_container() -> (Document, u32) {
    let mut doc = container_and_a_shape();
    let added = add(&mut doc, 1, Add { style: "marsh-header", heading: "", around: &[], centre: (40.0, 40.0), size: (3.0, 2.0), above: 10 }).unwrap();
    let (_, count) = crate::draw::shapes::page_stats(&doc, 1).unwrap();
    let filler = Arc::new(diacraft_doc::Shape::new(900_000_000));
    let more = diacraft_doc::MAX_SHAPES_PER_PAGE - count - 1;
    let mut group = diacraft_doc::Shape::new(900_000_001);
    group.kind = ShapeType::Group;
    group.children = diacraft_doc::ShapeList::from_vec(vec![filler; more]);
    page_mut(&mut doc, 1).unwrap().shapes.push(Arc::new(group));
    assert_eq!(crate::draw::shapes::page_stats(&doc, 1).unwrap().1, diacraft_doc::MAX_SHAPES_PER_PAGE);
    (doc, added.id)
}

#[test]
fn turning_a_designed_heading_on_a_full_page_needs_no_more_shapes() {
    // s1-00 #1: a design drawn again takes the places of the parts it had.
    let (mut doc, id) = a_full_page_with_a_designed_container();
    set_heading(&mut doc, 1, &[id], Some(Heading::Left)).unwrap();
}
