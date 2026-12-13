use diacraft_data::{Cell, Error, Format, MAX_CELLS, MAX_COLUMNS, MAX_FIELD_CHARS, MAX_INPUT_BYTES, MAX_ROWS, Source};

#[test]
fn delimited_bounds_include_headers_and_blank_cells() {
    let tall = "a\n".repeat(MAX_ROWS);
    assert_eq!(Source::open(Format::Tsv, tall.as_bytes()).unwrap().table(0, false).unwrap().rows.len(), MAX_ROWS);
    assert!(matches!(Source::open(Format::Tsv, (tall + "b").as_bytes()), Err(Error::Limit("rows"))));
    let wide = "\t".repeat(MAX_COLUMNS - 1);
    let widest = Source::open(Format::Tsv, wide.as_bytes()).unwrap().table(0, false).unwrap();
    assert_eq!(widest.headers.len(), MAX_COLUMNS);
    assert!(matches!(Source::open(Format::Tsv, (wide.clone() + "\t").as_bytes()), Err(Error::Limit("columns"))));
    let grid = (wide + "\n").repeat(MAX_CELLS / MAX_COLUMNS + 1);
    assert!(matches!(Source::open(Format::Tsv, grid.as_bytes()), Err(Error::Limit("cells"))));
    let long = "x".repeat(4 * MAX_FIELD_CHARS + 64);
    assert!(Source::open(Format::Csv, long.as_bytes()).is_ok());
    assert!(matches!(Source::open(Format::Csv, (long + "x").as_bytes()), Err(Error::Limit("cell text bytes"))));
    let too_many = vec![0; MAX_INPUT_BYTES + 1];
    for format in [Format::Xlsx, Format::Csv, Format::Tsv] {
        assert!(matches!(Source::open(format, &too_many), Err(Error::Limit("input bytes"))));
    }
}

#[test]
fn malformed_and_empty_tables_are_errors() {
    for data in [b"".as_slice(), b"\n\r\n", b"a,b\n1,2,3", b"a,\0", b"\"a", b"\"a\"b", b"a\"b"] {
        assert!(Source::open(Format::Csv, data).is_err(), "{data:?}");
    }
    assert!(Source::open(Format::Xlsx, b"arbitrary").is_err());
    let header_only = Source::open(Format::Csv, b"Identifier,Team").unwrap();
    assert!(matches!(header_only.table(0, true), Err(Error::Empty)));
    assert!(matches!(header_only.table(1, false), Err(Error::Selection)));
}

#[test]
fn exact_field_text_and_row_endings() {
    let source = Source::open(Format::Tsv, b" H \tB\tC\ra\t\"\"\t\r\"one\t\"\"two\"\"\"\tb\tc").unwrap();
    let table = source.table(0, true).unwrap();
    assert_eq!(table.field("H").unwrap(), 0, "spaces at a heading's ends are dropped");
    assert_eq!(table.rows[0], [Cell::Text("a".into()), Cell::Text("".into()), Cell::Blank]);
    assert_eq!(table.rows[1][0].display(), "one\t\"two\"");
}

#[test]
fn unicode_tabbed_files_are_read_in_either_byte_order() {
    for little in [false, true] {
        let data: Vec<_> =
            "\u{feff}ID\tName\r\n01\tZoë🪴".encode_utf16().flat_map(|unit| if little { unit.to_le_bytes() } else { unit.to_be_bytes() }).collect();
        let table = Source::open(Format::Tsv, &data).unwrap().table(0, true).unwrap();
        assert_eq!(table.rows[0][1].display(), "Zoë🪴");
    }
    for malformed in [&[0xff, 0xfe, 1][..], &[0xfe, 0xff, 0xd8, 0]] {
        assert!(Source::open(Format::Tsv, malformed).is_err());
    }
}
