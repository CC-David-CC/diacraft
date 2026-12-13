//! The size each catalogued master drops at on a blank page.
//!
//! `drop_sizes/expected.tsv` holds one row per master and unit system: `Width` and `Height` of the shape, its `DropOnPageScale` and, for a one-dimensional master, the run of its ends.
//! A master is dropped on an empty Blank Drawing (metric: A4, 1:1; US: Letter, 1:1) and **its cells are read**, never the sizes of the drop's answer, which misreports some antiscaled
//! one-dimensional masters. A size matches within 0.5% of the row's value or 0.05 mm, whichever is larger, signs and all.
//! A master that refuses a plain drop gets the gesture DiaCraft has for it ([`Gesture`]): the shapes it follows are dropped first, or a fill pattern tile fills a rectangle.
//!
//! `drop_sizes/gaps.tsv` is the list of rows that do not match today, one line each, with the work that will fix it. **A listed row that starts to match fails the test**, so the list
//! cannot go stale: a fix deletes its lines.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{builtin_stencil, find_master_in};
use serde_json::json;

const EXPECTED: &str = include_str!("drop_sizes/expected.tsv");
const GAPS: &str = include_str!("drop_sizes/gaps.tsv");

/// The tests that share the table, so that they run beside each other: the stencils are dealt out to them in turn.
const SHARDS: usize = 8;

/// What a line of `gaps.tsv` may name as the work that fixes it.
const FIXES: [&str; 7] = ["seed-1", "seed-2", "seed-3", "org-family", "us-unread", "unlisted", "separator-band"];

/// Where a row's numbers come from (the first columns of the table's head say what each is).
const SOURCES: [&str; 8] = ["m5", "same", "metric", "us-read", "us-sample", "us-sample-drawing-units", "us-sample-unusable", "ruled"];

const MM_PER_INCH: f64 = 25.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Page {
    Metric,
    Us,
}

impl Page {
    fn word(self) -> &'static str {
        match self {
            Page::Metric => "metric",
            Page::Us => "us",
        }
    }

    fn parse(word: &str) -> Page {
        match word {
            "metric" => Page::Metric,
            "us" => Page::Us,
            other => panic!("page must be metric or us, not {other}"),
        }
    }
}

/// One expected row. Lengths are millimetres; `None` is a value the row does not give, which is not compared.
#[derive(Debug)]
struct Row {
    stencil: &'static str,
    master: &'static str,
    page: Page,
    width: Option<f64>,
    height: Option<f64>,
    dops: Option<f64>,
    run: Option<(f64, f64)>,
}

type Key = (&'static str, &'static str, Page);

/// The lines of a table: not the head's comments, nor the blank ones.
fn lines(table: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    table.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('\t').collect())
}

fn number(text: &str, line: &[&str]) -> Option<f64> {
    if text == "-" {
        return None;
    }
    let value: f64 = text.parse().unwrap_or_else(|_| panic!("not a number: {text} in {line:?}"));
    assert!(value.is_finite(), "{line:?}");
    Some(value)
}

fn rows() -> Vec<Row> {
    lines(EXPECTED)
        .map(|line| {
            let [stencil, master, page, width, height, unit, dops, run_x, run_y, source] = line.as_slice() else {
                panic!("an expected row has ten columns: {line:?}")
            };
            assert!(SOURCES.contains(source), "unknown source: {line:?}");
            let scale = match *unit {
                "mm" | "-" => 1.0,
                "in" => MM_PER_INCH,
                other => panic!("unit {other} in {line:?}"),
            };
            let (width, height) = (number(width, &line).map(|v| v * scale), number(height, &line).map(|v| v * scale));
            let run = match (number(run_x, &line), number(run_y, &line)) {
                (Some(x), Some(y)) => Some((x, y)),
                (None, None) => None,
                _ => panic!("a run has both numbers or none: {line:?}"),
            };
            Row { stencil, master, page: Page::parse(page), width, height, dops: number(dops, &line), run }
        })
        .collect()
}

fn gaps() -> BTreeMap<Key, &'static str> {
    let mut list = BTreeMap::new();
    for line in lines(GAPS) {
        let [stencil, master, page, fix] = line.as_slice() else { panic!("a gap has four columns: {line:?}") };
        assert!(FIXES.contains(fix), "unknown fix: {line:?}");
        let key = (*stencil, *master, Page::parse(page));
        assert!(list.insert(key, *fix).is_none(), "listed twice: {line:?}");
    }
    list
}

/// Whether two lengths in millimetres are the same size: within 0.5% of the row's value or 0.05 mm, whichever is larger.
fn close(got: f64, want: f64) -> bool {
    (got - want).abs() <= (0.005 * want.abs()).max(0.05)
}

/// The number the cell `name` of `sheet` holds; `None` for a cell that holds none.
fn number_of(doc: &Document, sheet: &SheetRef, name: &str) -> Option<f64> {
    let found = Resolver::new(doc).resolve(sheet, &CellAddr::direct(name))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())
}

/// The number the cell `name` of shape `id` of page 1 holds, in the page's drawing units (inches); `None` for a cell that holds none.
fn cell(doc: &Document, id: u32, name: &str) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(doc.pages.iter().next()?.id), id)?;
    number_of(doc, &SheetRef::Shape(at), name)
}

/// How a master gets into a drawing, by DiaCraft's own commands.
#[derive(Clone, Copy)]
enum Gesture {
    /// `shape.drop` on the empty page.
    Drop,
    /// The masters it follows are dropped first, each at its place, and then the master at its own place (the second field).
    Follows(&'static [(&'static str, f64, f64)], (f64, f64)),
    /// A fill pattern tile, which refuses a drop: it fills a rectangle (`shape.format`'s `fill_pattern_master`), and the drawing's copy of the master is read.
    Fill,
}

/// The gesture of `row`'s master: a plain drop for every master but the ones that need a shape to follow or to fill.
fn gesture(row: &Row) -> Gesture {
    const TIMELINE: (&str, f64, f64) = ("timeline.block-timeline", 4.0, 7.0);
    match row.master {
        "timeline.expanded-timeline" => Gesture::Follows(&[TIMELINE], (4.0, 4.0)),
        "timeline.synchronized-milestone" => Gesture::Follows(&[TIMELINE, ("timeline.diamond-milestone", 4.0, 7.0)], (4.0, 4.0)),
        "timeline.synchronized-interval" => Gesture::Follows(&[TIMELINE, ("timeline.block-interval", 4.0, 7.0)], (4.0, 4.0)),
        "xfunc.separator" => Gesture::Follows(&[("xfunc.swimlane", 4.0, 4.0)], (4.0, 4.0)),
        "xfunc.separator-vertical" => Gesture::Follows(&[("xfunc.swimlane-vertical", 4.0, 4.0)], (4.0, 4.0)),
        master => match builtin_stencil(row.stencil).and_then(|stencil| find_master_in(stencil, master)) {
            Some(spec) if spec.is_pattern_only() => Gesture::Fill,
            _ => Gesture::Drop,
        },
    }
}

/// Drops `master` of `stencil` at (`x`, `y`) of page 1: the new shape's id.
fn drop_at(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> Result<u32, String> {
    let page = s.document().and_then(|d| d.pages.iter().next().map(|p| p.id)).ok_or("no page")?;
    let params = json!({"master": master, "stencil": stencil, "page": page, "x": x, "y": y});
    let answer = s.execute("shape.drop", &params).map_err(|e| format!("the drop of {master} is refused: {e}"))?;
    answer["id"].as_u64().and_then(|id| u32::try_from(id).ok()).ok_or_else(|| format!("the drop of {master} names no shape: {answer}"))
}

/// Where the cells of a master put into the drawing are, and what one of their lengths is on the 1:1 page.
struct Put {
    at: ShapeRef,
    factor: f64,
}

/// The shape `id` of page 1, whose lengths are the page's own.
fn on_page(s: &Session, id: u32) -> Result<Put, String> {
    let at = s.document().and_then(|d| d.find_shape(Owner::Page(d.pages.iter().next()?.id), id));
    at.map(|at| Put { at, factor: 1.0 }).ok_or_else(|| format!("shape {id} is not on the page"))
}

/// Puts `row`'s master into `s` by its gesture.
fn put(s: &mut Session, row: &Row) -> Result<Put, String> {
    let page = s.document().and_then(|d| d.pages.iter().next().map(|p| p.id)).ok_or("no page")?;
    match gesture(row) {
        Gesture::Drop => {
            let id = drop_at(s, row.stencil, row.master, 4.0, 5.5)?;
            on_page(s, id)
        }
        Gesture::Follows(first, (x, y)) => {
            for (master, x, y) in first {
                drop_at(s, row.stencil, master, *x, *y)?;
            }
            let id = drop_at(s, row.stencil, row.master, x, y)?;
            on_page(s, id)
        }
        Gesture::Fill => {
            let id = drop_at(s, "basic", "rectangle", 4.0, 5.5)?;
            let params = json!({"ids": [id], "page": page, "fill_pattern_master": row.master});
            s.execute("shape.format", &params).map_err(|e| format!("the fill is refused: {e}"))?;
            let name = builtin_stencil(row.stencil).and_then(|stencil| find_master_in(stencil, row.master)).map(|m| m.name);
            let doc = s.document().ok_or("no drawing")?;
            let master = doc.masters.iter().find(|m| m.name_u.as_deref() == name).ok_or("the drawing holds no copy of the pattern")?;
            let shape = master.shapes.iter().next().ok_or("the pattern holds no shape")?;
            let at = doc.find_shape(Owner::Master(master.id), shape.id).ok_or("the pattern's shape is not found")?;
            // The pattern master is drawn to a scale of its own: its size on the 1:1 page is what a drop there would be antiscaled to.
            let sheet = SheetRef::Master(master.id);
            let scales = (number_of(doc, &sheet, "PageScale"), number_of(doc, &sheet, "DrawingScale"));
            let (Some(paper), Some(drawing)) = scales else { return Err(format!("the pattern has no scale: {scales:?}")) };
            Ok(Put { at, factor: paper / drawing })
        }
    }
}

/// A blank drawing of `page`'s units.
fn blank(page: Page) -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"units": page.word()})).unwrap_or_else(|e| panic!("file.new: {e}"));
    s
}

/// What the cells of the master put into the drawing say against the row: one line for each value that differs, none when all match.
fn differences(s: &mut Session, row: &Row) -> Vec<String> {
    let put = match put(s, row) {
        Ok(put) => put,
        Err(why) => return vec![why],
    };
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(put.at);
    let mm = |name: &str| number_of(doc, &sheet, name).map(|v| v * put.factor * MM_PER_INCH);
    let mut found = Vec::new();
    for (name, want) in [("Width", row.width), ("Height", row.height)] {
        let Some(want) = want else { continue };
        match mm(name) {
            Some(got) if close(got, want) => {}
            got => found.push(format!("{name} {got:?} mm, want {want:.3}")),
        }
    }
    if let Some(want) = row.dops {
        // A shape with no factor cell is at 1.
        let got = number_of(doc, &sheet, "DropOnPageScale").unwrap_or(1.0);
        if (got - want).abs() > 0.005 * want.abs() {
            found.push(format!("DropOnPageScale {got}, want {want}"));
        }
    }
    if let Some((x, y)) = row.run {
        let ends = (mm("BeginX"), mm("BeginY"), mm("EndX"), mm("EndY"));
        let (Some(bx), Some(by), Some(ex), Some(ey)) = ends else {
            found.push(format!("no ends: {ends:?}"));
            return found;
        };
        if !close(ex - bx, x) || !close(ey - by, y) {
            found.push(format!("ends run ({:.3}, {:.3}) mm, want ({x:.3}, {y:.3})", ex - bx, ey - by));
        }
    }
    found
}

/// The rows of shard `shard`: every row of the stencils that are dealt to it.
fn check_shard(shard: usize) {
    let rows = rows();
    let gaps = gaps();
    let stencils: BTreeSet<&str> = rows.iter().map(|r| r.stencil).collect();
    let mut wrong = Vec::new();
    for (stencil, page) in stencils.iter().enumerate().filter(|(i, _)| i % SHARDS == shard).flat_map(|(_, s)| [(*s, Page::Metric), (*s, Page::Us)]) {
        // One drawing per stencil and unit system, taken back to its empty page after every row, so each master drops on an empty page.
        let mut s = blank(page);
        for row in rows.iter().filter(|r| r.stencil == stencil && r.page == page) {
            let found = differences(&mut s, row);
            while s.history().is_some_and(|h| h.undo_len() > 0) {
                s.execute("edit.undo", &json!({})).unwrap_or_else(|e| panic!("edit.undo after {}: {e}", row.master));
            }
            let key = (row.stencil, row.master, row.page);
            match (gaps.get(&key), found.is_empty()) {
                (None, false) => wrong.push(format!("{}\t{}\t{}\t{}", row.stencil, row.master, row.page.word(), found.join("; "))),
                (Some(fix), true) => {
                    wrong.push(format!("{}\t{}\t{}\tmatches now: delete its line from gaps.tsv ({fix})", row.stencil, row.master, row.page.word()))
                }
                _ => {}
            }
        }
    }
    assert!(wrong.is_empty(), "{} rows differ:\n{}", wrong.len(), wrong.join("\n"));
}

macro_rules! shards {
    ($($name:ident => $n:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check_shard($n);
            }
        )*
    };
}

shards!(drop_sizes_0 => 0, drop_sizes_1 => 1, drop_sizes_2 => 2, drop_sizes_3 => 3, drop_sizes_4 => 4, drop_sizes_5 => 5, drop_sizes_6 => 6, drop_sizes_7 => 7);

/// The table and the list are read as they are meant: sorted, no line twice, every row a master of its stencil, every gap a row.
#[test]
fn the_table_and_the_gap_list_are_whole() {
    let rows = rows();
    let keys: Vec<Key> = rows.iter().map(|r| (r.stencil, r.master, r.page)).collect();
    for pair in keys.windows(2) {
        assert!(pair[0] < pair[1], "expected.tsv is sorted by stencil, master and page, each once: {pair:?}");
    }
    for row in &rows {
        let stencil = builtin_stencil(row.stencil).unwrap_or_else(|| panic!("no stencil {}", row.stencil));
        assert!(find_master_in(stencil, row.master).is_some_and(|m| m.id == row.master), "{} has no master {}", row.stencil, row.master);
    }
    // Both unit systems of every master.
    let metric = keys.iter().filter(|k| k.2 == Page::Metric).count();
    assert_eq!(metric * 2, keys.len(), "each master has a metric row and a US row");
    let gap_keys: Vec<Key> = lines(GAPS).map(|l| (l[0], l[1], Page::parse(l[2]))).collect();
    for pair in gap_keys.windows(2) {
        assert!(pair[0] < pair[1], "gaps.tsv is sorted by stencil, master and page, each once: {pair:?}");
    }
    let listed = gaps();
    let known: BTreeSet<Key> = keys.into_iter().collect();
    for key in listed.keys() {
        assert!(known.contains(key), "gaps.tsv names no row of expected.tsv: {key:?}");
    }
    assert!(known.len() > 10_000, "the table covers the catalogue: {} rows", known.len());
}

/// Basic Shapes' rectangle.
#[test]
fn a_rectangle_drops_at_its_metric_and_us_sizes() {
    for (page, width, height) in [(Page::Metric, 40.0, 30.0), (Page::Us, 1.5 * MM_PER_INCH, MM_PER_INCH)] {
        let row = Row { stencil: "basic", master: "rectangle", page, width: Some(width), height: Some(height), dops: Some(1.0), run: None };
        assert_eq!(differences(&mut blank(page), &row), Vec::<String>::new(), "{}", page.word());
    }
}

/// A scaled master on a 1:1 page keeps its paper size, and its factor is its own scale.
#[test]
fn an_l_room_drops_at_its_paper_size_with_its_scale() {
    let row = Row {
        stencil: "walls-shell-structure",
        master: "walls-shell-structure.l-room",
        page: Page::Metric,
        width: Some(30.0),
        height: Some(25.0),
        dops: Some(0.01),
        run: None,
    };
    assert_eq!(differences(&mut blank(Page::Metric), &row), Vec::<String>::new());
}

/// Instruments' Signal drops with its end 30 mm right of and 30 mm below its begin, and `Width` and `Height` read that run.
#[test]
fn a_signal_line_drops_with_the_run_of_its_ends_in_its_size_cells() {
    let row = Row {
        stencil: "pe-instruments",
        master: "pe-instruments.signal",
        page: Page::Metric,
        width: Some(30.0),
        height: Some(-30.0),
        dops: Some(1.0),
        run: Some((30.0, -30.0)),
    };
    assert_eq!(differences(&mut blank(Page::Metric), &row), Vec::<String>::new());
}

/// A master whose US size no source gives drops its metric size on a US page, and keeps one identity.
#[test]
fn a_master_with_no_us_reading_drops_its_metric_size_on_a_us_page() {
    let row =
        Row { stencil: "audit", master: "audit.tagged-process", page: Page::Us, width: Some(25.0), height: Some(15.0), dops: Some(1.0), run: None };
    assert_eq!(differences(&mut blank(Page::Us), &row), Vec::<String>::new());
    let master = find_master_in(builtin_stencil("audit").unwrap(), "audit.tagged-process").unwrap();
    assert!(!master.has_unit_sizes());
}

/// The `Width` and `Height` in millimetres of every top-level shape of page 1 of `s`, with the id and the name of its master.
fn boxes(s: &Session) -> Vec<(u32, String, f64, f64)> {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().next().unwrap();
    page.shapes
        .iter()
        .map(|shape| {
            let name = shape.name_u.as_deref().unwrap_or_default().to_owned();
            let mm = |cell_name: &str| cell(doc, shape.id, cell_name).unwrap_or_default() * MM_PER_INCH;
            (shape.id, name, mm("Width"), mm("Height"))
        })
        .collect()
}

/// A page, the size its Class drops at, and the size of each of its three items, in millimetres.
type ClassCase = (Page, f64, f64, [(f64, f64); 3]);

/// UML Class on a blank page. On a US page the Class is its own US master, 2.5 x 1.0313 in, and the items a drop makes are 2.4375 in wide, the Members 0.25 in tall and the
/// Separator 0.0313 in. On a metric page it is 65 x 26.7785 mm, as before.
#[test]
fn a_class_drops_at_its_us_size_with_its_items() {
    let cases: [ClassCase; 2] = [
        (
            Page::Us,
            2.5 * MM_PER_INCH,
            1.0313 * MM_PER_INCH,
            [(2.4375, 0.25), (2.4375, 0.0313), (2.4375, 0.25)].map(|(w, h)| (w * MM_PER_INCH, h * MM_PER_INCH)),
        ),
        (Page::Metric, 65.0, 26.7785, [(63.0, 6.35), (63.0, 1.0), (63.0, 6.35)]),
    ];
    for (page, width, height, items) in cases {
        let mut s = blank(page);
        let row = Row { stencil: "uml-class", master: "uml-class.class", page, width: Some(width), height: Some(height), dops: Some(1.0), run: None };
        assert_eq!(differences(&mut s, &row), Vec::<String>::new(), "{}", page.word());
        let made = boxes(&s);
        assert_eq!(made.len(), 4, "{}: the Class and its three items: {made:?}", page.word());
        for ((id, name, w, h), (want_w, want_h)) in made.iter().skip(1).zip(items) {
            assert!(close(*w, want_w) && close(*h, want_h), "{}: item {id} {name} is {w} x {h} mm, want {want_w} x {want_h}", page.word());
        }
        // The US Class is a master of its own, beside the metric one.
        let doc = s.document().unwrap();
        let class = doc.masters.iter().find(|m| m.name_u.as_deref() == Some("Class")).unwrap_or_else(|| panic!("no Class master in the drawing"));
        let base = class.raw.get("BaseID").unwrap_or_default().to_owned();
        let variant = match page {
            Page::Us => "0001",
            Page::Metric => "0002",
        };
        assert_eq!(base, format!("{{D1AC0009-{variant}-4000-8000-00000000002A}}"), "{}", page.word());
    }
}
