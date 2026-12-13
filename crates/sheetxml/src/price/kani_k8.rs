//! Kani proofs of group K8 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! What they prove (rank 23 of the survey: what the native and `.vsdx` readers charge each cell), for **every** `u64` or `usize` they are given but
//! the count of cells of a map (below):
//!
//! * **The margin** ([`with_margin`]): a charge is its price and an eighth of it rounded up, exactly while that is a number, and the largest number past
//!   it; never under the price, and a larger price is never charged less.
//! * **The price made for a count** ([`priced_for`]): eight ninths of the count rounded up, exactly; never above the count, monotone, and **charged with
//!   its margin at least the count**, for every count (the price was eight times the count over nine, and that product saturated past
//!   `u64::MAX / 8`, so the law failed from 2^61 + 2).
//! * **A cell's floor** ([`cell_floor`]): charged with its margin, at least the figure of a cell's element and its characters wherever that figure is a
//!   `u64`; never above that figure, and monotone in the characters.
//! * **The map of cells** ([`cells_map_bytes`], [`cell_node_bytes`]), for every place of fewer than 6 480 cells: one more cell never lowers the price
//!   of its place, so the price of one more cell is never clamped at nothing, it is exactly the difference of the two maps, and a map of no cell is
//!   nothing: by induction on the count, **the charges of a place, cell by cell, add up to the price of its map**. The law for every count is past
//!   Kani's reach: two walks of the 24 levels of the largest map, or of the 12 of a map of 2^32 cells, run past 600 s.
//!
//! `block`, `heap` and `arc_str` are proved for every size in `crate::kani_proofs` and not again here. No harness reaches a `Hold`, a
//! hash map or a text: the functions are integer only, and the map's walk of its levels is the one loop (four levels in the band, hence the bound of
//! 6).

use super::{cell_floor, cell_node_bytes, cells_map_bytes, priced_for, with_margin};
use crate::model::cost::element_bytes;
use crate::model::vocab::el;

/// [`with_margin`] for **every** price, and a second beside it: the price and an eighth of it rounded up (`e = got - n`, `8 e >= n` and
/// `8 e < n + 8`, stated by products) while that is a number (`9 n <= 8 MAX`), and the largest number past it; never under the price, and monotone.
#[kani::proof]
fn a_charge_is_its_price_and_an_eighth_rounded_up_and_the_largest_number_past_it() {
    let (n, m): (u64, u64) = (kani::any(), kani::any());
    let got = u128::from(with_margin(n));
    let wide = u128::from(n);
    let most = u128::from(u64::MAX);
    if 9 * wide <= 8 * most {
        assert!(got >= wide);
        let eighth = got - wide;
        assert!(8 * eighth >= wide && 8 * eighth < wide + 8);
    } else {
        assert!(got == most);
    }
    assert!(got >= wide);
    if n <= m {
        assert!(with_margin(n) <= with_margin(m));
    }
    kani::cover!((got == most) & (9 * wide > 8 * most), "a price whose eighth passes the largest number");
}

/// [`priced_for`] for **every** count, and a second beside it: eight ninths of the count rounded up (`9 p >= 8 c` and `9 p < 8 c + 9`); never above
/// the count; monotone; and charged with its margin ([`with_margin`]) at least the count.
#[kani::proof]
fn a_count_is_priced_at_eight_ninths_rounded_up_and_its_charge_covers_it() {
    let (count, more): (u64, u64) = (kani::any(), kani::any());
    let price = priced_for(count);
    let (wide, got) = (u128::from(count), u128::from(price));
    assert!(9 * got >= 8 * wide && 9 * got < 8 * wide + 9);
    assert!(got <= wide);
    assert!(with_margin(price) >= count);
    if count <= more {
        assert!(priced_for(count) <= priced_for(more));
    }
    kani::cover!((count == 1_344) & (price == 1_195), "the price of a leaf of the map of cells");
    kani::cover!(
        (8 * wide > u128::from(u64::MAX)) & (u128::from(with_margin(price)) == wide),
        "a count past an eighth of the largest number charged exactly it"
    );
}

/// [`cell_floor`] for **every** number of characters, and a second beside it: charged with its margin, at least the figure the engine's count gives a
/// cell (its element, `element_bytes(el::CELL)`, and its characters) wherever that figure is a `u64`; never above that figure; and monotone in the
/// characters.
#[kani::proof]
#[kani::unwind(8)] // `element_bytes` is a match of words: `Cell` is compared, four bytes, with each name of its length
fn a_cell_of_the_first_leaf_is_charged_at_least_its_element_and_its_characters() {
    let (chars, more): (usize, usize) = (kani::any(), kani::any());
    let figure = u128::from(element_bytes(el::CELL)) + chars as u128;
    let floor = cell_floor(chars);
    if figure <= u128::from(u64::MAX) {
        assert!(u128::from(with_margin(floor)) >= figure);
    }
    assert!(u128::from(floor) <= figure);
    if chars <= more {
        assert!(cell_floor(chars) <= cell_floor(more));
    }
    kani::cover!((chars == 1) & (floor == 72), "a cell of one character");
}

/// [`cell_node_bytes`] for every place of **fewer than 6 480 cells** (maps of at most four levels above the leaves, with the one more cell), and
/// [`cells_map_bytes`] beside it: one more cell never lowers the price of its place, so the price of one more cell is never clamped at nothing, it is
/// **exactly** what that cell adds to the price of the map, and a map of no cell is nothing; so, by induction on the count, the charges of such a
/// place's cells, one at a time from none, add up to [`cells_map_bytes`] of their count. Four walks of the map's levels. The count is a `u16` made a
/// `usize`, so that the walks' divisions know their high bits are nothing.
#[kani::proof]
#[kani::unwind(6)] // four levels above the leaves at the most: 1 296 leaves under 216, 36, 6 and 1 nodes
fn the_price_of_one_more_cell_is_what_it_adds_to_the_map_so_the_charges_of_a_place_of_fewer_than_6480_cells_add_up_to_its_map() {
    let have = usize::from(kani::any::<u16>());
    kani::assume(have < 6_480);
    let now = cells_map_bytes(have);
    let next = cells_map_bytes(have + 1);
    assert!(now <= next);
    assert!(cell_node_bytes(have) == next - now);
    assert!(cells_map_bytes(0) == 0);
    kani::cover!((have == 11) & (next - now > 2 * super::CELLS_LEAF_PRICE), "the twelfth cell: two leaves more and the node over them");
    kani::cover!((have == 6_479) & (now == next), "the last count of the band: a leaf with room");
}

/// [`priced_for`]'s law, "the price whose charge, with the margin, is at least `count`", for **every** count.
#[kani::proof]
fn a_price_charged_with_its_margin_is_at_least_the_count_for_every_count() {
    let count: u64 = kani::any();
    assert!(with_margin(priced_for(count)) >= count);
}
