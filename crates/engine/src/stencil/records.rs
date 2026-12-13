//! The stencils of the index as the catalogue lists them: every built-in stencil outside the basic set is a descriptor made of its record, with
//! no outline, no dress and no table behind it. What a command asks of such a master (its size, whether it is a connector, its connection points, its layers) is answered from the
//! record, and its drawing comes from its stencil's file (`store.rs`). The basic set is the tables'.
//!
//! Made once, when first asked, and leaked, as the descriptors of the tables are static.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::dress::{FieldDef, FieldKind, More};
use super::family::Member;
use super::meta::{Size, Sizes};
use super::store::BASIC_SET;
use super::{MasterSpec, Outline, StencilSpec, index, shipped_stencils, tree};

/// The stencils of the index that a listing shows, in its order; `None` for a build whose index cannot be read (the generator's own, after a conflict).
pub(super) fn stencils() -> Option<&'static [StencilSpec]> {
    static MADE: LazyLock<Option<Vec<StencilSpec>>> =
        LazyLock::new(|| Some(index::records()?.iter().filter(|record| !record.bundled).filter_map(stencil_of).collect()));
    MADE.as_deref()
}

fn stencil_of(record: &'static index::Stencil) -> Option<StencilSpec> {
    if BASIC_SET.contains(&record.id.as_str()) {
        return shipped_stencils().iter().find(|stencil| stencil.id == record.id).copied();
    }
    let masters: &'static [MasterSpec] = Vec::leak(record.masters.iter().map(master_of).collect());
    let also: &'static [&'static tree::Folder] = Vec::leak(record.also.iter().filter_map(|id| tree::by_id(id)).collect());
    let quick: Option<&'static [&'static str]> = record.quick.as_ref().map(|ids| &*Vec::leak(ids.iter().map(String::as_str).collect::<Vec<_>>()));
    let members: &'static [Member] = Vec::leak(record.members.iter().map(|member| Member::of(&member.id)).collect());
    Some(StencilSpec {
        id: &record.id,
        name: &record.title,
        folder: tree::by_id(&record.folder)?,
        also,
        masters,
        default_open: record.default_open,
        quick,
        members,
    })
}

fn master_of(record: &'static index::Master) -> MasterSpec {
    MasterSpec {
        id: &record.id,
        name: &record.name,
        width: record.size.0,
        height: record.size.1,
        identity: (record.series, record.ordinal),
        outline: Outline::Record(record),
        points: &[],
        more: &More::NONE,
    }
}

/// The sizes a source gives that make no variant, as the record holds them; `None` for none.
pub(super) fn observed(us: Option<index::Size>, metric: Option<index::Size>) -> Option<Sizes> {
    let size = |(width, height): index::Size| Size { width, height };
    (us.is_some() || metric.is_some()).then(|| Sizes::Observed { us: us.map(size), metric: metric.map(size) })
}

/// The Shape Data rows a drop of the master of `record` puts on the page.
pub(super) fn page_data(record: &'static index::Master) -> &'static [FieldDef] {
    static ROWS: LazyLock<HashMap<&'static str, Vec<FieldDef>>> = LazyLock::new(|| {
        let masters = index::records().unwrap_or_default().iter().flat_map(|stencil| stencil.masters.iter());
        let mut rows = HashMap::new();
        for master in masters.filter(|master| !master.data.is_empty()) {
            rows.entry(master.id.as_str()).or_insert_with(|| master.data.iter().map(field_of).collect());
        }
        rows
    });
    ROWS.get(record.id.as_str()).map_or(&[][..], Vec::as_slice)
}

fn field_of(field: &'static index::Field) -> FieldDef {
    let kind = match field.kind.as_str() {
        "fixed-list" => FieldKind::FixedList(&field.items),
        "boolean" => FieldKind::Boolean,
        "number" => FieldKind::Number,
        "variable-list" => FieldKind::VariableList(&field.items),
        "date" => FieldKind::Date,
        "currency" => FieldKind::Currency,
        _ => FieldKind::String,
    };
    FieldDef { row: &field.row, label: &field.label, kind, value: &field.value, prompt: &field.prompt }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;
    use crate::stencil::{self, Units, builtin_stencil, catalogue, drops_as_group, drops_filled, line_ends, master_json, observed_json};

    const UNITS: [Units; 2] = [Units::Us, Units::Metric];

    /// What a command or a listing asks of a descriptor, as one text: two descriptors that give the same text answer the same.
    fn asked(m: &MasterSpec, of: &str) -> String {
        let mut text = format!(
            "{} {} {} {} points {} offsets {:?} {:?}\n",
            m.id,
            m.name,
            m.width,
            m.height,
            m.point_count(),
            m.connection_offsets(),
            m.connection_offsets_at(2.5, 0.75)
        );
        let flags = [
            m.is_connector(),
            m.is_fixed_1d(),
            m.is_hidden(),
            m.is_part(),
            m.is_container(),
            m.makes_structure(),
            m.on_strip(),
            m.is_group(),
            m.has_unit_sizes(),
            m.is_pattern_only(),
            m.is_scaled(),
            drops_filled(m),
        ];
        text.push_str(&format!("flags {flags:?} kind {:?}\n", m.part_kind()));
        for units in UNITS {
            text.push_str(&format!(
                "{units:?} size {:?} declared {:?} guid {} group {}\n",
                m.size_in(units),
                m.declared_size_in(units),
                m.guid_for(units),
                drops_as_group(m, units)
            ));
        }
        text.push_str(&format!("identities {:?} written {:?} ends {:?}\n", m.identities(), m.written_identity(), m.ends()));
        text.push_str(&format!("pattern {:?} observed {:?}\n", m.pattern(), m.observed_sizes()));
        text.push_str(&format!("layers {:?} in {:?}\n", m.layers_in(None), m.layers_in(Some(of))));
        let data: Vec<String> = m.page_data().iter().map(|f| format!("{f:?}")).collect();
        text.push_str(&format!("page data {data:?}\n"));
        text.push_str(&format!("report {:?} built {:?}\n", m.report().map(|r| r.id), m.built()));
        text.push_str(&format!("listed {}\n", master_json(m)));
        text
    }

    /// Every stencil the program lists is made of the index, and every question it answers it answers as the tables do: for every master of every stencil.
    #[test]
    fn a_descriptor_of_the_index_answers_as_the_tables_for_every_master() {
        let records = catalogue::from_records();
        let ids: Vec<&str> = records.stencils().iter().map(|s| s.id).collect();
        assert_eq!(ids, stencil::stencils().iter().map(|s| s.id).collect::<Vec<_>>(), "the same stencils in the same order");
        let mut compared = 0_usize;
        for made in records.stencils() {
            let tables = builtin_stencil(made.id).unwrap();
            let told = |s: &StencilSpec| {
                (
                    s.id,
                    s.name,
                    s.folder.id,
                    s.also_in().iter().map(|f| f.id).collect::<Vec<_>>(),
                    s.default_open,
                    s.default_quick().map(<[_]>::to_vec),
                    s.feeds_strip(),
                    s.masters().len(),
                    records.listed(s).map(|m| m.id).collect::<Vec<_>>(),
                )
            };
            let held = told(made);
            let wanted = (
                tables.id,
                tables.name,
                tables.folder.id,
                tables.also_in().iter().map(|f| f.id).collect::<Vec<_>>(),
                tables.default_open,
                tables.default_quick().map(<[_]>::to_vec),
                tables.feeds_strip(),
                tables.masters().len(),
                tables.listed().map(|m| m.id).collect::<Vec<_>>(),
            );
            assert_eq!(held, wanted, "{}", made.id);
            for (m, table) in records.listed(made).zip(tables.listed()) {
                assert_eq!(asked(m, made.id), asked(table, made.id), "{} in {}", m.id, made.id);
                let member = records.membership(made.id, m.id).map(|b| (b.layers, b.sizes.and_then(observed_json)));
                let wanted = catalogue::current().membership(made.id, m.id).map(|b| (b.layers, b.sizes.and_then(observed_json)));
                assert_eq!(member, wanted, "{} in {}", m.id, made.id);
                compared += 1;
            }
        }
        assert!(compared > 6_000, "{compared}");
    }

    /// A build without the tables keeps the basic set and its line ends as tables, and no other descriptor holds a drawing of its own.
    #[test]
    fn only_the_basic_set_and_the_line_ends_hold_a_drawing_of_their_own() {
        for stencil in catalogue::from_records().stencils() {
            for master in stencil.masters() {
                assert_eq!(master.record().is_none(), BASIC_SET.contains(&stencil.id), "{}: {}", stencil.id, master.id);
            }
        }
        assert!(line_ends::MASTERS.iter().all(|m| m.record().is_none()));
    }
}
