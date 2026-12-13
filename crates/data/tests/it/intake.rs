use diacraft_data::{Cell, Format, Source, SourceKind};

#[test]
fn quoted_employee_table_preserves_field_identity() {
    let source =
        Source::open(Format::Csv, b"\xef\xbb\xbfIdentifier,Reports To,Name,Name\r\n001,,\"Mina, A\",Director\r\n002,001,\"Jae\nB\",Manager\r\n")
            .unwrap();
    assert_eq!(source.choices()[0].kind, SourceKind::Text);
    let table = source.table(0, true).unwrap();
    assert_eq!(table.headers, ["Identifier", "Reports To", "Name", "Name1"]);
    assert_eq!(table.field("Reports To").unwrap(), 1);
    assert_eq!((table.field("Name").unwrap(), table.field("Name1").unwrap()), (2, 3));
    assert!(table.field("Absent").is_err());
    assert_eq!(table.rows[0], [Cell::Text("001".into()), Cell::Blank, Cell::Text("Mina, A".into()), Cell::Text("Director".into())]);
    assert_eq!(table.rows[1][2], Cell::Text("Jae\nB".into()));
}

#[test]
fn comma_employee_file_maps_all_three_fields_and_preserves_the_root() {
    let text = "Position,Reports To,Name\r\nQ17,,Mira Vale\r\nQ42,Q17,Len Reed\r\n";
    let table = Source::open(Format::Csv, text.as_bytes()).unwrap().table(0, true).unwrap();
    assert_eq!(table.headers, ["Position", "Reports To", "Name"]);
    assert_eq!((table.field("Position").unwrap(), table.field("Reports To").unwrap(), table.field("Name").unwrap()), (0, 1, 2));
    assert_eq!(
        table.rows,
        [
            [Cell::Text("Q17".into()), Cell::Blank, Cell::Text("Mira Vale".into())],
            [Cell::Text("Q42".into()), Cell::Text("Q17".into()), Cell::Text("Len Reed".into())],
        ]
    );

    let semicolons = text.replace(',', ";");
    let unmapped = Source::open(Format::Csv, semicolons.as_bytes()).unwrap().table(0, true).unwrap();
    assert_eq!(unmapped.headers, ["Position;Reports To;Name"]);
    assert_eq!(unmapped.rows.len(), 2);
    assert!(unmapped.field("Position").is_err());
    assert!(unmapped.field("Reports To").is_err());
    assert!(unmapped.field("Name").is_err());
}
