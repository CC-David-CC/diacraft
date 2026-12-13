//! The data graphic a newly linked shape gets is the one a shape already linked to the same row shows, as the census read it,
//! through `Session::execute` as the control channel, the CLI and MCP call it. Where no such shape shows a graphic, the rule that was built stays:
//! the design applied last on the page, then the built-in designs (`a_linked_shape_with_no_data_graphic_gets_one_while_the_drawing_says_so` in the parent module).

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{costs, graphics, link_row, no_graphics, rect, steps, undo_name};
use crate::run;

/// The design graphic of shape `shape` of page 1 as `data_graphic.list` shows it, `None` for a shape with none.
fn design_of(s: &mut Session, shape: u32) -> Option<Json> {
    graphics(s).into_iter().find(|g| g["shape"] == json!(shape))
}

/// The name of the data graphic of the drawing that shape `shape` of page 1 has, `None` for a shape with none.
fn definition_of(s: &mut Session, shape: u32) -> Option<String> {
    let listed = run(s, "data_graphic.list", json!({"page": 1}));
    let shapes = listed["shapes"].as_array().unwrap();
    shapes.iter().find(|h| h["shape"] == json!(shape)).and_then(|h| h["definition"].as_str().map(str::to_owned))
}

/// The design, field, least and greatest of the design graphic of a shape: what "the same graphic" means for a design.
fn look_of(s: &mut Session, shape: u32) -> (Json, Json, Json, Json) {
    let g = design_of(s, shape).unwrap_or_else(|| panic!("shape {shape} shows no design graphic"));
    (g["design"].clone(), g["field"].clone(), g["min"].clone(), g["max"].clone())
}

/// The census set-up: Alpha, Beta and Gamma linked to rows 1, 2 and 3 of a data set, each with a built-in graphic of its own; a custom data graphic (a Name text) on Alpha only; and a fourth
/// shape with no graphic. → the set, and the shapes Alpha, Beta, Gamma and the fourth.
fn census_page(s: &mut Session) -> (u32, [u32; 4]) {
    let set = costs(s);
    let (alpha, beta, gamma, fourth) = (rect(s, 2.0), rect(s, 5.0), rect(s, 8.0), rect(s, 11.0));
    link_row(s, set, 1, &[alpha]);
    link_row(s, set, 2, &[beta]);
    link_row(s, set, 3, &[gamma]);
    // Beta's own graphic, and Gamma's applied last, so that "the design applied last on the page" is not Beta's.
    run(s, "data_graphic.apply", json!({"design": "estuary-gauge", "ids": [beta], "field": "_VisDM_Cost", "min": 5, "max": 50}));
    run(s, "data_graphic.apply", json!({"design": "sail-tag", "ids": [gamma], "field": "_VisDM_Name"}));
    run(s, "data_graphic.define", json!({"name": "Callout", "items": [{"type": "text", "field": "{Name}"}]}));
    run(s, "data_graphic.apply", json!({"graphic": "Callout", "ids": [alpha]}));
    (set, [alpha, beta, gamma, fourth])
}

#[test]
fn a_shape_linked_to_a_row_gets_the_graphic_the_shape_already_linked_to_it_has() {
    // The census: Beta's row dragged onto the fourth shape; not the custom graphic applied last on the page (Alpha's), nor the design applied last (Gamma's).
    let mut s = crate::blank_session();
    let (set, [alpha, beta, gamma, fourth]) = census_page(&mut s);
    assert_eq!(definition_of(&mut s, alpha).as_deref(), Some("Callout"), "set-up: Alpha shows the custom graphic");
    assert_eq!(design_of(&mut s, gamma).unwrap()["design"], json!("sail-tag"), "set-up: Gamma's is the design applied last");
    let beta_look = look_of(&mut s, beta);
    assert_eq!((beta_look.0.clone(), beta_look.1.clone()), (json!("estuary-gauge"), json!("_VisDM_Cost")), "set-up: Beta's own");

    let before = steps(&s);
    let answer = link_row(&mut s, set, 2, &[fourth]);
    assert_eq!(answer["graphics"], json!([fourth]), "{answer}");
    assert_eq!(look_of(&mut s, fourth), beta_look, "the same graphic as Beta's: the same design, field and range");
    assert_eq!(definition_of(&mut s, fourth), None, "and not the custom graphic of the page");
    assert_eq!(steps(&s), before + 1, "one undo step");
    assert_eq!(undo_name(&s).as_deref(), Some("Link Row to Shape"));

    run(&mut s, "edit.undo", json!({}));
    assert!(design_of(&mut s, fourth).is_none(), "undo takes the link and its graphic together");
    assert_eq!(steps(&s), before);
}

#[test]
fn a_graphic_of_the_drawings_own_that_the_row_s_shape_has_is_given_too() {
    // The same rule when Beta shows a data graphic of the drawing: the new shape is given that one, by name, and no design.
    let mut s = crate::blank_session();
    let (set, [alpha, beta, gamma, fourth]) = census_page(&mut s);
    let items = json!([{"type": "text", "field": "{Name}"}, {"type": "data_bar", "style": "Estuary Gauge", "field": "{Cost}"}]);
    run(&mut s, "data_graphic.define", json!({"name": "Status", "items": items}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Status", "ids": [beta]}));
    assert_eq!(definition_of(&mut s, beta).as_deref(), Some("Status"), "set-up");

    let before = steps(&s);
    link_row(&mut s, set, 2, &[fourth]);
    assert_eq!(definition_of(&mut s, fourth).as_deref(), Some("Status"), "Beta's graphic, not Alpha's callout");
    assert!(design_of(&mut s, fourth).is_none(), "and no design on top of it");
    assert_eq!(steps(&s), before + 1);
    // The others keep what they had.
    assert_eq!(definition_of(&mut s, alpha).as_deref(), Some("Callout"));
    assert_eq!(design_of(&mut s, gamma).unwrap()["design"], json!("sail-tag"));
}

#[test]
fn with_several_shapes_on_the_row_the_first_on_the_page_that_shows_a_graphic_gives_it() {
    // Provisional (nothing has read it): the first such shape in page order, not the lowest ID and not the last applied.
    let mut s = crate::blank_session();
    let set = costs(&mut s);
    let (one, two, three, fourth) = (rect(&mut s, 2.0), rect(&mut s, 5.0), rect(&mut s, 8.0), rect(&mut s, 11.0));
    link_row(&mut s, set, 1, &[one, two, three]);
    run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [one]}));
    run(&mut s, "data_graphic.apply", json!({"design": "sail-tag", "ids": [two], "field": "_VisDM_Name"}));
    run(&mut s, "data_graphic.remove", json!({"ids": [three]}));
    assert!(design_of(&mut s, three).is_none(), "set-up: the third has none");

    link_row(&mut s, set, 1, &[fourth]);
    assert_eq!(look_of(&mut s, fourth).0, json!("reef-beads"), "the first in page order that shows one");

    // Sent to the front, the first shape is the last in page order: the second now comes first.
    run(&mut s, "data_graphic.remove", json!({"ids": [fourth]}));
    run(&mut s, "shape.order", json!({"ids": [one], "to": "front"}));
    let fifth = rect(&mut s, 14.0);
    link_row(&mut s, set, 1, &[fifth]);
    assert_eq!(look_of(&mut s, fifth).0, json!("sail-tag"), "page order, not the order of the IDs");
}

#[test]
fn shapes_linked_in_one_call_to_one_row_all_get_the_graphic() {
    let mut s = crate::blank_session();
    let (set, [_, beta, _, fourth]) = census_page(&mut s);
    let fifth = rect(&mut s, 14.0);
    let beta_look = look_of(&mut s, beta);
    let before = steps(&s);
    let answer = link_row(&mut s, set, 2, &[fourth, fifth]);
    assert_eq!(answer["graphics"], json!([fourth, fifth]), "{answer}");
    assert_eq!((look_of(&mut s, fourth), look_of(&mut s, fifth)), (beta_look.clone(), beta_look));
    assert_eq!(steps(&s), before + 1);
}

#[test]
fn a_row_whose_shapes_show_no_graphic_leaves_the_rule_that_was_built() {
    // Nothing to take: Beta shows no graphic, so the new shape gets the design applied last on the page (Gamma's).
    let mut s = crate::blank_session();
    let (set, [_, beta, _, fourth]) = census_page(&mut s);
    run(&mut s, "data_graphic.remove", json!({"ids": [beta]}));
    assert!(design_of(&mut s, beta).is_none() && definition_of(&mut s, beta).is_none(), "set-up");
    link_row(&mut s, set, 2, &[fourth]);
    assert_eq!(look_of(&mut s, fourth).0, json!("sail-tag"), "the design applied last on the page");
}

#[test]
fn a_drawing_that_says_no_gets_no_graphic_though_the_shape_of_the_row_shows_one() {
    let mut s = crate::blank_session();
    let (set, [_, beta, _, fourth]) = census_page(&mut s);
    assert!(design_of(&mut s, beta).is_some(), "set-up: Beta shows one");
    no_graphics(&mut s);
    link_row(&mut s, set, 2, &[fourth]);
    assert!(design_of(&mut s, fourth).is_none() && definition_of(&mut s, fourth).is_none(), "the drawing says no: no graphic");
}
