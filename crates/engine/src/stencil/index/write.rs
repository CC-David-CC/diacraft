//! The text the generator writes of the index, from the tables. Behind `stencil-tables`, which no shipped program turns on.
//!
//! Every value is read from the tables themselves: each function here runs with the catalogue reading its tables alone (`catalogue::with_tables`), so that a stale or broken index never
//! writes itself again. The same tables give the same text: nothing reads a clock or a machine.

use std::collections::HashSet;

use super::format::{self, Action, Alias, Does, Field, File, Local, Master, Member, Opens, Part, Says, Shown, Size, Stencil, Top, Written};
use crate::draw::actions::{Behaviour, Bound, Dialog, Literal, Local as Cell};
use crate::stencil::catalogue;
use crate::stencil::dress::{FieldDef, FieldKind, PartKind, TextSpec};
use crate::stencil::family::{self, FAMILIES};
use crate::stencil::files;
use crate::stencil::meta::{ActionRow, Catalog, LineMode, Pattern, Size as MetaSize, Sizes, Tiling};
use crate::stencil::store::tables_drops_as_group;
use crate::stencil::{MasterSpec, StencilSpec, Units, drops_filled, scale, stencils};

/// What the generator measured of a stencil's file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileFacts {
    pub name: String,
    pub bytes: u64,
    /// The SHA-256 of the file, in lower-case hexadecimal.
    pub sha256: String,
}

/// The ids of the stencils the index holds a file of: every shipped stencil, in the catalogue's order, and the bundled ones after them.
pub fn ids() -> Vec<&'static str> {
    catalogue::with_tables(|| stencils().iter().map(|s| s.id).chain(files::BUNDLED_SOURCES.iter().map(|source| source.id)).collect())
}

/// The name of the file of the stencil `id` in `crates/engine/stencil-index/`.
pub fn file_name(id: &str) -> String {
    format!("{id}{}", format::EXTENSION)
}

/// The name of the file that gives the order of the stencils.
pub fn order_name() -> &'static str {
    format::ORDER_FILE
}

/// The text of the file that gives the order of the stencils, after a check of what the index cannot hold.
pub fn order_text() -> Result<String, String> {
    catalogue::with_tables(|| {
        check_holds_every_name()?;
        format::write_order(ids())
    })
}

/// The text of the file of the stencil `id`, which is one of [`ids`]: its records, with `file` and `parts`, what the generator measured of its `.diacraft-stencil` file (none for a stencil
/// of the basic set).
pub fn stencil_text(id: &str, file: Option<&FileFacts>, parts: &[files::Part]) -> Result<String, String> {
    let mut record = record(id)?;
    record.file = file.map(|f| File { name: f.name.clone(), bytes: f.bytes, sha256: f.sha256.clone() });
    record.parts = parts_of(parts)?;
    format::write(&record)
}

/// The records of the stencil `id` that the tables give: all but its file and parts.
pub(super) fn record(id: &str) -> Result<Stencil, String> {
    catalogue::with_tables(|| {
        if let Some(source) = files::BUNDLED_SOURCES.iter().find(|source| source.id == id) {
            return Ok(Stencil {
                id: id.to_owned(),
                bundled: true,
                title: source.title.to_owned(),
                folder: source.folder.id.to_owned(),
                shown: files::bundled_master_count(source)?,
                entries: files::bundled_entries(source)?,
                ..Stencil::default()
            });
        }
        let stencil = stencils().iter().find(|s| s.id == id).ok_or_else(|| format!("no stencil `{}`", crate::error::shown(id)))?;
        Ok(stencil_record(stencil))
    })
}

fn stencil_record(stencil: &'static StencilSpec) -> Stencil {
    let former = FAMILIES.iter().flat_map(|f| f.stencil_aliases).filter(|(_, of)| *of == stencil.id);
    Stencil {
        id: stencil.id.to_owned(),
        bundled: false,
        title: stencil.name.to_owned(),
        folder: stencil.folder.id.to_owned(),
        also: stencil.also_in().iter().map(|f| f.id.to_owned()).collect(),
        default_open: stencil.default_open,
        shown: u32::try_from(stencil.shown_masters()).unwrap_or(u32::MAX),
        quick: stencil.default_quick().map(|ids| ids.iter().map(|id| (*id).to_owned()).collect()),
        former_titles: former.map(|(title, _)| (*title).to_owned()).collect(),
        file: None,
        parts: Vec::new(),
        members: stencil.members.iter().map(member_record).collect(),
        masters: stencil.masters().iter().map(master_record).collect(),
        entries: Vec::new(),
    }
}

fn member_record(member: &family::Member) -> Member {
    let context = member.context;
    let (observed_us, observed_metric) = observed(context.and_then(|c| c.sizes));
    Member {
        id: member.id.to_owned(),
        context: context.is_some(),
        layers: context.and_then(|c| c.layers).map(|layers| layers.iter().map(|l| (*l).to_owned()).collect()),
        observed_us,
        observed_metric,
    }
}

fn pair(size: MetaSize) -> Size {
    (size.width, size.height)
}

fn observed(sizes: Option<Sizes>) -> (Option<Size>, Option<Size>) {
    match sizes {
        Some(Sizes::Observed { us, metric }) => (us.map(pair), metric.map(pair)),
        _ => (None, None),
    }
}

fn kind_word(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Swimlane => "swimlane",
        PartKind::Separator => "separator",
        PartKind::Pool => "pool",
        PartKind::Lane => "lane",
    }
}

pub(super) fn pattern_word(pattern: Pattern) -> String {
    let (word, scaled) = match pattern {
        Pattern::Fill { tiling: Tiling::Repeat, scaled } => ("fill-repeat", scaled),
        Pattern::Fill { tiling: Tiling::Centre, scaled } => ("fill-centre", scaled),
        Pattern::Fill { tiling: Tiling::Stretch, scaled } => ("fill-stretch", scaled),
        Pattern::Line { mode: LineMode::Deformed, scaled } => ("line-deformed", scaled),
        Pattern::Line { mode: LineMode::Tiled, scaled } => ("line-tiled", scaled),
        Pattern::Line { mode: LineMode::Stretched, scaled } => ("line-stretched", scaled),
        Pattern::Line { mode: LineMode::Annotated, scaled } => ("line-annotated", scaled),
    };
    format!("{word}{}", if scaled { "-scaled" } else { "" })
}

fn field(def: &FieldDef) -> Field {
    let (kind, items) = match def.kind {
        FieldKind::String => ("string", ""),
        FieldKind::FixedList(items) => ("fixed-list", items),
        FieldKind::Boolean => ("boolean", ""),
        FieldKind::Number => ("number", ""),
        FieldKind::VariableList(items) => ("variable-list", items),
        FieldKind::Date => ("date", ""),
        FieldKind::Currency => ("currency", ""),
    };
    Field {
        row: def.row.to_owned(),
        label: def.label.to_owned(),
        kind: kind.to_owned(),
        items: items.to_owned(),
        value: def.value.to_owned(),
        prompt: def.prompt.to_owned(),
    }
}

fn local(cell: Cell) -> Local {
    match cell {
        Cell::User(name) => Local { property: false, name: name.to_owned() },
        Cell::Prop(name) => Local { property: true, name: name.to_owned() },
    }
}

fn opens(dialog: Dialog) -> Opens {
    match dialog {
        Dialog::ShapeData(rows) => Opens::Data(rows.iter().map(|row| (*row).to_owned()).collect()),
        Dialog::LineEnds => Opens::Ends,
        Dialog::Own(name) => Opens::Own(name.to_owned()),
    }
}

fn written(value: Literal) -> Written {
    match value {
        Literal::Number(n) => Written::Number(n),
        Literal::Bool(on) => Written::Bool(on),
        Literal::Text(text) => Written::Text(text.to_owned()),
    }
}

fn does(behaviour: Behaviour) -> Does {
    match behaviour {
        Behaviour::RestoreDefaultSize => Does::Size,
        Behaviour::Choose { cell, value } => Does::Choose { cell: local(cell), value: written(value) },
        Behaviour::Toggle { cell } => Does::Toggle { cell: local(cell) },
        Behaviour::Step { cell, by, low, high, wrap } => {
            let top = match high {
                Bound::Fixed(n) => Top::Fixed(n),
                Bound::Cell(other) => Top::Of(local(other)),
            };
            Does::Step { cell: local(cell), by, low, top, wrap }
        }
        Behaviour::Open(dialog) => Does::Open(opens(dialog)),
        Behaviour::Run(handler) => Does::Run(handler.key.to_owned()),
        Behaviour::Make(maker) => Does::Make(maker.key.to_owned()),
    }
}

/// The rows of the master's menu that have an effect, as [`Catalog::actions`] holds them.
fn actions_of(catalog: Option<&'static Catalog>) -> Vec<Action> {
    let rows = catalog.map_or(&[][..], |c| c.actions);
    let declared = |row: &ActionRow| row.does.map(|b| Action { row: row.row.to_owned(), formula: row.action.map(str::to_owned), does: does(b) });
    rows.iter().filter_map(declared).collect()
}

/// The text the dress of the master writes on a shape dropped from it.
fn says_of(spec: &MasterSpec) -> Option<Says> {
    match spec.dress()?.text {
        TextSpec::None => None,
        TextSpec::Plain(text) => Some(Says::Words(text.to_owned())),
        TextSpec::Fields(fields) => {
            let shown = fields.iter().map(|f| Shown { chars: f.char_row, text: f.shown.to_owned(), line_after: f.line_after });
            Some(Says::Fields(shown.collect()))
        }
    }
}

fn aliases_of(master: &str) -> Vec<Alias> {
    let held = FAMILIES.iter().flat_map(|f| f.aliases).filter(|a| a.master == master);
    held.map(|a| Alias { key: a.key.to_owned(), scope: a.stencil.map(str::to_owned), searched: a.searched }).collect()
}

fn master_record(spec: &'static MasterSpec) -> Master {
    let (series, ordinal) = spec.written_identity();
    let catalog = spec.catalog();
    let (observed_us, observed_metric) = observed(catalog.map(|c| c.sizes));
    // The size a drop makes, only where the drawing scale makes it another than the family declares.
    let built = |units| Some(spec.size_in(units)).filter(|size| *size != spec.declared_size_in(units));
    let co = |c: crate::stencil::Co| [c.w, c.h, c.min, c.k, c.rad, c.rs];
    Master {
        id: spec.id.to_owned(),
        name: spec.name.to_owned(),
        series,
        ordinal,
        size: (spec.width, spec.height),
        variants: spec.has_unit_sizes().then(|| (spec.declared_size_in(Units::Us), spec.declared_size_in(Units::Metric))),
        built_us: built(Units::Us),
        built_metric: built(Units::Metric),
        hidden: spec.is_hidden(),
        scaled: scale::of(spec, Units::Us).is_some(),
        connector: spec.is_connector(),
        fixed_1d: spec.is_fixed_1d(),
        part: spec.is_part(),
        container: spec.is_container(),
        structure: spec.makes_structure(),
        strip: spec.on_strip(),
        group: spec.is_group(),
        drops_group_us: tables_drops_as_group(spec, Units::Us),
        drops_group_metric: tables_drops_as_group(spec, Units::Metric),
        filled: drops_filled(spec),
        part_kind: spec.part_kind().map(|kind| kind_word(kind).to_owned()),
        points: spec.points.iter().map(|p| [co(p.x), co(p.y)]).collect(),
        ends: spec.look().map(|look| look.numbers()),
        pattern: spec.pattern().map(pattern_word),
        report: spec.report().map(|report| report.id.to_owned()),
        built: spec.built().map(str::to_owned),
        observed_us,
        observed_metric,
        layers: catalog.map_or(&[][..], |c| c.layers).iter().map(|l| (*l).to_owned()).collect(),
        words: catalogue::current().keywords(spec.id).to_owned(),
        aliases: aliases_of(spec.id),
        brings: spec.more.brings.iter().map(|id| (*id).to_owned()).collect(),
        data: spec.page_data().iter().map(field).collect(),
        actions: actions_of(catalog),
        on_drop: catalog.and_then(|c| c.on_drop).map(opens),
        says: says_of(spec),
    }
}

/// An alias is written with the master it means and a former title with its stencil, so one that names none of them would be lost: refused.
fn check_holds_every_name() -> Result<(), String> {
    let masters: HashSet<&str> = stencils().iter().flat_map(|s| s.masters()).map(|m| m.id).collect();
    if let Some(alias) = FAMILIES.iter().flat_map(|f| f.aliases).find(|a| !masters.contains(a.master)) {
        return Err(format!("the alias `{}` means `{}`, which no stencil defines: the index cannot hold it", alias.key, alias.master));
    }
    let titled: HashSet<&str> = stencils().iter().map(|s| s.id).collect();
    if let Some((title, of)) = FAMILIES.iter().flat_map(|f| f.stencil_aliases).find(|(_, of)| !titled.contains(of)) {
        return Err(format!("the title `{title}` names the stencil `{of}`, which is not shipped: the index cannot hold it"));
    }
    Ok(())
}

/// The parts of a stencil's file by master: the number of the part a US page reads and of the one a metric page reads, in the order the masters were first made.
fn parts_of(parts: &[files::Part]) -> Result<Vec<Part>, String> {
    let mut found: Vec<(&str, Option<u32>, Option<u32>)> = Vec::new();
    let mut places = std::collections::HashMap::new();
    for part in parts {
        let at = *places.entry(part.master).or_insert_with(|| {
            found.push((part.master, None, None));
            found.len().saturating_sub(1)
        });
        let Some((_, us, metric)) = found.get_mut(at) else { continue };
        match part.units {
            Units::Us => *us = Some(part.number),
            Units::Metric => *metric = Some(part.number),
        }
    }
    found
        .into_iter()
        .map(|(master, us, metric)| match (us, metric) {
            (Some(us), Some(metric)) => Ok(Part { master: master.to_owned(), us, metric }),
            _ => Err(format!("the file has a part for one page's units alone of `{master}`")),
        })
        .collect()
}
