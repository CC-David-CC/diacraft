//! The tests of the Network family: the inventory (each spec's V1, SV1 of the brief), the units (SV2), every master's M20 vectors, the old ids, the names that must not
//! show, and (in `tests/`) the rack, the directory entries and the backbones' arms. Every check drives the commands a person's window and a program send.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use crate::Session;
use crate::stencil::{find_master, find_master_in, find_stencil};

mod arms;
mod ldap;
mod rack;
mod vectors;

use vectors::{ORDER, SIZES, VECTORS};

/// The title of each stencil, as each spec's R1 gives it.
const TITLES: [(&str, &str); 18] = [
    ("network", "Network and Peripherals"),
    ("network-3d", "Network and Peripherals - 3D"),
    ("computers", "Computers and Monitors"),
    ("computers-3d", "Computers and Monitors - 3D"),
    ("network-symbols", "Network Symbols"),
    ("network-symbols-3d", "Network Symbols - 3D"),
    ("network-locations", "Network Locations"),
    ("network-locations-3d", "Network Locations - 3D"),
    ("servers", "Servers"),
    ("servers-3d", "Servers - 3D"),
    ("detailed-network", "Detailed Network Diagram"),
    ("detailed-network-3d", "Detailed Network Diagram - 3D"),
    ("rack-servers", "Rack Mounted Servers"),
    ("rack-servers-3d", "Rack Mounted Servers - 3D"),
    ("rack-equipment", "Rack-mounted Equipment"),
    ("free-standing-equipment", "Free-standing Rack Equipment"),
    ("network-room", "Network Room Elements"),
    ("ldap", "LDAP Objects"),
];

pub(super) fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A new drawing in `units` (`us` or `metric`): the gate's region gives metric, so every test says which.
pub(super) fn drawing(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    s
}

pub(super) fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().next().unwrap().id
}

/// Drops the master `master` from `stencil` at (4, 4) and gives the new shape's id.
pub(super) fn drop_at(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    let answer = run(s, "shape.drop", json!({"stencil": stencil, "master": master, "x": x, "y": y, "page": page}));
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{master}: {answer}"))).unwrap()
}

/// The number a cell of shape `id` gives, through its master.
pub(super) fn number(s: &Session, id: u32, addr: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let page = doc.pages.iter().next()?.id;
    let at = doc.find_shape(Owner::Page(page), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?;
    found.value.cell?.value.as_ref()?.number()
}

pub(super) fn direct(s: &Session, id: u32, name: &str) -> f64 {
    number(s, id, &CellAddr::direct(name)).unwrap_or_else(|| panic!("shape {id} has no {name}"))
}

pub(super) fn user(s: &Session, id: u32, row: &str) -> Option<f64> {
    number(s, id, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
}

/// The size of shape `id` on paper, in inches: its width and height cells over the page's drawing scale.
pub(super) fn paper_size(s: &mut Session, id: u32) -> (f64, f64) {
    let k = crate::draw::units_per_inch(s.document().unwrap(), page(s));
    (direct(s, id, "Width") / k, direct(s, id, "Height").abs() / k)
}

const MM: f64 = 25.4;

#[test]
fn sv1_each_stencil_is_closed_in_a_new_drawing_and_lists_its_specs_masters_in_order_under_network() {
    let mut s = drawing("metric");
    let list = run(&mut s, "stencil.list", json!({}));
    for (id, title) in TITLES {
        let entry = list["available"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is offered"));
        assert_eq!(entry["name"], title, "{id}");
        assert_eq!(entry["category"], "Network", "{id}");
    }
    for (id, _) in TITLES {
        run(&mut s, "stencil.open", json!({"id": id}));
    }
    let list = run(&mut s, "stencil.list", json!({}));
    for (id, want) in ORDER {
        let entry = list["stencils"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is open"));
        let got: Vec<&str> = entry["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect();
        assert_eq!(got, want, "{id}: its masters, in DiaCraft's order");
    }
}

#[test]
fn sv1_each_master_is_named_as_its_spec_names_it_and_found_by_its_name_in_its_stencil() {
    for v in &VECTORS {
        let stencil = find_stencil(v.stencil).unwrap();
        let found = find_master_in(stencil, v.name).unwrap_or_else(|| panic!("{}: {} is not found by its name", v.stencil, v.name));
        assert_eq!(found.id, v.id, "{}", v.name);
        assert_eq!(found.name, v.name, "{}", v.id);
    }
}

#[test]
fn sv1_a_search_finds_masters_by_their_names_and_words() {
    let mut s = drawing("metric");
    for (text, id) in [
        ("Mainframe", "network.mainframe"),
        ("Multi-function device", "network.multi-function-device"),
        ("Wavelength-division Multiplexer", "computers.wdm"),
        ("CDDI/FDDI concentrator", "network-symbols.cddi-fddi-concentrator"),
        ("Government Building", "network-locations.government-building"),
        ("Streaming media server", "servers.streaming-media-server"),
        ("Biometric reader", "detailed-network.biometric-reader"),
        ("Cable tray/spacer", "rack-equipment.cable-tray-spacer"),
        ("Organizational unit", "ldap.organizational-unit"),
        ("datacenter", "network-locations.data-center"),
    ] {
        let found = run(&mut s, "stencil.search", json!({"text": text})).to_string();
        assert!(found.contains(id), "{text}: {found}");
    }
}

#[test]
fn neither_the_old_ids_nor_the_old_names_of_the_moved_masters_find_a_master() {
    // Nothing is owed to an older DiaCraft before 1.0.0, so a program that names an old id or an old name is told there is no such master.
    for id in [
        "computers.server",
        "computers.desktop",
        "computers.database-server",
        "computers.web-server",
        "computers.file-server",
        "computers.mail-server",
        "computers.application-server",
        "computers.print-server",
        "computers.rack-server",
        "computers.tablet",
        "computers.mobile-phone",
        "computers.telephone",
        "computers.printer",
        "computers.user",
    ] {
        assert_eq!(find_master(id).map(|m| m.id), None, "{id}");
    }
    for name in ["Desktop", "Mobile Phone", "Rack Server"] {
        assert_eq!(find_master(name).map(|m| m.id), None, "{name}");
    }
    let computers = crate::stencil::builtin_stencil("computers").unwrap();
    for name in ["Desktop", "Mobile Phone", "Rack Server", "Tablet"] {
        assert_eq!(find_master_in(computers, name).map(|m| m.id), None, "{name} in Computers and Monitors");
    }
    // A name a master shows today still finds it.
    for (key, id) in [
        ("Tablet", "office-equipment.tablet"),
        ("Server", "network.server"),
        ("Database Server", "servers.database-server"),
        ("Web Server", "servers.web-server"),
        ("Ring Network", "network.ring-network"),
        ("Wireless Access Point", "network.wireless-access-point"),
        ("network.router", "network.router"),
        ("network.comm-link", "network.comm-link"),
        ("network.link", "network.link"),
        ("network.cloud", "network.cloud"),
        ("computers.laptop", "computers.laptop"),
        ("computers.storage", "computers.storage"),
    ] {
        assert_eq!(find_master(key).map(|m| m.id), Some(id), "{key}");
    }
    // The old titles are taken for the stencils.
    assert_eq!(find_stencil("Network Devices").map(|s| s.id), Some("network"));
    assert_eq!(find_stencil("Computers and Devices").map(|s| s.id), Some("computers"));
}

#[test]
fn the_reference_names_of_the_all_in_one_computers_are_import_keys_only() {
    let mut s = drawing("metric");
    run(&mut s, "stencil.open", json!({"id": "computers-3d"}));
    let mark = concat!("i", "Mac");
    for (key, id) in [(mark, "computers-3d.all-in-one-computer"), (concat!("New i", "Mac"), "computers-3d.all-in-one-computer-2")] {
        assert_eq!(find_master(key).map(|m| m.id), Some(id), "{key}: a drawing's master maps to ours");
    }
    let list = run(&mut s, "stencil.list", json!({})).to_string();
    assert!(!list.contains(mark), "no listing names the mark");
    for text in [mark, "imac"] {
        let found = run(&mut s, "stencil.search", json!({"text": text}));
        assert!(!found.to_string().contains("all-in-one"), "{text}: {found}");
    }
    let names: Vec<&str> = VECTORS.iter().filter(|v| v.stencil == "computers-3d").map(|v| v.name).collect();
    assert!(names.contains(&"All-in-one computer") && names.contains(&"All-in-one computer 2"), "{names:?}");
}

#[test]
fn no_stencil_master_or_search_answer_holds_the_left_out_sets() {
    let mut s = drawing("metric");
    for text in ["Active Directory", "Exchange Server", "Exchange Objects"] {
        let found = run(&mut s, "stencil.search", json!({"text": text}));
        let hits: Vec<&str> = found["results"]
            .as_array()
            .map(|groups| {
                groups
                    .iter()
                    .flat_map(|group| group["masters"].as_array().map_or(&[][..], Vec::as_slice))
                    .filter_map(|master| master["id"].as_str())
                    .collect()
            })
            .unwrap_or_default();
        let ours: BTreeSet<&str> = ORDER.iter().flat_map(|(_, ids)| ids.iter().copied()).collect();
        assert!(hits.iter().all(|h| ours.contains(h)), "{text}: a search answer holds a master the left-out sets name: {hits:?}");
    }
    for (id, _) in TITLES {
        let stencil = find_stencil(id).unwrap();
        for m in stencil.masters() {
            for word in ["Active Directory", "Exchange"] {
                assert!(!m.name.contains(word), "{}: {}", m.id, m.name);
            }
        }
    }
}

#[test]
fn sv2_a_master_drops_at_its_recorded_us_size_on_a_us_page_and_at_its_metric_size_elsewhere() {
    for (id, metric, us) in &SIZES {
        let stencil = id.split_once('.').unwrap().0;
        if stencil == "rack-equipment" {
            continue;
        }
        let mut s = drawing("metric");
        let shape = drop_at(&mut s, stencil, id, 4.0, 4.0);
        let (w, h) = paper_size(&mut s, shape);
        assert!((w - metric.0 / MM).abs() < 2e-4 && (h - metric.1 / MM).abs() < 2e-4, "{id} metric: {w} x {h}, want {metric:?} mm");
        let mut s = drawing("us");
        let shape = drop_at(&mut s, stencil, id, 4.0, 4.0);
        let (w, h) = paper_size(&mut s, shape);
        let want = us.unwrap_or((metric.0 / MM, metric.1 / MM));
        assert!((w - want.0).abs() < 2e-4 && (h - want.1).abs() < 2e-4, "{id} US: {w} x {h}, want {want:?} in");
    }
}

/// The places of shape `id`'s connection points as shares of its box.
fn point_shares(s: &Session, id: u32) -> Vec<(f64, f64)> {
    let doc = s.document().unwrap();
    let page = page(s);
    let corners = crate::draw::shape_corners(doc, page, id).unwrap();
    let (x0, y0) = corners[0];
    let (ux, uy) = (corners[1].0 - x0, corners[1].1 - y0);
    let (vx, vy) = (corners[3].0 - x0, corners[3].1 - y0);
    let det = ux * vy - uy * vx;
    crate::draw::connection_points(doc, page, id)
        .iter()
        .map(|p| {
            let (dx, dy) = (p.x - x0, p.y - y0);
            (((dx * vy - dy * vx) / det * 1000.0).round() / 1000.0, ((ux * dy - uy * dx) / det * 1000.0).round() / 1000.0)
        })
        .collect()
}

#[test]
fn m20_every_master_meets_its_vectors_on_a_blank_metric_page() {
    let mut failures = Vec::new();
    for v in &VECTORS {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, v.stencil, v.id, 4.0, 4.0);
        let page = page(&s);
        if let Some((w, h)) = v.size_mm {
            let (pw, ph) = paper_size(&mut s, id);
            if (pw * MM - w).abs() > 0.02 || (ph * MM - h).abs() > 0.02 {
                failures.push(format!("{}: size {:.3} x {:.3} mm, want {w} x {h}", v.id, pw * MM, ph * MM));
            }
        }
        if let Some(length) = v.line_mm {
            let (bx, by, ex, ey) = (direct(&s, id, "BeginX"), direct(&s, id, "BeginY"), direct(&s, id, "EndX"), direct(&s, id, "EndY"));
            let got = (ex - bx).hypot(ey - by) * MM;
            if (got - length).abs() > 0.02 {
                failures.push(format!("{}: a line {got:.3} mm long, want {length}", v.id));
            }
        }
        if let Some((count, places)) = v.points {
            let got = point_shares(&s, id);
            if got.len() != count {
                failures.push(format!("{}: {} points, want {count}", v.id, got.len()));
            } else if !places.is_empty() {
                let near = got.iter().zip(places.iter()).all(|(a, b)| (a.0 - b.0).abs() < 0.002 && (a.1 - b.1).abs() < 0.002);
                if !near {
                    failures.push(format!("{}: points {got:?}, want {places:?}", v.id));
                }
            }
        }
        if let Some((count, shown, labels)) = v.data {
            let all = run(&mut s, "shapedata.list", json!({"id": id, "page": page, "hidden": true}));
            let fields = all["fields"].as_array().unwrap();
            let visible: Vec<&str> = fields.iter().filter(|f| f["invisible"] != true).map(|f| f["label"].as_str().unwrap_or("")).collect();
            if fields.len() != count || visible.len() != shown || visible != labels {
                failures.push(format!("{}: {} rows ({} shown) {visible:?}, want {count} ({shown}) {labels:?}", v.id, fields.len(), visible.len()));
            }
        }
        if let Some(menu) = v.menu {
            let answer = run(&mut s, "shape.actions", json!({"id": id, "page": page}));
            let items: Vec<&str> = answer["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap_or("")).collect();
            // A dynamic connector's route items are the window's connector menu, which every connector carries: its own Actions hold none (M11).
            let want: Vec<&str> = if menu.first() == Some(&"Right-Angle Connector") { Vec::new() } else { menu.to_vec() };
            if items != want {
                failures.push(format!("{}: menu {items:?}, want {want:?}", v.id));
            }
        }
        if let Some(count) = v.handles {
            let answer = run(&mut s, "shape.controls", json!({"id": id, "page": page}));
            let got = answer["handles"].as_array().unwrap().len();
            if got != count {
                failures.push(format!("{}: {got} control handles, want {count}", v.id));
            }
        }
        if let Some(layer) = v.layer {
            let answer = run(&mut s, "layer.list", json!({"page": page}));
            let on = answer["layers"].as_array().unwrap().iter().any(|l| l["name"] == layer && l["shapes"].as_u64().unwrap_or(0) >= 1);
            if !on {
                failures.push(format!("{}: not on the layer {layer}: {answer}", v.id));
            }
        }
    }
    assert!(failures.is_empty(), "{} of {} vectors fail:\n{}", failures.len(), VECTORS.len(), failures.join("\n"));
}

#[test]
fn each_stencil_starts_with_the_quick_shapes_its_spec_names() {
    let mut s = drawing("metric");
    let quick = |s: &mut Session, stencil: &str| -> Vec<String> {
        let answer = run(s, "stencil.quick", json!({"stencil": stencil}));
        answer["stencils"][0]["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
    };
    for (stencil, want) in [
        (
            "network",
            &[
                "network.wireless-access-point",
                "network.ring-network",
                "network.ethernet",
                "network.server",
                "network.mainframe",
                "network.router",
                "network.switch",
                "network.firewall",
            ][..],
        ),
        ("computers", &["computers.pc", "computers.virtual-pc", "computers.terminal", "computers.wdm"][..]),
        ("ldap", &["ldap.country-region", "ldap.organization", "ldap.organizational-unit", "ldap.locality", "ldap.alias", "ldap.person"][..]),
        (
            "rack-equipment",
            &[
                "rack-equipment.rack",
                "rack-equipment.cabinet",
                "rack-equipment.server",
                "rack-equipment.raid-array",
                "rack-equipment.router-1",
                "rack-equipment.switch",
            ][..],
        ),
    ] {
        run(&mut s, "stencil.open", json!({"id": stencil}));
        assert_eq!(quick(&mut s, stencil), want, "{stencil}");
    }
}

#[test]
fn a_drop_by_a_program_opens_no_dialog_and_each_drop_is_one_undo_step() {
    for (id, _) in TITLES {
        let stencil = find_stencil(id).unwrap();
        let mut s = drawing("metric");
        for (n, m) in stencil.listed().enumerate() {
            let before = s.history().map_or(0, |h| h.undo_len());
            let page = page(&s);
            let answer =
                run(&mut s, "shape.drop", json!({"stencil": id, "master": m.id, "x": 1.0 + (n % 8) as f64, "y": 1.0 + (n / 8) as f64, "page": page}));
            assert!(answer.get("dialog").is_none_or(Value::is_null), "{}: {answer}", m.id);
            assert_eq!(s.history().map_or(0, |h| h.undo_len()), before + 1, "{}", m.id);
        }
    }
}
