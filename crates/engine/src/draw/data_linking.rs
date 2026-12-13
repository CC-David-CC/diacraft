//! Linking the rows of a data set to shapes (parts C and D, `docs/editing-commands.md`, "Linking rows to shapes"): what a link writes to a
//! shape's Shape Data, what Unlink leaves, what a column setting changes on the linked shapes, the matching of Link Data, what a copy carries and the data graphic a newly linked shape
//! gets. The model of the links is [`diacraft_doc::data_sets`]; the cells are written by [`super::shapedata`].
//!
//! **Which field a column holds on a shape**: the row named as the column's field name, else a row whose label is the column's display name, and never a row another data
//! set that links the shape holds. A shape whose field name is held that way gets a new row, with a number after the name, which the column keeps.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::data_sets::{
    Column, ColumnType, DataSet, DataSetError, DataSets, LinkRule, LinkTarget, MAX_SHAPES_PER_DATA_COMMAND, Row as DataRow,
};
use diacraft_doc::{CellAddr, CellEdit, Document, ShapeRef, ShapeType, SheetRef, TextPart, Value, WriteOrigin};

use super::data_graphic::definition::{self, Definition};
use super::data_graphic::{self, Design, MAX_HOSTS, Request};
use super::scan::Named;
use super::shapedata::{self, Kind, LinkWrite, LinkedValue, NewField, SeenRow};
use super::{Problem, layers, require_page, require_shape_indexed, shown_parts};

mod dropped;

/// The cell of the document sheet that holds "Apply after Linking Data to Shapes" (`features/data-graphics.md`).
const AFTER_LINK_CELL: &str = "DataGraphicAfterLink";
/// The design given to a newly linked shape when the page has no data graphic yet: a progress bar of a number.
const BAR_DESIGN: &str = "estuary-gauge";
/// And the one that shows a text.
const TEXT_DESIGN: &str = "sail-tag";

/// A refusal of the model, in its words.
fn refused(error: DataSetError) -> Problem {
    match error {
        DataSetError::TooManyLinks | DataSetError::IdsExhausted | DataSetError::ReadOnly(_) => Problem::failed(error.to_string()),
        other => Problem::bad(other.to_string()),
    }
}

fn data_set(doc: &Document, set: u32) -> Result<Arc<DataSet>, Problem> {
    doc.data_sets.get(set).cloned().ok_or_else(|| Problem::bad(DataSetError::NoSuchSet(set).to_string()))
}

fn data_set_mut(doc: &mut Document, set: u32) -> Result<&mut DataSet, Problem> {
    Arc::make_mut(&mut doc.data_sets).get_mut(set).ok_or_else(|| Problem::bad(DataSetError::NoSuchSet(set).to_string()))
}

/// The Shape Data type of a column.
fn kind_of(column: &Column) -> Kind {
    Kind::from_code(i64::from(column.kind.code())).unwrap_or(Kind::String)
}

/// `value`, a value of `column` (`None` for a blank cell), as the cell of a linked field holds it.
fn linked_value(column: &Column, value: Option<&str>) -> LinkedValue {
    LinkedValue::new(kind_of(column), value, column.unit.as_deref(), column.currency.as_deref())
}

/// The value of `row` of `set` in `column`, as the cell of a linked field holds it.
fn value_of(set: &DataSet, row: &DataRow, column: &Column) -> LinkedValue {
    let at = set.columns().iter().position(|c| c.identity == column.identity);
    let text = at.and_then(|at| row.values.get(at)).and_then(|v| v.as_deref());
    linked_value(column, text)
}

/// What `value`, a value of `column` of a data set (`None` for a blank cell), shows: written by the column's type and units, as a linked field of the column would show it.
/// A value that is no value of the type shows as it is. The External Data window draws its cells with this, so that a cell shows what Link Data compares.
pub fn data_cell_shown(column: &Column, value: Option<&str>) -> String {
    linked_value(column, value).shown(kind_of(column))
}

/// The number `value` of `column` stands for: a number in the unit it is stored in, a date as days, a duration in days, an amount of money, 1 or 0 for a Boolean. `None` for a text
/// column, a blank cell and a value that is no value of the column's type. The External Data window arranges its rows by it.
pub fn data_cell_number(column: &Column, value: Option<&str>) -> Option<f64> {
    linked_value(column, value).number(kind_of(column))
}

/// The rows of `set` by their ids: a command that writes many shapes looks each row up once.
fn rows_by_id(set: &DataSet) -> HashMap<u32, &DataRow> {
    set.rows().iter().map(|row| (row.id, &**row)).collect()
}

// ---------------------------------------------------------------------------------------------------------------------------- which field is whose

/// The row each column of `set` holds among `rows`, in the order of the columns: the row of its field name first, else a row whose label is its display name, never a row of `held` and
/// never one row for two columns.
fn fields_of<'a>(set: &DataSet, rows: &'a [SeenRow], held: &HashSet<&'a str>) -> Vec<Option<&'a SeenRow>> {
    let mut taken = held.clone();
    let mut found: Vec<Option<&SeenRow>> = vec![None; set.columns().len()];
    let by: [fn(&SeenRow, &Column) -> bool; 2] = [|row, column| row.name == *column.field_name, |row, column| row.label == *column.display_name];
    for matches in by {
        for (slot, column) in found.iter_mut().zip(set.columns()) {
            if slot.is_none()
                && let Some(row) = rows.iter().find(|r| !taken.contains(r.name.as_str()) && matches(r, column))
            {
                taken.insert(row.name.as_str());
                *slot = Some(row);
            }
        }
    }
    found
}

/// The rows of shape `(page, shape)` that data sets other than `set` hold: those of every set that links the shape (each set's fields are its own).
fn held_by_others<'a>(sets: &DataSets, set: u32, page: u32, shape: u32, rows: &'a [SeenRow]) -> HashSet<&'a str> {
    let mut held = HashSet::new();
    for other in sets.iter().filter(|other| other.id() != set && other.row_of_shape(page, shape).is_some()) {
        let theirs: Vec<&str> = fields_of(other, rows, &held).into_iter().flatten().map(|r| r.name.as_str()).collect();
        held.extend(theirs);
    }
    held
}

/// A shape of a link write: where it is, its rows and the row of the data set it is linked to.
struct Target {
    shape: u32,
    row: u32,
    at: ShapeRef,
    rows: Vec<SeenRow>,
}

impl Target {
    fn read(doc: &Document, page: u32, shape: u32, row: u32) -> Result<Target, Problem> {
        let at = require_shape_indexed(doc, page, shape)?;
        let rows = shapedata::seen_rows(doc, &at)?;
        Ok(Target { shape, row, at, rows })
    }
}

/// Gives a column of `set_id` another field name where the one it has is taken on a shape that needs a new row for it: the name with `_2`, `_3` and so on that no row of
/// those shapes and no column of the set has, ignoring case.
fn free_field_names(doc: &mut Document, page: u32, set_id: u32, targets: &[Target], only: Option<&str>) -> Result<(), Problem> {
    let set = data_set(doc, set_id)?;
    let mut wanted: Vec<usize> = Vec::new();
    for target in targets {
        let held = held_by_others(&doc.data_sets, set_id, page, target.shape, &target.rows);
        let found = fields_of(&set, &target.rows, &held);
        for (at, (column, found)) in set.columns().iter().zip(found).enumerate() {
            let asked = column.visible && only.is_none_or(|identity| &*column.identity == identity);
            if asked && found.is_none() && !wanted.contains(&at) {
                let name = column.field_name.to_lowercase();
                if target.rows.iter().any(|r| r.name.to_lowercase() == name) {
                    wanted.push(at);
                }
            }
        }
    }
    if wanted.is_empty() {
        return Ok(());
    }
    let mut taken: HashSet<String> = targets.iter().flat_map(|t| t.rows.iter().map(|r| r.name.to_lowercase())).collect();
    taken.extend(set.columns().iter().map(|c| c.field_name.to_lowercase()));
    for at in wanted {
        let Some(column) = set.columns().get(at) else { continue };
        let base: String = column.field_name.chars().take(shapedata::MAX_NAME_CHARS.saturating_sub(8)).collect();
        // As many numbers as there are names taken and one: one is free.
        let name = (2..=taken.len().saturating_add(2))
            .map(|n| format!("{base}_{n}"))
            .find(|name| !taken.contains(&name.to_lowercase()))
            .ok_or_else(|| Problem::failed("no field name is left for the data"))?;
        taken.insert(name.to_lowercase());
        data_set_mut(doc, set_id)?.set_column_field_name(&column.identity, &name).map_err(refused)?;
    }
    Ok(())
}

/// Writes the fields of data set `set_id` to the shapes `(shape, row)` of page `page`, which are linked to those rows: for each shown column the field the shape has takes the row's
/// value and `DataLinked` 1, and a shape that has none gets one. A hidden column writes nothing. `only` limits it to one column, by identity.
fn write_fields(doc: &mut Document, page: u32, set_id: u32, pairs: &[(u32, u32)], only: Option<&str>) -> Result<(), Problem> {
    let targets = pairs.iter().map(|&(shape, row)| Target::read(doc, page, shape, row)).collect::<Result<Vec<_>, _>>()?;
    free_field_names(doc, page, set_id, &targets, only)?;
    let set = data_set(doc, set_id)?;
    let data = rows_by_id(&set);
    let language = diacraft_doc::lang::document_language(doc, None).as_str().to_owned();
    let mut shapes = Vec::with_capacity(targets.len());
    for target in &targets {
        // A link is always to a row the set holds.
        let Some(&row) = data.get(&target.row) else { continue };
        let held = held_by_others(&doc.data_sets, set_id, page, target.shape, &target.rows);
        let mut writes = Vec::new();
        for (column, found) in set.columns().iter().zip(fields_of(&set, &target.rows, &held)) {
            if !column.visible || only.is_some_and(|identity| &*column.identity != identity) {
                continue;
            }
            let value = value_of(&set, row, column);
            let label = shapedata::held(&column.display_name);
            match found {
                Some(field) => {
                    writes.push(LinkWrite::Fill { row: field.name.clone(), value, formula: field.formula.clone() });
                    // A field linking made is kept in step with its column, and one the shape had keeps its own heading and type.
                    if field.name == *column.field_name {
                        if field.label != label {
                            writes.push(LinkWrite::Label { row: field.name.clone(), label });
                        }
                        if field.kind != kind_of(column) {
                            writes.push(LinkWrite::Type { row: field.name.clone(), kind: kind_of(column) });
                        }
                    }
                }
                None => writes.push(LinkWrite::Make(NewField {
                    row: column.field_name.to_string(),
                    label,
                    kind: kind_of(column),
                    value,
                    calendar: column.calendar.unwrap_or(0),
                })),
            }
        }
        shapes.push((target.at.clone(), writes));
    }
    shapedata::write_linked(doc, page, &shapes, &language)
}

// ---------------------------------------------------------------------------------------------------------------------------- linking and unlinking

/// Whether shape `shape` of page `page` may be linked: it is there, and it is no guide, which holds no data.
fn check_linkable(doc: &Document, page: u32, shape: u32) -> Result<(), Problem> {
    let at = require_shape_indexed(doc, page, shape)?;
    if doc.shape(&at).is_some_and(|s| s.kind == ShapeType::Guide) {
        return Err(Problem::bad(format!("shape {shape} is a guide and holds no data")));
    }
    Ok(())
}

/// Links each shape of `pairs` `(shape, row)` of page `page` to its row of data set `set_id`, in place of the row of the set it was linked to, and writes its fields. A shape linked to
/// its row already is left as it is. → the shapes whose link changed, in the order given.
pub(crate) fn link(doc: &mut Document, page: u32, set_id: u32, pairs: &[(u32, u32)]) -> Result<Vec<u32>, Problem> {
    require_page(doc, page)?;
    let set = data_set(doc, set_id)?;
    let changed: Vec<(u32, u32)> = pairs.iter().copied().filter(|&(shape, row)| set.row_of_shape(page, shape) != Some(row)).collect();
    if changed.is_empty() {
        return Ok(Vec::new());
    }
    for &(shape, _) in &changed {
        check_linkable(doc, page, shape)?;
    }
    let data = data_set_mut(doc, set_id)?;
    for &(shape, row) in &changed {
        data.link(row, page, shape).map_err(refused)?;
        // A shape linked by hand is no longer a shape a refresh could not tell a row for.
        data.end_conflict(page, shape);
    }
    write_fields(doc, page, set_id, &changed, None)?;
    Ok(changed.into_iter().map(|(shape, _)| shape).collect())
}

/// Links shape `shape` of page `page` to row `row` of data set `set_id` and writes its fields, though it is linked to the row already: what Select Matching Row does, where
/// the shape has not taken the row's values since the rows could no longer be told apart.
pub(crate) fn relink(doc: &mut Document, set_id: u32, page: u32, shape: u32, row: u32) -> Result<(), Problem> {
    check_linkable(doc, page, shape)?;
    let data = data_set_mut(doc, set_id)?;
    data.link(row, page, shape).map_err(refused)?;
    data.end_conflict(page, shape);
    write_fields(doc, page, set_id, &[(shape, row)], None)
}

/// A link taken away: where it was and the row it was to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Unlinked {
    pub set: u32,
    pub page: u32,
    pub shape: u32,
    pub row: u32,
}

/// Takes away the links of data set `set_id` to the shapes `at` `(page, shape)`; their fields and values stay with `DataLinked` 0, so a refresh no longer changes them. A shape
/// with no link of the set is passed over. → the links taken.
pub(crate) fn unlink(doc: &mut Document, set_id: u32, at: &[(u32, u32)]) -> Result<Vec<Unlinked>, Problem> {
    let set = data_set(doc, set_id)?;
    let taken: Vec<Unlinked> =
        at.iter().filter_map(|&(page, shape)| set.row_of_shape(page, shape).map(|row| Unlinked { set: set_id, page, shape, row })).collect();
    if taken.is_empty() {
        return Ok(taken);
    }
    let shapes: Vec<(u32, u32)> = taken.iter().map(|link| (link.page, link.shape)).collect();
    // The fields of each shape that are the set's are read while the other sets still say which are theirs.
    let mine = fields_held(doc, &set, &shapes)?;
    let data = data_set_mut(doc, set_id)?;
    for link in &taken {
        data.unlink(link.page, link.shape);
    }
    end_conflicts(data, &shapes);
    unmark(doc, &mine)?;
    Ok(taken)
}

/// Takes the conflicts of the shapes `at` `(page, shape)` away in one pass over the set's: a file may hold very many, and a pass for each shape would cost their number times the shapes'.
pub(super) fn end_conflicts(data: &mut DataSet, at: &[(u32, u32)]) {
    let ended: HashSet<(u32, u32)> = at.iter().copied().collect();
    let left: Vec<_> = data.conflicts().iter().filter(|c| !ended.contains(&(c.page, c.shape))).copied().collect();
    if left.len() != data.conflicts().len() {
        data.set_conflicts(left);
    }
}

/// The rows of shapes that a data set holds, by page and then shape.
type Held = BTreeMap<u32, HashMap<u32, HashSet<String>>>;

/// The names of the fields of data set `set` on each of the shapes `at` `(page, shape)` that is there.
fn fields_held(doc: &Document, set: &DataSet, at: &[(u32, u32)]) -> Result<Held, Problem> {
    let mut mine = Held::new();
    for &(page, shape) in at {
        let Ok(found) = require_shape_indexed(doc, page, shape) else { continue };
        let rows = shapedata::seen_rows(doc, &found)?;
        let held = held_by_others(&doc.data_sets, set.id(), page, shape, &rows);
        let names = fields_of(set, &rows, &held).into_iter().flatten().map(|r| r.name.clone()).collect();
        mine.entry(page).or_default().insert(shape, names);
    }
    Ok(mine)
}

/// Sets `DataLinked` 0 on the fields `mine`, so a refresh no longer changes them. The values stay.
fn unmark(doc: &mut Document, mine: &Held) -> Result<(), Problem> {
    for (page, shapes) in mine {
        let ids: Vec<u32> = shapes.keys().copied().collect();
        shapedata::unmark_linked(doc, *page, &ids, &|shape, name, _| shapes.get(&shape).is_some_and(|names| names.contains(name)))?;
    }
    Ok(())
}

/// Leaves the shapes `at` `(page, shape)` their fields of data set `set_id` and the values in them, no longer linked: what Keep Shape does to a shape whose row is gone.
///
/// **Provisional (census ask 3):** the reference's result of Keep Shape is not read. Project rule: the fields stay, with `DataLinked` 0, as after Unlink.
pub(crate) fn release_fields(doc: &mut Document, set_id: u32, at: &[(u32, u32)]) -> Result<(), Problem> {
    let set = data_set(doc, set_id)?;
    let mine = fields_held(doc, &set, at)?;
    unmark(doc, &mine)
}

// ---------------------------------------------------------------------------------------------------------------------------- the fields a refresh writes

/// What a refresh wrote on the linked shapes of one page.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Written {
    /// How many shapes took a value.
    pub updated: usize,
}

/// Whether a refresh writes the field `found`: a field a person has typed over (`DataLinked` 0) only when the set overwrites, and never one a `GUARD` holds.
///
/// **Provisional (census ask 3):** what turns `DataLinked` off when a person types a value is not read. Project rule: typing does.
fn refreshed(found: &SeenRow, overwrite: bool) -> bool {
    (overwrite || found.linked) && !found.formula.as_deref().is_some_and(shapedata::guards)
}

/// Writes the values of the rows of data set `set_id` to the linked shapes `(shape, row)` of page `page`: each field the shape has of a shown column takes its row's value, when
/// [`refreshed`] says so. A `SETATREF` field writes the cell it names. A refresh adds no field and takes none away. **A shape on a locked layer is written like any other** (census
/// Owner's): no message and no count says otherwise.
pub(crate) fn refresh_fields(doc: &mut Document, page: u32, set_id: u32, pairs: &[(u32, u32)]) -> Result<Written, Problem> {
    let set = data_set(doc, set_id)?;
    let overwrite = set.settings().overwrite;
    let data = rows_by_id(&set);
    let mut done = Written::default();
    let mut shapes = Vec::with_capacity(pairs.len());
    for &(shape, row) in pairs {
        let Ok(at) = require_shape_indexed(doc, page, shape) else { continue };
        let Some(&row) = data.get(&row) else { continue };
        let rows = shapedata::seen_rows(doc, &at)?;
        let held = held_by_others(&doc.data_sets, set_id, page, shape, &rows);
        let mut writes = Vec::new();
        for (column, found) in set.columns().iter().zip(fields_of(&set, &rows, &held)) {
            if let Some(field) = found.filter(|f| column.visible && refreshed(f, overwrite)) {
                writes.push(LinkWrite::Fill { row: field.name.clone(), value: value_of(&set, row, column), formula: field.formula.clone() });
            }
        }
        if !writes.is_empty() {
            done.updated = done.updated.saturating_add(1);
            shapes.push((at, writes));
        }
    }
    let language = diacraft_doc::lang::document_language(doc, None).as_str().to_owned();
    shapedata::write_linked(doc, page, &shapes, &language)?;
    Ok(done)
}

/// Brings the linked shapes to a setting of a column, in the edit that made it: `before` is the column as it was. A new heading relabels the field on every linked shape; hiding
/// the column takes away the field linking made and leaves one the shape had; showing it again adds the fields back; a new type writes `Type` and, where the field is still linked, the
/// value read as the new type, and a new unit or currency rewrites that value too (a value takes its column's unit).
pub(crate) fn follow_column(doc: &mut Document, set_id: u32, before: &Column) -> Result<(), Problem> {
    let set = data_set(doc, set_id)?;
    let Some(after) = set.column(&before.identity).cloned() else { return Ok(()) };
    let renamed = after.display_name != before.display_name;
    let retyped = after.kind != before.kind;
    let revalued = retyped || after.unit != before.unit || after.currency != before.currency;
    let hidden = before.visible && !after.visible;
    let shown = !before.visible && after.visible;
    if !(renamed || revalued || hidden || shown) || set.link_count() == 0 {
        return Ok(());
    }
    let mut pages: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
    for link in set.links() {
        pages.entry(link.page).or_default().push((link.shape, link.row));
    }
    let data = rows_by_id(&set);
    for (page, pairs) in pages {
        let mut writes = Vec::new();
        for &(shape, row) in &pairs {
            let Ok(at) = require_shape_indexed(doc, page, shape) else { continue };
            let rows = shapedata::seen_rows(doc, &at)?;
            let held = held_by_others(&doc.data_sets, set_id, page, shape, &rows);
            // The field of the column as it was: the other columns' fields are theirs.
            let others: HashSet<&str> = set
                .columns()
                .iter()
                .zip(fields_of(&set, &rows, &held))
                .filter(|(c, _)| c.identity != before.identity)
                .filter_map(|(_, f)| f.map(|r| r.name.as_str()))
                .chain(held.iter().copied())
                .collect();
            let field = rows
                .iter()
                .find(|r| !others.contains(r.name.as_str()) && r.name == *before.field_name)
                .or_else(|| rows.iter().find(|r| !others.contains(r.name.as_str()) && r.label == *before.display_name));
            let Some(field) = field else { continue };
            if hidden && field.name == *before.field_name {
                shapedata::take_rows(doc, page, &at, &HashSet::from([field.name.clone()]))?;
                continue;
            }
            let mut wanted = Vec::new();
            if renamed {
                wanted.push(LinkWrite::Label { row: field.name.clone(), label: shapedata::held(&after.display_name) });
            }
            if revalued && after.visible {
                if retyped {
                    wanted.push(LinkWrite::Type { row: field.name.clone(), kind: kind_of(&after) });
                }
                if field.linked
                    && let Some(&data_row) = data.get(&row)
                {
                    wanted.push(LinkWrite::Fill { row: field.name.clone(), value: value_of(&set, data_row, &after), formula: field.formula.clone() });
                }
            }
            writes.push((at, wanted));
        }
        let language = diacraft_doc::lang::document_language(doc, None).as_str().to_owned();
        shapedata::write_linked(doc, page, &writes, &language)?;
        if shown {
            write_fields(doc, page, set_id, &pairs, Some(&after.identity))?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------- Link Data

/// What Link Data found.
#[derive(Debug, Default)]
pub(crate) struct Matched {
    /// The links to make, `(shape, row)`.
    pub pairs: Vec<(u32, u32)>,
    /// The shapes that match a row but keep the link they have (Replace existing links off).
    pub kept: Vec<u32>,
    /// How many shapes matched no row.
    pub unmatched: usize,
    /// How many shapes of the page were passed over as on a locked layer.
    pub locked: usize,
}

/// The shapes Link Data looks at when none are named: every top-level shape of the page that holds data of its own, so no guide and no data graphic; one on a locked layer is
/// counted and passed over.
fn page_candidates(doc: &Document, page: u32) -> Result<(Vec<u32>, usize), Problem> {
    let held = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let shapes: Vec<u32> =
        held.shapes.iter().filter(|s| !s.del && s.kind != ShapeType::Guide && !data_graphic::is_graphic(s)).map(|s| s.id).collect();
    let standing = layers::page_standing(doc, page)?;
    let (locked, open): (Vec<u32>, Vec<u32>) = shapes.into_iter().partition(|id| standing.get(id).is_some_and(|s| s.locked));
    Ok((open, locked.len()))
}

/// What a shape holds that a pair of Link Data compares: its shown text, its name, or what its shown field of that label shows. `None` when there is nothing to compare, which matches
/// no row.
fn shape_side(doc: &Document, at: &ShapeRef, id: u32, rows: &[SeenRow], target: &LinkTarget) -> Option<String> {
    let text = match target {
        LinkTarget::Text => shown_parts(doc, at)
            .iter()
            .filter_map(|part| match part {
                TextPart::Chars(s) => Some(&**s),
                TextPart::Fld { text, .. } => Some(&**text),
                _ => None,
            })
            .collect::<String>(),
        LinkTarget::Name => {
            let shape = doc.shape(at)?;
            let named = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()));
            named.map_or_else(|| format!("Sheet.{id}"), str::to_owned)
        }
        LinkTarget::Field(label) => rows.iter().find(|r| !r.invisible && r.label == **label)?.shown.clone(),
    };
    (!text.is_empty()).then_some(text)
}

/// The shapes of `page` that match a row of the set by every pair of `rules`: the value of the pair's column, as it is shown, equals what the shape holds, exactly. A shape that
/// matches two rows takes the lowest row id. `named` are the shapes to look at, all top-level shapes when there are none. A shape linked to another row keeps it unless `replace`.
/// `among` limits the rows a shape can match, as Autolink After Refresh does to the rows the refresh added.
pub(crate) fn matching(
    doc: &Document,
    page: u32,
    set_id: u32,
    rules: &[LinkRule],
    named: Option<&[u32]>,
    replace: bool,
    among: Option<&HashSet<u32>>,
) -> Result<Matched, Problem> {
    let set = data_set(doc, set_id)?;
    let mut columns = Vec::with_capacity(rules.len());
    for rule in rules {
        let column = set
            .column(&rule.column)
            .ok_or_else(|| Problem::bad(DataSetError::NoSuchColumn { set: set_id, column: rule.column.chars().take(64).collect() }.to_string()))?;
        columns.push(column);
    }
    // The rows by what their columns show: the lowest row id for each.
    let mut by_values: HashMap<Vec<String>, u32> = HashMap::with_capacity(set.rows().len());
    for row in set.rows().iter().filter(|row| among.is_none_or(|ids| ids.contains(&row.id))) {
        let shown: Vec<String> = columns.iter().map(|c| value_of(&set, row, c).shown(kind_of(c))).collect();
        if shown.iter().all(|v| !v.is_empty()) {
            by_values.entry(shown).and_modify(|id| *id = (*id).min(row.id)).or_insert(row.id);
        }
    }
    let mut found = Matched::default();
    let shapes = match named {
        Some(named) => named.to_vec(),
        None => {
            let (shapes, locked) = page_candidates(doc, page)?;
            found.locked = locked;
            shapes
        }
    };
    let reads_fields = rules.iter().any(|r| matches!(r.target, LinkTarget::Field(_)));
    for id in shapes {
        check_linkable(doc, page, id)?;
        let at = require_shape_indexed(doc, page, id)?;
        let rows = if reads_fields { shapedata::seen_rows(doc, &at)? } else { Vec::new() };
        let key: Option<Vec<String>> = rules.iter().map(|r| shape_side(doc, &at, id, &rows, &r.target)).collect();
        let Some(&row) = key.and_then(|key| by_values.get(&key)) else {
            found.unmatched = found.unmatched.saturating_add(1);
            continue;
        };
        match set.row_of_shape(page, id) {
            Some(now) if now == row => {}
            Some(_) if !replace => found.kept.push(id),
            _ => found.pairs.push((id, row)),
        }
    }
    if found.pairs.len() > MAX_SHAPES_PER_DATA_COMMAND {
        return Err(Problem::failed(format!(
            "{} shapes match, and one call links at most {MAX_SHAPES_PER_DATA_COMMAND}: name fewer shapes",
            found.pairs.len()
        )));
    }
    Ok(found)
}

// ---------------------------------------------------------------------------------------------------------------------------- the data graphic after a link

/// Whether the drawing gives a shape a data graphic when it is linked: the document sheet's `DataGraphicAfterLink`, on when it has none. The window's check mark of
/// Apply after Linking Data to Shapes reads it.
pub fn graphic_after_link(doc: &Document) -> bool {
    doc.sheet.cell(AFTER_LINK_CELL).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).is_none_or(|n| n != 0.0)
}

/// Turns Apply after Linking Data to Shapes on or off in the drawing: writes the document sheet's `DataGraphicAfterLink` as 1 or 0. → whether the drawing changed.
pub(crate) fn set_graphic_after_link(doc: &mut Document, on: bool) -> Result<bool, Problem> {
    if graphic_after_link(doc) == on {
        return Ok(false);
    }
    let value = Value::from_text(if on { "1" } else { "0" });
    doc.write_cell(&SheetRef::Document, &CellAddr::direct(AFTER_LINK_CELL), CellEdit::Value(value), WriteOrigin::Drawing)
        .map_err(|e| Problem::failed(format!("the drawing's Apply after Linking Data setting could not be written: {e}")))?;
    Ok(true)
}

/// What the graphics after a link made.
#[derive(Debug, Default)]
pub(crate) struct Decorated {
    /// The highest `ID` given, 0 for none.
    pub highest: u32,
    /// The shapes given a graphic.
    pub given: Vec<u32>,
    pub notes: Vec<String>,
}

impl Decorated {
    /// Gives the shapes `ids` the graphic `give`, on a copy of the drawing that is kept when it works. → whether it did.
    fn apply(&mut self, doc: &mut Document, page: u32, give: &Give, ids: &[u32], above: u32) -> bool {
        let mut trial = doc.clone();
        let above = above.max(self.highest);
        let made = match give {
            &Give::Design { design, ref field, range } => {
                let request = Request { design, ids, field: field.as_deref(), min: range.map(|r| r.0), max: range.map(|r| r.1), above };
                data_graphic::apply(&mut trial, page, &request).map(|a| (a.highest, a.made.iter().map(|m| m.shape).collect::<Vec<u32>>()))
            }
            Give::Definition(name) => data_graphic::apply_definition(&mut trial, page, ids, name, above).map(|g| (g.highest, g.shapes)),
            Give::OfSet(wanted) => definition::find_or_put(&mut trial, wanted)
                .and_then(|name| data_graphic::apply_definition(&mut trial, page, ids, &name, above))
                .map(|g| (g.highest, g.shapes)),
        };
        let Ok((highest, shapes)) = made else { return false };
        *doc = trial;
        self.highest = self.highest.max(highest);
        self.given.extend(shapes);
        true
    }
}

/// A data graphic to give a shape: one of the designs with the field it follows and the range it draws, a data graphic of the drawing by its name, or the one of a data set
/// ([`dropped`]), which the drawing gets with the first shape that is given it.
#[derive(Clone, Debug)]
enum Give {
    Design { design: &'static Design, field: Option<String>, range: Option<(f64, f64)> },
    Definition(String),
    OfSet(Arc<Definition>),
}

impl Give {
    /// What shapes that get the same graphic have in common: the order of the groups of one call.
    fn key(&self) -> Key {
        match self {
            Give::Design { design, field, range } => {
                (format!("d:{}", design.id), field.clone(), range.map(|(low, high)| (low.to_bits(), high.to_bits())))
            }
            Give::Definition(name) => (format!("g:{name}"), None, None),
            Give::OfSet(wanted) => (format!("s:{}", wanted.name), None, None),
        }
    }

    /// Whether a shape with the Shape Data rows `rows` can be given it: a design that follows a field needs that row.
    fn fits(&self, rows: &[SeenRow]) -> bool {
        match self {
            Give::Design { design, field, .. } => match (design.follows, field) {
                (None, _) => true,
                (Some(_), Some(field)) => rows.iter().any(|r| r.name.eq_ignore_ascii_case(field)),
                (Some(_), None) => false,
            },
            Give::Definition(_) | Give::OfSet(_) => true,
        }
    }
}

impl From<Choice> for Give {
    fn from((design, field): Choice) -> Give {
        Give::Design { design, field, range: None }
    }
}

/// The design and the field to follow for one shape.
type Choice = (&'static Design, Option<String>);

/// What tells one graphic from another: the design or data graphic, the field and the range.
type Key = (String, Option<String>, Option<(u64, u64)>);

/// The shapes to give one graphic, by its key.
type Groups = BTreeMap<Key, (Give, Vec<u32>)>;

/// The first shown column of `set` that `shape`'s fields hold and `wanted` picks, as the window orders them.
fn first_field<'a>(set: &DataSet, found: &[Option<&'a SeenRow>], wanted: impl Fn(ColumnType) -> bool) -> Option<&'a SeenRow> {
    let by_identity: HashMap<&str, &SeenRow> = set.columns().iter().zip(found).filter_map(|(c, f)| f.map(|f| (&*c.identity, f))).collect();
    set.columns_in_window().into_iter().filter(|c| c.visible && wanted(c.kind)).find_map(|c| by_identity.get(&*c.identity).copied())
}

/// The graphic a newly linked shape gets: the design applied last on the page, when the shape has the field it follows; else a progress bar of the first shown number or
/// currency column, else the text of the first shown column. `None` for a shape with no field of the set.
fn choose(set: &DataSet, rows: &[SeenRow], held: &HashSet<&str>, last: Option<&Choice>) -> Option<Choice> {
    let found = fields_of(set, rows, held);
    if let Some(&(design, ref field)) = last {
        match (design.follows, field) {
            (None, _) => return Some((design, None)),
            (Some(_), Some(field)) if rows.iter().any(|r| r.name.eq_ignore_ascii_case(field)) => return Some((design, Some(field.clone()))),
            _ => {}
        }
    }
    if let Some(number) = first_field(set, &found, |k| matches!(k, ColumnType::Number | ColumnType::Currency)) {
        return data_graphic::design(BAR_DESIGN).map(|d| (d, Some(number.name.clone())));
    }
    let any = first_field(set, &found, |_| true)?;
    data_graphic::design(TEXT_DESIGN).map(|d| (d, Some(any.name.clone())))
}

/// The graphics the shapes of a page show, and which shapes are linked to which row of a data set: what a shape newly linked to a row takes its graphic from.
struct Donors {
    /// The graphic of each shape of the page that shows one.
    shows: HashMap<u32, Give>,
    /// The shapes linked to each row of the set, as `(page, shape)`.
    by_row: HashMap<u32, Vec<(u32, u32)>>,
    /// Where each of the shapes in `shows` is: the order of the paths is the order of the shapes on the page.
    places: Named,
}

impl Donors {
    /// What `graphics`, the design graphics of page `page`, and the data graphics of the drawing on it show, and what `set` links.
    fn read(doc: &Document, page: u32, set: &DataSet, graphics: &[data_graphic::Info]) -> Result<Donors, Problem> {
        let mut shows: HashMap<u32, Give> = HashMap::new();
        for g in graphics {
            let (Some(host), Some(design)) = (g.shape, data_graphic::design(&g.design)) else { continue };
            // The range a design that draws a number draws, in the field's unit, as `data_graphic.list` gives it.
            let range = g.min.zip(g.max).filter(|_| design.follows == Some(data_graphic::Follows::Number));
            shows.entry(host).or_insert(Give::Design { design, field: g.field.clone(), range });
        }
        for host in data_graphic::definition::hosts_on(doc, page, None)? {
            if !host.definition.is_empty() {
                shows.entry(host.shape).or_insert(Give::Definition(host.definition));
            }
        }
        let places = Named::of(doc, page, shows.keys().copied())?;
        Ok(Donors { shows, by_row: set.shapes_by_row(), places })
    }

    /// The graphic of the first shape of page `page`, in page order, that is linked to the row `shape` is linked to and shows a graphic that a shape with the rows `rows` can be given
    /// (**provisional**: the census read one such shape; which of several it would take is not read). `None` where no such shape shows one.
    fn graphic_for(&self, set: &DataSet, page: u32, shape: u32, rows: &[SeenRow]) -> Option<Give> {
        let row = set.row_of_shape(page, shape)?;
        let mut found: Vec<(&[u32], &Give)> = self
            .by_row
            .get(&row)?
            .iter()
            .filter(|&&(on, other)| on == page && other != shape)
            .filter_map(|&(_, other)| Some((self.places.get(other)?.path.as_slice(), self.shows.get(&other)?)))
            .collect();
        found.sort_by_key(|&(path, _)| path);
        found.into_iter().map(|(_, give)| give).find(|give| give.fits(rows)).cloned()
    }
}

/// A shape to give a data graphic, with its Shape Data rows and the graphic the rule of the page gives it.
struct Receiver {
    shape: u32,
    rows: Vec<SeenRow>,
    rule: Option<Give>,
}

/// How a shape comes to be linked, which decides the graphic it gets when no shape linked to its row shows one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Linked {
    /// The row was linked to a shape that was there: the design the page used last, else a built-in one (see [`choose`]).
    ByHand,
    /// The shape was made from the row, dropped on the page: the data graphic of its data set (see [`dropped`]).
    Dropped,
}

/// The shapes of `shapes` that get a graphic: those that show none and have none of a definition, each with what `rule` gives a shape of its Shape Data rows, of which other data sets hold
/// those named.
fn receivers(
    doc: &Document,
    page: u32,
    set: &DataSet,
    shapes: &[u32],
    shown: &HashSet<u32>,
    rule: impl Fn(&[SeenRow], &HashSet<&str>) -> Option<Give>,
) -> Result<Vec<Receiver>, Problem> {
    let mut found = Vec::new();
    for &shape in shapes.iter().filter(|s| !shown.contains(*s)) {
        let at = require_shape_indexed(doc, page, shape)?;
        // A data graphic of a definition is not in that list, and a design given here would take it off.
        if doc.shape(&at).is_some_and(|s| data_graphic::has_graphic(doc, s)) {
            continue;
        }
        let rows = shapedata::seen_rows(doc, &at)?;
        let held = held_by_others(&doc.data_sets, set.id(), page, shape, &rows);
        let rule = rule(&rows, &held);
        found.push(Receiver { shape, rows, rule });
    }
    Ok(found)
}

/// Draws the graphics of `groups`: each on all its shapes at once, and one shape at a time when one of them cannot be shown. A shape that cannot be given the graphic of its row is given the
/// one of its `spare` instead, if it has one. → how many shapes got none.
fn draw_groups(doc: &mut Document, page: u32, groups: Groups, mut spare: HashMap<u32, Give>, above: u32, done: &mut Decorated) -> usize {
    let mut left = 0_usize;
    for (give, ids) in groups.into_values() {
        // At most so many shapes are given a graphic at once.
        for ids in ids.chunks(MAX_HOSTS) {
            if done.apply(doc, page, &give, ids, above) {
                continue;
            }
            for &id in ids {
                let given =
                    done.apply(doc, page, &give, &[id], above) || spare.remove(&id).is_some_and(|rule| done.apply(doc, page, &rule, &[id], above));
                if !given {
                    left = left.saturating_add(1);
                }
            }
        }
    }
    left
}

/// Gives each of `shapes` that has no data graphic one, when the drawing's "Apply after Linking Data" is on: the graphic a shape already linked to the same row shows, as the census read it,
/// else what `how` the shapes were linked gives (see [`Linked`]). A shape whose field the graphic cannot show gets none, and a note says how many: a link never fails for its graphic. A graphic
/// taken from a shape that cannot be drawn on the new one is passed over for the other. New `ID`s are above `above`. **This is the one place the build calls the graphics after a link.**
pub(crate) fn graphics_after_link(doc: &mut Document, page: u32, set_id: u32, shapes: &[u32], above: u32, how: Linked) -> Result<Decorated, Problem> {
    let mut done = Decorated::default();
    if shapes.is_empty() || !graphic_after_link(doc) {
        return Ok(done);
    }
    let set = data_set(doc, set_id)?;
    let graphics = data_graphic::list(doc, page, None)?;
    let shown: HashSet<u32> = graphics.iter().filter_map(|g| g.shape).chain(graphics.iter().map(|g| g.graphic)).collect();
    let last = graphics.iter().max_by_key(|g| g.graphic).and_then(|g| data_graphic::design(&g.design).map(|d| (d, g.field.clone())));
    let of_set = if how == Linked::Dropped { dropped::graphic_of(&set).map(|made| Give::OfSet(Arc::new(made))) } else { None };
    let wanting = receivers(doc, page, &set, shapes, &shown, |rows, held| match how {
        Linked::ByHand => choose(&set, rows, held, last.as_ref()).map(Give::from),
        Linked::Dropped => of_set.clone(),
    })?;
    if wanting.is_empty() {
        return Ok(done);
    }
    let donors = Donors::read(doc, page, &set, &graphics)?;
    let mut groups = Groups::new();
    let mut spare: HashMap<u32, Give> = HashMap::new();
    for Receiver { shape, rows, rule } in wanting {
        let taken = donors.graphic_for(&set, page, shape, &rows);
        if taken.is_some()
            && let Some(rule) = rule.clone()
        {
            spare.insert(shape, rule);
        }
        if let Some(give) = taken.or(rule) {
            groups.entry(give.key()).or_insert_with(|| (give, Vec::new())).1.push(shape);
        }
    }
    let left = draw_groups(doc, page, groups, spare, above, &mut done);
    if left > 0 {
        done.notes.push(format!("{left} linked shapes got no data graphic: their data is not what the graphic shows"));
    }
    Ok(done)
}

// ---------------------------------------------------------------------------------------------------------------------------- what follows a shape

/// Takes away the links of the shapes `gone` of page `page` that are deleted, in the delete's own edit.
pub(crate) fn forget_shapes(doc: &mut Document, page: u32, gone: &BTreeSet<u32>) {
    if doc.data_sets.names_shapes(page, |s| gone.contains(&s)) {
        Arc::make_mut(&mut doc.data_sets).forget_shapes(page, |s| gone.contains(&s));
    }
}

/// A link a copy of a shape carries: the shape's `ID` as it was copied, the data set and the row, and the identities of the set's columns, which tell a set from another
/// that was given its id again after an undo.
#[derive(Clone, Debug)]
pub(crate) struct CarriedLink {
    shape: u32,
    set: u32,
    row: u32,
    columns: Arc<[Arc<str>]>,
}

/// The links of the shapes `copied` of page `page` that a copy carries: those of the data sets whose links are copied (option 16 off).
pub(crate) fn links_of(doc: &Document, page: u32, copied: &HashSet<u32>) -> Vec<CarriedLink> {
    let mut carried = Vec::new();
    for set in doc.data_sets.iter().filter(|s| s.settings().copies_links()) {
        let mut columns: Option<Arc<[Arc<str>]>> = None;
        for (shape, row) in set.links_on_page(page).filter(|(shape, _)| copied.contains(shape)) {
            let columns = columns.get_or_insert_with(|| set.columns().iter().map(|c| Arc::clone(&c.identity)).collect());
            carried.push(CarriedLink { shape, set: set.id(), row, columns: Arc::clone(columns) });
        }
    }
    carried
}

/// Links the pasted shapes of page `page` to the rows their originals were linked to: `ids` maps the `ID` a shape was copied with to the one its copy has. A set that is gone or read only
/// A row that is gone and a row that links as many shapes as it may are passed over.
pub(crate) fn paste_links(doc: &mut Document, page: u32, carried: &[CarriedLink], ids: &HashMap<u32, u32>) {
    let wanted: Vec<(u32, u32, u32)> = carried
        .iter()
        .filter_map(|link| {
            let new = *ids.get(&link.shape)?;
            let set = doc.data_sets.get(link.set)?;
            let same = set.settings().copies_links()
                && set.read_only().is_none()
                && set.row(link.row).is_some()
                && set.columns().len() == link.columns.len()
                && set.columns().iter().zip(link.columns.iter()).all(|(c, identity)| c.identity == *identity);
            same.then_some((link.set, link.row, new))
        })
        .collect();
    if wanted.is_empty() {
        return;
    }
    let sets = Arc::make_mut(&mut doc.data_sets);
    for (set, row, shape) in wanted {
        if let Some(set) = sets.get_mut(set) {
            // A row that links all the shapes it may takes no more, which is no failure of the paste.
            let _ = set.link(row, page, shape);
        }
    }
}
