//! Check Diagram on drawings, the ignore commands, the two rule sets, the rules a file brings, and the files a checked drawing is saved in.
//! The vectors are (V4 and the alt text rule are 0.2.9's).

use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{DIR, NS_2012, PageSpec, Pkg, VIS, VsdxBuilder};
use serde_json::{Value, json};

use crate::edit::drop_shape;
use crate::native_common::Dir;
use crate::{blank_session, run};

fn id_of(made: &Value) -> u32 {
    u32::try_from(made["id"].as_u64().expect("an id")).unwrap()
}

fn drop(s: &mut Session, page: u32, master: &str, x: f64, y: f64, text: &str) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": y})));
    run(s, "shape.set_text", json!({"id": id, "text": text}));
    id
}

/// "F": a drawing from DiaCraft's Basic Flowchart with a Start/End `S`, a Process `P`, a Start/End `E`, a connector glued from `S` to `P` and a second glued at its begin to `P` with its end free.
/// → the session, the page, and the ids of `S`, `P`, `E`, the first connector and the second.
fn flowchart() -> (Session, u32, [u32; 5]) {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let page = s.document().unwrap().first_foreground_page().expect("a page").id;
    let start = drop(&mut s, page, "Start/End", 2.0, 6.0, "Start");
    let process = drop(&mut s, page, "Process", 2.0, 4.0, "Do it");
    let end = drop(&mut s, page, "Start/End", 7.0, 6.0, "End");
    let first = id_of(&run(&mut s, "connector.add", json!({"page": page, "from": {"id": start}, "to": {"id": process}, "context": "tool"})));
    let second = id_of(&run(&mut s, "connector.add", json!({"page": page, "from": {"id": process}, "to": {"x": 5.0, "y": 1.0}, "context": "tool"})));
    (s, page, [start, process, end, first, second])
}

fn issues(s: &mut Session, with_ignored: bool) -> Vec<Value> {
    run(s, "process.issues", json!({"show_ignored": with_ignored}))["issues"].as_array().unwrap().clone()
}

fn named(list: &[Value], name_u: &str) -> Vec<Value> {
    list.iter().filter(|i| i["name_u"] == name_u).cloned().collect()
}

#[test]
fn a_flowchart_drawing_is_checked_against_the_flowchart_rule_set_it_starts_with() {
    let (mut s, page, [_start, _process, end, _first, second]) = flowchart();
    // The drawing holds the Flowchart Rule Set, active, with its 11 rules.
    let sets = run(&mut s, "process.rule_sets", json!({}));
    let sets = sets["rule_sets"].as_array().unwrap();
    assert_eq!(sets.len(), 1);
    assert_eq!((sets[0]["name_u"].as_str(), sets[0]["enabled"].as_bool()), (Some("Flowchart"), Some(true)));
    assert_eq!(sets[0]["rules"].as_array().unwrap().len(), 11);
    assert!(sets[0]["rules"].as_array().unwrap().iter().all(|r| r["runs"] == true), "DiaCraft runs every rule of its own set: {}", sets[0]);
    // Exactly 2 shape issues and 1 page issue.
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["imported"], false, "the drawing had an active set already");
    let list = issues(&mut s, false);
    let on_shapes: Vec<&Value> = list.iter().filter(|i| i["shape"].is_u64()).collect();
    let on_pages: Vec<&Value> = list.iter().filter(|i| i["shape"].is_null()).collect();
    assert_eq!((on_shapes.len(), on_pages.len()), (2, 1), "{list:?}");
    let loose = named(&list, "Unglued or Connect");
    assert_eq!(loose.len(), 1, "the connector with a free end");
    assert_eq!(loose[0]["shape"], second);
    assert_eq!(loose[0]["category"], "Connectivity");
    assert_eq!(loose[0]["fix"]["action"], "delete_connector");
    let alone = named(&list, "UnconnectedShape");
    assert_eq!((alone.len(), alone[0]["shape"].clone()), (1, json!(end)));
    let no_end = named(&list, "NoEndTerminator");
    assert_eq!((no_end.len(), no_end[0]["page"].clone(), no_end[0]["shape"].clone()), (1, json!(page), Value::Null));
    assert_eq!(answer["issues"], 3);
    assert!(answer["last_validated"].is_string());
}

#[test]
fn an_issue_ignored_leaves_the_list_comes_back_shaded_and_a_stop_that_does_not_fit_is_refused() {
    let (mut s, _page, [_start, _process, _end, _first, second]) = flowchart();
    run(&mut s, "process.check_diagram", json!({}));
    let connector_issue = named(&issues(&mut s, false), "Unglued or Connect")[0]["id"].as_u64().unwrap();
    run(&mut s, "process.ignore_issue", json!({"issue": connector_issue}));
    assert_eq!(issues(&mut s, false).len(), 2);
    let all = issues(&mut s, true);
    assert_eq!(all.len(), 3);
    let ignored = all.iter().find(|i| i["id"].as_u64() == Some(connector_issue)).unwrap();
    assert_eq!((ignored["ignored"].clone(), ignored["ignored_by"].clone()), (json!(true), json!("issue")));
    assert!(s.execute("process.stop_ignoring_rule", &json!({"issue": connector_issue})).is_err(), "the rule is not ignored");
    // A new check keeps it ignored, whichever way it is listed. A check that changes nothing (the same issues, in the same second) is no undo step.
    let steps = |s: &Session| s.history().map_or(0, |h| h.undo_len());
    let before = steps(&s);
    run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(issues(&mut s, false).len(), 2, "the ignore holds across a check");
    let check_steps = steps(&s) - before;
    assert!(check_steps <= 1);
    for _ in 0..=check_steps {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(issues(&mut s, false).len(), 3, "undo of the ignore brings the issue back");
    // Ignore Rule hides every issue of the rule, and Stop Ignoring Rule brings them back.
    run(&mut s, "process.ignore_rule", json!({"issue": connector_issue}));
    assert_eq!(issues(&mut s, false).len(), 2);
    let by_rule = issues(&mut s, true).into_iter().find(|i| i["id"].as_u64() == Some(connector_issue)).unwrap();
    assert_eq!(by_rule["ignored_by"], "rule");
    assert!(s.execute("process.stop_ignoring_issue", &json!({"issue": connector_issue})).is_err(), "it was not ignored on its own");
    run(&mut s, "process.stop_ignoring_rule", json!({"issue": connector_issue}));
    assert_eq!(issues(&mut s, false).len(), 3);
    // Show Ignored Issues is a setting of the drawing, one undo step.
    run(&mut s, "process.ignore_issue", json!({"issue": connector_issue}));
    run(&mut s, "process.show_ignored", json!({"on": true}));
    assert_eq!(run(&mut s, "process.issues", json!({}))["issues"].as_array().unwrap().len(), 3, "the setting shows them");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "process.issues", json!({}))["issues"].as_array().unwrap().len(), 2);
    assert_eq!(named(&issues(&mut s, true), "Unglued or Connect")[0]["shape"], second);
}

#[test]
fn a_drawing_with_no_active_rule_set_is_given_the_diacraft_one_in_the_same_undo_step() {
    // A blank drawing with a rectangle: the check imports the set and raises no issue, and one undo takes both back.
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 3.0, 3.0);
    assert!(run(&mut s, "process.rule_sets", json!({}))["rule_sets"].as_array().unwrap().is_empty());
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["imported"], true);
    assert!(answer["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("DiaCraft Rule Set")), "{answer}");
    assert_eq!(answer["issues"], 0);
    let sets = run(&mut s, "process.rule_sets", json!({}));
    let rules: Vec<&str> = sets["rule_sets"][0]["rules"].as_array().unwrap().iter().map(|r| r["name_u"].as_str().unwrap()).collect();
    assert_eq!(rules, ["LooseConnector", "OverlappingShapes"]);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert!(run(&mut s, "process.rule_sets", json!({}))["rule_sets"].as_array().unwrap().is_empty(), "the import and the check go together");
    // The accessibility check is a separate thing and still finds the rectangle without alt text.
    let accessibility = run(&mut s, "review.check_accessibility", json!({}));
    assert_eq!(accessibility["findings"].as_array().unwrap().iter().filter(|f| f["rule"] == "alt_text_missing_on_shape").count(), 1);
}

/// A square of `side` inches with its lower left corner at (`x`, `y`) on page 1.
fn square(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x + 0.5, y + 0.5);
    let cells =
        [("Width", "1 in".to_owned()), ("Height", "1 in".to_owned()), ("PinX", format!("{} in", x + 0.5)), ("PinY", format!("{} in", y + 0.5))];
    for (cell, value) in cells {
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": value}));
    }
    id
}

fn overlaps(s: &mut Session) -> Vec<Value> {
    run(s, "process.check_diagram", json!({}));
    named(&issues(s, false), "OverlappingShapes")
}

#[test]
fn two_squares_that_share_an_area_raise_one_overlap_issue_each_and_an_edge_alone_raises_none() {
    let mut s = blank_session();
    let a = square(&mut s, 1.0, 1.0);
    let b = square(&mut s, 1.5, 1.5);
    let found = overlaps(&mut s);
    let mut shapes: Vec<u64> = found.iter().map(|i| i["shape"].as_u64().unwrap()).collect();
    shapes.sort_unstable();
    assert_eq!(shapes, [u64::from(a), u64::from(b)], "{found:?}");
    assert_eq!(found[0]["fix"]["action"], "select_both");
    let both = run(&mut s, "process.issue_shapes", json!({"issue": found[0]["id"]}));
    assert_eq!(both["shapes"].as_array().unwrap().len(), 2, "{both}");
    // The second square moved to (2,1)-(3,2): an edge shared, no area.
    run(&mut s, "sheet.set_cell", json!({"id": b, "cell": "PinX", "formula": "2.5 in"}));
    run(&mut s, "sheet.set_cell", json!({"id": b, "cell": "PinY", "formula": "1.5 in"}));
    assert!(overlaps(&mut s).is_empty(), "squares that touch along an edge share no area");
    // A connector across a square is no overlap.
    run(&mut s, "connector.add", json!({"from": {"x": 0.0, "y": 1.5}, "to": {"x": 4.0, "y": 1.5}}));
    assert!(overlaps(&mut s).is_empty(), "a connector is never paired");
}

#[test]
fn the_same_import_twice_leaves_one_flowchart_rule_set() {
    let mut s = blank_session();
    run(&mut s, "process.import_rules", json!({"from": "flowchart"}));
    run(&mut s, "process.import_rules", json!({"from": "flowchart"}));
    let sets = run(&mut s, "process.rule_sets", json!({}));
    assert_eq!(sets["rule_sets"].as_array().unwrap().len(), 1);
    assert!(s.execute("process.import_rules", &json!({"from": "/no/such/drawing.vsdx"})).is_err());
}

// ------------------------------------------------------------------------------------------------------------------------------------ rules a file brings

const CT_VALIDATION: &str = "application/vnd.ms-visio.validation+xml"; // brand-ok: a content type the format defines

/// A package with one shape (no `Prop.Cost`) and a validation part holding a set of rules the tests use: a filter that cannot be worked out, a test that cannot, a call that acts, a rule that
/// calls a function DiaCraft lacks (with an issue the file holds for it) and a rule that is ignored with an issue ignored on its own.
fn package() -> Vec<u8> {
    package_with(|xml| xml)
}

/// [`package`] with its validation part's text changed by `edit`.
fn package_with(edit: impl Fn(String) -> String) -> Vec<u8> {
    let shape = r#"<Shape ID="1" Type="Shape"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/></Shape>"#;
    let validation = format!(
        r#"<Validation xmlns="{NS_2012}" xml:space="preserve"><ValidationProperties ShowIgnored="0"/><RuleSets><RuleSet ID="1" Name="Custom" NameU="Custom" Description="d" Enabled="1">
<Rule ID="1" NameU="NoCost" Category="Cost" Description="Never applies" RuleTarget="0" Ignored="0"><RuleFilter>Prop.Cost&gt;0</RuleFilter><RuleTest>FALSE</RuleTest></Rule>
<Rule ID="2" NameU="NeedsCost" Category="Cost" Description="Needs a cost" RuleTarget="0" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>Prop.Cost&gt;0</RuleTest></Rule>
<Rule ID="3" NameU="Acts" Category="Misc" Description="Calls an action" RuleTarget="0" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>AND(DOCMD(1234),TRUE)</RuleTest></Rule>
<Rule ID="4" NameU="Foreign" Category="Misc" Description="Calls another program's function" RuleTarget="0" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>FOREIGNFUNCTION(1)</RuleTest></Rule>
<Rule ID="5" NameU="Page" Category="Misc" Description="A page rule" RuleTarget="1" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>FALSE</RuleTest></Rule>
</RuleSet></RuleSets><Issues>
<Issue ID="1" Ignored="1"><IssueTarget PageID="1" ShapeID="1"/><RuleInfo RuleSetID="1" RuleID="2"/></Issue>
<Issue ID="7" Ignored="0"><IssueTarget PageID="1" ShapeID="1"/><RuleInfo RuleSetID="1" RuleID="4"/></Issue>
</Issues></Validation>"#
    );
    let extra = Pkg::new().part(&format!("{DIR}/validation.xml"), CT_VALIDATION, edit(validation)).rel(
        &format!("{DIR}/document.xml"),
        "rId94",
        &format!("{VIS}validation"),
        "validation.xml",
    );
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(shape)).with(extra).build()
}

fn open(dir: &Dir, name: &str, bytes: &[u8]) -> Session {
    let path = dir.write(name, bytes);
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": path })).unwrap_or_else(|e| panic!("{name} did not open: {e}"));
    s
}

#[test]
fn a_rule_that_cannot_be_worked_out_follows_the_reference_and_one_that_cannot_be_run_keeps_its_issues() {
    let dir = Dir::new();
    let mut s = open(&dir, "rules.vsdx", &package());
    let sets = run(&mut s, "process.rule_sets", json!({}));
    let rules = sets["rule_sets"][0]["rules"].as_array().unwrap().clone();
    let runs: Vec<(&str, bool)> = rules.iter().map(|r| (r["name_u"].as_str().unwrap(), r["runs"].as_bool().unwrap())).collect();
    assert_eq!(runs, [("NoCost", true), ("NeedsCost", true), ("Acts", true), ("Foreign", false), ("Page", true)]);
    assert!(rules[3]["why"].as_str().unwrap().contains("FOREIGNFUNCTION"), "{}", rules[3]);
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["imported"], false);
    assert!(answer["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("Foreign")), "{answer}");
    let all = issues(&mut s, true);
    let by = |rule: &str| named(&all, rule);
    // A filter that cannot be worked out does not apply the rule, and a test that cannot raises the issue (which keeps its `Ignored`).
    assert!(by("NoCost").is_empty());
    let needs = by("NeedsCost");
    assert_eq!(
        (needs.len(), needs[0]["id"].clone(), needs[0]["ignored"].clone()),
        (1, json!(1), json!(true)),
        "the issue the file held stays ignored"
    );
    // A call that acts does nothing and is TRUE.
    assert!(by("Acts").is_empty());
    // A rule DiaCraft cannot run keeps the issue the file held, and says so.
    let foreign = by("Foreign");
    assert_eq!((foreign.len(), foreign[0]["id"].clone()), (1, json!(7)));
    // The page rule raises a page issue.
    let page = by("Page");
    assert_eq!((page.len(), page[0]["shape"].clone()), (1, Value::Null));
    // The rules are unchanged, and the part is saved with what it held.
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    let mut back = Session::isolated();
    back.execute("file.open", &json!({"path": dir.path("saved.vsdx")})).unwrap();
    let again = run(&mut back, "process.rule_sets", json!({}));
    let shape_of = |rules: &Value| -> Vec<(u64, String, String, String, bool, bool)> {
        rules[0]["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["id"].as_u64().unwrap(),
                    r["name_u"].as_str().unwrap().to_owned(),
                    r["filter"].as_str().unwrap().to_owned(),
                    r["test"].as_str().unwrap().to_owned(),
                    r["ignored"].as_bool().unwrap(),
                    r["runs"].as_bool().unwrap(),
                )
            })
            .collect()
    };
    assert_eq!(shape_of(&again["rule_sets"]), shape_of(&sets["rule_sets"]), "the rules and their expressions are the file's");
    assert!(run(&mut back, "process.issues", json!({}))["last_validated"].is_string(), "LastValidated is written");
    assert_eq!(issues(&mut back, true).len(), all.len(), "the issues are the same after the save");
}

/// A file whose issues hold the last number there is: the check raises no new issue, says why, and ends (a number is never sought past the last).
#[test]
fn a_file_whose_issue_numbers_are_spent_is_checked_and_raises_no_new_issue() {
    let dir = Dir::new();
    let bytes = package_with(|xml| xml.replace(r#"<Issue ID="7""#, r#"<Issue ID="4294967295""#));
    let mut s = open(&dir, "spent.vsdx", &bytes);
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["cut"], true, "{answer}");
    assert!(answer["cut_reason"].as_str().unwrap().contains("no issue number"), "{answer}");
    let all = issues(&mut s, true);
    assert!(named(&all, "Page").is_empty(), "the page rule's new issue has no number to take");
    assert_eq!(named(&all, "NeedsCost")[0]["id"], json!(1), "an issue raised again keeps its number");
    assert_eq!(named(&all, "Foreign")[0]["id"], json!(4_294_967_295_u64), "the file's issue stays");
}

#[test]
fn a_checked_drawing_keeps_its_rule_sets_and_issues_in_every_file_it_is_saved_in() {
    let (mut s, _page, _ids) = flowchart();
    run(&mut s, "process.check_diagram", json!({}));
    let first = named(&issues(&mut s, false), "Unglued or Connect")[0]["id"].as_u64().unwrap();
    run(&mut s, "process.ignore_issue", json!({"issue": first}));
    let before = issues(&mut s, true);
    let dir = Dir::new();
    for name in ["checked.vsdx", "checked.odg", "checked.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        back.execute("file.open", &json!({"path": dir.path(name)})).unwrap_or_else(|e| panic!("{name}: {e}"));
        let after = issues(&mut back, true);
        assert_eq!(after.len(), before.len(), "{name}");
        let brought = after.iter().find(|i| i["id"].as_u64() == Some(first)).unwrap_or_else(|| panic!("{name}: the ignored issue is there"));
        assert_eq!(brought["ignored"], true, "{name}: it is still ignored");
        let sets = run(&mut back, "process.rule_sets", json!({}));
        assert_eq!(sets["rule_sets"][0]["rules"].as_array().unwrap().len(), 11, "{name}");
        assert!(run(&mut back, "process.issues", json!({}))["last_validated"].is_string(), "{name}");
    }
}

#[test]
fn the_commands_refuse_what_they_cannot_do_in_words() {
    let (mut s, _page, _ids) = flowchart();
    // No issue yet: each command that acts on one is not enabled.
    for (id, params) in [("process.ignore_issue", json!({"issue": 1})), ("process.ignore_rule", json!({"issue": 1}))] {
        assert!(matches!(s.execute(id, &params), Err(EngineError::Disabled { .. })), "{id}");
    }
    run(&mut s, "process.check_diagram", json!({}));
    assert!(matches!(s.execute("process.ignore_issue", &json!({"issue": 999})), Err(EngineError::BadParams { .. })));
    assert!(matches!(s.execute("process.rule_set_enable", &json!({"rule_set": 999, "enabled": false})), Err(EngineError::BadParams { .. })));
    assert!(matches!(s.execute("process.show_ignored", &json!({})), Err(EngineError::BadParams { .. })));
    // A set switched off is not checked and its issues are not listed.
    let sets = run(&mut s, "process.rule_sets", json!({}));
    let id = sets["rule_sets"][0]["id"].as_u64().unwrap();
    run(&mut s, "process.rule_set_enable", json!({"rule_set": id, "enabled": false}));
    assert!(issues(&mut s, true).is_empty());
}
