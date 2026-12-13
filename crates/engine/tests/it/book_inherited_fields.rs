//! **A text a shape inherits from its master shows the shape's own field values** (the
//! last sentence). The characters stored in the master's `fld` are the master's own displayed form; an instance, or a member
//! of one, that holds no `Text` shows its own `Field` row of the same `IX`, its `Value` through its `Format`. Every reader of the text a shape shows reads it so:
//! the renderer (window, PNG, SVG, PDF), the editors, Find, copy as text, and `text.update_fields`, which refreshes the instance's row and writes no `Text`.
//!
//! The vectors are the spec's, built in code: a master **Tag**, a group (master shape 5) with a Shape Data row `Label` and two members, member 6 whose text is
//! one field reading `Sheet.5!Prop.Label` and member 7 with the literal text `Tag`; two instances, group 10 (`Amber parcel`) and group 20 (`Blue parcel`).

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, SectionKey, TextPart, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::{shown_parts_with, shown_text_view, text_view};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::stencil_open::Dir;
use crate::{blank_session, check_session, run};

const TAG: u32 = 1;
const KEY: u32 = 2;

/// `F="Inh"` with a cached text value of its own.
fn text_inherited(value: &str) -> Cell {
    Cell::inherited(Some(Value::from_text(value))).with_unit("STR")
}

/// `F="Inh"` with a cached value of its own and no unit.
fn inherited(value: &str) -> Cell {
    Cell::inherited(Some(Value::from_text(value)))
}

fn constant(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

fn field(ix: u32, cell: &str) -> CellAddr {
    CellAddr::in_row("Field", None, RowKey::Ix(ix), cell)
}

fn prop(row: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), "Value")
}

fn user(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

fn placed(b: ShapeBuilder, pin: (&str, &str), size: (&str, &str)) -> ShapeBuilder {
    let half = |s: &str| format!("{}", s.parse::<f64>().unwrap() / 2.0);
    b.cell("PinX", pin.0)
        .cell("PinY", pin.1)
        .cell("Width", size.0)
        .cell("Height", size.1)
        .cell("LocPinX", &half(size.0))
        .cell("LocPinY", &half(size.1))
}

/// A field row of a master's shape: `Value` (formula and cached value, with `unit`), `Format` and `Type`.
fn field_row(b: ShapeBuilder, ix: u32, formula: &str, cached: &str, unit: Option<&str>, format: &str, kind: &str) -> ShapeBuilder {
    let value = Cell::with_formula(formula, Some(Value::from_text(cached)));
    let value = match unit {
        Some(u) => value.with_unit(u),
        None => value,
    };
    b.set(field(ix, "Value"), value).set(field(ix, "Format"), constant(format).with_unit("STR")).set(field(ix, "Type"), constant(kind))
}

/// The master **Tag**: group 5 (2 in by 1 in) with `Prop.Label` = `Plain tag`; member 6 (upper half) whose text is one field of `IX` 0 reading
/// `Sheet.5!Prop.Label` with `Format` `@` and `Type` 0 and stored characters `Plain tag`; member 7 (lower half) with the text `Tag`.
fn tag_master() -> MasterBuilder {
    let upper = field_row(placed(ShapeBuilder::new(6), ("1", "0.75"), ("2", "0.5")), 0, "Sheet.5!Prop.Label", "Plain tag", Some("STR"), "@", "0")
        .text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("Plain tag") }]);
    tag_group(upper)
}

/// **Tag** with member 6's text and rows `upper` gives.
fn tag_group(upper: ShapeBuilder) -> MasterBuilder {
    let lower = placed(ShapeBuilder::new(7), ("1", "0.25"), ("2", "0.5")).text("Tag");
    let group = placed(ShapeBuilder::new(5), ("1", "0.5"), ("2", "1"))
        .group()
        .set(prop("Label"), constant("Plain tag").with_unit("STR"))
        .set(prop("Size"), constant("1"))
        .child(upper)
        .child(lower);
    MasterBuilder::new().name("Tag").shape(group)
}

/// An instance of **Tag** at `(x, 9 in)`: group `id` with its own `Label` when given, member `id + 1` of master shape 6 (with a `Field` row 0 cached `label`,
/// `F` `Inh`, when `with_row`) and member `id + 2` of master shape 7. No member holds a `Text`.
fn tag_instance(id: u32, x: &str, label: Option<&str>, with_row: bool) -> ShapeBuilder {
    let mut upper = ShapeBuilder::new(id + 1).master_shape(6);
    if with_row && let Some(label) = label {
        upper = upper.set(field(0, "Value"), text_inherited(label));
    }
    let mut group = ShapeBuilder::new(id).master(TAG).group().cell("PinX", x).cell("PinY", "9");
    if let Some(label) = label {
        group = group.set(prop("Label"), constant(label).with_unit("STR"));
    }
    group.child(upper).child(ShapeBuilder::new(id + 2).master_shape(7))
}

/// A blank drawing on a portrait page (the spec's places are on one: 8.5 in by 11 in) given the masters and, on its first page, `shapes`.
fn session_with(masters: Vec<(u32, MasterBuilder)>, shapes: Vec<ShapeBuilder>) -> Session {
    let mut page = PageBuilder::new();
    for shape in shapes {
        page = page.shape(shape);
    }
    let mut built = DocBuilder::new().page(1, page);
    for (id, master) in masters {
        built = built.master(id, master);
    }
    let built = built.build();
    let mut s = blank_session();
    s.edit("test: the vectors", |d| {
        d.masters = built.masters.clone();
        let into = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut into.sheet);
        sheet.set_cell(&CellAddr::direct("PageWidth"), constant("8.5").with_unit("IN")).unwrap();
        sheet.set_cell(&CellAddr::direct("PageHeight"), constant("11").with_unit("IN")).unwrap();
        for shape in built.pages.get(0).unwrap().shapes.iter() {
            into.shapes.push(Arc::clone(shape));
        }
        Ok(())
    })
    .unwrap();
    s
}

/// The drawing: two instances whose upper members hold a `Field` row 0 cached `Amber parcel` and `Blue parcel`.
fn v1() -> Session {
    session_with(vec![(TAG, tag_master())], vec![tag_instance(10, "2", Some("Amber parcel"), true), tag_instance(20, "5", Some("Blue parcel"), true)])
}

/// The drawing: as V1, with no `Field` row on the members.
fn v2() -> Session {
    session_with(
        vec![(TAG, tag_master())],
        vec![tag_instance(10, "2", Some("Amber parcel"), false), tag_instance(20, "5", Some("Blue parcel"), false)],
    )
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

/// The texts of a page's SVG export, in order: what each `<text>` element holds.
fn svg_texts_of(s: &mut Session, dir: &Dir, name: &str, page: u32) -> Vec<String> {
    let path = dir.path(name);
    run(s, "file.export", json!({"path": path, "page": page}));
    let svg = std::fs::read_to_string(&path).unwrap();
    let mut out = Vec::new();
    let mut rest = svg.as_str();
    while let Some(open) = rest.find("<text") {
        let Some(gt) = rest[open..].find('>') else { break };
        let body = &rest[open + gt + 1..];
        let Some(close) = body.find("</text>") else { break };
        out.push(body[..close].to_owned());
        rest = &body[close..];
    }
    out
}

/// The fill of the last filled path before a text, unless it is the paper's white or a text's black.
fn swatch_before(svg: &str) -> Option<String> {
    let mut rest = svg;
    while let Some(at) = rest.rfind("<path") {
        let tag = &rest[at..];
        let end = tag.find('>')?;
        if let Some(fill) = tag[..end].find("fill=\"#") {
            let tail = &tag[fill + 7..end];
            let close = tail.find('"')?;
            let colour = &tail[..close];
            if !matches!(colour, "ffffff" | "000000") {
                return Some(format!("#{colour}"));
            }
        }
        rest = &rest[..at];
    }
    None
}

/// The labels page `page` draws, each with the fill of the swatch drawn before it, in drawing order.
fn svg_swatch_labels(s: &mut Session, dir: &Dir, name: &str, page: u32) -> Vec<(String, String)> {
    let path = dir.path(name);
    run(s, "file.export", json!({"path": path, "page": page}));
    let svg = std::fs::read_to_string(&path).unwrap();
    let mut out = Vec::new();
    let mut rest = svg.as_str();
    while let Some(open) = rest.find("<text") {
        let Some(gt) = rest[open..].find('>') else { break };
        let body = &rest[open + gt + 1..];
        let Some(close) = body.find("</text>") else { break };
        if let Some(colour) = swatch_before(&rest[..open]) {
            out.push((body[..close].to_owned(), colour));
        }
        rest = &body[close..];
    }
    out
}

/// The texts of page 1 drawn, sorted.
fn drawn(s: &mut Session, dir: &Dir, name: &str) -> Vec<String> {
    let mut texts = svg_texts_of(s, dir, name, 1);
    texts.sort();
    texts
}

/// Every character page 1 draws as text, its `<text>` elements end to end.
fn drawn_joined(s: &mut Session, dir: &Dir, name: &str) -> String {
    svg_texts_of(s, dir, name, 1).concat()
}

fn sorted(texts: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = texts.iter().map(|t| (*t).to_owned()).collect();
    out.sort();
    out
}

/// What the shape `id` of page 1 shows, characters and fields' results in order, as the shared reader gives it (the one copy as text reads).
fn shown(s: &Session, id: u32) -> String {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(d);
    shown_parts_with(&res, &at)
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

/// What the text editor opens on for shape `id`: the field texts.
fn editor_fields(s: &Session, id: u32) -> Vec<String> {
    shown_text_view(doc(s), 1, id).unwrap().fields.into_iter().map(|f| f.text).collect()
}

/// `Fields.Value` of shape `id`, as `sheet.cell` gives it.
fn field_value(s: &mut Session, id: u32) -> Json {
    run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": "Fields.Value"}))["value"].clone()
}

/// Whether shape `id` of page 1 holds a `Text` of its own.
fn holds_text(s: &Session, id: u32) -> bool {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().text.is_some()
}

/// The `F` and `V` of row `ix`'s `Value` on shape `id` of page 1, as the shape holds it, and whether `F` is `Inh` (`None` when it holds no such cell).
fn own_field_value(s: &Session, id: u32, ix: u32) -> Option<(Option<String>, Option<String>, bool)> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let shape = d.shape(&at).unwrap();
    let row = shape.sheet.section(&SectionKey::new("Field", None))?.row(&RowKey::Ix(ix))?.clone();
    let c = row.cells.get("Value")?;
    let own_formula = match &c.formula {
        diacraft_doc::FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    };
    Some((own_formula, c.value.as_ref().map(|v| v.text().to_owned()), matches!(c.formula, diacraft_doc::FormulaSlot::Inherit)))
}

fn set_label(s: &mut Session, id: u32, label: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": "Label", "value": label}));
}

fn reopen(path: &str) -> Session {
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    back
}

// ---- V1: an instance's own value is drawn ------------------------------------------------------------------------------------------------------------

#[test]
fn v1_each_instance_draws_its_own_field_value_and_not_the_masters_characters() {
    let dir = Dir::new();
    let mut s = v1();
    assert_eq!(drawn(&mut s, &dir, "v1.svg"), sorted(&["Amber parcel", "Tag", "Blue parcel", "Tag"]), "the page draws each instance's own value");
    assert_eq!(field_value(&mut s, 11), json!("Amber parcel"));
    assert_eq!(field_value(&mut s, 21), json!("Blue parcel"));
    // The editors, copy as text and Find read the same text.
    assert_eq!(shown(&s, 11), "Amber parcel");
    assert_eq!(shown(&s, 21), "Blue parcel");
    assert_eq!(editor_fields(&s, 11), ["Amber parcel"]);
    assert_eq!(text_view(doc(&s), 1, 11).unwrap().fields.len(), 0, "the member holds no text of its own");
    let found = run(&mut s, "edit.find", json!({"what": "parcel"}));
    let ids: Vec<u64> = found["matches"].as_array().unwrap().iter().filter(|m| m["place"] == "text").map(|m| m["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, [11, 21], "Find finds the value each instance shows: {found}");
    let none = run(&mut s, "edit.find", json!({"what": "Plain tag"}));
    assert!(none["matches"].as_array().unwrap().iter().all(|m| m["place"] != "text"), "no instance shows the master's characters: {none}");
    assert!(!holds_text(&s, 11) && !holds_text(&s, 21), "reading writes no text");
    check_session(&s).unwrap();
}

#[test]
fn v1_png_and_pdf_exports_draw_the_page() {
    let dir = Dir::new();
    let mut s = v1();
    for name in ["v1.png", "v1.pdf"] {
        let result = run(&mut s, "file.export", json!({"path": dir.path(name), "page": 1}));
        assert!(result["bytes"].as_u64().unwrap() > 0, "{name}");
    }
}

#[test]
fn v1_a_text_typed_into_an_instance_keeps_the_value_its_field_showed() {
    let mut s = v1();
    // The member takes the text it shows as its own, with the change: its field shows what it showed, the instance's value.
    run(&mut s, "text.insert", json!({"id": 21, "text": "Box ", "at": 0}));
    assert_eq!(shown(&s, 21), "Box Blue parcel");
    assert!(holds_text(&s, 21));
    assert_eq!(shown(&s, 11), "Amber parcel", "the other instance is untouched");
    // A field put into an instance's text that shows its master's keeps the instance's value too.
    run(&mut s, "text.insert_field", json!({"id": 11, "category": "geometry", "field": "width"}));
    assert!(shown(&s, 11).starts_with("Amber parcel"), "{}", shown(&s, 11));
    check_session(&s).unwrap();
}

// ---- V2: an edit, then text.update_fields ------------------------------------------------------------------------------------------------------------

#[test]
fn v2_an_edit_shows_the_new_value_on_the_instance_it_reaches_and_update_fields_works_out_the_rest() {
    let dir = Dir::new();
    let mut s = v2();
    // With no row of their own, both read the master's cache until something works them out.
    assert_eq!(drawn(&mut s, &dir, "before.svg"), sorted(&["Plain tag", "Tag", "Plain tag", "Tag"]));
    set_label(&mut s, 10, "Green parcel");
    assert_eq!(shown(&s, 11), "Green parcel", "the instance the edit reaches shows the new value");
    assert_eq!(shown(&s, 21), "Plain tag", "and no other instance changes");
    assert_eq!(drawn(&mut s, &dir, "edited.svg"), sorted(&["Green parcel", "Tag", "Plain tag", "Tag"]));
    let done = run(&mut s, "text.update_fields", json!({}));
    assert!(done["examined"].as_u64().unwrap() >= 2, "the inherited fields are examined: {done}");
    assert_eq!(shown(&s, 21), "Blue parcel");
    assert_eq!(shown(&s, 11), "Green parcel");
    assert_eq!(drawn(&mut s, &dir, "updated.svg"), sorted(&["Green parcel", "Tag", "Blue parcel", "Tag"]));
    assert!(!holds_text(&s, 11) && !holds_text(&s, 21), "the update writes no text into the instances");
    let (formula, value, inherits) = own_field_value(&s, 21, 0).expect("the row's cache is the instance's own");
    assert_eq!((formula, value.as_deref(), inherits), (None, Some("Blue parcel"), true), "F Inh, V the worked value");
    // One undo takes the update back whole.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, 21), "Plain tag");
    check_session(&s).unwrap();
}

// ---- V3: save as VSDX and reopen; undo ---------------------------------------------------------------------------------------------------------------

#[test]
fn v3_an_edit_saved_as_vsdx_reopens_with_the_instances_own_value_and_no_text() {
    let dir = Dir::new();
    let mut s = v1();
    set_label(&mut s, 10, "Green parcel");
    assert_eq!(shown(&s, 11), "Green parcel");
    assert_eq!(shown(&s, 21), "Blue parcel");
    // One undo brings back the value, and leaves the other instance as it was.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((shown(&s, 11), shown(&s, 21)), ("Amber parcel".to_owned(), "Blue parcel".to_owned()));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(shown(&s, 11), "Green parcel");
    let path = dir.path("v3.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = reopen(&path);
    assert!(!holds_text(&back, 11), "the instance member holds no text");
    let (formula, value, inherits) = own_field_value(&back, 11, 0).expect("its Field row 0");
    assert_eq!((formula, value.as_deref(), inherits), (None, Some("Green parcel"), true));
    assert_eq!(drawn(&mut back, &dir, "v3.svg"), sorted(&["Green parcel", "Tag", "Blue parcel", "Tag"]));
    assert_eq!(field_value(&mut back, 21), json!("Blue parcel"), "group 20 and member 21 are unchanged");
    check_session(&back).unwrap();
}

// ---- save round trips: VSDX, .diacraft and .odg -------------------------------------------------------------------------------------------------------

/// V1 with a third instance, group 30, that holds no `Label` and no row (it shows the master's value), then an edit of group 10's `Label` and a text typed into
/// member 21: saved as `name` and opened again, each shows what it showed before the save, and the two overrides stay apart. An edit of group 10's `Label` after the
/// reopen shows on member 11 and on no other, also where the save gave each member the text it shows as its own (an `.odg`).
fn round_trip(name: &str) {
    let dir = Dir::new();
    let mut s = session_with(
        vec![(TAG, tag_master())],
        vec![tag_instance(10, "2", Some("Amber parcel"), true), tag_instance(20, "5", Some("Blue parcel"), true), tag_instance(30, "2", None, false)],
    );
    set_label(&mut s, 10, "Green parcel");
    run(&mut s, "text.insert", json!({"id": 21, "text": "Box ", "at": 0}));
    let before = [shown(&s, 11), shown(&s, 21), shown(&s, 31)];
    assert_eq!(before, ["Green parcel", "Box Blue parcel", "Plain tag"].map(str::to_owned), "{name}");
    let path = dir.path(name);
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = reopen(&path);
    assert_eq!([shown(&back, 11), shown(&back, 21), shown(&back, 31)], before, "{name}: each shows what it showed");
    assert_eq!(drawn(&mut back, &dir, "trip.svg"), sorted(&["Green parcel", "Tag", "Box Blue parcel", "Tag", "Plain tag", "Tag"]), "{name}");
    // An edit of one after the reopen leaves the other as it was.
    set_label(&mut back, 10, "Red parcel");
    assert_eq!([shown(&back, 11), shown(&back, 21)], ["Red parcel", "Box Blue parcel"].map(str::to_owned), "{name}");
    check_session(&back).unwrap();
}

#[test]
fn a_vsdx_save_keeps_each_instances_value() {
    round_trip("trip.vsdx");
}

#[test]
fn a_diacraft_save_keeps_each_instances_value() {
    round_trip("trip.diacraft");
}

#[test]
fn an_odg_save_keeps_each_instances_value() {
    round_trip("trip.odg");
}

#[test]
fn a_diacraft_save_keeps_an_untouched_instance_without_text() {
    let dir = Dir::new();
    let mut s = v1();
    let path = dir.path("v1.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    let back = reopen(&path);
    assert!(!holds_text(&back, 11) && !holds_text(&back, 21));
    assert_eq!((shown(&back, 11), shown(&back, 21)), ("Amber parcel".to_owned(), "Blue parcel".to_owned()));
}

// ---- V4: a field with a picture ----------------------------------------------------------------------------------------------------------------------

#[test]
fn v4_a_second_field_shows_the_instances_number_through_the_masters_picture() {
    let dir = Dir::new();
    let upper = field_row(
        field_row(placed(ShapeBuilder::new(6), ("1", "0.75"), ("2", "0.5")), 0, "Sheet.5!Prop.Label", "Plain tag", Some("STR"), "@", "0"),
        1,
        "Sheet.5!Prop.Size",
        "1",
        None,
        "0.0",
        "2",
    )
    .text_parts(vec![
        TextPart::Fld { ix: 0, text: Arc::from("Plain tag") },
        TextPart::Chars(Arc::from(" ")),
        TextPart::Fld { ix: 1, text: Arc::from("1.0") },
    ]);
    let instance = ShapeBuilder::new(10)
        .master(TAG)
        .group()
        .cell("PinX", "2")
        .cell("PinY", "9")
        .set(prop("Label"), constant("Amber parcel").with_unit("STR"))
        .set(prop("Size"), constant("7"))
        .child(ShapeBuilder::new(11).master_shape(6).set(field(0, "Value"), text_inherited("Amber parcel")).set(field(1, "Value"), inherited("7")))
        .child(ShapeBuilder::new(12).master_shape(7));
    let mut s = session_with(vec![(TAG, tag_group(upper))], vec![instance]);
    assert_eq!(shown(&s, 11), "Amber parcel 7.0");
    let joined = drawn_joined(&mut s, &dir, "v4.svg");
    assert!(joined.contains("Amber parcel") && joined.contains("7.0") && !joined.contains("1.0"), "{joined}");
}

// ---- V5: a legend ------------------------------------------------------------------------------------------------------------------------------------

/// The master **Key**: one 1 in by 0.5 in rectangle whose text is one field reading `User.Name` (master `User.Name` = `Item`, stored characters `Item`).
fn key_master() -> MasterBuilder {
    let geometry = |b: ShapeBuilder, ix: u32, kind: &str, x: &str, y: &str| {
        b.row_type("Geometry", Some(0), RowKey::Ix(ix), kind).row_cell("Geometry", Some(0), RowKey::Ix(ix), "X", x).row_cell(
            "Geometry",
            Some(0),
            RowKey::Ix(ix),
            "Y",
            y,
        )
    };
    let mut key = placed(ShapeBuilder::new(5), ("0.5", "0.25"), ("1", "0.5")).set(user("Name"), constant("Item").with_unit("STR"));
    key = field_row(key, 0, "User.Name", "Item", Some("STR"), "@", "0").text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("Item") }]);
    for (ix, kind, x, y) in
        [(1, "MoveTo", "0", "0"), (2, "LineTo", "1", "0"), (3, "LineTo", "1", "0.5"), (4, "LineTo", "0", "0.5"), (5, "LineTo", "0", "0")]
    {
        key = geometry(key, ix, kind, x, y);
    }
    MasterBuilder::new().name("Key").shape(key)
}

fn key_instance(id: u32, y: &str, name: &str, fill: &str) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .master(KEY)
        .cell("PinX", "1")
        .cell("PinY", y)
        .cell("FillForegnd", fill)
        .set(user("Name"), constant(name).with_unit("STR"))
        .set(field(0, "Value"), text_inherited(name))
}

#[test]
fn v5_a_legend_draws_each_swatch_with_its_own_label_before_and_after_a_save() {
    let dir = Dir::new();
    let mut s = session_with(
        vec![(KEY, key_master())],
        vec![key_instance(40, "8", "North", "#ff0000"), key_instance(41, "7", "West", "#00ff00"), key_instance(42, "6", "East", "#0000ff")],
    );
    let check = |s: &mut Session, name: &str| {
        // Each label sits with the swatch of its own colour: the drawing order of the words and of the swatches, as the file paints them.
        assert_eq!(
            svg_swatch_labels(s, &dir, name, 1).iter().map(|(label, colour)| (label.as_str(), colour.as_str())).collect::<Vec<_>>(),
            [("North", "#ff0000"), ("West", "#00ff00"), ("East", "#0000ff")],
            "{name}: each label with the swatch drawn before it"
        );
    };
    check(&mut s, "v5.svg");
    let path = dir.path("v5.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = reopen(&path);
    check(&mut back, "v5-back.svg");
}

// ---- V6: a date cached as a plain number --------------------------------------------------------------------------------------------------------------

#[test]
fn v6_a_date_field_cached_as_a_plain_number_shows_the_date_it_names() {
    let dir = Dir::new();
    let upper = field_row(placed(ShapeBuilder::new(6), ("1", "0.75"), ("2", "0.5")), 0, "DOCCREATION()", "43831", None, "{{yyyy-MM-dd}}", "5")
        .text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("2020-01-01") }]);
    let instance = ShapeBuilder::new(10)
        .master(TAG)
        .group()
        .cell("PinX", "2")
        .cell("PinY", "9")
        .child(ShapeBuilder::new(11).master_shape(6).set(field(0, "Value"), inherited("46000")))
        .child(ShapeBuilder::new(12).master_shape(7));
    let mut s = session_with(vec![(TAG, tag_group(upper))], vec![instance]);
    assert_eq!(shown(&s, 11), "2025-12-09");
    assert_eq!(drawn(&mut s, &dir, "v6.svg"), sorted(&["2025-12-09", "Tag"]));
}

// ---- V7: a page number on a background page ------------------------------------------------------------------------------------------------------------

#[test]
fn v7_a_background_page_number_shows_the_instances_row_and_never_the_masters_number() {
    let dir = Dir::new();
    let upper = field_row(placed(ShapeBuilder::new(6), ("1", "0.75"), ("2", "0.5")), 0, "PAGENUMBER()", "37", None, "0", "2")
        .text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("37") }]);
    let mut s = session_with(vec![(TAG, tag_group(upper))], vec![]);
    let background = run(&mut s, "page.add", json!({"name": "Back", "background": true}))["id"].as_u64().unwrap() as u32;
    let second = run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap() as u32;
    for page in [1, second] {
        run(&mut s, "page.background", json!({"page": page, "background": background}));
    }
    // On the background (a new page, landscape: the places are within it): the instance (member 11 with its row cached 0) and, for the rule a field of a shape's own text follows, shape 50 whose own text holds the
    // same field and row.
    let instance = ShapeBuilder::new(10)
        .master(TAG)
        .group()
        .cell("PinX", "2")
        .cell("PinY", "5")
        .child(ShapeBuilder::new(11).master_shape(6).set(field(0, "Value"), inherited("0")))
        .child(ShapeBuilder::new(12).master_shape(7));
    let own = field_row(placed(ShapeBuilder::new(50), ("6", "5"), ("2", "0.5")), 0, "PAGENUMBER()", "0", None, "0", "2")
        .text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("0") }]);
    let built = DocBuilder::new().page(1, PageBuilder::new().shape(instance).shape(own)).build();
    s.edit("test: the background's shapes", |d| {
        let page = d.pages.iter().position(|p| p.id == background).unwrap();
        let into = Arc::make_mut(d.pages.get_mut(page).unwrap());
        for shape in built.pages.get(0).unwrap().shapes.iter() {
            into.shapes.push(Arc::clone(shape));
        }
        Ok(())
    })
    .unwrap();
    let alone = svg_texts_of(&mut s, &dir, "back.svg", background);
    assert!(alone.contains(&"0".to_owned()) && !alone.iter().any(|t| t.contains("37")), "drawn alone: {alone:?}");
    for page in [1, second] {
        let texts = svg_texts_of(&mut s, &dir, &format!("p{page}.svg"), page);
        assert!(!texts.iter().any(|t| t.contains("37")), "behind page {page}: {texts:?}");
        let numbers: Vec<&String> = texts.iter().filter(|t| t.as_str() != "Tag").collect();
        assert_eq!(numbers.len(), 2, "behind page {page}: {texts:?}");
        assert_eq!(numbers[0], numbers[1], "behind page {page}, the instance shows what a field of a shape's own text shows: {texts:?}");
    }
}

// ----: a member that shows its master's date field is refreshed with its group -----------------------------------------

/// The master **Due**: group 5 (2 in by 1 in) with a date row `Prop.Due` of 2001-02-03; member 6 (upper half) whose text is one date field of `IX` 0
/// reading `Sheet.5!Prop.Due` with the picture `{{yyyy-MM-dd}}` and stored characters `2001-02-03`; member 7 (lower half) with the text `Due`.
fn due_master() -> MasterBuilder {
    let date = "2001-02-03T00:00:00";
    let upper =
        field_row(placed(ShapeBuilder::new(6), ("1", "0.75"), ("2", "0.5")), 0, "Sheet.5!Prop.Due", date, Some("DATE"), "{{yyyy-MM-dd}}", "5")
            .text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("2001-02-03") }]);
    let lower = placed(ShapeBuilder::new(7), ("1", "0.25"), ("2", "0.5")).text("Due");
    let group = placed(ShapeBuilder::new(5), ("1", "0.5"), ("2", "1"))
        .group()
        .set(prop("Due"), constant(date).with_unit("DATE"))
        .set(CellAddr::in_row("Property", None, RowKey::name("Due"), "Type"), constant("5"))
        .child(upper)
        .child(lower);
    MasterBuilder::new().name("Due").shape(group)
}

/// An instance of **Due** at `(x, 9 in)`: group `id` with its own `Prop.Due` of `due` (a date as `YYYY-MM-DDT00:00:00`), member `id + 1` of master
/// shape 6 and member `id + 2` of master shape 7. No member holds a `Text` or a `Field` row.
fn due_instance(master: u32, id: u32, x: &str, due: &str) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .master(master)
        .group()
        .cell("PinX", x)
        .cell("PinY", "9")
        .set(prop("Due"), constant(due).with_unit("DATE"))
        .child(ShapeBuilder::new(id + 1).master_shape(6))
        .child(ShapeBuilder::new(id + 2).master_shape(7))
}

#[test]
fn field_update_2_a_member_showing_its_masters_date_field_is_refreshed_with_its_group_and_by_update_fields() {
    const DUE: u32 = 3;
    let mut s = session_with(
        vec![(DUE, due_master())],
        vec![due_instance(DUE, 10, "2", "2010-01-01T00:00:00"), due_instance(DUE, 20, "5", "2024-06-07T00:00:00")],
    );
    // With no row of their own, the members read the master's cache until something works them out.
    assert_eq!(shown(&s, 11), "2001-02-03");
    assert_eq!(shown(&s, 21), "2001-02-03");
    // An edit of the group: the edit's own refresh takes the member that shows a field of its master's.
    run(&mut s, "shapedata.set", json!({"id": 10, "row": "Due", "value": "2030-04-05"}));
    assert_eq!(shown(&s, 11), "2030-04-05", "the member shows its group's new date");
    assert_eq!(shown(&s, 21), "2001-02-03", "and no other instance changes");
    // `text.update_fields` works out the other instance's inherited date.
    let done = run(&mut s, "text.update_fields", json!({}));
    assert!(done["examined"].as_u64().unwrap() >= 2, "the inherited fields are examined: {done}");
    assert_eq!(shown(&s, 21), "2024-06-07");
    assert_eq!(shown(&s, 11), "2030-04-05");
    assert!(!holds_text(&s, 11) && !holds_text(&s, 21), "neither refresh writes a text into the members");
    check_session(&s).unwrap();
}
