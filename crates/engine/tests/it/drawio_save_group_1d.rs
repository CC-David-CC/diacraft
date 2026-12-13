//! A one-dimensional group saved as a draw.io file (M-OUT-WARN; vectors). One that is glued at neither end is a
//! draw.io group with its members, so that it keeps its look; a glued one is an edge, so that it follows its ends, and is counted as saved without its members. It was written as an edge
//! with its members lost and no word said (a block arrow came back as a black line).

use std::sync::Arc;

use diacraft_doc::{Connect, Connects, Document, RowKey};
use diacraft_engine::Session;
use diacraft_engine::draw::copy_diagram;
use diacraft_engine::drawiofile::written::words;
use diacraft_testkit::build::ShapeBuilder;
use serde_json::{Value as Json, json};

use crate::drawio_save_shapes::{boxed, cell, flag, key_of, letter, lines, one_page, rect, reopen, save, stencil_of, style_of};
use crate::{blank_session, run};

/// A one-dimensional group `id` from (`x` - 1, `y`) to (`x` + 1, `y`), 2 by 1 in, of two members: `id` + 1 fills the left half, `id` + 2 is half as high in the right half.
fn arrow_group(id: u32, x: f64, y: f64) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .group()
        .cell("BeginX", &(x - 1.0).to_string())
        .cell("BeginY", &y.to_string())
        .cell("EndX", &(x + 1.0).to_string())
        .cell("EndY", &y.to_string())
        .cell("Width", "2")
        .cell("Height", "1")
        .cell("PinX", &x.to_string())
        .cell("PinY", &y.to_string())
        .cell("LocPinX", "1")
        .cell("LocPinY", "0.5")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.01")
        .child(rect(id + 1, 0.5, 0.5, 1.0, 1.0))
        .child(rect(id + 2, 1.5, 0.5, 1.0, 0.5))
}

/// A `Connect` row: the cell `from_cell` of shape `from` glued to the shape `to`, to the whole of it (`part` 3) or to a connection point (`part` 100 and up).
fn glue(from: u32, from_cell: &str, to: u32, part: u32) -> Connect {
    let (from_part, to_cell) = match from_cell {
        "BeginX" => (9, "PinX"),
        "EndX" => (12, "PinX"),
        _ => (100, "Connections.X1"),
    };
    Connect {
        from_sheet: from,
        from_cell: Some(from_cell.into()),
        from_part: Some(from_part),
        to_sheet: to,
        to_cell: Some(to_cell.into()),
        to_part: Some(part),
        ..Connect::default()
    }
}

fn connected(mut doc: Document, rows: Vec<Connect>) -> Document {
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
    page.connects = Connects::from_vec(rows);
    doc
}

/// How many of the notes of the save of `doc` are of `class`.
fn counted(doc: &Document, class: &str) -> u64 {
    save(doc).1.written.notes.iter().find(|n| n.class == class).map_or(0, |n| n.count)
}

const AS_LINE: &str = "drawio_write_group_as_line";

fn is_edge(element: &str) -> bool {
    element.contains(r#"edge="1""#)
}

fn is_vertex(element: &str) -> bool {
    element.contains(r#"vertex="1""#) && !is_edge(element)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the vectors

/// An unglued one-dimensional group is a vertex at its box, its members its children in their order, and no edge.
#[test]
fn v61_an_unglued_one_dimensional_group_is_a_group_with_its_members() {
    let (xml, saved) = save(&one_page(letter().shape(arrow_group(1, 2.0, 5.0))));
    let group = cell(&xml, "s1");
    assert!(is_vertex(group) && group.contains(r#"parent="1""#), "{group}");
    assert!(group.contains(r#"<mxGeometry x="100" y="550" width="200" height="100" as="geometry"/>"#), "{group}");
    assert!(style_of(&xml, "s1").starts_with("group;"), "{}", style_of(&xml, "s1"));
    for (id, geometry) in [("s2", r#"x="0" y="0" width="100" height="100""#), ("s3", r#"x="100" y="25" width="100" height="50""#)] {
        let member = cell(&xml, id);
        assert!(is_vertex(member) && member.contains(r#"parent="s1""#), "{member}");
        assert!(member.contains(geometry), "{member}");
    }
    assert!(xml.find(r#"id="s2""#) < xml.find(r#"id="s3""#), "the members are in their order: {xml}");
    assert!(!xml.contains(r#"edge="1""#), "no edge: {xml}");
    assert_eq!(saved.written.notes.iter().filter(|n| n.class == AS_LINE).count(), 0, "{:?}", saved.written.notes);
    // The members come back inside the group.
    let back = reopen(&xml);
    let page = back.first_foreground_page().expect("a page");
    assert_eq!(page.shapes.len(), 1, "one group on the page");
    assert_eq!(page.shapes.get(0).map(|group| group.children.len()), Some(2), "with its two members");
}

/// Glued at an end, the same group is an edge with no member cells, counted once, whichever end and however many; two such groups are two.
#[test]
fn v62_a_glued_one_dimensional_group_is_an_edge_without_its_members_counted_once() {
    let target = || rect(4, 6.0, 5.0, 1.0, 1.0);
    let page = || one_page(letter().shape(arrow_group(1, 2.0, 5.0)).shape(target()));
    let other = || rect(5, 6.0, 8.0, 1.0, 1.0);
    for (name, rows) in [
        ("the begin", vec![glue(1, "BeginX", 4, 3)]),
        ("the end", vec![glue(1, "EndX", 4, 3)]),
        ("both ends", vec![glue(1, "BeginX", 4, 3), glue(1, "EndX", 4, 3)]),
    ] {
        let doc = connected(page(), rows);
        let (xml, saved) = save(&doc);
        let edge = cell(&xml, "s1");
        assert!(is_edge(edge), "{name}: {edge}");
        assert!(edge.contains("source=\"s4\"") || edge.contains("target=\"s4\""), "{name}: it follows its ends: {edge}");
        for member in ["s2", "s3"] {
            assert!(!xml.contains(&format!(" id=\"{member}\"")), "{name}: no member {member}: {xml}");
        }
        let notes: Vec<(&str, u64)> = saved.written.notes.iter().filter(|n| n.class == AS_LINE).map(|n| (n.class.as_str(), n.count)).collect();
        assert_eq!(notes, [(AS_LINE, 1)], "{name}: {:?}", saved.written.notes);
        assert!(
            words(&saved.written).contains(
                &"1 one-dimensional group with a glued end was saved as a line, without its members, because a line has no place for them."
                    .to_owned()
            ),
            "{name}: {:?}",
            words(&saved.written)
        );
    }
    let two = connected(
        one_page(letter().shape(arrow_group(1, 2.0, 5.0)).shape(target()).shape(arrow_group(6, 2.0, 8.0)).shape(other())),
        vec![glue(1, "EndX", 4, 3), glue(6, "EndX", 5, 3)],
    );
    let (_, saved) = save(&two);
    assert_eq!(counted(&two, AS_LINE), 2);
    assert!(
        words(&saved.written).contains(
            &"2 one-dimensional groups with a glued end were saved as lines, without their members, because a line has no place for them.".to_owned()
        ),
        "{:?}",
        words(&saved.written)
    );
}

/// A plain unglued straight one-dimensional shape with no members is an edge as before, and nothing says it was a group.
#[test]
fn v63_a_plain_line_is_still_an_edge_and_not_counted() {
    let line = ShapeBuilder::new(1)
        .cell("BeginX", "1")
        .cell("BeginY", "3")
        .cell("EndX", "3")
        .cell("EndY", "3")
        .cell("Width", "2")
        .cell("Height", "0")
        .cell("PinX", "2")
        .cell("PinY", "3")
        .cell("LocPinX", "1")
        .cell("LocPinY", "0")
        .cell("ObjType", "2")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.01");
    let doc = one_page(letter().shape(flag(lines(line, 0, &[(0.0, 0.0), (2.0, 0.0)]), 0, "NoFill")));
    let (xml, _) = save(&doc);
    let edge = cell(&xml, "s1");
    assert!(is_edge(edge) && !edge.contains("source=\"") && !edge.contains("target=\""), "{edge}");
    assert_eq!(counted(&doc, AS_LINE), 0);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ what is glue, and what is not

/// An end that holds on a line is glue too: the group is an edge, counted. A control handle that is glued is not an end: the group keeps its members.
#[test]
fn a_held_end_is_glue_and_a_glued_handle_is_not() {
    let line = ShapeBuilder::new(5)
        .cell("BeginX", "1")
        .cell("BeginY", "8")
        .cell("EndX", "5")
        .cell("EndY", "8")
        .cell("Width", "4")
        .cell("Height", "0")
        .cell("PinX", "3")
        .cell("PinY", "8")
        .cell("LocPinX", "2")
        .cell("LocPinY", "0")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.01");
    let held = arrow_group(1, 2.0, 5.0).formula("BeginX", "Sheet.5!BeginX+(Sheet.5!EndX-Sheet.5!BeginX)*0.5", "3").formula(
        "BeginY",
        "Sheet.5!BeginY+(Sheet.5!EndY-Sheet.5!BeginY)*0.5",
        "8",
    );
    let doc = one_page(letter().shape(held).shape(flag(lines(line, 0, &[(0.0, 0.0), (4.0, 0.0)]), 0, "NoFill")));
    let (xml, _) = save(&doc);
    assert!(is_edge(cell(&xml, "s1")), "{}", cell(&xml, "s1"));
    assert!(!xml.contains(r#" id="s2""#), "no member: {xml}");
    assert_eq!(counted(&doc, AS_LINE), 1);

    let handle =
        connected(one_page(letter().shape(arrow_group(1, 2.0, 5.0)).shape(rect(4, 6.0, 5.0, 1.0, 1.0))), vec![glue(1, "Controls.Row_1", 4, 100)]);
    let (xml, _) = save(&handle);
    assert!(is_vertex(cell(&xml, "s1")) && xml.contains(r#" id="s2""#), "{xml}");
    assert_eq!(counted(&handle, AS_LINE), 0);
}

/// A connector glued to a member of a glued group, which the edge leaves out, is saved unglued there and counted: no cell names the missing one.
#[test]
fn glue_to_a_member_left_out_of_the_line_is_counted_and_names_no_cell() {
    let connector = ShapeBuilder::new(5)
        .cell("BeginX", "1")
        .cell("BeginY", "2")
        .cell("EndX", "2")
        .cell("EndY", "4")
        .cell("Width", "1")
        .cell("Height", "2")
        .cell("PinX", "1.5")
        .cell("PinY", "3")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "1")
        .cell("ObjType", "2")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.01");
    let doc = connected(
        one_page(letter().shape(arrow_group(1, 2.0, 5.0)).shape(rect(4, 6.0, 5.0, 1.0, 1.0)).shape(connector)),
        vec![glue(1, "EndX", 4, 3), glue(5, "EndX", 2, 3)],
    );
    let (xml, _) = save(&doc);
    assert!(!cell(&xml, "s5").contains("target=\""), "{}", cell(&xml, "s5"));
    assert_eq!(counted(&doc, "drawio_write_glue_dropped"), 1);
    assert_eq!(counted(&doc, AS_LINE), 1);
}

/// Glue to a connection point of an unglued group is a share of the group's own box, as its `points` are: the box is its frame, not the box of an edge's points.
#[test]
fn glue_to_an_unglued_one_dimensional_group_is_a_share_of_its_box() {
    let group =
        arrow_group(1, 2.0, 5.0).row_cell("Connection", None, RowKey::Ix(0), "X", "1").row_cell("Connection", None, RowKey::Ix(0), "Y", "0.25");
    let connector = ShapeBuilder::new(5)
        .cell("BeginX", "1")
        .cell("BeginY", "2")
        .cell("EndX", "2")
        .cell("EndY", "4.75")
        .cell("Width", "1")
        .cell("Height", "2.75")
        .cell("PinX", "1.5")
        .cell("PinY", "3.375")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "1.375")
        .cell("ObjType", "2")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.01");
    let doc = connected(one_page(letter().shape(group).shape(connector)), vec![glue(5, "EndX", 1, 100)]);
    let (xml, _) = save(&doc);
    assert_eq!(key_of(&xml, "s1", "points").as_deref(), Some("[[0.5,0.75]]"), "{}", style_of(&xml, "s1"));
    let entry = (key_of(&xml, "s5", "entryX"), key_of(&xml, "s5", "entryY"));
    assert_eq!(entry, (Some("0.5".to_owned()), Some("0.75".to_owned())), "{}", style_of(&xml, "s5"));
}

/// A group with an outline of its own and arrowheads on it is a group with that outline; a draw.io group has no arrowheads, so they are counted with the effects, as those of any other
/// one-dimensional shape that is a vertex are.
#[test]
fn the_arrowheads_of_a_one_dimensional_groups_own_line_are_counted() {
    let group = flag(lines(arrow_group(1, 2.0, 5.0), 0, &[(0.0, 0.5), (2.0, 0.5)]), 0, "NoFill").cell("EndArrow", "5");
    let doc = one_page(letter().shape(group));
    let (xml, _) = save(&doc);
    assert!(is_vertex(cell(&xml, "s1")) && key_of(&xml, "s1", "shape").is_some(), "{}", style_of(&xml, "s1"));
    assert_eq!(counted(&doc, "drawio_write_effect_dropped"), 1);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ Copy as draw.io Diagram

/// The copy maps the group as the save does: a group with its members when unglued, an edge without them when glued to a shape copied with it.
#[test]
fn copy_as_a_diagram_writes_a_one_dimensional_group_as_the_save_does() {
    let doc = one_page(letter().shape(arrow_group(1, 2.0, 5.0)).shape(rect(4, 6.0, 5.0, 1.0, 1.0)));
    let copy = copy_diagram(&doc, 1, &[1]).expect("a copy");
    assert_eq!(copy.cells, 3, "{}", copy.xml);
    assert!(is_vertex(cell(&copy.xml, "2")) && style_of(&copy.xml, "2").starts_with("group;"), "{}", copy.xml);
    for member in ["3", "4"] {
        assert!(cell(&copy.xml, member).contains(r#"parent="2""#), "{}", copy.xml);
    }
    let glued = connected(doc, vec![glue(1, "EndX", 4, 3)]);
    let copy = copy_diagram(&glued, 1, &[1, 4]).expect("a copy");
    assert_eq!(copy.cells, 2, "{}", copy.xml);
    let edge = cell(&copy.xml, "2");
    assert!(is_edge(edge) && edge.contains(r#"target="3""#), "{}", copy.xml);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the templates' arrows

/// The four one-dimensional groups of the built-in stencils: the Block Diagram's arrows and the perspective stencil's.
const ARROWS: [(&str, &str); 4] = [
    ("blocks", "blocks.1d-single"),
    ("blocks", "blocks.1d-single-open"),
    ("blocks-perspective", "blocks-perspective.1d-left-right-arrow"),
    ("blocks-perspective", "blocks-perspective.1d-up-down-arrow"),
];

fn block_diagram() -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"template": "block_diagram", "units": "us"}));
    let page = s.document().unwrap().first_foreground_page().expect("a page").id;
    (s, page)
}

fn drop_master(s: &mut Session, page: u32, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let made: Json = run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": page, "x": x, "y": y}));
    u32::try_from(made["id"].as_u64().expect("an id")).unwrap()
}

/// The page of `doc` drawn on white paper at 60 to the inch.
fn picture(doc: &Document) -> (u32, u32, Vec<u8>) {
    let page = doc.first_foreground_page().expect("a page").id;
    let view = diacraft_render::View::fit_page(doc, page, 60.0).unwrap();
    let mut renderer = diacraft_render::Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let out = renderer.render(doc, page, &view);
    (view.width, view.height, out.rgba_premul.to_vec())
}

fn is_drawn(pixel: &[u8]) -> bool {
    pixel.iter().take(3).any(|c| *c < 245)
}

/// The pixels drawn before, and how many differ by more than a quarter of the range in any channel between the two pictures.
fn differing(before: &Document, after: &Document) -> (usize, usize) {
    let (w, h, a) = picture(before);
    let (w2, h2, b) = picture(after);
    assert_eq!((w, h), (w2, h2), "the page keeps its size");
    let drawn = a.chunks(4).filter(|p| is_drawn(p)).count();
    let differ = a.chunks(4).zip(b.chunks(4)).filter(|(p, q)| p.iter().zip(q.iter()).take(3).any(|(x, y)| x.abs_diff(*y) > 64)).count();
    (drawn, differ)
}

/// Each arrow alone, level and with its end dragged up and away (a turned frame): saved and opened again, it draws what it drew (it came back as a black line).
#[test]
fn the_templates_one_dimensional_arrows_draw_the_same_after_a_save() {
    for (stencil, master) in ARROWS {
        for turned in [false, true] {
            let (mut s, page) = block_diagram();
            let id = drop_master(&mut s, page, stencil, master, 3.0, 6.0);
            if turned {
                run(&mut s, "shape.set_end", json!({"page": page, "id": id, "end": "end", "x": 5.0, "y": 8.0}));
            }
            let before = s.document().unwrap().clone();
            let (xml, saved) = save(&before);
            assert_eq!(saved.written.notes.iter().filter(|n| n.class == AS_LINE).count(), 0, "{master}: unglued, nothing is lost");
            let (drawn, differ) = differing(&before, &reopen(&xml));
            assert!(drawn > 200, "{master} turned {turned}: it draws: {drawn} pixels");
            assert!(differ * 20 <= drawn, "{master} turned {turned}: {differ} of {drawn} pixels differ after the save");
        }
    }
}

/// An arrow whose end is glued to a shape stays an edge in the file and is counted once; the shape it is glued to is written as it was.
#[test]
fn a_glued_block_arrow_is_one_line_counted_once() {
    let (mut s, page) = block_diagram();
    let arrow = drop_master(&mut s, page, "blocks", "blocks.1d-single", 2.0, 6.0);
    let other = drop_master(&mut s, page, "flowchart", "Process", 6.0, 6.0);
    run(&mut s, "connector.reconnect", json!({"page": page, "id": arrow, "end": "end", "target": {"id": other}}));
    let doc = s.document().unwrap().clone();
    let (xml, saved) = save(&doc);
    assert!(is_edge(cell(&xml, &format!("s{arrow}"))), "{}", cell(&xml, &format!("s{arrow}")));
    assert!(is_vertex(cell(&xml, &format!("s{other}"))), "{}", cell(&xml, &format!("s{other}")));
    let note = saved.written.notes.iter().find(|n| n.class == AS_LINE).map(|n| n.count);
    assert_eq!(note, Some(1), "{:?}", saved.written.notes);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a closed outline (Q-DRAWIO1DDOUBLE (a))

/// A one-dimensional shape `id` 2 by 1 in, filled, whose outline is the straight legs through `points`.
fn outlined(id: u32, y: f64, points: &[(f64, f64)]) -> ShapeBuilder {
    let shape = boxed(id, 2.0, y, 2.0, 1.0)
        .cell("FillForegnd", "#336699")
        .cell("BeginX", "1")
        .cell("BeginY", &y.to_string())
        .cell("EndX", "3")
        .cell("EndY", &y.to_string());
    lines(shape, 0, points)
}

/// A triangle of straight legs that comes back to its start.
fn closed_line(id: u32, y: f64) -> ShapeBuilder {
    outlined(id, y, &[(0.0, 0.25), (2.0, 0.5), (0.0, 0.75), (0.0, 0.25)])
}

/// An unglued one-dimensional shape whose outline of straight legs closes on itself is a vertex of its path with a stencil, filled as a two-dimensional shape is, as an arc is;
/// one glued at an end stays an edge. An open outline of straight legs is an edge still.
#[test]
fn a_one_dimensional_shape_that_closes_on_itself_is_a_vertex_with_its_outline_and_fill_unless_glued() {
    let doc = one_page(letter().shape(closed_line(1, 5.0)));
    let (xml, saved) = save(&doc);
    assert!(is_vertex(cell(&xml, "s1")), "{}", cell(&xml, "s1"));
    assert_eq!(key_of(&xml, "s1", "fillColor").as_deref(), Some("#336699"), "{}", style_of(&xml, "s1"));
    let stencil = stencil_of(&xml, "s1");
    assert!(stencil.contains("<fillstroke/>") && stencil.contains("<close/>") && stencil.matches("<line ").count() == 2, "{stencil}");
    assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_outline_as_box"), "{:?}", saved.written.notes);

    let glued = connected(one_page(letter().shape(closed_line(1, 5.0)).shape(rect(4, 6.0, 5.0, 1.0, 1.0))), vec![glue(1, "EndX", 4, 3)]);
    let (xml, _) = save(&glued);
    assert!(is_edge(cell(&xml, "s1")), "{}", cell(&xml, "s1"));

    // A path of straight legs that does not come back to its start is a line.
    let open = outlined(1, 5.0, &[(0.0, 0.25), (2.0, 0.5), (0.0, 0.75)]);
    let (xml, _) = save(&one_page(letter().shape(open)));
    assert!(is_edge(cell(&xml, "s1")), "{}", cell(&xml, "s1"));
}

/// The Block Diagram's 1-D double arrow is one plain shape with a closed outline: saved and opened again it draws what it drew, level and turned (its closing leg ran to the wrong tip).
#[test]
fn the_block_diagrams_double_arrow_draws_the_same_after_a_save() {
    for turned in [false, true] {
        let (mut s, page) = block_diagram();
        let id = drop_master(&mut s, page, "blocks", "blocks.1d-double", 3.0, 6.0);
        if turned {
            run(&mut s, "shape.set_end", json!({"page": page, "id": id, "end": "end", "x": 5.0, "y": 8.0}));
        }
        let before = s.document().unwrap().clone();
        let (xml, _) = save(&before);
        let (drawn, differ) = differing(&before, &reopen(&xml));
        assert!(drawn > 200, "turned {turned}: it draws: {drawn} pixels");
        assert!(differ * 20 <= drawn, "turned {turned}: {differ} of {drawn} pixels differ after the save");
    }
}
