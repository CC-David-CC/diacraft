//! **A group that draws a figure of its own is written with one more member**: a custom shape on the group's frame that holds the group's own
//! `Geometry`, placed first when the group draws its members over it (`DisplayMode` 1) and last otherwise, whose own automatic style carries `diacraft:face="1"`.
//! So **another program draws the figure**: a face's disc and mouth, a cylinder's body, a ribbon's panels. DiaCraft folds the member back into the group and makes no shape of it, so the drawing
//! reads back as the session had it, with the same shapes, the same numbers and the same frames.
//!
//! "The standard markup alone" is the file as another program reads it: DiaCraft's document file taken out of the package (a LibreOffice save drops it) and every attribute of
//! DiaCraft's namespace taken off the styles, so that the picture is made of ODF and nothing of DiaCraft's own.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::odg_build::{Dir, content_of, open_bytes_in, open_drawing, package};
use crate::odg_file::{assert_saves_again_as_no_edit, four};
use crate::odg_limits::OWN_FIGURE_GROUPS;
use crate::stencils2_support::{PIXEL_SLACK, assert_reads_back_as_made, drawn, reopened};
use crate::{blank_session, run};

/// The Venn diagrams with a caption, whose frame is not the box of their members (the `FRAMES_KEPT`, with the three faces, which are among [`OWN_FIGURE_GROUPS`]).
const VENN_WITH_CAPTION: [&str; 2] = ["venn.2-sets-venn-with-caption", "venn.3-sets-venn-with-caption"];

/// Every built-in group figure this task holds: the thirteen that draw a figure of their own, and the two Venn diagrams with a caption.
fn figures() -> Vec<&'static str> {
    OWN_FIGURE_GROUPS.iter().chain(&VENN_WITH_CAPTION).copied().collect()
}

/// The `draw:g` elements of `content`, each as the text between its start tag and its end tag (a group holds no group in these drawings).
fn groups_of(content: &str) -> Vec<String> {
    content.split("<draw:g").skip(1).map(|rest| rest.split("</draw:g>").next().unwrap().to_owned()).collect()
}

/// The custom shapes of a group's text, each as its start tag and what it holds.
fn custom_shapes(group: &str) -> Vec<String> {
    group.split("<draw:custom-shape").skip(1).map(|rest| rest.split("</draw:custom-shape>").next().unwrap().to_owned()).collect()
}

/// The value of the attribute `name` in `text`, the first one.
fn attr<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let at = text.find(&format!(" {name}=\""))? + name.len() + 3;
    text.get(at..)?.split('"').next()
}

/// A length of the file (`3cm`, `1.181in`, `30mm`) in inches.
fn inches(length: &str) -> f64 {
    let (number, factor) = if let Some(n) = length.strip_suffix("cm") {
        (n, 1.0 / 2.54)
    } else if let Some(n) = length.strip_suffix("mm") {
        (n, 1.0 / 25.4)
    } else if let Some(n) = length.strip_suffix("in") {
        (n, 1.0)
    } else if let Some(n) = length.strip_suffix("pt") {
        (n, 1.0 / 72.0)
    } else {
        panic!("a length of no unit this test reads: {length}")
    };
    number.parse::<f64>().unwrap() * factor
}

/// The id of the shape a drop made.
fn dropped(s: &mut Session, master: &str, page: u32, (x, y): (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// **The red test of **: a smiling face dropped into an opened `.odg` and saved. Its `draw:g` holds three custom shapes, the two eyes and **one 3 cm square (1.181 in), the face's
/// own figure, whose path draws the disc and the mouth** (two subpaths), first in the group (the face draws its eyes over its disc, `DisplayMode` 1), on a style that carries
/// `diacraft:face="1"`. Before a change the group held the two eyes alone, and another program drew the face as two eyes.
#[test]
fn a_smiling_face_dropped_into_an_opened_odg_is_saved_with_its_disc_and_mouth_as_one_more_member() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    dropped(&mut s, "decorative.smiling-face", 0, (4.0, 2.0));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["warning_count"], 0, "the save says nothing: {saved}");
    let bytes = dir.read("a.odg");
    let content = content_of(&bytes);
    let groups = groups_of(&content);
    assert_eq!(groups.len(), 1, "one group: {content}");
    let shapes = custom_shapes(&groups[0]);
    assert_eq!(shapes.len(), 3, "the eyes and the face's own figure: {}", groups[0]);
    let face = &shapes[0];
    let (w, h) = (inches(attr(face, "svg:width").unwrap()), inches(attr(face, "svg:height").unwrap()));
    assert!((w - 1.181).abs() < 1e-3 && (h - 1.181).abs() < 1e-3, "a 3 cm square: {w} by {h} in: {face}");
    let path = attr(face, "draw:enhanced-path").unwrap();
    assert!(path.matches(" N").count() >= 2, "the disc and the mouth, two subpaths: {path}");
    for eye in &shapes[1..] {
        assert_eq!(attr(eye, "draw:enhanced-path"), Some("U 10800 10800 10800 10800 0 360 N"), "an eye: {eye}");
    }
    let style = attr(face, "draw:style-name").unwrap();
    let styles = content.split("<style:style ").find(|s| s.contains(&format!("style:name=\"{style}\""))).unwrap();
    assert!(styles.contains(":face=\"1\""), "the figure's own style says it is the group's: {styles}");
}

// ---- the standard markup alone --------------------------------------------------------------------------------------------------------

/// `text` with every attribute of DiaCraft's namespace taken off (one whose prefix is `diacraft`, with digits after it or none): what another program that keeps none of it reads.
fn without_diacraft_attributes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(" diacraft") {
        let after = &rest[at + " diacraft".len()..];
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        let is_attr = after[digits..].starts_with(':');
        let value = is_attr.then(|| after.find("=\"")).flatten();
        match value {
            Some(eq) => {
                let close = after[eq + 2..].find('"').unwrap() + eq + 3;
                out.push_str(&rest[..at]);
                rest = &after[close..];
            }
            None => {
                out.push_str(&rest[..at + 1]);
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The package `bytes` as another program reads it: the parts but DiaCraft's own, the styles of `content.xml` and `styles.xml` with no attribute of DiaCraft's namespace.
fn standard_markup_alone(bytes: &[u8]) -> Vec<u8> {
    let read = diacraft_odg::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for name in read.parts() {
        if name.starts_with("DiaCraft/") || name == "mimetype" || name.starts_with("META-INF/") {
            continue;
        }
        let data = read.part(name).unwrap().to_vec();
        let data = if name == "content.xml" || name == "styles.xml" {
            without_diacraft_attributes(std::str::from_utf8(&data).unwrap()).into_bytes()
        } else {
            data
        };
        files.push((name.to_owned(), data));
    }
    package(crate::odg_build::DRAWING, files)
}

/// Asserts that `read` draws page 0 as `made` does, pixel by pixel within [`PIXEL_SLACK`].
#[track_caller]
fn assert_same_picture(made: &Document, read: &Document, what: &str) {
    let (a, b) = (drawn(made), drawn(read));
    assert_eq!((a.0, a.1), (b.0, b.1), "{what}: the picture's size");
    let worst = a.2.iter().zip(b.2.iter()).map(|(x, y)| (i32::from(*x) - i32::from(*y)).abs()).max().unwrap_or(0);
    assert!(worst <= PIXEL_SLACK, "{what}: the standard markup alone draws it otherwise than the session (the worst channel differs by {worst})");
}

/// The shapes of page 0 of `doc`, depth first: each with its `ID`, its number of members and its frame, as the engine reads it (an instance's cells are its master's where it holds none).
fn tree(doc: &Document) -> Vec<(u32, usize, [f64; 4])> {
    let page = doc.pages.get(0).unwrap();
    let mut out = Vec::new();
    let mut stack: Vec<&Shape> = page.shapes.iter().rev().map(|s| &**s).collect();
    while let Some(shape) = stack.pop() {
        let f = diacraft_engine::draw::shape_frame(doc, page.id, shape.id).unwrap();
        out.push((shape.id, shape.children.len(), [f.pin_x, f.pin_y, f.width, f.height]));
        stack.extend(shape.children.iter().rev().map(|c| &**c));
    }
    out
}

/// Asserts that `read` holds the shapes `made` holds: the same `ID`s, members and frames (to 1E-6 inch), and nothing more.
#[track_caller]
fn assert_same_shapes(made: &Document, read: &Document, what: &str) {
    let (a, b) = (tree(made), tree(read));
    assert_eq!(
        a.iter().map(|(id, n, _)| (*id, *n)).collect::<Vec<_>>(),
        b.iter().map(|(id, n, _)| (*id, *n)).collect::<Vec<_>>(),
        "{what}: the shapes"
    );
    for ((_, _, x), (_, _, y)) in a.iter().zip(&b) {
        assert!(x.iter().zip(y).all(|(p, q)| (p - q).abs() < 1e-6), "{what}: a frame is {x:?} in the session and {y:?} in the file");
    }
}

/// A smaller and a wider frame, about the same pin.
fn resize(s: &mut Session, id: u32) {
    let doc = s.document().unwrap();
    let f = diacraft_engine::draw::shape_frame(doc, doc.pages.get(0).unwrap().id, id).unwrap();
    let (w, h) = (f.width * 1.5, f.height * 0.75);
    run(s, "shape.resize", json!({"id": id, "x": f.pin_x - w / 2.0, "y": f.pin_y - h / 2.0, "width": w, "height": h}));
}

/// **Each group figure's standard markup alone draws it** (acceptance 1), dropped into an opened `.odg` and saved in place, then resized and saved again, and in a drawing that never was an
/// `.odg`, saved as one (the model writer): the file with DiaCraft's document file and attributes taken away draws page 0 as the session does. And DiaCraft reads each file back as the session
/// had it: the same picture, the same shapes with the same `ID`s and frames, no extra shape; a second save is no edit.
#[test]
fn each_group_figure_is_drawn_by_the_standard_markup_alone_and_read_back_by_diacraft_as_the_session_had_it() {
    for master in figures() {
        // Saved into an opened `.odg`, and again after a resize.
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &four());
        let id = dropped(&mut s, master, 0, (4.0, 2.0));
        for step in ["dropped", "resized"] {
            let what = format!("{master}, {step}, saved in place");
            if step == "resized" {
                resize(&mut s, id);
            }
            let saved = run(&mut s, "file.save", json!({}));
            assert_eq!(saved["warning_count"], 0, "{what}: the save says nothing: {saved}");
            let bytes = dir.read("a.odg");
            let markup = groups_of(&content_of(&bytes)).join("\n");
            // A save into a file writes a new shape's text as plain characters, its formatting carried in DiaCraft's data (the `odg` crate's `Editor::paragraphs_text`): the captions of
            // a Venn diagram are drawn by another program in the file's default formatting, whatever the group draws. The new drawing below, which the model writer writes, holds them whole.
            if step == "dropped" && !VENN_WITH_CAPTION.contains(&master) {
                let alone = open_bytes_in(&dir, "alone.odg", &standard_markup_alone(&bytes));
                assert_same_picture(s.document().unwrap(), alone.document().unwrap(), &format!("{what}: {markup}"));
            }
            assert_face_on_the_group_frame(s.document().unwrap(), id, &content_of(&bytes), &what);
            let again = reopened(&dir);
            assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 4, &what);
            assert_same_shapes(s.document().unwrap(), again.document().unwrap(), &what);
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        }
        // A new drawing saved as an `.odg`.
        let what = format!("{master}, a new drawing saved as .odg");
        let mut s = blank_session();
        dropped(&mut s, master, 1, (4.0, 4.0));
        let dir = Dir::new();
        let saved = run(&mut s, "file.save_as", json!({"path": dir.path("a.odg")}));
        assert_eq!(saved["warning_count"], 0, "{what}: the save says nothing: {saved}");
        let bytes = dir.read("a.odg");
        let alone = open_bytes_in(&dir, "alone.odg", &standard_markup_alone(&bytes));
        assert_same_picture(s.document().unwrap(), alone.document().unwrap(), &what);
        let again = reopened(&dir);
        assert_reads_back_as_made(s.document().unwrap(), again.document().unwrap(), 0, &what);
        assert_same_shapes(s.document().unwrap(), again.document().unwrap(), &what);
    }
}

/// The first `draw:g` of `content`, when the group `id` of page 0 of `doc` draws a figure of its own, holds one custom shape on the group's frame (to 1E-6 inch), on a style that carries
/// `diacraft:face="1"`: the figure follows a resize of the group. A group that draws none holds no such member.
#[track_caller]
fn assert_face_on_the_group_frame(doc: &Document, id: u32, content: &str, what: &str) {
    let page = doc.pages.get(0).unwrap();
    let f = diacraft_engine::draw::shape_frame(doc, page.id, id).unwrap();
    let height = page.sheet.cell("PageHeight").and_then(|c| c.value.as_ref()?.number()).unwrap();
    let group = groups_of(content).into_iter().next().unwrap();
    let marked: Vec<String> = custom_shapes(&group)
        .into_iter()
        .filter(|shape| {
            let style = attr(shape, "draw:style-name").unwrap();
            content
                .split("<style:style ")
                .any(|s| s.contains(&format!("style:name=\"{style}\"")) && s.split("</style:style>").next().unwrap().contains(":face=\"1\""))
        })
        .collect();
    let draws = !VENN_WITH_CAPTION.iter().any(|m| what.starts_with(m));
    assert_eq!(marked.len(), usize::from(draws), "{what}: the group's own figure: {group}");
    if let Some(face) = marked.first() {
        let n = |name: &str| inches(attr(face, name).unwrap());
        let (w, h, x, y) = (n("svg:width"), n("svg:height"), n("svg:x"), n("svg:y"));
        let want = (f.width, f.height, f.pin_x - f.width / 2.0, height - (f.pin_y + f.height / 2.0));
        assert!(
            (w - want.0).abs() < 1e-6 && (h - want.1).abs() < 1e-6 && (x - want.2).abs() < 1e-6 && (y - want.3).abs() < 1e-6,
            "{what}: the figure is on {w} by {h} at ({x}, {y}), the group on {want:?}: {face}"
        );
    }
}

/// `content` with the element of the figure the first group draws itself taken out (the custom shape whose own style carries `diacraft:face="1"`): `content.xml` with the figure
/// riding in the group's entry alone.
fn without_the_figure(content: &str) -> String {
    let group = content.find("<draw:g").unwrap();
    let mut at = group;
    loop {
        let start = at + content[at..].find("<draw:custom-shape").unwrap();
        let end = start + content[start..].find("</draw:custom-shape>").unwrap() + "</draw:custom-shape>".len();
        let style = attr(&content[start..end], "draw:style-name").unwrap();
        let marked = content
            .split("<style:style ")
            .any(|s| s.contains(&format!("style:name=\"{style}\"")) && s.split("</style:style>").next().unwrap().contains(":face=\"1\""));
        if marked {
            return format!("{}{}", &content[..start], &content[end..]);
        }
        at = end;
    }
}

/// `bytes` with `content.xml` replaced by `content`, every other entry (the manifest and DiaCraft's document file among them) as it was: `mimetype` first and stored, the rest deflated.
fn with_content(bytes: &[u8], content: &str) -> Vec<u8> {
    use diacraft_container::zip::{Archive, ArchiveWriter, Method};
    let mut archive = Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let names: Vec<String> = archive.entries().iter().map(|e| e.name.clone()).collect();
    let mut out = ArchiveWriter::new();
    for (at, name) in names.into_iter().enumerate() {
        let data =
            if name == "content.xml" { content.as_bytes().to_vec() } else { archive.inflate(at, &mut diacraft_container::Work::default()).unwrap() };
        let method = if name == "mimetype" || name.ends_with(".png") { Method::Stored } else { Method::Deflated };
        out.add(&name, &data, method).unwrap();
    }
    out.finish().unwrap()
}

/// **A group whose figure is in its entry alone**, with no member for it. A face saved and its figure's element taken out of `content.xml`, as another program may take it out, is read back as the session had it (the picture, the shapes, their `ID`s and frames); saved with no edit, it is the same bytes; resized and saved, it is
/// written with its figure, and read back as the session has it.
#[test]
fn a_group_with_its_figure_in_its_entry_alone_reads_back_exactly_and_gains_the_member_once_resized() {
    for master in ["decorative.smiling-face", "can", "decorative.ribbon"] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &four());
        let id = dropped(&mut s, master, 0, (4.0, 2.0));
        run(&mut s, "file.save", json!({}));
        let content = content_of(&dir.read("a.odg"));
        let bare = with_content(&dir.read("a.odg"), &without_the_figure(&content));
        let mut opened = open_bytes_in(&dir, "bare.odg", &bare);
        let what = format!("{master}, with no element for its figure");
        assert_reads_back_as_made(s.document().unwrap(), opened.document().unwrap(), 4, &what);
        assert_same_shapes(s.document().unwrap(), opened.document().unwrap(), &what);
        assert_saves_again_as_no_edit(&dir, &mut opened, "bare.odg");
        resize(&mut opened, id);
        let saved = run(&mut opened, "file.save", json!({}));
        assert_eq!(saved["warning_count"], 0, "{what}, resized: {saved}");
        assert_face_on_the_group_frame(opened.document().unwrap(), id, &content_of(&dir.read("bare.odg")), &what);
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path("bare.odg")}));
        assert_reads_back_as_made(opened.document().unwrap(), again.document().unwrap(), 4, &format!("{what}, resized"));
        assert_same_shapes(opened.document().unwrap(), again.document().unwrap(), &format!("{what}, resized"));
    }
}

/// The test's own tool: an attribute of DiaCraft's namespace is taken off and nothing else.
#[test]
fn the_attributes_of_diacrafts_namespace_are_taken_off_and_nothing_else() {
    let text = r#"<a diacraft:id="4" x="1" diacraft2:face="1" diacraftish="2"><b diacraft:cells="&lt;x/&gt;"/> diacraft words</a>"#;
    assert_eq!(without_diacraft_attributes(text), r#"<a x="1" diacraftish="2"><b/> diacraft words</a>"#);
}

/// Writes the file another program is asked to draw (the check by LibreOffice, a script outside the repository): a smiling face dropped into an opened `.odg` and saved, as
/// `smiling-face.odg` in the folder `GROUPGEOM_LO_DIR` names. Run with `cargo test -p diacraft-engine --test it write_the_smiling_face_for_another_program -- --ignored`.
#[test]
#[ignore = "writes a file for a check by another program"]
fn write_the_smiling_face_for_another_program() {
    let out = std::path::PathBuf::from(std::env::var("GROUPGEOM_LO_DIR").expect("GROUPGEOM_LO_DIR names the folder the file goes to"));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    dropped(&mut s, "decorative.smiling-face", 0, (4.0, 2.0));
    run(&mut s, "file.save", json!({}));
    std::fs::write(out.join("smiling-face.odg"), dir.read("a.odg")).unwrap();
}
