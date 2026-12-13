//! `file.print_preview` and `file.print`: what a print of the drawing puts on paper, and the PDF of it. They change nothing in the drawing,
//! `file.print` is judged by the rules of an export's path before anything is written, and the plan is read from the cells of an opened file.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_engine::print::{Pages, plan};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{DIR, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::{blank_session, check_session, run, snapshot};

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-print-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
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
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn cells(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(n, v)| format!(r#"<Cell N="{n}" V="{v}"/>"#)).collect()
}

/// A drawing read from a file whose pages carry these cells: a page is `(name, cells)`.
fn drawing(dir: &Dir, name: &str, pages: &[(&str, &[(&str, &str)])]) -> Session {
    let mut builder = VsdxBuilder::new();
    for (i, (page_name, extra)) in pages.iter().enumerate() {
        let mut all = vec![("PageScale", "1"), ("DrawingScale", "1")];
        all.extend_from_slice(extra);
        builder = builder.page(PageSpec::new(i as u32 + 1, page_name).sheet(&cells(&all)));
    }
    std::fs::write(dir.path(name), builder.build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path(name)}));
    s
}

/// What a print must leave as it was: the document, its history, its revision, and whether it is unsaved. (A command that ran is in the journal.)
fn untouched(s: &Session) -> (Option<diacraft_doc::Document>, usize, usize, u64, bool, Option<PathBuf>) {
    let snap = snapshot(s);
    (snap.document, snap.undo_steps, snap.redo_steps, snap.revision, s.is_dirty(), s.path().map(PathBuf::from))
}

fn fails(s: &mut Session, id: &str, params: Value) -> EngineError {
    s.execute(id, &params).unwrap_err()
}

#[test]
fn the_plan_is_read_from_the_cells_of_an_opened_file() {
    let dir = Dir::new();
    // A 17 by 11 inch page on A4 sideways with a half inch left margin; a second page, small, on Legal.
    let mut s = drawing(
        &dir,
        "d.vsdx",
        &[
            ("Wide", &[("PageWidth", "17"), ("PageHeight", "11"), ("PaperKind", "9"), ("PrintPageOrientation", "2"), ("PageLeftMargin", "0.5")]),
            ("Small", &[("PageWidth", "4"), ("PageHeight", "3"), ("PaperKind", "5")]),
        ],
    );
    let before = untouched(&s);
    let answer = run(&mut s, "file.print_preview", json!({}));
    assert_eq!(untouched(&s), before, "a preview changes nothing, and a query is not journaled");
    let wide = &answer["pages"][0];
    assert_eq!(wide["page"], json!({"id": 1, "name": "Wide"}));
    assert_eq!(wide["paper"]["name"], "A4");
    assert_eq!(wide["orientation"], "landscape");
    // A4 sideways is 11.693 by 8.268 inches; a half inch on the left and a quarter on the other sides leave 10.943 by 7.768.
    let printable = &wide["printable"];
    assert!((printable["width"].as_f64().unwrap() - (297.0 / 25.4 - 0.75)).abs() < 1e-9, "{printable}");
    assert!((printable["height"].as_f64().unwrap() - (210.0 / 25.4 - 0.5)).abs() < 1e-9, "{printable}");
    assert_eq!((wide["across"].as_u64(), wide["down"].as_u64()), (Some(2), Some(2)), "17 / 10.943 across, 11 / 7.768 down");
    assert_eq!(wide["sheets"].as_array().unwrap().len(), 4);
    assert_eq!(wide["sheets"][1], json!({"number": 1, "column": 1, "row": 0}));
    let small = &answer["pages"][1];
    // The small page says nothing of the way its sheet is held, so it is held the way the page is: wider than tall, sideways.
    assert_eq!((small["paper"]["name"].as_str(), small["orientation"].as_str()), (Some("Legal"), Some("landscape")));
    assert_eq!(small["sheet"], json!({"width": 14.0, "height": 8.5}));
    assert_eq!(small["sheets"][0]["number"], 4, "the sheets are numbered through the print");
    assert_eq!(answer["sheet_count"], 5);
    // Two kinds of paper make two jobs.
    let jobs = answer["jobs"].as_array().unwrap();
    assert_eq!(jobs.len(), 2);
    assert_eq!((jobs[0]["first"].as_u64(), jobs[0]["sheets"].as_u64()), (Some(0), Some(4)));
    assert_eq!((jobs[1]["first"].as_u64(), jobs[1]["sheets"].as_u64()), (Some(4), Some(1)));
    // One page asked for.
    let one = run(&mut s, "file.print_preview", json!({"page": 2}));
    assert_eq!(one["sheet_count"], 1);
    assert_eq!(one["pages"][0]["page"]["name"], "Small");
}

#[test]
fn a_blank_drawing_prints_on_one_sheet() {
    let mut s = blank_session();
    let answer = run(&mut s, "file.print_preview", json!({}));
    assert_eq!(answer["sheet_count"], 1, "{answer}");
    assert_eq!(answer["pages"].as_array().unwrap().len(), 1);
    // The new page is Letter sideways with no margins: the page is the sheet.
    let page = &answer["pages"][0];
    assert_eq!((page["paper"]["name"].as_str(), page["orientation"].as_str()), (Some("Letter"), Some("landscape")));
    assert_eq!(page["printable"], json!({"left": 0.0, "top": 0.0, "width": 11.0, "height": 8.5}));
}

#[test]
fn a_print_that_cannot_be_planned_is_an_error_in_words_and_changes_nothing() {
    let dir = Dir::new();
    let mut s = drawing(&dir, "d.vsdx", &[("Big", &[("PageWidth", "100000"), ("PageHeight", "100000")])]);
    let before = untouched(&s);
    let error = fails(&mut s, "file.print_preview", json!({}));
    assert!(matches!(error, EngineError::Failed { .. }) && error.to_string().contains("sheets of paper"), "{error}");
    let error = fails(&mut s, "file.print_preview", json!({"page": 9}));
    assert!(matches!(error, EngineError::Failed { .. }) && error.to_string().contains("no page 9"), "{error}");
    let error = fails(&mut s, "file.print_preview", json!({"page": "one"}));
    assert!(matches!(error, EngineError::BadParams { .. }), "{error:?}");
    assert_eq!(untouched(&s), before);
    assert!(matches!(Session::isolated().execute("file.print_preview", &json!({})), Err(EngineError::Disabled { .. })));
}

#[test]
fn print_writes_a_pdf_with_a_page_for_each_sheet_and_the_drawing_is_not_touched() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2}));
    run(&mut s, "page.add", json!({"name": "Second"}));
    let before = untouched(&s);
    let answer = run(&mut s, "file.print", json!({"path": dir.path("p.pdf")}));
    let file = std::fs::read(dir.path("p.pdf")).unwrap();
    assert!(file.starts_with(b"%PDF-"));
    assert_eq!(answer["bytes"].as_u64(), Some(file.len() as u64));
    assert_eq!(answer["sheet_count"], 2, "two pages, a sheet each");
    assert!(answer["skipped"].is_array());
    assert_eq!(untouched(&s), before, "a print changes nothing in the drawing");
    assert_eq!(dir.files(), ["p.pdf"], "no temporary file is left");
    assert_eq!(s.journal().last().map(|(id, _)| id.as_str()), Some("file.print"));
    // One page of the two, text as outlines, and the extension in any case.
    let one = run(&mut s, "file.print", json!({"path": dir.path("one.PDF"), "page": 2, "text": "outlines"}));
    assert_eq!(one["sheet_count"], 1);
    assert!(std::fs::read(dir.path("one.PDF")).unwrap().starts_with(b"%PDF-"));
    check_session(&s).unwrap();
}

/// Another reader, where the machine has one, counts the pages of the file the way the plan says.
#[test]
fn another_reader_finds_a_page_for_each_sheet() {
    use std::process::Command;
    if Command::new("pdfinfo").arg("-v").output().is_err() {
        eprintln!("SKIPPED: pdfinfo (poppler) is not on this machine");
        return;
    }
    let dir = Dir::new();
    let mut s = drawing(
        &dir,
        "d.vsdx",
        &[
            ("Wide", &[("PageWidth", "17"), ("PageHeight", "11"), ("PrintPageOrientation", "1")]),
            ("Small", &[("PageWidth", "4"), ("PageHeight", "3")]),
        ],
    );
    let answer = run(&mut s, "file.print", json!({"path": dir.path("p.pdf")}));
    assert_eq!(answer["sheet_count"], 7, "3 across and 2 down, then 1");
    let out = Command::new("pdfinfo").arg(dir.path("p.pdf")).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.contains("Pages: 7"), "{text}");
}

#[test]
fn what_cannot_be_asked_is_refused_before_anything_is_written() {
    let dir = Dir::new();
    let mut s = blank_session();
    let before = untouched(&s);
    let p = |name: &str| dir.path(name);
    for params in [
        json!({}),
        json!({"path": 5}),
        json!({"path": p("x")}),
        json!({"path": p("x.png")}),
        json!({"path": p("x.vsdx")}),
        json!({"path": p("x.pdf"), "text": "paths"}),
        json!({"path": p("x.pdf"), "text": 1}),
        json!({"path": p("x.pdf"), "page": -1}),
        json!({"path": p("x.pdf"), "copies": 2}),
        json!({"path": p("x.pdf"), "color": "sepia"}),
        json!({"path": p("x.pdf"), "color": true}),
    ] {
        let error = fails(&mut s, "file.print", params.clone());
        assert!(matches!(error, EngineError::BadParams { .. }), "{params}: {error:?}");
        assert!(!error.to_string().chars().any(char::is_control), "{error}");
        assert_eq!(untouched(&s), before, "{params}");
    }
    assert!(dir.files().is_empty(), "nothing was written: {:?}", dir.files());
    let error = fails(&mut s, "file.print", json!({"path": p("x.pdf"), "page": 99}));
    assert!(matches!(error, EngineError::Failed { .. }), "{error:?}");
    assert!(dir.files().is_empty());
    assert!(matches!(Session::isolated().execute("file.print", &json!({"path": p("x.pdf")})), Err(EngineError::Disabled { .. })));
}

#[test]
fn a_print_in_a_batch_is_refused_because_a_file_cannot_be_taken_back() {
    let dir = Dir::new();
    let mut s = blank_session();
    let before = untouched(&s);
    let params = json!({"commands": [{"command": "page.add"}, {"command": "file.print", "params": {"path": dir.path("x.pdf")}}]});
    let error = s.execute("command.batch", &params).unwrap_err();
    assert!(error.to_string().contains("batch") || error.to_string().contains("file.print"), "{error}");
    assert_eq!(untouched(&s), before);
    assert!(dir.files().is_empty());
}

#[test]
fn the_open_drawing_is_never_written_whatever_the_path_is_spelled_like() {
    let dir = Dir::new();
    // The drawing's own file is named like a PDF: only the judgement of what the path is can keep it safe.
    let mut s = drawing(&dir, "d.pdf", &[("First", &[("PageWidth", "4"), ("PageHeight", "3")])]);
    let bytes = std::fs::read(dir.path("d.pdf")).unwrap();
    std::fs::create_dir(dir.path("sub")).unwrap();
    let before = untouched(&s);
    for path in [dir.path("d.pdf"), dir.path("sub/../d.pdf"), dir.path("./d.pdf")] {
        let error = fails(&mut s, "file.print", json!({"path": path}));
        assert!(matches!(error, EngineError::Failed { .. }) && error.to_string().contains("drawing's own file"), "{path}: {error}");
        assert_eq!(std::fs::read(dir.path("d.pdf")).unwrap(), bytes, "{path}: the drawing is as it was");
        assert_eq!(untouched(&s), before);
    }
    run(&mut s, "file.print", json!({"path": dir.path("e.pdf")}));
    assert_eq!(std::fs::read(dir.path("d.pdf")).unwrap(), bytes);
}

#[cfg(unix)]
#[test]
fn a_link_is_refused_unless_it_leads_to_the_open_drawing_and_then_the_drawing_itself_is_refused() {
    use std::os::unix::fs::symlink;
    let dir = Dir::new();
    let mut s = drawing(&dir, "d.pdf", &[("First", &[("PageWidth", "4"), ("PageHeight", "3")])]);
    let bytes = std::fs::read(dir.path("d.pdf")).unwrap();
    std::fs::write(dir.path("other.txt"), b"another file").unwrap();
    symlink(dir.path("other.txt"), dir.path("l.pdf")).unwrap();
    let error = fails(&mut s, "file.print", json!({"path": dir.path("l.pdf")}));
    assert!(matches!(error, EngineError::Failed { .. }) && error.to_string().contains("link"), "{error}");
    assert_eq!(std::fs::read(dir.path("other.txt")).unwrap(), b"another file");
    symlink(dir.path("d.pdf"), dir.path("own.pdf")).unwrap();
    let error = fails(&mut s, "file.print", json!({"path": dir.path("own.pdf")}));
    assert!(matches!(error, EngineError::Failed { .. }) && error.to_string().contains("drawing's own file"), "{error}");
    assert_eq!(std::fs::read(dir.path("d.pdf")).unwrap(), bytes);
}

#[test]
fn the_plan_the_window_asks_for_is_the_one_the_command_answers() {
    // The window plans through `print::plan` and the command describes the same plan.
    let dir = Dir::new();
    let mut s = drawing(&dir, "d.vsdx", &[("Wide", &[("PageWidth", "17"), ("PageHeight", "11"), ("PrintPageOrientation", "1")])]);
    let direct = plan(s.document().unwrap(), Pages::All).unwrap();
    let answer = run(&mut s, "file.print_preview", json!({}));
    assert_eq!(answer, diacraft_engine::print::describe(&direct));
    assert_eq!(direct.sheet_count(), 6);
    assert_eq!(plan(s.document().unwrap(), Pages::One(1)).unwrap(), direct);
    assert!(plan(s.document().unwrap(), Pages::One(7)).is_err());
}

/// `color: grayscale` writes the print in black and white. Another reader, where the machine has one, draws the file with no colour in it,
/// and the same drawing printed in colour has its colours.
#[test]
fn a_print_in_grayscale_has_no_colour_in_it() {
    use std::process::Command;
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 4}));
    run(&mut s, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 7, "y": 4}));
    run(&mut s, "shape.format", json!({"ids": [1], "fill": "#E02020", "line": "#1030C0", "weight": 4}));
    run(&mut s, "shape.format", json!({"ids": [2], "fill": "#20B040", "line": "#E0A000", "weight": 3}));
    run(&mut s, "shape.set_text", json!({"id": 2, "page": 1, "text": "Green"}));
    run(&mut s, "text.format", json!({"ids": [2], "color": "#FFFF00", "size": 24}));
    let before = untouched(&s);
    let grey = run(&mut s, "file.print", json!({"path": dir.path("grey.pdf"), "color": "grayscale"}));
    let colour = run(&mut s, "file.print", json!({"path": dir.path("colour.pdf"), "color": "color"}));
    assert_eq!((grey["sheet_count"].as_u64(), colour["sheet_count"].as_u64()), (Some(1), Some(1)));
    assert_eq!(untouched(&s), before, "a print changes nothing in the drawing");
    if Command::new("pdftoppm").arg("-v").output().is_err() {
        eprintln!("SKIPPED: pdftoppm (poppler) is not on this machine");
        return;
    }
    let coloured = |name: &str| -> (usize, usize) {
        let ppm = dir.path(&format!("{name}.ppm"));
        let out =
            Command::new("pdftoppm").args(["-r", "24", "-singlefile"]).arg(dir.path(&format!("{name}.pdf"))).arg(dir.path(name)).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let bytes = std::fs::read(&ppm).unwrap();
        // A binary PPM: "P6", the width, the height and the most a sample may be, each followed by one blank, then the samples.
        let mut fields = 0;
        let mut start = 0;
        let mut in_field = false;
        for (i, b) in bytes.iter().enumerate() {
            if b.is_ascii_whitespace() {
                if in_field {
                    fields += 1;
                    in_field = false;
                    if fields == 4 {
                        start = i + 1;
                        break;
                    }
                }
            } else {
                in_field = true;
            }
        }
        let pixels = bytes[start..].as_chunks::<3>().0;
        let spread = |&[r, g, b]: &[u8; 3]| r.max(g).max(b) - r.min(g).min(b);
        (pixels.iter().filter(|p| spread(p) > 2).count(), pixels.iter().filter(|p| **p != [255, 255, 255]).count())
    };
    let (colour_pixels, _) = coloured("colour");
    let (grey_pixels, grey_ink) = coloured("grey");
    assert!(colour_pixels > 100, "the colour print has colour: {colour_pixels}");
    assert_eq!(grey_pixels, 0, "the print in grayscale has none");
    assert!(grey_ink > 100, "and the shapes are on it, in greys: {grey_ink}");
}

// ---- the print scopes ---------------------------------------------------------------

/// Three pages, each one sheet, with three boxes on the first: their IDs, and the pages' IDs in order.
fn three_pages_and_three_boxes() -> (Session, [u32; 3], [u64; 3]) {
    let mut s = blank_session();
    let mut boxes = [0u32; 3];
    for (i, x) in [2.0, 5.5, 9.0].into_iter().enumerate() {
        let answer = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 4}));
        boxes[i] = answer["id"].as_u64().or_else(|| answer["ids"][0].as_u64()).unwrap_or_else(|| panic!("no id in {answer}")) as u32;
    }
    run(&mut s, "page.add", json!({"name": "Second"}));
    run(&mut s, "page.add", json!({"name": "Third"}));
    let all = run(&mut s, "file.print_preview", json!({}));
    let ids: Vec<u64> = all["pages"].as_array().unwrap().iter().map(|p| p["page"]["id"].as_u64().unwrap()).collect();
    assert_eq!(ids.len(), 3, "{all}");
    (s, boxes, [ids[0], ids[1], ids[2]])
}

fn page_ids(answer: &Value) -> Vec<u64> {
    answer["pages"].as_array().unwrap_or_else(|| panic!("no pages in {answer}")).iter().map(|p| p["page"]["id"].as_u64().unwrap()).collect()
}

#[test]
fn each_scope_plans_its_own_pages_or_shapes() {
    let (mut s, [a, b, _], [first, second, third]) = three_pages_and_three_boxes();
    let before = untouched(&s);
    // Print All Pages, and with no scope the same.
    assert_eq!(page_ids(&run(&mut s, "file.print_preview", json!({"scope": "all"}))), [first, second, third]);
    // Print Current Page: the page named.
    assert_eq!(page_ids(&run(&mut s, "file.print_preview", json!({"scope": "current", "page": second}))), [second]);
    // Custom Print 2 to 3: the second and third pages that print.
    let custom = run(&mut s, "file.print_preview", json!({"scope": "custom", "from": 2, "to": 3}));
    assert_eq!((page_ids(&custom), custom["sheet_count"].as_u64()), (vec![second, third], Some(2)));
    // Current View: the part of the page in view, and the plan says which part.
    let view = run(&mut s, "file.print_preview", json!({"scope": "view", "page": first, "view": {"left": 1, "bottom": 2, "right": 6, "top": 6}}));
    assert_eq!((page_ids(&view), view["sheet_count"].as_u64()), (vec![first], Some(1)));
    assert_eq!(view["pages"][0]["area"], json!({"left": 1.0, "bottom": 2.0, "right": 6.0, "top": 6.0}));
    // Print Selection: the shapes selected, on their page, and the plan names them.
    let selection = run(&mut s, "file.print_preview", json!({"scope": "selection", "page": first, "shapes": [b, a]}));
    assert_eq!((page_ids(&selection), selection["sheet_count"].as_u64()), (vec![first], Some(1)));
    assert_eq!(selection["pages"][0]["shapes"], json!([a, b]));
    // The window's own call is the same plan.
    let doc = s.document().unwrap();
    assert_eq!(plan(doc, Pages::Custom { from: 2, to: 3 }).unwrap().pages.iter().map(|p| u64::from(p.page)).collect::<Vec<_>>(), [second, third]);
    let shapes = plan(doc, Pages::Selection { page: first as u32, shapes: vec![a, b] }).unwrap();
    assert!(shapes.sheets().all(|(_, sheet)| sheet.shapes.as_deref() == Some(&[a, b][..])), "every sheet draws the two shapes only");
    let area = kurbo::Rect::new(1.0, 2.0, 6.0, 6.0);
    let viewed = plan(doc, Pages::View { page: first as u32, area }).unwrap();
    assert!(viewed.sheets().all(|(_, sheet)| sheet.area == Some(area)), "every sheet keeps the part in view");
    assert_eq!(untouched(&s), before, "a preview changes nothing");
}

#[test]
fn custom_print_2_to_3_prints_pages_2_and_3_and_an_end_past_the_drawing_is_refused_in_words() {
    let dir = Dir::new();
    let (mut s, _, [_, second, third]) = three_pages_and_three_boxes();
    let printed = run(&mut s, "file.print", json!({"path": dir.path("two.pdf"), "scope": "custom", "from": 2, "to": 3}));
    assert_eq!((page_ids(&printed), printed["sheet_count"].as_u64()), (vec![second, third], Some(2)));
    let file = std::fs::read(dir.path("two.pdf")).unwrap();
    assert_eq!(file.windows(11).filter(|w| *w == b"/Type/Page/").count(), 2, "a PDF page for each of the two");
    let before = untouched(&s);
    for (params, words) in [
        (json!({"scope": "custom", "from": 2, "to": 4}), "3 pages"),
        (json!({"scope": "custom", "from": 0, "to": 2}), "from 1"),
        (json!({"scope": "custom", "from": 3, "to": 2}), "after"),
        (json!({"scope": "custom", "from": 4, "to": 4}), "3 pages"),
    ] {
        let mut with_path = params.clone();
        with_path["path"] = json!(dir.path("no.pdf"));
        for (id, p) in [("file.print_preview", params.clone()), ("file.print", with_path)] {
            let error = fails(&mut s, id, p.clone());
            let text = error.to_string();
            assert!(text.contains(words) && !text.chars().any(char::is_control), "{id} {p}: {text}");
        }
    }
    assert_eq!(untouched(&s), before);
    assert_eq!(dir.files(), ["two.pdf"], "nothing else was written");
}

#[test]
fn print_selection_with_nothing_selected_is_refused_in_words() {
    let dir = Dir::new();
    let (mut s, [a, ..], [first, ..]) = three_pages_and_three_boxes();
    let before = untouched(&s);
    let nothing = fails(&mut s, "file.print", json!({"path": dir.path("x.pdf"), "scope": "selection", "page": first, "shapes": []}));
    assert!(nothing.to_string().contains("nothing is selected"), "{nothing}");
    let missing = fails(&mut s, "file.print_preview", json!({"scope": "selection", "page": first, "shapes": [a, 999]}));
    assert!(missing.to_string().contains("999"), "{missing}");
    assert!(dir.files().is_empty());
    assert_eq!(untouched(&s), before);
}

#[test]
fn a_scope_takes_its_own_params_and_no_other() {
    let (mut s, [a, ..], [first, ..]) = three_pages_and_three_boxes();
    let before = untouched(&s);
    for params in [
        json!({"scope": "everything"}),
        json!({"scope": 3}),
        json!({"scope": "all", "page": first}),
        json!({"scope": "all", "from": 1, "to": 2}),
        json!({"scope": "current"}),
        json!({"scope": "custom", "from": 1}),
        json!({"scope": "custom", "to": 2}),
        json!({"scope": "custom", "from": 1, "to": 2, "page": first}),
        json!({"scope": "view", "page": first}),
        json!({"scope": "view", "page": first, "view": {"left": 0, "bottom": 0, "right": 1}}),
        json!({"scope": "view", "page": first, "view": {"left": "a", "bottom": 0, "right": 1, "top": 1}}),
        json!({"scope": "view", "page": first, "view": [0, 0, 1, 1]}),
        json!({"scope": "selection", "page": first}),
        json!({"scope": "selection", "page": first, "shapes": "all"}),
        json!({"scope": "selection", "page": first, "shapes": [a], "view": {"left": 0, "bottom": 0, "right": 1, "top": 1}}),
        json!({"from": 1, "to": 2}),
        json!({"shapes": [a]}),
    ] {
        let error = fails(&mut s, "file.print_preview", params.clone());
        assert!(matches!(error, EngineError::BadParams { .. }), "{params}: {error:?}");
        assert!(!error.to_string().chars().any(char::is_control), "{error}");
    }
    // A view that shows none of the page is refused in words.
    let off =
        fails(&mut s, "file.print_preview", json!({"scope": "view", "page": first, "view": {"left": 50, "bottom": 50, "right": 60, "top": 60}}));
    assert!(off.to_string().contains("view"), "{off}");
    assert_eq!(untouched(&s), before);
}

/// The sheets of a selection print are those the selection draws on, not only those its alignment box reaches: a shape whose outline runs past its box takes the
/// sheet the outline reaches.
#[test]
fn a_selection_print_keeps_the_sheets_the_selections_outline_reaches_past_its_box() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 24.0, "height": 8.0, "page": 1}));
    let answer = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 4.0}));
    let id = answer["id"].as_u64().or_else(|| answer["ids"][0].as_u64()).unwrap() as u32;
    let sheets = |s: &Session| {
        let selection = plan(s.document().unwrap(), Pages::Selection { page: 1, shapes: vec![id] }).unwrap();
        selection.sheets().count()
    };
    let all = plan(s.document().unwrap(), Pages::One(1)).unwrap().sheets().count();
    assert!(all > 1, "the page takes more than one sheet: {all}");
    assert_eq!(sheets(&s), 1, "the box alone is on one sheet");
    // The outline runs twelve inches to the right of the box.
    for cell in ["Geometry1.X2", "Geometry1.X3"] {
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": "Width+12 in"}));
    }
    assert!(sheets(&s) > 1, "the sheet the outline reaches is printed: {}", sheets(&s));
}

#[test]
fn print_header_and_footer_are_partial_one_step_document_settings() {
    let mut s = blank_session();
    let before = run(&mut s, "file.print_header_footer", json!({}));
    assert_eq!(before["header"], json!(["", "", ""]));
    assert_eq!(before["footer"], json!(["", "", ""]));
    let n = snapshot(&s).undo_steps;
    let settings = run(
        &mut s,
        "file.set_print_header_footer",
        json!({
            "header_left": "Field notes",
            "header_center": "&n",
            "footer_right": "&p / &P",
            "header_margin": 0.125,
            "footer_margin": 0.2,
            "font_family": "Moss Sans",
            "font_points": 12,
            "color": "#274268"
        }),
    );
    assert_eq!(settings["header"], json!(["Field notes", "&n", ""]));
    assert_eq!(settings["footer"], json!(["", "", "&p / &P"]));
    assert_eq!(settings["font_family"], "Moss Sans");
    assert_eq!(settings["font_points"], 12);
    assert_eq!(settings["color"], "#274268");
    assert_eq!(settings["header_margin"], 0.125);
    assert_eq!(settings["footer_margin"], 0.2);
    assert_eq!(snapshot(&s).undo_steps, n + 1);
    let unchanged = run(&mut s, "file.set_print_header_footer", json!({"header_left": "Field notes"}));
    assert_eq!(unchanged, settings);
    assert_eq!(snapshot(&s).undo_steps, n + 1);
    let refused = fails(&mut s, "file.set_print_header_footer", json!({"header_left": "changes nothing", "footer_margin": -1}));
    assert!(refused.to_string().contains("footer_margin"), "{refused}");
    assert_eq!(run(&mut s, "file.print_header_footer", json!({})), settings);
    let refused = fails(&mut s, "file.set_print_header_footer", json!({"header_left": "\u{fffe}"}));
    assert!(refused.to_string().contains("not allowed in document XML"), "{refused}");
    assert_eq!(snapshot(&s).undo_steps, n + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "file.print_header_footer", json!({})), before);
}

#[test]
fn print_header_and_footer_reopen_in_native_vsdx_and_packaged_odg() {
    let dir = Dir::new();
    for extension in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("field-notes.{extension}"));
        let mut s = blank_session();
        let wanted = run(
            &mut s,
            "file.set_print_header_footer",
            json!({
                "header_left": "Mûre & olive",
                "header_right": "&n",
                "footer_center": "&p / &P",
                "header_margin": 0.125,
                "font_family": "Moss Sans",
                "font_points": 11,
                "color": "#274268"
            }),
        );
        run(&mut s, "file.save_as", json!({"path": path}));
        run(&mut s, "file.open", json!({"path": path}));
        assert_eq!(run(&mut s, "file.print_header_footer", json!({})), wanted, "{extension}");
        let updated = run(&mut s, "file.set_print_header_footer", json!({"footer_center": "Checked &d"}));
        run(&mut s, "file.save", json!({}));
        run(&mut s, "file.open", json!({"path": path}));
        assert_eq!(run(&mut s, "file.print_header_footer", json!({})), updated, "{extension} save in place");
    }
}

#[test]
fn print_header_and_footer_import_does_not_replace_untouched_vsdx_markup() {
    use diacraft_doc::RawNode;
    let dir = Dir::new();
    let path = dir.path("header-import.vsdx");
    let header = r#"<HeaderFooter xmlns:vendor="urn:fixture" vendor:key="a">
          <HeaderLeft vendor:keep="yes"> Original &amp;p </HeaderLeft>
          <HeaderFooterFont FaceName="Moss Sans" Height="-11" Quality="4"/>
          <vendor:FooterRight vendor:keep="yes"> Foreign </vendor:FooterRight>
          <FooterCenter>Previous</FooterCenter>
        </HeaderFooter>"#;
    let fake = r#"<q:HeaderFooter><q:HeaderLeft>foreign root</q:HeaderLeft></q:HeaderFooter>"#;
    let bytes = VsdxBuilder::new()
        .document_extra(&format!("{fake}{header}"))
        .page(PageSpec::new(1, "Notes"))
        .pkg()
        .map_parts(|name, bytes| {
            // The document part's root binds the prefix `q`, beside the relationships prefix it declares.
            if name == format!("{DIR}/document.xml") {
                let xml = std::str::from_utf8(bytes).unwrap();
                *bytes = xml.replacen(" xmlns:r=", " xmlns:q=\"urn:fixture-root\" xmlns:r=", 1).into_bytes();
            }
        })
        .build();
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    let raw = |s: &Session| {
        s.document()
            .unwrap()
            .passthrough
            .iter()
            .find_map(|p| match &p.node {
                RawNode::Element(el) if el.name.as_ref() == "HeaderFooter" => Some(el.clone()),
                _ => None,
            })
            .unwrap()
    };
    run(&mut s, "file.open", json!({"path": path}));
    let before = raw(&s);
    let read = run(&mut s, "file.print_header_footer", json!({}));
    assert_eq!(read["header"][0], " Original &p ");
    assert_eq!(read["footer"][2], "", "foreign element is not a value");
    let new = run(&mut s, "file.set_print_header_footer", json!({"footer_center": "Changed &P"}));
    assert_eq!(new["footer"][1], "Changed &P");
    run(&mut s, "file.save", json!({}));
    run(&mut s, "file.open", json!({"path": path}));
    let after = raw(&s);
    let especially = |node: &RawNode| matches!(node, RawNode::Element(el) if el.name.as_ref() != "FooterCenter");
    assert_eq!(before.attrs, after.attrs);
    assert!(before.children.iter().filter(|n| especially(n)).eq(after.children.iter().filter(|n| especially(n))));
    assert_eq!(run(&mut s, "file.print_header_footer", json!({})), new);
}

/// The element names of the document's kept children, and of the `HeaderFooter` element's children.
fn header_order(s: &Session) -> (Vec<String>, Vec<String>) {
    use diacraft_doc::RawNode;
    let doc = s.document().unwrap();
    let element = |node: &RawNode| match node {
        RawNode::Element(el) => Some(el.name.to_string()),
        _ => None,
    };
    let names: Vec<String> = doc.passthrough.iter().filter_map(|p| element(&p.node)).collect();
    let children = doc
        .passthrough
        .iter()
        .find_map(|p| match &p.node {
            RawNode::Element(el) if el.name.as_ref() == "HeaderFooter" => Some(el.children.iter().filter_map(element).collect()),
            _ => None,
        })
        .unwrap_or_default();
    (names, children)
}

/// The root's children are in the order DocumentSettings, Colors, FaceNames, StyleSheets, DocumentSheet, EventList, HeaderFooter,
/// DataTransferInfo, PublishSettings, then other namespaces' elements. A HeaderFooter an edit adds stands in its place among those the file holds, and its own
/// children in the order (margins, the six texts, the font), in the model and through a save into the file and a reopen.
#[test]
fn a_new_header_footer_stands_in_its_place_among_the_document_parts_children() {
    let dir = Dir::new();
    let path = dir.path("order.vsdx");
    let extra = r#"<EventList/><PublishSettings/><x:Note xmlns:x="urn:fixture">kept</x:Note>"#;
    std::fs::write(&path, VsdxBuilder::new().document_extra(extra).page(PageSpec::new(1, "Notes")).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    run(
        &mut s,
        "file.set_print_header_footer",
        json!({"footer_right": "&p", "header_left": "Left", "bold": true, "footer_margin": 0.3, "header_margin": 0.2}),
    );
    let wanted = |names: Vec<String>| names.into_iter().filter(|n| n != "DocumentSettings").collect::<Vec<_>>();
    let order = ["EventList", "HeaderFooter", "PublishSettings", "x:Note"].map(str::to_owned).to_vec();
    let children = ["HeaderMargin", "FooterMargin", "HeaderLeft", "FooterRight", "HeaderFooterFont"].map(str::to_owned).to_vec();
    let (names, inside) = header_order(&s);
    assert_eq!((wanted(names), inside), (order.clone(), children.clone()), "in the model");
    run(&mut s, "file.save", json!({}));
    run(&mut s, "file.open", json!({"path": path}));
    let (names, inside) = header_order(&s);
    assert_eq!((wanted(names), inside), (order, children), "reopened");
}

/// `xml` with the prefix `v` before the name of every element, its default namespace bound to `v` and another application's in its place.
fn under_a_prefix(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len() * 2);
    let mut chars = xml.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '<' {
            if chars.next_if_eq(&'/').is_some() {
                out.push('/');
            }
            if chars.peek() != Some(&'?') {
                out.push_str("v:");
            }
        }
    }
    out.replacen(" xmlns=", " xmlns=\"urn:fixture-default\" xmlns:v=", 1)
}

/// A document part may write its elements under a prefix and give the default namespace to another application. A HeaderFooter an edit adds there is still the format's own: it
/// is read back, the next edit changes it and adds no second one, and so through a save into the file and a reopen.
#[test]
fn a_new_header_footer_is_the_formats_own_in_a_document_part_under_a_prefix() {
    let dir = Dir::new();
    let path = dir.path("prefixed.vsdx");
    let bytes = VsdxBuilder::new()
        .page(PageSpec::new(1, "Notes"))
        .pkg()
        .map_parts(|name, bytes| {
            if name == format!("{DIR}/document.xml") {
                *bytes = under_a_prefix(std::str::from_utf8(bytes).unwrap()).into_bytes();
            }
        })
        .build();
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let count = |s: &Session| header_order(s).0.iter().filter(|name| name.rsplit(':').next() == Some("HeaderFooter")).count();
    assert_eq!(count(&s), 0);
    let first = run(&mut s, "file.set_print_header_footer", json!({"header_left": "Field notes"}));
    assert_eq!((first["header"][0].as_str(), count(&s)), (Some("Field notes"), 1), "read back as it was set");
    let second = run(&mut s, "file.set_print_header_footer", json!({"footer_right": "&p", "bold": true}));
    assert_eq!((second["header"][0].as_str(), second["footer"][2].as_str(), count(&s)), (Some("Field notes"), Some("&p"), 1), "one element");
    run(&mut s, "file.save", json!({}));
    run(&mut s, "file.open", json!({"path": path}));
    assert_eq!((run(&mut s, "file.print_header_footer", json!({})), count(&s)), (second, 1), "reopened");
    let third = run(&mut s, "file.set_print_header_footer", json!({"header_left": ""}));
    assert_eq!((third["header"][0].as_str(), count(&s)), (Some(""), 1), "and changed after the reopen");
    run(&mut s, "file.save", json!({}));
}

/// Each setting is refused in words past its bound, the drawing unchanged: a text of 129 characters, a font name of 129, a size of 0 or 145 points, a margin
/// past 10 inches, a colour not written #rrggbb, a value of the wrong type.
#[test]
fn print_header_and_footer_settings_past_their_bounds_are_refused_in_words() {
    let mut s = blank_session();
    let before = run(&mut s, "file.print_header_footer", json!({}));
    let steps = snapshot(&s).undo_steps;
    let long = "x".repeat(129);
    for (params, words) in [
        (json!({"footer_center": long}), "at most 128 characters"),
        (json!({"font_family": long}), "at most 128 characters"),
        (json!({"font_points": 0}), "font_points"),
        (json!({"font_points": 145}), "font_points"),
        (json!({"header_margin": 10.5}), "header_margin"),
        (json!({"color": "274268"}), "#rrggbb"),
        (json!({"color": "#2742"}), "#rrggbb"),
        (json!({"color": "#27426g"}), "#rrggbb"),
        (json!({"bold": "yes"}), "bold"),
        (json!({"header_left": "a\u{7}b"}), "not allowed in document XML"),
    ] {
        let refused = fails(&mut s, "file.set_print_header_footer", params.clone());
        assert!(refused.to_string().contains(words), "{params}: {refused}");
    }
    assert_eq!(run(&mut s, "file.print_header_footer", json!({})), before);
    assert_eq!(snapshot(&s).undo_steps, steps);
    // The bounds themselves are taken: 128 characters, 1 and 144 points, 0 and 10 inches.
    let edge = run(
        &mut s,
        "file.set_print_header_footer",
        json!({"header_left": "y".repeat(128), "font_points": 144, "header_margin": 0, "footer_margin": 10}),
    );
    assert_eq!(edge["font_points"], 144);
    assert_eq!(edge["footer_margin"], 10.0);
    assert_eq!(run(&mut s, "file.set_print_header_footer", json!({"font_points": 1}))["font_points"], 1);
}

/// Undo takes an edit back and Redo makes it again, as one step each.
#[test]
fn print_header_and_footer_edits_undo_and_redo_as_one_step() {
    let mut s = blank_session();
    let before = run(&mut s, "file.print_header_footer", json!({}));
    let after = run(&mut s, "file.set_print_header_footer", json!({"header_center": "&n", "italic": true, "color": "#336699"}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "file.print_header_footer", json!({})), before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(run(&mut s, "file.print_header_footer", json!({})), after);
}

/// A file's header is read within its bounds and never refused: a text longer than 128 characters is read as its first 128, and a margin, a size or a colour
/// that cannot be read is the default, while the file's own markup is kept.
#[test]
fn a_hostile_header_footer_in_a_file_is_read_within_its_bounds() {
    let dir = Dir::new();
    let path = dir.path("hostile.vsdx");
    let header = format!(
        r#"<HeaderFooter HeaderFooterColor="not a colour"><HeaderMargin>-3</HeaderMargin><FooterMargin>NaN</FooterMargin><HeaderLeft>{}</HeaderLeft><HeaderFooterFont FaceName="{}" Height="-99999" Weight="x" Italic="7"/></HeaderFooter>"#,
        "L".repeat(5_000),
        "F".repeat(400)
    );
    std::fs::write(&path, VsdxBuilder::new().document_extra(&header).page(PageSpec::new(1, "Notes")).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let read = run(&mut s, "file.print_header_footer", json!({}));
    assert_eq!(read["header"][0].as_str().unwrap().chars().count(), 128);
    assert_eq!(read["font_family"].as_str().unwrap().chars().count(), 128);
    assert_eq!((read["header_margin"].clone(), read["footer_margin"].clone()), (json!(0.25), json!(0.25)));
    assert_eq!((read["font_points"].clone(), read["bold"].clone(), read["italic"].clone()), (json!(10), json!(false), json!(true)));
    assert_eq!(read["color"], "#000000");
    // An edit of another position keeps the long text the file holds.
    run(&mut s, "file.set_print_header_footer", json!({"footer_left": "Mine"}));
    let doc = s.document().unwrap();
    let kept = doc.passthrough.iter().any(|p| {
        matches!(&p.node, diacraft_doc::RawNode::Element(el) if el.name.as_ref() == "HeaderFooter"
        && el.children.iter().any(|c| matches!(c, diacraft_doc::RawNode::Element(h) if h.name.as_ref() == "HeaderLeft"
            && h.children.iter().any(|t| matches!(t, diacraft_doc::RawNode::Text(text) if text.len() == 5_000)))))
    });
    assert!(kept, "the file's own text is kept whole");
}

/// A margin's text and its `Unit` as the model holds them: `(text, unit)` of `HeaderMargin` or `FooterMargin`, `None` when the element is not there.
fn margin_markup(s: &Session, name: &str) -> Option<(String, Option<String>)> {
    use diacraft_doc::RawNode;
    let doc = s.document().unwrap();
    doc.passthrough.iter().find_map(|p| match &p.node {
        RawNode::Element(el) if el.name.as_ref() == "HeaderFooter" => el.children.iter().find_map(|c| match c {
            RawNode::Element(m) if m.name.as_ref() == name => {
                let text: String = m.children.iter().filter_map(|t| if let RawNode::Text(t) = t { Some(t.to_string()) } else { None }).collect();
                Some((text, m.attrs.get("Unit").map(str::to_owned)))
            }
            _ => None,
        }),
        _ => None,
    })
}

/// A margin's number is in inches whatever its `Unit` says, which only names the unit a dialog shows. A margin DiaCraft sets
/// keeps a `Unit` the file gave (`MM` on a drawing in inches), and a margin not changed is written back as read, through a save into the file and a reopen. A `HeaderFooter` DiaCraft
/// makes holds both margins, in inches, each with the drawing's measurement unit as `Unit` (as the reference does: a metric drawing writes `MM` on both, the
/// margin left as shown included).
#[test]
fn a_margin_is_read_in_inches_and_a_new_header_writes_both_margins_in_the_drawings_unit() {
    let dir = Dir::new();
    let path = dir.path("margins.vsdx");
    let header =
        r#"<HeaderFooter><HeaderMargin Unit="MM">0.5</HeaderMargin><FooterMargin>0.30</FooterMargin><HeaderLeft>Top</HeaderLeft></HeaderFooter>"#;
    std::fs::write(&path, VsdxBuilder::new().document_extra(header).page(PageSpec::new(1, "Notes")).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let read = run(&mut s, "file.print_header_footer", json!({}));
    assert_eq!((read["header_margin"].clone(), read["footer_margin"].clone()), (json!(0.5), json!(0.3)), "inches whatever Unit says");
    run(&mut s, "file.set_print_header_footer", json!({"header_margin": 0.25}));
    for _ in 0..2 {
        assert_eq!(margin_markup(&s, "HeaderMargin"), Some(("0.25".to_owned(), Some("MM".to_owned()))), "the file's Unit is kept");
        assert_eq!(margin_markup(&s, "FooterMargin"), Some(("0.30".to_owned(), None)), "a margin not changed stays as read");
        run(&mut s, "file.save", json!({}));
        run(&mut s, "file.open", json!({"path": path}));
    }
    // A HeaderFooter DiaCraft makes: both margins, in inches, with the drawing's unit, on an inch page and on a millimetre page.
    for (units, unit) in [("IN", "IN"), ("MM", "MM")] {
        let mut s = blank_session();
        run(&mut s, "page.units", json!({"units": units}));
        run(&mut s, "file.set_print_header_footer", json!({"header_margin": 10.0 / 25.4, "footer_left": "&p"}));
        let tenth = (10.0_f64 / 25.4).to_string();
        assert_eq!(margin_markup(&s, "HeaderMargin"), Some((tenth, Some(unit.to_owned()))), "{units}: the margin set");
        assert_eq!(margin_markup(&s, "FooterMargin"), Some(("0.25".to_owned(), Some(unit.to_owned()))), "{units}: the margin left as shown");
    }
}

/// As in the reference, a new drawing that nobody set a header or footer on holds no `HeaderFooter`, and an OK of the dialog with nothing changed writes none.
/// The margins it shows are a quarter of an inch.
#[test]
fn a_drawing_holds_no_header_footer_until_one_is_set() {
    let dir = Dir::new();
    let path = dir.path("untouched.vsdx");
    let mut s = blank_session();
    let shown = run(&mut s, "file.print_header_footer", json!({}));
    assert_eq!((shown["header_margin"].clone(), shown["footer_margin"].clone()), (json!(0.25), json!(0.25)));
    let mut ok = shown.as_object().unwrap().clone();
    let (header, footer) = (ok.remove("header").unwrap(), ok.remove("footer").unwrap());
    for (row, keys) in [(header, ["header_left", "header_center", "header_right"]), (footer, ["footer_left", "footer_center", "footer_right"])] {
        for (key, text) in keys.into_iter().zip(row.as_array().unwrap()) {
            ok.insert(key.to_owned(), text.clone());
        }
    }
    let n = snapshot(&s).undo_steps;
    assert_eq!(run(&mut s, "file.set_print_header_footer", Value::Object(ok)), shown);
    assert_eq!(snapshot(&s).undo_steps, n, "an OK with nothing changed is no step");
    run(&mut s, "file.save_as", json!({"path": path}));
    run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(header_order(&s).0.iter().filter(|name| name.as_str() == "HeaderFooter").count(), 0, "no HeaderFooter in the file");
}
