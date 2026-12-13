//! Scene opening uses the existing new-drawing lifecycle and import card.
use crate::{
    editing::{edit_window_with, key, key_without_waiting},
    fixture,
    saving::ctrl,
    support::{Rest, TempDir, press, run_command},
};
use diacraft_engine::import::{Imported, words};
use diacraft_engine::{OpenProblem, Session};
use diacraft_testkit::scenejson::{encoded, rect};
use diacraft_ui_egui::{SaveRequest, refusal_text};
use egui::Key;
use egui_kittest::kittest::Queryable;
use serde_json::json;
use std::sync::{Arc, Mutex};
fn source() -> Vec<u8> {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["roughness"] = json!(1);
    encoded(&[e])
}
#[test]
fn open_shows_report_and_save_as() {
    let dir = TempDir::new("scene-save");
    let bytes = source();
    let path = fixture::write(dir.path(), "scene.json", &bytes);
    let target = dir.file("scene.diacraft");
    let output = target.clone();
    let asked = Arc::new(Mutex::new(Vec::<SaveRequest>::new()));
    let calls = asked.clone();
    use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
    let host = Arc::new(MemoryHost::default());
    let mut prefs = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(Some("fr_FR.UTF-8".to_owned()))).0;
    prefs.update(|p| p.engine.proofing.grammar = true);
    prefs.flush().unwrap();
    let settings = host.config_text();
    let mut w = edit_window_with([1280., 900.], |app| {
        app.with_prefs(prefs).opening_at_start(path.clone()).with_save_picker(Arc::new(move |r| {
            calls.lock().unwrap().push(r);
            Some(output.clone())
        }))
    });
    w.rest();
    assert!(w.state().open_error().is_none());
    assert!(w.state().import_note().is_some());
    assert!(!w.state().is_dirty());
    assert!(w.state().session().source().is_none());
    key(&mut w, Key::S, ctrl());
    assert!(target.exists());
    let requests = asked.lock().unwrap();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.kinds.first().unwrap().extension, "diacraft");
    assert!(!request.kinds.iter().any(|k| matches!(k.extension, "json" | "excalidraw")));
    assert_eq!(std::fs::read(path).unwrap(), bytes);
    assert_eq!(host.config_text(), settings, "opening and saving an imported scene leaves settings text unchanged");
}
#[test]
fn rejected_open_preserves_unsaved_drawing() {
    let dir = TempDir::new("scene-refuse");
    let path = fixture::write(dir.path(), "broken.json", br#"{"type":"excalidraw","version":2,"elements":["#);
    let file = path.clone();
    let mut w = edit_window_with([1280., 900.], |app| app.with_file_picker(Arc::new(move || Some(file.clone()))));
    run_command(&mut w, "shape.drop", json!({"master":"rectangle","page":1,"x":2,"y":2}));
    let before = w.state().session().document().cloned();
    let revision = w.state().session().revision();
    key_without_waiting(&mut w, Key::F12, ctrl());
    w.rest();
    assert!(w.state().prompt_open());
    press(&mut w, "prompt.cancel");
    w.rest();
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(w.state().session().document(), before.as_ref());
    key_without_waiting(&mut w, Key::F12, ctrl());
    w.rest();
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert!(w.state().open_error().is_some());
    assert_eq!(w.state().session().document(), before.as_ref());
    assert!(w.state().is_dirty());
    assert_eq!(w.state().session().revision(), revision);
    let text = refusal_text("notes.json", OpenProblem::NotAPackage);
    assert!(text.contains(".excalidraw") && text.contains(".json"), "{text}");
}
#[test]
fn card_uses_engine_words() {
    let dir = TempDir::new("scene-card");
    let path = fixture::write(dir.path(), "scene.excalidraw", &source());
    let mut s = Session::new();
    let result = s.execute("file.open", &json!({"path":path})).unwrap();
    let expected = words(&Imported::from_json(&result["imported"]).unwrap());
    let mut w = edit_window_with([1280., 900.], |app| app.opening_at_start(path));
    w.rest();
    assert_eq!(w.state().import_note(), Some(expected.as_slice()));
    for sentence in &expected {
        assert_eq!(w.query_all_by_label_contains(sentence).count(), 1);
    }
    w.step();
    for sentence in &expected {
        assert_eq!(w.query_all_by_label_contains(sentence).count(), 1);
    }
}

#[test]
fn grouped_scene_uses_native_children_in_the_window() {
    let dir = TempDir::new("scene-groups");
    let mut a = rect("a", 0., 0., 96., 48.);
    let mut b = rect("b", 96., 0., 96., 48.);
    a["groupIds"] = json!(["g"]);
    b["groupIds"] = json!(["g"]);
    let path = fixture::write(dir.path(), "groups.json", &encoded(&[a, b]));
    let mut w = edit_window_with([1280., 900.], |app| app.opening_at_start(path));
    w.rest();
    let doc = w.state().session().document().unwrap();
    let group = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!(group.kind, diacraft_doc::ShapeType::Group);
    assert_eq!(group.children.len(), 2);
    assert!(w.state().import_note().is_some());
    assert!(!w.state().is_dirty());
}
