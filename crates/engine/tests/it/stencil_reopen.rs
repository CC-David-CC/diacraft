//! **A drawing or a template that names bundled stencils opens with them** (found while testing it): the read of the file held the whole memory budget while the stencils it names
//! were read, so each was given only the slice of a read that must not wait (`memory::SLICE_BYTES`), and a large stencil was refused as if another file were being read. A saved garden
//! drawing lost its crops.
//!
//! **No case rests on the size of a bundled stencil** (the one crop stencil of 253 masters was split into five smaller ones, and a person's own large stencil meets the same fault): where a
//! stencil must be read under the drawing's reservation to fail, the slice is taken first ([`slice_taken`]); where a stencil must be refused, the session is full
//! ([`opened_with_no_room`]).
//!
//! A case that holds memory runs on a budget of its own ([`Budget::private`]), which its sessions share (`Session::with_budget`): the reads' reservations and what is held are the case's, and
//! the cases of one process do not charge each other (they once ran in a process of their own each).

use diacraft_engine::memory::Budget;
use diacraft_engine::stencil::bundled_rows;
use diacraft_engine::{Session, memory};
use serde_json::{Value, json};

use crate::run;
use crate::stencil_open::{Dir, open, stencil_bytes};

/// Takes the slice of a read that must not wait, as another stencil being read beside a read that has ended would hold it. A stencil read while a drawing's read still holds the budget is then
/// given nothing, **whatever its size**; one read after the drawing's read has given its room back is given what is left of the budget.
fn slice_taken(budget: &Budget) -> memory::Reservation {
    let whole = budget.reserve_read();
    let slice = budget.reserve_read_brief();
    assert_eq!(slice.bytes(), memory::SLICE_BYTES, "the slice is what a read beside the budget is given");
    drop(whole);
    slice
}

/// A drawing with every bundled stencil open, saved at `path`: the table's stencils together, whatever it holds.
fn save_with_every_stencil(path: &str) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    for row in bundled_rows::rows() {
        run(&mut s, "stencil.open", json!({"id": row.id}));
    }
    run(&mut s, "file.save_as", json!({"path": path}));
}

/// The warnings of an answer of `file.open` or `file.new`, as one text.
fn warnings(answer: &Value) -> String {
    format!("{} {}", answer["file"]["warnings"], answer["warnings"])
}

/// Every bundled stencil is open in `s`, and the answer warns of none.
fn all_are_open(s: &Session, answer: &Value, what: &str) {
    assert!(!warnings(answer).contains("was not opened"), "{what}: {}", warnings(answer));
    for row in bundled_rows::rows() {
        assert!(s.stencils().bundled_open(row.id).is_some(), "{what}: {} is open: {}", row.id, warnings(answer));
        assert!(s.stencils().open_builtins().contains(&row.id), "{what}: {}", row.id);
    }
}

#[test]
fn a_saved_drawing_opens_with_every_bundled_stencil_it_names() {
    let (dir, budget) = (Dir::new(), Budget::private());
    for name in ["beds.diacraft", "beds.vsdx", "beds.odg"] {
        let path = dir.path(name);
        save_with_every_stencil(&path);
        let _slice = slice_taken(&budget);
        let mut again = Session::with_budget(budget.clone());
        let opened = run(&mut again, "file.open", json!({"path": path}));
        all_are_open(&again, &opened, name);
    }
}

#[test]
fn a_template_file_opens_with_every_bundled_stencil_it_names() {
    let (dir, budget) = (Dir::new(), Budget::private());
    for name in ["beds.diacraft-template", "beds.vstx"] {
        let path = dir.path(name);
        save_with_every_stencil(&path);
        let _slice = slice_taken(&budget);
        let mut started = Session::with_budget(budget.clone());
        let answer = run(&mut started, "file.new", json!({"template": path}));
        all_are_open(&started, &answer, &format!("file.new from {name}"));
        let mut opened_to_change = Session::with_budget(budget.clone());
        let answer = run(&mut opened_to_change, "file.open", json!({"path": path, "edit_template": true}));
        all_are_open(&opened_to_change, &answer, &format!("file.open of {name} to change it"));
    }
}

/// **The window's File > Open reads in a session of its own, beside the drawing it holds**: the drawing opens with its stencils while the other session holds its own.
#[test]
fn a_second_session_opens_a_drawing_with_its_stencils_beside_a_first_that_holds_them() {
    let (dir, budget) = (Dir::new(), Budget::private());
    let path = dir.path("beds.diacraft");
    save_with_every_stencil(&path);
    let _slice = slice_taken(&budget);
    let mut window = Session::with_budget(budget.clone());
    run(&mut window, "file.open", json!({"path": path}));
    let mut thread = Session::with_budget(budget.clone());
    let opened = run(&mut thread, "file.open", json!({"path": path}));
    all_are_open(&thread, &opened, "beside a session that holds them");
}

/// **Near the limit**: the rest of the process holds all but a little of the budget. The drawing opens, a stencil that does not fit is refused in words, what opened is charged, and what is
/// held with the new holds stays within the budget.
#[test]
fn a_drawing_opened_near_the_limit_refuses_a_stencil_in_words_and_charges_what_it_holds() {
    let (dir, budget) = (Dir::new(), Budget::private());
    let path = dir.path("beds.diacraft");
    save_with_every_stencil(&path);
    assert_eq!(budget.held(), 0, "nothing is held on the case's budget yet");
    // What is left holds a drawing of nothing and the stencils whose masters are small. A stencil keeps its bytes and reads a master at a time, so it is refused for the
    // memory its largest master is read in and not for the number of its masters.
    let room = 8 << 20;
    let others = budget.hold(diacraft_vsdx::MAX_MEMORY - room);
    let mut again = Session::with_budget(budget.clone());
    let opened = run(&mut again, "file.open", json!({"path": path}));
    assert!(again.document().is_some(), "the drawing opens");
    let said = warnings(&opened);
    let refused: Vec<&str> = bundled_rows::rows().iter().filter(|row| again.stencils().bundled_open(row.id).is_none()).map(|row| row.title).collect();
    assert!(!refused.is_empty(), "not all the stencils fit in {room} bytes: {said}");
    assert!(refused.len() < bundled_rows::rows().len(), "and some do: {said}");
    for title in refused {
        assert!(said.contains(title) && said.contains("was not opened") && said.contains("not enough memory"), "{title} is refused in words: {said}");
    }
    assert_eq!(budget.reserved(), 0, "no reservation is left");
    let mine = budget.held() - others.bytes();
    assert!(mine >= again.stencils().memory_bytes(), "the stencils that opened are charged: {mine} against {}", again.stencils().memory_bytes());
    assert!(budget.held() <= diacraft_vsdx::MAX_MEMORY, "and the total is within the budget: {}", budget.held());
}

// ---------------------------------------------------------------------------------------------------- The list of the next save

const FORMATS: [&str; 3] = ["diacraft", "vsdx", "odg"];

/// The ids of the bundled stencils open in `s`, in the table's order.
fn bundled_open(s: &Session) -> Vec<&'static str> {
    bundled_rows::rows().iter().map(|row| row.id).filter(|id| s.stencils().bundled_open(id).is_some()).collect()
}

/// Opens `path` in a session of its own → the session and the answer.
fn reopened(path: &str) -> (Session, Value) {
    reopened_on(&Budget::private(), path)
}

/// Opens `path` in a session on `budget` → the session and the answer.
fn reopened_on(budget: &Budget, path: &str) -> (Session, Value) {
    let mut s = Session::with_budget(budget.clone());
    let answer = run(&mut s, "file.open", json!({"path": path}));
    (s, answer)
}

/// Opens `path` in a session that has as many stencil files open as one may: **none of the bundled stencils the drawing names finds a place**, whatever their sizes are.
fn opened_with_no_room(dir: &Dir, path: &str) -> Session {
    let mut s = Session::isolated();
    let bytes = stencil_bytes();
    while s.stencils().room_for_one().is_ok() {
        let file = dir.write(&format!("full{}.vssx", s.stencils().len()), &bytes);
        open(&mut s, &file);
    }
    let answer = run(&mut s, "file.open", json!({"path": path}));
    assert!(bundled_open(&s).is_empty() && warnings(&answer).contains("was not opened"), "no place for any of them: {answer}");
    s
}

/// **Each bundled stencil alone** opens again in every format a drawing is saved as, and saving it as read writes the file as it was.
#[test]
fn each_bundled_stencil_alone_opens_again_and_a_save_changes_nothing() {
    let (dir, budget) = (Dir::new(), Budget::private());
    for row in bundled_rows::rows() {
        for ext in FORMATS {
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({}));
            run(&mut s, "stencil.open", json!({"id": row.id}));
            let master = s.stencils().bundled_open(row.id).unwrap().entries()[0].id.to_string();
            let page = s.document().unwrap().pages.iter().next().unwrap().id;
            run(&mut s, "shape.drop", json!({"master": master, "stencil": row.id, "page": page, "x": 3.0, "y": 3.0}));
            let path = dir.path(&format!("{}.{ext}", row.id));
            run(&mut s, "file.save_as", json!({"path": path}));
            let written = std::fs::read(&path).unwrap();
            let _slice = slice_taken(&budget);
            let (mut again, answer) = reopened_on(&budget, &path);
            let what = format!("{} as {ext}", row.id);
            assert!(!warnings(&answer).contains("was not opened"), "{what}: {}", warnings(&answer));
            assert!(again.stencils().open_builtins().contains(&row.id), "{what}");
            run(&mut again, "file.save", json!({}));
            assert_eq!(std::fs::read(&path).unwrap(), written, "{what}: a save as read is no edit");
        }
    }
}

/// **A stencil that could not be opened stays in the drawing's list** at the next save, edited or not, and is open at the next open that has room for it.
#[test]
fn a_stencil_that_could_not_be_opened_stays_listed_at_the_next_save() {
    let dir = Dir::new();
    for ext in FORMATS {
        let path = dir.path(&format!("all.{ext}"));
        save_with_every_stencil(&path);
        let written = std::fs::read(&path).unwrap();

        // Saved as it was read: the list stays as it was, and so does the file.
        let mut full = opened_with_no_room(&dir, &path);
        run(&mut full, "file.save", json!({}));
        assert_eq!(std::fs::read(&path).unwrap(), written, "{ext}: an unedited save writes the file as it was");

        // The person changes the open set: a stencil of another kind is opened. The refused ones are listed still.
        run(&mut full, "stencil.open", json!({"id": "computers"}));
        run(&mut full, "file.save", json!({}));
        let (again, answer) = reopened(&path);
        all_are_open(&again, &answer, &format!("{ext}: after a save of a drawing whose stencils found no place"));
        assert!(again.stencils().open_builtins().contains(&"computers"), "{ext}");

        // A save under another name keeps them too.
        let other = dir.path(&format!("other.{ext}"));
        run(&mut opened_with_no_room(&dir, &path), "file.save_as", json!({"path": other}));
        let (again, answer) = reopened(&other);
        all_are_open(&again, &answer, &format!("{ext}: a Save As"));
    }
}

/// **A stencil that a person closes leaves the list**, as before: one that was open, and one that was refused and opened since.
#[test]
fn a_stencil_that_a_person_closes_leaves_the_list() {
    let dir = Dir::new();
    for ext in FORMATS {
        let path = dir.path(&format!("all.{ext}"));
        save_with_every_stencil(&path);
        let closed = bundled_rows::rows()[bundled_rows::rows().len() - 1].id;
        let (mut s, _) = reopened(&path);
        run(&mut s, "stencil.close", json!({"id": closed}));
        run(&mut s, "file.save", json!({}));
        let (again, _) = reopened(&path);
        assert!(!bundled_open(&again).contains(&closed), "{ext}: a closed stencil is not listed");
        assert_eq!(bundled_open(&again).len(), bundled_rows::rows().len() - 1, "{ext}: the others are");

        // Refused for want of a place, opened by hand when one is made, then closed by the person.
        let path = dir.path(&format!("refused.{ext}"));
        save_with_every_stencil(&path);
        let mut full = opened_with_no_room(&dir, &path);
        let gone = bundled_rows::rows()[0].id;
        run(&mut full, "stencil.close", json!({"id": "file-1"}));
        run(&mut full, "stencil.open", json!({"id": gone}));
        run(&mut full, "stencil.close", json!({"id": gone}));
        run(&mut full, "file.save", json!({}));
        let (again, _) = reopened(&path);
        let wanted: Vec<&str> = bundled_rows::rows().iter().map(|row| row.id).filter(|id| *id != gone).collect();
        assert_eq!(bundled_open(&again), wanted, "{ext}: {gone} was closed by the person, and the others were never closed");
    }
}

/// The bytes of a drawing (a `.vsdx`) whose DiaCraft data holds `list` as it is.
fn drawing_that_lists(list: &str) -> Vec<u8> {
    let mut document = diacraft_doc::Document::new_blank();
    assert!(document.set_diacraft_child(diacraft_engine::template::STENCILS_CHILD, Some(&[("open", list)])));
    let variant = diacraft_vsdx::Variant { kind: diacraft_vsdx::Kind::Drawing, macro_enabled: false };
    let options = diacraft_vsdx::WriteOptions { variant: Some(variant), ..diacraft_vsdx::WriteOptions::default() };
    diacraft_vsdx::write_with(&document, None, &options).unwrap().bytes
}

/// **An id this build does not have stays in the list** (a stencil of a later release, or the old id of one that was split), whatever the person opens or closes; a path is not an id and
/// is not written.
#[test]
fn an_id_this_build_does_not_have_stays_listed() {
    let dir = Dir::new();
    let source = dir.write("listed.vsdx", &drawing_that_lists("network;stencil-of-a-later-release;/etc/passwd;Mine.vssx"));
    for ext in FORMATS {
        let (mut s, answer) = reopened(&source);
        assert_eq!(answer["stencils"]["ignored"], 3, "{answer}");
        let path = dir.path(&format!("one.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let (mut again, _) = reopened(&path);
        run(&mut again, "stencil.open", json!({"id": "computers"}));
        run(&mut again, "file.save", json!({}));
        let (mut later, answer) = reopened(&path);
        assert_eq!(later.stencils().open_builtins(), ["network", "computers"], "{ext}: {answer}");
        assert_eq!(answer["stencils"]["ignored"], 1, "{ext}: the id of the later release is listed still, and the paths are not: {answer}");
        run(&mut later, "stencil.close", json!({"id": "network"}));
        run(&mut later, "file.save", json!({}));
        let (last, answer) = reopened(&path);
        assert_eq!(last.stencils().open_builtins(), ["computers"], "{ext}");
        assert_eq!(answer["stencils"]["ignored"], 1, "{ext}: {answer}");
    }
}
