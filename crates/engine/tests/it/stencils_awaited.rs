//! A bundled stencil whose file the browser has not given yet (of the stencils-on-demand design): a drawing that lists it awaits it, and the
//! engine opens it in its place when the file is here. Closing it ends the wait.
//!
//! The browser's provider (`Provider::fetched()`) is chosen for each test; the files are the generator's, handed over as the page hands them over.

use diacraft_engine::Session;
use diacraft_engine::stencil::store::{self, Provider, Why, with_provider};
use diacraft_engine::stencil::{Awaited, files};
use serde_json::{Value, json};

use crate::native_common::Dir;
use crate::run;

const FLOWERS: &str = "crops-flowers";
const VEGETABLES: &str = "crops-vegetables";

fn bytes(id: &str) -> Vec<u8> {
    files::build(id).unwrap_or_else(|e| panic!("{id}: {e}")).bytes
}

fn awaited(s: &Session) -> Vec<&'static str> {
    s.stencils().awaited().iter().map(Awaited::id).collect()
}

fn open_builtins(s: &Session) -> Vec<&'static str> {
    s.stencils().open_builtins().to_vec()
}

fn warnings(answer: &Value) -> String {
    answer["file"]["warnings"].as_array().map(|list| list.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")).unwrap_or_default()
}

/// A drawing with the stencils `ids` open after Basic Shapes, saved in `dir`: its path.
fn drawing_listing(dir: &Dir, ids: &[&str]) -> String {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    for id in ids {
        run(&mut s, "stencil.open", json!({ "id": id }));
    }
    let path = dir.path("listing.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    path
}

/// The drawing at `path` opened on the browser's provider, before any file has come: the session, and what the open warned of.
fn opened_in_the_browser(path: &str) -> (Session, String) {
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({ "path": path }));
    let said = warnings(&answer);
    (s, said)
}

#[test]
fn a_drawing_that_lists_a_bundled_stencil_awaits_its_file_and_opens_it_in_its_place() {
    let dir = Dir::new();
    let path = drawing_listing(&dir, &[FLOWERS, "arrows"]);
    with_provider(&Provider::fetched(), || {
        let (mut s, said) = opened_in_the_browser(&path);
        assert_eq!(said, "the stencil `Flowers` was not opened: Flowers is not loaded yet.");
        assert_eq!(awaited(&s), [FLOWERS]);
        assert_eq!(open_builtins(&s), ["basic", "arrows"]);
        assert!(store::take_wanted().iter().any(|want| want.id == FLOWERS), "the file is asked for");
        assert!(s.open_arrived_stencils().is_empty(), "nothing has come yet");
        let (revision, listing) = (s.revision(), s.stencils().awaited()[0].listing().unwrap());
        assert_eq!((listing["name"].as_str(), listing["masters"].as_array().map(Vec::len)), (Some("Flowers"), Some(0)));
        store::supply(FLOWERS, bytes(FLOWERS)).unwrap();
        let arrived = s.open_arrived_stencils();
        assert_eq!(arrived.len(), 1, "{arrived:?}");
        assert_eq!(arrived[0].id, FLOWERS);
        assert_eq!(arrived[0].note.as_deref(), Some(said.as_str()), "the sentence that is no longer true");
        assert_eq!(arrived[0].refused, None);
        assert_eq!(open_builtins(&s), ["basic", FLOWERS, "arrows"], "in the place the drawing's list gave it");
        assert!(s.stencils().bundled_open(FLOWERS).is_some() && awaited(&s).is_empty());
        assert_eq!(s.revision(), revision, "the drawing did not change");
        assert!(s.open_arrived_stencils().is_empty(), "it is opened once");
    });
}

#[test]
fn awaited_stencils_that_come_out_of_order_each_take_their_own_place() {
    let dir = Dir::new();
    let path = drawing_listing(&dir, &[FLOWERS, VEGETABLES]);
    with_provider(&Provider::fetched(), || {
        let (mut s, _) = opened_in_the_browser(&path);
        assert_eq!(awaited(&s), [FLOWERS, VEGETABLES]);
        store::supply(VEGETABLES, bytes(VEGETABLES)).unwrap();
        assert_eq!(s.open_arrived_stencils().len(), 1);
        assert_eq!(open_builtins(&s), ["basic", VEGETABLES]);
        assert_eq!(awaited(&s), [FLOWERS]);
        store::supply(FLOWERS, bytes(FLOWERS)).unwrap();
        assert_eq!(s.open_arrived_stencils().len(), 1);
        assert_eq!(open_builtins(&s), ["basic", FLOWERS, VEGETABLES]);
    });
}

#[test]
fn a_stencil_that_failed_stays_awaited_and_opens_when_trying_again_gets_it() {
    let dir = Dir::new();
    let path = drawing_listing(&dir, &[FLOWERS]);
    with_provider(&Provider::fetched(), || {
        store::fail(FLOWERS, Why::Server(404));
        let (mut s, said) = opened_in_the_browser(&path);
        assert_eq!(said, "the stencil `Flowers` was not opened: Flowers could not be loaded: the server answered 404.");
        assert_eq!(awaited(&s), [FLOWERS], "listed by its title, with the failure");
        assert!(s.open_arrived_stencils().is_empty());
        store::retry(FLOWERS);
        store::supply(FLOWERS, bytes(FLOWERS)).unwrap();
        let arrived = s.open_arrived_stencils();
        assert_eq!(arrived.first().and_then(|a| a.note.as_deref()), Some(said.as_str()));
        assert!(s.stencils().bundled_open(FLOWERS).is_some());
    });
}

#[test]
fn closing_an_awaited_stencil_ends_the_wait_and_a_save_no_longer_names_it() {
    let dir = Dir::new();
    let path = drawing_listing(&dir, &[FLOWERS, VEGETABLES]);
    let (kept, closed) = (dir.path("kept.diacraft"), dir.path("closed.diacraft"));
    with_provider(&Provider::fetched(), || {
        let (mut s, _) = opened_in_the_browser(&path);
        run(&mut s, "file.save_as", json!({ "path": kept }));
        run(&mut s, "stencil.close", json!({ "id": FLOWERS }));
        assert_eq!(awaited(&s), [VEGETABLES]);
        run(&mut s, "file.save_as", json!({ "path": closed }));
        store::supply(FLOWERS, bytes(FLOWERS)).unwrap();
        assert!(s.open_arrived_stencils().is_empty(), "a stencil that was closed is not opened");
    });
    // The program that reads the files itself: a save before the file came keeps the stencil, and one after Close does not.
    for (file, expected) in [(&kept, vec!["basic", FLOWERS, VEGETABLES]), (&closed, vec!["basic", VEGETABLES])] {
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": file }));
        assert_eq!(open_builtins(&s), expected, "{file}");
    }
}

#[test]
fn a_stencil_a_person_asks_for_is_awaited_and_opens_after_the_ones_that_are_open() {
    with_provider(&Provider::fetched(), || {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        assert!(!s.await_stencil("arrows"), "a stencil that is listed from the index is not awaited");
        assert!(!s.await_stencil("no-such"));
        assert!(s.await_stencil(FLOWERS));
        assert!(s.await_stencil(FLOWERS), "asked again, it is still awaited");
        assert_eq!(awaited(&s), [FLOWERS], "once");
        store::supply(FLOWERS, bytes(FLOWERS)).unwrap();
        let arrived = s.open_arrived_stencils();
        assert_eq!(arrived.first().map(|a| (a.id, a.note.clone())), Some((FLOWERS, None)));
        assert_eq!(open_builtins(&s).last(), Some(&FLOWERS));
        assert!(!s.await_stencil(FLOWERS), "it is open");
    });
}

#[test]
fn a_new_drawing_forgets_the_stencils_the_last_one_awaited() {
    let dir = Dir::new();
    let path = drawing_listing(&dir, &[FLOWERS]);
    with_provider(&Provider::fetched(), || {
        let (mut s, _) = opened_in_the_browser(&path);
        assert_eq!(awaited(&s), [FLOWERS]);
        run(&mut s, "file.new", json!({}));
        assert!(awaited(&s).is_empty());
    });
}
