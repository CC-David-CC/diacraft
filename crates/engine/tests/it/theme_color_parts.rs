//! The form a colour set is saved in: on a page with a
//! theme, a copy of the page's theme part with the set's colour scheme, under the set's number and keeping the theme's `vt:themeScheme`; on a page
//! with no theme, the set's own part. The older form, the set's own part beside the theme's, is read as it is and not converted by a save.
//! Everything goes through `Session::execute`; the drawings and the older form are made in code.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, SheetRef, Theme, Value as CellValue, WriteOrigin};
use diacraft_engine::Session;
use diacraft_engine::theme::{self, ColorSet};
use diacraft_opc::{Limits, Package};
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// The light background and the first accent of Fennel Bank (1102) and of Copper Flake (1103), as the approved rows give them.
const FENNEL: (&str, &str) = ("#f3f1df", "#536D46");
const COPPER: (&str, &str) = ("#f5eadf", "#A1543B");

// ---- helpers ----------------------------------------------------------------------------------------------------------------------------

/// `tint` of 40 percent on a colour, each channel in linear light: what the first style of Tidepool's first variant fills with.
fn pale(hex: &str) -> String {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
    let channel = |c: u8| {
        let x = f64::from(c) / 255.0;
        let lin = if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
        let l = lin * 0.4 + 0.6;
        let y = if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
        (y * 255.0).round().clamp(0.0, 255.0) as u8
    };
    format!("#{:02x}{:02x}{:02x}", channel((v >> 16) as u8), channel((v >> 8) as u8), channel(v as u8))
}

fn set(id: &str) -> &'static ColorSet {
    theme::find_color_set(id).unwrap()
}

/// The set's own part, as the catalogue makes it.
fn own_part(id: &str) -> Theme {
    set(id).theme.theme("set.xml")
}

/// The part of a theme of the gallery.
fn theme_part(id: &str) -> Theme {
    theme::find(id).unwrap().theme("theme.xml")
}

/// A box on a page of Tidepool with this variant. The first style of variant 2 fills with the scheme's light colour `lt1`.
fn themed(variant: u8) -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": variant}));
    (s, id)
}

/// Adds a page with a box on it and returns their ids.
fn add_page(s: &mut Session, name: &str) -> (u32, u32) {
    run(s, "page.add", json!({"name": name}));
    let page = doc(s).pages.iter().next_back().unwrap().id;
    let shape = run(s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0}))["id"].as_u64().unwrap() as u32;
    (page, shape)
}

fn look(s: &mut Session, page: u32, id: u32) -> Value {
    let mut look = run(s, "shape.formatting", json!({"ids": [id], "page": page}))["shapes"][0].clone();
    // A file may number a shape anew.
    if let Some(map) = look.as_object_mut() {
        map.remove("id");
    }
    look
}

fn selection(s: &Session, page: u32) -> [u32; 7] {
    theme::selection_of(doc(s), page).unwrap().numbers()
}

/// The numbers of a part: primary (`vt:themeScheme`), colour, font, effect and connector.
fn numbers(t: &Theme) -> [u32; 5] {
    [&t.theme_scheme_id, &t.color_scheme_id, &t.font_scheme_id, &t.effect_scheme_id, &t.connector_scheme_id]
        .map(|id| id.as_ref().map_or(0, |i| i.scheme_enum))
}

/// The numbers of every part of the drawing, in the drawing's order.
fn parts(s: &Session) -> Vec<[u32; 5]> {
    doc(s).themes.iter().map(|t| numbers(t)).collect()
}

/// The one part of the drawing with these numbers.
fn part(d: &Document, wanted: [u32; 5]) -> Arc<Theme> {
    let found: Vec<Arc<Theme>> = d.themes.iter().filter(|t| numbers(t) == wanted).cloned().collect();
    assert_eq!(found.len(), 1, "one part with {wanted:?} among {:?}", d.themes.iter().map(|t| numbers(t)).collect::<Vec<_>>());
    found[0].clone()
}

/// The bytes of every part, sorted, so that two drawings compare whatever their parts are named.
fn part_bytes(s: &Session) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = doc(s).themes.iter().map(|t| t.bytes.to_vec()).collect();
    out.sort();
    out
}

/// The bytes of every theme part of a saved `.vsdx`, sorted.
fn package_parts(path: &str) -> Vec<Vec<u8>> {
    let package = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    let mut out: Vec<Vec<u8>> =
        package.parts().filter(|name| name.to_ascii_lowercase().contains("/theme/theme")).map(|name| package.part(name).unwrap().to_vec()).collect();
    out.sort();
    out
}

/// What a colour scheme of a part holds, as text so that two parts compare: its number and `schemeGUID`, the twelve slots, the background and the
/// colour variants.
fn colours_of(t: &Theme) -> String {
    format!("{:?}", (&t.color_scheme_id, &t.slots, &t.colors, t.entries.background, &t.entries.colour_variants))
}

/// Everything of a part but its colour scheme: the theme's number, the typefaces, the lists of both schemes and the style variants.
fn all_but_colours(t: &Theme) -> String {
    let ids = (&t.theme_scheme_id, &t.font_scheme_id, &t.effect_scheme_id, &t.connector_scheme_id);
    let effects = (&t.entries.effect, &t.entries.line_ex, &t.entries.fill_props, &t.entries.fonts);
    let connectors = (&t.entries.connector, &t.entries.connector_line_ex, &t.entries.connector_fonts);
    format!("{:?}", (ids, &t.major_font, &t.minor_font, effects, connectors, &t.entries.style_variants))
}

/// Gives page `page` a set in the older form, as the writer of the base of this change made it: the set's own part joins the drawing and the page's
/// `ColorSchemeIndex` and `VariationColorIndex` take the set's number and 0 (as it was).
fn give_older_form(s: &mut Session, page: u32, id: &str) {
    let found = set(id);
    let new = Arc::new(diacraft_vsdx::read_theme_part(&format!("theme{}.xml", found.scheme()), &found.theme.bytes));
    s.edit("Test setup", |d| {
        if !d.themes.iter().any(|t| t.bytes == new.bytes) {
            d.themes.push(new.clone());
        }
        let writes = [("ColorSchemeIndex", found.scheme().to_string()), ("VariationColorIndex", "0".to_owned())]
            .into_iter()
            .map(|(name, value)| CellWrite {
                addr: CellAddr::direct(name),
                edit: CellEdit::Value(CellValue::from_text(&value)),
                origin: WriteOrigin::Drawing,
            })
            .collect();
        d.write_cells(&SheetRef::Page(page), writes).unwrap();
        Ok(())
    })
    .unwrap();
}

fn undo_len(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

// ---- the one-part form -------------------------------------------------------------------------------------------------------------------

#[test]
fn a_set_on_a_themed_page_is_kept_in_one_copy_of_the_theme_part() {
    let (mut s, id) = themed(2);
    let before = look(&mut s, 1, id);
    assert_eq!(before["fill"], "#ffffff", "Tidepool's light colour: {before}");
    let r = run(&mut s, "theme.color_set", json!({"set": "fennel_bank"}));
    assert_eq!(r["theme_added"], true, "{r}");
    assert_eq!(selection(&s, 1), [1001, 1102, 1001, 1001, 1001, 0, 2]);
    // The theme's own part and one copy of it: no part of the set's own beside it.
    assert_eq!(parts(&s), [[1001; 5], [1001, 1102, 1001, 1001, 1001]]);
    let copy = part(doc(&s), [1001, 1102, 1001, 1001, 1001]);
    assert_eq!(colours_of(&copy), colours_of(&own_part("fennel_bank")), "the colour scheme is the set's, whole");
    assert_eq!(copy.colors.as_ref().unwrap().name, "Fennel Bank");
    assert_eq!(all_but_colours(&copy), all_but_colours(&theme_part("tidepool")), "everything else is the theme's");
    // A list entry that names `lt1` is the set's light colour, as the copy's colour scheme says.
    assert_eq!(look(&mut s, 1, id)["fill"], FENNEL.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(parts(&s), [[1001; 5]]);
    assert_eq!(look(&mut s, 1, id), before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(parts(&s), [[1001; 5], [1001, 1102, 1001, 1001, 1001]]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn pages_of_one_theme_and_set_share_one_copy_and_another_set_has_its_own() {
    let (mut s, _) = themed(0);
    let (second, _) = add_page(&mut s, "Second");
    let (third, third_box) = add_page(&mut s, "Third");
    for page in [second, third] {
        run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": page}));
    }
    let set_on = |s: &mut Session, set: &str, page: u32| run(s, "theme.color_set", json!({"set": set, "page": page}))["theme_added"].clone();
    assert_eq!(set_on(&mut s, "fennel_bank", 1), json!(true));
    assert_eq!(set_on(&mut s, "fennel_bank", second), json!(false), "the copy is used again");
    assert_eq!(set_on(&mut s, "copper_flake", third), json!(true));
    let held = [[1001; 5], [1001, 1102, 1001, 1001, 1001], [1001, 1103, 1001, 1001, 1001]];
    assert_eq!(parts(&s), held);
    assert_eq!(look(&mut s, third, third_box)["fill"], pale(COPPER.1));
    // Changing sets back and forth uses the copies the drawing holds, and one call for every page too.
    assert_eq!(set_on(&mut s, "copper_flake", 1), json!(false));
    assert_eq!(set_on(&mut s, "fennel_bank", 1), json!(false));
    let r = run(&mut s, "theme.color_set", json!({"set": "copper_flake", "scope": "all"}));
    assert_eq!(r["theme_added"], false, "{r}");
    assert_eq!(parts(&s), held);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_set_and_the_effects_and_connectors_of_other_schemes_are_in_one_copy() {
    let (mut s, id) = themed(2);
    run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    run(&mut s, "theme.color_set", json!({"set": "fennel_bank"}));
    let copy = part(doc(&s), [1001, 1102, 1001, 1003, 1001]);
    assert_eq!(colours_of(&copy), colours_of(&own_part("fennel_bank")));
    assert_eq!(copy.entries.effect, theme_part("cinderglow").entries.effect, "the page keeps Cinderglow's effects");
    // An effect or connector scheme taken over a set copies the page's part, which has the set's colours.
    run(&mut s, "theme.effects", json!({"scheme": "tidepool"}));
    assert_eq!(colours_of(&part(doc(&s), [1001, 1102, 1001, 1001, 1001])), colours_of(&own_part("fennel_bank")));
    run(&mut s, "theme.connectors", json!({"scheme": "inkstone"}));
    let copy = part(doc(&s), [1001, 1102, 1001, 1001, 1004]);
    assert_eq!(colours_of(&copy), colours_of(&own_part("fennel_bank")));
    assert_eq!(copy.entries.connector, theme_part("inkstone").entries.connector);
    // The page's cells in the order theme, colours, effects, connectors, fonts, both variants.
    assert_eq!(selection(&s, 1), [1001, 1102, 1001, 1004, 1001, 0, 2]);
    assert_eq!(look(&mut s, 1, id)["fill"], FENNEL.0);
    assert!(!parts(&s).iter().any(|n| n[0] == 1102), "no part of the set's own: {:?}", parts(&s));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_set_on_a_page_with_no_theme_is_its_whole_theme_even_beside_a_copy_of_the_set() {
    let (mut s, _) = themed(0);
    run(&mut s, "theme.color_set", json!({"set": "fennel_bank"}));
    let (plain, plain_box) = add_page(&mut s, "Plain");
    let r = run(&mut s, "theme.color_set", json!({"set": "fennel_bank", "page": plain}));
    assert_eq!(r["theme_added"], true, "{r}");
    assert_eq!(selection(&s, plain), [1102, 1102, 1102, 1102, 1102, 0, 0]);
    assert_eq!(parts(&s), [[1001; 5], [1001, 1102, 1001, 1001, 1001], [1102; 5]]);
    assert!(part(doc(&s), [1102; 5]).bytes == set("fennel_bank").theme.bytes, "the set's own part, byte for byte");
    assert_eq!(look(&mut s, plain, plain_box)["fill"], pale(FENNEL.1));
    // The other way round: the set's own part first, and then a copy whose colours are those.
    let mut t = blank_session();
    run(&mut t, "theme.color_set", json!({"set": "fennel_bank"}));
    let (themed_page, _) = add_page(&mut t, "Themed");
    run(&mut t, "theme.apply", json!({"theme": "tidepool", "page": themed_page}));
    run(&mut t, "theme.color_set", json!({"set": "fennel_bank", "page": themed_page}));
    assert_eq!(parts(&t), [[1102; 5], [1001; 5], [1001, 1102, 1001, 1001, 1001]]);
    assert_eq!(check_session(&t), Ok(()));
}

#[test]
fn a_themed_page_whose_theme_the_drawing_holds_no_part_of_takes_the_sets_own_part() {
    // A file of another program can select a theme it holds no part of: there is nothing to copy, and the set's part answers its colours.
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 3.0, 4.0);
    s.edit("Test setup", |d| {
        let writes = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"]
            .into_iter()
            .map(|name| CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Value(CellValue::from_text("40")), origin: WriteOrigin::Drawing })
            .collect();
        d.write_cells(&SheetRef::Page(1), writes).unwrap();
        Ok(())
    })
    .unwrap();
    run(&mut s, "theme.color_set", json!({"set": "fennel_bank"}));
    assert_eq!(parts(&s), [[1102; 5]]);
    assert_eq!(selection(&s, 1), [40, 1102, 40, 40, 40, 0, 0]);
}

#[test]
fn a_theme_applied_over_a_set_copy_that_is_all_that_is_left_shows_the_themes_own_colours() {
    let (mut s, id) = themed(2);
    let own = look(&mut s, 1, id);
    run(&mut s, "theme.color_set", json!({"set": "fennel_bank"}));
    let copy = part(doc(&s), [1001, 1102, 1001, 1001, 1001]);
    s.edit("Test setup", |d| {
        d.themes = diacraft_doc::SharedVec::from_vec(vec![copy.clone()]);
        Ok(())
    })
    .unwrap();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 2}));
    assert_eq!(selection(&s, 1), [1001, 1001, 1001, 1001, 1001, 2, 2]);
    assert_eq!(parts(&s), [[1001, 1102, 1001, 1001, 1001], [1001; 5]]);
    assert_eq!(look(&mut s, 1, id), own, "the lists answer from the part with the page's colours, not from the first");
}

#[test]
fn a_custom_set_keeps_its_own_part_numbered_65535() {
    let (mut s, _) = themed(0);
    run(&mut s, "theme.color_set", json!({"set": "fennel_bank"}));
    let colours = json!({"accent1": "#112233", "accent2": "#223344", "accent3": "#334455", "accent4": "#445566", "accent5": "#556677",
        "accent6": "#667788", "dark": "#000011", "light": "#FFFFEE", "background": "#F0F0F0"});
    run(&mut s, "theme.colors_new", json!({"name": "Harbour", "colors": colours}));
    assert_eq!(selection(&s, 1)[1], 65_535);
    assert_eq!(parts(&s), [[1001; 5], [1001, 1102, 1001, 1001, 1001], [1001, 65_535, 1001, 1001, 1001]]);
    let r = run(&mut s, "theme.color_set", json!({"set": "fennel_bank"}));
    assert_eq!(r["theme_added"], false, "the copy of the set is there: {r}");
    assert_eq!(parts(&s).len(), 3);
}

// ---- the older form ----------------------------------------------------------------------------------------------------------------------

/// Two pages in the older form: one whose box fills with `lt1` (variant 2) and holds Fennel Bank, one whose box fills with a tint (variant 0) and holds
/// Copper Flake. Returns the session and the pages with their boxes.
fn older_drawing() -> (Session, [(u32, u32); 2]) {
    let (mut s, a) = themed(2);
    let (second, b) = add_page(&mut s, "Second");
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": second}));
    give_older_form(&mut s, 1, "fennel_bank");
    give_older_form(&mut s, second, "copper_flake");
    (s, [(1, a), (second, b)])
}

#[test]
fn a_drawing_in_the_older_form_opens_with_the_same_colours_and_a_save_does_not_convert_it() {
    let dir = Dir::new();
    let (mut s, shapes) = older_drawing();
    assert_eq!(parts(&s), [[1001; 5], [1102; 5], [1103; 5]]);
    let looks: Vec<Value> = shapes.iter().map(|(page, id)| look(&mut s, *page, *id)).collect();
    // As the older form drew: a list entry that names `lt1` reads the theme's part, and a shape's own colours are the set's.
    assert_eq!(looks[0]["fill"], "#ffffff", "{}", looks[0]);
    assert_eq!(looks[1]["fill"], pale(COPPER.1), "{}", looks[1]);
    let selected: Vec<[u32; 7]> = shapes.iter().map(|(page, _)| selection(&s, *page)).collect();
    for extension in ["vsdx", "diacraft"] {
        let path = dir.path(&format!("older.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        assert_eq!(part_bytes(&t), part_bytes(&s), "{extension}: the parts are those that were saved");
        let read: Vec<u32> = doc(&t).pages.iter().map(|p| p.id).collect();
        for (k, page) in read.iter().enumerate() {
            assert_eq!(selection(&t, *page), selected[k], "{extension}");
            let id = doc(&t).page(*page).unwrap().shapes.get(0).unwrap().id;
            assert_eq!(look(&mut t, *page, id), looks[k], "{extension}: page {page}");
        }
        // A second save of what was read writes the same parts: nothing is converted.
        let again = dir.path(&format!("again.{extension}"));
        run(&mut t, "file.save_as", json!({"path": again}));
        let mut u = Session::isolated();
        run(&mut u, "file.open", json!({"path": again}));
        assert_eq!(part_bytes(&u), part_bytes(&s), "{extension}");
        if extension == "vsdx" {
            assert_eq!(package_parts(&again), package_parts(&path));
        }
    }
}

#[test]
fn a_page_in_the_older_form_moves_to_one_part_only_when_an_edit_asks_for_a_part() {
    let (mut s, [(_, id), _]) = older_drawing();
    let held = part_bytes(&s);
    // The set the page has, pressed again, is no step and adds nothing.
    let steps = undo_len(&s);
    let r = run(&mut s, "theme.color_set", json!({"set": "fennel_bank", "page": 1}));
    assert_eq!((r["changed_pages"].clone(), r["theme_added"].clone()), (json!([]), json!(false)), "{r}");
    assert_eq!((undo_len(&s), part_bytes(&s)), (steps, held.clone()));
    // An effect scheme asks for a part: one that holds the page's colours with the new effects.
    run(&mut s, "theme.effects", json!({"scheme": "cinderglow", "page": 1}));
    let copy = part(doc(&s), [1001, 1102, 1001, 1003, 1001]);
    assert_eq!(colours_of(&copy), colours_of(&own_part("fennel_bank")));
    assert_eq!(copy.entries.effect, theme_part("cinderglow").entries.effect);
    assert_eq!(look(&mut s, 1, id)["fill"], FENNEL.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(part_bytes(&s), held);
    // Another set, and back: the page's theme copied with each set. The sets' own parts stay as they were.
    run(&mut s, "theme.color_set", json!({"set": "copper_flake", "page": 1}));
    assert_eq!(colours_of(&part(doc(&s), [1001, 1103, 1001, 1001, 1001])), colours_of(&own_part("copper_flake")));
    run(&mut s, "theme.color_set", json!({"set": "fennel_bank", "page": 1}));
    assert_eq!(colours_of(&part(doc(&s), [1001, 1102, 1001, 1001, 1001])), colours_of(&own_part("fennel_bank")));
    assert_eq!(look(&mut s, 1, id)["fill"], FENNEL.0);
    for bytes in held {
        assert!(doc(&s).themes.iter().any(|t| t.bytes.to_vec() == bytes), "a part of the older drawing was changed or dropped");
    }
    assert_eq!(check_session(&s), Ok(()));
}

// ---- the caps of a drawing --------------------------------------------------------------------------------------------------------------

#[test]
fn every_colour_set_over_every_theme_fits_the_caps_of_a_drawing() {
    // A copy for each theme and set is more parts than the older form's one part for each, within what a drawing holds.
    let (mut s, id) = themed(0);
    for theme in theme::catalogue() {
        run(&mut s, "theme.apply", json!({"theme": theme.id}));
        for set in theme::color_sets() {
            run(&mut s, "theme.color_set", json!({"set": set.id()}));
        }
    }
    assert_eq!(parts(&s).len(), theme::catalogue().len() * (1 + theme::color_sets().len()));
    assert_eq!(selection(&s, 1)[1], theme::color_sets().last().unwrap().scheme());
    assert!(look(&mut s, 1, id)["fill"].is_string());
    assert_eq!(check_session(&s), Ok(()));
}

// ---- saving ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_copies_and_the_cells_come_back_from_vsdx_and_diacraft_files() {
    let dir = Dir::new();
    let (mut s, a) = themed(2);
    let (second, b) = add_page(&mut s, "Second");
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": second}));
    run(&mut s, "theme.color_set", json!({"set": "fennel_bank", "page": 1}));
    run(&mut s, "theme.color_set", json!({"set": "copper_flake", "page": second}));
    run(&mut s, "theme.effects", json!({"scheme": "cinderglow", "page": second}));
    assert!(!parts(&s).iter().any(|n| n[0] != 1001), "every part keeps the theme's number: {:?}", parts(&s));
    let looks = [look(&mut s, 1, a), look(&mut s, second, b)];
    let selected = [selection(&s, 1), selection(&s, second)];
    for extension in ["vsdx", "diacraft"] {
        let path = dir.path(&format!("copies.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        assert_eq!(part_bytes(&t), part_bytes(&s), "{extension}");
        let read: Vec<u32> = doc(&t).pages.iter().map(|p| p.id).collect();
        for (k, page) in read.iter().enumerate() {
            assert_eq!(selection(&t, *page), selected[k], "{extension}");
            let id = doc(&t).page(*page).unwrap().shapes.get(0).unwrap().id;
            assert_eq!(look(&mut t, *page, id), looks[k], "{extension}: page {page}");
        }
        assert_eq!(check_session(&t), Ok(()), "{extension}");
        if extension == "vsdx" {
            assert_eq!(package_parts(&path), part_bytes(&s));
        }
    }
}
