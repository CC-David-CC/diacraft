//! The work a read pays for its identity lookups, and the credit `indexes` takes back for them.
use super::*;

/// Any two lookups, each an identity insertion or a plain lookup, of keys up to 256 bytes into trees of up to 100,000 entries: both are paid, the work
/// total is one unit for each lookup and one for each comparison, and the identity credit `indexes` subtracts is never more than the lookups paid.
#[kani::proof]
#[kani::unwind(3)]
fn the_identity_credit_is_never_more_than_its_lookups_paid() {
    let limits = Limits::default();
    let mut b = Budget::new(&limits, Form::Scene);
    for _ in 0..2 {
        let key: usize = kani::any_where(|k| *k <= 256);
        let entries: usize = kani::any_where(|n| *n <= 100_000);
        let identity: bool = kani::any();
        let paid = if identity { b.identity(key, entries) } else { b.lookup(key, entries) };
        assert!(paid.is_ok());
    }
    assert!(b.report.work.lookups == 2);
    assert!(b.report.work.total == b.report.work.comparisons + b.report.work.lookups);
    assert!(b.identity_lookups <= b.report.work.lookups);
    assert!(b.identity_comparisons <= b.report.work.comparisons);
    assert!(b.report.work.peak_live_bytes == 0);
    kani::cover!(b.identity_lookups == 1, "one identity insertion and one plain lookup");
}
