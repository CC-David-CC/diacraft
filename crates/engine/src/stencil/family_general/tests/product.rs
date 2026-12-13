//! The General batch through the commands a person and a program use (the specs' M20): the catalogue's names, sizes and order against the specs' own, drops on a US and a
//! metric page, the Quick Shapes against a saved choice, the moved and renamed masters, a perspective solid's handle and depth, the Venn groups, and saves in every format.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_doc::{Document, FormulaSlot, Owner, Resolver, ShapeRef, SheetRef, TextPart};
use serde_json::{Value, json};

use super::{FAMILIES, mine};
use crate::Session;
use crate::draw::actions::{Behaviour, Dialog, Literal, Local};
use crate::stencil::family_general::figure::{Facts, Kind};
use crate::stencil::flowchart_tests::{ink_near, render};
use crate::stencil::hooks::blocks::{FILLED, SHARED_WITH_BLOCKS};
use crate::stencil::look::Flag;
use crate::stencil::{Units, catalogue, find_master, find_master_in, find_stencil};

/// The stencil each family's figures are listed in, and how many Quick Shapes the reference shows above its divider.
const STENCIL_OF: [(&str, &str, usize); 7] = [
    ("Basic", "basic", 8),
    ("Decorative", "decorative", 2),
    ("Blocks", "blocks", 8),
    ("Blocks Raised", "blocks-raised", 10),
    ("Blocks With Perspective", "blocks-perspective", 12),
    ("Graph and Math", "graph-math", 2),
    ("Venn", "venn", 4),
];

fn facts_of(family: &str) -> &'static [Facts] {
    FAMILIES.iter().find(|(name, _)| *name == family).map(|(_, facts)| *facts).unwrap()
}

/// The US Letter landscape drawing the render helpers measure (`flowchart_tests`): `file.new` follows the system's measurement region and starts portrait.
fn session() -> Session {
    crate::stencil::flowchart_tests::blank()
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().next().unwrap().id
}

fn metric(s: &mut Session) {
    let page = page(s);
    run(s, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
}

/// Drops the master named `master` of `stencil` and gives the answer.
fn drop_in(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> Value {
    let page = page(s);
    run(s, "shape.drop", json!({"stencil": stencil, "master": master, "x": x, "y": y, "page": page}))
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn top(doc: &Document, id: u32) -> ShapeRef {
    let page = doc.pages.iter().next().unwrap().id;
    doc.find_shape(Owner::Page(page), id).unwrap()
}

/// The `X` and `Y` of every row of every `Geometry` section of the shape `id` and its members, in order, in the frame of each sheet.
fn vertices(doc: &Document, id: u32) -> Vec<(usize, f64, f64)> {
    let at = top(doc, id);
    let members = doc.shape(&at).map_or(0, |s| s.children.len());
    let res = Resolver::new(doc);
    let mut out = Vec::new();
    let sheets = std::iter::once(at.clone()).chain((0..members).map(|k| at.child(u32::try_from(k).unwrap())));
    for (k, shape) in sheets.enumerate() {
        let sheet = SheetRef::Shape(shape);
        for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
            for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
                let number = |n: &str| {
                    let addr = diacraft_doc::CellAddr::in_row("Geometry", key.ix, row.key.clone(), n);
                    res.resolve(&sheet, &addr).and_then(|r| r.value.cell?.value.as_ref()?.number())
                };
                if let (Some(x), Some(y)) = (number("X"), number("Y")) {
                    out.push((k, x, y));
                }
            }
        }
    }
    out
}

/// A cell of the shape `id` as `sheet.cell` answers it, a length in inches.
fn inches(s: &mut Session, id: u32, cell: &str) -> f64 {
    let page = page(s);
    let answer = run(s, "sheet.cell", json!({"id": id, "page": page, "cell": cell}));
    let shown = answer["value"].as_f64().or_else(|| answer["value"].as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN);
    match answer["unit"].as_str() {
        Some("MM") => shown / 25.4,
        Some("PT") => shown / 72.0,
        _ => shown,
    }
}

/// Resizes the shape `id` in its place: the corner at the origin of its frame stays where it is.
fn resize(s: &mut Session, id: u32, width: f64, height: f64) {
    let x = inches(s, id, "PinX") - inches(s, id, "LocPinX");
    let y = inches(s, id, "PinY") - inches(s, id, "LocPinY");
    let page = page(s);
    run(s, "shape.resize", json!({"page": page, "id": id, "x": x, "y": y, "width": width, "height": height}));
}

#[test]
fn the_catalogue_lists_each_master_with_the_name_the_order_and_the_sizes_its_spec_records() {
    let mut bad = Vec::new();
    for (family, stencil, quick) in STENCIL_OF {
        let spec = find_stencil(stencil).unwrap_or_else(|| panic!("{stencil} ships"));
        let mut facts: Vec<&Facts> = facts_of(family).iter().filter(|f| mine(f)).collect();
        facts.sort_by_key(|f| f.place);
        let listed: Vec<&str> = spec.listed().map(|m| m.id).collect();
        let own: Vec<&str> = facts.iter().map(|f| f.id).collect();
        // Decorative Shapes keeps DiaCraft's own two after the observed ones, and Blocks lists the thirteen connectors it shares with Connectors after its own.
        let want: Vec<&str> = match stencil {
            "decorative" => own.iter().copied().chain(["decorative.star-8", "decorative.burst"]).collect(),
            "blocks" => own.iter().copied().chain(SHARED_WITH_BLOCKS).collect(),
            _ => own.clone(),
        };
        if listed != want {
            bad.push(format!("{stencil}: lists {listed:?}, the spec {want:?}"));
        }
        for f in &facts {
            let m = find_master_in(spec, f.name).unwrap_or_else(|| panic!("{stencil}: no master named {}", f.name));
            if m.id != f.id {
                bad.push(format!("{stencil}: `{}` finds {}, not {}", f.name, m.id, f.id));
            }
            let (w, h) = f.metric_inches();
            // A one-dimensional descriptor has a length and no height: its frame says the figure's own.
            let h = if f.one_d() { 0.0 } else { h };
            let (uw, uh) = if f.one_d() { (f.us_inches().0, 0.0) } else { f.us_inches() };
            let metric = if m.has_unit_sizes() { m.size_in(Units::Metric) } else { (m.width, m.height) };
            let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
            if !near(metric, (w, h)) {
                bad.push(format!("{}: metric {metric:?}, the spec ({w}, {h})", f.id));
            }
            if !near(m.size_in(Units::Us), (uw, uh)) {
                bad.push(format!("{}: US {:?}, the spec ({uw}, {uh})", f.id, m.size_in(Units::Us)));
            }
            if m.has_unit_sizes() != f.us_in.is_some() {
                bad.push(format!("{}: US size known {}, variants {}", f.id, f.us_in.is_some(), m.has_unit_sizes()));
            }
            let words = catalogue::current().keywords(m.id);
            if words != f.search {
                bad.push(format!("{}: search words {words:?}, want {:?}", f.id, f.search));
            }
        }
        let mut reference: Vec<&Facts> = facts_of(family).iter().collect();
        reference.sort_by_key(|f| f.reference_place);
        let want: Vec<&str> = reference.iter().take(quick).map(|f| f.id).collect();
        let got = spec.default_quick().map(|ids| ids.to_vec()).unwrap_or_default();
        if got != want {
            bad.push(format!("{stencil}: Quick Shapes {got:?}, the reference {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn every_master_drops_by_its_name_on_a_us_page_and_a_metric_page_at_its_size_there() {
    for units in [Units::Us, Units::Metric] {
        let mut s = session();
        if units == Units::Metric {
            metric(&mut s);
        }
        for (family, stencil, _) in STENCIL_OF {
            for (n, f) in facts_of(family).iter().filter(|f| mine(f)).enumerate() {
                let (x, y) = ((n % 6) as f64 * 1.3 + 1.0, (n / 6) as f64 * 0.9 + 1.0);
                let answer = drop_in(&mut s, stencil, f.name, x, y);
                let m = find_master_in(find_stencil(stencil).unwrap(), f.id).unwrap();
                let (w, h) = m.size_in(units);
                let width = answer["width"].as_f64().unwrap();
                // A slanted line's recorded length is rounded: its ends are the spec's vector.
                let near = if f.vector_mm.is_some_and(|(_, up)| up != 0.0) { 1e-4 } else { 1e-6 };
                assert!((width - w).abs() < near, "{} {units:?}: width {width}, want {w}", f.id);
                if !f.one_d() {
                    let height = answer["height"].as_f64().unwrap();
                    assert!((height - h).abs() < 1e-6, "{} {units:?}: height {height}, want {h}", f.id);
                }
                let id = id_of(&answer);
                assert!(!vertices(s.document().unwrap(), id).is_empty(), "{} {units:?}: it draws", f.id);
            }
        }
    }
}

#[test]
fn a_saved_choice_of_basic_shapes_quick_shapes_wins_over_the_reference_eight_through_a_reopen() {
    let group = |s: &mut Session| -> Vec<String> {
        let answer = run(s, "stencil.quick", json!({"stencil": "basic"}));
        answer["stencils"][0]["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
    };
    let default = ["rectangle", "square", "circle", "ellipse", "right_triangle", "triangle", "rotated_triangle", "pentagon"];
    let mut s = session();
    assert_eq!(group(&mut s), default);
    run(&mut s, "stencil.remove_quick", json!({"stencil": "basic", "master": "square"}));
    run(&mut s, "stencil.add_quick", json!({"stencil": "basic", "master": "5-Point Star", "at": 0}));
    let chosen = ["decorative.star-5", "rectangle", "circle", "ellipse", "right_triangle", "triangle", "rotated_triangle", "pentagon"];
    assert_eq!(group(&mut s), chosen);
    let dir = std::env::temp_dir().join(format!("diacraft-b02-quick-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["quick.diacraft", "quick.vsdx", "quick.odg"] {
        let path = dir.join(name);
        run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
        let mut other = Session::new();
        run(&mut other, "file.open", json!({"path": path.to_str().unwrap()}));
        assert_eq!(group(&mut other), chosen, "{name}");
        assert_eq!(run(&mut other, "stencil.reset", json!({"stencil": "basic"}))["changed"], true, "{name}");
        assert_eq!(group(&mut other), default, "{name}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_moved_stars_and_cross_and_the_ribbon_are_found_by_their_former_ids_and_names() {
    let (basic, decorative) = (find_stencil("basic").unwrap(), find_stencil("decorative").unwrap());
    for (key, id) in [
        ("decorative.star-5", "decorative.star-5"),
        ("5-Point Star", "decorative.star-5"),
        ("decorative.star-6", "decorative.star-6"),
        ("6-Point Star", "decorative.star-6"),
        ("decorative.cross", "decorative.cross"),
        ("Cross", "decorative.cross"),
    ] {
        assert_eq!(find_master_in(decorative, key).map(|m| m.id), Some(id), "decorative: {key}");
        assert_eq!(find_master_in(basic, key).map(|m| m.id), Some(id), "basic: {key}");
    }
    for (key, id) in [
        ("star_5", "decorative.star-5"),
        ("star_6", "decorative.star-6"),
        ("cross", "decorative.cross"),
        ("Ribbon", "decorative.ribbon"),
        ("Up Ribbon", "decorative.ribbon"),
        ("decorative.up-ribbon", "decorative.ribbon"),
        ("decorative.ribbon", "decorative.ribbon"),
    ] {
        assert_eq!(find_master(key).map(|m| m.id), Some(id), "{key}");
    }
    assert_eq!(find_master("decorative.star-5").map(|m| m.guid()).unwrap(), "{D1AC0004-0000-4000-8000-000000000001}", "the identity it had");
    for kept in ["decorative.star-8", "decorative.burst"] {
        assert!(decorative.listed().any(|m| m.id == kept), "{kept} stays in Decorative Shapes");
    }
}

#[test]
fn a_perspective_solids_far_corners_follow_its_vanishing_point_and_its_depth() {
    let mut s = session();
    let id = id_of(&drop_in(&mut s, "blocks-perspective", "Block", 4.0, 4.0));
    let (w, h) = (inches(&mut s, id, "Width"), inches(&mut s, id, "Height"));
    // The far corner of the front's top left corner is that corner taken toward the vanishing point by the depth.
    let far = |vx: f64, vy: f64, depth: f64| (depth * vx, h + depth * (vy - h));
    let (vx, vy) = (inches(&mut s, id, "Controls.Row_1"), inches(&mut s, id, "Controls.Row_1.Y"));
    let holds = |s: &Session, (x, y): (f64, f64)| {
        vertices(s.document().unwrap(), id).iter().any(|(k, px, py)| *k > 0 && (px - x).abs() < 1e-6 && (py - y).abs() < 1e-6)
    };
    assert!(holds(&s, far(vx, vy, 0.2)), "a depth of 20% on drop: {:?}", far(vx, vy, 0.2));
    let page = page(&s);
    run(
        &mut s,
        "sheet.set_cells",
        json!({"page": page, "id": id, "writes": [{"cell": "Controls.Row_1", "formula": "0.1 in"}, {"cell": "Controls.Row_1.Y", "formula": "-1 in"}]}),
    );
    assert!(holds(&s, far(0.1, -1.0, 0.2)), "the vanishing point moved");
    run(&mut s, "shapedata.set", json!({"page": page, "id": id, "row": "Depth", "value": "50%"}));
    assert!(holds(&s, far(0.1, -1.0, 0.5)), "the depth chosen");
    resize(&mut s, id, w * 2.0, h);
    assert!((inches(&mut s, id, "Width") - w * 2.0).abs() < 1e-6);
}

#[test]
fn a_venn_set_diagram_is_a_group_whose_regions_each_take_text() {
    let mut s = session();
    for name in ["2-sets Venn diagram", "3-sets Venn diagram", "Onion Diagram"] {
        let members = facts_of("Venn").iter().find(|f| f.name == name).map(|f| match f.kind {
            Kind::Group(n) => usize::from(n),
            _ => 0,
        });
        let members = members.unwrap();
        let id = id_of(&drop_in(&mut s, "venn", name, 4.0, 4.0));
        let at = top(s.document().unwrap(), id);
        let shape = s.document().unwrap().shape(&at).unwrap().clone();
        assert_eq!(shape.children.len(), members, "{name}");
        let page = page(&s);
        for (k, member) in shape.children.iter().enumerate() {
            run(&mut s, "shape.set_text", json!({"page": page, "id": member.id, "text": format!("region {k}")}));
        }
        let at = top(s.document().unwrap(), id);
        let shape = s.document().unwrap().shape(&at).unwrap().clone();
        for (k, member) in shape.children.iter().enumerate() {
            let parts = member.text.as_ref().map(|t| t.parts.as_slice()).unwrap_or_default();
            let text: String = parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect();
            assert_eq!(text, format!("region {k}"), "{name}");
        }
    }
}

/// What a save keeps of one dropped figure: its master's name, every vertex it draws (a kind and two coordinates rounded to a ten-thousandth) and its count of members.
type Kept = (String, Vec<(usize, i64, i64)>, usize);

/// What a save must keep of each dropped figure: its box, its members, its connection points and handles, and every vertex it draws.
fn kept(s: &Session) -> Vec<Kept> {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().next().unwrap();
    page.shapes
        .iter()
        .map(|shape| {
            let round = |v: f64| (v * 1.0e4).round() as i64;
            let drawn = vertices(doc, shape.id).into_iter().map(|(k, x, y)| (k, round(x), round(y))).collect();
            let name = shape.name_u.as_deref().unwrap_or_default().split('.').next().unwrap_or_default().to_owned();
            (name, drawn, shape.children.len())
        })
        .collect()
}

/// The specs' M20, through the commands: each master's drop lists the shown right-click items its spec records, in order, and holds the protection cells it records.
#[test]
fn each_dropped_master_lists_the_shown_menu_items_of_its_spec_in_order_and_holds_its_locks() {
    let mut bad = Vec::new();
    let mut s = session();
    for (family, stencil, _) in STENCIL_OF {
        for (n, f) in facts_of(family).iter().filter(|f| mine(f)).enumerate() {
            let (x, y) = ((n % 6) as f64 * 1.3 + 1.0, (n / 6) as f64 * 0.9 + 1.0);
            let id = id_of(&drop_in(&mut s, stencil, f.name, x, y));
            let page = page(&s);
            let menu = run(&mut s, "shape.actions", json!({"id": id, "page": page}));
            let got: Vec<&str> = menu["items"].as_array().unwrap().iter().filter_map(|item| item["label"].as_str()).collect();
            let want: Vec<&str> = f.actions.iter().filter(|a| !a.hidden).map(|a| a.label).collect();
            if got != want {
                bad.push(format!("{}: shows {got:?}, the spec {want:?}", f.id));
            }
            for lock in f.locks {
                if (inches(&mut s, id, lock) - 1.0).abs() > 1e-9 {
                    bad.push(format!("{}: {lock} is off", f.id));
                }
            }
        }
    }
    nothing_lost(&bad);
}

/// Every formula of the built master of a figure and its members, the menu's rows left out (a tick only mirrors a cell).
fn formulas(f: &'static Facts) -> Vec<String> {
    let built = crate::stencil::family_general::figure::harness_tests::build(f, false).0;
    let shape = built.doc.shape(&ShapeRef::top(Owner::Master(1), 0)).unwrap();
    let mut out = Vec::new();
    for s in std::iter::once(shape).chain(shape.children.iter()) {
        let in_sections = s
            .sheet
            .sections
            .iter()
            .filter(|section| section.name.as_str() != "Actions")
            .flat_map(|section| section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values())));
        for cell in s.sheet.cells.values().chain(in_sections) {
            if let FormulaSlot::Local(parsed) = &cell.formula {
                out.push(parsed.source.to_string());
            }
        }
    }
    out
}

/// The number a `User` cell of the shape `id` holds, a boolean as 0 or 1.
fn held(s: &mut Session, id: u32, name: &str) -> f64 {
    let page = page(s);
    let answer = run(s, "sheet.cell", json!({"id": id, "page": page, "cell": format!("User.{name}")}));
    let value = &answer["value"];
    value
        .as_f64()
        .or_else(|| value.as_bool().map(|on| f64::from(u8::from(on))))
        .or_else(|| {
            value.as_str().and_then(|t| {
                if t.eq_ignore_ascii_case("true") {
                    Some(1.0)
                } else if t.eq_ignore_ascii_case("false") {
                    Some(0.0)
                } else {
                    t.parse().ok()
                }
            })
        })
        .unwrap_or(f64::NAN)
}

/// The item of the shortcut menu of the shape `id` that names the row `row`, if the menu shows it.
fn menu_item(s: &mut Session, id: u32, row: &str) -> Option<Value> {
    let page = page(s);
    let menu = run(s, "shape.actions", json!({"id": id, "page": page}));
    menu["items"].as_array().unwrap().iter().find(|item| item["row"].as_str().is_some_and(|r| r.eq_ignore_ascii_case(row))).cloned()
}

/// Every declared effect runs from the shortcut menu (`shape.run_action`) on a dropped figure: each shown row can be chosen, a choice and a toggle write their cell and read
/// ticked as the cell says, a change is one undo step, a dialog names its Shape Data rows and writes nothing, and a formula of the figure reads each cell an effect writes.
#[test]
fn every_declared_menu_effect_runs_from_the_shortcut_menu_of_the_dropped_figure() {
    let (mut declared, mut hidden) = (0, 0);
    let mut bad = Vec::new();
    for (family, stencil, _) in STENCIL_OF {
        for f in facts_of(family).iter().filter(|f| mine(f)) {
            let spec = find_master_in(find_stencil(stencil).unwrap(), f.id).unwrap();
            let rows = spec.catalog().map_or(&[][..], |c| c.actions);
            if rows.iter().all(|r| r.does.is_none()) {
                continue;
            }
            let read = formulas(f);
            let mut s = session();
            let id = id_of(&drop_in(&mut s, stencil, f.name, 4.0, 4.0));
            let page = page(&s);
            for row in rows {
                let Some(does) = row.does else { continue };
                declared += 1;
                let said = format!("{} {}", f.id, row.menu);
                if !matches!(row.invisible, Flag::Off) {
                    let refused = s.execute("shape.run_action", &json!({"id": id, "page": page, "row": row.row})).map(|answer| answer.to_string());
                    if !refused.as_ref().is_err_and(|e| e.to_string().contains("is not on the shape's menu")) {
                        bad.push(format!("{said}: a hidden row answers {refused:?}"));
                    }
                    hidden += 1;
                    continue;
                }
                let Some(item) = menu_item(&mut s, id, row.row) else {
                    bad.push(format!("{said}: not on the menu"));
                    continue;
                };
                if item["enabled"] != true {
                    bad.push(format!("{said}: {}", item["why"]));
                    continue;
                }
                let name = match does {
                    Behaviour::Choose { cell: Local::User(name), .. }
                    | Behaviour::Toggle { cell: Local::User(name) }
                    | Behaviour::Step { cell: Local::User(name), .. } => name,
                    Behaviour::Open(Dialog::ShapeData(fields)) => {
                        let revision = s.revision();
                        let answer = run(&mut s, "shape.run_action", json!({"id": id, "page": page, "row": row.row}));
                        if answer["opens"] != "ask_shape_data" || answer["rows"] != json!(fields) || s.revision() != revision {
                            bad.push(format!("{said}: {answer}"));
                        }
                        continue;
                    }
                    other => {
                        bad.push(format!("{said}: {other:?}"));
                        continue;
                    }
                };
                if !read.iter().any(|formula| formula.contains(&format!("User.{name}"))) {
                    bad.push(format!("{said}: no formula reads User.{name}"));
                }
                let before = held(&mut s, id, name);
                let was_ticked = item["checked"] == true;
                let answer = run(&mut s, "shape.run_action", json!({"id": id, "page": page, "row": row.row}));
                let after = held(&mut s, id, name);
                let changed = (after - before).abs() > 1e-9;
                if answer["changed"] != changed {
                    bad.push(format!("{said}: {name} {before} to {after}, answered {answer}"));
                }
                let ticked = menu_item(&mut s, id, row.row).is_some_and(|item| item["checked"] == true);
                let (want, tick) = match does {
                    Behaviour::Choose { value: Literal::Bool(on), .. } => (Some(f64::from(u8::from(on))), Some(true)),
                    Behaviour::Choose { value: Literal::Number(n), .. } => (Some(n), Some(true)),
                    // A tick says the option is on, which for some items is the cell being off: it turns over with the cell.
                    Behaviour::Toggle { .. } => (Some(1.0 - before), Some(!was_ticked)),
                    _ => (None, None),
                };
                if want.is_some_and(|want| (after - want).abs() > 1e-9) || tick.is_some_and(|tick| tick != ticked) {
                    bad.push(format!("{said}: {name} {before} to {after}, ticked {ticked}"));
                }
                if changed {
                    run(&mut s, "edit.undo", json!({}));
                    if (held(&mut s, id, name) - before).abs() > 1e-9 {
                        bad.push(format!("{said}: undo leaves {name} changed"));
                    }
                    run(&mut s, "edit.redo", json!({}));
                }
            }
        }
    }
    nothing_lost(&bad);
    assert_eq!(declared, 212, "the rows the catalogue declares");
    assert!(hidden > 0 && hidden < declared, "declared rows the menu hides: {hidden} of {declared}");
}

/// The groups whose drop turns the group (spec M8): an `.odg` save writes them.
const TURNED_GROUPS: [&str; 11] = [
    "decorative.horizontal-scroll",
    "blocks-raised.vertical-bar",
    "blocks-raised.up-arrow",
    "blocks-raised.down-arrow",
    "blocks-raised.up-down-arrow",
    "blocks-raised.up-arrow-open",
    "blocks-raised.down-arrow-open",
    "blocks-raised.elbow-2",
    "blocks-perspective.arrow-up",
    "blocks-perspective.arrow-down",
    "blocks-perspective.up-down-arrow",
];

/// A metric drawing with every figure of the batch dropped but those of `leave_out`, every third one resized.
fn dropped_figures(leave_out: &[&str]) -> Session {
    let mut s = session();
    metric(&mut s);
    for (family, stencil, _) in STENCIL_OF {
        for (n, f) in facts_of(family).iter().filter(|f| mine(f) && !leave_out.contains(&f.id)).enumerate() {
            let (x, y) = ((n % 6) as f64 * 1.3 + 1.0, (n / 6) as f64 * 0.9 + 1.0);
            let id = id_of(&drop_in(&mut s, stencil, f.name, x, y));
            let (w, h) = (inches(&mut s, id, "Width"), inches(&mut s, id, "Height"));
            // A line and a mark of no size are not resized by their box.
            if !f.one_d() && w > 0.0 && h > 0.0 && n % 3 == 0 {
                let tall = if f.locks.contains(&"LockAspect") { 1.5 } else { 0.75 };
                resize(&mut s, id, w * 1.5, h * tall);
            }
        }
    }
    s
}

/// Saves the drawing as each of `names` and reads each again: the warnings, and the figures that draw other than they did.
fn saved_and_read_again(s: &mut Session, folder: &str, names: &[&str]) -> Vec<String> {
    let before = kept(s);
    let dir = std::env::temp_dir().join(format!("diacraft-b02-{folder}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut bad = Vec::new();
    for name in names {
        let path = dir.join(name);
        let saved = run(s, "file.save_as", json!({"path": path.to_str().unwrap()}));
        if saved["warnings"].as_array().is_some_and(|w| !w.is_empty()) {
            bad.push(format!("{name}: {}", saved["warnings"]));
        }
        let mut other = Session::new();
        run(&mut other, "file.open", json!({"path": path.to_str().unwrap()}));
        let after = kept(&other);
        assert_eq!(after.len(), before.len(), "{name}");
        for (a, b) in before.iter().zip(&after) {
            if a.1 != b.1 || a.2 != b.2 {
                bad.push(format!("{name}: {} draws {} vertices and {} members, read {} and {}", a.0, a.1.len(), a.2, b.1.len(), b.2));
            }
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
    bad
}

#[track_caller]
fn nothing_lost(bad: &[String]) {
    assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn every_figure_saved_as_diacraft_and_vsdx_and_read_again_draws_what_it_drew_before_and_after_a_resize() {
    let mut s = dropped_figures(&[]);
    nothing_lost(&saved_and_read_again(&mut s, "all", &["all.diacraft", "all.vsdx"]));
}

/// Groups whose members do not fill their box, as the spec records them (M4): the faces' eyes are smaller than the face the group draws, and the Venn captions stand beside the circles. A
/// `draw:g` has no frame, and **DiaCraft's document file keeps such a group's frame**, so the file reads back as the session had it and the save says nothing of it; other
/// programs read the group as the box of its members.
const FRAMES_KEPT: [&str; 5] = [
    "decorative.smiling-face",
    "decorative.neutral-face",
    "decorative.frowning-face",
    "venn.2-sets-venn-with-caption",
    "venn.3-sets-venn-with-caption",
];

/// The perspective stencil's Vanishing point has no size, and an `.odg` outline needs one.
const NO_SIZE: &str = "blocks-perspective.vanishing-point";

#[test]
fn every_other_figure_saved_as_odg_and_read_again_draws_what_it_drew_before_and_after_a_resize_with_no_warning() {
    let leave_out: Vec<&str> = LINE_GROUPS.iter().chain(&[NO_SIZE]).copied().collect();
    let mut s = dropped_figures(&leave_out);
    nothing_lost(&saved_and_read_again(&mut s, "odg", &["figures.odg"]));
}

/// Drops `id` alone, saves it as `.odg` and reads it again: the one line `saved_and_read_again` gives is the save's warnings, since the drawing reads back as it was.
fn odg_warnings(id: &str, folder: &str) -> String {
    let (family, stencil, _) = STENCIL_OF.iter().find(|(family, ..)| facts_of(family).iter().any(|f| f.id == id)).unwrap();
    let name = facts_of(family).iter().find(|f| f.id == id).unwrap().name;
    let mut s = session();
    drop_in(&mut s, stencil, name, 4.0, 4.0);
    let mut lost = saved_and_read_again(&mut s, folder, &["one.odg"]);
    assert_eq!(lost.len(), 1, "{id}: {lost:?}: the drawing reads back as it was, with the save's warnings");
    lost.remove(0)
}

/// Each group whose members do not fill it, dropped alone and resized or not, saved as `.odg`, says nothing and reads back as it was: what it draws, its members, and
/// its frame (until a later change the save said the frame was not kept, and the faces read back in the box of their eyes).
#[test]
fn a_group_whose_members_do_not_fill_it_saved_as_odg_keeps_its_frame_and_is_read_back_as_it_was() {
    for id in FRAMES_KEPT {
        let (family, stencil, _) = STENCIL_OF.iter().find(|(family, ..)| facts_of(family).iter().any(|f| f.id == id)).unwrap();
        let name = facts_of(family).iter().find(|f| f.id == id).unwrap().name;
        for resized in [false, true] {
            let mut s = session();
            let shape = id_of(&drop_in(&mut s, stencil, name, 4.0, 4.0));
            if resized {
                let (w, h) = (inches(&mut s, shape, "Width"), inches(&mut s, shape, "Height"));
                resize(&mut s, shape, w * 1.5, h * 0.75);
            }
            let frame = |s: &mut Session, shape: u32| ["PinX", "PinY", "Width", "Height"].map(|cell| inches(s, shape, cell));
            let before = frame(&mut s, shape);
            let dir = std::env::temp_dir().join(format!("diacraft-groupframe-{}-{}-{resized}", std::process::id(), id.replace('.', "-")));
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("one.odg");
            let saved = run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
            assert_eq!(saved["warnings"].as_array().map_or(0, Vec::len), 0, "{id}, resized {resized}: {saved}");
            let mut other = Session::new();
            run(&mut other, "file.open", json!({"path": path.to_str().unwrap()}));
            let drawn = |s: &Session| kept(s).into_iter().map(|(_, vertices, members)| (vertices, members)).collect::<Vec<_>>();
            assert_eq!(drawn(&other), drawn(&s), "{id}, resized {resized}: it draws what it drew, with its members");
            let read = other.document().unwrap().pages.iter().next().unwrap().shapes.iter().next().unwrap().id;
            let after = frame(&mut other, read);
            assert!(
                before.iter().zip(&after).all(|(a, b)| (a - b).abs() < 1e-6),
                "{id}, resized {resized}: the frame {before:?} reads back as {after:?}"
            );
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }
}

#[test]
fn the_vanishing_points_mark_of_no_size_is_written_as_a_rectangle_in_odg_and_read_back_as_it_was() {
    let warnings = odg_warnings(NO_SIZE, "no-size");
    assert_eq!(warnings.matches("written as a rectangle").count(), 1, "{warnings}");
}

/// The one-dimensional figures drawn as groups, which an `.odg` save does not write yet (`docs/gaps.md`).
const LINE_GROUPS: [&str; 4] =
    ["blocks.1d-single", "blocks.1d-single-open", "blocks-perspective.1d-left-right-arrow", "blocks-perspective.1d-up-down-arrow"];

#[test]
fn a_one_dimensional_group_is_refused_by_an_odg_save_in_words_with_nothing_written() {
    let dir = std::env::temp_dir().join(format!("diacraft-b02-line-groups-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for id in LINE_GROUPS {
        let spec = find_master(id).unwrap();
        let stencil = STENCIL_OF.iter().find(|(family, ..)| facts_of(family).iter().any(|f| f.id == id)).unwrap().1;
        let mut s = session();
        drop_in(&mut s, stencil, spec.name, 4.0, 4.0);
        let path = dir.join("lines.odg");
        let refused = s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).expect_err(id).to_string();
        assert!(refused.contains("a new line or connector that is a group"), "{id}: {refused}");
        assert!(!path.exists(), "{id}: nothing is written");
        assert_eq!(s.history().unwrap().undo_len(), 1, "{id}: the drop is still the one step");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Each figure whose drop turns its group is saved as `.odg` with no warning, read back with the group's frame, turn and flips as made and drawing what it
/// drew, and saved again with no edit. (Before, each was refused in words: "a group that is turned or flipped".)
#[test]
fn each_figure_whose_drop_turns_its_group_is_saved_as_odg_and_read_back_as_made() {
    let dir = std::env::temp_dir().join(format!("diacraft-b02-turned-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // The pose as the drawing holds it: radians, inches and the flips.
    let pose = |doc: &Document, id: u32| {
        let sheet = SheetRef::Shape(top(doc, id));
        ["PinX", "PinY", "Width", "Height", "Angle", "FlipX", "FlipY"].map(|cell| {
            let found = Resolver::new(doc).resolve(&sheet, &diacraft_doc::CellAddr::direct(cell));
            found.and_then(|r| r.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
        })
    };
    for id in TURNED_GROUPS {
        let spec = find_master(id).unwrap();
        let stencil = STENCIL_OF.iter().find(|(family, ..)| facts_of(family).iter().any(|f| f.id == id)).unwrap().1;
        let mut s = session();
        let shape = id_of(&drop_in(&mut s, stencil, spec.name, 4.0, 4.0));
        let (before, drawn) = (pose(s.document().unwrap(), shape), vertices(s.document().unwrap(), shape));
        assert!(before[4].abs() > 0.1, "{id}: the drop turns the group: {before:?}");
        let path = dir.join(format!("{}.odg", id.replace('.', "-")));
        let saved = run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
        assert_eq!(saved["warnings"].as_array().map_or(0, Vec::len), 0, "{id}: {saved}");
        let mut other = Session::new();
        run(&mut other, "file.open", json!({"path": path.to_str().unwrap()}));
        let read = other.document().unwrap().pages.iter().next().unwrap().shapes.iter().next().unwrap().id;
        let after = pose(other.document().unwrap(), read);
        assert!(before.iter().zip(&after).all(|(a, b)| (a - b).abs() < 1e-6), "{id}: {before:?} reads back as {after:?}");
        let again = vertices(other.document().unwrap(), read);
        assert_eq!(again.len(), drawn.len(), "{id}");
        assert!(
            drawn.iter().zip(&again).all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() < 1e-3 && (a.2 - b.2).abs() < 1e-3),
            "{id}: {drawn:?} {again:?}"
        );
        let resaved = run(&mut other, "file.save", json!({}));
        assert_eq!(resaved["edited"], false, "{id}: a save of what was read is no edit: {resaved}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A figure whose members lie on the group's own figure draws them over it: the eyes of a face, the lid of a cylinder.
#[test]
fn a_faces_eyes_and_a_cylinders_lid_are_drawn_over_the_figure_under_them() {
    let mut s = session();
    let face = id_of(&drop_in(&mut s, "decorative", "Smiling Face", 2.0, 4.0));
    let can = id_of(&drop_in(&mut s, "basic", "Can", 6.0, 4.0));
    let size = |s: &mut Session, id: u32| (inches(s, id, "Width"), inches(s, id, "Height"));
    let (fw, fh) = size(&mut s, face);
    let (cw, ch) = size(&mut s, can);
    let rim = inches(&mut s, can, "User.Rim");
    let drawn = render(&s);
    // The right edge of each eye, 0.075 of the face's width right of its middle at 0.35 and 0.65 across and 0.65 up.
    for across in [0.35, 0.65] {
        let eye = (2.0 - fw / 2.0 + (across + 0.075) * fw, 4.0 - fh / 2.0 + 0.65 * fh);
        assert!(ink_near(&drawn, eye) > 0, "an eye at {eye:?}");
    }
    // The lowest point of the lid, which the body's own drawing covers.
    let lid = (6.0, 4.0 - ch / 2.0 + ch - 2.0 * rim);
    assert!(cw > 0.0 && ink_near(&drawn, lid) > 0, "the lid's near edge at {lid:?}");
}

#[test]
fn the_vanishing_point_keeps_its_identity_and_its_size_of_nothing_and_drops_and_previews_as_numbers() {
    let spec = find_master("blocks-perspective.vanishing-point").unwrap();
    assert_eq!(spec.guid(), "{D1AC0142-0000-4000-8000-000000000013}");
    assert_eq!((spec.size_in(Units::Us), spec.size_in(Units::Metric)), ((0.0, 0.0), (0.0, 0.0)));
    for units in [Units::Us, Units::Metric] {
        let mut s = session();
        if units == Units::Metric {
            metric(&mut s);
        }
        let answer = drop_in(&mut s, "blocks-perspective", "Vanishing point", 4.0, 4.0);
        assert_eq!((answer["width"].as_f64(), answer["height"].as_f64()), (Some(0.0), Some(0.0)), "{units:?}");
        let id = id_of(&answer);
        let doc = s.document().unwrap();
        assert!(vertices(doc, id).iter().all(|(_, x, y)| x.is_finite() && y.is_finite()), "{units:?}");
        let points = crate::draw::connection_points(doc, 1, id);
        assert_eq!(points.len(), 1, "{units:?}");
        assert!((points[0].x - 4.0).abs() < 1e-9 && (points[0].y - 4.0).abs() < 1e-9, "{units:?}: {points:?}");
        let preview = crate::snap::drop_preview(doc, 1, crate::snap::DropMaster::Stock(spec), (4.0, 4.0)).unwrap();
        assert_eq!((preview.width(), preview.height()), (0.0, 0.0), "{units:?}");
        assert_eq!(preview.points_at((4.0, 4.0)).len(), 1, "{units:?}");
        let drawn = render(&s);
        assert!(drawn.skipped.is_empty(), "{units:?}: {:?}", drawn.skipped);
        assert!(ink_near(&drawn, (4.0, 4.0)) > 0, "{units:?}: the mark shows where it was dropped");
    }
}

/// The six one-dimensional figures with a height or a slope hold frames of their own (GEN-1D-1): each drops with its ends its length apart along its line, centred on the drop, on a US page
/// and a metric one, the width that length and the height the figure's; the root drops with No Fill, a perspective arrow's faces keep their fills, and an end moved turns and stretches it.
#[test]
fn the_one_dimensional_figures_with_frames_of_their_own_drop_between_their_ends_with_no_fill_on_the_root() {
    let framed = [
        ("Blocks", "blocks", "blocks.1d-single"),
        ("Blocks", "blocks", "blocks.1d-double"),
        ("Blocks", "blocks", "blocks.1d-single-open"),
        ("Blocks With Perspective", "blocks-perspective", "blocks-perspective.1d-left-right-arrow"),
        ("Blocks With Perspective", "blocks-perspective", "blocks-perspective.1d-up-down-arrow"),
        ("Graph and Math", "graph-math", "graph-math.multi-line"),
    ];
    let mut bad = Vec::new();
    for units in [Units::Us, Units::Metric] {
        for (family, stencil, id) in framed {
            let f = facts_of(family).iter().find(|f| f.id == id).unwrap();
            let mut s = session();
            if units == Units::Metric {
                metric(&mut s);
            }
            let shape = id_of(&drop_in(&mut s, stencil, f.name, 4.0, 4.0));
            let said = format!("{id} {units:?}");
            let (long, high) = if units == Units::Us && f.us_in.is_some() { f.us_inches() } else { f.metric_inches() };
            // Multi-Line has no height, and its metric facts give the length of the line along its slope.
            let (vx, vy) = f.vector_mm.unwrap();
            let [bx, by, ex, ey, width, height, angle] =
                ["BeginX", "BeginY", "EndX", "EndY", "Width", "Height", "Angle"].map(|c| inches(&mut s, shape, c));
            let near = |a: f64, b: f64| (a - b).abs() < 1e-4;
            if !near((ex - bx).hypot(ey - by), long) || !near((bx + ex) / 2.0, 4.0) || !near((by + ey) / 2.0, 4.0) {
                bad.push(format!("{said}: ends ({bx}, {by}) to ({ex}, {ey}), {long} long"));
            }
            if !near(width, long) || !near(height, if f.flat() { 0.0 } else { high }) || !near(angle.to_radians().sin(), vy / vx.hypot(vy)) {
                bad.push(format!("{said}: {width} by {height} at {angle}"));
            }
            if inches(&mut s, shape, "FillPattern") != 0.0 {
                bad.push(format!("{said}: the root is filled"));
            }
            let members: Vec<u32> = s.document().unwrap().shape(&top(s.document().unwrap(), shape)).unwrap().children.iter().map(|m| m.id).collect();
            if id.starts_with("blocks-perspective.") && !members.iter().any(|m| inches(&mut s, *m, "FillPattern") == 1.0) {
                bad.push(format!("{said}: no face is filled"));
            }
            let page = page(&s);
            run(&mut s, "shape.set_end", json!({"id": shape, "page": page, "end": "end", "x": bx, "y": by + long * 2.0}));
            let (width, angle) = (inches(&mut s, shape, "Width"), inches(&mut s, shape, "Angle"));
            if !near(width, long * 2.0) || !near(angle, 90.0) {
                bad.push(format!("{said}: an end moved gives {width} at {angle}"));
            }
        }
    }
    nothing_lost(&bad);
}

/// The fill of the shape `id` as `shape.formatting` answers it: the pattern and the colour.
fn fill_of(s: &mut Session, id: u32) -> (Value, Value) {
    let page = page(s);
    let answer = run(s, "shape.formatting", json!({"ids": [id], "page": page}));
    (answer["shapes"][0]["fill_pattern"].clone(), answer["shapes"][0]["fill"].clone())
}

/// The thirteen connectors Blocks shares with Connectors, dropped from both stencils into one drawing in either order, on a US page and a metric one: one master with one
/// identity, Blocks' cells on the drop from Blocks and Connectors' own on the drop from Connectors.
#[test]
fn a_shared_connector_dropped_from_blocks_holds_blocks_cells_and_from_connectors_its_own() {
    let mut bad = Vec::new();
    for units in [Units::Us, Units::Metric] {
        for order in [["blocks", "connectors"], ["connectors", "blocks"]] {
            let mut s = session();
            if units == Units::Metric {
                metric(&mut s);
            }
            for (n, id) in SHARED_WITH_BLOCKS.into_iter().enumerate() {
                let name = find_master(id).unwrap().name;
                let y = (n % 7) as f64 + 0.8;
                let x = if n < 7 { 1.5 } else { 5.0 };
                let drops: Vec<(&str, u32)> =
                    order.iter().enumerate().map(|(k, stencil)| (*stencil, id_of(&drop_in(&mut s, stencil, name, x + k as f64 * 1.6, y)))).collect();
                let masters: Vec<Option<u32>> =
                    drops.iter().map(|(_, d)| s.document().unwrap().shape(&top(s.document().unwrap(), *d)).unwrap().master).collect();
                if masters.first() != masters.last() || masters.first() == Some(&None) {
                    bad.push(format!("{id} {units:?} {order:?}: masters {masters:?}"));
                }
                for (stencil, shape) in drops {
                    let said = format!("{id} {units:?} from {stencil} ({order:?})");
                    let blocks = stencil == "blocks";
                    let closed = FILLED.contains(&id);
                    let weight = inches(&mut s, shape, "LineWeight");
                    if ((weight - 0.75 / 72.0).abs() < 1e-6) != blocks {
                        bad.push(format!("{said}: line {weight}"));
                    }
                    let filled = inches(&mut s, shape, "FillPattern");
                    if (blocks && filled != f64::from(u8::from(closed))) || (!blocks && closed && filled != 1.0) {
                        bad.push(format!("{said}: FillPattern {filled}"));
                    }
                    if closed {
                        let (_, colour) = fill_of(&mut s, shape);
                        let want = if blocks { "#ffffff" } else { "#000000" };
                        if colour != want {
                            bad.push(format!("{said}: fill {colour}, want {want}"));
                        }
                    }
                }
            }
        }
    }
    nothing_lost(&bad);
}

/// Blocks lists the shared connectors on no layer, where Connectors puts them on its own (a drop acts on no layer of a master's yet).
#[test]
fn blocks_lists_the_shared_connectors_on_no_layer() {
    for id in SHARED_WITH_BLOCKS {
        let spec = find_master(id).unwrap();
        assert!(spec.layers_in(Some("blocks")).is_empty(), "{id}");
        assert_eq!(spec.layers_in(Some("connectors")), ["Connector"], "{id}");
    }
}

#[test]
fn a_shared_connector_from_blocks_has_blocks_handle_point_menu_and_length_and_keeps_a_chosen_fill_through_a_reopen() {
    let mut s = session();
    let blocks = id_of(&drop_in(&mut s, "blocks", "Dotted line", 2.0, 2.0));
    let own = id_of(&drop_in(&mut s, "connectors", "Dotted line", 5.0, 2.0));
    let left = 1.5 / 25.4;
    assert!((inches(&mut s, blocks, "Controls.Size") - left).abs() < 1e-6, "Blocks' handle, 1.5 mm from the left end");
    assert!(inches(&mut s, own, "Controls.Size") > left * 2.0, "Connectors' handle is by the middle");
    assert!((inches(&mut s, blocks, "Connections.DirY1") + 1.0).abs() < 1e-9 && inches(&mut s, own, "Connections.DirY1").abs() < 1e-9);
    let arrow = id_of(&drop_in(&mut s, "blocks", "Dot & arrow", 2.0, 4.0));
    let page = page(&s);
    let item = menu_item(&mut s, arrow, "Right").unwrap();
    assert_eq!((item["label"].as_str(), item["checked"].as_bool()), (Some("Points Left"), Some(false)));
    run(&mut s, "shape.run_action", json!({"id": arrow, "page": page, "row": "Right"}));
    assert_eq!(menu_item(&mut s, arrow, "Right").unwrap()["checked"], true, "turned to the left");
    let tree = id_of(&drop_in(&mut s, "blocks", "Double tree square", 5.0, 4.0));
    assert!((inches(&mut s, tree, "Width") - 0.75).abs() < 1e-6, "Blocks' US length");
    // A fill a person chooses and No Fill chosen stay through each format.
    run(&mut s, "shape.format", json!({"ids": [blocks], "page": page, "fill": "#00ff00"}));
    run(&mut s, "shape.format", json!({"ids": [own], "page": page, "fill": "none"}));
    let dir = std::env::temp_dir().join(format!("diacraft-b02-shared-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["shared.diacraft", "shared.vsdx"] {
        let path = dir.join(name);
        run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
        let mut other = Session::new();
        run(&mut other, "file.open", json!({"path": path.to_str().unwrap()}));
        assert_eq!(fill_of(&mut other, blocks).1, "#00ff00", "{name}");
        assert_eq!(inches(&mut other, own, "FillPattern"), 0.0, "{name}");
        assert_eq!(inches(&mut other, arrow, "FillPattern"), 1.0, "{name}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A one-dimensional group master drops as a line with its members (GEN-1D-2): a shape linked to each member of its master shape, drawn, following the line's ends, taken and put back by
/// undo and redo and kept by a save. 1-D double and Multi-Line are the figures of one shape.
#[test]
fn a_one_dimensional_group_figure_drops_with_its_members_which_follow_its_ends() {
    let figures = [
        ("blocks", "blocks.1d-single", 3),
        ("blocks", "blocks.1d-single-open", 3),
        ("blocks-perspective", "blocks-perspective.1d-left-right-arrow", 7),
        ("blocks-perspective", "blocks-perspective.1d-up-down-arrow", 7),
        ("blocks", "blocks.1d-double", 0),
        ("graph-math", "graph-math.multi-line", 0),
    ];
    let dir = std::env::temp_dir().join(format!("diacraft-b02-lines-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut bad = Vec::new();
    for units in [Units::Us, Units::Metric] {
        for (stencil, id, count) in figures {
            let said = format!("{id} {units:?}");
            let spec = find_master(id).unwrap();
            let mut s = session();
            if units == Units::Metric {
                metric(&mut s);
            }
            let shape = id_of(&drop_in(&mut s, stencil, spec.name, 4.0, 4.0));
            let doc = s.document().unwrap();
            let at = top(doc, shape);
            let line = doc.shape(&at).unwrap();
            let members: Vec<(u32, Option<u32>)> = line.children.iter().map(|m| (m.id, m.master_shape)).collect();
            let of: Vec<Option<u32>> = doc.master(line.master.unwrap()).unwrap().shapes.get(0).unwrap().children.iter().map(|m| Some(m.id)).collect();
            if members.len() != count || members.iter().map(|(_, m)| *m).collect::<Vec<_>>() != of {
                bad.push(format!("{said}: members {members:?}, the master's {of:?}"));
            }
            let drawn = vertices(doc, shape);
            if (1..=count).any(|k| !drawn.iter().any(|(member, ..)| *member == k)) || drawn.is_empty() {
                bad.push(format!("{said}: a member draws nothing"));
            }
            let long = inches(&mut s, shape, "Width");
            let full: Vec<u32> = members.iter().map(|(m, _)| *m).filter(|m| (inches(&mut s, *m, "Width") - long).abs() < 1e-6).collect();
            if count > 0 && full.is_empty() {
                bad.push(format!("{said}: no member as wide as the line"));
            }
            let page = page(&s);
            let [bx, by] = ["BeginX", "BeginY"].map(|c| inches(&mut s, shape, c));
            run(&mut s, "shape.set_end", json!({"id": shape, "page": page, "end": "end", "x": bx + long * 2.0, "y": by}));
            run(&mut s, "shape.move", json!({"ids": [shape], "page": page, "dx": 0.5, "dy": 0.25}));
            let wider = inches(&mut s, shape, "Width");
            if (wider - long * 2.0).abs() > 1e-6 || full.iter().any(|m| (inches(&mut s, *m, "Width") - wider).abs() > 1e-6) {
                bad.push(format!("{said}: {wider} wide after the end moved, its members not with it"));
            }
            for name in ["line.diacraft", "line.vsdx"] {
                let path = dir.join(name);
                run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
                let mut other = Session::new();
                run(&mut other, "file.open", json!({"path": path.to_str().unwrap()}));
                let doc = other.document().unwrap();
                let held = doc.shape(&top(doc, shape)).unwrap().children.len();
                let width = inches(&mut other, shape, "Width");
                if held != count || (width - wider).abs() > 1e-6 || full.iter().any(|m| (inches(&mut other, *m, "Width") - wider).abs() > 1e-6) {
                    bad.push(format!("{said} {name}: {held} members, {width} wide"));
                }
            }
            run(&mut s, "edit.undo", json!({}));
            run(&mut s, "edit.undo", json!({}));
            if (inches(&mut s, shape, "Width") - long).abs() > 1e-6 {
                bad.push(format!("{said}: undo leaves the line {} wide", inches(&mut s, shape, "Width")));
            }
            run(&mut s, "edit.undo", json!({}));
            if !s.document().unwrap().pages.iter().next().unwrap().shapes.is_empty() {
                bad.push(format!("{said}: undo leaves a shape"));
            }
            run(&mut s, "edit.redo", json!({}));
            if s.document().unwrap().shape(&top(s.document().unwrap(), shape)).unwrap().children.len() != count {
                bad.push(format!("{said}: redo loses members"));
            }
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
    nothing_lost(&bad);
}

#[test]
fn a_one_dimensional_group_with_no_ids_left_for_its_members_drops_nothing() {
    let s = session();
    let mut doc = s.document().unwrap().clone();
    let page = page(&s);
    let spec = find_master("blocks.1d-single").unwrap();
    let refused = crate::draw::drop_shape_above(&mut doc, page, spec, 4.0, 4.0, u32::MAX - 3);
    assert!(refused.is_err_and(|e| format!("{e:?}").contains("no shape ids are left")));
    assert!(doc.pages.iter().next().unwrap().shapes.is_empty(), "nothing is left on the page");
}

/// The shape operations work on the observed Basic Shapes masters: any two of the first twelve laid across each other are intersected, united and subtracted.
#[test]
fn any_two_observed_basic_figures_laid_across_each_other_take_the_shape_operations() {
    let names = [
        "Rectangle",
        "Square",
        "Ellipse",
        "Circle",
        "Triangle",
        "Right Triangle",
        "Diamond",
        "Pentagon",
        "Hexagon",
        "Octagon",
        "Parallelogram",
        "Trapezoid",
    ];
    let mut bad = Vec::new();
    for (i, a) in names.iter().enumerate() {
        for b in &names[i + 1..] {
            for operation in ["shape.intersect", "shape.union", "shape.subtract"] {
                let mut s = session();
                let first = id_of(&drop_in(&mut s, "basic", a, 4.0, 4.0));
                let second = id_of(&drop_in(&mut s, "basic", b, 4.3, 4.2));
                let page = page(&s);
                if let Err(why) = s.execute(operation, &json!({"ids": [first, second], "page": page})) {
                    bad.push(format!("{operation} {a} with {b}: {why}"));
                }
            }
        }
    }
    nothing_lost(&bad);
}
