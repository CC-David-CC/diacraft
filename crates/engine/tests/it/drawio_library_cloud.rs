//! Public issue #32: draw.io's cloud icon libraries drawn as DiaCraft's generic cloud masters (
//! and the vectors with the older palette's `dynamo_db` and `android`). A cell opens as the master its row names with the file's fill, line and text, an icon found by
//! the lookup order wins over the shape, a cell with members stays a group, and a save and a reopen keep each. The names in these tests are the keys of the file, as data.
//!
//! Adds the rows of and the vector the last section: the icons of the Kubernetes palette and the other cloud libraries, the same four rules.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, ShapeType, SheetRef, TextPart, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::{DrawioOptions, save_drawio};
use diacraft_mxfile::library;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::{Value as Json, json};

use crate::drawio_save_shapes::{key_of, reopen, style_of};
use crate::native_common::Dir;
use crate::{check_session, run};

// ------------------------------------------------------------------------------------------------------------------------------------------------ the files

/// A vertex `id` on the first layer with `style` and the label `value`, at (`x`, `y`) in px, `w` by `h`.
fn lab(id: &str, style: &str, value: &str, x: f64, y: f64, w: f64, h: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// A vertex `id` inside the cell `parent`.
fn inside(id: &str, parent: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"30\" height=\"30\" as=\"geometry\"/></mxCell>"
    )
}

fn file_of(cells: &str) -> Vec<u8> {
    mxfile(&[plain_page("Page-1", cells)]).into_bytes()
}

/// A new session that has opened `bytes` as `name`: the session, the folder it was written in and the result of the open.
fn opened(name: &str, bytes: &[u8]) -> (Session, Dir, Json) {
    let dir = Dir::new();
    let mut session = Session::isolated();
    let path = dir.write(name, bytes);
    let result = run(&mut session, "file.open", json!({ "path": path }));
    (session, dir, result)
}

fn saved(doc: &Document) -> String {
    let options = DrawioOptions { compressed: false, agent: "DiaCraft test".to_owned() };
    String::from_utf8(save_drawio(doc, &options).expect("the drawing is saved").bytes).unwrap()
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ reading the drawing

/// Every shape of the first page, depth first, in drawing order.
fn shapes(doc: &Document) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<Shape>> = doc.pages.get(0).map(|p| p.shapes.iter().rev().cloned().collect()).unwrap_or_default();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().rev().cloned());
        out.push(shape);
    }
    out
}

/// The shapes that name a draw.io library shape (a stand-in or a master's instance).
fn named(doc: &Document) -> Vec<Arc<Shape>> {
    shapes(doc).into_iter().filter(|s| user(s, "drawio_shape").is_some()).collect()
}

/// The text of the `User` row `name` of a shape's own sheet.
fn user(shape: &Shape, name: &str) -> Option<String> {
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let row = section.rows.iter().find(|r| r.name.as_deref() == Some(name))?;
    row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn number(shape: &Shape, cell: &str) -> f64 {
    shape
        .sheet
        .cells
        .get(cell)
        .and_then(|c| c.value.as_ref())
        .and_then(Value::number)
        .unwrap_or_else(|| panic!("shape {} holds no number in {cell}", shape.id))
}

fn formula(shape: &Shape, cell: &str) -> Option<String> {
    shape.sheet.cells.get(cell).and_then(|c| c.formula.text()).map(str::to_owned)
}

/// The text a shape shows.
fn text(shape: &Shape) -> String {
    shape
        .text
        .as_ref()
        .map(|t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect())
        .unwrap_or_default()
}

/// What a shape reads in a cell, its own or by inheritance, as text in lower case.
fn reads(doc: &Document, id: u32, cell: &str) -> String {
    let page = doc.first_foreground_page().unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let found = Resolver::new(doc).resolve(&sheet, &CellAddr::direct(cell));
    found.and_then(|r| r.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase())).unwrap_or_default()
}

/// The `BaseID`s a master of the engine's built-in master `id` has in a drawing, in either unit system.
fn base_ids(id: &str) -> Vec<String> {
    let spec = diacraft_engine::stencil::find_master(id).unwrap_or_else(|| panic!("no built-in master {id}"));
    assert_eq!(spec.id, id, "the id of a row is the master's own");
    [diacraft_engine::stencil::Units::Us, diacraft_engine::stencil::Units::Metric]
        .into_iter()
        .map(|units| {
            let mut doc = Document::new_blank();
            let made = diacraft_engine::stencil::ensure_master_in(&mut doc, spec, units).expect("the master is made");
            doc.master(made).and_then(|m| m.raw.get("BaseID")).expect("a BaseID").to_owned()
        })
        .collect()
}

/// Whether `shape` is an instance of the built-in master `id`.
fn is_instance_of(doc: &Document, shape: &Shape, id: &str) -> bool {
    let base = shape.master.and_then(|m| doc.master(m)).and_then(|m| m.raw.get("BaseID"));
    base.is_some_and(|base| base_ids(id).iter().any(|want| want == base))
}

/// Whether the shape holds an outline of its own: a `Geometry` cell of its own, or a deleted row or section.
fn has_own_outline(shape: &Shape) -> bool {
    let own = |cell: &diacraft_doc::Cell| cell.origin() == diacraft_doc::Origin::Local;
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .any(|s| s.del || s.cells.values().any(own) || s.rows.iter().any(|r| r.del || r.cells.values().any(own)))
}

/// The count of a class in the `imported` field of an open's result.
fn counted(result: &Json, class: &str) -> Option<u64> {
    result["imported"]["notes"].as_array()?.iter().find(|n| n["class"] == class).and_then(|n| n["count"].as_u64())
}

/// The cases of a class in the `imported` field of an open's result.
fn cases(result: &Json, class: &str) -> Vec<String> {
    result["imported"]["notes"]
        .as_array()
        .and_then(|notes| notes.iter().find(|n| n["class"] == class))
        .and_then(|n| n["cases"].as_array())
        .map(|list| list.iter().filter_map(|c| c.as_str().map(str::to_owned)).collect())
        .unwrap_or_default()
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6, "{what}: {a} is not {b}");
}

/// The marks the reader puts on a shape for the engine's step: none is left in a drawing.
const MARKS: [&str; 3] = ["library_master", "library_master_points", "library_master_text"];

fn assert_master_instance(doc: &Document, shape: &Shape, master: &str, what: &str) {
    assert!(is_instance_of(doc, shape, master), "{what}: an instance of {master}");
    assert!(!has_own_outline(shape), "{what}: no outline of its own, the master's shows");
    for mark in MARKS {
        assert_eq!(user(shape, mark), None, "{what}: {mark} is gone");
    }
}

/// The style, with a font colour as the palette's cells have one.
const LAMBDA: &str = "shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.lambda;fillColor=#ED7100;strokeColor=#ffffff;fontColor=#232F3E;verticalLabelPosition=bottom;verticalAlign=top;aspect=fixed;html=1;";

/// A resource icon opens as the master its icon names, in the file's box, with its fill on the tile, its line on the glyph, its text below the box and both names kept; a save writes
/// them back and a reopen keeps them.
#[test]
fn dlib_v13_a_resource_icon_opens_as_the_master_its_icon_names_with_the_files_colours_and_text_below() {
    let (s, _dir, result) = opened("cloud.drawio", &file_of(&lab("a", LAMBDA, "Resize", 100.0, 100.0, 78.0, 78.0)));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 1);
    let shape = &all[0];
    assert_master_instance(doc, shape, "cloud-compute.serverless-functions", "the lambda icon");
    close(number(shape, "Width"), 0.78, "Width");
    close(number(shape, "Height"), 0.78, "Height");
    assert_eq!(reads(doc, shape.id, "FillForegnd"), "#ed7100", "the tile takes the file's fill");
    assert_eq!(reads(doc, shape.id, "LineColor"), "#ffffff", "the glyph takes the file's line");
    assert_eq!(text(shape), "Resize");
    assert_eq!(formula(shape, "TxtPinY").as_deref(), Some("-Height*0.5"), "the label is below the box");
    assert_eq!(user(shape, "drawio_shape").as_deref(), Some("mxgraph.aws4.resourceIcon"));
    assert_eq!(user(shape, "drawio_icon").as_deref(), Some("mxgraph.aws4.lambda"));
    assert_eq!(user(shape, "drawio_icon_key").as_deref(), Some("resIcon"));
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1));
    assert_eq!(cases(&result, "drawio_library_shape_drawn"), ["mxgraph.aws4.lambda 1"]);
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    assert_eq!(check_session(&s), Ok(()));
    // Saved: the names, the colours and the text's place go back.
    let xml = saved(doc);
    let id = format!("s{}", shape.id);
    let style = style_of(&xml, &id);
    assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some("mxgraph.aws4.resourceIcon"), "{style}");
    assert_eq!(key_of(&xml, &id, "resIcon").as_deref(), Some("mxgraph.aws4.lambda"), "{style}");
    assert_eq!(key_of(&xml, &id, "fillColor").map(|c| c.to_ascii_lowercase()).as_deref(), Some("#ed7100"), "{style}");
    assert_eq!(key_of(&xml, &id, "strokeColor").map(|c| c.to_ascii_lowercase()).as_deref(), Some("#ffffff"), "{style}");
    assert_eq!(key_of(&xml, &id, "fontColor").map(|c| c.to_ascii_lowercase()).as_deref(), Some("#232f3e"), "{style}");
    assert_eq!(key_of(&xml, &id, "verticalLabelPosition").as_deref(), Some("bottom"), "{style}");
    assert!(!style.contains("stencil("), "{style}");
    // Opened again, it is the same shape.
    let back = reopen(&xml);
    let all = shapes(&back);
    assert_eq!(all.len(), 1);
    assert_master_instance(&back, &all[0], "cloud-compute.serverless-functions", "after the save");
    assert_eq!(reads(&back, all[0].id, "FillForegnd"), "#ed7100");
    assert_eq!(reads(&back, all[0].id, "LineColor"), "#ffffff");
    assert_eq!(text(&all[0]), "Resize");
    assert_eq!(user(&all[0], "drawio_icon").as_deref(), Some("mxgraph.aws4.lambda"));
}

/// The object storage icon is DiaCraft's generic Storage master, a name with no row is a stand-in that keeps its names, and a name used as a shape has its row.
#[test]
fn dlib_v14_an_icon_with_a_row_is_its_master_and_one_with_none_is_a_stand_in() {
    let cells = [
        lab("a", "shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.s3;", "", 0.0, 0.0, 78.0, 78.0),
        lab("b", "shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.gear;", "", 100.0, 0.0, 78.0, 78.0),
        lab("c", "shape=mxgraph.aws4.lambda_function;", "", 200.0, 0.0, 78.0, 78.0),
    ]
    .concat();
    let (s, _dir, result) = opened("cloud.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), 3);
    assert_master_instance(doc, &all[0], "cloud-storage.storage", "s3");
    assert_eq!(text(&all[0]), "", "the master's own name is not the shape's text: the file's label is empty");
    assert!(all[1].master.is_none(), "the gear has no row: a stand-in");
    assert_eq!(user(&all[1], "drawio_icon").as_deref(), Some("mxgraph.aws4.gear"));
    assert_master_instance(doc, &all[2], "cloud-compute.serverless-function", "lambda_function as a shape");
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(2));
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(1));
    // Each is saved back by its names and reopens as it was.
    let xml = saved(doc);
    for (shape, (name, icon)) in all.iter().zip([
        ("mxgraph.aws4.resourceIcon", Some("mxgraph.aws4.s3")),
        ("mxgraph.aws4.resourceIcon", Some("mxgraph.aws4.gear")),
        ("mxgraph.aws4.lambda_function", None),
    ]) {
        let id = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some(name), "{}", style_of(&xml, &id));
        assert_eq!(key_of(&xml, &id, "resIcon").as_deref(), icon, "{}", style_of(&xml, &id));
    }
    let back = named(&reopen(&xml));
    assert_eq!(back.len(), 3);
    assert!(back[0].master.is_some() && back[1].master.is_none() && back[2].master.is_some());
}

/// The icon, when it is a library name with a row, wins over the shape's own row, for the resource, product and group icons; an icon that is no library name leaves the shape's.
#[test]
fn dlib_r8_an_icon_found_by_the_lookup_order_wins_over_the_shape() {
    let styles = [
        ("shape=mxgraph.aws4.s3;resIcon=mxgraph.aws4.lambda;", "cloud-compute.serverless-functions"),
        ("shape=mxgraph.aws4.s3;resIcon=lambda;", "cloud-storage.storage"),
        ("shape=mxgraph.aws4.productIcon;prIcon=mxgraph.aws4.sqs;", "cloud-integration.message-queue-service"),
        ("shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.eks;", "cloud-containers.managed-container-orchestration"),
        ("shape=mxgraph.aws4.group;grIcon=mxgraph.aws4.group_region;", "cloud-groups.region"),
        ("shape=mxgraph.aws4.groupCenter;grIcon=mxgraph.aws4.group_availability_zone;", "cloud-groups.availability-zone"),
    ];
    let cells: String =
        styles.iter().enumerate().map(|(i, (style, _))| lab(&format!("c{i}"), style, "", i as f64 * 100.0, 0.0, 78.0, 78.0)).collect();
    let (s, _dir, _) = opened("cloud.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), styles.len());
    for (shape, (style, master)) in all.iter().zip(styles) {
        assert_master_instance(doc, shape, master, style);
    }
    // A save writes each shape's own keys, and a reopen finds the same master.
    let xml = saved(doc);
    let reopened = reopen(&xml);
    let back = named(&reopened);
    assert_eq!(back.len(), styles.len());
    for (shape, (style, master)) in back.iter().zip(styles) {
        assert_master_instance(&reopened, shape, master, style);
    }
    for (shape, (style, _)) in all.iter().zip(styles) {
        let id = format!("s{}", shape.id);
        for piece in style.split(';').filter(|p| p.starts_with("shape=") || p.contains("Icon=")) {
            let (key, value) = piece.split_once('=').unwrap();
            assert_eq!(key_of(&xml, &id, key).as_deref(), Some(value), "{style}: {}", style_of(&xml, &id));
        }
    }
}

/// A group cell with members stays a group of its members with the stand-in frame, counted as approximated, and a save and a reopen keep it; the same cell with no member is the
/// master of its icon.
#[test]
fn dlib_v15_a_group_with_members_stays_a_group_and_an_empty_one_is_the_master() {
    let group = "shape=mxgraph.aws4.group;grIcon=mxgraph.aws4.group_security_group;container=1;";
    let full = [lab("g", group, "Web tier", 0.0, 0.0, 200.0, 120.0), inside("m1", "g", 10.0, 30.0), inside("m2", "g", 80.0, 30.0)].concat();
    let (s, _dir, result) = opened("group.drawio", &file_of(&full));
    let doc = s.document().unwrap();
    let top = doc.pages.get(0).map(|p| p.shapes.iter().cloned().collect::<Vec<_>>()).unwrap_or_default();
    assert_eq!(top.len(), 1, "one group on the page");
    assert_eq!(top[0].kind, ShapeType::Group);
    assert_eq!(top[0].children.iter().count(), 2, "with its two members");
    assert!(top[0].master.is_none(), "no master: the frame is the stand-in");
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(1));
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), None);
    assert_eq!(user(&top[0], "drawio_icon").as_deref(), Some("mxgraph.aws4.group_security_group"));
    // Saved and opened again it is a group with two members.
    let xml = saved(doc);
    let back = reopen(&xml);
    let again = back.pages.get(0).map(|p| p.shapes.iter().cloned().collect::<Vec<_>>()).unwrap_or_default();
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].kind, ShapeType::Group);
    assert_eq!(again[0].children.iter().count(), 2);
    assert!(again[0].master.is_none());
    // The same cell with no member.
    let (s, _dir, result) = opened("group.drawio", &file_of(&lab("g", group, "Web tier", 0.0, 0.0, 200.0, 120.0)));
    let doc = s.document().unwrap();
    let all = shapes(doc);
    assert_eq!(all.len(), 1);
    assert_master_instance(doc, &all[0], "cloud-groups.security-group", "the empty group");
    assert_eq!(text(&all[0]), "Web tier");
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1));
    let xml = saved(doc);
    let id = format!("s{}", all[0].id);
    assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some("mxgraph.aws4.group"), "{}", style_of(&xml, &id));
    assert_eq!(key_of(&xml, &id, "grIcon").as_deref(), Some("mxgraph.aws4.group_security_group"), "{}", style_of(&xml, &id));
    let back = reopen(&xml);
    let all = shapes(&back);
    assert_eq!(all.len(), 1);
    assert_master_instance(&back, &all[0], "cloud-groups.security-group", "after the save");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the older palette

/// The older palette: `dynamo_db` is DiaCraft's key-value and document database master and is saved back by its name; `android` is a company's mark and stays a stand-in.
#[test]
fn dlib_r25_the_older_palettes_dynamo_db_opens_as_a_master_and_android_stays_a_stand_in() {
    let cells = [
        lab("a", "shape=mxgraph.aws3.dynamo_db;fillColor=#2E73B8;strokeColor=none;", "Orders", 0.0, 0.0, 60.0, 60.0),
        lab("b", "shape=mxgraph.aws3.android;fillColor=#9ABF2E;", "", 100.0, 0.0, 60.0, 60.0),
    ]
    .concat();
    let (s, _dir, result) = opened("old.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), 2);
    assert_master_instance(doc, &all[0], "cloud-databases.key-value-and-document-database", "dynamo_db");
    assert_eq!(reads(doc, all[0].id, "FillForegnd"), "#2e73b8");
    assert_eq!(text(&all[0]), "Orders");
    assert!(all[1].master.is_none(), "android has no row");
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1));
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(1));
    let xml = saved(doc);
    for (shape, name) in all.iter().zip(["mxgraph.aws3.dynamo_db", "mxgraph.aws3.android"]) {
        let id = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some(name), "{}", style_of(&xml, &id));
    }
    let back = reopen(&xml);
    let again = named(&back);
    assert_eq!(again.len(), 2);
    assert_master_instance(&back, &again[0], "cloud-databases.key-value-and-document-database", "after the save");
    assert!(again[1].master.is_none());
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ every row

/// The style that draws a row of the table: the shape alone, or, for a service of the first palette on every second row, the resource icon that names it; a group by its icon.
fn style_of_row(key: &str, at: usize) -> String {
    let paint = "fillColor=#123456;strokeColor=#abcdef;";
    match key {
        k if k.starts_with("mxgraph.aws4.group_") => format!("shape=mxgraph.aws4.group;grIcon={k};container=1;{paint}"),
        k if k.starts_with("mxgraph.aws4.") && at % 2 == 1 => format!("shape=mxgraph.aws4.resourceIcon;resIcon={k};{paint}"),
        k => format!("shape={k};{paint}"),
    }
}

/// Whether the key is one of the rows of the two palettes.
fn is_cloud_row(key: &str) -> bool {
    key.starts_with("mxgraph.aws4.") || key.starts_with("mxgraph.aws3.")
}

/// Every row of the two palettes opens as its master with the file's fill, line and label, is saved back by the names it had, and reopens as the same master. The rows
/// are read in lots so that the drawing's masters stay within the open's room.
#[test]
fn every_cloud_row_opens_as_its_master_and_is_saved_back_by_its_names() {
    let rows: Vec<&library::Row> = library::rows().iter().filter(|r| is_cloud_row(r.key)).collect();
    assert!(rows.len() > 500, "{} rows", rows.len());
    for (lot, chunk) in rows.chunks(40).enumerate() {
        let cells: String = chunk
            .iter()
            .enumerate()
            .map(|(i, row)| lab(&format!("r{i}"), &style_of_row(row.key, i), "Label", (i % 10) as f64 * 100.0, (i / 10) as f64 * 100.0, 78.0, 78.0))
            .collect();
        let (s, _dir, _) = opened("rows.drawio", &file_of(&cells));
        let doc = s.document().unwrap();
        let all = named(doc);
        assert_eq!(all.len(), chunk.len(), "lot {lot}");
        for (shape, row) in all.iter().zip(chunk) {
            assert_master_instance(doc, shape, row.target, row.key);
            assert_eq!(reads(doc, shape.id, "FillForegnd"), "#123456", "{}", row.key);
            assert_eq!(reads(doc, shape.id, "LineColor"), "#abcdef", "{}", row.key);
            assert_eq!(text(shape), "Label", "{}", row.key);
        }
        let xml = saved(doc);
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), chunk.len(), "lot {lot} reopened");
        for (i, ((shape, kept), row)) in all.iter().zip(&again).zip(chunk).enumerate() {
            let id = format!("s{}", shape.id);
            let style = style_of(&xml, &id);
            let want = style_of_row(row.key, i);
            for piece in want.split(';').filter(|p| p.starts_with("shape=") || p.starts_with("resIcon=") || p.starts_with("grIcon=")) {
                let (key, value) = piece.split_once('=').unwrap();
                assert_eq!(key_of(&xml, &id, key).as_deref(), Some(value), "{}: {style}", row.key);
            }
            assert_eq!(key_of(&xml, &id, "fillColor").as_deref(), Some("#123456"), "{}: {style}", row.key);
            assert_master_instance(&back, kept, row.target, row.key);
        }
    }
}

/// The hand rows of are the rows of the table: what the spec's table names is what opens.
#[test]
fn the_hand_rows_open_as_the_masters_the_spec_names_for_them() {
    let rows = [
        ("shape=mxgraph.aws4.s3;", "cloud-storage.storage"),
        ("shape=mxgraph.aws4.iot_thing_plc;", "cloud-iot.generic-thing"),
        ("shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.aws_backup_vault_lock;", "cloud-storage.backup-vault"),
        ("shape=mxgraph.aws4.group;grIcon=mxgraph.aws4.group_account;", "cloud-groups.generic-group"),
        ("shape=mxgraph.aws4.group;grIcon=mxgraph.aws4.group_aws_cloud_alt;", "cloud-groups.cloud-2"),
        ("shape=mxgraph.aws3.virtual_private_cloud;", "cloud-networking.virtual-network"),
    ];
    let cells: String = rows.iter().enumerate().map(|(i, (style, _))| lab(&format!("c{i}"), style, "", i as f64 * 100.0, 0.0, 78.0, 78.0)).collect();
    let (s, _dir, _) = opened("hand.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), rows.len());
    for (shape, (style, master)) in all.iter().zip(rows) {
        assert_master_instance(doc, shape, master, style);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ and the other icon sets

/// Whether `shape` is the instance of `master` that `style` asks for, or, with none, a stand-in with no master.
fn assert_master_or_stand_in(doc: &Document, shape: &Shape, style: &str, master: Option<&str>) {
    match master {
        Some(master) => assert_master_instance(doc, shape, master, style),
        None => assert!(shape.master.is_none(), "{style}: a stand-in"),
    }
}

/// The style: an icon of the Kubernetes palette, drawn with a label under it, as the palette's cells are.
const ROLE: &str = "shape=mxgraph.kubernetes.icon2;prIcon=c_role;fillColor=#2875E2;strokeColor=#ffffff;verticalLabelPosition=bottom;verticalAlign=top;html=1;aspect=fixed;";

/// An icon of the Kubernetes palette opens as DiaCraft's Icons for Kubernetes master its `prIcon` names, with the file's fill, line and text, in either of the two shapes
/// the palette gives; a value that is none of the 39 is a stand-in that keeps its names; a save writes the names back and a reopen finds the same.
#[test]
fn dlib_v16_a_kubernetes_icon_opens_as_the_master_its_value_names_with_the_files_colours_and_text() {
    let cells = [
        lab("a", ROLE, "Admin", 0.0, 0.0, 50.0, 48.0),
        lab("b", "shape=mxgraph.kubernetes.icon;prIcon=pod;fillColor=#2875E2;strokeColor=#ffffff;", "web", 100.0, 0.0, 50.0, 48.0),
        lab("c", "shape=mxgraph.kubernetes.icon;prIcon=banana;", "", 200.0, 0.0, 50.0, 48.0),
        lab("d", "shape=mxgraph.kubernetes.icon2;", "", 300.0, 0.0, 50.0, 48.0),
    ]
    .concat();
    let (s, _dir, result) = opened("kube.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), 4);
    assert_master_instance(doc, &all[0], "kubernetes.c-role", "icon2 with c_role");
    assert_eq!(reads(doc, all[0].id, "FillForegnd"), "#2875e2", "the group holds the file's fill");
    assert_eq!(reads(doc, all[0].id, "LineColor"), "#ffffff", "and its line");
    assert_eq!(text(&all[0]), "Admin");
    assert_eq!(user(&all[0], "drawio_shape").as_deref(), Some("mxgraph.kubernetes.icon2"));
    assert_eq!(user(&all[0], "drawio_icon").as_deref(), Some("c_role"));
    assert_eq!(user(&all[0], "drawio_icon_key").as_deref(), Some("prIcon"));
    assert_master_instance(doc, &all[1], "kubernetes.pod", "icon with pod");
    assert_eq!(text(&all[1]), "web");
    assert!(all[2].master.is_none(), "banana is no value of the palette: a stand-in");
    assert_eq!(user(&all[2], "drawio_icon").as_deref(), Some("banana"));
    assert!(all[3].master.is_none(), "an icon with no value is a stand-in");
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(2));
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(2));
    assert_eq!(check_session(&s), Ok(()));
    // Saved: each by its names, the first with its colours.
    let xml = saved(doc);
    for (shape, (name, icon)) in all.iter().zip([
        ("mxgraph.kubernetes.icon2", Some("c_role")),
        ("mxgraph.kubernetes.icon", Some("pod")),
        ("mxgraph.kubernetes.icon", Some("banana")),
        ("mxgraph.kubernetes.icon2", None),
    ]) {
        let id = format!("s{}", shape.id);
        assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some(name), "{}", style_of(&xml, &id));
        assert_eq!(key_of(&xml, &id, "prIcon").as_deref(), icon, "{}", style_of(&xml, &id));
    }
    let id = format!("s{}", all[0].id);
    assert_eq!(key_of(&xml, &id, "fillColor").map(|c| c.to_ascii_lowercase()).as_deref(), Some("#2875e2"), "{}", style_of(&xml, &id));
    assert_eq!(key_of(&xml, &id, "strokeColor").map(|c| c.to_ascii_lowercase()).as_deref(), Some("#ffffff"), "{}", style_of(&xml, &id));
    assert!(!style_of(&xml, &id).contains("stencil("), "{}", style_of(&xml, &id));
    // Opened again, the same four.
    let back = reopen(&xml);
    let again = named(&back);
    assert_eq!(again.len(), 4);
    assert_master_instance(&back, &again[0], "kubernetes.c-role", "after the save");
    assert_eq!(reads(&back, again[0].id, "FillForegnd"), "#2875e2");
    assert_eq!(reads(&back, again[0].id, "LineColor"), "#ffffff");
    assert_eq!(text(&again[0]), "Admin");
    assert_master_instance(&back, &again[1], "kubernetes.pod", "after the save");
    assert!(again[2].master.is_none() && again[3].master.is_none());
}

/// The hand rows: what the spec names for the second and third cloud libraries and the management library opens as the master it gives, with the
/// file's fill, line and text, and a service the spec leaves out stays a stand-in.
#[test]
fn the_other_icon_sets_rows_open_as_the_masters_the_spec_names_for_them() {
    let rows = [
        ("shape=mxgraph.azure.laptop;", Some("computers.laptop")),
        ("shape=mxgraph.azure.computer;", Some("computers.pc")),
        ("shape=mxgraph.azure.tablet;", Some("computers.tablet-device")),
        ("shape=mxgraph.azure.queue_generic;", Some("cloud-integration.queue")),
        ("shape=mxgraph.azure.storage_table;", Some("cloud-storage.table-storage")),
        ("shape=mxgraph.azure.user;", Some("cloud.user")),
        ("shape=mxgraph.azure.virtual_machine;", Some("cloud-compute.virtual-machine")),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=compute_engine;", Some("cloud-compute.virtual-machines")),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=cloud_router;", Some("cloud-networking.router")),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=container_engine;", Some("cloud-containers.managed-container-orchestration")),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=cloud_run;", Some("cloud-containers.serverless-containers")),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=container_builder;", Some("cloud-devtools.build-service")),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=trace;", Some("cloud-devtools.distributed-tracing")),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=cloud_load_balancing;", Some("cloud-networking.load-balancing")),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=app_engine;", Some("cloud-compute.application-platform")),
        ("shape=mxgraph.gcp2.search;", Some("cloud.search")),
        ("shape=mxgraph.mscae.alerts;", Some("cloud-management.alerts")),
        ("shape=mxgraph.mscae.solutions;", Some("cloud-management.solutions")),
        // Services the spec leaves as stand-ins, and an icon-carrying shape that names no icon.
        ("shape=mxgraph.azure.git_repository;", None),
        ("shape=mxgraph.azure.cloud_services_configuration_file;", None),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=firebase;", None),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=google_cloud_platform;", None),
        ("shape=mxgraph.gcp2.hexIcon;", None),
        ("shape=mxgraph.mscae.enterprise.application;", None),
    ];
    let cells: String = rows
        .iter()
        .enumerate()
        .map(|(i, (style, _))| {
            lab(
                &format!("c{i}"),
                &format!("{style}fillColor=#123456;strokeColor=#abcdef;"),
                "Label",
                (i % 10) as f64 * 100.0,
                (i / 10) as f64 * 100.0,
                60.0,
                60.0,
            )
        })
        .collect();
    let (s, _dir, result) = opened("sets.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), rows.len());
    for (shape, (style, master)) in all.iter().zip(rows) {
        assert_master_or_stand_in(doc, shape, style, master);
        if master.is_some() {
            assert_eq!(reads(doc, shape.id, "FillForegnd"), "#123456", "{style}");
            assert_eq!(reads(doc, shape.id, "LineColor"), "#abcdef", "{style}");
            assert_eq!(text(shape), "Label", "{style}");
        }
    }
    let drawn = rows.iter().filter(|(_, master)| master.is_some()).count() as u64;
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(drawn));
    assert_eq!(counted(&result, "drawio_shape_approximated"), Some(rows.len() as u64 - drawn));
    // Each is saved back as the draw.io shape it was (the icon-carrying one with its icon), and a reopen finds the same master.
    let xml = saved(doc);
    for (shape, (style, _)) in all.iter().zip(rows) {
        let id = format!("s{}", shape.id);
        for piece in style.split(';').filter(|p| p.starts_with("shape=") || p.starts_with("prIcon=")) {
            let (key, value) = piece.split_once('=').unwrap();
            assert_eq!(key_of(&xml, &id, key).as_deref(), Some(value), "{style}: {}", style_of(&xml, &id));
        }
    }
    let back = reopen(&xml);
    let again = named(&back);
    assert_eq!(again.len(), rows.len());
    for (shape, (style, master)) in again.iter().zip(rows) {
        assert_master_or_stand_in(&back, shape, style, master);
    }
}

/// For these libraries too the icon, when it is a library name with a row, wins over the shape's own row; an icon that is no library name leaves the shape's, and the icon of one
/// palette is no icon of another.
#[test]
fn dlib_r8_an_icon_of_a_set_found_by_the_lookup_order_wins_over_the_shape() {
    let styles = [
        ("shape=mxgraph.azure.laptop;resIcon=mxgraph.azure.user;", Some("cloud.user")),
        ("shape=mxgraph.azure.laptop;resIcon=user;", Some("computers.laptop")),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=mxgraph.azure.laptop;", Some("computers.laptop")),
        ("shape=mxgraph.kubernetes.icon;prIcon=mxgraph.azure.user;", Some("cloud.user")),
        ("shape=mxgraph.kubernetes.icon;prIcon=compute_engine;", None),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=pod;", None),
    ];
    let cells: String =
        styles.iter().enumerate().map(|(i, (style, _))| lab(&format!("c{i}"), style, "", i as f64 * 100.0, 0.0, 60.0, 60.0)).collect();
    let (s, _dir, _) = opened("order.drawio", &file_of(&cells));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), styles.len());
    for (shape, (style, master)) in all.iter().zip(styles) {
        assert_master_or_stand_in(doc, shape, style, master);
    }
    // A save writes each shape's own keys, and a reopen finds the same master.
    let xml = saved(doc);
    let reopened = reopen(&xml);
    let back = named(&reopened);
    for ((shape, kept), (style, master)) in all.iter().zip(&back).zip(styles) {
        let id = format!("s{}", shape.id);
        for piece in style.split(';').filter(|p| p.starts_with("shape=") || p.contains("Icon=")) {
            let (key, value) = piece.split_once('=').unwrap();
            assert_eq!(key_of(&xml, &id, key).as_deref(), Some(value), "{style}: {}", style_of(&xml, &id));
        }
        assert_eq!(kept.master.is_some(), master.is_some(), "{style}: after the save");
    }
}

/// The shapes on the first page's own list, with none of their members: a master that is a group is one of them.
fn top_level(doc: &Document) -> Vec<Arc<Shape>> {
    doc.pages.get(0).map(|p| p.shapes.iter().cloned().collect()).unwrap_or_default()
}

/// Item 2 and E2 for these libraries: a cell with members stays a group of its members with the stand-in frame, counted as approximated, and a save and a reopen keep it; the same
/// cell with no member is the master its icon names.
#[test]
fn a_group_cell_of_an_icon_set_with_members_stays_a_group_and_an_empty_one_is_the_master() {
    for (style, master) in [
        ("shape=mxgraph.kubernetes.icon;prIcon=deploy;container=1;", "kubernetes.deploy"),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=compute_engine;container=1;", "cloud-compute.virtual-machines"),
        ("shape=mxgraph.azure.virtual_network;container=1;", "cloud-networking.virtual-network"),
    ] {
        let full = [lab("g", style, "Tier", 0.0, 0.0, 200.0, 120.0), inside("m1", "g", 10.0, 30.0), inside("m2", "g", 80.0, 30.0)].concat();
        let (s, _dir, result) = opened("group.drawio", &file_of(&full));
        let doc = s.document().unwrap();
        let top = top_level(doc);
        assert_eq!(top.len(), 1, "{style}: one group on the page");
        assert_eq!(top[0].kind, ShapeType::Group, "{style}");
        assert_eq!(top[0].children.iter().count(), 2, "{style}: with its two members");
        assert!(top[0].master.is_none(), "{style}: no master, the frame is the stand-in");
        assert_eq!(counted(&result, "drawio_shape_approximated"), Some(1), "{style}");
        assert_eq!(counted(&result, "drawio_library_shape_drawn"), None, "{style}");
        let xml = saved(doc);
        let back = reopen(&xml);
        let again = top_level(&back);
        assert_eq!(again.len(), 1, "{style}: after the save");
        assert_eq!(again[0].kind, ShapeType::Group, "{style}");
        assert_eq!(again[0].children.iter().count(), 2, "{style}");
        assert!(again[0].master.is_none(), "{style}");
        // The same cell with no member.
        let (s, _dir, result) = opened("group.drawio", &file_of(&lab("g", style, "Tier", 0.0, 0.0, 200.0, 120.0)));
        let doc = s.document().unwrap();
        let all = top_level(doc);
        assert_eq!(all.len(), 1, "{style}");
        assert_master_instance(doc, &all[0], master, style);
        assert_eq!(text(&all[0]), "Tier", "{style}");
        assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1), "{style}");
        let back = reopen(&saved(doc));
        let all = top_level(&back);
        assert_eq!(all.len(), 1, "{style}");
        assert_master_instance(&back, &all[0], master, style);
    }
}

/// The style that draws a row of the icon sets: the shape alone, or for a row of `shape|icon` the shape with the key that names the icon.
fn style_of_set_row(key: &str) -> String {
    let paint = "fillColor=#123456;strokeColor=#abcdef;";
    match key.split_once('|') {
        Some((shape, icon)) => format!("shape={shape};prIcon={icon};{paint}"),
        None => format!("shape={key};{paint}"),
    }
}

/// Whether the key is one of the rows of the Kubernetes palette, the second and third cloud libraries and the management library.
fn is_icon_set_row(key: &str) -> bool {
    ["mxgraph.kubernetes.", "mxgraph.azure.", "mxgraph.gcp2.", "mxgraph.mscae."].iter().any(|begin| key.starts_with(begin))
}

/// Every row of these libraries opens as its master with the file's fill, line and label, is saved back by the names it had, and reopens as the same master.
/// The rows are read in lots so that the drawing's masters stay within the open's room.
#[test]
fn every_icon_set_row_opens_as_its_master_and_is_saved_back_by_its_names() {
    let rows: Vec<&library::Row> = library::rows().iter().filter(|r| is_icon_set_row(r.key)).collect();
    assert_eq!(rows.len(), 112, "78 of the Kubernetes palette, 23 of the second cloud library, 9 of the third and 2 of the last");
    for (lot, chunk) in rows.chunks(20).enumerate() {
        let cells: String = chunk
            .iter()
            .enumerate()
            .map(|(i, row)| lab(&format!("r{i}"), &style_of_set_row(row.key), "Label", (i % 10) as f64 * 100.0, (i / 10) as f64 * 100.0, 60.0, 60.0))
            .collect();
        let (s, _dir, _) = opened("rows.drawio", &file_of(&cells));
        let doc = s.document().unwrap();
        let all = named(doc);
        assert_eq!(all.len(), chunk.len(), "lot {lot}");
        for (shape, row) in all.iter().zip(chunk) {
            assert_master_instance(doc, shape, row.target, row.key);
            assert_eq!(reads(doc, shape.id, "FillForegnd"), "#123456", "{}", row.key);
            assert_eq!(reads(doc, shape.id, "LineColor"), "#abcdef", "{}", row.key);
            assert_eq!(text(shape), "Label", "{}", row.key);
        }
        let xml = saved(doc);
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), chunk.len(), "lot {lot} reopened");
        for ((shape, kept), row) in all.iter().zip(&again).zip(chunk) {
            let id = format!("s{}", shape.id);
            let style = style_of(&xml, &id);
            for piece in style_of_set_row(row.key).split(';').filter(|p| p.starts_with("shape=") || p.starts_with("prIcon=")) {
                let (key, value) = piece.split_once('=').unwrap();
                assert_eq!(key_of(&xml, &id, key).as_deref(), Some(value), "{}: {style}", row.key);
            }
            assert_eq!(key_of(&xml, &id, "fillColor").as_deref(), Some("#123456"), "{}: {style}", row.key);
            assert_master_instance(&back, kept, row.target, row.key);
        }
    }
}
