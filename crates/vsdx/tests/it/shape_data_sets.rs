//! The shape data sets of a VSDX file, which a solution part named `CustomPropertySets` holds:
//! read into the drawing's sets, written back by the splice writer, the model writer and for a
//! new drawing, and the parts the reader leaves as the bytes they are. The vectors are. Every input is built in code.

use std::sync::Arc;

use diacraft_doc::{Document, SET_CELLS, SetField, ShapeDataSet, ShapeDataSets};
use diacraft_testkit::package::{CT_SOLUTION, CT_SOLUTIONS, DIR, NS_2012, NS_R, PageSpec, Pkg, VIS, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};
use proptest::prelude::*;

use crate::model_writer::{DOC, PAGE1, package, parts, text_of};
use crate::read_ok;

/// The solutions index of a drawing.
fn index_name() -> String {
    format!("{DIR}/solutions/solutions.xml")
}

/// The solution part numbered `n`.
fn solution(n: usize) -> String {
    format!("{DIR}/solutions/solution{n}.xml")
}

/// The document sheet's `User.CPMState`, as the files that hold sets have it.
const STATE: &str =
    r#"<Section N="User"><Row N="CPMState"><Cell N="Value" V="abcdefghij0123456789" U="STR"/><Cell N="Prompt" V="" U="STR"/></Row></Section>"#;

/// The ten children of a field with these values, in the order.
fn cells(label: &str, kind: &str, lang: &str) -> String {
    format!(
        r#"<Label result="{label}"/><Prompt result=""/><Type result="{kind}"/><Format result=""/><Value result=""/><SortKey result=""/><Invisible result="0"/><Ask result="0"/><LangID result="{lang}"/><Calendar result=""/>"#
    )
}

/// The set `Asset`: a string field `Owner` in Russian, as the files hold a language, and nothing else. The attribute `extra` before the name is one the model has no field for.
fn asset_set() -> String {
    format!(r#"<Set extra="kept" name="Asset"><CustProp rowname="Owner">{}</CustProp></Set>"#, cells("Owner", "", "1049"))
}

/// A part as the files hold it: the set `Asset` and a change log whose `New_Items` names it.
fn part_xml(sets: &str, extra: &str) -> String {
    format!(
        r#"<SolutionXML Name="CustomPropertySets"><Custom_Property_Sets Version="11.0"><Set_Defns>{sets}</Set_Defns><Change_Log><New_Items><Item name="Asset"/></New_Items><Modified_Items/><Deleted_Items/><Renamed_Items/></Change_Log></Custom_Property_Sets>{extra}</SolutionXML>"#
    )
}

/// A drawing that holds one solution, the sets part, as the files do.
fn drawing_with(xml: &str) -> Vec<u8> {
    VsdxBuilder::new().document_sheet(STATE).page(PageSpec::new(1, "P")).solution("CustomPropertySets", xml).build()
}

fn drawing() -> Vec<u8> {
    drawing_with(&part_xml(&asset_set(), ""))
}

/// A drawing whose index holds the solutions of `rows` (`(name, part XML)`), in order, with the parts `solution1.xml`, `solution2.xml`, ...
fn drawing_with_solutions(rows: &[(&str, &str)]) -> Vec<u8> {
    let index: String =
        rows.iter().enumerate().map(|(i, (name, _))| format!(r#"<Solution Name="{name}"><Rel r:id="rId{}"/></Solution>"#, i + 1)).collect();
    let index = format!(r#"<Solutions xmlns="{NS_2012}" xmlns:r="{NS_R}">{index}</Solutions>"#);
    let mut extra = Pkg::new().part(&index_name(), CT_SOLUTIONS, index).rel(DOC, "rId90", &format!("{VIS}solutions"), "solutions/solutions.xml");
    for (i, (_, xml)) in rows.iter().enumerate() {
        let n = i + 1;
        extra = extra.part(&solution(n), CT_SOLUTION, *xml).rel(
            &index_name(),
            &format!("rId{n}"),
            &format!("{VIS}solution"),
            &format!("solution{n}.xml"),
        );
    }
    VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build()
}

const ACME: &str = r#"<SolutionXML Name="Acme"><a:x xmlns:a="urn:acme" k="v"/></SolutionXML>"#;

fn options() -> WriteOptions {
    WriteOptions { now: Some(1_700_000_000), ..WriteOptions::default() }
}

fn splice(doc: &Document, original: &[u8], baseline: &Document) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &options()).unwrap_or_else(|e| panic!("{e}"))
}

fn model(doc: &Document) -> Written {
    write_with(doc, None, &options()).unwrap_or_else(|e| panic!("{e}"))
}

/// The parts of `bytes` that are a sets part, by what their text says.
fn sets_parts(bytes: &[u8]) -> Vec<(String, String)> {
    parts(bytes)
        .into_iter()
        .filter_map(|(name, data)| String::from_utf8(data).ok().map(|text| (name, text)))
        .filter(|(_, text)| text.contains(r#"<SolutionXML Name="CustomPropertySets""#))
        .collect()
}

/// The one sets part of `bytes`.
fn sets_part(bytes: &[u8]) -> (String, String) {
    let mut found = sets_parts(bytes);
    assert_eq!(found.len(), 1, "one sets part: {found:?}");
    found.remove(0)
}

fn field(row: &str, kind: &str, lang: &str) -> SetField {
    SetField::new(row, |cell| match cell {
        "Label" => row.to_owned(),
        "Type" => kind.to_owned(),
        "Invisible" | "Ask" => "0".to_owned(),
        "LangID" => lang.to_owned(),
        _ => String::new(),
    })
}

fn set(name: &str, fields: Vec<SetField>) -> ShapeDataSet {
    ShapeDataSet { name: Arc::from(name), fields, ..ShapeDataSet::default() }
}

/// A drawing's sets: `Asset` with a string field `Owner` and a number field `Cost` in English.
fn asset_model() -> ShapeDataSets {
    let mut sets = ShapeDataSets::default();
    sets.add(set("Asset", vec![field("Owner", "", ""), field("Cost", "2", "1033")])).unwrap();
    sets
}

fn add_set(doc: &mut Document, name: &str) {
    Arc::make_mut(&mut doc.shape_data_sets).add(set(name, vec![field("Flow", "2", "1033")])).unwrap();
}

fn names(doc: &Document) -> Vec<&str> {
    doc.shape_data_sets.sets.iter().map(|s| &*s.name).collect()
}

/// The names in the change log's `New_Items`.
fn new_items(doc: &Document) -> Vec<&str> {
    let log = doc.shape_data_sets.log.as_ref().unwrap();
    log.lists.iter().find(|l| &*l.name == "New_Items").unwrap().items.iter().map(|i| &*i.name).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------ writing a new drawing

#[test]
fn a_drawing_with_a_set_is_saved_as_one_solution_part_in_the_form_the_files_hold() {
    let mut doc = Document::new_blank();
    doc.shape_data_sets = Arc::new(asset_model());
    let written = model(&doc);
    let (name, text) = sets_part(&written.bytes);
    assert!(text.starts_with("<SolutionXML"), "a solution part has no XML declaration: {text}");
    assert!(text.contains(r#"<Custom_Property_Sets Version="11.0">"#), "{text}");
    assert!(text.contains(r#"<Set name="Asset">"#), "{text}");
    assert_eq!(text.matches("<CustProp ").count(), 2, "{text}");
    let owner = text.find(r#"<CustProp rowname="Owner">"#).unwrap();
    let cost = text.find(r#"<CustProp rowname="Cost">"#).unwrap();
    assert!(owner < cost);
    // Each field has the ten children, in order; the string's `Type` is empty and the number's is 2; the language is a number.
    for block in [&text[owner..cost], &text[cost..]] {
        let mut at = 0;
        for cell in SET_CELLS {
            let found = block[at..].find(&format!("<{cell} result=")).unwrap_or_else(|| panic!("no {cell} in {block}"));
            at += found;
        }
    }
    assert!(text[owner..cost].contains(r#"<Type result=""/>"#), "{text}");
    assert!(text[cost..].contains(r#"<Type result="2"/>"#), "{text}");
    assert!(text[cost..].contains(r#"<LangID result="1033"/>"#), "{text}");
    assert!(!text.contains("en-US"), "{text}");
    // The index has the row, the part its type, and the index the relationship to it (the form).
    let index = text_of(&written.bytes, &index_name());
    assert!(index.contains(r#"<Solution Name="CustomPropertySets">"#), "{index}");
    let pkg = package(&written.bytes);
    assert_eq!(pkg.content_type(&name), Some(CT_SOLUTION));
    assert_eq!(pkg.content_type(&index_name()), Some(CT_SOLUTIONS));
    assert!(pkg.rels(&index_name()).unwrap().items.iter().any(|r| r.ty == format!("{VIS}solution") && r.target.as_deref() == Some(name.as_str())));
    // And it reads back as the drawing had it.
    let (back, report) = read_ok(&written.bytes);
    assert_eq!(back.shape_data_sets, doc.shape_data_sets);
    assert_eq!(report.warning_count("shape_data_sets_unreadable"), 0);
    // No `User.CPMState` is written into a drawing that had none.
    assert!(!text_of(&written.bytes, DOC).contains("CPMState"));
}

#[test]
fn a_drawing_with_no_set_writes_no_part_and_no_state() {
    let written = model(&Document::new_blank());
    assert!(sets_parts(&written.bytes).is_empty());
    assert!(!text_of(&written.bytes, DOC).contains("CPMState"));
}

#[test]
fn the_drawing_written_again_from_what_was_read_has_the_same_part() {
    let mut doc = Document::new_blank();
    doc.shape_data_sets = Arc::new(asset_model());
    let first = model(&doc);
    let (back, _) = read_ok(&first.bytes);
    let second = model(&back);
    assert_eq!(sets_part(&second.bytes).1, sets_part(&first.bytes).1);
}

// ------------------------------------------------------------------------------------------------------------------------------ reading

#[test]
fn the_sets_of_a_file_are_read_and_the_part_is_the_models_and_not_a_held_part() {
    let (doc, report) = read_ok(&drawing());
    assert_eq!(names(&doc), ["Asset"]);
    let field = &doc.shape_data_sets.sets[0].fields[0];
    assert_eq!((&*field.row, field.cell("Label"), field.cell("LangID"), field.cell("Type")), ("Owner", "Owner", "1049", ""));
    assert_eq!(doc.shape_data_sets.version.as_deref(), Some("11.0"));
    assert_eq!(new_items(&doc), ["Asset"]);
    assert!(
        doc.parts.iter().all(|p| *p.name != *solution(1) && *p.name != *index_name()),
        "the part and its index are the model's now: {:?}",
        doc.parts
    );
    assert_eq!(report.warning_count("shape_data_sets_unreadable"), 0);
}

#[test]
fn another_programs_solution_beside_the_sets_keeps_its_bytes_and_its_row() {
    let original = drawing_with_solutions(&[("Acme", ACME), ("CustomPropertySets", &part_xml(&asset_set(), ""))]);
    let (doc, _) = read_ok(&original);
    assert_eq!(names(&doc), ["Asset"]);
    let held = doc.parts.iter().find(|p| *p.name == *solution(1)).unwrap();
    assert_eq!(&*held.bytes, ACME.as_bytes());
    // The index is held, since another program has a solution in it, and the sets part is the model's.
    assert!(doc.parts.iter().any(|p| *p.name == *index_name()));
    assert!(doc.parts.iter().all(|p| *p.name != *solution(2)));
    for (what, written) in [("splice", splice(&doc, &original, &doc)), ("model", model(&doc))] {
        assert_eq!(parts(&written.bytes)[solution(1).as_str()], ACME.as_bytes(), "{what}");
        let (back, _) = read_ok(&written.bytes);
        assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{what}");
        assert!(text_of(&written.bytes, &index_name()).contains(r#"Name="Acme""#), "{what}");
    }
}

#[test]
fn a_part_that_holds_more_than_the_sets_is_held_as_bytes_beside_them_and_keeps_the_rest_when_edited() {
    let original = drawing_with(&part_xml(&asset_set(), r#"<o:Other xmlns:o="urn:o" k="1"/>"#));
    let (base, _) = read_ok(&original);
    assert_eq!(names(&base), ["Asset"]);
    assert!(base.parts.iter().any(|p| *p.name == *solution(1)), "held as bytes too");
    // Unchanged, both writers give the part back as the file had it.
    assert_eq!(parts(&splice(&base, &original, &base).bytes)[solution(1).as_str()], parts(&original)[solution(1).as_str()]);
    assert_eq!(sets_part(&model(&base).bytes).1.as_bytes(), parts(&original)[solution(1).as_str()]);
    let mut doc = base.clone();
    add_set(&mut doc, "Pump");
    for (what, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
        let (name, text) = sets_part(&written.bytes);
        assert!(text.contains(r#"<o:Other xmlns:o="urn:o" k="1"/>"#), "{what}: {name}: {text}");
        let (back, _) = read_ok(&written.bytes);
        assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{what}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ saving into a file

#[test]
fn a_save_that_changes_no_set_keeps_the_part_and_the_index_byte_for_byte() {
    let original = drawing();
    let (doc, _) = read_ok(&original);
    let saved = splice(&doc, &original, &doc);
    for name in [solution(1), index_name()] {
        assert_eq!(parts(&saved.bytes)[&name], parts(&original)[&name], "{name}");
    }
    assert!(text_of(&saved.bytes, DOC).contains("CPMState"));
}

/// The state and the log are kept as read, and a set added puts an `Item` in `New_Items`.
#[test]
fn a_set_added_to_a_file_joins_the_log_and_leaves_the_other_set_as_it_was() {
    let original = drawing();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    add_set(&mut doc, "Pump");
    let saved = splice(&doc, &original, &base);
    let (name, text) = sets_part(&saved.bytes);
    assert_eq!(name, solution(1), "the part the file had is the one written");
    assert!(text.contains(&asset_set()), "the set that did not change is as the file had it: {text}");
    let (back, _) = read_ok(&saved.bytes);
    assert_eq!(back.shape_data_sets, doc.shape_data_sets);
    assert_eq!(new_items(&back), ["Asset", "Pump"]);
    assert_eq!(back.sheet, base.sheet, "the state cell is kept as read");
    assert_eq!(parts(&saved.bytes)[PAGE1], parts(&original)[PAGE1]);
    // The next save, from the baseline the save gave, writes nothing new.
    let again = splice(&doc, &saved.bytes, &saved.document);
    assert_eq!(parts(&again.bytes)[solution(1).as_str()], parts(&saved.bytes)[solution(1).as_str()]);
}

#[test]
fn a_set_renamed_and_redefined_is_written_in_the_form_of_the_files() {
    let original = drawing();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    let mut changed = (*sets.sets[0]).clone();
    changed.name = Arc::from("Equipment");
    changed.fields.push(field("Cost", "2", "1033"));
    sets.sets[0] = Arc::new(changed);
    let saved = splice(&doc, &original, &base);
    let (_, text) = sets_part(&saved.bytes);
    assert!(text.contains(r#"name="Equipment""#), "{text}");
    assert!(text.contains(r#"<CustProp rowname="Cost">"#), "{text}");
    let (back, _) = read_ok(&saved.bytes);
    assert_eq!(back.shape_data_sets, doc.shape_data_sets);
}

#[test]
fn the_last_set_deleted_leaves_an_empty_list_in_the_part() {
    let original = drawing();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    Arc::make_mut(&mut doc.shape_data_sets).sets.clear();
    for (what, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
        let (_, text) = sets_part(&written.bytes);
        assert!(text.contains("<Set_Defns/>") || text.contains("<Set_Defns></Set_Defns>"), "{what}: {text}");
        let (back, _) = read_ok(&written.bytes);
        assert!(back.shape_data_sets.sets.is_empty() && !back.shape_data_sets.is_empty(), "{what}");
        assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{what}");
    }
}

#[test]
fn a_file_that_gains_its_first_set_gets_the_part_its_row_and_its_relationship_beside_what_it_has() {
    let none = VsdxBuilder::new().page(PageSpec::new(1, "P")).build();
    let acme = drawing_with_solutions(&[("Acme", ACME)]);
    let ours = VsdxBuilder::new()
        .page(PageSpec::new(1, "P"))
        .solution(
            "DiaCraft",
            r#"<SolutionXML Name="DiaCraft"><dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:snap alignment_box="1"/></dc:Data></SolutionXML>"#,
        )
        .build();
    for (what, original) in [("no index", none), ("another solution", acme), ("DiaCraft's own", ours)] {
        let (base, _) = read_ok(&original);
        let mut doc = base.clone();
        doc.shape_data_sets = Arc::new(asset_model());
        for (how, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
            let (name, _) = sets_part(&written.bytes);
            assert_eq!(package(&written.bytes).content_type(&name), Some(CT_SOLUTION), "{what}, {how}");
            let (back, report) = read_ok(&written.bytes);
            assert_eq!(back.shape_data_sets, doc.shape_data_sets, "{what}, {how}");
            assert_eq!(back.diacraft, doc.diacraft, "{what}, {how}");
            assert_eq!(report.warning_count("shape_data_sets_unreadable"), 0, "{what}, {how}");
            if what == "another solution" {
                assert_eq!(parts(&written.bytes)[solution(1).as_str()], ACME.as_bytes(), "{how}");
            }
        }
    }
}

#[test]
fn the_settings_of_diacraft_and_the_sets_are_saved_in_one_index() {
    let original = VsdxBuilder::new().page(PageSpec::new(1, "P")).build();
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    assert!(doc.set_diacraft_child("snap", Some(&[("glue", "1")])));
    doc.shape_data_sets = Arc::new(asset_model());
    // Both solution parts are the model's, so neither is held. So is the index the model writer makes. The index the splice save
    // makes has `xml:space` on its root, as the one it makes for DiaCraft's own settings alone, and is held.
    let new_index = format!("{DIR}/solutions/solutions.xml");
    for (written, held) in [(splice(&doc, &original, &base), vec![new_index.as_str()]), (model(&doc), vec![])] {
        let index = text_of(&written.bytes, &index_name());
        assert!(index.contains(r#"Name="DiaCraft""#) && index.contains(r#"Name="CustomPropertySets""#), "{index}");
        let (back, _) = read_ok(&written.bytes);
        assert_eq!((&back.shape_data_sets, &back.diacraft), (&doc.shape_data_sets, &doc.diacraft));
        let solutions: Vec<&str> = back.parts.iter().map(|p| &*p.name).filter(|n| n.starts_with(&format!("{DIR}/solutions/"))).collect();
        assert_eq!(solutions, held);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ parts the model cannot hold

/// A set list one past the cap of a drawing.
fn too_many_sets() -> String {
    let sets: String = (0..=diacraft_doc::MAX_SHAPE_DATA_SETS).map(|i| format!(r#"<Set name="s{i}"/>"#)).collect();
    part_xml(&sets, "")
}

#[test]
fn a_part_the_model_cannot_hold_stays_a_part_held_as_bytes_and_is_said() {
    for (what, xml) in [
        ("another root", r#"<Other Name="CustomPropertySets"/>"#.to_owned()),
        ("another name", r#"<SolutionXML Name="Other"><Custom_Property_Sets Version="11.0"/></SolutionXML>"#.to_owned()),
        ("no element", r#"<SolutionXML Name="CustomPropertySets"><Something/></SolutionXML>"#.to_owned()),
        ("not XML", r#"<SolutionXML Name="CustomPropertySets"><Custom_Property_Sets>"#.to_owned()),
        ("past a cap", too_many_sets()),
    ] {
        let original = drawing_with(&xml);
        let (base, report) = read_ok(&original);
        assert!(base.shape_data_sets.is_empty(), "{what}");
        let held = base.parts.iter().find(|p| *p.name == *solution(1)).unwrap_or_else(|| panic!("{what}: held as bytes"));
        assert_eq!(&*held.bytes, xml.as_bytes(), "{what}");
        assert_eq!(report.warning_count("shape_data_sets_unreadable"), 1, "{what}: {:?}", report.warnings);
        // A save that changes no set keeps it byte for byte.
        assert_eq!(parts(&splice(&base, &original, &base).bytes)[solution(1).as_str()], xml.as_bytes(), "{what}");
        assert_eq!(parts(&model(&base).bytes)[solution(1).as_str()], xml.as_bytes(), "{what}");
        // A set made in a drawing whose part was not read is not written over what the file holds, and the save says so.
        let mut doc = base.clone();
        doc.shape_data_sets = Arc::new(asset_model());
        for (how, written) in [("splice", splice(&doc, &original, &base)), ("model", model(&doc))] {
            assert_eq!(parts(&written.bytes)[solution(1).as_str()], xml.as_bytes(), "{what}, {how}");
            assert!(written.warnings.iter().any(|w| w.contains("shape data sets were not saved")), "{what}, {how}: {:?}", written.warnings);
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ hostile parts

/// What changes what a reader of XML sees.
const SNIPPETS: &[&str] = &[
    "<",
    ">",
    "</",
    "/>",
    "&",
    "&#0;",
    "\"",
    "<![CDATA[",
    "]]>",
    "<!--",
    "-->",
    "<?x?>",
    "<!DOCTYPE x>",
    "xmlns=\"urn:z\"",
    "<Set name=\"Asset\">",
    "</Set>",
    "<Set_Defns>",
    "</Set_Defns>",
    "<Change_Log/>",
    "<Custom_Property_Sets>",
    "<CustProp rowname=\"x\"/>",
    "<Item name=\"x\"/>",
    "result=\"1\"",
    "name=\"x\"",
];

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    /// The part reader on a part with any text put anywhere in it: the file opens or is refused, never panics, and what it reads is written back as it was read.
    #[test]
    fn a_sets_part_that_was_changed_anywhere_is_read_or_held_and_never_lost(
        at in any::<prop::sample::Index>(),
        cut in 0usize..40,
        put in prop::collection::vec(prop::sample::select(SNIPPETS), 0..4),
    ) {
        let mut xml = part_xml(&asset_set(), r#"<x k="1"/>"#).into_bytes();
        let at = at.index(xml.len() + 1);
        let cut = cut.min(xml.len() - at);
        xml.splice(at..at + cut, put.concat().into_bytes());
        let Ok(text) = String::from_utf8(xml) else { return Ok(()) };
        let original = drawing_with(&text);
        let Ok((doc, _)) = diacraft_vsdx::read(&original, &diacraft_vsdx::Limits::default()) else { return Ok(()) };
        prop_assert!(doc.check_limits().is_ok());
        let spliced = parts(&splice(&doc, &original, &doc).bytes);
        prop_assert_eq!(spliced.get(&solution(1)).map(Vec::as_slice), Some(text.as_bytes()), "an unchanged save keeps the part");
        let written = model(&doc);
        let (back, _) = read_ok(&written.bytes);
        prop_assert_eq!(&back.shape_data_sets, &doc.shape_data_sets);
    }
}
