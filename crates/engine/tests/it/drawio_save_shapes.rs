//! Save As draw.io's mapping of a drawing to the cells of a draw.io file (M-OUT, its vectors and the shapes
//! part of V38). The drawings are built in code (the testkit's builders, and engine commands for the round trip) and written with [`diacraft_engine::draw::save_drawio`]; the file's text is
//! held to the pieces each vector names, and read back with the draw.io reader and the engine's finish, as an opened file is.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Connect, Connects, Document, Owner, Resolver, RowKey, SectionKey, SheetRef, Value};
use diacraft_engine::draw::{DrawioOptions, DrawioSave, save_drawio, save_drawio_within, shape_corners, shown_parts_with};
use diacraft_engine::drawiofile::written::{CLASSES, Written, words};
use diacraft_mxfile::Limits;
use diacraft_mxfile::decode::{base64_forgiving, uri_decode};
use diacraft_mxfile::write_file::FileLimits;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::{blank_session, run, snapshot};

// ------------------------------------------------------------------------------------------------------------------------------------------------ the file and the readers

pub(crate) fn options() -> DrawioOptions {
    DrawioOptions { compressed: false, agent: "DiaCraft test".to_owned() }
}

/// The text of `doc` saved plain, and the answer.
pub(crate) fn save(doc: &Document) -> (String, DrawioSave) {
    let saved = save_drawio(doc, &options()).expect("the drawing is saved");
    let xml = String::from_utf8(saved.bytes.clone()).expect("a file in UTF-8");
    (xml, saved)
}

/// The drawing the reader makes of `xml`, finished as an opened file is: the library shapes it marks are made instances of their masters first (S-R50).
pub(crate) fn reopen(xml: &str) -> Document {
    let mut read = diacraft_mxfile::read(xml.as_bytes(), &Limits::default()).expect("the written file opens");
    diacraft_engine::drawiofile::swap_library_shapes(&mut read.doc, &mut read.report, u64::MAX);
    diacraft_engine::drawiofile::finish(&mut read.doc, &read.report);
    read.doc
}

/// The `diagram` elements of `xml`, whole, in order.
fn diagrams(xml: &str) -> Vec<&str> {
    xml.split("</diagram>").filter_map(|part| part.find("<diagram ").map(|at| &part[at..])).collect()
}

/// The `<mxCell …>` (or `<UserObject …>`) element of the cell `id` in `xml`: from its opening to the end of its `mxCell`.
pub(crate) fn cell<'a>(xml: &'a str, id: &str) -> &'a str {
    let key = format!(" id=\"{id}\"");
    let at = xml.find(&key).unwrap_or_else(|| panic!("no cell {id} in {xml}"));
    let start = xml[..at].rfind('<').unwrap();
    let rest = &xml[start..];
    let wrapped = rest.starts_with("<UserObject");
    let end = if wrapped {
        rest.find("</UserObject>").map(|e| e + "</UserObject>".len())
    } else {
        // A cell with no child ends at its own `/>`.
        let open_end = rest.find('>').unwrap();
        if rest[..=open_end].ends_with("/>") { Some(open_end + 1) } else { rest.find("</mxCell>").map(|e| e + "</mxCell>".len()) }
    };
    &rest[..end.unwrap_or_else(|| panic!("cell {id} does not end"))]
}

/// The value of the attribute `name` of the first element of `element`, XML references resolved.
pub(crate) fn attr(element: &str, name: &str) -> Option<String> {
    let open = element.strip_prefix('<')?;
    let mut quote = None;
    let mut end = None;
    for (at, ch) in open.char_indices() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == '>' => {
                end = Some(at);
                break;
            }
            None => {}
        }
    }
    let head = &open[..end?];
    let key = format!(" {name}=\"");
    let at = head.find(&key)? + key.len();
    let end = head[at..].find('"')? + at;
    Some(unescape(&head[at..end]))
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#xa;", "\n")
        .replace("&#xd;", "\r")
        .replace("&#x9;", "\t")
        .replace("&amp;", "&")
}

#[test]
fn attr_reads_attributes_of_the_first_element_only() {
    let wrapped = r#"<UserObject id="s1" label="Outer"><mxCell id="s1" style="html=1;" name="Inner" value="v"/></UserObject>"#;
    assert_eq!(attr(wrapped, "label").as_deref(), Some("Outer"));
    assert_eq!(attr(wrapped, "name"), None, "the mxCell's name is not the UserObject's");
    assert_eq!(attr(wrapped, "style"), None, "the mxCell's style is not the UserObject's");
    assert_eq!(attr(wrapped, "value"), None);
    let plain = r#"<mxCell id="s2" name="Only" style="ellipse;"/>"#;
    assert_eq!(attr(plain, "name").as_deref(), Some("Only"));
    assert_eq!(attr(plain, "style").as_deref(), Some("ellipse;"));
}

/// The style of cell `id`.
pub(crate) fn style_of(xml: &str, id: &str) -> String {
    let element = cell(xml, id);
    let mxcell = element.find("<mxCell").map_or(element, |at| &element[at..]);
    attr(mxcell, "style").unwrap_or_else(|| panic!("cell {id} has no style: {element}"))
}

/// The value of the style key `key` of cell `id`.
pub(crate) fn key_of(xml: &str, id: &str, key: &str) -> Option<String> {
    style_of(xml, id).split(';').find_map(|piece| piece.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v.to_owned()))
}

/// The XML of the stencil that the style of cell `id` holds: `stencil(…)` decoded as S-R14 says.
pub(crate) fn stencil_of(xml: &str, id: &str) -> String {
    let value = key_of(xml, id, "shape").unwrap_or_else(|| panic!("no shape key: {}", style_of(xml, id)));
    let text = value.strip_prefix("stencil(").and_then(|t| t.strip_suffix(')')).unwrap_or_else(|| panic!("not a stencil: {value}"));
    let packed = base64_forgiving(text).expect("the stencil is Base64");
    let held = diacraft_container::inflate::Limits { max_out: 8 << 20, ratio: None };
    let mut work = diacraft_container::Work::default();
    let bytes = diacraft_container::inflate::raw(&packed, &held, &mut work).expect("raw DEFLATE");
    uri_decode(&bytes).expect("percent-encoded")
}

/// The notes of the reader's report on `xml`, by class.
pub(crate) fn reader_classes(xml: &str) -> Vec<String> {
    let read = diacraft_mxfile::read(xml.as_bytes(), &Limits::default()).expect("the written file opens");
    read.report.warnings.iter().filter(|(_, n)| n.count > 0).map(|(class, _)| (*class).to_owned()).collect()
}

fn written_classes(written: &Written) -> Vec<(String, u64)> {
    written.notes.iter().map(|n| (n.class.clone(), n.count)).collect()
}

fn count(written: &Written, class: &str) -> u64 {
    written.notes.iter().find(|n| n.class == class).map_or(0, |n| n.count)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawings

/// A cell of the page sheet that says how large the page is and at what scale.
pub(crate) fn sized(page: PageBuilder, width: f64, height: f64) -> PageBuilder {
    page.cell("PageWidth", &width.to_string()).cell("PageHeight", &height.to_string()).cell("PageScale", "1").cell("DrawingScale", "1")
}

/// A page 8.5 by 11 in with no scale.
pub(crate) fn letter() -> PageBuilder {
    sized(PageBuilder::new(), 8.5, 11.0)
}

/// A shape `id`, `w` by `h`, its pin at (`x`, `y`) in the middle of it, filled and lined with the plain colours of the tests.
pub(crate) fn boxed(id: u32, x: f64, y: f64, w: f64, h: f64) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .cell("PinX", &x.to_string())
        .cell("PinY", &y.to_string())
        .cell("Width", &w.to_string())
        .cell("Height", &h.to_string())
        .cell("LocPinX", &(w / 2.0).to_string())
        .cell("LocPinY", &(h / 2.0).to_string())
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#FFFFFF")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.01")
}

/// A `Geometry` section `section` of `shape` with the rows `rows` of (type, X, Y, cells), in the shape's own frame.
pub(crate) fn geometry_at(mut shape: ShapeBuilder, section: u32, rows: &[(&str, &[(&str, f64)])]) -> ShapeBuilder {
    for (i, (kind, cells)) in rows.iter().enumerate() {
        let row = RowKey::Ix(u32::try_from(i).unwrap() + 1);
        shape = shape.row_type("Geometry", Some(section), row.clone(), kind);
        for (name, value) in *cells {
            shape = shape.row_cell("Geometry", Some(section), row.clone(), name, &value.to_string());
        }
    }
    shape
}

/// A `Geometry` section of straight lines through `points`: a move to the first, a line to each other.
pub(crate) fn lines(shape: ShapeBuilder, section: u32, points: &[(f64, f64)]) -> ShapeBuilder {
    let rows: Vec<(&str, Vec<(&str, f64)>)> =
        points.iter().enumerate().map(|(i, (x, y))| (if i == 0 { "MoveTo" } else { "LineTo" }, vec![("X", *x), ("Y", *y)])).collect();
    let borrowed: Vec<(&str, &[(&str, f64)])> = rows.iter().map(|(k, c)| (*k, c.as_slice())).collect();
    geometry_at(shape, section, &borrowed)
}

/// The closed box of a shape `w` by `h`, as `Geometry` section 0.
pub(crate) fn box_geometry(shape: ShapeBuilder, w: f64, h: f64) -> ShapeBuilder {
    lines(shape, 0, &[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)])
}

/// A rectangle shape with its geometry.
pub(crate) fn rect(id: u32, x: f64, y: f64, w: f64, h: f64) -> ShapeBuilder {
    box_geometry(boxed(id, x, y, w, h), w, h)
}

/// An ellipse shape that fills its box.
fn ellipse(id: u32, x: f64, y: f64, w: f64, h: f64) -> ShapeBuilder {
    geometry_at(boxed(id, x, y, w, h), 0, &[("Ellipse", &[("X", w / 2.0), ("Y", h / 2.0), ("A", w), ("B", h / 2.0), ("C", w / 2.0), ("D", h)])])
}

/// A drawing of one page (id 1) holding `page`.
pub(crate) fn one_page(page: PageBuilder) -> Document {
    DocBuilder::new().page(1, page).build()
}

pub(crate) fn flag(shape: ShapeBuilder, section: u32, name: &str) -> ShapeBuilder {
    shape.set(CellAddr::in_section("Geometry", Some(section), name), Cell::constant(Value::from_text("1")))
}

/// The number a cell of shape `id` on page `page` of `doc` holds, as the model resolves it.
fn number(doc: &Document, page: u32, id: u32, name: &str) -> f64 {
    let res = Resolver::new(doc);
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).expect("the cell");
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the vectors

/// Page size and scale.
#[test]
fn v24_page_size_and_scale() {
    let doc = one_page(letter());
    let (xml, saved) = save(&doc);
    assert!(xml.contains(r#"<mxGraphModel page="1" pageScale="1" pageWidth="850" pageHeight="1100">"#), "{xml}");
    assert_eq!(saved.pages, 1);

    let scaled = sized(PageBuilder::new(), 17.0, 22.0).cell("DrawingScale", "2").shape(rect(1, 10.0, 20.0, 2.0, 1.0));
    let doc = one_page(scaled);
    let (xml, saved) = save(&doc);
    assert!(xml.contains(r#"pageScale="2" pageWidth="850" pageHeight="1100""#), "{xml}");
    assert!(cell(&xml, "s1").contains(r#"<mxGeometry x="900" y="150" width="200" height="100" as="geometry"/>"#), "{}", cell(&xml, "s1"));
    assert_eq!(count(&saved.written, "drawio_write_scale_dropped"), 0);
    let back = reopen(&xml);
    let page = back.first_foreground_page().unwrap();
    let id = page.shapes.iter().next().unwrap().id;
    let sheet = SheetRef::Page(page.id);
    let res = Resolver::new(&back);
    let on_page = |name: &str| {
        res.resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap()
    };
    assert!(near(on_page("PageWidth"), 17.0) && near(on_page("PageScale"), 1.0) && near(on_page("DrawingScale"), 2.0));
    assert!(near(number(&back, page.id, id, "PinX"), 10.0) && near(number(&back, page.id, id, "PinY"), 20.0));

    let broken = sized(PageBuilder::new(), 8.5, 11.0).cell("DrawingScale", "0");
    let (xml, saved) = save(&one_page(broken));
    assert!(xml.contains(r#"pageScale="1""#), "{xml}");
    assert_eq!(count(&saved.written, "drawio_write_scale_dropped"), 1);
}

/// The colour page: the page "Background colour" with one rectangle, as the reader makes it.
fn colour_page(line_pattern: &str) -> PageBuilder {
    letter().name("Background colour").background().shape(
        box_geometry(boxed(1, 4.25, 5.5, 8.5, 11.0), 8.5, 11.0)
            .cell("FillForegnd", "#FFCC00")
            .cell("LinePattern", line_pattern)
            .cell("LockSelect", "1"),
    )
}

pub(crate) fn v25_doc(line_pattern: &str) -> Document {
    DocBuilder::new()
        .page(0, letter().name("A").back_page(4))
        .page(1, letter().name("B").back_page(4))
        .page(2, letter().name("C").back_page(3))
        .page(3, letter().name("D").background().shape(ellipse(1, 2.0, 2.0, 1.0, 1.0)))
        .page(4, colour_page(line_pattern))
        .build()
}

/// Background pages and the colour page.
#[test]
fn v25_background_pages_and_the_colour_page() {
    let (xml, saved) = save(&v25_doc("0"));
    let pages = diagrams(&xml);
    assert_eq!(pages.len(), 4, "{xml}");
    assert_eq!(saved.pages, 4);
    for (page, id) in pages.iter().zip(["p0", "p1", "p2", "p3"]) {
        assert!(page.contains(&format!("<diagram id=\"{id}\"")), "{page}");
    }
    assert!(!xml.contains(r#"id="p4""#), "{xml}");
    for page in &pages[..2] {
        assert!(page.contains(r##"background="#FFCC00""##), "{page}");
        assert!(!page.contains("backgroundImage"), "{page}");
    }
    assert!(
        pages[2].contains(r#"backgroundImage="{&quot;src&quot;:&quot;data:page/id,p3&quot;,&quot;width&quot;:850,&quot;height&quot;:1100}""#),
        "{}",
        pages[2]
    );
    // Read back: the drawing again.
    let back = reopen(&xml);
    assert_eq!(back.pages.len(), 5);
    let colour = back.pages.iter().find(|p| &*p.name == "Background colour").expect("the colour page");
    assert!(colour.background);
    let names = |name: &str| back.pages.iter().find(|p| &*p.name == name).expect("page");
    assert_eq!(names("A").back_page, Some(colour.id));
    assert_eq!(names("B").back_page, Some(colour.id));
    assert_eq!(names("C").back_page, Some(names("D").id));

    // A rectangle with a line is not the colour page: it is written as a page.
    let (xml, saved) = save(&v25_doc("1"));
    let pages = diagrams(&xml);
    assert_eq!(pages.len(), 5, "{xml}");
    assert_eq!(saved.pages, 5);
    for page in &pages[..2] {
        assert!(page.contains("backgroundImage=\"{&quot;src&quot;:&quot;data:page/id,p4&quot;"), "{page}");
        assert!(!page.contains(r##"background="#"##), "{page}");
    }
}

/// Layers.
#[test]
fn v26_layers() {
    let layer = |page: PageBuilder, ix: u32, name: &str, visible: &str| {
        page.row_cell("Layer", None, RowKey::Ix(ix), "Name", name)
            .row_cell("Layer", None, RowKey::Ix(ix), "Visible", visible)
            .row_cell("Layer", None, RowKey::Ix(ix), "Print", "1")
            .row_cell("Layer", None, RowKey::Ix(ix), "Active", "0")
            .row_cell("Layer", None, RowKey::Ix(ix), "Lock", "0")
            .row_cell("Layer", None, RowKey::Ix(ix), "Snap", "1")
            .row_cell("Layer", None, RowKey::Ix(ix), "Glue", "1")
            .row_cell("Layer", None, RowKey::Ix(ix), "Color", "255")
            .row_cell("Layer", None, RowKey::Ix(ix), "ColorTrans", "0")
    };
    let page = layer(layer(letter(), 0, "Base", "1"), 1, "Notes", "0")
        .shape(rect(2, 2.0, 5.0, 1.0, 1.0).cell("LayerMember", "1;0"))
        .shape(rect(3, 2.2, 5.0, 1.0, 1.0))
        .shape(rect(1, 6.0, 2.0, 1.0, 1.0).cell("LayerMember", "0"));
    let (xml, saved) = save(&one_page(page));
    let layers =
        xml.find(r#"<mxCell id="1" parent="0"/><mxCell id="L2" value="Base" parent="0"/><mxCell id="L3" value="Notes" parent="0" visible="0"/>"#);
    assert!(layers.is_some(), "{xml}");
    let at = |id: &str| xml.find(&format!("<mxCell id=\"{id}\"")).unwrap_or_else(|| panic!("{id}: {xml}"));
    assert!(at("s3") < at("s2") && at("s2") < at("s1"), "{xml}");
    assert!(cell(&xml, "s3").contains(r#"parent="1""#), "{}", cell(&xml, "s3"));
    for id in ["s2", "s1"] {
        assert!(cell(&xml, id).contains(r#"parent="L2""#), "{}", cell(&xml, id));
    }
    assert_eq!(count(&saved.written, "drawio_write_layer_merged"), 1);
    assert_eq!(count(&saved.written, "drawio_write_order_changed"), 1);
    assert_eq!(count(&saved.written, "drawio_write_layer_settings"), 0);
    let back = reopen(&xml);
    let page = back.first_foreground_page().unwrap();
    let res = Resolver::new(&back);
    let names: Vec<String> = res
        .effective_rows(&SheetRef::Page(page.id), &SectionKey::new("Layer", None))
        .unwrap()
        .iter()
        .filter_map(|row| {
            row.cells.iter().find(|(n, _)| n.as_str() == "Name").and_then(|(_, r)| r.value.cell?.value.as_ref()).map(|v| v.text().to_owned())
        })
        .collect();
    assert_eq!(names, ["Layer 1", "Base", "Notes"]);
}

/// Turns and flips through a group.
#[test]
fn v27_turns_and_flips() {
    let shape = rect(1, 3.0, 8.0, 2.0, 1.0).cell("Angle", &30f64.to_radians().to_string());
    let (xml, _) = save(&one_page(letter().shape(shape)));
    assert!(cell(&xml, "s1").contains(r#"<mxGeometry x="200" y="250" width="200" height="100" as="geometry"/>"#), "{}", cell(&xml, "s1"));
    assert_eq!(key_of(&xml, "s1", "rotation").as_deref(), Some("330"));
    assert_eq!(key_of(&xml, "s1", "flipH"), None);

    let flipped = rect(1, 3.0, 8.0, 2.0, 1.0).cell("Angle", &30f64.to_radians().to_string()).cell("FlipX", "1");
    let (xml, _) = save(&one_page(letter().shape(flipped)));
    assert_eq!(key_of(&xml, "s1", "flipH").as_deref(), Some("1"));
    assert_eq!(key_of(&xml, "s1", "rotation").as_deref(), Some("330"), "{}", style_of(&xml, "s1"));

    let member = rect(2, 1.5, 1.0, 1.0, 0.5);
    let group = boxed(1, 5.0, 5.0, 2.0, 2.0).group().cell("Angle", &90f64.to_radians().to_string()).child(member);
    let doc = one_page(letter().shape(group));
    let (xml, _) = save(&doc);
    assert!(cell(&xml, "s1").contains(r#"<mxGeometry x="400" y="500" width="200" height="200" as="geometry"/>"#), "{}", cell(&xml, "s1"));
    assert_eq!(key_of(&xml, "s1", "rotation").as_deref(), Some("270"));
    assert!(cell(&xml, "s2").contains(r#"parent="s1""#), "{}", cell(&xml, "s2"));
    assert!(cell(&xml, "s2").contains(r#"<mxGeometry x="50" y="25" width="100" height="50" as="geometry"/>"#), "{}", cell(&xml, "s2"));
    assert_eq!(key_of(&xml, "s2", "rotation").as_deref(), Some("270"));
    // Read back: the member where DiaCraft draws it, (5, 5.5) in.
    let back = reopen(&xml);
    let page = back.first_foreground_page().unwrap();
    let group = page.shapes.iter().next().unwrap();
    let member = group.children.iter().next().unwrap().id;
    let corners = shape_corners(&back, page.id, member).expect("the member");
    let x = corners.iter().map(|c| c.0).sum::<f64>() / 4.0;
    let y = corners.iter().map(|c| c.1).sum::<f64>() / 4.0;
    assert!(near(x, 5.0) && near(y, 5.5), "({x}, {y})");
}

/// A shape of 1 by 1 in with one filled and lined section of the house outline of V28.
fn house(id: u32) -> ShapeBuilder {
    lines(boxed(id, 2.0, 2.0, 1.0, 1.0), 0, &[(0.5, 1.0), (1.0, 0.6), (1.0, 0.0), (0.0, 0.0), (0.0, 0.6), (0.5, 1.0)])
}

const HOUSE_STENCIL: &str = r#"<shape name="DiaCraft" w="100" h="100" aspect="variable" strokewidth="inherit"><background><path><move x="50" y="0"/><line x="100" y="40"/><line x="100" y="100"/><line x="0" y="100"/><line x="0" y="40"/><close/></path></background><foreground><fillstroke/></foreground></shape>"#;

/// Named outlines and inline stencils.
#[test]
fn v28_named_outlines_and_stencils() {
    let rounded = rect(3, 6.0, 5.0, 1.0, 1.0).cell("Rounding", "0.1");
    let page = letter().shape(rect(1, 1.0, 5.0, 1.0, 1.0)).shape(ellipse(2, 3.0, 5.0, 1.0, 1.0)).shape(rounded).shape(house(4));
    let (xml, saved) = save(&one_page(page));
    assert!(style_of(&xml, "s1").starts_with("rounded=0;"), "{}", style_of(&xml, "s1"));
    assert!(style_of(&xml, "s2").starts_with("ellipse;"), "{}", style_of(&xml, "s2"));
    assert!(style_of(&xml, "s3").starts_with("rounded=1;absoluteArcSize=1;arcSize=20;"), "{}", style_of(&xml, "s3"));
    assert_eq!(stencil_of(&xml, "s4"), HOUSE_STENCIL);
    assert_eq!(count(&saved.written, "drawio_write_outline_as_box"), 0);

    // A second section of one line with no fill.
    let second = flag(lines(house(1), 1, &[(0.0, 0.5), (1.0, 0.5)]), 1, "NoFill");
    let (xml, _) = save(&one_page(letter().shape(second)));
    let stencil = stencil_of(&xml, "s1");
    let tail = r#"<fillstroke/><path><move x="0" y="50"/><line x="100" y="50"/></path><stroke/></foreground></shape>"#;
    assert!(stencil.ends_with(tail), "{stencil}");
    // Read back (M-STENCIL): needs the `background` figure.
}

/// A stand-in goes back to its draw.io library shape.
#[test]
fn v29_a_stand_in_goes_back_to_its_library_name() {
    let cells = r#"<mxCell id="2" value="" style="shape=mxgraph.aws4.gear;resIcon=mxgraph.aws4.bedrock;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="100" height="100" as="geometry"/></mxCell>"#;
    let source = diacraft_testkit::mxfile::mxfile(&[diacraft_testkit::mxfile::plain_page("Page-1", cells)]);
    let doc = reopen(&source);
    let (xml, saved) = save(&doc);
    let id = doc.first_foreground_page().unwrap().shapes.iter().next().unwrap().id;
    let cell_id = format!("s{id}");
    assert_eq!(key_of(&xml, &cell_id, "shape").as_deref(), Some("mxgraph.aws4.gear"));
    assert_eq!(key_of(&xml, &cell_id, "resIcon").as_deref(), Some("mxgraph.aws4.bedrock"));
    assert!(!style_of(&xml, &cell_id).contains("stencil("), "{}", style_of(&xml, &cell_id));
    assert_eq!(count(&saved.written, "drawio_write_outline_as_box"), 0);

    // Resized first, the same.
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc.clone();
        Ok(())
    })
    .unwrap();
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    run(&mut s, "shape.resize", json!({"id": id, "page": page, "width": 2.0, "height": 1.5, "x": 1.0, "y": 5.0}));
    let (xml, _) = save(s.document().unwrap());
    assert_eq!(key_of(&xml, &cell_id, "shape").as_deref(), Some("mxgraph.aws4.gear"), "{}", style_of(&xml, &cell_id));

    // Its outline changed: a stencil, and no library name.
    let added = run(&mut s, "sheet.add_row", json!({"id": id, "page": page, "section": "Geometry1", "type": "LineTo"}));
    let row = added["row"].as_u64().expect("the row's number");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": format!("Geometry1.X{row}"), "formula": "Width*0.5"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": format!("Geometry1.Y{row}"), "formula": "Height*0.5"}));
    let (xml, _) = save(s.document().unwrap());
    assert!(style_of(&xml, &cell_id).contains("shape=stencil("), "{}", style_of(&xml, &cell_id));
    assert!(!style_of(&xml, &cell_id).contains("mxgraph"), "{}", style_of(&xml, &cell_id));
}

/// The stand-in's icon key: the key the reader kept (`drawio_icon_key`), and for a drawing read before that row existed one by the shape's name.
#[test]
fn v29_the_icon_key_is_the_one_the_reader_kept_or_one_the_name_gives() {
    let stand_in = |name: &str, icon: &str, key: Option<&str>| {
        let mut shape = rect(1, 1.0, 1.0, 1.0, 1.0).row_cell("User", None, RowKey::name("drawio_shape"), "Value", name).row_cell(
            "User",
            None,
            RowKey::name("drawio_icon"),
            "Value",
            icon,
        );
        if let Some(key) = key {
            shape = shape.row_cell("User", None, RowKey::name("drawio_icon_key"), "Value", key);
        }
        save(&one_page(letter().shape(shape))).0
    };
    let held = stand_in("mxgraph.aws4.resourceIcon", "mxgraph.aws4.lambda", Some("grIcon"));
    assert_eq!(key_of(&held, "s1", "grIcon").as_deref(), Some("mxgraph.aws4.lambda"), "the row wins over the name");
    for (name, key) in [("mxgraph.aws4.lambda_function", "resIcon"), ("mxgraph.aws4.productIcon", "prIcon"), ("mxgraph.aws4.group", "grIcon")] {
        let xml = stand_in(name, "mxgraph.aws4.x", None);
        assert_eq!(key_of(&xml, "s1", "shape").as_deref(), Some(name), "{xml}");
        assert_eq!(key_of(&xml, "s1", key).as_deref(), Some("mxgraph.aws4.x"), "{xml}");
    }
}

/// Connection points.
#[test]
fn v30_connection_points() {
    let with = |id: u32, x: f64, rows: &[(f64, f64)]| {
        let mut shape = rect(id, x, 5.0, 1.0, 1.0);
        for (ix, (px, py)) in rows.iter().enumerate() {
            let row = RowKey::Ix(u32::try_from(ix).unwrap());
            shape = shape.row_cell("Connection", None, row.clone(), "X", &px.to_string()).row_cell("Connection", None, row, "Y", &py.to_string());
        }
        shape
    };
    let page = letter()
        .shape(with(1, 1.0, &[(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)]))
        .shape(with(2, 3.0, &[(1.0 / 3.0, 2.0 / 3.0)]))
        .shape(with(3, 5.0, &[]));
    let (xml, _) = save(&one_page(page));
    assert_eq!(key_of(&xml, "s1", "points").as_deref(), Some("[[0.5,0],[0,0.5],[0.5,1],[1,0.5]]"));
    assert_eq!(key_of(&xml, "s2", "points").as_deref(), Some("[[0.3333,0.3333]]"));
    assert_eq!(key_of(&xml, "s3", "points").as_deref(), Some("[]"));
    let back = reopen(&xml);
    let page = back.first_foreground_page().unwrap();
    let res = Resolver::new(&back);
    let points = |id: u32| -> Vec<(f64, f64)> {
        let at = back.find_shape(Owner::Page(page.id), id).unwrap();
        let sheet = SheetRef::Shape(at);
        let Some(rows) = res.effective_rows(&sheet, &SectionKey::new("Connection", None)) else { return Vec::new() };
        rows.iter()
            .map(|row| {
                let at = |name: &str| {
                    row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap()
                };
                (at("X"), at("Y"))
            })
            .collect()
    };
    let ids: Vec<u32> = page.shapes.iter().map(|s| s.id).collect();
    let first = points(ids[0]);
    assert_eq!(first.len(), 4);
    for ((x, y), (wx, wy)) in first.iter().zip([(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)]) {
        assert!((x - wx).abs() < 1e-3 && (y - wy).abs() < 1e-3, "({x}, {y})");
    }
    assert_eq!(points(ids[2]).len(), 0);
}

/// A gradient of two stops at `angle` degrees.
fn gradient(shape: ShapeBuilder, dir: &str, angle: f64) -> ShapeBuilder {
    shape
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientDir", dir)
        .cell("FillGradientAngle", &angle.to_radians().to_string())
        .row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopColor", "#FFFFFF")
        .row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopPosition", "0")
        .row_cell("FillGradient", None, RowKey::Ix(1), "GradientStopColor", "#000000")
        .row_cell("FillGradient", None, RowKey::Ix(1), "GradientStopPosition", "1")
}

/// Fill, line and shadow.
#[test]
fn v31_fill_line_and_shadow() {
    let page = letter()
        .shape(rect(1, 1.0, 9.0, 1.0, 1.0).cell("FillForegnd", "#336699").cell("FillForegndTrans", "0.25"))
        .shape(rect(2, 3.0, 9.0, 1.0, 1.0).cell("FillForegnd", "#336699").cell("FillPattern", "2"))
        .shape(gradient(rect(3, 5.0, 9.0, 1.0, 1.0), "0", 90.0))
        .shape(gradient(rect(4, 7.0, 9.0, 1.0, 1.0), "1", 90.0))
        .shape(rect(5, 1.0, 7.0, 1.0, 1.0).cell("LinePattern", "0"))
        .shape(rect(6, 3.0, 7.0, 1.0, 1.0).cell("LinePattern", "2").cell("LineWeight", "0.02"))
        .shape(rect(7, 5.0, 7.0, 1.0, 1.0).cell("LinePattern", "9"))
        .shape(rect(8, 7.0, 7.0, 1.0, 1.0).cell("ShdwPattern", "1"));
    let doc = one_page(page);
    keep_for_tester(&mut session_of(doc.clone()), "v31-fill-line-shadow");
    let (xml, saved) = save(&doc);
    assert_eq!(key_of(&xml, "s1", "fillColor").as_deref(), Some("#336699"));
    assert_eq!(key_of(&xml, "s1", "fillOpacity").as_deref(), Some("75"));
    assert_eq!(key_of(&xml, "s2", "fillColor").as_deref(), Some("#336699"));
    assert_eq!(key_of(&xml, "s2", "gradientColor"), None);
    for id in ["s3", "s4"] {
        let style = style_of(&xml, id);
        assert!(style.contains("fillColor=#FFFFFF;gradientColor=#000000;gradientDirection=south;"), "{style}");
    }
    assert_eq!(key_of(&xml, "s5", "strokeColor").as_deref(), Some("none"));
    let dashed = style_of(&xml, "s6");
    assert!(dashed.contains("strokeColor=#000000;strokeWidth=2;dashed=1;dashPattern=7 5;"), "{dashed}");
    assert_eq!(key_of(&xml, "s7", "dashPattern").as_deref(), Some("3 3"));
    assert_eq!(key_of(&xml, "s8", "shadow").as_deref(), Some("1"));
    assert_eq!(count(&saved.written, "drawio_write_fill_pattern"), 1);
    assert_eq!(count(&saved.written, "drawio_write_gradient_approximated"), 1);
    assert_eq!(count(&saved.written, "drawio_write_shadow_approximated"), 1);
    let back = reopen(&xml);
    let page = back.first_foreground_page().unwrap();
    let ids: Vec<u32> = page.shapes.iter().map(|s| s.id).collect();
    assert!(near(number(&back, page.id, ids[5], "LinePattern"), 2.0));
    assert!(near(number(&back, page.id, ids[6], "LinePattern"), 9.0));
}

/// The two shapes and the connector between them, routed at right angles, glued from the first's right connection point to the second as a whole.
fn v34_doc() -> Document {
    // S: x 0 to 100, y 0 to 50 px; T: x 300 to 400, y 200 to 250 px on a page 11 in high.
    let s = rect(1, 0.5, 11.0 - 0.25, 1.0, 0.5).row_cell("Connection", None, RowKey::Ix(0), "X", "1").row_cell(
        "Connection",
        None,
        RowKey::Ix(0),
        "Y",
        "0.25",
    );
    let t = rect(2, 3.5, 11.0 - 2.25, 1.0, 0.5);
    // The connector's path on the page: (1, 10.75), (2, 10.75), (2, 8.75), (3, 8.75), in a frame of its own with its pin at the middle of the box of its ends.
    let (bx, by, ex, ey) = (1.0, 10.75, 3.0, 8.75);
    let connector = ShapeBuilder::new(3)
        .cell("BeginX", &bx.to_string())
        .cell("BeginY", &by.to_string())
        .cell("EndX", &ex.to_string())
        .cell("EndY", &ey.to_string())
        .cell("Width", "2")
        .cell("Height", "-2")
        .cell("PinX", "2")
        .cell("PinY", "9.75")
        .cell("LocPinX", "1")
        .cell("LocPinY", "-1")
        .cell("ObjType", "2")
        .cell("EndArrow", "5")
        .cell("BeginArrow", "0")
        .cell("EndArrowSize", "1")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.01")
        .cell("ShapeRouteStyle", "1")
        .row_cell("User", None, RowKey::name("DiaCraftRoute"), "Value", "1")
        .cell("TxtPinX", "1.1")
        .cell("TxtPinY", "-1")
        .cell("TxtLocPinX", "0.5")
        .cell("TxtLocPinY", "0.1")
        .cell("TxtWidth", "1")
        .cell("TxtHeight", "0.2")
        .text("link");
    let connector = flag(lines(connector, 0, &[(0.0, 0.0), (1.0, 0.0), (1.0, -2.0), (2.0, -2.0)]), 0, "NoFill");
    let mut doc = one_page(letter().shape(s).shape(t).shape(connector));
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.connects = Connects::from_vec(vec![
        Connect {
            from_sheet: 3,
            from_cell: Some("BeginX".into()),
            from_part: Some(9),
            to_sheet: 1,
            to_cell: Some("Connections.X1".into()),
            to_part: Some(100),
            ..Connect::default()
        },
        Connect {
            from_sheet: 3,
            from_cell: Some("EndX".into()),
            from_part: Some(12),
            to_sheet: 2,
            to_cell: Some("PinX".into()),
            to_part: Some(3),
            ..Connect::default()
        },
    ]);
    doc
}

/// A connector's glue, route, line ends and label.
#[test]
fn v34_a_connector() {
    let (xml, saved) = save(&v34_doc());
    let element = cell(&xml, "s3");
    let style = style_of(&xml, "s3");
    for piece in
        ["edgeStyle=orthogonalEdgeStyle;rounded=0;", "startArrow=none;", "endArrow=classic;", "exitX=1;exitY=0.5;exitDx=0;exitDy=0;exitPerimeter=0;"]
    {
        assert!(style.contains(piece), "{piece} in {style}");
    }
    // The end that floats on T, on a route at right angles, is saved at its place on T's left side.
    assert!(style.contains("entryX=0;entryY=0.5;entryDx=0;entryDy=0;entryPerimeter=0;"), "{style}");
    assert!(element.contains(r#"edge="1" parent="1" source="s1" target="s2""#), "{element}");
    let geometry = r#"<mxGeometry x="0" y="10" relative="1" as="geometry"><mxPoint x="100" y="25" as="sourcePoint"/><mxPoint x="300" y="225" as="targetPoint"/><Array as="points"><mxPoint x="200" y="25"/><mxPoint x="200" y="225"/></Array></mxGeometry>"#;
    assert!(element.contains(geometry), "{element}");
    assert_eq!(attr(element, "value").as_deref(), Some("link"));
    assert_eq!(count(&saved.written, "drawio_write_glue_dropped"), 0);
    let back = reopen(&xml);
    let page = back.first_foreground_page().unwrap();
    let connector = page.shapes.iter().find(|s| page.connects.iter().any(|c| c.from_sheet == s.id)).expect("the connector").id;
    let glued: Vec<(Option<u32>, u32)> = page.connects.iter().filter(|c| c.from_sheet == connector).map(|c| (c.to_part, c.to_sheet)).collect();
    assert_eq!(glued.len(), 2);
    // Both ends are glued to a point: the end that floated on T was saved at its place, and reads back glued to a point of T (M-OUT-REREAD).
    assert!(glued.iter().all(|(part, _)| part.is_some_and(|p| p >= 100)), "{glued:?}");
    assert_ne!(glued[0].1, glued[1].1, "to two shapes: {glued:?}");
}

/// A one-dimensional shape that is no edge.
#[test]
fn v35_an_unglued_arc_is_a_stencil_and_a_line_an_edge() {
    let one_d = |id: u32, y: f64| {
        ShapeBuilder::new(id)
            .cell("BeginX", "1")
            .cell("BeginY", &y.to_string())
            .cell("EndX", "3")
            .cell("EndY", &y.to_string())
            .cell("Width", "2")
            .cell("Height", "0")
            .cell("PinX", "2")
            .cell("PinY", &y.to_string())
            .cell("LocPinX", "1")
            .cell("LocPinY", "0")
            .cell("ObjType", "2")
            .cell("LinePattern", "1")
            .cell("LineColor", "#000000")
            .cell("LineWeight", "0.01")
    };
    let arc = geometry_at(one_d(1, 5.0), 0, &[("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("ArcTo", &[("X", 2.0), ("Y", 0.0), ("A", 0.5)])]);
    let arc = flag(arc, 0, "NoFill");
    let line = flag(lines(one_d(2, 3.0), 0, &[(0.0, 0.0), (2.0, 0.0)]), 0, "NoFill");
    let (xml, _) = save(&one_page(letter().shape(arc).shape(line)));
    let element = cell(&xml, "s1");
    assert!(element.contains(r#"vertex="1""#) && !element.contains(r#"edge="1""#), "{element}");
    // The box of the path: from the ends to the bow, which stands to the right of the way of travel (below, along +x), 200 by 50 px from the ends at y 600.
    assert!(element.contains(r#"<mxGeometry x="100" y="600" width="200" height="50" as="geometry"/>"#), "{element}");
    let stencil = stencil_of(&xml, "s1");
    assert_eq!(stencil.matches("<arc ").count(), 1, "{stencil}");
    let element = cell(&xml, "s2");
    assert!(element.contains(r#"edge="1""#), "{element}");
    assert!(!element.contains("source=\"") && !element.contains("target=\""), "{element}");
}

/// The summary and its words.
#[test]
fn v37_the_summary_and_its_words() {
    let first =
        letter().name("Plan").shape(rect(1, 2.0, 5.0, 1.0, 1.0).cell("FillPattern", "2")).shape(rect(2, 4.0, 5.0, 1.0, 1.0).cell("FillPattern", "3"));
    let mut s = blank_session();
    let built = DocBuilder::new().page(1, first).page(2, letter().name("Detail")).build();
    s.edit("build", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    run(&mut s, "comment.add", json!({"id": 1, "page": 1, "text": "check this"}));
    keep_for_tester(&mut s, "v37-summary");
    let (_, saved) = save(s.document().unwrap());
    let mut written = saved.written.clone();
    written.name = "plan.drawio".to_owned();
    let value = written.to_json();
    assert_eq!(value["name"], json!("plan.drawio"));
    assert_eq!(value["pages"], json!(2));
    let notes: Vec<(String, u64)> =
        value["notes"].as_array().unwrap().iter().map(|n| (n["class"].as_str().unwrap().to_owned(), n["count"].as_u64().unwrap())).collect();
    assert_eq!(notes, [("drawio_write_fill_pattern".to_owned(), 2), ("drawio_write_comment_dropped".to_owned(), 1)]);
    assert!(value["notes"][0]["cases"].as_array().is_some_and(|c| !c.is_empty() && c.len() <= 5), "{value}");
    assert_eq!(
        words(&Written::from_json(&value).unwrap()),
        [
            "\u{201c}plan.drawio\u{201d} keeps how its 2 pages look. Formulas, master shapes and other ShapeSheet data are not in it.",
            "2 shapes with a fill pattern were saved with a solid fill.",
            "1 comment was not saved.",
        ]
    );
    // A class the table lacks is said, not dropped.
    let future: Json = json!({"name": "plan.drawio", "pages": 1, "notes": [{"class": "drawio_write_future", "count": 3, "cases": []}]});
    assert_eq!(
        words(&Written::from_json(&future).unwrap()),
        [
            "\u{201c}plan.drawio\u{201d} keeps how its page looks. Formulas, master shapes and other ShapeSheet data are not in it.",
            "3 things of the kind \u{201c}drawio_write_future\u{201d} could not be saved as they are.",
        ]
    );
}

/// Every class of M-OUT-WARN's table, in the table's order, has its sentence for one and for many, and every class the mapping counts is one of them.
#[test]
fn every_class_the_mapping_counts_has_its_sentence() {
    let table = [
        "drawio_write_outline_as_box",
        "drawio_write_route_cut",
        "drawio_write_points_dropped",
        "drawio_write_picture_dropped",
        "drawio_write_object_as_picture",
        "drawio_write_fill_pattern",
        "drawio_write_gradient_approximated",
        "drawio_write_shadow_approximated",
        "drawio_write_effect_dropped",
        "drawio_write_text_moved",
        "drawio_write_text_format_dropped",
        "drawio_write_field_as_text",
        "drawio_write_data_as_text",
        "drawio_write_link_dropped",
        "drawio_write_glue_dropped",
        "drawio_write_line_end_approximated",
        "drawio_write_layer_merged",
        "drawio_write_layer_settings",
        "drawio_write_order_changed",
        "drawio_write_lock_dropped",
        "drawio_write_container_flattened",
        "drawio_write_group_as_line",
        "drawio_write_behaviour_dropped",
        "drawio_write_comment_dropped",
        "drawio_write_scale_dropped",
        "drawio_write_macros_left_out",
    ];
    let have: Vec<&str> = CLASSES.iter().map(|(class, _, _)| *class).collect();
    assert_eq!(have, table);
    for (class, one, many) in CLASSES {
        assert!(!one.is_empty() && !many.is_empty(), "{class}");
        assert!(!one.contains("draw.io") && !many.contains("draw.io"), "{class}: no sentence names the format");
    }
    // The sources of the mapping name no class that is not in the table.
    let sources = [
        include_str!("../../src/draw/diagram_copy.rs"),
        include_str!("../../src/draw/diagram_copy/save.rs"),
        include_str!("../../src/draw/diagram_copy/pages.rs"),
        include_str!("../../src/draw/diagram_copy/layers.rs"),
        include_str!("../../src/draw/diagram_copy/shape.rs"),
        include_str!("../../src/draw/diagram_copy/outline.rs"),
        include_str!("../../src/draw/diagram_copy/edge.rs"),
        include_str!("../../src/draw/diagram_copy/picture.rs"),
        include_str!("../../src/draw/diagram_copy/text.rs"),
        include_str!("../../src/draw/diagram_copy/data.rs"),
    ];
    let mut found = 0;
    for source in sources {
        for (at, _) in source.match_indices("\"drawio_write_") {
            let rest = &source[at + 1..];
            let word = &rest[..rest.find('"').unwrap()];
            assert!(have.contains(&word), "{word} has no sentence");
            found += 1;
        }
    }
    assert!(found > 10, "the sources are read: {found}");
}

/// A writer's refusal comes back in its words and nothing is written (W-R12); a stencil is refused.
#[test]
fn a_page_past_the_cell_cap_is_refused_in_words_and_a_stencil_is_refused() {
    let doc = one_page(letter().shape(rect(1, 1.0, 1.0, 1.0, 1.0)).shape(rect(2, 3.0, 1.0, 1.0, 1.0)).shape(rect(3, 5.0, 1.0, 1.0, 1.0)));
    let limits = FileLimits { max_cells_per_page: 4, ..FileLimits::default() };
    let refused = save_drawio_within(&doc, &options(), &limits).unwrap_err();
    assert!(!refused.bad_params, "{}", refused.message);
    assert!(refused.message.contains("Page-1"), "{}", refused.message);
    // A stencil: masters and no page.
    let stencil = DocBuilder::new().master(1, MasterBuilder::new().name("Thing").shape(rect(1, 1.0, 1.0, 1.0, 1.0))).build();
    let words = save_drawio(&stencil, &options()).unwrap_err();
    assert!(!words.bad_params);
    assert!(words.message.contains("a stencil is not saved as a draw.io diagram"), "{}", words.message);
}

/// The drawing is never changed.
#[test]
fn saving_changes_nothing() {
    let mut s = blank_session();
    let built = v34_doc();
    s.edit("build", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    let before = snapshot(&s);
    let (first, _) = save(s.document().unwrap());
    let (second, _) = save(s.document().unwrap());
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(first, second, "the same drawing gives the same bytes (W-R13)");
}

/// A compressed save says so and holds the same drawing.
#[test]
fn compressed_by_choice() {
    let doc = one_page(letter().shape(rect(1, 1.0, 1.0, 1.0, 1.0)));
    let saved = save_drawio(&doc, &DrawioOptions { compressed: true, agent: "DiaCraft test".to_owned() }).unwrap();
    let text = String::from_utf8(saved.bytes).unwrap();
    assert!(text.contains(r#"compressed="true""#), "{text}");
    assert!(!text.contains("<mxGraphModel"), "{text}");
    assert_eq!(reopen(&text).pages.len(), 1);
}

/// Every page of a drawing with no page at all gets the one empty page.
#[test]
fn a_drawing_with_no_page_has_one_empty_page() {
    let (xml, saved) = save(&DocBuilder::new().build());
    assert!(xml.contains(r#"name="Page-1""#), "{xml}");
    assert_eq!(saved.pages, 1);
}

#[test]
fn notes_are_kept_to_five_cases_and_every_count() {
    let mut written = Written::default();
    for i in 0..9 {
        written.note("drawio_write_fill_pattern", || format!("Sheet.{i}"));
    }
    assert_eq!(written_classes(&written), [("drawio_write_fill_pattern".to_owned(), 9)]);
    assert_eq!(written.notes[0].cases.len(), 5);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V38: DiaCraft reopens its own file

/// Writes `session`'s drawing as `<name>.diacraft` and `<name>.drawio` into the folder `DIACRAFT_DRAWIO_TESTER_FILES` names, for the tester who opens them in draw.io; nothing when it
/// names none.
fn keep_for_tester(session: &mut diacraft_engine::Session, name: &str) {
    let Some(dir) = std::env::var_os("DIACRAFT_DRAWIO_TESTER_FILES") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let native = dir.join(format!("{name}.diacraft"));
    run(session, "file.save_as", json!({"path": native.to_str().unwrap(), "force": true}));
    let saved = save_drawio(session.document().unwrap(), &options()).unwrap();
    std::fs::write(dir.join(format!("{name}.drawio")), saved.bytes).unwrap();
}

/// A drawing of `built` in a session, for the tester's files.
fn session_of(built: Document) -> diacraft_engine::Session {
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    s
}

fn drop_on(s: &mut diacraft_engine::Session, master: &str, x: f64, y: f64) -> u32 {
    u32::try_from(run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}))["id"].as_u64().unwrap()).unwrap()
}

/// The text a cell of shape `id` on page `page` holds.
fn text_of_cell(doc: &Document, page: u32, id: u32, name: &str) -> Option<String> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let res = Resolver::new(doc);
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct(name))?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The drawing: a rectangle with a bold and a plain letter, data, a link and a tooltip, an ellipse, a filled house outline (the basic stencil's pentagon), a picture, a group of two rectangles turned 30 degrees, a connector at right
/// angles from the rectangle's right point to the ellipse as a whole with a label, and a second page with a background page.
fn v38_drawing() -> (diacraft_engine::Session, [u32; 6], crate::native_common::Dir) {
    let mut s = blank_session();
    run(&mut s, "page.rename", json!({"id": 1, "name": "Plan"}));
    // Every shape lies on the page of 11 by 8.5 in, so that the page reads back at its own size; the ellipse is lower than the rectangle, so that the connector turns.
    let rectangle = drop_on(&mut s, "rectangle", 2.0, 7.0);
    run(&mut s, "shape.set_text", json!({"id": rectangle, "text": "Ab"}));
    run(&mut s, "text.format", json!({"ids": [rectangle], "start": 0, "end": 1, "bold": true}));
    run(&mut s, "shapedata.define", json!({"id": rectangle, "fields": [{"label": "Cost", "name": "Cost", "value": "12"}]}));
    run(&mut s, "hyperlink.set", json!({"id": rectangle, "links": [{"address": "https://example.com/"}]}));
    s.edit("test: a tooltip, which no command writes", |doc| {
        let at = doc.find_shape(Owner::Page(1), rectangle).unwrap();
        let write = diacraft_doc::CellWrite {
            addr: CellAddr::direct("Comment"),
            edit: diacraft_doc::CellEdit::Cell(Cell::constant(Value::from_text("Tip")).with_unit("STR")),
            origin: diacraft_doc::WriteOrigin::AutomationForce,
        };
        doc.write_batch(vec![(SheetRef::Shape(at), write)]).unwrap();
        Ok(())
    })
    .unwrap();
    let ellipse = drop_on(&mut s, "ellipse", 6.0, 6.0);
    let house = drop_on(&mut s, "pentagon", 2.0, 5.0);
    // The pentagon keeps `LockCalcWH`, which the file has no place for: this vector is of a drawing that loses nothing.
    run(&mut s, "sheet.set_cell", json!({"id": house, "cell": "LockCalcWH", "formula": "0"}));
    let dir = crate::native_common::Dir::new();
    let picture_path = dir.path("v38.png");
    std::fs::write(&picture_path, crate::across::png(40)).unwrap();
    let picture = u32::try_from(run(&mut s, "insert.picture", json!({"path": picture_path, "x": 5.0, "y": 5.0}))["id"].as_u64().unwrap()).unwrap();
    let first = drop_on(&mut s, "rectangle", 2.0, 2.0);
    let second = drop_on(&mut s, "rectangle", 4.0, 2.0);
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [first, second]}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.rotate", json!({"ids": [group], "angle": 30}));
    run(&mut s, "sheet.delete_section", json!({"id": ellipse, "section": "Connections"}));
    let points = diacraft_engine::draw::connection_points(s.document().unwrap(), 1, rectangle);
    let right = points.iter().max_by(|a, b| a.x.total_cmp(&b.x)).expect("the rectangle has points").index;
    let connector = u32::try_from(
        run(&mut s, "connector.add", json!({"from": {"id": rectangle, "point": right}, "to": {"id": ellipse}}))["id"].as_u64().unwrap(),
    )
    .unwrap();
    run(&mut s, "shape.set_text", json!({"id": connector, "text": "link"}));
    let detail = run(&mut s, "page.add", json!({"name": "Detail"}))["id"].as_u64().unwrap();
    let backing = run(&mut s, "page.add", json!({"name": "Backing", "background": true}))["id"].as_u64().unwrap();
    run(&mut s, "page.background", json!({"page": detail, "background": backing}));
    (s, [rectangle, ellipse, house, picture, group, connector], dir)
}

#[test]
fn v38_the_written_file_of_a_drawing_that_is_reopened() {
    let (mut s, [rectangle, ellipse, house, picture, group, connector], _dir) = v38_drawing();
    let (xml, saved) = save(s.document().unwrap());
    assert_eq!(written_classes(&saved.written), [], "nothing is lost: {:?}", saved.written.notes);
    assert_eq!(saved.pages, 3);
    // Every page in the drawing's order, a background page before those that are not (as DiaCraft keeps them).
    let pages = diagrams(&xml);
    let named = |name: &str| *pages.iter().find(|p| p.contains(&format!("name=\"{name}\""))).unwrap_or_else(|| panic!("{name}: {xml}"));
    assert!(named("Detail").contains("backgroundImage="), "{xml}");
    assert!(!named("Plan").contains("backgroundImage=") && !named("Backing").contains("backgroundImage="), "{xml}");
    // The background page is linked by its own id, and every page is written at its size in px.
    let backing = s.document().unwrap().pages.iter().find(|p| &*p.name == "Backing").expect("the Backing page").id;
    assert!(named("Backing").contains(&format!("id=\"p{backing}\"")), "{xml}");
    assert!(named("Detail").contains(&format!("data:page/id,p{backing}")), "{xml}");
    for name in ["Plan", "Detail", "Backing"] {
        assert!(named(name).contains(r#"pageWidth="1100" pageHeight="850""#), "{name}: {}", named(name));
    }
    let id = |n: u32| format!("s{n}");
    // The rectangle's data, tooltip, runs and link, read from the file itself and not through our reader.
    let rect = cell(&xml, &id(rectangle));
    assert!(rect.starts_with("<UserObject "), "{rect}");
    assert_eq!(attr(rect, "label").as_deref(), Some("<div><b>A</b>b</div>"), "{rect}");
    assert_eq!(attr(rect, "tooltip").as_deref(), Some("Tip"), "{rect}");
    assert_eq!(attr(rect, "Cost").as_deref(), Some("12"), "{rect}");
    assert!(rect.contains(r#"link="https://example.com/""#), "{rect}");
    assert!(style_of(&xml, &id(rectangle)).starts_with("html=1;rounded=0;"), "{rect}");
    assert!(style_of(&xml, &id(ellipse)).starts_with("ellipse;"), "{}", style_of(&xml, &id(ellipse)));
    assert!(style_of(&xml, &id(house)).contains("shape=stencil("), "{}", style_of(&xml, &id(house)));
    // The house's stencil, in the px of its box of 157.48: from the top middle, four lines and the close, filled and lined.
    let stencil = stencil_of(&xml, &id(house));
    assert!(stencil.contains(r#"<move x="78.74" y="0"/>"#), "{stencil}");
    assert!(stencil.matches("<line ").count() == 4 && stencil.contains("<close/>") && stencil.contains("<fillstroke/>"), "{stencil}");
    assert!(style_of(&xml, &id(picture)).contains("shape=image;imageAspect=0;image=data:image/png,"), "{}", style_of(&xml, &id(picture)));
    // The picture's own bytes are in the style.
    let image = key_of(&xml, &id(picture), "image").expect("an image key");
    let data = image.strip_prefix("data:image/png,").expect("a PNG address");
    assert_eq!(base64_forgiving(data).expect("Base64"), crate::across::png(40));
    let group_style = style_of(&xml, &id(group));
    assert!(group_style.starts_with("group;"), "{group_style}");
    assert_eq!(key_of(&xml, &id(group), "rotation").as_deref(), Some("330"), "{group_style}");
    assert_eq!(xml.matches(&format!("parent=\"{}\"", id(group))).count(), 2, "{xml}");
    let edge = cell(&xml, &id(connector));
    assert!(edge.contains(&format!("source=\"{}\" target=\"{}\"", id(rectangle), id(ellipse))), "{edge}");
    let style = style_of(&xml, &id(connector));
    // The end that floats on the ellipse is saved at its place on its left side.
    assert!(style.contains("edgeStyle=orthogonalEdgeStyle;") && style.contains("exitX=1;"), "{style}");
    assert!(style.contains("entryX=0;entryY=0.5;entryDx=0;entryDy=0;entryPerimeter=0;"), "{style}");
    assert_eq!(attr(edge, "value").as_deref(), Some("link"), "{edge}");
    keep_for_tester(&mut s, "v38-round-trip");
}

/// A number cell of a page sheet, in hundredths: what V38 holds a page's size to.
fn hundredths(res: &Resolver<'_>, page: u32, name: &str) -> i64 {
    let found = res.resolve(&SheetRef::Page(page), &CellAddr::direct(name));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).map_or(0, |n| (n * 100.0).round() as i64)
}

/// Each page in order: its name, whether it is a background page, the name of its background page, and its size and scales.
fn pages_of(doc: &Document) -> Vec<(String, bool, Option<String>, [i64; 4])> {
    let res = Resolver::new(doc);
    let name_of = |id: u32| doc.pages.iter().find(|p| p.id == id).map(|p| p.name.to_string());
    doc.pages
        .iter()
        .map(|p| {
            let sizes = ["PageWidth", "PageHeight", "PageScale", "DrawingScale"].map(|name| hundredths(&res, p.id, name));
            (p.name.to_string(), p.background, p.back_page.and_then(name_of), sizes)
        })
        .collect()
}

/// The shapes of a page in drawing order, a group's members right after it: each one's `ID` and how many members it has.
fn in_order(doc: &Document, page: u32) -> Vec<(u32, usize)> {
    let mut stack: Vec<&diacraft_doc::Shape> = doc.page(page).expect("the page").shapes.iter().map(|s| s.as_ref()).collect();
    stack.reverse();
    let mut out = Vec::new();
    while let Some(shape) = stack.pop() {
        let mut members: Vec<&diacraft_doc::Shape> = shape.children.iter().map(|s| s.as_ref()).collect();
        out.push((shape.id, members.len()));
        members.reverse();
        stack.extend(members);
    }
    out
}

/// A colour cell as `#RRGGBB`: its own text, or the colour of the drawing's table that its number names.
fn rgb(doc: &Document, page: u32, id: u32, name: &str) -> Option<String> {
    let text = text_of_cell(doc, page, id, name)?;
    if text.starts_with('#') {
        return Some(text.to_ascii_uppercase());
    }
    let colour = doc.color(text.parse::<f64>().ok()?.round() as i64)?;
    Some(format!("#{:02X}{:02X}{:02X}", colour.r, colour.g, colour.b))
}

/// The characters shape `id` shows, in runs of one weight: the text, and whether it is bold.
fn runs(doc: &Document, page: u32, id: u32) -> Vec<(String, bool)> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let bold = |row: u32| {
        let found = res.resolve(&sheet, &CellAddr::in_row("Character", None, RowKey::Ix(row), "Style"));
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).is_some_and(|n| n as i64 & 1 != 0)
    };
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut row = 0;
    for part in shown_parts_with(&res, &at).iter() {
        let text = match part {
            diacraft_doc::TextPart::Cp(ix) => {
                row = *ix;
                continue;
            }
            diacraft_doc::TextPart::Chars(c) => c.to_string(),
            diacraft_doc::TextPart::Fld { text, .. } => text.to_string(),
            _ => continue,
        };
        match out.last_mut() {
            Some((held, weight)) if *weight == bold(row) => held.push_str(&text),
            _ => out.push((text, bold(row))),
        }
    }
    out
}

/// The rows of a section of shape `id`: each one's key and the text of its `cells`, empty for a cell it lacks.
fn rows_of(doc: &Document, page: u32, id: u32, section: &str, cells: &[&str]) -> Vec<(String, Vec<String>)> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let res = Resolver::new(doc);
    let rows = res.effective_rows(&SheetRef::Shape(at), &SectionKey::new(section, None)).unwrap_or_default();
    rows.iter()
        .map(|row| {
            let text = |name: &&str| {
                let found = row.cells.iter().find(|(held, _)| held.as_str() == *name);
                found.and_then(|(_, r)| r.value.cell?.value.as_ref().map(|v| v.text().to_owned())).unwrap_or_default()
            };
            (format!("{:?}", row.key), cells.iter().map(text).collect())
        })
        .collect()
}

/// One `Geometry` section: whether it is filled, lined and shown, and the points its rows draw through (an ellipse's three). A section says "no line" by `NoLine` or by the shape's
/// `LinePattern` 0 alike, and a reader may choose either (a picture's is `NoLine`), so what is drawn is compared and not the flags.
#[derive(Debug)]
struct Outline {
    drawn: [bool; 3],
    points: Vec<(f64, f64)>,
}

fn outlines(doc: &Document, page: u32, id: u32) -> Vec<Outline> {
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at);
    let painted = [number(doc, page, id, "FillPattern") != 0.0, number(doc, page, id, "LinePattern") != 0.0, true];
    res.effective_sections(&sheet, "Geometry")
        .unwrap_or_default()
        .iter()
        .map(|key| {
            let flags = ["NoFill", "NoLine", "NoShow"].map(|name| {
                let found = res.resolve(&sheet, &CellAddr::in_section("Geometry", key.ix, name));
                found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).is_some_and(|n| n != 0.0)
            });
            let drawn = std::array::from_fn(|i| painted[i] && !flags[i]);
            let mut points = Vec::new();
            for row in res.effective_rows(&sheet, key).unwrap_or_default() {
                let at = |name: &str| {
                    let found = row.cells.iter().find(|(held, _)| held.as_str() == name);
                    found.and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
                };
                points.push((at("X"), at("Y")));
                if row.row_type.as_deref() == Some("Ellipse") {
                    points.extend([(at("A"), at("B")), (at("C"), at("D"))]);
                }
            }
            Outline { drawn, points }
        })
        .collect()
}

/// Whether two outlines draw the same: an open one point for point, a closed one from any of its corners and either way round (a reader starts a named box at another corner).
fn same_points(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    let close = |p: (f64, f64), q: (f64, f64)| near(p.0, q.0) && near(p.1, q.1);
    if a.len() != b.len() {
        return false;
    }
    let closed = |v: &[(f64, f64)]| v.len() > 2 && close(v[0], v[v.len() - 1]);
    if !(closed(a) && closed(b)) {
        return a.iter().zip(b).all(|(p, q)| close(*p, *q));
    }
    let n = a.len() - 1;
    (0..n).any(|start| (0..n).all(|i| close(a[i], b[(start + i) % n])) || (0..n).all(|i| close(a[i], b[(start + n - i) % n])))
}

/// The least angle between two turns given in radians, in degrees: a turn of −330 degrees is one of 30.
fn turn_between(a: f64, b: f64) -> f64 {
    (((a - b).to_degrees() + 180.0).rem_euclid(360.0) - 180.0).abs()
}

/// What is glued to the connector `id`: each end's cell, the place in `order` of the shape it is glued to, the cell it is glued to and `ToPart`.
fn glue_of(doc: &Document, page: u32, order: &[(u32, usize)], id: u32) -> Vec<(String, usize, String, u32)> {
    let of = |held: &Option<Arc<str>>| held.as_deref().unwrap_or("").to_owned();
    doc.page(page)
        .expect("the page")
        .connects
        .iter()
        .filter(|c| c.from_sheet == id)
        .map(|c| {
            (of(&c.from_cell), order.iter().position(|(held, _)| *held == c.to_sheet).unwrap_or(usize::MAX), of(&c.to_cell), c.to_part.unwrap_or(0))
        })
        .collect()
}

/// A shape: its drawing, its page and its `ID`.
type Held<'a> = (&'a Document, u32, u32);

/// Says in `differs` how the shape `back` is drawn otherwise than the shape `before` it was written from: size, line, turn, place, outline, and the paint of an outline.
fn drawing_differs((back, new_page, now): Held<'_>, (before, old_page, then): Held<'_>, differs: &mut Vec<String>) {
    let numbers = |name: &str| (number(back, new_page, now, name), number(before, old_page, then, name));
    for name in ["Width", "Height"] {
        let (a, b) = numbers(name);
        if !near(a, b) {
            differs.push(format!("{name} of {then}: {a} for {b}"));
        }
    }
    // The line's weight is written in px to two decimals (W-R10), so it is held far closer than a place.
    let (a, b) = numbers("LineWeight");
    if (a - b).abs() > 0.0001 {
        differs.push(format!("LineWeight of {then}: {a} for {b}"));
    }
    let (a, b) = numbers("Angle");
    if turn_between(a, b) > 0.01 {
        differs.push(format!("turn of {then}: {a} for {b}"));
    }
    // The four corners on the page: the centre, the size, the turn and the flips together.
    let corners = (shape_corners(back, new_page, now), shape_corners(before, old_page, then));
    if !matches!(corners, (Some(a), Some(b)) if a.iter().zip(&b).all(|(p, q)| near(p.0, q.0) && near(p.1, q.1))) {
        differs.push(format!("place of {then}: {corners:?}"));
    }
    let (a, b) = (outlines(back, new_page, now), outlines(before, old_page, then));
    if a.len() != b.len() || a.iter().zip(&b).any(|(x, y)| x.drawn != y.drawn || !same_points(&x.points, &y.points)) {
        differs.push(format!("outline of {then}: {a:?} for {b:?}"));
    }
    // A group with no outline of its own is written `group;`, which reads back with no fill and no line: its cells draw nothing.
    if b.is_empty() {
        return;
    }
    for name in ["FillForegnd", "LineColor"] {
        let (a, b) = (rgb(back, new_page, now, name), rgb(before, old_page, then, name));
        if a.is_none() || a != b {
            differs.push(format!("{name} of {then}: {a:?} for {b:?}"));
        }
    }
    for name in ["FillPattern", "LinePattern"] {
        let (a, b) = numbers(name);
        if a != b {
            differs.push(format!("{name} of {then}: {a} for {b}"));
        }
    }
}

/// Says in `differs` how what the shape holds beside its drawing differs: its text runs, shape data, links and tooltip.
fn content_differs((back, new_page, now): Held<'_>, (before, old_page, then): Held<'_>, differs: &mut Vec<String>) {
    let (a, b) = (runs(back, new_page, now), runs(before, old_page, then));
    if a != b {
        differs.push(format!("text of {then}: {a:?} for {b:?}"));
    }
    for (section, cells) in [("Property", ["Label", "Value"]), ("Hyperlink", ["Address", "SubAddress"])] {
        let (a, b) = (rows_of(back, new_page, now, section, &cells), rows_of(before, old_page, then, section, &cells));
        if a != b {
            differs.push(format!("{section} of {then}: {a:?} for {b:?}"));
        }
    }
    let comment = |doc: &Document, page: u32, id: u32| text_of_cell(doc, page, id, "Comment").unwrap_or_default();
    let (a, b) = (comment(back, new_page, now), comment(before, old_page, then));
    if a != b {
        differs.push(format!("Comment of {then}: {a:?} for {b:?}"));
    }
}

#[test]
fn v38_the_reopened_drawing_is_the_same() {
    let (s, [rectangle, ellipse, _house, picture, group, connector], _dir) = v38_drawing();
    let before = s.document().unwrap().clone();
    let (xml, saved) = save(&before);
    assert_eq!(written_classes(&saved.written), [], "the write holds no class: {:?}", saved.written.notes);
    for class in ["drawio_not_read_yet", "drawio_shape_approximated", "drawio_style_keys_ignored", "drawio_unknown_attribute"] {
        assert!(!reader_classes(&xml).iter().any(|c| c == class), "{class}: {:?}", reader_classes(&xml));
    }
    let back = reopen(&xml);
    assert_eq!(pages_of(&back), pages_of(&before), "the same pages, names, sizes and background page");

    // The shapes of "Plan", in drawing order with their members: the reader numbers them anew.
    let plan = |doc: &Document| doc.pages.iter().find(|p| &*p.name == "Plan").expect("the Plan page").id;
    let (old_page, new_page) = (plan(&before), plan(&back));
    let (old, new) = (in_order(&before, old_page), in_order(&back, new_page));
    let members = |order: &[(u32, usize)]| order.iter().map(|(_, n)| *n).collect::<Vec<_>>();
    assert_eq!(members(&new), members(&old), "the same shapes, each group with as many members");
    let at = |old_id: u32| old.iter().position(|(id, _)| *id == old_id).expect("a shape of the drawing");
    let new_of = |old_id: u32| new[at(old_id)].0;
    assert_eq!(new[at(group)].1, 2, "the group's two members");

    let mut differs: Vec<String> = Vec::new();
    for (&(now, _), &(then, _)) in new.iter().zip(&old) {
        let (a, b) = ((&back, new_page, now), (&before, old_page, then));
        drawing_differs(a, b, &mut differs);
        content_differs(a, b, &mut differs);
    }

    for name in ["BeginX", "BeginY", "EndX", "EndY"] {
        let (a, b) = (number(&back, new_page, new_of(connector), name), number(&before, old_page, connector, name));
        if !near(a, b) {
            differs.push(format!("{name} of the connector: {a} for {b}"));
        }
    }
    // Every difference found so far at once, before the facts V38 names are held one by one.
    assert!(differs.is_empty(), "{differs:#?}");

    // The rectangle's own data, as V38 names it.
    let new_rectangle = new_of(rectangle);
    assert_eq!(runs(&back, new_page, new_rectangle), [("A".to_owned(), true), ("b".to_owned(), false)], "the bold run");
    assert_eq!(rows_of(&back, new_page, new_rectangle, "Property", &["Value"]), [(format!("{:?}", RowKey::name("Cost")), vec!["12".to_owned()])]);
    assert_eq!(
        rows_of(&back, new_page, new_rectangle, "Hyperlink", &["Address"]),
        [(format!("{:?}", RowKey::name("Row_1")), vec!["https://example.com/".to_owned()])]
    );
    assert_eq!(text_of_cell(&back, new_page, new_rectangle, "Comment").as_deref(), Some("Tip"));

    // The picture's bytes.
    let bytes = |doc: &Document, page: u32, id: u32| {
        let at = doc.find_shape(Owner::Page(page), id)?;
        let res = Resolver::new(doc);
        res.shape(&at)?.foreign.as_ref()?.picture.as_ref().map(|p| p.bytes.to_vec())
    };
    assert_eq!(bytes(&back, new_page, new_of(picture)), Some(crate::across::png(40)));
    assert_eq!(bytes(&back, new_page, new_of(picture)), bytes(&before, old_page, picture));

    // The connector: its two glues to the same shapes and the point glue to the same row; its ends are compared above and its route is its outline.
    assert!(outlines(&before, old_page, connector).iter().any(|o| o.points.len() > 2), "the fixture's connector turns");
    let glued = glue_of(&before, old_page, &old, connector);
    assert_eq!(glued.iter().map(|g| (g.1, g.3 == 3)).collect::<Vec<_>>(), [(at(rectangle), false), (at(ellipse), true)], "{glued:?}");
    // The end that floated on the ellipse was saved at its place and reads back glued to a point of the ellipse, at the place its ends were compared at above
    // (M-OUT-REREAD); the other glue is the same.
    let again = glue_of(&back, new_page, &new, new_of(connector));
    assert_eq!(again.first(), glued.first(), "the glue to the rectangle");
    assert_eq!(again.len(), 2, "{again:?}");
    assert_eq!((again[1].0.as_str(), again[1].1), (glued[1].0.as_str(), glued[1].1), "the end on the ellipse is glued to the same shape");
    assert!(again[1].3 >= 100, "to a point of it and no longer to the whole shape: {again:?}");
    let row = glued[0].3.checked_sub(100).expect("a point glue");
    let place = |doc: &Document, page: u32, id: u32| {
        diacraft_engine::draw::connection_points(doc, page, id).into_iter().find(|p| p.index == row).map(|p| (p.x, p.y)).expect("the row")
    };
    let (a, b) = (place(&back, new_page, new_rectangle), place(&before, old_page, rectangle));
    assert!(near(a.0, b.0) && near(a.1, b.1), "the glued Connection row: {a:?} for {b:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ CodeRabbit s6-19 #5

/// A member of a flipped group keeps its pose written alone (Copy as draw.io Diagram of one member) and written with its group (Save As): the group's flips are folded into the member's own
/// ("its own `FlipX`/`FlipY` and those of its groups taken together").
#[test]
fn a_member_of_a_flipped_group_keeps_its_pose_copied_alone_and_saved_whole() {
    // A right triangle (its right angle at the bottom left of its box) in a group flipped upside down, and turned.
    let triangle = || lines(boxed(2, 0.5, 1.5, 1.0, 0.5), 0, &[(0.0, 0.0), (1.0, 0.0), (0.0, 0.5), (0.0, 0.0)]);
    for (flip, angle) in [("FlipY", 0.0), ("FlipX", 0.0), ("FlipY", 30.0)] {
        let group = boxed(1, 5.0, 5.0, 2.0, 2.0).group().cell(flip, "1").cell("Angle", &f64::to_radians(angle).to_string()).child(triangle());
        let doc = one_page(letter().shape(group));
        let want = shape_corners(&doc, 1, 2).expect("the member");
        let pose = |doc: &Document, id: u32| shape_corners(doc, 1, id).expect("the copy's shape");
        let same = |a: [(f64, f64); 4], what: &str| {
            for (got, want) in a.iter().zip(want) {
                assert!(near(got.0, want.0) && near(got.1, want.1), "{flip} {angle} {what}: {a:?} for {want:?}");
            }
        };
        let copy = diacraft_engine::draw::copy_diagram(&doc, 1, &[2]).expect("a copy of the member");
        let pasted = crate::drawio_paste::codec(&copy.xml);
        let id = pasted.first_foreground_page().unwrap().shapes.iter().next().unwrap().id;
        same(pose(&pasted, id), "copied alone");
        let (xml, _) = save(&doc);
        let back = reopen(&xml);
        let member = back.first_foreground_page().unwrap().shapes.iter().next().unwrap().children.iter().next().unwrap().id;
        same(pose(&back, member), "saved with its group");
    }
}
