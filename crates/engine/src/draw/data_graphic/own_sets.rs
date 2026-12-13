//! Icon set 1 to 4: the four icon sets of the reference that the Icon Sets stencil does not hold, drawn here. A
//! measurement of 2026-12-11 read their number of rules (three, two, five and two) and these colours: Icon set 1 red, green and yellow, the third a rectangle; Icon set 2 blue first; Icon
//! set 3 all five green; Icon set 4 red and green.
//!
//! * Our rule where the reading says nothing. A set is a group the size of the stencil's icons, 6 mm, that holds its icons one over another and shows the one its Display Icon
//!   row names, as the stencil's sets do, and none at 0. The marks that were not read are ours: Icon set 1 a circle and a triangle before its rectangle; Icon set 2 a triangle that points up
//!   and a red one that points down, whose colour was not read either; Icon set 3 a circle, a triangle, a diamond, a square and a star; Icon set 4 a cross and a tick.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Shape, SheetRef, Value};

use super::build::{Graphic, Part, Stand, UNITS_PER_INCH, group, member, put, user_formula};
use super::icon_set::row_cell;
use crate::draw::decor::Ink;
use crate::draw::{Problem, page_mut, units_per_inch, write_cells};
use crate::stencil::number_text;

/// The side of an icon in units of 1/96 inch: 6 mm, as the stencil's icons.
const SIDE: f64 = 6.0 / 25.4 * UNITS_PER_INCH;
/// The room a picture of an icon leaves round it, in units.
const MARGIN: f64 = 6.0;
/// The `User` row of the group that holds the number of the icon shown, which its Display Icon row names.
const SHOWN_ROW: &str = "Icon";
/// The Shape Data row of a set that says which icon shows, as on the stencil's sets.
pub(super) const DISPLAY_ROW: &str = "DisplayIcon";

/// The cell of a Display Icon row that holds the number `number`.
fn icon_cell(number: usize) -> Cell {
    Cell::constant(Value::from_text(&number.to_string())).with_unit("STR")
}

/// A colour: the formula of a cell that holds it, and its value.
type Colour = (&'static str, &'static str);

const GREEN: Colour = ("RGB(0,153,68)", "#009944");
const YELLOW: Colour = ("RGB(240,196,0)", "#f0c400");
const RED: Colour = ("RGB(204,32,39)", "#cc2027");
const BLUE: Colour = ("RGB(0,102,204)", "#0066cc");

/// What an icon draws: a circle, or a closed outline through points given as shares of the box from its left and top.
enum Figure {
    Circle,
    Outline(&'static [(f64, f64)]),
}

const UP: Figure = Figure::Outline(&[(0.5, 0.05), (0.95, 0.9), (0.05, 0.9)]);
const DOWN: Figure = Figure::Outline(&[(0.05, 0.1), (0.95, 0.1), (0.5, 0.95)]);
const SQUARE: Figure = Figure::Outline(&[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)]);
const RECTANGLE: Figure = Figure::Outline(&[(0.02, 0.22), (0.98, 0.22), (0.98, 0.78), (0.02, 0.78)]);
const DIAMOND: Figure = Figure::Outline(&[(0.5, 0.02), (0.98, 0.5), (0.5, 0.98), (0.02, 0.5)]);
const STAR: Figure = Figure::Outline(&[
    (0.5, 0.05),
    (0.6176, 0.3682),
    (0.9565, 0.3817),
    (0.6902, 0.5918),
    (0.7821, 0.9183),
    (0.5, 0.73),
    (0.2179, 0.9183),
    (0.3098, 0.5918),
    (0.0435, 0.3817),
    (0.3824, 0.3682),
]);
const TICK: Figure = Figure::Outline(&[(0.05, 0.55), (0.22, 0.38), (0.4, 0.56), (0.8, 0.12), (0.97, 0.29), (0.4, 0.9)]);
const CROSS: Figure = Figure::Outline(&[
    (0.2, 0.05),
    (0.5, 0.35),
    (0.8, 0.05),
    (0.95, 0.2),
    (0.65, 0.5),
    (0.95, 0.8),
    (0.8, 0.95),
    (0.5, 0.65),
    (0.2, 0.95),
    (0.05, 0.8),
    (0.35, 0.5),
    (0.05, 0.2),
]);

/// A set drawn here: its name and its icons, the first shown by rule 1.
pub(super) struct OwnSet {
    pub style: &'static str,
    icons: &'static [(Colour, Figure)],
}

static SETS: [OwnSet; 4] = [
    OwnSet { style: "Icon set 1", icons: &[(RED, Figure::Circle), (GREEN, UP), (YELLOW, RECTANGLE)] },
    OwnSet { style: "Icon set 2", icons: &[(BLUE, UP), (RED, DOWN)] },
    OwnSet { style: "Icon set 3", icons: &[(GREEN, Figure::Circle), (GREEN, UP), (GREEN, DIAMOND), (GREEN, SQUARE), (GREEN, STAR)] },
    OwnSet { style: "Icon set 4", icons: &[(RED, CROSS), (GREEN, TICK)] },
];

/// The set drawn here that is called `style`.
pub(super) fn find(style: &str) -> Option<&'static OwnSet> {
    SETS.iter().find(|set| set.style == style)
}

/// The width and height of an icon in the drawing units of a page, `k` of them to a paper inch.
pub(super) fn size(k: f64) -> (f64, f64) {
    let side = SIDE / UNITS_PER_INCH * k;
    (side, side)
}

impl OwnSet {
    /// The group `id` that draws the set, showing no icon yet, standing as `stand` says.
    pub fn instance(&self, id: u32, k: f64, stand: &Stand) -> Result<Shape, Problem> {
        let size = size(k);
        let graphic = Graphic { id, field: (SIDE, SIDE), size };
        let shown = format!("Sheet.{id}!User.{SHOWN_ROW}");
        let members = self
            .icons
            .iter()
            .zip(1_u32..)
            .map(|(((formula, value), figure), n)| {
                let part = Part::new(format!("icon{n}"), (0.0, 0.0, SIDE, SIDE)).fill(Ink::Teal);
                let part = match figure {
                    Figure::Circle => part.circle(),
                    Figure::Outline(points) => part.closed(&points.iter().map(|(x, y)| (x * SIDE, y * SIDE)).collect::<Vec<_>>()),
                };
                // Drawn where the group shows this icon, which is none yet.
                let mut shape = member(id.saturating_add(n), &part.hidden_when(format!("{shown}<>{n}"), true), graphic);
                put(Arc::make_mut(&mut shape.sheet), "FillForegnd", Cell::with_formula(formula, Some(Value::from_text(value))));
                shape
            })
            .collect();
        let number = format!("LOOKUP(Prop.{DISPLAY_ROW},\"0;1;2;3;4;5\")");
        let mut shape = group(id, members, size, stand, vec![user_formula(SHOWN_ROW, number, 0.0)]);
        shape.counted_sheet().set_cell(&row_cell(DISPLAY_ROW), icon_cell(0))?;
        Ok(shape)
    }
}

/// A page that holds icon `number` of the set `style` alone, in its middle: what a picture of the icon is made from. `None` for a set of the stencil, which the stencil draws, and for no
/// set.
pub fn own_icon_page(style: &str, number: usize) -> Option<Document> {
    let set = find(style)?;
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page()?.id;
    let side = (SIDE + 2.0 * MARGIN) / UNITS_PER_INCH;
    let inches = || CellEdit::Cell(Cell::constant(Value::from_text(&number_text(side))).with_unit("IN"));
    write_cells(
        &mut doc,
        vec![(SheetRef::Page(page), CellAddr::direct("PageWidth"), inches()), (SheetRef::Page(page), CellAddr::direct("PageHeight"), inches())],
    )
    .ok()?;
    let k = units_per_inch(&doc, page);
    let mut shape = set.instance(1, k, &Stand::At(side * 0.5, side * 0.5)).ok()?;
    shape.counted_sheet().set_cell(&row_cell(DISPLAY_ROW), icon_cell(number)).ok()?;
    let before = doc.clone();
    page_mut(&mut doc, page)?.push_shape(Arc::new(shape));
    crate::draw::settle::settle(&mut doc, &before, page, &[1], &[]).ok()?;
    Some(doc)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::draw::data_graphic::definition::{ItemType, rule_rows};

    #[test]
    fn each_set_drawn_here_has_an_icon_for_each_of_its_rules_inside_its_box() {
        for set in &SETS {
            assert!(ItemType::IconSet.styles().contains(&set.style), "{}", set.style);
            assert_eq!(set.icons.len(), rule_rows(set.style), "{}", set.style);
            for (_, figure) in set.icons {
                if let Figure::Outline(points) = figure {
                    assert!(points.iter().all(|(x, y)| (0.0..=1.0).contains(x) && (0.0..=1.0).contains(y)), "{}", set.style);
                }
            }
        }
        assert!(find("Boxes").is_none());
    }

    #[test]
    fn a_picture_of_an_icon_is_a_page_with_the_icon_on_it() {
        let doc = own_icon_page("Icon set 3", 5).unwrap();
        assert_eq!(doc.first_foreground_page().map(|p| p.shapes.len()), Some(1));
        assert!(own_icon_page("Faces", 1).is_none());
    }
}
