//! **The kind switches of the lines**: a menu item that turns a relationship into another kind (Set Connector Type), sets one of its
//! ends (Set Begin Symbol and Set End Symbol) or a message's kind (Asynchronous, Message, Return Message). Each item is a handler of the family
//! ([`Handler`]): in one undo step it writes the line's ends and pattern, the `User` and Shape Data rows of the kind, and the ticks of its group, the item chosen
//! checked and the others not.
//!
//! * (ours, the specs' reading of the labels, their Q5): a kind's ends and pattern are those of the master of that kind in the same stencil (M13); the
//!   composition's begin is the filled diamond, the master the line draws its end from, brought into the drawing when it is not there. A crow's foot end is the
//!   cardinality word of the relationship's own Shape Data (keeps `BeginCardinality` and `EndCardinality`), whose formulas draw the mark; Default is the word a new
//!   relationship starts with.
//! * Our rule: the group an item ticks in is the items of its flyout, or the menu's own kind items (a message's): found by label among the shape's rows, and for a
//!   begin or an end symbol among the rows after its heading item.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};

use crate::draw::Problem;
use crate::draw::actions::Handler;
use crate::draw::sheet::Write;
use crate::sheetview::Target;
use crate::stencil::meta::Units;

/// The most rows of a shape's `Actions` section a kind switch reads: a master of the notation family has 14 at most, and a file's shape may hold more.
const MAX_MENU_ROWS: usize = 64;

/// A line end a kind writes.
#[derive(Clone, Copy, Debug)]
enum End {
    /// An end of the table by its number (0: none).
    N(u8),
    /// The filled diamond of the composition (`USE("Filled Diamond")`).
    Composite,
}

/// Which end of the line an item sets, or both and the pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Both,
    Begin,
    End,
}

/// One kind: what its item writes.
#[derive(Clone, Copy, Debug)]
struct Kind {
    /// The label of its menu item.
    label: &'static str,
    side: Side,
    begin: End,
    end: End,
    /// `LinePattern`: `None` keeps it.
    pattern: Option<u8>,
    /// `User` rows: (row, formula).
    users: &'static [(&'static str, &'static str)],
    /// Shape Data rows: (row, formula).
    props: &'static [(&'static str, &'static str)],
    /// The labels of its group.
    group: &'static [&'static str],
    /// The item that heads the group (its flyout's parent), `None` for the menu's own items.
    heading: Option<&'static str>,
}

const UML_GROUP: &[&str] = &["Aggregation", "Association", "Composition", "Dependency", "Directed Association", "Inheritance", "Realization"];
const USE_CASE_GROUP: &[&str] = &["Association", "Dependency", "Extend", "Generalization", "Include"];
const MESSAGE_GROUP: &[&str] = &["Asynchronous", "Message", "Return Message"];
const CROWS_GROUP: &[&str] = &["Default", "Zero or more", "1 or more", "1 and only 1", "Zero or 1"];
const UB_GROUP: &[&str] = &["Aggregation", "Association", "Composition", "Dependency", "Inheritance"];

/// The bytes the notation kinds take in the program: one record for each handler of the menus, its words and rows being the program's text.
#[cfg(test)]
pub(super) const RECORD_BYTES: usize = size_of::<Kind>();

const fn uml(label: &'static str, begin: End, end: End, pattern: u8) -> Kind {
    Kind {
        label,
        side: Side::Both,
        begin,
        end,
        pattern: Some(pattern),
        users: &[],
        props: &[],
        group: UML_GROUP,
        heading: Some("Set Connector Type"),
    }
}

const fn use_case(label: &'static str, end: u8, pattern: u8, name: &'static [(&'static str, &'static str)]) -> Kind {
    Kind {
        label,
        side: Side::Both,
        begin: End::N(0),
        end: End::N(end),
        pattern: Some(pattern),
        users: name,
        props: &[],
        group: USE_CASE_GROUP,
        heading: Some("Set Connector Type"),
    }
}

const fn message(label: &'static str, end: u8, pattern: u8, users: &'static [(&'static str, &'static str)]) -> Kind {
    Kind {
        label,
        side: Side::Both,
        begin: End::N(0),
        end: End::N(end),
        pattern: Some(pattern),
        users,
        props: &[],
        group: MESSAGE_GROUP,
        heading: None,
    }
}

const fn crows(label: &'static str, side: Side, props: &'static [(&'static str, &'static str)]) -> Kind {
    let heading = if matches!(side, Side::Begin) { "Set Begin Symbol" } else { "Set End Symbol" };
    Kind { label, side, begin: End::N(0), end: End::N(0), pattern: None, users: &[], props, group: CROWS_GROUP, heading: Some(heading) }
}

const fn ub(label: &'static str, side: Side, mark: End) -> Kind {
    let heading = if matches!(side, Side::Begin) { "Set Begin Symbol" } else { "Set End Symbol" };
    Kind { label, side, begin: mark, end: mark, pattern: None, users: &[], props: &[], group: UB_GROUP, heading: Some(heading) }
}

/// Writes the kind on the shape `id` of `page`, in one edit: an error leaves the drawing as it was.
fn apply(doc: &mut Document, page: u32, id: u32, kind: &Kind) -> Result<(), Problem> {
    let mut writes = Vec::new();
    let mut write =
        |addr: CellAddr, text: String| writes.push(Write { target: Target::Shape { id, page: Some(page), master: None }, addr, text, force: false });
    let composite = matches!(kind.begin, End::Composite) || matches!(kind.end, End::Composite);
    if composite && let Some(spec) = crate::stencil::catalogue::current().find_exact("line-end.filled-diamond") {
        crate::stencil::ensure_master_in(doc, spec, Units::of_page(doc, page)).map_err(Problem::from)?;
    }
    let end_text = |end: End| match end {
        End::N(n) => n.to_string(),
        End::Composite => format!("USE(\"{}\")", crate::stencil::master_name("line-end.filled-diamond")),
    };
    // A crow's foot end is its cardinality word, whose formula draws the mark: the ends are written only by a kind that writes no Shape Data.
    if kind.props.is_empty() {
        if kind.side != Side::End {
            write(CellAddr::direct("BeginArrow"), end_text(kind.begin));
        }
        if kind.side != Side::Begin {
            write(CellAddr::direct("EndArrow"), end_text(kind.end));
        }
    }
    if let Some(pattern) = kind.pattern {
        write(CellAddr::direct("LinePattern"), pattern.to_string());
    }
    for (row, formula) in kind.users {
        write(CellAddr::in_row("User", None, RowKey::name(row), "Value"), (*formula).to_owned());
    }
    for (row, formula) in kind.props {
        write(CellAddr::in_row("Property", None, RowKey::name(row), "Value"), (*formula).to_owned());
    }
    for (row, on) in ticks(doc, page, id, kind) {
        write(CellAddr::in_row("Actions", None, RowKey::name(&row), "Checked"), if on { "1" } else { "0" }.to_owned());
    }
    crate::draw::sheet::apply(doc, &writes, true).map(|_| ())
}

/// The ticks of the kind's group on the shape: `(row, ticked)` for each item of the group.
fn ticks(doc: &Document, page: u32, id: u32, kind: &Kind) -> Vec<(String, bool)> {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return Vec::new() };
    let sheet = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    let mut rows: Vec<(String, String)> = Vec::new();
    for key in res.effective_sections(&sheet, "Actions").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default().into_iter().take(MAX_MENU_ROWS) {
            let RowKey::Name(name) = &row.key else { continue };
            let addr = CellAddr::in_row("Actions", key.ix, row.key.clone(), "Menu");
            let label = res.resolve(&sheet, &addr).and_then(|r| r.value.cell?.value.as_ref().map(|v| v.text().to_owned())).unwrap_or_default();
            rows.push((name.to_string(), label.trim_start_matches('%').to_owned()));
        }
    }
    let start = kind.heading.and_then(|h| rows.iter().position(|(_, label)| label == h)).map_or(0, |at| at + 1);
    rows.into_iter()
        .skip(start)
        .take_while(|(_, label)| kind.heading.is_none() || !label.starts_with("Set "))
        .filter(|(_, label)| kind.group.contains(&label.as_str()))
        .map(|(row, label)| (row, label == kind.label))
        .collect()
}

macro_rules! handlers {
    ($($name:ident = $word:literal, $kind:expr;)*) => {
        $(
            pub(in crate::stencil) const $name: Handler = Handler {
                key: $word,
                word: $word,
                run: {
                    fn run(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
                        apply(doc, page, id, &$kind)
                    }
                    run
                },
            };
        )*
    };
}

const BEGIN_WORD: &[(&str, &str)] = &[("BeginCardinality", "\"Zero or many\"")];
const END_WORD: &[(&str, &str)] = &[("EndCardinality", "\"Exactly one\"")];

handlers! {
    UML_AGGREGATION = "uml_aggregation", uml("Aggregation", End::N(22), End::N(0), 1);
    UML_ASSOCIATION = "uml_association", uml("Association", End::N(0), End::N(0), 1);
    UML_COMPOSITION = "uml_composition", uml("Composition", End::Composite, End::N(0), 1);
    UML_DEPENDENCY = "uml_dependency", uml("Dependency", End::N(0), End::N(12), 2);
    UML_DIRECTED = "uml_directed_association", uml("Directed Association", End::N(0), End::N(12), 1);
    UML_INHERITANCE = "uml_inheritance", uml("Inheritance", End::N(0), End::N(14), 1);
    UML_REALIZATION = "uml_realization", uml("Realization", End::N(0), End::N(14), 2);
    UC_ASSOCIATION = "use_case_association", use_case("Association", 0, 1, &[("RelationshipName", "\"\"")]);
    UC_DEPENDENCY = "use_case_dependency", use_case("Dependency", 12, 2, &[("RelationshipName", "\"\"")]);
    UC_EXTEND = "use_case_extend", use_case("Extend", 1, 2, &[("RelationshipName", "\"\u{ab}extend\u{bb}\"")]);
    UC_GENERALIZATION = "use_case_generalization", use_case("Generalization", 14, 1, &[("RelationshipName", "\"\"")]);
    UC_INCLUDE = "use_case_include", use_case("Include", 1, 2, &[("RelationshipName", "\"\u{ab}include\u{bb}\"")]);
    MESSAGE_ASYNC = "message_asynchronous", message("Asynchronous", 3, 1, &[("IsAsync", "1"), ("IsReturn", "FALSE")]);
    MESSAGE_CALL = "message_call", message("Message", 4, 1, &[("IsAsync", "0"), ("IsReturn", "FALSE")]);
    MESSAGE_RETURN = "message_return", message("Return Message", 3, 2, &[("IsAsync", "0"), ("IsReturn", "TRUE")]);
    CROWS_BEGIN_DEFAULT = "begin_default", crows("Default", Side::Begin, BEGIN_WORD);
    CROWS_BEGIN_ZERO_MANY = "begin_zero_or_more", crows("Zero or more", Side::Begin, &[("BeginCardinality", "\"Zero or many\"")]);
    CROWS_BEGIN_ONE_MANY = "begin_one_or_more", crows("1 or more", Side::Begin, &[("BeginCardinality", "\"One or many\"")]);
    CROWS_BEGIN_ONE = "begin_one_and_only_one", crows("1 and only 1", Side::Begin, &[("BeginCardinality", "\"Exactly one\"")]);
    CROWS_BEGIN_ZERO_ONE = "begin_zero_or_one", crows("Zero or 1", Side::Begin, &[("BeginCardinality", "\"Zero or one\"")]);
    CROWS_END_DEFAULT = "end_default", crows("Default", Side::End, END_WORD);
    CROWS_END_ZERO_MANY = "end_zero_or_more", crows("Zero or more", Side::End, &[("EndCardinality", "\"Zero or many\"")]);
    CROWS_END_ONE_MANY = "end_one_or_more", crows("1 or more", Side::End, &[("EndCardinality", "\"One or many\"")]);
    CROWS_END_ONE = "end_one_and_only_one", crows("1 and only 1", Side::End, &[("EndCardinality", "\"Exactly one\"")]);
    CROWS_END_ZERO_ONE = "end_zero_or_one", crows("Zero or 1", Side::End, &[("EndCardinality", "\"Zero or one\"")]);
    UB_BEGIN_AGGREGATION = "begin_aggregation", ub("Aggregation", Side::Begin, End::N(22));
    UB_BEGIN_ASSOCIATION = "begin_association", ub("Association", Side::Begin, End::N(0));
    UB_BEGIN_COMPOSITION = "begin_composition", ub("Composition", Side::Begin, End::Composite);
    UB_BEGIN_DEPENDENCY = "begin_dependency", ub("Dependency", Side::Begin, End::N(12));
    UB_BEGIN_INHERITANCE = "begin_inheritance", ub("Inheritance", Side::Begin, End::N(14));
    UB_END_AGGREGATION = "end_aggregation", ub("Aggregation", Side::End, End::N(22));
    UB_END_ASSOCIATION = "end_association", ub("Association", Side::End, End::N(0));
    UB_END_COMPOSITION = "end_composition", ub("Composition", Side::End, End::Composite);
    UB_END_DEPENDENCY = "end_dependency", ub("Dependency", Side::End, End::N(12));
    UB_END_INHERITANCE = "end_inheritance", ub("Inheritance", Side::End, End::N(14));
}
