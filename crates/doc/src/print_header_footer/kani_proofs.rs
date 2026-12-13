//! The size a print header's font height says (`points_of_height`).

use super::{MAX_FONT_POINTS, points_of_height};

/// Any height a file holds gives no size or a size the model takes (1 to 144 points), and a size the window writes (its negative) reads back as itself.
#[kani::proof]
fn a_font_height_reads_as_a_size_the_model_takes() {
    let height: i32 = kani::any();
    if let Some(points) = points_of_height(height) {
        assert!((1..=MAX_FONT_POINTS).contains(&points));
        assert_eq!(i64::from(points), i64::from(height).abs());
    }
    let points: u32 = kani::any();
    kani::assume((1..=MAX_FONT_POINTS).contains(&points));
    let written = -i32::try_from(points).unwrap_or(i32::MAX);
    assert_eq!(points_of_height(written), Some(points));
    kani::cover!(points_of_height(i32::MIN).is_none(), "the least height is no size");
    kani::cover!(points_of_height(height) == Some(MAX_FONT_POINTS), "the largest size");
}
