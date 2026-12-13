//! A classifier list **saved and opened again in the three formats**, a drawing in the reference app's own form of a dropped Class (eight shapes) read as a list, and
//! drawings that hold an older Class (the one-shape Class, 0.2.5's Class of compartments). The vectors are.
//! The reference's form is built here in code from the words of the spec and of (M12):
//! no file of the reference app is used, and every byte is DiaCraft's writer's.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Value as Calc};
use diacraft_doc::{
    Cell, CellAddr, CellName, Document, Links, Master, Owner, Page, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeType, SharedVec, Sheet,
    SheetRef, Text, TextPart, Value,
};
use diacraft_engine::Session;
use diacraft_engine::draw::container::{ListKind, list_kind};
use diacraft_engine::draw::shown_parts_with;
use diacraft_testkit::fixtures::blank_document;
use serde_json::{Value as Json, json};

use crate::container::{boxed, ties};
use crate::edit::doc;
use crate::odg_build::{Dir, Drawing, open_drawing, rect};
use crate::{blank_session, run, snapshot};

// ---- the geometry of a fresh drop, in millimetres --------------------------------------------------------------------------------------------------

/// The Class of the fixture: its left and top edges on the page, in inches.
const LEFT: f64 = 2.0;
const TOP: f64 = 9.0;
const CLASS_W: f64 = 65.0;
const CLASS_H: f64 = 26.7785;
const HEADER: f64 = 11.0785;
const MARGIN: f64 = 1.0;
const ITEM_W: f64 = CLASS_W - 2.0 * MARGIN;
const MEMBER_H: f64 = 6.35;
const SEPARATOR_H: f64 = 1.0;
/// The tolerance of a length of (0.002 mm), in inches.
const TOLERANCE: f64 = 0.002 / 25.4;

const CLASS: u32 = 1;
const PARTS: [u32; 4] = [2, 3, 4, 5];
const FIRST: u32 = 6;
const SEPARATOR: u32 = 7;
const SECOND: u32 = 8;
const ITEMS: [u32; 3] = [FIRST, SEPARATOR, SECOND];

/// The masters of the fixture, of the document that holds them (their `BaseID`s are not DiaCraft's: a file's own form is known by its cells).
const CLASS_MASTER: u32 = 2;
const MEMBER_MASTER: u32 = 3;
const SEPARATOR_MASTER: u32 = 4;
/// The `ID` of the group of a master, and of its parts: what a file of the reference holds its masters as.
const MASTER_GROUP: u32 = 5;
const MASTER_PARTS: [u32; 4] = [6, 7, 8, 9];

fn mm(v: f64) -> f64 {
    v / 25.4
}

// ---- building shapes by hand ---------------------------------------------------------------------------------------------------------------------------------

fn constant(v: f64) -> Cell {
    Cell::constant(Value::from_text(&format!("{v}")))
}

fn inches(v: f64) -> Cell {
    constant(v).with_unit("IN")
}

fn millimetres(v_mm: f64) -> Cell {
    constant(mm(v_mm)).with_unit("MM")
}

fn formula(text: &str, v: f64) -> Cell {
    Cell::with_formula(text, Some(Value::from_text(&format!("{v}")))).with_unit("IN")
}

fn set(shape: &mut Shape, name: &str, cell: Cell) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
}

fn user_cell(shape: &mut Shape, row: &str, cell: Cell) {
    Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell).unwrap();
}

fn user_text(shape: &mut Shape, row: &str, text: &str) {
    user_cell(shape, row, Cell::with_formula(&format!("\"{text}\""), Some(Value::from_text(text))));
}

fn user_number(shape: &mut Shape, row: &str, v: f64) {
    user_cell(shape, row, constant(v));
}

fn user_mm(shape: &mut Shape, row: &str, v_mm: f64) {
    user_cell(shape, row, millimetres(v_mm));
}

fn user_boolean(shape: &mut Shape, row: &str, v: bool) {
    let word = if v { "TRUE" } else { "FALSE" };
    user_cell(shape, row, Cell::with_formula(word, Some(Value::from_text(if v { "1" } else { "0" }))).with_unit("BOOL"));
}

/// A rectangle `w` by `h` inches, its pin at `(x, y)` in the middle of its box, drawn from its own size. `None` for no rectangle (a group, or a part that draws nothing).
fn shape(id: u32, (x, y): (f64, f64), (w, h): (f64, f64), drawn: bool) -> Shape {
    let mut made = Shape::new(id);
    made.kind = ShapeType::Shape;
    made.sheet = Arc::new(Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() });
    for (name, cell) in [
        ("PinX", inches(x)),
        ("PinY", inches(y)),
        ("Width", inches(w)),
        ("Height", inches(h)),
        ("LocPinX", formula("Width*0.5", w / 2.0)),
        ("LocPinY", formula("Height*0.5", h / 2.0)),
        ("Angle", constant(0.0)),
    ] {
        set(&mut made, name, cell);
    }
    if drawn {
        let mut section = Section::new("Geometry", Some(0));
        for (i, (fx, fy)) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)].into_iter().enumerate() {
            let mut row = Row {
                ix: Some(u32::try_from(i + 1).unwrap()),
                row_type: Some(Arc::from(if i == 0 { "MoveTo" } else { "LineTo" })),
                ..Row::default()
            };
            row.cells.insert(CellName::new("X"), formula(&format!("Width*{fx}"), w * fx));
            row.cells.insert(CellName::new("Y"), formula(&format!("Height*{fy}"), h * fy));
            section.rows.push(Arc::new(row));
        }
        Arc::make_mut(&mut made.sheet).sections.push(Arc::new(section));
    }
    made
}

fn with_text(mut made: Shape, words: &str) -> Shape {
    made.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    made
}

/// The three locks of the reference's classifier, its parts and its items (M9).
fn locks(made: &mut Shape) {
    for name in ["LockWidth", "LockHeight", "LockRotate"] {
        set(made, name, constant(1.0));
    }
}

/// Gives the shape its `Relationships` cell: a `SUM` of `DEPENDSON` calls, each its code and the shapes.
fn tied(mut made: Shape, calls: &[(u32, &[String])]) -> Shape {
    let parts: Vec<String> = calls
        .iter()
        .map(|(code, refs)| {
            let mut call = format!("DEPENDSON({code}");
            for r in *refs {
                call.push(',');
                call.push_str(r);
            }
            call.push(')');
            call
        })
        .collect();
    set(&mut made, "Relationships", Cell::with_formula(&format!("SUM({})", parts.join(",")), Some(Value::from_text("0"))));
    made
}

fn refs(ids: &[u32]) -> Vec<String> {
    ids.iter().map(|id| format!("Sheet.{id}!SheetRef()")).collect()
}

/// The rows of M12 on a Class.
fn class_rows(group: &mut Shape) {
    user_text(group, "msvStructureType", "List");
    user_number(group, "msvSDContainerResize", 2.0);
    user_boolean(group, "msvSDContainerNoRibbon", true);
    user_number(group, "msvSDListAlignment", 0.0);
    user_number(group, "msvSDListDirection", 2.0);
    for n in 1..=3 {
        user_number(group, &format!("msvSDListItemMaster{n}"), 254.0);
    }
    user_text(group, "msvSDListRequiredCategories", "Member;Separator");
    user_mm(group, "msvSDContainerMargin", MARGIN);
    user_number(group, "msvSDListSpacing", 0.0);
    user_boolean(group, "TemplateParm", false);
    user_mm(group, "TemplateParmHgt", 0.0);
    user_boolean(group, "StereoType", false);
    user_mm(group, "StereoTypeHgt", 5.6457);
    user_number(group, "TextOffset", 0.0);
    user_mm(group, "WidthMin", 26.4313);
    user_text(group, "EntityName", "ClassName");
    user_mm(group, "HdrHgt", HEADER);
    user_cell(group, "BackGrnd", Cell::with_formula("RGB(242,242,242)", Some(Value::from_text("#f2f2f2"))));
    user_number(group, "BackGrndLine", 0.0);
    user_boolean(group, "Test", false);
    user_number(group, "AdjustWidthIfNoMemberPresent", 0.0);
}

/// The group of the master `Class`: its four parts follow it by formulas, each holding `LockDelete` 1.
fn class_master() -> Master {
    let (w, h) = (mm(CLASS_W), mm(CLASS_H));
    let mut group = shape(MASTER_GROUP, (w / 2.0, h / 2.0), (w, h), false);
    group.kind = ShapeType::Group;
    class_rows(&mut group);
    locks(&mut group);
    group = with_text(group, "ClassName");
    let follow = |text: &str, v: f64| formula(&format!("GUARD({text})"), v);
    let (band, line) = (mm(HEADER), mm(5.6457));
    // The outline, the header band, the keyword line (hidden on a Class), the template parameter box (no size while hidden).
    let frames: [[(&str, f64); 4]; 4] = [
        [("Sheet.5!Width*0.5", w / 2.0), ("Sheet.5!Height*0.5", h / 2.0), ("Sheet.5!Width", w), ("Sheet.5!Height", h)],
        [
            ("Sheet.5!Width*0.5", w / 2.0),
            ("Sheet.5!Height-Sheet.5!User.HdrHgt*0.5", h - band / 2.0),
            ("Sheet.5!Width", w),
            ("Sheet.5!User.HdrHgt", band),
        ],
        [
            ("Sheet.5!Width*0.5", w / 2.0),
            ("Sheet.5!Height-Sheet.5!User.StereoTypeHgt*0.5", h - line / 2.0),
            ("Sheet.5!Width", w),
            ("Sheet.5!User.StereoTypeHgt", line),
        ],
        [("Sheet.5!Width*0.5", w / 2.0), ("Sheet.5!Height", h), ("0", 0.0), ("0", 0.0)],
    ];
    let words = ["", "", "\u{ab}Stereotype\u{bb}", "parameter"];
    let mut parts = Vec::new();
    for ((id, frame), text) in MASTER_PARTS.into_iter().zip(frames).zip(words) {
        let mut part = shape(id, (w / 2.0, h / 2.0), (w, h), true);
        for (name, (f, v)) in ["PinX", "PinY", "Width", "Height"].into_iter().zip(frame) {
            set(&mut part, name, follow(f, v));
        }
        set(&mut part, "LocPinX", formula("Width*0.5", frame[2].1 / 2.0));
        set(&mut part, "LocPinY", formula("Height*0.5", frame[3].1 / 2.0));
        set(&mut part, "LockDelete", constant(1.0));
        locks(&mut part);
        if !text.is_empty() {
            part = with_text(part, text);
        }
        parts.push(Arc::new(part));
    }
    group.children = SharedVec::from_vec(parts);
    Master {
        id: CLASS_MASTER,
        name: Some(Arc::from("Class")),
        name_u: Some(Arc::from("Class")),
        unique_id: Some(Arc::from("{7C3B9E10-52D4-4A8B-9E11-0F2C5A6D7E80}")),
        shapes: SharedVec::from_vec(vec![Arc::new(group)]),
        ..Master::default()
    }
}

/// A master of one shape under `name`, `w` by `h` millimetres, whose categories are `name` and whose words are `words`.
fn item_master(id: u32, name: &str, w: f64, h: f64, words: &str) -> Master {
    let (w, h) = (mm(w), mm(h));
    let mut one = shape(MASTER_GROUP, (w / 2.0, h / 2.0), (w, h), true);
    user_text(&mut one, "msvShapeCategories", name);
    user_number(&mut one, "ContainerMargin", 0.0);
    if name == "Member" {
        user_text(&mut one, "MemberName", words);
        user_mm(&mut one, "UserWidth", 48.0);
        user_boolean(&mut one, "IsInstance", true);
    } else {
        user_number(&mut one, "ItemIndex", -1.0);
    }
    locks(&mut one);
    if !words.is_empty() {
        one = with_text(one, words);
    }
    Master {
        id,
        name: Some(Arc::from(name)),
        name_u: Some(Arc::from(name)),
        unique_id: Some(Arc::from(format!("{{7C3B9E10-52D4-4A8B-9E11-0F2C5A6D7E{:02}}}", 80 + id).as_str())),
        shapes: SharedVec::from_vec(vec![Arc::new(one)]),
        ..Master::default()
    }
}

/// The Class instance of the page: its `ID` 1 and its parts 2 to 5, each naming its master shape. The instance holds its pin, its size and `calls` as its `Relationships`.
fn class_instance(left: f64, top: f64, calls: &[(u32, &[String])]) -> Shape {
    let (w, h) = (mm(CLASS_W), mm(CLASS_H));
    let mut group = Shape::new(CLASS);
    group.kind = ShapeType::Group;
    group.master = Some(CLASS_MASTER);
    group.name = Some(Arc::from("Class"));
    group.name_u = Some(Arc::from("Class"));
    group.sheet = Arc::new(Sheet::default());
    for (name, cell) in [("PinX", inches(left + w / 2.0)), ("PinY", inches(top - h / 2.0)), ("Width", inches(w)), ("Height", inches(h))] {
        set(&mut group, name, cell);
    }
    let children: Vec<Arc<Shape>> = PARTS
        .into_iter()
        .zip(MASTER_PARTS)
        .map(|(id, from)| {
            let mut part = Shape::new(id);
            part.kind = ShapeType::Shape;
            part.master_shape = Some(from);
            part.sheet = Arc::new(Sheet::default());
            Arc::new(part)
        })
        .collect();
    group.children = SharedVec::from_vec(children);
    tied(group, calls)
}

/// An item of the page: an instance of `master`, `h` millimetres tall, its top edge `under` millimetres below the Class's, 63 mm wide and 1 mm right of the Class's left edge.
fn item(id: u32, master: u32, name: &str, (left, top): (f64, f64), under: f64, h: f64) -> Shape {
    let (w, tall) = (mm(ITEM_W), mm(h));
    let mut one = Shape::new(id);
    one.kind = ShapeType::Shape;
    one.master = Some(master);
    one.name = Some(Arc::from(name));
    one.name_u = Some(Arc::from(name));
    one.sheet = Arc::new(Sheet::default());
    // The pin of the middle of its own box is held beside its size, as a file holds the value of an inherited formula that its own size changes (`LocPinX` of a 63 mm item of a 48 mm master).
    for (cell_name, cell) in [
        ("PinX", inches(left + mm(MARGIN) + w / 2.0)),
        ("PinY", inches(top - mm(under) - tall / 2.0)),
        ("Width", inches(w)),
        ("Height", inches(tall)),
        ("LocPinX", formula("Width*0.5", w / 2.0)),
        ("LocPinY", formula("Height*0.5", tall / 2.0)),
    ] {
        set(&mut one, cell_name, cell);
    }
    tied(one, &[(5, &refs(&[CLASS]))])
}

/// The three items of a fresh drop, tied to the Class at `(left, top)`.
fn fresh_items(at: (f64, f64)) -> Vec<Shape> {
    let first_top = HEADER + MARGIN;
    vec![
        item(FIRST, MEMBER_MASTER, "Member", at, first_top, MEMBER_H),
        item(SEPARATOR, SEPARATOR_MASTER, "Separator", at, first_top + MEMBER_H, SEPARATOR_H),
        item(SECOND, MEMBER_MASTER, "Member.8", at, first_top + MEMBER_H + SEPARATOR_H, MEMBER_H),
    ]
}

fn model(shapes: Vec<Shape>, masters: Vec<Master>) -> Document {
    let mut d = blank_document();
    for m in masters {
        d.add_master(m).unwrap();
    }
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    for one in shapes {
        page.shapes.push(Arc::new(one));
    }
    d
}

fn reference_masters() -> Vec<Master> {
    vec![
        class_master(),
        item_master(MEMBER_MASTER, "Member", 48.0, MEMBER_H, "-memberName"),
        item_master(SEPARATOR_MASTER, "Separator", 48.0, SEPARATOR_H, ""),
    ]
}

/// **The reference's dropped Class**: eight shapes, the group of four parts and the three items at page level, tied by codes 2 and 5 only.
fn reference_class() -> Document {
    let mut shapes = vec![class_instance(LEFT, TOP, &[(2, &refs(&ITEMS))])];
    shapes.extend(fresh_items((LEFT, TOP)));
    model(shapes, reference_masters())
}

/// The model written by DiaCraft's `.vsdx` writer and opened as a file. → the session, the folder (kept while the session works on the file) and the file's path.
fn opened(d: &Document) -> (Session, Dir, String) {
    let bytes = diacraft_vsdx::write(d, None).unwrap();
    let dir = Dir::new();
    let path = dir.write("classifier.vsdx", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, dir, path)
}

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

// ---- what a drawing says of a classifier ----------------------------------------------------------------------------------------------------------------------

fn six(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

fn rows(d: &Document, id: u32) -> BTreeMap<String, String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let res = Resolver::new(d);
    let found = res.effective_rows(&SheetRef::Shape(at), &SectionKey::new("User", None)).unwrap_or_default();
    found
        .iter()
        .map(|row| {
            let value = row
                .cells
                .iter()
                .find(|(n, _)| n.as_str() == "Value")
                .and_then(|(_, r)| r.value.cell?.value.as_ref().map(|v| v.number().map_or_else(|| v.text().to_owned(), |n| six(n).to_string())));
            (format!("{:?}", row.key), value.unwrap_or_default())
        })
        .collect()
}

fn words(d: &Document, id: u32) -> String {
    words_on(d, 1, id)
}

fn words_on(d: &Document, page: u32, id: u32) -> String {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}"));
    shown_parts_with(&Resolver::new(d), &at)
        .iter()
        .filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None })
        .collect::<String>()
        .trim()
        .to_owned()
}

fn lock_delete(d: &Document, id: u32) -> f64 {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct("LockDelete"))
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(0.0)
}

fn top_ids(d: &Document) -> Vec<u32> {
    d.pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect()
}

fn child_ids(d: &Document, id: u32) -> Vec<u32> {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    d.shape(&at).unwrap().children.iter().map(|c| c.id).collect()
}

/// The items `list.info` names, in its order.
fn listed(s: &mut Session, list: u32) -> Vec<u32> {
    let info = run(s, "list.info", json!({ "id": list }));
    assert_eq!(info["kind"], "classifier", "{info}");
    info["items"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

/// The shapes of the page a `Relationships` formula names under `code`, in its order (`Pages[...]` names a shape of another page and is not counted).
fn named(d: &Document, id: u32, code: u32) -> Vec<u32> {
    let formula = ties(d, id);
    let call = format!("DEPENDSON({code},");
    let Some(start) = formula.find(&call) else { return Vec::new() };
    let rest = &formula[start + call.len()..];
    let args = &rest[..rest.find("DEPENDSON(").unwrap_or(rest.len())];
    args.split(',').filter_map(|r| r.trim_start().strip_prefix("Sheet.")?.split('!').next()?.parse().ok()).collect()
}

/// The part of a `.vsdx` package whose name ends in `suffix` (the format's folder is left out of the names written here), with its name, or `None`.
fn vsdx_part(bytes: &[u8], suffix: &str) -> Option<(String, Vec<u8>)> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let name = package.parts().find(|n| n.ends_with(suffix)).map(str::to_owned)?;
    package.part(&name).map(|data| (name.clone(), data.to_vec()))
}

/// The effective formulas of the cells by which the part `id` of the group `class` follows it (`None` for a constant). A formula names the group by its master's `ID` (an instance reads it as the group)
/// or by its own `ID` of the page (a file that holds no master's formulas holds the page's name): both are written `GROUP!`. A formula that named neither would not follow it.
fn follows(d: &Document, class: u32, id: u32) -> Vec<Option<String>> {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let res = Resolver::new(d);
    ["PinX", "PinY", "Width", "Height"]
        .iter()
        .map(|name| {
            let found = res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name));
            let formula = found.and_then(|f| f.formula.cell.and_then(|c| c.formula.text().map(str::to_owned)));
            formula.map(|f| f.replace(&format!("Sheet.{class}!"), "GROUP!").replace(&format!("Sheet.{MASTER_GROUP}!"), "GROUP!"))
        })
        .collect()
}

/// The header band (part 2) and the outline follow their group when the group's `Width` is given anew: the formulas are not values. A part's box is in its group's own coordinates.
/// (The width, not the height: a classifier's height is its header and its items, which the layout writes again.)
fn assert_parts_follow(s: &mut Session, class: u32, what: &str) {
    let width = |s: &Session, id: u32| {
        let b = boxed(doc(s), id);
        b.2 - b.0
    };
    let grown = width(s, class) + mm(10.0);
    run(s, "sheet.set_cell", json!({"id": class, "page": 1, "cell": "Width", "formula": format!("{grown} in")}));
    for part in [PARTS[0], PARTS[1], PARTS[2]] {
        assert!((width(s, part) - grown).abs() < TOLERANCE, "{what}: part {part} takes the group's width: {} of {grown}", width(s, part));
    }
    run(s, "edit.undo", json!({}));
}

/// What a classifier of the four parts and three items says, in the way every format must give it back: its kind, its parts and their locks, its ties on both sides in order, its rows,
/// its words, and the boxes (to six places, as an `.odg` writes a length).
fn says(s: &Session, class: u32, items: &[u32]) -> Json {
    let d = doc(s);
    let parts = child_ids(d, class);
    let mut every = vec![class];
    every.extend_from_slice(items);
    let rounded = |id: u32| {
        let b = boxed(d, id);
        [six(b.0), six(b.1), six(b.2), six(b.3)]
    };
    let shapes: Vec<Json> = every
        .iter()
        .map(|id| json!({"id": id, "box": rounded(*id), "ties": ties(d, *id), "rows": rows(d, *id), "words": words(d, *id), "lock": lock_delete(d, *id)}))
        .collect();
    let of_parts: Vec<Json> = parts
        .iter()
        .map(|p| json!({"id": p, "lock": lock_delete(d, *p), "words": words(d, *p), "box": rounded(*p), "follows": follows(d, class, *p)}))
        .collect();
    json!({
        "kind": format!("{:?}", list_kind(d, 1, class).unwrap()),
        "page": top_ids(d),
        "parts": of_parts,
        "shapes": shapes,
    })
}

/// The reference's Class read from its own cells: a classifier list of three, whose parts hold `LockDelete` 1 and whose items hold none.
fn assert_reference_structure(s: &Session, what: &str) {
    let d = doc(s);
    assert_eq!(list_kind(d, 1, CLASS).unwrap(), Some(ListKind::Classifier), "{what}: the Class is a classifier list by its cells");
    assert_eq!(top_ids(d), [CLASS, FIRST, SEPARATOR, SECOND], "{what}: four shapes at page level");
    assert_eq!(child_ids(d, CLASS), PARTS, "{what}: a group of four parts");
    assert_eq!(named(d, CLASS, 2), ITEMS, "{what}: code 2 names the items in list order");
    assert!(named(d, CLASS, 1).is_empty() && named(d, CLASS, 4).is_empty(), "{what}: no other code: {}", ties(d, CLASS));
    for id in ITEMS {
        assert_eq!(named(d, id, 5), [CLASS], "{what}: item {id} names the list");
        assert!(named(d, id, 1).is_empty() && named(d, id, 4).is_empty(), "{what}: item {id}: {}", ties(d, id));
        assert_eq!(lock_delete(d, id), 0.0, "{what}: item {id}");
    }
    for id in PARTS {
        assert_eq!(lock_delete(d, id), 1.0, "{what}: part {id}");
    }
    assert_eq!(words(d, CLASS), "ClassName", "{what}: the name is the group's text");
    let heights = [MEMBER_H, SEPARATOR_H, MEMBER_H];
    let mut under = HEADER + MARGIN;
    for (id, tall) in ITEMS.into_iter().zip(heights) {
        let b = boxed(d, id);
        assert!((b.0 - LEFT - mm(MARGIN)).abs() < TOLERANCE, "{what}: item {id}: left {}", b.0);
        assert!((b.2 - b.0 - mm(ITEM_W)).abs() < TOLERANCE, "{what}: item {id}: width {}", b.2 - b.0);
        assert!((b.3 - (TOP - mm(under))).abs() < TOLERANCE, "{what}: item {id}: top {}", b.3);
        under += tall;
    }
    let class = boxed(d, CLASS);
    assert!((class.3 - class.1 - mm(CLASS_H)).abs() < TOLERANCE, "{what}: the Class is 26.78 mm tall");
}

// ----: the reference's eight-shape Class ------------------------------------------------------------------------------------------------------

#[test]
fn cls_v8_opening_a_reference_class_changes_no_cell() {
    let model = reference_class();
    let (s, dir, path) = opened(&model);
    let (read, _) = diacraft_vsdx::read(&dir.read("classifier.vsdx"), &diacraft_vsdx::Limits::default()).unwrap();
    let (got, want) = (doc(&s), &read);
    let page = |d: &Document| d.pages.get(0).unwrap().shapes.iter().cloned().collect::<Vec<Arc<Shape>>>();
    assert_eq!(page(got), page(want), "{path}: opening laid nothing out and wrote nothing");
    assert_eq!(
        got.masters.iter().cloned().collect::<Vec<_>>(),
        want.masters.iter().cloned().collect::<Vec<_>>(),
        "{path}: the file's masters are kept"
    );
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), 0, "opening is no edit");
    assert_reference_structure(&s, "opened .vsdx");
}

#[test]
fn cls_v8_a_member_dropped_below_the_last_item_of_a_reference_class_is_laid_out() {
    let (mut s, _dir, _path) = opened(&reference_class());
    assert_eq!(listed(&mut s, CLASS), ITEMS, "list.info in the file's order");
    let before = boxed(doc(&s), CLASS);
    let steps = s.history().map_or(0, |h| h.undo_len());
    let x = LEFT + mm(CLASS_W / 2.0);
    let new =
        run(&mut s, "shape.drop", json!({"master": "uml-class.member", "stencil": "uml-class", "page": 1, "x": x, "y": TOP - mm(CLASS_H - 0.5)}));
    let new = u32::try_from(new["id"].as_u64().unwrap()).unwrap();
    assert_eq!(listed(&mut s, CLASS), [FIRST, SEPARATOR, SECOND, new], "joined at the end");
    let after = boxed(doc(&s), CLASS);
    assert!((after.3 - before.3).abs() < TOLERANCE, "the top edge stays");
    assert!(((after.3 - after.1) - (before.3 - before.1) - mm(MEMBER_H)).abs() < TOLERANCE, "taller by the new Member: {after:?}");
    let joined = boxed(doc(&s), new);
    assert!((joined.2 - joined.0 - mm(ITEM_W)).abs() < TOLERANCE, "63 mm wide: {joined:?}");
    assert!((joined.3 - (TOP - mm(CLASS_H - MARGIN))).abs() < TOLERANCE, "under the last item: {joined:?}");
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1, "one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(listed(&mut s, CLASS), ITEMS);
    let back = boxed(doc(&s), CLASS);
    assert!((back.3 - back.1 - mm(CLASS_H)).abs() < TOLERANCE, "26.78 mm again");
}

#[test]
fn cls_v16_a_reference_class_saves_with_no_edit_as_the_same_page_part() {
    let (mut s, dir, path) = opened(&reference_class());
    let before = dir.read("classifier.vsdx");
    assert_reference_structure(&s, "opened");
    run(&mut s, "file.save", json!({}));
    let after = dir.read("classifier.vsdx");
    for part in ["/pages/page1.xml", "/masters/masters.xml", "/masters/master1.xml"] {
        let (was, now) = (vsdx_part(&before, part), vsdx_part(&after, part));
        assert!(was.is_some(), "{path}: the file holds {part}");
        assert_eq!(was, now, "{path}: {part} is written back unchanged");
    }
    let mut back = reopened(&path);
    assert_reference_structure(&back, "saved and opened again");
    assert_parts_follow(&mut back, CLASS, "vsdx");
    assert_eq!(listed(&mut back, CLASS), ITEMS, "list.info in the file's order");
}

// ----: DiaCraft's own dropped Class ----------------------------------------------------------------------------------------------------------------------

/// A Class dropped from the built-in stencil on a blank page. → (session, the classifier, its items in the order of the list)
fn dropped_class() -> (Session, u32, Vec<u32>) {
    let mut s = blank_session();
    let class = run(&mut s, "shape.drop", json!({"master": "uml-class.class", "stencil": "uml-class", "page": 1, "x": 4.0, "y": 6.0}));
    let class = u32::try_from(class["id"].as_u64().unwrap()).unwrap();
    let items = listed(&mut s, class);
    assert_eq!(items.len(), 3, "a drop makes three items");
    (s, class, items)
}

/// The names of the masters the items are instances of.
fn masters_of(d: &Document, ids: &[u32]) -> Vec<String> {
    ids.iter()
        .map(|id| {
            let at = d.find_shape(Owner::Page(1), *id).unwrap();
            let master = d.shape(&at).unwrap().master.and_then(|m| d.master(m)).unwrap_or_else(|| panic!("shape {id} has no master"));
            master.name_u.as_deref().unwrap_or_default().to_owned()
        })
        .collect()
}

#[test]
fn cls_v15_a_dropped_class_comes_back_from_a_vsdx_save() {
    let (mut s, class, items) = dropped_class();
    let dir = Dir::new();
    let path = dir.path("dropped.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = reopened(&path);
    let d = doc(&back);
    assert_eq!(child_ids(d, class).len(), 4, "a group of four parts");
    for part in child_ids(d, class) {
        assert_eq!(lock_delete(d, part), 1.0, "part {part}");
        let at = d.find_shape(Owner::Page(1), part).unwrap();
        let shape = d.shape(&at).unwrap();
        assert!(shape.master_shape.is_some(), "part {part} is an instance member naming its master shape");
    }
    assert_eq!(named(d, class, 2), items, "code 2 in list order, never sorted");
    assert_eq!(masters_of(d, &items), ["Member", "Separator", "Member"], "the items' masters are in the file");
    for id in &items {
        assert_eq!(named(d, *id, 5), [class]);
    }
    for id in std::iter::once(class).chain(items.iter().copied()) {
        assert!(named(d, id, 1).is_empty() && named(d, id, 4).is_empty(), "no code 1 or 4 outside a container: {}", ties(d, id));
    }
    assert_eq!(listed(&mut back, class), items);
    assert_eq!(words(doc(&back), class), "ClassName");
}

#[test]
fn cls_v15_a_classifier_in_a_container_writes_the_containers_ties_too() {
    let (mut s, class, items) = dropped_class();
    let frame = crate::container::add_container(&mut s, json!({"ids": [class], "heading": "Stage"}));
    let dir = Dir::new();
    let path = dir.path("contained.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let back = reopened(&path);
    let d = doc(&back);
    let mut want = vec![class];
    want.extend(&items);
    let mut held = named(d, frame, 1);
    held.sort_unstable();
    want.sort_unstable();
    assert_eq!(held, want, "the container names the list and each item");
    for id in &want {
        assert!(named(d, *id, 4).contains(&frame), "shape {id} names the container: {}", ties(d, *id));
    }
    assert_eq!(named(d, class, 2), items);
}

// ----: .odg and .diacraft ---------------------------------------------------------------------------------------------------------------------

#[test]
fn cls_v17_a_dropped_class_comes_back_from_an_odg_save() {
    let (mut s, class, items) = dropped_class();
    let want = says(&s, class, &items);
    let dir = Dir::new();
    let path = dir.path("dropped.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = reopened(&path);
    assert_eq!(listed(&mut back, class), items);
    assert_eq!(says(&back, class, &items), want);
    assert_eq!(words(doc(&back), class), "ClassName");
    let first = dir.read("dropped.odg");
    run(&mut back, "file.save", json!({}));
    assert!(dir.read("dropped.odg") == first, "saved again with no edit: the same bytes");
    assert_parts_follow(&mut back, class, "odg");
}

/// By the other route: a Class dropped into a drawing that was **opened from an `.odg`** and saved in its own file (the splice writer) shows its name when it is read again, and a
/// second save with no edit gives the same bytes.
#[test]
fn cls_v17_a_class_dropped_into_an_odg_drawing_and_saved_in_place_keeps_its_name() {
    let dir = Dir::new();
    let drawing = Drawing::new().page(&rect("A", (1.0, 1.0, 3.0, 2.0), "a"));
    let mut s = open_drawing(&dir, &drawing);
    let class = run(&mut s, "shape.drop", json!({"master": "uml-class.class", "stencil": "uml-class", "page": 0, "x": 4.0, "y": 6.0}));
    let class = u32::try_from(class["id"].as_u64().unwrap()).unwrap();
    let page = |s: &Session| doc(s).pages.get(0).unwrap().id;
    assert_eq!(words_on(doc(&s), page(&s), class), "ClassName", "the session shows the name");
    run(&mut s, "file.save", json!({}));
    let back = reopened(&dir.path("a.odg"));
    assert_eq!(words_on(doc(&back), page(&back), class), "ClassName", "the file shows the name");
    let first = dir.read("a.odg");
    let mut again = reopened(&dir.path("a.odg"));
    run(&mut again, "file.save", json!({}));
    assert!(dir.read("a.odg") == first, "saved again with no edit: the same bytes");
}

/// Across a reopen of each format: a Member is as tall as its words need, and at least its 6.35 mm. Three lines make it and its Class taller; one line again takes both back. (The `.odg`
/// writer holds a shape's frame as values: the master's height, which measures the words, must stay a formula.)
#[test]
fn a_member_read_from_each_format_is_as_tall_as_its_words_need() {
    for ext in ["vsdx", "diacraft", "odg"] {
        let (mut s, class, items) = dropped_class();
        let dir = Dir::new();
        let path = dir.path(&format!("words.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        let tall = |s: &Session, id: u32| {
            let b = boxed(doc(s), id);
            b.3 - b.1
        };
        let (member, whole) = (tall(&back, items[0]), tall(&back, class));
        run(&mut back, "shape.set_text", json!({"id": items[0], "text": "-one\n-two\n-three"}));
        let grown = tall(&back, items[0]) - member;
        assert!(grown > mm(2.0), "{ext}: the Member grows with three lines: by {grown}");
        assert!((tall(&back, class) - whole - grown).abs() < TOLERANCE, "{ext}: and its Class by as much");
        run(&mut back, "shape.set_text", json!({"id": items[0], "text": "-one"}));
        assert!((tall(&back, items[0]) - member).abs() < TOLERANCE, "{ext}: one line is 6.35 mm again: {}", tall(&back, items[0]));
        assert!((tall(&back, class) - whole).abs() < TOLERANCE, "{ext}: and the Class as it was: {}", tall(&back, class));
    }
}

#[test]
fn cls_v18_a_dropped_class_comes_back_from_a_diacraft_save() {
    let (mut s, class, items) = dropped_class();
    let want = says(&s, class, &items);
    let dir = Dir::new();
    let path = dir.path("dropped.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = reopened(&path);
    assert_eq!(says(&back, class, &items), want);
    assert_eq!(listed(&mut back, class), items);
    let first = dir.read("dropped.diacraft");
    run(&mut back, "file.save", json!({}));
    assert!(dir.read("dropped.diacraft") == first, "saved again with no edit: the same bytes");
}

// ---- the quick-style cells in each format ------------------------------------------------------------------------------------------------------------

/// What the shapes `ids` say of their quick style: the number, or the colour, of each cell names, and the formula where it has one.
fn quick_style_says(d: &Document, ids: &[u32]) -> Vec<String> {
    let cells = [
        CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"),
        CellAddr::direct("FillForegndTrans"),
        CellAddr::direct("QuickStyleType"),
        CellAddr::direct("QuickStyleVariation"),
        CellAddr::direct("QuickStyleLineMatrix"),
        CellAddr::direct("QuickStyleFillMatrix"),
        CellAddr::direct("QuickStyleEffectsMatrix"),
        CellAddr::in_section("Geometry", Some(0), "NoLine"),
    ];
    let mut said = Vec::new();
    for id in ids {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), *id).unwrap());
        for addr in &cells {
            let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
            let value = match diacraft_calc::evaluate(d, &CellAddress::new(at.clone(), addr.clone()), &mut ctx) {
                Calc::Number(q) => format!("{:.6}", q.stored),
                Calc::Color(c) => format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b),
                _ => "no value".to_owned(),
            };
            let formula = Resolver::new(d).resolve(&at, addr).and_then(|f| f.formula.cell).and_then(|c| c.formula.text()).map(str::to_owned);
            said.push(format!("shape {id}, {addr:?}: {value} {formula:?}"));
        }
    }
    said
}

/// The number the cell `name` of the shape `id` holds, and -1 where it holds none.
fn quick_number(d: &Document, id: u32, name: &str) -> f64 {
    let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let held = Resolver::new(d).resolve(&at, &CellAddr::direct(name)).and_then(|f| f.value.cell);
    held.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(-1.0)
}

#[test]
fn uc_r30_the_quick_style_cells_and_the_colours_come_back_from_each_format() {
    for ext in ["vsdx", "odg", "diacraft"] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"template": "uml_class", "units": "metric"}));
        let class = run(&mut s, "shape.drop", json!({"master": "uml-class.class", "stencil": "uml-class", "page": 1, "x": 4.0, "y": 6.0}));
        let class = u32::try_from(class["id"].as_u64().unwrap()).unwrap();
        let ids: Vec<u32> = std::iter::once(class).chain(listed(&mut s, class)).collect();
        let want = quick_style_says(doc(&s), &ids);
        let dir = Dir::new();
        let path = dir.path(&format!("colours.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let back = reopened(&path);
        let d = doc(&back);
        assert_eq!(quick_style_says(d, &ids), want, "{ext}");
        // The measured cells are the ones that came back: the Member's, the Separator's and the classifier's formulas.
        let (member, separator) = (ids[1], ids[2]);
        assert_eq!((quick_number(d, member, "QuickStyleVariation"), quick_number(d, member, "FillForegndTrans")), (6.0, 1.0), "{ext}: the Member");
        assert_eq!(quick_number(d, separator, "QuickStyleType"), 1.0, "{ext}: the Separator");
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), class).unwrap());
        for addr in [CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"), CellAddr::direct("FillForegndTrans")] {
            let formula = Resolver::new(d).resolve(&at, &addr).and_then(|f| f.formula.cell).and_then(|c| c.formula.text());
            assert_eq!(formula, Some("THEMEVAL()"), "{ext}: the classifier's {addr:?}");
        }
    }
}

/// Census, the owner's ruling (a): a Class with its Members, glued to an Interface by an association, saved as `.odg`, opened again and saved as `.odg` again: neither save
/// says a difference, and no Member comes back with a `FillBkgndTrans` (the reader gives a solid fill's one `draw:opacity` to the marks' cell alone) or with a changed `FillForegndTrans`.
#[test]
fn a_glued_class_with_members_saved_as_odg_twice_says_no_difference_and_its_members_read_back_with_no_ground_share() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "uml_class", "units": "metric"}));
    let mut drop = |master: &str, x: f64, y: f64| {
        let made = run(&mut s, "shape.drop", json!({"master": master, "stencil": "uml-class", "page": 1, "x": x, "y": y}));
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (class, interface) = (drop("uml-class.class", 4.0, 6.0), drop("uml-class.interface", 8.0, 3.0));
    run(&mut s, "connector.add", json!({"page": 1, "from": {"id": class, "point": 1}, "to": {"id": interface, "point": 0}}));
    // The Members of both classifiers (the items that are neither a Separator nor a part): the ones whose quick-style variation is the Member's 6.
    let members = |s: &mut Session| -> Vec<u32> {
        let mut found = Vec::new();
        for list in [class, interface] {
            for id in listed(s, list) {
                if quick_number(doc(s), id, "QuickStyleVariation") == 6.0 {
                    found.push(id);
                }
            }
        }
        found
    };
    let ids = members(&mut s);
    assert!(ids.len() >= 4, "two Members in each classifier: {ids:?}");
    for id in &ids {
        assert!(quick_number(doc(&s), *id, "FillBkgndTrans") < 0.5, "Member {id} of the session reads a fill background that is not clear");
    }
    let dir = Dir::new();
    let first = dir.path("members.odg");
    let said = run(&mut s, "file.save_as", json!({ "path": first }));
    assert_eq!(said["checked"]["classes"], json!([]), "the first save reads back as the drawing is: {said}");
    let mut back = reopened(&first);
    for id in &ids {
        assert_eq!(quick_number(doc(&back), *id, "FillForegndTrans"), 1.0, "Member {id}: the marks' share is the file's 100 %");
        assert!(quick_number(doc(&back), *id, "FillBkgndTrans") < 0.5, "Member {id} read back with a fill background that is not clear");
    }
    let second = dir.path("members-again.odg");
    let said = run(&mut back, "file.save_as", json!({ "path": second }));
    assert_eq!(said["checked"]["classes"], json!([]), "the file read again, saved again: {said}");
}

/// With the reference's own form: what its `.vsdx` held is the same after each format, and a second save with no edit gives the same bytes.
#[test]
fn a_reference_class_comes_back_from_odg_and_diacraft_and_a_second_save_is_no_edit() {
    for ext in ["odg", "diacraft"] {
        let (mut s, _first_dir, _) = opened(&reference_class());
        let want = says(&s, CLASS, &ITEMS);
        let dir = Dir::new();
        let path = dir.path(&format!("reference.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        assert_reference_structure(&back, ext);
        assert_eq!(says(&back, CLASS, &ITEMS), want, "{ext}");
        let first = dir.read(&format!("reference.{ext}"));
        run(&mut back, "file.save", json!({}));
        assert!(dir.read(&format!("reference.{ext}")) == first, "{ext}: saved again with no edit: the same bytes");
        assert_parts_follow(&mut back, CLASS, ext);
    }
}

/// `.vsdx` to `.odg` to `.diacraft` and back to `.vsdx` keeps the list as each format writes it.
#[test]
fn a_reference_class_keeps_its_list_across_the_formats() {
    let (mut s, _first_dir, _) = opened(&reference_class());
    let want = says(&s, CLASS, &ITEMS);
    let dir = Dir::new();
    for ext in ["odg", "diacraft", "vsdx"] {
        let path = dir.path(&format!("across.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        s = reopened(&path);
        assert_reference_structure(&s, ext);
        assert_eq!(says(&s, CLASS, &ITEMS), want, "after {ext}");
        assert_parts_follow(&mut s, CLASS, ext);
    }
    assert_eq!(listed(&mut s, CLASS), ITEMS);
}

// ---- hostile ------------------------------------------------------------------------------------------------------------------------------------------------------

/// A file whose Class names under code 2 a shape of another page, one shape twice, and 600 items: read and kept verbatim, not laid out, and refused in words by a command that would lay it
/// out.
#[test]
fn a_hostile_classifier_is_read_verbatim_and_not_laid_out() {
    let mut calls = refs(&[FIRST, FIRST]);
    calls.push("Pages[Page-2]!Sheet.1!SheetRef()".to_owned());
    calls.extend(refs(&(100..700).collect::<Vec<u32>>()));
    let mut shapes = vec![class_instance(LEFT, TOP, &[(2, &calls)])];
    shapes.push(item(FIRST, MEMBER_MASTER, "Member", (LEFT, TOP), HEADER + MARGIN, MEMBER_H));
    for id in 100..700u32 {
        shapes.push(item(id, MEMBER_MASTER, &format!("Member.{id}"), (LEFT + 4.0, TOP), HEADER + MARGIN, MEMBER_H));
    }
    let mut model = model(shapes, reference_masters());
    let mut second = Page::clone(model.pages.get(0).unwrap());
    second.id = 2;
    second.name = Arc::from("Page-2");
    second.name_u = Some(Arc::from("Page-2"));
    second.shapes = SharedVec::from_vec(vec![Arc::new(shape(1, (1.0, 1.0), (1.0, 1.0), true))]);
    model.pages.push(Arc::new(second));
    let (mut s, dir, path) = opened(&model);
    let want = ties(&model, CLASS);
    assert_eq!(ties(doc(&s), CLASS), want, "{path}: the cell is kept as the file held it");
    let before = dir.read("classifier.vsdx");
    run(&mut s, "file.save", json!({}));
    let page_part = "/pages/page1.xml";
    assert!(vsdx_part(&before, page_part).is_some(), "{path}: the file holds the page part");
    assert_eq!(vsdx_part(&dir.read("classifier.vsdx"), page_part), vsdx_part(&before, page_part));
    let before_command = snapshot(&s);
    let words = s.execute("list.insert", &json!({"list": CLASS, "ids": [FIRST], "page": 1})).unwrap_err().to_string();
    assert!(words.contains("512"), "said in words that DiaCraft does not lay out so many: {words}");
    assert_eq!(ties(doc(&s), CLASS), want, "{path}: nothing was rewritten");
    assert_eq!(snapshot(&s), before_command, "{path}: the refused command changed nothing");
}

// ---- old drawings -----------------------------------------------------------------------------------------------------------------------------

const OLD_BASE_ID: &str = "{D1AC0009-0000-4000-8000-000000000001}";

/// The attribute `BaseID` of `master`, set to `base`.
fn set_base_id(master: &mut Master, base: &str) {
    let mut pairs: Vec<(String, String)> = master.raw.iter().filter(|(n, _)| *n != "BaseID").map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
    pairs.push(("BaseID".to_owned(), base.to_owned()));
    master.raw = diacraft_doc::RawAttrs::from_pairs(pairs);
}

fn base_id(master: &Master) -> String {
    master.raw.get("BaseID").unwrap_or_default().to_owned()
}

/// A 0.2.5 drawing: a Class **group of compartments**, whose master is named `Class` and holds the `BaseID` the 0.2.5 Class had. The master is the test-only copy of the first batch's
/// (`stencil/synthetic/legacy/notation/uml_class.rs`) under the shipped name and identity.
fn old_class_of_compartments() -> Document {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "legacy.uml-class.class", "page": 1, "x": 4.0, "y": 6.0}));
    let mut made = s.document().unwrap().clone();
    let at = made
        .masters
        .iter()
        .position(|m| m.name_u.as_deref() == Some("Legacy Class"))
        .unwrap_or_else(|| panic!("{:?}", made.masters.iter().map(|m| m.name_u.clone()).collect::<Vec<_>>()));
    let master = Arc::make_mut(made.masters.get_mut(at).unwrap());
    master.name = Some(Arc::from("Class"));
    master.name_u = Some(Arc::from("Class"));
    set_base_id(master, OLD_BASE_ID);
    made
}

/// The one-shape Class: one shape typed `List` with `Member;Separator` required and the M12 rows, no item, under the old `BaseID`.
fn old_one_shape_class() -> Document {
    let (w, h) = (mm(CLASS_W), mm(CLASS_H));
    let mut one = shape(MASTER_GROUP, (w / 2.0, h / 2.0), (w, h), true);
    class_rows(&mut one);
    locks(&mut one);
    one = with_text(one, "ClassName");
    let mut master = Master {
        id: CLASS_MASTER,
        name: Some(Arc::from("Class")),
        name_u: Some(Arc::from("Class")),
        unique_id: Some(Arc::from("{7C3B9E10-52D4-4A8B-9E11-0F2C5A6D7E90}")),
        shapes: SharedVec::from_vec(vec![Arc::new(one)]),
        ..Master::default()
    };
    set_base_id(&mut master, OLD_BASE_ID);
    let mut instance = Shape::new(CLASS);
    instance.kind = ShapeType::Shape;
    instance.master = Some(CLASS_MASTER);
    instance.name = Some(Arc::from("Class"));
    instance.name_u = Some(Arc::from("Class"));
    instance.sheet = Arc::new(Sheet::default());
    for (name, cell) in [("PinX", inches(LEFT + w / 2.0)), ("PinY", inches(TOP - h / 2.0)), ("Width", inches(w)), ("Height", inches(h))] {
        set(&mut instance, name, cell);
    }
    model(vec![instance], vec![master])
}

/// `d` as a `.diacraft` file, opened. → the session and its folder.
fn saved_and_opened(d: Document) -> (Session, Dir) {
    let mut s = Session::with_test_document(d).unwrap();
    let dir = Dir::new();
    let path = dir.path("old.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    (reopened(&path), dir)
}

fn cells_of(d: &Document, id: u32) -> Arc<Shape> {
    let page = d.pages.iter().find(|p| !p.background).unwrap();
    page.shapes.iter().find(|sh| sh.id == id).cloned().unwrap_or_else(|| panic!("no shape {id}"))
}

fn named_class_masters(d: &Document) -> Vec<Arc<Master>> {
    d.masters.iter().filter(|m| m.name_u.as_deref() == Some("Class")).cloned().collect()
}

#[test]
fn cls_v21_a_0_2_5_class_opens_unchanged_is_no_list_and_takes_no_member() {
    let made = old_class_of_compartments();
    let id = top_ids(&made)[0];
    let (mut s, _dir) = saved_and_opened(made.clone());
    assert_eq!(cells_of(doc(&s), id), cells_of(&made, id), "no cell changed by opening");
    assert_eq!(list_kind(doc(&s), 1, id).unwrap(), None, "no list");
    let refused = s.execute("list.info", &json!({"id": id})).unwrap_err().to_string();
    assert!(refused.contains("list"), "refused in words: {refused}");
    let b = boxed(doc(&s), id);
    let member = run(
        &mut s,
        "shape.drop",
        json!({"master": "uml-class.member", "stencil": "uml-class", "page": 1, "x": (b.0 + b.2) / 2.0, "y": (b.1 + b.3) / 2.0}),
    );
    let member = u32::try_from(member["id"].as_u64().unwrap()).unwrap();
    assert!(ties(doc(&s), member).is_empty(), "the Member stands over it as a free shape");
    assert!(ties(doc(&s), id).is_empty(), "the old Class holds nothing");
}

#[test]
fn cls_v19_a_new_drop_into_a_0_2_5_drawing_adds_a_second_master_and_leaves_the_old_one() {
    let (mut s, dir) = saved_and_opened(old_class_of_compartments());
    let old = top_ids(doc(&s))[0];
    assert_new_drop_beside(&mut s, &dir, old);
}

#[test]
fn cls_v26_a_new_drop_into_a_one_shape_class_drawing_adds_a_second_master_and_leaves_the_old_one() {
    let (mut s, dir) = saved_and_opened(old_one_shape_class());
    assert_new_drop_beside(&mut s, &dir, CLASS);
}

/// A drop of the new Class into a drawing that holds an old one (`BaseID` ordinal 1) adds a document master of ordinal 42, makes a classifier of four parts with three
/// items, and leaves the old master and the old instance as they were; the `.diacraft` save keeps both, and so do `.vsdx` and `.odg` (two masters named `Class`).
fn assert_new_drop_beside(s: &mut Session, dir: &Dir, old: u32) {
    let before_masters = named_class_masters(doc(s));
    assert_eq!(before_masters.len(), 1);
    let before_shape = cells_of(doc(s), old);
    let new = run(s, "shape.drop", json!({"master": "uml-class.class", "stencil": "uml-class", "page": 1, "x": 7.0, "y": 3.0}));
    let new = u32::try_from(new["id"].as_u64().unwrap()).unwrap();
    assert_eq!(listed(s, new).len(), 3, "a classifier with three items");
    assert_eq!(child_ids(doc(s), new).len(), 4, "of four parts");
    let masters = named_class_masters(doc(s));
    assert_eq!(masters.len(), 2, "the old master stays beside the new one: {masters:?}");
    assert_eq!(masters[0], before_masters[0], "the old master's sheet is unchanged");
    assert!(base_id(&masters[1]).ends_with("00000000002A}"), "ordinal 42: {}", base_id(&masters[1]));
    assert_eq!(cells_of(doc(s), old), before_shape, "the old instance's cells are unchanged");
    for ext in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("both.{ext}"));
        run(s, "file.save_as", json!({ "path": path }));
        let back = reopened(&path);
        let found = named_class_masters(doc(&back));
        assert_eq!(found.len(), 2, "{ext}: both masters named Class survive: {found:?}");
        assert_eq!(base_id(&found[0]), OLD_BASE_ID, "{ext}");
        assert_eq!(list_kind(doc(&back), 1, new).unwrap(), Some(ListKind::Classifier), "{ext}");
        if ext == "diacraft" {
            assert_eq!(cells_of(doc(&back), old), before_shape, "{ext}: byte for byte");
        }
    }
}

#[test]
fn cls_v22_a_one_shape_class_opens_unchanged_and_a_member_dropped_on_it_joins() {
    let made = old_one_shape_class();
    let (mut s, _dir) = saved_and_opened(made.clone());
    assert_eq!(cells_of(doc(&s), CLASS), cells_of(&made, CLASS), "no cell changed by opening");
    assert_eq!(listed(&mut s, CLASS), Vec::<u32>::new(), "a classifier list with no item");
    let b = boxed(doc(&s), CLASS);
    let member = run(
        &mut s,
        "shape.drop",
        json!({"master": "uml-class.member", "stencil": "uml-class", "page": 1, "x": (b.0 + b.2) / 2.0, "y": (b.1 + b.3) / 2.0}),
    );
    let member = u32::try_from(member["id"].as_u64().unwrap()).unwrap();
    assert_eq!(listed(&mut s, CLASS), [member]);
    let after = boxed(doc(&s), CLASS);
    assert!((after.3 - b.3).abs() < TOLERANCE, "the top edge stays");
    assert!((after.3 - after.1 - mm(HEADER + MARGIN + MEMBER_H + MARGIN)).abs() < TOLERANCE, "11.0785 + 1 + 6.35 + 1 mm: {after:?}");
}

// ----: the corner pin through the formats ------------------------------------------------------------------------------------------------

/// A cell of the shape `id` of the page `page`, as it works out.
fn number_on(s: &Session, page: u32, id: u32, cell: &str) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}"));
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(f64::NAN)
}

/// The pin cells of the shape: `PinX`, `PinY`, `LocPinX`, `LocPinY`.
fn pin_cells(s: &Session, page: u32, id: u32) -> [f64; 4] {
    ["PinX", "PinY", "LocPinX", "LocPinY"].map(|cell| number_on(s, page, id, cell))
}

#[track_caller]
fn assert_pins(got: [f64; 4], want: [f64; 4], what: &str) {
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1.0e-6), "{what}: PinX, PinY, LocPinX, LocPinY {got:?}, want {want:?}");
}

/// The corners of the shape's box on the page.
fn corners(s: &Session, page: u32, id: u32) -> [(f64, f64); 4] {
    diacraft_engine::draw::shape_corners(doc(s), page, id).unwrap_or_else(|| panic!("no shape {id}"))
}

#[track_caller]
fn assert_corners(got: [(f64, f64); 4], want: [(f64, f64); 4], what: &str) {
    assert!(got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6), "{what}: {got:?}, want {want:?}");
}

#[test]
fn cls_r14_the_corner_pin_and_the_header_bands_top_middle_pin_come_back_from_each_format() {
    for ext in ["vsdx", "diacraft", "odg"] {
        let (mut s, class, items) = dropped_class();
        let band = child_ids(doc(&s), class)[1];
        let want = says(&s, class, &items);
        let (had_class, had_band) = (pin_cells(&s, 1, class), pin_cells(&s, 1, band));
        // The classifier's pin is its bottom left corner, the band's its top middle.
        assert_pins(had_class, [corners(&s, 1, class)[0].0, corners(&s, 1, class)[0].1, 0.0, 0.0], ext);
        assert!((had_band[3] - number_on(&s, 1, band, "Height")).abs() < 1.0e-9, "{ext}: {had_band:?}");
        let dir = Dir::new();
        let path = dir.path(&format!("pins.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let back = reopened(&path);
        assert_pins(pin_cells(&back, 1, class), had_class, ext);
        assert_pins(pin_cells(&back, 1, band), had_band, ext);
        assert_eq!(says(&back, class, &items), want, "{ext}");
    }
}

/// The glue of the page: the shape and part each connector end is tied to, by the name of the shape.
fn glue_of(s: &Session, page: u32) -> Vec<(String, Option<u32>)> {
    let d = doc(s);
    let found = d.pages.iter().find(|p| p.id == page).unwrap();
    let name = |id: u32| found.shapes.iter().find(|sh| sh.id == id).and_then(|sh| sh.name_u.as_deref().map(str::to_owned)).unwrap_or_default();
    let mut out: Vec<_> = found.connects.iter().map(|c| (name(c.to_sheet), c.to_part)).collect();
    out.sort();
    out
}

/// Drops a Class in `s`'s page `page` and glues a connector to it as `how` says (`"shape"`, `"point"` or `"classes"`: an association between two classes). → the classifiers.
fn class_with_a_line(s: &mut Session, page: u32, how: &str) -> Vec<u32> {
    let drop = |s: &mut Session, master: &str, x: f64, y: f64| {
        let made = run(s, "shape.drop", json!({"master": master, "stencil": "uml-class", "page": page, "x": x, "y": y}));
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let class = drop(s, "uml-class.class", 4.0, 6.0);
    let mut classes = vec![class];
    let from = match how {
        "point" => json!({"id": class, "point": 1}),
        _ => json!({"id": class}),
    };
    let to = if how == "classes" {
        let other = drop(s, "uml-class.interface", 8.0, 3.0);
        classes.push(other);
        json!({"id": other})
    } else {
        json!({"x": 7.0, "y": 2.0})
    };
    run(s, "connector.add", json!({"page": page, "from": from, "to": to}));
    classes
}

/// An association is normal in a class diagram: an `.odg` Save As of a drawing that holds one reads back every classifier's corner pin, boxes, glue and list, and says nothing of it: no check
/// card (a difference found by reading the file back) and no note of a frame not kept. A classifier with no name is told the same.
#[test]
fn cls_r14_a_glued_classifier_saved_as_an_odg_keeps_its_corner_pin_and_says_nothing_of_it() {
    for how in ["shape", "point", "classes"] {
        for named in [true, false] {
            let what = format!("{how}, named {named}");
            let mut s = blank_session();
            let classes = class_with_a_line(&mut s, 1, how);
            if !named {
                run(&mut s, "shape.set_text", json!({"id": classes[0], "page": 1, "text": ""}));
            }
            let had: Vec<_> = classes.iter().map(|id| (pin_cells(&s, 1, *id), corners(&s, 1, *id))).collect();
            let glue = glue_of(&s, 1);
            assert!(!glue.is_empty(), "{what}: the line is glued");
            let dir = Dir::new();
            let path = dir.path("glued.odg");
            let saved = run(&mut s, "file.save_as", json!({ "path": path }));
            assert_eq!(saved["checked"]["classes"], json!([]), "{what}: the file reads back as the drawing is: {saved}");
            assert_eq!(saved["warnings"], json!([]), "{what}: {saved}");
            let back = reopened(&path);
            for (id, (pins, boxed)) in classes.iter().zip(&had) {
                assert_pins(pin_cells(&back, 1, *id), *pins, &what);
                assert_corners(corners(&back, 1, *id), *boxed, &what);
                assert_eq!(list_kind(doc(&back), 1, *id).unwrap(), Some(ListKind::Classifier), "{what}");
            }
            assert_eq!(glue_of(&back, 1), glue, "{what}");
        }
    }
}

/// The same for a save into an `.odg` that was opened (the splice writer), where the classifiers are new to the file.
#[test]
fn cls_r14_a_glued_classifier_saved_into_an_opened_odg_keeps_its_corner_pin_and_says_nothing_of_it() {
    for how in ["shape", "point", "classes"] {
        for named in [true, false] {
            let what = format!("{how}, named {named}");
            let dir = Dir::new();
            let path = dir.path("glued.odg");
            let mut base = blank_session();
            run(&mut base, "file.save_as", json!({ "path": path }));
            let mut s = reopened(&path);
            let page = doc(&s).pages.get(0).unwrap().id;
            let classes = class_with_a_line(&mut s, page, how);
            if !named {
                run(&mut s, "shape.set_text", json!({"id": classes[0], "page": page, "text": ""}));
            }
            let had: Vec<_> = classes.iter().map(|id| (pin_cells(&s, page, *id), corners(&s, page, *id))).collect();
            let glue = glue_of(&s, page);
            let saved = run(&mut s, "file.save", json!({}));
            assert_eq!(saved["warnings"], json!([]), "{what}: {saved}");
            let back = reopened(&path);
            let page = doc(&back).pages.get(0).unwrap().id;
            for (id, (pins, boxed)) in classes.iter().zip(&had) {
                assert_pins(pin_cells(&back, page, *id), *pins, &what);
                assert_corners(corners(&back, page, *id), *boxed, &what);
                assert_eq!(list_kind(doc(&back), page, *id).unwrap(), Some(ListKind::Classifier), "{what}");
            }
            assert_eq!(glue_of(&back, page), glue, "{what}");
        }
    }
}
