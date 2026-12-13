//! The size and the origin a drag of the page's edge or corner gives (`Edges::changed`).

use diacraft_engine::draw::{MAX_PAGE_INCHES, MIN_PAGE_INCHES};

use super::{Edges, Side};

/// The largest page side the window reads, in paper inches (`page_drawing::page_settings` reads a larger one as the default page).
const LARGEST_READ: f64 = 1.0e5;

fn any_side() -> Option<Side> {
    match kani::any::<u8>() % 3 {
        0 => None,
        1 => Some(Side::Near),
        _ => Some(Side::Far),
    }
}

/// One axis of [`Edges::changed`], from **any** page side the window reads (above 0, below [`LARGEST_READ`]) dragged by **any** finite distance: the side is
/// held to [`MIN_PAGE_INCHES`] and [`MAX_PAGE_INCHES`]; the far edge moves alone and the origin stays; the near edge moves and the far edge stays where it was
/// on paper; an axis not dragged keeps its side and its origin.
#[kani::proof]
fn a_dragged_edge_gives_a_size_within_the_limits_and_leaves_the_opposite_edge_in_place() {
    let before: f64 = kani::any();
    let delta: f64 = kani::any();
    kani::assume((before > 0.0) & (before < LARGEST_READ) & delta.is_finite());
    let side = any_side();
    let draft = Edges { x: side, y: None }.changed((before, 1.0), (delta, 0.0));
    let (origin, size) = (draft.origin.0, draft.size.0);
    assert!(origin.is_finite() & size.is_finite());
    match side {
        None => {
            assert!((origin == 0.0) & (size.to_bits() == before.to_bits()));
        }
        Some(Side::Far) => {
            assert!((MIN_PAGE_INCHES..=MAX_PAGE_INCHES).contains(&size));
            assert!(origin == 0.0);
        }
        Some(Side::Near) => {
            assert!((MIN_PAGE_INCHES..=MAX_PAGE_INCHES).contains(&size));
            assert!((origin + size - before).abs() <= 1.0e-9);
        }
    }
    // The axis that was not dragged keeps its side and its origin.
    assert!((draft.origin.1 == 0.0) & (draft.size.1 == 1.0));
    kani::cover!((side == Some(Side::Near)) & (size == MIN_PAGE_INCHES), "the near edge dragged past the far one");
    kani::cover!((side == Some(Side::Far)) & (size == MAX_PAGE_INCHES), "the far edge dragged past the largest page");
    kani::cover!((side == Some(Side::Near)) & (origin < 0.0), "the near edge dragged outwards");
}
