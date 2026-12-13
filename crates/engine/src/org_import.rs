//! Employee-file selection and relationship validation shared by File > New and Org Chart > Import.
use crate::draw::{
    self,
    relayout::{org, org_family, org_group},
    shapedata::{self, FieldSpec, Kind},
};
use crate::error::{bad, failed};
use crate::{Result, Session};
use diacraft_data::{Cell, Format, MAX_INPUT_BYTES, Source, Table};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

const ID: &str = "orgchart.import";
/// Each report creates a position and up to one routed connector. Bound the layout and data work.
pub const MAX_EMPLOYEES: usize = 512;
pub const MAX_PROPERTIES: usize = 32;
const MAX_PAGES: usize = 64;
/// The most characters of the name or the title written into a member of a position whose words are its members' (Compact's).
pub const MAX_MEMBER_WORDS: usize = 512;

pub struct EmployeeSource {
    pub source: Source,
    /// Detect a changed source between choosing indexed columns and finishing the import.
    pub fingerprint: String,
}

impl EmployeeSource {
    /// Mapping requires distinct employee and supervisor columns, including when a text
    /// file was read as one compound column.
    pub fn table(&self, choice: usize, headers: bool) -> Result<Table> {
        let table = self.source.table(choice, headers).map_err(|e| bad(ID, e.to_string()))?;
        if table.headers.len() < 2 {
            return Err(bad(ID, "an employee table needs at least two columns for the employee and supervisor"));
        }
        Ok(table)
    }
}

pub fn open_source(path: &str, format: Option<&str>) -> Result<EmployeeSource> {
    if path.is_empty() || path.len() > 4096 {
        return Err(bad(ID, "choose an employee file with a path of at most 4096 bytes"));
    }
    let path = Path::new(path);
    let extension = format.or_else(|| path.extension().and_then(|v| v.to_str())).unwrap_or_default();
    if extension.len() > 4 {
        return Err(bad(ID, "choose CSV, TSV or XLSX"));
    }
    let format = match extension.to_ascii_lowercase().as_str() {
        "csv" | "txt" => Format::Csv,
        "tsv" => Format::Tsv,
        "xlsx" => Format::Xlsx,
        _ => return Err(bad(ID, "choose CSV, TSV or XLSX, or specify csv or tsv for a text file")),
    };
    let bytes = crate::file::read_file(path, MAX_INPUT_BYTES as u64).map_err(|e| failed(ID, e.to_string()))?;
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
    Ok(EmployeeSource { source: Source::open(format, &bytes).map_err(|e| bad(ID, e.to_string()))?, fingerprint: format!("{:016x}", hash.finish()) })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub identifier: usize,
    pub reports_to: usize,
    pub name: usize,
    pub title: Option<usize>,
    #[serde(default)]
    pub properties: Vec<usize>,
}

#[derive(Deserialize, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Disconnected {
    #[default]
    Reject,
    Yes,
    No,
    Cancel,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input<'a> {
    path: &'a str,
    format: Option<&'a str>,
    #[serde(default)]
    choice: usize,
    headers: Option<bool>,
    fingerprint: Option<&'a str>,
    mapping: Mapping,
    #[serde(default)]
    disconnected: Disconnected,
    page: Option<u32>,
}

/// A workbook text identifier "1" and a numeric 1 are distinct. Only a genuinely empty key is absent.
#[derive(Hash, Eq, PartialEq)]
enum Key<'a> {
    Text(&'a str),
    Number(u64),
    Boolean(bool),
    Date(&'a str),
}

fn key(cell: &Cell) -> Result<Option<Key<'_>>> {
    Ok(match cell {
        Cell::Blank => None,
        Cell::Text(text) if text.is_empty() => None,
        Cell::Text(text) => Some(Key::Text(text)),
        Cell::Date(text) => Some(Key::Date(text)),
        Cell::Boolean(b) => Some(Key::Boolean(*b)),
        Cell::Number(n) if n.is_finite() => Some(Key::Number(if *n == 0.0 { 0 } else { n.to_bits() })),
        _ => return Err(bad(ID, "an employee or supervisor key contains a cell error")),
    })
}

struct Forest {
    /// Source rows in manager-first order, grouped by executive. Unreachable cycles and their descendants are omitted.
    branches: Vec<Vec<usize>>,
    managers: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
    missing: usize,
    unreachable: usize,
}

fn column(row: &[Cell], index: usize) -> Result<&Cell> {
    row.get(index).ok_or_else(|| bad(ID, "a mapped column is outside the selected table"))
}

fn forest(table: &Table, map: &Mapping) -> Result<Forest> {
    if table.rows.is_empty() || table.rows.len() > MAX_EMPLOYEES {
        return Err(bad(ID, format!("select between 1 and {MAX_EMPLOYEES} employee rows")));
    }
    if map.identifier == map.reports_to {
        return Err(bad(ID, "choose different employee and supervisor columns"));
    }
    if map.properties.len() > MAX_PROPERTIES || map.properties.iter().collect::<HashSet<_>>().len() != map.properties.len() {
        return Err(bad(ID, format!("choose at most {MAX_PROPERTIES} distinct Shape Data columns")));
    }
    for column in [map.identifier, map.reports_to, map.name].iter().chain(map.title.iter()).chain(&map.properties) {
        if *column >= table.headers.len() {
            return Err(bad(ID, "a mapped column is outside the selected table"));
        }
    }
    let mut ids = HashMap::new();
    for (i, row) in table.rows.iter().enumerate() {
        let cell = column(row, map.identifier)?;
        let id = key(cell)?.ok_or_else(|| bad(ID, format!("employee row {} has an empty identifier", i + 1)))?;
        if let Some(previous) = ids.insert(id, i) {
            return Err(bad(
                ID,
                format!("duplicate employee identifier '{}' in rows {} and {}", crate::error::shown(&cell.display()), previous + 1, i + 1),
            ));
        }
    }
    let mut roots = Vec::new();
    let mut orphan_roots = Vec::new();
    let mut managers = Vec::new();
    let mut children = vec![Vec::new(); table.rows.len()];
    for (i, row) in table.rows.iter().enumerate() {
        let supervisor = key(column(row, map.reports_to)?)?;
        let parent = supervisor.as_ref().and_then(|k| ids.get(k)).copied();
        match (supervisor, parent) {
            (_, Some(p)) => children.get_mut(p).ok_or_else(|| failed(ID, "missing manager row"))?.push(i),
            (None, None) => roots.push(i),
            (Some(_), None) => orphan_roots.push(i),
        }
        managers.push(parent);
    }
    let missing = orphan_roots.len();
    roots.extend(orphan_roots);
    if roots.len() > MAX_PAGES {
        return Err(bad(ID, format!("at most {MAX_PAGES} executive pages can be created")));
    }
    let mut branches = Vec::new();
    let mut reached = 0;
    for root in roots {
        let mut branch = Vec::new();
        let mut queue = VecDeque::from([root]);
        while let Some(i) = queue.pop_front() {
            branch.push(i);
            queue.extend(children.get(i).into_iter().flatten().copied());
        }
        reached += branch.len();
        branches.push(branch);
    }
    Ok(Forest { branches, managers, children, missing, unreachable: table.rows.len() - reached })
}

/// Check duplicate keys before pagination and describe exactly what choosing Yes will place.
pub fn preview(table: &Table, map: &Mapping) -> Result<Preview> {
    let f = forest(table, map)?;
    Ok(Preview { employees: table.rows.len() - f.unreachable, pages: f.branches.len(), missing: f.missing, unreachable: f.unreachable })
}

pub struct Preview {
    pub employees: usize,
    pub pages: usize,
    pub missing: usize,
    pub unreachable: usize,
}

impl Preview {
    pub fn needs_decision(&self) -> bool {
        self.missing != 0 || self.unreachable != 0
    }
}

fn cell_field(cell: &Cell) -> Result<FieldSpec> {
    let kind = match cell {
        Cell::Number(_) => Kind::Number,
        Cell::Boolean(_) => Kind::Boolean,
        Cell::Date(_) => Kind::Date,
        Cell::Error(_) => return Err(bad(ID, "a selected employee field contains a cell error")),
        _ => Kind::String,
    };
    Ok(FieldSpec { kind: Some(kind), value: Some(cell.display().into_owned()), ..Default::default() })
}

fn write_fields(doc: &mut diacraft_doc::Document, page: u32, id: u32, table: &Table, map: &Mapping, i: usize) -> Result<()> {
    let row = table.rows.get(i).ok_or_else(|| failed(ID, "missing employee row"))?;
    let mut fields = Vec::new();
    let shared_display = map.title == Some(map.name);
    let heading = |n: usize| -> Result<String> {
        let name = table.headers.get(n).ok_or_else(|| bad(ID, "missing field heading"))?;
        Ok(if name.is_empty() { format!("Column {}", n + 1) } else { name.clone() })
    };
    for (label, index) in [("Name", Some(map.name)), ("Title", map.title)] {
        if label == "Title" && shared_display {
            continue;
        }
        let mut field = match index {
            Some(n) => cell_field(column(row, n)?)?,
            None => cell_field(&Cell::Blank)?,
        };
        field.row = Some(label.to_owned());
        let selected = index.filter(|n| map.properties.contains(n));
        field.invisible = Some(selected.is_none());
        field.label = selected.map(heading).transpose()?;
        fields.push(field);
    }
    for &n in &map.properties {
        if n == map.name || Some(n) == map.title {
            continue;
        }
        let mut field = cell_field(column(row, n)?)?;
        field.label = Some(heading(n)?);
        fields.push(field);
    }
    shapedata::apply(doc, page, id, &fields, true).map_err(|e| e.into_engine(ID))?;
    if shared_display {
        shared_title(doc, page, id)?;
    }
    write_member_words(doc, page, id, row, map)
}

/// The shared display (one column for the name and the title): the title's field, found by its formula in the title's home (the group, a member at any depth, or
/// the single shape), shows the name, read where the title was read from (`Prop.Name`, or `Sheet.<group>!Prop.Name` for a member). A home with no title field is left.
fn shared_title(doc: &mut diacraft_doc::Document, page: u32, id: u32) -> Result<()> {
    let position = org_group::position_of(doc, page, id).map_err(|e| e.into_engine(ID))?;
    let home = org_group::text_homes(doc, &position.at).title.at;
    let Some((ix, formula)) = org_group::field_row(doc, &home, org_group::Role::Title) else { return Ok(()) };
    let target = doc.shape(&home).map(|s| s.id).ok_or_else(|| failed(ID, "the position's title went away"))?;
    // The sheet the title's field read, kept: `Sheet.7!` for a member's tie to its group.
    let sheet = formula.trim().trim_start_matches('=').split_once('!').map(|(sheet, _)| format!("{}!", sheet.trim())).unwrap_or_default();
    let write = draw::sheet::Write {
        target: crate::sheetview::Target::Shape { id: target, page: Some(page), master: None },
        addr: diacraft_doc::CellAddr::in_row("Field", None, diacraft_doc::RowKey::Ix(ix), "Value"),
        text: format!("={sheet}Prop.Name"),
        force: false,
    };
    draw::sheet::apply(doc, &[write], false).map_err(|e| e.into_engine(ID))?;
    Ok(())
}

/// A home of a position's word that is a member and holds no field of that data row (Compact's `name` and `title` members, which hold no
/// data) is given the word as its text, beside the group's Shape Data; a home that shows its word by a field (the group's title, Belt's nested name) follows the data and gets
/// nothing here, nor does the position's own text. A text longer than [`MAX_MEMBER_WORDS`] characters is refused in words.
fn write_member_words(doc: &mut diacraft_doc::Document, page: u32, id: u32, row: &[Cell], map: &Mapping) -> Result<()> {
    let position = org_group::position_of(doc, page, id).map_err(|e| e.into_engine(ID))?;
    let homes = org_group::text_homes(doc, &position.at);
    for (role, home) in homes.members(&position.at) {
        let index = match role {
            org_group::Role::Name => Some(map.name),
            org_group::Role::Title => map.title,
        };
        let (false, Some(n)) = (home.field, index) else { continue };
        let home = home.at.clone();
        let words = column(row, n)?.display();
        if words.chars().nth(MAX_MEMBER_WORDS).is_some() {
            return Err(bad(ID, format!("a name or a title of position {id} is longer than the {MAX_MEMBER_WORDS} characters its card holds")));
        }
        let member = doc.shape(&home).map(|s| s.id).ok_or_else(|| failed(ID, "a member of the position went away"))?;
        draw::set_text(doc, page, member, &words).map_err(|e| e.into_engine(ID))?;
    }
    Ok(())
}

pub(crate) fn import(s: &mut Session, params: &Value) -> Result<Value> {
    // Files travel through the bounded reader. Only a path, choices and column indices belong here.
    const PARAM_BYTES: usize = 64 * 1024;
    if crate::journal::entry_bytes(ID, params, PARAM_BYTES) > PARAM_BYTES {
        return Err(bad(ID, "employee mapping parameters exceed 64 KiB"));
    }
    if params.get("mapping").and_then(|m| m.get("properties")).and_then(Value::as_array).is_some_and(|a| a.len() > MAX_PROPERTIES) {
        return Err(bad(ID, format!("choose at most {MAX_PROPERTIES} Shape Data columns")));
    }
    let input: Input<'_> = Input::deserialize(params).map_err(|e| bad(ID, crate::error::shown(&e.to_string())))?;
    let source = open_source(input.path, input.format)?;
    if input.fingerprint.is_some_and(|f| f != source.fingerprint) {
        return Err(bad(ID, "the employee file changed; select it again and check the mapped fields"));
    }
    let table = source.table(input.choice, input.headers.unwrap_or(true))?;
    let forest = forest(&table, &input.mapping)?;
    let incomplete = forest.missing != 0 || forest.unreachable != 0;
    if incomplete {
        match input.disconnected {
            Disconnected::Reject => {
                return Err(bad(
                    ID,
                    format!(
                        "{} missing supervisor keys and {} employees outside rooted branches; choose a disconnected action",
                        forest.missing, forest.unreachable
                    ),
                ));
            }
            Disconnected::No | Disconnected::Cancel => return Ok(json!({"cancelled":true,"positions":0,"links":0})),
            Disconnected::Yes => {}
        }
    }
    if forest.branches.is_empty() {
        return Err(bad(ID, "no executive or branch can be placed"));
    }
    let doc = s.document().ok_or_else(|| failed(ID, "no drawing open"))?;
    let base = input.page.or_else(|| doc.first_foreground_page().map(|p| p.id)).ok_or_else(|| bad(ID, "no foreground page"))?;
    let first = doc.page(base).filter(|p| !p.background).ok_or_else(|| bad(ID, "choose a foreground page"))?;
    let reuse = first.shapes.is_empty();
    // add_page assigns consecutive IDs above the drawing’s highest page. Those pages can
    // have high-water marks from an earlier import which was undone.
    let highest = doc.pages.iter().map(|p| p.id).max().unwrap_or(0);
    let mut floors = HashMap::from([(base, s.id_floor(base))]);
    for offset in 1..=forest.branches.len() {
        if let Some(id) = u32::try_from(offset).ok().and_then(|n| highest.checked_add(n)) {
            floors.insert(id, s.id_floor(id));
        }
    }
    let progress = s.wizard_progress.clone();
    let (answer, marks) = s.edit("Import Organization Chart", |doc| {
        let previous_pages = (!reuse || forest.branches.len() > 1).then(|| doc.clone());
        let mut pages = Vec::new();
        let mut marks = Vec::new();
        let mut rows = Vec::new();
        let mut links = 0;
        // The positions are of the chart family of the page the import starts on, the rule of a drop (its pages are one chart); a page past what the chart reads
        // keeps the masters asked for.
        let family = org::positions(doc, base).ok().map(|positions| org_family::chart_family(doc, base, &positions));
        for (b, branch) in forest.branches.iter().enumerate() {
            let page = if b == 0 && reuse {
                base
            } else {
                let id = doc.add_page(None).map_err(|e| crate::cmd::from_doc(ID, e))?;
                draw::copy_setup(doc, base, id).map_err(|e| e.into_engine(ID))?;
                id
            };
            pages.push(page);
            let mut floor = floors.get(&page).copied().unwrap_or(0);
            let mut shape_ids = HashMap::new();
            for &i in branch {
                if progress.as_ref().is_some_and(|progress| progress.cancelled()) {
                    return Err(failed(ID, "employee import cancelled"));
                }
                let parent = forest.managers.get(i).copied().flatten();
                let role = if parent.is_none() {
                    "orgchart.executive"
                } else if forest.children.get(i).is_some_and(|v| !v.is_empty()) {
                    "orgchart.manager"
                } else {
                    "orgchart.position"
                };
                let master = crate::stencil::find_master(role).ok_or_else(|| failed(ID, "organization position master is unavailable"))?;
                let master = family.and_then(|look| org_family::in_family(master, look)).unwrap_or(master);
                let k = draw::units_per_inch(doc, page);
                let pos = draw::drop_shape_above(doc, page, master, 4.0 * k, 5.0 * k, floor).map_err(|e| e.into_engine(ID))?;
                floor = pos.id;
                write_fields(doc, page, pos.id, &table, &input.mapping, i)?;
                if let Some(p) = parent {
                    let manager = shape_ids.get(&p).copied().ok_or_else(|| failed(ID, "missing manager position"))?;
                    let linked = org::link(doc, page, pos.id, manager, floor).map_err(|e| e.into_engine(ID))?;
                    floor = linked.connector;
                    links += 1;
                }
                shape_ids.insert(i, pos.id);
                rows.push(json!({"row":i,"page":page,"id":pos.id}));
            }
            org::lay_out(doc, page, &org::ChartRequest { layout: Some(org::ChartLayout::TopToBottom), spacing: None })
                .map_err(|e| e.into_engine(ID))?;
            marks.push((page, floor));
        }
        if let Some(before) = previous_pages {
            draw::settle_pages(doc, &before).map_err(|e| e.into_engine(ID))?;
            draw::fields::refresh_all_after_edit(doc, &draw::fields::Env::none());
        }
        Ok((json!({"positions":rows.len(),"links":links,"pages":pages,"rows":rows,"omitted":forest.unreachable}), marks))
    })?;
    for (page, id) in marks {
        s.note_id(page, id);
    }
    s.stencils_mut().open_builtin("orgchart").ok_or_else(|| failed(ID, "organization chart stencil is unavailable"))?;
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use diacraft_doc::{CellName, Owner, ShapeList, ShapeType, Text, TextPart};
    use proptest::prelude::*;
    use std::sync::Arc;

    /// A drawing whose position `orgchart.position` is turned into a Compact-like group: a card, a bar, the title and the name, each a member with its part.
    fn compact() -> (diacraft_doc::Document, u32, [u32; 4]) {
        let mut doc = diacraft_doc::Document::new_blank();
        let spec = crate::stencil::find_master("orgchart.position").unwrap();
        let id = draw::drop_shape(&mut doc, 1, spec, 4.0, 5.0).unwrap().id;
        let members = [id + 1, id + 2, id + 3, id + 4];
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        // The master's shape is the group too, with a member for each of the instance's, as a group master is.
        let master = doc.shape(&at).unwrap().master.unwrap();
        let m = doc.masters.iter().position(|m| m.id == master).unwrap();
        let master = Arc::make_mut(doc.masters.get_mut(m).unwrap());
        let base = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let first = base.id + 1;
        base.kind = ShapeType::Group;
        base.children = ShapeList::from_vec((0..4).map(|k| Arc::new(diacraft_doc::Shape::new(first + k))).collect());
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let group = Arc::make_mut(page.shapes.get_mut(at.path[0] as usize).unwrap());
        group.kind = ShapeType::Group;
        let mut list = Vec::new();
        for (k, (member, part)) in members.iter().zip(["look", "look", "title", "name"]).enumerate() {
            let mut shape = diacraft_doc::Shape::new(*member);
            shape.master_shape = Some(first + k as u32);
            shape.kind = ShapeType::Shape;
            let sheet = Arc::make_mut(&mut shape.sheet);
            for (cell, value) in [("PinX", "0.5"), ("PinY", "0.25"), ("Width", "0.4"), ("Height", "0.2")] {
                sheet.cells.insert(CellName::new(cell), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(value)).with_unit("IN"));
            }
            let mut user = diacraft_doc::Section::new("User", None);
            let mut row = diacraft_doc::Row { name: Some(Arc::from(org_group::PART_ROW)), ..diacraft_doc::Row::default() };
            row.cells.insert(CellName::new("Value"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(part)).with_unit("STR"));
            user.rows.push(Arc::new(row));
            sheet.sections.push(Arc::new(user));
            if part != "look" {
                shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(part))], ..Text::default() }));
            }
            list.push(Arc::new(shape));
        }
        group.children = ShapeList::from_vec(list);
        (doc, id, members)
    }

    fn table(name: &str) -> Table {
        Table {
            headers: vec!["Employee".into(), "Supervisor".into(), "Role".into()],
            rows: vec![vec![Cell::Text(name.into()), Cell::Blank, Cell::Text("Chief Engineer".into())]],
            blank_formulas: 0,
        }
    }

    fn words(doc: &diacraft_doc::Document, id: u32) -> String {
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        doc.shape(&at)
            .unwrap()
            .text
            .as_ref()
            .unwrap()
            .parts
            .iter()
            .map(|p| if let TextPart::Chars(c) = p { c.to_string() } else { String::new() })
            .collect()
    }

    #[test]
    fn a_compact_position_gets_its_name_and_title_on_its_members_beside_the_groups_data() {
        let (mut doc, id, members) = compact();
        let map = Mapping { identifier: 0, reports_to: 1, name: 0, title: Some(2), properties: vec![] };
        write_fields(&mut doc, 1, id, &table("Ada Lovelace"), &map, 0).unwrap();
        assert_eq!((words(&doc, members[3]), words(&doc, members[2])), ("Ada Lovelace".to_owned(), "Chief Engineer".to_owned()));
        let data = shapedata::read_fields(&doc, 1, id).unwrap();
        assert!(data.fields.iter().any(|f| f.row == "Name" && f.value == "Ada Lovelace"), "the group holds the data");
        // Written again, the members take the new words.
        write_fields(&mut doc, 1, id, &table("Grace Hopper"), &map, 0).unwrap();
        assert_eq!(words(&doc, members[3]), "Grace Hopper");
    }

    /// A drawing whose position `orgchart.position` is turned into Belt's pattern: the group's text the field `Prop.Title` (its own `Field` row 0), a
    /// band holding the `name` member whose text is the field `Sheet.<group>!Prop.Name`, and a direct frame.
    fn belt() -> (diacraft_doc::Document, u32, u32) {
        let (mut doc, id, members) = compact();
        let field = |formula: &str| {
            let mut fields = diacraft_doc::Section::new("Field", None);
            let mut row = diacraft_doc::Row { ix: Some(0), ..diacraft_doc::Row::default() };
            row.cells.insert(
                CellName::new("Value"),
                diacraft_doc::Cell::with_formula(formula, Some(diacraft_doc::Value::from_text("x"))).with_unit("STR"),
            );
            fields.rows.push(Arc::new(row));
            Arc::new(fields)
        };
        let fld = || Some(Arc::new(Text { parts: vec![TextPart::Cp(0), TextPart::Fld { ix: 0, text: Arc::from("x") }], ..Text::default() }));
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let group = Arc::make_mut(page.shapes.get_mut(at.path[0] as usize).unwrap());
        Arc::make_mut(&mut group.sheet).sections.push(field("Prop.Title"));
        group.text = fld();
        // Compact's title member goes (the title is the group's own); its name member moves into the band, its first member.
        let mut name = (*group.children.get(3).unwrap().clone()).clone();
        Arc::make_mut(&mut name.sheet).sections.push(field(&format!("Sheet.{id}!Prop.Name")));
        name.text = fld();
        let mut band = (*group.children.get(0).unwrap().clone()).clone();
        band.kind = ShapeType::Group;
        band.children = ShapeList::from_vec(vec![Arc::new(name)]);
        let frame = (*group.children.get(1).unwrap().clone()).clone();
        group.children = ShapeList::from_vec(vec![Arc::new(band), Arc::new(frame)]);
        (doc, id, members[3])
    }

    fn holds_field(doc: &diacraft_doc::Document, id: u32) -> bool {
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        doc.shape(&at)
            .unwrap()
            .text
            .as_ref()
            .is_some_and(|t| t.parts.iter().any(|p| matches!(p, TextPart::Fld { .. })) && !t.parts.iter().any(|p| matches!(p, TextPart::Chars(_))))
    }

    #[test]
    fn a_home_that_shows_its_word_by_a_field_gets_no_plain_text_and_the_shared_title_is_found_by_its_formula() {
        let (mut doc, id, name) = belt();
        let map = Mapping { identifier: 0, reports_to: 1, name: 0, title: Some(2), properties: vec![] };
        write_fields(&mut doc, 1, id, &table("Ada Lovelace"), &map, 0).unwrap();
        assert!(holds_field(&doc, name) && holds_field(&doc, id), "the name's and the title's fields stay");
        let data = shapedata::read_fields(&doc, 1, id).unwrap();
        assert!(data.fields.iter().any(|f| f.row == "Name" && f.value == "Ada Lovelace"));
        // One column for both lines: the title's field, found by its formula on the group, reads the name.
        let shared = Mapping { identifier: 0, reports_to: 1, name: 0, title: Some(0), properties: vec![] };
        write_fields(&mut doc, 1, id, &table("Grace Hopper"), &shared, 0).unwrap();
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        let formula = diacraft_doc::Resolver::new(&doc)
            .resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::in_row("Field", None, diacraft_doc::RowKey::Ix(0), "Value"))
            .and_then(|r| r.formula.cell.and_then(|c| c.formula.text().map(str::to_owned)));
        assert_eq!(formula.as_deref().map(|f| f.trim_start_matches('=')), Some("Prop.Name"), "{formula:?}");
        assert!(holds_field(&doc, name));
    }

    #[test]
    fn a_name_longer_than_a_card_holds_is_refused_in_words() {
        let (mut doc, id, _) = compact();
        let map = Mapping { identifier: 0, reports_to: 1, name: 0, title: None, properties: vec![] };
        let err = write_fields(&mut doc, 1, id, &table(&"n".repeat(MAX_MEMBER_WORDS + 1)), &map, 0).unwrap_err().to_string();
        assert!(err.contains("512"), "{err}");
    }

    proptest! {
        #[test]
        fn org_import_places_every_row_with_a_terminating_manager_chain_once(
            parents in prop::collection::vec(0u8..24,1..20)
        ) {
            let table = Table {
                headers: vec!["Employee".into(), "Supervisor".into()],
                rows: parents.iter().enumerate().map(|(i,&p)| {
                    let supervisor = if p == 0 { Cell::Blank } else { Cell::Number(f64::from(p)) };
                    vec![Cell::Number((i+1) as f64),supervisor]
                }).collect(),
                blank_formulas: 0,
            };
            let map = Mapping { identifier:0, reports_to:1, name:0, title:None, properties:vec![] };
            let plan = forest(&table,&map).map_err(|e|TestCaseError::fail(e.to_string()))?;
            let mut placed = HashSet::new();
            for branch in plan.branches {
                let mut managers = HashSet::new();
                for row in branch {
                    prop_assert!(placed.insert(row));
                    if let Some(parent) = plan.managers[row] {
                        prop_assert!(managers.contains(&parent));
                    }
                    managers.insert(row);
                }
            }
            for row in 0..parents.len() {
                let mut seen = HashSet::new();
                let mut at = row;
                let cyclic = loop {
                    if !seen.insert(at) {break true;}
                    let Some(&p) = parents.get(at) else {break false};
                    let Some(next) = usize::from(p).checked_sub(1) else {break false};
                    at = next;
                };
                prop_assert_eq!(placed.contains(&row),!cyclic);
            }
        }
    }
}
