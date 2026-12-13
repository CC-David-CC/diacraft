//! A linear or axial `draw:gradient` read from an `.odg` is drawn as LibreOffice draws it (the owner's ruling of 2026-12-08)
//! **while the fill cells are the stand-in the reader made of it**: its bands are square to the angle on the page, which the cells cannot say on a box
//! that is not square, where DiaCraft lays a gradient out in the unit square. The reader keeps the file's value
//! beside the cells with their stamp, so an edit of the cells brings the gradient to the unit square, as the cells say it. A
//! gradient of DiaCraft's own read back with its data holds no such value (the data gives the cells), and one whose data was lost is the stand-in of
//! the definition wrote, which this draws as the same picture. Gradients of every other format are laid out in the unit square.

use diacraft_doc::{MAX_STYLE_STEPS, Sheet, SheetRef, fill_style_stamp, held_fill_attr};

use crate::read::Cx;

/// Whether `sheet` sets any cell or row of its own that says a fill's gradient.
fn sets_gradient(sheet: &Sheet) -> bool {
    diacraft_doc::FILL_STYLE_CELLS.iter().any(|name| sheet.cell(name).is_some())
        || sheet.sections.iter().any(|s| diacraft_doc::FILL_STYLE_SECTIONS.contains(&s.name.as_str()))
}

/// Whether the linear fill gradient of the shape at `at` is the stand-in of an `.odg`'s definition, unchanged since it was read: the shape's own held
/// value names the definition, or the fill style that gives the cells does, and its stamp is that of the cells now.
pub(crate) fn of_the_file(cx: &Cx<'_, '_>, at: &SheetRef) -> bool {
    let SheetRef::Shape(shape) = at else {
        return false;
    };
    let Some(shape) = cx.res.shape(shape) else {
        return false;
    };
    let mut held = shape.ext.get().map_or(&[][..], |e| e.odf.held.as_slice());
    let mut sheet: &Sheet = &shape.sheet;
    // A master's cells come between the shape's own and its styles': an `.odg` has no masters, so a shape that has one is not the reader's.
    let has_master = shape.master.is_some() || shape.master_shape.is_some();
    for _ in 0..=MAX_STYLE_STEPS {
        if let Some((value, _)) = held_fill_attr(held, "fill-gradient-name") {
            return value.stamp == Some(fill_style_stamp(sheet));
        }
        // The file may say `draw:fill="gradient"` here and take the name from the style above (a held value with no name, current while the cells are
        // as read). Otherwise a sheet that sets the gradient itself decides it, and its cells are not the file's gradient.
        let kind_only = held_fill_attr(held, "fill").is_some_and(|(value, fill)| fill == "gradient" && value.stamp == Some(fill_style_stamp(sheet)));
        if has_master || (!kind_only && sets_gradient(sheet)) {
            return false;
        }
        let Some(style) = sheet.links.fill.and_then(|id| cx.res.style(id)) else {
            return false;
        };
        held = style.ext.get().map_or(&[][..], |e| e.odf.held.as_slice());
        sheet = &style.sheet;
    }
    false
}
