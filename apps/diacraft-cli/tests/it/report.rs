//! `diacraft-cli report`: the binary, run over a drawing built in code (fixture **R**: a page "Plan" with a desk, a chair
//! and a lamp, and a page "Store" with a box, each of the Asset class), and the CSV files it writes. The Inventory report runs over
//! fixture **I** of part E, made by the engine's own commands and saved as a `.diacraft` file.

use diacraft_engine::Session;
use diacraft_engine::memory::Budget;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

const BOM: &str = "\u{feff}";

const ASSET_HEADER: &str =
    "Text,Name,Department,Asset number,Serial number,Manufacturer,Product number,Product description,Purchase date,Base elevation";

/// An asset shape: its text, its Name and its Asset number.
fn asset(id: u32, words: &str, name: &str, number: &str) -> String {
    shape(
        id,
        &format!(
            r##"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/>
<Section N="Property">
<Row N="ShapeClass"><Cell N="Value" V="Asset" U="STR"/></Row>
<Row N="Name"><Cell N="Value" V="{name}" U="STR"/></Row>
<Row N="AssetNumber"><Cell N="Value" V="{number}" U="STR"/></Row>
</Section>
<Text><cp IX="0"/>{words}</Text>"##
        ),
    )
}

/// Fixture R as a VSDX drawing.
fn fixture_r() -> Vec<u8> {
    let sheet = r#"<Cell N="PageWidth" V="4"/><Cell N="PageHeight" V="3"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let plan = asset(1, "Desk, oak", "Ana&apos;s &quot;big&quot; desk", "A-1") + &asset(2, "=1+2", "", "-5") + &asset(3, " Lamp ", "", "");
    let store = asset(1, "Box", "", "");
    VsdxBuilder::new().page(PageSpec::new(1, "Plan").sheet(sheet).shapes(&plan)).page(PageSpec::new(2, "Store").sheet(sheet).shapes(&store)).build()
}

/// A drawing with one page and no asset.
fn no_asset() -> Vec<u8> {
    let sheet = r#"<Cell N="PageWidth" V="4"/><Cell N="PageHeight" V="3"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let plain = shape(1, r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#);
    VsdxBuilder::new().page(PageSpec::new(1, "Plan").sheet(sheet).shapes(&plain)).build()
}

fn file_text(path: &std::path::Path) -> String {
    String::from_utf8(std::fs::read(path).unwrap()).unwrap()
}

/// The file, the answer as one JSON line, exit 0.
#[test]
fn rpt_v10_a_report_is_written_as_the_specified_file_and_the_line_says_so() {
    let dir = TempDir::new("report-v10");
    let drawing = dir.write("R.vsdx", &fixture_r());
    let out = dir.path("a.csv");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--out", s(&out)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let expected = format!("{BOM}{ASSET_HEADER}\r\n\"Desk, oak\",\"Ana's \"\"big\"\" desk\",,A-1,,,,,,\r\n'=1+2,,,-5,,,,,,\r\nLamp,,,,,,,,,\r\n");
    assert_eq!(file_text(&out), expected);
    let lines = json_lines(&run.stdout);
    assert_eq!(lines.len(), 1, "one JSON line");
    let line = &lines[0];
    assert_eq!(
        (line["report"].as_str(), line["scope"].as_str(), line["matched"].as_u64(), line["rows"].as_u64()),
        (Some("asset-report"), Some("page"), Some(3), Some(3))
    );
    assert_eq!(line["bytes"].as_u64(), Some(expected.len() as u64));
    assert_eq!(line["cut"], false);
    assert!(line["notes"].to_string().contains("1 field that a spreadsheet would run"), "{line}");
    assert!(text(&run.stderr).is_empty(), "nothing on standard error: {}", text(&run.stderr));
}

/// A name that is not .csv exits 2 with words, and nothing is read or written.
#[test]
fn rpt_v10_an_out_of_another_type_is_a_mistake_in_the_line() {
    let dir = TempDir::new("report-v10-type");
    let drawing = dir.write("R.vsdx", &fixture_r());
    for bad in ["a.txt", "a", "a.csv.txt", "a.xlsx"] {
        let out = dir.path(bad);
        let run = cli(&["report", s(&drawing), "--report", "asset-report", "--out", s(&out)], None);
        assert_eq!(run.status.code(), Some(2), "{bad}: {}", text(&run.stderr));
        assert!(text(&run.stderr).contains(".csv"), "{bad}: {}", text(&run.stderr));
        assert!(text(&run.stdout).is_empty());
        assert!(!out.exists(), "{bad}");
    }
    // The type is judged in any letter case.
    let out = dir.path("A.CSV");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--out", s(&out)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    assert!(out.exists());
}

/// From the line: every page with a Page column, one page by its number, a semicolon, a tab.
#[test]
fn the_scope_and_the_separator_are_options_of_the_line() {
    let dir = TempDir::new("report-scope");
    let drawing = dir.write("R.vsdx", &fixture_r());
    let all = dir.path("all.csv");
    let run = cli(&["report", s(&drawing), "--report", "Asset report", "--all-pages", "--out", s(&all)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let text_all = file_text(&all);
    let lines: Vec<&str> = text_all.trim_start_matches(BOM).split("\r\n").collect();
    assert_eq!(lines[0], format!("Page,{ASSET_HEADER}"));
    assert_eq!(lines[4], "Store,Box,,,,,,,,,");
    let line = &json_lines(&run.stdout)[0];
    assert_eq!((line["scope"].as_str(), line["pages"].as_u64(), line["rows"].as_u64()), (Some("all"), Some(2), Some(4)));

    // Page 2 is the Store, counted as export counts: the pages that are not backgrounds first.
    let store = dir.path("store.csv");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--page", "2", "--out", s(&store)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    assert_eq!(file_text(&store), format!("{BOM}{ASSET_HEADER}\r\nBox,,,,,,,,,\r\n"));

    let semi = dir.path("semi.csv");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--separator", "Semicolon", "--out", s(&semi)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let text_semi = file_text(&semi);
    let lines: Vec<&str> = text_semi.trim_start_matches(BOM).split("\r\n").collect();
    assert_eq!(lines[0], ASSET_HEADER.replace(',', ";"));
    assert_eq!(lines[1], "Desk, oak;\"Ana's \"\"big\"\" desk\";;A-1;;;;;;");

    let tab = dir.path("tab.csv");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--separator", "tab", "--out", s(&tab)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    assert!(file_text(&tab).trim_start_matches(BOM).starts_with(&ASSET_HEADER.replace(',', "\t")));

    // A page the drawing does not have is a failure in words (status 1), and writes nothing.
    let none = dir.path("none.csv");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--page", "9", "--out", s(&none)], None);
    assert_eq!(run.status.code(), Some(1), "{}", text(&run.stderr));
    assert!(text(&run.stderr).contains("there is no page 9"), "{}", text(&run.stderr));
    assert!(!none.exists());
}

/// From the line: a report that matches nothing writes no file, says so, and ends with status 0; a file that was there is left as it was.
#[test]
fn a_report_that_matches_nothing_writes_no_file_and_ends_well() {
    let dir = TempDir::new("report-none");
    let drawing = dir.write("N.vsdx", &no_asset());
    let out = dir.path("a.csv");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--out", s(&out)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let line = &json_lines(&run.stdout)[0];
    assert_eq!((line["matched"].as_u64(), line["rows"].as_u64(), line["bytes"].as_u64()), (Some(0), Some(0), Some(0)));
    assert!(line["message"].as_str().unwrap().contains("Asset report"), "{line}");
    assert!(!out.exists());
    dir.write("a.csv", b"keep");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--out", s(&out)], None);
    assert!(run.status.success());
    assert_eq!(file_text(&out), "keep");
}

/// `--list` prints the reports and the limits, and writes nothing.
#[test]
fn list_prints_the_reports_and_the_limits() {
    let dir = TempDir::new("report-list");
    let drawing = dir.write("R.vsdx", &fixture_r());
    let run = cli(&["report", s(&drawing), "--list"], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let lines = json_lines(&run.stdout);
    assert_eq!(lines.len(), 1);
    let ids: Vec<&str> = lines[0]["reports"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), 10);
    assert_eq!(ids[0], "inventory", "Inventory comes first");
    assert!(ids.contains(&"asset-report") && ids.contains(&"door-schedule"), "{ids:?}");
    assert_eq!(lines[0]["caps"]["rows"], 500);
}

/// `--list` answers without reading the drawing: a path that is not there, or no path, prints the same list.
#[test]
fn list_needs_no_drawing() {
    let dir = TempDir::new("report-list-no-drawing");
    let drawing = dir.write("R.vsdx", &fixture_r());
    let with = cli(&["report", s(&drawing), "--list"], None);
    let missing = cli(&["report", s(&dir.path("missing.vsdx")), "--list"], None);
    let none = cli(&["report", "--list"], None);
    for run in [&with, &missing, &none] {
        assert!(run.status.success(), "{}", text(&run.stderr));
        assert!(text(&run.stderr).is_empty(), "{}", text(&run.stderr));
    }
    assert_eq!(missing.stdout, with.stdout, "a path that is not there makes no difference");
    assert_eq!(none.stdout, with.stdout, "no path makes no difference");
}

/// The mistakes in the line are status 2 and say what is wrong; nothing is written.
#[test]
fn mistakes_in_the_line_are_status_two() {
    let dir = TempDir::new("report-mistakes");
    let drawing = dir.write("R.vsdx", &fixture_r());
    let (d, out) = (s(&drawing).to_owned(), s(&dir.path("a.csv")).to_owned());
    let cases: [(&[&str], &str); 10] = [
        (&["report"], "give the drawing's file"),
        (&["report", &d], "no report to run"),
        (&["report", &d, "--report", "asset-report"], "nowhere to write"),
        (&["report", &d, "--out", &out], "no report to run"),
        (&["report", &d, "--list", "--report", "asset-report"], "--list goes alone"),
        (&["report", &d, "--list", "--out", &out], "--list goes alone"),
        (&["report", &d, "--report", "asset-report", "--out", &out, "--all-pages", "--page", "1"], "give one"),
        (&["report", &d, "--report", "asset-report", "--out", &out, "--separator", "pipe"], "--separator must be"),
        (&["report", &d, "--report", "asset-report", "--out", &out, "--page", "0"], "--page"),
        (&["report", &d, &d, "--report", "asset-report", "--out", &out], "second file"),
    ];
    for (args, words) in cases {
        let run = cli(args, None);
        assert_eq!(run.status.code(), Some(2), "{args:?}: {}", text(&run.stderr));
        assert!(text(&run.stderr).contains(words), "{args:?}: {}", text(&run.stderr));
        assert!(text(&run.stdout).is_empty(), "{args:?}");
    }
    assert!(!dir.path("a.csv").exists());
}

/// A drawing that cannot be read is status 1 in words, an unknown report too, and the path is never repeated.
#[test]
fn a_drawing_that_cannot_be_read_or_a_report_that_is_not_there_is_status_one() {
    let dir = TempDir::new("report-failures");
    let out = dir.path("a.csv");
    let missing = dir.path("missing.vsdx");
    let run = cli(&["report", s(&missing), "--report", "asset-report", "--out", s(&out)], None);
    assert_eq!(run.status.code(), Some(1), "{}", text(&run.stderr));
    assert!(text(&run.stderr).contains("cannot open the drawing"), "{}", text(&run.stderr));
    let drawing = dir.write("R.vsdx", &fixture_r());
    let run = cli(&["report", s(&drawing), "--report", "no-such-report", "--out", s(&out)], None);
    assert_eq!(run.status.code(), Some(1), "{}", text(&run.stderr));
    assert!(text(&run.stderr).contains("there is no report"), "{}", text(&run.stderr));
    assert!(!out.exists());
    // A folder that is not there for the file.
    let deep = dir.path("no/such/a.csv");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--out", s(&deep)], None);
    assert_eq!(run.status.code(), Some(1), "{}", text(&run.stderr));
    assert!(text(&run.stderr).contains("could not be saved"), "{}", text(&run.stderr));
}

fn run(session: &mut Session, id: &str, params: Value) -> Value {
    session.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// Fixture I of part E, saved as `I.diacraft` in `dir`: on page "Plan" three Rectangles, two Circles, a connector, a Triangle and a Square grouped and a
/// drawn rectangle; a page "Store" with one Rectangle; a background page "BG" behind "Plan" with one Octagon.
fn fixture_i(dir: &TempDir) -> std::path::PathBuf {
    let mut session = diacraft_testkit::fixtures::landscape_session_on(Budget::private());
    let put = |session: &mut Session, page: u64, master: &str, x: f64, y: f64| {
        run(session, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y}))["id"].as_u64().unwrap()
    };
    run(&mut session, "page.rename", json!({"id": 1, "name": "Plan"}));
    let rectangle = put(&mut session, 1, "rectangle", 1.0, 1.0);
    put(&mut session, 1, "rectangle", 2.5, 1.0);
    put(&mut session, 1, "rectangle", 4.0, 1.0);
    let circle = put(&mut session, 1, "circle", 1.0, 4.0);
    put(&mut session, 1, "circle", 2.5, 4.0);
    run(&mut session, "connector.add", json!({"from": {"id": rectangle}, "to": {"id": circle}}));
    let triangle = put(&mut session, 1, "triangle", 6.0, 5.0);
    let square = put(&mut session, 1, "square", 7.5, 5.0);
    run(&mut session, "shape.group", json!({"ids": [triangle, square]}));
    run(&mut session, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6.0, 1.0], [7.0, 2.0]]}));
    let store = run(&mut session, "page.add", json!({"name": "Store"}))["id"].as_u64().unwrap();
    put(&mut session, store, "rectangle", 2.0, 2.0);
    let back = run(&mut session, "page.add", json!({"name": "BG", "background": true}))["id"].as_u64().unwrap();
    put(&mut session, back, "octagon", 2.0, 2.0);
    run(&mut session, "page.background", json!({"page": 1, "background": back}));
    let path = dir.path("I.diacraft");
    run(&mut session, "file.save_as", json!({"path": s(&path)}));
    path
}

/// The line of `report` holds the path of `--out`, and stays one line for a reader that also splits at U+2028 and U+2029.
#[test]
fn a_report_to_a_path_with_unicode_line_breaks_is_answered_on_one_line() {
    let dir = TempDir::new("report-json-line");
    let drawing = dir.write("R.vsdx", &fixture_r());
    let out = dir.path("a\u{2028}b\u{2029}c.csv");
    let run = cli(&["report", s(&drawing), "--report", "asset-report", "--out", s(&out)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    assert!(!text(&run.stdout).contains(['\u{2028}', '\u{2029}']), "the line holds a raw line break: {:?}", text(&run.stdout));
    let lines = json_lines(&run.stdout);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["path"], s(&out));
    assert!(out.is_file());
}

/// `--report inventory` writes the file and prints its answer, status 0; with `--all-pages`.
#[test]
fn rpt_v21_the_inventory_is_written_from_the_line() {
    let dir = TempDir::new("report-v21");
    let drawing = fixture_i(&dir);
    let out = dir.path("inv.csv");
    let ran = cli(&["report", s(&drawing), "--report", "inventory", "--out", s(&out)], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(file_text(&out), format!("{BOM}Master Name,Quantity\r\nCircle,2\r\nRectangle,3\r\nSquare,1\r\nTriangle,1\r\n,3\r\n"));
    let line = &json_lines(&ran.stdout)[0];
    assert_eq!(
        (line["report"].as_str(), line["pages"].as_u64(), line["matched"].as_u64(), line["rows"].as_u64()),
        (Some("inventory"), Some(1), Some(10), Some(5))
    );
    let all = dir.path("all.csv");
    let ran = cli(&["report", s(&drawing), "--report", "Inventory", "--all-pages", "--out", s(&all)], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        file_text(&all),
        format!(
            "{BOM}Page,Master Name,Quantity\r\nPlan,Circle,2\r\nPlan,Rectangle,3\r\nPlan,Square,1\r\nPlan,Triangle,1\r\nPlan,,3\r\nStore,Rectangle,1\r\n"
        )
    );
    let line = &json_lines(&ran.stdout)[0];
    assert_eq!((line["pages"].as_u64(), line["matched"].as_u64(), line["rows"].as_u64()), (Some(2), Some(11), Some(6)));
}
