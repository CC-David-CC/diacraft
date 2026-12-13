//! The rules of an icon set as the formulas that hold them (the reference census of 2026-12-11): no row of a member
//! names an operator, so the rules are the **IF chain** of `visDGCalloutIconNumber` on a definition's member and of `msvCalloutIconNumber` on a page's.
//!
//! * On a definition's member: one `User` row `visDGField`*n* for each constant operand value of the rules that are not [Not Used] (each value once, in ascending order:
//!   numbers by value, then texts alphabetically with the letter case not told apart), then the field's own row, and `visDGCalloutIconNumber`: an IF for each of those rules in rule order, whose test compares the field's row with the
//!   operand rows by the rule's operator and whose value is the rule's number less one, the innermost else giving -1. The tests are DiaCraft's own beyond the reference's three read ones: a
//!   comparison for equals, does not equal and the order operators on numbers, AND for between, OR for not between, STRSAME for equals and does not equal on texts (NOT around it for does not
//!   equal), and ISERRVALUE of FIND for does not contain (NOT around it for contains: FIND gives `#VALUE!` where it finds nothing; the reference's functions). The two bounds of between and not
//!   between are numbers written in the formula, not references to their rows, which are written all the same. An operand's row holds its value: a number as it is, a text as a quoted formula. A row's `Prompt` says what is not a plain value
//!   (`date`, `expression`, `field`, or `blank` for an operand left empty).
//! * On a page's member the same chain over the member's own `visDGField` row, with the operands written into it as constants. DiaCraft's rule for what holds
//!   (a text value meets only the equality and contains operators; between needs numbers; a date compares its day; an operand that is none holds nothing) is worked out in the formula by what
//!   the field is, so that the calculation gives the icon with no help of the program's.
//! * A formula is read only where it is a chain of at most 64 IFs whose tests are of the forms over rows of the same member and whose values are
//!   whole numbers 0 to 4, each once, and which ends in a number; the rules are those of the chain, the others [Not Used].

use diacraft_doc::{Cell, FormulaSlot, RowKey, SectionKey, Sheet, Value};
use diacraft_formula::{BinaryOp, Call, Expr, Number, UnaryOp};
use diacraft_units::Unit;

use super::definition::{MAX_VALUE_CHARS, Operand, OperandKind, Operator, RULES, Rule};
use super::saved::{cut, string};
use crate::stencil::number_text;

/// The row of a definition's member that holds the number of the icon shown.
pub(super) const NUMBER_ROW: &str = "visDGCalloutIconNumber";
/// What `Prompt` of an operand's row says for an operand left empty.
const BLANK: &str = "blank";
/// The most IFs of a formula that is read.
const MAX_IFS: usize = 64;

/// A text as a formula holds it: in quotes, a quote doubled.
pub(super) fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

fn number_of(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Number(Number::Measured { value, unit: Unit::Unitless, power: None }) => Some(*value),
        Expr::Unary(UnaryOp::Minus, inner) => match &**inner {
            Expr::Number(Number::Measured { value, unit: Unit::Unitless, power: None }) => Some(-*value),
            _ => None,
        },
        _ => None,
    }
}

/// The number a text writes as a plain literal of a formula (no unit, no space), and so is compared as a number.
pub(super) fn literal(text: &str) -> Option<f64> {
    if text.is_empty() || text.trim() != text {
        return None;
    }
    diacraft_formula::parse(text).ast.ok().and_then(|expr| number_of(&expr)).filter(|n| n.is_finite())
}

/// A rule's operand as the chain of a definition's member refers to it, and whether it is compared as a number.
pub(super) struct Refer {
    pub refer: String,
    pub numeric: bool,
    /// The operand as a number written in a formula, where it is a plain number: the bounds of between and not between are written so.
    pub inline: Option<String>,
}

impl Refer {
    /// What a bound of between or not between is in the formula: the number itself where the operand is a plain number, else a reference to its row.
    fn bound(&self) -> &str {
        self.inline.as_deref().unwrap_or(&self.refer)
    }
}

/// One rule that is used, for [`master_formula`]: the number of the icon it shows (counted from 0) and what it compares with.
pub(super) struct Used {
    pub value: usize,
    pub operator: Operator,
    pub first: Refer,
    pub second: Refer,
}

/// The test of one rule of over the field's row `f`.
fn master_test(f: &str, rule: &Used) -> Option<String> {
    let a = &rule.first.refer;
    let (low, high) = (rule.first.bound(), rule.second.bound());
    Some(match rule.operator {
        Operator::NotUsed => return None,
        Operator::Equals if rule.first.numeric => format!("{f}={a}"),
        Operator::Equals => format!("STRSAME({f},{a})"),
        Operator::DoesNotEqual if rule.first.numeric => format!("{f}<>{a}"),
        Operator::DoesNotEqual => format!("NOT(STRSAME({f},{a}))"),
        Operator::GreaterThan => format!("{f}>{a}"),
        Operator::GreaterThanOrEqualTo => format!("{f}>={a}"),
        Operator::LessThan => format!("{f}<{a}"),
        Operator::LessThanOrEqualTo => format!("{f}<={a}"),
        Operator::Between => format!("AND({f}>={low},{f}<={high})"),
        Operator::NotBetween => format!("OR({f}<{low},{f}>{high})"),
        Operator::Contains => format!("NOT(ISERRVALUE(FIND({a},{f})))"),
        Operator::DoesNotContain => format!("ISERRVALUE(FIND({a},{f}))"),
    })
}

/// The formula of `visDGCalloutIconNumber`: an IF for each used rule in the order given, the innermost else -1.
pub(super) fn master_formula(field: &str, rules: &[Used]) -> String {
    let mut text = "-1".to_owned();
    for rule in rules.iter().rev() {
        if let Some(test) = master_test(field, rule) {
            text = format!("IF({test},{},{text})", rule.value);
        }
    }
    text
}

// ---- the operand rows ---------------------------------------------------------------------------------------------------------

/// What the `Value` cell of an operand's row holds: a number as it is, a text as a quoted formula; an expression, a field's label and a blank as text, told by the row's `Prompt`.
pub(super) fn operand_cell(operand: Option<&Operand>) -> Cell {
    let Some(operand) = operand else { return string("") };
    let text = operand.text.as_str();
    match (operand.kind, literal(text)) {
        (OperandKind::Value, Some(n)) if number_text(n) == text => Cell::constant(Value::from_text(text)),
        (OperandKind::Value, Some(n)) => Cell::with_formula(text, Some(Value::from_text(&number_text(n)))),
        (OperandKind::Value | OperandKind::Date, _) => Cell::with_formula(&quoted(text), Some(Value::from_text(text))).with_unit("STR"),
        (OperandKind::Expression | OperandKind::Field, _) => string(text),
    }
}

/// What the `Prompt` of an operand's row says: its kind where it is not a plain value, `blank` for none.
pub(super) fn operand_prompt(operand: Option<&Operand>) -> &'static str {
    match operand.map(|o| o.kind) {
        None => BLANK,
        Some(OperandKind::Value) => "",
        Some(kind) => kind.word(),
    }
}

/// Whether an operand is compared as a number: a value that is a plain number.
pub(super) fn is_numeric(operand: Option<&Operand>) -> bool {
    operand.is_some_and(|o| o.kind == OperandKind::Value && literal(&o.text).is_some())
}

/// The operand the row `name` of the sheet of a member holds: `None` where there is no such row, `Some(None)` for an operand left empty.
pub(super) fn operand_in(sheet: &Sheet, name: &str) -> Option<Option<Operand>> {
    let row = sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(name))?;
    if row.del {
        return None;
    }
    let cell = row.cells.get("Value")?;
    let prompt = row.cells.get("Prompt").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
    if prompt == BLANK {
        return Some(None);
    }
    let mut kind = OperandKind::parse(prompt).unwrap_or(OperandKind::Value);
    let text = match &cell.formula {
        FormulaSlot::Local(f) => match &f.ast {
            Ok(Expr::Str(s)) => s.to_string(),
            Ok(expr) if number_of(expr).is_some() => f.source.trim().to_owned(),
            _ => {
                // A formula that works something out is an expression.
                if kind == OperandKind::Value {
                    kind = OperandKind::Expression;
                }
                f.source.to_string()
            }
        },
        _ => cell.value.as_ref().map_or_else(String::new, |v| v.text().to_owned()),
    };
    Some(Some(Operand { kind, text: cut(&text, MAX_VALUE_CHARS) }))
}

// ---- reading the chain --------------------------------------------------------------------------------------------------------

/// What a test of the chain compares the field with: a row of the member, or a number or a text written in the formula.
enum Slot<'a> {
    Row(&'a str),
    Number(f64),
    Text(&'a str),
}

/// One test of the chain read: the rule's operator, the field's row, and what its operands are.
struct Test<'a> {
    operator: Operator,
    field: &'a str,
    first: Slot<'a>,
    second: Option<Slot<'a>>,
}

/// The name of a `User` row an expression refers to: `User.name` or `User.name.Value`, with no qualifier before it.
fn row_name(expr: &Expr) -> Option<&str> {
    let Expr::Ref(reference) = expr else { return None };
    if !reference.qualifiers.is_empty() || reference.path.iter().any(|s| s.index.is_some()) {
        return None;
    }
    let mut names = reference.path.iter().map(|s| &*s.name);
    let (section, row) = (names.next()?, names.next()?);
    let cell_ok = names.next().is_none_or(|c| c.eq_ignore_ascii_case("Value")) && names.next().is_none();
    (section.eq_ignore_ascii_case("User") && cell_ok).then_some(row)
}

/// An operand of a test: a row of the member, or a number or a text written in the formula.
fn slot_of(expr: &Expr) -> Option<Slot<'_>> {
    if let Some(row) = row_name(expr) {
        return Some(Slot::Row(row));
    }
    if let Some(n) = number_of(expr) {
        return Some(Slot::Number(n));
    }
    match expr {
        Expr::Str(text) => Some(Slot::Text(text)),
        _ => None,
    }
}

/// `left op right`: the field's row on the left, an operand on the right.
fn compare(expr: &Expr) -> Option<(BinaryOp, &str, Slot<'_>)> {
    let Expr::Binary(op, left, right) = expr else { return None };
    Some((*op, row_name(left)?, slot_of(right)?))
}

fn strsame_args(call: &Call) -> Option<(&str, Slot<'_>)> {
    if !call.is("STRSAME") || !call.qualifiers.is_empty() {
        return None;
    }
    match call.args.as_slice() {
        [Some(field), Some(operand)] => Some((row_name(field)?, slot_of(operand)?)),
        _ => None,
    }
}

/// `ISERRVALUE(FIND(operand, field))`, or the same with ISERROR: the operand is not in the field (FIND gives `#VALUE!` where it finds nothing), as (field, operand).
fn missing(call: &Call) -> Option<(&str, Slot<'_>)> {
    if !(call.is("ISERRVALUE") || call.is("ISERROR")) || !call.qualifiers.is_empty() {
        return None;
    }
    let [Some(Expr::Call(find))] = call.args.as_slice() else { return None };
    let [Some(operand), Some(field)] = find.args.as_slice() else { return None };
    if !find.is("FIND") || !find.qualifiers.is_empty() {
        return None;
    }
    Some((row_name(field)?, slot_of(operand)?))
}

/// The two comparisons of a between or a not between: the field with the first operand, and with the second.
fn two_compares(args: &[Option<Expr>], low: BinaryOp, high: BinaryOp) -> Option<(&str, Slot<'_>, Slot<'_>)> {
    let [Some(first), Some(second)] = args else { return None };
    let ((op_a, field_a, a), (op_b, field_b, b)) = (compare(first)?, compare(second)?);
    (op_a == low && op_b == high && field_a == field_b).then_some((field_a, a, b))
}

/// The call forms of a test: STRSAME, NOT around it, ISERRVALUE of FIND (and NOT around it), AND and OR.
fn call_test(call: &Call) -> Option<Test<'_>> {
    if !call.qualifiers.is_empty() {
        return None;
    }
    if call.is("STRSAME") {
        let (field, first) = strsame_args(call)?;
        return Some(Test { operator: Operator::Equals, field, first, second: None });
    }
    if let Some((field, first)) = missing(call) {
        return Some(Test { operator: Operator::DoesNotContain, field, first, second: None });
    }
    if call.is("NOT") {
        let [Some(Expr::Call(inner))] = call.args.as_slice() else { return None };
        if let Some((field, first)) = missing(inner) {
            return Some(Test { operator: Operator::Contains, field, first, second: None });
        }
        let (field, first) = strsame_args(inner)?;
        return Some(Test { operator: Operator::DoesNotEqual, field, first, second: None });
    }
    let (operator, low, high) = if call.is("AND") {
        (Operator::Between, BinaryOp::Ge, BinaryOp::Le)
    } else if call.is("OR") {
        (Operator::NotBetween, BinaryOp::Lt, BinaryOp::Gt)
    } else {
        return None;
    };
    let (field, first, second) = two_compares(&call.args, low, high)?;
    Some(Test { operator, field, first, second: Some(second) })
}

/// The test an IF's condition is, if it is one.
fn test_of(expr: &Expr) -> Option<Test<'_>> {
    match expr {
        Expr::Call(call) => call_test(call),
        Expr::Binary(..) => {
            let (op, field, first) = compare(expr)?;
            let operator = match op {
                BinaryOp::Eq => Operator::Equals,
                BinaryOp::Ne => Operator::DoesNotEqual,
                BinaryOp::Gt => Operator::GreaterThan,
                BinaryOp::Ge => Operator::GreaterThanOrEqualTo,
                BinaryOp::Lt => Operator::LessThan,
                BinaryOp::Le => Operator::LessThanOrEqualTo,
                _ => return None,
            };
            Some(Test { operator, field, first, second: None })
        }
        _ => None,
    }
}

/// The icon number an IF gives: a whole number 0 to 4.
fn icon_number(expr: &Expr) -> Option<usize> {
    let n = number_of(expr).filter(|n| n.fract() == 0.0 && (0.0..RULES as f64).contains(n))?;
    Some(n as usize)
}

/// What a chain holds: the rules by their numbers, and the row of the field they compare.
pub(super) struct Chain {
    pub rules: Vec<Rule>,
    pub field_row: Option<String>,
}

/// The operand a slot of a test is: the one the row holds, or the number or text written in the formula.
fn operand_of(slot: &Slot<'_>, operand: &impl Fn(&str) -> Option<Option<Operand>>) -> Option<Option<Operand>> {
    match slot {
        Slot::Row(name) => operand(name),
        Slot::Number(n) => Some(Some(Operand { kind: OperandKind::Value, text: number_text(*n) })),
        Slot::Text(text) => Some(Some(Operand { kind: OperandKind::Value, text: cut(text, MAX_VALUE_CHARS) })),
    }
}

/// The rules of the formula `expr`, with each operand taken from its row by `operand`; `None` where the formula is not one DiaCraft reads whole.
pub(super) fn read(expr: &Expr, operand: impl Fn(&str) -> Option<Option<Operand>>) -> Option<Chain> {
    let mut rules: Vec<Rule> = vec![Rule::default(); RULES];
    let mut seen = [false; RULES];
    let mut field_row: Option<&str> = None;
    let mut at = expr;
    let mut ifs = 0_usize;
    while let Expr::Call(call) = at {
        let [Some(test), Some(value), Some(rest)] = call.args.as_slice() else { return None };
        if !call.is("IF") || !call.qualifiers.is_empty() {
            return None;
        }
        ifs += 1;
        if ifs > MAX_IFS {
            return None;
        }
        let test = test_of(test)?;
        let number = icon_number(value)?;
        if field_row.is_some_and(|f| f != test.field) || seen.get(number).copied() != Some(false) {
            return None;
        }
        field_row = Some(test.field);
        let first = operand_of(&test.first, &operand)?;
        let second = match &test.second {
            Some(slot) => operand_of(slot, &operand)?,
            None => None,
        };
        *seen.get_mut(number)? = true;
        *rules.get_mut(number)? = Rule { operator: test.operator, first, second };
        at = rest;
    }
    number_of(at)?;
    Some(Chain { rules, field_row: field_row.map(str::to_owned) })
}

// ---- the formula of a page's member -------------------------------------------------------------------------------------------

/// What a page member's field row holds, which decides how the rules compare it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    /// A number, a currency or a duration: the order operators work.
    Number,
    /// A date: its day is compared, and one never set is no day.
    Date,
    /// A text, a list or a truth: only equals, does not equal, contains and does not contain hold.
    Text,
    /// An expression, whose value may be either: told when the formula is worked out.
    Dynamic,
}

/// What a rule compares the field with, as the member's formula holds it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Arg {
    /// The operand is none, or cannot be read: the rule holds nothing.
    Missing,
    /// A number, as typed.
    Num(String),
    /// A text, as typed.
    Text(String),
    /// A date: its serial, and as typed.
    Day(f64, String),
    /// A cell of the host that works out an expression or another field.
    Cell(String),
}

/// A text as a comparison and a search take it: in quotes, a truth in capitals as the calculation writes it.
pub(super) fn words(text: &str) -> String {
    let truth = text.eq_ignore_ascii_case("TRUE") || text.eq_ignore_ascii_case("FALSE");
    quoted(&if truth { text.to_ascii_uppercase() } else { text.to_owned() })
}

impl Arg {
    /// The operand as the text a text comparison and a search use.
    fn words(&self) -> Option<String> {
        match self {
            Arg::Missing => None,
            Arg::Num(text) | Arg::Text(text) | Arg::Day(_, text) => Some(words(text)),
            Arg::Cell(refer) => Some(refer.clone()),
        }
    }

    /// The operand as a number in a formula, and whether it is a day.
    fn number(&self) -> Option<(String, bool)> {
        match self {
            Arg::Num(text) => Some((text.clone(), false)),
            Arg::Day(serial, _) => Some((number_text(*serial), true)),
            Arg::Cell(refer) => Some((refer.clone(), false)),
            Arg::Missing | Arg::Text(_) => None,
        }
    }

    fn is_cell(&self) -> bool {
        matches!(self, Arg::Cell(_))
    }
}

/// One used rule of a page member's formula.
pub(super) struct PageRule {
    pub value: usize,
    pub operator: Operator,
    pub first: Arg,
    pub second: Arg,
}

/// The test that `x` is a number.
pub(super) fn is_number(x: &str) -> String {
    format!("NOT(ISERRVALUE({x}+0))")
}

/// What the field must be for an order operator to hold: a number, or a date that is set.
fn field_guard(f: &str, side: Side) -> String {
    if side == Side::Date { format!("{f}>0") } else { is_number(f) }
}

/// The part of `f` that is compared with an operand: its day for a date operand.
fn compared(f: &str, day: bool) -> String {
    if day { format!("INT({f})") } else { f.to_owned() }
}

/// Whether `f` equals the operand `a`.
fn equals(f: &str, side: Side, a: &Arg) -> Option<String> {
    let words = a.words()?;
    if side == Side::Text {
        return Some(format!("STRSAME({f},{words})"));
    }
    Some(match a {
        Arg::Num(n) if side == Side::Dynamic => format!("IF({},{f}={n},STRSAME({f},{words}))", is_number(f)),
        Arg::Num(n) => format!("AND({},{f}={n})", field_guard(f, side)),
        Arg::Day(serial, _) => format!("AND({},INT({f})={})", field_guard(f, side), number_text(*serial)),
        Arg::Cell(refer) => format!("IF(AND({},{}),{f}={refer},STRSAME({f},{refer}))", is_number(f), is_number(refer)),
        Arg::Text(_) | Arg::Missing => format!("STRSAME({f},{words})"),
    })
}

/// The test of an order operator (`op` is `>`, `>=`, `<` or `<=`).
fn ordered(f: &str, side: Side, op: &str, a: &Arg) -> Option<String> {
    if side == Side::Text {
        return None;
    }
    let (number, day) = a.number()?;
    let mut tests = vec![field_guard(f, side)];
    if a.is_cell() {
        tests.push(is_number(&number));
    }
    tests.push(format!("{}{op}{number}", compared(f, day)));
    Some(format!("AND({})", tests.join(",")))
}

/// The test of between and not between.
fn between(f: &str, side: Side, rule: &PageRule) -> Option<String> {
    if side == Side::Text {
        return None;
    }
    let ((a, day), (b, _)) = (rule.first.number()?, rule.second.number()?);
    let mut tests = vec![field_guard(f, side)];
    for arg in [&rule.first, &rule.second] {
        if let Arg::Cell(refer) = arg {
            tests.push(is_number(refer));
        }
    }
    let lhs = compared(f, day);
    tests.push(if rule.operator == Operator::Between { format!("AND({lhs}>={a},{lhs}<={b})") } else { format!("OR({lhs}<{a},{lhs}>{b})") });
    Some(format!("AND({})", tests.join(",")))
}

/// The test of one used rule of a page member's formula over the field row `f`; `None` where the rule can hold nothing.
fn page_test(f: &str, side: Side, rule: &PageRule) -> Option<String> {
    let a = &rule.first;
    match rule.operator {
        Operator::NotUsed => None,
        Operator::Equals => equals(f, side, a),
        Operator::DoesNotEqual => equals(f, side, a).map(|test| format!("NOT({test})")),
        Operator::GreaterThan => ordered(f, side, ">", a),
        Operator::GreaterThanOrEqualTo => ordered(f, side, ">=", a),
        Operator::LessThan => ordered(f, side, "<", a),
        Operator::LessThanOrEqualTo => ordered(f, side, "<=", a),
        Operator::Between | Operator::NotBetween => between(f, side, rule),
        Operator::Contains => a.words().map(|words| format!("NOT(ISERRVALUE(FIND({words},{f})))")),
        Operator::DoesNotContain => a.words().map(|words| format!("ISERRVALUE(FIND({words},{f}))")),
    }
}

/// The formula of `msvCalloutIconNumber` of a page's member: an IF for each rule that can hold, in the order given, the innermost else -1.
pub(super) fn page_formula(field: &str, side: Side, rules: &[PageRule]) -> String {
    let mut text = "-1".to_owned();
    for rule in rules.iter().rev() {
        if let Some(test) = page_test(field, side, rule) {
            text = format!("IF({test},{},{text})", rule.value);
        }
    }
    text
}

#[cfg(kani)]
mod kani_proofs {
    //! The icon number an IF of a chain gives, `icon_number`. It replaces the part of the harness of the former `rules::first_met` that
    //! said the rule met is a number in the icon set's range. The rest of the laws of `rules::holds` and `rules::first_met` (which rule holds, and the
    //! first that holds wins) are now in formula text that `page_formula` writes and the formula engine works out, and that text is out of Kani's reach (O).
    use super::*;

    /// How a number stands in the tree: written plain, after a minus, or after a plus.
    #[derive(Clone, Copy, PartialEq)]
    enum Sign {
        Plain,
        Minus,
        Plus,
    }

    /// `icon_number` for **every** number literal, NaN included, in any unit, with a power of its unit or none, written plain, after a minus or after a plus: an
    /// icon number exactly for a plain or negated unitless literal with no power whose number is one of the whole numbers 0 to 4 (a negative zero is 0), and then
    /// that number. The infinities are left out: `f64::fract` of one is `inf - inf`, a NaN, which Kani's NaN check reports. By reading, that NaN is not 0, so they
    /// give none. This is the one smaller retry of the first form, which ran past 600 s: the same inputs, the tree let go without its drop (as `label.rs` does), and
    /// the law said against the five whole numbers by name instead of through a second `fract`.
    #[kani::proof]
    #[kani::unwind(6)]
    fn the_icon_number_of_a_literal_is_the_whole_number_from_0_to_4_it_writes() {
        let value: f64 = kani::any();
        kani::assume(!value.is_infinite());
        let pick: usize = kani::any();
        kani::assume(pick < Unit::ALL.len());
        let unit = Unit::ALL[pick];
        let power: Option<i32> = kani::any();
        let sign = [Sign::Plain, Sign::Minus, Sign::Plus][kani::any::<bool>() as usize + kani::any::<bool>() as usize];
        let literal = Expr::Number(Number::Measured { value, unit, power });
        let expr = match sign {
            Sign::Plain => literal,
            Sign::Minus => Expr::Unary(UnaryOp::Minus, Box::new(literal)),
            Sign::Plus => Expr::Unary(UnaryOp::Plus, Box::new(literal)),
        };
        let written = if sign == Sign::Minus { -value } else { value };
        let read = sign != Sign::Plus && unit == Unit::Unitless && power.is_none();
        let whole = (0..RULES).find(|&k| written == k as f64);
        let got = icon_number(&expr);
        std::mem::forget(expr);
        assert_eq!(got, if read { whole } else { None });
        kani::cover!((got == Some(0)) & (sign == Sign::Minus), "a negated 0");
        kani::cover!(got == Some(RULES - 1), "the last icon");
        kani::cover!(read & (written == RULES as f64), "one past the last icon");
        kani::cover!(read & (written > 0.0) & (written < 1.0), "a fraction");
        kani::cover!(read & (written == -1.0), "the else of a chain");
        kani::cover!((sign == Sign::Plus) & (value == 1.0) & (unit == Unit::Unitless) & power.is_none(), "a 1 after a plus");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn formula_of(source: &str) -> Expr {
        diacraft_formula::parse(source).ast.expect("a formula")
    }

    fn used(value: usize, operator: Operator, first: &str, second: &str, numeric: bool) -> Used {
        let refer = |row: &str| Refer { refer: format!("User.{row}"), numeric, inline: None };
        Used { value, operator, first: refer(first), second: refer(second) }
    }

    fn value_operand(text: &str) -> Option<Option<Operand>> {
        Some(Some(Operand { kind: OperandKind::Value, text: text.to_owned() }))
    }

    #[test]
    fn a_plain_number_is_a_literal_and_a_text_with_a_space_or_a_unit_is_not() {
        for (text, want) in
            [("30", Some(30.0)), ("-5", Some(-5.0)), ("40.0", Some(40.0)), ("", None), (" 30", None), ("30 ", None), ("On", None), ("3 in", None)]
        {
            assert_eq!(literal(text), want, "{text:?}");
        }
    }

    #[test]
    fn the_chain_of_the_census_case_reads_back_as_its_three_rules() {
        let rules = [
            used(0, Operator::GreaterThanOrEqualTo, "visDGField2", "visDGField2", true),
            used(1, Operator::Between, "visDGField0", "visDGField1", true),
            used(2, Operator::LessThan, "visDGField0", "visDGField0", true),
        ];
        let text = master_formula("User.visDGField3", &rules);
        let rows = |name: &str| match name {
            "visDGField0" => value_operand("30"),
            "visDGField1" => value_operand("59"),
            "visDGField2" => value_operand("60"),
            _ => None,
        };
        let chain = read(&formula_of(&text), rows).expect("a chain");
        assert_eq!(chain.field_row.as_deref(), Some("visDGField3"));
        let operators: Vec<Operator> = chain.rules.iter().map(|r| r.operator).collect();
        assert_eq!(
            operators,
            [Operator::GreaterThanOrEqualTo, Operator::Between, Operator::LessThan, Operator::NotUsed, Operator::NotUsed],
            "{text}"
        );
        assert_eq!(chain.rules[1].second.as_ref().map(|o| o.text.as_str()), Some("59"));
        assert!(read(&formula_of(&text), |_| None).is_none(), "an operand with no row is not read");
    }

    #[test]
    fn the_bounds_of_between_and_not_between_are_numbers_in_the_formula_and_any_operand_may_be_written_there() {
        let bound = |row: &str, number: &str| Refer { refer: format!("User.{row}"), numeric: true, inline: Some(number.to_owned()) };
        for operator in [Operator::Between, Operator::NotBetween] {
            let rules = [Used { value: 1, operator, first: bound("visDGField0", "30"), second: bound("visDGField1", "59") }];
            let text = master_formula("User.visDGField2", &rules);
            assert!(!text.contains("visDGField0") && !text.contains("visDGField1"), "no reference to a bound's row: {text}");
            let chain = read(&formula_of(&text), |_| None).expect("read with no row at all");
            let held = &chain.rules[1];
            assert_eq!(held.operator, operator, "{text}");
            assert_eq!(
                (held.first.as_ref().map(|o| o.text.as_str()), held.second.as_ref().map(|o| o.text.as_str())),
                (Some("30"), Some("59")),
                "{text}"
            );
        }
        // A number and a text written in the formula are operands as a row's are, and both forms of contains are read.
        let chain = read(&formula_of("IF(STRSAME(User.f,\"On\"),0,IF(User.f>=60,1,-1))"), |_| None).expect("a chain");
        assert_eq!((chain.rules[0].operator, chain.rules[0].first.as_ref().map(|o| o.text.as_str())), (Operator::Equals, Some("On")));
        assert_eq!((chain.rules[1].operator, chain.rules[1].first.as_ref().map(|o| o.text.as_str())), (Operator::GreaterThanOrEqualTo, Some("60")));
        for (text, operator) in [
            ("IF(NOT(ISERRVALUE(FIND(\"f\",User.f))),0,-1)", Operator::Contains),
            ("IF(NOT(ISERROR(FIND(\"f\",User.f))),0,-1)", Operator::Contains),
            ("IF(ISERRVALUE(FIND(\"x\",User.f)),0,-1)", Operator::DoesNotContain),
            ("IF(ISERROR(FIND(\"x\",User.f)),0,-1)", Operator::DoesNotContain),
        ] {
            let chain = read(&formula_of(text), |_| None).expect("read");
            assert_eq!(chain.rules[0].operator, operator, "{text}");
        }
        assert!(master_formula("User.f", &[used(0, Operator::Contains, "a", "a", false)]).contains("NOT(ISERRVALUE(FIND("));
    }

    #[test]
    fn every_operator_of_the_forms_reads_back_as_itself() {
        for (operator, numeric) in [
            (Operator::Equals, true),
            (Operator::Equals, false),
            (Operator::DoesNotEqual, true),
            (Operator::DoesNotEqual, false),
            (Operator::GreaterThan, true),
            (Operator::GreaterThanOrEqualTo, true),
            (Operator::LessThan, true),
            (Operator::LessThanOrEqualTo, true),
            (Operator::Between, true),
            (Operator::NotBetween, true),
            (Operator::Contains, false),
            (Operator::DoesNotContain, false),
        ] {
            let rules = [used(3, operator, "visDGField0", "visDGField1", numeric)];
            let text = master_formula("User.visDGField2", &rules);
            let chain = read(&formula_of(&text), value_operand).expect("read");
            assert_eq!(chain.rules[3].operator, operator, "{text}");
            assert_eq!(chain.rules[3].second.is_some(), operator.operands() == 2, "{text}");
        }
    }

    #[test]
    fn a_formula_of_another_form_is_not_read_and_one_with_no_test_has_no_rules() {
        for text in [
            "IF(User.a>=User.b,5,-1)",
            "IF(User.a>=User.b,0,IF(User.a>=User.b,0,-1))",
            "IF(User.a>=User.b,0,IF(User.c>=User.b,1,-1))",
            "IF(User.a>=User.b,0,User.c)",
            "IF(Width>=User.b,0,-1)",
            "IF(User.a+User.b,0,-1)",
            "SUM(User.a,User.b,User.c)",
        ] {
            assert!(read(&formula_of(text), value_operand).is_none(), "{text}");
        }
        for text in ["0", "-1"] {
            let chain = read(&formula_of(text), value_operand).expect(text);
            assert!(chain.field_row.is_none() && chain.rules.iter().all(|r| r.operator == Operator::NotUsed), "{text}");
        }
    }

    #[test]
    fn a_chain_with_a_sixth_if_is_not_read() {
        let mut text = "-1".to_owned();
        for value in [0, 4, 3, 2, 1, 0] {
            text = format!("IF(User.a>=User.b,{value},{text})");
        }
        assert!(read(&formula_of(&text), value_operand).is_none());
    }

    #[test]
    fn the_cells_of_operands_read_back_as_the_operands_they_were_written_from() {
        let mut sheet = Sheet::default();
        let operands = [
            Some(Operand { kind: OperandKind::Value, text: "30".to_owned() }),
            Some(Operand { kind: OperandKind::Value, text: "40.0".to_owned() }),
            Some(Operand { kind: OperandKind::Value, text: "On \"x\"".to_owned() }),
            Some(Operand { kind: OperandKind::Value, text: String::new() }),
            Some(Operand { kind: OperandKind::Date, text: "2026-03-04".to_owned() }),
            Some(Operand { kind: OperandKind::Expression, text: "20+20".to_owned() }),
            Some(Operand { kind: OperandKind::Field, text: "{Target}".to_owned() }),
            None,
        ];
        for (at, operand) in operands.iter().enumerate() {
            let row = format!("r{at}");
            let value = diacraft_doc::CellAddr::in_row("User", None, RowKey::name(&row), "Value");
            sheet.set_cell(&value, operand_cell(operand.as_ref())).unwrap();
            let prompt = diacraft_doc::CellAddr::in_row("User", None, RowKey::name(&row), "Prompt");
            sheet.set_cell(&prompt, string(operand_prompt(operand.as_ref()))).unwrap();
        }
        for (at, operand) in operands.iter().enumerate() {
            assert_eq!(operand_in(&sheet, &format!("r{at}")), Some(operand.clone()), "{operand:?}");
        }
        assert_eq!(operand_in(&sheet, "nothing"), None);
    }

    fn page(rules: &[(usize, Operator, Arg, Arg)], side: Side) -> String {
        let rules: Vec<PageRule> = rules
            .iter()
            .map(|(value, operator, first, second)| PageRule { value: *value, operator: *operator, first: first.clone(), second: second.clone() })
            .collect();
        page_formula("User.visDGField5", side, &rules)
    }

    #[test]
    fn a_page_formula_gives_the_rules_that_can_hold_for_what_the_field_is() {
        let num = |t: &str| Arg::Num(t.to_owned());
        let rules = [(0, Operator::GreaterThanOrEqualTo, num("60"), Arg::Missing), (2, Operator::LessThan, num("30"), Arg::Missing)];
        assert_eq!(
            page(&rules, Side::Number),
            "IF(AND(NOT(ISERRVALUE(User.visDGField5+0)),User.visDGField5>=60),0,IF(AND(NOT(ISERRVALUE(User.visDGField5+0)),User.visDGField5<30),2,-1))"
        );
        assert_eq!(page(&rules, Side::Text), "-1", "an order operator holds nothing for a text");
        let words = [(1, Operator::Equals, Arg::Text("On".to_owned()), Arg::Missing)];
        assert_eq!(page(&words, Side::Text), "IF(STRSAME(User.visDGField5,\"On\"),1,-1)");
        assert_eq!(page(&[(0, Operator::Equals, Arg::Missing, Arg::Missing)], Side::Number), "-1", "an operand that is none holds nothing");
    }

    #[test]
    fn every_page_formula_parses() {
        for side in [Side::Number, Side::Date, Side::Text, Side::Dynamic] {
            for operator in Operator::ALL {
                for a in [
                    Arg::Num("4".to_owned()),
                    Arg::Text("x".to_owned()),
                    Arg::Day(46000.0, "2026-03-04".to_owned()),
                    Arg::Cell("Sheet.2!User.D".to_owned()),
                ] {
                    let text = page(&[(0, operator, a.clone(), a)], side);
                    assert!(diacraft_formula::parse(&text).ast.is_ok(), "{side:?} {operator:?}: {text}");
                }
            }
        }
    }
}
