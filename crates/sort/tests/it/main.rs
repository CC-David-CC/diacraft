//! Every method of `diacraft-sort` sorts as the standard sort it stands for: the same order, equal elements in their own order, and the same
//! treatment of the floating-point values a comparator of the program uses. The random cases come from a fixed seed, so every run is the same.
//! Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// The standard calls are spelled as the sites the methods replace spell them: `sort_by` with a reversed comparator is what is compared, not `sort_by_key`.
#![allow(clippy::unnecessary_sort_by)]
#![forbid(unsafe_code)]

use std::cmp::{Ordering, Reverse};

use diacraft_sort::SharedSort;

/// xorshift64*: enough for test inputs, and the same sequence on every host.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound.max(1)
    }
}

/// Short lengths one by one, which covers the funnel's own bound (32 elements on the stack) and the standard sort's (about 20), and some long ones.
fn lengths() -> impl Iterator<Item = usize> {
    (0..=70).chain([127, 128, 129, 500, 1_000, 4_097])
}

/// `len` pairs of a key from a small range (so that many are equal) and the pair's own position (so that two equal keys can be told apart).
fn tagged(random: &mut Random, len: usize, keys: u64) -> Vec<(u64, usize)> {
    (0..len).map(|at| (random.below(keys), at)).collect()
}

#[test]
fn sort_by_key_gives_the_order_of_the_standard_stable_sort() {
    let mut random = Random(0x5EED_0001);
    for len in lengths() {
        for keys in [1, 2, 5, 1_000_000] {
            let mut ours = tagged(&mut random, len, keys);
            let mut theirs = ours.clone();
            ours.shared_sort_by_key(|p| p.0);
            theirs.sort_by_key(|p| p.0);
            assert_eq!(ours, theirs, "len {len}, keys {keys}");
        }
    }
}

#[test]
fn sort_by_gives_the_order_of_the_standard_sort_by_with_a_reversed_and_a_two_part_comparator() {
    let mut random = Random(0x5EED_0002);
    for len in lengths() {
        let mut ours = tagged(&mut random, len, 4);
        let mut theirs = ours.clone();
        ours.shared_sort_by(|a, b| b.0.cmp(&a.0));
        theirs.sort_by(|a, b| b.0.cmp(&a.0));
        assert_eq!(ours, theirs, "reversed, len {len}");

        let mut ours = tagged(&mut random, len, 6);
        let mut theirs = ours.clone();
        let two_part = |a: &(u64, usize), b: &(u64, usize)| (a.0 % 3).cmp(&(b.0 % 3)).then_with(|| Reverse(a.0).cmp(&Reverse(b.0)));
        ours.shared_sort_by(two_part);
        theirs.sort_by(two_part);
        assert_eq!(ours, theirs, "two parts, len {len}");
    }
}

/// Elements that compare equal while they differ: `sort` keeps their order, as the standard stable `sort` does.
#[derive(Clone, Debug)]
struct ByKeyOnly(u64, usize);

impl PartialEq for ByKeyOnly {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for ByKeyOnly {}
impl PartialOrd for ByKeyOnly {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ByKeyOnly {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

#[test]
fn sort_keeps_equal_elements_in_their_own_order() {
    let mut random = Random(0x5EED_0003);
    for len in lengths() {
        let mut ours: Vec<ByKeyOnly> = tagged(&mut random, len, 3).into_iter().map(|(k, at)| ByKeyOnly(k, at)).collect();
        let mut theirs = ours.clone();
        ours.shared_sort();
        theirs.sort();
        let shape = |v: &[ByKeyOnly]| v.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>();
        assert_eq!(shape(&ours), shape(&theirs), "len {len}");
    }
}

/// The floating-point values whose order differs between `total_cmp` and `partial_cmp`.
const ODD: [f64; 10] = [0.0, -0.0, 1.0, -1.0, f64::INFINITY, f64::NEG_INFINITY, f64::MIN_POSITIVE, -f64::MIN_POSITIVE, f64::NAN, -f64::NAN];

fn floats(random: &mut Random, len: usize, values: &[f64]) -> Vec<(f64, usize)> {
    (0..len).map(|at| (values.get(random.below(values.len() as u64) as usize).copied().unwrap(), at)).collect()
}

/// A float by its bits: NaN is not equal to itself, and -0.0 equals 0.0, as values.
fn bits(items: &[(f64, usize)]) -> Vec<(u64, usize)> {
    items.iter().map(|(v, at)| (v.to_bits(), *at)).collect()
}

#[test]
fn a_total_cmp_comparator_orders_nan_and_negative_zero_as_the_standard_sort_does() {
    let mut random = Random(0x5EED_0004);
    for len in lengths() {
        let mut ours = floats(&mut random, len, &ODD);
        let mut theirs = ours.clone();
        ours.shared_sort_by(|a, b| a.0.total_cmp(&b.0));
        theirs.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(bits(&ours), bits(&theirs), "len {len}");
    }
}

/// `partial_cmp(..).unwrap_or(Equal)` is a total order only on values without NaN: there -0.0 equals 0.0 and the two keep their order.
#[test]
fn a_partial_cmp_comparator_holds_negative_zero_equal_to_zero_as_the_standard_sort_does() {
    let finite = &ODD[..8];
    let mut random = Random(0x5EED_0005);
    for len in lengths() {
        let mut ours = floats(&mut random, len, finite);
        let mut theirs = ours.clone();
        let compare = |a: &(f64, usize), b: &(f64, usize)| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal);
        ours.shared_sort_by(compare);
        theirs.sort_by(compare);
        assert_eq!(bits(&ours), bits(&theirs), "len {len}");
    }
    let mut zeros = vec![(0.0, 0), (-0.0, 1), (0.0, 2)];
    zeros.shared_sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal));
    assert_eq!(bits(&zeros), bits(&[(0.0, 0), (-0.0, 1), (0.0, 2)]));
}

/// Elements that own memory are moved, never copied, and none is lost.
#[test]
fn owned_elements_are_moved_into_place_by_a_cloned_key() {
    let mut random = Random(0x5EED_0006);
    for len in lengths() {
        let mut ours: Vec<(String, Box<usize>)> = (0..len).map(|at| (format!("n{}", random.below(7)), Box::new(at))).collect();
        let mut theirs = ours.clone();
        ours.shared_sort_by_key(|p| p.0.clone());
        theirs.sort_by_key(|p| p.0.clone());
        assert_eq!(ours, theirs, "len {len}");
    }
}

#[test]
fn sort_by_cached_key_orders_as_the_standard_one_and_asks_each_key_once() {
    let mut random = Random(0x5EED_0007);
    for len in lengths() {
        let mut ours = tagged(&mut random, len, 5);
        let mut theirs = ours.clone();
        let mut asked = Vec::new();
        ours.shared_sort_by_cached_key(|p| {
            asked.push(p.1);
            p.0.to_string()
        });
        theirs.sort_by_cached_key(|p| p.0.to_string());
        assert_eq!(ours, theirs, "len {len}");
        let expected: Vec<usize> = if len < 2 { Vec::new() } else { (0..len).collect() };
        assert_eq!(asked, expected, "each element once, in the list's order, and none for a list that needs no sort (len {len})");
    }
}

#[test]
fn a_list_of_fewer_than_two_elements_asks_the_comparator_nothing() {
    let mut calls = 0;
    Vec::<u8>::new().shared_sort_by(|_, _| {
        calls += 1;
        Ordering::Equal
    });
    [1u8].shared_sort_by(|_, _| {
        calls += 1;
        Ordering::Equal
    });
    assert_eq!(calls, 0);
}

/// A part of a slice sorts and the rest stays where it is.
#[test]
fn a_part_of_a_list_is_sorted_alone() {
    let mut items = vec![9, 8, 3, 1, 2, 7, 0];
    items[2..5].shared_sort();
    assert_eq!(items, [9, 8, 1, 2, 3, 7, 0]);
}
