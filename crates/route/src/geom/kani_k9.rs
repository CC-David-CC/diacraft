//! Kani proofs of group K9 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The four ways and what the search reads off them, for **every** way, every index and every number: [`Dir::index`] and [`Dir::from_index`] are inverse;
//! [`Dir::opposite`] is the way two quarters round; [`turn_cost`] is 0 straight on, 1 for a quarter turn and never a reversal; a [`DirSet`] of one way is that
//! way alone; and [`sign`], which is all the search's `forced_bends` reads of its two numbers, is odd and three-valued with its dead band.

use super::{DIRS, Dir, DirSet, EPS, sign, turn_cost};

fn any_dir() -> Dir {
    let i: usize = kani::any();
    kani::assume(i < 4);
    DIRS[i]
}

/// Every way is its index and back, and every index is a way by its last two bits.
#[kani::proof]
fn a_ways_index_and_the_way_of_an_index_are_inverse() {
    let d = any_dir();
    assert!(d.index() < 4);
    assert!(Dir::from_index(d.index()) == d);
    assert!(DIRS[d.index()] == d);
    let i: usize = kani::any();
    assert!(Dir::from_index(i).index() == i % 4);
}

/// The opposite way is another way, two quarters round, along the same axis and the other way along it, and the opposite of the opposite is the way.
#[kani::proof]
fn the_opposite_way_is_two_quarters_round_and_its_own_inverse() {
    let d = any_dir();
    let o = d.opposite();
    assert!(o != d);
    assert!(o.opposite() == d);
    assert!(o.index() == (d.index() + 2) % 4);
    assert!(o.is_level() == d.is_level());
    let ((x, y), (ox, oy)) = (d.vector(), o.vector());
    assert!((ox == -x) & (oy == -y));
}

/// A turn from any way to any way: 0 bends straight on, none (refused) back the way it came, and 1 for a quarter turn, which is exactly a change of axis;
/// the same both ways round.
#[kani::proof]
fn a_turn_costs_nothing_straight_on_one_for_a_quarter_and_is_never_a_reversal() {
    let (from, to) = (any_dir(), any_dir());
    let cost = turn_cost(from, to);
    let want = if to == from {
        Some(0)
    } else if to == from.opposite() {
        None
    } else {
        Some(1)
    };
    assert!(cost == want);
    assert!((cost == Some(1)) == (from.is_level() != to.is_level()));
    assert!(turn_cost(to, from) == cost);
}

/// A set of one way holds that way and no other, is not "any" and its single way is that way; the set of every way holds all four and has no single way.
/// Of all 256 bytes a set could hold, exactly the four of one way below bit 4 have a single way, and it is the way the set holds.
#[kani::proof]
fn a_set_of_one_way_is_that_way_alone() {
    let (d, e) = (any_dir(), any_dir());
    let one = DirSet::only(d);
    assert!(one.contains(e) == (e == d));
    assert!(!one.is_any());
    assert!(one.single() == Some(d));
    assert!(DirSet::ANY.contains(e) & DirSet::ANY.is_any() & DirSet::ANY.single().is_none());
    let bits: u8 = kani::any();
    let set = DirSet(bits);
    match set.single() {
        Some(way) => {
            assert!((bits == 1 << way.index()) & set.contains(way));
        }
        None => {
            assert!((bits != 1) & (bits != 2) & (bits != 4) & (bits != 8));
        }
    }
}

/// The sign of any number (NaN, the infinities, the zeros and the subnormals included): -1, 0 or 1; 1 exactly above the dead band, -1 exactly below it, 0
/// for NaN; and the sign of the negated number is the negated sign. So a quarter turn of the plane, `(dx, dy)` to `(-dy, dx)`, turns the signs alike.
#[kani::proof]
fn the_sign_of_a_number_is_odd_and_three_valued_with_its_dead_band() {
    let v: f64 = kani::any();
    let s = sign(v);
    assert!((s == -1) | (s == 0) | (s == 1));
    assert!((s == 1) == (v > EPS));
    assert!((s == -1) == (v < -EPS));
    if v.is_nan() {
        assert!(s == 0);
    }
    assert!(sign(-v) == -s);
    kani::cover!((s == 0) & (v != 0.0) & !v.is_nan(), "a number inside the dead band");
}
