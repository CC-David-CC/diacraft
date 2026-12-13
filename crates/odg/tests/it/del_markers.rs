//! Vectors: a deleted-member marker (a shape with `Del`) is given no element in the drawing, rides whole in DiaCraft's
//! data beside its parent's link to a master, and comes back at its place. Every model is built in code; the file another program edited is the written one changed by hand.

use std::sync::Arc;

use diacraft_container::zip::{ArchiveWriter, Method};
use diacraft_doc::{Document, Shape, ShapeList, Text, TextPart};
use diacraft_odg::package::Package;
use diacraft_odg::{Form, Limits, OriginalPackage, ReadReport, WriteError, WriteOptions, Written, read, write_with};

use crate::carry::{repack, written};
use crate::drawing::Drawing;
use crate::flat::Flat;
use crate::model_write::blank;
use crate::write_core::{part, set_num};
use crate::write_groups::{group, member};
use crate::write_new::{push_shape, rectangle};

/// A marker of master shape `master_shape`: no shape of the drawing, no cell, no text.
fn marker(master_shape: u32) -> Shape {
    let mut s = Shape::new(u32::MAX);
    s.del = true;
    s.master_shape = Some(master_shape);
    s
}

/// A member of the group `Group_10`: `id`, standing for `master_shape`, `x` centimetres from the group's left.
fn part_of(id: u32, master_shape: u32, x: f64) -> Shape {
    let mut s = member(id, &format!("Member{id}"), (2.0, 2.0), (x, 1.0));
    s.master_shape = Some(master_shape);
    s
}

/// Instance 10 of master 2, named as the engine names a new group, holding `members`: the box is the box of members 2 by 2 centimetres whose centres are 1 and 7 centimetres from its left.
fn instance(members: Vec<Shape>) -> Shape {
    let mut g = group(10, (2.0, 2.0, 10.0, 4.0), members);
    g.name = Some(Arc::from("Group_10"));
    g.name_u = Some(Arc::from("Group_10"));
    g.master = Some(2);
    g
}

fn drawing_of(shape: Shape) -> Document {
    let mut doc = blank(0);
    push_shape(&mut doc, shape);
    doc
}

/// The drawing: instance 10 holds member 11 and two markers.
fn two_markers() -> Document {
    drawing_of(instance(vec![part_of(11, 6, 1.0), marker(7), marker(8)]))
}

fn read_back(bytes: &[u8]) -> (Document, ReadReport) {
    read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("the drawing did not read: {} ({e})", e.class()))
}

/// A save into the file `bytes` of the drawing `doc` read from it, with the index the read gave.
fn save_into(bytes: &[u8], doc: &Document) -> Written {
    let (_, report) = read_back(bytes);
    write_with(doc, Some(&OriginalPackage { bytes, index: &report.index }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("the save into the file is refused: {e} ({})", e.class()))
}

fn first_page_shapes(doc: &Document) -> &ShapeList {
    &doc.pages.get(0).unwrap().shapes
}

/// The shapes `(id, master shape, del)` of the group at the top of page 1.
fn members_of(doc: &Document) -> Vec<(u32, Option<u32>, bool)> {
    first_page_shapes(doc).get(0).unwrap().children.iter().map(|c| (c.id, c.master_shape, c.del)).collect()
}

fn markers_of(list: &ShapeList) -> Vec<Arc<Shape>> {
    list.iter().filter(|s| s.del).cloned().collect()
}

/// The warnings of the read.
fn warned(report: &ReadReport, class: &str) -> u64 {
    report.warned(class)
}

/// The document file's text.
fn docfile(bytes: &[u8]) -> String {
    part(bytes, "DiaCraft/document.xml")
}

fn marker_elements(text: &str, at: u32) -> usize {
    text.matches(&format!("<diacraft:marker at=\"{at}\">")).count()
}

/// The elements the page holds, by the index.
fn elements(report: &ReadReport) -> u32 {
    report.index.page(0).unwrap().elements()
}

#[test]
fn v155_markers_ride_in_the_group_entry_and_come_back_as_they_were() {
    let doc = two_markers();
    let bytes = written(&doc);
    let content = part(&bytes, "content.xml");
    assert!(!content.contains("4294967295"), "no element or style stands for a marker: {content}");
    let text = docfile(&bytes);
    assert_eq!(marker_elements(&text, 1), 2, "both after member 11: {text}");
    assert!(text.contains("master-shape=\"7\"") && text.contains("master-shape=\"8\""), "{text}");
    let (back, report) = read_back(&bytes);
    assert_eq!((elements(&report), report.index.page(0).unwrap().high_water()), (2, 11), "the group and member 11");
    assert_eq!(warned(&report, "diacraft_marker_unread"), 0, "{:?}", report.warnings);
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(7), true), (u32::MAX, Some(8), true)]);
    assert_eq!(markers_of(&first_page_shapes(&back).get(0).unwrap().children), markers_of(&first_page_shapes(&doc).get(0).unwrap().children));
    // A save into the file with no edit is no edit.
    let again = save_into(&bytes, &back);
    assert!(!again.edited, "{:?}", again.notes);
    assert_eq!(again.bytes, bytes);
}

#[test]
fn v155_a_save_into_the_file_with_an_edit_keeps_the_markers() {
    let bytes = written(&two_markers());
    let (mut doc, _) = read_back(&bytes);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let g = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let m = Arc::make_mut(g.children.get_mut(0).unwrap());
    m.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("edited"))], ..Text::default() }));
    let made = save_into(&bytes, &doc);
    assert!(made.edited);
    let (back, report) = read_back(&made.bytes);
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(7), true), (u32::MAX, Some(8), true)]);
    assert_eq!(elements(&report), 2);
}

#[test]
fn v157_a_marker_between_members_says_how_many_come_before_it() {
    let doc = drawing_of(instance(vec![part_of(11, 6, 1.0), marker(7), part_of(12, 8, 7.0)]));
    let bytes = written(&doc);
    let text = docfile(&bytes);
    assert_eq!(marker_elements(&text, 1), 1, "{text}");
    let (back, report) = read_back(&bytes);
    assert_eq!(elements(&report), 3, "the group and members 11 and 12");
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(7), true), (12, Some(8), false)]);
}

/// Markers before the first member (`at` 0) and after the last keep their order.
#[test]
fn v157_markers_at_the_ends_of_the_group_keep_their_places() {
    let doc = drawing_of(instance(vec![marker(4), marker(5), part_of(11, 6, 1.0), marker(7)]));
    let bytes = written(&doc);
    let text = docfile(&bytes);
    assert_eq!((marker_elements(&text, 0), marker_elements(&text, 1)), (2, 1), "{text}");
    let (back, _) = read_back(&bytes);
    assert_eq!(members_of(&back), [(u32::MAX, Some(4), true), (u32::MAX, Some(5), true), (11, Some(6), false), (u32::MAX, Some(7), true)]);
}

/// A file with the entry `name` taken out of the package, with its row of the manifest.
fn without_entry(bytes: &[u8], name: &str) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let mut writer = ArchiveWriter::new();
    for entry in package.entries() {
        if entry.name.ends_with('/') || entry.name == name {
            continue;
        }
        let mut data = package.part(&entry.name).unwrap().to_vec();
        if entry.name == "META-INF/manifest.xml" {
            let text = String::from_utf8(data).unwrap();
            let row_start = text.find(&format!("manifest:full-path=\"{name}\"")).and_then(|at| text[..at].rfind('<')).unwrap();
            let row_end = row_start + text[row_start..].find("/>").unwrap() + 2;
            data = format!("{}{}", &text[..row_start], &text[row_end..]).into_bytes();
        }
        let method = if entry.name == "mimetype" { Method::Stored } else { Method::Deflated };
        writer.add(&entry.name, &data, method).unwrap();
    }
    writer.finish().unwrap()
}

/// What another program's edit leaves: no marker, no link to a master, and member 11 alone.
fn assert_plain_group(bytes: &[u8], what: &str) {
    let (back, _) = read_back(bytes);
    let g = first_page_shapes(&back).get(0).unwrap();
    assert_eq!(g.master, None, "{what}");
    assert!(g.children.iter().all(|c| !c.del) && g.children.len() == 1, "{what}: {:?}", members_of(&back));
}

#[test]
fn v158_another_programs_edits_keep_or_drop_the_markers_with_the_groups_identity() {
    let bytes = written(&two_markers());
    // A member added to the group by another program: both markers stay, after 11 and before the new member.
    let added = repack(&bytes, "content.xml", |text| {
        let at = text.rfind("</draw:g>").unwrap();
        let note = r#"<draw:custom-shape draw:name="Note" svg:x="3cm" svg:y="3cm" svg:width="1cm" svg:height="1cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#;
        format!("{}{note}{}", &text[..at], &text[at..])
    });
    let (back, _) = read_back(&added);
    let g = first_page_shapes(&back).get(0).unwrap();
    assert_eq!(g.master, Some(2));
    let kinds: Vec<(Option<&str>, bool)> = g.children.iter().map(|c| (c.name_u.as_deref(), c.del)).collect();
    assert_eq!(kinds, [(Some("Member11"), false), (None, true), (None, true), (Some("Note"), false)]);
    // The group renamed: the entry binds to nothing.
    let renamed = repack(&bytes, "content.xml", |text| text.replacen("draw:name=\"Group_10\"", "draw:name=\"Renamed\"", 1));
    assert_plain_group(&renamed, "renamed");
    // The document file left out of the save.
    assert_plain_group(&without_entry(&bytes, "DiaCraft/document.xml"), "no document file");
}

#[test]
fn v159_a_shape_whose_members_are_all_markers_is_one_element() {
    let mut only = instance(Vec::new());
    only.children = ShapeList::from_vec(vec![Arc::new(marker(6)), Arc::new(marker(7)), Arc::new(marker(8))]);
    let doc = drawing_of(only);
    let bytes = written(&doc);
    let content = part(&bytes, "content.xml");
    assert!(!content.contains("<draw:g ") && content.contains("diacraft:master=\"2\""), "{content}");
    let (back, report) = read_back(&bytes);
    assert_eq!(elements(&report), 1);
    let shape = first_page_shapes(&back).get(0).unwrap();
    assert_eq!(shape.master, Some(2));
    assert_eq!(markers_of(&shape.children), markers_of(&first_page_shapes(&doc).get(0).unwrap().children));
    let again = save_into(&bytes, &back);
    assert!(!again.edited, "{:?}", again.notes);
}

/// A page with rectangle 3, a marker at its top level (shape 4: a rectangle 1 by 1 inch that holds `Del`, its cells and its `Geometry`) and rectangle 5.
fn page_marker() -> Document {
    let mut doc = blank(0);
    push_shape(&mut doc, rectangle(3, "Three", (1.0, 1.0, 2.0, 2.0)));
    let mut four = rectangle(4, "Four", (4.0, 1.0, 2.54, 2.54));
    four.del = true;
    push_shape(&mut doc, four);
    push_shape(&mut doc, rectangle(5, "Five", (8.0, 1.0, 2.0, 2.0)));
    doc
}

#[test]
fn v160_a_marker_at_a_pages_top_level_rides_in_the_page_entry() {
    let doc = page_marker();
    let bytes = written(&doc);
    assert!(!part(&bytes, "content.xml").contains("Four"), "no element for shape 4");
    let text = docfile(&bytes);
    assert_eq!(marker_elements(&text, 1), 1, "{text}");
    let (back, report) = read_back(&bytes);
    assert_eq!(elements(&report), 2);
    let shapes = first_page_shapes(&back);
    assert_eq!(shapes.iter().map(|s| s.del).collect::<Vec<_>>(), [false, true, false]);
    assert_eq!(shapes.get(1).unwrap(), first_page_shapes(&doc).get(1).unwrap(), "shape 4 whole");
    let again = save_into(&bytes, &back);
    assert!(!again.edited, "{:?}", again.notes);
    assert_eq!(again.bytes, bytes);
}

/// Reads the file with its document file changed.
fn with_docfile(change: impl FnOnce(String) -> String) -> (Document, ReadReport) {
    read_back(&repack(&written(&two_markers()), "DiaCraft/document.xml", change))
}

#[test]
fn v161_a_marker_the_reader_refuses_is_left_out_and_adds_no_shape() {
    // A marker whose shape has no `del`.
    let (back, report) = with_docfile(|t| t.replacen(" del=\"1\"", "", 1));
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(8), true)]);
    assert_eq!(warned(&report, "diacraft_marker_unread"), 1, "{:?}", report.warnings);
    // An `at` that is no number.
    let (back, report) = with_docfile(|t| t.replacen("<diacraft:marker at=\"1\">", "<diacraft:marker at=\"one\">", 1));
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(8), true)]);
    assert_eq!(warned(&report, "diacraft_marker_unread"), 1, "{:?}", report.warnings);
    // An `at` past the members.
    let (back, report) = with_docfile(|t| t.replacen("<diacraft:marker at=\"1\">", "<diacraft:marker at=\"9\">", 1));
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(7), true), (u32::MAX, Some(8), true)]);
    assert_eq!(warned(&report, "diacraft_marker_unread"), 0, "{:?}", report.warnings);
    // A marker the codec refuses (its child is no shape), and one with no child.
    let (back, report) = with_docfile(|t| {
        let at = t.find("<diacraft:marker at=\"1\">").unwrap();
        format!("{}<diacraft:marker at=\"0\"><diacraft:sheet/></diacraft:marker><diacraft:marker at=\"0\"/>{}", &t[..at], &t[at..])
    });
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(7), true), (u32::MAX, Some(8), true)]);
    assert_eq!(warned(&report, "diacraft_marker_unread"), 2, "{:?}", report.warnings);
}

/// The drawing as the build before this row saved it: an element for the marker, with `diacraft:id="4294967295"` and the deleted flag in its `vsdx` shell, and no `marker` in the entry. (The file is
/// made by writing the drawing with the marker as a shape that holds a VSDX attribute, so that it has a shell, and putting the deleted flag into the shell.)
fn earlier_build() -> Vec<u8> {
    let mut old = part_of(u32::MAX, 7, 4.0);
    old.raw = diacraft_doc::RawAttrs::from_pairs([("UniqueID", "{M}")]);
    let doc = drawing_of(instance(vec![part_of(11, 6, 1.0), old, part_of(12, 8, 7.0)]));
    let bytes = written(&doc);
    repack(&bytes, "content.xml", |text| text.replacen("id=&quot;4294967295&quot;", "id=&quot;4294967295&quot; del=&quot;1&quot;", 1))
}

#[test]
fn v162_a_file_an_earlier_build_wrote_opens_and_saves_with_the_marker_once() {
    let bytes = earlier_build();
    let (mut doc, report) = read_back(&bytes);
    assert_eq!(members_of(&doc), [(11, Some(6), false), (u32::MAX, Some(7), true), (12, Some(8), false)]);
    assert_eq!(warned(&report, "diacraft_marker_unread"), 0, "{:?}", report.warnings);
    // An edit of member 11's text saved into the file.
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let g = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let m = Arc::make_mut(g.children.get_mut(0).unwrap());
    m.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("edited"))], ..Text::default() }));
    let made = save_into(&bytes, &doc);
    let (back, _) = read_back(&made.bytes);
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(7), true), (12, Some(8), false)], "once, at its place");
    // An edit that writes the document file again (a cell of the page that no attribute holds) still leaves the marker once.
    let (mut doc, _) = read_back(&bytes);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    set_page_note(Arc::make_mut(&mut page.sheet));
    let made = save_into(&bytes, &doc);
    assert!(made.edited);
    let (back, _) = read_back(&made.bytes);
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(7), true), (12, Some(8), false)], "once, at its place");
}

/// A cell of the page's sheet that no attribute of an `.odg` holds: the document file keeps it.
fn set_page_note(sheet: &mut diacraft_doc::Sheet) {
    sheet.cells.insert(diacraft_doc::CellName::new("PageNote"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("\"note\"")));
}

/// A drawing that has markers is saved again into its own file with a move of a member: the markers stay, and the box of the group is the members'.
#[test]
fn v155_a_member_moved_in_a_save_into_the_file_keeps_the_markers() {
    let bytes = written(&drawing_of(instance(vec![part_of(11, 6, 1.0), marker(7), part_of(12, 8, 7.0)])));
    let (mut doc, _) = read_back(&bytes);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let g = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let m = Arc::make_mut(g.children.get_mut(0).unwrap());
    set_num(m, "PinY", crate::drawing::cm(1.5));
    let made = save_into(&bytes, &doc);
    let (back, _) = read_back(&made.bytes);
    assert_eq!(members_of(&back), [(11, Some(6), false), (u32::MAX, Some(7), true), (12, Some(8), false)]);
}

/// A flat drawing has no document file: a save that would put a marker in it is refused in words.
#[test]
fn a_flat_drawing_refuses_a_change_that_would_make_a_marker_ride() {
    let page = r#"<draw:g draw:name="Group_1"><draw:rect svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"/><draw:rect svg:x="4cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"/></draw:g><draw:rect svg:x="8cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"/>"#;
    let bytes = Flat::of(&Drawing::a4().page(page)).bytes();
    for top in [false, true] {
        let (mut doc, report) = read_back(&bytes);
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        if top {
            page.shapes.push(Arc::new(marker(3)));
        } else {
            let g = Arc::make_mut(page.shapes.get_mut(0).unwrap());
            g.children.push(Arc::new(marker(3)));
        }
        let options = WriteOptions { form: Some(Form::Flat), ..WriteOptions::default() };
        let refused = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &options);
        assert!(matches!(refused, Err(WriteError::FlatGroup { .. } | WriteError::Unsupported(_))), "top {top}: {refused:?}");
    }
}
