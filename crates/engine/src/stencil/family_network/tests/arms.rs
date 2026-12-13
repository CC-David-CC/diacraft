//! The backbones' arms: an arm drawn out of Ethernet and dropped on a device glues to the device's centre and follows it; a folded arm draws nothing.

use serde_json::json;

use super::{drawing, drop_at, page, run};
use crate::Session;

/// The page place of the handle `row` of shape `id`, in paper inches.
fn handle_at(s: &mut Session, id: u32, index: usize) -> (f64, f64) {
    let page = page(s);
    let answer = run(s, "shape.controls", json!({"id": id, "page": page}));
    let h = &answer["handles"][index];
    (h["x"].as_f64().unwrap(), h["y"].as_f64().unwrap())
}

/// The page centre of shape `id`, in paper inches.
fn centre(s: &Session, id: u32) -> (f64, f64) {
    let c = crate::draw::shape_corners(s.document().unwrap(), page(s), id).unwrap();
    ((c[0].0 + c[2].0) / 2.0, (c[0].1 + c[2].1) / 2.0)
}

#[test]
fn an_arm_of_ethernet_dropped_on_a_router_glues_to_its_centre_and_follows_it() {
    let mut s = drawing("us");
    let page = page(&s);
    let bar = drop_at(&mut s, "network", "network.ethernet", 3.0, 3.0);
    let router = drop_at(&mut s, "network", "network.router", 5.0, 6.0);
    let answer = run(&mut s, "shape.controls", json!({"id": bar, "page": page}));
    let handles = answer["handles"].as_array().unwrap();
    assert_eq!(handles.len(), 65, "64 arms and the text handle");
    let at = centre(&s, router);
    let moved = run(&mut s, "shape.move_control", json!({"id": bar, "row": "Row_1", "x": at.0, "y": at.1, "page": page}));
    assert_eq!(moved["changed"], true, "{moved}");
    let now = handle_at(&mut s, bar, 0);
    assert!((now.0 - at.0).abs() < 1e-6 && (now.1 - at.1).abs() < 1e-6, "{now:?} at the router's centre {at:?}");
    run(&mut s, "shape.move", json!({"ids": [router], "dx": 1.0, "dy": -0.5, "page": page}));
    let after = handle_at(&mut s, bar, 0);
    let there = centre(&s, router);
    assert!((after.0 - there.0).abs() < 1e-6 && (after.1 - there.1).abs() < 1e-6, "{after:?} follows the router to {there:?}");
    // One undo step took it out to the device.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    let back = handle_at(&mut s, bar, 0);
    assert!((back.1 - 3.0).abs() < 0.2, "folded on the bar again: {back:?}");
}

#[test]
fn an_arm_dropped_on_no_shape_stays_where_it_is_put_and_a_folded_arm_draws_nothing() {
    let mut s = drawing("us");
    let page = page(&s);
    let bar = drop_at(&mut s, "network", "network.ethernet", 3.0, 3.0);
    let moved = run(&mut s, "shape.move_control", json!({"id": bar, "row": "Row_2", "x": 2.5, "y": 5.0, "page": page}));
    assert_eq!(moved["changed"], true, "{moved}");
    let now = handle_at(&mut s, bar, 1);
    assert!((now.0 - 2.5).abs() < 1e-6 && (now.1 - 5.0).abs() < 1e-6, "{now:?}");
    // The arms are the runs of one section after the bar's: the one drawn out now ends at its handle, and the folded ones, on the bar or where the drop puts them (M8), end where they
    // start.
    let doc = s.document().unwrap();
    let reader = crate::draw::Reader::new(doc);
    let sheet = diacraft_doc::SheetRef::Shape(doc.find_shape(diacraft_doc::Owner::Page(page), bar).unwrap());
    let at =
        |row: u32, cell: &str| reader.addr_number(&sheet, &diacraft_doc::CellAddr::in_row("Geometry", Some(1), diacraft_doc::RowKey::Ix(row), cell));
    let drawn: Vec<u32> = (0..64)
        .filter(|k| (at(2 * k + 1, "X") - at(2 * k + 2, "X")).abs() + (at(2 * k + 1, "Y") - at(2 * k + 2, "Y")).abs() > 1e-9)
        .map(|k| k + 1)
        .collect();
    assert_eq!(drawn, [2], "the arms drawn");
}

/// An arm dragged to a place of many shapes reads each of them where it stands in the page's list: the page is not searched again for each.
#[test]
fn an_arm_dragged_over_a_page_of_shapes_searches_the_page_for_none_of_them() {
    let mut s = drawing("us");
    let page = page(&s);
    let bar = drop_at(&mut s, "network", "network.ethernet", 3.0, 3.0);
    for k in 0..12 {
        drop_at(&mut s, "network", "network.router", 1.0 + 0.5 * f64::from(k), 7.0);
    }
    let spec = crate::stencil::find_master("network.ethernet").unwrap();
    let doc = s.document().unwrap();
    crate::draw::FINDS.with(|c| c.set(0));
    let writes = spec.control_drag_writes(doc, page, bar, "Row_1", (0.0, 1.0));
    let finds = crate::draw::FINDS.with(std::cell::Cell::get);
    assert!(writes.is_none(), "the drag ends on no shape: {writes:?}");
    assert!(finds <= 1, "{finds} searches of the page: only the backbone's own corners need one");
}

#[test]
fn an_arm_does_not_glue_to_a_one_dimensional_shape_whose_ends_it_inherits() {
    let mut s = drawing("us");
    let pg = page(&s);
    let bar = drop_at(&mut s, "network", "network.ethernet", 3.0, 3.0);
    let line = drop_at(&mut s, "network", "network.comm-link", 6.0, 6.0);
    // A file may hold a line whose ends are its master's: give the master the ends the drop made and take the instance's own away.
    let mut doc = s.document().unwrap().clone();
    let at = doc.find_shape(diacraft_doc::Owner::Page(pg), line).unwrap();
    let master = doc.shape(&at).unwrap().master.unwrap();
    let names = ["BeginX", "BeginY", "EndX", "EndY"];
    let ends: Vec<(&str, diacraft_doc::Cell)> = names.iter().map(|name| (*name, doc.shape(&at).unwrap().sheet.cell(name).unwrap().clone())).collect();
    let index = doc.masters.iter().position(|m| m.id == master).unwrap();
    {
        let master = std::sync::Arc::make_mut(doc.masters.get_mut(index).unwrap());
        let shape = std::sync::Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        for (name, cell) in ends {
            sheet.cells.insert(diacraft_doc::CellName::new(name), cell);
        }
    }
    {
        let shape = crate::draw::shape_mut(&mut doc, pg, &at.path).unwrap();
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        for name in names {
            sheet.cells.remove(name);
        }
    }
    let mut s = Session::with_test_document(doc).unwrap();
    let at = centre(&s, line);
    let moved = run(&mut s, "shape.move_control", json!({"id": bar, "row": "Row_1", "x": at.0, "y": at.1, "page": pg}));
    assert_eq!(moved["changed"], true, "{moved}");
    assert!(moved["law"].is_null(), "the arm is not glued to a line whose ends are its master's: {moved}");
}
