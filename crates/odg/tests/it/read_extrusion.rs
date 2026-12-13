//! **A custom shape with `draw:extrusion="true"` reads as the ordinary custom shape it is** (as amended,
//! the owner's rulings (b) and Q-ODGEXTRUDE (a), 2026-12-07; the bullets on texts and flips): its outline, its listed
//! glue points as rows 4 on, its text and its text block. It was an object DiaCraft could not draw, a placeholder called "3-D scene" with none of these. A fontwork stays such an object.
//!
//! Two fixtures: a shape DiaCraft wrote (the writer's own output, whose style holds DiaCraft's data for the effect cells and whose geometry holds the extrusion gives them, since
//!) and a shape in the form LibreOffice writes an extrusion, written here by hand.
//!
//! The effect cells that reads from the extrusion's markup are, tested in the engine (`effects_extrusion_read`).

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, RawNode, Row, RowKey, Section, SectionKey, Shape, ShapeType, Text, TextPart, Value};
use diacraft_odg::{Limits, ReadReport, WriteOptions, read, write_with};

use crate::docfile::rebuild;
use crate::drawing::{Drawing, cell, num, odf, page, row_cell, shape};
use crate::model_write::blank;
use crate::write_core::{Open, open, open_bytes, part, real, shape_mut};
use crate::write_splice_flip::{attr, drawing, element, geometry, id_of, put, shape_named};

/// The attributes of an extrusion as LibreOffice writes them on a `draw:enhanced-geometry` (the list, and the ones no cell takes: the origin, the rotation centre, the segments).
const LIBREOFFICE_EXTRUSION: &str = concat!(
    r#" draw:extrusion-allowed="true" draw:text-path-allowed="false" draw:extrusion="true" draw:extrusion-depth="36pt 0" draw:extrusion-origin="0.5 -0.5""#,
    r#" draw:extrusion-rotation-center="(0 0 0)" draw:extrusion-number-of-line-segments="30" draw:extrusion-first-light-direction="(50000 0 10000)""#
);

/// The two listed glue points of the shapes here, at the top left and the bottom right corners: rows 4 and 5.
const LISTED: &str = r#" draw:glue-points="0 0 21600 21600" draw:glue-point-leaving-directions="270 90""#;

/// A custom shape called `name`, 4 cm by 2 cm at `x`, with the text `Pump` and `attrs` on its geometry (a right triangle with a text area).
fn custom(name: &str, x: &str, attrs: &str) -> String {
    format!(
        concat!(
            r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="{name}" xml:id="{name}" draw:id="{name}" svg:x="{x}" svg:y="5cm" svg:width="4cm" svg:height="2cm">"#,
            r#"<text:p>Pump</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:text-areas="0 5400 21600 16200"{listed}"#,
            r#" draw:enhanced-path="M 0 0 L 21600 21600 0 21600 Z N"{attrs}/></draw:custom-shape>"#
        ),
        name = name,
        x = x,
        listed = LISTED,
        attrs = attrs,
    )
}

fn open_report(bytes: Vec<u8>) -> (Open, ReadReport) {
    let (_, report) = read(&bytes, &Limits::default()).unwrap_or_else(|e| panic!("did not read: {e}"));
    (open_bytes(bytes), report)
}

/// The characters of a shape's text.
fn chars(shape: &Shape) -> String {
    let parts = shape.text.as_ref().map(|t| t.parts.as_slice()).unwrap_or_default();
    parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect()
}

/// The shape's text with the words `from` made `to`, as a person types over them.
fn retype(doc: &mut Document, id: u32, from: &str, to: &str) {
    let shape = shape_mut(doc, 0, id);
    let mut text: Text = (**shape.text.as_ref().expect("a text")).clone();
    for part in &mut text.parts {
        if let TextPart::Chars(c) = part {
            *c = Arc::from(c.replace(from, to).as_str());
        }
    }
    shape.text = Some(Arc::new(text));
}

fn section<'a>(shape: &'a Shape, name: &str, ix: Option<u32>) -> Option<&'a Section> {
    shape.sheet.section(&SectionKey::new(name, ix)).map(|s| &**s)
}

/// How many rows the shape's `Connection` section holds.
fn connection_rows(shape: &Shape) -> usize {
    section(shape, "Connection", None).map_or(0, |s| s.rows.len())
}

/// The sections of a shape that say what it is drawn from: its outline, its connection points, its handles and its geometry's own `User` rows.
fn sections_of(shape: &Shape) -> Vec<(String, Option<u32>, Vec<Arc<Row>>)> {
    shape.sheet.sections.iter().map(|s| (s.name.as_str().to_owned(), s.ix, s.rows.iter().cloned().collect())).collect()
}

/// The `User` row a placeholder is labelled by.
fn label(shape: &Shape) -> Option<&Cell> {
    row_cell_named(shape, "User", "ODFObject", "Value")
}

fn row_cell_named<'a>(shape: &'a Shape, section: &str, row: &str, name: &str) -> Option<&'a Cell> {
    shape.sheet.section(&SectionKey::new(section, None))?.row(&RowKey::name(row))?.cells.get(name)
}

/// `to` is `from` as the reader reads an ordinary custom shape: the same outline, rows, text, text block and size, and no placeholder.
#[track_caller]
fn is_the_ordinary_shape(to: &Shape, from: &Shape, what: &str) {
    assert_eq!(to.kind, ShapeType::Shape, "{what}: an ordinary shape");
    assert!(label(to).is_none() && to.foreign.is_none(), "{what}: no placeholder");
    assert_eq!(sections_of(to), sections_of(from), "{what}: the outline and the rows");
    assert_eq!(chars(to), chars(from), "{what}: the text");
    for name in ["Width", "Height", "LocPinX", "LocPinY", "TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtAngle", "FlipX", "FlipY"] {
        assert_eq!(cell(to, name).map(|c| &c.value), cell(from, name).map(|c| &c.value), "{what}: {name}");
    }
}

/// Q-ODGEXTRUDE (a): an extruded custom shape of another program's drawing reads whole, as its twin with no extrusion does, and it is no object (it was the placeholder
/// "3-D scene").
#[test]
fn an_extruded_custom_shape_of_another_program_reads_as_the_ordinary_custom_shape_it_is() {
    let (o, report) = open_report(drawing(&format!("{}{}", custom("E", "2cm", LIBREOFFICE_EXTRUSION), custom("F", "8cm", ""))).bytes());
    let (extruded, flat) = (shape_named(&o.doc, "E"), shape_named(&o.doc, "F"));
    is_the_ordinary_shape(extruded, flat, "an extrusion");
    assert_eq!(report.object_placeholders, 0, "no placeholder: {report:?}");
    // The outline: a triangle's three points and its close. The listed points are rows 4 and 5, past the four standard rows.
    assert!(section(extruded, "Geometry", Some(0)).is_some_and(|g| g.rows.len() == 4), "the outline");
    assert_eq!(connection_rows(extruded), 6);
    assert_eq!(chars(extruded), "Pump");
    // The extrusion's attributes are held with the geometry they came on, for the save to write them back.
    let kept = odf(extruded).kept;
    let geometry = kept.iter().find_map(|placed| match &placed.node {
        RawNode::Element(el) if el.name.ends_with("enhanced-geometry") => Some(el),
        _ => None,
    });
    let geometry = geometry.expect("the geometry is kept");
    for name in [
        "draw:extrusion",
        "draw:extrusion-depth",
        "draw:extrusion-origin",
        "draw:extrusion-rotation-center",
        "draw:extrusion-number-of-line-segments",
    ] {
        assert!(geometry.attrs.get(name).is_some(), "{name} is held: {geometry:?}");
    }
}

/// A save with no edit writes the drawing as it is; the plain visit through the model keeps every extrusion attribute on the geometry written.
#[test]
fn an_extrusion_comes_back_from_a_save_with_no_edit_and_from_a_visit_through_the_model() {
    let o = open(&drawing(&custom("E", "2cm", LIBREOFFICE_EXTRUSION)));
    let again = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("refused: {e}"));
    assert!(!again.edited && again.bytes == o.bytes, "no edit");
    let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("refused: {e}"));
    let e = element(&part(&written.bytes, "content.xml"), "E");
    for want in [
        ("draw:extrusion", "true"),
        ("draw:extrusion-depth", "36pt 0"),
        ("draw:extrusion-origin", "0.5 -0.5"),
        ("draw:extrusion-rotation-center", "(0 0 0)"),
        ("draw:extrusion-number-of-line-segments", "30"),
        ("draw:extrusion-first-light-direction", "(50000 0 10000)"),
    ] {
        assert_eq!(attr(geometry(&e), want.0).as_deref(), Some(want.1), "{e}");
    }
    let (back, _) = open_report(written.bytes);
    is_the_ordinary_shape(shape_named(&back.doc, "E"), shape_named(&o.doc, "E"), "the visit");
}

/// An edit of the words of an extruded shape is written and read ("a text given to it is written as on any custom shape"); it was refused in words, and dropped
/// before that.
#[test]
fn a_text_given_to_an_extruded_shape_is_written_by_a_save_into_the_file_and_by_the_model_writer() {
    let o = open(&drawing(&custom("E", "2cm", LIBREOFFICE_EXTRUSION)));
    let mut doc = o.doc.clone();
    retype(&mut doc, id_of(&o, "E"), "Pump", "Valve");
    let spliced = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("refused: {e}"));
    let (back, _) = open_report(spliced.bytes.clone());
    assert_eq!(chars(shape_named(&back.doc, "E")), "Valve", "the save into the file");
    assert_eq!(attr(geometry(&element(&part(&spliced.bytes, "content.xml"), "E")), "draw:extrusion").as_deref(), Some("true"));
    let model = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("refused: {e}"));
    let (back, _) = open_report(model.bytes);
    assert_eq!(chars(shape_named(&back.doc, "E")), "Valve", "the model writer");
}

/// A flip of an extruded shape is its mirrors and the turn of its text beside them, as for its twin with no extrusion (the bullet on flips, item 1); the turn of the
/// text was left as it was.
#[test]
fn a_flip_of_an_extruded_shape_writes_the_mirrors_and_the_text_turn_as_a_flat_shape_gets_them() {
    let turned = format!(r#"{LIBREOFFICE_EXTRUSION} draw:text-rotate-angle="30""#);
    let o = open(&drawing(&format!("{}{}", custom("E", "2cm", &turned), custom("F", "8cm", r#" draw:text-rotate-angle="30""#))));
    let mut doc = o.doc.clone();
    for name in ["E", "F"] {
        put(&mut doc, id_of(&o, name), "FlipX", 1.0);
    }
    let written = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("refused: {e}"));
    let content = part(&written.bytes, "content.xml");
    let attrs = |name: &str| {
        let e = element(&content, name);
        let g = geometry(&e);
        (attr(g, "draw:mirror-horizontal"), attr(g, "draw:text-rotate-angle"))
    };
    assert_eq!(attrs("E"), attrs("F"), "{content}");
    let (back, _) = open_report(written.bytes);
    for name in ["E", "F"] {
        let (want, got) = (num(cell(shape_named(&doc, name), "TxtAngle")), num(cell(shape_named(&back.doc, name), "TxtAngle")));
        assert!((want - got).abs() < 1e-9, "{name}: the text turn reads back as the session has it: {want} against {got}");
    }
}

/// A fontwork stays an object DiaCraft cannot draw, also when it is extruded too: no outline, no text, no listed rows, and its own label.
#[test]
fn a_fontwork_stays_an_object_that_cannot_be_drawn_whether_or_not_it_is_extruded() {
    for attrs in [r#" draw:text-path="true""#, r#" draw:text-path="true" draw:extrusion="true""#] {
        let (o, report) = open_report(drawing(&custom("W", "2cm", attrs)).bytes());
        let shape = shape_named(&o.doc, "W");
        assert_eq!(shape.kind, ShapeType::Foreign, "{attrs}");
        assert_eq!(label(shape).and_then(|c| c.value.as_ref()).map(Value::text), Some("Fontwork"), "{attrs}");
        assert!(section(shape, "Geometry", Some(0)).is_none() && shape.text.is_none(), "{attrs}");
        assert_eq!((connection_rows(shape), report.object_placeholders), (4, 1), "{attrs}");
    }
}

// ---- a shape DiaCraft wrote -----------------------------------------------------------------------------------------------------------------------------------

/// The effect cells: a parallel turn, a top bevel, a depth and its colour, the material and the light. The number is in the cell's own unit (inches and radians).
const EFFECTS: [(&str, f64, &str); 11] = [
    ("RotationType", 1.0, ""),
    ("RotationXAngle", 0.523_598_775_598_298_8, "DEG"),
    ("RotationYAngle", 0.174_532_925_199_432_96, "DEG"),
    ("BevelDepthSize", 12.0 / 72.0, "PT"),
    ("BevelTopType", 1.0, ""),
    ("BevelTopWidth", 6.0 / 72.0, "PT"),
    ("BevelTopHeight", 6.0 / 72.0, "PT"),
    ("BevelMaterialType", 4.0, ""),
    ("BevelLightingType", 1.0, ""),
    ("BevelLightingAngle", 0.0, "DEG"),
    ("BevelContourSize", 2.0 / 72.0, "PT"),
];

/// A drawing with one rectangle (id 1) with the text `Pump`, the effect cells above, and two connection points past the four standard ones.
fn with_effects() -> Document {
    let mut doc = blank(1);
    let shape = shape_mut(&mut doc, 0, 1);
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("Pump"))], ..Default::default() }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value, unit) in EFFECTS {
        let cell = Cell::constant(Value::from_number(value).unwrap());
        sheet.cells.insert(CellName::new(name), if unit.is_empty() { cell } else { cell.with_unit(unit) });
    }
    sheet.cells.insert(CellName::new("BevelDepthColor"), Cell::constant(Value::from_text("#808080")));
    let width = sheet.cells.get("Width").and_then(|c| c.value.as_ref()?.number()).unwrap();
    let height = sheet.cells.get("Height").and_then(|c| c.value.as_ref()?.number()).unwrap();
    let at = sheet.sections.iter().position(|s| s.name.as_str() == "Connection").unwrap();
    let mut connection = (*sheet.sections[at]).clone();
    for (ix, share) in [(4u32, 0.25), (5, 0.75)] {
        let mut row = Row { ix: Some(ix), ..Row::default() };
        let formula = format!("Width*{share}");
        row.cells.insert(CellName::new("X"), Cell::read(Some(&formula), Some(&(width * share).to_string()), Some("IN"), None, &mut 1_000));
        row.cells.insert(CellName::new("Y"), Cell::read(Some("Height*1"), Some(&height.to_string()), Some("IN"), None, &mut 1_000));
        for (name, value) in [("DirX", 0.0), ("DirY", 1.0), ("Type", 0.0)] {
            row.cells.insert(CellName::new(name), Cell::constant(Value::from_number(value).unwrap()));
        }
        connection.rows.push(Arc::new(row));
    }
    sheet.sections[at] = Arc::new(connection);
    doc
}

/// The package DiaCraft writes of [`with_effects`], which holds the extrusion gives its effect cells, and before it its twin with the extrusion's attributes and the
/// colour of its sides taken out again.
fn plain_and_extruded() -> (Vec<u8>, Vec<u8>) {
    let extruded = write_with(&with_effects(), None, &WriteOptions::default()).unwrap_or_else(|e| panic!("refused: {e}")).bytes;
    let plain = rebuild(
        &extruded,
        |name, bytes| {
            if name != "content.xml" {
                return Some(bytes.to_vec());
            }
            let mut content = String::from_utf8(bytes.to_vec()).unwrap();
            for held in [
                "<draw:enhanced-geometry ",
                "diacraft:cells=",
                "draw:glue-points=",
                " draw:extrusion=\"true\"",
                " draw:secondary-fill-color=\"#808080\"",
            ] {
                assert!(content.contains(held), "{held}: {content}");
            }
            for attribute in [" draw:extrusion", " dr3d:", " draw:secondary-fill-color"] {
                while let Some(from) = content.find(attribute) {
                    let open = from + content[from..].find('"').unwrap() + 1;
                    let to = open + content[open..].find('"').unwrap();
                    content.replace_range(from..=to, "");
                }
            }
            Some(content.into_bytes())
        },
        |manifest| manifest.to_owned(),
    );
    (plain, extruded)
}

/// R35 part 1 (forced by the round trip): a shape DiaCraft wrote, whose style holds DiaCraft's data for the effect cells, reads back with its outline, its glue points, its text and
/// its effect cells, as the same file with no extrusion does; no placeholder and nothing said to be stale.
#[test]
fn a_shape_diacraft_wrote_with_an_extrusion_reads_back_with_its_outline_glue_points_text_and_effect_cells() {
    let (plain, extruded) = plain_and_extruded();
    let (flat, before) = open_report(plain);
    let (o, report) = open_report(extruded);
    let (read_back, twin) = (shape(&o.doc, 0, 0), shape(&flat.doc, 0, 0));
    is_the_ordinary_shape(read_back, twin, "DiaCraft's own");
    assert_eq!(chars(read_back), "Pump");
    assert_eq!(connection_rows(read_back), 6, "the two points past the four standard ones");
    let sheet = Arc::clone(&shape(&with_effects(), 0, 0).sheet);
    for (name, _, _) in EFFECTS {
        let want = sheet.cells.get(name).and_then(|c| c.value.as_ref()?.number()).unwrap();
        let got = num(cell(read_back, name));
        assert!((want - got).abs() < 1e-8, "{name}: {got} for {want}");
    }
    assert_eq!(
        cell(read_back, "BevelDepthColor").and_then(|c| c.value.as_ref()).map(Value::text).map(str::to_ascii_lowercase),
        Some("#808080".to_owned())
    );
    assert_eq!(report.object_placeholders, 0);
    // (The plain twin has lost its extrusion, so its data of the effect cells is stale there and it says so.)
    assert!(report.warnings.iter().all(|w| before.warnings.contains(w)), "no warning the plain file does not give: {:?}", report.warnings);
    assert_eq!(report.warning_counts.get("diacraft_stale"), None);
    let again = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("refused: {e}"));
    assert!(!again.edited && again.bytes == o.bytes, "a save with no edit is no edit");
}

// ---- V106: an extrusion's listed glue points are rows (as noted: the case) --------------------------------------------

/// The ends of the connectors of `content`, in order.
fn ends(content: &str) -> Vec<String> {
    content.split("draw:end-glue-point=\"").skip(1).filter_map(|rest| rest.split('"').next()).map(str::to_owned).collect()
}

/// A custom shape with two listed glue points and an extrusion, and three connectors glued to it at 4, 5 and 2: the listed points are rows 4 and 5, each end names its row, and two visits
/// through the model write the ends 4, 5 and 2 with no `diacraft:glue="own"`.
#[test]
fn v106_an_extruded_shapes_listed_glue_points_are_rows_and_a_connector_keeps_its_end() {
    let connector = |name: &str, end: u32, y: u32| {
        format!(
            r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="{name}" draw:type="line" svg:x1="12cm" svg:y1="{y}cm" svg:x2="2cm" svg:y2="5cm" draw:end-shape="E" draw:end-glue-point="{end}"/>"#
        )
    };
    let shapes =
        format!("{}{}{}{}", custom("E", "2cm", r#" draw:extrusion="true""#), connector("C4", 4, 1), connector("C5", 5, 2), connector("C2", 2, 3));
    let mut doc = Drawing::a4().auto(crate::write_splice_flip::GR).page(&shapes).read().0;
    let e = shape_named(&doc, "E");
    assert_eq!(connection_rows(e), 6, "rows 4 and 5 are the listed points");
    // Row 4 is the top left corner, row 5 the bottom right one: the frame is 4 cm by 2 cm.
    for (ix, (x, y)) in [(4, (0.0, crate::drawing::cm(2.0))), (5, (crate::drawing::cm(4.0), 0.0))] {
        let place = (num(row_cell(e, "Connection", None, ix, "X")), num(row_cell(e, "Connection", None, ix, "Y")));
        assert!((place.0 - x).abs() < 1e-9 && (place.1 - y).abs() < 1e-9, "row {ix}: {place:?}");
    }
    let parts: Vec<Option<u32>> = page(&doc, 0).connects.iter().map(|c| c.to_part).collect();
    assert_eq!(parts, [Some(104), Some(105), Some(102)], "each end names its row");
    for visit in 1..=2 {
        let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("refused: {e}"));
        let content = part(&written.bytes, "content.xml");
        assert_eq!(ends(&content), ["4", "5", "2"], "visit {visit}: {content}");
        assert!(!content.contains("diacraft:glue="), "visit {visit}: {content}");
        doc = open_bytes(written.bytes).doc;
        assert_eq!(connection_rows(shape_named(&doc, "E")), 6, "visit {visit}");
    }
}
