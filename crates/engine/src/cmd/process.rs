//! Diagram validation: `process.check_diagram`, `process.issues`, `process.ignore_issue`, `process.stop_ignoring_issue`, `process.ignore_rule`, `process.stop_ignoring_rule`,
//! `process.show_ignored`, `process.rule_sets`, `process.rule_set_enable`, `process.import_rules` and `process.issue_shapes`. The rules are in `validate/` and in
//! `docs/editing-commands.md`, "Diagram validation".
//!
//! Each command that writes is one undo step. The window's Process tab, its Issues pane, the command line, the control channel and the MCP server send these.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Issue, Rule, RuleSet, Validation};
use serde_json::{Value, json};

use super::params::optional_bool;
use super::{CommandSpec, has_document, required_text, required_u32};
use crate::Session;
use crate::draw::overlap;
use crate::error::{EngineError, Result, bad, failed};
use crate::validate::rule_sets::{self, FLOWCHART_SET};
use crate::validate::{self, Runs};

/// The rule of the Flowchart Rule Set whose issue offers Delete Connector.
const FLOWCHART_CONNECTOR_RULE: &str = "Unglued or Connect";
/// The rule of the DiaCraft Rule Set whose issue offers Delete Connector.
const LOOSE_CONNECTOR_RULE: &str = "LooseConnector";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!("process.check_diagram", "Check Diagram", ["Process", "Diagram Validation"], None, "none", has_document, check_diagram),
        cmd!(
            query "process.issues",
            "Issues",
            ["Process", "Diagram Validation"],
            None,
            "show_ignored: true or false, optional, whether ignored issues are listed (default the drawing's own setting, Show Ignored Issues). \
             Answers {issues, ignored, show_ignored, last_validated, rule_sets_active}. Each issue is {id, rule_set, rule, name_u, category, description, page, shape, ignored, ignored_by, note, fix}: ignored_by is issue or rule or null, \
             note says shape not found, page not found or not checked by DiaCraft where that is so, and fix is {action, command, params} for the issue's one fix button (delete_connector, select_both) or null. The order is the pane's: the rules in order, and each rule's issues in order",
            has_document,
            issues
        ),
        cmd!(
            "process.ignore_issue",
            "Ignore This Issue",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of the issue as process.issues lists it. The issue is hidden until Show Ignored Issues is on, and a new check keeps it ignored. One undo step",
            has_issue,
            ignore_issue
        ),
        cmd!(
            "process.stop_ignoring_issue",
            "Stop Ignoring This Issue",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of an issue that was ignored on its own. An issue that is not, one whose rule is ignored instead, is refused in words. One undo step",
            has_ignored_issue,
            stop_ignoring_issue
        ),
        cmd!(
            "process.ignore_rule",
            "Ignore Rule",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of an issue, whose rule is ignored: every issue the rule raises is hidden. One undo step",
            has_issue,
            ignore_rule
        ),
        cmd!(
            "process.stop_ignoring_rule",
            "Stop Ignoring Rule",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of an issue whose rule is ignored. An issue whose rule is not ignored is refused in words. One undo step",
            has_ignored_rule,
            stop_ignoring_rule
        ),
        cmd!(
            "process.show_ignored",
            "Show Ignored Issues",
            ["Process", "Diagram Validation"],
            None,
            "on: true or false, whether the issues that are ignored are listed. A setting of the drawing, saved with it. One undo step",
            has_document,
            show_ignored
        ),
        cmd!(
            query "process.rule_sets",
            "Rules to Check",
            ["Process", "Diagram Validation"],
            None,
            "none",
            has_document,
            rule_sets_command
        ),
        cmd!(
            "process.rule_set_enable",
            "Rules to Check",
            ["Process", "Diagram Validation"],
            None,
            "rule_set: whole number, the id of the rule set as process.rule_sets lists it; enabled: true or false, whether the set is checked. One undo step",
            has_document,
            rule_set_enable
        ),
        cmd!(
            "process.import_rules",
            "Import Rules",
            ["Process", "Diagram Validation"],
            None,
            "from: text, flowchart for the Flowchart Rule Set, diacraft for the DiaCraft Rule Set, or the path of a drawing whose rule sets are all imported. A set whose universal name the drawing holds replaces it, \
             so the same import twice leaves one set. Answers {imported, rule_sets}. One undo step",
            has_document,
            import_rules
        ),
        cmd!(
            query "process.issue_shapes",
            "Issue Shapes",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of an issue. Answers {page, shape, shapes}: the page and the shape of the issue and the shapes its fix works on, which for an overlapping shape are the shape and every shape it overlaps now, \
             in the page's order",
            has_issue,
            issue_shapes
        ),
    ]
}

// ------------------------------------------------------------------------------------------------------------ enablement

/// The drawing holds an issue a person can act on: one of an active rule set, or one whose rule the drawing no longer holds.
fn has_issue(s: &Session) -> std::result::Result<(), String> {
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    if doc.validation.issues.is_empty() {
        return Err("the drawing has no issue".to_owned());
    }
    Ok(())
}

fn has_ignored_issue(s: &Session) -> std::result::Result<(), String> {
    has_issue(s)?;
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    if doc.validation.issues.iter().any(|i| i.ignored) { Ok(()) } else { Err("no issue is ignored on its own".to_owned()) }
}

fn has_ignored_rule(s: &Session) -> std::result::Result<(), String> {
    has_issue(s)?;
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    let v = &doc.validation;
    if v.issues.iter().any(|i| v.rule(i.rule_set, i.rule).is_some_and(|r| r.ignored)) { Ok(()) } else { Err("no rule is ignored".to_owned()) }
}

// ------------------------------------------------------------------------------------------------------------ the answers

/// The ids of the shapes of a page, nested ones too: what an issue's shape is looked for in.
fn ids_of_page(doc: &Document, page: u32) -> Option<HashSet<u32>> {
    let p = doc.page(page)?;
    let mut ids = HashSet::new();
    let mut stack: Vec<(&diacraft_doc::ShapeList, usize, usize)> = vec![(&p.shapes, 0, 1)];
    let mut seen = 0_usize;
    while let Some((list, at, depth)) = stack.pop() {
        let Some(shape) = list.get(at) else { continue };
        seen += 1;
        if seen > diacraft_doc::MAX_SHAPES_PER_PAGE {
            break;
        }
        stack.push((list, at + 1, depth));
        if !shape.del {
            ids.insert(shape.id);
        }
        if depth < diacraft_doc::MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0, depth + 1));
        }
    }
    Some(ids)
}

/// The fix an issue offers: the words of the action, the command and its params, or `None` where the rule has none.
fn fix_of(set: &RuleSet, rule: &Rule, issue: &Issue) -> Option<Value> {
    let connector_rule = (&*set.name_u == rule_sets::DIACRAFT_SET && &*rule.name_u == LOOSE_CONNECTOR_RULE)
        || (&*set.name_u == FLOWCHART_SET && &*rule.name_u == FLOWCHART_CONNECTOR_RULE);
    if connector_rule && let (Some(page), Some(shape)) = (issue.page, issue.shape) {
        return Some(json!({"action": "delete_connector", "command": "shape.delete", "params": {"ids": [shape], "page": page}}));
    }
    if rule_sets::is_overlap(set, rule) && issue.shape.is_some() {
        return Some(json!({"action": "select_both", "command": "process.issue_shapes", "params": {"issue": issue.id}}));
    }
    None
}

/// One issue as the answers give it.
fn issue_json(doc: &Document, issue: &Issue, pages: &mut HashMap<u32, Option<HashSet<u32>>>) -> Value {
    let v = &doc.validation;
    let found = v.rule_set(issue.rule_set).and_then(|s| s.rule(issue.rule).map(|r| (s, r)));
    let rule_ignored = found.is_some_and(|(_, r)| r.ignored);
    let ignored_by = if issue.ignored {
        json!("issue")
    } else if rule_ignored {
        json!("rule")
    } else {
        Value::Null
    };
    let note = match (found, issue.page, issue.shape) {
        (None, ..) => Some("not checked by DiaCraft"),
        (Some(_), Some(page), shape) => match pages.entry(page).or_insert_with(|| ids_of_page(doc, page)) {
            None => Some("page not found"),
            Some(ids) => match shape {
                Some(shape) if !ids.contains(&shape) => Some("shape not found"),
                _ => None,
            },
        },
        _ => None,
    };
    json!({
        "id": issue.id,
        "rule_set": issue.rule_set,
        "rule": issue.rule,
        "name_u": found.map(|(_, r)| &*r.name_u),
        "category": found.map(|(_, r)| &*r.category),
        "description": found.map(|(_, r)| &*r.description),
        "page": issue.page,
        "shape": issue.shape,
        "ignored": issue.ignored || rule_ignored,
        "ignored_by": ignored_by,
        "note": note,
        "fix": found.and_then(|(s, r)| fix_of(s, r, issue)),
    })
}

/// The issues a person sees, in the pane's order: those of the active rule sets, and the ones whose rule the drawing no longer holds. Ignored ones only when `with_ignored`.
fn listed(doc: &Document, with_ignored: bool) -> Vec<Value> {
    let v = &doc.validation;
    let mut pages: HashMap<u32, Option<HashSet<u32>>> = HashMap::new();
    v.issues
        .iter()
        .filter(|i| v.rule_set(i.rule_set).is_none_or(|s| s.enabled))
        .filter(|i| with_ignored || !(i.ignored || v.rule(i.rule_set, i.rule).is_some_and(|r| r.ignored)))
        .map(|i| issue_json(doc, i, &mut pages))
        .collect()
}

fn count_ignored(doc: &Document) -> usize {
    let v = &doc.validation;
    v.issues
        .iter()
        .filter(|i| v.rule_set(i.rule_set).is_none_or(|s| s.enabled))
        .filter(|i| i.ignored || v.rule(i.rule_set, i.rule).is_some_and(|r| r.ignored))
        .count()
}

fn rule_set_json(set: &RuleSet, issues: &[Arc<Issue>]) -> Value {
    let rules: Vec<Value> = set
        .rules
        .iter()
        .map(|r| {
            let (runs, why) = match validate::how_it_runs(set, r) {
                Runs::Expressions | Runs::Code => (true, None),
                Runs::No(why) => (false, Some(why)),
            };
            json!({
                "id": r.id, "name_u": &*r.name_u, "category": &*r.category, "description": &*r.description, "target": r.target, "ignored": r.ignored,
                "filter": &*r.filter, "test": &*r.test, "runs": runs, "why": why,
                "issues": issues.iter().filter(|i| i.rule_set == set.id && i.rule == r.id).count(),
            })
        })
        .collect();
    json!({
        "id": set.id, "name": &*set.name, "name_u": &*set.name_u, "description": &*set.description, "enabled": set.enabled, "hidden": set.hidden(), "rules": rules,
    })
}

fn rule_sets_answer(doc: &Document, only_active: bool) -> Vec<Value> {
    let v = &doc.validation;
    v.rule_sets.iter().filter(|s| !only_active || s.enabled).map(|s| rule_set_json(s, &v.issues)).collect()
}

// ------------------------------------------------------------------------------------------------------------ the commands

fn the_document<'s>(s: &'s Session, cmd: &str) -> Result<&'s Document> {
    s.document().ok_or_else(|| failed(cmd, "no document open"))
}

fn refused(cmd: &str, e: &diacraft_doc::ValidationError) -> EngineError {
    use diacraft_doc::ValidationError as E;
    match e {
        E::TooManyRuleSets | E::TooManyRules | E::TooManyIssues | E::TextTooLong | E::TotalTextTooLong | E::IdsExhausted => {
            failed(cmd, e.to_string())
        }
        E::DuplicateRuleSetId(_) | E::DuplicateRuleId { .. } | E::DuplicateIssueId(_) => failed(cmd, e.to_string()),
    }
}

fn check_diagram(s: &mut Session, _: &Value) -> Result<Value> {
    const ID: &str = "process.check_diagram";
    let now = s.now();
    let (checked, imported) = s.edit("Check Diagram", |doc| {
        let mut imported = false;
        if !doc.validation.rule_sets.iter().any(|set| set.enabled) {
            Arc::make_mut(&mut doc.validation).import_rule_set(rule_sets::diacraft()).map_err(|e| refused(ID, &e))?;
            imported = true;
        }
        let checked = validate::run(doc, now);
        // The check never makes more than the model holds, but a file may already hold nearly all it can.
        checked.validation.check().map_err(|e| refused(ID, &e))?;
        doc.validation = Arc::new(checked.validation.clone());
        Ok((checked, imported))
    })?;
    let doc = the_document(s, ID)?;
    let mut notes = checked.notes.clone();
    if imported {
        notes.insert(0, "this drawing had no active rule set, so the DiaCraft Rule Set was imported and checked".to_owned());
    }
    let hidden = count_ignored(doc);
    let shown = listed(doc, false).len();
    Ok(json!({
        "issues": shown,
        "ignored": hidden,
        "checked_targets": checked.targets,
        "cut": checked.cut.is_some(),
        "cut_reason": checked.cut.map(validate::Cut::words),
        "notes": notes,
        "rule_sets": rule_sets_answer(doc, true),
        "imported": imported,
        "last_validated": doc.validation.last_validated(),
    }))
}

fn issues(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.issues";
    let doc = the_document(s, ID)?;
    let with_ignored = optional_bool(p, "show_ignored", ID)?.unwrap_or_else(|| doc.validation.show_ignored());
    Ok(json!({
        "issues": listed(doc, with_ignored),
        "ignored": count_ignored(doc),
        "show_ignored": with_ignored,
        "last_validated": doc.validation.last_validated(),
        "rule_sets_active": doc.validation.rule_sets.iter().any(|set| set.enabled),
    }))
}

/// The position of the issue `id` in the list, or the refusal that says there is none.
fn find_issue(v: &Validation, id: u32, cmd: &str) -> Result<usize> {
    v.issues.iter().position(|i| i.id == id).ok_or_else(|| bad(cmd, format!("no issue has id {id}")))
}

/// Sets `Ignored` of an issue.
fn set_issue_ignored(s: &mut Session, label: &str, cmd: &str, id: u32, on: bool) -> Result<Value> {
    let changed = s.edit_if(label, |doc| {
        let at = find_issue(&doc.validation, id, cmd)?;
        let current = doc.validation.issues.get(at).map(|i| i.ignored);
        if on == current.unwrap_or(on) {
            if !on {
                return Err(bad(cmd, format!("issue {id} is not ignored on its own")));
            }
            return Ok((false, false));
        }
        if let Some(slot) = Arc::make_mut(&mut doc.validation).issues.get_mut(at) {
            Arc::make_mut(slot).ignored = on;
        }
        Ok((true, true))
    })?;
    Ok(json!({"issue": id, "ignored": on, "changed": changed}))
}

fn ignore_issue(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.ignore_issue";
    let id = required_u32(p, "issue", ID)?;
    set_issue_ignored(s, "Ignore This Issue", ID, id, true)
}

fn stop_ignoring_issue(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.stop_ignoring_issue";
    let id = required_u32(p, "issue", ID)?;
    set_issue_ignored(s, "Stop Ignoring Issue", ID, id, false)
}

/// Sets `Ignored` of the rule of an issue.
fn set_rule_ignored(s: &mut Session, label: &str, cmd: &str, id: u32, on: bool) -> Result<Value> {
    let changed = s.edit_if(label, |doc| {
        let at = find_issue(&doc.validation, id, cmd)?;
        let Some((set_id, rule_id)) = doc.validation.issues.get(at).map(|i| (i.rule_set, i.rule)) else { return Ok((false, false)) };
        let Some(rule) = doc.validation.rule(set_id, rule_id) else {
            return Err(failed(cmd, format!("the rule of issue {id} is not in this drawing")));
        };
        if rule.ignored == on {
            if !on {
                return Err(bad(cmd, format!("the rule of issue {id} is not ignored")));
            }
            return Ok((false, false));
        }
        let v = Arc::make_mut(&mut doc.validation);
        if let Some(set) = v.rule_sets.iter_mut().find(|s| s.id == set_id) {
            let set = Arc::make_mut(set);
            if let Some(r) = set.rules.iter_mut().find(|r| r.id == rule_id) {
                r.ignored = on;
            }
        }
        Ok((true, true))
    })?;
    Ok(json!({"issue": id, "rule_ignored": on, "changed": changed}))
}

fn ignore_rule(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.ignore_rule";
    let id = required_u32(p, "issue", ID)?;
    set_rule_ignored(s, "Ignore Rule", ID, id, true)
}

fn stop_ignoring_rule(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.stop_ignoring_rule";
    let id = required_u32(p, "issue", ID)?;
    set_rule_ignored(s, "Stop Ignoring Rule", ID, id, false)
}

fn show_ignored(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.show_ignored";
    let on = optional_bool(p, "on", ID)?.ok_or_else(|| bad(ID, "missing `on`"))?;
    let changed = s.edit_if("Show Ignored Issues", |doc| {
        if doc.validation.show_ignored() == on {
            return Ok((false, false));
        }
        Arc::make_mut(&mut doc.validation).properties_mut().show_ignored = Some(on);
        Ok((true, true))
    })?;
    Ok(json!({"show_ignored": on, "changed": changed}))
}

fn rule_sets_command(s: &mut Session, _: &Value) -> Result<Value> {
    let doc = the_document(s, "process.rule_sets")?;
    Ok(json!({"rule_sets": rule_sets_answer(doc, false)}))
}

fn rule_set_enable(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.rule_set_enable";
    let id = required_u32(p, "rule_set", ID)?;
    let on = optional_bool(p, "enabled", ID)?.ok_or_else(|| bad(ID, "missing `enabled`"))?;
    let changed = s.edit_if("Rules to Check", |doc| {
        let Some(current) = doc.validation.rule_set(id).map(|set| set.enabled) else { return Err(bad(ID, format!("no rule set has id {id}"))) };
        if current == on {
            return Ok((false, false));
        }
        if let Some(set) = Arc::make_mut(&mut doc.validation).rule_sets.iter_mut().find(|s| s.id == id) {
            Arc::make_mut(set).enabled = on;
        }
        Ok((true, true))
    })?;
    Ok(json!({"rule_set": id, "enabled": on, "changed": changed}))
}

/// The rule sets a drawing on disk holds, all of them.
fn sets_of_file(path: &str, cmd: &str) -> Result<Vec<RuleSet>> {
    let mut other = Session::new();
    other
        .execute("file.open", &json!({"path": path}))
        .map_err(|e| failed(cmd, format!("the drawing could not be opened to take its rule sets: {e}")))?;
    let doc = other.document().ok_or_else(|| failed(cmd, "the drawing could not be opened to take its rule sets"))?;
    if doc.validation.rule_sets.is_empty() {
        return Err(failed(cmd, "that drawing holds no rule set"));
    }
    Ok(doc.validation.rule_sets.iter().map(|s| (**s).clone()).collect())
}

fn import_rules(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.import_rules";
    let from = required_text(p, "from", ID)?;
    let sets: Vec<RuleSet> = match from {
        "flowchart" => vec![rule_sets::flowchart()],
        "diacraft" => vec![rule_sets::diacraft()],
        path => sets_of_file(path, ID)?,
    };
    let ids = s.edit("Import Rules", |doc| {
        let v = Arc::make_mut(&mut doc.validation);
        let mut ids = Vec::new();
        for set in sets {
            let name_u = set.name_u.clone();
            let name = set.name.clone();
            let id = v.import_rule_set(set).map_err(|e| refused(ID, &e))?;
            ids.push(json!({"id": id, "name_u": &*name_u, "name": &*name}));
        }
        Ok(ids)
    })?;
    let doc = the_document(s, ID)?;
    Ok(json!({"imported": ids, "rule_sets": rule_sets_answer(doc, false)}))
}

fn issue_shapes(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.issue_shapes";
    let id = required_u32(p, "issue", ID)?;
    let doc = the_document(s, ID)?;
    let at = find_issue(&doc.validation, id, ID)?;
    let Some(issue) = doc.validation.issues.get(at) else { return Err(bad(ID, format!("no issue has id {id}"))) };
    let mut shapes: Vec<u32> = Vec::new();
    if let (Some(page), Some(shape)) = (issue.page, issue.shape) {
        let overlapping = doc
            .validation
            .rule_set(issue.rule_set)
            .and_then(|set| doc.validation.rule(issue.rule_set, issue.rule).map(|r| rule_sets::is_overlap(set, r)));
        shapes.push(shape);
        if overlapping == Some(true) {
            let with = overlap::overlapping_with(doc, page, shape);
            // In the page's order: the shape and those it overlaps, each once.
            let mut ordered: Vec<u32> = Vec::new();
            if let Some(p) = doc.page(page) {
                for sh in p.shapes.iter() {
                    if sh.id == shape || with.contains(&sh.id) {
                        ordered.push(sh.id);
                    }
                }
            }
            if !ordered.is_empty() {
                shapes = ordered;
            }
        }
    }
    Ok(json!({"page": issue.page, "shape": issue.shape, "shapes": shapes}))
}
