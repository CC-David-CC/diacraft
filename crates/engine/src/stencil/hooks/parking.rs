//! Item 7: parking stalls and strips lay themselves out from their stall width, length and angle. A
//! stall's size, and a strip's depth, are their data's (guarded formulas of `User.W`, `User.L` and `User.A`, which read the Stall width, Stall length and Stall angle rows), in drawing
//! units on every page; a strip is as long as a person stretches it, and holds as many whole stalls as fit (`User.StallCount`), which its text reports with its size and its stalls' size
//! (`User.Text`). Tightly Enclose ([`ENCLOSE`]) makes the strip exactly as long as its whole stalls. Hide Text, Show Text and Show Background turn the text and a filled background over.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};

use crate::draw::Problem;
use crate::draw::actions::Handler;
use crate::draw::sheet::{Write, apply};
use crate::sheetview::Target;

/// Tightly Enclose: the strip's width becomes its whole stalls' run.
pub(in crate::stencil) const ENCLOSE: Handler = Handler { key: "tightly_enclose", word: "tightly_enclose", run: enclose };

fn enclose(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let at = doc.find_shape(Owner::Page(page), id).ok_or_else(|| Problem::bad(format!("shape {id} is not on page {page}")))?;
    let me = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    let user = |name: &str| res.resolve(&me, &CellAddr::in_row("User", None, RowKey::name(name), "Value"))?.value.cell?.value.as_ref()?.number();
    let (Some(count), Some(stall), Some(lead)) = (user("StallCount"), user("PW"), user("Xo")) else {
        return Err(Problem::bad(format!("shape {id} is not a parking strip")));
    };
    let width = count.max(1.0) * stall + lead;
    if !(width.is_finite() && width > 0.0) {
        return Err(Problem::bad("the strip's stalls have no length"));
    }
    let write = Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::direct("Width"),
        text: format!("{} in", crate::stencil::number_text(width)),
        force: false,
    };
    apply(doc, &[write], true).map(|_| ())
}
