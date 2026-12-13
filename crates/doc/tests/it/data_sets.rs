//! The data sets of the model, part A: ids, names, keys, links and caps.

use std::sync::Arc;

use diacraft_doc::data_sets::{
    Column, ColumnType, DataSet, DataSetError, DataSetParts, DataSets, Key, KeyValue, Link, MAX_DATA_COLUMNS, MAX_DATA_ROWS, MAX_ROW_LINKS,
    NewDataSet, Row, Settings, WindowState,
};

fn cells(texts: &[&str]) -> Vec<Option<Box<str>>> {
    texts.iter().map(|t| (!t.is_empty()).then(|| Box::from(*t))).collect()
}

fn people(name: &str) -> NewDataSet {
    NewDataSet {
        name: name.to_owned(),
        columns: vec![Column::new("ID", "_VisDM_ID").of_type(ColumnType::Number), Column::new("Name", "_VisDM_Name")],
        rows: vec![cells(&["1", "Ann"]), cells(&["2", "Bo"])],
        key: Key::Columns(vec![Arc::from("ID")]),
        ..NewDataSet::default()
    }
}

fn parts(rows: Vec<Row>, links: Vec<Link>) -> DataSetParts {
    DataSetParts {
        id: 4,
        name: Arc::from("read"),
        columns: vec![Column::new("A", "_VisDM_A")],
        rows,
        links,
        settings: Settings::default(),
        ..DataSetParts::default()
    }
}

fn row(id: u32, value: &str) -> Row {
    Row { id, values: cells(&[value]).into_boxed_slice() }
}

#[test]
fn ids_are_never_given_again() {
    let mut sets = DataSets::default();
    assert_eq!((sets.next_id(), sets.add(people("people")), sets.add(people("people"))), (1, Ok(1), Ok(2)));
    sets.remove(2).unwrap();
    assert_eq!(sets.add(people("People")), Ok(3));
    assert_eq!(sets.get(3).unwrap().name(), "People (2)", "names are compared ignoring case");
    assert_eq!(sets.add(people("people")), Ok(4));
    assert_eq!(sets.get(4).unwrap().name(), "people (3)");
    let set = sets.get_mut(1).unwrap();
    assert_eq!(set.next_row_id(), 3);
    let (gone, shapes) = set.remove_row(2).unwrap();
    assert_eq!((gone.id, shapes), (2, Vec::new()));
    assert_eq!(set.add_row(cells(&["3", "Cy"])), Ok(3), "2 is not given again");
}

#[test]
fn a_file_cannot_bring_ids_that_would_be_given_again() {
    let set = DataSet::new(DataSetParts { next_row_id: 2, ..parts(vec![row(7, "x")], Vec::new()) }).unwrap();
    assert_eq!(set.next_row_id(), 8, "past every row");
    let sets = DataSets::from_parts(vec![set], 1, WindowState::default()).unwrap();
    assert_eq!(sets.next_id(), 5, "past every set");
}

#[test]
fn a_file_is_held_to_the_models_rules() {
    let refused = |p: DataSetParts| DataSet::new(p).unwrap_err();
    assert_eq!(refused(parts(vec![row(1, "a"), row(1, "b")], Vec::new())), DataSetError::DuplicateRow { row: 1 });
    let link = |row, shape| Link { row, page: 1, shape };
    assert_eq!(refused(parts(vec![row(1, "a")], vec![link(2, 5)])), DataSetError::NoSuchRow { set: 4, row: 2 });
    // A shape links to one row of a data set.
    assert_eq!(refused(parts(vec![row(1, "a"), row(2, "b")], vec![link(1, 5), link(2, 5)])), DataSetError::DuplicateLink);
    let short = Row { id: 1, values: Box::new([]) };
    assert_eq!(refused(parts(vec![short], Vec::new())), DataSetError::WrongValueCount);
    let two = DataSetParts { columns: vec![Column::new("A", "x"), Column::new("B", "x")], ..parts(Vec::new(), Vec::new()) };
    assert!(matches!(refused(two), DataSetError::DuplicateColumn(_)));
    let keyed = DataSetParts { key: Key::Columns(vec![Arc::from("Z")]), ..parts(Vec::new(), Vec::new()) };
    assert!(matches!(refused(keyed), DataSetError::NoSuchColumn { .. }));
}

#[test]
fn a_row_links_to_many_shapes_and_a_shape_to_one_row() {
    let mut sets = DataSets::default();
    let id = sets.add(people("people")).unwrap();
    let set = sets.get_mut(id).unwrap();
    assert_eq!(set.link(1, 1, 10), Ok(None));
    assert_eq!(set.link(1, 1, 11), Ok(None));
    assert_eq!(set.link(2, 1, 10), Ok(Some(1)), "the shape's other row gives way");
    assert_eq!((set.shapes_of_row(1), set.shapes_of_row(2)), (vec![(1, 11)], vec![(1, 10)]));
    assert_eq!(set.linked_row_count(), 2);
    assert_eq!(set.unlink(1, 11), Some(1));
    assert_eq!(set.unlink(1, 11), None);
    assert_eq!(set.link(9, 1, 12), Err(DataSetError::NoSuchRow { set: id, row: 9 }));
    let (_, shapes) = set.remove_row(2).unwrap();
    assert_eq!(shapes, [(1, 10)], "a row takes its links with it");
    assert_eq!(set.link_count(), 0);
}

#[test]
fn keys_compare_text_with_case_and_numbers_as_numbers() {
    let mut sets = DataSets::default();
    let id = sets.add(people("people")).unwrap();
    let set = sets.get_mut(id).unwrap();
    let key = |set: &DataSet, texts: &[&str]| set.key_values(&cells(texts)).unwrap();
    assert_eq!(key(set, &["1", "Ann"]), key(set, &["1.0", "Bo"]), "only the key column counts, as a number");
    assert_eq!(key(set, &["0", "a"]), key(set, &["-0", "a"]));
    assert_ne!(key(set, &["1", "a"]), key(set, &["2", "a"]));
    assert_eq!(key(set, &["", "a"]), [KeyValue::Blank]);
    set.set_key(Key::Columns(vec![Arc::from("ID"), Arc::from("Name")])).unwrap();
    assert_ne!(key(set, &["1", "Ann"]), key(set, &["1", "ann"]), "text with case");
    set.set_key(Key::RowOrder).unwrap();
    assert_eq!(set.key_values(&cells(&["1", "Ann"])), None);
}

#[test]
fn the_caps_hold_and_a_refusal_changes_nothing() {
    let mut sets = DataSets::default();
    let wide = NewDataSet {
        columns: (0..=MAX_DATA_COLUMNS).map(|n| Column::new(format!("c{n}"), format!("f{n}"))).collect(),
        rows: Vec::new(),
        key: Key::RowOrder,
        ..people("wide")
    };
    assert_eq!(sets.add(wide), Err(DataSetError::TooManyColumns));
    let long = NewDataSet { rows: vec![cells(&["1", "a"]); MAX_DATA_ROWS + 1], ..people("long") };
    assert_eq!(sets.add(long), Err(DataSetError::TooManyRows));
    assert!(sets.is_empty() && sets.next_id() == 1);
    let id = sets.add(NewDataSet { rows: vec![cells(&["1", "a"]); MAX_DATA_ROWS], ..people("full") }).unwrap();
    let set = sets.get_mut(id).unwrap();
    assert_eq!(set.add_row(cells(&["2", "b"])), Err(DataSetError::TooManyRows));
    for shape in 0..MAX_ROW_LINKS {
        set.link(1, 1, u32::try_from(shape).unwrap()).unwrap();
    }
    assert_eq!(set.link(1, 2, 1), Err(DataSetError::TooManyLinks));
    assert_eq!(set.link_count(), MAX_ROW_LINKS);
}

#[test]
fn the_window_state_names_only_the_sets_that_are_there() {
    let mut sets = DataSets::default();
    let (a, b, c) = (sets.add(people("a")).unwrap(), sets.add(people("b")).unwrap(), sets.add(people("c")).unwrap());
    sets.set_window(WindowState { order: vec![c, 9, a], active: Some(9), ..WindowState::default() });
    assert_eq!(sets.tab_order(), [c, a, b]);
    assert_eq!(sets.active(), None);
    sets.set_window(WindowState { active: Some(b), ..sets.window().clone() });
    assert_eq!(sets.active(), Some(b));
    // The last tab removed leaves the one to its left in front, and a tab removed leaves the one to its right.
    sets.remove(b).unwrap();
    assert_eq!((sets.active(), sets.tab_order()), (Some(a), vec![c, a]));
    sets.set_window(WindowState { active: Some(c), ..sets.window().clone() });
    sets.remove(c).unwrap();
    assert_eq!((sets.active(), sets.tab_order()), (Some(a), vec![a]));
    sets.remove(a).unwrap();
    assert_eq!(sets.active(), None);
}
