//! (the bullets on a group's own frame formulas and on a member's,; the owner's Q35 (a) and Q36 (a)): a group read back from an `.odg` keeps the
//! formulas of its size and place, in its entry of DiaCraft's document file, and every member keeps its own and its master's on its style. Each case saves, reopens and then **edits** the drawing, and
//! compares it with a twin that was never saved after the same edits.

use std::collections::{BTreeMap, HashMap};

use diacraft_doc::{CellAddr, Document, Member, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::odg_build::{Dir, content_of, part_of};
use crate::run;

/// The cells of a shape's frame and pose.
const FRAME: [&str; 9] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX", "FlipY"];

fn first_page(d: &Document) -> u32 {
    d.pages.get(0).unwrap().id
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn id_of(v: &Value) -> u32 {
    u32::try_from(v["id"].as_u64().unwrap()).unwrap()
}

/// The `ID` of the first shape of the page `page` (by place among the pages).
fn first_shape(s: &Session, page: usize) -> u32 {
    doc(s).pages.get(page).unwrap().shapes.get(0).unwrap().id
}

/// `s` saved as `name` in `dir` and read again, with what the save said.
fn reopened(s: &mut Session, dir: &Dir, name: &str) -> (Value, Session) {
    let path = dir.path(name);
    let said = run(s, "file.save_as", json!({ "path": path }));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({ "path": path }));
    (said, t)
}

/// A shape and its members at every depth: the place in the group (`G`, `G.0`, `G.0.1`), its reference and its `ID`.
fn tree(d: &Document, page: u32, top: u32) -> Vec<(String, ShapeRef, u32)> {
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(page), top).unwrap_or_else(|| panic!("no shape {top}"));
    let mut out = Vec::new();
    let mut stack = vec![("G".to_owned(), at)];
    while let Some((path, at)) = stack.pop() {
        let id = res.shape(&at).unwrap().id;
        let members = res.effective_members(&at).unwrap_or_default();
        for (k, member) in members.into_iter().enumerate().rev() {
            if let Member::Local(child) = member {
                stack.push((format!("{path}.{k}"), child));
            }
        }
        out.push((path, at, id));
    }
    out
}

/// `source` with each `Sheet.<id>!` written as what `label` calls the shape the `ID` stands for, so that the formula of a master and the formula of a copy are the same text when they name the same shapes.
fn relabelled(source: &str, label: impl Fn(u32) -> String) -> String {
    let lower = source.to_ascii_lowercase();
    let (mut out, mut from) = (String::new(), 0);
    while let Some(at) = lower[from..].find("sheet.") {
        let digits_at = from + at + "sheet.".len();
        let digits: String = lower[digits_at..].chars().take_while(char::is_ascii_digit).collect();
        out.push_str(&source[from..digits_at]);
        if !digits.is_empty() && lower[digits_at + digits.len()..].starts_with('!') {
            out.push_str(&digits.parse::<u32>().map_or_else(|_| digits.clone(), &label));
        } else {
            out.push_str(&digits);
        }
        from = digits_at + digits.len();
    }
    out.push_str(&source[from..]);
    out
}

/// What a frame cell of a shape of a tree resolves to: the formula (with the shapes it names by their place in the tree) and the value, a master's merged in.
#[derive(Clone, Debug, PartialEq)]
struct Frame {
    formula: Option<String>,
    value: Option<f64>,
}

/// Every frame cell of the shape `top` and of its members, by `place.Cell`. A turn or a flip that is 0 and has no formula is not listed, since a shape without the cell has it.
fn frames(d: &Document, page: u32, top: u32) -> BTreeMap<String, Frame> {
    let res = Resolver::new(d);
    let shapes = tree(d, page, top);
    let by_id: HashMap<u32, String> = shapes.iter().map(|(path, _, id)| (*id, path.clone())).collect();
    let label = |named: u32| by_id.get(&named).cloned().unwrap_or_else(|| format!("{named}?"));
    let mut out = BTreeMap::new();
    for (path, at, _) in &shapes {
        for name in FRAME {
            let found = res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name));
            let formula = found.as_ref().and_then(|f| {
                let text = f.formula.cell?.formula.text()?;
                Some(match &f.rebind {
                    Some(rebind) => {
                        relabelled(text, |n| res.rebind(rebind, n).and_then(|r| res.shape(&r)).map_or_else(|| format!("{n}?"), |s| label(s.id)))
                    }
                    None => relabelled(text, label),
                })
            });
            let value = found.as_ref().and_then(|f| f.value.cell?.value.as_ref()?.number());
            if formula.is_none() && value.is_none_or(|v| v == 0.0) && ["Angle", "FlipX", "FlipY"].contains(&name) {
                continue;
            }
            out.insert(format!("{path}.{name}"), Frame { formula, value });
        }
    }
    out
}

/// How many formulas the check after a save says are lost.
fn lost(said: &Value) -> u64 {
    said["checked"]["classes"]
        .as_array()
        .map_or(0, |list| list.iter().filter(|c| c["class"] == "formulas").map(|c| c["count"].as_u64().unwrap_or(0)).sum())
}

/// Whether a save gave a note of the class `class`.
fn noted(said: &Value, class: &str) -> bool {
    said["notes"].as_array().is_some_and(|list| list.iter().any(|n| n["class"] == class))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6
}

/// The cells whose values differ between the two trees, in words with both formulas.
fn values_differ(never: &BTreeMap<String, Frame>, read: &BTreeMap<String, Frame>) -> Vec<String> {
    let mut bad = Vec::new();
    for (key, a) in never {
        match read.get(key) {
            None => bad.push(format!("{key}: {a:?} against none")),
            Some(b) if !matches!((a.value, b.value), (Some(x), Some(y)) if near(x, y)) => bad.push(format!("{key}: {a:?} against {b:?}")),
            _ => {}
        }
    }
    bad.extend(read.keys().filter(|k| !never.contains_key(*k)).map(|k| format!("{k}: none against {:?}", read[k])));
    bad
}

/// A formula's text with each number written to nine significant digits: the shares `shape.group` writes carry the rounding of the nine places its frame cells hold, which a refit or a read makes again
/// to the last bits, and the same formula is then spelled by two numbers a billionth apart.
fn alike(formula: &str) -> String {
    let mut out = String::new();
    let mut number = String::new();
    let flush = |number: &mut String, out: &mut String| {
        if !number.is_empty() {
            match number.parse::<f64>() {
                Ok(v) => out.push_str(&format!("{v:.8e}")),
                Err(_) => out.push_str(number),
            }
            number.clear();
        }
    };
    for c in formula.chars() {
        if c.is_ascii_digit()
            || (c == '.' && !number.is_empty())
            || (matches!(c, '-' | '+') && number.ends_with('e'))
            || (c == 'e' && !number.is_empty())
        {
            number.push(c);
        } else {
            flush(&mut number, &mut out);
            out.push(c);
        }
    }
    flush(&mut number, &mut out);
    out
}

/// The cells the never-saved twin holds a formula in that the drawing read holds another formula or none in. A formula that is only a number is no formula (the file holds the value).
fn formulas_lost(never: &BTreeMap<String, Frame>, read: &BTreeMap<String, Frame>) -> Vec<String> {
    never
        .iter()
        .filter_map(|(key, a)| {
            let formula = a.formula.as_ref().filter(|f| f.trim().parse::<f64>().is_err())?;
            let got = read.get(key).and_then(|b| b.formula.as_ref());
            (got.map(|g| alike(g)) != Some(alike(formula))).then(|| format!("{key}: {formula} against {got:?}"))
        })
        .collect()
}

#[track_caller]
fn assert_as_twin(never: &Session, never_id: u32, read: &Session, read_id: u32, what: &str) {
    let a = frames(doc(never), first_page(doc(never)), never_id);
    let b = frames(doc(read), first_page(doc(read)), read_id);
    let bad = values_differ(&a, &b);
    assert!(bad.is_empty(), "{what}: the values differ from the drawing never saved: {bad:#?}");
    let lost = formulas_lost(&a, &b);
    assert!(lost.is_empty(), "{what}: formulas lost: {lost:#?}");
}

/// The shape widened to `width` inches (its lower-left corner where it was), or made `height` tall, by the cell a person types.
fn set_size(s: &mut Session, id: u32, cell: &str, inches: f64) {
    let page = first_page(doc(s));
    run(s, "sheet.set_cell", json!({ "id": id, "page": page, "cell": cell, "formula": format!("{inches} in") }));
}

fn resize_to_width(s: &mut Session, id: u32, width: f64) {
    let page = first_page(doc(s));
    let f = diacraft_engine::draw::shape_frame(doc(s), page, id).unwrap();
    run(s, "shape.resize", json!({ "id": id, "page": page, "x": f.x, "y": f.y, "width": width, "height": f.height }));
}

/// A new drawing with an org chart position dropped at (4, 6).
fn position() -> (Session, u32) {
    let mut s = diacraft_testkit::fixtures::blank_session();
    let page = first_page(doc(&s));
    let id = id_of(&run(&mut s, "shape.drop", json!({ "master": "orgchart.position", "page": page, "x": 4.0, "y": 6.0 })));
    (s, id)
}

/// The member of `top` that is a group, by its place in the position.
fn member_group(shapes: &[(String, ShapeRef, u32)]) -> String {
    shapes.iter().find(|(path, ..)| path != "G" && shapes.iter().any(|(other, ..)| other.starts_with(&format!("{path}.")))).unwrap().0.clone()
}

/// The position's member group keeps its size and place formulas through an `.odg`, so widening the position widens its members, and so does its height.
#[test]
fn an_org_chart_position_read_from_an_odg_follows_its_size_as_the_drawing_never_saved_does() {
    let dir = Dir::new();
    let (mut s, id) = position();
    let (_, mut t) = reopened(&mut position().0, &dir, "position.odg");
    let read = first_shape(&t, 0);
    let shapes = tree(doc(&t), first_page(doc(&t)), read);
    let before = frames(doc(&t), first_page(doc(&t)), read);
    let group = member_group(&shapes);
    let formula_of = |f: &BTreeMap<String, Frame>, cell: &str| f[&format!("{group}.{cell}")].formula.clone();
    assert_eq!(formula_of(&before, "Width").as_deref(), Some("Sheet.G!Width*0.5"), "{before:#?}");
    assert_eq!(formula_of(&before, "Height").as_deref(), Some("Sheet.G!Height*0.03"));
    // The rule stands under the name and, while the card shows no picture, under the centred words.
    assert_eq!(formula_of(&before, "PinX").as_deref(), Some("IF(Sheet.G!User.DiaCraftOrgPictureHidden=1,Sheet.G!Width*0.5,Sheet.G!Width*0.71)"));
    assert_eq!(formula_of(&before, "PinY").as_deref(), Some("Sheet.G!Height*0.342619048"));
    assert_as_twin(&s, id, &t, read, "read");
    resize_to_width(&mut s, id, 3.25);
    resize_to_width(&mut t, read, 3.25);
    assert_as_twin(&s, id, &t, read, "widened to 3.25 in");
    let widened = frames(doc(&t), first_page(doc(&t)), read);
    assert!(widened[&format!("{group}.Width")].value.is_some_and(|w| near(w, 1.625)), "{widened:#?}");
    set_size(&mut s, id, "Height", 1.75);
    set_size(&mut t, read, "Height", 1.75);
    assert_as_twin(&s, id, &t, read, "made 1.75 in tall");
    let taller = frames(doc(&t), first_page(doc(&t)), read);
    assert!(taller[&format!("{group}.Height")].value.is_some_and(|h| near(h, 0.0525)), "{:?}", taller[&format!("{group}.Height")]);
}

/// The same after the position's height changed and a second save: the check names no formula lost.
#[test]
fn an_org_chart_position_saved_again_after_its_height_changed_loses_no_formula() {
    let dir = Dir::new();
    let (mut s, id) = position();
    let (said, mut t) = reopened(&mut position().0, &dir, "first.odg");
    assert!(lost(&said) == 0 && !noted(&said, "group_frame_not_kept"), "{said}");
    let read = first_shape(&t, 0);
    set_size(&mut s, id, "Height", 1.75);
    set_size(&mut t, read, "Height", 1.75);
    let (said, again) = reopened(&mut t, &dir, "second.odg");
    assert_eq!(lost(&said), 0, "{said}");
    assert_as_twin(&s, id, &again, first_shape(&again, 0), "saved and read twice");
}

/// The entry holds the member group's four cells with their formulas and values, and no frame cell that is a plain value; a save with no edit writes the same bytes.
#[test]
fn the_member_groups_entry_holds_its_formulas_and_a_save_with_no_edit_writes_the_same_bytes() {
    let dir = Dir::new();
    // Every Save As writes its time, so the two saves compared below read one pinned clock.
    let mut made = position().0;
    made.pin_clock(Some(crate::native_common::PINNED));
    let (_, mut t) = reopened(&mut made, &dir, "position.odg");
    t.pin_clock(Some(crate::native_common::PINNED));
    let docfile = part_of(&dir.read("position.odg"), "DiaCraft/document.xml");
    let entry =
        docfile.split("<diacraft:group").find(|e| e.contains("name=\"Group_2\"")).unwrap_or_else(|| panic!("no entry for Group_2: {docfile}"));
    let entry = &entry[..entry.find("</diacraft:group>").unwrap_or(entry.len())];
    for (cell, formula) in [
        ("Width", "Sheet.1!Width*0.5"),
        ("Height", "Sheet.1!Height*0.03"),
        ("PinX", "IF(Sheet.1!User.DiaCraftOrgPictureHidden=1,Sheet.1!Width*0.5,Sheet.1!Width*0.71)"),
        ("PinY", "Sheet.1!Height*0.342619048"),
    ] {
        let at = entry.find(&format!("N=\"{cell}\"")).unwrap_or_else(|| panic!("no {cell} in {entry}"));
        let element = &entry[at..at + entry[at..].find('>').unwrap()];
        assert!(element.contains(&format!("F=\"{formula}\"")) && element.contains("V=\""), "{cell}: {element}");
    }
    for plain in ["LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"] {
        assert!(!entry.contains(&format!("N=\"{plain}\"")), "{plain}: {entry}");
    }
    let (said, again) = reopened(&mut t, &dir, "twice.odg");
    assert_eq!(said["edited"], false, "{said}");
    drop(again);
    assert_eq!(dir.read("position.odg"), dir.read("twice.odg"), "a save with no edit writes the same bytes");
}

/// **A stale entry**: the member group's members moved 1 in to the right in the markup, the document file kept: the rebuilt `PinX` stands without its formula, and the read says so.
#[test]
fn a_member_group_another_program_moved_keeps_the_rebuilt_place_without_its_formula() {
    let dir = Dir::new();
    let (_, _) = reopened(&mut position().0, &dir, "position.odg");
    let bytes = dir.read("position.odg");
    let content = content_of(&bytes);
    let moved = moved_in_group(&content, "Group_2", 1.0);
    assert_ne!(moved, content);
    let edited = crate::conn_points_files::with_content(&bytes, &moved);
    let path = dir.write("moved.odg", &edited);
    let mut t = Session::isolated();
    let opened = run(&mut t, "file.open", json!({ "path": path }));
    let read = first_shape(&t, 0);
    let f = frames(doc(&t), first_page(doc(&t)), read);
    let shapes = tree(doc(&t), first_page(doc(&t)), read);
    let group = member_group(&shapes);
    assert_eq!(f[&format!("{group}.PinX")].formula, None, "{f:#?}");
    assert_eq!(f[&format!("{group}.Width")].formula.as_deref(), Some("Sheet.G!Width*0.5"), "{f:#?}");
    assert!(opened["file"]["warnings"].to_string().contains("moved, resized"), "{opened}");
}

/// `content` with every `svg:x` of the `draw:g` called `name` made `by` inches more.
fn moved_in_group(content: &str, name: &str, by: f64) -> String {
    let start = content.find(&format!("<draw:g draw:name=\"{name}\"")).or_else(|| content.find(&format!("draw:name=\"{name}\""))).unwrap();
    let start = content[..start + 1].rfind('<').unwrap();
    let end = start + content[start..].find("</draw:g>").unwrap();
    let mut group = content[start..end].to_owned();
    let mut out = String::new();
    while let Some(at) = group.find("svg:x=\"") {
        let from = at + 7;
        let len = group[from..].find('"').unwrap();
        let text = &group[from..from + len];
        let split = text.find(|c: char| c.is_ascii_alphabetic()).unwrap();
        let (n, unit) = text.split_at(split);
        let add = match unit {
            "cm" => by * 2.54,
            "mm" => by * 25.4,
            "in" => by,
            other => panic!("unit {other}"),
        };
        let new = format!("{}{unit}", n.parse::<f64>().unwrap() + add);
        out.push_str(&group[..from]);
        out.push_str(&new);
        group = group[from + len..].to_owned();
    }
    out.push_str(&group);
    format!("{}{}{}", &content[..start], out, &content[end..])
}

/// **V132** (lifted): a UML class read from an `.odg` grows with its compartments, as the drawing never saved does.
#[test]
fn a_uml_class_read_from_an_odg_grows_with_a_compartment_as_the_drawing_never_saved_does() {
    let class = || {
        let mut s = diacraft_testkit::fixtures::blank_session();
        let page = first_page(doc(&s));
        let id = id_of(&run(&mut s, "shape.drop", json!({ "master": "legacy.uml-class.class", "page": page, "x": 4.0, "y": 6.0 })));
        (s, id)
    };
    let dir = Dir::new();
    let (mut s, id) = class();
    let (said, mut t) = reopened(&mut class().0, &dir, "class.odg");
    assert!(lost(&said) == 0 && !noted(&said, "group_frame_not_kept"), "{said}");
    let read = first_shape(&t, 0);
    assert_as_twin(&s, id, &t, read, "read");
    let lines = "+ one : int\n+ two : int\n+ three : int\n+ four : int\n+ five : int\n+ six : int";
    for (session, group) in [(&mut s, id), (&mut t, read)] {
        let page = first_page(doc(session));
        let member = tree(doc(session), page, group).into_iter().find(|(path, ..)| path == "G.1").unwrap().2;
        run(session, "shape.set_text", json!({ "page": page, "id": member, "text": lines }));
    }
    assert_as_twin(&s, id, &t, read, "six attributes");
}

/// The background design's members name the page; saved as `.odg` the check names no formula lost, and after the reopen a new page size moves them as it moves the twin's.
#[test]
fn a_page_designs_members_keep_their_formulas_of_the_page_through_an_odg() {
    let dir = Dir::new();
    let designed = || {
        let mut s = diacraft_testkit::fixtures::blank_session();
        let page = first_page(doc(&s));
        run(&mut s, "page.design_background", json!({ "design": "brackish-lintel", "page": page }));
        s
    };
    let mut s = designed();
    let (said, mut t) = reopened(&mut designed(), &dir, "design.odg");
    assert_eq!(lost(&said), 0, "{said}");
    let background = |d: &Document| d.pages.iter().position(|p| p.background).unwrap();
    let group_of = |s: &Session| {
        let at = background(doc(s));
        (doc(s).pages.get(at).unwrap().id, first_shape(s, at))
    };
    let ((never_page, never), (read_page, read)) = (group_of(&s), group_of(&t));
    let formulas = |s: &Session, page: u32, top: u32| {
        frames(doc(s), page, top).into_iter().filter(|(k, _)| k.matches('.').count() == 2).collect::<BTreeMap<_, _>>()
    };
    let want = formulas(&s, never_page, never);
    let got = formulas(&t, read_page, read);
    assert!(formulas_lost(&want, &got).is_empty(), "{:#?}", formulas_lost(&want, &got));
    assert!(values_differ(&want, &got).is_empty(), "{:#?}", values_differ(&want, &got));
    // The design is on the background page, whose size the formulas name (`ThePage!`): it is made 11 by 8.5 in.
    for (session, page) in [(&mut s, never_page), (&mut t, read_page)] {
        run(session, "page.size", json!({ "page": page, "width": 11.0, "height": 8.5 }));
    }
    let want = formulas(&s, never_page, never);
    let got = formulas(&t, read_page, read);
    assert!(values_differ(&want, &got).is_empty(), "after the page grew: {:#?}", values_differ(&want, &got));
    assert!(formulas_lost(&want, &got).is_empty(), "after the page grew: {:#?}", formulas_lost(&want, &got));
}

/// The other design commands name no formula lost either.
#[test]
fn no_page_design_command_loses_a_formula_through_an_odg() {
    let border = {
        let mut s = diacraft_testkit::fixtures::blank_session();
        let listed = run(&mut s, "page.designs", json!({}));
        listed["borders"][0]["id"].as_str().unwrap_or_else(|| panic!("{listed}")).to_owned()
    };
    let session = |command: &str, params: &Value| {
        let mut s = diacraft_testkit::fixtures::blank_session();
        let page = first_page(doc(&s));
        if command == "page.design_background_color" {
            run(&mut s, "page.design_background", json!({ "design": "brackish-lintel", "page": page }));
        }
        // A title is given to a border design the page has.
        if command == "page.design_title" {
            run(&mut s, "page.design_border", json!({ "design": border, "page": page }));
        }
        let mut params = params.clone();
        params["page"] = json!(page);
        run(&mut s, command, params);
        s
    };
    for (command, params) in [
        ("page.design_background_color", json!({ "color": "#3366cc" })),
        ("page.design_border", json!({ "design": border })),
        ("page.design_title", json!({ "text": "Quarterly plan" })),
    ] {
        let dir = Dir::new();
        let mut s = session(command, &params);
        let (said, _) = reopened(&mut s, &dir, "design.odg");
        let after = diacraft_engine::odgfile::read_odg(&dir.read("design.odg"), &diacraft_odg::Limits::default()).unwrap().0;
        // The check pairs the pages in the order an `.odg` reads them (background pages last): so do the words that say what it names.
        let before = s.document().unwrap();
        let ordered = diacraft_odg::file_order(before);
        let before = ordered.as_ref().unwrap_or(before);
        let cells: Vec<String> =
            diacraft_engine::check::explain(before, &after).into_iter().filter(|line| line.contains("formulas:")).take(4).collect();
        assert_eq!(lost(&said), 0, "{command}: {said} {cells:?}");
    }
}

/// A new drawing with two rectangles grouped, the group the box of them; the `ID`s of the group and of its two members.
fn two_grouped() -> (Session, u32, u32, u32) {
    let mut s = diacraft_testkit::fixtures::blank_session();
    let page = first_page(doc(&s));
    let a = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 2.0, "y": 2.0 })));
    let b = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 4.0, "y": 2.0 })));
    let g = id_of(&run(&mut s, "shape.group", json!({ "ids": [a, b], "page": page })));
    (s, g, a, b)
}

fn set_formula(s: &mut Session, id: u32, cell: &str, formula: &str) {
    let page = first_page(doc(s));
    run(s, "sheet.set_cell", json!({ "id": id, "page": page, "cell": cell, "formula": formula }));
}

/// A member's formula that names the page comes back and follows the page.
#[test]
fn a_member_that_names_the_page_keeps_its_formula_and_follows_the_page() {
    let made = || {
        let (mut s, g, a, _) = two_grouped();
        set_formula(&mut s, a, "Width", "ThePage!PageWidth*0.25");
        (s, g)
    };
    let dir = Dir::new();
    let (mut s, g) = made();
    let (said, mut t) = reopened(&mut made().0, &dir, "page.odg");
    assert_eq!(lost(&said), 0, "{said}");
    let read = first_shape(&t, 0);
    assert_as_twin(&s, g, &t, read, "read");
    for session in [&mut s, &mut t] {
        let page = first_page(doc(session));
        run(session, "page.size", json!({ "page": page, "width": 11.0, "height": 8.5 }));
    }
    assert_as_twin(&s, g, &t, read, "the page made 11 in wide");
    let f = frames(doc(&t), first_page(doc(&t)), read);
    assert!(f["G.0.Width"].value.is_some_and(|w| near(w, 2.75)), "{f:#?}");
}

/// **The stale case**: the member moved 1 in by another program, the document file and styles kept: its place stands without its `PinX` formula, and the read says so.
#[test]
fn a_member_another_program_moved_keeps_its_place_without_its_formula() {
    let made = || {
        let (mut s, g, _, b) = two_grouped();
        set_formula(&mut s, b, "PinX", "ThePage!PageWidth*0.5");
        (s, g)
    };
    let dir = Dir::new();
    let (_, _) = reopened(&mut made().0, &dir, "page.odg");
    let bytes = dir.read("page.odg");
    let content = content_of(&bytes);
    // The second member, `b`, written last in the group: its `svg:x` is the last one before the group's end.
    let end = content.find("</draw:g>").unwrap();
    let x = content[..end].rfind("svg:x=\"").unwrap() + 7;
    let len = content[x..].find('"').unwrap();
    let text = &content[x..x + len];
    let split = text.find(|c: char| c.is_ascii_alphabetic()).unwrap();
    let (n, unit) = text.split_at(split);
    let inch = match unit {
        "cm" => 2.54,
        "mm" => 25.4,
        "in" => 1.0,
        other => panic!("unit {other}"),
    };
    let moved = format!("{}{}{unit}{}", &content[..x], n.parse::<f64>().unwrap() + inch, &content[x + len..]);
    let path = dir.write("moved.odg", &crate::conn_points_files::with_content(&bytes, &moved));
    let mut t = Session::isolated();
    let opened = run(&mut t, "file.open", json!({ "path": path }));
    let read = first_shape(&t, 0);
    let f = frames(doc(&t), first_page(doc(&t)), read);
    assert_eq!(f["G.1.PinX"].formula, None, "{f:#?}");
    assert!(opened["file"]["warnings"].to_string().contains("position changed"), "{opened}");
}

/// A group with a margin that a connector is glued to keeps its frame in its entry, with no note, and its member's formula; the connector ends where it did.
#[test]
fn a_glued_group_with_a_margin_keeps_its_frame_and_its_members_formula() {
    let made = || {
        let (mut s, g, a, _) = two_grouped();
        let page = first_page(doc(&s));
        let other = tree(doc(&s), page, g).into_iter().find(|(path, ..)| path == "G.1").unwrap().2;
        for member in [a, other] {
            for cell in ["PinX", "PinY", "Width", "Height"] {
                let value = frames(doc(&s), page, g)[&format!("G.{}.{cell}", u32::from(member == other))].value.unwrap();
                set_formula(&mut s, member, cell, &format!("{value} in"));
            }
        }
        let width = frames(doc(&s), page, g)["G.Width"].value.unwrap();
        set_formula(&mut s, g, "Width", &format!("{} in", width + 1.0));
        set_formula(&mut s, a, "PinX", "ThePage!PageWidth*0.1");
        run(&mut s, "sheet.add_section", json!({ "id": g, "page": page, "section": "Connection" }));
        run(&mut s, "sheet.add_row", json!({ "id": g, "page": page, "section": "Connection" }));
        set_formula(&mut s, g, "Connections.X1", "Width*1");
        set_formula(&mut s, g, "Connections.Y1", "Height*0.5");
        let line = run(&mut s, "connector.add", json!({ "page": page, "from": { "x": 7.0, "y": 5.0 }, "to": { "id": g, "point": 0 } }));
        (s, g, id_of(&line))
    };
    let ends = |s: &Session, id: u32| {
        let page = first_page(doc(s));
        let at = doc(s).find_shape(Owner::Page(page), id).unwrap();
        let shape = doc(s).shape(&at).unwrap();
        ["EndX", "EndY"].map(|c| shape.sheet.cell(c).and_then(|c| c.value.as_ref()?.number()).unwrap())
    };
    let dir = Dir::new();
    let (s, g, line) = made();
    let (said, t) = reopened(&mut made().0, &dir, "glued.odg");
    assert!(!noted(&said, "group_frame_not_kept"), "{said}");
    assert_eq!(lost(&said), 0, "{said}");
    let docfile = part_of(&dir.read("glued.odg"), "DiaCraft/document.xml");
    assert!(docfile.contains(" box=\"") && docfile.contains(" frame=\""), "{docfile}");
    let read = first_shape(&t, 0);
    assert_as_twin(&s, g, &t, read, "read");
    let page = first_page(doc(&t));
    let read_line = doc(&t).pages.get(0).unwrap().shapes.iter().find(|x| x.sheet.cell("BeginX").is_some()).unwrap().id;
    let (a, b) = (ends(&s, line), ends(&t, read_line));
    assert!(near(a[0], b[0]) && near(a[1], b[1]), "page {page}: the connector ends at {b:?}, the twin's at {a:?}");
}
