//! What the engine works out for the `.odg` writer beyond the flattened shapes: the shapes whose text is hidden and the glue ids of the groups' side connection points.
//!
//! The writer reads the model's cells as they are, and the cells that matter here are most often a master's: a classifier's keyword line holds `HideText` as the master's formula
//! `NOT(Sheet.5!User.StereoType)`, and its connection rows are the master's, `X` and `Y` as formulas of the group's size. The engine evaluates them for each shape ([`LookReader`], the renderer's
//! own reading) and hands the writer only the answers (`diacraft_odg::WriteOptions::hidden_text` and `group_sides`).
//!
//! * **Hidden text**: a shape that holds words (its own, or its master's) whose `HideText` works out to a number that is not 0.
//! * **A group's side ids**: an upright, unflipped group whose connection rows 0 to 3 are the middles of its four sides, one on each, in another order than DiaCraft's own
//!   basic shapes (top, left, bottom, right). LibreOffice numbers the four standard points of a group 0 top, 1 right, 2 bottom, 3 left, so the id a connector end names for row *r* is
//!   the side row *r* is on, and not the fixed map of the row's number. The ids of the four rows, in the order of the rows, are what [`sides_of_rows`] gives.
//!
//! Every shape visited and every cell worked out is a step of the flattening's own [`Work`].

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Master, Owner, RowKey, Shape, ShapeRef, SheetRef};

use super::{DrawReader, Flattener, LookReader, MAX_SHAPE_DEPTH, PageBasis, Work};

/// The two answers of a walk of the drawing.
#[derive(Default)]
pub(super) struct Walked {
    /// The shapes whose text is hidden, by the `ID` of the page and of the shape.
    pub hidden: HashSet<(u32, u32)>,
    /// The glue ids of the four first rows of each group that has them in an order of its own, by the `ID` of the page and of the group.
    pub sides: HashMap<(u32, u32), [u32; 4]>,
}

/// How far a row's share of its side may be from where a side's middle is.
const TOLERANCE: f64 = 1e-6;

/// The standard glue id LibreOffice gives the point at the shares (`x`, `y`) of a box whose bottom left corner is (0, 0): 0 the middle of the top, 1 of the right, 2 of the bottom, 3 of the left.
/// `None` for a point that is none of the four middles.
fn side_id(x: f64, y: f64) -> Option<u32> {
    let near = |a: f64, b: f64| (a - b).abs() <= TOLERANCE;
    if near(x, 0.5) && near(y, 1.0) {
        Some(0)
    } else if near(x, 1.0) && near(y, 0.5) {
        Some(1)
    } else if near(x, 0.5) && near(y, 0.0) {
        Some(2)
    } else if near(x, 0.0) && near(y, 0.5) {
        Some(3)
    } else {
        None
    }
}

/// The glue ids of the first four rows of a box of `size` (width, height) whose rows are at `rows` (the `X` and `Y` of rows 0 to 3, in order), when they are the four side middles, one each, in
/// another order than the fixed map (row 0 top, 1 left, 2 bottom, 3 right) gives: id *i* is the side row *i* is on. `None` for rows that are not a permutation of the four sides, for a box
/// with no size, and for the order DiaCraft's basic shapes have, which the fixed map numbers rightly.
fn sides_of_rows(size: (f64, f64), rows: [(f64, f64); 4]) -> Option<[u32; 4]> {
    let (w, h) = size;
    if !(w.is_finite() && h.is_finite()) || w <= 0.0 || h <= 0.0 {
        return None;
    }
    let mut ids = [0u32; 4];
    let mut seen = [false; 4];
    for (slot, (x, y)) in ids.iter_mut().zip(rows) {
        let id = side_id(x / w, y / h)?;
        let taken = seen.get_mut(id as usize)?;
        if *taken {
            return None;
        }
        *taken = true;
        *slot = id;
    }
    (ids != [0, 3, 2, 1]).then_some(ids)
}

/// Walks every page of `doc`, at every depth.
pub(super) fn walk<'d, 'c>(
    doc: &'d Document,
    (look, draw, masters): (&LookReader<'d, 'c>, &DrawReader<'d>, &HashMap<u32, &'d Arc<Master>>),
    work: &mut Work,
) -> Result<Walked, String> {
    let mut out = Walked::default();
    let (glued, styles, names) = (HashSet::new(), HashMap::new(), HashMap::new());
    for page in &doc.pages {
        let one = Flattener {
            look,
            draw,
            page: page.id,
            pos: 0,
            glued: &glued,
            masters,
            styles: &styles,
            theme: None,
            themed_page: false,
            group_names: &names,
            page_held: PageBasis::Model,
            from_vsdx: false,
            members: None,
        };
        let mut stack: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
        for (pos, shape) in page.shapes.iter().enumerate().rev() {
            stack.push((ShapeRef::top(Owner::Page(page.id), u32::try_from(pos).map_err(|_| "a page has too many shapes".to_owned())?), shape));
        }
        while let Some((at, shape)) = stack.pop() {
            work.tick(1)?;
            // (A deleted-member marker is no shape: it hides no text and glues nothing.)
            if at.path.len() > MAX_SHAPE_DEPTH || shape.del {
                continue;
            }
            let own = SheetRef::Shape(at.clone());
            // Words of its own or its master's: a shape that has neither has no text to hide, and costs no more than its step.
            if (shape.text.is_some() || shape.master.is_some() || shape.master_shape.is_some()) && one.num(&own, "HideText", work)? != 0.0 {
                out.hidden.try_reserve(1).map_err(|_| "there is not enough memory to save the hidden texts".to_owned())?;
                out.hidden.insert((page.id, shape.id));
            }
            if shape.has_members() {
                if let Some(sides) = one.group_sides(&own, work)? {
                    out.sides.try_reserve(1).map_err(|_| "there is not enough memory to save the groups' glue points".to_owned())?;
                    out.sides.insert((page.id, shape.id), sides);
                }
                for (place, member) in shape.children.iter().enumerate().rev() {
                    stack.push((at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?), member));
                }
            }
        }
    }
    Ok(out)
}

impl Flattener<'_, '_, '_> {
    /// The glue ids of the group at `at`'s first four connection rows ([`sides_of_rows`]), worked out as the group has them (its own rows, or its master's, at the group's size). `None` for a
    /// group that is turned or flipped (LibreOffice numbers its standard points on the box it draws on the page, which is another question), one with fewer than four rows (a row that is not there
    /// works out to no number), and one whose rows are not the four side middles in an order of their own.
    fn group_sides(&self, at: &SheetRef, work: &mut Work) -> Result<Option<[u32; 4]>, String> {
        let upright = self.num(at, "Angle", work)? == 0.0 && self.num(at, "FlipX", work)? == 0.0 && self.num(at, "FlipY", work)? == 0.0;
        if !upright {
            return Ok(None);
        }
        let (width, height) = (self.num(at, "Width", work)?, self.num(at, "Height", work)?);
        let mut rows = [(0.0, 0.0); 4];
        for (ix, row) in (0u32..).zip(rows.iter_mut()) {
            let cell = |name: &str, work: &mut Work| -> Result<f64, String> {
                work.tick(1)?;
                Ok(self.look.num(at, &CellAddr::in_row("Connection", None, RowKey::Ix(ix), name), f64::NAN))
            };
            *row = (cell("X", work)?, cell("Y", work)?);
        }
        Ok(sides_of_rows((width, height), rows))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reference order of a class's four points: the middles of the left, right, bottom and top.
    const CLASS_ROWS: [(f64, f64); 4] = [(0.0, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0)];

    fn scaled(rows: [(f64, f64); 4], (w, h): (f64, f64)) -> [(f64, f64); 4] {
        rows.map(|(x, y)| (x * w, y * h))
    }

    #[test]
    fn a_class_with_its_points_left_right_bottom_top_names_the_sides_left_right_bottom_top() {
        // LibreOffice: 0 top, 1 right, 2 bottom, 3 left.
        assert_eq!(sides_of_rows((2.5, 1.0), scaled(CLASS_ROWS, (2.5, 1.0))), Some([3, 1, 2, 0]));
    }

    #[test]
    fn the_order_of_the_basic_shapes_needs_no_ids_of_its_own() {
        let basic = [(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)];
        assert_eq!(sides_of_rows((3.0, 2.0), scaled(basic, (3.0, 2.0))), None);
    }

    #[test]
    fn rows_that_are_not_the_four_side_middles_once_each_name_nothing() {
        let twice = [(0.0, 0.5), (0.0, 0.5), (0.5, 0.0), (0.5, 1.0)];
        assert_eq!(sides_of_rows((1.0, 1.0), twice), None);
        let corner = [(0.0, 0.0), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0)];
        assert_eq!(sides_of_rows((1.0, 1.0), corner), None);
        assert_eq!(sides_of_rows((0.0, 1.0), CLASS_ROWS), None);
        assert_eq!(sides_of_rows((f64::NAN, 1.0), CLASS_ROWS), None);
        let nan = [(f64::NAN, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0)];
        assert_eq!(sides_of_rows((1.0, 1.0), nan), None);
    }
}
