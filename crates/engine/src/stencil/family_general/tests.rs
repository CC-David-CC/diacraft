//! The General batch's figures, each built by the catalogue and held to what its spec records: every formula is a number, every fill closes, and the connection points, the handles, the
//! `User` values the figure shares with the spec's reading, the locks and the group's members stand where `/` records them (M4, M7, M8, M9, M12). The tables of
//! `facts.rs` are a transcription of those fields and the drawing code reads them separately, so a place that the drawing computes and the table says is a real check.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_doc::RowKey;

use super::figure::harness_tests::{self as harness, Built};
use super::figure::{Facts, Kind, leaving};

mod handle_drags;
mod handle_effects;
mod product;

type Family = (&'static str, &'static [Facts]);

const FAMILIES: [Family; 7] = [
    ("Basic", &crate::stencil::basic::facts::FACTS),
    ("Decorative", &crate::stencil::decorative::facts::FACTS),
    ("Blocks", &super::blocks::facts::FACTS),
    ("Blocks Raised", &super::blocks_raised::facts::FACTS),
    ("Blocks With Perspective", &super::blocks_perspective::facts::FACTS),
    ("Graph and Math", &super::graph_math::facts::FACTS),
    ("Venn", &super::venn::facts::FACTS),
];

/// The connectors Blocks shares with Connectors are that stencil's masters and are drawn there.
fn mine(facts: &Facts) -> bool {
    !facts.id.starts_with("connectors.")
}

/// Runs `check` over every figure at its metric size and its US size and gathers what is wrong.
fn every(check: impl Fn(&mut Built, bool) -> Vec<String>) -> Vec<String> {
    let mut bad = Vec::new();
    for (_, facts) in FAMILIES {
        for fact in facts.iter().filter(|f| mine(f)) {
            for us in [false, true] {
                let (mut built, report) = harness::build(fact, us);
                if report.budget_exhausted {
                    bad.push(format!("{}: the work-out ran out of budget", fact.id));
                }
                bad.extend(check(&mut built, us).into_iter().map(|m| format!("{} ({}): {m}", fact.id, if us { "US" } else { "metric" })));
            }
        }
    }
    bad
}

#[track_caller]
fn none(bad: Vec<String>) {
    assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_seven_families_hold_the_176_masters_the_specs_list() {
    let counts: Vec<(&str, usize)> = FAMILIES.iter().map(|(name, facts)| (*name, facts.len())).collect();
    assert_eq!(
        counts,
        [
            ("Basic", 58),
            ("Decorative", 17),
            ("Blocks", 41),
            ("Blocks Raised", 19),
            ("Blocks With Perspective", 19),
            ("Graph and Math", 10),
            ("Venn", 12)
        ]
    );
    assert_eq!(counts.iter().map(|c| c.1).sum::<usize>(), 176);
    // Every id is its own, and every place in a stencil is filled once.
    let mut ids = std::collections::BTreeSet::new();
    for (name, facts) in FAMILIES {
        let mut places: Vec<u16> = facts.iter().map(|f| f.place).collect();
        places.sort_unstable();
        assert_eq!(places, (1..=u16::try_from(facts.len()).unwrap()).collect::<Vec<_>>(), "{name}");
        for f in facts {
            assert!(ids.insert(f.id), "{}: twice", f.id);
        }
    }
}

#[test]
fn every_formula_of_every_figure_is_a_number() {
    none(every(|b, _| b.unsettled()));
}

#[test]
fn every_filled_path_of_every_figure_comes_back_to_its_start() {
    none(every(|b, _| b.open_fills()));
}

#[test]
fn every_figure_draws_a_path_and_is_a_group_of_the_members_the_spec_counts() {
    none(every(|b, _| {
        let mut bad = Vec::new();
        if b.vertices().is_empty() {
            bad.push("nothing is drawn".to_owned());
        }
        let members = match b.facts.kind {
            Kind::Group(n) | Kind::OneD(n) => usize::from(n),
            Kind::TwoD => 0,
        };
        if b.members() != members {
            bad.push(format!("{} members, and the spec counts {members}", b.members()));
        }
        bad
    }));
}

/// The place of a mark in the box (inches for a one-dimensional figure, whose own frame the spec gives in inches).
fn place(b: &Built, x: f64, y: f64) -> (f64, f64) {
    if b.facts.one_d() { (x, y) } else { (x * b.width, y * b.height) }
}

#[test]
fn the_connection_points_stand_where_the_spec_records_them_and_leave_the_way_a_connector_arrives_reversed() {
    none(every(|b, us| {
        if us {
            return Vec::new();
        }
        let points = b.points();
        let mut bad = Vec::new();
        if points.len() != b.facts.points.len() {
            return vec![format!("{} points, and the spec counts {}", points.len(), b.facts.points.len())];
        }
        for (i, (mark, (x, y, dx, dy, kind))) in b.facts.points.iter().zip(points).enumerate() {
            let want = place(b, mark.x, mark.y);
            // The spec writes four places of a share (three or so of an inch for a one-dimensional master).
            if (x - want.0).abs() > 0.004 || (y - want.1).abs() > 0.004 {
                bad.push(format!("point {}: ({x:.4}, {y:.4}), the spec ({:.4}, {:.4})", i + 1, want.0, want.1));
            }
            let (wx, wy) = leaving(mark.arrival);
            if (dx - wx).abs() > 1e-6 || (dy - wy).abs() > 1e-6 {
                bad.push(format!("point {}: direction ({dx}, {dy}), want ({wx}, {wy})", i + 1));
            }
            if kind != if mark.both { 2.0 } else { 0.0 } {
                bad.push(format!("point {}: type {kind}", i + 1));
            }
        }
        bad
    }));
}

#[test]
fn the_control_handles_stand_where_the_spec_records_them_with_its_behaviour_codes() {
    none(every(|b, us| {
        if us {
            return Vec::new();
        }
        let handles = b.handles();
        if handles.len() != b.facts.handles.len() {
            return vec![format!("{} handles, and the spec counts {}", handles.len(), b.facts.handles.len())];
        }
        let mut bad = Vec::new();
        for (i, (spec, (name, x, y, xcon, ycon))) in b.facts.handles.iter().zip(handles).enumerate() {
            let want = place(b, spec.x, spec.y);
            if (x - want.0).abs() > 0.006 || (y - want.1).abs() > 0.006 {
                bad.push(format!("handle {} {name}: ({x:.4}, {y:.4}), the spec ({:.4}, {:.4})", i + 1, want.0, want.1));
            }
            if (xcon, ycon) != (f64::from(spec.xcon), f64::from(spec.ycon)) {
                bad.push(format!("handle {} {name}: codes ({xcon}, {ycon})", i + 1));
            }
        }
        bad
    }));
}

#[test]
fn the_locks_the_spec_reads_are_on_and_a_menu_has_the_rows_it_lists_in_their_order() {
    none(every(|b, _| {
        let mut bad = Vec::new();
        for lock in b.facts.locks {
            if b.cell(lock) != Some(1.0) && !(*lock == "LockDelete" && b.facts.id.ends_with("vanishing-point")) {
                bad.push(format!("{lock} is {:?}", b.cell(lock)));
            }
        }
        let rows: Vec<String> = b
            .rows("Actions")
            .into_iter()
            .map(|(key, _)| match key {
                RowKey::Name(n) => n.to_string(),
                RowKey::Ix(i) => i.to_string(),
            })
            .collect();
        let want: Vec<String> = b.facts.actions.iter().map(|a| super::figure::row_name(a.label)).collect();
        // The rows are keyed by name, so their order is the order the section holds them in: every one is there, once, in the menu's order.
        if rows != want {
            bad.push(format!("menu rows {rows:?}, want {want:?}"));
        }
        bad
    }));
}

#[test]
fn the_values_the_spec_read_in_user_cells_that_a_figure_shares_are_the_ones_the_figure_starts_with() {
    let mut seen = 0;
    let mut bad = Vec::new();
    for (_, facts) in FAMILIES {
        for fact in facts.iter().filter(|f| mine(f)) {
            let (b, _) = harness::build(fact, false);
            let rows = b.rows("User");
            for (name, value) in fact.user {
                let want = match *value {
                    "TRUE" => 1.0,
                    "FALSE" => 0.0,
                    text => {
                        let (number, unit) = text.split_once(' ').unwrap_or((text, ""));
                        let Ok(number) = number.parse::<f64>() else { continue };
                        match unit {
                            "mm" => number / 25.4,
                            "deg" => number.to_radians(),
                            _ => number,
                        }
                    }
                };
                let Some((_, cells)) = rows.iter().find(|(key, _)| matches!(key, RowKey::Name(n) if n.as_ref() == *name)) else { continue };
                let Some(got) = cells.get("Value").copied() else {
                    bad.push(format!("{}: User.{name} has no Value", fact.id));
                    continue;
                };
                seen += 1;
                if (got - want).abs() > 1e-3 {
                    bad.push(format!("{}: User.{name} is {got}, the spec read {value}", fact.id));
                }
            }
        }
    }
    assert!(seen >= 40, "only {seen} shared values");
    none(bad);
}

#[test]
fn a_figure_resized_to_another_size_stays_a_figure_whose_formulas_all_work() {
    none(every(|b, us| {
        if us {
            return Vec::new();
        }
        let (nw, nh) = (b.width.max(0.1) * 1.7, b.height * 0.6);
        b.write(None, "Width", nw);
        if b.height > 0.0 {
            b.write(None, "Height", nh);
        }
        let mut bad = b.unsettled();
        bad.extend(b.open_fills());
        for (sheet, ix, x, y) in b.vertices() {
            if !(x.is_finite() && y.is_finite() && x.abs() < 100.0 && y.abs() < 100.0) {
                bad.push(format!("sheet {sheet} {ix}: ({x}, {y})"));
            }
        }
        bad
    }));
}

/// Every handle written far beyond the box on each side still leaves a figure whose formulas all work.
#[test]
fn a_handle_written_beyond_the_box_leaves_a_figure_that_still_draws() {
    let mut bad = Vec::new();
    for (_, facts) in FAMILIES {
        for fact in facts.iter().filter(|f| mine(f) && !f.handles.is_empty()) {
            for far in [-50.0, 0.0, 50.0] {
                let (mut b, _) = harness::build(fact, false);
                let names: Vec<String> = b.handles().into_iter().map(|h| h.0).collect();
                for name in &names {
                    b.write(Some(("Control", name)), "X", far);
                    b.write(Some(("Control", name)), "Y", far);
                }
                bad.extend(b.unsettled().into_iter().map(|m| format!("{} at {far}: {m}", fact.id)));
                for (sheet, ix, x, y) in b.vertices() {
                    if !(x.is_finite() && y.is_finite() && x.abs() < 500.0 && y.abs() < 500.0) {
                        bad.push(format!("{} at {far}: sheet {sheet} {ix}: ({x}, {y})", fact.id));
                    }
                }
            }
        }
    }
    none(bad);
}

/// To look at the figures: `B02_SHEETS=/absolute/folder cargo nextest run -p diacraft-engine --lib --run-ignored only -E 'test(a_contact_sheet_of_each_family)'`. Writes one PNG a family,
/// the metric drop of each figure in the order of its facts, eight to a row, each scaled to fit its square.
#[test]
#[ignore = "writes pictures to the folder in B02_SHEETS"]
fn a_contact_sheet_of_each_family_is_written_where_the_environment_says() {
    const CELL: u32 = 160;
    const GAP: u32 = 4;
    const COLUMNS: u32 = 8;
    let Some(folder) = std::env::var_os("B02_SHEETS") else { return };
    let folder = std::path::PathBuf::from(folder);
    for (name, facts) in FAMILIES {
        let shown: Vec<&Facts> = facts.iter().filter(|f| mine(f)).collect();
        let rows = u32::try_from(shown.len()).unwrap().div_ceil(COLUMNS);
        let (width, height) = (COLUMNS * (CELL + GAP) + GAP, rows * (CELL + GAP) + GAP);
        let mut sheet = vec![120_u8; (width * height * 4) as usize];
        for (n, fact) in (0_u32..).zip(shown) {
            let (b, _) = harness::build(fact, false);
            let tile = b.picture(CELL);
            let (x0, y0) = (GAP + (n % COLUMNS) * (CELL + GAP), GAP + (n / COLUMNS) * (CELL + GAP));
            for y in 0..CELL {
                let from = (y * CELL * 4) as usize;
                let to = (((y0 + y) * width + x0) * 4) as usize;
                sheet[to..to + (CELL * 4) as usize].copy_from_slice(&tile[from..from + (CELL * 4) as usize]);
            }
        }
        let png = diacraft_render::export::encode_png(width, height, &sheet, None).unwrap();
        let file = folder.join(format!("{}.png", name.to_lowercase().replace(' ', "-")));
        std::fs::write(file, png).unwrap();
    }
}

/// A write the builder cannot make (here, to a menu row a drawing deleted) is reported, not a debug panic: the build leaves the row as it found it.
#[test]
fn a_finish_that_cannot_write_a_deleted_menu_row_reports_it_without_panicking() {
    use std::sync::Arc;

    use crate::stencil::{Units, build_master_in};
    let spec = crate::stencil::find_master("blocks-raised.square-block").unwrap();
    let mut master = build_master_in(spec, 1, Units::Metric);
    let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Actions").expect("the menu rows");
        let section = Arc::make_mut(section);
        let row = section.rows.iter_mut().find(|r| r.name.as_deref() == Some("AutomaticShadow")).expect("Automatic Shadow");
        let row = Arc::make_mut(row);
        row.del = true;
        row.cells.clear();
    }
    super::finish(spec, Units::Metric, shape);
    let sheet = &shape.sheet;
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Actions").expect("the menu rows");
    let row = section.rows.iter().find(|r| r.name.as_deref() == Some("AutomaticShadow")).expect("Automatic Shadow");
    assert!(row.del, "the deleted row is left deleted");
    assert!(!row.cells.contains_key(&diacraft_doc::CellName::new("Checked")), "nothing was written into it");
}

/// A Blocks drop's instance write the model refuses (here, to a menu row a drawing deleted) is reported, not a debug panic: the row keeps what it had.
#[test]
fn a_blocks_instance_write_to_a_deleted_row_is_reported_not_panicking() {
    use std::sync::Arc;

    use crate::stencil::{Units, build_master_in};
    let spec = crate::stencil::find_master("connectors.dot-and-arrow").unwrap();
    let mut master = build_master_in(spec, 1, Units::Metric);
    let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Actions").expect("the menu rows");
        let section = Arc::make_mut(section);
        let row = section.rows.iter_mut().find(|r| r.name.as_deref() == Some("Right")).expect("Points Right");
        let row = Arc::make_mut(row);
        row.del = true;
        row.cells.clear();
    }
    let change = crate::stencil::hooks::member_change("blocks", spec).expect("Blocks lists the connector");
    change(spec, Units::Metric, shape);
    let sheet = &shape.sheet;
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Actions").expect("the menu rows");
    let row = section.rows.iter().find(|r| r.name.as_deref() == Some("Right")).expect("Points Right");
    assert!(row.del, "the deleted row is left deleted");
    assert!(row.cells.is_empty(), "nothing was written into it: {:?}", row.cells.keys().collect::<Vec<_>>());
}
