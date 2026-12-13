//! Custom theme colour sets:
//! `theme.colors_new`, `theme.colors_edit`, `theme.colors_duplicate` and `theme.colors_delete`, a set applied by `theme.color_set`, and what a save
//! keeps of one. A set is a hidden master that holds its colours and a theme part numbered 65535 that names the master by its `UniqueID`. The
//! drawings are made in code; no file from another application is used.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_color::SchemeSlot;
use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Master, Owner, Row, SectionKey, Theme, Value as CellValue};
use diacraft_engine::theme;
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell};
use diacraft_testkit::theme::ThemeXml;
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run, snapshot};

// ---- helpers ----------------------------------------------------------------------------------------------------------------------------

/// The `User` rows of a custom set's master, in the order the tests give their values: the nine colours, then the seven variant colours.
const ROWS: [&str; 16] = [
    "msvThemeDarkColor",
    "msvThemeLightColor",
    "msvThemeAccentColor",
    "msvThemeAccentColor2",
    "msvThemeAccentColor3",
    "msvThemeAccentColor4",
    "msvThemeAccentColor5",
    "msvThemeAccentColor6",
    "msvThemeBackgroundColor",
    "msvThemeVariantColor1",
    "msvThemeVariantColor2",
    "msvThemeVariantColor3",
    "msvThemeVariantColor4",
    "msvThemeVariantColor5",
    "msvThemeVariantColor6",
    "msvThemeVariantColor7",
];

/// The colours as the command takes them.
fn harbour() -> Value {
    json!({
        "accent1": "#112233", "accent2": "#223344", "accent3": "#334455", "accent4": "#445566", "accent5": "#556677", "accent6": "#667788",
        "dark": "#000011", "light": "#FFFFEE", "background": "#F0F0F0",
    })
}

fn meadow() -> Value {
    json!({
        "accent1": "#1A5A1A", "accent2": "#2B6B2B", "accent3": "#3C7C3C", "accent4": "#4D8D4D", "accent5": "#5E9E5E", "accent6": "#6FAF6F",
        "dark": "#001100", "light": "#EEFFEE", "background": "#E0F0E0",
    })
}

/// What the master of holds, in the order of [`ROWS`]: the variant colours are Accent 1 to Accent 6 and Dark.
const HARBOUR_ROWS: [&str; 16] = [
    "#000011", "#FFFFEE", "#112233", "#223344", "#334455", "#445566", "#556677", "#667788", "#F0F0F0", "#112233", "#223344", "#334455", "#445566",
    "#556677", "#667788", "#000011",
];

/// A drawing with a box, themed.
fn themed() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 1}));
    (s, id)
}

/// [`themed`] with the box's fill picked as Accent 3 of the theme.
fn themed_with_pick() -> (Session, u32) {
    let (mut s, id) = themed();
    run(&mut s, "shape.format", json!({"ids": [id], "fill": "theme:accent3"}));
    (s, id)
}

fn new_set(s: &mut Session, name: &str, colours: Value) -> Value {
    run(s, "theme.colors_new", json!({"name": name, "colors": colours}))
}

fn look(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

fn fill(s: &mut Session, id: u32) -> String {
    look(s, id)["fill"].as_str().unwrap_or_default().to_owned()
}

fn master<'a>(d: &'a Document, name: &str) -> &'a Master {
    d.masters.iter().map(Arc::as_ref).find(|m| m.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no master {name}"))
}

fn has_master(d: &Document, name: &str) -> bool {
    d.masters.iter().any(|m| m.name_u.as_deref() == Some(name))
}

/// The value of the `User` row `row` of the master's one shape.
fn user(m: &Master, row: &str) -> String {
    let shape = m.shapes.get(0).unwrap();
    let section = shape.sheet.section(&SectionKey::new("User", None)).unwrap();
    let found = section.rows.iter().find(|r| r.name.as_deref() == Some(row)).unwrap_or_else(|| panic!("no row {row}"));
    found.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn rows_of(m: &Master) -> Vec<String> {
    ROWS.iter().map(|row| user(m, row)).collect()
}

/// The theme parts whose colour scheme is numbered 65535.
fn custom_parts(d: &Document) -> Vec<Arc<Theme>> {
    d.themes.iter().filter(|t| t.color_scheme_id.as_ref().is_some_and(|i| i.scheme_enum == 65_535)).cloned().collect()
}

/// The one part that stands for the set whose master is `name`.
fn part_of(d: &Document, name: &str) -> Arc<Theme> {
    let guid = master(d, name).unique_id.clone().unwrap();
    let found: Vec<Arc<Theme>> = custom_parts(d)
        .into_iter()
        .filter(|t| t.color_scheme_id.as_ref().and_then(|i| i.scheme_guid.as_deref()).is_some_and(|g| g.eq_ignore_ascii_case(&guid)))
        .collect();
    assert_eq!(found.len(), 1, "one part for {name}");
    found[0].clone()
}

fn colour(t: &Theme, slot: SchemeSlot) -> String {
    let c = t.slot_colour(slot).unwrap();
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

fn page_cell(d: &Document, page: u32, name: &str) -> (Option<String>, String) {
    let cell = d.page(page).unwrap().sheet.cell(name).unwrap_or_else(|| panic!("page {page} holds no {name}"));
    let formula = match &cell.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    };
    (formula, cell.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default())
}

fn numbers(s: &Session, page: u32) -> [u32; 7] {
    theme::selection_of(doc(s), page).unwrap().numbers()
}

fn undo_len(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

fn custom_sets(s: &mut Session) -> Vec<Value> {
    run(s, "theme.list", json!({}))["custom_sets"].as_array().expect("theme.list names the custom sets").clone()
}

fn set_names(s: &mut Session) -> Vec<String> {
    custom_sets(s).iter().map(|e| e["name"].as_str().unwrap().to_owned()).collect()
}

fn page_json(s: &mut Session, page: u32) -> Value {
    run(s, "theme.list", json!({"page": page}))["page"].clone()
}

/// The top swatch of each column of the palette of page `page`, as (slot, colour).
fn swatches(s: &mut Session, page: u32) -> Vec<(String, String)> {
    let p = run(s, "theme.colors", json!({"page": page}));
    p["theme_colors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["slot"].as_str().unwrap().to_owned(), c["swatches"][0]["hex"].as_str().unwrap().to_owned()))
        .collect()
}

fn words(e: &EngineError) -> &str {
    match e {
        EngineError::Failed { msg, .. } | EngineError::BadParams { msg, .. } => msg,
        EngineError::Disabled { reason, .. } => reason,
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let e = s.execute(command, &params).unwrap_err();
    assert_eq!(snapshot(s), before, "{command} {params}: nothing changed");
    words(&e).to_owned()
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

fn held(s: &Session, id: u32, name: &str) -> (Option<String>, Option<String>) {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    let cell = shape.sheet.cell(name);
    let formula = cell.and_then(|c| match &c.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    });
    (formula, cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()))
}

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-theme-custom-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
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

/// A master's name, its universal name, its identity, its attributes and its rows.
type Kept = (Option<String>, Option<String>, Option<String>, Vec<Option<String>>, Vec<String>);

/// What a master of a set holds that a save must keep.
fn kept(m: &Master) -> Kept {
    let attrs = ["Hidden", "MasterType", "IconUpdate", "MatchByName"].map(|a| m.raw.get(a).map(str::to_owned)).to_vec();
    let mut rows = rows_of(m);
    rows.push(user(m, "msvThemeInfo"));
    rows.push(user(m, "msvThemeType"));
    (m.name.as_deref().map(str::to_owned), m.name_u.as_deref().map(str::to_owned), m.unique_id.as_deref().map(str::to_owned), attrs, rows)
}

/// The part of the new set `Harbour`: the set's colours, the master's identity, and everything else of the page's theme part `own`.
fn check_the_part(part: &Theme, own: &Theme, guid: &str) {
    assert_eq!(part.color_scheme_id.as_ref().and_then(|i| i.scheme_guid.as_deref()), Some(guid));
    assert_eq!((colour(part, SchemeSlot::Accent3), colour(part, SchemeSlot::Dk1)), ("#334455".to_owned(), "#000011".to_owned()));
    assert_eq!(colour(part, SchemeSlot::Lt1), "#FFFFEE");
    assert_eq!(part.entries.background.map(|c| (c.r, c.g, c.b)), Some((0xF0, 0xF0, 0xF0)));
    // The theme's own colours stay where the set has none.
    for slot in [SchemeSlot::Dk2, SchemeSlot::Lt2, SchemeSlot::Hlink, SchemeSlot::FolHlink] {
        assert_eq!(colour(part, slot), colour(own, slot), "{slot:?}");
    }
    let text = String::from_utf8(part.bytes.to_vec()).unwrap();
    assert!(!text.contains("variationClrSchemeLst"), "no colour variants: {text}");
    assert!(part.entries.colour_variants.is_empty());
    // A copy of the page's theme part: everything else of it is there.
    assert_eq!(part.entries.effect, own.entries.effect);
    assert_eq!(part.entries.connector, own.entries.connector);
    assert_eq!(part.entries.style_variants, own.entries.style_variants);
    assert_eq!(
        (&part.entries.line_ex, &part.entries.fill_props, &part.entries.fonts),
        (&own.entries.line_ex, &own.entries.fill_props, &own.entries.fonts)
    );
    assert_eq!((&part.major_font, &part.minor_font), (&own.major_font, &own.minor_font));
    for id in [&part.theme_scheme_id, &part.font_scheme_id, &part.effect_scheme_id, &part.connector_scheme_id] {
        assert_eq!(id.as_ref().map(|i| i.scheme_enum), Some(1001));
    }
    for element in ["variationStyleSchemeLst", "objectDefaults", "extraClrSchemeLst", "fmtConnectorScheme", "fontStylesGroup"] {
        assert!(text.contains(element), "{element}: {text}");
    }
}

#[test]
fn a_new_set_is_a_hidden_master_a_part_numbered_65535_and_the_pages_cells() {
    let (mut s, id) = themed_with_pick();
    let own = doc(&s).themes.get(0).unwrap().clone();
    let before = (snapshot(&s), fill(&mut s, id));
    let steps = undo_len(&s);
    let r = new_set(&mut s, "Harbour", harbour());
    assert_eq!(
        (r["name"].as_str(), r["id"].as_str(), r["pages"].clone(), r["changed_pages"].clone(), r["theme_added"].clone()),
        (Some("Harbour"), Some("custom:Harbour"), json!([1]), json!([1]), json!(true)),
        "{r}"
    );

    let m = master(doc(&s), "Harbour");
    let attrs = ["Hidden", "MasterType", "IconUpdate", "MatchByName"].map(|a| m.raw.get(a));
    assert_eq!(attrs, [Some("1"), Some("2"), Some("0"), Some("0")]);
    assert_eq!(m.name.as_deref(), Some("Harbour"));
    let guid = m.unique_id.clone().unwrap();
    assert!(guid.starts_with('{') && guid.ends_with('}') && guid.len() == 38, "{guid}");
    assert_eq!(m.shapes.len(), 1);
    let section = m.shapes.get(0).unwrap().sheet.section(&SectionKey::new("User", None)).unwrap();
    assert_eq!(section.rows.len(), 18);
    assert_eq!(rows_of(m), HARBOUR_ROWS);
    assert_eq!((user(m, "msvThemeInfo"), user(m, "msvThemeType")), ("16".to_owned(), "0".to_owned()));

    assert_eq!(custom_parts(doc(&s)).len(), 1);
    check_the_part(&part_of(doc(&s), "Harbour"), &own, &guid);

    assert_eq!(numbers(&s, 1), [1001, 65_535, 1001, 1001, 1001, 0, 1]);
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex"), (Some("USE(\"Harbour\")+65281".to_owned()), "65535".to_owned()));
    assert_eq!(fill(&mut s, id), "#334455", "a shape filled with Accent 3");
    assert_eq!(undo_len(&s), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("New Theme Colors"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.0.document);
    assert_eq!(fill(&mut s, id), before.1);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(fill(&mut s, id), "#334455");
}

#[test]
fn the_palette_and_the_list_show_the_sets_colours() {
    let (mut s, _) = themed();
    assert_eq!(custom_sets(&mut s), Vec::<Value>::new());
    assert_eq!(page_json(&mut s, 1)["custom_colors"], Value::Null);
    new_set(&mut s, "Harbour", harbour());
    let shown = swatches(&mut s, 1);
    let of = |name: &str| shown.iter().find(|(slot, _)| slot == name).map(|(_, hex)| hex.clone()).unwrap();
    assert_eq!((of("light"), of("dark")), ("#ffffee".to_owned(), "#000011".to_owned()));
    assert_eq!((of("accent1"), of("accent6")), ("#112233".to_owned(), "#667788".to_owned()));
    let variants: Vec<String> =
        run(&mut s, "theme.colors", json!({}))["variant_colors"].as_array().unwrap().iter().map(|v| v["hex"].as_str().unwrap().to_owned()).collect();
    assert_eq!(variants, ["#112233", "#223344", "#334455", "#445566", "#556677", "#667788", "#000011"]);
    assert_eq!(
        custom_sets(&mut s),
        [json!({
            "id": "custom:Harbour",
            "name": "Harbour",
            "colours": {
                "accents": ["#112233", "#223344", "#334455", "#445566", "#556677", "#667788"],
                "dark": "#000011", "light": "#ffffee", "background": "#f0f0f0",
            },
        })]
    );
    let page = page_json(&mut s, 1);
    assert_eq!((page["custom_colors"].clone(), page["color_set"].clone(), page["theme"].clone()), (json!("Harbour"), Value::Null, json!("custom")));
    assert_eq!(page["layout_theme"], "tidepool");
}

#[test]
fn a_new_shape_on_the_page_takes_the_sets_colours() {
    let (mut s, first) = themed();
    new_set(&mut s, "Harbour", harbour());
    let new = drop_shape(&mut s, "legacy.rectangle", 7.0, 4.0);
    assert_eq!(look(&mut s, new)["fill"], look(&mut s, first)["fill"]);
    assert_eq!(held(&s, new, "ColorSchemeIndex"), (None, None), "the shape reads the page");
}

#[test]
fn each_page_draws_the_colours_of_the_set_it_names_and_not_of_the_first_part_numbered_65535() {
    let (mut s, first) = themed_with_pick();
    run(&mut s, "page.add", json!({"name": "Second"}));
    let second = doc(&s).pages.iter().nth(1).unwrap().id;
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": second}));
    let other = run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": second, "x": 3.0, "y": 3.0}))["id"].as_u64().unwrap();
    run(&mut s, "shape.format", json!({"ids": [other], "page": second, "fill": "theme:accent3"}));
    new_set(&mut s, "Harbour", harbour());
    run(&mut s, "theme.colors_new", json!({"name": "Meadow", "colors": meadow(), "page": second}));
    assert_eq!(custom_parts(doc(&s)).len(), 2);
    assert_ne!(master(doc(&s), "Harbour").unique_id, master(doc(&s), "Meadow").unique_id);
    let formatting =
        |s: &mut Session, page: u32, id: u64| run(s, "shape.formatting", json!({"ids": [id], "page": page}))["shapes"][0]["fill"].clone();
    assert_eq!(formatting(&mut s, second, other), "#3c7c3c", "Meadow's Accent 3");
    assert_eq!(fill(&mut s, first), "#334455", "Harbour's Accent 3");
    // The parts in the other order give the same answers.
    s.edit("Test setup", |d| {
        let mut parts: Vec<Arc<Theme>> = d.themes.iter().cloned().collect();
        parts.reverse();
        d.themes = diacraft_doc::SharedVec::from_vec(parts);
        Ok(())
    })
    .unwrap();
    assert_eq!(formatting(&mut s, second, other), "#3c7c3c");
    assert_eq!(fill(&mut s, first), "#334455");
}

#[test]
fn a_set_a_page_uses_is_not_deleted_and_one_no_page_uses_goes_with_its_part_in_one_step() {
    let (mut s, _) = themed();
    new_set(&mut s, "Harbour", harbour());
    let said = refused(&mut s, "theme.colors_delete", json!({"name": "Harbour"}));
    assert!(said.contains("Harbour") && said.contains("page 1"), "{said}");
    new_set(&mut s, "Meadow", meadow());
    let parts = doc(&s).themes.len();
    let before = snapshot(&s);
    let steps = undo_len(&s);
    let r = run(&mut s, "theme.colors_delete", json!({"name": "harbour"}));
    assert_eq!(r["name"], "Harbour", "{r}");
    assert!(!has_master(doc(&s), "Harbour"));
    assert_eq!((custom_parts(doc(&s)).len(), doc(&s).themes.len()), (1, parts - 1));
    assert_eq!(set_names(&mut s), ["Meadow"]);
    assert_eq!(undo_len(&s), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete Theme Colors"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn a_shapes_own_use_of_a_set_keeps_it_from_being_deleted() {
    let (mut s, id) = themed();
    new_set(&mut s, "Harbour", harbour());
    run(&mut s, "theme.color_set", json!({"set": "brine_ledger"}));
    let source = "USE(\"Harbour\")+65281";
    s.edit("Test setup", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        Arc::make_mut(&mut shape.sheet)
            .cells
            .insert(CellName::new("ColorSchemeIndex"), Cell::with_formula(source, Some(CellValue::from_text("65535"))));
        Ok(())
    })
    .unwrap();
    assert!(held(&s, id, "ColorSchemeIndex").0.is_some());
    let said = refused(&mut s, "theme.colors_delete", json!({"name": "Harbour"}));
    assert!(said.contains("page 1"), "{said}");
}

// ---- edit and duplicate -------------------------------------------------------------------------------------------------------------------

#[test]
fn an_edit_rewrites_the_master_and_the_part_and_the_pages_follow() {
    let (mut s, id) = themed_with_pick();
    new_set(&mut s, "Harbour", harbour());
    let guid = master(doc(&s), "Harbour").unique_id.clone();
    let before = snapshot(&s);
    let steps = undo_len(&s);
    let r = run(&mut s, "theme.colors_edit", json!({"name": "Harbour", "new_name": "Quay", "colors": {"accent3": "#ABCDEF", "dark": "#101010"}}));
    assert_eq!((r["name"].as_str(), r["id"].as_str(), r["changed_pages"].clone()), (Some("Quay"), Some("custom:Quay"), json!([1])), "{r}");
    assert!(!has_master(doc(&s), "Harbour"));
    let m = master(doc(&s), "Quay");
    assert_eq!(m.unique_id, guid, "the set keeps its identity");
    assert_eq!(
        rows_of(m),
        [
            "#101010", "#FFFFEE", "#112233", "#223344", "#ABCDEF", "#445566", "#556677", "#667788", "#F0F0F0", "#112233", "#223344", "#ABCDEF",
            "#445566", "#556677", "#667788", "#101010",
        ]
    );
    assert_eq!(custom_parts(doc(&s)).len(), 1);
    let part = part_of(doc(&s), "Quay");
    assert_eq!((colour(&part, SchemeSlot::Accent3), colour(&part, SchemeSlot::Dk1)), ("#ABCDEF".to_owned(), "#101010".to_owned()));
    assert!(String::from_utf8(part.bytes.to_vec()).unwrap().contains("name=\"Quay\""));
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex"), (Some("USE(\"Quay\")+65281".to_owned()), "65535".to_owned()));
    assert_eq!(fill(&mut s, id), "#abcdef");
    assert_eq!(undo_len(&s), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Edit Theme Colors"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    run(&mut s, "edit.redo", json!({}));
    // The same again changes nothing and records nothing.
    let (at, steps) = (snapshot(&s).document, undo_len(&s));
    let r = run(&mut s, "theme.colors_edit", json!({"name": "Quay", "colors": {"accent3": "#abcdef"}, "new_name": "Quay"}));
    assert_eq!(r["changed_pages"], json!([]));
    assert_eq!((snapshot(&s).document, undo_len(&s)), (at, steps));
}

#[test]
fn an_edit_with_no_name_of_the_set_or_with_a_taken_one_is_refused() {
    let (mut s, _) = themed();
    new_set(&mut s, "Harbour", harbour());
    new_set(&mut s, "Meadow", meadow());
    assert!(refused(&mut s, "theme.colors_edit", json!({"name": "Nowhere", "new_name": "X"})).contains("Nowhere"));
    assert!(refused(&mut s, "theme.colors_edit", json!({"name": "Harbour", "new_name": "meadow"})).contains("meadow"));
    assert!(refused(&mut s, "theme.colors_edit", json!({"name": "Harbour"})).contains("new_name"));
}

#[test]
fn a_duplicate_is_a_set_of_its_own_under_the_next_free_name_and_no_page_changes() {
    let (mut s, _) = themed();
    new_set(&mut s, "Harbour", harbour());
    let numbers_before = numbers(&s, 1);
    let steps = undo_len(&s);
    let r = run(&mut s, "theme.colors_duplicate", json!({"name": "Harbour"}));
    assert_eq!((r["name"].as_str(), r["id"].as_str()), (Some("Harbour 2"), Some("custom:Harbour 2")), "{r}");
    assert_eq!(undo_len(&s), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Duplicate Theme Colors"));
    assert_eq!(rows_of(master(doc(&s), "Harbour 2")), HARBOUR_ROWS);
    assert_ne!(master(doc(&s), "Harbour 2").unique_id, master(doc(&s), "Harbour").unique_id);
    assert_eq!(colour(&part_of(doc(&s), "Harbour 2"), SchemeSlot::Accent3), "#334455");
    assert_eq!(custom_parts(doc(&s)).len(), 2);
    assert_eq!(numbers(&s, 1), numbers_before);
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex").0.as_deref(), Some("USE(\"Harbour\")+65281"));
    assert_eq!(run(&mut s, "theme.colors_duplicate", json!({"name": "Harbour 2"}))["name"], "Harbour 3");
    assert_eq!(set_names(&mut s), ["Harbour", "Harbour 2", "Harbour 3"]);
    assert_eq!(check_session(&s), Ok(()));
}

// ---- applying a set ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_set_of_the_drawing_is_applied_previewed_and_left_by_the_commands_for_colour_sets_and_themes() {
    let (mut s, id) = themed_with_pick();
    new_set(&mut s, "Harbour", harbour());
    new_set(&mut s, "Meadow", meadow());
    assert_eq!(fill(&mut s, id), "#3c7c3c");
    // A preview changes nothing.
    let before = snapshot(&s);
    let r = run(&mut s, "theme.preview", json!({"color_set": "custom:Harbour", "ids": [id]}));
    assert_eq!((r["preview"].clone(), r["color_set"].clone()), (json!(true), json!("custom:Harbour")), "{r}");
    assert_eq!(r["shapes"][0]["fill"], "#334455", "{r}");
    assert_eq!(snapshot(&s), before);
    // Between two custom sets the number stays and the name changes.
    let parts = doc(&s).themes.len();
    let steps = undo_len(&s);
    let r = run(&mut s, "theme.color_set", json!({"set": "custom:harbour"}));
    assert_eq!(
        (r["color_set"].clone(), r["changed_pages"].clone(), r["theme_added"].clone()),
        (json!("custom:Harbour"), json!([1]), json!(false)),
        "{r}"
    );
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex"), (Some("USE(\"Harbour\")+65281".to_owned()), "65535".to_owned()));
    assert_eq!((fill(&mut s, id), doc(&s).themes.len(), undo_len(&s)), ("#334455".to_owned(), parts, steps + 1));
    // The same again is no step.
    let r = run(&mut s, "theme.color_set", json!({"set": "custom:Harbour"}));
    assert_eq!((r["changed_pages"].clone(), undo_len(&s)), (json!([]), steps + 1));
    // A built-in set, a theme and no theme each leave no formula behind.
    run(&mut s, "theme.color_set", json!({"set": "brine_ledger"}));
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex").0, None);
    run(&mut s, "theme.color_set", json!({"set": "custom:Harbour"}));
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex"), (None, "1002".to_owned()));
    run(&mut s, "theme.color_set", json!({"set": "custom:Harbour"}));
    assert_eq!(fill(&mut s, id), "#334455", "a set made on one theme colours another's page");
    assert_eq!(numbers(&s, 1)[..2], [1002, 65_535]);
    run(&mut s, "theme.apply", json!({"theme": "none"}));
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex"), (None, "0".to_owned()));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_set_on_every_page_leaves_the_pages_with_no_theme_and_a_page_with_none_is_refused() {
    let (mut s, _) = themed();
    run(&mut s, "page.add", json!({"name": "Plain"}));
    let plain = doc(&s).pages.iter().nth(1).unwrap().id;
    let said = refused(&mut s, "theme.colors_new", json!({"name": "Harbour", "colors": harbour(), "page": plain}));
    assert!(said.contains("no theme"), "{said}");
    let r = run(&mut s, "theme.colors_new", json!({"name": "Harbour", "colors": harbour(), "scope": "all"}));
    assert_eq!((r["pages"].clone(), r["changed_pages"].clone()), (json!([1]), json!([1])), "{r}");
    assert_eq!(numbers(&s, plain), [0; 7]);
    assert!(refused(&mut s, "theme.color_set", json!({"set": "custom:Harbour", "page": plain})).contains("no theme"));
    // With no themed page at all the command waits for one, and a built-in set still answers.
    let mut t = blank_session();
    assert!(refused(&mut t, "theme.colors_new", json!({"name": "Harbour", "colors": harbour()})).contains("no theme"));
}

#[test]
fn a_shapes_own_colour_number_follows_the_page_unless_it_is_locked() {
    let (mut s, a) = themed();
    let b = drop_shape(&mut s, "legacy.rectangle", 7.0, 4.0);
    set_own(&mut s, 0, &[("ColorSchemeIndex", "1001"), ("LockThemeColors", "1")]);
    set_own(&mut s, 1, &[("ColorSchemeIndex", "1001"), ("VariationColorIndex", "2")]);
    let r = new_set(&mut s, "Harbour", harbour());
    assert_eq!((r["cells_rewritten"].clone(), r["locked"].clone()), (json!(2), json!(1)), "{r}");
    assert_eq!(held(&s, a, "ColorSchemeIndex"), (None, Some("1001".to_owned())));
    assert_eq!(held(&s, b, "ColorSchemeIndex"), (None, Some("65534".to_owned())), "never a bare 65535, which would name no set");
    assert_eq!(held(&s, b, "VariationColorIndex"), (None, Some("0".to_owned())));
    // The variants and the style variant of the theme write the page's number into no shape as a bare 65535 either.
    set_own(&mut s, 1, &[("ColorSchemeIndex", "1001")]);
    run(&mut s, "theme.variant", json!({"styles": 2}));
    assert_eq!(held(&s, b, "ColorSchemeIndex"), (None, Some("65534".to_owned())));
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex").0.as_deref(), Some("USE(\"Harbour\")+65281"));
}

#[test]
fn effects_on_a_page_with_a_custom_set_copy_the_themes_part_and_keep_the_set() {
    let (mut s, id) = themed_with_pick();
    new_set(&mut s, "Harbour", harbour());
    let r = run(&mut s, "theme.effects", json!({"scheme": "cinderglow"}));
    assert_eq!((r["changed_pages"].clone(), r["theme_added"].clone()), (json!([1]), json!(true)), "{r}");
    assert_eq!(numbers(&s, 1)[..3], [1001, 65_535, 1003]);
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex"), (Some("USE(\"Harbour\")+65281".to_owned()), "65535".to_owned()));
    assert_eq!(fill(&mut s, id), "#334455");
    // The copy is of the theme's part: its colour scheme is the theme's and not the set's.
    let copy = doc(&s)
        .themes
        .iter()
        .find(|t| {
            t.effect_scheme_id.as_ref().is_some_and(|i| i.scheme_enum == 1003) && t.theme_scheme_id.as_ref().is_some_and(|i| i.scheme_enum == 1001)
        })
        .unwrap()
        .clone();
    assert_eq!(copy.color_scheme_id.as_ref().map(|i| i.scheme_enum), Some(1001));
    assert_eq!(custom_parts(doc(&s)).len(), 1);
}

#[test]
fn a_page_whose_sets_master_is_missing_draws_the_themes_own_colours_and_the_open_says_so() {
    let (mut s, id) = themed_with_pick();
    let theirs = fill(&mut s, id);
    new_set(&mut s, "Harbour", harbour());
    s.edit("Test setup", |d| {
        let kept: Vec<_> = d.masters.iter().filter(|m| m.name_u.as_deref() != Some("Harbour")).cloned().collect();
        d.masters = diacraft_doc::SharedVec::from_vec(kept);
        Ok(())
    })
    .unwrap();
    // Nothing is written until a person picks colours: the saved colour stays, and a colour worked out from now on is the theme's own.
    assert_eq!(fill(&mut s, id), "#334455", "the saved colour");
    let other = drop_shape(&mut s, "legacy.rectangle", 7.0, 4.0);
    run(&mut s, "shape.format", json!({"ids": [other], "fill": "theme:accent3"}));
    assert_eq!(fill(&mut s, other), theirs, "the theme's own colours");
    assert_eq!(custom_sets(&mut s), Vec::<Value>::new());
    assert_eq!(page_json(&mut s, 1)["custom_colors"], Value::Null);
    let dir = Dir::new();
    for name in ["lost.vsdx", "lost.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        let r = run(&mut t, "file.open", json!({"path": path}));
        let said = r["file"]["warnings"].to_string();
        assert!(said.contains("custom theme colors"), "{name}: {said}");
        assert!(r["file"]["warning_count"].as_u64().unwrap() >= 1, "{name}");
        // Nothing is written until a person picks colours.
        assert_eq!(page_cell(doc(&t), 1, "ColorSchemeIndex"), (Some("USE(\"Harbour\")+65281".to_owned()), "65535".to_owned()), "{name}");
        assert!(!t.is_dirty(), "{name}");
    }
}

#[test]
fn an_older_custom_colour_master_of_fourteen_rows_is_not_listed() {
    let (mut s, _) = themed();
    let names = [
        "msvThemeAccentColor",
        "msvThemeAccentColor2",
        "msvThemeAccentColor3",
        "msvThemeAccentColor4",
        "msvThemeAccentColor5",
        "msvThemeBackgroundColor",
        "msvThemeConnectorColor",
        "msvThemeFillColor",
        "msvThemeFillColor2",
        "msvThemeInfo",
        "msvThemeLineColor",
        "msvThemeShadowColor",
        "msvThemeTextColor",
        "msvThemeType",
    ];
    new_set(&mut s, "Harbour", harbour());
    s.edit("Test setup", |d| {
        let mut old: Master = (**d.masters.iter().find(|m| m.name_u.as_deref() == Some("Harbour")).unwrap()).clone();
        old.id = d.masters.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        old.name = Some("Older".into());
        old.name_u = Some("Older".into());
        old.unique_id = Some("{0F0F0F0F-0000-4000-8000-000000000001}".into());
        let mut shape = (**old.shapes.get(0).unwrap()).clone();
        let sheet = Arc::make_mut(&mut shape.sheet);
        let section = sheet.section_mut(&SectionKey::new("User", None)).unwrap();
        section.rows.clear();
        for name in names {
            let mut row = Row { name: Some(name.into()), ..Row::default() };
            row.put_cell(&CellName::new("Value"), Cell::constant(CellValue::from_text("#123456"))).unwrap();
            section.rows.push(Arc::new(row));
        }
        old.shapes = std::iter::once(Arc::new(shape)).collect();
        d.add_master(old).unwrap();
        Ok(())
    })
    .unwrap();
    assert_eq!(set_names(&mut s), ["Harbour"]);
    assert!(refused(&mut s, "theme.color_set", json!({"set": "custom:Older"})).contains("Older"));
}

// ----: bounds and bad parameters ------------------------------------------------------------------------------------------------------

#[test]
fn a_set_name_is_one_to_64_characters_with_no_control_characters_and_free_in_the_drawing() {
    let (mut s, _) = themed();
    for name in ["", "   ", "a\u{7}b", "tab\there", &"x".repeat(65), "\u{FFFE}"] {
        let e = s.execute("theme.colors_new", &json!({"name": name, "colors": harbour()})).unwrap_err();
        assert!(matches!(e, EngineError::BadParams { .. }), "{name:?}: {e:?}");
    }
    new_set(&mut s, &"x".repeat(64), harbour());
    new_set(&mut s, "Quote \" mark", meadow());
    assert_eq!(set_names(&mut s)[1], "Quote \" mark");
    assert_eq!(page_cell(doc(&s), 1, "ColorSchemeIndex").0.as_deref(), Some("USE(\"Quote \"\" mark\")+65281"));
    assert_eq!(page_json(&mut s, 1)["custom_colors"], "Quote \" mark");
    assert!(refused(&mut s, "theme.colors_new", json!({"name": "quote \" MARK", "colors": harbour()})).contains("already"));
}

#[test]
fn bad_parameters_are_refused_and_change_nothing() {
    let (mut s, _) = themed();
    let mut short = harbour();
    short.as_object_mut().unwrap().remove("accent4");
    let mut extra = harbour();
    extra["accent7"] = json!("#000000");
    let mut word = harbour();
    word["dark"] = json!("black");
    let mut number = harbour();
    number["dark"] = json!(5);
    for params in [
        json!({}),
        json!({"name": "A"}),
        json!({"colors": harbour()}),
        json!({"name": 3, "colors": harbour()}),
        json!({"name": "A", "colors": []}),
        json!({"name": "A", "colors": short}),
        json!({"name": "A", "colors": extra}),
        json!({"name": "A", "colors": word}),
        json!({"name": "A", "colors": number}),
        json!({"name": "A", "colors": harbour(), "scope": "some"}),
        json!({"name": "A", "colors": harbour(), "page": 99}),
        json!({"name": "A", "colors": harbour(), "scope": "all", "page": 1}),
    ] {
        let before = snapshot(&s);
        let e = s.execute("theme.colors_new", &params).unwrap_err();
        assert!(matches!(e, EngineError::BadParams { .. }), "{params}: {e:?}");
        assert_eq!(snapshot(&s), before);
    }
    new_set(&mut s, "A", harbour());
    for (command, params) in [
        ("theme.colors_edit", json!({})),
        ("theme.colors_edit", json!({"name": "A", "colors": {"accent7": "#000000"}})),
        ("theme.colors_edit", json!({"name": "A", "colors": {"dark": "no"}})),
        ("theme.colors_edit", json!({"name": "A", "new_name": ""})),
        ("theme.colors_duplicate", json!({})),
        ("theme.colors_delete", json!({})),
        ("theme.color_set", json!({"set": "custom:Nowhere"})),
        ("theme.preview", json!({"color_set": "custom:Nowhere"})),
    ] {
        let before = snapshot(&s);
        let e = s.execute(command, &params).unwrap_err();
        assert!(matches!(e, EngineError::BadParams { .. }), "{command} {params}: {e:?}");
        assert_eq!(snapshot(&s), before);
    }
}

/// The most custom sets a drawing holds.
const MOST_SETS: u32 = 1_000;

#[test]
fn a_drawing_holds_at_most_a_thousand_sets_and_the_most_theme_parts() {
    let (mut s, _) = themed();
    new_set(&mut s, "Harbour", harbour());
    s.edit("Test setup", |d| {
        let one: Master = (**d.masters.iter().find(|m| m.name_u.as_deref() == Some("Harbour")).unwrap()).clone();
        let next = d.masters.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        for n in 0..(MOST_SETS - 1) {
            let mut copy = one.clone();
            copy.id = next + n;
            let name: Arc<str> = format!("Copy {n}").into();
            copy.name = Some(name.clone());
            copy.name_u = Some(name);
            copy.unique_id = Some(format!("{{{n:08X}-0000-4000-8000-000000000000}}").into());
            d.add_master(copy).unwrap();
        }
        Ok(())
    })
    .unwrap();
    for (command, params) in
        [("theme.colors_new", json!({"name": "One more", "colors": harbour()})), ("theme.colors_duplicate", json!({"name": "Harbour"}))]
    {
        let said = refused(&mut s, command, params);
        assert!(said.contains("at most"), "{command}: {said}");
    }
    let (mut t, _) = themed();
    let tiny = Arc::new(Theme { part: "x.xml".into(), bytes: Arc::from(&b"<a:theme xmlns:a=\"x\"/>"[..]), ..Default::default() });
    t.edit("Test setup", |d| {
        while d.themes.len() < diacraft_vsdx::MAX_THEMES {
            d.themes.push(tiny.clone());
        }
        Ok(())
    })
    .unwrap();
    let said = refused(&mut t, "theme.colors_new", json!({"name": "Harbour", "colors": harbour()}));
    assert!(said.contains("at most"), "{said}");
}

// ----: files ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_save_and_an_open_keep_the_master_the_part_and_the_cells() {
    let (mut s, id) = themed_with_pick();
    new_set(&mut s, "Harbour", harbour());
    new_set(&mut s, "Meadow", meadow());
    run(&mut s, "theme.color_set", json!({"set": "custom:Harbour"}));
    let drawn = fill(&mut s, id);
    let masters = (kept(master(doc(&s), "Harbour")), kept(master(doc(&s), "Meadow")));
    let parts = (part_of(doc(&s), "Harbour").bytes.clone(), part_of(doc(&s), "Meadow").bytes.clone());
    let cells = |d: &Document| {
        (page_cell(d, d.pages.get(0).unwrap().id, "ColorSchemeIndex"), page_cell(d, d.pages.get(0).unwrap().id, "VariationColorIndex"))
    };
    let held_cells = cells(doc(&s));
    let dir = Dir::new();
    for name in ["drawing.vsdx", "drawing.diacraft", "drawing.odg"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = opened(&path);
        assert_eq!((kept(master(doc(&t), "Harbour")), kept(master(doc(&t), "Meadow"))), masters, "{name}");
        assert_eq!((part_of(doc(&t), "Harbour").bytes.clone(), part_of(doc(&t), "Meadow").bytes.clone()), parts, "{name}");
        assert_eq!(cells(doc(&t)), held_cells, "{name}");
        assert_eq!(set_names(&mut t), ["Harbour", "Meadow"], "{name}");
        let page = doc(&t).pages.get(0).unwrap().id;
        let shape = doc(&t).page(page).and_then(|p| p.shapes.get(0)).map(|sh| sh.id).unwrap();
        assert_eq!(run(&mut t, "shape.formatting", json!({"ids": [shape], "page": page}))["shapes"][0]["fill"], drawn.as_str(), "{name}");
        // Saved again with no edit, the same.
        let again = dir.path(&format!("again-{name}"));
        run(&mut t, "file.save_as", json!({"path": again}));
        let u = opened(&again);
        assert_eq!((kept(master(doc(&u), "Harbour")), kept(master(doc(&u), "Meadow"))), masters, "{name}");
        assert_eq!((part_of(doc(&u), "Harbour").bytes.clone(), part_of(doc(&u), "Meadow").bytes.clone()), parts, "{name}");
        assert_eq!(cells(doc(&u)), held_cells, "{name}");
    }
}

#[test]
fn a_set_made_edited_and_deleted_in_a_drawing_from_a_vsdx_file_is_saved_into_it() {
    // A drawing read from a file is spliced into it on save: a master added, rewritten and removed, and a part with it.
    let dir = Dir::new();
    let first = dir.path("in.vsdx");
    let sheet: String = [cell("PageWidth", "11"), cell("PageHeight", "8.5"), cell("PageScale", "1"), cell("DrawingScale", "1")]
        .into_iter()
        .chain(["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"].map(|n| cell(n, "40")))
        .collect();
    std::fs::write(&first, VsdxBuilder::new().theme(ThemeXml::default().xml().as_bytes()).page(PageSpec::new(1, "File").sheet(&sheet)).build())
        .unwrap();
    let mut s = opened(&first);
    new_set(&mut s, "Harbour", harbour());
    run(&mut s, "file.save", json!({}));
    let mut t = opened(&first);
    assert_eq!(set_names(&mut t), ["Harbour"]);
    assert_eq!(rows_of(master(doc(&t), "Harbour")), HARBOUR_ROWS);
    run(&mut t, "theme.colors_edit", json!({"name": "Harbour", "new_name": "Quay", "colors": {"accent1": "#010203"}}));
    run(&mut t, "file.save", json!({}));
    let mut u = opened(&first);
    assert_eq!(set_names(&mut u), ["Quay"]);
    assert_eq!(colour(&part_of(doc(&u), "Quay"), SchemeSlot::Accent1), "#010203");
    assert_eq!(page_cell(doc(&u), 1, "ColorSchemeIndex").0.as_deref(), Some("USE(\"Quay\")+65281"));
    run(&mut u, "theme.apply", json!({"theme": "tidepool"}));
    run(&mut u, "theme.colors_delete", json!({"name": "Quay"}));
    run(&mut u, "file.save", json!({}));
    let mut v = opened(&first);
    assert_eq!(set_names(&mut v), Vec::<String>::new());
    assert!(custom_parts(doc(&v)).is_empty());
    assert!(!has_master(doc(&v), "Quay"));
}

// ---- the registry ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_commands_are_in_the_registry_under_design_variants() {
    let mut s = Session::isolated();
    for (id, label) in [
        ("theme.colors_new", "New Theme Colors"),
        ("theme.colors_edit", "Edit Theme Colors"),
        ("theme.colors_duplicate", "Duplicate Theme Colors"),
        ("theme.colors_delete", "Delete Theme Colors"),
    ] {
        let spec = diacraft_engine::command_specs().iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no {id}"));
        assert_eq!((spec.label, spec.menu.to_vec()), (label, vec!["Design", "Variants"]), "{id}");
        assert!(!s.commands().into_iter().find(|c| c.id == id).unwrap().enabled, "{id} needs a document");
    }
    run(&mut s, "file.new", json!({}));
    let enabled = |s: &Session, id: &str| s.commands().into_iter().find(|c| c.id == id).unwrap().enabled;
    assert!(!enabled(&s, "theme.colors_new") && !enabled(&s, "theme.colors_edit"));
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(enabled(&s, "theme.colors_new"));
    assert!(!enabled(&s, "theme.colors_edit") && !enabled(&s, "theme.colors_duplicate") && !enabled(&s, "theme.colors_delete"));
    new_set(&mut s, "Harbour", harbour());
    assert!(enabled(&s, "theme.colors_edit") && enabled(&s, "theme.colors_duplicate") && enabled(&s, "theme.colors_delete"));
}
