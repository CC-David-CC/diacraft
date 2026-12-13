//! A family of the tests' own for shape reports: one stencil, `syn-rep`, of masters that carry the class rows and the data the
//! stencil specifications give (a door, a window, a space, a chair, a computer, a vessel, a pipeline, a valve and an instrument), and the nine
//! report masters, each declaring its report, as the Maps and the process families will. **Compiled only with the `test-support` feature.** Its
//! series is far past every band of a family (`family.rs`), and no shipped stencil meets it.
//!
//! The rows the specifications give as hidden (the class rows, a door's reference line offset and leaf width, an asset's Belongs to) are hidden
//! here too, by the finisher.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, SectionKey, Shape, Value};

use super::super::catalogue::Catalogue;
use super::super::dress::{Dress, FieldDef, FieldKind, More};
use super::super::family::{FAMILIES, Family};
use super::super::kit::SIDES;
use super::super::meta::{Catalog, Units, UserRow, UserValue};
use super::super::{MasterSpec, Outline, StencilSpec, tree};
use super::{Installed, hold};
use crate::report;

/// The stencil.
pub const STENCIL: &str = "syn-rep";
/// Its series.
pub const SERIES: u16 = 60_100;

/// The door.
pub const DOOR: &str = "syn-rep.door";
/// The window.
pub const WINDOW: &str = "syn-rep.window";
/// The space.
pub const SPACE: &str = "syn-rep.space";
/// A chair: an asset of the furniture (`ShapeClass` Asset).
pub const CHAIR: &str = "syn-rep.chair";
/// A computer: a resource label (`ShapeType` Computer).
pub const COMPUTER: &str = "syn-rep.computer";
/// The vessel: equipment.
pub const VESSEL: &str = "syn-rep.vessel";
/// The pipeline.
pub const PIPELINE: &str = "syn-rep.pipeline";
/// The valve.
pub const VALVE: &str = "syn-rep.valve";
/// The instrument.
pub const INSTRUMENT: &str = "syn-rep.instrument";

/// The report masters, each with the id of the report it declares, in the order of `report::REPORTS` (Inventory, which no master runs, left out).
pub const REPORT_MASTERS: [(&str, &str); 9] = [
    ("syn-rep.door-schedule", "door-schedule"),
    ("syn-rep.window-schedule", "window-schedule"),
    ("syn-rep.space-report", "space-report"),
    ("syn-rep.asset-report", "asset-report"),
    ("syn-rep.move-report", "move-report"),
    ("syn-rep.equipment-list", "equipment-list"),
    ("syn-rep.pipeline-list", "pipeline-list"),
    ("syn-rep.valve-list", "valve-list"),
    ("syn-rep.instrument-list", "instrument-list"),
];

/// The rows the finisher hides, by name.
const HIDDEN_ROWS: [&str; 8] = ["ShapeClass", "ShapeType", "SubShapeType", "RefLn", "VisDoorLeaf", "BelongsTo", "ID", "Modify"];

const fn s(row: &'static str, label: &'static str, value: &'static str) -> FieldDef {
    FieldDef { row, label, kind: FieldKind::String, value, prompt: "" }
}

static DOOR_DATA: [FieldDef; 12] = [
    s("VisDoorHeight", "Door height", "2100 mm"),
    s("RefLn", "Reference Line Offset", "0"),
    s("SubType", "Door width", "900 mm"),
    s("VisDoorLeaf", "Door leaf width", "450 mm"),
    s("ShapeClass", "Shape class", "Building Component"),
    s("ShapeType", "Shape type", "Door"),
    s("SubShapeType", "Subshape type", "Single"),
    s("VisDoorOpenPercent", "Door open percentage", "50"),
    s("FireRating", "Fire rating", ""),
    s("DoorNumber", "Door number", ""),
    s("BaseElevation", "Base elevation", "0"),
    s("VisJustification", "Door within wall offset", "Center"),
];
static WINDOW_DATA: [FieldDef; 9] = [
    s("visWndwHeight", "Window height", "1300 mm"),
    s("RefLn", "Reference Line Offset", "0"),
    s("SubType", "Window width", "900 mm"),
    s("VisWndwHeaderHeight", "Window header height", "2100 mm"),
    s("ShapeClass", "Shape class", "Building Component"),
    s("ShapeType", "Shape type", "Window"),
    s("VisJustification", "Window within wall offset", "Center"),
    s("FireRating", "Fire rating", ""),
    s("WndwNumber", "Window number", ""),
];
static SPACE_DATA: [FieldDef; 16] = [
    s("Name", "Name", ""),
    s("LocationID", "Space ID", ""),
    s("Department", "Department", ""),
    s("Use", "Space use", "Office"),
    s("PhoneNumber", "Phone number", ""),
    s("OccupantCount", "Occupancy", "0"),
    s("OccupantCapacity", "Capacity", "0"),
    s("ID", "ID", ""),
    s("BelongsTo", "Belongs to", ""),
    s("Modify", "Modified", ""),
    s("ShapeClass", "Shape class", "Location"),
    s("ShapeType", "Shape type", "Space"),
    s("SpaceHeight", "Space height", "0"),
    s("Zones", "Zones", ""),
    s("visArea", "Calculated area", "9 m^2"),
    s("BaseElevation", "Base elevation", "0"),
];
static CHAIR_DATA: [FieldDef; 14] = [
    s("ShapeClass", "Shape class", "Asset"),
    s("ShapeType", "Shape type", "Furniture"),
    s("SubShapeType", "Subshape type", "Chair"),
    s("ID", "ID", ""),
    s("Name", "Name", ""),
    s("Department", "Department", ""),
    s("BelongsTo", "Belongs to", ""),
    s("Modify", "Modified", ""),
    s("AssetNumber", "Asset number", ""),
    s("SerialNumber", "Serial number", ""),
    s("ProductDescription", "Product description", ""),
    s("PurchaseDate", "Purchase date", ""),
    s("ProductNumber", "Product number", ""),
    s("BaseElevation", "Base elevation", "0"),
];
static COMPUTER_DATA: [FieldDef; 14] = [
    s("ShapeClass", "Shape class", "Location"),
    s("ShapeType", "Shape type", "Computer"),
    s("SubShapeType", "Subshape type", ""),
    s("Name", "Name", "Computer"),
    s("Department", "Department", ""),
    s("AssetNumber", "Asset Number", ""),
    s("SerialNumber", "Serial Number", ""),
    s("Manufacturer", "Manufacturer", ""),
    s("ProductNumber", "Product Number", ""),
    s("ProductDescription", "Product Description", ""),
    s("PurchaseDate", "Purchase Date", ""),
    s("ID", "Asset ID", ""),
    s("BelongsTo", "Belongs To", ""),
    s("Modify", "Modified", ""),
];
static VESSEL_DATA: [FieldDef; 5] = [
    s("SubType", "Vessel Type", "Curved Ends"),
    s("Description", "Description", ""),
    s("Material", "Material", ""),
    s("Manufacturer", "Manufacturer", ""),
    s("Model", "Model", ""),
];
static PIPELINE_DATA: [FieldDef; 6] = [
    s("Description", "Description", ""),
    s("LineSize", "Line Size", ""),
    s("Schedule", "Schedule", ""),
    s("Material", "Material", ""),
    s("DesignPressure", "Design Pressure", ""),
    s("DesignTemperature", "Design Temperature", ""),
];
static VALVE_DATA: [FieldDef; 6] = [
    s("SubType", "Valve type", "Wedge Gate"),
    s("Description", "Description", ""),
    s("LineSize", "Line Size", ""),
    s("ValveClass", "Valve Class", ""),
    s("Manufacturer", "Manufacturer", ""),
    s("Model", "Model", ""),
];

static DOOR_DRESS: Dress = Dress { data: &DOOR_DATA, ..Dress::PLACEABLE };
static WINDOW_DRESS: Dress = Dress { data: &WINDOW_DATA, ..Dress::PLACEABLE };
static SPACE_DRESS: Dress = Dress { data: &SPACE_DATA, ..Dress::PLACEABLE };
static CHAIR_DRESS: Dress = Dress { data: &CHAIR_DATA, ..Dress::PLACEABLE };
static COMPUTER_DRESS: Dress = Dress { data: &COMPUTER_DATA, ..Dress::PLACEABLE };
static VESSEL_DRESS: Dress = Dress { data: &VESSEL_DATA, ..Dress::PLACEABLE };
static PIPELINE_DRESS: Dress = Dress { data: &PIPELINE_DATA, ..Dress::PLACEABLE };
static VALVE_DRESS: Dress = Dress { data: &VALVE_DATA, ..Dress::PLACEABLE };

static DOOR_MORE: More = More { dress: Some(&DOOR_DRESS), hidden: false, brings: &[] };
static WINDOW_MORE: More = More { dress: Some(&WINDOW_DRESS), hidden: false, brings: &[] };
static SPACE_MORE: More = More { dress: Some(&SPACE_DRESS), hidden: false, brings: &[] };
static CHAIR_MORE: More = More { dress: Some(&CHAIR_DRESS), hidden: false, brings: &[] };
static COMPUTER_MORE: More = More { dress: Some(&COMPUTER_DRESS), hidden: false, brings: &[] };
static VESSEL_MORE: More = More { dress: Some(&VESSEL_DRESS), hidden: false, brings: &[] };
static PIPELINE_MORE: More = More { dress: Some(&PIPELINE_DRESS), hidden: false, brings: &[] };
static VALVE_MORE: More = More { dress: Some(&VALVE_DRESS), hidden: false, brings: &[] };

static VESSEL_USER: [UserRow; 2] =
    [UserRow { name: "ShapeClass", value: UserValue::Text("Equipment") }, UserRow { name: "PEComponentTag", value: UserValue::Text("E-0") }];
static PIPELINE_USER: [UserRow; 2] =
    [UserRow { name: "ShapeClass", value: UserValue::Text("Pipelines") }, UserRow { name: "PEComponentTag", value: UserValue::Text("P-0") }];
static VALVE_USER: [UserRow; 2] =
    [UserRow { name: "ShapeClass", value: UserValue::Text("Valve") }, UserRow { name: "PEComponentTag", value: UserValue::Text("V-0") }];
static INSTRUMENT_USER: [UserRow; 2] =
    [UserRow { name: "ShapeClass", value: UserValue::Text("Instrument") }, UserRow { name: "PEComponentTag", value: UserValue::Text("I-0") }];

static DOOR_CATALOG: Catalog = Catalog { data: &DOOR_DATA, ..Catalog::NONE };
static WINDOW_CATALOG: Catalog = Catalog { data: &WINDOW_DATA, ..Catalog::NONE };
static SPACE_CATALOG: Catalog = Catalog { data: &SPACE_DATA, ..Catalog::NONE };
static CHAIR_CATALOG: Catalog = Catalog { data: &CHAIR_DATA, ..Catalog::NONE };
static COMPUTER_CATALOG: Catalog = Catalog { data: &COMPUTER_DATA, ..Catalog::NONE };
static VESSEL_CATALOG: Catalog = Catalog { data: &VESSEL_DATA, user: &VESSEL_USER, ..Catalog::NONE };
static PIPELINE_CATALOG: Catalog = Catalog { data: &PIPELINE_DATA, user: &PIPELINE_USER, ..Catalog::NONE };
static VALVE_CATALOG: Catalog = Catalog { data: &VALVE_DATA, user: &VALVE_USER, ..Catalog::NONE };
static INSTRUMENT_CATALOG: Catalog = Catalog { user: &INSTRUMENT_USER, ..Catalog::NONE };

static DOOR_SCHEDULE_CATALOG: Catalog = Catalog { report: Some(&report::DOOR_SCHEDULE), ..Catalog::NONE };
static WINDOW_SCHEDULE_CATALOG: Catalog = Catalog { report: Some(&report::WINDOW_SCHEDULE), ..Catalog::NONE };
static SPACE_REPORT_CATALOG: Catalog = Catalog { report: Some(&report::SPACE_REPORT), ..Catalog::NONE };
static ASSET_REPORT_CATALOG: Catalog = Catalog { report: Some(&report::ASSET_REPORT), ..Catalog::NONE };
static MOVE_REPORT_CATALOG: Catalog = Catalog { report: Some(&report::MOVE_REPORT), ..Catalog::NONE };
static EQUIPMENT_LIST_CATALOG: Catalog = Catalog { report: Some(&report::EQUIPMENT_LIST), ..Catalog::NONE };
static PIPELINE_LIST_CATALOG: Catalog = Catalog { report: Some(&report::PIPELINE_LIST), ..Catalog::NONE };
static VALVE_LIST_CATALOG: Catalog = Catalog { report: Some(&report::VALVE_LIST), ..Catalog::NONE };
static INSTRUMENT_LIST_CATALOG: Catalog = Catalog { report: Some(&report::INSTRUMENT_LIST), ..Catalog::NONE };

/// The masters in order: (id, name, more, catalog).
static MASTERS: [(&str, &str, &More, &Catalog); 18] = [
    (DOOR, "Fixture Door", &DOOR_MORE, &DOOR_CATALOG),
    (WINDOW, "Fixture Window", &WINDOW_MORE, &WINDOW_CATALOG),
    (SPACE, "Fixture Space", &SPACE_MORE, &SPACE_CATALOG),
    (CHAIR, "Fixture Chair", &CHAIR_MORE, &CHAIR_CATALOG),
    (COMPUTER, "Fixture Computer", &COMPUTER_MORE, &COMPUTER_CATALOG),
    (VESSEL, "Fixture Vessel", &VESSEL_MORE, &VESSEL_CATALOG),
    (PIPELINE, "Fixture Pipeline", &PIPELINE_MORE, &PIPELINE_CATALOG),
    (VALVE, "Fixture Valve", &VALVE_MORE, &VALVE_CATALOG),
    (INSTRUMENT, "Fixture Instrument", &More::PLACEABLE, &INSTRUMENT_CATALOG),
    ("syn-rep.door-schedule", "Fixture Door schedule", &More::NONE, &DOOR_SCHEDULE_CATALOG),
    ("syn-rep.window-schedule", "Fixture Window schedule", &More::NONE, &WINDOW_SCHEDULE_CATALOG),
    ("syn-rep.space-report", "Fixture Space report", &More::NONE, &SPACE_REPORT_CATALOG),
    ("syn-rep.asset-report", "Fixture Asset report", &More::NONE, &ASSET_REPORT_CATALOG),
    ("syn-rep.move-report", "Fixture Move report", &More::NONE, &MOVE_REPORT_CATALOG),
    ("syn-rep.equipment-list", "Fixture Equipment list", &More::NONE, &EQUIPMENT_LIST_CATALOG),
    ("syn-rep.pipeline-list", "Fixture Pipeline list", &More::NONE, &PIPELINE_LIST_CATALOG),
    ("syn-rep.valve-list", "Fixture Valve list", &More::NONE, &VALVE_LIST_CATALOG),
    ("syn-rep.instrument-list", "Fixture Instrument list", &More::NONE, &INSTRUMENT_LIST_CATALOG),
];

/// Hides the rows of [`HIDDEN_ROWS`] the master holds.
fn finish(_: &MasterSpec, _: Units, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let Ok(section) = sheet.section_mut(&SectionKey::new("Property", None)) else { return };
    for row in section.rows.iter_mut() {
        if row.name.as_deref().is_some_and(|name| HIDDEN_ROWS.contains(&name)) {
            // A fixture of the tests: a row the dress made, whose `Invisible` cell is there to replace.
            let _ = Arc::make_mut(row).put_cell(&CellName::new("Invisible"), Cell::constant(Value::from_text("1")));
        }
    }
}

fn family() -> &'static Family {
    let masters: Vec<MasterSpec> = MASTERS
        .iter()
        .zip(1_u16..)
        .map(|(&(id, name, more, _), ordinal)| MasterSpec {
            identity: (SERIES, ordinal),
            more,
            id,
            name,
            width: 1.0,
            height: 0.75,
            outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
            points: &SIDES,
        })
        .collect();
    let masters: &'static [MasterSpec] = Box::leak(masters.into_boxed_slice());
    let catalog: Vec<((u16, u16), &'static Catalog)> =
        MASTERS.iter().zip(1_u16..).map(|(&(.., catalog), ordinal)| ((SERIES, ordinal), catalog)).collect();
    let stencils = vec![StencilSpec::closed(STENCIL, "Report Fixtures", &tree::GENERAL, masters)];
    Box::leak(Box::new(Family {
        stencils: Box::leak(stencils.into_boxed_slice()),
        series: &[(STENCIL, SERIES)],
        catalog: Box::leak(catalog.into_boxed_slice()),
        finish: Some(finish),
        ..Family::EMPTY
    }))
}

/// The shipped stencils and the shipped families, and then the family above.
fn build() -> &'static Catalogue {
    let family = family();
    let mut stencils: Vec<StencilSpec> = super::super::shipped_stencils().to_vec();
    stencils.extend(family.stencils.iter().copied());
    let mut families: Vec<&'static Family> = FAMILIES.to_vec();
    families.push(family);
    Box::leak(Box::new(Catalogue::with_families(Box::leak(stencils.into_boxed_slice()), Box::leak(families.into_boxed_slice()))))
}

/// For as long as it lives, the engine of the calling thread reads the shipped stencils and the fixture stencil `syn-rep`. **Make the session after it.**
#[must_use]
pub fn install() -> Installed {
    thread_local! {
        static BUILT: std::cell::Cell<Option<&'static Catalogue>> = const { std::cell::Cell::new(None) };
    }
    hold(&BUILT, build)
}
