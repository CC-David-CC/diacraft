//! The page's scale as every command reads it: a positive number whatever the two cells hold.

use super::scale_ratio;

/// [`scale_ratio`] of **any** two cell values, NaN and both infinities included: always a finite number above 0, so no division by it fails, and 1 when
/// neither cell is a positive number. The ratio of two good cells and a bad cell beside a good one are the unit test
/// `a_scale_cell_that_is_no_positive_number_counts_as_one_on_its_own`: comparing the answer with a second division of the same cells makes CBMC prove two
/// division circuits equal, which it does not finish in 900 seconds.
#[kani::proof]
fn a_page_scale_is_always_a_positive_number_and_one_when_no_cell_is_a_scale() {
    let (paper, drawing): (f64, f64) = (kani::any(), kani::any());
    let k = scale_ratio(paper, drawing);
    assert!(k.is_finite() & (k > 0.0));
    let good = |n: f64| n.is_finite() & (n > 0.0);
    if !good(paper) & !good(drawing) {
        assert!(k.to_bits() == 1.0_f64.to_bits());
    }
    kani::cover!(paper.is_nan() & good(drawing), "a paper side that is no number");
    kani::cover!(good(paper) & good(drawing) & (k != 1.0), "a page at a scale");
    kani::cover!(good(paper) & good(drawing) & (k == 1.0) & (drawing != paper), "a ratio too large or too small to hold");
}
