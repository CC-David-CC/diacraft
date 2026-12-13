//! Custom theme colour sets.
//!
//! **A set lives in the drawing** as two things. A **hidden master** (`Hidden` 1, `MasterType` 2, `IconUpdate` 0, `MatchByName` 0) with one shape whose
//! 18 `User` rows hold the nine colours, seven variant colours, `msvThemeInfo` 16 and `msvThemeType` 0. A **theme part** whose colour scheme is
//! numbered 65535 and names the master by its `UniqueID`: a copy of the theme part the set was made on with its colours replaced
//! (`diacraft_vsdx::custom_colour_part`), every other element kept.
//!
//! Our rule. A page that takes a set holds `ColorSchemeIndex` 65535 in the
//! formula `USE("<name>")+65281`: `USE` gives 254 and 254 + 65281 is 65535, so a program that follows the function keeps the number. DiaCraft reads a
//! bare `USE` there as 65535 too, and finds the master by the name or the braced `UniqueID` the call holds.
//!
//! Our rule, until a census says what the reference does: the variant colours are Accent 1 to Accent 6 and Dark. An edit rewrites a
//! variant colour only where the colour it follows changed.
//!
//! **What is a set**: a master with a `UniqueID` whose first shape holds all nine colour rows as `#RRGGBB`. The older masters of fourteen rows,
//! which `THEME()` reads, have no dark and light rows and are none.
//!
//! **Bounded**: a name is 1 to [`MAX_SET_NAME_CHARS`] characters with no control characters, a drawing is given at most [`MAX_CUSTOM_SETS`] sets,
//! and a part is added within the caps of the theme parts (`apply::add_theme_part`). The walks of a drawing are iterative.

use std::sync::Arc;

use diacraft_calc::Since;
use diacraft_color::Rgba;
use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, CellWrite, Document, FormulaSlot, Links, Master, Owner, RawAttrs, Row, RowKey, Section, SectionKey, Shape,
    ShapeList, ShapeRef, Sheet, SheetRef, Theme, Value, WriteOrigin,
};
use diacraft_formula::Expr;
use diacraft_vsdx::{CustomColours, custom_colour_part};

use super::apply::{Selection, add_theme_part, recalculate_page, selection_of};
use super::catalogue::by_scheme;
use crate::draw::Problem;
use crate::stencil::{prefix_key, renewed};

/// The most custom sets a drawing is given.
pub const MAX_CUSTOM_SETS: usize = 1_000;

/// The most characters of a set's name.
pub const MAX_SET_NAME_CHARS: usize = 64;

/// What the id of a custom set starts with, as `theme.list` gives it and `theme.color_set` takes it. The built-in sets' ids have no colon.
pub const CUSTOM_PREFIX: &str = "custom:";

/// The colour scheme number that says a master gives the colours.
pub const CUSTOM_SCHEME: u32 = 65_535;

/// What added to the 254 of a `USE` call makes [`CUSTOM_SCHEME`].
const OVER_USE: u32 = CUSTOM_SCHEME - 254;

/// The cell that selects the colour scheme.
pub(super) const COLOUR_CELL: &str = "ColorSchemeIndex";

/// The rows of the nine colours: dark, light, accent 1 to 6, background.
const COLOUR_ROWS: [&str; 9] = [
    "msvThemeDarkColor",
    "msvThemeLightColor",
    "msvThemeAccentColor",
    "msvThemeAccentColor2",
    "msvThemeAccentColor3",
    "msvThemeAccentColor4",
    "msvThemeAccentColor5",
    "msvThemeAccentColor6",
    "msvThemeBackgroundColor",
];

/// The rows of the seven variant colours.
const VARIANT_ROWS: [&str; 7] = [
    "msvThemeVariantColor1",
    "msvThemeVariantColor2",
    "msvThemeVariantColor3",
    "msvThemeVariantColor4",
    "msvThemeVariantColor5",
    "msvThemeVariantColor6",
    "msvThemeVariantColor7",
];

/// The master's one shape.
const SHAPE_ID: u32 = 5;

/// A custom colour set of a drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomSet {
    /// The `ID` of the set's master.
    pub master: u32,
    pub name: String,
    /// The master's `UniqueID`.
    pub guid: String,
    pub colours: CustomColours,
}

impl CustomSet {
    /// The id `theme.list` gives it: `custom:<name>`.
    pub fn id(&self) -> String {
        format!("{CUSTOM_PREFIX}{}", self.name)
    }
}

fn hex(c: Rgba) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

fn parsed(text: &str) -> Option<Rgba> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Rgba::from_hex(digits)
}

/// The nine colours the rows of the master's first shape hold, where it holds all nine.
fn colours_of(master: &Master) -> Option<CustomColours> {
    let section = master.shapes.get(0)?.sheet.section(&SectionKey::new("User", None))?;
    let mut found = [None; 9];
    for row in section.rows.iter() {
        let Some(at) = row.name.as_deref().and_then(|name| COLOUR_ROWS.iter().position(|r| *r == name)) else { continue };
        if let Some(slot) = found.get_mut(at) {
            *slot = row.cells.get("Value").and_then(|c| c.value.as_ref()).and_then(|v| parsed(v.text()));
        }
    }
    let [dark, light, a1, a2, a3, a4, a5, a6, background] = found;
    Some(CustomColours { dark: dark?, light: light?, accents: [a1?, a2?, a3?, a4?, a5?, a6?], background: background? })
}

fn set_of(master: &Master) -> Option<CustomSet> {
    let name = master.name.as_deref().or(master.name_u.as_deref())?;
    let guid = master.unique_id.as_deref()?;
    Some(CustomSet { master: master.id, name: name.to_owned(), guid: guid.to_owned(), colours: colours_of(master)? })
}

/// The custom sets of the drawing, in the order of its masters.
pub fn custom_sets(doc: &Document) -> Vec<CustomSet> {
    doc.masters.iter().filter_map(|m| set_of(m)).collect()
}

/// Whether the drawing holds a custom set.
pub fn has_custom_set(doc: &Document) -> bool {
    doc.masters.iter().any(|m| set_of(m).is_some())
}

/// The set called `name`, in any letter case.
pub fn find_custom_set(doc: &Document, name: &str) -> Option<CustomSet> {
    let wanted = name.to_lowercase();
    doc.masters.iter().filter_map(|m| set_of(m)).find(|s| s.name.to_lowercase() == wanted)
}

/// The set of master `id`.
pub(super) fn set_by_master(doc: &Document, id: u32) -> Option<CustomSet> {
    doc.masters.iter().find(|m| m.id == id).and_then(|m| set_of(m))
}

/// Why `name` cannot name a set.
pub fn check_set_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() || name.chars().count() > MAX_SET_NAME_CHARS {
        return Err(format!("the name of a set of theme colors is 1 to {MAX_SET_NAME_CHARS} characters"));
    }
    if name.chars().any(|c| c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}')) {
        return Err("the name of a set of theme colors holds no control characters".to_owned());
    }
    Ok(())
}

/// Whether a master other than `except` is called `name`, in any letter case: a set's name is what a cell finds its master by.
pub fn name_taken(doc: &Document, name: &str, except: Option<u32>) -> bool {
    let wanted = name.to_lowercase();
    doc.masters.iter().filter(|m| Some(m.id) != except).any(|m| [&m.name, &m.name_u].into_iter().flatten().any(|n| n.to_lowercase() == wanted))
}

fn refuse_past_the_most(doc: &Document) -> Result<(), Problem> {
    if custom_sets(doc).len() >= MAX_CUSTOM_SETS {
        return Err(Problem::failed(format!("a drawing holds at most {MAX_CUSTOM_SETS} sets of custom theme colors")));
    }
    Ok(())
}

fn next_master_id(doc: &Document) -> Result<u32, Problem> {
    doc.masters
        .iter()
        .map(|m| m.id)
        .max()
        .map_or(Some(1), |highest| highest.checked_add(1))
        .ok_or_else(|| Problem::failed("the drawing has no master number left"))
}

/// A `UniqueID` made from `seed` that no master of the drawing has in its first three groups.
fn free_guid(doc: &Document, seed: &str) -> String {
    let held: std::collections::HashSet<String> = doc.masters.iter().filter_map(|m| m.unique_id.as_deref()).map(prefix_key).collect();
    // At most one try for each master held, and one more.
    let tries = u64::try_from(held.len()).unwrap_or(u64::MAX).saturating_add(1);
    (1..=tries).map(|n| renewed(seed, n)).find(|g| !held.contains(&prefix_key(g))).unwrap_or_else(|| renewed(seed, 0))
}

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A `User` row of one `Value`.
fn user_row(name: &str, value: &str) -> Result<Arc<Row>, Problem> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.put_cell(&CellName::new("Value"), constant(value))?;
    Ok(Arc::new(row))
}

/// The seven variant colours of a new set: the six accents and dark.
fn variants_of(c: &CustomColours) -> [Rgba; 7] {
    let [a1, a2, a3, a4, a5, a6] = c.accents;
    [a1, a2, a3, a4, a5, a6, c.dark]
}

fn nine(c: &CustomColours) -> [Rgba; 9] {
    let [a1, a2, a3, a4, a5, a6] = c.accents;
    [c.dark, c.light, a1, a2, a3, a4, a5, a6, c.background]
}

/// The hidden master of a set.
fn master(id: u32, name: &str, guid: &str, colours: &CustomColours) -> Result<Master, Problem> {
    let mut page_sheet = Sheet::default();
    for (cell, value, unit) in [("PageWidth", "1", "IN"), ("PageHeight", "1", "IN"), ("PageScale", "1", "IN"), ("DrawingScale", "1", "IN")] {
        page_sheet.set_cell(&CellAddr::direct(cell), constant(value).with_unit(unit))?;
    }
    let mut user = Section::new("User", None);
    for (row, colour) in COLOUR_ROWS.iter().zip(nine(colours)) {
        user.append_row(user_row(row, &hex(colour))?);
    }
    for (row, colour) in VARIANT_ROWS.iter().zip(variants_of(colours)) {
        user.append_row(user_row(row, &hex(colour))?);
    }
    user.append_row(user_row("msvThemeInfo", "16")?);
    user.append_row(user_row("msvThemeType", "0")?);
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    sheet.insert_section(usize::MAX, Arc::new(user));
    let mut shape = Shape { sheet: Arc::new(sheet), ..Shape::new(SHAPE_ID) };
    shape.fit_string_units();
    let mut raw = RawAttrs::new();
    for (key, value) in [("Hidden", "1"), ("MasterType", "2"), ("IconUpdate", "0"), ("MatchByName", "0")] {
        raw.push(key, value);
    }
    Ok(Master {
        id,
        name: Some(Arc::from(name)),
        name_u: Some(Arc::from(name)),
        unique_id: Some(Arc::from(guid)),
        sheet: Arc::new(page_sheet),
        shapes: ShapeList::from_vec(vec![Arc::new(shape)]),
        raw,
        ..Master::default()
    })
}

/// Adds the master of a new set, under a name no master has. The part is made when a page takes the set ([`ensure_set_part`]).
pub fn add_set(doc: &mut Document, name: &str, colours: &CustomColours) -> Result<u32, Problem> {
    check_set_name(name).map_err(Problem::bad)?;
    if name_taken(doc, name, None) {
        return Err(Problem::failed(format!("the drawing already has a set or a master called `{}`", crate::error::shown(name))));
    }
    refuse_past_the_most(doc)?;
    let id = next_master_id(doc)?;
    let seed: String = std::iter::once(name.to_owned()).chain(nine(colours).map(hex)).collect::<Vec<_>>().join("\u{1}");
    let guid = free_guid(doc, &seed);
    doc.add_master(master(id, name, &guid, colours)?)?;
    Ok(id)
}

/// Whether a part's colour scheme is the set's: numbered 65535 with the master's `UniqueID`.
pub(super) fn stands_for(part: &Theme, guid: &str) -> bool {
    part.color_scheme_id
        .as_ref()
        .is_some_and(|i| i.scheme_enum == CUSTOM_SCHEME && i.scheme_guid.as_deref().is_some_and(|g| g.eq_ignore_ascii_case(guid)))
}

/// Whether a part is a custom set's.
pub(super) fn is_custom(part: &Theme) -> bool {
    part.color_scheme_id.as_ref().is_some_and(|i| i.scheme_enum == CUSTOM_SCHEME)
}

/// The bytes of the theme part of a page that selects `now`, to copy a set's part from: the part of the theme `ThemeIndex` names that
/// is no custom set's, the one with the page's effect and connector schemes first; else the catalogue's part of that number; else any part of it.
fn theme_bytes(doc: &Document, now: Selection) -> Option<Arc<[u8]>> {
    let number = |id: &Option<diacraft_doc::SchemeId>| id.as_ref().map_or(0, |i| i.scheme_enum);
    let of_theme = || doc.themes.iter().filter(|t| number(&t.theme_scheme_id) == now.theme);
    let plain = || of_theme().filter(|t| !is_custom(t));
    plain()
        .find(|t| number(&t.effect_scheme_id) == now.effects && number(&t.connector_scheme_id) == now.connectors)
        .or_else(|| plain().next())
        .map(|t| Arc::clone(&t.bytes))
        .or_else(|| by_scheme(now.theme).map(|t| Arc::clone(&t.bytes)))
        .or_else(|| of_theme().next().map(|t| Arc::clone(&t.bytes)))
}

fn part_bytes(base: &[u8], name: &str, guid: &str, colours: &CustomColours) -> Result<Vec<u8>, Problem> {
    custom_colour_part(base, name, guid, colours).map_err(|e| Problem::failed(e.to_string()))
}

/// Makes sure the drawing holds a part for the set, copying the theme part of a page that selects `now` when it holds none. Whether one was added.
pub(super) fn ensure_set_part(doc: &mut Document, set: &CustomSet, now: Selection) -> Result<bool, Problem> {
    if doc.themes.iter().any(|t| stands_for(t, &set.guid)) {
        return Ok(false);
    }
    let base = theme_bytes(doc, now).ok_or_else(|| Problem::failed("the drawing holds no part of the page's theme, so there is no part to copy"))?;
    let bytes = part_bytes(&base, &set.name, &set.guid, &set.colours)?;
    add_theme_part(doc, &bytes)
}

/// The formula a page that takes the set holds: by the master's name where it finds that master first and can stand in the
/// formula, else by its braced `UniqueID`.
pub(super) fn colour_formula(doc: &Document, set: &CustomSet) -> Result<String, Problem> {
    let found = doc.masters.iter().find(|m| m.id == set.master);
    let first = |name: &str| doc.masters.iter().find(|m| m.name_u.as_deref() == Some(name) || m.unique_id.as_deref() == Some(name)).map(|m| m.id);
    let by_name = found.and_then(|m| m.name_u.as_deref()).filter(|name| first(name) == Some(set.master));
    let call = match by_name {
        Some(name) => format!("USE(\"{}\")", name.replace('"', "\"\"")),
        None => format!("USE({})", set.guid),
    };
    let formula = format!("{call}+{OVER_USE}");
    if diacraft_formula::parse(&formula).ast.is_err() {
        return Err(Problem::failed("no formula can name the set's master"));
    }
    Ok(formula)
}

/// Whether the formula of a `ColorSchemeIndex` cell names the master called `name_u` or with the `UniqueID` `guid`.
fn names(cell: &Cell, name_u: Option<&str>, guid: &str) -> bool {
    let FormulaSlot::Local(f) = &cell.formula else { return false };
    let Ok(ast) = &f.ast else { return false };
    let mut stack: Vec<&Expr> = vec![ast];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(b);
                stack.push(a);
            }
            Expr::Call(c) if c.is("USE") => {
                return match c.args.first() {
                    Some(Some(Expr::Str(s) | Expr::Guid(s))) => name_u == Some(&**s) || s.eq_ignore_ascii_case(guid),
                    _ => false,
                };
            }
            Expr::Call(c) => stack.extend(c.args.iter().rev().flatten()),
            _ => {}
        }
    }
    false
}

/// Where a sheet that selects the set is.
#[derive(Clone, Debug)]
struct Use {
    sheet: SheetRef,
    cell: Cell,
}

/// Every sheet of the drawing whose `ColorSchemeIndex` names the set: the pages and their shapes, the masters and theirs, and the styles.
fn uses_of(doc: &Document, set: &CustomSet) -> Vec<Use> {
    let name_u = doc.masters.iter().find(|m| m.id == set.master).and_then(|m| m.name_u.clone());
    let mut found = Vec::new();
    let mut look = |sheet: &Sheet, at: &dyn Fn() -> SheetRef| {
        if let Some(cell) = sheet.cell(COLOUR_CELL)
            && names(cell, name_u.as_deref(), &set.guid)
        {
            found.push(Use { sheet: at(), cell: cell.clone() });
        }
    };
    let mut lists: Vec<(Owner, Vec<u32>, &ShapeList)> = Vec::new();
    for page in doc.pages.iter() {
        look(&page.sheet, &|| SheetRef::Page(page.id));
        lists.push((Owner::Page(page.id), Vec::new(), &page.shapes));
    }
    for master in doc.masters.iter().filter(|m| m.id != set.master) {
        look(&master.sheet, &|| SheetRef::Master(master.id));
        lists.push((Owner::Master(master.id), Vec::new(), &master.shapes));
    }
    for style in doc.styles.iter() {
        look(&style.sheet, &|| SheetRef::Style(style.id));
    }
    while let Some((owner, prefix, list)) = lists.pop() {
        for (at, shape) in list.iter().enumerate() {
            let mut path = prefix.clone();
            path.push(u32::try_from(at).unwrap_or(u32::MAX));
            look(&shape.sheet, &|| SheetRef::Shape(ShapeRef { owner, path: path.clone() }));
            if !shape.children.is_empty() {
                lists.push((owner, path, &shape.children));
            }
        }
    }
    found
}

/// The pages of the drawing whose sheet or shapes are among `uses`, in the order of the drawing.
fn pages_of(doc: &Document, uses: &[Use]) -> Vec<u32> {
    let on = |page: u32| {
        uses.iter().any(|u| match &u.sheet {
            SheetRef::Page(p) => *p == page,
            SheetRef::Shape(s) => s.owner == Owner::Page(page),
            _ => false,
        })
    };
    doc.pages.iter().map(|p| p.id).filter(|id| on(*id)).collect()
}

/// The set the sheet of page `page` selects, when its master is there.
pub fn set_of_page(doc: &Document, page: u32) -> Option<CustomSet> {
    if selection_of(doc, page)?.colours != CUSTOM_SCHEME {
        return None;
    }
    let cell = doc.page(page)?.sheet.cell(COLOUR_CELL)?;
    doc.masters.iter().find_map(|m| set_of(m).filter(|set| names(cell, m.name_u.as_deref(), &set.guid)))
}

/// The pages that select a custom set whose master the drawing does not hold.
pub fn pages_missing_their_set(doc: &Document) -> Vec<u32> {
    doc.pages
        .iter()
        .map(|p| p.id)
        .filter(|id| selection_of(doc, *id).is_some_and(|s| s.colours == CUSTOM_SCHEME) && set_of_page(doc, *id).is_none())
        .collect()
}

/// What an edit changes of a set: any of the nine colours, in the order dark, light, accent 1 to 6, background, and the name.
#[derive(Clone, Debug, Default)]
pub struct SetEdit {
    pub colours: [Option<Rgba>; 9],
    pub name: Option<String>,
}

/// What an edit did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edited {
    pub name: String,
    pub changed: bool,
    /// The pages that select the set and were worked out again.
    pub pages: Vec<u32>,
}

/// Rewrites the set: its master's rows and name, every part that stands for it, the formulas that name it, and the pages that select it. The master
/// keeps its `UniqueID`. Nothing changes where the edit says what the set holds. All or nothing: the caller edits a copy of the drawing.
pub fn edit_set(doc: &mut Document, set: &CustomSet, edit: &SetEdit) -> Result<Edited, Problem> {
    let name = edit.name.clone().unwrap_or_else(|| set.name.clone());
    let mut wanted = nine(&set.colours);
    for (slot, new) in wanted.iter_mut().zip(edit.colours) {
        if let Some(new) = new {
            *slot = new;
        }
    }
    let [dark, light, a1, a2, a3, a4, a5, a6, background] = wanted;
    let colours = CustomColours { dark, light, accents: [a1, a2, a3, a4, a5, a6], background };
    let renamed = name != set.name;
    if !renamed && colours == set.colours {
        return Ok(Edited { name, changed: false, pages: Vec::new() });
    }
    if renamed {
        check_set_name(&name).map_err(Problem::bad)?;
        if name_taken(doc, &name, Some(set.master)) {
            return Err(Problem::failed(format!("the drawing already has a set or a master called `{}`", crate::error::shown(&name))));
        }
    }
    let before = Since::of(doc);
    let uses = uses_of(doc, set);
    let pages = pages_of(doc, &uses);

    let at = doc.masters.iter().position(|m| m.id == set.master).ok_or_else(|| Problem::failed("the set's master is gone"))?;
    // The variant colours that follow a colour that changed.
    let (was, now) = (variants_of(&set.colours), variants_of(&colours));
    let mut rows: Vec<(&str, Rgba)> = COLOUR_ROWS.iter().copied().zip(nine(&colours)).collect();
    rows.extend(VARIANT_ROWS.iter().copied().zip(was.into_iter().zip(now)).filter(|(_, (old, new))| old != new).map(|(row, (_, new))| (row, new)));
    let section = doc
        .masters
        .get(at)
        .and_then(|m| m.shapes.get(0))
        .and_then(|s| s.sheet.section(&SectionKey::new("User", None)))
        .ok_or_else(|| Problem::failed("the set's master has no rows"))?;
    // Only a row the master has is written, and a colour that is the same keeps the text the file gave it.
    let writes: Vec<CellWrite> = rows
        .into_iter()
        .filter(|(name, colour)| {
            section
                .rows
                .iter()
                .find(|r| r.name.as_deref() == Some(*name))
                .is_some_and(|r| r.cells.get("Value").and_then(|c| c.value.as_ref()).and_then(|v| parsed(v.text())) != Some(*colour))
        })
        .map(|(name, colour)| CellWrite {
            addr: CellAddr::in_row("User", None, RowKey::name(name), "Value"),
            edit: CellEdit::Value(Value::from_text(&hex(colour))),
            origin: WriteOrigin::AutomationForce,
        })
        .collect();
    if !writes.is_empty() {
        doc.write_cells(&SheetRef::Shape(ShapeRef::top(Owner::Master(set.master), 0)), writes)?;
    }
    let held = doc.masters.get_mut(at).ok_or_else(|| Problem::failed("the set's master is gone"))?;
    let master = Arc::make_mut(held);
    let old_name_u = master.name_u.clone();
    if renamed {
        master.name = Some(Arc::from(name.as_str()));
        master.name_u = Some(Arc::from(name.as_str()));
    }

    for i in 0..doc.themes.len() {
        let Some(part) = doc.themes.get(i).filter(|t| stands_for(t, &set.guid)).cloned() else { continue };
        let bytes = part_bytes(&part.bytes, &name, &set.guid, &colours)?;
        let read = diacraft_vsdx::read_theme_part(&part.part, &bytes);
        if let Some(slot) = doc.themes.get_mut(i) {
            *slot = Arc::new(read);
        }
    }

    // The formulas that name the set by its old name name it by the new one.
    if renamed && let Some(old) = old_name_u {
        let quoted = |text: &str| format!("\"{}\"", text.replace('"', "\"\""));
        let (old, new) = (quoted(&old), quoted(&name));
        let mut writes = Vec::new();
        for u in uses {
            let FormulaSlot::Local(f) = &u.cell.formula else { continue };
            if !f.source.contains(&old) {
                continue;
            }
            let mut cell = u.cell.clone();
            cell.formula = FormulaSlot::Local(Arc::new(diacraft_formula::parse(&f.source.replace(&old, &new))));
            let write = CellWrite { addr: CellAddr::direct(COLOUR_CELL), edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce };
            writes.push((u.sheet, write));
        }
        doc.write_batch(writes)?;
    }
    for &page in &pages {
        recalculate_page(doc, &before, page)?;
    }
    Ok(Edited { name, changed: true, pages })
}

/// The name of a copy of the set called `name`: the name without a number at its end, and the least number from 2 that is free.
fn copy_name(doc: &Document, name: &str) -> String {
    let base = match name.rsplit_once(' ') {
        Some((base, number)) if !base.trim().is_empty() && !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) => base,
        _ => name,
    };
    // At most one number for each master held is taken, and one more is free.
    let last = u64::try_from(doc.masters.len()).unwrap_or(u64::MAX).saturating_add(2);
    (2..=last)
        .map(|n| {
            let tail = format!(" {n}");
            let head: String = base.chars().take(MAX_SET_NAME_CHARS.saturating_sub(tail.chars().count())).collect();
            format!("{head}{tail}")
        })
        .find(|candidate| !name_taken(doc, candidate, None))
        .unwrap_or_else(|| name.to_owned())
}

/// A copy of the set: a master with every row of it, a new name and a new `UniqueID`, and a part of its own. No page changes. → the copy's name.
pub fn duplicate_set(doc: &mut Document, set: &CustomSet) -> Result<String, Problem> {
    refuse_past_the_most(doc)?;
    let name = copy_name(doc, &set.name);
    let id = next_master_id(doc)?;
    let guid = free_guid(doc, &format!("{}\u{1}{name}", set.guid));
    let mut copy: Master =
        doc.masters.iter().find(|m| m.id == set.master).map(|m| (**m).clone()).ok_or_else(|| Problem::failed("the set's master is gone"))?;
    copy.id = id;
    copy.name = Some(Arc::from(name.as_str()));
    copy.name_u = Some(Arc::from(name.as_str()));
    copy.unique_id = Some(Arc::from(guid.as_str()));
    // The relationship to the part of the file is the original's.
    copy.rel_id = None;
    let base =
        doc.themes.iter().find(|t| stands_for(t, &set.guid)).or_else(|| doc.themes.iter().find(|t| !is_custom(t))).map(|t| Arc::clone(&t.bytes));
    doc.add_master(copy)?;
    if let Some(base) = base {
        let bytes = part_bytes(&base, &name, &guid, &set.colours)?;
        add_theme_part(doc, &bytes)?;
    }
    Ok(name)
}

/// Takes the set out of the drawing: its master and every part that stands for it. Refused in words while a page, a shape, a master or a style selects
/// it.
pub fn delete_set(doc: &mut Document, set: &CustomSet) -> Result<(), Problem> {
    let uses = uses_of(doc, set);
    if !uses.is_empty() {
        let pages: Vec<String> = pages_of(doc, &uses).iter().take(5).map(u32::to_string).collect();
        let who = match pages.len() {
            0 => "a style or a master of the drawing uses".to_owned(),
            1 => format!("page {} uses", pages.join("")),
            _ => format!("pages {} use", pages.join(", ")),
        };
        return Err(Problem::failed(format!(
            "{who} the theme colors `{}`, so they were not deleted: give other colors to what uses them first",
            crate::error::shown(&set.name)
        )));
    }
    let at = doc.masters.iter().position(|m| m.id == set.master).ok_or_else(|| Problem::failed("the set's master is gone"))?;
    doc.masters.remove(at);
    for i in (0..doc.themes.len()).rev() {
        if doc.themes.get(i).is_some_and(|t| stands_for(t, &set.guid)) {
            doc.themes.remove(i);
        }
    }
    Ok(())
}
