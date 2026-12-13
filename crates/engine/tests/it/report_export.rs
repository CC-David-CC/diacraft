//! `report.export` writes a shape report as a CSV file (and the
//! vectors). The shapes are made by the tests' own hand with the class and data rows the spec's fixture **R** names: a page "Plan" with three
//! assets (a desk, a chair whose text is `=1+2`, a lamp) and a page "Store" with one asset (a box).

use std::sync::Arc;

use diacraft_data::{Format, Source};
use diacraft_doc::{Cell, CellName, Document, Links, Page, Row, Section, Shape, ShapeType, Sheet, Text, TextPart, Value as DocValue};
use diacraft_engine::Session;
use diacraft_engine::file_access::{self, AutomationRoots};
use diacraft_engine::report::{self, Limits, Scope};
use serde_json::{Value, json};

use crate::native_common::Dir;
use crate::{run, snapshot};

const BOM: &str = "\u{feff}";

/// The header of the Asset report, it.
const ASSET_HEADER: &str =
    "Text,Name,Department,Asset number,Serial number,Manufacturer,Product number,Product description,Purchase date,Base elevation";

/// The Property section with the rows of `rows` (name, value).
fn property(rows: &[(&str, &str)]) -> Section {
    let mut section = Section::new("Property", None);
    for (name, value) in rows {
        section.append_row(Arc::new(Row {
            name: Some(Arc::from(*name)),
            cells: std::iter::once((CellName::new("Value"), Cell::constant(DocValue::from_text(value)).with_unit("STR"))).collect(),
            ..Row::default()
        }));
    }
    section
}

/// A sheet of the Asset class with the data rows of `rows`.
fn asset_sheet(rows: &[(&str, &str)]) -> Arc<Sheet> {
    let mut all = vec![("ShapeClass", "Asset")];
    all.extend_from_slice(rows);
    let cells = [("PinX", 1.0), ("PinY", 1.0), ("Width", 0.5), ("Height", 0.5), ("LocPinX", 0.25), ("LocPinY", 0.25)]
        .into_iter()
        .map(|(name, n)| (CellName::new(name), Cell::constant(DocValue::from_number(n).unwrap()).with_unit("IN")))
        .collect();
    Arc::new(Sheet {
        links: Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells,
        sections: vec![Arc::new(property(&all))],
        ..Sheet::default()
    })
}

/// An asset shape with a text, a name and an asset number.
fn asset(id: u32, text: &str, name: &str, number: &str) -> Shape {
    let text = (!text.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Default::default() }));
    Shape { kind: ShapeType::Shape, sheet: asset_sheet(&[("Name", name), ("AssetNumber", number)]), text, ..Shape::new(id) }
}

/// Runs `f` on every page of `doc`, which makes each its own.
fn each_page(doc: &mut Document, mut f: impl FnMut(&mut Page)) {
    for at in 0..doc.pages.len() {
        if let Some(page) = doc.pages.get_mut(at) {
            f(Arc::make_mut(page));
        }
    }
}

/// Fixture R: the page "Plan" with a desk, a chair and a lamp, and the page "Store" with a box.
fn fixture_r_document() -> Document {
    let mut doc: Document = diacraft_engine::snap::blank_drawing();
    let store = doc.add_page(Some("Store")).unwrap();
    each_page(&mut doc, |page| {
        if page.id == store {
            page.push_shape(Arc::new(asset(1, "Box", "", "")));
        } else {
            page.name = Arc::from("Plan");
            page.push_shape(Arc::new(asset(1, "Desk, oak", "Ana's \"big\" desk", "A-1")));
            page.push_shape(Arc::new(asset(2, "=1+2", "", "-5")));
            page.push_shape(Arc::new(asset(3, " Lamp ", "", "")));
        }
    });
    doc
}

fn session_of(doc: Document) -> Session {
    Session::with_test_document(doc).unwrap()
}

fn fixture_r() -> Session {
    session_of(fixture_r_document())
}

fn page_named(s: &Session, name: &str) -> u32 {
    s.document().unwrap().pages.iter().find(|p| &*p.name == name).unwrap().id
}

fn export(s: &mut Session, dir: &Dir, file: &str, more: Value) -> (Value, String) {
    let path = dir.path(file);
    let mut params = json!({"report": "asset-report", "path": path});
    if let (Some(map), Value::Object(more)) = (params.as_object_mut(), more) {
        map.extend(more);
    }
    (run(s, "report.export", params), path)
}

fn text_of(path: &str) -> String {
    String::from_utf8(std::fs::read(path).unwrap()).unwrap()
}

fn fails(s: &mut Session, params: Value, words: &str) {
    let before = snapshot(s);
    let err = s.execute("report.export", &params).unwrap_err().to_string();
    assert!(err.contains(words), "{params}: {err}");
    let after = snapshot(s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps);
}

/// The Asset report of fixture R is the byte order mark, the header and three records, each ended by CR LF; a field with a comma or a quote is
/// quoted, a text that begins with `=` has a quote before it, a plain number is as it is and a text is trimmed.
#[test]
fn rpt_v2_the_asset_report_of_fixture_r_is_the_specified_file() {
    let mut s = fixture_r();
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "a.csv", json!({}));
    let expected = format!("{BOM}{ASSET_HEADER}\r\n\"Desk, oak\",\"Ana's \"\"big\"\" desk\",,A-1,,,,,,\r\n'=1+2,,,-5,,,,,,\r\nLamp,,,,,,,,,\r\n");
    assert_eq!(text_of(&path), expected);
    assert_eq!(&std::fs::read(&path).unwrap()[..3], &[0xEF, 0xBB, 0xBF]);
    assert_eq!(
        (answer["report"].as_str(), answer["name"].as_str(), answer["scope"].as_str()),
        (Some("asset-report"), Some("Asset report"), Some("page"))
    );
    assert_eq!(
        (answer["matched"].as_u64(), answer["rows"].as_u64(), answer["pages"].as_u64(), answer["cut"].as_bool()),
        (Some(3), Some(3), Some(1), Some(false))
    );
    assert_eq!(answer["bytes"].as_u64(), Some(expected.len() as u64));
    assert_eq!(answer["path"], json!(path));
    let notes = answer["notes"].to_string();
    assert_eq!(answer["notes"].as_array().unwrap().len(), 1, "{notes}");
    assert!(notes.contains("1 field that a spreadsheet would run"), "{notes}");
    assert!(answer.get("message").is_none());
}

/// The export is no undo step and changes nothing in the drawing, and a file that was there is replaced whole with no temporary file left.
#[test]
fn an_export_changes_nothing_in_the_drawing_and_replaces_the_file_whole() {
    let mut s = fixture_r();
    let dir = Dir::new();
    std::fs::write(dir.path("a.csv"), b"old").unwrap();
    let before = snapshot(&s);
    let (_, path) = export(&mut s, &dir, "a.csv", json!({}));
    let after = snapshot(&s);
    assert_eq!(after.document, before.document);
    assert_eq!((after.undo_steps, after.redo_steps), (before.undo_steps, before.redo_steps));
    assert!(text_of(&path).starts_with(&format!("{BOM}Text,Name")));
    assert_eq!(dir.files(), ["a.csv"], "no temporary file is left beside it");
}

/// `scope: all` reads every foreground page in order: a Page column first, and four records, the last the Store's.
#[test]
fn rpt_v3_all_pages_have_a_page_column_first() {
    let mut s = fixture_r();
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "a.csv", json!({"scope": "all"}));
    let text = text_of(&path);
    let lines: Vec<&str> = text.trim_start_matches(BOM).split("\r\n").collect();
    assert_eq!(lines.len(), 6, "the header, four records and the empty end after the last CR LF: {lines:?}");
    assert_eq!(lines[0], format!("Page,{ASSET_HEADER}"));
    assert_eq!(lines[1], "Plan,\"Desk, oak\",\"Ana's \"\"big\"\" desk\",,A-1,,,,,,");
    assert_eq!(lines[2], "Plan,'=1+2,,,-5,,,,,,");
    assert_eq!(lines[3], "Plan,Lamp,,,,,,,,,");
    assert_eq!(lines[4], "Store,Box,,,,,,,,,");
    assert_eq!(lines[5], "");
    assert_eq!(
        (answer["scope"].as_str(), answer["pages"].as_u64(), answer["matched"].as_u64(), answer["rows"].as_u64()),
        (Some("all"), Some(2), Some(4), Some(4))
    );
}

/// With `scope: page` the page named is the one read, and it has no Page column; a background page is not read by `all`.
#[test]
fn a_named_page_is_read_alone_and_a_background_page_only_when_named() {
    let mut doc = fixture_r_document();
    let back = doc.add_page(Some("Back")).unwrap();
    each_page(&mut doc, |page| {
        if page.id == back {
            page.background = true;
            page.push_shape(Arc::new(asset(1, "Behind", "", "")));
        }
    });
    let mut s = session_of(doc);
    let dir = Dir::new();
    let store = page_named(&s, "Store");
    let (answer, path) = export(&mut s, &dir, "store.csv", json!({"page": store}));
    assert_eq!(text_of(&path), format!("{BOM}{ASSET_HEADER}\r\nBox,,,,,,,,,\r\n"));
    assert_eq!(answer["pages"], 1);
    let (_, all) = export(&mut s, &dir, "all.csv", json!({"scope": "all"}));
    assert!(!text_of(&all).contains("Behind"), "a background page is not read");
    let (named, back_file) = export(&mut s, &dir, "back.csv", json!({"page": back}));
    assert_eq!(named["matched"], 1, "{named}");
    assert!(text_of(&back_file).contains("Behind"));
}

/// A drawing with no foreground page and `scope: all` matches nothing.
#[test]
fn a_drawing_with_no_foreground_page_matches_nothing_for_all_pages() {
    let mut doc = fixture_r_document();
    each_page(&mut doc, |page| page.background = true);
    let mut s = session_of(doc);
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "a.csv", json!({"scope": "all"}));
    assert_eq!((answer["matched"].as_u64(), answer["rows"].as_u64(), answer["pages"].as_u64()), (Some(0), Some(0), Some(0)));
    assert!(answer["message"].as_str().unwrap().contains("Asset report"));
    assert!(!std::path::Path::new(&path).exists());
}

/// With a semicolon the fields are joined by `;`, a comma needs no quotes and a double quote always does; a tab is a tab.
#[test]
fn rpt_v4_the_separator_is_a_semicolon_or_a_tab() {
    let mut s = fixture_r();
    let dir = Dir::new();
    let (_, path) = export(&mut s, &dir, "semi.csv", json!({"separator": "semicolon"}));
    let text = text_of(&path);
    let lines: Vec<&str> = text.trim_start_matches(BOM).split("\r\n").collect();
    assert_eq!(lines[0], ASSET_HEADER.replace(',', ";"));
    assert_eq!(lines[1], "Desk, oak;\"Ana's \"\"big\"\" desk\";;A-1;;;;;;");
    let (_, path) = export(&mut s, &dir, "tab.csv", json!({"separator": "TAB"}));
    let text = text_of(&path);
    let lines: Vec<&str> = text.trim_start_matches(BOM).split("\r\n").collect();
    assert_eq!(lines[0], ASSET_HEADER.replace(',', "\t"));
    assert_eq!(lines[1], "Desk, oak\t\"Ana's \"\"big\"\" desk\"\t\tA-1\t\t\t\t\t\t");
    let (_, path) = export(&mut s, &dir, "comma.csv", json!({"separator": "comma"}));
    assert!(text_of(&path).starts_with(&format!("{BOM}Text,Name,")));
}

/// A drawing with no asset: `matched` 0, the message, and no file at the path (a file that was there is left as it was).
#[test]
fn rpt_v5_a_run_that_matches_nothing_writes_no_file() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "a.csv", json!({}));
    assert_eq!(
        (answer["matched"].as_u64(), answer["rows"].as_u64(), answer["bytes"].as_u64(), answer["cut"].as_bool()),
        (Some(0), Some(0), Some(0), Some(false))
    );
    assert!(answer["message"].as_str().unwrap().contains("Asset report"), "{answer}");
    assert!(!std::path::Path::new(&path).exists());
    assert!(dir.files().is_empty());
    std::fs::write(&path, b"keep").unwrap();
    export(&mut s, &dir, "a.csv", json!({}));
    assert_eq!(text_of(&path), "keep", "a file that was there is left as it was");
}

/// A name of 40,000 characters is a field of 32,767 characters ending in an ellipsis and a note; one of 200 characters is written whole. A line
/// break in a text is a blank.
#[test]
fn rpt_v6_a_long_field_is_cut_at_the_cell_limit_and_a_short_one_is_whole() {
    let mut doc: Document = diacraft_engine::snap::blank_drawing();
    let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
    page.push_shape(Arc::new(asset(1, "long", &"n".repeat(40_000), "")));
    page.push_shape(Arc::new(asset(2, "short", &"m".repeat(200), "")));
    page.push_shape(Arc::new(asset(3, "two\nlines\r\nhere", "", "")));
    let mut s = session_of(doc);
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "a.csv", json!({}));
    let table = Source::open(Format::Csv, &std::fs::read(&path).unwrap()).unwrap().table(0, true).unwrap();
    let long = table.rows[0][1].display().into_owned();
    assert_eq!(long.chars().count(), 32_767);
    assert!(long.ends_with('\u{2026}') && long.starts_with("nnn"));
    assert_eq!(table.rows[1][1].display(), "m".repeat(200), "a field of 200 characters is whole");
    assert_eq!(table.rows[2][0].display(), "two lines  here", "a line break is a blank");
    let notes = answer["notes"].to_string();
    assert!(notes.contains("32767") && notes.contains("cut"), "{notes}");
}

/// 120,000 assets over ten pages with `scope: all` write 100,000 records, `cut` is true and a note names the record cap.
#[test]
fn rpt_v7_the_record_cap_stops_the_scan_and_the_note_names_it() {
    let mut doc: Document = diacraft_engine::snap::blank_drawing();
    for _ in 0..9 {
        doc.add_page(None).unwrap();
    }
    // One shared sheet: the shapes are the same asset 120,000 times.
    let sheet = asset_sheet(&[("Name", "N"), ("AssetNumber", "1")]);
    each_page(&mut doc, |page| {
        for id in 1..=12_000_u32 {
            page.push_shape(Arc::new(Shape { kind: ShapeType::Shape, sheet: sheet.clone(), ..Shape::new(id) }));
        }
    });
    let mut s = session_of(doc);
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "a.csv", json!({"scope": "all"}));
    assert_eq!((answer["rows"].as_u64(), answer["cut"].as_bool(), answer["pages"].as_u64()), (Some(100_000), Some(true), Some(9)));
    let notes = answer["notes"].to_string();
    assert!(notes.contains("100000") && notes.contains("records"), "{notes}");
    let bytes = std::fs::read(&path).unwrap();
    let ends = bytes.windows(2).filter(|w| w == b"\r\n").count();
    assert_eq!(ends, 100_001, "the header and 100,000 records");
    assert!(!String::from_utf8(bytes).unwrap().contains("100000"), "a note is never written into the file");
}

/// The shape caps (a page, and all pages), the record cap and the byte cap, held small: each stops the scan, keeps the records before it and says which.
#[test]
fn each_cap_stops_the_scan_keeps_the_records_before_it_and_says_which() {
    let s = fixture_r();
    let doc = s.document().unwrap();
    let asset_report = report::find("asset-report").unwrap();
    let go = |limits: Limits, scope: Scope| report::export(doc, scope, asset_report, diacraft_data::Separator::Comma, limits).unwrap();
    let all = Limits::STANDARD;
    // The page cap: two shapes of the page are read.
    let page_cap = go(Limits { page_shapes: 2, ..all }, Scope::AllPages);
    assert_eq!((page_cap.rows, page_cap.read, page_cap.cut, page_cap.pages), (2, 2, true, 1));
    assert!(page_cap.notes.iter().any(|n| n.contains("more than 2 shapes")), "{:?}", page_cap.notes);
    // The total cap: the first page's three, then the cap before the Store's.
    let total_cap = go(Limits { shapes: 3, ..all }, Scope::AllPages);
    assert_eq!((total_cap.rows, total_cap.read, total_cap.cut, total_cap.pages), (3, 3, true, 2));
    assert!(total_cap.notes.iter().any(|n| n.contains("more than 3 shapes")), "{:?}", total_cap.notes);
    // The record cap: two records are kept, the third match is counted and stops the scan.
    let record_cap = go(Limits { records: 2, ..all }, Scope::AllPages);
    assert_eq!((record_cap.rows, record_cap.matched, record_cap.cut), (2, 3, true));
    assert!(record_cap.notes.iter().any(|n| n.contains("first 2 records")), "{:?}", record_cap.notes);
    // The byte cap: the header and the first record fit, the second does not.
    let header = 3 + ASSET_HEADER.len() + 2;
    let byte_cap = go(Limits { bytes: header + 55, ..all }, Scope::Page(s.document().unwrap().pages.iter().next().unwrap().id));
    assert_eq!((byte_cap.rows, byte_cap.cut), (1, true));
    assert!(byte_cap.notes.iter().any(|n| n.contains("limit")), "{:?}", byte_cap.notes);
    assert!(!String::from_utf8(byte_cap.bytes.clone()).unwrap().contains("Lamp"));
    // Nothing cut: the standard caps.
    let whole = go(all, Scope::AllPages);
    assert_eq!((whole.rows, whole.cut), (4, false));
    // A page that is not there is refused.
    assert!(report::export(doc, Scope::Page(99), asset_report, diacraft_data::Separator::Comma, all).is_err());
}

/// The file of read by the data crate's reader gives the header and the rows of `report.run`, but `'=1+2` for `=1+2`.
#[test]
fn rpt_v8_the_file_reads_back_as_the_rows_of_a_run() {
    let mut s = fixture_r();
    let dir = Dir::new();
    let (_, path) = export(&mut s, &dir, "a.csv", json!({}));
    let table = Source::open(Format::Csv, &std::fs::read(&path).unwrap()).unwrap().table(0, true).unwrap();
    let ran = run(&mut s, "report.run", json!({"report": "asset-report"}));
    let labels: Vec<&str> = ran["columns"].as_array().unwrap().iter().map(|c| c["label"].as_str().unwrap()).collect();
    assert_eq!(table.headers, labels);
    let rows = ran["rows"].as_array().unwrap();
    assert_eq!(table.rows.len(), rows.len());
    for (read, ran) in table.rows.iter().zip(rows) {
        for (cell, want) in read.iter().zip(ran.as_array().unwrap()) {
            let want = want.as_str().unwrap();
            let want = if want == "=1+2" { "'=1+2" } else { want };
            assert_eq!(cell.display(), want);
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- and the params

/// A path that ends in another type is refused in words before anything is read, and no file is made; the extension is judged in any case.
#[test]
fn a_path_that_is_not_csv_is_refused_in_words_before_anything_is_read() {
    let mut s = fixture_r();
    let dir = Dir::new();
    for bad in ["a.txt", "a", "a.csv.txt", "a.xlsx", ".csv"] {
        fails(&mut s, json!({"report": "asset-report", "path": dir.path(bad)}), ".csv");
        assert!(dir.files().is_empty(), "{bad}");
    }
    // A report that is not there is refused too, and a bad type is told before the report is looked up for nothing else.
    for ext in ["A.CSV", "a.Csv"] {
        let (answer, path) = export(&mut s, &dir, ext, json!({}));
        assert_eq!(answer["rows"], 3, "{ext}");
        assert!(std::path::Path::new(&path).exists());
    }
}

#[test]
fn bad_params_are_refused_in_words_and_change_nothing() {
    let mut s = fixture_r();
    let dir = Dir::new();
    let path = dir.path("a.csv");
    for (params, words) in [
        (json!({"path": path}), "missing `report`"),
        (json!({"report": 3, "path": path}), "`report` must be text"),
        (json!({"report": "no-such", "path": path}), "there is no report"),
        (json!({"report": "asset-report"}), "missing `path`"),
        (json!({"report": "asset-report", "path": 7}), "`path` must be text"),
        (json!({"report": "asset-report", "path": path, "scope": "some"}), "`scope` must be page or all"),
        (json!({"report": "asset-report", "path": path, "scope": 1}), "`scope` must be text"),
        (json!({"report": "asset-report", "path": path, "scope": "all", "page": 1}), "`page` goes with `scope` page"),
        (json!({"report": "asset-report", "path": path, "page": 99}), "there is no page 99"),
        (json!({"report": "asset-report", "path": path, "page": "x"}), "`page`"),
        (json!({"report": "asset-report", "path": path, "separator": "pipe"}), "`separator` must be comma, semicolon or tab"),
        (json!({"report": "asset-report", "path": path, "separator": 1}), "`separator` must be text"),
    ] {
        fails(&mut s, params, words);
    }
    assert!(dir.files().is_empty());
}

/// The drawing's own file is never written, a link is never followed to another file, and a missing folder is told in words.
#[cfg(unix)]
#[test]
fn a_link_and_the_drawings_own_file_are_refused() {
    let mut s = fixture_r();
    let dir = Dir::new();
    let own = dir.path("plan.diacraft");
    run(&mut s, "file.save_as", json!({"path": own}));
    let before = std::fs::read(&own).unwrap();
    // A link named like a CSV that leads to the drawing: the file it would write is the drawing's own, whose type is no CSV.
    let link = dir.path("link.csv");
    std::os::unix::fs::symlink(&own, &link).unwrap();
    fails(&mut s, json!({"report": "asset-report", "path": link}), ".csv");
    assert_eq!(std::fs::read(&own).unwrap(), before, "the drawing is untouched");
    // A link to another file is never written through.
    let other = dir.write("other.csv", b"mine");
    let other_link = dir.path("other-link.csv");
    std::os::unix::fs::symlink(&other, &other_link).unwrap();
    fails(&mut s, json!({"report": "asset-report", "path": other_link}), "link");
    assert_eq!(dir.read("other.csv"), b"mine");
    // A folder that is not there.
    fails(&mut s, json!({"report": "asset-report", "path": dir.path("no/such/a.csv")}), "could not be saved");
}

/// The automation roots (`--automation-write-root`): a report is written only inside a folder granted for writing, and a path outside is refused in words.
#[test]
fn a_report_is_written_only_inside_a_write_root() {
    let granted = Dir::new();
    let away = Dir::new();
    let roots = AutomationRoots::new(&[], &[std::path::Path::new(&granted.path(""))]).unwrap();
    let mut s = fixture_r();
    let outside = away.path("a.csv");
    let err = file_access::confine(roots.as_ref(), || s.execute("report.export", &json!({"report": "asset-report", "path": outside})))
        .unwrap_err()
        .to_string();
    assert!(err.contains("automation path rejected"), "{err}");
    assert!(away.files().is_empty());
    let inside = granted.path("a.csv");
    let ok = file_access::confine(roots.as_ref(), || s.execute("report.export", &json!({"report": "asset-report", "path": inside}))).unwrap();
    assert_eq!(ok["rows"], 3);
    assert!(std::path::Path::new(&inside).exists());
}
