//! Allow Themes (undo label): `shape.allow_themes {ids, page?, allow}` clears the check
//! item by writing, on each shape named, six locks and seven numbers as constants (the shape is pinned to the theme it shows and kept from the next one), and ticks it again
//! by taking them away. Everything goes through `Session::execute` as the control channel calls it. The drawings are made in code.

use diacraft_doc::{FormulaSlot, Owner};
use diacraft_engine::{Session, theme};
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The six locks that Allow Themes sets, in the order of the Protection dialog's boxes (`From theme colors` to `From theme index`) and `LockVariation`.
const LOCKS: [&str; 6] = ["LockThemeColors", "LockThemeEffects", "LockThemeConnectors", "LockThemeFonts", "LockThemeIndex", "LockVariation"];

/// The seven cells that select a theme, in the order of `theme::SELECTORS`.
const SELECTORS: [&str; 7] =
    ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex", "VariationColorIndex", "VariationStyleIndex"];

// ---- helpers ----------------------------------------------------------------------------------------------------------------------------

/// A drawing with two rectangles P1 and P2 and Tidepool applied, as the census fixture had Ion.
fn themed_pair() -> (Session, u32, u32) {
    let mut s = blank_session();
    let p1 = drop_shape(&mut s, "rectangle", 3.0, 6.0);
    let p2 = drop_shape(&mut s, "rectangle", 7.0, 6.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    (s, p1, p2)
}

/// A cell the shape holds itself: its value text and whether it has a formula.
fn own(s: &Session, id: u32, name: &str) -> Option<(String, bool)> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let shape = d.shape(&at).unwrap();
    shape.sheet.cell(name).map(|c| (c.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default(), c.formula != FormulaSlot::Absent))
}

fn own_value(s: &Session, id: u32, name: &str) -> Option<String> {
    own(s, id, name).map(|(value, _)| value)
}

/// What the page selects: the seven numbers of `theme::selection_of`.
fn page_numbers(s: &Session) -> [u32; 7] {
    theme::selection_of(doc(s), 1).unwrap().numbers()
}

fn look(s: &mut Session, id: u32) -> Value {
    let mut look = run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone();
    let keys = look.as_object_mut().unwrap();
    keys.remove("id");
    // Which cells call the theme, and the numbers the call reads, are what pinning a shape changes: the picture is what is compared.
    keys.remove("shadow_theme");
    keys.remove("effects_theme");
    look
}

fn undo_len(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn next_undo(s: &Session) -> Option<String> {
    s.history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn allow(s: &mut Session, ids: &[u32], on: bool) -> Value {
    run(s, "shape.allow_themes", json!({"ids": ids, "page": 1, "allow": on}))
}

/// Whether the shape holds any of the thirteen cells.
fn holds_any(s: &Session, id: u32) -> bool {
    LOCKS.iter().chain(SELECTORS.iter()).any(|name| own(s, id, name).is_some())
}

fn links(s: &Session, id: u32) -> diacraft_doc::Links {
    let d = doc(s);
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet.links
}

#[test]
fn clearing_allow_themes_writes_six_locks_and_seven_numbers_as_constants_and_the_shape_looks_as_before() {
    let (mut s, p1, p2) = themed_pair();
    assert!(!holds_any(&s, p1) && !holds_any(&s, p2), "a shape that follows the theme holds none of the cells");
    let page = page_numbers(&s);
    let (look_before, links_before) = (look(&mut s, p1), links(&s, p1));
    let steps = undo_len(&s);

    let r = allow(&mut s, &[p1], false);
    assert_eq!(r["changed"], 1, "{r}");

    for lock in LOCKS {
        assert_eq!(own(&s, p1, lock), Some(("1".to_owned(), false)), "{lock}: 1, as a plain value with no formula");
    }
    for (name, number) in SELECTORS.iter().zip(page) {
        assert_eq!(own(&s, p1, name), Some((number.to_string(), false)), "{name}: what the shape shows, as a plain value with no formula");
    }
    assert_eq!(page, [1001, 1001, 1001, 1001, 1001, 0, 0], "the fixture's theme: every component 1001, and its first variant");
    assert_eq!(look(&mut s, p1), look_before, "the shape is drawn as before");
    assert_eq!(links(&s, p1), links_before, "the style links stay: it is not a link away from the Theme style");
    assert_eq!(undo_len(&s), steps + 1, "one undo step");
    assert_eq!(next_undo(&s).as_deref(), Some("Allow Themes"));
    assert!(!holds_any(&s, p2), "the other shape holds none of them");
    // No other Lock cell, no style link of its own, and no fill or line cell of its own.
    for name in ["LockFormat", "LockSelect", "LockDelete", "LockGroup", "FillForegnd", "LineColor", "QuickStyleFillMatrix"] {
        assert_eq!(own(&s, p1, name), None, "{name} is not written");
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn another_theme_changes_the_other_shape_and_not_the_pinned_one_and_one_undo_puts_both_back() {
    let (mut s, p1, p2) = themed_pair();
    allow(&mut s, &[p1], false);
    let (a, b) = (look(&mut s, p1), look(&mut s, p2));
    assert_eq!(a, b, "both read the same theme");
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    assert_eq!(look(&mut s, p1), a, "P1 does not change with the theme");
    assert_ne!(look(&mut s, p2), b, "P2 does");
    assert_eq!(own_value(&s, p1, "ThemeIndex").as_deref(), Some("1001"), "and its numbers stay the first theme's");
    assert_eq!(next_undo(&s).as_deref(), Some("Apply theme"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((look(&mut s, p1), look(&mut s, p2)), (a, b), "one undo puts both back");
    assert_eq!(next_undo(&s).as_deref(), Some("Allow Themes"));
    run(&mut s, "edit.undo", json!({}));
    assert!(!holds_any(&s, p1), "and one more takes the cells away");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn every_theme_command_leaves_a_pinned_shape_as_it_is() {
    let (mut s, p1, p2) = themed_pair();
    allow(&mut s, &[p1], false);
    let cells = |s: &Session| LOCKS.iter().chain(SELECTORS.iter()).map(|name| own(s, p1, name)).collect::<Vec<_>>();
    let (held, shown) = (cells(&s), look(&mut s, p1));
    let calls = [
        ("theme.variant", json!({"variant": 2})),
        ("theme.variant", json!({"colors": 1})),
        ("theme.variant", json!({"styles": 3})),
        ("theme.color_set", json!({"set": "copper_flake"})),
        ("theme.effects", json!({"scheme": "moonhalo"})),
        ("theme.connectors", json!({"scheme": "switchback"})),
        ("theme.apply", json!({"theme": "cinderglow", "variant": 1})),
        ("theme.apply", json!({"theme": "none"})),
    ];
    let mut moved = 0;
    for (id, params) in calls {
        let before = look(&mut s, p2);
        run(&mut s, id, params.clone());
        assert_eq!(cells(&s), held, "{id} {params}: the cells stay");
        assert_eq!(look(&mut s, p1), shown, "{id} {params}: the look stays");
        moved += usize::from(look(&mut s, p2) != before);
    }
    assert!(moved >= 4, "the other shape followed the commands that change its look ({moved} of 8 did)");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn each_of_the_locks_keeps_the_number_it_guards_even_when_the_others_are_off() {
    // A shape with a number of its own (a shape pasted from a drawing with another theme) keeps it while the matching lock is set, and takes the page's number when it is not.
    let (mut s, ..) = themed_pair();
    // (the cell, the lock that guards it alone)
    let guarded = [
        ("ThemeIndex", "LockThemeIndex"),
        ("ColorSchemeIndex", "LockThemeColors"),
        ("EffectSchemeIndex", "LockThemeEffects"),
        ("ConnectorSchemeIndex", "LockThemeConnectors"),
        ("FontSchemeIndex", "LockThemeFonts"),
        ("VariationColorIndex", "LockVariation"),
        ("VariationStyleIndex", "LockVariation"),
    ];
    let mut ids = Vec::new();
    for (n, (cell, lock)) in guarded.iter().enumerate() {
        let id = drop_shape(&mut s, "rectangle", 1.0 + n as f64, 2.0);
        run(
            &mut s,
            "sheet.set_cell",
            json!({"id": id, "page": 1, "cell": cell, "formula": if cell.starts_with("Variation") { "2" } else { "1003" }}),
        );
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": lock, "formula": "1"}));
        ids.push((id, *cell));
    }
    // One with the number and no lock at all, which the next theme rewrites.
    let free = drop_shape(&mut s, "rectangle", 9.0, 2.0);
    run(&mut s, "sheet.set_cell", json!({"id": free, "page": 1, "cell": "FontSchemeIndex", "formula": "1003"}));
    run(&mut s, "theme.apply", json!({"theme": "fernwood", "variant": 1}));
    for (id, cell) in &ids {
        let want = if cell.starts_with("Variation") { "2" } else { "1003" };
        assert_eq!(own_value(&s, *id, cell).as_deref(), Some(want), "{cell} is kept by its lock");
    }
    assert_ne!(own_value(&s, free, "FontSchemeIndex").as_deref(), Some("1003"), "a number with no lock takes the page's");
    assert_eq!(check_session(&s), Ok(()));
}

// ---- ticking it again, a call that changes nothing, locks, no theme --------------------------------------------------------------------------

#[test]
fn ticking_it_again_takes_the_six_locks_and_the_seven_numbers_away() {
    let (mut s, p1, p2) = themed_pair();
    let first = look(&mut s, p1);
    allow(&mut s, &[p1], false);
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    assert_eq!(look(&mut s, p1), first, "pinned to the first theme");
    let steps = undo_len(&s);

    let r = allow(&mut s, &[p1], true);
    assert_eq!(r["changed"], 1, "{r}");
    assert_eq!(undo_len(&s), steps + 1, "one step");
    assert_eq!(next_undo(&s).as_deref(), Some("Allow Themes"));
    for lock in LOCKS {
        assert_eq!(own(&s, p1, lock), None, "{lock} is taken away, not written 0");
    }
    for name in SELECTORS {
        assert_eq!(own(&s, p1, name), None, "{name} is taken away: the shape follows the page again");
    }
    assert_eq!(look(&mut s, p1), look(&mut s, p2), "and it shows the page's theme now, as its neighbour does");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(look(&mut s, p1), first, "undo gives the pinned look back");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn cleared_and_ticked_again_the_shape_holds_none_of_the_thirteen_cells_looks_the_same_and_a_save_keeps_none() {
    let (mut s, p1, p2) = themed_pair();
    let shown = look(&mut s, p1);
    allow(&mut s, &[p1], false);
    allow(&mut s, &[p1], true);
    assert!(!holds_any(&s, p1), "no lock and no number is left on the shape");
    assert_eq!(look(&mut s, p1), shown, "the look is unchanged");
    assert_eq!(next_undo(&s).as_deref(), Some("Allow Themes"));
    assert!(theme::themes_allowed(doc(&s), 1, &[p1]));
    for ext in ["vsdx", "diacraft"] {
        let dir = Dir::new();
        let path = dir.path(&format!("ticked.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        for shape in doc(&back).pages.iter().find(|p| !p.background).unwrap().shapes.iter() {
            assert!(!holds_any(&back, shape.id), "{ext}: shape {}", shape.id);
        }
    }
    let _ = p2;
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn ticking_it_again_keeps_a_lock_a_guard_formula_holds_and_names_the_shape() {
    let (mut s, p1, _) = themed_pair();
    allow(&mut s, &[p1], false);
    run(&mut s, "sheet.set_cell", json!({"id": p1, "page": 1, "cell": "LockThemeFonts", "formula": "GUARD(1)"}));
    let r = allow(&mut s, &[p1], true);
    assert_eq!(r["kept"], json!([p1]), "{r}");
    assert!(own(&s, p1, "LockThemeFonts").is_some_and(|(_, formula)| formula), "the guarded lock stays");
    for lock in LOCKS.iter().filter(|l| **l != "LockThemeFonts") {
        assert_eq!(own(&s, p1, lock), None, "{lock}");
    }
    assert!(!theme::themes_allowed(doc(&s), 1, &[p1]), "so the box still reads cleared");
}

#[test]
fn ticking_it_again_writes_0_over_a_lock_the_master_gives() {
    // Taking a cell of the shape's own away cannot unlock a shape whose master holds the lock: there the shape holds its own 0.
    let (mut s, p1, _) = themed_pair();
    let d = doc(&s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), p1).unwrap()).unwrap();
    let (master, master_shape) = (shape.master.unwrap(), d.masters.iter().find(|m| Some(m.id) == shape.master).unwrap().shapes.get(0).unwrap().id);
    run(&mut s, "sheet.set_cell", json!({"master": master, "id": master_shape, "cell": "LockThemeColors", "formula": "1"}));
    assert!(!theme::themes_allowed(doc(&s), 1, &[p1]), "the master's lock clears the box");
    allow(&mut s, &[p1], true);
    assert!(theme::themes_allowed(doc(&s), 1, &[p1]), "ticked again");
    assert_eq!(own(&s, p1, "LockThemeColors"), Some(("0".to_owned(), false)));
}

#[test]
fn clearing_under_the_second_variant_writes_1_in_the_two_variations() {
    let (mut s, p1, _) = themed_pair();
    run(&mut s, "theme.variant", json!({"variant": 1}));
    allow(&mut s, &[p1], false);
    for name in &SELECTORS[..5] {
        assert_eq!(own_value(&s, p1, name).as_deref(), Some("1001"), "{name}: the theme's number");
    }
    for name in &SELECTORS[5..] {
        assert_eq!(own_value(&s, p1, name).as_deref(), Some("1"), "{name}: the second variant");
    }
}

#[test]
fn clearing_after_effects_of_another_scheme_writes_that_number_in_the_effects_and_0_in_the_variations() {
    let (mut s, p1, _) = themed_pair();
    // Moonhalo is scheme 1201: the effects come from it and the other four parts from the theme.
    run(&mut s, "theme.effects", json!({"scheme": "moonhalo"}));
    allow(&mut s, &[p1], false);
    assert_eq!(own_value(&s, p1, "EffectSchemeIndex").as_deref(), Some("1201"));
    for name in ["ThemeIndex", "ColorSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"] {
        assert_eq!(own_value(&s, p1, name).as_deref(), Some("1001"), "{name}: the theme's number");
    }
    for name in &SELECTORS[5..] {
        assert_eq!(own_value(&s, p1, name).as_deref(), Some("0"), "{name}");
    }
}

#[test]
fn a_call_that_changes_nothing_is_no_step_and_leaves_the_session_as_it_was() {
    let (mut s, p1, p2) = themed_pair();
    // Ticked already: nothing to clear.
    let was = snapshot(&s);
    let r = allow(&mut s, &[p1, p2], true);
    assert_eq!(r["changed"], 0, "{r}");
    assert_eq!(snapshot(&s).document, was.document);
    assert_eq!(undo_len(&s), was.undo_steps);
    allow(&mut s, &[p1], false);
    let steps = undo_len(&s);
    let twice = allow(&mut s, &[p1], false);
    assert_eq!(twice["changed"], 0, "{twice}");
    assert_eq!(undo_len(&s), steps, "a second clear writes nothing and makes no step");
}

#[test]
fn several_shapes_are_one_step_and_a_shape_with_lock_format_is_passed_over() {
    let (mut s, p1, p2) = themed_pair();
    let p3 = drop_shape(&mut s, "ellipse", 5.0, 3.0);
    run(&mut s, "shape.protect", json!({"ids": [p3], "page": 1, "locks": {"format": true}}));
    let steps = undo_len(&s);
    let r = allow(&mut s, &[p1, p2, p3], false);
    assert_eq!(r["changed"], 2, "{r}");
    assert_eq!(r["locked"], json!([p3]), "the shape locked against formatting is listed: {r}");
    assert!(r["says"].as_str().is_some_and(|w| w.contains("locked against formatting")), "{r}");
    assert_eq!(undo_len(&s), steps + 1, "one step for both");
    assert!(own(&s, p1, "LockThemeColors").is_some() && own(&s, p2, "LockThemeColors").is_some());
    assert!(!holds_any(&s, p3), "the locked shape holds none of the cells");
    // Only such shapes: refused in words, nothing changed.
    let was = snapshot(&s);
    let err = s.execute("shape.allow_themes", &json!({"ids": [p3], "page": 1, "allow": false})).unwrap_err().to_string();
    assert!(err.contains("locked against formatting"), "{err}");
    assert_eq!(snapshot(&s).document, was.document);
}

#[test]
fn a_page_with_no_theme_pins_the_shape_to_no_theme() {
    let mut s = blank_session();
    let p = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let was = look(&mut s, p);
    allow(&mut s, &[p], false);
    for lock in LOCKS {
        assert_eq!(own_value(&s, p, lock).as_deref(), Some("1"), "{lock}");
    }
    for name in SELECTORS {
        assert_eq!(own_value(&s, p, name).as_deref(), Some("0"), "{name}: the theme it shows is none");
    }
    assert_eq!(look(&mut s, p), was);
    // A theme given to the page afterwards leaves it as it is.
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(look(&mut s, p), was);
    assert_eq!(own_value(&s, p, "ColorSchemeIndex").as_deref(), Some("0"));
}

#[test]
fn a_shape_with_numbers_of_its_own_keeps_them_and_takes_the_pages_for_the_rest() {
    let (mut s, p1, _) = themed_pair();
    run(&mut s, "sheet.set_cell", json!({"id": p1, "page": 1, "cell": "FontSchemeIndex", "formula": "1003"}));
    allow(&mut s, &[p1], false);
    assert_eq!(own_value(&s, p1, "FontSchemeIndex").as_deref(), Some("1003"), "the font scheme it shows is its own");
    for name in ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex"] {
        assert_eq!(own_value(&s, p1, name).as_deref(), Some("1001"), "{name}: the page's");
    }
}

#[test]
fn a_custom_colour_set_on_the_page_keeps_its_look_on_a_pinned_shape() {
    let (mut s, p1, p2) = themed_pair();
    let colors = json!({"accent1": "#aa2200", "accent2": "#22aa00", "accent3": "#0022aa", "accent4": "#aaaa00", "accent5": "#00aaaa", "accent6": "#aa00aa", "dark": "#101010", "light": "#f0f0f0", "background": "#ffffff"});
    run(&mut s, "theme.colors_new", json!({"name": "Mine", "colors": colors}));
    let (a, b) = (look(&mut s, p1), look(&mut s, p2));
    assert_eq!(a, b);
    assert_eq!(page_numbers(&s)[1], 65535, "the page selects the custom set");
    allow(&mut s, &[p1], false);
    assert_eq!(look(&mut s, p1), a, "the shape looks as before: the pinned colour scheme still names the set");
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    assert_eq!(look(&mut s, p1), a, "and a theme applied afterwards leaves it");
    assert_ne!(look(&mut s, p2), b);
}

// ---- parameters ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_parameters_are_checked_in_words() {
    let (mut s, p1, _) = themed_pair();
    let was = snapshot(&s);
    for (params, words) in [
        (json!({"page": 1, "allow": false}), "ids"),
        (json!({"ids": [p1], "page": 1}), "allow"),
        (json!({"ids": [p1], "page": 1, "allow": "no"}), "allow"),
        (json!({"ids": [p1], "page": 1, "allow": 0}), "allow"),
        (json!({"ids": [], "page": 1, "allow": false}), "ids"),
        (json!({"ids": [9999], "page": 1, "allow": false}), "9999"),
        (json!({"ids": [p1], "page": 7, "allow": false}), "7"),
    ] {
        let err = s.execute("shape.allow_themes", &params).unwrap_err().to_string();
        assert!(err.contains(words), "{params}: {err}");
    }
    assert_eq!(snapshot(&s).document, was.document);
    assert_eq!(undo_len(&s), was.undo_steps);
    let spec = diacraft_engine::command_specs().iter().find(|c| c.id == "shape.allow_themes").unwrap();
    assert_eq!((spec.label, spec.menu), ("Allow Themes", &["Home", "Shape Styles"][..]));
    assert!(
        spec.params.contains("ids:") && spec.params.contains("allow:") && spec.params.contains("page:"),
        "the params doc names its three parameters"
    );
}

// ---- files -------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_eleven_cells_are_kept_as_constants_by_a_save_in_each_format_and_the_shape_stays_pinned() {
    for ext in ["vsdx", "diacraft"] {
        let (mut s, p1, p2) = themed_pair();
        allow(&mut s, &[p1], false);
        let page = page_numbers(&s);
        let shown = look(&mut s, p1);
        let dir = Dir::new();
        let path = dir.path(&format!("allow.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let ids: Vec<u32> = doc(&back).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|shape| shape.id).collect();
        assert_eq!(ids.len(), 2, "{ext}");
        let (q1, q2) = (ids[0], ids[1]);
        for lock in LOCKS {
            assert_eq!(own(&back, q1, lock), Some(("1".to_owned(), false)), "{ext}: {lock}");
        }
        for (name, number) in SELECTORS.iter().zip(page) {
            assert_eq!(own(&back, q1, name), Some((number.to_string(), false)), "{ext}: {name}");
        }
        assert!(!holds_any(&back, q2), "{ext}: the other shape holds none");
        assert_eq!(look(&mut back, q1), shown, "{ext}: the look comes back");
        run(&mut back, "theme.apply", json!({"theme": "fernwood"}));
        assert_eq!(look(&mut back, q1), shown, "{ext}: and a theme applied after the reopen leaves it");
        let _ = p2;
    }
}
