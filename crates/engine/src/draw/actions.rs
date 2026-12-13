//! A shape's shortcut menu: the rows of its `Actions` section as a menu shows them, and which of them DiaCraft runs (ours).
//!
//! **No formula of a menu row is ever worked out here, and no code is run.** An item runs a behaviour that its built-in master declares ([`own`]) when the row holds no formula
//! or the one the declaration gives. Any other item runs only when its `Action` formula, as it stands, is the one call `DOCMD(<id>)` with a whole number that
//! [`Effect::of_command_id`] has a command of ours for ("the build's own command that does what the constant names, where it has one"). Anything else, a call into an add-on or a
//! macro, a `SETF`, a sum of calls, is listed and refused in words. A row with no formula is an item whose effect is not known ([`Reason::NoCommand`]).
//!
//! **The menu.** Rows marked `Invisible` are left out. The others are ordered by `SortKey` (numbers first, compared as numbers, then text in any letter case, empty read as 0, equal keys in row
//! order), and the ones whose text starts with a percent sign go last, which the label then lacks. A row with no text shows nothing. At most [`MAX_ACTIONS`] rows are read: a shape with more is
//! refused in words.

use diacraft_doc::{Document, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_formula::{Expr, Number};
use diacraft_sort::SharedSort as _;

use super::worked::{RowView, Worked};
use super::{Problem, require_shape};

pub(crate) mod apply;
mod own;

#[cfg(test)]
pub(crate) use own::declared_row_of;
#[cfg(any(test, feature = "test-support"))]
pub use own::testing;
pub use own::{Behaviour, Bound, Dialog, Handler, Literal, Local, MAX_STEP, Maker, RowBehaviour, drop_dialog, own_dialog_names, row_dialog};
pub(crate) use own::{declared_rows_of, row_of};

/// The most `Actions` rows a shape's menu is read from.
pub const MAX_ACTIONS: usize = 256;
/// The most characters of a row's menu text and of the formula a refusal quotes.
const MAX_TEXT_CHARS: usize = 256;
/// The most bytes of an `Action` formula that is read as a call: a longer one is not one DiaCraft runs.
const MAX_FORMULA_BYTES: usize = 256;

/// What a menu item does, of the things DiaCraft has a command for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// The Shape Data window (`DOCMD(1312)`). It writes nothing: the window opens it.
    ShapeData,
    FlipVertical,
    FlipHorizontal,
    BringForward,
    BringToFront,
    SendBackward,
    SendToBack,
}

impl Effect {
    /// The effect of the application command `id`, for the ids name that DiaCraft has a command for.
    pub fn of_command_id(id: u32) -> Option<Effect> {
        Some(match id {
            1045 => Effect::BringForward,
            1046 => Effect::BringToFront,
            1047 => Effect::SendBackward,
            1048 => Effect::SendToBack,
            1057 => Effect::FlipVertical,
            1058 => Effect::FlipHorizontal,
            1312 => Effect::ShapeData,
            _ => return None,
        })
    }

    /// The word a command answers.
    pub fn word(self) -> &'static str {
        match self {
            Effect::ShapeData => "shape_data",
            Effect::FlipVertical => "flip_vertical",
            Effect::FlipHorizontal => "flip_horizontal",
            Effect::BringForward => "bring_forward",
            Effect::BringToFront => "bring_to_front",
            Effect::SendBackward => "send_backward",
            Effect::SendToBack => "send_to_back",
        }
    }
}

/// Why an item cannot be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The row has no `Action` formula: what the item does is not known.
    NoCommand,
    /// The `Disabled` cell is true.
    Disabled,
    /// The `ReadOnly` cell is true.
    ReadOnly,
    /// A `DOCMD` of an id DiaCraft has no command for.
    UnknownCommand(u32),
    /// A formula DiaCraft does not run, as it is written (cut).
    Foreign(String),
}

impl Reason {
    /// The words of a refusal and of the greyed row's tip.
    pub fn words(&self) -> String {
        match self {
            Reason::NoCommand => "what it does is not yet known: the item has no command to run".to_owned(),
            Reason::Disabled => "the item is disabled".to_owned(),
            Reason::ReadOnly => "the item is read only".to_owned(),
            Reason::UnknownCommand(id) => format!("DiaCraft has no command for the application command {id}"),
            Reason::Foreign(formula) => format!("DiaCraft does not run `{formula}`"),
        }
    }
}

/// One item of a shape's menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The row's name.
    pub row: String,
    /// The row's `Menu` text as the cell holds it, and the label the menu shows: without the percent sign that puts an item at the bottom.
    pub menu: String,
    pub label: String,
    pub at_bottom: bool,
    pub checked: bool,
    /// A separator goes above the item.
    pub begins_group: bool,
    /// What the item would do, whether or not it can be chosen now.
    pub effect: Option<Effect>,
    /// The word of the behaviour the shape's built-in master declares for the row, where it is the row's: `effect` is then `None`.
    pub own: Option<&'static str>,
    /// Why it cannot be chosen; `None` for one that can.
    pub why: Option<Reason>,
}

impl Item {
    /// Whether the item can be chosen.
    pub fn enabled(&self) -> bool {
        self.why.is_none()
    }

    /// The word of what the item would do.
    pub fn word(&self) -> Option<&'static str> {
        self.own.or_else(|| self.effect.map(Effect::word))
    }
}

/// The whole number of the one call `DOCMD(n)` that `formula` is, else `None`.
fn command_id(formula: &str) -> Option<u32> {
    if formula.len() > MAX_FORMULA_BYTES {
        return None;
    }
    let parsed = diacraft_formula::parse_with_budget(formula, 8);
    let Ok(Expr::Call(call)) = parsed.ast else { return None };
    if !call.qualifiers.is_empty() || !call.is("DOCMD") {
        return None;
    }
    // A plain whole number: a unit, a fraction or a number past a u32 is no id.
    let [Some(Expr::Number(Number::Measured { value, unit: diacraft_units::Unit::Unitless, power: None }))] = call.args.as_slice() else {
        return None;
    };
    (value.fract() == 0.0 && *value >= 0.0 && *value <= f64::from(u32::MAX)).then_some(*value as u32)
}

/// Whether the formula of a row is the one a declaration gives: as written, without the white space at its ends and one leading `=`.
fn same_formula(declared: &str, held: &str) -> bool {
    let plain = |text: &'_ str| {
        let text = text.trim();
        text.strip_prefix('=').unwrap_or(text).trim().to_owned()
    };
    declared.len() <= MAX_FORMULA_BYTES && held.len() <= MAX_FORMULA_BYTES && plain(declared) == plain(held)
}

fn cut(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).collect()
}

fn truth(row: &RowView<'_, '_>, name: &str) -> bool {
    row.number(name).is_some_and(|n| n != 0.0) || row.text(name).is_some_and(|t| t.trim().eq_ignore_ascii_case("true"))
}

/// A sort key as it is ordered: numbers first by their value (an empty key is 0), then text in any letter case.
#[derive(Clone, Debug)]
enum Key {
    Number(f64),
    Text(String),
}

fn order(a: &Key, b: &Key) -> std::cmp::Ordering {
    match (a, b) {
        (Key::Number(a), Key::Number(b)) => a.total_cmp(b),
        (Key::Number(_), Key::Text(_)) => std::cmp::Ordering::Less,
        (Key::Text(_), Key::Number(_)) => std::cmp::Ordering::Greater,
        (Key::Text(a), Key::Text(b)) => a.cmp(b),
    }
}

fn sort_key(text: &str) -> Key {
    let t = text.trim();
    if t.is_empty() {
        return Key::Number(0.0);
    }
    t.parse::<f64>().ok().filter(|n| n.is_finite()).map_or_else(|| Key::Text(cut(t).to_lowercase()), Key::Number)
}

/// Every row of the menu of the shape `at` shape `id` of `page`, invisible and unlabelled rows too, in row order, with its sort key.
fn rows(doc: &Document, page: u32, id: u32) -> Result<Vec<(bool, Key, Item)>, Problem> {
    let at = require_shape(doc, page, id)?;
    let section = SectionKey::new("Actions", None);
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at);
    let found = match res.effective_rows_within(&sheet, &section, MAX_ACTIONS) {
        None => return Ok(Vec::new()),
        Some(Err(n)) => return Err(Problem::failed(format!("the shape's Actions section has {n} rows, and at most {MAX_ACTIONS} are read"))),
        Some(Ok(rows)) => rows,
    };
    let worked = Worked::new(doc);
    let declared = own::declared_rows_of(doc, page, id);
    let mut out = Vec::with_capacity(found.len());
    for effective in &found {
        let RowKey::Name(name) = &effective.key else { continue };
        let row = worked.row(&sheet, &section, effective);
        let menu = cut(&row.text("Menu").unwrap_or_default());
        // The formula where the sheet finds it, as it is written; `No Formula` and a constant of 0 are no command (the default does nothing).
        let formula =
            row.found("Action").and_then(|r| r.formula.cell).and_then(|c| c.formula.text()).map(str::trim).filter(|f| !f.is_empty() && *f != "0");
        // The declaration is the row's where the row holds no formula of its own, or the very one the declaration gives.
        let mine = own::row_of(&declared, name).filter(|d| formula.is_none_or(|held| d.formula.is_some_and(|given| same_formula(given, held))));
        let effect = if mine.is_some() { None } else { formula.and_then(command_id).and_then(Effect::of_command_id) };
        let why = match formula {
            _ if mine.is_some() && truth(&row, "Disabled") => Some(Reason::Disabled),
            _ if mine.is_some() && truth(&row, "ReadOnly") => Some(Reason::ReadOnly),
            _ if mine.is_some() => None,
            None => Some(Reason::NoCommand),
            Some(_) if truth(&row, "Disabled") => Some(Reason::Disabled),
            Some(_) if truth(&row, "ReadOnly") => Some(Reason::ReadOnly),
            Some(text) => match (command_id(text), effect) {
                (_, Some(_)) => None,
                (Some(id), None) => Some(Reason::UnknownCommand(id)),
                (None, None) => Some(Reason::Foreign(cut(text))),
            },
        };
        let at_bottom = menu.starts_with('%');
        let label = menu.strip_prefix('%').unwrap_or(&menu).to_owned();
        let item = Item {
            row: name.to_string(),
            at_bottom,
            label,
            // A choice whose row holds no `Checked` cell is checked while its cell holds its value.
            checked: match mine.map(|d| d.behaviour) {
                Some(Behaviour::Choose { cell, value })
                    if !row.found("Checked").is_some_and(|c| c.value.cell.is_some() || c.formula.cell.is_some()) =>
                {
                    apply::holds(doc, page, id, cell, value)?
                }
                _ => truth(&row, "Checked"),
            },
            begins_group: truth(&row, "BeginGroup"),
            effect,
            own: mine.map(|d| d.behaviour.word()),
            why,
            menu,
        };
        let key = sort_key(&row.text("SortKey").unwrap_or_default());
        out.push((truth(&row, "Invisible"), key, item));
    }
    Ok(out)
}

/// The menu of shape `id` on `page`, in the order it shows: by sort key, the items that go to the bottom last. Rows that are invisible or have no text are left out.
pub fn menu(doc: &Document, page: u32, id: u32) -> Result<Vec<Item>, Problem> {
    let mut shown: Vec<(Key, Item)> = rows(doc, page, id)?
        .into_iter()
        .filter(|(invisible, _, item)| !invisible && !item.label.is_empty())
        .map(|(_, key, item)| (key, item))
        .collect();
    // Stable: equal keys keep the order of the rows.
    shown.shared_sort_by(|(a, x), (b, y)| x.at_bottom.cmp(&y.at_bottom).then_with(|| order(a, b)));
    Ok(shown.into_iter().map(|(_, item)| item).collect())
}

/// The item of the menu that names the row `row` (in any letter case): refused in words when the shape has no such row or the row is not on the menu.
pub fn item(doc: &Document, page: u32, id: u32, row: &str) -> Result<Item, Problem> {
    let found = rows(doc, page, id)?.into_iter().find(|(_, _, item)| item.row.eq_ignore_ascii_case(row));
    match found {
        Some((false, _, item)) if !item.label.is_empty() => Ok(item),
        Some(_) => Err(Problem::bad(format!("the row `{}` is not on the shape's menu", crate::error::shown(row)))),
        None => Err(Problem::bad(format!("shape {id} has no menu row `{}` (see shape.actions)", crate::error::shown(row)))),
    }
}

/// The declared row through which the shape's size goes back to the default one, and the declared rows of its menu, for the command that asks for it directly: refused in words for a shape whose
/// built-in master declares no such effect, and where the shape holds the row disabled, read only or with a formula that is not the declared one. A hidden row refuses nothing.
pub(crate) fn restoring_row(doc: &Document, page: u32, id: u32) -> Result<(&'static str, Vec<RowBehaviour>), Problem> {
    require_shape(doc, page, id)?;
    let declared = own::declared_rows_of(doc, page, id);
    let row = declared
        .iter()
        .find(|d| matches!(d.behaviour, Behaviour::RestoreDefaultSize))
        .ok_or_else(|| Problem::failed(format!("shape {id} has no default size of its stencil to go back to")))?
        .row;
    // The row as the sheet holds it, hidden or not: its own state is not overridden.
    if let Some((_, _, item)) = rows(doc, page, id)?.into_iter().find(|(_, _, item)| item.row.eq_ignore_ascii_case(row)) {
        let why = match (&item.why, item.own) {
            (Some(why), _) => Some(why.words()),
            (None, None) => Some("the row holds a command of its own".to_owned()),
            (None, Some(_)) => None,
        };
        if let Some(why) = why {
            return Err(Problem::failed(format!("Set to Default Size cannot be chosen: {why}")));
        }
    }
    Ok((row, declared))
}

#[cfg(test)]
mod catalog_tests;
#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod effect_tests;
#[cfg(test)]
mod scale_tests;
#[cfg(test)]
mod tests;
