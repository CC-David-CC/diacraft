//! `diacraft-cli compare --changes OLDER NEWER`: the changes between two drawings of any type, as the one line `drawing.compare` answers with the newer
//! drawing on view. The files are built by the engine's own commands: a rectangle, an ellipse and a connector (A), and the same edited (B).

use std::path::PathBuf;

use diacraft_engine::Session;
use diacraft_engine::memory::Budget;
use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

fn run(session: &mut Session, id: &str, params: Value) -> Value {
    session.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// The older drawing A and the newer drawing B, saved as `.vsdx` files in `dir`.
fn drawings(dir: &TempDir) -> (PathBuf, PathBuf) {
    let mut session = diacraft_testkit::fixtures::landscape_session_on(Budget::private());
    let rect = run(&mut session, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}))["id"].as_u64().unwrap();
    let ellipse = run(&mut session, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 5.0, "y": 2.0}))["id"].as_u64().unwrap();
    run(&mut session, "shape.set_text", json!({"id": ellipse, "text": "End"}));
    run(&mut session, "connector.add", json!({"from": {"id": rect}, "to": {"id": ellipse}}));
    let a = dir.path("a.vsdx");
    run(&mut session, "file.save_as", json!({"path": s(&a)}));
    run(&mut session, "shape.move", json!({"ids": [rect], "dx": 1.0, "dy": 0.0, "page": 1}));
    run(&mut session, "shape.set_text", json!({"id": ellipse, "text": "Done"}));
    run(&mut session, "shape.drop", json!({"master": "triangle", "page": 1, "x": 5.0, "y": 5.0}));
    run(&mut session, "page.rename", json!({"id": 1, "name": "Flow"}));
    let b = dir.path("b.vsdx");
    run(&mut session, "file.save_as", json!({"path": s(&b)}));
    (a, b)
}

/// One JSON line, equal to the query's answer with B on view and A the other, and status 0.
#[test]
fn changes_prints_the_answer_of_the_query_for_two_files_and_exits_0() {
    let dir = TempDir::new("changes");
    let (a, b) = drawings(&dir);
    let run_cli = cli(&["compare", "--changes", s(&a), s(&b)], None);
    assert!(run_cli.status.success(), "{}", text(&run_cli.stderr));
    let lines = json_lines(&run_cli.stdout);
    assert_eq!(lines.len(), 1, "one line");
    let line = &lines[0];
    assert_eq!(line["same"], false);
    assert_eq!(line["this_is"], "newer");
    assert_eq!(line["this"]["name"], "b.vsdx");
    assert_eq!(line["other"]["name"], "a.vsdx");
    // It is the answer `drawing.compare` gives in a session that holds B.
    let mut session = Session::isolated();
    run(&mut session, "file.open", json!({"path": s(&b), "edit_template": true}));
    let answer = run(&mut session, "drawing.compare", json!({"other": s(&a)}));
    assert_eq!(line, &answer);
    // The line carries the drawings' own words.
    let kinds: Vec<&str> = line["items"].as_array().unwrap().iter().map(|i| i["kind"].as_str().unwrap()).collect();
    assert!(kinds.contains(&"page_renamed") && kinds.contains(&"moved") && kinds.contains(&"text"), "{kinds:?}");
    let renamed = line["items"].as_array().unwrap().iter().find(|i| i["kind"] == "page_renamed").unwrap();
    assert_eq!((renamed["was"].as_str(), renamed["now"].as_str()), (Some("Page-1"), Some("Flow")));
}

/// Two drawings that are the same are said to be, and the status is still 0.
#[test]
fn changes_of_a_drawing_against_itself_says_same() {
    let dir = TempDir::new("changes-same");
    let (a, _b) = drawings(&dir);
    let run_cli = cli(&["compare", "--changes", s(&a), s(&a)], None);
    assert!(run_cli.status.success(), "{}", text(&run_cli.stderr));
    let line = &json_lines(&run_cli.stdout)[0];
    assert_eq!((line["same"].as_bool(), line["total"].as_u64()), (Some(true), Some(0)), "{line}");
}

/// A file that cannot be read is status 1, with words on standard error and no line; one file, or `--content` as well, is a mistake in the line: status 2.
#[test]
fn changes_with_a_missing_file_exits_1_and_with_a_mistake_in_the_line_exits_2() {
    let dir = TempDir::new("changes-bad");
    let (_a, b) = drawings(&dir);
    let missing = dir.path("missing.vsdx");
    let run_cli = cli(&["compare", "--changes", s(&missing), s(&b)], None);
    assert_eq!(run_cli.status.code(), Some(1), "{}", text(&run_cli.stderr));
    assert!(run_cli.stdout.is_empty(), "no line");
    assert!(!text(&run_cli.stderr).trim().is_empty());
    let run_cli = cli(&["compare", "--changes", s(&b), s(&missing)], None);
    assert_eq!(run_cli.status.code(), Some(1), "{}", text(&run_cli.stderr));
    for args in [&["compare", "--changes", s(&b)][..], &["compare", "--changes", "--content", s(&b), s(&b)], &["compare", "--changes"]] {
        let run_cli = cli(args, None);
        assert_eq!(run_cli.status.code(), Some(2), "{args:?}: {}", text(&run_cli.stderr));
    }
}

/// `--results FILE.csv` also writes the items as a UTF-8 file with a byte order mark whose first line is the header and whose records follow the order of the line, `Was` the
/// older file's value and `Now` the newer one's; the line is as it was, with a note that says the file was saved.
#[test]
fn results_writes_the_items_as_csv_and_the_line_says_so() {
    let dir = TempDir::new("changes-results");
    let (a, b) = drawings(&dir);
    let target = dir.path("changes.csv");
    let run_cli = cli(&["compare", "--changes", "--results", s(&target), s(&a), s(&b)], None);
    assert!(run_cli.status.success(), "{}", text(&run_cli.stderr));
    let line = &json_lines(&run_cli.stdout)[0];
    let bytes = std::fs::read(&target).expect("the results file is written");
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF], "a byte order mark first");
    let body = std::str::from_utf8(&bytes[3..]).expect("UTF-8");
    assert!(body.ends_with("\r\n"));
    let records: Vec<&str> = body.split("\r\n").take_while(|r| !r.is_empty()).collect();
    assert_eq!(records[0], "Page,Shape ID,Shape name,Shape text,Kind,Item,Was,Now");
    let items = line["items"].as_array().unwrap();
    assert_eq!(records.len(), items.len() + 1, "one record per item");
    for (record, item) in records[1..].iter().zip(items) {
        assert!(record.contains(item["words"].as_str().unwrap()), "{record} for {item}");
    }
    assert!(records.iter().any(|r| r.ends_with(",End,Done")), "was the older file's value, now the newer one's: {records:?}");
    let told: Vec<&str> = line["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(told.iter().any(|n| n.starts_with("Saved ") && n.contains("changes.csv")), "{told:?}");
}

/// `--results` is for `--changes` and names a `.csv` file: anything else is a mistake in the line (status 2); a name that cannot be written is status 1, with no line and no file.
#[test]
fn results_with_a_mistake_exits_2_and_one_that_cannot_be_written_exits_1() {
    let dir = TempDir::new("changes-results-bad");
    let (a, b) = drawings(&dir);
    let text_file = dir.path("changes.txt");
    for args in [
        &["compare", "--changes", "--results", s(&text_file), s(&a), s(&b)][..],
        &["compare", "--results", s(&dir.path("c.csv")), s(&a), s(&b)],
        &["compare", "--content", "--results", s(&dir.path("c.csv")), s(&a), s(&b)],
    ] {
        let run_cli = cli(args, None);
        assert_eq!(run_cli.status.code(), Some(2), "{args:?}: {}", text(&run_cli.stderr));
    }
    assert!(!text_file.exists());
    let nowhere = dir.path("no-such-folder/changes.csv");
    let run_cli = cli(&["compare", "--changes", "--results", s(&nowhere), s(&a), s(&b)], None);
    assert_eq!(run_cli.status.code(), Some(1), "{}", text(&run_cli.stderr));
    assert!(run_cli.stdout.is_empty(), "no line");
    assert!(!nowhere.exists());
}
