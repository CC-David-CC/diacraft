//! A save into the file writes a shape of the file that Group, Ungroup, Add to Group or
//! Remove from Group put into a group or took out of one. Its element moves whole into the list that holds its shape in the model and keeps every byte the move leaves the same.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, part_of, rect, rect_on};
use crate::odg_file::{assert_saves_again_as_no_edit, four, refused, save};
use crate::run;

/// The element of the shape named `name` in `content`, from its start tag to its end tag.
#[track_caller]
fn element(content: &str, name: &str) -> String {
    let at = content.find(&format!("draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no element named {name}: {content}"));
    let start = content[..at].rfind('<').expect("a tag");
    whole_element(content, start)
}

/// The element whose start tag begins at `start`.
fn whole_element(content: &str, start: usize) -> String {
    let rest = &content[start..];
    let tag: String = rest[1..].chars().take_while(|c| !c.is_whitespace() && *c != '>' && *c != '/').collect();
    let open_end = rest.find('>').expect("the start tag ends");
    if rest[..open_end].ends_with('/') {
        return rest[..=open_end].to_owned();
    }
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut depth = 1usize;
    let mut at = open_end + 1;
    while depth > 0 {
        let next_close = rest[at..].find(&close).map(|i| at + i).expect("the element closes");
        match rest[at..next_close].find(&open).map(|i| at + i) {
            Some(i) if rest[i + open.len()..].starts_with([' ', '>', '/']) => {
                let end = i + rest[i..].find('>').expect("a tag ends");
                if !rest[..end].ends_with('/') {
                    depth += 1;
                }
                at = end + 1;
            }
            Some(i) => at = i + open.len(),
            None => {
                depth -= 1;
                at = next_close + close.len();
            }
        }
    }
    rest[..at].to_owned()
}

/// `text` with every `draw:style-name` taken out: a shape a connector or a formula names takes a style of its own for its `diacraft:id` when its number moves.
fn unstyled(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((head, tail)) = rest.split_once("draw:style-name=\"") {
        out.push_str(head);
        rest = tail.split_once('"').map_or("", |(_, after)| after);
    }
    out.push_str(rest);
    out
}

/// Every `draw:g` start tag of the page, as written.
fn groups_of(content: &str) -> Vec<String> {
    content
        .match_indices("<draw:g")
        .filter(|(i, _)| content[i + 7..].starts_with([' ', '>', '/']))
        .map(|(i, _)| content[i..=i + content[i..].find('>').expect("a tag ends")].to_owned())
        .collect()
}

/// The start tag of a group the command `shape.group` made, as a save writes it: named after the group's `ID`, since the document file carries data for it (the names: the command gives the
/// group no connection points, and the reader gives every `draw:g` the standard ones), and with no style and no `draw:z-index`.
fn made_tag(made: &Value) -> String {
    format!("<draw:g draw:name=\"Group_{}\">", made["id"])
}

/// The shapes of the first page as `name` or `name(member, member)`, in drawing order. A shape with no name, and a group with a name a save made, is `-`.
fn tree(s: &Session) -> String {
    fn level(list: &diacraft_doc::ShapeList) -> String {
        list.iter()
            .map(|shape| {
                let name = shape.name_u.as_deref().filter(|n| !n.starts_with("Group_")).unwrap_or("-");
                if shape.children.is_empty() { name.to_owned() } else { format!("{name}({})", level(&shape.children)) }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
    level(&s.document().unwrap().pages.get(0).unwrap().shapes)
}

/// The page drawn at 50 pixels to the inch, on white paper.
fn drawn(s: &Session) -> (u32, u32, Vec<u8>) {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let view = diacraft_render::View::fit_page(doc, page, 50.0).unwrap();
    let mut renderer = diacraft_render::Renderer::new();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let frame = renderer.render(doc, page, &view);
    assert!(frame.skipped.is_empty(), "everything was drawn: {:?}", frame.skipped);
    (frame.width, frame.height, frame.rgba_premul)
}

#[track_caller]
fn assert_draws_alike(made: &Session, read: &Session, what: &str) {
    let (a, b) = (drawn(made), drawn(read));
    assert_eq!((a.0, a.1), (b.0, b.1), "{what}: the picture's size");
    let worst = a.2.iter().zip(b.2.iter()).map(|(x, y)| (i32::from(*x) - i32::from(*y)).abs()).max().unwrap_or(0);
    assert!(worst <= 8, "{what}: the file draws it differently from the session (the worst channel differs by {worst})");
}

fn reopened(dir: &Dir, name: &str) -> Session {
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path(name) }));
    again
}

/// Saves, then reads the file again: the drawing as the file has it, which must draw as the session does.
#[track_caller]
fn save_and_read(dir: &Dir, name: &str, s: &mut Session, what: &str) -> Session {
    let saved = save(s);
    assert_eq!(saved["edited"], true, "{what}: {saved}");
    let again = reopened(dir, name);
    assert_draws_alike(s, &again, what);
    again
}

fn group(s: &mut Session, names: &[&str]) -> Value {
    let doc = s.document().unwrap();
    let ids: Vec<u32> = names.iter().map(|n| id_of(doc, 0, n)).collect();
    run(s, "shape.group", json!({ "page": 0, "ids": ids }))
}

fn ungroup(s: &mut Session, id: &Value) {
    run(s, "shape.ungroup", json!({ "page": 0, "ids": [id] }));
}

/// The `ID` of the group at place `at` of the first page's top level.
fn top_id(s: &Session, at: usize) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().shapes.get(at).unwrap().id
}

/// The `ID` of the shape named `name` on the first page, at any depth.
#[track_caller]
fn id_at(s: &Session, name: &str) -> u32 {
    let mut stack: Vec<_> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().cloned().collect();
    while let Some(shape) = stack.pop() {
        if shape.name_u.as_deref() == Some(name) {
            return shape.id;
        }
        stack.extend(shape.children.iter().cloned());
    }
    panic!("no shape named {name}")
}

fn add_to(s: &mut Session, group: u32, ids: &[u32]) {
    run(s, "shape.add_to_group", json!({ "page": 0, "group": group, "ids": ids }));
}

fn remove_from(s: &mut Session, name: &str) {
    let id = id_at(s, name);
    run(s, "shape.remove_from_group", json!({ "page": 0, "ids": [id] }));
}

/// The `Angle` of the shape `id`, in radians, at any depth of the first page.
#[track_caller]
fn angle(s: &Session, id: u32) -> f64 {
    let mut stack: Vec<_> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().cloned().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return shape.sheet.cell("Angle").and_then(|c| c.value.as_ref().and_then(diacraft_doc::Value::number)).unwrap_or(0.0);
        }
        stack.extend(shape.children.iter().cloned());
    }
    panic!("no shape {id}")
}

/// The page: `a` (a rectangle with a text and an element of another namespace), `c`, and `b`, a custom shape given by a turn.
fn v143() -> Drawing {
    let a = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="a" svg:width="2cm" svg:height="1cm" svg:x="1cm" svg:y="1cm"><text:p>A</text:p><x:note xmlns:x="urn:example:x" x:k="1"/></draw:rect>"#;
    let c = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="c" svg:width="2cm" svg:height="1cm" svg:x="5cm" svg:y="1cm"/>"#;
    let b = r#"<draw:custom-shape draw:style-name="gr2" draw:layer="layout" draw:name="b" svg:width="2cm" svg:height="1cm" draw:transform="rotate (0.5) translate (2cm 5cm)"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#;
    Drawing::new().page(&[a, c, b].concat())
}

/// V143 (Group: the place and the bytes) and styles V62 (no new graphic style).
#[test]
fn a_group_of_two_shapes_of_the_file_moves_their_elements_whole_into_a_new_draw_g() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &v143());
    let before = content_of(&dir.read("a.odg"));
    let (a, b, c) = (element(&before, "a"), element(&before, "b"), element(&before, "c"));
    let tag = made_tag(&group(&mut s, &["a", "b"]));
    let again = save_and_read(&dir, "a.odg", &mut s, "the group");
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(element(&content, "a"), a, "{content}");
    assert_eq!(element(&content, "b"), b, "{content}");
    assert_eq!(element(&content, "c"), c, "{content}");
    assert_eq!(groups_of(&content), [tag.as_str()], "the new group has no style or z-index: {content}");
    let whole = format!("{c}{tag}{a}{b}</draw:g>");
    assert!(content.contains(&whole), "c, then the group of a and b: {content}");
    assert_eq!(tree(&again), "c -(a b)");
    let styles = |text: &str| text.split("<office:automatic-styles>").nth(1).unwrap().split("</office:automatic-styles>").next().unwrap().to_owned();
    assert_eq!(styles(&content), styles(&before), "no style was made or changed");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// V144 (Ungroup): the members take the group's place, and the group's title and style go with its tags.
#[test]
fn a_group_of_the_file_taken_apart_leaves_its_members_where_it_stood() {
    let mut d = Drawing::new();
    d.auto.push_str(r##"<style:style style:name="gr9" style:family="graphic"><style:graphic-properties draw:fill="none"/></style:style>"##);
    let m = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="m" xml:id="id1" draw:id="id1" svg:x="2cm" svg:y="2cm" svg:width="2cm" svg:height="2cm"/>"#;
    let n = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="n" svg:x="5cm" svg:y="2cm" svg:width="2cm" svg:height="2cm"/>"#;
    let z = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="z" xml:id="id2" draw:id="id2" svg:x="10cm" svg:y="2cm" svg:width="2cm" svg:height="2cm"/>"#;
    let k = r#"<draw:connector draw:style-name="gr2" draw:layer="layout" draw:name="k" draw:start-shape="id1" draw:start-glue-point="1" draw:end-shape="id2" draw:end-glue-point="3" svg:x1="4cm" svg:y1="3cm" svg:x2="10cm" svg:y2="3cm" svg:d="M 4000 3000 L 10000 3000" svg:viewBox="0 0 10001 3001"/>"#;
    let d = d.page(&format!(r#"<draw:g draw:name="g" draw:style-name="gr9"><svg:title>Pair</svg:title>{m}{n}</draw:g>{z}{k}"#));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &d);
    assert_eq!(tree(&s), "g(m n) z k");
    let before = content_of(&dir.read("a.odg"));
    let k_was = element(&before, "k");
    let g = json!(top_id(&s, 0));
    ungroup(&mut s, &g);
    let again = save_and_read(&dir, "a.odg", &mut s, "the group taken apart");
    let content = content_of(&dir.read("a.odg"));
    assert!(unstyled(&content).contains(&unstyled(&format!("{m}{n}{z}"))), "m and n where g stood, byte for byte but for their styles: {content}");
    assert!(content.contains("diacraft:id="), "the glued shapes' numbers moved, so their IDs are written: {content}");
    assert!(!content.contains("<draw:g") && !content.contains("<svg:title>"), "{content}");
    assert!(!content.contains("gr9"), "the group's style went with it: {content}");
    assert_eq!(element(&content, "k"), k_was, "the connector is byte for byte");
    assert_eq!(tree(&again), "m n z k");
    let page = again.document().unwrap().pages.get(0).unwrap();
    assert_eq!(page.connects.len(), 2, "{:?}", page.connects);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The rows 1 and 2: a connector glued to shapes that are grouped keeps its element, whether it stays at the top or goes into the group.
#[test]
fn a_connector_glued_to_shapes_that_are_grouped_keeps_its_element() {
    let a = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="a" xml:id="id1" draw:id="id1" svg:x="2cm" svg:y="2cm" svg:width="2cm" svg:height="2cm"/>"#;
    let b = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="b" xml:id="id2" draw:id="id2" svg:x="10cm" svg:y="8cm" svg:width="2cm" svg:height="2cm"/>"#;
    let k = r#"<draw:connector draw:style-name="gr2" draw:layer="layout" draw:name="k" draw:type="lines" draw:start-shape="id1" draw:start-glue-point="2" draw:end-shape="id2" draw:end-glue-point="0" svg:x1="3cm" svg:y1="4cm" svg:x2="11cm" svg:y2="8cm" svg:d="M 3000 4000 L 11000 8000" svg:viewBox="0 0 11001 8001"/>"#;
    for (names, inside) in [(&["a", "b"][..], false), (&["a", "b", "k"][..], true)] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(&[a, b, k].concat()));
        let k_was = element(&content_of(&dir.read("a.odg")), "k");
        group(&mut s, names);
        let again = save_and_read(&dir, "a.odg", &mut s, "the connector");
        let content = content_of(&dir.read("a.odg"));
        assert_eq!(element(&content, "k"), k_was, "its ends, glue points and path are byte for byte: {content}");
        let g_start = content.find("<draw:g").unwrap();
        let g = whole_element(&content, g_start);
        assert_eq!(g.contains("draw:name=\"k\""), inside, "{content}");
        assert_eq!(again.document().unwrap().pages.get(0).unwrap().connects.len(), 2);
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// The row 3: a mirrored shape with a connector glued to it is added to a group flipped across. The connector keeps its bytes and the shape all but its style, which takes its `diacraft:id`:
/// its page flips are what they were.
#[test]
fn a_mirrored_shape_added_to_a_flipped_group_keeps_its_element_and_its_glue() {
    let a = r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="a" xml:id="id1" draw:id="id1" svg:x="2cm" svg:y="2cm" svg:width="2cm" svg:height="2cm"><draw:enhanced-geometry draw:mirror-horizontal="true" svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#;
    let b = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="b" xml:id="id2" draw:id="id2" svg:x="10cm" svg:y="8cm" svg:width="2cm" svg:height="2cm"/>"#;
    let k = r#"<draw:connector draw:style-name="gr2" draw:layer="layout" draw:name="k" draw:type="lines" draw:start-shape="id1" draw:start-glue-point="1" draw:end-shape="id2" draw:end-glue-point="0" svg:x1="4cm" svg:y1="3cm" svg:x2="11cm" svg:y2="8cm" svg:d="M 4000 3000 L 11000 8000" svg:viewBox="0 0 11001 8001"/>"#;
    let pair = [rect("m", (2.0, 12.0, 2.0, 2.0), ""), rect("n", (6.0, 12.0, 3.0, 2.0), "")].concat();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&[a, b, k, &pair].concat()));
    let made = group(&mut s, &["m", "n"]);
    run(&mut s, "shape.flip", json!({ "ids": [made["id"]], "axis": "horizontal" }));
    save(&mut s);
    let mut s = reopened(&dir, "a.odg");
    let before = content_of(&dir.read("a.odg"));
    let (a_was, k_was) = (element(&before, "a"), element(&before, "k"));
    let connects = |s: &Session| {
        let page = s.document().unwrap().pages.get(0).unwrap();
        page.connects.iter().map(|c| (c.from_cell.clone(), c.to_cell.clone())).collect::<Vec<_>>()
    };
    let glued = connects(&s);
    let g = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap().id;
    let loose = id_at(&s, "a");
    add_to(&mut s, g, &[loose]);
    let again = save_and_read(&dir, "a.odg", &mut s, "added to the flipped group");
    let content = content_of(&dir.read("a.odg"));
    let inside = whole_element(&content, content.find("<draw:g").unwrap());
    assert!(unstyled(&inside).contains(&unstyled(&a_was)), "a is inside, byte for byte but for its style: {content}");
    assert_eq!(element(&content, "k"), k_was, "{content}");
    assert_eq!(connects(&again), glued, "glued to the same rows");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The first of the old refusal cases, now a round trip: two of `four()`'s shapes grouped, then taken apart again, each save a save that reads back as the session has it.
#[test]
fn shapes_of_the_file_are_grouped_and_taken_apart_in_saves_of_their_own() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let made = group(&mut s, &["A", "B"]);
    let again = save_and_read(&dir, "a.odg", &mut s, "grouped");
    assert_eq!(tree(&again), tree(&s));
    ungroup(&mut s, &made["id"]);
    let again = save_and_read(&dir, "a.odg", &mut s, "taken apart");
    assert_eq!(tree(&again), tree(&s));
    assert!(!content_of(&dir.read("a.odg")).contains("<draw:g"));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The second of the old refusal cases: a group DiaCraft made and saved, taken apart in the next save.
#[test]
fn a_group_diacraft_made_and_saved_is_taken_apart_in_the_next_save() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let x = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    let y = run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": 0, "x": 8.0, "y": 7.0 }));
    let g = run(&mut s, "shape.group", json!({ "page": 0, "ids": [x["id"], y["id"]] }));
    save(&mut s);
    ungroup(&mut s, &g["id"]);
    let again = save_and_read(&dir, "a.odg", &mut s, "the dropped pair taken apart");
    assert_eq!(tree(&again).split(' ').count(), 6);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A group of the file grouped with another shape of the file (the whole `draw:g` moves in), and then the inner group taken apart in one save with a group of the two others.
#[test]
fn a_group_of_the_file_moves_whole_into_a_new_group_and_out_again() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let first = group(&mut s, &["A", "B"]);
    save(&mut s);
    let before = content_of(&dir.read("a.odg"));
    let inner = whole_element(&before, before.find("<draw:g").unwrap());
    let c = id_of(s.document().unwrap(), 0, "C");
    let outer = run(&mut s, "shape.group", json!({ "page": 0, "ids": [first["id"], c] }));
    let again = save_and_read(&dir, "a.odg", &mut s, "nested");
    assert_eq!(tree(&again), tree(&s));
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(&inner), "the inner draw:g moved whole: {content}");
    ungroup(&mut s, &outer["id"]);
    ungroup(&mut s, &first["id"]);
    let (a, d) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "D"));
    run(&mut s, "shape.group", json!({ "page": 0, "ids": [a, d] }));
    let again = save_and_read(&dir, "a.odg", &mut s, "taken apart and grouped again");
    assert_eq!(tree(&again), tree(&s));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The page: the group `g` of `m`, `n` and `o`, then `z`.
fn v146() -> Drawing {
    let members = [rect("m", (2.0, 3.0, 2.0, 2.0), ""), rect("n", (5.0, 3.0, 2.0, 2.0), ""), rect("o", (8.0, 3.0, 2.0, 2.0), "")].concat();
    Drawing::new().page(&format!("<draw:g draw:name=\"g\">{members}</draw:g>{}", rect("z", (12.0, 3.0, 2.0, 2.0), "")))
}

/// V146 (Remove from Group): a member removed goes right after its group, byte for byte, a group left with one member stays a group, and the last member's removal deletes the group.
#[test]
fn members_removed_from_a_group_of_the_file_go_right_after_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &v146());
    let before = content_of(&dir.read("a.odg"));
    let (m, n, o, z) = (element(&before, "m"), element(&before, "n"), element(&before, "o"), element(&before, "z"));
    remove_from(&mut s, "n");
    let again = save_and_read(&dir, "a.odg", &mut s, "n removed");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(&format!("{m}{o}</draw:g>{n}{z}")), "{content}");
    assert_eq!(tree(&again), "g(m o) n z");
    remove_from(&mut s, "o");
    let again = save_and_read(&dir, "a.odg", &mut s, "o removed");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(&format!("{m}</draw:g>{o}{n}{z}")), "{content}");
    assert_eq!(tree(&again), "g(m) o n z");
    // The last member goes, and the group with it, as an Ungroup of the group of one saves: `m` stands where the group stood.
    remove_from(&mut s, "m");
    let again = save_and_read(&dir, "a.odg", &mut s, "m removed, the last member");
    let content = content_of(&dir.read("a.odg"));
    assert!(!content.contains("<draw:g"), "the group is gone from the file: {content}");
    assert!(content.contains(&format!("{m}{o}{n}{z}")), "m where the group stood, byte for byte: {content}");
    assert_eq!(tree(&again), "m o n z");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// R61 for a group another program made, which has no name and no data: it takes and gives up members and is still written with none.
#[test]
fn a_group_of_the_file_with_no_name_takes_and_gives_up_members() {
    let members = [rect("m", (2.0, 3.0, 2.0, 2.0), ""), rect("n", (5.0, 3.0, 2.0, 2.0), "")].concat();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!("<draw:g>{members}</draw:g>{}", rect("z", (12.0, 3.0, 2.0, 2.0), ""))));
    let z = element(&content_of(&dir.read("a.odg")), "z");
    let (g, loose) = (top_id(&s, 0), id_at(&s, "z"));
    add_to(&mut s, g, &[loose]);
    let again = save_and_read(&dir, "a.odg", &mut s, "z added");
    let content = content_of(&dir.read("a.odg"));
    assert_eq!((tree(&again).as_str(), element(&content, "z")), ("-(m n z)", z), "{content}");
    assert_eq!(groups_of(&content), ["<draw:g>"], "{content}");
    remove_from(&mut s, "m");
    let again = save_and_read(&dir, "a.odg", &mut s, "m removed");
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(tree(&again), "-(n z) m", "{content}");
    assert_eq!(groups_of(&content), ["<draw:g>"], "{content}");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// V151 (a new shape put into a group of the file): the new element is written inside the group's `draw:g`, after its last member.
#[test]
fn a_new_shape_added_to_a_group_of_the_file_is_written_inside_its_draw_g() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &v146());
    let o = element(&content_of(&dir.read("a.odg")), "o");
    let made = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 2.0, "y": 8.0 }));
    let g = id_at(&s, "g");
    add_to(&mut s, g, &[u32::try_from(made["id"].as_u64().unwrap()).unwrap()]);
    let again = save_and_read(&dir, "a.odg", &mut s, "a new shape added");
    let content = content_of(&dir.read("a.odg"));
    let inside = element(&content, "g");
    assert_eq!(inside.matches("<draw:custom-shape").count(), 4, "the new shape is inside the group: {content}");
    assert!(inside.find(&o).unwrap() < inside.rfind("<draw:custom-shape").unwrap(), "after the last member: {content}");
    assert_eq!(tree(&again), "g(m n o Rectangle) z", "{content}");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// V145 (Add to Group and the face): a group with words of its own takes a shape of the file before its text face, or after it when the face is first (`DisplayMode` 1).
#[test]
fn a_shape_added_to_a_group_with_words_of_its_own_goes_beside_the_words() {
    for face_first in [false, true] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(&rect("r3", (14.0, 3.0, 2.0, 2.0), "")));
        let a = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 1.5, "y": 8.0 }));
        let b = run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": 0, "x": 3.0, "y": 8.0 }));
        let g = run(&mut s, "shape.group", json!({ "page": 0, "ids": [a["id"], b["id"]] }));
        run(&mut s, "shape.set_text", json!({ "id": g["id"], "text": "T" }));
        if face_first {
            run(&mut s, "sheet.set_cell", json!({ "id": g["id"], "cell": "DisplayMode", "formula": "1" }));
        }
        save(&mut s);
        let mut s = reopened(&dir, "a.odg");
        let r3 = element(&content_of(&dir.read("a.odg")), "r3");
        let g = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap().id;
        let loose = id_at(&s, "r3");
        add_to(&mut s, g, &[loose]);
        let again = save_and_read(&dir, "a.odg", &mut s, "added to the group with words");
        let content = content_of(&dir.read("a.odg"));
        assert_eq!(element(&content, "r3"), r3, "{content}");
        let inside = whole_element(&content, content.find("<draw:g").unwrap());
        // The face is the member with no name; its style says it holds the group's words.
        let face =
            inside.match_indices("<draw:custom-shape").map(|(i, _)| i).find(|i| !inside[*i..].split('>').next().unwrap().contains("draw:name="));
        let (member, face) = (inside.find(&r3).expect("r3 is inside"), face.expect("the group has its face"));
        assert_eq!(content.matches(":face=\"text\"").count(), 1, "{content}");
        assert_eq!(face < member, face_first, "face first {face_first}: {content}");
        let page = again.document().unwrap().pages.get(0).unwrap();
        let group = page.shapes.iter().find(|x| !x.children.is_empty()).unwrap();
        assert_eq!(group.children.len(), 3, "three members and no shape of the face");
        assert_eq!(diacraft_engine::draw::text_view(again.document().unwrap(), page.id, group.id).unwrap().chars, "T");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// `four()` with `A` and `B` grouped and the group turned 30 degrees, saved and opened again: a turned group of the file.
fn turned_group() -> (Dir, Session) {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let made = group(&mut s, &["A", "B"]);
    run(&mut s, "shape.rotate", json!({ "ids": [made["id"]], "angle": 30 }));
    save(&mut s);
    let s = reopened(&dir, "a.odg");
    (dir, s)
}

/// V149 (Add to Group on a turned group of the file): the added element keeps its bytes, and its angle in the group's frame is the group's turned back.
#[test]
fn a_shape_added_to_a_turned_group_of_the_file_keeps_its_element() {
    let (dir, mut s) = turned_group();
    let d_was = element(&content_of(&dir.read("a.odg")), "D");
    let g = top_id(&s, 0);
    let d = id_at(&s, "D");
    add_to(&mut s, g, &[d]);
    let again = save_and_read(&dir, "a.odg", &mut s, "added to the turned group");
    let content = content_of(&dir.read("a.odg"));
    assert!(whole_element(&content, content.find("<draw:g").unwrap()).contains(&d_was), "{content}");
    let thirty = std::f64::consts::FRAC_PI_6;
    assert!((angle(&again, top_id(&again, 0)) - thirty).abs() < 1e-9, "the group stays turned");
    assert!((angle(&again, id_at(&again, "D")) + thirty).abs() < 1e-9, "D is upright on the page");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The position, Remove from Group of a turned group of the file: the removed element keeps its bytes, `draw:transform` and style with them.
#[test]
fn a_member_removed_from_a_turned_group_of_the_file_keeps_its_element() {
    let (dir, mut s) = turned_group();
    let b_was = element(&content_of(&dir.read("a.odg")), "B");
    remove_from(&mut s, "B");
    let again = save_and_read(&dir, "a.odg", &mut s, "removed from the turned group");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(&format!("</draw:g>{b_was}")), "{content}");
    assert!((angle(&again, id_at(&again, "B")) - std::f64::consts::FRAC_PI_6).abs() < 1e-9);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// V147 (the `draw:z-index`): Add to Group and Remove from Group on a page that numbers its shapes.
#[test]
fn add_and_remove_on_a_page_with_z_indices_number_the_top_level_by_place() {
    let shape = |name: &str, z: Option<u32>, x: f64| {
        let element = rect(name, (x, 3.0, 2.0, 2.0), "");
        match z {
            Some(z) => element.replacen("<draw:custom-shape ", &format!("<draw:custom-shape draw:z-index=\"{z}\" "), 1),
            None => element,
        }
    };
    let g = format!("<draw:g draw:z-index=\"1\" draw:name=\"g\">{}{}</draw:g>", shape("m", None, 4.0), shape("n", None, 7.0));
    let d = Drawing::new().page(&format!("{}{g}{}{}", shape("a", Some(0), 1.0), shape("b", Some(2), 10.0), shape("c", Some(3), 13.0)));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &d);
    let numbers = |content: &str| {
        let z = |tag: &str| tag.split("draw:z-index=\"").nth(1).and_then(|t| t.split('"').next()).unwrap_or("-").to_owned();
        let shapes = ["a", "m", "n", "b", "c"].map(|name| z(&element(content, name)));
        (z(&groups_of(content)[0]), shapes.join(" "))
    };
    let (g, b) = (id_at(&s, "g"), id_at(&s, "b"));
    add_to(&mut s, g, &[b]);
    let again = save_and_read(&dir, "a.odg", &mut s, "b added");
    assert_eq!(tree(&again), "a g(m n b) c");
    assert_eq!(numbers(&content_of(&dir.read("a.odg"))), ("1".to_owned(), "0 - - - 2".to_owned()));
    remove_from(&mut s, "m");
    let again = save_and_read(&dir, "a.odg", &mut s, "m removed");
    assert_eq!(tree(&again), "a g(n b) m c");
    assert_eq!(numbers(&content_of(&dir.read("a.odg"))), ("1".to_owned(), "0 2 - - 3".to_owned()));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// V153 (R61 in a flat `.fodg`): the same page markup, and a named group whose number the save would move is refused.
#[test]
fn a_flat_drawing_is_regrouped_the_same_way_and_a_named_group_that_would_move_is_refused() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.fodg", &v143().flat_bytes());
    let before = String::from_utf8(dir.read("a.fodg")).unwrap();
    let (a, b, c) = (element(&before, "a"), element(&before, "b"), element(&before, "c"));
    let tag = made_tag(&group(&mut s, &["a", "b"]));
    save_and_read(&dir, "a.fodg", &mut s, "flat");
    let content = String::from_utf8(dir.read("a.fodg")).unwrap();
    assert!(content.contains(&format!("{c}{tag}{a}{b}</draw:g>")), "{content}");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.fodg");

    // `h` has no name, and a connector is glued to it: its number is its place, which the new group before it moves.
    let x = rect("x", (2.0, 3.0, 4.0, 2.0), "");
    let y = rect("y", (12.0, 3.0, 4.0, 2.0), "");
    let h = r#"<draw:g xml:id="g1" draw:id="g1"><draw:rect draw:style-name="gr1" svg:x="2cm" svg:y="9cm" svg:width="2cm" svg:height="2cm"/><draw:rect draw:style-name="gr1" svg:x="5cm" svg:y="9cm" svg:width="2cm" svg:height="2cm"/></draw:g>"#;
    let k = r#"<draw:connector draw:style-name="gr2" draw:name="k" draw:start-shape="g1" draw:start-glue-point="1" svg:x1="7cm" svg:y1="10cm" svg:x2="14cm" svg:y2="14cm" svg:d="M 7000 10000 L 14000 14000" svg:viewBox="0 0 14001 14001"/>"#;
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.fodg", &Drawing::new().page(&format!("{x}{y}{h}{k}")).flat_bytes());
    let before = dir.read("a.fodg");
    group(&mut s, &["x", "y"]);
    let said = refused(&mut s);
    assert!(said.contains("a formula or a connection names a group of a flat drawing whose number the save would move"), "{said}");
    assert_eq!(dir.read("a.fodg"), before, "nothing was written");
}

/// layer and name.
#[test]
fn a_shape_that_moves_keeps_its_name_and_layer_and_the_new_group_has_no_layer() {
    let s_shape = r#"<draw:custom-shape draw:style-name="gr1" draw:layer="controls" draw:name="Box A" svg:width="2cm" svg:height="1cm" svg:x="1cm" svg:y="1cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#;
    let t = rect("t", (6.0, 1.0, 2.0, 1.0), "");
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!("{s_shape}{t}")));
    let made = group(&mut s, &["Box A", "t"]);
    let again = save_and_read(&dir, "a.odg", &mut s, "grouped");
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(element(&content, "Box A"), s_shape, "{content}");
    assert_eq!(groups_of(&content), [made_tag(&made)], "{content}");
    let member = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().children.get(0).unwrap().clone();
    assert_eq!(member.name_u.as_deref(), Some("Box A"));
    ungroup(&mut s, &made["id"]);
    save_and_read(&dir, "a.odg", &mut s, "taken apart");
    assert_eq!(element(&content_of(&dir.read("a.odg")), "Box A"), s_shape);
}

/// The lasting `ID`: a shape a formula names keeps its `ID` when the regroup moves its number.
#[test]
fn a_shape_a_formula_names_keeps_its_id_when_a_regroup_moves_its_number() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let (a, d) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "D"));
    run(&mut s, "sheet.add_section", json!({ "id": d, "section": "User" }));
    run(&mut s, "sheet.set_cell", json!({ "id": d, "cell": "User.Row_1", "formula": format!("Sheet.{a}!Width") }));
    save(&mut s);
    let mut s = reopened(&dir, "a.odg");
    let width = |s: &Session| {
        let doc = s.document().unwrap();
        let d = doc.pages.get(0).unwrap().shapes.iter().find(|x| x.name_u.as_deref() == Some("D")).unwrap().clone();
        let a = doc.pages.get(0).unwrap();
        let cell = d.sheet.sections.iter().find(|s| s.name.as_str() == "User").unwrap().rows[0].cells.values().next().unwrap().clone();
        let _ = a;
        (cell.formula.text().map(str::to_owned), cell.value.as_ref().and_then(diacraft_doc::Value::number))
    };
    let before = content_of(&dir.read("a.odg"));
    let a_was = element(&before, "A");
    let (formula_was, value_was) = width(&s);
    group(&mut s, &["A", "B"]);
    let again = save_and_read(&dir, "a.odg", &mut s, "grouped");
    assert_eq!(width(&again), (formula_was, value_was), "D's formula still names A");
    let a_now = element(&content_of(&dir.read("a.odg")), "A");
    assert_eq!(unstyled(&a_now), unstyled(&a_was), "A is byte for byte but for the style that carries its ID");
    assert!(content_of(&dir.read("a.odg")).contains("diacraft:id="), "A's number is written");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The page pose, for Ungroup of a turned group: a member's `draw:transform` is byte for byte.
#[test]
fn a_member_of_a_turned_group_keeps_its_transform_when_the_group_is_taken_apart() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let made = group(&mut s, &["A", "B"]);
    run(&mut s, "shape.rotate", json!({ "ids": [made["id"]], "angle": 30 }));
    save(&mut s);
    let mut s = reopened(&dir, "a.odg");
    let before = content_of(&dir.read("a.odg"));
    let (a_was, b_was) = (element(&before, "A"), element(&before, "B"));
    let g = json!(top_id(&s, 0));
    ungroup(&mut s, &g);
    let again = save_and_read(&dir, "a.odg", &mut s, "the turned group taken apart");
    let content = content_of(&dir.read("a.odg"));
    assert_eq!((element(&content, "A"), element(&content, "B")), (a_was, b_was), "{content}");
    assert_eq!(tree(&again), tree(&s));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The `draw:z-index`: a page whose shapes carry it numbers its top level again by place, and no member carries one.
#[test]
fn a_regroup_on_a_page_with_z_indices_numbers_the_top_level_and_no_member() {
    let shape = |name: &str, z: u32, x: f64| {
        rect(name, (x, 3.0, 2.0, 2.0), "").replacen("<draw:custom-shape ", &format!("<draw:custom-shape draw:z-index=\"{z}\" "), 1)
    };
    let d = Drawing::new().page(&[shape("a", 0, 1.0), shape("b", 1, 4.0), shape("c", 2, 7.0), shape("e", 3, 10.0)].concat());
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &d);
    let made = group(&mut s, &["a", "c"]);
    let again = save_and_read(&dir, "a.odg", &mut s, "grouped");
    let content = content_of(&dir.read("a.odg"));
    for name in ["a", "c"] {
        assert!(!element(&content, name).contains("draw:z-index"), "{content}");
    }
    assert_eq!(tree(&again), tree(&s), "{content}");
    let g_tag = groups_of(&content).remove(0);
    assert!(g_tag.contains("draw:z-index=\"1\""), "{content}");
    assert!(element(&content, "b").contains("draw:z-index=\"0\""), "{content}");
    assert!(element(&content, "e").contains("draw:z-index=\"2\""), "{content}");
    ungroup(&mut s, &made["id"]);
    let again = save_and_read(&dir, "a.odg", &mut s, "taken apart");
    assert_eq!(tree(&again), tree(&s));
    let content = content_of(&dir.read("a.odg"));
    let order: Vec<(String, String)> = ["a", "b", "c", "e"]
        .iter()
        .map(|n| {
            let e = element(&content, n);
            let z = e.split("draw:z-index=\"").nth(1).and_then(|t| t.split('"').next()).unwrap_or("none").to_owned();
            ((*n).to_owned(), z)
        })
        .collect();
    let numbers: Vec<&str> = order.iter().map(|(_, z)| z.as_str()).collect();
    let mut sorted = numbers.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, ["0", "1", "2", "3"], "{order:?}");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// V150 (R61 item 3): an instance grouped has its formulas of its group on its own style, and loses them when the group is taken apart.
#[test]
fn an_instance_grouped_carries_its_formulas_of_the_group_and_loses_them_when_the_group_is_taken_apart() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    save(&mut s);
    let mut s = reopened(&dir, "a.odg");
    let dropped = top_id(&s, 4);
    let a = id_of(s.document().unwrap(), 0, "A");
    let made = run(&mut s, "shape.group", json!({ "page": 0, "ids": [dropped, a] }));
    let again = save_and_read(&dir, "a.odg", &mut s, "the instance grouped");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains("draw:name=\"Group_"), "the group has data, so it is named: {content}");
    let widths = |s: &Session| {
        let group = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap().clone();
        group.children.iter().filter_map(|m| m.sheet.cell("Width").and_then(|c| c.formula.text().map(str::to_owned))).collect::<Vec<_>>()
    };
    assert!(!widths(&s).is_empty(), "the command gave the instance a formula of its group");
    assert_eq!(widths(&again), widths(&s), "the file reads the formulas back");
    ungroup(&mut s, &made["id"]);
    let again = save_and_read(&dir, "a.odg", &mut s, "taken apart");
    let content = content_of(&dir.read("a.odg"));
    assert!(!content.contains("Sheet."), "no formula of the group is left: {content}");
    for shape in &again.document().unwrap().pages.get(0).unwrap().shapes {
        assert!(shape.sheet.cell("Width").and_then(|c| c.formula.text()).is_none_or(|f| !f.contains("Sheet.")), "{shape:?}");
    }
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A drawing of `x`, `y`, the markup `after` and then a group with a `User` row of its own and no name, whose entry is keyed by its place as number `nth` of the groups of no name. The group
/// is made and saved by the commands and then stripped of its name: what another build's save of such a `draw:g` holds.
fn with_data_and_no_name(after: &str, nth: u32) -> (Dir, Session) {
    let x = rect("x", (2.0, 3.0, 4.0, 2.0), "");
    let y = rect("y", (12.0, 3.0, 4.0, 2.0), "");
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!("{x}{y}{after}")));
    let p = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 2.0, "y": 1.0 }));
    let q = run(&mut s, "shape.drop", json!({ "master": "ellipse", "page": 0, "x": 5.0, "y": 1.0 }));
    let h = run(&mut s, "shape.group", json!({ "page": 0, "ids": [p["id"], q["id"]] }));
    run(&mut s, "sheet.add_section", json!({ "id": h["id"], "section": "User" }));
    run(&mut s, "sheet.set_cell", json!({ "id": h["id"], "cell": "User.Row_1", "formula": "42" }));
    save(&mut s);
    let unnamed = rewritten(&dir.read("a.odg"), &format!("Group_{}", h["id"]), nth);
    let dir = Dir::new();
    let s = open_bytes_in(&dir, "a.odg", &unnamed);
    (dir, s)
}

/// How many `User` rows the shape at place `at` of the first page's top level has.
fn user_rows(s: &Session, at: usize) -> usize {
    let page = s.document().unwrap().pages.get(0).unwrap();
    page.shapes.get(at).unwrap().sheet.sections.iter().filter(|x| x.name.as_str() == "User").map(|x| x.rows.len()).sum()
}

/// V152, with `nth` as R45 counts it, among the groups of one name: the group made before `h` is named, so `h` is still the first of no name, and its entry keeps `nth="1"` and its data.
#[test]
fn a_group_made_before_a_group_with_no_name_leaves_its_entry_the_first_of_no_name() {
    let (dir, mut s) = with_data_and_no_name("", 1);
    assert_eq!(tree(&s), "x y -(Rectangle Ellipse)", "the group has no name");
    assert_eq!(user_rows(&s, 2), 1, "the entry bound by its place");
    group(&mut s, &["x", "y"]);
    let again = save_and_read(&dir, "a.odg", &mut s, "a group made before it");
    assert_eq!(tree(&again), "-(x y) -(Rectangle Ellipse)");
    assert_eq!((user_rows(&again, 0), user_rows(&again, 1)), (0, 1), "the row stays with its group");
    let doc_file = part_of(&dir.read("a.odg"), "DiaCraft/document.xml");
    assert!(doc_file.contains("nth=\"1\"") && !doc_file.contains("nth=\"2\""), "{doc_file}");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The names (the owner's ruling (a)): the entry of a group with no name follows it when a regroup moves its place among the groups of no name.
#[test]
fn the_entry_of_a_group_with_no_name_follows_it_when_a_group_before_it_is_taken_apart() {
    let first = format!("<draw:g>{}{}</draw:g>", rect("m", (2.0, 12.0, 2.0, 2.0), ""), rect("n", (5.0, 12.0, 2.0, 2.0), ""));
    let (dir, mut s) = with_data_and_no_name(&first, 2);
    assert_eq!(tree(&s), "x y -(m n) -(Rectangle Ellipse)", "neither group has a name");
    assert_eq!(user_rows(&s, 3), 1, "the entry bound by its place, the second of no name");
    let before = json!(top_id(&s, 2));
    ungroup(&mut s, &before);
    let again = save_and_read(&dir, "a.odg", &mut s, "the group before it taken apart");
    assert_eq!(tree(&again), "x y m n -(Rectangle Ellipse)");
    assert_eq!(user_rows(&again, 4), 1, "the row stays with its group");
    let doc_file = part_of(&dir.read("a.odg"), "DiaCraft/document.xml");
    assert!(doc_file.contains("nth=\"1\"") && !doc_file.contains("nth=\"2\""), "{doc_file}");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// `bytes` with the `draw:name` of the group called `name` taken out, and its entry keyed by its place as number `nth` of the groups of no name. The entry no longer says that the standard
/// connection points are gone, which a save says only of a group with a name.
fn rewritten(bytes: &[u8], name: &str, nth: u32) -> Vec<u8> {
    let package = diacraft_odg::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    let files: Vec<(String, Vec<u8>)> = package
        .parts()
        .filter(|n| *n != "mimetype" && *n != "META-INF/manifest.xml")
        .map(|n| {
            let data = package.part(n).unwrap().to_vec();
            let data = match n {
                "content.xml" => String::from_utf8(data).unwrap().replace(&format!(" draw:name=\"{name}\""), "").into_bytes(),
                "DiaCraft/document.xml" => {
                    let text = String::from_utf8(data).unwrap();
                    let keyed = format!("name=\"{name}\"");
                    assert!(text.contains(&keyed), "{text}");
                    let by_place = format!("nth=\"{nth}\"");
                    let mut text = text.replace(&keyed, &format!("name=\"\" {by_place}"));
                    let at = text.find(&by_place).unwrap();
                    let (start, end) = (text[..at].rfind('<').unwrap(), at + text[at..].find('>').unwrap());
                    if let Some(gone) = text[start..end].find(" gone=\"").map(|i| start + i) {
                        let close = gone + 7 + text[gone + 7..].find('"').unwrap();
                        text.replace_range(gone..=close, "");
                    }
                    text.into_bytes()
                }
                _ => data,
            };
            (n.to_owned(), data)
        })
        .collect();
    crate::odg_build::package(crate::odg_build::DRAWING, files)
}

/// A file object grouped: the last sentence (the frame's element moves into the new `draw:g` byte for byte) is in `odg_objects_kept.rs`.
#[test]
fn a_regroup_keeps_the_style_of_a_shape_that_shares_it() {
    let dir = Dir::new();
    let mut s =
        open_drawing(&dir, &Drawing::new().page(&[rect("a", (1.0, 3.0, 2.0, 2.0), ""), rect_on("gr2", "b", (4.0, 3.0, 2.0, 2.0), "")].concat()));
    group(&mut s, &["a", "b"]);
    save_and_read(&dir, "a.odg", &mut s, "grouped");
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(content.matches("style:name=\"gr1\"").count(), 1, "{content}");
    assert!(element(&content, "a").contains("draw:style-name=\"gr1\""), "{content}");
}
