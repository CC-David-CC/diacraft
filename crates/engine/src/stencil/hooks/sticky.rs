//! Restore Default Color of a sticky note: the paper takes the note's own colour (`User.Color`) back, in one undo step.

use diacraft_doc::{CellAddr, Document, Owner};

use crate::draw::Problem;
use crate::draw::actions::Handler;
use crate::draw::sheet::{Write, apply};
use crate::sheetview::Target;

/// Restore Default Color.
pub(in crate::stencil) const RESTORE_COLOUR: Handler = Handler { key: "restore_default_color", word: "restore_default_color", run: restore };

fn restore(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let at = doc.find_shape(Owner::Page(page), id).ok_or_else(|| Problem::bad(format!("shape {id} is not on page {page}")))?;
    // The paper is the note's last member, the one its words stand on (an instance's members hold no name of their own: it is the master's).
    let paper = doc
        .shape(&at)
        .and_then(|shape| shape.children.iter().next_back().map(|m| m.id))
        .ok_or_else(|| Problem::bad(format!("shape {id} is not a sticky note")))?;
    let write = |member: u32, cell: &str, text: String| Write {
        target: Target::Shape { id: member, page: Some(page), master: None },
        addr: CellAddr::direct(cell),
        text,
        force: false,
    };
    apply(doc, &[write(paper, "FillForegnd", format!("Sheet.{id}!User.Color")), write(id, "FillForegnd", "User.Color".to_owned())], true).map(|_| ())
}
