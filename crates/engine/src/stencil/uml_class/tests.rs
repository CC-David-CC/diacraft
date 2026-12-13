//! UML Class (tests first): the compartments that follow their text, the resize that changes the width only, typing that edits the name, the abstract italic, a package that holds
//! its members, the relationships' ends and patterns of the design's section 6.1, the search words, the Quick Shapes and the
//! templates. The figures are looked at by what they draw: ink at places worked out from the figure's own numbers, and never an absolute text height (the faces on the machine decide a line's).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_calc::{Budget, CellAddress, EvalCtx, Value as Calc};
use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef, Source, TextPart};
use serde_json::{Value, json};

use super::super::flowchart_tests::{Dir, blank, id_of, render, run};
use crate::Session;
use crate::draw;

const STENCIL: &str = "uml-class";

/// The ids of the masters of the stencil, in the order the Shapes window lists them.
const MASTER_IDS: [&str; 15] = [
    "uml-class.class",
    "uml-class.interface",
    "uml-class.enumeration",
    "uml-class.package",
    "uml-class.data-type",
    "uml-class.object",
    "uml-class.note",
    "uml-class.association",
    "uml-class.directed-association",
    "uml-class.aggregation",
    "uml-class.composition",
    "uml-class.generalization",
    "uml-class.realization",
    "uml-class.dependency",
    "uml-class.note-link",
];

// ---- helpers --------------------------------------------------------------------------------------------------------------------------

pub(crate) fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

/// Drops the master `master` of `stencil` at (`x`, `y`) by `shape.drop`: the new shape's `ID`.
pub(crate) fn drop_in(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({ "master": master, "stencil": stencil, "page": page_of(s), "x": x, "y": y })))
}

/// [`drop_in`] for this stencil.
fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    drop_in(s, STENCIL, master, x, y)
}

pub(crate) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// What a cell of a shape works out to now: the formula is evaluated live, whatever value the last recalculation cached.
pub(crate) fn live(doc: &Document, id: u32, cell: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let mut ctx = EvalCtx::new(crate::measure::eval_options(), Budget::default());
    match diacraft_calc::evaluate(doc, &CellAddress::new(SheetRef::Shape(at), CellAddr::direct(cell)), &mut ctx) {
        Calc::Number(q) => q.stored,
        other => panic!("{cell} of shape {id}: {other:?}"),
    }
}

/// What a cell of a shape reads through its master as the last recalculation left it, or `None` for no cell.
pub(crate) fn cached(doc: &Document, id: u32, cell: &str) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())
}

/// The characters a shape shows: its own text, and when it has none its master shape's (a member of a group master and a line hold their master's placeholder until it is typed over).
pub(crate) fn text_of(doc: &Document, id: u32) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let shape = doc.shape(&at).unwrap();
    let text = match &shape.text {
        Some(own) => Some(own.clone()),
        None => Resolver::new(doc).master_step(&at).ok().flatten().and_then(|step| doc.shape(&step.shape).and_then(|m| m.text.clone())),
    };
    text.iter()
        .flat_map(|t| t.parts.iter())
        .filter_map(|part| match part {
            TextPart::Chars(s) => Some(s.to_string()),
            _ => None,
        })
        .collect()
}

/// The notes a save in place of an `.odg` gives for a new shape of `master` of `stencil` dropped into it: none when the save is silent. A note that says the outline is written as a rectangle
/// means another program draws a rectangle for the shape.
pub(crate) fn odg_notes(stencil: &str, master: &str) -> Vec<String> {
    let dir = Dir::new();
    let path = dir.path("a.odg");
    let mut base = blank();
    run(&mut base, "file.save_as", json!({ "path": path }));
    let mut s = Session::new();
    run(&mut s, "file.open", json!({ "path": path }));
    drop_in(&mut s, stencil, master, 4.0, 5.0);
    let saved = s.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("{master}: the save was refused: {e}"));
    saved["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

// ---- the catalogue --------------------------------------------------------------------------------------------------------------------

// ---- the class: compartments that follow their text -----------------------------------------------------------------------------------

// ---- the package ---------------------------------------------------------------------------------------------------------------------

#[test]
fn a_package_takes_a_dropped_class_as_a_member() {
    let mut s = blank();
    let package = drop_at(&mut s, "uml-class.package", 5.0, 5.0);
    let info = run(&mut s, "container.info", json!({ "ids": [package] }));
    assert_eq!(info["containers"][0]["id"], package, "an instance of the package is a container: {info}");
    // A class dropped in its body joins it, with the items its drop makes.
    let class = drop_at(&mut s, "uml-class.class", 5.0, 4.8);
    let mut held = vec![class];
    held.extend(ties(s.document().unwrap(), class));
    let members = |s: &mut Session, package: u32| {
        let info = run(s, "container.info", json!({ "ids": [package] }));
        let mut members: Vec<u32> =
            info["containers"][0]["members"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect();
        members.sort_unstable();
        members
    };
    held.sort_unstable();
    assert_eq!(members(&mut s, package), held);
    // A move of the package takes the class with it.
    let was = draw::shape_corners(s.document().unwrap(), 1, class).unwrap();
    run(&mut s, "shape.move", json!({ "ids": [package], "dx": 1.5, "dy": 1.0 }));
    let now = draw::shape_corners(s.document().unwrap(), 1, class).unwrap();
    assert!(was.iter().zip(now.iter()).all(|(a, b)| near(a.0 + 1.5, b.0) && near(a.1 + 1.0, b.1)), "the class went with the package");
    // A class dropped elsewhere does not join it.
    let outside = drop_at(&mut s, "uml-class.class", 9.5, 7.5);
    assert_eq!(members(&mut s, package), held, "{outside} is not a member");
}

// ---- the lines ------------------------------------------------------------------------------------------------------------------------

// ---- the note, the search and the templates -----------------------------------------------------------------------------------------

#[test]
fn the_uml_class_template_is_listed_and_opens_its_stencil_beside_the_basic_shapes() {
    let mut s = Session::new();
    let templates = run(&mut s, "template.list", json!({}));
    let entry = templates["templates"].as_array().unwrap().iter().find(|t| t["id"] == "uml_class").unwrap_or_else(|| panic!("listed: {templates}"));
    assert!(entry["description"].as_str().unwrap().contains("UML 2.5.1"), "{entry}");
    run(&mut s, "file.new", json!({ "template": "uml_class" }));
    let list = run(&mut s, "stencil.list", json!({}));
    let open: Vec<&str> = list["stencils"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap()).collect();
    assert_eq!(open, ["uml-class"], "in the Shapes window's order");
}

// ---- hostile and costly input --------------------------------------------------------------------------------------------------------

#[test]
fn no_master_of_the_stencil_is_written_as_a_rectangle_for_other_programs_in_an_odg() {
    // The package's tab stands on its body by a fixed length (`Height` less a quarter inch) which an `.odg` has no place for, so the outline was a rectangle for other programs: the tab is a clamped
    // radius term, which is written as the value it has at the size written.
    for id in MASTER_IDS {
        let notes = odg_notes(STENCIL, id);
        assert!(notes.iter().all(|n| !n.contains("written as a rectangle")), "{id}: {notes:?}");
    }
}

// ---- at a scale beyond the range of eight -------------------------------------------------------------------------------

/// What a drop of `master` on a page at `drawing` inches to `paper` inch makes, looked at from below: the master's height on paper (inches), the heights of its compartments on paper, and
/// the blank rows (200 to the inch) between the bottom edge and the lowest ink of the last compartment's text, that is the gap under its last line, on paper.
fn compartments_at_scale(stencil: &str, master: &str, (paper, drawing): (f64, f64)) -> (f64, Vec<f64>, usize) {
    let mut s = blank();
    run(&mut s, "page.scale", json!({"paper": paper, "drawing": drawing}));
    let per_inch: f64 = drawing / paper;
    // (A drop's place is on paper.)
    let class = drop_in(&mut s, stencil, master, 5.5, 4.25);
    let doc = s.document().unwrap();
    let (pin_x, pin_y, width, height) = (live(doc, class, "PinX"), live(doc, class, "PinY"), live(doc, class, "Width"), live(doc, class, "Height"));
    let (left, right, bottom) = ((pin_x - width / 2.0) / per_inch, (pin_x + width / 2.0) / per_inch, (pin_y - height / 2.0) / per_inch);
    let members: Vec<u32> = doc.find_shape(Owner::Page(1), class).and_then(|at| doc.shape(&at)).unwrap().children.iter().map(|m| m.id).collect();
    let heights = members.iter().map(|m| live(doc, *m, "Height") / per_inch).collect();
    let rendered = render(&s);
    let ink_in_row = |row: usize| {
        let y = bottom + 0.0025 + row as f64 * 0.005;
        let mut n = 0;
        let mut x = left + 0.03;
        while x < right - 0.03 {
            let p = super::super::flowchart_tests::px(&rendered, x, y);
            n += usize::from(p[3] > 128 && u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 600);
            x += 0.005;
        }
        n
    };
    let rows: Vec<usize> = (0..90).map(ink_in_row).collect();
    // The bottom edge is the first rows, a line across; the gap is the blank rows after it, up to the first ink.
    let edge = rows.iter().position(|n| *n < 100).unwrap_or(0);
    let gap = rows.iter().skip(edge).take_while(|n| **n == 0).count();
    (height / per_inch, heights, gap)
}

/// Issue 4 (found: "at 100:1 a UML Class's last line sits on the shape's bottom edge after a drop"). **It does not, and nothing here is wrong**: the margins of a text
/// are paper lengths (4 points at the top and the bottom of the block, whatever the page's scale), and a compartment is as tall as its text and its margins
/// (`TEXTHEIGHT`, divided by the scale). Measured, before a change, on a drop of each of the seven masters of compartments (UML Class's five, `class`, `interface`, `enumeration`, `data-type` and `object`, and Crow's
/// Foot's `entity` and `entity-with-keys`) at 1:1, 1:20 and 1:100 (200 rows to the inch): the lowest ink of the last line is 12 to 18 rows (0.06 to 0.09 inch, the margin and the line's own air) from the bottom edge
/// beyond the range of eight, the same at 1:20 and at 1:100. **What changes with the scale is the least height of a compartment**, which is a number in the master's formula (0.4 inch for the
/// class) and so a constant that a drop leaves alone beyond the range (DROPSCALE R15): at 1:1 it holds the last line 0.2 inch off the bottom edge (37 rows), and at 1:20 and 1:100 it is
/// 0.02 and 0.004 inch on paper and holds nothing, so each compartment is as tall as its text and the class is 0.85 inch tall on paper, not the master's 1.2 (Crow's Foot's entity 0.59, not 1.2).
/// The documented remedy is a master whose formula names `DropOnPageScale`, which the owner ruled for the least height and made: the shape is
/// the master's height on paper at every scale now, and the margin of the last line is what this test holds besides.
#[test]
fn the_last_line_of_a_compartment_keeps_its_margin_at_a_scale_beyond_the_range_of_eight() {
    /// The least gap under the last line, in rows of 1/200 inch: 0.05 inch, a little under the 4 points of the margin (11 rows) so that the face the machine draws with does not matter.
    const LEAST_GAP: usize = 10;
    // Class, Interface and Enumeration are lists now, whose items are shapes of their own: the masters of compartments left are these.
    let masters = [
        ("uml-class", "uml-class.data-type"),
        ("uml-class", "uml-class.object"),
        ("crows-foot", "crows-foot.entity"),
        ("crows-foot", "crows-foot.entity-with-keys"),
    ];
    for (stencil, master) in masters {
        let (whole, whole_heights, whole_gap) = compartments_at_scale(stencil, master, (1.0, 1.0));
        let (twenty, twenty_heights, twenty_gap) = compartments_at_scale(stencil, master, (1.0, 20.0));
        let (hundred, hundred_heights, hundred_gap) = compartments_at_scale(stencil, master, (1.0, 100.0));
        for (what, gap) in [("1:1", whole_gap), ("1:20", twenty_gap), ("1:100", hundred_gap)] {
            assert!(
                gap >= LEAST_GAP,
                "{master} at {what}: the last line is {gap} rows from the bottom edge, and keeps its margin of 4 points (11 rows)"
            );
        }
        // Beyond the range every length of the text, the margins included, is a length on paper: nothing of the compartments changes between 1:20 and 1:100.
        assert!(
            twenty_heights.iter().zip(&hundred_heights).all(|(a, b)| (a - b).abs() < 1e-6) && twenty_gap.abs_diff(hundred_gap) <= 1,
            "{master}: the compartments are as tall on paper at 1:20 as at 1:100 ({twenty_heights:?}, {hundred_heights:?}) and the gap is the same ({twenty_gap}, {hundred_gap})"
        );
        // The least height is scaled: at 1:1 it holds every compartment at least as tall as it says, and beyond the range it is the master's on
        // paper too, so the shape is the master's height on paper at 1:20 and 1:100 as at 1:1, with the margin of its last line kept (the gaps above).
        assert!(whole_heights.iter().all(|h| h + 1e-9 >= 0.26), "{master} at 1:1: {whole_heights:?}");
        assert!(
            (twenty - whole).abs() < 1e-6 && (hundred - whole).abs() < 1e-6,
            "{master}: beyond the range the shape is the master's height on paper ({whole} inch at 1:1, {twenty} at 1:20, {hundred} at 1:100)"
        );
    }
}

// ---- the classifiers as lists --------------------

/// A millimetre in inches.
const MM: f64 = 1.0 / 25.4;

/// The one-shape Class (`BaseID` ordinal 1), saved by the build before the lists (`tests/it/uml_lists/b06-one-shape-class-steps.jsonl`).
const ONE_SHAPE_CLASS: &[u8] = include_bytes!("../../../tests/it/uml_lists/b06-one-shape-class.diacraft");
/// A drawing saved on the base, whose Class is the group of compartments 0.2.5 shipped.
const COMPARTMENTS: &[u8] = include_bytes!("../../../tests/it/software_notation/old-masters.diacraft");

const OLD_CLASS_BASE: &str = "{D1AC0009-0000-4000-8000-000000000001}";

fn metric() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

fn top_ids(doc: &Document) -> Vec<u32> {
    doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn shape_of(doc: &Document, id: u32) -> diacraft_doc::Shape {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    (**doc.shape(&at).unwrap()).clone()
}

fn parts_of(doc: &Document, id: u32) -> Vec<u32> {
    shape_of(doc, id).children.iter().map(|child| child.id).collect()
}

/// What a cell of the shape `id` works out to now, 0 for one that is a text or missing.
fn value(doc: &Document, id: u32, addr: &CellAddr) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let mut ctx = EvalCtx::new(crate::measure::eval_options(), Budget::default());
    match diacraft_calc::evaluate(doc, &CellAddress::new(SheetRef::Shape(at), addr.clone()), &mut ctx) {
        Calc::Number(q) => q.stored,
        _ => 0.0,
    }
}

fn user(doc: &Document, id: u32, row: &str) -> f64 {
    value(doc, id, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
}

fn at_cell(doc: &Document, id: u32, cell: &str) -> f64 {
    value(doc, id, &CellAddr::direct(cell))
}

/// What a cell of the shape reads as the last recalculation left it (what the renderer draws), 0 for none.
fn held(doc: &Document, id: u32, addr: &CellAddr) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), addr);
    found.and_then(|f| f.value.cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

fn no_show(doc: &Document, id: u32) -> f64 {
    held(doc, id, &CellAddr::in_section("Geometry", Some(0), "NoShow"))
}

fn hide_text(doc: &Document, id: u32) -> f64 {
    held(doc, id, &CellAddr::direct("HideText"))
}

/// The shapes the `Relationships` of the list `id` names under code 2, in order.
fn ties(doc: &Document, id: u32) -> Vec<u32> {
    let shape = shape_of(doc, id);
    let formula = shape.sheet.cell("Relationships").and_then(|c| c.formula.text()).unwrap_or_default().to_owned();
    let Some((_, after)) = formula.split_once("DEPENDSON(2,") else { return Vec::new() };
    let list = after.split("DEPENDSON(").next().unwrap_or("");
    list.split("Sheet.").skip(1).filter_map(|part| part.split('!').next().and_then(|n| n.parse().ok())).collect()
}

fn master_name_of(doc: &Document, id: u32) -> String {
    let master = shape_of(doc, id).master.unwrap();
    doc.master(master).and_then(|m| m.name_u.as_deref().map(str::to_owned)).unwrap_or_default()
}

fn base_of(doc: &Document, id: u32) -> String {
    let master = shape_of(doc, id).master.unwrap();
    doc.master(master).and_then(|m| m.raw.get("BaseID").map(str::to_owned)).unwrap_or_default()
}

fn drop_mm(s: &mut Session, master: &str) -> u32 {
    drop_at(s, master, 4.0, 6.0)
}

fn undo_len(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The top edge of a top-level upright shape, whatever its local pin (a classifier's is its bottom left corner, an item's its middle).
fn top_edge(doc: &Document, id: u32) -> f64 {
    at_cell(doc, id, "PinY") - at_cell(doc, id, "LocPinY") + at_cell(doc, id, "Height")
}

fn left_edge(doc: &Document, id: u32) -> f64 {
    at_cell(doc, id, "PinX") - at_cell(doc, id, "LocPinX")
}

#[test]
fn uc_v5_a_dropped_class_is_a_group_of_four_locked_parts_and_three_free_items() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let doc = s.document().unwrap();
    assert_eq!(class, 1, "the group takes the first ID");
    assert_eq!(parts_of(doc, class), [2, 3, 4, 5], "its four parts next");
    assert_eq!(top_ids(doc), [1, 6, 7, 8], "then Member, Separator, Member as top-level shapes");
    for part in parts_of(doc, class) {
        assert_eq!(at_cell(doc, part, "LockDelete"), 1.0, "part {part}");
    }
    for top in [1, 6, 7, 8] {
        assert_eq!(at_cell(doc, top, "LockDelete"), 0.0, "shape {top}");
    }
    assert_eq!([6, 7, 8].map(|id| master_name_of(doc, id)), ["Member", "Separator", "Member"]);
    assert_eq!(ties(doc, class), [6, 7, 8], "the list names its items in order");
    assert_eq!(crate::draw::container::list_kind(doc, 1, class).unwrap(), Some(crate::draw::container::ListKind::Classifier));
}

#[test]
fn uc_v6_the_parts_of_a_class_and_an_interface_are_the_outline_the_band_the_keyword_and_the_parameter_box() {
    for (master, name, header, keyword, shown) in [
        ("uml-class.class", "ClassName", 11.0785, "\u{ab}Stereotype\u{bb}", false),
        ("uml-class.interface", "InterfaceName", 15.1368, "\u{ab}Interface\u{bb}", true),
        ("uml-class.enumeration", "EnumName", 15.1368, "\u{ab}Enumeration\u{bb}", true),
    ] {
        let mut s = metric();
        let id = drop_mm(&mut s, master);
        let doc = s.document().unwrap();
        let [outline, band, key, param] = <[u32; 4]>::try_from(parts_of(doc, id)).unwrap();
        let (width, height) = (at_cell(doc, id, "Width"), at_cell(doc, id, "Height"));
        assert!(near(width, 65.0 * MM), "{master}: 65 mm wide, {width}");
        assert!(near(at_cell(doc, outline, "Width"), width) && near(at_cell(doc, outline, "Height"), height), "{master}: the outline is the box");
        assert!(near(at_cell(doc, band, "Height"), header * MM), "{master}: the header band, {}", at_cell(doc, band, "Height") / MM);
        assert!(near(at_cell(doc, band, "Width"), width), "{master}: as wide as the class");
        // The band hangs from the top edge by its local pin at its top middle.
        assert!(
            near(at_cell(doc, band, "PinY"), height) && near(at_cell(doc, band, "LocPinY"), at_cell(doc, band, "Height")),
            "{master}: at the top"
        );
        assert!(near(at_cell(doc, key, "Height"), 5.6457 * MM) && near(at_cell(doc, key, "PinY") + 5.6457 * MM / 2.0, height), "{master}: keyword");
        assert_eq!(text_of(doc, key), keyword, "{master}");
        assert_eq!(no_show(doc, key), if shown { 0.0 } else { 1.0 }, "{master}: the keyword's geometry");
        assert_eq!(hide_text(doc, key), if shown { 0.0 } else { 1.0 }, "{master}: the keyword's text");
        assert!(near(at_cell(doc, param, "Width"), 0.0) && near(at_cell(doc, param, "Height"), 0.0), "{master}: the parameter box has no size");
        // Hidden, it stands on the top edge 3 mm in from the right edge, its pin its own corner. Its corners are square, and its `User.Rounding` stays 3 mm.
        assert!(near(at_cell(doc, param, "PinX"), width - 3.0 * MM) && near(at_cell(doc, param, "PinY"), height), "{master}: the box's pin");
        assert!(near(at_cell(doc, param, "LocPinX"), 0.0) && near(at_cell(doc, param, "LocPinY"), 0.0), "{master}: at its own corner");
        assert!(near(user(doc, param, "Rounding"), 3.0 * MM) && near(at_cell(doc, param, "Rounding"), 0.0), "{master}: 3 mm, square");
        assert!(near(user(doc, id, "WidthMin"), 25.6496 * MM), "{master}: the least width, {} mm", user(doc, id, "WidthMin") / MM);
        assert_eq!(text_of(doc, id), name, "{master}: the name is the group's own text");
        assert!(near(user(doc, id, "HdrHgt"), header * MM), "{master}");
        assert!(near(user(doc, id, "TextOffset"), if shown { 5.6457 * MM } else { 0.0 }), "{master}");
        // The name's block is the header under the keyword line (M6).
        let (bottom, tall) = (at_cell(doc, id, "TxtPinY") - at_cell(doc, id, "TxtLocPinY"), at_cell(doc, id, "TxtHeight"));
        assert!(near(bottom, height - header * MM), "{master}: the name's block ends at the header's foot");
        assert!(near(bottom + tall, height - user(doc, id, "TextOffset")), "{master}: and starts under the keyword line");
    }
}

#[test]
fn uc_v7_show_stereotype_turns_the_keyword_the_header_and_the_tick_over_and_back() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let key = parts_of(s.document().unwrap(), class)[2];
    let tick = |doc: &Document| held(doc, class, &CellAddr::in_row("Actions", None, RowKey::name("Row_2"), "Checked"));
    for on in [true, false] {
        run(&mut s, "shape.run_action", json!({"id": class, "page": 1, "row": "Row_2"}));
        let doc = s.document().unwrap();
        assert_eq!(held(doc, class, &CellAddr::in_row("User", None, RowKey::name("StereoType"), "Value")), f64::from(u8::from(on)));
        assert!(near(user(doc, class, "HdrHgt"), if on { 15.1368 * MM } else { 11.0785 * MM }));
        assert!(near(user(doc, class, "TextOffset"), if on { 5.6457 * MM } else { 0.0 }));
        assert_eq!(no_show(doc, key), f64::from(u8::from(!on)));
        assert_eq!(hide_text(doc, key), f64::from(u8::from(!on)));
        assert_eq!(text_of(doc, key), "\u{ab}Stereotype\u{bb}");
        assert_eq!(tick(doc), f64::from(u8::from(on)), "the item is checked while it shows");
    }
}

// ---- Show Template Parameter --------------------------------------------------------------------
//
// The box is sized by its text, so no test pins an absolute text height or width: the face on the machine decides them. The reference's measured values (census answer)
// are in the comments. On beast the same box is 5.6457 mm tall and 19.3864 mm wide, and the header and the heights below are the reference's.

/// The keyword line hidden, and shown: `User.HdrHgt` while the box is hidden, in millimetres.
const HIDDEN_BASE: f64 = 11.0785;
const SHOWN_BASE: f64 = 15.1368;
/// What the three items and the two margins add to the header: 1 + (6.35 + 1 + 6.35) + 1 mm.
const BELOW_HEADER: f64 = 15.7;
/// The box's least width and height, and the step in from the right edge, in millimetres ((c)).
const LEAST_WIDTH: f64 = 12.0;
const LEAST_HEIGHT: f64 = 3.0;
const STEP_IN: f64 = 3.0;

/// What `formula` works out to on the shape `id`, now, with the program's own measure.
fn measured(doc: &Document, id: u32, formula: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let done = diacraft_calc::evaluate_text_with(doc, &SheetRef::Shape(at), None, formula, &crate::measure::eval_options(), &Budget::default());
    match done.result {
        diacraft_calc::EvalResult::Value(Calc::Number(q)) => q.stored,
        other => panic!("{formula} on shape {id}: {other:?}"),
    }
}

/// A cell of a shape is `want` inches, both as it works out now and as the last recalculation left it (what is drawn).
fn assert_cell(what: &str, doc: &Document, id: u32, addr: &CellAddr, want: f64) {
    let (live, drawn) = (value(doc, id, addr), held(doc, id, addr));
    assert!(
        (live - want).abs() < 1e-6 && (drawn - want).abs() < 1e-6,
        "{what}: {} mm now and {} mm drawn, want {} mm",
        live / MM,
        drawn / MM,
        want / MM
    );
}

fn direct_cell(name: &str) -> CellAddr {
    CellAddr::direct(name)
}

fn user_row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// The cells the box's size hangs on, with the box shown, for a drop factor of `factor`: its size is its text's (at least 12 x 3 mm), its local pin is its middle, its pin is on the classifier's top
/// edge with its right edge 3 mm in, and the header is `base` plus half the box's height. → (width, height) of the box.
fn assert_shown_box(what: &str, doc: &Document, id: u32, base: f64, factor: f64) -> (f64, f64) {
    let [_, band, _, param] = <[u32; 4]>::try_from(parts_of(doc, id)).unwrap();
    let (width, height) = (at_cell(doc, param, "Width"), at_cell(doc, param, "Height"));
    let least = |mm: f64| mm * MM * factor;
    assert_cell(&format!("{what}: Width"), doc, param, &direct_cell("Width"), least(LEAST_WIDTH).max(measured(doc, param, "TEXTWIDTH(TheText)")));
    assert_cell(
        &format!("{what}: Height"),
        doc,
        param,
        &direct_cell("Height"),
        least(LEAST_HEIGHT).max(measured(doc, param, "TEXTHEIGHT(TheText,Width)")),
    );
    assert_cell(&format!("{what}: LocPinX"), doc, param, &direct_cell("LocPinX"), width / 2.0);
    assert_cell(&format!("{what}: LocPinY"), doc, param, &direct_cell("LocPinY"), height / 2.0);
    let (wide, tall) = (at_cell(doc, id, "Width"), at_cell(doc, id, "Height"));
    assert_cell(&format!("{what}: PinY"), doc, param, &direct_cell("PinY"), tall);
    assert_cell(&format!("{what}: PinX"), doc, param, &direct_cell("PinX"), wide - width / 2.0 - least(STEP_IN));
    assert_cell(&format!("{what}: TemplateParmHgt"), doc, id, &user_row("TemplateParmHgt"), height);
    assert_cell(&format!("{what}: HdrHgt"), doc, id, &user_row("HdrHgt"), least(base) + height / 2.0);
    assert_cell(&format!("{what}: the header band"), doc, band, &direct_cell("Height"), least(base) + height / 2.0);
    (width, height)
}

/// The classifier is as tall as its header `header_mm` and `BELOW_HEADER` make it, its top edge is `top`, and its first item stands a margin under the header.
fn assert_heights(what: &str, doc: &Document, id: u32, top: f64, header_in: f64) {
    let items = ties(doc, id);
    assert!((at_cell(doc, id, "Height") - header_in - BELOW_HEADER * MM).abs() < 1e-6, "{what}: {} mm tall", at_cell(doc, id, "Height") / MM);
    assert!((top_edge(doc, id) - top).abs() < 1e-6, "{what}: the top edge stays");
    assert!(
        (top - top_edge(doc, items[0]) - header_in - MM).abs() < 1e-6,
        "{what}: the first item {} mm under the top",
        (top - top_edge(doc, items[0])) / MM
    );
}

fn toggle(s: &mut Session, id: u32, row: &str) {
    run(s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
}

fn set_words(s: &mut Session, id: u32, text: &str) {
    run(s, "shape.set_text", json!({"id": id, "page": 1, "text": text}));
}

#[test]
fn uc_v8_show_template_parameter_shows_the_box_its_text_needs_and_the_header_grows_by_half_of_it() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let (key, param) = {
        let parts = parts_of(s.document().unwrap(), class);
        (parts[2], parts[3])
    };
    let items = ties(s.document().unwrap(), class);
    let doc = s.document().unwrap();
    let (top, member_pin) = (top_edge(doc, class), at_cell(doc, items[0], "PinY"));
    assert_cell("hidden: TemplateParmHgt", doc, class, &user_row("TemplateParmHgt"), 0.0);
    assert_cell("hidden: HdrHgt", doc, class, &user_row("HdrHgt"), HIDDEN_BASE * MM);
    let before = undo_len(&s);
    toggle(&mut s, class, "Row_1");
    assert_eq!(undo_len(&s), before + 1, "one undo step");
    let doc = s.document().unwrap();
    assert_eq!(held(doc, class, &user_row("TemplateParm")), 1.0);
    assert_eq!(text_of(doc, param), "parameter");
    assert_eq!((no_show(doc, param), hide_text(doc, param)), (0.0, 0.0));
    // The box's margins: 2 pt at top and bottom (our reading) and 4 pt at the sides, as built. The keyword line keeps none above and below.
    for (name, points) in [("TopMargin", 2.0), ("BottomMargin", 2.0), ("LeftMargin", 4.0), ("RightMargin", 4.0)] {
        assert_cell(name, doc, param, &direct_cell(name), points / 72.0);
    }
    assert_eq!((at_cell(doc, key, "TopMargin"), at_cell(doc, key, "BottomMargin")), (0.0, 0.0), "the keyword line's margins are as they were");
    // The reference: 18.8244 x 5.6457 mm, its pin at 52.5878 mm, `User.HdrHgt` 13.9014 mm, the Class 29.6014 mm and the first Member 2.8229 mm lower.
    let (width, height) = assert_shown_box("shown", doc, class, HIDDEN_BASE, 1.0);
    assert!(width > LEAST_WIDTH * MM && height > LEAST_HEIGHT * MM, "its text sets its size, not the least: {} x {} mm", width / MM, height / MM);
    assert_heights("shown", doc, class, top, HIDDEN_BASE * MM + height / 2.0);
    assert!((member_pin - at_cell(doc, items[0], "PinY") - height / 2.0).abs() < 1e-6, "the first Member is lower by half the box");
    // A longer parameter (the reference: 25.9315 mm wide): wider, its right edge 3 mm in still, and nothing else changes.
    let (class_height, header) = (at_cell(doc, class, "Height"), user(doc, class, "HdrHgt"));
    set_words(&mut s, param, "T, U, Key, Value");
    let doc = s.document().unwrap();
    let (longer, tall) = assert_shown_box("longer", doc, class, HIDDEN_BASE, 1.0);
    assert!(longer > width, "{} mm", longer / MM);
    assert!((tall - height).abs() < 1e-6, "one line as before: {} mm", tall / MM);
    assert!((at_cell(doc, param, "PinX") + longer / 2.0 - (at_cell(doc, class, "Width") - STEP_IN * MM)).abs() < 1e-6, "its right edge is kept");
    assert!(
        (at_cell(doc, class, "Height") - class_height).abs() < 1e-6 && (user(doc, class, "HdrHgt") - header).abs() < 1e-6,
        "the Class is unchanged"
    );
    // The keyword line on as well: the two add (the reference's header 17.9596 mm and the Class 33.6596 mm).
    toggle(&mut s, class, "Row_2");
    let doc = s.document().unwrap();
    let (_, both) = assert_shown_box("both lines", doc, class, SHOWN_BASE, 1.0);
    assert_heights("both lines", doc, class, top, SHOWN_BASE * MM + both / 2.0);
    assert!((at_cell(doc, class, "Height") - class_height - (SHOWN_BASE - HIDDEN_BASE) * MM).abs() < 1e-6, "4.0583 mm taller");
    // Both off: the drop's values, the box 0 x 0 at 62 mm across on the top edge.
    toggle(&mut s, class, "Row_1");
    toggle(&mut s, class, "Row_2");
    let doc = s.document().unwrap();
    let (wide, tall) = (at_cell(doc, class, "Width"), at_cell(doc, class, "Height"));
    for (name, want) in [("Width", 0.0), ("Height", 0.0), ("LocPinX", 0.0), ("LocPinY", 0.0), ("PinX", wide - STEP_IN * MM), ("PinY", tall)] {
        assert_cell(&format!("hidden again: {name}"), doc, param, &direct_cell(name), want);
    }
    assert_cell("hidden again: TemplateParmHgt", doc, class, &user_row("TemplateParmHgt"), 0.0);
    assert_cell("hidden again: HdrHgt", doc, class, &user_row("HdrHgt"), HIDDEN_BASE * MM);
    assert!((tall - 26.7785 * MM).abs() < 1e-6, "{}", tall / MM);
    assert_heights("hidden again", doc, class, top, HIDDEN_BASE * MM);
    assert!((at_cell(doc, items[0], "PinY") - member_pin).abs() < 1e-6);
}

#[test]
fn uc_v8_one_undo_gives_back_every_value_of_show_template_parameter_and_redo_makes_it_again() {
    for master in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"] {
        let mut s = metric();
        let id = drop_mm(&mut s, master);
        let before = s.document().unwrap().pages.clone();
        let steps = undo_len(&s);
        toggle(&mut s, id, "Row_1");
        let shown = s.document().unwrap().pages.clone();
        assert_ne!(shown, before, "{master}: something changed");
        assert_eq!(undo_len(&s), steps + 1, "{master}: one step");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(s.document().unwrap().pages, before, "{master}: undo");
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(s.document().unwrap().pages, shown, "{master}: redo");
    }
}

#[test]
fn uc_v8_show_template_parameter_on_an_interface_and_an_enumeration_adds_to_the_keyword_line() {
    // The reference: `User.HdrHgt` 17.9596 mm and 33.6596 mm tall shown, 15.1368 and 30.8368 hidden, for both.
    for master in ["uml-class.interface", "uml-class.enumeration"] {
        let mut s = metric();
        let id = drop_mm(&mut s, master);
        let param = parts_of(s.document().unwrap(), id)[3];
        let top = top_edge(s.document().unwrap(), id);
        toggle(&mut s, id, "Row_1");
        let doc = s.document().unwrap();
        let (_, height) = assert_shown_box(master, doc, id, SHOWN_BASE, 1.0);
        assert_heights(master, doc, id, top, SHOWN_BASE * MM + height / 2.0);
        assert_eq!(text_of(doc, param), "parameter", "{master}");
        assert!((at_cell(doc, id, "Height") - 30.8368 * MM - height / 2.0).abs() < 1e-6, "{master}: {} mm", at_cell(doc, id, "Height") / MM);
        toggle(&mut s, id, "Row_1");
        let doc = s.document().unwrap();
        assert_cell(&format!("{master}: hidden"), doc, id, &user_row("HdrHgt"), SHOWN_BASE * MM);
        assert_heights(&format!("{master}: hidden"), doc, id, top, SHOWN_BASE * MM);
    }
}

/// **The reference's formula chain, not a measured case** ((c): a text that wraps or holds a line break was not read): the box is as tall as its text, the header grows by half of that and the
/// items follow, in the text edit's one undo step.
#[test]
fn uc_r26_a_parameter_of_two_lines_grows_the_box_and_half_of_that_grows_the_header_and_moves_the_items() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let param = parts_of(s.document().unwrap(), class)[3];
    toggle(&mut s, class, "Row_1");
    let doc = s.document().unwrap();
    let top = top_edge(doc, class);
    let (_, one) = assert_shown_box("one line", doc, class, HIDDEN_BASE, 1.0);
    let (pages, steps) = (doc.pages.clone(), undo_len(&s));
    set_words(&mut s, param, "parameter\nValue");
    assert_eq!(undo_len(&s), steps + 1, "the text edit's one step");
    let doc = s.document().unwrap();
    let (_, two) = assert_shown_box("two lines", doc, class, HIDDEN_BASE, 1.0);
    assert!(two > one, "{} mm", two / MM);
    assert_heights("two lines", doc, class, top, HIDDEN_BASE * MM + two / 2.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().unwrap().pages, pages);
}

#[test]
fn uc_r26_a_box_whose_words_need_less_keeps_its_least_width_and_height() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let param = parts_of(s.document().unwrap(), class)[3];
    toggle(&mut s, class, "Row_1");
    set_words(&mut s, param, "T");
    run(&mut s, "sheet.set_cell", json!({"id": param, "page": 1, "cell": "Char.Size", "formula": "1 pt"}));
    let doc = s.document().unwrap();
    let (width, height) = assert_shown_box("a tiny T", doc, class, HIDDEN_BASE, 1.0);
    assert!((width - LEAST_WIDTH * MM).abs() < 1e-6 && (height - LEAST_HEIGHT * MM).abs() < 1e-6, "{} x {} mm", width / MM, height / MM);
}

#[test]
fn uc_r26_beyond_the_range_of_the_drawing_scale_the_least_sizes_and_the_step_in_follow_the_drop_factor() {
    let mut s = blank();
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    let class = drop_at(&mut s, "uml-class.class", 5.5, 4.25);
    toggle(&mut s, class, "Row_1");
    let (width, height) = assert_shown_box("1:100", s.document().unwrap(), class, HIDDEN_BASE, 100.0);
    let one_to_one = {
        let mut s = metric();
        let class = drop_mm(&mut s, "uml-class.class");
        toggle(&mut s, class, "Row_1");
        assert_shown_box("1:1", s.document().unwrap(), class, HIDDEN_BASE, 1.0)
    };
    assert!(
        (width / 100.0 - one_to_one.0).abs() < 1e-4 && (height / 100.0 - one_to_one.1).abs() < 1e-4,
        "the same box on paper: {width} x {height} at 1:100, {one_to_one:?} at 1:1"
    );
}

/// Whether the shape `id` holds the `User` row `row`, its own or its master's.
fn has_user(doc: &Document, id: u32, row: &str) -> bool {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::in_row("User", None, RowKey::name(row), "Value"));
    found.is_some_and(|f| f.formula.source != Source::Default)
}

#[test]
fn uc_r23_each_part_holds_its_own_user_rows_and_follows_the_group_with_those_the_group_holds() {
    // The rows the reference's parts hold and whose values were read; `UmlRole` and the header's `msvStructureType` were not read, so they are left out.
    let rows: [&[&str]; 4] = [
        &["HdrHgt", "DOPS", "EmblOffset", "Spacer"],
        &["StereoType", "StereoTypeHgt", "TemplateParm", "TemplateParmHgt", "UsableHgt", "EmblOffset", "Spacer"],
        &["TemplateParm", "TemplateParmHgt"],
        &["DOPS", "Rounding", "TemplateParm"],
    ];
    let every = [
        "HdrHgt",
        "DOPS",
        "EmblOffset",
        "Spacer",
        "StereoType",
        "StereoTypeHgt",
        "TemplateParm",
        "TemplateParmHgt",
        "UsableHgt",
        "Rounding",
        "UmlRole",
        "msvStructureType",
    ];
    for master in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"] {
        let mut s = metric();
        let id = drop_mm(&mut s, master);
        let parts = parts_of(s.document().unwrap(), id);
        for (part, want) in parts.iter().zip(rows) {
            for row in every {
                assert_eq!(has_user(s.document().unwrap(), *part, row), want.contains(&row), "{master}: part {part} {row}");
            }
        }
        // Show Template Parameter, then the keyword line: the parts read what the group reads.
        for row in ["Row_1", "Row_2"] {
            run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
        }
        let doc = s.document().unwrap();
        let [outline, band, key, param] = <[u32; 4]>::try_from(parts.clone()).unwrap();
        for (part, row) in [
            (outline, "HdrHgt"),
            (band, "StereoType"),
            (band, "StereoTypeHgt"),
            (band, "TemplateParm"),
            (band, "TemplateParmHgt"),
            (key, "TemplateParm"),
            (key, "TemplateParmHgt"),
            (param, "TemplateParm"),
        ] {
            assert!(
                near(user(doc, part, row), user(doc, id, row)),
                "{master}: part {part} {row}: {} for {}",
                user(doc, part, row),
                user(doc, id, row)
            );
        }
        assert!(near(user(doc, band, "UsableHgt"), user(doc, id, "HdrHgt")), "{master}: the usable height is the header's");
        for (part, row, value) in [
            (outline, "DOPS", 1.0),
            (outline, "EmblOffset", 0.0),
            (outline, "Spacer", 0.0),
            (band, "EmblOffset", 0.0),
            (band, "Spacer", 0.0),
            (param, "DOPS", 1.0),
        ] {
            assert!(near(user(doc, part, row), value), "{master}: part {part} {row}: {}", user(doc, part, row));
        }
    }
}

/// The locks a shape may hold.
const LOCKS: [&str; 22] = [
    "LockWidth",
    "LockHeight",
    "LockMoveX",
    "LockMoveY",
    "LockAspect",
    "LockDelete",
    "LockBegin",
    "LockEnd",
    "LockRotate",
    "LockCrop",
    "LockVtxEdit",
    "LockTextEdit",
    "LockFormat",
    "LockGroup",
    "LockCalcWH",
    "LockSelect",
    "LockCustProp",
    "LockFromGroupFormat",
    "LockThemeColors",
    "LockThemeEffects",
    "LockThemeIndex",
    "LockReplace",
];

#[test]
fn uc_r23_each_part_holds_the_locks_the_reference_has_and_the_class_still_moves_and_takes_its_name() {
    // Every part `LockDelete`; the outline, the keyword line and the box also hold their place and their angle; the header band also its size and its words.
    let kept = ["LockDelete", "LockMoveX", "LockMoveY", "LockRotate"];
    let band = ["LockDelete", "LockWidth", "LockHeight", "LockMoveX", "LockMoveY", "LockRotate", "LockTextEdit"];
    for master in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"] {
        let mut s = metric();
        let id = drop_mm(&mut s, master);
        let doc = s.document().unwrap();
        let parts = parts_of(doc, id);
        for (part, want) in parts.iter().zip([&kept[..], &band[..], &kept[..], &kept[..]]) {
            for lock in LOCKS {
                assert_eq!(at_cell(doc, *part, lock), f64::from(u8::from(want.contains(&lock))), "{master}: part {part} {lock}");
            }
        }
        // A part's locks hold the part alone: the classifier moves as one, and typing on it names it.
        let (pin, part_pin) = (at_cell(doc, id, "PinX"), at_cell(doc, parts[0], "PinX"));
        run(&mut s, "shape.move", json!({"ids": [id], "dx": 1.0, "dy": 0.0}));
        let doc = s.document().unwrap();
        assert!(near(at_cell(doc, id, "PinX"), pin + 1.0) && near(at_cell(doc, parts[0], "PinX"), part_pin), "{master}: moved as one");
        run(&mut s, "shape.set_text", json!({"id": id, "page": 1, "text": "Order"}));
        assert_eq!(text_of(s.document().unwrap(), id), "Order", "{master}");
    }
}

#[test]
fn uc_v9_a_program_drop_of_each_classifier_makes_its_items_and_one_undo_takes_all_eight_away() {
    for master in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"] {
        let mut s = metric();
        let before = s.document().unwrap().clone();
        let answer = run(&mut s, "shape.drop", json!({"stencil": "uml-class", "master": master, "x": 4.0, "y": 6.0, "page": 1}));
        let id = id_of(&answer);
        assert!(answer.get("notes").is_none(), "{master}: a drop says nothing of its items: {answer}");
        assert_eq!(undo_len(&s), 1, "{master}: one undo step");
        let doc = s.document().unwrap();
        let items: Vec<u32> = ties(doc, id);
        assert_eq!(items.len(), 3, "{master}");
        assert_eq!(top_ids(doc).len(), 4, "{master}");
        assert_eq!(parts_of(doc, id).len(), 4, "{master}");
        assert_eq!(
            items.iter().map(|i| text_of(doc, *i)).collect::<Vec<_>>(),
            ["-memberName", "", "-memberName"],
            "{master}: the words of the items"
        );
        let after = doc.clone();
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(s.document().unwrap().pages, before.pages, "{master}: one Undo takes all eight shapes away");
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(s.document().unwrap().pages, after.pages, "{master}: redo");
    }
}

#[test]
fn uc_v10_the_actions_and_the_resize_list_handle_are_the_groups() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let actions = run(&mut s, "shape.actions", json!({"id": class, "page": 1}));
    let labels: Vec<&str> = actions["items"].as_array().unwrap().iter().filter_map(|a| a["label"].as_str()).collect();
    assert_eq!(labels, ["Show Template Parameter", "Show Stereotype"], "{actions}");
    for master in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"] {
        let mut s = metric();
        let id = drop_mm(&mut s, master);
        let controls = run(&mut s, "shape.controls", json!({"id": id, "page": 1}));
        let rows: Vec<&str> = controls["handles"].as_array().unwrap().iter().filter_map(|c| c["row"].as_str()).collect();
        assert_eq!(rows, ["Row_1"], "{master}: {controls}");
        // The reference's tip (M8).
        assert_eq!(controls["handles"][0]["tip"], "Resize List", "{master}: {controls}");
    }
}

#[test]
fn cls_v2_a_class_is_as_tall_as_its_header_margins_and_items_and_each_item_takes_its_inside() {
    for (master, height) in [("uml-class.class", 26.78), ("uml-class.interface", 30.84), ("uml-class.enumeration", 30.84)] {
        let mut s = metric();
        let id = drop_mm(&mut s, master);
        let doc = s.document().unwrap();
        // 0.002 mm for the Class; the Interface's and Enumeration's 30.8368 mm is the observed 30.84 within 0.004.
        assert!((at_cell(doc, id, "Height") / MM - height).abs() < 0.004, "{master}: {} mm", at_cell(doc, id, "Height") / MM);
        let items = ties(doc, id);
        let header = user(doc, id, "HdrHgt") / MM;
        let mut top = top_edge(doc, id) - (header + 1.0) * MM;
        let tall = [6.35, 1.0, 6.35];
        for (item, tall) in items.iter().zip(tall) {
            assert!((top_edge(doc, *item) - top).abs() < 1e-6, "{master}: item {item} stands under the one before, {} {}", top_edge(doc, *item), top);
            assert!((at_cell(doc, *item, "Height") - tall * MM).abs() < 1e-6, "{master}: item {item} is {tall} mm tall");
            assert!((at_cell(doc, *item, "Width") - 63.0 * MM).abs() < 1e-6, "{master}: item {item} is 63 mm wide");
            assert!((left_edge(doc, *item) - left_edge(doc, id) - MM).abs() < 1e-6, "{master}: item {item} is 1 mm in");
            top -= tall * MM;
        }
        assert!((top - MM - (top_edge(doc, id) - at_cell(doc, id, "Height"))).abs() < 1e-6, "{master}: a margin under the last item");
    }
}

#[test]
fn a_member_is_as_tall_as_its_text_needs_and_at_least_635_and_a_separator_is_a_millimetre() {
    let mut s = metric();
    let member = drop_mm(&mut s, "uml-class.member");
    let separator = drop_at(&mut s, "uml-class.separator", 4.0, 5.0);
    let height = |s: &Session| at_cell(s.document().unwrap(), member, "Height");
    assert!(near(height(&s), 6.35 * MM), "one line: {} mm", height(&s) / MM);
    assert!(near(at_cell(s.document().unwrap(), separator, "Height"), MM));
    assert!(near(at_cell(s.document().unwrap(), member, "Width"), 48.0 * MM));
    run(&mut s, "shape.set_text", json!({"id": member, "page": 1, "text": "-one\n-two\n-three"}));
    let three = height(&s);
    assert!(three > 10.0 * MM, "three lines of 10 pt are taller than one: {} mm", three / MM);
    run(&mut s, "shape.set_text", json!({"id": member, "page": 1, "text": "-one"}));
    assert!(near(height(&s), 6.35 * MM));
}

/// The drag keeps the left edge where it is whatever `LocPinX` is. A ShapeSheet edit may make it a length of its own, or a formula that does not keep its share of the width.
#[test]
fn the_resize_list_handle_keeps_the_left_edge_of_a_class_whose_local_pin_does_not_keep_its_share_of_the_width() {
    for formula in ["10 mm", "Width-30 mm"] {
        let mut s = metric();
        let class = drop_mm(&mut s, "uml-class.class");
        run(&mut s, "sheet.set_cell", json!({"id": class, "page": 1, "cell": "LocPinX", "formula": formula}));
        let left = |doc: &Document| at_cell(doc, class, "PinX") - at_cell(doc, class, "LocPinX");
        let was = left(s.document().unwrap());
        run(&mut s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": 20.0 * MM, "dy": 0.0}));
        let doc = s.document().unwrap();
        assert!((at_cell(doc, class, "Width") - 85.0 * MM).abs() < 1e-6, "{formula}: {} mm", at_cell(doc, class, "Width") / MM);
        assert!((left(doc) - was).abs() < 1e-6, "{formula}: the left edge moved by {} mm", (left(doc) - was) / MM);
    }
}

#[test]
fn the_resize_list_handle_writes_the_width_keeps_the_left_edge_and_stops_at_the_least_width() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let left = left_edge(s.document().unwrap(), class);
    let before = undo_len(&s);
    let moved = run(&mut s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": 20.0 * MM, "dy": 0.0}));
    assert_eq!(undo_len(&s), before + 1, "one undo step: {moved}");
    let doc = s.document().unwrap();
    assert!((at_cell(doc, class, "Width") - 85.0 * MM).abs() < 1e-6, "{}", at_cell(doc, class, "Width") / MM);
    assert!((left_edge(doc, class) - left).abs() < 1e-6, "the left edge stays");
    let [outline, band, key, _] = <[u32; 4]>::try_from(parts_of(doc, class)).unwrap();
    for part in [outline, band, key] {
        assert!((at_cell(doc, part, "Width") - 85.0 * MM).abs() < 1e-6, "part {part} follows the width");
    }
    // The handle stands at the right edge again, and a long drag to the left stops at the 25 mm floor (census answer).
    run(&mut s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": -70.0 * MM, "dy": 0.0}));
    let doc = s.document().unwrap();
    assert!((at_cell(doc, class, "Width") - 25.0 * MM).abs() < 1e-6, "{}", at_cell(doc, class, "Width") / MM);
    assert!((left_edge(doc, class) - left).abs() < 1e-6);
    let handle = value(doc, class, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X"));
    assert!((handle - at_cell(doc, class, "Width")).abs() < 1e-9, "the handle follows the width");
}

#[test]
fn a_resize_list_handle_given_a_length_of_its_own_follows_the_width_again_after_a_drag() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    run(&mut s, "sheet.set_cells", json!({"writes": [{"page": 1, "id": class, "cell": "Controls.Row_1.X", "formula": "40 mm"}]}));
    run(&mut s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": 10.0 * MM, "dy": 0.0}));
    let doc = s.document().unwrap();
    assert!((at_cell(doc, class, "Width") - 50.0 * MM).abs() < 1e-6, "{}", at_cell(doc, class, "Width") / MM);
    let handle = value(doc, class, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X"));
    assert!((handle - at_cell(doc, class, "Width")).abs() < 1e-9, "the handle follows the width again: {handle}");
}

#[test]
fn a_drop_beyond_the_range_of_the_drawing_scale_gives_the_items_the_classifiers_factor() {
    let mut s = blank();
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    let id = drop_at(&mut s, "uml-class.class", 5.5, 4.25);
    let doc = s.document().unwrap();
    let paper = |inches: f64| inches / 100.0 / MM;
    assert!((paper(at_cell(doc, id, "Width")) - 65.0).abs() < 1e-3, "{}", paper(at_cell(doc, id, "Width")));
    assert!((paper(at_cell(doc, id, "Height")) - 26.7785).abs() < 1e-3, "{}", paper(at_cell(doc, id, "Height")));
    let items = ties(doc, id);
    for (item, tall) in items.iter().zip([6.35, 1.0, 6.35]) {
        assert!((paper(at_cell(doc, *item, "Width")) - 63.0).abs() < 1e-3, "{item}: {}", paper(at_cell(doc, *item, "Width")));
        assert!((paper(at_cell(doc, *item, "Height")) - tall).abs() < 1e-3, "{item}: {}", paper(at_cell(doc, *item, "Height")));
    }
}

#[test]
fn a_second_drop_uses_the_same_masters_and_two_classes_do_not_share_items() {
    let mut s = metric();
    let first = drop_mm(&mut s, "uml-class.class");
    let second = drop_at(&mut s, "uml-class.class", 8.0, 6.0);
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.len(), 3, "Class, Member and Separator once each");
    let (a, b) = (ties(doc, first), ties(doc, second));
    assert_eq!((a.len(), b.len()), (3, 3));
    assert!(a.iter().all(|id| !b.contains(id)), "{a:?} {b:?}");
}

// ---- the identity (owner ruling 2026-12-03) ----------------------------------------------------------------------------

#[test]
fn each_classifier_has_one_identity_and_the_one_of_before_the_lists_names_nothing() {
    for (id, now, was) in [("uml-class.class", 42, 1), ("uml-class.interface", 43, 2), ("uml-class.enumeration", 44, 3)] {
        let spec = crate::stencil::find_master(id).unwrap();
        let old = format!("{{D1AC0009-0000-4000-8000-{was:012X}}}");
        let new = format!("{{D1AC0009-0000-4000-8000-{now:012X}}}");
        assert_eq!(spec.guid(), new, "{id}: its own BaseID");
        // The Class has a size of each unit system, and so an identity of each; the two others have the one.
        let written = if id == "uml-class.class" {
            ["0001", "0002"].map(|units| format!("{{D1AC0009-{units}-4000-8000-{now:012X}}}")).to_vec()
        } else {
            vec![new.clone()]
        };
        assert_eq!(spec.identities(), written, "{id}");
        assert_eq!(crate::stencil::stencil_of_guid(&old), None, "{id}");
        let mut master = diacraft_doc::Master::default();
        master.raw.push("BaseID", &old);
        assert_eq!(crate::stencil::builtin_of_master(&master).map(|m| m.id), None, "{id}: an old drawing's master is foreign");
    }
    // The items keep the ordinal their descriptors declare and write a new one, as the classifiers do (their quick-style cells changed).
    for (id, declared, written) in [("uml-class.member", 16, 45), ("uml-class.separator", 17, 46)] {
        let spec = crate::stencil::find_master(id).unwrap();
        assert_eq!(spec.identity, (9, declared), "{id} keeps its declared ordinal");
        assert_eq!(spec.guid(), format!("{{D1AC0009-0000-4000-8000-{written:012X}}}"), "{id}: the BaseID it writes");
    }
    for old in [16, 17, 20, 21, 22] {
        let guid = format!("{{D1AC0009-0000-4000-8000-{old:012X}}}");
        assert_eq!(crate::stencil::stencil_of_guid(&guid), None, "ordinal {old}: an identity of before names no master");
    }
}

fn open_bytes(bytes: &[u8]) -> (Session, super::super::flowchart_tests::Dir) {
    let dir = super::super::flowchart_tests::Dir::new();
    let path = dir.path("old.diacraft");
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::new();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, dir)
}

/// The top-level shape of an old drawing whose master holds [`OLD_CLASS_BASE`].
fn old_class(doc: &Document) -> u32 {
    top_ids(doc).into_iter().find(|id| shape_of(doc, *id).master.is_some() && base_of(doc, *id) == OLD_CLASS_BASE).expect("an old Class")
}

#[test]
fn cls_v19_v26_an_old_drawing_opens_unchanged_and_a_new_drop_of_class_makes_a_list_beside_it() {
    // The first drawing's page is metric and the second's is US, so each takes the Class of its units.
    for (what, bytes, units) in [("The one shape", ONE_SHAPE_CLASS, "0002"), ("0.2.5's compartments", COMPARTMENTS, "0001")] {
        let (mut s, _dir) = open_bytes(bytes);
        let opened = s.document().unwrap().clone();
        assert_eq!(undo_len(&s), 0, "{what}: opening is no edit");
        let old = old_class(&opened);
        let (old_shape, old_master) = (shape_of(&opened, old), opened.master(shape_of(&opened, old).master.unwrap()).cloned().unwrap());
        let list = crate::draw::container::list_kind(&opened, 1, old).unwrap();
        assert_eq!(list.is_some(), what.contains("one shape"), "{what}: {list:?}");
        let made = drop_at(&mut s, "uml-class.class", 8.0, 3.0);
        let doc = s.document().unwrap();
        assert_eq!(base_of(doc, made), format!("{{D1AC0009-{units}-4000-8000-00000000002A}}"), "{what}: a new document master of ordinal 42");
        assert_ne!(shape_of(doc, made).master, shape_of(doc, old).master, "{what}");
        assert_eq!(parts_of(doc, made).len(), 4, "{what}: a group of four parts");
        assert_eq!(ties(doc, made).len(), 3, "{what}: with three items");
        assert_eq!(crate::draw::container::list_kind(doc, 1, made).unwrap(), Some(crate::draw::container::ListKind::Classifier), "{what}");
        assert_eq!(shape_of(doc, old), old_shape, "{what}: the old shape is as it was");
        assert_eq!(**doc.master(old_shape.master.unwrap()).unwrap(), *old_master, "{what}: and so is its master");
    }
}

#[test]
fn cls_v21_v22_old_classes_open_as_saved_and_a_member_over_a_compartment_class_stays_free() {
    let (s, _dir) = open_bytes(ONE_SHAPE_CLASS);
    let doc = s.document().unwrap();
    let old = old_class(doc);
    assert_eq!(crate::draw::container::list_kind(doc, 1, old).unwrap(), Some(crate::draw::container::ListKind::Classifier), "by its cells a list");
    assert!(ties(doc, old).is_empty(), "with no item");
    let (mut s, _dir) = open_bytes(COMPARTMENTS);
    let opened = s.document().unwrap().clone();
    let old = old_class(&opened);
    assert!(crate::draw::container::list_kind(&opened, 1, old).unwrap().is_none(), "no list");
    let (pin_x, pin_y) = (at_cell(&opened, old, "PinX"), at_cell(&opened, old, "PinY"));
    let member = drop_at(&mut s, "uml-class.member", pin_x, pin_y);
    let doc = s.document().unwrap();
    assert_eq!(shape_of(doc, old), shape_of(&opened, old), "the old Class is as it was");
    assert!(shape_of(doc, member).sheet.cell("Relationships").is_none(), "and the Member stands free over it");
}

#[test]
fn the_handle_of_a_one_shape_class_of_an_earlier_build_is_a_plain_control_that_leaves_its_width() {
    // Its master is foreign (no compatibility with older DiaCraft before 1.0.0, owner 2026-12-05), so no construction of the classifier's reaches it.
    let (mut s, _dir) = open_bytes(ONE_SHAPE_CLASS);
    let class = old_class(s.document().unwrap());
    let (left, width) = (left_edge(s.document().unwrap(), class), at_cell(s.document().unwrap(), class, "Width"));
    run(&mut s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": 10.0 * MM, "dy": 0.0}));
    let doc = s.document().unwrap();
    assert!((at_cell(doc, class, "Width") - width).abs() < 1e-9, "{}", at_cell(doc, class, "Width") / MM);
    assert!((left_edge(doc, class) - left).abs() < 1e-9);
}

#[test]
fn the_preview_of_a_classifier_is_what_the_drop_makes_at_one_to_one() {
    for master in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"] {
        let mut s = metric();
        let spec = crate::stencil::find_master(master).unwrap();
        let preview = crate::snap::drop_preview(s.document().unwrap(), 1, crate::snap::DropMaster::Stock(spec), (4.0, 6.0)).unwrap();
        let said = preview.points_at((4.0, 6.0));
        let id = drop_mm(&mut s, master);
        let doc = s.document().unwrap();
        assert!(near(preview.width(), at_cell(doc, id, "Width")) && near(preview.height(), at_cell(doc, id, "Height")), "{master}");
        let made: Vec<(f64, f64)> = crate::draw::connection_points(doc, 1, id).iter().map(|p| (p.x, p.y)).collect();
        assert_eq!(said.len(), made.len(), "{master}");
        assert!(said.iter().zip(&made).all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6), "{master}: {said:?} {made:?}");
    }
}

#[test]
fn within_the_range_a_class_is_as_tall_as_its_header_its_margins_and_the_items_its_words_make() {
    let mut s = blank();
    run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": 2.0}));
    let id = drop_at(&mut s, "uml-class.class", 5.5, 4.25);
    let doc = s.document().unwrap();
    let items = ties(doc, id);
    let tall: f64 = items.iter().map(|i| at_cell(doc, *i, "Height")).sum();
    let sum = user(doc, id, "HdrHgt") + user(doc, id, "msvSDContainerMargin") * 2.0 + tall;
    assert!(near(at_cell(doc, id, "Height"), sum), "{} against {sum}", at_cell(doc, id, "Height"));
    assert!(at_cell(doc, items[0], "Height") > 6.35 * MM, "a line of 10 pt is taller than 6.35 mm of drawing at 1:2");
}

#[test]
fn a_classifier_picked_from_the_autoconnect_quick_shapes_makes_its_items_as_a_drop_does() {
    let mut s = metric();
    let from = drop_at(&mut s, "uml-class.class", 2.0, 6.0);
    let before = s.document().unwrap().clone();
    let made = run(
        &mut s,
        "connector.autoconnect",
        json!({"from": from, "direction": "right", "stencil": "uml-class", "master": "uml-class.interface", "page": 1}),
    );
    assert_eq!(made["created"], true, "{made}");
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    let items = ties(doc, id);
    assert_eq!(items.iter().map(|i| master_name_of(doc, *i)).collect::<Vec<_>>(), ["Member", "Separator", "Member"]);
    for item in &items {
        assert!(near(left_edge(doc, *item), left_edge(doc, id) + MM), "item {item} stands in the new classifier");
        assert!(top_edge(doc, *item) < top_edge(doc, id), "item {item} is under the header");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().unwrap().pages, before.pages, "one Undo takes the shape, its items and the connector away");
}

#[test]
fn the_items_a_drop_makes_join_the_active_layer_as_every_new_shape_does() {
    let mut s = metric();
    let layer = run(&mut s, "layer.add", json!({"name": "Classes"}));
    run(&mut s, "layer.set", json!({"layer": layer["id"], "active": true}));
    let id = drop_mm(&mut s, "uml-class.class");
    let doc = s.document().unwrap();
    let member_of = |shape: u32| {
        let at = doc.find_shape(Owner::Page(1), shape).unwrap();
        doc.shape(&at).unwrap().sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| format!("{v:?}"))
    };
    let own = member_of(id);
    assert!(own.is_some(), "the class is on the layer: {own:?}");
    for item in ties(doc, id) {
        assert_eq!(member_of(item), own, "item {item}");
    }
}

#[test]
fn the_drag_ghost_the_answer_and_the_dropped_classifier_agree_at_1_to_1_1_to_2_and_1_to_8() {
    for drawing in [1.0, 2.0, 8.0] {
        for master in ["uml-class.class", "uml-class.interface", "uml-class.enumeration"] {
            let mut s = metric();
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": drawing}));
            let spec = crate::stencil::find_master(master).unwrap();
            let at = (4.0, 5.0);
            let preview = crate::snap::drop_preview(s.document().unwrap(), 1, crate::snap::DropMaster::Stock(spec), at).unwrap();
            let said = preview.points_at(at);
            let answer = run(&mut s, "shape.drop", json!({"stencil": "uml-class", "master": master, "x": at.0, "y": at.1, "page": 1}));
            let id = id_of(&answer);
            let doc = s.document().unwrap();
            let (width, height) = (at_cell(doc, id, "Width") / drawing, at_cell(doc, id, "Height") / drawing);
            let what = format!("{master} at 1:{drawing}");
            assert!(
                near(preview.width(), width) && near(preview.height(), height),
                "{what}: ghost {} x {}, shape {width} x {height}",
                preview.width(),
                preview.height()
            );
            let (w, h) = (answer["width"].as_f64().unwrap(), answer["height"].as_f64().unwrap());
            assert!(near(w, width) && near(h, height), "{what}: the answer {w} x {h}, the shape {width} x {height}");
            let made = crate::snap::own_points(doc, 1, &[id], (0.0, 0.0));
            assert_eq!(said.len(), made.len(), "{what}");
            assert!(said.iter().zip(&made).all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6), "{what}: {said:?} {made:?}");
            // The middle of the box is where it was let go (the pin is the box's bottom left corner).
            let (across, up) = middle_of(&s, id);
            assert!((across / drawing - at.0).abs() < 1e-6 && (up / drawing - at.1).abs() < 1e-6, "{what}: {across} {up}");
            assert!(near(at_cell(doc, id, "LocPinX"), 0.0) && near(at_cell(doc, id, "LocPinY"), 0.0), "{what}: the corner pin");
        }
    }
}

// ---- the vectors of the behaviour with DiaCraft's own masters (after the merge) -------------------------------------------

/// The ids of the items `list.info` answers, in order.
fn listed(s: &mut Session, id: u32) -> Vec<u32> {
    let info = run(s, "list.info", json!({"id": id, "page": 1}));
    assert_eq!(info["kind"], "classifier", "{info}");
    info["items"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

/// The middle of the box of an upright shape, whatever its local pin (an item's pin is its middle, a classifier's its bottom left corner).
fn middle_of(s: &Session, id: u32) -> (f64, f64) {
    let doc = s.document().unwrap();
    (left_edge(doc, id) + at_cell(doc, id, "Width") / 2.0, top_edge(doc, id) - at_cell(doc, id, "Height") / 2.0)
}

fn height_of(s: &Session, id: u32) -> f64 {
    at_cell(s.document().unwrap(), id, "Height")
}

#[test]
fn cls_v3_a_member_dropped_above_the_separator_joins_there_and_one_undo_puts_it_back() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let [first, separator, last] = <[u32; 3]>::try_from(listed(&mut s, class)).unwrap();
    let (x, y) = middle_of(&s, separator);
    let before = undo_len(&s);
    let member = drop_at(&mut s, "uml-class.member", x, y + MM);
    assert_eq!(undo_len(&s), before + 1, "one undo step");
    assert_eq!(listed(&mut s, class), [first, member, separator, last]);
    assert!(near(at_cell(s.document().unwrap(), member, "Width"), 63.0 * MM));
    assert!((height_of(&s, class) - (26.7785 + 6.35) * MM).abs() < 1e-6, "{}", height_of(&s, class) / MM);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(listed(&mut s, class), [first, separator, last]);
    assert!((height_of(&s, class) - 26.7785 * MM).abs() < 1e-6);
}

// ---- leaving and joining by a drag (census answer) -----------------------------------------------------------------

/// A fresh Class placed as the census placed it: its left edge at 92.5 mm and its top edge at 160 mm.
fn census_class(s: &mut Session) -> u32 {
    drop_at(s, "uml-class.class", 125.0 * MM, (160.0 - 26.7785 / 2.0) * MM)
}

/// Moves the shape `id` so that the middle of its box lands at `(x, y)` millimetres.
fn drag_to(s: &mut Session, id: u32, (x, y): (f64, f64)) {
    let (now_x, now_y) = middle_of(s, id);
    run(s, "shape.move", json!({"ids": [id], "dx": x * MM - now_x, "dy": y * MM - now_y}));
}

/// A length of the shape `id` in millimetres.
fn mm_of(s: &Session, id: u32, cell: &str) -> f64 {
    at_cell(s.document().unwrap(), id, cell) / MM
}

fn assert_mm(what: &str, s: &Session, id: u32, cell: &str, want: f64) {
    let got = mm_of(s, id, cell);
    assert!((got - want).abs() < 1e-4, "{what}: {cell} {got} mm, want {want} mm");
}

/// The Class as the census read it: 65 mm wide, `tall` mm, its left edge at 92.5 mm and its top edge at 160 mm, its pin its bottom left corner.
fn assert_class_at(what: &str, s: &Session, class: u32, tall: f64) {
    assert_mm(what, s, class, "Height", tall);
    assert_mm(what, s, class, "Width", 65.0);
    let doc = s.document().unwrap();
    let (left, top) = (left_edge(doc, class) / MM, top_edge(doc, class) / MM);
    assert!((left - 92.5).abs() < 1e-4 && (top - 160.0).abs() < 1e-4, "{what}: left {left} mm, top {top} mm");
    assert_mm(what, s, class, "PinX", 92.5);
    assert_mm(what, s, class, "PinY", 160.0 - tall);
}

/// Whether the shape holds a `Width` of its own.
fn own_width(s: &Session, id: u32) -> bool {
    let doc = s.document().unwrap();
    shape_of(doc, id).sheet.cell("Width").is_some()
}

fn tied_to_nothing(s: &Session, id: u32) -> bool {
    let doc = s.document().unwrap();
    shape_of(doc, id).sheet.cell("Relationships").is_none_or(|c| !c.formula.text().is_some_and(|text| text.contains("DEPENDSON")))
}

#[test]
fn cls_v31_a_member_dragged_out_takes_its_masters_width_again_around_its_pin_in_one_undo_step() {
    let mut s = metric();
    let class = census_class(&mut s);
    let [first, separator, last] = <[u32; 3]>::try_from(listed(&mut s, class)).unwrap();
    assert_class_at("fresh", &s, class, 26.7785);
    assert_mm("fresh", &s, first, "Width", 63.0);
    let was = middle_of(&s, first);
    let steps = undo_len(&s);
    drag_to(&mut s, first, (230.0, 148.175));
    assert_eq!(listed(&mut s, class), [separator, last]);
    assert!(tied_to_nothing(&s, first), "no tie on either side");
    assert_eq!(first, 6, "the Member keeps its ID");
    for (cell, want) in [("Width", 48.0), ("Height", 6.35), ("LocPinX", 24.0), ("LocPinY", 3.175), ("PinX", 230.0), ("PinY", 148.175)] {
        assert_mm("let go", &s, first, cell, want);
    }
    assert!(!own_width(&s, first), "the width the layout wrote went, so the master's is inherited");
    assert_class_at("the Class closed up", &s, class, 20.4285);
    assert_eq!(undo_len(&s), steps + 1, "one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(listed(&mut s, class), [first, separator, last]);
    assert_mm("undone", &s, first, "Width", 63.0);
    assert!(near(middle_of(&s, first).0, was.0) && near(middle_of(&s, first).1, was.1));
    assert_class_at("undone", &s, class, 26.7785);
}

#[test]
fn cls_v32_a_free_member_dragged_in_takes_the_inside_width_and_leaves_its_masters_width_behind_when_undone() {
    let mut s = metric();
    let class = census_class(&mut s);
    let [first, separator, last] = <[u32; 3]>::try_from(listed(&mut s, class)).unwrap();
    let member = drop_at(&mut s, "uml-class.member", 230.0 * MM, 148.175 * MM);
    assert_mm("free", &s, member, "Width", 48.0);
    let steps = undo_len(&s);
    drag_to(&mut s, member, (125.0, 143.0));
    assert_eq!(listed(&mut s, class), [first, member, separator, last]);
    for (cell, want) in [("Width", 63.0), ("Height", 6.35), ("LocPinX", 31.5), ("PinX", 125.0), ("PinY", 160.0 - 21.6035)] {
        assert_mm("joined", &s, member, cell, want);
    }
    assert_class_at("joined", &s, class, 33.1285);
    assert_eq!(undo_len(&s), steps + 1, "one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(listed(&mut s, class), [first, separator, last]);
    assert_mm("undone", &s, member, "Width", 48.0);
    assert_mm("undone", &s, member, "PinX", 230.0);
    assert_class_at("undone", &s, class, 26.7785);
}

#[test]
fn cls_r19_an_item_dragged_out_and_back_in_is_48_mm_outside_and_63_mm_inside() {
    for place in [0, 1] {
        let mut s = metric();
        let class = census_class(&mut s);
        let item = listed(&mut s, class)[place];
        drag_to(&mut s, item, (230.0, 148.175));
        assert_mm("out", &s, item, "Width", 48.0);
        assert!(!own_width(&s, item), "{item}: no width of its own once out");
        drag_to(&mut s, item, (125.0, 143.0));
        assert!(listed(&mut s, class).contains(&item), "{item} joined again");
        assert_mm("back in", &s, item, "Width", 63.0);
        assert_mm("back in", &s, item, "LocPinX", 31.5);
        drag_to(&mut s, item, (230.0, 100.0));
        assert_mm("out again", &s, item, "Width", 48.0);
    }
}

/// CodeRabbit finding on `apply_moves`: a list that loses an item and takes another one in the same move must not name the one that left again.
#[test]
fn cls_r19_a_list_that_loses_an_item_and_takes_another_in_one_move_names_neither_wrongly() {
    let mut s = metric();
    let a = census_class(&mut s);
    // A second Class to the right of the first, 100 mm between their left edges.
    let b = drop_at(&mut s, "uml-class.class", 225.0 * MM, (160.0 - 26.7785 / 2.0) * MM);
    let (from_a, from_b) = (listed(&mut s, a), listed(&mut s, b));
    // The first Member of each, 100 mm to the right: A's lands in B, and B's lands on empty paper.
    run(&mut s, "shape.move", json!({"ids": [from_a[0], from_b[0]], "dx": 100.0 * MM, "dy": 0.0}));
    assert_eq!(listed(&mut s, a), [from_a[1], from_a[2]]);
    assert_eq!(listed(&mut s, b), [from_a[0], from_b[1], from_b[2]], "B names A's Member and not the one it lost");
    assert!(tied_to_nothing(&s, from_b[0]), "B's Member names no list");
    assert_mm("it takes its master's width", &s, from_b[0], "Width", 48.0);
    assert_mm("A's Member takes B's inside width", &s, from_a[0], "Width", 63.0);
}

/// Two items of one list moved together, one leaving and one staying (CodeRabbit finding on `apply_moves`).
#[test]
fn cls_r19_of_two_items_moved_together_the_one_that_leaves_takes_its_masters_width_and_the_stayer_keeps_the_inside_one() {
    let mut s = metric();
    let class = census_class(&mut s);
    let [first, separator, last] = <[u32; 3]>::try_from(listed(&mut s, class)).unwrap();
    // 15 mm down: the first Member stays, in the band under the Class, and the last leaves past it.
    run(&mut s, "shape.move", json!({"ids": [first, last], "dx": 0.0, "dy": -15.0 * MM}));
    assert_eq!(listed(&mut s, class), [separator, first]);
    assert!(tied_to_nothing(&s, last));
    assert_mm("the leaver", &s, last, "Width", 48.0);
    assert_mm("the stayer", &s, first, "Width", 63.0);
}

/// A width the person wrote as a formula is theirs: the layout keeps a `GUARD` while the item is in the list, and leaving takes nothing of it.
#[test]
fn cls_r19_a_width_the_person_wrote_as_a_formula_stays_when_the_item_leaves() {
    let mut s = metric();
    let class = census_class(&mut s);
    let item = listed(&mut s, class)[0];
    run(&mut s, "sheet.set_cell", json!({"id": item, "page": 1, "cell": "Width", "formula": "GUARD(40 mm)"}));
    drag_to(&mut s, item, (230.0, 148.175));
    assert_mm("out", &s, item, "Width", 40.0);
}

/// Beyond the range of the drawing scale an item keeps its master's size on paper: 48 mm there, as a Member dropped alone has.
#[test]
fn cls_r19_beyond_the_range_of_the_drawing_scale_an_item_that_leaves_takes_its_masters_paper_width() {
    let mut s = blank();
    run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": 100.0}));
    let class = drop_at(&mut s, "uml-class.class", 5.5, 4.25);
    let item = listed(&mut s, class)[0];
    let alone = drop_at(&mut s, "uml-class.member", 9.0, 2.0);
    let (x, y) = middle_of(&s, item);
    // A move is given in the page's paper inches, which the 1:100 scale makes a hundred of drawing.
    run(&mut s, "shape.move", json!({"ids": [item], "dx": (65.0 + 40.0) * MM, "dy": 0.0}));
    assert!(near(middle_of(&s, item).0, x + (65.0 + 40.0) * 100.0 * MM) && near(middle_of(&s, item).1, y), "{:?}", middle_of(&s, item));
    assert!(!listed(&mut s, class).contains(&item));
    let (left, free) = (mm_of(&s, item, "Width"), mm_of(&s, alone, "Width"));
    assert!((left - 4800.0).abs() < 1e-2 && (left - free).abs() < 1e-6, "{left} mm, a free Member {free} mm");
}

#[test]
fn cls_v6_the_resize_list_handle_widens_the_class_and_every_item_and_stops_at_the_least_width() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let left = left_edge(s.document().unwrap(), class);
    let top = top_edge(s.document().unwrap(), class);
    run(&mut s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": 20.0 * MM, "dy": 0.0}));
    let items = listed(&mut s, class);
    let doc = s.document().unwrap();
    assert!((at_cell(doc, class, "Width") - 85.0 * MM).abs() < 1e-6 && (left_edge(doc, class) - left).abs() < 1e-6);
    for item in &items {
        assert!((at_cell(doc, *item, "Width") - 83.0 * MM).abs() < 1e-6, "{item}: {}", at_cell(doc, *item, "Width") / MM);
        assert!((left_edge(doc, *item) - left - MM).abs() < 1e-6, "{item}");
    }
    // Census answer: while `User.Test` is FALSE the floor is 25 mm, under `User.WidthMin` of 25.6496 mm.
    let before = undo_len(&s);
    run(&mut s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": -70.0 * MM, "dy": 0.0}));
    assert_eq!(undo_len(&s), before + 1, "one undo step");
    let doc = s.document().unwrap();
    assert!((at_cell(doc, class, "Width") - 25.0 * MM).abs() < 1e-6, "{}", at_cell(doc, class, "Width") / MM);
    for item in &items {
        assert!((at_cell(doc, *item, "Width") - 23.0 * MM).abs() < 1e-6, "{item}");
    }
    // At the 23 mm item each Member wraps to three lines and the Class grows by both.
    for member in [items[0], items[2]] {
        assert!((at_cell(doc, member, "Height") - 12.7013 * MM).abs() < 1e-3 * MM, "{member}: {} mm", at_cell(doc, member, "Height") / MM);
    }
    assert!((at_cell(doc, items[1], "Height") - MM).abs() < 1e-3 * MM, "the Separator stays 1 mm");
    assert!((at_cell(doc, class, "Height") - 39.4811 * MM).abs() < 1e-3 * MM, "{}", at_cell(doc, class, "Height") / MM);
    assert!((left_edge(doc, class) - left).abs() < 1e-6 && (top_edge(doc, class) - top).abs() < 1e-6, "the left and top edges stay");
}

/// Drags the Resize List handle of `class` to ask for the width `width` millimetres, and says it took one undo step.
fn resize_to(s: &mut Session, class: u32, width: f64) {
    let handle = value(s.document().unwrap(), class, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X"));
    let before = undo_len(s);
    run(s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": width * MM - handle, "dy": 0.0}));
    assert_eq!(undo_len(s), before + 1, "one undo step for a drag to {width} mm");
}

#[test]
fn cls_v33_the_floor_is_user_width_min_plus_both_margins_while_user_test_is_true_and_25_mm_while_it_is_false() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let width = |s: &Session| at_cell(s.document().unwrap(), class, "Width") / MM;
    run(&mut s, "sheet.set_cell", json!({"id": class, "page": 1, "cell": "User.Test", "formula": "TRUE"}));
    resize_to(&mut s, class, 12.8248);
    assert!((width(&s) - 27.6496).abs() < 1e-6, "Test TRUE: {} mm", width(&s));
    run(&mut s, "sheet.set_cell", json!({"id": class, "page": 1, "cell": "User.Test", "formula": "FALSE"}));
    resize_to(&mut s, class, 12.8248);
    assert!((width(&s) - 25.0).abs() < 1e-6, "Test FALSE: {} mm", width(&s));
    resize_to(&mut s, class, 3000.0);
    assert!((width(&s) - 2540.0).abs() < 1e-6, "the ceiling: {} mm", width(&s));
}

#[test]
fn cls_v29_a_line_of_80_characters_at_the_least_width_grows_the_member_by_whole_lines() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    resize_to(&mut s, class, 12.8248);
    assert!(
        (at_cell(s.document().unwrap(), class, "Width") - 25.0 * MM).abs() < 1e-6,
        "the floor: {}",
        at_cell(s.document().unwrap(), class, "Width") / MM
    );
    let items = listed(&mut s, class);
    let member = items[0];
    let (top, width, tall, first) = {
        let doc = s.document().unwrap();
        (top_edge(doc, class), at_cell(doc, class, "Width"), at_cell(doc, class, "Height"), at_cell(doc, member, "Height"))
    };
    let under = top_edge(s.document().unwrap(), items[1]);
    let line = 4.2333 * MM;
    run(&mut s, "shape.set_text", json!({"id": member, "page": 1, "text": "x".repeat(80)}));
    let doc = s.document().unwrap();
    let grown = at_cell(doc, member, "Height");
    let lines = (grown / line).round();
    assert!(lines > 1.0 && (grown - lines * line).abs() <= 0.002 * MM, "{lines} lines: {} mm", grown / MM);
    assert!((at_cell(doc, class, "Width") - width).abs() < 1e-9, "the text never widens the list");
    assert!((at_cell(doc, class, "Height") - (tall + grown - first)).abs() < 1e-6, "{}", at_cell(doc, class, "Height") / MM);
    assert!((top_edge(doc, class) - top).abs() < 1e-6, "the top edge stays");
    assert!((top_edge(doc, items[1]) - (under - (grown - first))).abs() < 1e-6, "the items under it move down");
    // The three hard lines of in its place: the Member 12.7013 mm and the Class 39.4811 mm again.
    run(&mut s, "shape.set_text", json!({"id": member, "page": 1, "text": "abcdefghi\nabcdefghij\nabcdefghi"}));
    let doc = s.document().unwrap();
    assert!((at_cell(doc, member, "Height") - 12.7013 * MM).abs() < 1e-3 * MM, "{}", at_cell(doc, member, "Height") / MM);
    assert!((at_cell(doc, class, "Height") - 39.4811 * MM).abs() < 1e-3 * MM, "{}", at_cell(doc, class, "Height") / MM);
}

#[test]
fn cls_v12_show_stereotype_and_show_template_parameter_move_the_items_down_and_back() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let first = listed(&mut s, class)[0];
    let gap = |s: &Session| top_edge(s.document().unwrap(), class) - top_edge(s.document().unwrap(), first);
    let top = top_edge(s.document().unwrap(), class);
    assert!((gap(&s) - 12.0785 * MM).abs() < 1e-6);
    toggle(&mut s, class, "Row_2");
    assert!((gap(&s) - 16.1368 * MM).abs() < 1e-6, "{}", gap(&s) / MM);
    assert!((height_of(&s, class) - 30.8368 * MM).abs() < 1e-6, "{}", height_of(&s, class) / MM);
    toggle(&mut s, class, "Row_2");
    assert!((height_of(&s, class) - 26.7785 * MM).abs() < 1e-6, "{}", height_of(&s, class) / MM);
    // Show Template Parameter: the header, the first item and the height move by half part 4's height, the top edge kept (the reference's 13.9014 and 29.6014 mm).
    toggle(&mut s, class, "Row_1");
    let doc = s.document().unwrap();
    let (_, box_height) = assert_shown_box("shown", doc, class, HIDDEN_BASE, 1.0);
    assert!((gap(&s) - 12.0785 * MM - box_height / 2.0).abs() < 1e-6, "{}", gap(&s) / MM);
    assert!((height_of(&s, class) - 26.7785 * MM - box_height / 2.0).abs() < 1e-6, "{}", height_of(&s, class) / MM);
    assert!((top_edge(s.document().unwrap(), class) - top).abs() < 1e-6, "its top stays");
    toggle(&mut s, class, "Row_1");
    let param = parts_of(s.document().unwrap(), class)[3];
    let doc = s.document().unwrap();
    assert_eq!((at_cell(doc, param, "Width"), at_cell(doc, param, "Height")), (0.0, 0.0), "0 x 0 again");
    assert!((height_of(&s, class) - 26.7785 * MM).abs() < 1e-6);
    let interface = drop_at(&mut s, "uml-class.interface", 8.0, 6.0);
    toggle(&mut s, interface, "Row_2");
    assert!((height_of(&s, interface) - 26.7785 * MM).abs() < 1e-6, "{}", height_of(&s, interface) / MM);
    toggle(&mut s, interface, "Row_2");
    assert!((height_of(&s, interface) - 30.8368 * MM).abs() < 1e-6, "{}", height_of(&s, interface) / MM);
}

/// Census answer: a Member in a list reads the list's margin, 1 mm, and one on its own reads 0.
#[test]
fn uc_r27_a_members_container_margin_reads_its_lists_margin_and_0_on_its_own() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let items = listed(&mut s, class);
    // Read right after the drop, as a save then would: no later edit works the cells out.
    let doc = s.document().unwrap();
    let margin = user(doc, class, "msvSDContainerMargin");
    assert!((margin - MM).abs() < 1e-9, "{}", margin / MM);
    for member in [items[0], items[2]] {
        assert_cell(&format!("a drop of the Class: Member {member}"), doc, member, &user_row("ContainerMargin"), margin);
    }
    // The Separator's row is as built (not read).
    assert_cell("the Separator", doc, items[1], &user_row("ContainerMargin"), 0.0);
    let alone = drop_at(&mut s, "uml-class.member", 9.0, 2.0);
    assert_cell("on its own", s.document().unwrap(), alone, &user_row("ContainerMargin"), 0.0);
    let (x, y) = middle_of(&s, items[2]);
    let joined = drop_at(&mut s, "uml-class.member", x, y - MM);
    assert_cell("dropped into the list", s.document().unwrap(), joined, &user_row("ContainerMargin"), margin);
    run(&mut s, "shape.move", json!({"ids": [joined], "dx": (65.0 + 40.0) * MM, "dy": 0.0}));
    assert_cell("moved out of the list", s.document().unwrap(), joined, &user_row("ContainerMargin"), 0.0);
}

/// Census answer: a Separator's `User.ItemIndex` is its place in its list, counted from 1, and -1 outside any list. No Member holds the row.
#[test]
fn uc_r27_a_separators_item_index_reads_its_place_in_the_list_and_minus_1_on_its_own() {
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let items = listed(&mut s, class);
    let index = |s: &Session, id: u32, want: f64, what: &str| {
        let (doc, row) = (s.document().unwrap(), user_row("ItemIndex"));
        assert_eq!((value(doc, id, &row), held(doc, id, &row)), (want, want), "{what}: now and drawn");
    };
    let separator = items[1];
    index(&s, separator, 2.0, "a fresh Class");
    let (x, y) = middle_of(&s, items[2]);
    let appended = drop_at(&mut s, "uml-class.member", x, y - MM);
    assert_eq!(listed(&mut s, class), [items[0], separator, items[2], appended]);
    index(&s, separator, 2.0, "a Member appended");
    run(&mut s, "shape.move", json!({"ids": [items[0]], "dx": (65.0 + 40.0) * MM, "dy": 0.0}));
    assert_eq!(listed(&mut s, class), [separator, items[2], appended]);
    index(&s, separator, 1.0, "the first Member dragged off");
    let alone = drop_at(&mut s, "uml-class.separator", 9.0, 2.0);
    index(&s, alone, -1.0, "on its own");
    for member in [items[0], items[2], appended] {
        assert!(!has_user(s.document().unwrap(), member, "ItemIndex"), "Member {member} holds no ItemIndex");
    }
}

// ---- the look of the parts as measured -------------------------------------------------------------------------------

const CLASSIFIERS: [&str; 3] = ["uml-class.class", "uml-class.interface", "uml-class.enumeration"];
/// A line weight in points as the cells hold it, in inches.
const fn pt(points: f64) -> f64 {
    points / 72.0
}

/// The theme of the UML Class template is Tidepool.
fn uml_template() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"template": "uml_class", "units": "metric"}));
    s
}

/// What `formula` works out to on the shape `id`, now.
fn calc(doc: &Document, id: u32, formula: &str) -> Calc {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let done = diacraft_calc::evaluate_text_with(doc, &SheetRef::Shape(at), None, formula, &crate::measure::eval_options(), &Budget::default());
    match done.result {
        diacraft_calc::EvalResult::Value(value) => value,
        other => panic!("{formula} on shape {id}: {other:?}"),
    }
}

/// The colour `formula` works out to on the shape `id`, as its red, green and blue.
fn colour_of(doc: &Document, id: u32, formula: &str) -> (u8, u8, u8) {
    match calc(doc, id, formula) {
        Calc::Color(c) => (c.r, c.g, c.b),
        Calc::Number(q) => {
            let c = doc.color(q.stored as i64).unwrap_or_else(|| panic!("{formula} on shape {id}: no colour {}", q.stored));
            (c.r, c.g, c.b)
        }
        other => panic!("{formula} on shape {id}: {other:?}"),
    }
}

/// The colour a cell holds as the last recalculation left it (what is drawn), as the file writes it.
fn held_colour(doc: &Document, id: u32, cell: &str) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell));
    let text = found.and_then(|f| f.value.cell).and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_uppercase());
    text.unwrap_or_else(|| panic!("{cell} of shape {id} holds no value"))
}

fn hex((r, g, b): (u8, u8, u8)) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// A cell of a shape is the colour `want`, now and as drawn.
fn assert_colour(what: &str, doc: &Document, id: u32, cell: &str, want: (u8, u8, u8)) {
    assert_eq!(colour_of(doc, id, cell), want, "{what}: {cell} now");
    assert_eq!(held_colour(doc, id, cell), hex(want), "{what}: {cell} drawn");
}

/// A line weight is `want` inches now; what the cell holds is that number or the theme's marker, which the drawing works out (a style's `THEMEVAL()` is saved so).
fn assert_weight(what: &str, doc: &Document, id: u32, want: f64) {
    let addr = direct_cell("LineWeight");
    let live = value(doc, id, &addr);
    assert!(near(live, want), "{what}: {} mm now, want {} mm", live / MM, want / MM);
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &addr);
    let held = found.and_then(|f| f.value.cell).and_then(|c| c.value.clone()).unwrap_or_else(|| panic!("{what}: holds no value"));
    assert!(held.is_themed() || held.number().is_some_and(|n| near(n, want)), "{what}: holds {}", held.text());
}

/// The formula a cell of a shape reads, through its master and its style.
fn formula_of(doc: &Document, id: u32, cell: &str) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell));
    let text = found.and_then(|f| f.formula.cell).and_then(|c| c.formula.text()).map(str::to_owned);
    text.unwrap_or_default()
}

/// The shapes of a fresh classifier: itself, its parts (the outline, the header band, the keyword line, the template parameter box) and its items (two Members and a Separator between them).
struct Shapes {
    parts: [u32; 4],
    members: [u32; 2],
    separator: u32,
}

fn shapes_of(s: &mut Session, master: &str) -> (u32, Shapes) {
    let id = drop_mm(s, master);
    let parts = <[u32; 4]>::try_from(parts_of(s.document().unwrap(), id)).unwrap();
    let items = listed(s, id);
    (id, Shapes { parts, members: [items[0], items[2]], separator: items[1] })
}

#[test]
fn uc_r28_the_parameter_boxs_corners_are_square_shown_and_hidden_and_its_user_rounding_stays_3_mm() {
    for master in CLASSIFIERS {
        for (where_, mut s) in [("the template", uml_template()), ("a blank page", metric())] {
            let (id, shapes) = shapes_of(&mut s, master);
            let param = shapes.parts[3];
            let check = |s: &Session, what: &str| {
                let doc = s.document().unwrap();
                let rounding = direct_cell("Rounding");
                assert_cell(&format!("{master}, {where_}, {what}: Rounding"), doc, param, &rounding, 0.0);
                assert!(near(user(doc, param, "Rounding"), 3.0 * MM), "{master}, {where_}, {what}: User.Rounding");
            };
            check(&s, "hidden");
            toggle(&mut s, id, "Row_1");
            assert!(at_cell(s.document().unwrap(), param, "Width") > 0.0, "{master}: the box is shown");
            check(&s, "shown");
            toggle(&mut s, id, "Row_1");
            check(&s, "hidden again");
        }
    }
}

/// The cells that depend on the theme's Embellishment, and the line weights that follow the theme.
#[test]
fn uc_r29_the_parts_and_items_hold_the_references_formulas() {
    for master in CLASSIFIERS {
        let mut s = uml_template();
        let (_, shapes) = shapes_of(&mut s, master);
        let doc = s.document().unwrap();
        let [outline, band, key, param] = shapes.parts;
        let formula = |id, cell| formula_of(doc, id, cell);
        assert_eq!(formula(outline, "FillForegnd"), r#"MSOTINT(RGB(255,255,255),IF(THEMEPROP("Embellishment")=1,0,-5))"#, "{master}");
        assert_eq!(formula(band, "FillForegnd"), r#"MSOTINT(THEMEVAL(),IF(THEMEPROP("Embellishment")=3,-25,0))"#, "{master}");
        assert_eq!(
            formula(param, "FillForegnd"),
            r#"MSOTINT(IF(THEMEPROP("Embellishment")=1,RGB(255,255,255),THEMEVAL()),IF(THEMEPROP("Embellishment")=1,0,10))"#,
            "{master}"
        );
        assert_eq!(formula(param, "LinePattern"), r#"IF(THEMEPROP("Embellishment")=1,2,THEMEVAL())"#, "{master}");
        assert_eq!(formula(shapes.separator, "LinePattern"), r#"GUARD(IF(THEMEPROP("Embellishment")<>1,23,THEMEVAL()))"#, "{master}");
        assert_eq!(
            formula(shapes.separator, "LineWeight"),
            r#"IF(THEMEPROP("Embellishment")=1,1.5 pt,IF(THEMEPROP("Embellishment")=3,0.75 pt,THEMEVAL()))"#,
            "{master}"
        );
        // No line weight is a constant: each reads the theme's, as the keyword line does.
        for (what, id) in [("outline", outline), ("band", band), ("keyword", key), ("box", param), ("Member", shapes.members[0])] {
            assert_eq!(formula(id, "LineWeight"), "THEMEVAL()", "{master}: the {what}'s line weight");
        }
    }
}

#[test]
fn uc_r29_in_the_uml_class_template_the_body_is_near_white_the_header_the_themes_colour_and_the_box_solid() {
    for master in CLASSIFIERS {
        let mut s = uml_template();
        let (id, shapes) = shapes_of(&mut s, master);
        toggle(&mut s, id, "Row_1");
        let doc = s.document().unwrap();
        let [outline, band, key, param] = shapes.parts;
        // Tidepool's Embellishment is 0 (its first style variant): neither 1 nor 3, so every formula takes the branch the reference's 2 takes.
        assert!(near(measured(doc, outline, r#"THEMEPROP("Embellishment")"#), 0.0), "{master}");
        let themed = colour_of(doc, shapes.members[0], "FillForegnd");
        assert_ne!(themed, (242, 242, 242), "{master}: the theme's fill is a colour");
        assert_colour(master, doc, outline, "FillForegnd", (242, 242, 242));
        assert_colour(master, doc, band, "FillForegnd", themed);
        assert_colour(master, doc, param, "FillForegnd", colour_of(doc, shapes.members[0], "MSOTINT(FillForegnd,10)"));
        assert_cell(&format!("{master}: the box's pattern"), doc, param, &direct_cell("LinePattern"), 1.0);
        assert_cell(&format!("{master}: the Separator's pattern"), doc, shapes.separator, &direct_cell("LinePattern"), 23.0);
        for (what, at) in
            [("outline", outline), ("band", band), ("keyword", key), ("box", param), ("Member", shapes.members[1]), ("Separator", shapes.separator)]
        {
            assert_weight(&format!("{master}: the {what}'s line weight"), doc, at, pt(0.75));
        }
    }
}

#[test]
fn uc_r29_a_theme_applied_later_changes_the_header_the_box_and_the_line_weights_and_leaves_the_body_near_white() {
    for master in CLASSIFIERS {
        let mut s = uml_template();
        let (id, shapes) = shapes_of(&mut s, master);
        toggle(&mut s, id, "Row_1");
        let [outline, band, _, param] = shapes.parts;
        let doc = s.document().unwrap();
        let (before_band, before_box) = (colour_of(doc, band, "FillForegnd"), colour_of(doc, param, "FillForegnd"));
        run(&mut s, "theme.apply", json!({"theme": "cinderglow"}));
        let doc = s.document().unwrap();
        let themed = colour_of(doc, shapes.members[0], "MSOTINT(FillForegnd,0)");
        assert_colour(master, doc, outline, "FillForegnd", (242, 242, 242));
        assert_colour(master, doc, band, "FillForegnd", themed);
        assert_ne!(colour_of(doc, band, "FillForegnd"), before_band, "{master}: the header follows the theme");
        assert_ne!(colour_of(doc, param, "FillForegnd"), before_box, "{master}: the box follows the theme");
        assert_colour(master, doc, param, "FillForegnd", colour_of(doc, shapes.members[0], "MSOTINT(FillForegnd,10)"));
        for (what, at) in [("outline", outline), ("band", band), ("box", param), ("Member", shapes.members[0]), ("Separator", shapes.separator)] {
            assert_weight(&format!("{master}: the {what}'s line weight"), doc, at, pt(1.5));
        }
    }
}

/// The other branches of the formulas: a theme variant whose Embellishment is 1 or 3 (Tidepool's second and fourth).
#[test]
fn uc_r29_an_embellishment_of_1_or_3_draws_the_other_branches() {
    let mut s = uml_template();
    let (id, shapes) = shapes_of(&mut s, "uml-class.class");
    toggle(&mut s, id, "Row_1");
    let [outline, band, _, param] = shapes.parts;
    let pattern = direct_cell("LinePattern");
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 1}));
    let doc = s.document().unwrap();
    assert!(near(measured(doc, outline, r#"THEMEPROP("Embellishment")"#), 1.0));
    assert_colour("1", doc, outline, "FillForegnd", (255, 255, 255));
    // `MSOTINT` cuts each channel, so a tint of 0 may be a step under the colour it was given.
    assert_colour("1", doc, band, "FillForegnd", colour_of(doc, shapes.members[0], "MSOTINT(FillForegnd,0)"));
    assert_colour("1", doc, param, "FillForegnd", (255, 255, 255));
    assert_cell("1: the box is dashed", doc, param, &pattern, 2.0);
    assert_weight("1: the Separator's weight", doc, shapes.separator, pt(1.5));
    assert_cell("1: the Separator's pattern is the theme's", doc, shapes.separator, &pattern, 1.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 3}));
    let doc = s.document().unwrap();
    assert!(near(measured(doc, outline, r#"THEMEPROP("Embellishment")"#), 3.0));
    assert_colour("3", doc, outline, "FillForegnd", (242, 242, 242));
    assert_colour("3", doc, band, "FillForegnd", colour_of(doc, shapes.members[0], "MSOTINT(FillForegnd,-25)"));
    assert_cell("3: the box is not dashed", doc, param, &pattern, 1.0);
    assert_weight("3: the Separator's weight", doc, shapes.separator, pt(0.75));
    assert_cell("3: the Separator's pattern", doc, shapes.separator, &pattern, 23.0);
}

/// A drop on a page that already has a theme saves what the theme's formulas give there, not what the master gave with no theme. Tidepool's second variant reads Embellishment 1.
#[test]
fn uc_r29_a_drop_on_a_themed_page_holds_what_the_formulas_give_under_that_theme() {
    for variant in [0, 1, 3] {
        let mut s = uml_template();
        run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": variant}));
        let alone = drop_at(&mut s, "uml-class.separator", 9.0, 2.0);
        let (_, shapes) = shapes_of(&mut s, "uml-class.class");
        let doc = s.document().unwrap();
        let [outline, band, _, param] = shapes.parts;
        let what = format!("variant {variant}");
        for id in [outline, band, param] {
            assert_eq!(held_colour(doc, id, "FillForegnd"), hex(colour_of(doc, id, "FillForegnd")), "{what}: shape {id}");
        }
        for (id, cell) in [
            (param, "LinePattern"),
            (shapes.separator, "LinePattern"),
            (alone, "LinePattern"),
            (shapes.separator, "LineWeight"),
            (alone, "LineWeight"),
        ] {
            let (live, drawn) = (value(doc, id, &direct_cell(cell)), held(doc, id, &direct_cell(cell)));
            assert!(near(live, drawn), "{what}: shape {id} {cell}: {live} now, {drawn} drawn");
        }
    }
}

/// With no theme the formulas read the root style: the body is near white, the header and the box white, and every line weight is the root style's, 0.01 inch, as the keyword line's always was.
#[test]
fn uc_r29_on_a_blank_page_the_formulas_read_the_root_style() {
    let mut s = metric();
    let (id, shapes) = shapes_of(&mut s, "uml-class.class");
    toggle(&mut s, id, "Row_1");
    let doc = s.document().unwrap();
    let [outline, band, key, param] = shapes.parts;
    assert_colour("blank", doc, outline, "FillForegnd", (242, 242, 242));
    assert_colour("blank", doc, band, "FillForegnd", (255, 255, 255));
    assert_colour("blank", doc, param, "FillForegnd", (255, 255, 255));
    assert_cell("blank: the box's pattern", doc, param, &direct_cell("LinePattern"), 1.0);
    assert_cell("blank: the Separator's pattern", doc, shapes.separator, &direct_cell("LinePattern"), 23.0);
    for (what, at) in
        [("outline", outline), ("band", band), ("keyword", key), ("box", param), ("Member", shapes.members[0]), ("Separator", shapes.separator)]
    {
        assert_weight(&format!("blank: the {what}'s line weight"), doc, at, 0.01);
    }
}

// ---- the quick-style cells of each shape -------------------------------------------------------------------------------------

/// The formula the cell at `addr` of a shape reads, through its master and its style ("" for a constant or no cell).
fn formula_at(doc: &Document, id: u32, addr: &CellAddr) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), addr);
    found.and_then(|f| f.formula.cell).and_then(|c| c.formula.text()).map(str::to_owned).unwrap_or_default()
}

/// The cell that colours the words of a shape (`Char.Color`).
fn words_colour() -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")
}

/// The words' colour a shape holds as the last recalculation left it (what is drawn).
fn held_words_colour(doc: &Document, id: u32) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &words_colour());
    let text = found.and_then(|f| f.value.cell).and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_uppercase());
    text.unwrap_or_else(|| panic!("shape {id} holds no colour for its words"))
}

fn first_geometry(cell: &str) -> CellAddr {
    CellAddr::in_section("Geometry", Some(0), cell)
}

/// A cell of a shape is the number `want`, now and as drawn.
fn assert_number(what: &str, doc: &Document, id: u32, addr: &CellAddr, want: f64) {
    let (live, drawn) = (value(doc, id, addr), held(doc, id, addr));
    assert!(near(live, want) && near(drawn, want), "{what}: {live} now and {drawn} drawn, want {want}");
}

/// Whether the shape, or the shape of a master it stands for, has a `Geometry` section.
fn has_geometry(doc: &Document, id: u32) -> bool {
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let own = doc.shape(&at).unwrap();
    let master = Resolver::new(doc).master_step(&at).ok().flatten().and_then(|step| doc.shape(&step.shape).cloned());
    std::iter::once(own).chain(master.as_ref()).any(|shape| shape.sheet.sections.iter().any(|section| section.name.as_str() == "Geometry"))
}

fn light((r, g, b): (u8, u8, u8)) -> bool {
    u16::from(r) + u16::from(g) + u16::from(b) > 600
}

#[test]
fn uc_r30_each_shape_of_a_classifier_holds_the_measured_quick_style_cells() {
    for master in CLASSIFIERS {
        let mut s = uml_template();
        let (id, shapes) = shapes_of(&mut s, master);
        let doc = s.document().unwrap();
        // The classifier takes its words' colour and its fill's transparency from the theme, and draws no outline of its own.
        assert_eq!(formula_at(doc, id, &words_colour()), "THEMEVAL()", "{master}: the name's colour");
        assert_eq!(formula_of(doc, id, "FillForegndTrans"), "THEMEVAL()", "{master}: the classifier's transparency");
        assert!(!has_geometry(doc, id), "{master}: the classifier has no Geometry section");
        // A group follows no style, so it holds what says which theme and which entries it reads: the page's scheme and the numbers of the Theme style.
        for (cell, want) in
            [("ColorSchemeIndex", 65_534.0), ("QuickStyleLineMatrix", 100.0), ("QuickStyleFontColor", 0.0), ("QuickStyleVariation", 0.0)]
        {
            assert_number(&format!("{master}: the classifier's {cell}"), doc, id, &direct_cell(cell), want);
        }
        // A Member's words and line contrast with the page, and it draws neither a fill nor a line. Its `NoFill` was 1 already: its geometry is the box of its words.
        for member in shapes.members {
            for (what, addr, want) in [
                ("QuickStyleVariation", direct_cell("QuickStyleVariation"), 6.0),
                ("FillForegndTrans", direct_cell("FillForegndTrans"), 1.0),
                // The fill's background is the style's own 0 % (census (a)): the Member holds none of its own.
                ("FillBkgndTrans", direct_cell("FillBkgndTrans"), 0.0),
                ("NoLine", first_geometry("NoLine"), 1.0),
                ("NoFill", first_geometry("NoFill"), 1.0),
            ] {
                assert_number(&format!("{master}: Member {member}'s {what}"), doc, member, &addr, want);
            }
        }
        // The Separator takes the first line style for a 1-D shape.
        for cell in ["QuickStyleType", "QuickStyleLineMatrix", "QuickStyleFillMatrix", "QuickStyleEffectsMatrix"] {
            assert_number(&format!("{master}: the Separator's {cell}"), doc, shapes.separator, &direct_cell(cell), 1.0);
        }
        // The four parts take nothing new.
        for part in shapes.parts {
            for (cell, want) in
                [("QuickStyleType", 0.0), ("QuickStyleVariation", 0.0), ("QuickStyleLineMatrix", 100.0), ("QuickStyleFillMatrix", 100.0)]
            {
                assert_number(&format!("{master}: part {part}'s {cell}"), doc, part, &direct_cell(cell), want);
            }
        }
    }
}

/// Census, the owner's ruling (a): the Member master holds no `FillBkgndTrans` of its own, so a dropped Member (alone, or an item of a classifier) reads the style's 0 %, as the
/// reference's does, and keeps its `FillForegndTrans` at 100 %.
#[test]
fn uc_r30_the_member_master_holds_no_fill_background_transparency_and_a_dropped_member_reads_0() {
    let mut s = uml_template();
    let alone = drop_at(&mut s, "uml-class.member", 9.0, 2.0);
    let mut members = vec![alone];
    for master in CLASSIFIERS {
        let (_, shapes) = shapes_of(&mut s, master);
        members.extend(shapes.members);
    }
    let doc = s.document().unwrap();
    for member in members {
        let at = doc.find_shape(Owner::Page(1), member).unwrap_or_else(|| panic!("no shape {member}"));
        let step = Resolver::new(doc).master_step(&at).ok().flatten().unwrap_or_else(|| panic!("Member {member} stands for no master shape"));
        let master_shape = doc.shape(&step.shape).unwrap_or_else(|| panic!("Member {member}'s master shape is missing"));
        assert!(master_shape.sheet.cell("FillBkgndTrans").is_none(), "Member {member}: the master holds a FillBkgndTrans of its own");
        assert_number(&format!("Member {member}'s FillBkgndTrans"), doc, member, &direct_cell("FillBkgndTrans"), 0.0);
        assert_number(&format!("Member {member}'s FillForegndTrans"), doc, member, &direct_cell("FillForegndTrans"), 1.0);
    }
}

#[test]
fn uc_r30_in_the_uml_class_template_the_name_is_the_themes_colour_and_no_longer_black() {
    for master in CLASSIFIERS {
        let mut s = uml_template();
        let (id, shapes) = shapes_of(&mut s, master);
        let doc = s.document().unwrap();
        // The keyword line's words read `THEMEVAL()` already: the name now reads as they do.
        let themed = colour_of(doc, shapes.parts[2], "Char.Color");
        assert_ne!(themed, (0, 0, 0), "{master}: the theme's words are a colour");
        assert_eq!(colour_of(doc, id, "Char.Color"), themed, "{master}: the name now");
        assert_eq!(held_words_colour(doc, id), hex(themed), "{master}: the name drawn");
        assert_number(&format!("{master}: the transparency"), doc, id, &direct_cell("FillForegndTrans"), 0.0);
    }
}

#[test]
fn uc_r30_a_members_words_contrast_with_the_page_and_a_parts_do_not() {
    let mut s = uml_template();
    let (_, shapes) = shapes_of(&mut s, "uml-class.class");
    let (member, part) = (shapes.members[0], shapes.parts[0]);
    // The theme's light colour for the words of both (`QuickStyleFontColor` 1): on the light page a Member's are made darker, and a part's are drawn as the theme gives them.
    for id in [member, part] {
        run(&mut s, "sheet.set_cells", json!({"writes": [{"page": 1, "id": id, "cell": "QuickStyleFontColor", "formula": "1"}]}));
    }
    let doc = s.document().unwrap();
    let (of_part, of_member) = (colour_of(doc, part, "Char.Color"), colour_of(doc, member, "Char.Color"));
    assert!(light(of_part), "a part draws the light colour: {of_part:?}");
    assert!(!light(of_member), "a Member's words stand out from the page: {of_member:?}");
}

#[test]
fn uc_r30_the_separators_line_is_not_its_fill_colour() {
    for master in CLASSIFIERS {
        let mut s = uml_template();
        let (_, shapes) = shapes_of(&mut s, master);
        let doc = s.document().unwrap();
        let (line, fill) = (colour_of(doc, shapes.separator, "LineColor"), colour_of(doc, shapes.separator, "FillForegnd"));
        assert_ne!(line, fill, "{master}: the Separator's line is the theme's line colour");
    }
}

#[test]
fn uc_r30_a_theme_applied_before_or_after_the_drop_colours_the_name() {
    // A drop on a page that holds each variant of the template's theme already.
    for variant in [0, 1, 3] {
        let mut s = uml_template();
        run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": variant}));
        let (id, shapes) = shapes_of(&mut s, "uml-class.class");
        let doc = s.document().unwrap();
        let want = colour_of(doc, shapes.parts[2], "Char.Color");
        assert_eq!(held_words_colour(doc, id), hex(want), "variant {variant}");
    }
    // A drop on a page with no theme follows one applied later, and gives it up with "No theme".
    let mut s = metric();
    let (id, shapes) = shapes_of(&mut s, "uml-class.class");
    for theme in ["cinderglow", "tidepool"] {
        run(&mut s, "theme.apply", json!({"theme": theme}));
        let doc = s.document().unwrap();
        let want = colour_of(doc, shapes.parts[2], "Char.Color");
        assert_ne!(want, (0, 0, 0), "{theme}: the theme's words are a colour");
        assert_eq!(colour_of(doc, id, "Char.Color"), want, "{theme}: the name now");
        assert_eq!(held_words_colour(doc, id), hex(want), "{theme}: the name drawn");
    }
    run(&mut s, "theme.apply", json!({"theme": "none"}));
    let doc = s.document().unwrap();
    assert_eq!(colour_of(doc, id, "Char.Color"), (0, 0, 0), "no theme: the name is black again");
}

#[test]
fn uc_r30_with_apply_theme_to_new_shapes_off_the_name_waits_for_a_theme_as_the_parts_do() {
    for master in CLASSIFIERS {
        let mut s = uml_template();
        run(&mut s, "theme.apply_to_new_shapes", json!({"on": false}));
        let (id, shapes) = shapes_of(&mut s, master);
        let doc = s.document().unwrap();
        for at in [id, shapes.parts[2]] {
            assert_eq!(colour_of(doc, at, "Char.Color"), (0, 0, 0), "{master}: shape {at} keeps its own look");
            let drawn = held_words_colour(doc, at);
            assert!(drawn == "0" || drawn == "#000000", "{master}: shape {at} is drawn {drawn}");
        }
        // A later theme reaches the waiting shapes, the name with them, and a theme after that one does too.
        for theme in ["cinderglow", "tidepool"] {
            run(&mut s, "theme.apply", json!({"theme": theme}));
            let doc = s.document().unwrap();
            let want = colour_of(doc, shapes.parts[2], "Char.Color");
            assert_ne!(want, (0, 0, 0), "{master}, {theme}: the waiting parts take the theme");
            assert_eq!(colour_of(doc, id, "Char.Color"), want, "{master}, {theme}: the name now");
            assert_eq!(held_words_colour(doc, id), hex(want), "{master}, {theme}: the name drawn");
        }
    }
}

#[test]
fn uc_r30_on_a_blank_page_a_classifiers_words_are_black_as_before() {
    let mut s = metric();
    let (id, shapes) = shapes_of(&mut s, "uml-class.class");
    let doc = s.document().unwrap();
    for at in [id, shapes.members[0], shapes.separator] {
        assert_eq!(colour_of(doc, at, "Char.Color"), (0, 0, 0), "shape {at}");
    }
    assert_number("the transparency", doc, id, &direct_cell("FillForegndTrans"), 0.0);
}

#[test]
fn cls_v5_v7_v11_leaving_removing_and_a_tall_member_with_the_real_masters() {
    // The second Member moved out of the class leaves it.
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let items = listed(&mut s, class);
    run(&mut s, "shape.move", json!({"ids": [items[2]], "dx": (65.0 + 40.0) * MM, "dy": 0.0}));
    assert_eq!(listed(&mut s, class), [items[0], items[1]]);
    assert!((height_of(&s, class) - (26.7785 - 6.35) * MM).abs() < 1e-6, "{}", height_of(&s, class) / MM);
    assert!(ties(s.document().unwrap(), items[2]).is_empty());
    // Census answer: the first Member, the Separator and the second Member deleted one at a time; the last leaves the height it had.
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let items = listed(&mut s, class);
    for (n, (gone, want)) in [(items[0], 20.4285), (items[1], 19.4285), (items[2], 19.4285)].into_iter().enumerate() {
        let answer = run(&mut s, "shape.delete", json!({"ids": [gone]}));
        assert_eq!(answer.get("says"), None, "{answer}");
        assert!((height_of(&s, class) - want * MM).abs() < 1e-6, "{n}: {}", height_of(&s, class) / MM);
        assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete"));
    }
    assert!(listed(&mut s, class).is_empty());
    assert!((at_cell(s.document().unwrap(), class, "Width") - 65.0 * MM).abs() < 1e-6);
    assert!((user(s.document().unwrap(), class, "HdrHgt") - 11.0785 * MM).abs() < 1e-6);
    for want in [19.4285, 20.4285, 26.7785] {
        run(&mut s, "edit.undo", json!({}));
        assert!((height_of(&s, class) - want * MM).abs() < 1e-6, "undo: {}", height_of(&s, class) / MM);
    }
    assert_eq!(listed(&mut s, class), items);
    // Three lines typed into the first Member.
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let items = listed(&mut s, class);
    let (tall_before, member_before) = (height_of(&s, class), height_of(&s, items[0]));
    let before = undo_len(&s);
    run(&mut s, "shape.set_text", json!({"id": items[0], "page": 1, "text": "-one\n-two\n-three"}));
    assert_eq!(undo_len(&s), before + 1);
    let member = height_of(&s, items[0]);
    assert!(member > member_before, "{}", member / MM);
    let doc = s.document().unwrap();
    assert!((top_edge(doc, items[1]) - (top_edge(doc, items[0]) - member)).abs() < 1e-6, "the Separator at the Member's foot");
    assert!((height_of(&s, class) - tall_before - (member - member_before)).abs() < 1e-6);
}

#[test]
fn cls_v28_a_class_left_with_no_item_keeps_its_height_and_lays_out_again_when_one_joins() {
    let tall = |s: &Session, class: u32, want: f64, what: &str| {
        assert!((height_of(s, class) - want * MM).abs() < 1e-6, "{what}: {}", height_of(s, class) / MM);
    };
    // (a): one Member left, dragged onto the page; then cut.
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let items = listed(&mut s, class);
    run(&mut s, "shape.delete", json!({"ids": [items[0]]}));
    run(&mut s, "shape.delete", json!({"ids": [items[1]]}));
    tall(&s, class, 19.4285, "one Member");
    run(&mut s, "shape.move", json!({"ids": [items[2]], "dx": (65.0 + 40.0) * MM, "dy": 0.0}));
    assert!(listed(&mut s, class).is_empty());
    tall(&s, class, 19.4285, "dragged out");
    assert!(near(at_cell(s.document().unwrap(), items[2], "Width"), 48.0 * MM), "the Member takes its master's width again");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(listed(&mut s, class), [items[2]]);
    run(&mut s, "edit.cut", json!({"ids": [items[2]]}));
    assert!(listed(&mut s, class).is_empty());
    tall(&s, class, 19.4285, "cut");
    // (b): the Separator, then both Members at once; the three together.
    let mut s = metric();
    let three = drop_mm(&mut s, "uml-class.class");
    let items = listed(&mut s, three);
    run(&mut s, "shape.delete", json!({"ids": items}));
    assert!(listed(&mut s, three).is_empty());
    tall(&s, three, 26.7785, "three at once");
    let mut s = metric();
    let class = drop_mm(&mut s, "uml-class.class");
    let items = listed(&mut s, class);
    run(&mut s, "shape.delete", json!({"ids": [items[1]]}));
    tall(&s, class, 25.7785, "no Separator");
    run(&mut s, "shape.delete", json!({"ids": [items[0], items[2]]}));
    assert!(listed(&mut s, class).is_empty());
    tall(&s, class, 25.7785, "both Members at once");
    // (c): the height written, the keyword line turned on and off, the handle, and a Separator joining.
    run(&mut s, "sheet.set_cells", json!({"writes": [{"page": 1, "id": class, "cell": "Height", "formula": "13.0785 mm"}]}));
    tall(&s, class, 13.0785, "written");
    run(&mut s, "shape.run_action", json!({"id": class, "page": 1, "row": "Row_2"}));
    tall(&s, class, 17.1368, "Show Stereotype");
    run(&mut s, "shape.run_action", json!({"id": class, "page": 1, "row": "Row_2"}));
    tall(&s, class, 17.1368, "hidden again");
    run(&mut s, "shape.move_control", json!({"id": class, "page": 1, "row": "Row_1", "dx": 15.0 * MM, "dy": 0.0}));
    assert!((at_cell(s.document().unwrap(), class, "Width") - 80.0 * MM).abs() < 1e-6);
    tall(&s, class, 17.1368, "widened");
    let (x, y) = middle_of(&s, class);
    let separator = drop_at(&mut s, "uml-class.separator", x, y);
    assert_eq!(listed(&mut s, class), [separator]);
    assert!((at_cell(s.document().unwrap(), separator, "Width") - 78.0 * MM).abs() < 1e-6);
    tall(&s, class, 14.0785, "a Separator joined");
}

#[test]
fn cls_v22_v26_a_member_dropped_on_a_one_shape_class_of_an_earlier_build_joins_it() {
    let (mut s, _dir) = open_bytes(ONE_SHAPE_CLASS);
    let old = old_class(s.document().unwrap());
    let top = top_edge(s.document().unwrap(), old);
    let (x, y) = middle_of(&s, old);
    let member = drop_at(&mut s, "uml-class.member", x, y);
    assert_eq!(listed(&mut s, old), [member]);
    assert!((height_of(&s, old) - (11.0785 + 1.0 + 6.35 + 1.0) * MM).abs() < 1e-6, "{}", height_of(&s, old) / MM);
    assert!((top_edge(s.document().unwrap(), old) - top).abs() < 1e-6, "its top stays");
}

#[test]
fn a_class_dropped_inside_a_plain_container_has_its_items_in_it_too() {
    let mut s = metric();
    let frame = run(&mut s, "container.add", json!({"x": 5.0, "y": 5.0, "width": 8.0, "height": 8.0, "page": 1}));
    let container = u32::try_from(frame["id"].as_u64().unwrap()).unwrap();
    let class = drop_at(&mut s, "uml-class.class", 5.0, 5.0);
    let items = listed(&mut s, class);
    let info = run(&mut s, "container.info", json!({"ids": [container]}));
    let members: Vec<u64> = info["containers"][0]["members"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    for id in std::iter::once(class).chain(items) {
        assert!(members.contains(&u64::from(id)), "{id} in the container: {info}");
    }
}

// ---- the local pins --------------------------------------------------------------------------------------------

/// The classifiers and the height of each in millimetres.
const TALLS: [(&str, f64); 3] = [("uml-class.class", 26.7785), ("uml-class.interface", 30.8368), ("uml-class.enumeration", 30.8368)];

/// A classifier dropped so that its left edge is at 92.5 mm and its top edge at 160 mm, as the census placed it.
fn placed(s: &mut Session, master: &str, tall: f64) -> u32 {
    drop_at(s, master, 125.0 * MM, (160.0 - tall / 2.0) * MM)
}

/// The cell holds half of another length of its own shape, to a millionth of an inch.
fn assert_middle(what: &str, doc: &Document, id: u32, pin: &str, length: &str) {
    let (got, want) = (at_cell(doc, id, pin), at_cell(doc, id, length) / 2.0);
    assert!(near(got, want), "{what}: shape {id}: {pin} {got}, half the {length} {want}");
}

#[test]
fn cls_r14_a_dropped_classifier_has_its_local_pin_at_its_bottom_left_corner() {
    for (master, tall) in TALLS {
        let mut s = metric();
        let id = placed(&mut s, master, tall);
        assert_mm(master, &s, id, "LocPinX", 0.0);
        assert_mm(master, &s, id, "LocPinY", 0.0);
        assert_mm(master, &s, id, "PinX", 92.5);
        assert_mm(master, &s, id, "PinY", 160.0 - tall);
        let doc = s.document().unwrap();
        // The formulas are DiaCraft's own and follow the size.
        assert_eq!(formula_of(doc, id, "LocPinX"), "Width*0", "{master}");
        assert_eq!(formula_of(doc, id, "LocPinY"), "Height*0", "{master}");
    }
}

#[test]
fn uc_r23_the_header_band_has_its_local_pin_at_its_top_middle_and_the_other_parts_and_items_keep_their_middles() {
    for (master, tall) in TALLS {
        let mut s = metric();
        let id = placed(&mut s, master, tall);
        let doc = s.document().unwrap();
        let parts = parts_of(doc, id);
        let band = parts[1];
        // The band hangs from the top edge by its own local pin: its pin is at the top middle of its box, and its box is where it was.
        assert!(near(at_cell(doc, band, "LocPinY"), at_cell(doc, band, "Height")), "{master}: the band's local pin is at its top");
        assert_middle(master, doc, band, "LocPinX", "Width");
        assert!(near(at_cell(doc, band, "PinY"), at_cell(doc, id, "Height")), "{master}: its pin is the top edge");
        assert!(near(at_cell(doc, band, "PinX"), at_cell(doc, id, "Width") / 2.0), "{master}: and the middle across");
        let header = user(doc, id, "HdrHgt");
        assert!(near(at_cell(doc, band, "Height"), header), "{master}: header height");
        // The outline, the keyword line and the template parameter box, and the items: their middles.
        for shape in [parts[0], parts[2], parts[3]].into_iter().chain(ties(doc, id)) {
            assert_middle(master, doc, shape, "LocPinX", "Width");
            assert_middle(master, doc, shape, "LocPinY", "Height");
        }
    }
}

#[test]
fn cls_r37_a_member_that_joins_lowers_pin_y_by_the_whole_growth_and_the_top_edge_stays() {
    let mut s = metric();
    let id = placed(&mut s, "uml-class.class", 26.7785);
    assert_mm("fresh", &s, id, "PinY", 133.2215);
    let [_, separator, _] = <[u32; 3]>::try_from(listed(&mut s, id)).unwrap();
    let (x, y) = middle_of(&s, separator);
    drop_at(&mut s, "uml-class.member", x, y + MM);
    assert_mm("a Member of 6.35 mm joined", &s, id, "Height", 33.1285);
    assert_mm("a Member of 6.35 mm joined", &s, id, "PinY", 126.8715);
    assert_mm("the left edge stays", &s, id, "PinX", 92.5);
    let doc = s.document().unwrap();
    assert!((top_edge(doc, id) / MM - 160.0).abs() < 1e-4, "the top edge stays: {}", top_edge(doc, id) / MM);
    run(&mut s, "edit.undo", json!({}));
    assert_mm("undone", &s, id, "PinY", 133.2215);
}

/// The box of the shape on the page (left, bottom, right, top), whatever its pin and turn.
fn corner_box(doc: &Document, id: u32) -> (f64, f64, f64, f64) {
    let corners = crate::draw::shape_corners(doc, 1, id).unwrap();
    let (xs, ys) = (corners.iter().map(|p| p.0), corners.iter().map(|p| p.1));
    let low = |v: &mut dyn Iterator<Item = f64>| v.fold(f64::INFINITY, f64::min);
    let high = |v: &mut dyn Iterator<Item = f64>| v.fold(f64::NEG_INFINITY, f64::max);
    (low(&mut xs.clone()), low(&mut ys.clone()), high(&mut xs.clone()), high(&mut ys.clone()))
}

fn assert_corner_box(what: &str, got: (f64, f64, f64, f64), want: (f64, f64, f64, f64)) {
    let near_all = near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2) && near(got.3, want.3);
    assert!(near_all, "{what}: got {got:?}, want {want:?}");
}

/// The Rotate commands stay refused (`LockRotate`); a turn or flip written in the ShapeSheet turns the classifier about its pin, now its corner.
#[test]
fn cls_r14_a_turn_or_a_flip_written_in_the_shapesheet_turns_the_classifier_about_its_corner() {
    let mut s = metric();
    let id = placed(&mut s, "uml-class.class", 26.7785);
    let (px, py) = (92.5 * MM, 133.2215 * MM);
    let (w, h) = (65.0 * MM, 26.7785 * MM);
    let refused = s.execute("shape.rotate", &json!({"ids": [id], "degrees": 90, "page": 1}));
    assert!(refused.is_err() || at_cell(s.document().unwrap(), id, "Angle") == 0.0, "the Rotate command does not turn it: {refused:?}");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Angle", "formula": "90 deg"}));
    let doc = s.document().unwrap();
    assert_mm("the pin stays", &s, id, "PinX", 92.5);
    assert_mm("the pin stays", &s, id, "PinY", 133.2215);
    assert_corner_box("turned a quarter turn about the corner", corner_box(doc, id), (px - h, py, px, py + w));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "FlipX", "formula": "TRUE"}));
    assert_corner_box("flipped about the corner", corner_box(s.document().unwrap(), id), (px - w, py, px, py + h));
}

/// `on_drop` reads the box, not the pin: at 1:2 a Class is taller than its master (a line of 10 pt of paper is more than 6.35 mm of drawing), and the drop keeps the middle of the box where
/// it was let go, with the left edge half a width before it.
#[test]
fn a_drop_at_a_scale_where_the_class_is_taller_than_its_master_keeps_the_middle_where_it_was_let_go() {
    for (master, _) in TALLS {
        let mut s = metric();
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 2.0, "drawing_unit": "mm"}));
        let id = drop_at(&mut s, master, 4.0, 5.0);
        let doc = s.document().unwrap();
        let (left, bottom, right, top) = corner_box(doc, id);
        assert!(((left + right) / 2.0 - 8.0).abs() < 1e-6, "{master}: across {}", (left + right) / 2.0);
        assert!(((bottom + top) / 2.0 - 10.0).abs() < 1e-6, "{master}: up {}", (bottom + top) / 2.0);
        assert!(near(at_cell(doc, id, "PinX"), left) && near(at_cell(doc, id, "PinY"), bottom), "{master}: the pin is the corner");
        let first = ties(doc, id)[0];
        let (item_left, _, _, item_top) = corner_box(doc, first);
        assert!(near(item_left, left + MM), "{master}: the first item is a margin in: {item_left} of {left}");
        assert!(near(item_top, top - (user(doc, id, "HdrHgt") + user(doc, id, "msvSDContainerMargin"))), "{master}: under the header");
    }
}

/// A drop pulled to a guide holds the classifier by its cells: the items that change its height afterwards leave that hold as it is.
#[test]
fn a_classifier_held_to_a_guide_by_its_drop_keeps_the_hold_when_its_items_change_its_height() {
    let mut s = metric();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 2.0, "drawing_unit": "mm"}));
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    // The master's bottom edge at the drop, in paper inches (the box is the master's in drawing units, so half as tall on paper): the guide is put a hair above it. `guide.add` takes paper inches.
    let bottom = 5.0 - 26.7785 * MM / 4.0;
    let guide = run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": bottom + 0.01}));
    let guide = id_of(&guide);
    let dropped =
        run(&mut s, "shape.drop", json!({"stencil": "uml-class", "master": "uml-class.class", "x": 4.0, "y": 5.0, "page": 1, "snap": true}));
    assert_eq!(dropped["snap"]["holds"][0]["guide"], json!(guide), "{dropped}");
    let id = id_of(&dropped);
    let doc = s.document().unwrap();
    assert_eq!(formula_of(doc, id, "PinY"), "LocPinY+AlignBottom", "{dropped}");
    let (_, low, _, top) = corner_box(doc, id);
    assert!((low - 2.0 * (bottom + 0.01)).abs() < 1e-6, "the bottom edge is on the guide: {low}");
    let first = ties(doc, id)[0];
    let (_, _, _, item_top) = corner_box(doc, first);
    assert!(near(item_top, top - (user(doc, id, "HdrHgt") + user(doc, id, "msvSDContainerMargin"))), "the items stand under the header");
}
