//! The effects of DiaCraft's own that a built-in master declares for the rows of its shortcut menu, and the dialog it asks for when a person drops it (
//! ours). The declarations are application code: no file names one, and no formula of a file is worked out or run to choose one.

use diacraft_doc::{CellAddr, Document, Resolver, RowKey, SheetRef};

use crate::draw::worked::Worked;
use crate::draw::{Problem, require_shape};
use crate::stencil::{MasterSpec, all_masters, builtin_stencil, stencil_of_guid};

/// A cell of the shape's own `User` or `Property` section: its `Value` cell is what an effect reads and writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Local {
    /// `User.<name>`.
    User(&'static str),
    /// `Prop.<name>`.
    Prop(&'static str),
}

/// A value an effect writes: a constant of the declaration, never text from a file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Literal {
    Number(f64),
    Bool(bool),
    Text(&'static str),
}

/// The upper end of a step: a number, or the value of another local cell (read, and held to [`MAX_STEP`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Fixed(u16),
    Cell(Local),
}

/// The greatest number a step reaches, whatever a declaration or a cell asks.
pub const MAX_STEP: u16 = 1024;

/// A window dialog that a menu item, or a drop a person makes, asks for. It writes nothing: the window opens it, and a program uses the command the dialog sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    /// The card that asks for Shape Data values, for these rows; none for the rows marked Ask.
    ShapeData(&'static [&'static str]),
    /// The Format Shape pane, where the line ends are.
    LineEnds,
    /// A family's own dialog, by the name the window's table of openers knows.
    Own(&'static str),
}

/// A family's own handler for a row that changes more than one cell (a vertex added, a figure turned): application code that edits the shape in one undo step, all or nothing.
#[derive(Clone, Copy, Debug)]
pub struct Handler {
    /// The name the hooks registry and the stencil index know the handler by: its own, where two share a word.
    pub key: &'static str,
    /// The word `shape.actions` and `shape.run_action` answer for the effect.
    pub word: &'static str,
    /// Edits the shape `id` of `page` of a copy of the document: an error leaves the drawing as it was.
    pub run: fn(&mut Document, u32, u32) -> Result<(), Problem>,
}

/// A [`Handler`] whose edit makes shapes (a change of master): it is given the floor the new `ID`s must be above.
#[derive(Clone, Copy, Debug)]
pub struct Maker {
    /// The name the hooks registry and the stencil index know the handler by.
    pub key: &'static str,
    /// The word `shape.actions` and `shape.run_action` answer for the effect.
    pub word: &'static str,
    /// Edits the shape `id` of `page` of a copy of the document, any shape it makes taking an `ID` above the last argument (`Session::id_floor`): an error leaves the drawing as it was.
    pub run: fn(&mut Document, u32, u32, u32) -> Result<(), Problem>,
}

/// What a declared row does.
#[derive(Clone, Copy, Debug)]
pub enum Behaviour {
    /// `Width` and `Height` back to `User.DefaultWidth` and `User.DefaultHeight`, the pin kept.
    RestoreDefaultSize,
    /// One of a group: the rows of the menu that choose in the same cell. Writes `value`.
    Choose { cell: Local, value: Literal },
    /// A boolean cell turned over.
    Toggle { cell: Local },
    /// A whole number moved by `by`, between `low` and `high`.
    Step { cell: Local, by: i16, low: u16, high: Bound, wrap: bool },
    /// A window dialog.
    Open(Dialog),
    /// A family's own handler.
    Run(Handler),
    /// A family's own handler that makes shapes.
    Make(Maker),
}

impl Dialog {
    /// The word `shape.run_action` answers under `opens`.
    pub fn word(self) -> &'static str {
        match self {
            Dialog::ShapeData(_) => "ask_shape_data",
            Dialog::LineEnds => "line_ends",
            Dialog::Own(name) => name,
        }
    }
}

impl Behaviour {
    /// The word `shape.actions` and `shape.run_action` answer for the effect.
    pub fn word(self) -> &'static str {
        match self {
            Behaviour::RestoreDefaultSize => "restore_default_size",
            Behaviour::Choose { .. } => "choose",
            Behaviour::Toggle { .. } => "toggle",
            Behaviour::Step { .. } => "step",
            Behaviour::Open(dialog) => dialog.word(),
            Behaviour::Run(handler) => handler.word,
            Behaviour::Make(maker) => maker.word,
        }
    }
}

/// What a built-in master declares for one row of its menu.
#[derive(Clone, Copy, Debug)]
pub struct RowBehaviour {
    /// The row's name, matched in any letter case.
    pub row: &'static str,
    pub behaviour: Behaviour,
    /// The `Action` formula the master writes in the row, if any. A row that holds another formula is the file's own, and the declaration does not run.
    pub formula: Option<&'static str>,
}

/// Behaviours a test declares for a built-in master of a synthetic catalogue, on the calling thread. **Compiled only for tests**: no program declares one this way.
#[cfg(any(test, feature = "test-support"))]
pub mod testing {
    use std::cell::RefCell;
    use std::marker::PhantomData;

    use super::{Dialog, RowBehaviour};

    type Entry = (&'static str, &'static [RowBehaviour], Option<Dialog>);

    thread_local! {
        static DECLARED: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
    }

    /// Holds the declaration for as long as it lives. Not `Send`: it is the thread's.
    pub struct Declared {
        _thread: PhantomData<*const ()>,
    }

    impl Drop for Declared {
        fn drop(&mut self) {
            DECLARED.with(|d| d.borrow_mut().pop());
        }
    }

    /// Declares the rows and the drop dialog of the built-in master of the id `master` on this thread; the last declared is the first looked at.
    #[must_use]
    pub fn declare(master: &'static str, rows: &'static [RowBehaviour], on_drop: Option<Dialog>) -> Declared {
        DECLARED.with(|d| d.borrow_mut().push((master, rows, on_drop)));
        Declared { _thread: PhantomData }
    }

    pub(super) fn of(master: &str) -> Option<(&'static [RowBehaviour], Option<Dialog>)> {
        DECLARED.with(|d| d.borrow().iter().rev().find(|(m, ..)| *m == master).map(|(_, rows, dialog)| (*rows, *dialog)))
    }
}

/// The built-in master the shape `id` of `page` is an instance of, by the identity of the drawing's master (`BaseID`, else `UniqueID`): the shape's own `Master` only, so a member of a group
/// master's instance has none. `None` for any other shape.
fn builtin_of(doc: &Document, page: u32, id: u32) -> Option<&'static MasterSpec> {
    let at = require_shape(doc, page, id).ok()?;
    let master = doc.master(doc.shape(&at)?.master?)?;
    let guid = master.raw.get("BaseID").or(master.unique_id.as_deref())?;
    let stencil = builtin_stencil(stencil_of_guid(guid)?)?;
    stencil.masters().iter().find(|spec| spec.identities().iter().any(|own| own.eq_ignore_ascii_case(guid.trim())))
}

/// What the master `spec` declares: the rows of its menu that have an effect (each with the `Action` formula the master writes in the row) and the dialog of its drop. The stencil hooks
/// hold them (`stencil::hooks::declaration`).
fn declaration(spec: &MasterSpec) -> (Vec<RowBehaviour>, Option<Dialog>) {
    #[cfg(any(test, feature = "test-support"))]
    if let Some((rows, on_drop)) = testing::of(spec.id) {
        return (rows.to_vec(), on_drop);
    }
    crate::stencil::hooks::declaration(spec)
}

/// The rows a part's marker binds (ours): a shape that holds the word in its `User.DiaCraftPart` row runs these rows, whatever master it has (a plant copied to
/// another drawing, or kept in a file, stays one). The word of a file is read and never trusted: it only offers a window's card for the row the shape itself lists.
static MARKED: [(&str, &[RowBehaviour]); 1] = [(
    crate::draw::garden::PLANT_PART,
    &[RowBehaviour { row: "RepeatPlants", behaviour: Behaviour::Open(Dialog::Own(crate::draw::garden::REPEAT_PLANTS_DIALOG)), formula: None }],
)];

/// The rows the marker of the shape `id` of `page` binds: none for a shape with no marker.
fn marked_rows(doc: &Document, page: u32, id: u32) -> &'static [RowBehaviour] {
    let Ok(at) = require_shape(doc, page, id) else { return &[] };
    let sheet = SheetRef::Shape(at);
    let address = CellAddr::in_row("User", None, RowKey::name("DiaCraftPart"), "Value");
    // A row that no sheet holds resolves too, with no value cell.
    let Some(found) = Resolver::new(doc).resolve(&sheet, &address).filter(|found| found.value.cell.is_some() || found.formula.cell.is_some()) else {
        return &[];
    };
    let Some(word) = Worked::new(doc).text_of(&sheet, &address, &found) else { return &[] };
    MARKED.iter().find(|(part, _)| *part == word.trim()).map_or(&[], |(_, rows)| rows)
}

/// The declared rows of the menu of the shape `id` of `page`: those of its built-in master, and those its marker binds. A border of the Borders & Titles gallery
/// declares its Hide Footer item itself (`draw/decor/gallery.rs`): it is DiaCraft's own design and no master's instance.
pub(crate) fn declared_rows_of(doc: &Document, page: u32, id: u32) -> Vec<RowBehaviour> {
    if let Some(rows) = crate::draw::decor::declared_rows(doc, page, id) {
        return rows;
    }
    let mut rows = builtin_of(doc, page, id).map_or_else(Vec::new, |spec| declaration(spec).0);
    rows.extend_from_slice(marked_rows(doc, page, id));
    rows
}

/// The declaration of the row `row` (in any letter case) for the shape `id` of `page`.
#[cfg(test)]
pub(crate) fn declared_row_of(doc: &Document, page: u32, id: u32, row: &str) -> Option<RowBehaviour> {
    row_of(&declared_rows_of(doc, page, id), row)
}

/// The declaration among `rows` of the row `row`, in any letter case.
pub(crate) fn row_of(rows: &[RowBehaviour], row: &str) -> Option<RowBehaviour> {
    rows.iter().find(|declared| declared.row.eq_ignore_ascii_case(row)).copied()
}

/// The names of the dialogs of their own (`Dialog::Own`) that shipped masters declare, for a drop or for a row of the menu: a window holds each to an opener of its own.
pub fn own_dialog_names() -> Vec<&'static str> {
    let mut names = Vec::new();
    for spec in all_masters() {
        let (rows, on_drop) = declaration(spec);
        let by_rows = rows.iter().filter_map(|row| match row.behaviour {
            Behaviour::Open(dialog) => Some(dialog),
            _ => None,
        });
        for dialog in on_drop.into_iter().chain(by_rows) {
            if let Dialog::Own(name) = dialog
                && !names.contains(&name)
            {
                names.push(name);
            }
        }
    }
    names
}

/// The dialog the declared row `row` of the shape `id` of `page` opens, where its behaviour is one that opens a dialog: what a window asks after `shape.run_action` named it.
pub fn row_dialog(doc: &Document, page: u32, id: u32, row: &str) -> Option<Dialog> {
    match row_of(&declared_rows_of(doc, page, id), row)?.behaviour {
        Behaviour::Open(dialog) => Some(dialog),
        _ => None,
    }
}

/// The dialog the master of the shape `id` of `page` asks for when a person drops it. **Only a window asks this**, and only for a drop a person made: a command opens nothing.
pub fn drop_dialog(doc: &Document, page: u32, id: u32) -> Option<Dialog> {
    declaration(builtin_of(doc, page, id)?).1
}
