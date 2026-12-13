//! What linking data needs of the reader, as far as the reader's first interface says it. Values are invented.

use diacraft_data::{Cell, Format, Source};
use diacraft_opc::PackageWriter;

const RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SHEET: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";

/// A workbook with the sheets `Data` and `Notes`, written part by part.
#[derive(Default)]
pub(crate) struct Book<'a> {
    /// The rows of `Data`.
    pub rows: &'a str,
    /// The inside of the styles part, for a workbook that has one.
    pub styles: Option<&'a str>,
    pub from_1904: bool,
    /// The `definedName` elements.
    pub names: &'a str,
}

impl Book<'_> {
    #[allow(clippy::unwrap_used, reason = "a fixture that fails to build must fail its test")]
    pub fn bytes(&self) -> Vec<u8> {
        let mut zip = PackageWriter::new(br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>"#).unwrap();
        let root = format!(r#"<Relationships xmlns="{RELS}"><Relationship Id="w" Type="{DOC}/officeDocument" Target="book.xml"/></Relationships>"#);
        let properties = if self.from_1904 { r#"<workbookPr date1904="1"/>"# } else { "<workbookPr/>" };
        let book = format!(
            r#"<workbook xmlns="{SHEET}" xmlns:r="{DOC}">{properties}<sheets><sheet name="Data" sheetId="1" r:id="a"/><sheet name="Notes" sheetId="2" r:id="b"/></sheets><definedNames>{}</definedNames></workbook>"#,
            self.names
        );
        let style_rel = self.styles.map(|_| format!(r#"<Relationship Id="s" Type="{DOC}/styles" Target="styles.xml"/>"#)).unwrap_or_default();
        let rels = format!(
            r#"<Relationships xmlns="{RELS}"><Relationship Id="a" Type="{DOC}/worksheet" Target="data.xml"/><Relationship Id="b" Type="{DOC}/worksheet" Target="notes.xml"/>{style_rel}</Relationships>"#
        );
        let data = format!(r#"<worksheet xmlns="{SHEET}"><sheetData>{}</sheetData></worksheet>"#, self.rows);
        let notes = format!(r#"<worksheet xmlns="{SHEET}"><sheetData><row><c t="str"><v>Note</v></c></row></sheetData></worksheet>"#);
        let styles = self.styles.map(|inside| format!(r#"<styleSheet xmlns="{SHEET}">{inside}</styleSheet>"#));
        let mut parts = vec![("/_rels/.rels", root), ("/book.xml", book), ("/_rels/book.xml.rels", rels), ("/data.xml", data), ("/notes.xml", notes)];
        parts.extend(styles.map(|s| ("/styles.xml", s)));
        for (part, xml) in parts {
            zip.add_with(part, xml.as_bytes(), Some(false)).unwrap();
        }
        zip.finish().unwrap()
    }
}

/// Style 1 is the built-in short date, style 2 a written ISO date, style 3 a number of two decimals.
pub(crate) const STYLES: &str = r#"<numFmts count="2"><numFmt numFmtId="164" formatCode="yyyy-mm-dd"/><numFmt numFmtId="165" formatCode="0.00"/></numFmts><cellXfs count="4"><xf numFmtId="0"/><xf numFmtId="14"/><xf numFmtId="164"/><xf numFmtId="165"/></cellXfs>"#;

#[test]
fn a_file_that_is_not_utf8_is_read_as_windows_1252() {
    // `E9` alone is not UTF-8; `C3 A9` is the same letter in UTF-8.
    for bytes in [b"Name\nJos\xe9\n".as_slice(), "Name\nJos\u{e9}\n".as_bytes()] {
        let table = Source::open(Format::Csv, bytes).unwrap().table(0, true).unwrap();
        assert_eq!(table.headers, ["Name"]);
        assert_eq!(table.rows, [vec![Cell::Text("Jos\u{e9}".into())]]);
    }
}

#[test]
fn blank_lines_are_skipped_wherever_they_are() {
    let table = Source::open(Format::Csv, b"ID,Name\r\n1,Ann\r\n\r\n2,Bo\r\n\r\n").unwrap().table(0, true).unwrap();
    assert_eq!(table.rows, [vec![Cell::Text("1".into()), Cell::Text("Ann".into())], vec![Cell::Text("2".into()), Cell::Text("Bo".into())]]);
}

#[test]
fn a_serial_number_a_cell_style_shows_as_a_date_is_read_as_that_date() {
    let rows = r#"<row><c s="1"><v>46085</v></c><c s="2"><v>46085</v></c><c s="3"><v>46085</v></c><c><v>46085</v></c></row>"#;
    for (from_1904, date) in [(false, "2026-03-04T00:00:00"), (true, "2030-03-05T00:00:00")] {
        let bytes = Book { rows, styles: Some(STYLES), from_1904, ..Book::default() }.bytes();
        let table = Source::open(Format::Xlsx, &bytes).unwrap().table(0, false);
        // One row and no headings: the table has data.
        assert_eq!(
            table.unwrap().rows,
            [vec![Cell::Date(date.into()), Cell::Date(date.into()), Cell::Number(46085.), Cell::Number(46085.)]],
            "1904: {from_1904}"
        );
    }
}

#[test]
fn a_formula_with_no_saved_result_is_read_as_a_blank_cell() {
    let rows = r#"<row r="1"><c r="A1" t="str"><v>Qty</v></c><c r="B1" t="str"><v>Twice</v></c></row><row r="2"><c r="A2"><v>4</v></c><c r="B2"><f>A2*2</f></c></row>"#;
    let table = Source::open(Format::Xlsx, &Book { rows, ..Book::default() }.bytes()).unwrap().table(0, true).unwrap();
    assert_eq!(table.rows, [vec![Cell::Number(4.), Cell::Blank]]);
}
