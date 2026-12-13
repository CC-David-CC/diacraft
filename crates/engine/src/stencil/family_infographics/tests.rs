//! The Infographics family inside: its registration, the caps of what the finisher writes, the share each drawing reads, and the drag laws. The specs' own
//! numbers are checked through the commands in `tests/it/infographics.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod vectors;

use super::pictogram::figures;
use super::{STENCILS, own_ids};
use crate::stencil::hooks::charts::share_at;
use crate::stencil::{MAX_ROWS, MAX_SECTIONS, MasterSpec, Units, ensure_master_in, find_master};
use vectors::VECTORS;

fn master(id: &str) -> &'static MasterSpec {
    find_master(id).unwrap_or_else(|| panic!("{id}"))
}

#[test]
fn the_family_holds_74_masters_in_four_stencils_in_the_order_of_the_specs() {
    let counts: Vec<(&str, usize)> = STENCILS.iter().map(|s| (s.id, s.masters().len())).collect();
    assert_eq!(counts, [("pictogram", 24), ("statistical-infographic", 18), ("step-infographic", 24), ("todo-list", 8)]);
    let ours: Vec<&str> = own_ids().collect();
    let spec: Vec<&str> = VECTORS.iter().map(|v| v.id).collect();
    assert_eq!(ours, spec, "DiaCraft's order is each spec's S-R6, which the vectors follow");
    for s in &STENCILS {
        assert_eq!(s.category(), "Infographics", "{}", s.id);
    }
}

#[test]
fn every_master_builds_within_the_caps_of_a_master() {
    for id in own_ids() {
        let spec = master(id);
        let mut doc = diacraft_doc::Document::new_blank();
        let at = ensure_master_in(&mut doc, spec, Units::Metric).unwrap_or_else(|e| panic!("{id}: {e}"));
        let shape = doc.master(at).and_then(|m| m.shapes.get(0)).unwrap_or_else(|| panic!("{id}: no shape"));
        let sections = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count()
            + shape.children.iter().map(|m| m.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count()).sum::<usize>();
        assert!(sections <= MAX_SECTIONS, "{id}: {sections} sections");
        let rows: usize = shape
            .children
            .iter()
            .flat_map(|m| m.sheet.sections.iter())
            .chain(shape.sheet.sections.iter())
            .filter(|s| s.name.as_str() == "Geometry")
            .map(|s| s.rows.len())
            .sum();
        assert!(rows <= MAX_ROWS, "{id}: {rows} rows");
        assert!(shape.children.len() <= 32, "{id}: {} members", shape.children.len());
    }
}

#[test]
fn a_pictogram_rows_ten_figures_and_a_star_rating_five() {
    assert_eq!(figures("pictogram.man"), 10);
    assert_eq!(figures("pictogram.star"), 5);
    assert_eq!(share_at(0.97, 3.25), 0.3);
    assert_eq!(share_at(-1.0, 3.25), 0.0);
    assert_eq!(share_at(9.0, 3.25), 1.0);
    assert_eq!(share_at(1.0, 0.0), 0.0);
}
