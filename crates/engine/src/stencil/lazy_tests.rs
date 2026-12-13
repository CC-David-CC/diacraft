//! What a catalogue of thousands of masters costs: counted, so that a test fails by a number and not by a time. The catalogue is synthetic (`synthetic`): the shipped
//! stencils followed by 24 families of 253 masters, four open in a new session and the rest closed, with the late match in the last closed one. A **descriptor** read costs little and
//! a master made costs much (`work`): a listing, a search and a lookup make none, a lookup reads a handful of descriptors, and only the master that is dropped is made.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::synthetic::{self, HIDDEN_NAME, MASTERS, NEEDLE_ID, NEEDLE_NAME, OPEN_FAMILIES, PER_FAMILY, SHARED_IDS, SHARED_NAME};
use super::{MAX_LISTED, MasterSpec, Units, all_masters, find_master, search_stencils, stencils, work};
use crate::Session;

/// A session on a new drawing, made under the synthetic catalogue.
fn session() -> Session {
    Session::with_test_document(crate::snap::blank_drawing()).unwrap()
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().next().unwrap().id
}

/// The masters of the stencils `stencil.list` lists, in its order.
fn listed(answer: &Value) -> Vec<&Value> {
    answer["stencils"].as_array().unwrap().iter().flat_map(|s| s["masters"].as_array().unwrap()).collect()
}

fn open_default_masters() -> usize {
    stencils().iter().filter(|s| s.default_open).map(|s| s.masters().iter().filter(|m| !m.is_hidden()).count()).sum()
}

/// Every master of the catalogue the calling thread reads: each definition once.
fn total() -> usize {
    all_masters().count()
}

/// Every listing of a master in the catalogue the calling thread reads, as the registration says: a stencil that names its members lists each of them, a master another stencil
/// defines among them, and any other stencil lists its own masters. A master two stencils list is listed, and searched, under each: the listings are [`total`] and each membership besides.
pub(super) fn listings() -> usize {
    stencils().iter().map(|s| if s.members.is_empty() { s.masters().len() } else { s.members.len() }).sum()
}

/// The masters of the bundled stencils, which a search reads from the stencil index while they are closed.
pub(super) fn bundled_listings() -> usize {
    crate::stencil::bundled_rows::rows().iter().map(|row| row.masters).sum()
}

/// The listings of the hidden masters, which a listing and a search leave out.
fn hidden_listings() -> usize {
    stencils().iter().flat_map(|s| s.listed()).filter(|m| m.is_hidden()).count()
}

#[test]
fn the_synthetic_catalogue_holds_the_published_count_and_more_and_is_in_one_thread_only() {
    let shipped = total();
    {
        let _installed = synthetic::install();
        const { assert!(MASTERS >= 6_050) };
        assert_eq!(total(), shipped + MASTERS);
        let session = Session::new();
        let open = session.stencils().open_builtins();
        assert!(open.contains(&"syn-00") && open.contains(&"syn-03") && !open.contains(&"syn-04") && !open.contains(&"syn-23"), "{open:?}");
        assert_eq!(open.len(), shipped_default_open() + OPEN_FAMILIES);
        std::thread::spawn(move || assert_eq!(total(), shipped, "another thread reads the shipped catalogue")).join().unwrap();
    }
    assert_eq!(total(), shipped, "the catalogue is gone with the guard");
}

fn shipped_default_open() -> usize {
    stencils().iter().filter(|s| s.default_open && !s.id.starts_with("syn-")).count()
}

#[test]
fn a_new_drawing_and_its_first_listing_make_no_master_and_look_none_up() {
    let _installed = synthetic::install();
    work::reset();
    let mut s = session();
    assert_eq!(work::counts().geometry + work::counts().masters + work::counts().lookups, 0, "startup: {:?}", work::counts());
    let open = open_default_masters();
    assert!(open > OPEN_FAMILIES * PER_FAMILY, "{open}");
    work::reset();
    let answer = s.execute("stencil.list", &json!({})).unwrap();
    let c = work::counts();
    assert_eq!(listed(&answer).len(), open, "the open stencils are listed whole");
    assert_eq!((c.geometry, c.masters), (0, 0), "a listing makes no master: {c:?}");
    assert_eq!(c.entries, open as u64, "an entry for each master listed and no other: {c:?}");
    assert_eq!(c.lookups, 0, "a listing looks no master up by its id: {c:?}");
    assert_eq!(c.indexed, 0, "a listing makes no index of the masters: {c:?}");
    assert!(c.resolved <= total() as u64, "the members a stencil names are resolved by one walk of the catalogue at most: {c:?}");
    let descriptors: usize = stencils().iter().filter(|s| s.default_open).map(|s| s.masters().len()).sum();
    assert!(c.examined <= descriptors as u64, "each open descriptor is read once at most: {} of {descriptors}", c.examined);
    // The same again, and the same answer.
    assert_eq!(s.execute("stencil.list", &json!({})).unwrap(), answer);
}

#[test]
fn opening_a_closed_family_lists_its_masters_and_makes_none() {
    let _installed = synthetic::install();
    let mut s = session();
    work::reset();
    s.execute("stencil.open", &json!({"id": synthetic::LAST_FAMILY})).unwrap();
    let answer = s.execute("stencil.list", &json!({})).unwrap();
    let c = work::counts();
    let family = answer["stencils"].as_array().unwrap().iter().find(|f| f["id"] == synthetic::LAST_FAMILY).unwrap();
    let names: Vec<&str> = family["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap()).collect();
    assert_eq!(names.len(), PER_FAMILY - 1, "all but the hidden one");
    assert_eq!(names.last().copied(), Some(NEEDLE_NAME), "in the catalogue's order");
    assert!(!names.contains(&HIDDEN_NAME));
    assert_eq!((c.geometry, c.masters, c.lookups), (0, 0, 0), "{c:?}");
}

#[test]
fn a_search_finds_the_late_match_of_a_closed_family_making_no_master_and_looking_none_up() {
    let _installed = synthetic::install();
    let mut s = session();
    work::reset();
    let answer = s.execute("stencil.search", &json!({"text": "zephyr"})).unwrap();
    let c = work::counts();
    assert_eq!(answer["matches"], 1, "{answer}");
    // A hidden master is not looked at, as before, and a master two stencils list is read under each.
    // The bundled stencils, closed, are read too: none of theirs is hidden.
    assert_eq!(
        (answer["searched"].as_u64(), answer["total"].as_u64()),
        (Some((listings() - hidden_listings() + bundled_listings()) as u64), Some((listings() + bundled_listings()) as u64)),
        "every listing of the catalogue is read"
    );
    assert_eq!(answer["complete"], true);
    let group = &answer["results"][0];
    assert_eq!((group["id"].as_str(), group["open"].as_bool()), (Some(synthetic::LAST_FAMILY), Some(false)));
    assert_eq!(group["masters"][0]["id"], NEEDLE_ID);
    assert_eq!((c.geometry, c.masters, c.lookups), (0, 0, 0), "{c:?}");
    assert_eq!(c.entries, 1, "only the master that is listed is made into an entry: {c:?}");
    assert!(c.examined <= listings() as u64, "each listing once at most: {} of {}", c.examined, listings());
}

#[test]
fn a_search_past_the_listed_cap_lists_five_hundred_in_the_order_of_the_names_and_counts_them_all() {
    let _installed = synthetic::install();
    let mut s = session();
    work::reset();
    let answer = s.execute("stencil.search", &json!({"text": "synthetic"})).unwrap();
    let c = work::counts();
    // Every synthetic family is named "Synthetic Family NN", and a family's masters "Synthetic F.. Master ..": all but the needle, the hidden one and the two "Shared Gadget".
    let expected = MASTERS - 4;
    assert_eq!(answer["matches"], expected as u64, "{}", answer["matches"]);
    assert_eq!((answer["listed"].as_u64(), answer["truncated"].as_bool()), (Some(MAX_LISTED as u64), Some(true)));
    let notes = answer["notes"].as_array().unwrap();
    assert!(notes[0].as_str().unwrap().contains(&format!("{expected} masters match and the first {MAX_LISTED} are listed")), "{notes:?}");
    let ids: Vec<&str> =
        answer["results"].as_array().unwrap().iter().flat_map(|g| g["masters"].as_array().unwrap()).map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), MAX_LISTED);
    // The families in the order of their names, and each one's masters in the order of theirs.
    assert_eq!((ids[0], ids[1]), ("syn-00.m0000", "syn-00.m0001"));
    assert_eq!(answer["results"][0]["open"], true);
    assert_eq!(c.entries, MAX_LISTED as u64, "entries are made for the listed masters and no other: {c:?}");
    assert_eq!((c.geometry, c.masters, c.lookups), (0, 0, 0), "{c:?}");
    assert!(c.examined <= listings() as u64, "each listing once at most: {} of {}", c.examined, listings());
    // The same again, in the same order.
    assert_eq!(s.execute("stencil.search", &json!({"text": "synthetic"})).unwrap(), answer);
}

#[test]
fn two_masters_of_one_name_are_both_found_in_the_order_of_their_stencils_names() {
    let _installed = synthetic::install();
    let mut s = session();
    let answer = s.execute("stencil.search", &json!({"text": "shared gadget"})).unwrap();
    let ids: Vec<&str> =
        answer["results"].as_array().unwrap().iter().flat_map(|g| g["masters"].as_array().unwrap()).map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids, SHARED_IDS);
    assert_eq!(find_master(SHARED_NAME).unwrap().id, SHARED_IDS[0], "a name two masters share is the first one's");
}

#[test]
fn a_search_of_exactly_five_hundred_matches_is_whole_and_one_more_is_truncated() {
    use crate::stencil::OpenedStencils;
    use crate::stencil::opened::{ModelCost, OpenedStencil};
    let opened = |count: u32| {
        let mut doc = diacraft_doc::Document::new_blank();
        for id in 1..=count {
            let name = std::sync::Arc::from(format!("Vexillum {id}").as_str());
            doc.masters.push(std::sync::Arc::new(diacraft_doc::Master { id, name: Some(name), ..diacraft_doc::Master::default() }));
        }
        let mut opened = OpenedStencils::new();
        let id = opened.next_id();
        opened.add(OpenedStencil::new(id, "Vexilla".to_owned(), None, 0, ModelCost::default(), doc));
        opened
    };
    let query = super::SearchQuery::parse("vexillum", true).unwrap();
    let whole = search_stencils(&opened(500), &query);
    assert_eq!((whole.matches, whole.listed, whole.stopped), (500, MAX_LISTED, None));
    assert!(whole.notes().is_empty(), "{:?}", whole.notes());
    let past = search_stencils(&opened(501), &query);
    assert_eq!((past.matches, past.listed, past.stopped), (501, MAX_LISTED, None));
    assert!(past.notes()[0].contains("501 masters match and the first 500 are listed"), "{:?}", past.notes());
    // In the order of their names `Vexillum 99` is the last of the 501, so it is the one left out.
    assert_eq!(past.groups[0].masters.last().unwrap()["name"], "Vexillum 98", "the first five hundred in the order of the names");
    assert!(past.groups[0].masters.iter().all(|m| m["name"] != "Vexillum 99"));
}

#[test]
fn a_query_past_a_limit_is_refused_before_a_descriptor_is_read() {
    let _installed = synthetic::install();
    let mut s = session();
    let long = "a ".repeat(crate::stencil::MAX_QUERY_CHARS);
    let many: Vec<String> = (0..=crate::stencil::MAX_QUERY_WORDS).map(|i| format!("w{i}")).collect();
    let word = "x".repeat(crate::stencil::MAX_WORD_CHARS + 1);
    work::reset();
    for text in [long, many.join(" "), word] {
        assert!(s.execute("stencil.search", &json!({"text": text})).is_err());
    }
    assert_eq!(work::counts(), work::Counts::default(), "nothing was read");
}

#[test]
fn an_empty_query_is_refused_before_a_descriptor_is_read() {
    let _installed = synthetic::install();
    let mut s = session();
    work::reset();
    assert!(s.execute("stencil.search", &json!({"text": "   "})).is_err());
    assert!(s.execute("stencil.search", &json!({"text": "?? --"})).is_err());
    assert_eq!(work::counts(), work::Counts::default(), "nothing was read");
}

#[test]
fn a_lookup_by_id_or_name_reads_a_handful_of_descriptors_however_late_the_master_is() {
    let _installed = synthetic::install();
    assert_eq!(find_master("rectangle").unwrap().id, "rectangle");
    work::reset();
    for _ in 0..100 {
        assert_eq!(find_master(NEEDLE_ID).unwrap().name, NEEDLE_NAME);
        assert_eq!(find_master("ZEPHYR  NEEDLE").map(|m| m.id), None, "two spaces are two separators");
        assert_eq!(find_master("Zephyr-Needle").map(|m| m.id), Some(NEEDLE_ID));
        assert!(find_master("no such master").is_none());
    }
    let c = work::counts();
    assert_eq!(c.lookups, 400);
    assert!(c.examined <= 4 * c.lookups, "a lookup reads at most four descriptors: {} for {} lookups", c.examined, c.lookups);
}

#[test]
fn a_drop_of_a_late_master_makes_only_that_master_and_a_second_drop_makes_none() {
    let _installed = synthetic::install();
    let mut s = session();
    let page = page_of(&s);
    // The master is looked up once before: the index is made once, whatever asks first.
    assert!(find_master(NEEDLE_ID).is_some());
    work::reset();
    let first = s.execute("shape.drop", &json!({"master": NEEDLE_ID, "page": page, "x": 4.0, "y": 4.0})).unwrap();
    let c = work::counts();
    assert!(first["name"].as_str().unwrap().starts_with(NEEDLE_NAME), "{first}");
    assert_eq!((c.masters, c.geometry), (1, 1), "one master, and its geometry once: {c:?}");
    assert!(c.examined <= 4 * c.lookups, "{c:?}");
    work::reset();
    s.execute("shape.drop", &json!({"master": NEEDLE_ID, "page": page, "x": 2.0, "y": 2.0})).unwrap();
    assert_eq!((work::counts().masters, work::counts().geometry), (0, 0), "the drawing holds it: {:?}", work::counts());
}

#[test]
fn an_opened_stencil_that_is_closed_is_found_no_more_and_one_opened_again_is() {
    use crate::stencil::OpenedStencils;
    use crate::stencil::opened::{ModelCost, OpenedStencil};
    let _installed = synthetic::install();
    let model = || {
        let mut doc = diacraft_doc::Document::new_blank();
        doc.masters.push(std::sync::Arc::new(diacraft_doc::Master {
            id: 1,
            name: Some(std::sync::Arc::from("Zephyr Vexillum")),
            ..diacraft_doc::Master::default()
        }));
        doc
    };
    let query = super::SearchQuery::parse("vexillum", true).unwrap();
    let mut opened = OpenedStencils::new();
    let id = opened.next_id();
    opened.add(OpenedStencil::new(id.clone(), "File".to_owned(), None, 0, ModelCost::default(), model()));
    assert_eq!(search_stencils(&opened, &query).matches, 1);
    assert!(opened.close(&id));
    assert_eq!(search_stencils(&opened, &query).matches, 0, "a closed file is searched no more");
    let again = opened.next_id();
    assert_ne!(again, id, "ids are not given again");
    opened.add(OpenedStencil::new(again, "File".to_owned(), None, 0, ModelCost::default(), model()));
    assert_eq!(search_stencils(&opened, &query).matches, 1);
}

#[test]
fn a_listing_of_every_family_is_sized_for_a_metric_page_without_a_lookup() {
    let _installed = synthetic::install();
    let mut s = session();
    let page = page_of(&s);
    s.execute("page.scale", &json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"})).unwrap();
    assert_eq!(Units::of_drawing(s.document()), Units::Metric);
    for stencil in stencils() {
        s.execute("stencil.open", &json!({"id": stencil.id})).unwrap();
    }
    work::reset();
    let answer = s.execute("stencil.list", &json!({})).unwrap();
    let c = work::counts();
    let entries = listed(&answer).len();
    assert_eq!((c.geometry, c.masters, c.lookups), (0, 0, 0), "{c:?}");
    // Every listing a person sees: a master two stencils list is listed under each, and is one master.
    assert_eq!(entries, listings() - hidden_listings(), "an entry for each listing");
    let ids: BTreeSet<&str> = listed(&answer).iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), total() - hidden(), "each master that is shown, once by its id");
    assert!(c.examined <= listings() as u64, "{} of {}", c.examined, listings());
    // The Decision is listed at the metric size.
    let decision = listed(&answer).into_iter().find(|m| m["id"] == "decision").unwrap().clone();
    assert_eq!(decision["units"], "metric", "{decision}");
    let (w, h) = find_master("decision").unwrap().size_in(Units::Metric);
    assert_eq!((decision["width"].as_f64(), decision["height"].as_f64()), (Some(w), Some(h)), "{decision}");
}

fn hidden() -> usize {
    all_masters().filter(|m| m.is_hidden()).count()
}

/// The ids of the masters `answer` lists under the stencil `id`, a search's or a listing's, in order.
fn ids_under<'a>(answer: &'a Value, key: &str, id: &str) -> Vec<&'a str> {
    let group = answer[key].as_array().unwrap().iter().find(|g| g["id"] == id);
    group.map_or_else(Vec::new, |g| g["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect())
}

/// A stencil that names its members, on a catalogue that nothing has read (`synthetic::install_members`): the first listing of a new session meets it among the available
/// stencils and resolves its members **by one walk of the catalogue that stops at the last master it names**, with no lookup, no index and no master made; the listing is made once. Each member
/// is the master a lookup of its id finds, a hidden one is left out, and a search lists a master under each stencil that lists it, counting the listings and the masters apart.
#[test]
fn a_stencil_of_members_is_listed_cold_by_one_walk_that_looks_none_up() {
    use super::synthetic::{MEMBER_AFTER, MEMBER_HIDDEN, MEMBER_HOME, MEMBER_LATE, MEMBER_WITH_CONTEXT, MEMBER_WORD, MEMBERS};
    let _installed = synthetic::install_members();
    work::reset();
    let mut s = session();
    let first = s.execute("stencil.list", &json!({})).unwrap();
    let c = work::counts();
    assert_eq!((c.lookups, c.indexed, c.masters, c.geometry), (0, 0, 0, 0), "a cold listing looks no member up: {c:?}");
    // The walk reads the catalogue to the last master the members name, and no further.
    let spec = stencils().iter().find(|st| st.id == MEMBERS).unwrap();
    let named = |m: &MasterSpec| spec.members.iter().any(|member| member.id == m.id);
    let last = all_masters().enumerate().filter(|(_, m)| named(m)).map(|(at, _)| at).max().unwrap();
    let after = all_masters().position(|m| m.id.starts_with(MEMBER_AFTER)).unwrap();
    assert!(last < after, "the fixture names no master of the last stencil");
    assert_eq!(c.resolved, last as u64 + 1, "one walk, to the last master named: {c:?}");
    let hidden_members = spec.members.iter().filter(|m| m.id == MEMBER_HIDDEN).count();
    let entry = first["available"].as_array().unwrap().iter().find(|e| e["id"] == MEMBERS).unwrap();
    assert_eq!(entry["masters_total"], spec.members.len() - hidden_members, "{entry}");
    // Made once: the same listing again reads nothing to resolve.
    work::reset();
    assert_eq!(s.execute("stencil.list", &json!({})).unwrap(), first);
    assert_eq!((work::counts().resolved, work::counts().lookups), (0, 0), "{:?}", work::counts());
    // Opened: its members in the order it names them, all but the hidden one, and the one with a context says so.
    work::reset();
    s.execute("stencil.open", &json!({"id": MEMBERS})).unwrap();
    let opened = s.execute("stencil.list", &json!({})).unwrap();
    let c = work::counts();
    assert_eq!((c.lookups, c.indexed, c.resolved, c.masters, c.geometry), (0, 0, 0, 0, 0), "{c:?}");
    let expected: Vec<&str> = spec.members.iter().map(|m| m.id).filter(|id| *id != MEMBER_HIDDEN).collect();
    assert_eq!(ids_under(&opened, "stencils", MEMBERS), expected);
    let entries = opened["stencils"].as_array().unwrap().iter().find(|g| g["id"] == MEMBERS).unwrap()["masters"].as_array().unwrap().clone();
    let said: Vec<&str> = entries.iter().filter(|m| m["member_of"] == MEMBERS).map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(said, [MEMBER_WITH_CONTEXT]);
    // Each member is the one definition a lookup of its id finds.
    for (listed, member) in spec.listed().zip(spec.members.iter()) {
        assert!(std::ptr::eq(listed, find_master(member.id).unwrap()), "{}", member.id);
    }
    assert_eq!(spec.listed().len(), spec.members.len(), "every member is defined");
    // A search lists a master under each stencil that lists it: the listings are counted, and the masters apart.
    work::reset();
    let answer = s.execute("stencil.search", &json!({"text": MEMBER_WORD})).unwrap();
    let c = work::counts();
    assert_eq!((c.lookups, c.resolved, c.masters, c.geometry), (0, 0, 0, 0), "{c:?}");
    assert_eq!(answer["matches"], listings() - hidden_listings(), "{answer}");
    assert_eq!(answer["total"], listings() + bundled_listings());
    let ids: BTreeSet<&str> =
        answer["results"].as_array().unwrap().iter().flat_map(|g| g["masters"].as_array().unwrap()).map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), total() - hidden(), "each master once by its id");
    assert!(
        ids_under(&answer, "results", MEMBER_LATE).contains(&MEMBER_WITH_CONTEXT)
            && ids_under(&answer, "results", MEMBERS).contains(&MEMBER_WITH_CONTEXT)
    );
    assert!(
        ids_under(&answer, "results", MEMBER_HOME).contains(&"syn-mem-home.m2")
            && ids_under(&answer, "results", MEMBERS).contains(&"syn-mem-home.m2")
    );
}

// ------------------------------------------------------------------------------------------------------------------------------- timings (no gate)

/// What it costs on this machine, printed: run with `cargo nextest run -p diacraft-engine --run-ignored only --no-capture -E 'test(timed_the_catalogue)'`.
#[test]
#[ignore = "timings, not a gate"]
fn timed_the_catalogue_of_thousands() {
    use std::time::Instant;
    let _installed = synthetic::install();
    let report = |what: &str, started: Instant, extra: String| {
        println!("TIMING {what}: {:.3} ms {extra}", started.elapsed().as_secs_f64() * 1e3);
    };
    let t = Instant::now();
    let mut s = session();
    report("cold session and file.new", t, format!("{:?}", work::counts()));
    work::reset();
    let t = Instant::now();
    let answer = s.execute("stencil.list", &json!({})).unwrap();
    report(
        "first stencil.list (default open)",
        t,
        format!("entries {} bytes {} {:?}", listed(&answer).len(), answer.to_string().len(), work::counts()),
    );
    work::reset();
    let t = Instant::now();
    for _ in 0..20 {
        s.execute("stencil.list", &json!({})).unwrap();
    }
    report("stencil.list x20", t, String::new());
    for stencil in stencils() {
        s.execute("stencil.open", &json!({"id": stencil.id})).unwrap();
    }
    work::reset();
    let t = Instant::now();
    let answer = s.execute("stencil.list", &json!({})).unwrap();
    report(
        "stencil.list (every family open)",
        t,
        format!("entries {} bytes {} {:?}", listed(&answer).len(), answer.to_string().len(), work::counts()),
    );
    work::reset();
    let t = Instant::now();
    let answer = s.execute("stencil.search", &json!({"text": "zephyr"})).unwrap();
    report("search late match", t, format!("matches {} {:?}", answer["matches"], work::counts()));
    work::reset();
    let t = Instant::now();
    let answer = s.execute("stencil.search", &json!({"text": "synthetic"})).unwrap();
    report(
        "search broad (capped)",
        t,
        format!("matches {} listed {} bytes {} {:?}", answer["matches"], answer["listed"], answer.to_string().len(), work::counts()),
    );
    work::reset();
    let t = Instant::now();
    for _ in 0..100 {
        assert!(find_master(NEEDLE_ID).is_some());
    }
    report("find_master late x100", t, format!("{:?}", work::counts()));
    let page = page_of(&s);
    work::reset();
    let t = Instant::now();
    s.execute("shape.drop", &json!({"master": NEEDLE_ID, "page": page, "x": 4.0, "y": 4.0})).unwrap();
    report("first drop of a late master", t, format!("{:?}", work::counts()));
    work::reset();
    let t = Instant::now();
    for k in 0..20 {
        s.execute("shape.drop", &json!({"master": NEEDLE_ID, "page": page, "x": 0.5 + f64::from(k) * 0.3, "y": 2.0})).unwrap();
    }
    report("further drops x20", t, format!("{:?}", work::counts()));
}
