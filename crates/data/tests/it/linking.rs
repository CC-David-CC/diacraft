//! What linking data adds to the reader (part B): the delimiter and the encoding of a text file, its blank and uneven lines, headings a data set
//! can use, dates in a workbook, the type of each column, a cell's value in that type and the preview. Values are invented.

use diacraft_data::{Cell, ColumnType, Encoding, Error, Format, PREVIEW_ROWS, Source, SourceKind, Table, TextOptions};

use crate::linking_seed::{Book, STYLES};

use ColumnType::{Boolean, Date, Number, String as Words};

fn text(s: &str) -> Cell {
    Cell::Text(s.into())
}

fn date(s: &str) -> Cell {
    Cell::Date(s.into())
}

/// A text file read with nothing chosen, as a data set reads one.
#[allow(clippy::unwrap_used, reason = "an input written here that does not read must fail its test")]
fn open(bytes: &[u8]) -> Source {
    Source::open_text(bytes, TextOptions::default()).unwrap()
}

fn csv(bytes: &[u8]) -> Result<Table, Error> {
    Source::open(Format::Csv, bytes)?.table(0, true)
}

#[allow(clippy::unwrap_used, reason = "an input that is read, where a refusal is expected, must fail its test")]
fn refusal(bytes: &[u8]) -> String {
    csv(bytes).unwrap_err().to_string()
}

#[allow(clippy::unwrap_used, reason = "an input written here that does not read must fail its test")]
fn xlsx(book: &Book<'_>) -> Source {
    Source::open(Format::Xlsx, &book.bytes()).unwrap()
}

#[test]
fn the_delimiter_nobody_chose_is_told_from_the_first_line() {
    let semicolons = open(b"Name;Cost\nAnn;12,5\n");
    assert_eq!(semicolons.delimiter(), Some(';'));
    let table = semicolons.table(0, true).unwrap();
    assert_eq!(table.headers, ["Name", "Cost"]);
    assert_eq!(table.rows, [vec![text("Ann"), text("12,5")]]);
    assert_eq!(semicolons.column_types(&table), [Words, Words], "a comma is no decimal mark of a number");
    for (bytes, delimiter) in [
        (b"Name,Cost;Code\nAnn,1;2\n".as_slice(), ','),
        (b"Name\tCost\nAnn\t4\n", '\t'),
        // The first line that holds anything is the one that tells, and a comma in quotes tells nothing.
        (b"\n\r\n\"a,b\";c\n1;2\n", ';'),
        (b"a;b\tc\n", ';'),
        (b"alone\n", ','),
    ] {
        assert_eq!(open(bytes).delimiter(), Some(delimiter), "{bytes:?}");
    }
    let tsv = Source::open_text(b"a,b\tc\n", TextOptions { tab_separated: true, ..TextOptions::default() }).unwrap();
    assert_eq!(tsv.delimiter(), Some('\t'));
}

#[test]
fn any_one_character_can_be_the_delimiter() {
    let chosen = Source::open_text(b"a|b,c\n1|2\n", TextOptions { delimiter: Some('|'), ..TextOptions::default() }).unwrap();
    assert_eq!(chosen.table(0, true).unwrap().headers, ["a", "b,c"]);
    let other = Source::open(Format::Delimited('\u{a7}'), "a\u{a7}b\n\"x\u{a7}\"\u{a7}2\n".as_bytes()).unwrap();
    assert_eq!(other.table(0, true).unwrap().rows, [vec![text("x\u{a7}"), text("2")]]);
    for delimiter in ['"', '\r', '\n', '\0'] {
        assert!(matches!(Source::open(Format::Delimited(delimiter), b"a,b\n"), Err(Error::Invalid(_))), "{delimiter:?}");
    }
    assert_eq!(xlsx(&Book::default()).delimiter(), None);
    assert_eq!(xlsx(&Book::default()).encoding(), None);
}

#[test]
fn the_encoding_is_told_from_the_bytes_and_can_be_chosen() {
    let windows = b"Name\nJos\xe9\n";
    assert_eq!(open(windows).encoding(), Some(Encoding::Windows1252));
    assert_eq!(open("Name\nJos\u{e9}\n".as_bytes()).encoding(), Some(Encoding::Utf8));
    assert_eq!(open(b"\xef\xbb\xbfName\nx\n").table(0, true).unwrap().headers, ["Name"], "the mark is not part of the first heading");
    let chosen = |bytes: &[u8], encoding| Source::open_text(bytes, TextOptions { encoding: Some(encoding), ..TextOptions::default() });
    assert!(chosen(windows, Encoding::Utf8).is_err());
    // UTF-8 read as the Windows code page is two letters, as the person asked.
    let as_windows = chosen("a\n\u{e9}\n".as_bytes(), Encoding::Windows1252).unwrap();
    assert_eq!(as_windows.table(0, true).unwrap().rows[0][0], text("\u{c3}\u{a9}"));
    let little: Vec<u8> = "a\nb\n".encode_utf16().flat_map(u16::to_le_bytes).collect();
    assert_eq!(chosen(&little, Encoding::Utf16).unwrap().table(0, true).unwrap().rows[0][0], text("b"));
    // A file that says it is UTF-8 and is not is refused.
    assert!(Source::open_text(b"\xef\xbb\xbfa\n\xe9\n", TextOptions::default()).is_err());
    let high = csv(b"a\n\x80\x93\x9f\x81\xa0\xff\n").unwrap();
    assert_eq!(high.rows[0][0], text("\u{20ac}\u{201c}\u{178}\u{81}\u{a0}\u{ff}"));
    for encoding in Encoding::ALL {
        assert_eq!(Encoding::from_name(&encoding.name().to_uppercase()), Some(encoding));
    }
    assert_eq!(Encoding::from_name("latin-9"), None);
    assert_eq!(Encoding::Windows1252.label(), "Western (Windows-1252)");
}

#[test]
fn short_records_are_filled_and_long_ones_are_refused_with_their_line() {
    assert_eq!(csv(b"a,b\n1,2\n\n3,4\n").unwrap().rows.len(), 2);
    assert_eq!(csv(b"a,b\n1\n").unwrap().rows, [vec![text("1"), Cell::Blank]]);
    assert_eq!(refusal(b"a,b\n1,2,3\n"), "line 2 has 3 fields; the first line has 2");
    // A quoted line end is part of its field, and a refusal names the line its record starts on.
    assert_eq!(csv(b"a,b\n\"x\r\ny\",2\n").unwrap().rows, [vec![text("x\r\ny"), text("2")]]);
    assert_eq!(refusal(b"a,b\n\"x\r\ny\",2\n\n1,2,3\n"), "line 5 has 3 fields; the first line has 2");
    assert_eq!(refusal(b"a,b\n\"x\ry\",2\r1,2,3"), "line 4 has 3 fields; the first line has 2");
}

#[test]
fn quotes_are_doubled_and_a_stray_one_is_refused_with_its_line() {
    assert_eq!(csv(b"a,b\n\"x\"\"y\",2\n").unwrap().rows, [vec![text("x\"y"), text("2")]]);
    assert_eq!(refusal(b"a,b\nx\"y,2\n"), "line 2: quote inside an unquoted field");
    assert_eq!(refusal(b"a,b\n\"x\ny\"z,1\n"), "line 2: unexpected text after a closing quote");
    assert_eq!(refusal(b"a,b\n\n\"x\n"), "line 3: unterminated quoted field");
    assert_eq!(refusal(b"a,b\n1,\0\n"), "line 2: NUL in delimited text");
}

#[test]
fn headings_are_never_empty_and_never_twice() {
    assert_eq!(csv(b"Cost,,cost,Cost\n1,2,3,4\n").unwrap().headers, ["Cost", "F2", "cost1", "Cost2"]);
    let taken = csv(b" Name ,name (2),NAME,Column 5,\n1,2,3,4,5\n").unwrap();
    assert_eq!(taken.headers, ["Name", "name (2)", "NAME1", "Column 5", "F5"]);
    assert_eq!(taken.field("NAME1").unwrap(), 2);
    // Without headings the columns are numbered.
    assert_eq!(Source::open(Format::Csv, b"a,a\n").unwrap().table(0, false).unwrap().headers, ["Column 1", "Column 2"]);
    let many = vec!["n"; 256].join(",") + "\n" + &vec!["1"; 256].join(",");
    let headers = csv(many.as_bytes()).unwrap().headers;
    assert_eq!((headers[0].as_str(), headers[255].as_str()), ("n", "n255"));
}

#[test]
fn a_blank_heading_is_its_place_and_a_repeated_one_is_numbered_after_it() {
    // The measured row: ID, blank, Cost, Cost, Due.
    let measured = csv(b"ID,,Cost,Cost,Due\n1,2,3,4,5\n").unwrap();
    assert_eq!(measured.headers, ["ID", "F2", "Cost", "Cost1", "Due"]);
    // A third of the same heading goes on counting.
    let third = csv(b"ID,,Cost,Cost,Cost,Due\n1,2,3,4,5,6\n").unwrap();
    assert_eq!(third.headers, ["ID", "F2", "Cost", "Cost1", "Cost2", "Due"]);
    // A blank first column is F1.
    assert_eq!(csv(b",b\n1,2\n").unwrap().headers, ["F1", "b"]);
    // A made name a real heading already has goes on counting: the blank second column is F21, not F2_1.
    assert_eq!(csv(b"F2,\n1,2\n").unwrap().headers, ["F2", "F21"]);
}

#[test]
fn the_number_format_of_a_cell_says_whether_its_number_is_a_date() {
    // (the format, whether it shows a date)
    let written = [
        ("yyyy-mm-dd", true),
        ("[$-409]d-mmm", true),
        ("dd/mm/yyyy;@", true),
        ("mm", true),
        ("mmmm", true),
        ("MM/YY", true),
        ("[Red]m", true),
        ("General", false),
        ("0.00", false),
        ("h:mm", false),
        ("mm:ss", false),
        ("[h]:mm:ss", false),
        ("[mm]:ss", false),
        ("h:mm AM/PM", false),
        ("h:mm a/p", false),
        ("[Red]0", false),
        ("&quot;days&quot; 0", false),
        ("0\\d", false),
        ("0_m", false),
        ("#,##0 [$&#x20AC;-407]", false),
    ];
    let built_in = [
        (14, true),
        (15, true),
        (16, true),
        (17, true),
        (18, false),
        (19, false),
        (20, false),
        (21, false),
        (22, true),
        (45, false),
        (46, false),
        (47, false),
        (2, false),
    ];
    let formats: std::string::String =
        written.iter().enumerate().map(|(i, (code, _))| format!(r#"<numFmt numFmtId="{}" formatCode="{code}"/>"#, 200 + i)).collect();
    let ids = (0..written.len()).map(|i| 200 + i).chain(built_in.iter().map(|(id, _)| *id));
    let styles: std::string::String = ids.map(|id| format!(r#"<xf numFmtId="{id}"/>"#)).collect();
    let expected: Vec<bool> = written.iter().map(|(_, is)| *is).chain(built_in.iter().map(|(_, is)| *is)).collect();
    let cells: std::string::String = (0..expected.len()).map(|i| format!(r#"<c s="{i}"><v>46085</v></c>"#)).collect();
    let rows = format!("<row>{cells}</row>");
    let styles = format!("<numFmts>{formats}</numFmts><cellXfs>{styles}</cellXfs>");
    let table = xlsx(&Book { rows: &rows, styles: Some(&styles), ..Book::default() }).table(0, false).unwrap();
    let read: Vec<bool> = table.rows[0].iter().map(|c| matches!(c, Cell::Date(_))).collect();
    let wrong: Vec<usize> = (0..expected.len()).filter(|&i| read[i] != expected[i]).collect();
    assert!(wrong.is_empty(), "styles read the other way: {wrong:?}");
}

#[test]
fn serial_dates_count_from_the_base_of_the_specification() {
    // Serial 60 is the day a spreadsheet that counts 29 February 1900 calls that; the specification's base makes it the 28th.
    let rows = r#"<row><c s="1"><v>1.5</v></c><c s="1"><v>60</v></c><c s="1"><v>61</v></c><c s="1"><v>46085.999999</v></c><c s="1"><v>3000000000</v></c><c s="1"><v>-800000</v></c><c s="1"><v>1e300</v></c><c s="99"><v>1</v></c><c s="x"><v>1</v></c></row>"#;
    let table = xlsx(&Book { rows, styles: Some(STYLES), ..Book::default() }).table(0, false).unwrap();
    assert_eq!(
        table.rows[0],
        [
            date("1899-12-31T12:00:00"),
            date("1900-02-28T00:00:00"),
            date("1900-03-01T00:00:00"),
            date("2026-03-05T00:00:00"),
            Cell::Number(3_000_000_000.),
            Cell::Number(-800_000.),
            Cell::Number(1e300),
            Cell::Number(1.),
            Cell::Number(1.),
        ]
    );
}

#[test]
fn a_workbook_with_a_broken_style_part_is_refused_in_words() {
    let bytes = Book { styles: Some("<cellXfs><xf></cellXfs>"), ..Book::default() }.bytes();
    assert!(Source::open(Format::Xlsx, &bytes).is_err());
}

#[test]
fn a_column_of_a_text_file_gets_the_type_all_its_fields_read_as() {
    let source = open(b"a,b,c,d,e,f\n007,12,2026-03-04,TRUE,12,\n12,3.5,,false,n/a,\n3,-1e3,2026-12-31,,,\n");
    let table = source.table(0, true).unwrap();
    assert_eq!(source.column_types(&table), [Words, Number, Date, Boolean, Words, Words]);
    for (field, ty) in [
        ("0", Number),
        ("0.5", Number),
        ("+.5", Number),
        ("5.", Number),
        ("2E+3", Number),
        ("0e1", Number),
        ("0123", Words),
        ("-007", Words),
        ("1e999", Words),
        ("inf", Words),
        ("NaN", Words),
        ("1,5", Words),
        (" 12", Words),
        (".", Words),
        ("1e", Words),
        ("--1", Words),
        ("2026-03-04T14:30", Date),
        ("2026-03-04T14:30:15", Date),
        ("2026-02-30", Words),
        ("2026-03-04 14:30", Words),
        ("3/4/2026", Words),
        ("True", Boolean),
        ("yes", Words),
        ("\"\"", Words),
    ] {
        let source = open(format!("h;x\n{field};1\n").as_bytes());
        let table = source.table(0, true).unwrap();
        assert_eq!(source.column_types(&table)[0], ty, "{field:?}");
    }
    assert_eq!([Words, Number, Boolean, Date].map(ColumnType::shape_data_type), [0, 2, 3, 5]);
}

#[test]
fn a_column_of_a_workbook_gets_the_type_of_its_cells() {
    let rows = r#"<row><c t="str"><v>N</v></c><c t="str"><v>D</v></c><c t="str"><v>B</v></c><c t="str"><v>T</v></c><c t="str"><v>E</v></c></row>
<row><c><v>21</v></c><c s="1"><v>46085</v></c><c t="b"><v>1</v></c><c t="str"><v>12</v></c><c><v>1</v></c></row>
<row><c><v>42</v></c><c t="d"><v>2026-01-14</v></c><c t="b"><v>0</v></c><c><v>13</v></c><c t="e"><v>#N/A</v></c></row>
<row><c><v>63</v></c></row>"#;
    let source = xlsx(&Book { rows, styles: Some(STYLES), ..Book::default() });
    let table = source.table(0, true).unwrap();
    assert_eq!(source.column_types(&table), [Number, Date, Boolean, Words, Words]);
    let numbers: Vec<&Cell> = table.rows.iter().map(|r| &r[0]).collect();
    assert_eq!(numbers, [&Cell::Number(21.), &Cell::Number(42.), &Cell::Number(63.)]);
}

#[test]
fn a_value_is_kept_in_its_columns_type_or_as_its_words() {
    let cases = [
        (text("12.5"), Number, Cell::Number(12.5)),
        (text("007"), Number, Cell::Number(7.)),
        (text("n/a"), Number, text("n/a")),
        (Cell::Number(21.), Words, text("21")),
        (Cell::Boolean(true), Words, text("TRUE")),
        (Cell::Boolean(true), Number, text("TRUE")),
        (text(" kept "), Words, text(" kept ")),
        (text("true"), Boolean, Cell::Boolean(true)),
        (text("1"), Boolean, text("1")),
        (text("2026-03-04"), Date, date("2026-03-04T00:00:00")),
        (date("2026-01-14"), Date, date("2026-01-14T00:00:00")),
        (date("2026-01-14T10:30:00.250Z"), Date, date("2026-01-14T10:30:00")),
        (date("next week"), Date, text("next week")),
        (Cell::Number(46085.), Date, text("46085")),
        (Cell::Error("#N/A".into()), Words, text("#N/A")),
        (Cell::Error("#N/A".into()), Number, Cell::Blank),
        (Cell::Error("#N/A".into()), Date, Cell::Blank),
        (Cell::Blank, Words, Cell::Blank),
        (Cell::Blank, Number, Cell::Blank),
    ];
    for (cell, ty, expected) in cases {
        assert_eq!(cell.typed(ty), expected, "{cell:?} as {ty:?}");
    }
}

#[test]
fn formula_cells_with_no_saved_result_are_counted() {
    let rows = r#"<row><c t="str"><v>a</v></c><c t="str"><v>b</v></c><c t="str"><v>c</v></c><c t="str"><v>d</v></c></row>
<row><c><v>1</v></c><c><f>A2*2</f></c><c><f>A2</f><v></v></c><c t="str"><f>""</f><v></v></c></row>
<row><c t="s"><f>A2</f></c><c><v>2</v></c></row>"#;
    let source = xlsx(&Book { rows, ..Book::default() });
    let table = source.table(0, true).unwrap();
    assert_eq!(table.rows[0], [Cell::Number(1.), Cell::Blank, Cell::Blank, text("")]);
    assert_eq!(table.rows[1][0], Cell::Blank);
    assert_eq!(table.blank_formulas, 3);
    assert_eq!(source.preview(0, true).unwrap().blank_formulas, 3);
    assert_eq!(csv(b"a\n=A1\n").unwrap().blank_formulas, 0);
}

#[test]
fn a_named_range_is_a_choice_after_the_sheets() {
    let rows = r#"<row r="1"><c r="A1" t="str"><v>Part</v></c><c r="B1" t="str"><v>Price</v></c><c r="C1" t="str"><v>Stock</v></c></row>
<row r="2"><c r="A2" t="str"><v>Nut</v></c><c r="B2"><v>2</v></c><c r="C2"><v>10</v></c></row>
<row r="3"><c r="A3" t="str"><v>Bolt</v></c><c r="B3"><v>3</v></c></row>
<row r="4"><c r="A4" t="str"><v>Pin</v></c><c r="D4"><v>9</v></c></row>"#;
    let source = xlsx(&Book { rows, names: r#"<definedName name="Prices">Data!$A$1:$C$4</definedName>"#, ..Book::default() });
    let names: Vec<(&str, SourceKind)> = source.choices().iter().map(|c| (c.name.as_str(), c.kind)).collect();
    assert_eq!(names, [("Data", SourceKind::Worksheet), ("Notes", SourceKind::Worksheet), ("Prices", SourceKind::NamedRange)]);
    let prices = source.table(2, true).unwrap();
    assert_eq!(prices.headers, ["Part", "Price", "Stock"]);
    assert_eq!(prices.rows.len(), 3);
}

#[test]
fn a_preview_says_what_a_table_holds() {
    let mut file = std::string::String::from("n;when;note\n");
    for i in 1..=25 {
        file.push_str(&format!("{i};2026-03-{i:02};x{i}\n"));
    }
    let source = open(file.as_bytes());
    let preview = source.preview(0, true).unwrap();
    assert_eq!((source.delimiter(), source.encoding()), (Some(';'), Some(Encoding::Utf8)));
    assert_eq!(preview.headers, ["n", "when", "note"]);
    assert_eq!(preview.types, [Number, Date, Words]);
    assert_eq!((preview.rows.len(), preview.row_count), (PREVIEW_ROWS, 25));
    assert_eq!(preview.rows[0], [Cell::Number(1.), date("2026-03-01T00:00:00"), text("x1")]);
    assert!(matches!(source.preview(1, true), Err(Error::Selection)));
}

/// A sheet `Data` of two rows and three columns at B2, for the ranges a person types.
fn range_book() -> Vec<u8> {
    let rows = r#"<row r="2"><c r="B2" t="str"><v>a</v></c><c r="C2" t="str"><v>b</v></c><c r="D2" t="str"><v>c</v></c></row><row r="3"><c r="B3"><v>1</v></c><c r="C3"><v>2</v></c><c r="D3"><v>3</v></c></row>"#;
    Book { rows, ..Book::default() }.bytes()
}

#[test]
fn a_typed_range_reads_those_cells_and_is_written_back_with_its_sheet() {
    // A range alone is of the first worksheet.
    let source = Source::open(Format::Xlsx, &range_book()).unwrap();
    for typed in ["Data!B2:C3", "data!$B$2:$C$3", "'Data'!B2:C3", "B2:C3", " b2:c3 "] {
        let (written, table) = source.range_table(typed).unwrap();
        assert_eq!(written, "Data!B2:C3", "{typed}");
        assert_eq!(table.headers, ["Column 1", "Column 2"], "{typed}");
        assert_eq!(table.rows, [vec![text("a"), text("b")], vec![Cell::Number(1.), Cell::Number(2.)]], "{typed}");
    }
    // A range that reaches past the cells holds blanks there.
    let (_, wide) = source.range_table("Data!D3:E3").unwrap();
    assert_eq!(wide.rows, [vec![Cell::Number(3.), Cell::Blank]]);
    // Another worksheet by name, and the column letters past Z.
    let (written, notes) = source.range_table("Notes!A1:A1").unwrap();
    assert_eq!((written.as_str(), notes.rows.len()), ("Notes!A1:A1", 1));
    assert_eq!(source.range_table("Data!AA1:AB3").map(|(written, _)| written).ok(), None, "no cell there");
}

#[test]
fn a_text_that_is_no_range_and_a_sheet_that_is_not_there_are_refused() {
    let source = Source::open(Format::Xlsx, &range_book()).unwrap();
    for typed in ["", "Data", "B2", "Other!B2:C3", "B2:", ":C3", "Data!B2:C3:D4", "[1]Data!B2:C3"] {
        assert!(matches!(source.range_table(typed), Err(Error::Selection)), "{typed}");
    }
    // A reversed range and one over the caps are refused in words.
    assert!(source.range_table("C3:B2").is_err());
    assert!(matches!(source.range_table("A1:A20000"), Err(Error::Limit(_))));
    assert!(matches!(open(b"a,b\n1,2\n").range_table("A1:B2"), Err(Error::Selection)));
}
