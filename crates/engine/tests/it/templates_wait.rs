//! Templates wait, and drawings keep their own masters (of the stencils-on-demand design): what the engine gives the browser's window.
//!
//! * `template::needs` lists the stencils whose files a new drawing from a template needs: the template's own stencils that are files, then those of the masters its seed drops. Every stencil
//!   `file.new {template}` waits for, or asks for, is in it.
//! * A seed master from a stencil that failed leaves that shape out, and the drawing's warnings say so; a bundled stencil that failed is said in its own words and not asked for again.
//! * Opening a drawing reads no stencil file, and `template::stencils_to_prefetch` names the files its window fetches afterwards: the drawing's list, or the stencils its masters came from.
//!
//! The browser's provider (`Provider::fetched()`) is chosen for each test; the files are the generator's, handed over as the page hands them over.

use std::collections::HashMap;

use diacraft_engine::stencil::store::{self, LoadState, Provider, Why, with_provider};
use diacraft_engine::stencil::{Units, files};
use diacraft_engine::{EngineError, Session, template};
use serde_json::{Value, json};

use crate::native_common::Dir;
use crate::run;

/// The files the tests hand over, each built once.
#[derive(Default)]
struct Built(HashMap<String, Vec<u8>>);

impl Built {
    fn of(&mut self, id: &str) -> Vec<u8> {
        self.0.entry(id.to_owned()).or_insert_with(|| files::build(id).unwrap_or_else(|e| panic!("{id}: {e}")).bytes).clone()
    }
}

fn new_from(s: &mut Session, id: &str, units: Units) -> Result<Value, EngineError> {
    s.execute("file.new", &json!({ "template": id, "units": units.word() }))
}

fn warnings(answer: &Value) -> Vec<String> {
    answer["warnings"].as_array().map(|list| list.iter().filter_map(|w| w.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

fn shapes_on_first_page(s: &Session) -> usize {
    let doc = s.document().unwrap();
    doc.pages.get(0).unwrap().shapes.len()
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ template::needs

/// The list is the template's stencils that are files, in its order, then the stencils of its seed's masters, each once; the basic set never waits.
#[test]
fn needs_lists_the_templates_stencils_that_are_files_and_those_of_its_seed() {
    for units in [Units::Us, Units::Metric] {
        assert_eq!(template::needs("organization_chart", units), ["orgchart"], "the chart's stencil, which also holds the Executive its seed drops");
        assert_eq!(
            template::needs("raised_bed_garden", units),
            ["garden-planning", "crops-vegetables", "crops-flowers"],
            "a bundled stencil is a file too"
        );
        assert_eq!(template::needs("block_diagram", units), ["blocks-raised", "blocks"]);
        assert_eq!(template::needs("basic_flowchart", units), ["cross-functional"], "Basic Flowchart Shapes is in the program, and never waits");
        assert!(template::needs("no_such_template", units).is_empty());
    }
    for spec in template::templates() {
        for start in spec.variants() {
            let needs = template::needs(spec.id, start.units);
            for (at, id) in needs.iter().enumerate() {
                assert!(store::has_file(id), "{}: {id} has no file", spec.id);
                assert!(!store::BASIC_SET.contains(id), "{}: {id} is in the basic set", spec.id);
                assert!(!needs[..at].contains(id), "{}: {id} is named twice", spec.id);
            }
        }
    }
}

/// Whatever `file.new {template}` waits for (`not_loaded`) or asks for (a bundled stencil it could not open) on the browser's provider is in `needs`, for every template and both
/// units; once those files are here the drawing is made.
#[test]
fn every_template_waits_for_and_asks_for_nothing_that_needs_does_not_list() {
    let mut built = Built::default();
    let mut made = 0_usize;
    for spec in template::templates().iter().filter(|spec| template::find(spec.id).is_some()) {
        for start in spec.variants() {
            let units = start.units;
            let needs = template::needs(spec.id, units);
            with_provider(&Provider::fetched(), || {
                let mut s = Session::isolated();
                let mut answer = None;
                for _ in 0..8 {
                    match new_from(&mut s, spec.id, units) {
                        Ok(done) => {
                            answer = Some(done);
                            break;
                        }
                        Err(EngineError::NotLoaded { stencil, .. }) => {
                            assert!(
                                needs.contains(&stencil.as_str()),
                                "{} {units:?}: `file.new` waited for {stencil}, and needs lists {needs:?}",
                                spec.id
                            );
                            let bytes = built.of(&stencil);
                            store::supply(&stencil, bytes).unwrap();
                        }
                        Err(other) => panic!("{} {units:?}: {other}", spec.id),
                    }
                }
                assert!(answer.is_some(), "{} {units:?}: `file.new` still waits", spec.id);
                for want in store::take_wanted() {
                    assert!(needs.contains(&want.id), "{} {units:?}: `file.new` asked for {}, and needs lists {needs:?}", spec.id, want.id);
                }
            });
            made += 1;
        }
    }
    assert!(made > 150, "{made}");
}

/// With every file `needs` lists handed over, the garden's drawing opens its bundled crops too, and says nothing of a stencil not opened.
#[test]
fn a_template_whose_needs_are_here_opens_every_stencil_it_names() {
    let mut built = Built::default();
    with_provider(&Provider::fetched(), || {
        for id in template::needs("raised_bed_garden", Units::Us) {
            store::supply(id, built.of(id)).unwrap();
        }
        let mut s = Session::isolated();
        let answer = new_from(&mut s, "raised_bed_garden", Units::Us).unwrap();
        assert!(warnings(&answer).is_empty(), "{answer}");
        assert!(s.stencils().bundled_open("crops-vegetables").is_some() && s.stencils().bundled_open("crops-flowers").is_some());
        assert!(store::take_wanted().is_empty());
    });
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a stencil that failed

/// The seed master of a stencil whose file could not be had leaves that shape out; the drawing opens all the same, and its warnings say so. Nothing is asked for again.
#[test]
fn a_seed_master_whose_stencil_failed_is_left_out_and_the_warnings_say_so() {
    with_provider(&Provider::fetched(), || {
        store::fail("orgchart", Why::Server(404));
        let mut s = Session::isolated();
        let answer = new_from(&mut s, "organization_chart", Units::Us).unwrap();
        assert_eq!(shapes_on_first_page(&s), 0, "no Executive on the page");
        let said = warnings(&answer).join(" ");
        assert!(said.contains("was not placed") && said.contains("could not be loaded: the server answered 404."), "{said}");
        assert_eq!(answer["stencils"]["open"], json!(["orgchart"]), "the stencil is open, and shows its failure");
        assert!(store::take_wanted().is_empty(), "the stencil that failed is not asked for again by the drawing");
        assert!(matches!(store::load_state("orgchart"), LoadState::Failed(_)));
    });
}

/// A seed master whose file has not come answers `not_loaded`, and the drawing on view is as it was; once the file is here the Executive is on the page.
#[test]
fn a_seed_master_whose_file_has_not_come_waits_and_changes_nothing() {
    let mut built = Built::default();
    with_provider(&Provider::fetched(), || {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        let before = s.document().cloned();
        let error = new_from(&mut s, "organization_chart", Units::Us).unwrap_err();
        assert!(matches!(&error, EngineError::NotLoaded { stencil, .. } if stencil == "orgchart"), "{error:?}");
        assert_eq!(s.document().cloned(), before, "nothing changed");
        store::supply("orgchart", built.of("orgchart")).unwrap();
        new_from(&mut s, "organization_chart", Units::Us).unwrap();
        assert_eq!(shapes_on_first_page(&s), 1, "the Executive");
    });
}

/// A bundled stencil a template names whose file could not be had is said in its own words, and the drawing does not ask for it again.
#[test]
fn a_bundled_stencil_that_failed_is_said_in_its_words_and_not_asked_for_again() {
    let mut built = Built::default();
    with_provider(&Provider::fetched(), || {
        store::supply("crops-flowers", built.of("crops-flowers")).unwrap();
        store::fail("crops-vegetables", Why::Network);
        let mut s = Session::isolated();
        let answer = new_from(&mut s, "raised_bed_garden", Units::Metric).unwrap();
        let said = warnings(&answer).join(" ");
        assert!(said.contains("could not be loaded: the network is not reachable"), "{said}");
        assert!(!said.contains("not loaded yet"), "{said}");
        assert!(s.stencils().bundled_open("crops-flowers").is_some() && s.stencils().bundled_open("crops-vegetables").is_none());
        assert!(store::take_wanted().is_empty(), "nothing is asked for again");
    });
}

/// A drawing whose masters come from three stencils, each opened before its drop, so that the drawing's list names them after Basic Shapes: the path, and the shapes on its first page.
fn drawing_of_three_stencils(dir: &Dir) -> (String, usize) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    for (n, master) in ["network.router", "computers.laptop", "arrows.simple"].into_iter().enumerate() {
        let stencil = master.split('.').next().unwrap();
        run(&mut s, "stencil.open", json!({ "id": stencil }));
        run(&mut s, "shape.drop", json!({ "page": page, "master": master, "x": 1.0 + 2.0 * n as f64, "y": 4.0 }));
    }
    let shapes = shapes_on_first_page(&s);
    let path = dir.path("three.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    (path, shapes)
}

/// Opening a drawing needs no stencil file. Its shapes are there at once, nothing is asked for, and the files its window fetches afterwards are those of its list, in its order.
#[test]
fn opening_a_drawing_reads_no_stencil_file_and_names_the_files_of_its_list_to_fetch() {
    let dir = Dir::new();
    let (path, shapes) = drawing_of_three_stencils(&dir);
    with_provider(&Provider::fetched(), || {
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        assert_eq!(shapes_on_first_page(&s), shapes, "the shapes are there at once");
        assert!(store::take_wanted().is_empty(), "opening read no stencil file");
        assert_eq!(
            template::stencils_to_prefetch(s.document().unwrap()),
            ["network", "computers", "arrows"],
            "the drawing's list, Basic Shapes left out"
        );
    });
}

/// A drawing with no list (one from another program, or saved before the list was kept) has the files of the stencils its masters came from fetched, and not those of every
/// stencil a new session has.
#[test]
fn a_drawing_with_no_list_has_the_files_of_its_masters_stencils_fetched() {
    let mut doc = diacraft_doc::Document::new_blank();
    for master in ["network.router", "computers.laptop", "arrows.simple"] {
        let spec = diacraft_engine::stencil::find_master(master).unwrap();
        diacraft_engine::stencil::ensure_master_in(&mut doc, spec, Units::Us).unwrap();
    }
    assert!(template::stencil_names(&doc).is_none(), "no list");
    let mut fetched = template::stencils_to_prefetch(&doc);
    fetched.sort_unstable();
    assert_eq!(fetched, ["arrows", "computers", "network"]);
}

/// A drawing with a list of stencils has the files of its list fetched, in its order, the basic set left out.
#[test]
fn a_drawing_with_a_list_has_the_files_of_its_list_fetched() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": "block_diagram", "units": "us" }));
    assert_eq!(template::stencils_to_prefetch(s.document().unwrap()), ["blocks-raised", "blocks"]);
    run(&mut s, "file.new", json!({ "template": "basic_flowchart", "units": "us" }));
    assert_eq!(template::stencils_to_prefetch(s.document().unwrap()), ["cross-functional"]);
}
