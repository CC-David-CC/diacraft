use diacraft_data::{Cell, Format, Source, SourceKind};
use diacraft_opc::PackageWriter;

// Generated locally from independent XML parts. Relative paths and names differ from common defaults.
const RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SHEET: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const CELLS: &str = r#"<row r="2"><c r="B2" t="s"><v>0</v></c><c r="C2" t="inlineStr"><is><t>Amount</t></is></c></row>
<row r="3"><c r="B3" t="inlineStr"><is><r><t>No</t></r><rPh><t>skip</t></rPh><r><t>rth</t></r></is></c><c r="C3"><v>2</v></c></row>
<row r="4"><c r="B4" t="str"><v>North</v></c><c r="C4"><f>2+1</f><v>3</v></c></row>
<row r="5"><c r="B5" t="str"><v>South</v></c><c r="C5"><v>7</v></c></row>"#;

fn workbook(rows: &str, names: &str) -> Vec<u8> {
    workbook_with(rows, names, "", "", "<sst><si><t>Category</t></si></sst>")
}

#[allow(clippy::unwrap_used, reason = "a fixture that fails to build must fail its test")]
fn workbook_with(rows: &str, names: &str, more_sheets: &str, more_rels: &str, strings: &str) -> Vec<u8> {
    let mut zip = PackageWriter::new(br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>"#).unwrap();
    let root = format!(r#"<Relationships xmlns="{RELS}"><Relationship Id="rW" Type="{DOC}/officeDocument" Target="book/main.xml"/></Relationships>"#);
    let wb = format!(
        r#"<workbook xmlns="{SHEET}" xmlns:r="{DOC}"><sheets><sheet name="Year's data" sheetId="1" r:id="s9"/><sheet name="Notes" sheetId="2" r:id="s8"/>{more_sheets}</sheets><definedNames>{names}</definedNames></workbook>"#
    );
    let rels = format!(
        r#"<Relationships xmlns="{RELS}"><Relationship Id="s9" Type="{DOC}/worksheet" Target="grids/first.xml"/><Relationship Id="s8" Type="{DOC}/worksheet" Target="grids/second.xml"/><Relationship Id="st" Type="{DOC}/sharedStrings" Target="strings.xml"/>{more_rels}</Relationships>"#
    );
    let data = format!(r#"<worksheet xmlns="{SHEET}"><sheetData>{rows}</sheetData></worksheet>"#);
    for (part, xml) in [
        ("_rels/.rels", root.as_str()),
        ("book/main.xml", &wb),
        ("book/_rels/main.xml.rels", &rels),
        ("book/grids/first.xml", &data),
        ("book/grids/second.xml", "<worksheet><sheetData/></worksheet>"),
        ("book/strings.xml", strings),
    ] {
        zip.add_with(&format!("/{part}"), xml.as_bytes(), Some(false)).unwrap();
    }
    zip.finish().unwrap()
}

#[test]
fn choose_named_rectangle_or_whole_sheet() {
    let bytes = workbook(
        CELLS,
        r#"<definedName name="Data">'Year''s data'!$B$2:$C$5</definedName><definedName name="Two">'Year''s data'!$B$2:$C$3</definedName>"#,
    );
    let source = Source::open(Format::Xlsx, &bytes).unwrap();
    let index = |name, kind| source.choices().iter().position(|c| c.name == name && c.kind == kind).unwrap();
    assert_eq!(source.choices().len(), 4);
    let table = source.table(index("Data", SourceKind::NamedRange), true).unwrap();
    assert_eq!(table.headers, ["Category", "Amount"]);
    assert_eq!(
        table.rows,
        vec![
            vec![Cell::Text("North".into()), Cell::Number(2.)],
            vec![Cell::Text("North".into()), Cell::Number(3.)],
            vec![Cell::Text("South".into()), Cell::Number(7.)],
        ]
    );
    assert_eq!(source.table(index("Year's data", SourceKind::Worksheet), true).unwrap(), table);
    let short = source.table(index("Two", SourceKind::NamedRange), false).unwrap();
    assert_eq!(short.headers, ["Column 1", "Column 2"]);
    assert_eq!(short.rows.len(), 2);
    assert!(source.table(index("Notes", SourceKind::Worksheet), true).is_err());
}

#[test]
fn workbook_cell_types_and_sparse_holes_survive_selection() {
    let bytes = workbook(r#"<row><c t="b"><v>0</v></c><c r="C1" t="e"><v>#N/A</v></c><c t="d"><v>2026-01-14</v></c></row>"#, "");
    let table = Source::open(Format::Xlsx, &bytes).unwrap().table(0, false).unwrap();
    assert_eq!(table.rows[0], [Cell::Boolean(false), Cell::Blank, Cell::Error("#N/A".into()), Cell::Date("2026-01-14".into())]);
}

#[test]
fn whole_sheet_bounds_ignore_formatted_blanks_but_named_range_keeps_its_rectangle() {
    let rows = r#"<row r="1"><c r="A1" s="1"/></row>
        <row r="2"><c r="B2" t="str"><v>Category</v></c><c r="C2" t="str"><v>Amount</v></c></row>
        <row r="3"><c r="B3" t="str"><v>North</v></c><c r="C3"><v>2</v></c></row>
        <row r="4"><c r="D4" s="1"/></row>"#;
    let names = r#"<definedName name="Data">'Year''s data'!$A$1:$D$4</definedName>"#;
    let bytes = workbook(rows, names);
    let source = Source::open(Format::Xlsx, &bytes).unwrap();
    let sheet = source.table(0, true).unwrap();
    assert_eq!(sheet.headers, ["Category", "Amount"]);
    assert_eq!(sheet.rows, [vec![Cell::Text("North".into()), Cell::Number(2.0)]]);

    let named = source.table(2, false).unwrap();
    assert_eq!(named.rows.len(), 4);
    assert_eq!(named.rows[0], vec![Cell::Blank; 4]);
    assert_eq!(named.rows[3], vec![Cell::Blank; 4]);
    assert_eq!(named.rows[2][2], Cell::Number(2.0));
}

#[test]
fn a_formatted_blank_in_the_last_cell_of_the_sheet_widens_nothing_and_formatted_blanks_alone_are_no_data() {
    let data = r#"<row r="1"><c r="A1" t="str"><v>Part</v></c></row><row r="2"><c r="A2" t="str"><v>Bolt</v></c></row>"#;
    let far = r#"<row r="1048576"><c r="XFD1048576" s="1"/></row>"#;
    let table = Source::open(Format::Xlsx, &workbook(&format!("{data}{far}"), "")).unwrap().table(0, true).unwrap();
    assert_eq!((table.headers, table.rows), (vec!["Part".to_owned()], vec![vec![Cell::Text("Bolt".into())]]));

    let blanks = r#"<row r="2"><c r="B2" s="1"/><c r="C2" s="1"/></row>"#;
    let refused = Source::open(Format::Xlsx, &workbook(&format!("{blanks}{far}"), "")).unwrap().table(0, false);
    assert!(matches!(refused, Err(diacraft_data::Error::Empty)), "{refused:?}");
}

#[test]
fn a_formula_with_no_saved_result_keeps_its_place_in_the_whole_sheet_rectangle() {
    let rows = r#"<row r="1"><c r="A1" t="str"><v>Part</v></c><c r="B1" t="str"><v>Total</v></c></row>
        <row r="2"><c r="A2" t="str"><v>Bolt</v></c><c r="B2" t="str"><f>"x"</f><v></v></c></row>
        <row r="3"><c r="A3" s="1"/><c r="C3"><f>B2</f></c></row>
        <row r="9"><c r="F9" s="1"/></row>"#;
    let source = Source::open(Format::Xlsx, &workbook(rows, "")).unwrap();
    let table = source.table(0, false).unwrap();
    // The formula in C3 is the last cell of the data; the formatted blanks A3 and F9 are not data.
    assert_eq!(table.rows.len(), 3);
    assert_eq!(table.rows[2], [Cell::Blank, Cell::Blank, Cell::Blank]);
    assert_eq!(table.rows[1], [Cell::Text("Bolt".into()), Cell::Text("".into()), Cell::Blank]);
    assert_eq!(table.blank_formulas, 1, "the empty text result of B2 is a text, the formula in C3 has no result");
}

#[test]
fn rejects_invalid_values_coordinates_and_oversized_sparse_grid() {
    for rows in [
        r#"<row><c t="s"><v>4</v></c></row>"#,
        r#"<row><c><v>NaN</v></c></row>"#,
        r#"<row><c t="b"><v>9</v></c></row>"#,
        r#"<row><c r="A1"/><c r="A1"/></row>"#,
        r#"<row><c r="A7"/></row>"#,
        r#"<row><c r="A1"><v>1</v></c></row><row r="1048576"><c r="XFD1048576"><v>2</v></c></row>"#,
    ] {
        let source = Source::open(Format::Xlsx, &workbook(rows, "")).unwrap();
        assert!(source.table(0, false).is_err(), "{rows}");
    }
}

#[test]
fn external_and_calculated_names_never_become_sources() {
    let names = r#"<definedName name="Outside">'[other.xlsx]Notes'!A1</definedName>
        <definedName name="Computed">SUM(1,2)</definedName>
        <definedName name="Here" localSheetId="1">'Year''s data'!$B$2:$C$5</definedName>"#;
    let source = Source::open(Format::Xlsx, &workbook(CELLS, names)).unwrap();
    assert_eq!(source.choices().len(), 3);
    assert_eq!(source.choices()[2].scope.as_deref(), Some("Notes"));
    assert_eq!(source.choices()[2].sheet.as_deref(), Some("Year's data"));
    let external = workbook_with(
        "",
        "",
        r#"<sheet name="Elsewhere" r:id="e"/>"#,
        &format!(r#"<Relationship Id="e" Type="{DOC}/worksheet" Target="elsewhere.xml" TargetMode="External"/>"#),
        "<sst/>",
    );
    assert!(Source::open(Format::Xlsx, &external).is_err());
}

#[test]
fn workbook_rejects_excess_sheets_names_and_expanded_text() {
    use diacraft_data::{Error, MAX_CELL_BYTES, MAX_DEFINED_NAMES, MAX_SHEETS};
    let sheets: String = (0..MAX_SHEETS).map(|i| format!(r#"<sheet name="s{i}" r:id="s8"/>"#)).collect();
    assert!(matches!(Source::open(Format::Xlsx, &workbook_with("", "", &sheets, "", "<sst/>")), Err(Error::Limit("sheets"))));
    let many = r#"<definedName name="N">Notes!A1</definedName>"#.repeat(MAX_DEFINED_NAMES + 1);
    assert!(matches!(Source::open(Format::Xlsx, &workbook("", &many)), Err(Error::Limit("defined names"))));
    let strings = format!("<sst><si><t>{}</t></si></sst>", "x".repeat(MAX_CELL_BYTES));
    let rows = "<row><c t=\"s\"><v>0</v></c></row>".repeat(257);
    let source = Source::open(Format::Xlsx, &workbook_with(&rows, "", "", "", &strings)).unwrap();
    assert!(matches!(source.table(0, false), Err(Error::Limit("selected cell text bytes"))));
}

#[test]
fn a_range_of_a_sheet_whose_name_needs_quotes_is_written_with_them() {
    let source = Source::open(Format::Xlsx, &workbook(CELLS, "")).unwrap();
    for typed in ["B2:C3", "'Year''s data'!B2:C3", "Year's data!B2:C3"] {
        let (written, table) = source.range_table(typed).unwrap();
        assert_eq!(written, "'Year''s data'!B2:C3", "{typed}");
        assert_eq!(table.rows.len(), 2, "{typed}");
    }
}
