//! The validation of a document as the elements `validation`, `rule-set`, `rule` and `issue` of `vocab.rs` and back.
//!
//! The `validation` element stands in the document part, after the comments. It holds the rule sets and the issues in the order the model holds them, and what the model kept of
//! the VSDX part's root in its `attr` and `kept` children. A rule set, a rule and an issue keep what they have no field for the same way, and what a newer build wrote on them
//! under their kind and key in the document's native slot, as a comment does. A decode is charged before anything is built: the element and its attributes, the bytes of each
//! text, and the counts against the model's caps, before a record is made.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Issue, MAX_ISSUES, MAX_RULE_SETS, MAX_RULES, Passthrough, Properties, Rule, RuleSet, Validation, ValidationError};

use super::CodecError;
use super::decode::{Dec, Ours, limit};
use super::encode::Encoder;
use super::ext::Keyed;
use super::kept::Rest;
use super::vocab::{at, el};
use crate::ns::Scope;

fn flag_text(on: bool) -> String {
    if on { "1" } else { "0" }.to_owned()
}

/// 1 or 0 (`true` and `false` are read); any other text is no setting.
fn setting(text: &str) -> Option<bool> {
    match text {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

impl Encoder<'_> {
    /// The `validation` element: the part's name, the properties, what the model kept of the root, then each rule set and each issue in order.
    pub(super) fn validation_el(&mut self, v: &Validation, keyed: &mut Keyed<'_>) -> Result<El, CodecError> {
        let mut e = self.elem(el::VALIDATION);
        self.put_opt(&mut e, at::PART, v.part.as_ref())?;
        if let Some(p) = &v.properties {
            Self::put_flag(&mut e, at::PROPS, true);
            self.put_opt(&mut e, at::LAST_VALIDATED, p.last_validated.as_ref())?;
            if let Some(on) = p.show_ignored {
                e.attrs.push((at::SHOW_IGNORED.to_owned(), flag_text(on)));
            }
        }
        self.raw_attrs(&mut e, &v.kept.raw)?;
        self.kept(&mut e, &v.kept.kept)?;
        self.take_keyed(&mut e, keyed, "validation", "")?;
        for set in &v.rule_sets {
            let c = self.rule_set_el(set, keyed)?;
            self.add(&mut e, c)?;
        }
        for issue in &v.issues {
            let c = self.issue_el(issue, keyed)?;
            self.add(&mut e, c)?;
        }
        Ok(e)
    }

    fn rule_set_el(&mut self, set: &RuleSet, keyed: &mut Keyed<'_>) -> Result<El, CodecError> {
        let RuleSet { id, name, name_u, description, enabled, hidden, rules, kept } = set;
        let mut e = self.elem(el::RULE_SET);
        e.attrs.push((at::ID.to_owned(), id.to_string()));
        self.put_req(&mut e, at::NAME, name)?;
        self.put_req(&mut e, at::NAME_U, name_u)?;
        self.put_req(&mut e, at::DESCRIPTION, description)?;
        Self::put_flag(&mut e, at::ENABLED, *enabled);
        if let Some(h) = hidden {
            e.attrs.push((at::HIDDEN.to_owned(), flag_text(*h)));
        }
        self.raw_attrs(&mut e, &kept.raw)?;
        self.kept(&mut e, &kept.kept)?;
        self.take_keyed(&mut e, keyed, "rule-set", &id.to_string())?;
        for r in rules {
            let c = self.rule_el(*id, r, keyed)?;
            self.add(&mut e, c)?;
        }
        Ok(e)
    }

    fn rule_el(&mut self, set: u32, r: &Rule, keyed: &mut Keyed<'_>) -> Result<El, CodecError> {
        let Rule { id, name_u, category, description, target, ignored, filter, test, kept } = r;
        let mut e = self.elem(el::RULE);
        e.attrs.push((at::ID.to_owned(), id.to_string()));
        self.put_req(&mut e, at::NAME_U, name_u)?;
        self.put_req(&mut e, at::CATEGORY, category)?;
        self.put_req(&mut e, at::DESCRIPTION, description)?;
        Self::put_u32(&mut e, at::TARGET, *target, 0);
        Self::put_flag(&mut e, at::IGNORED, *ignored);
        self.put_req(&mut e, at::FILTER, filter)?;
        self.put_req(&mut e, at::TEST, test)?;
        self.raw_attrs(&mut e, &kept.raw)?;
        self.kept(&mut e, &kept.kept)?;
        self.take_keyed(&mut e, keyed, "rule", &format!("{set}.{id}"))?;
        Ok(e)
    }

    fn issue_el(&mut self, i: &Issue, keyed: &mut Keyed<'_>) -> Result<El, CodecError> {
        let Issue { id, ignored, page, shape, rule_set, rule, kept } = i;
        let mut e = self.elem(el::ISSUE);
        e.attrs.push((at::ID.to_owned(), id.to_string()));
        Self::put_flag(&mut e, at::IGNORED, *ignored);
        Self::put_opt_u32(&mut e, at::PAGE_ID, *page);
        Self::put_opt_u32(&mut e, at::SHAPE_ID, *shape);
        Self::put_u32(&mut e, at::RULE_SET_ID, *rule_set, 0);
        Self::put_u32(&mut e, at::RULE_ID, *rule, 0);
        self.raw_attrs(&mut e, &kept.raw)?;
        self.kept(&mut e, &kept.kept)?;
        self.take_keyed(&mut e, keyed, "issue", &id.to_string())?;
        Ok(e)
    }
}

/// What a refusal of the validation says: the cap that was passed, or the id used twice.
fn refusal(dec: &Dec<'_>, e: &ValidationError) -> CodecError {
    match e {
        ValidationError::TooManyRuleSets => limit("rule sets", MAX_RULE_SETS),
        ValidationError::TooManyRules => limit("rules", MAX_RULES),
        ValidationError::TooManyIssues => limit("issues", MAX_ISSUES),
        ValidationError::TextTooLong => limit("bytes of text in a rule", diacraft_doc::MAX_EXPRESSION_BYTES),
        ValidationError::TotalTextTooLong => limit("bytes of rule text", diacraft_doc::MAX_VALIDATION_TEXT_BYTES),
        ValidationError::DuplicateRuleSetId(_) => dec.bad("two rule sets with one number"),
        ValidationError::DuplicateRuleId { .. } => dec.bad("two rules of one rule set with one number"),
        ValidationError::DuplicateIssueId(_) => dec.bad("two issues with one number"),
        ValidationError::IdsExhausted => dec.bad("a validation that is not valid"),
    }
}

impl Dec<'_> {
    /// The `validation` element. Each rule set, rule and issue is counted against its cap before it is made.
    pub(super) fn validation(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Validation, CodecError> {
        let (mut part, mut props, mut last, mut show) = (None, false, None, None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::PART => part = Some(Arc::<str>::from(&*v)),
                at::PROPS => props = d.flag(&v)?,
                at::LAST_VALIDATED => last = Some(Arc::<str>::from(&*v)),
                at::SHOW_IGNORED => show = setting(&v),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let attrs = self.native_attrs(sc)?;
        let mut rest = Rest::default();
        let mut nodes = Passthrough::new();
        let (mut rule_sets, mut issues): (Vec<Arc<RuleSet>>, Vec<Arc<Issue>>) = (Vec::new(), Vec::new());
        self.children(e, sc, Some(&mut nodes), |d, child, local, csc| {
            match local {
                el::RULE_SET => {
                    if rule_sets.len() >= MAX_RULE_SETS {
                        return Err(limit("rule sets", MAX_RULE_SETS));
                    }
                    rule_sets.push(Arc::new(d.rule_set(child, csc)?));
                }
                el::ISSUE => {
                    if issues.len() >= MAX_ISSUES {
                        return Err(limit("issues", MAX_ISSUES));
                    }
                    issues.push(Arc::new(d.issue(child, csc)?));
                }
                el::ATTR | el::KEPT => return d.rest_child(&mut rest, child, csc),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.finish_record(attrs, nodes, "validation", "");
        let properties = (props || last.is_some() || show.is_some()).then_some(Properties { last_validated: last, show_ignored: show });
        let v = Validation { part, properties, rule_sets, issues, kept: diacraft_doc::Kept { raw: rest.raw, kept: rest.kept } };
        v.check().map_err(|why| refusal(self, &why))?;
        Ok(v)
    }

    fn rule_set(&mut self, e: &El, sc: &Scope<Ours>) -> Result<RuleSet, CodecError> {
        let mut set = RuleSet::default();
        let mut id = None;
        self.fields(e, sc, |d, n, v| {
            match n {
                at::ID => id = Some(d.u32(&v)?),
                at::NAME => set.name = Arc::from(&*v),
                at::NAME_U => set.name_u = Arc::from(&*v),
                at::DESCRIPTION => set.description = Arc::from(&*v),
                at::ENABLED => set.enabled = d.flag(&v)?,
                at::HIDDEN => set.hidden = setting(&v),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let attrs = self.native_attrs(sc)?;
        let Some(id) = id else { return Err(self.bad("a rule set with no number")) };
        set.id = id;
        let mut rest = Rest::default();
        let mut nodes = Passthrough::new();
        let mut rules: Vec<Rule> = Vec::new();
        self.children(e, sc, Some(&mut nodes), |d, child, local, csc| {
            match local {
                el::RULE => {
                    if rules.len() >= MAX_RULES {
                        return Err(limit("rules", MAX_RULES));
                    }
                    rules.push(d.rule(id, child, csc)?);
                }
                el::ATTR | el::KEPT => return d.rest_child(&mut rest, child, csc),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.finish_record(attrs, nodes, "rule-set", &id.to_string());
        set.rules = rules;
        set.kept = diacraft_doc::Kept { raw: rest.raw, kept: rest.kept };
        Ok(set)
    }

    fn rule(&mut self, set: u32, e: &El, sc: &Scope<Ours>) -> Result<Rule, CodecError> {
        let mut r = Rule::default();
        let mut id = None;
        self.fields(e, sc, |d, n, v| {
            match n {
                at::ID => id = Some(d.u32(&v)?),
                at::NAME_U => r.name_u = Arc::from(&*v),
                at::CATEGORY => r.category = Arc::from(&*v),
                at::DESCRIPTION => r.description = Arc::from(&*v),
                at::TARGET => r.target = d.u32(&v)?,
                at::IGNORED => r.ignored = d.flag(&v)?,
                at::FILTER => r.filter = Arc::from(&*v),
                at::TEST => r.test = Arc::from(&*v),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let attrs = self.native_attrs(sc)?;
        let Some(id) = id else { return Err(self.bad("a rule with no number")) };
        r.id = id;
        let mut rest = Rest::default();
        let mut nodes = Passthrough::new();
        self.children(
            e,
            sc,
            Some(&mut nodes),
            |d, child, local, csc| if matches!(local, el::ATTR | el::KEPT) { d.rest_child(&mut rest, child, csc) } else { Ok(false) },
        )?;
        self.finish_record(attrs, nodes, "rule", &format!("{set}.{id}"));
        r.kept = diacraft_doc::Kept { raw: rest.raw, kept: rest.kept };
        Ok(r)
    }

    fn issue(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Issue, CodecError> {
        let mut i = Issue::default();
        let mut id = None;
        self.fields(e, sc, |d, n, v| {
            match n {
                at::ID => id = Some(d.u32(&v)?),
                at::IGNORED => i.ignored = d.flag(&v)?,
                at::PAGE_ID => i.page = Some(d.u32(&v)?),
                at::SHAPE_ID => i.shape = Some(d.u32(&v)?),
                at::RULE_SET_ID => i.rule_set = d.u32(&v)?,
                at::RULE_ID => i.rule = d.u32(&v)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let attrs = self.native_attrs(sc)?;
        let Some(id) = id else { return Err(self.bad("an issue with no number")) };
        i.id = id;
        let mut rest = Rest::default();
        let mut nodes = Passthrough::new();
        self.children(
            e,
            sc,
            Some(&mut nodes),
            |d, child, local, csc| if matches!(local, el::ATTR | el::KEPT) { d.rest_child(&mut rest, child, csc) } else { Ok(false) },
        )?;
        self.finish_record(attrs, nodes, "issue", &id.to_string());
        i.kept = diacraft_doc::Kept { raw: rest.raw, kept: rest.kept };
        Ok(i)
    }
}
