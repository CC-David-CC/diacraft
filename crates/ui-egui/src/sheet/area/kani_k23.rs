//! Kani proofs of group K23 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The sizes the sheet area takes in the middle band (`below_sizes`, `beside_sizes`), for a band of **every** width or height an `f32` holds, NaN and both infinities
//! included: each `clamp` in them has its least under its most and no bound that is no number, so neither function panics; the sheet is never under its least nor over its
//! most; and the drawing keeps its room (its least and its rulers and tabs) beside the sheet at its most. One macro makes the three harnesses of each function.

use super::{DRAWING_FRAME, DRAWING_MIN, SHARE, SHEET_MIN, below_sizes, beside_sizes};

/// The widest band these harnesses take the sizes of exactly: 2^24 points, where a band less the room the drawing keeps is still a whole `f32`. A screen is some thousands.
const EXACT_BAND: f32 = 16_777_216.0;

macro_rules! sizes {
    ($sizes:ident, $least:expr, $kept:expr, $bounds:ident, $short:ident, $keeps:ident) => {
        /// For a band of any `f32`: a first size and a most that are finite numbers, the first from the least to the most.
        #[kani::proof]
        fn $bounds() {
            let band: f32 = kani::any();
            let (first, most) = $sizes(band);
            assert!(first.is_finite() & most.is_finite());
            assert!($least <= first && first <= most);
            kani::cover!(band.is_nan(), "a band that is no number");
            kani::cover!((first > $least) & (first < most), "a first size between the least and the most");
        }

        /// A band that is no number, infinite, not positive, or too narrow to give the sheet its least and the drawing its room, gives the sheet its least, first and most.
        #[kani::proof]
        fn $short() {
            let band: f32 = kani::any();
            kani::assume(!band.is_finite() || band <= $least + $kept);
            assert!($sizes(band) == ($least, $least));
            kani::cover!(band == $least + $kept, "the narrowest band that leaves the drawing its room");
            kani::cover!(band < 0.0, "a band under nothing");
        }

        /// In a band that has room for both, up to [`EXACT_BAND`]: at its most the sheet leaves the drawing exactly its room, and it opens at 45% of the band, held to its
        /// least and its most.
        #[kani::proof]
        fn $keeps() {
            let band: f32 = kani::any();
            kani::assume(($least + $kept <= band) & (band <= EXACT_BAND));
            let (first, most) = $sizes(band);
            assert!(most + $kept == band);
            let share = band * SHARE;
            let held = if share < $least {
                $least
            } else if share > most {
                most
            } else {
                share
            };
            assert!(first == held);
            assert!(first + $kept <= band);
            kani::cover!(first == share, "the first size is 45% of the band");
            kani::cover!(first == $least, "the first size is the least");
            kani::cover!(band == EXACT_BAND, "the widest band taken exactly");
        }
    };
}

sizes!(
    below_sizes,
    SHEET_MIN,
    DRAWING_MIN + DRAWING_FRAME,
    the_sheet_below_is_finite_never_under_its_least_and_never_over_its_most,
    a_band_with_no_room_gives_the_sheet_below_its_least,
    the_sheet_below_at_its_most_leaves_the_drawing_its_room_and_opens_at_45_percent
);

sizes!(
    beside_sizes,
    320.0,
    240.0,
    the_sheet_beside_is_finite_never_under_its_least_and_never_over_its_most,
    a_band_with_no_room_gives_the_sheet_beside_its_least,
    the_sheet_beside_at_its_most_leaves_the_drawing_its_room_and_opens_at_45_percent
);
