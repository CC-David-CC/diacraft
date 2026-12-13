//! A rule the files of the reference application keep and a saved drawing with data graphics broke. The reference application opened such a drawing with no message and showed
//! **no shape at all** (the release check of the owner's ruling on the saved form), where a drawing of the same build with no data graphic opened whole. A reader that leaves shapes out in silence
//! gives no other sign, so the rule is held here on the saved package as the format's reader alone reads it.
//!
//! **The shapes inside a master are numbered from 5** (at least 4 in every sample; the published format says at
//! least 4). The masters of DiaCraft's stencils are ([`MASTER_SHAPE_ID`](diacraft_engine::stencil::MASTER_SHAPE_ID)); those a data graphic makes (the definition, the styles', the border's) were
//! numbered from 1, and the reader left out every instance of one, with the shape it was in.
//!
//! **An instance of a group lists every shape of its master** (every one of 21,355 instances of the samples). An instance written by hand that listed none,
//! and held no cell but its pins, was left out too, so that is held here as well.

use std::collections::BTreeSet;

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition::{Definition, Item, ItemType, MAX_ITEMS, put};
use diacraft_engine::stencil::MASTER_SHAPE_ID;
use serde_json::{Value as Json, json};

use super::{every, plain, saved};
use crate::data_graphic::shape_of;
use crate::edit::drop_shape;
use crate::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

/// The drawing of the release check: three rectangles of the stencil with the Shape Data Cost (a number) and Status (a text), and a data graphic of a data bar on Cost and a colour by value on
/// Status.
fn release_check() -> (Session, [u32; 3]) {
    let mut s = blank_session();
    let ids = [(3.0, "10", "Open"), (6.0, "55", "Done"), (9.0, "90", "Open")].map(|(y, cost, status)| {
        let id = drop_shape(&mut s, "rectangle", 4.0, y);
        let fields = json!([
            {"label": "Cost", "name": "Cost", "type": "number", "value": cost},
            {"label": "Status", "name": "Status", "type": "string", "value": status}
        ]);
        run(&mut s, "shapedata.define", json!({"id": id, "fields": fields}));
        id
    });
    run(&mut s, "data_graphic.define", json!({"name": "Data Graphic", "show_border": true, "items": items()}));
    (s, ids)
}

fn items() -> Json {
    json!([
        {"type": "data_bar", "field": "{Cost}"},
        {"type": "color_by_value", "field": "{Status}", "assignments": [{"value": "Done", "fill": "#fd0000"}, {"value": "Open", "fill": "#fdbe00"}]}
    ])
}

/// Writes the drawing as `dg-release-check.vsdx` into the folder `DIACRAFT_DG_CHECK_FILES` names, for the tester who opens it in the reference application; nothing when it names none.
fn keep_for_tester(bytes: &[u8]) {
    let Some(dir) = std::env::var_os("DIACRAFT_DG_CHECK_FILES") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("dg-release-check.vsdx"), bytes).unwrap();
}

fn give(s: &mut Session, ids: &[u32]) {
    run(s, "data_graphic.apply", json!({"graphic": "Data Graphic", "ids": ids}));
}

/// The shapes inside the masters whose `ID` is below the lowest one a master's shape takes, in words.
fn numbered_too_low(d: &Document) -> Vec<String> {
    let shapes =
        |m: &diacraft_doc::Master| m.shapes.iter().flat_map(|s| every(s)).map(|s| s.id).filter(|id| *id < MASTER_SHAPE_ID).collect::<Vec<u32>>();
    let name = |m: &diacraft_doc::Master| m.name_u.as_deref().unwrap_or_default().to_owned();
    d.masters.iter().filter(|m| !shapes(m).is_empty()).map(|m| format!("{}: {:?}", name(m), shapes(m))).collect()
}

/// What is wrong with the list of shapes inside `instance`, an instance of a master: a shape that stands for none of the master's, and a shape of the master that none stands for, live or deleted.
fn listed_wrong(d: &Document, instance: &Shape) -> Vec<String> {
    let master = d.masters.iter().find(|m| Some(m.id) == instance.master).expect("the master of the instance");
    let held: BTreeSet<u32> = master.shapes.iter().flat_map(|s| every(s)).map(|s| s.id).collect();
    let top: BTreeSet<u32> = master.shapes.iter().map(|s| s.id).collect();
    let mut listed = BTreeSet::new();
    let mut stack: Vec<&Shape> = instance.children.iter().map(|c| &**c).collect();
    while let Some(shape) = stack.pop() {
        listed.extend(shape.master_shape);
        stack.extend(shape.children.iter().map(|c| &**c));
    }
    let say = |words: &str, ids: Vec<&u32>| ids.into_iter().map(|id| format!("{:?}: {words} {id}", master.name_u)).collect::<Vec<String>>();
    let mut wrong = say("no shape", listed.difference(&held).collect());
    wrong.extend(say("not listed", held.difference(&top).filter(|id| !listed.contains(id)).collect()));
    wrong
}

/// What every saved drawing of the release check holds.
fn check_the_file(file: &Document, ids: [u32; 3]) {
    assert_eq!(numbered_too_low(file), Vec::<String>::new());
    for id in ids {
        let host = shape_of(file, 1, id).expect("the rectangle keeps its ID");
        assert_eq!(host.children.len(), 2, "shape {id} holds its border and its bar");
        for member in host.children.iter() {
            assert_eq!(listed_wrong(file, member), Vec::<String>::new(), "shape {id}");
        }
    }
}

#[test]
fn the_shapes_inside_every_master_of_a_saved_drawing_with_a_data_graphic_are_numbered_from_5() {
    let (mut s, ids) = release_check();
    give(&mut s, &ids);
    let bytes = saved(&mut s, &Dir::new(), "new.vsdx");
    keep_for_tester(&bytes);
    check_the_file(&plain(&bytes), ids);
    check_session(&s).unwrap();
}

#[test]
fn a_data_graphic_given_to_the_shapes_of_a_file_and_saved_into_it_numbers_its_masters_shapes_from_5() {
    let (mut s, ids) = release_check();
    let dir = Dir::new();
    saved(&mut s, &dir, "into.vsdx");
    let mut again = opened(&dir.path("into.vsdx"));
    give(&mut again, &ids);
    run(&mut again, "file.save", json!({}));
    check_the_file(&plain(&dir.read("into.vsdx")), ids);
    check_session(&again).unwrap();
}

#[test]
fn the_master_of_every_style_numbers_its_shapes_from_5() {
    let mut d = Document::new_blank();
    let styles: Vec<(ItemType, &str)> = ItemType::ALL.iter().flat_map(|kind| kind.styles().iter().map(|style| (*kind, *style))).collect();
    assert!(styles.len() > 50, "the text styles, the data bars and the icon sets: {}", styles.len());
    for (n, some) in styles.chunks(MAX_ITEMS).enumerate() {
        let mut definition = Definition::new(&format!("Every style {n}"));
        for (kind, style) in some {
            let mut item = Item::new(*kind, "{Cost}");
            item.style = (*style).to_owned();
            definition.items.push(item);
        }
        put(&mut d, definition).unwrap();
    }
    assert!(d.masters.iter().count() > styles.len(), "a master for each style and one for each definition");
    assert_eq!(numbered_too_low(&d), Vec::<String>::new());
}

/// An instance of a group master lists every shape of the master, as it is or as deleted.
#[test]
fn the_member_of_every_style_lists_every_shape_of_its_master() {
    let mut s = blank_session();
    let styles: Vec<(&str, &str)> = ItemType::ALL.iter().flat_map(|kind| kind.styles().iter().map(|style| (kind.word(), *style))).collect();
    let mut ids = Vec::new();
    for ((n, some), y) in styles.chunks(MAX_ITEMS).enumerate().zip([3.0, 6.0, 9.0, 12.0]) {
        let id = drop_shape(&mut s, "rectangle", 4.0, y);
        run(&mut s, "shapedata.define", json!({"id": id, "fields": [{"label": "Cost", "name": "Cost", "type": "number", "value": "55"}]}));
        let items: Vec<Json> = some.iter().map(|(kind, style)| json!({"type": kind, "style": style, "field": "{Cost}"})).collect();
        let name = format!("Every style {n}");
        run(&mut s, "data_graphic.define", json!({"name": name, "items": items}));
        run(&mut s, "data_graphic.apply", json!({"graphic": name, "ids": [id]}));
        ids.push((id, some.len()));
    }
    assert_eq!(ids.iter().map(|(_, count)| count).sum::<usize>(), styles.len(), "every style is drawn");
    let file = plain(&saved(&mut s, &Dir::new(), "styles.vsdx"));
    assert_eq!(numbered_too_low(&file), Vec::<String>::new());
    for (id, count) in ids {
        let host = shape_of(&file, 1, id).expect("the rectangle keeps its ID");
        assert_eq!(host.children.len(), count, "shape {id} holds a member for each item");
        let wrong: Vec<String> = host.children.iter().flat_map(|member| listed_wrong(&file, member)).collect();
        assert_eq!(wrong, Vec::<String>::new(), "shape {id}");
    }
}
