//! The strip a printed header or footer takes from the paper (`reserved`) and the cap of a position's text once its fields are filled (`fill_within`,
//! which `expand_within` collects into a string).

use super::{Labels, PrintFields, fill_within, reserved};
use diacraft_doc::print_header_footer::{MAX_FONT_POINTS, MAX_MARGIN, PrintHeaderFooter};

/// For every margin the model accepts (0 to 10 inches) and every size (1 to 144 points), the strip is a finite number of inches at least the margin
/// and at most the margin and three inches: the planner never takes a NaN or an infinity from it.
#[kani::proof]
fn the_strip_a_header_takes_is_finite_and_bounded() {
    let margin: f64 = kani::any();
    let points: u32 = kani::any();
    kani::assume((0.0..=MAX_MARGIN).contains(&margin));
    kani::assume((1..=MAX_FONT_POINTS).contains(&points));
    let strip = reserved(margin, points);
    assert!(strip.is_finite());
    assert!(strip >= margin && strip <= margin + 3.0);
    kani::cover!(strip > MAX_MARGIN + 2.9, "the largest strip");
}

/// Field values of a fixed length, one of them of two bytes a character.
fn labels() -> Labels {
    Labels {
        settings: PrintHeaderFooter::default(),
        sheets: "12".to_owned(),
        fields: PrintFields {
            file_stem: "ab".to_owned(),
            file_extension: ".x".to_owned(),
            short_date: "d".to_owned(),
            long_date: "éé".to_owned(),
            time: "t".to_owned(),
            short_time: "s".to_owned(),
        },
    }
}

/// The number of characters `raw` fills to under any cap from 1 to `most`, which is `cap` or the whole `filled` length, whichever is less: never past the
/// cap, and nothing panics on the way. Each harness gives one constant text, so the verifier follows its one path through the fields and only the cap
/// is free (a text chosen among several is one text of unknown bytes to it, which it cannot finish). The characters are counted as they come: a
/// string of unknown length, grown and then counted, is more than the verifier finishes.
fn filled_count(raw: &str, filled: usize, most: usize) -> (usize, usize) {
    let cap: usize = kani::any_where(|cap: &usize| (1..=most).contains(cap));
    let mut count = 0usize;
    fill_within(raw, "7", "pg", &labels(), cap, |_| count += 1);
    assert!(count <= cap);
    assert_eq!(count, cap.min(filled));
    (count, cap)
}

/// A field of two-byte letters, an unknown code and an ampersand at the end (which print nothing), a doubled ampersand and a two-byte literal fill
/// `éé&é`, and no further than any cap from 1 to 5.
#[kani::proof]
#[kani::unwind(10)]
fn a_filled_position_never_passes_its_cap() {
    let (count, cap) = filled_count("&D&x&&\u{e9}&", 4, 5);
    kani::cover!(count == cap, "the cap is reached");
    kani::cover!(count < cap, "the text ends before the cap");
}

/// Every other field (`&p`, `&P`, `&n`, `&f`, `&e`, `&d`, `&t`, `&T`), one after another, stops at any cap from 1 to 13.
#[kani::proof]
#[kani::unwind(14)]
fn every_field_stops_at_the_cap() {
    let (count, cap) = filled_count("&p&P&n&f&e&d&t&T", 12, 13);
    kani::cover!(count == cap, "the cap is reached");
    kani::cover!(count < cap, "the text ends before the cap");
}
