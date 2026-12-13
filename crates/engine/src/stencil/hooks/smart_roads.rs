//! Item 9: a smart road's class (`User.RoadClass`: 0 Motorway, 1 Dual Carriageway, 2 Primary
//! Route, the default the tester saw checked, 3 Secondary Route, 4 Narrow Road/Street) sets its width (its Road Width row, `Prop.RoadW`, which its thickness reads) and its colour. The
//! menu item of a class chooses it and gives the width back to the class: a width a person typed is the road's own until a class is chosen again. The widths and colours are DiaCraft's
//! own (the reference's are not known beyond the Primary Route's 7.5 mm and a Narrow Road's 5 mm): 10, 9, 7.5, 6 and 5 mm. A smart junction reads its roads' classes from its First,
//! Second and Third Road rows, and its arms' widths follow them the same way.

use diacraft_doc::{CellAddr, Document, RowKey};

use crate::draw::Problem;
use crate::draw::actions::Handler;
use crate::draw::sheet::{Write, apply};
use crate::sheetview::Target;

/// The width a smart road of `User.RoadClass` takes (DiaCraft's own widths of the five classes).
const WIDTH: &str = "IF(User.RoadClass=0,10 mm,IF(User.RoadClass=1,9 mm,IF(User.RoadClass=2,7.5 mm,IF(User.RoadClass=3,6 mm,5 mm))))";

pub(in crate::stencil) const CLASS_0: Handler = Handler { key: "road_class.0", word: "road_class", run: class::<0> };
pub(in crate::stencil) const CLASS_1: Handler = Handler { key: "road_class.1", word: "road_class", run: class::<1> };
pub(in crate::stencil) const CLASS_2: Handler = Handler { key: "road_class.2", word: "road_class", run: class::<2> };
pub(in crate::stencil) const CLASS_3: Handler = Handler { key: "road_class.3", word: "road_class", run: class::<3> };
pub(in crate::stencil) const CLASS_4: Handler = Handler { key: "road_class.4", word: "road_class", run: class::<4> };

/// Chooses the class `N` and gives the road the class's width, in one undo step.
fn class<const N: u8>(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let write = |addr: CellAddr, text: String| Write { target: Target::Shape { id, page: Some(page), master: None }, addr, text, force: false };
    apply(
        doc,
        &[
            write(CellAddr::in_row("User", None, RowKey::name("RoadClass"), "Value"), N.to_string()),
            write(CellAddr::in_row("Property", None, RowKey::name("RoadW"), "Value"), WIDTH.to_owned()),
        ],
        true,
    )
    .map(|_| ())
}
