//! The Extras family's own menu handlers: Straighten and Even Extensions. The rows that run them are the family's (`family_extras::effects`).

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, RowKey, SheetRef, Value};

use crate::draw::actions::Handler;
use crate::draw::{Problem, require_shape, settle, write_cells};

pub(in crate::stencil) const STRAIGHTEN_BOW: Handler = Handler { key: "straighten.bow", word: "straighten", run: straighten_bow };
pub(in crate::stencil) const STRAIGHTEN_WAVES: Handler = Handler { key: "straighten.waves", word: "straighten", run: straighten_waves };
pub(in crate::stencil) const EVEN_EXTENSIONS: Handler = Handler { key: "even_extensions", word: "even_extensions", run: even_extensions };

/// Puts the `y` of the handles `handles` of shape `id` back on the line (0), in one edit: refused where a `GUARD` protects one.
fn lay_flat(doc: &mut Document, page: u32, id: u32, handles: &[&str]) -> Result<(), Problem> {
    let before = doc.clone();
    let sheet = SheetRef::Shape(require_shape(doc, page, id)?);
    let writes = handles
        .iter()
        .map(|handle| {
            let address = CellAddr::in_row("Control", None, RowKey::name(handle), "Y");
            (sheet.clone(), address, CellEdit::Cell(Cell::constant(Value::from_text("0")).with_unit("IN")))
        })
        .collect();
    write_cells(doc, writes)?;
    settle(doc, &before, page, &[id], &[])
}

fn straighten_bow(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    lay_flat(doc, page, id, &["Bow"])
}

fn straighten_waves(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    lay_flat(doc, page, id, &["First", "Second"])
}

/// The dimension's right extension line starts as high as its left one does, on the measured line.
fn even_extensions(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    lay_flat(doc, page, id, &["Extension"])
}
