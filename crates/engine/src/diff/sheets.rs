//! The cells of two sheets against each other: which cells differ in **value**, the kind each is told in, and how it is shown.
//!
//! A cell is compared where the drawing's sheets give it (the shape's own cell, else its master's or its style's), so a value a style gives where the other drawing held it on the shape is no
//! change. A cell with the same formula on both sides that works out to another value is **derived** and is not listed (the cell it follows is), but for the frame cells of a shape.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Resolver, Row, RowKey, Section, Sheet, SheetRef, ValueKind};
use diacraft_units::Unit;

use super::show::{listed_values, shown};
use super::{Kind, Walk};
use crate::check::Class;
use crate::check::cells::{self, Same, Tables, class_of, is_default, kind_of, own_formula, same_formula};
use crate::check::compare::pair_keyed;
use crate::check::meter::Stop;

/// The steps one lookup of what the sheets above a cell give is charged.
const RESOLVE_STEPS: usize = 16;

/// What sheet is being compared, which says the kind each cell is told in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Shape,
    PageSheet,
    Style,
    Master,
    Layer,
}

/// One cell (or row, or section) that differs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CellChange {
    pub(super) kind: Kind,
    /// The cell, or the section it is in, named as the ShapeSheet names it.
    pub(super) name: String,
    pub(super) was: Option<String>,
    pub(super) now: Option<String>,
    /// For a row of Shape Data, a User cell or a hyperlink: the row, as `Prop.Cost`. One item is made for each row.
    pub(super) row: Option<String>,
}

/// Where the cells of a map are: the sheets, the section and the row.
#[derive(Clone, Copy)]
struct Where<'p> {
    sheets: &'p (SheetRef, SheetRef),
    section: Option<(&'p str, Option<u32>)>,
    row: Option<&'p RowKey>,
}

/// Where a cell is.
struct Place<'p> {
    at: Where<'p>,
    name: &'p str,
}

impl Place<'_> {
    fn addr(&self) -> CellAddr {
        match (self.at.section, self.at.row) {
            (None, _) => CellAddr::direct(self.name),
            (Some((section, ix)), None) => CellAddr::in_section(section, ix, self.name),
            (Some((section, ix)), Some(row)) => CellAddr::in_row(section, ix, row.clone(), self.name),
        }
    }
}

/// What a cell reads as on one side.
struct Look<'d> {
    value: Option<&'d str>,
    formula: Option<&'d str>,
}

/// The cells directly under a sheet that give a shape its place, size and turn: always judged by value, derived or not.
fn is_frame(name: &str) -> bool {
    matches!(name, "PinX" | "PinY" | "Width" | "Height" | "Angle" | "FlipX" | "FlipY" | "BeginX" | "BeginY" | "EndX" | "EndY")
}

/// What the sheets above a cell give it on one side: the value and the formula. A cell nothing gives a shape is what the root style gives it.
fn effective<'a>(resolver: &Resolver<'a>, sheet: &SheetRef, addr: &CellAddr) -> (Option<&'a str>, Option<&'a str>) {
    let given = |sheet: &SheetRef| {
        resolver
            .resolve(sheet, addr)
            .map(|resolved| (resolved.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text()), resolved.formula.cell.and_then(own_formula)))
            .unwrap_or((None, None))
    };
    let own = given(sheet);
    if own.0.is_none() && !matches!(sheet, SheetRef::Style(_)) {
        let root = given(&SheetRef::Style(0));
        return (root.0, own.1.or(root.1));
    }
    own
}

/// The name a section is told by: a `Geometry` section by its number from 1.
pub(super) fn section_label(name: &str, ix: Option<u32>) -> String {
    match (name, ix) {
        ("Geometry", Some(ix)) => format!("Geometry{}", ix.saturating_add(1)),
        _ => name.to_owned(),
    }
}

/// The name a row is told by: `Prop.Cost`, `User.Note`, `Hyperlink.Site`.
fn row_label(section: &str, key: Option<&RowKey>, position: usize) -> String {
    let prefix = match section {
        "Property" => "Prop",
        other => other,
    };
    let key = match key {
        Some(RowKey::Name(name)) => name.to_string(),
        Some(RowKey::Ix(ix)) => ix.to_string(),
        None => position.to_string(),
    };
    format!("{prefix}.{key}")
}

/// Whether a section's rows are told one by one (an item for each): Shape Data, User cells and hyperlinks.
fn row_kind(kind: Kind) -> bool {
    matches!(kind, Kind::Data | Kind::User | Kind::Hyperlinks)
}

/// The cell of a row that is the row's value to a person.
fn primary_cell(section: &str) -> &'static str {
    match section {
        "Hyperlink" => "Address",
        _ => "Value",
    }
}

/// The kind a cell of a shape is told in, by the section it is in and its name.
fn shape_kind(section: Option<&str>, name: &str) -> Kind {
    match section {
        Some("Geometry" | "Connection") => Kind::Geometry,
        Some("Property") => Kind::Data,
        Some("User") => Kind::User,
        Some("Hyperlink") => Kind::Hyperlinks,
        Some("Character" | "Paragraph" | "Tabs") => Kind::TextFormat,
        Some("Field") => Kind::Text,
        Some("FillGradient" | "LineGradient") => Kind::Format,
        Some("Layer") => Kind::Layers,
        Some(_) => Kind::Other,
        None => match name {
            "PinX" | "PinY" | "BeginX" | "BeginY" | "EndX" | "EndY" => Kind::Moved,
            "Width" | "Height" | "LocPinX" | "LocPinY" => Kind::Resized,
            "Angle" => Kind::Rotated,
            "FlipX" | "FlipY" => Kind::Flipped,
            "LayerMember" => Kind::Layers,
            "LeftMargin" | "RightMargin" | "TopMargin" | "BottomMargin" | "VerticalAlign" | "TextBkgnd" | "TextBkgndTrans" | "DefaultTabStop"
            | "TextDirection" | "TxtPinX" | "TxtPinY" | "TxtLocPinX" | "TxtLocPinY" | "TxtWidth" | "TxtHeight" | "TxtAngle" => Kind::TextFormat,
            _ if name.starts_with("Lock") => Kind::Protection,
            _ if [
                "Fill",
                "Line",
                "Shdw",
                "ShapeShdw",
                "Quick",
                "Glow",
                "SoftEdge",
                "Bevel",
                "Reflection",
                "Sketch",
                "Rounding",
                "BeginArrow",
                "EndArrow",
            ]
            .iter()
            .any(|prefix| name.starts_with(prefix)) =>
            {
                Kind::Format
            }
            _ => match class_of(None, name) {
                Class::StyleContent | Class::LineEnds | Class::Gradients => Kind::Format,
                Class::TextFormatting => Kind::TextFormat,
                _ => Kind::Other,
            },
        },
    }
}

/// The kind a cell is told in for the sheet being compared.
fn kind_for(mode: Mode, section: Option<&str>, name: &str) -> Kind {
    match mode {
        Mode::Shape => shape_kind(section, name),
        Mode::PageSheet => Kind::PageSetup,
        Mode::Style => Kind::Styles,
        Mode::Master => Kind::Masters,
        Mode::Layer => Kind::LayerList,
    }
}

/// What a comparison of two sheets is told besides the sheets: the page's unit for lengths, and the names of the layers each side's page holds (by place), for `LayerMember`.
pub(super) struct SheetCtx<'a> {
    pub(super) mode: Mode,
    pub(super) unit: Unit,
    pub(super) layers: Option<(&'a [String], &'a [String])>,
}

impl<'d> Walk<'d> {
    /// Whether the value text `old` and `new` are one value for a cell of `kind`, **reading the face and colour tables the pair needs** ([`cells::needs`]), made once for each drawing and
    /// charged a step for each entry first.
    fn same_value(&self, kind: ValueKind, old: &str, new: &str) -> Result<Same, Stop> {
        let needs = cells::needs(kind, old, new);
        if needs.faces.0 && self.old.faces.get().is_none() {
            self.step(self.old.doc.fonts.len())?;
            self.old.faces.get_or_init(|| cells::FaceTable::of(self.old.doc));
        }
        if needs.faces.1 && self.new.faces.get().is_none() {
            self.step(self.new.doc.fonts.len())?;
            self.new.faces.get_or_init(|| cells::FaceTable::of(self.new.doc));
        }
        if needs.colours.0 && self.old.colours.get().is_none() {
            self.step(self.old.doc.colors.len())?;
            self.old.colours.get_or_init(|| cells::ColourTable::of(self.old.doc));
        }
        if needs.colours.1 && self.new.colours.get().is_none() {
            self.step(self.new.doc.colors.len())?;
            self.new.colours.get_or_init(|| cells::ColourTable::of(self.new.doc));
        }
        let tables = Tables { faces: (self.old.faces.get(), self.new.faces.get()), colours: (self.old.colours.get(), self.new.colours.get()) };
        Ok(cells::same_value(tables, kind, old, new))
    }

    /// What a cell of the older drawing and a cell of the newer one read as, the sheets above them asked where a side holds no value (a step each, [`RESOLVE_STEPS`]).
    fn looks<'a>(&self, place: &Place<'_>, old: Option<&'a Cell>, new: Option<&'a Cell>) -> Result<(Look<'a>, Look<'a>), Stop>
    where
        'd: 'a,
    {
        let addr = place.addr();
        let one = |side: &super::Side<'d>, sheet: &SheetRef, own: Option<&'a Cell>| -> Result<Look<'a>, Stop> {
            let value = own.and_then(|c| c.value.as_ref()).map(|v| v.text());
            let formula = own.and_then(own_formula);
            if value.is_some() {
                return Ok(Look { value, formula });
            }
            self.step(RESOLVE_STEPS)?;
            let (given, given_formula) = effective(&side.resolver, sheet, &addr);
            Ok(Look { value: given, formula: formula.or(given_formula) })
        };
        Ok((one(&self.old, &place.at.sheets.0, old)?, one(&self.new, &place.at.sheets.1, new)?))
    }

    /// One cell of the older sheet against the cell of the newer one at its place (`None`: the sheet holds none). → the change, or `None` when the two are the same.
    fn cell_change(&self, ctx: &SheetCtx<'_>, place: &Place<'_>, old: Option<&Cell>, new: Option<&Cell>) -> Result<Option<CellChange>, Stop> {
        self.step(1)?;
        let Some(sample) = new.or(old) else { return Ok(None) };
        let section_name = place.at.section.map(|(name, _)| name);
        let value_kind = kind_of(section_name, place.name, sample);
        let (a, b) = self.looks(place, old, new)?;
        let differs = match (a.value, b.value) {
            (None, None) => false,
            (Some(x), None) => !is_default(value_kind, x),
            (None, Some(y)) => !is_default(value_kind, y),
            (Some(x), Some(y)) => self.same_value(value_kind, x, y)? == Same::No,
        };
        let kind = kind_for(ctx.mode, section_name, place.name);
        // A row told one by one names its cell; any other cell names the section it is in.
        let row = place.at.row.filter(|_| row_kind(kind)).map(|key| row_label(section_name.unwrap_or(""), Some(key), 0));
        let name = match (place.at.section, row.is_some()) {
            (None, _) | (Some(_), true) => place.name.to_owned(),
            (Some((section, ix)), false) => section_label(section, ix),
        };
        let show = |text: Option<&str>| text.map(|t| shown(value_kind, t, ctx.unit));
        if differs {
            // A cell with the same formula on both sides works out to another value because something it names changed: the cause is listed, not the cell (but for a shape's frame).
            let derived = match (old.and_then(own_formula), new.and_then(own_formula)) {
                (Some(x), Some(y)) => same_formula(x, y) != Same::No,
                _ => false,
            };
            let frame = ctx.mode == Mode::Shape && place.at.section.is_none() && is_frame(place.name);
            if derived && !frame {
                return Ok(None);
            }
            return Ok(Some(CellChange { kind, name, was: show(a.value), now: show(b.value), row }));
        }
        if self.req.formulas {
            let formulas = match (a.formula, b.formula) {
                (None, None) => false,
                (Some(x), Some(y)) => same_formula(x, y) == Same::No,
                _ => true,
            };
            if formulas {
                let name = match place.at.section {
                    None => place.name.to_owned(),
                    Some((section, ix)) => format!("{}.{}", section_label(section, ix), place.name),
                };
                return Ok(Some(CellChange {
                    kind: Kind::Formula,
                    name,
                    was: a.formula.map(|f| super::show::plain(f, super::show::VALUE_CHARS)),
                    now: b.formula.map(|f| super::show::plain(f, super::show::VALUE_CHARS)),
                    row: None,
                }));
            }
        }
        Ok(None)
    }

    /// The cells of two cell maps, the cell names of both, against each other.
    fn cell_maps(
        &self,
        ctx: &SheetCtx<'_>,
        at: Where<'_>,
        old: &diacraft_doc::Cells,
        new: &diacraft_doc::Cells,
        into: &mut Vec<CellChange>,
    ) -> Result<(), Stop> {
        self.step(old.len().saturating_add(new.len()))?;
        for (name, cell) in old {
            if name.as_str().starts_with("ODF") {
                continue;
            }
            let place = Place { at, name: name.as_str() };
            if let Some(change) = self.cell_change(ctx, &place, Some(cell), new.get(name))? {
                into.push(change);
            }
        }
        for (name, cell) in new {
            if old.contains_key(name) || name.as_str().starts_with("ODF") {
                continue;
            }
            let place = Place { at, name: name.as_str() };
            if let Some(change) = self.cell_change(ctx, &place, None, Some(cell))? {
                into.push(change);
            }
        }
        Ok(())
    }

    /// The change a row only one side holds is: for a row told one by one its value, else the section it is in.
    fn lone_row(&self, ctx: &SheetCtx<'_>, section: &Section, row: &Row, position: usize, is_new: bool, into: &mut Vec<CellChange>) {
        let section_name = section.name.as_str();
        let kind = kind_for(ctx.mode, Some(section_name), "");
        let key = row.key(section_name);
        if row_kind(kind) {
            let primary =
                row.cells.get(primary_cell(section_name)).and_then(|c| c.value.as_ref()).map(|v| shown(ValueKind::Text, v.text(), ctx.unit));
            let value = primary.or_else(|| Some(String::new()));
            into.push(CellChange {
                kind,
                name: primary_cell(section_name).to_owned(),
                was: if is_new { None } else { value.clone() },
                now: if is_new { value } else { None },
                row: Some(row_label(section_name, key.as_ref(), position)),
            });
        } else {
            let how = if is_new { "added" } else { "removed" };
            into.push(CellChange { kind, name: format!("{} ({how})", section_label(section_name, section.ix)), was: None, now: None, row: None });
        }
    }

    /// The sections of two sheets against each other: sections paired by name and `IX`, their cells and rows compared; a section or a row only one side holds is one change.
    fn section_changes(
        &self,
        ctx: &SheetCtx<'_>,
        sheets: &(SheetRef, SheetRef),
        old: &Sheet,
        new: &Sheet,
        into: &mut Vec<CellChange>,
    ) -> Result<(), Stop> {
        self.step(old.sections.len().saturating_add(new.sections.len()))?;
        let (pairs, taken) =
            pair_keyed(&old.sections, &new.sections, |s: &Arc<Section>| if s.del { None } else { Some((s.name.as_str().to_owned(), s.ix)) });
        for (place, section) in old.sections.iter().enumerate() {
            if section.del {
                continue;
            }
            // The Layer section of a page sheet is the page's list of layers, told by its own comparison.
            if ctx.mode == Mode::PageSheet && section.name.as_str() == "Layer" {
                continue;
            }
            let name = section.name.as_str();
            match pairs.get(place).copied().flatten().and_then(|at| new.sections.get(at)) {
                None => {
                    let kind = kind_for(ctx.mode, Some(name), "");
                    if row_kind(kind) {
                        for (position, row) in section.rows.iter().enumerate().filter(|(_, row)| !row.del) {
                            self.lone_row(ctx, section, row, position, false, into);
                        }
                    } else {
                        into.push(CellChange {
                            kind,
                            name: format!("{} (removed)", section_label(name, section.ix)),
                            was: None,
                            now: None,
                            row: None,
                        });
                    }
                }
                Some(found) => {
                    let at = Where { sheets, section: Some((name, section.ix)), row: None };
                    self.cell_maps(ctx, at, &section.cells, &found.cells, into)?;
                    self.row_changes(ctx, sheets, section, found, into)?;
                }
            }
        }
        for (at, section) in new.sections.iter().enumerate() {
            if section.del || taken.get(at).copied().unwrap_or(false) {
                continue;
            }
            if ctx.mode == Mode::PageSheet && section.name.as_str() == "Layer" {
                continue;
            }
            let name = section.name.as_str();
            let kind = kind_for(ctx.mode, Some(name), "");
            if row_kind(kind) {
                for (position, row) in section.rows.iter().enumerate().filter(|(_, row)| !row.del) {
                    self.lone_row(ctx, section, row, position, true, into);
                }
            } else {
                into.push(CellChange { kind, name: format!("{} (added)", section_label(name, section.ix)), was: None, now: None, row: None });
            }
        }
        Ok(())
    }

    /// The rows of two paired sections: paired by key, the n-th of a key against the n-th (a row with no key by its place).
    fn row_changes(
        &self,
        ctx: &SheetCtx<'_>,
        sheets: &(SheetRef, SheetRef),
        old: &Section,
        new: &Section,
        into: &mut Vec<CellChange>,
    ) -> Result<(), Stop> {
        self.step(old.rows.len().saturating_add(new.rows.len()))?;
        let name = old.name.as_str();
        let key_of = |rows: &[Arc<Row>]| -> Vec<Option<RowKey>> {
            rows.iter()
                .enumerate()
                .map(|(position, row)| if row.del { None } else { row.key(name).or_else(|| u32::try_from(position).ok().map(RowKey::Ix)) })
                .collect()
        };
        let (old_keys, new_keys) = (key_of(&old.rows), key_of(&new.rows));
        let old_places: Vec<usize> = (0..old.rows.len()).collect();
        let new_places: Vec<usize> = (0..new.rows.len()).collect();
        let (pairs, taken) = self.pair_rows(&old_places, &old_keys, &new_places, &new_keys);
        for (position, row) in old.rows.iter().enumerate() {
            if row.del {
                continue;
            }
            match pairs.get(position).copied().flatten().and_then(|at| new.rows.get(at)) {
                None => self.lone_row(ctx, old, row, position, false, into),
                Some(found) => {
                    let key = old_keys.get(position).cloned().flatten();
                    let at = Where { sheets, section: Some((name, old.ix)), row: key.as_ref() };
                    self.cell_maps(ctx, at, &row.cells, &found.cells, into)?;
                }
            }
        }
        for (position, row) in new.rows.iter().enumerate() {
            if row.del || taken.get(position).copied().unwrap_or(false) {
                continue;
            }
            self.lone_row(ctx, new, row, position, true, into);
        }
        Ok(())
    }

    /// The rows of the older list paired with those of the newer by their own keys: the n-th of a key against the n-th.
    fn pair_rows(
        &self,
        old_places: &[usize],
        old_keys: &[Option<RowKey>],
        new_places: &[usize],
        new_keys: &[Option<RowKey>],
    ) -> (Vec<Option<usize>>, Vec<bool>) {
        let mut queues: std::collections::HashMap<&RowKey, std::collections::VecDeque<usize>> = std::collections::HashMap::new();
        for at in new_places {
            if let Some(Some(key)) = new_keys.get(*at) {
                queues.entry(key).or_default().push_back(*at);
            }
        }
        let mut taken = vec![false; new_places.len()];
        let pairs = old_places
            .iter()
            .map(|at| {
                let key = old_keys.get(*at)?.as_ref()?;
                let found = queues.get_mut(key)?.pop_front()?;
                if let Some(slot) = taken.get_mut(found) {
                    *slot = true;
                }
                Some(found)
            })
            .collect();
        (pairs, taken)
    }

    /// The cells of two rows of the page sheet's `Layer` section: a layer paired by name against the other drawing's.
    pub(super) fn layer_row_changes(
        &self,
        ctx: &SheetCtx<'_>,
        sheets: &(SheetRef, SheetRef),
        old: &Row,
        new: &Row,
        into: &mut Vec<CellChange>,
    ) -> Result<(), Stop> {
        let at = Where { sheets, section: Some(("Layer", None)), row: None };
        self.cell_maps(ctx, at, &old.cells, &new.cells, into)
    }

    /// Every cell, section and row of two sheets compared: the changes, in the order they were found.
    pub(super) fn sheet_changes(&self, ctx: &SheetCtx<'_>, sheets: &(SheetRef, SheetRef), old: &Sheet, new: &Sheet) -> Result<Vec<CellChange>, Stop> {
        self.step(1)?;
        let mut into = Vec::new();
        self.cell_maps(ctx, Where { sheets, section: None, row: None }, &old.cells, &new.cells, &mut into)?;
        self.section_changes(ctx, sheets, old, new, &mut into)?;
        if ctx.mode == Mode::Shape {
            self.link_changes(ctx, old, new, &mut into);
            self.layer_changes(ctx, &mut into);
        }
        Ok(into)
    }

    /// The styles a shape follows, by name: a shape that follows another style is a change of format.
    fn link_changes(&self, _ctx: &SheetCtx<'_>, old: &Sheet, new: &Sheet, into: &mut Vec<CellChange>) {
        let name_of = |doc: &diacraft_doc::Document, id: Option<u32>| -> Option<String> {
            let id = id?;
            let style = doc.style(id)?;
            Some(style.name_u.as_deref().or(style.name.as_deref()).unwrap_or("").to_owned())
        };
        for (label, a, b) in [
            ("Line style", old.links.line, new.links.line),
            ("Fill style", old.links.fill, new.links.fill),
            ("Text style", old.links.text, new.links.text),
        ] {
            let (was, now) = (name_of(self.old.doc, a), name_of(self.new.doc, b));
            if was != now {
                into.push(CellChange { kind: Kind::Format, name: label.to_owned(), was, now, row: None });
            }
        }
    }

    /// The layers a shape is on: by the layers' names, so a drawing that numbers its layers anew is no change.
    fn layer_changes(&self, ctx: &SheetCtx<'_>, into: &mut Vec<CellChange>) {
        let Some((old_names, new_names)) = ctx.layers else { return };
        // The change in the raw `LayerMember` cell, if any, was told by its value: replace it by the change in the names.
        let Some(at) = into.iter().position(|c| c.kind == Kind::Layers && c.name == "LayerMember") else { return };
        let names = |text: Option<&String>, table: &[String]| -> Vec<String> {
            let mut out: Vec<String> = text
                .map(|t| {
                    t.split(';')
                        .filter_map(|part| part.trim().parse::<usize>().ok())
                        .map(|ix| table.get(ix).cloned().unwrap_or_else(|| ix.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            out.sort();
            out
        };
        let Some(change) = into.get(at) else { return };
        let (was, now) = (names(change.was.as_ref(), old_names), names(change.now.as_ref(), new_names));
        if was == now {
            into.remove(at);
        } else if let Some(change) = into.get_mut(at) {
            change.was = Some(was.join(", "));
            change.now = Some(now.join(", "));
        }
    }
}

/// The items of one kind of a shape's changes, made one for each row (Shape Data, User cells, hyperlinks) or one for the kind: `(item, was, now)`.
pub(super) fn gather(changes: &[CellChange], kind: Kind) -> Vec<(String, Option<String>, Option<String>)> {
    let mine: Vec<&CellChange> = changes.iter().filter(|c| c.kind == kind).collect();
    if mine.is_empty() {
        return Vec::new();
    }
    if row_kind(kind) {
        // One item for each row, in the order the rows were found: its value, or the first cell of it that differs. The rows are found by label in one table.
        let mut rows: Vec<(String, Option<String>, Option<String>, bool)> = Vec::new();
        let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for change in &mine {
            let Some(label) = change.row.clone() else { continue };
            let primary = change.name == "Value" || change.name == "Address";
            match index.get(&label).copied().and_then(|at| rows.get_mut(at)) {
                Some(row) => {
                    if primary && !row.3 {
                        row.1 = change.was.clone();
                        row.2 = change.now.clone();
                        row.3 = true;
                    }
                }
                None => {
                    let item =
                        if primary || change.was.is_none() || change.now.is_none() { label.clone() } else { format!("{label}.{}", change.name) };
                    index.insert(label, rows.len());
                    rows.push((item, change.was.clone(), change.now.clone(), primary));
                }
            }
        }
        return rows.into_iter().map(|(item, was, now, _)| (item, was, now)).collect();
    }
    let mut names: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for change in &mine {
        if seen.insert(change.name.as_str()) {
            names.push(change.name.clone());
        }
    }
    // The values of the cells that differ, in the order of the names, when each change names a cell with values on both sides.
    let valued: Vec<&CellChange> = mine.iter().copied().filter(|c| c.was.is_some() || c.now.is_some()).collect();
    let was: Vec<String> = valued.iter().map(|c| c.was.clone().unwrap_or_else(|| "none".to_owned())).collect();
    let now: Vec<String> = valued.iter().map(|c| c.now.clone().unwrap_or_else(|| "none".to_owned())).collect();
    let (was, now) = if valued.is_empty() { (None, None) } else { (Some(listed_values(&was)), Some(listed_values(&now))) };
    vec![(super::show::listed(&names), was, now)]
}
