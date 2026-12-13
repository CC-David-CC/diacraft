//! The validation part (the package's `validation.xml`): read into
//! [`Document::validation`], and written from it by every writer.
//!
//! **Read.** The part is found by the document's relationship of the type `validation` (never by name). Its `Validation` root holds `ValidationProperties`, `RuleSets` and `Issues`
//! (`diacraft_doc::validation` names every attribute). **A part the model cannot hold exactly stays a part held as bytes**, as the comments part does, and the read says why: a root that is
//! not `Validation`, a number or flag that is not one, an `ID` missing or used twice, an `IssueTarget`, `RuleInfo`, `RuleFilter` or `RuleTest` with an attribute or an element the model has no
//! field for, an issue with no `RuleInfo`, a cap of the model (`diacraft_doc::MAX_RULE_SETS` and its kin), and a part over the small-part size
//! ([`crate::limits::Limits::max_small_part_bytes`]). **Every other attribute and element is kept** in the `kept` of the record it was on (an element after the typed ones when the part is
//! written), and `LastValidated` is optional (85 of 91 sample files omit it).
//!
//! **Written** by [`root`]: `Validation` with `ValidationProperties`, `RuleSets` and `Issues` as the model holds them, in the schema's order. A save into a file writes the part back **byte for byte
//! while the model equals what was read**, and rewrites it from the model otherwise; a validation with nothing in it and no part read writes no part.
//!
//! **Never crash.** The tree is held in the pool and its items are charged before a record is made; every count is checked against the caps before the list is built, and
//! [`diacraft_doc::Validation::check`] checks them all again.

use std::sync::Arc;

use diacraft_doc::{Document, Issue, Kept, Properties, RawAttrs, RawNode, Rule, RuleSet, Validation};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::passthrough::{element_bytes, element_cost, keep, raw_element, to_tree};
use diacraft_sheetxml::price::{arc_str, raw_attr_bytes};

use crate::error::VsdxError;
use crate::ns::{NS_2012, Scope, ScopeExt};
use crate::reader::Reader;

const VIS: &str = "http://schemas.microsoft.com/visio/2010/relationships/"; // brand-ok: a URI the format defines

/// Most attributes the model keeps beside the fields of one record: a part with more is not read.
const MAX_RAW_ATTRS: usize = 32;

/// Most elements the model keeps beside the typed ones, the whole part together: a part with more is not read.
const MAX_KEPT_ELEMENTS: usize = 1_000;

/// How many relationships of the type `validation` the reader tries before it gives up (a file can name any number, each at a part of its choosing).
const MAX_CANDIDATES: usize = 4;

/// What a record costs the model beside its strings: the struct, its place in a list and the `Arc` it is behind, at the codec's price for it.
const SET_BYTES: u64 = 384;
const RULE_BYTES: u64 = 320;
const ISSUE_BYTES: u64 = 160;

/// What an item of a kept element costs the model (a node, with its name): measured in the codec at about this.
const KEPT_ITEM_BYTES: u64 = 128;

/// The relationship type of the validation part.
#[must_use]
pub fn validation_type() -> String {
    format!("{VIS}validation")
}

/// Why a validation part is not read into the model.
enum Why {
    /// What is wrong, in the words of the warning.
    Shape(&'static str),
    /// A cap of the model.
    Cap(&'static str),
}

/// What a parse tallied for the price of what it kept.
#[derive(Default)]
struct Tally {
    kept_elements: usize,
    kept_price: u64,
}

fn number(text: &str) -> Option<u32> {
    crate::comments::number(text)
}

fn flag(text: &str) -> Option<bool> {
    match text {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

/// Keeps one more attribute of a record the model has no field for, within [`MAX_RAW_ATTRS`] (checked before the pair is made).
fn keep_attr(raw: &mut RawAttrs, name: &str, value: &str) -> Result<(), Why> {
    if raw.len() >= MAX_RAW_ATTRS {
        return Err(Why::Cap("a record with more unknown attributes than the model keeps"));
    }
    raw.push(name, value);
    Ok(())
}

/// Keeps an element the model has no field for, after `typed` typed children.
fn keep_element(kept: &mut Kept, typed: usize, child: &El, tally: &mut Tally) -> Result<(), Why> {
    if tally.kept_elements >= MAX_KEPT_ELEMENTS {
        return Err(Why::Cap("more elements the model has no field for than it keeps"));
    }
    tally.kept_elements += 1;
    tally.kept_price =
        tally.kept_price.saturating_add((element_cost(child) as u64).saturating_mul(KEPT_ITEM_BYTES)).saturating_add(element_bytes(child) as u64);
    keep(&mut kept.kept, typed, RawNode::Element(raw_element(child)));
    Ok(())
}

/// The text of a one-text element (`RuleFilter`, `RuleTest`): refused when it has an attribute or an element, which the model has no place for.
fn expression(e: &El) -> Result<Arc<str>, Why> {
    // `xml:space` says nothing the root's does not (the text is kept as it is); any other attribute has no place in the model.
    if e.attrs.iter().any(|(k, _)| k != "xml:space") || e.elements().next().is_some() {
        return Err(Why::Shape("an expression with an attribute or an element inside it"));
    }
    Ok(Arc::from(e.text().as_str()))
}

fn required(v: Option<u32>, what: &'static str) -> Result<u32, Why> {
    v.ok_or(Why::Shape(what))
}

/// The validation of a `Validation` element, or why it is not one the model holds exactly.
fn parse(root: &El, tally: &mut Tally) -> Result<Validation, Why> {
    let mut v = Validation::new();
    for (name, value) in &root.attrs {
        // The format's namespace is declared by every part the writer writes: the declaration is no content.
        if name == "xmlns" && value == NS_2012 {
            continue;
        }
        keep_attr(&mut v.kept.raw, name, value)?;
    }
    let (mut seen_sets, mut seen_issues) = (false, false);
    let mut typed = 0_usize;
    for node in &root.children {
        let Node::El(child) = node else { continue };
        if child.is("ValidationProperties") && v.properties.is_none() {
            v.properties = Some(properties(child)?);
            typed += 1;
        } else if child.is("RuleSets") && !seen_sets {
            seen_sets = true;
            parse_sets(child, &mut v, tally)?;
            typed += 1;
        } else if child.is("Issues") && !seen_issues {
            seen_issues = true;
            parse_issues(child, &mut v, tally)?;
            typed += 1;
        } else {
            keep_element(&mut v.kept, typed, child, tally)?;
        }
    }
    v.check().map_err(|_| Why::Shape("an id used twice, or more than the model holds"))?;
    Ok(v)
}

/// An element the model keeps nothing beside the attributes it names of: any other attribute (but `xml:space`) or element has no place, and the part stays bytes.
fn bare(e: &El, allowed: &[&str], what: &'static str) -> Result<(), Why> {
    if e.attrs.iter().any(|(k, _)| k != "xml:space" && !allowed.contains(&k.as_str())) || e.elements().next().is_some() {
        return Err(Why::Shape(what));
    }
    Ok(())
}

fn properties(e: &El) -> Result<Properties, Why> {
    bare(e, &["LastValidated", "ShowIgnored"], "ValidationProperties with an attribute or an element the model has no field for")?;
    let mut p = Properties::default();
    for (k, val) in &e.attrs {
        match k.as_str() {
            "LastValidated" => p.last_validated = Some(Arc::from(val.as_str())),
            "ShowIgnored" => p.show_ignored = Some(flag(val).ok_or(Why::Shape("a ShowIgnored that is not 0 or 1"))?),
            _ => {}
        }
    }
    Ok(p)
}

fn parse_sets(e: &El, v: &mut Validation, tally: &mut Tally) -> Result<(), Why> {
    if e.attrs.iter().any(|(k, _)| k != "xml:space") {
        return Err(Why::Shape("RuleSets with an attribute the model has no field for"));
    }
    for child in e.elements() {
        if !child.is("RuleSet") {
            return Err(Why::Shape("RuleSets with an element that is not a RuleSet"));
        }
        if v.rule_sets.len() >= diacraft_doc::MAX_RULE_SETS {
            return Err(Why::Cap("more rule sets than the model holds"));
        }
        v.rule_sets.push(Arc::new(rule_set(child, tally)?));
    }
    Ok(())
}

fn rule_set(e: &El, tally: &mut Tally) -> Result<RuleSet, Why> {
    let mut set = RuleSet::default();
    let mut id = None;
    for (k, val) in &e.attrs {
        match k.as_str() {
            "ID" => id = Some(number(val).ok_or(Why::Shape("a rule set id that is not a number"))?),
            "Name" => set.name = Arc::from(val.as_str()),
            "NameU" => set.name_u = Arc::from(val.as_str()),
            "Description" => set.description = Arc::from(val.as_str()),
            "Enabled" => set.enabled = flag(val).ok_or(Why::Shape("an Enabled that is not 0 or 1"))?,
            _ => keep_attr(&mut set.kept.raw, k, val)?,
        }
    }
    set.id = required(id, "a rule set with no ID")?;
    let mut typed = 0_usize;
    for child in e.elements() {
        if child.is("RuleSetFlags") && set.hidden.is_none() {
            set.hidden = Some(rule_set_flags(child)?);
            typed += 1;
        } else if child.is("Rule") {
            // The cap is on all the rules of the part together, which `Validation::check` holds; this one bounds the work of one set.
            if set.rules.len() >= diacraft_doc::MAX_RULES {
                return Err(Why::Cap("more rules than the model holds"));
            }
            set.rules.push(rule(child, tally)?);
            typed += 1;
        } else {
            keep_element(&mut set.kept, typed, child, tally)?;
        }
    }
    Ok(set)
}

fn rule_set_flags(e: &El) -> Result<bool, Why> {
    bare(e, &["Hidden"], "RuleSetFlags with an attribute or an element the model has no field for")?;
    let mut hidden = false;
    for (k, val) in &e.attrs {
        if k == "Hidden" {
            hidden = flag(val).ok_or(Why::Shape("a Hidden that is not 0 or 1"))?;
        }
    }
    Ok(hidden)
}

fn rule(e: &El, tally: &mut Tally) -> Result<Rule, Why> {
    let mut r = Rule::default();
    let mut id = None;
    for (k, val) in &e.attrs {
        match k.as_str() {
            "ID" => id = Some(number(val).ok_or(Why::Shape("a rule id that is not a number"))?),
            "NameU" => r.name_u = Arc::from(val.as_str()),
            "Category" => r.category = Arc::from(val.as_str()),
            "Description" => r.description = Arc::from(val.as_str()),
            "RuleTarget" => r.target = number(val).ok_or(Why::Shape("a RuleTarget that is not a number"))?,
            "Ignored" => r.ignored = flag(val).ok_or(Why::Shape("an Ignored that is not 0 or 1"))?,
            _ => keep_attr(&mut r.kept.raw, k, val)?,
        }
    }
    r.id = required(id, "a rule with no ID")?;
    let (mut seen_filter, mut seen_test) = (false, false);
    let mut typed = 0_usize;
    for child in e.elements() {
        if child.is("RuleFilter") && !seen_filter {
            seen_filter = true;
            r.filter = expression(child)?;
            typed += 1;
        } else if child.is("RuleTest") && !seen_test {
            seen_test = true;
            r.test = expression(child)?;
            typed += 1;
        } else {
            keep_element(&mut r.kept, typed, child, tally)?;
        }
    }
    Ok(r)
}

fn parse_issues(e: &El, v: &mut Validation, tally: &mut Tally) -> Result<(), Why> {
    if e.attrs.iter().any(|(k, _)| k != "xml:space") {
        return Err(Why::Shape("Issues with an attribute the model has no field for"));
    }
    for child in e.elements() {
        if !child.is("Issue") {
            return Err(Why::Shape("Issues with an element that is not an Issue"));
        }
        if v.issues.len() >= diacraft_doc::MAX_ISSUES {
            return Err(Why::Cap("more issues than the model holds"));
        }
        v.issues.push(Arc::new(issue(child, tally)?));
    }
    Ok(())
}

fn issue(e: &El, tally: &mut Tally) -> Result<Issue, Why> {
    let mut i = Issue::default();
    let mut id = None;
    for (k, val) in &e.attrs {
        match k.as_str() {
            "ID" => id = Some(number(val).ok_or(Why::Shape("an issue id that is not a number"))?),
            "Ignored" => i.ignored = flag(val).ok_or(Why::Shape("an Ignored that is not 0 or 1"))?,
            _ => keep_attr(&mut i.kept.raw, k, val)?,
        }
    }
    i.id = required(id, "an issue with no ID")?;
    let (mut set, mut rule_id, mut seen_target) = (None, None, false);
    let mut typed = 0_usize;
    for child in e.elements() {
        if child.is("IssueTarget") && !seen_target {
            seen_target = true;
            typed += 1;
            if child.elements().next().is_some() {
                return Err(Why::Shape("an issue target with an element inside it"));
            }
            for (k, val) in &child.attrs {
                match k.as_str() {
                    "PageID" => i.page = Some(number(val).ok_or(Why::Shape("a PageID that is not a number"))?),
                    "ShapeID" => i.shape = Some(number(val).ok_or(Why::Shape("a ShapeID that is not a number"))?),
                    _ => return Err(Why::Shape("an issue target with an attribute the model has no field for")),
                }
            }
        } else if child.is("RuleInfo") && set.is_none() {
            typed += 1;
            if child.elements().next().is_some() {
                return Err(Why::Shape("a rule info with an element inside it"));
            }
            for (k, val) in &child.attrs {
                match k.as_str() {
                    "RuleSetID" => set = Some(number(val).ok_or(Why::Shape("a RuleSetID that is not a number"))?),
                    "RuleID" => rule_id = Some(number(val).ok_or(Why::Shape("a RuleID that is not a number"))?),
                    _ => return Err(Why::Shape("a rule info with an attribute the model has no field for")),
                }
            }
            if set.is_none() {
                return Err(Why::Shape("a rule info with no RuleSetID"));
            }
        } else {
            keep_element(&mut i.kept, typed, child, tally)?;
        }
    }
    i.rule_set = required(set, "an issue with no RuleInfo")?;
    i.rule = required(rule_id, "an issue whose RuleInfo has no RuleID")?;
    Ok(i)
}

/// What the model keeps of a validation, charged now that the counts are known.
fn price(v: &Validation, tally: &Tally) -> u64 {
    let kept = |raw: &RawAttrs| raw.iter().enumerate().fold(0_u64, |sum, (at, (k, val))| sum.saturating_add(raw_attr_bytes(at, k.len(), val.len())));
    let mut total = tally.kept_price;
    for set in &v.rule_sets {
        total = total
            .saturating_add(SET_BYTES)
            .saturating_add(arc_str(set.name.len()))
            .saturating_add(arc_str(set.name_u.len()))
            .saturating_add(arc_str(set.description.len()))
            .saturating_add(kept(&set.kept.raw));
        for r in &set.rules {
            total = total
                .saturating_add(RULE_BYTES)
                .saturating_add(arc_str(r.name_u.len()))
                .saturating_add(arc_str(r.category.len()))
                .saturating_add(arc_str(r.description.len()))
                .saturating_add(arc_str(r.filter.len()))
                .saturating_add(arc_str(r.test.len()))
                .saturating_add(kept(&r.kept.raw));
        }
    }
    for i in &v.issues {
        total = total.saturating_add(ISSUE_BYTES).saturating_add(kept(&i.kept.raw));
    }
    total.saturating_add(kept(&v.kept.raw))
}

impl<'p> Reader<'p> {
    /// The validation part, found by the document's relationships of the type `validation`, into [`Document::validation`]: see the module documentation. **A relationship of the type leads
    /// wherever a file says**, so the first [`MAX_CANDIDATES`] of them (their targets once each) are tried in order, and the first whose part is a `Validation` of the format's namespace the
    /// model can hold is the validation part. A part the model cannot hold exactly stays a part held as bytes.
    pub(crate) fn read_validation(&mut self, doc_rels: &diacraft_opc::Rels, doc: &mut Document) -> Result<(), VsdxError> {
        let ty = validation_type();
        let mut tried: Vec<String> = Vec::new();
        for target in doc_rels.items.iter().filter(|r| r.ty == ty).filter_map(|r| r.target.as_ref()) {
            let key = diacraft_opc::name::fold(target);
            if tried.contains(&key) {
                continue;
            }
            if tried.len() >= MAX_CANDIDATES {
                break;
            }
            tried.push(key);
            if self.read_validation_part(target, doc)? {
                break;
            }
        }
        Ok(())
    }

    /// One candidate: whether it was taken into the model as the validation part.
    fn read_validation_part(&mut self, part: &str, doc: &mut Document) -> Result<bool, VsdxError> {
        let Some(bytes) = self.bytes_of(part) else { return Ok(false) };
        let kept = |what: &str| format!("the validation part is {what}, and is held as the bytes it is");
        let Ok((root, tree)) = self.parse_held(part, bytes) else {
            self.notes.warn("validation_unreadable", || kept("not read as XML or past the size of a small part"));
            return Ok(false);
        };
        // A root in another namespace is some other writer's part: it stays as the bytes it is, with no word (it is not this reader's to judge).
        if !root.is("Validation") || !Scope::empty().enter(&root).ns_of(&root).is_ours() {
            self.give_bytes(tree);
            return Ok(false);
        }
        let mut tally = Tally::default();
        let mut read = match parse(&root, &mut tally) {
            Ok(v) => v,
            Err(why) => {
                self.give_bytes(tree);
                let text = match why {
                    Why::Shape(w) | Why::Cap(w) => w,
                };
                self.notes.warn("validation_unreadable", || kept(&format!("one the model cannot hold exactly ({text})")));
                return Ok(false);
            }
        };
        if self.take_bytes(price(&read, &tally)).is_err() {
            self.give_bytes(tree);
            self.notes.warn("validation_unreadable", || "the memory is spent: the validation part is held as the bytes it is".to_owned());
            return Ok(false);
        }
        self.give_bytes(tree);
        // The part this read took: the one part a save rewrites (a relationship alone leads wherever a file says).
        read.part = Some(Arc::from(part));
        doc.validation = Arc::new(read);
        self.rebuild(part)?;
        Ok(true)
    }
}

/// An attribute list for a record: the typed attributes first, then what the file had beside them.
fn attrs_with(mut typed: Vec<(String, String)>, kept: &Kept) -> Vec<(String, String)> {
    typed.extend(kept.raw.iter().map(|(k, v)| (k.to_owned(), v.to_owned())));
    typed
}

/// The children a record's unknown elements make, after its typed ones.
fn kept_children(kept: &Kept) -> Vec<Node> {
    kept.kept
        .iter()
        .filter_map(|placed| match &placed.node {
            RawNode::Element(raw) => Some(Node::El(to_tree(raw))),
            // The model keeps only elements here; a text, comment or instruction would be a newer build's and is not written.
            _ => None,
        })
        .collect()
}

fn flag_text(on: bool) -> String {
    if on { "1" } else { "0" }.to_owned()
}

fn text_el(name: &str, text: &str) -> Node {
    Node::El(El { name: name.to_owned(), attrs: Vec::new(), children: if text.is_empty() { Vec::new() } else { vec![Node::Text(text.to_owned())] } })
}

/// The `Validation` element the model's validation is written as.
#[must_use]
pub fn root(v: &Validation) -> El {
    let mut attrs: Vec<(String, String)> = Vec::new();
    if v.kept.raw.get("xmlns").is_none() {
        attrs.push(("xmlns".to_owned(), NS_2012.to_owned()));
    }
    // `xml:space` is written where the file had it (its own value, kept in `kept.raw`); a part made new gets `preserve`, as the reference application's parts do, so that an expression's blanks are kept.
    if v.part.is_none() && v.kept.raw.get("xml:space").is_none() {
        attrs.push(("xml:space".to_owned(), "preserve".to_owned()));
    }
    attrs.extend(v.kept.raw.iter().map(|(k, val)| (k.to_owned(), val.to_owned())));
    let mut children: Vec<Node> = Vec::new();
    if let Some(p) = &v.properties {
        let mut typed = Vec::new();
        if let Some(t) = &p.last_validated {
            typed.push(("LastValidated".to_owned(), t.to_string()));
        }
        if let Some(on) = p.show_ignored {
            typed.push(("ShowIgnored".to_owned(), flag_text(on)));
        }
        children.push(Node::El(El { name: "ValidationProperties".to_owned(), attrs: typed, children: Vec::new() }));
    }
    children.push(Node::El(El {
        name: "RuleSets".to_owned(),
        attrs: Vec::new(),
        children: v.rule_sets.iter().map(|s| Node::El(rule_set_el(s))).collect(),
    }));
    children.push(Node::El(El { name: "Issues".to_owned(), attrs: Vec::new(), children: v.issues.iter().map(|i| Node::El(issue_el(i))).collect() }));
    children.extend(kept_children(&v.kept));
    El { name: "Validation".to_owned(), attrs, children }
}

fn rule_set_el(set: &RuleSet) -> El {
    let typed = vec![
        ("ID".to_owned(), set.id.to_string()),
        ("Name".to_owned(), set.name.to_string()),
        ("NameU".to_owned(), set.name_u.to_string()),
        ("Description".to_owned(), set.description.to_string()),
        ("Enabled".to_owned(), flag_text(set.enabled)),
    ];
    let mut children: Vec<Node> = Vec::new();
    if let Some(hidden) = set.hidden {
        children.push(Node::El(El { name: "RuleSetFlags".to_owned(), attrs: vec![("Hidden".to_owned(), flag_text(hidden))], children: Vec::new() }));
    }
    children.extend(set.rules.iter().map(|r| Node::El(rule_el(r))));
    children.extend(kept_children(&set.kept));
    El { name: "RuleSet".to_owned(), attrs: attrs_with(typed, &set.kept), children }
}

fn rule_el(r: &Rule) -> El {
    let typed = vec![
        ("ID".to_owned(), r.id.to_string()),
        ("NameU".to_owned(), r.name_u.to_string()),
        ("Category".to_owned(), r.category.to_string()),
        ("Description".to_owned(), r.description.to_string()),
        ("RuleTarget".to_owned(), r.target.to_string()),
        ("Ignored".to_owned(), flag_text(r.ignored)),
    ];
    let mut children = vec![text_el("RuleFilter", &r.filter), text_el("RuleTest", &r.test)];
    children.extend(kept_children(&r.kept));
    El { name: "Rule".to_owned(), attrs: attrs_with(typed, &r.kept), children }
}

fn issue_el(i: &Issue) -> El {
    let typed = vec![("ID".to_owned(), i.id.to_string()), ("Ignored".to_owned(), flag_text(i.ignored))];
    let mut children: Vec<Node> = Vec::new();
    let mut target = Vec::new();
    if let Some(page) = i.page {
        target.push(("PageID".to_owned(), page.to_string()));
    }
    if let Some(shape) = i.shape {
        target.push(("ShapeID".to_owned(), shape.to_string()));
    }
    children.push(Node::El(El { name: "IssueTarget".to_owned(), attrs: target, children: Vec::new() }));
    children.push(Node::El(El {
        name: "RuleInfo".to_owned(),
        attrs: vec![("RuleSetID".to_owned(), i.rule_set.to_string()), ("RuleID".to_owned(), i.rule.to_string())],
        children: Vec::new(),
    }));
    children.extend(kept_children(&i.kept));
    El { name: "Issue".to_owned(), attrs: attrs_with(typed, &i.kept), children }
}
