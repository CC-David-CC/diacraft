//! The generic cloud family inside: every master's glyph and its credit, the import keys and what they reach, the names, the forms
//! and the builds. The specs' own numbers are checked through the commands in `tests/it/cloud_stencils.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Lookup, Master, RowKey, Sheet, TextPart};

use super::build::{Form, badge_lines, form_of, glyph_rows, lines_of, runs, tile_rows};
use super::import::{rows, target_of};
use super::{BLUE, HUES, STENCILS, glyph_of, hue_of, keywords};
use crate::iconset::IconSeg;
use crate::stencil::catalogue::{current, simple};
use crate::stencil::{
    MAX_ROWS, MasterSpec, Units, all_masters, builtin_of_master, builtin_stencil, ensure_master_in, find_master, stencil_of_imported,
};

/// Every master of the family, Cloud General's first, in DiaCraft's order.
fn every() -> Vec<&'static MasterSpec> {
    let general = builtin_stencil("cloud").expect("Cloud General is shipped").masters().iter();
    general.chain(STENCILS.iter().flat_map(|s| s.masters().iter())).collect()
}

/// The cell a sheet holds itself at `addr`.
fn held<'a>(sheet: &'a Sheet, addr: &CellAddr) -> Option<&'a Cell> {
    match sheet.lookup(addr) {
        Lookup::Found(cell) => Some(cell),
        Lookup::Missing | Lookup::Deleted => None,
    }
}

/// The words of a text: its runs of letters and digits, in lower case.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase).collect()
}

/// The providers' names and the reference app's maker's, which no name, tooltip or search word holds (each spec's V2).
fn providers() -> [&'static str; 4] {
    ["aws", "amazon", "azure", concat!("micro", "soft")]
}

#[test]
fn the_family_holds_743_masters_in_18_stencils_each_with_its_glyph_in_words_and_a_tabler_outline() {
    let all = every();
    assert_eq!(all.len(), 743);
    assert_eq!(STENCILS.len() + 1, 18);
    for stencil in STENCILS.iter() {
        assert!(builtin_stencil(stencil.id).is_some(), "{} is shipped", stencil.id);
    }
    let mut icons = BTreeSet::new();
    for m in &all {
        let glyph = glyph_of(m).unwrap_or_else(|| panic!("{}: no glyph", m.id));
        assert!(glyph.words.split(' ').count() >= 2, "{}: the glyph in words", m.id);
        assert!(glyph.icon.id.starts_with("tabler."), "{}", m.id);
        icons.insert(glyph.icon.id);
    }
    assert_eq!(icons.len(), 487, "the published outlines the family draws");
    let ids: BTreeSet<&str> = all.iter().map(|m| m.id).collect();
    assert_eq!(ids.len(), 743, "every id once");
}

#[test]
fn every_tabler_outline_the_family_draws_has_its_credit_row() {
    let credits = include_str!("../../../../../ATTRIBUTION.md");
    for m in every() {
        let stem = glyph_of(m).unwrap().icon.id.trim_start_matches("tabler.");
        let row = format!("| `assets/icons/tabler/outline/{stem}.svg` | Paweł Kuna (Tabler Icons) |");
        assert!(credits.contains(&row), "{}: {stem} has its row", m.id);
    }
}

#[test]
fn the_import_file_holds_1542_keys_929_mapped_to_the_743_built_masters_and_613_to_none() {
    let all: Vec<_> = rows().collect();
    assert_eq!(all.len(), 1_542);
    assert_eq!(all.iter().filter(|r| r.target.is_some()).count(), 929);
    assert_eq!(all.iter().filter(|r| r.target.is_none()).count(), 613);
    let targets: BTreeSet<&str> = all.iter().filter_map(|r| r.target).collect();
    let built: BTreeSet<&str> = every().iter().map(|m| m.id).collect();
    assert_eq!(targets, built, "every built master is the target of a key, and no key names another");
    for row in &all {
        assert!(row.size_mm.0 > 0.0 && row.size_mm.1 > 0.0, "{row:?}");
    }
}

#[test]
fn every_key_resolves_to_its_generic_master_or_to_none() {
    for row in rows() {
        let size = Some((row.size_mm.0 / 25.4, row.size_mm.1 / 25.4));
        assert_eq!(target_of(row.key, size), Some(row.target), "a key of the file");
        if let Some(id) = row.target {
            assert!(find_master(id).is_some_and(|m| m.id == id), "{id} is built");
        }
    }
}

#[test]
fn a_name_two_sets_give_two_kinds_is_told_apart_by_the_size_of_the_drawings_master() {
    assert_eq!(target_of("Error", Some((0.48, 0.48))), Some(Some("cloud.error")));
    assert_eq!(target_of("Error", Some((0.8, 0.8))), Some(Some("cloud-status.error")));
    assert_eq!(target_of("Table", Some((0.5, 0.5))), Some(Some("cloud-databases.table")));
    assert_eq!(target_of("Table", Some((0.48, 0.48))), Some(Some("cloud-storage.table-storage")));
    assert_eq!(target_of("Mobile", Some((0.38, 0.48))), Some(Some("cloud.mobile-client")));
    assert_eq!(target_of("Mobile", Some((0.5, 0.5))), Some(Some("cloud-devtools.mobile")));
    // A drawing's second master of a name carries a number; case, hyphens and spaces do not count.
    assert_eq!(target_of("error.12", Some((0.8, 0.8))), Some(Some("cloud-status.error")));
    assert_eq!(target_of("  ERROR ", Some((0.8, 0.8))), Some(Some("cloud-status.error")));
    assert_eq!(target_of("Region", None), Some(Some("cloud-groups.region")));
    assert_eq!(target_of("A name no set holds", None), None);
    // A key that holds a dot and a number of its own is found as it is.
    for row in rows().filter(|r| r.key.rsplit_once('.').is_some_and(|(_, n)| n.bytes().all(|b| b.is_ascii_digit()))) {
        assert!(target_of(row.key, None).is_some(), "a key with a number of its own");
    }
    assert_eq!(target_of(&"x".repeat(1_000), None), None);
}

/// A master another program made: a copy of the built-in master `like` (for its size), named `name`, with an identity of its own.
fn foreign(like: &str, name: &str, guid: Option<&str>) -> Master {
    let mut doc = Document::new_blank();
    let id = ensure_master_in(&mut doc, find_master(like).unwrap(), Units::Metric).unwrap();
    let mut master = Master::clone(doc.master(id).unwrap());
    master.name_u = Some(Arc::from(name));
    master.name = Some(Arc::from(name));
    master.unique_id = guid.map(Arc::from);
    master.raw = Default::default();
    master
}

#[test]
fn a_drawings_master_named_by_a_key_at_its_size_links_to_the_generic_master_and_one_mapped_to_none_or_of_another_size_to_nothing() {
    let mapped = rows().find(|r| r.target == Some("cloud-containers.container-instance")).unwrap();
    assert_eq!(mapped.size_mm, (12.7, 12.7), "a master of 0.5 inch");
    let other = "{00000000-0000-4000-8000-000000000123}";
    let linked = builtin_of_master(&foreign("cloud-compute.instance", mapped.key, Some(other))).unwrap();
    assert_eq!(linked.id, "cloud-containers.container-instance");
    assert_eq!(stencil_of_imported(&foreign("cloud-compute.instance", mapped.key, None)), Some("cloud-containers"));
    // A master of the key's name and another size is another set's: a network diagram's box of that name is no cloud master.
    assert!(builtin_of_master(&foreign("rectangle", mapped.key, None)).is_none());
    assert!(stencil_of_imported(&foreign("rectangle", mapped.key, None)).is_none());
    // A key that maps to none links to nothing, at its size too.
    let none = rows().find(|r| r.target.is_none() && r.size_mm == (20.32, 20.32)).unwrap();
    assert!(builtin_of_master(&foreign("cloud-status.cancelled", none.key, None)).is_none());
    assert!(stencil_of_imported(&foreign("cloud-status.cancelled", none.key, None)).is_none());
    // A master of a name only, with no shape, links to nothing.
    let bare = Master { name_u: Some(Arc::from(mapped.key)), ..Master::default() };
    assert!(builtin_of_master(&bare).is_none());
    // A copy of a built-in master is found by its identity, whatever its name.
    let rectangle = find_master("rectangle").unwrap();
    let copy = foreign("rectangle", mapped.key, Some(&rectangle.guid_for(crate::stencil::Units::Us)));
    assert_eq!(builtin_of_master(&copy).map(|m| m.id), Some("rectangle"));
}

/// The marks a key holds: its words that hold a digit or a capital past their first letter (a product's code or its joined name), and the providers'
/// names, each holding a letter. A key's plain words are DiaCraft's words too; its marks are the reference's alone.
fn marks(key: &str) -> Vec<String> {
    key.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| {
            w.chars().any(|c| c.is_ascii_alphabetic())
                && (w.chars().any(|c| c.is_ascii_digit())
                    || w.chars().skip(1).any(|c| c.is_ascii_uppercase())
                    || providers().contains(&w.to_ascii_lowercase().as_str()))
        })
        .map(str::to_ascii_lowercase)
        .collect()
}

#[test]
fn no_key_is_a_name_an_id_or_a_search_word_and_no_mark_of_a_key_is_a_word_of_the_family() {
    let catalogue = current();
    let mut names = BTreeSet::new();
    let mut name_words = BTreeSet::new();
    for m in all_masters() {
        names.insert(simple(m.name));
        names.insert(simple(m.id));
        name_words.extend(words(m.name));
    }
    // What the family says of its masters besides their names: the search words and the glyphs' words.
    let said: Vec<String> = every().iter().flat_map(|m| [catalogue.keywords(m.id).to_owned(), glyph_of(m).unwrap().words.to_owned()]).collect();
    let said_words: BTreeSet<String> = said.iter().flat_map(|t| words(t)).collect();
    let said_text = format!(" {} ", said.iter().map(|t| words(t).join(" ")).collect::<Vec<_>>().join(" | "));
    let mut own = BTreeSet::new();
    for row in rows() {
        if names.contains(&simple(row.key)) {
            // A key that is a DiaCraft name ("Region", "Database") is found by the name, as any name is.
            continue;
        }
        assert!(find_master(row.key).is_none(), "a key finds no master");
        let own_marks: Vec<String> = marks(row.key).into_iter().filter(|w| !name_words.contains(w)).collect();
        if words(row.key).len() > 1 && !own_marks.is_empty() {
            assert!(!said_text.contains(&format!(" {} ", words(row.key).join(" "))), "a key is a phrase of a search word or a glyph");
        }
        own.extend(own_marks);
    }
    assert!(own.len() > 150, "the keys' marks: {}", own.len());
    let leaked = own.iter().filter(|w| said_words.contains(*w)).count();
    assert_eq!(leaked, 0, "no mark of a key is a search word or a glyph's word");
}

#[test]
fn no_name_tooltip_or_search_word_of_the_family_holds_a_providers_name() {
    let banned = providers();
    let mut texts: Vec<(String, String)> = Vec::new();
    for m in every() {
        texts.push((m.id.to_owned(), m.name.to_owned()));
        texts.push((m.id.to_owned(), keywords(m.id).to_owned()));
        texts.push((m.id.to_owned(), glyph_of(m).unwrap().words.to_owned()));
    }
    texts.push(("cloud".to_owned(), builtin_stencil("cloud").unwrap().name.to_owned()));
    for s in STENCILS.iter() {
        texts.push((s.id.to_owned(), s.name.to_owned()));
    }
    for (id, text) in texts {
        for w in words(&text) {
            assert!(!banned.contains(&w.as_str()), "{id}: a provider's name");
        }
    }
    assert_eq!(builtin_stencil("cloud").unwrap().name, "Cloud General");
}

#[test]
fn every_master_has_search_words_and_the_family_answers_only_for_its_own() {
    for m in every() {
        assert!(!keywords(m.id).is_empty(), "{}", m.id);
    }
    assert_eq!(keywords("rectangle"), "");
    assert_eq!(keywords("cloud-ai.no-such-master"), "");
}

#[test]
fn the_forms_and_hues_of_the_masters() {
    let form = |id: &str| form_of(find_master(id).unwrap());
    assert_eq!(form("cloud-status.cancelled"), Form::Tile);
    assert_eq!(form("cloud-status.cancelled-outline"), Form::Outline);
    assert_eq!(form("cloud-compute.instance"), Form::Tile);
    assert_eq!(form("cloud-groups.region"), Form::Container { tinted: true, badge: true });
    assert_eq!(form("cloud-groups.cloud-2"), Form::Container { tinted: false, badge: true });
    assert_eq!(form("cloud-groups.group-container"), Form::Container { tinted: true, badge: false });
    assert_eq!(form("cloud-groups.group-container-2"), Form::Container { tinted: false, badge: false });
    assert_eq!(hue_of(find_master("cloud-status.success-blue").unwrap()), BLUE);
    let hues: BTreeSet<(u8, u8, u8)> = HUES.iter().map(|(_, h)| *h).collect();
    assert_eq!(hues.len(), HUES.len(), "one hue for each stencil");
    assert_eq!(lines_of("Container"), 1);
    assert_eq!(lines_of("Managed container orchestration"), 2);
    assert_eq!(lines_of("Security information and event management"), 3);
}

#[test]
fn the_tile_is_one_closed_run_and_every_glyph_and_badge_keeps_to_the_caps() {
    let tile = tile_rows();
    assert_eq!(tile.first().unwrap().row_type.as_deref(), Some("RelMoveTo"));
    assert_eq!(tile.last().unwrap().row_type.as_deref(), Some("RelLineTo"));
    assert_eq!(tile.iter().filter(|r| r.row_type.as_deref() == Some("RelMoveTo")).count(), 1);
    for m in every() {
        let glyph = glyph_of(m).unwrap();
        let drawn = runs(glyph.icon);
        let made = glyph_rows(&drawn, 1, MAX_ROWS - tile.len());
        let moves = made.iter().filter(|r| r.row_type.as_deref() == Some("RelMoveTo")).count();
        assert_eq!(moves, drawn.len(), "{}: every run is drawn", m.id);
        let badge: usize = badge_lines(glyph.icon).iter().map(Vec::len).sum();
        assert!(badge <= MAX_ROWS / 2, "{}: {badge}", m.id);
    }
}

#[test]
fn a_dot_of_an_icon_is_drawn_as_a_short_line_and_the_other_runs_as_they_are() {
    let icon = glyph_of(find_master("cloud-management.savings-plan").unwrap()).unwrap().icon;
    let drawn = runs(icon);
    assert_eq!(drawn.len(), icon.paths.len());
    let dots = drawn.iter().filter(|r| matches!(r.segs.as_slice(), [IconSeg::Line(x, _)] if (x - r.start.0 - 1e-3).abs() < 1e-9)).count();
    assert_eq!(dots, 2, "the two dots of the percent sign");
}

#[test]
fn every_master_builds_in_both_units_with_its_picture_name_and_handle_and_a_container_its_role() {
    for m in every() {
        for units in [Units::Us, Units::Metric] {
            let mut doc = Document::new_blank();
            let id = ensure_master_in(&mut doc, m, units).unwrap();
            let shape = doc.master(id).unwrap().shapes.get(0).unwrap();
            let geometry = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
            let parts = shape.text.as_ref().map(|t| t.parts.as_slice()).unwrap_or_default();
            let text: String = parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(c.as_ref()) } else { None }).collect();
            assert_eq!(text, m.name, "{}: the name is the text", m.id);
            assert!(geometry <= 8, "{}: {geometry} sections, the eight a tile reads", m.id);
            let handle = held(&shape.sheet, &CellAddr::in_row("Control", None, RowKey::name("TextPosition"), "X")).is_some();
            match form_of(m) {
                Form::Container { tinted, badge } => {
                    assert_eq!(geometry, 2 + usize::from(tinted) + usize::from(badge), "{}", m.id);
                    assert!(!handle, "{}: a container has no handle", m.id);
                    let kind =
                        held(&shape.sheet, &CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value")).and_then(|c| c.value.clone());
                    assert_eq!(kind.as_ref().map(|v| v.text().to_owned()).as_deref(), Some("Container"), "{}", m.id);
                }
                _ => {
                    assert_eq!(geometry, 2, "{}: the tile and the glyph", m.id);
                    assert!(handle, "{}: the Reposition Text handle", m.id);
                }
            }
            assert!(!shape.sheet.sections.iter().any(|s| s.name.as_str() == "Property"), "{}: no Shape Data", m.id);
            assert!(!shape.sheet.sections.iter().any(|s| s.name.as_str() == "Actions"), "{}: no menu item", m.id);
        }
    }
}
