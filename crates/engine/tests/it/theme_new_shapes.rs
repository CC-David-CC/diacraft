//! Apply Theme to New Shapes: the person's setting `theme.apply_to_new_shapes`, which is not part of a drawing, and what every
//! command that makes a shape does while it is off. The drawings are made in code.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_calc::{Budget, EvalResult, Value as Calc};
use diacraft_doc::{CellAddr, Links, Owner, Resolver, Shape, SheetRef};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

// ---- helpers ----------------------------------------------------------------------------------------------------------------------------

/// A drawing whose page holds Tidepool, with no shape on it: the `Theme` style is in the drawing and no master is linked to it.
fn themed() -> Session {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    s
}

fn set(s: &mut Session, on: bool) {
    let r = run(s, "theme.apply_to_new_shapes", json!({"on": on}));
    assert_eq!(r, json!({"on": on}));
}

fn look(s: &mut Session, id: u32) -> Value {
    let mut look = run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone();
    look.as_object_mut().unwrap().remove("id");
    // How the effects take the theme is which cells call it and the scheme numbers, which a variant writes on a shape that began to follow it: the picture is what is compared.
    look.as_object_mut().unwrap().remove("shadow_theme");
    look.as_object_mut().unwrap().remove("effects_theme");
    look
}

/// What the same master looks like on a drawing that has no theme: its own look.
fn own_look(master: &str) -> Value {
    let mut s = blank_session();
    let id = drop_shape(&mut s, master, 3.0, 4.0);
    look(&mut s, id)
}

/// What the same master looks like on a themed drawing with the setting on.
fn themed_look(master: &str) -> Value {
    let mut s = themed();
    let id = drop_shape(&mut s, master, 3.0, 4.0);
    look(&mut s, id)
}

/// Whether the shape selects a theme: `ISTHEMED()`, the colour scheme of the shape is above 0.
fn selects_a_theme(s: &Session, id: u32) -> bool {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    match diacraft_calc::evaluate_text(d, &SheetRef::Shape(at), None, "ISTHEMED()", &Budget::default()).result {
        EvalResult::Value(Calc::Bool(b)) => b,
        EvalResult::Value(Calc::Number(q)) => q.stored != 0.0,
        other => panic!("ISTHEMED() on {id}: {other:?}"),
    }
}

/// The style links the shape holds itself.
fn own_links(s: &Session, id: u32) -> Links {
    let d = doc(s);
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet.links
}

/// The style links of the first shape of the master the instance `id` stands for.
fn master_links(s: &Session, id: u32) -> Links {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    d.master(shape.master.unwrap()).unwrap().shapes.get(0).unwrap().sheet.links
}

fn linked_to_the_theme_style(s: &Session, links: Links) -> bool {
    let style = diacraft_engine::theme::theme_style_id(doc(s));
    style.is_some() && [links.line, links.fill, links.text].contains(&style)
}

/// The colour a cell holds as the last recalculation left it (what is drawn).
fn drawn_colour(s: &Session, id: u32, cell: &str) -> String {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase()).unwrap()
}

/// The `ID` of every shape of page 1, members of groups too.
fn all_ids(s: &Session) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    let mut work: Vec<&Shape> = doc(s).page(1).unwrap().shapes.iter().map(|a| &**a).collect();
    while let Some(shape) = work.pop() {
        out.insert(shape.id);
        work.extend(shape.children.iter().map(|a| &**a));
    }
    out
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-new-shapes-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// ---- the setting -------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_setting_is_on_at_first_and_says_what_it_is_without_a_drawing() {
    let mut s = Session::isolated();
    assert!(s.apply_theme_to_new_shapes());
    assert_eq!(run(&mut s, "theme.apply_to_new_shapes", json!({})), json!({"on": true}));
    assert_eq!(run(&mut s, "theme.apply_to_new_shapes", json!({"on": false})), json!({"on": false}));
    assert!(!s.apply_theme_to_new_shapes());
    assert_eq!(run(&mut s, "theme.apply_to_new_shapes", json!({})), json!({"on": false}), "asking changes nothing");
    s.set_apply_theme_to_new_shapes(true);
    assert_eq!(run(&mut s, "theme.apply_to_new_shapes", json!({})), json!({"on": true}));
    for params in [json!({"on": "yes"}), json!({"on": 0}), json!({"off": true})] {
        assert!(matches!(s.execute("theme.apply_to_new_shapes", &params).unwrap_err(), EngineError::BadParams { .. }), "{params}");
    }
    let spec = diacraft_engine::command_specs().iter().find(|c| c.id == "theme.apply_to_new_shapes").unwrap();
    assert_eq!((spec.label, spec.menu.to_vec(), spec.journal), ("Apply Theme to New Shapes", vec!["Design", "Themes"], false));
}

#[test]
fn flipping_the_setting_is_no_undo_step_and_leaves_the_saved_state() {
    let mut s = themed();
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    assert!(!s.is_dirty());
    let before = snapshot(&s);
    set(&mut s, false);
    assert_eq!(snapshot(&s), before);
    assert!(!s.is_dirty());
    set(&mut s, true);
    assert_eq!(snapshot(&s), before);
    assert!(!s.is_dirty());
}

#[test]
fn the_setting_survives_a_new_drawing_and_a_failed_command() {
    let mut s = themed();
    set(&mut s, false);
    run(&mut s, "file.new", json!({}));
    assert!(!s.apply_theme_to_new_shapes(), "the person's, not the drawing's");
    assert!(s.execute("shape.drop", &json!({"master": "no.such", "page": 1, "x": 1, "y": 1})).is_err());
    assert!(!s.apply_theme_to_new_shapes());
}

#[test]
fn tv_v8_off_a_dropped_rectangle_is_not_linked_to_the_theme_style_and_on_again_it_is() {
    let mut s = themed();
    let held = steps(&s);
    set(&mut s, false);
    assert_eq!(steps(&s), held, "no step for the setting");
    let off = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    assert_eq!(steps(&s), held + 1, "the drop alone");
    assert!(!linked_to_the_theme_style(&s, own_links(&s, off)), "{:?}", own_links(&s, off));
    assert!(!linked_to_the_theme_style(&s, master_links(&s, off)));
    assert!(!selects_a_theme(&s, off));
    assert_eq!(look(&mut s, off), own_look("rectangle"));
    set(&mut s, true);
    let on = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    assert!(linked_to_the_theme_style(&s, master_links(&s, on)) || linked_to_the_theme_style(&s, own_links(&s, on)));
    assert!(selects_a_theme(&s, on));
    assert_eq!(look(&mut s, on), themed_look("rectangle"));
    // The one made while it was off keeps its own look.
    assert!(!selects_a_theme(&s, off));
    assert_eq!(look(&mut s, off), own_look("rectangle"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_master_the_theme_already_reaches_does_not_theme_a_shape_made_while_it_is_off() {
    let mut s = themed();
    let first = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    assert!(linked_to_the_theme_style(&s, master_links(&s, first)), "the master is themed now");
    let themed_first = look(&mut s, first);
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    assert!(!selects_a_theme(&s, off));
    assert!(!linked_to_the_theme_style(&s, own_links(&s, off)), "no link is written into it");
    assert_eq!(look(&mut s, off), own_look("rectangle"));
    assert_eq!(look(&mut s, first), themed_first, "the one that was there is as it was");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_themed_drop_after_an_unthemed_one_still_follows_the_theme_through_its_master() {
    let mut s = themed();
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    set(&mut s, true);
    let on = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    assert!(linked_to_the_theme_style(&s, master_links(&s, on)), "the master follows the style");
    assert!(!linked_to_the_theme_style(&s, own_links(&s, on)), "and the instance keeps no link of its own");
    assert!(selects_a_theme(&s, on));
    assert!(!selects_a_theme(&s, off));
    assert_eq!(look(&mut s, off), own_look("rectangle"));
}

#[test]
fn a_theme_or_a_variant_applied_afterwards_gives_the_shape_the_theme() {
    let mut s = themed();
    drop_shape(&mut s, "rectangle", 3.0, 4.0);
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(selects_a_theme(&s, off));
    assert_eq!(look(&mut s, off), themed_look("rectangle"));

    let mut s = themed();
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let own = look(&mut s, off);
    run(&mut s, "theme.variant", json!({"variant": 1}));
    assert!(selects_a_theme(&s, off), "a variant goes to the shapes that hold a number of their own");
    assert_ne!(look(&mut s, off), own);
}

/// The commands that give a themed page other colours and have no shape begin to follow the theme otherwise: a variant, a colour set of ours and a custom set of the drawing.
fn recolours(s: &mut Session) -> [(&'static str, Value); 3] {
    let set = run(s, "theme.list", json!({}))["color_sets"][0]["id"].clone();
    let custom = json!({
        "accent1": "#0B6E8A", "accent2": "#C75B12", "accent3": "#3E7B27", "accent4": "#8A3FA0", "accent5": "#B08900", "accent6": "#A32638",
        "dark": "#101820", "light": "#FAFAF5", "background": "#E7EEF5"
    });
    [
        ("theme.variant", json!({"variant": 1})),
        ("theme.color_set", json!({"set": set})),
        ("theme.colors_new", json!({"name": "Harbour", "colors": custom})),
    ]
}

/// The master was never themed: the theme went on an empty page and the first shape of the master was made with the setting off. A variant and a colour set give it the theme all the same
/// (the owner's ruling of 2026-12-08), as it looks when its master was themed from the start.
#[test]
fn a_variant_or_a_colour_set_themes_a_shape_whose_master_was_never_themed() {
    for (command, params) in recolours(&mut themed()) {
        let mut s = themed();
        set(&mut s, false);
        let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
        let own = look(&mut s, off);
        let r = run(&mut s, command, params.clone());
        assert!(r["shapes_linked"].as_u64().is_some_and(|n| n > 0), "{command}: the answer counts the shape that began to follow: {r}");

        let mut t = themed();
        let on = drop_shape(&mut t, "rectangle", 6.0, 4.0);
        run(&mut t, command, params);
        assert_ne!(look(&mut s, off), own, "{command}");
        assert_eq!(look(&mut s, off), look(&mut t, on), "{command}");

        run(&mut s, "edit.undo", json!({}));
        assert_eq!(look(&mut s, off), own, "{command}: one step takes it back");
        assert!(!selects_a_theme(&s, off), "{command}");
    }
}

/// A shape of another page that waits with its own 0 is not touched when the master begins to follow the style for the page the command was given.
#[test]
fn a_variant_for_one_page_leaves_the_waiting_shapes_of_another_as_they_were() {
    let mut s = themed();
    run(&mut s, "page.add", json!({"name": "Second"}));
    let second = doc(&s).pages.iter().map(|p| p.id).max().unwrap();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": second}));
    set(&mut s, false);
    let first = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let there = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": second, "x": 3, "y": 4})));
    // Its effects begin to find the theme's calls through the master, with its own numbers still 0: the picture is what is compared.
    let drawn = |s: &mut Session| {
        let mut look = run(s, "shape.formatting", json!({"ids": [there], "page": second}))["shapes"][0].clone();
        let keys = look.as_object_mut().unwrap();
        keys.remove("shadow_theme");
        keys.remove("effects_theme");
        look
    };
    let kept = drawn(&mut s);
    run(&mut s, "theme.variant", json!({"variant": 1, "page": 1}));
    assert!(selects_a_theme(&s, first));
    assert_eq!(drawn(&mut s), kept);
}

/// A shape with no master holds no number that waits for the theme: it takes a theme from `theme.apply` and from no variant or colour set.
#[test]
fn a_drawn_shape_made_while_it_is_off_takes_a_theme_from_theme_apply_only() {
    let mut s = themed();
    set(&mut s, false);
    let drawn = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2, 2], [4, 3]]})));
    let own = look(&mut s, drawn);
    for (command, params) in recolours(&mut s) {
        run(&mut s, command, params);
        assert_eq!(look(&mut s, drawn), own, "{command}");
    }
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_ne!(look(&mut s, drawn), own);
}

#[test]
fn a_colour_a_master_gives_by_a_theme_formula_stays_the_default_while_it_is_off() {
    let mut s = themed();
    set(&mut s, false);
    let off = drop_shape(&mut s, "c4.container", 3.0, 4.0);
    assert_eq!(drawn_colour(&s, off, "FillForegnd"), "#3a7fc0");
    set(&mut s, true);
    let on = drop_shape(&mut s, "c4.container", 6.0, 4.0);
    assert_ne!(drawn_colour(&s, on, "FillForegnd"), "#3a7fc0", "the theme's accent");
    assert_eq!(drawn_colour(&s, off, "FillForegnd"), "#3a7fc0");
    // And after the master was themed, a shape made while off still gets the default.
    set(&mut s, false);
    let again = drop_shape(&mut s, "c4.container", 8.0, 4.0);
    assert_eq!(drawn_colour(&s, again, "FillForegnd"), "#3a7fc0");
}

#[test]
fn a_uml_class_made_while_it_is_off_and_its_items_read_no_theme() {
    let mut s = themed();
    drop_shape(&mut s, "uml-class.class", 2.0, 6.0);
    let before = all_ids(&s);
    set(&mut s, false);
    drop_shape(&mut s, "uml-class.class", 6.0, 6.0);
    let made: Vec<u32> = all_ids(&s).difference(&before).copied().collect();
    assert!(made.len() >= 4, "{made:?}");
    for id in made {
        assert!(!selects_a_theme(&s, id), "shape {id}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// What a command that makes shapes does, and the setup it needs (made with the setting on, before the count).
struct Maker {
    name: &'static str,
    setup: &'static [(&'static str, &'static str)],
    command: &'static str,
    params: &'static str,
}

const MAKERS: &[Maker] = &[
    Maker { name: "drop", setup: &[], command: "shape.drop", params: r#"{"master":"rectangle","page":1,"x":3,"y":4}"# },
    Maker { name: "text box", setup: &[], command: "text.box", params: r#"{"page":1,"x":3,"y":4,"text":"Hi"}"# },
    Maker { name: "drawn", setup: &[], command: "shape.draw", params: r#"{"page":1,"tool":"rectangle","points":[[2,2],[4,3]]}"# },
    Maker {
        name: "connector",
        setup: &[("shape.drop", r#"{"master":"rectangle","page":1,"x":2,"y":6}"#), ("shape.drop", r#"{"master":"rectangle","page":1,"x":6,"y":6}"#)],
        command: "connector.add",
        params: r#"{"from":{"id":1},"to":{"id":2}}"#,
    },
    Maker {
        name: "callout",
        setup: &[("shape.drop", r#"{"master":"rectangle","page":1,"x":3,"y":4}"#)],
        command: "callout.insert",
        params: r#"{"ids":[1],"style":"speech_box"}"#,
    },
    Maker { name: "container", setup: &[], command: "container.add", params: r#"{"x":4,"y":4}"# },
    Maker { name: "swimlanes", setup: &[], command: "swimlane.create", params: r#"{"x":1,"y":8,"lanes":2,"phases":2}"# },
    Maker {
        name: "lane added",
        setup: &[("swimlane.create", r#"{"x":1,"y":8,"lanes":2,"phases":2}"#)],
        command: "swimlane.insert",
        params: r#"{"lane":3}"#,
    },
    Maker {
        name: "autoconnect of a master",
        setup: &[("shape.drop", r#"{"master":"rectangle","page":1,"x":2,"y":6}"#)],
        command: "connector.autoconnect",
        params: r#"{"from":1,"direction":"right","master":"ellipse"}"#,
    },
    Maker { name: "legacy drop", setup: &[], command: "shape.drop", params: r#"{"master":"legacy.rectangle","page":1,"x":3,"y":4}"# },
];

/// The shapes `maker` made in a themed drawing with the setting `on`: each with whether it selects a theme.
fn made_by(maker: &Maker, on: bool) -> (Session, Vec<(u32, bool)>) {
    let mut s = themed();
    for (command, params) in maker.setup {
        run(&mut s, command, serde_json::from_str(params).unwrap());
    }
    let before = all_ids(&s);
    set(&mut s, on);
    run(&mut s, maker.command, serde_json::from_str(maker.params).unwrap());
    let made: Vec<(u32, bool)> = all_ids(&s).difference(&before).map(|id| (*id, selects_a_theme(&s, *id))).collect();
    assert!(!made.is_empty(), "{}: nothing made", maker.name);
    (s, made)
}

#[test]
fn every_command_that_makes_a_shape_follows_the_setting() {
    for maker in MAKERS {
        let (on, made) = made_by(maker, true);
        assert!(made.iter().any(|(_, themed)| *themed), "{}: on, a new shape takes the theme: {made:?}", maker.name);
        assert_eq!(check_session(&on), Ok(()), "{}", maker.name);
        let (off, made) = made_by(maker, false);
        let themed: Vec<u32> = made.iter().filter(|(_, themed)| *themed).map(|(id, _)| *id).collect();
        assert!(themed.is_empty(), "{}: off, no new shape takes the theme: {themed:?} of {made:?}", maker.name);
        for (id, _) in &made {
            assert!(!linked_to_the_theme_style(&off, own_links(&off, *id)), "{}: shape {id} links the theme style", maker.name);
        }
        assert_eq!(check_session(&off), Ok(()), "{}", maker.name);
    }
}

#[test]
fn an_autoconnect_copy_keeps_the_look_of_the_shape_it_copies_whatever_the_setting_is() {
    for on in [true, false] {
        let mut s = themed();
        let from = drop_shape(&mut s, "rectangle", 2.0, 6.0);
        let source = look(&mut s, from);
        set(&mut s, on);
        let r = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right"}));
        let copy = id_of(&r);
        let now = look(&mut s, copy);
        assert_eq!(now["fill"], source["fill"], "on {on}");
        assert_eq!(now["line"], source["line"], "on {on}");
        assert!(selects_a_theme(&s, copy), "on {on}: a copy keeps what it copies");
    }
}

#[test]
fn the_next_shape_shown_is_the_shape_the_tool_would_draw_with_the_setting() {
    let mut s = themed();
    let on = run(&mut s, "document.next_formatting", json!({}))["formatting"]["fill"].clone();
    set(&mut s, false);
    let off = run(&mut s, "document.next_formatting", json!({}))["formatting"]["fill"].clone();
    assert_ne!(on, off);
    let plain = run(&mut blank_session(), "document.next_formatting", json!({}))["formatting"]["fill"].clone();
    assert_eq!(off, plain);
}

#[test]
fn a_page_with_no_theme_is_not_touched_by_the_setting() {
    let mut s = blank_session();
    set(&mut s, false);
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let d = doc(&s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    assert!(shape.sheet.cell("ColorSchemeIndex").is_none(), "no cell is written where there is no theme to keep out");
}

/// A theme style chosen for a shape is the person asking for the theme: the shape follows the page from then on, whatever the setting is.
#[test]
fn a_quick_style_on_a_shape_made_while_it_is_off_gives_it_the_theme() {
    let mut s = themed();
    set(&mut s, false);
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    assert!(!selects_a_theme(&s, id));
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 2, "column": 3}));
    assert!(selects_a_theme(&s, id));
}

// ---- files --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_made_while_it_is_off_keeps_its_own_look_in_both_formats() {
    let mut s = themed();
    let first = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let (kept, themed_first) = (look(&mut s, off), look(&mut s, first));
    let dir = Dir::new();
    for name in ["drawing.vsdx", "drawing.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        assert!(!selects_a_theme(&t, off), "{name}");
        assert_eq!(look(&mut t, off), kept, "{name}");
        assert_eq!(look(&mut t, first), themed_first, "{name}");
        // The drawing says nothing of the setting: a new session is on.
        assert!(t.apply_theme_to_new_shapes());
        let again = run(&mut t, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8, "y": 4}));
        assert!(selects_a_theme(&t, id_of(&again)), "{name}");
    }
}
