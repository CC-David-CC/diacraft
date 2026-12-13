use diacraft_data::{BYTE_ORDER_MARK, Cell, ELLIPSIS, Error, Format, MAX_FIELD_CHARS, Separator, Source, write_table};

/// Fixture R's Asset report: the header, and three records that a spreadsheet would read in different ways.
fn asset_rows() -> (Vec<String>, Vec<Vec<String>>) {
    let header = "Text,Name,Department,Asset number,Serial number,Manufacturer,Product number,Product description,Purchase date,Base elevation";
    let header: Vec<String> = header.split(',').map(str::to_owned).collect();
    let record = |text: &str, name: &str, number: &str| {
        let mut row = vec![text.to_owned(), name.to_owned(), String::new(), number.to_owned()];
        row.resize(header.len(), String::new());
        row
    };
    (header.clone(), vec![record("Desk, oak", "Ana's \"big\" desk", "A-1"), record("=1+2", "", "-5"), record("Lamp", "", "")])
}

#[test]
fn the_file_of_the_asset_report_is_what_the_spec_writes() {
    let (header, rows) = asset_rows();
    let written = write_table(&header, &rows, Separator::Comma, 1 << 20).unwrap();
    let expected = "Text,Name,Department,Asset number,Serial number,Manufacturer,Product number,Product description,Purchase date,Base elevation\r\n\
                    \"Desk, oak\",\"Ana's \"\"big\"\" desk\",,A-1,,,,,,\r\n\
                    '=1+2,,,-5,,,,,,\r\n\
                    Lamp,,,,,,,,,\r\n";
    assert_eq!(&written.bytes[..3], BYTE_ORDER_MARK.as_slice());
    assert_eq!(std::str::from_utf8(&written.bytes[3..]).unwrap(), expected);
    assert_eq!((written.records, written.guarded, written.cut), (4, 1, 0));
}

#[test]
fn the_reader_of_the_crate_reads_the_file_back_but_for_the_guard() {
    let (header, rows) = asset_rows();
    let written = write_table(&header, &rows, Separator::Comma, 1 << 20).unwrap();
    let table = Source::open(Format::Csv, &written.bytes).unwrap().table(0, true).unwrap();
    assert_eq!(table.headers, header);
    assert_eq!(table.rows.len(), 3);
    for (read, wrote) in table.rows.iter().zip(&rows) {
        let read: Vec<String> = read.iter().map(|c| c.display().into_owned()).collect();
        let guarded: Vec<String> = wrote.iter().map(|f| if f == "=1+2" { "'=1+2".to_owned() } else { f.clone() }).collect();
        assert_eq!(read, guarded);
    }
    assert_eq!(table.rows[1][2], Cell::Blank, "an empty field reads as blank");
}

#[test]
fn a_tab_separated_file_reads_back_as_tsv() {
    let (header, rows) = asset_rows();
    let written = write_table(&header, &rows, Separator::Tab, 1 << 20).unwrap();
    let table = Source::open(Format::Tsv, &written.bytes).unwrap().table(0, true).unwrap();
    assert_eq!(table.headers, header);
    assert_eq!(table.rows[0][0], Cell::Text("Desk, oak".into()), "a comma needs no quotes when the separator is a tab");
    assert_eq!(table.rows[0][1], Cell::Text("Ana's \"big\" desk".into()));
}

#[test]
fn a_whole_cell_of_the_writers_most_four_byte_characters_reads_back() {
    let cell: String = "\u{1F600}".repeat(MAX_FIELD_CHARS);
    let written = write_table(&["Text"], &[vec![cell.clone()]], Separator::Comma, 1 << 20).unwrap();
    assert_eq!(written.cut, 0, "the writer keeps a cell of exactly its most characters whole");
    let table = Source::open(Format::Csv, &written.bytes).unwrap().table(0, true).unwrap();
    assert_eq!(table.rows[0][0].display(), cell);
}

#[test]
fn a_field_of_forty_thousand_characters_is_cut_and_counted() {
    let long = "q".repeat(40_000);
    let written = write_table(&["Name"], &[vec![long.clone()], vec!["x".repeat(200)]], Separator::Comma, 1 << 20).unwrap();
    assert_eq!(written.cut, 1);
    let table = Source::open(Format::Csv, &written.bytes).unwrap().table(0, true).unwrap();
    let cut = table.rows[0][0].display().into_owned();
    assert_eq!(cut.chars().count(), MAX_FIELD_CHARS);
    assert!(cut.ends_with(ELLIPSIS));
    assert_eq!(table.rows[1][0].display(), "x".repeat(200), "a field of 200 characters is written whole");
}

#[test]
fn a_file_past_the_cap_is_an_error_and_no_bytes() {
    let rows: Vec<Vec<String>> = (0..1000).map(|i| vec![format!("row {i}")]).collect();
    assert!(matches!(write_table(&["Name"], &rows, Separator::Comma, 1000), Err(Error::Limit("file bytes"))));
    assert!(write_table(&["Name"], &rows, Separator::Comma, 1 << 20).is_ok());
    assert!(matches!(write_table(&["A", "B"], &[vec!["only one"]], Separator::Comma, 1000), Err(Error::Invalid(_))));
}
