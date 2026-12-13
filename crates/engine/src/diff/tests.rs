//! The helpers of the walk that need no drawing; the comparison itself is tested through `drawing.compare` (`tests/it/compare_drawings.rs`).

use super::walk::longest_increasing;

#[test]
fn the_run_that_keeps_its_order_is_the_longest_and_the_rest_are_the_ones_put_elsewhere() {
    // Nothing moved: every place is in the run.
    assert_eq!(longest_increasing(&[0, 1, 2, 3]), vec![true; 4]);
    // The last shape was brought to the front: it alone is out of the run.
    assert_eq!(longest_increasing(&[3, 0, 1, 2]), vec![false, true, true, true]);
    // The first was sent to the back.
    assert_eq!(longest_increasing(&[1, 2, 3, 0]), vec![true, true, true, false]);
    // Reversed: one stays.
    assert_eq!(longest_increasing(&[2, 1, 0]).iter().filter(|kept| **kept).count(), 1);
    assert_eq!(longest_increasing(&[]), Vec::<bool>::new());
}

#[test]
fn a_long_list_is_walked_once() {
    let seq: Vec<usize> = (0..100_000).collect();
    assert!(longest_increasing(&seq).iter().all(|kept| *kept));
}

/// A drawing of `n` rectangles in a row, each one inch wide, on the test page.
fn row(n: u32, shift: f64) -> crate::Session {
    use serde_json::json;
    let mut s = crate::Session::with_test_document(crate::snap::blank_drawing()).unwrap_or_else(|e| panic!("{e}"));
    for i in 0..n {
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 1.0 + f64::from(i % 8) + shift, "y": 1.0 + f64::from(i / 8)}))
            .unwrap_or_else(|e| panic!("{e}"));
    }
    s
}

#[test]
fn a_walk_that_runs_out_of_steps_stops_and_says_so() {
    let (older, newer) = (row(20, 0.0), row(20, 0.25));
    let (this, other) = (newer.document().unwrap(), older.document().unwrap());
    let request = super::Request::default();
    let whole = super::compare(this, other, ("this", "other"), &request);
    assert!(!whole.cut && whole.total >= 20, "every rectangle was moved: {}", whole.total);
    let cut = super::compare_within(this, other, ("this", "other"), &request, 30);
    assert!(cut.cut, "30 steps are not enough for twenty shapes");
    assert!(!cut.same, "a comparison that stopped has not found the drawings the same");
    assert!(cut.notes.iter().any(|n| n.contains("too large")), "{:?}", cut.notes);
}

#[test]
fn the_same_drawing_is_the_same_and_the_list_is_cut_at_the_limit() {
    let (older, newer) = (row(30, 0.0), row(30, 0.25));
    let (this, other) = (newer.document().unwrap(), older.document().unwrap());
    let same = super::compare(this, this, ("a", "b"), &super::Request::default());
    assert!(same.same && same.total == 0 && same.items.is_empty() && !same.cut);
    let request = super::Request { limit: 5, ..Default::default() };
    let few = super::compare(this, other, ("this", "other"), &request);
    assert_eq!(few.items.len(), 5);
    assert!(few.cut && few.total >= 30, "counts hold every change that was found: {}", few.total);
    let counted: usize = few.counts.iter().map(|(_, n)| *n).sum();
    assert_eq!(counted, few.total);
}
