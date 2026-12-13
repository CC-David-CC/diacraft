//! Part A: a connector's end glued to another connector or a line.
//!
//! The drawing: rectangles A at (2, 6) in and B at (6, 6) in (1.5 by 1 in), a connector C1 from A to B (level, from (2.75, 6) to (5.25, 6)), and a connector C2
//! from a rectangle D at (3, 3) in to a free place (3, 5).

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::connector_path;
use serde_json::json;

use crate::edit::{doc, drop_shape, id_of, num};
use crate::odg_build::Dir;
use crate::vsdx_string_units::{entry, rewritten};
use crate::{blank_session, check_session, run, snapshot};

type P = (f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn near_point(a: P, b: P) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

/// The drawing: `(session, a, b, c1, d, c2)`.
fn world() -> (Session, u32, u32, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 6.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.0, 6.0);
    let d = drop_shape(&mut s, "legacy.rectangle", 3.0, 3.0);
    let c1 = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    let c2 = id_of(&run(&mut s, "connector.add", json!({"from": {"id": d}, "to": {"x": 3.0, "y": 5.0}})));
    (s, a, b, c1, d, c2)
}

fn end_of(d: &Document, id: u32, which: &str) -> P {
    (num(d, id, &format!("{which}X")), num(d, id, &format!("{which}Y")))
}

/// One `Connection` row of a shape as it is held: its `IX`, and each cell's formula text and number.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    ix: u32,
    cells: Vec<(String, Option<String>, f64)>,
}

impl Row {
    fn cell(&self, name: &str) -> &(String, Option<String>, f64) {
        self.cells.iter().find(|c| c.0 == name).unwrap_or_else(|| panic!("no cell {name} in {self:?}"))
    }

    fn at(&self) -> P {
        (self.cell("X").2, self.cell("Y").2)
    }
}

fn rows_of(d: &Document, id: u32) -> Vec<Row> {
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let Some(rows) = res.effective_rows(&SheetRef::Shape(at), &SectionKey::new("Connection", None)) else { return Vec::new() };
    rows.iter()
        .enumerate()
        .map(|(position, row)| Row {
            ix: match &row.key {
                RowKey::Ix(ix) => *ix,
                RowKey::Name(_) => position as u32,
            },
            cells: row
                .cells
                .iter()
                .map(|(n, r)| {
                    let cell = r.value.cell;
                    (
                        n.as_str().to_owned(),
                        cell.and_then(|c| c.formula.text().map(str::to_owned)),
                        cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0),
                    )
                })
                .collect(),
        })
        .collect()
}

/// `(to shape, to part)` of the `Connect` row of an end, if it is glued.
fn glue_of(d: &Document, id: u32, which: &str) -> Option<(u32, Option<u32>, Option<String>)> {
    let cell = format!("{which}X");
    d.page(1)?
        .connects
        .iter()
        .find(|c| c.from_sheet == id && c.from_cell.as_deref() == Some(cell.as_str()))
        .map(|c| (c.to_sheet, c.to_part, c.to_cell.as_deref().map(str::to_owned)))
}

fn cell_formula(d: &Document, id: u32, name: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(name))
        .and_then(|f| f.value.cell.and_then(|c| c.formula.text().map(str::to_owned)))
}

fn path_of(d: &Document, id: u32) -> Vec<P> {
    connector_path(d, 1, id).unwrap().points
}

fn glue_c2_to_c1(s: &mut Session, c2: u32, c1: u32) -> serde_json::Value {
    run(s, "connector.reconnect", json!({"id": c2, "end": "end", "target": {"id": c1, "x": 3.0, "y": 6.02}}))
}

#[test]
fn v1_an_end_let_go_on_a_connector_glues_to_a_row_added_at_the_nearest_place_of_its_path() {
    let (mut s, _a, _b, c1, _d, c2) = world();
    assert!(rows_of(doc(&s), c1).is_empty(), "C1 has no connection point of its own");
    let before = snapshot(&s);
    let answer = glue_c2_to_c1(&mut s, c2, c1);
    assert_eq!(answer["end"], json!({"id": c1, "point": 0}), "the answer names the added row: {answer}");
    let d = doc(&s);
    let rows = rows_of(d, c1);
    assert_eq!(rows.len(), 1, "one new row on C1: {rows:?}");
    // 0.25 in along C1 from its begin (2.75, 6), in C1's own frame.
    assert!(near_point(rows[0].at(), (0.25, 0.0)), "{rows:?}");
    assert_eq!(glue_of(d, c2, "End"), Some((c1, Some(100), Some("Connections.X1".to_owned()))));
    assert!(near_point(end_of(d, c2, "End"), (3.0, 6.0)), "{:?}", end_of(d, c2, "End"));
    assert_eq!(cell_formula(d, c2, "EndX").as_deref(), Some(format!("PAR(PNT(Sheet.{c1}!Connections.X1,Sheet.{c1}!Connections.Y1))").as_str()));
    // One undo takes the row and the glue back.
    run(&mut s, "edit.undo", json!({}));
    let back = snapshot(&s);
    assert_eq!(back.document, before.document);
    assert!(rows_of(doc(&s), c1).is_empty());
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v2_the_added_row_is_plain_values_in_the_targets_frame_and_the_target_is_not_made_placeable() {
    let (mut s, _a, _b, c1, _d, c2) = world();
    let obj_type = cell_formula(doc(&s), c1, "ObjType");
    let obj_value = num(doc(&s), c1, "ObjType");
    glue_c2_to_c1(&mut s, c2, c1);
    let d = doc(&s);
    let rows = rows_of(d, c1);
    let row = &rows[0];
    for name in ["X", "Y"] {
        assert_eq!(row.cell(name).1, None, "{name} is a plain value");
    }
    for name in ["DirX", "DirY", "Type", "AutoGen"] {
        assert!(near(row.cell(name).2, 0.0), "{name}: {row:?}");
    }
    assert_eq!(cell_formula(d, c1, "ObjType"), obj_type, "C1's ObjType as it was");
    assert!(near(num(d, c1, "ObjType"), obj_value));
}

#[test]
fn v3_a_second_end_let_go_at_the_place_of_the_row_takes_the_row() {
    let (mut s, _a, _b, c1, d3, c2) = world();
    glue_c2_to_c1(&mut s, c2, c1);
    let e = drop_shape(&mut s, "legacy.rectangle", 3.0, 8.5);
    let c3 = id_of(&run(&mut s, "connector.add", json!({"from": {"id": e}, "to": {"x": 3.0, "y": 7.0}})));
    let answer = run(&mut s, "connector.reconnect", json!({"id": c3, "end": "end", "target": {"id": c1, "x": 3.0, "y": 6.0}}));
    assert_eq!(answer["end"], json!({"id": c1, "point": 0}));
    let d = doc(&s);
    assert_eq!(rows_of(d, c1).len(), 1, "still one row");
    assert!(near_point(end_of(d, c3, "End"), (3.0, 6.0)));
    let _ = d3;
}

#[test]
fn v4_a_place_on_a_box_is_refused_the_connector_itself_is_refused_and_a_target_with_no_point_glues_at_its_nearest_place() {
    let (mut s, a, _b, c1, _d, c2) = world();
    let before = snapshot(&s);
    let refused =
        s.execute("connector.reconnect", &json!({"id": c2, "end": "end", "target": {"id": a, "x": 2.0, "y": 6.0}})).unwrap_err().to_string();
    assert!(refused.contains("a place is glued to on a connector or a line only"), "{refused}");
    let own = s.execute("connector.reconnect", &json!({"id": c2, "end": "end", "target": {"id": c2, "x": 3.0, "y": 4.0}})).unwrap_err().to_string();
    assert!(own.contains("own"), "{own}");
    assert_eq!(snapshot(&s).document, before.document, "nothing changed");
    // `{id: C1}` with no point: the point of C1's path nearest where C2's end is now ((3, 5): straight above (3, 6)).
    let answer = run(&mut s, "connector.reconnect", json!({"id": c2, "end": "end", "target": {"id": c1}}));
    assert_eq!(answer["end"], json!({"id": c1, "point": 0}), "{answer}");
    assert!(near_point(end_of(doc(&s), c2, "End"), (3.0, 6.0)), "{:?}", end_of(doc(&s), c2, "End"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v4_connector_add_takes_the_place_form_and_the_whole_line_form() {
    let (mut s, _a, _b, c1, d, _c2) = world();
    // No point, no place: the point of C1's path nearest the connector's other end (D's box, whose middle is at (3, 3)): straight above it, at x 3.
    let whole = run(&mut s, "connector.add", json!({"from": {"id": d}, "to": {"id": c1}}));
    assert_eq!(whole["end"], json!({"id": c1, "point": 0}), "{whole}");
    let id = id_of(&whole);
    assert!(near_point(end_of(doc(&s), id, "End"), (3.0, 6.0)), "{:?}", end_of(doc(&s), id, "End"));
    // A place on it: the point of its path nearest, a second row.
    let added = run(&mut s, "connector.add", json!({"from": {"id": d}, "to": {"id": c1, "x": 4.0, "y": 6.3}}));
    assert_eq!(added["end"], json!({"id": c1, "point": 1}), "{added}");
    assert_eq!(rows_of(doc(&s), c1).len(), 2);
    let id = id_of(&added);
    assert!(near_point(end_of(doc(&s), id, "End"), (4.0, 6.0)), "{:?}", end_of(doc(&s), id, "End"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v5_an_end_that_would_make_a_loop_is_refused_in_words() {
    let (mut s, _a, _b, c1, _d, c2) = world();
    glue_c2_to_c1(&mut s, c2, c1);
    let before = snapshot(&s);
    // C1's begin on C2's line: C2's end is glued to C1, so C1 would hang on C2 and C2 on C1.
    let refused =
        s.execute("connector.reconnect", &json!({"id": c1, "end": "begin", "target": {"id": c2, "x": 3.0, "y": 4.0}})).unwrap_err().to_string();
    assert!(refused.contains("loop"), "{refused}");
    assert_eq!(snapshot(&s).document, before.document, "nothing changed");
}

#[test]
fn v6_a_connector_on_a_connector_follows_the_target_and_is_routed_in_the_same_step() {
    let (mut s, _a, b, c1, _d, c2) = world();
    glue_c2_to_c1(&mut s, c2, c1);
    let before = snapshot(&s);
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": 1.0}));
    let d = doc(&s);
    let route = path_of(d, c1);
    let expected = [(2.75, 6.0), (4.0, 6.0), (4.0, 7.0), (5.25, 7.0)];
    assert!(route.len() == 4 && route.iter().zip(expected).all(|(r, e)| near_point(*r, e)), "{route:?}");
    // C2's end is at the share 0.1 of C1's new length (3.5): 0.35 in along it.
    assert!(near_point(end_of(d, c2, "End"), (3.1, 6.0)), "{:?}", end_of(d, c2, "End"));
    // C2 was routed again: right angles all the way, from D to its end.
    let legs = path_of(d, c2);
    assert!(near_point(*legs.last().unwrap(), end_of(d, c2, "End")), "{legs:?}");
    for w in legs.windows(2) {
        assert!(near(w[0].0, w[1].0) || near(w[0].1, w[1].1), "right angles: {legs:?}");
    }
    assert_eq!(check_session(&s), Ok(()));
    // One undo puts all back.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn v6_the_row_is_placed_again_whenever_the_target_is_routed_again() {
    let (mut s, _a, b, c1, _d, c2) = world();
    glue_c2_to_c1(&mut s, c2, c1);
    for (dx, dy) in [(0.0, 1.0), (1.5, -2.0), (-0.5, 0.0)] {
        run(&mut s, "shape.move", json!({"ids": [b], "dx": dx, "dy": dy}));
        let d = doc(&s);
        let route = path_of(d, c1);
        let length: f64 = route.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
        // The end of C2 stays on C1's route at a tenth of its length.
        let mut left = 0.1 * length;
        let mut want = route[0];
        for w in route.windows(2) {
            let leg = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
            if left <= leg {
                let t = if leg > 0.0 { left / leg } else { 0.0 };
                want = (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t);
                break;
            }
            left -= leg;
        }
        assert!(near_point(end_of(d, c2, "End"), want), "after ({dx}, {dy}): {:?} want {want:?} on {route:?}", end_of(d, c2, "End"));
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// edit_random's find (run 2): a connector whose other end is glued to a shape the edit moved is routed in the first round, with C1; C2, which hangs on C1, is placed and routed in
/// the second, and F, which hangs on C2, has its end moved by that: it is routed again, and every route runs from its begin to its end.
#[test]
fn v13_a_connector_routed_early_is_routed_again_when_the_row_it_is_on_moves_in_a_later_round() {
    let (mut s, a, _b, c1, _d, c2) = world();
    glue_c2_to_c1(&mut s, c2, c1);
    let f = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 0}, "to": {"id": c2, "x": 3.0, "y": 4.5}})));
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": -1.5}));
    let d = doc(&s);
    for id in [c1, c2, f] {
        let route = path_of(d, id);
        assert!(near_point(route[0], end_of(d, id, "Begin")), "{id}: {route:?} begins at {:?}", end_of(d, id, "Begin"));
        assert!(near_point(*route.last().unwrap(), end_of(d, id, "End")), "{id}: {route:?} ends at {:?}", end_of(d, id, "End"));
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v12_reverse_ends_of_the_target_leaves_the_glued_end_where_it_was() {
    let (mut s, _a, _b, c1, _d, c2) = world();
    glue_c2_to_c1(&mut s, c2, c1);
    run(&mut s, "connector.reverse_ends", json!({"id": c1}));
    let d = doc(&s);
    assert!(near_point(end_of(d, c2, "End"), (3.0, 6.0)), "{:?}", end_of(d, c2, "End"));
    // The row is rewritten in C1's new frame (its begin is the old end (5.25, 6), the line turned half a turn): 2.25 in along it.
    let rows = rows_of(d, c1);
    assert_eq!(rows.len(), 1);
    assert!(near_point(rows[0].at(), (2.25, 0.0)), "{rows:?}");
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ files

#[test]
fn the_glue_comes_back_from_each_format_that_holds_it() {
    for ext in ["diacraft", "vsdx"] {
        let (mut s, _a, _b, c1, _d, c2) = world();
        glue_c2_to_c1(&mut s, c2, c1);
        let dir = Dir::new();
        let path = dir.path(&format!("drawing.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let d = doc(&back);
        let rows = rows_of(d, c1);
        assert_eq!(rows.len(), 1, "{ext}: {rows:?}");
        assert!(near_point(rows[0].at(), (0.25, 0.0)), "{ext}: {rows:?}");
        assert_eq!(glue_of(d, c2, "End"), Some((c1, Some(100), Some("Connections.X1".to_owned()))), "{ext}");
        assert!(near_point(end_of(d, c2, "End"), (3.0, 6.0)), "{ext}");
    }
}

/// An end glued to a connector is written free in an `.odg`, and DiaCraft's data carries its glue **with the place the end was written at**. A token with no place is not
/// glue: the end stays free.
#[test]
fn an_odg_takes_the_carried_glue_of_a_connector_end_only_with_the_place_of_the_end() {
    let (mut s, _a, _b, c1, _d, c2) = world();
    glue_c2_to_c1(&mut s, c2, c1);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("drawing.odg") }));
    let saved = dir.read("drawing.odg");
    let content = entry(&saved, "content.xml");
    let start = content.find("diacraft:connects=\"").expect("the carried glue") + "diacraft:connects=\"".len();
    let token = &content[start..start + content[start..].find('"').unwrap()];
    let fields: Vec<&str> = token.split(':').collect();
    assert_eq!(fields.len(), 6, "the end's shape, parts and cell, and its place: {token}");
    let glued = |path: &str| {
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        glue_of(doc(&back), c2, "End")
    };
    assert_eq!(glued(&dir.path("drawing.odg")), Some((c1, Some(100), Some("Connections.X1".to_owned()))), "the control: as written");
    let bare = fields[..4].join(":");
    let without = rewritten(&saved, |name, text| if name == "content.xml" { text.replace(token, &bare) } else { text });
    assert_eq!(glued(&dir.write("bare.odg", &without)), None, "a token with no place is not glue");
}
