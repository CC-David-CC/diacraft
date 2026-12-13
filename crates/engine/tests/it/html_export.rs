//! `file.export` with an `.html` name writes the drawing as one web page (and the vectors
//!). The drawing is the spec's fixture H (`diacraft_testkit::package::web_page_drawing`), opened from a file called `plan.vsdx`; the page is read back as text.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, web_page_drawing};
use serde_json::{Value, json};

use crate::{blank_session, check_session, run, snapshot};

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-html-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }

    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.path(name)).unwrap()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Fixture H, opened from `plan.vsdx` in `dir`.
fn open_plan(dir: &Dir) -> Session {
    std::fs::write(dir.path("plan.vsdx"), web_page_drawing()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("plan.vsdx")}));
    s
}

fn export(s: &mut Session, dir: &Dir, params: Value) -> (Value, String) {
    let mut params = params;
    params["path"] = json!(dir.path("plan.html"));
    let answer = run(s, "file.export", params);
    (answer, dir.read("plan.html"))
}

fn fails(s: &mut Session, params: Value) -> EngineError {
    s.execute("file.export", &params).unwrap_err()
}

/// The values of every attribute called `name` in the page.
fn values_of(html: &str, name: &str) -> Vec<String> {
    let needle = format!(" {name}=\"");
    html.match_indices(&needle)
        .filter_map(|(at, _)| {
            let rest = html.get(at + needle.len()..)?;
            Some(rest.get(..rest.find('"')?)?.to_owned())
        })
        .collect()
}

fn has_event_attribute(html: &str) -> bool {
    html.match_indices(" on").any(|(at, _)| {
        let name: String = html[at + 1..].chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        html[at + 1 + name.len()..].starts_with('=')
    })
}

/// One file and no other, the pages without the background, the links counted, and nothing in the file that loads or runs.
#[test]
fn a_web_page_is_one_file_with_the_pages_the_links_counted_and_nothing_that_runs() {
    let dir = Dir::new();
    let mut s = open_plan(&dir);
    let before = snapshot(&s).document;
    let (answer, html) = export(&mut s, &dir, json!({}));
    assert_eq!(dir.files(), ["plan.html", "plan.vsdx"], "one file, and no temporary file left");
    assert_eq!(answer["format"], "html");
    assert_eq!(answer["pages"], json!([{"id": 1, "name": "Ground"}, {"id": 2, "name": "First"}]), "the background page is not a page of its own");
    assert_eq!(answer["links"], json!({"written": 2, "refused": 1}));
    assert_eq!(answer["bytes"].as_u64(), Some(html.len() as u64));
    assert!(answer["out"].as_str().unwrap().ends_with("plan.html"));
    assert!(answer["skipped"].is_array());
    assert_eq!(snapshot(&s).document, before, "an export changes nothing in the drawing");
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\">"));
    assert!(html.contains("<title>plan</title>"), "the title is the drawing's name without its type");
    for forbidden in ["<script", "<iframe", "<object", "<embed", "<link", "<?xml", "javascript:"] {
        assert!(!html.contains(forbidden), "{forbidden}");
    }
    assert!(!has_event_attribute(&html));
    for name in ["href", "src"] {
        for address in values_of(&html, name) {
            assert!(address.starts_with("data:image/png;base64,") || address.starts_with('#') || address.starts_with("https://"), "{name}={address}");
        }
    }
    check_session(&s).unwrap();
}

/// The heading, the list of pages, the sections in order, and the grey square of the background in both pictures.
#[test]
fn the_page_has_a_heading_a_list_of_the_pages_and_a_section_for_each() {
    let dir = Dir::new();
    let mut s = open_plan(&dir);
    let (_, html) = export(&mut s, &dir, json!({}));
    assert!(html.contains("<h1>plan</h1>"));
    assert!(html.contains("<li><a href=\"#page-1\">Ground</a></li>") && html.contains("<li><a href=\"#page-2\">First</a></li>"));
    let (a, b) = (html.find("<section id=\"page-1\">").unwrap(), html.find("<section id=\"page-2\">").unwrap());
    assert!(a < b);
    assert!(html.contains("<h2>Ground</h2>") && html.contains("<h2>First</h2>"));
    assert_eq!(html.matches("<svg ").count(), 2);
    assert_eq!(html.matches("fill=\"#c0c0c0\"").count(), 2, "the background's square is drawn in both pictures");
}

/// The shape data of the shown rows, under the page, closed; none for the hidden row; and none at all with `details` off.
#[test]
fn the_shown_shape_data_is_a_table_and_the_hidden_row_is_not() {
    let dir = Dir::new();
    let mut s = open_plan(&dir);
    let (answer, html) = export(&mut s, &dir, json!({}));
    assert_eq!(html.matches("<details>").count(), 1);
    assert!(html.contains("<tr><td>Room A</td><td>Area</td><td>12 m²</td></tr>"), "{html}");
    assert!(!html.contains("K-7") && !html.contains(">Code<"), "the hidden row is left out");
    assert_eq!(answer["data_rows"], 1);
    assert_eq!(answer["data_rows_left_out"], 0);
    let (_, none) = export(&mut s, &dir, json!({"details": false}));
    assert!(!none.contains("<details"));
}

/// A shape whose layers are all hidden is left out of the table, as it is out of the drawing, and a group's members go by their own lists: one on no layer stays.
#[test]
fn a_shape_on_hidden_layers_is_left_out_of_the_table_and_a_group_member_on_no_layer_is_not() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "layer.add", json!({"name": "Hidden", "visible": false}));
    let a = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}))["id"].as_u64().unwrap();
    let b = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 2.0}))["id"].as_u64().unwrap();
    let m = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 2.0}))["id"].as_u64().unwrap();
    let n = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 2.0}))["id"].as_u64().unwrap();
    run(&mut s, "shapedata.define", json!({"id": a, "fields": [{"label": "Secret", "value": "s"}]}));
    run(&mut s, "shapedata.define", json!({"id": b, "fields": [{"label": "Shown", "value": "b"}]}));
    run(&mut s, "shapedata.define", json!({"id": m, "fields": [{"label": "Member", "value": "m"}]}));
    let g = run(&mut s, "shape.group", json!({"ids": [m, n]}))["id"].as_u64().unwrap();
    run(&mut s, "layer.assign", json!({"ids": [a, g], "layers": ["Hidden"]}));
    let (answer, html) = export(&mut s, &dir, json!({"details": true}));
    assert!(!html.contains("Secret"), "a shape whose layers are all hidden is left out of the table");
    assert!(html.contains("<td>Shown</td>"), "a shape on no layer is in the table: {html}");
    assert!(html.contains("<td>Member</td>"), "the member of a group on no layer is in the table: {html}");
    assert_eq!(answer["data_rows"], 2, "the answer counts only the rows written");
}

/// The rectangle's drawing is inside its link, the page link is an anchor, the circle's `javascript:` address is no link; and with one page, the link to the other is not written.
#[test]
fn a_link_wraps_its_shape_and_what_a_click_does_not_follow_is_left_out_and_counted() {
    let dir = Dir::new();
    let mut s = open_plan(&dir);
    let (_, html) = export(&mut s, &dir, json!({}));
    assert!(html.contains("<a href=\"https://example.org/a?b=1\" rel=\"noopener noreferrer\">"), "{html}");
    assert!(html.contains("<a href=\"#page-2\" rel=\"noopener noreferrer\">"));
    assert!(!html.contains("javascript"));
    let at = html.find("<a href=\"https://example.org/a?b=1\"").unwrap();
    let inside = &html[at..html[at..].find("</a>").map(|n| n + at).unwrap()];
    assert!(inside.contains("<title>Room A</title>") && inside.contains("Kitchen &amp; Bath"), "the shape's group and its label are inside the link");
    // A link to a page the file does not hold is not written.
    let (answer, only) = export(&mut s, &dir, json!({"pages": [1]}));
    assert!(!only.contains("href=\"#page-2\""), "no link to a page that is not in the file");
    assert_eq!(answer["links"], json!({"written": 1, "refused": 2}));
}

/// The label is text with its ampersand escaped, a second page shows markup as characters, and outlines are no text.
#[test]
fn text_is_escaped_and_outlines_leave_no_text_element() {
    let dir = Dir::new();
    let mut s = open_plan(&dir);
    let (_, html) = export(&mut s, &dir, json!({}));
    assert!(html.contains(">Kitchen &amp; Bath</text>"));
    assert!(html.contains(">&lt;b&gt;Hi&lt;/b&gt;</text>"));
    assert!(!html.contains("<b>"));
    let (_, outlines) = export(&mut s, &dir, json!({"text": "outlines"}));
    assert!(!outlines.contains("<text"));
}

/// One page is one section and no list; `.htm` and any case of the extension are web pages; the choices of a picture are refused in words, and nothing is written for a refusal.
#[test]
fn one_page_has_no_list_and_what_a_web_page_does_not_take_is_refused() {
    let dir = Dir::new();
    let mut s = open_plan(&dir);
    let (answer, html) = export(&mut s, &dir, json!({"page": 2}));
    assert_eq!(answer["pages"], json!([{"id": 2, "name": "First"}]));
    assert_eq!(html.matches("<section ").count(), 1);
    assert!(!html.contains("<nav"));
    for name in ["plan.htm", "plan.HTML", "plan.Htm"] {
        assert_eq!(run(&mut s, "file.export", json!({"path": dir.path(name)}))["format"], "html", "{name}");
    }
    std::fs::remove_file(dir.path("plan.html")).unwrap();
    let before = dir.files();
    for params in [
        json!({"dpi": 96}),
        json!({"transparent": true}),
        json!({"transparent": false}),
        json!({"compressed": true}),
        json!({"page": 1, "pages": [1]}),
        json!({"page": 1, "pages": "all"}),
        json!({"pages": []}),
        json!({"pages": [99]}),
        json!({"pages": ["one"]}),
        json!({"pages": "some"}),
        json!({"pages": 3}),
        json!({"page": 99}),
        json!({"title": 5}),
        json!({"title": "x".repeat(1001)}),
        json!({"details": "yes"}),
        json!({"text": "paths"}),
    ] {
        let mut with_path = params.clone();
        with_path["path"] = json!(dir.path("no.html"));
        let error = fails(&mut s, with_path);
        assert!(matches!(error, EngineError::BadParams { .. }), "{params}: {error:?}");
        assert!(!error.to_string().chars().any(char::is_control), "{error}");
    }
    assert_eq!(dir.files(), before, "nothing was written");
    let dpi = fails(&mut s, json!({"path": dir.path("no.html"), "dpi": 96}));
    assert!(dpi.to_string().contains("dpi"), "said in words: {dpi}");
}

/// `pages` lists ids, takes them in the order of the drawing, and `all` is every page that is not a background; a title of the caller's is the title.
#[test]
fn a_list_of_pages_is_taken_in_the_drawings_order_and_the_title_is_the_callers() {
    let dir = Dir::new();
    let mut s = open_plan(&dir);
    let (answer, html) = export(&mut s, &dir, json!({"pages": [2, 1, 2], "title": "  My <plan>  "}));
    assert_eq!(answer["pages"], json!([{"id": 1, "name": "Ground"}, {"id": 2, "name": "First"}]));
    assert!(html.contains("<title>My &lt;plan&gt;</title>"));
    let (all, _) = export(&mut s, &dir, json!({"pages": "all"}));
    assert_eq!(all["pages"], answer["pages"]);
    // A page that is a background may be named, and is then a page of its own.
    let (named, _) = export(&mut s, &dir, json!({"pages": [9]}));
    assert_eq!(named["pages"], json!([{"id": 9, "name": "BG"}]));
}

/// A drawing whose every page is a background page exports its first page, as a picture does.
#[test]
fn a_drawing_of_backgrounds_alone_exports_its_first_page() {
    let dir = Dir::new();
    let sheet = r#"<Cell N="PageWidth" V="4"/><Cell N="PageHeight" V="3"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let bytes = VsdxBuilder::new()
        .page(PageSpec::new(1, "One").sheet(sheet).attrs(" Background=\"1\""))
        .page(PageSpec::new(2, "Two").sheet(sheet).attrs(" Background=\"1\""))
        .build();
    std::fs::write(dir.path("bg.vsdx"), bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("bg.vsdx")}));
    let (answer, html) = export(&mut s, &dir, json!({}));
    assert_eq!(answer["pages"].as_array().map(Vec::len), Some(1));
    assert!(html.contains("<title>bg</title>") && html.matches("<section ").count() == 1);
}

/// A file that is there is replaced whole, the drawing's own file is never written, and no document is no export.
#[test]
fn a_file_is_replaced_whole_and_the_drawing_is_never_written() {
    let dir = Dir::new();
    let mut s = open_plan(&dir);
    std::fs::write(dir.path("plan.html"), b"the old page").unwrap();
    let (_, html) = export(&mut s, &dir, json!({}));
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert_eq!(dir.files(), ["plan.html", "plan.vsdx"]);
    let error = fails(&mut s, json!({"path": dir.path("no/such/folder/p.html")}));
    assert!(matches!(error, EngineError::Failed { .. }), "{error:?}");
    assert!(matches!(Session::isolated().execute("file.export", &json!({"path": dir.path("x.html")})), Err(EngineError::Disabled { .. })));
    // A link whose name is a web page and that leads to the drawing is the drawing itself, which no export writes.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.path("plan.vsdx"), dir.path("link.html")).unwrap();
        assert!(s.execute("file.export", &json!({"path": dir.path("link.html")})).is_err());
    }
    let bytes = std::fs::read(dir.path("plan.vsdx")).unwrap();
    assert_eq!(bytes, web_page_drawing(), "the drawing's file is as it was");
}

/// A link of this drawing to a shape is an anchor on that shape; the default link is the one marked, else the first by `SortKey`; the others are rows of the data table; a link a click
/// does not follow is counted and not listed.
#[test]
fn the_links_of_a_shape_follow_the_rules_of_a_click() {
    let dir = Dir::new();
    let sheet = r#"<Cell N="PageWidth" V="4"/><Cell N="PageHeight" V="3"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let geometry = r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/><Cell N="LinePattern" V="1"/>
<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row></Section>"#;
    let row = |name: &str, address: &str, sub: &str, sort: &str, desc: &str, hidden: &str, window: &str| {
        format!(
            r#"<Row N="{name}"><Cell N="Description" V="{desc}"/><Cell N="Address" V="{address}"/><Cell N="SubAddress" V="{sub}"/><Cell N="SortKey" V="{sort}"/><Cell N="Invisible" V="{hidden}"/><Cell N="NewWindow" V="{window}"/><Cell N="Default" V="0"/></Row>"#
        )
    };
    // No row is the default: the lowest sort key is the drawing's link, the others are listed, a hidden one is not, and a file address is refused.
    let links = format!(
        r#"<Section N="Hyperlink">{}{}{}{}{}</Section>"#,
        row("Row_1", "https://example.org/two", "", "2", "Second site", "0", "1"),
        row("Row_2", "https://example.org/one", "", "1", "First site", "0", "0"),
        row("Row_3", "https://example.org/hidden", "", "0.5", "Hidden", "1", "0"),
        row("Row_4", "file:///etc/passwd", "", "3", "A file", "0", "0"),
        row("Row_5", "", "Target/Sheet.2", "4", "The other shape", "0", "0"),
    );
    let one = format!(
        r#"<Shape ID="1" Name="Linker" NameU="Linker">{geometry}{links}</Shape><Shape ID="2" Name="Target" NameU="Target">{geometry}</Shape>"#
    );
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Target").sheet(sheet).shapes(&one)).build();
    std::fs::write(dir.path("d.vsdx"), bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("d.vsdx")}));
    let (answer, html) = export(&mut s, &dir, json!({"title": "t"}));
    assert!(
        html.contains("<a href=\"https://example.org/one\" rel=\"noopener noreferrer\" title=\"First site\">"),
        "the drawing's link is the lowest sort key's"
    );
    assert!(
        html.contains("<a href=\"https://example.org/two\" rel=\"noopener noreferrer\" target=\"_blank\">Second site</a>"),
        "a listed link, in a window of its own"
    );
    assert!(html.contains("<a href=\"#shape-1-2\" rel=\"noopener noreferrer\">The other shape</a>"), "a link to a shape of the page");
    assert!(html.contains(" id=\"shape-1-2\""), "the shape it points at is an anchor");
    assert!(!html.contains("hidden") && !html.contains("passwd"));
    assert_eq!(answer["links"], json!({"written": 3, "refused": 1}));
}

/// A shape data value that holds a formula and no saved value shows what the formula works out to.
#[test]
fn a_shape_data_value_with_a_formula_and_no_saved_value_shows_its_answer() {
    let dir = Dir::new();
    let sheet = r#"<Cell N="PageWidth" V="4"/><Cell N="PageHeight" V="3"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let shape = r#"<Shape ID="1" Name="Gauge" NameU="Gauge"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>
<Section N="Property"><Row N="Total"><Cell N="Label" V="Total"/><Cell N="Type" V="2"/><Cell N="Value" F="1+1"/></Row></Section></Shape>"#;
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "P").sheet(sheet).shapes(shape)).build();
    std::fs::write(dir.path("d.vsdx"), bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("d.vsdx")}));
    let (_, html) = export(&mut s, &dir, json!({}));
    assert!(html.contains("<tr><td>Gauge</td><td>Total</td><td>2</td></tr>"), "{html}");
}
