//! The validation of a document in the `.diacraft` codec: the `validation` element, its round trip, what a newer build wrote on a rule, and the refusals.

use std::sync::Arc;

use diacraft_container::Limits;
use diacraft_container::xml::{El, Node};
use diacraft_doc::{Document, Issue, Kept, Passthrough, Properties, RawAttrs, RawElement, RawNode, Rule, RuleSet, Validation};
use diacraft_sheetxml::model::{Budget, MemBlobs, decode, encode};

use super::model_util::{pack, round_trip};

fn rule(id: u32, name: &str) -> Rule {
    Rule {
        id,
        name_u: Arc::from(name),
        category: Arc::from("Connectivity"),
        description: Arc::from("A description with a \"quote\" & <angles>"),
        target: 1,
        ignored: id.is_multiple_of(2),
        filter: Arc::from("ROLE()=1"),
        test: Arc::from("AGGCOUNT(GLUEDSHAPES(3))=2"),
        kept: Kept { raw: RawAttrs::from_pairs([("Future", "x")]), kept: Passthrough::new() },
    }
}

fn a_validation() -> Validation {
    let mut kept = Kept::default();
    kept.raw.push("xml:space", "preserve");
    kept.kept.push(
        2,
        RawNode::Element(RawElement {
            name: Arc::from("x:Extra"),
            attrs: RawAttrs::from_pairs([("xmlns:x", "urn:x"), ("k", "v")]),
            children: vec![],
        }),
    );
    Validation {
        part: Some(Arc::from("/x/validation.xml")),
        properties: Some(Properties { last_validated: Some(Arc::from("2031-03-07T20:05:09Z")), show_ignored: Some(true) }),
        rule_sets: vec![
            Arc::new(RuleSet {
                id: 1,
                name: Arc::from("Flowchart"),
                name_u: Arc::from("Flowchart"),
                description: Arc::from("d"),
                enabled: true,
                hidden: None,
                rules: vec![rule(1, "A"), rule(2, "B")],
                kept: Kept::default(),
            }),
            Arc::new(RuleSet {
                id: 2,
                name: Arc::from("Other"),
                name_u: Arc::from("Other"),
                description: Arc::from(""),
                enabled: false,
                hidden: Some(true),
                rules: vec![rule(1, "C")],
                kept: Kept { raw: RawAttrs::from_pairs([("Later", "1")]), kept: Passthrough::new() },
            }),
        ],
        issues: vec![
            Arc::new(Issue { id: 1, ignored: false, page: Some(1), shape: Some(3), rule_set: 1, rule: 2, kept: Kept::default() }),
            Arc::new(Issue { id: 2, ignored: true, page: Some(1), shape: None, rule_set: 1, rule: 1, kept: Kept::default() }),
            Arc::new(Issue { id: 3, ignored: false, page: None, shape: None, rule_set: 2, rule: 1, kept: Kept::default() }),
        ],
        kept,
    }
}

fn document_with(v: Validation) -> Document {
    let mut d = Document::empty();
    d.validation = Arc::new(v);
    d
}

fn encoded_document(d: &Document) -> El {
    let mut blobs = MemBlobs::new();
    encode(d, &mut blobs).unwrap().document
}

fn decode_text(document: &El) -> Result<Document, diacraft_sheetxml::model::CodecError> {
    decode(document, &[], &[], &MemBlobs::new(), &mut Budget::for_open(&Limits::default()), &mut Vec::new())
}

fn the_element(root: &mut El) -> &mut El {
    root.children
        .iter_mut()
        .find_map(|n| match n {
            Node::El(e) if e.local() == "validation" => Some(e),
            _ => None,
        })
        .expect("the validation element")
}

#[test]
fn a_document_with_no_validation_writes_no_validation_element() {
    let packed = pack(&Document::new_blank());
    assert!(!String::from_utf8(packed.document).unwrap().contains("validation"));
}

#[test]
fn rule_sets_rules_issues_the_properties_and_what_was_kept_come_back_exactly() {
    let d = document_with(a_validation());
    let back = round_trip(&d);
    assert!(back == d);
    assert_eq!(back.validation.part.as_deref(), Some("/x/validation.xml"));
    assert_eq!(&*back.validation.rule_set(1).unwrap().rules[1].test, "AGGCOUNT(GLUEDSHAPES(3))=2");
    assert_eq!(back.validation.rule_set(2).unwrap().hidden, Some(true));
    assert_eq!(back.validation.rule(1, 2).unwrap().kept.raw.get("Future"), Some("x"));
    assert!(back.validation.issue(2).unwrap().ignored);
    assert_eq!(back.validation.issue(3).unwrap().page, None);
    assert_eq!(back.validation.kept.kept.len(), 1);
    // A second pass writes the same bytes.
    assert_eq!(pack(&back).document, pack(&d).document);
}

#[test]
fn a_long_expression_and_a_character_xml_forbids_are_kept() {
    let mut v = a_validation();
    let long = "AGGCOUNT(FILTERSET(CONTAINERMEMBERS(), \"Prop.A>0 \u{1} & x\"))>0 ".repeat(200);
    Arc::make_mut(&mut v.rule_sets[0]).rules[0].test = Arc::from(long.as_str());
    let d = document_with(v);
    let back = round_trip(&d);
    assert!(back == d);
    assert_eq!(&*back.validation.rule(1, 1).unwrap().test, long.as_str());
}

#[test]
fn an_empty_validation_that_was_read_from_a_part_is_kept_with_its_part_name() {
    let d = document_with(Validation { part: Some(Arc::from("/x/validation.xml")), ..Validation::default() });
    let back = round_trip(&d);
    assert_eq!(back.validation.part.as_deref(), Some("/x/validation.xml"));
    assert!(back.validation.is_empty());
}

#[test]
fn what_a_newer_build_wrote_on_a_rule_comes_back_on_it() {
    let mut root = encoded_document(&document_with(a_validation()));
    let set = the_element(&mut root)
        .children
        .iter_mut()
        .find_map(|n| match n {
            Node::El(e) if e.local() == "rule-set" => Some(e),
            _ => None,
        })
        .expect("a rule set");
    let rule = set
        .children
        .iter_mut()
        .find_map(|n| match n {
            Node::El(e) if e.local() == "rule" => Some(e),
            _ => None,
        })
        .expect("a rule");
    rule.attrs.push(("newer".to_owned(), "yes".to_owned()));
    let back = decode_text(&root).unwrap();
    // It is not lost: the document keeps it in its native slot, and the encoder puts it back on the rule it came from.
    let again = encoded_document(&back);
    let mut text = String::new();
    fn walk(e: &El, out: &mut String) {
        for (k, v) in &e.attrs {
            if k == "newer" {
                out.push_str(v);
            }
        }
        for c in &e.children {
            if let Node::El(c) = c {
                walk(c, out);
            }
        }
    }
    walk(&again, &mut text);
    assert_eq!(text, "yes");
}

#[test]
fn a_second_validation_element_is_counted_and_not_read() {
    let mut root = encoded_document(&document_with(a_validation()));
    let second = El { name: "diacraft:validation".to_owned(), attrs: Vec::new(), children: Vec::new() };
    root.children.push(Node::El(second));
    let back = decode_text(&root).unwrap();
    assert_eq!(back.validation.rule_sets.len(), 2, "the first stands");
}

#[test]
fn a_rule_set_with_no_number_or_a_number_used_twice_is_refused() {
    let mut root = encoded_document(&document_with(a_validation()));
    let element = the_element(&mut root);
    let mut sets = element.children.iter_mut().filter_map(|n| match n {
        Node::El(e) if e.local() == "rule-set" => Some(e),
        _ => None,
    });
    let first = sets.next().unwrap();
    first.attrs.retain(|(k, _)| k != "id");
    assert!(decode_text(&root).is_err(), "no number");
    let mut root = encoded_document(&document_with(a_validation()));
    let element = the_element(&mut root);
    let mut sets = element.children.iter_mut().filter_map(|n| match n {
        Node::El(e) if e.local() == "rule-set" => Some(e),
        _ => None,
    });
    let _ = sets.next();
    let second = sets.next().unwrap();
    for (k, v) in &mut second.attrs {
        if k == "id" {
            *v = "1".to_owned();
        }
    }
    assert!(decode_text(&root).is_err(), "a number used twice");
}
