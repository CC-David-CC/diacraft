//! Kani proofs of group K9 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The router's only budget, by induction. [`Work::new`] holds the law, and each step ([`Work::charge_for`], [`Work::charge`], [`Work::exhaust`]) keeps
//! it from **any** state that holds it, with any kind of step and any count; [`Work::absorb`] of any part is the part's four charges in turn, and so
//! keeps it too. The law:
//! - what is spent never passes the budget, and a refused charge leaves the work spent with the whole budget;
//! - the counts charged, kind by kind, sum exactly to what is spent until a charge is refused, and to no more after it.
//!
//! Besides the law: a charge is taken exactly when it fits what is left, and then adds its count to its own kind and to nothing else; once a charge is
//! refused every later one is refused and changes nothing; and [`Work::left`] is exactly the most a charge can still take. The counts the loops walk are
//! any numbers: the budget never reads them.
//!
//! **Not proved here:** the law after absorbing a part stated directly, with the four kinds summed afresh (it ran past the time a harness is given); it
//! stands by the four charges.

use super::{Counts, Step, Work};

fn any_counts() -> Counts {
    Counts { states: kani::any(), pushes: kani::any(), visits: kani::any(), lines: kani::any() }
}

fn any_step() -> Step {
    let kind: u8 = kani::any();
    match kind % 4 {
        0 => Step::State,
        1 => Step::Push,
        2 => Step::Visit,
        _ => Step::Line,
    }
}

/// The four counts added, exactly (no saturation).
fn sum(c: &Counts) -> u128 {
    u128::from(c.states) + u128::from(c.pushes) + u128::from(c.visits) + u128::from(c.lines)
}

/// The count of one kind of step.
fn of(c: &Counts, step: Step) -> u64 {
    match step {
        Step::State => c.states,
        Step::Push => c.pushes,
        Step::Visit => c.visits,
        Step::Line => c.lines,
    }
}

/// The law every state of a work holds.
fn holds(w: &Work) -> bool {
    let charged = sum(&w.charged);
    let spent = u128::from(w.spent);
    let counted = if w.over { charged <= spent } else { charged == spent };
    (w.spent <= w.budget) & (!w.over | (w.spent == w.budget)) & counted
}

/// Any state at all, whether or not it holds the law.
fn any_state() -> Work {
    Work { budget: kani::any(), spent: kani::any(), over: kani::any(), charged: any_counts(), walked: any_counts() }
}

/// Any state that holds the law.
fn any_work() -> Work {
    let w = any_state();
    kani::assume(holds(&w));
    w
}

fn same(a: &Work, b: &Work) -> bool {
    (a.budget == b.budget) & (a.spent == b.spent) & (a.over == b.over) & (a.charged == b.charged) & (a.walked == b.walked)
}

/// Whether `after` holds the counts of `before` with `n` added to the kind `step` alone.
fn added(before: &Counts, after: &Counts, step: Step, n: u64) -> bool {
    let one = |kind: Step| u128::from(of(after, kind)) == u128::from(of(before, kind)) + if kind == step { u128::from(n) } else { 0 };
    one(Step::State) & one(Step::Push) & one(Step::Visit) & one(Step::Line)
}

/// The base of the induction: a new work of any budget holds the law, has spent nothing and has the whole budget left.
#[kani::proof]
fn a_new_work_has_spent_nothing_and_holds_the_law() {
    let budget: u64 = kani::any();
    let w = Work::new(budget);
    assert!(holds(&w));
    assert!((w.spent() == 0) & !w.is_spent() & (w.left() == budget));
    assert!((w.charged() == Counts::default()) & (w.walked() == Counts::default()));
}

/// One charge from any state that holds the law, of any kind and any count: the law holds after it; the charge is taken exactly when the work is not
/// spent and the count fits what is left (no overflow on the way); a taken charge adds the count to what is spent and to its own kind alone, and the
/// counts charged then sum to what is spent (`Counts::total` does not saturate); a refused one spends the whole budget and leaves the counts as they were.
#[kani::proof]
fn a_charge_keeps_the_law_and_is_taken_exactly_when_it_fits_what_is_left() {
    let mut w = any_work();
    let before = w.clone();
    let step = any_step();
    let n: u64 = kani::any();
    let taken = w.charge_for(step, n);
    assert!(holds(&w));
    assert!((w.budget == before.budget) & (w.walked == before.walked) & (w.spent >= before.spent));
    assert!(taken == (!before.over & (u128::from(before.spent) + u128::from(n) <= u128::from(before.budget))));
    if taken {
        assert!(!w.is_spent() & (u128::from(w.spent()) == u128::from(before.spent) + u128::from(n)));
        assert!(added(&before.charged, &w.charged(), step, n));
        assert!(w.charged().total() == w.spent());
    } else {
        assert!(w.is_spent() & (w.spent() == w.budget) & (w.charged() == before.charged));
    }
    kani::cover!(taken, "a charge taken");
    kani::cover!(!taken & !before.over, "the charge that spends the work");
    kani::cover!(before.over, "a charge after the work was spent");
}

/// Refused once, refused after: once any charge is refused, every later charge of any kind and count (none included) is refused and changes nothing,
/// and nothing is left.
#[kani::proof]
fn once_a_charge_is_refused_every_later_charge_is_refused_and_changes_nothing() {
    let mut w = any_work();
    let refused = !w.charge_for(any_step(), kani::any());
    kani::assume(refused);
    let after = w.clone();
    assert!(w.is_spent() & (w.left() == 0));
    assert!(!w.charge_for(any_step(), kani::any()));
    assert!(same(&w, &after));
    assert!(!w.charge(kani::any()));
    assert!(same(&w, &after));
    kani::cover!(after.charged.visits > 0, "spent after some visits were charged");
}

/// [`Work::charge`] is a charge of visits: from any state that holds the law, the same answer and the same state as `charge_for(Step::Visit, n)`.
#[kani::proof]
fn a_plain_charge_is_a_charge_of_visits() {
    let mut a = any_work();
    let mut b = a.clone();
    let n: u64 = kani::any();
    assert!(a.charge(n) == b.charge_for(Step::Visit, n));
    assert!(same(&a, &b));
}

/// What is left, from any state that holds the law: nothing once the work is spent, and otherwise the budget less what is spent; a charge of exactly
/// that much is taken and leaves nothing, and a charge of one more is refused.
#[kani::proof]
fn what_is_left_is_the_most_a_charge_can_still_take() {
    let w = any_work();
    let left = w.left();
    if w.is_spent() {
        assert!(left == 0);
    } else {
        assert!(u128::from(w.spent()) + u128::from(left) == u128::from(w.budget));
    }
    let step = any_step();
    let mut all = w.clone();
    assert!(all.charge_for(step, left) == !w.is_spent());
    assert!(all.left() == 0);
    if let Some(more) = left.checked_add(1) {
        let mut past = w.clone();
        assert!(!past.charge_for(step, more));
    }
    kani::cover!(!w.is_spent() & (left > 0), "some left");
}

/// [`Work::exhaust`] from any state that holds the law: the law holds, the whole budget is spent, nothing is left, the counts charged are as they were
/// and every later charge is refused.
#[kani::proof]
fn exhausting_spends_the_whole_budget_and_keeps_the_law() {
    let mut w = any_work();
    let before = w.clone();
    w.exhaust();
    assert!(holds(&w));
    assert!(w.is_spent() & (w.spent() == before.budget) & (w.left() == 0) & (w.charged() == before.charged));
    assert!(!w.charge_for(any_step(), kani::any()));
    kani::cover!(!before.over & (before.spent < before.budget), "exhausted with some left");
}

/// [`Work::absorb`] of **any** part (whether or not the part holds the law) into any state whose spending holds the law (the counts charged aside) is the
/// part's four charges in turn, states, pushes, visits and lines, stopping at the first one refused; by the charge's harness above, each of them keeps
/// the law and adds its count to its own kind alone, so absorbing keeps the law. It is taken exactly when the work is not spent and the part's charges,
/// added in that order, fit what is left; refused, the work is spent with the whole budget. The counts walked grow by the part's, saturating, whatever
/// the answer.
#[kani::proof]
fn absorbing_a_part_is_its_four_charges_in_turn_and_adds_what_it_walked() {
    let mut w = any_state();
    kani::assume((w.spent <= w.budget) & (!w.over | (w.spent == w.budget)));
    let before = w.clone();
    let part = any_state();
    let taken = w.absorb(&part);
    let c = &part.charged;
    let mut turns = before.clone();
    let by_turns = turns.charge_for(Step::State, c.states)
        && turns.charge_for(Step::Push, c.pushes)
        && turns.charge_for(Step::Visit, c.visits)
        && turns.charge_for(Step::Line, c.lines);
    assert!(taken == by_turns);
    assert!((w.budget == turns.budget) & (w.spent == turns.spent) & (w.over == turns.over) & (w.charged == turns.charged));
    let fit = u128::from(before.spent) + u128::from(c.states) + u128::from(c.pushes) + u128::from(c.visits) + u128::from(c.lines);
    assert!(taken == (!before.over & (fit <= u128::from(before.budget))));
    if !taken {
        assert!(w.over & (w.spent == w.budget));
    }
    let max = u128::from(u64::MAX);
    let walked = |kind: Step| u128::from(of(&w.walked, kind)) == (u128::from(of(&before.walked, kind)) + u128::from(of(&part.walked, kind))).min(max);
    assert!(walked(Step::State) & walked(Step::Push) & walked(Step::Visit) & walked(Step::Line));
    kani::cover!(taken & (fit > u128::from(before.spent)), "a part taken");
    kani::cover!(!taken & (w.charged.states > before.charged.states), "a part refused after its states were taken");
}
