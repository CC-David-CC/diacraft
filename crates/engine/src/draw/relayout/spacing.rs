//! Auto Space and Spacing Options (Home, Arrange, Position).
//!
//! ("makes the gaps between shapes equal and keeps their alignment as it is, on the selection or on all shapes when none is
//! selected"; Spacing Options sets the exact distance). The reading is ours where the specifications are silent (their dialog has "fields beyond the distance" they do not
//! describe):
//!
//! * **what is spaced** (the owner's rulings of 2026-11-29, after a change): with nothing selected, **only the shapes that a connector joins to another shape**
//!   (`scope::read_autospace`), so a page of loose shapes does not move (before 0.2.6 every shape of the page was spaced); a selection that holds a joined shape spaces
//!   **the chains** of its joined shapes, selected or not, and leaves the loose shapes selected with them where they are ((ii)); a selection of loose shapes only is
//!   spaced as it is named (iii);
//! * **what is measured** (the owner's ruling of 2026-11-29 on Q14): each shape **together with its data graphic** (`Piece::extent`): the gaps go between these joined
//!   boxes. Which shapes make a column or a row is still read from their own boxes, so a graphic that reaches over the next shape does not make the two one column;
//! * the shapes are taken in **columns** (shapes whose boxes overlap along x, one after another: a column is the span of a chain of overlapping ones) and in **rows** (the same
//!   along y). A column keeps its shapes where they are in it, which is what "keeps their alignment" says;
//! * the gap between one column and the next is made the **horizontal space** and the gap between one row and the next the **vertical space**, each **`AvenueSizeX` and
//!   `AvenueSizeY` of the page** (the spacing box's "space between shapes") unless the call gives another, which is the distance the Spacing Options dialog types. The
//!   leftmost column and the topmost row stay where they are, and the others move by the change of their gap, so no shape moves past where the gaps ask;
//! * **which gaps close** (the owner's ruling of 2026-11-29 on Q30, [`Close`]): with nothing selected, a gap of at most [`LINE`] times the spacing, the boundary included
//!   (to [`TOUCH`]), closes to the spacing, overlaps growing to it, and a wider gap is kept; with a selection that holds a joined shape, a column or a row that holds a selected shape
//!   closes however wide its gap, and any other keeps its gap however narrow; with a selection of loose shapes every gap closes. **A group that keeps its gap moves by the same
//!   distance as the group before it**, so the shapes after a kept gap move along with the shapes before it;
//! * a shape moves by its own column's change along x and its own row's along y, and a shape that is where it should be is not written;
//! * with `AvoidPageBreaks` on (Position, Avoid Page Breaks) a shape that would land across a
//!   page break goes off it, as Move off Page Breaks does it;
//! * connectors glued to the shapes follow and are routed again, and callouts and the members of a container go with the shape they follow; a shape on a locked layer is left.
//!
//! **Spacing Options** ([`set_spacing`]) writes `AvenueSizeX` and `AvenueSizeY`. They are lengths in the page's drawing units, as the cells are.

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef, Value};
use diacraft_sort::SharedSort as _;

use super::breaks::{BREAK_MARGIN_INCHES, Breaks, delta_off, has_breaks, page_breaks};
use super::scope::{self, Closing, Piece};
use super::{Problem, carry_out, current};
use crate::draw::route::P;
use crate::draw::{checked, write_cells};
use crate::stencil::number_text;

/// What [`autospace`] did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spaced {
    /// The shapes spaced.
    pub shapes: usize,
    /// The shapes that moved.
    pub moved: usize,
    /// The distances used between columns and between rows, in drawing units.
    pub gap: (f64, f64),
    /// How many columns and rows the shapes made.
    pub columns: usize,
    pub rows: usize,
    /// The shapes on a locked layer that were left (the first of them).
    pub locked: Vec<u32>,
    /// How many shapes named are inside a group, and so are left to it.
    pub inside_groups: usize,
    /// Whether the document changed.
    pub changed: bool,
}

/// The tolerance of "overlap along an axis": boxes that only touch are in different columns. It is also how near a gap may be to [`LINE`] times the spacing and count as equal to it.
const TOUCH: f64 = 1.0e-9;

/// The widest gap, in spacings, that Auto Space closes with nothing selected ((i), the owner's ruling of 2026-11-29 on Q30): 4, the boundary included.
pub(super) const LINE: f64 = 4.0;

/// Which of the groups after the first close their gap to the spacing; the others keep theirs. The first group always stays.
#[derive(Clone, Copy, Debug)]
pub(super) enum Close<'a> {
    /// Every gap closes (a selection of loose shapes, (iii)).
    Every,
    /// A gap of at most [`LINE`] times the spacing closes ([`within_line`]), a wider one is kept (nothing selected, (i)).
    UpToLine,
    /// A group that holds an interval marked `true` closes, however wide its gap, and any other keeps its gap (a selection that holds a joined shape, (ii)); `marks[i]` is for
    /// `spans[i]`, and a missing mark is `false`.
    Marked(&'a [bool]),
}

/// Whether a gap of `gap` closes with nothing selected at a spacing of `spacing` ((i)): it is at most [`LINE`] times the spacing, or above it by no more than [`TOUCH`].
/// A gap below zero (boxes that overlap) closes. Not a number never closes.
pub(super) fn within_line(gap: f64, spacing: f64) -> bool {
    gap <= LINE * spacing + TOUCH
}

/// How far each interval goes along its axis so that the gaps between the groups of overlapping intervals that `close` closes are `gap`: the groups are made of the `spans` that overlap
/// and taken in order of their first edge; the first stays, each next one that closes is put `gap` after the one before it, and each that does not goes as far as the one before it,
/// keeping its gap. **The gaps are measured by the `reach` of the intervals** (an interval's reach is its span joined with its data graphic's; `reach[i]` is taken as
/// `spans[i]` where it is missing), as they are before the move. → the distance of each interval (in the order given) and the number of groups.
pub(super) fn spread(spans: &[(f64, f64)], reach: &[(f64, f64)], gap: f64, close: Close<'_>) -> (Vec<f64>, usize) {
    let mut order: Vec<usize> = (0..spans.len()).collect();
    order.shared_sort_by(|&a, &b| spans[a].0.total_cmp(&spans[b].0).then(a.cmp(&b)));
    let mut delta = vec![0.0_f64; spans.len()];
    let mut groups = 0;
    // The group being read: the last edge of its spans as they are now, its members; and, for the group before it, the last edge of its reach as it is now and how far it went.
    let mut group: Vec<usize> = Vec::new();
    let mut hi = 0.0_f64;
    let mut before: Option<(f64, f64)> = None;
    let finish = |group: &mut Vec<usize>, before: &mut Option<(f64, f64)>, groups: &mut usize, delta: &mut [f64]| {
        if group.is_empty() {
            return;
        }
        // The group's reach: from the first edge of its members' reaches to the last.
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for &i in group.iter() {
            let (a, b) = reach.get(i).or_else(|| spans.get(i)).copied().unwrap_or((0.0, 0.0));
            (lo, hi) = (lo.min(a), hi.max(b));
        }
        let shift = match *before {
            None => 0.0,
            Some((last, went)) => {
                let closes = match close {
                    Close::Every => true,
                    Close::UpToLine => within_line(lo - last, gap),
                    Close::Marked(marks) => group.iter().any(|&i| marks.get(i).copied().unwrap_or(false)),
                };
                if closes { (last + went + gap) - lo } else { went }
            }
        };
        for &i in group.iter() {
            if let Some(d) = delta.get_mut(i) {
                *d = shift;
            }
        }
        *before = Some((hi, shift));
        *groups += 1;
        group.clear();
    };
    for i in order {
        let (a, b) = spans[i];
        if group.is_empty() {
            hi = b;
        } else if a < hi - TOUCH {
            hi = hi.max(b);
        } else {
            finish(&mut group, &mut before, &mut groups, &mut delta);
            hi = b;
        }
        group.push(i);
    }
    finish(&mut group, &mut before, &mut groups, &mut delta);
    (delta, groups)
}

/// The distance each shape goes: along x by its column, along y by its row (a row is read from the top, so the topmost stays), and off the page breaks when asked. The columns and
/// rows are made of the shapes' own boxes, the gaps are kept between their boxes joined with their data graphics' (`Piece::extent`), and `closing` says which gaps close
/// On each axis with its own spacing.
fn plan(nodes: &[Piece], gap: (f64, f64), closing: &Closing, avoid: Option<(&Breaks, f64)>) -> (Vec<P>, usize, usize) {
    let across: Vec<(f64, f64)> = nodes.iter().map(|n| (n.bounds().0, n.bounds().2)).collect();
    let across_reach: Vec<(f64, f64)> = nodes.iter().map(|n| (n.extent().0, n.extent().2)).collect();
    // Along y the topmost row stays and the others go down: the intervals are mirrored, so that the first of them is the top.
    let down: Vec<(f64, f64)> = nodes.iter().map(|n| (-n.bounds().3, -n.bounds().1)).collect();
    let down_reach: Vec<(f64, f64)> = nodes.iter().map(|n| (-n.extent().3, -n.extent().1)).collect();
    let marks: Vec<bool> = match closing {
        Closing::Around(selected) => nodes.iter().map(|n| selected.contains(&n.id)).collect(),
        Closing::UpToLine | Closing::Every => Vec::new(),
    };
    let close = match closing {
        Closing::UpToLine => Close::UpToLine,
        Closing::Around(_) => Close::Marked(&marks),
        Closing::Every => Close::Every,
    };
    let (dx, columns) = spread(&across, &across_reach, gap.0, close);
    let (dy, rows) = spread(&down, &down_reach, gap.1, close);
    let mut moves: Vec<P> = dx.iter().zip(&dy).map(|(x, y)| (*x, -*y)).collect();
    if let Some((breaks, margin)) = avoid.filter(|(b, _)| has_breaks(b)) {
        for (node, d) in nodes.iter().zip(moves.iter_mut()) {
            let moved = Piece { centre: (node.centre.0 + d.0, node.centre.1 + d.1), ..node.clone() };
            if let Some(extra) = delta_off(&moved, breaks, margin) {
                *d = (d.0 + extra.0, d.1 + extra.1);
            }
        }
    }
    (moves, columns, rows)
}

/// Spaces the shapes `ids` (`None`: those of the page that connectors join; a selection that holds a joined shape: the chains of its joined shapes, `scope::read_autospace`)
/// as one edit; one that moves nothing leaves the document as it was. `gap` is the distance between columns and between rows in drawing units;
/// each is the page's `AvenueSizeX` or `AvenueSizeY` when it is `None`.
pub fn autospace(doc: &mut Document, page: u32, ids: Option<&[u32]>, gap: (Option<f64>, Option<f64>)) -> Result<Spaced, Problem> {
    let before = doc.clone();
    let (scope, closing) = scope::read_autospace(doc, page, ids)?;
    let layout = current(doc, page)?;
    let gap = (gap.0.unwrap_or(layout.avenue.0), gap.1.unwrap_or(layout.avenue.1));
    for (name, v) in [("horizontal", gap.0), ("vertical", gap.1)] {
        if !(v.is_finite() && v >= 0.0) {
            return Err(Problem::bad(format!("the {name} space must be a number of at least 0")));
        }
        checked(name, v)?;
    }
    let breaks = if layout.avoid_page_breaks { page_breaks(doc, page).ok() } else { None };
    let margin = BREAK_MARGIN_INCHES * crate::draw::units_per_inch(doc, page);
    let (moves, columns, rows) = plan(&scope.nodes, gap, &closing, breaks.as_ref().map(|b| (b, margin)));
    let mut paths = Vec::new();
    for (node, d) in scope.nodes.iter().zip(&moves) {
        if d.0.abs() > 1.0e-9 || d.1.abs() > 1.0e-9 {
            paths.push((node.id, node.at.clone(), *d));
        }
    }
    let out = Spaced {
        shapes: scope.nodes.len(),
        moved: paths.len(),
        gap,
        columns,
        rows,
        locked: scope.locked.clone(),
        inside_groups: scope.inside_groups,
        changed: false,
    };
    carry_out(doc, page, &before, &paths, &[], false)?;
    Ok(Spaced { changed: *doc != before, ..out })
}

/// The space between shapes the page holds, in drawing units: `AvenueSizeX` and `AvenueSizeY`, or the root style's where it holds none.
pub fn spacing_of(doc: &Document, page: u32) -> Result<(f64, f64), Problem> {
    Ok(current(doc, page)?.avenue)
}

/// Spacing Options: writes `AvenueSizeX` and/or `AvenueSizeY` (drawing units, more than 0). → whether a cell changed.
pub fn set_spacing(doc: &mut Document, page: u32, horizontal: Option<f64>, vertical: Option<f64>) -> Result<bool, Problem> {
    let have = current(doc, page)?.avenue;
    let sheet = SheetRef::Page(page);
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    for (name, wanted, held) in [("AvenueSizeX", horizontal, have.0), ("AvenueSizeY", vertical, have.1)] {
        let Some(v) = wanted else { continue };
        if !(v.is_finite() && v > 0.0) {
            return Err(Problem::bad("a space between shapes must be a number more than 0"));
        }
        checked(name, v)?;
        if (v - held).abs() > 1.0e-9 {
            writes.push((sheet.clone(), CellAddr::direct(name), CellEdit::Value(Value::from_text(&number_text(v)))));
        }
    }
    if writes.is_empty() {
        return Ok(false);
    }
    write_cells(doc, writes)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn the_gaps_between_three_columns_are_made_equal_and_the_first_stays() {
        // Boxes 2 wide at 0..2, 3..5, 9..11 with a gap of 1 wanted: the second goes from a gap of 1 to 1 (stays), the third from 4 to 1 (goes 3 left).
        let (d, n) = alone(&[(0.0, 2.0), (3.0, 5.0), (9.0, 11.0)], 1.0);
        assert_eq!((d, n), (vec![0.0, 0.0, -3.0], 3));
    }

    #[test]
    fn shapes_that_overlap_along_the_axis_are_one_column_and_keep_their_places_in_it() {
        // Two overlapping boxes (0..4 and 1..3) are one group of span 0..4; the one at 6..8 is put 1 after it, at 5..7: a move of -1. The first group's boxes do not move.
        let (d, n) = alone(&[(0.0, 4.0), (1.0, 3.0), (6.0, 8.0)], 1.0);
        assert_eq!((d, n), (vec![0.0, 0.0, -1.0], 2));
    }

    #[test]
    fn boxes_that_only_touch_are_two_columns() {
        let (d, n) = alone(&[(0.0, 2.0), (2.0, 4.0)], 1.0);
        assert_eq!((d, n), (vec![0.0, 1.0], 2), "touching is not overlapping: the second is put a gap after the first");
    }

    #[test]
    fn the_order_the_boxes_are_given_in_does_not_matter() {
        let a = alone(&[(9.0, 11.0), (0.0, 2.0), (3.0, 5.0)], 1.0);
        assert_eq!(a, (vec![-3.0, 0.0, 0.0], 3));
    }

    #[test]
    fn one_box_and_no_box_make_no_move() {
        assert_eq!(alone(&[(3.0, 5.0)], 1.0), (vec![0.0], 1));
        assert_eq!(alone(&[], 1.0), (vec![], 0));
    }

    #[test]
    fn boxes_too_close_are_moved_apart() {
        // 0..2 and 2.2..4.2 with a gap of 1 wanted: the second goes 0.8 right.
        let (d, _) = alone(&[(0.0, 2.0), (2.2, 4.2)], 1.0);
        assert!((d[1] - 0.8).abs() < 1e-9, "{d:?}");
    }

    #[test]
    fn the_gaps_go_between_the_reaches_and_the_groups_are_made_of_the_spans() {
        // The case C: squares 1.5..2.5, 3..4 and 6..7, each with a graphic reaching 1.3125 past its right edge, a gap of 0.375. The first reach (to 3.8125) runs over the
        // second square, which still makes its own group; the second goes to 3.8125 + 0.375 = 4.1875 (+1.1875), and the third to 5.3125 + 1.1875 + 0.375 = 6.875 (+0.875).
        let spans = [(1.5, 2.5), (3.0, 4.0), (6.0, 7.0)];
        let reach = [(1.5, 3.8125), (3.0, 5.3125), (6.0, 8.3125)];
        let (d, n) = spread(&spans, &reach, 0.375, Close::Every);
        assert_eq!(n, 3);
        assert!(d[0].abs() < 1e-9 && (d[1] - 1.1875).abs() < 1e-9 && (d[2] - 0.875).abs() < 1e-9, "{d:?}");
        // A reach that starts before its span: the gap counts from the reach's first edge.
        let reach = [(1.0, 2.5), (2.5, 4.0), (5.5, 7.0)];
        let (d, _) = spread(&spans, &reach, 0.375, Close::Every);
        assert!(d[0].abs() < 1e-9 && (d[1] - 0.375).abs() < 1e-9 && (d[2] + 0.75).abs() < 1e-9, "{d:?}");
    }

    #[test]
    fn a_missing_reach_is_the_span() {
        assert_eq!(spread(&[(0.0, 2.0), (3.0, 5.0), (9.0, 11.0)], &[], 1.0, Close::Every), (vec![0.0, 0.0, -3.0], 3));
    }

    /// [`spread`] with no graphics, every gap closing: each reach is its span.
    fn alone(spans: &[(f64, f64)], gap: f64) -> (Vec<f64>, usize) {
        spread(spans, spans, gap, Close::Every)
    }

    fn near_all(have: &[f64], want: &[f64]) -> bool {
        have.len() == want.len() && have.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9)
    }

    #[test]
    fn with_nothing_selected_a_gap_up_to_four_spacings_closes_and_a_wider_one_moves_along() {
        // Unit boxes at 0..1, 1.5..2.5 and then a gap of 1.5, 1.6 or 2 after the second, at a spacing of 0.375: the second closes to 0.375 (-0.125); the third closes at 1.5 (4 x 0.375,
        // the boundary) and keeps a wider gap, moving -0.125 along with the second.
        for (third, want) in [(4.0, -1.25), (4.1, -0.125), (4.5, -0.125)] {
            let spans = [(0.0, 1.0), (1.5, 2.5), (third, third + 1.0)];
            let (d, n) = spread(&spans, &spans, 0.375, Close::UpToLine);
            assert!(n == 3 && near_all(&d, &[0.0, -0.125, want]), "third at {third}: {d:?}");
        }
        // Overlapping reaches (a graphic over the next box) grow to the spacing.
        let (d, _) = spread(&[(0.0, 1.0), (1.5, 2.5)], &[(0.0, 2.0), (1.5, 2.5)], 0.375, Close::UpToLine);
        assert!(near_all(&d, &[0.0, 0.875]), "{d:?}");
    }

    #[test]
    fn the_line_counts_a_gap_within_the_touch_tolerance_of_it_as_on_it() {
        assert!(within_line(2.0, 0.5) && within_line(2.0 + 0.5e-9, 0.5) && within_line(-3.0, 0.5));
        assert!(!within_line(2.0 + 2.0e-9, 0.5) && !within_line(2.05, 0.5) && !within_line(f64::NAN, 0.5));
        assert!(within_line(1.5, 0.375) && !within_line(1.55, 0.375));
    }

    #[test]
    fn a_marked_group_closes_however_wide_and_an_unmarked_one_keeps_its_gap_however_narrow() {
        // The squares: 1.5..2.5, 3..4, 6..7 and 7.5..8.5, the second and third marked. The second closes 0.5 to 0.375 (-0.125), the third closes its 2 to 0.375 (from 6 to 4.25,
        // -1.75), and the fourth, unmarked, keeps its 0.5 and goes as far as the third.
        let spans = [(1.5, 2.5), (3.0, 4.0), (6.0, 7.0), (7.5, 8.5)];
        let (d, n) = spread(&spans, &spans, 0.375, Close::Marked(&[false, true, true, false]));
        assert!(n == 4 && near_all(&d, &[0.0, -0.125, -1.75, -1.75]), "{d:?}");
        // The first group stays though it is marked, an unmarked one that is too close keeps its gap, and a group with one marked member closes.
        let spans = [(0.0, 1.0), (1.2, 2.2), (4.0, 5.0), (4.5, 5.5)];
        let (d, n) = spread(&spans, &spans, 0.5, Close::Marked(&[true, false, false, true]));
        assert!(n == 3 && near_all(&d, &[0.0, 0.0, -1.3, -1.3]), "{d:?}");
        // A missing mark is false.
        let (d, _) = spread(&spans, &spans, 0.5, Close::Marked(&[]));
        assert!(near_all(&d, &[0.0; 4]), "{d:?}");
    }
}
