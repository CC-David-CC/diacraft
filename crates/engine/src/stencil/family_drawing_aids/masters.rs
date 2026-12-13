//! The descriptors and the catalogue of the masters of the Drawing Aids stencils: ids, names, identities, drop sizes, connection points, Shape Data, menu rows, layers and patterns.
//!
//! **Generated** by the run folder's `work/gen.txt` from the order tables (S-R6) and the fields M1 to M14 of the ten Extras specs: do not edit by hand; run the generator and `cargo fmt`.

#![allow(clippy::approx_constant, reason = "the specs' rounded shares are written as they record them")]

use super::{FIGURE, LINE, PLAIN};
use crate::draw::actions::{Behaviour, Dialog, Literal, Local};
use crate::stencil::dress::{Dress, FieldDef, FieldKind, TextSpec};
use crate::stencil::family::{Alias, Member};
use crate::stencil::meta::{ActionRow, Catalog, LineMode, Pattern, Points, Size, Sizes, Tiling, UserRow, UserValue, mm};
use crate::stencil::{MasterSpec, More, names, pt};

static CAT_ANNOTATIONS_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.36, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowBox", "Show Box").does(Behaviour::Toggle { cell: Local::User("ShowBox") })],
    user: &[UserRow { name: "ShowBox", value: UserValue::Formula("0") }],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.36, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowBox", "Show Box").does(Behaviour::Toggle { cell: Local::User("ShowBox") })],
    user: &[UserRow { name: "ShowBox", value: UserValue::Formula("0") }],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.36, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowBox", "Show Box").does(Behaviour::Toggle { cell: Local::User("ShowBox") })],
    user: &[UserRow { name: "ShowBox", value: UserValue::Formula("0") }],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_05: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_06: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_07: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 5.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 5.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_09: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_11: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_12: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 5.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_13: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_14: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("HideBottomArrow", "Hide Bottom Arrow")],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_15: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("HideBottomArrow", "Hide Bottom Arrow")],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_16: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("HideBottomArrow", "Hide Bottom Arrow")],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_17: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("ShowTopOnly", "Show Top Only").does(Behaviour::Choose { cell: Local::User("Ends"), value: Literal::Number(1.0) }),
        ActionRow::new("ShowBottomOnly", "Show Bottom Only").does(Behaviour::Choose { cell: Local::User("Ends"), value: Literal::Number(2.0) }),
        ActionRow::new("ShowBothEnds", "Show Both Ends").checked().does(Behaviour::Choose { cell: Local::User("Ends"), value: Literal::Number(0.0) }),
    ],
    user: &[UserRow { name: "Ends", value: UserValue::Formula("0.0") }],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_18: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("ShowTopOnly", "Show Top Only").does(Behaviour::Choose { cell: Local::User("Ends"), value: Literal::Number(1.0) }),
        ActionRow::new("ShowBottomOnly", "Show Bottom Only").does(Behaviour::Choose { cell: Local::User("Ends"), value: Literal::Number(2.0) }),
        ActionRow::new("ShowBothEnds", "Show Both Ends").checked().does(Behaviour::Choose { cell: Local::User("Ends"), value: Literal::Number(0.0) }),
    ],
    user: &[UserRow { name: "Ends", value: UserValue::Formula("0.0") }],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_19: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("ShowTopOnly", "Show Top Only").does(Behaviour::Choose { cell: Local::User("Ends"), value: Literal::Number(1.0) }),
        ActionRow::new("ShowBottomOnly", "Show Bottom Only").does(Behaviour::Choose { cell: Local::User("Ends"), value: Literal::Number(2.0) }),
        ActionRow::new("ShowBothEnds", "Show Both Ends").checked().does(Behaviour::Choose { cell: Local::User("Ends"), value: Literal::Number(0.0) }),
        ActionRow::new("AlternateSymbol", "Alternate Symbol"),
    ],
    user: &[UserRow { name: "Ends", value: UserValue::Formula("0.0") }],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_20: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_21: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 9.28)) },
    data: &[],
    actions: &[ActionRow::new("ShowTextOutlines", "Show Text Outlines")],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_22: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 10.89)) },
    data: &[],
    actions: &[ActionRow::new("HideCrossbar", "Hide Crossbar")],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_23: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 2.5)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_24: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_25: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_26: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_27: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_28: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static DRESS_ANNOTATIONS_29: Dress = Dress { data: &[], text: TextSpec::Fields(&super::annotations::SCALE), ..Dress::NONE };
static MORE_ANNOTATIONS_29: More = More { dress: Some(&DRESS_ANNOTATIONS_29), hidden: false, brings: &[] };
static CAT_ANNOTATIONS_29: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.0, 10.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static DRESS_ANNOTATIONS_30: Dress = Dress { data: &[], text: TextSpec::Fields(&super::annotations::SCALE_BAR), ..Dress::NONE };
static MORE_ANNOTATIONS_30: More = More { dress: Some(&DRESS_ANNOTATIONS_30), hidden: false, brings: &[] };
static CAT_ANNOTATIONS_30: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 5.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowUnits", "Show Units")],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_31: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(80.0, 50.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_32: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_33: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_34: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_35: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_36: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 10.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_37: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_38: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_ANNOTATIONS_39: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.36, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Annotations"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};

/// The masters of `annotations`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static ANNOTATIONS: [MasterSpec; 39] = [
    MasterSpec { id: "annotations.callout-curved", name: names::in_table(&NAMES, "annotations.callout-curved"), width: 1.3921259842519687, height: 0.0, identity: (720, 1), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.callout-bent", name: names::in_table(&NAMES, "annotations.callout-bent"), width: 1.3921259842519687, height: 0.0, identity: (720, 2), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.callout-straight", name: names::in_table(&NAMES, "annotations.callout-straight"), width: 1.3921259842519687, height: 0.0, identity: (720, 3), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.circle-callout", name: names::in_table(&NAMES, "annotations.circle-callout"), width: 0.3937007874015748, height: 0.0, identity: (720, 4), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.oval-callout", name: names::in_table(&NAMES, "annotations.oval-callout"), width: 1.1133858267716537, height: 0.0, identity: (720, 5), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.box-callout", name: names::in_table(&NAMES, "annotations.box-callout"), width: 1.1133858267716537, height: 0.0, identity: (720, 6), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.12pt-text", name: names::in_table(&NAMES, "annotations.12pt-text"), width: 0.3937007874015748, height: 0.1968503937007874, identity: (720, 7), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.8pt-text", name: names::in_table(&NAMES, "annotations.8pt-text"), width: 0.29527559055118113, height: 0.1968503937007874, identity: (720, 8), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.6pt-text", name: names::in_table(&NAMES, "annotations.6pt-text"), width: 0.1968503937007874, height: 0.1968503937007874, identity: (720, 9), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.5-ruled-column", name: names::in_table(&NAMES, "annotations.5-ruled-column"), width: 1.1811023622047245, height: 0.984251968503937, identity: (720, 10), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.15-ruled-column", name: names::in_table(&NAMES, "annotations.15-ruled-column"), width: 1.1811023622047245, height: 0.984251968503937, identity: (720, 11), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.info-line", name: names::in_table(&NAMES, "annotations.info-line"), width: 1.968503937007874, height: 0.1968503937007874, identity: (720, 12), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.break-line", name: names::in_table(&NAMES, "annotations.break-line"), width: 1.968503937007874, height: 0.0, identity: (720, 13), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.section-1", name: names::in_table(&NAMES, "annotations.section-1"), width: 1.968503937007874, height: 0.0, identity: (720, 14), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.section-2", name: names::in_table(&NAMES, "annotations.section-2"), width: 1.968503937007874, height: 0.0, identity: (720, 15), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.section-3", name: names::in_table(&NAMES, "annotations.section-3"), width: 1.968503937007874, height: 0.0, identity: (720, 16), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-plane-site", name: names::in_table(&NAMES, "annotations.reference-plane-site"), width: 0.984251968503937, height: 0.0, identity: (720, 17), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-plane-1", name: names::in_table(&NAMES, "annotations.reference-plane-1"), width: 0.984251968503937, height: 0.0, identity: (720, 18), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-plane-2", name: names::in_table(&NAMES, "annotations.reference-plane-2"), width: 0.984251968503937, height: 0.0, identity: (720, 19), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.benchmark", name: names::in_table(&NAMES, "annotations.benchmark"), width: 0.984251968503937, height: 0.0, identity: (720, 20), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.level", name: names::in_table(&NAMES, "annotations.level"), width: 0.1968503937007874, height: 0.3653543307086614, identity: (720, 21), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.datum", name: names::in_table(&NAMES, "annotations.datum"), width: 0.1968503937007874, height: 0.428740157480315, identity: (720, 22), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.ceiling", name: names::in_table(&NAMES, "annotations.ceiling"), width: 0.1968503937007874, height: 0.0984251968503937, identity: (720, 23), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.north-arrow-1", name: names::in_table(&NAMES, "annotations.north-arrow-1"), width: 0.5905511811023623, height: 0.5905511811023623, identity: (720, 24), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.north-arrow-2", name: names::in_table(&NAMES, "annotations.north-arrow-2"), width: 0.5905511811023623, height: 0.5905511811023623, identity: (720, 25), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.north-arrow-3", name: names::in_table(&NAMES, "annotations.north-arrow-3"), width: 0.5905511811023623, height: 0.5905511811023623, identity: (720, 26), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.north-arrow-4", name: names::in_table(&NAMES, "annotations.north-arrow-4"), width: 0.5905511811023623, height: 0.5905511811023623, identity: (720, 27), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.north-arrow-5", name: names::in_table(&NAMES, "annotations.north-arrow-5"), width: 0.5905511811023623, height: 0.5905511811023623, identity: (720, 28), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.drawing-scale", name: names::in_table(&NAMES, "annotations.drawing-scale"), width: 1.3779527559055118, height: 0.3937007874015748, identity: (720, 29), outline: FIGURE, points: &[], more: &MORE_ANNOTATIONS_29 },
    MasterSpec { id: "annotations.scale-symbol", name: names::in_table(&NAMES, "annotations.scale-symbol"), width: 1.968503937007874, height: 0.1968503937007874, identity: (720, 30), outline: FIGURE, points: &[], more: &MORE_ANNOTATIONS_30 },
    MasterSpec { id: "annotations.revision-cloud", name: names::in_table(&NAMES, "annotations.revision-cloud"), width: 3.1496062992125986, height: 1.968503937007874, identity: (720, 31), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.note-symbol", name: names::in_table(&NAMES, "annotations.note-symbol"), width: 0.3937007874015748, height: 0.3937007874015748, identity: (720, 32), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-triangle", name: names::in_table(&NAMES, "annotations.reference-triangle"), width: 0.3937007874015748, height: 0.3937007874015748, identity: (720, 33), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-rectangle", name: names::in_table(&NAMES, "annotations.reference-rectangle"), width: 0.3937007874015748, height: 0.3937007874015748, identity: (720, 34), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-hexagon", name: names::in_table(&NAMES, "annotations.reference-hexagon"), width: 0.3937007874015748, height: 0.3937007874015748, identity: (720, 35), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-oval", name: names::in_table(&NAMES, "annotations.reference-oval"), width: 0.5905511811023623, height: 0.3937007874015748, identity: (720, 36), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-circle", name: names::in_table(&NAMES, "annotations.reference-circle"), width: 0.3937007874015748, height: 0.3937007874015748, identity: (720, 37), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-callout-1", name: names::in_table(&NAMES, "annotations.reference-callout-1"), width: 0.5905511811023623, height: 0.0, identity: (720, 38), outline: LINE, points: &[], more: &PLAIN },
    MasterSpec { id: "annotations.reference-callout-2", name: names::in_table(&NAMES, "annotations.reference-callout-2"), width: 1.3921259842519687, height: 0.0, identity: (720, 39), outline: LINE, points: &[], more: &PLAIN },
];

static CAT_BANNERS_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(51.0, 26.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(44.0, 21.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(76.83, 22.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_05: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 21.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_06: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(6),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_07: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(6),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 45.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_09: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(46.0, 14.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.8, 18.37)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_11: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(51.09, 23.64)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_12: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(92.0, 12.98)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_13: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(139.0, 31.05)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_14: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(103.0, 51.85)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_15: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(84.79, 46.97)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_16: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(92.1, 46.71)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_17: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(90.0, 40.36)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_18: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(105.0, 20.89)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_19: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(75.02, 23.43)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_20: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(99.09, 25.12)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_21: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(99.09, 37.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_22: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(73.67, 31.89)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_23: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(74.0, 32.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_BANNERS_24: [FieldDef; 1] = [FieldDef { row: "Month", label: "Month", kind: FieldKind::String, value: "0", prompt: "" }];
static DRESS_BANNERS_24: Dress = Dress { data: &DATA_BANNERS_24, text: TextSpec::None, ..Dress::NONE };
static MORE_BANNERS_24: More = More { dress: Some(&DRESS_BANNERS_24), hidden: false, brings: &[] };
static CAT_BANNERS_24: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(78.14, 26.0)) },
    data: &DATA_BANNERS_24,
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_25: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(136.63, 24.27)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_BANNERS_26: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.49, 23.43)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};

/// The masters of `banners`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static BANNERS: [MasterSpec; 26] = [
    MasterSpec { id: "banners.rolled-ribbon", name: names::in_table(&NAMES, "banners.rolled-ribbon"), width: 1.968503937007874, height: 0.984251968503937, identity: (721, 1), outline: FIGURE, points: &[pt(0.0, 0.85, 0.0, 0.0), pt(1.0, 0.85, 0.0, 0.0), pt(0.0, 0.15, 0.0, 0.0), pt(1.0, 0.15, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.double-folded-ribbon", name: names::in_table(&NAMES, "banners.double-folded-ribbon"), width: 2.0078740157480315, height: 1.0236220472440944, identity: (721, 2), outline: FIGURE, points: &[pt(1.0, 0.83, 0.0, 0.0), pt(0.0, 0.83, 0.0, 0.0), pt(0.0, 0.2, 0.0, 0.0), pt(1.0, 0.2, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.single-folded-ribbon", name: names::in_table(&NAMES, "banners.single-folded-ribbon"), width: 1.7322834645669292, height: 0.8267716535433072, identity: (721, 3), outline: FIGURE, points: &[pt(0.0, 0.8, 0.0, 0.0), pt(1.0, 0.8, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(1.0, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.up-ribbon", name: names::in_table(&NAMES, "banners.up-ribbon"), width: 3.0248031496062993, height: 0.8661417322834646, identity: (721, 4), outline: FIGURE, points: &[pt(0.5, 1.0, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.badge-ribbon", name: names::in_table(&NAMES, "banners.badge-ribbon"), width: 1.968503937007874, height: 0.8267716535433072, identity: (721, 5), outline: FIGURE, points: &[pt(1.0, 0.81, 0.0, 0.0), pt(1.0, 0.19, 0.0, 0.0), pt(0.035, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.circular-banner-1", name: names::in_table(&NAMES, "banners.circular-banner-1"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (721, 6), outline: FIGURE, points: &[pt(0.5, 1.0, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.055, 0.28, 0.0, 0.0), pt(0.945, 0.28, 0.0, 0.0), pt(0.055, 0.74, 0.0, 0.0), pt(0.945, 0.74, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.circular-banner-2", name: names::in_table(&NAMES, "banners.circular-banner-2"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (721, 7), outline: FIGURE, points: &[pt(0.5, 1.0, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.055, 0.28, 0.0, 0.0), pt(0.945, 0.28, 0.0, 0.0), pt(0.055, 0.74, 0.0, 0.0), pt(0.945, 0.74, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.vertical-banner", name: names::in_table(&NAMES, "banners.vertical-banner"), width: 0.7874015748031497, height: 1.7716535433070868, identity: (721, 8), outline: FIGURE, points: &[pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.rounded-rectangle-banner-1", name: names::in_table(&NAMES, "banners.rounded-rectangle-banner-1"), width: 1.8110236220472442, height: 0.5511811023622047, identity: (721, 9), outline: FIGURE, points: &[pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.rounded-rectangle-banner-2", name: names::in_table(&NAMES, "banners.rounded-rectangle-banner-2"), width: 2.0, height: 0.723228346456693, identity: (721, 10), outline: FIGURE, points: &[pt(0.5, 0.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.company-name", name: names::in_table(&NAMES, "banners.company-name"), width: 2.011417322834646, height: 0.9307086614173229, identity: (721, 11), outline: FIGURE, points: &[pt(0.5, 1.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.quoted-text", name: names::in_table(&NAMES, "banners.quoted-text"), width: 3.6220472440944884, height: 0.5110236220472442, identity: (721, 12), outline: FIGURE, points: &[pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.paragraph-text-1", name: names::in_table(&NAMES, "banners.paragraph-text-1"), width: 5.47244094488189, height: 1.2224409448818898, identity: (721, 13), outline: FIGURE, points: &[pt(0.5, 0.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.paragraph-text-2", name: names::in_table(&NAMES, "banners.paragraph-text-2"), width: 4.05511811023622, height: 2.0413385826771657, identity: (721, 14), outline: FIGURE, points: &[pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.bulleted-text", name: names::in_table(&NAMES, "banners.bulleted-text"), width: 3.3381889763779533, height: 1.8492125984251968, identity: (721, 15), outline: FIGURE, points: &[pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.numbered-text", name: names::in_table(&NAMES, "banners.numbered-text"), width: 3.6259842519685037, height: 1.8389763779527561, identity: (721, 16), outline: FIGURE, points: &[pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.title-block", name: names::in_table(&NAMES, "banners.title-block"), width: 3.5433070866141736, height: 1.588976377952756, identity: (721, 17), outline: FIGURE, points: &[pt(0.5, 0.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.title-and-description-block", name: names::in_table(&NAMES, "banners.title-and-description-block"), width: 4.133858267716536, height: 0.8224409448818898, identity: (721, 18), outline: FIGURE, points: &[pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.title-and-sub-title-block-1", name: names::in_table(&NAMES, "banners.title-and-sub-title-block-1"), width: 2.953543307086614, height: 0.9224409448818898, identity: (721, 19), outline: FIGURE, points: &[pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.title-and-sub-title-block-2", name: names::in_table(&NAMES, "banners.title-and-sub-title-block-2"), width: 3.901181102362205, height: 0.988976377952756, identity: (721, 20), outline: FIGURE, points: &[pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.title-and-sub-title-block-3", name: names::in_table(&NAMES, "banners.title-and-sub-title-block-3"), width: 3.901181102362205, height: 1.4566929133858268, identity: (721, 21), outline: FIGURE, points: &[pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.title-and-sub-title-block-4", name: names::in_table(&NAMES, "banners.title-and-sub-title-block-4"), width: 2.9003937007874017, height: 1.255511811023622, identity: (721, 22), outline: FIGURE, points: &[pt(0.5, 0.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.title-and-sub-title-block-5", name: names::in_table(&NAMES, "banners.title-and-sub-title-block-5"), width: 2.9133858267716537, height: 1.2598425196850394, identity: (721, 23), outline: FIGURE, points: &[pt(0.5, 1.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.date-block-1", name: names::in_table(&NAMES, "banners.date-block-1"), width: 3.0763779527559056, height: 1.0236220472440944, identity: (721, 24), outline: FIGURE, points: &[pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0)], more: &MORE_BANNERS_24 },
    MasterSpec { id: "banners.date-block-2", name: names::in_table(&NAMES, "banners.date-block-2"), width: 5.379133858267717, height: 0.955511811023622, identity: (721, 25), outline: FIGURE, points: &[pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "banners.signature-block", name: names::in_table(&NAMES, "banners.signature-block"), width: 1.6728346456692915, height: 0.9224409448818898, identity: (721, 26), outline: FIGURE, points: &[pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0)], more: &PLAIN },
];

static CAT_LINE_PATTERNS_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(70.0, 70.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(179.39, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(90.49, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(357.19, 1.69)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_05: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(203.2, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_06: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(101.6, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_07: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(406.4, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(101.6, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_09: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.8, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(203.2, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_11: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(76.2, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_12: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(38.1, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_13: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(152.4, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_14: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(127.0, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_15: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(63.5, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_16: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(254.0, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_17: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.8, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_18: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.4, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_19: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(101.6, 1.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_20: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(31.75, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_21: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.88, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_22: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(63.5, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_23: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(254.0, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_24: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(127.0, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};
static CAT_LINE_PATTERNS_25: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(381.0, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Line { mode: LineMode::Deformed, scaled: false }),
    ..Catalog::NONE
};

/// The masters of `line-patterns`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static LINE_PATTERNS: [MasterSpec; 25] = [
    MasterSpec { id: "line-patterns.pattern-help", name: names::in_table(&NAMES, "line-patterns.pattern-help"), width: 2.7559055118110236, height: 2.7559055118110236, identity: (722, 1), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.border", name: names::in_table(&NAMES, "line-patterns.border"), width: 7.0625984251968505, height: 0.07047244094488189, identity: (722, 2), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.border2", name: names::in_table(&NAMES, "line-patterns.border2"), width: 3.5625984251968505, height: 0.07047244094488189, identity: (722, 3), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.borderx2", name: names::in_table(&NAMES, "line-patterns.borderx2"), width: 14.062598425196851, height: 0.06653543307086614, identity: (722, 4), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.center", name: names::in_table(&NAMES, "line-patterns.center"), width: 8.0, height: 0.0625984251968504, identity: (722, 5), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.center2", name: names::in_table(&NAMES, "line-patterns.center2"), width: 4.0, height: 0.0625984251968504, identity: (722, 6), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.centerx2", name: names::in_table(&NAMES, "line-patterns.centerx2"), width: 16.0, height: 0.0625984251968504, identity: (722, 7), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dashdot", name: names::in_table(&NAMES, "line-patterns.dashdot"), width: 4.0, height: 0.07047244094488189, identity: (722, 8), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dashdot2", name: names::in_table(&NAMES, "line-patterns.dashdot2"), width: 2.0, height: 0.07047244094488189, identity: (722, 9), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dashdotx2", name: names::in_table(&NAMES, "line-patterns.dashdotx2"), width: 8.0, height: 0.07047244094488189, identity: (722, 10), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dashed", name: names::in_table(&NAMES, "line-patterns.dashed"), width: 3.0000000000000004, height: 0.0625984251968504, identity: (722, 11), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dashed2", name: names::in_table(&NAMES, "line-patterns.dashed2"), width: 1.5000000000000002, height: 0.0625984251968504, identity: (722, 12), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dashedx2", name: names::in_table(&NAMES, "line-patterns.dashedx2"), width: 6.000000000000001, height: 0.0625984251968504, identity: (722, 13), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.divide", name: names::in_table(&NAMES, "line-patterns.divide"), width: 5.0, height: 0.07047244094488189, identity: (722, 14), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.divide2", name: names::in_table(&NAMES, "line-patterns.divide2"), width: 2.5, height: 0.07047244094488189, identity: (722, 15), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dividex2", name: names::in_table(&NAMES, "line-patterns.dividex2"), width: 10.0, height: 0.07047244094488189, identity: (722, 16), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dot", name: names::in_table(&NAMES, "line-patterns.dot"), width: 2.0, height: 0.07047244094488189, identity: (722, 17), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dot2", name: names::in_table(&NAMES, "line-patterns.dot2"), width: 1.0, height: 0.07047244094488189, identity: (722, 18), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.dotx2", name: names::in_table(&NAMES, "line-patterns.dotx2"), width: 4.0, height: 0.07047244094488189, identity: (722, 19), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.hidden", name: names::in_table(&NAMES, "line-patterns.hidden"), width: 1.25, height: 0.0625984251968504, identity: (722, 20), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.hidden2", name: names::in_table(&NAMES, "line-patterns.hidden2"), width: 0.6251968503937009, height: 0.0625984251968504, identity: (722, 21), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.hiddenx2", name: names::in_table(&NAMES, "line-patterns.hiddenx2"), width: 2.5, height: 0.0625984251968504, identity: (722, 22), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.phantom", name: names::in_table(&NAMES, "line-patterns.phantom"), width: 10.0, height: 0.0625984251968504, identity: (722, 23), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.phantom2", name: names::in_table(&NAMES, "line-patterns.phantom2"), width: 5.0, height: 0.0625984251968504, identity: (722, 24), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "line-patterns.phantomx2", name: names::in_table(&NAMES, "line-patterns.phantomx2"), width: 15.0, height: 0.0625984251968504, identity: (722, 25), outline: FIGURE, points: &[], more: &PLAIN },
];

static CAT_FILL_SCALED_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(77.0, 77.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_FILL_SCALED_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(203.2, 135.48)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }),
    ..Catalog::NONE
};
static CAT_FILL_SCALED_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(203.2, 135.48)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }),
    ..Catalog::NONE
};
static CAT_FILL_SCALED_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(287.45, 143.69)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }),
    ..Catalog::NONE
};
static CAT_FILL_SCALED_05: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 8.066, height: 5.8 }, metric: mm(204.88, 147.32) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }),
    ..Catalog::NONE
};
static CAT_FILL_SCALED_06: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 8.0, height: 5.28 }, metric: mm(203.2, 134.11) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }),
    ..Catalog::NONE
};
static CAT_FILL_SCALED_07: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(406.4, 406.4)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }),
    ..Catalog::NONE
};
static CAT_FILL_SCALED_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(406.4, 406.4)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }),
    ..Catalog::NONE
};
static CAT_FILL_SCALED_09: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(203.2, 406.4)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }),
    ..Catalog::NONE
};
static CAT_FILL_SCALED_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(863.6, 1219.2)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: true }),
    ..Catalog::NONE
};

/// The masters of `fill-patterns-scaled`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static FILL_SCALED: [MasterSpec; 10] = [
    MasterSpec { id: "fill-patterns-scaled.pattern-help", name: names::in_table(&NAMES, "fill-patterns-scaled.pattern-help"), width: 3.0314960629921264, height: 3.0314960629921264, identity: (723, 1), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-scaled.brick-running-bond", name: names::in_table(&NAMES, "fill-patterns-scaled.brick-running-bond"), width: 8.0, height: 5.333858267716535, identity: (723, 2), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-scaled.brick-english-bond", name: names::in_table(&NAMES, "fill-patterns-scaled.brick-english-bond"), width: 8.0, height: 5.333858267716535, identity: (723, 3), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-scaled.herringbone-brick", name: names::in_table(&NAMES, "fill-patterns-scaled.herringbone-brick"), width: 11.316929133858268, height: 5.657086614173228, identity: (723, 4), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-scaled.brick", name: names::in_table(&NAMES, "fill-patterns-scaled.brick"), width: 8.066141732283464, height: 5.8, identity: (723, 5), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-scaled.brick-and-stone", name: names::in_table(&NAMES, "fill-patterns-scaled.brick-and-stone"), width: 8.0, height: 5.279921259842521, identity: (723, 6), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-scaled.block-8x16-stretcher-bond", name: names::in_table(&NAMES, "fill-patterns-scaled.block-8x16-stretcher-bond"), width: 16.0, height: 16.0, identity: (723, 7), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-scaled.block-8x16-with-joints", name: names::in_table(&NAMES, "fill-patterns-scaled.block-8x16-with-joints"), width: 16.0, height: 16.0, identity: (723, 8), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-scaled.block-8x8", name: names::in_table(&NAMES, "fill-patterns-scaled.block-8x8"), width: 8.0, height: 16.0, identity: (723, 9), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-scaled.roof-shakes", name: names::in_table(&NAMES, "fill-patterns-scaled.roof-shakes"), width: 34.0, height: 48.00000000000001, identity: (723, 10), outline: FIGURE, points: &[], more: &PLAIN },
];

static CAT_FILL_UNSCALED_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(70.0, 70.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.49, 4.49)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(13.46, 13.46)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(8.98, 8.98)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_05: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(26.92, 26.92)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_06: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.88, 7.87)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_07: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.88, 7.87)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.49, 4.49)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_09: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(17.96, 17.96)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.32, 6.77)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_11: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.32, 6.77)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_12: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 3.17)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_13: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.35, 3.17)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_14: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 12.7)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_15: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.08, 5.08)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_16: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 22.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_17: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 1.3 }, metric: mm(9.52, 16.5) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_18: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.48, 52.79)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_19: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.35, 6.35)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_20: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.35, 6.35)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_21: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.4, 25.4)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_22: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(19.05, 11.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_23: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.52, 5.5)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_24: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.57, 28.57)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_25: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.145, height: 0.25 }, metric: mm(3.68, 6.35) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_26: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.17, 0.8)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_27: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(38.1, 38.1)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_28: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(0.82, 1.61)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_29: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.4, 25.4)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_30: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.78, 3.17)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_31: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(4.49, 4.49)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_32: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(19.05, 3.97)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_33: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.35, 1.59)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_34: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.5, height: 0.5 }, metric: mm(12.7, 12.7) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_35: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.625, height: 0.1875 }, metric: mm(15.88, 4.76) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_36: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(13.36, 12.66)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_37: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(3.35, 3.35)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_38: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.35, 6.35)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_39: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 6.35)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_40: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.35, 3.17)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_41: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(26.2, 25.4)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_42: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 0.5, height: 0.5 }, metric: mm(12.7, 12.7) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_43: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.92, 35.92)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_44: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.4, 44.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_45: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(19.3, 6.6)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};
static CAT_FILL_UNSCALED_46: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(75.43, 76.47)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: Some(Pattern::Fill { tiling: Tiling::Repeat, scaled: false }),
    ..Catalog::NONE
};

/// The masters of `fill-patterns-unscaled`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static FILL_UNSCALED: [MasterSpec; 46] = [
    MasterSpec { id: "fill-patterns-unscaled.pattern-help", name: names::in_table(&NAMES, "fill-patterns-unscaled.pattern-help"), width: 2.7559055118110236, height: 2.7559055118110236, identity: (724, 1), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.diagonal-lines", name: names::in_table(&NAMES, "fill-patterns-unscaled.diagonal-lines"), width: 0.1767716535433071, height: 0.1767716535433071, identity: (724, 2), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.diagonal-double-lines", name: names::in_table(&NAMES, "fill-patterns-unscaled.diagonal-double-lines"), width: 0.5299212598425197, height: 0.5299212598425197, identity: (724, 3), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.diagonal-lines-solid-and-dashed", name: names::in_table(&NAMES, "fill-patterns-unscaled.diagonal-lines-solid-and-dashed"), width: 0.3535433070866142, height: 0.3535433070866142, identity: (724, 4), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.diagonal-bands", name: names::in_table(&NAMES, "fill-patterns-unscaled.diagonal-bands"), width: 1.0598425196850394, height: 1.0598425196850394, identity: (724, 5), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.diagonal-lines-solid-and-double", name: names::in_table(&NAMES, "fill-patterns-unscaled.diagonal-lines-solid-and-double"), width: 0.310236220472441, height: 0.3098425196850394, identity: (724, 6), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.diagonal-dash-dot-lines", name: names::in_table(&NAMES, "fill-patterns-unscaled.diagonal-dash-dot-lines"), width: 0.310236220472441, height: 0.3098425196850394, identity: (724, 7), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.diagonal-cross-hatch", name: names::in_table(&NAMES, "fill-patterns-unscaled.diagonal-cross-hatch"), width: 0.1767716535433071, height: 0.1767716535433071, identity: (724, 8), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.diagonal-cross-hatch-dashed", name: names::in_table(&NAMES, "fill-patterns-unscaled.diagonal-cross-hatch-dashed"), width: 0.7070866141732284, height: 0.7070866141732284, identity: (724, 9), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.dashed-lines-iso-02", name: names::in_table(&NAMES, "fill-patterns-unscaled.dashed-lines-iso-02"), width: 0.8, height: 0.26653543307086613, identity: (724, 10), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.dashed-lines-iso-03", name: names::in_table(&NAMES, "fill-patterns-unscaled.dashed-lines-iso-03"), width: 0.8, height: 0.26653543307086613, identity: (724, 11), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.line", name: names::in_table(&NAMES, "fill-patterns-unscaled.line"), width: 0.5, height: 0.12480314960629922, identity: (724, 12), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.dash", name: names::in_table(&NAMES, "fill-patterns-unscaled.dash"), width: 0.25, height: 0.12480314960629922, identity: (724, 13), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.cross", name: names::in_table(&NAMES, "fill-patterns-unscaled.cross"), width: 0.5, height: 0.5, identity: (724, 14), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.angle", name: names::in_table(&NAMES, "fill-patterns-unscaled.angle"), width: 0.2, height: 0.2, identity: (724, 15), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.stars", name: names::in_table(&NAMES, "fill-patterns-unscaled.stars"), width: 0.5, height: 0.8661417322834646, identity: (724, 16), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.triangle", name: names::in_table(&NAMES, "fill-patterns-unscaled.triangle"), width: 0.37480314960629924, height: 0.6496062992125985, identity: (724, 17), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.tessellated-triangles", name: names::in_table(&NAMES, "fill-patterns-unscaled.tessellated-triangles"), width: 1.2000000000000002, height: 2.0783464566929135, identity: (724, 18), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.zigzag", name: names::in_table(&NAMES, "fill-patterns-unscaled.zigzag"), width: 0.25, height: 0.25, identity: (724, 19), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.square", name: names::in_table(&NAMES, "fill-patterns-unscaled.square"), width: 0.25, height: 0.25, identity: (724, 20), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.box", name: names::in_table(&NAMES, "fill-patterns-unscaled.box"), width: 1.0, height: 1.0, identity: (724, 21), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.hexagons", name: names::in_table(&NAMES, "fill-patterns-unscaled.hexagons"), width: 0.7500000000000001, height: 0.4330708661417323, identity: (724, 22), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.honeycomb", name: names::in_table(&NAMES, "fill-patterns-unscaled.honeycomb"), width: 0.37480314960629924, height: 0.21653543307086615, identity: (724, 23), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.net", name: names::in_table(&NAMES, "fill-patterns-unscaled.net"), width: 1.1248031496062993, height: 1.1248031496062993, identity: (724, 24), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.net3", name: names::in_table(&NAMES, "fill-patterns-unscaled.net3"), width: 0.14488188976377955, height: 0.25, identity: (724, 25), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.grate", name: names::in_table(&NAMES, "fill-patterns-unscaled.grate"), width: 0.12480314960629922, height: 0.03149606299212599, identity: (724, 26), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.houndstooth", name: names::in_table(&NAMES, "fill-patterns-unscaled.houndstooth"), width: 1.5000000000000002, height: 1.5000000000000002, identity: (724, 27), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.dots", name: names::in_table(&NAMES, "fill-patterns-unscaled.dots"), width: 0.03228346456692913, height: 0.06338582677165355, identity: (724, 28), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.parquet", name: names::in_table(&NAMES, "fill-patterns-unscaled.parquet"), width: 1.0, height: 1.0, identity: (724, 29), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.brass", name: names::in_table(&NAMES, "fill-patterns-unscaled.brass"), width: 0.1881889763779528, height: 0.12480314960629922, identity: (724, 30), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.steel", name: names::in_table(&NAMES, "fill-patterns-unscaled.steel"), width: 0.1767716535433071, height: 0.1767716535433071, identity: (724, 31), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.plasti", name: names::in_table(&NAMES, "fill-patterns-unscaled.plasti"), width: 0.7500000000000001, height: 0.15629921259842522, identity: (724, 32), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.plast", name: names::in_table(&NAMES, "fill-patterns-unscaled.plast"), width: 0.25, height: 0.0625984251968504, identity: (724, 33), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.cork", name: names::in_table(&NAMES, "fill-patterns-unscaled.cork"), width: 0.5, height: 0.5, identity: (724, 34), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.clay", name: names::in_table(&NAMES, "fill-patterns-unscaled.clay"), width: 0.6251968503937009, height: 0.18740157480314962, identity: (724, 35), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.concrete", name: names::in_table(&NAMES, "fill-patterns-unscaled.concrete"), width: 0.525984251968504, height: 0.4984251968503937, identity: (724, 36), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.sand-and-concrete", name: names::in_table(&NAMES, "fill-patterns-unscaled.sand-and-concrete"), width: 0.13188976377952757, height: 0.13188976377952757, identity: (724, 37), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.insulation", name: names::in_table(&NAMES, "fill-patterns-unscaled.insulation"), width: 0.25, height: 0.25, identity: (724, 38), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.flex", name: names::in_table(&NAMES, "fill-patterns-unscaled.flex"), width: 0.5, height: 0.25, identity: (724, 39), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.trans", name: names::in_table(&NAMES, "fill-patterns-unscaled.trans"), width: 0.25, height: 0.12480314960629922, identity: (724, 40), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.roof-tiles", name: names::in_table(&NAMES, "fill-patterns-unscaled.roof-tiles"), width: 1.031496062992126, height: 1.0, identity: (724, 41), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.earth", name: names::in_table(&NAMES, "fill-patterns-unscaled.earth"), width: 0.5, height: 0.5, identity: (724, 42), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.grass", name: names::in_table(&NAMES, "fill-patterns-unscaled.grass"), width: 1.4141732283464568, height: 1.4141732283464568, identity: (724, 43), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.swamp", name: names::in_table(&NAMES, "fill-patterns-unscaled.swamp"), width: 1.0, height: 1.7322834645669292, identity: (724, 44), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.mudstone", name: names::in_table(&NAMES, "fill-patterns-unscaled.mudstone"), width: 0.7598425196850395, height: 0.25984251968503935, identity: (724, 45), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "fill-patterns-unscaled.dolomite", name: names::in_table(&NAMES, "fill-patterns-unscaled.dolomite"), width: 2.9696850393700793, height: 3.010629921259843, identity: (724, 46), outline: FIGURE, points: &[], more: &PLAIN },
];

const DATA_DIM_ENGINEERING_01: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "0.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_01: Dress = Dress { data: &DATA_DIM_ENGINEERING_01, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_01: More = More { dress: Some(&DRESS_DIM_ENGINEERING_01), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 7.0)) },
    data: &DATA_DIM_ENGINEERING_01,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_02: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "90.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_02: Dress = Dress { data: &DATA_DIM_ENGINEERING_02, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_02: More = More { dress: Some(&DRESS_DIM_ENGINEERING_02), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_02,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_03: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "0.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_03: Dress = Dress { data: &DATA_DIM_ENGINEERING_03, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_03: More = More { dress: Some(&DRESS_DIM_ENGINEERING_03), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 7.0)) },
    data: &DATA_DIM_ENGINEERING_03,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_04: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "90.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_04: Dress = Dress { data: &DATA_DIM_ENGINEERING_04, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_04: More = More { dress: Some(&DRESS_DIM_ENGINEERING_04), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_04,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_05: [FieldDef; 4] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
];
static DRESS_DIM_ENGINEERING_05: Dress = Dress { data: &DATA_DIM_ENGINEERING_05, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_05: More = More { dress: Some(&DRESS_DIM_ENGINEERING_05), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_05: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_05,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_06: [FieldDef; 4] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
];
static DRESS_DIM_ENGINEERING_06: Dress = Dress { data: &DATA_DIM_ENGINEERING_06, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_06: More = More { dress: Some(&DRESS_DIM_ENGINEERING_06), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_06: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_06,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_07: [FieldDef; 4] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
];
static DRESS_DIM_ENGINEERING_07: Dress = Dress { data: &DATA_DIM_ENGINEERING_07, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_07: More = More { dress: Some(&DRESS_DIM_ENGINEERING_07), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_07: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_07,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_08: [FieldDef; 4] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
];
static DRESS_DIM_ENGINEERING_08: Dress = Dress { data: &DATA_DIM_ENGINEERING_08, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_08: More = More { dress: Some(&DRESS_DIM_ENGINEERING_08), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_08,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_09: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "0.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_09: Dress = Dress { data: &DATA_DIM_ENGINEERING_09, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_09: More = More { dress: Some(&DRESS_DIM_ENGINEERING_09), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_09: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 7.0)) },
    data: &DATA_DIM_ENGINEERING_09,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_10: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "90.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_10: Dress = Dress { data: &DATA_DIM_ENGINEERING_10, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_10: More = More { dress: Some(&DRESS_DIM_ENGINEERING_10), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_10,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_11: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "0.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_11: Dress = Dress { data: &DATA_DIM_ENGINEERING_11, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_11: More = More { dress: Some(&DRESS_DIM_ENGINEERING_11), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_11: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_11,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("EnableHorizMovement", "Enable Horiz. Movement"),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_12: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "90.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_12: Dress = Dress { data: &DATA_DIM_ENGINEERING_12, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_12: More = More { dress: Some(&DRESS_DIM_ENGINEERING_12), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_12: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_12,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("EnableHorizMovement", "Enable Horiz. Movement"),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_13: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "0.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_13: Dress = Dress { data: &DATA_DIM_ENGINEERING_13, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_13: More = More { dress: Some(&DRESS_DIM_ENGINEERING_13), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_13: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_13,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_14: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "90.0000", prompt: "" },
];
static DRESS_DIM_ENGINEERING_14: Dress = Dress { data: &DATA_DIM_ENGINEERING_14, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ENGINEERING_14: More = More { dress: Some(&DRESS_DIM_ENGINEERING_14), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_14: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_14,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_15: [FieldDef; 4] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
];
static DRESS_DIM_ENGINEERING_15: Dress = Dress { data: &DATA_DIM_ENGINEERING_15, text: TextSpec::Fields(&super::dims::RADIUS), ..Dress::NONE };
static MORE_DIM_ENGINEERING_15: More = More { dress: Some(&DRESS_DIM_ENGINEERING_15), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_15: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &DATA_DIM_ENGINEERING_15,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("HideCrosshair", "Hide Crosshair"),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(1),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_16: [FieldDef; 4] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
];
static DRESS_DIM_ENGINEERING_16: Dress = Dress { data: &DATA_DIM_ENGINEERING_16, text: TextSpec::Fields(&super::dims::RADIUS), ..Dress::NONE };
static MORE_DIM_ENGINEERING_16: More = More { dress: Some(&DRESS_DIM_ENGINEERING_16), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_16: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &DATA_DIM_ENGINEERING_16,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("HideCrosshair", "Hide Crosshair"),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(1),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_17: [FieldDef; 4] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
];
static DRESS_DIM_ENGINEERING_17: Dress = Dress { data: &DATA_DIM_ENGINEERING_17, text: TextSpec::Fields(&super::dims::RADIUS), ..Dress::NONE };
static MORE_DIM_ENGINEERING_17: More = More { dress: Some(&DRESS_DIM_ENGINEERING_17), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_17: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &DATA_DIM_ENGINEERING_17,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("HideCrosshair", "Hide Crosshair"),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(1),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_18: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "DiamSym", label: "", kind: FieldKind::String, value: "Ø", prompt: "" },
];
static DRESS_DIM_ENGINEERING_18: Dress = Dress { data: &DATA_DIM_ENGINEERING_18, text: TextSpec::Fields(&super::dims::DIAMETER), ..Dress::NONE };
static MORE_DIM_ENGINEERING_18: More = More { dress: Some(&DRESS_DIM_ENGINEERING_18), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_18: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &DATA_DIM_ENGINEERING_18,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("HideCrosshair", "Hide Crosshair"),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(1),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_19: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "DiamSym", label: "", kind: FieldKind::String, value: "Ø", prompt: "" },
];
static DRESS_DIM_ENGINEERING_19: Dress = Dress { data: &DATA_DIM_ENGINEERING_19, text: TextSpec::Fields(&super::dims::DIAMETER), ..Dress::NONE };
static MORE_DIM_ENGINEERING_19: More = More { dress: Some(&DRESS_DIM_ENGINEERING_19), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_19: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.28, 0.0)) },
    data: &DATA_DIM_ENGINEERING_19,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("HideCrosshair", "Hide Crosshair"),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(1),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_20: [FieldDef; 7] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList("Use Drawing Page's Units;Degrees;Deg;Deg-Min-Sec;Radians"),
        value: "Degrees",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;1st extension only;2nd extension only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Deg", label: "", kind: FieldKind::String, value: "deg", prompt: "" },
    FieldDef { row: "Min", label: "", kind: FieldKind::String, value: "min", prompt: "" },
    FieldDef { row: "Sec", label: "", kind: FieldKind::String, value: "sec", prompt: "" },
    FieldDef { row: "DegSym", label: "", kind: FieldKind::String, value: "°", prompt: "" },
];
static DRESS_DIM_ENGINEERING_20: Dress = Dress { data: &DATA_DIM_ENGINEERING_20, text: TextSpec::Fields(&super::dims::ANGLE), ..Dress::NONE };
static MORE_DIM_ENGINEERING_20: More = More { dress: Some(&DRESS_DIM_ENGINEERING_20), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_20: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_20,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(1),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_21: [FieldDef; 7] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList("Use Drawing Page's Units;Degrees;Deg;Deg-Min-Sec;Radians"),
        value: "Degrees",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;1st extension only;2nd extension only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Deg", label: "", kind: FieldKind::String, value: "deg", prompt: "" },
    FieldDef { row: "Min", label: "", kind: FieldKind::String, value: "min", prompt: "" },
    FieldDef { row: "Sec", label: "", kind: FieldKind::String, value: "sec", prompt: "" },
    FieldDef { row: "DegSym", label: "", kind: FieldKind::String, value: "°", prompt: "" },
];
static DRESS_DIM_ENGINEERING_21: Dress = Dress { data: &DATA_DIM_ENGINEERING_21, text: TextSpec::Fields(&super::dims::ANGLE), ..Dress::NONE };
static MORE_DIM_ENGINEERING_21: More = More { dress: Some(&DRESS_DIM_ENGINEERING_21), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_21: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_21,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(1),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_22: [FieldDef; 7] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList("Use Drawing Page's Units;Degrees;Deg;Deg-Min-Sec;Radians"),
        value: "Degrees",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;1st extension only;2nd extension only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Deg", label: "", kind: FieldKind::String, value: "deg", prompt: "" },
    FieldDef { row: "Min", label: "", kind: FieldKind::String, value: "min", prompt: "" },
    FieldDef { row: "Sec", label: "", kind: FieldKind::String, value: "sec", prompt: "" },
    FieldDef { row: "DegSym", label: "", kind: FieldKind::String, value: "°", prompt: "" },
];
static DRESS_DIM_ENGINEERING_22: Dress = Dress { data: &DATA_DIM_ENGINEERING_22, text: TextSpec::Fields(&super::dims::ANGLE), ..Dress::NONE };
static MORE_DIM_ENGINEERING_22: More = More { dress: Some(&DRESS_DIM_ENGINEERING_22), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_22: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_22,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(1),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_23: [FieldDef; 7] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList("Use Drawing Page's Units;Degrees;Deg;Deg-Min-Sec;Radians"),
        value: "Degrees",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;1st extension only;2nd extension only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Deg", label: "", kind: FieldKind::String, value: "deg", prompt: "" },
    FieldDef { row: "Min", label: "", kind: FieldKind::String, value: "min", prompt: "" },
    FieldDef { row: "Sec", label: "", kind: FieldKind::String, value: "sec", prompt: "" },
    FieldDef { row: "DegSym", label: "", kind: FieldKind::String, value: "°", prompt: "" },
];
static DRESS_DIM_ENGINEERING_23: Dress = Dress { data: &DATA_DIM_ENGINEERING_23, text: TextSpec::Fields(&super::dims::ANGLE), ..Dress::NONE };
static MORE_DIM_ENGINEERING_23: More = More { dress: Some(&DRESS_DIM_ENGINEERING_23), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_23: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 0.0)) },
    data: &DATA_DIM_ENGINEERING_23,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
        ActionRow::new("ResetTextPosition", "Reset Text Position").does(Behaviour::Run(crate::stencil::hooks::dims::RESET_TEXT_POSITION)),
        ActionRow::new("ExtensionLines", "Extension Lines...").does(Behaviour::Open(Dialog::ShapeData(&["ExtensionLines"]))),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(1),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ENGINEERING_24: [FieldDef; 4] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Show Units",
        prompt: "",
    },
    FieldDef { row: "Shp_text", label: "", kind: FieldKind::String, value: "Room :", prompt: "" },
];
static DRESS_DIM_ENGINEERING_24: Dress = Dress { data: &DATA_DIM_ENGINEERING_24, text: TextSpec::Fields(&super::dims::ROOM), ..Dress::NONE };
static MORE_DIM_ENGINEERING_24: More = More { dress: Some(&DRESS_DIM_ENGINEERING_24), hidden: false, brings: &[] };
static CAT_DIM_ENGINEERING_24: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 2.0, height: 2.0 }, metric: mm(50.0, 50.0) },
    data: &DATA_DIM_ENGINEERING_24,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DIM_ENGINEERING_25: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(0.0, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DIM_ENGINEERING_26: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 5.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};

/// The masters of `dimensioning-engineering`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static DIM_ENGINEERING: [MasterSpec; 26] = [
    MasterSpec { id: "dimensioning-engineering.horizontal", name: names::in_table(&NAMES, "dimensioning-engineering.horizontal"), width: 0.984251968503937, height: 0.2755905511811024, identity: (725, 1), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_01 },
    MasterSpec { id: "dimensioning-engineering.vertical", name: names::in_table(&NAMES, "dimensioning-engineering.vertical"), width: 0.984251968503937, height: 0.0, identity: (725, 2), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_02 },
    MasterSpec { id: "dimensioning-engineering.horizontal-outside", name: names::in_table(&NAMES, "dimensioning-engineering.horizontal-outside"), width: 0.3937007874015748, height: 0.2755905511811024, identity: (725, 3), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_03 },
    MasterSpec { id: "dimensioning-engineering.vertical-outside", name: names::in_table(&NAMES, "dimensioning-engineering.vertical-outside"), width: 0.3937007874015748, height: 0.0, identity: (725, 4), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_04 },
    MasterSpec { id: "dimensioning-engineering.aligned-even", name: names::in_table(&NAMES, "dimensioning-engineering.aligned-even"), width: 0.984251968503937, height: 0.0, identity: (725, 5), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_05 },
    MasterSpec { id: "dimensioning-engineering.aligned-uneven", name: names::in_table(&NAMES, "dimensioning-engineering.aligned-uneven"), width: 0.5905511811023623, height: 0.0, identity: (725, 6), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_06 },
    MasterSpec { id: "dimensioning-engineering.aligned-out-even", name: names::in_table(&NAMES, "dimensioning-engineering.aligned-out-even"), width: 0.3937007874015748, height: 0.0, identity: (725, 7), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_07 },
    MasterSpec { id: "dimensioning-engineering.aligned-out-uneven", name: names::in_table(&NAMES, "dimensioning-engineering.aligned-out-uneven"), width: 0.1968503937007874, height: 0.0, identity: (725, 8), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_08 },
    MasterSpec { id: "dimensioning-engineering.horizontal-baseline", name: names::in_table(&NAMES, "dimensioning-engineering.horizontal-baseline"), width: 0.984251968503937, height: 0.2755905511811024, identity: (725, 9), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_09 },
    MasterSpec { id: "dimensioning-engineering.vertical-baseline", name: names::in_table(&NAMES, "dimensioning-engineering.vertical-baseline"), width: 0.984251968503937, height: 0.0, identity: (725, 10), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_10 },
    MasterSpec { id: "dimensioning-engineering.ordinate-horizontal", name: names::in_table(&NAMES, "dimensioning-engineering.ordinate-horizontal"), width: 0.3937007874015748, height: 0.0, identity: (725, 11), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_11 },
    MasterSpec { id: "dimensioning-engineering.ordinate-vertical", name: names::in_table(&NAMES, "dimensioning-engineering.ordinate-vertical"), width: 0.3937007874015748, height: 0.0, identity: (725, 12), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_12 },
    MasterSpec { id: "dimensioning-engineering.ordinate-multi-horizontal", name: names::in_table(&NAMES, "dimensioning-engineering.ordinate-multi-horizontal"), width: 0.984251968503937, height: 0.0, identity: (725, 13), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_13 },
    MasterSpec { id: "dimensioning-engineering.ordinate-multi-vertical", name: names::in_table(&NAMES, "dimensioning-engineering.ordinate-multi-vertical"), width: 0.984251968503937, height: 0.0, identity: (725, 14), outline: LINE, points: &[], more: &MORE_DIM_ENGINEERING_14 },
    MasterSpec { id: "dimensioning-engineering.radius", name: names::in_table(&NAMES, "dimensioning-engineering.radius"), width: 1.1133858267716537, height: 0.0, identity: (725, 15), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0)], more: &MORE_DIM_ENGINEERING_15 },
    MasterSpec { id: "dimensioning-engineering.radius-outside", name: names::in_table(&NAMES, "dimensioning-engineering.radius-outside"), width: 1.1133858267716537, height: 0.0, identity: (725, 16), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0)], more: &MORE_DIM_ENGINEERING_16 },
    MasterSpec { id: "dimensioning-engineering.arc-radius", name: names::in_table(&NAMES, "dimensioning-engineering.arc-radius"), width: 1.1133858267716537, height: 0.0, identity: (725, 17), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0)], more: &MORE_DIM_ENGINEERING_17 },
    MasterSpec { id: "dimensioning-engineering.diameter", name: names::in_table(&NAMES, "dimensioning-engineering.diameter"), width: 1.1133858267716537, height: 0.0, identity: (725, 18), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0)], more: &MORE_DIM_ENGINEERING_18 },
    MasterSpec { id: "dimensioning-engineering.diameter-outside", name: names::in_table(&NAMES, "dimensioning-engineering.diameter-outside"), width: 1.1133858267716537, height: 0.0, identity: (725, 19), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0)], more: &MORE_DIM_ENGINEERING_19 },
    MasterSpec { id: "dimensioning-engineering.angle-center", name: names::in_table(&NAMES, "dimensioning-engineering.angle-center"), width: 0.5905511811023623, height: 0.0, identity: (725, 20), outline: LINE, points: &[pt(1.4445826666666666, 0.0, 0.0, 0.0)], more: &MORE_DIM_ENGINEERING_20 },
    MasterSpec { id: "dimensioning-engineering.angle-even", name: names::in_table(&NAMES, "dimensioning-engineering.angle-even"), width: 0.5905511811023623, height: 0.0, identity: (725, 21), outline: LINE, points: &[pt(1.4445826666666666, 0.0, 0.0, 0.0)], more: &MORE_DIM_ENGINEERING_21 },
    MasterSpec { id: "dimensioning-engineering.angle-uneven", name: names::in_table(&NAMES, "dimensioning-engineering.angle-uneven"), width: 0.5905511811023623, height: 0.0, identity: (725, 22), outline: LINE, points: &[pt(1.3419666666666665, 0.0, 0.0, 0.0)], more: &MORE_DIM_ENGINEERING_22 },
    MasterSpec { id: "dimensioning-engineering.angle-outside", name: names::in_table(&NAMES, "dimensioning-engineering.angle-outside"), width: 0.5905511811023623, height: 0.0, identity: (725, 23), outline: LINE, points: &[pt(1.1785599999999998, 0.0, 0.0, 0.0)], more: &MORE_DIM_ENGINEERING_23 },
    MasterSpec { id: "dimensioning-engineering.room-measure", name: names::in_table(&NAMES, "dimensioning-engineering.room-measure"), width: 1.968503937007874, height: 1.968503937007874, identity: (725, 24), outline: FIGURE, points: &[], more: &MORE_DIM_ENGINEERING_24 },
    MasterSpec { id: "dimensioning-engineering.centerline", name: names::in_table(&NAMES, "dimensioning-engineering.centerline"), width: 0.0, height: 0.0, identity: (725, 25), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "dimensioning-engineering.special-characters", name: names::in_table(&NAMES, "dimensioning-engineering.special-characters"), width: 0.4921259842519685, height: 0.1968503937007874, identity: (725, 26), outline: FIGURE, points: &[pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)], more: &PLAIN },
];

const DATA_DRAWING_TOOLS_01: [FieldDef; 4] = [
    FieldDef { row: "Length", label: "Length", kind: FieldKind::Number, value: "30.0000", prompt: "" },
    FieldDef { row: "ShapeClass", label: "Shape class", kind: FieldKind::String, value: "Annotation", prompt: "" },
    FieldDef { row: "ShapeType", label: "Shape type", kind: FieldKind::String, value: "Measure tool", prompt: "" },
    FieldDef { row: "SubshapeType", label: "Subshape type", kind: FieldKind::String, value: "empty", prompt: "" },
];
static DRESS_DRAWING_TOOLS_01: Dress = Dress { data: &DATA_DRAWING_TOOLS_01, text: TextSpec::Fields(&super::tools::MEASURE), ..Dress::NONE };
static MORE_DRAWING_TOOLS_01: More = More { dress: Some(&DRESS_DRAWING_TOOLS_01), hidden: false, brings: &[] };
static CAT_DRAWING_TOOLS_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 7.9)) },
    data: &DATA_DRAWING_TOOLS_01,
    actions: &[],
    user: &[],
    layers: &["Measure"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DRAWING_TOOLS_02: [FieldDef; 4] = [
    FieldDef { row: "Length", label: "Length", kind: FieldKind::Number, value: "30.0000", prompt: "" },
    FieldDef { row: "ShapeClass", label: "Shape class", kind: FieldKind::String, value: "Annotation", prompt: "" },
    FieldDef { row: "ShapeType", label: "Shape type", kind: FieldKind::String, value: "Measure tool", prompt: "" },
    FieldDef { row: "SubshapeType", label: "Subshape type", kind: FieldKind::String, value: "Horizontal", prompt: "" },
];
static DRESS_DRAWING_TOOLS_02: Dress = Dress { data: &DATA_DRAWING_TOOLS_02, text: TextSpec::Fields(&super::tools::MEASURE), ..Dress::NONE };
static MORE_DRAWING_TOOLS_02: More = More { dress: Some(&DRESS_DRAWING_TOOLS_02), hidden: false, brings: &[] };
static CAT_DRAWING_TOOLS_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(33.54, 0.0)) },
    data: &DATA_DRAWING_TOOLS_02,
    actions: &[],
    user: &[],
    layers: &["Measure"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DRAWING_TOOLS_03: [FieldDef; 4] = [
    FieldDef { row: "Length", label: "Length", kind: FieldKind::Number, value: "30.0000", prompt: "" },
    FieldDef { row: "ShapeClass", label: "Shape class", kind: FieldKind::String, value: "Annotation", prompt: "" },
    FieldDef { row: "ShapeType", label: "Shape type", kind: FieldKind::String, value: "Measure tool", prompt: "" },
    FieldDef { row: "SubshapeType", label: "Subshape type", kind: FieldKind::String, value: "Vertical", prompt: "" },
];
static DRESS_DRAWING_TOOLS_03: Dress = Dress { data: &DATA_DRAWING_TOOLS_03, text: TextSpec::Fields(&super::tools::MEASURE), ..Dress::NONE };
static MORE_DRAWING_TOOLS_03: More = More { dress: Some(&DRESS_DRAWING_TOOLS_03), hidden: false, brings: &[] };
static CAT_DRAWING_TOOLS_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(33.54, 0.0)) },
    data: &DATA_DRAWING_TOOLS_03,
    actions: &[],
    user: &[],
    layers: &["Measure"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(9),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_05: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(5),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_06: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(5),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_07: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 25.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowAlignmentBox", "Show Alignment Box").does(Behaviour::Toggle { cell: Local::User("ShowAlignment") })],
    user: &[UserRow { name: "ShowAlignment", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(5),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_09: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowComplementaryArc", "Show Complementary Arc").does(Behaviour::Toggle { cell: Local::User("Complementary") })],
    user: &[UserRow { name: "Complementary", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_11: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("HideHandleText", "Hide Handle/Text").does(Behaviour::Toggle { cell: Local::User("HideHandleText") }),
        ActionRow::new("ShowComplementaryArc", "Show Complementary Arc").does(Behaviour::Toggle { cell: Local::User("Complementary") }),
    ],
    user: &[UserRow { name: "HideHandleText", value: UserValue::Formula("0") }, UserRow { name: "Complementary", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_12: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowComplementarySector", "Show Complementary Sector").does(Behaviour::Toggle { cell: Local::User("Complementary") })],
    user: &[UserRow { name: "Complementary", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_13: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("HideHandleText", "Hide Handle/Text").does(Behaviour::Toggle { cell: Local::User("HideHandleText") }),
        ActionRow::new("ShowComplementarySector", "Show Complementary Sector").does(Behaviour::Toggle { cell: Local::User("Complementary") }),
    ],
    user: &[UserRow { name: "HideHandleText", value: UserValue::Formula("0") }, UserRow { name: "Complementary", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_14: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 25.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowComplementaryTangent", "Show ComplementaryTangent")],
    user: &[],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_15: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("ShowBothTangents", "Show Both Tangents")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("Tangents"), value: Literal::Number(0.0) }),
        ActionRow::new("ShowTopTangent", "Show Top Tangent").does(Behaviour::Choose { cell: Local::User("Tangents"), value: Literal::Number(1.0) }),
        ActionRow::new("ShowBottomTangent", "Show Bottom Tangent")
            .does(Behaviour::Choose { cell: Local::User("Tangents"), value: Literal::Number(2.0) }),
    ],
    user: &[UserRow { name: "Tangents", value: UserValue::Formula("0.0") }],
    layers: &[],
    points: Points::Observed(6),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_16: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(6),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_17: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowComplementaryTangent", "Show Complementary Tangent")],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does", "effects of the greyed menu rows"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_18: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("HideControlHandles", "Hide Control Handles").does(Behaviour::Toggle { cell: Local::User("HideHandles") })],
    user: &[UserRow { name: "HideHandles", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_19: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("HideRightAngleBox", "Hide Right Angle Box").does(Behaviour::Toggle { cell: Local::User("HideRightAngle") })],
    user: &[UserRow { name: "HideRightAngle", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_20: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("ShowRightAngleBox", "Show Right Angle Box").does(Behaviour::Toggle { cell: Local::User("ShowRightAngle") })],
    user: &[UserRow { name: "ShowRightAngle", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_21: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 1.0 }, metric: mm(25.0, 25.0) },
    data: &[],
    actions: &[ActionRow::new("ShowAlignmentBox", "Show Alignment Box").does(Behaviour::Toggle { cell: Local::User("ShowAlignment") })],
    user: &[UserRow { name: "ShowAlignment", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_22: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_23: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[ActionRow::new("HideText", "Hide Text").does(Behaviour::Toggle { cell: Local::User("HideText") })],
    user: &[UserRow { name: "HideText", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_24: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 12.5)) },
    data: &[],
    actions: &[ActionRow::new("ShowRightAngleBox", "Show Right Angle Box").does(Behaviour::Toggle { cell: Local::User("ShowRightAngle") })],
    user: &[UserRow { name: "ShowRightAngle", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(3),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_25: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_26: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_27: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(32.02, 0.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(4),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DRAWING_TOOLS_28: [FieldDef; 1] =
    [FieldDef { row: "ChamferSize", label: "Chamfer size", kind: FieldKind::String, value: "5.0000 mm", prompt: "" }];
static DRESS_DRAWING_TOOLS_28: Dress = Dress { data: &DATA_DRAWING_TOOLS_28, text: TextSpec::None, ..Dress::NONE };
static MORE_DRAWING_TOOLS_28: More = More { dress: Some(&DRESS_DRAWING_TOOLS_28), hidden: false, brings: &[] };
static CAT_DRAWING_TOOLS_28: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 25.0)) },
    data: &DATA_DRAWING_TOOLS_28,
    actions: &[ActionRow::new("SetChamferSize", "Set Chamfer Size...").does(Behaviour::Open(Dialog::ShapeData(&["ChamferSize"])))],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DRAWING_TOOLS_29: [FieldDef; 1] =
    [FieldDef { row: "ChamferSize", label: "Chamfer size", kind: FieldKind::String, value: "5.0000 mm", prompt: "" }];
static DRESS_DRAWING_TOOLS_29: Dress = Dress { data: &DATA_DRAWING_TOOLS_29, text: TextSpec::None, ..Dress::NONE };
static MORE_DRAWING_TOOLS_29: More = More { dress: Some(&DRESS_DRAWING_TOOLS_29), hidden: false, brings: &[] };
static CAT_DRAWING_TOOLS_29: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 25.0)) },
    data: &DATA_DRAWING_TOOLS_29,
    actions: &[ActionRow::new("SetChamferSize", "Set Chamfer Size...").does(Behaviour::Open(Dialog::ShapeData(&["ChamferSize"])))],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_30: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Triangle", "Triangle").checked().does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(3.0) }),
        ActionRow::new("Rectangle", "Rectangle").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(4.0) }),
        ActionRow::new("Pentagon", "Pentagon").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(5.0) }),
        ActionRow::new("Hexagon", "Hexagon").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(6.0) }),
        ActionRow::new("Heptagon", "Heptagon").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(7.0) }),
        ActionRow::new("Octagon", "Octagon").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(8.0) }),
    ],
    user: &[UserRow { name: "Sides", value: UserValue::Formula("3.0") }],
    layers: &[],
    points: Points::Observed(9),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_DRAWING_TOOLS_31: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 0.0)) },
    data: &[],
    actions: &[
        ActionRow::new("Triangle", "Triangle").checked().does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(3.0) }),
        ActionRow::new("Rectangle", "Rectangle").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(4.0) }),
        ActionRow::new("Pentagon", "Pentagon").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(5.0) }),
        ActionRow::new("Hexagon", "Hexagon").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(6.0) }),
        ActionRow::new("Heptagon", "Heptagon").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(7.0) }),
        ActionRow::new("Octagon", "Octagon").does(Behaviour::Choose { cell: Local::User("Sides"), value: Literal::Number(8.0) }),
    ],
    user: &[UserRow { name: "Sides", value: UserValue::Formula("3.0") }],
    layers: &[],
    points: Points::Observed(9),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};

/// The masters of `drawing-tools`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static DRAWING_TOOLS: [MasterSpec; 31] = [
    MasterSpec { id: "drawing-tools.measure-tool", name: names::in_table(&NAMES, "drawing-tools.measure-tool"), width: 1.1811023622047245, height: 0.31102362204724415, identity: (726, 1), outline: LINE, points: &[], more: &MORE_DRAWING_TOOLS_01 },
    MasterSpec { id: "drawing-tools.horizontal-measure", name: names::in_table(&NAMES, "drawing-tools.horizontal-measure"), width: 1.320472440944882, height: 0.0, identity: (726, 2), outline: LINE, points: &[], more: &MORE_DRAWING_TOOLS_02 },
    MasterSpec { id: "drawing-tools.vertical-measure", name: names::in_table(&NAMES, "drawing-tools.vertical-measure"), width: 1.320472440944882, height: 0.0, identity: (726, 3), outline: LINE, points: &[], more: &MORE_DRAWING_TOOLS_03 },
    MasterSpec { id: "drawing-tools.circle-ellipse", name: names::in_table(&NAMES, "drawing-tools.circle-ellipse"), width: 0.984251968503937, height: 0.984251968503937, identity: (726, 4), outline: FIGURE, points: &[pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.8536, 0.8536, 0.0, 0.0), pt(0.8536, 0.1464, 0.0, 0.0), pt(0.1464, 0.1464, 0.0, 0.0), pt(0.1464, 0.8536, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.circle-diameter", name: names::in_table(&NAMES, "drawing-tools.circle-diameter"), width: 0.984251968503937, height: 0.0, identity: (726, 5), outline: LINE, points: &[pt(0.49997359999999996, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0), pt(0.49997359999999996, 0.0, 0.0, 0.0), pt(0.49997359999999996, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.circle-radius", name: names::in_table(&NAMES, "drawing-tools.circle-radius"), width: 0.4921259842519685, height: 0.0, identity: (726, 6), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0), pt(-0.9999471999999999, 0.0, 0.0, 0.0), pt(0.9999471999999999, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.circle-3-point", name: names::in_table(&NAMES, "drawing-tools.circle-3-point"), width: 0.984251968503937, height: 0.984251968503937, identity: (726, 7), outline: FIGURE, points: &[pt(0.5, 0.5, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.circles", name: names::in_table(&NAMES, "drawing-tools.circles"), width: 0.984251968503937, height: 0.984251968503937, identity: (726, 8), outline: FIGURE, points: &[pt(0.5, 0.5, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.arc-3-point", name: names::in_table(&NAMES, "drawing-tools.arc-3-point"), width: 0.984251968503937, height: 0.984251968503937, identity: (726, 9), outline: FIGURE, points: &[pt(1.0, 0.5, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.arc-graphical", name: names::in_table(&NAMES, "drawing-tools.arc-graphical"), width: 0.984251968503937, height: 0.0, identity: (726, 10), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.arc-numeric", name: names::in_table(&NAMES, "drawing-tools.arc-numeric"), width: 0.984251968503937, height: 0.0, identity: (726, 11), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.sector-graphical", name: names::in_table(&NAMES, "drawing-tools.sector-graphical"), width: 0.984251968503937, height: 0.0, identity: (726, 12), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.sector-numeric", name: names::in_table(&NAMES, "drawing-tools.sector-numeric"), width: 0.984251968503937, height: 0.0, identity: (726, 13), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.circle-tangent", name: names::in_table(&NAMES, "drawing-tools.circle-tangent"), width: 0.984251968503937, height: 0.984251968503937, identity: (726, 14), outline: FIGURE, points: &[pt(0.5, 0.5, 0.0, 0.0), pt(0.6156, 0.9864, 0.0, 0.0), pt(1.4, 0.8, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.circle-tangents", name: names::in_table(&NAMES, "drawing-tools.circle-tangents"), width: 1.5748031496062993, height: 0.0, identity: (726, 15), outline: LINE, points: &[pt(0.12128499999999999, 0.0, 0.0, 0.0), pt(1.0606404999999999, 0.0, 0.0, 0.0), pt(0.12128499999999999, 0.0, 0.0, 0.0), pt(1.0606404999999999, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.9999979999999999, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.arc-tangents", name: names::in_table(&NAMES, "drawing-tools.arc-tangents"), width: 1.5748031496062993, height: 0.0, identity: (726, 16), outline: LINE, points: &[pt(1.0606404999999999, 0.0, 0.0, 0.0), pt(1.0606404999999999, 0.0, 0.0, 0.0), pt(0.12128499999999999, 0.0, 0.0, 0.0), pt(0.12128499999999999, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.9999979999999999, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.opposite-tangent", name: names::in_table(&NAMES, "drawing-tools.opposite-tangent"), width: 1.5748031496062993, height: 0.0, identity: (726, 17), outline: LINE, points: &[pt(0.375031, 0.0, 0.0, 0.0), pt(0.8124825, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.9999979999999999, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.line-with-extensions", name: names::in_table(&NAMES, "drawing-tools.line-with-extensions"), width: 0.984251968503937, height: 0.0, identity: (726, 18), outline: LINE, points: &[pt(-0.2000504, 0.0, 0.0, 0.0), pt(1.1999976, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.perpendicular-angle", name: names::in_table(&NAMES, "drawing-tools.perpendicular-angle"), width: 0.4921259842519685, height: 0.0, identity: (726, 19), outline: LINE, points: &[pt(0.9999471999999999, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.perpendicular-lines", name: names::in_table(&NAMES, "drawing-tools.perpendicular-lines"), width: 0.984251968503937, height: 0.0, identity: (726, 20), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0), pt(0.49997359999999996, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.triangle-free", name: names::in_table(&NAMES, "drawing-tools.triangle-free"), width: 0.984251968503937, height: 0.984251968503937, identity: (726, 21), outline: FIGURE, points: &[pt(0.2, 1.0, 0.0, 0.0), pt(1.0, 0.2, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.triangle-base-height", name: names::in_table(&NAMES, "drawing-tools.triangle-base-height"), width: 0.984251968503937, height: 0.0, identity: (726, 22), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0), pt(0.49997359999999996, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.right-triangle-angle-hypotenuse", name: names::in_table(&NAMES, "drawing-tools.right-triangle-angle-hypotenuse"), width: 0.984251968503937, height: 0.0, identity: (726, 23), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0), pt(0.7500112, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.right-triangle-2-legs", name: names::in_table(&NAMES, "drawing-tools.right-triangle-2-legs"), width: 0.984251968503937, height: 0.4921259842519685, identity: (726, 24), outline: LINE, points: &[pt(0.0, 0.9999471999999999, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.rectangle", name: names::in_table(&NAMES, "drawing-tools.rectangle"), width: 0.7874015748031497, height: 0.984251968503937, identity: (726, 25), outline: FIGURE, points: &[pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.rounded-rectangle", name: names::in_table(&NAMES, "drawing-tools.rounded-rectangle"), width: 0.7874015748031497, height: 0.984251968503937, identity: (726, 26), outline: FIGURE, points: &[pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.diagonal-rectangle", name: names::in_table(&NAMES, "drawing-tools.diagonal-rectangle"), width: 1.2606299212598426, height: 0.0, identity: (726, 27), outline: LINE, points: &[pt(0.31230418488444717, 0.0, 0.0, 0.0), pt(0.31230418488444717, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.6246083697688943, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.chamfered-rectangle", name: names::in_table(&NAMES, "drawing-tools.chamfered-rectangle"), width: 0.984251968503937, height: 0.984251968503937, identity: (726, 28), outline: FIGURE, points: &[], more: &MORE_DRAWING_TOOLS_28 },
    MasterSpec { id: "drawing-tools.chamfered-corner", name: names::in_table(&NAMES, "drawing-tools.chamfered-corner"), width: 0.984251968503937, height: 0.984251968503937, identity: (726, 29), outline: FIGURE, points: &[], more: &MORE_DRAWING_TOOLS_29 },
    MasterSpec { id: "drawing-tools.multigon-edge", name: names::in_table(&NAMES, "drawing-tools.multigon-edge"), width: 0.984251968503937, height: 0.0, identity: (726, 30), outline: LINE, points: &[pt(0.0, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.49997359999999996, 0.0, 0.0, 0.0), pt(1.0000487999999998, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0), pt(0.49997359999999996, 0.0, 0.0, 0.0)], more: &PLAIN },
    MasterSpec { id: "drawing-tools.multigon-center", name: names::in_table(&NAMES, "drawing-tools.multigon-center"), width: 0.4921259842519685, height: 0.0, identity: (726, 31), outline: LINE, points: &[pt(-2.0000975999999997, 0.0, 0.0, 0.0), pt(-2.0000975999999997, 0.0, 0.0, 0.0), pt(-2.0000975999999997, 0.0, 0.0, 0.0), pt(-2.0000975999999997, 0.0, 0.0, 0.0), pt(0.9999471999999999, 0.0, 0.0, 0.0), pt(-2.0000975999999997, 0.0, 0.0, 0.0), pt(0.9999471999999999, 0.0, 0.0, 0.0), pt(0.9999471999999999, 0.0, 0.0, 0.0), pt(0.0, 0.0, 0.0, 0.0)], more: &PLAIN },
];

const DATA_ICON_SETS_01: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_01: Dress = Dress { data: &DATA_ICON_SETS_01, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_01: More = More { dress: Some(&DRESS_ICON_SETS_01), hidden: false, brings: &[] };
static CAT_ICON_SETS_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_01,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_02: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_02: Dress = Dress { data: &DATA_ICON_SETS_02, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_02: More = More { dress: Some(&DRESS_ICON_SETS_02), hidden: false, brings: &[] };
static CAT_ICON_SETS_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_02,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_03: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_03: Dress = Dress { data: &DATA_ICON_SETS_03, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_03: More = More { dress: Some(&DRESS_ICON_SETS_03), hidden: false, brings: &[] };
static CAT_ICON_SETS_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_03,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_04: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_04: Dress = Dress { data: &DATA_ICON_SETS_04, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_04: More = More { dress: Some(&DRESS_ICON_SETS_04), hidden: false, brings: &[] };
static CAT_ICON_SETS_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_04,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_05: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_05: Dress = Dress { data: &DATA_ICON_SETS_05, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_05: More = More { dress: Some(&DRESS_ICON_SETS_05), hidden: false, brings: &[] };
static CAT_ICON_SETS_05: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_05,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_06: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_06: Dress = Dress { data: &DATA_ICON_SETS_06, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_06: More = More { dress: Some(&DRESS_ICON_SETS_06), hidden: false, brings: &[] };
static CAT_ICON_SETS_06: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_06,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_07: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_07: Dress = Dress { data: &DATA_ICON_SETS_07, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_07: More = More { dress: Some(&DRESS_ICON_SETS_07), hidden: false, brings: &[] };
static CAT_ICON_SETS_07: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_07,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_08: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "4", prompt: "" },
];
static DRESS_ICON_SETS_08: Dress = Dress { data: &DATA_ICON_SETS_08, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_08: More = More { dress: Some(&DRESS_ICON_SETS_08), hidden: false, brings: &[] };
static CAT_ICON_SETS_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 12.0)) },
    data: &DATA_ICON_SETS_08,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_09: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "4", prompt: "" },
];
static DRESS_ICON_SETS_09: Dress = Dress { data: &DATA_ICON_SETS_09, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_09: More = More { dress: Some(&DRESS_ICON_SETS_09), hidden: false, brings: &[] };
static CAT_ICON_SETS_09: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 4.5)) },
    data: &DATA_ICON_SETS_09,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_10: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "4", prompt: "" },
];
static DRESS_ICON_SETS_10: Dress = Dress { data: &DATA_ICON_SETS_10, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_10: More = More { dress: Some(&DRESS_ICON_SETS_10), hidden: false, brings: &[] };
static CAT_ICON_SETS_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 4.5)) },
    data: &DATA_ICON_SETS_10,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_11: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "3", prompt: "" },
];
static DRESS_ICON_SETS_11: Dress = Dress { data: &DATA_ICON_SETS_11, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_11: More = More { dress: Some(&DRESS_ICON_SETS_11), hidden: false, brings: &[] };
static CAT_ICON_SETS_11: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_11,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_12: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_12: Dress = Dress { data: &DATA_ICON_SETS_12, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_12: More = More { dress: Some(&DRESS_ICON_SETS_12), hidden: false, brings: &[] };
static CAT_ICON_SETS_12: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_12,
    actions: &[ActionRow::new("ChangeIcon", "Change Icon...").does(Behaviour::Open(Dialog::ShapeData(&["DisplayIcon"])))],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_13: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DataIcon", label: "Data Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_13: Dress = Dress { data: &DATA_ICON_SETS_13, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_13: More = More { dress: Some(&DRESS_ICON_SETS_13), hidden: false, brings: &[] };
static CAT_ICON_SETS_13: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_13,
    actions: &[],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_ICON_SETS_14: [FieldDef; 2] = [
    FieldDef { row: "msvCalloutField", label: "", kind: FieldKind::String, value: "0", prompt: "" },
    FieldDef { row: "DisplayIcon", label: "Display Icon", kind: FieldKind::FixedList("0;1;2;3;4;5"), value: "1", prompt: "" },
];
static DRESS_ICON_SETS_14: Dress = Dress { data: &DATA_ICON_SETS_14, text: TextSpec::None, ..Dress::NONE };
static MORE_ICON_SETS_14: More = More { dress: Some(&DRESS_ICON_SETS_14), hidden: false, brings: &[] };
static CAT_ICON_SETS_14: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    data: &DATA_ICON_SETS_14,
    actions: &[],
    user: &[],
    layers: &["Data Graphic"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};

/// The masters of `icon-sets`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static ICON_SETS: [MasterSpec; 14] = [
    MasterSpec { id: "icon-sets.trend-arrows-1", name: names::in_table(&NAMES, "icon-sets.trend-arrows-1"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 1), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_01 },
    MasterSpec { id: "icon-sets.trend-arrows-2", name: names::in_table(&NAMES, "icon-sets.trend-arrows-2"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 2), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_02 },
    MasterSpec { id: "icon-sets.directions", name: names::in_table(&NAMES, "icon-sets.directions"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 3), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_03 },
    MasterSpec { id: "icon-sets.flags", name: names::in_table(&NAMES, "icon-sets.flags"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 4), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_04 },
    MasterSpec { id: "icon-sets.status-icons", name: names::in_table(&NAMES, "icon-sets.status-icons"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 5), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_05 },
    MasterSpec { id: "icon-sets.colored-shapes", name: names::in_table(&NAMES, "icon-sets.colored-shapes"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 6), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_06 },
    MasterSpec { id: "icon-sets.lights", name: names::in_table(&NAMES, "icon-sets.lights"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 7), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_07 },
    MasterSpec { id: "icon-sets.traffic-signal-1", name: names::in_table(&NAMES, "icon-sets.traffic-signal-1"), width: 0.2362204724409449, height: 0.4724409448818898, identity: (727, 8), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_08 },
    MasterSpec { id: "icon-sets.traffic-signal-2", name: names::in_table(&NAMES, "icon-sets.traffic-signal-2"), width: 0.4724409448818898, height: 0.17716535433070868, identity: (727, 9), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_09 },
    MasterSpec { id: "icon-sets.traffic-signal-3", name: names::in_table(&NAMES, "icon-sets.traffic-signal-3"), width: 0.4724409448818898, height: 0.17716535433070868, identity: (727, 10), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_10 },
    MasterSpec { id: "icon-sets.ratings", name: names::in_table(&NAMES, "icon-sets.ratings"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 11), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_11 },
    MasterSpec { id: "icon-sets.faces", name: names::in_table(&NAMES, "icon-sets.faces"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 12), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_12 },
    MasterSpec { id: "icon-sets.filled-circles", name: names::in_table(&NAMES, "icon-sets.filled-circles"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 13), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_13 },
    MasterSpec { id: "icon-sets.boxes", name: names::in_table(&NAMES, "icon-sets.boxes"), width: 0.2362204724409449, height: 0.2362204724409449, identity: (727, 14), outline: FIGURE, points: &[], more: &MORE_ICON_SETS_14 },
];

static CAT_SYMBOLS_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_05: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_06: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_07: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_09: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_11: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_12: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_13: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_14: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_15: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_16: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_17: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_18: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_19: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_20: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_21: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_22: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_23: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_24: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_25: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_26: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_27: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_28: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_29: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_30: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(45.0, 30.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_31: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_32: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_33: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_SYMBOLS_34: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};

/// The masters of `symbols`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static SYMBOLS: [MasterSpec; 34] = [
    MasterSpec { id: "symbols.zone", name: names::in_table(&NAMES, "symbols.zone"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 1), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.no-sign", name: names::in_table(&NAMES, "symbols.no-sign"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 2), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.no-smoking", name: names::in_table(&NAMES, "symbols.no-smoking"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 3), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.warning-sign", name: names::in_table(&NAMES, "symbols.warning-sign"), width: 1.968503937007874, height: 1.5748031496062993, identity: (728, 4), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.square-box", name: names::in_table(&NAMES, "symbols.square-box"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 5), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.information", name: names::in_table(&NAMES, "symbols.information"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 6), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.airport", name: names::in_table(&NAMES, "symbols.airport"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 7), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.rail-transportation", name: names::in_table(&NAMES, "symbols.rail-transportation"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 8), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.bus-station", name: names::in_table(&NAMES, "symbols.bus-station"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 9), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.bicycle", name: names::in_table(&NAMES, "symbols.bicycle"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 10), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.service-station", name: names::in_table(&NAMES, "symbols.service-station"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 11), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.men", name: names::in_table(&NAMES, "symbols.men"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 12), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.women", name: names::in_table(&NAMES, "symbols.women"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 13), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.handicap", name: names::in_table(&NAMES, "symbols.handicap"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 14), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.coffee", name: names::in_table(&NAMES, "symbols.coffee"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 15), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.dining", name: names::in_table(&NAMES, "symbols.dining"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 16), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.drinks", name: names::in_table(&NAMES, "symbols.drinks"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 17), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.telephone", name: names::in_table(&NAMES, "symbols.telephone"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 18), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.lodging", name: names::in_table(&NAMES, "symbols.lodging"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 19), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.post", name: names::in_table(&NAMES, "symbols.post"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 20), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.park", name: names::in_table(&NAMES, "symbols.park"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 21), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.stair", name: names::in_table(&NAMES, "symbols.stair"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 22), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.trash-bin", name: names::in_table(&NAMES, "symbols.trash-bin"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 23), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.fragile", name: names::in_table(&NAMES, "symbols.fragile"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 24), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.radioactive", name: names::in_table(&NAMES, "symbols.radioactive"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 25), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.biohazard", name: names::in_table(&NAMES, "symbols.biohazard"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 26), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.recycle-1", name: names::in_table(&NAMES, "symbols.recycle-1"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 27), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.recycle-2", name: names::in_table(&NAMES, "symbols.recycle-2"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 28), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.sunny", name: names::in_table(&NAMES, "symbols.sunny"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 29), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.partly-cloudy", name: names::in_table(&NAMES, "symbols.partly-cloudy"), width: 1.7716535433070868, height: 1.1811023622047245, identity: (728, 30), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.cloudy", name: names::in_table(&NAMES, "symbols.cloudy"), width: 1.5748031496062993, height: 0.984251968503937, identity: (728, 31), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.rain", name: names::in_table(&NAMES, "symbols.rain"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 32), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.lightning", name: names::in_table(&NAMES, "symbols.lightning"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 33), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "symbols.storm", name: names::in_table(&NAMES, "symbols.storm"), width: 1.5748031496062993, height: 1.5748031496062993, identity: (728, 34), outline: FIGURE, points: &[], more: &PLAIN },
];

static CAT_TITLE_BLOCKS_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(210.0, 297.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(210.0, 297.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_03: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(210.0, 297.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_04: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 12.5)) },
    data: &[],
    actions: &[
        ActionRow::new("N1stAngleProjection", "1st Angle Projection")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("Projection"), value: Literal::Number(1.0) }),
        ActionRow::new("N3rdAngleProjection", "3rd Angle Projection")
            .does(Behaviour::Choose { cell: Local::User("Projection"), value: Literal::Number(3.0) }),
    ],
    user: &[UserRow { name: "Projection", value: UserValue::Formula("1.0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_TITLE_BLOCKS_05: [FieldDef; 1] = [FieldDef { row: "Metric", label: "metric", kind: FieldKind::String, value: "0", prompt: "" }];
static DRESS_TITLE_BLOCKS_05: Dress = Dress { data: &DATA_TITLE_BLOCKS_05, text: TextSpec::Fields(&super::titles::SI), ..Dress::NONE };
static MORE_TITLE_BLOCKS_05: More = More { dress: Some(&DRESS_TITLE_BLOCKS_05), hidden: false, brings: &[] };
static CAT_TITLE_BLOCKS_05: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TITLE_BLOCKS_05,
    actions: &[
        ActionRow::new("SolidSISymbol", "Solid SI Symbol")
            .checked()
            .does(Behaviour::Choose { cell: Local::User("Hollow"), value: Literal::Number(0.0) }),
        ActionRow::new("HollowMetricSISymbol", "Hollow \"Metric\" SI Symbol")
            .does(Behaviour::Choose { cell: Local::User("Hollow"), value: Literal::Number(1.0) }),
    ],
    user: &[UserRow { name: "Hollow", value: UserValue::Formula("0.0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_TITLE_BLOCKS_06: [FieldDef; 1] = [FieldDef { row: "OF", label: "OF", kind: FieldKind::String, value: "0", prompt: "" }];
static DRESS_TITLE_BLOCKS_06: Dress = Dress { data: &DATA_TITLE_BLOCKS_06, text: TextSpec::None, ..Dress::NONE };
static MORE_TITLE_BLOCKS_06: More = More { dress: Some(&DRESS_TITLE_BLOCKS_06), hidden: false, brings: &[] };
static CAT_TITLE_BLOCKS_06: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 7.625, height: 2.5 }, metric: mm(200.0, 60.0) },
    data: &DATA_TITLE_BLOCKS_06,
    actions: &[ActionRow::new("OpenForEditing", "Open For Editing...").does(Behaviour::Toggle { cell: Local::User("Editing") })],
    user: &[UserRow { name: "Editing", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_TITLE_BLOCKS_07: [FieldDef; 1] = [FieldDef { row: "OF", label: "OF", kind: FieldKind::String, value: "0", prompt: "" }];
static DRESS_TITLE_BLOCKS_07: Dress = Dress { data: &DATA_TITLE_BLOCKS_07, text: TextSpec::None, ..Dress::NONE };
static MORE_TITLE_BLOCKS_07: More = More { dress: Some(&DRESS_TITLE_BLOCKS_07), hidden: false, brings: &[] };
static CAT_TITLE_BLOCKS_07: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 6.25, height: 1.75 }, metric: mm(160.0, 45.0) },
    data: &DATA_TITLE_BLOCKS_07,
    actions: &[ActionRow::new("OpenForEditing", "Open For Editing...").does(Behaviour::Toggle { cell: Local::User("Editing") })],
    user: &[UserRow { name: "Editing", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_TITLE_BLOCKS_08: [FieldDef; 1] = [FieldDef { row: "OF", label: "OF", kind: FieldKind::String, value: "0", prompt: "" }];
static DRESS_TITLE_BLOCKS_08: Dress = Dress { data: &DATA_TITLE_BLOCKS_08, text: TextSpec::None, ..Dress::NONE };
static MORE_TITLE_BLOCKS_08: More = More { dress: Some(&DRESS_TITLE_BLOCKS_08), hidden: false, brings: &[] };
static CAT_TITLE_BLOCKS_08: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(200.0, 25.0)) },
    data: &DATA_TITLE_BLOCKS_08,
    actions: &[ActionRow::new("OpenForEditing", "Open For Editing...").does(Behaviour::Toggle { cell: Local::User("Editing") })],
    user: &[UserRow { name: "Editing", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_TITLE_BLOCKS_09: [FieldDef; 1] = [FieldDef { row: "OF", label: "OF", kind: FieldKind::String, value: "0", prompt: "" }];
static DRESS_TITLE_BLOCKS_09: Dress = Dress { data: &DATA_TITLE_BLOCKS_09, text: TextSpec::None, ..Dress::NONE };
static MORE_TITLE_BLOCKS_09: More = More { dress: Some(&DRESS_TITLE_BLOCKS_09), hidden: false, brings: &[] };
static CAT_TITLE_BLOCKS_09: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 6.25, height: 1.0 }, metric: mm(180.0, 25.0) },
    data: &DATA_TITLE_BLOCKS_09,
    actions: &[ActionRow::new("OpenForEditing", "Open For Editing...").does(Behaviour::Toggle { cell: Local::User("Editing") })],
    user: &[UserRow { name: "Editing", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_10: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(180.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("OpenForEditing", "Open For Editing...").does(Behaviour::Toggle { cell: Local::User("Editing") })],
    user: &[UserRow { name: "Editing", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_11: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(140.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("OpenForEditing", "Open For Editing...").does(Behaviour::Toggle { cell: Local::User("Editing") })],
    user: &[UserRow { name: "Editing", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_12: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(160.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("OpenForEditing", "Open For Editing...").does(Behaviour::Toggle { cell: Local::User("Editing") })],
    user: &[UserRow { name: "Editing", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_13: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(120.0, 10.0)) },
    data: &[],
    actions: &[ActionRow::new("OpenForEditing", "Open For Editing...").does(Behaviour::Toggle { cell: Local::User("Editing") })],
    user: &[UserRow { name: "Editing", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_14: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 3.0, height: 0.25 }, metric: mm(100.0, 5.0) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_15: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 4.0, height: 0.25 }, metric: mm(100.0, 5.0) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_16: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 2.75, height: 0.25 }, metric: mm(75.0, 5.0) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_17: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.25, height: 1.25 }, metric: mm(35.0, 25.0) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_18: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.0, 25.0)) },
    data: &[],
    actions: &[],
    user: &[],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_19: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 5.0, height: 0.25 }, metric: mm(40.0, 7.5) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_20: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 7.5)) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_21: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 0.375 }, metric: mm(40.0, 7.5) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_22: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 0.375 }, metric: mm(40.0, 7.5) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_23: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 0.375 }, metric: mm(40.0, 7.5) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_24: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 0.375 }, metric: mm(40.0, 7.5) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_25: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 7.5)) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_26: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 7.5)) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_27: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 7.5)) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_28: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 0.25 }, metric: mm(40.0, 5.0) },
    data: &[],
    actions: &[ActionRow::new("LabelAbove", "Label Above").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(0.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("1") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
static CAT_TITLE_BLOCKS_29: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.5, height: 0.375 }, metric: mm(40.0, 7.5) },
    data: &[],
    actions: &[ActionRow::new("LabelAtLeft", "Label At Left").does(Behaviour::Choose { cell: Local::User("LabelLeft"), value: Literal::Number(1.0) })],
    user: &[UserRow { name: "LabelLeft", value: UserValue::Formula("0") }],
    layers: &[],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};

/// The masters of `title-blocks`, in DiaCraft's order.
#[rustfmt::skip]
pub(super) static TITLE_BLOCKS: [MasterSpec; 29] = [
    MasterSpec { id: "title-blocks.zones-4", name: names::in_table(&NAMES, "title-blocks.zones-4"), width: 8.267716535433072, height: 11.692913385826772, identity: (729, 1), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.zones-8", name: names::in_table(&NAMES, "title-blocks.zones-8"), width: 8.267716535433072, height: 11.692913385826772, identity: (729, 2), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.frame", name: names::in_table(&NAMES, "title-blocks.frame"), width: 8.267716535433072, height: 11.692913385826772, identity: (729, 3), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.projection-symbol", name: names::in_table(&NAMES, "title-blocks.projection-symbol"), width: 0.984251968503937, height: 0.4921259842519685, identity: (729, 4), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.si-symbol", name: names::in_table(&NAMES, "title-blocks.si-symbol"), width: 0.5905511811023623, height: 0.5905511811023623, identity: (729, 5), outline: FIGURE, points: &[], more: &MORE_TITLE_BLOCKS_05 },
    MasterSpec { id: "title-blocks.title-block-large", name: names::in_table(&NAMES, "title-blocks.title-block-large"), width: 7.874015748031496, height: 2.362204724409449, identity: (729, 6), outline: FIGURE, points: &[], more: &MORE_TITLE_BLOCKS_06 },
    MasterSpec { id: "title-blocks.title-block-small", name: names::in_table(&NAMES, "title-blocks.title-block-small"), width: 6.299212598425197, height: 1.7716535433070868, identity: (729, 7), outline: FIGURE, points: &[], more: &MORE_TITLE_BLOCKS_07 },
    MasterSpec { id: "title-blocks.continuation-sheet-large", name: names::in_table(&NAMES, "title-blocks.continuation-sheet-large"), width: 7.874015748031496, height: 0.984251968503937, identity: (729, 8), outline: FIGURE, points: &[], more: &MORE_TITLE_BLOCKS_08 },
    MasterSpec { id: "title-blocks.continuation-sheet-small", name: names::in_table(&NAMES, "title-blocks.continuation-sheet-small"), width: 7.086614173228347, height: 0.984251968503937, identity: (729, 9), outline: FIGURE, points: &[], more: &MORE_TITLE_BLOCKS_09 },
    MasterSpec { id: "title-blocks.revision-zone-large", name: names::in_table(&NAMES, "title-blocks.revision-zone-large"), width: 7.086614173228347, height: 0.3937007874015748, identity: (729, 10), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.revision-zone-small", name: names::in_table(&NAMES, "title-blocks.revision-zone-small"), width: 5.511811023622047, height: 0.3937007874015748, identity: (729, 11), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.revision-large", name: names::in_table(&NAMES, "title-blocks.revision-large"), width: 6.299212598425197, height: 0.3937007874015748, identity: (729, 12), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.revision-small", name: names::in_table(&NAMES, "title-blocks.revision-small"), width: 4.724409448818898, height: 0.3937007874015748, identity: (729, 13), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.revisions-block", name: names::in_table(&NAMES, "title-blocks.revisions-block"), width: 3.937007874015748, height: 0.1968503937007874, identity: (729, 14), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.parts-list-block", name: names::in_table(&NAMES, "title-blocks.parts-list-block"), width: 3.937007874015748, height: 0.1968503937007874, identity: (729, 15), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.section-header", name: names::in_table(&NAMES, "title-blocks.section-header"), width: 2.952755905511811, height: 0.1968503937007874, identity: (729, 16), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.5-ruled-column", name: names::in_table(&NAMES, "title-blocks.5-ruled-column"), width: 1.3779527559055118, height: 0.984251968503937, identity: (729, 17), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.15-ruled-column", name: names::in_table(&NAMES, "title-blocks.15-ruled-column"), width: 1.3779527559055118, height: 0.984251968503937, identity: (729, 18), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.title", name: names::in_table(&NAMES, "title-blocks.title"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 19), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.description", name: names::in_table(&NAMES, "title-blocks.description"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 20), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.date", name: names::in_table(&NAMES, "title-blocks.date"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 21), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.drawn-by", name: names::in_table(&NAMES, "title-blocks.drawn-by"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 22), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.revised", name: names::in_table(&NAMES, "title-blocks.revised"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 23), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.scale", name: names::in_table(&NAMES, "title-blocks.scale"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 24), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.page-number", name: names::in_table(&NAMES, "title-blocks.page-number"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 25), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.filename", name: names::in_table(&NAMES, "title-blocks.filename"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 26), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.file-path", name: names::in_table(&NAMES, "title-blocks.file-path"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 27), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.block-side-label", name: names::in_table(&NAMES, "title-blocks.block-side-label"), width: 1.5748031496062993, height: 0.1968503937007874, identity: (729, 28), outline: FIGURE, points: &[], more: &PLAIN },
    MasterSpec { id: "title-blocks.block-top-label", name: names::in_table(&NAMES, "title-blocks.block-top-label"), width: 1.5748031496062993, height: 0.29527559055118113, identity: (729, 29), outline: FIGURE, points: &[], more: &PLAIN },
];

const DATA_DIM_ARCHITECTURAL_01: [FieldDef; 5] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Don't Show Units",
        prompt: "",
    },
    FieldDef {
        row: "ExtensionLines",
        label: "Extension Lines",
        kind: FieldKind::FixedList("Both;End only;Begin only;Neither"),
        value: "Both",
        prompt: "",
    },
    FieldDef { row: "Angle", label: "Angle", kind: FieldKind::Number, value: "0.0000", prompt: "" },
];
static DRESS_DIM_ARCHITECTURAL_01: Dress = Dress { data: &DATA_DIM_ARCHITECTURAL_01, text: TextSpec::Fields(&super::dims::LENGTH), ..Dress::NONE };
static MORE_DIM_ARCHITECTURAL_01: More = More { dress: Some(&DRESS_DIM_ARCHITECTURAL_01), hidden: false, brings: &[] };
static CAT_DIM_ARCHITECTURAL_01: Catalog = Catalog {
    sizes: Sizes::Observed { us: Some(Size { width: 1.0, height: 0.2755905511811024 }), metric: None },
    data: &DATA_DIM_ARCHITECTURAL_01,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};
const DATA_DIM_ARCHITECTURAL_02: [FieldDef; 4] = [
    FieldDef { row: "Precision", label: "Precision", kind: FieldKind::FixedList("0;0.0;0.00;0.000;0.0000"), value: "0.00", prompt: "" },
    FieldDef {
        row: "Units",
        label: "Units",
        kind: FieldKind::FixedList(
            "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers",
        ),
        value: "Use Drawing Page's Units",
        prompt: "",
    },
    FieldDef {
        row: "UnitsDisplay",
        label: "Units Display",
        kind: FieldKind::FixedList("Don't Show Units;Show Units"),
        value: "Show Units",
        prompt: "",
    },
    FieldDef { row: "Shp_text", label: "", kind: FieldKind::String, value: "Room :", prompt: "" },
];
static DRESS_DIM_ARCHITECTURAL_02: Dress = Dress { data: &DATA_DIM_ARCHITECTURAL_02, text: TextSpec::Fields(&super::dims::ROOM), ..Dress::NONE };
static MORE_DIM_ARCHITECTURAL_02: More = More { dress: Some(&DRESS_DIM_ARCHITECTURAL_02), hidden: false, brings: &[] };
static CAT_DIM_ARCHITECTURAL_02: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 50.0)) },
    data: &DATA_DIM_ARCHITECTURAL_02,
    actions: &[
        ActionRow::new("PrecisionUnits", "Precision & Units...").does(Behaviour::Open(Dialog::ShapeData(&["Precision", "Units", "UnitsDisplay"]))),
        ActionRow::new("SetAsPageDefault", "Set As Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::SET_PAGE_DEFAULT)),
        ActionRow::new("RevertToPageDefault", "Revert To Page Default").does(Behaviour::Run(crate::stencil::hooks::dims::REVERT_TO_PAGE_DEFAULT)),
    ],
    user: &[],
    layers: &["Dimensions"],
    points: Points::Observed(0),
    unknown: &["the US file's size and fields", "double-click and link behaviour", "what dragging a handle does"],
    pattern: None,
    ..Catalog::NONE
};

/// The masters `dimensioning-architectural` defines itself; it lists the others of Dimensioning - Engineering ([`DIM_ARCHITECTURAL_MEMBERS`]).
#[rustfmt::skip]
pub(super) static DIM_ARCHITECTURAL: [MasterSpec; 2] = [
    MasterSpec { id: "dimensioning-architectural.horizontal-baseline", name: names::in_table(&NAMES, "dimensioning-architectural.horizontal-baseline"), width: 1.0, height: 0.2755905511811024, identity: (730, 1), outline: LINE, points: &[], more: &MORE_DIM_ARCHITECTURAL_01 },
    MasterSpec { id: "dimensioning-architectural.room-measure", name: names::in_table(&NAMES, "dimensioning-architectural.room-measure"), width: 1.968503937007874, height: 1.968503937007874, identity: (730, 2), outline: FIGURE, points: &[], more: &MORE_DIM_ARCHITECTURAL_02 },
];

/// The listing of `dimensioning-architectural`: the 26 masters in the order the reference's US file lists them (the same order as the engineering stencil's file), its own two and the
/// definitions it shares with Dimensioning - Engineering.
#[rustfmt::skip]
pub(super) static DIM_ARCHITECTURAL_MEMBERS: [Member; 26] = [
    Member::of("dimensioning-architectural.horizontal-baseline"),
    Member::of("dimensioning-engineering.vertical-baseline"),
    Member::of("dimensioning-engineering.horizontal-outside"),
    Member::of("dimensioning-engineering.horizontal"),
    Member::of("dimensioning-engineering.vertical-outside"),
    Member::of("dimensioning-engineering.vertical"),
    Member::of("dimensioning-engineering.aligned-out-even"),
    Member::of("dimensioning-engineering.aligned-out-uneven"),
    Member::of("dimensioning-engineering.aligned-even"),
    Member::of("dimensioning-engineering.aligned-uneven"),
    Member::of("dimensioning-engineering.arc-radius"),
    Member::of("dimensioning-engineering.radius-outside"),
    Member::of("dimensioning-engineering.radius"),
    Member::of("dimensioning-engineering.diameter"),
    Member::of("dimensioning-engineering.diameter-outside"),
    Member::of("dimensioning-engineering.angle-center"),
    Member::of("dimensioning-engineering.angle-uneven"),
    Member::of("dimensioning-engineering.angle-even"),
    Member::of("dimensioning-engineering.angle-outside"),
    Member::of("dimensioning-engineering.ordinate-horizontal"),
    Member::of("dimensioning-engineering.ordinate-multi-horizontal"),
    Member::of("dimensioning-engineering.ordinate-vertical"),
    Member::of("dimensioning-engineering.ordinate-multi-vertical"),
    Member::of("dimensioning-architectural.room-measure"),
    Member::of("dimensioning-engineering.centerline"),
    Member::of("dimensioning-engineering.special-characters"),
];

/// What the catalogue holds of each master, by identity.
#[rustfmt::skip]
pub(super) static CATALOG: [((u16, u16), &Catalog); 282] = [
    ((720, 1), &CAT_ANNOTATIONS_01),
    ((720, 2), &CAT_ANNOTATIONS_02),
    ((720, 3), &CAT_ANNOTATIONS_03),
    ((720, 4), &CAT_ANNOTATIONS_04),
    ((720, 5), &CAT_ANNOTATIONS_05),
    ((720, 6), &CAT_ANNOTATIONS_06),
    ((720, 7), &CAT_ANNOTATIONS_07),
    ((720, 8), &CAT_ANNOTATIONS_08),
    ((720, 9), &CAT_ANNOTATIONS_09),
    ((720, 10), &CAT_ANNOTATIONS_10),
    ((720, 11), &CAT_ANNOTATIONS_11),
    ((720, 12), &CAT_ANNOTATIONS_12),
    ((720, 13), &CAT_ANNOTATIONS_13),
    ((720, 14), &CAT_ANNOTATIONS_14),
    ((720, 15), &CAT_ANNOTATIONS_15),
    ((720, 16), &CAT_ANNOTATIONS_16),
    ((720, 17), &CAT_ANNOTATIONS_17),
    ((720, 18), &CAT_ANNOTATIONS_18),
    ((720, 19), &CAT_ANNOTATIONS_19),
    ((720, 20), &CAT_ANNOTATIONS_20),
    ((720, 21), &CAT_ANNOTATIONS_21),
    ((720, 22), &CAT_ANNOTATIONS_22),
    ((720, 23), &CAT_ANNOTATIONS_23),
    ((720, 24), &CAT_ANNOTATIONS_24),
    ((720, 25), &CAT_ANNOTATIONS_25),
    ((720, 26), &CAT_ANNOTATIONS_26),
    ((720, 27), &CAT_ANNOTATIONS_27),
    ((720, 28), &CAT_ANNOTATIONS_28),
    ((720, 29), &CAT_ANNOTATIONS_29),
    ((720, 30), &CAT_ANNOTATIONS_30),
    ((720, 31), &CAT_ANNOTATIONS_31),
    ((720, 32), &CAT_ANNOTATIONS_32),
    ((720, 33), &CAT_ANNOTATIONS_33),
    ((720, 34), &CAT_ANNOTATIONS_34),
    ((720, 35), &CAT_ANNOTATIONS_35),
    ((720, 36), &CAT_ANNOTATIONS_36),
    ((720, 37), &CAT_ANNOTATIONS_37),
    ((720, 38), &CAT_ANNOTATIONS_38),
    ((720, 39), &CAT_ANNOTATIONS_39),
    ((721, 1), &CAT_BANNERS_01),
    ((721, 2), &CAT_BANNERS_02),
    ((721, 3), &CAT_BANNERS_03),
    ((721, 4), &CAT_BANNERS_04),
    ((721, 5), &CAT_BANNERS_05),
    ((721, 6), &CAT_BANNERS_06),
    ((721, 7), &CAT_BANNERS_07),
    ((721, 8), &CAT_BANNERS_08),
    ((721, 9), &CAT_BANNERS_09),
    ((721, 10), &CAT_BANNERS_10),
    ((721, 11), &CAT_BANNERS_11),
    ((721, 12), &CAT_BANNERS_12),
    ((721, 13), &CAT_BANNERS_13),
    ((721, 14), &CAT_BANNERS_14),
    ((721, 15), &CAT_BANNERS_15),
    ((721, 16), &CAT_BANNERS_16),
    ((721, 17), &CAT_BANNERS_17),
    ((721, 18), &CAT_BANNERS_18),
    ((721, 19), &CAT_BANNERS_19),
    ((721, 20), &CAT_BANNERS_20),
    ((721, 21), &CAT_BANNERS_21),
    ((721, 22), &CAT_BANNERS_22),
    ((721, 23), &CAT_BANNERS_23),
    ((721, 24), &CAT_BANNERS_24),
    ((721, 25), &CAT_BANNERS_25),
    ((721, 26), &CAT_BANNERS_26),
    ((722, 1), &CAT_LINE_PATTERNS_01),
    ((722, 2), &CAT_LINE_PATTERNS_02),
    ((722, 3), &CAT_LINE_PATTERNS_03),
    ((722, 4), &CAT_LINE_PATTERNS_04),
    ((722, 5), &CAT_LINE_PATTERNS_05),
    ((722, 6), &CAT_LINE_PATTERNS_06),
    ((722, 7), &CAT_LINE_PATTERNS_07),
    ((722, 8), &CAT_LINE_PATTERNS_08),
    ((722, 9), &CAT_LINE_PATTERNS_09),
    ((722, 10), &CAT_LINE_PATTERNS_10),
    ((722, 11), &CAT_LINE_PATTERNS_11),
    ((722, 12), &CAT_LINE_PATTERNS_12),
    ((722, 13), &CAT_LINE_PATTERNS_13),
    ((722, 14), &CAT_LINE_PATTERNS_14),
    ((722, 15), &CAT_LINE_PATTERNS_15),
    ((722, 16), &CAT_LINE_PATTERNS_16),
    ((722, 17), &CAT_LINE_PATTERNS_17),
    ((722, 18), &CAT_LINE_PATTERNS_18),
    ((722, 19), &CAT_LINE_PATTERNS_19),
    ((722, 20), &CAT_LINE_PATTERNS_20),
    ((722, 21), &CAT_LINE_PATTERNS_21),
    ((722, 22), &CAT_LINE_PATTERNS_22),
    ((722, 23), &CAT_LINE_PATTERNS_23),
    ((722, 24), &CAT_LINE_PATTERNS_24),
    ((722, 25), &CAT_LINE_PATTERNS_25),
    ((723, 1), &CAT_FILL_SCALED_01),
    ((723, 2), &CAT_FILL_SCALED_02),
    ((723, 3), &CAT_FILL_SCALED_03),
    ((723, 4), &CAT_FILL_SCALED_04),
    ((723, 5), &CAT_FILL_SCALED_05),
    ((723, 6), &CAT_FILL_SCALED_06),
    ((723, 7), &CAT_FILL_SCALED_07),
    ((723, 8), &CAT_FILL_SCALED_08),
    ((723, 9), &CAT_FILL_SCALED_09),
    ((723, 10), &CAT_FILL_SCALED_10),
    ((724, 1), &CAT_FILL_UNSCALED_01),
    ((724, 2), &CAT_FILL_UNSCALED_02),
    ((724, 3), &CAT_FILL_UNSCALED_03),
    ((724, 4), &CAT_FILL_UNSCALED_04),
    ((724, 5), &CAT_FILL_UNSCALED_05),
    ((724, 6), &CAT_FILL_UNSCALED_06),
    ((724, 7), &CAT_FILL_UNSCALED_07),
    ((724, 8), &CAT_FILL_UNSCALED_08),
    ((724, 9), &CAT_FILL_UNSCALED_09),
    ((724, 10), &CAT_FILL_UNSCALED_10),
    ((724, 11), &CAT_FILL_UNSCALED_11),
    ((724, 12), &CAT_FILL_UNSCALED_12),
    ((724, 13), &CAT_FILL_UNSCALED_13),
    ((724, 14), &CAT_FILL_UNSCALED_14),
    ((724, 15), &CAT_FILL_UNSCALED_15),
    ((724, 16), &CAT_FILL_UNSCALED_16),
    ((724, 17), &CAT_FILL_UNSCALED_17),
    ((724, 18), &CAT_FILL_UNSCALED_18),
    ((724, 19), &CAT_FILL_UNSCALED_19),
    ((724, 20), &CAT_FILL_UNSCALED_20),
    ((724, 21), &CAT_FILL_UNSCALED_21),
    ((724, 22), &CAT_FILL_UNSCALED_22),
    ((724, 23), &CAT_FILL_UNSCALED_23),
    ((724, 24), &CAT_FILL_UNSCALED_24),
    ((724, 25), &CAT_FILL_UNSCALED_25),
    ((724, 26), &CAT_FILL_UNSCALED_26),
    ((724, 27), &CAT_FILL_UNSCALED_27),
    ((724, 28), &CAT_FILL_UNSCALED_28),
    ((724, 29), &CAT_FILL_UNSCALED_29),
    ((724, 30), &CAT_FILL_UNSCALED_30),
    ((724, 31), &CAT_FILL_UNSCALED_31),
    ((724, 32), &CAT_FILL_UNSCALED_32),
    ((724, 33), &CAT_FILL_UNSCALED_33),
    ((724, 34), &CAT_FILL_UNSCALED_34),
    ((724, 35), &CAT_FILL_UNSCALED_35),
    ((724, 36), &CAT_FILL_UNSCALED_36),
    ((724, 37), &CAT_FILL_UNSCALED_37),
    ((724, 38), &CAT_FILL_UNSCALED_38),
    ((724, 39), &CAT_FILL_UNSCALED_39),
    ((724, 40), &CAT_FILL_UNSCALED_40),
    ((724, 41), &CAT_FILL_UNSCALED_41),
    ((724, 42), &CAT_FILL_UNSCALED_42),
    ((724, 43), &CAT_FILL_UNSCALED_43),
    ((724, 44), &CAT_FILL_UNSCALED_44),
    ((724, 45), &CAT_FILL_UNSCALED_45),
    ((724, 46), &CAT_FILL_UNSCALED_46),
    ((725, 1), &CAT_DIM_ENGINEERING_01),
    ((725, 2), &CAT_DIM_ENGINEERING_02),
    ((725, 3), &CAT_DIM_ENGINEERING_03),
    ((725, 4), &CAT_DIM_ENGINEERING_04),
    ((725, 5), &CAT_DIM_ENGINEERING_05),
    ((725, 6), &CAT_DIM_ENGINEERING_06),
    ((725, 7), &CAT_DIM_ENGINEERING_07),
    ((725, 8), &CAT_DIM_ENGINEERING_08),
    ((725, 9), &CAT_DIM_ENGINEERING_09),
    ((725, 10), &CAT_DIM_ENGINEERING_10),
    ((725, 11), &CAT_DIM_ENGINEERING_11),
    ((725, 12), &CAT_DIM_ENGINEERING_12),
    ((725, 13), &CAT_DIM_ENGINEERING_13),
    ((725, 14), &CAT_DIM_ENGINEERING_14),
    ((725, 15), &CAT_DIM_ENGINEERING_15),
    ((725, 16), &CAT_DIM_ENGINEERING_16),
    ((725, 17), &CAT_DIM_ENGINEERING_17),
    ((725, 18), &CAT_DIM_ENGINEERING_18),
    ((725, 19), &CAT_DIM_ENGINEERING_19),
    ((725, 20), &CAT_DIM_ENGINEERING_20),
    ((725, 21), &CAT_DIM_ENGINEERING_21),
    ((725, 22), &CAT_DIM_ENGINEERING_22),
    ((725, 23), &CAT_DIM_ENGINEERING_23),
    ((725, 24), &CAT_DIM_ENGINEERING_24),
    ((725, 25), &CAT_DIM_ENGINEERING_25),
    ((725, 26), &CAT_DIM_ENGINEERING_26),
    ((726, 1), &CAT_DRAWING_TOOLS_01),
    ((726, 2), &CAT_DRAWING_TOOLS_02),
    ((726, 3), &CAT_DRAWING_TOOLS_03),
    ((726, 4), &CAT_DRAWING_TOOLS_04),
    ((726, 5), &CAT_DRAWING_TOOLS_05),
    ((726, 6), &CAT_DRAWING_TOOLS_06),
    ((726, 7), &CAT_DRAWING_TOOLS_07),
    ((726, 8), &CAT_DRAWING_TOOLS_08),
    ((726, 9), &CAT_DRAWING_TOOLS_09),
    ((726, 10), &CAT_DRAWING_TOOLS_10),
    ((726, 11), &CAT_DRAWING_TOOLS_11),
    ((726, 12), &CAT_DRAWING_TOOLS_12),
    ((726, 13), &CAT_DRAWING_TOOLS_13),
    ((726, 14), &CAT_DRAWING_TOOLS_14),
    ((726, 15), &CAT_DRAWING_TOOLS_15),
    ((726, 16), &CAT_DRAWING_TOOLS_16),
    ((726, 17), &CAT_DRAWING_TOOLS_17),
    ((726, 18), &CAT_DRAWING_TOOLS_18),
    ((726, 19), &CAT_DRAWING_TOOLS_19),
    ((726, 20), &CAT_DRAWING_TOOLS_20),
    ((726, 21), &CAT_DRAWING_TOOLS_21),
    ((726, 22), &CAT_DRAWING_TOOLS_22),
    ((726, 23), &CAT_DRAWING_TOOLS_23),
    ((726, 24), &CAT_DRAWING_TOOLS_24),
    ((726, 25), &CAT_DRAWING_TOOLS_25),
    ((726, 26), &CAT_DRAWING_TOOLS_26),
    ((726, 27), &CAT_DRAWING_TOOLS_27),
    ((726, 28), &CAT_DRAWING_TOOLS_28),
    ((726, 29), &CAT_DRAWING_TOOLS_29),
    ((726, 30), &CAT_DRAWING_TOOLS_30),
    ((726, 31), &CAT_DRAWING_TOOLS_31),
    ((727, 1), &CAT_ICON_SETS_01),
    ((727, 2), &CAT_ICON_SETS_02),
    ((727, 3), &CAT_ICON_SETS_03),
    ((727, 4), &CAT_ICON_SETS_04),
    ((727, 5), &CAT_ICON_SETS_05),
    ((727, 6), &CAT_ICON_SETS_06),
    ((727, 7), &CAT_ICON_SETS_07),
    ((727, 8), &CAT_ICON_SETS_08),
    ((727, 9), &CAT_ICON_SETS_09),
    ((727, 10), &CAT_ICON_SETS_10),
    ((727, 11), &CAT_ICON_SETS_11),
    ((727, 12), &CAT_ICON_SETS_12),
    ((727, 13), &CAT_ICON_SETS_13),
    ((727, 14), &CAT_ICON_SETS_14),
    ((728, 1), &CAT_SYMBOLS_01),
    ((728, 2), &CAT_SYMBOLS_02),
    ((728, 3), &CAT_SYMBOLS_03),
    ((728, 4), &CAT_SYMBOLS_04),
    ((728, 5), &CAT_SYMBOLS_05),
    ((728, 6), &CAT_SYMBOLS_06),
    ((728, 7), &CAT_SYMBOLS_07),
    ((728, 8), &CAT_SYMBOLS_08),
    ((728, 9), &CAT_SYMBOLS_09),
    ((728, 10), &CAT_SYMBOLS_10),
    ((728, 11), &CAT_SYMBOLS_11),
    ((728, 12), &CAT_SYMBOLS_12),
    ((728, 13), &CAT_SYMBOLS_13),
    ((728, 14), &CAT_SYMBOLS_14),
    ((728, 15), &CAT_SYMBOLS_15),
    ((728, 16), &CAT_SYMBOLS_16),
    ((728, 17), &CAT_SYMBOLS_17),
    ((728, 18), &CAT_SYMBOLS_18),
    ((728, 19), &CAT_SYMBOLS_19),
    ((728, 20), &CAT_SYMBOLS_20),
    ((728, 21), &CAT_SYMBOLS_21),
    ((728, 22), &CAT_SYMBOLS_22),
    ((728, 23), &CAT_SYMBOLS_23),
    ((728, 24), &CAT_SYMBOLS_24),
    ((728, 25), &CAT_SYMBOLS_25),
    ((728, 26), &CAT_SYMBOLS_26),
    ((728, 27), &CAT_SYMBOLS_27),
    ((728, 28), &CAT_SYMBOLS_28),
    ((728, 29), &CAT_SYMBOLS_29),
    ((728, 30), &CAT_SYMBOLS_30),
    ((728, 31), &CAT_SYMBOLS_31),
    ((728, 32), &CAT_SYMBOLS_32),
    ((728, 33), &CAT_SYMBOLS_33),
    ((728, 34), &CAT_SYMBOLS_34),
    ((729, 1), &CAT_TITLE_BLOCKS_01),
    ((729, 2), &CAT_TITLE_BLOCKS_02),
    ((729, 3), &CAT_TITLE_BLOCKS_03),
    ((729, 4), &CAT_TITLE_BLOCKS_04),
    ((729, 5), &CAT_TITLE_BLOCKS_05),
    ((729, 6), &CAT_TITLE_BLOCKS_06),
    ((729, 7), &CAT_TITLE_BLOCKS_07),
    ((729, 8), &CAT_TITLE_BLOCKS_08),
    ((729, 9), &CAT_TITLE_BLOCKS_09),
    ((729, 10), &CAT_TITLE_BLOCKS_10),
    ((729, 11), &CAT_TITLE_BLOCKS_11),
    ((729, 12), &CAT_TITLE_BLOCKS_12),
    ((729, 13), &CAT_TITLE_BLOCKS_13),
    ((729, 14), &CAT_TITLE_BLOCKS_14),
    ((729, 15), &CAT_TITLE_BLOCKS_15),
    ((729, 16), &CAT_TITLE_BLOCKS_16),
    ((729, 17), &CAT_TITLE_BLOCKS_17),
    ((729, 18), &CAT_TITLE_BLOCKS_18),
    ((729, 19), &CAT_TITLE_BLOCKS_19),
    ((729, 20), &CAT_TITLE_BLOCKS_20),
    ((729, 21), &CAT_TITLE_BLOCKS_21),
    ((729, 22), &CAT_TITLE_BLOCKS_22),
    ((729, 23), &CAT_TITLE_BLOCKS_23),
    ((729, 24), &CAT_TITLE_BLOCKS_24),
    ((729, 25), &CAT_TITLE_BLOCKS_25),
    ((729, 26), &CAT_TITLE_BLOCKS_26),
    ((729, 27), &CAT_TITLE_BLOCKS_27),
    ((729, 28), &CAT_TITLE_BLOCKS_28),
    ((729, 29), &CAT_TITLE_BLOCKS_29),
    ((730, 1), &CAT_DIM_ARCHITECTURAL_01),
    ((730, 2), &CAT_DIM_ARCHITECTURAL_02),
];

/// The name a person reads of each master.
#[rustfmt::skip]
pub(super) static NAMES: [(&str, &str); 282] = [
    ("annotations.callout-curved", "Callout - curved"),
    ("annotations.callout-bent", "Callout - bent"),
    ("annotations.callout-straight", "Callout - straight"),
    ("annotations.circle-callout", "Circle callout"),
    ("annotations.oval-callout", "Oval callout"),
    ("annotations.box-callout", "Box callout"),
    ("annotations.12pt-text", "12pt. text"),
    ("annotations.8pt-text", "8pt. text"),
    ("annotations.6pt-text", "6pt. text"),
    ("annotations.5-ruled-column", "5 ruled column"),
    ("annotations.15-ruled-column", "15 ruled column"),
    ("annotations.info-line", "Info. line"),
    ("annotations.break-line", "Break line"),
    ("annotations.section-1", "Section 1"),
    ("annotations.section-2", "Section 2"),
    ("annotations.section-3", "Section 3"),
    ("annotations.reference-plane-site", "Reference plane (site)"),
    ("annotations.reference-plane-1", "Reference plane 1"),
    ("annotations.reference-plane-2", "Reference plane 2"),
    ("annotations.benchmark", "Benchmark"),
    ("annotations.level", "Level"),
    ("annotations.datum", "Datum"),
    ("annotations.ceiling", "Ceiling"),
    ("annotations.north-arrow-1", "North arrow 1"),
    ("annotations.north-arrow-2", "North arrow 2"),
    ("annotations.north-arrow-3", "North arrow 3"),
    ("annotations.north-arrow-4", "North arrow 4"),
    ("annotations.north-arrow-5", "North arrow 5"),
    ("annotations.drawing-scale", "Drawing scale"),
    ("annotations.scale-symbol", "Scale symbol"),
    ("annotations.revision-cloud", "Revision cloud"),
    ("annotations.note-symbol", "Note symbol"),
    ("annotations.reference-triangle", "Reference triangle"),
    ("annotations.reference-rectangle", "Reference rectangle"),
    ("annotations.reference-hexagon", "Reference hexagon"),
    ("annotations.reference-oval", "Reference oval"),
    ("annotations.reference-circle", "Reference circle"),
    ("annotations.reference-callout-1", "Reference callout 1"),
    ("annotations.reference-callout-2", "Reference callout 2"),
    ("banners.rolled-ribbon", "Rolled Ribbon"),
    ("banners.double-folded-ribbon", "Double Folded Ribbon"),
    ("banners.single-folded-ribbon", "Single Folded Ribbon"),
    ("banners.up-ribbon", "Up Ribbon"),
    ("banners.badge-ribbon", "Badge Ribbon"),
    ("banners.circular-banner-1", "Circular Banner 1"),
    ("banners.circular-banner-2", "Circular Banner 2"),
    ("banners.vertical-banner", "Vertical Banner"),
    ("banners.rounded-rectangle-banner-1", "Rounded Rectangle Banner 1"),
    ("banners.rounded-rectangle-banner-2", "Rounded Rectangle Banner 2"),
    ("banners.company-name", "Company Name"),
    ("banners.quoted-text", "Quoted Text"),
    ("banners.paragraph-text-1", "Paragraph Text 1"),
    ("banners.paragraph-text-2", "Paragraph Text 2"),
    ("banners.bulleted-text", "Bulleted Text"),
    ("banners.numbered-text", "Numbered Text"),
    ("banners.title-block", "Title Block"),
    ("banners.title-and-description-block", "Title and Description Block"),
    ("banners.title-and-sub-title-block-1", "Title and Sub-Title Block 1"),
    ("banners.title-and-sub-title-block-2", "Title and Sub-Title Block 2"),
    ("banners.title-and-sub-title-block-3", "Title and Sub-Title Block 3"),
    ("banners.title-and-sub-title-block-4", "Title and Sub-Title Block 4"),
    ("banners.title-and-sub-title-block-5", "Title and Sub-Title Block 5"),
    ("banners.date-block-1", "Date Block 1"),
    ("banners.date-block-2", "Date Block 2"),
    ("banners.signature-block", "Signature Block"),
    ("line-patterns.pattern-help", "Pattern help"),
    ("line-patterns.border", "Border"),
    ("line-patterns.border2", "Border2"),
    ("line-patterns.borderx2", "BorderX2"),
    ("line-patterns.center", "Center"),
    ("line-patterns.center2", "Center2"),
    ("line-patterns.centerx2", "CenterX2"),
    ("line-patterns.dashdot", "Dashdot"),
    ("line-patterns.dashdot2", "Dashdot2"),
    ("line-patterns.dashdotx2", "DashdotX2"),
    ("line-patterns.dashed", "Dashed"),
    ("line-patterns.dashed2", "Dashed2"),
    ("line-patterns.dashedx2", "DashedX2"),
    ("line-patterns.divide", "Divide"),
    ("line-patterns.divide2", "Divide2"),
    ("line-patterns.dividex2", "DivideX2"),
    ("line-patterns.dot", "Dot"),
    ("line-patterns.dot2", "Dot2"),
    ("line-patterns.dotx2", "DotX2"),
    ("line-patterns.hidden", "Hidden"),
    ("line-patterns.hidden2", "Hidden2"),
    ("line-patterns.hiddenx2", "HiddenX2"),
    ("line-patterns.phantom", "Phantom"),
    ("line-patterns.phantom2", "Phantom2"),
    ("line-patterns.phantomx2", "PhantomX2"),
    ("fill-patterns-scaled.pattern-help", "Pattern help"),
    ("fill-patterns-scaled.brick-running-bond", "Brick, running bond"),
    ("fill-patterns-scaled.brick-english-bond", "Brick, English bond"),
    ("fill-patterns-scaled.herringbone-brick", "Herringbone brick"),
    ("fill-patterns-scaled.brick", "Brick"),
    ("fill-patterns-scaled.brick-and-stone", "Brick and stone"),
    ("fill-patterns-scaled.block-8x16-stretcher-bond", "Block 8 × 16, stretcher bond"),
    ("fill-patterns-scaled.block-8x16-with-joints", "Block 8 × 16 with joints"),
    ("fill-patterns-scaled.block-8x8", "Block 8 × 8"),
    ("fill-patterns-scaled.roof-shakes", "Roof shakes"),
    ("fill-patterns-unscaled.pattern-help", "Pattern help"),
    ("fill-patterns-unscaled.diagonal-lines", "Diagonal lines"),
    ("fill-patterns-unscaled.diagonal-double-lines", "Diagonal double lines"),
    ("fill-patterns-unscaled.diagonal-lines-solid-and-dashed", "Diagonal lines, solid and dashed"),
    ("fill-patterns-unscaled.diagonal-bands", "Diagonal bands"),
    ("fill-patterns-unscaled.diagonal-lines-solid-and-double", "Diagonal lines, single and double"),
    ("fill-patterns-unscaled.diagonal-dash-dot-lines", "Diagonal dash-dot lines"),
    ("fill-patterns-unscaled.diagonal-cross-hatch", "Diagonal cross-hatch"),
    ("fill-patterns-unscaled.diagonal-cross-hatch-dashed", "Diagonal cross-hatch, dashed"),
    ("fill-patterns-unscaled.dashed-lines-iso-02", "Dashed lines, ISO 02"),
    ("fill-patterns-unscaled.dashed-lines-iso-03", "Dashed lines, ISO 03"),
    ("fill-patterns-unscaled.line", "Line"),
    ("fill-patterns-unscaled.dash", "Dash"),
    ("fill-patterns-unscaled.cross", "Cross"),
    ("fill-patterns-unscaled.angle", "Angle"),
    ("fill-patterns-unscaled.stars", "Stars"),
    ("fill-patterns-unscaled.triangle", "Triangle"),
    ("fill-patterns-unscaled.tessellated-triangles", "Tessellated triangles"),
    ("fill-patterns-unscaled.zigzag", "Zigzag"),
    ("fill-patterns-unscaled.square", "Square"),
    ("fill-patterns-unscaled.box", "Box"),
    ("fill-patterns-unscaled.hexagons", "Hexagons"),
    ("fill-patterns-unscaled.honeycomb", "Honeycomb"),
    ("fill-patterns-unscaled.net", "Net"),
    ("fill-patterns-unscaled.net3", "Net3"),
    ("fill-patterns-unscaled.grate", "Grate"),
    ("fill-patterns-unscaled.houndstooth", "Houndstooth"),
    ("fill-patterns-unscaled.dots", "Dots"),
    ("fill-patterns-unscaled.parquet", "Parquet"),
    ("fill-patterns-unscaled.brass", "Brass"),
    ("fill-patterns-unscaled.steel", "Steel"),
    ("fill-patterns-unscaled.plasti", "Plasti"),
    ("fill-patterns-unscaled.plast", "Plast"),
    ("fill-patterns-unscaled.cork", "Cork"),
    ("fill-patterns-unscaled.clay", "Clay"),
    ("fill-patterns-unscaled.concrete", "Concrete"),
    ("fill-patterns-unscaled.sand-and-concrete", "Sand and concrete"),
    ("fill-patterns-unscaled.insulation", "Insulation"),
    ("fill-patterns-unscaled.flex", "Flex"),
    ("fill-patterns-unscaled.trans", "Trans"),
    ("fill-patterns-unscaled.roof-tiles", "Roof tiles"),
    ("fill-patterns-unscaled.earth", "Earth"),
    ("fill-patterns-unscaled.grass", "Grass"),
    ("fill-patterns-unscaled.swamp", "Swamp"),
    ("fill-patterns-unscaled.mudstone", "Mudstone"),
    ("fill-patterns-unscaled.dolomite", "Dolomite"),
    ("dimensioning-engineering.horizontal", "Horizontal"),
    ("dimensioning-engineering.vertical", "Vertical"),
    ("dimensioning-engineering.horizontal-outside", "Horizontal outside"),
    ("dimensioning-engineering.vertical-outside", "Vertical outside"),
    ("dimensioning-engineering.aligned-even", "Aligned even"),
    ("dimensioning-engineering.aligned-uneven", "Aligned uneven"),
    ("dimensioning-engineering.aligned-out-even", "Aligned out even"),
    ("dimensioning-engineering.aligned-out-uneven", "Aligned out uneven"),
    ("dimensioning-engineering.horizontal-baseline", "Horizontal baseline"),
    ("dimensioning-engineering.vertical-baseline", "Vertical baseline"),
    ("dimensioning-engineering.ordinate-horizontal", "Ordinate horizontal"),
    ("dimensioning-engineering.ordinate-vertical", "Ordinate vertical"),
    ("dimensioning-engineering.ordinate-multi-horizontal", "Ordinate multi-horz."),
    ("dimensioning-engineering.ordinate-multi-vertical", "Ordinate multi-vert."),
    ("dimensioning-engineering.radius", "Radius"),
    ("dimensioning-engineering.radius-outside", "Radius outside"),
    ("dimensioning-engineering.arc-radius", "Arc radius"),
    ("dimensioning-engineering.diameter", "Diameter"),
    ("dimensioning-engineering.diameter-outside", "Diameter outside"),
    ("dimensioning-engineering.angle-center", "Angle center"),
    ("dimensioning-engineering.angle-even", "Angle even"),
    ("dimensioning-engineering.angle-uneven", "Angle uneven"),
    ("dimensioning-engineering.angle-outside", "Angle outside"),
    ("dimensioning-engineering.room-measure", "Room measure"),
    ("dimensioning-engineering.centerline", "Centerline"),
    ("dimensioning-engineering.special-characters", "Special characters"),
    ("drawing-tools.measure-tool", "Measure tool"),
    ("drawing-tools.horizontal-measure", "Horizontal measure"),
    ("drawing-tools.vertical-measure", "Vertical measure"),
    ("drawing-tools.circle-ellipse", "Circle, ellipse"),
    ("drawing-tools.circle-diameter", "Circle - diameter"),
    ("drawing-tools.circle-radius", "Circle - radius"),
    ("drawing-tools.circle-3-point", "Circle: 3pt."),
    ("drawing-tools.circles", "Circles"),
    ("drawing-tools.arc-3-point", "Arc: 3pt."),
    ("drawing-tools.arc-graphical", "Arc - graphical"),
    ("drawing-tools.arc-numeric", "Arc - numeric"),
    ("drawing-tools.sector-graphical", "Sector - graphical"),
    ("drawing-tools.sector-numeric", "Sector - numeric"),
    ("drawing-tools.circle-tangent", "Circle tangent"),
    ("drawing-tools.circle-tangents", "Circle tangents"),
    ("drawing-tools.arc-tangents", "Arc tangents"),
    ("drawing-tools.opposite-tangent", "Opposite tangent"),
    ("drawing-tools.line-with-extensions", "Line with extensions"),
    ("drawing-tools.perpendicular-angle", "Perpendicular angle"),
    ("drawing-tools.perpendicular-lines", "Perpendicular lines"),
    ("drawing-tools.triangle-free", "Triangle: free"),
    ("drawing-tools.triangle-base-height", "Triangle: base, height"),
    ("drawing-tools.right-triangle-angle-hypotenuse", "Rt. triangle: angle, hyp."),
    ("drawing-tools.right-triangle-2-legs", "Rt. triangle: 2 legs"),
    ("drawing-tools.rectangle", "Rectangle"),
    ("drawing-tools.rounded-rectangle", "Rounded rectangle"),
    ("drawing-tools.diagonal-rectangle", "Diagonal rectangle"),
    ("drawing-tools.chamfered-rectangle", "Chamfered rectangle"),
    ("drawing-tools.chamfered-corner", "Chamfered corner"),
    ("drawing-tools.multigon-edge", "Multigon edge"),
    ("drawing-tools.multigon-center", "Multigon center"),
    ("icon-sets.trend-arrows-1", "Trend arrows 1"),
    ("icon-sets.trend-arrows-2", "Trend arrows 2"),
    ("icon-sets.directions", "Directions"),
    ("icon-sets.flags", "Flags"),
    ("icon-sets.status-icons", "Status icons"),
    ("icon-sets.colored-shapes", "Colored shapes"),
    ("icon-sets.lights", "Lights"),
    ("icon-sets.traffic-signal-1", "Traffic signal 1"),
    ("icon-sets.traffic-signal-2", "Traffic signal 2"),
    ("icon-sets.traffic-signal-3", "Traffic signal 3"),
    ("icon-sets.ratings", "Ratings"),
    ("icon-sets.faces", "Faces"),
    ("icon-sets.filled-circles", "Filled circles"),
    ("icon-sets.boxes", "Boxes"),
    ("symbols.zone", "Zone"),
    ("symbols.no-sign", "\"NO\" sign"),
    ("symbols.no-smoking", "No smoking"),
    ("symbols.warning-sign", "Warning sign"),
    ("symbols.square-box", "Square box"),
    ("symbols.information", "Information"),
    ("symbols.airport", "Airport"),
    ("symbols.rail-transportation", "Rail transportation"),
    ("symbols.bus-station", "Bus station"),
    ("symbols.bicycle", "Bicycle"),
    ("symbols.service-station", "Service station"),
    ("symbols.men", "Men"),
    ("symbols.women", "Women"),
    ("symbols.handicap", "Handicap"),
    ("symbols.coffee", "Coffee"),
    ("symbols.dining", "Dining"),
    ("symbols.drinks", "Drinks"),
    ("symbols.telephone", "Telephone"),
    ("symbols.lodging", "Lodging"),
    ("symbols.post", "Post"),
    ("symbols.park", "Park"),
    ("symbols.stair", "Stair"),
    ("symbols.trash-bin", "Trash Bin"),
    ("symbols.fragile", "Fragile"),
    ("symbols.radioactive", "Radioactive"),
    ("symbols.biohazard", "Biohazard"),
    ("symbols.recycle-1", "Recycle 1"),
    ("symbols.recycle-2", "Recycle 2"),
    ("symbols.sunny", "Sunny"),
    ("symbols.partly-cloudy", "Partly cloudy"),
    ("symbols.cloudy", "Cloudy"),
    ("symbols.rain", "Rain"),
    ("symbols.lightning", "Lightning"),
    ("symbols.storm", "Storm"),
    ("title-blocks.zones-4", "Zones - 4"),
    ("title-blocks.zones-8", "Zones - 8"),
    ("title-blocks.frame", "Frame"),
    ("title-blocks.projection-symbol", "Projection symbol"),
    ("title-blocks.si-symbol", "SI symbol"),
    ("title-blocks.title-block-large", "Title block large"),
    ("title-blocks.title-block-small", "Title block small"),
    ("title-blocks.continuation-sheet-large", "Contin. sheet large"),
    ("title-blocks.continuation-sheet-small", "Contin. sheet small"),
    ("title-blocks.revision-zone-large", "Revision zone large"),
    ("title-blocks.revision-zone-small", "Revision zone small"),
    ("title-blocks.revision-large", "Revision large"),
    ("title-blocks.revision-small", "Revision small"),
    ("title-blocks.revisions-block", "Revisions block"),
    ("title-blocks.parts-list-block", "Parts list block"),
    ("title-blocks.section-header", "Section header"),
    ("title-blocks.5-ruled-column", "5 ruled column"),
    ("title-blocks.15-ruled-column", "15 ruled column"),
    ("title-blocks.title", "Title"),
    ("title-blocks.description", "Description"),
    ("title-blocks.date", "Date"),
    ("title-blocks.drawn-by", "Drawn by"),
    ("title-blocks.revised", "Revised"),
    ("title-blocks.scale", "Scale"),
    ("title-blocks.page-number", "Page#"),
    ("title-blocks.filename", "Filename"),
    ("title-blocks.file-path", "File/path"),
    ("title-blocks.block-side-label", "Block - side label"),
    ("title-blocks.block-top-label", "Block - top label"),
    ("dimensioning-architectural.horizontal-baseline", "Horizontal baseline"),
    ("dimensioning-architectural.room-measure", "Room measure"),
];

/// The search words DiaCraft adds to each master (field M1).
#[rustfmt::skip]
pub(super) static WORDS: [(&str, &str); 282] = [
    ("annotations.callout-curved", "callout, leader, note, curved"),
    ("annotations.callout-bent", "callout, leader, note, elbow"),
    ("annotations.callout-straight", "callout, leader, note"),
    ("annotations.circle-callout", "callout, circle, detail"),
    ("annotations.oval-callout", "callout, oval, detail"),
    ("annotations.box-callout", "callout, box, detail"),
    ("annotations.12pt-text", "text, note, label"),
    ("annotations.8pt-text", "text, note, label"),
    ("annotations.6pt-text", "text, note, label"),
    ("annotations.5-ruled-column", "notes, ruled, lines, column"),
    ("annotations.15-ruled-column", "notes, ruled, lines, column"),
    ("annotations.info-line", "label, line, field"),
    ("annotations.break-line", "break, cut, discontinuity"),
    ("annotations.section-1", "section, cut, view"),
    ("annotations.section-2", "section, cut, view"),
    ("annotations.section-3", "section, cut, view"),
    ("annotations.reference-plane-site", "reference plane, grid, site"),
    ("annotations.reference-plane-1", "reference plane, grid line"),
    ("annotations.reference-plane-2", "reference plane, grid line"),
    ("annotations.benchmark", "benchmark, level, survey"),
    ("annotations.level", "level, elevation, height"),
    ("annotations.datum", "datum, reference level"),
    ("annotations.ceiling", "ceiling, height"),
    ("annotations.north-arrow-1", "north, arrow, compass, orientation"),
    ("annotations.north-arrow-2", "north, arrow, compass, orientation"),
    ("annotations.north-arrow-3", "north, arrow, compass, orientation"),
    ("annotations.north-arrow-4", "north, arrow, compass, orientation"),
    ("annotations.north-arrow-5", "north, arrow, compass, orientation"),
    ("annotations.drawing-scale", "scale, ratio, drawing scale"),
    ("annotations.scale-symbol", "scale bar, graphic scale"),
    ("annotations.revision-cloud", "revision, cloud, change"),
    ("annotations.note-symbol", "note, number, flag"),
    ("annotations.reference-triangle", "reference, tag, key, note number"),
    ("annotations.reference-rectangle", "reference, tag, key, note number"),
    ("annotations.reference-hexagon", "reference, tag, key, note number"),
    ("annotations.reference-oval", "reference, tag, key, note number"),
    ("annotations.reference-circle", "detail, reference, sheet"),
    ("annotations.reference-callout-1", "detail, reference, callout"),
    ("annotations.reference-callout-2", "detail, reference, callout"),
    ("banners.rolled-ribbon", "ribbon, banner, scroll, heading"),
    ("banners.double-folded-ribbon", "ribbon, banner, folded"),
    ("banners.single-folded-ribbon", "ribbon, banner, folded"),
    ("banners.up-ribbon", "ribbon, banner, raised"),
    ("banners.badge-ribbon", "badge, award, rosette, ribbon"),
    ("banners.circular-banner-1", "circle, seal, banner"),
    ("banners.circular-banner-2", "circle, seal, banner"),
    ("banners.vertical-banner", "pennant, vertical, banner"),
    ("banners.rounded-rectangle-banner-1", "banner, rounded, heading"),
    ("banners.rounded-rectangle-banner-2", "banner, rounded, heading"),
    ("banners.company-name", "company, name, logo, header"),
    ("banners.quoted-text", "quote, quotation, testimonial"),
    ("banners.paragraph-text-1", "paragraph, text, title"),
    ("banners.paragraph-text-2", "paragraph, number, step"),
    ("banners.bulleted-text", "bullets, list, text"),
    ("banners.numbered-text", "numbers, list, text"),
    ("banners.title-block", "title, heading"),
    ("banners.title-and-description-block", "title, description"),
    ("banners.title-and-sub-title-block-1", "title, subtitle"),
    ("banners.title-and-sub-title-block-2", "title, subtitle"),
    ("banners.title-and-sub-title-block-3", "title, subtitle, topic"),
    ("banners.title-and-sub-title-block-4", "title, subtitle"),
    ("banners.title-and-sub-title-block-5", "title, subtitle"),
    ("banners.date-block-1", "date, calendar, day"),
    ("banners.date-block-2", "date, heading"),
    ("banners.signature-block", "signature, sign, name"),
    ("line-patterns.pattern-help", "help, line pattern, how to"),
    ("line-patterns.border", "border line, line pattern, linetype, border"),
    ("line-patterns.border2", "border line, line pattern, linetype, border"),
    ("line-patterns.borderx2", "border line, line pattern, linetype, border"),
    ("line-patterns.center", "centre line, line pattern, linetype, center"),
    ("line-patterns.center2", "centre line, line pattern, linetype, center"),
    ("line-patterns.centerx2", "centre line, line pattern, linetype, center"),
    ("line-patterns.dashdot", "dash-dot line, line pattern, linetype, dashdot"),
    ("line-patterns.dashdot2", "dash-dot line, line pattern, linetype, dashdot"),
    ("line-patterns.dashdotx2", "dash-dot line, line pattern, linetype, dashdot"),
    ("line-patterns.dashed", "dashed line, line pattern, linetype, dashed"),
    ("line-patterns.dashed2", "dashed line, line pattern, linetype, dashed"),
    ("line-patterns.dashedx2", "dashed line, line pattern, linetype, dashed"),
    ("line-patterns.divide", "dividing line, line pattern, linetype, divide"),
    ("line-patterns.divide2", "dividing line, line pattern, linetype, divide"),
    ("line-patterns.dividex2", "dividing line, line pattern, linetype, divide"),
    ("line-patterns.dot", "dotted line, line pattern, linetype, dot"),
    ("line-patterns.dot2", "dotted line, line pattern, linetype, dot"),
    ("line-patterns.dotx2", "dotted line, line pattern, linetype, dot"),
    ("line-patterns.hidden", "hidden line, line pattern, linetype, hidden"),
    ("line-patterns.hidden2", "hidden line, line pattern, linetype, hidden"),
    ("line-patterns.hiddenx2", "hidden line, line pattern, linetype, hidden"),
    ("line-patterns.phantom", "phantom line, line pattern, linetype, phantom"),
    ("line-patterns.phantom2", "phantom line, line pattern, linetype, phantom"),
    ("line-patterns.phantomx2", "phantom line, line pattern, linetype, phantom"),
    ("fill-patterns-scaled.pattern-help", "help, fill pattern, how to"),
    ("fill-patterns-scaled.brick-running-bond", "brick, running bond, stretcher, ar-brstd"),
    ("fill-patterns-scaled.brick-english-bond", "brick, english bond, elevation, ar-brelm"),
    ("fill-patterns-scaled.herringbone-brick", "herringbone, brick, paving, ar-hbone"),
    ("fill-patterns-scaled.brick", "brick, wall"),
    ("fill-patterns-scaled.brick-and-stone", "brick, stone, masonry, brstone"),
    ("fill-patterns-scaled.block-8x16-stretcher-bond", "block, concrete block, cmu, 8x16, ar-b816"),
    ("fill-patterns-scaled.block-8x16-with-joints", "block, concrete block, joints, ar-b816c"),
    ("fill-patterns-scaled.block-8x8", "block, concrete block, 8x8, ar-b88"),
    ("fill-patterns-scaled.roof-shakes", "roof, shakes, shingles, ar-rshke"),
    ("fill-patterns-unscaled.pattern-help", "help, fill pattern, how to"),
    ("fill-patterns-unscaled.diagonal-lines", "hatch, section, diagonal, iron, ansi31"),
    ("fill-patterns-unscaled.diagonal-double-lines", "hatch, section, steel, ansi32"),
    ("fill-patterns-unscaled.diagonal-lines-solid-and-dashed", "hatch, section, bronze, brass, copper, ansi33"),
    ("fill-patterns-unscaled.diagonal-bands", "hatch, section, plastic, rubber, ansi34"),
    ("fill-patterns-unscaled.diagonal-lines-solid-and-double", "hatch, section, fire brick, refractory, ansi35"),
    ("fill-patterns-unscaled.diagonal-dash-dot-lines", "hatch, section, marble, slate, glass, ansi36"),
    ("fill-patterns-unscaled.diagonal-cross-hatch", "cross-hatch, section, lead, zinc, ansi37"),
    ("fill-patterns-unscaled.diagonal-cross-hatch-dashed", "cross-hatch, section, aluminium, aluminum, ansi38"),
    ("fill-patterns-unscaled.dashed-lines-iso-02", "dashed, iso 02, hatch, acad_iso02w100"),
    ("fill-patterns-unscaled.dashed-lines-iso-03", "dashed, iso 03, hatch, acad_iso03w100"),
    ("fill-patterns-unscaled.line", "lines, horizontal, hatch"),
    ("fill-patterns-unscaled.dash", "dash, dashes, hatch"),
    ("fill-patterns-unscaled.cross", "cross, plus, grid"),
    ("fill-patterns-unscaled.angle", "angle, corner, steel"),
    ("fill-patterns-unscaled.stars", "stars"),
    ("fill-patterns-unscaled.triangle", "triangles"),
    ("fill-patterns-unscaled.tessellated-triangles", "tessellation, triangles, escher"),
    ("fill-patterns-unscaled.zigzag", "zigzag, chevron"),
    ("fill-patterns-unscaled.square", "square, grid"),
    ("fill-patterns-unscaled.box", "box, squares"),
    ("fill-patterns-unscaled.hexagons", "hexagon, hex, tiles"),
    ("fill-patterns-unscaled.honeycomb", "honeycomb, honey, hexagon"),
    ("fill-patterns-unscaled.net", "net, mesh, grid"),
    ("fill-patterns-unscaled.net3", "net, triangular, mesh"),
    ("fill-patterns-unscaled.grate", "grate, grating, bars"),
    ("fill-patterns-unscaled.houndstooth", "houndstooth, hound, check"),
    ("fill-patterns-unscaled.dots", "dots, stipple"),
    ("fill-patterns-unscaled.parquet", "parquet, floor, wood, ar-parq1"),
    ("fill-patterns-unscaled.brass", "brass, metal, hatch"),
    ("fill-patterns-unscaled.steel", "steel, metal, hatch"),
    ("fill-patterns-unscaled.plasti", "plastic, hatch, plasti"),
    ("fill-patterns-unscaled.plast", "plastic, plaster, hatch, plast"),
    ("fill-patterns-unscaled.cork", "cork, hatch"),
    ("fill-patterns-unscaled.clay", "clay, soil, hatch"),
    ("fill-patterns-unscaled.concrete", "concrete, aggregate, ar-conc"),
    ("fill-patterns-unscaled.sand-and-concrete", "sand, concrete, sacncr"),
    ("fill-patterns-unscaled.insulation", "insulation, insul"),
    ("fill-patterns-unscaled.flex", "flexible, flex, hatch"),
    ("fill-patterns-unscaled.trans", "transition, trans, hatch"),
    ("fill-patterns-unscaled.roof-tiles", "roof, tiles, shingles, ar-rroof"),
    ("fill-patterns-unscaled.earth", "earth, soil, ground"),
    ("fill-patterns-unscaled.grass", "grass, lawn, ground"),
    ("fill-patterns-unscaled.swamp", "swamp, marsh, wetland"),
    ("fill-patterns-unscaled.mudstone", "mudstone, rock, mudst"),
    ("fill-patterns-unscaled.dolomite", "dolomite, rock, dolmit"),
    ("dimensioning-engineering.horizontal", "dimension, horizontal, length, width"),
    ("dimensioning-engineering.vertical", "dimension, vertical, height"),
    ("dimensioning-engineering.horizontal-outside", "dimension, horizontal, outside, short"),
    ("dimensioning-engineering.vertical-outside", "dimension, vertical, outside"),
    ("dimensioning-engineering.aligned-even", "dimension, aligned, slanted, true length"),
    ("dimensioning-engineering.aligned-uneven", "dimension, aligned"),
    ("dimensioning-engineering.aligned-out-even", "dimension, aligned, slanted, outside"),
    ("dimensioning-engineering.aligned-out-uneven", "dimension, aligned, outside"),
    ("dimensioning-engineering.horizontal-baseline", "baseline, dimension, horizontal, stacked"),
    ("dimensioning-engineering.vertical-baseline", "baseline, dimension, vertical"),
    ("dimensioning-engineering.ordinate-horizontal", "ordinate, datum, horizontal, coordinate"),
    ("dimensioning-engineering.ordinate-vertical", "ordinate, vertical, coordinate"),
    ("dimensioning-engineering.ordinate-multi-horizontal", "ordinate, multiple, horizontal"),
    ("dimensioning-engineering.ordinate-multi-vertical", "ordinate, multiple, vertical"),
    ("dimensioning-engineering.radius", "radius, circle, dimension"),
    ("dimensioning-engineering.radius-outside", "radius, outside, dimension"),
    ("dimensioning-engineering.arc-radius", "radius, arc, dimension"),
    ("dimensioning-engineering.diameter", "diameter, circle, dimension"),
    ("dimensioning-engineering.diameter-outside", "diameter, outside, dimension"),
    ("dimensioning-engineering.angle-center", "angle, degrees, dimension"),
    ("dimensioning-engineering.angle-even", "angle, dimension"),
    ("dimensioning-engineering.angle-uneven", "angle, dimension"),
    ("dimensioning-engineering.angle-outside", "angle, outside, dimension"),
    ("dimensioning-engineering.room-measure", "room, area, size, measure"),
    ("dimensioning-engineering.centerline", "centre line, center mark, crosshair"),
    ("dimensioning-engineering.special-characters", "plus minus, diameter sign, degree, symbols"),
    ("drawing-tools.measure-tool", "measure, tape, distance, ruler"),
    ("drawing-tools.horizontal-measure", "measure, horizontal, distance"),
    ("drawing-tools.vertical-measure", "measure, vertical, distance"),
    ("drawing-tools.circle-ellipse", "circle, ellipse, oval"),
    ("drawing-tools.circle-diameter", "circle, diameter, two points"),
    ("drawing-tools.circle-radius", "circle, radius, centre"),
    ("drawing-tools.circle-3-point", "circle, three points"),
    ("drawing-tools.circles", "concentric, circles, rings"),
    ("drawing-tools.arc-3-point", "arc, three points"),
    ("drawing-tools.arc-graphical", "arc, angle"),
    ("drawing-tools.arc-numeric", "arc, angle, degrees"),
    ("drawing-tools.sector-graphical", "sector, wedge, angle"),
    ("drawing-tools.sector-numeric", "sector, angle, degrees"),
    ("drawing-tools.circle-tangent", "tangent, circle"),
    ("drawing-tools.circle-tangents", "tangent, circles, belt"),
    ("drawing-tools.arc-tangents", "tangent, arcs"),
    ("drawing-tools.opposite-tangent", "tangent, crossed, circles"),
    ("drawing-tools.line-with-extensions", "line, extension, construction"),
    ("drawing-tools.perpendicular-angle", "perpendicular, right angle"),
    ("drawing-tools.perpendicular-lines", "perpendicular, normal"),
    ("drawing-tools.triangle-free", "triangle"),
    ("drawing-tools.triangle-base-height", "triangle, base, height"),
    ("drawing-tools.right-triangle-angle-hypotenuse", "right triangle, hypotenuse, angle"),
    ("drawing-tools.right-triangle-2-legs", "right triangle, legs"),
    ("drawing-tools.rectangle", "rectangle, box"),
    ("drawing-tools.rounded-rectangle", "rounded rectangle"),
    ("drawing-tools.diagonal-rectangle", "rectangle, diagonal"),
    ("drawing-tools.chamfered-rectangle", "chamfer, bevel, rectangle"),
    ("drawing-tools.chamfered-corner", "chamfer, corner"),
    ("drawing-tools.multigon-edge", "polygon, regular, edge"),
    ("drawing-tools.multigon-center", "polygon, regular, centre"),
    ("icon-sets.trend-arrows-1", "trend, arrow, kpi, up, down"),
    ("icon-sets.trend-arrows-2", "trend, arrow, kpi"),
    ("icon-sets.directions", "direction, up, down"),
    ("icon-sets.flags", "flag, status, tag"),
    ("icon-sets.status-icons", "status, check, warning, error"),
    ("icon-sets.colored-shapes", "shape, status, colour"),
    ("icon-sets.lights", "light, status, rag"),
    ("icon-sets.traffic-signal-1", "traffic light, signal, rag"),
    ("icon-sets.traffic-signal-2", "traffic light, signal"),
    ("icon-sets.traffic-signal-3", "traffic light, signal"),
    ("icon-sets.ratings", "rating, score, stars"),
    ("icon-sets.faces", "face, smiley, sentiment, mood"),
    ("icon-sets.filled-circles", "harvey ball, quarter, progress, circle"),
    ("icon-sets.boxes", "boxes, level, progress"),
    ("symbols.zone", "zone, frame, sign"),
    ("symbols.no-sign", "no, prohibited, forbidden, ban"),
    ("symbols.no-smoking", "no smoking, smoking"),
    ("symbols.warning-sign", "warning, caution, hazard"),
    ("symbols.square-box", "square, frame, sign"),
    ("symbols.information", "information, info, help desk"),
    ("symbols.airport", "airport, plane, flight"),
    ("symbols.rail-transportation", "train, rail, station"),
    ("symbols.bus-station", "bus, station, transit"),
    ("symbols.bicycle", "bicycle, bike, cycle"),
    ("symbols.service-station", "fuel, petrol, gas station"),
    ("symbols.men", "men, toilet, restroom"),
    ("symbols.women", "women, toilet, restroom"),
    ("symbols.handicap", "accessible, wheelchair, disabled"),
    ("symbols.coffee", "coffee, cafe"),
    ("symbols.dining", "restaurant, dining, food"),
    ("symbols.drinks", "bar, drinks"),
    ("symbols.telephone", "telephone, phone"),
    ("symbols.lodging", "hotel, lodging, bed"),
    ("symbols.post", "post, mail, letter"),
    ("symbols.park", "park, trees, green"),
    ("symbols.stair", "stairs, steps"),
    ("symbols.trash-bin", "trash, litter, bin, rubbish"),
    ("symbols.fragile", "fragile, handle with care"),
    ("symbols.radioactive", "radiation, radioactive, hazard"),
    ("symbols.biohazard", "biohazard, biological, hazard"),
    ("symbols.recycle-1", "recycle, recycling"),
    ("symbols.recycle-2", "recycle, recycling"),
    ("symbols.sunny", "sun, weather"),
    ("symbols.partly-cloudy", "cloud, sun, weather"),
    ("symbols.cloudy", "cloud, weather"),
    ("symbols.rain", "rain, weather"),
    ("symbols.lightning", "lightning, weather"),
    ("symbols.storm", "storm, weather"),
    ("title-blocks.zones-4", "zones, grid reference, border, frame"),
    ("title-blocks.zones-8", "zones, grid reference, border, frame"),
    ("title-blocks.frame", "frame, border, sheet"),
    ("title-blocks.projection-symbol", "projection, first angle, third angle"),
    ("title-blocks.si-symbol", "si, metric, units"),
    ("title-blocks.title-block-large", "title block, sheet, drawing number"),
    ("title-blocks.title-block-small", "title block, sheet"),
    ("title-blocks.continuation-sheet-large", "continuation sheet, title block"),
    ("title-blocks.continuation-sheet-small", "continuation sheet, title block"),
    ("title-blocks.revision-zone-large", "revisions, zone, table"),
    ("title-blocks.revision-zone-small", "revisions, zone, table"),
    ("title-blocks.revision-large", "revisions, table"),
    ("title-blocks.revision-small", "revisions, table"),
    ("title-blocks.revisions-block", "revisions, table, change log"),
    ("title-blocks.parts-list-block", "parts list, bill of materials, bom"),
    ("title-blocks.section-header", "section, header"),
    ("title-blocks.5-ruled-column", "notes, ruled, lines"),
    ("title-blocks.15-ruled-column", "notes, ruled, lines"),
    ("title-blocks.title", "title, field"),
    ("title-blocks.description", "description, field"),
    ("title-blocks.date", "date, field"),
    ("title-blocks.drawn-by", "drawn by, author, field"),
    ("title-blocks.revised", "revised, field"),
    ("title-blocks.scale", "scale, field"),
    ("title-blocks.page-number", "page number, sheet, field"),
    ("title-blocks.filename", "file name, field"),
    ("title-blocks.file-path", "path, file, field"),
    ("title-blocks.block-side-label", "field, label"),
    ("title-blocks.block-top-label", "field, label"),
    ("dimensioning-architectural.horizontal-baseline", "baseline, dimension, horizontal, stacked"),
    ("dimensioning-architectural.room-measure", "room, area, size, measure"),
];

/// The reference's universal names that differ from DiaCraft's (the order tables): import keys and search words, never shown.
#[rustfmt::skip]
pub(super) static ALIASES: [Alias; 34] = [
    Alias::name("North arrow  1", "annotations.north-arrow-1").in_stencil("annotations"),
    Alias::name("North arrow  2", "annotations.north-arrow-2").in_stencil("annotations"),
    Alias::name("North arrow  3", "annotations.north-arrow-3").in_stencil("annotations"),
    Alias::name("North arrow  4", "annotations.north-arrow-4").in_stencil("annotations"),
    Alias::name("North arrow  5", "annotations.north-arrow-5").in_stencil("annotations"),
    Alias::name("Ar-brstd", "fill-patterns-scaled.brick-running-bond").in_stencil("fill-patterns-scaled"),
    Alias::name("Ar-Brelm", "fill-patterns-scaled.brick-english-bond").in_stencil("fill-patterns-scaled"),
    Alias::name("Ar-hbone", "fill-patterns-scaled.herringbone-brick").in_stencil("fill-patterns-scaled"),
    Alias::name("Brstone", "fill-patterns-scaled.brick-and-stone").in_stencil("fill-patterns-scaled"),
    Alias::name("Ar-B816", "fill-patterns-scaled.block-8x16-stretcher-bond").in_stencil("fill-patterns-scaled"),
    Alias::name("Ar-B816C", "fill-patterns-scaled.block-8x16-with-joints").in_stencil("fill-patterns-scaled"),
    Alias::name("Ar-B88", "fill-patterns-scaled.block-8x8").in_stencil("fill-patterns-scaled"),
    Alias::name("Ar-rshke", "fill-patterns-scaled.roof-shakes").in_stencil("fill-patterns-scaled"),
    Alias::name("ANSI31", "fill-patterns-unscaled.diagonal-lines").in_stencil("fill-patterns-unscaled"),
    Alias::name("ANSI32", "fill-patterns-unscaled.diagonal-double-lines").in_stencil("fill-patterns-unscaled"),
    Alias::name("ANSI33", "fill-patterns-unscaled.diagonal-lines-solid-and-dashed").in_stencil("fill-patterns-unscaled"),
    Alias::name("ANSI34", "fill-patterns-unscaled.diagonal-bands").in_stencil("fill-patterns-unscaled"),
    Alias::name("ANSI35", "fill-patterns-unscaled.diagonal-lines-solid-and-double").in_stencil("fill-patterns-unscaled"),
    Alias::name("ANSI36", "fill-patterns-unscaled.diagonal-dash-dot-lines").in_stencil("fill-patterns-unscaled"),
    Alias::name("ANSI37", "fill-patterns-unscaled.diagonal-cross-hatch").in_stencil("fill-patterns-unscaled"),
    Alias::name("ANSI38", "fill-patterns-unscaled.diagonal-cross-hatch-dashed").in_stencil("fill-patterns-unscaled"),
    Alias::name("ACAD_ISO02W100", "fill-patterns-unscaled.dashed-lines-iso-02").in_stencil("fill-patterns-unscaled"),
    Alias::name("ACAD_ISO03W100", "fill-patterns-unscaled.dashed-lines-iso-03").in_stencil("fill-patterns-unscaled"),
    Alias::name("Escher", "fill-patterns-unscaled.tessellated-triangles").in_stencil("fill-patterns-unscaled"),
    Alias::name("Hex", "fill-patterns-unscaled.hexagons").in_stencil("fill-patterns-unscaled"),
    Alias::name("Honey", "fill-patterns-unscaled.honeycomb").in_stencil("fill-patterns-unscaled"),
    Alias::name("Hound", "fill-patterns-unscaled.houndstooth").in_stencil("fill-patterns-unscaled"),
    Alias::name("Ar-parq1", "fill-patterns-unscaled.parquet").in_stencil("fill-patterns-unscaled"),
    Alias::name("Ar-Conc", "fill-patterns-unscaled.concrete").in_stencil("fill-patterns-unscaled"),
    Alias::name("Sacncr", "fill-patterns-unscaled.sand-and-concrete").in_stencil("fill-patterns-unscaled"),
    Alias::name("Insul", "fill-patterns-unscaled.insulation").in_stencil("fill-patterns-unscaled"),
    Alias::name("Ar-Rroof", "fill-patterns-unscaled.roof-tiles").in_stencil("fill-patterns-unscaled"),
    Alias::name("Mudst", "fill-patterns-unscaled.mudstone").in_stencil("fill-patterns-unscaled"),
    Alias::name("Dolmit", "fill-patterns-unscaled.dolomite").in_stencil("fill-patterns-unscaled"),
];

/// The Quick Shapes of `annotations`: the masters the reference shows above its divider, in its order (S-R1).
pub(super) const ANNOTATIONS_QUICK: Option<&[&str]> = Some(&[
    "annotations.callout-curved",
    "annotations.callout-bent",
    "annotations.callout-straight",
    "annotations.circle-callout",
    "annotations.oval-callout",
    "annotations.box-callout",
]);
/// `banners` shows no Quick Shapes divider in the reference (S-R1): DiaCraft's default, its first masters.
pub(super) const BANNERS_QUICK: Option<&[&str]> = None;
/// `line-patterns` shows no Quick Shapes divider in the reference (S-R1): DiaCraft's default, its first masters.
pub(super) const LINE_PATTERNS_QUICK: Option<&[&str]> = None;
/// `fill-patterns-scaled` shows no Quick Shapes divider in the reference (S-R1): DiaCraft's default, its first masters.
pub(super) const FILL_SCALED_QUICK: Option<&[&str]> = None;
/// `fill-patterns-unscaled` shows no Quick Shapes divider in the reference (S-R1): DiaCraft's default, its first masters.
pub(super) const FILL_UNSCALED_QUICK: Option<&[&str]> = None;
/// The Quick Shapes of `dimensioning-engineering`: the masters the reference shows above its divider, in its order (S-R1).
pub(super) const DIM_ENGINEERING_QUICK: Option<&[&str]> =
    Some(&["dimensioning-engineering.horizontal-baseline", "dimensioning-engineering.vertical-baseline"]);
/// The Quick Shapes of `drawing-tools`: the masters the reference shows above its divider, in its order (S-R1).
pub(super) const DRAWING_TOOLS_QUICK: Option<&[&str]> = Some(&["drawing-tools.measure-tool", "drawing-tools.horizontal-measure"]);
/// The Quick Shapes of `icon-sets`: the masters the reference shows above its divider, in its order (S-R1).
pub(super) const ICON_SETS_QUICK: Option<&[&str]> =
    Some(&["icon-sets.trend-arrows-1", "icon-sets.trend-arrows-2", "icon-sets.flags", "icon-sets.status-icons"]);
/// The Quick Shapes of `symbols`: the masters the reference shows above its divider, in its order (S-R1).
pub(super) const SYMBOLS_QUICK: Option<&[&str]> =
    Some(&["symbols.zone", "symbols.no-sign", "symbols.no-smoking", "symbols.warning-sign", "symbols.airport", "symbols.rail-transportation"]);
/// `title-blocks` shows no Quick Shapes divider in the reference (S-R1): DiaCraft's default, its first masters.
pub(super) const TITLE_BLOCKS_QUICK: Option<&[&str]> = None;
/// The Quick Shapes of `dimensioning-architectural`: the first two of its file's order, as the engineering file shows them above its divider (S-R1 of that spec).
pub(super) const DIM_ENGINEERING_QUICK_ARCHITECTURAL: Option<&[&str]> =
    Some(&["dimensioning-architectural.horizontal-baseline", "dimensioning-engineering.vertical-baseline"]);
