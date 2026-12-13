//! The family of the UML, database and notation stencils (`/`): 170 masters in 17 stencils. Nine of the stencils are of the first batches and keep their ids,
//! series, ordinals and GUIDs (UML Class, UML Sequence, UML Use Case, UML Activity, UML State Machine, UML Component, Crow's Foot, Chen's and Gane-Sarson); eight are new (series 580 to 587: UML
//! Deployment, UML Communication, UML Database Notation, IDEF1X, Entity Relationship, Object Relational, Data Flow Diagram Shapes, Yourdon and Coad). Every figure is DiaCraft's own geometry,
//! written in code from the words of its spec (`draw.rs`); the observed facts are in `facts.rs`, what each master wears in `dresses.rs`, the descriptors of the new masters in `masters.rs`,
//! and what the catalogue knows of each master in `tables.rs` (all four generated from the specs, `work/gen.txt` of the task's run folder).
//!
//! * Our rule: DiaCraft takes the reference's names. A master of the first batches keeps its id, and the spec's id for it, the name it had and, where they differ,
//!   the reference's name find it too (`ALIASES`): Subject is Subsystem, Lifeline is Object lifeline, Reply Message is Return Message, Package is Package (expanded), Generalization is
//!   Inheritance, Realization is Interface Realization, Key Attribute is Primary Key attribute, Multivalued Attribute is Multi-valued Attribute, Link is Relationship Connector. A name another
//!   stencil shows (Package, Generalization, Lifeline, Link) finds the old master only in its own stencil.
//! * Our rule: Crow's Foot's Entity with Keys is folded into Entity: its old id and name drop an Entity, and its master stays, hidden, for the drawings that hold it.
//! * Our rule: UML Component and Deployment is two stencils, UML Component (`uml-component`, its id and series kept) and UML Deployment (`uml-deployment`, new).
//! * The masters the reference gives no connection points have none, and a connector glues to their outline; a drawing that holds the
//!   points an older DiaCraft master gave keeps them, since an instance keeps its master's cells as the drawing saved them.

use diacraft_doc::Shape;

use super::family::{Alias, Family};
use super::meta::Units;
use super::{MasterSpec, StencilSpec, tree};

pub(super) mod draw;
pub(super) mod dresses;
pub(super) mod facts;
#[cfg(test)]
mod fragnode_tests;
#[cfg(test)]
mod keywords_tests;
pub(super) mod look;
pub(super) mod masters;
pub(super) mod tables;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod words_tests;

/// The new stencils' display names.
const STENCIL_NAMES: [(&str, &str); 8] = [
    ("uml-deployment", "UML Deployment"),
    ("uml-communication", "UML Communication"),
    ("uml-database", "UML Database Notation"),
    ("idef1x", "IDEF1X Database Notation"),
    ("entity-relationship", "Entity Relationship"),
    ("object-relational", "Object Relational"),
    ("data-flow", "Data Flow Diagram Shapes"),
    ("yourdon-coad", "Yourdon and Coad Notation"),
];

const fn name_of(id: &str) -> &'static str {
    super::names::in_table(&STENCIL_NAMES, id)
}

/// The masters of the new stencils, in their order.
static UML_DEPLOYMENT: [MasterSpec; 21] = [
    masters::UML_DEPLOYMENT_NODE,
    masters::UML_DEPLOYMENT_NODE_INSTANCE,
    masters::UML_DEPLOYMENT_ARTIFACT,
    masters::UML_DEPLOYMENT_ARTIFACT_INSTANCE,
    masters::UML_DEPLOYMENT_DEPLOYMENT_SPEC,
    masters::UML_DEPLOYMENT_DEPLOYMENT_SPEC_INSTANCE,
    masters::UML_DEPLOYMENT_COMPONENT,
    masters::UML_DEPLOYMENT_COMPONENT_INSTANCE,
    masters::UML_DEPLOYMENT_PACKAGE,
    masters::UML_DEPLOYMENT_PROVIDED_INTERFACE,
    masters::UML_DEPLOYMENT_REQUIRED_INTERFACE,
    masters::UML_DEPLOYMENT_DIAGRAM_OVERVIEW,
    masters::UML_DEPLOYMENT_NOTE,
    masters::UML_DEPLOYMENT_ASSOCIATION,
    masters::UML_DEPLOYMENT_DIRECTED_ASSOCIATION,
    masters::UML_DEPLOYMENT_DEPENDENCY,
    masters::UML_DEPLOYMENT_AGGREGATION,
    masters::UML_DEPLOYMENT_COMPOSITION,
    masters::UML_DEPLOYMENT_MANIFEST,
    masters::UML_DEPLOYMENT_DEPLOY,
    masters::UML_DEPLOYMENT_COMPOSITE,
];

static UML_COMMUNICATION: [MasterSpec; 5] = [
    masters::UML_COMMUNICATION_LIFELINE,
    masters::UML_COMMUNICATION_ACTOR,
    masters::UML_COMMUNICATION_MESSAGE,
    masters::UML_COMMUNICATION_RETURN_MESSAGE,
    masters::UML_COMMUNICATION_DIAGRAM_OVERVIEW,
];

static UML_DATABASE: [MasterSpec; 5] = [
    masters::UML_DATABASE_ENTITY,
    masters::UML_DATABASE_PRIMARY_KEY_ATTRIBUTE,
    masters::UML_DATABASE_PRIMARY_KEY_SEPARATOR,
    masters::UML_DATABASE_ATTRIBUTE,
    masters::UML_DATABASE_RELATIONSHIP,
];

static IDEF1X: [MasterSpec; 5] = [
    masters::IDEF1X_ENTITY,
    masters::IDEF1X_PRIMARY_KEY_ATTRIBUTE,
    masters::IDEF1X_PRIMARY_KEY_SEPARATOR,
    masters::IDEF1X_ATTRIBUTE,
    masters::IDEF1X_RELATIONSHIP,
];

static ENTITY_RELATIONSHIP: [MasterSpec; 9] = [
    masters::ENTITY_RELATIONSHIP_ENTITY,
    masters::ENTITY_RELATIONSHIP_VIEW,
    masters::ENTITY_RELATIONSHIP_RELATIONSHIP,
    masters::ENTITY_RELATIONSHIP_CATEGORY,
    masters::ENTITY_RELATIONSHIP_PARENT_TO_CATEGORY,
    masters::ENTITY_RELATIONSHIP_CATEGORY_TO_CHILD,
    masters::ENTITY_RELATIONSHIP_DYNAMIC_CONNECTOR,
    masters::ENTITY_RELATIONSHIP_WATERMARK_TITLE,
    masters::ENTITY_RELATIONSHIP_TRACKING_TEXT,
];

static OBJECT_RELATIONAL: [MasterSpec; 10] = [
    masters::OBJECT_RELATIONAL_ENTITY,
    masters::OBJECT_RELATIONAL_RELATIONSHIP,
    masters::OBJECT_RELATIONAL_VIEW,
    masters::OBJECT_RELATIONAL_PARENT_TO_CATEGORY,
    masters::OBJECT_RELATIONAL_CATEGORY,
    masters::OBJECT_RELATIONAL_CATEGORY_TO_CHILD,
    masters::OBJECT_RELATIONAL_TABLE_INHERITANCE,
    masters::OBJECT_RELATIONAL_TYPE,
    masters::OBJECT_RELATIONAL_TYPE_INHERITANCE,
    masters::OBJECT_RELATIONAL_DYNAMIC_CONNECTOR,
];

static DATA_FLOW: [MasterSpec; 21] = [
    masters::DATA_FLOW_DATA_PROCESS,
    masters::DATA_FLOW_EXTERNAL_INTERACTOR,
    masters::DATA_FLOW_DATA_STORE,
    masters::DATA_FLOW_OBJECT,
    masters::DATA_FLOW_CENTER_TO_CENTER_1,
    masters::DATA_FLOW_CENTER_TO_CENTER_2,
    masters::DATA_FLOW_LOOP_ON_CENTER,
    masters::DATA_FLOW_LOOP_ON_CENTER_2,
    masters::DATA_FLOW_MULTIPLE_PROCESS,
    masters::DATA_FLOW_STATE,
    masters::DATA_FLOW_START_STATE,
    masters::DATA_FLOW_STOP_STATE,
    masters::DATA_FLOW_MULTI_STATE,
    masters::DATA_FLOW_STOP_STATE_2,
    masters::DATA_FLOW_ENTITY_RELATIONSHIP,
    masters::DATA_FLOW_OBJECT_CALLOUT,
    masters::DATA_FLOW_ENTITY_1,
    masters::DATA_FLOW_ENTITY_2,
    masters::DATA_FLOW_OVAL_PROCESS,
    masters::DATA_FLOW_OVAL_PROCESS_OFFSET,
    masters::DATA_FLOW_DYNAMIC_CONNECTOR,
];

static YOURDON_COAD: [MasterSpec; 4] = [
    masters::YOURDON_COAD_EXTERNAL_ENTITY,
    masters::YOURDON_COAD_EXTERNAL_ENTITY_WITH_ID,
    masters::YOURDON_COAD_DATA_PROCESS,
    masters::YOURDON_COAD_DATA_STORE,
];

static STENCILS: [StencilSpec; 8] = [
    // The reference's Quick Shapes.
    StencilSpec::closed("uml-deployment", name_of("uml-deployment"), &tree::SOFTWARE_SOFTWARE, &UML_DEPLOYMENT).quick(&[
        "uml-deployment.node",
        "uml-deployment.node-instance",
        "uml-deployment.artifact",
        "uml-deployment.artifact-instance",
    ]),
    StencilSpec::closed("uml-communication", name_of("uml-communication"), &tree::SOFTWARE_SOFTWARE, &UML_COMMUNICATION),
    StencilSpec::closed("uml-database", name_of("uml-database"), &tree::DATABASE, &UML_DATABASE),
    StencilSpec::closed("idef1x", name_of("idef1x"), &tree::DATABASE, &IDEF1X),
    // The reference's Quick Shapes.
    StencilSpec::closed("entity-relationship", name_of("entity-relationship"), &tree::DATABASE, &ENTITY_RELATIONSHIP)
        .quick(&["entity-relationship.entity", "entity-relationship.relationship"]),
    StencilSpec::closed("object-relational", name_of("object-relational"), &tree::DATABASE, &OBJECT_RELATIONAL)
        .quick(&["object-relational.entity", "object-relational.relationship"]),
    // The reference's Quick Shapes.
    StencilSpec::closed("data-flow", name_of("data-flow"), &tree::SOFTWARE_SOFTWARE, &DATA_FLOW).quick(&[
        "data-flow.data-process",
        "data-flow.external-interactor",
        "data-flow.data-store",
        "data-flow.object",
        "data-flow.center-to-center-1",
        "data-flow.center-to-center-2",
        "data-flow.loop-on-center",
        "data-flow.loop-on-center-2",
    ]),
    StencilSpec::closed("yourdon-coad", name_of("yourdon-coad"), &tree::SOFTWARE_SOFTWARE, &YOURDON_COAD),
];

/// The names a master is found by besides its own.
static ALIASES: [Alias; 23] = [
    // The specs' ids of the masters that keep their own.
    Alias::id("uml-class.package-expanded", "uml-class.package"),
    Alias::id("uml-class.inheritance", "uml-class.generalization"),
    Alias::id("uml-class.interface-realization", "uml-class.realization"),
    Alias::id("uml-usecase.subsystem", "uml-usecase.subject"),
    Alias::id("uml-sequence.object-lifeline", "uml-sequence.lifeline"),
    Alias::id("uml-sequence.asynchronous-message", "uml-sequence.async-message"),
    Alias::id("uml-sequence.return-message", "uml-sequence.reply-message"),
    Alias::id("chen.primary-key-attribute", "chen.key-attribute"),
    Alias::id("chen.multi-valued-attribute", "chen.multivalued-attribute"),
    Alias::id("chen.relationship-connector", "chen.link"),
    // The names the masters had.
    Alias::name("Package", "uml-class.package").in_stencil("uml-class"),
    Alias::name("Generalization", "uml-class.generalization").in_stencil("uml-class"),
    Alias::name("Realization", "uml-class.realization"),
    Alias::name("Subject", "uml-usecase.subject"),
    Alias::name("Lifeline", "uml-sequence.lifeline").in_stencil("uml-sequence"),
    Alias::name("Reply Message", "uml-sequence.reply-message"),
    Alias::name("Key Attribute", "chen.key-attribute"),
    Alias::name("Multivalued Attribute", "chen.multivalued-attribute"),
    Alias::name("Link", "chen.link").in_stencil("chen"),
    // Entity with Keys is Entity's now; its master stays for the drawings that hold it, hidden.
    Alias::id("crows-foot.entity-with-keys", "crows-foot.entity"),
    Alias::name("Entity with Keys", "crows-foot.entity"),
    // UML Component and Deployment's planned Manifestation and Deployment are the reference's Manifest and Deploy.
    Alias::name("Manifestation", "uml-deployment.manifest"),
    Alias::name("Deployment", "uml-deployment.deploy"),
];

/// Draws a master of the family over its descriptor's placeholder.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    draw::finish(spec, units, shape);
}

pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &tables::MASTER_NAMES,
    series: &[
        ("uml-deployment", 580),
        ("uml-communication", 581),
        ("uml-database", 582),
        ("idef1x", 583),
        ("entity-relationship", 584),
        ("object-relational", 585),
        ("data-flow", 586),
        ("yourdon-coad", 587),
    ],
    stencil_aliases: &[("UML Component and Deployment", "uml-component")],
    catalog: &tables::CATALOG,
    aliases: &ALIASES,
    keywords: tables::words,
    finish: Some(finish),
    ..Family::EMPTY
};
