//! A `Value` cell with no `V` whose element holds text has the text as its value,
//! the text stays beside the cell so that a writer gives it back, and no `V` is added to a cell that had none.

use diacraft_container::xml::write_element;
use diacraft_doc::{Cell, Sheet, Value};
use diacraft_sheetxml::PatchError;
use diacraft_sheetxml::build::{cell_attrs, cell_el, element_attrs, sheet_only_el};
use diacraft_sheetxml::patch::patch_sheet_children;

use super::{BIG, Main, parse, read_with};

fn read_sheet(xml: &str) -> Sheet {
    read_with::<Main>(xml, BIG).unwrap().sheet
}

fn value_of(sheet: &Sheet, name: &str) -> Option<String> {
    sheet.cell(name).unwrap().value.as_ref().map(|v| v.text().to_owned())
}

fn text_of(el: &diacraft_container::xml::El) -> String {
    let mut out = Vec::new();
    write_element(&mut out, el).unwrap();
    String::from_utf8(out).unwrap()
}

/// The sheet of one `Value` cell as the file writes it: `F` `Inh`, no `V`, and the element's text.
fn one(text: &str) -> String {
    format!(r#"<PageSheet><Cell N="Value" F="Inh">{text}</Cell></PageSheet>"#)
}

#[test]
fn a_value_cell_with_no_v_takes_the_text_of_its_element_as_its_value_with_its_line_ends_as_xml_reads_them() {
    // The bytes `Seats left`, a carriage return, a line feed, `?` read as one line feed (XML 1.0 section 2.11); so do a lone line feed and a lone carriage return.
    for (bytes, name) in [("Seats left\r\n?", "CR LF"), ("Seats left\n?", "LF"), ("Seats left\r?", "CR")] {
        let sheet = read_sheet(&one(bytes));
        let cell = sheet.cell("Value").unwrap();
        assert_eq!(value_of(&sheet, "Value").as_deref(), Some("Seats left\n?"), "{name}");
        // The formula is read as usual, and the text stays beside the cell, as the parser read it.
        assert_eq!(cell.formula.text(), Some("Inh"), "{name}");
        assert_eq!(cell.text(), Some("Seats left\n?"), "{name}");
        assert!(cell.value_is_text("Value"), "{name}");
    }
}

#[test]
fn a_text_with_no_line_end_is_the_value_too_and_a_cdata_text_is_text() {
    let sheet = read_sheet(&one("Seats left"));
    assert_eq!(value_of(&sheet, "Value").as_deref(), Some("Seats left"));
    let sheet = read_sheet(&one("<![CDATA[Seats <left>]]>"));
    assert_eq!(value_of(&sheet, "Value").as_deref(), Some("Seats <left>"));
}

#[test]
fn the_value_and_the_text_are_one_string_so_the_cell_holds_it_once() {
    let sheet = read_sheet(&one("Seats left"));
    let cell = sheet.cell("Value").unwrap();
    let held = cell.value.as_ref().unwrap().shared_text();
    let extra = cell.extra.as_ref().unwrap().text.as_ref().unwrap();
    assert!(std::sync::Arc::ptr_eq(held, extra));
}

#[test]
fn a_v_attribute_wins_and_the_text_beside_it_stays_unread() {
    // Six cells of the corpus hold both, and which wins is unknown: the attribute is the value the reader read before this rule.
    let sheet = read_sheet(r#"<PageSheet><Cell N="Value" V="Held" F="Inh">Other</Cell><Cell N="Empty" V="">Other</Cell></PageSheet>"#);
    assert_eq!(value_of(&sheet, "Value").as_deref(), Some("Held"));
    assert_eq!(sheet.cell("Value").unwrap().text(), Some("Other"));
    assert!(!sheet.cell("Value").unwrap().value_is_text("Value"));
    assert_eq!(value_of(&sheet, "Empty").as_deref(), Some(""));
}

#[test]
fn only_a_cell_called_value_takes_its_text_as_its_value() {
    let sheet = read_sheet(
        r#"<PageSheet><Cell N="Copyright" F="Inh">Some text</Cell><Cell N="ShapeKeywords">a;b</Cell><Cell N="value">low</Cell></PageSheet>"#,
    );
    for name in ["Copyright", "ShapeKeywords", "value"] {
        assert_eq!(sheet.cell(name).unwrap().value, None, "{name}");
        assert!(sheet.cell(name).unwrap().text().is_some(), "{name}: the text is kept");
    }
}

#[test]
fn a_value_cell_with_no_text_or_with_other_content_reads_no_value() {
    // An empty text node (an empty CDATA section) is no text; an element or an instruction beside the text keeps all of the content as unknown nodes, and none is read as a value.
    let sheet = read_sheet(r#"<PageSheet><Cell N="Value" F="Inh"><![CDATA[]]></Cell></PageSheet>"#);
    assert_eq!(sheet.cell("Value").unwrap().value, None);
    let sheet = read_sheet(r#"<PageSheet><Cell N="Value" F="Inh">words<RefBy ID="4"/></Cell></PageSheet>"#);
    assert_eq!(sheet.cell("Value").unwrap().value, None);
    let sheet = read_sheet(r#"<PageSheet><Cell N="Value" F="Inh"/></PageSheet>"#);
    assert_eq!(sheet.cell("Value").unwrap().value, None);
    // An empty `V` beside an empty text stays a `V`: the written cell reads back as the cell it was.
    let sheet = read_sheet(r#"<PageSheet><Cell N="Value" V=""><![CDATA[]]></Cell></PageSheet>"#);
    let written = text_of(&sheet_only_el("PageSheet", &sheet));
    assert!(written.contains(r#"V="""#), "{written}");
    assert_eq!(value_of(&read_sheet(&written), "Value").as_deref(), Some(""));
}

#[test]
fn the_cell_is_written_as_it_was_read_with_its_text_and_no_v_and_reads_back_the_same() {
    let sheet = read_sheet(&one("Seats left\r\n?"));
    let cell = sheet.cell("Value").unwrap();
    // No `V` is added to a cell that had none, as an element or as the attributes of the cell.
    assert!(element_attrs("Value", cell).iter().all(|(name, _)| name != "V"));
    let written = text_of(&sheet_only_el("PageSheet", &sheet));
    assert_eq!(written, "<PageSheet><Cell N=\"Value\" F=\"Inh\">Seats left\n?</Cell></PageSheet>");
    assert_eq!(read_sheet(&written), sheet);
    // A cell of another name keeps a `V` equal to its text: only the cell the reader gives a value from its text is written without.
    let mut other = cell.clone();
    other.formula = diacraft_doc::FormulaSlot::Absent;
    assert!(element_attrs("Other", &other).iter().any(|(name, value)| name == "V" && value == "Seats left\n?"));
    assert!(cell_attrs(&other).iter().any(|(name, _)| name == "V"));
    let el = cell_el("Other", &other);
    assert_eq!(el.attr("V"), Some("Seats left\n?"));
}

#[test]
fn an_unedited_visit_changes_nothing_and_an_edit_of_another_attribute_leaves_the_text_and_adds_no_v() {
    let xml = "<PageSheet>\n  <Cell N=\"Value\" F=\"Inh\" U=\"STR\">Seats left\r\n?</Cell>\n  <Cell N=\"Other\" V=\"1\"/>\n</PageSheet>";
    let base = read_sheet(xml);
    // Nothing differs: the tree is the tree.
    let mut el = parse(xml);
    let sc = diacraft_sheetxml::Scope::<Main>::empty().enter(&el);
    patch_sheet_children::<Main, PatchError>(&mut el, &sc, &base, &base.clone()).unwrap();
    assert_eq!(text_of(&el), text_of(&parse(xml)));
    // An edit of another cell, and of this cell's unit: the text and the missing `V` stay.
    let mut now = base.clone();
    now.cells.get_mut("Other").unwrap().value = Some(Value::from_text("2"));
    now.cells.get_mut("Value").unwrap().unit = Some("MM".into());
    let mut el = parse(xml);
    let sc = diacraft_sheetxml::Scope::<Main>::empty().enter(&el);
    patch_sheet_children::<Main, PatchError>(&mut el, &sc, &base, &now).unwrap();
    let out = text_of(&el);
    assert!(out.contains("<Cell N=\"Value\" F=\"Inh\" U=\"MM\">Seats left\n?</Cell>"), "{out}");
    assert!(out.contains(r#"<Cell N="Other" V="2"/>"#), "{out}");
}

#[test]
fn a_cell_given_another_value_and_no_text_is_written_as_v_alone() {
    let xml = one("Seats left");
    let base = read_sheet(&xml);
    let mut now = base.clone();
    let cell = now.cells.get_mut("Value").unwrap();
    cell.value = Some(Value::from_text("Gone"));
    cell.drop_text();
    assert_eq!(cell.extra, None, "a reader never makes an empty extra");
    let mut el = parse(&xml);
    let sc = diacraft_sheetxml::Scope::<Main>::empty().enter(&el);
    patch_sheet_children::<Main, PatchError>(&mut el, &sc, &base, &now).unwrap();
    assert_eq!(text_of(&el), r#"<PageSheet><Cell N="Value" F="Inh" V="Gone"/></PageSheet>"#);
    assert_eq!(value_of(&read_sheet(&text_of(&el)), "Value").as_deref(), Some("Gone"));
}

#[test]
fn a_cell_given_another_value_beside_its_text_has_both_and_the_attribute_is_the_value() {
    // A writer that leaves the text where it was (a caller that does not drop it) still writes a file that reads as the new value, since `V` wins.
    let xml = one("Seats left");
    let base = read_sheet(&xml);
    let mut now = base.clone();
    now.cells.get_mut("Value").unwrap().value = Some(Value::from_text("Gone"));
    let mut el = parse(&xml);
    let sc = diacraft_sheetxml::Scope::<Main>::empty().enter(&el);
    patch_sheet_children::<Main, PatchError>(&mut el, &sc, &base, &now).unwrap();
    let out = text_of(&el);
    assert_eq!(out, r#"<PageSheet><Cell N="Value" F="Inh" V="Gone">Seats left</Cell></PageSheet>"#);
    assert_eq!(value_of(&read_sheet(&out), "Value").as_deref(), Some("Gone"));
}

#[test]
fn a_new_cell_that_holds_its_value_as_text_is_made_with_no_v() {
    let mut cell = Cell::inherited(Some(Value::from_text("Words")));
    cell.extra = Some(std::sync::Arc::new(diacraft_doc::CellExtra { text: Some("Words".into()), ..Default::default() }));
    assert!(cell.value_is_text("Value"));
    assert_eq!(text_of(&cell_el("Value", &cell)), "<Cell N=\"Value\" F=\"Inh\">Words</Cell>");
    // The same cell under another name, or with a value that is not its text, writes the `V`.
    assert_eq!(text_of(&cell_el("Prompt", &cell)), "<Cell N=\"Prompt\" V=\"Words\" F=\"Inh\">Words</Cell>");
    cell.value = Some(Value::from_text("Other"));
    assert_eq!(text_of(&cell_el("Value", &cell)), "<Cell N=\"Value\" V=\"Other\" F=\"Inh\">Words</Cell>");
}
