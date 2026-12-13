//! The validation of a document: the rule sets a drawing is checked against, and the issues the last check raised.
//!
//! The VSDX validation part is a `Validation` root with `ValidationProperties` (`LastValidated`, `ShowIgnored`), `RuleSets` (each
//! `RuleSet` with `ID`, `Name`, `NameU`, `Description`, `Enabled`, an optional `RuleSetFlags` with `Hidden`, and its `Rule` elements with `ID`, `NameU`, `Category`, `Description`,
//! `RuleTarget`, `Ignored`, a `RuleFilter` and a `RuleTest`) and `Issues` (each `Issue` with `ID`, `Ignored`, an `IssueTarget` with `PageID` and `ShapeID`, and a `RuleInfo` with `RuleSetID`
//! and `RuleID`). What each is for. This is that part as data: every attribute and element the model has no field for stays in the
//! `kept` of the record it was on (a record is the root, a rule set, a rule or an issue: the three small elements of the part that carry no more than a few attributes are refused in
//! words when they hold more, and the part then stays bytes), and nothing here parses or checks an expression (the engine does that).
//!
//! **The model.** [`Validation`] is one value a document holds behind an `Arc` ([`crate::Document::validation`]): a clone takes one count, and an edit copies the one rule set or issue
//! it changes. The caps are project rules (no spec gives them): [`MAX_RULE_SETS`], [`MAX_RULES`], [`MAX_ISSUES`], [`MAX_EXPRESSION_BYTES`] and [`MAX_VALIDATION_TEXT_BYTES`]. They hold at each door:
//! [`Validation::check`] is the one a file enters by (the readers of the three formats), and [`Validation::import_rule_set`] and [`Validation::add_issue`] are the engine's.
//!
//! **New ids** are one more than the highest in use ([`Validation::next_rule_set_id`], [`Validation::next_issue_id`]).

use std::collections::HashSet;
use std::sync::Arc;

use crate::package::Kept;

/// Most rule sets a document holds: 1,000. A project rule: a real drawing holds one to four.
pub const MAX_RULE_SETS: usize = 1_000;

/// Most rules a document holds, all rule sets together: 20,000. A project rule.
pub const MAX_RULES: usize = 20_000;

/// Most issues a document holds: 100,000. A project rule (a check raises at most 10,000; a file may hold more).
pub const MAX_ISSUES: usize = 100_000;

/// Most bytes of one expression, name, category or description: 64 KiB. A project rule.
pub const MAX_EXPRESSION_BYTES: usize = 64 * 1024;

/// Most bytes of text between all the rule sets and rules of a document: 32 MiB. A project rule.
pub const MAX_VALIDATION_TEXT_BYTES: usize = 32 * 1024 * 1024;

/// What can be wrong with a validation, a rule set or an issue.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("a document holds at most {max} rule sets", max = MAX_RULE_SETS)]
    TooManyRuleSets,
    #[error("a document holds at most {max} rules", max = MAX_RULES)]
    TooManyRules,
    #[error("a document holds at most {max} issues", max = MAX_ISSUES)]
    TooManyIssues,
    #[error("a name, category, description or expression must be at most {max} bytes", max = MAX_EXPRESSION_BYTES)]
    TextTooLong,
    #[error("the rule sets of a document hold at most {max} bytes of text between them", max = MAX_VALIDATION_TEXT_BYTES)]
    TotalTextTooLong,
    #[error("rule set id {0} is used by more than one rule set")]
    DuplicateRuleSetId(u32),
    #[error("rule id {rule} is used twice in rule set {set}")]
    DuplicateRuleId { set: u32, rule: u32 },
    #[error("issue id {0} is used by more than one issue")]
    DuplicateIssueId(u32),
    #[error("no ids are left")]
    IdsExhausted,
}

/// `ValidationProperties`: the time of the last check and whether ignored issues show. A part whose element has an attribute or an element beside these two is not read into the model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Properties {
    /// `LastValidated`, as the file gave it (an optional attribute: 85 of 91 sample files omit it). Written by DiaCraft as `2031-03-07T20:05:09Z`.
    pub last_validated: Option<Arc<str>>,
    /// `ShowIgnored`; `None` is the attribute left out, and ignored issues do not show.
    pub show_ignored: Option<bool>,
}

/// One `Rule`: what it is called, what it tests and on what.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rule {
    /// `ID`.
    pub id: u32,
    /// `NameU`.
    pub name_u: Arc<str>,
    /// `Category`: the text of the Category column.
    pub category: Arc<str>,
    /// `Description`: the text of the Rule column.
    pub description: Arc<str>,
    /// `RuleTarget`: 0 shapes, 1 pages, 2 the document.
    pub target: u32,
    /// `Ignored`: the rule's issues are still made, and hidden.
    pub ignored: bool,
    /// The text of `RuleFilter`: whether the rule applies to a target. Empty with an empty `test` is a rule served by code.
    pub filter: Arc<str>,
    /// The text of `RuleTest`: a FALSE result raises an issue.
    pub test: Arc<str>,
    /// The other attributes and elements inside.
    pub kept: Kept,
}

/// One `RuleSet`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuleSet {
    /// `ID`.
    pub id: u32,
    pub name: Arc<str>,
    pub name_u: Arc<str>,
    pub description: Arc<str>,
    /// `Enabled`: an active set; only active sets are checked.
    pub enabled: bool,
    /// `RuleSetFlags`' `Hidden` (a hidden set is not in Rules to Check); `None` is the element left out.
    pub hidden: Option<bool>,
    pub rules: Vec<Rule>,
    /// The other attributes and elements inside.
    pub kept: Kept,
}

impl RuleSet {
    /// Whether the set is hidden from Rules to Check.
    pub fn hidden(&self) -> bool {
        self.hidden.unwrap_or(false)
    }

    /// The rule with `id`.
    pub fn rule(&self, id: u32) -> Option<&Rule> {
        self.rules.iter().find(|r| r.id == id)
    }
}

/// One `Issue`: a rule that a target failed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Issue {
    /// `ID`.
    pub id: u32,
    /// `Ignored`.
    pub ignored: bool,
    /// `IssueTarget`'s `PageID`; `None` for an issue of the document.
    pub page: Option<u32>,
    /// `IssueTarget`'s `ShapeID`; `None` for an issue of a page or the document.
    pub shape: Option<u32>,
    /// `RuleInfo`'s `RuleSetID`.
    pub rule_set: u32,
    /// `RuleInfo`'s `RuleID`.
    pub rule: u32,
    /// The other attributes and elements inside.
    pub kept: Kept,
}

/// The validation of a document: see the module documentation.
#[derive(Clone, Debug, Default)]
pub struct Validation {
    /// The name of the package part the validation was read from, as the package gave it: **the one part a save into that package rewrites** (a relationship alone leads wherever a file says).
    /// `None` for a validation that was not read from a package part. Not content: two validations that differ in it only are equal.
    pub part: Option<Arc<str>>,
    /// `ValidationProperties`, when the part has the element.
    pub properties: Option<Properties>,
    /// The rule sets, in file order. The `RuleSets` element is written whenever the part is.
    pub rule_sets: Vec<Arc<RuleSet>>,
    /// The issues, in file order. The `Issues` element is written whenever the part is.
    pub issues: Vec<Arc<Issue>>,
    /// The root's other attributes (`xml:space` and the namespace declarations among them) and the elements inside that the model has no field for.
    pub kept: Kept,
}

impl PartialEq for Validation {
    fn eq(&self, other: &Validation) -> bool {
        // The part's name is where a package keeps the validation, not what it says.
        self.properties == other.properties && self.rule_sets == other.rule_sets && self.issues == other.issues && self.kept == other.kept
    }
}

impl Eq for Validation {}

/// The bytes of text a rule set and its rules hold.
fn set_bytes(set: &RuleSet) -> u64 {
    let own = set.name.len() + set.name_u.len() + set.description.len();
    let rules: usize = set.rules.iter().map(|r| r.name_u.len() + r.category.len() + r.description.len() + r.filter.len() + r.test.len()).sum();
    (own as u64).saturating_add(rules as u64)
}

/// Whether one text is within the cap of a single text.
fn within(text: &str) -> bool {
    text.len() <= MAX_EXPRESSION_BYTES
}

impl Validation {
    /// An empty validation: no part, no set, no issue.
    pub fn new() -> Validation {
        Validation::default()
    }

    /// Whether the document holds nothing of a validation: no rule set, no issue and nothing kept. A document that holds none writes no validation part (unless one was read, `part`).
    pub fn is_empty(&self) -> bool {
        self.properties.is_none() && self.rule_sets.is_empty() && self.issues.is_empty() && self.kept == Kept::default()
    }

    /// How many rules, all sets together.
    pub fn rule_count(&self) -> usize {
        self.rule_sets.iter().map(|s| s.rules.len()).sum()
    }

    /// The rule set with `id`.
    pub fn rule_set(&self, id: u32) -> Option<&Arc<RuleSet>> {
        self.rule_sets.iter().find(|s| s.id == id)
    }

    /// The rule set whose `NameU` is `name_u`, matched exactly.
    pub fn rule_set_named(&self, name_u: &str) -> Option<&Arc<RuleSet>> {
        self.rule_sets.iter().find(|s| &*s.name_u == name_u)
    }

    /// The rule `rule` of the set `set`.
    pub fn rule(&self, set: u32, rule: u32) -> Option<&Rule> {
        self.rule_set(set).and_then(|s| s.rule(rule))
    }

    /// The issue with `id`.
    pub fn issue(&self, id: u32) -> Option<&Arc<Issue>> {
        self.issues.iter().find(|i| i.id == id)
    }

    /// Whether ignored issues show.
    pub fn show_ignored(&self) -> bool {
        self.properties.as_ref().and_then(|p| p.show_ignored).unwrap_or(false)
    }

    /// The time of the last check as the file gave it, or `None`.
    pub fn last_validated(&self) -> Option<&str> {
        self.properties.as_ref().and_then(|p| p.last_validated.as_deref())
    }

    /// The properties to write to, made if the part has none.
    pub fn properties_mut(&mut self) -> &mut Properties {
        self.properties.get_or_insert_with(Properties::default)
    }

    /// The id a new rule set takes: one more than the highest in use.
    ///
    /// # Errors
    /// [`ValidationError::IdsExhausted`] when the highest is `u32::MAX`.
    pub fn next_rule_set_id(&self) -> Result<u32, ValidationError> {
        self.rule_sets.iter().map(|s| s.id).max().map_or(Ok(1), |m| m.checked_add(1).ok_or(ValidationError::IdsExhausted))
    }

    /// The id a new issue takes: one more than the highest in use.
    ///
    /// # Errors
    /// [`ValidationError::IdsExhausted`] when the highest is `u32::MAX`.
    pub fn next_issue_id(&self) -> Result<u32, ValidationError> {
        self.issues.iter().map(|i| i.id).max().map_or(Ok(1), |m| m.checked_add(1).ok_or(ValidationError::IdsExhausted))
    }

    /// Checks every cap and every id once. A reader of a file keeps the part as bytes when this fails.
    ///
    /// # Errors
    /// The first cap passed, or an id used twice.
    pub fn check(&self) -> Result<(), ValidationError> {
        if self.rule_sets.len() > MAX_RULE_SETS {
            return Err(ValidationError::TooManyRuleSets);
        }
        if self.issues.len() > MAX_ISSUES {
            return Err(ValidationError::TooManyIssues);
        }
        let mut rules = 0_usize;
        let mut bytes = 0_u64;
        let mut set_ids: HashSet<u32> = HashSet::with_capacity(self.rule_sets.len());
        for set in &self.rule_sets {
            if !set_ids.insert(set.id) {
                return Err(ValidationError::DuplicateRuleSetId(set.id));
            }
            rules = rules.saturating_add(set.rules.len());
            if rules > MAX_RULES {
                return Err(ValidationError::TooManyRules);
            }
            if !(within(&set.name) && within(&set.name_u) && within(&set.description)) {
                return Err(ValidationError::TextTooLong);
            }
            let mut rule_ids: HashSet<u32> = HashSet::with_capacity(set.rules.len());
            for r in &set.rules {
                if !rule_ids.insert(r.id) {
                    return Err(ValidationError::DuplicateRuleId { set: set.id, rule: r.id });
                }
                if !(within(&r.name_u) && within(&r.category) && within(&r.description) && within(&r.filter) && within(&r.test)) {
                    return Err(ValidationError::TextTooLong);
                }
            }
            bytes = bytes.saturating_add(set_bytes(set));
            if bytes > MAX_VALIDATION_TEXT_BYTES as u64 {
                return Err(ValidationError::TotalTextTooLong);
            }
        }
        let mut issue_ids: HashSet<u32> = HashSet::with_capacity(self.issues.len());
        for issue in &self.issues {
            if !issue_ids.insert(issue.id) {
                return Err(ValidationError::DuplicateIssueId(issue.id));
            }
        }
        Ok(())
    }

    /// Imports a rule set: a set whose `NameU` the document holds **replaces** it in place, keeping its id; any other is added at the end with a new id. The rules take the
    /// ids 1, 2, 3 and so on in order, so that the same set imported again is the same set, and the issues that name a rule it still has stay. Issues that name a rule it no longer has go.
    /// Returns the id of the set. Nothing changes when this fails.
    ///
    /// # Errors
    /// A cap passed or no id left.
    pub fn import_rule_set(&mut self, mut set: RuleSet) -> Result<u32, ValidationError> {
        let at = self.rule_sets.iter().position(|s| s.name_u == set.name_u);
        let id = match at.and_then(|i| self.rule_sets.get(i)) {
            Some(old) => old.id,
            None => self.next_rule_set_id()?,
        };
        set.id = id;
        for (place, rule) in set.rules.iter_mut().enumerate() {
            rule.id = u32::try_from(place).ok().and_then(|p| p.checked_add(1)).ok_or(ValidationError::IdsExhausted)?;
        }
        let mut next = self.clone();
        match at {
            Some(i) => {
                if let Some(slot) = next.rule_sets.get_mut(i) {
                    *slot = Arc::new(set);
                }
                let kept: Vec<Arc<Issue>> =
                    next.issues.iter().filter(|issue| issue.rule_set != id || next.rule(id, issue.rule).is_some()).cloned().collect();
                next.issues = kept;
            }
            None => next.rule_sets.push(Arc::new(set)),
        }
        next.check()?;
        *self = next;
        Ok(id)
    }

    /// Adds an issue at the end with a new id, and returns the id.
    ///
    /// # Errors
    /// [`ValidationError::TooManyIssues`] or no id left. Nothing changes then.
    pub fn add_issue(&mut self, mut issue: Issue) -> Result<u32, ValidationError> {
        if self.issues.len() >= MAX_ISSUES {
            return Err(ValidationError::TooManyIssues);
        }
        let id = self.next_issue_id()?;
        issue.id = id;
        self.issues.push(Arc::new(issue));
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(name: &str) -> Rule {
        Rule { name_u: Arc::from(name), description: Arc::from(name), filter: Arc::from("TRUE"), test: Arc::from("TRUE"), ..Rule::default() }
    }

    fn set(name_u: &str, rules: &[&str]) -> RuleSet {
        RuleSet {
            name: Arc::from(name_u),
            name_u: Arc::from(name_u),
            enabled: true,
            rules: rules.iter().map(|r| rule(r)).collect(),
            ..RuleSet::default()
        }
    }

    #[test]
    fn an_empty_validation_is_empty_and_holds_no_id() {
        let v = Validation::new();
        assert!(v.is_empty());
        assert_eq!(v.next_rule_set_id(), Ok(1));
        assert_eq!(v.next_issue_id(), Ok(1));
    }

    #[test]
    fn the_part_name_is_not_content() {
        let a = Validation { part: Some(Arc::from("/x/validation.xml")), ..Validation::default() };
        assert_eq!(a, Validation::default());
    }

    #[test]
    fn importing_the_same_set_twice_leaves_one_set_with_the_same_ids() {
        let mut v = Validation::new();
        let first = v.import_rule_set(set("Flow", &["A", "B"])).unwrap();
        let again = v.import_rule_set(set("Flow", &["A", "B"])).unwrap();
        assert_eq!(first, again);
        assert_eq!(v.rule_sets.len(), 1);
        assert_eq!(v.rule_sets[0].rules.iter().map(|r| r.id).collect::<Vec<_>>(), vec![1, 2]);
    }

    #[test]
    fn a_replaced_set_keeps_the_issues_of_the_rules_it_still_has() {
        let mut v = Validation::new();
        let id = v.import_rule_set(set("Flow", &["A", "B"])).unwrap();
        v.add_issue(Issue { rule_set: id, rule: 1, ..Issue::default() }).unwrap();
        v.add_issue(Issue { rule_set: id, rule: 2, ..Issue::default() }).unwrap();
        v.import_rule_set(set("Flow", &["A"])).unwrap();
        assert_eq!(v.issues.len(), 1);
        assert_eq!(v.issues[0].rule, 1);
    }

    #[test]
    fn a_second_set_takes_the_next_id() {
        let mut v = Validation::new();
        v.import_rule_set(set("One", &["A"])).unwrap();
        let two = v.import_rule_set(set("Two", &["A"])).unwrap();
        assert_eq!(two, 2);
    }

    #[test]
    fn a_duplicate_id_is_refused() {
        let mut v = Validation::new();
        let mut a = set("One", &["A"]);
        a.id = 4;
        let mut b = set("Two", &["A"]);
        b.id = 4;
        v.rule_sets = vec![Arc::new(a), Arc::new(b)];
        assert_eq!(v.check(), Err(ValidationError::DuplicateRuleSetId(4)));
    }

    #[test]
    fn an_expression_past_the_cap_is_refused_and_nothing_changes() {
        let mut v = Validation::new();
        let mut big = set("One", &["A"]);
        big.rules[0].test = Arc::from("x".repeat(MAX_EXPRESSION_BYTES + 1).as_str());
        assert_eq!(v.import_rule_set(big), Err(ValidationError::TextTooLong));
        assert!(v.is_empty());
    }
}
