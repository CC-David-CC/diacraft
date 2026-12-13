//! Data graphic links across the native shape-fragment boundary, including the same numeric ID in two different drawings.

use serde_json::json;

use super::{apply_to, close, drawn_share, graphics, host, num};
use crate::clip_shapes::{fragment_of, paste_from};
use crate::{blank_session, check_session, run, snapshot};

const GAUGE: &str = "estuary-gauge";

#[test]
fn a_transferred_host_and_graphic_follow_the_new_host_and_its_field() {
    let mut source = blank_session();
    let source_host = host(&mut source, 3.0, 5.0);
    let source_graphic = apply_to(&mut source, GAUGE, source_host);
    run(&mut source, "edit.copy", json!({"ids": [source_host]}));
    let fragment = fragment_of(&source);

    let mut dest = blank_session();
    let unrelated = host(&mut dest, 1.0, 2.0);
    assert_eq!(unrelated, source_host);
    let before = snapshot(&dest);
    paste_from(&mut dest, &fragment);
    assert_eq!(snapshot(&dest).undo_steps, before.undo_steps + 1);

    let [(graphic, copied_host)] = graphics(&mut dest)[..] else { panic!("one attached graphic should arrive") };
    assert_ne!(copied_host, unrelated);
    assert_ne!(graphic, copied_host);
    run(&mut dest, "shapedata.set", json!({"id": copied_host, "row": "Progress", "value": "25"}));
    run(&mut dest, "shapedata.set", json!({"id": unrelated, "row": "Progress", "value": "90"}));
    close(drawn_share(&dest, GAUGE, graphic), 0.25, "the copied host's field");
    close(drawn_share(&source, GAUGE, source_graphic), 0.4, "the original drawing");

    let gap_below = |s: &diacraft_engine::Session| {
        num(s, copied_host, "PinY") - num(s, copied_host, "Height") / 2.0 - num(s, graphic, "PinY") - num(s, graphic, "Height") / 2.0
    };
    let gap = gap_below(&dest);
    run(&mut dest, "shape.move", json!({"ids": [copied_host], "dx": 1.0, "dy": -0.5}));
    close(num(&dest, graphic, "PinX"), num(&dest, copied_host, "PinX"), "the graphic follows its pasted host");
    run(&mut dest, "shape.resize", json!({"id": copied_host, "x": 3.0, "y": 4.0, "width": 3.0, "height": 2.0}));
    close(gap_below(&dest), gap, "the original paper gap below the resized host");
    check_session(&dest).unwrap();
}

#[test]
fn a_graphic_transferred_without_its_host_keeps_its_value_beside_an_unrelated_identical_id() {
    let mut source = blank_session();
    let source_host = host(&mut source, 3.0, 5.0);
    let graphic = apply_to(&mut source, GAUGE, source_host);
    run(&mut source, "edit.copy", json!({"ids": [graphic]}));
    let fragment = fragment_of(&source);

    let mut dest = blank_session();
    let unrelated = host(&mut dest, 6.0, 2.0);
    assert_eq!(unrelated, source_host);
    run(&mut dest, "shapedata.set", json!({"id": unrelated, "row": "Progress", "value": "80"}));
    let before = snapshot(&dest);
    let result = paste_from(&mut dest, &fragment);
    let pasted = u32::try_from(result["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!(snapshot(&dest).undo_steps, before.undo_steps + 1);

    let listed = run(&mut dest, "data_graphic.list", json!({}));
    let info = &listed["graphics"][0];
    assert_eq!(info["graphic"], pasted);
    assert!(info["shape"].is_null());
    assert_eq!(info["linked"], false);
    let at = (num(&dest, pasted, "PinX"), num(&dest, pasted, "PinY"));
    run(&mut dest, "shapedata.set", json!({"id": unrelated, "row": "Progress", "value": "10"}));
    run(&mut dest, "shape.move", json!({"ids": [unrelated], "dx": 2.0, "dy": 1.0}));
    close(drawn_share(&dest, GAUGE, pasted), 0.4, "the original value after changing the unrelated host");
    close(num(&dest, pasted, "PinX"), at.0, "the independent horizontal position");
    close(num(&dest, pasted, "PinY"), at.1, "the independent vertical position");
    check_session(&dest).unwrap();
}

#[test]
fn a_session_paste_of_a_graphic_on_its_own_page_keeps_the_original_binding() {
    let mut drawing = blank_session();
    let original_host = host(&mut drawing, 3.0, 5.0);
    let original_graphic = apply_to(&mut drawing, GAUGE, original_host);
    run(&mut drawing, "edit.copy", json!({"ids": [original_graphic]}));
    let result = run(&mut drawing, "edit.paste", json!({"page": 1}));
    let pasted = u32::try_from(result["ids"][0].as_u64().unwrap()).unwrap();
    assert_ne!(original_graphic, pasted);
    let links = graphics(&mut drawing);
    assert_eq!(links.len(), 2);
    assert!(links.contains(&(original_graphic, original_host)));
    assert!(links.contains(&(pasted, original_host)));
    run(&mut drawing, "shapedata.set", json!({"id": original_host, "row": "Progress", "value": "80"}));
    for id in [original_graphic, pasted] {
        close(drawn_share(&drawing, GAUGE, id), 0.8, "the two graphics follow the same field");
    }
    check_session(&drawing).unwrap();
}

/// The graphics of page `page`: `(graphic, host)`.
fn graphics_on(s: &mut diacraft_engine::Session, page: u32) -> Vec<(u32, u32)> {
    let said = run(s, "data_graphic.list", json!({ "page": page }));
    said["graphics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (u32::try_from(g["graphic"].as_u64().unwrap()).unwrap(), u32::try_from(g["shape"].as_u64().unwrap()).unwrap()))
        .collect()
}

#[test]
fn a_move_to_another_page_takes_the_graphic_with_its_host_and_a_copy_leaves_each_page_its_own() {
    let mut s = blank_session();
    let host_id = host(&mut s, 3.0, 5.0);
    let graphic = apply_to(&mut s, GAUGE, host_id);
    let page = u32::try_from(run(&mut s, "page.add", json!({"name": "Other"}))["id"].as_u64().unwrap()).unwrap();
    let before = snapshot(&s);
    // A copy: the host and its graphic on the new page, bound to each other, and the originals keep theirs.
    let copied = run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [host_id], "copy": true}));
    assert_eq!(copied["ids"].as_array().unwrap().len(), 2, "the host and its graphic");
    let [(copy, copy_host)] = graphics_on(&mut s, page)[..] else { panic!("one graphic should be on the new page") };
    assert!(copied["ids"].as_array().unwrap().iter().all(|id| [copy, copy_host].contains(&u32::try_from(id.as_u64().unwrap()).unwrap())));
    assert_eq!(graphics_on(&mut s, 1), [(graphic, host_id)], "the original graphic still shows the original host");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo step");
    // A move: the host and its graphic leave the page, bound to each other on the other one.
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [host_id]}));
    assert!(graphics_on(&mut s, 1).is_empty());
    assert!(
        run(&mut s, "data_graphic.list", json!({"page": 1}))["shapes"].as_array().unwrap().is_empty(),
        "no shape of the page names a data graphic"
    );
    let [(moved, moved_host)] = graphics_on(&mut s, page)[..] else { panic!("one graphic should be on the new page") };
    assert_ne!(moved, moved_host);
    check_session(&s).unwrap();
}
