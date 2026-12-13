//! Remove Theme (`docs/editing-commands.md`): `shape.remove_theme {ids, page?}` takes the theme off the shapes selected. On each it writes eight cells as plain 0, with no
//! unit and no formula, takes the shape's own plain `LineWeight` away and writes nothing else, in one undo step "Remove Theme". A later theme or variant of the page takes the eight cells
//! away again, so the shape follows its page once more. Everything goes through `Session::execute` as the control channel calls it. The drawings are made in code.

use diacraft_doc::{FormulaSlot, Owner};
use diacraft_engine::formatting::look_of;
use diacraft_engine::{Session, theme};
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The eight cells Remove Theme writes.
const REMOVED: [&str; 8] = [
    "ColorSchemeIndex",
    "ConnectorSchemeIndex",
    "EffectSchemeIndex",
    "EmbellishmentIndex",
    "FontSchemeIndex",
    "ThemeIndex",
    "VariationColorIndex",
    "VariationStyleIndex",
];

// ---- helpers ----------------------------------------------------------------------------------------------------------------------------

/// A drawing with two rectangles P1 and P2 and Tidepool applied, as the census fixture had Ion.
fn themed_pair() -> (Session, u32, u32) {
    let mut s = blank_session();
    let p1 = drop_shape(&mut s, "rectangle", 3.0, 6.0);
    let p2 = drop_shape(&mut s, "rectangle", 7.0, 6.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    (s, p1, p2)
}

fn remove(s: &mut Session, ids: &[u32]) -> Value {
    run(s, "shape.remove_theme", json!({"ids": ids, "page": 1}))
}

/// The cells shape `id` holds itself, by name: value text, unit and whether it has a formula of its own.
fn own_cells(s: &Session, id: u32) -> Vec<(String, String, Option<String>, String)> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let shape = d.shape(&at).unwrap();
    let mut all: Vec<_> = shape
        .sheet
        .cells
        .iter()
        .map(|(name, c)| {
            let value = c.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default();
            (name.as_str().to_owned(), value, c.unit.as_deref().map(str::to_owned), format!("{:?}", c.formula))
        })
        .collect();
    all.sort();
    all
}

/// A cell the shape holds itself: its value text, its unit and whether it has a formula.
fn own(s: &Session, id: u32, name: &str) -> Option<(String, Option<String>, bool)> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let shape = d.shape(&at).unwrap();
    shape.sheet.cell(name).map(|c| {
        let value = c.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default();
        (value, c.unit.as_deref().map(str::to_owned), c.formula != FormulaSlot::Absent)
    })
}

/// Whether the shape holds no line weight of its own: no cell at all, or only what a recalculation cached of an inherited formula.
fn no_own_weight(s: &Session, id: u32) -> bool {
    own(s, id, "LineWeight").is_none_or(|(_, _, formula)| formula)
}

/// Whether the shape holds any of the eight cells.
fn holds_any(s: &Session, id: u32) -> bool {
    REMOVED.iter().any(|name| own(s, id, name).is_some())
}

/// Whether the shape holds all eight as a plain 0 with no unit.
fn holds_all_zero(s: &Session, id: u32) -> bool {
    REMOVED.iter().all(|name| own(s, id, name) == Some(("0".to_owned(), None, false)))
}

/// The fill and line colours the shape is drawn in.
fn colours(s: &Session, id: u32) -> String {
    let look = look_of(doc(s), 1, &[id]).unwrap().remove(0);
    format!("{:?} {:?}", look.fill, look.line)
}

fn look(s: &mut Session, id: u32) -> Value {
    let mut look = run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone();
    look.as_object_mut().unwrap().remove("id");
    look
}

fn undo_len(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn next_undo(s: &Session) -> Option<String> {
    s.history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The colours a rectangle shows with no theme at all.
fn unthemed_colours() -> String {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 6.0);
    colours(&s, id)
}

// ---- what it writes ---------------------------------------------------------------------------------------------------------------------

#[test]
fn it_writes_eight_plain_zeros_takes_the_line_weight_away_and_changes_nothing_else() {
    let (mut s, p1, p2) = themed_pair();
    run(&mut s, "shape.format", json!({"ids": [p1], "page": 1, "weight": 3.0}));
    assert!(!no_own_weight(&s, p1), "the fixture's shape holds a weight of its own: {:?}", own(&s, p1, "LineWeight"));
    assert!(!holds_any(&s, p1), "a shape that follows the theme holds none of the eight");
    let teal = colours(&s, p1);
    let before = snapshot(&s);
    let (cells_before, p2_before) = (own_cells(&s, p1), own_cells(&s, p2));
    let steps = undo_len(&s);

    let r = remove(&mut s, &[p1]);
    assert_eq!(r["changed"], 1, "{r}");

    for name in REMOVED {
        assert_eq!(own(&s, p1, name), Some(("0".to_owned(), None, false)), "{name}: 0, with no unit and no formula");
    }
    assert!(no_own_weight(&s, p1), "the shape's own line weight is taken away: {:?}", own(&s, p1, "LineWeight"));
    // Nothing else changes: every cell the shape held, but the weight, is as it was (what the formulas work out to apart, which follows the theme being gone).
    let after = own_cells(&s, p1);
    for (name, value, unit, formula) in &cells_before {
        if name == "LineWeight" {
            continue;
        }
        let now = after.iter().find(|c| &c.0 == name).unwrap_or_else(|| panic!("{name} was taken away"));
        assert_eq!((&now.2, &now.3), (unit, formula), "{name}: the unit and the formula stay");
        if formula == "Absent" {
            assert_eq!(&now.1, value, "{name}: a plain value stays");
        }
    }
    assert_eq!(own_cells(&s, p2), p2_before, "the shape that was not selected is untouched");
    assert_ne!(colours(&s, p1), teal);
    assert_eq!(colours(&s, p1), unthemed_colours(), "it shows the look of no theme");
    assert_eq!(undo_len(&s), steps + 1, "one undo step");
    assert_eq!(next_undo(&s).as_deref(), Some("Remove Theme"));
    assert_eq!(check_session(&s), Ok(()));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo puts everything back exactly");
}

#[test]
fn the_line_weight_of_a_shape_that_holds_none_is_not_made_up() {
    let (mut s, p1, _) = themed_pair();
    assert!(no_own_weight(&s, p1));
    remove(&mut s, &[p1]);
    assert!(no_own_weight(&s, p1));
    assert!(holds_all_zero(&s, p1));
}

#[test]
fn a_guarded_line_weight_stays() {
    let (mut s, p1, _) = themed_pair();
    run(&mut s, "sheet.set_cell", json!({"id": p1, "page": 1, "cell": "LineWeight", "formula": "GUARD(2 pt)"}));
    remove(&mut s, &[p1]);
    assert!(own(&s, p1, "LineWeight").is_some_and(|(_, _, formula)| formula), "a formula is a person's own and stays");
    assert!(holds_all_zero(&s, p1));
}

// ---- a theme or a variant applied afterwards ------------------------------------------------------------------------------------------------

#[test]
fn a_theme_applied_afterwards_takes_the_eight_cells_away_and_the_shape_follows_the_page() {
    let (mut s, p1, p2) = themed_pair();
    remove(&mut s, &[p1]);
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    assert!(!holds_any(&s, p1), "the eight cells are gone: {:?}", own_cells(&s, p1));
    assert_eq!(look(&mut s, p1), look(&mut s, p2), "it shows the new theme as its neighbour does");
    assert_eq!(next_undo(&s).as_deref(), Some("Apply theme"));
    run(&mut s, "edit.undo", json!({}));
    assert!(holds_all_zero(&s, p1), "undo gives the removed state back");
    assert_eq!(colours(&s, p1), unthemed_colours());
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_same_theme_again_puts_the_shape_exactly_as_it_was_before_remove_theme() {
    let (mut s, p1, _) = themed_pair();
    let (before, was) = (own_cells(&s, p1), colours(&s, p1));
    remove(&mut s, &[p1]);
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(r["changed_pages"], json!([1]), "the page changed, though it holds the theme already: {r}");
    assert_eq!(own_cells(&s, p1), before);
    assert_eq!(colours(&s, p1), was);
}

#[test]
fn a_variant_applied_afterwards_takes_the_eight_cells_away_too_also_the_one_the_page_has() {
    for variant in [0, 2] {
        let (mut s, p1, p2) = themed_pair();
        remove(&mut s, &[p1]);
        run(&mut s, "theme.variant", json!({"variant": variant}));
        assert!(!holds_any(&s, p1), "variant {variant}: {:?}", own_cells(&s, p1));
        assert_eq!(look(&mut s, p1), look(&mut s, p2), "variant {variant}");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_colour_set_effects_and_connectors_take_the_eight_cells_away_too() {
    for (id, params) in [
        ("theme.color_set", json!({"set": "copper_flake"})),
        ("theme.effects", json!({"scheme": "moonhalo"})),
        ("theme.connectors", json!({"scheme": "switchback"})),
    ] {
        let (mut s, p1, p2) = themed_pair();
        remove(&mut s, &[p1]);
        run(&mut s, id, params.clone());
        assert!(!holds_any(&s, p1), "{id}: {:?}", own_cells(&s, p1));
        assert_eq!(look(&mut s, p1), look(&mut s, p2), "{id}");
    }
}

#[test]
fn no_theme_for_the_page_takes_the_eight_cells_away_and_the_shape_keeps_the_look_of_no_theme() {
    let (mut s, p1, _) = themed_pair();
    remove(&mut s, &[p1]);
    run(&mut s, "theme.apply", json!({"theme": "none"}));
    assert!(!holds_any(&s, p1));
    assert_eq!(colours(&s, p1), unthemed_colours());
}

#[test]
fn a_theme_leaves_the_cells_of_a_shape_that_is_locked_against_it_or_on_a_locked_layer() {
    let (mut s, p1, p2) = themed_pair();
    remove(&mut s, &[p1, p2]);
    run(&mut s, "sheet.set_cell", json!({"id": p1, "page": 1, "cell": "LockThemeColors", "formula": "1"}));
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [p2], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    // The page itself changes, so the call is not refused.
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    assert!(holds_all_zero(&s, p1), "a theme lock keeps the shape as it is");
    assert!(holds_all_zero(&s, p2), "and a locked layer does");
}

#[test]
fn a_shape_with_only_some_of_the_cells_is_not_taken_for_removed() {
    // A shape with numbers of its own (a shape pasted from a drawing with another theme) is given the page's, as ever, and keeps its cells.
    let (mut s, p1, _) = themed_pair();
    run(&mut s, "sheet.set_cell", json!({"id": p1, "page": 1, "cell": "FontSchemeIndex", "formula": "1003"}));
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    assert!(own(&s, p1, "FontSchemeIndex").is_some_and(|(value, _, _)| value != "1003"), "rewritten, not taken away");
}

// ---- which shapes it acts on -----------------------------------------------------------------------------------------------------------------

#[test]
fn a_second_call_changes_nothing_and_is_no_step() {
    let (mut s, p1, _) = themed_pair();
    remove(&mut s, &[p1]);
    let was = snapshot(&s);
    let r = remove(&mut s, &[p1]);
    assert_eq!(r["changed"], 0, "{r}");
    assert_eq!(snapshot(&s).document, was.document);
    assert_eq!(undo_len(&s), was.undo_steps);
}

#[test]
fn a_page_with_no_theme_has_nothing_to_remove_and_keeps_the_line_weight() {
    let mut s = blank_session();
    let p = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.format", json!({"ids": [p], "page": 1, "weight": 3.0}));
    let was = snapshot(&s);
    let r = remove(&mut s, &[p]);
    assert_eq!(r["changed"], 0, "{r}");
    assert_eq!(snapshot(&s).document, was.document);
    assert!(!no_own_weight(&s, p), "the weight stays");
}

#[test]
fn a_shape_whose_allow_themes_is_cleared_is_passed_over_and_named() {
    let (mut s, p1, p2) = themed_pair();
    run(&mut s, "shape.allow_themes", json!({"ids": [p1], "page": 1, "allow": false}));
    let r = remove(&mut s, &[p1, p2]);
    assert_eq!(r["changed"], 1, "{r}");
    assert_eq!(r["cleared"], json!([p1]), "{r}");
    assert!(holds_all_zero(&s, p2));
    // Only such shapes: refused in words, nothing changed.
    let was = snapshot(&s);
    let err = s.execute("shape.remove_theme", &json!({"ids": [p1], "page": 1})).unwrap_err().to_string();
    assert!(err.contains("Allow Themes"), "{err}");
    assert_eq!(snapshot(&s).document, was.document);
}

#[test]
fn a_shape_locked_against_formatting_is_passed_over_and_several_shapes_are_one_step() {
    let (mut s, p1, p2) = themed_pair();
    let p3 = drop_shape(&mut s, "ellipse", 5.0, 3.0);
    run(&mut s, "shape.protect", json!({"ids": [p3], "page": 1, "locks": {"format": true}}));
    let steps = undo_len(&s);
    let r = remove(&mut s, &[p1, p2, p3]);
    assert_eq!(r["changed"], 2, "{r}");
    assert_eq!(r["locked"], json!([p3]), "{r}");
    assert!(r["says"].as_str().is_some_and(|w| w.contains("locked against formatting")), "{r}");
    assert_eq!(undo_len(&s), steps + 1);
    assert!(!holds_any(&s, p3));
    let err = s.execute("shape.remove_theme", &json!({"ids": [p3], "page": 1})).unwrap_err().to_string();
    assert!(err.contains("locked against formatting"), "{err}");
}

#[test]
fn a_group_and_its_members_lose_the_theme_and_a_theme_brings_them_back() {
    let (mut s, p1, p2) = themed_pair();
    let third = drop_shape(&mut s, "rectangle", 3.0, 2.0);
    let group = run(&mut s, "shape.group", json!({"ids": [p1, third], "page": 1}))["id"].as_u64().unwrap() as u32;
    let r = remove(&mut s, &[group]);
    assert_eq!(r["changed"], 1, "{r}");
    for id in [p1, third] {
        assert!(holds_all_zero(&s, id), "{id}");
    }
    assert!(!holds_any(&s, group), "the group shows no theme of its own, so nothing is written into it");
    assert_eq!(colours(&s, p1), unthemed_colours(), "a member draws with no theme too");
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    for id in [group, p1, third] {
        assert!(!holds_any(&s, id), "{id}");
    }
    assert_eq!(colours(&s, p1), colours(&s, p2));
    assert_eq!(check_session(&s), Ok(()));
}

// ---- parameters and what can ask -------------------------------------------------------------------------------------------------------------

#[test]
fn the_parameters_are_checked_in_words() {
    let (mut s, p1, _) = themed_pair();
    let was = snapshot(&s);
    for (params, words) in [
        (json!({"page": 1}), "ids"),
        (json!({"ids": [], "page": 1}), "ids"),
        (json!({"ids": [9999], "page": 1}), "9999"),
        (json!({"ids": [p1], "page": 7}), "7"),
    ] {
        let err = s.execute("shape.remove_theme", &params).unwrap_err().to_string();
        assert!(err.contains(words), "{params}: {err}");
    }
    assert_eq!(snapshot(&s).document, was.document);
    let spec = diacraft_engine::command_specs().iter().find(|c| c.id == "shape.remove_theme").unwrap();
    assert_eq!((spec.label, spec.menu), ("Remove Theme", &["Home", "Shape Styles"][..]));
    assert!(spec.params.contains("ids:") && spec.params.contains("page:"), "the params doc names its parameters");
}

#[test]
fn the_window_is_told_whether_there_is_a_theme_to_remove() {
    let (mut s, p1, p2) = themed_pair();
    assert!(theme::can_remove_theme(doc(&s), 1, &[p1, p2]));
    remove(&mut s, &[p1]);
    assert!(!theme::can_remove_theme(doc(&s), 1, &[p1]), "it is gone from this one");
    assert!(theme::can_remove_theme(doc(&s), 1, &[p1, p2]), "the other still has it");
    run(&mut s, "shape.allow_themes", json!({"ids": [p2], "page": 1, "allow": false}));
    assert!(!theme::can_remove_theme(doc(&s), 1, &[p2]), "a shape whose Allow Themes is cleared keeps its theme");
    run(&mut s, "shape.allow_themes", json!({"ids": [p2], "page": 1, "allow": true}));
    assert!(theme::can_remove_theme(doc(&s), 1, &[p2]), "and ticked again it can be removed");
    let mut bare = blank_session();
    let q = drop_shape(&mut bare, "rectangle", 3.0, 3.0);
    assert!(!theme::can_remove_theme(doc(&bare), 1, &[q]), "a page with no theme");
    assert!(!theme::can_remove_theme(doc(&bare), 9, &[q]), "no such page");
    assert!(!theme::can_remove_theme(doc(&bare), 1, &[]), "nothing named");
}

// ---- files -------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_eight_cells_are_kept_by_a_save_in_each_format_and_a_theme_after_reopening_takes_them_away() {
    for ext in ["vsdx", "diacraft"] {
        let (mut s, p1, _) = themed_pair();
        remove(&mut s, &[p1]);
        let shown = colours(&s, p1);
        let dir = Dir::new();
        let path = dir.path(&format!("removed.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let ids: Vec<u32> = doc(&back).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|shape| shape.id).collect();
        let (q1, q2) = (ids[0], ids[1]);
        assert!(holds_all_zero(&back, q1), "{ext}: {:?}", own_cells(&back, q1));
        assert!(!holds_any(&back, q2), "{ext}");
        assert_eq!(colours(&back, q1), shown, "{ext}: the look comes back");
        run(&mut back, "theme.apply", json!({"theme": "fernwood"}));
        assert!(!holds_any(&back, q1), "{ext}: a theme takes them away");
        assert_eq!(colours(&back, q1), colours(&back, q2), "{ext}");
    }
}
