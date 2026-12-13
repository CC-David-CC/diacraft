//! The keyword lines of the Artifact, the Deployment Spec and the Component figures, the names of the deployment masters, and their instances' names.
//! Every test reads a real drop through the commands a person or a program uses.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef, TextPart};
use serde_json::{Value, json};

use crate::Session;

/// The figures with a keyword line: `(stencil, master, keyword)`. DiaCraft writes guillemets for the reference's double angle brackets, and the artifact's word in lower case, as UML spells it.
const KEYWORDED: [(&str, &str, &str); 7] = [
    ("uml-deployment", "uml-deployment.artifact", "\u{ab}artifact\u{bb}"),
    ("uml-deployment", "uml-deployment.artifact-instance", "\u{ab}artifact\u{bb}"),
    ("uml-deployment", "uml-deployment.deployment-spec", "\u{ab}deployment spec\u{bb}"),
    ("uml-deployment", "uml-deployment.deployment-spec-instance", "\u{ab}deployment spec\u{bb}"),
    ("uml-deployment", "uml-deployment.component", "\u{ab}component\u{bb}"),
    ("uml-deployment", "uml-deployment.component-instance", "\u{ab}component\u{bb}"),
    ("uml-component", "uml-component.component", "\u{ab}component\u{bb}"),
];

/// The masters of a kind, whose name is its word followed by the number their `User.Label` row holds: `(stencil, master, word)`.
const KINDS: [(&str, &str, &str); 5] = [
    ("uml-deployment", "uml-deployment.node", "Node"),
    ("uml-deployment", "uml-deployment.artifact", "Artifact"),
    ("uml-deployment", "uml-deployment.deployment-spec", "DeploymentSpec"),
    ("uml-deployment", "uml-deployment.component", "Component"),
    ("uml-component", "uml-component.component", "Component"),
];

/// The masters of one particular thing, whose name is an instance's: `(master, the words on drop)`.
const INSTANCES: [(&str, &str); 4] = [
    ("uml-deployment.node-instance", "name : Node"),
    ("uml-deployment.artifact-instance", "name : Artifact"),
    ("uml-deployment.deployment-spec-instance", "name : DeploymentSpec"),
    ("uml-deployment.component-instance", "name : Component"),
];

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

/// Drops `master` of `stencil` on page 1 with its middle at (5, 5) inches and answers its ID.
fn drop_on(s: &mut Session, stencil: &str, master: &str) -> u32 {
    let made = run(s, "shape.drop", json!({"stencil": stencil, "master": master, "x": 5.0, "y": 5.0, "page": 1}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// A number a cell of the shape `id` reads, its own or its master's.
fn cell_number(doc: &Document, id: u32, addr: &CellAddr) -> f64 {
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), addr)
        .and_then(|r| r.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("no number in {addr:?} of shape {id}"))
}

fn number(doc: &Document, id: u32, name: &str) -> f64 {
    cell_number(doc, id, &CellAddr::direct(name))
}

/// The text the shape `id` shows, its own or its master's, as its parts.
fn parts(doc: &Document, id: u32) -> Vec<TextPart> {
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    let res = Resolver::new(doc);
    let text = doc
        .shape(&at)
        .unwrap()
        .text
        .clone()
        .or_else(|| res.master_step(&at).ok().flatten().and_then(|step| res.shape(&step.shape).and_then(|master| master.text.clone())));
    text.map_or_else(Vec::new, |t| t.parts.clone())
}

/// Whether the shape `id` holds a text of its own, and does not only show its master's.
fn holds_its_text(doc: &Document, id: u32) -> bool {
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    doc.shape(&at).unwrap().text.is_some()
}

/// The characters the shape `id` shows, a field's among them.
fn shown(doc: &Document, id: u32) -> String {
    parts(doc, id)
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn members(doc: &Document, id: u32) -> Vec<u32> {
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    doc.shape(&at).unwrap().children.iter().map(|m| m.id).collect()
}

/// The folder of a test's files, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-umlkeywords-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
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

/// The drawing saved as `name` and opened again.
fn saved_and_opened(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({"path": path}));
    let mut again = Session::new();
    run(&mut again, "file.open", json!({"path": path}));
    again
}

/// The Show Stereotype item of the shape's shortcut menu.
fn stereotype_item(s: &mut Session, id: u32) -> Value {
    let page = page_of(s);
    let answer = run(s, "shape.actions", json!({"id": id, "page": page}));
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["label"] == "Show Stereotype")
        .cloned()
        .unwrap_or_else(|| panic!("no Show Stereotype on {id}"))
}

fn toggle_stereotype(s: &mut Session, id: u32) {
    let page = page_of(s);
    run(s, "shape.run_action", json!({"id": id, "page": page, "row": "Stereotype"}));
}

/// Whether the figure `id` shows `keyword` in a member over its name (`shown`), or hides it and stands its name where the keyword stood.
fn keyword_is(s: &Session, id: u32, keyword: &str, want_shown: bool) -> Result<(), String> {
    let doc = s.document().unwrap();
    let line = members(doc, id).into_iter().find(|m| shown(doc, *m) == keyword).ok_or_else(|| {
        format!("no member shows {keyword:?} (members show {:?})", members(doc, id).iter().map(|m| shown(doc, *m)).collect::<Vec<_>>())
    })?;
    let hidden = number(doc, line, "HideText") > 0.5;
    if hidden == want_shown {
        return Err(format!("the keyword is {}", if hidden { "hidden" } else { "shown" }));
    }
    let height = number(doc, id, "Height");
    let (line_top, line_bottom) =
        (number(doc, line, "PinY") + number(doc, line, "Height") * 0.5, number(doc, line, "PinY") - number(doc, line, "Height") * 0.5);
    let (name_bottom, name_height) = (number(doc, id, "TxtPinY") - number(doc, id, "TxtLocPinY"), number(doc, id, "TxtHeight"));
    let name_top = name_bottom + name_height;
    if line_top > height + 1e-3 || line_bottom < 0.0 {
        return Err(format!("the keyword line runs {line_bottom}..{line_top} in a box {height} tall"));
    }
    if want_shown && name_top > line_bottom + 1e-3 {
        return Err(format!("the name ({name_bottom}..{name_top}) is not under the keyword ({line_bottom}..{line_top})"));
    }
    if !want_shown && (name_top - line_top).abs() > 1e-3 {
        return Err(format!("the name ({name_bottom}..{name_top}) does not take the keyword's place ({line_bottom}..{line_top})"));
    }
    if name_bottom < -1e-3 {
        return Err(format!("the name starts under the box, at {name_bottom}"));
    }
    Ok(())
}

// ---- the keyword lines --------------------------------------------------------------------------------------------------------------------

#[test]
fn a_dropped_artifact_deployment_spec_or_component_shows_its_keyword_over_its_name() {
    let mut wrong = Vec::new();
    for (stencil, master, keyword) in KEYWORDED {
        let mut s = session();
        let id = drop_on(&mut s, stencil, master);
        if let Err(why) = keyword_is(&s, id, keyword, true) {
            wrong.push(format!("{master}: {why}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn show_stereotype_hides_the_keyword_of_an_artifact_a_deployment_spec_or_a_component_and_shows_it_again() {
    let mut wrong = Vec::new();
    for (stencil, master, keyword) in KEYWORDED {
        let mut s = session();
        let id = drop_on(&mut s, stencil, master);
        assert_eq!(stereotype_item(&mut s, id)["checked"], json!(true), "{master}: ticked on drop");
        toggle_stereotype(&mut s, id);
        assert_eq!(stereotype_item(&mut s, id)["checked"], json!(false), "{master}: not ticked after the click");
        if let Err(why) = keyword_is(&s, id, keyword, false) {
            wrong.push(format!("{master}, hidden: {why}"));
        }
        toggle_stereotype(&mut s, id);
        if let Err(why) = keyword_is(&s, id, keyword, true) {
            wrong.push(format!("{master}, shown again: {why}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// ---- the names ------------------------------------------------------------------------------------------------------------------------------

/// The name is the kind's word and a field of the `User.Label` row, so that editing the row changes the name.
#[test]
fn a_kinds_name_is_its_word_followed_by_a_field_of_its_label_row() {
    let mut wrong = Vec::new();
    for (stencil, master, word) in KINDS {
        let mut s = session();
        let id = drop_on(&mut s, stencil, master);
        let doc = s.document().unwrap();
        let first = shown(doc, id);
        if first != format!("{word}1") {
            wrong.push(format!("{master}: shows {first:?}, wanted {word}1"));
        }
        if !matches!(parts(doc, id).as_slice(), [.., TextPart::Fld { .. }]) {
            wrong.push(format!("{master}: its text ends with no field: {:?}", parts(doc, id)));
        }
        // A text with a field is the dropped shape's own, as every dropped shape's is: an edit of the row writes the new number into it.
        if !holds_its_text(doc, id) {
            wrong.push(format!("{master}: the dropped shape holds no text of its own"));
        }
        let page = page_of(&s);
        run(&mut s, "sheet.set_cell", json!({"page": page, "id": id, "cell": "User.Label", "formula": "7"}));
        let after = shown(s.document().unwrap(), id);
        if after != format!("{word}7") {
            wrong.push(format!("{master}: with User.Label 7 it shows {after:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn an_instances_name_is_written_as_an_instance_and_underlined() {
    let style = CellAddr::in_row("Character", None, RowKey::Ix(0), "Style");
    let mut wrong = Vec::new();
    for (master, words) in INSTANCES {
        let mut s = session();
        let id = drop_on(&mut s, "uml-deployment", master);
        let doc = s.document().unwrap();
        if shown(doc, id) != words {
            wrong.push(format!("{master}: shows {:?}, wanted {words:?}", shown(doc, id)));
        }
        // Bit 4 of a character row's style is the underline.
        if cell_number(doc, id, &style) as u32 & 4 == 0 {
            wrong.push(format!("{master}: its name is not underlined"));
        }
    }
    for (stencil, master, _) in KINDS {
        let mut s = session();
        let id = drop_on(&mut s, stencil, master);
        if cell_number(s.document().unwrap(), id, &style) as u32 & 4 != 0 {
            wrong.push(format!("{master}: a kind's name is underlined"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// ---- the files --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_keyword_and_the_name_read_back_from_vsdx_and_odg_and_show_stereotype_still_works() {
    let mut wrong = Vec::new();
    for file in ["k.vsdx", "k.odg"] {
        for (stencil, master, keyword) in KEYWORDED {
            for shown_before in [true, false] {
                let mut s = session();
                let id = drop_on(&mut s, stencil, master);
                if !shown_before {
                    toggle_stereotype(&mut s, id);
                }
                let name = shown(s.document().unwrap(), id);
                let dir = Dir::new();
                let mut again = saved_and_opened(&mut s, &dir, file);
                let what = format!("{master}, {file}, shown {shown_before}");
                if let Err(why) = keyword_is(&again, id, keyword, shown_before) {
                    wrong.push(format!("{what}: {why}"));
                }
                if shown(again.document().unwrap(), id) != name {
                    wrong.push(format!("{what}: the name reads {:?}, was {name:?}", shown(again.document().unwrap(), id)));
                }
                toggle_stereotype(&mut again, id);
                if let Err(why) = keyword_is(&again, id, keyword, !shown_before) {
                    wrong.push(format!("{what}, toggled after the reopen: {why}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn an_instances_underline_and_a_kinds_field_read_back_from_vsdx_and_odg() {
    let style = CellAddr::in_row("Character", None, RowKey::Ix(0), "Style");
    let mut wrong = Vec::new();
    for file in ["i.vsdx", "i.odg"] {
        for (master, words) in INSTANCES {
            let mut s = session();
            let id = drop_on(&mut s, "uml-deployment", master);
            let dir = Dir::new();
            let again = saved_and_opened(&mut s, &dir, file);
            let doc = again.document().unwrap();
            if shown(doc, id) != words || cell_number(doc, id, &style) as u32 & 4 == 0 {
                wrong.push(format!("{master}, {file}: shows {:?}, style {}", shown(doc, id), cell_number(doc, id, &style)));
            }
        }
        for (stencil, master, word) in KINDS {
            let mut s = session();
            let id = drop_on(&mut s, stencil, master);
            let dir = Dir::new();
            let again = saved_and_opened(&mut s, &dir, file);
            if shown(again.document().unwrap(), id) != format!("{word}1") {
                wrong.push(format!("{master}, {file}: shows {:?}", shown(again.document().unwrap(), id)));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
