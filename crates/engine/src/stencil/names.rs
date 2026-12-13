//! **The display names of the built-in stencils and masters** (ours, owner 2026-11-28): the words a person reads are written here, and in the child tables
//! the families register (`family.rs`), and nowhere else, keyed by the stable ids that drawings, `stencil.list` and `shape.drop` use, so that a translation reads them by id.
//! [`stencil_names`] and [`master_names`] give every table. A name is also the `Name` and `NameU` of the master a drawing is
//! given, and one of the words `shape.drop` finds a master by: a change of it is a change of those too. Names are plain words for the figures; vendor, product, brand and coined names
//! stay as they are.

#[cfg(feature = "stencil-tables")]
use super::family::FAMILIES;

/// `(stencil id, display name)` of every stencil of the first batches, shipped or not, in catalogue order.
pub const STENCIL_NAMES: [(&str, &str); 21] = [
    ("basic", "Basic Shapes"),
    ("flowchart", "Basic Flowchart"),
    ("decorative", "Decorative Shapes"),
    ("arrows", "Arrow Shapes"),
    ("gane-sarson", "Gane-Sarson"),
    ("cross-functional", "Cross-Functional Flowchart Shapes"),
    ("orgchart", "Outline - Organization Chart Shapes"),
    ("uml-class", "UML Class"),
    ("uml-usecase", "UML Use Case"),
    ("uml-sequence", "UML Sequence"),
    ("uml-activity", "UML Activity"),
    ("uml-state", "UML State Machine"),
    ("uml-component", "UML Component"),
    ("bpmn", "BPMN Shapes"),
    ("c4", "C4 Model"),
    ("network", "Network and Peripherals"),
    ("computers", "Computers and Monitors"),
    ("cloud", "Cloud General"),
    ("crows-foot", "Crow's Foot Database Notation"),
    ("chen", "Chen's Database Notation"),
    ("embellishments", "Embellishments"),
];

/// `(folder id, display name)` of every folder of More Shapes ([`super::tree`]), the categories first by id.
pub const FOLDER_NAMES: [(&str, &str); 25] = [
    ("business", "Business"),
    ("drawing-aids", "Drawing Aids"),
    ("engineering", "Engineering"),
    ("flowchart", "Flowchart"),
    ("general", "General"),
    ("icons", "Icons"),
    ("infographics", "Infographics"),
    ("maps-floor-plans", "Maps and Floor Plans"),
    ("network", "Network"),
    ("schedule", "Schedule"),
    ("software-database", "Software and Database"),
    ("brainstorming", "Brainstorming"),
    ("business-process", "Business Process"),
    ("charts-graphs", "Charts and Graphs"),
    ("drill-down-diagram", "Drill-down Diagram"),
    ("org-chart", "Organization Chart"),
    ("electrical-engineering", "Electrical Engineering"),
    ("mechanical-engineering", "Mechanical Engineering"),
    ("process-engineering", "Process Engineering"),
    ("building-plan", "Building Plan"),
    ("map", "Map"),
    ("database", "Database"),
    ("software", "Software"),
    ("web-diagram", "Web Diagram"),
    ("wireframe", "Wireframe"),
];

/// `(master id, display name)` of every built-in master of the first batches, the hidden line ends included, in catalogue order.
pub const MASTER_NAMES: [(&str, &str); 232] = [
    ("rectangle", "Rectangle"),
    ("square", "Square"),
    ("ellipse", "Ellipse"),
    ("circle", "Circle"),
    ("triangle", "Triangle"),
    ("right_triangle", "Right Triangle"),
    ("diamond", "Diamond"),
    ("pentagon", "Pentagon"),
    ("hexagon", "Hexagon"),
    ("octagon", "Octagon"),
    ("parallelogram", "Parallelogram"),
    ("trapezoid", "Trapezoid"),
    ("process", "Process"),
    ("decision", "Decision"),
    ("terminator", "Start/End"),
    ("data", "Data"),
    ("document", "Document"),
    ("multiple_documents", "Multiple Documents"),
    ("predefined_process", "Subprocess"),
    ("manual_input", "Manual Input"),
    ("manual_operation", "Manual Operation"),
    ("preparation", "Preparation"),
    ("on_page_reference", "On-Page Reference"),
    ("off_page_reference", "Off-Page Reference"),
    ("database", "Database"),
    ("internal_storage", "Internal Storage"),
    ("delay", "Delay"),
    ("display", "Display"),
    ("summing_junction", "Summing Junction"),
    ("or", "Or"),
    ("decorative.star-5", "5-Point Star"),
    ("decorative.star-6", "6-Point Star"),
    ("decorative.star-8", "8-Point Star"),
    ("decorative.burst", "Burst"),
    ("decorative.heart", "Heart"),
    ("decorative.lightning-bolt", "Lightning Bolt"),
    ("decorative.cross", "Cross"),
    ("decorative.ribbon", "Up Ribbon"),
    ("arrows.right", "Right Arrow"),
    ("arrows.left", "Left Arrow"),
    ("arrows.up", "Up Arrow"),
    ("arrows.down", "Down Arrow"),
    ("arrows.left-right", "Left-Right Arrow"),
    ("arrows.up-down", "Up-Down Arrow"),
    ("arrows.four-way", "Four-Way Arrow"),
    ("arrows.bent", "Bent Arrow"),
    ("gane-sarson.interface", "Interface"),
    ("gane-sarson.process", "Process"),
    ("gane-sarson.data-store", "Data Store"),
    ("gane-sarson.data-flow", "Data Flow"),
    ("xfunc.swimlane", "Swimlane"),
    ("xfunc.separator", "Separator"),
    ("orgchart.executive", "Executive"),
    ("orgchart.manager", "Manager"),
    ("orgchart.position", "Position"),
    ("orgchart.assistant", "Assistant"),
    ("orgchart.consultant", "Consultant"),
    ("orgchart.vacancy", "Vacancy"),
    ("uml-class.class", "Class"),
    ("uml-class.interface", "Interface"),
    ("uml-class.enumeration", "Enumeration"),
    ("uml-class.package", "Package (expanded)"),
    ("uml-class.data-type", "Data Type"),
    ("uml-class.object", "Object"),
    ("uml-class.note", "Note"),
    ("uml-class.association", "Association"),
    ("uml-class.directed-association", "Directed Association"),
    ("uml-class.aggregation", "Aggregation"),
    ("uml-class.composition", "Composition"),
    ("uml-class.generalization", "Inheritance"),
    ("uml-class.realization", "Interface Realization"),
    ("uml-class.dependency", "Dependency"),
    ("uml-class.note-link", "Note Link"),
    ("uml-usecase.actor", "Actor"),
    ("uml-usecase.use-case", "Use Case"),
    ("uml-usecase.subject", "Subsystem"),
    ("uml-usecase.note", "Note"),
    ("uml-usecase.association", "Association"),
    ("uml-usecase.include", "Include"),
    ("uml-usecase.extend", "Extend"),
    ("uml-usecase.generalization", "Generalization"),
    ("uml-usecase.note-link", "Note Link"),
    ("uml-sequence.lifeline", "Object lifeline"),
    ("uml-sequence.actor-lifeline", "Actor lifeline"),
    ("uml-sequence.activation", "Activation"),
    ("uml-sequence.fragment", "Combined Fragment"),
    ("uml-sequence.destruction", "Destruction"),
    ("uml-sequence.operand-separator", "Operand Separator"),
    ("uml-sequence.interaction-use", "Interaction Use"),
    ("uml-sequence.note", "Note"),
    ("uml-sequence.message", "Message"),
    ("uml-sequence.async-message", "Asynchronous Message"),
    ("uml-sequence.reply-message", "Return Message"),
    ("uml-sequence.create-message", "Create Message"),
    ("uml-sequence.self-message", "Self Message"),
    ("uml-sequence.note-link", "Note Link"),
    ("bpmn.task", "Task"),
    ("bpmn.gateway", "Gateway"),
    ("bpmn.start-event", "Start Event"),
    ("bpmn.end-event", "End Event"),
    ("bpmn.intermediate-event", "Intermediate Event"),
    ("bpmn.sub-process", "Sub-Process"),
    ("bpmn.expanded-sub-process", "Expanded Sub-Process"),
    ("bpmn.call-activity", "Call Activity"),
    ("bpmn.data-object", "Data Object"),
    ("bpmn.data-store", "Data Store"),
    ("bpmn.message", "Message"),
    ("bpmn.group", "Group"),
    ("bpmn.text-annotation", "Text Annotation"),
    ("bpmn.pool", "Pool"),
    ("bpmn.lane", "Lane"),
    ("bpmn.sequence-flow", "Sequence Flow"),
    ("bpmn.message-flow", "Message Flow"),
    ("bpmn.association", "Association"),
    ("bpmn.data-association", "Data Association"),
    ("c4.person", "Person"),
    ("c4.software-system", "Software System"),
    ("c4.container", "Container"),
    ("c4.component", "Component"),
    ("c4.database-container", "Database Container"),
    ("c4.queue-container", "Queue Container"),
    ("c4.boundary", "Boundary"),
    ("c4.deployment-node", "Deployment Node"),
    ("c4.infrastructure-node", "Infrastructure Node"),
    ("c4.title", "Diagram Title"),
    ("c4.key", "Key"),
    ("c4.relationship", "Relationship"),
    ("network.router", "Router"),
    ("network.switch", "Switch"),
    ("network.firewall", "Firewall"),
    ("network.cloud", "Cloud"),
    ("network.wireless-access-point", "Wireless access point"),
    ("network.load-balancer", "Load Balancer"),
    ("network.modem", "Modem"),
    ("network.internet", "Internet"),
    ("network.ethernet", "Ethernet"),
    ("network.ring-network", "Ring network"),
    ("network.comm-link", "Comm-link"),
    ("network.link", "Network Link"),
    ("computers.laptop", "Laptop"),
    ("computers.storage", "Storage"),
    ("crows-foot.entity", "Entity"),
    ("crows-foot.entity-with-keys", "Entity with Keys"),
    ("crows-foot.note", "Note"),
    ("crows-foot.relationship", "Relationship"),
    ("crows-foot.one-to-one", "One to One"),
    ("crows-foot.one-to-many", "One to Many"),
    ("crows-foot.many-to-many", "Many to Many"),
    ("crows-foot.note-link", "Note Link"),
    ("chen.entity", "Entity"),
    ("chen.relationship", "Relationship"),
    ("chen.attribute", "Attribute"),
    ("chen.key-attribute", "Primary Key attribute"),
    ("chen.weak-entity", "Weak Entity"),
    ("chen.associative-entity", "Associative Entity"),
    ("chen.identifying-relationship", "Identifying Relationship"),
    ("chen.multivalued-attribute", "Multi-valued Attribute"),
    ("chen.derived-attribute", "Derived Attribute"),
    ("chen.link", "Relationship Connector"),
    ("chen.total-participation", "Total Participation"),
    ("embellishments.tide-spandrel", "Tide Spandrel"),
    ("embellishments.salt-stitch", "Salt Stitch"),
    ("embellishments.reed-rosette", "Reed Rosette"),
    ("embellishments.ink-weir", "Ink Weir"),
    ("embellishments.tern-flights", "Tern Flights"),
    ("embellishments.pebble-stop", "Pebble Stop"),
    ("embellishments.kelp-frond", "Kelp Frond"),
    ("embellishments.folio-seal", "Folio Seal"),
    ("embellishments.quay-knuckle", "Quay Knuckle"),
    ("embellishments.cairn-divider", "Cairn Divider"),
    ("embellishments.shell-fan", "Shell Fan"),
    ("embellishments.ledger-sprout", "Ledger Sprout"),
    ("embellishments.drift-knot", "Drift Knot"),
    ("embellishments.copper-wake", "Copper Wake"),
    ("embellishments.paper-burr", "Paper Burr"),
    ("embellishments.reef-compass", "Reef Compass"),
    ("embellishments.firth-hook", "Firth Hook"),
    ("embellishments.silt-chain", "Silt Chain"),
    ("embellishments.nacre-clasp", "Nacre Clasp"),
    ("embellishments.ledge-arcade", "Ledge Arcade"),
    ("embellishments.scree-cascade", "Scree Cascade"),
    ("embellishments.folio-wick", "Folio Wick"),
    ("embellishments.shale-hourglass", "Shale Hourglass"),
    ("embellishments.rush-weave", "Rush Weave"),
    ("embellishments.cove-transit", "Cove Transit"),
    ("embellishments.polder-ladder", "Polder Ladder"),
    ("embellishments.flint-suture", "Flint Suture"),
    ("embellishments.quill-comma", "Quill Comma"),
    ("embellishments.pebble-sill", "Pebble Sill"),
    ("embellishments.reed-shuttle", "Reed Shuttle"),
    ("embellishments.rill-meander", "Rill Meander"),
    ("embellishments.marsh-pod", "Marsh Pod"),
    ("embellishments.ink-comb", "Ink Comb"),
    ("embellishments.dune-keystone", "Dune Keystone"),
    ("embellishments.vellum-turn", "Vellum Turn"),
    ("embellishments.lichen-mosaic", "Lichen Mosaic"),
    ("embellishments.shoal-buoy", "Shoal Buoy"),
    ("embellishments.cairn-aperture", "Cairn Aperture"),
    ("embellishments.wren-tracks", "Wren Tracks"),
    ("embellishments.harbor-spool", "Harbor Spool"),
    ("embellishments.frost-panes", "Frost Panes"),
    ("line-end.filled-diamond", "Filled Diamond"),
    // DiaCraft's decorative line ends (`line_styles`), by the ids `shape.format` takes; their masters are built from the designs and are in no stencil.
    ("reed-spear", "Reed Spear"),
    ("silt-delta", "Silt Delta"),
    ("gull-fork", "Gull Fork"),
    ("barbed-tern", "Barbed Tern"),
    ("mica-seed", "Mica Seed"),
    ("kelp-eye", "Kelp Eye"),
    ("salt-pearl", "Salt Pearl"),
    ("tide-halo", "Tide Halo"),
    ("folio-stop", "Folio Stop"),
    ("reed-window", "Reed Window"),
    ("pier-gate", "Pier Gate"),
    ("firth-crowfoot", "Firth Crowfoot"),
    ("quill-barb", "Quill Barb"),
    ("low-skeg", "Low Skeg"),
    ("needle-twin", "Needle Twin"),
    ("mooring-pin", "Mooring Pin"),
    ("xylem-cross", "Xylem Cross"),
    ("anchor-tee", "Anchor Tee"),
    ("shell-crescent", "Shell Crescent"),
    ("slip-hook", "Slip Hook"),
    ("lentil-pair", "Lentil Pair"),
    ("cove-socket", "Cove Socket"),
    ("bracken-fan", "Bracken Fan"),
    ("salt-lantern", "Salt Lantern"),
    ("stair-beak", "Stair Beak"),
    ("twill-knot", "Twill Knot"),
    ("harbor-cleat", "Harbor Cleat"),
    ("pebble-nest", "Pebble Nest"),
    ("furled-sail", "Furled Sail"),
    ("cutwater-tip", "Cutwater Tip"),
];

/// `(stencil id, display name)` of every registered built-in stencil: [`STENCIL_NAMES`] and then each family's table.
#[cfg(feature = "stencil-tables")]
pub fn stencil_names() -> impl Iterator<Item = (&'static str, &'static str)> {
    STENCIL_NAMES.iter().chain(FAMILIES.iter().flat_map(|f| f.stencil_names)).copied()
}

/// `(master id, display name)` of every built-in master: [`MASTER_NAMES`] and then each family's table.
#[cfg(feature = "stencil-tables")]
pub fn master_names() -> impl Iterator<Item = (&'static str, &'static str)> {
    MASTER_NAMES.iter().chain(FAMILIES.iter().flat_map(|f| f.master_names)).copied()
}

/// The display name of the registered stencil `id` of [`STENCIL_NAMES`]; empty for an id the table lacks (a test holds every stencil to a name).
pub(super) const fn stencil(id: &str) -> &'static str {
    in_table(&STENCIL_NAMES, id)
}

/// The display name of the More Shapes folder `id`; empty for an id the table lacks (a test holds every folder to a name).
pub(super) const fn folder(id: &str) -> &'static str {
    in_table(&FOLDER_NAMES, id)
}

/// The display name of the built-in master `id` of [`MASTER_NAMES`]; empty for an id the table lacks (a test holds every master to a name).
pub(crate) const fn master(id: &str) -> &'static str {
    in_table(&MASTER_NAMES, id)
}

/// The name a table gives `id`, or nothing: a constant function, so that a specification of a stencil or a master reads its name when it is compiled. A family reads its own tables with it, which
/// costs the compiler the family's table alone.
#[allow(dead_code, reason = "the families read their own tables with it as they land")]
pub(crate) const fn in_table(mut table: &[(&str, &'static str)], id: &str) -> &'static str {
    while let [(key, name), rest @ ..] = table {
        if same(key.as_bytes(), id.as_bytes()) {
            return name;
        }
        table = rest;
    }
    ""
}

/// Whether two ids are the same bytes (`==` of texts is not a constant function).
const fn same(mut a: &[u8], mut b: &[u8]) -> bool {
    while let ([x, rest_a @ ..], [y, rest_b @ ..]) = (a, b) {
        if *x != *y {
            return false;
        }
        a = rest_a;
        b = rest_b;
    }
    a.is_empty() && b.is_empty()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::BTreeSet;

    use super::*;
    use crate::line_styles::END_DESIGNS;
    use crate::stencil::{MasterSpec, line_ends, registered};

    fn every_master() -> impl Iterator<Item = &'static MasterSpec> {
        registered().iter().flat_map(|stencil| stencil.masters()).chain(line_ends::MASTERS.iter())
    }

    /// The id and the name of every built-in master: those of the catalogue, and the decorative line ends, whose descriptors are no `MasterSpec`.
    fn every_id_and_name() -> impl Iterator<Item = (&'static str, &'static str)> {
        every_master().map(|m| (m.id, m.name)).chain(END_DESIGNS.iter().map(|d| (d.id, d.name)))
    }

    fn lookup(mut table: impl Iterator<Item = (&'static str, &'static str)>, id: &str) -> Option<&'static str> {
        table.find(|(key, _)| *key == id).map(|(_, name)| name)
    }

    #[test]
    fn every_stencil_and_master_takes_its_name_from_the_tables() {
        let stencils =
            registered().iter().filter(|s| lookup(stencil_names(), s.id) != Some(s.name)).map(|s| format!("NAME\tstencil\t{}\t{}", s.id, s.name));
        let masters = every_id_and_name()
            .filter(|(id, name)| lookup(master_names(), id) != Some(*name))
            .map(|(id, name)| format!("NAME\tmaster\t{id}\t{name}"));
        let missing: Vec<String> = stencils.chain(masters).collect();
        assert!(missing.is_empty(), "names that are not the tables':\n{}", missing.join("\n"));
    }

    #[test]
    fn the_tables_name_every_id_once_and_nothing_else() {
        let stencils: BTreeSet<&str> = registered().iter().map(|s| s.id).collect();
        let masters: BTreeSet<&str> = every_id_and_name().map(|(id, _)| id).collect();
        assert_eq!(masters.len(), every_id_and_name().count(), "two masters share an id");
        for (table, ids) in [(stencil_names().collect::<Vec<_>>(), stencils), (master_names().collect::<Vec<_>>(), masters)] {
            let keys: BTreeSet<&str> = table.iter().map(|(key, _)| *key).collect();
            assert_eq!(keys.len(), table.len(), "an id is named twice");
            assert_eq!(keys, ids);
            assert!(table.iter().all(|(_, name)| !name.trim().is_empty() && *name == name.trim()), "a name is blank or has blanks round it");
        }
    }

    #[test]
    fn the_folder_table_names_every_folder_once_and_nothing_else() {
        let ids: BTreeSet<&str> = crate::stencil::tree::FOLDERS.iter().map(|f| f.id).collect();
        let keys: BTreeSet<&str> = FOLDER_NAMES.iter().map(|(key, _)| *key).collect();
        assert_eq!(keys.len(), FOLDER_NAMES.len(), "an id is named twice");
        assert_eq!(keys, ids);
        assert!(FOLDER_NAMES.iter().all(|(_, name)| !name.trim().is_empty() && *name == name.trim()), "a name is blank or has blanks round it");
    }

    #[test]
    fn a_name_is_found_by_its_whole_id_only() {
        assert_eq!(in_table(&[("ab", "Both"), ("a", "One")], "a"), "One");
        assert_eq!(in_table(&[("ab", "Both")], "a"), "");
        assert_eq!(in_table(&[("a", "One")], "ab"), "");
    }
}
