//! The sample diagrams of File, New (`sample.list` and `file.new {sample}`; project rule), through
//! `Session::execute` as the window, the command line and the agents call them. A sample is a command script of the project's own under `samples/`.

use std::collections::BTreeMap;

use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::{check_session, run};

/// The samples, in the order the gallery shows them: the id, the stencils the script needs, and the shapes of the first page (counted from what each diagram holds).
const SAMPLES: [(&str, &[&str], usize); 5] = [
    // A swimlane frame, its list of lanes and four lanes, ten steps and nine connectors.
    ("order_process", &["flowchart", "cross-functional"], 25),
    // A title, ten positions and nine reporting lines.
    ("organization_chart", &["orgchart"], 20),
    // A title, seven blocks, six connectors, three containers and two callouts.
    ("system_overview", &["basic"], 19),
    // A title, eleven devices and ten links.
    ("office_network", &["network", "computers"], 22),
    // Two rooms, two doors, three windows, three desks and chairs, a plant, a meeting table and two room names.
    ("office_floor_plan", &["walls-shell-structure", "office-furniture", "office-accessories"], 17),
];

fn new_sample(id: &str, units: Option<&str>) -> Session {
    let mut s = Session::new();
    let mut params = json!({ "sample": id });
    if let Some(units) = units {
        params["units"] = json!(units);
    }
    let made = run(&mut s, "file.new", params);
    assert_eq!(made["sample"]["id"], id);
    s
}

fn open_stencils(s: &mut Session) -> Vec<String> {
    let listed = run(s, "stencil.list", json!({}));
    listed["stencils"].as_array().unwrap().iter().map(|v| v["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn sample_list_holds_the_five_samples_with_their_words_and_stencils() {
    let mut s = Session::new();
    let listed = run(&mut s, "sample.list", json!({}));
    let entries = listed["samples"].as_array().unwrap();
    assert_eq!(entries.iter().map(|e| e["id"].as_str().unwrap()).collect::<Vec<_>>(), SAMPLES.map(|(id, ..)| id));
    assert!((4..=6).contains(&entries.len()), "four to six samples");
    for (entry, (id, stencils, _)) in entries.iter().zip(SAMPLES) {
        let name = entry["name"].as_str().unwrap();
        let description = entry["description"].as_str().unwrap();
        assert!(!name.is_empty() && name.chars().count() <= 64, "{id}: {name:?}");
        assert!(description.chars().count() > 40 && description.chars().count() <= 300, "{id}: {description:?}");
        let needs: Vec<&str> = entry["stencils"].as_array().unwrap().iter().map(|v| v["id"].as_str().unwrap()).collect();
        assert_eq!(needs, stencils, "{id}");
        assert!(entry["stencils"].as_array().unwrap().iter().all(|v| !v["name"].as_str().unwrap().is_empty()), "{id}");
    }
    // It reads, and needs no drawing.
    assert!(s.document().is_none());
}

/// Each sample is a new drawing that has no file and nothing to undo (a sample is never opened as a file that a save would overwrite).
#[test]
fn each_sample_makes_a_new_unsaved_drawing_with_the_shapes_it_says() {
    for (id, stencils, shapes) in SAMPLES {
        let mut s = new_sample(id, None);
        let status = run(&mut s, "file.status", json!({}));
        assert_eq!(status["has_file"], false, "{id}");
        assert_eq!(status["dirty"], false, "{id}");
        assert_eq!(s.path(), None, "{id}");
        assert_eq!(s.history().map(|h| h.undo_len()), Some(0), "{id}: a new drawing has nothing to undo");
        let refused = s.execute("file.save", &json!({})).unwrap_err().to_string();
        assert!(refused.contains("file.save_as"), "{id}: {refused}");
        check_session(&s).unwrap_or_else(|e| panic!("{id}: {e}"));
        let doc = s.document().unwrap();
        let page = doc.first_foreground_page().unwrap();
        assert_eq!(page.shapes.iter().count(), shapes, "{id}: {:?}", page.shapes.iter().map(|sh| sh.name.clone()).collect::<Vec<_>>());
        assert_eq!(open_stencils(&mut s), stencils, "{id}: the stencils the script needs are the ones open");
    }
}

/// The value of `formula` on a sheet of the first foreground page (a shape's, or with no `id` the page's own), in inches.
fn inches(s: &mut Session, page: u32, id: Option<u32>, formula: &str) -> f64 {
    let mut params = json!({"page": page, "formula": format!("{formula}/1 in")});
    if let Some(id) = id {
        params["id"] = json!(id);
    }
    run(s, "sheet.evaluate", params)["value"].as_f64().unwrap()
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().first_foreground_page().unwrap().id
}

/// The people of the organization chart report as the chart says, and the floor plan is a plan in metres at 1:50 whatever the region ((a)).
#[test]
fn the_samples_hold_what_they_describe() {
    let mut s = new_sample("organization_chart", None);
    let info = run(&mut s, "orgchart.info", json!({}));
    assert_eq!(info["positions"], 10, "{info}");
    assert_eq!(info["links"], 9, "{info}");
    assert_eq!(info["roots"].as_array().map(Vec::len), Some(1), "{info}");
    for units in ["metric", "us"] {
        let mut s = new_sample("office_floor_plan", Some(units));
        let page = first_page(&s);
        let scale = run(&mut s, "sheet.cell", json!({"page": page, "cell": "DrawingScale"}));
        assert_eq!(scale["unit"], "M", "{units}: {scale}");
        assert!((inches(&mut s, page, None, "DrawingScale") / inches(&mut s, page, None, "PageScale") - 50.0).abs() < 1e-6, "{units}");
    }
}

/// The shapes of the first foreground page, each by its pin and its size in inches of the drawing.
fn boxes(s: &mut Session) -> BTreeMap<u32, [f64; 4]> {
    let page = first_page(s);
    let ids: Vec<u32> = s.document().unwrap().page(page).unwrap().shapes.iter().map(|sh| sh.id).collect();
    ids.into_iter().map(|id| (id, ["PinX", "PinY", "Width", "Height"].map(|cell| inches(s, page, Some(id), cell)))).collect()
}

/// A: a sample opens in the person's region and its layout is the same in both, each script setting its own sizes.
#[test]
fn a_sample_is_laid_out_the_same_in_metric_and_us_units() {
    for (id, ..) in SAMPLES {
        let mut metric = new_sample(id, Some("metric"));
        let mut us = new_sample(id, Some("us"));
        let (metric, us) = (boxes(&mut metric), boxes(&mut us));
        assert_eq!(metric.keys().collect::<Vec<_>>(), us.keys().collect::<Vec<_>>(), "{id}");
        for (shape, a) in &metric {
            let b = us[shape];
            assert!(a.iter().zip(b).all(|(m, u)| (m - u).abs() < 0.15), "{id}, shape {shape}: metric {a:?}, us {b:?}");
        }
    }
}

/// Every shape of a sample lies on its first page, in both regions' paper sizes (US Letter and A4).
#[test]
fn every_shape_of_a_sample_lies_on_its_page() {
    for (id, ..) in SAMPLES {
        for units in ["metric", "us"] {
            let mut s = new_sample(id, Some(units));
            let page = first_page(&s);
            let (width, height) = (inches(&mut s, page, None, "PageWidth"), inches(&mut s, page, None, "PageHeight"));
            for (shape, [x, y, w, h]) in boxes(&mut s) {
                // A connector's size is the difference of its ends and may be negative.
                let (w, h) = (w.abs(), h.abs());
                assert!(x - w / 2.0 >= -0.01 && x + w / 2.0 <= width + 0.01, "{id} {units} shape {shape}: x {x} w {w} on {width}");
                assert!(y - h / 2.0 >= -0.01 && y + h / 2.0 <= height + 0.01, "{id} {units} shape {shape}: y {y} h {h} on {height}");
            }
        }
    }
}

#[test]
fn file_new_takes_a_sample_alone_and_names_the_samples_it_has() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    let before = s.document().cloned().unwrap();
    for params in [
        json!({"sample": "order_process", "template": "basic_diagram"}),
        json!({"sample": "order_process", "wizard": {"empty": true}}),
        json!({"sample": "no_such_sample"}),
        json!({"sample": 3}),
        json!({"sample": ""}),
    ] {
        let error = s.execute("file.new", &params).unwrap_err();
        assert!(matches!(error, EngineError::BadParams { .. }), "{params}: {error}");
        assert_eq!(s.document(), Some(&before), "{params}: the open drawing is as it was");
    }
    let words = s.execute("file.new", &json!({"sample": "no_such_sample"})).unwrap_err().to_string();
    assert!(words.contains("order_process") && words.contains("sample.list"), "{words}");
    // A new document cannot be made inside a batch, a sample no more than another.
    let batched = s.execute("command.batch", &json!({"commands": [{"command": "file.new", "params": {"sample": "order_process"}}]}));
    assert!(batched.unwrap_err().to_string().contains("cannot run inside a batch"));
    assert_eq!(s.document(), Some(&before));
}

/// A sample drawing saves as any new drawing does and comes back with its shapes.
#[test]
fn a_sample_saves_and_reopens_with_its_shapes() {
    let dir = crate::stencil_open::Dir::new();
    for (id, _, shapes) in SAMPLES {
        let mut s = new_sample(id, None);
        let path = dir.path(&format!("{id}.diacraft"));
        let saved = run(&mut s, "file.save_as", json!({"path": path}));
        assert_eq!(saved["dirty"], false, "{id}");
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path": path}));
        let doc = again.document().unwrap();
        assert_eq!(doc.first_foreground_page().unwrap().shapes.iter().count(), shapes, "{id}");
    }
}
