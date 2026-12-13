//! Check Diagram: the rules of a drawing's active rule sets worked out on its targets, and the
//! issues they raise. The model is `diacraft_doc::Validation`; the commands are `cmd/process.rs`; the rule sets DiaCraft ships are [`rule_sets`].
//!
//! **The evaluation.** [`run`] reads the drawing and gives the validation it would hold after a check; it changes nothing (the command puts the result in the model, in one undo step).
//!
//! * **Which rules.** Every rule of every set that is enabled. A rule is *run* when it is `OverlappingShapes` of the DiaCraft Rule Set (served by code, [`crate::draw::overlap`]), or when its
//!   expressions are not both empty and every function they call is one the evaluator has or one that only acts ([`diacraft_calc::knows_function`], [`diacraft_calc::is_action_function`]). **Any other
//!   rule is not run**: its issues in the file are kept as they are, and [`how_it_runs`] says why.
//! * **Which targets.** A rule's target kind says: 0 the top-level shapes of every foreground page (a deleted-member marker and a guide are no target), 1 every foreground page, 2 the document.
//!   A background page and the masters are not looked at. A shape on a locked layer or on a hidden layer is checked.
//! * **What a target does.** The filter is worked out on the target's sheet: only TRUE (or a number that is not 0) makes the rule apply, and a filter that cannot be worked out, or an empty one with a
//!   test, applies (an empty filter says nothing against the target; a filter that is an error says the rule does not apply). The test is worked out next: FALSE (or 0) raises an issue, and a
//!   test that cannot be worked out raises one too. An empty test raises none.
//! * **Cost and cuts.** One evaluation, with its own step budget, for each rule: its lookups (the glue of a page, the ties of a shape) are shared between its targets. A rule that runs
//!   the budget out stops at that target (counted as failed for a test and as not applying for a filter) and its remaining targets are not looked at, and `notes` names the rule. The
//!   check as a whole stops at [`MAX_ISSUES`] issues, [`MAX_TARGETS`] targets and [`MAX_CHECK_STEPS`] steps (each rule is given what is left, at most one evaluation's budget) and says
//!   so ([`Cut`]); a page's overlapping shapes are measured once in a check.
//! * **What it keeps.** An issue raised again for the same rule, page and shape keeps its `ID`, its `Ignored` and what the file kept on it; an issue of a rule that was run and is not raised
//!   now is gone; the issues of a rule that was not run, of a set that is not active and of a rule the model no longer has stay as they are.

pub mod rule_sets;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::{Budget, Evaluation, Expression, Value as Calc, is_action_function, knows_function};
use diacraft_doc::{Document, Issue, Properties, Rule, RuleSet, ShapeRef, ShapeType, SheetRef, Validation};

use crate::draw::overlap;

/// The most issues one check raises.
pub const MAX_ISSUES: usize = 10_000;
/// The most targets one check looks at, over all its rules. A rule counts one target at least, whatever its target list holds.
pub const MAX_TARGETS: usize = 400_000;
/// The most evaluation steps one check spends, over all its rules: five times what one evaluation may spend. Each rule gets what is left, at most one evaluation's
/// budget, so that a file of 20,000 rules cannot make a check 20,000 evaluations long.
pub const MAX_CHECK_STEPS: u64 = Budget::DEFAULT_STEPS.saturating_mul(5);

/// Why a check stopped before it had looked at everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    Issues,
    Targets,
    /// The check spent [`MAX_CHECK_STEPS`].
    Work,
    /// No issue number was left to give a new issue.
    Ids,
}

impl Cut {
    /// The words of `cut_reason`.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Cut::Issues => "the check raised 10000 issues and stopped",
            Cut::Targets => "the check looked at 400000 targets and stopped",
            Cut::Work => "the check did all the work it may do and stopped",
            Cut::Ids => "no issue number was left, and the check raised no more issues",
        }
    }
}

/// How a rule is run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Runs {
    /// By its filter and test expressions.
    Expressions,
    /// By code: `OverlappingShapes`.
    Code,
    /// Not at all, and why.
    No(String),
}

/// How DiaCraft runs the rule `rule` of `set`.
#[must_use]
pub fn how_it_runs(set: &RuleSet, rule: &Rule) -> Runs {
    if rule_sets::is_overlap(set, rule) {
        return Runs::Code;
    }
    if rule.filter.trim().is_empty() && rule.test.trim().is_empty() {
        return Runs::No("its expressions are empty, which only code can serve, and DiaCraft has none for this rule".to_owned());
    }
    for text in [&rule.filter, &rule.test] {
        for name in Expression::parse(text).function_names() {
            if !(knows_function(&name) || is_action_function(&name)) {
                return Runs::No(format!("it calls {}, a function DiaCraft does not have", name.to_ascii_uppercase()));
            }
        }
    }
    Runs::Expressions
}

/// What a check made.
#[derive(Debug)]
pub struct Checked {
    /// The validation after the check: the rule sets as they were, the issues as the module documentation says, and the time of the check.
    pub validation: Validation,
    /// How many issues the rules that were run raised (the ignored ones too).
    pub raised: usize,
    /// How many targets were looked at.
    pub targets: usize,
    /// Why the check stopped early, if it did.
    pub cut: Option<Cut>,
    /// What the answer says besides: a rule that was not run, a rule stopped at its budget.
    pub notes: Vec<String>,
    /// How many rules were run.
    pub rules_run: usize,
}

/// A thing a rule is worked out on.
struct Target {
    page: Option<u32>,
    shape: Option<u32>,
    sheet: SheetRef,
}

/// The targets of a rule of the kind `kind` (0 shapes, 1 pages, 2 the document).
fn targets_of(doc: &Document, kind: u32) -> Vec<Target> {
    let mut out = Vec::new();
    match kind {
        0 => {
            for page in doc.pages.iter().filter(|p| !p.background) {
                let owner = diacraft_doc::Owner::Page(page.id);
                for (i, shape) in page.shapes.iter().enumerate() {
                    let Ok(index) = u32::try_from(i) else { break };
                    if shape.del || shape.kind == ShapeType::Guide {
                        continue;
                    }
                    out.push(Target { page: Some(page.id), shape: Some(shape.id), sheet: SheetRef::Shape(ShapeRef::top(owner, index)) });
                }
            }
        }
        1 => out.extend(doc.pages.iter().filter(|p| !p.background).map(|p| Target { page: Some(p.id), shape: None, sheet: SheetRef::Page(p.id) })),
        2 => out.push(Target { page: None, shape: None, sheet: SheetRef::Document }),
        _ => {}
    }
    out
}

/// Whether a value says TRUE: a Boolean, or a number that is not 0.
fn is_true(v: &Calc) -> bool {
    match v {
        Calc::Bool(b) => *b,
        Calc::Number(q) => q.stored != 0.0 && !q.stored.is_nan(),
        _ => false,
    }
}

/// What a rule found: the pages and shapes of its issues, in order, and whether it stopped at its budget.
struct Found {
    at: Vec<(Option<u32>, Option<u32>)>,
    stopped: Option<String>,
    /// The steps the rule's evaluation spent.
    used: u64,
}

/// Works the filter and test of a rule out on its targets, within `steps` evaluation steps.
fn expressions(doc: &Document, rule: &Rule, targets: &[Target], raised_so_far: usize, steps: u64) -> Found {
    let (filter, test) = (Expression::parse(&rule.filter), Expression::parse(&rule.test));
    let filter = (!rule.filter.trim().is_empty()).then_some(filter);
    let test = (!rule.test.trim().is_empty()).then_some(test);
    let mut ev = Evaluation::new(doc, Budget { steps, ..Budget::default() });
    let mut found = Found { at: Vec::new(), stopped: None, used: 0 };
    for t in targets {
        if raised_so_far.saturating_add(found.at.len()) >= MAX_ISSUES {
            break;
        }
        // A filter that cannot be worked out (an error, text) does not apply the rule to the target; one that is FALSE does not either.
        if let Some(f) = &filter {
            let applies = is_true(&ev.evaluate(&t.sheet, f));
            if ev.exhausted() {
                found.stopped = Some(format!("{} (its filter ran out of work)", describe(t)));
                break;
            }
            if !applies {
                continue;
            }
        }
        let Some(test) = &test else { continue };
        let value = ev.evaluate(&t.sheet, test);
        if ev.exhausted() {
            // The test counts as failed for the target it stopped on.
            found.at.push((t.page, t.shape));
            found.stopped = Some(format!("{} (its test ran out of work)", describe(t)));
            break;
        }
        // FALSE raises an issue, and so does a test that cannot be worked out: only TRUE passes.
        if !is_true(&value) {
            found.at.push((t.page, t.shape));
        }
    }
    found.used = steps.saturating_sub(ev.steps_left());
    found
}

/// A target in words, for a note.
fn describe(t: &Target) -> String {
    match (t.page, t.shape) {
        (Some(p), Some(s)) => format!("on shape {s} of page {p}"),
        (Some(p), None) => format!("on page {p}"),
        _ => "on the document".to_owned(),
    }
}

/// The pages and shapes of the issues one rule raised.
type Places = Vec<(Option<u32>, Option<u32>)>;
/// What each rule raised, by the number of its set and its own.
type Raised = HashMap<(u32, u32), Places>;

/// The key of an issue: the rule set, the rule, the page and the shape.
type Key = (u32, u32, Option<u32>, Option<u32>);

/// Checks the drawing against the active rule sets of its validation and gives the validation after the check. The drawing is not changed.
#[must_use]
pub fn run(doc: &Document, now: Option<i64>) -> Checked {
    let old = &*doc.validation;
    let mut notes: Vec<String> = Vec::new();
    let mut found: Raised = HashMap::new();
    let (mut raised, mut targets_seen, mut cut, mut rules_run) = (0_usize, 0_usize, None, 0_usize);
    let mut cache: HashMap<u32, Vec<Target>> = HashMap::new();
    // A page's overlapping shapes are measured once in a check, however many rule sets serve the rule.
    let mut overlaps: HashMap<u32, (Vec<u32>, bool)> = HashMap::new();
    let mut steps_left = MAX_CHECK_STEPS;
    'sets: for set in old.rule_sets.iter().filter(|s| s.enabled) {
        for rule in &set.rules {
            let how = how_it_runs(set, rule);
            if let Runs::No(why) = &how {
                notes.push(format!("the rule {} of {} is not checked by DiaCraft: {why}", rule.name_u, set.name_u));
                continue;
            }
            if raised >= MAX_ISSUES {
                cut = Some(Cut::Issues);
                break 'sets;
            }
            if let Runs::Code = how {
                let mut at: Vec<(Option<u32>, Option<u32>)> = Vec::new();
                for page in doc.pages.iter().filter(|p| !p.background) {
                    targets_seen = targets_seen.saturating_add(page.shapes.len());
                    if targets_seen > MAX_TARGETS {
                        cut = Some(Cut::Targets);
                        break 'sets;
                    }
                    let (shapes, page_cut) = overlaps
                        .entry(page.id)
                        .or_insert_with(|| {
                            let measured = overlap::overlapping(doc, page.id);
                            (measured.shapes, measured.cut)
                        })
                        .clone();
                    if page_cut {
                        notes.push(format!(
                            "page {} holds more pairs of shapes than the check of overlapping shapes measures, and it stopped there",
                            page.id
                        ));
                    }
                    at.extend(shapes.into_iter().map(|id| (Some(page.id), Some(id))));
                }
                let room = MAX_ISSUES.saturating_sub(raised);
                if at.len() > room {
                    at.truncate(room);
                    cut = Some(Cut::Issues);
                }
                raised += at.len();
                rules_run += 1;
                found.insert((set.id, rule.id), at);
                if cut.is_some() {
                    break 'sets;
                }
                continue;
            }
            let targets = cache.entry(rule.target).or_insert_with(|| targets_of(doc, rule.target));
            targets_seen = targets_seen.saturating_add(targets.len().max(1));
            if targets_seen > MAX_TARGETS {
                cut = Some(Cut::Targets);
                break 'sets;
            }
            let given = steps_left.min(Budget::DEFAULT_STEPS);
            if given == 0 {
                cut = Some(Cut::Work);
                break 'sets;
            }
            let result = expressions(doc, rule, &targets[..], raised, given);
            steps_left = steps_left.saturating_sub(result.used.max(1));
            if let Some(stopped) = &result.stopped {
                notes.push(format!("the rule {} of {} ran out of work and stopped {stopped}", rule.name_u, set.name_u));
            }
            raised += result.at.len();
            rules_run += 1;
            found.insert((set.id, rule.id), result.at);
        }
    }
    let (validation, out_of_ids) = merge(old, &found, now);
    if out_of_ids {
        cut = cut.or(Some(Cut::Ids));
    }
    Checked { validation, raised, targets: targets_seen, cut, notes, rules_run }
}

/// The validation after a check: see the module documentation, "What it keeps". A new issue takes the next number no issue has; when none is left, the check raises no more
/// and the second value is true. Every lookup is by a map, so the work grows with the issues and the rules, never with their product.
fn merge(old: &Validation, found: &Raised, now: Option<i64>) -> (Validation, bool) {
    let by_key: HashMap<Key, &Arc<Issue>> = old.issues.iter().map(|i| ((i.rule_set, i.rule, i.page, i.shape), i)).collect();
    let mut by_rule: HashMap<(u32, u32), Vec<&Arc<Issue>>> = HashMap::new();
    for issue in &old.issues {
        by_rule.entry((issue.rule_set, issue.rule)).or_default().push(issue);
    }
    let taken: HashSet<u32> = old.issues.iter().map(|i| i.id).collect();
    let mut next_id = old.next_issue_id().ok();
    let mut out_of_ids = false;
    let mut used: HashSet<u32> = HashSet::new();
    let mut issues: Vec<Arc<Issue>> = Vec::new();
    let mut known_rules: HashSet<(u32, u32)> = HashSet::new();
    for set in &old.rule_sets {
        for rule in &set.rules {
            known_rules.insert((set.id, rule.id));
            match found.get(&(set.id, rule.id)) {
                Some(raised) => {
                    for (page, shape) in raised {
                        let key = (set.id, rule.id, *page, *shape);
                        if let Some(kept) = by_key.get(&key)
                            && used.insert(kept.id)
                        {
                            issues.push(Arc::clone(kept));
                            continue;
                        }
                        // The next number that is free: `next_id` only grows, so the numbers skipped over a whole check are at most those the issues hold.
                        let id = loop {
                            let Some(n) = next_id else { break None };
                            next_id = n.checked_add(1);
                            if !used.contains(&n) && !taken.contains(&n) {
                                break Some(n);
                            }
                        };
                        let Some(id) = id else {
                            out_of_ids = true;
                            break;
                        };
                        used.insert(id);
                        issues.push(Arc::new(Issue { id, page: *page, shape: *shape, rule_set: set.id, rule: rule.id, ..Issue::default() }));
                    }
                }
                None => {
                    for kept in by_rule.get(&(set.id, rule.id)).map_or(&[][..], Vec::as_slice) {
                        used.insert(kept.id);
                        issues.push(Arc::clone(kept));
                    }
                }
            }
        }
    }
    // The issues of a rule the model no longer has are the file's, and stay.
    for kept in old.issues.iter().filter(|i| !known_rules.contains(&(i.rule_set, i.rule))) {
        issues.push(Arc::clone(kept));
    }
    let mut validation = old.clone();
    validation.issues = issues;
    let stamp = now.and_then(diacraft_calc::utc_iso).unwrap_or_else(|| "1970-01-01T00:00:00Z".to_owned());
    let properties = validation.properties.get_or_insert_with(Properties::default);
    properties.last_validated = Some(Arc::from(stamp.as_str()));
    (validation, out_of_ids)
}
