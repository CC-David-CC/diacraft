//! Checked bitmap allocation arithmetic, without constructing an image.
//!
//! Harnesses of private functions sit beside them, each in a `kani_proofs` module of the function's own file:
//! - `model::images`: `b64`, the length of a decoded base64 text of 4 or 8 bytes and the refusal of other lengths;
//! - `paint`: `radius_on`, the corner radius between 0 and a quarter of the side.
//!
//! Harnesses in a `kani_proofs.rs` file of their module's own folder:
//! - `scene`: `turned` (a negative size turned positive, the box kept in place), `held_on_path` (a label position held from 0 to 1) and
//!   `points_box` (the box of up to three points);
//! - `work`: the identity credit `indexes` takes back, never more than the lookups paid;
//! - `geom`: the page a square of bounds is fitted to, and where its corners land;
//! - `model::text`: `kept`, the character `sanitize` keeps in place of each one, for every character.
#[kani::proof]
fn base64_allocation_bound_never_wraps() {
    let n: usize = kani::any();
    let bound = crate::model::images::base64_bound(n);
    assert_eq!(bound, Some((n / 4) * 3));
    assert!(bound.is_some_and(|v| v <= n));
}

#[kani::proof]
fn charged_counters_never_overflow_or_overspend() {
    let used: u64 = kani::any();
    let amount: u64 = kani::any();
    let limit: u64 = kani::any();
    if let Some(total) = crate::work::grant(used, amount, limit) {
        assert!(total >= used && total <= limit);
        assert_eq!(total - used, amount);
    } else if let Some(total) = used.checked_add(amount) {
        assert!(total > limit);
    }
}
#[kani::proof]
fn bounded_source_displacement_maps_to_finite_paper() {
    let delta: f64 = kani::any();
    kani::assume(delta.is_finite() && delta.abs() <= 2_000_000.);
    let p = crate::geom::page_axis(delta);
    assert!(p.is_finite());
    assert!(p.abs() < 21000.);
}

#[kani::proof]
fn bounded_file_probes_pay_their_comparison_and_lookup_work() {
    let key: usize = kani::any();
    let entries: usize = kani::any();
    kani::assume(key <= 1538 && entries <= 100_000);
    let limits = crate::Limits::default();
    let mut b = crate::work::Budget::new(&limits, crate::Form::Scene);
    assert!(b.lookup(key, entries).is_ok());
    let levels = u64::from(usize::BITS - entries.leading_zeros());
    assert_eq!(b.report.work.lookups, 1);
    assert_eq!(b.report.work.comparisons, key as u64 * levels * 4);
    assert_eq!(b.report.work.total, b.report.work.comparisons + 1);
    assert_eq!(b.report.work.peak_live_bytes, 0);
}

// Full two-dimensional nonlinear bounds are expensive for the bit-vector solver.
// Prove both thin orientations, where visible-pixel pricing previously undercounted padding.
#[kani::proof]
fn thin_jpeg_grants_cover_padded_coefficients_and_repeated_scans() {
    let side: u16 = kani::any();
    kani::assume(side > 0 && side <= 16384);
    let n = u64::from(side);
    let wide = crate::model::images::jpeg_decode_budget(u32::from(side), 1, 16 << 20, 101);
    let tall = crate::model::images::jpeg_decode_budget(1, u32::from(side), 16 << 20, 101);
    assert!(wide.is_some() && tall.is_some());
    if let (Some((wide_work, wide_bytes)), Some((tall_work, tall_bytes))) = (wide, tall) {
        // Three 4:4:4 i16 coefficient planes need at least 48 bytes per visible pixel
        // at a one-pixel edge, plus RGBA output, metadata copies and fixed scratch.
        let floor = n * 52 + 5 * (16 << 20) + (256 << 10);
        assert!(wide_bytes >= floor && tall_bytes >= floor);
        assert!(wide_work >= n * (16 + 4 * 101));
        assert!(tall_work >= n * (16 + 4 * 101));
    }
}
