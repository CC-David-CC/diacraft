//! What the rows of an Extras master's shortcut menu do, said as the shared declarations of `draw::actions` say it, and the family's own handlers. A Shape Data item runs the
//! `DOCMD` the files hold; every other effect is DiaCraft's own code (`hooks::extras`), so no formula of a file is worked out to run it. The items whose labels say what they do are read as they say (the
//! reference's effects were not seen, `/`).

use super::super::meta::ActionRow;
use super::plan::{Effect, High, Item, Straight};
use crate::draw::actions::{Behaviour, Bound, Dialog, Literal, Local};
use crate::stencil::hooks::extras::{EVEN_EXTENSIONS, STRAIGHTEN_BOW, STRAIGHTEN_WAVES};

/// The most rows a master's menu holds.
pub(super) const MAX_ITEMS: usize = 8;

const BLANK: ActionRow = ActionRow::new("", "");

/// The catalogue's rows of a menu's items, in order; the rows after the last item are blank and left out by their count.
pub(super) const fn rows(items: &[Item]) -> [ActionRow; MAX_ITEMS] {
    let mut out = [BLANK; MAX_ITEMS];
    let mut i = 0;
    while i < items.len() && i < MAX_ITEMS {
        out[i] = row(&items[i]);
        i += 1;
    }
    out
}

const fn row(item: &Item) -> ActionRow {
    let mut row = match item.effect {
        Some(Effect::ShapeData(_)) => ActionRow::new(item.row, item.menu).runs("DOCMD(1312)"),
        Some(effect) => ActionRow::new(item.row, item.menu).does(behaviour(effect)),
        None => ActionRow::new(item.row, item.menu),
    };
    if item.checked {
        row = row.checked();
    }
    if item.hidden {
        row = row.hidden();
    }
    row
}

const fn behaviour(effect: Effect) -> Behaviour {
    match effect {
        Effect::ShapeData(rows) => Behaviour::Open(Dialog::ShapeData(rows)),
        Effect::LineEnds => Behaviour::Open(Dialog::LineEnds),
        Effect::Choose { cell, value } => Behaviour::Choose { cell: Local::User(cell), value: Literal::Number(value) },
        Effect::Toggle { cell } => Behaviour::Toggle { cell: Local::User(cell) },
        Effect::Step { cell, by, low, high } => {
            let high = match high {
                High::Fixed(n) => Bound::Fixed(n),
                High::Cell(other) => Bound::Cell(Local::User(other)),
            };
            Behaviour::Step { cell: Local::User(cell), by, low, high, wrap: false }
        }
        Effect::Straighten(Straight::Bow) => Behaviour::Run(STRAIGHTEN_BOW),
        Effect::Straighten(Straight::Waves) => Behaviour::Run(STRAIGHTEN_WAVES),
        Effect::EvenExtensions => Behaviour::Run(EVEN_EXTENSIONS),
        Effect::CalloutFields => Behaviour::Open(Dialog::Own("callout_fields")),
    }
}
