//! DiaCraft's one sort for the lists that are not hot.
//!
//! The standard library writes out a copy of its sort for every element type and every comparator it meets, about 3 to 5 KB of WebAssembly each, and the program has hundreds of such
//! sites. The web module is downloaded by every visitor, so the sites of the program that can bear it go through here: the positions `0..n` are sorted by one copy of the standard
//! stable sort, whatever the elements are, through a comparator it calls indirectly, and the elements are then swapped into that order.
//!
//! **The order is the standard sort's.** Each method sorts stably, so elements that compare equal stay in their own order, and a comparator sees the same values as it would in
//! `<[T]>::sort_by`: `total_cmp` and `partial_cmp` mean what they mean there. A comparator that is not a total order (`partial_cmp(..).unwrap_or(Equal)` over a NaN) has no defined
//! order in either, and the two need not agree on it.
//!
//! **Where not to use it.** A sort that runs many times for each frame or each recalculated cell keeps its own copy (the indirect call and the second pass cost time there), and so does
//! an unstable sort whose equal elements can be told apart, because this one would break the tie by position where the unstable one does not.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::cmp::Ordering;

/// The most elements whose positions are sorted on the stack, so that a short list (the usual case) takes no memory for them.
const ON_STACK: usize = 32;

/// The standard library's stable sorts, written out once for all the lists: `use diacraft_sort::SharedSort as _;`, then `list.shared_sort_by_key(..)`.
///
/// Each method orders as the standard method of the same name does, so a call can be moved from one to the other.
pub trait SharedSort<T> {
    /// As [`<[T]>::sort`](slice::sort): by the elements' own order, equal ones in their own order.
    fn shared_sort(&mut self)
    where
        T: Ord;

    /// As [`<[T]>::sort_by`](slice::sort_by): by `compare`, stably.
    fn shared_sort_by(&mut self, compare: impl FnMut(&T, &T) -> Ordering);

    /// As [`<[T]>::sort_by_key`](slice::sort_by_key): by the key `key` gives, asked for at each comparison, stably.
    fn shared_sort_by_key<K: Ord>(&mut self, key: impl FnMut(&T) -> K);

    /// As [`<[T]>::sort_by_cached_key`](slice::sort_by_cached_key): by the key `key` gives, asked for once for each element in the list's order and kept, stably.
    fn shared_sort_by_cached_key<K: Ord>(&mut self, key: impl FnMut(&T) -> K);
}

impl<T> SharedSort<T> for [T] {
    fn shared_sort(&mut self)
    where
        T: Ord,
    {
        self.shared_sort_by(T::cmp);
    }

    fn shared_sort_by(&mut self, mut compare: impl FnMut(&T, &T) -> Ordering) {
        if self.len() < 2 {
            return;
        }
        let mut few = [0; ON_STACK];
        let mut many = Vec::new();
        let order = order_of(self.len(), &mut few, &mut many, &mut |a, b| match (self.get(a), self.get(b)) {
            (Some(a), Some(b)) => compare(a, b),
            _ => Ordering::Equal,
        });
        arrange(order, &mut |a, b| swap(self, a, b));
    }

    fn shared_sort_by_key<K: Ord>(&mut self, mut key: impl FnMut(&T) -> K) {
        self.shared_sort_by(|a, b| key(a).cmp(&key(b)));
    }

    fn shared_sort_by_cached_key<K: Ord>(&mut self, key: impl FnMut(&T) -> K) {
        if self.len() < 2 {
            return;
        }
        let keys: Vec<K> = self.iter().map(key).collect();
        let mut few = [0; ON_STACK];
        let mut many = Vec::new();
        let order = order_of(self.len(), &mut few, &mut many, &mut |a, b| match (keys.get(a), keys.get(b)) {
            (Some(a), Some(b)) => a.cmp(b),
            _ => Ordering::Equal,
        });
        arrange(order, &mut |a, b| swap(self, a, b));
    }
}

/// Swaps two elements; positions outside the list, which [`order_of`] never makes, are left alone.
fn swap<T>(items: &mut [T], a: usize, b: usize) {
    if a < items.len() && b < items.len() {
        items.swap(a, b);
    }
}

/// The positions `0..len` in the order `compare` gives them, equal ones in their own order: the one place the standard sort is written out for all the lists. They are held in `few` when
/// they fit there and in `many` when they do not.
#[inline(never)]
fn order_of<'o>(
    len: usize,
    few: &'o mut [usize; ON_STACK],
    many: &'o mut Vec<usize>,
    compare: &mut dyn FnMut(usize, usize) -> Ordering,
) -> &'o mut [usize] {
    let order = match few.get_mut(..len) {
        Some(few) => few,
        None => {
            many.resize(len, 0);
            many.as_mut_slice()
        }
    };
    for (at, slot) in order.iter_mut().enumerate() {
        *slot = at;
    }
    order.sort_by(|&a, &b| compare(a, b));
    order
}

/// Brings a list into `order` by swaps: the element now at `order[i]` goes to `i`. Each position is visited once, so it makes fewer swaps than there are elements; `order` is used up.
#[inline(never)]
fn arrange(order: &mut [usize], swap: &mut dyn FnMut(usize, usize)) {
    for start in 0..order.len() {
        let mut at = start;
        while let Some(slot) = order.get_mut(at) {
            // The element for `at` is at `from`; the slot then says "done" by naming itself.
            let from = std::mem::replace(slot, at);
            if from == start || from == at {
                break;
            }
            swap(at, from);
            at = from;
        }
    }
}
