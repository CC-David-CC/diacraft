//! The pictures of the Text styles that have one, DiaCraft's own, each drawn on a field of 16 by 16 and fitted into the square it is given.

use super::super::build::Part;
use crate::draw::decor::Ink;

/// A picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Icon {
    Mobile,
    Email,
    Phone,
    Pin,
    Dollar,
    Euro,
    Date,
    Currency,
    Clock,
    Dot,
    Square,
    Diamond,
    Star,
}

/// The corners of the receiver of a telephone.
const RECEIVER: [(f64, f64); 15] = [
    (3.2, 1.5),
    (6.0, 1.5),
    (7.2, 5.0),
    (5.4, 6.4),
    (7.0, 9.0),
    (9.6, 10.6),
    (11.0, 8.8),
    (14.5, 10.0),
    (14.5, 12.8),
    (12.8, 14.5),
    (9.5, 14.0),
    (6.0, 11.8),
    (4.0, 9.2),
    (2.2, 6.0),
    (1.5, 3.2),
];

/// The points of a star with five arms.
const STAR: [(f64, f64); 10] =
    [(8.0, 1.4), (9.7, 6.05), (14.66, 6.24), (10.76, 9.3), (12.11, 14.06), (8.0, 11.3), (3.89, 14.06), (5.24, 9.3), (1.34, 6.24), (6.3, 6.05)];

/// A point on the field.
type Spot = (f64, f64);

/// The field the pictures are drawn on, at `(x, y)` on the item, `k` units of it to one of the field.
#[derive(Clone, Copy)]
struct Field {
    x: f64,
    y: f64,
    k: f64,
}

impl Field {
    /// A part that is the box `(left, top, right, bottom)` of the field.
    fn part(self, name: &'static str, (left, top, right, bottom): (f64, f64, f64, f64)) -> Part {
        Part::new(name, (self.x + left * self.k, self.y + top * self.k, (right - left) * self.k, (bottom - top) * self.k))
    }

    /// A part that is the whole field.
    fn whole(self, name: &'static str) -> Part {
        self.part(name, (0.0, 0.0, 16.0, 16.0))
    }

    /// A point of the field in the units of a part that is the whole of it.
    fn at(self, (x, y): (f64, f64)) -> (f64, f64) {
        (x * self.k, y * self.k)
    }

    /// The whole field's part with the line through `points`.
    fn line(self, name: &'static str, points: &[(f64, f64)]) -> Part {
        let points: Vec<(f64, f64)> = points.iter().map(|p| self.at(*p)).collect();
        self.whole(name).open(&points)
    }

    /// The whole field's part with the closed outline through `points`.
    fn outline(self, name: &'static str, points: &[(f64, f64)]) -> Part {
        let points: Vec<(f64, f64)> = points.iter().map(|p| self.at(*p)).collect();
        self.whole(name).closed(&points)
    }

    /// The whole field's part with a separate straight line for each of `strokes`.
    fn strokes(self, name: &'static str, strokes: &[(Spot, Spot)]) -> Part {
        strokes.iter().fold(self.whole(name), |part, (a, b)| part.start(self.at(*a)).to(self.at(*b)))
    }
}

/// The shapes of `icon` in a square `side` units across whose top left corner is at `(x, y)` on the item.
pub(super) fn parts(icon: Icon, (x, y): (f64, f64), side: f64) -> Vec<Part> {
    let f = Field { x, y, k: side / 16.0 };
    let k = f.k;
    match icon {
        Icon::Mobile => vec![
            f.outline("icon", &[(5.0, 1.0), (11.0, 1.0), (12.0, 2.0), (12.0, 14.0), (11.0, 15.0), (5.0, 15.0), (4.0, 14.0), (4.0, 2.0)])
                .fill(Ink::Paper)
                .stroke(Ink::Black, 1.2 * k),
            f.part("icon-2", (5.2, 3.0, 10.8, 11.5)).rectangle().fill(Ink::Mist),
            f.part("icon-3", (7.2, 12.2, 8.8, 13.8)).circle().fill(Ink::Black),
        ],
        Icon::Email => vec![
            f.part("icon", (1.0, 3.5, 15.0, 12.5)).rectangle().fill(Ink::Paper).stroke(Ink::Teal, 1.2 * k),
            f.line("icon-2", &[(1.0, 3.5), (8.0, 9.0), (15.0, 3.5)]).stroke(Ink::Teal, 1.2 * k),
        ],
        Icon::Phone => vec![f.outline("icon", &RECEIVER).fill(Ink::Teal)],
        Icon::Pin => vec![
            f.whole("icon")
                .start(f.at((8.0, 15.5)))
                .to(f.at((3.7, 8.3)))
                .arc(f.at((12.3, 8.3)), f.at((8.0, 1.0)))
                .to(f.at((8.0, 15.5)))
                .fill(Ink::Rust),
            f.part("icon-2", (6.2, 4.1, 9.8, 7.7)).circle().fill(Ink::Paper),
        ],
        Icon::Dollar => vec![
            f.part("icon", (0.5, 0.5, 15.5, 15.5)).circle().fill(Ink::Teal),
            f.line(
                "icon-2",
                &[(10.8, 5.6), (9.6, 4.6), (6.6, 4.6), (5.3, 6.0), (6.6, 7.5), (9.4, 8.5), (10.7, 10.0), (9.4, 11.4), (6.4, 11.4), (5.2, 10.4)],
            )
            .stroke(Ink::Paper, 1.4 * k),
            f.line("icon-3", &[(8.0, 2.8), (8.0, 13.2)]).stroke(Ink::Paper, 1.1 * k),
        ],
        Icon::Euro => vec![
            f.part("icon", (0.5, 0.5, 15.5, 15.5)).circle().fill(Ink::Ochre),
            f.line("icon-2", &[(11.8, 5.2), (10.2, 3.9), (8.2, 3.9), (6.6, 5.2), (6.0, 8.0), (6.6, 10.8), (8.2, 12.1), (10.2, 12.1), (11.8, 10.8)])
                .stroke(Ink::Black, 1.4 * k),
            f.strokes("icon-3", &[((4.0, 7.0), (9.6, 7.0)), ((4.0, 9.2), (9.0, 9.2))]).stroke(Ink::Black, 1.1 * k),
        ],
        Icon::Date => vec![
            f.part("icon", (1.5, 3.0, 14.5, 15.0)).rectangle().fill(Ink::Paper).stroke(Ink::Black, k),
            f.part("icon-2", (1.5, 3.0, 14.5, 6.5)).rectangle().fill(Ink::Rust),
            f.strokes("icon-3", &[((4.8, 1.2), (4.8, 4.6)), ((11.2, 1.2), (11.2, 4.6))]).stroke(Ink::Black, 1.4 * k),
            f.part("icon-4", (4.0, 8.5, 7.4, 11.9)).rectangle().fill(Ink::Teal),
        ],
        Icon::Currency => vec![
            f.part("icon", (4.0, 4.0, 12.0, 12.0)).circle().stroke(Ink::Teal, 1.5 * k),
            f.strokes("icon-2", &[((2.0, 2.0), (5.2, 5.2)), ((14.0, 2.0), (10.8, 5.2)), ((2.0, 14.0), (5.2, 10.8)), ((14.0, 14.0), (10.8, 10.8))])
                .stroke(Ink::Teal, 1.5 * k),
        ],
        Icon::Clock => vec![
            f.part("icon", (1.0, 1.0, 15.0, 15.0)).circle().fill(Ink::Paper).stroke(Ink::Teal, 1.5 * k),
            f.line("icon-2", &[(8.0, 3.8), (8.0, 8.0), (11.2, 9.8)]).stroke(Ink::Black, 1.3 * k),
        ],
        Icon::Dot => vec![f.part("icon", (2.0, 2.0, 14.0, 14.0)).circle().fill(Ink::Teal)],
        Icon::Square => vec![f.part("icon", (2.5, 2.5, 13.5, 13.5)).rectangle().fill(Ink::Ochre)],
        Icon::Diamond => vec![f.outline("icon", &[(8.0, 1.5), (14.5, 8.0), (8.0, 14.5), (1.5, 8.0)]).fill(Ink::Rust)],
        Icon::Star => vec![f.outline("icon", &STAR).fill(Ink::Teal)],
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    const ALL: [Icon; 13] = [
        Icon::Mobile,
        Icon::Email,
        Icon::Phone,
        Icon::Pin,
        Icon::Dollar,
        Icon::Euro,
        Icon::Date,
        Icon::Currency,
        Icon::Clock,
        Icon::Dot,
        Icon::Square,
        Icon::Diamond,
        Icon::Star,
    ];

    #[test]
    fn every_picture_draws_inside_its_square_under_names_of_its_own() {
        for icon in ALL {
            let drawn = parts(icon, (3.0, 5.0), 20.0);
            assert!(!drawn.is_empty(), "{icon:?}");
            let mut names: Vec<&str> = drawn.iter().map(|p| p.name.as_str()).collect();
            names.dedup();
            assert_eq!(names.len(), drawn.len(), "{icon:?}");
            for part in &drawn {
                let (left, top, width, height) = part.frame;
                assert!(width > 0.0 && height > 0.0, "{icon:?} {}", part.name);
                assert!(left >= 3.0 - 1e-9 && top >= 5.0 - 1e-9 && left + width <= 23.0 + 1e-9 && top + height <= 25.0 + 1e-9, "{icon:?}");
            }
        }
    }
}
