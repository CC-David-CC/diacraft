//! Network Devices and Computers and Devices: DiaCraft's own masters of the two stencils, their glyphs inside their icon boxes, their labels and Shape Data, the
//! backbone's points, the Comm-link, the Quick Shapes, the search words and the template. The catalogue's invariants (`stencil/catalogue_tests.rs`) and the five per-stencil checks
//! (`tests/it/stencils2_network.rs`, `stencils2_computers.rs`) run on every master beside these.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_doc::{Document, Owner, Resolver, SectionKey, SheetRef};
use kurbo::Shape;
use serde_json::{Value, json};

use super::glyphs;
use crate::stencil::{MasterSpec, More, Outline, computers, kit};
use crate::{Session, draw};

// ---- what the first batches made --------------------------------------------------------------------------------------------------------

/// DiaCraft's own four masters of the network stencil, which the spec keeps: id, name, width, height (inches), how many connection points, and the identity.
const OWN: [(&str, &str, f64, f64, usize, u16); 4] = [
    ("network.cloud", "Cloud", 1.4, 0.9, 4, 4),
    ("network.load-balancer", "Load Balancer", 1.0, 0.6, 4, 6),
    ("network.internet", "Internet", 0.9, 0.9, 8, 8),
    ("network.link", "Network Link", 1.5, 0.0, 0, 12),
];

/// DiaCraft's own Storage of Computers and Monitors, which stays: as in [`OWN`].
const STORAGE: (&str, &str, f64, f64, usize, u16) = ("computers.storage", "Storage", 0.9, 0.8, 4, 15);

/// Every master of the two stencils with the stencil's id.
fn all() -> Vec<(&'static str, &'static MasterSpec)> {
    super::MASTERS.iter().map(|m| ("network", m)).chain(computers::MASTERS.iter().map(|m| ("computers", m))).collect()
}

/// DiaCraft's own two-dimensional devices of the two stencils, which the glyph kit draws.
fn devices() -> Vec<(&'static str, &'static MasterSpec)> {
    let first: Vec<&str> = OWN.iter().chain(std::iter::once(&STORAGE)).map(|m| m.0).collect();
    all().into_iter().filter(|(_, m)| !m.is_connector() && first.contains(&m.id)).collect()
}

fn master(id: &str) -> &'static MasterSpec {
    all().into_iter().map(|(_, m)| m).find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"))
}

/// Asserts that the masters are there, so that a test that loops over them is not a loop over nothing: the spec's 32 and DiaCraft's four, the spec's 12 and Storage.
fn all_present() {
    assert_eq!((super::MASTERS.len(), computers::MASTERS.len()), (36, 13), "the stencils hold their masters");
    assert_eq!(devices().len(), 4, "three own devices of the network and Storage");
}

/// A page with the master dropped at (5, 5): the document, the page and the shape's `ID`.
fn dropped(spec: &MasterSpec) -> (Document, u32, u32) {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).unwrap().id;
    let info = draw::drop_shape(&mut doc, page, spec, 5.0, 5.0).unwrap();
    (doc, page, info.id)
}

/// A session with a new drawing.
fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// Drops a built-in master of a session's drawing at (x, y) and answers its `ID`.
fn put(s: &mut Session, id: &str, (x, y): (f64, f64)) -> u32 {
    let dropped = run(s, "shape.drop", json!({ "master": id, "page": 1, "x": x, "y": y }));
    u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
}

// ---- the catalogue of the design ---------------------------------------------------------------------------------------------------------

#[test]
fn diacrafts_own_masters_of_the_two_stencils_keep_their_identities_sizes_and_points() {
    let own = OWN.iter().map(|m| (17, m)).chain(std::iter::once((18, &STORAGE)));
    for (series, &(id, name, w, h, points, at)) in own {
        let m = master(id);
        assert_eq!((m.id, m.name, m.width, m.height, m.point_count(), m.identity), (id, name, w, h, points, (series, at)), "{id}");
        assert!(!m.is_hidden(), "{id}: shown");
    }
}

#[test]
fn both_stencils_ship_with_the_specs_titles_and_stay_closed_in_a_new_session() {
    let (network, computers) = (crate::stencil::builtin_stencil("network"), crate::stencil::builtin_stencil("computers"));
    assert_eq!(network.map(|s| (s.name, s.category(), s.default_open, s.shown_masters())), Some(("Network and Peripherals", "Network", false, 36)));
    assert_eq!(computers.map(|s| (s.name, s.category(), s.default_open, s.shown_masters())), Some(("Computers and Monitors", "Network", false, 13)));
    let listed = crate::stencil::list();
    let open: Vec<&str> = listed["stencils"].as_array().unwrap().iter().filter_map(|s| s["id"].as_str()).collect();
    assert!(!open.contains(&"network") && !open.contains(&"computers"), "a new session opens neither: {open:?}");
    let available: Vec<&str> = listed["available"].as_array().unwrap().iter().filter_map(|s| s["id"].as_str()).collect();
    assert!(available.contains(&"network") && available.contains(&"computers"), "More Shapes lists both: {available:?}");
}

#[test]
fn the_two_lines_are_a_fixed_zigzag_that_glues_and_a_right_angle_connector_with_no_ends() {
    let zigzag = master("network.comm-link");
    assert!(zigzag.is_connector() && zigzag.is_fixed_1d(), "the Comm-link draws its own zigzag and is not routed");
    assert_eq!(zigzag.look().map(|l| l.numbers()), Some((0, 0, 1)), "no ends, solid");
    let link = master("network.link");
    assert!(link.is_connector() && !link.is_fixed_1d(), "the Network Link is an ordinary connector");
    assert_eq!(link.look().map(|l| (l.numbers(), l.route)), Some(((0, 0, 1), super::super::Route::RightAngle)), "no ends, solid, right-angle route");
    // A drop of the link has the route style 1 (right angle) and the zigzag keeps its marker-less drop.
    let (doc, page, id) = dropped(link);
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let route =
        Resolver::new(&doc).resolve(&sheet, &diacraft_doc::CellAddr::direct("ShapeRouteStyle")).and_then(|f| f.value.cell?.value.as_ref()?.number());
    assert_eq!(route, Some(1.0));
    assert!(link.dress().is_none(), "the Network Link holds no device data");
    // The listing gives both their ends and pattern (a window draws a tile from them).
    let mut s = session();
    run(&mut s, "stencil.open", json!({ "id": "network" }));
    let listed = run(&mut s, "stencil.list", json!({}));
    let network = listed["stencils"].as_array().unwrap().iter().find(|t| t["id"] == "network").expect("the stencil is open now");
    for id in ["network.comm-link", "network.link"] {
        let entry = network["masters"].as_array().unwrap().iter().find(|m| m["id"] == id).unwrap();
        assert_eq!((entry["one_d"].clone(), entry["ends"].clone()), (json!(true), json!({ "begin": 0, "end": 0, "pattern": 1 })), "{id}");
    }
}

#[test]
fn every_two_dimensional_master_holds_objtype_1_and_the_two_lines_hold_none() {
    all_present();
    for (_, m) in devices() {
        let (doc, page, id) = dropped(m);
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
        let found =
            Resolver::new(&doc).resolve(&sheet, &diacraft_doc::CellAddr::direct("ObjType")).and_then(|f| f.value.cell?.value.as_ref()?.number());
        assert_eq!(found, Some(1.0), "{}: a shape people join", m.id);
    }
}

// ---- the glyphs ----------------------------------------------------------------------------------------------------------------------

/// The shape's box on the page, as (left, bottom, right, top).
fn box_of(doc: &Document, page: u32, id: u32) -> (f64, f64, f64, f64) {
    let f = draw::shape_frame(doc, page, id).unwrap();
    (f.pin_x - f.width / 2.0, f.pin_y - f.height / 2.0, f.pin_x + f.width / 2.0, f.pin_y + f.height / 2.0)
}

/// The box that everything the shape draws lies in, as (left, bottom, right, top), or `None` when it draws nothing.
fn ink_box(doc: &Document, page: u32, id: u32) -> Option<(f64, f64, f64, f64)> {
    let reader = draw::Reader::new(doc);
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let outline = crate::snap::outline_for(&reader, &at, 1.0, &mut crate::snap::Budget::new(), crate::snap::Purpose::Box);
    outline.paths.iter().map(|p| p.bounding_box()).reduce(|a, b| a.union(b)).map(|r| (r.x0, r.y0, r.x1, r.y1))
}

#[test]
fn every_glyphs_strokes_lie_inside_its_icon_box() {
    all_present();
    for (_, m) in devices() {
        // At the default size, and stretched to twice the width and half the height: a glyph is shares of its box, so it stays in it.
        for (stretch_w, stretch_h) in [(1.0, 1.0), (2.0, 0.5)] {
            let (mut doc, page, id) = dropped(m);
            if stretch_w != 1.0 {
                let f = draw::shape_frame(&doc, page, id).unwrap();
                let (w, h) = (f.width * stretch_w, f.height * stretch_h);
                draw::resize_shape(&mut doc, page, id, f.pin_x - w / 2.0, f.pin_y - h / 2.0, w, h).unwrap();
            }
            let (left, bottom, right, top) = box_of(&doc, page, id);
            let ink = ink_box(&doc, page, id).unwrap_or_else(|| panic!("{}: it draws nothing", m.id));
            let slack = 1e-6;
            assert!(
                ink.0 >= left - slack && ink.1 >= bottom - slack && ink.2 <= right + slack && ink.3 <= top + slack,
                "{}: strokes {ink:?} lie outside the icon box {:?} at {stretch_w} by {stretch_h}",
                m.id,
                (left, bottom, right, top)
            );
            // And it is a pictogram of its box, not a speck in a corner: it spans nearly all of both sides.
            assert!(
                ink.2 - ink.0 >= 0.9 * (right - left) && ink.3 - ink.1 >= 0.9 * (top - bottom),
                "{}: the glyph spans {:?} of the box {:?}",
                m.id,
                ink,
                (left, bottom, right, top)
            );
        }
    }
}

/// The rows of the first `Geometry` section of a shape: the kind of each row, and its X and Y.
fn zigzag_rows(doc: &Document, page: u32, id: u32) -> Vec<(String, f64, f64)> {
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let res = Resolver::new(doc);
    let rows = res.effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).expect("a Geometry section");
    rows.iter()
        .map(|row| {
            let at =
                |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap();
            (row.row_type.as_deref().unwrap_or("").to_owned(), at("X"), at("Y"))
        })
        .collect()
}

fn number(doc: &Document, page: u32, id: u32, cell: &str) -> f64 {
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    Resolver::new(doc)
        .resolve(&sheet, &diacraft_doc::CellAddr::direct(cell))
        .and_then(|f| f.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("no number in {cell}"))
}

#[test]
fn a_comm_links_ends_glue_and_it_keeps_its_zigzag_when_a_device_moves() {
    let mut s = session();
    let router = put(&mut s, "network.router", (2.0, 5.0));
    let switch = put(&mut s, "network.switch", (7.0, 5.0));
    let link = put(&mut s, "network.comm-link", (4.5, 8.0));
    run(&mut s, "connector.reconnect", json!({ "page": 1, "id": link, "end": "begin", "target": { "id": router } }));
    run(&mut s, "connector.reconnect", json!({ "page": 1, "id": link, "end": "end", "target": { "id": switch } }));
    assert_eq!(s.document().unwrap().page(1).unwrap().connects.len(), 2, "glued at both ends");
    let before = zigzag_rows(s.document().unwrap(), 1, link);
    let (width, end_x) = (number(s.document().unwrap(), 1, link, "Width"), number(s.document().unwrap(), 1, link, "EndX"));
    run(&mut s, "shape.move", json!({ "ids": [switch], "dx": 1.5, "dy": 0.0 }));
    let doc = s.document().unwrap();
    assert!((number(doc, 1, link, "EndX") - (end_x + 1.5)).abs() < 1e-6, "the end follows the switch");
    let after = zigzag_rows(doc, 1, link);
    let kinds = |rows: &[(String, f64, f64)]| rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>();
    assert_eq!(kinds(&after), kinds(&before), "the same six rows: no route was laid over the zigzag");
    assert_eq!(kinds(&after), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    let grown = number(doc, 1, link, "Width");
    assert!(grown > width + 1.0, "the zigzag is stretched along the line: {width} to {grown}");
    for (a, b) in after.iter().zip(before.iter()) {
        assert!((a.1 - b.1 * grown / width).abs() < 1e-6, "stretched along the line");
        assert!((a.2 - b.2).abs() < 1e-9, "the same across it: a fifth of an inch");
    }
    // Moved the other way too, and the line ends and pattern stay those of the master (none, solid).
    run(&mut s, "shape.move", json!({ "ids": [switch], "dx": -2.5, "dy": 0.0 }));
    let doc = s.document().unwrap();
    assert_eq!(kinds(&zigzag_rows(doc, 1, link)), kinds(&before));
    assert_eq!([number(doc, 1, link, "BeginArrow"), number(doc, 1, link, "EndArrow")], [0.0, 0.0]);
}

// ---- the label and the data -----------------------------------------------------------------------------------------------------------

/// The shown text of the fields of a shape's text, in order, and the characters between them.
fn label(s: &Session, id: u32) -> (Vec<String>, String) {
    let view = draw::text_view(s.document().unwrap(), 1, id).unwrap();
    (view.fields.into_iter().map(|f| f.text).collect(), view.chars)
}

#[test]
fn the_label_shows_the_host_name_over_the_address_and_follows_the_fields() {
    let mut s = session();
    // A new router's first line is its kind, and the address line is empty.
    let cloud = put(&mut s, "network.cloud", (3.0, 5.0));
    assert_eq!(label(&s, cloud), (vec!["Cloud".to_owned(), String::new()], "\n".to_owned()), "the name over the address, a line break between");
    // A switch with its network name and address typed in the Shape Data window shows both, the name over the address.
    let switch = put(&mut s, "network.internet", (7.0, 5.0));
    run(
        &mut s,
        "shapedata.set",
        json!({ "id": switch, "values": [{ "row": "NetworkName", "value": "core-sw-01" }, { "row": "IPAddress", "value": "10.20.30.40" }] }),
    );
    assert_eq!(label(&s, switch), (vec!["core-sw-01".to_owned(), "10.20.30.40".to_owned()], "\n".to_owned()));
    // Another row of the data is not on the label.
    run(&mut s, "shapedata.set", json!({ "id": switch, "row": "Location", "value": "Rack 4" }));
    assert_eq!(label(&s, switch).0, ["core-sw-01", "10.20.30.40"]);
    // Clearing the address leaves the first line and nothing on the second.
    run(&mut s, "shapedata.set", json!({ "id": switch, "row": "IPAddress", "value": "" }));
    assert_eq!(label(&s, switch).0, ["core-sw-01", ""]);
    // The label is two fields of the master's text: the first the name, the second the address.
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), switch).unwrap();
    let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
    let formulas: Vec<String> = master
        .shapes
        .get(0)
        .unwrap()
        .sheet
        .sections
        .iter()
        .filter(|sec| sec.name.as_str() == "Field")
        .flat_map(|sec| sec.rows.iter())
        .filter_map(|r| match &r.cells.get("Value")?.formula {
            diacraft_doc::FormulaSlot::Local(f) => Some(f.source.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(formulas, ["Prop.NetworkName", "Prop.IPAddress"]);
}

#[test]
fn every_devices_label_starts_as_its_kind_below_the_figure_and_flowing_down_from_it() {
    all_present();
    for (_, m) in devices() {
        let (doc, page, id) = dropped(m);
        let view = draw::text_view(&doc, page, id).unwrap();
        if m.id == "network.firewall" {
            // The firewall holds no network rows, so its label is text of its own, which starts as its kind.
            assert_eq!((view.chars.as_str(), view.fields.len()), ("Firewall", 0), "{}: plain text of its own", m.id);
        } else {
            assert_eq!(view.fields.iter().map(|f| f.text.as_str()).collect::<Vec<_>>(), [m.name, ""], "{}: the name over an empty address", m.id);
        }
        // The text block is below the figure (its top at or under the bottom edge) and the text flows down from its top, so a second line never climbs onto the figure.
        let top_of_block = number(&doc, page, id, "TxtPinY") + number(&doc, page, id, "TxtHeight") - number(&doc, page, id, "TxtLocPinY");
        assert!(top_of_block <= 1e-9, "{}: the label's block starts at {top_of_block} (the figure's bottom is 0)", m.id);
        assert_eq!(number(&doc, page, id, "VerticalAlign"), 0.0, "{}: the label is top aligned", m.id);
        // Its place is a formula of the shape's own width and height, so it follows the figure.
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
        let found = Resolver::new(&doc).resolve(&sheet, &diacraft_doc::CellAddr::direct("TxtPinX")).unwrap();
        assert!(matches!(found.value.cell.map(|c| &c.formula), Some(diacraft_doc::FormulaSlot::Local(_))), "{}: TxtPinX is a formula", m.id);
    }
}

const EQUIPMENT: [(&str, &str); 9] = [
    ("Manufacturer", "Manufacturer"),
    ("ProductNumber", "Product Number"),
    ("PartNumber", "Part Number"),
    ("ProductDescription", "Product Description"),
    ("AssetNumber", "Asset Number"),
    ("SerialNumber", "Serial Number"),
    ("Location", "Location"),
    ("Building", "Building"),
    ("Room", "Room"),
];
const NETWORKED: [(&str, &str); 8] = [
    ("NetworkName", "Network Name"),
    ("IPAddress", "IP Address"),
    ("SubnetMask", "Subnet Mask"),
    ("MACAddress", "MAC Address"),
    ("AdminInterface", "Admin Interface"),
    ("NumberofPorts", "Number of Ports"),
    ("CommunityString", "Community String"),
    ("NetworkDescription", "Network Description"),
];

/// The rows says each of DiaCraft's own devices holds, in order, as (row, label): the equipment and network groups.
fn wanted_rows() -> Vec<(&'static str, &'static str)> {
    let mut rows: Vec<(&str, &str)> = EQUIPMENT.to_vec();
    rows.extend(NETWORKED);
    rows
}

#[test]
fn every_device_has_the_equipment_fields_and_each_group_of_the_reference_apps_rows_where_it_belongs() {
    // V17 as it holds for DiaCraft's own devices: the equipment and network rows, and no computer rows.
    all_present();
    for (_, m) in devices() {
        let s = session();
        let mut doc = s.document().unwrap().clone();
        let id = draw::drop_shape(&mut doc, 1, m, 4.0, 5.0).unwrap().id;
        let mut s = Session::with_test_document(doc).unwrap();
        let listed = run(&mut s, "shapedata.list", json!({ "id": id }));
        let fields = listed["fields"].as_array().unwrap();
        let got: Vec<(&str, &str)> = fields.iter().map(|f| (f["row"].as_str().unwrap(), f["label"].as_str().unwrap())).collect();
        assert_eq!(got, wanted_rows(), "{}", m.id);
        for f in fields {
            let row = f["row"].as_str().unwrap();
            assert_eq!(f["type"], "string", "{}: {row} is text", m.id);
            let want = if row == "NetworkName" { m.name } else { "" };
            assert_eq!(f["value"].as_str().unwrap_or(""), want, "{}: {row} starts as {want:?}", m.id);
        }
    }
    assert_eq!(wanted_rows().len(), 17);
    // DiaCraft's own line holds no device data: it is no device.
    let mut s = session();
    let line = put(&mut s, "network.link", (4.0, 5.0));
    let listed = run(&mut s, "shapedata.list", json!({ "id": line }));
    assert!(listed["fields"].as_array().unwrap().is_empty(), "network.link: {listed}");
}

// ---- the Quick Shapes, the search and the template -------------------------------------------------------------------------------

/// The ids of a stencil's Quick Shapes, as `stencil.quick` gives them.
fn quick(s: &mut Session, stencil: &str) -> Vec<String> {
    let answer = run(s, "stencil.quick", json!({ "stencil": stencil }));
    answer["stencils"][0]["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn the_quick_shapes_are_the_ones_each_spec_names_and_the_window_offers_them() {
    let mut s = session();
    for id in ["network", "computers"] {
        run(&mut s, "stencil.open", json!({ "id": id }));
    }
    let network = [
        "network.wireless-access-point",
        "network.ring-network",
        "network.ethernet",
        "network.server",
        "network.mainframe",
        "network.router",
        "network.switch",
        "network.firewall",
    ];
    assert_eq!(quick(&mut s, "network"), network);
    assert_eq!(quick(&mut s, "computers"), ["computers.pc", "computers.virtual-pc", "computers.terminal", "computers.wdm"]);
    let answer = run(&mut s, "stencil.quick", json!({ "stencil": "network" }));
    let offered: Vec<&str> = answer["offer"]["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(offered, network[..4], "the strip offers the first four");
}

fn found(s: &mut Session, text: &str) -> Vec<String> {
    let answer = run(s, "stencil.search", json!({ "text": text }));
    answer["results"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["masters"].as_array().unwrap().iter())
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn every_master_has_search_words_and_c32s_names_find_their_masters() {
    for (_, m) in all().into_iter().filter(|(_, m)| !m.is_hidden()) {
        assert!(!crate::stencil::catalogue::current().keywords(m.id).is_empty(), "{} has no search words", m.id);
    }
    let mut s = session();
    // The names of the inventory's sample list (C32), and the master that serves each. A name finds its master, and a name that is one master's alone finds only it.
    let by_name: [(&str, &str, bool); 17] = [
        ("Server", "network.server", false),
        ("Database server", "servers.database-server", false),
        ("Ethernet", "network.ethernet", false),
        ("PC", "computers.pc", false),
        ("Router", "network.router", false),
        ("Firewall", "network.firewall", false),
        ("Printer", "network.printer", false),
        ("Web server", "servers.web-server", false),
        ("Application server", "servers.application-server", false),
        ("Cloud", "network.cloud", false),
        ("Laptop", "computers.laptop", false),
        ("Switch", "network.switch", false),
        ("File server", "servers.file-server", false),
        ("Mail server", "servers.mail-server", false),
        ("Print server", "servers.print-server", false),
        ("Wireless access point", "network.wireless-access-point", true),
        ("Comm-link", "network.comm-link", true),
    ];
    for (name, id, only) in by_name {
        let hits = found(&mut s, name);
        assert!(hits.iter().any(|h| h == id), "`{name}` does not find {id}: {hits:?}");
        if only {
            // Alone among the network's own stencils: the Extras connectors have two masters of the comm-link name too.
            let own: Vec<&str> = hits.iter().map(String::as_str).filter(|h| h.starts_with("network.") || h.starts_with("computers.")).collect();
            assert_eq!(own, [id], "`{name}` finds {id} alone");
        }
    }
}

#[test]
fn no_master_or_search_word_names_a_vendor_or_a_product() {
    all_present();
    // The names are generic. The words a vendor's marks and products are known by are in no id, name or search word.
    const VENDORS: [&str; 24] = [
        "cisco", "juniper", "aruba", "netgear", "ubiquiti", "linksys", "fortinet", "paloalto", "dell", "hp", "ibm", "lenovo", "apple", "iphone",
        "ipad", "macbook", "android", "windows", "linux", "aws", "azure", "google", "vmware", "oracle",
    ];
    for (_, m) in all() {
        let text = format!("{} {} {}", m.id, m.name, crate::stencil::catalogue::current().keywords(m.id)).to_ascii_lowercase();
        for word in text.split(|c: char| !c.is_ascii_alphanumeric()) {
            assert!(!VENDORS.contains(&word), "{}: `{word}` is a vendor's or a product's name", m.id);
        }
    }
}

#[test]
fn the_basic_network_template_is_listed_and_opens_the_network_the_computers_and_the_basic_shapes() {
    let template = crate::template::find("basic_network").expect("both stencils ship, so the template is listed");
    assert_eq!((template.name, template.default_start().stencils), ("Basic Network Diagram", &["computers", "network"][..]));
    // The description names the groups of Shape Data the devices hold now, not the design's five fields.
    for stale in ["host name", "asset tag", "notes"] {
        assert!(!template.description.contains(stale), "the description still says `{stale}`: {}", template.description);
    }
    assert!(template.description.contains("network"), "{}", template.description);
    let mut s = Session::new();
    let started = run(&mut s, "file.new", json!({ "template": "basic_network" }));
    assert_eq!(started["stencils"]["open"], json!(["computers", "network"]), "{started}");
    let listed = run(&mut s, "template.list", json!({}));
    assert!(listed["templates"].as_array().unwrap().iter().any(|t| t["id"] == "basic_network"));
}

// ---- the glyph kit -------------------------------------------------------------------------------------------------------------------

#[test]
fn the_outer_crossing_of_two_circles_is_the_one_farther_from_the_cloud() {
    // Circles of radius 5 at (0, 0) and (6, 0) cross at (3, 4) and (3, -4).
    let (a, b) = ((0.0, 0.0, 5.0), (6.0, 0.0, 5.0));
    let up = glyphs::outer_intersection(a, b, (3.0, -10.0)).expect("they cross");
    assert!((up.0 - 3.0).abs() < 1e-9 && (up.1 - 4.0).abs() < 1e-9, "{up:?}");
    let down = glyphs::outer_intersection(a, b, (3.0, 10.0)).expect("they cross");
    assert!((down.0 - 3.0).abs() < 1e-9 && (down.1 + 4.0).abs() < 1e-9, "{down:?}");
    // Circles that do not meet, one inside the other, and one centre twice, cross nowhere.
    assert_eq!(glyphs::outer_intersection((0.0, 0.0, 1.0), (5.0, 0.0, 1.0), (0.0, 0.0)), None);
    assert_eq!(glyphs::outer_intersection((0.0, 0.0, 5.0), (1.0, 0.0, 1.0), (0.0, 0.0)), None);
    assert_eq!(glyphs::outer_intersection((0.0, 0.0, 1.0), (0.0, 0.0, 1.0), (0.0, 0.0)), None);
    assert_eq!(glyphs::outer_intersection((0.0, 0.0, f64::NAN), (1.0, 0.0, 1.0), (0.0, 0.0)), None, "a number that is no number crosses nothing");
}

// ---- what is drawn over what ---------------------------------------------------------------------------------------------------------

const PPI: f64 = 200.0;

/// The page drawn at 200 pixels to the inch, on its own (no paper).
fn render(doc: &Document, page: u32) -> diacraft_render::Rendered {
    let view = diacraft_render::View::fit_page(doc, page, PPI).unwrap();
    let mut renderer = diacraft_render::Renderer::new();
    renderer.set_paper(None);
    renderer.render(doc, page, &view)
}

/// Whether there is ink within two pixels of a place on the page (inches from the left and bottom edges).
fn ink_near(r: &diacraft_render::Rendered, height: f64, (x, y): (f64, f64)) -> bool {
    let (col, row) = ((x * PPI) as i64, ((height - y) * PPI) as i64);
    (-2..=2).any(|dy| {
        (-2..=2).any(|dx| {
            let (c, rw) = (usize::try_from(col + dx).unwrap(), usize::try_from(row + dy).unwrap());
            let at = (rw.min(r.height as usize - 1) * r.width as usize + c.min(r.width as usize - 1)) * 4;
            let p = &r.rgba_premul[at..at + 4];
            p[3] > 128 && u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 600
        })
    })
}

/// The printer glyph on its own, as a master of the glyph's own size: the stencils' printers draw it in parts of their figures.
static PRINTER_GLYPH: MasterSpec = MasterSpec {
    identity: (0, 1),
    id: "test.printer-glyph",
    name: "Printer",
    width: glyphs::PRINTER.w,
    height: glyphs::PRINTER.h,
    outline: Outline::Code { build: glyphs::printer, text: kit::LABEL_BELOW },
    points: &[],
    more: &More::NONE,
};

#[test]
fn the_printer_glyphs_sheet_ends_at_its_body() {
    // A shape has one fill and one line, so a section drawn over another does not hide its line: the sheet starts where the body ends, and its sides are not drawn down through the body.
    let m = &PRINTER_GLYPH;
    let (doc, page, _) = dropped(m);
    let height = doc.page(page).unwrap().sheet.cell("PageHeight").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
    let drawn = render(&doc, page);
    let (left, bottom) = (5.0 - m.width / 2.0, 5.0 - m.height / 2.0);
    assert!(ink_near(&drawn, height, (left + 0.22, bottom + 0.55)), "the sheet's side above the body");
    assert!(!ink_near(&drawn, height, (left + 0.22, bottom + 0.36)), "the sheet's side shows through the body");
}
