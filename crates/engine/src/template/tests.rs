//! The templates and the list of stencils they open: the catalogue is consistent, each template is made into a package that reads back as
//! itself with nothing odd, and the list a template gives is read the same way whatever it holds.

use diacraft_doc::{Document, Reading};
use diacraft_vsdx::{Kind, Limits, Variant, read};

use super::names::{MAX_NAMES, parse};
use super::*;
use crate::draw::paper::size_preset;
use crate::stencil;
use crate::theme;

fn build_one(spec: &TemplateSpec) -> Built {
    build("test", spec).unwrap_or_else(|e| panic!("{}: {e}", spec.id))
}

fn number(doc: &Document, page: u32, cell: &str) -> f64 {
    let value = doc.page(page).unwrap().sheet.cell(cell).unwrap_or_else(|| panic!("missing {cell}")).value.as_ref().unwrap();
    match value.reading() {
        Reading::Number(n) => n,
        other => panic!("{cell} reads as {other:?}"),
    }
}

// ---- the catalogue ----------------------------------------------------------------------------------------------------------------------

fn registered_template(id: &str) -> &'static TemplateSpec {
    registered().iter().find(|t| t.id == id).unwrap()
}

/// The search keywords of File > New are a fact of the catalogue: each entry names a template once, and the three templates people look for by another name carry
/// theirs.
#[test]
fn the_search_keywords_name_templates_of_the_catalogue() {
    use super::catalogue::KEYWORDS;
    use std::collections::HashSet;
    assert_eq!(KEYWORDS.iter().map(|(id, _)| *id).collect::<HashSet<_>>().len(), KEYWORDS.len(), "an ID once");
    for (id, words) in KEYWORDS {
        assert!(registered().iter().any(|t| t.id == *id), "{id} is no template of the catalogue");
        assert!(!words.is_empty() && *words == words.to_lowercase(), "{id}: keywords in lower case");
    }
    let mut held: Vec<_> = registered().iter().filter(|t| !t.keywords().is_empty()).map(|t| (t.id, t.keywords())).collect();
    held.sort_unstable();
    assert_eq!(held, [("basic_network", "lan topology"), ("gantt_chart", "project schedule"), ("organization_chart", "hierarchy reporting")]);
}

#[test]
fn every_registered_variant_has_an_ordered_unique_stencil_list_and_valid_paper_and_theme() {
    use std::collections::HashSet;
    let ids: HashSet<_> = registered().iter().map(|t| t.id).collect();
    assert_eq!(ids.len(), 95, "the distinct template ids: 93 of the reference catalogue and C4, and DiaCraft's own two");
    assert_eq!(FEATURED.len(), 25);
    assert_eq!(FEATURED.iter().copied().collect::<HashSet<_>>().len(), 25);
    assert!(FEATURED.iter().all(|id| ids.contains(id)));
    for template in registered() {
        let available = template.variants().all(|v| v.stencils.iter().all(|id| stencil::listed_id(id).is_some()));
        assert_eq!(find(template.id).is_some(), available, "{}", template.id);
        assert!(!template.name.is_empty() && !template.category.is_empty() && !template.description.is_empty());
        for start in template.variants() {
            assert_eq!(start.stencils.iter().collect::<HashSet<_>>().len(), start.stencils.len(), "{}", template.id);
            assert!(!start.stencils.is_empty(), "{}", template.id);
            if template.id == "blank_drawing" {
                assert_eq!(start.stencils, ["basic"], "The blank drawing opens Basic Shapes");
            }
            for page in start.pages() {
                let preset = size_preset(page.size).unwrap();
                let (w, h) = page.paper_inches();
                assert!((w.min(h) - preset.width).abs() < 0.0004 && (w.max(h) - preset.height).abs() < 0.0004, "{} {w} {h}", template.id);
                if let Some((id, colour, style)) = page.theme {
                    assert!(theme::find(id).is_some() && colour < 4 && style < 4);
                }
            }
        }
    }
}

#[test]
fn registered_variant_models_and_listed_public_commands_create_their_pages_and_stencils() {
    use serde_json::json;
    let mut s = crate::Session::new();
    let list = s.execute("template.list", &json!({})).unwrap();
    let mut count = 0;
    let mut scaled = 0;
    for t in registered() {
        for v in t.variants() {
            count += 1;
            // Build every page even on a branch where a peer's stencil family has not landed.
            // Once all the families ship, this same loop uses file.new for every variant.
            let local;
            let doc = if find(t.id).is_some() {
                let entry = list["templates"].as_array().unwrap().iter().find(|entry| entry["id"] == t.id).unwrap();
                assert!(entry["variants"].as_array().unwrap().iter().any(|unit| unit == v.units.word()));
                let result = s.execute("file.new", &json!({"template":t.id,"units":v.units.word()})).unwrap();
                assert_eq!(result["template"]["units"], v.units.word());
                assert_eq!(s.stencils().open_builtins(), v.stencils, "{}", t.id);
                s.document().unwrap()
            } else {
                assert!(s.execute("file.new", &json!({"template":t.id,"units":v.units.word()})).is_err());
                local = document("test", t, v).unwrap();
                &local
            };
            assert_eq!(doc.diacraft_child(STENCILS_CHILD).unwrap().attrs.get("open"), Some(v.stencils.join(";").as_str()), "{}", t.id);
            assert_eq!(doc.pages.len(), v.pages().count());
            assert_eq!(crate::view::view_settings(doc).grid, v.grid, "{}", t.id);
            if t.id == "c4_diagram" {
                continue;
            }
            assert_eq!(doc.snap_words().dynamic_grid.as_deref(), Some(if v.dynamic_grid { "1" } else { "0" }));
            for (actual, expected) in doc.pages.iter().zip(v.pages()) {
                let setup = crate::draw::read_setup(doc, actual.id).unwrap();
                assert!((setup.width - expected.paper_inches().0).abs() < 1e-8);
                assert!((setup.height - expected.paper_inches().1).abs() < 1e-8);
                assert_page_cells_and_content(t, doc, actual, expected, v.units);
                if setup.units_per_inch > 1.001 {
                    scaled += 1;
                }
            }
        }
    }
    // 186 unit variants of the 95 templates, and 34 of their pages are scaled (more than 1.001 drawing inches to one on paper).
    assert_eq!((count, scaled), (186, 34));
}

fn assert_page_cells_and_content(t: &TemplateSpec, doc: &Document, actual: &diacraft_doc::Page, expected: &PageSpec, units: stencil::Units) {
    assert_eq!(actual.name.as_ref(), expected.name);
    assert!(!actual.background && actual.back_page.is_none());
    for (name, measure) in [
        ("PageWidth", expected.extent.0),
        ("PageHeight", expected.extent.1),
        ("PageScale", expected.scale.0),
        ("DrawingScale", expected.scale.1),
        ("AvenueSizeX", expected.avenue.0),
        ("AvenueSizeY", expected.avenue.1),
        ("PageLeftMargin", expected.margin),
    ] {
        let cell = actual.sheet.cell(name).unwrap();
        // A US page's scale cells in inches are in fractional inches.
        let fractional = units == stencil::Units::Us && matches!(name, "PageScale" | "DrawingScale") && measure.1 == Some(diacraft_units::Unit::Inch);
        let unit = if fractional { Some("IN_F") } else { measure.1.map(|u| u.code()) };
        assert_eq!(cell.unit.as_deref(), unit, "{} {}", t.id, name);
        assert!((number(doc, actual.id, name) - measure.internal()).abs() < 1e-8, "{} {}", t.id, name);
    }
    assert_eq!(number(doc, actual.id, "RouteStyle"), f64::from(expected.route));
    assert_eq!(number(doc, actual.id, "PrintPageOrientation"), f64::from(expected.print_orientation));
    let layers = crate::draw::layers::read_layers(doc, actual.id).unwrap();
    for (got, want) in layers.iter().zip(expected.layers) {
        assert_eq!(got.name, want.name);
        assert_eq!((got.visible, got.print, got.snap, got.glue, got.colour), (want.visible, want.print, want.snap, want.glue, want.colour));
    }
    match t.seed {
        None => {
            assert_eq!(layers.len(), expected.layers.len(), "{} {}", t.id, expected.name);
            assert!(actual.shapes.is_empty(), "{} {}", t.id, expected.name);
        }
        Some(Seed::OrgChart) => assert_eq!(actual.shapes.len(), 1),
        Some(Seed::Swimlanes { .. }) => assert!(!actual.shapes.is_empty()),
    }
    if let Some((id, colour, style)) = expected.theme {
        let got = theme::selection_of(doc, actual.id).unwrap();
        assert_eq!(got.theme, theme::find(id).unwrap().scheme());
        assert_eq!(number(doc, actual.id, "VariationColorIndex"), f64::from(colour));
        assert_eq!(number(doc, actual.id, "VariationStyleIndex"), f64::from(style));
    } else {
        assert!(doc.themes.is_empty(), "{}", t.id);
    }
}

/// Owner ruling 2026-11-30: every page of every US variant holds its scale cells in fractional inches where the template gives inches, so that
/// Page Properties opens on Inches (a scale whose drawing side is in feet keeps feet), and no metric variant holds a fractional inch.
#[test]
fn us_variants_measure_in_fractional_inches_and_metric_ones_hold_none() {
    let mut us_pages = 0;
    for t in registered() {
        for v in t.variants() {
            let doc = document("test", t, v).unwrap_or_else(|e| panic!("{}: {e}", t.id));
            for page in doc.pages.iter() {
                let unit = |name: &str| page.sheet.cell(name).and_then(|c| c.unit.as_deref().map(str::to_owned)).unwrap_or_default();
                let (paper, drawing) = (unit("PageScale"), unit("DrawingScale"));
                match v.units {
                    stencil::Units::Us => {
                        us_pages += 1;
                        assert_eq!(paper, "IN_F", "{} {}: the paper side", t.id, page.name);
                        assert!(drawing == "IN_F" || drawing == "FT", "{} {}: the drawing side is {drawing}", t.id, page.name);
                    }
                    stencil::Units::Metric => assert!(paper != "IN_F" && drawing != "IN_F", "{} {}", t.id, page.name),
                }
            }
        }
    }
    assert!(us_pages > 90, "{us_pages}");
}

#[test]
fn distinct_workflows_and_wireframes_and_the_five_dimensioning_pairs() {
    use crate::stencil::Units::{Metric, Us};
    let actions = registered_template("workflow_actions_conditions");
    assert_eq!(actions.first.page.theme, Some(("plumline", 2, 2)));
    assert_eq!(actions.first.stencils, ["workflow-actions-classic", "workflow-conditions-classic", "workflow-terminators-classic"]);
    let stages = registered_template("workflow_stages");
    assert_eq!(stages.first.stencils, ["workflow-actions", "workflow-conditions", "workflow-stages-steps"]);
    assert_eq!(stages.first.page.layers.iter().map(|l| l.name).collect::<Vec<_>>(), ["Flowchart", "Container", "Connector"]);
    for id in ["uml_state_machine", "wireframe_mobile", "wireframe_website"] {
        assert_eq!(registered_template(id).start(Us).units, Metric);
        assert!(registered_template(id).second.is_none());
        if find(id).is_some() {
            use serde_json::json;
            let mut s = crate::Session::new();
            let fallback = s.execute("file.new", &json!({"template":id,"units":"us"})).unwrap();
            assert_eq!(fallback["template"]["units"], "metric");
            let model = s.document().unwrap().clone();
            s.execute("file.new", &json!({"template":id,"units":"metric"})).unwrap();
            // A drawing's creation date is the time it is made, and the two requests may fall on either side of a second, so the
            // made-at stamps are put back to the model's, on a clone, before the comparison: the requests are compared for the drawing they make.
            let mut made = s.document().unwrap().clone();
            let props = std::sync::Arc::make_mut(&mut made.props);
            props.created.clone_from(&model.props.created);
            props.modified.clone_from(&model.props.modified);
            assert_eq!(made, model);
        }
    }
    assert_eq!(registered_template("wireframe_diagram").start(Us).units, Us);
    for id in ["floor_plan", "home_plan", "plant_layout", "site_plan", "social_distancing"] {
        let spec = registered_template(id);
        for (units, yes, no) in
            [(Us, "dimensioning-architectural", "dimensioning-engineering"), (Metric, "dimensioning-engineering", "dimensioning-architectural")]
        {
            let list = spec.start(units).stencils;
            assert!(list.contains(&yes) && !list.contains(&no), "{id}");
        }
    }
    // These are the template contexts of the measured rack and assembly master drops.
    // The shared families own the individual instance dimensions.
    for (id, expected) in [
        ("rack_diagram", &["annotations", "free-standing-equipment", "network-room", "rack-equipment"][..]),
        (
            "part_and_assembly_drawing",
            &[
                "annotations",
                "dimensioning-engineering",
                "drawing-tools",
                "me-fasteners-1",
                "me-fasteners-2",
                "me-gdt",
                "me-springs-bearings",
                "title-blocks",
                "me-welding-symbols",
            ][..],
        ),
    ] {
        for units in [Metric, Us] {
            assert_eq!(registered_template(id).start(units).stencils, expected, "{id} {units:?}");
        }
    }
    let process = registered_template("process_steps");
    assert_eq!(process.start(Metric).stencils, ["arrows", "basic", "process-steps"]);
    assert_eq!(process.start(Us).stencils, ["basic", "arrows", "process-steps"]);
    assert_eq!(from_import_name("NEW_BASFLO_U.vstx").map(|(t, u)| (t.id, u)), Some(("basic_flowchart", Us)));
    assert_eq!(from_import_name("spw2_m.VSTX").map(|(t, u)| (t.id, u)), Some(("workflow_stages", Metric)));
    assert!(from_import_name("/folder/NEW_BASFLO_U.vstx").is_none());
}

#[test]
fn blank_variants_are_portrait_and_invalid_units_preserve_the_open_drawing() {
    use serde_json::json;
    let mut s = crate::Session::new();
    for (unit, width, height) in [("us", 8.5, 11.0), ("metric", 210.0 / 25.4, 297.0 / 25.4)] {
        s.execute("file.new", &json!({"units":unit})).unwrap();
        let doc = s.document().unwrap();
        assert!(doc.themes.is_empty() && s.stencils().open_builtins() == ["basic"]);
        let page = doc.pages.iter().next().unwrap();
        assert!((number(doc, page.id, "PageWidth") - width).abs() < 1e-8);
        assert!((number(doc, page.id, "PageHeight") - height).abs() < 1e-8);
        assert_eq!(number(doc, page.id, "PrintPageOrientation"), 1.0);
    }
    let old = s.document().unwrap().clone();
    assert!(s.execute("file.new", &json!({"units":"yards"})).is_err());
    assert_eq!(s.document().unwrap(), &old);
}

#[test]
fn a_template_is_found_by_its_id_or_its_name() {
    for key in ["basic_flowchart", "Basic Flowchart", "  BASIC-FLOWCHART ", "basic flowchart"] {
        assert_eq!(find(key).map(|t| t.id), Some("basic_flowchart"), "{key:?}");
    }
    assert_eq!(find("blank_drawing").map(|t| t.name), Some("Blank Drawing"));
    for key in ["", "basic", "flowchart", "Basic Flowchart.vstx", "../basic_diagram", &"b".repeat(65)] {
        assert!(find(key).is_none(), "{key:?}");
    }
}

// ---- building ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn each_template_is_a_package_that_reads_back_as_the_document_with_nothing_odd() {
    for spec in templates() {
        let built = build_one(spec);
        assert!(built.warnings.is_empty(), "{}: {:?}", spec.id, built.warnings);
        let (doc, report) = read(&built.bytes, &Limits::default()).unwrap();
        assert_eq!(report.variant, Some(Variant { kind: Kind::Template, macro_enabled: false }), "{}", spec.id);
        assert!(report.warnings.is_empty(), "{}: {:?}", spec.id, report.warnings);
        assert_eq!(doc, built.document, "{}: the document returned is what the bytes read as", spec.id);
        assert_eq!(&*doc.title, "Untitled", "{}: a drawing made from it is untitled", spec.id);
        assert_eq!(doc.pages.len(), spec.default_start().pages().count(), "{}", spec.id);
        assert_eq!(&*doc.pages.iter().next().unwrap().name, spec.default_start().page.name);
        // A template that seeds its page with an org chart has dropped one shape: the master of it is copied in, and no other.
        // The lanes of a cross-functional flowchart are made by the lanes' commands, from no master.
        let seeded = usize::from(spec.seed == Some(Seed::OrgChart));
        assert_eq!(doc.masters.len(), seeded, "{}: the stencils hold the masters until a shape is dropped", spec.id);
        assert_eq!(stencil_names(&doc).map(|n| n.ids), Some(spec.default_start().stencils.to_vec()), "{}", spec.id);
    }
}

#[test]
fn a_template_is_the_same_bytes_each_time_it_is_made() {
    for spec in templates() {
        assert_eq!(build_one(spec).bytes, build_one(spec).bytes, "{}", spec.id);
    }
}

#[test]
fn a_template_with_a_theme_has_its_part_its_style_and_its_page_cells_and_one_without_has_none() {
    let plain = build_one(find("c4_diagram").unwrap()).document;
    assert!(plain.themes.is_empty());
    assert!(theme::theme_style_id(&plain).is_none());
    let id = plain.pages.iter().next().unwrap().id;
    assert_eq!(theme::selection_of(&plain, id).map(|s| s.is_themed()), Some(false));

    let themed = build_one(find("basic_flowchart").unwrap()).document;
    let fernwood = theme::find("fernwood").unwrap();
    assert!(themed.theme_by_index(fernwood.scheme()).is_some(), "the theme's part is in the package");
    assert!(theme::theme_style_id(&themed).is_some());
    let id = themed.pages.iter().next().unwrap().id;
    let selection = theme::selection_of(&themed, id).unwrap();
    assert_eq!((selection.theme, selection.variation_colours, selection.variation_styles), (fernwood.scheme(), 0, 0));
}

// ---- the list of stencils ---------------------------------------------------------------------------------------------------------------

#[test]
fn the_list_is_read_by_id_in_order_without_repeats_and_a_name_that_is_not_an_id_is_counted_and_not_followed() {
    let names = parse("flowchart;basic");
    assert_eq!((names.ids, names.ignored), (vec!["flowchart", "basic"], 0));
    let names = parse(" BASIC ; Flowchart ;; ");
    assert_eq!((names.ids, names.ignored), (vec!["basic", "flowchart"], 0), "case and white space do not matter, empty entries are nothing");
    let names = parse("basic;basic;flowchart;basic");
    assert_eq!((names.ids, names.ignored), (vec!["basic", "flowchart"], 2), "a repeat is counted");
    let names = parse("C:\\Stencils\\Mine.vssx;/etc/passwd;file-1;basic");
    assert_eq!((names.ids, names.ignored), (vec!["basic"], 3), "a path, a file stencil's id and nothing built in");
    assert_eq!(parse(""), StencilNames::default());
    assert_eq!(parse(";;;"), StencilNames::default());
}

#[test]
fn the_list_is_bounded_whatever_the_cell_holds() {
    // Half a million entries: only the first 64 are looked at.
    let text = "nonsense;".repeat(500_000);
    let names = parse(&text);
    assert_eq!((names.ids.len(), names.ignored), (0, MAX_NAMES));
    // The built-in ids after the cut are not found.
    let text = format!("{}basic", "x;".repeat(MAX_NAMES));
    assert_eq!(parse(&text).ids.len(), 0, "the 65th entry is not looked at");
    // The first 4 KiB: a name past it is not read. 2,100 letters of two bytes run past it, so the second entry is cut off and the whole is one entry; the
    // same with 2,000 letters ends before the cut, and the second entry is read. (A cut inside a multi-byte letter is dropped and not split.)
    let past = parse(&format!("{};basic", "é".repeat(2_100)));
    assert_eq!((past.ids.len(), past.ignored), (0, 1), "`basic` is past the first 4 KiB");
    let within = parse(&format!("{};basic", "é".repeat(2_000)));
    assert_eq!((within.ids, within.ignored), (vec!["basic"], 1), "the same list that ends before the cut is read whole");
    for pad in 0..4 {
        let text = format!("{}{}", "a".repeat(4_095 - pad), "é".repeat(8));
        let _ = parse(&text);
    }
}

#[test]
fn any_text_gives_a_list_of_distinct_built_in_ids_and_a_count_within_the_bound() {
    // A deterministic stream of strings from an alphabet of the parts that matter: the ids, the separator, white space, a multi-byte letter.
    let pieces = ["basic", "flowchart", "Basic", "FLOWCHART", ";", ";", " ", "é", "😀", "\u{0}", "/", "file-1", "bas", "ic"];
    let mut seed: u64 = 0x5eed_cafe;
    let mut next = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize
    };
    for _ in 0..2_000 {
        let text: String = (0..next() % 60).map(|_| pieces[next() % pieces.len()]).collect();
        let names = parse(&text);
        let mut seen = names.ids.clone();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), names.ids.len(), "{text:?}");
        assert!(names.ids.iter().all(|id| stencil::builtin_stencil(id).is_some()), "{text:?}");
        assert!(names.ids.len() + names.ignored <= MAX_NAMES, "{text:?}");
    }
}

#[test]
fn a_document_with_no_list_names_nothing_one_with_an_empty_list_names_none_and_the_default_stencils_are_no_list() {
    let mut doc = Document::new_blank();
    assert_eq!(stencil_names(&doc), None);
    assert!(doc.diacraft.is_none());
    assert!(set_stencil_names(&mut doc, &[]));
    assert_eq!(stencil_names(&doc), Some(StencilNames::default()), "an empty list is a template that wants none");
    assert!(set_stencil_names(&mut doc, &["flowchart", "nope", "basic"]));
    assert_eq!(stencil_names(&doc).map(|n| (n.ids, n.ignored)), Some((vec!["flowchart", "basic"], 0)), "a name that is not built in is not written");
    // The stencils a new drawing has say nothing: the child goes, and the part with it when nothing else is in it.
    assert!(set_stencil_names(&mut doc, &["basic", "flowchart", "decorative", "arrows", "gane-sarson", "cross-functional", "orgchart"]));
    assert_eq!(stencil_names(&doc), None);
    assert!(doc.diacraft.is_none(), "a part with nothing in it is no part");
    // Beside the Snap & Glue options: the list goes and they stay.
    assert!(doc.set_diacraft_child("snap", Some(&[("glue", "0")])));
    assert!(set_stencil_names(&mut doc, &["basic"]));
    assert!(set_stencil_names(&mut doc, &["basic", "flowchart", "decorative", "arrows", "gane-sarson", "cross-functional", "orgchart"]));
    assert_eq!(stencil_names(&doc), None);
    assert!(doc.diacraft_child("snap").is_some(), "the other child is as it was");
}

#[test]
fn data_of_a_version_this_build_does_not_read_is_not_interpreted_and_not_changed() {
    use diacraft_doc::{DIACRAFT_URN, RawAttrs, RawElement, RawNode};
    let child =
        RawElement { name: "dc:stencils".into(), attrs: RawAttrs::from_pairs([("open".to_owned(), "flowchart".to_owned())]), children: Vec::new() };
    let data = RawElement {
        name: "dc:Data".into(),
        attrs: RawAttrs::from_pairs([("xmlns:dc".to_owned(), DIACRAFT_URN.to_owned()), ("dc:version".to_owned(), "99".to_owned())]),
        children: vec![RawNode::Element(child)],
    };
    let mut doc = Document::new_blank();
    doc.diacraft = Some(std::sync::Arc::new(data));
    let before = doc.diacraft.clone();
    assert_eq!(stencil_names(&doc), None, "a later build's list is not read");
    assert_eq!(stencils_opened_by(&doc), ["basic", "flowchart", "decorative", "arrows", "gane-sarson", "cross-functional", "orgchart"]);
    assert!(!set_stencil_names(&mut doc, &["basic"]), "and not written over");
    assert_eq!(doc.diacraft, before);
}

#[test]
fn a_child_without_an_open_attribute_is_no_list() {
    let mut doc = Document::new_blank();
    assert!(doc.set_diacraft_child(STENCILS_CHILD, Some(&[("something_else", "basic")])));
    assert_eq!(stencil_names(&doc), None);
    assert_eq!(stencils_opened_by(&doc), ["basic", "flowchart", "decorative", "arrows", "gane-sarson", "cross-functional", "orgchart"]);
}

#[test]
fn the_path_rule_is_the_one_place_that_says_what_a_file_is() {
    for path in ["a.vstx", "/x/y", "C:\\x", "./x", "..", "x.", "basic_flowchart.vstx"] {
        assert!(is_path(path), "{path:?}");
    }
    for word in ["", "nope", "basic_flowchrt", "Basic Flowchart", "basic-diagram", " x "] {
        assert!(!is_path(word), "{word:?}");
    }
    // No template's id or name is a path.
    for t in templates() {
        assert!(!is_path(t.id) && !is_path(t.name), "{}", t.id);
    }
}

#[test]
fn what_a_list_opens_is_its_ids_or_the_default_when_it_names_stencils_and_none_can_be_opened() {
    let default = vec!["basic", "flowchart", "decorative", "arrows", "gane-sarson", "cross-functional", "orgchart"];
    assert_eq!(parse("flowchart").opens(), ["flowchart"]);
    assert_eq!(parse("").opens(), Vec::<&str>::new(), "an empty list is a template that wants none");
    assert_eq!(parse("/etc/passwd;file-1").opens(), default, "names it cannot open: the stencils a new drawing has");
    assert_eq!(parse("/etc/passwd;flowchart").opens(), ["flowchart"]);
    let mut doc = Document::new_blank();
    assert_eq!(stencils_opened_by(&doc), default, "no cell");
    assert!(set_stencil_names(&mut doc, &["flowchart", "basic"]));
    assert_eq!(stencils_opened_by(&doc), ["flowchart", "basic"]);
}

// ---- the list of a drawing -----------------------------------------------------------------------------------------

#[test]
fn a_list_that_named_more_than_is_looked_at_says_so() {
    assert!(!parse("basic;flowchart").cut);
    assert!(!parse("").cut);
    assert!(parse(&"x;".repeat(MAX_NAMES + 1)).cut, "an entry past the 64th says something");
    assert!(!parse(&"x;".repeat(MAX_NAMES)).cut, "the 64 are the 64, and what follows them is nothing");
    assert!(!parse(&format!("{}{}", "x;".repeat(MAX_NAMES), ";; ;")).cut, "blank entries after them are nothing");
    assert!(parse(&format!("{}basic", "x;".repeat(MAX_NAMES))).cut, "a name after them is cut");
    // Past the first 4 KiB, the text is cut, and a cut inside a multi-byte letter is dropped and not split.
    assert!(parse(&format!("{};basic", "é".repeat(2_100))).cut);
    assert!(!parse(&format!("{};basic", "é".repeat(2_000))).cut);
    // Half a million entries are one cut, and nothing walks them.
    assert!(parse(&"nonsense;".repeat(500_000)).cut);
}

/// A drawing with masters of the stencils `ids` made as a drop makes them: the masters are the built-in ones, with their fixed `BaseID`.
fn drawing_with_masters_of(ids: &[&str]) -> Document {
    let mut doc = Document::new_blank();
    for id in ids {
        let spec = stencil::find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        stencil::ensure_master(&mut doc, spec).unwrap();
    }
    doc
}

#[test]
fn the_stencils_the_masters_of_a_drawing_came_from_are_found_by_their_fixed_ids_in_the_order_of_the_catalogue() {
    assert!(stencils_of_masters(&Document::new_blank()).is_empty());
    assert_eq!(stencils_of_masters(&drawing_with_masters_of(&["network.router"])), ["network"]);
    // Whatever the order the masters came in, the answer is the catalogue's order (Basic Flowchart before Computers and Devices), each stencil once.
    let doc = drawing_with_masters_of(&["computers.storage", "network.router", "network.switch", "process"]);
    assert_eq!(stencils_of_masters(&doc), ["flowchart", "network", "computers"]);
    // A master of the drawing's own, or of a stencil file, names none; so does one whose ids are not a built-in master's.
    let mut doc = Document::new_blank();
    let mut own = diacraft_doc::Master { id: 1, name: Some("Mine".into()), ..diacraft_doc::Master::default() };
    own.unique_id = Some(std::sync::Arc::from("{00000000-0000-4000-8000-000000000001}"));
    own.raw.push("BaseID", &"x".repeat(10_000));
    doc.add_master(own).unwrap();
    assert!(stencils_of_masters(&doc).is_empty());
}

#[test]
fn a_master_is_known_by_its_unique_id_when_its_base_id_is_not_there_and_never_by_a_name() {
    let mut doc = drawing_with_masters_of(&["network.router"]);
    let mut named_only =
        diacraft_doc::Master { id: 90, name: Some("Router".into()), name_u: Some("Router".into()), ..diacraft_doc::Master::default() };
    named_only.unique_id = None;
    doc.add_master(named_only).unwrap();
    assert_eq!(stencils_of_masters(&doc), ["network"], "the master that holds the ids says it, the one with a name only says nothing");
    let mut by_unique = Document::new_blank();
    let guid = stencil::find_master("computers.storage").map(|m| m.guid());
    let Some(guid) = guid else { return };
    let mut m = diacraft_doc::Master { id: 1, ..diacraft_doc::Master::default() };
    m.unique_id = Some(std::sync::Arc::from(guid.to_ascii_lowercase().as_str()));
    by_unique.add_master(m).unwrap();
    assert_eq!(stencils_of_masters(&by_unique), ["computers"], "a `UniqueID` alone says it, in any case");
}

#[test]
fn a_drawing_opens_the_stencils_its_list_names_or_with_none_the_defaults_and_those_its_masters_came_from() {
    let default = vec!["basic", "flowchart", "decorative", "arrows", "gane-sarson", "cross-functional", "orgchart"];
    // No list, no masters: the stencils a new drawing has, and the answer does not say it was a list.
    let found = stencils_of_drawing(&Document::new_blank());
    assert_eq!((found.ids, found.ignored, found.cut, found.listed), (default.clone(), 0, false, false));
    // No list, masters of the network stencil: the defaults and that.
    let found = stencils_of_drawing(&drawing_with_masters_of(&["network.router"]));
    let mut with_network = default.clone();
    with_network.push("network");
    assert_eq!((found.ids, found.listed), (with_network.clone(), false));
    // A list is what is opened, whatever the masters are.
    let mut doc = drawing_with_masters_of(&["network.router"]);
    assert!(set_stencil_names(&mut doc, &["flowchart", "basic"]));
    let found = stencils_of_drawing(&doc);
    assert_eq!((found.ids, found.listed), (vec!["flowchart", "basic"], true));
    // An empty list opens none, as a template's does.
    assert!(doc.set_diacraft_child(STENCILS_CHILD, Some(&[("open", "")])));
    assert_eq!(stencils_of_drawing(&doc).ids, Vec::<&str>::new());
    // A list of names that cannot be opened is no list: the defaults and the masters', and the names are counted.
    assert!(doc.set_diacraft_child(STENCILS_CHILD, Some(&[("open", "/etc/passwd;file-1")])));
    let found = stencils_of_drawing(&doc);
    assert_eq!((found.ids, found.ignored, found.listed), (with_network, 2, false));
}

#[test]
fn release_catalogue_registers_the_ninety_five_distinct_drawings() {
    let expected = [
        "audit_diagram brainstorming_diagram business_frameworks cause_and_effect_diagram charts_and_graphs epc_diagram fault_tree_analysis it_service_management marketing_charts organization_chart organization_chart_wizard drill_down_diagram remote_work process_improvement_diagram step_infographics to_do_list tqm_diagram value_stream_map",
        "basic_electrical circuits_and_logic fluid_power industrial_control_systems part_and_assembly_drawing piping_and_instrumentation process_flow_diagram residential_electrical_panel electrical_systems",
        "basic_flowchart bpmn_diagram cross_functional_flowchart idef0_diagram workflow_actions_conditions workflow_stages pin_marking process_steps sdl_diagram work_flow_diagram work_flow_diagram_3d",
        "basic_diagram block_diagram block_diagram_perspective cycle_diagram blank_drawing",
        "crime_scene directional_map directional_map_3d electrical_telecom_plan floor_plan home_plan hvac_control_logic hvac_plan office_layout plant_layout plumbing_piping_plan raised_bed_garden reflected_ceiling_plan security_access_plan site_plan social_distancing space_plan",
        "cloud_architecture basic_network basic_network_3d detailed_network detailed_network_3d ldap_directory rack_diagram",
        "calendar gantt_chart pert_chart timeline",
        "chen_notation com_and_ole conceptual_web_site crows_foot data_flow_diagram gane_sarson database_model_diagram enterprise_application idef1x_notation program_structure uml_activity uml_class uml_communication uml_component uml_database_notation uml_deployment uml_sequence uml_state_machine uml_use_case web_site_map wireframe_mobile wireframe_website wireframe_diagram c4_diagram",
    ];
    let ids: Vec<_> = registered().iter().map(|t| t.id).collect();
    assert_eq!(ids.len(), 95);
    assert_eq!(ids, expected.iter().flat_map(|category| category.split_whitespace()).collect::<Vec<_>>());
}

#[test]
fn the_scaled_pages_have_the_measured_drawing_extents_and_calculated_paper_sizes() {
    use crate::stencil::Units::{Metric, Us};
    // Drawing dimensions are in inches; independently calculated paper dimensions are in millimetres.
    for (id, units, page_index, scale, width, height, paper_width, paper_height) in [
        ("part_and_assembly_drawing", Metric, 0, 10.0, 165.35433071, 116.92913386, 420.0, 297.0),
        ("part_and_assembly_drawing", Us, 0, 4.0, 68.00000000, 44.00000000, 431.8, 279.4),
        ("crime_scene", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("crime_scene", Us, 0, 50.0, 1655.51180000, 1169.29100000, 841.0, 593.9998),
        ("electrical_telecom_plan", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("electrical_telecom_plan", Us, 0, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("floor_plan", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("floor_plan", Us, 0, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("home_plan", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("home_plan", Us, 0, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("hvac_plan", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("hvac_plan", Us, 0, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("office_layout", Metric, 0, 25.0, 292.32283465, 206.69291339, 297.0, 210.0),
        ("office_layout", Us, 0, 24.0, 264.00000000, 204.00000000, 279.4, 215.9),
        ("plant_layout", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("plant_layout", Us, 0, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("plumbing_piping_plan", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("plumbing_piping_plan", Us, 0, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("reflected_ceiling_plan", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("reflected_ceiling_plan", Us, 0, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("security_access_plan", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("security_access_plan", Us, 0, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("site_plan", Metric, 0, 200.0, 6622.04724409, 4677.16535433, 841.0, 594.0),
        ("site_plan", Us, 0, 120.0, 4320.00000000, 2880.00000000, 914.4, 609.6),
        ("social_distancing", Metric, 0, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("social_distancing", Metric, 1, 50.0, 1655.51181102, 1169.29133858, 841.0, 594.0),
        ("social_distancing", Us, 0, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("social_distancing", Us, 1, 48.0, 1728.00000000, 1152.00000000, 914.4, 609.6),
        ("space_plan", Metric, 0, 100.0, 1169.29133858, 826.77165354, 297.0, 210.0),
        ("space_plan", Us, 0, 96.0, 1056.00000000, 816.00000000, 279.4, 215.9),
        ("rack_diagram", Metric, 0, 20.0, 233.85826772, 165.35433071, 297.0, 210.0),
        ("rack_diagram", Us, 0, 12.0, 132.00000000, 102.00000000, 279.4, 215.9),
    ] {
        let spec = registered_template(id);
        let doc = document("test", spec, spec.start(units)).unwrap();
        let page = doc.pages.iter().nth(page_index).unwrap();
        let got = crate::draw::read_setup(&doc, page.id).unwrap();
        assert!((got.units_per_inch - scale).abs() < 1e-8, "{id} {units:?}");
        assert!((got.drawing_width - width).abs() < 1e-7 && (got.drawing_height - height).abs() < 1e-7, "{id} {units:?}");
        assert!((25.4 * got.width - paper_width).abs() < 0.01 && (25.4 * got.height - paper_height).abs() < 0.01, "{id} {units:?}");
    }
}

#[test]
fn measurement_regions_and_single_variant_fallback() {
    use crate::stencil::Units::{Metric, Us};
    for (locale, expected) in [("pt_PT.UTF-8", Metric), ("en-US", Us), ("en_GB", Metric), ("C", Metric), ("zh-Hant-US", Us)] {
        assert_eq!(super::catalogue::measurement_units(locale), expected);
    }
    assert_eq!(registered_template("uml_state_machine").start(Us).units, Metric);
}

proptest::proptest! {
    #[test]
    fn an_arbitrary_import_name_can_only_resolve_a_registered_key(text in ".{0,260}") {
        if let Some((template,units))=from_import_name(&text) {
            let stem=text.rsplit_once('.').map_or(text.as_str(),|(stem,_)|stem);
            proptest::prop_assert!(text.len()<=128 && !stem.contains(['/', '\\']));
            proptest::prop_assert!(template.start(units).import_key.eq_ignore_ascii_case(stem));
        }
    }
}
