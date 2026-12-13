//! Undo groups, which only a running command can open (so these tests run local commands that open
//! them), and what a panic or an error inside one leaves behind.
//!
//! These are crate-internal tests because `Session::grouped` is not public: the integration tests reach
//! groups through `command.batch`.

use diacraft_doc::Document;
use std::sync::Arc;

use serde_json::{Value, json};

use super::Session;
use crate::cmd::{self, CommandSpec};
use crate::error::{EngineError, Result, failed};
use crate::guard;

fn spec(id: &'static str, run: crate::Run) -> CommandSpec {
    CommandSpec { id, label: "Test", menu: &[], shortcut: None, params: "none", enabled: cmd::always, run, journal: true }
}

/// A session with a document of two pages made by two edits.
fn session() -> Session {
    let mut s = Session::new();
    for (id, params) in [("file.new", json!({})), ("page.rename", json!({"id": 1, "name": "Baseline"})), ("page.add", json!({"name": "Second"}))] {
        s.execute(id, &params).unwrap();
    }
    s
}

/// Everything a failed group must leave as it was.
#[derive(Debug, PartialEq)]
struct Snap {
    document: Option<Document>,
    undo_steps: usize,
    redo_steps: usize,
    revision: u64,
    journal: Vec<(String, Value)>,
}

fn snap(s: &Session) -> Snap {
    Snap {
        document: s.document().cloned(),
        undo_steps: s.history().map_or(0, |h| h.undo_len()),
        redo_steps: s.history().map_or(0, |h| h.redo_len()),
        revision: s.revision(),
        journal: s.journal().to_vec(),
    }
}

fn add_page(s: &mut Session, label: &str, name: &str) -> Result<u32> {
    s.edit(label, |d| d.add_page(Some(name)).map_err(|e| failed("test", e.to_string())))
}

// ---------- what a group records ----------

fn two_pages_in_a_group(s: &mut Session, _: &Value) -> Result<Value> {
    s.grouped("Two pages", |s| {
        add_page(s, "Add a", "A")?;
        add_page(s, "Add b", "B")?;
        Ok(json!({}))
    })
}

#[test]
fn grouped_edits_are_one_undo_step_named_for_the_group() {
    let mut s = session();
    let before = s.document().cloned().unwrap();
    let steps = s.history().unwrap().undo_len();

    s.run_spec(&spec("test.two", two_pages_in_a_group), &json!({})).unwrap();

    assert_eq!(s.document().map(|d| d.pages.len()), Some(4));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Two pages"));
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(s.document(), Some(&before));
}

fn empty_group(s: &mut Session, _: &Value) -> Result<Value> {
    s.grouped("Nothing", |_| Ok(json!({})))
}

#[test]
fn a_group_that_edits_nothing_records_nothing() {
    let mut s = session();
    let before = snap(&s);
    s.run_spec(&spec("test.empty", empty_group), &json!({})).unwrap();
    assert_eq!(Snap { journal: vec![], ..snap(&s) }, Snap { journal: vec![], ..before }, "no step, no revision");
}

// ---------- when a group fails ----------

/// A group that edits and fails; the command goes on and succeeds, having caught the failure.
fn failed_group_then_carry_on(s: &mut Session, _: &Value) -> Result<Value> {
    let outcome = s.grouped("Doomed", |s| {
        add_page(s, "Add", "Gone")?;
        // A command run inside the group is part of it: it is not journaled of its own.
        s.execute("page.add", &json!({"name": "Gone too"}))?;
        Err::<Value, _>(failed("test", "changed my mind"))
    });
    Ok(json!({ "group_said": outcome.unwrap_err().to_string(), "pages_now": s.document().map(|d| d.pages.len()) }))
}

#[test]
fn a_failed_group_restores_the_document_and_the_revision_and_journals_nothing_of_its_own() {
    let mut s = session();
    let before = snap(&s);

    let result = s.run_spec(&spec("test.carry_on", failed_group_then_carry_on), &json!({})).unwrap();

    assert_eq!(result["group_said"], "`test` failed: changed my mind");
    assert_eq!(result["pages_now"], 2, "inside the command, right after the group failed, the pages are back");
    let after = snap(&s);
    assert_eq!(
        (&after.document, after.undo_steps, after.redo_steps, after.revision),
        (&before.document, before.undo_steps, before.redo_steps, before.revision)
    );
    // The command succeeded and is journaled; the page.add it ran inside the group that was rolled back is not.
    assert_eq!(after.journal.len(), before.journal.len() + 1);
    assert_eq!(after.journal.last().map(|e| e.0.as_str()), Some("test.carry_on"));
    // And a group can be opened again: the failed one left nothing open.
    s.run_spec(&spec("test.two", two_pages_in_a_group), &json!({})).unwrap();
}

fn undo_in_a_group(s: &mut Session, _: &Value) -> Result<Value> {
    let said = s.grouped("Outer", |s| {
        let mut said = vec![];
        for id in ["edit.undo", "edit.redo", "file.new"] {
            said.push(s.execute(id, &json!({})).unwrap_err().to_string());
        }
        // A group inside a group.
        said.push(s.grouped("Inner", |_| Ok(json!({}))).unwrap_err().to_string());
        Ok(json!(said))
    })?;
    Ok(said)
}

#[test]
fn groups_do_not_nest_and_refuse_undo_redo_and_new() {
    let mut s = session();
    s.execute("edit.undo", &json!({})).unwrap();
    let before = snap(&s);
    let said = s.run_spec(&spec("test.undo_in_group", undo_in_a_group), &json!({})).unwrap();
    let said: Vec<&str> = said.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    // edit.redo is enabled here (a step was undone), so all three reach the group's refusal.
    for (said, id) in said.iter().zip(["edit.undo", "edit.redo", "file.new"]) {
        assert!(said.contains(id) && said.contains("inside a batch or other undo group"), "{id}: {said}");
    }
    assert!(said[3].contains("undo groups cannot nest"), "{}", said[3]);
    assert_eq!(snap(&s).document, before.document);
    assert_eq!(snap(&s).redo_steps, 1, "refused, not done");
}

fn group_outside_a_command_is_refused(s: &mut Session, _: &Value) -> Result<Value> {
    Ok(json!(s.grouped("Fine name", |_| Ok(json!({}))).is_ok()))
}

#[test]
fn a_group_is_refused_outside_a_running_command_and_without_a_document() {
    // Direct call: no command is running, so no group may open (its edits could be journaled one by one
    // and a panic would have nothing to put it back).
    let mut s = session();
    let before = snap(&s);
    let mut ran = false;
    let e = s
        .grouped("Direct", |_| {
            ran = true;
            Ok(())
        })
        .unwrap_err();
    assert!(!ran);
    assert!(matches!(&e, EngineError::Internal { msg, .. } if msg.contains("running command")), "{e:?}");
    assert_eq!(snap(&s), before);

    // From a command, but with no document.
    let mut none = Session::new();
    let result = none.run_spec(&spec("test.no_doc", group_outside_a_command_is_refused), &json!({})).unwrap();
    assert_eq!(result, json!(false));
}

fn group_with_a_bad_name(s: &mut Session, _: &Value) -> Result<Value> {
    let mut ran = false;
    let e = s
        .grouped("two\nlines", |_| {
            ran = true;
            Ok(json!({}))
        })
        .unwrap_err();
    Ok(json!({ "ran": ran, "error": e.to_string() }))
}

#[test]
fn a_group_refuses_a_name_that_breaks_the_name_rule_before_running() {
    let mut s = session();
    let r = s.run_spec(&spec("test.bad_name", group_with_a_bad_name), &json!({})).unwrap();
    assert_eq!(r["ran"], false);
    let text = r["error"].as_str().unwrap();
    assert!(text.contains("must not contain control characters") && !text.chars().any(char::is_control), "{text:?}");
}

// ---------- when a group panics ----------

fn panic_in_a_group(s: &mut Session, _: &Value) -> Result<Value> {
    s.grouped("Doomed", |s| {
        add_page(s, "Doomed", "Doomed")?;
        panic!("boom in a group")
    })
}

#[test]
fn a_panic_inside_a_group_the_command_does_not_catch_puts_the_session_back() {
    let mut s = session();
    let before = snap(&s);
    let e = s.run_spec(&spec("test.group_panic", panic_in_a_group), &json!({})).unwrap_err();
    assert!(matches!(&e, EngineError::Internal { msg, .. } if msg.contains("boom in a group")), "{e:?}");
    assert_eq!(s.panics_caught(), 1);
    assert_eq!(snap(&s), before);
    assert!(!s.in_group());
    // Nothing the group refuses is refused now.
    s.execute("edit.undo", &json!({})).unwrap();
    s.execute("file.new", &json!({})).unwrap();
}

/// The command catches the panic itself, as a caller of `catch_panic` around a call would, and goes on:
/// the group must not be left open, nor its half-made edit in the document.
fn catch_a_group_panic_and_carry_on(s: &mut Session, _: &Value) -> Result<Value> {
    let (title, revision, undo_steps) = (s.document().map(|d| d.title.clone()), s.revision(), s.history().map(|h| h.undo_len()));
    let caught = guard::catch_panic(|| {
        s.grouped::<Value>("Doomed", |s| {
            s.edit("Half", |d| {
                d.title = "half edited".into();
                Ok(())
            })?;
            // A command run inside the group raised the depth; the panic skips its way back down.
            s.depth += 3;
            panic!("boom in a group")
        })
    });
    Ok(json!({
        "caught": caught.is_err(),
        "in_group": s.in_group(),
        "title_unchanged": s.document().map(|d| d.title.clone()) == title,
        "revision_unchanged": s.revision() == revision,
        "undo_steps_unchanged": s.history().map(|h| h.undo_len()) == undo_steps,
        "depth_back": s.depth == 1,
        // A new group can be opened and works.
        "next_group_ok": s.grouped("Next", |s| add_page(s, "Add", "After")).is_ok(),
    }))
}

#[test]
fn a_panic_in_a_group_that_the_command_catches_leaves_no_group_and_no_half_edit() {
    let mut s = session();
    let r = s.run_spec(&spec("test.catch", catch_a_group_panic_and_carry_on), &json!({})).unwrap();
    assert_eq!(
        r,
        json!({"caught": true, "in_group": false, "title_unchanged": true, "revision_unchanged": true, "undo_steps_unchanged": true, "depth_back": true, "next_group_ok": true})
    );
}

// ---------- the page reads kept for the snap ----------

/// An edit, then a read of the page's, then an error: the revision is put back, and the revision the edit reached is reached again by the next edit.
fn read_then_fail(s: &mut Session, _: &Value) -> Result<Value> {
    add_page(s, "Edit", "Mid")?;
    // A read asked for while the command runs is given, and **not kept**: the revision it was taken at is one the failure takes back.
    let read = s.snap_page(1);
    assert!(read.is_some(), "the page is read for the command");
    assert!(s.snap_reads().is_empty(), "and not kept");
    Err(failed("test", "the command fails after its edit"))
}

#[test]
fn a_page_read_while_a_command_runs_is_not_kept_so_a_failed_command_leaves_no_read_of_what_it_edited() {
    let mut s = session();
    let outside = s.snap_page(1).unwrap();
    assert!(Arc::ptr_eq(&s.kept_snap_page(1).unwrap(), &outside), "a read asked for between commands is kept for the revision");
    let revision = s.revision();
    s.run_spec(&spec("test.read_then_fail", read_then_fail), &json!({})).unwrap_err();
    assert_eq!(s.revision(), revision, "the failure put the revision back");
    // The edit that comes next reaches the revision the failed command's own edit reached; the read taken in the failed command would have been found for it.
    add_page(&mut s, "Another", "Other").unwrap();
    assert!(s.kept_snap_page(1).is_none(), "nothing kept for the revision of another document");
    assert!(s.snap_reads().is_empty());
}

/// An edit through the session's own `edit` moves the revision and so drops the kept read; a call that changes nothing (`edit_if` saying so) moves nothing and keeps it.
#[test]
fn an_edit_drops_the_kept_read_and_one_that_changes_nothing_keeps_it() {
    let mut s = session();
    let first = s.snap_page(1).unwrap();
    s.edit_if("Nothing", |_| Ok(((), false))).unwrap();
    assert!(Arc::ptr_eq(&s.kept_snap_page(1).unwrap(), &first), "no change, no new revision, the same read");
    add_page(&mut s, "Edit", "Third").unwrap();
    assert!(s.kept_snap_page(1).is_none(), "the edit moved the revision");
    let second = s.snap_page(1).unwrap();
    assert!(!Arc::ptr_eq(&first, &second));
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(s.kept_snap_page(1).is_none(), "undo moved the revision");
}

// ------------------------------------------------------------------------------------------------------------------------------------- the guard of an edit

mod guard_of_an_edit {
    use std::sync::Arc;

    use diacraft_doc::{
        Cell, CellName, Document, ForeignData, Format, MAX_CELLS_PER_CONTAINER, MAX_NAME_BYTES, MAX_ROWS_PER_SECTION, MAX_SECTIONS_PER_SHEET,
        MAX_STYLES, Media, Page, Part, PartRole, RawAttrs, Row, Section, Shape, ShapeList, ShapeType, Sheet, Style, Text, TextPart, Value,
    };
    use diacraft_sheetxml::model::{
        OPEN_POOL_BYTES, SaveCaps, allocations_walked, held_bytes_of, save_check, save_check_within, save_figures, whole_walks,
    };
    use serde_json::json;

    use super::super::Session;
    use super::super::saveable::{CHARGE_PER_HELD, Room};
    use super::spec;
    use crate::error::{EngineError, Result};
    use crate::history::History;

    /// A drawing of `n` shapes that each have a sheet of their own, of ten sections, **and nothing in a shape equal to another's** (a reader that shares what is equal would make one
    /// of equal ones, and these stand for a drawing a reader that shares nothing makes: the model of the file a save wrote is then as large as the drawing).
    fn unshared(n: usize) -> Document {
        let mut doc = Document::empty();
        let mut page = Page::new(1, "P");
        let shapes: Vec<Arc<Shape>> = (0..n).map(|i| Arc::new(shape(u32::try_from(i + 1).unwrap()))).collect();
        page.shapes = ShapeList::from_vec(shapes);
        doc.pages.push(Arc::new(page));
        doc
    }

    fn shape(id: u32) -> Shape {
        let mut sheet = Sheet::default();
        sheet.cells.insert(CellName::new("c"), Cell::constant(Value::from_text(&format!("a{id}"))));
        for k in 0..10 {
            let mut section = Section::new(&format!("s{k}"), None);
            section.cells.insert(CellName::new("c"), Cell::constant(Value::from_text(&format!("{id}.{k}"))));
            sheet.sections.push(Arc::new(section));
        }
        let mut shape = Shape::new(id);
        shape.sheet = Arc::new(sheet);
        shape
    }

    /// A session that holds `doc`, counted whole as it is opened.
    fn opened(doc: Document) -> Session {
        let mut s = Session::new();
        s.replace_document("file.new", doc).expect("a document");
        s
    }

    /// The edit of shape `i`: its cell `c` is `text`, which makes a copy of the page's chunk of shapes, of the shape and of its sheet.
    fn write(s: &mut Session, i: usize, text: &str) -> Result<()> {
        s.edit("write", |doc| {
            let Some(page) = doc.pages.get_mut(0) else { return Ok(()) };
            let Some(shape) = Arc::make_mut(page).shapes.get_mut(i) else { return Ok(()) };
            Arc::make_mut(&mut Arc::make_mut(shape).sheet).cells.insert(CellName::new("c"), Cell::constant(Value::from_text(text)));
            Ok(())
        })
    }

    /// The edit of shape `i` that makes its sheet and sections its own: a copy of each.
    fn unshare(s: &mut Session, i: usize) -> Result<()> {
        s.edit("unshare", |doc| {
            let Some(page) = doc.pages.get_mut(0) else { return Ok(()) };
            let Some(shape) = Arc::make_mut(page).shapes.get_mut(i) else { return Ok(()) };
            for section in &mut Arc::make_mut(&mut Arc::make_mut(shape).sheet).sections {
                Arc::make_mut(section).del = !section.del;
            }
            Ok(())
        })
    }

    fn remove_a_shape(s: &mut Session, i: usize) -> Result<()> {
        s.edit("remove", |doc| {
            if let Some(page) = doc.pages.get_mut(0) {
                let page = Arc::make_mut(page);
                if page.shapes.len() > 3 {
                    page.shapes.remove(i % page.shapes.len());
                }
            }
            Ok(())
        })
    }

    fn duplicate_a_shape(s: &mut Session, i: usize) -> Result<()> {
        s.edit("duplicate", |doc| {
            if let Some(page) = doc.pages.get_mut(0) {
                let page = Arc::make_mut(page);
                if let Some(shape) = page.shapes.get(i % page.shapes.len().max(1)).cloned() {
                    page.shapes.push(shape);
                }
            }
            Ok(())
        })
    }

    thread_local! {
        /// How many times a group of three writes has run on this thread: the letter it writes.
        static ROUND: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    }

    /// Three writes of 50,000 characters or more, each of a letter the group before it did not write, so that the group is a change however often it runs: a group that leaves the
    /// drawing as it was is taken back whole and ends no redo step, which is not what this group is here to show.
    fn three_writes_in_a_group(s: &mut Session, _: &serde_json::Value) -> Result<serde_json::Value> {
        let letter = ROUND.with(|round| {
            let n = round.get();
            round.set(n.wrapping_add(1));
            char::from(b'a' + n % 26).to_string()
        });
        s.grouped("Three writes", |s| {
            for k in 0..3 {
                write(s, 0, &letter.repeat(50_000 + k))?;
            }
            Ok(json!({}))
        })
    }

    fn one_write(s: &mut Session, _: &serde_json::Value) -> Result<serde_json::Value> {
        write(s, 5, "cccc")?;
        Ok(json!({}))
    }

    fn three_small_writes_in_a_group(s: &mut Session, _: &serde_json::Value) -> Result<serde_json::Value> {
        s.grouped("Three small writes", |s| {
            for k in 0..3 {
                write(s, k + 1, "dddd")?;
            }
            Ok(json!({}))
        })
    }

    fn a_group_that_fails(s: &mut Session, _: &serde_json::Value) -> Result<serde_json::Value> {
        let before = s.model_held();
        let outcome = s.grouped("Fails", |s| {
            write(s, 1, &"f".repeat(50_000))?;
            write(s, 2, &"f".repeat(50_000))?;
            Err::<(), _>(crate::error::failed("test", "the group goes wrong"))
        });
        assert!(outcome.is_err());
        // The count is the one before the group, or more if the group let go of undo steps; it is never less than what the documents hold.
        assert!(s.model_held() >= before && s.model_held() >= s.model_held_exact());
        Ok(json!({}))
    }

    /// The count that is kept is never less than the count of the documents the session holds, whole, and is it when nothing it met was doubtful.
    fn held_as_whole(s: &Session, context: &str) {
        assert_eq!(s.published_held(), s.model_held().unwrap_or(0), "what the session told the process is its count {context}");
        let (kept, exact, drifted) = (s.model_held().expect("held"), s.model_held_exact().expect("held"), s.model_held_drifted().expect("held"));
        assert!(kept >= exact, "a count under what is held: {kept} against {exact} {context}");
        if !drifted {
            assert_eq!(kept, exact, "no allocation was met twice, so the count is exact {context}");
        }
    }

    /// A small deterministic generator, for sequences that are the same on every run.
    fn next(state: &mut u64) -> u64 {
        *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        *state >> 33
    }

    #[test]
    fn the_count_kept_is_the_count_of_the_documents_the_session_holds_through_edits_undo_redo_groups_and_the_limit_of_steps() {
        let group = spec("test.three_writes", three_writes_in_a_group);
        let mut s = opened(unshared(30));
        s.state.as_mut().unwrap().history = History::with_limit(8);
        held_as_whole(&s, "as opened");
        let mut random = 7u64;
        let mut ops = String::new();
        // Edits that write, unshare, undo, redo and group (the limit of steps lets the oldest go): every allocation the edits make is one the walk meets once, and the count is exact.
        for step in 0..300 {
            let r = next(&mut random);
            let i = usize::try_from(r % 30).unwrap();
            let did = match r % 10 {
                0..=3 => {
                    write(&mut s, i, &format!("v{}", r % 1000)).unwrap();
                    "write"
                }
                4 | 5 => {
                    unshare(&mut s, i).unwrap();
                    "unshare"
                }
                6 => {
                    let _ = s.execute("edit.undo", &json!({}));
                    "undo"
                }
                7 => {
                    let _ = s.execute("edit.redo", &json!({}));
                    "redo"
                }
                8 => {
                    // A group ends the redo steps, which the command's snapshot holds until the command ends: the count is then marked as one that may be more than what is held.
                    let redo_held = s.history().unwrap().redo_len() > 0;
                    s.run_spec(&group, &json!({})).unwrap();
                    if redo_held {
                        assert_eq!(s.model_held_drifted(), Some(true), "the redo steps that the command held were not taken from the count");
                        s.recount();
                    }
                    "group"
                }
                _ => {
                    // An edit that changes nothing leaves the count as it was.
                    let before = s.model_held();
                    s.edit_if("nothing", |_| Ok(((), false))).unwrap();
                    assert_eq!(s.model_held(), before);
                    "nothing"
                }
            };
            ops.push_str(&format!("{did} "));
            held_as_whole(&s, &format!("after step {step}: {ops}"));
            assert_eq!(s.model_held_drifted(), Some(false), "nothing of this kind is met twice, after step {step}: {ops}");
            assert!(s.history().unwrap().undo_len() <= 8);
        }
        // Shapes that are taken out and put in twice are the same allocation in two places: the count may be more than what is held, and is never less.
        let mut s = opened(unshared(30));
        s.state.as_mut().unwrap().history = History::with_limit(8);
        for step in 0..300 {
            let r = next(&mut random);
            match r % 8 {
                0 | 1 => write(&mut s, usize::try_from(r % 30).unwrap(), &format!("v{}", r % 1000)).unwrap(),
                2 => remove_a_shape(&mut s, usize::try_from(r % 30).unwrap()).unwrap(),
                3 | 4 => duplicate_a_shape(&mut s, usize::try_from(r % 30).unwrap()).unwrap(),
                5 => {
                    let _ = s.execute("edit.undo", &json!({}));
                }
                6 => {
                    let _ = s.execute("edit.redo", &json!({}));
                }
                _ => unshare(&mut s, usize::try_from(r % 30).unwrap()).unwrap(),
            }
            held_as_whole(&s, &format!("after step {step}"));
        }
    }

    #[test]
    fn a_group_lets_go_of_the_documents_its_edits_replace_and_a_failed_one_puts_the_count_back() {
        let group = spec("test.three_writes", three_writes_in_a_group);
        let mut s = opened(unshared(10));
        let base = s.model_held().unwrap();
        s.run_spec(&group, &json!({})).unwrap();
        held_as_whole(&s, "after the group");
        assert_eq!(s.model_held_drifted(), Some(false));
        // The three values are 150 KB, and the drawing holds the last of them, and the document before the group (the step it recorded) holds none: the edits between were let go of.
        let held = s.model_held().unwrap();
        assert!(held >= base + 50_000 && held < base + 100_000, "{held} against {base}: one value of the three and a copy of the page and the shape");
        assert_eq!(s.history().unwrap().undo_len(), 1);
        let fails = spec("test.group_fails", a_group_that_fails);
        s.run_spec(&fails, &json!({})).unwrap();
        assert_eq!(s.model_held_exact(), Some(held), "the group that failed is put back with the document");
    }

    /// A group that writes a cell and writes its old text back.
    fn there_and_back_in_a_group(s: &mut Session, _: &serde_json::Value) -> Result<serde_json::Value> {
        s.grouped("There and back", |s| {
            write(s, 1, &"t".repeat(50_000))?;
            write(s, 1, "first")?;
            Ok(json!({}))
        })
    }

    /// A group whose edits leave the drawing as it was is taken back whole: the drawing is the very document it was, no step is recorded and the redo steps stay, the
    /// revision is the one it was, and the count is the one the group began with, exactly (no undo step was let go of, so nothing is in doubt), also with a history that has let go of its
    /// oldest steps already (a limit of 8 steps, and 12 edits).
    #[test]
    fn a_group_that_leaves_the_drawing_as_it_was_is_taken_back_with_the_count_it_began_with() {
        let group = spec("test.there_and_back", there_and_back_in_a_group);
        for steps in [1_usize, 12] {
            let mut s = opened(unshared(10));
            s.state.as_mut().unwrap().history = History::with_limit(8);
            for k in 0..steps {
                write(&mut s, 1, if k == steps - 1 { "first" } else { "other" }).unwrap();
            }
            write(&mut s, 2, "second").unwrap();
            s.execute("edit.undo", &json!({})).unwrap();
            let (document, undo, redo, revision, held) = (
                Arc::clone(&s.state.as_ref().unwrap().doc),
                s.history().unwrap().undo_len(),
                s.history().unwrap().redo_len(),
                s.revision(),
                s.model_held(),
            );
            assert_eq!(redo, 1, "a step to redo, which a group that changes something ends");
            s.run_spec(&group, &json!({})).unwrap();
            let state = s.state.as_ref().unwrap();
            assert!(Arc::ptr_eq(&state.doc, &document), "{steps}: the very document it was");
            assert_eq!(
                (s.history().unwrap().undo_len(), s.history().unwrap().redo_len(), s.revision()),
                (undo, redo, revision),
                "{steps}: no step, the redo step stays, no revision"
            );
            assert_eq!((s.model_held(), s.model_held_drifted()), (held, Some(false)), "{steps}: the count it began with, in no doubt");
            held_as_whole(&s, "after a group taken back");
            s.execute("edit.redo", &json!({})).unwrap();
        }
    }

    #[test]
    fn a_save_keeps_the_count_exact_with_the_model_it_reads_the_file_as_held_beside_the_drawing() {
        let mut s = opened(unshared(20));
        write(&mut s, 0, "x").unwrap();
        let before = s.model_held().unwrap();
        let dir = std::env::temp_dir().join(format!("diacraft-held-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        s.execute("file.save_as", &json!({ "path": dir.join("a.vsdx").to_string_lossy() })).expect("a drawing of 20 shapes is saved");
        let _ = std::fs::remove_dir_all(&dir);
        held_as_whole(&s, "after a save");
        assert!(
            s.model_held().unwrap() > before,
            "the model the file reads as is held beside the drawing: {} against {before}",
            s.model_held().unwrap()
        );
        write(&mut s, 1, "y").unwrap();
        held_as_whole(&s, "after an edit after a save");
    }

    /// The edit of shape `i` that adds `n` cells to its sheet: structure that nothing takes away.
    fn add_cells(s: &mut Session, i: usize, n: usize) -> Result<()> {
        s.edit("add cells", |doc| {
            let Some(page) = doc.pages.get_mut(0) else { return Ok(()) };
            let Some(shape) = Arc::make_mut(page).shapes.get_mut(i) else { return Ok(()) };
            let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
            for k in 0..n {
                sheet.cells.insert(CellName::new(&format!("n{k}")), Cell::new());
            }
            Ok(())
        })
    }

    #[test]
    fn a_document_that_is_a_step_and_the_saved_one_is_let_go_of_once_when_the_edit_is_judged_past_the_figure() {
        // The opened drawing is the saved one (`clean`) and, after one edit, the oldest undo step: the same document in two of the places the judgement lists. Let go of twice it would free
        // what it does not, and the edit that adds cells beside what it takes away would be judged as no larger.
        let mut s = opened(unshared(500));
        s.model_most = s.model_held().unwrap() / 2;
        write(&mut s, 0, "bbbb").expect("an edit that makes the drawing no larger");
        assert!(add_cells(&mut s, 3, 200).is_err(), "200 cells more than the drawing had, past the figure");
        write(&mut s, 1, "cccc").expect("and an edit that makes it no larger is made");
    }

    fn two_writes_after_an_undo(s: &mut Session, _: &serde_json::Value) -> Result<serde_json::Value> {
        write(s, 5, "dddd")?;
        write(s, 6, "eeee")?;
        Ok(json!({}))
    }

    #[test]
    fn an_edit_after_one_that_ended_the_redo_steps_in_the_same_command_is_judged_with_the_redo_steps_the_command_still_holds() {
        let mut s = opened(unshared(500));
        s.model_most = s.model_held().unwrap() / 2;
        write(&mut s, 0, "bbbb").unwrap();
        write(&mut s, 1, "cccc").unwrap();
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(s.history().unwrap().redo_len(), 1);
        // The first of the two edits ends the redo step, which the snapshot of the command still holds; the second must be judged with it, and is made.
        s.run_spec(&spec("test.two_writes", two_writes_after_an_undo), &json!({})).expect("two edits that make the drawing no larger");
        held_as_whole(&s, "after the command");
    }

    /// The edit that puts shape `i` in front of the others of its page (a z-order change): it is the same allocation in another place, and the shapes after it shift by one.
    fn to_the_front(s: &mut Session, i: usize) -> Result<()> {
        s.edit("order", |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
            if let Some(shape) = page.shapes.remove(i) {
                page.shapes.push(shape);
            }
            Ok(())
        })
    }

    fn delete_one(s: &mut Session, i: usize) -> Result<()> {
        s.edit("delete", |doc| {
            Arc::make_mut(doc.pages.get_mut(0).expect("the page")).shapes.remove(i);
            Ok(())
        })
    }

    /// The edit that makes a copy of shape `i`: a shape of its own that holds the sheet the first holds.
    fn duplicate_one(s: &mut Session, i: usize, id: u32) -> Result<()> {
        s.edit("duplicate", |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
            let mut copy = Shape::clone(page.shapes.get(i).expect("a shape"));
            copy.id = id;
            page.shapes.push(Arc::new(copy));
            Ok(())
        })
    }

    /// The edit that takes shapes `i` and the one after it into a group (a shape of its own that holds them as members).
    fn group_two(s: &mut Session, i: usize, id: u32) -> Result<()> {
        s.edit("group", |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
            let (a, b) = (page.shapes.remove(i).expect("a shape"), page.shapes.remove(i).expect("the next"));
            let mut group = Shape::new(id);
            group.children = ShapeList::from_vec(vec![a, b]);
            page.shapes.push(Arc::new(group));
            Ok(())
        })
    }

    /// What a count of the whole of the session's documents looks at: the allocations of one walk of them all.
    fn whole(s: &Session) -> u64 {
        let before = allocations_walked();
        s.model_held_exact().expect("held");
        allocations_walked() - before
    }

    #[test]
    fn an_edit_that_puts_shapes_in_other_places_costs_what_it_changed_and_no_walk_of_the_drawing() {
        let mut s = opened(unshared(3_000));
        let all = whole(&s);
        assert!(all > 30_000, "the allocations of the drawing: {all}");
        type Op = fn(&mut Session) -> Result<()>;
        let ops: [(&str, Op); 4] = [
            ("order to the front", |s| to_the_front(s, 10)),
            ("delete", |s| delete_one(s, 20)),
            ("duplicate", |s| duplicate_one(s, 30, 90_001)),
            ("group", |s| group_two(s, 40, 90_002)),
        ];
        for (name, op) in ops {
            let (walks, touched) = (whole_walks(), allocations_walked());
            op(&mut s).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(whole_walks(), walks, "{name}: no walk of the drawing");
            let walked = allocations_walked() - touched;
            // The shapes that shifted (a list of 3,000 in chunks of 64), each looked at once, and none of their sheets.
            assert!(walked < all / 5, "{name}: what was looked at, {walked}, is not the drawing, {all}");
            held_as_whole(&s, name);
        }
        // Past the figure, the edits that make the drawing no larger are made as cheaply, and the two that add a shape are refused, in words, as cheaply.
        s.model_most = s.model_held().unwrap() / 2;
        let (walks, touched) = (whole_walks(), allocations_walked());
        to_the_front(&mut s, 11).expect("the same shapes in another order");
        delete_one(&mut s, 21).expect("a shape the fewer");
        let refused = [duplicate_one(&mut s, 31, 90_003), group_two(&mut s, 41, 90_004)];
        assert!(refused.iter().all(Result::is_err), "a shape more, past the figure: {refused:?}");
        assert_eq!(whole_walks(), walks, "no walk of the drawing, for an edit made or refused");
        // Each is judged against the steps the history holds and the saved drawing, which share what they do not hold at the places that shifted: a few times the shapes that moved, and not the
        // drawing for each (the whole of it is {all}).
        assert!(allocations_walked() - touched < 2 * all, "four edits looked at {} allocations", allocations_walked() - touched);
    }

    /// The edit that replaces shape `i` by a copy of it (a shape of its own that holds the sheet the first held).
    fn replace_by_a_copy(s: &mut Session, i: usize, id: u32) -> Result<()> {
        s.edit("replace", |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
            let mut copy = Shape::clone(page.shapes.get(i).expect("a shape"));
            copy.id = id;
            page.shapes.remove(i);
            page.shapes.push(Arc::new(copy));
            Ok(())
        })
    }

    #[test]
    fn what_a_copy_shares_is_the_doubt_of_the_count_and_the_count_is_made_whole_only_when_the_doubt_could_be_what_passes_the_figure() {
        let mut s = opened(unshared(500));
        let held = s.model_held().unwrap();
        // A figure a little over what is held. Each copy of a shape holds the sheet that is held already, which the count takes as new: it is over what is held by thirty sheets, and
        // the figure is passed by the count and not by the drawing.
        s.model_most = held + 100_000;
        let walks = whole_walks();
        for k in 0..30 {
            let before = whole_walks();
            duplicate_one(&mut s, 3, 90_000 + k).unwrap_or_else(|e| panic!("copy {k}: {e}"));
            if whole_walks() > before {
                assert_eq!(s.model_held_drifted(), Some(false), "a count made whole has no doubt left (copy {k})");
            }
        }
        let made_whole = whole_walks() - walks;
        assert!(
            (1..=8).contains(&made_whole),
            "the count was made whole {made_whole} times in thirty copies, when it passed the figure and the doubt could be the whole of it"
        );
        held_as_whole(&s, "after thirty copies");
        // Far past the figure, the doubt of a copy is not the whole of what passes it, and nothing is walked: the copy is refused for the shape it adds, with no count of the drawing.
        s.model_most = held / 2;
        let walks = whole_walks();
        assert!(duplicate_one(&mut s, 4, 91_000).is_err());
        // An edit that takes a shape away and puts a copy of it in its place makes the drawing no larger, though the copy's sheet is counted as new beside the one it shares.
        replace_by_a_copy(&mut s, 5, 91_001).expect("the sheet it shares is the doubt, and is not taken for growth");
        assert_eq!(whole_walks(), walks, "no walk of the drawing");
    }

    #[test]
    fn an_edit_that_counted_a_great_deal_that_may_be_held_already_is_judged_by_the_two_drawings_counted_whole() {
        // A shape that holds a sheet of 4,000 sections (about 10 MB), and the edit that replaces it by a copy of itself: the copy's sheet is the one held, and is counted as new beside it.
        let mut doc = unshared(20);
        let mut sheet = Sheet::default();
        for k in 0..4_000 {
            let mut section = Section::new(&format!("h{k}"), None);
            section.cells.insert(CellName::new("c"), Cell::new());
            sheet.sections.push(Arc::new(section));
        }
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        Arc::make_mut(page.shapes.get_mut(7).unwrap()).sheet = Arc::new(sheet);
        let mut s = opened(doc);
        s.model_most = s.model_held().unwrap() / 2;
        let walks = whole_walks();
        replace_by_a_copy(&mut s, 7, 92_000).expect("the drawing is no larger");
        assert_eq!(
            whole_walks() - walks,
            2,
            "what it counted that may be held already was more than the doubt that is taken on trust: the two drawings are counted whole"
        );
    }

    #[test]
    fn the_document_that_was_opened_is_held_by_the_model_a_save_compares_with_and_is_not_freed_with_the_step_that_is_it() {
        // Before a save the model the file reads as is the document that was opened, and after the first edit that document is the oldest undo step as well: letting go of the step
        // frees nothing, and the count says so.
        let mut s = Session::new();
        s.replace_document_from("file.open", unshared(300), crate::file::OpenFile::new(std::path::Path::new("a.vsdx"), Vec::new())).unwrap();
        s.model_most = s.model_held().unwrap() + 60_000;
        for k in 0..12 {
            write(&mut s, k, &format!("v{k}")).unwrap_or_else(|e| panic!("edit {k}: {e}"));
            held_as_whole(&s, &format!("after edit {k}"));
        }
    }

    #[test]
    fn the_session_tells_the_process_what_it_holds_and_the_guard_keeps_its_drawing_within_the_figure_less_what_another_session_holds() {
        let base = crate::memory::held();
        let mut b = opened(unshared(500));
        let held = b.model_held().unwrap();
        assert_eq!(crate::memory::held() - base, held, "a session with no file holds what it counts, in the ledger of the process");
        // A figure that leaves room for 200 cells more, beside nothing else.
        b.model_most = held + held / 2;
        add_cells(&mut b, 2, 200).expect("room for them");
        let after_one = b.model_held().unwrap();
        assert_eq!(crate::memory::held() - base, after_one, "the hold moves with each edit");
        b.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(crate::memory::held() - base, b.model_held().unwrap(), "and with an undo, which leaves the count as it was");
        // Another session in the process holds a drawing of the same size: what is left of the figure for the first is what that one does not hold, and 200 cells more are refused.
        let a = opened(unshared(500));
        let others = a.model_held().unwrap();
        assert_eq!(crate::memory::held() - base, b.model_held().unwrap() + others);
        let refused = add_cells(&mut b, 3, 200).expect_err("the other session holds what the figure left");
        assert!(refused.to_string().contains("hold more than"), "{refused}");
        // When the other session is gone its hold is given back, and the edit is made.
        drop(a);
        assert_eq!(crate::memory::held() - base, b.model_held().unwrap(), "a dropped session gives its hold back");
        add_cells(&mut b, 3, 200).expect("room for them again");
    }

    #[test]
    fn the_model_a_save_keeps_is_in_the_figure_of_the_session_and_not_in_the_ledger_of_the_process() {
        // After a save the count has the saved model beside the drawing (a second model, which the process's ledger holds in the file the save wrote), and what the session
        // publishes is what the drawing and its steps have grown by: a read beside it is refused only where it was refused before the count.
        let mut s = opened(unshared(300));
        write(&mut s, 0, "bbbb").unwrap();
        let dir = std::env::temp_dir().join(format!("diacraft-held-p200-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let before = s.model_held().unwrap();
        s.execute("file.save_as", &json!({ "path": dir.join("a.vsdx").to_string_lossy() })).expect("a drawing of 300 shapes is saved");
        let _ = std::fs::remove_dir_all(&dir);
        let state = s.state.as_ref().unwrap();
        let (extra, opened) = (state.baseline_extra, state.opened);
        assert!(extra > before / 2, "the saved model is a second model beside the drawing: {extra} against {before}");
        assert_eq!(
            s.hold.bytes(),
            s.published_held().saturating_sub(opened).saturating_sub(extra),
            "the hold is the count less the open's and the saved model"
        );
        // A drawing that no file made holds its whole count in the ledger, the saved model apart: the drawing and its steps, as they were before the save and a step more.
        assert!(
            s.hold.bytes() + before / 50 >= before && s.hold.bytes() < before + before / 50,
            "the drawing and its steps, without the saved model: {} against {before}",
            s.hold.bytes()
        );
        // The figure of the session's own edits has the saved model besides, and a drawing that fits is edited.
        s.model_most = before + 40_000;
        add_cells(&mut s, 2, 50).expect("the figure is what the drawing and its steps may hold");
    }

    #[test]
    fn the_figure_of_a_session_opened_from_a_file_is_not_less_what_its_own_file_holds() {
        // The file's bytes and the model it read are held in the ledger of the process for as long as the drawing is open; they are the drawing's own, and what the figure is less is what
        // the others hold. A figure with room for a few cells is not taken from by 8 MB of the session's own file.
        let mut s = Session::new();
        let file = crate::file::OpenFile::new(std::path::Path::new("a.vsdx"), vec![0u8; 5_000_000]).with_model_bytes(3_000_000);
        s.replace_document_from("file.open", unshared(500), file).unwrap();
        assert!(s.held_memory().drawing >= 8_000_000, "the file holds its bytes and the model: {}", s.held_memory().drawing);
        s.model_most = s.model_held().unwrap() + 40_000;
        add_cells(&mut s, 2, 50).expect("a few cells fit the figure, and the session's own file is not taken from it");
    }

    /// A history of the two newest steps of `s` that holds what a cap of 130 bytes lets two steps of 60 hold, and a count made whole beside it.
    fn with_a_history_at_a_cap(s: &mut Session) {
        let steps: Vec<Arc<Document>> = s.history().unwrap().undo_documents().cloned().collect();
        let mut history = History::with_limits(1_000, 130);
        for doc in &steps[steps.len() - 2..] {
            history.record(Arc::from("edit"), Arc::clone(doc), 60);
        }
        s.state.as_mut().unwrap().history = history;
        s.recount();
        assert_eq!(s.model_held_drifted(), Some(false), "a count made whole has no doubt");
    }

    #[test]
    fn a_step_the_history_lets_go_of_for_its_own_bytes_is_taken_from_the_count_and_the_next_edit_past_the_figure_makes_no_recount() {
        let mut s = opened(unshared(300));
        for k in 0..3 {
            write(&mut s, k, "bbbb").unwrap();
        }
        with_a_history_at_a_cap(&mut s);
        // An edit whose step is charged more than the cap (the charge is the step's own, a few kilobytes) lets the two older steps go: what they free is taken from the count, which
        // is the count of what is held and is not marked as one that may be more.
        write(&mut s, 5, "cccc").unwrap();
        assert_eq!(s.history().unwrap().undo_len(), 1, "the cap let the older steps go");
        assert_eq!(s.model_held_drifted(), Some(false), "the count took from itself what the steps freed");
        held_as_whole(&s, "after the history cut its steps");
        // The next edit past the figure is judged by the count and not by a walk of the drawing.
        let walks = whole_walks();
        s.model_most = s.model_held().unwrap() / 2;
        write(&mut s, 6, "dddd").expect("the same size, past the figure");
        assert_eq!(whole_walks(), walks, "no recount: the count was exact");
        held_as_whole(&s, "after the edit past the figure");
    }

    #[test]
    fn a_step_the_history_lets_go_of_as_an_undo_puts_one_in_the_other_direction_is_taken_from_the_count() {
        let mut s = opened(unshared(300));
        for k in 0..3 {
            write(&mut s, k, "bbbb").unwrap();
        }
        with_a_history_at_a_cap(&mut s);
        // The first undo puts one step in the redo direction, which keeps the newest whatever it holds: nothing goes.
        s.step_history("edit.undo", true).unwrap();
        assert_eq!(s.model_held_drifted(), Some(false));
        // The second puts another beside it, and the two hold more than the cap: the farthest goes, and the count takes what it frees.
        let walks = whole_walks();
        s.step_history("edit.undo", true).unwrap();
        assert_eq!((s.history().unwrap().undo_len(), s.history().unwrap().redo_len()), (0, 1), "the cap let a redo step go");
        assert_eq!(s.model_held_drifted(), Some(false), "on an undo, the count is exact");
        assert_eq!(whole_walks(), walks, "and it was not made again");
        held_as_whole(&s, "after an undo that cut a step");
    }

    #[test]
    fn the_steps_the_history_cuts_for_an_edit_a_command_makes_are_let_go_of_by_its_snapshot_and_taken_from_the_count() {
        // A command keeps a snapshot of the history, which holds the steps the history cuts as the command's edit records its own: the snapshot lets them go as it does for what a plan lets
        // go of, so that what they free is freed and the count says so.
        let mut s = opened(unshared(300));
        for k in 0..3 {
            write(&mut s, k, "bbbb").unwrap();
        }
        with_a_history_at_a_cap(&mut s);
        let walks = whole_walks();
        s.run_spec(&spec("test.one_write", one_write), &json!({})).unwrap();
        assert_eq!(s.history().unwrap().undo_len(), 1, "the cap let the older steps go");
        assert_eq!(s.model_held_drifted(), Some(false), "the snapshot let them go too, and the count took what they freed");
        assert_eq!(whole_walks(), walks, "no recount");
        held_as_whole(&s, "after a command whose edit made the history cut steps");
    }

    #[test]
    fn a_step_the_history_lets_go_of_inside_a_command_is_held_by_the_commands_snapshot_and_the_count_says_it_may_be_more() {
        // A command keeps a snapshot of the history to put back if it fails, so a step the history cuts while it runs is freed when it ends and not now.
        let mut s = opened(unshared(300));
        for k in 0..3 {
            write(&mut s, k, "bbbb").unwrap();
        }
        with_a_history_at_a_cap(&mut s);
        s.execute("edit.undo", &json!({})).unwrap();
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!((s.history().unwrap().undo_len(), s.history().unwrap().redo_len()), (0, 1), "the cap let a redo step go");
        assert_eq!(s.model_held_drifted(), Some(true), "the snapshot held the step the count took");
    }

    #[test]
    fn an_edit_after_a_save_does_not_walk_the_model_the_save_kept_and_an_undo_that_finds_no_step_says_why() {
        let mut s = opened(unshared(1_500));
        let dir = std::env::temp_dir().join(format!("diacraft-held-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        write(&mut s, 0, "bbbb").unwrap();
        s.execute("file.save_as", &json!({ "path": dir.join("a.vsdx").to_string_lossy() })).expect("a drawing of 1,500 shapes is saved");
        let _ = std::fs::remove_dir_all(&dir);
        // The model the file reads as is held beside the drawing, and shares nothing with it: the drawing and it are past the figure, and the drawing alone is not.
        // A figure that the drawing and its steps are within and that the saved model beside them passes: the drawing is not refused a shape because it was saved.
        let held = s.model_held().unwrap();
        s.model_most = held * 3 / 4;
        duplicate_one(&mut s, 3, 93_000)
            .expect("a shape more: the figure is what the drawing and its steps may hold, and the saved model is held beside it");
        // The figure is what the drawing and its steps may hold: a figure of nothing leaves the drawing and its steps past it.
        s.model_most = 0;
        let all = whole(&s);
        let (walks, touched) = (whole_walks(), allocations_walked());
        for k in 0..5 {
            write(&mut s, 10 + k, "cccc").unwrap_or_else(|e| panic!("edit {k}: {e}"));
        }
        assert_eq!(whole_walks(), walks, "no walk of the drawing");
        let walked = allocations_walked() - touched;
        assert!(
            walked < all / 4,
            "five edits after a save look at {walked} of the {all} allocations of what is held: the model the save kept is not walked"
        );
        held_as_whole(&s, "after the edits");
        // The steps were let go of to keep the drawing within its memory, and an undo that finds none says so.
        assert!(s.history().unwrap().drawing_was_cut());
        while s.history().unwrap().undo_len() > 0 {
            s.execute("edit.undo", &json!({})).unwrap();
        }
        let refused = s.execute("edit.undo", &json!({})).expect_err("no step is left");
        assert!(refused.to_string().contains("the older steps were let go to keep the drawing within its memory"), "{refused}");
    }

    #[test]
    fn the_redo_steps_an_edit_ends_are_let_go_of_by_the_count() {
        let mut s = opened(unshared(10));
        for k in 0..5 {
            write(&mut s, k, &"r".repeat(30_000)).unwrap();
        }
        let top = s.model_held().unwrap();
        for _ in 0..3 {
            s.execute("edit.undo", &json!({})).unwrap();
        }
        assert_eq!(s.model_held(), Some(top), "an undo moves a document and holds the same");
        write(&mut s, 7, "short").unwrap();
        held_as_whole(&s, "after an edit that ended three redo steps");
        assert_eq!(s.history().unwrap().redo_len(), 0);
        assert!(
            s.model_held().unwrap() < top,
            "the strings of the three steps that are gone are let go of: {} against {top}",
            s.model_held().unwrap()
        );
    }

    #[test]
    fn past_the_figure_the_oldest_undo_steps_make_room_and_an_edit_that_cannot_be_made_to_fit_is_refused_with_nothing_changed() {
        let mut s = opened(unshared(10));
        // Each edit writes a value of 100 KB: a new string, held by the step before it until that step is let go of.
        write(&mut s, 0, &"a".repeat(100_000)).unwrap();
        let base = s.model_held().unwrap();
        s.model_most = base + 450_000;
        for k in 0..30 {
            write(&mut s, 0, &format!("{}{k}", "b".repeat(100_000))).unwrap_or_else(|e| panic!("edit {k}: {e}"));
            assert!(s.model_held().unwrap() <= s.model_most, "past the figure after edit {k}: {}", s.model_held().unwrap());
            held_as_whole(&s, &format!("after edit {k}"));
        }
        let steps = s.history().unwrap().undo_len();
        assert!((2..=5).contains(&steps), "the undo steps that fit beside the drawing: {steps}");
        // An edit that makes the drawing alone more than the figure: no step to let go of makes room, and it is refused in words.
        let (document, revision, held) = (s.document().cloned(), s.revision(), s.model_held());
        let refused = write(&mut s, 1, &"c".repeat(1_000_000)).expect_err("a value of 1 MB when the figure is 450 KB over the drawing");
        let EngineError::Failed { msg, .. } = &refused else { panic!("{refused:?}") };
        assert!(msg.contains("hold more than") && msg.contains("Nothing was changed"), "{msg}");
        assert_eq!((s.document().cloned(), s.revision(), s.model_held(), s.history().unwrap().undo_len()), (document, revision, held, steps));
        // The drawing is past the figure now (another program's file made it so): an edit that makes it no larger is made, with the undo steps let go of that it needs.
        s.model_most = s.model_held_exact().unwrap() / 2;
        write(&mut s, 0, &format!("{}!", "d".repeat(100_000))).expect("a value of the length of the one it replaces");
        assert!(s.history().unwrap().undo_len() <= 1, "no step beside a drawing that is past the figure: {}", s.history().unwrap().undo_len());
        held_as_whole(&s, "past the figure");
        // And one that makes it larger is refused.
        let long = write(&mut s, 0, &"e".repeat(20_000_000)).expect_err("characters past the one slack of an edit make the drawing larger");
        let words = long.to_string();
        assert!(
            words.contains("the text of the cells") && words.contains("a shorter text") && !words.contains("share a sheet"),
            "worded for the characters: {words}"
        );
        let wide = add_cells(&mut s, 2, 3_000).expect_err("cells that nothing takes away, past the figure");
        let words = wide.to_string();
        assert!(words.contains("of shapes, sheets and sections") && words.contains("share a sheet"), "worded for the structure: {words}");
        write(&mut s, 0, &"e".repeat(100_100)).expect("a few more characters than the value it replaces are not a larger drawing");
    }

    /// A drawing read from a VSDX file (its stamp is pending, and keeps the document it was read as), edited ten times with room for eight steps, so that **no step holds the document it was
    /// read as any more**, and saved: the document the stamp keeps is held by nothing else (the baseline is the model the save read back). `resolved` asks for the stamp, which lets go of it.
    fn read_edited_and_saved(n: usize, resolved: bool) -> Session {
        let path = std::path::Path::new("a.vsdx");
        let mut s = Session::new();
        s.replace_document_from("file.open", unshared(n), crate::file::OpenFile::new(path, Vec::new()).with_pending_content_stamp())
            .expect("a document");
        s.state.as_mut().expect("a state").history = History::with_limit(8);
        for k in 0..10 {
            write(&mut s, k % 3, &format!("v{k}")).expect("an edit");
        }
        assert_eq!(s.history().unwrap().undo_len(), 8, "the step that held the document the drawing was read as is gone");
        let saved = s.save_inputs().expect("inputs").doc;
        s.mark_saved(&saved, crate::file::OpenFile::new(path, Vec::new()), Document::clone(&saved));
        if resolved {
            let _ = s.content_stamp();
            assert!(!s.content_stamp_pending());
        }
        s
    }

    #[test]
    fn the_document_a_pending_stamp_keeps_is_counted_by_the_session_once_nothing_else_holds_it() {
        // (The blocker of the re-review: a kept document is memory, and was held by no count.)
        let kept = read_edited_and_saved(200, false);
        assert!(kept.content_stamp_pending());
        let freed = read_edited_and_saved(200, true);
        let (with, without) = (kept.model_held_exact().unwrap(), freed.model_held_exact().unwrap());
        assert!(with > without, "the document the stamp keeps is in the count: {with} against {without} once the stamp has let go of it");
        held_as_whole(&kept, "with the stamp pending, after the save");
        assert_eq!(kept.model_held(), Some(with), "the count kept is the count of the documents whole");
        // Counted by the allocations it holds **that nothing else does**: the document shares the shapes the edits did not copy with the drawing, and those are counted once.
        let drawing = kept.document().expect("a document");
        let alone = held_bytes_of([drawing], u64::MAX);
        let read = kept
            .state
            .as_ref()
            .and_then(|state| state.source.as_ref())
            .and_then(|file| file.content_stamp_cell().read_model())
            .expect("the document kept");
        let both = held_bytes_of([drawing, &*read], u64::MAX);
        assert!(
            both < alone + held_bytes_of([&*read], u64::MAX),
            "the shapes the edits did not copy are counted once: {both} against {alone} + the document alone"
        );
        // The process is told what the session holds, **the document the stamp keeps included** (it is not the model a save keeps, which the file's own hold stands for): the count less what
        // it was when the file was opened and less that model.
        let state = kept.state.as_ref().expect("a state");
        let model_a_save_keeps = state.baseline_extra;
        assert_eq!(kept.hold.bytes(), with.saturating_sub(state.opened).saturating_sub(model_a_save_keeps));
        let freed_extra = freed.state.as_ref().expect("a state").baseline_extra;
        assert_eq!(
            model_a_save_keeps, freed_extra,
            "the model a save keeps is the same with the stamp pending and made: the kept document is not part of it"
        );
    }

    #[test]
    fn a_stamp_that_has_been_made_lets_go_of_the_document_and_the_next_edit_makes_the_count_whole_again() {
        let mut s = read_edited_and_saved(200, false);
        held_as_whole(&s, "with the document kept");
        let with = s.model_held_exact().unwrap();
        let _ = s.content_stamp();
        assert!(!s.content_stamp_pending());
        let without = s.model_held_exact().unwrap();
        assert!(without < with, "the document is let go of when the stamp is made: {without} against {with}");
        // The count has not been told yet, and says so: it may be more than what is held.
        assert_eq!(s.model_held_drifted(), Some(true));
        assert!(s.model_held().unwrap() >= without);
        write(&mut s, 5, "after").expect("an edit");
        held_as_whole(&s, "after the stamp let go");
        // Past the figure the count is made whole before an edit is judged by it: the let-go document is not counted against it.
        s.model_most = without + 1_000_000;
        write(&mut s, 6, "after again").expect("an edit that fits once the document the stamp kept is let go of");
        held_as_whole(&s, "past the figure");
    }

    #[test]
    fn edits_undo_and_groups_after_a_save_do_not_take_from_the_count_what_the_kept_document_still_holds() {
        let group = spec("test.three_writes", three_writes_in_a_group);
        let mut s = read_edited_and_saved(200, false);
        let mut random = 11u64;
        for k in 0..30 {
            match next(&mut random) % 4 {
                0 => write(&mut s, usize::try_from(next(&mut random) % 200).unwrap(), &format!("w{k}")).expect("an edit"),
                1 => {
                    let _ = s.execute("edit.undo", &json!({}));
                }
                2 => {
                    let _ = s.execute("edit.redo", &json!({}));
                }
                _ => {
                    s.run_spec(&group, &json!({})).expect("a group");
                }
            }
            held_as_whole(&s, &format!("after step {k}"));
        }
        assert!(s.content_stamp_pending(), "none of it made the stamp");
        assert!(s.model_held_exact().unwrap() > held_bytes_of([s.document().unwrap()], u64::MAX), "the kept document is still held, and counted");
    }

    #[test]
    fn an_edit_refused_for_the_document_a_pending_stamp_keeps_is_judged_again_once_the_stamp_has_let_go_of_it() {
        // A drawing is not refused an edit because it was read from a foreign file and saved: the document the stamp keeps is memory the session counts, and **a refusal it may be the cause of
        // makes the stamp** (which lets go of it) and judges the edit again. The tightest figure at which a drawing whose stamp is made takes the edit is found by search; the same drawing with
        // its stamp pending, at that figure, takes it too, and has made the stamp.
        let accepts = |most: u64| {
            let mut s = read_edited_and_saved(200, true);
            s.model_most = most;
            add_cells(&mut s, 3, 3_000).is_ok()
        };
        let (mut low, mut high) = (0u64, read_edited_and_saved(200, true).model_held_exact().unwrap().saturating_mul(2));
        assert!(accepts(high) && !accepts(low), "the search starts from a figure that takes the edit and one that does not");
        while high - low > 1 {
            let middle = low + (high - low) / 2;
            if accepts(middle) {
                high = middle;
            } else {
                low = middle;
            }
        }
        let tight = high;
        let mut kept = read_edited_and_saved(200, false);
        assert!(kept.content_stamp_pending());
        kept.model_most = tight;
        add_cells(&mut kept, 3, 3_000).expect("the edit is made: what the stamp kept is let go of, and the drawing fits");
        assert!(!kept.content_stamp_pending(), "the refusal made the stamp, which let go of the document");
        assert!(kept.content_stamp().is_some(), "and the stamp is the content's as it was read");
        held_as_whole(&kept, "after the edit judged again");
        // Under that figure the drawing does not fit with or without the document: refused in words, as the drawing alone is, and nothing is changed.
        let mut tighter = read_edited_and_saved(200, false);
        tighter.model_most = low;
        let (document, revision) = (tighter.document().cloned(), tighter.revision());
        let refused = add_cells(&mut tighter, 3, 3_000).expect_err("the drawing alone does not fit");
        assert!(refused.to_string().contains("hold more than") && refused.to_string().contains("Nothing was changed"), "{refused}");
        assert_eq!((tighter.document().cloned(), tighter.revision()), (document, revision));
        // An edit that is made without the figure being in question does not make the stamp.
        let mut easy = read_edited_and_saved(200, false);
        add_cells(&mut easy, 3, 3_000).expect("an edit");
        assert!(easy.content_stamp_pending(), "no refusal, no stamp");
    }

    #[test]
    fn an_edit_past_the_figure_does_not_count_the_drawing_whole_and_neither_do_an_undo_a_redo_and_an_edit_after_them() {
        let walks = whole_walks();
        let mut s = opened(unshared(2_000));
        assert_eq!(whole_walks(), walks + 1, "the drawing is counted whole once, as it is opened");
        let held = s.model_held().unwrap();
        // The figure is half of what the drawing holds: it is past it before the first edit.
        s.model_most = held / 2;
        let walks = whole_walks();
        for k in 0..50 {
            write(&mut s, (k * 37) % 2_000, "bbbb").unwrap_or_else(|e| panic!("edit {k}: {e}"));
        }
        // The steps are let go of as the figure is passed, so there is one to undo and to redo.
        assert_eq!(s.history().unwrap().undo_len(), 1);
        s.execute("edit.undo", &json!({})).expect("an undo");
        s.execute("edit.redo", &json!({})).expect("a redo");
        s.execute("edit.undo", &json!({})).expect("an undo");
        write(&mut s, 5, "cccc").expect("the first edit after a redo");
        s.run_spec(&spec("test.three_small_writes", three_small_writes_in_a_group), &json!({})).expect("a group");
        assert_eq!(whole_walks(), walks, "no edit, undo, redo or group of a drawing past the figure counted it whole");
        assert!(s.history().unwrap().undo_len() <= 2, "past the figure the steps are let go of: {}", s.history().unwrap().undo_len());
        held_as_whole(&s, "after them");
        // The same below the figure.
        let mut s = opened(unshared(2_000));
        let walks = whole_walks();
        for k in 0..50 {
            write(&mut s, (k * 37) % 2_000, "bbbb").unwrap();
        }
        assert_eq!(whole_walks(), walks);
    }

    // ----------------------------------------------------------------------------------------------------------- the guard of a drawing that saves as `.diacraft`

    /// The least room of an open's pool that the save's check of `doc` passes in: what the check charges at its most.
    fn least_pool(doc: &Document) -> u64 {
        let (mut low, mut high) = (0u64, 256 << 20);
        while low < high {
            let mid = (low + high) / 2;
            if save_check(doc, OPEN_POOL_BYTES - mid).is_ok() { high = mid } else { low = mid + 1 }
        }
        low
    }

    /// The edit that puts one more shape, equal to none, on the page.
    fn add_shape(s: &mut Session, id: u32) -> Result<()> {
        s.edit("add", |doc| {
            Arc::make_mut(doc.pages.get_mut(0).expect("the page")).shapes.push(Arc::new(shape(id)));
            Ok(())
        })
    }

    /// The figures of the guard made small: judged from the first edit, and an open's pool of `pool` bytes that a check may spend.
    fn small(step: u64, pool: u64) -> Room {
        Room { threshold: 1, step, margin: OPEN_POOL_BYTES - pool, ..Room::default() }
    }

    #[test]
    fn a_drawing_the_edits_allow_is_one_the_save_writes_and_the_edit_past_it_is_refused_in_words_with_nothing_changed() {
        // The figures of the edit's count allow far more than this: only the save's own check, made small, ends the adding.
        let mut s = opened(unshared(20));
        let pool = least_pool(&unshared(60));
        s.save_room = small(1, pool);
        let mut refused = None;
        for id in 21..200 {
            let before = s.document().expect("a document").clone();
            let undo = s.history().expect("a history").undo_len();
            match add_shape(&mut s, id) {
                Ok(()) => assert!(save_check(s.document().expect("a document"), s.save_room.margin).is_ok(), "admitted, so saved: shape {id}"),
                Err(why) => {
                    assert_eq!(s.document(), Some(&before), "a refusal changes nothing");
                    assert_eq!(s.history().expect("a history").undo_len(), undo, "and records no step");
                    refused = Some((id, why.to_string()));
                    break;
                }
            }
        }
        let (id, words) = refused.expect("the adding is ended by the check");
        assert!((40..=62).contains(&id), "near the room of the sixty shapes: {id}");
        assert!(
            words.contains("too large to save as a DiaCraft file") && words.contains(".vsdx") && words.contains("Nothing was changed"),
            "{words}"
        );
    }

    #[test]
    fn at_the_end_of_the_room_an_edit_that_makes_the_drawing_no_larger_is_made() {
        let mut s = opened(unshared(20));
        s.save_room = small(1, least_pool(&unshared(40)));
        let mut id = 21;
        while add_shape(&mut s, id).is_ok() {
            id += 1;
            assert!(id < 200, "the room ends");
        }
        write(&mut s, 0, "b").expect("an edit of a value");
        remove_a_shape(&mut s, 3).expect("a shape taken away");
        assert!(add_shape(&mut s, id).is_ok(), "and what it made room for is added again");
        assert!(save_check(s.document().expect("a document"), 0).is_ok());
    }

    #[test]
    fn the_saves_check_is_made_once_past_the_figure_and_again_only_when_the_edits_have_added_a_step() {
        let mut s = opened(unshared(200));
        s.save_room = small(256 << 10, 64 << 20);
        assert_eq!(s.save_checks, 0, "an open makes none");
        write(&mut s, 0, "b").unwrap();
        assert_eq!(s.save_checks, 1, "the first edit past the figure");
        for i in 1..4 {
            write(&mut s, i, "c").unwrap();
        }
        assert_eq!(s.save_checks, 1, "edits of one shape each, within the step");
        let mut edits = 0;
        while s.save_checks == 1 {
            add_shape(&mut s, 1_000 + edits).unwrap();
            edits += 1;
            assert!(edits < 500, "a step is passed");
        }
        assert!(edits > 3, "a step is many edits: {edits}");
        assert_eq!(s.save_checks, 2);
        write(&mut s, 5, "d").unwrap();
        assert_eq!(s.save_checks, 2, "and the step after it begins again");
    }

    #[test]
    fn an_edit_after_an_undo_is_judged_again_and_one_after_a_setting_is_not() {
        let mut s = opened(unshared(100));
        s.save_room = small(1 << 20, 64 << 20);
        write(&mut s, 0, "b").unwrap();
        write(&mut s, 1, "c").unwrap();
        assert_eq!(s.save_checks, 1);
        s.execute("edit.undo", &json!({})).unwrap();
        write(&mut s, 2, "d").unwrap();
        assert_eq!(s.save_checks, 2, "the drawing is another than the one judged");
        s.execute("window.settings.set", &json!({"grid": false})).unwrap();
        write(&mut s, 3, "e").unwrap();
        assert_eq!(s.save_checks, 2, "a view setting adds nothing to what was judged");
    }

    #[test]
    fn a_history_past_the_figure_with_a_drawing_below_it_costs_no_check() {
        let mut s = opened(unshared(100));
        let held = held_bytes_of([s.document().expect("a document")], u64::MAX);
        s.save_room = Room { threshold: held * 2, step: 1 << 20, margin: 0, ..Room::default() };
        for i in 0..100 {
            unshare(&mut s, i).unwrap();
        }
        assert!(s.model_held().expect("held") > s.save_room.threshold, "the history is past the figure");
        assert_eq!(s.save_checks, 0, "the drawing alone is not");
    }

    #[test]
    fn below_the_figure_no_check_is_made_and_nothing_is_refused() {
        let mut s = opened(unshared(50));
        for id in 51..80 {
            add_shape(&mut s, id).unwrap();
        }
        assert_eq!(s.save_checks, 0);
        assert_eq!(s.save_room, Room::default(), "the session has the figures of the guard");
    }

    #[test]
    fn a_drawing_saved_as_vsdx_is_not_judged_by_the_diacraft_save_and_one_saved_as_diacraft_is() {
        crate::memfs::use_on_this_thread(true);
        let mut s = Session::new();
        s.execute("file.new", &json!({})).unwrap();
        s.execute("file.save_as", &json!({"path": "/web/judged.vsdx"})).unwrap();
        s.save_room = small(1, 1);
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}))
            .expect("a pool of nothing does not judge a VSDX drawing");
        assert_eq!(s.save_checks, 0);
        s.save_room = Room::default();
        s.execute("file.save_as", &json!({"path": "/web/judged.diacraft"})).unwrap();
        s.save_room = small(1, 64 << 20);
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 2.0})).unwrap();
        assert_eq!(s.save_checks, 1, "a `.diacraft` drawing is judged");
        s.save_room = small(1, 1);
        let refused = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 2.0})).unwrap_err().to_string();
        assert!(refused.contains("too large to save as a DiaCraft file"), "{refused}");
        crate::memfs::use_on_this_thread(false);
    }

    #[test]
    fn a_new_drawing_is_judged_as_it_saves_as_diacraft() {
        let mut s = new_drawing();
        s.save_room = small(1, 64 << 20);
        drop_rectangle(&mut s).unwrap();
        assert_eq!(s.save_checks, 1);
    }

    /// A new drawing, made at a pinned time, so that two of them hold the same one.
    fn new_drawing() -> Session {
        let mut s = Session::new();
        s.pin_clock(Some(1_720_000_000));
        s.execute("file.new", &json!({})).unwrap();
        s
    }

    fn drop_rectangle(s: &mut Session) -> Result<serde_json::Value> {
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}))
    }

    #[test]
    fn a_preview_makes_no_check_and_the_commit_does() {
        let mut s = new_drawing();
        s.save_room = small(1, 64 << 20);
        // What the window draws while the words of a new box are typed, or a shape is dragged, is made on a copy by the engine's reads: no edit, whatever the keys and the pointer.
        for text in ["h", "he", "hello"] {
            assert!(s.preview_text_box(1, (2.0, 2.0), (None, None), text, false).is_some());
        }
        assert_eq!(s.save_checks, 0);
        s.execute("text.box", &json!({"page": 1, "x": 2.0, "y": 2.0, "text": "hello"})).unwrap();
        assert_eq!(s.save_checks, 1, "the commit");
    }

    #[test]
    fn a_commit_the_check_lets_by_answers_as_one_that_makes_no_check() {
        let (mut judged, mut plain) = (new_drawing(), new_drawing());
        judged.save_room = small(1, 64 << 20);
        assert_eq!(drop_rectangle(&mut judged).unwrap(), drop_rectangle(&mut plain).unwrap(), "nothing extra is said");
        assert_eq!((judged.save_checks, plain.save_checks), (1, 0));
        assert_eq!(judged.document(), plain.document(), "and the drawing is the same");
    }

    #[test]
    fn a_working_copy_of_a_drawing_which_nobody_saves_is_not_judged() {
        let mut s = Session::working_copy();
        s.execute("file.new", &json!({})).unwrap();
        s.save_room = small(1, 1);
        drop_rectangle(&mut s).expect("a pool of nothing does not judge a copy");
        assert_eq!(s.save_checks, 0);
    }

    // ----------------------------------------------------------------------------------------------- the other limits of the save, far below the guard's figure

    /// The edit `f` is refused, nothing changes, **and the drawing it would have made is one the save refuses**. Gives the words.
    fn refused_edit(s: &mut Session, f: impl Fn(&mut Document)) -> String {
        let before = s.document().expect("a document").clone();
        let undo = s.history().expect("a history").undo_len();
        let mut made = before.clone();
        f(&mut made);
        assert!(save_check_within(&made, &s.save_room.caps).is_err(), "the save refuses the drawing this edit makes");
        let words = s
            .edit("grow", |doc| {
                f(doc);
                Ok(())
            })
            .expect_err("the edit is refused")
            .to_string();
        assert_eq!(s.document(), Some(&before), "a refusal changes nothing");
        assert_eq!(s.history().expect("a history").undo_len(), undo, "and records no step");
        words
    }

    /// Writes into the sheet of shape `i` of the page.
    fn on_sheet(doc: &mut Document, i: usize, f: impl FnOnce(&mut Sheet)) {
        let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
        let shape = Arc::make_mut(page.shapes.get_mut(i).expect("the shape"));
        f(Arc::make_mut(&mut shape.sheet));
    }

    fn put_shape(doc: &mut Document, shape: Shape) {
        Arc::make_mut(doc.pages.get_mut(0).expect("the page")).shapes.push(Arc::new(shape));
    }

    fn many_cells(sheet: &mut Sheet, n: usize) {
        for k in 0..n {
            sheet.cells.insert(CellName::new(&format!("c{k}")), Cell::constant(Value::from_text("1")));
        }
    }

    #[test]
    fn an_edit_past_a_cap_of_a_sheet_is_refused_in_words_and_not_at_the_save() {
        let mut s = opened(unshared(3));
        assert!(s.model_held().expect("held") < s.save_room.threshold, "far below the figure the check of the pool is made at");
        let words = refused_edit(&mut s, |doc| on_sheet(doc, 1, |sheet| many_cells(sheet, MAX_CELLS_PER_CONTAINER + 1)));
        assert!(
            words.contains("cells in one place") && words.contains(&MAX_CELLS_PER_CONTAINER.to_string()) && words.contains("Nothing was changed"),
            "{words}"
        );
        let words = refused_edit(&mut s, |doc| {
            on_sheet(doc, 1, |sheet| {
                for k in 0..=MAX_SECTIONS_PER_SHEET {
                    sheet.sections.push(Arc::new(Section::new(&format!("x{k}"), None)));
                }
            });
        });
        assert!(words.contains("sections in a sheet"), "{words}");
        let words = refused_edit(&mut s, |doc| {
            on_sheet(doc, 1, |sheet| {
                let mut section = Section::new("Many", None);
                let row = Arc::new(Row::default());
                section.rows = vec![row; MAX_ROWS_PER_SECTION + 1].into();
                sheet.sections.push(Arc::new(section));
            });
        });
        assert!(words.contains("rows in a section") && words.contains(&MAX_ROWS_PER_SECTION.to_string()), "{words}");
        let words = refused_edit(&mut s, |doc| {
            on_sheet(doc, 1, |sheet| {
                let mut section = Section::new("User", None);
                section.rows.push(Arc::new(Row { name: Some(Arc::from("n".repeat(MAX_NAME_BYTES + 1))), ..Row::default() }));
                sheet.sections.push(Arc::new(section));
            });
        });
        assert!(words.contains("name"), "{words}");
        // The cells of a row as well, and a cell name.
        let words = refused_edit(&mut s, |doc| {
            on_sheet(doc, 1, |sheet| {
                let mut section = Section::new("User", None);
                let mut row = Row::default();
                for k in 0..=MAX_CELLS_PER_CONTAINER {
                    row.cells.insert(CellName::new(&format!("c{k}")), Cell::new());
                }
                section.rows.push(Arc::new(row));
                sheet.sections.push(Arc::new(section));
            });
        });
        assert!(words.contains("cells in one place"), "{words}");
        assert_eq!(s.save_checks, 0, "no check of the pool was made: the caps are read off what the edit made");
    }

    #[test]
    fn an_edit_past_a_cap_of_the_drawing_is_refused_too() {
        let mut s = opened(unshared(3));
        let words = refused_edit(&mut s, |doc| {
            for id in 2..=1_001 {
                doc.pages.push(Arc::new(Page::new(id, &format!("P{id}"))));
            }
        });
        assert!(words.contains("pages") && words.contains("1000"), "{words}");
        let style = Arc::new(Style::default());
        let words = refused_edit(&mut s, |doc| {
            for _ in 0..=MAX_STYLES {
                doc.styles.push(Arc::clone(&style));
            }
        });
        assert!(words.contains("styles"), "{words}");
    }

    #[test]
    fn an_edit_of_a_drawing_that_is_past_a_cap_already_is_made_so_that_it_can_be_put_right() {
        let mut doc = unshared(3);
        on_sheet(&mut doc, 1, |sheet| many_cells(sheet, MAX_CELLS_PER_CONTAINER + 1));
        let mut s = opened(doc);
        write(&mut s, 0, "b").expect("an edit of another shape");
        s.edit("remove", |doc| {
            Arc::make_mut(doc.pages.get_mut(0).expect("the page")).shapes.remove(1);
            Ok(())
        })
        .expect("and the one that is past it is taken out");
        assert!(save_check(s.document().expect("a document"), 0).is_ok());
    }

    /// A shape that shows the picture `media`.
    fn picture_shape(id: u32, media: &Arc<Media>) -> Shape {
        let mut shape = Shape::new(id);
        shape.kind = ShapeType::Foreign;
        shape.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::clone(media)), ..ForeignData::default() }));
        shape
    }

    fn media(n: u8, len: usize) -> Arc<Media> {
        Arc::new(Media { part: Arc::from("/pictures/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(vec![n; len]) })
    }

    /// The caps of a save with the blobs made small.
    fn blob_room(bytes: u64) -> Room {
        Room { caps: SaveCaps { blob_bytes: bytes, ..SaveCaps::open() }, ..Room::default() }
    }

    #[test]
    fn pictures_past_what_a_save_takes_are_refused_by_the_edit_that_adds_them_and_one_picture_counts_once() {
        let mut s = opened(unshared(3));
        s.save_room = blob_room(4_096);
        let one = media(1, 3_000);
        s.edit("insert", |doc| {
            put_shape(doc, picture_shape(100, &one));
            Ok(())
        })
        .expect("within the pictures a save takes");
        s.edit("copy", |doc| {
            put_shape(doc, picture_shape(101, &one));
            Ok(())
        })
        .expect("a copy shows the same picture");
        assert_eq!(s.save_checks, 0, "far below the cap nothing is checked");
        let two = media(2, 3_000);
        let words = refused_edit(&mut s, |doc| put_shape(doc, picture_shape(102, &two)));
        assert!(
            words.contains("too large to save as a DiaCraft file") && words.contains("pictures") && words.contains("Nothing was changed"),
            "{words}"
        );
        // The same bytes in an allocation of their own are one picture in the file: the save's check says so, and the edit is made.
        let again = media(1, 3_000);
        s.edit("again", |doc| {
            put_shape(doc, picture_shape(103, &again));
            Ok(())
        })
        .expect("equal bytes are one blob");
        // A picture taken away makes room.
        s.edit("remove", |doc| {
            let shapes = &mut Arc::make_mut(doc.pages.get_mut(0).expect("the page")).shapes;
            while shapes.len() > 3 {
                shapes.remove(shapes.len() - 1);
            }
            Ok(())
        })
        .expect("an edit that takes pictures away");
        s.edit("insert", |doc| {
            put_shape(doc, picture_shape(104, &two));
            Ok(())
        })
        .expect("and what it made room for is added");
    }

    #[test]
    fn the_parts_a_drawing_keeps_are_counted_with_its_pictures() {
        let mut s = opened(unshared(3));
        s.save_room = blob_room(4_096);
        let words = refused_edit(&mut s, |doc| {
            doc.parts.push(Arc::new(Part {
                format: Format::Vsdx,
                name: Arc::from("/pictures/big.bin"),
                media_type: Arc::from("application/octet-stream"),
                role: PartRole::Other,
                manifest: RawAttrs::default(),
                rels: Arc::new(Vec::new()),
                bytes: Arc::from(vec![3u8; 5_000]),
            }));
        });
        assert!(words.contains("pictures"), "{words}");
    }

    /// The caps of a save with the bytes of one part made small.
    fn part_room(bytes: u64) -> Room {
        Room { caps: SaveCaps { part_bytes: bytes, ..SaveCaps::open() }, ..Room::default() }
    }

    fn worded_shape(id: u32, words: &Arc<str>) -> Shape {
        let mut shape = shape(id);
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::clone(words))], ..Text::default() }));
        shape
    }

    #[test]
    fn a_page_whose_part_would_pass_what_a_save_writes_is_refused_by_the_edit_that_makes_it_so() {
        let mut s = opened(unshared(3));
        s.save_room = part_room(128 << 10);
        let mut refused = None;
        for id in 10..60 {
            let words: Arc<str> = Arc::from("w".repeat(10_000));
            let before = s.document().expect("a document").clone();
            let result = s.edit("add", |doc| {
                put_shape(doc, worded_shape(id, &words));
                Ok(())
            });
            match result {
                Ok(()) => assert!(save_check_within(s.document().expect("a document"), &s.save_room.caps).is_ok(), "admitted, so saved: shape {id}"),
                Err(why) => {
                    assert_eq!(s.document(), Some(&before));
                    refused = Some((id, why.to_string()));
                    break;
                }
            }
        }
        let (id, words) = refused.expect("the part is ended by its cap");
        assert!((17..=23).contains(&id), "near the part of about a dozen shapes of ten thousand characters: {id}");
        assert!(words.contains("too large to save as a DiaCraft file") && words.contains("part"), "{words}");
    }

    #[test]
    fn copies_that_share_their_words_are_counted_by_every_place_the_file_says_them() {
        // One paste of many copies shares the words' allocation, which the count of memory holds once and the part says in full for each shape.
        let mut s = opened(unshared(3));
        s.save_room = part_room(128 << 10);
        let words: Arc<str> = Arc::from("w".repeat(20_000));
        s.edit("add", |doc| {
            put_shape(doc, worded_shape(10, &words));
            Ok(())
        })
        .expect("one is well within");
        let said = refused_edit(&mut s, |doc| {
            for id in 11..20 {
                put_shape(doc, worded_shape(id, &words));
            }
        });
        assert!(said.contains("part"), "{said}");
    }

    #[test]
    fn a_page_duplicated_is_charged_for_each_copy_of_its_shapes() {
        // The copy holds the very shapes of the page it was made from: the count of memory holds them once, and an open of the file charges each page its own.
        let mut s = opened(unshared(100));
        let base = held_bytes_of([s.document().expect("a document")], u64::MAX);
        s.save_room = Room { threshold: 3 * base, step: 1 << 20, margin: 0, ..Room::default() };
        for _ in 0..6 {
            s.execute("page.duplicate", &json!({"id": 1})).expect("a copy of the page");
        }
        let held = held_bytes_of([s.document().expect("a document")], u64::MAX);
        assert!(held < s.save_room.threshold, "the count of memory is far below the figure: {held} of {}", s.save_room.threshold);
        assert!(s.save_checks > 0, "the drawing is past the figure by what the file says of it");
    }

    #[test]
    fn formulas_are_counted_by_the_nodes_an_open_parses() {
        let mut s = opened(unshared(1));
        let source = format!("SUM({})", vec!["1"; 400].join(","));
        assert!(diacraft_formula::parse(&source).node_count() > 400, "a formula that parses");
        let edit = |doc: &mut Document| {
            on_sheet(doc, 0, |sheet| {
                for k in 0..40 {
                    sheet.cells.insert(CellName::new(&format!("f{k}")), Cell::with_formula(&format!("{source}+{k}"), None));
                }
            });
        };
        let mut made = s.document().expect("a document").clone();
        edit(&mut made);
        // The figure counts the nodes of each tree (the count of memory does and says as much): half of it is a threshold the check is made at.
        let figure = save_figures(&made).charge;
        assert!(figure >= 40 * 400 * diacraft_sheetxml::model::FORMULA_NODE_BYTES, "a formula is charged its parsed tree: {figure}");
        s.save_room = Room { threshold: figure / 2, step: 1 << 20, margin: 0, ..Room::default() };
        s.edit("formulas", |doc| {
            edit(doc);
            Ok(())
        })
        .expect("within what a save takes");
        assert_eq!(s.save_checks, 1, "the figure is past the threshold, and the save's own check is made once");
    }

    #[test]
    fn two_pages_that_one_edit_copies_are_charged_for_each() {
        // The copies hold the very shapes of the page they were made from, and the file says them in each part. A threshold that the page and one copy of it do not
        // pass and the page and two copies do: the edit that makes the two copies is one the save's own check is made for.
        let mut s = opened(unshared(100));
        let base = save_figures(s.document().expect("a document")).charge;
        s.save_room = Room { threshold: base * 5 / 2, step: 1 << 20, margin: 0, ..Room::default() };
        // The first edit after an open measures the drawing whole, and the edit after it is judged by what it copied: the edit of two copies is the second.
        write(&mut s, 0, "measured").expect("an edit within the figure");
        assert_eq!(s.save_checks, 0, "the drawing is far from what a save holds");
        s.edit("two copies", |doc| {
            for id in [2, 3] {
                let mut copy = Page::clone(doc.pages.get(0).expect("the page"));
                copy.id = id;
                copy.name = Arc::from(format!("P{id}"));
                doc.pages.push(Arc::new(copy));
            }
            Ok(())
        })
        .expect("within what a save takes");
        assert!(s.save_checks > 0, "the figure counts a page in each copy of it, and is past the threshold");
    }

    #[test]
    fn a_drawing_of_formulas_is_held_to_the_figure_by_the_nodes_of_their_trees() {
        // Forty formulas of 400 terms are some 35,000 characters and two megabytes of tree, which the model holds and the open of a file is charged for.
        let mut s = opened(unshared(3));
        let held = s.model_held().expect("a count");
        s.model_most = held + (1 << 20);
        let source = format!("SUM({})", vec!["1"; 400].join(","));
        let formulas = |doc: &mut Document, n: usize| {
            on_sheet(doc, 0, |sheet| {
                for k in 0..n {
                    sheet.cells.insert(CellName::new(&format!("f{k}")), Cell::with_formula(&format!("{source}+{k}"), None));
                }
            });
        };
        let before = s.document().expect("a document").clone();
        let words = s
            .edit("formulas", |doc| {
                formulas(doc, 40);
                Ok(())
            })
            .expect_err("the trees pass the figure, which their characters do not")
            .to_string();
        assert!(words.contains("hold more than"), "{words}");
        assert_eq!(s.document(), Some(&before), "a refusal changes nothing");
        // A few fit, and the count the session keeps is the count of the drawing whole.
        s.edit("a few formulas", |doc| {
            formulas(doc, 4);
            Ok(())
        })
        .expect("four trees fit");
        held_as_whole(&s, "after four formulas");
    }

    #[test]
    fn an_edit_that_takes_the_room_of_a_save_beside_what_the_process_holds_is_refused_and_a_drawing_with_none_is_let_be() {
        // A save asks `Limits::for_save` for the room it has beside everything the process holds (another drawing, a stencil, the file this drawing was read from). The edit
        // knows that figure without a walk of the others (`crate::memory::held`), and is refused when it is the edit that takes the room away. The figure of the count is raised here so
        // that what refuses is the room of the save and not the count.
        let mut s = opened(unshared(20));
        s.model_most = 3 << 30;
        // The most a process may hold for a save to have room.
        let (mut ok, mut no) = (0u64, 1u64 << 40);
        while no - ok > 1 {
            let mid = ok + (no - ok) / 2;
            if diacraft_native::Limits::for_save(mid).is_ok() { ok = mid } else { no = mid }
        }
        let others = crate::memory::Hold::new(ok - s.held_memory().total() - 1_000);
        assert!(diacraft_native::Limits::for_save(s.held_memory().total()).is_ok(), "a save has the room, to the last thousand bytes");
        let before = s.document().expect("a document").clone();
        let words = s
            .edit("grow", |doc| {
                put_shape(doc, shape(900));
                Ok(())
            })
            .expect_err("the edit takes the room of the save")
            .to_string();
        assert!(words.contains("too large to save as a DiaCraft file") && words.contains("leave no room"), "{words}");
        assert_eq!(s.document(), Some(&before), "a refusal changes nothing");
        // With a little less held beside it, the same edit is made.
        drop(others);
        s.edit("grow", |doc| {
            put_shape(doc, shape(901));
            Ok(())
        })
        .expect("room again when what was held is let go");
        // A drawing that has no room already is let be edited, as the figure of the count holds it: the save says what it needs.
        let _beyond = crate::memory::Hold::new(no + (1 << 20));
        s.edit("grow", |doc| {
            put_shape(doc, shape(902));
            Ok(())
        })
        .expect("a drawing with no room for a save is edited");
    }

    #[test]
    fn a_group_of_more_items_than_one_child_of_a_part_may_have_is_refused() {
        let mut s = opened(unshared(3));
        s.save_room = Room { caps: SaveCaps { child_items: 2_000, ..SaveCaps::open() }, ..Room::default() };
        let words = refused_edit(&mut s, |doc| {
            let mut group = Shape::new(500);
            group.kind = ShapeType::Group;
            group.children = ShapeList::from_vec((1_000..1_080).map(|id| Arc::new(shape(id))).collect());
            put_shape(doc, group);
        });
        assert!(words.contains("element"), "{words}");
    }

    #[test]
    fn edits_below_every_figure_measure_the_drawing_once() {
        let mut s = opened(unshared(200));
        write(&mut s, 0, "b").expect("the first edit measures");
        let walked = s.save_walks;
        assert!(walked >= 1);
        for k in 1..100 {
            write(&mut s, k % 200, "c").expect("an edit");
        }
        s.execute("edit.undo", &json!({})).expect("an undo");
        write(&mut s, 7, "d").expect("an edit after an undo");
        assert_eq!(s.save_walks, walked, "the figures are kept from edit to edit, through an undo");
        assert_eq!(s.save_checks, 0);
    }

    // --------------------------------------------------------------------------------------------- the figures of the guard against what the save makes

    /// The save of `doc` is within its figures, and what an open of its file is charged within the guard's factor of the figure's charge.
    fn within_its_figures(doc: &Document, what: &str) {
        let f = save_figures(doc);
        let charge = CHARGE_PER_HELD * f.charge;
        let pool = SaveCaps { held_back: OPEN_POOL_BYTES.saturating_sub(charge), ..SaveCaps::open() };
        assert!(
            save_check_within(doc, &pool).is_ok(),
            "{what}: the open is charged more than {CHARGE_PER_HELD} times the figure's charge of {}",
            f.charge
        );
        let caps = SaveCaps {
            part_bytes: f.part_bytes,
            package_bytes: f.package_bytes + f.blob_bytes,
            blob_bytes: f.blob_bytes,
            items: f.items,
            part_items: f.part_items,
            child_items: f.child_items,
            document_items: f.document_items,
            parts: f.parts + f.blobs,
            ..SaveCaps::open()
        };
        assert_eq!(save_check_within(doc, &caps), Ok(()), "{what}: {f:?}");
    }

    #[test]
    fn every_built_in_master_dropped_is_saved_within_its_figures() {
        let mut dropped = 0;
        for master in crate::stencil::all_masters() {
            let mut s = new_drawing();
            let drop = |s: &mut Session, x: f64| s.execute("shape.drop", &json!({"master": master.id, "page": 1, "x": x, "y": 3.0}));
            if drop(&mut s, 3.0).is_err() {
                continue;
            }
            dropped += 1;
            within_its_figures(s.document().expect("a document"), master.id);
            for k in 0..3 {
                // A master whose drop is refused over another shape is dropped once.
                let _ = drop(&mut s, 5.0 + f64::from(k));
            }
            within_its_figures(s.document().expect("a document"), master.id);
        }
        assert!(dropped > 400, "the masters were dropped: {dropped}");
    }

    /// The figures the guard kept of the session's drawing are never under those of a walk of it.
    fn kept_covers_whole(s: &Session, after: &str) {
        let doc = &s.state.as_ref().expect("a document").doc;
        let (kept, whole) = (s.judged.figures(doc).unwrap_or_else(|| panic!("{after}: the guard keeps the figures")), save_figures(doc));
        for (name, kept, whole) in [
            ("charge", kept.charge, whole.charge),
            ("part bytes", kept.part_bytes, whole.part_bytes),
            ("package bytes", kept.package_bytes, whole.package_bytes),
            ("items", kept.items, whole.items),
            ("part items", kept.part_items, whole.part_items),
            ("child items", kept.child_items, whole.child_items),
            ("document items", kept.document_items, whole.document_items),
            ("blob bytes", kept.blob_bytes, whole.blob_bytes),
            ("blobs", kept.blobs, whole.blobs),
        ] {
            assert!(kept >= whole, "{after}: {name} {kept} under {whole}");
        }
        assert_eq!(kept.parts, whole.parts, "{after}");
        within_its_figures(doc, after);
    }

    #[test]
    fn the_figures_kept_through_the_commands_of_a_person_cover_the_drawing_they_made() {
        let mut s = new_drawing();
        let run = |s: &mut Session, id: &str, params: serde_json::Value| s.execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"));
        let mut ids = Vec::new();
        for (i, master) in ["rectangle", "ellipse", "network.ring-network", "rectangle"].iter().enumerate() {
            let made = run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 1.0 + i as f64, "y": 2.0}));
            ids.push(made["id"].as_u64().expect("an id"));
            kept_covers_whole(&s, master);
        }
        run(&mut s, "shape.set_text", json!({"page": 1, "id": ids[0], "text": "words \"quoted\" & more\n".repeat(200)}));
        kept_covers_whole(&s, "text");
        run(&mut s, "shape.duplicate", json!({"page": 1, "ids": [ids[0], ids[1]]}));
        kept_covers_whole(&s, "duplicate");
        run(&mut s, "shape.group", json!({"page": 1, "ids": [ids[1], ids[3]]}));
        kept_covers_whole(&s, "group");
        run(&mut s, "page.duplicate", json!({"id": 1}));
        kept_covers_whole(&s, "page duplicated");
        run(&mut s, "page.duplicate", json!({"id": 1}));
        kept_covers_whole(&s, "page duplicated again");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 6.0}));
        kept_covers_whole(&s, "a drop after an undo");
        run(&mut s, "window.settings.set", json!({"grid": false}));
        kept_covers_whole(&s, "a setting");
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [ids[0]]}));
        kept_covers_whole(&s, "a delete");
    }
}

/// (b), as the blocker of the re-review changed it: **a save does not make the stamp, and the stamp does not depend on the baseline the save replaces**. The stamp pending
/// keeps the document the drawing was read as; the baseline is replaced by the model the save read its file back as, and the stamp made after that is still the stamp of the content as it
/// was read, and a drawing that was edited reads as edited. This calls `mark_saved` itself, as the save of a VSDX file does after it has written.
#[test]
fn mark_saved_makes_no_pass_and_the_pending_stamp_is_still_that_of_the_document_it_was_read_as() {
    let dir = std::env::temp_dir().join(format!("diacraft-session-stamp-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.vsdx");
    let mut first = session();
    first.execute("file.save_as", &json!({ "path": path.to_str().unwrap() })).unwrap();
    let mut s = Session::new();
    s.execute("file.open", &json!({ "path": path.to_str().unwrap() })).unwrap();
    assert!(s.content_stamp_pending(), "a named VSDX file arms the stamp");
    let original = s.state.as_ref().and_then(|state| state.baseline.clone()).unwrap();
    s.execute("page.add", &json!({"name": "Edited"})).unwrap();
    let edited = s.save_inputs().unwrap().doc;
    assert!(!Arc::ptr_eq(&original, &edited));
    // What the save does after it has written: the saved file, and the model it reads as, in the baseline's place.
    s.mark_saved(&edited, crate::file::OpenFile::new(&path, Vec::new()), Document::clone(&edited));
    assert!(s.content_stamp_pending(), "mark_saved does not make the stamp");
    assert_eq!(s.stamp_work().passes, 0, "and costs no pass");
    assert!(
        !Arc::ptr_eq(s.state.as_ref().and_then(|state| state.baseline.as_ref()).unwrap(), &original),
        "the baseline is the model the save read back"
    );
    let stamp_of = |doc: &Document| crate::nativefile::stamp_of(doc, 0).map(|made| made.0);
    let (before, after) = (stamp_of(&original), stamp_of(&edited));
    assert_ne!(before, after, "the two contents have two stamps");
    assert_eq!(s.content_stamp(), before, "the stamp is that of the content as it was read, and not of the content as it was saved");
    assert_eq!(s.stamp_work().passes, 1);
    assert_eq!(s.content_unchanged(), Some(false));
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- a window setting turned is a change of the drawing and no undo step ----------

/// A new drawing: nothing is edited, so it is clean.
fn fresh() -> Session {
    Session::with_test_document(crate::snap::blank_drawing()).unwrap()
}

/// Turns the grid off in `doc`, as `window.settings.set` does.
fn grid_off(doc: &mut Document) -> Result<((), bool)> {
    let changed =
        crate::view::set(doc, &diacraft_doc::WindowFlags { grid: Some(false), ..Default::default() }).map_err(|words| failed("test", words))?;
    Ok(((), changed))
}

#[test]
fn a_view_edit_marks_the_drawing_unsaved_and_makes_no_step_and_moves_no_revision() {
    let mut s = fresh();
    assert!(!s.is_dirty());
    let (revision, steps) = (s.revision(), s.history().unwrap().undo_len());
    let before = s.document().cloned().unwrap();
    let clean = s.save_inputs().unwrap().doc;
    s.edit_view("test", grid_off).unwrap();
    assert!(s.is_dirty(), "the drawing is changed");
    assert_eq!(s.history().unwrap().undo_len(), steps, "no undo step");
    assert_eq!(s.history().unwrap().redo_len(), 0);
    assert_eq!(s.revision(), revision, "no revision moves");
    assert!(!Arc::ptr_eq(&clean, &s.save_inputs().unwrap().doc));
    // Nothing of the drawing was copied: every page is the very page the drawing held, so nothing is calculated or drawn again for it.
    let after = s.document().unwrap();
    for (was, now) in before.pages.iter().zip(after.pages.iter()) {
        assert!(Arc::ptr_eq(was, now), "page {} is shared", was.id);
    }
    assert!(!crate::view::view_settings(after).grid);
    // A value the drawing shows already changes nothing: the document is the very one.
    let held = s.save_inputs().unwrap().doc;
    s.edit_view("test", grid_off).unwrap();
    assert!(Arc::ptr_eq(&held, &s.save_inputs().unwrap().doc), "a setting turned to what it is is no change");
}

#[test]
fn a_view_edit_that_fails_leaves_the_session_as_it_was() {
    let mut s = fresh();
    let before = snap(&s);
    let failure = s.edit_view("test", |doc| {
        grid_off(doc)?;
        Err::<((), bool), _>(failed("test", "refused after the copy was changed"))
    });
    assert!(failure.is_err());
    assert_eq!(snap(&s), before, "the change was made on a copy");
    assert!(!s.is_dirty());
    assert!(Session::new().edit_view("test", grid_off).unwrap_err().to_string().contains("no document open"));
}

/// A Snap & Glue option is no undo step either, but it decides which targets the snap reads, so **the revision moves** and a read kept for the old option is not found.
#[test]
fn a_snap_setting_edit_is_no_step_marks_the_drawing_unsaved_and_moves_the_revision_once() {
    let mut s = fresh();
    let (revision, steps) = (s.revision(), s.history().unwrap().undo_len());
    let kept = s.snap_page(1).unwrap();
    assert!(Arc::ptr_eq(&s.kept_snap_page(1).unwrap(), &kept));
    let dynamic_off = |doc: &mut Document| -> Result<((), bool)> {
        let mut now = crate::snap::SnapSettings::of(doc);
        let changed = now.dynamic_grid;
        now.dynamic_grid = false;
        now.apply(doc);
        Ok(((), changed))
    };
    s.edit_snap_setting("test", dynamic_off).unwrap();
    assert!(s.is_dirty(), "the drawing is changed");
    assert_eq!(s.history().unwrap().undo_len(), steps, "no undo step");
    assert_eq!(s.revision(), revision + 1, "the revision moves, once");
    assert!(s.kept_snap_page(1).is_none(), "the read kept for the old options is not found");
    assert!(!crate::snap::SnapSettings::of(s.document().unwrap()).dynamic_grid);
    // What `f` says changed nothing leaves the document and the revision as they were.
    let held = s.save_inputs().unwrap().doc;
    s.edit_snap_setting("test", dynamic_off).unwrap();
    assert!(Arc::ptr_eq(&held, &s.save_inputs().unwrap().doc));
    assert_eq!(s.revision(), revision + 1, "no change, no revision");
    // A change that fails leaves the session as it was, the revision with it.
    let before = snap(&s);
    let failure = s.edit_snap_setting("test", |doc| {
        let mut now = crate::snap::SnapSettings::of(doc);
        now.snap = false;
        now.apply(doc);
        Err::<((), bool), _>(failed("test", "refused after the copy was changed"))
    });
    assert!(failure.is_err());
    assert_eq!(snap(&s), before, "the change was made on a copy");
    assert!(Session::new().edit_snap_setting("test", dynamic_off).unwrap_err().to_string().contains("no document open"));
}

fn view_then_edit_in_a_group(s: &mut Session, _: &Value) -> Result<Value> {
    s.grouped("Both", |s| {
        s.edit_view("test", grid_off)?;
        add_page(s, "Add", "Added")?;
        Ok(json!({}))
    })
}

fn view_alone_in_a_group(s: &mut Session, _: &Value) -> Result<Value> {
    s.grouped("View only", |s| {
        s.edit_view("test", grid_off)?;
        Ok(json!({}))
    })
}

fn view_then_fail_in_a_group(s: &mut Session, _: &Value) -> Result<Value> {
    s.grouped("Fails", |s| {
        s.edit_view("test", grid_off)?;
        Err(failed("test", "the group fails"))
    })
}

#[test]
fn a_view_edit_in_a_group_is_no_step_of_the_group_and_goes_with_a_group_that_fails() {
    // A group of a setting alone records no step, and the drawing is changed.
    let mut s = fresh();
    assert!(!s.is_dirty());
    let steps = s.history().unwrap().undo_len();
    s.run_spec(&spec("test.view_alone", view_alone_in_a_group), &json!({})).unwrap();
    assert_eq!(s.history().unwrap().undo_len(), steps);
    assert!(s.is_dirty());
    assert!(!crate::view::view_settings(s.document().unwrap()).grid);
    // A group of a setting and an edit records the one step, and its undo takes the edit back and leaves the setting.
    let mut s = session();
    let steps = s.history().unwrap().undo_len();
    s.run_spec(&spec("test.view_and_edit", view_then_edit_in_a_group), &json!({})).unwrap();
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(s.document().unwrap().pages.len(), 2, "the page the group added is taken back");
    assert!(!crate::view::view_settings(s.document().unwrap()).grid, "the setting stays");
    // A group that fails takes the setting back with the rest.
    let mut s = fresh();
    let before = snap(&s);
    assert!(s.run_spec(&spec("test.view_fails", view_then_fail_in_a_group), &json!({})).is_err());
    assert_eq!(snap(&s), before);
    assert!(!s.is_dirty());
}

// ---------- a rule that follows an edit and puts the drawing back ----------

/// A rule that puts the drawing back as it was and says so with no words (`Followed::put_back`) leaves no undo step. One that puts it back and says nothing of it keeps the step it
/// had, and a rule that says it put the drawing back while the edit changed it keeps the step too.
#[test]
fn a_follow_that_puts_the_drawing_back_with_no_words_makes_no_undo_step() {
    let mut s = session();
    let before = snap(&s);
    s.set_follow_double(Some(|after, before| {
        *after = before.clone();
        Ok(Vec::new())
    }));
    s.set_follow_put_back(true);
    add_page(&mut s, "Add a", "A").unwrap();
    assert_eq!(snap(&s), before, "no step, no revision, the drawing as it was");

    // Without the word, a put-back drawing is the step it always was.
    s.set_follow_put_back(false);
    add_page(&mut s, "Add b", "B").unwrap();
    let after = snap(&s);
    assert_eq!((after.document.as_ref(), after.undo_steps, after.revision), (before.document.as_ref(), before.undo_steps + 1, before.revision + 1));

    // A rule that says it put the drawing back while the edit still changes it keeps the step.
    let mut s = session();
    let before = snap(&s);
    s.set_follow_double(Some(|_after, _before| Ok(Vec::new())));
    s.set_follow_put_back(true);
    add_page(&mut s, "Add c", "C").unwrap();
    let after = snap(&s);
    assert_ne!(after.document, before.document);
    assert_eq!((after.undo_steps, after.revision), (before.undo_steps + 1, before.revision + 1));
}
