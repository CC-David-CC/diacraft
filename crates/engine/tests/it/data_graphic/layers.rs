//! Built: data graphics shown and hidden by the page's Data Graphic layer (the owner's ruling of 2026-12-11),
//! through `Session::execute` as the control channel, the CLI and MCP call the commands.

use diacraft_doc::Shape;
use diacraft_engine::Session;
use diacraft_engine::draw::layers::{Standing, page_standing};
use serde_json::{Value as Json, json};

use super::{doc, shape, user_of};
use crate::edit::drop_shape;
use crate::native_common::{Dir, opened};
use crate::{blank_session, check_session, run, snapshot};

const LAYER: &str = "Data Graphic";

fn define(s: &mut Session) {
    run(
        s,
        "data_graphic.define",
        json!({"name": "Two", "items": [{"type": "text", "field": "{Name}"}, {"type": "data_bar", "field": "{Progress}"}]}),
    );
}

/// Three squares with the fields Name and Progress.
fn three_squares(s: &mut Session) -> Vec<u32> {
    (0..3)
        .map(|n| {
            let id = drop_shape(s, "rectangle", 2.0 + 3.0 * f64::from(n), 5.0);
            run(
                s,
                "shapedata.define",
                json!({"id": id, "fields": [
                    {"label": "Name", "name": "Name", "type": "string", "value": "Alpha"},
                    {"label": "Progress", "name": "Progress", "type": "number", "value": "40"}
                ]}),
            );
            id
        })
        .collect()
}

fn give(s: &mut Session, ids: &[u32]) {
    run(s, "data_graphic.apply", json!({"graphic": "Two", "ids": ids}));
}

/// Three squares each with a data graphic of two items.
fn shown(s: &mut Session) -> Vec<u32> {
    let squares = three_squares(s);
    define(s);
    give(s, &squares);
    squares
}

fn members(s: &Session, host: u32) -> Vec<Shape> {
    shape(s, host).children.iter().filter(|c| user_of(c, "visDGCalloutItem").is_some()).map(|c| (**c).clone()).collect()
}

fn every(shape: &Shape) -> Vec<&Shape> {
    let mut out = vec![shape];
    for child in shape.children.iter().filter(|c| !c.del) {
        out.extend(every(child));
    }
    out
}

/// The members of every square, and every shape inside each.
fn drawn(s: &Session, squares: &[u32]) -> Vec<Shape> {
    squares.iter().flat_map(|id| members(s, *id)).flat_map(|m| every(&m).into_iter().cloned().collect::<Vec<_>>()).collect()
}

fn layers(s: &mut Session) -> Vec<Json> {
    run(s, "layer.list", json!({}))["layers"].as_array().unwrap().clone()
}

fn the_layer(s: &mut Session) -> Json {
    let found: Vec<Json> = layers(s).into_iter().filter(|l| l["name"] == LAYER).collect();
    assert_eq!(found.len(), 1, "one layer called {LAYER}");
    found.into_iter().next().unwrap()
}

fn layer_list(shape: &Shape) -> Option<String> {
    shape.sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn standing(s: &Session, id: u32) -> Standing {
    page_standing(doc(s), 1).unwrap().get(&id).copied().unwrap_or_default()
}

/// A change of the layer's marks as Layer Properties sends it: a batch, so that the step of Undo is named as the dialog is.
fn set(s: &mut Session, change: Json) {
    let mut params = json!({"layer": LAYER});
    for (key, value) in change.as_object().unwrap() {
        params[key] = value.clone();
    }
    run(s, "command.batch", json!({"commands": [{"command": "layer.set", "params": params}], "label": "Layer Properties"}));
}

#[test]
fn the_page_has_one_data_graphic_layer_that_holds_the_six_members_and_none_of_the_squares() {
    let mut s = blank_session();
    let squares = shown(&mut s);
    assert_eq!(layers(&mut s).len(), 1);
    let ix = the_layer(&mut s)["id"].to_string();
    let parts = drawn(&s, &squares);
    assert_eq!(squares.iter().map(|id| members(&s, *id).len()).sum::<usize>(), 6);
    for part in &parts {
        assert_eq!(layer_list(part).as_deref(), Some(ix.as_str()), "shape {}", part.id);
    }
    for square in &squares {
        assert_eq!(layer_list(&shape(&s, *square)), None, "square {square}");
    }
    check_session(&s).unwrap();
}

#[test]
fn clearing_visible_hides_the_members_and_not_the_squares_in_one_step() {
    let mut s = blank_session();
    let squares = shown(&mut s);
    let parts = drawn(&s, &squares);
    let steps = snapshot(&s).undo_steps;
    set(&mut s, json!({"visible": false}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Layer Properties"));
    assert!(parts.iter().all(|p| standing(&s, p.id).hidden));
    assert!(squares.iter().all(|id| !standing(&s, *id).hidden));
    set(&mut s, json!({"visible": true}));
    assert!(parts.iter().all(|p| !standing(&s, p.id).hidden));
    assert_eq!(drawn(&s, &squares), parts, "the cells are as they were");
}

#[test]
fn print_and_visible_act_on_their_own() {
    let mut s = blank_session();
    let squares = shown(&mut s);
    let parts = drawn(&s, &squares);
    // Visible and not Print: on screen, left off paper.
    set(&mut s, json!({"print": false}));
    assert!(parts.iter().all(|p| !standing(&s, p.id).hidden && standing(&s, p.id).off_paper));
    assert!(squares.iter().all(|id| !standing(&s, *id).off_paper));
    // Print and not Visible: off screen, printed.
    set(&mut s, json!({"print": true, "visible": false}));
    assert!(parts.iter().all(|p| standing(&s, p.id).hidden && !standing(&s, p.id).off_paper));
}

#[test]
fn a_layer_of_the_name_that_is_hidden_is_used_as_it_is() {
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    run(&mut s, "layer.add", json!({"name": LAYER, "visible": false}));
    define(&mut s);
    give(&mut s, &squares);
    assert_eq!(layers(&mut s).len(), 1, "no second layer");
    let parts = drawn(&s, &squares);
    assert!(!parts.is_empty() && parts.iter().all(|p| standing(&s, p.id).hidden), "the new members are hidden at once");
}

#[test]
fn a_design_graphic_is_on_the_layer_too() {
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    let said = run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [squares[0]]}));
    let graphic = u32::try_from(said["graphics"][0]["graphic"].as_u64().unwrap()).unwrap();
    let ix = the_layer(&mut s)["id"].to_string();
    for part in every(&shape(&s, graphic)) {
        assert_eq!(layer_list(part).as_deref(), Some(ix.as_str()), "shape {}", part.id);
    }
    assert_eq!(layer_list(&shape(&s, squares[0])), None);
    check_session(&s).unwrap();
}

#[test]
fn saved_drawings_reopen_with_the_layers_marks_and_every_members_list() {
    for name in ["marks.diacraft", "marks.vsdx"] {
        let mut s = blank_session();
        let squares = shown(&mut s);
        set(&mut s, json!({"visible": false, "print": false}));
        let ix = the_layer(&mut s)["id"].to_string();
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut again = opened(&dir.path(name));
        let layer = the_layer(&mut again);
        assert_eq!((layer["visible"].as_bool(), layer["print"].as_bool()), (Some(false), Some(false)), "{name}");
        let parts = drawn(&again, &squares);
        assert!(!parts.is_empty(), "{name}: the members are there");
        for part in &parts {
            assert_eq!(layer_list(part).as_deref(), Some(ix.as_str()), "{name}: shape {}", part.id);
        }
    }
}

#[test]
fn taking_one_graphic_off_removes_its_members_as_one_step_named_so_and_leaves_the_layer() {
    let mut s = blank_session();
    let squares = shown(&mut s);
    let count = |s: &Session| squares.iter().map(|id| members(s, *id).len()).sum::<usize>();
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "data_graphic.remove", json!({"ids": [squares[0]]}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Remove Data Graphic"));
    assert_eq!(count(&s), 4);
    assert!(members(&s, squares[0]).is_empty());
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(count(&s), 6);
    run(&mut s, "data_graphic.remove", json!({"ids": squares}));
    assert_eq!(count(&s), 0);
    the_layer(&mut s);
    check_session(&s).unwrap();
}

#[test]
fn a_locked_data_graphic_layer_does_not_stop_a_graphic_being_drawn_again_or_taken_off() {
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    run(&mut s, "layer.add", json!({"name": LAYER, "lock": true}));
    define(&mut s);
    give(&mut s, &squares);
    assert_eq!(members(&s, squares[0]).len(), 2, "drawn on the locked layer");
    run(&mut s, "data_graphic.item_delete", json!({"name": "Two", "index": 1}));
    assert_eq!(members(&s, squares[0]).len(), 1, "drawn again");
    run(&mut s, "data_graphic.remove", json!({"ids": [squares[1]]}));
    assert!(members(&s, squares[1]).is_empty());
    // A person still cannot change a member on it.
    let member = members(&s, squares[0])[0].id;
    let e = s.execute("shape.move", &json!({"ids": [member], "dx": 1.0, "dy": 0.0})).expect_err("a locked member").to_string();
    assert!(e.contains("locked"), "{e}");
    check_session(&s).unwrap();
}
