//! Kani proofs of group K3 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The budget a picture spends, `Budget`, proved by induction. The base: a new budget starts at every cap with no cap reached. The step:
//! from **any** state in which no counter is above its cap and **any** reached cap (or none), one call of any of its methods with **any**
//! count keeps every counter at or below its cap, never makes one grow, and keeps a cap already reached as the first one. So no sequence
//! of calls, however long, grants more than a cap. Beside the induction, the exact law of each call: a take grants exactly when what is
//! asked is left and then spends exactly that; a refused take empties that counter alone and notes its cap unless one was noted before;
//! `has_points` and `points_left` spend nothing; `alive` is false exactly when records, items or work ran out, and names the first of
//! them. All integers: each harness takes seconds.

use super::{Budget, MAX_ITEMS, MAX_POINTS, MAX_RECORDS, MAX_TOTAL_PIXELS, MAX_WORK};

/// The caps, in the order of [`left`].
const CAPS: [u64; 5] = [MAX_RECORDS, MAX_ITEMS, MAX_POINTS, MAX_TOTAL_PIXELS, MAX_WORK];

/// The name each counter's cap is reported by, in the same order.
const NAMES: [&str; 5] = ["records", "painted items", "path points", "bitmap pixels", "work"];

/// Names a cap may already have been noted by: the counters' and two that `note_cap` gives.
const NOTED: [&str; 7] = ["records", "painted items", "path points", "bitmap pixels", "work", "nested metafiles", "items"];

/// What is left of each counter.
fn left(b: &Budget) -> [u64; 5] {
    [b.records, b.items, b.points, b.pixels, b.work]
}

/// Whether no counter is above its cap: the invariant.
fn within(l: [u64; 5]) -> bool {
    l[0] <= CAPS[0] && l[1] <= CAPS[1] && l[2] <= CAPS[2] && l[3] <= CAPS[3] && l[4] <= CAPS[4]
}

/// Whether two lists of counters are equal, counter by counter (an array `==` of integers is a byte comparison, a loop to the solver).
fn same(a: [u64; 5], b: [u64; 5]) -> bool {
    a[0] == b[0] && a[1] == b[1] && a[2] == b[2] && a[3] == b[3] && a[4] == b[4]
}

/// A reached cap as the address and length of its name: the very name kept, compared with no loop over its letters.
fn id(r: Option<&'static str>) -> Option<(*const u8, usize)> {
    r.map(|s| (s.as_ptr(), s.len()))
}

/// No cap reached, or any of the names.
fn any_reached() -> Option<&'static str> {
    if kani::any() { None } else { Some(NOTED[kani::any_where(|i: &usize| *i < NOTED.len())]) }
}

/// Any budget in which no counter is above its cap, with any cap reached or none.
fn any_budget() -> Budget {
    let b = Budget { records: kani::any(), items: kani::any(), points: kani::any(), pixels: kani::any(), work: kani::any(), reached: any_reached() };
    kani::assume(within(left(&b)));
    b
}

/// The base of the induction: a new budget has all of every cap left and no cap reached.
#[kani::proof]
fn a_new_budget_starts_at_every_cap_with_no_cap_reached() {
    let b = Budget::new();
    assert!(same(left(&b), CAPS));
    assert!(b.reached.is_none());
}

/// The step of the induction: one call of any method that changes a budget (each take, `has_points`, `alive`, `note_cap`) with any count,
/// from any state within the caps, keeps every counter within its cap, never makes one grow, and keeps a cap already reached.
#[kani::proof]
fn any_step_keeps_every_counter_within_its_cap_and_a_reached_cap_the_first() {
    let mut b = any_budget();
    let (before, first) = (left(&b), b.reached);
    let n: u64 = kani::any();
    match kani::any_where(|op: &u8| *op < 8) {
        0 => {
            b.record();
        }
        1 => {
            b.item();
        }
        2 => {
            b.points(n);
        }
        3 => {
            b.pixels(n);
        }
        4 => {
            b.work(n);
        }
        5 => {
            b.has_points(n);
        }
        6 => {
            b.alive();
        }
        _ => b.note_cap(NOTED[kani::any_where(|i: &usize| *i < NOTED.len())]),
    }
    let after = left(&b);
    assert!(within(after));
    assert!(after[0] <= before[0] && after[1] <= before[1] && after[2] <= before[2] && after[3] <= before[3] && after[4] <= before[4]);
    if first.is_some() {
        assert!(id(b.reached) == id(first));
    }
}

/// `take` for **any** counter and count, within the caps or not: it grants exactly when what is asked is left, and then spends exactly
/// that and notes nothing; a refusal leaves the counter at 0 and notes its name only when no cap was noted before. Nothing overflows.
#[kani::proof]
fn take_grants_exactly_what_is_left_and_a_refusal_empties_the_counter_and_keeps_the_first_cap() {
    let (left0, n): (u64, u64) = (kani::any(), kani::any());
    let first = any_reached();
    let what = NOTED[kani::any_where(|i: &usize| *i < NOTED.len())];
    let (mut l, mut reached) = (left0, first);
    let granted = Budget::take(&mut l, n, &mut reached, what);
    assert!(granted == (n <= left0));
    if granted {
        assert!(l == left0 - n);
        assert!(id(reached) == id(first));
    } else {
        assert!(l == 0);
        assert!(id(reached) == id(first.or(Some(what))));
    }
    kani::cover!(granted & (l == 0), "the last of a counter spent");
    kani::cover!(!granted & first.is_none(), "the first cap reached");
}

/// `record`, `item`, `points`, `pixels` and `work`, from any state within the caps: each spends from its own counter alone (one for a
/// record and an item, the count for the others), under its own name.
#[kani::proof]
#[kani::unwind(15)]
fn each_take_spends_from_its_own_counter_alone_under_its_own_name() {
    let mut b = any_budget();
    let (before, first) = (left(&b), b.reached);
    let n: u64 = kani::any();
    let slot = kani::any_where(|s: &usize| *s < 5);
    let (asked, granted) = match slot {
        0 => (1, b.record()),
        1 => (1, b.item()),
        2 => (n, b.points(n)),
        3 => (n, b.pixels(n)),
        _ => (n, b.work(n)),
    };
    let after = left(&b);
    assert!(granted == (asked <= before[slot]));
    assert!(after[slot] == if granted { before[slot] - asked } else { 0 });
    for other in 0..5 {
        if other != slot {
            assert!(after[other] == before[other]);
        }
    }
    if first.is_some() || granted {
        assert!(id(b.reached) == id(first));
    } else {
        assert!(b.reached == Some(NAMES[slot]));
    }
}

/// `has_points` asks without spending: it says whether the count is left, changes no counter, and a refusal notes "path points" unless a
/// cap was noted before; `points_left` is what is left of the points.
#[kani::proof]
#[kani::unwind(15)]
fn has_points_and_points_left_spend_nothing() {
    let mut b = any_budget();
    let (before, first) = (left(&b), b.reached);
    assert!(b.points_left() == before[2]);
    let n: u64 = kani::any();
    let yes = b.has_points(n);
    assert!(yes == (n <= before[2]));
    assert!(same(left(&b), before));
    if first.is_some() || yes {
        assert!(id(b.reached) == id(first));
    } else {
        assert!(b.reached == Some("path points"));
    }
}

/// `alive` is true exactly when records, items and work are all left (points and pixels have their own refusals), changes no counter, and
/// when false notes the first that ran out, in the order records, items, work, unless a cap was noted before.
#[kani::proof]
#[kani::unwind(15)]
fn alive_is_false_exactly_when_records_items_or_work_ran_out_and_names_the_first() {
    let mut b = any_budget();
    let (before, first) = (left(&b), b.reached);
    let yes = b.alive();
    assert!(yes == (before[0] > 0 && before[1] > 0 && before[4] > 0));
    assert!(same(left(&b), before));
    if first.is_some() || yes {
        assert!(id(b.reached) == id(first));
    } else {
        let name = if before[0] == 0 {
            "records"
        } else if before[1] == 0 {
            "painted items"
        } else {
            "work"
        };
        assert!(b.reached == Some(name));
    }
    kani::cover!(!yes & (before[0] > 0) & (before[1] == 0), "items ran out first");
}
