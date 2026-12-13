//! The scales of the stencils of Maps and Floor Plans, their drawing aids, Rack-mounted Equipment and the sampled assembly stencils: **one row per stencil**, the single place to correct
//! Each row gives the metric and the US scale with what it rests on, the masters that differ, and the sizes the tester measured on pages. Sizes are millimetres as the
//! specifications write them; a measured size is the instance's in drawing units, a blank-page size the one the tester read on a metric drawing at 1:1 (the per-stencil specs' M5).
//!
//! Sources: (the stencils' scales, the provisional symbol scales, US masters, the measured exceptions),
//! (the pages, the measured drops), each per-stencil spec's M5 and M20.

use super::Extent::{Box, Line, Width};
use super::Grade::{Lists, Measured as Observed, Plausible, Rule, Sample, Unknown};
use super::Page::{Blank, Template};
use super::{Extent, Kind, MasterScale, Measured, Note, Ratio, StencilScale, UnitScale};
use crate::stencil::meta::Units::{Metric as M, Us as U};

/// A row with nothing but its id and kind: the base of the table's rows.
const BASE: StencilScale = StencilScale {
    stencil: "",
    also: &[],
    kind: Kind::Plan,
    metric: UnitScale::one(Unknown, ""),
    us: UnitScale::one(Unknown, ""),
    masters: &[],
    measured: &[],
    unknown: &[],
};

/// The US scale no source gives: the metric ratio, a size in drawing units, graded unknown.
const fn us_unknown(ratio: Ratio) -> UnitScale {
    UnitScale::drawing(ratio, Unknown, "no source gives the US scale; built at the metric ratio, provisionally")
}

const R1_100: Ratio = Ratio::metric(100.0);
const R1_50: Ratio = Ratio::metric(50.0);
/// 1/8 in = 1 ft, 1:96.
const EIGHTH: Ratio = Ratio::per_foot(0.125);
/// 1/4 in = 1 ft, 1:48.
const QUARTER: Ratio = Ratio::per_foot(0.25);

/// What every scaled plan stencil leaves open.
const PLAN_OPEN: &[&str] = &[
    "the masters' own PageScale and DrawingScale were never read: the scale is the stencil's reading",
    "the instances' DropOnPageScale and the size rows after a drop were not observed",
];
/// What every symbol stencil leaves open.
const SYMBOL_OPEN: &[&str] = &[
    "the symbols' own scale cells were never read: the scales reproduce the drops measured on the template pages",
    "sizes in other contexts and the drop factor are not observed",
];
/// The US scale of a stencil the samples give.
const US_SAMPLE: UnitScale = UnitScale::drawing(EIGHTH, Sample, "1/8 in = 1 ft in a public sample's US file (1 repository, version not known)");
/// The metric scale the stencil's size lists give.
const LISTS_100: UnitScale = UnitScale::paper(R1_100, Lists, "1:100, the stencil's size lists stand in that ratio to the blank-page sizes");
/// The metric scale only believable sizes give.
const PLAUSIBLE_100: UnitScale =
    UnitScale::paper(R1_100, Plausible, "1:100, plausible only (the blank-page sizes times 100 are believable real sizes)");
/// The provisional metric scale of building-service and security symbols.
const SYMBOLS_50: UnitScale = UnitScale::paper(R1_50, Rule, "1:50 provisionally, where the measured drops agree");
/// The provisional US scale of building-service and security symbols.
const SYMBOLS_48: UnitScale =
    UnitScale::drawing(QUARTER, Rule, "1/4 in = 1 ft (1:48) provisionally; the US sizes are the drops measured in drawing units");
/// A drawing aid's scale.
const AID: UnitScale =
    UnitScale::one(Rule, "a paper-sized drawing aid (User.AntiScale 1 in its spec): 1:1, so that a drop beyond the range keeps its size on paper");
/// A map piece's scale.
const MAP: UnitScale = UnitScale::one(Rule, "our reading (map symbols): opened only by the unscaled directional map templates");

/// A plan stencil of 1:100 by its lists, US unknown.
const fn plan_lists(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: LISTS_100, us: us_unknown(R1_100), unknown: PLAN_OPEN, ..BASE }
}

/// A plan stencil of 1:100 by plausible sizes, US unknown.
const fn plan_plausible(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: PLAUSIBLE_100, us: us_unknown(R1_100), unknown: PLAN_OPEN, ..BASE }
}

/// A plan stencil of 1:100 by its lists and 1:96 in a US sample.
const fn plan_sampled(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: LISTS_100, us: US_SAMPLE, unknown: PLAN_OPEN, ..BASE }
}

/// A symbol stencil at the provisional 1:50 and 1:48.
const fn symbols(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, kind: Kind::Symbols, metric: SYMBOLS_50, us: SYMBOLS_48, unknown: SYMBOL_OPEN, ..BASE }
}

/// A stencil of map pieces at 1:1.
const fn map(stencil: &'static str, scale: UnitScale) -> StencilScale {
    StencilScale { stencil, kind: Kind::Map, metric: scale, us: scale, ..BASE }
}

/// A drawing aid's stencil at 1:1.
const fn aids(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, kind: Kind::Aids, metric: AID, us: AID, ..BASE }
}

/// A measurement on the blank metric page at 1:1 (M5).
const fn blank(master: &'static str, extent: Extent) -> Measured {
    Measured::at(master, M, Blank, 1.0, extent)
}

/// A metric measurement on a template's page.
const fn metric(master: &'static str, template: &'static str, denominator: f64, extent: Extent) -> Measured {
    Measured::at(master, M, Template(template), denominator, extent)
}

/// A US measurement on a template's page.
const fn us(master: &'static str, template: &'static str, denominator: f64, extent: Extent) -> Measured {
    Measured::at(master, U, Template(template), denominator, extent)
}

/// A per-master metric scale the measurements give.
const fn measured_scale(ratio: Ratio, source: &'static str) -> UnitScale {
    UnitScale::paper(ratio, Observed, source)
}

// ---- Walls, Shell and Structure ---------------------------------------------------------------------------------------------------------------------

// Sources: walls-shell-structure.md M5, M20.

pub(super) const WALLS_SHELL_STRUCTURE: StencilScale = StencilScale {
    masters: &[
        // The US Door of a sample: 30 by 6 in, in drawing units.
        MasterScale::of("door").us_size(Box(762.0, 152.4)),
        // 20 mm on the blank page and 1,000 mm on the 1:50 Floor Plan: a 1:50 master; the US one stays an inch square on paper (1:1).
        MasterScale::of("grid_origin")
            .metric(measured_scale(R1_50, "20 mm on the blank page, 1,000 mm on the metric Floor Plan (1:50)"))
            .us(UnitScale::one(Observed, "1 in square on paper on the US 1:48 and 1:50 pages"))
            .us_size(Box(25.4, 25.4)),
    ],
    measured: &[
        blank("door", Box(9.0, 1.5)),
        metric("door", "floor_plan", 50.0, Box(900.0, 150.0)),
        us("door", "floor_plan", 48.0, Box(762.0, 152.4)),
        us("door", "crime_scene", 50.0, Box(762.0, 152.4)),
        blank("grid_origin", Box(20.0, 20.0)),
        metric("grid_origin", "floor_plan", 50.0, Box(1000.0, 1000.0)),
        us("grid_origin", "floor_plan", 48.0, Box(1219.2, 1219.2)),
        us("grid_origin", "crime_scene", 50.0, Box(1270.0, 1270.0)),
    ],
    ..plan_sampled("walls-shell-structure")
};

// ---- Building Core, Cabinets, Cubicles ----------------------------------------------------------------------------------------------------------------

// Sources: M5, M20.

/// A master that sizes itself from its data: its size in drawing units at the stencil's scale.
const fn data_sized(ratio: Ratio, source: &'static str) -> UnitScale {
    UnitScale::drawing(ratio, Observed, source)
}

const BUILDING_CORE: StencilScale = StencilScale {
    masters: &[
        MasterScale::of("straight_staircase")
            .metric(data_sized(R1_100, "sized from its data; 2,388 by 914 mm on the metric Floor Plan"))
            .metric_size(Box(2388.0, 914.0)),
        MasterScale::of("elevator")
            .metric(data_sized(R1_100, "sized from its data; about 2,709 by 2,489 mm on the metric Floor Plan"))
            .metric_size(Box(2709.0, 2489.0)),
        // Masters that kept a size of their own data on the blank page, which is no paper size at 1:100 (M5): their size is in drawing units, the least size they
        // keep.
        MasterScale::of("ornamental_stair")
            .metric(data_sized(R1_100, "254 mm square on the blank page: a size of its own data"))
            .metric_size(Box(254.0, 254.0)),
        MasterScale::of("scissor_staircase")
            .metric(data_sized(R1_100, "914.4 by 19.81 mm on the blank page: a size of its own data"))
            .metric_size(Box(914.4, 19.81)),
        MasterScale::of("spiral_staircase")
            .metric(data_sized(R1_100, "610 mm square on the blank page: a size of its own data"))
            .metric_size(Box(610.0, 610.0)),
        MasterScale::of("capsule_elevator")
            .metric(data_sized(R1_100, "2,489 by 2,707 mm on the blank page: a size of its own data"))
            .metric_size(Box(2489.0, 2707.0)),
        MasterScale::of("freight_elevator")
            .metric(data_sized(R1_100, "2,709 by 2,489 mm on the blank page: a size of its own data"))
            .metric_size(Box(2709.0, 2489.0)),
    ],
    measured: &[
        blank("straight_staircase", Box(254.0, 305.0)).noted(Note::LeastSize),
        metric("straight_staircase", "floor_plan", 50.0, Box(2388.0, 914.0)),
        blank("elevator", Box(2709.0, 2489.0)).noted(Note::LeastSize),
        metric("elevator", "floor_plan", 50.0, Box(2709.0, 2489.0)),
    ],
    unknown: &[
        "the masters' own PageScale and DrawingScale were never read: the scale is the stencil's reading",
        "the post-drop size rows and their formulas of the stairs and lifts",
    ],
    also: &["building-core-classic"],
    ..plan_sampled("building-core")
};

const CABINETS: StencilScale = StencilScale {
    masters: &[MasterScale::of("l_shaped_countertop")
        .metric(data_sized(R1_100, "sized from its data; 1,270 mm square on the metric Home Plan"))
        .metric_size(Box(1270.0, 1270.0))
        .us_size(Box(1270.0, 1270.0))],
    measured: &[
        blank("l_shaped_countertop", Box(610.0, 610.0)).noted(Note::LeastSize),
        metric("l_shaped_countertop", "home_plan", 50.0, Box(1270.0, 1270.0)),
    ],
    also: &["cabinets-classic"],
    ..plan_sampled("cabinets")
};

const CUBICLES: StencilScale = StencilScale {
    masters: &[MasterScale::of("corner_surface")
        .metric(UnitScale::one(Observed, "50.8 mm square on paper at 1:25 and at 1:100: paper-sized"))
        .us_size(Box(1219.2, 1219.2))],
    measured: &[
        blank("corner_surface", Box(50.8, 50.8)),
        metric("corner_surface", "office_layout", 25.0, Box(1270.0, 1270.0)),
        metric("corner_surface", "space_plan", 100.0, Box(5080.0, 5080.0)),
        us("corner_surface", "office_layout", 24.0, Box(1219.2, 1219.2)),
        us("corner_surface", "space_plan", 96.0, Box(1219.2, 1219.2)),
    ],
    also: &["cubicles-classic"],
    ..plan_sampled("cubicles")
};

// ---- Garden Accessories -------------------------------------------------------------------------------------------------------------------------------

// Sources: M5, M20.

/// A pathway of Garden Accessories: fifty times its blank-page size on both the 1:50 and the 1:200 pages, a 1:50 master ("half the prior drawing-size estimate").
const fn pathway(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(measured_scale(R1_50, "fifty times the blank-page size on the metric Home Plan (1:50) and Site Plan (1:200)"))
}

const GARDEN_ACCESSORIES: StencilScale = StencilScale {
    masters: &[
        MasterScale::of("masonry_fence")
            .metric(data_sized(R1_100, "2,438.4 by 190 mm on the 1:50 and 1:200 pages; its height is no blank-page height times a scale"))
            .metric_size(Box(2438.4, 190.0)),
        MasterScale::of("chain_link_gate")
            .metric(measured_scale(Ratio::measured(10.01, 1100.0), "10.01 mm on the blank page, 1,100 mm on the 1:50 and 1:200 pages")),
        pathway("brick_pathway_1"),
        pathway("brick_pathway_2"),
        pathway("brick_pathway_3"),
        pathway("brick_pathway_4"),
        pathway("brick_pathway_5"),
        pathway("brick_pathway_6"),
        pathway("cobblestone_pathway_1"),
        pathway("cobblestone_pathway_2"),
        pathway("cobblestone_pathway_3"),
        pathway("cobblestone_pathway_4"),
    ],
    measured: &[
        blank("masonry_fence", Box(24.38, 0.02)).noted(Note::Unexplained),
        metric("masonry_fence", "site_plan", 200.0, Box(2438.4, 190.0)),
        metric("masonry_fence", "home_plan", 50.0, Box(2438.4, 190.0)),
        blank("chain_link_gate", Box(10.01, 9.13)),
        metric("chain_link_gate", "site_plan", 200.0, Box(1100.0, 1003.08)),
        metric("chain_link_gate", "home_plan", 50.0, Box(1100.0, 1003.08)),
        blank("brick_pathway_1", Box(19.02, 9.14)),
        metric("brick_pathway_1", "site_plan", 200.0, Box(951.0, 457.0)),
        metric("brick_pathway_1", "home_plan", 50.0, Box(951.0, 457.0)),
        blank("brick_pathway_2", Box(19.0, 9.14)),
        metric("brick_pathway_2", "site_plan", 200.0, Box(950.0, 457.0)),
        metric("brick_pathway_2", "home_plan", 50.0, Box(950.0, 457.0)),
        blank("brick_pathway_3", Box(19.04, 9.14)),
        metric("brick_pathway_3", "site_plan", 200.0, Box(952.0, 457.0)),
        metric("brick_pathway_3", "home_plan", 50.0, Box(952.0, 457.0)),
        blank("brick_pathway_4", Box(19.04, 9.14)),
        metric("brick_pathway_4", "site_plan", 200.0, Box(952.0, 457.0)),
        metric("brick_pathway_4", "home_plan", 50.0, Box(952.0, 457.0)),
        blank("brick_pathway_5", Box(19.12, 9.14)),
        metric("brick_pathway_5", "site_plan", 200.0, Box(956.0, 457.0)),
        metric("brick_pathway_5", "home_plan", 50.0, Box(956.0, 457.0)),
        blank("brick_pathway_6", Box(19.04, 9.14)),
        metric("brick_pathway_6", "site_plan", 200.0, Box(952.0, 457.0)),
        metric("brick_pathway_6", "home_plan", 50.0, Box(952.0, 457.0)),
        blank("cobblestone_pathway_1", Box(18.28, 9.14)),
        metric("cobblestone_pathway_1", "site_plan", 200.0, Box(914.0, 457.0)),
        metric("cobblestone_pathway_1", "home_plan", 50.0, Box(914.0, 457.0)),
        blank("cobblestone_pathway_2", Box(18.28, 9.14)),
        metric("cobblestone_pathway_2", "site_plan", 200.0, Box(914.0, 457.0)),
        metric("cobblestone_pathway_2", "home_plan", 50.0, Box(914.0, 457.0)),
        blank("cobblestone_pathway_3", Box(18.28, 8.64)),
        metric("cobblestone_pathway_3", "site_plan", 200.0, Box(914.0, 432.0)),
        metric("cobblestone_pathway_3", "home_plan", 50.0, Box(914.0, 432.0)),
        blank("cobblestone_pathway_4", Box(18.28, 9.14)),
        metric("cobblestone_pathway_4", "site_plan", 200.0, Box(914.0, 457.0)),
        metric("cobblestone_pathway_4", "home_plan", 50.0, Box(914.0, 457.0)),
    ],
    unknown: &[
        "the masters' own PageScale and DrawingScale were never read: the scale is the stencil's reading",
        "the Masonry fence's blank-page height (0.02 mm) is no height a scale explains: its height is its data's",
        "the Chain link gate's ratio (about 1:110) is measured on one master and not generalised",
    ],
    also: &["garden-accessories-classic"],
    ..plan_lists("garden-accessories")
};

// ---- Plumbing, Irrigation, HVAC Ductwork, Warehouse, Parking and Roads, Sport Fields ----------------------------------------------------------------------

// Sources: M5, M20.

/// A master of Plumbing measured on the blank page and on the metric Plumbing and Piping Plan.
macro_rules! plumbing {
    ($($master:literal: $blank:expr => $plan:expr;)*) => {
        &[$(blank($master, $blank), metric($master, "plumbing_piping_plan", 50.0, $plan),)* us("boiler", "plumbing_piping_plan", 48.0, Box(914.4, 1219.2))]
    };
}

const PLUMBING: StencilScale = StencilScale {
    metric: UnitScale::paper(
        R1_50,
        Observed,
        "all 22 metric drops on the 1:50 plan are fifty times their blank-page sizes, which replaces the estimate of 1:100",
    ),
    us: us_unknown(R1_50),
    masters: &[MasterScale::of("boiler").us_size(Box(914.4, 1219.2))],
    measured: plumbing! {
        "boiler": Box(20.0, 30.0) => Box(1000.0, 1500.0);
        "convector": Box(30.0, 2.5) => Box(1500.0, 125.0);
        "heater_cooler": Box(10.0, 10.0) => Box(500.0, 500.0);
        "heating_cooling_coil": Line(5.0) => Line(250.0);
        "pump": Box(10.0, 10.0) => Box(500.0, 500.0);
        "radiant_panel_plan": Box(30.0, 2.5) => Box(1500.0, 125.0);
        "radiant_panel_face": Box(20.0, 10.0) => Box(1000.0, 500.0);
        "radiator": Box(30.0, 2.5) => Box(1500.0, 125.0);
        "pipe_coils": Box(20.0, 10.0) => Box(1000.0, 500.0);
        "tank_open_closed": Box(20.0, 15.0) => Box(1000.0, 750.0);
        "water_surface": Line(19.8) => Line(990.0);
        "basin": Box(10.0, 10.0) => Box(500.0, 500.0);
        "bath": Box(20.0, 10.0) => Box(1000.0, 500.0);
        "shower_head": Box(5.0, 5.0) => Box(250.0, 250.0);
        "sink_unit": Box(20.0, 10.0) => Box(1000.0, 500.0);
        "toilet_1": Box(10.0, 10.0) => Box(500.0, 500.0);
        "toilet_2": Box(10.0, 10.0) => Box(500.0, 500.0);
        "towel_rail": Box(10.0, 0.5) => Box(500.0, 25.0);
        "basin_side": Box(10.0, 5.0) => Box(500.0, 250.0);
        "bath_side": Box(20.0, 5.0) => Box(1000.0, 250.0);
        "end_view": Box(10.0, 5.0) => Box(500.0, 250.0);
        "toilet_side": Box(10.0, 10.0) => Box(500.0, 500.0);
    },
    ..plan_plausible("plumbing")
};

// Sources: M5, M20.

/// A master of Irrigation measured on the blank page and on the metric Site Plan.
macro_rules! irrigation {
    ($($master:literal: $blank:expr => $plan:expr;)*) => {
        &[$(blank($master, $blank), metric($master, "site_plan", 200.0, $plan),)*]
    };
}

/// A spray head of Irrigation: a hundred times its blank-page size on the 1:200 page.
const fn spray_head(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(measured_scale(R1_100, "a hundred times its blank-page size on the metric Site Plan (1:200)"))
}

const IRRIGATION: StencilScale = StencilScale {
    metric: UnitScale::paper(
        Ratio::metric(200.0),
        Observed,
        "nine of eleven metric drops on the 1:200 Site Plan are 200 times their blank-page sizes",
    ),
    us: us_unknown(Ratio::metric(200.0)),
    masters: &[spray_head("var_circ_spray_head"), spray_head("var_rect_spray_head")],
    measured: irrigation! {
        "var_circ_spray_head": Box(90.0, 90.0) => Box(9000.0, 9000.0);
        "var_rect_spray_head": Box(60.0, 25.0) => Box(6000.0, 2500.0);
        "drip_line": Line(30.0) => Line(6000.0);
        "lateral_line": Line(25.0) => Line(5000.0);
        "main_line": Line(25.0) => Line(5000.0);
        "backflow_preventer": Box(13.5, 7.5) => Box(2700.0, 1500.0);
        "controller": Box(7.5, 7.5) => Box(1500.0, 1500.0);
        "hose_bib": Box(11.0, 5.0) => Box(2200.0, 1000.0);
        "valve": Box(7.5, 7.5) => Box(1500.0, 1500.0);
        "valve_key_symbol": Box(7.5, 7.5) => Box(1500.0, 1500.0);
        "water_meter": Box(7.5, 7.5) => Box(1500.0, 1500.0);
    },
    ..plan_plausible("irrigation")
};

const HVAC_DUCTWORK: StencilScale = StencilScale {
    // The Variable bend kept a size of its own data on the blank page (M5): its size is in drawing units.
    masters: &[MasterScale::of("variable_bend")
        .metric(data_sized(R1_100, "750 mm square on the blank page: a size of its own data"))
        .metric_size(Box(750.0, 750.0))],
    measured: &[blank("straight_duct", Box(15.0, 6.0)), metric("straight_duct", "hvac_plan", 50.0, Box(1500.0, 600.0))],
    ..plan_plausible("hvac-ductwork")
};

const WAREHOUSE_SHIPPING: StencilScale = StencilScale {
    masters: &[
        MasterScale::of("container_ramp")
            .metric(data_sized(R1_100, "its length from its data; 7,620 by 1,930 mm on the metric Plant Layout"))
            .metric_size(Box(7620.0, 1930.0)),
        // The Shipping container sizes itself from its data (M5).
        MasterScale::of("shipping_container")
            .metric(data_sized(R1_100, "2,438 by 6,096 mm on the blank page: the size its data name"))
            .metric_size(Box(2438.0, 6096.0)),
    ],
    measured: &[
        blank("container_ramp", Box(7620.0, 19.3)).noted(Note::LeastSize),
        metric("container_ramp", "plant_layout", 50.0, Box(7620.0, 1930.0)),
    ],
    ..plan_plausible("warehouse-shipping")
};

// Sources: M5. The stalls, strips, lanes, junctions and the straight road lay themselves out from their data:
// the side their data give is the tester's blank-page reading in drawing units, the other side its blank-page paper size at 1:500.

/// A master of Parking and Roads laid out from its data, of `w` by `h` millimetres in drawing units on its master.
const fn parking(master: &'static str, w: f64, h: f64) -> MasterScale {
    MasterScale::of(master)
        .metric(data_sized(Ratio::metric(500.0), "laid out from its stall or road data; the blank-page drop kept the data's size"))
        .metric_size(Box(w, h))
}

const PARKING_ROADS: StencilScale = StencilScale {
    metric: UnitScale::paper(Ratio::metric(500.0), Plausible, "1:500, plausible (an end island one 5 m stall long, a 6 m kerb radius)"),
    us: us_unknown(Ratio::metric(500.0)),
    masters: &[
        MasterScale::of("parking_strip_1")
            .metric(data_sized(Ratio::metric(500.0), "laid out from its data; about 9,453 by 5,553.51 mm on the metric Site Plan"))
            .metric_size(Box(9453.0, 5553.51)),
        parking("parking_stall_1", 4370.55, 5553.51),
        parking("parking_stall_2", 6391.86, 10251.98),
        parking("parking_strip_2", 11930.0, 10251.98),
        parking("radial_strip_1", 2500.0, 5000.0),
        parking("radial_strip_2", 2500.0, 10000.0),
        parking("parking_lane_1", 3731.97, 3050.0),
        parking("parking_lane_2", 12136.25, 4955.0),
        parking("road_junction_1", 16100.0, 11121.34),
        parking("road_junction_2", 9112.19, 9112.19),
        parking("straight_road", 6100.0, 15240.0),
    ],
    also: &["parking-roads-classic"],
    measured: &[
        blank("parking_strip_1", Box(18.91, 5553.51)).noted(Note::LeastSize),
        metric("parking_strip_1", "site_plan", 200.0, Box(9453.0, 5553.51)),
    ],
    ..plan_plausible("parking-roads")
};

const SPORT_FIELDS: StencilScale = StencilScale {
    metric: UnitScale::paper(Ratio::metric(500.0), Lists, "1:500 by its lists (a tennis court drops 22 by 47.6 mm, a doubles court at 1:500)"),
    us: us_unknown(Ratio::metric(500.0)),
    masters: &[MasterScale::of("tennis_court").us_size(Box(10972.8, 23774.4))],
    also: &["sport-fields-recreation-classic"],
    measured: &[
        blank("tennis_court", Box(22.0, 47.6)),
        metric("tennis_court", "site_plan", 200.0, Box(11000.0, 23800.0)),
        us("tennis_court", "site_plan", 120.0, Box(10972.8, 23774.4)),
    ],
    ..plan_lists("sport-fields-recreation")
};

// ---- Crime scene ------------------------------------------------------------------------------------------------------------------------------------

const CRIME_SCENE_INDOOR: StencilScale = StencilScale {
    metric: UnitScale::paper(QUARTER, Lists, "1/4 in = 1 ft by its lists (a 10 by 8 ft room, a 30 in door); a US scale in a file opened as metric"),
    us: us_unknown(QUARTER),
    masters: &[
        MasterScale::of("room").us_size(Box(3048.0, 2438.4)),
        MasterScale::of("lamp").metric(measured_scale(Ratio::measured(3.57, 457.2), "3.57 mm on the blank page, 457.2 mm on the 1:50 page")),
    ],
    measured: &[
        blank("room", Box(63.5, 50.8)),
        metric("room", "crime_scene", 50.0, Box(3048.0, 2438.4)),
        us("room", "crime_scene", 50.0, Box(3048.0, 2438.4)),
        blank("lamp", Box(3.57, 3.57)),
        metric("lamp", "crime_scene", 50.0, Box(457.2, 457.2)),
    ],
    ..plan_lists("crime-scene-indoor")
};

const CRIME_SCENE_EVIDENCE: StencilScale = StencilScale {
    metric: UnitScale::paper(QUARTER, Plausible, "1/4 in = 1 ft, plausible (a 1.8 m body outline)"),
    us: us_unknown(QUARTER),
    masters: &[MasterScale::of("generic_evidence")
        .metric(measured_scale(Ratio::measured(16.68, 2133.6), "16.68 mm on the blank page, 2,133.6 mm on the 1:50 page"))],
    measured: &[blank("generic_evidence", Box(16.68, 16.68)), metric("generic_evidence", "crime_scene", 50.0, Box(2133.6, 2133.6))],
    ..plan_plausible("crime-scene-evidence")
};

const CRIME_SCENE_OUTDOOR: StencilScale = StencilScale {
    metric: UnitScale::paper(Ratio::inch_to_feet(20.0), Plausible, "1 in = 20 ft (1:240), plausible (a 5.1 m car, an 18 m street)"),
    us: us_unknown(Ratio::inch_to_feet(20.0)),
    masters: &[MasterScale::of("cactus").metric(measured_scale(QUARTER, "63.5 mm on the blank page, 3,048 mm on the 1:50 page: 48 times, not 240"))],
    measured: &[blank("cactus", Box(63.5, 63.5)), metric("cactus", "crime_scene", 50.0, Box(3048.0, 3048.0))],
    ..plan_plausible("crime-scene-outdoor")
};

// ---- Symbols ----------------------------------------------------------------------------------------------------------------------------------------

// Sources: M5, M20.

/// An Electrical and Telecom master a hundred times its blank-page size on the 1:50 Floor Plan.
const fn hundredfold(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(measured_scale(R1_100, "a hundred times its blank-page size on the metric Floor Plan (1:50)"))
}

/// A US Electrical and Telecom master that kept its drawing size on the 1:48 and 1:50 pages.
const KEPT_48: UnitScale = UnitScale::drawing(QUARTER, Observed, "kept its drawing size on the US 1:48 Floor Plan and the 1:50 crime-scene page");

/// A master of the US file only, at its US scale whichever page it is built for.
const fn us_only(master: &'static str, scale: UnitScale) -> MasterScale {
    MasterScale::of(master).metric(scale).us(scale)
}

const ELECTRICAL_TELECOM: StencilScale = StencilScale {
    metric: UnitScale::paper(R1_50, Observed, "28 of 31 metric drops on the 1:50 Floor Plan are fifty times their blank-page sizes"),
    us: UnitScale::one(Observed, "29 of 35 US masters keep their size on paper on the 1:48 and 1:50 pages: 1:1, provisionally"),
    masters: &[
        hundredfold("batten_fluores"),
        hundredfold("modular_fluores"),
        hundredfold("wire_connecter").us(KEPT_48).us_size(Line(2438.4)),
        MasterScale::of("multi_light_bar").us(KEPT_48).us_size(Box(609.6, 139.7)),
        MasterScale::of("service_panels").us(KEPT_48).us_size(Box(76.2, 304.8)),
        us_only("track_light", KEPT_48).us_size(Box(2438.4, 152.4)),
        us_only("troffer_fluores", KEPT_48),
        us_only("surface_fluores", KEPT_48),
        us_only("surface_ceiling_light", UnitScale::one(Observed, "0.25 in on paper on the US 1:48 and 1:50 pages")).us_size(Box(6.35, 6.35)),
    ],
    measured: &[
        blank("batten_fluores", Box(12.0, 0.5)),
        metric("batten_fluores", "floor_plan", 50.0, Box(1200.0, 50.0)),
        blank("modular_fluores", Box(12.0, 6.0)),
        metric("modular_fluores", "floor_plan", 50.0, Box(1200.0, 600.0)),
        blank("multi_light_bar", Box(12.0, 2.8)),
        metric("multi_light_bar", "floor_plan", 50.0, Box(600.0, 140.0)),
        us("multi_light_bar", "floor_plan", 48.0, Box(609.6, 139.7)),
        us("multi_light_bar", "crime_scene", 50.0, Box(609.6, 139.7)),
        blank("service_panels", Box(1.6, 6.0)),
        metric("service_panels", "floor_plan", 50.0, Box(80.0, 300.0)),
        us("service_panels", "floor_plan", 48.0, Box(76.2, 304.8)),
        us("service_panels", "crime_scene", 50.0, Box(76.2, 304.8)),
        blank("wire_connecter", Line(30.0)),
        metric("wire_connecter", "floor_plan", 50.0, Line(3000.0)),
        us("wire_connecter", "floor_plan", 48.0, Line(2438.4)),
        us("wire_connecter", "crime_scene", 50.0, Line(2438.4)),
        us("track_light", "floor_plan", 48.0, Box(2438.4, 152.4)),
        us("track_light", "crime_scene", 50.0, Box(2438.4, 152.4)),
        us("surface_ceiling_light", "floor_plan", 48.0, Box(304.8, 304.8)),
        us("surface_ceiling_light", "crime_scene", 50.0, Box(317.5, 317.5)),
    ],
    unknown: &[
        "the symbols' own scale cells were never read: the scales reproduce the drops measured on the template pages",
        "the drawing sizes Troffer fluores and Surface fluores kept, which no source gives",
        "the US shape-data defaults and lists, and sizes in other contexts (ET Q1)",
    ],
    ..symbols("electrical-telecom")
};

// Sources: M5, M20.

const VIDEO_SURVEILLANCE: StencilScale = StencilScale {
    metric: UnitScale::paper(R1_50, Observed, "19 metric drops on the 1:50 Security and Access Plan are fifty times their blank-page sizes"),
    masters: &[MasterScale::of("camera").us_size(Box(457.2, 304.8)), hundredfold("wire_connecter")],
    measured: &[
        blank("camera", Box(15.0, 10.0)),
        metric("camera", "security_access_plan", 50.0, Box(750.0, 500.0)),
        us("camera", "security_access_plan", 48.0, Box(457.2, 304.8)),
        blank("wire_connecter", Line(30.0)),
        metric("wire_connecter", "security_access_plan", 50.0, Line(3000.0)),
    ],
    ..symbols("video-surveillance")
};

/// A symbol of ten millimetres square on the blank page, 500 mm on the metric 1:50 page and `us_mm` on the US 1:48 page of `template`.
macro_rules! symbol_rows {
    ($master:literal, $template:literal, $us_mm:expr) => {
        &[blank($master, Box(10.0, 10.0)), metric($master, $template, 50.0, Box(500.0, 500.0)), us($master, $template, 48.0, Box($us_mm, $us_mm))]
    };
}

const ALARM_ACCESS_CONTROL: StencilScale = StencilScale {
    masters: &[MasterScale::of("card_access").us_size(Box(304.8, 304.8))],
    measured: symbol_rows!("card_access", "security_access_plan", 304.8),
    ..symbols("alarm-access-control")
};

const INITIATION_ANNUNCIATION: StencilScale = StencilScale {
    masters: &[MasterScale::of("multiplex_panel").us_size(Box(304.8, 304.8))],
    measured: symbol_rows!("multiplex_panel", "security_access_plan", 304.8),
    ..symbols("initiation-annunciation")
};

const HVAC_EQUIPMENT: StencilScale = StencilScale {
    masters: &[MasterScale::of("rotary_pump").us_size(Box(457.2, 457.2))],
    measured: symbol_rows!("rotary_pump", "hvac_plan", 457.2),
    ..symbols("hvac-equipment")
};

/// A line of the pipes stencils: 20 mm on the blank page, 1,000 mm on the metric 1:50 page and 1,219.2 mm on the US 1:48 page.
macro_rules! pipe_rows {
    ($master:literal) => {
        &[
            blank($master, Line(20.0)),
            metric($master, "plumbing_piping_plan", 50.0, Line(1000.0)),
            us($master, "plumbing_piping_plan", 48.0, Line(1219.2)),
        ]
    };
}

const PIPES_1: StencilScale =
    StencilScale { masters: &[MasterScale::of("crossings").us_size(Line(1219.2))], measured: pipe_rows!("crossings"), ..symbols("pipes-1") };

const PIPES_2: StencilScale =
    StencilScale { masters: &[MasterScale::of("butt_welds").us_size(Line(1219.2))], measured: pipe_rows!("butt_welds"), ..symbols("pipes-2") };

/// The In-line valves of a valves stencil: 10 by 5 mm on the blank page, 500 by 250 mm on the metric 1:50 page and 609.6 by 304.8 mm on the US 1:48 page.
macro_rules! valve_rows {
    () => {
        &[
            blank("in_line_valves", Box(10.0, 5.0)),
            metric("in_line_valves", "plumbing_piping_plan", 50.0, Box(500.0, 250.0)),
            us("in_line_valves", "plumbing_piping_plan", 48.0, Box(609.6, 304.8)),
        ]
    };
}

const VALVES_1: StencilScale =
    StencilScale { masters: &[MasterScale::of("in_line_valves").us_size(Box(609.6, 304.8))], measured: valve_rows!(), ..symbols("valves-1") };

const VALVES_2: StencilScale =
    StencilScale { masters: &[MasterScale::of("in_line_valves").us_size(Box(609.6, 304.8))], measured: valve_rows!(), ..symbols("valves-2") };

// Sources: M5, M20.

const POINTS_OF_INTEREST: StencilScale = StencilScale {
    metric: UnitScale::one(Rule, "1:1 provisionally for Points of Interest"),
    us: UnitScale::one(Observed, "the US You are here keeps its size on paper at 1:48, 1:50 and 1:120"),
    masters: &[MasterScale::of("you_are_here").us_size(Box(12.7, 20.066)), MasterScale::of("telephone").us_size(Box(12.7, 20.066))],
    measured: &[
        blank("you_are_here", Box(12.0, 20.0)),
        us("you_are_here", "floor_plan", 48.0, Box(609.6, 963.17)),
        us("you_are_here", "crime_scene", 50.0, Box(635.0, 1003.3)),
        us("you_are_here", "site_plan", 120.0, Box(1524.0, 2407.92)),
        blank("telephone", Box(12.0, 20.0)),
        us("telephone", "floor_plan", 48.0, Box(609.6, 963.17)),
        us("telephone", "crime_scene", 50.0, Box(323.85, 431.8)).noted(Note::Unexplained),
        us("telephone", "site_plan", 120.0, Box(1524.0, 2407.92)),
    ],
    unknown: &[
        "the US Telephone is 0.255 by 0.34 in on paper on the crime-scene page and 0.5 by 0.79 in on the Floor and Site Plans: no scale explains it",
        "the symbols' own scale cells were never read",
    ],
    also: &["points-of-interest-classic"],
    ..symbols("points-of-interest")
};

/// An unscaled control-logic stencil.
const CONTROL_LOGIC: UnitScale =
    UnitScale::one(Rule, "opened only by the 1:1 HVAC Control Logic Diagram; its unscaled drops identify no intrinsic scale");

const HVAC_CONTROLS: StencilScale = StencilScale {
    metric: CONTROL_LOGIC,
    us: CONTROL_LOGIC,
    measured: &[blank("power_connection", Line(7.07)), metric("power_connection", "hvac_control_logic", 1.0, Line(108.55)).noted(Note::Unexplained)],
    unknown: &[
        "the Power connection is 7.07 mm end to end on the blank page and 108.55 mm on the control-logic page, both at 1:1: no scale explains it",
    ],
    ..symbols("hvac-controls")
};

const HVAC_CONTROLS_EQUIPMENT: StencilScale = StencilScale {
    metric: CONTROL_LOGIC,
    us: CONTROL_LOGIC,
    masters: &[MasterScale::of("duct").us_size(Line(101.6))],
    measured: &[
        blank("duct", Line(100.0)),
        metric("duct", "hvac_control_logic", 1.0, Line(100.0)),
        us("duct", "hvac_control_logic", 1.0, Line(101.6)),
    ],
    unknown: &[],
    ..symbols("hvac-controls-equipment")
};

// ---- Drawing aids -------------------------------------------------------------------------------------------------------------------------------------

// Sources.

const DIMENSIONING_ARCHITECTURAL: StencilScale = StencilScale {
    masters: &[
        MasterScale::of("horizontal-baseline").us_size(Width(25.4)),
        MasterScale::of("centerline").us_size(Box(0.0, 0.0)),
        MasterScale::of("room-measure").us_size(Box(50.0, 50.0)),
    ],
    measured: &[
        us("horizontal-baseline", "floor_plan", 48.0, Width(1219.2)),
        us("horizontal-baseline", "site_plan", 120.0, Width(3048.0)),
        us("centerline", "floor_plan", 48.0, Box(0.0, 0.0)),
        us("centerline", "site_plan", 120.0, Box(0.0, 0.0)),
        us("room-measure", "floor_plan", 48.0, Box(2400.0, 2400.0)),
        us("room-measure", "site_plan", 120.0, Box(6000.0, 6000.0)),
    ],
    unknown: &[
        "a metric variant: the stencil is opened by US templates only",
        "the shared formatting and the interactions beyond the same-page Room measure comparison",
    ],
    ..aids("dimensioning-architectural")
};

const DIMENSIONING_ENGINEERING: StencilScale = StencilScale {
    masters: &[MasterScale::of("room-measure").metric_size(Box(50.0, 50.0)).us_size(Box(50.8, 50.8))],
    measured: &[us("room-measure", "crime_scene", 50.0, Box(2540.0, 2540.0)), us("room-measure", "floor_plan", 48.0, Box(2438.4, 2438.4))],
    ..aids("dimensioning-engineering")
};

// ---- Rack-mounted Equipment -------------------------------------------------------------------------------------------------------------------------

// Sources.

/// A rack master measured on the metric (1:20) and the US (1:12) Rack Diagram: its drawing sizes in millimetres, the US ones from inches.
macro_rules! rack_rows {
    ($($master:literal: $metric:expr, $us:expr;)*) => {
        &[$(metric($master, "rack_diagram", 20.0, $metric), us($master, "rack_diagram", 12.0, $us),)*]
    };
}

/// Inches as millimetres.
const fn inches(w: f64, h: f64) -> Extent {
    Box(w * 25.4, h * 25.4)
}

/// The rack's two dimension lines are drawn at 1:1, not at their stencil's 1:20 (the owner's ruling of 2026-12-08): 25 by 7 mm on an unscaled page, and on the 1:20 Rack Diagram 500 by 140 mm still.
const RACK_DIMENSION_LINE: UnitScale = UnitScale::one(Rule, "drawn at 1:1: its catalogued drop size on an unscaled page");

const RACK_EQUIPMENT: StencilScale = StencilScale {
    stencil: "rack-equipment",
    kind: Kind::Rack,
    metric: UnitScale::paper(
        Ratio::metric(20.0),
        Lists,
        "drawn at 1:20 (its Height and OneUHeight rows give the real size); all 19 measured on the metric 1:20 Rack Diagram",
    ),
    us: us_unknown(Ratio::metric(20.0)),
    masters: &[
        MasterScale::of("dimensioning-horizontal").metric(RACK_DIMENSION_LINE).us(RACK_DIMENSION_LINE),
        MasterScale::of("dimensioning-vertical").metric(RACK_DIMENSION_LINE).us(RACK_DIMENSION_LINE),
    ],
    measured: rack_rows! {
        "rack": Box(533.4, 1981.9), inches(21.0, 78.0);
        "cabinet": Box(584.2, 1981.9), inches(23.0, 78.0);
        "server": Box(482.6, 355.6), inches(19.0, 14.0);
        "router-2": Box(482.6, 355.6), inches(19.0, 14.0);
        "cable-tray-spacer": Box(482.6, 222.25), inches(19.0, 8.75);
        "router-1": Box(482.6, 177.8), inches(19.0, 7.0);
        "raid-array": Box(482.6, 133.35), inches(19.0, 5.25);
        "switch": Box(482.6, 88.9), inches(19.0, 3.5);
        "standalone-file-storage": Box(482.6, 88.9), inches(19.0, 3.5);
        "tape-drive": Box(482.6, 88.9), inches(19.0, 3.5);
        "lcd-monitor": Box(482.6, 88.9), inches(19.0, 3.5);
        "bridge": Box(482.6, 88.9), inches(19.0, 3.5);
        "patch-panel": Box(482.6, 88.9), inches(19.0, 3.5);
        "power-supply-ups": Box(482.6, 88.9), inches(19.0, 3.5);
        "power-strip": Box(482.6, 44.45), inches(19.0, 1.75);
        "keyboard-tray": Box(482.6, 44.45), inches(19.0, 1.75);
        "shelf": Box(482.6, 44.45), inches(19.0, 1.75);
        "dimensioning-horizontal": Box(500.0, 140.0), inches(12.0, 3.0);
        "dimensioning-vertical": Box(500.0, 140.0), inches(12.0, 3.0);
    },
    unknown: &["the US masters' own scale", "the instances' DropOnPageScale"],
    ..BASE
};

// ---- Part and Assembly Drawing ------------------------------------------------------------------------------------------------------------------------

const ASSEMBLY_OPEN: &[&str] = &["the masters' intrinsic scales and the instances' DropOnPageScale"];
/// An assembly stencil no source gives a scale for: 1:1, as before.
const ASSEMBLY: UnitScale = UnitScale::one(Unknown, "the template passes read no master scale; 1:1 as before");
/// The one master of an assembly stencil that keeps its drawing size on the blank page at 1:1 and on the 1:10 page: any scale from 1:1.25 to 1:8 does, 1:4 provisionally.
const KEPT_ON_BOTH: UnitScale = UnitScale::drawing(
    Ratio::metric(4.0),
    Rule,
    "the same drawing size on the blank page (1:1) and the metric 1:10 page; any scale within eight of both (1:1.25 to 1:8) does, 1:4 provisionally",
);
const ASSEMBLY_US: UnitScale = UnitScale::one(Rule, "the US size in drawing units on the 1:4 page, within the range of a 1:1 master");
// Sources.

/// An assembly stencil's row.
const fn assembly(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, kind: Kind::Assembly, metric: ASSEMBLY, us: ASSEMBLY, unknown: ASSEMBLY_OPEN, ..BASE }
}

const ME_FASTENERS_1: StencilScale = StencilScale {
    masters: &[MasterScale::of("hex-head").metric(KEPT_ON_BOTH).us(ASSEMBLY_US).metric_size(Box(15.0, 5.0)).us_size(inches(0.75, 0.25))],
    measured: &[
        blank("hex-head", Box(15.0, 5.0)),
        metric("hex-head", "part_and_assembly_drawing", 10.0, Box(15.0, 5.0)),
        us("hex-head", "part_and_assembly_drawing", 4.0, inches(0.75, 0.25)),
    ],
    ..assembly("me-fasteners-1")
};

const ME_SPRINGS_BEARINGS: StencilScale = StencilScale {
    masters: &[MasterScale::of("helical-spring").metric(KEPT_ON_BOTH).us(ASSEMBLY_US).metric_size(Box(30.0, 40.0)).us_size(inches(1.0, 1.5))],
    measured: &[
        blank("helical-spring", Box(30.0, 40.0)),
        metric("helical-spring", "part_and_assembly_drawing", 10.0, Box(30.0, 40.0)),
        us("helical-spring", "part_and_assembly_drawing", 4.0, inches(1.0, 1.5)),
    ],
    ..assembly("me-springs-bearings")
};

const ME_WELDING_SYMBOLS: StencilScale = StencilScale {
    masters: &[MasterScale::of("fillet").us_size(inches(1.0, 1.0))],
    measured: &[
        blank("fillet", Box(5.0, 5.0)),
        metric("fillet", "part_and_assembly_drawing", 10.0, Box(50.0, 50.0)),
        us("fillet", "part_and_assembly_drawing", 4.0, inches(1.0, 1.0)),
    ],
    ..assembly("me-welding-symbols")
};

const ME_GDT: StencilScale = StencilScale {
    masters: &[MasterScale::of("1-datum-frame").us_size(inches(6.0, 1.0))],
    measured: &[
        blank("1-datum-frame", Box(35.0, 5.0)),
        metric("1-datum-frame", "part_and_assembly_drawing", 10.0, Box(350.0, 50.0)),
        us("1-datum-frame", "part_and_assembly_drawing", 4.0, inches(6.0, 1.0)),
    ],
    ..assembly("me-gdt")
};

// ---- The table --------------------------------------------------------------------------------------------------------------------------------------

/// Every row, in the order, then the drawing aids, Rack-mounted Equipment and the assembly stencils.
pub(crate) static TABLE: &[StencilScale] = &[
    // Building plan, drawn to scale.
    WALLS_SHELL_STRUCTURE,
    plan_sampled("walls-doors-windows"),
    BUILDING_CORE,
    StencilScale { also: &["office-furniture-classic"], ..plan_sampled("office-furniture") },
    CUBICLES,
    CABINETS,
    StencilScale {
        metric: UnitScale::paper(R1_100, Lists, "1:100 by its lists and a sample (Chair 500 by 500 mm)"),
        also: &["furniture-classic"],
        ..plan_lists("furniture")
    },
    StencilScale { also: &["office-accessories-classic"], ..plan_lists("office-accessories") },
    StencilScale { also: &["appliances-classic"], ..plan_lists("appliances") },
    StencilScale { also: &["bath-kitchen-classic"], ..plan_lists("bath-kitchen") },
    plan_lists("registers-grills-diffusers"),
    StencilScale { also: &["site-accessories-classic"], ..plan_lists("site-accessories") },
    GARDEN_ACCESSORIES,
    StencilScale { metric: UnitScale::paper(R1_100, Lists, "1:100 by its design-scale row"), ..plan_lists("space-plan-resources") },
    StencilScale { also: &["office-equipment-classic"], ..plan_plausible("office-equipment") },
    HVAC_DUCTWORK,
    PLUMBING,
    StencilScale { also: &["vehicles-classic"], ..plan_plausible("vehicles") },
    StencilScale { also: &["planting-classic"], ..plan_plausible("planting") },
    IRRIGATION,
    plan_plausible("shop-floor-machines"),
    plan_plausible("shop-floor-storage"),
    WAREHOUSE_SHIPPING,
    SPORT_FIELDS,
    PARKING_ROADS,
    CRIME_SCENE_INDOOR,
    CRIME_SCENE_EVIDENCE,
    CRIME_SCENE_OUTDOOR,
    // Plan symbols.
    ELECTRICAL_TELECOM,
    HVAC_EQUIPMENT,
    HVAC_CONTROLS,
    HVAC_CONTROLS_EQUIPMENT,
    PIPES_1,
    PIPES_2,
    VALVES_1,
    VALVES_2,
    ALARM_ACCESS_CONTROL,
    INITIATION_ANNUNCIATION,
    VIDEO_SURVEILLANCE,
    POINTS_OF_INTEREST,
    // Map pieces.
    map("road-shapes", UnitScale::one(Sample, "1:1 in a public sample (1 repository)")),
    map("metro-shapes", UnitScale::one(Sample, "1:1 in a public sample (1 repository)")),
    map("landmark-shapes", MAP),
    map("recreation-shapes", MAP),
    map("transportation-shapes", MAP),
    map("directional-map-3d", MAP),
    // Drawing aids.
    StencilScale {
        unknown: &["the measured straight callout (25 mm on paper at 1:1, 1:50 and 1:200) names no template page"],
        ..aids("annotations")
    },
    DIMENSIONING_ARCHITECTURAL,
    DIMENSIONING_ENGINEERING,
    StencilScale {
        unknown: &["the measured US Measure tool (1 in on paper at 1:48, 1:50 and 1:120) names no template page"],
        ..aids("drawing-tools")
    },
    aids("title-blocks"),
    // Rack and assembly.
    RACK_EQUIPMENT,
    ME_FASTENERS_1,
    StencilScale { unknown: &["no master of the stencil was sampled on a template"], ..assembly("me-fasteners-2") },
    ME_SPRINGS_BEARINGS,
    ME_WELDING_SYMBOLS,
    ME_GDT,
];
