//! DiaCraft's drawings of People rating and Star rating: five figures or five stars, as many filled as the value's share of five, rounded to the nearest. People rating draws a
//! row of figures for each value.

use std::f64::consts::{FRAC_PI_2, PI};

use super::super::build::{Part, Share};
use super::{Body, Grows, Pieces, Together};
use crate::draw::decor::Ink;

/// The figures or stars of a row.
const COUNT: u8 = 5;
/// The width of five figures and the room between them, and of five stars.
const PEOPLE_WIDE: f64 = 58.0;
const STARS_WIDE: f64 = 78.0;
/// The room for words said to stand inside, right of the row, in units.
const WORDS_WIDE: f64 = 26.0;

pub(super) const PEOPLE: Pieces = Pieces {
    together: Together::Rows,
    body: |inside| row(inside, PEOPLE_WIDE, 16.0),
    taller: false,
    parts: people,
    sized_by: "Callout Width",
    grows: Grows::Both,
};
pub(super) const STARS: Pieces = Pieces {
    together: Together::One,
    body: |inside| row(inside, STARS_WIDE, 14.0),
    taller: false,
    parts: stars,
    sized_by: "Callout Width",
    grows: Grows::Both,
};

fn row(inside: bool, wide: f64, high: f64) -> Body {
    if inside { Body { size: (wide + WORDS_WIDE, high), interior: Some((wide, 0.0, WORDS_WIDE, high)) } } else { Body::whole(wide, high) }
}

/// The share of its range a value needs to fill the `n`th of the five: the middle of it.
fn filled_from(n: u8) -> f64 {
    (f64::from(n) - 0.5) / f64::from(COUNT)
}

/// A figure: a head and shoulders in a box 10 wide and 16 high.
fn person(name: String, frame: (f64, f64, f64, f64)) -> Part {
    Part::new(name, frame)
        .start((2.0, 3.5))
        .arc((8.0, 3.5), (5.0, 0.5))
        .arc((2.0, 3.5), (5.0, 6.5))
        .start((0.5, 16.0))
        .to((0.5, 11.5))
        .arc((9.5, 11.5), (5.0, 7.2))
        .to((9.5, 16.0))
        .to((0.5, 16.0))
}

fn people((x, y, _, _): (f64, f64, f64, f64), share: &Share, value: usize) -> Vec<Part> {
    (1..=COUNT)
        .flat_map(|n| {
            let frame = (x + f64::from(n - 1) * 12.0, y, 10.0, 16.0);
            [
                person(format!("empty{value}-{n}"), frame).fill(Ink::Fibre),
                person(format!("fill{value}-{n}"), frame).fill(Ink::Teal).shown_from(share, filled_from(n)),
            ]
        })
        .collect()
}

/// A five pointed star in a box 14 wide and high.
fn star(name: String, frame: (f64, f64, f64, f64)) -> Part {
    let points: Vec<(f64, f64)> = (0..10_u8)
        .map(|n| {
            let radius = if n % 2 == 0 { 7.0 } else { 3.0 };
            let angle = -FRAC_PI_2 + f64::from(n) * PI / 5.0;
            (7.0 + radius * angle.cos(), 7.4 + radius * angle.sin())
        })
        .collect();
    Part::new(name, frame).closed(&points).stroke(Ink::Teal, 0.75)
}

fn stars((x, y, _, _): (f64, f64, f64, f64), share: &Share, value: usize) -> Vec<Part> {
    (1..=COUNT)
        .flat_map(|n| {
            let frame = (x + f64::from(n - 1) * 16.0, y, 14.0, 14.0);
            [
                star(format!("empty{value}-{n}"), frame).fill(Ink::Paper),
                star(format!("fill{value}-{n}"), frame).fill(Ink::Ochre).shown_from(share, filled_from(n)),
            ]
        })
        .collect()
}

#[cfg(kani)]
mod kani_proofs {
    //! The share at which each of the five figures or stars of a rating fills ([`filled_from`]) is the middle of its fifth, above 0 and below
    //! 1, each above the one before. Called: `filled_from(u8) -> f64` and `COUNT`.

    use super::{COUNT, filled_from};

    #[kani::proof]
    fn each_figure_fills_from_the_middle_of_its_fifth() {
        let n: u8 = kani::any();
        kani::assume((1..=COUNT).contains(&n));
        let share = filled_from(n);
        assert!((share > 0.0) & (share < 1.0));
        assert!(share == f64::from(2 * n - 1) / 10.0);
        if n < COUNT {
            assert!(share < filled_from(n + 1));
        }
        kani::cover!(n == COUNT, "the fifth");
    }
}
