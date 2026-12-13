//! FEAT.LINKDATA.VSDX: the data parts of a package, read into the model and written from it (vectors).
//! Every file here is made in the test; none is a sample's bytes.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_doc::data_sets::{
    Column, ColumnType, DataSet, DataSetError, Key, LinkReplace, LinkRule, LinkTarget, NewDataSet, ReadOnly, Source, SourceKind,
};
use diacraft_opc::Package;
use diacraft_opc::xml::{El, XmlLimits, parse_with};
use diacraft_testkit::package::{NS_2012, NS_R, PageSpec, Pkg, VIS, VsdxBuilder, ZipItem};
use diacraft_vsdx::{Limits, OriginalBytes, Written, write_with};
use proptest::prelude::*;

use crate::model_writer::{model_write, options, parts};
use crate::{read_ok, read_with};

const CONNECTIONS: &str = "/visio/data/connections.xml";
const RECORDSETS: &str = "/visio/data/recordsets.xml";
const ROWS1: &str = "/visio/data/recordset1.xml";
const DOCUMENT: &str = "/visio/document.xml";
const CT_RECORDSETS: &str = "application/vnd.ms-visio.recordsets+xml"; // brand-ok: a content type the format defines
const CT_ROWS: &str = "application/vnd.ms-visio.recordset+xml"; // brand-ok: a content type the format defines
const CT_CONNECTIONS: &str = "application/vnd.ms-visio.connections+xml"; // brand-ok: a content type the format defines

/// The cells of the field linking adds: six of them say `No Formula`.
fn linked_field() -> String {
    let none: String = ["Prompt", "Format", "SortKey", "Invisible", "Verify", "Calendar"]
        .iter()
        .map(|name| format!(r#"<Cell N="{name}" V="0" F="No Formula"/>"#))
        .collect();
    format!(
        r#"<Section N="Property"><Row N="_VisDM_Cost"><Cell N="Value" V="12.5"/><Cell N="Label" V="Cost"/><Cell N="Type" V="2"/><Cell N="DataLinked" V="1"/>{none}</Row></Section>"#
    )
}

/// A drawing with page 0 holding shapes 3, 4 and 5.
fn base() -> VsdxBuilder {
    let shapes = format!(r#"<Shape ID="3" Type="Shape">{}</Shape><Shape ID="4" Type="Shape"/><Shape ID="5" Type="Shape"/>"#, linked_field());
    VsdxBuilder::new().page(PageSpec::new(0, "Page-1").shapes(&shapes))
}

fn cells(values: &[&str]) -> Vec<Option<Box<str>>> {
    values.iter().map(|v| Some(Box::from(*v))).collect()
}

fn workbook(path: &str, selection: &str) -> Source {
    Source {
        kind: SourceKind::Xlsx,
        path: path.into(),
        selection: Some(selection.into()),
        named_range: false,
        headers: true,
        delimiter: None,
        encoding: None,
        columns_kept: None,
        rows_left_out: Vec::new(),
    }
}

fn key(names: &[&str]) -> Key {
    Key::Columns(names.iter().map(|n| Arc::from(*n)).collect())
}

/// The data set: `ID,Name,Cost` with the rows `1,Ann,12.5` and `2,Bo,20` from sheet `Costs` of `c.xlsx`.
fn add_costs(doc: &mut Document, key: Key) -> u32 {
    let columns =
        vec![Column::new("ID", "_VisDM_ID"), Column::new("Name", "_VisDM_Name"), Column::new("Cost", "_VisDM_Cost").of_type(ColumnType::Number)];
    let new = NewDataSet {
        name: "c".to_owned(),
        source: Some(workbook("c.xlsx", "Costs")),
        columns,
        rows: vec![cells(&["1", "Ann", "12.5"]), cells(&["2", "Bo", "20"])],
        key,
        time_refreshed: Some(Arc::from("2026-12-10T10:00:00")),
    };
    Arc::make_mut(&mut doc.data_sets).add(new).unwrap()
}

fn edit(doc: &mut Document, set: u32, change: impl FnOnce(&mut DataSet)) {
    change(Arc::make_mut(&mut doc.data_sets).get_mut(set).unwrap());
}

fn link(doc: &mut Document, set: u32, row: u32, shape: u32) {
    edit(doc, set, |s| {
        s.link(row, 0, shape).unwrap();
    });
}

/// A save into the file `original`.
fn save_into(doc: &Document, original: &[u8]) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: None }), &options(false)).unwrap_or_else(|e| panic!("the save refused: {e}"))
}

fn xml(bytes: &[u8], part: &str) -> El {
    let all = parts(bytes);
    let found = all.get(part).unwrap_or_else(|| panic!("no part {part} in {:?}", all.keys().collect::<Vec<_>>()));
    parse_with(found, &XmlLimits::default()).unwrap()
}

fn named<'a>(el: &'a El, name: &str) -> Vec<&'a El> {
    el.elements().filter(|e| e.local() == name).collect()
}

fn one<'a>(el: &'a El, name: &str) -> &'a El {
    let found = named(el, name);
    assert_eq!(found.len(), 1, "one {name} in {}", el.name);
    found[0]
}

fn attrs<'a>(elements: &[&'a El], name: &str) -> Vec<&'a str> {
    elements.iter().map(|e| e.attr(name).unwrap_or("-")).collect()
}

/// The drawing of with row 1 linked to shape 3, saved into its file and written from the model alone.
fn drs_v1_saves() -> [Written; 2] {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    let id = add_costs(&mut doc, key(&["ID"]));
    link(&mut doc, id, 1, 3);
    [save_into(&doc, &original), model_write(&doc, false)]
}

#[test]
fn drs_v1_a_save_of_a_one_set_drawing_writes_the_list_with_its_columns_key_and_link() {
    for written in drs_v1_saves() {
        let list = xml(&written.bytes, RECORDSETS);
        assert_eq!(list.attr("NextID"), Some("2"));
        let set = one(&list, "DataRecordSet");
        for (name, value) in [("ID", "1"), ("ConnectionID", "1"), ("Name", "c"), ("NextRowID", "3"), ("Checksum", "0")] {
            assert_eq!(set.attr(name), Some(value), "{name}");
        }
        assert_eq!(set.attr("Command"), None, "a command of the connection the save makes is written there and not on the set");
        let connection = xml(&written.bytes, CONNECTIONS);
        assert_eq!(one(&connection, "DataConnection").attr("Command"), Some("select * from `Costs$`"));
        let columns = named(one(set, "DataColumns"), "DataColumn");
        assert_eq!(attrs(&columns, "ColumnNameID"), ["ID", "Name", "Cost"]);
        assert_eq!(attrs(&columns, "Name"), ["_VisDM_ID", "_VisDM_Name", "_VisDM_Cost"]);
        assert_eq!(attrs(&columns, "DisplayOrder"), ["0", "1", "2"]);
        assert_eq!(attrs(&columns, "DataType"), ["-", "-", "2"]);
        let primary = one(set, "PrimaryKey");
        assert_eq!(primary.attr("ColumnNameID"), Some("ID"));
        // A key value for the linked row only: one for row 2, which no shape links to, would break the format's rule.
        let values = named(primary, "RowKeyValue");
        assert_eq!((attrs(&values, "RowID"), attrs(&values, "Value")), (vec!["1"], vec!["1"]));
        let map = one(set, "RowMap");
        assert_eq!((map.attr("RowID"), map.attr("PageID"), map.attr("ShapeID")), (Some("1"), Some("0"), Some("3")));
    }
}

#[test]
fn drs_v1_a_second_save_keeps_the_made_connection_and_writes_no_command_on_the_set() {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    let id = add_costs(&mut doc, key(&["ID"]));
    link(&mut doc, id, 1, 3);
    let first = save_into(&doc, &original);
    let (reopened, _) = read_ok(&first.bytes);
    let second = save_into(&reopened, &first.bytes);
    for written in [&first, &second] {
        let list = xml(&written.bytes, RECORDSETS);
        let set = one(&list, "DataRecordSet");
        assert_eq!(set.attr("Command"), None, "no command on the set");
        let connections = xml(&written.bytes, CONNECTIONS);
        let connection = one(&connections, "DataConnection");
        assert_eq!(connection.attr("Command"), Some("select * from `Costs$`"));
    }
    assert_eq!(parts(&second.bytes)[CONNECTIONS], parts(&first.bytes)[CONNECTIONS], "the connection is the first save's");
    assert_eq!(parts(&second.bytes)[RECORDSETS], parts(&first.bytes)[RECORDSETS], "the list is the first save's");
    let set = reopened.data_sets.get(1).unwrap();
    assert_eq!(set.source(), Some(&workbook("c.xlsx", "Costs")));
    assert_eq!(set.read_only(), None, "a source DiaCraft reads is not greyed");
}

#[test]
fn drs_v1_the_save_writes_the_rows_and_the_connection() {
    for written in drs_v1_saves() {
        let rows = parts(&written.bytes);
        let text = String::from_utf8(rows[ROWS1].clone()).unwrap();
        assert!(!text.starts_with("<?xml"), "a rowset has no XML declaration");
        assert!(text.contains(r#"<s:AttributeType name="c0" rs:name="_Visio_RowID_" rs:number="1""#), "{text}"); // brand-ok: a column name the format defines
        assert_eq!(text.matches("<z:row ").count(), 2);
        assert!(text.contains(r#"c0="1""#) && text.contains(r#"c0="2""#) && text.contains(r#"Cost="12.5""#), "{text}");

        let connection = xml(&written.bytes, CONNECTIONS);
        let connection = one(&connection, "DataConnection");
        assert_eq!((connection.attr("ID"), connection.attr("FileName")), (Some("1"), Some("c.xlsx")));
        let string = connection.attr("ConnectionString").unwrap();
        assert!(string.contains("Data Source=c.xlsx;") && string.contains("HDR=YES"), "{string}");
    }
}

#[test]
fn drs_v1_the_three_parts_have_their_types_and_relationships_and_read_back() {
    for written in drs_v1_saves() {
        let pkg = Package::read(&written.bytes, &diacraft_opc::Limits::default()).unwrap();
        assert_eq!(pkg.content_type(RECORDSETS), Some(CT_RECORDSETS));
        assert_eq!(pkg.content_type(ROWS1), Some(CT_ROWS));
        assert_eq!(pkg.content_type(CONNECTIONS), Some(CT_CONNECTIONS));
        let rels = pkg.rels(DOCUMENT).unwrap();
        for word in ["recordsets", "connections"] {
            assert!(rels.items.iter().any(|r| r.ty == format!("{VIS}{word}")), "a {word} relationship");
        }
        assert!(pkg.rels(RECORDSETS).unwrap().items.iter().any(|r| r.ty == format!("{VIS}recordset") && r.target.as_deref() == Some(ROWS1)));

        // Shape 3 keeps the linked field with its six cells of no formula.
        let (back, report) = read_ok(&written.bytes);
        assert!(!report.warning_counts.contains_key("data_set_read_only"), "{:?}", report.warnings);
        let page = parts(&written.bytes);
        let page = String::from_utf8(page["/visio/pages/page1.xml"].clone()).unwrap();
        assert_eq!(page.matches(r#"F="No Formula""#).count(), 6, "{page}");
        let set = back.data_sets.get(1).unwrap();
        assert_eq!(set.name(), "c");
        assert_eq!(set.key(), &key(&["ID"]));
        assert_eq!(set.shapes_of_row(1), [(0, 3)]);
        assert_eq!(set.source(), Some(&workbook("c.xlsx", "Costs")));
        assert_eq!(set.rows().iter().map(|r| r.values.to_vec()).collect::<Vec<_>>(), [cells(&["1", "Ann", "12.5"]), cells(&["2", "Bo", "20"])]);
        assert_eq!(set.columns()[2].kind, ColumnType::Number);
    }
}

#[test]
fn drs_v2_a_row_linked_to_two_shapes_is_two_row_maps_that_read_back_as_one_row_with_two_shapes() {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    let id = add_costs(&mut doc, key(&["ID"]));
    link(&mut doc, id, 1, 4);
    link(&mut doc, id, 1, 3);
    let written = save_into(&doc, &original);
    let list = xml(&written.bytes, RECORDSETS);
    let maps = named(one(&list, "DataRecordSet"), "RowMap");
    assert_eq!((attrs(&maps, "RowID"), attrs(&maps, "ShapeID")), (vec!["1", "1"], vec!["3", "4"]));
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.data_sets.get(1).unwrap().shapes_of_row(1), [(0, 3), (0, 4)]);
}

#[test]
fn drs_v3_row_order_writes_the_attribute_and_a_key_of_two_columns_writes_two_primary_keys() {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    let by_order = add_costs(&mut doc, Key::RowOrder);
    let by_two = add_costs(&mut doc, key(&["ID", "Name"]));
    link(&mut doc, by_two, 2, 5);
    let written = save_into(&doc, &original);
    let list = xml(&written.bytes, RECORDSETS);
    let sets = named(&list, "DataRecordSet");
    assert_eq!(sets[0].attr("RowOrder"), Some("1"));
    assert!(named(sets[0], "PrimaryKey").is_empty());
    assert_eq!(sets[1].attr("RowOrder"), None);
    let keys = named(sets[1], "PrimaryKey");
    assert_eq!(attrs(&keys, "ColumnNameID"), ["ID", "Name"]);
    assert_eq!(attrs(&named(keys[1], "RowKeyValue"), "Value"), ["Bo"]);
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.data_sets.get(by_order).unwrap().key(), &Key::RowOrder);
    assert_eq!(back.data_sets.get(by_two).unwrap().key(), &key(&["ID", "Name"]));
}

#[test]
fn drs_v5_a_hidden_column_is_written_mapped_0_and_a_shown_one_is_not() {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    let id = add_costs(&mut doc, key(&["ID"]));
    edit(&mut doc, id, |s| {
        s.set_column_visible("Cost", false).unwrap();
    });
    let hidden = save_into(&doc, &original);
    let list = xml(&hidden.bytes, RECORDSETS);
    let columns = named(one(one(&list, "DataRecordSet"), "DataColumns"), "DataColumn");
    assert_eq!(attrs(&columns, "Mapped"), ["-", "-", "0"]);
    assert!(!read_ok(&hidden.bytes).0.data_sets.get(1).unwrap().column("Cost").unwrap().visible);
    let (mut again, _) = read_ok(&hidden.bytes);
    edit(&mut again, id, |s| {
        s.set_column_visible("Cost", true).unwrap();
    });
    let shown = save_into(&again, &hidden.bytes);
    let list = xml(&shown.bytes, RECORDSETS);
    let columns = named(one(one(&list, "DataRecordSet"), "DataColumns"), "DataColumn");
    assert_eq!(attrs(&columns, "Mapped"), ["-", "-", "-"]);
}

// ------------------------------------------------------------------------------------------------------------ a file as another program writes it

const WHERE: &str = "select * from `Sheet2$` WHERE `ID` IS NOT NULL";

fn connections_xml(command: &str) -> String {
    format!(
        r#"<DataConnections xmlns="{NS_2012}" NextID="2" xml:space="preserve"><DataConnection ID="1" FileName="C:\data\costs.xlsx" ConnectionString="Provider=Microsoft.ACE.OLEDB.12.0;User ID=Admin;Data Source=C:\data\costs.xlsx;Mode=Read;Extended Properties=&quot;HDR=YES;IMEX=1;MaxScanRows=0;Excel 12.0;&quot;;Jet OLEDB:Engine Type=34;" Command="{command}" Timeout="30"/></DataConnections>"# // brand-ok: a connection string the format holds
    )
}

fn list_xml(sets: &str) -> String {
    format!(
        r#"<DataRecordSets xmlns="{NS_2012}" xmlns:r="{NS_R}" NextID="3" ActiveRecordsetID="1" DataWindowOrder="1;" xml:space="preserve">{sets}</DataRecordSets>"#
    )
}

fn record_set(command: &str, rel: &str, rest: &str) -> String {
    format!(
        r#"<DataRecordSet ID="1" ConnectionID="1" Command="{command}" Name="Costs" TimeRefreshed="2026-01-02T03:04:05" NextRowID="4" Checksum="123">{rel}<DataColumns SortColumn="Unit Cost"><DataColumn ColumnNameID="ID" Name="_VisDM_ID" Label="ID" LangID="en-US" Currency="11" DisplayWidth="52" DisplayOrder="0"/><DataColumn ColumnNameID="Unit Cost" Name="_VisDM_Unit_Cost" Label="Cost" LangID="de-AT" Currency="10" DataType="2" DisplayOrder="1" DisplayWidth="100"/><DataColumn ColumnNameID="When" Name="_VisDM_When" Label="When" LangID="en-US" Currency="11" DataType="5" UnitType="DATE" DisplayOrder="2" DisplayWidth="100"/></DataColumns>{rest}</DataRecordSet>"#
    )
}

const LINKS: &str = r#"<PrimaryKey ColumnNameID="ID"><RowKeyValue RowID="1" Value="a"/><RowKeyValue RowID="3" Value="c"/></PrimaryKey><RowMap RowID="1" PageID="0" ShapeID="3"/><RowMap RowID="3" PageID="0" ShapeID="4"/><RowMap RowID="1" PageID="0" ShapeID="5"/><AutoLinkComparison ColumnName="ID" ContextType="2" ContextTypeLabel="Name"/>"#;

const REL: &str = r#"<Rel r:id="rId1"/>"#;

/// A rowset as another program writes one: `c2` for a heading with a blank, and rows out of the order of their numbers.
const ROWSET: &str = r##"<xml xmlns:s="uuid:BDC6E3F0-6DA3-11d1-A2A3-00AA00C14882" xmlns:dt="uuid:C2F41010-65B3-11d1-A29F-00AA00C14882" xmlns:rs="urn:schemas-microsoft-com:rowset" xmlns:z="#RowsetSchema"><s:Schema id="RowsetSchema"><s:ElementType name="row" content="eltOnly" rs:updatable="true"><s:AttributeType name="c0" rs:name="_Visio_RowID_" rs:number="1"><s:datatype dt:type="int" dt:maxLength="4" rs:precision="10" rs:fixedlength="true"/></s:AttributeType><s:AttributeType name="ID" rs:number="2"><s:datatype dt:type="string" dt:maxLength="255"/></s:AttributeType><s:AttributeType name="c2" rs:name="Unit Cost" rs:number="3"><s:datatype dt:type="float"/></s:AttributeType><s:AttributeType name="When" rs:number="4"><s:datatype dt:type="dateTime"/></s:AttributeType><s:extends type="rs:rowbase"/></s:ElementType></s:Schema><rs:data><z:row c0="1" ID="a" c2="12.50" When="2026-01-02T00:00:00"/><z:row c0="3" ID="c" c2="7"/><z:row c0="2" ID="b"/></rs:data></xml>"##; // brand-ok: a column name the format defines

fn with_parts(list: &str, command: &str, rowset: &str) -> Vec<u8> {
    let extra = Pkg::new()
        .part(CONNECTIONS, CT_CONNECTIONS, connections_xml(command))
        .rel(DOCUMENT, "rId92", &format!("{VIS}connections"), "data/connections.xml")
        .part(RECORDSETS, CT_RECORDSETS, list)
        .rel(DOCUMENT, "rId93", &format!("{VIS}recordsets"), "data/recordsets.xml")
        .part(ROWS1, CT_ROWS, rowset)
        .rel(RECORDSETS, "rId1", &format!("{VIS}recordset"), "recordset1.xml");
    base().with(extra).build()
}

fn another_programs() -> Vec<u8> {
    with_parts(&list_xml(&record_set("select * from `Costs$`", REL, LINKS)), "select * from `Costs$`", ROWSET)
}

#[test]
fn a_file_of_another_program_is_read_into_the_model_and_not_held_as_bytes() {
    let (doc, report) = read_ok(&another_programs());
    assert!(report.warning_counts.keys().all(|class| !class.starts_with("data_")), "{:?}", report.warnings);
    assert!(doc.parts.iter().all(|p| !p.name.starts_with("/visio/data/")), "{:?}", doc.parts.iter().map(|p| &p.name).collect::<Vec<_>>());
    let set = doc.data_sets.get(1).unwrap();
    assert_eq!((set.name(), set.next_row_id(), set.read_only()), ("Costs", 4, None));
    assert_eq!(set.settings().time_refreshed.as_deref(), Some("2026-01-02T03:04:05"));
    assert_eq!(set.source(), Some(&workbook("C:\\data\\costs.xlsx", "Costs")));
    assert_eq!(set.rows().iter().map(|r| r.id).collect::<Vec<_>>(), [1, 3, 2]);
    assert_eq!(set.row(1).unwrap().values.to_vec(), cells(&["a", "12.50", "2026-01-02T00:00:00"]));
    assert_eq!(set.row(2).unwrap().values.to_vec(), vec![Some(Box::from("b")), None, None]);
    assert_eq!(set.key(), &key(&["ID"]));
    assert_eq!((set.row_of_shape(0, 3), set.row_of_shape(0, 4), set.row_of_shape(0, 5)), (Some(1), Some(3), Some(1)));
    let cost = set.column("Unit Cost").unwrap();
    assert_eq!((cost.kind, &*cost.display_name, cost.width), (ColumnType::Number, "Cost", 100));
    assert_eq!((cost.raw.get("LangID"), cost.raw.get("Currency")), (Some("de-AT"), Some("10")));
    assert_eq!(set.column("ID").unwrap().width, 52);
    assert_eq!(set.link_rules(), [LinkRule { column: "ID".into(), target: LinkTarget::Field("Name".into()) }]);
    assert_eq!(doc.data_sets.next_id(), 3);
    assert_eq!(doc.data_sets.active(), Some(1));
    assert_eq!(doc.data_sets.sort_of(1).map(|s| (&*s.column, s.ascending)), Some(("Unit Cost", true)));
}

#[test]
fn a_save_that_changes_no_data_set_keeps_the_data_parts_byte_for_byte() {
    let original = another_programs();
    let (doc, _) = read_ok(&original);
    let written = save_into(&doc, &original);
    for part in [CONNECTIONS, RECORDSETS, ROWS1] {
        assert_eq!(parts(&written.bytes)[part], parts(&original)[part], "{part}");
    }
}

#[test]
fn a_change_rewrites_the_list_and_keeps_the_rows_and_the_connection_the_file_had() {
    let original = another_programs();
    let (mut doc, _) = read_ok(&original);
    Arc::make_mut(&mut doc.data_sets).rename(1, "Prices").unwrap();
    let written = save_into(&doc, &original);
    assert_eq!(parts(&written.bytes)[ROWS1], parts(&original)[ROWS1], "the rows did not change");
    let list = xml(&written.bytes, RECORDSETS);
    let set = one(&list, "DataRecordSet");
    assert_eq!((set.attr("Name"), set.attr("Checksum")), (Some("Prices"), Some("0")));
    let connections = xml(&written.bytes, CONNECTIONS);
    let connection = one(&connections, "DataConnection");
    assert!(connection.attr("ConnectionString").unwrap().contains("Jet OLEDB:Engine Type=34;")); // brand-ok: a key of a connection string
    assert_eq!(connection.attr("Timeout"), Some("30"));
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.data_sets.get(1).unwrap().name(), "Prices");
}

#[test]
fn a_drawing_written_from_the_model_alone_reads_back_with_the_same_data_set() {
    let (doc, _) = read_ok(&another_programs());
    let written = model_write(&doc, true);
    let (back, report) = read_ok(&written.bytes);
    assert!(report.warning_counts.keys().all(|class| !class.starts_with("data_")), "{:?}", report.warnings);
    let (a, b) = (doc.data_sets.get(1).unwrap(), back.data_sets.get(1).unwrap());
    assert_eq!(a.rows().iter().collect::<Vec<_>>(), b.rows().iter().collect::<Vec<_>>());
    assert_eq!(a.columns(), b.columns());
    assert_eq!(a.links().collect::<Vec<_>>(), b.links().collect::<Vec<_>>());
    assert_eq!((a.name(), a.key(), a.source(), a.settings(), a.link_rules()), (b.name(), b.key(), b.source(), b.settings(), b.link_rules()));
    assert_eq!(back.data_sets.window(), doc.data_sets.window());
}

#[test]
fn drs_v4_a_command_with_a_where_clause_reads_read_only_and_is_written_back_unchanged() {
    let original = with_parts(&list_xml(&record_set(WHERE, REL, LINKS)), WHERE, ROWSET);
    let (mut doc, report) = read_ok(&original);
    let set = doc.data_sets.get(1).unwrap();
    assert_eq!(set.read_only(), Some(ReadOnly::Query));
    assert_eq!(ReadOnly::Query.tip(), "this data set's query is not one DiaCraft runs");
    assert_eq!(set.rows().len(), 3, "its rows are shown");
    assert_eq!(set.link_count(), 3, "and its links");
    assert!(report.warning_counts.contains_key("data_set_read_only"));
    // A link can be removed and none made.
    edit(&mut doc, 1, |s| {
        assert_eq!(s.link(2, 0, 4), Err(DataSetError::ReadOnly(1)));
        assert_eq!(s.unlink(0, 4), Some(3));
    });
    for written in [save_into(&doc, &original), model_write(&doc, false)] {
        let list = xml(&written.bytes, RECORDSETS);
        let set = one(&list, "DataRecordSet");
        assert_eq!((set.attr("Command"), set.attr("Checksum")), (Some(WHERE), Some("123")));
        let connections = xml(&written.bytes, CONNECTIONS);
        assert_eq!(one(&connections, "DataConnection").attr("Command"), Some(WHERE));
        assert_eq!(parts(&written.bytes)[ROWS1], ROWSET.as_bytes(), "the rows as they were read");
        assert_eq!(named(set, "RowMap").len(), 2, "the removed link is gone");
        assert_eq!(read_ok(&written.bytes).0.data_sets.get(1).unwrap().read_only(), Some(ReadOnly::Query));
    }
}

#[test]
fn rows_that_do_not_read_and_a_set_with_no_rows_part_are_read_only_and_kept() {
    // Rows that are no rowset.
    let original = with_parts(&list_xml(&record_set("select * from `Costs$`", REL, LINKS)), "select * from `Costs$`", "<xml/>");
    let (doc, _) = read_ok(&original);
    let set = doc.data_sets.get(1).unwrap();
    assert_eq!((set.read_only(), set.rows().len(), set.link_count()), (Some(ReadOnly::Rows), 0, 3));
    let written = model_write(&doc, false);
    assert_eq!(parts(&written.bytes)[ROWS1], b"<xml/>");
    assert_eq!(named(one(&xml(&written.bytes, RECORDSETS), "DataRecordSet"), "PrimaryKey").len(), 1);
    assert_eq!(read_ok(&written.bytes).0.data_sets.get(1).unwrap().link_count(), 3);
    // No `Rel`.
    let original = with_parts(&list_xml(&record_set("select * from `Costs$`", "", "")), "select * from `Costs$`", ROWSET);
    let (doc, _) = read_ok(&original);
    let set = doc.data_sets.get(1).unwrap();
    assert_eq!((set.read_only(), set.columns().len(), set.rows().len()), (Some(ReadOnly::NoRows), 3, 0));
}

#[test]
fn a_set_with_more_key_elements_than_a_key_has_columns_stays_held_as_bytes() {
    // 256 columns is the most a key has; an element that names no column counts too.
    let keys = "<PrimaryKey/>".repeat(257);
    let original = with_parts(&list_xml(&record_set("select * from `Costs$`", REL, &keys)), "select * from `Costs$`", ROWSET);
    let (doc, report) = read_ok(&original);
    assert!(doc.data_sets.get(1).is_none());
    assert!(report.warning_counts.contains_key("data_sets_unreadable"), "{:?}", report.warnings);
    assert!(doc.parts.iter().any(|p| &*p.name == RECORDSETS));
}

#[test]
fn e7_a_link_to_a_missing_row_or_shape_and_a_repeated_row_are_left_out_with_a_note() {
    let rowset = ROWSET.replace(r#"<z:row c0="2" ID="b"/>"#, r#"<z:row c0="1" ID="again"/>"#);
    let links = r#"<RowMap RowID="9" PageID="0" ShapeID="3"/><RowMap RowID="1" PageID="0" ShapeID="99"/><RowMap RowID="3" PageID="0" ShapeID="4"/>"#;
    let original = with_parts(&list_xml(&record_set("select * from `Costs$`", REL, links)), "select * from `Costs$`", &rowset);
    let (doc, report) = read_ok(&original);
    let set = doc.data_sets.get(1).unwrap();
    assert_eq!(set.rows().len(), 2);
    assert_eq!(set.row(1).unwrap().values[0].as_deref(), Some("a"), "the first row of a number is kept");
    assert_eq!(set.links().map(|l| (l.row, l.shape)).collect::<Vec<_>>(), [(3, 4)]);
    assert!(
        report.warning_counts.contains_key("data_link_dropped") && report.warning_counts.contains_key("data_row_dropped"),
        "{:?}",
        report.warnings
    );
    // Neither a key nor row order is read as row order.
    assert_eq!(set.key(), &Key::RowOrder);
}

#[test]
fn a_text_files_options_and_the_link_replace_rule_come_back_from_diacrafts_own_part() {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    let id = add_costs(&mut doc, key(&["ID"]));
    let source = Source {
        kind: SourceKind::Csv,
        path: "/home/a/data/costs.csv".into(),
        selection: None,
        named_range: false,
        headers: false,
        delimiter: Some(';'),
        encoding: Some("windows-1252".into()),
        columns_kept: Some(vec!["ID".into(), "Cost".into()]),
        rows_left_out: vec![vec!["3".into()]],
    };
    edit(&mut doc, id, |s| {
        s.set_source(Some(source.clone()));
        s.settings_mut().replace_links = LinkReplace::Always;
    });
    let written = save_into(&doc, &original);
    let connections = xml(&written.bytes, CONNECTIONS);
    let connection = one(&connections, "DataConnection");
    assert_eq!(connection.attr("FileName"), Some("/home/a/data/costs.csv"));
    let string = connection.attr("ConnectionString").unwrap();
    assert!(string.contains("Data Source=/home/a/data;") && string.contains("text;HDR=NO;FMT=Delimited"), "{string}");
    assert_eq!(connection.attr("Command"), Some("select * from `costs.csv`"));
    let (back, _) = read_ok(&written.bytes);
    let set = back.data_sets.get(1).unwrap();
    assert_eq!(set.source(), Some(&source));
    assert_eq!(set.settings().replace_links, LinkReplace::Always);
}

#[test]
fn removing_a_data_set_takes_its_rows_part_and_keeps_the_next_numbers() {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    add_costs(&mut doc, key(&["ID"]));
    let second = add_costs(&mut doc, key(&["ID"]));
    let both = save_into(&doc, &original);
    assert!(parts(&both.bytes).contains_key("/visio/data/recordset2.xml"));
    let (mut doc, _) = read_ok(&both.bytes);
    Arc::make_mut(&mut doc.data_sets).remove(second).unwrap();
    let one_left = save_into(&doc, &both.bytes);
    assert!(!parts(&one_left.bytes).contains_key("/visio/data/recordset2.xml"));
    assert_eq!(xml(&one_left.bytes, RECORDSETS).attr("NextID"), Some("3"));
    let (back, _) = read_ok(&one_left.bytes);
    assert_eq!((back.data_sets.len(), back.data_sets.next_id()), (1, 3));
}

#[test]
fn a_second_save_of_an_unchanged_drawing_changes_no_data_part() {
    let original = base().build();
    let (mut doc, _) = read_ok(&original);
    let id = add_costs(&mut doc, key(&["ID"]));
    link(&mut doc, id, 2, 5);
    let first = save_into(&doc, &original);
    // The engine saves the drawing it holds, which has none of what the file said of it, into the file it wrote.
    let second = write_with(&doc, Some(&OriginalBytes { bytes: &first.bytes, baseline: Some(&first.document) }), &options(false)).unwrap();
    for part in [CONNECTIONS, RECORDSETS, ROWS1] {
        assert_eq!(parts(&second.bytes)[part], parts(&first.bytes)[part], "{part}");
    }
}

// ------------------------------------------------------------------------------------------------------------ hostile files

/// `n` data sets that name one part of rows, whose text has a run of `blanks` spaces in it.
fn sets_of_one_rows_part(n: u32, blanks: usize) -> Vec<u8> {
    let one = record_set("select * from `Costs$`", REL, "");
    let sets: String = (1..=n).map(|id| one.replacen(r#"ID="1""#, &format!(r#"ID="{id}""#), 1)).collect();
    with_parts(&list_xml(&sets), "select * from `Costs$`", &ROWSET.replace("<rs:data>", &format!("<rs:data>{}", " ".repeat(blanks))))
}

/// A part of rows is parsed for each data set that names it, so every parse comes out of the read's total of XML bytes: a small file cannot ask for 64 parses of 64 MB.
#[test]
fn every_parse_of_a_part_of_rows_comes_out_of_the_reads_total_of_xml_bytes() {
    let file = sets_of_one_rows_part(12, 1 << 20);
    let (doc, report) = read_ok(&file);
    assert_eq!(doc.data_sets.len(), 12, "within the total, data sets may share a part: {:?}", report.warnings);

    let (doc, report) = read_with(&file, &Limits { max_xml_bytes: 6 << 20, ..Limits::default() });
    assert!(report.warning_counts.contains_key("data_sets_unreadable"), "{:?}", report.warnings);
    assert!(doc.data_sets.is_empty());
    assert!(
        [CONNECTIONS, RECORDSETS, ROWS1].iter().all(|name| doc.parts.iter().any(|p| &*p.name == *name)),
        "the parts are held as the bytes they are"
    );
    assert_eq!(doc.pages.len(), 1, "the drawing opens");
}

/// The relationships of the list of data sets are no reason to refuse a drawing: when they do not read, the data parts and they are held as the bytes they are, and a save keeps them.
#[test]
fn a_drawing_whose_list_of_data_sets_has_damaged_relationships_opens_and_keeps_its_data_parts() {
    let broken = b"<Relationships><not closed";
    let extra = Pkg::new()
        .part(CONNECTIONS, CT_CONNECTIONS, connections_xml("select * from `Costs$`"))
        .rel(DOCUMENT, "rId92", &format!("{VIS}connections"), "data/connections.xml")
        .part(RECORDSETS, CT_RECORDSETS, list_xml(&record_set("select * from `Costs$`", REL, LINKS)))
        .rel(DOCUMENT, "rId93", &format!("{VIS}recordsets"), "data/recordsets.xml")
        .part(ROWS1, CT_ROWS, ROWSET)
        .item(ZipItem::deflated("visio/data/_rels/recordsets.xml.rels", broken));
    let file = base().with(extra).build();
    let (doc, report) = read_with(&file, &Limits::default());
    for class in ["data_sets_unreadable", "rels_unreadable"] {
        assert_eq!(report.warning_count(class), 1, "{class}: {:?}", report.warnings);
    }
    assert!(doc.data_sets.is_empty());
    assert_eq!(doc.pages.iter().map(|p| p.shapes.len()).collect::<Vec<_>>(), [3], "the drawing opens whole");
    let (held, saved) = (parts(&file), parts(&save_into(&doc, &file).bytes));
    for name in [CONNECTIONS, RECORDSETS, ROWS1, "/visio/data/_rels/recordsets.xml.rels"] {
        assert!(doc.parts.iter().any(|p| &*p.name == name), "{name} is held");
        assert_eq!(saved.get(name), held.get(name), "{name} is saved as it was");
    }
}

/// The relationship of a data set's rows leads wherever a file says. A part that is something else's (a page, the document, its relationships) is not the data set's to write or to take out.
#[test]
fn a_data_set_whose_rows_are_a_part_of_something_else_takes_nothing_from_it() {
    for target in ["../pages/page1.xml", "../document.xml", "../_rels/document.xml.rels"] {
        let extra = Pkg::new()
            .part(CONNECTIONS, CT_CONNECTIONS, connections_xml("select * from `Costs$`"))
            .rel(DOCUMENT, "rId92", &format!("{VIS}connections"), "data/connections.xml")
            .part(RECORDSETS, CT_RECORDSETS, list_xml(&record_set("select * from `Costs$`", REL, "")))
            .rel(DOCUMENT, "rId93", &format!("{VIS}recordsets"), "data/recordsets.xml")
            .rel(RECORDSETS, "rId1", &format!("{VIS}recordset"), target);
        let file = base().with(extra).build();
        let (mut doc, report) = read_ok(&file);
        // A person removes the data set, when the drawing has one, and saves.
        Arc::make_mut(&mut doc.data_sets).remove(1);
        let written = save_into(&doc, &file);
        let (back, _) = read_ok(&written.bytes);
        assert_eq!(back.pages.iter().map(|p| p.shapes.len()).collect::<Vec<_>>(), [3], "{target}: the page is whole");
        assert!(report.warning_counts.contains_key("data_sets_unreadable"), "{target}: {:?}", report.warnings);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// Any text a file can hold comes back through the rows part: headings that are no XML name, blanks, tabs and quotes.
    #[test]
    fn any_rows_come_back_through_the_rows_part(
        headings in proptest::collection::hash_set("[A-Za-z0-9_ <>&\"'.-]{1,8}", 1..5),
        rows in proptest::collection::vec(proptest::collection::vec(proptest::option::of("[ -~\t\n\u{e9}\u{4e2d}]{0,12}"), 4), 0..6),
    ) {
        let headings: Vec<String> = headings.into_iter().collect();
        let original = base().build();
        let (mut doc, _) = read_ok(&original);
        let columns = headings.iter().enumerate().map(|(at, h)| Column::new(h.as_str(), format!("_VisDM_{at}"))).collect::<Vec<_>>();
        let values: Vec<Vec<Option<Box<str>>>> =
            rows.iter().map(|r| r.iter().take(headings.len()).map(|v| v.as_deref().map(Box::from)).collect()).collect();
        let new = NewDataSet { name: "n".to_owned(), source: Some(workbook("a.xlsx", "S")), columns, rows: values.clone(), key: Key::RowOrder, time_refreshed: None };
        Arc::make_mut(&mut doc.data_sets).add(new).unwrap();
        let written = save_into(&doc, &original);
        let (back, _) = read_ok(&written.bytes);
        let set = back.data_sets.get(1).unwrap();
        prop_assert_eq!(set.read_only(), None);
        prop_assert_eq!(set.columns().iter().map(|c| c.identity.to_string()).collect::<Vec<_>>(), headings);
        prop_assert_eq!(set.rows().iter().map(|r| r.values.to_vec()).collect::<Vec<_>>(), values);
    }
}
