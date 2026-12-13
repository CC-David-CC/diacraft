//! The `UniqueID` DiaCraft gives a master it makes: the reference app keeps only the first three groups of it, so those must tell every master apart.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master};

use super::{guid_text, prefix_key, unique_id_of};
use crate::stencil::{self, MasterSpec, Outline, SIDES, bring, ensure_master, find_master, line_ends};

/// Every master DiaCraft can make: the shipped ones and the hidden line ends.
fn every_master() -> Vec<&'static MasterSpec> {
    stencil::all_masters().chain(line_ends::MASTERS.iter()).collect()
}

/// A text that is a GUID as DiaCraft writes one: braces, five groups, upper-case hexadecimal digits, version 4, variant 8 to B.
fn assert_v4_form(text: &str) {
    assert_eq!(text.len(), 38, "{text}");
    for (i, c) in text.char_indices() {
        match i {
            0 => assert_eq!(c, '{', "{text}"),
            37 => assert_eq!(c, '}', "{text}"),
            9 | 14 | 19 | 24 => assert_eq!(c, '-', "{text}"),
            _ => assert!(c.is_ascii_digit() || ('A'..='F').contains(&c), "{text}: `{c}` at {i}"),
        }
    }
    assert_eq!(text.as_bytes().get(15), Some(&b'4'), "version 4: {text}");
    assert!(matches!(text.as_bytes().get(20), Some(b'8' | b'9' | b'A' | b'B')), "variant: {text}");
}

fn spec_of(width: f64, identity: (u16, u16)) -> MasterSpec {
    MasterSpec {
        id: "test.unique",
        name: "Unique",
        width,
        height: 1.0,
        identity,
        outline: Outline::Ellipse,
        points: &SIDES,
        more: &stencil::dress::More::NONE,
    }
}

#[test]
fn every_master_has_a_unique_id_of_its_own_in_its_first_three_groups_and_keeps_its_base_id() {
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    let all = every_master();
    assert!(all.len() > 150, "the whole catalogue is looked at: {}", all.len());
    for spec in all {
        let unique = spec.unique_id();
        assert_v4_form(&unique);
        assert_ne!(unique, spec.guid(), "{}: the UniqueID is not the BaseID's text", spec.id);
        if let Some(other) = seen.insert(prefix_key(&unique), spec.id) {
            panic!("{} and {other} have one UniqueID in the reference app's view: {unique}", spec.id);
        }
        let master = stencil::build_master(spec, 1);
        assert_eq!(master.unique_id.as_deref(), Some(unique.as_str()), "{}: the master has it", spec.id);
        // A master with a US and a metric size has the BaseID of its US variant in a US drawing; every other master has its one identity.
        assert_eq!(
            master.raw.get("BaseID"),
            Some(spec.guid_for(stencil::Units::Us).as_str()),
            "{}: the BaseID is the master's fixed identity",
            spec.id
        );
    }
}

#[test]
fn the_same_master_has_the_same_unique_id_whatever_its_place_and_a_changed_master_has_another() {
    // A series no stencil has: the catalogue knows a master by its identity (`Catalog` sizes), and series 1 is Basic Shapes', whose rectangle has sizes of its own.
    let (a, again, wider, moved) = (spec_of(1.0, (0xFFFE, 1)), spec_of(1.0, (0xFFFE, 1)), spec_of(2.0, (0xFFFE, 1)), spec_of(1.0, (0xFFFE, 2)));
    assert_eq!(a.unique_id(), again.unique_id(), "the same master, the same UniqueID");
    // The `ID` a drawing gives a master is no part of what the master holds.
    assert_eq!(unique_with_id(&a, 1), unique_with_id(&a, 77));
    assert_ne!(prefix_key(&a.unique_id()), prefix_key(&wider.unique_id()), "a master that holds another size");
    assert_ne!(prefix_key(&a.unique_id()), prefix_key(&moved.unique_id()), "another ordinal");
    assert_eq!(a.guid(), wider.guid(), "the BaseID is the identity, and it stays");
}

fn unique_with_id(spec: &MasterSpec, id: u32) -> String {
    stencil::build_master(spec, id).unique_id.as_deref().unwrap().to_owned()
}

#[test]
fn the_same_built_in_master_gets_one_unique_id_in_every_drawing() {
    let spec = find_master("process").unwrap();
    let (mut one, mut two) = (Document::new_blank(), Document::new_blank());
    ensure_master(&mut two, find_master("rectangle").unwrap()).unwrap();
    let (id_one, id_two) = (ensure_master(&mut one, spec).unwrap(), ensure_master(&mut two, spec).unwrap());
    assert_ne!(id_one, id_two, "the drawings number their masters their own way");
    let (a, b) = (one.master(id_one).unwrap(), two.master(id_two).unwrap());
    assert_eq!((a.unique_id.as_deref(), a.raw.get("BaseID")), (b.unique_id.as_deref(), b.raw.get("BaseID")));
}

#[test]
fn a_guid_text_is_of_the_form_version_4_variant_a_and_is_made_of_the_bits_given() {
    for (hi, lo) in [(0_u64, 0_u64), (u64::MAX, u64::MAX), (0x0123_4567_89AB_CDEF, 0xFEDC_BA98_7654_3210), (1, 1)] {
        assert_v4_form(&guid_text(hi, lo));
    }
    // The first three groups are the first 60 bits of `hi`, with the version in the third group.
    assert_eq!(guid_text(0x0123_4567_89AB_CDEF, 0), "{01234567-89AB-4CDE-8000-000000000000}");
    // The fourth and fifth groups are `lo`'s 62 bits after the variant.
    assert_eq!(guid_text(0, 0x3FFF_FFFF_FFFF_FFFF), "{00000000-0000-4000-BFFF-FFFFFFFFFFFF}");
    assert_ne!(guid_text(1, 0), guid_text(0, 1));
}

#[test]
fn the_first_three_groups_of_a_text_are_what_the_reference_app_keeps_of_it() {
    assert_eq!(prefix_key("{d1ac0001-0000-4000-8000-000000000001}"), "{D1AC0001-0000-4000");
    assert_eq!(prefix_key("  {D1AC0001-0000-4000-8E40-00608CF305B2} "), "{D1AC0001-0000-4000");
    assert_eq!(prefix_key("{D1AC0001-0000-4000-8000-000000000001}"), prefix_key("{D1AC0001-0000-4000-8E40-00608CF305B2}"));
    assert_ne!(prefix_key("{D1AC0001-0000-4000-8000-000000000001}"), prefix_key("{D1AC0002-0000-4000-8000-000000000001}"));
    // A text that is no GUID of five groups is its own key, whole.
    assert_eq!(prefix_key("{q-z}"), "{Q-Z}");
    assert_eq!(prefix_key(" Box "), "BOX");
    assert_eq!(prefix_key(""), "");
    assert_eq!(prefix_key("{A-B-C}"), "{A-B-C}");
}

/// A master of a document, with the `UniqueID` and `BaseID` given.
fn master(id: u32, unique: &str, base: &str) -> Master {
    let mut m = Master { id, name: Some(Arc::from(format!("M{id}").as_str())), unique_id: Some(Arc::from(unique)), ..Master::default() };
    m.raw.push("BaseID", base);
    m
}

#[test]
fn a_renewed_unique_id_is_unique_in_its_first_three_groups_among_every_master_of_the_drawing() {
    // A drawing that holds a master whose UniqueID starts like the copy's (the reference app takes the two for one master).
    let mut doc = Document::new_blank();
    doc.add_master(master(1, "{D1AC0001-0000-4000-8E40-00608CF305B2}", "{B-1}")).unwrap();
    let taken = bring::unique_id_for(&doc, Some("{D1AC0001-0000-4000-8000-000000000007}")).unwrap();
    assert_ne!(prefix_key(&taken), prefix_key("{D1AC0001-0000-4000-8E40-00608CF305B2}"), "{taken}");
    assert_v4_form(&taken);
    // One the drawing holds nothing like is kept as it was.
    let free = bring::unique_id_for(&doc, Some("{D1AC0002-0000-4000-8000-000000000007}")).unwrap();
    assert_eq!(&*free, "{D1AC0002-0000-4000-8000-000000000007}");
    // Copy after copy of one source: each renewal differs from every master the drawing holds.
    let mut ids = vec![prefix_key("{D1AC0001-0000-4000-8E40-00608CF305B2}")];
    for n in 2..40_u32 {
        let next = bring::unique_id_for(&doc, Some("{D1AC0001-0000-4000-8000-000000000007}")).unwrap();
        assert!(!ids.contains(&prefix_key(&next)), "copy {n}: {next}");
        ids.push(prefix_key(&next));
        doc.add_master(master(n, &next, "{B-2}")).unwrap();
    }
}

/// The order a master's cells are held in is not what it holds. The codec writes cells in that order, so the stamp behind the `UniqueID` is taken by name: a master keeps the
/// `UniqueID` earlier builds gave it.
#[test]
fn the_unique_id_of_a_master_does_not_move_with_the_order_its_cells_are_held_in() {
    let spec = stencil::all_masters().find(|spec| spec.id == "rectangle").expect("a master");
    let mut master = stencil::build_master_in(spec, 1, stencil::Units::Us);
    let was = unique_id_of(spec, &master);
    let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut shape.sheet);
    let mut names: Vec<_> = sheet.cells.keys().cloned().collect();
    names.reverse();
    sheet.cells.set_read_order(Some(Arc::new(names)));
    assert_eq!(unique_id_of(spec, &master), was);
}
