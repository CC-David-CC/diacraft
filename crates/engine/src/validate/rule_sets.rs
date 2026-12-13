//! The two rule sets DiaCraft ships: the Flowchart Rule Set, with the reference's `NameU`, category and target of each of its 11 rules and DiaCraft's own descriptions and
//! expressions, and the DiaCraft Rule Set of two rules.
//!
//! **The expressions are written from the words, not copied from anywhere.** A *flowchart shape* is one on the layer "Flowchart" or with the category "Flowchart", and no connector (a
//! connector on the layer is none: a rule about the shapes a connector joins is not one about the connector); a *Start/End shape* has the category "Start/End" or a master name that begins
//! "Start/End" or "Terminator"; a *Decision shape* the category "Decision" or a master name that begins "Decision". The expressions use the validation functions of `diacraft_calc`
//! (`ROLE`, `ONLAYER`, `GLUEDSHAPES`, `CONNECTEDSHAPES`, `FILTERSET`, `SHAPESONPAGE`, `AGGCOUNT`, `PARENTCONTAINERS`) and the ordinary `HASCATEGORY`, `MASTERNAME`, `LEFT`, `STRSAME` and `SHAPETEXT`. **A name is compared with `STRSAME`**, without regard to case: the language's `=` turns two texts into numbers first, so any two texts with no digits are equal (a probe on the drawing found `"Process"="Decision"` TRUE).
//! **Glued directions**: 1 and 2 are the connectors glued to a shape by their end and by their begin (incoming and outgoing), 4 and 5 the shapes at the begin and at the end of a connector.
//!
//! The DiaCraft Rule Set's `OverlappingShapes` has empty expressions: it is served by code (`draw::overlap`), keyed by its set's and its own `NameU`.

use std::sync::Arc;

use diacraft_doc::{Rule, RuleSet};

/// The `NameU` of the DiaCraft Rule Set.
pub const DIACRAFT_SET: &str = "DiaCraft";
/// The `NameU` of the rule of the DiaCraft Rule Set that code serves.
pub const OVERLAP_RULE: &str = "OverlappingShapes";
/// The `NameU` of the Flowchart Rule Set.
pub const FLOWCHART_SET: &str = "Flowchart";

/// The name of a rule set as the reference's Rules to Check list shows it.
const FLOWCHART_NAME: &str = "Flowchart Rule Set";
const DIACRAFT_NAME: &str = "DiaCraft Rule Set";

/// A text as an expression's string argument: in quotes, a quote in it doubled.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// A shape on the layer "Flowchart" or with the category "Flowchart", that is no connector.
fn flowchart_shape() -> String {
    "AND(ROLE()<>1,OR(ONLAYER(\"Flowchart\"),HASCATEGORY(\"Flowchart\")))".to_owned()
}

/// A Start/End shape: the category, or a master name that begins "Start/End" or "Terminator".
fn start_end() -> String {
    "OR(HASCATEGORY(\"Start/End\"),STRSAME(LEFT(MASTERNAME(),9),\"Start/End\",TRUE),STRSAME(LEFT(MASTERNAME(),10),\"Terminator\",TRUE))".to_owned()
}

/// A Decision shape: the category, or a master name that begins "Decision".
fn decision() -> String {
    "OR(HASCATEGORY(\"Decision\"),STRSAME(LEFT(MASTERNAME(),8),\"Decision\",TRUE))".to_owned()
}

fn rule(name_u: &str, category: &str, description: &str, target: u32, filter: String, test: String) -> Rule {
    Rule {
        name_u: Arc::from(name_u),
        category: Arc::from(category),
        description: Arc::from(description),
        target,
        filter: Arc::from(filter.as_str()),
        test: Arc::from(test.as_str()),
        ..Rule::default()
    }
}

/// The page's flowchart shapes that satisfy `inner` (an expression about one shape), as a set expression for a rule whose target is a page.
fn on_page(inner: &str) -> String {
    format!("FILTERSET(SHAPESONPAGE(),{})", quoted(inner))
}

/// The Flowchart Rule Set: 11 rules, active.
#[must_use]
pub fn flowchart() -> RuleSet {
    let (fc, se, dec) = (flowchart_shape(), start_end(), decision());
    let rules = vec![
        rule(
            "Unglued or Connect",
            "Connectivity",
            "A connector is not glued to a shape at each end",
            0,
            "ROLE()=1".to_owned(),
            "AND(AGGCOUNT(GLUEDSHAPES(4))=1,AGGCOUNT(GLUEDSHAPES(5))=1)".to_owned(),
        ),
        rule(
            "StartWithoutTerminator",
            "Start / End",
            "A flowchart shape that is not a start or end shape has no incoming connector",
            0,
            format!("AND({fc},NOT({se}))"),
            "AGGCOUNT(GLUEDSHAPES(1))>0".to_owned(),
        ),
        rule(
            "EndWithoutTerminator",
            "Start / End",
            "A flowchart shape that is not a start or end shape has no outgoing connector",
            0,
            format!("AND({fc},NOT({se}))"),
            "AGGCOUNT(GLUEDSHAPES(2))>0".to_owned(),
        ),
        rule(
            "NoStartTerminator",
            "Start / End",
            "The page has flowchart shapes and no start shape with an outgoing connection",
            1,
            format!("AGGCOUNT({})>0", on_page(&fc)),
            format!("AGGCOUNT({})>0", on_page(&format!("AND({se},AGGCOUNT(GLUEDSHAPES(2))>0)"))),
        ),
        rule(
            "NoEndTerminator",
            "Start / End",
            "The page has flowchart shapes and no end shape with an incoming connection",
            1,
            format!("AGGCOUNT({})>0", on_page(&fc)),
            format!("AGGCOUNT({})>0", on_page(&format!("AND({se},AGGCOUNT(GLUEDSHAPES(1))>0)"))),
        ),
        rule(
            "UnconnectedShape",
            "Connectivity",
            "A flowchart shape is connected to no other shape",
            0,
            fc.clone(),
            "AGGCOUNT(CONNECTEDSHAPES(0))>0".to_owned(),
        ),
        rule(
            "TerminatorinMiddle",
            "Connectivity",
            "A start or end shape has both incoming and outgoing connections",
            0,
            format!("AND({fc},{se})"),
            "NOT(AND(AGGCOUNT(GLUEDSHAPES(1))>0,AGGCOUNT(GLUEDSHAPES(2))>0))".to_owned(),
        ),
        rule(
            "TooFewOutConns",
            "Connectivity",
            "A decision shape has fewer than two outgoing connectors",
            0,
            format!("AND({fc},{dec})"),
            "AGGCOUNT(GLUEDSHAPES(2))>=2".to_owned(),
        ),
        rule(
            "NonFlowchartShape",
            "Connectivity",
            "A connector is glued to a shape that is not a flowchart shape",
            0,
            "AND(ROLE()<>1,NOT(OR(ONLAYER(\"Flowchart\"),HASCATEGORY(\"Flowchart\"))))".to_owned(),
            "AGGCOUNT(GLUEDSHAPES(0))=0".to_owned(),
        ),
        rule("NoShapeText", "Text", "A flowchart shape has no text", 0, fc.clone(), "LEN(SHAPETEXT(TheText,2))>0".to_owned()),
        rule(
            "OutsideCFF",
            "Cross - Functional",
            "A flowchart shape is in no swimlane of the page",
            1,
            format!("AGGCOUNT({})>0", on_page("HASCATEGORY(\"Swimlane\")")),
            format!(
                "AGGCOUNT({})=0",
                on_page(&format!("AND({fc},AGGCOUNT(FILTERSET(PARENTCONTAINERS(),{}))=0)", quoted("HASCATEGORY(\"Swimlane\")")))
            ),
        ),
    ];
    RuleSet {
        name: Arc::from(FLOWCHART_NAME),
        name_u: Arc::from(FLOWCHART_SET),
        description: Arc::from("Checks that a flowchart starts and ends, and that its shapes are joined by connectors."),
        enabled: true,
        hidden: Some(false),
        rules,
        ..RuleSet::default()
    }
}

/// The DiaCraft Rule Set: `LooseConnector` and `OverlappingShapes`. Not active until it is imported by Import Rules From or by a check of a drawing with no active set.
#[must_use]
pub fn diacraft() -> RuleSet {
    let rules = vec![
        rule(
            "LooseConnector",
            "Connectivity",
            "Loose connector",
            0,
            "ROLE()=1".to_owned(),
            "AND(AGGCOUNT(GLUEDSHAPES(4))>0,AGGCOUNT(GLUEDSHAPES(5))>0)".to_owned(),
        ),
        rule(OVERLAP_RULE, "Layout", "Overlapping shapes", 0, String::new(), String::new()),
    ];
    RuleSet {
        name: Arc::from(DIACRAFT_NAME),
        name_u: Arc::from(DIACRAFT_SET),
        description: Arc::from("Finds connectors that are not glued at both ends, and shapes that overlap."),
        enabled: true,
        hidden: Some(false),
        rules,
        ..RuleSet::default()
    }
}

/// Whether a rule is the one code serves: `OverlappingShapes` of the DiaCraft Rule Set, found by the two `NameU`s.
#[must_use]
pub fn is_overlap(set: &RuleSet, rule: &Rule) -> bool {
    &*set.name_u == DIACRAFT_SET && &*rule.name_u == OVERLAP_RULE
}
