//! Classifier lists: a UML Class, Interface or Enumeration holds its Members and Separators as a list. (CLS-*), the commands `list.*`
//! and the shared steps (drop, move, paste, delete, text edits). Each vector (CLS-V*) runs on **two forms** of the same list, built in code: DiaCraft's (a group typed `List` with the UML
//! rows of its own) and a file's (instances of masters named `Class`, `Member` and `Separator`, the rows inherited, written by the VSDX writer and opened). A rule that holds on one form
//! alone is a bug.
//!
//! Lengths are paper millimetres on a page of the default scale, where they are the cells' own inches. The Class's left edge is 2 in from the page's left, its top edge 7 in from the bottom.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, Links, Master, Row, RowKey, Section, Shape, ShapeList, ShapeType, SharedVec, Sheet, Text, TextPart, Value,
};
use diacraft_engine::draw::container::{list_drag, list_place};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::container::{boxed, members};
use crate::edit::{doc, num, paste_step};
use crate::odg_build::Dir;
use crate::swimlane::{codes, user_text};
use crate::swimlane_cells::opened;
use crate::{blank_session, check_session, run, snapshot};

/// The Class's left edge and top edge, in inches.
const L: f64 = 2.0;
const T: f64 = 7.0;

const HEADER_MM: f64 = 11.0785;
const SHOWN_HEADER_MM: f64 = 15.1368;
const MARGIN_MM: f64 = 1.0;
const CLASS_W_MM: f64 = 65.0;
const ITEM_W_MM: f64 = 63.0;
const MEMBER_MM: f64 = 6.35;
const SEPARATOR_MM: f64 = 1.0;
const EMPTY_MM: f64 = HEADER_MM + 2.0 * MARGIN_MM;

fn mm(v: f64) -> f64 {
    v / 25.4
}

fn near_mm(what: &str, got_inches: f64, want_mm: f64) {
    assert!((got_inches * 25.4 - want_mm).abs() < 0.002, "{what}: got {} mm, want {want_mm} mm", got_inches * 25.4);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Ours,
    File,
}

const FORMS: [Form; 2] = [Form::Ours, Form::File];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Member,
    Separator,
}

impl Item {
    fn height_mm(self) -> f64 {
        match self {
            Item::Member => MEMBER_MM,
            Item::Separator => SEPARATOR_MM,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Item::Member => "Member",
            Item::Separator => "Separator",
        }
    }
}

/// How a classifier is built.
#[derive(Clone, Debug)]
struct Spec {
    items: Vec<Item>,
    /// The items stand in the places they were never laid out to: the layout must put them right.
    unlaid: bool,
}

impl Default for Spec {
    fn default() -> Spec {
        Spec { items: vec![Item::Member, Item::Separator, Item::Member], unlaid: false }
    }
}

// ---- the shapes --------------------------------------------------------------------------------------------------------------------------------------------

fn length(inches: f64) -> Cell {
    Cell::constant(Value::from_text(&format!("{inches}"))).with_unit("MM")
}

fn formula(text: &str, cached: f64) -> Cell {
    Cell::with_formula(text, Some(Value::from_text(&format!("{cached}")))).with_unit("MM")
}

fn plain(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn set(shape: &mut Shape, addr: &CellAddr, cell: Cell) {
    Arc::make_mut(&mut shape.sheet).set_cell(addr, cell).unwrap();
}

fn direct(shape: &mut Shape, name: &str, cell: Cell) {
    set(shape, &CellAddr::direct(name), cell);
}

fn user(shape: &mut Shape, row: &str, cell: Cell) {
    set(shape, &CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell);
}

fn words(shape: &mut Shape, row: &str, text: &str) {
    user(shape, row, Cell::with_formula(&format!("\"{text}\""), Some(Value::from_text(text))));
}

fn outline(shape: &mut Shape, (w, h): (f64, f64)) {
    let mut section = Section::new("Geometry", Some(0));
    for (i, (fx, fy)) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)].into_iter().enumerate() {
        let mut row =
            Row { ix: Some(u32::try_from(i + 1).unwrap()), row_type: Some(Arc::from(if i == 0 { "MoveTo" } else { "LineTo" })), ..Row::default() };
        row.cells.insert(CellName::new("X"), formula(&format!("Width*{fx}"), w * fx));
        row.cells.insert(CellName::new("Y"), formula(&format!("Height*{fy}"), h * fy));
        section.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
}

/// A rectangle whose left and top edges are `left` and `top` (inches in its parent) and whose size is `(w, h)`.
fn rect(id: u32, left: f64, top: f64, (w, h): (f64, f64)) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    shape.sheet = Arc::new(Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() });
    for (name, cell) in [
        ("PinX", length(left + w / 2.0)),
        ("PinY", length(top - h / 2.0)),
        ("Width", length(w)),
        ("Height", length(h)),
        ("LocPinX", formula("Width*0.5", w / 2.0)),
        ("LocPinY", formula("Height*0.5", h / 2.0)),
        ("Angle", plain("0")),
    ] {
        direct(&mut shape, name, cell);
    }
    outline(&mut shape, (w, h));
    shape
}

fn with_text(mut shape: Shape, text: &str) -> Shape {
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() }));
    shape
}

/// The cells every item holds of its own: its locks, a 10 pt text with no top and bottom margin, and, for a Member, a height that follows its text (at least 6.35 mm).
fn item_cells(shape: &mut Shape, item: Item) {
    for lock in ["LockWidth", "LockHeight", "LockRotate"] {
        direct(shape, lock, plain("1"));
    }
    direct(shape, "TopMargin", plain("0"));
    direct(shape, "BottomMargin", plain("0"));
    set(
        shape,
        &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"),
        Cell::constant(Value::from_text(&format!("{}", 10.0 / 72.0))).with_unit("PT"),
    );
    if item == Item::Member {
        direct(shape, "Height", formula("MAX(6.35 mm,TEXTHEIGHT(TheText,Width))", mm(MEMBER_MM)));
    }
}

/// An item `id` whose left and top edges are given: DiaCraft's holds its category, a file's inherits it from its master.
fn item_shape(form: Form, id: u32, item: Item, (left, top): (f64, f64), width: f64) -> Shape {
    let mut shape = rect(id, left, top, (width, mm(item.height_mm())));
    item_cells(&mut shape, item);
    match form {
        Form::Ours => words(&mut shape, "msvShapeCategories", item.word()),
        Form::File => shape.master = Some(if item == Item::Member { MEMBER_MASTER } else { SEPARATOR_MASTER }),
    }
    if item == Item::Member { with_text(shape, "-memberName") } else { shape }
}

/// The four parts of the header and outline, each locked against deletion: the outline, the header band, the keyword line and the template box (0 x 0).
fn parts(w: f64, h: f64) -> Vec<Shape> {
    let band = mm(HEADER_MM);
    let mut all: Vec<Shape> = Vec::new();
    for (id, name, height, pin_y, hidden) in [
        (2, "outline", h, None, false),
        (3, "band", band, Some("Sheet.1!Height-Height*0.5"), false),
        (4, "keyword", mm(5.6457), Some("Sheet.1!Height-Height*0.5"), false),
        (5, "box", 0.0, Some("Sheet.1!Height"), true),
    ] {
        let width = if hidden { 0.0 } else { w };
        let mut part = rect(id, 0.0, h, (width, height));
        part.name_u = Some(Arc::from(name));
        let follow = |f: &str, cached: f64| formula(&format!("GUARD({f})"), cached);
        direct(&mut part, "PinX", follow("Sheet.1!Width*0.5", w / 2.0));
        match pin_y {
            None => direct(&mut part, "PinY", follow("Sheet.1!Height*0.5", h / 2.0)),
            Some(f) => direct(&mut part, "PinY", follow(f, h - height / 2.0)),
        }
        if !hidden {
            direct(&mut part, "Width", follow("Sheet.1!Width", w));
        }
        if name == "outline" {
            direct(&mut part, "Height", follow("Sheet.1!Height", h));
        }
        direct(&mut part, "LockDelete", plain("1"));
        all.push(part);
    }
    all
}

/// The rows a classifier list holds (M12) and the cells of its header.
fn classifier_rows(shape: &mut Shape) {
    words(shape, "msvStructureType", "List");
    words(shape, "msvSDListRequiredCategories", "Member;Separator");
    user(shape, "msvSDContainerMargin", length(mm(MARGIN_MM)));
    user(shape, "msvSDListSpacing", plain("0"));
    user(shape, "msvSDListDirection", plain("2"));
    user(shape, "msvSDListAlignment", plain("0"));
    user(shape, "msvSDContainerNoRibbon", plain("1"));
    user(shape, "WidthMin", length(mm(26.4313)));
}

/// The header's height and what turns it over: held by the instance in both forms.
fn header_cells(shape: &mut Shape) {
    user(shape, "StereoType", plain("0"));
    user(shape, "HdrHgt", formula("IF(User.StereoType,15.1368 mm,11.0785 mm)", mm(HEADER_MM)));
}

/// The group's own shape: `ID` 1, `Width` x `Height`, left and top edges where they are given.
fn group_shape(left: f64, top: f64, (w, h): (f64, f64)) -> Shape {
    let mut group = rect(1, left, top, (w, h));
    group.kind = ShapeType::Group;
    for lock in ["LockWidth", "LockHeight", "LockRotate"] {
        direct(&mut group, lock, plain("1"));
    }
    with_text(group, "ClassName")
}

const CLASS_MASTER: u32 = 1;
const MEMBER_MASTER: u32 = 2;
const SEPARATOR_MASTER: u32 = 3;

fn master(id: u32, name: &str, shape: Shape) -> Master {
    Master {
        id,
        name: Some(Arc::from(name)),
        name_u: Some(Arc::from(name)),
        sheet: Arc::new(Sheet::default()),
        shapes: SharedVec::from_vec(vec![Arc::new(shape)]),
        ..Master::default()
    }
}

fn file_masters(w: f64, h: f64) -> Vec<Master> {
    let mut class = group_shape(0.0, h, (w, h));
    classifier_rows(&mut class);
    class.children = ShapeList::from_vec(parts(w, h).into_iter().map(Arc::new).collect());
    let plain_item = |item: Item| {
        let mut shape = rect(1, 0.0, mm(item.height_mm()), (mm(48.0), mm(item.height_mm())));
        words(&mut shape, "msvShapeCategories", item.word());
        shape
    };
    vec![
        master(CLASS_MASTER, "Class", class),
        master(MEMBER_MASTER, "Member", plain_item(Item::Member)),
        master(SEPARATOR_MASTER, "Separator", plain_item(Item::Separator)),
    ]
}

/// The item ids of a classifier of `n` items: 6, 7, ...
fn item_ids(n: usize) -> Vec<u32> {
    (0..n).map(|i| 6 + u32::try_from(i).unwrap()).collect()
}

fn tie_cell(calls: &[(u32, &[u32])]) -> Cell {
    let parts: Vec<String> = calls
        .iter()
        .map(|(code, ids)| {
            let named: String = ids.iter().map(|id| format!(",Sheet.{id}!SheetRef()")).collect();
            format!("DEPENDSON({code}{named})")
        })
        .collect();
    Cell::with_formula(&format!("SUM({})", parts.join(",")), Some(Value::from_text("0")))
}

/// The page's shapes and masters of a classifier built by `spec`, its Class's left edge at `L` and its top edge at `T`.
fn build(form: Form, spec: &Spec) -> (Vec<Shape>, Vec<Master>) {
    let inside: f64 = spec.items.iter().map(|i| i.height_mm()).sum();
    let height = mm(HEADER_MM + MARGIN_MM + inside + MARGIN_MM);
    let (w, h) = (mm(CLASS_W_MM), if spec.unlaid { mm(5.0) } else { height });
    let mut group = group_shape(L, T, (w, h));
    header_cells(&mut group);
    match form {
        Form::Ours => {
            classifier_rows(&mut group);
            group.children = ShapeList::from_vec(parts(w, h).into_iter().map(Arc::new).collect());
        }
        Form::File => {
            group.master = Some(CLASS_MASTER);
            group.children = ShapeList::from_vec(
                parts(w, h)
                    .into_iter()
                    .map(|mut part| {
                        part.master_shape = Some(part.id);
                        Arc::new(part)
                    })
                    .collect(),
            );
        }
    }
    let ids = item_ids(spec.items.len());
    direct(&mut group, "Relationships", tie_cell(&[(2, &ids)]));
    let mut shapes = vec![group];
    let mut at = T - mm(HEADER_MM + MARGIN_MM);
    for (n, (item, id)) in spec.items.iter().zip(&ids).enumerate() {
        let (left, top, width) = if spec.unlaid {
            // Scrambled: out to the right, in no order, at the width a free Member has.
            (L + 3.5, 1.0 + f64::from(u32::try_from(n).unwrap()) * 0.5, mm(48.0))
        } else {
            (L + mm(MARGIN_MM), at, mm(ITEM_W_MM))
        };
        let mut shape = item_shape(form, *id, *item, (left, top), width);
        direct(&mut shape, "Relationships", tie_cell(&[(5, &[1])]));
        shapes.push(shape);
        at -= mm(item.height_mm());
    }
    (shapes, if form == Form::File { file_masters(w, h) } else { Vec::new() })
}

struct Fx {
    s: Session,
    _dir: Option<Dir>,
}

/// A document of the shapes and masters, as the session holds it: DiaCraft's own as the model, a file's through the VSDX writer and `file.open`.
fn session_of(form: Form, shapes: Vec<Shape>, masters: Vec<Master>) -> Fx {
    let mut d: Document = diacraft_testkit::fixtures::blank_document();
    for m in masters {
        d.masters.push(Arc::new(m));
    }
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    for shape in shapes {
        page.shapes.push(Arc::new(shape));
    }
    match form {
        Form::Ours => Fx { s: Session::with_test_document(d).unwrap(), _dir: None },
        Form::File => {
            let (s, dir, _path) = opened(&d);
            Fx { s, _dir: Some(dir) }
        }
    }
}

fn fx_of(form: Form, spec: &Spec) -> Fx {
    let (shapes, masters) = build(form, spec);
    session_of(form, shapes, masters)
}

fn fx(form: Form) -> Fx {
    fx_of(form, &Spec::default())
}

/// A file with a container round a Class and each of its items, tied as the reference ties them (F973): the Class (`ID` 1) and its
/// items (6, 7 and 8: Member, Separator, Member) are all top-level, the container (`ID` 9) names them as its members and each of them names the container. → (session, the folder
/// the file stands in, the container, the Class, its items)
pub(crate) fn a_class_of_a_file_in_a_container() -> (Session, Option<Dir>, u32, u32, Vec<u32>) {
    const CONTAINER: u32 = 9;
    let (mut shapes, masters) = build(Form::File, &Spec::default());
    let items = item_ids(shapes.len() - 1);
    direct(&mut shapes[0], "Relationships", tie_cell(&[(2, &items), (4, &[CONTAINER])]));
    for shape in shapes.iter_mut().skip(1) {
        direct(shape, "Relationships", tie_cell(&[(5, &[1]), (4, &[CONTAINER])]));
    }
    let size = (mm(CLASS_W_MM) + 0.5, T - 4.0);
    let mut container = rect(CONTAINER, L - 0.25, T + 0.5, size);
    words(&mut container, "msvStructureType", "Container");
    let named: Vec<u32> = items.iter().rev().copied().chain([1]).collect();
    direct(&mut container, "Relationships", tie_cell(&[(1, &named)]));
    shapes.push(container);
    let f = session_of(Form::File, shapes, masters);
    (f.s, f._dir, CONTAINER, 1, items)
}

// ---- what is read --------------------------------------------------------------------------------------------------------------------------------------------

fn info(s: &mut Session, id: u32) -> Json {
    run(s, "list.info", json!({ "id": id }))
}

fn ids_in(v: &Json) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|x| u32::try_from(x.as_u64().unwrap()).unwrap()).collect()
}

/// The items the Class `id` names under code 2, in order (`list.info` answers the same: the first vector holds it).
fn items(s: &mut Session, id: u32) -> Vec<u32> {
    codes(doc(s), id).get(&2).cloned().unwrap_or_default()
}

fn on_page(s: &Session) -> Vec<u32> {
    doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// (left, bottom, right, top) of a top-level shape in inches.
fn at(s: &Session, id: u32) -> (f64, f64, f64, f64) {
    boxed(doc(s), id)
}

fn height(s: &Session, id: u32) -> f64 {
    num(doc(s), id, "Height")
}

/// The value of the `User` row `row` of a shape of page 1, in inches.
fn user_num(s: &Session, id: u32, row: &str) -> f64 {
    let d = doc(s);
    let at = d.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    diacraft_doc::Resolver::new(d)
        .resolve(&diacraft_doc::SheetRef::Shape(at), &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
        .and_then(|f| f.value.cell)
        .and_then(|c| c.value.as_ref())
        .and_then(Value::number)
        .unwrap()
}

/// The Class `id`'s items are laid out under its header: from the header and the margin down, each under the one before, each as wide as the inside, its left edge a margin in.
fn assert_laid(what: &str, s: &mut Session, id: u32, header_mm: f64) {
    let class = at(s, id);
    let list = items(s, id);
    let mut under = class.3 - mm(header_mm + MARGIN_MM);
    let mut total = header_mm + 2.0 * MARGIN_MM;
    for item in list {
        let b = at(s, item);
        near_mm(&format!("{what}: item {item} left"), b.0 - class.0, MARGIN_MM);
        near_mm(&format!("{what}: item {item} width"), b.2 - b.0, (class.2 - class.0) * 25.4 - 2.0 * MARGIN_MM);
        near_mm(&format!("{what}: item {item} top under the one before"), under - b.3, 0.0);
        under = b.1;
        total += (b.3 - b.1) * 25.4;
    }
    near_mm(&format!("{what}: Class height"), class.3 - class.1, total);
}

fn assert_class_height(what: &str, s: &Session, want_mm: f64) {
    near_mm(what, height(s, 1), want_mm);
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The cells that make up a classifier's shapes, ties and places, for the "one Undo gives it back" checks.
fn picture(s: &Session) -> Vec<(u32, String, [f64; 4])> {
    on_page(s)
        .into_iter()
        .map(|id| {
            let b = at(s, id);
            let ties = crate::container::ties(doc(s), id);
            (id, ties, [b.0, b.1, b.2, b.3].map(|v| (v * 1.0e6).round() / 1.0e6))
        })
        .collect()
}

/// Drops a built-in master with its middle at `(x, y)` inches.
fn dropped(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    u32::try_from(run(s, "shape.drop", json!({ "master": master, "page": 1, "x": x, "y": y }))["id"].as_u64().unwrap()).unwrap()
}

/// The middle across the Class, in inches.
fn mid_x() -> f64 {
    L + mm(CLASS_W_MM) / 2.0
}

/// The height of a point `mm_down` millimetres under the Class's top edge.
fn down(mm_down: f64) -> f64 {
    T - mm(mm_down)
}

// ----: what a classifier list is, and how it is laid out ------------------------------------------------------------------------------------------

#[test]
fn a_classifier_is_four_top_level_shapes_and_list_info_names_its_three_items_in_order() {
    for form in FORMS {
        let mut f = fx(form);
        assert_eq!(on_page(&f.s), [1, 6, 7, 8], "{form:?}: Class, Member, Separator, Member");
        let i = info(&mut f.s, 1);
        assert_eq!(i["kind"], "classifier", "{form:?}: {i}");
        assert_eq!(ids_in(&i["items"]), [6, 7, 8], "{form:?}");
        assert_eq!((i["direction"].as_f64(), i["alignment"].as_f64()), (Some(2.0), Some(0.0)), "{form:?}: {i}");
        near_mm("margin", i["margin"].as_f64().unwrap(), MARGIN_MM);
        near_mm("spacing", i["spacing"].as_f64().unwrap(), 0.0);
        near_mm("header", i["header"].as_f64().unwrap(), HEADER_MM);
        assert_eq!(i["laid"], true, "{form:?}: {i}");
        let group = doc(&f.s).page(1).unwrap().shapes.get(0).unwrap().children.len();
        assert_eq!(group, 4, "{form:?}: a group of four members, none of them an item");
    }
}

#[test]
fn a_layout_puts_the_items_under_the_header_each_as_wide_as_the_inside() {
    for form in FORMS {
        let mut f = fx_of(form, &Spec { unlaid: true, ..Spec::default() });
        run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [6], "at": 1 }));
        assert_class_height(&format!("{form:?} Class"), &f.s, 26.7785);
        let class = at(&f.s, 1);
        near_mm("left edge kept", class.0 - L, 0.0);
        near_mm("top edge kept", class.3 - T, 0.0);
        near_mm("first Member 12.0785 mm under the top", T - at(&f.s, 6).3, 12.0785);
        near_mm("Separator under the first Member", at(&f.s, 6).1 - at(&f.s, 7).3, 0.0);
        near_mm("second Member under the Separator", at(&f.s, 7).1 - at(&f.s, 8).3, 0.0);
        for id in [6, 7, 8] {
            near_mm("width", at(&f.s, id).2 - at(&f.s, id).0, ITEM_W_MM);
            near_mm("left", at(&f.s, id).0 - class.0, MARGIN_MM);
        }
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        check_session(&f.s).unwrap();
    }
}

// ----: a drop joins ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_member_dropped_above_the_separators_middle_joins_before_it_in_one_step() {
    for form in FORMS {
        let mut f = fx(form);
        let before = picture(&f.s);
        let steps = undo_steps(&f.s);
        let sep_middle = (at(&f.s, 7).1 + at(&f.s, 7).3) / 2.0;
        let new = dropped(&mut f.s, "uml-class.member", mid_x(), sep_middle + mm(1.0));
        assert_eq!(items(&mut f.s, 1), [6, new, 7, 8], "{form:?}");
        near_mm("new Member width", at(&f.s, new).2 - at(&f.s, new).0, ITEM_W_MM);
        assert_class_height(&format!("{form:?}"), &f.s, 26.7785 + 6.35);
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        assert_eq!(codes(doc(&f.s), new).get(&5), Some(&vec![1]), "{form:?}: it names its list under 5");
        assert_eq!(codes(doc(&f.s), new).get(&1), None, "{form:?}: and no other code");
        assert_eq!(undo_steps(&f.s), steps + 1, "{form:?}: one step");
        run(&mut f.s, "edit.undo", json!({}));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
        assert_eq!(picture(&f.s), before, "{form:?}: one Undo gives back the shapes, their ties and their places");
        check_session(&f.s).unwrap();
    }
}

#[test]
fn a_rectangle_dropped_on_a_class_joins_no_list() {
    for form in FORMS {
        let mut f = fx(form);
        let r = dropped(&mut f.s, "rectangle", mid_x(), down(13.0));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
        assert_eq!(codes(doc(&f.s), r).get(&5), None, "{form:?}");
        assert_class_height(&format!("{form:?}"), &f.s, 26.7785);
    }
}

// ----: the band under a classifier (census answers) ------------------------------------------------------------------------

/// The census's Class: 65 x 26.7785 mm, its left edge at 92.5 mm and its bottom edge at 133.2215 mm.
const CENSUS_LEFT: f64 = 92.5;
const CENSUS_BOTTOM: f64 = 133.2215;
const CENSUS_TALL: f64 = 26.7785;
/// The middle across the census's Class.
const CENSUS_MID: f64 = CENSUS_LEFT + CLASS_W_MM / 2.0;

/// Drops the built-in master with its middle at `(x, y)` millimetres.
fn dropped_mm(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    dropped(s, master, mm(x), mm(y))
}

/// The fixture page counted as metric, 1:1: the census's Class is the metric one, and a US page drops the US variant.
fn census_session() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({ "paper": 1.0, "paper_unit": "mm", "drawing": 1.0, "drawing_unit": "mm" }));
    s
}

fn census_class(s: &mut Session) -> u32 {
    dropped_mm(s, "uml-class.class", (CENSUS_MID, CENSUS_BOTTOM + CENSUS_TALL / 2.0))
}

/// The middle of the shape's box, in millimetres.
fn middle_mm(s: &Session, id: u32) -> (f64, f64) {
    let b = at(s, id);
    ((b.0 + b.2) / 2.0 * 25.4, (b.1 + b.3) / 2.0 * 25.4)
}

fn names_no_list(s: &Session, id: u32) -> bool {
    !codes(doc(s), id).contains_key(&5)
}

/// The move that takes the middle of the shape to `(x, y)` millimetres.
fn move_mm(s: &mut Session, id: u32, (x, y): (f64, f64)) {
    let now = middle_mm(s, id);
    run(s, "shape.move", json!({ "ids": [id], "dx": mm(x - now.0), "dy": mm(y - now.1) }));
}

#[test]
fn cls_v34_a_member_or_a_separator_let_go_up_to_10_mm_below_a_class_joins_at_the_end() {
    let cases = [
        ("uml-class.member", 4.068, 131.0465),
        ("uml-class.member", 6.101, 131.0465),
        ("uml-class.member", 9.152, 131.0465),
        ("uml-class.separator", 2.034, 133.7215),
    ];
    for (master, below, pin) in cases {
        let mut s = census_session();
        let class = census_class(&mut s);
        let was = items(&mut s, class);
        let steps = undo_steps(&s);
        let new = dropped_mm(&mut s, master, (CENSUS_MID, CENSUS_BOTTOM - below));
        let mut want = was.clone();
        want.push(new);
        assert_eq!(items(&mut s, class), want, "{master} {below} mm below: fourth");
        let got = middle_mm(&s, new);
        assert!((got.0 - CENSUS_MID).abs() < 0.002 && (got.1 - pin).abs() < 0.002, "{master} {below}: at {got:?}");
        assert_eq!(undo_steps(&s), steps + 1, "{master} {below}: one step");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(items(&mut s, class), was, "{master} {below}: undone");
        check_session(&s).unwrap();
    }
}

#[test]
fn cls_v34_nothing_joins_above_a_class_beside_it_at_its_corner_or_past_10_mm_below() {
    let middle = CENSUS_BOTTOM + CENSUS_TALL / 2.0;
    let cases = [
        ("above the top edge", (CENSUS_MID, CENSUS_BOTTOM + CENSUS_TALL + 2.034)),
        ("under the left corner", (CENSUS_LEFT, CENSUS_BOTTOM - 2.034)),
        ("under the right corner", (CENSUS_LEFT + CLASS_W_MM, CENSUS_BOTTOM - 2.034)),
        ("1.016 mm left", (CENSUS_LEFT - 1.016, middle)),
        ("0.339 mm left", (CENSUS_LEFT - 0.339, middle)),
        ("0.339 mm right", (CENSUS_LEFT + CLASS_W_MM + 0.339, middle)),
        ("11 mm below", (CENSUS_MID, CENSUS_BOTTOM - 11.0)),
        ("10.01 mm below", (CENSUS_MID, CENSUS_BOTTOM - 10.01)),
    ];
    for (what, point) in cases {
        let mut s = census_session();
        let class = census_class(&mut s);
        let was = items(&mut s, class);
        let new = dropped_mm(&mut s, "uml-class.member", point);
        assert_eq!(items(&mut s, class), was, "{what}: the list is unchanged");
        assert!(names_no_list(&s, new), "{what}: it stays free");
    }
}

#[test]
fn cls_v34_a_move_6_mm_below_a_class_joins_at_the_end_a_paste_there_stays_free_and_the_bar_stands_under_the_last_item() {
    let below = (CENSUS_MID, CENSUS_BOTTOM - 6.0);
    // The insertion bar: the end place, drawn under the last item.
    let mut s = census_session();
    let class = census_class(&mut s);
    let was = items(&mut s, class);
    let bar = list_place(doc(&s), 1, (mm(below.0), mm(below.1)), &["Member"], &[]).unwrap().expect("a place in the band");
    assert_eq!((bar.list, bar.at), (class, was.len()));
    let (last_bottom, bar_y) = (at(&s, was[2]).1, bar.bar.0.1);
    assert!(bar_y <= last_bottom + 1.0e-6 && bar_y >= mm(CENSUS_BOTTOM) - 1.0e-6, "the bar {bar_y} under the last item {last_bottom}");
    // A move.
    let free = dropped_mm(&mut s, "uml-class.member", (220.0, 80.0));
    assert!(names_no_list(&s, free));
    move_mm(&mut s, free, below);
    assert_eq!(items(&mut s, class), [was[0], was[1], was[2], free], "a move into the band");
    // A paste of a copy of the first Member at a place there: a paste joins by the box alone (census).
    let mut s = census_session();
    let class = census_class(&mut s);
    let was = items(&mut s, class);
    run(&mut s, "edit.copy", json!({ "ids": [was[0]] }));
    let made = run(&mut s, "edit.paste", json!({ "page": 1, "x": mm(below.0), "y": mm(below.1) }));
    let pasted = ids_in(&made["ids"]);
    assert_eq!(items(&mut s, class), was, "a paste into the band joins nothing: {made}");
    assert!(names_no_list(&s, pasted[0]), "the copy is free");
    let (x, y) = middle_mm(&s, pasted[0]);
    assert!((x - below.0).abs() < 0.001 && (y - below.1).abs() < 0.001, "where it was pasted: ({x}, {y})");
    check_session(&s).unwrap();
}

#[test]
fn cls_r19_an_item_moved_into_its_own_lists_band_stays_at_the_end_and_leaves_past_it() {
    let mut s = census_session();
    let class = census_class(&mut s);
    let [first, separator, last] = <[u32; 3]>::try_from(items(&mut s, class)).unwrap();
    move_mm(&mut s, first, (CENSUS_MID, CENSUS_BOTTOM - 6.0));
    assert_eq!(items(&mut s, class), [separator, last, first], "into its own band: the end");
    near_mm("it keeps the inside width", at(&s, first).2 - at(&s, first).0, ITEM_W_MM);
    // The Class has kept its height, so its bottom edge is where it was; past the band the item leaves.
    move_mm(&mut s, first, (CENSUS_MID, CENSUS_BOTTOM - 11.0));
    assert_eq!(items(&mut s, class), [separator, last]);
    assert!(names_no_list(&s, first));
    check_session(&s).unwrap();
}

#[test]
fn a_locked_class_keeps_an_item_moved_into_its_band_and_refuses_one_moved_past_it() {
    let mut s = census_session();
    let class = census_class(&mut s);
    let was = items(&mut s, class);
    run(&mut s, "container.lock", json!({ "ids": [class], "locked": true }));
    let to = |s: &Session, id: u32, y: f64| {
        let now = middle_mm(s, id);
        (mm(CENSUS_MID - now.0), mm(y - now.1))
    };
    let band = to(&s, was[2], CENSUS_BOTTOM - 6.0);
    assert!(!list_drag(doc(&s), 1, &[was[2]], false).unwrap().refused_at(band), "the bar's reading of the band");
    let past = to(&s, was[2], CENSUS_BOTTOM - 11.0);
    assert!(list_drag(doc(&s), 1, &[was[2]], false).unwrap().refused_at(past));
    let before = snapshot(&s);
    let refused = s.execute("shape.move", &json!({ "ids": [was[2]], "dx": past.0, "dy": past.1 }));
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(snapshot(&s), before);
    run(&mut s, "shape.move", json!({ "ids": [was[2]], "dx": band.0, "dy": band.1 }));
    assert_eq!(items(&mut s, class), was);
}

#[test]
fn a_box_beats_a_band_and_of_two_bands_the_nearer_bottom_edge_wins() {
    // B stands 3 mm under A. A point between them is in A's band alone; one 2 mm inside B is in A's band and B's box.
    let below_a = |gap: f64| {
        let mut s = census_session();
        let a = census_class(&mut s);
        let b = dropped_mm(&mut s, "uml-class.class", (CENSUS_MID, CENSUS_BOTTOM - 3.0 - CENSUS_TALL / 2.0));
        let new = dropped_mm(&mut s, "uml-class.member", (CENSUS_MID, CENSUS_BOTTOM - gap));
        let (in_a, in_b) = (items(&mut s, a).contains(&new), items(&mut s, b).contains(&new));
        (in_a, in_b)
    };
    assert_eq!(below_a(1.5), (true, false), "in A's band alone");
    assert_eq!(below_a(5.0), (false, true), "in B's box: the box wins");
    // Two bands: B beside A, its bottom edge 3 mm under A's. A point under both goes to the nearer bottom edge, B's.
    for (offset, nearer_b) in [(-3.0, true), (3.0, false)] {
        let mut s = census_session();
        let a = census_class(&mut s);
        let b = dropped_mm(&mut s, "uml-class.class", (CENSUS_MID + 40.0, CENSUS_BOTTOM + offset + CENSUS_TALL / 2.0));
        let lower = CENSUS_BOTTOM.min(CENSUS_BOTTOM + offset);
        let new = dropped_mm(&mut s, "uml-class.member", (CENSUS_MID + 20.0, lower - 2.0));
        assert_eq!(items(&mut s, b).contains(&new), nearer_b, "{offset}");
        assert_eq!(items(&mut s, a).contains(&new), !nearer_b, "{offset}");
    }
}

#[test]
fn a_list_that_runs_across_has_no_band() {
    let mut s = census_session();
    let class = census_class(&mut s);
    let was = items(&mut s, class);
    let across = Cell::constant(Value::from_text("0"));
    put_cell(&mut s, class, CellAddr::in_row("User", None, RowKey::name("msvSDListDirection"), "Value"), across);
    let new = dropped_mm(&mut s, "uml-class.member", (CENSUS_MID, CENSUS_BOTTOM - 4.0));
    assert_eq!(items(&mut s, class), was);
    assert!(names_no_list(&s, new));
}

#[test]
fn the_band_is_10_mm_on_paper_at_another_drawing_scale() {
    // 1:4 is within the range of eight: the Class keeps its size in drawing units (its items grow with a 10 pt text on paper). Drops are given in paper inches; the box is read in drawing units.
    for (below, joins) in [(9.0, true), (11.0, false)] {
        let mut s = census_session();
        run(&mut s, "page.scale", json!({ "paper": 1.0, "paper_unit": "mm", "drawing": 4.0, "drawing_unit": "mm" }));
        let class = census_class(&mut s);
        let b = at(&s, class);
        assert!(((b.0 + b.2) / 2.0 - 4.0 * mm(CENSUS_MID)).abs() < 1.0e-6, "drawing units: {b:?}");
        let bottom = b.1 / 4.0 * 25.4;
        let was = items(&mut s, class).len();
        let new = dropped_mm(&mut s, "uml-class.member", (CENSUS_MID, bottom - below));
        assert_eq!(items(&mut s, class).contains(&new), joins, "{below} mm on paper below");
        assert_eq!(items(&mut s, class).len(), was + usize::from(joins));
    }
}

// ----: moving -------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_member_moved_out_leaves_the_list_and_the_class_closes_up() {
    for form in FORMS {
        let mut f = fx(form);
        let steps = undo_steps(&f.s);
        let dx = mm(CLASS_W_MM - MARGIN_MM + 40.0);
        run(&mut f.s, "shape.move", json!({ "ids": [8], "dx": dx, "dy": 0.0 }));
        assert_eq!(items(&mut f.s, 1), [6, 7], "{form:?}");
        assert_class_height(&format!("{form:?}"), &f.s, 26.7785 - 6.35);
        assert_eq!(codes(doc(&f.s), 8).get(&5), None, "{form:?}: the Member names no list");
        // A file's item takes its master's width again, around its pin; one with no master has none to take and keeps the width it had.
        let width = if form == Form::File { 48.0 } else { ITEM_W_MM };
        near_mm("its width", at(&f.s, 8).2 - at(&f.s, 8).0, width);
        near_mm("and stands where it was let go", (at(&f.s, 8).0 + at(&f.s, 8).2) / 2.0 - (L + mm(MARGIN_MM + ITEM_W_MM / 2.0) + dx), 0.0);
        assert_eq!(undo_steps(&f.s), steps + 1, "{form:?}: one step");
        run(&mut f.s, "edit.undo", json!({}));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
        check_session(&f.s).unwrap();
    }
}

#[test]
fn an_item_that_leaves_while_another_of_its_list_stays_is_not_named_again() {
    for form in FORMS {
        let mut f = fx(form);
        // The first and the second Member down 15 mm together: the first stays, in the band under the Class and so at the end, and the second leaves past it.
        run(&mut f.s, "shape.move", json!({ "ids": [6, 8], "dx": 0.0, "dy": -mm(15.0) }));
        assert_eq!(items(&mut f.s, 1), [7, 6], "{form:?}: the Class names the stayer and not the leaver");
        assert_eq!(codes(doc(&f.s), 8).get(&5), None, "{form:?}: the leaver names no list");
        near_mm("the stayer keeps the inside width", at(&f.s, 6).2 - at(&f.s, 6).0, ITEM_W_MM);
        let width = if form == Form::File { 48.0 } else { ITEM_W_MM };
        near_mm("the leaver takes its master's", at(&f.s, 8).2 - at(&f.s, 8).0, width);
        check_session(&f.s).unwrap();
    }
}

#[test]
fn a_shape_the_list_names_that_names_no_list_is_no_item_of_the_layout_or_of_a_move() {
    // An item is named by its list (code 2) and names it back (code 5). A file's half tie makes none.
    for form in FORMS {
        let (mut shapes, masters) = build(form, &Spec::default());
        direct(&mut shapes[0], "Relationships", tie_cell(&[(2, &[6, 7, 8, 9])]));
        shapes.push(item_shape(form, 9, Item::Member, (L + 4.0, 2.0), mm(ITEM_W_MM)));
        let mut f = session_of(form, shapes, masters);
        let (before, tall) = (at(&f.s, 9), at(&f.s, 1));
        // A width written on the Class lays it out again.
        run(&mut f.s, "sheet.set_cells", json!({ "writes": [{ "page": 1, "id": 1, "cell": "Width", "formula": "80 mm" }] }));
        near_mm("the item takes the width", num(doc(&f.s), 6, "Width"), 78.0);
        assert_eq!(at(&f.s, 9), before, "{form:?}: the half tied shape is neither moved nor sized");
        assert_class_height(&format!("{form:?}: three items"), &f.s, (tall.3 - tall.1) * 25.4);
        // Moved, it leaves no list: it keeps its width.
        run(&mut f.s, "shape.move", json!({ "ids": [9], "dx": 0.5, "dy": 0.0 }));
        near_mm("its width", at(&f.s, 9).2 - at(&f.s, 9).0, ITEM_W_MM);
        check_session(&f.s).unwrap();
    }
}

/// The default Class of `form`, its list naming the extra shape 9 under code 2 while shape 9 names no list back: the half tie.
fn half_tied(form: Form) -> Fx {
    let (mut shapes, masters) = build(form, &Spec::default());
    direct(&mut shapes[0], "Relationships", tie_cell(&[(2, &[6, 7, 8, 9])]));
    shapes.push(item_shape(form, 9, Item::Member, (L + 4.0, 2.0), mm(ITEM_W_MM)));
    session_of(form, shapes, masters)
}

#[test]
fn list_info_lists_no_shape_that_names_no_list_back() {
    for form in FORMS {
        let mut f = half_tied(form);
        let i = info(&mut f.s, 1);
        assert_eq!(ids_in(&i["items"]), [6, 7, 8], "{form:?}: the half tied shape 9 is no item: {i}");
        check_session(&f.s).unwrap();
    }
}

#[test]
fn list_insert_counts_only_items_tied_both_ways() {
    for form in FORMS {
        let mut f = half_tied(form);
        let free = dropped(&mut f.s, "uml-class.member", 7.0, 2.0);
        run(&mut f.s, "list.insert", json!({ "list": 1, "ids": [free], "at": 2 }));
        assert_eq!(items(&mut f.s, 1), [6, free, 7, 8], "{form:?}: the second place is the one before 7, not the half tied shape 9");
        check_session(&f.s).unwrap();
    }
}

#[test]
fn list_reorder_refuses_a_shape_that_names_no_list_back_as_no_item() {
    for form in FORMS {
        let mut f = half_tied(form);
        let before = picture(&f.s);
        let e = f.s.execute("list.reorder", &json!({ "list": 1, "ids": [9], "at": 1 })).unwrap_err();
        assert!(e.to_string().contains("no item"), "{form:?}: {e}");
        assert_eq!(picture(&f.s), before, "{form:?}: nothing changed");
        check_session(&f.s).unwrap();
    }
}

#[test]
fn a_move_of_the_class_leaves_a_shape_that_names_no_list_back_where_it_was() {
    for form in FORMS {
        let mut f = half_tied(form);
        let extra = at(&f.s, 9);
        let items_before: Vec<(u32, f64)> = [6, 7, 8].iter().map(|id| (*id, at(&f.s, *id).0)).collect();
        run(&mut f.s, "shape.move", json!({ "ids": [1], "dx": mm(30.0), "dy": 0.0 }));
        assert_eq!(at(&f.s, 9), extra, "{form:?}: the half tied shape 9 is no item and does not follow");
        for (id, was) in items_before {
            near_mm(&format!("{form:?}: item {id} moved with the Class"), at(&f.s, id).0 - was, 30.0);
        }
        check_session(&f.s).unwrap();
    }
}

#[test]
fn an_item_moved_inside_the_list_takes_the_place_its_middle_gives() {
    for form in FORMS {
        let mut f = fx(form);
        // The second Member up between the first Member and the Separator.
        let want = down(12.0785 + 6.35 + 0.1);
        let middle = (at(&f.s, 8).1 + at(&f.s, 8).3) / 2.0;
        run(&mut f.s, "shape.move", json!({ "ids": [8], "dx": 0.0, "dy": want - middle }));
        assert_eq!(items(&mut f.s, 1), [6, 8, 7], "{form:?}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        assert_class_height(&format!("{form:?}"), &f.s, 26.7785);
    }
}

#[test]
fn several_items_moved_together_keep_the_order_they_had() {
    for form in FORMS {
        let spec = Spec { items: vec![Item::Member, Item::Member, Item::Member, Item::Member], ..Spec::default() };
        let mut f = fx_of(form, &spec);
        // B (7) and D (9) to the top: their middles above A's.
        let dy = (T - mm(HEADER_MM + MARGIN_MM + 0.1)) - (at(&f.s, 7).1 + at(&f.s, 7).3) / 2.0;
        // Named in the other order: the list keeps the order the items had, not the order of the request.
        run(&mut f.s, "shape.move", json!({ "ids": [9, 7], "dx": 0.0, "dy": dy }));
        assert_eq!(items(&mut f.s, 1), [7, 9, 6, 8], "{form:?}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
    }
}

#[test]
fn a_free_member_moved_in_joins_at_its_place() {
    for form in FORMS {
        let mut f = fx(form);
        let free = dropped(&mut f.s, "uml-class.member", 7.0, 2.0);
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}: outside every classifier it is a free shape");
        let middle = (at(&f.s, free).1 + at(&f.s, free).3) / 2.0;
        let (dx, dy) = (mid_x() - (at(&f.s, free).0 + at(&f.s, free).2) / 2.0, down(13.0) - middle);
        run(&mut f.s, "shape.move", json!({ "ids": [free], "dx": dx, "dy": dy }));
        assert_eq!(items(&mut f.s, 1), [free, 6, 7, 8], "{form:?}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
    }
}

#[test]
fn a_move_of_the_class_moves_its_items_and_a_duplicate_holds_its_own() {
    for form in FORMS {
        let mut f = fx(form);
        let before: Vec<f64> = [6, 7, 8].iter().map(|id| at(&f.s, *id).0).collect();
        run(&mut f.s, "shape.move", json!({ "ids": [1], "dx": mm(30.0), "dy": 0.0 }));
        for (id, was) in [6, 7, 8].iter().zip(&before) {
            near_mm(&format!("{form:?}: item {id} moved with the Class"), at(&f.s, *id).0 - was, 30.0);
        }
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        let made = run(&mut f.s, "shape.duplicate", json!({ "ids": [1] }));
        let class = ids_in(&made["ids"]).into_iter().find(|id| *id != 6).unwrap();
        let copies = items(&mut f.s, class);
        assert_eq!(copies.len(), 3, "{form:?}: {copies:?}");
        assert!(copies.iter().all(|id| ![6, 7, 8].contains(id)), "{form:?}: new shapes: {copies:?}");
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}: the first Class's items unchanged");
        assert_laid(&format!("{form:?} copy"), &mut f.s, class, HEADER_MM);
        check_session(&f.s).unwrap();
    }
}

#[test]
fn a_member_pasted_inside_a_class_joins_it() {
    for form in FORMS {
        let mut f = fx(form);
        let free = dropped(&mut f.s, "uml-class.member", 7.0, 2.0);
        run(&mut f.s, "edit.copy", json!({ "ids": [free] }));
        let made = run(&mut f.s, "edit.paste", json!({ "page": 1, "x": mid_x(), "y": down(13.0) }));
        let new = ids_in(&made["ids"])[0];
        assert_eq!(items(&mut f.s, 1), [new, 6, 7, 8], "{form:?}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
    }
}

// ----: a paste or a duplicate with no place steps 3% of the page's width (census) -------------------

/// A metric drawing of the UML Class template (an A4 landscape page, 1:1) with the census's Class on it.
fn template_class() -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "uml_class", "units": "metric"}));
    let class = census_class(&mut s);
    near_mm("the template page's step (A4 landscape, 297 mm wide)", paste_step(doc(&s), 1), 8.91);
    (s, class)
}

/// The class and its three items that a paste or a duplicate made, the class first, as the copies stand the page's step right and down of `was`.
fn copied_class(s: &mut Session, made: &Json, original: u32, was: (f64, f64, f64, f64)) -> u32 {
    let ids = ids_in(&made["ids"]);
    let wide = |s: &Session, id: u32| (at(s, id).2 - at(s, id).0) * 25.4;
    let class = ids.iter().copied().find(|id| (wide(s, *id) - CLASS_W_MM).abs() < 0.01).unwrap_or_else(|| panic!("no class among {ids:?}"));
    let copies = items(s, class);
    let first = items(s, original);
    assert_eq!(copies.len(), 3, "three items: {copies:?}");
    assert!(copies.iter().all(|id| !first.contains(id)), "new shapes: {copies:?}");
    let step = paste_step(doc(s), 1);
    let now = at(s, class);
    assert!((now.0 - was.0 - step).abs() < 1.0e-6 && (was.3 - now.3 - step).abs() < 1.0e-6, "a step right and down: {now:?} from {was:?}");
    class
}

#[test]
fn cls_v13_a_copy_pasted_with_no_place_and_a_duplicate_stand_the_pages_step_right_and_down() {
    let (mut s, class) = template_class();
    run(&mut s, "shape.move", json!({ "ids": [class], "dx": mm(30.0), "dy": 0.0 }));
    let was = at(&s, class);
    let items_before = items(&mut s, class);
    run(&mut s, "edit.copy", json!({ "ids": [class] }));
    let steps = undo_steps(&s);
    let made = run(&mut s, "edit.paste", json!({}));
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    copied_class(&mut s, &made, class, was);
    assert_eq!(items(&mut s, class), items_before, "the first Class is unchanged");
    let highest = ids_in(&made["ids"]).into_iter().max().unwrap();
    run(&mut s, "edit.undo", json!({}));
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [class] }));
    copied_class(&mut s, &made, class, was);
    assert!(ids_in(&made["ids"]).iter().all(|id| *id > highest), "ids above those the undone paste took: {made}");
    check_session(&s).unwrap();
}

#[test]
fn cls_v30_a_first_member_pasted_with_no_place_joins_at_the_end_as_the_fourth_item() {
    let (mut s, class) = template_class();
    let was = items(&mut s, class);
    let top = at(&s, class).3;
    run(&mut s, "edit.copy", json!({ "ids": [was[0]] }));
    let steps = undo_steps(&s);
    let made = run(&mut s, "edit.paste", json!({}));
    let new = ids_in(&made["ids"])[0];
    assert_eq!(items(&mut s, class), [was[0], was[1], was[2], new], "the end: {made}");
    near_mm("the Class", height(&s, class), 33.1285);
    assert!((at(&s, class).3 - top).abs() < 1.0e-6, "its top edge stays");
    assert!(made.get("notes").is_none() && made.get("locked").is_none(), "nothing said: {made}");
    assert_eq!(undo_steps(&s), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(items(&mut s, class), was, "one undo step removes it");
    check_session(&s).unwrap();
}

#[test]
fn cls_v30_a_first_member_pasted_into_a_list_of_six_joins_fourth() {
    // Member, Separator, Member.8, Member.9, Member.11, Separator.10; the copy of the first Member goes before Member.9.
    let (mut s, class) = template_class();
    let more: Vec<u32> = ["uml-class.member", "uml-class.member", "uml-class.separator"]
        .iter()
        .enumerate()
        .map(|(n, master)| dropped_mm(&mut s, master, (240.0, 40.0 + 20.0 * n as f64)))
        .collect();
    run(&mut s, "list.insert", json!({ "list": class, "ids": more }));
    let was = items(&mut s, class);
    assert_eq!(was.len(), 6, "{was:?}");
    run(&mut s, "edit.copy", json!({ "ids": [was[0]] }));
    let made = run(&mut s, "edit.paste", json!({}));
    let new = ids_in(&made["ids"])[0];
    assert_eq!(items(&mut s, class), [was[0], was[1], was[2], new, was[3], was[4], was[5]], "fourth: {made}");
    check_session(&s).unwrap();
}

#[test]
fn cls_v30_the_last_item_pasted_stays_free_in_the_band_and_a_duplicate_of_it_joins_at_the_end() {
    // As amended by census: a paste joins by the box alone, a duplicate by the band too.
    let (mut s, class) = template_class();
    let was = items(&mut s, class);
    let source = at(&s, was[2]);
    let step = paste_step(doc(&s), 1);
    // The copy's middle is a step under the last item's: under the Class's bottom edge and within the 10 mm band.
    let middle = middle_mm(&s, was[2]).1 - step * 25.4;
    let bottom = at(&s, class).1 * 25.4;
    assert!(middle < bottom && bottom - middle <= 10.0, "the copy's middle {middle} mm is in the band below {bottom} mm");
    run(&mut s, "edit.copy", json!({ "ids": [was[2]] }));
    let made = run(&mut s, "edit.paste", json!({}));
    let new = ids_in(&made["ids"])[0];
    assert_eq!(items(&mut s, class), was, "the list is unchanged: {made}");
    assert!(names_no_list(&s, new), "the copy is free");
    let now = at(&s, new);
    assert!((now.0 - source.0 - step).abs() < 1.0e-6 && (source.1 - now.1 - step).abs() < 1.0e-6, "a step right and down: {now:?} from {source:?}");
    run(&mut s, "edit.undo", json!({}));
    let steps = undo_steps(&s);
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [was[2]] }));
    let new = ids_in(&made["ids"])[0];
    assert_eq!(items(&mut s, class), [was[0], was[1], was[2], new], "the end: {made}");
    near_mm("laid out under the source", at(&s, was[2]).3 - at(&s, new).3, 6.35);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    check_session(&s).unwrap();
}

/// The census Class holding six items: Member, Separator, Member.8, Member.9, Member.11 and Separator.10.
fn six_item_class() -> (Session, u32, Vec<u32>) {
    let (mut s, class) = template_class();
    let more: Vec<u32> = ["uml-class.member", "uml-class.member", "uml-class.separator"]
        .iter()
        .enumerate()
        .map(|(n, master)| dropped_mm(&mut s, master, (240.0, 40.0 + 20.0 * f64::from(u32::try_from(n).unwrap()))))
        .collect();
    run(&mut s, "list.insert", json!({ "list": class, "ids": more }));
    let was = items(&mut s, class);
    assert_eq!(was.len(), 6, "{was:?}");
    (s, class, was)
}

#[test]
fn cls_v30_a_duplicate_of_the_first_member_of_six_joins_second_right_after_its_source() {
    // Census (b): the middle rule would put the copy fourth, as a paste's goes; the source's list rule puts it second, 6.35 mm under its source.
    let (mut s, class, was) = six_item_class();
    let steps = undo_steps(&s);
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [was[0]] }));
    let new = ids_in(&made["ids"])[0];
    assert_eq!(items(&mut s, class), [was[0], new, was[1], was[2], was[3], was[4], was[5]], "second: {made}");
    near_mm("laid out under its source", at(&s, was[0]).3 - at(&s, new).3, 6.35);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Duplicate"));
    assert!(made.get("notes").is_none() && made.get("locked").is_none(), "nothing said: {made}");
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(items(&mut s, class), was, "one undo gives the six back");
    check_session(&s).unwrap();
}

#[test]
fn cls_v30_on_an_a2_landscape_page_a_duplicate_of_the_last_member_joins_fourth_though_its_step_is_past_the_band() {
    // Census (a): 594 mm wide, so the step is 17.82 mm and the copy's middle would be about 13.6 mm under the Class.
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"template": "uml_class", "units": "metric"}));
    run(&mut s, "page.size", json!({"preset": "a2"}));
    run(&mut s, "page.orientation", json!({"orientation": "landscape"}));
    let class = census_class(&mut s);
    near_mm("the A2 landscape page's step", paste_step(doc(&s), 1), 17.82);
    let was = items(&mut s, class);
    assert_eq!(was.len(), 3, "{was:?}");
    let steps = undo_steps(&s);
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [was[2]] }));
    let new = ids_in(&made["ids"])[0];
    assert_eq!(items(&mut s, class), [was[0], was[1], was[2], new], "fourth: {made}");
    near_mm("the Class", height(&s, class), 33.1285);
    near_mm("laid out under its source", at(&s, was[2]).3 - at(&s, new).3, 6.35);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(items(&mut s, class), was);
    check_session(&s).unwrap();
}

#[test]
fn cls_v30_a_duplicate_of_a_list_item_wherever_its_step_puts_it_joins_the_list_at_a_distance_given_too() {
    // The rule is the source's list, not a zone: dx and dy that put the copy far from the Class still give the place after the source.
    let (mut s, class, was) = six_item_class();
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [was[2]], "dx": mm(150.0), "dy": mm(-90.0) }));
    let new = ids_in(&made["ids"])[0];
    assert_eq!(items(&mut s, class), [was[0], was[1], was[2], new, was[3], was[4], was[5]], "{made}");
    check_session(&s).unwrap();
}

#[test]
fn cls_v30_several_items_duplicated_together_each_go_right_after_their_own_source_in_the_order_of_the_list() {
    // Our reading, not read: A, B, C, D, E, F with the first, the third and the last duplicated give A, A', B, C, C', D, E, F, F'.
    let (mut s, class, was) = six_item_class();
    let steps = undo_steps(&s);
    // The ids are named out of order: the copies follow the sources' order in the list, not the order named, and the answer holds them in the drawing's order.
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [was[5], was[0], was[2]] }));
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    let copies = ids_in(&made["ids"]);
    assert_eq!(copies.len(), 3, "{made}");
    let order = items(&mut s, class);
    assert_eq!(order.len(), 9, "{order:?}");
    for (source, copy) in [was[0], was[2], was[5]].into_iter().zip(&copies) {
        let place = order.iter().position(|id| *id == source).unwrap();
        assert_eq!(order.get(place + 1), Some(copy), "the copy of {source} follows it: {order:?}");
    }
    let without: Vec<u32> = order.iter().copied().filter(|id| !copies.contains(id)).collect();
    assert_eq!(without, was, "the others keep their order");
    check_session(&s).unwrap();
}

#[test]
fn cls_v30_a_duplicate_of_a_free_member_and_of_a_whole_class_is_as_before() {
    // A free Member is no list's item: it joins by its middle, in the box or the band. A Class is copied with its items, tied among themselves.
    let (mut s, class) = template_class();
    let was = items(&mut s, class);
    let free = dropped_mm(&mut s, "uml-class.member", (240.0, 40.0));
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [free] }));
    let copy = ids_in(&made["ids"])[0];
    assert!(names_no_list(&s, copy), "a free Member's copy far from every list stays free: {made}");
    assert_eq!(items(&mut s, class), was);
    // Into the box: a distance that puts the copy's middle on the first Member.
    let target = middle_mm(&s, was[0]);
    let now = middle_mm(&s, free);
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [free], "dx": mm(target.0 - now.0), "dy": mm(target.1 - now.1 - 1.0) }));
    let copy = ids_in(&made["ids"])[0];
    assert!(items(&mut s, class).contains(&copy), "a free Member's copy whose middle is in the box joins by its middle: {made}");
    let before = items(&mut s, class).len();
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [class] }));
    let ids = ids_in(&made["ids"]);
    assert_eq!(items(&mut s, class).len(), before, "the first Class is unchanged");
    assert!(ids.iter().any(|id| items(&mut s, *id).len() == before), "the copy of the Class holds its own items: {made}");
    check_session(&s).unwrap();
}

#[test]
fn cls_v30_a_duplicate_of_an_item_of_a_locked_class_takes_no_place_in_it() {
    // Lock Container: the class takes no item and loses none, so the copy stays free, as before.
    let (mut s, class) = template_class();
    let was = items(&mut s, class);
    run(&mut s, "container.lock", json!({ "ids": [class], "locked": true }));
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [was[2]] }));
    let copy = ids_in(&made["ids"])[0];
    assert_eq!(items(&mut s, class), was, "{made}");
    assert!(names_no_list(&s, copy), "the copy is free");
    check_session(&s).unwrap();
}

// ----: what never joins ----------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_whose_pin_is_guarded_or_that_says_do_not_contain_is_passed_over() {
    for form in FORMS {
        for (cell, formula) in [("PinX", "GUARD(7 in)"), ("PinY", "SETATREF(User.Spare)")] {
            let mut f = fx(form);
            let free = dropped(&mut f.s, "uml-class.member", 7.0, 2.0);
            run(&mut f.s, "sheet.set_cell", json!({ "id": free, "page": 1, "cell": cell, "formula": formula }));
            let e = f.s.execute("list.insert", &json!({ "list": 1, "ids": [free] })).unwrap_err();
            assert!(e.to_string().contains(&free.to_string()), "{form:?} {cell}: {e}");
        }
        let mut f = fx(form);
        let free = dropped(&mut f.s, "uml-class.member", 7.0, 2.0);
        run(&mut f.s, "sheet.set_cell", json!({ "id": free, "page": 1, "cell": "User.msvShapeCategories", "formula": "\"Member;DoNotContain\"" }));
        run(&mut f.s, "shape.move", json!({ "ids": [free], "dx": mid_x() - 7.0, "dy": down(13.0) - 2.0 }));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}: passed over, and nothing said");
        let e = f.s.execute("list.insert", &json!({ "list": 1, "ids": [free] })).unwrap_err();
        assert!(e.to_string().contains("DoNotContain"), "{form:?}: {e}");
    }
}

#[test]
fn a_class_with_lock_container_takes_and_loses_no_item_and_is_not_laid_out() {
    for form in FORMS {
        let mut f = fx(form);
        run(&mut f.s, "container.lock", json!({ "ids": [1], "locked": true }));
        assert_eq!(info(&mut f.s, 1)["laid"], false, "{form:?}");
        let new = dropped(&mut f.s, "uml-class.member", mid_x(), down(13.0));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}: takes none");
        assert_eq!(codes(doc(&f.s), new).get(&5), None, "{form:?}");
        let e = f.s.execute("list.insert", &json!({ "list": 1, "ids": [new] })).unwrap_err();
        assert!(e.to_string().contains("locked"), "{form:?}: {e}");
        let e = f.s.execute("list.reorder", &json!({ "list": 1, "ids": [8], "at": 1 })).unwrap_err();
        assert!(e.to_string().contains("locked"), "{form:?}: {e}");
        // A locked list loses none: the move of an item out of it is refused, as a move out of a locked container is (the rule).
        let e = f.s.execute("shape.move", &json!({ "ids": [8], "dx": 3.0, "dy": 0.0 })).unwrap_err();
        assert!(e.to_string().contains("moved out of it"), "{form:?}: {e}");
        let e = f.s.execute("shape.delete", &json!({ "ids": [8] })).unwrap_err();
        assert!(e.to_string().contains("deleted"), "{form:?}: {e}");
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}: loses none");
        assert_class_height(&format!("{form:?}: not laid out"), &f.s, 26.7785);
    }
}

/// "a delete of an item"; the Cut is the same rule: the last item of a Class with Lock Container on is cut by no form of `edit.cut`, as it
/// is deleted by none. The items stay, no undo step is made and the clipboard is as it was.
#[test]
fn a_cut_of_the_last_item_of_a_locked_class_is_refused_as_its_delete_is() {
    for form in FORMS {
        let mut f = fx(form);
        run(&mut f.s, "container.lock", json!({ "ids": [1], "locked": true }));
        let (page, steps, serial) = (on_page(&f.s), undo_steps(&f.s), f.s.copy_serial());
        for (cmd, done, params) in [
            ("shape.delete", "deleted", json!({ "ids": [8] })),
            ("edit.cut", "cut", json!({ "ids": [8] })),
            ("edit.cut", "cut", json!({ "ids": [8], "keep_clipboard": true })),
            ("edit.cut", "cut", json!({ "ids": [8], "copy_only": true })),
        ] {
            let words = f.s.execute(cmd, &params).unwrap_err().to_string();
            let wanted = format!("shape 8 is a member of the locked container 1, so it cannot be {done}: unlock the container first");
            assert!(words.contains(&wanted), "{form:?} {cmd} {params}: {words}");
        }
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}: loses none");
        assert_eq!((on_page(&f.s), undo_steps(&f.s), f.s.copy_serial()), (page, steps, serial), "{form:?}: nothing changed, nothing copied");
        assert!(f.s.clipboard().is_none(), "{form:?}");
    }
}

// ----: the width ----------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_width_written_on_the_class_is_followed_by_every_item() {
    // The Resize List handle is the master's: the ShapeSheet writes what it writes, the width and the pin that keeps the left edge.
    for form in FORMS {
        let mut f = fx(form);
        let steps = undo_steps(&f.s);
        let wide = |w: f64| {
            json!({ "writes": [
                { "page": 1, "id": 1, "cell": "Width", "formula": format!("{w} mm") },
                { "page": 1, "id": 1, "cell": "PinX", "formula": format!("{} mm", L * 25.4 + w / 2.0) },
            ] })
        };
        run(&mut f.s, "sheet.set_cells", wide(85.0));
        near_mm("left edge where it was", at(&f.s, 1).0 - L, 0.0);
        for id in [6, 7, 8] {
            near_mm(&format!("{form:?}: item {id}"), at(&f.s, id).2 - at(&f.s, id).0, 83.0);
            near_mm(&format!("{form:?}: item {id} left"), at(&f.s, id).0 - L, MARGIN_MM);
        }
        assert_eq!(undo_steps(&f.s), steps + 1, "{form:?}: one step");
        run(&mut f.s, "sheet.set_cells", wide(26.4313));
        near_mm("the least width", at(&f.s, 6).2 - at(&f.s, 6).0, 24.4313);
        // "-memberName" may wrap in so narrow a Member, which then grows: the list follows.
        assert_laid(&format!("{form:?}: narrow"), &mut f.s, 1, HEADER_MM);
    }
}

// ----: removing -------------------------------------------------------------------------------------------------------------------------------

/// The Class's height with one Member and its width: what it keeps when that Member leaves it (census answer).
const ONE_MEMBER_MM: f64 = HEADER_MM + 2.0 * MARGIN_MM + MEMBER_MM;

/// The Class lists nothing, is `height_mm` tall and as wide as it was, and its top edge is where it was.
fn assert_emptied(what: &str, s: &mut Session, height_mm: f64) {
    assert_eq!(items(s, 1), Vec::<u32>::new(), "{what}: no item");
    assert_class_height(what, s, height_mm);
    near_mm(&format!("{what}: width"), num(doc(s), 1, "Width"), CLASS_W_MM);
    near_mm(&format!("{what}: top edge"), at(s, 1).3 - T, 0.0);
}

#[test]
fn deleting_an_item_closes_the_gap_and_the_last_one_leaves_the_height() {
    for form in FORMS {
        let mut f = fx(form);
        let steps = undo_steps(&f.s);
        run(&mut f.s, "shape.delete", json!({ "ids": [7] }));
        assert_eq!(items(&mut f.s, 1), [6, 8], "{form:?}");
        assert_class_height(&format!("{form:?}"), &f.s, 25.7785);
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        assert_eq!(undo_steps(&f.s), steps + 1, "{form:?}: one step");
        run(&mut f.s, "shape.delete", json!({ "ids": [6, 8] }));
        assert_eq!(items(&mut f.s, 1), Vec::<u32>::new(), "{form:?}");
        assert_class_height(&format!("{form:?}: no item, the height of two items"), &f.s, 25.7785);
        near_mm("and as wide as it was", num(doc(&f.s), 1, "Width"), CLASS_W_MM);
        near_mm("its top edge", at(&f.s, 1).3 - T, 0.0);
        run(&mut f.s, "edit.undo", json!({}));
        run(&mut f.s, "edit.undo", json!({}));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
        assert_class_height(&format!("{form:?}"), &f.s, 26.7785);
        check_session(&f.s).unwrap();
    }
}

#[test]
fn deleting_each_item_shrinks_the_class_and_the_last_one_leaves_its_height() {
    // As census answer measured it: Member 6, Separator 7, Member 8, each deleted by itself in turn.
    for form in FORMS {
        let mut f = fx(form);
        let steps = undo_steps(&f.s);
        for (gone, left, want) in [(6, vec![7, 8], 20.4285), (7, vec![8], ONE_MEMBER_MM), (8, vec![], ONE_MEMBER_MM)] {
            let answer = run(&mut f.s, "shape.delete", json!({ "ids": [gone] }));
            assert_eq!((answer.get("says"), answer.get("locked")), (None, None), "{form:?} {gone}: no note, {answer}");
            assert_eq!(items(&mut f.s, 1), left, "{form:?} {gone}");
            assert_class_height(&format!("{form:?}: {gone} gone"), &f.s, want);
            assert_eq!(f.s.history().unwrap().next_undo_label(), Some("Delete"), "{form:?}");
        }
        assert_eq!(undo_steps(&f.s), steps + 3, "{form:?}: one step each");
        assert_emptied(&format!("{form:?}"), &mut f.s, ONE_MEMBER_MM);
        near_mm("the header stays", user_num(&f.s, 1, "HdrHgt"), HEADER_MM);
        for (back, items_then, want) in [(8, vec![8], ONE_MEMBER_MM), (7, vec![7, 8], 20.4285), (6, vec![6, 7, 8], 26.7785)] {
            run(&mut f.s, "edit.undo", json!({}));
            assert_eq!(items(&mut f.s, 1), items_then, "{form:?}: {back} back");
            assert_class_height(&format!("{form:?}: {back} back"), &f.s, want);
        }
        assert_laid(&format!("{form:?}: after the Undos"), &mut f.s, 1, HEADER_MM);
        check_session(&f.s).unwrap();
    }
}

#[test]
fn several_items_deleted_cut_or_moved_out_at_once_leave_the_height() {
    // (b), and the same by a cut and by a move.
    for form in FORMS {
        for command in ["shape.delete", "edit.cut", "shape.move"] {
            let out = |s: &mut Session, ids: &[u32]| match command {
                "shape.move" => run(s, command, json!({ "ids": ids, "dx": 3.0, "dy": 0.0 })),
                _ => run(s, command, json!({ "ids": ids })),
            };
            // The Separator first, then both Members.
            let mut f = fx(form);
            out(&mut f.s, &[7]);
            assert_class_height(&format!("{form:?} {command}: two items"), &f.s, 25.7785);
            out(&mut f.s, &[6, 8]);
            assert_emptied(&format!("{form:?} {command}: two at once"), &mut f.s, 25.7785);
            run(&mut f.s, "edit.undo", json!({}));
            assert_eq!(items(&mut f.s, 1), [6, 8], "{form:?} {command}");
            check_session(&f.s).unwrap();
            // The three items together.
            let mut f = fx(form);
            let steps = undo_steps(&f.s);
            out(&mut f.s, &[6, 7, 8]);
            assert_emptied(&format!("{form:?} {command}: three at once"), &mut f.s, 26.7785);
            assert_eq!(undo_steps(&f.s), steps + 1, "{form:?} {command}: one step");
            run(&mut f.s, "edit.undo", json!({}));
            assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?} {command}");
            assert_class_height(&format!("{form:?} {command}: undone"), &f.s, 26.7785);
            check_session(&f.s).unwrap();
        }
    }
}

/// A classifier with its one Member left (the Class of (a)), and beside it a second classifier with no item (`ID` 20).
fn one_member_class(form: Form) -> Fx {
    let (mut shapes, masters) = build(form, &Spec::default());
    let mut second = group_shape(L + 4.0, T, (mm(CLASS_W_MM), mm(EMPTY_MM)));
    second.id = 20;
    header_cells(&mut second);
    classifier_rows(&mut second);
    second.master = None;
    shapes.push(second);
    let mut f = session_of(form, shapes, masters);
    for gone in [6, 7] {
        run(&mut f.s, "shape.delete", json!({ "ids": [gone] }));
    }
    assert_eq!(items(&mut f.s, 1), [8], "{form:?}");
    assert_class_height(&format!("{form:?}: one Member"), &f.s, ONE_MEMBER_MM);
    f
}

#[test]
fn the_last_item_leaves_the_height_by_every_route() {
    // (a): whatever takes the last item out, the list keeps the height it had.
    for form in FORMS {
        for route in ["shape.delete", "edit.cut", "shape.move", "list.insert", "container.add_member", "a plain list"] {
            let mut f = one_member_class(form);
            // A list of no kind DiaCraft lays out takes a shape by `container.add_member` and has no rule of its own for it.
            let plain = (route == "a plain list").then(|| {
                let held = dropped(&mut f.s, "rectangle", 1.0, 2.0);
                (plain_list(&mut f.s, 1.0, &[held]), held)
            });
            let before = picture(&f.s);
            let steps = undo_steps(&f.s);
            match route {
                "shape.move" => run(&mut f.s, route, json!({ "ids": [8], "dx": 0.0, "dy": -2.0 })),
                "list.insert" => run(&mut f.s, route, json!({ "list": 20, "ids": [8] })),
                "container.add_member" => run(&mut f.s, route, json!({ "ids": [8], "container": 20 })),
                "a plain list" => run(&mut f.s, "container.add_member", json!({ "ids": [8], "container": plain.unwrap().0 })),
                _ => run(&mut f.s, route, json!({ "ids": [8] })),
            };
            assert_emptied(&format!("{form:?} {route}"), &mut f.s, ONE_MEMBER_MM);
            assert_eq!(undo_steps(&f.s), steps + 1, "{form:?} {route}: one step");
            if let Some((list, held)) = plain {
                // Both sides of the transfer: the plain list holds what it held and the Member, which names it.
                assert_eq!(codes(doc(&f.s), list).get(&2), Some(&vec![held, 8]), "{form:?} {route}");
                assert_eq!(codes(doc(&f.s), 8).get(&5), Some(&vec![list]), "{form:?} {route}");
            }
            if matches!(route, "list.insert" | "container.add_member") {
                assert_eq!(items(&mut f.s, 20), [8], "{form:?} {route}");
                assert_laid(&format!("{form:?} {route}: the second"), &mut f.s, 20, HEADER_MM);
            }
            run(&mut f.s, "edit.undo", json!({}));
            assert_eq!(picture(&f.s), before, "{form:?} {route}: one Undo");
            check_session(&f.s).unwrap();
        }
    }
}

#[test]
fn an_emptied_list_keeps_its_height_until_its_header_asks_for_more() {
    // After an edit: a list with no item is not laid out, and is never shorter than its header and both margins.
    for form in FORMS {
        let mut f = fx(form);
        run(&mut f.s, "shape.delete", json!({ "ids": [6, 7, 8] }));
        let write = |s: &mut Session, cell: &str, formula: String| {
            run(s, "sheet.set_cells", json!({ "writes": [{ "page": 1, "id": 1, "cell": cell, "formula": formula }] }))
        };
        let header =
            |s: &mut Session, shown: &str| run(s, "sheet.set_cell", json!({ "id": 1, "page": 1, "cell": "User.StereoType", "formula": shown }));
        write(&mut f.s, "Width", "80 mm".to_owned());
        assert_class_height(&format!("{form:?}: a width written"), &f.s, 26.7785);
        near_mm("the width written", num(doc(&f.s), 1, "Width"), 80.0);
        write(&mut f.s, "Height", "40 mm".to_owned());
        assert_class_height(&format!("{form:?}: a height written"), &f.s, 40.0);
        write(&mut f.s, "Height", format!("{EMPTY_MM} mm"));
        assert_class_height(&format!("{form:?}: header and margins written"), &f.s, EMPTY_MM);
        let top = at(&f.s, 1).3;
        let steps = undo_steps(&f.s);
        header(&mut f.s, "TRUE");
        assert_class_height(&format!("{form:?}: the header grows"), &f.s, SHOWN_HEADER_MM + 2.0 * MARGIN_MM);
        near_mm("its top edge", at(&f.s, 1).3 - top, 0.0);
        assert_eq!(undo_steps(&f.s), steps + 1, "{form:?}: one step");
        header(&mut f.s, "FALSE");
        assert_class_height(&format!("{form:?}: the header shrinks"), &f.s, SHOWN_HEADER_MM + 2.0 * MARGIN_MM);
        // A header that grows within the height changes nothing.
        write(&mut f.s, "Height", "40 mm".to_owned());
        header(&mut f.s, "TRUE");
        assert_class_height(&format!("{form:?}: room enough"), &f.s, 40.0);
        header(&mut f.s, "FALSE");
        // A height under the sum is raised to it.
        write(&mut f.s, "Height", "5 mm".to_owned());
        assert_class_height(&format!("{form:?}: too short"), &f.s, EMPTY_MM);
        // The next item that joins lays the list out again.
        let (x, y) = (num(doc(&f.s), 1, "PinX"), num(doc(&f.s), 1, "PinY"));
        let new = dropped(&mut f.s, "uml-class.separator", x, y);
        assert_eq!(items(&mut f.s, 1), [new], "{form:?}");
        assert_laid(&format!("{form:?}: joined"), &mut f.s, 1, HEADER_MM);
        assert_class_height(&format!("{form:?}: one Separator"), &f.s, HEADER_MM + 2.0 * MARGIN_MM + SEPARATOR_MM);
        check_session(&f.s).unwrap();
    }
}

// ----: heights --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_member_that_grows_with_its_text_moves_what_is_under_it() {
    for form in FORMS {
        let mut f = fx(form);
        let before = picture(&f.s);
        let steps = undo_steps(&f.s);
        run(&mut f.s, "shape.set_text", json!({ "id": 6, "text": "one\ntwo\nthree" }));
        let grown = height(&f.s, 6) - mm(MEMBER_MM);
        assert!(grown > mm(1.0), "{form:?}: the Member is taller: {grown}");
        near_mm("the Separator's top is the Member's bottom", at(&f.s, 6).1 - at(&f.s, 7).3, 0.0);
        assert_class_height(&format!("{form:?}"), &f.s, 26.7785 + grown * 25.4);
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        assert_eq!(undo_steps(&f.s), steps + 1, "{form:?}: the text edit's one step");
        run(&mut f.s, "edit.undo", json!({}));
        assert_eq!(picture(&f.s), before, "{form:?}");
        check_session(&f.s).unwrap();
    }
}

#[test]
fn a_header_turned_on_moves_the_items_down_and_off_moves_them_back() {
    for form in FORMS {
        let mut f = fx(form);
        run(&mut f.s, "sheet.set_cell", json!({ "id": 1, "page": 1, "cell": "User.StereoType", "formula": "TRUE" }));
        assert_class_height(&format!("{form:?} shown"), &f.s, 30.8368);
        near_mm("first item top", T - at(&f.s, 6).3, SHOWN_HEADER_MM + MARGIN_MM);
        assert_laid(&format!("{form:?}"), &mut f.s, 1, SHOWN_HEADER_MM);
        run(&mut f.s, "sheet.set_cell", json!({ "id": 1, "page": 1, "cell": "User.StereoType", "formula": "FALSE" }));
        assert_class_height(&format!("{form:?} hidden"), &f.s, 26.7785);
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
    }
}

// ----: lists that are no classifiers ---------------------------------------------------------------------------------------------------------------------

#[test]
fn lanes_wireframe_lists_and_entities_are_no_classifiers_and_a_member_dropped_on_them_lays_nothing_out() {
    let mut s = blank_session();
    run(&mut s, "swimlane.create", json!({ "x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2 }));
    let lanes = run(&mut s, "swimlane.info", json!({}))["structures"][0]["lane_list"].as_u64().unwrap();
    assert_eq!(info(&mut s, u32::try_from(lanes).unwrap())["kind"], "lanes");
    for master in ["ui-controls.list-box", "uml-database.entity"] {
        let mut s = blank_session();
        let id = dropped(&mut s, master, 4.0, 5.0);
        match s.execute("list.info", &json!({ "id": id })) {
            Ok(i) => assert_ne!(i["kind"], "classifier", "{master}: {i}"),
            Err(e) => assert!(e.to_string().contains("no list"), "{master}: {e}"),
        }
        let before: Vec<(u32, String, [f64; 4])> = picture(&s);
        let b = at(&s, id);
        dropped(&mut s, "uml-class.member", (b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0);
        let after = picture(&s);
        for row in &before {
            assert!(after.contains(row), "{master}: shape {} is left as it was", row.0);
        }
    }
}

#[test]
fn list_info_is_refused_for_a_shape_that_is_no_list() {
    let mut s = blank_session();
    let r = dropped(&mut s, "rectangle", 4.0, 5.0);
    let e = s.execute("list.info", &json!({ "id": r })).unwrap_err();
    assert!(matches!(e, EngineError::BadParams { .. }) && e.to_string().contains("no list"), "{e}");
}

// ----: a file's own list is left as it is until something changes it ------------------------------------------------------------------------------------

#[test]
fn opening_lays_nothing_out() {
    let spec = Spec { unlaid: true, ..Spec::default() };
    for form in FORMS {
        let (shapes, masters) = build(form, &spec);
        let want: Vec<(u32, f64, f64)> = shapes.iter().map(|s| (s.id, value(s.sheet.cell("PinX")), value(s.sheet.cell("PinY")))).collect();
        let f = session_of(form, shapes, masters);
        for (id, x, y) in want {
            near_mm(&format!("{form:?}: shape {id} PinX"), num(doc(&f.s), id, "PinX"), x * 25.4);
            near_mm(&format!("{form:?}: shape {id} PinY"), num(doc(&f.s), id, "PinY"), y * 25.4);
        }
        near_mm("Class height as the file holds it", height(&f.s, 1), 5.0);
    }
}

#[test]
fn a_drop_below_the_last_item_lays_the_list_out() {
    for form in FORMS {
        let mut f = fx(form);
        let below = at(&f.s, 8).1 - mm(0.3);
        let new = dropped(&mut f.s, "uml-class.member", mid_x(), below);
        assert_eq!(items(&mut f.s, 1), [6, 7, 8, new], "{form:?}: below the last item it is last");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        assert_class_height(&format!("{form:?}"), &f.s, 26.7785 + 6.35);
    }
}

fn value(cell: Option<&Cell>) -> f64 {
    cell.and_then(|c| c.value.as_ref()).and_then(|v| v.text().parse().ok()).unwrap_or(0.0)
}

// ----: the commands -------------------------------------------------------------------------------------------------------------------

#[test]
fn reorder_keeps_the_order_the_items_had_and_one_undo_gives_it_back() {
    for form in FORMS {
        let spec = Spec { items: vec![Item::Member, Item::Member, Item::Member, Item::Member], ..Spec::default() };
        let mut f = fx_of(form, &spec);
        let before = picture(&f.s);
        let steps = undo_steps(&f.s);
        // A, B, C, D with B and D moved to the first place, named in the other order: they keep the order they had.
        run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [9, 7], "at": 1 }));
        assert_eq!(items(&mut f.s, 1), [7, 9, 6, 8], "{form:?}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        assert_eq!(undo_steps(&f.s), steps + 1);
        run(&mut f.s, "edit.undo", json!({}));
        assert_eq!(picture(&f.s), before, "{form:?}");
        // The nearest valid place past either end.
        run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [6], "at": 99 }));
        assert_eq!(items(&mut f.s, 1), [7, 8, 9, 6], "{form:?}");
        run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [6], "at": 0 }));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8, 9], "{form:?}");
        let e = f.s.execute("list.reorder", &json!({ "list": 1, "ids": [1], "at": 1 })).unwrap_err();
        assert!(e.to_string().contains("no item"), "{form:?}: {e}");
    }
}

#[test]
fn insert_puts_at_the_place_passes_over_what_is_in_and_refuses_what_never_joins() {
    for form in FORMS {
        let mut f = fx(form);
        let a = dropped(&mut f.s, "uml-class.member", 7.0, 2.0);
        let b = dropped(&mut f.s, "uml-class.separator", 7.0, 3.0);
        let rectangle = dropped(&mut f.s, "rectangle", 7.0, 4.0);
        let before = picture(&f.s);
        let steps = undo_steps(&f.s);
        let r = run(&mut f.s, "list.insert", json!({ "list": 1, "ids": [a, b, 6], "at": 2 }));
        assert_eq!(items(&mut f.s, 1), [6, a, b, 7, 8], "{form:?}: {r}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        assert_eq!(undo_steps(&f.s), steps + 1);
        run(&mut f.s, "edit.undo", json!({}));
        assert_eq!(picture(&f.s), before, "{form:?}");
        run(&mut f.s, "list.insert", json!({ "list": 1, "ids": [a] }));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8, a], "{form:?}: the end");
        run(&mut f.s, "list.insert", json!({ "list": 1, "ids": [b], "at": -3 }));
        assert_eq!(items(&mut f.s, 1), [b, 6, 7, 8, a], "{form:?}: below 1 is 1");
        let e = f.s.execute("list.insert", &json!({ "list": 1, "ids": [rectangle] })).unwrap_err();
        assert!(e.to_string().contains("Member;Separator") && e.to_string().contains(&rectangle.to_string()), "{form:?}: {e}");
        let again = undo_steps(&f.s);
        run(&mut f.s, "list.insert", json!({ "list": 1, "ids": [b, 6] }));
        assert_eq!(undo_steps(&f.s), again, "{form:?}: nothing to do is no step");
    }
}

#[test]
fn add_member_naming_a_classifier_puts_at_the_end_and_lays_it_out() {
    for form in FORMS {
        let mut f = fx(form);
        let a = dropped(&mut f.s, "uml-class.member", 7.0, 2.0);
        let r = run(&mut f.s, "container.add_member", json!({ "ids": [a], "container": 1 }));
        assert_eq!(r["joined"], json!([{ "shape": a, "container": 1 }]), "{form:?}");
        assert_eq!(items(&mut f.s, 1), [6, 7, 8, a], "{form:?}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
    }
}

// ---- a shape is in one list: moving it to another takes it from the first (CodeRabbit s1-00 #8) --------------------------------------------------------------------

/// Locks the layer a shape is put on, a layer of its own.
fn lock_layer_of(s: &mut Session, id: u32) {
    run(s, "layer.add", json!({ "name": "Frozen" }));
    run(s, "layer.assign", json!({ "ids": [id], "layers": ["Frozen"] }));
    run(s, "layer.set", json!({ "layer": "Frozen", "lock": true }));
}

/// Writes a cell of a shape of page 1 by an edit of the model: a row the shape does not have is made.
fn put_cell(s: &mut Session, id: u32, addr: CellAddr, cell: Cell) {
    s.edit("test: put", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let at = (0..page.shapes.len()).find(|at| page.shapes.get(*at).unwrap().id == id).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        Arc::make_mut(&mut shape.sheet).set_cell(&addr, cell).unwrap();
        Ok(())
    })
    .unwrap();
}

/// A rectangle typed `List` that holds `items`, as a list of nothing DiaCraft lays out does: ties on both sides.
fn plain_list(s: &mut Session, x: f64, items: &[u32]) -> u32 {
    let list = dropped(s, "rectangle", x, 6.0);
    let kind = Cell::with_formula("\"List\"", Some(Value::from_text("List")));
    put_cell(s, list, CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value"), kind);
    put_cell(s, list, CellAddr::direct("Relationships"), tie_cell(&[(2, items)]));
    for item in items {
        put_cell(s, *item, CellAddr::direct("Relationships"), tie_cell(&[(5, &[list])]));
    }
    list
}

/// Two plain lists, `a` holding `x` and `b` holding `y`. → (session, x, a, b)
fn two_lists() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let x = dropped(&mut s, "rectangle", 2.0, 4.0);
    let y = dropped(&mut s, "rectangle", 6.0, 4.0);
    let a = plain_list(&mut s, 2.0, &[x]);
    let b = plain_list(&mut s, 6.0, &[y]);
    (s, x, a, b)
}

#[test]
fn a_shape_moved_to_another_list_is_named_by_the_first_no_longer() {
    let (mut s, x, a, b) = two_lists();
    run(&mut s, "container.add_member", json!({ "ids": [x], "container": b }));
    assert_eq!(codes(doc(&s), a).get(&2), None, "list {a} no longer names shape {x}: {:?}", codes(doc(&s), a));
    assert_eq!(codes(doc(&s), b).get(&2).map(Vec::len), Some(2));
    assert_eq!(codes(doc(&s), x).get(&5), Some(&vec![b]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(codes(doc(&s), a).get(&2), Some(&vec![x]));
}

#[test]
fn a_shape_is_not_taken_from_a_locked_list_or_one_on_a_locked_layer() {
    for layer in [false, true] {
        let (mut s, x, a, b) = two_lists();
        if layer {
            lock_layer_of(&mut s, a);
        } else {
            run(&mut s, "container.lock", json!({ "ids": [a], "locked": true }));
        }
        let before = doc(&s).clone();
        let e = s.execute("container.add_member", &json!({ "ids": [x], "container": b })).unwrap_err();
        assert!(e.to_string().contains(&x.to_string()) && e.to_string().contains(&a.to_string()), "layer {layer}: {e}");
        assert_eq!(*doc(&s), before, "layer {layer}: nothing changed");
    }
}

#[test]
fn a_lane_moved_to_another_list_leaves_the_lanes() {
    let mut s = blank_session();
    run(&mut s, "swimlane.create", json!({ "x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.0, "lanes": 3 }));
    let st = run(&mut s, "swimlane.info", json!({}))["structures"][0].clone();
    let lanes: Vec<u32> = st["lanes"].as_array().unwrap().iter().map(|l| u32::try_from(l["id"].as_u64().unwrap()).unwrap()).collect();
    let lane_list = u32::try_from(st["lane_list"].as_u64().unwrap()).unwrap();
    let y = dropped(&mut s, "rectangle", 6.0, 2.0);
    let b = plain_list(&mut s, 7.0, &[y]);
    // DiaCraft's lane says DoNotContain, so no call moves it: a file's lane names no such category.
    let category = Cell::with_formula("\"Lane\"", Some(Value::from_text("Lane")));
    put_cell(&mut s, lanes[1], CellAddr::in_row("User", None, RowKey::name("msvShapeCategories"), "Value"), category);
    run(&mut s, "container.add_member", json!({ "ids": [lanes[1]], "container": b }));
    assert_eq!(codes(doc(&s), lane_list).get(&2), Some(&vec![lanes[0], lanes[2]]), "the list of lanes no longer names it");
    // The lanes left close up.
    near_mm("the third lane moves up", at(&s, lanes[0]).1 - at(&s, lanes[2]).3, 0.0);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "container.lock", json!({ "ids": [lane_list], "locked": true }));
    let before = doc(&s).clone();
    let e = s.execute("container.add_member", &json!({ "ids": [lanes[1]], "container": b })).unwrap_err();
    assert!(e.to_string().contains("locked"), "{e}");
    assert_eq!(*doc(&s), before, "nothing changed");
}

#[test]
fn an_item_moved_to_another_classifier_leaves_the_first_and_is_not_taken_from_a_locked_one() {
    for form in FORMS {
        let (mut shapes, masters) = build(form, &Spec::default());
        let mut second = group_shape(L + 4.0, T, (mm(CLASS_W_MM), mm(EMPTY_MM)));
        second.id = 20;
        header_cells(&mut second);
        classifier_rows(&mut second);
        second.master = None;
        shapes.push(second);
        let mut f = session_of(form, shapes, masters);
        run(&mut f.s, "container.add_member", json!({ "ids": [8], "container": 20 }));
        assert_eq!(items(&mut f.s, 1), [6, 7], "{form:?}: the first no longer names it");
        assert_eq!(items(&mut f.s, 20), [8], "{form:?}");
        assert_eq!(codes(doc(&f.s), 8).get(&5), Some(&vec![20]), "{form:?}");
        assert_laid(&format!("{form:?} first"), &mut f.s, 1, HEADER_MM);
        assert_laid(&format!("{form:?} second"), &mut f.s, 20, HEADER_MM);
        for layer in [false, true] {
            let (mut shapes, masters) = build(form, &Spec::default());
            let mut second = group_shape(L + 4.0, T, (mm(CLASS_W_MM), mm(EMPTY_MM)));
            second.id = 20;
            header_cells(&mut second);
            classifier_rows(&mut second);
            second.master = None;
            shapes.push(second);
            let mut f = session_of(form, shapes, masters);
            if layer {
                lock_layer_of(&mut f.s, 1);
            } else {
                run(&mut f.s, "container.lock", json!({ "ids": [1], "locked": true }));
            }
            let before = doc(&f.s).clone();
            let e = f.s.execute("list.insert", &json!({ "list": 20, "ids": [8] })).unwrap_err();
            assert!(e.to_string().contains("locked"), "{form:?} layer {layer}: {e}");
            assert_eq!(*doc(&f.s), before, "{form:?} layer {layer}: nothing changed");
        }
    }
}

// ----: a list DiaCraft does not lay out has its order changed, and lanes are laid out -------------------------------------------------------------------------

#[test]
fn reorder_on_a_plain_list_changes_its_order_alone_and_on_lanes_lays_them_out() {
    let mut s = blank_session();
    let a = dropped(&mut s, "rectangle", 2.0, 4.0);
    let b = dropped(&mut s, "rectangle", 5.0, 4.0);
    let list = plain_list(&mut s, 7.0, &[a, b]);
    assert_eq!(info(&mut s, list)["kind"], "other");
    assert_eq!(info(&mut s, list)["laid"], false);
    let before: Vec<(f64, f64, f64, f64)> = [a, b].iter().map(|id| at(&s, *id)).collect();
    run(&mut s, "list.reorder", json!({ "list": list, "ids": [b], "at": 1 }));
    assert_eq!(items(&mut s, list), [b, a]);
    assert_eq!([at(&s, a), at(&s, b)].to_vec(), before, "nothing moved");

    let mut s = blank_session();
    run(&mut s, "swimlane.create", json!({ "x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.0, "lanes": 3 }));
    let st = run(&mut s, "swimlane.info", json!({}))["structures"][0].clone();
    let lanes: Vec<u32> = st["lanes"].as_array().unwrap().iter().map(|l| u32::try_from(l["id"].as_u64().unwrap()).unwrap()).collect();
    let lane_list = u32::try_from(st["lane_list"].as_u64().unwrap()).unwrap();
    let top = at(&s, lanes[0]).3;
    run(&mut s, "list.reorder", json!({ "list": lane_list, "ids": [lanes[2]], "at": 1 }));
    assert_eq!(items(&mut s, lane_list), [lanes[2], lanes[0], lanes[1]]);
    near_mm("the lane moved to the first place is at the top", at(&s, lanes[2]).3 - top, 0.0);
}

// ----: a classifier in a container -------------------------------------------------------------------------------------------------------

#[test]
fn a_container_round_a_class_holds_the_class_and_its_items() {
    for form in FORMS {
        let mut f = fx(form);
        let c = u32::try_from(run(&mut f.s, "container.add", json!({ "ids": [1] }))["id"].as_u64().unwrap()).unwrap();
        let mut held = members(&mut f.s, c);
        held.sort_unstable();
        assert_eq!(held, [1, 6, 7, 8], "{form:?}");
        for id in [1, 6, 7, 8] {
            assert_eq!(codes(doc(&f.s), id).get(&4), Some(&vec![c]), "{form:?}: shape {id} names the container");
        }
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
        // A Member dropped on the Class inside the container joins the Class, and the container holds it too.
        let new = dropped(&mut f.s, "uml-class.member", mid_x(), down(13.0));
        assert_eq!(items(&mut f.s, 1), [new, 6, 7, 8], "{form:?}");
        assert!(members(&mut f.s, c).contains(&new), "{form:?}");
        // The Member moved out of the Class leaves both.
        run(&mut f.s, "shape.move", json!({ "ids": [new], "dx": 4.0, "dy": 0.0 }));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
        assert!(!members(&mut f.s, c).contains(&new), "{form:?}");
        assert_eq!(codes(doc(&f.s), new).get(&4), None, "{form:?}");
        // The Class moved out takes its items with it.
        run(&mut f.s, "shape.move", json!({ "ids": [1], "dx": 4.5, "dy": 0.0 }));
        assert_eq!(members(&mut f.s, c), Vec::<u32>::new(), "{form:?}");
        for id in [1, 6, 7, 8] {
            assert_eq!(codes(doc(&f.s), id).get(&4), None, "{form:?}: shape {id}");
        }
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
        check_session(&f.s).unwrap();
    }
}

#[test]
fn a_container_is_fitted_to_the_class_it_holds_when_a_member_grows() {
    for form in FORMS {
        let mut f = fx(form);
        let c = u32::try_from(run(&mut f.s, "container.add", json!({ "ids": [1] }))["id"].as_u64().unwrap()).unwrap();
        let bottom = at(&f.s, 1).1;
        run(&mut f.s, "shape.set_text", json!({ "id": 6, "text": "one\ntwo\nthree\nfour\nfive\nsix" }));
        let (class, around) = (at(&f.s, 1), at(&f.s, c));
        assert!(class.1 < bottom - 1.0e-6, "{form:?}: the Class grew downwards: {class:?} from {bottom}");
        assert!(class.1 >= around.1 - 1.0e-6, "{form:?}: the Class {class:?} stays inside the container {around:?}");
        check_session(&f.s).unwrap();
    }
}

#[test]
fn a_class_moved_into_a_container_takes_its_items_in() {
    for form in FORMS {
        let mut f = fx(form);
        let c = u32::try_from(run(&mut f.s, "container.add", json!({ "x": 7.5, "y": 5.5, "width": 4.5, "height": 3.0 }))["id"].as_u64().unwrap())
            .unwrap();
        let middle = (at(&f.s, 1).1 + at(&f.s, 1).3) / 2.0;
        run(&mut f.s, "shape.move", json!({ "ids": [1], "dx": 7.5 - mid_x(), "dy": 5.5 - middle }));
        let mut held = members(&mut f.s, c);
        held.sort_unstable();
        assert_eq!(held, [1, 6, 7, 8], "{form:?}");
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
    }
}

// ----: the locks ------------------------------------------------------------------------------------------------------------------------------

fn lock_delete(s: &mut Session, id: u32) {
    run(s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "LockDelete", "formula": "1" }));
}

#[test]
fn a_class_selected_alone_goes_with_its_parts_and_its_items() {
    for form in FORMS {
        let mut f = fx(form);
        let steps = undo_steps(&f.s);
        let r = run(&mut f.s, "shape.delete", json!({ "ids": [1] }));
        assert_eq!(on_page(&f.s), Vec::<u32>::new(), "{form:?}: {r}");
        assert!(r.get("locked").is_none(), "{form:?}: {r}");
        assert_eq!(undo_steps(&f.s), steps + 1, "{form:?}");
        run(&mut f.s, "edit.undo", json!({}));
        assert_eq!(on_page(&f.s), [1, 6, 7, 8], "{form:?}");
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
    }
}

#[test]
fn a_class_with_a_locked_item_stays_with_it_and_gives_up_the_free_ones() {
    for form in FORMS {
        let mut f = fx(form);
        lock_delete(&mut f.s, 6);
        let steps = undo_steps(&f.s);
        let r = run(&mut f.s, "shape.delete", json!({ "ids": [1] }));
        assert_eq!(on_page(&f.s), [1, 6], "{form:?}: {r}");
        assert_eq!(ids_in(&r["locked"]), [1, 6], "{form:?}: {r}");
        assert_eq!(undo_steps(&f.s), steps + 1, "{form:?}: one step");
        assert_eq!(doc(&f.s).page(1).unwrap().shapes.get(0).unwrap().children.len(), 4, "{form:?}: with its parts");
        run(&mut f.s, "edit.undo", json!({}));
        assert_eq!(on_page(&f.s), [1, 6, 7, 8], "{form:?}");
    }
}

#[test]
fn a_class_with_its_own_lock_stays_with_its_parts_and_gives_up_its_items() {
    for form in FORMS {
        let mut f = fx(form);
        lock_delete(&mut f.s, 1);
        let steps = undo_steps(&f.s);
        run(&mut f.s, "shape.delete", json!({ "ids": [1] }));
        assert_eq!(on_page(&f.s), [1], "{form:?}");
        assert_eq!(doc(&f.s).page(1).unwrap().shapes.get(0).unwrap().children.len(), 4, "{form:?}");
        assert_eq!(undo_steps(&f.s), steps + 1, "{form:?}");
        run(&mut f.s, "edit.undo", json!({}));
        assert_eq!(on_page(&f.s), [1, 6, 7, 8], "{form:?}");
    }
}

#[test]
fn a_container_deleted_round_a_class_with_a_locked_item_leaves_that_item_alone() {
    for form in FORMS {
        for command in ["shape.delete", "edit.cut"] {
            let mut f = fx(form);
            let c = u32::try_from(run(&mut f.s, "container.add", json!({ "ids": [1] }))["id"].as_u64().unwrap()).unwrap();
            lock_delete(&mut f.s, 6);
            let before = on_page(&f.s);
            let steps = undo_steps(&f.s);
            run(&mut f.s, command, json!({ "ids": [c] }));
            assert_eq!(on_page(&f.s), [6], "{form:?} {command}");
            assert_eq!(codes(doc(&f.s), 6).get(&5), None, "{form:?} {command}: no tie to a list that went");
            assert_eq!(codes(doc(&f.s), 6).get(&4), None, "{form:?} {command}: and none to the container");
            assert_eq!(undo_steps(&f.s), steps + 1, "{form:?} {command}");
            run(&mut f.s, "edit.undo", json!({}));
            assert_eq!(on_page(&f.s), before, "{form:?} {command}: all nine shapes with their IDs");
            check_session(&f.s).unwrap();
        }
    }
}

// ---- the place of a drag (the window's drop preview) -----------------------------------------------------------------------------------------------------------------

#[test]
fn the_place_of_a_dragged_shape_is_the_list_the_place_and_a_bar_between_the_items() {
    for form in FORMS {
        let mut f = fx(form);
        let place = |s: &Session, y: f64, categories: &[&str], moving: &[u32]| list_place(doc(s), 1, (mid_x(), y), categories, moving).unwrap();
        // Above the Separator's middle: second place, the bar between the first Member and the Separator, across the inside.
        let sep_middle = (at(&f.s, 7).1 + at(&f.s, 7).3) / 2.0;
        let p = place(&f.s, sep_middle + mm(1.0), &["Member"], &[]).unwrap();
        assert_eq!((p.list, p.at), (1, 1), "{form:?}");
        near_mm("the bar's height", p.bar.0.1 - at(&f.s, 6).1, 0.0);
        near_mm("the bar is level", p.bar.0.1 - p.bar.1.1, 0.0);
        near_mm("across the inside", (p.bar.1.0 - p.bar.0.0).abs(), ITEM_W_MM);
        // Below the last item: the end.
        let end = place(&f.s, at(&f.s, 8).1 - mm(0.2), &["Separator"], &[]).unwrap();
        assert_eq!(end.at, 3, "{form:?}");
        // The shapes dragged are left out of the places, and are no target.
        let without = place(&f.s, at(&f.s, 8).1 - mm(0.2), &["Member"], &[6, 7]).unwrap();
        assert_eq!(without.at, 1, "{form:?}");
        assert_eq!(place(&f.s, down(13.0), &["Member"], &[1]), None, "{form:?}: a list being dragged takes nothing");
        assert_eq!(place(&f.s, down(13.0), &[], &[]), None, "{form:?}: a shape of no category the list requires");
        assert_eq!(place(&f.s, down(13.0), &["Member", "DoNotContain"], &[]), None, "{form:?}");
        assert_eq!(place(&f.s, 1.0, &["Member"], &[]), None, "{form:?}: not inside a list");
        assert_eq!(list_place(doc(&f.s), 1, (f64::NAN, 0.0), &["Member"], &[]).unwrap(), None);
        run(&mut f.s, "container.lock", json!({ "ids": [1], "locked": true }));
        assert_eq!(list_place(doc(&f.s), 1, (mid_x(), down(13.0)), &["Member"], &[]).unwrap(), None, "{form:?}: a locked list takes none");
    }
}

#[test]
fn a_list_on_a_locked_layer_is_left_as_it_is_and_takes_none() {
    for form in FORMS {
        let mut f = fx(form);
        lock_layer_of(&mut f.s, 1);
        assert_eq!(info(&mut f.s, 1)["laid"], false, "{form:?}");
        let new = dropped(&mut f.s, "uml-class.member", mid_x(), down(13.0));
        assert_eq!(items(&mut f.s, 1), [6, 7, 8], "{form:?}");
        assert_eq!(codes(doc(&f.s), new).get(&5), None, "{form:?}");
        let e = f.s.execute("list.insert", &json!({ "list": 1, "ids": [new] })).unwrap_err();
        assert!(e.to_string().contains("locked"), "{form:?}: {e}");
    }
}

#[test]
fn a_layout_that_would_move_an_item_on_a_locked_layer_is_refused_and_nothing_changes() {
    for form in FORMS {
        let mut f = fx(form);
        lock_layer_of(&mut f.s, 8);
        let before = doc(&f.s).clone();
        let e = f.s.execute("shape.delete", &json!({ "ids": [7] })).unwrap_err();
        assert!(e.to_string().contains("laid out"), "{form:?}: {e}");
        assert_eq!(*doc(&f.s), before, "{form:?}: nothing changed");
    }
}

#[test]
fn a_turned_item_goes_to_its_place_with_its_own_width_and_a_turned_class_is_not_laid_out() {
    for form in FORMS {
        let spec = Spec { unlaid: true, ..Spec::default() };
        let mut f = fx_of(form, &spec);
        run(&mut f.s, "sheet.set_cell", json!({ "id": 6, "page": 1, "cell": "FlipX", "formula": "TRUE" }));
        run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [6], "at": 1 }));
        near_mm(&format!("{form:?}: the flipped Member keeps its width"), num(doc(&f.s), 6, "Width"), 48.0);
        near_mm("and goes to the first place", T - at(&f.s, 6).3, HEADER_MM + MARGIN_MM);
        near_mm("its neighbour takes the width", num(doc(&f.s), 8, "Width"), ITEM_W_MM);

        let mut f = fx_of(form, &spec);
        run(&mut f.s, "sheet.set_cell", json!({ "id": 1, "page": 1, "cell": "Angle", "formula": "30 deg" }));
        let before = at(&f.s, 7);
        run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [6], "at": 1 }));
        assert_eq!(at(&f.s, 7), before, "{form:?}: a turned list is not laid out");
        assert_eq!(info(&mut f.s, 1)["laid"], false, "{form:?}");
    }
}

#[test]
fn a_list_that_names_a_shape_that_is_gone_lays_out_the_rest() {
    for form in FORMS {
        let (mut shapes, masters) = build(form, &Spec::default());
        direct(shapes.first_mut().unwrap(), "Relationships", tie_cell(&[(2, &[6, 99, 7, 8])]));
        let mut f = session_of(form, shapes, masters);
        run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [8], "at": 1 }));
        assert_eq!(info(&mut f.s, 1)["items"], json!([8, 6, 7]), "{form:?}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        assert_class_height(&format!("{form:?}"), &f.s, 26.7785);
        check_session(&f.s).unwrap();
    }
}

#[test]
fn a_member_with_no_height_formula_grows_with_its_text_and_never_shrinks() {
    // A Member whose height is a number, as an item of another program's file may be: the layout grows it to what its text needs. The built-in
    // Member's master gives its height a formula, so the test writes a number over it.
    for form in FORMS {
        let mut f = fx(form);
        let new = dropped(&mut f.s, "uml-class.member", mid_x(), down(13.0));
        run(&mut f.s, "sheet.set_cell", json!({ "id": new, "page": 1, "cell": "Height", "formula": "6.35 mm" }));
        run(&mut f.s, "shape.set_text", json!({ "id": new, "text": "one\ntwo\nthree" }));
        let grown = height(&f.s, new);
        assert!(grown > mm(MEMBER_MM) + mm(1.0), "{form:?}: {grown}");
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
        run(&mut f.s, "shape.set_text", json!({ "id": new, "text": "one" }));
        near_mm("never less than it was", height(&f.s, new), grown * 25.4);
        assert_laid(&format!("{form:?}"), &mut f.s, 1, HEADER_MM);
    }
}

#[test]
fn a_list_of_another_direction_lays_its_items_that_way() {
    let spec = Spec { items: vec![Item::Member, Item::Member], unlaid: true };
    let direction =
        |s: &mut Session, n: &str| run(s, "sheet.set_cell", json!({ "id": 1, "page": 1, "cell": "User.msvSDListDirection", "formula": n }));
    // 3, bottom to top: the first item is the lowest.
    let mut f = fx_of(Form::Ours, &spec);
    direction(&mut f.s, "3");
    run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [6], "at": 1 }));
    near_mm("the second Member lies on the first", at(&f.s, 7).1 - at(&f.s, 6).3, 0.0);
    near_mm("the second Member is under the header", T - at(&f.s, 7).3, HEADER_MM + MARGIN_MM);
    assert_class_height("bottom to top", &f.s, HEADER_MM + 2.0 * MARGIN_MM + 2.0 * MEMBER_MM);
    // 0, left to right: side by side under the header, each its own width.
    let mut f = fx_of(Form::Ours, &spec);
    direction(&mut f.s, "0");
    run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [6], "at": 1 }));
    near_mm("side by side", at(&f.s, 7).0 - at(&f.s, 6).2, 0.0);
    near_mm("each keeps its width", num(doc(&f.s), 6, "Width"), 48.0);
    near_mm("the list is as wide as both and the margins", num(doc(&f.s), 1, "Width"), 96.0 + 2.0 * MARGIN_MM);
    near_mm("its left edge", at(&f.s, 1).0 - L, 0.0);
    assert_class_height("left to right", &f.s, HEADER_MM + 2.0 * MARGIN_MM + MEMBER_MM);
}

#[test]
fn a_member_dropped_into_the_place_between_lists_goes_to_the_smaller_one() {
    for form in FORMS {
        let (mut shapes, masters) = build(form, &Spec::default());
        // A second, bigger classifier round the first: the first, the smaller one, wins.
        let mut outer = group_shape(L - 0.5, T + 0.5, (mm(CLASS_W_MM) + 1.0, mm(EMPTY_MM) + 1.5));
        outer.id = 20;
        header_cells(&mut outer);
        classifier_rows(&mut outer);
        outer.master = None;
        shapes.push(outer);
        let mut f = session_of(form, shapes, masters);
        let new = dropped(&mut f.s, "uml-class.member", mid_x(), down(13.0));
        assert_eq!(items(&mut f.s, 1).len(), 4, "{form:?}");
        assert!(items(&mut f.s, 1).contains(&new), "{form:?}");
        assert_eq!(items(&mut f.s, 20), Vec::<u32>::new(), "{form:?}");
    }
}

// ---- hostile and budget -------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_list_that_names_itself_a_shape_two_lists_name_and_odd_cells_are_taken_in_stride() {
    for form in FORMS {
        let (mut shapes, masters) = build(form, &Spec::default());
        // The Class names itself first, and a second Class names the first Class's Member too.
        direct(shapes.first_mut().unwrap(), "Relationships", tie_cell(&[(2, &[1, 6, 7, 8])]));
        let mut second = group_shape(L + 4.0, T, (mm(CLASS_W_MM), mm(EMPTY_MM)));
        second.id = 20;
        header_cells(&mut second);
        classifier_rows(&mut second);
        second.master = None;
        direct(&mut second, "Relationships", tie_cell(&[(2, &[6])]));
        user(&mut second, "msvSDListDirection", plain("7"));
        user(&mut second, "msvSDContainerMargin", plain("NaN"));
        shapes.push(second);
        let mut f = session_of(form, shapes, masters);
        let i = info(&mut f.s, 20);
        assert_eq!(i["direction"], json!(2.0), "{form:?}: a direction that is none reads as top to bottom");
        assert_eq!(i["margin"], json!(0.0), "{form:?}: {i}");
        run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [8], "at": 1 }));
        assert_eq!(items(&mut f.s, 1), [8, 6, 7], "{form:?}: the Class is no item of itself");
        // The first list in page order lays the shared Member out: the second leaves it out.
        run(&mut f.s, "sheet.set_cell", json!({ "id": 20, "page": 1, "cell": "User.StereoType", "formula": "TRUE" }));
        near_mm("the Member stays with the first list", at(&f.s, 6).0 - L, MARGIN_MM);
        check_session(&f.s).unwrap();
    }
}

#[test]
fn a_list_of_more_than_512_items_is_refused_in_words() {
    let spec = Spec { items: vec![Item::Member; 513], ..Spec::default() };
    let mut f = fx_of(Form::Ours, &spec);
    let before = on_page(&f.s);
    let e = f.s.execute("list.reorder", &json!({ "list": 1, "ids": [7], "at": 1 })).unwrap_err();
    assert!(e.to_string().contains("512"), "{e}");
    assert_eq!(on_page(&f.s), before);
}

/// The list reads, on a page of `n` filler rectangles and one classifier, of text edits of its first Member that leave its height as it was (so that the step after the edit finds nothing to
/// lay out), of one of a filler, and of one that makes the Member grow, which writes the Class's own height.
fn reads_of_text_edits(n: u32) -> (u64, u64, u64) {
    let (mut shapes, masters) = build(Form::Ours, &Spec::default());
    for k in 0..n {
        shapes.push(rect(100 + k, 8.0, 1.0, (0.2, 0.2)));
    }
    let mut f = session_of(Form::Ours, shapes, masters);
    let mut read = |id: u32, text: &str| {
        diacraft_doc::work::reset();
        run(&mut f.s, "shape.set_text", json!({ "id": id, "page": 1, "text": text }));
        diacraft_doc::work::list_reads()
    };
    read(6, "one");
    read(100, "a");
    let same = read(6, "two");
    let filler = read(100, "b");
    let grown = read(6, "one\ntwo\nthree");
    assert_laid("big page", &mut f.s, 1, HEADER_MM);
    (same, filler, grown)
}

#[test]
fn a_change_to_one_item_reads_a_bounded_part_of_a_big_page() {
    let (small, big) = (reads_of_text_edits(2_000), reads_of_text_edits(20_000));
    eprintln!("text edits (item, same height; filler; item that grows): {small:?} list reads on 2,000 shapes, {big:?} on 20,000");
    // The counter counts: an item's edit reads its list, and a growth walks the page, so the bounds below cannot pass on a counter that stands still.
    assert!(small.0 > 0 && big.0 > 0 && small.2 >= 2_000 && big.2 >= 20_000, "no read counted: {small:?} and {big:?}");
    // The step after an edit finds what it must lay out in the chunks the edit wrote alone: an edit of an item costs what an edit of any shape does and a few chunks more.
    let more = 6 * diacraft_doc::CHUNK as u64;
    assert!(big.0 <= small.0 + more && big.0 <= big.1 + more, "the item's edit reads the page: {small:?} and {big:?}");
    // The write of a group's own height walks the page once in the recalculation, as the write of any group's does: the growth costs that and no more.
    assert!(big.2 <= 20_000 + small.2 + more, "the layout reads the page more than once: {small:?} and {big:?}");
}

#[test]
fn the_names_of_a_classifier_and_a_member_stay_what_the_shape_says() {
    let mut f = fx(Form::Ours);
    assert_eq!(user_text(doc(&f.s), 1, "msvStructureType"), "List");
    assert_eq!(user_text(doc(&f.s), 1, "DiaCraftListDirection"), "", "no row of DiaCraft's is written on a classifier");
    run(&mut f.s, "list.reorder", json!({ "list": 1, "ids": [8], "at": 1 }));
    for row in ["DiaCraftListDirection", "DiaCraftSwimlane", "DiaCraftContainerStyle", "DiaCraftContainerLock"] {
        assert_eq!(user_text(doc(&f.s), 1, row), "", "{row}");
    }
}

// ---- for the shapes being moved: the bar agrees with what the drop does --------------------------------------------------------------------------

/// Where the insertion bar of the drag of `ids` by (`dx`, `dy`) inches would stand for the shape `id`, as the window asks it: read the drag once, hold the distance by the
/// shape's move locks, and ask where its middle would join. `copy` is a Ctrl-drag, whose originals stay.
fn bar_for(s: &Session, id: u32, ids: &[u32], (dx, dy): (f64, f64), copy: bool) -> bool {
    let drag = list_drag(doc(s), 1, ids, copy).unwrap();
    if drag.refused_at((dx, dy)) {
        return false;
    }
    let Some(mover) = drag.movers.iter().find(|m| m.id == id) else { return false };
    let Some(middle) = mover.goes((dx, dy)) else { return false };
    let words: Vec<&str> = mover.categories.iter().map(String::as_str).collect();
    let moving: &[u32] = if copy { &[] } else { ids };
    list_place(doc(s), 1, middle, &words, moving).unwrap().is_some()
}

/// The distance that takes the middle of `id` to the point `to`.
fn to_point(s: &Session, id: u32, (x, y): (f64, f64)) -> (f64, f64) {
    let b = at(s, id);
    (x - (b.0 + b.2) / 2.0, y - (b.1 + b.3) / 2.0)
}

/// The bar and the move say the same of whether `id` joins the Class 1: `want`. A refused move joins nothing.
fn assert_agrees(what: &str, f: &mut Fx, id: u32, ids: &[u32], delta: (f64, f64), want: bool) {
    assert_eq!(bar_for(&f.s, id, ids, delta, false), want, "{what}: the bar");
    let before = snapshot(&f.s);
    let moved = f.s.execute("shape.move", &json!({ "ids": ids, "dx": delta.0, "dy": delta.1 }));
    if moved.is_err() {
        assert_eq!(snapshot(&f.s), before, "{what}: a refused move changes nothing: {moved:?}");
    }
    let joined = items(&mut f.s, 1).contains(&id);
    assert_eq!(joined, want, "{what}: the move: {moved:?}");
}

/// A Member free on the page, away from the Class.
fn free_member(f: &mut Fx) -> u32 {
    dropped(&mut f.s, "uml-class.member", 7.0, 2.0)
}

fn inside() -> (f64, f64) {
    (mid_x(), down(13.0))
}

#[test]
fn a_free_member_has_a_bar_and_joins() {
    for form in FORMS {
        let mut f = fx(form);
        let id = free_member(&mut f);
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: a free Member"), &mut f, id, &[id], delta, true);
    }
}

#[test]
fn a_connector_a_callout_and_a_held_pin_that_name_member_have_no_bar_and_join_nothing() {
    let addr = |name: &str| CellAddr::in_row("User", None, RowKey::name(name), "Value");
    let text = |t: &str| Cell::with_formula(&format!("\"{t}\""), Some(Value::from_text(t)));
    for form in FORMS {
        // A connector that names Member.
        let mut f = fx(form);
        let c = u32::try_from(
            run(&mut f.s, "connector.add", json!({ "from": { "x": 6.0, "y": 2.0 }, "to": { "x": 8.0, "y": 2.0 } }))["id"].as_u64().unwrap(),
        )
        .unwrap();
        put_cell(&mut f.s, c, addr("msvShapeCategories"), text("Member"));
        let delta = to_point(&f.s, c, inside());
        assert_agrees(&format!("{form:?}: a connector"), &mut f, c, &[c], delta, false);
        // A callout.
        let mut f = fx(form);
        let id = free_member(&mut f);
        put_cell(&mut f.s, id, addr("msvStructureType"), text("Callout"));
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: a callout"), &mut f, id, &[id], delta, false);
        // A pin a formula holds: SETATREF takes the write and GUARD refuses the whole move.
        for held in ["SETATREF(User.Spare)", "GUARD(7 in)"] {
            let mut f = fx(form);
            let id = free_member(&mut f);
            run(&mut f.s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "PinX", "formula": held }));
            let delta = to_point(&f.s, id, inside());
            assert_agrees(&format!("{form:?}: PinX {held}"), &mut f, id, &[id], delta, false);
        }
    }
}

/// A shape whose own pin a GUARD holds refuses the whole move: a free Member moved with it has no bar either.
#[test]
fn a_move_that_a_guarded_pin_refuses_gives_no_bar_to_the_others() {
    for form in FORMS {
        let mut f = fx(form);
        let (id, guarded) = (free_member(&mut f), dropped(&mut f.s, "uml-class.member", 7.0, 1.0));
        run(&mut f.s, "sheet.set_cell", json!({ "id": guarded, "page": 1, "cell": "PinY", "formula": "GUARD(1 in)" }));
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: moved with a guarded pin"), &mut f, id, &[id, guarded], delta, false);
    }
}

#[test]
fn a_move_lock_holds_the_bar_where_the_shape_goes() {
    for form in FORMS {
        // Held left and right: the shape cannot reach the Class from the side.
        let mut f = fx(form);
        let id = free_member(&mut f);
        run(&mut f.s, "shape.protect", json!({ "ids": [id], "locks": { "move_x": true } }));
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: LockMoveX from the side"), &mut f, id, &[id], delta, false);
        // Held left and right, and above the Class already: the move down is free, and it joins.
        let mut f = fx(form);
        let id = dropped(&mut f.s, "uml-class.member", mid_x(), 9.0);
        run(&mut f.s, "shape.protect", json!({ "ids": [id], "locks": { "move_x": true } }));
        let delta = (3.0, down(13.0) - 9.0);
        assert_agrees(&format!("{form:?}: LockMoveX from above"), &mut f, id, &[id], delta, true);
        // Held both ways: nowhere to go.
        let mut f = fx(form);
        let id = free_member(&mut f);
        run(&mut f.s, "shape.protect", json!({ "ids": [id], "locks": { "move_x": true, "move_y": true } }));
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: both move locks"), &mut f, id, &[id], delta, false);
    }
}

/// A Member written into the box of the Class 1 (a ShapeSheet write is no move: it joins nothing), then given the Protection `locks`. → its id.
fn written_inside(f: &mut Fx, locks: &Json) -> u32 {
    let id = free_member(f);
    let (x, y) = inside();
    run(&mut f.s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "PinX", "formula": format!("{x} in") }));
    run(&mut f.s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "PinY", "formula": format!("{y} in") }));
    if locks.as_object().is_some_and(|l| !l.is_empty()) {
        run(&mut f.s, "shape.protect", json!({ "ids": [id], "locks": locks }));
    }
    assert!(!items(&mut f.s, 1).contains(&id), "a write in the ShapeSheet joins nothing");
    id
}

/// A shape that the move locks leave where it is, standing in a Class without being its item, does not join it in a move of several shapes, as
/// a move of it alone changes nothing; the bar shows none for it. With no lock it joins (so the shape does stand where one would).
#[test]
fn a_shape_the_locks_leave_where_it_is_joins_no_list_in_a_move_of_several() {
    for form in FORMS {
        let cases = [
            (json!({}), (0.1, 0.0), true),
            (json!({ "move_x": true, "move_y": true }), (0.1, 0.05), false),
            (json!({ "move_x": true }), (0.1, 0.0), false),
            (json!({ "move_y": true }), (0.0, 0.05), false),
        ];
        for (locks, delta, joins) in cases {
            let what = format!("{form:?}: {locks} moved by {delta:?}");
            let mut f = fx(form);
            let held = written_inside(&mut f, &locks);
            let free = dropped(&mut f.s, "uml-class.member", 9.0, 2.0);
            let (was, was_free) = (at(&f.s, held), at(&f.s, free));
            let steps = undo_steps(&f.s);
            assert_eq!(bar_for(&f.s, held, &[held, free], delta, false), joins, "{what}: the bar");
            run(&mut f.s, "shape.move", json!({ "ids": [held, free], "dx": delta.0, "dy": delta.1 }));
            assert_ne!(at(&f.s, free), was_free, "{what}: the free shape moved");
            assert_eq!(items(&mut f.s, 1).contains(&held), joins, "{what}: membership");
            if !joins {
                assert_eq!(at(&f.s, held), was, "{what}: it stays where it was");
            }
            assert_eq!(undo_steps(&f.s), steps + 1, "{what}: one step");
        }
    }
}

/// A held shape only does not arrive. It is still one of the shapes the move names, so a Class both move locks hold that is dragged with a Member takes it no more
/// than before, and the bar, which leaves the named shapes out, says the same.
#[test]
fn a_held_class_named_in_a_move_takes_no_new_item_and_the_bar_says_the_same() {
    for form in FORMS {
        let mut f = fx(form);
        run(&mut f.s, "shape.protect", json!({ "ids": [1], "locks": { "move_x": true, "move_y": true } }));
        let free = free_member(&mut f);
        let delta = to_point(&f.s, free, inside());
        assert_agrees(&format!("{form:?}: a held Class dragged with a Member"), &mut f, free, &[free, 1], delta, false);
    }
}

/// A second Class on the page, for the items of the first to be moved into. → its id.
fn second_class(f: &mut Fx) -> u32 {
    dropped(&mut f.s, "uml-class.class", 7.0, 5.0)
}

#[test]
fn an_item_of_a_locked_list_has_no_bar_and_the_move_that_takes_it_out_gives_none() {
    for form in FORMS {
        let mut f = fx(form);
        let other = second_class(&mut f);
        let free = free_member(&mut f);
        run(&mut f.s, "container.lock", json!({ "ids": [1], "locked": true }));
        let delta = to_point(&f.s, 6, (7.0, 4.8));
        assert!(!bar_for(&f.s, 6, &[6], delta, false), "{form:?}: an item of a locked list goes nowhere");
        let moved = f.s.execute("shape.move", &json!({ "ids": [6], "dx": delta.0, "dy": delta.1 }));
        assert!(moved.unwrap_err().to_string().contains("moved out of it"), "{form:?}");
        // Moved with it, the free Member that would have joined joins nothing: the move is refused.
        let delta = to_point(&f.s, free, (7.0, 4.8));
        assert!(bar_for(&f.s, free, &[free], delta, false), "{form:?}: alone it has a bar over Class {other}");
        assert!(!bar_for(&f.s, free, &[free, 6], delta, false), "{form:?}: with the locked item it has none");
        // A move that keeps the item inside its list is not refused.
        let drag = list_drag(doc(&f.s), 1, &[6], false).unwrap();
        assert!(!drag.refused_at((0.0, 0.01)) && drag.refused_at(delta), "{form:?}");
        // A copy of the item is no item of a list: it joins the other Class.
        let delta = to_point(&f.s, 6, (7.0, 4.8));
        assert!(bar_for(&f.s, 6, &[6], delta, true), "{form:?}: a copy-drag");
        run(&mut f.s, "shape.duplicate", json!({ "ids": [6], "dx": delta.0, "dy": delta.1 }));
        assert_eq!(items(&mut f.s, other).len(), 4, "{form:?}: the copy joined");
    }
}

#[test]
fn an_item_on_a_locked_layer_list_and_one_whose_class_moves_have_no_bar() {
    for form in FORMS {
        let mut f = fx(form);
        second_class(&mut f);
        let delta = to_point(&f.s, 6, (7.0, 4.8));
        assert!(!bar_for(&f.s, 6, &[1, 6], delta, false), "{form:?}: moved with its Class it stays an item of it");
        lock_layer_of(&mut f.s, 1);
        assert!(!bar_for(&f.s, 6, &[6], delta, false), "{form:?}: its list is on a locked layer, so it stays");
    }
}

#[test]
fn a_member_of_a_locked_container_moved_out_of_it_has_no_bar() {
    for form in FORMS {
        let mut f = fx(form);
        let free = free_member(&mut f);
        let c = u32::try_from(run(&mut f.s, "container.add", json!({ "ids": [free] }))["id"].as_u64().unwrap()).unwrap();
        run(&mut f.s, "container.lock", json!({ "ids": [c], "locked": true }));
        let delta = to_point(&f.s, free, inside());
        assert_agrees(&format!("{form:?}: moved out of a locked container"), &mut f, free, &[free], delta, false);
    }
}
