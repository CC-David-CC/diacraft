//! Kani proofs of group K9 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The numbers of the search's states and the bends two ways force.
//! - [`state_index`] for **every** line, way and count of lines: `None` exactly off the lines and the ways and when the number passes `u32`, and otherwise
//!   the number worked out in wider integers; within the grid's limits every state's number is below the goals' numbers.
//! - Two different states never share a number, and [`unpack_id`] (what `Search::unpack` reads) is the inverse of [`state_index`] both ways round: unpacking
//!   a state's number gives the state, and every number is the number of the state it unpacks to. These are stated for six fixed counts of y lines, 1, 3,
//!   one below the grid's limit, the limit, 65,536 and `u32::MAX`, with every line, way and number (that no two states share a number, for five of them).
//! - [`forced_bends`] reads one cell of its table, and which cell depends on the two ways and the signs of the two numbers alone, for every number
//!   (NaN and the infinities included); with the sign's oddness (the geometry's harness) and the unit test that checks every cell of the table turned a
//!   quarter, that is the law that turning the plane a quarter changes nothing, for every number.
//!
//! **Not proved here:** the laws of the numbers for any count of y lines at once (each ran past the time a harness is given), that no two states share
//! a number with 8,191 lines (233 s, too near that time), and the quarter turn's law with the real table built (the table's construction runs out of
//! memory).

use super::{MAX_GRID_LINES, forced_bends, goal_id, state_index, unpack_id};
use crate::geom::{DIRS, Dir, EPS};

fn any_dir() -> Dir {
    let i: usize = kani::any();
    kani::assume(i < 4);
    DIRS[i]
}

/// The way a quarter turn of the plane makes of `d`.
fn turned(d: Dir) -> Dir {
    Dir::from_index(d.index() + 1)
}

/// The number the state should have, worked out in wider integers: `None` off the lines and the ways, and when it passes `u32`.
fn number_of(x: u32, y: u32, way: u8, lines: u32) -> Option<u32> {
    if (y >= lines) | (way >= 4) {
        return None;
    }
    let product = u64::from(x) * u64::from(lines);
    let n = (u128::from(product) + u128::from(y)) * 4 + u128::from(way);
    u32::try_from(n).ok()
}

/// Any line, way and count of lines: [`state_index`] is the number worked out in wider integers, `None` exactly off the lines and the ways and when it
/// passes `u32`.
#[kani::proof]
fn a_state_number_is_some_exactly_on_a_line_and_a_way_when_it_fits_and_is_then_its_number() {
    let (x, y, way, lines): (u32, u32, u8, u32) = (kani::any(), kani::any(), kani::any(), kani::any());
    let got = state_index(x, y, way, lines);
    assert!(got == number_of(x, y, way, lines));
    kani::cover!(got.is_some() & (x > 0) & (y > 0) & (way == 3), "a number");
    kani::cover!(got.is_none() & (y < lines) & (way < 4), "a number past u32");
}

/// Within the grid's limits (fewer x lines than the limit, at most the limit of y lines), every state has a number, and it is below the numbers of the
/// goals, so that no state is taken for a goal.
#[kani::proof]
fn within_the_grids_limits_every_state_has_a_number_below_the_goals_numbers() {
    let cap = MAX_GRID_LINES as u32;
    let (x, y, way, lines): (u32, u32, u8, u32) = (kani::any(), kani::any(), kani::any(), kani::any());
    kani::assume((x < cap) & (lines <= cap) & (y < lines) & (way < 4));
    assert!(state_index(x, y, way, lines).is_some_and(|n| n < goal_id(3)));
}

/// Two states (line, line, way) that differ never have the same number, with `lines` y lines.
fn two_states_never_share_a_number(lines: u32) {
    let (x1, y1, w1): (u32, u32, u8) = (kani::any(), kani::any(), kani::any());
    let (x2, y2, w2): (u32, u32, u8) = (kani::any(), kani::any(), kani::any());
    kani::assume((x1 != x2) | (y1 != y2) | (w1 != w2));
    if let (Some(a), Some(b)) = (state_index(x1, y1, w1, lines), state_index(x2, y2, w2, lines)) {
        assert!(a != b);
        kani::cover!(a / 4 != b / 4, "two numbered states in other cells");
    }
}

/// The number of any state, with `lines` y lines, unpacks to that state.
fn unpacking_a_number_gives_its_state_back(lines: u32) {
    let (x, y, way): (u32, u32, u8) = (kani::any(), kani::any(), kani::any());
    if let Some(n) = state_index(x, y, way, lines) {
        let (ux, uy, d) = unpack_id(n, lines as usize);
        assert!((ux == x as usize) & (uy == y as usize) & (d.index() == usize::from(way)));
        kani::cover!(n >= 4, "a state off the first cell");
    }
}

/// Any number at all, with `lines` y lines (at least one), is the number of the state it unpacks to.
fn every_number_is_the_number_of_the_state_it_unpacks_to(lines: u32) {
    kani::assume(lines >= 1);
    let id: u32 = kani::any();
    let (x, y, d) = unpack_id(id, lines as usize);
    let back = match (u32::try_from(x), u32::try_from(y)) {
        (Ok(x), Ok(y)) => state_index(x, y, d.index() as u8, lines),
        _ => None,
    };
    assert!(back == Some(id));
}

/// The three laws of the numbers for a fixed count of y lines.
macro_rules! with_lines {
    ($lines:expr, $never_shared:ident, $unpacked:ident, $every_number:ident) => {
        #[kani::proof]
        fn $never_shared() {
            two_states_never_share_a_number($lines);
        }

        #[kani::proof]
        fn $unpacked() {
            unpacking_a_number_gives_its_state_back($lines);
        }

        #[kani::proof]
        fn $every_number() {
            every_number_is_the_number_of_the_state_it_unpacks_to($lines);
        }
    };
}

with_lines!(
    1,
    two_different_states_never_share_a_number_with_1_line,
    unpacking_a_state_number_gives_the_state_back_with_1_line,
    every_number_is_the_number_of_the_state_it_unpacks_to_with_1_line
);
with_lines!(
    3,
    two_different_states_never_share_a_number_with_3_lines,
    unpacking_a_state_number_gives_the_state_back_with_3_lines,
    every_number_is_the_number_of_the_state_it_unpacks_to_with_3_lines
);

// One below the grid's limit, the inverse both ways round. That two states never share a number took 233 s here, too near the 300 s a harness of
// the whole series is given; the counts beside it (3, a count that is not a power of two, among them) carry that law.
#[kani::proof]
fn unpacking_a_state_number_gives_the_state_back_with_8191_lines() {
    unpacking_a_number_gives_its_state_back(8_191);
}

#[kani::proof]
fn every_number_is_the_number_of_the_state_it_unpacks_to_with_8191_lines() {
    every_number_is_the_number_of_the_state_it_unpacks_to(8_191);
}

with_lines!(
    8_192,
    two_different_states_never_share_a_number_with_8192_lines,
    unpacking_a_state_number_gives_the_state_back_with_8192_lines,
    every_number_is_the_number_of_the_state_it_unpacks_to_with_8192_lines
);
with_lines!(
    65_536,
    two_different_states_never_share_a_number_with_65536_lines,
    unpacking_a_state_number_gives_the_state_back_with_65536_lines,
    every_number_is_the_number_of_the_state_it_unpacks_to_with_65536_lines
);
with_lines!(
    u32::MAX,
    two_different_states_never_share_a_number_with_u32_max_lines,
    unpacking_a_state_number_gives_the_state_back_with_u32_max_lines,
    every_number_is_the_number_of_the_state_it_unpacks_to_with_u32_max_lines
);

/// A table whose cells are numbered from 1, so that what [`forced_bends`] gives says which cell it read, and 0 that it read none.
const NUMBERED: [u8; 144] = {
    let mut table = [0u8; 144];
    let mut i = 0;
    while i < 144 {
        table[i] = (i + 1) as u8;
        i += 1;
    }
    table
};

fn numbered_table() -> [u8; 144] {
    NUMBERED
}

/// The number standing for the sign of `v`: 1 above the dead band, -1 below it, and 0 inside it and for NaN.
fn by_sign(v: f64) -> f64 {
    if v > EPS {
        1.0
    } else if v < -EPS {
        -1.0
    } else {
        0.0
    }
}

/// With the table's cells numbered, for any two ways and any two numbers: [`forced_bends`] reads a cell of its table (never none), and the same cell as for
/// the numbers that stand for their signs; and so does the call the plane turned a quarter makes. With the real table, the answer therefore depends on the
/// ways and the signs alone, and the unit test, which turns every cell (every pair of ways, each sign of each number), proves the quarter turn's law for
/// every number.
#[kani::proof]
#[kani::stub(super::build_table, numbered_table)]
fn forced_bends_reads_one_cell_of_its_table_by_the_ways_and_the_signs_alone() {
    let (from, arrive) = (any_dir(), any_dir());
    let (dx, dy): (f64, f64) = (kani::any(), kani::any());
    let cell = forced_bends(from, arrive, dx, dy);
    assert!(cell >= 1);
    assert!(cell == forced_bends(from, arrive, by_sign(dx), by_sign(dy)));
    let (tf, ta) = (turned(from), turned(arrive));
    let turned_cell = forced_bends(tf, ta, -dy, dx);
    assert!(turned_cell >= 1);
    assert!(turned_cell == forced_bends(tf, ta, -by_sign(dy), by_sign(dx)));
    kani::cover!(dx.is_nan() & (dy > EPS), "a NaN beside a number above the band");
}
