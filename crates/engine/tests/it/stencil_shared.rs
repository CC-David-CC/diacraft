//! **A bundled stencil that one session has open is taken by another as it is** (`Session::adopt_bundled`): one model in memory, however many sessions hold it, and none of
//! them writes it. The window's preview draws a master's outline from a session of its own; before this it read the stencil a second time for it.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::memory::Budget;
use diacraft_engine::stencil::OpenedStencil;
use diacraft_engine::stencil::bundled_rows;
use serde_json::{Value, json};

use crate::run;
use crate::stencil_open::{Dir, open, stencil_bytes};

const CHILD: &str = "DIACRAFT_STENCIL_SHARED_CHILD";

/// Whether this is the process of its own the test `name` runs in; where it is not, runs it in one and fails if it fails. **Only the cases that read a figure of the whole process** run so:
/// the count of models parsed (`stencil::models_parsed`) and the process's own ledger (`memory::held`), which the other tests of this binary would move. A case that asks only what its
/// sessions hold is on a budget of its own instead.
fn alone(name: &str) -> bool {
    if std::env::var(CHILD).is_ok_and(|child| child == name) {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("stencil_shared::{name}"), "--nocapture", "--test-threads=1"])
        .env(CHILD, name)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && stdout.contains("1 passed"), "the child failed:\n{stdout}\n{}", String::from_utf8_lossy(&out.stderr));
    false
}

/// The lighter of the bundled stencils (11 masters), where any bundled one will do.
const LIGHT: &str = "residential-electrical-clipart";

/// A session with the bundled stencil `id` open.
fn with_open(id: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "stencil.open", json!({"id": id}));
    s
}

/// The model of the bundled stencil `id` as `s` holds it: the one opened stencil, which holds it.
fn model(s: &Session, id: &str) -> *const OpenedStencil {
    Arc::as_ptr(s.stencils().bundled_open(id).expect("the stencil is open"))
}

/// The ids of the stencils `stencil.list` says are open in `s`.
fn listed(s: &mut Session) -> Vec<String> {
    let list: Value = run(s, "stencil.list", json!({}));
    list["stencils"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap().to_owned()).collect()
}

/// **Charged once.** The budget's total is the same before and after the second session takes the stencil, and the memory is given back only when neither holds it. (The two sessions
/// are on one budget of their own, which no other test of the process charges: the test was once run in a process of its own to have that.)
#[test]
fn a_stencil_two_sessions_hold_is_one_model_charged_once() {
    let budget = Budget::private();
    let nothing = budget.held();
    let mut first = Session::with_budget(budget.clone());
    run(&mut first, "stencil.open", json!({"id": LIGHT}));
    let one = budget.held();
    assert!(one > nothing, "an open stencil is in the budget's total: {one} over {nothing}");

    let mut second = Session::with_budget(budget.clone());
    assert!(second.adopt_bundled(&first, LIGHT));
    assert_eq!(model(&first, LIGHT), model(&second, LIGHT), "the same model, and no second read of it");
    assert_eq!(budget.held(), one, "and it is charged once");
    assert_eq!(second.held_memory().stencils, first.held_memory().stencils, "each session counts it as its own stencil");

    drop(first);
    assert_eq!(budget.held(), one, "the second holds it still");
    drop(second);
    assert_eq!(budget.held(), nothing, "and the memory goes with the last of them");
}

/// The second session then has its own list: the stencil is among its built-in ones as `stencil.open` puts it, and closing it in one leaves the other as it was.
#[test]
fn a_session_that_took_a_stencil_has_its_own_list_of_it() {
    let mut first = with_open(LIGHT);
    let mut second = Session::isolated();
    assert!(!listed(&mut second).iter().any(|id| id == LIGHT));
    assert!(second.adopt_bundled(&first, LIGHT));
    assert!(listed(&mut second).iter().any(|id| id == LIGHT));
    assert_eq!(second.stencils().open_builtins().iter().filter(|id| **id == LIGHT).count(), 1);

    // Taking it again is no second copy of it in the list.
    assert!(second.adopt_bundled(&first, LIGHT));
    assert_eq!(second.stencils().open_builtins().iter().filter(|id| **id == LIGHT).count(), 1);
    assert_eq!(second.stencils().iter().filter(|s| s.id() == LIGHT).count(), 1);

    run(&mut second, "stencil.close", json!({"id": LIGHT}));
    assert!(first.stencils().bundled_open(LIGHT).is_some(), "the first has it still");

    assert!(second.adopt_bundled(&first, LIGHT));
    run(&mut first, "stencil.close", json!({"id": LIGHT}));
    assert!(second.stencils().bundled_open(LIGHT).is_some(), "and the second has its own after the first closed it");
    assert!(second.document().is_none(), "taking a stencil makes no drawing");
}

/// **Never shared stale.** What a session has closed is not given, nor is a stencil that is not the one `from` holds.
#[test]
fn a_stencil_is_taken_only_as_the_other_session_holds_it_now() {
    let mut first = with_open(LIGHT);
    let mut second = Session::isolated();
    run(&mut first, "stencil.close", json!({"id": LIGHT}));
    assert!(!second.adopt_bundled(&first, LIGHT), "closed: there is nothing to take");
    assert!(second.stencils().bundled_open(LIGHT).is_none() && !second.stencils().open_builtins().contains(&LIGHT));

    // Opened again, a new read: what is given is that one, and a session that holds an older one is told that it does not hold the other's.
    run(&mut first, "stencil.open", json!({"id": LIGHT}));
    assert!(second.adopt_bundled(&first, LIGHT));
    run(&mut first, "stencil.close", json!({"id": LIGHT}));
    run(&mut first, "stencil.open", json!({"id": LIGHT}));
    assert!(!second.adopt_bundled(&first, LIGHT), "another read of it is not the one this session holds");
    assert_ne!(model(&first, LIGHT), model(&second, LIGHT));

    // A new drawing closes a bundled stencil, as it closes a built-in one: nothing to take.
    run(&mut first, "file.new", json!({}));
    assert!(!Session::isolated().adopt_bundled(&first, LIGHT));
}

/// An id that is no bundled stencil, a stencil file's and one the other session never opened are refused, and the session is as it was.
#[test]
fn only_a_bundled_stencil_the_other_session_has_open_is_taken() {
    let dir = Dir::new();
    let file = dir.write("Mine.vssx", &stencil_bytes());
    let mut first = Session::isolated();
    open(&mut first, &file);
    let mut second = Session::isolated();
    let long = "x".repeat(10_000);
    let bundled = bundled_rows::rows().iter().map(|row| row.id);
    for id in bundled.chain(["file-1", "basic", "no-such", "", &long]) {
        assert!(!second.adopt_bundled(&first, id), "{id:.40}");
    }
    assert!(second.stencils().is_empty());
    assert_eq!(second.stencils().open_builtins(), Session::isolated().stencils().open_builtins());
}

/// A session that holds as many stencils as it may takes no more, and the list stays as it was.
#[test]
fn a_session_with_no_room_takes_nothing() {
    let first = with_open(LIGHT);
    let dir = Dir::new();
    let bytes = stencil_bytes();
    let mut second = Session::isolated();
    while second.stencils().room_for_one().is_ok() {
        let path = dir.write(&format!("S{}.vssx", second.stencils().len()), &bytes);
        open(&mut second, &path);
    }
    let before: Vec<String> = second.stencils().iter().map(|s| s.id().to_owned()).collect();
    assert!(!second.adopt_bundled(&first, LIGHT));
    assert_eq!(second.stencils().iter().map(|s| s.id().to_owned()).collect::<Vec<_>>(), before);
    assert!(!second.stencils().open_builtins().contains(&LIGHT));
}

/// **The shared model is never written.** A drop copies the master into the drawing of the session that took it; a change of that master there, and a change of it by a command,
/// change neither the model nor the other session's list.
#[test]
fn a_drop_and_an_edit_of_the_master_in_the_drawing_leave_the_shared_model_as_it_was() {
    let first = with_open(LIGHT);
    let shared = first.stencils().bundled_open(LIGHT).unwrap();
    let entry = shared.entries().first().expect("a master").clone();
    let before = shared.master(&entry).unwrap();
    let listing = shared.to_json();

    let mut second = Session::isolated();
    run(&mut second, "file.new", json!({}));
    assert!(second.adopt_bundled(&first, LIGHT), "after the new drawing, which closes a bundled stencil");
    let page = second.document().unwrap().pages.iter().next().unwrap().id;
    run(&mut second, "shape.drop", json!({"master": entry.id.to_string(), "stencil": LIGHT, "page": page, "x": 4.0, "y": 5.0}));
    let copied = second.document().unwrap().masters.iter().next().expect("the master was copied into the drawing").id;
    run(&mut second, "master.alt_text", json!({"id": copied, "title": "A name of its own", "description": "changed"}));
    second
        .edit("Rename the master", |doc| {
            if let Some(master) = doc.masters.get_mut(0) {
                let master = std::sync::Arc::make_mut(master);
                master.name = Some("Renamed".into());
                master.name_u = Some("Renamed".into());
            }
            Ok(())
        })
        .unwrap();
    assert_eq!(second.document().unwrap().masters.iter().next().unwrap().name.as_deref(), Some("Renamed"));

    assert!(first.stencils().bundled_open(LIGHT).unwrap().master(&entry).unwrap() == before, "the master is as it was read");
    assert_eq!(first.stencils().bundled_open(LIGHT).unwrap().to_json(), listing, "and the listing with it");
    assert_eq!(second.stencils().bundled_open(LIGHT).unwrap().to_json(), listing);
}

// A stencil FILE a session has open is taken the same way (`Session::adopt_file`): the window's preview draws a master's outline from a session of its own, and the
// file was read when the person opened it and is not read again.

/// The model of the stencil `id` as `s` holds it, bundled or a file's.
fn file_model(s: &Session, id: &str) -> *const OpenedStencil {
    Arc::as_ptr(s.stencils().get(id).expect("the stencil is open"))
}

/// **Parsed once, charged once.** A session that takes a stencil file parses nothing (`stencil::models_parsed`), holds the one model the first session read, and the memory goes only when
/// neither holds it.
#[test]
fn a_stencil_file_two_sessions_hold_is_one_model_parsed_once_and_charged_once() {
    if !alone("a_stencil_file_two_sessions_hold_is_one_model_parsed_once_and_charged_once") {
        return;
    }
    let dir = Dir::new();
    let file = dir.write("Mine.vssx", &stencil_bytes());
    let nothing = diacraft_engine::memory::held();
    let parsed = diacraft_engine::stencil::models_parsed();
    let mut first = Session::new();
    open(&mut first, &file);
    let one = diacraft_engine::memory::held();
    assert!(one > nothing, "an open stencil is in the process's total: {one} over {nothing}");
    assert_eq!(diacraft_engine::stencil::models_parsed() - parsed, 1, "opening it parsed it once");

    let mut second = Session::new();
    assert!(second.adopt_file(&first, "file-1"));
    assert_eq!(diacraft_engine::stencil::models_parsed() - parsed, 1, "taking it parsed nothing");
    assert_eq!(file_model(&first, "file-1"), file_model(&second, "file-1"), "the same model, and no second read of it");
    assert_eq!(diacraft_engine::memory::held(), one, "and it is charged once");
    assert_eq!(second.held_memory().stencils, first.held_memory().stencils, "each session counts it as its own stencil");

    drop(first);
    assert_eq!(diacraft_engine::memory::held(), one, "the second holds it still");
    drop(second);
    assert_eq!(diacraft_engine::memory::held(), nothing, "and the memory goes with the last of them");
}

/// The session that took the file has its own list: the stencil is in it under the id the first gave it, a stencil it opens itself gets the next id and not the one it took, taking again is
/// no second copy, and closing it in one leaves the other as it was.
#[test]
fn a_session_that_took_a_stencil_file_has_its_own_list_of_it() {
    let dir = Dir::new();
    let (mine, other) = (dir.write("Mine.vssx", &stencil_bytes()), dir.write("Other.vssx", &stencil_bytes()));
    let mut first = Session::isolated();
    open(&mut first, &mine);
    open(&mut first, &other);
    let mut second = Session::isolated();
    assert!(!listed(&mut second).iter().any(|id| id == "file-2"));
    assert!(second.adopt_file(&first, "file-2"));
    assert_eq!(listed(&mut second).iter().filter(|id| *id == "file-2").count(), 1);
    assert!(second.adopt_file(&first, "file-2"), "taking it again");
    assert_eq!(second.stencils().iter().filter(|s| s.id() == "file-2").count(), 1, "is no second copy");
    assert_eq!(second.stencils().open_builtins(), Session::isolated().stencils().open_builtins(), "a stencil file is no built-in stencil");

    let again = open(&mut second, &mine);
    assert_eq!(again["id"], "file-3", "an id that the session took is not given again: {again}");

    run(&mut second, "stencil.close", json!({"id": "file-2"}));
    assert!(first.stencils().get("file-2").is_some(), "the first has it still");
    assert!(second.adopt_file(&first, "file-2"));
    run(&mut first, "stencil.close", json!({"id": "file-2"}));
    assert!(second.stencils().get("file-2").is_some(), "and the second has its own after the first closed it");
    assert!(second.document().is_none(), "taking a stencil makes no drawing");
}

/// **Never taken stale.** A stencil the other session closed is not given, a file read again there is another model that a session holding the old one does not hold, and what is
/// not a stencil file of the other session is refused: a bundled stencil, a built-in id, a name that is none.
#[test]
fn a_stencil_file_is_taken_only_as_the_other_session_holds_it_now() {
    let dir = Dir::new();
    let file = dir.write("Mine.vssx", &stencil_bytes());
    let mut first = Session::isolated();
    open(&mut first, &file);
    let mut second = Session::isolated();
    assert!(second.adopt_file(&first, "file-1"));
    run(&mut first, "stencil.close", json!({"id": "file-1"}));
    let mut third = Session::isolated();
    assert!(!third.adopt_file(&first, "file-1"), "closed: there is nothing to take");
    assert!(third.stencils().is_empty());

    // Opened again, a new read and a new id: the old id is none of it.
    open(&mut first, &file);
    assert!(!third.adopt_file(&first, "file-1"), "the id is not given again in the first session");
    assert!(third.adopt_file(&first, "file-2"));
    assert_ne!(file_model(&first, "file-2"), file_model(&second, "file-1"));

    let mut bundled = with_open(LIGHT);
    open(&mut bundled, &file);
    let long = "x".repeat(10_000);
    let mut fourth = Session::isolated();
    for id in bundled_rows::rows().iter().map(|row| row.id).chain(["basic", "no-such", "", "file-", "file-x", &long]) {
        assert!(!fourth.adopt_file(&bundled, id), "{id:.40}");
    }
    assert!(fourth.stencils().is_empty());
    assert_eq!(fourth.stencils().open_builtins(), Session::isolated().stencils().open_builtins());
}

/// A session that holds as many stencils as it may takes no more, and the list stays as it was.
#[test]
fn a_session_with_no_room_takes_no_stencil_file() {
    let dir = Dir::new();
    let bytes = stencil_bytes();
    // A stencil that this session and the full one have no id in common for: the first's is its seventeenth.
    let mut first = Session::isolated();
    let path = dir.write("Mine.vssx", &bytes);
    for n in 1..=16 {
        let opened = open(&mut first, &path);
        assert_eq!(opened["id"], format!("file-{n}"));
        run(&mut first, "stencil.close", json!({"id": format!("file-{n}")}));
    }
    assert_eq!(open(&mut first, &path)["id"], "file-17");
    let mut second = Session::isolated();
    while second.stencils().room_for_one().is_ok() {
        let path = dir.write(&format!("S{}.vssx", second.stencils().len()), &bytes);
        open(&mut second, &path);
    }
    let before: Vec<String> = second.stencils().iter().map(|s| s.id().to_owned()).collect();
    assert!(!second.adopt_file(&first, "file-17"));
    assert_eq!(second.stencils().iter().map(|s| s.id().to_owned()).collect::<Vec<_>>(), before);
}

/// **The refusals stay.** A stencil file that a read in flight leaves no room for is refused in words before a byte of it is parsed, and a session that takes a stencil another holds
/// is not given what the room refused.
#[test]
fn a_stencil_file_refused_for_room_is_refused_before_it_is_parsed() {
    if !alone("a_stencil_file_refused_for_room_is_refused_before_it_is_parsed") {
        return;
    }
    let dir = Dir::new();
    let file = dir.write("Mine.vssx", &stencil_bytes());
    let mut s = Session::new();
    let parsed = diacraft_engine::stencil::models_parsed();
    let reading = diacraft_engine::memory::reserve_read();
    let beside = diacraft_engine::memory::reserve_read_brief();
    let refused = s.execute("stencil.open", &json!({"path": file})).unwrap_err().to_string();
    assert!(refused.contains("being read"), "the refusal is in words and says why: {refused}");
    assert_eq!(diacraft_engine::stencil::models_parsed(), parsed, "and the file was not parsed");
    assert!(s.stencils().is_empty());
    drop((reading, beside));
    open(&mut s, &file);
    assert_eq!(diacraft_engine::stencil::models_parsed() - parsed, 1, "it opens when the room is free, and is parsed once");
}

// A stencil file that the window read is taken into the session it makes for a drawing read from a file (`Session::reopen_stencil_file`): the file is parsed once for as
// long as the window holds it, and is read again only where it changed.

/// The model of the stencil file `id` as `s` holds it, held by the caller as the window's thread holds it.
fn held_of(s: &Session, id: &str) -> std::sync::Arc<diacraft_engine::stencil::OpenedStencil> {
    std::sync::Arc::clone(s.stencils().get(id).expect("the stencil is open"))
}

/// A stencil of one master (Process): another size and another model than `stencil_bytes`, which has three.
fn smaller_stencil_bytes() -> Vec<u8> {
    diacraft_testkit::package::VsdxBuilder::new().document_type(crate::stencil_open::CT_STENCIL).master(crate::stencil_open::process_master()).build()
}

/// Sets the modified time of the file at `path` an hour on, as another program's write does.
fn touch(path: &str) {
    let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(3_600)).unwrap();
}

/// **Parsed once, charged once.** A session that reopens a stencil file that looks as it did parses nothing, holds the model the first read, and the memory goes only when neither holds it.
#[test]
fn a_stencil_file_that_looks_as_it_did_is_taken_without_a_parse_and_charged_once() {
    if !alone("a_stencil_file_that_looks_as_it_did_is_taken_without_a_parse_and_charged_once") {
        return;
    }
    let dir = Dir::new();
    let file = dir.write("Mine.vssx", &stencil_bytes());
    let nothing = diacraft_engine::memory::held();
    let parsed = diacraft_engine::stencil::models_parsed();
    let mut first = Session::new();
    open(&mut first, &file);
    let one = diacraft_engine::memory::held();
    let held = held_of(&first, "file-1");

    let mut second = Session::new();
    let answer = second.reopen_stencil_file(&file, &held).expect("the stencil is taken");
    assert_eq!(diacraft_engine::stencil::models_parsed() - parsed, 1, "only the first read parsed it");
    assert!(std::sync::Arc::ptr_eq(&held, second.stencils().get("file-1").unwrap()), "the same model");
    assert_eq!(
        (answer["id"].as_str(), answer["already_open"].as_bool(), answer["masters_total"].as_u64()),
        (Some("file-1"), Some(false), Some(3)),
        "{answer}"
    );
    assert_eq!(answer["file"]["bytes"].as_u64(), Some(u64::try_from(stencil_bytes().len()).unwrap()), "{answer}");
    assert_eq!(diacraft_engine::memory::held(), one, "and it is charged once");

    drop((first, held));
    assert_eq!(diacraft_engine::memory::held(), one, "the second holds it still");
    drop(second);
    assert_eq!(diacraft_engine::memory::held(), nothing, "and the memory goes with the last of them");
}

/// **A file that changed is read again**, by its size or by its modified time alone; one that did not is taken. Each answer is the model of the file as it is.
#[test]
fn a_stencil_file_that_changed_in_size_or_in_time_is_read_again() {
    if !alone("a_stencil_file_that_changed_in_size_or_in_time_is_read_again") {
        return;
    }
    let dir = Dir::new();
    let file = dir.write("Mine.vssx", &stencil_bytes());
    let parsed = || diacraft_engine::stencil::models_parsed();
    let before = parsed();
    let mut first = Session::new();
    open(&mut first, &file);
    let held = held_of(&first, "file-1");

    // Another size.
    dir.write("Mine.vssx", &smaller_stencil_bytes());
    let mut second = Session::new();
    let answer = second.reopen_stencil_file(&file, &held).expect("the file is read again");
    assert_eq!((parsed() - before, answer["masters_total"].as_u64()), (2, Some(1)), "{answer}");
    assert!(!std::sync::Arc::ptr_eq(&held, second.stencils().get("file-1").unwrap()), "it is a model of its own");

    // The same bytes, another modified time.
    let held = held_of(&second, "file-1");
    touch(&file);
    let mut third = Session::new();
    third.reopen_stencil_file(&file, &held).expect("the file is read again");
    assert_eq!(parsed() - before, 3, "the modified time moved: it is a file that changed");

    // And now it looks as the third read it.
    let held = held_of(&third, "file-1");
    let mut fourth = Session::new();
    fourth.reopen_stencil_file(&file, &held).expect("the stencil is taken");
    assert_eq!(parsed() - before, 3, "nothing moved: nothing is parsed");
    assert!(std::sync::Arc::ptr_eq(&held, fourth.stencils().get("file-1").unwrap()));
}

/// **A file that is gone, no stencil now, or past the room is refused in the words of `stencil.open`**, nothing is parsed for it and nothing is added.
#[test]
fn a_stencil_file_that_cannot_be_taken_is_refused_in_the_words_of_stencil_open() {
    if !alone("a_stencil_file_that_cannot_be_taken_is_refused_in_the_words_of_stencil_open") {
        return;
    }
    let dir = Dir::new();
    let file = dir.write("Mine.vssx", &stencil_bytes());
    let mut first = Session::new();
    open(&mut first, &file);
    let held = held_of(&first, "file-1");
    let words = |path: &str| Session::new().execute("stencil.open", &json!({"path": path})).unwrap_err().to_string();

    // Gone.
    let gone = dir.path("Gone.vssx");
    let before = diacraft_engine::stencil::models_parsed();
    let mut second = Session::new();
    let refused = second.reopen_stencil_file(&gone, &held).unwrap_err().to_string();
    assert_eq!(refused, words(&gone), "a path that names nothing");
    assert_eq!(diacraft_engine::stencil::models_parsed(), before, "nothing was parsed");
    assert!(second.stencils().is_empty());

    // A file that is no stencil now: a drawing stands in its place.
    dir.write("Mine.vssx", &diacraft_testkit::package::VsdxBuilder::new().build());
    let refused = second.reopen_stencil_file(&file, &held).unwrap_err().to_string();
    assert_eq!(refused, words(&file), "{refused}");
    assert!(refused.contains("not a stencil"), "{refused}");
    assert!(second.stencils().is_empty());

    // The file as it was, and no room: a session that holds as many stencils as it may refuses it as `stencil.open` does, before a byte is read.
    dir.write("Mine.vssx", &stencil_bytes());
    let mut again = Session::new();
    open(&mut again, &file);
    let same = held_of(&again, "file-1");
    let mut full = Session::new();
    let mut made = 0;
    while full.stencils().room_for_one().is_ok() {
        let path = dir.write(&format!("S{made}.vssx"), &stencil_bytes());
        open(&mut full, &path);
        made += 1;
    }
    let (ids, parsed) = (full.stencils().iter().map(|s| s.id().to_owned()).collect::<Vec<_>>(), diacraft_engine::stencil::models_parsed());
    let refused = full.reopen_stencil_file(&file, &same).unwrap_err().to_string();
    assert!(refused.contains("stencils are open") && refused.contains("the most"), "{refused}");
    assert_eq!(diacraft_engine::stencil::models_parsed(), parsed, "and nothing was parsed");
    assert_eq!(full.stencils().iter().map(|s| s.id().to_owned()).collect::<Vec<_>>(), ids, "nothing was added");
}
