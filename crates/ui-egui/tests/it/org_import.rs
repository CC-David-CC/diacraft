use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, fast_window_with, press};
use diacraft_engine::Session;
use diacraft_ui_egui::{DiacraftApp, canvas::picture::REST_AFTER, render_worker::bundled_drawer};
use egui_kittest::kittest::Queryable;
use serde_json::json;
use std::sync::Arc;

const HEADINGS: &str = "Identifier,Reports To,Name,Title,Team\n";
const PEOPLE: &str = "A,,Mina,Director,Design\nB,A,Jae,Manager,Print\nC,B,Lou,Analyst,Print\nD,A,Ren,Editor,Design";
fn choose_table(dir: &TempDir, filename: &str, contents: &str, ribbon: bool) -> (Window, Textures) {
    let file = dir.file(filename);
    std::fs::write(&file, contents).unwrap();
    let mut session = Session::new();
    session.execute("file.new", &json!({"template":if ribbon {"organization_chart_wizard"} else {"blank_drawing"}})).unwrap();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_employee_picker(Arc::new(move || Some(file.clone())));
    let textures = Textures::default();
    let mut w = fast_window_with(app, [1440., 900.], textures.clone());
    w.rest();
    if ribbon {
        press(&mut w, "tab.Org Chart");
        w.rest();
        press(&mut w, "ribbon.Org Chart.OrgChartDataImport");
    } else {
        press(&mut w, "tab.File");
        w.rest();
        press(&mut w, "backstage.New");
        w.rest();
        press(&mut w, "backstage.heading.Templates");
        w.rest();
        press(&mut w, "backstage.template.category");
        w.rest();
        w.get_by_label("Business").click();
        w.rest();
        press(&mut w, "backstage.tile.template.organization_chart_wizard");
        w.rest();
        press(&mut w, "backstage.detail.create");
    }
    w.rest();
    w.get_by_label("Browse…").click();
    w.rest();
    next(&mut w);
    w.get_by_label("First row contains column headings");
    (w, textures)
}

fn start(dir: &TempDir, records: &str, ribbon: bool) -> (Window, Textures) {
    let (mut w, textures) = choose_table(dir, "staff.csv", &format!("{HEADINGS}{records}"), ribbon);
    next(&mut w);
    w.get_by_label("5 · Team").click();
    w.rest();
    (w, textures)
}

fn next(w: &mut Window) {
    press(w, "wizard.finish");
    w.rest();
}

/// The words a position shows, the name then the title: its `name` member's fields where it has one (found by `org_group::parts` at any depth it reads), then the group's
/// own.
fn words(doc: &diacraft_doc::Document, page: u32, id: u32) -> Vec<String> {
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap();
    let shown = |id: u32| {
        diacraft_engine::draw::text_view(doc, page, id).map(|v| v.fields.into_iter().map(|f| f.text).collect::<Vec<_>>()).unwrap_or_default()
    };
    let mut out = diacraft_engine::draw::relayout::org_group::parts(doc, &at).name().map(|m| shown(m.id)).unwrap_or_default();
    out.extend(shown(id));
    out
}

#[test]
fn org_import_pointer_txt_delimiter_comparison() {
    let dir = TempDir::new("org-import-txt");
    let records = "Position,Reports To,Name\r\nQ17,,Mira Vale\r\nQ42,Q17,Len Reed\r\n";
    for valid in [true, false] {
        let input = if valid { records.to_owned() } else { records.replace(',', ";") };
        let (mut w, _) = choose_table(&dir, "records.txt", &input, true);
        next(&mut w);
        if valid {
            w.get_by_label("Include in Shape Data");
            next(&mut w);
            next(&mut w);
            // Each position is a group of four IDs, the group, the band, the name member the band holds and the frame: the second record's position is 5.
            let report: u32 = 5;
            let info = w.state_mut().execute("orgchart.info", &json!({"ids":[1,report]})).unwrap();
            assert_eq!((&info["selected"][1]["manager"], &info["selected"][1]["position_id"]), (&json!(1), &json!(report)), "{info}");
            let doc = w.state().session().document().unwrap();
            assert_eq!(doc.page(1).unwrap().connects.len(), 2);
            for (id, name) in [(1, "Mira Vale"), (report, "Len Reed")] {
                assert_eq!(words(doc, 1, id)[0], name);
            }
        } else {
            w.get_by_label("First row contains column headings");
            assert!(w.query_by_label("Include in Shape Data").is_none());
            press(&mut w, "wizard.cancel");
            w.rest();
            let doc = w.state().session().document().unwrap();
            assert_eq!(doc.pages.len(), 1);
            let page = doc.first_foreground_page().unwrap();
            assert!(page.shapes.is_empty() && page.connects.is_empty());
        }
    }
}

fn screenshot(w: &Window, texture: &Textures, id: &str) {
    if let Some(dir) = std::env::var_os("ORG_IMPORT_EVIDENCE") {
        save_png(&std::path::Path::new(&dir).join(format!("{id}.png")), paint(w, texture));
    }
}

#[test]
fn org_import_pointer_finish_from_file_new_and_ribbon_make_the_same_editable_chart() {
    for ribbon in [false, true] {
        let dir = TempDir::new("org-import-pointer");
        let (mut w, textures) = start(&dir, PEOPLE, ribbon);
        if !ribbon {
            screenshot(&w, &textures, "mapped-columns");
        }
        next(&mut w);
        w.get_by_label("4 employees across 1 page.");
        press(&mut w, "wizard.back");
        w.rest();
        next(&mut w);
        next(&mut w);
        assert!(!w.state().is_modal_open());
        w.advance(REST_AFTER + std::time::Duration::from_millis(1));
        w.rest();
        let picture = w.state().picture_state();
        assert!(picture["shown"]["litPixels"].as_u64().unwrap_or(0) > 1000, "{picture}");
        let info = w.state_mut().execute("orgchart.info", &json!({})).unwrap();
        assert_eq!(info["positions"], 4);
        assert_eq!(info["links"], 3);
        let session = w.state().session();
        assert_eq!(session.stencils().open_builtins(), ["orgchart"]);
        let page = session.document().unwrap().page(1).unwrap();
        assert_eq!(page.connects.len(), 6);
        let people: Vec<_> = page
            .shapes
            .iter()
            .filter_map(|shape| {
                let fields = diacraft_engine::draw::shapedata::read_fields(session.document().unwrap(), 1, shape.id).ok()?;
                let id = &fields.fields.iter().find(|f| f.label == "Identifier")?.value;
                let team = &fields.fields.iter().find(|f| f.label == "Team").unwrap().value;
                Some((id.clone(), team.clone(), words(session.document().unwrap(), 1, shape.id)))
            })
            .collect();
        assert_eq!(people.len(), 4);
        assert!(people.contains(&("C".into(), "Print".into(), vec!["Lou".into(), "Analyst".into()])));
        assert_eq!(session.history().unwrap().undo_len(), usize::from(ribbon));
        screenshot(&w, &textures, if ribbon { "ribbon-completed" } else { "file-new-completed" });
        if ribbon {
            w.state_mut().execute("edit.undo", &json!({})).unwrap();
            assert!(w.state().session().document().unwrap().page(1).unwrap().shapes.is_empty());
        }
    }
}

#[test]
fn org_import_pointer_decisions_and_valid_pagination_cancel() {
    for (records, button, pages, nodes) in [
        ("A,,Root,Chief,X\nB,X,Other,Editor,Y", "Yes", 2, 2),
        ("A,,Root,Chief,X\nB,X,Other,Editor,Y", "No", 1, 0),
        ("A,,Root,Chief,X\nB,X,Other,Editor,Y", "Cancel", 1, 0),
        ("A,,Root,Chief,X\nB,C,Beta,Editor,Y\nC,B,Cee,Editor,Y", "Yes", 1, 1),
        ("A,,Root,Chief,X\nB,C,Beta,Editor,Y\nC,B,Cee,Editor,Y", "Cancel", 1, 0),
        (PEOPLE, "Cancel", 1, 0),
    ] {
        let dir = TempDir::new("org-decision");
        let (mut w, _) = start(&dir, records, true);
        next(&mut w);
        if records != PEOPLE {
            next(&mut w);
        }
        w.get_by_label(button).click();
        w.rest();
        assert!(!w.state().is_modal_open());
        let doc = w.state().session().document().unwrap();
        assert_eq!(doc.pages.len(), pages);
        assert_eq!(doc.pages.iter().map(|p| p.shapes.len()).sum::<usize>(), nodes);
        assert!(doc.pages.iter().all(|p| p.connects.is_empty()));
    }
}

#[test]
fn org_import_pointer_duplicate_rejected_before_pagination() {
    let dir = TempDir::new("org-duplicate");
    let (mut w, _) = start(&dir, &PEOPLE.replace("D,A,Ren", "B,A,Ren"), true);
    next(&mut w);
    w.get_by_label_contains("duplicate employee identifier 'B' in rows 2 and 4");
    w.get_by_label("Include in Shape Data");
    assert!(w.state().session().document().unwrap().page(1).unwrap().shapes.is_empty());
    press(&mut w, "wizard.cancel");
    w.rest();
    assert_eq!(w.state().session().history().unwrap().undo_len(), 0);
}

#[test]
fn org_import_pointer_remaps_nonstandard_and_repeated_headings() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::NodeT;
    let dir = TempDir::new("org-map-by-column");
    let (mut w, _) = choose_table(&dir, "remapped.csv", "Boss,Field,Key,Field\n,Ali,A,Chief\nA,Bo,B,Deputy", true);
    next(&mut w);
    // The second column of the same heading is numbered, so that each column has its own.
    for (control, option) in
        [("Employee identifier", "3 · Key"), ("Reports to", "1 · Boss"), ("Display name", "2 · Field"), ("Display title", "4 · Field1")]
    {
        w.get_by_role_and_label(Role::ComboBox, control).click();
        w.rest();
        w.query_all_by_label(option).find(|n| n.accesskit_node().role() != Role::CheckBox).unwrap().click();
        w.rest();
    }
    next(&mut w);
    next(&mut w);
    // Each position is a group of four IDs, the group, the band, the name member the band holds and the frame: the second record's position is 5.
    let report: u32 = 5;
    let info = w.state_mut().execute("orgchart.info", &json!({"ids":[1,report]})).unwrap();
    assert_eq!((&info["selected"][1]["manager"], &info["selected"][1]["position_id"]), (&json!(1), &json!(report)), "{info}");
    let doc = w.state().session().document().unwrap();
    for (id, expected) in [(1, ["Ali", "Chief"]), (report, ["Bo", "Deputy"])] {
        assert_eq!(words(doc, 1, id), expected);
    }
}
