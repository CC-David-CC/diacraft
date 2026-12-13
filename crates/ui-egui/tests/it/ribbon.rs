//! The tab row and the ribbon: the order of the tabs and of the groups on each tab (test vectors),
//! what is enabled and what is not, and how the ribbon fits a window of any width.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::commands::known;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, PrefsHost, Profile, WindowPrefs};
use diacraft_ui_egui::ribbon::spec::{self, Ctl, TabContext, all_tabs, tab_names, visible_tabs};
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::keytips::{WIDE, alt_tap, keys_shown, linux_window, linux_window_with, typed};
use crate::support::{Rest, drawing_window, elements_named, press, run_command};

fn default_names() -> Vec<&'static str> {
    tab_names(TabContext::default())
}

/// A ribbon id names one thing: a control shown in two places is the same control there, and no id names two controls that differ in what they show or run,
/// nor is a group id used twice, so a tip or a map row for one never reaches another.
#[test]
fn the_ribbon_spec_holds_no_id_for_two_different_controls() {
    let mut controls: HashMap<&str, (&str, Option<&str>, &str, spec::Kind)> = HashMap::new();
    let mut groups = HashSet::new();
    for tab in all_tabs() {
        for group in tab.groups {
            assert!(groups.insert(group.id), "the group id {} is used twice", group.id);
            group.walk(&mut |ctl| {
                let what = (ctl.label, ctl.command, ctl.args, ctl.kind);
                if let Some(before) = controls.insert(ctl.id, what) {
                    assert_eq!(before, what, "the control id {} names two different controls", ctl.id);
                }
            });
        }
    }
}

/// V2 (window-layout): the tabs of a default window, in order.
#[test]
fn the_tabs_of_a_default_window_are_in_the_spec_order() {
    assert_eq!(default_names(), ["File", "Home", "Insert", "Draw", "Design", "Data", "Process", "Review", "View", "Help"]);
}

/// Developer between View and Help once it is on; Org Chart after Developer, if on, else after View, before Help.
#[test]
fn developer_and_org_chart_take_their_places() {
    let names = |developer, org_chart| tab_names(TabContext { developer, org_chart, ..TabContext::default() });
    assert_eq!(names(true, false), ["File", "Home", "Insert", "Draw", "Design", "Data", "Process", "Review", "View", "Developer", "Help"]);
    assert_eq!(names(false, true), ["File", "Home", "Insert", "Draw", "Design", "Data", "Process", "Review", "View", "Org Chart", "Help"]);
    assert_eq!(names(true, true)[9..], ["Developer", "Org Chart", "Help"]);
}

/// The drawn row, not only the table: the tab buttons stand in the same order from left to right, File first.
#[test]
fn the_drawn_tab_row_follows_the_table() {
    let window = drawing_window([1280.0, 720.0]);
    let mut drawn: Vec<(String, Rect, bool)> = elements_named(&window, "tab.");
    drawn.sort_by(|a, b| a.1.min.x.total_cmp(&b.1.min.x));
    let labels: Vec<&str> = drawn.iter().map(|(n, ..)| n.strip_prefix("tab.").unwrap_or(n)).collect();
    assert_eq!(labels, default_names());
    assert!(drawn.iter().all(|(_, _, enabled)| *enabled), "every tab can be opened");
    // On one row.
    let y = drawn[0].1.center().y;
    assert!(drawn.iter().all(|(_, r, _)| (r.center().y - y).abs() < 1.0));
}

#[test]
fn ribbon_tab_labels_follow_the_interface_language_without_renaming_controls() {
    let host = Arc::new(MemoryHost::default());
    host.write_config("schema_version = 1\n[interface]\ndisplay_language = \"de-DE\"\n").unwrap();
    let (profile, _) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    let app = DiacraftApp::new(diacraft_engine::Session::new(), None).with_prefs(profile);
    let mut w = crate::support::window(app, [1280.0, 720.0]);

    w.get_by_label("Datei");
    w.get_by_label("Einfügen");
    assert!(w.state().element("tab.File").is_some());
    assert!(w.state().element("tab.Insert").is_some());
    w.get_by_label("Einfügen").click();
    w.step();
    assert_eq!(w.state().window_state()["tab"], "Insert");
}

/// A profile on a host of its own whose interface language is `language`; the file needs no note.
fn profile_in(language: &str) -> (Arc<MemoryHost>, Profile<WindowPrefs>) {
    let host = Arc::new(MemoryHost::default());
    host.set_config(&format!("schema_version = 1\n[interface]\ndisplay_language = \"{language}\"\n"));
    let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    assert!(report.notes.is_empty(), "{:?}", report.notes);
    (host, profile)
}

/// In German the controls at the ends of the row show German words too, while the names a program, the KeyTips and the help read stay the English ones:
/// Alt shows the boxes it shows in English, N opens Insert, and a folded ribbon's control that unfolds it has its German name and its English note.
#[test]
fn a_translated_row_keeps_its_keytips_and_the_names_programs_read() {
    let first_level = |w: &mut crate::support::Window| {
        alt_tap(w);
        let keys = keys_shown(w);
        typed(w, Key::N, "n");
        keys
    };
    let mut english = linux_window(WIDE);
    let mut german = linux_window_with(WIDE, |app| app.with_prefs(profile_in("de").1));
    for label in ["Datei", "Einfügen", "Kommentare", "Teilen"] {
        german.get_by_label(label);
    }
    for name in ["tab.File", "tab.Insert", "tab_end.Comments", "tab_end.Share"] {
        assert!(german.state().element(name).is_some(), "{name}");
    }
    assert_eq!(first_level(&mut german), first_level(&mut english));
    assert_eq!(german.state().window_state()["tab"], "Insert");
    let mut folded = linux_window_with(WIDE, |app| app.with_prefs(profile_in("de").1));
    run_command(&mut folded, "window.ribbon", serde_json::json!({"collapsed": true}));
    folded.get_by_label("Menüband ausklappen");
    assert!(folded.state().element("ribbon.expand").is_some());
}

/// A row too narrow for the German names puts the last ones behind the overflow button, which has the German name for more tabs; the menu lists the hidden
/// tabs by their German names, and one chosen there opens by its English name.
#[test]
fn the_overflow_menu_lists_the_hidden_tabs_in_the_profiles_language() {
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = crate::support::window(DiacraftApp::new(session, None).with_prefs(profile_in("de").1), [480.0, 600.0]);
    w.rest();
    w.get_by_label("Weitere Registerkarten");
    let menu = w.state().element("tab.overflow").expect("a menu for the tabs that do not fit").rect;
    crate::support::click(&mut w, menu.center());
    w.step();
    w.step();
    let help = w.state().element("tab.overflow.Help").expect("Help, the last tab, is in the menu").rect;
    w.get_by_label("Hilfe");
    crate::support::click(&mut w, help.center());
    w.step();
    w.step();
    assert_eq!(w.state().window_state()["tab"], "Help");
}

/// The language is the person's setting: a change of another setting saves it as it was written, and the next window opens in it.
#[test]
fn the_display_language_is_kept_when_the_settings_are_saved() {
    let (host, profile) = profile_in("sv");
    let mut w = crate::support::window(DiacraftApp::new(diacraft_engine::Session::new(), None).with_prefs(profile), [1280.0, 720.0]);
    w.get_by_label("Arkiv");
    w.state_mut().set_search_collapsed(true);
    w.state_mut().prefs_mut().expect("the window has its settings").flush().unwrap();
    let text = host.config_text().unwrap();
    assert!(text.contains("display_language = \"sv\"") && text.contains("collapse_search = true"), "{text}");
    let (again, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    assert!(report.notes.is_empty(), "{:?}", report.notes);
    let next = crate::support::window(DiacraftApp::new(diacraft_engine::Session::new(), None).with_prefs(again), [1280.0, 720.0]);
    next.get_by_label("Arkiv");
    next.get_by_label("Infoga");
}

/// Pictures of the tab row in each language, written to the folder `RIBBON_LANGUAGE_DUMP` names, for a person to look at: wide, narrow (the overflow menu
/// open), folded, and German with Developer and the Cross-Functional Flowchart tab showing. Not a test of anything.
#[test]
#[ignore = "writes pictures of the translated tab row to RIBBON_LANGUAGE_DUMP, for a person to look at"]
fn a_look_at_the_translated_tab_row() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("RIBBON_LANGUAGE_DUMP").expect("RIBBON_LANGUAGE_DUMP names the folder to write to"));
    let shots: &[(&str, f32, &str)] = &[
        ("de", 1280.0, "wide"),
        ("de", 640.0, "menu"),
        ("de", 1280.0, "folded"),
        ("de", 1920.0, "all-tabs"),
        ("da", 1280.0, "wide"),
        ("es", 1280.0, "wide"),
        ("fr", 1280.0, "wide"),
        ("it", 1280.0, "wide"),
        ("sv", 1280.0, "wide"),
        ("en", 1280.0, "wide"),
    ];
    for &(language, width, what) in shots {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
            .with_prefs(profile_in(language).1);
        let mut w: crate::support::Window = egui_kittest::Harness::builder()
            .with_size([width, 400.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        match what {
            "menu" => {
                if let Some(menu) = w.state().element("tab.overflow").map(|e| e.rect) {
                    crate::support::click(&mut w, menu.center());
                    w.rest();
                }
            }
            "folded" => run_command(&mut w, "window.ribbon", serde_json::json!({"collapsed": true})),
            "all-tabs" => {
                run_command(&mut w, "window.developer", serde_json::json!({"on": true}));
                let lanes = serde_json::json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2});
                w.state_mut().execute("swimlane.create", &lanes).unwrap();
            }
            _ => {}
        }
        w.rest();
        save_png(&dir.join(format!("{language}-{width}-{what}.png")), paint(&w, &textures));
    }
}

/// A search box in the title bar and none on the tab row; Comments, Share (disabled) at the right end of the row.
#[test]
fn search_is_in_the_title_bar_and_comments_and_share_end_the_tab_row() {
    let window = drawing_window([1280.0, 720.0]);
    let search = window.state().element("titlebar.search").expect("a search box in the title bar").clone();
    let tab_y = window.state().element("tab.Home").unwrap().rect.center().y;
    assert!(search.rect.center().y < tab_y, "the search box is above the tab row");
    assert!(search.enabled, "it finds commands");
    let last_tab = window.state().element("tab.Help").unwrap().rect;
    let (comments, share) = (window.state().element("tab_end.Comments").unwrap().clone(), window.state().element("tab_end.Share").unwrap().clone());
    assert!(last_tab.right() < comments.rect.left() && comments.rect.right() <= share.rect.left(), "Comments, then Share, after the tabs");
    assert!(!comments.enabled && !share.enabled);
    // And on the same row as the tabs.
    assert!((comments.rect.center().y - tab_y).abs() < 6.0);
}

/// The labels of the groups the window draws on `tab`, left to right.
fn drawn_groups(window: &crate::support::Window, tab: &str) -> Vec<String> {
    let prefix = format!("ribbon.{tab}.group.");
    let mut found = elements_named(window, &prefix);
    found.sort_by(|a, b| a.1.min.x.total_cmp(&b.1.min.x));
    found.into_iter().map(|(n, ..)| n.strip_prefix(&prefix).unwrap_or(&n).to_owned()).collect()
}

/// The groups of each tab, in order, as the window draws them. Wide, so that none is folded.
#[test]
fn each_tab_draws_its_groups_in_the_spec_order() {
    let vectors: [(&str, &[&str]); 8] = [
        ("Home", &["Clipboard", "Font", "Paragraph", "Tools", "Shape Styles", "Arrange", "Editing"]),
        ("Insert", &["Pages", "Illustrations", "Diagram Parts", "Links", "Text"]),
        ("Design", &["Page Setup", "Themes", "Variants", "Backgrounds", "Layout"]),
        ("Data", &["Create from Data", "External Data", "Data Graphics", "Display Data", "Show/Hide", "Advanced Data Linking"]),
        ("Review", &["Proofing", "Accessibility", "Language", "Comments", "Reports", "Compare"]),
        ("View", &["Export", "Views", "Show", "Zoom", "Visual Aids", "Window", "Macros"]),
        ("Process", &["Subprocess", "Diagram Validation", "SharePoint Workflow", "Export"]),
        ("Help", &["Help & Support"]),
    ];
    let mut window = drawing_window([2400.0, 800.0]);
    for (tab, groups) in vectors {
        run_command(&mut window, "window.tab", json!({ "tab": tab }));
        assert_eq!(drawn_groups(&window, tab), groups, "the {tab} tab");
    }
    // Developer is off until turned on, then has its groups.
    assert!(window.state().element("tab.Developer").is_none());
    run_command(&mut window, "window.developer", json!({ "on": true }));
    run_command(&mut window, "window.tab", json!({ "tab": "Developer" }));
    assert_eq!(drawn_groups(&window, "Developer"), ["Code", "Add-ins", "Controls", "Shape Design", "Stencil", "Show/Hide", "Tools"]);
}

/// Exactly one group labelled Themes with Variants next to it, and no Insights group.
#[test]
fn design_has_one_themes_group_and_review_has_no_insights_group() {
    let design = spec::tab_by_label("Design").unwrap();
    assert_eq!(design.groups.iter().filter(|g| g.label == "Themes").count(), 1);
    let review = spec::tab_by_label("Review").unwrap();
    assert!(!review.groups.iter().any(|g| g.label == "Insights"));
}

/// The tabs' tables and the map agree on the first and the last tab of the core list (ribbon map V1: Home first).
#[test]
fn the_tables_start_at_home_and_every_group_has_controls() {
    assert_eq!(visible_tabs(TabContext::default())[0].label, "Home");
    for tab in all_tabs() {
        for group in tab.groups {
            assert!(!group.top_level().is_empty(), "{} / {} is empty", tab.label, group.label);
            assert!(!group.label.is_empty());
        }
    }
}

/// Every control that names a command names one that exists, in the engine or in the window.
#[test]
fn every_control_that_names_a_command_names_a_registered_one() {
    let mut named = 0;
    for tab in all_tabs() {
        for group in tab.groups {
            group.walk(&mut |c| {
                if let Some(command) = c.command {
                    named += 1;
                    assert!(known(command), "{} / {}: `{command}` is not a registered command", tab.label, c.id);
                }
            });
        }
    }
    assert!(named >= 5, "the ribbon names {named} commands: the walk found too few");
}

/// Only what works is enabled: a control is enabled exactly when a command it names can run now (or a menu holds one that can),
/// and every other control is drawn disabled, with no click to take.
#[test]
fn a_control_is_enabled_only_if_a_command_is_wired_to_it() {
    let mut window = drawing_window([2400.0, 800.0]);
    let mut enabled_seen = Vec::new();
    // Developer, Org Chart, Container Format and Cross-Functional Flowchart are not on the row until their object is there (the last two are tested in `container.rs` and `swimlane.rs`).
    for tab in all_tabs()
        .into_iter()
        .filter(|t| !matches!(t.label, "Developer" | "Org Chart" | "Container Format" | "Cross-Functional Flowchart" | "ShapeSheet Design"))
    {
        run_command(&mut window, "window.tab", json!({ "tab": tab.label }));
        for group in tab.groups {
            let mut tops = group.top_level();
            tops.extend(group.launcher.iter());
            for ctl in tops {
                let name = format!("ribbon.{}.{}", tab.label, ctl.id);
                let Some(drawn) = window.state().element(&name) else { panic!("{name} was not drawn") };
                // The Shape Styles launcher asks for a selection in its arguments, which a command alone cannot say: its own test holds it.
                if ctl.id == "ObjectFormatDialog" {
                    assert!(!drawn.enabled, "{name}: the launcher waits for a selection");
                    continue;
                }
                // The Data Graphics gallery waits for a page with shapes, which its command alone cannot say: `data_graphic_fields.rs` holds it.
                if ctl.id == "DataGraphicCalloutsGallery" {
                    assert!(!drawn.enabled, "{name}: the gallery waits for a shape");
                    continue;
                }
                let wired = |c: &spec::Ctl| {
                    // A gallery follows its own command: its strip is its main action, and a menu row inside it may be about
                    // something else (the Variants menu's colour sets wait with the variants for a theme).
                    if c.kind == spec::Kind::Gallery {
                        return c.command.is_some_and(|cmd| window.state().command_enabled(cmd).is_ok());
                    }
                    let mut any = false;
                    c.walk(&mut |i| any |= i.command.is_some_and(|cmd| window.state().command_enabled(cmd).is_ok()));
                    any
                };
                assert_eq!(drawn.enabled, wired(ctl), "{name}: enabled {} but wired {}", drawn.enabled, wired(ctl));
                if drawn.enabled {
                    enabled_seen.push(ctl.id);
                }
            }
        }
    }
    // The controls that work today: Pointer Tool, Connector, Text and Text Block, the Drawing Tools menu, Select (it holds Select All), Ruler, Grid, Guides,
    // Task Panes (it holds Shapes), Fit to Window, Page Width, New Page and Text Box (split buttons: their own parts add a page and turn the Text tool on), and the Design tab's
    // Orientation, Size, Auto Size and the launchers of Page Setup, and
    // the View tab's Dynamic Grid, Connection Points and the launcher of Visual Aids, the Snap & Glue dialog, and its Snap and Snap to Grid boxes
    // and the Zoom dialog's button, and the Design tab's Themes gallery and Connectors menu; its Variants gallery waits for a theme, as its variants do,
    // the Draw tab's Lasso Select the Home tab's Find menu (it holds Find and Replace) and the Insert tab's Pictures menu (Link, Field and Symbol need a shape selected) and its Callout gallery.
    for id in [
        "PointerTool",
        "ConnectorTool",
        "TextTool",
        "TextBlockTool",
        "DrawingToolsMenu",
        "SelectMenu",
        "ShowRuler",
        "ShowGrid",
        "ShowGuides",
        "TaskPanesMenu",
        "ZoomFitToWindow",
        "ZoomPageWidth",
        "BlankPageInsertMenu",
        "TextBoxInsertMenu",
        "PageOrientation",
        "PageSize",
        "AutoSizePage",
        "PageSetupDialog",
        "PageSetupPageDialog",
        // The Layout group's launcher opens Page Setup on Layout and Routing.
        "PageSetupLayoutAndRoutingDialog",
        "DynamicGrid",
        "ConnectionPoints",
        "AutoConnect",
        "SnapAndGlueDialog",
        "SnapToggle",
        "SnapToGrid",
        "ZoomDialog",
        "ThemesGallery",
        // Design, Backgrounds: the Backgrounds and Borders & Titles galleries put a design on the page wherever there is a drawing.
        "BackgroundsGallery",
        "BordersAndTitlesGallery",
        "ConnectorsGallery",
        "LassoSelect",
        "FindMenu",
        "LayersMenu",
        "FlyoutAnchorInsertPictures",
        // The Insert tab's Container gallery adds a container wherever there is a drawing.
        "ContainerGallery",
        "CalloutGallery",
        // The Data tab's Shape Data Window box opens the pane wherever there is a drawing.
        "ShapeDataWindow",
        // The Data tab's Data Graphic Fields box opens the pane wherever there is a drawing.
        "DataOptionsPane",
        // The Data tab's Advanced Data Graphics menu: Create New Data Graphic... and Apply after Linking Data to Shapes work wherever there is a drawing.
        "DataGraphicsGallery",
        // The Data tab's Insert Legend menu: Horizontal and Vertical work wherever there is a drawing.
        "LegendInsertGallery",
        // The Data tab's External Data Window box opens that window wherever there is a drawing, with data or without.
        "ExternalDataWindow",
        // The Review tab's Comments group: New Comment and the split button of the Comments pane.
        "ReviewNewComment",
        "CommentsPaneSplitButton",
        // Review, Accessibility, Check Accessibility opens the Accessibility pane wherever there is a drawing.
        "AccessibilityChecker",
        // Process, Diagram Validation, Check Diagram and Issues Window work wherever there is a drawing; the Ignore menu waits for an issue.
        "DiagramCheckMenu",
        "IssuesWindow",
        // View, Show, Page Breaks is a box of the drawing; the Position menu and Re-Layout Page wait for a shape.
        "ShowPageBreaks",
        // Review, Reports, Shape Reports opens the Reports dialog wherever there is a drawing.
        "ShapeReports",
        // Review, Compare, Compare Drawings opens the dialog of Compare Drawings wherever there is a drawing.
        "CompareDrawings",
        // Data, External Data, Quick Import and Custom Import open their dialogs wherever there is a drawing.
        "QuickDataLinkDataToShapes",
        "DataLinkDataToShapes",
        // Data, External Data, Refresh All: its own part waits for a data set, but the menu's check item Autolink After Refresh is live wherever there is a drawing, as the census read it
        // with no data set, so the split button is live.
        "RefreshMenu",
        // View, Show's launcher opens the Ruler & Grid dialog wherever there is a drawing.
        "RulerAndGridDialog",
        // View, Views, Presentation Mode starts the mode wherever there is a drawing.
        "ViewFullScreenView",
        // Home, Font, Paragraph and Shape Styles set what the next shapes drawn take with nothing selected: the 22 controls of the
        // census's live list, and the three text direction buttons, which send the same commands. Rotate Text, Quick Styles, Effects and the Font and Paragraph launchers wait for a shape.
        "Font",
        "FontSize",
        "FontSizeIncrease",
        "FontSizeDecrease",
        "Bold",
        "Italic",
        "Underline",
        "Strikethrough",
        "ChangeCaseDialogClassic",
        "FontColorGallery",
        "TextAlignTop",
        "TextAlignMiddle",
        "TextAlignBottom",
        "Bullets",
        "TextDirectionLeftToRight",
        "TextDirectionRightToLeft",
        "AlignLeft",
        "AlignCenter",
        "AlignRight",
        "AlignJustify",
        "TextDirectionVertical",
        "IndentDecreaseWord",
        "IndentIncreaseWord",
        "FillColorGallery",
        "LineColorGallery",
        // Help, Help opens the Help pane, with or without a drawing.
        "Help",
    ] {
        assert!(enabled_seen.contains(&id), "{id} should work: {enabled_seen:?}");
    }
    // 44 at the merge base 708a66fa8: took one away (43) and main added two (45 on its line); WAVE1's Ruler & Grid launcher makes 46,
    // View, Views, Presentation Mode 47, the 25 controls makes live with nothing selected 72, and the Variants
    // gallery, which waits for a theme, 71, the Help tab's Help button 72, its Contact Support, Feedback, Show Training, What's New and About DiaCraft
    // 77, the Review tab's Compare Drawings 78, Process, Check Diagram and Issues Window 80, the Data tab's External Data
    // Window box 81, its Quick Import and Custom Import 83, Refresh All, whose menu holds Autolink After Refresh
    // 84, its Advanced Data Graphics menu 85, and Data, Display Data, Insert Legend 86.
    assert_eq!(enabled_seen.len(), 86, "{enabled_seen:?}");
}

/// A disabled control says so to assistive technology too, and an enabled one does not.
#[test]
fn disabled_controls_are_disabled_in_the_accessibility_tree() {
    let mut window = drawing_window([2400.0, 800.0]);
    let disabled = |window: &crate::support::Window, label: &str| window.get_by_label(label).accesskit_node().is_disabled();
    assert!(disabled(&window, "Cut"), "Cut does nothing yet");
    assert!(disabled(&window, "Paste"));
    run_command(&mut window, "window.tab", json!({ "tab": "View" }));
    assert!(!disabled(&window, "Grid"));
    assert!(!disabled(&window, "Ruler"));
    assert!(!disabled(&window, "Page Breaks"), "the drawing's box");
    assert!(!disabled(&window, "Connection Points"), "a window setting");
    assert!(!disabled(&window, "AutoConnect"), "the drawing's box");
}

/// Clicking an enabled control runs its command and the window shows the result.
#[test]
fn clicking_the_enabled_controls_runs_their_commands() {
    let mut window = drawing_window([2400.0, 800.0]);
    run_command(&mut window, "window.tab", json!({ "tab": "View" }));
    assert!(window.state().canvas_report().grid_lines.0 > 0 && window.state().canvas_report().rulers);
    window.get_by_label("Grid").click();
    window.step();
    window.step();
    assert_eq!(window.state().canvas_report().grid_lines, (0, 0), "the grid check box turned the grid off");
    window.get_by_label("Ruler").click();
    window.step();
    window.step();
    assert!(!window.state().canvas_report().rulers, "and the ruler check box turned the rulers off");
    window.get_by_label("Grid").click();
    window.step();
    window.step();
    assert!(window.state().canvas_report().grid_lines.0 > 0, "and on again");

    // Zoom in, then Fit to Window brings the page back to fit.
    run_command(&mut window, "view.zoom", json!({ "percent": 200 }));
    window.get_by_label("Fit to Window").click();
    window.step();
    window.step();
    let area = window.state().element("canvas").unwrap().rect;
    let page = window.state().canvas_report().page.unwrap();
    assert!(area.contains_rect(page), "{page:?} is not inside {area:?} after Fit");

    // Insert, New Page's arrow, Blank Page. The split's own part adds a page by itself.
    run_command(&mut window, "window.tab", json!({ "tab": "Insert" }));
    window.get_by_label("New Page options").click();
    window.step();
    window.step();
    window.get_by_label("Blank Page").click();
    window.step();
    window.step();
    assert_eq!(window.state().session().document().unwrap().pages.len(), 2);
}

/// A tab opens by a click, and a double click folds the ribbon to the tab row alone and another unfolds it.
#[test]
fn a_tab_opens_by_a_click_and_the_ribbon_folds_to_the_tab_row() {
    let mut window = drawing_window([1280.0, 720.0]);
    window.get_by_label("View").click();
    window.step();
    window.step();
    assert_eq!(window.state().window_state()["tab"], "View");
    assert!(window.state().element("ribbon.View.ZoomFitToWindow").is_some());
    let canvas_before = window.state().element("canvas").unwrap().rect;

    run_command(&mut window, "window.ribbon", json!({ "collapsed": true }));
    assert!(window.state().element("ribbon.View.ZoomFitToWindow").is_none(), "no ribbon body while folded");
    assert!(window.state().element("tab.View").is_some(), "the tab row stays");
    assert!(window.state().element("canvas").unwrap().rect.height() > canvas_before.height() + 50.0, "the freed height goes to the drawing area");

    // A click on a tab unfolds it.
    window.get_by_label("Insert").click();
    window.step();
    window.step();
    assert!(!window.state().window_state()["ribbonCollapsed"].as_bool().unwrap());
    assert!(window.state().element("ribbon.Insert.BlankPageInsertMenu").is_some());
}

/// Ctrl+F1 folds the ribbon to the tab row, and pressing it again unfolds it, as the ribbon's own control does.
#[test]
fn ctrl_f1_folds_the_ribbon_and_unfolds_it() {
    let mut window = drawing_window([1280.0, 720.0]);
    assert_eq!(window.state().window_state()["ribbonCollapsed"], false, "the ribbon starts unfolded");
    crate::editing::key(&mut window, Key::F1, Modifiers::COMMAND);
    assert_eq!(window.state().window_state()["ribbonCollapsed"], true, "Ctrl+F1 folds the ribbon");
    crate::editing::key(&mut window, Key::F1, Modifiers::COMMAND);
    assert_eq!(window.state().window_state()["ribbonCollapsed"], false, "Ctrl+F1 unfolds it again");
}

/// The ribbon never clips a group: at every width, every group of every tab is on screen, folded if it must be.
#[test]
fn the_ribbon_folds_groups_rather_than_clipping_them() {
    for width in [480.0, 640.0, 800.0, 1024.0, 1280.0, 1920.0] {
        let mut window = drawing_window([width, 720.0]);
        for tab in all_tabs()
            .into_iter()
            .filter(|t| !matches!(t.label, "Developer" | "Org Chart" | "Container Format" | "Cross-Functional Flowchart" | "ShapeSheet Design"))
        {
            run_command(&mut window, "window.tab", json!({ "tab": tab.label }));
            let prefix = format!("ribbon.{}.group.", tab.label);
            let groups = elements_named(&window, &prefix);
            assert_eq!(groups.len(), tab.groups.len(), "{} at {width}: a group is missing", tab.label);
            for (name, rect, _) in groups {
                assert!(rect.min.x >= 0.0 && rect.max.x <= width + 0.5, "{name} at {width} leaves the window: {rect:?}");
            }
        }
    }
}

/// Measured captions reserve a separate region for their dialog launcher, including compact groups.
#[test]
fn group_captions_leave_room_for_their_launchers_at_narrow_widths() {
    for width in [480.0, 540.0, 640.0, 800.0, 1280.0] {
        let mut window = drawing_window([width, 720.0]);
        for tab in visible_tabs(TabContext::default()) {
            run_command(&mut window, "window.tab", json!({ "tab": tab.label }));
            for group in tab.groups {
                let Some(launcher) = group.launcher else { continue };
                let Some(caption) = window.state().element(&format!("ribbon.{}.caption.{}", tab.label, group.id)) else {
                    continue; // A folded group has its caption in the folded button and no launcher.
                };
                let button = window.state().element(&format!("ribbon.{}.{}", tab.label, launcher.id)).unwrap();
                assert!(
                    caption.rect.right() + 3.0 <= button.rect.left(),
                    "{} at {width}: caption {:?}, launcher {:?}",
                    group.label,
                    caption.rect,
                    button.rect
                );
            }
        }
    }
}

/// A group folded to one button opens the whole group, and its controls are there.
#[test]
fn a_folded_group_opens_into_the_whole_group() {
    // Home is the widest tab: at the smallest window the groups at its right end fold.
    let mut window = drawing_window([480.0, 720.0]);
    let mut folds = elements_named(&window, "ribbon.Home.fold.");
    folds.sort_by(|a, b| a.1.min.x.total_cmp(&b.1.min.x));
    assert!(!folds.is_empty(), "a 480 point window folds some groups of Home");
    // Folding goes from the right, so the last group (Editing) is folded.
    let (name, rect, enabled) = folds.last().cloned().unwrap();
    assert!(name.ends_with("GroupEditing") && enabled, "{name}");
    assert!(window.state().element("ribbon.Home.ReplaceShape").is_none(), "folded, its controls are not on the ribbon");
    crate::support::click(&mut window, rect.center());
    window.step();
    window.step();
    let drawn: Vec<String> = elements_named(&window, "ribbon.Home.").into_iter().map(|e| e.0).collect();
    assert!(
        drawn.iter().any(|n| n == "ribbon.Home.ReplaceShape") && drawn.iter().any(|n| n == "ribbon.Home.SelectMenu"),
        "the opened group draws its controls: {drawn:?}"
    );
}

/// The window's text stays inside it and the bars do not overlap at narrow and wide sizes, with the File view open too.
#[test]
fn the_title_bar_and_status_bar_hold_at_narrow_and_wide_sizes() {
    for size in [[480.0, 320.0], [640.0, 400.0], [1280.0, 720.0], [3000.0, 900.0]] {
        let window = drawing_window(size);
        let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::from(size));
        for name in ["titlebar.name", "qat.Undo", "tab.File", "status.page", "status.fit", "page-tabs.add", "canvas"] {
            let e = window.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn at {size:?}"));
            assert!(screen.contains_rect(e.rect), "{name} leaves the {size:?} window: {:?}", e.rect);
        }
        let title = window.state().element("titlebar.name").unwrap().rect;
        let undo = window.state().element("qat.Undo").unwrap().rect;
        assert!(!title.intersects(undo), "the name overlaps the toolbar at {size:?}");
        if let Some(search) = window.state().element("titlebar.search") {
            assert!(!title.intersects(search.rect), "the name overlaps the search box at {size:?}");
        }
    }
}

/// A row too short for its tabs puts the ones that do not fit in a menu, and none is clipped.
#[test]
fn a_narrow_tab_row_puts_the_tabs_that_do_not_fit_in_a_menu() {
    let wide = drawing_window([1280.0, 720.0]);
    assert!(wide.state().element("tab.overflow").is_none(), "a wide row needs no menu");
    for width in [480.0, 560.0] {
        let mut window = drawing_window([width, 600.0]);
        let tabs = elements_named(&window, "tab.");
        for (name, rect, _) in tabs.iter().filter(|(n, ..)| n != "tab.overflow" && !n.starts_with("tab.overflow.")) {
            assert!(rect.max.x <= width + 0.5, "{name} leaves a {width} point window: {rect:?}");
        }
        let shown = tabs.iter().filter(|(n, ..)| !n.starts_with("tab.overflow")).count();
        assert!(shown >= 2, "File and at least one more tab show at {width}");
        if shown < default_names().len() {
            // The rest are behind the menu button, and a click on one opens it.
            let menu = window.state().element("tab.overflow").expect("a menu button for the rest").rect;
            crate::support::click(&mut window, menu.center());
            window.step();
            window.step();
            let listed = elements_named(&window, "tab.overflow.");
            assert_eq!(listed.len() + shown, default_names().len(), "every tab is on the row or in the menu at {width}");
            assert!(window.state().element("tab.Help").is_none() || window.state().element("tab.overflow.Help").is_none());
            let (name, rect, _) = listed.last().cloned().unwrap();
            crate::support::click(&mut window, rect.center());
            window.step();
            window.step();
            assert_eq!(
                format!("tab.overflow.{}", window.state().window_state()["tab"].as_str().unwrap()),
                name,
                "the tab chosen from the menu opens"
            );
        }
    }
}

/// A window that has nothing to animate comes to rest at every width: a layout that asks for another frame forever (a scroll
/// asked for in each frame, say) would keep the app repainting and burn the processor. `drawing_window` runs until the
/// window settles, and fails if it does not.
#[test]
fn the_window_comes_to_rest_at_every_width() {
    for width in (480..=1200).step_by(20) {
        let _ = drawing_window([width as f32, 500.0]);
    }
}

// The font-size box takes the census caption "Font Size".
#[test]
fn the_font_size_box_is_captioned_font_size_and_confirmed() {
    let mut seen: Vec<(&str, &str, bool)> = Vec::new();
    for tab in all_tabs() {
        for group in tab.groups {
            group.walk(&mut |c| seen.push((c.id, c.label, c.confirmed)));
        }
    }
    let (_, label, confirmed) = *seen.iter().find(|(id, ..)| *id == "FontSize").expect("the Home tab has the font-size box");
    assert_eq!(label, "Font Size");
    assert!(confirmed, "the census confirms Font Size");
}

// The menu items that open dialogs keep their dots.
#[test]
fn the_dialog_items_keep_their_dots() {
    let mut seen: Vec<(&str, &str, bool)> = Vec::new();
    for tab in all_tabs() {
        for group in tab.groups {
            group.walk(&mut |c| seen.push((c.id, c.label, c.confirmed)));
        }
    }
    for (id, label) in [("PasteSpecialDialog", "Paste Special..."), ("FindDialog", "Find..."), ("ReplaceDialog", "Replace...")] {
        let (_, found, confirmed) = *seen.iter().find(|(seen_id, ..)| *seen_id == id).unwrap_or_else(|| panic!("{id} is in the table"));
        assert_eq!(found, label, "{id}");
        assert!(confirmed, "{id} is confirmed");
    }
}

/// The control with `id` in the table, its own and its items' rows walked.
fn find_ctl(id: &str) -> Ctl {
    let mut found = None;
    for tab in all_tabs() {
        for group in tab.groups {
            group.walk(&mut |c| {
                if c.id == id && found.is_none() {
                    found = Some(*c);
                }
            });
        }
    }
    found.unwrap_or_else(|| panic!("{id} is in the table"))
}

// The Insert tab's connector tool takes the census caption "Connector".
#[test]
fn the_insert_connector_tool_is_captioned_connector() {
    let connector = find_ctl("QuickConnectorTool");
    assert_eq!(connector.label, "Connector");
    assert!(connector.confirmed, "the census confirms Connector");
}

// The Text Box menu's horizontal item takes the census caption "Draw Horizontal Text Box".
#[test]
fn the_horizontal_text_box_is_captioned_draw_horizontal_text_box() {
    let item = find_ctl("TextBoxInsertHorizontal");
    assert_eq!(item.label, "Draw Horizontal Text Box");
    assert!(item.confirmed, "the census confirms Draw Horizontal Text Box");
}

// The four captions of the Change Case menu.
#[test]
fn the_change_case_items_take_the_census_captions() {
    for (id, label) in
        [("TextNormalCase", "Normal"), ("TextAllCaps", "All Caps"), ("TextInitialCaps", "Capitalize Each Word"), ("TextSmallCaps", "Small Caps")]
    {
        let item = find_ctl(id);
        assert_eq!(item.label, label, "{id}");
        assert!(item.confirmed, "the census confirms {label}");
    }
}

// The census confirms Object and Symbol.
#[test]
fn object_and_symbol_are_confirmed() {
    for (id, label) in [("OleObjectctInsert", "Object"), ("SymbolInsertGallery", "Symbol")] {
        let control = find_ctl(id);
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
}

// The Connectors menu's right-angle row takes the census caption "Right Angle".
#[test]
fn the_right_angle_connector_row_is_captioned_right_angle() {
    let row = find_ctl("ConnectorRightAngle");
    assert_eq!(row.label, "Right Angle");
    assert!(row.confirmed, "the census confirms Right Angle");
}

// The Layout launcher takes the census caption "Layout & Routing", with no dots.
#[test]
fn the_layout_launcher_is_captioned_layout_and_routing() {
    let launcher = find_ctl("PageSetupLayoutAndRoutingDialog");
    assert_eq!(launcher.label, "Layout & Routing");
    assert!(launcher.confirmed, "the census confirms Layout & Routing");
}

// The Size menu's last row takes the census caption "More Page Sizes...".
#[test]
fn more_page_sizes_keeps_its_dots() {
    let row = find_ctl("MorePageSizes");
    assert_eq!(row.label, "More Page Sizes...");
    assert!(row.confirmed, "the census confirms More Page Sizes...");
}

// The Variants menu's embellishment row takes the census caption "Embellishment".
#[test]
fn the_variants_menu_row_is_captioned_embellishment() {
    let row = find_ctl("EmbellishmentGallery");
    assert_eq!(row.label, "Embellishment");
    assert!(row.confirmed, "the census confirms Embellishment");
}

// The census confirms the six Design captions it saw on the same controls.
#[test]
fn the_design_confirmed_captions_are_confirmed() {
    for (id, label) in [
        ("ThemeVariantsGallery", "Variants"),
        ("ThemeConnectorsGallery", "Connectors"),
        ("ThemeColorsCreateNew", "Create New Theme Colors..."),
        ("BackgroundColor", "Background Color"),
        ("PageSetupPageDialog", "Page Setup"),
        ("LayoutMoreOptions", "More Layout Options..."),
    ] {
        let control = find_ctl(id);
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
}

// The SharePoint Workflow buttons take the census captions "Stage Outline" and "Create Workflow".
#[test]
fn the_sharepoint_workflow_buttons_take_the_census_captions() {
    for (id, label) in [("CreateStageViewDiagram", "Stage Outline"), ("CreateWorkflowDiagram", "Create Workflow")] {
        let control = find_ctl(id);
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
}

// The census confirms the five Process captions it saw on the same controls.
#[test]
fn the_process_confirmed_captions_are_confirmed() {
    for (id, label) in [
        ("SubprocessBrowseToOtherDocument", "Browse to Other Document"),
        ("SubprocessEditLink", "Edit Link"),
        ("StopIgnoringThisIssue", "Stop Ignoring This Issue"),
        ("StopIgnoringRule", "Stop Ignoring Rule"),
        ("ShowIgnoredIssues", "Show Ignored Issues"),
    ] {
        let control = find_ctl(id);
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
}

// Refresh All is a split button. Its own part refreshes every data set, and its menu holds Refresh All, Refresh Data... and the check item Autolink After Refresh.
#[test]
fn refresh_all_is_a_split_button_with_two_commands_and_a_check_item() {
    let menu = find_ctl("RefreshMenu");
    assert_eq!((menu.kind, menu.command), (spec::Kind::Split, Some("window.refreshAll")));
    let items: Vec<(&str, spec::Kind, Option<&str>)> = menu.items.iter().map(|c| (c.id, c.kind, c.command)).collect();
    assert_eq!(
        items,
        [
            ("DataRefreshAllDialog", spec::Kind::Button, Some("window.refreshAll")),
            ("DataRefreshDialog", spec::Kind::Button, Some("window.refreshData")),
            ("DataAutolinkAfterRefresh", spec::Kind::Check, Some("window.autolinkAfterRefresh")),
        ]
    );
    assert_eq!(find_ctl("DataAutolinkAfterRefresh").label, "Autolink After Refresh");
}

// The Language items and Refresh Data keep their dots, and the census confirms them.
#[test]
fn the_review_and_refresh_captions_follow_the_census() {
    for (id, label) in [
        ("SetLanguage", "Set Proofing Language..."),
        ("LanguagePreferences", "Language Preferences..."),
        ("DataRefreshDialog", "Refresh Data..."),
        ("Thesaurus", "Thesaurus"),
        ("AccessibilityChecker", "Check Accessibility"),
        ("LanguageCommands", "Language"),
    ] {
        let control = find_ctl(id);
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
}

// The census confirms the eight View captions it saw on the same controls.
#[test]
fn the_view_confirmed_captions_are_confirmed() {
    for (id, label) in [
        ("DiagramNavigationPane", "Navigation"),
        ("ShapeDataWindowShowHide", "Shape Data"),
        ("SnapAndGlueDialog", "Snap & Glue"),
        ("RulerAndGridDialog", "Ruler & Grid"),
        ("WindowNew", "New Window"),
        ("WindowsArrangeAll", "Arrange All"),
        ("WindowsCascade", "Cascade"),
        ("WindowSwitchWindowsMenuWord", "Switch Windows"),
    ] {
        let control = find_ctl(id);
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
}

// The census confirms COM Add-ins, Macro Security and Master Explorer.
#[test]
fn the_developer_confirmed_captions_are_confirmed() {
    for (id, label) in [("ComAddInsDialog", "COM Add-ins"), ("MacroSecurity", "Macro Security"), ("MasterExplorer", "Master Explorer")] {
        let control = find_ctl(id);
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
}

// The Automatic Resize menu's first row takes the census caption "No Automatic Resize".
#[test]
fn the_automatic_resize_none_row_takes_the_census_caption() {
    let control = find_ctl("AutomaticResizeNone");
    assert_eq!(control.label, "No Automatic Resize");
    assert!(control.confirmed, "AutomaticResizeNone is confirmed");
}

// The Cross-Functional Flowchart Orientation rows take the census captions "Horizontal" and "Vertical".
#[test]
fn the_swimlane_orientation_rows_take_the_census_captions() {
    for (id, label) in [("SwimlaneHorizontal", "Horizontal"), ("SwimlaneVertical", "Vertical")] {
        let control = find_ctl(id);
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
}

// The Cross-Functional Flowchart Direction control and its two rows take the census captions (census F43).
#[test]
fn the_swimlane_direction_rows_take_the_census_captions() {
    for (id, label) in [("SwimlaneDirection", "Direction"), ("SwimlaneLeftToRight", "Left to Right"), ("SwimlaneRightToLeft", "Right to Left")] {
        let control = find_ctl(id);
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
}

// The Draw tab's groups take the census labels, with Tools, Pens and Convert confirmed.
#[test]
fn the_draw_tabs_groups_take_the_census_labels() {
    let tab = spec::tab_by_label("Draw").expect("the Draw tab");
    let groups: Vec<(&str, &str, bool)> = tab.groups.iter().map(|g| (g.id, g.label, g.confirmed)).collect();
    assert_eq!(
        groups,
        [
            ("GroupWrite", "Tools", true),
            ("GroupPens", "Pens", true),
            ("GroupDrawCreate", "Create", false),
            ("GroupDrawConvert", "Convert", true),
            ("GroupDrawShapeOperations", "Shape Operations", false),
        ]
    );
}

// The Draw tab's nine captions are the census's and each is confirmed.
#[test]
fn the_draw_tabs_captions_are_the_census_captions() {
    let tab = spec::tab_by_label("Draw").expect("the Draw tab");
    let mut seen = Vec::new();
    for group in tab.groups {
        group.walk(&mut |c| seen.push((c.id, c.label, c.confirmed)));
    }
    for (id, label) in [
        ("DrawSelectTool", "Select"),
        ("FingerPaintingMode", "Draw with Touch"),
        ("InkEraser", "Stroke Eraser"),
        ("PensGallery", "Pens"),
        ("PenAddFavorite", "Add Current Pen to Favorite Pens"),
        ("InkColorPicker", "Color"),
        ("LineThickness", "Thickness"),
        ("PenPressure", "Pen Pressure"),
        ("DrawConvertInkToText", "Ink to Text"),
    ] {
        let (_, found, confirmed) = *seen.iter().find(|(seen_id, ..)| *seen_id == id).unwrap_or_else(|| panic!("{id} is in the Draw tab"));
        assert_eq!(found, label, "{id}");
        assert!(confirmed, "{id} is confirmed");
    }
}

// The Comments group shows a Comments Pane split button in place of the Show Comments menu. The group
// holds New Comment and the split button, and the split's menu holds Comments Pane and Reveal Tags.
#[test]
fn the_comments_group_has_a_comments_pane_split_button_that_toggles_the_pane() {
    let review = spec::tab_by_label("Review").expect("the Review tab");
    let group = review.groups.iter().find(|g| g.id == "GroupComments").expect("the Comments group");
    let tops = group.top_level();
    let ids: Vec<&str> = tops.iter().map(|c| c.id).collect();
    assert_eq!(ids, ["ReviewNewComment", "CommentsPaneSplitButton"]);
    let split = tops.iter().find(|c| c.id == "CommentsPaneSplitButton").expect("the split button");
    assert_eq!(split.label, "Comments Pane");
    assert_eq!(split.kind, spec::Kind::Split);
    assert_eq!(split.command, Some("window.pane"));
    let items: Vec<(&str, &str)> = split.items.iter().map(|c| (c.id, c.label)).collect();
    assert_eq!(items, [("CommentingPane", "Comments Pane"), ("ShowTags", "Reveal Tags")]);
    let runs: Vec<(Option<&str>, &str, spec::Kind)> = split.items.iter().map(|c| (c.command, c.args, c.kind)).collect();
    assert_eq!(runs, [(Some("window.pane"), r#"{"pane":"comments"}"#, spec::Kind::Check), (Some("comment.markers"), "", spec::Kind::Check)]);
    assert!(split.items.iter().all(|c| c.confirmed), "the census gives both captions");
    let mut seen = Vec::new();
    group.walk(&mut |c| seen.push(c.id));
    assert!(!seen.contains(&"ShowCommentsMenu"), "the Show Comments menu is gone: {seen:?}");

    // The split's own part toggles the Comments pane.
    let mut window = drawing_window([2400.0, 800.0]);
    run_command(&mut window, "window.tab", json!({ "tab": "Review" }));
    let shows = |window: &crate::support::Window| window.state().window_state()["panes"].to_string().contains("comments");
    assert!(window.state().element("ribbon.Review.CommentsPaneSplitButton.main").is_some_and(|e| e.enabled), "the split's own part works");
    assert!(!shows(&window));
    press(&mut window, "ribbon.Review.CommentsPaneSplitButton.main");
    window.rest();
    assert!(shows(&window), "the press showed the pane");
    press(&mut window, "ribbon.Review.CommentsPaneSplitButton.main");
    window.rest();
    assert!(!shows(&window), "the second press hid it");
}

// Text Box is a split button whose own part runs `tool.text`.
#[test]
fn the_text_box_split_button_runs_the_text_tool() {
    let insert = spec::tab_by_label("Insert").expect("the Insert tab");
    let group = insert.groups.iter().find(|g| g.id == "GroupTextBoxText").expect("the Text group");
    let split = group.top_level().into_iter().find(|c| c.id == "TextBoxInsertMenu").expect("the split button");
    assert_eq!(split.label, "Text Box");
    assert_eq!(split.kind, spec::Kind::Split);
    assert_eq!(split.command, Some("tool.text"));
    let items: Vec<&str> = split.items.iter().map(|c| c.id).collect();
    assert_eq!(items, ["TextBoxInsertHorizontal", "TextBoxInsertVertical"]);

    // The split's own part turns the Text tool on in a blank drawing.
    let mut window = drawing_window([2400.0, 800.0]);
    run_command(&mut window, "window.tab", json!({ "tab": "Insert" }));
    assert!(window.state().element("ribbon.Insert.TextBoxInsertMenu.main").is_some_and(|e| e.enabled), "the split's own part works");
    press(&mut window, "ribbon.Insert.TextBoxInsertMenu.main");
    window.rest();
    assert_eq!(window.state().tool().name(), "text", "the press turned the Text tool on");
}

// New Page is a split button whose own part runs `page.add`.
#[test]
fn the_new_page_split_button_adds_a_page() {
    let insert = spec::tab_by_label("Insert").expect("the Insert tab");
    let group = insert.groups.iter().find(|g| g.id == "GroupInsertPages").expect("the Pages group");
    let split = group.top_level().into_iter().find(|c| c.id == "BlankPageInsertMenu").expect("the split button");
    assert_eq!(split.label, "New Page");
    assert_eq!(split.kind, spec::Kind::Split);
    assert_eq!(split.command, Some("page.add"));
    let items: Vec<&str> = split.items.iter().map(|c| c.id).collect();
    assert_eq!(items, ["BlankPageInsert", "BackgroundPageInsert", "DuplicateThisPage"]);

    // The split's own part adds page 2 of a one-page drawing.
    let mut window = drawing_window([2400.0, 800.0]);
    run_command(&mut window, "window.tab", json!({ "tab": "Insert" }));
    assert_eq!(window.state().session().document().unwrap().pages.len(), 1, "a one-page drawing");
    assert!(window.state().element("ribbon.Insert.BlankPageInsertMenu.main").is_some_and(|e| e.enabled), "the split's own part works");
    press(&mut window, "ribbon.Insert.BlankPageInsertMenu.main");
    window.rest();
    assert_eq!(window.state().session().document().unwrap().pages.len(), 2, "the press added page 2 of 2");
}

// The Developer tab's Stencil group is two buttons, "New Stencil (US Units)" then "New Stencil (Metric)", and no New Stencil menu.
#[test]
fn the_developer_stencil_group_is_two_buttons() {
    let developer = spec::tab_by_label("Developer").expect("the Developer tab");
    let group = developer.groups.iter().find(|g| g.id == "GroupNewStencil").expect("the Stencil group");
    let tops = group.top_level();
    let ids: Vec<&str> = tops.iter().map(|c| c.id).collect();
    assert_eq!(ids, ["NewBlankStencilUS", "NewBlankStencilMetric"]);
    for (id, label) in [("NewBlankStencilUS", "New Stencil (US Units)"), ("NewBlankStencilMetric", "New Stencil (Metric)")] {
        let control = tops.iter().find(|c| c.id == id).expect("the button");
        assert_eq!(control.label, label, "{id}");
        assert!(control.confirmed, "{id} is confirmed");
    }
    let mut seen = Vec::new();
    for group in developer.groups {
        group.walk(&mut |c| seen.push(c.id));
    }
    assert!(!seen.contains(&"NewBlankStencil"), "the New Stencil menu is gone from the Developer tab: {seen:?}");
}

// Fit to Contents and Select Contents are greyed on a container that holds nothing, with a reason, and live once a shape is dropped inside.
#[test]
fn fit_to_contents_and_select_contents_need_a_container_that_holds_a_shape() {
    let mut window = drawing_window([2400.0, 800.0]);
    // The gallery with nothing selected drops an empty container, and selects it.
    run_command(&mut window, "window.tab", json!({ "tab": "Insert" }));
    press(&mut window, "ribbon.Insert.ContainerGallery");
    window.rest();
    press(&mut window, "menu.container.frame");
    window.rest();
    let selected: Vec<u32> = window.state().window_state()["selection"]
        .as_array()
        .expect("a selection")
        .iter()
        .map(|v| u32::try_from(v.as_u64().expect("an id")).expect("an id"))
        .collect();
    assert_eq!(selected.len(), 1, "the new container is selected");
    let c = selected[0];
    let holds = |window: &mut crate::support::Window| -> Vec<u32> {
        window.state_mut().execute("container.info", &json!({ "ids": [c] })).expect("container.info")["containers"][0]["members"]
            .as_array()
            .expect("members")
            .iter()
            .map(|v| u32::try_from(v.as_u64().expect("an id")).expect("an id"))
            .collect()
    };
    assert!(holds(&mut window).is_empty(), "the gallery's empty container holds nothing");

    run_command(&mut window, "window.tab", json!({ "tab": "Container Format" }));
    for control in ["FitToContents", "SelectContents"] {
        let name = format!("ribbon.Container Format.{control}");
        let element = window.state().element(&name).unwrap_or_else(|| panic!("{name} is drawn")).clone();
        assert!(!element.enabled, "{control} is quiet on a container that holds nothing");
    }
    // A quiet button says why: the reason is in its tooltip.
    let words = crate::operations::hovered_words_where(&mut window, "ribbon.Container Format.FitToContents", |v| v.contains("holds no shapes"));
    assert!(!words.is_empty(), "the quiet button says why: {words:?}");

    // A rectangle dropped inside makes both live.
    let (x, y) = {
        let doc = window.state().session().document().expect("a drawing");
        let at = doc.find_shape(diacraft_doc::Owner::Page(1), c).expect("the container");
        let shape = doc.shape(&at).expect("the container's shape");
        let k = diacraft_engine::draw::units_per_inch(doc, 1);
        let number = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).expect("a frame cell");
        (number("PinX") / k, number("PinY") / k)
    };
    let a = window.state_mut().execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": x, "y": y })).expect("a rectangle inside")["id"]
        .as_u64()
        .expect("an id");
    window.rest();
    assert_eq!(holds(&mut window), [u32::try_from(a).expect("an id")], "the rectangle joined the container");
    run_command(&mut window, "edit.select", json!({ "ids": [c] }));
    run_command(&mut window, "window.tab", json!({ "tab": "Container Format" }));
    for control in ["FitToContents", "SelectContents"] {
        let name = format!("ribbon.Container Format.{control}");
        assert!(window.state().element(&name).is_some_and(|e| e.enabled), "{control} is live on a container that holds a shape");
    }
}

// The Margins menu lists the census's nine lengths, in the units of the page on view.
#[test]
fn the_margins_menu_lists_nine_lengths_in_the_pages_units() {
    let new_plain = |window: &mut crate::support::Window| -> u32 {
        run_command(window, "window.tab", json!({ "tab": "Insert" }));
        press(window, "ribbon.Insert.ContainerGallery");
        window.rest();
        press(window, "menu.container.frame");
        window.rest();
        let selected = window.state().window_state()["selection"].as_array().expect("a selection").first().and_then(|v| v.as_u64()).expect("an id");
        u32::try_from(selected).expect("an id")
    };
    let margin = |window: &mut crate::support::Window, c: u32| -> f64 {
        window.state_mut().execute("container.info", &json!({ "ids": [c] })).expect("container.info")["containers"][0]["margin"]
            .as_f64()
            .expect("a margin")
    };

    // A metric drawing: the nine millimetre lengths; 7.5 mm is sent to the container and marked.
    let mut window = drawing_window([2400.0, 800.0]);
    run_command(&mut window, "page.scale", json!({ "preset": "metric_1_100" }));
    let c = new_plain(&mut window);
    run_command(&mut window, "window.tab", json!({ "tab": "Container Format" }));
    press(&mut window, "ribbon.Container Format.ContainerMargins");
    window.rest();
    let rows = elements_named(&window, "menu.ContainerMargin");
    assert_eq!(rows.len(), 9, "nine rows: {rows:?}");
    for label in ["0 mm", "2.5 mm", "5 mm", "7.5 mm", "10 mm", "15 mm", "20 mm", "30 mm", "40 mm"] {
        window.get_by_label(label);
    }
    press(&mut window, "menu.ContainerMargin4");
    window.rest();
    assert!((margin(&mut window, c) - 0.295276).abs() < 1.0e-6, "7.5 mm is 0.295276 in: {}", margin(&mut window, c));
    press(&mut window, "ribbon.Container Format.ContainerMargins");
    window.rest();
    assert_eq!(
        window.get_by_label("7.5 mm").accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True),
        "the length the container has is marked"
    );

    // A US drawing: the nine inch lengths, with 0.125 in marked on a new Plain container.
    let mut us = drawing_window([2400.0, 800.0]);
    let c = new_plain(&mut us);
    run_command(&mut us, "window.tab", json!({ "tab": "Container Format" }));
    press(&mut us, "ribbon.Container Format.ContainerMargins");
    us.rest();
    let rows = elements_named(&us, "menu.ContainerMargin");
    assert_eq!(rows.len(), 9, "nine rows: {rows:?}");
    for label in ["0 in", "0.0625 in", "0.125 in", "0.1875 in", "0.25 in", "0.375 in", "0.5 in", "0.75 in", "1 in"] {
        us.get_by_label(label);
    }
    assert!((margin(&mut us, c) - 0.125).abs() < 1.0e-6, "the Plain container's margin is 0.125 in: {}", margin(&mut us, c));
    assert_eq!(
        us.get_by_label("0.125 in").accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True),
        "the Plain container's margin is marked"
    );
}

// The Shape Styles launcher is named Format Object, with no dots on a launcher.
#[test]
fn the_shape_styles_launcher_is_named_format_object() {
    let home = spec::tab_by_label("Home").expect("the Home tab");
    let group = home.groups.iter().find(|g| g.id == "GroupShapeStyles").expect("the Shape Styles group");
    let launcher = group.launcher.as_ref().expect("the Shape Styles group has a launcher");
    assert_eq!(launcher.id, "ObjectFormatDialog");
    assert_eq!(launcher.label, "Format Object");
    assert!(launcher.confirmed, "the census confirms the launcher's caption");
}

// The Shape Styles launcher is greyed while nothing is selected, and live with a rectangle selected (owner ruling Q31).
#[test]
fn the_shape_styles_launcher_waits_for_a_selection() {
    let mut window = drawing_window([1280.0, 720.0]);
    let launcher = |window: &crate::support::Window| window.state().element("ribbon.Home.ObjectFormatDialog").expect("the launcher is drawn").enabled;
    assert!(!launcher(&window), "the Shape Styles launcher is greyed in a blank drawing, with nothing selected");
    let words = crate::operations::hovered_words_where(&mut window, "ribbon.Home.ObjectFormatDialog", |v| v.contains("Nothing is selected"));
    assert!(!words.is_empty(), "the quiet launcher says why: {words:?}");
    let id = window.state_mut().execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": 2.0, "y": 2.0 })).expect("a rectangle")["id"]
        .as_u64()
        .expect("an id");
    window.rest();
    run_command(&mut window, "edit.select", json!({ "ids": [id] }));
    assert!(launcher(&window), "the Shape Styles launcher is live with a rectangle selected");
}

/// The label rectangles of the three groups' controls at 1280 by 800 points on the base (7a8988b), before a change.
#[rustfmt::skip]
const BASE_1280: [(&str, [f32; 4]); 14] = [
    ("GroupViewShowHide.ShowRuler", [359.8125, 75.0, 461.625, 98.0]),
    ("GroupViewShowHide.ShowGrid", [359.8125, 98.0, 461.625, 121.0]),
    ("GroupViewShowHide.ShowPageBreaks", [359.8125, 121.0, 461.625, 144.0]),
    ("GroupViewShowHide.ShowGuides", [464.625, 86.5, 572.78125, 109.5]),
    ("GroupViewShowHide.TaskPanesMenu", [464.625, 109.5, 572.78125, 132.5]),
    ("GroupVisualAids.DynamicGrid", [762.5625, 75.0, 898.125, 98.0]),
    ("GroupVisualAids.AutoConnect", [762.5625, 98.0, 898.125, 121.0]),
    ("GroupVisualAids.ConnectionPoints", [762.5625, 121.0, 898.125, 144.0]),
    ("GroupVisualAids.SnapToggle", [901.125, 86.5, 1003.3125, 109.5]),
    ("GroupVisualAids.SnapToGrid", [901.125, 109.5, 1003.3125, 132.5]),
    ("GroupWindow.WindowNew", [1018.3125, 75.0, 1042.3125, 98.0]),
    ("GroupWindow.WindowsArrangeAll", [1018.3125, 98.0, 1042.3125, 121.0]),
    ("GroupWindow.WindowsCascade", [1018.3125, 121.0, 1042.3125, 144.0]),
    ("GroupWindow.WindowSwitchWindowsMenuWord", [1045.3125, 98.0, 1081.3125, 121.0]),
];

/// U16: at the narrowest window (480 by 320 points) the View tab's Show, Visual Aids and Window groups leave room for their
/// labels: no two of the label rectangles of their controls meet, and a check box drawn with its label is wide enough for it.
/// The wide window (1280 by 800 points) keeps the group levels and label rectangles it had before this task.
#[test]
fn the_view_tabs_narrow_groups_leave_room_for_their_labels() {
    const SHOW: &str = "GroupViewShowHide";
    const AIDS: &str = "GroupVisualAids";
    const WINDOW: &str = "GroupWindow";
    let tab = spec::tab_by_label("View").expect("the View tab");
    for size in [[480.0, 320.0], [1280.0, 800.0]] {
        let mut window = drawing_window(size);
        run_command(&mut window, "window.tab", json!({ "tab": "View" }));
        let mut labels: Vec<(String, Rect)> = Vec::new();
        for id in [SHOW, AIDS, WINDOW] {
            let group = tab.groups.iter().find(|g| g.id == id).expect("a group of the View tab");
            if let Some(fold) = window.state().element(&format!("ribbon.View.fold.{id}")) {
                labels.push((format!("fold.{id}"), fold.rect));
                continue;
            }
            for ctl in group.top_level() {
                if let Some(drawn) = window.state().element(&format!("ribbon.View.{}", ctl.id)) {
                    labels.push((format!("{id}.{}", ctl.id), drawn.rect));
                    if ctl.kind == spec::Kind::Check {
                        // A check box is drawn with its label in a compact group too: 26 points to the label, then the label.
                        let font = diacraft_ui_egui::theme::font(diacraft_ui_egui::theme::size::LABEL);
                        let text = window.ctx.fonts_mut(|f| f.layout_no_wrap(ctl.label.to_owned(), font, Default::default()).size().x);
                        assert!(drawn.rect.width() >= 26.0 + text, "{} is {} wide at {size:?}, and its label {text}", ctl.id, drawn.rect.width());
                    }
                }
            }
        }
        for (i, (name, rect)) in labels.iter().enumerate() {
            for (other, r) in labels.iter().skip(i + 1) {
                assert!(!rect.shrink(0.5).intersects(r.shrink(0.5)), "{name} and {other} overlap at {size:?}: {rect:?} {r:?}");
            }
        }
        if size[0] > 1000.0 {
            // The wide window keeps the sizes the base gave these groups.
            for (id, level) in [SHOW, AIDS, WINDOW].into_iter().zip(["Full", "Full", "Compact"]) {
                assert_eq!(level_of(&window, id, tab), level, "{id} at {size:?}");
            }
            // And the label rectangles it had, measured on the base (7a8988b) and unchanged by this task.
            for (name, [left, top, right, bottom]) in BASE_1280 {
                let (_, rect) = labels.iter().find(|(drawn, _)| drawn == name).unwrap_or_else(|| panic!("{name} is drawn at {size:?}"));
                assert!(
                    (rect.left() - left).abs() < 0.01
                        && (rect.top() - top).abs() < 0.01
                        && (rect.right() - right).abs() < 0.01
                        && (rect.bottom() - bottom).abs() < 0.01,
                    "{name} at {size:?} is {rect:?}, and the base's is {left} {top} {right} {bottom}"
                );
            }
        }
    }
}

/// Whether the group is as designed, compact or folded: a folded group is one button; a compact group's large and small
/// controls are icon buttons (a check box keeps its label, but its column is the same either way).
fn level_of(window: &crate::support::Window, id: &str, tab: &spec::Tab) -> &'static str {
    if window.state().element(&format!("ribbon.View.fold.{id}")).is_some() {
        return "Folded";
    }
    let group = tab.groups.iter().find(|g| g.id == id).expect("a group of the View tab");
    let widths: Vec<f32> = group
        .top_level()
        .into_iter()
        .filter(|c| c.kind != spec::Kind::Check)
        .filter_map(|c| window.state().element(&format!("ribbon.View.{}", c.id)).map(|e| e.rect.width()))
        .collect();
    if !widths.is_empty() && widths.iter().all(|w| *w <= 36.5) { "Compact" } else { "Full" }
}
