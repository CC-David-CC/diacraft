//! The Variants menu's Effects and Connectors: `theme.effects` and
//! `theme.connectors` through `Session::execute`, the one theme part a page with another theme's lists is kept in, and what a save writes.
//! The drawings and the theme parts are made in code; no file from another application is used.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{Cell, CellName, Document, Owner, Theme, Value as CellValue};
use diacraft_engine::theme::{self, CatalogueTheme};
use diacraft_engine::{EngineError, Session};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell};
use diacraft_testkit::theme::ThemeXml;
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run, snapshot};

// ---- helpers ----------------------------------------------------------------------------------------------------------------------------

/// A drawing with a box whose line, fill and shadow are its style's, so that a theme's lists show in it.
fn session_with_box() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    (s, id)
}

fn themed(variant: u8) -> (Session, u32) {
    let (mut s, id) = session_with_box();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": variant}));
    (s, id)
}

fn look(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

/// The line weight and the shadow, which are the lists' (and not the colours', which the page's colour scheme gives).
fn listed(look: &Value) -> (Value, Value, Value) {
    (look["weight"].clone(), look["rounding"].clone(), look["shadow"].clone())
}

fn numbers(s: &Session, page: u32) -> [u32; 7] {
    theme::selection_of(doc(s), page).unwrap().numbers()
}

fn catalogued(id: &str) -> &'static CatalogueTheme {
    theme::find(id).unwrap()
}

/// The numbers of a part: primary, colour, font, effect and connector.
fn part_numbers(t: &Theme) -> [u32; 5] {
    [&t.theme_scheme_id, &t.color_scheme_id, &t.font_scheme_id, &t.effect_scheme_id, &t.connector_scheme_id]
        .map(|id| id.as_ref().map_or(0, |i| i.scheme_enum))
}

/// The one part of the drawing with these numbers.
fn part(d: &Document, numbers: [u32; 5]) -> Arc<Theme> {
    let found: Vec<Arc<Theme>> = d.themes.iter().filter(|t| part_numbers(t) == numbers).cloned().collect();
    assert_eq!(found.len(), 1, "one part with {numbers:?} among {:?}", d.themes.iter().map(|t| part_numbers(t)).collect::<Vec<_>>());
    found[0].clone()
}

fn disabled_or_failed(e: &EngineError) -> &str {
    match e {
        EngineError::Failed { msg, .. } => msg,
        EngineError::Disabled { reason, .. } => reason,
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

fn set_own(s: &mut Session, place: usize, cells: &[(&str, &str)]) {
    s.edit("Test setup", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(place).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, value) in cells {
            sheet.cells.insert(CellName::new(name), Cell::constant(CellValue::from_text(value)));
        }
        Ok(())
    })
    .unwrap();
}

fn held(s: &Session, id: u32, name: &str) -> Option<String> {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id)?)?;
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-theme-effects-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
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

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The bytes of every theme part of a `.vsdx`, sorted so that two packages can be compared whatever their parts are named.
fn theme_parts(path: &str) -> Vec<Vec<u8>> {
    let package = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    let mut out: Vec<Vec<u8>> =
        package.parts().filter(|name| name.to_ascii_lowercase().contains("/theme/theme")).map(|name| package.part(name).unwrap().to_vec()).collect();
    out.sort();
    out
}

// ----: effects ----------------------------------------------------------------------------------------------------------------------

#[test]
fn effects_of_another_theme_are_written_as_one_part_under_the_pages_own_theme_number() {
    let (mut s, id) = themed(2);
    assert_eq!(numbers(&s, 1), [1001, 1001, 1001, 1001, 1001, 2, 2]);
    let before = (snapshot(&s), look(&mut s, id));
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    assert_eq!(
        (r["scheme"].as_str(), r["pages"].clone(), r["changed_pages"].clone(), r["theme_added"].clone(), r["shapes_linked"].clone()),
        (Some("cinderglow"), json!([1]), json!([1]), json!(true), json!(0)),
        "{r}"
    );
    assert_eq!(numbers(&s, 1), [1001, 1001, 1003, 1001, 1001, 2, 2], "the effect scheme alone");
    let made = part(doc(&s), [1001, 1001, 1001, 1003, 1001]);
    let (own, other) = (&catalogued("tidepool").def.entries, &catalogued("cinderglow").def.entries);
    assert_eq!((&made.entries.effect, &made.entries.line_ex), (&other.effect, &other.line_ex), "Cinderglow's fills, lines and effects");
    assert_eq!((&made.entries.fill_props, &made.entries.fonts), (&other.fill_props, &other.fonts));
    assert_eq!((&made.entries.connector, &made.entries.style_variants), (&own.connector, &own.style_variants), "Tidepool's own");
    assert_eq!(doc(&s).themes.len(), 2, "the theme's part stays beside the copy");
    // The box draws with Cinderglow's line and shadow: what it does in a drawing that took Cinderglow whole, in the same variant.
    let mut whole = session_with_box();
    run(&mut whole.0, "theme.apply", json!({"theme": "cinderglow", "variant": 2}));
    let now = look(&mut s, id);
    assert_eq!(listed(&now), listed(&look(&mut whole.0, whole.1)), "{now}");
    assert_ne!(now["weight"], before.1["weight"], "Cinderglow's lines are heavier than Tidepool's");
    assert_eq!(now["fill"], before.1["fill"], "the colours stay Tidepool's");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Theme Effects"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.0.document);
    assert_eq!(look(&mut s, id), before.1);
    run(&mut s, "edit.redo", json!({}));
    // The same again is no step, and a saved drawing stays saved.
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    let (at, steps) = (snapshot(&s).document, s.history().unwrap().undo_len());
    let r = run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    assert_eq!((r["changed_pages"].clone(), r["theme_added"].clone()), (json!([]), json!(false)));
    assert_eq!((snapshot(&s).document, s.history().unwrap().undo_len()), (at, steps));
    assert!(!s.is_dirty());
}

#[test]
fn going_back_to_the_themes_own_effects_uses_the_part_it_has() {
    let (mut s, id) = themed(2);
    let first = look(&mut s, id);
    run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    let r = run(&mut s, "theme.effects", json!({"scheme": "tidepool"}));
    assert_eq!((r["changed_pages"].clone(), r["theme_added"].clone()), (json!([1]), json!(false)));
    assert_eq!(numbers(&s, 1), [1001, 1001, 1001, 1001, 1001, 2, 2]);
    assert_eq!(doc(&s).themes.len(), 2);
    assert_eq!(look(&mut s, id), first);
    // And the copy is found again, not made again.
    let r = run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    assert_eq!(r["theme_added"], false);
    assert_eq!(doc(&s).themes.len(), 2);
}

#[test]
fn effects_and_connectors_of_two_other_themes_are_in_one_part() {
    let (mut s, _) = themed(0);
    run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    run(&mut s, "theme.connectors", json!({"scheme": "inkstone"}));
    assert_eq!(numbers(&s, 1), [1001, 1001, 1003, 1004, 1001, 0, 0]);
    let made = part(doc(&s), [1001, 1001, 1001, 1003, 1004]);
    assert_eq!(made.entries.effect, catalogued("cinderglow").def.entries.effect);
    assert_eq!(made.entries.connector, catalogued("inkstone").def.entries.connector);
    assert_eq!(made.entries.connector_line_ex, catalogued("inkstone").def.entries.connector_line_ex);
}

#[test]
fn every_page_of_the_scope_takes_the_scheme_in_one_step_and_pages_with_no_theme_are_left() {
    let (mut s, _) = themed(0);
    run(&mut s, "page.add", json!({"name": "Second"}));
    run(&mut s, "page.add", json!({"name": "Plain"}));
    let ids: Vec<u32> = doc(&s).pages.iter().map(|p| p.id).collect();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": ids[1]}));
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "theme.connectors", json!({"scheme": "plumline", "scope": "all"}));
    assert_eq!((r["pages"].clone(), r["changed_pages"].clone()), (json!([ids[0], ids[1]]), json!([ids[0], ids[1]])), "{r}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Theme Connectors"));
    assert_eq!((numbers(&s, ids[0])[3], numbers(&s, ids[1])[3], numbers(&s, ids[2])), (1005, 1005, [0; 7]));
    assert_eq!(doc(&s).themes.len(), 2, "one copy serves both pages");
}

// ----: connectors -------------------------------------------------------------------------------------------------------------------

#[test]
fn connectors_of_another_theme_change_the_connector_and_not_the_box() {
    let (mut s, a) = session_with_box();
    let b = drop_shape(&mut s, "legacy.rectangle", 7.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let c = run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap() as u32;
    let before = (look(&mut s, a), look(&mut s, c));
    let r = run(&mut s, "theme.connectors", json!({"scheme": "inkstone"}));
    assert_eq!(r["changed_pages"], json!([1]));
    assert_eq!(numbers(&s, 1), [1001, 1001, 1001, 1004, 1001, 0, 0]);
    assert_eq!(look(&mut s, a), before.0, "the box is as it was");
    // The connector draws as one does in a drawing that took Inkstone whole.
    let (mut t, a2) = session_with_box();
    let b2 = drop_shape(&mut t, "legacy.rectangle", 7.0, 4.0);
    run(&mut t, "theme.apply", json!({"theme": "inkstone"}));
    let c2 = run(&mut t, "connector.add", json!({"from": {"id": a2}, "to": {"id": b2}}))["id"].as_u64().unwrap() as u32;
    let (now, inkstone) = (look(&mut s, c), look(&mut t, c2));
    let ends =
        |l: &Value| (l["weight"].clone(), l["rounding"].clone(), l["begin_arrow"].clone(), l["end_arrow"].clone(), l["end_arrow_size"].clone());
    assert_eq!(ends(&now), ends(&inkstone), "{now}");
    assert_ne!(ends(&now), ends(&before.1), "Inkstone's connector is not Tidepool's");
}

// ----: a shape's own number ---------------------------------------------------------------------------------------------------------

#[test]
fn a_shapes_own_effect_number_follows_the_page_unless_it_is_locked() {
    let (mut s, a) = session_with_box();
    let b = drop_shape(&mut s, "legacy.rectangle", 7.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    set_own(&mut s, 0, &[("EffectSchemeIndex", "1001"), ("LockThemeEffects", "1"), ("ConnectorSchemeIndex", "1001")]);
    set_own(&mut s, 1, &[("EffectSchemeIndex", "1001"), ("ConnectorSchemeIndex", "1001")]);
    let r = run(&mut s, "theme.effects", json!({"scheme": "plumline"}));
    assert_eq!((r["cells_rewritten"].clone(), r["locked"].clone()), (json!(1), json!(1)), "{r}");
    assert_eq!((held(&s, a, "EffectSchemeIndex").as_deref(), held(&s, b, "EffectSchemeIndex").as_deref()), (Some("1001"), Some("1005")));
    assert_eq!(held(&s, b, "ConnectorSchemeIndex").as_deref(), Some("1001"), "only the effect number is written");
    // The connector lock is the connector number's.
    set_own(&mut s, 0, &[("LockThemeConnectors", "1")]);
    run(&mut s, "theme.connectors", json!({"scheme": "fernwood"}));
    assert_eq!((held(&s, a, "ConnectorSchemeIndex").as_deref(), held(&s, b, "ConnectorSchemeIndex").as_deref()), (Some("1001"), Some("1002")));
    assert_eq!(held(&s, b, "EffectSchemeIndex").as_deref(), Some("1005"));
}

// ---- and the round trips -----------------------------------------------------------------------------------------------------------

/// The root style as a file holds it, as far as a theme goes.
const ROOT: &str = r##"<StyleSheet ID="0" NameU="No Style" Name="No Style"><Cell N="EnableFillProps" V="1"/><Cell N="EnableLineProps" V="1"/><Cell N="EnableTextProps" V="1"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#ffffff"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.01"/></StyleSheet>"##;

/// A `.vsdx` of one page whose sheet selects these five numbers, with this theme part.
fn file(theme_part: &[u8], five: [u32; 5]) -> Vec<u8> {
    let names = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];
    let sheet: String = [cell("PageWidth", "11"), cell("PageHeight", "8.5"), cell("PageScale", "1"), cell("DrawingScale", "1")]
        .into_iter()
        .chain(names.iter().zip(five).map(|(name, n)| cell(name, &n.to_string())))
        .collect();
    VsdxBuilder::new().styles(ROOT).theme(theme_part).page(PageSpec::new(1, "File").sheet(&sheet)).build()
}

#[test]
fn a_part_of_a_file_that_holds_a_mixed_choice_is_saved_as_it_was() {
    // Theme 40, effects 41 and connectors 41 from one part.
    let donor = ThemeXml { scheme: 41, ..ThemeXml::default() }.xml();
    let composite = diacraft_vsdx::compose_theme_part(ThemeXml::default().xml().as_bytes(), Some(donor.as_bytes()), Some(donor.as_bytes())).unwrap();
    let dir = Dir::new();
    let (first, second) = (dir.path("in.vsdx"), dir.path("out.vsdx"));
    std::fs::write(&first, file(&composite, [40, 40, 41, 41, 40])).unwrap();
    let mut s = opened(&first);
    assert_eq!(numbers(&s, 1), [40, 40, 41, 41, 40, 0, 0]);
    run(&mut s, "file.save_as", json!({"path": second}));
    assert_eq!(theme_parts(&second), [composite]);
    assert_eq!(numbers(&opened(&second), 1), [40, 40, 41, 41, 40, 0, 0]);
}

/// A rich effect style of a part another program made: a reflection and a bevel, and XML the reader does not keep.
const RICH: &str = "<a:effectStyle><a:effectLst><a:reflection endPos=\"45000\" algn=\"bl\"/></a:effectLst><a:scene3d><a:camera prst=\"orthographicFront\" zoom=\"80000\"/>\
<a:lightRig rig=\"threePt\" dir=\"t\"/></a:scene3d><a:sp3d><a:bevelT w=\"63500\" h=\"25400\"/></a:sp3d></a:effectStyle>";

#[test]
fn a_page_of_a_files_theme_keeps_its_effects_whole_when_it_takes_other_connectors() {
    let mut x = ThemeXml::default();
    x.effects[0] = RICH.to_owned();
    let own = x.xml();
    let dir = Dir::new();
    let (first, second) = (dir.path("in.vsdx"), dir.path("out.vsdx"));
    std::fs::write(&first, file(own.as_bytes(), [40; 5])).unwrap();
    let mut s = opened(&first);
    let r = run(&mut s, "theme.connectors", json!({"scheme": "inkstone"}));
    assert_eq!(r["theme_added"], true);
    assert_eq!(numbers(&s, 1), [40, 40, 40, 1004, 40, 0, 0]);
    let made = part(doc(&s), [40, 40, 40, 40, 1004]);
    let text = String::from_utf8(made.bytes.to_vec()).unwrap();
    for kept in ["<a:reflection endPos=\"45000\"", "zoom=\"80000\"", "<a:bevelT w=\"63500\""] {
        assert!(text.contains(kept), "{kept}: {text}");
    }
    assert_eq!(made.colors, s.document().unwrap().themes.get(0).unwrap().colors, "the file's colours");
    // The file keeps both parts: its own as it was, and the copy.
    run(&mut s, "file.save_as", json!({"path": second}));
    let parts = theme_parts(&second);
    assert_eq!(parts.len(), 2);
    assert!(parts.contains(&own.into_bytes()));
}

#[test]
fn a_drawing_with_effects_and_connectors_of_other_themes_comes_back_from_both_formats() {
    let (mut s, id) = themed(2);
    run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    run(&mut s, "theme.connectors", json!({"scheme": "inkstone"}));
    let (selected, drawn) = (numbers(&s, 1), look(&mut s, id));
    let held_part = part(doc(&s), [1001, 1001, 1001, 1003, 1004]);
    let dir = Dir::new();
    for name in ["drawing.vsdx", "drawing.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = opened(&path);
        assert_eq!(numbers(&t, 1), selected, "{name}");
        let back = part(doc(&t), [1001, 1001, 1001, 1003, 1004]);
        assert_eq!((back.bytes.as_ref(), &back.entries), (held_part.bytes.as_ref(), &held_part.entries), "{name}");
        assert_eq!(look(&mut t, id), drawn, "{name}");
        // Saved again with no edit, the parts are the same bytes.
        let again = dir.path(&format!("again-{name}"));
        run(&mut t, "file.save_as", json!({"path": again}));
        if name.ends_with(".vsdx") {
            assert_eq!(theme_parts(&again), theme_parts(&path));
        }
        let u = opened(&again);
        assert_eq!(part(doc(&u), [1001, 1001, 1001, 1003, 1004]).bytes, held_part.bytes, "{name}");
    }
}

// ---- a theme's own part gone -------------------------------------------------------------------------------------------------------------

#[test]
fn a_theme_applied_over_a_copy_that_is_all_that_is_left_of_it_brings_its_own_lists_back() {
    // Another program may keep only the parts a page uses: the copy, which carries the theme's number and another theme's effects.
    let (mut s, id) = themed(2);
    let own = look(&mut s, id);
    run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    let copy = part(doc(&s), [1001, 1001, 1001, 1003, 1001]);
    s.edit("Test setup", |d| {
        d.themes = diacraft_doc::SharedVec::from_vec(vec![copy.clone()]);
        Ok(())
    })
    .unwrap();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 2}));
    assert_eq!(numbers(&s, 1), [1001, 1001, 1001, 1001, 1001, 2, 2]);
    assert_eq!(look(&mut s, id), own, "Tidepool's own effects and not the copy's");
    assert_eq!(doc(&s).themes.len(), 2);
}

// ---- refusals ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_page_with_no_theme_is_refused_in_words() {
    let (mut s, _) = session_with_box();
    for command in ["theme.effects", "theme.connectors"] {
        let before = snapshot(&s);
        let e = s.execute(command, &json!({"scheme": "tidepool"})).unwrap_err();
        assert!(disabled_or_failed(&e).contains("no theme"), "{e}");
        assert_eq!(snapshot(&s), before);
    }
    // One page of two has a theme: the other, named, is refused too.
    run(&mut s, "page.add", json!({"name": "Plain"}));
    let plain = doc(&s).pages.iter().nth(1).unwrap().id;
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let before = snapshot(&s);
    let e = s.execute("theme.effects", &json!({"scheme": "plumline", "page": plain})).unwrap_err();
    assert!(disabled_or_failed(&e).contains("no theme"), "{e}");
    assert_eq!(snapshot(&s), before);
}

#[test]
fn bad_parameters_are_refused_and_change_nothing() {
    let (mut s, _) = themed(0);
    let before = snapshot(&s);
    for params in [
        json!({}),
        json!({"scheme": "nope"}),
        json!({"scheme": 3}),
        json!({"scheme": "tidepool", "scope": "some"}),
        json!({"scheme": "tidepool", "page": 99}),
        json!({"scheme": "tidepool", "scope": "all", "page": 1}),
    ] {
        for command in ["theme.effects", "theme.connectors"] {
            let e = s.execute(command, &params).unwrap_err();
            assert!(matches!(e, EngineError::BadParams { .. }), "{command} {params}: {e:?}");
        }
    }
    assert_eq!(snapshot(&s), before);
}

#[test]
fn a_drawing_with_the_most_parts_refuses_the_copy_in_words() {
    let (mut s, _) = themed(0);
    let tiny = Arc::new(diacraft_doc::Theme { part: "x.xml".into(), bytes: Arc::from(&b"<a:theme xmlns:a=\"x\"/>"[..]), ..Default::default() });
    s.edit("Test setup", |d| {
        while d.themes.len() < diacraft_vsdx::MAX_THEMES {
            d.themes.push(tiny.clone());
        }
        Ok(())
    })
    .unwrap();
    let before = snapshot(&s);
    let e = s.execute("theme.effects", &json!({"scheme": "plumline"})).unwrap_err();
    assert!(disabled_or_failed(&e).contains("at most"), "{e}");
    assert_eq!(snapshot(&s), before);
}

// ---- the list, the preview and the registry ----------------------------------------------------------------------------------------------

#[test]
fn theme_list_tells_the_schemes_the_menus_offer_and_what_each_page_selects() {
    let (mut s, _) = themed(0);
    run(&mut s, "page.add", json!({"name": "Plain"}));
    let ids: Vec<u32> = doc(&s).pages.iter().map(|p| p.id).collect();
    run(&mut s, "theme.effects", json!({"scheme": "inkstone", "page": ids[0]}));
    let r = run(&mut s, "theme.list", json!({}));
    let schemes: Vec<(Value, Value, Value, Value)> =
        r["schemes"].as_array().unwrap().iter().map(|e| (e["id"].clone(), e["name"].clone(), e["number"].clone(), e["kind"].clone())).collect();
    // The five themes first, each of kind `theme`. The schemes of kind `scheme` follow (`theme_schemes.rs`).
    let expected: Vec<(Value, Value, Value, Value)> =
        theme::catalogue().iter().map(|t| (json!(t.id), json!(t.name), json!(t.scheme()), json!("theme"))).collect();
    assert_eq!(schemes.iter().take(5).cloned().collect::<Vec<_>>(), expected);
    assert_eq!(schemes.len(), 17);
    assert!(schemes.iter().skip(5).all(|e| e.3 == json!("scheme")), "{schemes:?}");
    assert_eq!(
        r["pages"],
        json!([
            {"page": ids[0], "effects": 1004, "connectors": 1001, "embellishment": "automatic"},
            {"page": ids[1], "effects": 0, "connectors": 0, "embellishment": "automatic"}
        ])
    );
}

#[test]
fn pointing_at_a_scheme_previews_it_and_changes_nothing() {
    let (mut s, id) = themed(2);
    let before = snapshot(&s);
    let mut taken = themed(2);
    run(&mut taken.0, "theme.effects", json!({"scheme": "cinderglow"}));
    let r = run(&mut s, "theme.preview", json!({"effects": "cinderglow", "ids": [id]}));
    assert_eq!((r["preview"].clone(), r["scheme"].clone(), r["changed_pages"].clone()), (json!(true), json!("cinderglow"), json!([1])), "{r}");
    assert_eq!(r["shapes"][0]["line"], look(&mut taken.0, taken.1)["line"]);
    assert_eq!(snapshot(&s), before);
    let r = run(&mut s, "theme.preview", json!({"connectors": "plumline"}));
    assert_eq!(r["scheme"], "plumline");
    assert_eq!(snapshot(&s), before);
    for params in
        [json!({"effects": "cinderglow", "theme": "tidepool"}), json!({"effects": "tidepool", "connectors": "tidepool"}), json!({"effects": "nope"})]
    {
        assert!(matches!(s.execute("theme.preview", &params).unwrap_err(), EngineError::BadParams { .. }), "{params}");
    }
    // The window asks the session the same thing.
    let made = s.preview_theme(1, &theme::PreviewRequest::Connectors { id: "inkstone".to_owned() }).unwrap();
    assert_eq!(theme::selection_of(&made.document, 1).unwrap().connectors, 1004);
}

#[test]
fn the_commands_are_in_the_registry_under_design_variants() {
    let s = Session::isolated();
    for (id, label) in [("theme.effects", "Theme Effects"), ("theme.connectors", "Theme Connectors")] {
        let spec = diacraft_engine::command_specs().iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no {id}"));
        assert_eq!((spec.label, spec.menu.to_vec()), (label, vec!["Design", "Variants"]), "{id}");
        assert!(!s.commands().into_iter().find(|c| c.id == id).unwrap().enabled, "{id} needs a themed page");
    }
}

#[test]
fn a_drawing_with_the_copy_comes_back_from_an_odg_file() {
    let (mut s, _) = themed(2);
    run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    let selected = numbers(&s, 1);
    let held_part = part(doc(&s), [1001, 1001, 1001, 1003, 1001]);
    let dir = Dir::new();
    let path = dir.path("drawing.odg");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut t = opened(&path);
    let page = doc(&t).pages.get(0).unwrap().id;
    assert_eq!(numbers(&t, page), selected);
    assert_eq!(part(doc(&t), [1001, 1001, 1001, 1003, 1001]).bytes, held_part.bytes);
    // A reader numbers the shapes its own way: the one shape of the page draws with the effects it had.
    let shape = doc(&t).page(page).and_then(|p| p.shapes.get(0)).map(|sh| sh.id).unwrap();
    let mut whole = session_with_box();
    run(&mut whole.0, "theme.apply", json!({"theme": "cinderglow", "variant": 2}));
    assert_eq!(look(&mut t, shape)["weight"], look(&mut whole.0, whole.1)["weight"]);
}

#[test]
fn a_page_with_a_custom_colour_set_keeps_it_and_takes_the_lists_from_its_themes_part() {
    // `ColorSchemeIndex` 65535 is a set that a master holds. The copy is made from the part `ThemeIndex` names.
    let own = ThemeXml::default().xml();
    let dir = Dir::new();
    let first = dir.path("in.vsdx");
    std::fs::write(&first, file(own.as_bytes(), [40, 65535, 40, 40, 40])).unwrap();
    let mut s = opened(&first);
    let r = run(&mut s, "theme.connectors", json!({"scheme": "inkstone"}));
    assert_eq!((r["changed_pages"].clone(), r["theme_added"].clone()), (json!([1]), json!(true)), "{r}");
    assert_eq!(numbers(&s, 1), [40, 65535, 40, 1004, 40, 0, 0]);
    let made = part(doc(&s), [40, 40, 40, 40, 1004]);
    assert_eq!(made.colors, doc(&s).themes.get(0).unwrap().colors);
}
