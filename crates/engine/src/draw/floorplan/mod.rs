//! **Floor plans** (0.2.6): what the walls, doors, windows, openings, wall fixtures, spaces and dimensions of the Building Plan stencils do beyond their
//! drawing and their data (items 1 to 5).
//! Each is DiaCraft's own way of doing what the specs describe, written in the cells of the shapes, so
//! that a file holds what the window shows and one edit is one undo step.
//!
//! * **Walls join and clean up.** After every edit that changes a wall, a door, a window, an opening or a wall fixture of a page ([`follow`]), the
//!   outlines of the page's walls are worked out again ([`walls`]): each wall's band is its box (its length by its thickness, across its line by `LocPinY`), stretched at an end
//!   that lies in another wall's band to that band's far side; the bands are united by `craft-pathops`, and each wall draws the part of the union's outline that lies on its own band,
//!   so that no line of one wall crosses another at a corner, a T or a crossing, and the line two walls share is drawn once. A wall that meets no other and holds no opening keeps the
//!   master's drawing. The 76 bookkeeping rows the reference's walls carry are not copied: the joint is worked out from where the walls are.
//! * **The length while selected** is the window's size readouts: the status bar's width and the Size & Position pane's length of a one-dimensional
//!   shape are the wall's length, and follow a drag. No figure is added to the wall.
//! * **Flip Wall on Reference Line** mirrors the band across the wall's line (the line between its ends): `LocPinY` becomes the height less what it was.
//!   A wall centred on its line, as every wall is when it is dropped, is drawn the same after it; the item changes nothing there and is no undo step.
//! * **A door, a window or an opening dropped or moved onto a wall sits in it** ([`hosted`]): its `PinX`, `PinY` and `Angle` are formulas of
//!   the wall's ends, its distance along the wall and the middle of the wall's band, and its `Height` is the wall's (`Sheet.<id>!Height`): it turns to the wall, takes its thickness and
//!   moves with it. The wall's outline is open across the opening's width (leaves out the band's sides there and closes them at its two edges). One moved off every wall
//!   lets go: its cells keep the values they hold. Reverse Left/Right and Reverse In/Out Opening are the masters' own.
//! * **A wall fixture dropped or moved onto a wall** is held the same way to the side of the band it was dropped on, turned to the wall (half a turn more on the
//!   right-hand side, looking from the wall's begin to its end), with its height its own.
//! * **A wall that goes** leaves what it held where it was: the cells that read it keep the values they hold (`remap::freeze_refs`).
//! * **Auto Size** gives a space or a slab the outline of the room the walls round it close: the hole of the walls' united bands that holds the
//!   space's pin. Where the walls close no room round it, it is left as it is (no undo step).
//! * The space's and the slab's menu, our reading: **Union, Subtract and Intersect** work on the space and every other shape of its kind (spaces with spaces, slabs
//!   with slabs) on the page whose outline overlaps it, with `craft-pathops`: Union gives the space the outline of all and deletes the others, Subtract takes their area out of it
//!   and Intersect keeps what they all cover; the others are kept by the last two. The space keeps its data and its master. With nothing overlapping it, the item changes nothing.
//! * Item 5: **Add a Dimension** on a wall drops the Controller dimension of the wall's stencil beside it, its ends formulas of the wall's ends a little out
//!   from the band, so that it follows the wall, and its text a field of its own length.
//! * **Typing a length into such a dimension** (a number and a unit, `4 m`, `3500 mm`, `12 ft`; a bare number is in the page's drawing unit) gives the wall that
//!   length, its begin kept; the dimension follows and shows it. Other text is kept as the dimension's text.

mod dims;
mod hosted;
mod kinds;
mod spaces;
mod walls;

#[cfg(test)]
mod tests;

use diacraft_doc::Document;

pub(crate) use dims::typed_length;
pub(crate) use hosted::arrive;
pub(crate) use kinds::Kind;

use super::Problem;
use crate::draw::actions::Handler;

/// Flip Wall on Reference Line.
pub(crate) const FLIP_WALL: Handler = Handler { key: "flip_wall", word: "flip_wall", run: walls::flip_on_reference_line };
/// Add a Dimension.
pub(crate) const ADD_DIMENSION: Handler = Handler { key: "add_dimension", word: "add_dimension", run: dims::add_dimension };
/// Auto Size.
pub(crate) const AUTO_SIZE: Handler = Handler { key: "auto_size", word: "auto_size", run: spaces::auto_size };
/// Union.
pub(crate) const UNION: Handler = Handler { key: "union", word: "union", run: spaces::union };
/// Subtract.
pub(crate) const SUBTRACT: Handler = Handler { key: "subtract", word: "subtract", run: spaces::subtract };
/// Intersect.
pub(crate) const INTERSECT: Handler = Handler { key: "intersect", word: "intersect", run: spaces::intersect };

/// After an edit (`Session::edit_if`, beside the design pages' [`super::decor::follow_pages`]): the walls of each page where the edit changed a wall or a shape a wall holds are
/// drawn again, and a shape held by a wall that went lets go. `before` is the drawing as the edit found it. A drawing with no floor-plan master costs
/// one look at its masters.
pub(crate) fn follow(after: &mut Document, before: &Document) -> Result<(), Problem> {
    let masters = kinds::masters_of(after);
    if masters.is_empty() {
        return Ok(());
    }
    let pages: Vec<u32> = after.pages.iter().map(|p| p.id).collect();
    for page in pages {
        if kinds::page_changed(after, before, page, &masters) {
            hosted::let_go_of_gone(after, page, &masters)?;
            walls::redraw(after, page, &masters)?;
            dims::refresh(after, page, &masters)?;
        }
    }
    Ok(())
}
