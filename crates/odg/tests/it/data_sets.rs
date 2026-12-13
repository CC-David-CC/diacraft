//! FEAT.LINKDATA.VSDX: an `.odg` has no place for data sets, so DiaCraft's document file carries them whole and a read gives them back.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, Key, NewDataSet};
use diacraft_odg::{Limits, WriteOptions, read};

use crate::model_write::{blank, save};

#[test]
fn the_data_sets_ride_in_the_odg_and_come_back_exactly() {
    let mut doc = blank(1);
    let page = doc.pages.get(0).unwrap().id;
    let sets = Arc::make_mut(&mut doc.data_sets);
    let new = NewDataSet {
        name: "costs".to_owned(),
        columns: vec![Column::new("ID", "_VisDM_ID"), Column::new("Cost", "_VisDM_Cost")],
        rows: vec![vec![Some(Box::from("1")), Some(Box::from("12.5"))], vec![Some(Box::from("2")), None]],
        key: Key::Columns(vec![Arc::from("ID")]),
        ..NewDataSet::default()
    };
    let id = sets.add(new).unwrap();
    sets.get_mut(id).unwrap().link(2, page, 1).unwrap();
    let written = save(&doc, &WriteOptions::default()).unwrap();
    let (back, _) = read(&written.bytes, &Limits::default()).unwrap_or_else(|e| panic!("the file did not read: {e}"));
    assert_eq!(back.data_sets, doc.data_sets);
}
