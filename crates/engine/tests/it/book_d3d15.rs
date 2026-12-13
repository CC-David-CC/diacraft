//! The gauge of a book file draws the day's value and the cells a drop worked out are held as the instance's
//! own cells (the owner's ruling of 2026-12-09 on where a drop holds its answers); an opened file reads a container's cell as the container holds it, and an edit of a text works a cell that reads it out and
//! gives the instance its own (the owner's ruling of 2026-12-09). Every input is built in code and the clock is the test's.
//!
//! The gauge, as the vector has it: a group G with the date `Joined` and three cells that follow `DOCLASTSAVE()` (`Tenure`, `Shown` and `Share`), a member T whose text is one field
//! that shows `Shown`, and a member N whose `Angle` is the needle's end, read from `Share`. Each cell holds the number of the day the master was saved, as its cache.

use diacraft_doc::{Document, FormulaSlot, Owner, Resolver, RowKey, SectionKey, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::run;
use crate::stencil_open::{CT_STENCIL, Dir, LOOK, box_cells, ids};

/// 2030-04-05 12:00 UTC.
const NOW: i64 = 1_901_620_800;
const NOW_TEXT: &str = "2030-04-05T12:00:00Z";
/// The tenure on that day, from 2020-01-01: 3,747.5 days over 365.25.
const TENURE: f64 = 10.2601;

fn core(modified: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dcterms:modified xsi:type="dcterms:W3CDTF">{modified}</dcterms:modified></cp:coreProperties>"#
    )
}

fn session() -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(NOW));
    s
}

/// The master's shape: the gauge group (5) and its members, T (6) and N (7).
fn gauge_shape() -> String {
    let group = format!(
        r#"{LOOK}{}<Section N="Property"><Row N="Joined"><Cell N="Value" V="2020-01-01T00:00:00" U="DATE"/></Row>
<Row N="Tenure"><Cell N="Value" V="0.2" F="(DOCLASTSAVE()-Prop.Joined)/365.25ED"/></Row></Section>
<Section N="User"><Row N="Shown"><Cell N="Value" V="0.2" U="STR" F="FORMAT(Prop.Tenure,&quot;0.0&quot;)"/></Row>
<Row N="Share"><Cell N="Value" V="0.02" F="MIN(1,MAX(0,Prop.Tenure/10))"/></Row></Section>
<Shapes>{}{}</Shapes>"#,
        box_cells(2.0, 2.0),
        shape_with(
            6,
            r#" Type="Shape""#,
            r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="0.4"/>
<Section N="Field"><Row IX="0"><Cell N="Value" V="0.2" U="STR" F="Sheet.5!User.Shown"/></Row></Section><Text><fld IX="0">0.2</fld></Text>"#
        ),
        shape_with(
            7,
            r#" Type="Shape""#,
            &format!(r#"{}<Cell N="Angle" V="1.2566370614359172" U="DEG" F="75DEG-Sheet.5!User.Share*150DEG"/>"#, box_cells(0.8, 0.1))
        ),
    );
    shape_with(5, r#" Type="Group""#, &group)
}

/// The stencil, saved on 2020-03-14.
fn gauge_stencil() -> Vec<u8> {
    VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .core(&core("2020-03-14T00:00:00Z"))
        .master(MasterSpec::new(1, "Gauge").attrs(&ids(31, 32)).shapes(&gauge_shape()))
        .page(PageSpec::new(1, "Page-1").without_part())
        .build()
}

/// A drawing last saved at the moment of the test, with one instance of the gauge (10) whose members are 11 and 12, and **no cell of its own**; `own` is more cells of the group.
fn gauge_file(own: &str) -> Vec<u8> {
    let members = format!("{}{}", shape_with(11, r#" Type="Shape" MasterShape="6""#, ""), shape_with(12, r#" Type="Shape" MasterShape="7""#, ""));
    let page =
        shape_with(10, r#" Type="Group" Master="1""#, &format!(r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/>{own}<Shapes>{members}</Shapes>"#));
    VsdxBuilder::new()
        .core(&core(NOW_TEXT))
        .master(MasterSpec::new(1, "Gauge").shapes(&gauge_shape()))
        .page(PageSpec::new(1, "Page-1").shapes(&page))
        .build()
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

/// The ids of the members of group `id` of page 1.
fn members(s: &Session, id: u32) -> Vec<u32> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().children.iter().map(|c| c.id).collect()
}

fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    run(s, "sheet.cell", json!({"page": 1, "id": id, "cell": name}))["value"].clone()
}

fn number(s: &mut Session, id: u32, name: &str) -> f64 {
    let value = cell(s, id, name);
    value.as_f64().unwrap_or_else(|| panic!("shape {id} {name}: {value}"))
}

/// A cell the shape holds itself: whether its formula is `Inh`, and its value text. `row` is the section and row the cell is in, or none for a cell directly on the shape.
fn held(d: &Document, id: u32, row: Option<(&str, RowKey)>, name: &str) -> Option<(bool, String)> {
    let at = d.find_shape(Owner::Page(1), id)?;
    let shape = d.shape(&at)?;
    let found = match row {
        None => shape.sheet.cell(name)?.clone(),
        Some((section, key)) => shape.sheet.section(&SectionKey::new(section, None))?.row(&key)?.cells.get(name)?.clone(),
    };
    Some((matches!(found.formula, FormulaSlot::Inherit), found.value.as_ref()?.text().to_owned()))
}

/// The five cells the gauge's chain makes, as the shapes hold them.
fn five_held(d: &Document, group: u32, t: u32, n: u32) -> [Option<(bool, String)>; 5] {
    let prop = |name: &str| Some(("Property", RowKey::name(name)));
    let user = |name: &str| Some(("User", RowKey::name(name)));
    [
        held(d, group, prop("Tenure"), "Value"),
        held(d, group, user("Shown"), "Value"),
        held(d, group, user("Share"), "Value"),
        held(d, t, Some(("Field", RowKey::Ix(0))), "Value"),
        held(d, n, None, "Angle"),
    ]
}

/// The five cells of the gauge's chain as the instance holds them: each its own, `F` `Inh`, with the day's answer (the needle's angle in radians, as a model holds it).
fn assert_the_five_are_held(own: &[Option<(bool, String)>; 5]) {
    let [Some(tenure), Some(shown), Some(share), Some(field), Some(angle)] = own.clone() else {
        panic!("the five cells are the instance's own: {own:?}")
    };
    assert!(own.iter().flatten().all(|(inherited, _)| *inherited), "each is `F` `Inh`: {own:?}");
    assert!((tenure.1.parse::<f64>().unwrap() - TENURE).abs() < 0.001, "{tenure:?}");
    assert_eq!((shown.1.as_str(), field.1.as_str()), ("10.3", "10.3"));
    assert!((share.1.parse::<f64>().unwrap() - 1.0).abs() < 1e-9, "{share:?}");
    assert!((angle.1.parse::<f64>().unwrap() - (-75.0_f64).to_radians()).abs() < 1e-6, "the needle's own angle: {angle:?}");
}

/// The characters the renderer lays out for shape `id`: a field shows `10.3` in four, and the master's `0.2` in three.
fn drawn_characters(s: &Session, id: u32) -> usize {
    let block = diacraft_render::Renderer::new().shape_text(doc(s), 1, id).expect("the text lays out");
    block.laid.lines.iter().map(|line| line.chars.len()).sum()
}

/// The text the editors and Find read: the shape's shown parts, characters and fields' texts in order.
fn shown_text(s: &Session, id: u32) -> String {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    shown_parts_with(&Resolver::new(d), &at)
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

/// Every reader shows the day's numbers: the ShapeSheet's cells, the field, and the needle.
fn shows_the_day(s: &mut Session, group: u32, t: u32, n: u32) {
    let tenure = number(s, group, "Prop.Tenure.Value");
    assert!((tenure - TENURE).abs() < 0.001, "the tenure worked out: {tenure}");
    assert_eq!(cell(s, group, "User.Shown.Value"), json!("10.3"), "the text that formats it");
    assert_eq!(number(s, group, "User.Share.Value"), 1.0, "the share, clamped");
    assert_eq!(cell(s, t, "Fields.Value"), json!("10.3"), "the field's value");
    let angle = number(s, n, "Angle");
    assert!((angle + 75.0).abs() < 1e-6, "the needle at the end of its travel, in degrees: {angle}");
}

#[test]
fn doclastsave_v9_a_drop_works_the_chain_out_and_holds_the_answers_as_the_instances_own_cells() {
    let dir = Dir::new();
    let stencil = dir.write("gauge.vssx", &gauge_stencil());
    let mut s = session();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "stencil.open", json!({"path": stencil}));
    let group =
        run(&mut s, "shape.drop", json!({"master": "Gauge", "stencil": "file-1", "page": 1, "x": 4.0, "y": 4.0}))["id"].as_u64().unwrap() as u32;
    let [t, n]: [u32; 2] = members(&s, group).try_into().expect("the gauge has two members");
    shows_the_day(&mut s, group, t, n);
    assert_eq!(drawn_characters(&s, t), 4, "the picture draws `10.3`, and not the master's `0.2`");
    assert_eq!(shown_text(&s, t), "10.3", "the text the editors read");

    // By the owner's ruling of 2026-12-09, each answer that differs from the master's cache is the instance's own cell, `F` `Inh` with the new value.
    assert_the_five_are_held(&five_held(doc(&s), group, t, n));

    // The file the drop is saved to holds them as well, and a session that opens it shows the same.
    let path = dir.path("gauge.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    back.pin_clock(Some(NOW));
    run(&mut back, "file.open", json!({"path": path}));
    let [back_t, back_n]: [u32; 2] = members(&back, group).try_into().expect("the saved gauge has two members");
    assert_the_five_are_held(&five_held(doc(&back), group, back_t, back_n));
    shows_the_day(&mut back, group, back_t, back_n);
}

#[test]
fn doclastsave_2_an_opened_file_that_holds_no_cell_of_the_instance_shows_the_day_too() {
    let dir = Dir::new();
    let path = dir.write("gauge.vsdx", &gauge_file(""));
    let mut s = session();
    run(&mut s, "file.open", json!({"path": path}));
    shows_the_day(&mut s, 10, 11, 12);
    assert_eq!(drawn_characters(&s, 11), 4, "the picture draws `10.3`");
    // Reading is no edit: the instance still holds none of the five, and the drawing is as it was opened.
    assert_eq!(five_held(doc(&s), 10, 11, 12), [None, None, None, None, None]);
    assert!(!s.is_dirty(), "reading changed nothing");
}

#[test]
fn doclastsave_2_the_chain_stops_at_a_cell_the_instance_holds() {
    // The file holds `User.Shown` as the instance's own cell, `7.7`: the file's word. The field that reads it is a cache of the master's formula, with no call that answers
    // for the shape on the way to it, so it is read as saved; the needle reads `Share`, which still follows `Prop.Tenure`.
    let own = r#"<Section N="User"><Row N="Shown"><Cell N="Value" V="7.7" U="STR" F="Inh"/></Row></Section>"#;
    let dir = Dir::new();
    let path = dir.write("held.vsdx", &gauge_file(own));
    let mut s = session();
    run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(cell(&mut s, 10, "User.Shown.Value"), json!("7.7"), "the value the instance holds");
    assert_eq!(cell(&mut s, 11, "Fields.Value"), json!("0.2"), "the master's cache of the field: nothing worked out on the way to it");
    let angle = number(&mut s, 12, "Angle");
    assert!((angle + 75.0).abs() < 1e-6, "{angle}");
}
