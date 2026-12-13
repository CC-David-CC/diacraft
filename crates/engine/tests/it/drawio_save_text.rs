//! The text and data half of Save As draw.io's mapping (M-OUT-TEXT, M-OUT-DATA, vectors, and the
//! text and data parts of V38), with S-W4's HTML. The drawings are built by engine commands, saved with [`diacraft_engine::draw::save_drawio`], held to the file's text, and read
//! back with the draw.io reader and the engine's finish, as an opened file is.

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, CustomProp, Document, Format, Owner, RawAttrs, Resolver, RowKey, SectionKey, SheetRef, TextPart, Value,
    WriteOrigin,
};
use diacraft_engine::Session;
use diacraft_engine::draw::{copy_diagram, shown_parts_with};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::drawio_save_shapes::{attr, cell, key_of, reader_classes, reopen, save, style_of};
use crate::{blank_session, run};

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawings and the file

fn id_of(answer: Json) -> u32 {
    u32::try_from(answer["id"].as_u64().expect("an id")).unwrap()
}

fn drop_on(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    id_of(run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y})))
}

/// A session with one rectangle (page 1), its text `text`.
fn with_text(text: &str) -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_on(&mut s, "rectangle", 2.0, 6.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": text}));
    (s, id)
}

fn format(s: &mut Session, id: u32, params: Json) {
    let mut params = params;
    params["ids"] = json!([id]);
    run(s, "text.format", params);
}

/// Writes the cell `name` of shape `id` on page 1 as a formula.
fn formula(s: &mut Session, id: u32, name: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": name, "formula": formula}));
}

/// Writes cells straight, for what no command writes.
fn write(s: &mut Session, id: u32, writes: &[(CellAddr, Cell)]) {
    s.edit("test: cells", |doc| {
        let at = doc.find_shape(Owner::Page(1), id).expect("the shape");
        let writes = writes
            .iter()
            .map(|(addr, cell)| {
                let write = CellWrite { addr: addr.clone(), edit: CellEdit::Cell(cell.clone()), origin: WriteOrigin::AutomationForce };
                (SheetRef::Shape(at.clone()), write)
            })
            .collect();
        doc.write_batch(writes).unwrap();
        Ok(())
    })
    .unwrap();
}

fn text_cell(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

fn tooltip(s: &mut Session, id: u32, tip: &str) {
    write(s, id, &[(CellAddr::direct("Comment"), text_cell(tip))]);
}

/// The label of the cell `s<id>`: a wrapper's `label`, or the cell's `value`; `None` for a cell with no value.
fn label_of(xml: &str, id: u32) -> Option<String> {
    let element = cell(xml, &format!("s{id}"));
    if element.starts_with("<UserObject") { attr(element, "label") } else { attr(element, "value") }
}

fn style(xml: &str, id: u32) -> String {
    style_of(xml, &format!("s{id}"))
}

fn key(xml: &str, id: u32, name: &str) -> Option<String> {
    key_of(xml, &format!("s{id}"), name)
}

fn element(xml: &str, id: u32) -> &str {
    cell(xml, &format!("s{id}"))
}

fn count(saved: &diacraft_engine::draw::DrawioSave, class: &str) -> u64 {
    saved.written.notes.iter().find(|n| n.class == class).map_or(0, |n| n.count)
}

fn classes(saved: &diacraft_engine::draw::DrawioSave) -> Vec<(String, u64)> {
    saved.written.notes.iter().map(|n| (n.class.clone(), n.count)).collect()
}

/// The first shape of the reopened drawing's first page, and its parts.
fn first_shape(doc: &Document) -> (u32, u32) {
    let page = doc.first_foreground_page().expect("a page");
    (page.id, page.shapes.iter().next().expect("a shape").id)
}

fn shown(doc: &Document, page: u32, id: u32) -> Vec<TextPart> {
    let res = Resolver::new(doc);
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    shown_parts_with(&res, &at).into_owned()
}

fn characters(parts: &[TextPart]) -> String {
    parts
        .iter()
        .filter_map(|p| match p {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

/// A cell of shape `id` on page `page`, as text: found by inheritance, `None` when the cell holds nothing.
fn read(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<String> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let res = Resolver::new(doc);
    let found = res.resolve(&SheetRef::Shape(at), addr)?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn formula_of(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<String> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let res = Resolver::new(doc);
    let found = res.resolve(&SheetRef::Shape(at), addr)?;
    found.formula.cell.and_then(|c| c.formula.text()).map(str::to_owned)
}

fn in_row(section: &str, row: RowKey, name: &str) -> CellAddr {
    CellAddr::in_row(section, None, row, name)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V32: fields

/// A rectangle on the page "Plan" with the data `Cost` = 12 and the label "Cost: ", the field of `Prop.Cost`, " on ", the field of `PAGENAME()` and " at 50%".
fn v32_drawing() -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "page.rename", json!({"id": 1, "name": "Plan"}));
    let id = drop_on(&mut s, "rectangle", 2.0, 6.0);
    run(&mut s, "shapedata.define", json!({"id": id, "fields": [{"label": "Cost", "name": "Cost", "value": "12"}]}));
    // A field is no character of the text, so the places are counted in the characters alone: after "Cost: " and after "Cost:  on ".
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Cost:  on  at 50%"}));
    run(&mut s, "text.insert_field", json!({"id": id, "category": "page", "field": "name", "at": 10}));
    run(&mut s, "text.insert_field", json!({"id": id, "category": "shape_data", "field": "Cost", "at": 6}));
    (s, id)
}

#[test]
fn v32_fields_are_placeholders_in_a_plain_label_and_come_back_as_fields() {
    let (s, id) = v32_drawing();
    let (xml, saved) = save(s.document().unwrap());
    assert_eq!(label_of(&xml, id).as_deref(), Some("Cost: %Cost% on %page% at 50%%"), "{}", element(&xml, id));
    let wrapped = element(&xml, id);
    assert!(wrapped.starts_with("<UserObject") && wrapped.contains(" placeholders=\"1\"") && wrapped.contains(" Cost=\"12\""), "{wrapped}");
    assert_eq!(key(&xml, id, "html"), None, "{}", style(&xml, id));
    assert_eq!(count(&saved, "drawio_write_field_as_text"), 0, "{:?}", saved.written.notes);

    let back = reopen(&xml);
    let (page, made) = first_shape(&back);
    let parts = shown(&back, page, made);
    assert_eq!(characters(&parts), "Cost: 12 on Plan at 50%");
    let fields: Vec<u32> = parts.iter().filter_map(|p| if let TextPart::Fld { ix, .. } = p { Some(*ix) } else { None }).collect();
    assert_eq!(fields.len(), 2, "{parts:?}");
    let formulas: Vec<String> = fields.iter().map(|ix| formula_of(&back, page, made, &in_row("Field", RowKey::Ix(*ix), "Value")).unwrap()).collect();
    assert_eq!(formulas, ["Prop.Cost".to_owned(), "PAGENAME()".to_owned()]);
}

#[test]
fn v32_a_date_field_is_written_as_the_text_it_shows_and_counted() {
    let (mut s, id) = v32_drawing();
    run(&mut s, "text.insert_field", json!({"id": id, "category": "date_time", "field": "current"}));
    let parts = shown(s.document().unwrap(), 1, id);
    let date = parts.iter().rev().find_map(|p| if let TextPart::Fld { text, .. } = p { Some(text.to_string()) } else { None }).unwrap();
    assert!(!date.is_empty());
    let (xml, saved) = save(s.document().unwrap());
    let label = label_of(&xml, id).unwrap();
    assert!(label.contains("%Cost% on %page% at 50%%") && label.ends_with(&format!("{date}</div>")), "{label} / {date}");
    assert_eq!(count(&saved, "drawio_write_field_as_text"), 1, "{:?}", saved.written.notes);
}

/// A field that is not one of draw.io's names, a size here, is its shown text; a label with no placeholder keeps a single `%`.
#[test]
fn a_field_with_no_placeholder_is_its_shown_text_and_a_percent_stays_single() {
    let (mut s, id) = with_text("50% of ");
    run(&mut s, "text.insert_field", json!({"id": id, "category": "geometry", "field": "width"}));
    let shown_text = characters(&shown(s.document().unwrap(), 1, id));
    let (xml, saved) = save(s.document().unwrap());
    let label = label_of(&xml, id).unwrap();
    assert!(label.contains(&shown_text) && !label.contains("%%"), "{label}");
    assert!(!element(&xml, id).contains("placeholders"), "{}", element(&xml, id));
    assert_eq!(count(&saved, "drawio_write_field_as_text"), 1);
}

/// The four functions of draw.io's own names, and the name a property was written under (two rows of one name are `a_b` and `a_b_2`).
#[test]
fn the_page_and_file_functions_and_a_second_property_of_one_name_are_placeholders() {
    let (mut s, id) = with_text("");
    run(
        &mut s,
        "shapedata.define",
        json!({"id": id, "fields": [{"label": "a b", "name": "first", "value": "1"}, {"label": "a_b", "name": "second", "value": "2"}]}),
    );
    run(&mut s, "text.insert_field", json!({"id": id, "category": "shape_data", "field": "second"}));
    for field in [("page", "page_number"), ("page", "page_count"), ("document", "filename")] {
        run(&mut s, "text.insert_field", json!({"id": id, "category": field.0, "field": field.1}));
    }
    let (xml, saved) = save(s.document().unwrap());
    assert_eq!(label_of(&xml, id).as_deref(), Some("%a_b_2%%pagenumber%%pagecount%%filename%"), "{}", element(&xml, id));
    let wrapped = element(&xml, id);
    assert!(wrapped.contains(" a_b=\"1\"") && wrapped.contains(" a_b_2=\"2\""), "{wrapped}");
    assert_eq!(count(&saved, "drawio_write_field_as_text"), 0);
}

/// A property of a function's placeholder name would take the placeholder, in the other editor and in our reading: that field is its text, counted.
#[test]
fn a_property_named_as_a_functions_placeholder_leaves_that_field_as_text() {
    let (mut s, id) = with_text("");
    run(&mut s, "shapedata.define", json!({"id": id, "fields": [{"label": "page", "name": "p", "value": "9"}]}));
    run(&mut s, "text.insert_field", json!({"id": id, "category": "page", "field": "name"}));
    let (xml, saved) = save(s.document().unwrap());
    let label = label_of(&xml, id).unwrap();
    assert!(label.contains("Page-1") && !label.contains("%page%"), "{label}");
    assert_eq!(count(&saved, "drawio_write_field_as_text"), 1, "{:?}", saved.written.notes);
    let back = reopen(&xml);
    let (page, made) = first_shape(&back);
    assert_eq!(characters(&shown(&back, page, made)), "Page-1");
}

#[test]
fn a_tooltip_of_a_label_with_placeholders_has_its_percents_doubled() {
    let (mut s, id) = v32_drawing();
    tooltip(&mut s, id, "50% done, not %page%");
    let (xml, _) = save(s.document().unwrap());
    assert_eq!(attr(element(&xml, id), "tooltip").as_deref(), Some("50%% done, not %%page%%"), "{}", element(&xml, id));
    let back = reopen(&xml);
    let (page, made) = first_shape(&back);
    assert_eq!(read(&back, page, made, &CellAddr::direct("Comment")).as_deref(), Some("50% done, not %page%"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V33: the cell's format and block

/// A 1 by 0.5 in box with "Hello" in bold Arial 0.12 in, black, centred in the middle, with margins of 0.02 in.
fn v33_drawing() -> (Session, u32) {
    let mut s = blank_session();
    let id = id_of(run(&mut s, "text.box", json!({"page": 1, "x": 2.0, "y": 6.0, "width": 1.0, "height": 0.5, "text": "Hello"})));
    format(
        &mut s,
        id,
        json!({"font": "Arial", "size": 8.64, "color": "#000000", "bold": true, "align": "center", "valign": "middle",
            "margin_left": 1.44, "margin_right": 1.44, "margin_top": 1.44, "margin_bottom": 1.44}),
    );
    (s, id)
}

const V33_KEYS: &str = "fontFamily=Arial;fontSize=12;fontColor=#000000;fontStyle=1;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=2;spacingRight=2;spacingTop=2;spacingBottom=2;";

#[test]
fn v33_one_bold_run_is_a_plain_label_with_the_cells_format() {
    let (s, id) = v33_drawing();
    let (xml, saved) = save(s.document().unwrap());
    assert!(style(&xml, id).contains(V33_KEYS), "{}", style(&xml, id));
    assert_eq!(label_of(&xml, id).as_deref(), Some("Hello"));
    assert_eq!(key(&xml, id, "html"), None);
    assert_eq!(count(&saved, "drawio_write_text_moved"), 0);
    assert_eq!(count(&saved, "drawio_write_text_format_dropped"), 0, "{:?}", saved.written.notes);

    let back = reopen(&xml);
    let (page, made) = first_shape(&back);
    for (name, want) in [("Style", 1.0), ("Size", 0.12)] {
        let got: f64 = read(&back, page, made, &in_row("Character", RowKey::Ix(0), name)).unwrap().parse().unwrap();
        assert!((got - want).abs() < 1e-9, "{name}: {got}");
    }
    assert_eq!(read(&back, page, made, &in_row("Character", RowKey::Ix(0), "Font")).as_deref(), Some("Arial"));
}

/// A run whose `Font` is 0, or empty, names no face and is drawn in the default face (Calibri, which
/// Carlito stands in for). The draw.io file says the face, as draw.io would otherwise use Helvetica, which is wider, and the label would wrap.
#[test]
fn a_run_whose_font_is_0_or_empty_is_written_in_the_default_face() {
    for font in ["0", ""] {
        let (mut s, id) = with_text("Hello");
        write(&mut s, id, &[(in_row("Character", RowKey::Ix(0), "Font"), text_cell(font))]);
        let (xml, _) = save(s.document().unwrap());
        assert_eq!(key(&xml, id, "fontFamily").as_deref(), Some("Calibri"), "{font:?}: {}", style(&xml, id));
        let copy = copy_diagram(s.document().unwrap(), 1, &[id]).unwrap();
        assert_eq!(key_of(&copy.xml, "2", "fontFamily").as_deref(), Some("Calibri"), "{font:?}: {}", style_of(&copy.xml, "2"));
    }
}

/// A run that names a face keeps writing it, in the file and in a copy.
#[test]
fn a_run_with_a_face_of_its_own_keeps_it() {
    let (mut s, id) = with_text("Hello");
    format(&mut s, id, json!({"font": "Arial"}));
    let (xml, _) = save(s.document().unwrap());
    assert_eq!(key(&xml, id, "fontFamily").as_deref(), Some("Arial"), "{}", style(&xml, id));
    let copy = copy_diagram(s.document().unwrap(), 1, &[id]).unwrap();
    assert_eq!(key_of(&copy.xml, "2", "fontFamily").as_deref(), Some("Arial"), "{}", style_of(&copy.xml, "2"));
}

#[test]
fn v33_the_four_places_a_block_can_be_outside_and_a_block_anywhere_else() {
    for (cells, keys) in [
        (("TxtPinY", "-Height*0.5"), ["verticalLabelPosition=bottom;", "verticalAlign=top;"]),
        (("TxtPinY", "Height*1.5"), ["verticalLabelPosition=top;", "verticalAlign=bottom;"]),
        (("TxtPinX", "-Width*0.5"), ["labelPosition=left;", "align=right;"]),
        (("TxtPinX", "Width*1.5"), ["labelPosition=right;", "align=left;"]),
    ] {
        let (mut s, id) = v33_drawing();
        formula(&mut s, id, cells.0, cells.1);
        let (xml, saved) = save(s.document().unwrap());
        let style = style(&xml, id);
        for want in keys {
            assert!(style.contains(want), "{cells:?}: {style}");
        }
        assert_eq!((style.matches(";align=").count(), style.matches(";verticalAlign=").count()), (1, 1), "each key once: {style}");
        assert_eq!(count(&saved, "drawio_write_text_moved"), 0, "{cells:?}");

        let back = reopen(&xml);
        let (page, made) = first_shape(&back);
        let got: f64 = read(&back, page, made, &CellAddr::direct(cells.0)).unwrap().parse().unwrap();
        let before: f64 = read(s.document().unwrap(), 1, id, &CellAddr::direct(cells.0)).unwrap().parse().unwrap();
        assert!((got - before).abs() < 1e-6, "{cells:?}: {got} {before}");
    }
    // Moved 0.3 in to the right: neither position key, and its margins say where it is.
    let (mut s, id) = v33_drawing();
    formula(&mut s, id, "TxtPinX", "Width*0.5+0.3 in");
    let (xml, saved) = save(s.document().unwrap());
    let moved = style(&xml, id);
    assert!(!moved.contains("LabelPosition") && !moved.contains("labelPosition"), "{moved}");
    assert!(moved.contains("spacingLeft=32;spacingRight=-28;"), "{moved}");
    assert_eq!(count(&saved, "drawio_write_text_moved"), 0, "{:?}", saved.written.notes);
    // A block of another size says so by its margins too: 2 in wide on a 1 in box, 50 px past each side.
    let (mut s, id) = v33_drawing();
    formula(&mut s, id, "TxtWidth", "Width*2");
    let (xml, saved) = save(s.document().unwrap());
    assert!(style(&xml, id).contains("spacingLeft=-48;spacingRight=-48;"), "{}", style(&xml, id));
    assert_eq!(count(&saved, "drawio_write_text_moved"), 0);
    // A turn that is no quarter has no form, and is counted.
    let (mut s, id) = v33_drawing();
    formula(&mut s, id, "TxtAngle", "45 deg");
    let (_, saved) = save(s.document().unwrap());
    assert_eq!(count(&saved, "drawio_write_text_moved"), 1);
}

#[test]
fn v33_hidden_text_a_quarter_turn_the_background_and_the_transparency() {
    // No command writes `HideText`: the catalogue lists no batch that does.
    let (mut s, id) = v33_drawing();
    write(&mut s, id, &[(CellAddr::direct("HideText"), Cell::constant(Value::from_text("1")))]);
    let (xml, _) = save(s.document().unwrap());
    assert!(style(&xml, id).contains("noLabel=1;"), "{}", style(&xml, id));

    let (mut s, id) = v33_drawing();
    for (name, value) in [("TxtAngle", "90 deg"), ("TxtWidth", "Height*1"), ("TxtHeight", "Width*1")] {
        formula(&mut s, id, name, value);
    }
    let (xml, saved) = save(s.document().unwrap());
    assert!(style(&xml, id).contains("horizontal=0;"), "{}", style(&xml, id));
    assert_eq!(count(&saved, "drawio_write_text_moved"), 0, "{:?}", saved.written.notes);

    let (mut s, id) = v33_drawing();
    formula(&mut s, id, "TextBkgnd", "RGB(255,0,0)");
    format(&mut s, id, json!({"transparency": 50}));
    let (xml, _) = save(s.document().unwrap());
    let style = style(&xml, id);
    assert!(style.contains("labelBackgroundColor=#FF0000;") && style.contains("textOpacity=50;"), "{style}");
}

/// The cell holds only the bits every run has.
#[test]
fn v33_a_run_that_differs_is_html_and_the_cell_holds_only_what_every_run_has() {
    let (mut s, id) = with_text("Hello world");
    format(&mut s, id, json!({"start": 0, "end": 5, "bold": true}));
    let (xml, _) = save(s.document().unwrap());
    let style = style(&xml, id);
    assert!(style.starts_with("html=1;"), "{style}");
    assert!(!style.contains("fontStyle="), "{style}");
    assert_eq!(label_of(&xml, id).as_deref(), Some("<div><b>Hello</b> world</div>"));
}

#[test]
fn a_run_differs_only_in_what_it_does_not_share_with_the_cell() {
    let (mut s, id) = with_text("ab cd ef");
    format(&mut s, id, json!({"font": "Arial", "size": 12, "color": "#000000", "underline": true}));
    format(
        &mut s,
        id,
        json!({"start": 3, "end": 5, "font": "Courier New", "size": 24, "color": "#FF0000", "bold": true, "italic": true, "strike": true}),
    );
    let (xml, _) = save(s.document().unwrap());
    let style = style(&xml, id);
    assert!(style.contains("fontFamily=Arial;fontSize=16.67;fontColor=#000000;fontStyle=4;"), "{style}");
    let want = "<div>ab <span style=\"font-family:Courier New;font-size:33.33px;color:#FF0000\"><b><i><s>cd</s></i></b></span> ef</div>";
    assert_eq!(label_of(&xml, id).as_deref(), Some(want));
}

#[test]
fn a_paragraph_aligned_otherwise_or_justified_says_so_in_its_div() {
    let (mut s, id) = with_text("one\ntwo");
    format(&mut s, id, json!({"align": "left"}));
    format(&mut s, id, json!({"start": 4, "end": 7, "align": "right"}));
    let (xml, _) = save(s.document().unwrap());
    assert!(style(&xml, id).contains("align=left;"), "{}", style(&xml, id));
    assert_eq!(label_of(&xml, id).as_deref(), Some("<div>one</div><div style=\"text-align:right\">two</div>"));

    let (mut s, id) = with_text("one");
    format(&mut s, id, json!({"align": "justify"}));
    let (xml, _) = save(s.document().unwrap());
    assert!(style(&xml, id).starts_with("html=1;") && style(&xml, id).contains("align=left;"), "{}", style(&xml, id));
    assert_eq!(label_of(&xml, id).as_deref(), Some("<div style=\"text-align:justify\">one</div>"));
}

#[test]
fn a_shape_with_no_text_has_no_value_and_its_line_breaks_are_line_feeds() {
    let (mut s, id) = with_text("one");
    let empty = drop_on(&mut s, "ellipse", 5.0, 6.0);
    let (xml, saved) = save(s.document().unwrap());
    assert_eq!(label_of(&xml, empty), None, "{}", element(&xml, empty));
    assert!(element(&xml, id).contains("value=\"one\""));
    assert_eq!(classes(&saved), []);
    let (mut s, id) = with_text("one\u{2028}two");
    format(&mut s, id, json!({"align": "center"}));
    let (xml, _) = save(s.document().unwrap());
    assert!(element(&xml, id).contains("value=\"one&#xa;two\""), "{}", element(&xml, id));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ S-W4: the HTML

/// A label with `<`, `&`, a tab, two spaces, a right-to-left paragraph, a bullet list, a subscript and an empty paragraph.
fn s_w4_drawing() -> (Session, u32) {
    let text = "a<b & c\td  e\none\ntwo\n\nx2";
    let (mut s, id) = with_text(text);
    format(&mut s, id, json!({"direction": "rtl"}));
    let at = |needle: &str| text.find(needle).map(|at| text[..at].chars().count()).unwrap();
    format(&mut s, id, json!({"start": at("one"), "end": at("two") + 3, "bullet": 1}));
    format(&mut s, id, json!({"start": at("x2") + 1, "end": at("x2") + 2, "position": "subscript"}));
    (s, id)
}

#[test]
fn s_w4_the_labels_html() {
    let (s, id) = s_w4_drawing();
    let (xml, saved) = save(s.document().unwrap());
    let want = "<div>a&lt;b &amp; c&nbsp;&nbsp;&nbsp;&nbsp;d &nbsp;e</div><ul><li>one</li><li>two</li></ul><div><br></div><div>x<sub>2</sub></div>";
    assert_eq!(label_of(&xml, id).as_deref(), Some(want), "{}", element(&xml, id));
    assert!(style(&xml, id).contains("textDirection=rtl;"), "{}", style(&xml, id));
    assert_eq!(count(&saved, "drawio_write_text_format_dropped"), 0, "a bullet's own hanging indent is the bullet: {:?}", saved.written.notes);

    let back = reopen(&xml);
    let (page, made) = first_shape(&back);
    let words = characters(&shown(&back, page, made));
    assert_eq!(words, "a<b & c\u{a0}\u{a0}\u{a0}\u{a0}d \u{a0}e\n\u{2022} one\n\u{2022} two\n\nx2");
    assert_eq!(read(&back, page, made, &in_row("Paragraph", RowKey::Ix(0), "Flags")).as_deref(), Some("1"));
    let lowered = shown(&back, page, made)
        .iter()
        .filter_map(|p| if let TextPart::Cp(ix) = p { Some(*ix) } else { None })
        .any(|ix| read(&back, page, made, &in_row("Character", RowKey::Ix(ix), "Pos")).as_deref() == Some("2"));
    assert!(lowered, "the subscript comes back");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: counted losses

#[test]
fn text_formats_with_no_place_are_counted_once_a_label() {
    let losses = [
        json!({"ind_left": 0.5}),
        json!({"ind_first": 0.2}),
        json!({"space_before": 6}),
        json!({"space_after": 6}),
        json!({"line_spacing": 200}),
        json!({"tabs": [{"position": 1.0}]}),
        json!({"spacing": 2}),
        json!({"case": "all_caps"}),
        json!({"case": "small_caps"}),
        json!({"scale": 150}),
        json!({"language": "fr-FR"}),
        json!({"ind_left": 0.5, "spacing": 2, "case": "all_caps"}),
    ];
    for loss in losses {
        let (mut s, id) = with_text("words");
        format(&mut s, id, loss.clone());
        let (_, saved) = save(s.document().unwrap());
        assert_eq!(count(&saved, "drawio_write_text_format_dropped"), 1, "{loss}: {:?}", saved.written.notes);
    }
    // The text's own transparency of one run that differs from the cell's.
    let (mut s, id) = with_text("words");
    format(&mut s, id, json!({"start": 0, "end": 2, "transparency": 40}));
    let (_, saved) = save(s.document().unwrap());
    assert_eq!(count(&saved, "drawio_write_text_format_dropped"), 1, "{:?}", saved.written.notes);
    // A bullet of DiaCraft's own mark and nothing else loses nothing counted.
    let (mut s, id) = with_text("words");
    format(&mut s, id, json!({"bullet": 3}));
    let (_, saved) = save(s.document().unwrap());
    assert_eq!(count(&saved, "drawio_write_text_format_dropped"), 0, "{:?}", saved.written.notes);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V36: data, tooltip and links

/// A rectangle with the data, the tooltip and the two links of V36, and a page "Detail"; and that page's ID.
fn v36_drawing() -> (Session, u32, u64) {
    let (mut s, id) = with_text("A");
    let detail = run(&mut s, "page.add", json!({"name": "Detail"}))["id"].as_u64().unwrap();
    run(
        &mut s,
        "shapedata.define",
        json!({"id": id, "page": 1, "fields": [
            {"label": "Cost", "name": "Cost", "type": "number", "format": "0.00", "value": 12},
            {"label": "Owner name", "name": "Owner", "value": "Ann"},
            {"name": "Note", "value": "x"},
        ]}),
    );
    tooltip(&mut s, id, "Tip");
    run(&mut s, "hyperlink.set", json!({"id": id, "page": 1, "links": [{"sub_address": "Detail"}, {"address": "https://example.com/"}]}));
    (s, id, detail)
}

#[test]
fn v36_the_data_the_tooltip_and_the_one_link() {
    let (s, id, detail) = v36_drawing();
    let (xml, saved) = save(s.document().unwrap());
    let wrapped = element(&xml, id);
    let want =
        format!("<UserObject label=\"A\" tooltip=\"Tip\" link=\"data:page/id,p{detail}\" Cost=\"12.00\" Owner_name=\"Ann\" Note=\"x\" id=\"s{id}\">");
    assert!(wrapped.starts_with(&want), "{wrapped}\n{want}");
    assert_eq!(count(&saved, "drawio_write_data_as_text"), 1, "{:?}", saved.written.notes);
    assert_eq!(count(&saved, "drawio_write_link_dropped"), 1);

    let back = reopen(&xml);
    let (page, made) = first_shape(&back);
    let property = |row: &str, name: &str| read(&back, page, made, &in_row("Property", RowKey::name(row), name));
    assert_eq!(property("Cost", "Value").as_deref(), Some("12.00"));
    assert_eq!(property("Owner_name", "Label").as_deref(), Some("Owner_name"));
    assert_eq!(property("Owner_name", "Value").as_deref(), Some("Ann"));
    assert_eq!(property("Note", "Value").as_deref(), Some("x"));
    assert_eq!(read(&back, page, made, &CellAddr::direct("Comment")).as_deref(), Some("Tip"));
    assert_eq!(read(&back, page, made, &in_row("Hyperlink", RowKey::name("Row_1"), "SubAddress")).as_deref(), Some("Detail"));
}

#[test]
fn the_data_that_is_counted_is_the_data_that_is_not_plain_text() {
    for field in [
        json!({"label": "a", "name": "a", "type": "number", "value": 1}),
        json!({"label": "a", "name": "a", "type": "boolean", "value": true}),
        json!({"label": "a", "name": "a", "format": "@+", "value": "x"}),
        json!({"label": "a", "name": "a", "prompt": "which", "value": "x"}),
        json!({"label": "a", "name": "a", "sort_key": "1", "value": "x"}),
        json!({"label": "a", "name": "a", "invisible": true, "value": "x"}),
        json!({"label": "a", "name": "a", "ask": true, "value": "x"}),
        json!({"label": "a", "name": "a", "type": "date", "calendar": 1, "value": "2026-03-04"}),
    ] {
        let (mut s, id) = with_text("A");
        run(&mut s, "shapedata.define", json!({"id": id, "fields": [field.clone(), {"label": "b", "name": "b", "value": "y"}]}));
        let (_, saved) = save(s.document().unwrap());
        assert_eq!(count(&saved, "drawio_write_data_as_text"), 1, "{field}: {:?}", saved.written.notes);
    }
    let (mut s, id) = with_text("A");
    run(&mut s, "shapedata.define", json!({"id": id, "fields": [{"label": "b", "name": "b", "value": "y"}]}));
    let (_, saved) = save(s.document().unwrap());
    assert_eq!(classes(&saved), []);
}

/// The value is the text the shape data window shows: a date and a currency formatted.
#[test]
fn a_value_is_the_text_the_window_shows() {
    let (mut s, id) = with_text("A");
    run(
        &mut s,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "When", "name": "when", "type": "date", "value": "2026-03-04"},
            {"label": "Pay", "name": "pay", "type": "currency", "value": 1234.5},
            {"label": "Done", "name": "done", "type": "boolean", "value": true},
        ]}),
    );
    let (xml, _) = save(s.document().unwrap());
    let wrapped = element(&xml, id);
    for want in [" When=\"3/4/2026\"", " Pay=\"$1,234.50\"", " Done=\"TRUE\""] {
        assert!(wrapped.contains(want), "{want}: {wrapped}");
    }
}

/// Past what the shape data window reads at once, every property is still written, as its stored text.
#[test]
fn more_data_than_the_window_lists_is_all_written() {
    const N: u32 = 600;
    let mut shape = ShapeBuilder::new(1).cell("PinX", "2").cell("PinY", "2").cell("Width", "1").cell("Height", "1");
    for i in 0..N {
        let row = RowKey::name(&format!("p{i}"));
        shape = shape.row_cell("Property", None, row, "Value", &format!("v{i}"));
    }
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let (xml, saved) = save(&doc);
    let wrapped = element(&xml, 1);
    for i in [0, 300, N - 1] {
        assert!(wrapped.contains(&format!(" p{i}=\"v{i}\"")), "p{i}");
    }
    assert_eq!(wrapped.matches("=\"v").count(), N as usize);
    assert_eq!(count(&saved, "drawio_write_data_as_text"), 0, "{:?}", saved.written.notes);
}

/// The shape data window reads at most 32,768 characters of a value; the file keeps the whole of it.
#[test]
fn a_value_longer_than_the_window_reads_is_written_whole() {
    let long = "x".repeat(40_000);
    let shape = ShapeBuilder::new(1).cell("PinX", "2").cell("PinY", "2").cell("Width", "1").cell("Height", "1").row_cell(
        "Property",
        None,
        RowKey::name("big"),
        "Value",
        &long,
    );
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let (xml, _) = save(&doc);
    assert!(element(&xml, 1).contains(&format!(" big=\"{long}\"")), "{} bytes", element(&xml, 1).len());
}

#[test]
fn links_that_can_be_written_and_those_that_cannot() {
    let links = |spec: Json| {
        let (mut s, id) = with_text("A");
        run(&mut s, "page.add", json!({"name": "Detail"}));
        let target = drop_on(&mut s, "ellipse", 5.0, 5.0);
        let mut spec = spec;
        if spec["sub_address"] == "Detail/Sheet.N" {
            spec["sub_address"] = json!(format!("Page-1/Sheet.{target}"));
        }
        run(&mut s, "hyperlink.set", json!({"id": id, "page": 1, "links": [spec]}));
        let (xml, saved) = save(s.document().unwrap());
        (element(&xml, id).to_owned(), count(&saved, "drawio_write_link_dropped"))
    };
    for address in ["http://a.example/x?y=1", "HTTPS://a.example/", "mailto:ann@example.com"] {
        let (wrapped, dropped) = links(json!({"address": address}));
        assert_eq!(attr(&wrapped, "link").as_deref(), Some(address), "{wrapped}");
        assert!(!wrapped.contains("linkTarget"), "{wrapped}");
        assert_eq!(dropped, 0, "{address}");
    }
    let (wrapped, _) = links(json!({"address": "https://a.example/", "new_window": true}));
    assert!(wrapped.contains(" linkTarget=\"_blank\""), "{wrapped}");
    let (wrapped, dropped) = links(json!({"sub_address": "Detail/Sheet.N"}));
    assert_eq!(attr(&wrapped, "link").as_deref(), Some("data:page/id,p1"), "{wrapped}");
    assert_eq!(dropped, 0);
    for spec in [
        json!({"address": "file:///etc/passwd"}),
        json!({"address": "ftp://a.example/"}),
        json!({"address": "javascript:alert(1)"}),
        json!({"address": "C:\\x\\y.txt"}),
        json!({"sub_address": "Nowhere"}),
    ] {
        let (wrapped, dropped) = links(spec.clone());
        assert_eq!(attr(&wrapped, "link"), None, "{spec}: {wrapped}");
        assert_eq!(dropped, 1, "{spec}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the page's data and the drawing's

#[test]
fn the_pages_data_and_the_drawings_own_properties() {
    let (mut s, _) = with_text("A");
    s.edit("test: a page's data and the drawing's own properties", |doc| {
        let number = |text: &str| Cell::constant(Value::from_text(text));
        let writes = [
            ("Owner", "Value", text_cell("Ann")),
            ("Owner", "Label", text_cell("Page owner")),
            ("Due", "Value", text_cell("soon")),
            ("Cost", "Type", number("2")),
            ("Cost", "Format", text_cell("0.00")),
            ("Cost", "Value", number("5")),
        ]
        .map(|(row, name, cell)| {
            let addr = in_row("Property", RowKey::name(row), name);
            (SheetRef::Page(1), CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce })
        })
        .to_vec();
        doc.write_batch(writes).unwrap();
        let props = std::sync::Arc::make_mut(&mut doc.props);
        for (name, value) in [("team", "A \"B\""), ("count", "3")] {
            props.custom.push(CustomProp {
                format: Format::Vsdx,
                name: name.into(),
                value_type: "string".into(),
                value: value.into(),
                raw: RawAttrs::new(),
            });
        }
        Ok(())
    })
    .unwrap();
    let (xml, saved) = save(s.document().unwrap());
    // A page's values are the text the shape data window shows, a number through its format too, and what is not plain text is counted once for the page.
    assert!(xml.contains("<UserObject label=\"\" Page_owner=\"Ann\" Due=\"soon\" Cost=\"5.00\" id=\"0\">"), "{xml}");
    assert_eq!(count(&saved, "drawio_write_data_as_text"), 1, "{:?}", saved.written.notes);
    assert!(xml.contains("vars=\"{&quot;team&quot;:&quot;A \\&quot;B\\&quot;&quot;,&quot;count&quot;:&quot;3&quot;}\""), "{xml}");

    let back = reopen(&xml);
    let page = back.first_foreground_page().unwrap();
    let res = Resolver::new(&back);
    let rows = res.effective_rows(&SheetRef::Page(page.id), &SectionKey::new("Property", None)).unwrap();
    assert_eq!(rows.len(), 3);
    let custom: Vec<(String, String)> = back.props.custom.iter().map(|c| (c.name.to_string(), c.value.to_string())).collect();
    assert_eq!(custom, [("team".to_owned(), "A \"B\"".to_owned()), ("count".to_owned(), "3".to_owned())]);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ Copy as draw.io Diagram

/// A copy carries what the file does (M-OUT-TEXT, M-OUT-DATA), but for page links: it names no page.
#[test]
fn a_copy_carries_the_runs_the_data_the_tooltip_and_the_placeholders() {
    let (mut s, id) = v32_drawing();
    format(&mut s, id, json!({"start": 0, "end": 4, "bold": true}));
    tooltip(&mut s, id, "Tip");
    run(&mut s, "hyperlink.set", json!({"id": id, "page": 1, "links": [{"address": "https://example.com/"}]}));
    let (file, _) = save(s.document().unwrap());
    let xml = copy_diagram(s.document().unwrap(), 1, &[id]).unwrap().xml;
    // The copy's ids count from 2; everything else of the wrapper is the file's.
    let copied = cell(&xml, "2");
    let want = element(&file, id).replace(&format!(" id=\"s{id}\""), " id=\"2\"");
    assert_eq!(attr(copied, "label"), attr(&want, "label"), "{copied}");
    assert!(attr(copied, "label").unwrap().contains("<b>Cost</b>"), "{copied}");
    for name in ["tooltip", "link", "placeholders", "Cost"] {
        assert_eq!(attr(copied, name), attr(&want, name), "{name}: {copied}");
    }
    // The codec makes the same fields and data of it.
    let back = reopen_model(&xml);
    let (page, made) = first_shape(&back);
    assert_eq!(characters(&shown(&back, page, made)), "Cost: 12 on Page-1 at 50%", "{xml}");
    assert_eq!(read(&back, page, made, &in_row("Property", RowKey::name("Cost"), "Value")).as_deref(), Some("12"));
    assert_eq!(read(&back, page, made, &CellAddr::direct("Comment")).as_deref(), Some("Tip"));
}

#[test]
fn a_copy_writes_no_page_link() {
    let (s, id, _) = v36_drawing();
    let xml = copy_diagram(s.document().unwrap(), 1, &[id]).unwrap().xml;
    assert!(!xml.contains("data:page"), "{xml}");
    assert!(xml.contains("Owner_name=\"Ann\"") && xml.contains("tooltip=\"Tip\""), "{xml}");
}

/// The drawing the reader makes of a bare model.
fn reopen_model(xml: &str) -> Document {
    let mut read = diacraft_mxfile::read(xml.as_bytes(), &diacraft_mxfile::Limits::default()).expect("the copy opens");
    diacraft_engine::drawiofile::finish(&mut read.doc, &read.report);
    read.doc
}

#[test]
fn the_file_of_v38s_text_and_data_reads_back_with_no_note() {
    let (mut s, id) = with_text("Ab");
    format(&mut s, id, json!({"start": 0, "end": 1, "bold": true}));
    run(&mut s, "shapedata.define", json!({"id": id, "fields": [{"label": "Cost", "name": "Cost", "value": "12"}]}));
    run(&mut s, "hyperlink.set", json!({"id": id, "links": [{"address": "https://example.com/"}]}));
    tooltip(&mut s, id, "Tip");
    let (xml, saved) = save(s.document().unwrap());
    assert_eq!(classes(&saved), []);
    assert!(label_of(&xml, id).unwrap().contains("<b>A</b>b"), "{}", element(&xml, id));
    for class in ["drawio_not_read_yet", "drawio_style_keys_ignored", "drawio_unknown_attribute"] {
        assert!(!reader_classes(&xml).iter().any(|c| c == class), "{class}: {:?}", reader_classes(&xml));
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ cost

/// A page of many shapes, each with text, a property and a link, saves each shape's property: one `Cost` for each of them.
#[test]
fn many_shapes_with_text_and_data_save_with_each_property() {
    const N: u32 = 5_000;
    let mut page = PageBuilder::new();
    for i in 0..N {
        let (x, y) = (1.0 + f64::from(i % 100) * 0.05, 1.0 + f64::from(i / 100) * 0.05);
        let shape = ShapeBuilder::new(i + 1)
            .cell("PinX", &x.to_string())
            .cell("PinY", &y.to_string())
            .cell("Width", "0.04")
            .cell("Height", "0.04")
            .text("words")
            .row_cell("Property", None, RowKey::name("Cost"), "Value", "1")
            .row_cell("Hyperlink", None, RowKey::name("Row_1"), "Address", "https://example.com/");
        page = page.shape(shape);
    }
    let doc = DocBuilder::new().page(1, page).build();
    let (xml, _) = save(&doc);
    assert_eq!(xml.matches(" Cost=\"1\"").count(), N as usize);
}
