//! `cargo fuzz run vsdx_rowset`: the bytes are the rows part of a data set, an ADO persisted rowset, read as the package reader reads one.
//!
//! A read gives a rowset or none, and the properties are:
//!
//! * **no panic**;
//! * **the model's caps hold**: no more columns and no more rows than a data set has;
//! * **every value is a column's**: its place is that of one of the headings, so a row never lists more values than the bytes could hold attributes for;
//! * the same bytes read twice give the same rowset.
#![no_main]

use diacraft_doc::data_sets::{MAX_DATA_COLUMNS, MAX_DATA_ROWS};
use diacraft_vsdx::rowset_of_bytes;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some(rowset) = rowset_of_bytes(data) else { return };
    assert!(rowset.headings.len() <= MAX_DATA_COLUMNS, "{} columns", rowset.headings.len());
    assert!(rowset.rows.len() <= MAX_DATA_ROWS, "{} rows", rowset.rows.len());
    for row in &rowset.rows {
        assert!(row.values.iter().all(|(place, _)| *place < rowset.headings.len()), "a value of no column");
    }
    assert_eq!(rowset_of_bytes(data).as_ref(), Some(&rowset), "reading twice gave two rowsets");
});
