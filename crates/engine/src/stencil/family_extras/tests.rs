//! The 107 masters of the Connectors and Callouts stencils (and `callouts.md`). Each master is built as a drawing builds it and held to
//! its M20 vector (`facts.rs`, read from the specs by a script, so the tables of the family are not what the expected values come from): the length of a link or the box of a shape, its
//! connection points and handles, its shown shortcut-menu items, its Shape Data and its locks. Every formula of every master also parses, holds a value that is no error, and is what a
//! recalculation gives, and every path that fills closes.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, ShapeRef, SheetRef};

use super::super::catalogue_tests::{assert_formulas_hold, assert_paths_close};
use super::super::meta::Points;
use super::super::{MasterSpec, Units, build_master_in};
use super::plan::Effect;
use super::{callouts, connectors, drop_vector, keywords, row_of};
use crate::draw::actions::{Behaviour, Dialog};

/// The M20 vector of one master.
pub(super) struct Fact {
    pub id: &'static str,
    /// A link: the distance from its begin to its end, in millimetres.
    pub long_mm: Option<f64>,
    /// A two-dimensional master: its width and height, in millimetres.
    pub box_mm: Option<(f64, f64)>,
    pub points: usize,
    /// The first connection point, as shares of the box.
    pub first_point: Option<(f64, f64)>,
    pub handles: usize,
    /// The shortcut-menu items shown, and the first one's words.
    pub menu: Option<(usize, &'static str)>,
    /// The Shape Data rows: label and value on drop.
    pub data: &'static [(&'static str, &'static str)],
    /// The locks that are on.
    pub locks: &'static [&'static str],
}

mod facts;

const MM: f64 = 25.4;
/// The values the specs give are rounded to a hundredth of a millimetre.
const NEAR_MM: f64 = 0.006;
const ERRORS: [&str; 7] = ["#VALUE!", "#REF!", "#DIV/0!", "#NUM!", "#NAME?", "#N/A", "#NULL!"];

fn masters() -> Vec<&'static MasterSpec> {
    connectors::MASTERS.iter().chain(callouts::MASTERS.iter()).collect()
}

fn vector_of(spec: &MasterSpec) -> &'static Fact {
    facts::CONNECTORS.iter().chain(facts::CALLOUTS.iter()).find(|f| f.id == spec.id).unwrap_or_else(|| panic!("no vector for {}", spec.id))
}

/// A blank document that holds the master `spec` describes, built for pages of `units` under the `ID` 1.
fn built(spec: &MasterSpec, units: Units) -> Document {
    let mut doc = Document::new_blank();
    doc.add_master(build_master_in(spec, 1, units)).unwrap();
    doc
}

/// The cells of the master's one shape, read as a drawing reads them.
struct Sheet<'a> {
    doc: &'a Document,
    at: SheetRef,
    id: &'static str,
}

impl<'a> Sheet<'a> {
    fn of(doc: &'a Document, id: &'static str) -> Sheet<'a> {
        Sheet { doc, at: SheetRef::Shape(ShapeRef::top(Owner::Master(1), 0)), id }
    }

    fn text(&self, addr: &CellAddr) -> Option<String> {
        let resolved = Resolver::new(self.doc).resolve(&self.at, addr)?;
        resolved.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
    }

    fn number(&self, addr: &CellAddr) -> Option<f64> {
        let resolved = Resolver::new(self.doc).resolve(&self.at, addr)?;
        resolved.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())
    }

    fn cell(&self, name: &str) -> f64 {
        self.number(&CellAddr::direct(name)).unwrap_or_else(|| panic!("{}: no number in {name}", self.id))
    }

    /// The keys of the rows of a section.
    fn rows(&self, section: &str) -> Vec<diacraft_doc::RowKey> {
        Resolver::new(self.doc)
            .effective_rows(&self.at, &SectionKey::new(section, None))
            .map_or_else(Vec::new, |rows| rows.iter().map(|r| r.key.clone()).collect())
    }
}

#[test]
fn every_vector_is_a_master_and_every_master_has_one() {
    assert_eq!((connectors::MASTERS.len(), callouts::MASTERS.len()), (69, 38));
    let mut ids: Vec<&str> = masters().iter().map(|m| m.id).collect();
    for spec in masters() {
        assert_eq!(vector_of(spec).id, spec.id);
        assert!(row_of(spec).is_some(), "{}: no row", spec.id);
        assert!(!keywords(spec.id).is_empty(), "{}: no search words", spec.id);
    }
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 107, "the ids differ");
    for (ordinal, spec) in connectors::MASTERS.iter().enumerate() {
        assert_eq!(spec.identity, (352, u16::try_from(ordinal + 1).unwrap()), "{}", spec.id);
    }
    for (ordinal, spec) in callouts::MASTERS.iter().enumerate() {
        assert_eq!(spec.identity, (353, u16::try_from(ordinal + 1).unwrap()), "{}", spec.id);
    }
    for id in crate::stencil::hooks::blocks::SHARED_WITH_BLOCKS {
        assert!(connectors::MASTERS.iter().any(|m| m.id == id), "{id} is shared with Blocks and no connector");
    }
}

#[test]
fn every_master_is_as_long_or_as_big_as_its_vector_says() {
    for spec in masters() {
        let doc = built(spec, Units::Metric);
        let sheet = Sheet::of(&doc, spec.id);
        let fact = vector_of(spec);
        if let Some(long) = fact.long_mm {
            let (dx, dy) = (sheet.cell("EndX") - sheet.cell("BeginX"), sheet.cell("EndY") - sheet.cell("BeginY"));
            let found = dx.hypot(dy) * MM;
            assert!((found - long).abs() < NEAR_MM, "{}: {found} mm long, {long} wanted", spec.id);
        }
        if let Some((width, height)) = fact.box_mm {
            let found = (sheet.cell("Width") * MM, sheet.cell("Height") * MM);
            assert!((found.0 - width).abs() < NEAR_MM && (found.1 - height).abs() < NEAR_MM, "{}: {found:?} mm", spec.id);
            assert!(sheet.number(&CellAddr::direct("BeginX")).is_none(), "{}: a box has no ends", spec.id);
        }
    }
}

#[test]
fn every_master_has_the_points_and_handles_its_vector_says() {
    let mut wrong = Vec::new();
    for spec in masters() {
        let doc = built(spec, Units::Metric);
        let sheet = Sheet::of(&doc, spec.id);
        let fact = vector_of(spec);
        let points = sheet.rows("Connection");
        let handles = sheet.rows("Control");
        if (points.len(), handles.len()) != (fact.points, fact.handles) {
            wrong.push(format!("{}: {} points and {} handles, {} and {} wanted", spec.id, points.len(), handles.len(), fact.points, fact.handles));
        }
        assert_eq!(spec.points.len(), fact.points, "{}: the preview counts the same points", spec.id);
        if let (Some((fx, fy)), Some(first)) = (fact.first_point, points.first()) {
            let at = |cell: &str| sheet.number(&CellAddr::in_row("Connection", None, first.clone(), cell)).unwrap();
            let found = (at("X") / sheet.cell("Width"), at("Y") / sheet.cell("Height"));
            assert!((found.0 - fx).abs() < 1e-3 && (found.1 - fy).abs() < 1e-3, "{}: the first point is at {found:?}", spec.id);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_master_shows_the_menu_items_and_shape_data_its_vector_says() {
    for spec in masters() {
        let doc = built(spec, Units::Metric);
        let sheet = Sheet::of(&doc, spec.id);
        let fact = vector_of(spec);
        let shown: Vec<String> = sheet
            .rows("Actions")
            .into_iter()
            .filter_map(|row| {
                let at = |cell: &str| CellAddr::in_row("Actions", None, row.clone(), cell);
                let hidden = sheet.number(&at("Invisible")) == Some(1.0);
                let words = sheet.text(&at("Menu")).unwrap_or_default();
                (!hidden && words != "-").then_some(words)
            })
            .collect();
        match fact.menu {
            Some((count, first)) => {
                assert_eq!(shown.len(), count, "{}: {shown:?}", spec.id);
                assert_eq!(shown.first().map(String::as_str), Some(first), "{}", spec.id);
            }
            // A vector that names no item shows none.
            None => assert!(shown.is_empty(), "{}: {shown:?}", spec.id),
        }
        let data: Vec<(String, String)> = sheet
            .rows("Property")
            .into_iter()
            .map(|row| {
                let at = |cell: &str| CellAddr::in_row("Property", None, row.clone(), cell);
                (sheet.text(&at("Label")).unwrap_or_default(), sheet.text(&at("Value")).unwrap_or_default())
            })
            .collect();
        let wanted: Vec<(String, String)> = fact.data.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect();
        assert_eq!(data, wanted, "{}", spec.id);
    }
}

#[test]
fn every_master_has_the_locks_its_vector_says_on_and_no_other() {
    for spec in masters() {
        let doc = built(spec, Units::Metric);
        let shape = &doc.master(1).unwrap().shapes.get(0).unwrap().sheet;
        let mut on: Vec<&str> = shape
            .cells
            .iter()
            .filter(|(name, cell)| name.as_str().starts_with("Lock") && cell.value.as_ref().and_then(|v| v.number()) == Some(1.0))
            .map(|(name, _)| name.as_str())
            .collect();
        let mut wanted = vector_of(spec).locks.to_vec();
        on.sort_unstable();
        wanted.sort_unstable();
        assert_eq!(on, wanted, "{}", spec.id);
    }
}

#[test]
fn every_formula_of_every_master_holds_a_value_that_is_no_error_and_a_recalculation_writes_nothing() {
    // First, every cell with no value across both stencils, all named at once.
    let mut unworked = Vec::new();
    for spec in masters() {
        for units in [Units::Metric, Units::Us] {
            let doc = built(spec, units);
            let sheet = &doc.master(1).unwrap().shapes.get(0).unwrap().sheet;
            let cells = sheet
                .cells
                .iter()
                .chain(sheet.sections.iter().flat_map(|s| s.cells.iter()))
                .chain(sheet.sections.iter().flat_map(|s| s.rows.iter().flat_map(|r| r.cells.iter())));
            for (name, cell) in cells {
                if cell.value.is_none() && cell.formula.text().is_some() {
                    unworked.push(format!("{} ({units:?}): {}={}", spec.id, name.as_str(), cell.formula.text().unwrap_or_default()));
                }
            }
        }
    }
    assert!(unworked.is_empty(), "{unworked:#?}");
    for spec in masters() {
        assert_formulas_hold(spec);
        for units in [Units::Metric, Units::Us] {
            let doc = built(spec, units);
            let shape = Arc::clone(doc.master(1).unwrap().shapes.get(0).unwrap());
            let sheet = &shape.sheet;
            let cells = sheet
                .cells
                .iter()
                .chain(sheet.sections.iter().flat_map(|s| s.cells.iter()))
                .chain(sheet.sections.iter().flat_map(|s| s.rows.iter().flat_map(|r| r.cells.iter())));
            for (name, cell) in cells {
                let Some(value) = &cell.value else { continue };
                assert!(!ERRORS.contains(&value.text()), "{} ({units:?}): {} is {}", spec.id, name.as_str(), value.text());
                if let Some(n) = value.number() {
                    assert!(n.is_finite() && n.abs() < 1.0e6, "{} ({units:?}): {} is {n}", spec.id, name.as_str());
                }
            }
        }
    }
}

#[test]
fn every_path_that_fills_closes() {
    for spec in masters() {
        assert_paths_close(spec);
    }
}

/// A link's master spans the vector a drop gives it, and its frame reads its ends (the routed connector's does not: it takes the connector tool's).
#[test]
fn a_link_spans_its_own_vector_and_its_frame_reads_its_ends() {
    for spec in masters() {
        let fact = vector_of(spec);
        let routed = spec.id == "connectors.dynamic-connector";
        let Some(long) = fact.long_mm else {
            assert_eq!(drop_vector(spec, Units::Metric), None, "{}: a box drops by its middle", spec.id);
            continue;
        };
        for units in [Units::Metric, Units::Us] {
            let (dx, dy) = drop_vector(spec, units).unwrap();
            let doc = built(spec, units);
            let sheet = Sheet::of(&doc, spec.id);
            let spans = (sheet.cell("EndX") - sheet.cell("BeginX"), sheet.cell("EndY") - sheet.cell("BeginY"));
            assert!((spans.0 - dx).abs() < 1e-8 && (spans.1 - dy).abs() < 1e-8, "{} ({units:?}): {spans:?}, {dx} {dy}", spec.id);
            if units == Units::Metric {
                assert!((dx.hypot(dy) * MM - long).abs() < NEAR_MM, "{}", spec.id);
            }
            let pin = doc.master(1).unwrap().shapes.get(0).unwrap().sheet.cell("PinX").unwrap().formula.text().unwrap().to_owned();
            assert!(pin.contains("BeginX") || pin.contains("EndX"), "{}: {pin}", spec.id);
        }
        let (metric, us) = (drop_vector(spec, Units::Metric).unwrap(), drop_vector(spec, Units::Us).unwrap());
        assert_eq!(us, if routed { (1.0, -1.0) } else { metric }, "{}: one link has a US size of its own", spec.id);
    }
}

/// The catalogue holds of every master its layers, its count of connection points and what no source says; a listing reads them without building a master.
#[test]
fn the_catalogue_says_each_masters_layers_points_and_what_is_not_known() {
    for spec in masters() {
        let catalog = spec.catalog().unwrap_or_else(|| panic!("{}: no catalogue entry", spec.id));
        let connector = spec.identity.0 == 352;
        assert_eq!(catalog.layers, if connector { &["Connector"][..] } else { &[] }, "{}", spec.id);
        assert!(matches!(catalog.points, Points::Observed(n) if usize::from(n) == vector_of(spec).points), "{}", spec.id);
        assert!(!catalog.unknown.is_empty(), "{}: something is always unknown", spec.id);
        // One link's US length is known; the Oval callout's US box is, and its length is not.
        let size_unknown = catalog.unknown.contains(&"its size in a US drawing");
        assert_eq!(size_unknown, !matches!(spec.id, "connectors.dynamic-connector" | "callouts.oval-callout"), "{}", spec.id);
        assert_eq!(catalog.unknown.contains(&"its length in a US drawing"), spec.id == "callouts.oval-callout", "{}", spec.id);
    }
}

/// Every row of a menu is declared in the catalogue, in order: an item whose label says what it does declares it as the shared actions run it, the Layout connector's runs
/// the Shape Data window the files' way, and the data callouts ask for their own dialog.
#[test]
fn every_menu_row_is_declared_with_what_it_does() {
    for spec in masters() {
        let row = row_of(spec).unwrap();
        let declared = spec.catalog().unwrap().actions;
        assert_eq!(declared.len(), row.plan.items.len(), "{}: the rows are all declared", spec.id);
        for (item, action) in row.plan.items.iter().zip(declared) {
            assert_eq!((action.row, action.menu, action.checked), (item.row, item.menu, item.checked), "{}", spec.id);
            match item.effect {
                Some(Effect::ShapeData(_)) => assert_eq!((action.action, action.does.is_none()), (Some("DOCMD(1312)"), true), "{}", spec.id),
                Some(Effect::CalloutFields) => {
                    assert!(matches!(action.does, Some(Behaviour::Open(Dialog::Own("callout_fields")))), "{}", spec.id)
                }
                Some(_) => assert!(action.does.is_some() && action.action.is_none(), "{}: {}", spec.id, item.row),
                None => assert!(action.does.is_none(), "{}: {}", spec.id, item.row),
            }
        }
    }
}

/// Set As Straight Line and Set to Even Extensions put their handles back on the line, in one edit each.
#[test]
fn the_familys_handlers_put_the_handles_back_on_the_line() {
    for (id, handles) in [
        ("connectors.line-arc-connector", &["Bow"][..]),
        ("connectors.wavy-connector-1", &["First", "Second"]),
        ("callouts.automatic-dimension", &["Extension"]),
    ] {
        let mut s = crate::Session::new();
        s.execute("file.new", &serde_json::json!({})).unwrap();
        let answer = s.execute("shape.drop", &serde_json::json!({ "master": id, "page": 1, "x": 4.0, "y": 5.0 })).unwrap();
        let shape = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
        // A handle moved off the line first.
        for handle in handles {
            let cell = format!("Controls.{handle}.Y");
            s.execute("sheet.set_cell", &serde_json::json!({ "id": shape, "cell": cell, "formula": "0.5 in" })).unwrap();
        }
        let spec = crate::stencil::find_master(id).unwrap();
        let run = spec
            .catalog()
            .unwrap()
            .actions
            .iter()
            .find_map(|a| match a.does {
                Some(Behaviour::Run(handler)) => Some(handler.run),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{id} declares a handler"));
        s.edit("Straighten", |doc| run(doc, 1, shape).map_err(|problem| problem.into_engine("test"))).unwrap();
        let doc = s.document().unwrap();
        let at = SheetRef::Shape(doc.find_shape(Owner::Page(1), shape).unwrap());
        for handle in handles {
            let address = CellAddr::in_row("Control", None, diacraft_doc::RowKey::name(handle), "Y");
            let found = Resolver::new(doc).resolve(&at, &address).and_then(|f| f.value.cell?.value.as_ref()?.number());
            assert!(found.is_some_and(|y| y.abs() < 1e-12), "{id}: {handle} is at {found:?}");
        }
    }
}

/// The rows agree with what the registry holds: each master's name and own size, the reference's name finding it in its stencil (the two names with two spaces through their aliases), and the
/// connectors' default Quick Shapes the reference's first six, in its order.
#[test]
fn the_rows_agree_with_the_names_the_reference_names_the_sizes_and_the_quick_shapes() {
    for spec in masters() {
        let row = row_of(spec).unwrap();
        assert_eq!(row.name, spec.name, "{}", spec.id);
        assert!((spec.width * MM - row.size_mm.0).abs() < 1e-9 && (spec.height * MM - row.size_mm.1).abs() < 1e-9, "{}", spec.id);
        let stencil = crate::stencil::find_stencil(spec.id.split('.').next().unwrap()).unwrap();
        assert_eq!(crate::stencil::find_master_in(stencil, row.reference).map(|m| m.id), Some(spec.id), "{}: {}", spec.id, row.reference);
    }
    let mut first: Vec<&super::Row> = connectors::ROWS.iter().filter(|r| r.reference_place <= 6).collect();
    first.sort_by_key(|r| r.reference_place);
    let first: Vec<&str> = first.iter().map(|r| r.id).collect();
    assert_eq!(first, super::CONNECTOR_QUICK);
    let quick = |id: &str| crate::stencil::find_stencil(id).unwrap().default_quick();
    assert_eq!(quick("connectors"), Some(&super::CONNECTOR_QUICK[..]));
    assert_eq!(quick("callouts"), Some(&[][..]));
}

/// A dimension's text block may stand past either end of the line: each half of the line still starts between the measured points, never beyond one.
#[test]
fn a_dimension_label_moved_past_an_end_keeps_each_half_between_the_measured_points() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let page = 1;
    let answer = s.execute("shape.drop", &serde_json::json!({"master": "callouts.automatic-dimension", "page": page, "x": 4.0, "y": 4.0})).unwrap();
    let shape = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    for place in ["-50 in", "50 in"] {
        s.execute("sheet.set_cell", &serde_json::json!({"id": shape, "page": page, "cell": "Controls.Place.X", "formula": place})).unwrap();
        let doc = s.document().unwrap();
        let at = SheetRef::Shape(doc.find_shape(Owner::Page(page), shape).unwrap());
        let res = Resolver::new(doc);
        let width = res
            .resolve(&at, &CellAddr::direct("Width"))
            .and_then(|f| f.value.cell)
            .and_then(|c| c.value.as_ref())
            .and_then(|v| v.number())
            .unwrap_or_else(|| panic!("no Width at {place}"));
        for ix in [0, 1] {
            let rows = res.effective_rows(&at, &SectionKey::new("Geometry", Some(ix))).unwrap_or_else(|| panic!("no Geometry section {ix}"));
            let first = rows.first().unwrap_or_else(|| panic!("no row in Geometry {ix}"));
            let x = first
                .cells
                .iter()
                .find(|(n, _)| n.as_str() == "X")
                .and_then(|(_, r)| r.value.cell?.value.as_ref()?.number())
                .unwrap_or_else(|| panic!("no X in Geometry {ix}"));
            assert!(x >= -1e-9 && x <= width + 1e-9, "the half {ix} starts at {x}, outside 0..{width} at {place}");
        }
    }
}
