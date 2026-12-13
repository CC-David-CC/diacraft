//! Generated scene inputs through the actual command-line binary.
use crate::{TempDir, cli, json_lines, s, text};
use diacraft_engine::Session;
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::{Value, json};
fn source() -> Vec<u8> {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["type"] = json!("embeddable");
    // Smooth, so the one note is the embedded element's: a missing `roughness` is 1, and its sketch note would be said first.
    e["roughness"] = json!(0);
    encoded(&[e])
}
fn run(command: &str, input: &std::path::Path, out: &std::path::Path) -> Value {
    let r = cli(&[command, s(input), "--out", s(out)], None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    json_lines(&r.stdout).remove(0)
}
#[test]
fn converts_to_three_drawing_types() {
    let d = TempDir::new("scene-convert");
    let bytes = source();
    let input = d.write("scene.data", &bytes);
    for ext in ["diacraft", "vsdx", "odg"] {
        let out = d.path(&format!("out.{ext}"));
        let r = run("convert", &input, &out);
        assert_eq!(r["in"], "excalidraw");
        let mut session = Session::new();
        let opened = session.execute("file.open", &json!({"path":out})).unwrap();
        assert!(opened.get("imported").is_none());
        assert_eq!(session.document().unwrap().pages.get(0).unwrap().shapes.len(), 1);
    }
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}
#[test]
fn export_and_convert_read_scene_bytes() {
    let d = TempDir::new("scene-pictures");
    let bytes = source();
    let input = d.write("scene.data", &bytes);
    for command in ["export", "convert"] {
        for ext in ["png", "svg", "pdf"] {
            let out = d.path(&format!("{command}.{ext}"));
            let r = run(command, &input, &out);
            if command == "convert" {
                assert_eq!(r["in"], "excalidraw");
            }
            let bytes = std::fs::read(out).unwrap();
            match ext {
                "png" => assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n")),
                "pdf" => assert!(bytes.starts_with(b"%PDF-")),
                _ => assert!(String::from_utf8(bytes).unwrap().contains("<svg")),
            };
        }
    }
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}
#[test]
fn warnings_are_not_lost() {
    let d = TempDir::new("scene-notes");
    let input = d.write("scene.json", &source());
    for command in ["convert", "export"] {
        let r = run(command, &input, &d.path(&format!("{command}.svg")));
        assert_eq!(r["imported"]["notes"][0]["class"], "scenejson_element_approximated");
        assert_eq!(r["imported"]["notes"][0]["count"], 1);
    }
    let r = run("convert", &input, &d.path("out.diacraft"));
    assert_eq!(r["imported"]["notes"][0]["count"], 1);
}
#[test]
fn refuses_output_over_input() {
    let d = TempDir::new("scene-self");
    let bytes = source();
    let input = d.write("scene.svg", &bytes);
    for command in ["convert", "export"] {
        let r = cli(&[command, s(&input), "--out", s(&input)], None);
        assert!(!r.status.success());
        assert!(text(&r.stderr).contains("drawing itself"));
        assert_eq!(std::fs::read(&input).unwrap(), bytes);
    }
}
#[test]
fn a_damaged_scene_is_refused_in_words_and_nothing_is_written() {
    let d = TempDir::new("scene-damaged");
    let input = d.write("broken.excalidraw", br#"{"type":"excalidraw","version":2,"elements":["#);
    for (command, ext) in [("export", "png"), ("convert", "diacraft")] {
        let out = d.path(&format!("{command}.{ext}"));
        let r = cli(&[command, s(&input), "--out", s(&out)], None);
        assert!(!r.status.success(), "{command}");
        let said = text(&r.stderr);
        assert!(said.contains("damaged") && said.contains("scenejson_malformed"), "{command}: {said}");
        assert!(!out.exists(), "{command} wrote nothing");
    }
}
