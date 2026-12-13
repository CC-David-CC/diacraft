//! Kani proofs of group K12 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! **Where a kept node goes when the run of children it counts is edited (survey row 42): [`after_edit`],** the place
//! [`Passthrough::reposition`](super::Passthrough::reposition) gives each node, so that unknown XML kept on a save stays where it stood. For
//! every place a node can have (any `u32`), every run (any offset, a run of up to eight children before the edit, any length after it, and
//! the end of the new run below the largest place) and every boundary map that never gives a smaller place to a larger boundary (any
//! `usize`s), a node keeps its side of the edit: before the run it is not moved; at a boundary of the run it goes where the map says, held to
//! the run's new length, so it stays inside the run; after the run it is moved by what the run gained or lost, and stays after it. The map is
//! asked only for the run's boundaries. And two nodes in order stay in order, for every run and every such map with no other limit: the
//! `u32` cap ("a larger one is the largest") keeps the order too.
//!
//! The maps are arrays of nine symbolic numbers, made monotone by an assumption. The three maps the passthrough makes
//! (`children_inserted`, `children_removed`, `children_followed`) are among them where they are monotone; they are not proved here
//! (`children_followed` reads a hash map: the futex trap of `docs/development.md`, Proofs).

use super::after_edit;

/// The longest run before the edit the harnesses take: its boundaries are the nine places of [`any_monotone_map`].
const MOST: usize = 8;

/// A boundary map for a run of up to [`MOST`] children: any numbers that never get smaller from one boundary to the next. A map of a shorter
/// run is the first part of one of these (repeat its last number), so this is every monotone map.
fn any_monotone_map() -> [usize; MOST + 1] {
    let map: [usize; MOST + 1] = kani::any();
    for b in 0..MOST {
        kani::assume(map[b] <= map[b + 1]);
    }
    map
}

/// A node at any place, before, inside or after a run at any offset that was up to eight children long and is any length now, with the new
/// run ending below the largest place: before the run it stays; at a boundary it goes to the run's start plus where the map says, at most the
/// new length, so inside the new run; after the run it moves by the gain or loss (held to the largest place) and stays after the new run. The
/// map is asked only for a boundary of the run.
#[kani::proof]
#[kani::unwind(10)]
fn a_kept_nodes_new_place_keeps_its_side_of_the_edit_and_stays_inside_the_runs_new_length() {
    let after: u32 = kani::any();
    let (offset, old_len, new_len): (usize, usize, usize) = kani::any();
    kani::assume(old_len <= MOST);
    kani::assume(offset.checked_add(new_len).is_some_and(|end| end < u32::MAX as usize));
    let map = any_monotone_map();
    let place = after_edit(after, offset, old_len, new_len, |b| {
        assert!(b <= old_len, "only the run's boundaries are asked");
        map[b]
    }) as usize;
    let at = after as usize;
    let new_end = offset + new_len;
    if at < offset {
        assert!(place == at);
    } else if at - offset <= old_len {
        assert!(place == offset + map[at - offset].min(new_len));
        assert!((offset <= place) & (place <= new_end));
    } else {
        assert!(place == (at + new_len - old_len).min(u32::MAX as usize));
        assert!(place > new_end);
    }
    // The covers evaluate every side (`&`, so that each is one cover): `inside` wraps, and the map is read at a place it holds.
    let inside = at.wrapping_sub(offset);
    kani::cover!((at >= offset) & (inside == old_len) & (old_len == MOST) & (place == new_end), "a node at the end of a long run stays at its end");
    kani::cover!((at > offset + old_len) & (new_len < old_len) & (place < at), "a node after a run that lost children moves back");
    kani::cover!(
        (at > offset + old_len) & (place == u32::MAX as usize) & (at < u32::MAX as usize),
        "a node after a run that grew is held to the largest place"
    );
    kani::cover!((at > offset) & (inside < old_len) & (map[inside.min(MOST)] > new_len), "a map past the new length is held to it");
}

/// Two nodes in order stay in order for every run (any offset and lengths, a run of up to eight children before the edit) and every monotone
/// map, with no other limit: a node before the run is not moved, one inside it goes no further than the run's new end, one after it goes past
/// that end, and the cap at the largest place keeps the order too. So the passthrough's nodes keep their order, as `reposition` says.
#[kani::proof]
#[kani::unwind(10)]
fn nodes_in_order_stay_in_order_for_a_monotone_boundary_map() {
    let (first, second): (u32, u32) = kani::any();
    kani::assume(first <= second);
    let (offset, old_len, new_len): (usize, usize, usize) = kani::any();
    kani::assume(old_len <= MOST);
    let map = any_monotone_map();
    let boundary = |b: usize| map[b];
    let (a, b) = (after_edit(first, offset, old_len, new_len, boundary), after_edit(second, offset, old_len, new_len, boundary));
    assert!(a <= b);
    kani::cover!((first < second) & (a == b), "two places become one: the children between them went");
    kani::cover!(((first as usize) < offset) & ((second as usize) > offset.saturating_add(old_len)), "one before the run and one after it");
}
