//! What the mechanical and process engineering family registers of its 526 masters, a transcription of `/` by `work/parse.txt`
//! and `work/emit.txt` of the task's run folder: the display names, what the catalogue knows of each master by its identity (its observed size, menu rows, layer, count of
//! connection points and what nobody knows), its Shape Data, its search words and its handles' tips.
//!
//! A string row the specs give as the number "0.0000" (a row the reference never filled) is written empty.

#![allow(clippy::approx_constant, reason = "the spec's own rounded numbers, transcribed as it writes them")]

use crate::draw::actions::{Behaviour, Dialog, Literal, Local};
use crate::report;
use crate::stencil::dress::{Dress, FieldDef, FieldKind, More};
use crate::stencil::{ActionRow, Catalog, Outline, Points, Size, Sizes, mm};

/// The placeholder outline of a figure: the family's finisher writes the geometry.
pub(in crate::stencil) const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// The titles of the 16 stencils.
pub(in crate::stencil) const STENCIL_NAMES: [(&str, &str); 16] = [
    ("me-fluid-power-valve-assembly", "Fluid Power - Valve Assembly"),
    ("me-fluid-power-equipment", "Fluid Power - Equipment"),
    ("me-fluid-power-valves", "Fluid Power - Valves"),
    ("me-fasteners-1", "Fasteners 1"),
    ("me-fasteners-2", "Fasteners 2"),
    ("me-springs-bearings", "Springs and Bearings"),
    ("me-welding-symbols", "Welding Symbols"),
    ("me-gdt", "Geometric Dimensioning and Tolerancing"),
    ("pe-equipment-general", "Equipment - General"),
    ("pe-heat-exchangers", "Equipment - Heat Exchangers"),
    ("pe-pumps", "Equipment - Pumps"),
    ("pe-vessels", "Equipment - Vessels"),
    ("pe-instruments", "Instruments"),
    ("pe-pipelines", "Pipelines"),
    ("pe-valves-fittings", "Valves and Fittings"),
    ("pe-annotations", "Process Annotations"),
];

/// The display names of the 526 masters.
pub(in crate::stencil) static MASTER_NAMES: [(&str, &str); 526] = [
    ("me-fluid-power-valve-assembly.2-position-2-3-4-port", "2 position 2, 3, 4 port"),
    ("me-fluid-power-valve-assembly.2-position-5-port", "2 position 5 port"),
    ("me-fluid-power-valve-assembly.3-position-2-3-4-port", "3 position 2, 3, 4 port"),
    ("me-fluid-power-valve-assembly.3-position-5-port", "3 position 5-port"),
    ("me-fluid-power-valve-assembly.4-position-2-3-4-port", "4 position 2, 3, 4 port"),
    ("me-fluid-power-valve-assembly.4-position-5-port", "4 position 5-port"),
    ("me-fluid-power-valve-assembly.box", "Box"),
    ("me-fluid-power-valve-assembly.2-port", "2-port"),
    ("me-fluid-power-valve-assembly.2-port-closed", "2-port closed"),
    ("me-fluid-power-valve-assembly.3-port", "3-port"),
    ("me-fluid-power-valve-assembly.3-port-crossover", "3-port crossover"),
    ("me-fluid-power-valve-assembly.4-port", "4-port"),
    ("me-fluid-power-valve-assembly.4-port-closed", "4-port closed"),
    ("me-fluid-power-valve-assembly.4-port-crossed", "4-port crossed"),
    ("me-fluid-power-valve-assembly.4-port-tandem", "4-port tandem"),
    ("me-fluid-power-valve-assembly.4-port-open", "4-port open"),
    ("me-fluid-power-valve-assembly.4-port-semi-connected", "4-port semi-connected"),
    ("me-fluid-power-valve-assembly.4-port-crossover", "4-port crossover"),
    ("me-fluid-power-valve-assembly.5-port", "5-port"),
    ("me-fluid-power-valve-assembly.5-port-closed", "5-port closed"),
    ("me-fluid-power-valve-assembly.5-port-crossover", "5-port crossover"),
    ("me-fluid-power-valve-assembly.spring", "Spring"),
    ("me-fluid-power-valve-assembly.plunger", "Plunger"),
    ("me-fluid-power-valve-assembly.roller", "Roller"),
    ("me-fluid-power-valve-assembly.manual-override", "Manual override"),
    ("me-fluid-power-valve-assembly.pull-push-button", "Pull/push button"),
    ("me-fluid-power-valve-assembly.lever", "Lever"),
    ("me-fluid-power-valve-assembly.pedal-treadle", "Pedal/treadle"),
    ("me-fluid-power-valve-assembly.electric-rotor", "Electric rotor"),
    ("me-fluid-power-valve-assembly.electric-linear", "Electric (linear)"),
    ("me-fluid-power-valve-assembly.pilot-operated", "Pilot-operated"),
    ("me-fluid-power-valve-assembly.detent", "Detent"),
    ("me-fluid-power-valve-assembly.latch", "Latch"),
    ("me-fluid-power-valve-assembly.over-center", "Over-center"),
    ("me-fluid-power-valve-assembly.rod", "Rod"),
    ("me-fluid-power-valve-assembly.shaft", "Shaft"),
    ("me-fluid-power-valve-assembly.arrow", "Arrow"),
    ("me-fluid-power-valve-assembly.variable-arrow", "Variable arrow"),
    ("me-fluid-power-valve-assembly.curved-arrow", "Curved arrow"),
    ("me-fluid-power-valve-assembly.fluid-flow", "Fluid flow"),
    ("me-fluid-power-valve-assembly.fluid-energy", "Fluid energy"),
    ("me-fluid-power-valve-assembly.air-exhaust-port", "Air exhaust port"),
    ("me-fluid-power-valve-assembly.air-bleed", "Air bleed"),
    ("me-fluid-power-valve-assembly.flexible-line", "Flexible line"),
    ("me-fluid-power-valve-assembly.rotary-connection", "Rotary connection"),
    ("me-fluid-power-valve-assembly.junction-dot", "Junction dot"),
    ("me-fluid-power-valve-assembly.junction-crossing", "Junction/crossing"),
    ("me-fluid-power-valve-assembly.closed-path", "Closed path"),
    ("me-fluid-power-valve-assembly.closed-path-double", "Closed path (double)"),
    ("me-fluid-power-valve-assembly.electric", "Electric"),
    ("me-fluid-power-valve-assembly.restriction", "Restriction"),
    ("me-fluid-power-valve-assembly.temperature", "Temperature"),
    ("me-fluid-power-equipment.pump-motor-simple", "Pump/motor (simple)"),
    ("me-fluid-power-equipment.pump-motor-1", "Pump/motor 1"),
    ("me-fluid-power-equipment.pump-motor-2", "Pump/motor 2"),
    ("me-fluid-power-equipment.air-compressor", "Air compressor"),
    ("me-fluid-power-equipment.actuator-semi-rotary", "Actuator (semi-rotary)"),
    ("me-fluid-power-equipment.drive-unit", "Drive unit"),
    ("me-fluid-power-equipment.single-acting", "Single-acting"),
    ("me-fluid-power-equipment.double-acting", "Double-acting"),
    ("me-fluid-power-equipment.double-acting-magnetic", "Double-acting magnetic"),
    ("me-fluid-power-equipment.double-ended", "Double-ended"),
    ("me-fluid-power-equipment.telescopic", "Telescopic"),
    ("me-fluid-power-equipment.actuator", "Actuator"),
    ("me-fluid-power-equipment.intensifier", "Intensifier"),
    ("me-fluid-power-equipment.actuator-intensifier", "Actuator/intensifier"),
    ("me-fluid-power-equipment.accumulator", "Accumulator"),
    ("me-fluid-power-equipment.air-receiver", "Air receiver"),
    ("me-fluid-power-equipment.energy-source", "Energy source"),
    ("me-fluid-power-equipment.energy-source-1", "Energy source 1"),
    ("me-fluid-power-equipment.vented-reservoir", "Vented reservoir"),
    ("me-fluid-power-equipment.sealed-reservoir", "Sealed reservoir"),
    ("me-fluid-power-equipment.drain", "Drain"),
    ("me-fluid-power-equipment.filter", "Filter"),
    ("me-fluid-power-equipment.separator", "Separator"),
    ("me-fluid-power-equipment.air-dryer-lubricator", "Air dryer/lubricator"),
    ("me-fluid-power-equipment.air-service-unit", "Air service unit"),
    ("me-fluid-power-equipment.heat-exchanger", "Heat exchanger"),
    ("me-fluid-power-equipment.silencer", "Silencer"),
    ("me-fluid-power-equipment.pressure-gauge", "Pressure gauge"),
    ("me-fluid-power-equipment.thermometer", "Thermometer"),
    ("me-fluid-power-equipment.flow-indicator", "Flow indicator"),
    ("me-fluid-power-equipment.flowmeter", "Flowmeter"),
    ("me-fluid-power-equipment.tachometer", "Tachometer"),
    ("me-fluid-power-equipment.switch-transducer", "Switch/transducer"),
    ("me-fluid-power-equipment.pulse-counter-1", "Pulse counter 1"),
    ("me-fluid-power-equipment.pulse-counter-2", "Pulse counter 2"),
    ("me-fluid-power-valves.2-2-valve", "2/2 valve"),
    ("me-fluid-power-valves.3-2-valve", "3/2 valve"),
    ("me-fluid-power-valves.4-2-valve", "4/2 valve"),
    ("me-fluid-power-valves.5-2-valve", "5/2 valve"),
    ("me-fluid-power-valves.4-3-valve", "4/3 valve"),
    ("me-fluid-power-valves.5-3-valve", "5/3 valve"),
    ("me-fluid-power-valves.cartridge-valve", "Cartridge valve"),
    ("me-fluid-power-valves.restrictor-valve", "Restrictor valve"),
    ("me-fluid-power-valves.gate-valve", "Gate-valve"),
    ("me-fluid-power-valves.one-way-restrictor", "One-way restrictor"),
    ("me-fluid-power-valves.flow-control", "Flow control"),
    ("me-fluid-power-valves.flow-divider", "Flow divider"),
    ("me-fluid-power-valves.non-return", "Non-return"),
    ("me-fluid-power-valves.shuttle-valve", "Shuttle valve"),
    ("me-fluid-power-valves.quick-exhaust", "Quick exhaust"),
    ("me-fluid-power-valves.coupling-connected", "Coupling (connected)"),
    ("me-fluid-power-valves.coupling-disconnected", "Coupling (disconnected)"),
    ("me-fluid-power-valves.pressure-relief", "Pressure relief"),
    ("me-fluid-power-valves.pressure-relief-2", "Pressure relief 2"),
    ("me-fluid-power-valves.pressure-relief-e", "Pressure relief (E)"),
    ("me-fluid-power-valves.pressure-reducing", "Pressure reducing"),
    ("me-fasteners-1.square-head", "Square head"),
    ("me-fasteners-1.square-head-top", "Square head top"),
    ("me-fasteners-1.hex-head", "Hex head"),
    ("me-fasteners-1.hex-head-top", "Hex head top"),
    ("me-fasteners-1.hex-socket", "Hex socket"),
    ("me-fasteners-1.hex-socket-top", "Hex socket top"),
    ("me-fasteners-1.hex-shoulder", "Hex shoulder"),
    ("me-fasteners-1.shoulder-slotted", "Shoulder (slotted)"),
    ("me-fasteners-1.wing-screw", "Wing screw"),
    ("me-fasteners-1.wing-screw-top", "Wing screw top"),
    ("me-fasteners-1.panhead-slotted", "Panhead (slotted)"),
    ("me-fasteners-1.panhead-top", "Panhead top"),
    ("me-fasteners-1.roundhead-slotted", "Roundhead (slotted)"),
    ("me-fasteners-1.roundhead-top", "Roundhead top"),
    ("me-fasteners-1.countersunk-slotted", "Countersunk (slotted)"),
    ("me-fasteners-1.countersunk-top", "Countersunk top"),
    ("me-fasteners-1.raised-ck-slotted", "Raised ck. (slotted)"),
    ("me-fasteners-1.raised-ck-top", "Raised ck. top"),
    ("me-fasteners-1.fillister-slotted", "Fillister (slotted)"),
    ("me-fasteners-1.fillister-top", "Fillister top"),
    ("me-fasteners-1.cheese-head-slotted", "Cheese head (slotted)"),
    ("me-fasteners-1.cheese-head-top", "Cheese head top"),
    ("me-fasteners-1.panhead-type-z-cross-recess", "Panhead (type Z cross recess)"),
    ("me-fasteners-1.raised-ck-type-z-cross-recess", "Raised ck. (type Z cross recess)"),
    ("me-fasteners-1.countersunk-type-z-cross-recess", "Countersunk (type Z cross recess)"),
    ("me-fasteners-1.type-z-cross-recess-top-1", "Type Z cross recess top 1"),
    ("me-fasteners-1.type-z-cross-recess-top-2", "Type Z cross recess top 2"),
    ("me-fasteners-1.square-nut", "Square nut"),
    ("me-fasteners-1.square-nut-top", "Square nut top"),
    ("me-fasteners-1.hex-nut", "Hex nut"),
    ("me-fasteners-1.hex-nut-top", "Hex nut top"),
    ("me-fasteners-1.hex-jam-nut", "Hex jam nut"),
    ("me-fasteners-1.hex-cap-nut", "Hex cap nut"),
    ("me-fasteners-1.wing-nut-1", "Wing nut 1"),
    ("me-fasteners-1.wing-nut-2", "Wing nut 2"),
    ("me-fasteners-1.wing-nut-top", "Wing nut top"),
    ("me-fasteners-2.square-head-set", "Square head set"),
    ("me-fasteners-2.square-set-top", "Square set top"),
    ("me-fasteners-2.slotted-head-set", "Slotted head set"),
    ("me-fasteners-2.slotted-set-top", "Slotted set top"),
    ("me-fasteners-2.hex-head-set", "Hex head set"),
    ("me-fasteners-2.hex-set-top", "Hex set top"),
    ("me-fasteners-2.hex-bevel-head-set", "Hex-bevel head set"),
    ("me-fasteners-2.hex-bevel-set-top", "Hex-bevel set top"),
    ("me-fasteners-2.fluted-head-set", "Fluted head set"),
    ("me-fasteners-2.fluted-set-top", "Fluted set top"),
    ("me-fasteners-2.round-head-rivet", "Round head rivet"),
    ("me-fasteners-2.thin-round-head-rivet", "Thin round head rivet"),
    ("me-fasteners-2.truss-head-rivet", "Truss head rivet"),
    ("me-fasteners-2.pan-head-rivet", "Pan head rivet"),
    ("me-fasteners-2.collar-head-rivet", "Collar head rivet"),
    ("me-fasteners-2.flat-head-rivet", "Flat head rivet"),
    ("me-fasteners-2.countersunk-rivet-1", "Countersunk rivet 1"),
    ("me-fasteners-2.countersunk-rivet-2", "Countersunk rivet 2"),
    ("me-fasteners-2.washer", "Washer"),
    ("me-fasteners-2.washer-top", "Washer top"),
    ("me-fasteners-2.washer-chamfer", "Washer (chamfer)"),
    ("me-fasteners-2.washer-top-chamfer", "Washer top (chamfer)"),
    ("me-fasteners-2.spring-lock-washer", "Spring lock washer"),
    ("me-fasteners-2.spring-lock-washer-top", "Spring lock washer top"),
    ("me-fasteners-2.taper-pin", "Taper pin"),
    ("me-fasteners-2.stud", "Stud"),
    ("me-fasteners-2.ball-plunger", "Ball plunger"),
    ("me-springs-bearings.general", "General"),
    ("me-springs-bearings.deep-groove", "Deep groove"),
    ("me-springs-bearings.angular-contact", "Angular contact"),
    ("me-springs-bearings.angular-cont-dbl", "Angular cont. (dbl.)"),
    ("me-springs-bearings.self-aligning-double", "Self aligning (double)"),
    ("me-springs-bearings.thrust", "Thrust"),
    ("me-springs-bearings.cylindrical-roller", "Cylindrical roller"),
    ("me-springs-bearings.cylindrical-roller-dbl", "Cylindrical roller (dbl.)"),
    ("me-springs-bearings.taper-roller", "Taper roller"),
    ("me-springs-bearings.needle-roller", "Needle roller"),
    ("me-springs-bearings.spherical-roller-dbl", "Spherical roller (dbl.)"),
    ("me-springs-bearings.helical-spring", "Helical spring"),
    ("me-springs-bearings.spring-hook", "Spring hook"),
    ("me-springs-bearings.gear", "Gear"),
    ("me-springs-bearings.tapered-shaft", "Tapered shaft"),
    ("me-springs-bearings.tapered-key", "Tapered key"),
    ("me-springs-bearings.round-key", "Round key"),
    ("me-springs-bearings.keyway", "Keyway"),
    ("me-springs-bearings.countersunk-hole", "Countersunk hole"),
    ("me-springs-bearings.threaded-hole-1", "Threaded hole 1"),
    ("me-springs-bearings.threaded-hole-2", "Threaded hole 2"),
    ("me-springs-bearings.through-hole", "Through hole"),
    ("me-springs-bearings.chamfer", "Chamfer"),
    ("me-springs-bearings.undercut", "Undercut"),
    ("me-springs-bearings.centering-bore", "Centering bore"),
    ("me-springs-bearings.cutaway", "Cutaway"),
    ("me-springs-bearings.spindle-end", "Spindle end"),
    ("me-welding-symbols.arrow", "Arrow"),
    ("me-welding-symbols.arrow-with-bend", "Arrow with bend"),
    ("me-welding-symbols.additional-arrow", "Additional arrow"),
    ("me-welding-symbols.text-block", "Text block"),
    ("me-welding-symbols.fillet", "Fillet"),
    ("me-welding-symbols.square-groove", "Square groove"),
    ("me-welding-symbols.v-groove", "V-groove"),
    ("me-welding-symbols.bevel-groove", "Bevel groove"),
    ("me-welding-symbols.u-groove", "U-groove"),
    ("me-welding-symbols.j-groove", "J-groove"),
    ("me-welding-symbols.flare-v-groove", "Flare V groove"),
    ("me-welding-symbols.flare-bevel-groove", "Flare bevel groove"),
    ("me-welding-symbols.scarf", "Scarf"),
    ("me-welding-symbols.spot", "Spot"),
    ("me-welding-symbols.resistance-seam", "Resistance seam"),
    ("me-welding-symbols.slot-plug", "Slot/plug"),
    ("me-welding-symbols.stud", "Stud"),
    ("me-welding-symbols.surfacing", "Surfacing"),
    ("me-welding-symbols.flange-edge", "Flange edge"),
    ("me-welding-symbols.flange-corner", "Flange corner"),
    ("me-welding-symbols.backing", "Backing"),
    ("me-welding-symbols.backing-spacer", "Backing/spacer"),
    ("me-welding-symbols.melt-thru", "Melt thru"),
    ("me-welding-symbols.insert", "Insert"),
    ("me-welding-symbols.contours", "Contours"),
    ("me-welding-symbols.contours-angled", "Contours - angled"),
    ("me-welding-symbols.field-weld", "Field weld"),
    ("me-gdt.datum-symbol", "Datum symbol"),
    ("me-gdt.datum-old", "Datum (old)"),
    ("me-gdt.datum-new", "Datum (new)"),
    ("me-gdt.datum-targets", "Datum targets"),
    ("me-gdt.simple-frame", "Simple frame"),
    ("me-gdt.basic-frame", "Basic frame"),
    ("me-gdt.1-datum-frame", "1 datum frame"),
    ("me-gdt.2-datum-frame", "2 datum frame"),
    ("me-gdt.3-datum-frame", "3 datum frame"),
    ("me-gdt.straightness", "Straightness"),
    ("me-gdt.flatness", "Flatness"),
    ("me-gdt.circularity", "Circularity"),
    ("me-gdt.cylindricity", "Cylindricity"),
    ("me-gdt.line-profile", "Line profile"),
    ("me-gdt.surface-profile", "Surface profile"),
    ("me-gdt.parallelism", "Parallelism"),
    ("me-gdt.perpendicularity", "Perpendicularity"),
    ("me-gdt.angularity", "Angularity"),
    ("me-gdt.position", "Position"),
    ("me-gdt.concentricity", "Concentricity"),
    ("me-gdt.symmetry", "Symmetry"),
    ("me-gdt.circular-runout", "Circular runout"),
    ("me-gdt.total-runout", "Total runout"),
    ("me-gdt.material-condition", "Material condition"),
    ("me-gdt.statistical-tolerance", "Statistical tolerance"),
    ("me-gdt.diameter", "Diameter"),
    ("me-gdt.arc-length", "Arc length"),
    ("me-gdt.counterbore-spotface", "Counterbore/spotface"),
    ("me-gdt.countersink", "Countersink"),
    ("me-gdt.depth", "Depth"),
    ("me-gdt.slope", "Slope"),
    ("me-gdt.conical-taper", "Conical taper"),
    ("me-gdt.surface-finish", "Surface finish"),
    ("me-gdt.callout", "Callout"),
    ("me-gdt.box-callout", "Box callout"),
    ("me-gdt.all-around-callout", "All around callout"),
    ("me-gdt.text-block", "Text block"),
    ("pe-equipment-general.breaker", "Breaker"),
    ("pe-equipment-general.crusher", "Crusher"),
    ("pe-equipment-general.roll-crusher", "Roll crusher"),
    ("pe-equipment-general.hammer-crusher", "Hammer crusher"),
    ("pe-equipment-general.various-crushers-1", "Various crushers 1"),
    ("pe-equipment-general.various-crushers-2", "Various crushers 2"),
    ("pe-equipment-general.ball-mill", "Ball mill"),
    ("pe-equipment-general.various-mills", "Various mills"),
    ("pe-equipment-general.mixer", "Mixer"),
    ("pe-equipment-general.various-mixers", "Various mixers"),
    ("pe-equipment-general.kneader", "Kneader"),
    ("pe-equipment-general.various-kneaders", "Various kneaders"),
    ("pe-equipment-general.blender", "Blender"),
    ("pe-equipment-general.double-blender", "Double blender"),
    ("pe-equipment-general.fluid-separators", "Fluid separators"),
    ("pe-equipment-general.cyclone-1", "Cyclone 1"),
    ("pe-equipment-general.cyclone-2", "Cyclone 2"),
    ("pe-equipment-general.centrifuge-1", "Centrifuge 1"),
    ("pe-equipment-general.centrifuge-2", "Centrifuge 2"),
    ("pe-equipment-general.filter-1", "Filter 1"),
    ("pe-equipment-general.filter-2", "Filter 2"),
    ("pe-equipment-general.rotary-filter", "Rotary filter"),
    ("pe-equipment-general.screen", "Screen"),
    ("pe-equipment-general.electromagnet", "Electromagnet"),
    ("pe-equipment-general.briquetting-machine", "Briquetting machine"),
    ("pe-equipment-general.prill-tower", "Prill tower"),
    ("pe-equipment-general.dryer", "Dryer"),
    ("pe-equipment-general.conveyor", "Conveyor"),
    ("pe-equipment-general.conveyor-wheel", "Conveyor wheel"),
    ("pe-equipment-general.boom-loader", "Boom loader"),
    ("pe-equipment-general.scraper-conveyor", "Scraper conveyor"),
    ("pe-equipment-general.screw-conveyor", "Screw conveyor"),
    ("pe-equipment-general.elevator-1", "Elevator 1"),
    ("pe-equipment-general.elevator-2", "Elevator 2"),
    ("pe-equipment-general.skip-hoist", "Skip hoist"),
    ("pe-equipment-general.overhead-conveyor", "Overhead conveyor"),
    ("pe-equipment-general.hoists", "Hoists"),
    ("pe-equipment-general.electric-motor", "Electric motor"),
    ("pe-equipment-general.tank-truck", "Tank truck"),
    ("pe-equipment-general.tank-car", "Tank car"),
    ("pe-heat-exchangers.heat-exchanger-1", "Heat exchanger 1"),
    ("pe-heat-exchangers.heat-exchanger-2", "Heat exchanger 2"),
    ("pe-heat-exchangers.shell-and-tube", "Shell and tube"),
    ("pe-heat-exchangers.tube-bundle-1", "Tube bundle 1"),
    ("pe-heat-exchangers.tube-bundle-2", "Tube bundle 2"),
    ("pe-heat-exchangers.double-pipe-type", "Double pipe type"),
    ("pe-heat-exchangers.plate-type", "Plate type"),
    ("pe-heat-exchangers.finned-tube", "Finned tube"),
    ("pe-heat-exchangers.kettle-reboiler", "Kettle reboiler"),
    ("pe-heat-exchangers.condenser", "Condenser"),
    ("pe-heat-exchangers.evaporative-condenser", "Evaporative Condenser"),
    ("pe-heat-exchangers.condenser-air-cooled", "Condenser (air cooled)"),
    ("pe-heat-exchangers.air-blown-cooler", "Air-blown cooler"),
    ("pe-heat-exchangers.chilling-evaporator", "Chilling evaporator"),
    ("pe-heat-exchangers.air-cooling-evaporator", "Air cooling evaporator"),
    ("pe-heat-exchangers.refrigerators", "Refrigerators"),
    ("pe-heat-exchangers.oil-separator", "Oil separator"),
    ("pe-heat-exchangers.boiler", "Boiler"),
    ("pe-heat-exchangers.fired-heater", "Fired heater"),
    ("pe-heat-exchangers.oil-burner", "Oil burner"),
    ("pe-heat-exchangers.automatic-stoker", "Automatic stoker"),
    ("pe-heat-exchangers.cooling-tower-1", "Cooling tower 1"),
    ("pe-heat-exchangers.cooling-tower-2", "Cooling tower 2"),
    ("pe-heat-exchangers.cooling-tower", "Cooling tower"),
    ("pe-heat-exchangers.extractor-hood", "Extractor hood"),
    ("pe-heat-exchangers.autoclave", "Autoclave"),
    ("pe-heat-exchangers.fan-blades", "Fan blades"),
    ("pe-heat-exchangers.triple-fan-blades", "Triple fan blades"),
    ("pe-pumps.centrifugal-pump", "Centrifugal pump"),
    ("pe-pumps.in-line-pump", "In-line pump"),
    ("pe-pumps.positive-displacement", "Positive displacement"),
    ("pe-pumps.rotary-pump-1", "Rotary pump 1"),
    ("pe-pumps.rotary-pump-2", "Rotary pump 2"),
    ("pe-pumps.reciprocating-pump-2", "Reciprocating pump 2"),
    ("pe-pumps.reciprocating-pump-compressor", "Reciprocating pump/compressor"),
    ("pe-pumps.proportioning-pump", "Proportioning pump"),
    ("pe-pumps.selectable-pump-1", "Selectable pump 1"),
    ("pe-pumps.selectable-pump-2", "Selectable pump 2"),
    ("pe-pumps.selectable-pump-3", "Selectable pump 3"),
    ("pe-pumps.selectable-compressor-1", "Selectable compressor 1"),
    ("pe-pumps.selectable-compressor-2", "Selectable compressor 2"),
    ("pe-pumps.selectable-compressor-3", "Selectable compressor 3"),
    ("pe-pumps.rotary-compressor", "Rotary compressor"),
    ("pe-pumps.compressor-turbine", "Compressor/turbine"),
    ("pe-pumps.motor-driven-turbine", "Motor driven turbine"),
    ("pe-pumps.selectable-fan-1", "Selectable fan 1"),
    ("pe-pumps.selectable-fan-2", "Selectable fan 2"),
    ("pe-pumps.centrifugal-fan", "Centrifugal fan"),
    ("pe-pumps.axial-flow-fan-1", "Axial flow fan 1"),
    ("pe-pumps.axial-flow-fan-2", "Axial flow fan 2"),
    ("pe-pumps.fan-blades", "Fan blades"),
    ("pe-pumps.triple-fan-blades", "Triple fan blades"),
    ("pe-pumps.ejector-injector", "Ejector/injector"),
    ("pe-pumps.spray", "Spray"),
    ("pe-vessels.vessel", "Vessel"),
    ("pe-vessels.column", "Column"),
    ("pe-vessels.tray-column", "Tray column"),
    ("pe-vessels.fluid-contacting", "Fluid contacting"),
    ("pe-vessels.reaction-vessel", "Reaction vessel"),
    ("pe-vessels.autoclave", "Autoclave"),
    ("pe-vessels.tank", "Tank"),
    ("pe-vessels.open-tank", "Open tank"),
    ("pe-vessels.closed-tank", "Closed tank"),
    ("pe-vessels.covered-tank", "Covered tank"),
    ("pe-vessels.clarifier", "Clarifier"),
    ("pe-vessels.gas-holder", "Gas holder"),
    ("pe-vessels.storage-sphere", "Storage sphere"),
    ("pe-vessels.barrel", "Barrel"),
    ("pe-vessels.gas-cylinder", "Gas cylinder"),
    ("pe-vessels.bag", "Bag"),
    ("pe-vessels.carrying-vessel", "Carrying vessel"),
    ("pe-vessels.tray-dashed", "Tray (dashed)"),
    ("pe-vessels.tray-solid", "Tray (solid)"),
    ("pe-vessels.water-surface", "Water surface"),
    ("pe-vessels.branch-fitting", "Branch fitting"),
    ("pe-vessels.access-point", "Access point"),
    ("pe-vessels.flanged-access-point", "Flanged access point"),
    ("pe-instruments.indicator", "Indicator"),
    ("pe-instruments.indicator-2", "Indicator 2"),
    ("pe-instruments.dashed-mid-line", "Dashed mid-line"),
    ("pe-instruments.steam-traced", "Steam traced"),
    ("pe-instruments.level-meter", "Level Meter"),
    ("pe-instruments.double", "Double"),
    ("pe-instruments.light", "Light"),
    ("pe-instruments.crt", "CRT"),
    ("pe-instruments.crt-2", "CRT 2"),
    ("pe-instruments.plc", "PLC"),
    ("pe-instruments.plc-2", "PLC 2"),
    ("pe-instruments.computer", "Computer"),
    ("pe-instruments.computer-2", "Computer 2"),
    ("pe-instruments.pressure-gauges", "Pressure gauges"),
    ("pe-instruments.thermometers", "Thermometers"),
    ("pe-instruments.flowmeters", "Flowmeters"),
    ("pe-instruments.level-meters", "Level meters"),
    ("pe-instruments.indicator-recorder", "Indicator/recorder"),
    ("pe-instruments.venturi", "Venturi"),
    ("pe-instruments.flowmeter", "Flowmeter"),
    ("pe-instruments.rotameter", "Rotameter"),
    ("pe-instruments.vortex-sensor", "Vortex sensor"),
    ("pe-instruments.propeller-meter", "Propeller meter"),
    ("pe-instruments.generic-utility", "Generic Utility"),
    ("pe-instruments.converter", "Converter"),
    ("pe-instruments.operator-box", "Operator Box"),
    ("pe-instruments.and-gate", "AND gate"),
    ("pe-instruments.or-gate", "OR gate"),
    ("pe-instruments.not-gate", "NOT gate"),
    ("pe-instruments.correcting-element", "Correcting element"),
    ("pe-instruments.diamond", "Diamond"),
    ("pe-instruments.signal", "Signal"),
    ("pe-instruments.data", "Data"),
    ("pe-instruments.pneumatic", "Pneumatic"),
    ("pe-instruments.pneumatic-2", "Pneumatic 2"),
    ("pe-instruments.pneumatic-binary", "Pneumatic Binary"),
    ("pe-instruments.electric", "Electric"),
    ("pe-instruments.electric-2", "Electric 2"),
    ("pe-instruments.electric-3", "Electric 3"),
    ("pe-instruments.electric-binary", "Electric Binary"),
    ("pe-instruments.electric-binary-2", "Electric Binary 2"),
    ("pe-instruments.capillary-tube", "Capillary Tube"),
    ("pe-instruments.hydraulic", "Hydraulic"),
    ("pe-instruments.hydraulic-2", "Hydraulic 2"),
    ("pe-instruments.electromagnetic", "Electromagnetic"),
    ("pe-instruments.electromagnetic-2", "Electromagnetic 2"),
    ("pe-instruments.heated-cooled", "Heated/cooled"),
    ("pe-instruments.heat-trace", "Heat Trace"),
    ("pe-instruments.mechanical", "Mechanical"),
    ("pe-instruments.mechanical-2", "Mechanical 2"),
    ("pe-instruments.pid-signal", "PID Signal"),
    ("pe-instruments.pid-data", "PID Data"),
    ("pe-instruments.pid-pneumatic", "PID Pneumatic"),
    ("pe-instruments.pid-pneumatic-2", "PID Pneumatic 2"),
    ("pe-instruments.pid-pneumatic-binary", "PID Pneumatic Binary"),
    ("pe-instruments.pid-electric", "PID Electric"),
    ("pe-instruments.pid-electric-2", "PID Electric 2"),
    ("pe-instruments.pid-electrical-3", "PID Electrical 3"),
    ("pe-instruments.pid-electric-binary", "PID Electric Binary"),
    ("pe-instruments.pid-electrical-binary-2", "PID Electrical Binary 2"),
    ("pe-instruments.pid-capillary-tube", "PID Capillary Tube"),
    ("pe-instruments.pid-hydraulic", "PID Hydraulic"),
    ("pe-instruments.pid-hydraulic-2", "PID Hydraulic 2"),
    ("pe-instruments.pid-electromagnetic", "PID Electromagnetic"),
    ("pe-instruments.pid-electromagnetic-2", "PID Electromagnetic 2"),
    ("pe-instruments.pid-heated-cooled", "PID Heated/cooled"),
    ("pe-instruments.pid-heat-trace", "PID Heat Trace"),
    ("pe-instruments.pid-mechanical", "PID Mechanical"),
    ("pe-instruments.pid-mechanical-2", "PID Mechanical 2"),
    ("pe-pipelines.major-pipeline", "Major Pipeline"),
    ("pe-pipelines.major-pipeline-r", "Major Pipeline R"),
    ("pe-pipelines.major-pipeline-l", "Major Pipeline L"),
    ("pe-pipelines.minor-pipeline", "Minor Pipeline"),
    ("pe-pipelines.minor-pipeline-r", "Minor Pipeline R"),
    ("pe-pipelines.minor-pipeline-l", "Minor Pipeline L"),
    ("pe-valves-fittings.gate-valve", "Gate valve"),
    ("pe-valves-fittings.wedge-parallel", "Wedge/parallel"),
    ("pe-valves-fittings.globe-valve", "Globe valve"),
    ("pe-valves-fittings.ball-valve", "Ball valve"),
    ("pe-valves-fittings.plug-valve", "Plug valve"),
    ("pe-valves-fittings.butterfly-valve", "Butterfly valve"),
    ("pe-valves-fittings.diaphragm-valve", "Diaphragm valve"),
    ("pe-valves-fittings.needle-valve", "Needle valve"),
    ("pe-valves-fittings.screw-down-valve", "Screw-down valve"),
    ("pe-valves-fittings.flanged-valve", "Flanged valve"),
    ("pe-valves-fittings.angle-valve", "Angle valve"),
    ("pe-valves-fittings.check-valve", "Check valve"),
    ("pe-valves-fittings.stop-check-valve", "Stop check valve"),
    ("pe-valves-fittings.relief-valves", "Relief valves"),
    ("pe-valves-fittings.relief-angle", "Relief (angle)"),
    ("pe-valves-fittings.powered-valve", "Powered valve"),
    ("pe-valves-fittings.reducing-valve", "Reducing valve"),
    ("pe-valves-fittings.float-operated", "Float operated"),
    ("pe-valves-fittings.characterized-port", "Characterized port"),
    ("pe-valves-fittings.3-way-plug-valve", "3-way Plug Valve"),
    ("pe-valves-fittings.mixing-valve", "Mixing valve"),
    ("pe-valves-fittings.valve-manifold", "Valve Manifold"),
    ("pe-valves-fittings.general-joint", "General joint"),
    ("pe-valves-fittings.butt-weld", "Butt weld"),
    ("pe-valves-fittings.flanged-bolted", "Flanged/bolted"),
    ("pe-valves-fittings.soldered-solvent", "Soldered/solvent"),
    ("pe-valves-fittings.screwed-joints", "Screwed joints"),
    ("pe-valves-fittings.socket-with-spigot", "Socket with spigot"),
    ("pe-valves-fittings.sleeve-joint", "Sleeve joint"),
    ("pe-valves-fittings.socket-weld", "Socket weld"),
    ("pe-valves-fittings.swivel-joint", "Swivel joint"),
    ("pe-valves-fittings.electrically-bonded", "Electrically bonded"),
    ("pe-valves-fittings.electrically-insulated", "Electrically insulated"),
    ("pe-valves-fittings.reducer", "Reducer"),
    ("pe-valves-fittings.end-caps-1", "End caps 1"),
    ("pe-valves-fittings.end-caps-2", "End caps 2"),
    ("pe-valves-fittings.bursting-disc", "Bursting disc"),
    ("pe-valves-fittings.flame-arrester", "Flame arrester"),
    ("pe-valves-fittings.strainer", "Strainer"),
    ("pe-valves-fittings.y-strainer", "Y strainer"),
    ("pe-valves-fittings.separator", "Separator"),
    ("pe-valves-fittings.liquid-seal-open-closed", "Liquid seal open/closed"),
    ("pe-valves-fittings.exhaust-silencer", "Exhaust silencer"),
    ("pe-valves-fittings.drain-silencer", "Drain silencer"),
    ("pe-valves-fittings.tundish", "Tundish"),
    ("pe-valves-fittings.bell-mouth", "Bell mouth"),
    ("pe-valves-fittings.exhaust-head", "Exhaust head"),
    ("pe-valves-fittings.open-vent", "Open vent"),
    ("pe-valves-fittings.syphon-drain", "Syphon drain"),
    ("pe-valves-fittings.hydrant", "Hydrant"),
    ("pe-annotations.interface-point-1", "Interface Point 1"),
    ("pe-annotations.interface-point-2", "Interface Point 2"),
    ("pe-annotations.off-sheet-label-1", "Off-Sheet Label 1"),
    ("pe-annotations.off-sheet-label-2", "Off-Sheet Label 2"),
    ("pe-annotations.off-sheet-label-3", "Off-Sheet Label 3"),
    ("pe-annotations.callout-1", "Callout 1"),
    ("pe-annotations.callout-2", "Callout 2"),
    ("pe-annotations.callout-3", "Callout 3"),
    ("pe-annotations.callout-4", "Callout 4"),
    ("pe-annotations.callout-5", "Callout 5"),
    ("pe-annotations.callout-6", "Callout 6"),
    ("pe-annotations.slope", "Slope"),
    ("pe-annotations.6-pt-text", "6 pt text"),
    ("pe-annotations.8-pt-text", "8 pt text"),
    ("pe-annotations.10-pt-text", "10 pt text"),
    ("pe-annotations.6-pt-text-and-line", "6 pt text and line"),
    ("pe-annotations.8-pt-text-and-line", "8 pt text and line"),
    ("pe-annotations.10-pt-text-and-line", "10 pt text and line"),
    ("pe-annotations.equipment-list", "Equipment list"),
    ("pe-annotations.pipeline-list", "Pipeline list"),
    ("pe-annotations.valve-list", "Valve list"),
    ("pe-annotations.instrument-list", "Instrument list"),
];

static D1_DATA: [FieldDef; 1] = [FieldDef { row: "Angle", label: "Angle (degrees)", kind: FieldKind::Number, value: "45.0000", prompt: "" }];
static D1_DRESS: Dress = Dress { data: &D1_DATA, ..Dress::NONE };
pub(in crate::stencil) static D1: More = More { dress: Some(&D1_DRESS), ..More::NONE };

static D2_DATA: [FieldDef; 5] = [
    FieldDef { row: "Disp", label: "Displacement", kind: FieldKind::FixedList("Fixed;Variable"), value: "Fixed", prompt: "" },
    FieldDef {
        row: "Flow",
        label: "Flow Directions",
        kind: FieldKind::FixedList("One Direction;Both Directions"),
        value: "Both Directions",
        prompt: "",
    },
    FieldDef {
        row: "Rotate",
        label: "Rotation Directions",
        kind: FieldKind::FixedList("One Direction;Both Directions"),
        value: "Both Directions",
        prompt: "",
    },
    FieldDef { row: "Drain", label: "Drain (external)", kind: FieldKind::FixedList("Yes;No"), value: "No", prompt: "" },
    FieldDef {
        row: "Control",
        label: "Control Mechanism",
        kind: FieldKind::FixedList("None;Manual Override;Solenoid (1);Solenoid (2);Variable Solenoid (1);Variable Solenoid (2);Roller"),
        value: "None",
        prompt: "",
    },
];
static D2_DRESS: Dress = Dress { data: &D2_DATA, ..Dress::NONE };
pub(in crate::stencil) static D2: More = More { dress: Some(&D2_DRESS), ..More::NONE };

static D3_DATA: [FieldDef; 3] = [
    FieldDef {
        row: "Disp",
        label: "Displacement",
        kind: FieldKind::FixedList("Fixed;Variable (single side);Variable (double-side)"),
        value: "Fixed",
        prompt: "",
    },
    FieldDef {
        row: "Flow",
        label: "Flow Directions",
        kind: FieldKind::FixedList("One Direction;Both Directions (default up);Both Directions (default down)"),
        value: "Both Directions (default down)",
        prompt: "",
    },
    FieldDef {
        row: "Rotate",
        label: "Rotation Directions",
        kind: FieldKind::FixedList("One Direction;Both Directions"),
        value: "Both Directions",
        prompt: "",
    },
];
static D3_DRESS: Dress = Dress { data: &D3_DATA, ..Dress::NONE };
pub(in crate::stencil) static D3: More = More { dress: Some(&D3_DRESS), ..More::NONE };

static D4_DATA: [FieldDef; 1] = [FieldDef {
    row: "Centre",
    label: "Center Part",
    kind: FieldKind::FixedList("a:  Open;b:  Closed;c:  Tandem;d:  A-P-T;e:  B-P-T;f:  A-B-T;g:  A-B-P;h:  A-B;i:   A-T;j:   B-T;k:  P-B;l:   None"),
    value: "a:  Open",
    prompt: "",
}];
static D4_DRESS: Dress = Dress { data: &D4_DATA, ..Dress::NONE };
pub(in crate::stencil) static D4: More = More { dress: Some(&D4_DRESS), ..More::NONE };

static D5_DATA: [FieldDef; 1] =
    [FieldDef { row: "Centre", label: "Center Part", kind: FieldKind::FixedList("a:  Open;b:  Closed;c:  None"), value: "a:  Open", prompt: "" }];
static D5_DRESS: Dress = Dress { data: &D5_DATA, ..Dress::NONE };
pub(in crate::stencil) static D5: More = More { dress: Some(&D5_DRESS), ..More::NONE };

static D6_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList("M2;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36"),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "2.5000", prompt: "" },
];
static D6_DRESS: Dress = Dress { data: &D6_DATA, ..Dress::NONE };
pub(in crate::stencil) static D6: More = More { dress: Some(&D6_DRESS), ..More::NONE };

static D7_DATA: [FieldDef; 2] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList("M2;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36"),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
];
static D7_DRESS: Dress = Dress { data: &D7_DATA, ..Dress::NONE };
pub(in crate::stencil) static D7: More = More { dress: Some(&D7_DRESS), ..More::NONE };

static D8_DATA: [FieldDef; 2] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "9.5000", prompt: "" },
];
static D8_DRESS: Dress = Dress { data: &D8_DATA, ..Dress::NONE };
pub(in crate::stencil) static D8: More = More { dress: Some(&D8_DRESS), ..More::NONE };

static D9_DATA: [FieldDef; 5] = [
    FieldDef { row: "Thread", label: "Thread Diameter", kind: FieldKind::FixedList("M5;M6;M8;M10;M12"), value: "M5", prompt: "" },
    FieldDef { row: "D", label: "Diameter", kind: FieldKind::Number, value: "4.0000", prompt: "" },
    FieldDef { row: "Len", label: "Length", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "TdLen", label: "Threaded Length", kind: FieldKind::Number, value: "10.0000", prompt: "" },
    FieldDef { row: "SDiam", label: "Shoulder Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
];
static D9_DRESS: Dress = Dress { data: &D9_DATA, ..Dress::NONE };
pub(in crate::stencil) static D9: More = More { dress: Some(&D9_DRESS), ..More::NONE };

static D10_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "9.5000", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "29.5000", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "3.0000", prompt: "" },
];
static D10_DRESS: Dress = Dress { data: &D10_DATA, ..Dress::NONE };
pub(in crate::stencil) static D10: More = More { dress: Some(&D10_DRESS), ..More::NONE };

static D11_DATA: [FieldDef; 2] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
];
static D11_DRESS: Dress = Dress { data: &D11_DATA, ..Dress::NONE };
pub(in crate::stencil) static D11: More = More { dress: Some(&D11_DRESS), ..More::NONE };

static D12_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "8.0000", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "16.0000", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "4.0000", prompt: "" },
];
static D12_DRESS: Dress = Dress { data: &D12_DATA, ..Dress::NONE };
pub(in crate::stencil) static D12: More = More { dress: Some(&D12_DRESS), ..More::NONE };

static D13_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "12.5000", prompt: "" },
];
static D13_DRESS: Dress = Dress { data: &D13_DATA, ..Dress::NONE };
pub(in crate::stencil) static D13: More = More { dress: Some(&D13_DRESS), ..More::NONE };

static D14_DATA: [FieldDef; 2] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "6.0000", prompt: "" },
];
static D14_DRESS: Dress = Dress { data: &D14_DATA, ..Dress::NONE };
pub(in crate::stencil) static D14: More = More { dress: Some(&D14_DRESS), ..More::NONE };

static D15_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "10.0000", prompt: "" },
];
static D15_DRESS: Dress = Dress { data: &D15_DATA, ..Dress::NONE };
pub(in crate::stencil) static D15: More = More { dress: Some(&D15_DRESS), ..More::NONE };

static D16_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "5.0000", prompt: "" },
];
static D16_DRESS: Dress = Dress { data: &D16_DATA, ..Dress::NONE };
pub(in crate::stencil) static D16: More = More { dress: Some(&D16_DRESS), ..More::NONE };

static D17_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "6.0000", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "18.0000", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "3.0000", prompt: "" },
];
static D17_DRESS: Dress = Dress { data: &D17_DATA, ..Dress::NONE };
pub(in crate::stencil) static D17: More = More { dress: Some(&D17_DRESS), ..More::NONE };

static D18_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "10.1750", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "18.0719", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "2.5000", prompt: "" },
];
static D18_DRESS: Dress = Dress { data: &D18_DATA, ..Dress::NONE };
pub(in crate::stencil) static D18: More = More { dress: Some(&D18_DRESS), ..More::NONE };

static D19_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "6.0000", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "18.0000", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "6.0000", prompt: "" },
];
static D19_DRESS: Dress = Dress { data: &D19_DATA, ..Dress::NONE };
pub(in crate::stencil) static D19: More = More { dress: Some(&D19_DRESS), ..More::NONE };

static D20_DATA: [FieldDef; 3] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList("M2;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36"),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "6.0000", prompt: "" },
    FieldDef { row: "ParHeight", label: "Thickness", kind: FieldKind::Number, value: "4.8000", prompt: "" },
];
static D20_DRESS: Dress = Dress { data: &D20_DATA, ..Dress::NONE };
pub(in crate::stencil) static D20: More = More { dress: Some(&D20_DRESS), ..More::NONE };

static D21_DATA: [FieldDef; 2] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "5.4072", prompt: "" },
];
static D21_DRESS: Dress = Dress { data: &D21_DATA, ..Dress::NONE };
pub(in crate::stencil) static D21: More = More { dress: Some(&D21_DRESS), ..More::NONE };

static D22_DATA: [FieldDef; 3] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList("M2;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36"),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "3.5000", prompt: "" },
    FieldDef { row: "ParHeight", label: "Thickness", kind: FieldKind::Number, value: "4.8000", prompt: "" },
];
static D22_DRESS: Dress = Dress { data: &D22_DATA, ..Dress::NONE };
pub(in crate::stencil) static D22: More = More { dress: Some(&D22_DRESS), ..More::NONE };

static D23_DATA: [FieldDef; 2] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "6.9110", prompt: "" },
];
static D23_DRESS: Dress = Dress { data: &D23_DATA, ..Dress::NONE };
pub(in crate::stencil) static D23: More = More { dress: Some(&D23_DRESS), ..More::NONE };

static D24_DATA: [FieldDef; 3] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "ParHeight", label: "Thickness", kind: FieldKind::Number, value: "4.0000", prompt: "" },
];
static D24_DRESS: Dress = Dress { data: &D24_DATA, ..Dress::NONE };
pub(in crate::stencil) static D24: More = More { dress: Some(&D24_DRESS), ..More::NONE };

static D25_DATA: [FieldDef; 2] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "9.4510", prompt: "" },
];
static D25_DRESS: Dress = Dress { data: &D25_DATA, ..Dress::NONE };
pub(in crate::stencil) static D25: More = More { dress: Some(&D25_DRESS), ..More::NONE };

static D26_DATA: [FieldDef; 4] = [
    FieldDef { row: "Thread", label: "Diameter", kind: FieldKind::FixedList("M3;M4;M5;M6;M8;M10;M12;M16;M20"), value: "M5", prompt: "" },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "ParHeight", label: "Length", kind: FieldKind::Number, value: "10.0000", prompt: "" },
    FieldDef { row: "Point", label: "Point", kind: FieldKind::FixedList("Flat;Cone;Oval;Cup;W;Half Dog;Full Dog"), value: "Cone", prompt: "" },
];
static D26_DRESS: Dress = Dress { data: &D26_DATA, ..Dress::NONE };
pub(in crate::stencil) static D26: More = More { dress: Some(&D26_DRESS), ..More::NONE };

static D27_DATA: [FieldDef; 2] = [
    FieldDef { row: "Thread", label: "Thread Diameter", kind: FieldKind::FixedList("M3;M4;M5;M6;M8;M10;M12;M16;M20"), value: "M5", prompt: "" },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
];
static D27_DRESS: Dress = Dress { data: &D27_DATA, ..Dress::NONE };
pub(in crate::stencil) static D27: More = More { dress: Some(&D27_DRESS), ..More::NONE };

static D28_DATA: [FieldDef; 2] = [
    FieldDef { row: "Thread", label: "Thread Diameter", kind: FieldKind::FixedList("M3;M4;M5;M6;M8;M10;M12;M16;M20"), value: "M5", prompt: "" },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "7.5000", prompt: "" },
];
static D28_DRESS: Dress = Dress { data: &D28_DATA, ..Dress::NONE };
pub(in crate::stencil) static D28: More = More { dress: Some(&D28_DRESS), ..More::NONE };

static D29_DATA: [FieldDef; 4] = [
    FieldDef { row: "Thread", label: "Diameter", kind: FieldKind::FixedList("M3;M4;M5;M6;M8;M10;M12;M16;M20"), value: "M5", prompt: "" },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "ParHeight", label: "Length", kind: FieldKind::Number, value: "13.5000", prompt: "" },
    FieldDef { row: "Point", label: "Point", kind: FieldKind::FixedList("Flat;Cone;Oval;Cup;W;Half Dog;Full Dog"), value: "Cone", prompt: "" },
];
static D29_DRESS: Dress = Dress { data: &D29_DATA, ..Dress::NONE };
pub(in crate::stencil) static D29: More = More { dress: Some(&D29_DRESS), ..More::NONE };

static D30_DATA: [FieldDef; 3] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".2;M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "ParHeight", label: "Length", kind: FieldKind::Number, value: "7.5000", prompt: "" },
];
static D30_DRESS: Dress = Dress { data: &D30_DATA, ..Dress::NONE };
pub(in crate::stencil) static D30: More = More { dress: Some(&D30_DRESS), ..More::NONE };

static D31_DATA: [FieldDef; 3] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".2;M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "6.0000", prompt: "" },
    FieldDef { row: "ParHeight", label: "Length", kind: FieldKind::Number, value: "11.0000", prompt: "" },
];
static D31_DRESS: Dress = Dress { data: &D31_DATA, ..Dress::NONE };
pub(in crate::stencil) static D31: More = More { dress: Some(&D31_DRESS), ..More::NONE };

static D32_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Inside Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diam", label: "Inside Diameter", kind: FieldKind::Number, value: "5.2500", prompt: "" },
    FieldDef { row: "Diam2", label: "Outside Diameter", kind: FieldKind::Number, value: "10.0000", prompt: "" },
    FieldDef { row: "Tk", label: "Thickness", kind: FieldKind::Number, value: "1.0000", prompt: "" },
];
static D32_DRESS: Dress = Dress { data: &D32_DATA, ..Dress::NONE };
pub(in crate::stencil) static D32: More = More { dress: Some(&D32_DRESS), ..More::NONE };

static D33_DATA: [FieldDef; 3] = [
    FieldDef {
        row: "Thread",
        label: "Metric Size",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diam", label: "Inside Diameter", kind: FieldKind::Number, value: "5.2500", prompt: "" },
    FieldDef { row: "Diam2", label: "Outside Diameter", kind: FieldKind::String, value: "10.0000 mm", prompt: "" },
];
static D33_DRESS: Dress = Dress { data: &D33_DATA, ..Dress::NONE };
pub(in crate::stencil) static D33: More = More { dress: Some(&D33_DRESS), ..More::NONE };

static D34_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "Thread",
        label: "Inside Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diam", label: "Inside Diameter", kind: FieldKind::Number, value: "5.2500", prompt: "" },
    FieldDef { row: "Diam2", label: "Outside Diameter", kind: FieldKind::Number, value: "10.0000", prompt: "" },
    FieldDef { row: "Tk", label: "Thickness", kind: FieldKind::Number, value: "1.0000", prompt: "" },
    FieldDef { row: "Cham", label: "Chamfer Angle (degrees)", kind: FieldKind::Number, value: "41.6190", prompt: "" },
];
static D34_DRESS: Dress = Dress { data: &D34_DATA, ..Dress::NONE };
pub(in crate::stencil) static D34: More = More { dress: Some(&D34_DRESS), ..More::NONE };

static D35_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thd",
        label: "Metric Size",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diam", label: "Inside Diameter", kind: FieldKind::Number, value: "5.2500", prompt: "" },
    FieldDef { row: "Diam2", label: "Outside Diameter", kind: FieldKind::Number, value: "10.0000", prompt: "" },
    FieldDef { row: "Cham", label: "Chamfer Diameter", kind: FieldKind::Number, value: "8.2000", prompt: "" },
];
static D35_DRESS: Dress = Dress { data: &D35_DATA, ..Dress::NONE };
pub(in crate::stencil) static D35: More = More { dress: Some(&D35_DRESS), ..More::NONE };

static D36_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "Thd",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diam", label: "Thread Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "Len", label: "Stud Length", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "ThdLen", label: "Hidden Length", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "Taper", label: "Taper -  1 ", kind: FieldKind::Number, value: "50.0000", prompt: "" },
];
static D36_DRESS: Dress = Dress { data: &D36_DATA, ..Dress::NONE };
pub(in crate::stencil) static D36: More = More { dress: Some(&D36_DRESS), ..More::NONE };

static D37_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thd",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diam", label: "Thread Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "Len", label: "Stud Length", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "ThdLen", label: "Hidden Length", kind: FieldKind::Number, value: "4.2000", prompt: "" },
];
static D37_DRESS: Dress = Dress { data: &D37_DATA, ..Dress::NONE };
pub(in crate::stencil) static D37: More = More { dress: Some(&D37_DRESS), ..More::NONE };

static D38_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thd",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diam", label: "Thread Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "Len", label: "Shaft Length", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "ThdLen", label: "Plunger Length", kind: FieldKind::Number, value: "6.0000", prompt: "" },
];
static D38_DRESS: Dress = Dress { data: &D38_DATA, ..Dress::NONE };
pub(in crate::stencil) static D38: More = More { dress: Some(&D38_DRESS), ..More::NONE };

static D39_DATA: [FieldDef; 4] = [
    FieldDef { row: "Bore", label: "Bore", kind: FieldKind::Number, value: "20.0000", prompt: "" },
    FieldDef { row: "OD", label: "Outside Diameter", kind: FieldKind::Number, value: "50.0000", prompt: "" },
    FieldDef { row: "Width", label: "Width", kind: FieldKind::Number, value: "10.0000", prompt: "" },
    FieldDef { row: "FilletR", label: "Fillet Radius", kind: FieldKind::Number, value: "1.0000", prompt: "" },
];
static D39_DRESS: Dress = Dress { data: &D39_DATA, ..Dress::NONE };
pub(in crate::stencil) static D39: More = More { dress: Some(&D39_DRESS), ..More::NONE };

static D40_DATA: [FieldDef; 4] = [
    FieldDef { row: "Bore", label: "Bore", kind: FieldKind::Number, value: "20.0000", prompt: "" },
    FieldDef { row: "OD", label: "Outside Diameter", kind: FieldKind::Number, value: "50.0000", prompt: "" },
    FieldDef { row: "Width", label: "Width", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "FilletR", label: "Fillet Radius", kind: FieldKind::Number, value: "1.0000", prompt: "" },
];
static D40_DRESS: Dress = Dress { data: &D40_DATA, ..Dress::NONE };
pub(in crate::stencil) static D40: More = More { dress: Some(&D40_DRESS), ..More::NONE };

static D41_DATA: [FieldDef; 7] = [
    FieldDef { row: "Coils", label: "Number of Coils", kind: FieldKind::FixedList("2;3;4;5;6"), value: "3", prompt: "" },
    FieldDef { row: "Thick", label: "Diameter of Wire", kind: FieldKind::Number, value: "3.0000", prompt: "" },
    FieldDef { row: "Diam", label: "First Diameter", kind: FieldKind::Number, value: "30.0000", prompt: "" },
    FieldDef { row: "Len", label: "Free Length", kind: FieldKind::Number, value: "40.0000", prompt: "" },
    FieldDef { row: "Begin", label: "Begin Type", kind: FieldKind::FixedList("Open;Closed"), value: "Open", prompt: "" },
    FieldDef { row: "End", label: "End Type", kind: FieldKind::FixedList("Open;Closed"), value: "Closed", prompt: "" },
    FieldDef { row: "Diam1", label: "Second Diameter", kind: FieldKind::Number, value: "20.0000", prompt: "" },
];
static D41_DRESS: Dress = Dress { data: &D41_DATA, ..Dress::NONE };
pub(in crate::stencil) static D41: More = More { dress: Some(&D41_DRESS), ..More::NONE };

static D42_DATA: [FieldDef; 1] = [FieldDef { row: "Thick", label: "Wire Diameter", kind: FieldKind::Number, value: "3.0000", prompt: "" }];
static D42_DRESS: Dress = Dress { data: &D42_DATA, ..Dress::NONE };
pub(in crate::stencil) static D42: More = More { dress: Some(&D42_DRESS), ..More::NONE };

static D43_DATA: [FieldDef; 3] = [
    FieldDef { row: "Diameter", label: "Smaller Diameter", kind: FieldKind::Number, value: "10.0000", prompt: "" },
    FieldDef { row: "Length", label: "Shaft Length", kind: FieldKind::Number, value: "40.0000", prompt: "" },
    FieldDef { row: "Taper", label: "Taper -  1 ", kind: FieldKind::Number, value: "0.0500", prompt: "" },
];
static D43_DRESS: Dress = Dress { data: &D43_DATA, ..Dress::NONE };
pub(in crate::stencil) static D43: More = More { dress: Some(&D43_DRESS), ..More::NONE };

static D44_DATA: [FieldDef; 3] = [
    FieldDef { row: "Taper", label: "Taper - 1 ", kind: FieldKind::String, value: "25", prompt: "" },
    FieldDef { row: "Diameter", label: "Thickness", kind: FieldKind::Number, value: "2.0000", prompt: "" },
    FieldDef { row: "Length", label: "Length", kind: FieldKind::Number, value: "10.0000", prompt: "" },
];
static D44_DRESS: Dress = Dress { data: &D44_DATA, ..Dress::NONE };
pub(in crate::stencil) static D44: More = More { dress: Some(&D44_DRESS), ..More::NONE };

static D45_DATA: [FieldDef; 2] = [
    FieldDef { row: "Diameter", label: "Height", kind: FieldKind::Number, value: "2.0000", prompt: "" },
    FieldDef { row: "Length", label: "Length", kind: FieldKind::Number, value: "10.0000", prompt: "" },
];
static D45_DRESS: Dress = Dress { data: &D45_DATA, ..Dress::NONE };
pub(in crate::stencil) static D45: More = More { dress: Some(&D45_DRESS), ..More::NONE };

static D46_DATA: [FieldDef; 2] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
];
static D46_DRESS: Dress = Dress { data: &D46_DATA, ..Dress::NONE };
pub(in crate::stencil) static D46: More = More { dress: Some(&D46_DRESS), ..More::NONE };

static D47_DATA: [FieldDef; 2] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "7.6859", prompt: "" },
];
static D47_DRESS: Dress = Dress { data: &D47_DATA, ..Dress::NONE };
pub(in crate::stencil) static D47: More = More { dress: Some(&D47_DRESS), ..More::NONE };

static D48_DATA: [FieldDef; 4] = [
    FieldDef {
        row: "Thread",
        label: "Thread Diameter",
        kind: FieldKind::FixedList(concat!("M2;M2", ".5;M3;M3", ".5;M4;M5;M6;M8;M10")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Thread Diameter", kind: FieldKind::Number, value: "5.0000", prompt: "" },
    FieldDef { row: "Length", label: "Hole Length", kind: FieldKind::Number, value: "15.0000", prompt: "" },
    FieldDef { row: "ThreadLen", label: "Thread Length", kind: FieldKind::Number, value: "10.0000", prompt: "" },
];
static D48_DRESS: Dress = Dress { data: &D48_DATA, ..Dress::NONE };
pub(in crate::stencil) static D48: More = More { dress: Some(&D48_DRESS), ..More::NONE };

static D49_DATA: [FieldDef; 3] = [
    FieldDef {
        row: "Thread",
        label: "Diameter",
        kind: FieldKind::FixedList(concat!("M1", ".6;M2;M2", ".5;M3;M4;M5;M6;M8;M10;M12;M16;M20;M24;M30;M36")),
        value: "M5",
        prompt: "",
    },
    FieldDef { row: "Diameter", label: "Diameter", kind: FieldKind::Number, value: "6.0000", prompt: "" },
    FieldDef { row: "ParHeight", label: "Length", kind: FieldKind::Number, value: "18.0000", prompt: "" },
];
static D49_DRESS: Dress = Dress { data: &D49_DATA, ..Dress::NONE };
pub(in crate::stencil) static D49: More = More { dress: Some(&D49_DRESS), ..More::NONE };

static D50_DATA: [FieldDef; 1] = [FieldDef { row: "Angle", label: "Chamfer Angle", kind: FieldKind::Number, value: "45.0000", prompt: "" }];
static D50_DRESS: Dress = Dress { data: &D50_DATA, ..Dress::NONE };
pub(in crate::stencil) static D50: More = More { dress: Some(&D50_DRESS), ..More::NONE };

static D51_DATA: [FieldDef; 1] = [FieldDef { row: "Fillet", label: "Fillet Radius", kind: FieldKind::Number, value: "1.0000", prompt: "" }];
static D51_DRESS: Dress = Dress { data: &D51_DATA, ..Dress::NONE };
pub(in crate::stencil) static D51: More = More { dress: Some(&D51_DRESS), ..More::NONE };

static D52_DATA: [FieldDef; 1] = [FieldDef { row: "Angle", label: "Bore Angle", kind: FieldKind::Number, value: "60.0000", prompt: "" }];
static D52_DRESS: Dress = Dress { data: &D52_DATA, ..Dress::NONE };
pub(in crate::stencil) static D52: More = More { dress: Some(&D52_DRESS), ..More::NONE };

static D53_DATA: [FieldDef; 1] =
    [FieldDef { row: "ContourType", label: "Contour Type", kind: FieldKind::FixedList("Convex;Flush;Concave"), value: "Concave", prompt: "" }];
static D53_DRESS: Dress = Dress { data: &D53_DATA, ..Dress::NONE };
pub(in crate::stencil) static D53: More = More { dress: Some(&D53_DRESS), ..More::NONE };

static D54_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "Datum Target Type",
    kind: FieldKind::FixedList("Target Point;Target Line;Target Area (circle);Target Area (rectangle)"),
    value: "Target Point",
    prompt: "",
}];
static D54_DRESS: Dress = Dress { data: &D54_DATA, ..Dress::NONE };
pub(in crate::stencil) static D54: More = More { dress: Some(&D54_DRESS), ..More::NONE };

static D55_DATA: [FieldDef; 4] = [
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D55_DRESS: Dress = Dress { data: &D55_DATA, ..Dress::NONE };
pub(in crate::stencil) static D55: More = More { dress: Some(&D55_DRESS), ..More::NONE };

static D56_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Crusher type", kind: FieldKind::FixedList("General;Coarse;Medium;Fine"), value: "General", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D56_DRESS: Dress = Dress { data: &D56_DATA, ..Dress::NONE };
pub(in crate::stencil) static D56: More = More { dress: Some(&D56_DRESS), ..More::NONE };

static D57_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Crusher type",
        kind: FieldKind::FixedList("Single-Load;Hammer;Impact;Jaw;High-Speed Roller;Cone"),
        value: "Impact",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D57_DRESS: Dress = Dress { data: &D57_DATA, ..Dress::NONE };
pub(in crate::stencil) static D57: More = More { dress: Some(&D57_DRESS), ..More::NONE };

static D58_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Crusher type",
        kind: FieldKind::FixedList("General;Hammer;Impact;Jaw;Roller;Cone"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D58_DRESS: Dress = Dress { data: &D58_DATA, ..Dress::NONE };
pub(in crate::stencil) static D58: More = More { dress: Some(&D58_DRESS), ..More::NONE };

static D59_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Mill type",
        kind: FieldKind::FixedList("General;Hammer;Impact;Jet;Roller;Vibrator"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D59_DRESS: Dress = Dress { data: &D59_DATA, ..Dress::NONE };
pub(in crate::stencil) static D59: More = More { dress: Some(&D59_DRESS), ..More::NONE };

static D60_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Mixer Type",
        kind: FieldKind::FixedList("1: General;2: Rotary;3: Can;4: Fluidized"),
        value: "1: General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D60_DRESS: Dress = Dress { data: &D60_DATA, ..Dress::NONE };
pub(in crate::stencil) static D60: More = More { dress: Some(&D60_DRESS), ..More::NONE };

static D61_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Kneader Type",
        kind: FieldKind::FixedList("1: General;2: Wheel;3: Ball;4: Rolling;5: Blade"),
        value: "1: General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D61_DRESS: Dress = Dress { data: &D61_DATA, ..Dress::NONE };
pub(in crate::stencil) static D61: More = More { dress: Some(&D61_DRESS), ..More::NONE };

static D62_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Fluid separator type",
        kind: FieldKind::FixedList("General;Wet;Dry;Gravitation;Inertial;Centrifugal"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D62_DRESS: Dress = Dress { data: &D62_DATA, ..Dress::NONE };
pub(in crate::stencil) static D62: More = More { dress: Some(&D62_DRESS), ..More::NONE };

static D63_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Centrifuge type", kind: FieldKind::FixedList("General;Dehydrator;Submersion"), value: "General", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D63_DRESS: Dress = Dress { data: &D63_DATA, ..Dress::NONE };
pub(in crate::stencil) static D63: More = More { dress: Some(&D63_DRESS), ..More::NONE };

static D64_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Briquetting machine type", kind: FieldKind::FixedList("Standard;Alternative"), value: "Standard", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D64_DRESS: Dress = Dress { data: &D64_DATA, ..Dress::NONE };
pub(in crate::stencil) static D64: More = More { dress: Some(&D64_DRESS), ..More::NONE };

static D65_DATA: [FieldDef; 6] = [
    FieldDef { row: "SubType", label: "Number of circles", kind: FieldKind::FixedList("One Circle;Two Circles"), value: "Two Circles", prompt: "" },
    FieldDef { row: "SubType2", label: "Number of lines", kind: FieldKind::FixedList("One Line;Two Lines"), value: "Two Lines", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D65_DRESS: Dress = Dress { data: &D65_DATA, ..Dress::NONE };
pub(in crate::stencil) static D65: More = More { dress: Some(&D65_DRESS), ..More::NONE };

static D66_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Screw conveyor type", kind: FieldKind::FixedList("Standard;Alternative"), value: "Standard", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D66_DRESS: Dress = Dress { data: &D66_DATA, ..Dress::NONE };
pub(in crate::stencil) static D66: More = More { dress: Some(&D66_DRESS), ..More::NONE };

static D67_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Overhead conveyor type",
        kind: FieldKind::FixedList("Conveyor;Conveyor with hooks;Conveyor with buckets"),
        value: "Conveyor with hooks",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D67_DRESS: Dress = Dress { data: &D67_DATA, ..Dress::NONE };
pub(in crate::stencil) static D67: More = More { dress: Some(&D67_DRESS), ..More::NONE };

static D68_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Hoist type", kind: FieldKind::FixedList("Hoist;Hoist with hook;Hoist with grab"), value: "Hoist", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D68_DRESS: Dress = Dress { data: &D68_DATA, ..Dress::NONE };
pub(in crate::stencil) static D68: More = More { dress: Some(&D68_DRESS), ..More::NONE };

static D69_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Heat exchanger type",
        kind: FieldKind::FixedList("Standard symbol;Alternative symbol"),
        value: "Standard symbol",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D69_DRESS: Dress = Dress { data: &D69_DATA, ..Dress::NONE };
pub(in crate::stencil) static D69: More = More { dress: Some(&D69_DRESS), ..More::NONE };

static D70_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Tube bundle type", kind: FieldKind::FixedList("Floating head;U-tubes"), value: "Floating head", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D70_DRESS: Dress = Dress { data: &D70_DATA, ..Dress::NONE };
pub(in crate::stencil) static D70: More = More { dress: Some(&D70_DRESS), ..More::NONE };

static D71_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Refrigerator type", kind: FieldKind::FixedList("General;Direct;Indirect"), value: "Indirect", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D71_DRESS: Dress = Dress { data: &D71_DATA, ..Dress::NONE };
pub(in crate::stencil) static D71: More = More { dress: Some(&D71_DRESS), ..More::NONE };

static D72_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Extractor hood type", kind: FieldKind::FixedList("Slot;Open"), value: "Slot", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D72_DRESS: Dress = Dress { data: &D72_DATA, ..Dress::NONE };
pub(in crate::stencil) static D72: More = More { dress: Some(&D72_DRESS), ..More::NONE };

static D73_DATA: [FieldDef; 6] = [
    FieldDef { row: "SubType", label: "Autoclave type", kind: FieldKind::FixedList("Blade;Helical;Propeller"), value: "Blade", prompt: "" },
    FieldDef { row: "SubType2", label: "With motor", kind: FieldKind::Boolean, value: "TRUE", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D73_DRESS: Dress = Dress { data: &D73_DATA, ..Dress::NONE };
pub(in crate::stencil) static D73: More = More { dress: Some(&D73_DRESS), ..More::NONE };

static D74_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Pump type", kind: FieldKind::FixedList("Standard;Alternative"), value: "Standard", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D74_DRESS: Dress = Dress { data: &D74_DATA, ..Dress::NONE };
pub(in crate::stencil) static D74: More = More { dress: Some(&D74_DRESS), ..More::NONE };

static D75_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Pump type",
        kind: FieldKind::FixedList(
            "Vacuum;Positive Displacement;Piston;Liquid Ring;Oil-Sealed Rotary (single);Oil-Sealed Rotary (multi);Roots;Gas Ballast;Turbo-Molecular",
        ),
        value: "Vacuum",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D75_DRESS: Dress = Dress { data: &D75_DATA, ..Dress::NONE };
pub(in crate::stencil) static D75: More = More { dress: Some(&D75_DRESS), ..More::NONE };

static D76_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Pump type",
        kind: FieldKind::FixedList("General;Centrifugal;Positive Displacement;Gear;Screw;Helical Rotor;Reciprocating;Diaphragm;Liquid Jet"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D76_DRESS: Dress = Dress { data: &D76_DATA, ..Dress::NONE };
pub(in crate::stencil) static D76: More = More { dress: Some(&D76_DRESS), ..More::NONE };

static D77_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Pump type",
        kind: FieldKind::FixedList("General;Centrifugal;Gear;Screw;Helical Rotor;Reciprocating;Diaphragm"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D77_DRESS: Dress = Dress { data: &D77_DATA, ..Dress::NONE };
pub(in crate::stencil) static D77: More = More { dress: Some(&D77_DRESS), ..More::NONE };

static D78_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Compressor type",
        kind: FieldKind::FixedList("General;Container;Rotary;Screw;Reciprocating"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D78_DRESS: Dress = Dress { data: &D78_DATA, ..Dress::NONE };
pub(in crate::stencil) static D78: More = More { dress: Some(&D78_DRESS), ..More::NONE };

static D79_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Compressor type",
        kind: FieldKind::FixedList(
            "General;Reciprocating;Reciprocating Diaphragm;Turbo;Positive Displacement;Roller Vane;Rotary;Screw;Liquid Ring;Ejector",
        ),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D79_DRESS: Dress = Dress { data: &D79_DATA, ..Dress::NONE };
pub(in crate::stencil) static D79: More = More { dress: Some(&D79_DRESS), ..More::NONE };

static D80_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Compressor type",
        kind: FieldKind::FixedList("General;Reciprocating;Reciprocating Diaphragm;Roller Vane;Rotary;Screw"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D80_DRESS: Dress = Dress { data: &D80_DATA, ..Dress::NONE };
pub(in crate::stencil) static D80: More = More { dress: Some(&D80_DRESS), ..More::NONE };

static D81_DATA: [FieldDef; 6] = [
    FieldDef { row: "SubType", label: "Compressor / Turbine", kind: FieldKind::FixedList("Compressor;Turbine"), value: "Compressor", prompt: "" },
    FieldDef {
        row: "SubType2",
        label: "Center line",
        kind: FieldKind::FixedList("With center line;Without center line"),
        value: "With center line",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D81_DRESS: Dress = Dress { data: &D81_DATA, ..Dress::NONE };
pub(in crate::stencil) static D81: More = More { dress: Some(&D81_DRESS), ..More::NONE };

static D82_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Fan type", kind: FieldKind::FixedList("General;Radial;Axial"), value: "General", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D82_DRESS: Dress = Dress { data: &D82_DATA, ..Dress::NONE };
pub(in crate::stencil) static D82: More = More { dress: Some(&D82_DRESS), ..More::NONE };

static D83_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Display center circle", kind: FieldKind::Boolean, value: "FALSE", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D83_DRESS: Dress = Dress { data: &D83_DATA, ..Dress::NONE };
pub(in crate::stencil) static D83: More = More { dress: Some(&D83_DRESS), ..More::NONE };

static D84_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Fan type", kind: FieldKind::FixedList("Supply;Exhaust;Wall-type"), value: "Supply", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D84_DRESS: Dress = Dress { data: &D84_DATA, ..Dress::NONE };
pub(in crate::stencil) static D84: More = More { dress: Some(&D84_DRESS), ..More::NONE };

static D85_DATA: [FieldDef; 5] = [
    FieldDef {
        row: "SubType",
        label: "Vessel Type",
        kind: FieldKind::FixedList("Flat Ends;Curved Ends;Angled Ends"),
        value: "Curved Ends",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D85_DRESS: Dress = Dress { data: &D85_DATA, ..Dress::NONE };
pub(in crate::stencil) static D85: More = More { dress: Some(&D85_DRESS), ..More::NONE };

static D86_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Show seam", kind: FieldKind::Boolean, value: "FALSE", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D86_DRESS: Dress = Dress { data: &D86_DATA, ..Dress::NONE };
pub(in crate::stencil) static D86: More = More { dress: Some(&D86_DRESS), ..More::NONE };

static D87_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Hide tank lip", kind: FieldKind::Boolean, value: "TRUE", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D87_DRESS: Dress = Dress { data: &D87_DATA, ..Dress::NONE };
pub(in crate::stencil) static D87: More = More { dress: Some(&D87_DRESS), ..More::NONE };

static D88_DATA: [FieldDef; 6] = [
    FieldDef { row: "SubType", label: "Closed tank roof type", kind: FieldKind::FixedList("Flat roof;Peaked roof"), value: "Flat roof", prompt: "" },
    FieldDef { row: "SubType2", label: "Show closed tank sump", kind: FieldKind::Boolean, value: "FALSE", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D88_DRESS: Dress = Dress { data: &D88_DATA, ..Dress::NONE };
pub(in crate::stencil) static D88: More = More { dress: Some(&D88_DRESS), ..More::NONE };

static D89_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Covered tank roof type",
        kind: FieldKind::FixedList("Floating roof;Covered roof"),
        value: "Covered roof",
        prompt: "",
    },
    FieldDef { row: "SubType2", label: "Show closed tank sump", kind: FieldKind::Boolean, value: "FALSE", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D89_DRESS: Dress = Dress { data: &D89_DATA, ..Dress::NONE };
pub(in crate::stencil) static D89: More = More { dress: Some(&D89_DRESS), ..More::NONE };

static D90_DATA: [FieldDef; 5] = [
    FieldDef { row: "SubType", label: "Carrying vessel type", kind: FieldKind::FixedList("General;Moveable;Cargo"), value: "General", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D90_DRESS: Dress = Dress { data: &D90_DATA, ..Dress::NONE };
pub(in crate::stencil) static D90: More = More { dress: Some(&D90_DRESS), ..More::NONE };

static D91_DATA: [FieldDef; 7] = [
    FieldDef { row: "SubType", label: "Instrument type", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "SubType2", label: "Local / remote", kind: FieldKind::FixedList("Local;Remote;Auxiliary"), value: "Remote", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D91_DRESS: Dress = Dress { data: &D91_DATA, ..Dress::NONE };
pub(in crate::stencil) static D91: More = More { dress: Some(&D91_DRESS), ..More::NONE };

static D92_DATA: [FieldDef; 7] = [
    FieldDef { row: "SubType", label: "Instrument type", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "SubType2", label: "Local / remote", kind: FieldKind::FixedList("Local;Remote;Auxiliary"), value: "Local", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D92_DRESS: Dress = Dress { data: &D92_DATA, ..Dress::NONE };
pub(in crate::stencil) static D92: More = More { dress: Some(&D92_DRESS), ..More::NONE };

static D93_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Pressure gauge type",
        kind: FieldKind::FixedList("Diaphragm;General;Liquid Filled;Strain Gauge"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D93_DRESS: Dress = Dress { data: &D93_DATA, ..Dress::NONE };
pub(in crate::stencil) static D93: More = More { dress: Some(&D93_DRESS), ..More::NONE };

static D94_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Thermometer type",
        kind: FieldKind::FixedList("Bi-metallic;Gas;General;Glass;Liquid;Resistance;Thermocouple"),
        value: "Liquid",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D94_DRESS: Dress = Dress { data: &D94_DATA, ..Dress::NONE };
pub(in crate::stencil) static D94: More = More { dress: Some(&D94_DRESS), ..More::NONE };

static D95_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Flowmeter type",
        kind: FieldKind::FixedList("Electromagnetic;General;Nozzle;Orifice;Positive Displacement;Turbine;Variable Area;Venturi"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D95_DRESS: Dress = Dress { data: &D95_DATA, ..Dress::NONE };
pub(in crate::stencil) static D95: More = More { dress: Some(&D95_DRESS), ..More::NONE };

static D96_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Level meter type",
        kind: FieldKind::FixedList("Capacitive;Conductive;Displacer;Float;General;Sonic"),
        value: "General",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D96_DRESS: Dress = Dress { data: &D96_DATA, ..Dress::NONE };
pub(in crate::stencil) static D96: More = More { dress: Some(&D96_DRESS), ..More::NONE };

static D97_DATA: [FieldDef; 7] = [
    FieldDef { row: "SubType", label: "Level meter type", kind: FieldKind::FixedList("Analogue;Digital;General"), value: "General", prompt: "" },
    FieldDef { row: "SubType2", label: "Indicator / recorder", kind: FieldKind::FixedList("Indicator;Recorder"), value: "Indicator", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D97_DRESS: Dress = Dress { data: &D97_DATA, ..Dress::NONE };
pub(in crate::stencil) static D97: More = More { dress: Some(&D97_DRESS), ..More::NONE };

static D98_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Venturi type",
        kind: FieldKind::FixedList("With Pressure Taps;Without Pressure Taps"),
        value: "With Pressure Taps",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D98_DRESS: Dress = Dress { data: &D98_DATA, ..Dress::NONE };
pub(in crate::stencil) static D98: More = More { dress: Some(&D98_DRESS), ..More::NONE };

static D99_DATA: [FieldDef; 5] = [
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D99_DRESS: Dress = Dress { data: &D99_DATA, ..Dress::NONE };
pub(in crate::stencil) static D99: More = More { dress: Some(&D99_DRESS), ..More::NONE };

static D100_DATA: [FieldDef; 7] = [
    FieldDef { row: "Fill1", label: "Fill 1", kind: FieldKind::Boolean, value: "FALSE", prompt: "" },
    FieldDef { row: "Fill2", label: "Fill 2", kind: FieldKind::Boolean, value: "FALSE", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ConnectionSize", label: "Connection Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Service", label: "Service", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D100_DRESS: Dress = Dress { data: &D100_DATA, ..Dress::NONE };
pub(in crate::stencil) static D100: More = More { dress: Some(&D100_DRESS), ..More::NONE };

static D101_DATA: [FieldDef; 6] = [
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Schedule", label: "Schedule", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Material", label: "Material", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "DesignPressure", label: "Design Pressure", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "DesignTemperature", label: "Design Temperature", kind: FieldKind::String, value: "", prompt: "" },
];
static D101_DRESS: Dress = Dress { data: &D101_DATA, ..Dress::NONE };
pub(in crate::stencil) static D101: More = More { dress: Some(&D101_DRESS), ..More::NONE };

static D102_DATA: [FieldDef; 5] = [
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D102_DRESS: Dress = Dress { data: &D102_DATA, ..Dress::NONE };
pub(in crate::stencil) static D102: More = More { dress: Some(&D102_DRESS), ..More::NONE };

static D103_DATA: [FieldDef; 6] = [
    FieldDef { row: "SubType", label: "Valve type", kind: FieldKind::FixedList("Wedge Gate;Parallel Slide"), value: "Wedge Gate", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D103_DRESS: Dress = Dress { data: &D103_DATA, ..Dress::NONE };
pub(in crate::stencil) static D103: More = More { dress: Some(&D103_DRESS), ..More::NONE };

static D104_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Globe valve 1;Globe valve 2;Globe valve 3"),
        value: "Globe valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D104_DRESS: Dress = Dress { data: &D104_DATA, ..Dress::NONE };
pub(in crate::stencil) static D104: More = More { dress: Some(&D104_DRESS), ..More::NONE };

static D105_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Ball valve 1;Ball valve 2;Ball valve 3"),
        value: "Ball valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D105_DRESS: Dress = Dress { data: &D105_DATA, ..Dress::NONE };
pub(in crate::stencil) static D105: More = More { dress: Some(&D105_DRESS), ..More::NONE };

static D106_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Plug Valve 1;Plug Valve 2;Straight Through;3 Way Plug;T Point;L Point"),
        value: "Plug Valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D106_DRESS: Dress = Dress { data: &D106_DATA, ..Dress::NONE };
pub(in crate::stencil) static D106: More = More { dress: Some(&D106_DRESS), ..More::NONE };

static D107_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Butterfly valve 1;Butterfly valve 2"),
        value: "Butterfly valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D107_DRESS: Dress = Dress { data: &D107_DATA, ..Dress::NONE };
pub(in crate::stencil) static D107: More = More { dress: Some(&D107_DRESS), ..More::NONE };

static D108_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Diaphragm 1;Diaphragm 2;Diaphragm 3"),
        value: "Diaphragm 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D108_DRESS: Dress = Dress { data: &D108_DATA, ..Dress::NONE };
pub(in crate::stencil) static D108: More = More { dress: Some(&D108_DRESS), ..More::NONE };

static D109_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Needle valve 1;Needle valve 2;Needle valve 3"),
        value: "Needle valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D109_DRESS: Dress = Dress { data: &D109_DATA, ..Dress::NONE };
pub(in crate::stencil) static D109: More = More { dress: Some(&D109_DRESS), ..More::NONE };

static D110_DATA: [FieldDef; 6] = [
    FieldDef { row: "SubType", label: "Valve type", kind: FieldKind::FixedList("Screw-down;Lock-shield;Reel"), value: "Screw-down", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D110_DRESS: Dress = Dress { data: &D110_DATA, ..Dress::NONE };
pub(in crate::stencil) static D110: More = More { dress: Some(&D110_DRESS), ..More::NONE };

static D111_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Angle Valve 1;Angle Valve 2;Angle Valve 3;Angle Valve 4"),
        value: "Angle Valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D111_DRESS: Dress = Dress { data: &D111_DATA, ..Dress::NONE };
pub(in crate::stencil) static D111: More = More { dress: Some(&D111_DRESS), ..More::NONE };

static D112_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Check Valve 1;Check Valve 2;Check Valve 3;Screw-down"),
        value: "Check Valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D112_DRESS: Dress = Dress { data: &D112_DATA, ..Dress::NONE };
pub(in crate::stencil) static D112: More = More { dress: Some(&D112_DRESS), ..More::NONE };

static D113_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Relief Valve 1;Relief Valve 2;Relief Valve 3"),
        value: "Relief Valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D113_DRESS: Dress = Dress { data: &D113_DATA, ..Dress::NONE };
pub(in crate::stencil) static D113: More = More { dress: Some(&D113_DRESS), ..More::NONE };

static D114_DATA: [FieldDef; 6] = [
    FieldDef { row: "SubType", label: "Valve type", kind: FieldKind::FixedList("Angle Vacuum;Angle Pressure"), value: "Angle Vacuum", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D114_DRESS: Dress = Dress { data: &D114_DATA, ..Dress::NONE };
pub(in crate::stencil) static D114: More = More { dress: Some(&D114_DRESS), ..More::NONE };

static D115_DATA: [FieldDef; 7] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Control Valve 1;Control Valve 2;Control Valve 3"),
        value: "Control Valve 1",
        prompt: "",
    },
    FieldDef { row: "Power", label: "Power", kind: FieldKind::FixedList(";F;H;M;P;S"), value: "", prompt: "" },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D115_DRESS: Dress = Dress { data: &D115_DATA, ..Dress::NONE };
pub(in crate::stencil) static D115: More = More { dress: Some(&D115_DRESS), ..More::NONE };

static D116_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Reducing Valve 1;Reducing Valve 2"),
        value: "Reducing Valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D116_DRESS: Dress = Dress { data: &D116_DATA, ..Dress::NONE };
pub(in crate::stencil) static D116: More = More { dress: Some(&D116_DRESS), ..More::NONE };

static D117_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("Float Operated 1;Float Operated 2"),
        value: "Float Operated 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D117_DRESS: Dress = Dress { data: &D117_DATA, ..Dress::NONE };
pub(in crate::stencil) static D117: More = More { dress: Some(&D117_DRESS), ..More::NONE };

static D118_DATA: [FieldDef; 6] = [
    FieldDef {
        row: "SubType",
        label: "Valve type",
        kind: FieldKind::FixedList("3-Way Plug Valve 1;3-Way Plug Valve 2;3-Way Plug Valve 3"),
        value: "3-Way Plug Valve 1",
        prompt: "",
    },
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
];
static D118_DRESS: Dress = Dress { data: &D118_DATA, ..Dress::NONE };
pub(in crate::stencil) static D118: More = More { dress: Some(&D118_DRESS), ..More::NONE };

static D119_DATA: [FieldDef; 5] = [
    FieldDef { row: "Description", label: "Description", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "LineSize", label: "Line Size", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Manufacturer", label: "Manufacturer", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Model", label: "Model", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "ValveClass", label: "Valve Class", kind: FieldKind::String, value: "", prompt: "" },
];
static D119_DRESS: Dress = Dress { data: &D119_DATA, ..Dress::NONE };
pub(in crate::stencil) static D119: More = More { dress: Some(&D119_DRESS), ..More::NONE };

static D120_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "Weld type",
    kind: FieldKind::FixedList("Butt welded 1;Butt welded 2;Butt welded 3;Butt welded 4"),
    value: "Butt welded 1",
    prompt: "",
}];
static D120_DRESS: Dress = Dress { data: &D120_DATA, ..Dress::NONE };
pub(in crate::stencil) static D120: More = More { dress: Some(&D120_DRESS), ..More::NONE };

static D121_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "Weld type",
    kind: FieldKind::FixedList("Solder/Solvent 1;Solder/Solvent 2"),
    value: "Solder/Solvent 1",
    prompt: "",
}];
static D121_DRESS: Dress = Dress { data: &D121_DATA, ..Dress::NONE };
pub(in crate::stencil) static D121: More = More { dress: Some(&D121_DRESS), ..More::NONE };

static D122_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "Screw type",
    kind: FieldKind::FixedList("Screwed Joint 1;Screwed Joint 2;Screwed Joint 3"),
    value: "Screwed Joint 1",
    prompt: "",
}];
static D122_DRESS: Dress = Dress { data: &D122_DATA, ..Dress::NONE };
pub(in crate::stencil) static D122: More = More { dress: Some(&D122_DRESS), ..More::NONE };

static D123_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "Socket and spigot type",
    kind: FieldKind::FixedList("Socket/spigot 1;Socket/spigot 2;Socket/spigot 3;Socket/spigot 4"),
    value: "Socket/spigot 4",
    prompt: "",
}];
static D123_DRESS: Dress = Dress { data: &D123_DATA, ..Dress::NONE };
pub(in crate::stencil) static D123: More = More { dress: Some(&D123_DRESS), ..More::NONE };

static D124_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "Sleeve type",
    kind: FieldKind::FixedList("Sleeve 1;Sleeve 2;Screwed sleeve 1;Screwed sleeve 2"),
    value: "Sleeve 1",
    prompt: "",
}];
static D124_DRESS: Dress = Dress { data: &D124_DATA, ..Dress::NONE };
pub(in crate::stencil) static D124: More = More { dress: Some(&D124_DRESS), ..More::NONE };

static D125_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "Socket weld type",
    kind: FieldKind::FixedList("Socket weld 1;Socket weld 2"),
    value: "Socket weld 1",
    prompt: "",
}];
static D125_DRESS: Dress = Dress { data: &D125_DATA, ..Dress::NONE };
pub(in crate::stencil) static D125: More = More { dress: Some(&D125_DRESS), ..More::NONE };

static D126_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "Swivel joint type",
    kind: FieldKind::FixedList("Swivel joint 1;Swivel joint 2;Swivel joint 3"),
    value: "Swivel joint 1",
    prompt: "",
}];
static D126_DRESS: Dress = Dress { data: &D126_DATA, ..Dress::NONE };
pub(in crate::stencil) static D126: More = More { dress: Some(&D126_DRESS), ..More::NONE };

static D127_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "End cap",
    kind: FieldKind::FixedList("General;Butt welded;Screwed;Socket and spigot"),
    value: "General",
    prompt: "",
}];
static D127_DRESS: Dress = Dress { data: &D127_DATA, ..Dress::NONE };
pub(in crate::stencil) static D127: More = More { dress: Some(&D127_DRESS), ..More::NONE };

static D128_DATA: [FieldDef; 1] = [FieldDef {
    row: "SubType",
    label: "End cap",
    kind: FieldKind::FixedList("Fillet welded;Screwed and plugged;Quick release;Flanged and bolted;Flanged and bolted 2"),
    value: "Fillet welded",
    prompt: "",
}];
static D128_DRESS: Dress = Dress { data: &D128_DATA, ..Dress::NONE };
pub(in crate::stencil) static D128: More = More { dress: Some(&D128_DRESS), ..More::NONE };

static D129_DATA: [FieldDef; 2] = [
    FieldDef { row: "Fill1", label: "Fill 1", kind: FieldKind::Boolean, value: "TRUE", prompt: "" },
    FieldDef { row: "Fill2", label: "Fill 2", kind: FieldKind::Boolean, value: "FALSE", prompt: "" },
];
static D129_DRESS: Dress = Dress { data: &D129_DATA, ..Dress::NONE };
pub(in crate::stencil) static D129: More = More { dress: Some(&D129_DRESS), ..More::NONE };

static D130_DATA: [FieldDef; 2] = [
    FieldDef { row: "Fill1", label: "Fill 1", kind: FieldKind::Boolean, value: "FALSE", prompt: "" },
    FieldDef { row: "Fill2", label: "Fill 2", kind: FieldKind::Boolean, value: "FALSE", prompt: "" },
];
static D130_DRESS: Dress = Dress { data: &D130_DATA, ..Dress::NONE };
pub(in crate::stencil) static D130: More = More { dress: Some(&D130_DRESS), ..More::NONE };

const VA_2_POSITION_2_3_4_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Show Extensions"),
        ActionRow::new("Row_2", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
    ],
    layers: &[],
    points: Points::Observed(12),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Extensions do",
        "whether Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_2_POSITION_5_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Show Extensions"),
        ActionRow::new("Row_2", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
    ],
    layers: &[],
    points: Points::Observed(12),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Extensions do",
        "whether Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_3_POSITION_2_3_4_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Show Extensions"),
        ActionRow::new("Row_2", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
    ],
    layers: &[],
    points: Points::Observed(6),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Extensions do",
        "whether Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_3_POSITION_5_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(37.5, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Show Extensions"),
        ActionRow::new("Row_2", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
    ],
    layers: &[],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Extensions do",
        "whether Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_4_POSITION_2_3_4_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Show Extensions"),
        ActionRow::new("Row_2", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
    ],
    layers: &[],
    points: Points::Observed(12),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Extensions do",
        "whether Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_4_POSITION_5_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Show Extensions"),
        ActionRow::new("Row_2", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
    ],
    layers: &[],
    points: Points::Observed(12),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Extensions do",
        "whether Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_BOX: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "5 Port")],
    layers: &[],
    points: Points::Observed(6),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items 5 Port do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_2_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "One Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(5.0) }),
        ActionRow::new("Row_3", "Both Arrows").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(4.0) }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic do",
        "whether One Arrow, Both Arrows, No Arrows changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_2_PORT_CLOSED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_3_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "One Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(5.0) }),
        ActionRow::new("Row_3", "Both Arrows").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(4.0) }),
    ],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic do",
        "whether One Arrow, Both Arrows, No Arrows changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_3_PORT_CROSSOVER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "One Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(5.0) }),
        ActionRow::new("Row_3", "Both Arrows").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(4.0) }),
    ],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic do",
        "whether One Arrow, Both Arrows, No Arrows changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_4_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Pneumatic")],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_4_PORT_CLOSED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_4_PORT_CROSSED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Pneumatic")],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_4_PORT_TANDEM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "One Arrow").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(5.0) }),
        ActionRow::new("Row_3", "Both Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(4.0) }),
    ],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic do",
        "whether One Arrow, Both Arrows, No Arrows changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_4_PORT_OPEN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_4_PORT_SEMI_CONNECTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_4_PORT_CROSSOVER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "One Arrow").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(5.0) }),
        ActionRow::new("Row_3", "Both Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(4.0) }),
    ],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic do",
        "whether One Arrow, Both Arrows, No Arrows changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_5_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "Arrows Same").checked().does(Behaviour::Choose { cell: Local::User("Sense"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_3", "Arrows Opposite").does(Behaviour::Choose { cell: Local::User("Sense"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_4", "No Arrows"),
    ],
    layers: &[],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic, No Arrows do",
        "whether Arrows Same, Arrows Opposite changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_5_PORT_CLOSED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 10.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_5_PORT_CROSSOVER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "Reverse Arrows"),
        ActionRow::new("Row_3", "Arrows Same").does(Behaviour::Choose { cell: Local::User("Sense"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_4", "Arrows Opposite").checked().does(Behaviour::Choose { cell: Local::User("Sense"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_5", "No Arrows"),
    ],
    layers: &[],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic, Reverse Arrows, No Arrows do",
        "whether Arrows Same, Arrows Opposite changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_SPRING: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &D1_DATA,
    actions: &[
        ActionRow::new("Row_1", "Variable").does(Behaviour::Toggle { cell: Local::User("Variable") }),
        ActionRow::new("Row_2", "Set Angle...").disabled().does(Behaviour::Open(Dialog::ShapeData(&["Angle"]))),
        ActionRow::new("Row_3", "Show Resize Handles"),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "whether Variable changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_PLUNGER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &D1_DATA,
    actions: &[
        ActionRow::new("Row_1", "Variable").does(Behaviour::Toggle { cell: Local::User("Variable") }),
        ActionRow::new("Row_2", "Set Angle...").disabled().does(Behaviour::Open(Dialog::ShapeData(&["Angle"]))),
        ActionRow::new("Row_3", "Show Resize Handles"),
    ],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "whether Variable changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_ROLLER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Show Arrow"),
        ActionRow::new("Row_2", "One-way Trip").does(Behaviour::Toggle { cell: Local::User("OneWayTrip") }),
        ActionRow::new("Row_3", "Show Resize Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Arrow, Show Resize Handles do",
        "whether One-way Trip changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_MANUAL_OVERRIDE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Show Resize Handles")],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_PULL_PUSH_BUTTON: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Push").checked().does(Behaviour::Choose { cell: Local::User("Push"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Pull").does(Behaviour::Choose { cell: Local::User("Push"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Push/Pull").does(Behaviour::Choose { cell: Local::User("Push"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "Show Resize Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "whether Push, Pull, Push/Pull changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_LEVER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Show Resize Handles")],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_PEDAL_TREADLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Treadle").does(Behaviour::Toggle { cell: Local::User("Treadle") }),
        ActionRow::new("Row_2", "Show Resize Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "whether Treadle changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_ELECTRIC_ROTOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Show Resize Handles")],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_ELECTRIC_LINEAR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &D1_DATA,
    actions: &[
        ActionRow::new("Row_1", "Proportional").does(Behaviour::Toggle { cell: Local::User("Proportional") }),
        ActionRow::new("Row_2", "Two Windings").does(Behaviour::Toggle { cell: Local::User("TwoWindings") }),
        ActionRow::new("Row_3", "Set Angle...").disabled().does(Behaviour::Open(Dialog::ShapeData(&["Angle"]))),
        ActionRow::new("Row_4", "Show Resize Handles"),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "whether Proportional, Two Windings changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_PILOT_OPERATED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Hydraulic").does(Behaviour::Toggle { cell: Local::User("Hydraulic") }),
        ActionRow::new("Row_2", "Double Arrow").disabled().does(Behaviour::Toggle { cell: Local::User("DoubleArrow") }),
        ActionRow::new("Row_3", "Points Left").disabled(),
        ActionRow::new("Row_4", "Show Resize Handles"),
        ActionRow::new("Row_5", "Alternate Symbol"),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Points Left, Show Resize Handles, Alternate Symbol do",
        "whether Hydraulic, Double Arrow changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_DETENT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Show Resize Handles")],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_LATCH: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_OVER_CENTER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_ROD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Right Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(9.0) }),
        ActionRow::new("Row_2", "Left Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(10.0) }),
        ActionRow::new("Row_3", "Both Arrows").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "None").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(6.0) }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Right Arrow, Left Arrow, Both Arrows, None changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_SHAFT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Top Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(7.0) }),
        ActionRow::new("Row_2", "Bottom Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(8.0) }),
        ActionRow::new("Row_3", "Both Arrows").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "None").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(6.0) }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Top Arrow, Bottom Arrow, Both Arrows, None changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "One Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(5.0) }),
        ActionRow::new("Row_3", "Both Arrows").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(4.0) }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic do",
        "whether One Arrow, Both Arrows, No Arrows changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_VARIABLE_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &D1_DATA,
    actions: &[ActionRow::new("Row_1", "Set Angle...").does(Behaviour::Open(Dialog::ShapeData(&["Angle"])))],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_CURVED_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Top Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(7.0) }),
        ActionRow::new("Row_2", "Bottom Arrow").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(8.0) }),
        ActionRow::new("Row_3", "Both Arrows").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Top Arrow, Bottom Arrow, Both Arrows changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_FLUID_FLOW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hydraulic").does(Behaviour::Toggle { cell: Local::User("Hydraulic") })],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Hydraulic changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_FLUID_ENERGY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Hydraulic").does(Behaviour::Toggle { cell: Local::User("Hydraulic") }),
        ActionRow::new("Row_2", "Alternate Symbol"),
    ],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Alternate Symbol do",
        "whether Hydraulic changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_AIR_EXHAUST_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_AIR_BLEED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Temporary").does(Behaviour::Toggle { cell: Local::User("Temporary") })],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Temporary changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_FLEXIBLE_LINE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_ROTARY_CONNECTION: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "One Connection")],
    layers: &[],
    points: Points::Observed(6),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items One Connection do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_JUNCTION_DOT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(0.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_JUNCTION_CROSSING: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "T-junction"),
        ActionRow::new("Row_2", "Connected").checked().does(Behaviour::Choose { cell: Local::User("Junction"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_3", "Disconnected with jump").does(Behaviour::Choose { cell: Local::User("Junction"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_4", "Disconnected without jump").does(Behaviour::Choose { cell: Local::User("Junction"), value: Literal::Number(3.0) }),
    ],
    layers: &[],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items T-junction do",
        "whether Connected, Disconnected with jump, Disconnected without jump changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_CLOSED_PATH: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(2.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Show Resize Handles")],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_CLOSED_PATH_DOUBLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Show Resize Handles")],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Show Resize Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_ELECTRIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_RESTRICTION: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VA_TEMPERATURE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_PUMP_MOTOR_SIMPLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic").does(Behaviour::Toggle { cell: Local::User("Pneumatic") }),
        ActionRow::new("Row_2", "Pump").does(Behaviour::Choose { cell: Local::User("Machine"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_3", "Motor").checked().does(Behaviour::Choose { cell: Local::User("Machine"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_4", "Pump-motor").does(Behaviour::Choose { cell: Local::User("Machine"), value: Literal::Number(3.0) }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Pneumatic, Pump, Motor, Pump-motor changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_PUMP_MOTOR_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &D2_DATA,
    actions: &[
        ActionRow::new("Row_1", "Pneumatic").does(Behaviour::Toggle { cell: Local::User("Pneumatic") }),
        ActionRow::new("Row_2", "Pump").checked().does(Behaviour::Choose { cell: Local::User("Machine"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_3", "Motor").does(Behaviour::Choose { cell: Local::User("Machine"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_4", "Pump-motor").does(Behaviour::Choose { cell: Local::User("Machine"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_5", "Properties").runs("DOCMD(1312)"),
    ],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Pneumatic, Pump, Motor, Pump-motor changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_PUMP_MOTOR_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &D3_DATA,
    actions: &[
        ActionRow::new("Row_1", "Pneumatic").does(Behaviour::Toggle { cell: Local::User("Pneumatic") }),
        ActionRow::new("Row_2", "Pump").checked().does(Behaviour::Choose { cell: Local::User("Machine"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_3", "Motor").does(Behaviour::Choose { cell: Local::User("Machine"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_4", "Pump-motor").does(Behaviour::Choose { cell: Local::User("Machine"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_5", "Properties").runs("DOCMD(1312)"),
    ],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Pneumatic, Pump, Motor, Pump-motor changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_AIR_COMPRESSOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_ACTUATOR_SEMI_ROTARY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hydraulic").does(Behaviour::Toggle { cell: Local::User("Hydraulic") })],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Hydraulic changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_DRIVE_UNIT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Pneumatic").does(Behaviour::Toggle { cell: Local::User("Pneumatic") })],
    layers: &[],
    points: Points::Observed(6),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Pneumatic changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_SINGLE_ACTING: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Hydraulic").does(Behaviour::Toggle { cell: Local::User("Hydraulic") }),
        ActionRow::new("Row_2", "Left Spring").does(Behaviour::Choose { cell: Local::User("Spring"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Right Spring").does(Behaviour::Choose { cell: Local::User("Spring"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Spring").checked().does(Behaviour::Choose { cell: Local::User("Spring"), value: Literal::Number(1.0) }),
    ],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Hydraulic, Left Spring, Right Spring, No Spring changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_DOUBLE_ACTING: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Hydraulic").does(Behaviour::Toggle { cell: Local::User("Hydraulic") }),
        ActionRow::new("Row_2", "Single Cushion").does(Behaviour::Choose { cell: Local::User("Cushion"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Double Cushion").does(Behaviour::Choose { cell: Local::User("Cushion"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Cushion").checked().does(Behaviour::Choose { cell: Local::User("Cushion"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_5", "Adjustable").does(Behaviour::Toggle { cell: Local::User("Adjustable") }),
    ],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Hydraulic, Single Cushion, Double Cushion, No Cushion, Adjustable changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_DOUBLE_ACTING_MAGNETIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Single Cushion").does(Behaviour::Choose { cell: Local::User("Cushion"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_2", "Double Cushion").does(Behaviour::Choose { cell: Local::User("Cushion"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_3", "No Cushion").checked().does(Behaviour::Choose { cell: Local::User("Cushion"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_4", "Adjustable").does(Behaviour::Toggle { cell: Local::User("Adjustable") }),
    ],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Single Cushion, Double Cushion, No Cushion, Adjustable changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_DOUBLE_ENDED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Hydraulic").does(Behaviour::Toggle { cell: Local::User("Hydraulic") }),
        ActionRow::new("Row_2", "Single Cushion").does(Behaviour::Choose { cell: Local::User("Cushion"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Double Cushion").does(Behaviour::Choose { cell: Local::User("Cushion"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Cushion").checked().does(Behaviour::Choose { cell: Local::User("Cushion"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_5", "Adjustable").does(Behaviour::Toggle { cell: Local::User("Adjustable") }),
    ],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Hydraulic, Single Cushion, Double Cushion, No Cushion, Adjustable changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_TELESCOPIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Hydraulic").does(Behaviour::Toggle { cell: Local::User("Hydraulic") }),
        ActionRow::new("Row_2", "Double-acting"),
    ],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Double-acting do",
        "whether Hydraulic changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_ACTUATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hydraulic-pneumatic")],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Hydraulic-pneumatic do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_INTENSIFIER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hydraulic-pneumatic"), ActionRow::new("Row_2", "Pneumatic only")],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Hydraulic-pneumatic, Pneumatic only do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_ACTUATOR_INTENSIFIER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hydraulic-pneumatic"), ActionRow::new("Row_2", "Intensifier")],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Hydraulic-pneumatic, Intensifier do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_ACCUMULATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "No Indication").checked().does(Behaviour::Choose { cell: Local::User("Indication"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Spring Loaded"),
        ActionRow::new("Row_3", "Gas Loaded").does(Behaviour::Choose { cell: Local::User("Indication"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_4", "Aux. Gas Bottle").does(Behaviour::Choose { cell: Local::User("Indication"), value: Literal::Number(3.0) }),
    ],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Spring Loaded do",
        "whether No Indication, Gas Loaded, Aux. Gas Bottle changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_AIR_RECEIVER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_ENERGY_SOURCE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hydraulic").does(Behaviour::Toggle { cell: Local::User("Hydraulic") })],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Hydraulic changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_ENERGY_SOURCE_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Non-Electric").does(Behaviour::Toggle { cell: Local::User("NonElectric") })],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Non-Electric changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_VENTED_RESERVOIR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_SEALED_RESERVOIR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_DRAIN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.02, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Drain Line").checked().does(Behaviour::Choose { cell: Local::User("Line"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Return Line").does(Behaviour::Choose { cell: Local::User("Line"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Inlet Above Fluid").does(Behaviour::Choose { cell: Local::User("Inlet"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_4", "Inlet Below Fluid").checked().does(Behaviour::Choose { cell: Local::User("Inlet"), value: Literal::Number(2.0) }),
    ],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Drain Line, Return Line, Inlet Above Fluid, Inlet Below Fluid changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_FILTER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "General").checked().does(Behaviour::Choose { cell: Local::User("Element"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Magnetic Element").does(Behaviour::Choose { cell: Local::User("Element"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Contamination Indicator").does(Behaviour::Choose { cell: Local::User("Element"), value: Literal::Number(3.0) }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether General, Magnetic Element, Contamination Indicator changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_SEPARATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Manually Drained").does(Behaviour::Toggle { cell: Local::User("ManuallyDrained") }),
        ActionRow::new("Row_2", "Without Filter").does(Behaviour::Toggle { cell: Local::User("WithoutFilter") }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Manually Drained, Without Filter changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_AIR_DRYER_LUBRICATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Air Dryer").does(Behaviour::Toggle { cell: Local::User("AirDryer") })],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Air Dryer changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_AIR_SERVICE_UNIT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Without Filter").does(Behaviour::Toggle { cell: Local::User("WithoutFilter") }),
        ActionRow::new("Row_2", "Without Separator"),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Without Separator do",
        "whether Without Filter changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_HEAT_EXCHANGER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Cooler").checked().does(Behaviour::Choose { cell: Local::User("Temperature"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Heater").does(Behaviour::Choose { cell: Local::User("Temperature"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Temp. Controller 1").does(Behaviour::Choose { cell: Local::User("Temperature"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "Temp. Controller 2").does(Behaviour::Choose { cell: Local::User("Temperature"), value: Literal::Number(4.0) }),
        ActionRow::new("Row_5", "Flow Lines (liquid)").checked().does(Behaviour::Choose { cell: Local::User("Flow"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_6", "Flow Lines (gaseous)").does(Behaviour::Choose { cell: Local::User("Flow"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_7", "No Flow Lines").does(Behaviour::Choose { cell: Local::User("Flow"), value: Literal::Number(3.0) }),
    ],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Cooler, Heater, Temp. Controller 1, Temp. Controller 2, Flow Lines (liquid), Flow Lines (gaseous), No Flow Lines changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_SILENCER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_PRESSURE_GAUGE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Indicator").checked().does(Behaviour::Choose { cell: Local::User("Meter"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Gauge").does(Behaviour::Choose { cell: Local::User("Meter"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Differential Gauge").does(Behaviour::Choose { cell: Local::User("Meter"), value: Literal::Number(3.0) }),
    ],
    layers: &[],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Indicator, Gauge, Differential Gauge changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_THERMOMETER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Liquid Level")],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Liquid Level do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_FLOW_INDICATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_FLOWMETER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Integrating").does(Behaviour::Toggle { cell: Local::User("Integrating") })],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Integrating changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_TACHOMETER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Torque Meter")],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Torque Meter do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_SWITCH_TRANSDUCER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Pressure Switch").checked(), ActionRow::new("Row_2", "Limit Switch"), ActionRow::new("Row_3", "Transducer")],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pressure Switch, Limit Switch, Transducer do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_PULSE_COUNTER_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FE_PULSE_COUNTER_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.0, 10.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_2_2_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "Show Extensions").does(Behaviour::Toggle { cell: Local::User("ShowExtensions") }),
        ActionRow::new("Row_3", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
        ActionRow::new("Row_4", "Add Controls..."),
        ActionRow::new("Row_5", "Arrow Up").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_6", "Arrow Down").checked().does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_7", "Both Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_8", "No Arrows").does(Behaviour::Choose { cell: Local::User("Arrows"), value: Literal::Number(4.0) }),
    ],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic, Add Controls... do",
        "whether Show Extensions, Infinite Positions, Arrow Up, Arrow Down, Both Arrows, No Arrows changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_3_2_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "Show Extensions").does(Behaviour::Toggle { cell: Local::User("ShowExtensions") }),
        ActionRow::new("Row_3", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
        ActionRow::new("Row_4", "Switch Sides"),
    ],
    layers: &[],
    points: Points::Observed(6),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic, Switch Sides do",
        "whether Show Extensions, Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_4_2_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "Show Extensions").does(Behaviour::Toggle { cell: Local::User("ShowExtensions") }),
        ActionRow::new("Row_3", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
        ActionRow::new("Row_4", "Switch Sides"),
    ],
    layers: &[],
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic, Switch Sides do",
        "whether Show Extensions, Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_5_2_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "Show Extensions").does(Behaviour::Toggle { cell: Local::User("ShowExtensions") }),
        ActionRow::new("Row_3", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
        ActionRow::new("Row_4", "Switch Sides"),
    ],
    layers: &[],
    points: Points::Observed(10),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic, Switch Sides do",
        "whether Show Extensions, Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_4_3_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 10.0)) },
    data: &D4_DATA,
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "Show Extensions").does(Behaviour::Toggle { cell: Local::User("ShowExtensions") }),
        ActionRow::new("Row_3", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
        ActionRow::new("Row_4", "Switch Sides"),
        ActionRow::new("Row_5", "Select Center...").does(Behaviour::Open(Dialog::ShapeData(&["Centre"]))),
    ],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic, Switch Sides do",
        "whether Show Extensions, Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_5_3_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(37.5, 10.0)) },
    data: &D5_DATA,
    actions: &[
        ActionRow::new("Row_1", "Pneumatic"),
        ActionRow::new("Row_2", "Show Extensions").does(Behaviour::Toggle { cell: Local::User("ShowExtensions") }),
        ActionRow::new("Row_3", "Infinite Positions").does(Behaviour::Toggle { cell: Local::User("InfinitePositions") }),
        ActionRow::new("Row_4", "Switch Sides"),
        ActionRow::new("Row_5", "Select Center...").does(Behaviour::Open(Dialog::ShapeData(&["Centre"]))),
    ],
    layers: &[],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Pneumatic, Switch Sides do",
        "whether Show Extensions, Infinite Positions changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_CARTRIDGE_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 15.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_RESTRICTOR_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Non-adjustable").does(Behaviour::Toggle { cell: Local::User("NonAdjustable") })],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Non-adjustable changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_GATE_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Non-adjustable").does(Behaviour::Toggle { cell: Local::User("NonAdjustable") }),
        ActionRow::new("Row_2", "Normally Closed").does(Behaviour::Toggle { cell: Local::User("NormallyClosed") }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Non-adjustable, Normally Closed changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_ONE_WAY_RESTRICTOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Not Enclosed").does(Behaviour::Toggle { cell: Local::User("NotEnclosed") })],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Not Enclosed changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_FLOW_CONTROL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Series Flow").checked(),
        ActionRow::new("Row_2", "Temperature Compensated"),
        ActionRow::new("Row_3", "Bypass Flow"),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Series Flow, Temperature Compensated, Bypass Flow do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_FLOW_DIVIDER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_NON_RETURN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Free").checked().does(Behaviour::Choose { cell: Local::User("Pilot"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Spring Loaded"),
        ActionRow::new("Row_3", "Pilot Controlled").does(Behaviour::Choose { cell: Local::User("Pilot"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_4", "Pilot Controlled (spring)").does(Behaviour::Choose { cell: Local::User("Pilot"), value: Literal::Number(3.0) }),
    ],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Spring Loaded do",
        "whether Free, Pilot Controlled, Pilot Controlled (spring) changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_SHUTTLE_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Priority Shuttle")],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Priority Shuttle do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_QUICK_EXHAUST: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_COUPLING_CONNECTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Not Enclosed").does(Behaviour::Toggle { cell: Local::User("NotEnclosed") }),
        ActionRow::new("Row_2", "One Valve").does(Behaviour::Choose { cell: Local::User("Valves"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Both Valves").checked().does(Behaviour::Choose { cell: Local::User("Valves"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Valves").does(Behaviour::Choose { cell: Local::User("Valves"), value: Literal::Number(1.0) }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Not Enclosed, One Valve, Both Valves, No Valves changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_COUPLING_DISCONNECTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Not Enclosed").does(Behaviour::Toggle { cell: Local::User("NotEnclosed") }),
        ActionRow::new("Row_2", "One Valve").does(Behaviour::Choose { cell: Local::User("Valves"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Both Valves").checked().does(Behaviour::Choose { cell: Local::User("Valves"), value: Literal::Number(3.0) }),
        ActionRow::new("Row_4", "No Valves").does(Behaviour::Choose { cell: Local::User("Valves"), value: Literal::Number(1.0) }),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Not Enclosed, One Valve, Both Valves, No Valves changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_PRESSURE_RELIEF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(22.5, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Variable").does(Behaviour::Toggle { cell: Local::User("Variable") }),
        ActionRow::new("Row_2", "With Drain"),
        ActionRow::new("Row_3", "With Vent Port"),
    ],
    layers: &[],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items With Drain, With Vent Port do",
        "whether Variable changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_PRESSURE_RELIEF_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(60.0, 30.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_PRESSURE_RELIEF_E: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 33.33)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FV_PRESSURE_REDUCING: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Single Stage").checked(), ActionRow::new("Row_2", "Two Stage"), ActionRow::new("Row_3", "With Relief")],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Single Stage, Two Stage, With Relief do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const FA_SQUARE_HEAD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D6_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_SQUARE_HEAD_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D7_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_HEX_HEAD: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.75, height: 0.25 }, metric: mm(15.0, 5.0) },
    data: &D6_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "what its shortcut-menu items Resize With Handles do",
        "whether Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_HEX_HEAD_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D7_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_HEX_SOCKET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D6_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_HEX_SOCKET_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D8_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_HEX_SHOULDER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D9_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["D", "Len", "TdLen", "SDiam"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_SHOULDER_SLOTTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D9_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["D", "Len", "TdLen", "SDiam"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_WING_SCREW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D10_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_WING_SCREW_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D11_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_PANHEAD_SLOTTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D12_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_PANHEAD_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D11_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_ROUNDHEAD_SLOTTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D13_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_ROUNDHEAD_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D14_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_COUNTERSUNK_SLOTTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D15_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_COUNTERSUNK_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D14_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Detailed"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Detailed do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_RAISED_CK_SLOTTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D16_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_RAISED_CK_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D14_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Detailed"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Detailed do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_FILLISTER_SLOTTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D17_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_FILLISTER_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D14_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_CHEESE_HEAD_SLOTTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D13_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_CHEESE_HEAD_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D11_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_PANHEAD_TYPE_Z_CROSS_RECESS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D18_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_RAISED_CK_TYPE_Z_CROSS_RECESS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D19_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_COUNTERSUNK_TYPE_Z_CROSS_RECESS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D16_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_TYPE_Z_CROSS_RECESS_TOP_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D11_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_TYPE_Z_CROSS_RECESS_TOP_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D11_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_SQUARE_NUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.0, 5.0)) },
    data: &D20_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_SQUARE_NUT_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D21_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Alternate Shape").does(Behaviour::Toggle { cell: Local::User("AlternateShape") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Alternate Shape changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_HEX_NUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.0, 5.0)) },
    data: &D22_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
        ActionRow::new("Row_5", "Simplified").does(Behaviour::Toggle { cell: Local::User("Simplified") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail, Simplified changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_HEX_NUT_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D23_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Alternate Shape").does(Behaviour::Toggle { cell: Local::User("AlternateShape") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Alternate Shape changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_HEX_JAM_NUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.0, 5.0)) },
    data: &D24_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_HEX_CAP_NUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.0, 5.0)) },
    data: &D24_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_WING_NUT_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D8_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_WING_NUT_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D11_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FA_WING_NUT_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D25_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Alternate Shape").does(Behaviour::Toggle { cell: Local::User("AlternateShape") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Alternate Shape changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_SQUARE_HEAD_SET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &D26_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Set Point...").does(Behaviour::Open(Dialog::ShapeData(&["Point"]))),
        ActionRow::new("Row_4", "Resize With Handles"),
        ActionRow::new("Row_5", "Hide Hidden Detail").disabled().does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_SQUARE_SET_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D27_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_SLOTTED_HEAD_SET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &D26_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Set Point...").does(Behaviour::Open(Dialog::ShapeData(&["Point"]))),
        ActionRow::new("Row_4", "Resize With Handles"),
        ActionRow::new("Row_5", "Hide Hidden Detail").disabled().does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_SLOTTED_SET_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D28_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_HEX_HEAD_SET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &D26_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Set Point...").does(Behaviour::Open(Dialog::ShapeData(&["Point"]))),
        ActionRow::new("Row_4", "Resize With Handles"),
        ActionRow::new("Row_5", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_HEX_SET_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D28_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_HEX_BEVEL_HEAD_SET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &D29_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Set Point...").does(Behaviour::Open(Dialog::ShapeData(&["Point"]))),
        ActionRow::new("Row_4", "Resize With Handles"),
        ActionRow::new("Row_5", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_HEX_BEVEL_SET_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D28_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_FLUTED_HEAD_SET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &D26_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Set Point...").does(Behaviour::Open(Dialog::ShapeData(&["Point"]))),
        ActionRow::new("Row_4", "Resize With Handles"),
        ActionRow::new("Row_5", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_FLUTED_SET_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D28_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_ROUND_HEAD_RIVET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &D30_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_THIN_ROUND_HEAD_RIVET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &D30_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_TRUSS_HEAD_RIVET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &D30_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_PAN_HEAD_RIVET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &D30_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_COLLAR_HEAD_RIVET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &D30_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_FLAT_HEAD_RIVET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &D31_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_COUNTERSUNK_RIVET_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &D30_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_COUNTERSUNK_RIVET_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &D30_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_WASHER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.0, 5.0)) },
    data: &D32_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diam", "Diam2", "Tk"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_WASHER_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D33_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diam"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_WASHER_CHAMFER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.0, 5.0)) },
    data: &D34_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diam", "Diam2", "Tk", "Cham"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_WASHER_TOP_CHAMFER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D35_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thd"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diam", "Diam2", "Cham"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thd"])),
    ..Catalog::NONE
};
const FB_SPRING_LOCK_WASHER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.0, 5.0)) },
    data: &D32_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diam", "Diam2", "Tk"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_SPRING_LOCK_WASHER_TOP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D33_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diam"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const FB_TAPER_PIN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D36_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thd"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diam", "Len", "ThdLen", "Taper"]))),
        ActionRow::new("Row_3", "Set Taper...").does(Behaviour::Open(Dialog::ShapeData(&["Taper"]))),
        ActionRow::new("Row_4", "Resize With Handles"),
        ActionRow::new("Row_5", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thd"])),
    ..Catalog::NONE
};
const FB_STUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D37_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thd"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diam", "Len", "ThdLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Hide Hidden Detail").does(Behaviour::Toggle { cell: Local::User("HideHiddenDetail") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Hide Hidden Detail changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thd"])),
    ..Catalog::NONE
};
const FB_BALL_PLUNGER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D38_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thd"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diam", "Len", "ThdLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thd"])),
    ..Catalog::NONE
};
const SB_GENERAL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 20.0)) },
    data: &D39_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_DEEP_GROOVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 20.0)) },
    data: &D39_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Hatched").checked(),
        ActionRow::new("Row_4", "Unhatched"),
        ActionRow::new("Row_5", "Simplified"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Hatched, Unhatched, Simplified do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_ANGULAR_CONTACT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 20.0)) },
    data: &D39_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Hatched").checked(),
        ActionRow::new("Row_4", "Unhatched"),
        ActionRow::new("Row_5", "Simplified"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Hatched, Unhatched, Simplified do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_ANGULAR_CONT_DBL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 20.0)) },
    data: &D40_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Unhatched"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Unhatched do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_SELF_ALIGNING_DOUBLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 20.0)) },
    data: &D40_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Hatched").checked(),
        ActionRow::new("Row_4", "Unhatched"),
        ActionRow::new("Row_5", "Simplified"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Hatched, Unhatched, Simplified do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_THRUST: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 20.0)) },
    data: &D39_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Hatched").checked(),
        ActionRow::new("Row_4", "Unhatched"),
        ActionRow::new("Row_5", "Simplified"),
        ActionRow::new("Row_6", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Hatched, Unhatched, Simplified do",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_CYLINDRICAL_ROLLER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 20.0)) },
    data: &D39_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Hatched").checked(),
        ActionRow::new("Row_4", "Unhatched"),
        ActionRow::new("Row_5", "Simplified"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Hatched, Unhatched, Simplified do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_CYLINDRICAL_ROLLER_DBL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 20.0)) },
    data: &D40_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Hatched").checked(),
        ActionRow::new("Row_4", "Unhatched"),
        ActionRow::new("Row_5", "Simplified"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Hatched, Unhatched, Simplified do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_TAPER_ROLLER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 20.0)) },
    data: &D39_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Hatched").checked(),
        ActionRow::new("Row_4", "Unhatched"),
        ActionRow::new("Row_5", "Simplified"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Hatched, Unhatched, Simplified do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_NEEDLE_ROLLER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 20.0)) },
    data: &D39_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Hatched").checked(),
        ActionRow::new("Row_4", "Unhatched"),
        ActionRow::new("Row_5", "Simplified"),
        ActionRow::new("Row_6", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Hatched, Unhatched, Simplified do",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_SPHERICAL_ROLLER_DBL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 20.0)) },
    data: &D40_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Bore", "OD", "Width", "FilletR"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
        ActionRow::new("Row_3", "Hatched").checked(),
        ActionRow::new("Row_4", "Unhatched"),
        ActionRow::new("Row_5", "Simplified"),
        ActionRow::new("Row_6", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles, Hatched, Unhatched, Simplified do",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Bore"])),
    ..Catalog::NONE
};
const SB_HELICAL_SPRING: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 1.5 }, metric: mm(30.0, 40.0) },
    data: &D41_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Spring Properties..."),
        ActionRow::new("Row_2", "Set Finish Types..."),
        ActionRow::new("Row_3", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Thick", "Diam", "Len", "Diam1"]))),
        ActionRow::new("Row_4", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(2),
    unknown: &[
        "what its shortcut-menu items Set Spring Properties..., Set Finish Types..., Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Coils"])),
    ..Catalog::NONE
};
const SB_SPRING_HOOK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(21.0, 0.0)) },
    data: &D42_DATA,
    actions: &[ActionRow::new("Row_1", "Set Wire Diameter...").does(Behaviour::Open(Dialog::ShapeData(&["Thick"])))],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thick"])),
    ..Catalog::NONE
};
const SB_GEAR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 20.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Show Web").does(Behaviour::Toggle { cell: Local::User("ShowWeb") }),
        ActionRow::new("Row_2", "Hide Keyway").does(Behaviour::Toggle { cell: Local::User("HideKeyway") }),
    ],
    layers: &[],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Show Web, Hide Keyway changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SB_TAPERED_SHAFT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 10.0)) },
    data: &D43_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "Taper"]))),
        ActionRow::new("Row_2", "Set Taper...").does(Behaviour::Open(Dialog::ShapeData(&["Taper"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Diameter"])),
    ..Catalog::NONE
};
const SB_TAPERED_KEY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 2.0)) },
    data: &D44_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length"]))),
        ActionRow::new("Row_2", "Set Taper...").does(Behaviour::Open(Dialog::ShapeData(&["Taper"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Remove Gib head").does(Behaviour::Toggle { cell: Local::User("RemoveGibHead") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Remove Gib head changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Taper"])),
    ..Catalog::NONE
};
const SB_ROUND_KEY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 2.0)) },
    data: &D45_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length"]))),
        ActionRow::new("Row_2", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Diameter"])),
    ..Catalog::NONE
};
const SB_KEYWAY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SB_COUNTERSUNK_HOLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D46_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const SB_THREADED_HOLE_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D47_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const SB_THREADED_HOLE_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D48_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "Length", "ThreadLen"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
        ActionRow::new("Row_4", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") }),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const SB_THROUGH_HOLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &D49_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Standard Sizes...").does(Behaviour::Open(Dialog::ShapeData(&["Thread"]))),
        ActionRow::new("Row_2", "Set Dimensions...").does(Behaviour::Open(Dialog::ShapeData(&["Diameter", "ParHeight"]))),
        ActionRow::new("Row_3", "Resize With Handles"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Resize With Handles do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Thread"])),
    ..Catalog::NONE
};
const SB_CHAMFER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &D50_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Chamfer Angle...").does(Behaviour::Open(Dialog::ShapeData(&["Angle"]))),
        ActionRow::new("Row_2", "Hole Chamfer"),
    ],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Hole Chamfer do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Angle"])),
    ..Catalog::NONE
};
const SB_UNDERCUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &D51_DATA,
    actions: &[ActionRow::new("Row_1", "Set Fillet Radius...").does(Behaviour::Open(Dialog::ShapeData(&["Fillet"])))],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["Fillet"])),
    ..Catalog::NONE
};
const SB_CENTERING_BORE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &D52_DATA,
    actions: &[ActionRow::new("Row_1", "Set Bore Angle...").does(Behaviour::Open(Dialog::ShapeData(&["Angle"])))],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SB_CUTAWAY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const SB_SPINDLE_END: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Show Bore").does(Behaviour::Toggle { cell: Local::User("ShowBore") })],
    layers: &[],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Show Bore changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const WS_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 20.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Insert Symbols..."),
        ActionRow::new("Row_2", "Show All Around Circle").does(Behaviour::Toggle { cell: Local::User("ShowAllAroundCircle") }),
        ActionRow::new("Row_3", "Show Tail"),
    ],
    layers: &["Annotations"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Insert Symbols..., Show Tail do",
        "whether Show All Around Circle changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const WS_ARROW_WITH_BEND: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 20.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Insert Symbols..."),
        ActionRow::new("Row_2", "Show All Around Circle").does(Behaviour::Toggle { cell: Local::User("ShowAllAroundCircle") }),
        ActionRow::new("Row_3", "Show Tail"),
    ],
    layers: &["Annotations"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Insert Symbols..., Show Tail do",
        "whether Show All Around Circle changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const WS_ADDITIONAL_ARROW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_TEXT_BLOCK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_FILLET: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 1.0 }, metric: mm(5.0, 5.0) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_SQUARE_GROOVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_V_GROOVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_BEVEL_GROOVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_U_GROOVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_J_GROOVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_FLARE_V_GROOVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_FLARE_BEVEL_GROOVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_SCARF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_SPOT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Alternate Shape").does(Behaviour::Toggle { cell: Local::User("AlternateShape") })],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Alternate Shape changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const WS_RESISTANCE_SEAM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_SLOT_PLUG: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_STUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_SURFACING: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 2.5)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_FLANGE_EDGE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_FLANGE_CORNER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_BACKING: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 2.5)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_BACKING_SPACER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_MELT_THRU: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 2.5)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_INSERT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const WS_CONTOURS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D53_DATA,
    actions: &[ActionRow::new("Row_1", "Choose Contour Type...").does(Behaviour::Open(Dialog::ShapeData(&["ContourType"])))],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    on_drop: Some(Dialog::ShapeData(&["ContourType"])),
    ..Catalog::NONE
};
const WS_CONTOURS_ANGLED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &D53_DATA,
    actions: &[ActionRow::new("Row_1", "Choose Contour Type...").does(Behaviour::Open(Dialog::ShapeData(&["ContourType"])))],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    on_drop: Some(Dialog::ShapeData(&["ContourType"])),
    ..Catalog::NONE
};
const WS_FIELD_WELD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_DATUM_SYMBOL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(5),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_DATUM_OLD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(11.25, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_DATUM_NEW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") })],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GD_DATUM_TARGETS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.64, 0.0)) },
    data: &D54_DATA,
    actions: &[ActionRow::new("Row_1", "Choose Target Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"])))],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    on_drop: Some(Dialog::ShapeData(&["SubType"])),
    ..Catalog::NONE
};
const GD_SIMPLE_FRAME: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(22.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_BASIC_FRAME: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_1_DATUM_FRAME: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 6.0, height: 1.0 }, metric: mm(35.0, 5.0) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(4),
    unknown: &["its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_2_DATUM_FRAME: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_3_DATUM_FRAME: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(45.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_STRAIGHTNESS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_FLATNESS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_CIRCULARITY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_CYLINDRICITY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_LINE_PROFILE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_SURFACE_PROFILE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_PARALLELISM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_PERPENDICULARITY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_ANGULARITY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_POSITION: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_CONCENTRICITY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_SYMMETRY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_CIRCULAR_RUNOUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") })],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GD_TOTAL_RUNOUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Alternate Symbol").does(Behaviour::Toggle { cell: Local::User("AlternateSymbol") })],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Alternate Symbol changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GD_MATERIAL_CONDITION: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_STATISTICAL_TOLERANCE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_DIAMETER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_ARC_LENGTH: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_COUNTERBORE_SPOTFACE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_COUNTERSINK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_DEPTH: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_SLOPE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_CONICAL_TAPER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const GD_SURFACE_FINISH: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.04, 5.18)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "General Indication").checked().does(Behaviour::Choose { cell: Local::User("Process"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Removal Process").does(Behaviour::Choose { cell: Local::User("Process"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "No Process Permitted").does(Behaviour::Choose { cell: Local::User("Process"), value: Literal::Number(3.0) }),
    ],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether General Indication, Removal Process, No Process Permitted changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GD_CALLOUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GD_BOX_CALLOUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GD_ALL_AROUND_CALLOUT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const GD_TEXT_BLOCK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &[],
    actions: &[],
    layers: &["Dimensions"],
    points: Points::Observed(4),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const EG_BREAKER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(9),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_CRUSHER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D56_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Crusher Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_ROLL_CRUSHER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_HAMMER_CRUSHER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_VARIOUS_CRUSHERS_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D57_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Crusher Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_VARIOUS_CRUSHERS_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D58_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Crusher Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(9),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_BALL_MILL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_VARIOUS_MILLS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D59_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Mill Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(9),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_MIXER: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.5, height: 0.75 }, metric: mm(12.0, 18.0) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &["what dragging its control handles does", "its double-click and link behaviour", "which of its connection points face outward"],
    ..Catalog::NONE
};
const EG_VARIOUS_MIXERS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 18.0)) },
    data: &D60_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Mixer Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_KNEADER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_VARIOUS_KNEADERS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D61_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Kneader Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_BLENDER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_DOUBLE_BLENDER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(9),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_FLUID_SEPARATORS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D62_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Fluid Separator Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(7),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_CYCLONE_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(9),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_CYCLONE_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(9),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_CENTRIFUGE_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D63_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Centrifuge Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_CENTRIFUGE_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_FILTER_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_FILTER_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_ROTARY_FILTER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_SCREEN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_ELECTROMAGNET: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(7),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_BRIQUETTING_MACHINE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D64_DATA,
    actions: &[
        ActionRow::new("Row_1", "Alternative").does(Behaviour::Toggle { cell: Local::User("Alternative") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(7),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Alternative changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_PRILL_TOWER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(9),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_DRYER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const EG_CONVEYOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 6.0)) },
    data: &D65_DATA,
    actions: &[
        ActionRow::new("Row_1", "One Circle").does(Behaviour::Toggle { cell: Local::User("OneCircle") }),
        ActionRow::new("Row_2", "One Line").does(Behaviour::Toggle { cell: Local::User("OneLine") }),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether One Circle, One Line changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_CONVEYOR_WHEEL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_BOOM_LOADER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(8),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_SCRAPER_CONVEYOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(36.0, 6.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_SCREW_CONVEYOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 6.0)) },
    data: &D66_DATA,
    actions: &[
        ActionRow::new("Row_1", "Alternative").does(Behaviour::Toggle { cell: Local::User("Alternative") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Alternative changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_ELEVATOR_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 0.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_ELEVATOR_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(36.0, 0.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_SKIP_HOIST: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(36.0, 10.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_OVERHEAD_CONVEYOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 9.0)) },
    data: &D67_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Overhead Conveyor Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_HOISTS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 12.0)) },
    data: &D68_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Hoist Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_ELECTRIC_MOTOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 6.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_TANK_TRUCK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 12.5)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const EG_TANK_CAR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 12.5)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(7),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const HX_HEAT_EXCHANGER_1: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.5, height: 0.5 }, metric: mm(12.0, 12.0) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &["what dragging its control handles does", "its double-click and link behaviour", "which of its connection points face outward"],
    ..Catalog::NONE
};
const HX_HEAT_EXCHANGER_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D69_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_SHELL_AND_TUBE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(36.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_TUBE_BUNDLE_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 10.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_TUBE_BUNDLE_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 9.0)) },
    data: &D70_DATA,
    actions: &[
        ActionRow::new("Row_1", "U-tubes").does(Behaviour::Toggle { cell: Local::User("UTubes") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether U-tubes changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_DOUBLE_PIPE_TYPE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 15.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_PLATE_TYPE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 9.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_FINNED_TUBE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 9.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_KETTLE_REBOILER: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 0.5 }, metric: mm(30.0, 12.0) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &["what dragging its control handles does", "its double-click and link behaviour", "which of its connection points face outward"],
    ..Catalog::NONE
};
const HX_CONDENSER: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 0.5 }, metric: mm(30.0, 12.0) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &["what dragging its control handles does", "its double-click and link behaviour", "which of its connection points face outward"],
    ..Catalog::NONE
};
const HX_EVAPORATIVE_CONDENSER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_CONDENSER_AIR_COOLED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_AIR_BLOWN_COOLER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 6.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_CHILLING_EVAPORATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 10.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_AIR_COOLING_EVAPORATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_REFRIGERATORS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 15.0)) },
    data: &D71_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Refrigerator Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_OIL_SEPARATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 7.5)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_BOILER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 15.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_FIRED_HEATER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 15.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_OIL_BURNER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 6.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_AUTOMATIC_STOKER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 9.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_COOLING_TOWER_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_COOLING_TOWER_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_COOLING_TOWER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 18.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_EXTRACTOR_HOOD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D72_DATA,
    actions: &[
        ActionRow::new("Row_1", "Open").does(Behaviour::Toggle { cell: Local::User("Open") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Open changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_AUTOCLAVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 24.0)) },
    data: &D73_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Autoclave Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Remove Motor").does(Behaviour::Toggle { cell: Local::User("RemoveMotor") }),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Remove Motor changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_FAN_BLADES: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(8.0, 2.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Horizontal Blades").checked().does(Behaviour::Choose { cell: Local::User("Blades"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Vertical Blades").does(Behaviour::Choose { cell: Local::User("Blades"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Four Blades").does(Behaviour::Choose { cell: Local::User("Blades"), value: Literal::Number(3.0) }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Horizontal Blades, Vertical Blades, Four Blades changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const HX_TRIPLE_FAN_BLADES: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(11.55, 10.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_CENTRIFUGAL_PUMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_IN_LINE_PUMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D74_DATA,
    actions: &[
        ActionRow::new("Row_1", "Alternative").does(Behaviour::Toggle { cell: Local::User("Alternative") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Alternative changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_POSITIVE_DISPLACEMENT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_ROTARY_PUMP_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_ROTARY_PUMP_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_RECIPROCATING_PUMP_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_RECIPROCATING_PUMP_COMPRESSOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_PROPORTIONING_PUMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 18.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_SELECTABLE_PUMP_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D75_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Pump Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_SELECTABLE_PUMP_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D76_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Pump Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_SELECTABLE_PUMP_3: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D77_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Pump Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_SELECTABLE_COMPRESSOR_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D78_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Compressor Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_SELECTABLE_COMPRESSOR_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D79_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Compressor Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_SELECTABLE_COMPRESSOR_3: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D80_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Compressor Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_ROTARY_COMPRESSOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_COMPRESSOR_TURBINE: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.5, height: 0.5 }, metric: mm(12.0, 12.0) },
    data: &D81_DATA,
    actions: &[
        ActionRow::new("Row_1", "Turbine").does(Behaviour::Toggle { cell: Local::User("Turbine") }),
        ActionRow::new("Row_2", "Without center line").does(Behaviour::Toggle { cell: Local::User("WithoutCenterLine") }),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "whether Turbine, Without center line changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_MOTOR_DRIVEN_TURBINE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_SELECTABLE_FAN_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D82_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Fan Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_SELECTABLE_FAN_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D82_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Fan Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_CENTRIFUGAL_FAN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D83_DATA,
    actions: &[
        ActionRow::new("Row_1", "Show Center Circle").does(Behaviour::Toggle { cell: Local::User("ShowCenterCircle") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Show Center Circle changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_AXIAL_FLOW_FAN_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D84_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Fan Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_AXIAL_FLOW_FAN_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_FAN_BLADES: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(8.0, 2.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Horizontal Blades").checked().does(Behaviour::Choose { cell: Local::User("Blades"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Vertical Blades").does(Behaviour::Choose { cell: Local::User("Blades"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Four Blades").does(Behaviour::Choose { cell: Local::User("Blades"), value: Literal::Number(3.0) }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Horizontal Blades, Vertical Blades, Four Blades changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_TRIPLE_FAN_BLADES: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(11.55, 10.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_EJECTOR_INJECTOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 15.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PU_SPRAY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 3.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Shower")],
    layers: &["Equipment"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Shower do",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_VESSEL: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.5, height: 1.0 }, metric: mm(12.0, 24.0) },
    data: &D85_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Vessel Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(9),
    unknown: &["what dragging its control handles does", "its double-click and link behaviour", "which of its connection points face outward"],
    ..Catalog::NONE
};
const VE_COLUMN: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.5, height: 1.0 }, metric: mm(12.0, 24.0) },
    data: &D86_DATA,
    actions: &[
        ActionRow::new("Row_1", "Show Seam").does(Behaviour::Toggle { cell: Local::User("ShowSeam") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(17),
    unknown: &[
        "whether Show Seam changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_TRAY_COLUMN: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.5, height: 1.0 }, metric: mm(12.5, 24.0) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(17),
    unknown: &["what dragging its control handles does", "its double-click and link behaviour", "which of its connection points face outward"],
    ..Catalog::NONE
};
const VE_FLUID_CONTACTING: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(13),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_REACTION_VESSEL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(13),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_AUTOCLAVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 24.0)) },
    data: &D73_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Autoclave Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Remove Motor").does(Behaviour::Toggle { cell: Local::User("RemoveMotor") }),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Remove Motor changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_TANK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(7),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_OPEN_TANK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 18.0)) },
    data: &D87_DATA,
    actions: &[
        ActionRow::new("Row_1", "Show Tank Lip").does(Behaviour::Toggle { cell: Local::User("ShowTankLip") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(11),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Show Tank Lip changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_CLOSED_TANK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 18.0)) },
    data: &D88_DATA,
    actions: &[
        ActionRow::new("Row_1", "Peaked Roof").does(Behaviour::Toggle { cell: Local::User("PeakedRoof") }),
        ActionRow::new("Row_2", "Show Sump").does(Behaviour::Toggle { cell: Local::User("ShowSump") }),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(13),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Peaked Roof, Show Sump changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_COVERED_TANK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 18.0)) },
    data: &D89_DATA,
    actions: &[
        ActionRow::new("Row_1", "Floating Roof").does(Behaviour::Toggle { cell: Local::User("FloatingRoof") }),
        ActionRow::new("Row_2", "Show Sump").does(Behaviour::Toggle { cell: Local::User("ShowSump") }),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(13),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Floating Roof, Show Sump changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_CLARIFIER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(11),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_GAS_HOLDER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 24.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(11),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_STORAGE_SPHERE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 36.0)) },
    data: &D55_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Equipment"],
    points: Points::Observed(6),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_BARREL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 12.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_GAS_CYLINDER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 12.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_BAG: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 12.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_CARRYING_VESSEL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 12.0)) },
    data: &D90_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Carrying Vessel Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Equipment"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VE_TRAY_DASHED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VE_TRAY_SOLID: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const VE_WATER_SURFACE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VE_BRANCH_FITTING: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(1),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VE_ACCESS_POINT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VE_FLANGED_ACCESS_POINT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 0.0)) },
    data: &[],
    actions: &[],
    layers: &["Equipment"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_INDICATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_INDICATOR_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_DASHED_MID_LINE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_STEAM_TRACED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D92_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_LEVEL_METER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(7),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_DOUBLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 6.0)) },
    data: &[],
    actions: &[],
    layers: &["Instrument"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_LIGHT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_CRT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_CRT_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_PLC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_PLC_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_COMPUTER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_COMPUTER_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D91_DATA,
    actions: &[
        ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
        ActionRow::new("Row_2", ""),
        ActionRow::new("Row_3", "Set Instrument Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType2"]))),
        ActionRow::new("Row_4", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_PRESSURE_GAUGES: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 6.0)) },
    data: &D93_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Presure Gauge Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_THERMOMETERS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 6.0)) },
    data: &D94_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Thermometer Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_FLOWMETERS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 6.0)) },
    data: &D95_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Flowmeter Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_LEVEL_METERS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 6.0)) },
    data: &D96_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Level Meter Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_INDICATOR_RECORDER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 6.0)) },
    data: &D97_DATA,
    actions: &[
        ActionRow::new("Row_1", "Recorder"),
        ActionRow::new("Row_2", "Set Level Meter Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Recorder do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_VENTURI: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 3.0)) },
    data: &D98_DATA,
    actions: &[
        ActionRow::new("Row_1", "Without Pressure Taps").does(Behaviour::Toggle { cell: Local::User("WithoutPressureTaps") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Without Pressure Taps changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_FLOWMETER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_ROTAMETER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_VORTEX_SENSOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_PROPELLER_METER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_GENERIC_UTILITY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_CONVERTER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    data: &D100_DATA,
    actions: &[
        ActionRow::new("Row_1", "First half filled").does(Behaviour::Choose { cell: Local::User("Half"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Second half filled").does(Behaviour::Choose { cell: Local::User("Half"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether First half filled, Second half filled changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_OPERATOR_BOX: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D100_DATA,
    actions: &[
        ActionRow::new("Row_1", "First half filled").does(Behaviour::Choose { cell: Local::User("Half"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Second half filled").does(Behaviour::Choose { cell: Local::User("Half"), value: Literal::Number(2.0) }),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether First half filled, Second half filled changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_AND_GATE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_OR_GATE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_NOT_GATE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_CORRECTING_ELEMENT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_DIAMOND: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D99_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Instrument"],
    points: Points::Observed(5),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const IN_SIGNAL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_DATA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_PNEUMATIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_PNEUMATIC_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_PNEUMATIC_BINARY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_ELECTRIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_ELECTRIC_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_ELECTRIC_3: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_ELECTRIC_BINARY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_ELECTRIC_BINARY_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_CAPILLARY_TUBE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_HYDRAULIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_HYDRAULIC_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_ELECTROMAGNETIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_ELECTROMAGNETIC_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_HEATED_COOLED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_HEAT_TRACE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_MECHANICAL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_MECHANICAL_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Signal Line"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const IN_PID_SIGNAL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_DATA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 1.59)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_PNEUMATIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_PNEUMATIC_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_PNEUMATIC_BINARY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_ELECTRIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_ELECTRIC_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_ELECTRICAL_3: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_ELECTRIC_BINARY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_ELECTRICAL_BINARY_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_CAPILLARY_TUBE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_HYDRAULIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_HYDRAULIC_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_ELECTROMAGNETIC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.67, 1.58)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_ELECTROMAGNETIC_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 1.59)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_HEATED_COOLED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.4, 1.59)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_HEAT_TRACE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.17, 1.58)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_MECHANICAL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 1.59)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const IN_PID_MECHANICAL_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 0.79)) },
    data: &[],
    actions: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const PL_MAJOR_PIPELINE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &D101_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Pipelines"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PL_MAJOR_PIPELINE_R: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &D101_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Pipelines"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PL_MAJOR_PIPELINE_L: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &D101_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Pipelines"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PL_MINOR_PIPELINE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &D101_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Pipelines"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PL_MINOR_PIPELINE_R: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &D101_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Pipelines"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PL_MINOR_PIPELINE_L: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.43, 0.0)) },
    data: &D101_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Pipelines"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VF_GATE_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D102_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_WEDGE_PARALLEL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D103_DATA,
    actions: &[
        ActionRow::new("Row_1", "Parallel Slide").does(Behaviour::Toggle { cell: Local::User("ParallelSlide") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Parallel Slide changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_GLOBE_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D104_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_BALL_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D105_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_PLUG_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D106_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_BUTTERFLY_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D107_DATA,
    actions: &[
        ActionRow::new("Row_1", "Butterfly valve 2"),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Butterfly valve 2 do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_DIAPHRAGM_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D108_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_NEEDLE_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D109_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_SCREW_DOWN_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D110_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_FLANGED_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D102_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_ANGLE_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D111_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_CHECK_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D112_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_STOP_CHECK_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D102_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_RELIEF_VALVES: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D113_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_RELIEF_ANGLE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D114_DATA,
    actions: &[
        ActionRow::new("Row_1", "Angle Pressure"),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Angle Pressure do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_POWERED_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D115_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Set Power...").does(Behaviour::Open(Dialog::ShapeData(&["Power"]))),
        ActionRow::new("Row_3", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_REDUCING_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D116_DATA,
    actions: &[
        ActionRow::new("Row_1", "Reducing Valve 2"),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Reducing Valve 2 do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_FLOAT_OPERATED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D117_DATA,
    actions: &[
        ActionRow::new("Row_1", "Float Operated 2"),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Float Operated 2 do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_CHARACTERIZED_PORT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D102_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Valve"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_3_WAY_PLUG_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D118_DATA,
    actions: &[
        ActionRow::new("Row_1", "Set Valve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"]))),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Valve"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_MIXING_VALVE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D102_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Valve"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_VALVE_MANIFOLD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 9.0)) },
    data: &D119_DATA,
    actions: &[ActionRow::new("Row_1", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") })],
    layers: &["Valve"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const VF_GENERAL_JOINT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(0.0, 6.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_BUTT_WELD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(2.0, 6.0)) },
    data: &D120_DATA,
    actions: &[ActionRow::new("Row_1", "Set Weld Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"])))],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_FLANGED_BOLTED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(0.75, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_SOLDERED_SOLVENT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 3.0)) },
    data: &D121_DATA,
    actions: &[ActionRow::new("Row_1", "Solder/Solvent 2")],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Solder/Solvent 2 do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_SCREWED_JOINTS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 3.0)) },
    data: &D122_DATA,
    actions: &[ActionRow::new("Row_1", "Set Screw Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"])))],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_SOCKET_WITH_SPIGOT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.5, 3.0)) },
    data: &D123_DATA,
    actions: &[ActionRow::new("Row_1", "Set Socket Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"])))],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_SLEEVE_JOINT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.5, 3.0)) },
    data: &D124_DATA,
    actions: &[ActionRow::new("Row_1", "Select Sleeve Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"])))],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_SOCKET_WELD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.5, 3.0)) },
    data: &D125_DATA,
    actions: &[ActionRow::new("Row_1", "Socket weld 2")],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Socket weld 2 do",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_SWIVEL_JOINT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 3.0)) },
    data: &D126_DATA,
    actions: &[ActionRow::new("Row_1", "Set Swivel Joint Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"])))],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_ELECTRICALLY_BONDED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_ELECTRICALLY_INSULATED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.5, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_REDUCER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 3.0)) },
    data: &D102_DATA,
    actions: &[
        ActionRow::new("Row_1", "Flip Sides").does(Behaviour::Toggle { cell: Local::User("FlipSides") }),
        ActionRow::new("Row_2", "Hide Tag").does(Behaviour::Toggle { cell: Local::User("PEHideTag") }),
    ],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Flip Sides changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_END_CAPS_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.5, 3.0)) },
    data: &D127_DATA,
    actions: &[ActionRow::new("Row_1", "Set End Cap Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"])))],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_END_CAPS_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.5, 3.0)) },
    data: &D128_DATA,
    actions: &[ActionRow::new("Row_1", "Set End Cap Type...").does(Behaviour::Open(Dialog::ShapeData(&["SubType"])))],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_BURSTING_DISC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(14.4, 2.4)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_FLAME_ARRESTER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.25, 4.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_STRAINER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_Y_STRAINER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.8, 1.2)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(4),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_SEPARATOR: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_LIQUID_SEAL_OPEN_CLOSED: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_EXHAUST_SILENCER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_DRAIN_SILENCER: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_TUNDISH: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.5, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_BELL_MOUTH: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_EXHAUST_HEAD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_OPEN_VENT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.5, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_SYPHON_DRAIN: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.5, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const VF_HYDRANT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(1.5, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Pipelines"],
    points: Points::Observed(3),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
        "which of its connection points face outward",
    ],
    ..Catalog::NONE
};
const PA_INTERFACE_POINT_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D129_DATA,
    actions: &[
        ActionRow::new("Row_1", "First half filled").checked().does(Behaviour::Choose { cell: Local::User("Half"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Second half filled").does(Behaviour::Choose { cell: Local::User("Half"), value: Literal::Number(2.0) }),
    ],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether First half filled, Second half filled changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PA_INTERFACE_POINT_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &D130_DATA,
    actions: &[
        ActionRow::new("Row_1", "First half filled").does(Behaviour::Choose { cell: Local::User("Half"), value: Literal::Number(1.0) }),
        ActionRow::new("Row_2", "Second half filled").does(Behaviour::Choose { cell: Local::User("Half"), value: Literal::Number(2.0) }),
    ],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether First half filled, Second half filled changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PA_OFF_SHEET_LABEL_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 6.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("_ResizeWithText") })],
    layers: &["Annotations"],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "the off-page reference dialog its drop opens",
    ],
    ..Catalog::NONE
};
const PA_OFF_SHEET_LABEL_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 6.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("_ResizeWithText") })],
    layers: &["Annotations"],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "the off-page reference dialog its drop opens",
    ],
    ..Catalog::NONE
};
const PA_OFF_SHEET_LABEL_3: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 6.0)) },
    data: &[],
    actions: &[ActionRow::new("Row_1", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("_ResizeWithText") })],
    layers: &["Annotations"],
    points: Points::Observed(2),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "its double-click and link behaviour",
        "the off-page reference dialog its drop opens",
    ],
    ..Catalog::NONE
};
const PA_CALLOUT_1: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(19.05, 3.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Configure Callout..."),
        ActionRow::new("Row_2", "Show Leader"),
        ActionRow::new("Row_3", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
    ],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Configure Callout..., Show Leader do",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PA_CALLOUT_2: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.35, 6.5)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Configure Callout..."),
        ActionRow::new("Row_2", "Show Leader"),
        ActionRow::new("Row_3", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
    ],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Configure Callout..., Show Leader do",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PA_CALLOUT_3: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(19.05, 3.17)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Configure Callout..."),
        ActionRow::new("Row_2", "Show Leader"),
        ActionRow::new("Row_3", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
    ],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Configure Callout..., Show Leader do",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PA_CALLOUT_4: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(19.05, 3.17)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Configure Callout..."),
        ActionRow::new("Row_2", "Hide Leader"),
        ActionRow::new("Row_3", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
    ],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Configure Callout..., Hide Leader do",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PA_CALLOUT_5: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.5, 6.5)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Configure Callout..."),
        ActionRow::new("Row_2", "Hide Leader"),
        ActionRow::new("Row_3", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
    ],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Configure Callout..., Hide Leader do",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PA_CALLOUT_6: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.5, 6.5)) },
    data: &[],
    actions: &[
        ActionRow::new("Row_1", "Configure Callout..."),
        ActionRow::new("Row_2", "Hide Leader"),
        ActionRow::new("Row_3", "Resize Shape with Text").does(Behaviour::Toggle { cell: Local::User("ResizeWithText") }),
    ],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what its shortcut-menu items Configure Callout..., Hide Leader do",
        "whether Resize Shape with Text changes the figure as DiaCraft reads its label",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PA_SLOPE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &[
        "the size on a US page (a drop there takes the metric size)",
        "what dragging its control handles does",
        "its double-click and link behaviour",
    ],
    ..Catalog::NONE
};
const PA_6_PT_TEXT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(18.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const PA_8_PT_TEXT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(24.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const PA_10_PT_TEXT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const PA_6_PT_TEXT_AND_LINE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.35, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const PA_8_PT_TEXT_AND_LINE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.06, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const PA_10_PT_TEXT_AND_LINE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.52, 3.0)) },
    data: &[],
    actions: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the size on a US page (a drop there takes the metric size)", "its double-click and link behaviour"],
    ..Catalog::NONE
};
const PA_EQUIPMENT_LIST: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 20.0)) },
    report: Some(&report::EQUIPMENT_LIST),
    points: Points::Observed(0),
    unknown: &["the columns of the reference's report definition (DiaCraft's own list of the class's rows)"],
    ..Catalog::NONE
};
const PA_PIPELINE_LIST: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 20.0)) },
    report: Some(&report::PIPELINE_LIST),
    points: Points::Observed(0),
    unknown: &["the columns of the reference's report definition (DiaCraft's own list of the class's rows)"],
    ..Catalog::NONE
};
const PA_VALVE_LIST: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 20.0)) },
    report: Some(&report::VALVE_LIST),
    points: Points::Observed(0),
    unknown: &["the columns of the reference's report definition (DiaCraft's own list of the class's rows)"],
    ..Catalog::NONE
};
const PA_INSTRUMENT_LIST: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 20.0)) },
    report: Some(&report::INSTRUMENT_LIST),
    points: Points::Observed(0),
    unknown: &["the columns of the reference's report definition (DiaCraft's own list of the class's rows)"],
    ..Catalog::NONE
};

/// What the catalogue knows of each master, by its identity.
pub(in crate::stencil) static CATALOG: [((u16, u16), &Catalog); 526] = [
    ((980, 1), &VA_2_POSITION_2_3_4_PORT),
    ((980, 2), &VA_2_POSITION_5_PORT),
    ((980, 3), &VA_3_POSITION_2_3_4_PORT),
    ((980, 4), &VA_3_POSITION_5_PORT),
    ((980, 5), &VA_4_POSITION_2_3_4_PORT),
    ((980, 6), &VA_4_POSITION_5_PORT),
    ((980, 7), &VA_BOX),
    ((980, 8), &VA_2_PORT),
    ((980, 9), &VA_2_PORT_CLOSED),
    ((980, 10), &VA_3_PORT),
    ((980, 11), &VA_3_PORT_CROSSOVER),
    ((980, 12), &VA_4_PORT),
    ((980, 13), &VA_4_PORT_CLOSED),
    ((980, 14), &VA_4_PORT_CROSSED),
    ((980, 15), &VA_4_PORT_TANDEM),
    ((980, 16), &VA_4_PORT_OPEN),
    ((980, 17), &VA_4_PORT_SEMI_CONNECTED),
    ((980, 18), &VA_4_PORT_CROSSOVER),
    ((980, 19), &VA_5_PORT),
    ((980, 20), &VA_5_PORT_CLOSED),
    ((980, 21), &VA_5_PORT_CROSSOVER),
    ((980, 22), &VA_SPRING),
    ((980, 23), &VA_PLUNGER),
    ((980, 24), &VA_ROLLER),
    ((980, 25), &VA_MANUAL_OVERRIDE),
    ((980, 26), &VA_PULL_PUSH_BUTTON),
    ((980, 27), &VA_LEVER),
    ((980, 28), &VA_PEDAL_TREADLE),
    ((980, 29), &VA_ELECTRIC_ROTOR),
    ((980, 30), &VA_ELECTRIC_LINEAR),
    ((980, 31), &VA_PILOT_OPERATED),
    ((980, 32), &VA_DETENT),
    ((980, 33), &VA_LATCH),
    ((980, 34), &VA_OVER_CENTER),
    ((980, 35), &VA_ROD),
    ((980, 36), &VA_SHAFT),
    ((980, 37), &VA_ARROW),
    ((980, 38), &VA_VARIABLE_ARROW),
    ((980, 39), &VA_CURVED_ARROW),
    ((980, 40), &VA_FLUID_FLOW),
    ((980, 41), &VA_FLUID_ENERGY),
    ((980, 42), &VA_AIR_EXHAUST_PORT),
    ((980, 43), &VA_AIR_BLEED),
    ((980, 44), &VA_FLEXIBLE_LINE),
    ((980, 45), &VA_ROTARY_CONNECTION),
    ((980, 46), &VA_JUNCTION_DOT),
    ((980, 47), &VA_JUNCTION_CROSSING),
    ((980, 48), &VA_CLOSED_PATH),
    ((980, 49), &VA_CLOSED_PATH_DOUBLE),
    ((980, 50), &VA_ELECTRIC),
    ((980, 51), &VA_RESTRICTION),
    ((980, 52), &VA_TEMPERATURE),
    ((981, 1), &FE_PUMP_MOTOR_SIMPLE),
    ((981, 2), &FE_PUMP_MOTOR_1),
    ((981, 3), &FE_PUMP_MOTOR_2),
    ((981, 4), &FE_AIR_COMPRESSOR),
    ((981, 5), &FE_ACTUATOR_SEMI_ROTARY),
    ((981, 6), &FE_DRIVE_UNIT),
    ((981, 7), &FE_SINGLE_ACTING),
    ((981, 8), &FE_DOUBLE_ACTING),
    ((981, 9), &FE_DOUBLE_ACTING_MAGNETIC),
    ((981, 10), &FE_DOUBLE_ENDED),
    ((981, 11), &FE_TELESCOPIC),
    ((981, 12), &FE_ACTUATOR),
    ((981, 13), &FE_INTENSIFIER),
    ((981, 14), &FE_ACTUATOR_INTENSIFIER),
    ((981, 15), &FE_ACCUMULATOR),
    ((981, 16), &FE_AIR_RECEIVER),
    ((981, 17), &FE_ENERGY_SOURCE),
    ((981, 18), &FE_ENERGY_SOURCE_1),
    ((981, 19), &FE_VENTED_RESERVOIR),
    ((981, 20), &FE_SEALED_RESERVOIR),
    ((981, 21), &FE_DRAIN),
    ((981, 22), &FE_FILTER),
    ((981, 23), &FE_SEPARATOR),
    ((981, 24), &FE_AIR_DRYER_LUBRICATOR),
    ((981, 25), &FE_AIR_SERVICE_UNIT),
    ((981, 26), &FE_HEAT_EXCHANGER),
    ((981, 27), &FE_SILENCER),
    ((981, 28), &FE_PRESSURE_GAUGE),
    ((981, 29), &FE_THERMOMETER),
    ((981, 30), &FE_FLOW_INDICATOR),
    ((981, 31), &FE_FLOWMETER),
    ((981, 32), &FE_TACHOMETER),
    ((981, 33), &FE_SWITCH_TRANSDUCER),
    ((981, 34), &FE_PULSE_COUNTER_1),
    ((981, 35), &FE_PULSE_COUNTER_2),
    ((982, 1), &FV_2_2_VALVE),
    ((982, 2), &FV_3_2_VALVE),
    ((982, 3), &FV_4_2_VALVE),
    ((982, 4), &FV_5_2_VALVE),
    ((982, 5), &FV_4_3_VALVE),
    ((982, 6), &FV_5_3_VALVE),
    ((982, 7), &FV_CARTRIDGE_VALVE),
    ((982, 8), &FV_RESTRICTOR_VALVE),
    ((982, 9), &FV_GATE_VALVE),
    ((982, 10), &FV_ONE_WAY_RESTRICTOR),
    ((982, 11), &FV_FLOW_CONTROL),
    ((982, 12), &FV_FLOW_DIVIDER),
    ((982, 13), &FV_NON_RETURN),
    ((982, 14), &FV_SHUTTLE_VALVE),
    ((982, 15), &FV_QUICK_EXHAUST),
    ((982, 16), &FV_COUPLING_CONNECTED),
    ((982, 17), &FV_COUPLING_DISCONNECTED),
    ((982, 18), &FV_PRESSURE_RELIEF),
    ((982, 19), &FV_PRESSURE_RELIEF_2),
    ((982, 20), &FV_PRESSURE_RELIEF_E),
    ((982, 21), &FV_PRESSURE_REDUCING),
    ((983, 1), &FA_SQUARE_HEAD),
    ((983, 2), &FA_SQUARE_HEAD_TOP),
    ((983, 3), &FA_HEX_HEAD),
    ((983, 4), &FA_HEX_HEAD_TOP),
    ((983, 5), &FA_HEX_SOCKET),
    ((983, 6), &FA_HEX_SOCKET_TOP),
    ((983, 7), &FA_HEX_SHOULDER),
    ((983, 8), &FA_SHOULDER_SLOTTED),
    ((983, 9), &FA_WING_SCREW),
    ((983, 10), &FA_WING_SCREW_TOP),
    ((983, 11), &FA_PANHEAD_SLOTTED),
    ((983, 12), &FA_PANHEAD_TOP),
    ((983, 13), &FA_ROUNDHEAD_SLOTTED),
    ((983, 14), &FA_ROUNDHEAD_TOP),
    ((983, 15), &FA_COUNTERSUNK_SLOTTED),
    ((983, 16), &FA_COUNTERSUNK_TOP),
    ((983, 17), &FA_RAISED_CK_SLOTTED),
    ((983, 18), &FA_RAISED_CK_TOP),
    ((983, 19), &FA_FILLISTER_SLOTTED),
    ((983, 20), &FA_FILLISTER_TOP),
    ((983, 21), &FA_CHEESE_HEAD_SLOTTED),
    ((983, 22), &FA_CHEESE_HEAD_TOP),
    ((983, 23), &FA_PANHEAD_TYPE_Z_CROSS_RECESS),
    ((983, 24), &FA_RAISED_CK_TYPE_Z_CROSS_RECESS),
    ((983, 25), &FA_COUNTERSUNK_TYPE_Z_CROSS_RECESS),
    ((983, 26), &FA_TYPE_Z_CROSS_RECESS_TOP_1),
    ((983, 27), &FA_TYPE_Z_CROSS_RECESS_TOP_2),
    ((983, 28), &FA_SQUARE_NUT),
    ((983, 29), &FA_SQUARE_NUT_TOP),
    ((983, 30), &FA_HEX_NUT),
    ((983, 31), &FA_HEX_NUT_TOP),
    ((983, 32), &FA_HEX_JAM_NUT),
    ((983, 33), &FA_HEX_CAP_NUT),
    ((983, 34), &FA_WING_NUT_1),
    ((983, 35), &FA_WING_NUT_2),
    ((983, 36), &FA_WING_NUT_TOP),
    ((984, 1), &FB_SQUARE_HEAD_SET),
    ((984, 2), &FB_SQUARE_SET_TOP),
    ((984, 3), &FB_SLOTTED_HEAD_SET),
    ((984, 4), &FB_SLOTTED_SET_TOP),
    ((984, 5), &FB_HEX_HEAD_SET),
    ((984, 6), &FB_HEX_SET_TOP),
    ((984, 7), &FB_HEX_BEVEL_HEAD_SET),
    ((984, 8), &FB_HEX_BEVEL_SET_TOP),
    ((984, 9), &FB_FLUTED_HEAD_SET),
    ((984, 10), &FB_FLUTED_SET_TOP),
    ((984, 11), &FB_ROUND_HEAD_RIVET),
    ((984, 12), &FB_THIN_ROUND_HEAD_RIVET),
    ((984, 13), &FB_TRUSS_HEAD_RIVET),
    ((984, 14), &FB_PAN_HEAD_RIVET),
    ((984, 15), &FB_COLLAR_HEAD_RIVET),
    ((984, 16), &FB_FLAT_HEAD_RIVET),
    ((984, 17), &FB_COUNTERSUNK_RIVET_1),
    ((984, 18), &FB_COUNTERSUNK_RIVET_2),
    ((984, 19), &FB_WASHER),
    ((984, 20), &FB_WASHER_TOP),
    ((984, 21), &FB_WASHER_CHAMFER),
    ((984, 22), &FB_WASHER_TOP_CHAMFER),
    ((984, 23), &FB_SPRING_LOCK_WASHER),
    ((984, 24), &FB_SPRING_LOCK_WASHER_TOP),
    ((984, 25), &FB_TAPER_PIN),
    ((984, 26), &FB_STUD),
    ((984, 27), &FB_BALL_PLUNGER),
    ((985, 1), &SB_GENERAL),
    ((985, 2), &SB_DEEP_GROOVE),
    ((985, 3), &SB_ANGULAR_CONTACT),
    ((985, 4), &SB_ANGULAR_CONT_DBL),
    ((985, 5), &SB_SELF_ALIGNING_DOUBLE),
    ((985, 6), &SB_THRUST),
    ((985, 7), &SB_CYLINDRICAL_ROLLER),
    ((985, 8), &SB_CYLINDRICAL_ROLLER_DBL),
    ((985, 9), &SB_TAPER_ROLLER),
    ((985, 10), &SB_NEEDLE_ROLLER),
    ((985, 11), &SB_SPHERICAL_ROLLER_DBL),
    ((985, 12), &SB_HELICAL_SPRING),
    ((985, 13), &SB_SPRING_HOOK),
    ((985, 14), &SB_GEAR),
    ((985, 15), &SB_TAPERED_SHAFT),
    ((985, 16), &SB_TAPERED_KEY),
    ((985, 17), &SB_ROUND_KEY),
    ((985, 18), &SB_KEYWAY),
    ((985, 19), &SB_COUNTERSUNK_HOLE),
    ((985, 20), &SB_THREADED_HOLE_1),
    ((985, 21), &SB_THREADED_HOLE_2),
    ((985, 22), &SB_THROUGH_HOLE),
    ((985, 23), &SB_CHAMFER),
    ((985, 24), &SB_UNDERCUT),
    ((985, 25), &SB_CENTERING_BORE),
    ((985, 26), &SB_CUTAWAY),
    ((985, 27), &SB_SPINDLE_END),
    ((986, 1), &WS_ARROW),
    ((986, 2), &WS_ARROW_WITH_BEND),
    ((986, 3), &WS_ADDITIONAL_ARROW),
    ((986, 4), &WS_TEXT_BLOCK),
    ((986, 5), &WS_FILLET),
    ((986, 6), &WS_SQUARE_GROOVE),
    ((986, 7), &WS_V_GROOVE),
    ((986, 8), &WS_BEVEL_GROOVE),
    ((986, 9), &WS_U_GROOVE),
    ((986, 10), &WS_J_GROOVE),
    ((986, 11), &WS_FLARE_V_GROOVE),
    ((986, 12), &WS_FLARE_BEVEL_GROOVE),
    ((986, 13), &WS_SCARF),
    ((986, 14), &WS_SPOT),
    ((986, 15), &WS_RESISTANCE_SEAM),
    ((986, 16), &WS_SLOT_PLUG),
    ((986, 17), &WS_STUD),
    ((986, 18), &WS_SURFACING),
    ((986, 19), &WS_FLANGE_EDGE),
    ((986, 20), &WS_FLANGE_CORNER),
    ((986, 21), &WS_BACKING),
    ((986, 22), &WS_BACKING_SPACER),
    ((986, 23), &WS_MELT_THRU),
    ((986, 24), &WS_INSERT),
    ((986, 25), &WS_CONTOURS),
    ((986, 26), &WS_CONTOURS_ANGLED),
    ((986, 27), &WS_FIELD_WELD),
    ((987, 1), &GD_DATUM_SYMBOL),
    ((987, 2), &GD_DATUM_OLD),
    ((987, 3), &GD_DATUM_NEW),
    ((987, 4), &GD_DATUM_TARGETS),
    ((987, 5), &GD_SIMPLE_FRAME),
    ((987, 6), &GD_BASIC_FRAME),
    ((987, 7), &GD_1_DATUM_FRAME),
    ((987, 8), &GD_2_DATUM_FRAME),
    ((987, 9), &GD_3_DATUM_FRAME),
    ((987, 10), &GD_STRAIGHTNESS),
    ((987, 11), &GD_FLATNESS),
    ((987, 12), &GD_CIRCULARITY),
    ((987, 13), &GD_CYLINDRICITY),
    ((987, 14), &GD_LINE_PROFILE),
    ((987, 15), &GD_SURFACE_PROFILE),
    ((987, 16), &GD_PARALLELISM),
    ((987, 17), &GD_PERPENDICULARITY),
    ((987, 18), &GD_ANGULARITY),
    ((987, 19), &GD_POSITION),
    ((987, 20), &GD_CONCENTRICITY),
    ((987, 21), &GD_SYMMETRY),
    ((987, 22), &GD_CIRCULAR_RUNOUT),
    ((987, 23), &GD_TOTAL_RUNOUT),
    ((987, 24), &GD_MATERIAL_CONDITION),
    ((987, 25), &GD_STATISTICAL_TOLERANCE),
    ((987, 26), &GD_DIAMETER),
    ((987, 27), &GD_ARC_LENGTH),
    ((987, 28), &GD_COUNTERBORE_SPOTFACE),
    ((987, 29), &GD_COUNTERSINK),
    ((987, 30), &GD_DEPTH),
    ((987, 31), &GD_SLOPE),
    ((987, 32), &GD_CONICAL_TAPER),
    ((987, 33), &GD_SURFACE_FINISH),
    ((987, 34), &GD_CALLOUT),
    ((987, 35), &GD_BOX_CALLOUT),
    ((987, 36), &GD_ALL_AROUND_CALLOUT),
    ((987, 37), &GD_TEXT_BLOCK),
    ((988, 1), &EG_BREAKER),
    ((988, 2), &EG_CRUSHER),
    ((988, 3), &EG_ROLL_CRUSHER),
    ((988, 4), &EG_HAMMER_CRUSHER),
    ((988, 5), &EG_VARIOUS_CRUSHERS_1),
    ((988, 6), &EG_VARIOUS_CRUSHERS_2),
    ((988, 7), &EG_BALL_MILL),
    ((988, 8), &EG_VARIOUS_MILLS),
    ((988, 9), &EG_MIXER),
    ((988, 10), &EG_VARIOUS_MIXERS),
    ((988, 11), &EG_KNEADER),
    ((988, 12), &EG_VARIOUS_KNEADERS),
    ((988, 13), &EG_BLENDER),
    ((988, 14), &EG_DOUBLE_BLENDER),
    ((988, 15), &EG_FLUID_SEPARATORS),
    ((988, 16), &EG_CYCLONE_1),
    ((988, 17), &EG_CYCLONE_2),
    ((988, 18), &EG_CENTRIFUGE_1),
    ((988, 19), &EG_CENTRIFUGE_2),
    ((988, 20), &EG_FILTER_1),
    ((988, 21), &EG_FILTER_2),
    ((988, 22), &EG_ROTARY_FILTER),
    ((988, 23), &EG_SCREEN),
    ((988, 24), &EG_ELECTROMAGNET),
    ((988, 25), &EG_BRIQUETTING_MACHINE),
    ((988, 26), &EG_PRILL_TOWER),
    ((988, 27), &EG_DRYER),
    ((988, 28), &EG_CONVEYOR),
    ((988, 29), &EG_CONVEYOR_WHEEL),
    ((988, 30), &EG_BOOM_LOADER),
    ((988, 31), &EG_SCRAPER_CONVEYOR),
    ((988, 32), &EG_SCREW_CONVEYOR),
    ((988, 33), &EG_ELEVATOR_1),
    ((988, 34), &EG_ELEVATOR_2),
    ((988, 35), &EG_SKIP_HOIST),
    ((988, 36), &EG_OVERHEAD_CONVEYOR),
    ((988, 37), &EG_HOISTS),
    ((988, 38), &EG_ELECTRIC_MOTOR),
    ((988, 39), &EG_TANK_TRUCK),
    ((988, 40), &EG_TANK_CAR),
    ((989, 1), &HX_HEAT_EXCHANGER_1),
    ((989, 2), &HX_HEAT_EXCHANGER_2),
    ((989, 3), &HX_SHELL_AND_TUBE),
    ((989, 4), &HX_TUBE_BUNDLE_1),
    ((989, 5), &HX_TUBE_BUNDLE_2),
    ((989, 6), &HX_DOUBLE_PIPE_TYPE),
    ((989, 7), &HX_PLATE_TYPE),
    ((989, 8), &HX_FINNED_TUBE),
    ((989, 9), &HX_KETTLE_REBOILER),
    ((989, 10), &HX_CONDENSER),
    ((989, 11), &HX_EVAPORATIVE_CONDENSER),
    ((989, 12), &HX_CONDENSER_AIR_COOLED),
    ((989, 13), &HX_AIR_BLOWN_COOLER),
    ((989, 14), &HX_CHILLING_EVAPORATOR),
    ((989, 15), &HX_AIR_COOLING_EVAPORATOR),
    ((989, 16), &HX_REFRIGERATORS),
    ((989, 17), &HX_OIL_SEPARATOR),
    ((989, 18), &HX_BOILER),
    ((989, 19), &HX_FIRED_HEATER),
    ((989, 20), &HX_OIL_BURNER),
    ((989, 21), &HX_AUTOMATIC_STOKER),
    ((989, 22), &HX_COOLING_TOWER_1),
    ((989, 23), &HX_COOLING_TOWER_2),
    ((989, 24), &HX_COOLING_TOWER),
    ((989, 25), &HX_EXTRACTOR_HOOD),
    ((989, 26), &HX_AUTOCLAVE),
    ((989, 27), &HX_FAN_BLADES),
    ((989, 28), &HX_TRIPLE_FAN_BLADES),
    ((990, 1), &PU_CENTRIFUGAL_PUMP),
    ((990, 2), &PU_IN_LINE_PUMP),
    ((990, 3), &PU_POSITIVE_DISPLACEMENT),
    ((990, 4), &PU_ROTARY_PUMP_1),
    ((990, 5), &PU_ROTARY_PUMP_2),
    ((990, 6), &PU_RECIPROCATING_PUMP_2),
    ((990, 7), &PU_RECIPROCATING_PUMP_COMPRESSOR),
    ((990, 8), &PU_PROPORTIONING_PUMP),
    ((990, 9), &PU_SELECTABLE_PUMP_1),
    ((990, 10), &PU_SELECTABLE_PUMP_2),
    ((990, 11), &PU_SELECTABLE_PUMP_3),
    ((990, 12), &PU_SELECTABLE_COMPRESSOR_1),
    ((990, 13), &PU_SELECTABLE_COMPRESSOR_2),
    ((990, 14), &PU_SELECTABLE_COMPRESSOR_3),
    ((990, 15), &PU_ROTARY_COMPRESSOR),
    ((990, 16), &PU_COMPRESSOR_TURBINE),
    ((990, 17), &PU_MOTOR_DRIVEN_TURBINE),
    ((990, 18), &PU_SELECTABLE_FAN_1),
    ((990, 19), &PU_SELECTABLE_FAN_2),
    ((990, 20), &PU_CENTRIFUGAL_FAN),
    ((990, 21), &PU_AXIAL_FLOW_FAN_1),
    ((990, 22), &PU_AXIAL_FLOW_FAN_2),
    ((990, 23), &PU_FAN_BLADES),
    ((990, 24), &PU_TRIPLE_FAN_BLADES),
    ((990, 25), &PU_EJECTOR_INJECTOR),
    ((990, 26), &PU_SPRAY),
    ((991, 1), &VE_VESSEL),
    ((991, 2), &VE_COLUMN),
    ((991, 3), &VE_TRAY_COLUMN),
    ((991, 4), &VE_FLUID_CONTACTING),
    ((991, 5), &VE_REACTION_VESSEL),
    ((991, 6), &VE_AUTOCLAVE),
    ((991, 7), &VE_TANK),
    ((991, 8), &VE_OPEN_TANK),
    ((991, 9), &VE_CLOSED_TANK),
    ((991, 10), &VE_COVERED_TANK),
    ((991, 11), &VE_CLARIFIER),
    ((991, 12), &VE_GAS_HOLDER),
    ((991, 13), &VE_STORAGE_SPHERE),
    ((991, 14), &VE_BARREL),
    ((991, 15), &VE_GAS_CYLINDER),
    ((991, 16), &VE_BAG),
    ((991, 17), &VE_CARRYING_VESSEL),
    ((991, 18), &VE_TRAY_DASHED),
    ((991, 19), &VE_TRAY_SOLID),
    ((991, 20), &VE_WATER_SURFACE),
    ((991, 21), &VE_BRANCH_FITTING),
    ((991, 22), &VE_ACCESS_POINT),
    ((991, 23), &VE_FLANGED_ACCESS_POINT),
    ((992, 1), &IN_INDICATOR),
    ((992, 2), &IN_INDICATOR_2),
    ((992, 3), &IN_DASHED_MID_LINE),
    ((992, 4), &IN_STEAM_TRACED),
    ((992, 5), &IN_LEVEL_METER),
    ((992, 6), &IN_DOUBLE),
    ((992, 7), &IN_LIGHT),
    ((992, 8), &IN_CRT),
    ((992, 9), &IN_CRT_2),
    ((992, 10), &IN_PLC),
    ((992, 11), &IN_PLC_2),
    ((992, 12), &IN_COMPUTER),
    ((992, 13), &IN_COMPUTER_2),
    ((992, 14), &IN_PRESSURE_GAUGES),
    ((992, 15), &IN_THERMOMETERS),
    ((992, 16), &IN_FLOWMETERS),
    ((992, 17), &IN_LEVEL_METERS),
    ((992, 18), &IN_INDICATOR_RECORDER),
    ((992, 19), &IN_VENTURI),
    ((992, 20), &IN_FLOWMETER),
    ((992, 21), &IN_ROTAMETER),
    ((992, 22), &IN_VORTEX_SENSOR),
    ((992, 23), &IN_PROPELLER_METER),
    ((992, 24), &IN_GENERIC_UTILITY),
    ((992, 25), &IN_CONVERTER),
    ((992, 26), &IN_OPERATOR_BOX),
    ((992, 27), &IN_AND_GATE),
    ((992, 28), &IN_OR_GATE),
    ((992, 29), &IN_NOT_GATE),
    ((992, 30), &IN_CORRECTING_ELEMENT),
    ((992, 31), &IN_DIAMOND),
    ((992, 32), &IN_SIGNAL),
    ((992, 33), &IN_DATA),
    ((992, 34), &IN_PNEUMATIC),
    ((992, 35), &IN_PNEUMATIC_2),
    ((992, 36), &IN_PNEUMATIC_BINARY),
    ((992, 37), &IN_ELECTRIC),
    ((992, 38), &IN_ELECTRIC_2),
    ((992, 39), &IN_ELECTRIC_3),
    ((992, 40), &IN_ELECTRIC_BINARY),
    ((992, 41), &IN_ELECTRIC_BINARY_2),
    ((992, 42), &IN_CAPILLARY_TUBE),
    ((992, 43), &IN_HYDRAULIC),
    ((992, 44), &IN_HYDRAULIC_2),
    ((992, 45), &IN_ELECTROMAGNETIC),
    ((992, 46), &IN_ELECTROMAGNETIC_2),
    ((992, 47), &IN_HEATED_COOLED),
    ((992, 48), &IN_HEAT_TRACE),
    ((992, 49), &IN_MECHANICAL),
    ((992, 50), &IN_MECHANICAL_2),
    ((992, 51), &IN_PID_SIGNAL),
    ((992, 52), &IN_PID_DATA),
    ((992, 53), &IN_PID_PNEUMATIC),
    ((992, 54), &IN_PID_PNEUMATIC_2),
    ((992, 55), &IN_PID_PNEUMATIC_BINARY),
    ((992, 56), &IN_PID_ELECTRIC),
    ((992, 57), &IN_PID_ELECTRIC_2),
    ((992, 58), &IN_PID_ELECTRICAL_3),
    ((992, 59), &IN_PID_ELECTRIC_BINARY),
    ((992, 60), &IN_PID_ELECTRICAL_BINARY_2),
    ((992, 61), &IN_PID_CAPILLARY_TUBE),
    ((992, 62), &IN_PID_HYDRAULIC),
    ((992, 63), &IN_PID_HYDRAULIC_2),
    ((992, 64), &IN_PID_ELECTROMAGNETIC),
    ((992, 65), &IN_PID_ELECTROMAGNETIC_2),
    ((992, 66), &IN_PID_HEATED_COOLED),
    ((992, 67), &IN_PID_HEAT_TRACE),
    ((992, 68), &IN_PID_MECHANICAL),
    ((992, 69), &IN_PID_MECHANICAL_2),
    ((993, 1), &PL_MAJOR_PIPELINE),
    ((993, 2), &PL_MAJOR_PIPELINE_R),
    ((993, 3), &PL_MAJOR_PIPELINE_L),
    ((993, 4), &PL_MINOR_PIPELINE),
    ((993, 5), &PL_MINOR_PIPELINE_R),
    ((993, 6), &PL_MINOR_PIPELINE_L),
    ((994, 1), &VF_GATE_VALVE),
    ((994, 2), &VF_WEDGE_PARALLEL),
    ((994, 3), &VF_GLOBE_VALVE),
    ((994, 4), &VF_BALL_VALVE),
    ((994, 5), &VF_PLUG_VALVE),
    ((994, 6), &VF_BUTTERFLY_VALVE),
    ((994, 7), &VF_DIAPHRAGM_VALVE),
    ((994, 8), &VF_NEEDLE_VALVE),
    ((994, 9), &VF_SCREW_DOWN_VALVE),
    ((994, 10), &VF_FLANGED_VALVE),
    ((994, 11), &VF_ANGLE_VALVE),
    ((994, 12), &VF_CHECK_VALVE),
    ((994, 13), &VF_STOP_CHECK_VALVE),
    ((994, 14), &VF_RELIEF_VALVES),
    ((994, 15), &VF_RELIEF_ANGLE),
    ((994, 16), &VF_POWERED_VALVE),
    ((994, 17), &VF_REDUCING_VALVE),
    ((994, 18), &VF_FLOAT_OPERATED),
    ((994, 19), &VF_CHARACTERIZED_PORT),
    ((994, 20), &VF_3_WAY_PLUG_VALVE),
    ((994, 21), &VF_MIXING_VALVE),
    ((994, 22), &VF_VALVE_MANIFOLD),
    ((994, 23), &VF_GENERAL_JOINT),
    ((994, 24), &VF_BUTT_WELD),
    ((994, 25), &VF_FLANGED_BOLTED),
    ((994, 26), &VF_SOLDERED_SOLVENT),
    ((994, 27), &VF_SCREWED_JOINTS),
    ((994, 28), &VF_SOCKET_WITH_SPIGOT),
    ((994, 29), &VF_SLEEVE_JOINT),
    ((994, 30), &VF_SOCKET_WELD),
    ((994, 31), &VF_SWIVEL_JOINT),
    ((994, 32), &VF_ELECTRICALLY_BONDED),
    ((994, 33), &VF_ELECTRICALLY_INSULATED),
    ((994, 34), &VF_REDUCER),
    ((994, 35), &VF_END_CAPS_1),
    ((994, 36), &VF_END_CAPS_2),
    ((994, 37), &VF_BURSTING_DISC),
    ((994, 38), &VF_FLAME_ARRESTER),
    ((994, 39), &VF_STRAINER),
    ((994, 40), &VF_Y_STRAINER),
    ((994, 41), &VF_SEPARATOR),
    ((994, 42), &VF_LIQUID_SEAL_OPEN_CLOSED),
    ((994, 43), &VF_EXHAUST_SILENCER),
    ((994, 44), &VF_DRAIN_SILENCER),
    ((994, 45), &VF_TUNDISH),
    ((994, 46), &VF_BELL_MOUTH),
    ((994, 47), &VF_EXHAUST_HEAD),
    ((994, 48), &VF_OPEN_VENT),
    ((994, 49), &VF_SYPHON_DRAIN),
    ((994, 50), &VF_HYDRANT),
    ((995, 1), &PA_INTERFACE_POINT_1),
    ((995, 2), &PA_INTERFACE_POINT_2),
    ((995, 3), &PA_OFF_SHEET_LABEL_1),
    ((995, 4), &PA_OFF_SHEET_LABEL_2),
    ((995, 5), &PA_OFF_SHEET_LABEL_3),
    ((995, 6), &PA_CALLOUT_1),
    ((995, 7), &PA_CALLOUT_2),
    ((995, 8), &PA_CALLOUT_3),
    ((995, 9), &PA_CALLOUT_4),
    ((995, 10), &PA_CALLOUT_5),
    ((995, 11), &PA_CALLOUT_6),
    ((995, 12), &PA_SLOPE),
    ((995, 13), &PA_6_PT_TEXT),
    ((995, 14), &PA_8_PT_TEXT),
    ((995, 15), &PA_10_PT_TEXT),
    ((995, 16), &PA_6_PT_TEXT_AND_LINE),
    ((995, 17), &PA_8_PT_TEXT_AND_LINE),
    ((995, 18), &PA_10_PT_TEXT_AND_LINE),
    ((995, 19), &PA_EQUIPMENT_LIST),
    ((995, 20), &PA_PIPELINE_LIST),
    ((995, 21), &PA_VALVE_LIST),
    ((995, 22), &PA_INSTRUMENT_LIST),
];

/// The search words of master `id` (each spec's M1); "" for a master of another family.
pub(in crate::stencil) fn words(id: &str) -> &'static str {
    match id {
        "me-fluid-power-valve-assembly.2-position-2-3-4-port" => {
            "position, port, directional valve, two position, envelope, spool, 2 position 2, 3, 4 port"
        }
        "me-fluid-power-valve-assembly.2-position-5-port" => "position, port, directional valve, two position, five port",
        "me-fluid-power-valve-assembly.3-position-2-3-4-port" => "position, port, directional valve, three position, centre, 3 position 2, 3, 4 port",
        "me-fluid-power-valve-assembly.3-position-5-port" => "position, 5-port, directional valve, three position, five port",
        "me-fluid-power-valve-assembly.4-position-2-3-4-port" => "position, port, directional valve, four position, 4 position 2, 3, 4 port",
        "me-fluid-power-valve-assembly.4-position-5-port" => "position, 5-port, directional valve, four position, five port",
        "me-fluid-power-valve-assembly.box" => "box, envelope, position, square",
        "me-fluid-power-valve-assembly.2-port" => "2-port, flow path, two port, passage",
        "me-fluid-power-valve-assembly.2-port-closed" => "2-port, closed, blocked, two port",
        "me-fluid-power-valve-assembly.3-port" => "3-port, flow path, three port",
        "me-fluid-power-valve-assembly.3-port-crossover" => "3-port, crossover, three port",
        "me-fluid-power-valve-assembly.4-port" => "4-port, flow path, four port, parallel",
        "me-fluid-power-valve-assembly.4-port-closed" => "4-port, closed, closed centre, blocked, four port",
        "me-fluid-power-valve-assembly.4-port-crossed" => "4-port, crossed, four port",
        "me-fluid-power-valve-assembly.4-port-tandem" => "4-port, tandem, tandem centre, four port",
        "me-fluid-power-valve-assembly.4-port-open" => "4-port, open, open centre, four port",
        "me-fluid-power-valve-assembly.4-port-semi-connected" => "4-port, semi-connected, float centre, semi connected, 4-port semi-conn",
        "me-fluid-power-valve-assembly.4-port-crossover" => "4-port, crossover, four port",
        "me-fluid-power-valve-assembly.5-port" => "5-port, five port, flow path",
        "me-fluid-power-valve-assembly.5-port-closed" => "5-port, closed, five port",
        "me-fluid-power-valve-assembly.5-port-crossover" => "5-port, crossover, five port",
        "me-fluid-power-valve-assembly.spring" => "spring, spring return, actuator",
        "me-fluid-power-valve-assembly.plunger" => "plunger, mechanical actuator",
        "me-fluid-power-valve-assembly.roller" => "roller, cam, actuator",
        "me-fluid-power-valve-assembly.manual-override" => "manual, override, manual override",
        "me-fluid-power-valve-assembly.pull-push-button" => "pull, push, button, push button, pull button, manual actuator",
        "me-fluid-power-valve-assembly.lever" => "lever, hand operated, manual actuator",
        "me-fluid-power-valve-assembly.pedal-treadle" => "pedal, treadle, foot operated, pedal/ treadle",
        "me-fluid-power-valve-assembly.electric-rotor" => "electric, rotor, electric motor, rotary actuator",
        "me-fluid-power-valve-assembly.electric-linear" => "electric, linear, solenoid, electric actuator, coil",
        "me-fluid-power-valve-assembly.pilot-operated" => "pilot-operated, pilot, pilot operated, pressure actuator, pilot- operated",
        "me-fluid-power-valve-assembly.detent" => "detent, latch",
        "me-fluid-power-valve-assembly.latch" => "latch, catch",
        "me-fluid-power-valve-assembly.over-center" => "over-center, over center, toggle, over- center",
        "me-fluid-power-valve-assembly.rod" => "rod, link, mechanical connection",
        "me-fluid-power-valve-assembly.shaft" => "shaft, rotary",
        "me-fluid-power-valve-assembly.arrow" => "arrow, flow direction",
        "me-fluid-power-valve-assembly.variable-arrow" => "variable, arrow, adjustable",
        "me-fluid-power-valve-assembly.curved-arrow" => "curved, arrow, curved arrow, rotation",
        "me-fluid-power-valve-assembly.fluid-flow" => "fluid, flow, flow direction, energy, triangle",
        "me-fluid-power-valve-assembly.fluid-energy" => "fluid, energy, energy source, pressure source",
        "me-fluid-power-valve-assembly.air-exhaust-port" => "air, exhaust, port, vent, atmosphere",
        "me-fluid-power-valve-assembly.air-bleed" => "air, bleed, air bleed, vent",
        "me-fluid-power-valve-assembly.flexible-line" => "flexible, line, hose, flexible line",
        "me-fluid-power-valve-assembly.rotary-connection" => "rotary, connection, rotary joint, swivel",
        "me-fluid-power-valve-assembly.junction-dot" => "junction, dot, tee",
        "me-fluid-power-valve-assembly.junction-crossing" => "junction, crossing, jump, junction/ crossing",
        "me-fluid-power-valve-assembly.closed-path" => "closed, path, enclosure, closed path, boundary",
        "me-fluid-power-valve-assembly.closed-path-double" => "closed, path, double, enclosure",
        "me-fluid-power-valve-assembly.electric" => "electric, signal, wire",
        "me-fluid-power-valve-assembly.restriction" => "restriction, orifice, throttle",
        "me-fluid-power-valve-assembly.temperature" => "temperature, thermal",
        "me-fluid-power-equipment.pump-motor-simple" => "pump, motor, simple, hydraulic pump",
        "me-fluid-power-equipment.pump-motor-1" => "pump, motor, variable displacement, pump/ motor 1",
        "me-fluid-power-equipment.pump-motor-2" => "pump, motor, variable displacement, pump/ motor 2",
        "me-fluid-power-equipment.air-compressor" => "air, compressor",
        "me-fluid-power-equipment.actuator-semi-rotary" => "actuator, semi-rotary, rotary actuator, semi rotary",
        "me-fluid-power-equipment.drive-unit" => "drive, unit, drive unit, power unit, motor pump",
        "me-fluid-power-equipment.single-acting" => "single-acting, cylinder, single acting, ram, single- acting",
        "me-fluid-power-equipment.double-acting" => "double-acting, cylinder, double acting, double- acting",
        "me-fluid-power-equipment.double-acting-magnetic" => "double-acting, magnetic, cylinder, magnetic piston, double-act. magnetic",
        "me-fluid-power-equipment.double-ended" => "double-ended, cylinder, double ended, through rod, double- ended",
        "me-fluid-power-equipment.telescopic" => "telescopic, cylinder",
        "me-fluid-power-equipment.actuator" => "actuator, hydro pneumatic",
        "me-fluid-power-equipment.intensifier" => "intensifier, booster",
        "me-fluid-power-equipment.actuator-intensifier" => "actuator, intensifier, actuator/ intensifier",
        "me-fluid-power-equipment.accumulator" => "accumulator, pressure storage, accumu- lator",
        "me-fluid-power-equipment.air-receiver" => "air, receiver, air receiver, tank, reservoir",
        "me-fluid-power-equipment.energy-source" => "energy, source, energy source, supply",
        "me-fluid-power-equipment.energy-source-1" => "energy, source, energy source, electric motor",
        "me-fluid-power-equipment.vented-reservoir" => "vented, reservoir, tank",
        "me-fluid-power-equipment.sealed-reservoir" => "sealed, reservoir, tank",
        "me-fluid-power-equipment.drain" => "drain, return line, tank",
        "me-fluid-power-equipment.filter" => "filter, strainer",
        "me-fluid-power-equipment.separator" => "separator, water trap, drain",
        "me-fluid-power-equipment.air-dryer-lubricator" => "air, dryer, lubricator, air treatment, air dryer / lubricator",
        "me-fluid-power-equipment.air-service-unit" => "air, service, unit, frl, service unit, air treatment",
        "me-fluid-power-equipment.heat-exchanger" => "heat, exchanger, cooler, heater, heat exchanger, temperature controller",
        "me-fluid-power-equipment.silencer" => "silencer, muffler, exhaust",
        "me-fluid-power-equipment.pressure-gauge" => "pressure, gauge, pressure gauge, manometer, indicator",
        "me-fluid-power-equipment.thermometer" => "thermometer, temperature indicator, thermo- meter",
        "me-fluid-power-equipment.flow-indicator" => "flow, indicator, flow indicator",
        "me-fluid-power-equipment.flowmeter" => "flowmeter, flow meter, flow- meter",
        "me-fluid-power-equipment.tachometer" => "tachometer, torque meter, speed, tacho- meter",
        "me-fluid-power-equipment.switch-transducer" => "switch, transducer, pressure switch, limit switch, switch/ transducer",
        "me-fluid-power-equipment.pulse-counter-1" => "pulse, counter, pulse counter",
        "me-fluid-power-equipment.pulse-counter-2" => "pulse, counter, pulse counter, reset",
        "me-fluid-power-valves.2-2-valve" => "valve, 2/2, directional valve, two way",
        "me-fluid-power-valves.3-2-valve" => "valve, 3/2, directional valve, three way",
        "me-fluid-power-valves.4-2-valve" => "valve, 4/2, directional valve, four way",
        "me-fluid-power-valves.5-2-valve" => "valve, 5/2, directional valve, five way",
        "me-fluid-power-valves.4-3-valve" => "valve, 4/3, directional valve, three position, centre",
        "me-fluid-power-valves.5-3-valve" => "valve, 5/3, directional valve, three position",
        "me-fluid-power-valves.cartridge-valve" => "cartridge, valve, cartridge valve, logic valve, poppet",
        "me-fluid-power-valves.restrictor-valve" => "restrictor, valve, throttle, needle valve",
        "me-fluid-power-valves.gate-valve" => "gate-valve, gate valve, shut off, isolating valve",
        "me-fluid-power-valves.one-way-restrictor" => "one-way, restrictor, one way restrictor, flow control, check",
        "me-fluid-power-valves.flow-control" => "flow, control, flow control, flow valve",
        "me-fluid-power-valves.flow-divider" => "flow, divider, flow divider, splitter",
        "me-fluid-power-valves.non-return" => "non-return, check valve, non return, one way valve",
        "me-fluid-power-valves.shuttle-valve" => "shuttle, valve, shuttle valve, or valve",
        "me-fluid-power-valves.quick-exhaust" => "quick, exhaust, quick exhaust",
        "me-fluid-power-valves.coupling-connected" => "coupling, connected, quick release",
        "me-fluid-power-valves.coupling-disconnected" => "coupling, disconnected, quick release, coupling (disconn.)",
        "me-fluid-power-valves.pressure-relief" => "pressure, relief, relief valve, pressure relief, safety valve",
        "me-fluid-power-valves.pressure-relief-2" => "pressure, relief, relief valve, pilot operated",
        "me-fluid-power-valves.pressure-relief-e" => "pressure, relief, e, relief valve, electric, proportional",
        "me-fluid-power-valves.pressure-reducing" => "pressure, reducing, pressure reducing, regulator",
        "me-fasteners-1.square-head" => "square, head, bolt, square head, side view",
        "me-fasteners-1.square-head-top" => "square, head, top, bolt, square head, top view",
        "me-fasteners-1.hex-head" => "hex, head, bolt, hex head, hexagon, cap screw",
        "me-fasteners-1.hex-head-top" => "hex, head, top, bolt, hex head, top view",
        "me-fasteners-1.hex-socket" => "hex, socket, socket head, cap screw, hex socket",
        "me-fasteners-1.hex-socket-top" => "hex, socket, top, socket head, top view",
        "me-fasteners-1.hex-shoulder" => "hex, shoulder, shoulder bolt, stripper bolt",
        "me-fasteners-1.shoulder-slotted" => "shoulder, slotted, shoulder screw",
        "me-fasteners-1.wing-screw" => "wing, screw, wing screw, thumb screw",
        "me-fasteners-1.wing-screw-top" => "wing, screw, top, wing screw, top view",
        "me-fasteners-1.panhead-slotted" => "panhead, slotted, pan head, machine screw",
        "me-fasteners-1.panhead-top" => "panhead, top, pan head, top view",
        "me-fasteners-1.roundhead-slotted" => "roundhead, slotted, round head, machine screw",
        "me-fasteners-1.roundhead-top" => "roundhead, top, round head, top view",
        "me-fasteners-1.countersunk-slotted" => "countersunk, slotted, flat head",
        "me-fasteners-1.countersunk-top" => "countersunk, top, top view",
        "me-fasteners-1.raised-ck-slotted" => "raised, ck, slotted, raised countersunk, oval head",
        "me-fasteners-1.raised-ck-top" => "raised, ck, top, raised countersunk, top view",
        "me-fasteners-1.fillister-slotted" => "fillister, slotted",
        "me-fasteners-1.fillister-top" => "fillister, top, top view",
        "me-fasteners-1.cheese-head-slotted" => "cheese, head, slotted, cheese head",
        "me-fasteners-1.cheese-head-top" => "cheese, head, top, cheese head, top view",
        "me-fasteners-1.panhead-type-z-cross-recess" => "panhead, type, z, cross, recess, pan head, cross recess, type z, pz",
        "me-fasteners-1.raised-ck-type-z-cross-recess" => "raised, ck, type, z, cross, recess, raised countersunk, cross recess, type z, pz",
        "me-fasteners-1.countersunk-type-z-cross-recess" => "countersunk, type, z, cross, recess, cross recess, type z, pz",
        "me-fasteners-1.type-z-cross-recess-top-1" => "type, z, cross, recess, top, cross recess, type z, top view, pz",
        "me-fasteners-1.type-z-cross-recess-top-2" => "type, z, cross, recess, top, cross recess, type z, top view, pz",
        "me-fasteners-1.square-nut" => "square, nut, square nut",
        "me-fasteners-1.square-nut-top" => "square, nut, top, square nut, top view",
        "me-fasteners-1.hex-nut" => "hex, nut, hex nut, hexagon",
        "me-fasteners-1.hex-nut-top" => "hex, nut, top, hex nut, top view",
        "me-fasteners-1.hex-jam-nut" => "hex, jam, nut, jam nut, lock nut, thin nut",
        "me-fasteners-1.hex-cap-nut" => "hex, cap, nut, cap nut, acorn nut, dome nut",
        "me-fasteners-1.wing-nut-1" => "wing, nut, wing nut, butterfly nut",
        "me-fasteners-1.wing-nut-2" => "wing, nut, wing nut, butterfly nut",
        "me-fasteners-1.wing-nut-top" => "wing, nut, top, wing nut, top view",
        "me-fasteners-2.square-head-set" => "square, head, set, set screw, square head, grub screw",
        "me-fasteners-2.square-set-top" => "square, set, top, set screw, top view",
        "me-fasteners-2.slotted-head-set" => "slotted, head, set, set screw, grub screw, headless",
        "me-fasteners-2.slotted-set-top" => "slotted, set, top, set screw, top view",
        "me-fasteners-2.hex-head-set" => "hex, head, set, set screw, hex head",
        "me-fasteners-2.hex-set-top" => "hex, set, top, set screw, top view",
        "me-fasteners-2.hex-bevel-head-set" => "hex-bevel, head, set, set screw, hex bevel",
        "me-fasteners-2.hex-bevel-set-top" => "hex-bevel, set, top, set screw, top view",
        "me-fasteners-2.fluted-head-set" => "fluted, head, set, set screw, spline socket",
        "me-fasteners-2.fluted-set-top" => "fluted, set, top, set screw, top view",
        "me-fasteners-2.round-head-rivet" => "round, head, rivet, round head, snap head",
        "me-fasteners-2.thin-round-head-rivet" => "thin, round, head, rivet, thin head",
        "me-fasteners-2.truss-head-rivet" => "truss, head, rivet, truss head",
        "me-fasteners-2.pan-head-rivet" => "pan, head, rivet, pan head",
        "me-fasteners-2.collar-head-rivet" => "collar, head, rivet, collar head",
        "me-fasteners-2.flat-head-rivet" => "flat, head, rivet, flat head",
        "me-fasteners-2.countersunk-rivet-1" => "countersunk, rivet",
        "me-fasteners-2.countersunk-rivet-2" => "countersunk, rivet, raised",
        "me-fasteners-2.washer" => "washer, plain washer, flat washer",
        "me-fasteners-2.washer-top" => "washer, top, top view",
        "me-fasteners-2.washer-chamfer" => "washer, chamfer, chamfered",
        "me-fasteners-2.washer-top-chamfer" => "washer, top, chamfer, chamfered, top view",
        "me-fasteners-2.spring-lock-washer" => "spring, lock, washer, lock washer, spring washer, split washer",
        "me-fasteners-2.spring-lock-washer-top" => "spring, lock, washer, top, lock washer, top view",
        "me-fasteners-2.taper-pin" => "taper, pin, taper pin, dowel",
        "me-fasteners-2.stud" => "stud, threaded rod",
        "me-fasteners-2.ball-plunger" => "ball, plunger, ball plunger, spring plunger, detent",
        "me-springs-bearings.general" => "general, bearing, rolling bearing",
        "me-springs-bearings.deep-groove" => "deep, groove, ball bearing, deep groove",
        "me-springs-bearings.angular-contact" => "angular, contact, ball bearing, angular contact",
        "me-springs-bearings.angular-cont-dbl" => "angular, cont, dbl, ball bearing, double row, angular contact",
        "me-springs-bearings.self-aligning-double" => "self, aligning, double, self aligning, ball bearing, double row",
        "me-springs-bearings.thrust" => "thrust, thrust bearing, axial",
        "me-springs-bearings.cylindrical-roller" => "cylindrical, roller, roller bearing",
        "me-springs-bearings.cylindrical-roller-dbl" => "cylindrical, roller, dbl, roller bearing, double row",
        "me-springs-bearings.taper-roller" => "taper, roller, taper roller, tapered roller bearing",
        "me-springs-bearings.needle-roller" => "needle, roller, needle bearing, needle roller",
        "me-springs-bearings.spherical-roller-dbl" => "spherical, roller, dbl, spherical roller, double row",
        "me-springs-bearings.helical-spring" => "helical, spring, coil spring, compression",
        "me-springs-bearings.spring-hook" => "spring, hook, spring hook, extension spring end",
        "me-springs-bearings.gear" => "gear, spur gear, cog",
        "me-springs-bearings.tapered-shaft" => "tapered, shaft, taper",
        "me-springs-bearings.tapered-key" => "tapered, key, taper key, gib head key",
        "me-springs-bearings.round-key" => "round, key, feather key, round end",
        "me-springs-bearings.keyway" => "keyway, key seat",
        "me-springs-bearings.countersunk-hole" => "countersunk, hole, countersink, countersunk hole",
        "me-springs-bearings.threaded-hole-1" => "threaded, hole, tapped hole, threaded hole, plan view",
        "me-springs-bearings.threaded-hole-2" => "threaded, hole, tapped hole, threaded hole, section",
        "me-springs-bearings.through-hole" => "through, hole, through hole, clearance hole",
        "me-springs-bearings.chamfer" => "chamfer, bevel, edge break",
        "me-springs-bearings.undercut" => "undercut, relief groove",
        "me-springs-bearings.centering-bore" => "centering, bore, centre hole, center drill, centering bore",
        "me-springs-bearings.cutaway" => "cutaway, break line, section break",
        "me-springs-bearings.spindle-end" => "spindle, end, shaft end",
        "me-welding-symbols.arrow" => "arrow, welding symbol, reference line, tail",
        "me-welding-symbols.arrow-with-bend" => "arrow, bend, welding symbol",
        "me-welding-symbols.additional-arrow" => "additional, arrow, multiple arrows, leader",
        "me-welding-symbols.text-block" => "text, block, dimension, note",
        "me-welding-symbols.fillet" => "fillet, fillet weld",
        "me-welding-symbols.square-groove" => "square, groove, square groove, square butt, groove weld",
        "me-welding-symbols.v-groove" => "v-groove, v groove, single v, butt weld",
        "me-welding-symbols.bevel-groove" => "bevel, groove, bevel groove, single bevel",
        "me-welding-symbols.u-groove" => "u-groove, u groove, single u",
        "me-welding-symbols.j-groove" => "j-groove, j groove, single j",
        "me-welding-symbols.flare-v-groove" => "flare, v, groove, flare v, flare groove",
        "me-welding-symbols.flare-bevel-groove" => "flare, bevel, groove, flare bevel, flare groove",
        "me-welding-symbols.scarf" => "scarf, braze, scarf joint",
        "me-welding-symbols.spot" => "spot, spot weld, resistance spot",
        "me-welding-symbols.resistance-seam" => "resistance, seam, seam weld, resistance seam",
        "me-welding-symbols.slot-plug" => "slot, plug, plug weld, slot weld",
        "me-welding-symbols.stud" => "stud, stud weld",
        "me-welding-symbols.surfacing" => "surfacing, cladding, build up",
        "me-welding-symbols.flange-edge" => "flange, edge, edge flange",
        "me-welding-symbols.flange-corner" => "flange, corner, corner flange",
        "me-welding-symbols.backing" => "backing, backing weld, back weld",
        "me-welding-symbols.backing-spacer" => "backing, spacer, backing strip, backing/ spacer",
        "me-welding-symbols.melt-thru" => "melt, thru, melt through, penetration, root reinforcement",
        "me-welding-symbols.insert" => "insert, consumable insert",
        "me-welding-symbols.contours" => "contours, contour, flush, convex, concave, finish",
        "me-welding-symbols.contours-angled" => "contours, angled, contour, fillet face",
        "me-welding-symbols.field-weld" => "field, weld, field weld, site weld, flag",
        "me-gdt.datum-symbol" => "datum, symbol, datum feature, letter",
        "me-gdt.datum-old" => "datum, old, old form",
        "me-gdt.datum-new" => "datum, new, new form, triangle",
        "me-gdt.datum-targets" => "datum, targets, datum target, target point, target area",
        "me-gdt.simple-frame" => "simple, frame, feature control frame, fcf, tolerance frame",
        "me-gdt.basic-frame" => "basic, frame, feature control frame, tolerance frame",
        "me-gdt.1-datum-frame" => "datum, frame, feature control frame, datum reference",
        "me-gdt.2-datum-frame" => "datum, frame, feature control frame, datum reference",
        "me-gdt.3-datum-frame" => "datum, frame, feature control frame, datum reference frame",
        "me-gdt.straightness" => "straightness, form tolerance",
        "me-gdt.flatness" => "flatness, form tolerance",
        "me-gdt.circularity" => "circularity, roundness",
        "me-gdt.cylindricity" => "cylindricity, form tolerance",
        "me-gdt.line-profile" => "line, profile, profile of a line",
        "me-gdt.surface-profile" => "surface, profile, profile of a surface",
        "me-gdt.parallelism" => "parallelism, orientation",
        "me-gdt.perpendicularity" => "perpendicularity, squareness, orientation",
        "me-gdt.angularity" => "angularity, orientation",
        "me-gdt.position" => "position, true position, location",
        "me-gdt.concentricity" => "concentricity, coaxiality",
        "me-gdt.symmetry" => "symmetry",
        "me-gdt.circular-runout" => "circular, runout, circular runout",
        "me-gdt.total-runout" => "total, runout, total runout",
        "me-gdt.material-condition" => "material, condition, mmc, lmc, material condition, modifier",
        "me-gdt.statistical-tolerance" => "statistical, tolerance, statistical tolerance, st",
        "me-gdt.diameter" => "diameter, dia",
        "me-gdt.arc-length" => "arc, length, arc length",
        "me-gdt.counterbore-spotface" => "counterbore, spotface, counterbore/ spotface",
        "me-gdt.countersink" => "countersink",
        "me-gdt.depth" => "depth, deep",
        "me-gdt.slope" => "slope, gradient",
        "me-gdt.conical-taper" => "conical, taper, conical taper",
        "me-gdt.surface-finish" => "surface, finish, surface finish, surface texture, roughness",
        "me-gdt.callout" => "callout, leader, note",
        "me-gdt.box-callout" => "box, callout, leader, note",
        "me-gdt.all-around-callout" => "all, around, callout, all around, profile",
        "me-gdt.text-block" => "text, block, note",
        "pe-equipment-general.breaker" => "breaker, size reduction, lump breaker",
        "pe-equipment-general.crusher" => "crusher, size reduction",
        "pe-equipment-general.roll-crusher" => "roll, crusher, roll crusher, roller mill",
        "pe-equipment-general.hammer-crusher" => "hammer, crusher, hammer crusher, hammer mill",
        "pe-equipment-general.various-crushers-1" => "various, crushers, crusher, jaw, cone, impact",
        "pe-equipment-general.various-crushers-2" => "various, crushers, crusher, jaw, cone",
        "pe-equipment-general.ball-mill" => "ball, mill, ball mill, grinding",
        "pe-equipment-general.various-mills" => "various, mills, mill, grinding, jet mill",
        "pe-equipment-general.mixer" => "mixer, agitator, stirrer",
        "pe-equipment-general.various-mixers" => "various, mixers, mixer, rotary mixer, fluidized",
        "pe-equipment-general.kneader" => "kneader, dough mixer",
        "pe-equipment-general.various-kneaders" => "various, kneaders, kneader",
        "pe-equipment-general.blender" => "blender, mixing",
        "pe-equipment-general.double-blender" => "double, blender",
        "pe-equipment-general.fluid-separators" => "fluid, separators, separator, gas liquid, solids separation",
        "pe-equipment-general.cyclone-1" => "cyclone, separator, dust",
        "pe-equipment-general.cyclone-2" => "cyclone, separator",
        "pe-equipment-general.centrifuge-1" => "centrifuge, separator, dehydrator",
        "pe-equipment-general.centrifuge-2" => "centrifuge",
        "pe-equipment-general.filter-1" => "filter, filtration",
        "pe-equipment-general.filter-2" => "filter",
        "pe-equipment-general.rotary-filter" => "rotary, filter, rotary filter, drum filter, vacuum filter",
        "pe-equipment-general.screen" => "screen, sieve, classifier",
        "pe-equipment-general.electromagnet" => "electromagnet, magnetic separator",
        "pe-equipment-general.briquetting-machine" => "briquetting, machine, compaction, press",
        "pe-equipment-general.prill-tower" => "prill, tower, prill tower, prilling",
        "pe-equipment-general.dryer" => "dryer, drier, rotary dryer",
        "pe-equipment-general.conveyor" => "conveyor, belt conveyor",
        "pe-equipment-general.conveyor-wheel" => "conveyor, wheel, pulley, conveyor wheel",
        "pe-equipment-general.boom-loader" => "boom, loader, stacker",
        "pe-equipment-general.scraper-conveyor" => "scraper, conveyor, scraper conveyor, drag conveyor",
        "pe-equipment-general.screw-conveyor" => "screw, conveyor, screw conveyor, auger",
        "pe-equipment-general.elevator-1" => "elevator, bucket elevator",
        "pe-equipment-general.elevator-2" => "elevator, bucket elevator",
        "pe-equipment-general.skip-hoist" => "skip, hoist, skip hoist, inclined hoist",
        "pe-equipment-general.overhead-conveyor" => "overhead, conveyor, overhead conveyor, monorail",
        "pe-equipment-general.hoists" => "hoists, hoist, crane, hook, grab",
        "pe-equipment-general.electric-motor" => "electric, motor, electric motor, drive",
        "pe-equipment-general.tank-truck" => "tank, truck, tank truck, road tanker, transport",
        "pe-equipment-general.tank-car" => "tank, car, tank car, rail tanker, transport",
        "pe-heat-exchangers.heat-exchanger-1" => "heat, exchanger, heat exchanger, heat exchanger1",
        "pe-heat-exchangers.heat-exchanger-2" => "heat, exchanger, heat exchanger, heat exchanger2",
        "pe-heat-exchangers.shell-and-tube" => "shell, tube, shell and tube, exchanger, tube bundle",
        "pe-heat-exchangers.tube-bundle-1" => "tube, bundle, tube bundle",
        "pe-heat-exchangers.tube-bundle-2" => "tube, bundle, tube bundle, u tube, floating head",
        "pe-heat-exchangers.double-pipe-type" => "double, pipe, type, double pipe, hairpin exchanger",
        "pe-heat-exchangers.plate-type" => "plate, type, plate exchanger, plate heat exchanger",
        "pe-heat-exchangers.finned-tube" => "finned, tube, finned tube, fin fan",
        "pe-heat-exchangers.kettle-reboiler" => "kettle, reboiler",
        "pe-heat-exchangers.condenser" => "condenser",
        "pe-heat-exchangers.evaporative-condenser" => "evaporative, condenser, evaporative condenser",
        "pe-heat-exchangers.condenser-air-cooled" => "condenser, air, cooled, air cooled condenser, fin fan",
        "pe-heat-exchangers.air-blown-cooler" => "air-blown, cooler, air cooler, fin fan, air blown",
        "pe-heat-exchangers.chilling-evaporator" => "chilling, evaporator, chiller",
        "pe-heat-exchangers.air-cooling-evaporator" => "air, cooling, evaporator, air cooler",
        "pe-heat-exchangers.refrigerators" => "refrigerators, refrigerator, refrigeration, chiller, refriger- ators",
        "pe-heat-exchangers.oil-separator" => "oil, separator, oil separator",
        "pe-heat-exchangers.boiler" => "boiler, steam generator",
        "pe-heat-exchangers.fired-heater" => "fired, heater, furnace, fired heater, process heater",
        "pe-heat-exchangers.oil-burner" => "oil, burner, oil burner",
        "pe-heat-exchangers.automatic-stoker" => "automatic, stoker, coal feeder",
        "pe-heat-exchangers.cooling-tower-1" => "cooling, tower, cooling tower",
        "pe-heat-exchangers.cooling-tower-2" => "cooling, tower, cooling tower, mechanical draft",
        "pe-heat-exchangers.cooling-tower" => "cooling, tower, cooling tower",
        "pe-heat-exchangers.extractor-hood" => "extractor, hood, fume hood",
        "pe-heat-exchangers.autoclave" => "autoclave, reactor, agitated vessel",
        "pe-heat-exchangers.fan-blades" => "fan, blades, propeller",
        "pe-heat-exchangers.triple-fan-blades" => "triple, fan, blades, fans, fin fan",
        "pe-pumps.centrifugal-pump" => "centrifugal, pump, centrifugal pump",
        "pe-pumps.in-line-pump" => "in-line, pump, inline pump",
        "pe-pumps.positive-displacement" => "positive, displacement, pump, positive displacement",
        "pe-pumps.rotary-pump-1" => "rotary, pump, rotary pump, vane pump",
        "pe-pumps.rotary-pump-2" => "rotary, pump, rotary pump, gear pump",
        "pe-pumps.reciprocating-pump-2" => "reciprocating, pump, reciprocating pump, piston pump",
        "pe-pumps.reciprocating-pump-compressor" => "reciprocating, pump, compressor, piston pump, piston compressor, reciprocating pump/compr",
        "pe-pumps.proportioning-pump" => "proportioning, pump, metering pump, dosing pump",
        "pe-pumps.selectable-pump-1" => "selectable, pump, vacuum pump, liquid ring",
        "pe-pumps.selectable-pump-2" => "selectable, pump, gear pump, screw pump",
        "pe-pumps.selectable-pump-3" => "selectable, pump",
        "pe-pumps.selectable-compressor-1" => "selectable, compressor, selectable compressor1",
        "pe-pumps.selectable-compressor-2" => "selectable, compressor, selectable compressor2",
        "pe-pumps.selectable-compressor-3" => "selectable, compressor, selectable compressor3",
        "pe-pumps.rotary-compressor" => "rotary, compressor, rotary compressor",
        "pe-pumps.compressor-turbine" => "compressor, turbine, expander, compressor / turbine",
        "pe-pumps.motor-driven-turbine" => "motor, driven, turbine, motor driven",
        "pe-pumps.selectable-fan-1" => "selectable, fan, blower",
        "pe-pumps.selectable-fan-2" => "selectable, fan, blower",
        "pe-pumps.centrifugal-fan" => "centrifugal, fan, centrifugal fan, radial fan",
        "pe-pumps.axial-flow-fan-1" => "axial, flow, fan, axial fan, supply fan, exhaust fan",
        "pe-pumps.axial-flow-fan-2" => "axial, flow, fan, axial fan",
        "pe-pumps.fan-blades" => "fan, blades",
        "pe-pumps.triple-fan-blades" => "triple, fan, blades, fans",
        "pe-pumps.ejector-injector" => "ejector, injector, jet pump, eductor, ejector / injector",
        "pe-pumps.spray" => "spray, nozzle, shower",
        "pe-vessels.vessel" => "vessel, drum, pressure vessel",
        "pe-vessels.column" => "column, tower, distillation",
        "pe-vessels.tray-column" => "tray, column, tray column, plate column, distillation",
        "pe-vessels.fluid-contacting" => "fluid, contacting, packed column, absorber, scrubber",
        "pe-vessels.reaction-vessel" => "reaction, vessel, reactor, reaction vessel",
        "pe-vessels.autoclave" => "autoclave, reactor, agitated vessel",
        "pe-vessels.tank" => "tank, storage tank",
        "pe-vessels.open-tank" => "open, tank, open tank, basin, pit",
        "pe-vessels.closed-tank" => "closed, tank, closed tank, storage tank",
        "pe-vessels.covered-tank" => "covered, tank, floating roof tank, covered tank",
        "pe-vessels.clarifier" => "clarifier, thickener, settler",
        "pe-vessels.gas-holder" => "gas, holder, gas holder, gasometer",
        "pe-vessels.storage-sphere" => "storage, sphere, spherical tank",
        "pe-vessels.barrel" => "barrel, drum",
        "pe-vessels.gas-cylinder" => "gas, cylinder, gas cylinder, bottle",
        "pe-vessels.bag" => "bag, sack",
        "pe-vessels.carrying-vessel" => "carrying, vessel, container, hopper, cart",
        "pe-vessels.tray-dashed" => "tray, dashed, plate, internal",
        "pe-vessels.tray-solid" => "tray, solid, plate, internal",
        "pe-vessels.water-surface" => "water, surface, liquid level, water level",
        "pe-vessels.branch-fitting" => "branch, fitting, nozzle, connection",
        "pe-vessels.access-point" => "access, point, manhole, manway",
        "pe-vessels.flanged-access-point" => "flanged, access, point, manhole, flanged manway",
        "pe-instruments.indicator" => "indicator, instrument, bubble, balloon",
        "pe-instruments.indicator-2" => "indicator, instrument, bubble, panel mounted",
        "pe-instruments.dashed-mid-line" => "dashed, mid-line, instrument, bubble, behind panel, auxiliary",
        "pe-instruments.steam-traced" => "steam, traced, instrument, steam traced, heat traced",
        "pe-instruments.level-meter" => "level, meter, level gauge, instrument",
        "pe-instruments.double" => "double, double bubble, two instruments",
        "pe-instruments.light" => "light, pilot light, lamp",
        "pe-instruments.crt" => "crt, shared display, dcs, screen",
        "pe-instruments.crt-2" => "crt, shared display, dcs",
        "pe-instruments.plc" => "plc, programmable logic, control",
        "pe-instruments.plc-2" => "plc",
        "pe-instruments.computer" => "computer, computing function",
        "pe-instruments.computer-2" => "computer",
        "pe-instruments.pressure-gauges" => "pressure, gauges, pressure gauge, manometer",
        "pe-instruments.thermometers" => "thermometers, thermometer, temperature",
        "pe-instruments.flowmeters" => "flowmeters, flowmeter, flow element",
        "pe-instruments.level-meters" => "level, meters, level meter, level transmitter",
        "pe-instruments.indicator-recorder" => "indicator, recorder, chart, indicator/ recorder",
        "pe-instruments.venturi" => "venturi, flow element",
        "pe-instruments.flowmeter" => "flowmeter",
        "pe-instruments.rotameter" => "rotameter, variable area",
        "pe-instruments.vortex-sensor" => "vortex, sensor, flow sensor",
        "pe-instruments.propeller-meter" => "propeller, meter, turbine meter, propeller meter",
        "pe-instruments.generic-utility" => "generic, utility, connection",
        "pe-instruments.converter" => "converter, transducer, signal converter",
        "pe-instruments.operator-box" => "operator, box, function box",
        "pe-instruments.and-gate" => "gate, and, logic, interlock",
        "pe-instruments.or-gate" => "gate, or, logic, interlock",
        "pe-instruments.not-gate" => "not, gate, inverter, logic",
        "pe-instruments.correcting-element" => "correcting, element, correcting element, final element",
        "pe-instruments.diamond" => "diamond, interlock, logic",
        "pe-instruments.signal" => "signal, signal line, instrument line",
        "pe-instruments.data" => "data, data link, software link, signal",
        "pe-instruments.pneumatic" => "pneumatic, pneumatic signal, air signal",
        "pe-instruments.pneumatic-2" => "pneumatic, pneumatic signal",
        "pe-instruments.pneumatic-binary" => "pneumatic, binary, pneumatic binary, on off",
        "pe-instruments.electric" => "electric, electric signal, electronic signal",
        "pe-instruments.electric-2" => "electric, electric signal",
        "pe-instruments.electric-3" => "electric, electric signal",
        "pe-instruments.electric-binary" => "electric, binary, electric binary, on off",
        "pe-instruments.electric-binary-2" => "electric, binary, electric binary",
        "pe-instruments.capillary-tube" => "capillary, tube, filled system",
        "pe-instruments.hydraulic" => "hydraulic, hydraulic signal",
        "pe-instruments.hydraulic-2" => "hydraulic, hydraulic signal",
        "pe-instruments.electromagnetic" => "electromagnetic, sonic, radio signal, electro- magnetic",
        "pe-instruments.electromagnetic-2" => "electromagnetic, sonic, electro- magnetic 2",
        "pe-instruments.heated-cooled" => "heated, cooled, jacketed, heated / cooled",
        "pe-instruments.heat-trace" => "heat, trace, heat trace, tracing",
        "pe-instruments.mechanical" => "mechanical, mechanical link",
        "pe-instruments.mechanical-2" => "mechanical, mechanical link",
        "pe-instruments.pid-signal" => "pid, signal, line pattern",
        "pe-instruments.pid-data" => "pid, data, line pattern",
        "pe-instruments.pid-pneumatic" => "pid, pneumatic, line pattern",
        "pe-instruments.pid-pneumatic-2" => "pid, pneumatic, line pattern, pneumatic 2",
        "pe-instruments.pid-pneumatic-binary" => "pid, pneumatic, binary, line pattern, pneumatic binary",
        "pe-instruments.pid-electric" => "pid, electric, line pattern",
        "pe-instruments.pid-electric-2" => "pid, electric, line pattern, electric 2",
        "pe-instruments.pid-electrical-3" => "pid, electrical, line pattern, electric 3",
        "pe-instruments.pid-electric-binary" => "pid, electric, binary, line pattern, electric binary",
        "pe-instruments.pid-electrical-binary-2" => "pid, electrical, binary, line pattern, electric binary 2",
        "pe-instruments.pid-capillary-tube" => "pid, capillary, tube, line pattern, capillary tube",
        "pe-instruments.pid-hydraulic" => "pid, hydraulic, line pattern",
        "pe-instruments.pid-hydraulic-2" => "pid, hydraulic, line pattern, hydraulic 2",
        "pe-instruments.pid-electromagnetic" => "pid, electromagnetic, line pattern, electro- magnetic, pid electro- magnetic",
        "pe-instruments.pid-electromagnetic-2" => "pid, electromagnetic, line pattern, electro- magnetic 2, pid electro- magnetic2",
        "pe-instruments.pid-heated-cooled" => "pid, heated, cooled, line pattern, heated / cooled, pid heated / cooled",
        "pe-instruments.pid-heat-trace" => "pid, heat, trace, line pattern, heat trace",
        "pe-instruments.pid-mechanical" => "pid, mechanical, line pattern",
        "pe-instruments.pid-mechanical-2" => "pid, mechanical, line pattern, mechanical 2",
        "pe-pipelines.major-pipeline" => "major, pipeline, process line, main line, pipe",
        "pe-pipelines.major-pipeline-r" => "major, pipeline, r, process line, flow arrow, major pipeliner",
        "pe-pipelines.major-pipeline-l" => "major, pipeline, l, process line, flow arrow, major pipelinel",
        "pe-pipelines.minor-pipeline" => "minor, pipeline, minor line, utility line",
        "pe-pipelines.minor-pipeline-r" => "minor, pipeline, r, minor line, flow arrow, minor pipeliner",
        "pe-pipelines.minor-pipeline-l" => "minor, pipeline, l, minor line, flow arrow, minor pipelinel",
        "pe-valves-fittings.gate-valve" => "gate, valve, gate valve, isolation valve",
        "pe-valves-fittings.wedge-parallel" => "wedge, parallel, wedge gate, parallel slide, wedge / parallel",
        "pe-valves-fittings.globe-valve" => "globe, valve, globe valve, throttling",
        "pe-valves-fittings.ball-valve" => "ball, valve, ball valve, quarter turn",
        "pe-valves-fittings.plug-valve" => "plug, valve, plug valve, cock",
        "pe-valves-fittings.butterfly-valve" => "butterfly, valve, butterfly valve, damper",
        "pe-valves-fittings.diaphragm-valve" => "diaphragm, valve, diaphragm valve",
        "pe-valves-fittings.needle-valve" => "needle, valve, needle valve, metering",
        "pe-valves-fittings.screw-down-valve" => "screw-down, valve, screw down valve, lockshield",
        "pe-valves-fittings.flanged-valve" => "flanged, valve, flanged valve",
        "pe-valves-fittings.angle-valve" => "angle, valve, angle valve",
        "pe-valves-fittings.check-valve" => "check, valve, check valve, non return",
        "pe-valves-fittings.stop-check-valve" => "stop, check, valve, stop check, screw down non return",
        "pe-valves-fittings.relief-valves" => "relief, valves, relief valve, safety valve, psv, prv",
        "pe-valves-fittings.relief-angle" => "relief, angle, relief valve, vacuum breaker",
        "pe-valves-fittings.powered-valve" => "powered, valve, control valve, actuated valve, motor operated",
        "pe-valves-fittings.reducing-valve" => "reducing, valve, reducing valve, regulator, prv",
        "pe-valves-fittings.float-operated" => "float, operated, float valve, ball cock",
        "pe-valves-fittings.characterized-port" => "characterized, port, characterized port, v port, character. port",
        "pe-valves-fittings.3-way-plug-valve" => "3-way, plug, valve, three way valve, plug valve, diverter",
        "pe-valves-fittings.mixing-valve" => "mixing, valve, mixing valve, three way",
        "pe-valves-fittings.valve-manifold" => "valve, manifold, valve manifold",
        "pe-valves-fittings.general-joint" => "general, joint, connection",
        "pe-valves-fittings.butt-weld" => "butt, weld, butt weld, welded joint",
        "pe-valves-fittings.flanged-bolted" => "flanged, bolted, flange, flanged joint, flanged/ bolted",
        "pe-valves-fittings.soldered-solvent" => "soldered, solvent, solvent weld, soldered/ solvent",
        "pe-valves-fittings.screwed-joints" => "screwed, joints, threaded joint",
        "pe-valves-fittings.socket-with-spigot" => "socket, spigot, socket and spigot, bell and spigot, socket w/ spigot",
        "pe-valves-fittings.sleeve-joint" => "sleeve, joint, coupling",
        "pe-valves-fittings.socket-weld" => "socket, weld, socket weld",
        "pe-valves-fittings.swivel-joint" => "swivel, joint, rotary joint",
        "pe-valves-fittings.electrically-bonded" => "electrically, bonded, earthing, bonding",
        "pe-valves-fittings.electrically-insulated" => "electrically, insulated, insulating joint, dielectric",
        "pe-valves-fittings.reducer" => "reducer, swage, concentric",
        "pe-valves-fittings.end-caps-1" => "end, caps, end cap, cap, blind",
        "pe-valves-fittings.end-caps-2" => "end, caps, end cap, blind flange, plug",
        "pe-valves-fittings.bursting-disc" => "bursting, disc, rupture disc, bursting disc",
        "pe-valves-fittings.flame-arrester" => "flame, arrester, flame arrester, arrestor",
        "pe-valves-fittings.strainer" => "strainer, filter",
        "pe-valves-fittings.y-strainer" => "y, strainer, y strainer, wye strainer",
        "pe-valves-fittings.separator" => "separator, trap",
        "pe-valves-fittings.liquid-seal-open-closed" => "liquid, seal, open, closed, liquid seal, water seal, trap",
        "pe-valves-fittings.exhaust-silencer" => "exhaust, silencer, muffler",
        "pe-valves-fittings.drain-silencer" => "drain, silencer",
        "pe-valves-fittings.tundish" => "tundish, funnel, drain",
        "pe-valves-fittings.bell-mouth" => "bell, mouth, bell mouth, inlet",
        "pe-valves-fittings.exhaust-head" => "exhaust, head, exhaust head, vent cap",
        "pe-valves-fittings.open-vent" => "open, vent, open vent, gooseneck",
        "pe-valves-fittings.syphon-drain" => "syphon, drain, siphon",
        "pe-valves-fittings.hydrant" => "hydrant, fire hydrant",
        "pe-annotations.interface-point-1" => "interface, point, interface point, tie in, battery limit",
        "pe-annotations.interface-point-2" => "interface, point, interface point, tie in",
        "pe-annotations.off-sheet-label-1" => "off-sheet, label, off sheet, off page, continuation, connector",
        "pe-annotations.off-sheet-label-2" => "off-sheet, label, off sheet, off page, continuation",
        "pe-annotations.off-sheet-label-3" => "off-sheet, label, off sheet, off page",
        "pe-annotations.callout-1" => "callout, note, leader",
        "pe-annotations.callout-2" => "callout, note, box",
        "pe-annotations.callout-3" => "callout, note",
        "pe-annotations.callout-4" => "callout, note",
        "pe-annotations.callout-5" => "callout, note",
        "pe-annotations.callout-6" => "callout, note",
        "pe-annotations.slope" => "slope, fall, gradient",
        "pe-annotations.6-pt-text" => "pt, text, label, 6 pt, 6pt. text",
        "pe-annotations.8-pt-text" => "pt, text, label, 8 pt, 8pt. text",
        "pe-annotations.10-pt-text" => "10, pt, text, label, 10 pt, 10pt. text",
        "pe-annotations.6-pt-text-and-line" => "pt, text, line, label, 6pt. text & line",
        "pe-annotations.8-pt-text-and-line" => "pt, text, line, label, 8pt. text & line",
        "pe-annotations.10-pt-text-and-line" => "10, pt, text, line, label, 10pt. text & line",
        "pe-annotations.equipment-list" => "equipment, list, report, equipment list, schedule",
        "pe-annotations.pipeline-list" => "pipeline, list, report, pipeline list, line list",
        "pe-annotations.valve-list" => "valve, list, report, valve list",
        "pe-annotations.instrument-list" => "instrument, list, report, instrument list, index",
        _ => "",
    }
}

/// The tips of master `id`'s control handles, in the order of its `Control` rows (each spec's M8).
pub(in crate::stencil) fn tips(id: &str) -> &'static [&'static str] {
    match id {
        "me-fluid-power-valve-assembly.2-position-2-3-4-port" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valve-assembly.2-position-5-port" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valve-assembly.3-position-2-3-4-port" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valve-assembly.3-position-5-port" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valve-assembly.4-position-2-3-4-port" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valve-assembly.4-position-5-port" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valve-assembly.box" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.2-port" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.2-port-closed" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.3-port" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.3-port-crossover" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.4-port" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.4-port-closed" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.4-port-crossed" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.4-port-tandem" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.4-port-open" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.4-port-semi-connected" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.4-port-crossover" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.5-port" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.5-port-closed" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.5-port-crossover" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.spring" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.plunger" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.roller" => &["Reposition Roller", "Reposition Text"],
        "me-fluid-power-valve-assembly.manual-override" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.pull-push-button" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.lever" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.pedal-treadle" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.electric-rotor" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.electric-linear" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.pilot-operated" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.detent" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.latch" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.over-center" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.rod" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.shaft" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.arrow" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.variable-arrow" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.curved-arrow" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.fluid-flow" => &["Connect To Shape", "Connect To Shape", "Reposition Text"],
        "me-fluid-power-valve-assembly.fluid-energy" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.air-exhaust-port" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.air-bleed" => &["Slide Air Bleed", "Reposition Text"],
        "me-fluid-power-valve-assembly.flexible-line" => &["Slide Flexible Line", "Reposition Text"],
        "me-fluid-power-valve-assembly.rotary-connection" => &["Slide Rotary Connection", "Reposition Text"],
        "me-fluid-power-valve-assembly.junction-dot" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.junction-crossing" => &["Connect To Shape", "Connect To Shape", "Reposition Text"],
        "me-fluid-power-valve-assembly.closed-path" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.closed-path-double" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.electric" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.restriction" => &["Reposition Text"],
        "me-fluid-power-valve-assembly.temperature" => &["Reposition Text"],
        "me-fluid-power-equipment.pump-motor-simple" => &["Slide Pump/Motor", "Reposition Text"],
        "me-fluid-power-equipment.pump-motor-1" => &["Slide Pump/Motor 1", "Reposition Text"],
        "me-fluid-power-equipment.pump-motor-2" => &["Slide Pump/Motor 2", "Reposition Text"],
        "me-fluid-power-equipment.air-compressor" => &["Reposition Text"],
        "me-fluid-power-equipment.actuator-semi-rotary" => &["Slide Actuator", "Reposition Text"],
        "me-fluid-power-equipment.drive-unit" => &["Reposition Text"],
        "me-fluid-power-equipment.single-acting" => &["Slide Piston", "Connect To Shape", "Connect To Shape", "Reposition Text"],
        "me-fluid-power-equipment.double-acting" => &["Slide Piston", "Connect To Shape", "Connect To Shape", "Reposition Text"],
        "me-fluid-power-equipment.double-acting-magnetic" => &["Slide Piston", "Connect To Shape", "Connect To Shape", "Reposition Text"],
        "me-fluid-power-equipment.double-ended" => &["Slide Piston", "Connect To Shape", "Connect To Shape", "Reposition Text"],
        "me-fluid-power-equipment.telescopic" => &["Slide Piston", "Connect To Shape", "Connect To Shape", "Connect To Shape", "Reposition Text"],
        "me-fluid-power-equipment.actuator" => &["Connect To Shape", "Connect To Shape", "Reposition Text"],
        "me-fluid-power-equipment.intensifier" => &["Connect To Shape", "Connect To Shape", "Reposition Text"],
        "me-fluid-power-equipment.actuator-intensifier" => {
            &["Connect To Shape", "Connect To Shape", "Connect To Shape", "Connect To Shape", "Reposition Text"]
        }
        "me-fluid-power-equipment.accumulator" => &["Reposition Text"],
        "me-fluid-power-equipment.air-receiver" => &["Slide Air Receiver", "Reposition Text"],
        "me-fluid-power-equipment.energy-source" => &["Reposition Text"],
        "me-fluid-power-equipment.energy-source-1" => &["Reposition Text"],
        "me-fluid-power-equipment.vented-reservoir" => &["Reposition Text"],
        "me-fluid-power-equipment.sealed-reservoir" => &["Reposition Text"],
        "me-fluid-power-equipment.drain" => &["Reposition Text"],
        "me-fluid-power-equipment.filter" => &["Slide Filter", "Reposition Text"],
        "me-fluid-power-equipment.separator" => &["Slide Separator", "Reposition Text"],
        "me-fluid-power-equipment.air-dryer-lubricator" => &["Slide Air Dryer/Lubricator", "Reposition Text"],
        "me-fluid-power-equipment.air-service-unit" => &["Slide Air Service Unit", "Reposition Text"],
        "me-fluid-power-equipment.heat-exchanger" => &["Slide Heat Exchanger", "Reposition Text"],
        "me-fluid-power-equipment.silencer" => &["Reposition Text"],
        "me-fluid-power-equipment.pressure-gauge" => &["Reposition Text"],
        "me-fluid-power-equipment.thermometer" => &["Reposition Text"],
        "me-fluid-power-equipment.flow-indicator" => &["Reposition Text"],
        "me-fluid-power-equipment.flowmeter" => &["Slide Flow Meter", "Reposition Text"],
        "me-fluid-power-equipment.tachometer" => &["Slide Tachometer/Torque Meter", "Reposition Text"],
        "me-fluid-power-equipment.switch-transducer" => &["Connect To Shape", "Reposition Text"],
        "me-fluid-power-equipment.pulse-counter-1" => &["Reposition Text"],
        "me-fluid-power-equipment.pulse-counter-2" => &["Reposition Text"],
        "me-fluid-power-valves.2-2-valve" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valves.3-2-valve" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valves.4-2-valve" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valves.5-2-valve" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valves.4-3-valve" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valves.5-3-valve" => &["Reposition Extension", "Reposition Extension", "Reposition Text"],
        "me-fluid-power-valves.cartridge-valve" => &["Reposition Text"],
        "me-fluid-power-valves.restrictor-valve" => &["Slide Restrictor Valve", "Reposition Text"],
        "me-fluid-power-valves.gate-valve" => &["Slide Gate-valve", "Reposition Text"],
        "me-fluid-power-valves.one-way-restrictor" => &["Slide One-way Restrictor", "Reposition Text"],
        "me-fluid-power-valves.flow-control" => &["Slide Flow Control", "Reposition Text"],
        "me-fluid-power-valves.flow-divider" => &["Slide Flow Divider", "Reposition Text"],
        "me-fluid-power-valves.non-return" => &["Slide Non-Return", "Reposition Text"],
        "me-fluid-power-valves.shuttle-valve" => &["Slide Shuttle Valve", "Reposition Text"],
        "me-fluid-power-valves.quick-exhaust" => &["Slide Quick Exhaust", "Reposition Text"],
        "me-fluid-power-valves.coupling-connected" => &["Slide Coupling", "Reposition Text"],
        "me-fluid-power-valves.coupling-disconnected" => &["Slide Coupling (disconn.)", "Reposition Text"],
        "me-fluid-power-valves.pressure-relief" => &["Slide Pressure Relief", "Reposition Text"],
        "me-fluid-power-valves.pressure-relief-2" => &["Reposition Text"],
        "me-fluid-power-valves.pressure-relief-e" => &["Reposition Text"],
        "me-fluid-power-valves.pressure-reducing" => &["Slide Pessure Reducing", "Reposition Text"],
        "me-fasteners-1.square-head" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.square-head-top" => &["Reposition Text"],
        "me-fasteners-1.hex-head" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.hex-head-top" => &["Reposition Text"],
        "me-fasteners-1.hex-socket" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.hex-socket-top" => &["Reposition Text"],
        "me-fasteners-1.hex-shoulder" => &["Thread Length", "Shoulder Size", "Reposition Text"],
        "me-fasteners-1.shoulder-slotted" => &["Thread Length", "Shoulder Size", "Reposition Text"],
        "me-fasteners-1.wing-screw" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.wing-screw-top" => &["Reposition Text"],
        "me-fasteners-1.panhead-slotted" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.panhead-top" => &["Reposition Text"],
        "me-fasteners-1.roundhead-slotted" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.roundhead-top" => &["Reposition Text"],
        "me-fasteners-1.countersunk-slotted" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.countersunk-top" => &["Reposition Text"],
        "me-fasteners-1.raised-ck-slotted" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.raised-ck-top" => &["Reposition Text"],
        "me-fasteners-1.fillister-slotted" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.fillister-top" => &["Reposition Text"],
        "me-fasteners-1.cheese-head-slotted" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.cheese-head-top" => &["Reposition Text"],
        "me-fasteners-1.panhead-type-z-cross-recess" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.raised-ck-type-z-cross-recess" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.countersunk-type-z-cross-recess" => &["Thread Length", "Reposition Text"],
        "me-fasteners-1.type-z-cross-recess-top-1" => &["Reposition Text"],
        "me-fasteners-1.type-z-cross-recess-top-2" => &["Reposition Text"],
        "me-fasteners-1.square-nut" => &["Reposition Text"],
        "me-fasteners-1.square-nut-top" => &["Reposition Text"],
        "me-fasteners-1.hex-nut" => &["Reposition Text"],
        "me-fasteners-1.hex-nut-top" => &["Reposition Text"],
        "me-fasteners-1.hex-jam-nut" => &["Reposition Text"],
        "me-fasteners-1.hex-cap-nut" => &["Reposition Text"],
        "me-fasteners-1.wing-nut-1" => &["Reposition Text"],
        "me-fasteners-1.wing-nut-2" => &["Reposition Text"],
        "me-fasteners-1.wing-nut-top" => &["Reposition Text"],
        "me-fasteners-2.square-head-set" => &["Reposition Text"],
        "me-fasteners-2.square-set-top" => &["Reposition Text"],
        "me-fasteners-2.slotted-head-set" => &["Reposition Text"],
        "me-fasteners-2.slotted-set-top" => &["Reposition Text"],
        "me-fasteners-2.hex-head-set" => &["Reposition Text"],
        "me-fasteners-2.hex-set-top" => &["Reposition Text"],
        "me-fasteners-2.hex-bevel-head-set" => &["Reposition Text"],
        "me-fasteners-2.hex-bevel-set-top" => &["Reposition Text"],
        "me-fasteners-2.fluted-head-set" => &["Reposition Text"],
        "me-fasteners-2.fluted-set-top" => &["Reposition Text"],
        "me-fasteners-2.round-head-rivet" => &["Reposition Text"],
        "me-fasteners-2.thin-round-head-rivet" => &["Reposition Text"],
        "me-fasteners-2.truss-head-rivet" => &["Reposition Text"],
        "me-fasteners-2.pan-head-rivet" => &["Reposition Text"],
        "me-fasteners-2.collar-head-rivet" => &["Reposition Text"],
        "me-fasteners-2.flat-head-rivet" => &["Reposition Text"],
        "me-fasteners-2.countersunk-rivet-1" => &["Reposition Text"],
        "me-fasteners-2.countersunk-rivet-2" => &["Reposition Text"],
        "me-fasteners-2.washer" => &["Resize Outside Diameter", "Reposition Text"],
        "me-fasteners-2.washer-top" => &["Resize Outside Diameter", "Reposition Text"],
        "me-fasteners-2.washer-chamfer" => &["Resize Outside Diameter", "Reposition Text", "Resize Chamfer Diameter"],
        "me-fasteners-2.washer-top-chamfer" => &["Resize Outside Diameter", "Reposition Text", "Resize Chamfer Diameter"],
        "me-fasteners-2.spring-lock-washer" => &["Resize Outside Diameter", "Reposition Text"],
        "me-fasteners-2.spring-lock-washer-top" => &["Resize Outside Diameter", "Reposition Text"],
        "me-fasteners-2.taper-pin" => &["Hidden Line Location", "Hidden Line Location", "Reposition Text"],
        "me-fasteners-2.stud" => &["Hidden Line Location", "Hidden Line Location", "Reposition Text"],
        "me-fasteners-2.ball-plunger" => &["Plunger Length", "Reposition Text"],
        "me-springs-bearings.general" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.deep-groove" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.angular-contact" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.angular-cont-dbl" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.self-aligning-double" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.thrust" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.cylindrical-roller" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.cylindrical-roller-dbl" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.taper-roller" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.needle-roller" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.spherical-roller-dbl" => &["Outside Diameter", "Reposition Text"],
        "me-springs-bearings.helical-spring" => &["Adjust Diameter", "Reposition Text"],
        "me-springs-bearings.spring-hook" => &["Reposition Text"],
        "me-springs-bearings.gear" => &[
            "Resize Outside Diameter",
            "Resize Outside Web Circle",
            "Resize Inside Web Circle",
            "Resize Hub Circle",
            "Reposition Text",
            "Resize Root Circle",
        ],
        "me-springs-bearings.tapered-shaft" => &["Reposition Text"],
        "me-springs-bearings.tapered-key" => &["Reposition Text"],
        "me-springs-bearings.round-key" => &["Reposition Text"],
        "me-springs-bearings.keyway" => &["Resize Keyway", "Text Block Position"],
        "me-springs-bearings.countersunk-hole" => &["Reposition Text"],
        "me-springs-bearings.threaded-hole-1" => &["Reposition Text"],
        "me-springs-bearings.threaded-hole-2" => &["Threaded Depth", "Reposition Text"],
        "me-springs-bearings.through-hole" => &["Reposition Text"],
        "me-springs-bearings.chamfer" => &["Reposition Text"],
        "me-springs-bearings.undercut" => &["Resize Undercut", "Reposition Text"],
        "me-springs-bearings.centering-bore" => &["Reposition Text"],
        "me-springs-bearings.cutaway" => &[
            "Resize Cutaway Outline",
            "Resize Cutaway Outline",
            "Resize Cutaway Outline",
            "Resize Cutaway Outline",
            "Resize Cutaway Outline",
            "Resize Cutaway Outline",
            "Resize Cutaway Outline",
            "Resize Cutaway Outline",
            "Resize Cutaway Outline",
            "Reposition Text",
        ],
        "me-springs-bearings.spindle-end" => &["Reposition Text"],
        "me-welding-symbols.arrow" => &["Reposition Arrow"],
        "me-welding-symbols.arrow-with-bend" => &["Reposition Arrow", "Reposition Bend"],
        "me-gdt.datum-new" => &["Reposition Extension Line", "Reposition Extension Line"],
        "me-gdt.datum-targets" => &["Resize Target Symbol", "Resize Target Area", "Reposition Target", "Reposition Target"],
        "me-gdt.surface-finish" => &["Reposition Line"],
        "me-gdt.callout" => &["Reposition Bend"],
        "me-gdt.box-callout" => &["Reposition Bend"],
        "me-gdt.all-around-callout" => &["Repostion Bend"],
        "pe-equipment-general.breaker" => &["Reposition Text"],
        "pe-equipment-general.crusher" => &["Reposition Text"],
        "pe-equipment-general.roll-crusher" => &["Reposition Text"],
        "pe-equipment-general.hammer-crusher" => &["Reposition Text"],
        "pe-equipment-general.various-crushers-1" => &["Reposition Text"],
        "pe-equipment-general.various-crushers-2" => &["Reposition Text"],
        "pe-equipment-general.ball-mill" => &["Reposition Text"],
        "pe-equipment-general.various-mills" => &["Reposition Text"],
        "pe-equipment-general.mixer" => &["Reposition Text"],
        "pe-equipment-general.various-mixers" => &["Reposition Text"],
        "pe-equipment-general.kneader" => &["Reposition Text"],
        "pe-equipment-general.various-kneaders" => &["Reposition Text"],
        "pe-equipment-general.blender" => &["Reposition Text"],
        "pe-equipment-general.double-blender" => &["Reposition Text"],
        "pe-equipment-general.fluid-separators" => &["Reposition Text"],
        "pe-equipment-general.cyclone-1" => &["Reposition Text"],
        "pe-equipment-general.cyclone-2" => &["Reposition Text"],
        "pe-equipment-general.centrifuge-1" => &["Reposition Text"],
        "pe-equipment-general.centrifuge-2" => &["Reposition Text"],
        "pe-equipment-general.filter-1" => &["Reposition Text"],
        "pe-equipment-general.filter-2" => &["Reposition Text"],
        "pe-equipment-general.rotary-filter" => &["Reposition Text"],
        "pe-equipment-general.screen" => &["Reposition Text"],
        "pe-equipment-general.electromagnet" => &["Reposition Text"],
        "pe-equipment-general.briquetting-machine" => &["Reposition Text"],
        "pe-equipment-general.prill-tower" => &["Reposition Text"],
        "pe-equipment-general.dryer" => &["Reposition Text"],
        "pe-equipment-general.conveyor" => &["Reposition Text"],
        "pe-equipment-general.conveyor-wheel" => &["Reposition Text"],
        "pe-equipment-general.boom-loader" => &["Reposition Text"],
        "pe-equipment-general.scraper-conveyor" => &["Reposition Text"],
        "pe-equipment-general.screw-conveyor" => &["Reposition Text"],
        "pe-equipment-general.elevator-1" => &["Reposition Text"],
        "pe-equipment-general.elevator-2" => &["Reposition Text"],
        "pe-equipment-general.skip-hoist" => &["Slide Skip", "Reposition Text"],
        "pe-equipment-general.overhead-conveyor" => &["Reposition Text"],
        "pe-equipment-general.hoists" => &["Reposition Text"],
        "pe-equipment-general.electric-motor" => &["Reposition Text"],
        "pe-equipment-general.tank-truck" => &["Reposition Text"],
        "pe-equipment-general.tank-car" => &["Reposition Text"],
        "pe-heat-exchangers.heat-exchanger-1" => &["Reposition Text"],
        "pe-heat-exchangers.heat-exchanger-2" => &["Reposition Text"],
        "pe-heat-exchangers.shell-and-tube" => &["Reposition Text"],
        "pe-heat-exchangers.tube-bundle-1" => &["Reposition Text"],
        "pe-heat-exchangers.tube-bundle-2" => &["Reposition Text"],
        "pe-heat-exchangers.double-pipe-type" => &["Reposition Text"],
        "pe-heat-exchangers.plate-type" => &["Reposition Text"],
        "pe-heat-exchangers.finned-tube" => &["Reposition Text"],
        "pe-heat-exchangers.kettle-reboiler" => &["Reposition Text"],
        "pe-heat-exchangers.condenser" => &["Reposition Text"],
        "pe-heat-exchangers.evaporative-condenser" => &["Reposition Text"],
        "pe-heat-exchangers.condenser-air-cooled" => &["Reposition Text"],
        "pe-heat-exchangers.air-blown-cooler" => &["Reposition Text"],
        "pe-heat-exchangers.chilling-evaporator" => &["Reposition Text"],
        "pe-heat-exchangers.air-cooling-evaporator" => &["Reposition Text"],
        "pe-heat-exchangers.refrigerators" => &["Reposition Text"],
        "pe-heat-exchangers.oil-separator" => &["Reposition Text"],
        "pe-heat-exchangers.boiler" => &["Reposition Text"],
        "pe-heat-exchangers.fired-heater" => &["Reposition Text"],
        "pe-heat-exchangers.oil-burner" => &["Reposition Text"],
        "pe-heat-exchangers.automatic-stoker" => &["Reposition Text"],
        "pe-heat-exchangers.cooling-tower-1" => &["Reposition Text"],
        "pe-heat-exchangers.cooling-tower-2" => &["Reposition Text"],
        "pe-heat-exchangers.cooling-tower" => &["Reposition Text"],
        "pe-heat-exchangers.extractor-hood" => &["Reposition Text"],
        "pe-heat-exchangers.autoclave" => &["Move Motor", "Reposition Text"],
        "pe-heat-exchangers.fan-blades" => &["Reposition Text"],
        "pe-heat-exchangers.triple-fan-blades" => &["Reposition Text"],
        "pe-pumps.centrifugal-pump" => &["Reposition Text"],
        "pe-pumps.in-line-pump" => &["Reposition Text"],
        "pe-pumps.positive-displacement" => &["Reposition Text"],
        "pe-pumps.rotary-pump-1" => &["Reposition Text"],
        "pe-pumps.rotary-pump-2" => &["Reposition Text"],
        "pe-pumps.reciprocating-pump-2" => &["Reposition Text"],
        "pe-pumps.reciprocating-pump-compressor" => &["Slide Piston", "Reposition Text"],
        "pe-pumps.proportioning-pump" => &["Reposition Text"],
        "pe-pumps.selectable-pump-1" => &["Reposition Text"],
        "pe-pumps.selectable-pump-2" => &["Reposition Text"],
        "pe-pumps.selectable-pump-3" => &["Reposition Text"],
        "pe-pumps.selectable-compressor-1" => &["Reposition Text"],
        "pe-pumps.selectable-compressor-2" => &["Reposition Text"],
        "pe-pumps.selectable-compressor-3" => &["Reposition Text"],
        "pe-pumps.rotary-compressor" => &["Reposition Text"],
        "pe-pumps.compressor-turbine" => &["Reposition Text"],
        "pe-pumps.motor-driven-turbine" => &["Reposition Text"],
        "pe-pumps.selectable-fan-1" => &["Reposition Text"],
        "pe-pumps.selectable-fan-2" => &["Reposition Text"],
        "pe-pumps.centrifugal-fan" => &["Resize Outlet", "Reposition Text"],
        "pe-pumps.axial-flow-fan-1" => &["Reposition Text"],
        "pe-pumps.axial-flow-fan-2" => &["Reposition Text"],
        "pe-pumps.fan-blades" => &["Reposition Text"],
        "pe-pumps.triple-fan-blades" => &["Reposition Text"],
        "pe-pumps.ejector-injector" => &["Reposition Text"],
        "pe-vessels.vessel" => &["Reposition Text"],
        "pe-vessels.column" => &["Reposition Text"],
        "pe-vessels.tray-column" => &["Reposition Text"],
        "pe-vessels.fluid-contacting" => &["Change Level", "Change Level", "Reposition Text"],
        "pe-vessels.reaction-vessel" => &["Change Level", "Change Level", "Reposition Text"],
        "pe-vessels.autoclave" => &["Move Motor", "Reposition Text"],
        "pe-vessels.tank" => &["Reposition Text"],
        "pe-vessels.open-tank" => &["Reposition Text"],
        "pe-vessels.closed-tank" => &["Reposition Text"],
        "pe-vessels.covered-tank" => &["Change Level", "Reposition Text"],
        "pe-vessels.clarifier" => &["Reposition Text"],
        "pe-vessels.gas-holder" => &["Reposition Cover", "Reposition Text"],
        "pe-vessels.storage-sphere" => &["Reposition Text"],
        "pe-vessels.barrel" => &["Reposition Text"],
        "pe-vessels.gas-cylinder" => &["Reposition Text"],
        "pe-vessels.bag" => &["Reposition Text"],
        "pe-vessels.carrying-vessel" => &["Reposition Text"],
        "pe-vessels.water-surface" => &["Reposition Text"],
        "pe-vessels.branch-fitting" => &["Reposition Text"],
        "pe-vessels.access-point" => &["Reposition Text"],
        "pe-vessels.flanged-access-point" => &["Reposition Text"],
        "pe-instruments.indicator-2" => &["Move Leader"],
        "pe-instruments.crt-2" => &["Move Leader"],
        "pe-instruments.plc-2" => &["Move Leader"],
        "pe-instruments.computer-2" => &["Move Leader"],
        "pe-instruments.pressure-gauges" => &["Reposition Text"],
        "pe-instruments.thermometers" => &["Reposition Text"],
        "pe-instruments.flowmeters" => &["Reposition Text"],
        "pe-instruments.level-meters" => &["Reposition Text"],
        "pe-instruments.indicator-recorder" => &["Reposition Text"],
        "pe-instruments.venturi" => &["Reposition Text"],
        "pe-instruments.flowmeter" => &["Reposition Text"],
        "pe-instruments.rotameter" => &["Reposition Text"],
        "pe-instruments.vortex-sensor" => &["Reposition Text"],
        "pe-instruments.propeller-meter" => &["Reposition Text"],
        "pe-instruments.generic-utility" => &["Reposition Text"],
        "pe-instruments.converter" => &["Reposition Text"],
        "pe-instruments.operator-box" => &["Reposition Text"],
        "pe-instruments.and-gate" => &["Reposition Text"],
        "pe-instruments.or-gate" => &["Reposition Text"],
        "pe-instruments.not-gate" => &["Reposition Text"],
        "pe-instruments.correcting-element" => &["Reposition Text"],
        "pe-instruments.diamond" => &["Reposition Text"],
        "pe-instruments.signal" => &["Reposition Text"],
        "pe-instruments.data" => &["Reposition Text"],
        "pe-instruments.pneumatic" => &["Reposition Text"],
        "pe-instruments.pneumatic-2" => &["Reposition Text"],
        "pe-instruments.pneumatic-binary" => &["Reposition Text"],
        "pe-instruments.electric" => &["Reposition Text"],
        "pe-instruments.electric-2" => &["Reposition Text"],
        "pe-instruments.electric-3" => &["Reposition Text"],
        "pe-instruments.electric-binary" => &["Reposition Text"],
        "pe-instruments.electric-binary-2" => &["Reposition Text"],
        "pe-instruments.capillary-tube" => &["Reposition Text"],
        "pe-instruments.hydraulic" => &["Reposition Text"],
        "pe-instruments.hydraulic-2" => &["Reposition Text"],
        "pe-instruments.electromagnetic" => &["Reposition Text"],
        "pe-instruments.electromagnetic-2" => &["Reposition Text"],
        "pe-instruments.heated-cooled" => &["Reposition Text"],
        "pe-instruments.heat-trace" => &["Reposition Text"],
        "pe-instruments.mechanical" => &["Reposition Text"],
        "pe-instruments.mechanical-2" => &["Reposition Text"],
        "pe-pipelines.major-pipeline" => &["Reposition Text"],
        "pe-pipelines.major-pipeline-r" => &["Reposition Text"],
        "pe-pipelines.major-pipeline-l" => &["Reposition Text"],
        "pe-pipelines.minor-pipeline" => &["Reposition Text"],
        "pe-pipelines.minor-pipeline-r" => &["Reposition Text"],
        "pe-pipelines.minor-pipeline-l" => &["Reposition Text"],
        "pe-valves-fittings.gate-valve" => &["Reposition Text"],
        "pe-valves-fittings.wedge-parallel" => &["Reposition Text"],
        "pe-valves-fittings.globe-valve" => &["Reposition Text"],
        "pe-valves-fittings.ball-valve" => &["Reposition Text"],
        "pe-valves-fittings.plug-valve" => &["Reposition Text"],
        "pe-valves-fittings.butterfly-valve" => &["Reposition Text"],
        "pe-valves-fittings.diaphragm-valve" => &["Reposition Text"],
        "pe-valves-fittings.needle-valve" => &["Reposition Text"],
        "pe-valves-fittings.screw-down-valve" => &["Reposition Text"],
        "pe-valves-fittings.flanged-valve" => &["Reposition Text"],
        "pe-valves-fittings.angle-valve" => &["Reposition Text"],
        "pe-valves-fittings.check-valve" => &["Reposition Text"],
        "pe-valves-fittings.stop-check-valve" => &["Reposition Text"],
        "pe-valves-fittings.relief-valves" => &["Reposition Text"],
        "pe-valves-fittings.relief-angle" => &["Reposition Text"],
        "pe-valves-fittings.powered-valve" => &["Reposition Text"],
        "pe-valves-fittings.reducing-valve" => &["Reposition Text"],
        "pe-valves-fittings.float-operated" => &["Reposition Text"],
        "pe-valves-fittings.characterized-port" => &["Reposition Text"],
        "pe-valves-fittings.3-way-plug-valve" => &["Reposition Text"],
        "pe-valves-fittings.mixing-valve" => &["Reposition Text"],
        "pe-valves-fittings.valve-manifold" => &["Reposition Text"],
        "pe-valves-fittings.general-joint" => &["Reposition Text"],
        "pe-valves-fittings.butt-weld" => &["Reposition Text"],
        "pe-valves-fittings.flanged-bolted" => &["Reposition Text"],
        "pe-valves-fittings.soldered-solvent" => &["Reposition Text"],
        "pe-valves-fittings.screwed-joints" => &["Reposition Text"],
        "pe-valves-fittings.socket-with-spigot" => &["Reposition Text"],
        "pe-valves-fittings.sleeve-joint" => &["Reposition Text"],
        "pe-valves-fittings.socket-weld" => &["Reposition Text"],
        "pe-valves-fittings.swivel-joint" => &["Reposition Text"],
        "pe-valves-fittings.electrically-bonded" => &["Reposition Text"],
        "pe-valves-fittings.electrically-insulated" => &["Reposition Text"],
        "pe-valves-fittings.reducer" => &["Reposition Text"],
        "pe-valves-fittings.end-caps-1" => &["Reposition Text"],
        "pe-valves-fittings.end-caps-2" => &["Reposition Text"],
        "pe-valves-fittings.bursting-disc" => &["Reposition Text"],
        "pe-valves-fittings.flame-arrester" => &["Reposition Text"],
        "pe-valves-fittings.strainer" => &["Reposition Text"],
        "pe-valves-fittings.y-strainer" => &["Resize Strainer", "Resize Strainer", "Reposition Text"],
        "pe-valves-fittings.separator" => &["Reposition Text"],
        "pe-valves-fittings.liquid-seal-open-closed" => &["Reposition Text"],
        "pe-valves-fittings.exhaust-silencer" => &["Reposition Text"],
        "pe-valves-fittings.drain-silencer" => &["Reposition Text"],
        "pe-valves-fittings.tundish" => &["Reposition Text"],
        "pe-valves-fittings.bell-mouth" => &["Reposition Text"],
        "pe-valves-fittings.exhaust-head" => &["Reposition Text"],
        "pe-valves-fittings.open-vent" => &["Reposition Text"],
        "pe-valves-fittings.syphon-drain" => &["Reposition Text"],
        "pe-valves-fittings.hydrant" => &["Reposition Text"],
        "pe-annotations.interface-point-1" => &["Move leader"],
        "pe-annotations.interface-point-2" => &["Move leader"],
        "pe-annotations.callout-1" => &["Create Association"],
        "pe-annotations.callout-2" => &["Create Association"],
        "pe-annotations.callout-3" => &["Create Association"],
        "pe-annotations.callout-4" => &["Create Association"],
        "pe-annotations.callout-5" => &["Create Association"],
        "pe-annotations.callout-6" => &["Create Association"],
        "pe-annotations.slope" => &["Reposition Text"],
        _ => &[],
    }
}

/// The Shape Data rows master `id` keeps hidden (M10), and its number rows that hold a length in millimetres with that length.
pub(in crate::stencil) fn hidden_rows(id: &str) -> &'static [&'static str] {
    match id {
        "me-fasteners-1.square-head" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.square-head-top" => &["Diameter"],
        "me-fasteners-1.hex-head" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.hex-head-top" => &["Diameter"],
        "me-fasteners-1.hex-socket" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.hex-socket-top" => &["Diameter"],
        "me-fasteners-1.hex-shoulder" => &["D", "Len", "TdLen", "SDiam"],
        "me-fasteners-1.shoulder-slotted" => &["D", "Len", "TdLen", "SDiam"],
        "me-fasteners-1.wing-screw" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.wing-screw-top" => &["Diameter"],
        "me-fasteners-1.panhead-slotted" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.panhead-top" => &["Diameter"],
        "me-fasteners-1.roundhead-slotted" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.roundhead-top" => &["Diameter"],
        "me-fasteners-1.countersunk-slotted" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.countersunk-top" => &["Diameter"],
        "me-fasteners-1.raised-ck-slotted" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.raised-ck-top" => &["Diameter"],
        "me-fasteners-1.fillister-slotted" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.fillister-top" => &["Diameter"],
        "me-fasteners-1.cheese-head-slotted" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.cheese-head-top" => &["Diameter"],
        "me-fasteners-1.panhead-type-z-cross-recess" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.raised-ck-type-z-cross-recess" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.countersunk-type-z-cross-recess" => &["Diameter", "Length", "ThreadLen"],
        "me-fasteners-1.type-z-cross-recess-top-1" => &["Diameter"],
        "me-fasteners-1.type-z-cross-recess-top-2" => &["Diameter"],
        "me-fasteners-1.square-nut" => &["Diameter", "ParHeight"],
        "me-fasteners-1.square-nut-top" => &["Diameter"],
        "me-fasteners-1.hex-nut" => &["Diameter", "ParHeight"],
        "me-fasteners-1.hex-nut-top" => &["Diameter"],
        "me-fasteners-1.hex-jam-nut" => &["Diameter", "ParHeight"],
        "me-fasteners-1.hex-cap-nut" => &["Diameter", "ParHeight"],
        "me-fasteners-1.wing-nut-1" => &["Diameter"],
        "me-fasteners-1.wing-nut-2" => &["Diameter"],
        "me-fasteners-1.wing-nut-top" => &["Diameter"],
        "me-fasteners-2.square-head-set" => &["Diameter", "ParHeight", "Point"],
        "me-fasteners-2.square-set-top" => &["Diameter"],
        "me-fasteners-2.slotted-head-set" => &["Diameter", "ParHeight", "Point"],
        "me-fasteners-2.slotted-set-top" => &["Diameter"],
        "me-fasteners-2.hex-head-set" => &["Diameter", "ParHeight", "Point"],
        "me-fasteners-2.hex-set-top" => &["Diameter"],
        "me-fasteners-2.hex-bevel-head-set" => &["Diameter", "ParHeight", "Point"],
        "me-fasteners-2.hex-bevel-set-top" => &["Diameter"],
        "me-fasteners-2.fluted-head-set" => &["Diameter", "ParHeight", "Point"],
        "me-fasteners-2.fluted-set-top" => &["Diameter"],
        "me-fasteners-2.round-head-rivet" => &["Diameter", "ParHeight"],
        "me-fasteners-2.thin-round-head-rivet" => &["Diameter", "ParHeight"],
        "me-fasteners-2.truss-head-rivet" => &["Diameter", "ParHeight"],
        "me-fasteners-2.pan-head-rivet" => &["Diameter", "ParHeight"],
        "me-fasteners-2.collar-head-rivet" => &["Diameter", "ParHeight"],
        "me-fasteners-2.flat-head-rivet" => &["Diameter", "ParHeight"],
        "me-fasteners-2.countersunk-rivet-1" => &["Diameter", "ParHeight"],
        "me-fasteners-2.countersunk-rivet-2" => &["Diameter", "ParHeight"],
        "me-fasteners-2.washer" => &["Diam", "Diam2", "Tk"],
        "me-fasteners-2.washer-top" => &["Diam", "Diam2"],
        "me-fasteners-2.washer-chamfer" => &["Diam", "Diam2", "Tk", "Cham"],
        "me-fasteners-2.washer-top-chamfer" => &["Diam", "Diam2", "Cham"],
        "me-fasteners-2.spring-lock-washer" => &["Diam", "Diam2", "Tk"],
        "me-fasteners-2.spring-lock-washer-top" => &["Diam", "Diam2"],
        "me-fasteners-2.taper-pin" => &["Diam", "Len", "ThdLen", "Taper"],
        "me-fasteners-2.stud" => &["Diam", "Len", "ThdLen"],
        "me-fasteners-2.ball-plunger" => &["Diam", "Len", "ThdLen"],
        "me-springs-bearings.helical-spring" => &["Coils", "Thick", "Begin", "End"],
        "me-springs-bearings.tapered-shaft" => &["Taper"],
        "me-springs-bearings.tapered-key" => &["Taper"],
        "me-springs-bearings.countersunk-hole" => &["Diameter"],
        "me-springs-bearings.threaded-hole-1" => &["Diameter"],
        "me-springs-bearings.threaded-hole-2" => &["Diameter", "Length", "ThreadLen"],
        "me-springs-bearings.through-hole" => &["Diameter", "ParHeight"],
        "pe-instruments.converter" => &["Fill1", "Fill2"],
        "pe-instruments.operator-box" => &["Fill1", "Fill2"],
        "pe-annotations.interface-point-1" => &["Fill1", "Fill2"],
        "pe-annotations.interface-point-2" => &["Fill1", "Fill2"],
        _ => &[],
    }
}

/// The number rows of master `id` that hold a length, with the length in millimetres the spec reads (M10).
pub(in crate::stencil) fn length_rows(id: &str) -> &'static [(&'static str, f64)] {
    match id {
        "me-fasteners-1.square-head" => &[("Diameter", 5.0), ("Length", 15.0), ("ThreadLen", 2.5)],
        "me-fasteners-1.square-head-top" => &[("Diameter", 5.0)],
        "me-fasteners-1.hex-head" => &[("Diameter", 5.0), ("Length", 15.0), ("ThreadLen", 2.5)],
        "me-fasteners-1.hex-head-top" => &[("Diameter", 5.0)],
        "me-fasteners-1.hex-socket" => &[("Diameter", 5.0), ("Length", 15.0), ("ThreadLen", 2.5)],
        "me-fasteners-1.hex-socket-top" => &[("Diameter", 9.5)],
        "me-fasteners-1.hex-shoulder" => &[("D", 4.0), ("Len", 15.0), ("TdLen", 10.0), ("SDiam", 5.0)],
        "me-fasteners-1.shoulder-slotted" => &[("D", 4.0), ("Len", 15.0), ("TdLen", 10.0), ("SDiam", 5.0)],
        "me-fasteners-1.wing-screw" => &[("Diameter", 9.5), ("Length", 29.5), ("ThreadLen", 3.0)],
        "me-fasteners-1.wing-screw-top" => &[("Diameter", 5.0)],
        "me-fasteners-1.panhead-slotted" => &[("Diameter", 8.0), ("Length", 16.0), ("ThreadLen", 4.0)],
        "me-fasteners-1.panhead-top" => &[("Diameter", 5.0)],
        "me-fasteners-1.roundhead-slotted" => &[("Diameter", 5.0), ("Length", 15.0), ("ThreadLen", 12.5)],
        "me-fasteners-1.roundhead-top" => &[("Diameter", 6.0)],
        "me-fasteners-1.countersunk-slotted" => &[("Diameter", 5.0), ("Length", 15.0), ("ThreadLen", 10.0)],
        "me-fasteners-1.countersunk-top" => &[("Diameter", 6.0)],
        "me-fasteners-1.raised-ck-slotted" => &[("Diameter", 5.0), ("Length", 15.0), ("ThreadLen", 5.0)],
        "me-fasteners-1.raised-ck-top" => &[("Diameter", 6.0)],
        "me-fasteners-1.fillister-slotted" => &[("Diameter", 6.0), ("Length", 18.0), ("ThreadLen", 3.0)],
        "me-fasteners-1.fillister-top" => &[("Diameter", 6.0)],
        "me-fasteners-1.cheese-head-slotted" => &[("Diameter", 5.0), ("Length", 15.0), ("ThreadLen", 12.5)],
        "me-fasteners-1.cheese-head-top" => &[("Diameter", 5.0)],
        "me-fasteners-1.panhead-type-z-cross-recess" => &[("Diameter", 10.175), ("Length", 18.0719), ("ThreadLen", 2.5)],
        "me-fasteners-1.raised-ck-type-z-cross-recess" => &[("Diameter", 6.0), ("Length", 18.0), ("ThreadLen", 6.0)],
        "me-fasteners-1.countersunk-type-z-cross-recess" => &[("Diameter", 5.0), ("Length", 15.0), ("ThreadLen", 5.0)],
        "me-fasteners-1.type-z-cross-recess-top-1" => &[("Diameter", 5.0)],
        "me-fasteners-1.type-z-cross-recess-top-2" => &[("Diameter", 5.0)],
        "me-fasteners-1.square-nut" => &[("Diameter", 6.0), ("ParHeight", 4.8)],
        "me-fasteners-1.square-nut-top" => &[("Diameter", 5.4072)],
        "me-fasteners-1.hex-nut" => &[("Diameter", 3.5), ("ParHeight", 4.8)],
        "me-fasteners-1.hex-nut-top" => &[("Diameter", 6.911)],
        "me-fasteners-1.hex-jam-nut" => &[("Diameter", 5.0), ("ParHeight", 4.0)],
        "me-fasteners-1.hex-cap-nut" => &[("Diameter", 5.0), ("ParHeight", 4.0)],
        "me-fasteners-1.wing-nut-1" => &[("Diameter", 9.5)],
        "me-fasteners-1.wing-nut-2" => &[("Diameter", 5.0)],
        "me-fasteners-1.wing-nut-top" => &[("Diameter", 9.451)],
        "me-fasteners-2.square-head-set" => &[("Diameter", 5.0), ("ParHeight", 10.0)],
        "me-fasteners-2.square-set-top" => &[("Diameter", 5.0)],
        "me-fasteners-2.slotted-head-set" => &[("Diameter", 5.0), ("ParHeight", 10.0)],
        "me-fasteners-2.slotted-set-top" => &[("Diameter", 7.5)],
        "me-fasteners-2.hex-head-set" => &[("Diameter", 5.0), ("ParHeight", 10.0)],
        "me-fasteners-2.hex-set-top" => &[("Diameter", 7.5)],
        "me-fasteners-2.hex-bevel-head-set" => &[("Diameter", 5.0), ("ParHeight", 13.5)],
        "me-fasteners-2.hex-bevel-set-top" => &[("Diameter", 7.5)],
        "me-fasteners-2.fluted-head-set" => &[("Diameter", 5.0), ("ParHeight", 10.0)],
        "me-fasteners-2.fluted-set-top" => &[("Diameter", 7.5)],
        "me-fasteners-2.round-head-rivet" => &[("Diameter", 5.0), ("ParHeight", 7.5)],
        "me-fasteners-2.thin-round-head-rivet" => &[("Diameter", 5.0), ("ParHeight", 7.5)],
        "me-fasteners-2.truss-head-rivet" => &[("Diameter", 5.0), ("ParHeight", 7.5)],
        "me-fasteners-2.pan-head-rivet" => &[("Diameter", 5.0), ("ParHeight", 7.5)],
        "me-fasteners-2.collar-head-rivet" => &[("Diameter", 5.0), ("ParHeight", 7.5)],
        "me-fasteners-2.flat-head-rivet" => &[("Diameter", 6.0), ("ParHeight", 11.0)],
        "me-fasteners-2.countersunk-rivet-1" => &[("Diameter", 5.0), ("ParHeight", 7.5)],
        "me-fasteners-2.countersunk-rivet-2" => &[("Diameter", 5.0), ("ParHeight", 7.5)],
        "me-fasteners-2.washer" => &[("Diam", 5.25), ("Diam2", 10.0), ("Tk", 1.0)],
        "me-fasteners-2.washer-top" => &[("Diam", 5.25)],
        "me-fasteners-2.washer-chamfer" => &[("Diam", 5.25), ("Diam2", 10.0), ("Tk", 1.0)],
        "me-fasteners-2.washer-top-chamfer" => &[("Diam", 5.25), ("Diam2", 10.0), ("Cham", 8.2)],
        "me-fasteners-2.spring-lock-washer" => &[("Diam", 5.25), ("Diam2", 10.0), ("Tk", 1.0)],
        "me-fasteners-2.spring-lock-washer-top" => &[("Diam", 5.25)],
        "me-fasteners-2.taper-pin" => &[("Diam", 5.0), ("Len", 15.0), ("ThdLen", 5.0)],
        "me-fasteners-2.stud" => &[("Diam", 5.0), ("Len", 15.0), ("ThdLen", 4.2)],
        "me-fasteners-2.ball-plunger" => &[("Diam", 5.0), ("Len", 15.0), ("ThdLen", 6.0)],
        "me-springs-bearings.general" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 10.0), ("FilletR", 1.0)],
        "me-springs-bearings.deep-groove" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 10.0), ("FilletR", 1.0)],
        "me-springs-bearings.angular-contact" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 10.0), ("FilletR", 1.0)],
        "me-springs-bearings.angular-cont-dbl" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 15.0), ("FilletR", 1.0)],
        "me-springs-bearings.self-aligning-double" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 15.0), ("FilletR", 1.0)],
        "me-springs-bearings.thrust" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 10.0), ("FilletR", 1.0)],
        "me-springs-bearings.cylindrical-roller" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 10.0), ("FilletR", 1.0)],
        "me-springs-bearings.cylindrical-roller-dbl" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 15.0), ("FilletR", 1.0)],
        "me-springs-bearings.taper-roller" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 10.0), ("FilletR", 1.0)],
        "me-springs-bearings.needle-roller" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 10.0), ("FilletR", 1.0)],
        "me-springs-bearings.spherical-roller-dbl" => &[("Bore", 20.0), ("OD", 50.0), ("Width", 15.0), ("FilletR", 1.0)],
        "me-springs-bearings.helical-spring" => &[("Thick", 3.0), ("Diam", 30.0), ("Len", 40.0), ("Diam1", 20.0)],
        "me-springs-bearings.spring-hook" => &[("Thick", 3.0)],
        "me-springs-bearings.tapered-shaft" => &[("Diameter", 10.0), ("Length", 40.0)],
        "me-springs-bearings.tapered-key" => &[("Diameter", 2.0), ("Length", 10.0)],
        "me-springs-bearings.round-key" => &[("Diameter", 2.0), ("Length", 10.0)],
        "me-springs-bearings.countersunk-hole" => &[("Diameter", 5.0)],
        "me-springs-bearings.threaded-hole-1" => &[("Diameter", 7.6859)],
        "me-springs-bearings.threaded-hole-2" => &[("Diameter", 5.0), ("Length", 15.0), ("ThreadLen", 10.0)],
        "me-springs-bearings.through-hole" => &[("Diameter", 6.0), ("ParHeight", 18.0)],
        "me-springs-bearings.undercut" => &[("Fillet", 1.0)],
        _ => &[],
    }
}

/// The reference's names of the masters DiaCraft names otherwise (spacing made regular, words written out, the two marks): import keys and search words.
pub(in crate::stencil) static ALIASES: [crate::stencil::family::Alias; 111] = [
    crate::stencil::family::Alias::name("2 position 2,3,4 port", "me-fluid-power-valve-assembly.2-position-2-3-4-port"),
    crate::stencil::family::Alias::name("2 position    5 port", "me-fluid-power-valve-assembly.2-position-5-port"),
    crate::stencil::family::Alias::name("3 position 2,3,4 port", "me-fluid-power-valve-assembly.3-position-2-3-4-port"),
    crate::stencil::family::Alias::name("3 position   5-port", "me-fluid-power-valve-assembly.3-position-5-port"),
    crate::stencil::family::Alias::name("4 position 2,3,4 port", "me-fluid-power-valve-assembly.4-position-2-3-4-port"),
    crate::stencil::family::Alias::name("4 position   5-port", "me-fluid-power-valve-assembly.4-position-5-port"),
    crate::stencil::family::Alias::name(" 2-port   closed", "me-fluid-power-valve-assembly.2-port-closed"),
    crate::stencil::family::Alias::name(" 4-port   closed", "me-fluid-power-valve-assembly.4-port-closed"),
    crate::stencil::family::Alias::name(" 4-port  crossed", "me-fluid-power-valve-assembly.4-port-crossed"),
    crate::stencil::family::Alias::name(" 4-port   tandem", "me-fluid-power-valve-assembly.4-port-tandem"),
    crate::stencil::family::Alias::name(" 4-port    open", "me-fluid-power-valve-assembly.4-port-open"),
    crate::stencil::family::Alias::name("4-port semi-conn.", "me-fluid-power-valve-assembly.4-port-semi-connected"),
    crate::stencil::family::Alias::name(" 5-port  closed", "me-fluid-power-valve-assembly.5-port-closed"),
    crate::stencil::family::Alias::name("Pedal/ treadle", "me-fluid-power-valve-assembly.pedal-treadle"),
    crate::stencil::family::Alias::name(" Electric  rotor", "me-fluid-power-valve-assembly.electric-rotor"),
    crate::stencil::family::Alias::name("Pilot- operated", "me-fluid-power-valve-assembly.pilot-operated"),
    crate::stencil::family::Alias::name(" Over-  center", "me-fluid-power-valve-assembly.over-center"),
    crate::stencil::family::Alias::name("Over- center", "me-fluid-power-valve-assembly.over-center"),
    crate::stencil::family::Alias::name("Curved  arrow", "me-fluid-power-valve-assembly.curved-arrow"),
    crate::stencil::family::Alias::name("  Fluid     flow", "me-fluid-power-valve-assembly.fluid-flow"),
    crate::stencil::family::Alias::name(" Junction  dot", "me-fluid-power-valve-assembly.junction-dot"),
    crate::stencil::family::Alias::name("Junction/ crossing", "me-fluid-power-valve-assembly.junction-crossing"),
    crate::stencil::family::Alias::name("  Pump/ motor 1", "me-fluid-power-equipment.pump-motor-1"),
    crate::stencil::family::Alias::name("Pump/ motor 1", "me-fluid-power-equipment.pump-motor-1"),
    crate::stencil::family::Alias::name("  Pump/ motor 2", "me-fluid-power-equipment.pump-motor-2"),
    crate::stencil::family::Alias::name("Pump/ motor 2", "me-fluid-power-equipment.pump-motor-2"),
    crate::stencil::family::Alias::name("Single-  acting", "me-fluid-power-equipment.single-acting"),
    crate::stencil::family::Alias::name("Single- acting", "me-fluid-power-equipment.single-acting"),
    crate::stencil::family::Alias::name("Double- acting ", "me-fluid-power-equipment.double-acting"),
    crate::stencil::family::Alias::name("Double- acting", "me-fluid-power-equipment.double-acting"),
    crate::stencil::family::Alias::name("Double-act. magnetic", "me-fluid-power-equipment.double-acting-magnetic"),
    crate::stencil::family::Alias::name("Double- ended", "me-fluid-power-equipment.double-ended"),
    crate::stencil::family::Alias::name("Actuator/ intensifier", "me-fluid-power-equipment.actuator-intensifier"),
    crate::stencil::family::Alias::name("Accumu- lator", "me-fluid-power-equipment.accumulator"),
    crate::stencil::family::Alias::name(" Air   receiver", "me-fluid-power-equipment.air-receiver"),
    crate::stencil::family::Alias::name("Air dryer / lubricator", "me-fluid-power-equipment.air-dryer-lubricator"),
    crate::stencil::family::Alias::name("Thermo- meter", "me-fluid-power-equipment.thermometer"),
    crate::stencil::family::Alias::name(" Flow-   meter", "me-fluid-power-equipment.flowmeter"),
    crate::stencil::family::Alias::name("Flow- meter", "me-fluid-power-equipment.flowmeter"),
    crate::stencil::family::Alias::name("Tacho-  meter", "me-fluid-power-equipment.tachometer"),
    crate::stencil::family::Alias::name("Tacho- meter", "me-fluid-power-equipment.tachometer"),
    crate::stencil::family::Alias::name("Switch/ transducer", "me-fluid-power-equipment.switch-transducer"),
    crate::stencil::family::Alias::name(" Shuttle  valve", "me-fluid-power-valves.shuttle-valve"),
    crate::stencil::family::Alias::name("Coupling (disconn.)", "me-fluid-power-valves.coupling-disconnected"),
    crate::stencil::family::Alias::name("Square  head", "me-fasteners-1.square-head"),
    crate::stencil::family::Alias::name("Hex head  top", "me-fasteners-1.hex-head-top"),
    crate::stencil::family::Alias::name("Hex  shoulder", "me-fasteners-1.hex-shoulder"),
    crate::stencil::family::Alias::name("Panhead (posidriv)", "me-fasteners-1.panhead-type-z-cross-recess"),
    crate::stencil::family::Alias::name("Raised ck. (posidriv)", "me-fasteners-1.raised-ck-type-z-cross-recess"),
    crate::stencil::family::Alias::name("Countersunk (posidriv)", "me-fasteners-1.countersunk-type-z-cross-recess"),
    crate::stencil::family::Alias::name(" Posidriv   top 1", "me-fasteners-1.type-z-cross-recess-top-1"),
    crate::stencil::family::Alias::name("Posidriv top 1", "me-fasteners-1.type-z-cross-recess-top-1"),
    crate::stencil::family::Alias::name(" Posidriv   top 2", "me-fasteners-1.type-z-cross-recess-top-2"),
    crate::stencil::family::Alias::name("Posidriv top 2", "me-fasteners-1.type-z-cross-recess-top-2"),
    crate::stencil::family::Alias::name(" Hex nut   top", "me-fasteners-1.hex-nut-top"),
    crate::stencil::family::Alias::name(" Hex jam  nut", "me-fasteners-1.hex-jam-nut"),
    crate::stencil::family::Alias::name(" Hex cap   nut", "me-fasteners-1.hex-cap-nut"),
    crate::stencil::family::Alias::name("  Wing nut   1", "me-fasteners-1.wing-nut-1"),
    crate::stencil::family::Alias::name("  Wing nut   2", "me-fasteners-1.wing-nut-2"),
    crate::stencil::family::Alias::name(" Wing nut  top", "me-fasteners-1.wing-nut-top"),
    crate::stencil::family::Alias::name("Square   head set", "me-fasteners-2.square-head-set"),
    crate::stencil::family::Alias::name("Hex head  set", "me-fasteners-2.hex-head-set"),
    crate::stencil::family::Alias::name("Deep  groove", "me-springs-bearings.deep-groove"),
    crate::stencil::family::Alias::name("Angular  cont. (dbl.)", "me-springs-bearings.angular-cont-dbl"),
    crate::stencil::family::Alias::name(" Taper    roller", "me-springs-bearings.taper-roller"),
    crate::stencil::family::Alias::name(" Needle  roller", "me-springs-bearings.needle-roller"),
    crate::stencil::family::Alias::name("Helical  spring", "me-springs-bearings.helical-spring"),
    crate::stencil::family::Alias::name(" Spring   hook", "me-springs-bearings.spring-hook"),
    crate::stencil::family::Alias::name(" Tapered  key", "me-springs-bearings.tapered-key"),
    crate::stencil::family::Alias::name("  Round   key", "me-springs-bearings.round-key"),
    crate::stencil::family::Alias::name("Threaded hole  2", "me-springs-bearings.threaded-hole-2"),
    crate::stencil::family::Alias::name("Through   hole", "me-springs-bearings.through-hole"),
    crate::stencil::family::Alias::name(" Spindle   end", "me-springs-bearings.spindle-end"),
    crate::stencil::family::Alias::name("Backing/ spacer", "me-welding-symbols.backing-spacer"),
    crate::stencil::family::Alias::name("Counterbore/ spotface", "me-gdt.counterbore-spotface"),
    crate::stencil::family::Alias::name(" Centrifuge  1", "pe-equipment-general.centrifuge-1"),
    crate::stencil::family::Alias::name(" Centrifuge  2", "pe-equipment-general.centrifuge-2"),
    crate::stencil::family::Alias::name("Heat exchanger1", "pe-heat-exchangers.heat-exchanger-1"),
    crate::stencil::family::Alias::name("Heat exchanger2", "pe-heat-exchangers.heat-exchanger-2"),
    crate::stencil::family::Alias::name("Refriger- ators", "pe-heat-exchangers.refrigerators"),
    crate::stencil::family::Alias::name("Triple fan  blades", "pe-heat-exchangers.triple-fan-blades").in_stencil("pe-heat-exchangers"),
    crate::stencil::family::Alias::name("Reciprocating pump/compr.", "pe-pumps.reciprocating-pump-compressor"),
    crate::stencil::family::Alias::name("Selectable compressor1", "pe-pumps.selectable-compressor-1"),
    crate::stencil::family::Alias::name("Selectable compressor2", "pe-pumps.selectable-compressor-2"),
    crate::stencil::family::Alias::name("Selectable compressor3", "pe-pumps.selectable-compressor-3"),
    crate::stencil::family::Alias::name("Compressor / turbine", "pe-pumps.compressor-turbine"),
    crate::stencil::family::Alias::name("Triple fan  blades", "pe-pumps.triple-fan-blades").in_stencil("pe-pumps"),
    crate::stencil::family::Alias::name("Ejector / injector", "pe-pumps.ejector-injector"),
    crate::stencil::family::Alias::name("Indicator/ recorder", "pe-instruments.indicator-recorder"),
    crate::stencil::family::Alias::name("Electro- magnetic", "pe-instruments.electromagnetic"),
    crate::stencil::family::Alias::name("Electro- magnetic 2", "pe-instruments.electromagnetic-2"),
    crate::stencil::family::Alias::name("Heated / Cooled", "pe-instruments.heated-cooled"),
    crate::stencil::family::Alias::name("PID Electro- magnetic", "pe-instruments.pid-electromagnetic"),
    crate::stencil::family::Alias::name("PID Electro- magnetic2", "pe-instruments.pid-electromagnetic-2"),
    crate::stencil::family::Alias::name("PID Heated / Cooled", "pe-instruments.pid-heated-cooled"),
    crate::stencil::family::Alias::name("Major PipelineR", "pe-pipelines.major-pipeline-r"),
    crate::stencil::family::Alias::name("Major PipelineL", "pe-pipelines.major-pipeline-l"),
    crate::stencil::family::Alias::name("Minor PipelineR", "pe-pipelines.minor-pipeline-r"),
    crate::stencil::family::Alias::name("Minor PipelineL", "pe-pipelines.minor-pipeline-l"),
    crate::stencil::family::Alias::name("Wedge / Parallel", "pe-valves-fittings.wedge-parallel"),
    crate::stencil::family::Alias::name("Relief  (angle)", "pe-valves-fittings.relief-angle"),
    crate::stencil::family::Alias::name("Character. port", "pe-valves-fittings.characterized-port"),
    crate::stencil::family::Alias::name("Flanged/ bolted", "pe-valves-fittings.flanged-bolted").in_stencil("pe-valves-fittings"),
    crate::stencil::family::Alias::name("Soldered/ Solvent", "pe-valves-fittings.soldered-solvent").in_stencil("pe-valves-fittings"),
    crate::stencil::family::Alias::name("Socket w/ spigot", "pe-valves-fittings.socket-with-spigot"),
    crate::stencil::family::Alias::name("6pt. text", "pe-annotations.6-pt-text").in_stencil("pe-annotations"),
    crate::stencil::family::Alias::name("8pt. text", "pe-annotations.8-pt-text").in_stencil("pe-annotations"),
    crate::stencil::family::Alias::name("10pt. text", "pe-annotations.10-pt-text"),
    crate::stencil::family::Alias::name("6pt. text & Line", "pe-annotations.6-pt-text-and-line"),
    crate::stencil::family::Alias::name("8pt. text & Line", "pe-annotations.8-pt-text-and-line"),
    crate::stencil::family::Alias::name("10pt. text & Line", "pe-annotations.10-pt-text-and-line"),
];
