//! A rule's expressions, parsed once and worked out on many sheets.
//!
//! The check of a diagram works the filter and the test of each rule out on each target: thousands of sheets for one text. [`evaluate_text`](crate::evaluate_text) makes an evaluator, with
//! its lookups, for every call; here one [`Evaluation`] keeps its lookups (the ties of a shape, the glue of a page) from one target to the next, and an [`Expression`] is parsed once. **An
//! evaluation is a validation evaluation** ([`EvalOptions::validation`](crate::EvalOptions::validation) is set): the validation functions work, and nothing is written (a `SETF` is inert, and the
//! document is only borrowed). Its budget is the one it is made with, and [`Evaluation::exhausted`] says when it has run out: the caller counts the target it stopped on as failed and goes no
//! further with the rule.

use std::sync::Arc;

use diacraft_doc::{Document, SheetRef};
use diacraft_formula::{Expr, Formula, ParseError, Qualifier};

use crate::eval::{Budget, Env, EvalCtx, EvalOptions, Evaluator, OperandMode, SetfMode};
use crate::registry::lookup;
use crate::value::{CellError, Value};

/// Whether the evaluator has the function called `name` (in any letter case): what a rule needs of each function it calls, to be run by DiaCraft at all.
#[must_use]
pub fn knows_function(name: &str) -> bool {
    lookup(name).is_some()
}

/// The functions that act (the reference's page lists them as ones a rule may call and should not): a validation evaluation does nothing for each, and the call is TRUE. `SETF` and
/// `SETATREF` are not here: the evaluator has them, and a validation evaluation never writes what they ask (`SetfMode::Inert`).
const ACTION_FUNCTIONS: [&str; 8] = ["CALLTHIS", "DOCMD", "GOTOPAGE", "HYPERLINK", "OPENFILE", "PLAYSOUND", "RUNADDON", "RUNADDONWARGS"];

/// Whether `name` is a function that acts, which a validation evaluation does nothing for (see [`ACTION_FUNCTIONS`]).
#[must_use]
pub fn is_action_function(name: &str) -> bool {
    ACTION_FUNCTIONS.iter().any(|f| f.eq_ignore_ascii_case(name))
}

/// An expression, parsed. A text that does not parse is an expression too: it gives [`Expression::syntax_error`], and working it out gives an error value, as a text that cannot be worked
/// out does.
#[derive(Clone, Debug)]
pub struct Expression {
    formula: Arc<Formula>,
}

impl Expression {
    /// Parses `text`.
    #[must_use]
    pub fn parse(text: &str) -> Expression {
        Expression { formula: Arc::new(diacraft_formula::parse(text)) }
    }

    /// Why the text does not parse, if it does not.
    #[must_use]
    pub fn syntax_error(&self) -> Option<ParseError> {
        self.formula.ast.as_ref().err().copied()
    }

    /// The name of every function the expression calls, as written, in the order met, each name once (without regard to letter case). A text that does not parse calls none.
    #[must_use]
    pub fn function_names(&self) -> Vec<Arc<str>> {
        let Ok(root) = &self.formula.ast else { return Vec::new() };
        let mut out: Vec<Arc<str>> = Vec::new();
        let mut stack: Vec<&Expr> = vec![root];
        while let Some(e) = stack.pop() {
            match e {
                Expr::Call(c) => {
                    if !out.iter().any(|n| n.eq_ignore_ascii_case(&c.name)) {
                        out.push(Arc::clone(&c.name));
                    }
                    for q in &c.qualifiers {
                        if let Qualifier::Call { name, args } = q {
                            if !out.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                                out.push(Arc::clone(name));
                            }
                            stack.extend(args.iter().rev().flatten());
                        }
                    }
                    stack.extend(c.args.iter().rev().flatten());
                }
                Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
                Expr::Binary(_, a, b) => {
                    stack.push(b);
                    stack.push(a);
                }
                _ => {}
            }
        }
        out
    }
}

/// A validation evaluation of one document: expressions worked out on its sheets, one after the other, sharing what the evaluator builds.
pub struct Evaluation<'d> {
    ev: Evaluator<'d, 'static>,
}

impl<'d> Evaluation<'d> {
    /// An evaluation of `doc` within `budget`. Other cells are worked out as a recalculation would (`OperandMode::Live`), and a `SETF` writes nothing.
    #[must_use]
    pub fn new(doc: &'d Document, budget: Budget) -> Evaluation<'d> {
        let options = EvalOptions { operands: OperandMode::Live, setf: SetfMode::Inert, validation: true, ..EvalOptions::default() };
        Evaluation { ev: Evaluator::owning(doc, EvalCtx::new(options, budget)) }
    }

    /// Works `expression` out on `sheet` (the sheet its references and calls are read on). A text that does not parse is the bad-argument error, and a run the budget stopped is
    /// the loop error ([`Evaluation::exhausted`] says which).
    pub fn evaluate(&mut self, sheet: &SheetRef, expression: &Expression) -> Value {
        let Ok(expr) = &expression.formula.ast else { return Value::Error(CellError::Value) };
        let env = Env::new(sheet.clone(), None);
        self.ev.eval(expr, &env)
    }

    /// Whether the budget has run out, of steps or of memory: everything worked out after that is an error and not a result.
    #[must_use]
    pub fn exhausted(&self) -> bool {
        self.ev.exhausted()
    }

    /// The steps the budget has left.
    #[must_use]
    pub fn steps_left(&self) -> u64 {
        self.ev.steps_left()
    }
}
