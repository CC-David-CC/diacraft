//! The workflow stencils in the Shapes window, driven as a person drives it in a headless pane: More Shapes, the Flowchart category, the tiles of a flat and a 3-D
//! pictogram stencil, a search and a drag onto the page.

use diacraft_engine::stencil::builtin_stencil;
use egui::{Key, Modifiers};

use crate::editing::{drag_tile_to, edit_window, key, type_text};
use crate::support::{Rest, Window, click, elements_named};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The twelve stencils by their shown names, in the order of the specs.
const NAMES: [&str; 12] = [
    "Department",
    "Department - 3D",
    "Work Flow Objects",
    "Work Flow Objects - 3D",
    "Work Flow Steps",
    "Work Flow Steps - 3D",
    "Workflow Actions",
    "Workflow Actions (Classic)",
    "Workflow Conditions",
    "Workflow Conditions (Classic)",
    "Workflow Stages and Steps",
    "Workflow Terminators (Classic)",
];

fn hit(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", elements_named(w, "shapes."))).rect.center();
    click(w, pos);
    w.rest();
}

fn tile_names(w: &Window) -> Vec<String> {
    let mut tiles = elements_named(w, "shapes.tile.");
    tiles.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    tiles.into_iter().map(|(n, ..)| n.trim_start_matches("shapes.tile.").to_owned()).collect()
}

/// The names of the masters dropped on the first page, in order, with the number of members of each.
fn dropped(w: &Window) -> Vec<(String, usize)> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes.iter().filter_map(|s| Some((s.master.and_then(|m| doc.master(m))?.name.as_deref()?.to_owned(), s.children.len()))).collect()
}

#[test]
fn more_shapes_files_the_twelve_under_flowchart_closed_and_a_choice_shows_the_outline_of_every_master_in_view() {
    let mut w = edit_window(SIZE);
    hit(&mut w, "shapes.more");
    hit(&mut w, "shapes.category.Flowchart");
    for name in NAMES {
        assert!(w.state().element(&format!("shapes.more.{name}")).is_some(), "{name} under Flowchart: {:?}", elements_named(&w, "shapes.more."));
        assert!(w.state().element(&format!("shapes.open.{name}")).is_none(), "{name}: closed, no check mark");
    }
    hit(&mut w, "shapes.more.Work Flow Objects - 3D");
    assert_eq!(w.state().window_state()["stencil"], "workflow-objects-3d");
    let masters = builtin_stencil("workflow-objects-3d").unwrap().masters();
    // The Quick Shapes the tester saw above the divider come first, in their order; then the rest, in DiaCraft's order.
    let quick = ["Person", "Person - torso", "Customer", "User", "Product", "Document"];
    let wanted: Vec<&str> = quick.iter().copied().chain(masters.iter().map(|m| m.name).filter(|n| !quick.contains(n))).collect();
    let shown = tile_names(&w);
    assert!(
        shown.len() >= quick.len() && wanted.starts_with(&shown.iter().map(String::as_str).collect::<Vec<_>>()),
        "the tiles in view, Quick Shapes first: {shown:?}"
    );
    // Each tile in view is drawn from its own master's paint, not a box: the Quick Shapes at the top are in view, and no tile of the stencil was drawn as a box.
    for master in masters {
        let art = w.state().tile_art(None, master.id);
        if quick.contains(&master.name) {
            assert_eq!(art, Some("outline"), "{}", master.id);
        } else {
            assert_ne!(art, Some("box"), "{}", master.id);
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_search_finds_a_master_and_a_drag_drops_a_pictogram_group_and_a_workflow_box() {
    let mut w = edit_window(SIZE);
    hit(&mut w, "shapes.filter");
    type_text(&mut w, "customer segment");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(tile_names(&w).iter().any(|n| n == "Customer Segment"), "{:?}", tile_names(&w));
    drag_tile_to(&mut w, "Customer Segment", 3.0, 5.0);
    hit(&mut w, "shapes.search.button");
    hit(&mut w, "shapes.filter");
    type_text(&mut w, "assign a task");
    key(&mut w, Key::Enter, Modifiers::NONE);
    drag_tile_to(&mut w, "Assign a task", 6.0, 5.0);
    let on_page = dropped(&w);
    assert_eq!(on_page.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["Customer Segment", "Assign a task"]);
    assert!(on_page.iter().all(|(_, members)| *members >= 2), "groups of editable members: {on_page:?}");
    assert_eq!(w.state().ui_panics(), 0);
}
