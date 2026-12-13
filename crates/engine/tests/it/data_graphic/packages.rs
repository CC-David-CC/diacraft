//! The drawing of as the files hold it.
//!
//! A `.vsdx` the engine saves is read here by the format's reader alone (`diacraft_vsdx::read`), which knows nothing of data graphics, and what it finds is compared with the vector's names and
//! values, not with formula text. A package in the reference's form is written by the test (`diacraft_testkit`'s builder) with the rows list and none of DiaCraft's own, and opened.
//! The relationships are read from the saved package. The `.odg` is read as the files it holds: the document file's entries and the layer set. No file of the reference application is used.
//!
//! The model's half of each vector is in `saved_form.rs` (A) and `page.rs` (B); the checks of the first two are used here on what a file holds.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, RowKey, SectionKey, Shape, ShapeType, TextPart, Value};
use diacraft_engine::Session;
use diacraft_testkit::package::{DIR, MasterSpec, PageSpec, VsdxBuilder, cell, cell_f, cell_u, shape, shape_with};
use serde_json::{Value as Json, json};

use super::page::vector;
use super::saved_form::{
    its_master_row_is_the_references, its_page_sheet_is_the_references, its_progress_bar_has_the_references_shape_data,
    its_text_callout_has_the_references_shape_data, its_top_group_holds_a_member_for_each_item, members, named, the_style_masters_are_the_references,
};
use super::{doc, shape_of, user_of};
use crate::clip_shapes::{fragment_of, paste_from};
use crate::native_common::{Dir, opened};
use crate::odg_build::part_of;
use crate::save_check_misses::{all, parse};
use crate::{blank_session, check_session, run};

mod forms;
mod reader_rules;

/// The name of the definition of and of the page's layer.
const NAME: &str = "Data Graphic";

// ---- reading what a file holds -------------------------------------------------------------------------------------------------

/// `s` saved as `name` in `dir` → the bytes of the file.
fn saved(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({"path": dir.path(name)}));
    dir.read(name)
}

/// A `.vsdx` as the format's reader alone reads it: its names and values, with none of DiaCraft's own reading of data graphics.
fn plain(bytes: &[u8]) -> Document {
    diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).expect("the saved file reads").0
}

/// A point as a cell holds it, `PNT(5,2)`.
fn point(text: &str) -> (f64, f64) {
    let inner = text.trim().trim_start_matches("PNT(").trim_end_matches(')');
    let (x, y) = inner.split_once(',').unwrap_or_else(|| panic!("{text} is no point"));
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

/// The formula of the `User` row `row` of a shape.
fn formula_of(shape: &Shape, row: &str) -> String {
    let held = shape.sheet.section(&SectionKey::new("User", None)).and_then(|s| s.row(&RowKey::name(row))).and_then(|r| r.cells.get("Value"));
    match held.map(|c| &c.formula) {
        Some(FormulaSlot::Local(f)) => f.source.to_string(),
        _ => String::new(),
    }
}

fn layer_of(shape: &Shape) -> Option<String> {
    shape.sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// A shape and every shape inside it, a deleted-member marker apart.
fn every(shape: &Shape) -> Vec<&Shape> {
    let mut out = vec![shape];
    for child in shape.children.iter().filter(|c| !c.del) {
        out.extend(every(child));
    }
    out
}

/// The members of a square that draw its data graphic: its direct children that say `visDGCalloutItem`.
fn host_members(host: &Shape) -> Vec<&Shape> {
    host.children.iter().map(|c| &**c).filter(|c| !c.del && user_of(c, "visDGCalloutItem").is_some()).collect()
}

/// The names of the layers of page 1, in the order of their rows.
fn layer_names(d: &Document) -> Vec<String> {
    let Some(page) = d.pages.iter().find(|p| p.id == 1) else { return Vec::new() };
    let Some(layers) = page.sheet.section(&SectionKey::new("Layer", None)) else { return Vec::new() };
    layers.rows.iter().map(|r| r.cells.get("Name").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()).collect()
}

// ---- on a file --------------------------------------------------------------------------------------------------

/// The definition master the file holds, and the style masters.
fn check_the_masters(d: &Document) {
    let master = named(d, NAME);
    its_master_row_is_the_references(master);
    its_page_sheet_is_the_references(master);
    its_top_group_holds_a_member_for_each_item(master);
    let found = members(master);
    its_progress_bar_has_the_references_shape_data(&found[0].sheet);
    its_text_callout_has_the_references_shape_data(&found[1].sheet);
    the_style_masters_are_the_references(d);
}

/// The square keeps its `ID`, is a group, and names the definition master by a `USE` of its `UniqueID`.
fn check_the_square(d: &Document, id: u32) {
    let host = shape_of(d, 1, id).expect("the square keeps its ID");
    assert_eq!(host.kind, ShapeType::Group);
    let unique = named(d, NAME).unique_id.as_deref().expect("the master has a UniqueID").to_ascii_uppercase();
    assert_eq!(formula_of(host, "visDGDisplayFormat").to_ascii_uppercase(), format!("USE({unique})"));
    assert_eq!(user_of(host, "visDGDisplayFormat").as_deref(), Some("254"));
    assert_eq!(point(&user_of(host, "visDGDefaultPos").expect("a default position")), (6.0, 3.0));
    assert_eq!(layer_of(host), None, "the square is on no layer");
}

/// Two members, in this order, each an instance of its style's master.
fn check_the_members(d: &Document, id: u32) {
    let host = shape_of(d, 1, id).expect("the square");
    let found = host_members(host);
    assert_eq!(found.len(), 2);
    for (member, style) in found.iter().zip(["Progress bar", "Text callout"]) {
        check_a_member(d, member, style);
    }
}

/// A member has the rows the vector lists and none that says which item it draws, and is on the layer with every shape inside it.
fn check_a_member(d: &Document, member: &Shape, style: &str) {
    assert_eq!(member.master, Some(named(d, style).id), "{style}");
    assert_eq!(member.name_u.as_deref(), Some(style), "{style}");
    assert_eq!(point(&user_of(member, "visDGDefaultPos").expect("a place")), (5.0, 2.0), "{style}");
    assert_eq!(user_of(member, "visDGCalloutItem").as_deref(), Some("0"), "{style}");
    for row in ["visDGItemID", "DiaCraftDataGraphicItem", "DiaCraftDataGraphicPlace"] {
        assert_eq!(user_of(member, row), None, "{style}: {row}");
    }
    for part in member.children.iter().filter(|c| !c.del) {
        assert!(part.master_shape.is_some(), "{style}: shape {} stands for a shape of its master", part.id);
    }
    for inside in every(member) {
        assert_eq!(layer_of(inside).as_deref(), Some("0"), "{style}: shape {} is on the layer", inside.id);
    }
}

/// The page's one layer row, "Data Graphic".
fn check_the_layer(d: &Document, visible: &str) {
    let page = d.pages.iter().find(|p| p.id == 1).expect("page 1");
    let layers = page.sheet.section(&SectionKey::new("Layer", None)).expect("the page has a Layer section");
    assert_eq!(layers.rows.len(), 1);
    let row = layers.row(&RowKey::Ix(0)).expect("row 0");
    for (name, want) in [("Name", NAME), ("Visible", visible), ("Print", "1")] {
        let found = row.cells.get(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
        assert_eq!(found.as_deref(), Some(want), "the layer's {name}");
    }
}

/// What the page holds of relationships to masters: a row for each master a shape names, none for the definition master a `USE` alone names (provisional until census part 51),
/// and a part for every row of the page and of the masters.
fn check_the_relationships(bytes: &[u8], page_rows: usize) {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).expect("the file is a package");
    for part in [format!("{DIR}/pages/page1.xml"), format!("{DIR}/masters/masters.xml")] {
        let rels = package.rels(&part).expect("relationships");
        let targets: Vec<String> = rels.items.iter().filter(|r| r.ty.ends_with("/master")).filter_map(|r| r.target.clone()).collect();
        if part.contains("pages") {
            assert_eq!(targets.len(), page_rows, "the page's rows to masters: {targets:?}");
        } else {
            assert!(targets.len() > page_rows, "the masters part has a row for every master: {targets:?}");
        }
        for target in &targets {
            assert!(package.part(target).is_some(), "{part} names {target}, which the package holds");
        }
    }
}

/// Writes the drawing of as `dg-two-items.vsdx` into the folder `DIACRAFT_DG_CHECK_FILES` names, for the tester who opens it in the reference application; nothing when it names none.
fn keep_for_tester(bytes: &[u8]) {
    let Some(dir) = std::env::var_os("DIACRAFT_DG_CHECK_FILES") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("dg-two-items.vsdx"), bytes).unwrap();
}

#[test]
fn the_saved_vsdx_holds_the_definition_and_style_masters_of_the_vector() {
    let (mut s, _) = vector();
    let file = plain(&saved(&mut s, &Dir::new(), "masters.vsdx"));
    check_the_masters(&file);
}

#[test]
fn the_saved_vsdx_holds_the_square_its_members_and_the_layer_of_the_vector() {
    let (mut s, host) = vector();
    let bytes = saved(&mut s, &Dir::new(), "host.vsdx");
    keep_for_tester(&bytes);
    let file = plain(&bytes);
    check_the_square(&file, host);
    check_the_members(&file, host);
    check_the_layer(&file, "1");
    check_the_relationships(&bytes, 3);
}

// ---- the splice path: a `.vsdx` read from a file, given a data graphic, saved ---------------------------------------------------------

/// A package a person's program wrote: one page with one 1-inch square, ID 5, and no master.
fn base_package() -> Vec<u8> {
    let square = shape(5, &[cell("PinX", "2"), cell("PinY", "5"), cell("Width", "1"), cell("Height", "1")].concat());
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&square)).build()
}

/// The package opened, its square given Name Alpha and Progress 21, the definition of made and applied. → the session, the path and the square.
fn given_a_graphic(dir: &Dir) -> (Session, String, u32) {
    let path = dir.write("base.vsdx", &base_package());
    let mut s = opened(&path);
    let fields = json!([
        {"label": "Name", "name": "Name", "type": "string", "value": "Alpha"},
        {"label": "Progress", "name": "Progress", "type": "number", "value": "21"}
    ]);
    run(&mut s, "shapedata.define", json!({"id": 5, "fields": fields}));
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": NAME, "items": [{"type": "text", "field": "{Name}"}, {"type": "data_bar", "field": "{Progress}"}]}),
    );
    run(&mut s, "data_graphic.apply", json!({"graphic": NAME, "ids": [5]}));
    (s, path, 5)
}

#[test]
fn a_vsdx_read_from_a_file_and_given_a_graphic_is_saved_with_the_form_of_the_vector_and_reopens_with_it() {
    let dir = Dir::new();
    let (mut s, path, host) = given_a_graphic(&dir);
    let before = holds(&mut s, host);
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("base.vsdx");
    let file = plain(&bytes);
    check_the_masters(&file);
    check_the_square(&file, host);
    check_the_members(&file, host);
    check_the_layer(&file, "1");
    check_the_relationships(&bytes, 2);
    let mut again = opened(&path);
    assert_same("the splice save reopened", &before, &holds(&mut again, host));
    check_session(&again).unwrap();
}

#[test]
fn a_second_save_after_a_style_change_keeps_the_form_and_adds_the_new_style_master() {
    let dir = Dir::new();
    let (mut s, path, host) = given_a_graphic(&dir);
    run(&mut s, "file.save", json!({}));
    let mut again = opened(&path);
    run(&mut again, "data_graphic.item", json!({"name": NAME, "index": 1, "item": {"type": "text", "field": "{Name}", "style": "Sail Tag"}}));
    run(&mut again, "file.save", json!({}));
    let bytes = dir.read("base.vsdx");
    let file = plain(&bytes);
    let names: Vec<&str> = host_members(shape_of(&file, 1, host).expect("the square")).iter().filter_map(|m| m.name_u.as_deref()).collect();
    assert_eq!(names, ["Progress bar", "Sail Tag"], "the redrawn member is an instance of the new style's master");
    assert_eq!(named(&file, "Sail Tag").raw.get("MasterType"), Some("34"));
    check_the_relationships(&bytes, 2);
    let mut third = opened(&path);
    let listed = run(&mut third, "data_graphic.list", json!({}));
    assert_eq!(listed["definitions"][0]["items"][0]["style"], "Sail Tag");
    check_session(&third).unwrap();
}

// ----: a package in the reference's form ----------------------------------------------------------------------------------

const REFERENCE_ATTRS: &str = r#" UniqueID="{0B0B0B0B-1111-2222-3333-444444444444}" BaseID="{0A0A0A0A-1111-2222-3333-444444444444}" Hidden="1" MasterType="2" IsCustomName="1" IsCustomNameU="1" IconSize="0" AlignName="0" MatchByName="0" IconUpdate="0" PatternFlags="0""#;

fn row(name: &str, cells: &[String]) -> String {
    format!("<Row N=\"{name}\">{}</Row>", cells.concat())
}

fn section(name: &str, rows: &[String]) -> String {
    format!("<Section N=\"{name}\">{}</Section>", rows.concat())
}

/// A hidden Shape Data row as the reference saves a Details setting: `(row, label, type, value, unit of the value)`.
fn detail((name, label, kind, value, unit): (&str, &str, &str, &str, &str)) -> String {
    let value = if unit.is_empty() { cell("Value", value) } else { cell_u("Value", value, unit) };
    row(name, &[value, cell_u("Label", label, "STR"), cell("Type", kind), cell("Invisible", "1")])
}

/// The member of an item as the reference saves it: the rows that tie it to the data graphic, a drawing row of the reference's own, and the item's Details.
fn member_xml(id: u32, style: &str, kind: &str, number: &str, field: &str, suffix: &str, details: &[(&str, &str, &str, &str, &str)]) -> String {
    let user = section(
        "User",
        &[
            row("msvCalloutType", &[cell_u("Value", kind, "STR")]),
            row("visDGCalloutItem", &[cell("Value", "5")]),
            row("visDGStackHeight", &[cell("Value", "0")]),
            row("visVersion", &[cell("Value", "15")]),
            row("FullBarWidth", &[cell("Value", "1")]),
            row("visDGItemID", &[cell("Value", number)]),
            row("visDGDefaultPos", &[cell("Value", "1")]),
            row(&format!("visDGField{suffix}"), &[cell_u("Value", field, "STR")]),
            row("visDGCalloutField", &[cell_f("Value", field, &format!("User.visDGField{suffix}"))]),
            row("visDGUseMaster", &[cell_f("Value", "254", &format!("USE(\"{style}\")"))]),
        ],
    );
    let property = section("Property", &details.iter().map(|d| detail(*d)).collect::<Vec<_>>());
    shape_with(id, &format!(" NameU=\"{style}\" Type=\"Group\""), &(user + &property))
}

fn progress_bar_xml() -> String {
    member_xml(
        6,
        "Progress bar",
        "Data Bar",
        "2",
        "{Progress}",
        "A7",
        &[
            ("msvCalloutPropMin", "Minimum Value", "2", "0", ""),
            ("msvCalloutPropMax", "Maximum Value", "2", "100", ""),
            ("msvCalloutPropValuePosition", "Value Position", "1", "Interior", "STR"),
            ("msvCalloutPropValueFormat", "Value Format", "0", "", "STR"),
            ("msvCalloutPropValueSize", "Value Font Size", "2", "0.1111111111111111", "PT"),
            ("msvCalloutPropLabelPosition", "Label Position", "1", "Top", "STR"),
            ("msvCalloutPropLabel", "Label", "0", "[Default]", "STR"),
            ("msvCalloutPropLabelSize", "Label Font Size", "2", "0.1111111111111111", "PT"),
            ("msvCalloutPropOffset", "Callout Offset", "1", "None", "STR"),
            ("msvCalloutPropWidth", "Callout Width", "2", "0", ""),
        ],
    )
}

fn text_callout_xml() -> String {
    member_xml(
        9,
        "Text callout",
        "Text Callout",
        "1",
        "{Name}",
        "A8",
        &[
            ("msvCalloutPropShowValue", "Show Value", "3", "1", "BOOL"),
            ("msvCalloutPropValueFormat", "Value Format", "0", "", "STR"),
            ("msvCalloutPropValueSize", "Value Font Size", "2", "0.1111111111111111", "PT"),
            ("msvCalloutPropLabelPosition", "Label Position", "1", "Left of Value", "STR"),
            ("msvCalloutPropLabel", "Label", "0", "[Default]", "STR"),
            ("msvCalloutPropLabelSize", "Label Font Size", "2", "0.1111111111111111", "PT"),
            ("msvCalloutPropBorder", "Border Type", "1", "Bottom", "STR"),
            ("msvCalloutPropFill", "Fill Type", "1", "None", "STR"),
            ("msvCalloutPropOffset", "Callout Offset", "1", "None", "STR"),
            ("msvCalloutPropWidth", "Callout Width", "2", "0", ""),
        ],
    )
}

/// The data graphic master of with its two members and the next item number 3.
fn definition_master() -> MasterSpec {
    let user = section("User", &[row("visDGDefaultPos", &[cell_f("Value", "PNT(6,3)", "PNT(6,3)")])]);
    let top = shape_with(5, " Type=\"Group\"", &format!("{user}<Shapes>{}{}</Shapes>", progress_bar_xml(), text_callout_xml()));
    let mut master = MasterSpec::new(14, NAME).attrs(REFERENCE_ATTRS).shapes(&top);
    let rows = ["visUSEType", "visDGVisible", "visDGShowBorder", "visDGHideText", "visDGNextItemID", "msvDGCalloutGap"];
    let values = ["1", "1", "0", "0", "3", "0.0625"];
    master.sheet = Some(section("User", &rows.iter().zip(values).map(|(name, value)| row(name, &[cell("Value", value)])).collect::<Vec<_>>()));
    master
}

/// A master of `MasterType` 2 that is no data graphic: it holds `visUSEType` and no `visDGNextItemID`.
fn ordinary_master() -> MasterSpec {
    let mut master =
        MasterSpec::new(20, "Plain").attrs(r#" UniqueID="{0C0C0C0C-1111-2222-3333-444444444444}" Hidden="1" MasterType="2" PatternFlags="0""#);
    master.shapes = shape(1, &[cell("Width", "1"), cell("Height", "1")].concat());
    master.sheet = Some(section("User", &[row("visUSEType", &[cell("Value", "1")])]));
    master
}

/// A package whose page holds a square, ID 1, that names its data graphic by the formula `host_use`, over `masters`.
fn reference_package(host_use: &str, masters: Vec<MasterSpec>) -> Vec<u8> {
    let user = section(
        "User",
        &[row("visDGDisplayFormat", &[cell_f("Value", "254", host_use)]), row("visDGDefaultPos", &[cell_f("Value", "PNT(6,3)", "PNT(6,3)")])],
    );
    let square =
        shape_with(1, " Type=\"Group\"", &([cell("PinX", "2"), cell("PinY", "5"), cell("Width", "1"), cell("Height", "1")].concat() + &user));
    masters.into_iter().fold(VsdxBuilder::new(), |b, m| b.master(m)).page(PageSpec::new(1, "Page-1").shapes(&square)).build()
}

#[test]
fn a_package_in_the_references_form_lists_as_the_vector_says_whichever_way_the_square_names_its_master() {
    let by_id = "USE({0B0B0B0B-1111-2222-3333-444444444444})";
    let lower = "USE({0b0b0b0b-1111-2222-3333-444444444444})";
    let by_name = "USE(\"Data Graphic\")";
    for (what, host_use) in [("the id as written", by_id), ("the id in lower-case letters", lower), ("the name in quotes", by_name)] {
        let dir = Dir::new();
        let mut s = opened(&dir.write("reference.vsdx", &reference_package(host_use, vec![definition_master()])));
        check_the_listing(&run(&mut s, "data_graphic.list", json!({})), what);
        check_session(&s).unwrap();
    }
}

/// The definition the package holds, its items with their Details as saved, and the square as its host.
fn check_the_listing(listed: &Json, what: &str) {
    assert_eq!(listed["definitions"].as_array().map(Vec::len), Some(1), "{what}");
    let found = &listed["definitions"][0];
    assert_eq!(found["name"], NAME, "{what}");
    assert_eq!(found["default_position"], json!({"horizontal": 6, "vertical": 3}), "{what}");
    let items = found["items"].as_array().expect("items");
    let seen: Vec<(&str, &str, &str)> =
        items.iter().map(|i| (i["type"].as_str().unwrap(), i["field"].as_str().unwrap(), i["style"].as_str().unwrap())).collect();
    assert_eq!(seen, [("text", "{Name}", "Text callout"), ("data_bar", "{Progress}", "Progress bar")], "{what}");
    let detail_of = |at: usize, name: &str| items[at]["details"][name].as_str().map(str::to_owned);
    assert_eq!((detail_of(0, "Show Value").as_deref(), detail_of(0, "Border Type").as_deref()), (Some("Yes"), Some("Bottom")), "{what}");
    assert_eq!((detail_of(1, "Maximum Value").as_deref(), detail_of(1, "Value Position").as_deref()), (Some("100"), Some("Interior")), "{what}");
    assert_eq!(
        (listed["shapes"][0]["shape"].as_u64(), listed["shapes"][0]["definition"].as_str()),
        (Some(1), Some(NAME)),
        "{what}: the square is the host"
    );
}

#[test]
fn a_master_of_type_2_with_no_next_item_row_is_no_definition_and_both_masters_are_saved_with_type_2() {
    let dir = Dir::new();
    let package = reference_package("USE({0B0B0B0B-1111-2222-3333-444444444444})", vec![ordinary_master(), definition_master()]);
    let path = dir.write("two.vsdx", &package);
    let mut s = opened(&path);
    let listed = run(&mut s, "data_graphic.list", json!({}));
    assert_eq!(listed["definitions"].as_array().map(Vec::len), Some(1), "only the master with visDGNextItemID is a definition");
    assert_eq!(listed["definitions"][0]["name"], NAME);
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    let file = plain(&dir.read("two.vsdx"));
    for name in ["Plain", NAME] {
        assert_eq!(named(&file, name).raw.get("MasterType"), Some("2"), "{name}");
    }
    let listed = run(&mut opened(&path), "data_graphic.list", json!({}));
    assert_eq!(listed["definitions"].as_array().map(Vec::len), Some(1));
}

// ---- on a data graphic: a master only a USE names is kept, and goes with a copy -------------------------------------------

/// The square's `USE` in the other letter case: how a file written by another program may name the definition master.
fn name_the_master_in_lower_case(s: &mut Session, host: u32) {
    let unique = named(doc(s), NAME).unique_id.as_deref().expect("a UniqueID").to_ascii_lowercase();
    s.edit("Test edit", |d| {
        let at_page = d.pages.iter().position(|p| p.id == 1).expect("page 1");
        let page = Arc::make_mut(d.pages.get_mut(at_page).expect("the page"));
        let at = page.shapes.iter().position(|x| x.id == host).expect("the square");
        let square = Arc::make_mut(page.shapes.get_mut(at).expect("the shape"));
        let address = CellAddr::in_row("User", None, RowKey::name("visDGDisplayFormat"), "Value");
        Arc::make_mut(&mut square.sheet).set_cell(&address, Cell::with_formula(&format!("USE({unique})"), Some(Value::from_text("254")))).unwrap();
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_definition_a_square_names_in_other_letters_is_kept_by_the_save_and_goes_with_a_copy_to_another_drawing() {
    let (mut s, host) = vector();
    name_the_master_in_lower_case(&mut s, host);
    let dir = Dir::new();
    let path = dir.path("lower.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut reopened = opened(&path);
    assert_eq!(run(&mut reopened, "data_graphic.list", json!({}))["shapes"][0]["definition"], NAME, "the save kept the master the USE names");
    run(&mut reopened, "edit.copy", json!({"ids": [host]}));
    let fragment = fragment_of(&reopened);
    let mut dest = blank_session();
    let pasted = paste_from(&mut dest, &fragment)["ids"][0].as_u64().and_then(|n| u32::try_from(n).ok()).expect("a pasted shape");
    let listed = run(&mut dest, "data_graphic.list", json!({}));
    assert_eq!(listed["definitions"][0]["name"], NAME, "the copy took the definition");
    assert_eq!((listed["shapes"][0]["shape"].as_u64(), listed["shapes"][0]["definition"].as_str()), (Some(u64::from(pasted)), Some(NAME)));
    for style in ["Progress bar", "Text callout"] {
        named(doc(&dest), style);
    }
    assert_eq!(host_members(shape_of(doc(&dest), 1, pasted).expect("the pasted square")).len(), 2);
    check_session(&dest).unwrap();
}

// ----: the three formats -----------------------------------------------------------------------------------------------------

/// The marks of the page's layer "Data Graphic" as `layer.list` gives them.
fn layer_marks(s: &mut Session) -> (Option<bool>, Option<bool>) {
    let listed = run(s, "layer.list", json!({}));
    let found = listed["layers"].as_array().and_then(|rows| rows.iter().find(|l| l["name"] == NAME)).cloned().expect("the layer");
    (found["visible"].as_bool(), found["print"].as_bool())
}

/// The text a shape shows, its fields as they read.
fn shown(shape: &Shape) -> Option<String> {
    shape.text.as_ref().map(|t| {
        t.parts
            .iter()
            .filter_map(|p| match p {
                TextPart::Chars(c) => Some(c.to_string()),
                TextPart::Fld { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect::<String>()
    })
}

/// One shape and what is inside it, a line for each: its names and links to masters, and the value of each row of its `User` and `Property` sections. Ids are left out: a file may number again.
fn facts(d: &Document, layers: &[String], shape: &Shape, depth: usize, out: &mut Vec<String>) {
    let master = shape.master.and_then(|id| d.master(id)).and_then(|m| m.name_u.as_deref()).unwrap_or("-");
    let on: Vec<&str> = layer_of(shape)
        .iter()
        .flat_map(|l| l.split(';').filter_map(|n| n.trim().parse::<usize>().ok()))
        .filter_map(|n| layers.get(n))
        .map(String::as_str)
        .collect();
    let text = shown(shape);
    out.push(format!(
        "{depth} {:?} {:?} master={master} of={:?} del={} layer={on:?} text={text:?}",
        shape.name_u, shape.kind, shape.master_shape, shape.del
    ));
    for name in ["User", "Property"] {
        let Some(found) = shape.sheet.section(&SectionKey::new(name, None)) else { continue };
        for held in &found.rows {
            let value = held.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
            out.push(format!("{depth} {name}.{} = {value:?}", held.name.as_deref().unwrap_or_default()));
        }
    }
    for child in shape.children.iter() {
        facts(d, layers, child, depth + 1, out);
    }
}

/// What a session holds of the drawing: the list, the marks of the layer (Visible, Print), and the facts of the square and everything inside it.
type Held = (Json, (Option<bool>, Option<bool>), Vec<String>);

fn holds(s: &mut Session, host: u32) -> Held {
    let listed = run(s, "data_graphic.list", json!({}));
    let marks = layer_marks(s);
    let d = doc(s);
    let mut out = Vec::new();
    facts(d, &layer_names(d), shape_of(d, 1, host).expect("the square"), 0, &mut out);
    (listed, marks, out)
}

fn assert_same(what: &str, before: &Held, after: &Held) {
    assert_eq!(before.0, after.0, "{what}: data_graphic.list");
    assert_eq!(before.1, after.1, "{what}: the marks of the layer");
    let differ: Vec<String> = before
        .2
        .iter()
        .zip(&after.2)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .take(12)
        .map(|(n, (a, b))| format!("line {n}: {a}\n      against {b}"))
        .collect();
    assert!(
        differ.is_empty() && before.2.len() == after.2.len(),
        "{what}: {} lines before, {} after; they differ in:\n{}",
        before.2.len(),
        after.2.len(),
        differ.join("\n")
    );
}

#[test]
fn the_vector_reopens_from_each_format_with_the_same_list_rows_and_layer_marks() {
    for name in ["marks.diacraft", "marks.vsdx", "marks.odg"] {
        let (mut s, host) = vector();
        run(
            &mut s,
            "command.batch",
            json!({"commands": [{"command": "layer.set", "params": {"layer": NAME, "visible": false}}], "label": "Layer Properties"}),
        );
        let before = holds(&mut s, host);
        assert_eq!(before.1, (Some(false), Some(true)), "Visible cleared, Print kept");
        let dir = Dir::new();
        let bytes = saved(&mut s, &dir, name);
        let mut again = opened(&dir.path(name));
        assert_same(name, &before, &holds(&mut again, host));
        check_session(&again).unwrap();
        if name.ends_with(".vsdx") {
            check_the_layer(&plain(&bytes), "0");
        }
    }
}

// ---- `.odg`: ---------------------------------------------------------------------------------------------------------------------

/// The entries of the document file, read as the files hold them.
fn document_file(bytes: &[u8]) -> El {
    parse(&part_of(bytes, "DiaCraft/document.xml"))
}

#[test]
fn an_odg_holds_the_masters_and_the_groups_in_its_document_file_and_the_layer_in_its_styles() {
    let (mut s, _) = vector();
    run(
        &mut s,
        "command.batch",
        json!({"commands": [{"command": "layer.set", "params": {"layer": NAME, "visible": false}}], "label": "Layer Properties"}),
    );
    let bytes = saved(&mut s, &Dir::new(), "entries.odg");
    // The masters are `master` entries; the groups that stand for a master's shape or are an instance of one carry their `master` and their `id`.
    let root = document_file(&bytes);
    assert_eq!(
        root.children_named("master").count(),
        4,
        "the Rectangle master the square came from, the definition master and the two style masters"
    );
    let members: Vec<&El> = root.children_named("group").filter(|g| g.attr("master").is_some()).collect();
    assert_eq!(members.len(), 3, "the square, an instance of the Rectangle master, and its two members, instances of their style masters");
    assert!(members.iter().all(|g| g.attr("id").is_some()), "an instance carries its ID");
    // A group has no `draw:layer`; what is inside the members has the layer's name.
    let content = parse(&part_of(&bytes, "content.xml"));
    let mut found = Vec::new();
    all(&content, &mut found);
    assert!(found.iter().filter(|e| e.name == "draw:g").all(|g| g.attr("draw:layer").is_none()), "a draw:g has no draw:layer");
    assert!(found.iter().filter(|e| e.attr("draw:layer") == Some(NAME)).count() > 2, "the shapes inside the members are on the layer");
    // The layer's Visible cleared, Print kept: `printer`.
    let styles = part_of(&bytes, "styles.xml");
    let at = styles.find(&format!("draw:name=\"{NAME}\"")).expect("the layer is in the layer set");
    let (from, to) = (styles[..at].rfind('<').unwrap(), at + styles[at..].find('>').unwrap());
    assert!(styles[from..to].contains("draw:display=\"printer\""), "{}", &styles[from..to]);
}

/// `bytes` with DiaCraft's document file and its manifest row taken out: what another program's save leaves.
fn without_document_file(bytes: &[u8]) -> Vec<u8> {
    let package = diacraft_odg::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    let files: Vec<(String, Vec<u8>)> = package
        .parts()
        .filter(|n| !n.starts_with("DiaCraft/") && *n != "mimetype" && *n != "META-INF/manifest.xml")
        .map(|n| (n.to_owned(), package.part(n).unwrap().to_vec()))
        .collect();
    crate::odg_build::package(crate::odg_build::DRAWING, files)
}

/// How a shape and what is inside it stand, in drawing order: each one's kind and shown text, and how deep it is. Coordinates are left out: a group of a file with no entry for it takes its
/// frame from its members.
fn outline(shape: &Shape, depth: usize, out: &mut Vec<String>) {
    out.push(format!("{depth} {:?} {:?}", shape.kind, shown(shape)));
    for child in shape.children.iter().filter(|c| !c.del) {
        outline(child, depth + 1, out);
    }
}

#[test]
fn an_odg_without_the_document_file_opens_with_the_members_drawn_and_no_definition() {
    let (mut s, host) = vector();
    let dir = Dir::new();
    let bytes = saved(&mut s, &dir, "whole.odg");
    let mut before = Vec::new();
    outline(shape_of(doc(&s), 1, host).expect("the square"), 0, &mut before);
    let path = dir.write("alone.odg", &without_document_file(&bytes));
    let mut alone = opened(&path);
    let listed = run(&mut alone, "data_graphic.list", json!({}));
    assert_eq!(listed["definitions"], json!([]), "the masters went with the file");
    assert!(listed["shapes"].as_array().expect("shapes").iter().all(|h| h["definition"].is_null()), "no square names a definition");
    let top = doc(&alone).pages.iter().next().expect("a page").shapes.iter().next().expect("the square is there").clone();
    assert_eq!(top.kind, ShapeType::Group);
    assert_eq!(top.children.iter().filter(|c| c.kind == ShapeType::Group).count(), 2, "a group of its two members");
    let mut after = Vec::new();
    outline(&top, 0, &mut after);
    assert_eq!(after, before, "the same shapes, drawn as before");
    check_session(&alone).unwrap();
}

#[test]
fn an_odg_that_was_saved_and_reopened_takes_a_redraw_after_a_style_change_and_saves_it() {
    let (mut s, _) = vector();
    let dir = Dir::new();
    saved(&mut s, &dir, "redraw.odg");
    let path = dir.path("redraw.odg");
    let mut again = opened(&path);
    run(&mut again, "data_graphic.item", json!({"name": NAME, "index": 1, "item": {"type": "text", "field": "{Name}", "style": "Sail Tag"}}));
    run(&mut again, "file.save", json!({}));
    let mut third = opened(&path);
    let listed = run(&mut third, "data_graphic.list", json!({}));
    assert_eq!(listed["definitions"][0]["items"][0]["style"], "Sail Tag");
    let square = doc(&third).pages.iter().find(|p| p.id == 1).expect("page 1").shapes.iter().next().expect("the square").clone();
    let names: Vec<&str> = host_members(&square).iter().filter_map(|m| m.name_u.as_deref()).collect();
    assert_eq!(names, ["Progress bar", "Sail Tag"]);
    check_session(&third).unwrap();
}
