//! The validation part of a VSDX package: read into the
//! model, written by the splice writer, the model writer and for a new drawing, and the hostile parts the reader leaves as the bytes they are.

use std::sync::Arc;

use diacraft_doc::{Document, Issue, PartRole, Properties, Rule, RuleSet};
use diacraft_testkit::package::{NS_2012, PageSpec, Pkg, VIS, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, read, write_with};

use crate::read_ok;

const DOC: &str = "/visio/document.xml";
const VALIDATION: &str = "/visio/validation.xml"; // brand-ok: a part name the format defines
const CT: &str = "application/vnd.ms-visio.validation+xml"; // brand-ok: a content type the format defines

/// A part with two rule sets, a hidden one, a rule that uses a function the model has no word for, one issue and an element the model has no field for.
fn validation_xml(ignored: &str) -> String {
    format!(
        r#"<Validation xmlns="{NS_2012}" xml:space="preserve"><ValidationProperties ShowIgnored="0"/><RuleSets><RuleSet ID="1" Name="Flowchart" NameU="Flowchart" Description="d1" Enabled="1"><Rule ID="1" NameU="Unglued" Category="Connectivity" Description="A connector is loose" RuleTarget="0" Ignored="0"><RuleFilter>ROLE()=1</RuleFilter><RuleTest>AGGCOUNT(GLUEDSHAPES(3))=2</RuleTest></Rule><Rule ID="2" NameU="Bound" Category="Layout" Description="On a boundary" RuleTarget="0" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>AGGCOUNT(ONBOUNDARYOF())&gt;0</RuleTest></Rule></RuleSet><RuleSet ID="2" Name="Other" NameU="Other" Description="d2" Enabled="0"><RuleSetFlags Hidden="1"/><Rule ID="1" NameU="Served" Category="" Description="Served by code" RuleTarget="1" Ignored="0"><RuleFilter/><RuleTest/></Rule></RuleSet></RuleSets><Issues><Issue ID="1" Ignored="{ignored}"><IssueTarget PageID="1" ShapeID="3"/><RuleInfo RuleSetID="1" RuleID="2"/></Issue></Issues><x:Extra xmlns:x="urn:x" k="v"/></Validation>"#
    )
}

fn package(xml: Option<&str>) -> Vec<u8> {
    let mut extra = Pkg::new();
    if let Some(xml) = xml {
        extra = extra.part(VALIDATION, CT, xml).rel(DOC, "rId94", &format!("{VIS}validation"), "validation.xml");
    }
    VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build()
}

fn part(bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    let pkg = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    pkg.part(name).map(<[u8]>::to_vec)
}

fn save(doc: &Document, original: &[u8], baseline: &Document) -> Vec<u8> {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
        .bytes
}

fn rule(name: &str) -> Rule {
    Rule {
        name_u: Arc::from(name),
        description: Arc::from(name),
        category: Arc::from("C"),
        filter: Arc::from("TRUE"),
        test: Arc::from("FALSE"),
        ..Rule::default()
    }
}

fn a_set(name_u: &str) -> RuleSet {
    RuleSet { name: Arc::from(name_u), name_u: Arc::from(name_u), enabled: true, rules: vec![rule("R1")], ..RuleSet::default() }
}

#[test]
fn the_rule_sets_rules_and_issues_are_read_and_the_part_is_the_models_not_a_held_part() {
    let (doc, report) = read_ok(&package(Some(&validation_xml("0"))));
    let v = &doc.validation;
    assert_eq!(v.rule_sets.len(), 2);
    let flow = v.rule_set(1).unwrap();
    assert_eq!((&*flow.name_u, flow.enabled, flow.hidden()), ("Flowchart", true, false));
    assert_eq!(flow.rules.len(), 2);
    assert_eq!(&*flow.rules[0].filter, "ROLE()=1");
    assert_eq!(&*flow.rules[1].test, "AGGCOUNT(ONBOUNDARYOF())>0");
    let other = v.rule_set(2).unwrap();
    assert!(other.hidden() && !other.enabled);
    assert_eq!(other.rules[0].target, 1);
    assert_eq!((&*other.rules[0].filter, &*other.rules[0].test), ("", ""), "a rule served by code has empty expressions");
    assert_eq!(v.issues.len(), 1);
    let issue = &v.issues[0];
    assert_eq!((issue.page, issue.shape, issue.rule_set, issue.rule, issue.ignored), (Some(1), Some(3), 1, 2, false));
    assert_eq!(v.last_validated(), None, "LastValidated is optional on read");
    assert!(!v.kept.kept.is_empty(), "the element the model has no field for is kept");
    assert_eq!(v.kept.raw.get("xml:space"), Some("preserve"));
    assert_eq!(v.part.as_deref(), Some(VALIDATION));
    assert!(doc.parts.iter().all(|p| &*p.name != VALIDATION), "the part is the model's now");
    assert_eq!(report.warning_count("validation_unreadable"), 0);
}

#[test]
fn a_validation_part_in_another_namespace_stays_a_part_held_as_bytes() {
    let (doc, report) = read_ok(&package(Some(r#"<Validation xmlns="urn:someone-else"><x/></Validation>"#)));
    assert!(doc.validation.is_empty());
    let held = doc.parts.iter().find(|p| &*p.name == VALIDATION).unwrap();
    assert_eq!(held.role, PartRole::Other);
    assert_eq!(report.warning_count("validation_unreadable"), 0, "another writer's part is kept with no word");
}

#[test]
fn a_part_the_model_cannot_hold_exactly_stays_a_part_held_as_bytes_and_is_said() {
    for bad in [
        r#"<Validation xmlns="{ns}"><RuleSets><RuleSet ID="x" Name="n" NameU="n" Description="" Enabled="1"/></RuleSets></Validation>"#,
        r#"<Validation xmlns="{ns}"><RuleSets><RuleSet ID="1" Name="n" NameU="n" Description="" Enabled="maybe"/></RuleSets></Validation>"#,
        r#"<Validation xmlns="{ns}"><RuleSets><RuleSet ID="1" Name="n" NameU="n" Description="" Enabled="1"/><RuleSet ID="1" Name="m" NameU="m" Description="" Enabled="1"/></RuleSets></Validation>"#,
        r#"<Validation xmlns="{ns}"><Issues><Issue ID="1" Ignored="0"><IssueTarget PageID="1" Other="x"/><RuleInfo RuleSetID="1" RuleID="1"/></Issue></Issues></Validation>"#,
        r#"<Validation xmlns="{ns}"><Issues><Issue ID="1" Ignored="0"><IssueTarget PageID="1"/></Issue></Issues></Validation>"#,
        r#"<Validation xmlns="{ns}"><ValidationProperties Extra="1"/></Validation>"#,
    ] {
        let xml = bad.replace("{ns}", NS_2012);
        let (doc, report) = read_ok(&package(Some(&xml)));
        assert!(doc.validation.is_empty(), "{xml}");
        assert!(doc.parts.iter().any(|p| &*p.name == VALIDATION), "held as bytes: {xml}");
        assert_eq!(report.warning_count("validation_unreadable"), 1, "{xml}");
    }
}

#[test]
fn a_save_that_changes_no_validation_keeps_the_part_byte_for_byte() {
    let original = package(Some(&validation_xml("0")));
    let (doc, _) = read_ok(&original);
    let saved = save(&doc, &original, &doc);
    assert_eq!(part(&saved, VALIDATION), part(&original, VALIDATION));
}

#[test]
fn an_issue_ignored_is_written_into_the_files_part_and_only_that_attribute_differs() {
    let original = package(Some(&validation_xml("0")));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    let v = Arc::make_mut(&mut doc.validation);
    let mut changed: Issue = (*v.issues[0]).clone();
    changed.ignored = true;
    v.issues[0] = Arc::new(changed);
    let saved = save(&doc, &original, &base);
    let (back, _) = read_ok(&saved);
    // The model is the model, with the one attribute.
    assert_eq!(back.validation, doc.validation);
    assert!(back.validation.issues[0].ignored);
    // What else the part held is there: the hidden set, the served rule, the element no field holds, `xml:space`.
    assert!(back.validation.rule_set(2).unwrap().hidden());
    assert_eq!(back.validation.kept.kept, base.validation.kept.kept);
    assert_eq!(back.validation.kept.raw.get("xml:space"), Some("preserve"));
    // As text, the saved part is the original with `Ignored="0"` of the issue changed to `Ignored="1"` and nothing else (the rules and sets say `Ignored` or `Enabled` too).
    let text = String::from_utf8(part(&saved, VALIDATION).unwrap()).unwrap();
    let issue_at = text.find("<Issue ").unwrap();
    assert!(text[issue_at..].starts_with("<Issue ID=\"1\" Ignored=\"1\">"), "{text}");
    assert_eq!(text.matches("Ignored=\"1\"").count(), 1, "{text}");
    // The rest of the package is the original's.
    assert_eq!(part(&saved, "/visio/pages/page1.xml"), part(&original, "/visio/pages/page1.xml"));
}

#[test]
fn last_validated_is_written_when_a_check_sets_it() {
    let original = package(Some(&validation_xml("0")));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    Arc::make_mut(&mut doc.validation).properties_mut().last_validated = Some(Arc::from("2031-03-07T20:05:09Z"));
    let (back, _) = read_ok(&save(&doc, &original, &base));
    assert_eq!(back.validation.last_validated(), Some("2031-03-07T20:05:09Z"));
    assert!(!back.validation.show_ignored());
}

#[test]
fn a_file_with_no_validation_part_gets_one_when_a_rule_set_is_imported() {
    let original = package(None);
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    let v = Arc::make_mut(&mut doc.validation);
    let id = v.import_rule_set(a_set("Mine")).unwrap();
    v.add_issue(Issue { rule_set: id, rule: 1, page: Some(1), shape: Some(1), ..Issue::default() }).unwrap();
    v.properties = Some(Properties { last_validated: Some(Arc::from("2031-03-07T20:05:09Z")), show_ignored: Some(true) });
    let saved = save(&doc, &original, &base);
    assert!(part(&saved, VALIDATION).is_some());
    let (back, _) = read_ok(&saved);
    assert_eq!(back.validation.properties, doc.validation.properties);
    assert_eq!(back.validation.rule_sets, doc.validation.rule_sets);
    assert_eq!(back.validation.issues, doc.validation.issues);
    // A part made new says `xml:space="preserve"` on its root, and the read keeps it.
    assert_eq!(back.validation.kept.raw.get("xml:space"), Some("preserve"));
    assert!(back.validation.show_ignored());
    // The content type and the relationship are the format's.
    let pkg = diacraft_opc::Package::read(&saved, &diacraft_opc::Limits::default()).unwrap();
    assert_eq!(pkg.content_type(VALIDATION), Some(CT));
}

#[test]
fn the_model_writer_writes_the_part_and_a_part_read_is_written_again_with_every_rule_and_issue() {
    let original = package(Some(&validation_xml("1")));
    let (doc, _) = read_ok(&original);
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.validation, doc.validation);
    assert!(back.validation.issues[0].ignored);
    assert_eq!(back.validation.rule_sets.len(), 2);
    // A new drawing with a validation gets a part of its own.
    let mut fresh = Document::new_blank();
    Arc::make_mut(&mut fresh.validation).import_rule_set(a_set("Mine")).unwrap();
    let written = write_with(&fresh, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.validation.rule_sets.len(), 1);
    assert_eq!(&*back.validation.rule_sets[0].name_u, "Mine");
}

#[test]
fn a_drawing_with_no_validation_writes_no_part() {
    let fresh = Document::new_blank();
    let written = write_with(&fresh, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    assert!(part(&written.bytes, VALIDATION).is_none());
}

#[test]
fn an_empty_part_read_is_written_back_as_an_empty_part() {
    let original = package(Some(&format!(r#"<Validation xmlns="{NS_2012}"/>"#)));
    let (doc, _) = read_ok(&original);
    assert!(doc.validation.is_empty());
    assert_eq!(doc.validation.part.as_deref(), Some(VALIDATION));
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    assert!(part(&written.bytes, VALIDATION).is_some(), "the part the file had is still there");
    let (back, _) = read(&written.bytes, &diacraft_vsdx::Limits::default()).unwrap();
    assert!(back.validation.is_empty());
}
