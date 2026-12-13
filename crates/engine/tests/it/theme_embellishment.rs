//! The Variants menu's Embellishment: `theme.embellishment` through `Session::execute`, the page sheet cell it writes,
//! what `theme.list` tells of each page's level, and what a save keeps. The drawings are made in code.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_calc::{Budget, EvalResult, Value as Calc};
use diacraft_doc::{Cell, CellAddr, CellName, Owner, Resolver, SheetRef, Value as CellValue};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run, snapshot};

// ---- helpers ----------------------------------------------------------------------------------------------------------------------------

/// A drawing on Tidepool, in the first variant (which reads Embellishment 0), and one UML class on its page.
fn class_on_tidepool(variant: u8) -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": variant}));
    let id = drop_shape(&mut s, "uml-class.class", 4.0, 5.0);
    (s, id)
}

/// The ids of the four parts of a classifier: the outline, the header band, the keyword line and the template box.
fn parts(s: &Session, class: u32) -> [u32; 4] {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), class).unwrap()).unwrap();
    let ids: Vec<u32> = shape.children.iter().map(|c| c.id).collect();
    <[u32; 4]>::try_from(ids).unwrap()
}

/// The colour a cell holds as the last recalculation left it (what is drawn).
fn drawn(s: &Session, id: u32, cell: &str) -> (u8, u8, u8) {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap();
    let text = found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap();
    let hex = u32::from_str_radix(text.trim_start_matches('#'), 16).unwrap();
    ((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn brightness((r, g, b): (u8, u8, u8)) -> u32 {
    u32::from(r) + u32::from(g) + u32::from(b)
}

/// What `THEMEPROP("Embellishment")` works out to on the shape `id`, now.
fn level_read_by(s: &Session, id: u32) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let done = diacraft_calc::evaluate_text(d, &SheetRef::Shape(at), None, r#"THEMEPROP("Embellishment")"#, &Budget::default());
    match done.result {
        EvalResult::Value(Calc::Number(q)) => q.stored,
        other => panic!("{other:?}"),
    }
}

/// The page sheet's `EmbellishmentIndex`, as the page holds it.
fn page_level(s: &Session, page: u32) -> Option<String> {
    doc(s).page(page).unwrap().sheet.cell("EmbellishmentIndex").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The seven selector cells of a page, which Embellishment must leave alone.
fn selectors(s: &Session, page: u32) -> [u32; 7] {
    diacraft_engine::theme::selection_of(doc(s), page).unwrap().numbers()
}

/// The `embellishment` of each page as `theme.list` tells it.
fn listed_levels(s: &mut Session) -> Vec<Value> {
    run(s, "theme.list", json!({}))["pages"].as_array().unwrap().iter().map(|p| p["embellishment"].clone()).collect()
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-embellishment-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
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

#[test]
fn tv_v4_high_darkens_the_header_low_whitens_the_body_and_automatic_reads_the_variants_level() {
    let (mut s, class) = class_on_tidepool(0);
    let [outline, band, _, _] = parts(&s, class);
    let (automatic_band, automatic_body) = (drawn(&s, band, "FillForegnd"), drawn(&s, outline, "FillForegnd"));
    let selected = selectors(&s, 1);
    assert_eq!(page_level(&s, 1), None);

    let r = run(&mut s, "theme.embellishment", json!({"level": "high"}));
    assert_eq!((r["level"].clone(), r["pages"].clone(), r["changed_pages"].clone()), (json!("high"), json!([1]), json!([1])), "{r}");
    assert_eq!(page_level(&s, 1).as_deref(), Some("3"));
    assert!(brightness(drawn(&s, band, "FillForegnd")) < brightness(automatic_band), "the header takes the darker branch");
    assert_eq!(level_read_by(&s, band), 3.0);

    run(&mut s, "theme.embellishment", json!({"level": "low"}));
    assert_eq!(page_level(&s, 1).as_deref(), Some("1"));
    assert_eq!(drawn(&s, outline, "FillForegnd"), (255, 255, 255), "the body is white");
    assert_eq!(drawn(&s, band, "FillForegnd"), automatic_band, "the header is the theme's fill again");

    run(&mut s, "theme.embellishment", json!({"level": "automatic"}));
    assert_eq!(page_level(&s, 1).as_deref(), Some("0"));
    assert_eq!(level_read_by(&s, band), 0.0, "Tidepool's first style variant reads 0");
    assert_eq!((drawn(&s, band, "FillForegnd"), drawn(&s, outline, "FillForegnd")), (automatic_band, automatic_body));

    run(&mut s, "theme.embellishment", json!({"level": "medium"}));
    assert_eq!(page_level(&s, 1).as_deref(), Some("2"));
    assert_eq!(selectors(&s, 1), selected, "the theme, the schemes and both variants stay");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn automatic_follows_the_level_of_the_pages_style_variant() {
    let (mut s, class) = class_on_tidepool(3);
    let [_, band, _, _] = parts(&s, class);
    assert_eq!(level_read_by(&s, band), 3.0);
    run(&mut s, "theme.embellishment", json!({"level": "low"}));
    assert_eq!(level_read_by(&s, band), 1.0);
    run(&mut s, "theme.embellishment", json!({"level": "automatic"}));
    assert_eq!(level_read_by(&s, band), 3.0);
}

// ---- the forms: one step, the same level again, the label ------------------------------------------------------------------------------

#[test]
fn a_press_is_one_step_called_embellishment_and_the_same_level_again_is_none() {
    let (mut s, _) = class_on_tidepool(0);
    let before = (snapshot(&s), steps(&s));
    // Automatic on a page that holds no level writes nothing.
    let r = run(&mut s, "theme.embellishment", json!({"level": "automatic"}));
    assert_eq!(r["changed_pages"], json!([]));
    assert_eq!((snapshot(&s).document, steps(&s)), (before.0.document.clone(), before.1));
    assert_eq!(page_level(&s, 1), None);

    run(&mut s, "theme.embellishment", json!({"level": "high"}));
    assert_eq!(steps(&s), before.1 + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Embellishment"));
    let (at, held) = (snapshot(&s).document, steps(&s));
    let r = run(&mut s, "theme.embellishment", json!({"level": "High"}));
    assert_eq!(r["changed_pages"], json!([]), "the level is matched without regard to case");
    assert_eq!((snapshot(&s).document, steps(&s)), (at, held));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.0.document);
}

#[test]
fn every_page_of_the_scope_takes_the_level_in_one_step_and_pages_with_no_theme_are_left() {
    let (mut s, _) = class_on_tidepool(0);
    run(&mut s, "page.add", json!({"name": "Plain"}));
    run(&mut s, "page.add", json!({"name": "Other"}));
    let ids: Vec<u32> = doc(&s).pages.iter().map(|p| p.id).collect();
    run(&mut s, "theme.apply", json!({"theme": "plumline", "page": ids[2]}));
    let held = steps(&s);
    let r = run(&mut s, "theme.embellishment", json!({"level": "high", "scope": "all"}));
    assert_eq!((r["pages"].clone(), r["changed_pages"].clone()), (json!([ids[0], ids[2]]), json!([ids[0], ids[2]])), "{r}");
    assert_eq!(steps(&s), held + 1);
    assert_eq!(page_level(&s, ids[1]), None);
    assert_eq!(listed_levels(&mut s), [json!("high"), json!("automatic"), json!("high")]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(listed_levels(&mut s), [json!("automatic"), json!("automatic"), json!("automatic")]);
    run(&mut s, "theme.embellishment", json!({"level": "low", "page": ids[2]}));
    assert_eq!(listed_levels(&mut s), [json!("automatic"), json!("automatic"), json!("low")]);
}

#[test]
fn a_level_of_a_file_that_is_none_of_the_four_is_listed_as_custom() {
    let (mut s, _) = class_on_tidepool(0);
    s.edit("Test setup", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        Arc::make_mut(&mut page.sheet).cells.insert(CellName::new("EmbellishmentIndex"), Cell::constant(CellValue::from_text("7")));
        Ok(())
    })
    .unwrap();
    assert_eq!(listed_levels(&mut s), [json!("custom")]);
    run(&mut s, "theme.embellishment", json!({"level": "automatic"}));
    assert_eq!(page_level(&s, 1).as_deref(), Some("0"));
}

#[test]
fn a_shape_that_holds_a_level_of_its_own_keeps_it() {
    let (mut s, class) = class_on_tidepool(0);
    let [outline, band, _, _] = parts(&s, class);
    s.edit("Test setup", |d| {
        let at = d.find_shape(Owner::Page(1), band).unwrap();
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let group = Arc::make_mut(page.shapes.get_mut(at.path[0] as usize).unwrap());
        let shape = Arc::make_mut(group.children.get_mut(at.path[1] as usize).unwrap());
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("EmbellishmentIndex"), Cell::constant(CellValue::from_text("2")));
        Ok(())
    })
    .unwrap();
    run(&mut s, "theme.embellishment", json!({"level": "high"}));
    assert_eq!(level_read_by(&s, band), 2.0, "its own");
    assert_eq!(level_read_by(&s, outline), 3.0, "the page's");
}

// ---- refusals ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_page_with_no_theme_is_refused_in_words() {
    let mut s = blank_session();
    let before = snapshot(&s);
    let e = s.execute("theme.embellishment", &json!({"level": "high"})).unwrap_err();
    assert!(matches!(&e, EngineError::Disabled { reason, .. } if reason.contains("theme")), "{e}");
    assert_eq!(snapshot(&s), before);
    run(&mut s, "page.add", json!({"name": "Themed"}));
    let ids: Vec<u32> = doc(&s).pages.iter().map(|p| p.id).collect();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": ids[1]}));
    let before = snapshot(&s);
    let e = s.execute("theme.embellishment", &json!({"level": "high", "page": ids[0]})).unwrap_err();
    assert!(matches!(&e, EngineError::Failed { msg, .. } if msg.contains("no theme")), "{e}");
    assert_eq!(snapshot(&s), before);
}

#[test]
fn bad_parameters_are_refused_and_change_nothing() {
    let (mut s, _) = class_on_tidepool(0);
    let before = snapshot(&s);
    for params in [
        json!({}),
        json!({"level": "loud"}),
        json!({"level": 3}),
        json!({"level": "high", "scope": "drawing"}),
        json!({"level": "high", "page": 99}),
        json!({"level": "high", "page": 1, "scope": "all"}),
        json!({"level": "high", "levels": 1}),
    ] {
        let e = s.execute("theme.embellishment", &params).unwrap_err();
        assert!(matches!(e, EngineError::BadParams { .. }), "{params}: {e}");
    }
    assert_eq!(snapshot(&s), before);
}

#[test]
fn the_command_is_in_the_registry_under_design_variants() {
    let spec = diacraft_engine::command_specs().iter().find(|c| c.id == "theme.embellishment").unwrap_or_else(|| panic!("not registered"));
    assert_eq!((spec.label, spec.menu.to_vec()), ("Embellishment", vec!["Design", "Variants"]));
    let s = Session::isolated();
    assert!(!s.commands().into_iter().find(|c| c.id == "theme.embellishment").unwrap().enabled, "needs a themed page");
}

// ---- files --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_level_comes_back_from_both_formats() {
    let (mut s, class) = class_on_tidepool(0);
    run(&mut s, "theme.embellishment", json!({"level": "high"}));
    let [_, band, _, _] = parts(&s, class);
    let colour = drawn(&s, band, "FillForegnd");
    let dir = Dir::new();
    for name in ["drawing.vsdx", "drawing.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        assert_eq!(page_level(&t, 1).as_deref(), Some("3"), "{name}");
        assert_eq!(drawn(&t, band, "FillForegnd"), colour, "{name}");
        assert_eq!(listed_levels(&mut t), [json!("high")], "{name}");
    }
}
