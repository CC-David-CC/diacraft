//! Browser-neutral chooser and bounded in-memory file boundary for scenes.
use diacraft_browser::files::{extensions, input_accept};
use diacraft_engine::{
    Session,
    memfs::{self, Keep},
};
use diacraft_testkit::scenejson::{encoded, rect};
use diacraft_ui_egui::Want;
use serde_json::json;
struct Memory;
impl Memory {
    fn on() -> Self {
        memfs::use_on_this_thread(true);
        memfs::clear();
        Self
    }
}
impl Drop for Memory {
    fn drop(&mut self) {
        memfs::clear();
        memfs::use_on_this_thread(false);
    }
}
#[test]
fn chooser_accepts_scene_types() {
    for extension in ["excalidraw", "json"] {
        assert!(extensions(Want::Drawing).contains(&extension));
        assert!(!extensions(Want::Stencil).contains(&extension));
        assert!(!extensions(Want::Picture).contains(&extension));
        assert!(input_accept(Want::Drawing).contains(&format!(".{extension}")));
    }
}
#[test]
fn dropped_bytes_open_via_memfs() {
    let _memory = Memory::on();
    let path = diacraft_ui_egui::place("scene.json");
    memfs::put(&path, encoded(&[rect("a", 0., 0., 96., 48.)]), Keep::Once).unwrap();
    let mut s = Session::new();
    let result = s.execute("file.open", &json!({"path":path})).unwrap();
    assert_eq!(result["file"]["variant"], "excalidraw");
    assert_eq!(result["history"], json!({"undo":0,"redo":0}));
    assert!(s.source().is_none());
    assert!(!s.is_dirty());
    assert_eq!(memfs::entries(), 0);
}
#[test]
fn failed_import_keeps_current_drawing() {
    let _memory = Memory::on();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("page.add", &json!({"name":"Keep"})).unwrap();
    let before = s.document().cloned();
    let rev = s.revision();
    let path = diacraft_ui_egui::place("broken.json");
    memfs::put(&path, br#"{"type":"excalidraw","version":2,"elements":5}"#.to_vec(), Keep::Once).unwrap();
    let error = s.execute("file.open", &json!({"path":path})).unwrap_err().to_string();
    assert!(error.contains("scenejson_malformed"), "{error}");
    assert_eq!(s.document(), before.as_ref());
    assert_eq!(s.revision(), rev);
    assert!(s.is_dirty());
    assert_eq!(memfs::entries(), 0);
}
