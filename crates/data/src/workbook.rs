use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_opc::xml::{self, El, Node};
use diacraft_opc::{Limits, Package, Rel, XmlLimits};

use crate::dates::{builtin_is_date, code_is_date, serial_date};
use crate::range::{Address, Area, named_area};
use crate::{
    Cell, Choice, Error, MAX_CELL_BYTES, MAX_CELL_STYLES, MAX_CELLS, MAX_DEFINED_NAMES, MAX_ROWS, MAX_SHEETS, MAX_TABLE_TEXT_BYTES, SourceKind,
};

fn xml_limits() -> XmlLimits {
    XmlLimits { max_depth: 48, max_nodes: 1_000_000, max_attr_bytes: MAX_CELL_BYTES }
}

fn part(pkg: &Package, path: &str, root: &'static str) -> Result<El, Error> {
    let bytes = pkg.part(path).ok_or(Error::Invalid("missing workbook part"))?;
    let tree = xml::parse_with(bytes, &xml_limits())?;
    if !tree.is(root) {
        return Err(Error::Invalid("unexpected workbook XML root"));
    }
    Ok(tree)
}

fn relationship(rel: &Rel, kind: &str) -> bool {
    rel.ty.rsplit_once('/').is_some_and(|(namespace, local)| {
        local == kind
            && matches!(
                namespace,
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships" | "http://purl.oclc.org/ooxml/officeDocument/relationships"
            )
    })
}

pub(crate) struct Workbook {
    package: Package,
    sheets: Vec<String>,
    selections: Vec<(usize, Option<Area>)>,
    values: Values,
}

/// What a cell's value is read with beside its own element.
#[derive(Default)]
struct Values {
    shared: Vec<Arc<str>>,
    /// For each cell style (`cellXfs` entry of the styles part), whether its number format shows a date.
    date_styles: Vec<bool>,
    /// Serial dates count from 1904-01-01 (`workbookPr date1904`).
    date1904: bool,
}

impl Workbook {
    pub fn open(bytes: &[u8]) -> Result<(Self, Vec<Choice>), Error> {
        let limits = Limits {
            max_parts: 1024,
            max_package_bytes: 32 << 20,
            max_part_bytes: 16 << 20,
            max_ratio: 512,
            max_part_name_bytes: 1024,
            max_package_xml_bytes: 1 << 20,
            max_package_xml_nodes: 16_384,
            max_relationships: 1024,
            max_content_type_entries: 1024,
            xml: xml_limits(),
        };
        let package = Package::read(bytes, &limits)?;
        let root = package.rels("/")?;
        let wb_path = root
            .items
            .iter()
            .find(|r| relationship(r, "officeDocument"))
            .and_then(|r| r.target.as_deref())
            .ok_or(Error::Invalid("missing internal workbook relationship"))?;
        let book = part(&package, wb_path, "workbook")?;
        let rels = package.rels(wb_path)?;
        let mut sheets = Vec::new();
        let mut choices = Vec::new();
        let mut selections = Vec::new();
        let list = book.child("sheets").ok_or(Error::Invalid("missing workbook sheets"))?;
        let mut names = HashSet::new();
        for (index, el) in list.children_named("sheet").enumerate() {
            if index >= MAX_SHEETS {
                return Err(Error::Limit("sheets"));
            }
            let name = source_name(el)?;
            if !names.insert(name.to_ascii_lowercase()) {
                return Err(Error::Invalid("duplicate worksheet name"));
            }
            let rel = el.attr_local("id").and_then(|id| rels.get(id)).ok_or(Error::Invalid("missing sheet relationship"))?;
            if relationship(rel, "worksheet") {
                let target = rel.target.as_ref().ok_or(Error::Invalid("external worksheet"))?;
                if package.part(target).is_none() {
                    return Err(Error::Invalid("missing worksheet part"));
                }
                selections.push((sheets.len(), None));
                sheets.push(target.clone());
                choices.push(Choice { name: name.to_owned(), kind: SourceKind::Worksheet, sheet: Some(name.to_owned()), scope: None });
            }
        }
        if sheets.is_empty() {
            return Err(Error::Invalid("no worksheets"));
        }
        let date1904 = book.child("workbookPr").and_then(|p| p.attr("date1904")).is_some_and(|v| matches!(v.trim(), "1" | "true"));
        let mut workbook = Self { package, sheets, selections, values: Values { date1904, ..Values::default() } };
        workbook.add_names(&book, list, &mut choices)?;
        if let Some(rel) = rels.items.iter().find(|r| relationship(r, "styles")) {
            let tree = part(&workbook.package, rel.target.as_deref().ok_or(Error::Invalid("external style part"))?, "styleSheet")?;
            workbook.values.date_styles = date_styles(&tree)?;
        }
        if let Some(rel) = rels.items.iter().find(|r| relationship(r, "sharedStrings")) {
            let tree = part(&workbook.package, rel.target.as_deref().ok_or(Error::Invalid("external string table"))?, "sst")?;
            for item in tree.children_named("si") {
                if workbook.values.shared.len() == MAX_CELLS {
                    return Err(Error::Limit("shared strings"));
                }
                workbook.values.shared.push(rich_text(item)?);
            }
        }
        Ok((workbook, choices))
    }

    fn add_names(&mut self, book: &El, sheets: &El, choices: &mut Vec<Choice>) -> Result<(), Error> {
        let Some(names) = book.child("definedNames") else { return Ok(()) };
        for (index, el) in names.children_named("definedName").enumerate() {
            if index >= MAX_DEFINED_NAMES {
                return Err(Error::Limit("defined names"));
            }
            let name = source_name(el)?;
            if matches!(el.attr("hidden"), Some("1" | "true")) || name.starts_with("_xlnm.") {
                continue;
            }
            let Some((sheet, area)) = named_area(&el.text()) else { continue };
            let Some(index) = choices.iter().take(self.sheets.len()).position(|c| c.name.eq_ignore_ascii_case(&sheet)) else { continue };
            let scope = match el.attr("localSheetId") {
                Some(id) => {
                    let scope =
                        id.parse::<usize>().ok().and_then(|i| sheets.children_named("sheet").nth(i)).ok_or(Error::Invalid("unknown name scope"))?;
                    Some(source_name(scope)?.to_owned())
                }
                None => None,
            };
            self.selections.push((index, Some(area)));
            choices.push(Choice { name: name.to_owned(), kind: SourceKind::NamedRange, sheet: Some(sheet), scope });
        }
        Ok(())
    }

    /// The rows of a selection, and how many of its cells hold a formula with no saved result.
    pub fn rows(&self, index: usize) -> Result<(Vec<Vec<Cell>>, usize), Error> {
        let (sheet, area) = self.selections.get(index).ok_or(Error::Selection)?;
        self.sheet_rows(*sheet, *area)
    }

    /// As [`Workbook::rows`], for the rectangle `area` of the worksheet that is selection `index`.
    pub fn area_rows(&self, index: usize, area: Area) -> Result<(Vec<Vec<Cell>>, usize), Error> {
        let (sheet, _) = self.selections.get(index).ok_or(Error::Selection)?;
        self.sheet_rows(*sheet, Some(area))
    }

    fn sheet_rows(&self, sheet: usize, area: Option<Area>) -> Result<(Vec<Vec<Cell>>, usize), Error> {
        let path = self.sheets.get(sheet).ok_or(Error::Selection)?;
        let tree = part(&self.package, path, "worksheet")?;
        let data = tree.child("sheetData").ok_or(Error::Invalid("missing worksheet data"))?;
        read_rows(data, area, &self.values)
    }
}

/// Which cell styles show a date: the number format each `cellXfs` entry names, built in or written in `numFmts`.
fn date_styles(tree: &El) -> Result<Vec<bool>, Error> {
    let mut written = HashMap::new();
    if let Some(formats) = tree.child("numFmts") {
        for (index, el) in formats.children_named("numFmt").enumerate() {
            if index >= MAX_CELL_STYLES {
                return Err(Error::Limit("number formats"));
            }
            let id = el.attr("numFmtId").and_then(|v| v.trim().parse::<u32>().ok());
            if let (Some(id), Some(code)) = (id, el.attr("formatCode")) {
                written.insert(id, code_is_date(code));
            }
        }
    }
    let mut styles = Vec::new();
    if let Some(list) = tree.child("cellXfs") {
        for xf in list.children_named("xf") {
            if styles.len() == MAX_CELL_STYLES {
                return Err(Error::Limit("cell styles"));
            }
            let id = xf.attr("numFmtId").and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0);
            styles.push(written.get(&id).copied().unwrap_or_else(|| builtin_is_date(id)));
        }
    }
    Ok(styles)
}

fn source_name(el: &El) -> Result<&str, Error> {
    let name = el.attr("name").filter(|s| !s.is_empty()).ok_or(Error::Invalid("missing source name"))?;
    if name.len() > 1024 {
        return Err(Error::Limit("source name bytes"));
    }
    Ok(name)
}

fn rich_text(parent: &El) -> Result<Arc<str>, Error> {
    let mut text = String::new();
    for child in parent.elements() {
        let run = if child.is("t") {
            Some(child)
        } else if child.is("r") {
            child.child("t")
        } else {
            None
        };
        if let Some(t) = run {
            append_value(t, &mut text)?;
        }
    }
    Ok(text.into())
}

fn append_value(el: &El, value: &mut String) -> Result<(), Error> {
    for node in &el.children {
        if let Node::Text(s) | Node::CData(s) = node {
            if s.len() > MAX_CELL_BYTES - value.len() {
                return Err(Error::Limit("cell text bytes"));
            }
            value.push_str(s);
        }
    }
    Ok(())
}

/// A cell's value, and whether it is a formula with no saved result, which reads as blank. A formula is never evaluated.
fn cell_value(el: &El, values: &Values) -> Result<(Cell, bool), Error> {
    let kind = el.attr("t").unwrap_or("n");
    if kind == "inlineStr" {
        let inline = el.child("is").ok_or(Error::Invalid("missing inline string"))?;
        return Ok((Cell::Text(rich_text(inline)?), false));
    }
    let formula = el.child("f").is_some();
    let Some(value) = el.child("v") else {
        return Ok((Cell::Blank, formula));
    };
    let mut raw = String::new();
    append_value(value, &mut raw)?;
    // A program that did not calculate may write an empty value beside the formula. An empty text result is a text.
    if formula && kind != "str" && raw.trim().is_empty() {
        return Ok((Cell::Blank, true));
    }
    let cell = match kind {
        "str" => Cell::Text(raw.into()),
        "d" => Cell::Date(raw.into()),
        "e" => Cell::Error(raw.into()),
        "b" => match raw.trim() {
            "1" | "true" => Cell::Boolean(true),
            "0" | "false" => Cell::Boolean(false),
            _ => return Err(Error::Invalid("invalid boolean cell")),
        },
        "n" => {
            let number = raw.trim().parse::<f64>().ok().filter(|n| n.is_finite()).ok_or(Error::Invalid("invalid numeric cell"))?;
            // A workbook holds a date as a number, and says that it is one by the cell's style.
            let style = el.attr("s").map_or(Some(0), |s| s.trim().parse::<usize>().ok());
            let dated = style.and_then(|i| values.date_styles.get(i)).copied().unwrap_or(false);
            match dated.then(|| serial_date(number, values.date1904)).flatten() {
                Some(date) => Cell::Date(date.into()),
                None => Cell::Number(number),
            }
        }
        "s" => raw
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|i| values.shared.get(i))
            .cloned()
            .map(Cell::Text)
            .ok_or(Error::Invalid("invalid shared string index"))?,
        _ => return Err(Error::Invalid("unknown cell type")),
    };
    Ok((cell, false))
}

fn read_rows(data: &El, selected: Option<Area>, book: &Values) -> Result<(Vec<Vec<Cell>>, usize), Error> {
    if let Some(area) = selected {
        area.dimensions()?;
    }
    let mut used: Option<Area> = None;
    let mut values = Vec::new();
    let mut last_row = 0usize;
    let mut n_cells = 0usize;
    let mut text_bytes = 0usize;
    let mut blank_formulas = 0usize;
    for (index, row) in data.children_named("row").enumerate() {
        if index >= MAX_ROWS {
            return Err(Error::Limit("worksheet rows"));
        }
        let number = match row.attr("r") {
            Some(r) => r.parse().map_err(|_| Error::Invalid("invalid worksheet row"))?,
            None => last_row + 1,
        };
        if number <= last_row || number > 1_048_576 {
            return Err(Error::Invalid("invalid worksheet row order or number"));
        }
        last_row = number;
        let mut last_col = 0usize;
        for cell in row.children_named("c") {
            n_cells += 1;
            if n_cells > MAX_CELLS {
                return Err(Error::Limit("worksheet cells"));
            }
            let a = match cell.attr("r") {
                Some(r) => Address::parse(r).ok_or(Error::Invalid("invalid cell address"))?,
                None => Address { row: number, col: last_col + 1 },
            };
            if a.row != number || a.col <= last_col || a.col > 16_384 {
                return Err(Error::Invalid("invalid cell address or order"));
            }
            last_col = a.col;
            if selected.is_some_and(|area| !area.contains(a)) {
                continue;
            }
            let (value, uncalculated) = cell_value(cell, book)?;
            blank_formulas += usize::from(uncalculated);
            // Formatting-only cells do not extend the data rectangle in a whole-sheet selection. A formula with no saved result
            // reads as blank but is data: it keeps its place.
            if selected.is_none() && matches!(value, Cell::Blank) && !uncalculated {
                continue;
            }
            let bounds = used.get_or_insert(Area { first: a, last: a });
            bounds.extend(a);
            bounds.dimensions()?;
            text_bytes += value.text_bytes();
            if text_bytes > MAX_TABLE_TEXT_BYTES {
                return Err(Error::Limit("selected cell text bytes"));
            }
            values.push((a, value));
        }
    }
    let used = used.ok_or(Error::Empty)?;
    let area = selected.unwrap_or(used);
    let (height, width) = area.dimensions()?;
    let mut rows = vec![vec![Cell::Blank; width]; height];
    for (address, value) in values {
        let slot = rows
            .get_mut(address.row - area.first.row)
            .and_then(|r| r.get_mut(address.col - area.first.col))
            .ok_or(Error::Invalid("cell outside selection"))?;
        *slot = value;
    }
    Ok((rows, blank_formulas))
}
