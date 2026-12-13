//! The unit the text of a `User` or `Field` row is written with.
//!
//! **The `Value` of a `User` or a `Field` row that holds a text says `U="STR"`.** No `Type` cell in those rows says the value is a string, so the unit alone does: the program that opens the file takes
//! a text with none for a value of the wrong type, and says so once for each cell ("an element in this file contains data that is invalid or inappropriate for the expected type of data").
//! gave the unit to the cells a build makes (`diacraft_doc::string_unit`); the cells that **pass through** a writer as the drawing holds them did not have it: the `Value` of a `User` or `Field`
//! row of an `.odg` drawing, or of another drawing from no VSDX package, that says no unit.
//!
//! **Whose cells are given it** (owner, 2026-12-07): those DiaCraft made. **A text that a VSDX file holds with no unit stays so on a save into it**, whoever wrote the file, so another program's
//! cells are the same after every save. The name in `docProps/app.xml` cannot say whose a cell of that file is, since every save writes DiaCraft's own there.
//!
//! * The writers that write from the model (a drawing never saved, and the model writer: a Save As from a `.diacraft` file or an `.odg`) give the unit to every such cell of a drawing whose units
//!   are DiaCraft's to state ([`diacraft_doc::units_are_ours_to_state`]: one that came from no VSDX package, or from one that names DiaCraft, as DiaCraft's own templates do) ([`string_units`]),
//!   in `write::write_new`, and so does the engine before it writes a drawing from the model (so that the check after the save compares the file with the drawing it was written from, and the
//!   drawing becomes what the file reads as). The package of another program is written with its cells as they were read.
//! * A save into a file ([`string_units_in_file`]) gives the unit to the texts the file does not hold. A text the file holds with no unit, in a section of the same name, is the file's own
//!   wherever the drawing has put it (a shape copied or moved).
//!
//! **What is given the unit** is what [`diacraft_doc::Cell::lacks_untyped_string_unit`] says: the `Value` of a `User` or `Field` row that reads as a text (a number, an empty value, a colour and a cell
//! that says a unit already are left as they are), **and not that of a `Field` row whose `Type` says it is no string**: a date field (`Type` 5) caches a date, and the files hold `U` `DATE` and a date
//! as text in it (gives it that where a date is read from the text or the drawing's times); a text no date is read from stays as it was read, and is no string. **No other cell is touched**: a `Property` row's `Value` is typed by its `Type` (104,655 string rows of the sample files say no unit),
//! the cells of a text kind carry no unit in the files of the program that opens them (`Prop.Format`, `User.Prompt`), and a language is the tag alone. A pass
//! over every text cell would have changed the content of the files of other programs that make the trip through the model (`.diacraft` and back) by the many thousands of cells that hold no unit
//! there. The drawing the caller keeps is not changed: this makes the drawing a writer is handed, and the file holds the unit.
//!
//! **The cost** is one read-only look at each sheet of the drawing (the document's, the styles', each master's and page's and each shape's), and a copy of the sheets that need it with what is on
//! the way to them: a drawing with nothing to give is not copied, and what the copy does not change it shares.

use std::collections::HashSet;

use diacraft_doc::{Document, Sheet};

use crate::page_follow::each_shape;
use crate::plain_languages::{Place, sheet_mut};

/// What [`string_units`] made: the drawing, and how many of its sheets were given the unit on a cell.
#[derive(Debug)]
pub struct Fitted {
    /// The drawing with the unit on every `Value` of a `User` or `Field` row that holds a text.
    pub doc: Document,
    /// The sheets that held a cell without the unit, and were given it.
    pub sheets: u64,
}

/// The drawing `doc` with the `Value` of every `User` and `Field` row that holds a text saying `STR` (see the [module](self)), **when its units are DiaCraft's to state**, or `None` when every one does
/// already (the common case, which copies nothing) and for the package of another program, whose cells are written as they were read. For the writers that write from the model.
#[must_use]
pub fn string_units(doc: &Document) -> Option<Fitted> {
    if !diacraft_doc::units_are_ours_to_state(doc) {
        return None;
    }
    fit(doc, &lacking(doc), |_, _| false)
}

/// [`string_units`] **for a save into a file**: the unit goes to the texts DiaCraft made, which are those the file does not hold. `held` is the drawing the file reads as. → `None` when there is
/// no such text.
#[must_use]
pub fn string_units_in_file(doc: &Document, held: &Document) -> Option<Fitted> {
    let found = lacking(doc);
    if found.is_empty() {
        return None;
    }
    // The file's drawing is looked at only when the drawing to save holds such a text.
    let mut own: HashSet<(&str, &str)> = HashSet::new();
    each_sheet(held, |_, sheet| {
        sheet.each_unitless_text(|section, text| {
            own.insert((section, text));
        });
    });
    fit(doc, &found, |section, text| own.contains(&(section, text)))
}

/// Every sheet of the drawing (the document's, the styles', each master's and page's and each shape's), each with the way to say where it is.
fn each_sheet<'d>(doc: &'d Document, mut see: impl FnMut(&dyn Fn() -> Place, &'d Sheet)) {
    see(&|| Place::Document, &doc.sheet);
    for (at, style) in doc.styles.iter().enumerate() {
        see(&|| Place::Style(at), &style.sheet);
    }
    for (at, master) in doc.masters.iter().enumerate() {
        see(&|| Place::Master(at), &master.sheet);
        each_shape(&master.shapes, |path, shape| see(&|| Place::MasterShape(at, path.to_vec()), &shape.sheet));
    }
    for (at, page) in doc.pages.iter().enumerate() {
        see(&|| Place::Page(at), &page.sheet);
        each_shape(&page.shapes, |path, shape| see(&|| Place::PageShape(at, path.to_vec()), &shape.sheet));
    }
}

/// The places of the sheets that hold a text with no unit.
fn lacking(doc: &Document) -> Vec<(Place, &Sheet)> {
    let mut found = Vec::new();
    each_sheet(doc, |place, sheet| {
        crate::work::string_sheet();
        if sheet.lacks_untyped_string_units() {
            found.push((place(), sheet));
        }
    });
    found
}

/// The drawing with the unit on the texts of the sheets `found` that `held` does not keep as they are, or `None` when there is none.
fn fit(doc: &Document, found: &[(Place, &Sheet)], held: impl Fn(&str, &str) -> bool) -> Option<Fitted> {
    let due: Vec<&Place> = found.iter().filter(|(_, sheet)| sheet.lacks_untyped_string_units_beyond(&held)).map(|(place, _)| place).collect();
    if due.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    let mut sheets = 0u64;
    for place in due {
        // A place the walk found is there in the copy (the copy is the drawing it walked); a sheet shared by two places is given the unit at each.
        if let Some(sheet) = sheet_mut(&mut out, place)
            && sheet.fit_untyped_string_units_beyond(&held)
        {
            sheets = sheets.saturating_add(1);
            crate::work::string_sheet_fitted();
        }
    }
    Some(Fitted { doc: out, sheets })
}
