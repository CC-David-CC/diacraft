//! The rest of the Page Setup dialog (owner ruling
//! 2026-11-30, Q36 (a)).
//!
//! * **The Page Size tab**: the choices in the order (Let DiaCraft expand the page as needed, Pre-defined size, Custom size, Same as
//!   printer paper size, Size to fit drawing contents), and under Pre-defined size a **family box** over a **size list** of that family's
//!   entries. Choosing a family fills the list; choosing a size sets the draft's page size. The tab opens on the family that holds the page's
//!   size, and on Custom size when none does.
//! * **The Preview**: on the Print Setup, Page Size and Drawing Scale tabs, a thumbnail of the printer paper with the drawing
//!   page on it, and three read-only lines, Printer paper, Drawing page and Print zoom, all read from the draft.
//!
//! What a test checks is what the window reports (`pageSetupSize`, `pageSetupPreview`, `ui.elements`, the accessible names) and the document
//! OK changed.

use diacraft_engine::draw::paper::SIZES;
use egui::accesskit::Toggled;
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, Rect, TouchPhase, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{edit_window, key, type_text};
use crate::support::{Rest, Window, click, elements_named, move_to, press, run_command};

/// The families of the family box, in its order: their slugs in `ui.elements` and their words.
const FAMILIES: [(&str, &str); 5] = [
    ("standard", "Standard"),
    ("metric_iso", "Metric (ISO)"),
    ("jis", "JIS"),
    ("ansi_engineering", "ANSI Engineering"),
    ("ansi_architectural", "ANSI Architectural"),
];

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is no number"))
}

/// A new drawing in `units` (`us` or `metric`), on the Design tab.
fn drawing_in(units: &str) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "file.new", json!({"units": units}));
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

/// `page.setup` of the page on view (a query).
fn setup(w: &mut Window) -> Value {
    w.state_mut().execute("page.setup", &json!({})).unwrap()
}

/// What the window reports of the Page Size tab's draft.
fn size_tab(w: &Window) -> Value {
    w.state().window_state()["pageSetupSize"].clone()
}

/// What the window reports of the Preview.
fn preview(w: &Window) -> Value {
    w.state().window_state()["pageSetupPreview"].clone()
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn open_tab(w: &mut Window, tab: &str) {
    run_command(w, "window.pageSetup", json!({"tab": tab}));
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], tab);
}

/// Opens the list `combo` and takes its row `item`.
fn choose(w: &mut Window, combo: &str, item: &str) {
    press(w, combo);
    w.rest();
    assert!(w.state().element(item).is_some(), "{item} is not in the open list: {:?}", elements_named(w, &format!("{combo}.")));
    press(w, item);
    w.rest();
}

fn choose_family(w: &mut Window, slug: &str) {
    choose(w, "pagesetup.size.family", &format!("pagesetup.size.family.{slug}"));
}

fn ok(w: &mut Window) {
    press(w, "pagesetup.ok");
    w.rest();
    assert!(w.state().window_state()["pageSetup"].is_null(), "OK closes the dialog: {}", w.state().window_state()["pageSetup"]);
}

/// The value the box named `label` shows, as assistive technology reads it.
fn shown(w: &Window, label: &str) -> String {
    w.get_by_label(label).accesskit_node().value().unwrap_or_else(|| panic!("{label} shows no value"))
}

/// The ids of the sizes the size box holds, top to bottom: the box is opened, read and closed.
fn listed_sizes(w: &mut Window) -> Vec<String> {
    press(w, "pagesetup.size.preset");
    w.rest();
    let mut rows: Vec<(String, Rect, bool)> =
        elements_named(w, "pagesetup.size.").into_iter().filter(|(n, ..)| SIZES.iter().any(|s| n == &format!("pagesetup.size.{}", s.id))).collect();
    rows.sort_by(|a, b| a.1.min.y.partial_cmp(&b.1.min.y).unwrap());
    press(w, "pagesetup.size.preset");
    w.rest();
    rows.into_iter().map(|(n, ..)| n.trim_start_matches("pagesetup.size.").to_owned()).collect()
}

/// Chooses the size `id` in the size box.
fn choose_size(w: &mut Window, id: &str) {
    choose(w, "pagesetup.size.preset", &format!("pagesetup.size.{id}"));
}

/// Finds the row written `words` in the size box, open, and closes it.
fn size_row_reads(w: &mut Window, words: &str) {
    press(w, "pagesetup.size.preset");
    w.rest();
    w.get_by_label(words);
    press(w, "pagesetup.size.preset");
    w.rest();
}

/// The ids of the sizes of the family `group`, in the table's order.
fn family_sizes(group: &str) -> Vec<String> {
    SIZES.iter().filter(|s| s.group == group).map(|s| s.id.to_owned()).collect()
}

/// Rolls the list `list` until the row `name` is inside it, where a click lands on it.
fn bring_into_list(w: &mut Window, name: &str, list: &str) {
    for _ in 0..40 {
        let (row, area) = (rect_of(w, name), rect_of(w, list));
        if row.top() >= area.top() && row.bottom() <= area.bottom() {
            return;
        }
        let pos = area.center();
        for _ in 0..3 {
            move_to(w, pos);
        }
        let dy = if row.top() < area.top() { 1.0 } else { -1.0 };
        w.input_mut().events.push(Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0.0, dy),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: MouseWheelSource::Unknown,
        });
        for _ in 0..6 {
            w.step();
        }
    }
    panic!("{name} did not come into view");
}

/// Types `text` into the box named `name`, over what it held.
fn type_into(w: &mut Window, name: &str, text: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    key(w, egui::Key::A, crate::saving::ctrl());
    type_text(w, text);
}

/// The sheets across and down the page on view prints on, as printing plans them (`diacraft_render::print::plan_page`).
fn print_sheets(w: &mut Window) -> Value {
    let page = setup(w)["page"].as_u64().unwrap() as u32;
    let doc = w.state().session().document().unwrap();
    let plan = diacraft_render::print::plan_page(doc, page).unwrap();
    json!([plan.across, plan.down])
}

// ---- the Page Size tab ----------------------------------------------------------------------------------------------------------

/// The tab's choices in the order, one under the other, the family box and the size list under Pre-defined size; the family box lists the
/// families of the table in its order, and the list holds only the family's entries, the DiaCraft-only ones with them (Q6 (b)). Choosing a
/// family fills the list and chooses no size; choosing a size sets the draft, and OK sends it.
#[test]
fn the_page_size_tab_has_its_choices_in_order_and_a_family_box_over_the_size_list() {
    let mut w = drawing_in("us");
    // (A new drawing's page grows by itself; this one does not, so the tab opens on its named size.)
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    open_tab(&mut w, "Page Size");
    let order = [
        "pagesetup.size.auto",
        "pagesetup.size.predefined",
        "pagesetup.size.family",
        "pagesetup.size.preset",
        "pagesetup.size.custom",
        "pagesetup.size.width",
        "pagesetup.size.same_as_paper",
        "pagesetup.size.fit",
        "pagesetup.orientation.portrait",
    ];
    for pair in order.windows(2) {
        let (above, below) = (rect_of(&w, pair[0]), rect_of(&w, pair[1]));
        assert!(above.bottom() <= below.top() + 0.5, "{} is above {}: {above:?} {below:?}", pair[0], pair[1]);
    }
    let (choice, family) = (rect_of(&w, "pagesetup.size.predefined"), rect_of(&w, "pagesetup.size.family"));
    assert!(family.left() > choice.left() + 4.0, "the family box is indented under its choice: {family:?} {choice:?}");
    w.get_by_label("Let DiaCraft expand the page as needed");
    w.get_by_label("Same as printer paper size");
    assert_eq!(w.get_by_label("Pre-defined size").accesskit_node().toggled(), Some(Toggled::True), "a Letter page is a pre-defined size");
    assert_eq!(w.get_by_label("Custom size").accesskit_node().toggled(), Some(Toggled::False));
    assert!(!is_enabled(&w, "pagesetup.size.fit"), "a page with no shapes has nothing to fit to (fit_to_drawing.rs)");
    for name in ["pagesetup.size.auto", "pagesetup.size.predefined", "pagesetup.size.custom", "pagesetup.size.same_as_paper", "pagesetup.size.family"]
    {
        assert!(is_enabled(&w, name), "{name} works");
    }
    assert_eq!(size_tab(&w)["choice"], "predefined");
    assert_eq!(size_tab(&w)["family"], "Standard");
    assert_eq!(size_tab(&w)["preset"], "letter");
    assert_eq!(shown(&w, "Page size family"), "Standard");
    assert_eq!(listed_sizes(&mut w), family_sizes("Standard"), "the list holds Standard's sizes, Executive and Statement with them");
    // The family box lists the families of the table, in its order.
    press(&mut w, "pagesetup.size.family");
    w.rest();
    let mut rows = elements_named(&w, "pagesetup.size.family.");
    rows.sort_by(|a, b| a.1.min.y.partial_cmp(&b.1.min.y).unwrap());
    let slugs: Vec<&str> = rows.iter().map(|(n, ..)| n.strip_prefix("pagesetup.size.family.").unwrap()).collect();
    assert_eq!(slugs, FAMILIES.map(|(slug, _)| slug));
    for (_, words) in FAMILIES {
        w.get_by_label(words);
    }
    let revision = w.state().session().revision();
    press(&mut w, "pagesetup.size.family.metric_iso");
    w.rest();
    assert_eq!(size_tab(&w)["family"], "Metric (ISO)");
    assert_eq!(shown(&w, "Page size family"), "Metric (ISO)");
    assert_eq!(listed_sizes(&mut w), family_sizes("Metric (ISO)"), "choosing a family fills the list with its sizes, A6 with them");
    assert_eq!(size_tab(&w)["preset"], "letter", "choosing a family chooses no size");
    assert_eq!(shown(&w, "Pre-defined page size"), "", "the size box shows no size of another family");
    choose_size(&mut w, "a4");
    assert_eq!(size_tab(&w)["preset"], "a4", "choosing a size sets the draft");
    assert_eq!(shown(&w, "Pre-defined page size"), "A4:  210 mm x 297 mm");
    assert_eq!(w.state().session().revision(), revision, "the tab has sent nothing yet");
    // The other families' lists.
    for (slug, words) in [("ansi_engineering", "ANSI Engineering"), ("ansi_architectural", "ANSI Architectural"), ("jis", "JIS")] {
        choose_family(&mut w, slug);
        assert_eq!(listed_sizes(&mut w), family_sizes(words), "{words}");
    }
    assert_eq!(size_tab(&w)["preset"], "a4");
    // A family chosen after a size leaves the size box blank and chooses nothing (a_family_chosen_after_a_size_leaves_nothing_chosen_for_ok): the size is
    // chosen again for OK.
    choose_family(&mut w, "metric_iso");
    choose_size(&mut w, "a4");
    let before = setup(&mut w);
    ok(&mut w);
    let now = setup(&mut w);
    assert_eq!(now["size"]["id"], "a4", "{now}");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before, "one undo step puts the page back exactly");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The tab opens on the family that holds the page's size, with the size chosen, and on Custom size when no family holds it; a page that grows by
/// itself opens on Let DiaCraft expand the page as needed.
#[test]
fn the_tab_opens_on_the_family_that_holds_the_page_size_or_on_custom_size() {
    let mut w = drawing_in("metric");
    // A new drawing's page grows by itself: the tab opens on that choice, the family box holding the page's size.
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["choice"], "auto");
    assert_eq!(w.get_by_label("Let DiaCraft expand the page as needed").accesskit_node().toggled(), Some(Toggled::True));
    assert_eq!(size_tab(&w)["family"], "Metric (ISO)");
    assert_eq!(size_tab(&w)["preset"], "a4");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["choice"], "predefined");
    assert_eq!(size_tab(&w)["family"], "Metric (ISO)");
    assert_eq!(size_tab(&w)["preset"], "a4");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    for (preset, family) in [("arch_d", "ANSI Architectural"), ("ansi_c", "ANSI Engineering"), ("b5_jis", "JIS"), ("statement", "Standard")] {
        run_command(&mut w, "page.size", json!({"preset": preset}));
        open_tab(&mut w, "Page Size");
        assert_eq!(size_tab(&w)["choice"], "predefined", "{preset}");
        assert_eq!(size_tab(&w)["family"], family, "{preset}");
        assert_eq!(size_tab(&w)["preset"], preset);
        assert_eq!(listed_sizes(&mut w), family_sizes(family), "{preset}: the list holds its family");
        press(&mut w, "pagesetup.cancel");
        w.rest();
    }
    run_command(&mut w, "page.size", json!({"width": 5.0, "height": 7.0}));
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["choice"], "custom", "no family holds 5 by 7 inches");
    assert_eq!(w.get_by_label("Custom size").accesskit_node().toggled(), Some(Toggled::True));
    assert!(!is_enabled(&w, "pagesetup.size.family"), "the family box is greyed while its choice is not made");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    run_command(&mut w, "page.auto_size", json!({"on": true}));
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["choice"], "auto");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Let DiaCraft expand the page as needed turns Auto Size on; a size chosen turns it off; Same as printer paper size gives the page the size of
/// the paper, held the way the paper is. Each OK is one undo step.
#[test]
fn auto_size_and_same_as_printer_paper_go_on_ok_in_one_undo_step() {
    let mut w = drawing_in("us");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    let before = setup(&mut w);
    assert_eq!(before["auto_size"], false);
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.auto");
    assert_eq!(size_tab(&w)["choice"], "auto");
    ok(&mut w);
    assert_eq!(setup(&mut w)["auto_size"], true);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before, "one undo step");
    // A size chosen on a page that grows by itself: the size, and Auto Size off, in one step.
    run_command(&mut w, "page.auto_size", json!({"on": true}));
    let growing = setup(&mut w);
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.predefined");
    choose_size(&mut w, "legal");
    ok(&mut w);
    let now = setup(&mut w);
    assert_eq!(now["size"]["id"], "legal", "{now}");
    assert_eq!(now["auto_size"], false, "a size chosen is no longer Auto Size: {now}");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), growing, "one undo step");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    // Same as printer paper size: the page takes A4 held upright, the paper set on the Print Setup tab in the same dialog.
    let plain = setup(&mut w);
    open_tab(&mut w, "Print Setup");
    bring_into_list(&mut w, "pagesetup.paper.9", "pagesetup.paper.list");
    press(&mut w, "pagesetup.paper.9");
    press(&mut w, "pagesetup.paper_orientation.portrait");
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.same_as_paper");
    assert_eq!(size_tab(&w)["choice"], "paper");
    ok(&mut w);
    let now = setup(&mut w);
    assert!(near(number(&now["width"]), 210.0 / 25.4) && near(number(&now["height"]), 297.0 / 25.4), "the page is the paper: {now}");
    assert_eq!(now["paper"]["kind"], 9);
    assert_eq!(now["paper"]["orientation"], "portrait");
    assert_eq!(now["orientation"], "portrait");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), plain, "one undo step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The size box writes each size width first while the page is upright and height first while it is on its side, with the census's words.
#[test]
fn the_size_list_writes_width_first_upright_and_height_first_on_its_side() {
    let mut w = drawing_in("us");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    assert_eq!(setup(&mut w)["orientation"], "portrait", "a new US drawing is Letter upright");
    open_tab(&mut w, "Page Size");
    assert_eq!(shown(&w, "Pre-defined page size"), "Letter:  8.5 in x 11 in");
    press(&mut w, "pagesetup.orientation.landscape");
    assert_eq!(shown(&w, "Pre-defined page size"), "Letter:  11 in x 8.5 in");
    size_row_reads(&mut w, "Legal:  14 in x 8.5 in");
    press(&mut w, "pagesetup.orientation.portrait");
    choose_family(&mut w, "metric_iso");
    size_row_reads(&mut w, "A4:  210 mm x 297 mm");
    choose_family(&mut w, "ansi_architectural");
    size_row_reads(&mut w, "24 in x 36 in");
    press(&mut w, "pagesetup.orientation.landscape");
    size_row_reads(&mut w, "36 in x 24 in");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the Preview -----------------------------------------------------------------------------------------------------------

/// The Preview and its three lines are on the Print Setup, Page Size and Drawing Scale tabs and on no other; a new US drawing's lines read
/// Letter upright, the page the same, and no print zoom.
#[test]
fn the_preview_and_its_three_lines_are_on_three_tabs() {
    let mut w = drawing_in("us");
    let parts = ["pagesetup.preview", "pagesetup.preview.paper", "pagesetup.preview.page", "pagesetup.preview.zoom"];
    for tab in ["Print Setup", "Page Size", "Drawing Scale"] {
        open_tab(&mut w, tab);
        for part in parts {
            assert!(w.state().element(part).is_some(), "{part} is on {tab}");
        }
        w.get_by_label("Printer paper: Letter: 8.5 in x 11 in, Portrait");
        w.get_by_label("Drawing page: 8.5 in x 11 in, Portrait");
        w.get_by_label("Print zoom: None");
        let p = preview(&w);
        assert_eq!(p["paper"]["kind"], 1, "{p}");
        assert!(near(number(&p["paper"]["width"]), 8.5) && near(number(&p["paper"]["height"]), 11.0), "{p}");
        assert!(near(number(&p["page"]["width"]), 8.5) && near(number(&p["page"]["height"]), 11.0), "{p}");
        assert_eq!(p["sheets"], print_sheets(&mut w), "the sheets are the print plan's: {p}");
        assert_eq!(p["zoom"], "None");
    }
    for tab in ["Page Properties", "Layout and Routing", "Alt Text"] {
        open_tab(&mut w, tab);
        for part in parts {
            assert!(w.state().element(part).is_none(), "{part} is not on {tab}");
        }
    }
    press(&mut w, "pagesetup.cancel");
    w.rest();
    assert!(preview(&w).is_null(), "no preview with the dialog closed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The Preview reads the draft before OK, on every tab that changes what it shows, and what it showed is what OK made of the page.
#[test]
fn the_preview_follows_the_draft_and_agrees_with_the_page_after_ok() {
    let mut w = drawing_in("us");
    let revision = w.state().session().revision();
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.predefined");
    choose_family(&mut w, "metric_iso");
    choose_size(&mut w, "a3");
    press(&mut w, "pagesetup.orientation.portrait");
    let p = preview(&w);
    assert!(near(number(&p["page"]["width"]), 297.0 / 25.4) && near(number(&p["page"]["height"]), 420.0 / 25.4), "A3 upright: {p}");
    assert_eq!(p["page"]["orientation"], "portrait");
    assert_eq!(p["paper"]["kind"], 8, "A3 paper follows the size: {p}");
    assert_eq!(p["paper"]["orientation"], "portrait");
    // (A US drawing's lines are in inches.)
    w.get_by_label("Drawing page: 11.6929 in x 16.5354 in, Portrait");
    // The drawing scale keeps the page's size on paper.
    open_tab(&mut w, "Drawing Scale");
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    choose(&mut w, "pagesetup.scale.family", "pagesetup.scale.family.metric");
    choose(&mut w, "pagesetup.scale.preset", "pagesetup.scale.metric_1_100");
    assert_eq!(w.state().window_state()["pageSetupScale"]["preset"], "metric_1_100", "the choice sets the draft's scale");
    assert_eq!(preview(&w)["page"], p["page"], "a new scale keeps the page on paper");
    // A smaller paper on Print Setup: the page now takes more than one sheet.
    open_tab(&mut w, "Print Setup");
    bring_into_list(&mut w, "pagesetup.paper.9", "pagesetup.paper.list");
    press(&mut w, "pagesetup.paper.9");
    let shown_preview = preview(&w);
    assert_eq!(shown_preview["paper"]["kind"], 9, "{shown_preview}");
    let sheets = shown_preview["sheets"].clone();
    assert!(sheets[0].as_u64().unwrap() * sheets[1].as_u64().unwrap() > 1, "A3 takes more than one A4 sheet: {shown_preview}");
    assert_eq!(w.state().session().revision(), revision, "nothing is sent before OK");
    ok(&mut w);
    let now = setup(&mut w);
    assert!(near(number(&now["width"]), number(&shown_preview["page"]["width"])), "{now} {shown_preview}");
    assert!(near(number(&now["height"]), number(&shown_preview["page"]["height"])), "{now} {shown_preview}");
    assert_eq!(now["orientation"], shown_preview["page"]["orientation"]);
    assert_eq!(now["paper"]["kind"], shown_preview["paper"]["kind"]);
    assert_eq!(now["paper"]["orientation"], shown_preview["paper"]["orientation"]);
    assert_eq!(print_sheets(&mut w), sheets, "the sheets the page prints on");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The Print zoom line reads the page's print cells as printing does: None at 100%, the zoom, or the sheets the page is fitted to; the sheets
/// the Preview counts are the print plan's.
#[test]
fn the_print_zoom_line_reads_the_pages_print_cells() {
    let mut w = drawing_in("us");
    let page = setup(&mut w)["page"].as_u64().unwrap() as u32;
    for (cells, words) in [
        (vec![("ScaleX", "0.75")], "75% of normal size"),
        (vec![("ScaleX", "2")], "200% of normal size"),
        (vec![("OnPage", "1"), ("PagesX", "2"), ("PagesY", "1")], "Fit to 2 sheets across by 1 down"),
        (vec![("OnPage", "0"), ("ScaleX", "1")], "None"),
    ] {
        for (cell, formula) in cells {
            run_command(&mut w, "sheet.set_cell", json!({"page": page, "cell": cell, "formula": formula}));
        }
        open_tab(&mut w, "Print Setup");
        assert_eq!(preview(&w)["zoom"], words, "{}", preview(&w));
        w.get_by_label(&format!("Print zoom: {words}"));
        let doc = w.state().session().document().unwrap();
        let plan = diacraft_render::print::plan_page(doc, page).unwrap();
        assert_eq!(preview(&w)["sheets"], json!([plan.across, plan.down]), "{words}: the sheets are the print plan's");
        press(&mut w, "pagesetup.cancel");
        w.rest();
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// OK sends the Page Size, Drawing Scale and Print Setup changes together, one undo step; Cancel sends nothing.
#[test]
fn ok_applies_the_tabs_in_one_undo_step_and_cancel_sends_nothing() {
    let mut w = drawing_in("us");
    let before = setup(&mut w);
    let revision = w.state().session().revision();
    for finish in ["cancel", "ok"] {
        open_tab(&mut w, "Page Size");
        press(&mut w, "pagesetup.size.predefined");
        choose_family(&mut w, "ansi_engineering");
        choose_size(&mut w, "ansi_c");
        open_tab(&mut w, "Drawing Scale");
        press(&mut w, "pagesetup.scale.predefined");
        w.rest();
        open_tab(&mut w, "Print Setup");
        press(&mut w, "pagesetup.paper_orientation.landscape");
        if finish == "cancel" {
            press(&mut w, "pagesetup.cancel");
            w.rest();
            assert_eq!(w.state().session().revision(), revision, "Cancel sends nothing");
            assert_eq!(setup(&mut w), before);
        } else {
            ok(&mut w);
        }
    }
    let now = setup(&mut w);
    assert_eq!(now["size"]["id"], "ansi_c", "{now}");
    assert_eq!(now["scale"]["preset"], "metric_1_1000", "Pre-defined scale opens on Metric, 1 : 1000: {now}");
    assert_eq!(now["paper"]["orientation"], "landscape", "{now}");
    assert_eq!(now["auto_size"], false, "a size chosen turns Auto Size off: {now}");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before, "one undo step puts the page back exactly");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The three tabs with their Preview in a narrow and a wide window, at 100% and 125%, in a US and a metric drawing: the Preview and its lines stay
/// inside the window across and overlap no control. With `PAGESETUPREST_EVIDENCE` set to a folder, the frames are painted there for a person to
/// look at.
#[test]
fn the_three_tabs_with_the_preview_fit_and_can_be_looked_at() {
    let evidence = std::env::var_os("PAGESETUPREST_EVIDENCE").map(std::path::PathBuf::from);
    for ppp in [1.0_f32, 1.25] {
        for units in ["us", "metric"] {
            for size in [[480.0_f32, 420.0], [1280.0, 900.0]] {
                let textures = crate::stencils::Textures::default();
                let session = diacraft_testkit::fixtures::landscape_session();
                let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
                let mut w = crate::support::fast_window_at_with(app, size, ppp, textures.clone());
                w.rest();
                run_command(&mut w, "file.new", json!({"units": units}));
                if units == "metric" {
                    run_command(&mut w, "page.scale", json!({"preset": "metric_1_25"}));
                } else {
                    run_command(&mut w, "page.scale", json!({"preset": "arch_1_4"}));
                }
                let screen = Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1]));
                for tab in ["Print Setup", "Page Size", "Drawing Scale"] {
                    open_tab(&mut w, tab);
                    let content = rect_of(&w, "pagesetup.content");
                    let preview_parts = ["pagesetup.preview", "pagesetup.preview.paper", "pagesetup.preview.page", "pagesetup.preview.zoom"];
                    for part in preview_parts {
                        let r = rect_of(&w, part);
                        assert!(r.min.x >= -0.5 && r.max.x <= screen.max.x + 0.5, "{part} leaves a {size:?} window on {tab}: {r:?}");
                    }
                    let preview_rects: Vec<Rect> = preview_parts.iter().map(|part| rect_of(&w, part)).collect();
                    for (name, r, _) in elements_named(&w, "pagesetup.") {
                        if name.starts_with("pagesetup.preview") || name == "pagesetup.content" || name.ends_with(".list") || !content.intersects(r) {
                            continue;
                        }
                        for preview in &preview_rects {
                            assert!(
                                !preview.shrink(0.5).intersects(r.shrink(0.5)),
                                "the preview overlaps {name} on {tab} in {size:?}: {preview:?} {r:?}"
                            );
                        }
                    }
                    if let Some(dir) = &evidence {
                        std::fs::create_dir_all(dir).unwrap();
                        let tag = format!("{}-{}x{}-{}", units, size[0], size[1], (ppp * 100.0) as u32);
                        let file = format!("{}-{tag}.png", tab.to_lowercase().replace(' ', "-"));
                        crate::stencils::save_png(&dir.join(file), crate::stencils::paint(&w, &textures));
                    }
                }
                press(&mut w, "pagesetup.cancel");
                w.rest();
                assert_eq!(w.state().ui_panics(), 0);
            }
        }
    }
}

// ---- the Drawing Scale tab's Page size (in measurement units) -------------------------------------------------------------------

/// At 1/4" = 1' 0", a page typed 144 ft by 96 ft in the Page size (in measurement units) boxes is a drawing page of 36 by 24 inches. The Preview
/// says so before OK, nothing is sent before it, and OK is one undo step.
#[test]
fn v1_144_by_96_feet_at_a_quarter_inch_to_the_foot_is_a_page_of_36_by_24_inches() {
    let mut w = drawing_in("us");
    run_command(&mut w, "page.scale", json!({"preset": "arch_1_4"}));
    let before = setup(&mut w);
    assert_eq!(before["orientation"], "portrait", "{before}");
    let revision = w.state().session().revision();
    open_tab(&mut w, "Drawing Scale");
    w.get_by_label("Page size (in measurement units)");
    assert_eq!(shown(&w, "Page width in measurement units"), "34 ft", "8.5 in on paper is 34 ft");
    assert_eq!(shown(&w, "Page height in measurement units"), "44 ft");
    type_into(&mut w, "pagesetup.scale.page_width", "144 ft");
    type_into(&mut w, "pagesetup.scale.page_height", "96 ft");
    w.get_by_label("Drawing page: 36 in x 24 in, Landscape");
    assert_eq!(w.state().session().revision(), revision, "nothing is sent before OK");
    ok(&mut w);
    let now = setup(&mut w);
    assert!(near(number(&now["width"]), 36.0) && near(number(&now["height"]), 24.0), "{now}");
    assert_eq!(now["scale"]["preset"], "arch_1_4", "{now}");
    assert!(near(number(&now["drawing"]["width"]), 144.0 * 12.0), "the page is 144 ft wide in the drawing: {now}");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before, "one undo step puts the page back exactly");
    assert_eq!(w.state().ui_panics(), 0);
}

/// At 1 : 25, a page typed 7425 mm by 5250 mm is a drawing page of 297 by 210 mm (A4 on its side).
#[test]
fn v2_7425_by_5250_millimetres_at_one_to_twenty_five_is_a_page_of_297_by_210_millimetres() {
    let mut w = drawing_in("metric");
    run_command(&mut w, "page.scale", json!({"preset": "metric_1_25"}));
    let before = setup(&mut w);
    assert_eq!(before["orientation"], "portrait", "{before}");
    open_tab(&mut w, "Drawing Scale");
    assert_eq!(shown(&w, "Page width in measurement units"), "5250 mm", "210 mm on paper is 5250 mm");
    assert_eq!(shown(&w, "Page height in measurement units"), "7425 mm");
    type_into(&mut w, "pagesetup.scale.page_width", "7425 mm");
    type_into(&mut w, "pagesetup.scale.page_height", "5250");
    w.get_by_label("Drawing page: 297 mm x 210 mm, Landscape");
    // The boxes show what was typed once they are left.
    assert_eq!(shown(&w, "Page width in measurement units"), "7425 mm");
    ok(&mut w);
    let now = setup(&mut w);
    assert!(near(number(&now["width"]), 297.0 / 25.4) && near(number(&now["height"]), 210.0 / 25.4), "{now}");
    assert_eq!(now["size"]["id"], "a4", "297 by 210 mm is A4 on its side: {now}");
    assert_eq!(now["scale"]["preset"], "metric_1_25");
    assert!(near(number(&now["drawing"]["width"]), 7425.0 / 25.4), "{now}");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before, "one undo step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The boxes follow the draft: a scale chosen on the tab shows the page in the scale's units, a size chosen on the Page Size tab shows at its size, and a
/// length typed makes the Page Size tab's choice a custom size. A text the boxes cannot read goes back when the box is left. Cancel sends nothing.
#[test]
fn the_page_size_boxes_follow_the_scale_and_the_size_chosen() {
    let mut w = drawing_in("us");
    let revision = w.state().session().revision();
    open_tab(&mut w, "Drawing Scale");
    assert_eq!(shown(&w, "Page width in measurement units"), "8.5 in", "a page with no scale: its size on paper");
    assert_eq!(shown(&w, "Page height in measurement units"), "11 in");
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    choose(&mut w, "pagesetup.scale.family", "pagesetup.scale.family.architectural");
    choose(&mut w, "pagesetup.scale.preset", "pagesetup.scale.arch_1_4");
    assert_eq!(shown(&w, "Page width in measurement units"), "34 ft", "the scale chosen shows the page in its units");
    assert_eq!(shown(&w, "Page height in measurement units"), "44 ft");
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.predefined");
    choose_size(&mut w, "legal");
    open_tab(&mut w, "Drawing Scale");
    assert_eq!(shown(&w, "Page height in measurement units"), "56 ft", "Legal is 14 in long: 56 ft at 1/4 in to the foot");
    // A length that cannot be read goes back once the box is left.
    type_into(&mut w, "pagesetup.scale.page_width", "wide");
    let height = rect_of(&w, "pagesetup.scale.page_height").center();
    click(&mut w, height);
    w.rest();
    assert_eq!(shown(&w, "Page width in measurement units"), "34 ft");
    assert_eq!(size_tab(&w)["choice"], "predefined", "a text that is no length changes nothing");
    // A length typed is a custom size on the Page Size tab.
    type_into(&mut w, "pagesetup.scale.page_width", "50 ft");
    assert_eq!(size_tab(&w)["choice"], "custom");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "12.5", "height": "14"}), "50 ft at 1/4 in to the foot is 12.5 in on paper");
    assert_eq!(tab_scale(&w)["pageSize"]["unit"], "FT");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    assert_eq!(w.state().session().revision(), revision, "Cancel sends nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// What the window reports of the Drawing Scale tab's draft.
fn tab_scale(w: &Window) -> Value {
    w.state().window_state()["pageSetupScale"].clone()
}

/// A metric drawing whose page, upright, has no named size and does not grow by itself.
fn on_a_page_of_no_named_size() -> Window {
    let mut w = drawing_in("metric");
    run_command(&mut w, "page.size", json!({"width": 5.1, "height": 7.3}));
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    w
}

/// CodeRabbit s5-13 #15: on a page with no named size, Pre-defined size opens on the size of the page's units. A family chosen after leaves the size box blank,
/// and OK sends no size of the family before it: it says so and the dialog stays open.
#[test]
fn ok_with_a_blank_size_box_sends_no_size_of_the_family_before() {
    let mut w = on_a_page_of_no_named_size();
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["choice"], "custom");
    press(&mut w, "pagesetup.size.predefined");
    w.rest();
    assert_eq!(shown(&w, "Pre-defined page size"), "A4:  210 mm x 297 mm");
    choose_family(&mut w, "standard");
    assert_eq!(shown(&w, "Pre-defined page size"), "", "the size box is blank");
    let revision = w.state().session().revision();
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(w.state().session().revision(), revision, "no size was sent: {}", setup(&mut w));
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "the dialog stays open");
    w.get_by_label_contains("Choose a size");
    // A size of the family now chosen is sent.
    choose_size(&mut w, "letter");
    ok(&mut w);
    assert_eq!(setup(&mut w)["size"]["id"], "letter");
    assert_eq!(w.state().ui_panics(), 0);
}

/// CR2UI (CodeRabbit p2-13 #2): a size chosen and then another family leaves the size box blank, and choosing a family chose no size: OK sends no size of
/// the family before it, says so and stays open.
#[test]
fn a_family_chosen_after_a_size_leaves_nothing_chosen_for_ok() {
    let mut w = drawing_in("us");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    open_tab(&mut w, "Page Size");
    choose_family(&mut w, "metric_iso");
    choose_size(&mut w, "a4");
    assert_eq!(size_tab(&w)["preset"], "a4");
    choose_family(&mut w, "standard");
    assert_eq!(shown(&w, "Pre-defined page size"), "", "the size box is blank");
    let before = setup(&mut w);
    let revision = w.state().session().revision();
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(w.state().session().revision(), revision, "no size was sent: {}", setup(&mut w));
    assert_eq!(setup(&mut w), before, "the page keeps its size");
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "the dialog stays open");
    w.get_by_label_contains("Choose a size");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The size of the page's own units is still sent while its family is the one shown.
#[test]
fn ok_sends_the_size_the_box_shows_when_the_page_had_no_named_size() {
    let mut w = on_a_page_of_no_named_size();
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.predefined");
    w.rest();
    choose_family(&mut w, "standard");
    choose_family(&mut w, "metric_iso");
    assert_eq!(shown(&w, "Pre-defined page size"), "A4:  210 mm x 297 mm");
    ok(&mut w);
    assert_eq!(setup(&mut w)["size"]["id"], "a4");
    assert_eq!(w.state().ui_panics(), 0);
}

/// CodeRabbit s5-13 #10: the Preview does not show a page smaller than the 0.1 in floor `page.size` takes.
#[test]
fn the_preview_does_not_show_a_page_below_the_floor_of_page_size() {
    let mut w = drawing_in("us");
    open_tab(&mut w, "Page Size");
    type_into(&mut w, "pagesetup.size.width", "0.01");
    type_into(&mut w, "pagesetup.size.height", "0.002");
    let page = preview(&w)["page"].clone();
    assert_eq!((page["width"].as_f64(), page["height"].as_f64()), (Some(0.1), Some(0.1)), "{page}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// CodeRabbit s5-13 #12: a click on the unit the list already shows is the person's choice. The scale chosen after does not change the units, and OK sends them.
#[test]
fn a_click_on_the_unit_shown_is_a_choice() {
    let mut w = drawing_in("us");
    assert_eq!(setup(&mut w)["units"]["code"], "IN_F");
    open_tab(&mut w, "Page Properties");
    choose(&mut w, "pagesetup.units", "pagesetup.units.Inches");
    press(&mut w, "pagesetup.tab.Drawing Scale");
    w.rest();
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    press(&mut w, "pagesetup.tab.Page Properties");
    w.rest();
    let list = w.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Measurement units");
    assert_eq!(list.accesskit_node().value().as_deref(), Some("Inches"), "the units stay as chosen when the scale is chosen after");
    ok(&mut w);
    assert_eq!(setup(&mut w)["units"]["code"], "IN_F", "{}", setup(&mut w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// CodeRabbit s5-13 #17: the Fit preview follows the drawing: a shape a program puts while the dialog is open is fitted too.
#[test]
fn the_fit_preview_follows_the_drawing() {
    let mut w = drawing_in("us");
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.fit");
    w.rest();
    let before = preview(&w)["page"]["width"].as_f64().unwrap();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 30.0, "y": 2.0}));
    w.rest();
    let now = preview(&w)["page"]["width"].as_f64().unwrap();
    assert!(now > before + 20.0, "the preview was {before} wide and is {now}");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the Custom size boxes read the drawing's units --------------------------------------------------------------------------

/// A number to a millionth, the way the page keeps its inches.
fn within(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The size of the page on view in inches, as `page.setup` answers it.
fn page_inches(w: &mut Window) -> (f64, f64) {
    let now = setup(w);
    (number(&now["width"]), number(&now["height"]))
}

/// On a metric drawing the Custom size boxes show the page in millimetres, a plain number typed in them is millimetres, and OK makes the page that many.
#[test]
fn a_custom_size_on_a_metric_drawing_is_typed_in_millimetres() {
    let mut w = drawing_in("metric");
    let (width, height) = page_inches(&mut w);
    assert!(within(width, 210.0 / 25.4) && within(height, 297.0 / 25.4), "a new metric drawing is A4: {width} by {height}");
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "210", "height": "297"}), "A4 is shown in millimetres");
    press(&mut w, "pagesetup.size.custom");
    w.rest();
    type_into(&mut w, "pagesetup.size.width", "250");
    type_into(&mut w, "pagesetup.size.height", "140");
    ok(&mut w);
    let (width, height) = page_inches(&mut w);
    assert!(within(width, 250.0 / 25.4) && within(height, 140.0 / 25.4), "250 by 140 mm is 9.84252 by 5.511811 inches: {width} by {height}");
    assert_eq!(setup(&mut w)["orientation"], "landscape");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A length typed with a unit is taken in that unit, whatever the boxes show: `5 in` on a metric drawing is 127 mm, `25 cm` is 250 mm.
#[test]
fn a_custom_size_typed_with_a_unit_is_taken_in_that_unit() {
    let mut w = drawing_in("metric");
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.custom");
    w.rest();
    type_into(&mut w, "pagesetup.size.width", "5 in");
    type_into(&mut w, "pagesetup.size.height", "25 cm");
    ok(&mut w);
    let (width, height) = page_inches(&mut w);
    assert!(within(width, 5.0) && within(height, 250.0 / 25.4), "5 in is 127 mm and 25 cm is 250 mm: {width} by {height}");
    // And a unit typed on an inch drawing: millimetres.
    let mut w = drawing_in("us");
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.custom");
    w.rest();
    type_into(&mut w, "pagesetup.size.width", "254 mm");
    type_into(&mut w, "pagesetup.size.height", "12");
    ok(&mut w);
    let (width, height) = page_inches(&mut w);
    assert!(within(width, 10.0) && within(height, 12.0), "254 mm is 10 inches and a plain 12 is inches: {width} by {height}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// On an inch drawing a plain number is inches, as it was: 11 is 11 inches, and the boxes show Letter as 8.5 by 11.
#[test]
fn a_custom_size_on_an_inch_drawing_is_typed_in_inches() {
    let mut w = drawing_in("us");
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "8.5", "height": "11"}));
    press(&mut w, "pagesetup.size.custom");
    w.rest();
    type_into(&mut w, "pagesetup.size.width", "11");
    type_into(&mut w, "pagesetup.size.height", "8.5");
    ok(&mut w);
    let (width, height) = page_inches(&mut w);
    assert!(within(width, 11.0) && within(height, 8.5), "{width} by {height}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The number the boxes show reads back as the same size: Custom size chosen and OK pressed with nothing typed leaves the page exactly as it was, an A4 page
/// (8.2677 in) and a page of an odd size alike.
#[test]
fn ok_with_the_custom_boxes_as_they_were_shown_changes_nothing() {
    for (units, width, height) in
        [("metric", 210.0 / 25.4, 297.0 / 25.4), ("metric", 7.123_456_789, 9.876_543_21), ("us", 7.123_456_789, 9.876_543_21)]
    {
        let mut w = drawing_in(units);
        run_command(&mut w, "page.size", json!({"width": width, "height": height}));
        run_command(&mut w, "page.auto_size", json!({"on": false}));
        let before = setup(&mut w);
        open_tab(&mut w, "Page Size");
        press(&mut w, "pagesetup.size.custom");
        w.rest();
        let revision = w.state().session().revision();
        ok(&mut w);
        assert_eq!(setup(&mut w), before, "{units} {width}: the page keeps its size to the last digit");
        assert_eq!(w.state().session().revision(), revision, "{units} {width}: nothing was sent");
    }
}

/// Measurement units chosen on the Page Properties tab with the dialog open move the boxes to the new unit and keep the size: A4 is 210 by 297 mm, 21 by 29.7 cm,
/// and in inches (the unit of a page counting in feet or yards, which are no paper units) 8.267717 by 11.692913; meters count as millimetres.
#[test]
fn a_unit_chosen_on_the_page_properties_tab_shows_the_same_size_in_that_unit() {
    let mut w = drawing_in("metric");
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "210", "height": "297"}));
    press(&mut w, "pagesetup.tab.Page Properties");
    w.rest();
    choose(&mut w, "pagesetup.units", "pagesetup.units.Centimeters");
    press(&mut w, "pagesetup.tab.Page Size");
    w.rest();
    assert_eq!(size_tab(&w)["custom"], json!({"width": "21", "height": "29.7"}), "A4 in centimetres");
    press(&mut w, "pagesetup.tab.Page Properties");
    w.rest();
    choose(&mut w, "pagesetup.units", "pagesetup.units.Feet (decimal)");
    press(&mut w, "pagesetup.tab.Page Size");
    w.rest();
    assert_eq!(size_tab(&w)["custom"], json!({"width": "8.267717", "height": "11.692913"}), "feet are no paper unit: inches on a page of inches");
    press(&mut w, "pagesetup.tab.Page Properties");
    w.rest();
    choose(&mut w, "pagesetup.units", "pagesetup.units.Millimeters");
    press(&mut w, "pagesetup.tab.Page Size");
    w.rest();
    assert_eq!(size_tab(&w)["custom"], json!({"width": "210", "height": "297"}), "and back in millimetres it is A4 again");
    // The size a person typed in one unit is the same size in the next.
    press(&mut w, "pagesetup.size.custom");
    w.rest();
    type_into(&mut w, "pagesetup.size.width", "250");
    press(&mut w, "pagesetup.tab.Page Properties");
    w.rest();
    choose(&mut w, "pagesetup.units", "pagesetup.units.Centimeters");
    press(&mut w, "pagesetup.tab.Page Size");
    w.rest();
    assert_eq!(size_tab(&w)["custom"], json!({"width": "25", "height": "29.7"}), "250 mm typed is 25 cm after");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    assert_eq!(w.state().ui_panics(), 0);
}

/// The orientation turns the two typed sizes round on a metric drawing as it does on an inch one.
#[test]
fn the_orientation_swaps_the_typed_size_in_millimetres() {
    let mut w = drawing_in("metric");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.orientation.landscape");
    w.rest();
    assert_eq!(size_tab(&w)["custom"], json!({"width": "297", "height": "210"}));
    press(&mut w, "pagesetup.size.custom");
    w.rest();
    ok(&mut w);
    let (width, height) = page_inches(&mut w);
    assert!(within(width, 297.0 / 25.4) && within(height, 210.0 / 25.4), "{width} by {height}");
    assert_eq!(setup(&mut w)["orientation"], "landscape");
}

/// A length typed in the Page size (in measurement units) boxes of the Drawing Scale tab is a custom size on the Page Size tab in the unit the boxes there use:
/// 7425 mm at 1 : 25 is 297 mm on paper.
#[test]
fn a_length_typed_on_the_drawing_scale_tab_shows_on_the_page_size_tab_in_millimetres() {
    let mut w = drawing_in("metric");
    run_command(&mut w, "page.scale", json!({"preset": "metric_1_25"}));
    open_tab(&mut w, "Drawing Scale");
    type_into(&mut w, "pagesetup.scale.page_width", "7425 mm");
    assert_eq!(size_tab(&w)["choice"], "custom");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "297", "height": "297"}), "7425 mm at 1 : 25 is 297 mm on paper");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    assert_eq!(w.state().ui_panics(), 0);
}

/// A text that is no length is refused in words that name the unit the boxes read in, and the dialog stays open.
#[test]
fn a_custom_size_that_is_no_length_is_refused_in_the_unit_of_the_boxes() {
    for (units, words) in [("metric", "numbers above 0 in millimeters"), ("us", "numbers above 0 in inches")] {
        let mut w = drawing_in(units);
        open_tab(&mut w, "Page Size");
        press(&mut w, "pagesetup.size.custom");
        w.rest();
        type_into(&mut w, "pagesetup.size.width", "abc");
        let revision = w.state().session().revision();
        press(&mut w, "pagesetup.ok");
        w.rest();
        assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "{units}: the dialog stays");
        assert_eq!(w.state().session().revision(), revision, "{units}: and nothing was sent");
        w.get_by_label_contains(words);
    }
}
