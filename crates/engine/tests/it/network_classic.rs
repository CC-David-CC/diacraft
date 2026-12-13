//! The classic Network stencils of (`/`): the five per-stencil checks of `stencils2_support.rs` on each of the sixteen new stencils (Network and Peripherals
//! and Computers and Monitors keep `stencils2_network.rs` and `stencils2_computers.rs`), and the old ids and names of the masters the batch moved, which name nothing.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::builtin_stencil;
use diacraft_render::{Renderer, View};
use serde_json::json;

use crate::run;
use crate::stencils2_support as support;

/// The sixteen stencils the batch adds.
const STENCILS: [&str; 16] = [
    "network-3d",
    "computers-3d",
    "network-symbols",
    "network-symbols-3d",
    "network-locations",
    "network-locations-3d",
    "servers",
    "servers-3d",
    "detailed-network",
    "detailed-network-3d",
    "rack-servers",
    "rack-servers-3d",
    "rack-equipment",
    "free-standing-equipment",
    "network-room",
    "ldap",
];

#[test]
fn every_master_of_the_classic_network_stencils_is_dropped_labelled_resized_turned_copied_undone_and_redone() {
    for id in STENCILS {
        assert!(builtin_stencil(id).is_some_and(|s| s.shipped()), "{id} ships");
        support::drop_edit_undo(id);
    }
}

#[test]
fn every_master_of_the_classic_network_stencils_draws_with_nothing_skipped_and_its_ink_inside_its_box() {
    for id in STENCILS {
        // A piece of the rack's equipment is a line whose panel stands above it and whose label stands beside the panel, farther than the shared check lets ink lie round a line's
        // ends: the rack has a check of its own below.
        if id != "rack-equipment" {
            support::render_inside_its_box(id);
        }
    }
}

/// What a cell of the shape `id` reads, through its master.
fn read(doc: &Document, page: u32, id: u32, name: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(name));
    found.and_then(|f| f.value.cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

/// Each master of Rack-mounted Equipment, labelled with its name, draws with nothing skipped, and its ink lies inside its box (a piece of equipment's panel, above its line) and its
/// label's block (beside the panel), grown by a line's weight and a pixel.
#[test]
fn every_master_of_the_rack_draws_its_panel_and_its_label_inside_their_boxes() {
    const PPI: f64 = 100.0;
    let stencil = builtin_stencil("rack-equipment").unwrap();
    for master in stencil.masters().iter().filter(|m| !m.is_hidden() && !m.makes_structure()) {
        let key = master.id;
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        let dropped = run(&mut s, "shape.drop", json!({"master": master.id, "stencil": "rack-equipment", "page": page, "x": 5.5, "y": 4.25}));
        let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
        run(&mut s, "shape.set_text", json!({"page": page, "id": id, "text": master.name}));
        let doc = s.document().unwrap();
        let mut renderer = Renderer::new();
        renderer.set_paper(None);
        let drawn = renderer.render(doc, page, &View::fit_page(doc, page, PPI).unwrap());
        assert!(drawn.skipped.is_empty(), "{key}: {:?}", drawn.skipped);
        // The ink's extent, in inches from the page's left and bottom.
        let height = doc.page(page).unwrap().sheet.cell("PageHeight").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
        let width = drawn.width as usize;
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for (at, p) in drawn.rgba_premul.as_chunks::<4>().0.iter().enumerate() {
            if p[3] > 8 {
                let (col, row) = (at % width, at / width);
                (x0, y0, x1, y1) = (x0.min(col), y0.min(row), x1.max(col), y1.max(row));
            }
        }
        assert!(x1 >= x0, "{key}: the page is blank");
        let ink = (x0 as f64 / PPI, height - (y1 as f64 + 1.0) / PPI, (x1 as f64 + 1.0) / PPI, height - y0 as f64 / PPI);
        // The shape's corners and its text block's, through the shape's axes.
        let corners = diacraft_engine::draw::shape_corners(doc, page, id).unwrap();
        let c = |name: &str| read(doc, page, id, name);
        let (w, h) = (c("Width"), c("Height"));
        let (tx, ty, tw, th) = (c("TxtPinX") - c("TxtLocPinX"), c("TxtPinY") - c("TxtLocPinY"), c("TxtWidth"), c("TxtHeight"));
        let [origin, right, _, top] = corners;
        let mut points = corners.to_vec();
        for (x, y) in [(tx, ty), (tx + tw, ty), (tx + tw, ty + th), (tx, ty + th)] {
            points.push((
                origin.0 + (right.0 - origin.0) * x / w + (top.0 - origin.0) * y / h,
                origin.1 + (right.1 - origin.1) * x / w + (top.1 - origin.1) * y / h,
            ));
        }
        let margin = 0.1 + 1.0 / PPI;
        let allowed = points.into_iter().fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |(a, b, c, d), (x, y)| {
            (a.min(x - margin), b.min(y - margin), c.max(x + margin), d.max(y + margin))
        });
        assert!(
            ink.0 >= allowed.0 - 1e-9 && ink.1 >= allowed.1 - 1e-9 && ink.2 <= allowed.2 + 1e-9 && ink.3 <= allowed.3 + 1e-9,
            "{key}: ink {ink:?} is outside its box {allowed:?}"
        );
    }
}

#[test]
fn every_master_of_the_classic_network_stencils_round_trips_through_vsdx_odg_and_diacraft() {
    for id in STENCILS {
        let approximated = support::round_trips(id);
        eprintln!("{id}: written as a rectangle for other programs in an .odg: {approximated:?}");
    }
}

#[test]
fn a_connector_master_of_the_classic_network_stencils_glues_between_two_nodes_and_follows_the_second() {
    for id in STENCILS {
        support::glue(id);
    }
}

#[test]
fn the_accent_masters_of_the_classic_network_stencils_follow_three_themes() {
    for id in STENCILS {
        support::theme(id);
    }
}

/// The masters of Computers and Devices that moved to other stencils. Neither their old ids nor the old names that no master shows name anything.
const MOVED: [&str; 14] = [
    "computers.server",
    "computers.desktop",
    "computers.database-server",
    "computers.web-server",
    "computers.file-server",
    "computers.mail-server",
    "computers.application-server",
    "computers.print-server",
    "computers.rack-server",
    "computers.tablet",
    "computers.mobile-phone",
    "computers.telephone",
    "computers.printer",
    "computers.user",
];

#[test]
fn a_drop_by_an_old_id_or_an_old_name_of_a_moved_master_is_refused_as_no_master() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    for key in MOVED.into_iter().chain(["Desktop", "Mobile Phone", "Rack Server"]) {
        let refused = s.execute("shape.drop", &json!({"master": key, "page": 1, "x": 2.0, "y": 2.0})).expect_err(key);
        assert!(refused.to_string().contains("no master"), "{key}: {refused}");
    }
}
