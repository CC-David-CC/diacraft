//! Icon sets: an item draws the set's master of the `icon-sets` stencil, copied into its style master. The icon shown is the one
//! the top group's `msvCalloutIconNumber` names, counted from 0 (-1 for none), and the set's Display Icon row (Data Icon on Filled circles) follows it. Icon set 1 to 4 are not in the
//! stencil: `own_sets` draws them, with the same row.
//!
//! * Our rule until the reference's rule has been read. Rule N of the five shows icon N of the set. The first rule that holds wins; where none holds, no icon shows. A set uses
//!   as many rules as it has icons (`definition::rule_rows`). How a rule holds is told by the formula of the member (`icon_rule`: are worked out in it).
//! * Our rule. A member on a page holds its own `visDGField…` row, which reads the host's value of the field, and `msvCalloutIconNumber`, the formula that gives the icon from it.
//!   Each operand that is another field or an expression, and a field that is an expression, is worked out in a `User` row of the host as Color by Value's values are (`DiaCraftDgValue`),
//!   which the member's formula reads. A change of Shape Data works the icon out again with no help of the program's.

use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, RowKey, SectionKey, Shape, Value};

use super::VALUE_ROW;
use super::definition::{Item, Operand, OperandKind, RULES, rule_rows};
use super::host::{braced, field_named};
use super::icon_rule::{self, Arg, PageRule, Side};
use super::saved::ICON_NUMBER_ROW;
use crate::draw::shapedata::{Field, Kind};
use crate::draw::{Problem, fields};
use crate::schedule::dates;
use crate::stencil::MasterSpec;

/// The master of the `icon-sets` stencil that the style `name` is; `None` for a set that is not built (Icon set 1 to 4).
pub(super) fn master_of(style: &str) -> Option<&'static MasterSpec> {
    let id = format!("icon-sets.{}", style.to_ascii_lowercase().replace(' ', "-"));
    crate::stencil::find_master(&id).filter(|m| m.id == id)
}

/// The Shape Data row of a set's master that says which icon shows.
fn row_of(master: &MasterSpec) -> &'static str {
    if master.id == "icon-sets.filled-circles" { "DataIcon" } else { "DisplayIcon" }
}

pub(super) fn row_cell(row: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), "Value")
}

/// Makes the Display Icon row (Data Icon on Filled circles) of `shape`, one of the shapes the set's master draws, follow the `msvCalloutIconNumber` of the shape `top` that holds them:
/// the number plus one, and none (0) for a number outside the set's five. A shape without the row is left as it is.
pub(super) fn follow_number(shape: &mut Shape, set: &MasterSpec, top: u32, icon: usize) -> Result<(), Problem> {
    follow_row(shape, row_of(set), top, icon)
}

/// [`follow_number`] for the row `row`, which a set of DiaCraft's own (`own_sets`) names too.
pub(super) fn follow_row(shape: &mut Shape, row: &str, top: u32, icon: usize) -> Result<(), Problem> {
    let holds = shape.sheet.section(&SectionKey::new("Property", None)).is_some_and(|s| s.row(&RowKey::name(row)).is_some());
    if !holds {
        return Ok(());
    }
    let number = format!("Sheet.{top}!User.{ICON_NUMBER_ROW}");
    let formula = format!("IF(AND({number}>=0,{number}<{RULES}),{number}+1,0)");
    // The value the cell holds is the icon number `icon` as the formula gives it: the number plus one, and none (0) for a number outside the set.
    let shown = if icon < RULES { icon + 1 } else { 0 };
    shape.counted_sheet().set_cell(&row_cell(row), Cell::with_formula(&formula, Some(Value::from_text(&shown.to_string()))))?;
    Ok(())
}

/// The name of the `User` row that works out the operand `which` (0 the first, 1 the second) of rule `rule` of item `n`, all counted from 1 but `which`.
fn operand_row(n: usize, rule: usize, which: usize) -> String {
    let end = if which == 0 { "A" } else { "B" };
    format!("{VALUE_ROW}{n}R{rule}{end}")
}

/// The `User` rows, each with its formula, that work out the operands of item `n` (counted from 1) that are formulas: an expression, or another field of the shape.
pub(super) fn operand_rows(item: &Item, n: usize, listed: &[Field]) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    for (rule, r) in item.rules.iter().zip(1_usize..) {
        for (which, operand) in [&rule.first, &rule.second].into_iter().enumerate() {
            let Some(operand) = operand else { continue };
            let formula = match operand.kind {
                OperandKind::Expression => {
                    let text = operand.text.trim();
                    diacraft_formula::parse(text).ast.is_ok().then(|| text.to_owned())
                }
                OperandKind::Field => {
                    let label = braced(&operand.text).unwrap_or_else(|| operand.text.trim());
                    field_named(listed, label).filter(|f| fields::writable(&f.row)).map(|f| format!("Prop.{}", f.row))
                }
                OperandKind::Value | OperandKind::Date => None,
            };
            if let Some(formula) = formula {
                rows.push((operand_row(n, r, which), formula));
            }
        }
    }
    rows
}

/// What decides how the rules of a page member compare its field: what the field is.
pub(super) struct Basis {
    pub side: Side,
    /// The field is a percentage, held as a share of one and compared in percent.
    pub percent: bool,
}

/// The basis of the item whose field is `field`; `None` is an expression's, whose value is told when the formula is worked out.
pub(super) fn basis(field: Option<&Field>) -> Basis {
    let Some(field) = field else { return Basis { side: Side::Dynamic, percent: false } };
    let side = match field.kind {
        _ if !field.known => Side::Number,
        Kind::Number | Kind::Currency | Kind::Duration => Side::Number,
        Kind::Date => Side::Date,
        _ => Side::Text,
    };
    let percent = field.unit.as_deref().and_then(diacraft_units::parse_unit) == Some(diacraft_units::Unit::Percent);
    Basis { side, percent }
}

/// What an operand of a rule is in the formula of a page member of item `n` on the shape `host`.
fn arg_of(operand: Option<&Operand>, host: u32, row: &str, wanted: &HashSet<String>, side: Side) -> Arg {
    let Some(operand) = operand else { return Arg::Missing };
    match operand.kind {
        OperandKind::Value => {
            let text = operand.text.trim();
            if icon_rule::literal(text).is_some() { Arg::Num(text.to_owned()) } else { Arg::Text(operand.text.clone()) }
        }
        OperandKind::Date => match dates::parse(&operand.text).map(dates::serial) {
            Some(serial) if side != Side::Text => Arg::Day(serial, operand.text.clone()),
            _ => Arg::Text(operand.text.clone()),
        },
        OperandKind::Expression | OperandKind::Field if wanted.contains(row) => Arg::Cell(format!("Sheet.{host}!User.{row}")),
        OperandKind::Expression | OperandKind::Field => Arg::Missing,
    }
}

/// The `User` rows, each with its cell, that a page member of the icon set item `n` (counted from 1) of the shape `host` holds of its own: its `visDGField` row `suffix`, which reads
/// the value `source` gives, and `msvCalloutIconNumber`, the IF chain of the rules over that row.
pub(super) fn member_rows(host: u32, n: usize, item: &Item, source: &str, basis: &Basis, listed: &[Field], suffix: u32) -> Vec<(String, Cell)> {
    let field_row = format!("visDGField{suffix:X}");
    let wanted: HashSet<String> = operand_rows(item, n, listed).into_iter().map(|(row, _)| row).collect();
    let rules: Vec<PageRule> = item
        .rules
        .iter()
        .enumerate()
        .take(rule_rows(&item.style))
        .filter(|(_, rule)| rule.is_used())
        .map(|(at, rule)| PageRule {
            value: at,
            operator: rule.operator,
            first: arg_of(rule.first.as_ref(), host, &operand_row(n, at + 1, 0), &wanted, basis.side),
            second: arg_of(rule.second.as_ref(), host, &operand_row(n, at + 1, 1), &wanted, basis.side),
        })
        .collect();
    let formula = icon_rule::page_formula(&format!("User.{field_row}"), basis.side, &rules);
    let read = if basis.percent { format!("{source}*100") } else { source.to_owned() };
    vec![(field_row, Cell::with_formula(&read, None)), (ICON_NUMBER_ROW.to_owned(), Cell::with_formula(&formula, None))]
}
