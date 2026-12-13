//! Generated from the clean per-master specs under `/` (names, sizes, points, text, data, menus, `User` rows, layers, locks, style and handles) by the
//! task's generator; the drawings are hand-written in the figure modules and named by the generator's figure table. Change a value here only with its spec.
#![allow(clippy::approx_constant, reason = "the specs' rounded shares and sizes are data, not mathematical constants")]

use super::house::Part;
use super::pictures::{Own, Picture};
use super::spec::{Block, Draw, Extra, Handle, MAX_CELLS};
use super::{figures, lines};
use crate::draw::actions::{Behaviour, Bound, Dialog, Literal, Local};
use crate::stencil::family_workflow::pictures::Art;
use crate::stencil::meta::{ActionRow, Catalog, Points, Size, Sizes, UserRow, UserValue, mm};
use crate::stencil::{CharRow, Dress, FieldDef, FieldKind, Flag, MasterSpec, More, Outline, Point, TextBox, TextSpec, fh, fw, names, pc};

static USER_RISK_CMP: [UserRow; 1] = [UserRow { name: "msvDisableCustomConnectionPoints", value: UserValue::Formula("TRUE") }];
pub(super) static CATALOG_RISK_CMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.293, 10.071)) },
    user: &USER_RISK_CMP,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_RISK_CMP: Dress = Dress { line_weight_pt: Some(0.75), line_pattern: Some(Flag::Off), locks: &[("LockFormat", 1.0)], ..Dress::NONE };
static MORE_RISK_CMP: More = More { dress: Some(&DRESS_RISK_CMP), hidden: false, brings: &[] };
pub(super) static CATALOG_CONTROL_CMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.838, 9.872)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_CONTROL_CMP: Dress = Dress { line_weight_pt: Some(0.75), line_pattern: Some(Flag::Off), locks: &[("LockFormat", 1.0)], ..Dress::NONE };
static MORE_CONTROL_CMP: More = More { dress: Some(&DRESS_CONTROL_CMP), hidden: false, brings: &[] };
pub(super) static CATALOG_ASSERTION_CMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.525, 9.723)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_ASSERTION_CMP: Dress = Dress { line_weight_pt: Some(0.75), line_pattern: Some(Flag::Off), locks: &[("LockFormat", 1.0)], ..Dress::NONE };
static MORE_ASSERTION_CMP: More = More { dress: Some(&DRESS_ASSERTION_CMP), hidden: false, brings: &[] };
pub(super) static CATALOG_INPUT_CMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.674, 8.682)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_INPUT_CMP: Dress = Dress { line_weight_pt: Some(0.75), line_pattern: Some(Flag::Off), locks: &[("LockFormat", 1.0)], ..Dress::NONE };
static MORE_INPUT_CMP: More = More { dress: Some(&DRESS_INPUT_CMP), hidden: false, brings: &[] };
pub(super) static CATALOG_OUTPUT_CMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.674, 8.607)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_OUTPUT_CMP: Dress = Dress { line_weight_pt: Some(0.75), line_pattern: Some(Flag::Off), locks: &[("LockFormat", 1.0)], ..Dress::NONE };
static MORE_OUTPUT_CMP: More = More { dress: Some(&DRESS_OUTPUT_CMP), hidden: false, brings: &[] };
pub(super) static CATALOG_REVIEWER_CMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(8.285, 9.475)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_REVIEWER_CMP: Dress = Dress { line_weight_pt: Some(0.75), line_pattern: Some(Flag::Off), locks: &[("LockFormat", 1.0)], ..Dress::NONE };
static MORE_REVIEWER_CMP: More = More { dress: Some(&DRESS_REVIEWER_CMP), hidden: false, brings: &[] };
pub(super) static CATALOG_ROLE_CMP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.938, 9.327)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_ROLE_CMP: Dress = Dress { line_weight_pt: Some(0.75), line_pattern: Some(Flag::Off), locks: &[("LockFormat", 1.0)], ..Dress::NONE };
static MORE_ROLE_CMP: More = More { dress: Some(&DRESS_ROLE_CMP), hidden: false, brings: &[] };
pub(super) static CATALOG_EVENT_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 13.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_EVENT_EPC: Dress = Dress {
    line_weight_pt: Some(0.24),
    fill: Some("THEMEVAL(\"AccentColor4\",RGB(214,228,201))"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    ..Dress::NONE
};
static MORE_EVENT_EPC: More = More { dress: Some(&DRESS_EVENT_EPC), hidden: false, brings: &[] };
static POINTS_EVENT_EPC: [Point; 4] =
    [pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0)];
pub(super) static CATALOG_FUNCTION_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 13.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_FUNCTION_EPC: Dress = Dress {
    line_weight_pt: Some(0.24),
    fill: Some("THEMEVAL(\"AccentColor5\",RGB(206,226,240))"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    ..Dress::NONE
};
static MORE_FUNCTION_EPC: More = More { dress: Some(&DRESS_FUNCTION_EPC), hidden: false, brings: &[] };
static POINTS_FUNCTION_EPC: [Point; 4] =
    [pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0)];
pub(super) static CATALOG_PROCESS_PATH_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 13.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PROCESS_PATH_EPC: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_PROCESS_PATH_EPC: More = More { dress: Some(&DRESS_PROCESS_PATH_EPC), hidden: false, brings: &[] };
pub(super) static CATALOG_XOR_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_XOR_EPC: Dress = Dress {
    line_weight_pt: Some(0.24),
    text: TextSpec::Plain("XOR"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0), ("LockTextEdit", 1.0)],
    ..Dress::NONE
};
static MORE_XOR_EPC: More = More { dress: Some(&DRESS_XOR_EPC), hidden: false, brings: &[] };
static POINTS_XOR_EPC: [Point; 4] =
    [pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.0), fh(0.5), -1.0, 0.0)];
pub(super) static CATALOG_OR_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_OR_EPC: Dress = Dress {
    line_weight_pt: Some(0.24),
    text: TextSpec::Plain("V"),
    chars: &[CharRow { size_pt: 14.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0), ("LockTextEdit", 1.0)],
    ..Dress::NONE
};
static MORE_OR_EPC: More = More { dress: Some(&DRESS_OR_EPC), hidden: false, brings: &[] };
pub(super) static CATALOG_AND_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_AND_EPC: Dress = Dress {
    line_weight_pt: Some(0.24),
    text: TextSpec::Plain("V"),
    chars: &[CharRow { size_pt: 14.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0), ("LockTextEdit", 1.0)],
    ..Dress::NONE
};
static MORE_AND_EPC: More = More { dress: Some(&DRESS_AND_EPC), hidden: false, brings: &[] };
pub(super) static CATALOG_ORGANIZATIONAL_UNIT_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 12.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_ORGANIZATIONAL_UNIT_EPC: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockAspect", 1.0)], ..Dress::NONE };
static MORE_ORGANIZATIONAL_UNIT_EPC: More = More { dress: Some(&DRESS_ORGANIZATIONAL_UNIT_EPC), hidden: false, brings: &[] };
static POINTS_ORGANIZATIONAL_UNIT_EPC: [Point; 4] =
    [pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.0), fh(0.5), -1.0, 0.0)];
pub(super) static CATALOG_INFORMATION_MATERIAL_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 13.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_INFORMATION_MATERIAL_EPC: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockAspect", 1.0)], ..Dress::NONE };
static MORE_INFORMATION_MATERIAL_EPC: More = More { dress: Some(&DRESS_INFORMATION_MATERIAL_EPC), hidden: false, brings: &[] };
pub(super) static CATALOG_MAIN_PROCESS_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 13.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MAIN_PROCESS_EPC: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockAspect", 1.0)], ..Dress::NONE };
static MORE_MAIN_PROCESS_EPC: More = More { dress: Some(&DRESS_MAIN_PROCESS_EPC), hidden: false, brings: &[] };
pub(super) static CATALOG_COMPONENT_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 13.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_COMPONENT_EPC: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockAspect", 1.0)], ..Dress::NONE };
static MORE_COMPONENT_EPC: More = More { dress: Some(&DRESS_COMPONENT_EPC), hidden: false, brings: &[] };
pub(super) static CATALOG_ENTERPRISE_AREA_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 13.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_ENTERPRISE_AREA_EPC: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockAspect", 1.0)], ..Dress::NONE };
static MORE_ENTERPRISE_AREA_EPC: More = More { dress: Some(&DRESS_ENTERPRISE_AREA_EPC), hidden: false, brings: &[] };
pub(super) static CATALOG_PROCESS_GROUP_EPC: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 12.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(2),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PROCESS_GROUP_EPC: Dress =
    Dress { line_weight_pt: Some(2.16), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockAspect", 1.0)], ..Dress::NONE };
static MORE_PROCESS_GROUP_EPC: More = More { dress: Some(&DRESS_PROCESS_GROUP_EPC), hidden: false, brings: &[] };
static POINTS_PROCESS_GROUP_EPC: [Point; 2] = [pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.125), fh(0.5), -1.0, 0.0)];
pub(super) static CATALOG_AND_GATE_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_AND_GATE_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_AND_GATE_FTA: More = More { dress: Some(&DRESS_AND_GATE_FTA), hidden: false, brings: &[] };
static POINTS_AND_GATE_FTA: [Point; 4] =
    [pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.25), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.75), fh(0.0), 0.0, -1.0)];
pub(super) static CATALOG_OR_GATE_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_OR_GATE_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_OR_GATE_FTA: More = More { dress: Some(&DRESS_OR_GATE_FTA), hidden: false, brings: &[] };
static POINTS_OR_GATE_FTA: [Point; 4] = [
    pc(fw(0.5), fh(1.0), -0.104528, 0.994522),
    pc(fw(0.5), fh(0.0833), 0.0, -1.0),
    pc(fw(0.75), fh(0.063), -0.156434, -0.987688),
    pc(fw(0.25), fh(0.0626), 0.156434, -0.987688),
];
pub(super) static CATALOG_PRIORITY_AND_GATE_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PRIORITY_AND_GATE_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_PRIORITY_AND_GATE_FTA: More = More { dress: Some(&DRESS_PRIORITY_AND_GATE_FTA), hidden: false, brings: &[] };
pub(super) static CATALOG_EXCLUSIVE_OR_GATE_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(3),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_EXCLUSIVE_OR_GATE_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_EXCLUSIVE_OR_GATE_FTA: More = More { dress: Some(&DRESS_EXCLUSIVE_OR_GATE_FTA), hidden: false, brings: &[] };
static POINTS_EXCLUSIVE_OR_GATE_FTA: [Point; 3] =
    [pc(fw(0.5), fh(1.0), -0.104528, 0.994522), pc(fw(0.25), fh(0.0), 0.0, -1.0), pc(fw(0.75), fh(0.0), 0.156434, -0.987688)];
pub(super) static CATALOG_INHIBIT_GATE_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 13.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_INHIBIT_GATE_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_INHIBIT_GATE_FTA: More = More { dress: Some(&DRESS_INHIBIT_GATE_FTA), hidden: false, brings: &[] };
static POINTS_INHIBIT_GATE_FTA: [Point; 4] = [
    pc(fw(0.5), fh(1.0), 0.559193, 0.829038),
    pc(fw(0.5), fh(0.0), 0.559193, -0.829038),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
];
pub(super) static CATALOG_VOTING_GATE_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_VOTING_GATE_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    text: TextSpec::Plain("m:0:0"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_VOTING_GATE_FTA: More = More { dress: Some(&DRESS_VOTING_GATE_FTA), hidden: false, brings: &[] };
pub(super) static CATALOG_EVENT_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 13.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(2),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_EVENT_FTA: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], obj_type: Some(1), ..Dress::NONE };
static MORE_EVENT_FTA: More = More { dress: Some(&DRESS_EVENT_FTA), hidden: false, brings: &[] };
static POINTS_EVENT_FTA: [Point; 2] = [pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.5), fh(0.0), 0.0, -1.0)];
pub(super) static CATALOG_BASIC_EVENT_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 20.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(1),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_BASIC_EVENT_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_BASIC_EVENT_FTA: More = More { dress: Some(&DRESS_BASIC_EVENT_FTA), hidden: false, brings: &[] };
static POINTS_BASIC_EVENT_FTA: [Point; 1] = [pc(fw(0.5), fh(1.0), 0.0, 1.0)];
pub(super) static CATALOG_UNDEVELOPED_EVENT_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(1),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_UNDEVELOPED_EVENT_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_UNDEVELOPED_EVENT_FTA: More = More { dress: Some(&DRESS_UNDEVELOPED_EVENT_FTA), hidden: false, brings: &[] };
static POINTS_UNDEVELOPED_EVENT_FTA: [Point; 1] = [pc(fw(0.5), fh(1.0), 0.615661, 0.788011)];
pub(super) static CATALOG_HOUSE_EVENT_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(17.0, 20.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(1),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_HOUSE_EVENT_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_HOUSE_EVENT_FTA: More = More { dress: Some(&DRESS_HOUSE_EVENT_FTA), hidden: false, brings: &[] };
static POINTS_HOUSE_EVENT_FTA: [Point; 1] = [pc(fw(0.5), fh(1.0), 0.656059, 0.75471)];
pub(super) static CATALOG_CONDITIONAL_EVENT_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 13.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CONDITIONAL_EVENT_FTA: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], obj_type: Some(1), ..Dress::NONE };
static MORE_CONDITIONAL_EVENT_FTA: More = More { dress: Some(&DRESS_CONDITIONAL_EVENT_FTA), hidden: false, brings: &[] };
static POINTS_CONDITIONAL_EVENT_FTA: [Point; 4] = [
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.5), fh(0.0), 0.034899, -0.999391),
    pc(fw(0.0), fh(0.5), -0.999391, 0.034899),
    pc(fw(1.0), fh(0.5), 0.99863, 0.052336),
];
pub(super) static CATALOG_TRANSFER_SYMBOL_FTA: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 17.5)) },
    layers: &["Flowchart"],
    points: Points::Observed(6),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_TRANSFER_SYMBOL_FTA: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_TRANSFER_SYMBOL_FTA: More = More { dress: Some(&DRESS_TRANSFER_SYMBOL_FTA), hidden: false, brings: &[] };
static POINTS_TRANSFER_SYMBOL_FTA: [Point; 6] = [
    pc(fw(0.5), fh(1.0), -0.965926, 0.258819),
    pc(fw(1.0), fh(0.0), 0.0, -1.0),
    pc(fw(0.0), fh(0.0), 0.0, -1.0),
    pc(fw(0.25), fh(0.5), -0.99863, 0.052336),
    pc(fw(0.75), fh(0.5), -0.965926, 0.258819),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
];
static USER_EFFECT_CAE: [UserRow; 3] = [
    UserRow { name: "Scale", value: UserValue::Formula("1") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "GlueToLine", value: UserValue::Formula("TRUE") },
];
pub(super) static CATALOG_EFFECT_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(125.0, 0.0)) },
    user: &USER_EFFECT_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_EFFECT_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 12.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_EFFECT_CAE: More = More { dress: Some(&DRESS_EFFECT_CAE), hidden: false, brings: &[] };
pub(super) static CATALOG_FISH_FRAME_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(250.0, 180.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_FISH_FRAME_CAE: Dress = Dress {
    line_weight_pt: Some(0.24),
    fill_pattern: Some(0),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("GlueType", 8.0)],
    ..Dress::NONE
};
static MORE_FISH_FRAME_CAE: More = More { dress: Some(&DRESS_FISH_FRAME_CAE), hidden: false, brings: &[] };
pub(super) static CATALOG_CATEGORY_1_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.311, 0.0)) },
    user: &USER_EFFECT_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CATEGORY_1_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 12.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_CATEGORY_1_CAE: More = More { dress: Some(&DRESS_CATEGORY_1_CAE), hidden: false, brings: &[] };
static POINTS_CATEGORY_1_CAE: [Point; 4] = [
    pc(fw(-0.223748853), crate::stencil::fk(-0.3639), -0.994522, -0.104528),
    pc(fw(-0.139819404), crate::stencil::fk(0.1268), -0.99863, 0.052336),
    pc(fw(0.083929449), crate::stencil::fk(0.4907), -0.978148, 0.207912),
    pc(fw(0.0), crate::stencil::fk(0.0), -0.965926, -0.258819),
];
pub(super) static CATALOG_CATEGORY_2_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.311, 0.0)) },
    user: &USER_EFFECT_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CATEGORY_2_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 12.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_CATEGORY_2_CAE: More = More { dress: Some(&DRESS_CATEGORY_2_CAE), hidden: false, brings: &[] };
static POINTS_CATEGORY_2_CAE: [Point; 4] = [
    pc(fw(0.083929449), crate::stencil::fk(-0.4907), -0.978148, -0.207912),
    pc(fw(-0.139819404), crate::stencil::fk(-0.1268), -0.99863, -0.052336),
    pc(fw(-0.223748853), crate::stencil::fk(0.3639), -0.994522, 0.104528),
    pc(fw(0.0), crate::stencil::fk(0.0), -0.965926, 0.258819),
];
pub(super) static CATALOG_PRIMARY_CAUSE_1_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    user: &USER_EFFECT_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PRIMARY_CAUSE_1_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_PRIMARY_CAUSE_1_CAE: More = More { dress: Some(&DRESS_PRIMARY_CAUSE_1_CAE), hidden: false, brings: &[] };
pub(super) static CATALOG_PRIMARY_CAUSE_2_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    user: &USER_EFFECT_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PRIMARY_CAUSE_2_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_PRIMARY_CAUSE_2_CAE: More = More { dress: Some(&DRESS_PRIMARY_CAUSE_2_CAE), hidden: false, brings: &[] };
static USER_SECONDARY_CAUSE_1_CAE: [UserRow; 2] =
    [UserRow { name: "Scale", value: UserValue::Formula("1") }, UserRow { name: "AntiScale", value: UserValue::Formula("1") }];
pub(super) static CATALOG_SECONDARY_CAUSE_1_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.806, 0.0)) },
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SECONDARY_CAUSE_1_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_SECONDARY_CAUSE_1_CAE: More = More { dress: Some(&DRESS_SECONDARY_CAUSE_1_CAE), hidden: false, brings: &[] };
pub(super) static CATALOG_SECONDARY_CAUSE_2_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.806, 0.0)) },
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SECONDARY_CAUSE_2_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_SECONDARY_CAUSE_2_CAE: More = More { dress: Some(&DRESS_SECONDARY_CAUSE_2_CAE), hidden: false, brings: &[] };
pub(super) static CATALOG_SECONDARY_CAUSE_3_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.806, 0.0)) },
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SECONDARY_CAUSE_3_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_SECONDARY_CAUSE_3_CAE: More = More { dress: Some(&DRESS_SECONDARY_CAUSE_3_CAE), hidden: false, brings: &[] };
pub(super) static CATALOG_SECONDARY_CAUSE_4_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.806, 0.0)) },
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SECONDARY_CAUSE_4_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_SECONDARY_CAUSE_4_CAE: More = More { dress: Some(&DRESS_SECONDARY_CAUSE_4_CAE), hidden: false, brings: &[] };
pub(super) static CATALOG_SECONDARY_CAUSE_5_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.806, 0.0)) },
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SECONDARY_CAUSE_5_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_SECONDARY_CAUSE_5_CAE: More = More { dress: Some(&DRESS_SECONDARY_CAUSE_5_CAE), hidden: false, brings: &[] };
pub(super) static CATALOG_SECONDARY_CAUSE_6_CAE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.806, 0.0)) },
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SECONDARY_CAUSE_6_CAE: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_SECONDARY_CAUSE_6_CAE: More = More { dress: Some(&DRESS_SECONDARY_CAUSE_6_CAE), hidden: false, brings: &[] };
static DATA_TAGGED_PROCESS_AUD: [FieldDef; 3] = [
    FieldDef { row: "Cost", label: "Cost", kind: FieldKind::Currency, value: "0.0000", prompt: "" },
    FieldDef { row: "Duration", label: "Duration", kind: FieldKind::Number, value: "0.0000", prompt: "" },
    FieldDef { row: "Resources", label: "Resources", kind: FieldKind::String, value: "0.0000", prompt: "" },
];
static ACTIONS_TAGGED_PROCESS_AUD: [ActionRow; 2] = [
    ActionRow::new("Row_1", "Untagged").does(Behaviour::Toggle { cell: Local::User("Untagged") }),
    ActionRow::new("Row_2", "%Properties").runs("DOCMD(1312)"),
];
static USER_TAGGED_PROCESS_AUD: [UserRow; 2] =
    [UserRow { name: "ScaleFactor", value: UserValue::Formula("1") }, UserRow { name: "Untagged", value: UserValue::Formula("FALSE") }];
pub(super) static CATALOG_TAGGED_PROCESS_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_TAGGED_PROCESS_AUD,
    user: &USER_TAGGED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_TAGGED_PROCESS_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_TAGGED_PROCESS_AUD: More = More { dress: Some(&DRESS_TAGGED_PROCESS_AUD), hidden: false, brings: &[] };
static POINTS_TAGGED_PROCESS_AUD: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0)];
static ACTIONS_DIVIDED_PROCESS_AUD: [ActionRow; 1] = [ActionRow::new("Row_1", "%Properties").runs("DOCMD(1312)")];
static USER_DIVIDED_PROCESS_AUD: [UserRow; 1] = [UserRow { name: "AntiScale", value: UserValue::Formula("1") }];
pub(super) static CATALOG_DIVIDED_PROCESS_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_DIVIDED_PROCESS_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_DIVIDED_PROCESS_AUD: More = More { dress: Some(&DRESS_DIVIDED_PROCESS_AUD), hidden: false, brings: &[] };
static POINTS_DIVIDED_PROCESS_AUD: [Point; 4] =
    [pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0)];
static ACTIONS_LINED_SHADED_PROCESS_AUD: [ActionRow; 4] = [
    ActionRow::new("Row_1", "Line Only").checked().does(Behaviour::Choose { cell: Local::User("Shading"), value: Literal::Number(1.0) }),
    ActionRow::new("Row_2", "Gray Shading").does(Behaviour::Choose { cell: Local::User("Shading"), value: Literal::Number(2.0) }),
    ActionRow::new("Row_3", "Black Shading").does(Behaviour::Choose { cell: Local::User("Shading"), value: Literal::Number(3.0) }),
    ActionRow::new("Row_4", "%Properties").runs("DOCMD(1312)"),
];
static USER_LINED_SHADED_PROCESS_AUD: [UserRow; 1] = [UserRow { name: "Shading", value: UserValue::Formula("1") }];
pub(super) static CATALOG_LINED_SHADED_PROCESS_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_LINED_SHADED_PROCESS_AUD,
    user: &USER_LINED_SHADED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_LINED_SHADED_PROCESS_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_LINED_SHADED_PROCESS_AUD: More = More { dress: Some(&DRESS_LINED_SHADED_PROCESS_AUD), hidden: false, brings: &[] };
static USER_MULTI_PROC_DOC_AUD: [UserRow; 1] = [UserRow { name: "scaling", value: UserValue::Formula("1") }];
pub(super) static CATALOG_MULTI_PROC_DOC_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_MULTI_PROC_DOC_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MULTI_PROC_DOC_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_MULTI_PROC_DOC_AUD: More = More { dress: Some(&DRESS_MULTI_PROC_DOC_AUD), hidden: false, brings: &[] };
static POINTS_MULTI_PROC_DOC_AUD: [Point; 8] = [
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(0.5), fh(1.4233), 0.0, 1.0),
    pc(fw(0.5), fh(1.8467), -1.0, 0.0),
    pc(fw(1.254), fh(0.5), 1.0, 0.0),
    pc(fw(1.508), fh(0.5), 0.0, -1.0),
];
pub(super) static CATALOG_EVENT_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_MULTI_PROC_DOC_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_EVENT_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_EVENT_AUD: More = More { dress: Some(&DRESS_EVENT_AUD), hidden: false, brings: &[] };
static POINTS_EVENT_AUD: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(1.0), 0.0, 1.0)];
pub(super) static CATALOG_DIVIDED_EVENT_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_DIVIDED_EVENT_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_DIVIDED_EVENT_AUD: More = More { dress: Some(&DRESS_DIVIDED_EVENT_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_DECISION_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DECISION_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DECISION_AUD: More = More { dress: Some(&DRESS_DECISION_AUD), hidden: false, brings: &[] };
static POINTS_DECISION_AUD: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.5), fh(0.0), 0.0, -1.0)];
pub(super) static CATALOG_TERMINATOR_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_TERMINATOR_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_TERMINATOR_AUD: More = More { dress: Some(&DRESS_TERMINATOR_AUD), hidden: false, brings: &[] };
static USER_TAGGED_DOCUMENT_AUD: [UserRow; 2] =
    [UserRow { name: "scaling", value: UserValue::Formula("1") }, UserRow { name: "Untagged", value: UserValue::Formula("FALSE") }];
pub(super) static CATALOG_TAGGED_DOCUMENT_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_TAGGED_PROCESS_AUD,
    user: &USER_TAGGED_DOCUMENT_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_TAGGED_DOCUMENT_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_TAGGED_DOCUMENT_AUD: More = More { dress: Some(&DRESS_TAGGED_DOCUMENT_AUD), hidden: false, brings: &[] };
static POINTS_TAGGED_DOCUMENT_AUD: [Point; 4] =
    [pc(fw(0.5), fh(0.125), 0.0, -1.0), pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.0), fh(0.5), -1.0, 0.0)];
pub(super) static CATALOG_LINED_DOCUMENT_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_LINED_DOCUMENT_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_LINED_DOCUMENT_AUD: More = More { dress: Some(&DRESS_LINED_DOCUMENT_AUD), hidden: false, brings: &[] };
static POINTS_LINED_DOCUMENT_AUD: [Point; 4] =
    [pc(fw(0.5), fh(0.1389), 0.0, -1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0)];
pub(super) static CATALOG_MULTI_DOCUMENT_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_MULTI_PROC_DOC_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MULTI_DOCUMENT_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_MULTI_DOCUMENT_AUD: More = More { dress: Some(&DRESS_MULTI_DOCUMENT_AUD), hidden: false, brings: &[] };
static POINTS_MULTI_DOCUMENT_AUD: [Point; 8] = [
    pc(fw(1.3333), fh(0.75), 0.0, 1.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.5), fh(0.125), 0.0, -1.0),
    pc(fw(0.5), fh(1.4233), 0.0, 1.0),
    pc(fw(0.5), fh(1.8467), -1.0, 0.0),
    pc(fw(1.254), fh(0.5), 1.0, 0.0),
];
pub(super) static CATALOG_I_O_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_I_O_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_I_O_AUD: More = More { dress: Some(&DRESS_I_O_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_MANUAL_INPUT_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 12.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_MULTI_PROC_DOC_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MANUAL_INPUT_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_MANUAL_INPUT_AUD: More = More { dress: Some(&DRESS_MANUAL_INPUT_AUD), hidden: false, brings: &[] };
static POINTS_MANUAL_INPUT_AUD: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(0.75), 0.0, 1.0)];
pub(super) static CATALOG_MANUAL_OPERATION_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_MULTI_PROC_DOC_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MANUAL_OPERATION_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_MANUAL_OPERATION_AUD: More = More { dress: Some(&DRESS_MANUAL_OPERATION_AUD), hidden: false, brings: &[] };
static POINTS_MANUAL_OPERATION_AUD: [Point; 4] =
    [pc(fw(0.125), fh(0.5), -1.0, 0.0), pc(fw(0.875), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(1.0), 0.0, 1.0)];
pub(super) static CATALOG_DISPLAY_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DISPLAY_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DISPLAY_AUD: More = More { dress: Some(&DRESS_DISPLAY_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_DATA_TRANSMISSION_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_MULTI_PROC_DOC_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DATA_TRANSMISSION_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DATA_TRANSMISSION_AUD: More = More { dress: Some(&DRESS_DATA_TRANSMISSION_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_DATABASE_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DATABASE_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DATABASE_AUD: More = More { dress: Some(&DRESS_DATABASE_AUD), hidden: false, brings: &[] };
static POINTS_DATABASE_AUD: [Point; 4] =
    [pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(1.0), 0.0, 1.0)];
pub(super) static CATALOG_DISK_STORAGE_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 20.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DISK_STORAGE_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DISK_STORAGE_AUD: More = More { dress: Some(&DRESS_DISK_STORAGE_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_MAGNETIC_TAPE_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MAGNETIC_TAPE_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_MAGNETIC_TAPE_AUD: More = More { dress: Some(&DRESS_MAGNETIC_TAPE_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_MANUAL_FILE_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MANUAL_FILE_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_MANUAL_FILE_AUD: More = More { dress: Some(&DRESS_MANUAL_FILE_AUD), hidden: false, brings: &[] };
static POINTS_MANUAL_FILE_AUD: [Point; 4] =
    [pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.25), fh(0.5), -1.0, 0.0), pc(fw(0.75), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0)];
pub(super) static CATALOG_DISKETTE_1_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DISKETTE_1_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 6.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DISKETTE_1_AUD: More = More { dress: Some(&DRESS_DISKETTE_1_AUD), hidden: false, brings: &[] };
static POINTS_DISKETTE_1_AUD: [Point; 4] =
    [pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.0), fh(0.5), -1.0, 0.0)];
pub(super) static CATALOG_DISKETTE_2_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DISKETTE_2_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_DISKETTE_2_AUD: More = More { dress: Some(&DRESS_DISKETTE_2_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_CHECK_1_AUDIT_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CHECK_1_AUDIT_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_CHECK_1_AUDIT_AUD: More = More { dress: Some(&DRESS_CHECK_1_AUDIT_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_CHECK_2_AUDIT_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CHECK_2_AUDIT_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_CHECK_2_AUDIT_AUD: More = More { dress: Some(&DRESS_CHECK_2_AUDIT_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_COMPARE_1_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.525, 9.525)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_COMPARE_1_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_COMPARE_1_AUD: More = More { dress: Some(&DRESS_COMPARE_1_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_COMPARE_2_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_COMPARE_2_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_COMPARE_2_AUD: More = More { dress: Some(&DRESS_COMPARE_2_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_REFERENCE_POINT_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.4, 17.4625)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(2),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_REFERENCE_POINT_AUD: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], data: &DATA_TAGGED_PROCESS_AUD, obj_type: Some(1), ..Dress::NONE };
static MORE_REFERENCE_POINT_AUD: More = More { dress: Some(&DRESS_REFERENCE_POINT_AUD), hidden: false, brings: &[] };
static POINTS_REFERENCE_POINT_AUD: [Point; 2] =
    [pc(fw(0.0), crate::stencil::fk(0.3438), 0.0, 0.0), pc(fw(1.0), crate::stencil::fk(0.3438), 0.0, 0.0)];
pub(super) static CATALOG_ON_PAGE_REFERENCE_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_ON_PAGE_REFERENCE_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_ON_PAGE_REFERENCE_AUD: More = More { dress: Some(&DRESS_ON_PAGE_REFERENCE_AUD), hidden: false, brings: &[] };
static ACTIONS_OFF_PAGE_REFERENCE_AUD: [ActionRow; 5] = [
    ActionRow::new("Row_1", "Outgoing").checked().does(Behaviour::Choose { cell: Local::User("ShapeAppearance"), value: Literal::Number(1.0) }),
    ActionRow::new("Row_2", "Incoming").does(Behaviour::Choose { cell: Local::User("ShapeAppearance"), value: Literal::Number(2.0) }),
    ActionRow::new("Row_3", "Circle").does(Behaviour::Choose { cell: Local::User("ShapeAppearance"), value: Literal::Number(3.0) }),
    ActionRow::new("Row_4", "Arrow").does(Behaviour::Choose { cell: Local::User("ShapeAppearance"), value: Literal::Number(4.0) }),
    ActionRow::new("Row_5", "%Properties").runs("DOCMD(1312)"),
];
static USER_OFF_PAGE_REFERENCE_AUD: [UserRow; 1] = [UserRow { name: "ShapeAppearance", value: UserValue::Formula("1") }];
pub(super) static CATALOG_OFF_PAGE_REFERENCE_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_OFF_PAGE_REFERENCE_AUD,
    user: &USER_OFF_PAGE_REFERENCE_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "the dialog a drop opens: DiaCraft has none yet"],
    ..Catalog::NONE
};
static DRESS_OFF_PAGE_REFERENCE_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_OFF_PAGE_REFERENCE_AUD: More = More { dress: Some(&DRESS_OFF_PAGE_REFERENCE_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_TITLE_BLOCK_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(100.0, 12.5)) },
    user: &USER_MULTI_PROC_DOC_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_TITLE_BLOCK_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockGroup", 1.0), ("LockTextEdit", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_TITLE_BLOCK_AUD: More = More { dress: Some(&DRESS_TITLE_BLOCK_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_NOTE_BLOCK_AUD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(45.0, 50.0)) },
    user: &USER_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_NOTE_BLOCK_AUD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockHeight", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_NOTE_BLOCK_AUD: More = More { dress: Some(&DRESS_NOTE_BLOCK_AUD), hidden: false, brings: &[] };
pub(super) static CATALOG_PERSON_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 30.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PERSON_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_PERSON_ITS: More = More { dress: Some(&DRESS_PERSON_ITS), hidden: false, brings: &[] };
pub(super) static CATALOG_SERVICE_DESK_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 25.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SERVICE_DESK_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_SERVICE_DESK_ITS: More = More { dress: Some(&DRESS_SERVICE_DESK_ITS), hidden: false, brings: &[] };
pub(super) static CATALOG_COMMITTEE_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 40.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_COMMITTEE_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_COMMITTEE_ITS: More = More { dress: Some(&DRESS_COMMITTEE_ITS), hidden: false, brings: &[] };
pub(super) static CATALOG_DEPARTMENT_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_DEPARTMENT_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_DEPARTMENT_ITS: More = More { dress: Some(&DRESS_DEPARTMENT_ITS), hidden: false, brings: &[] };
pub(super) static CATALOG_VENDOR_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 30.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_VENDOR_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_VENDOR_ITS: More = More { dress: Some(&DRESS_VENDOR_ITS), hidden: false, brings: &[] };
pub(super) static CATALOG_INCIDENT_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 30.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_INCIDENT_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_INCIDENT_ITS: More = More { dress: Some(&DRESS_INCIDENT_ITS), hidden: false, brings: &[] };
pub(super) static CATALOG_SERVICE_REQUEST_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SERVICE_REQUEST_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_SERVICE_REQUEST_ITS: More = More { dress: Some(&DRESS_SERVICE_REQUEST_ITS), hidden: false, brings: &[] };
pub(super) static CATALOG_REQUEST_FOR_CHANGE_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 30.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_REQUEST_FOR_CHANGE_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_REQUEST_FOR_CHANGE_ITS: More = More { dress: Some(&DRESS_REQUEST_FOR_CHANGE_ITS), hidden: false, brings: &[] };
pub(super) static CATALOG_AGREEMENT_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 20.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_AGREEMENT_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_AGREEMENT_ITS: More = More { dress: Some(&DRESS_AGREEMENT_ITS), hidden: false, brings: &[] };
static DATA_CONFIGURATION_MANAGEMENT_DATABASE_ITS: [FieldDef; 3] = [
    FieldDef { row: "ShapeClass", label: "ShapeClass", kind: FieldKind::String, value: "Connectivity", prompt: "" },
    FieldDef { row: "ShapeType", label: "ShapeType", kind: FieldKind::String, value: "Conceptual", prompt: "" },
    FieldDef { row: "SubShapeType", label: "SubShapeType", kind: FieldKind::String, value: "Data", prompt: "" },
];
static USER_CONFIGURATION_MANAGEMENT_DATABASE_ITS: [UserRow; 5] = [
    UserRow { name: "visLegendShape", value: UserValue::Formula("2") },
    UserRow { name: "HasText", value: UserValue::Formula("FALSE") },
    UserRow { name: "ShapeClass", value: UserValue::Formula("4") },
    UserRow { name: "ShapeType", value: UserValue::Formula("7") },
    UserRow { name: "SubShapeType", value: UserValue::Formula("15") },
];
pub(super) static CATALOG_CONFIGURATION_MANAGEMENT_DATABASE_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 25.0)) },
    data: &DATA_CONFIGURATION_MANAGEMENT_DATABASE_ITS,
    user: &USER_CONFIGURATION_MANAGEMENT_DATABASE_ITS,
    points: Points::Observed(1),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_CONFIGURATION_MANAGEMENT_DATABASE_ITS: Dress = Dress {
    line_weight_pt: Some(0.72),
    data: &DATA_CONFIGURATION_MANAGEMENT_DATABASE_ITS,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_CONFIGURATION_MANAGEMENT_DATABASE_ITS: More =
    More { dress: Some(&DRESS_CONFIGURATION_MANAGEMENT_DATABASE_ITS), hidden: false, brings: &[] };
static POINTS_CONFIGURATION_MANAGEMENT_DATABASE_ITS: [Point; 1] = [pc(fw(0.5), fh(0.5), -1.0, 0.0)];
pub(super) static CATALOG_KNOWLEDGE_BASE_ITS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 30.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_KNOWLEDGE_BASE_ITS: Dress = Dress { line_weight_pt: Some(0.72), locks: &[("GlueType", 2.0)], ..Dress::NONE };
static MORE_KNOWLEDGE_BASE_ITS: More = More { dress: Some(&DRESS_KNOWLEDGE_BASE_ITS), hidden: false, brings: &[] };
static DATA_PROCESS_PIF: [FieldDef; 11] = [
    FieldDef { row: "ProcessNumber", label: "Process Number", kind: FieldKind::Number, value: "0.0000", prompt: "" },
    FieldDef { row: "Owner", label: "Owner", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Function", label: "Function", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "TargetCycleTime", label: "Target Cycle Time", kind: FieldKind::Number, value: "0.0000", prompt: "" },
    FieldDef { row: "ActualCycleTime", label: "Actual Cycle Time", kind: FieldKind::Number, value: "0.0000", prompt: "" },
    FieldDef { row: "TargetCost", label: "Target Cost", kind: FieldKind::Currency, value: "0.0000", prompt: "" },
    FieldDef { row: "ActualCost", label: "Actual Cost", kind: FieldKind::Currency, value: "0.0000", prompt: "" },
    FieldDef { row: "DefectDefinition", label: "Defect Definition", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "CriticalToQuality1", label: "Critical To Quality 1", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "CriticalToQuality2", label: "Critical To Quality 2", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "CriticalToQuality3", label: "Critical To Quality 3", kind: FieldKind::String, value: "", prompt: "" },
];
static ACTIONS_PROCESS_PIF: [ActionRow; 3] = [
    ActionRow::new("Row_1", "%Properties").runs("DOCMD(1312)"),
    ActionRow::new("SetDefaultSize", "Set to Default Size").hidden().disabled(),
    ActionRow::new("ResizeWithText", "Resize with Text").hidden().disabled(),
];
static USER_PROCESS_PIF: [UserRow; 3] = [
    UserRow { name: "DefaultWidth", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "DefaultHeight", value: UserValue::Formula("15 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Formula("15 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_PROCESS_PIF: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 0.75 }, metric: mm(25.0, 15.0) },
    data: &DATA_PROCESS_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_PROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does"],
    ..Catalog::NONE
};
static DRESS_PROCESS_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_PROCESS_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_PROCESS_PIF: More = More { dress: Some(&DRESS_PROCESS_PIF), hidden: false, brings: &[] };
static DATA_DECISION_PIF: [FieldDef; 12] = [
    FieldDef { row: "ProcessNumber", label: "Process Number", kind: FieldKind::Number, value: "0.0000", prompt: "" },
    FieldDef { row: "Owner", label: "Owner", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Function", label: "Function", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "TargetCycleTime", label: "Target Cycle Time", kind: FieldKind::Number, value: "0.0000", prompt: "" },
    FieldDef { row: "ActualCycleTime", label: "Actual Cycle Time", kind: FieldKind::Number, value: "0.0000", prompt: "" },
    FieldDef { row: "TargetCost", label: "Target Cost", kind: FieldKind::Currency, value: "0.0000", prompt: "" },
    FieldDef { row: "ActualCost", label: "Actual Cost", kind: FieldKind::Currency, value: "0.0000", prompt: "" },
    FieldDef { row: "CriteriaForYes", label: "Criteria for Yes Decision", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "DefectDefinition", label: "Defect Definition", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "CriticalToQuality1", label: "Critical To Quality 1", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "CriticalToQuality2", label: "Critical To Quality 2", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "CriticalToQuality3", label: "Critical To Quality 3", kind: FieldKind::String, value: "", prompt: "" },
];
pub(super) static CATALOG_DECISION_PIF: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 0.75 }, metric: mm(25.0, 15.0) },
    data: &DATA_DECISION_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_PROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does"],
    ..Catalog::NONE
};
static DRESS_DECISION_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_DECISION_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DECISION_PIF: More = More { dress: Some(&DRESS_DECISION_PIF), hidden: false, brings: &[] };
static USER_SUBPROCESS_PIF: [UserRow; 4] = [
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "DefaultWidth", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "DefaultHeight", value: UserValue::Formula("15 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Formula("15 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_SUBPROCESS_PIF: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 0.75 }, metric: mm(25.0, 15.0) },
    data: &DATA_PROCESS_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_SUBPROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &[
        "what the menu item Set to Default Size does",
        "what the menu item Resize with Text does",
        "what each control handle's drag does, read from its behaviour codes only",
    ],
    ..Catalog::NONE
};
static DRESS_SUBPROCESS_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_PROCESS_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_SUBPROCESS_PIF: More = More { dress: Some(&DRESS_SUBPROCESS_PIF), hidden: false, brings: &[] };
static DATA_START_END_PIF: [FieldDef; 3] = [
    FieldDef { row: "ProcessNumber", label: "Process Number", kind: FieldKind::Number, value: "0.0000", prompt: "" },
    FieldDef { row: "Owner", label: "Owner", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "Function", label: "Function", kind: FieldKind::String, value: "", prompt: "" },
];
static USER_START_END_PIF: [UserRow; 3] = [
    UserRow { name: "DefaultWidth", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "DefaultHeight", value: UserValue::Formula("10 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Formula("10 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_START_END_PIF: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 0.375 }, metric: mm(25.0, 10.0) },
    data: &DATA_START_END_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_START_END_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does"],
    ..Catalog::NONE
};
static DRESS_START_END_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_START_END_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_START_END_PIF: More = More { dress: Some(&DRESS_START_END_PIF), hidden: false, brings: &[] };
pub(super) static CATALOG_DOCUMENT_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_START_END_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_PROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does", "the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DOCUMENT_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_START_END_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DOCUMENT_PIF: More = More { dress: Some(&DRESS_DOCUMENT_PIF), hidden: false, brings: &[] };
static POINTS_DOCUMENT_PIF: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.5), fh(0.125), 0.0, -1.0)];
pub(super) static CATALOG_DATA_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_START_END_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_PROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does", "the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DATA_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_START_END_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DATA_PIF: More = More { dress: Some(&DRESS_DATA_PIF), hidden: false, brings: &[] };
pub(super) static CATALOG_DATABASE_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_START_END_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_PROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(5),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does", "the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DATABASE_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_START_END_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DATABASE_PIF: More = More { dress: Some(&DRESS_DATABASE_PIF), hidden: false, brings: &[] };
static POINTS_DATABASE_PIF: [Point; 5] = [
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(1.075), fh(0.5), 1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
];
pub(super) static CATALOG_EXTERNAL_DATA_PIF: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: 1.0, height: 0.75 }, metric: mm(25.0, 15.0) },
    data: &DATA_START_END_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_PROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does"],
    ..Catalog::NONE
};
static DRESS_EXTERNAL_DATA_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_START_END_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_EXTERNAL_DATA_PIF: More = More { dress: Some(&DRESS_EXTERNAL_DATA_PIF), hidden: false, brings: &[] };
static POINTS_EXTERNAL_DATA_PIF: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.925), fh(0.5), 1.0, 0.0)];
pub(super) static CATALOG_CUSTOM_1_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_START_END_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_SUBPROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does", "the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CUSTOM_1_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_START_END_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_CUSTOM_1_PIF: More = More { dress: Some(&DRESS_CUSTOM_1_PIF), hidden: false, brings: &[] };
static POINTS_CUSTOM_1_PIF: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(0.8), 0.0, 1.0)];
pub(super) static CATALOG_CUSTOM_2_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_START_END_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_SUBPROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does", "the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CUSTOM_2_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_START_END_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_CUSTOM_2_PIF: More = More { dress: Some(&DRESS_CUSTOM_2_PIF), hidden: false, brings: &[] };
static POINTS_CUSTOM_2_PIF: [Point; 4] =
    [pc(fw(0.12), fh(0.5), -1.0, 0.0), pc(fw(0.88), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(1.0), 0.0, 1.0)];
pub(super) static CATALOG_CUSTOM_3_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_START_END_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_PROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does", "the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CUSTOM_3_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_START_END_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_CUSTOM_3_PIF: More = More { dress: Some(&DRESS_CUSTOM_3_PIF), hidden: false, brings: &[] };
pub(super) static CATALOG_CUSTOM_4_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_START_END_PIF,
    actions: &ACTIONS_PROCESS_PIF,
    user: &USER_SUBPROCESS_PIF,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["what the menu item Set to Default Size does", "what the menu item Resize with Text does", "the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CUSTOM_4_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_START_END_PIF,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_CUSTOM_4_PIF: More = More { dress: Some(&DRESS_CUSTOM_4_PIF), hidden: false, brings: &[] };
pub(super) static CATALOG_ON_PAGE_REFERENCE_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(9.0, 9.0)) },
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Connector", "Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_ON_PAGE_REFERENCE_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_ON_PAGE_REFERENCE_PIF: More = More { dress: Some(&DRESS_ON_PAGE_REFERENCE_PIF), hidden: false, brings: &[] };
pub(super) static CATALOG_OFF_PAGE_REFERENCE_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.0, 12.0)) },
    actions: &ACTIONS_OFF_PAGE_REFERENCE_AUD,
    user: &USER_OFF_PAGE_REFERENCE_AUD,
    layers: &["Connector", "Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "the dialog a drop opens: DiaCraft has none yet"],
    ..Catalog::NONE
};
static DRESS_OFF_PAGE_REFERENCE_PIF: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_OFF_PAGE_REFERENCE_PIF: More = More { dress: Some(&DRESS_OFF_PAGE_REFERENCE_PIF), hidden: false, brings: &[] };
pub(super) static CATALOG_DYNAMIC_CONNECTOR_PIF: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.921, 0.0)) },
    layers: &["Connector"],
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_DYNAMIC_CONNECTOR_PIF: Dress = Dress {
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockHeight", 1.0), ("GlueType", 2.0)],
    obj_type: Some(2),
    ..Dress::NONE
};
static MORE_DYNAMIC_CONNECTOR_PIF: More = More { dress: Some(&DRESS_DYNAMIC_CONNECTOR_PIF), hidden: true, brings: &[] };
static DATA_COMPLETE_HOQ: [FieldDef; 1] = [FieldDef {
    row: "MatrixSize",
    label: "Matrix size",
    kind: FieldKind::FixedList("Small matrix;Medium matrix;Large matrix"),
    value: "Medium matrix",
    prompt: "",
}];
static ACTIONS_COMPLETE_HOQ: [ActionRow; 7] = [
    ActionRow::new("MatrixSizeS", "").hidden(),
    ActionRow::new("MatrixSizeM", "").checked().hidden(),
    ActionRow::new("MatrixSizeL", "").hidden(),
    ActionRow::new("AR", "Add Row").does(Behaviour::Step { cell: Local::User("numRows"), by: 1, low: 1, high: Bound::Fixed(MAX_CELLS), wrap: false }),
    ActionRow::new("SR", "Subtract Row").does(Behaviour::Step {
        cell: Local::User("numRows"),
        by: -1,
        low: 1,
        high: Bound::Fixed(MAX_CELLS),
        wrap: false,
    }),
    ActionRow::new("AC", "Add Column").does(Behaviour::Step {
        cell: Local::User("numCols"),
        by: 1,
        low: 1,
        high: Bound::Fixed(MAX_CELLS),
        wrap: false,
    }),
    ActionRow::new("SC", "Subtract Column").does(Behaviour::Step {
        cell: Local::User("numCols"),
        by: -1,
        low: 1,
        high: Bound::Fixed(MAX_CELLS),
        wrap: false,
    }),
];
static USER_COMPLETE_HOQ: [UserRow; 24] = [
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRow", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowLabels", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowShape", value: UserValue::Formula("55 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "numRows", value: UserValue::Formula("6") },
    UserRow { name: "Strings", value: UserValue::Text("Rows:  ;Columns:") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "hColLabels", value: UserValue::Formula("25.4 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "hCols", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_COMPLETE_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COMPLETE_HOQ,
    user: &USER_COMPLETE_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_COMPLETE_HOQ: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_COMPLETE_HOQ, locks: &[("LockGroup", 1.0), ("GlueType", 8.0)], obj_type: Some(8), ..Dress::NONE };
static MORE_COMPLETE_HOQ: More = More { dress: Some(&DRESS_COMPLETE_HOQ), hidden: false, brings: &[] };
static USER_MATRIX_HOQ: [UserRow; 20] = [
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRow", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowLabels", value: UserValue::Formula("0") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "numRows", value: UserValue::Formula("6") },
    UserRow { name: "Strings", value: UserValue::Text("Rows:  ;Columns:") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "hMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_MATRIX_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COMPLETE_HOQ,
    user: &USER_MATRIX_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MATRIX_HOQ: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_COMPLETE_HOQ, locks: &[("LockGroup", 1.0), ("GlueType", 8.0)], obj_type: Some(8), ..Dress::NONE };
static MORE_MATRIX_HOQ: More = More { dress: Some(&DRESS_MATRIX_HOQ), hidden: false, brings: &[] };
static USER_ROWS_AND_COLUMNS_HOQ: [UserRow; 24] = [
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRow", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowLabels", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowShape", value: UserValue::Formula("55 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "numRows", value: UserValue::Formula("6") },
    UserRow { name: "Strings", value: UserValue::Text("Rows:  ;Columns:") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "hColLabels", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "hCols", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_ROWS_AND_COLUMNS_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COMPLETE_HOQ,
    user: &USER_ROWS_AND_COLUMNS_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_ROWS_AND_COLUMNS_HOQ: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_COMPLETE_HOQ, locks: &[("LockGroup", 1.0), ("GlueType", 8.0)], obj_type: Some(8), ..Dress::NONE };
static MORE_ROWS_AND_COLUMNS_HOQ: More = More { dress: Some(&DRESS_ROWS_AND_COLUMNS_HOQ), hidden: false, brings: &[] };
static USER_ROW_BLOCK_HOQ: [UserRow; 24] = [
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRow", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowLabels", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowShape", value: UserValue::Formula("55 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "numRows", value: UserValue::Formula("6") },
    UserRow { name: "Strings", value: UserValue::Text("Rows:  ;Columns:") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "Row_13", value: UserValue::Formula("0") },
    UserRow { name: "hMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "hCols", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_ROW_BLOCK_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COMPLETE_HOQ,
    user: &USER_ROW_BLOCK_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_ROW_BLOCK_HOQ: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_COMPLETE_HOQ, locks: &[("LockGroup", 1.0), ("GlueType", 8.0)], obj_type: Some(8), ..Dress::NONE };
static MORE_ROW_BLOCK_HOQ: More = More { dress: Some(&DRESS_ROW_BLOCK_HOQ), hidden: false, brings: &[] };
static USER_COLUMN_BLOCK_HOQ: [UserRow; 24] = [
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRow", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowLabels", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowShape", value: UserValue::Formula("55 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "numRows", value: UserValue::Formula("6") },
    UserRow { name: "Strings", value: UserValue::Text("Rows:  ;Columns:") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "hMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "wRows", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_COLUMN_BLOCK_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 30.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COMPLETE_HOQ,
    user: &USER_COLUMN_BLOCK_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_COLUMN_BLOCK_HOQ: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_COMPLETE_HOQ, locks: &[("LockGroup", 1.0), ("GlueType", 8.0)], obj_type: Some(8), ..Dress::NONE };
static MORE_COLUMN_BLOCK_HOQ: More = More { dress: Some(&DRESS_COLUMN_BLOCK_HOQ), hidden: false, brings: &[] };
static ACTIONS_ROW_LABELS_HOQ: [ActionRow; 5] = [
    ActionRow::new("MatrixSizeS", "").hidden(),
    ActionRow::new("MatrixSizeM", "").checked().hidden(),
    ActionRow::new("MatrixSizeL", "").hidden(),
    ActionRow::new("AR", "Add Row").does(Behaviour::Step { cell: Local::User("numRows"), by: 1, low: 1, high: Bound::Fixed(MAX_CELLS), wrap: false }),
    ActionRow::new("SR", "Subtract Row").does(Behaviour::Step {
        cell: Local::User("numRows"),
        by: -1,
        low: 1,
        high: Bound::Fixed(MAX_CELLS),
        wrap: false,
    }),
];
static USER_ROW_LABELS_HOQ: [UserRow; 14] = [
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "hRow", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "rowMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "numRows", value: UserValue::Formula("6") },
    UserRow { name: "Strings", value: UserValue::Text("Rows:") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "hCols", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_ROW_LABELS_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 30.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_ROW_LABELS_HOQ,
    user: &USER_ROW_LABELS_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_ROW_LABELS_HOQ: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_COMPLETE_HOQ, locks: &[("LockGroup", 1.0), ("GlueType", 8.0)], obj_type: Some(8), ..Dress::NONE };
static MORE_ROW_LABELS_HOQ: More = More { dress: Some(&DRESS_ROW_LABELS_HOQ), hidden: false, brings: &[] };
static ACTIONS_COLUMN_LABELS_HOQ: [ActionRow; 5] = [
    ActionRow::new("MatrixSizeS", "").hidden(),
    ActionRow::new("MatrixSizeM", "").checked().hidden(),
    ActionRow::new("MatrixSizeL", "").hidden(),
    ActionRow::new("AC", "Add Column").does(Behaviour::Step {
        cell: Local::User("numCols"),
        by: 1,
        low: 1,
        high: Bound::Fixed(MAX_CELLS),
        wrap: false,
    }),
    ActionRow::new("SC", "Subtract Column").does(Behaviour::Step {
        cell: Local::User("numCols"),
        by: -1,
        low: 1,
        high: Bound::Fixed(MAX_CELLS),
        wrap: false,
    }),
];
static USER_COLUMN_LABELS_HOQ: [UserRow; 16] = [
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "angSkew", value: UserValue::Formula("90 deg") },
    UserRow { name: "skewLimit", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "Strings", value: UserValue::Text("Columns:") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_COLUMN_LABELS_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 25.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COLUMN_LABELS_HOQ,
    user: &USER_COLUMN_LABELS_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_COLUMN_LABELS_HOQ: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_COMPLETE_HOQ, locks: &[("LockGroup", 1.0), ("GlueType", 8.0)], obj_type: Some(8), ..Dress::NONE };
static MORE_COLUMN_LABELS_HOQ: More = More { dress: Some(&DRESS_COLUMN_LABELS_HOQ), hidden: false, brings: &[] };
static USER_COLUMNS_SLANTED_HOQ: [UserRow; 16] = [
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "angSkew", value: UserValue::Formula("78.6901 deg") },
    UserRow { name: "skewLimit", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "Strings", value: UserValue::Text("Columns:") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_COLUMNS_SLANTED_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 25.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COLUMN_LABELS_HOQ,
    user: &USER_COLUMNS_SLANTED_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_COLUMNS_SLANTED_HOQ: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_COMPLETE_HOQ, locks: &[("LockGroup", 1.0), ("GlueType", 8.0)], obj_type: Some(8), ..Dress::NONE };
static MORE_COLUMNS_SLANTED_HOQ: More = More { dress: Some(&DRESS_COLUMNS_SLANTED_HOQ), hidden: false, brings: &[] };
static USER_CORRELATION_MATRIX_HOQ: [UserRow; 23] = [
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRow", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRowLabels", value: UserValue::Formula("1 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "Row_5", value: UserValue::Formula("0") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "Row_8", value: UserValue::Formula("0") },
    UserRow { name: "Strings", value: UserValue::Text("Columns:") },
    UserRow { name: "Row_10", value: UserValue::Formula("0") },
    UserRow { name: "Row_11", value: UserValue::Formula("0") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "Row_13", value: UserValue::Formula("0") },
    UserRow { name: "hMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "Row_15", value: UserValue::Formula("0") },
    UserRow { name: "Row_16", value: UserValue::Formula("0") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_CORRELATION_MATRIX_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 15.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COLUMN_LABELS_HOQ,
    user: &USER_CORRELATION_MATRIX_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CORRELATION_MATRIX_HOQ: Dress = Dress {
    line_weight_pt: Some(0.24),
    data: &DATA_COMPLETE_HOQ,
    locks: &[("LockHeight", 1.0), ("LockGroup", 1.0), ("GlueType", 8.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_CORRELATION_MATRIX_HOQ: More = More { dress: Some(&DRESS_CORRELATION_MATRIX_HOQ), hidden: false, brings: &[] };
static USER_ROW_HOQ: [UserRow; 19] = [
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "wColShape", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wTxtShape", value: UserValue::Formula("0 mm") },
    UserRow { name: "wRowLabel", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hTxt", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRow", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "Strings", value: UserValue::Text("Columns:") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_ROW_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 5.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COLUMN_LABELS_HOQ,
    user: &USER_ROW_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_ROW_HOQ: Dress = Dress {
    line_weight_pt: Some(0.24),
    data: &DATA_COMPLETE_HOQ,
    locks: &[("LockHeight", 1.0), ("LockGroup", 1.0), ("GlueType", 8.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_ROW_HOQ: More = More { dress: Some(&DRESS_ROW_HOQ), hidden: false, brings: &[] };
static ACTIONS_COLUMN_HOQ: [ActionRow; 5] = [
    ActionRow::new("MatrixSizeS", "").hidden(),
    ActionRow::new("MatrixSizeM", "").checked().hidden(),
    ActionRow::new("MatrixSizeL", "").hidden(),
    ActionRow::new("AR", "Add Row").does(Behaviour::Step { cell: Local::User("numCols"), by: 1, low: 1, high: Bound::Fixed(MAX_CELLS), wrap: false }),
    ActionRow::new("SR", "Subtract Row").does(Behaviour::Step {
        cell: Local::User("numCols"),
        by: -1,
        low: 1,
        high: Bound::Fixed(MAX_CELLS),
        wrap: false,
    }),
];
static USER_COLUMN_HOQ: [UserRow; 20] = [
    UserRow { name: "wCol", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "numCols", value: UserValue::Formula("6") },
    UserRow { name: "wColShape", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wTxtShape", value: UserValue::Formula("0 mm") },
    UserRow { name: "wRowLabel", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hTxt", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMin", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hRow", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wMax", value: UserValue::Formula("100 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "colPlus", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "colMinus", value: UserValue::Formula("25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "Strings", value: UserValue::Text("Rows:") },
    UserRow { name: "hRef", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wRef", value: UserValue::Formula("30 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_COLUMN_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 5.0)) },
    data: &DATA_COMPLETE_HOQ,
    actions: &ACTIONS_COLUMN_HOQ,
    user: &USER_COLUMN_HOQ,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_COLUMN_HOQ: Dress = Dress {
    line_weight_pt: Some(0.24),
    data: &DATA_COMPLETE_HOQ,
    locks: &[("LockHeight", 1.0), ("LockGroup", 1.0), ("GlueType", 8.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_COLUMN_HOQ: More = More { dress: Some(&DRESS_COLUMN_HOQ), hidden: false, brings: &[] };
static DATA_RATINGS_HOQ: [FieldDef; 3] = [
    FieldDef { row: "Type", label: "Type", kind: FieldKind::FixedList("Circle;Donut;Triangle"), value: "Triangle", prompt: "" },
    FieldDef {
        row: "MatrixSize",
        label: "Matrix size",
        kind: FieldKind::FixedList("Small matrix;Medium matrix;Large matrix"),
        value: "Medium matrix",
        prompt: "",
    },
    FieldDef { row: "ShowText", label: "Show value", kind: FieldKind::Boolean, value: "0", prompt: "" },
];
static ACTIONS_RATINGS_HOQ: [ActionRow; 7] = [
    ActionRow::new("Triangle", "Triangle").checked().does(Behaviour::Choose { cell: Local::Prop("Type"), value: Literal::Text("Triangle") }),
    ActionRow::new("Circle", "Circle").does(Behaviour::Choose { cell: Local::Prop("Type"), value: Literal::Text("Circle") }),
    ActionRow::new("Donut", "Donut").does(Behaviour::Choose { cell: Local::Prop("Type"), value: Literal::Text("Donut") }),
    ActionRow::new("ShowText", "Show value").does(Behaviour::Toggle { cell: Local::Prop("ShowText") }),
    ActionRow::new("MatrixSizeS", "").hidden(),
    ActionRow::new("MatrixSizeM", "").checked().hidden(),
    ActionRow::new("MatrixSizeL", "").hidden(),
];
static USER_RATINGS_HOQ: [UserRow; 14] = [
    UserRow { name: "shapeType", value: UserValue::Formula("2") },
    UserRow { name: "isCircle", value: UserValue::Formula("FALSE") },
    UserRow { name: "isDonut", value: UserValue::Formula("FALSE") },
    UserRow { name: "isTri", value: UserValue::Formula("TRUE") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "MatrixText", value: UserValue::Text("Small matrix") },
    UserRow { name: "textSize", value: UserValue::Formula("9 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "textSizes", value: UserValue::Text("5pt;9pt;11pt") },
    UserRow { name: "txtPinX", value: UserValue::Formula("3.5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "txtPinY", value: UserValue::Formula("1.75 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "txtVal", value: UserValue::Formula("1") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
];
pub(super) static CATALOG_RATINGS_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &DATA_RATINGS_HOQ,
    actions: &ACTIONS_RATINGS_HOQ,
    user: &USER_RATINGS_HOQ,
    points: Points::Observed(1),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_RATINGS_HOQ: Dress = Dress {
    line_weight_pt: Some(0.24),
    fill: Some("RGB(0,0,0)"),
    chars: &[CharRow { size_pt: 9.0, style: 0, color: None }],
    data: &DATA_RATINGS_HOQ,
    locks: &[("LockWidth", 1.0), ("LockHeight", 1.0), ("LockGroup", 1.0), ("HideText", 1.0), ("GlueType", 8.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_RATINGS_HOQ: More = More { dress: Some(&DRESS_RATINGS_HOQ), hidden: false, brings: &[] };
static DATA_VALUE_HOQ: [FieldDef; 2] = [
    FieldDef {
        row: "Background",
        label: "Background",
        kind: FieldKind::FixedList("No background;Light background;Dark background"),
        value: "No background",
        prompt: "",
    },
    FieldDef {
        row: "MatrixSize",
        label: "Matrix size",
        kind: FieldKind::FixedList("Small matrix;Medium matrix;Large matrix"),
        value: "Medium matrix",
        prompt: "",
    },
];
static ACTIONS_VALUE_HOQ: [ActionRow; 6] = [
    ActionRow::new("BGNo", "No Background")
        .checked()
        .does(Behaviour::Choose { cell: Local::Prop("Background"), value: Literal::Text("No background") }),
    ActionRow::new("BGLt", "Light Background").does(Behaviour::Choose { cell: Local::Prop("Background"), value: Literal::Text("Light background") }),
    ActionRow::new("BGDk", "Dark Background").does(Behaviour::Choose { cell: Local::Prop("Background"), value: Literal::Text("Dark background") }),
    ActionRow::new("MatrixSizeS", "").hidden(),
    ActionRow::new("MatrixSizeM", "").checked().hidden(),
    ActionRow::new("MatrixSizeL", "").hidden(),
];
static USER_VALUE_HOQ: [UserRow; 10] = [
    UserRow { name: "hideBackground", value: UserValue::Formula("TRUE") },
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "BackColor", value: UserValue::Formula("0") },
    UserRow { name: "BackgroundIndex", value: UserValue::Formula("0") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "MatrixText", value: UserValue::Text("Small matrix") },
    UserRow { name: "textSize", value: UserValue::Formula("10 pt*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "textSizes", value: UserValue::Text("5.5pt;10pt;12pt") },
];
pub(super) static CATALOG_VALUE_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &DATA_VALUE_HOQ,
    actions: &ACTIONS_VALUE_HOQ,
    user: &USER_VALUE_HOQ,
    points: Points::Observed(1),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_VALUE_HOQ: Dress = Dress {
    line_weight_pt: Some(0.24),
    fill: Some(
        "IF(STRSAME(Prop.Background,\"Dark background\"),RGB(96,96,96),IF(STRSAME(Prop.Background,\"Light background\"),RGB(216,216,216),RGB(255,255,255)))",
    ),
    text: TextSpec::Plain("1"),
    chars: &[CharRow { size_pt: 10.0, style: 0, color: None }],
    data: &DATA_VALUE_HOQ,
    locks: &[("LockWidth", 1.0), ("LockHeight", 1.0), ("LockGroup", 1.0), ("GlueType", 8.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_VALUE_HOQ: More = More { dress: Some(&DRESS_VALUE_HOQ), hidden: false, brings: &[] };
static DATA_CORRELATIONS_HOQ: [FieldDef; 2] = [
    FieldDef {
        row: "Type",
        label: "Type",
        kind: FieldKind::FixedList("Strong positive;Positive;Negative;Strong negative"),
        value: "Positive",
        prompt: "",
    },
    FieldDef {
        row: "MatrixSize",
        label: "Matrix size",
        kind: FieldKind::FixedList("Small matrix;Medium matrix;Large matrix"),
        value: "Medium matrix",
        prompt: "",
    },
];
static ACTIONS_CORRELATIONS_HOQ: [ActionRow; 7] = [
    ActionRow::new("SP", "Strong Positive").does(Behaviour::Choose { cell: Local::Prop("Type"), value: Literal::Text("Strong positive") }),
    ActionRow::new("P", "Positive").checked().does(Behaviour::Choose { cell: Local::Prop("Type"), value: Literal::Text("Positive") }),
    ActionRow::new("MatrixSizeS", "").hidden(),
    ActionRow::new("MatrixSizeM", "").checked().hidden(),
    ActionRow::new("MatrixSizeL", "").hidden(),
    ActionRow::new("N", "Negative").does(Behaviour::Choose { cell: Local::Prop("Type"), value: Literal::Text("Negative") }),
    ActionRow::new("SN", "Strong Negative").does(Behaviour::Choose { cell: Local::Prop("Type"), value: Literal::Text("Strong negative") }),
];
static USER_CORRELATIONS_HOQ: [UserRow; 10] = [
    UserRow { name: "shapeType", value: UserValue::Formula("1") },
    UserRow { name: "noPlus", value: UserValue::Formula("FALSE") },
    UserRow { name: "noMinus", value: UserValue::Formula("TRUE") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "MatrixSize", value: UserValue::Formula("1") },
    UserRow { name: "MatrixSizeS", value: UserValue::Text("2.5mm;5mm;10mm") },
    UserRow { name: "cellSize", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "MatrixSText", value: UserValue::Text("Small matrix") },
    UserRow { name: "noCircle", value: UserValue::Formula("TRUE") },
    UserRow { name: "noShadowForegnd", value: UserValue::Formula("FALSE") },
];
pub(super) static CATALOG_CORRELATIONS_HOQ: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &DATA_CORRELATIONS_HOQ,
    actions: &ACTIONS_CORRELATIONS_HOQ,
    user: &USER_CORRELATIONS_HOQ,
    points: Points::Observed(1),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CORRELATIONS_HOQ: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 12.0, style: 0, color: None }],
    data: &DATA_CORRELATIONS_HOQ,
    locks: &[("LockWidth", 1.0), ("LockHeight", 1.0), ("LockGroup", 1.0), ("LockTextEdit", 1.0), ("GlueType", 8.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_CORRELATIONS_HOQ: More = More { dress: Some(&DRESS_CORRELATIONS_HOQ), hidden: false, brings: &[] };
pub(super) static CATALOG_OPERATION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_OPERATION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_OPERATION_TQM: More = More { dress: Some(&DRESS_OPERATION_TQM), hidden: false, brings: &[] };
static POINTS_OPERATION_TQM: [Point; 8] = [
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(0.8536), fh(0.8536), 1.0, 0.0),
    pc(fw(0.8536), fh(0.1464), 1.0, 0.0),
    pc(fw(0.1464), fh(0.8536), 0.0, 1.0),
    pc(fw(0.1464), fh(0.1464), -1.0, 0.0),
];
pub(super) static CATALOG_OPERATION_INSPECTION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_OPERATION_INSPECTION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_OPERATION_INSPECTION_TQM: More = More { dress: Some(&DRESS_OPERATION_INSPECTION_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_INSPECTION_MEASUREMENT_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_INSPECTION_MEASUREMENT_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_INSPECTION_MEASUREMENT_TQM: More = More { dress: Some(&DRESS_INSPECTION_MEASUREMENT_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_TRANSPORTATION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_TRANSPORTATION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_TRANSPORTATION_TQM: More = More { dress: Some(&DRESS_TRANSPORTATION_TQM), hidden: false, brings: &[] };
static POINTS_TRANSPORTATION_TQM: [Point; 4] =
    [pc(fw(0.5), fh(0.75), 0.0, 1.0), pc(fw(0.5), fh(0.25), 0.0, -1.0), pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0)];
pub(super) static CATALOG_STORAGE_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_STORAGE_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_STORAGE_TQM: More = More { dress: Some(&DRESS_STORAGE_TQM), hidden: false, brings: &[] };
static POINTS_STORAGE_TQM: [Point; 4] =
    [pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.75), fh(0.5), 1.0, 0.0), pc(fw(0.25), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0)];
pub(super) static CATALOG_INBOUND_GOODS_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_INBOUND_GOODS_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_INBOUND_GOODS_TQM: More = More { dress: Some(&DRESS_INBOUND_GOODS_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_DELAY_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DELAY_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DELAY_TQM: More = More { dress: Some(&DRESS_DELAY_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_ISSUE_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_ISSUE_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_ISSUE_TQM: More = More { dress: Some(&DRESS_ISSUE_TQM), hidden: false, brings: &[] };
static USER_CONNECTED_ISSUES_TQM: [UserRow; 2] =
    [UserRow { name: "AntiScale", value: UserValue::Formula("1") }, UserRow { name: "Scale", value: UserValue::Formula("1") }];
pub(super) static CATALOG_CONNECTED_ISSUES_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CONNECTED_ISSUES_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_CONNECTED_ISSUES_TQM: More = More { dress: Some(&DRESS_CONNECTED_ISSUES_TQM), hidden: false, brings: &[] };
static POINTS_CONNECTED_ISSUES_TQM: [Point; 8] = [
    pc(fw(0.1), fh(0.1), -1.0, 0.0),
    pc(fw(0.9), fh(0.1), 1.0, 0.0),
    pc(fw(0.9), fh(0.9), 1.0, 0.0),
    pc(fw(0.1), fh(0.9), 0.0, 1.0),
    pc(fw(0.5), fh(0.3), 0.0, -1.0),
    pc(fw(0.7), fh(0.5), 1.0, 0.0),
    pc(fw(0.5), fh(0.7), 0.0, 1.0),
    pc(fw(0.3), fh(0.5), -1.0, 0.0),
];
pub(super) static CATALOG_PROCEDURE_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PROCEDURE_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_PROCEDURE_TQM: More = More { dress: Some(&DRESS_PROCEDURE_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_ORGANIZATION_FUNCTION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_ORGANIZATION_FUNCTION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_ORGANIZATION_FUNCTION_TQM: More = More { dress: Some(&DRESS_ORGANIZATION_FUNCTION_TQM), hidden: false, brings: &[] };
static POINTS_ORGANIZATION_FUNCTION_TQM: [Point; 4] =
    [pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.0), fh(0.5), -1.0, 0.0)];
pub(super) static CATALOG_2_PART_FUNCTION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_2_PART_FUNCTION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_2_PART_FUNCTION_TQM: More = More { dress: Some(&DRESS_2_PART_FUNCTION_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_EXTERNAL_ORGANIZATION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_EXTERNAL_ORGANIZATION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_EXTERNAL_ORGANIZATION_TQM: More = More { dress: Some(&DRESS_EXTERNAL_ORGANIZATION_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_EXTERNAL_PROCESS_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_EXTERNAL_PROCESS_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_EXTERNAL_PROCESS_TQM: More = More { dress: Some(&DRESS_EXTERNAL_PROCESS_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_METRIC_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_METRIC_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_METRIC_TQM: More = More { dress: Some(&DRESS_METRIC_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_2_PART_METRIC_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_2_PART_METRIC_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_2_PART_METRIC_TQM: More = More { dress: Some(&DRESS_2_PART_METRIC_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_DECISION_1_TQM_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DECISION_1_TQM_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DECISION_1_TQM_TQM: More = More { dress: Some(&DRESS_DECISION_1_TQM_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_DECISION_2_TQM_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DECISION_2_TQM_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_DECISION_2_TQM_TQM: More = More { dress: Some(&DRESS_DECISION_2_TQM_TQM), hidden: false, brings: &[] };
static ACTIONS_MULTI_IN_OUT_DECISION_TQM: [ActionRow; 2] = [
    ActionRow::new("Row_1", "Multi-Input on right").does(Behaviour::Toggle { cell: Local::User("InputRight") }),
    ActionRow::new("Row_2", "%Properties").runs("DOCMD(1312)"),
];
static USER_MULTI_IN_OUT_DECISION_TQM: [UserRow; 1] = [UserRow { name: "InputRight", value: UserValue::Formula("FALSE") }];
pub(super) static CATALOG_MULTI_IN_OUT_DECISION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_MULTI_IN_OUT_DECISION_TQM,
    user: &USER_MULTI_IN_OUT_DECISION_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MULTI_IN_OUT_DECISION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_MULTI_IN_OUT_DECISION_TQM: More = More { dress: Some(&DRESS_MULTI_IN_OUT_DECISION_TQM), hidden: false, brings: &[] };
static POINTS_MULTI_IN_OUT_DECISION_TQM: [Point; 8] = [
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.0), fh(0.25), -1.0, 0.0),
    pc(fw(0.0), fh(0.0), -1.0, 0.0),
    pc(fw(0.0), fh(0.75), -1.0, 0.0),
    pc(fw(0.0), fh(1.0), -1.0, 0.0),
];
pub(super) static CATALOG_SYSTEM_DATABASE_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SYSTEM_DATABASE_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_SYSTEM_DATABASE_TQM: More = More { dress: Some(&DRESS_SYSTEM_DATABASE_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_SYSTEM_SUPPORT_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SYSTEM_SUPPORT_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_SYSTEM_SUPPORT_TQM: More = More { dress: Some(&DRESS_SYSTEM_SUPPORT_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_SYSTEM_FUNCTION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SYSTEM_FUNCTION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_SYSTEM_FUNCTION_TQM: More = More { dress: Some(&DRESS_SYSTEM_FUNCTION_TQM), hidden: false, brings: &[] };
static POINTS_SYSTEM_FUNCTION_TQM: [Point; 8] = [
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(0.8307), fh(0.875), 0.0, 1.0),
    pc(fw(0.8307), fh(0.125), 0.0, -1.0),
    pc(fw(0.1693), fh(0.875), 0.0, 1.0),
    pc(fw(0.1693), fh(0.125), 0.0, -1.0),
];
static ACTIONS_FABRICATION_TQM: [ActionRow; 2] = [
    ActionRow::new("Row_1", "White Fill").does(Behaviour::Toggle { cell: Local::User("WhiteFill") }),
    ActionRow::new("Row_2", "%Properties").runs("DOCMD(1312)"),
];
static USER_FABRICATION_TQM: [UserRow; 1] = [UserRow { name: "WhiteFill", value: UserValue::Formula("FALSE") }];
pub(super) static CATALOG_FABRICATION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_FABRICATION_TQM,
    user: &USER_FABRICATION_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_FABRICATION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    fill: Some("IF(User.WhiteFill,RGB(255,255,255),RGB(0,0,0))"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_FABRICATION_TQM: More = More { dress: Some(&DRESS_FABRICATION_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_MOVE_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_FABRICATION_TQM,
    user: &USER_FABRICATION_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_MOVE_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    fill: Some("IF(User.WhiteFill,RGB(255,255,255),RGB(0,0,0))"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_MOVE_TQM: More = More { dress: Some(&DRESS_MOVE_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_STORE_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_FABRICATION_TQM,
    user: &USER_FABRICATION_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_STORE_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    fill: Some("IF(User.WhiteFill,RGB(255,255,255),RGB(0,0,0))"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_STORE_TQM: More = More { dress: Some(&DRESS_STORE_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_INSPECTION_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.0, 5.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_FABRICATION_TQM,
    user: &USER_FABRICATION_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_INSPECTION_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    fill: Some("IF(User.WhiteFill,RGB(255,255,255),RGB(0,0,0))"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_INSPECTION_TQM: More = More { dress: Some(&DRESS_INSPECTION_TQM), hidden: false, brings: &[] };
static ACTIONS_SELECTABLE_PROCESS_TQM: [ActionRow; 6] = [
    ActionRow::new("Row_1", "All White").checked().disabled(),
    ActionRow::new("Row_2", "Color 'Fabrication' Black").disabled(),
    ActionRow::new("Row_3", "Color 'Move' Black").disabled(),
    ActionRow::new("Row_4", "Color 'Store' Black").disabled(),
    ActionRow::new("Row_5", "Color 'Inspection' Black").disabled(),
    ActionRow::new("Row_6", "%Properties").runs("DOCMD(1312)"),
];
pub(super) static CATALOG_SELECTABLE_PROCESS_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(65.0, 13.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_SELECTABLE_PROCESS_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(16),
    unknown: &[
        "what the menu item All White does",
        "what the menu item Color 'Fabrication' Black does",
        "what the menu item Color 'Move' Black does",
        "what the menu item Color 'Store' Black does",
        "what the menu item Color 'Inspection' Black does",
        "the size in the US file",
    ],
    ..Catalog::NONE
};
static DRESS_SELECTABLE_PROCESS_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_SELECTABLE_PROCESS_TQM: More = More { dress: Some(&DRESS_SELECTABLE_PROCESS_TQM), hidden: false, brings: &[] };
static POINTS_SELECTABLE_PROCESS_TQM: [Point; 16] = [
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.1), fh(1.0), 0.0, 1.0),
    pc(fw(0.1), fh(0.0), 0.0, -1.0),
    pc(fw(0.2), fh(0.5), -1.0, 0.0),
    pc(fw(0.3667), fh(1.0), 0.0, 1.0),
    pc(fw(0.3167), fh(0.5), -1.0, 0.0),
    pc(fw(0.4167), fh(0.5), -1.0, 0.0),
    pc(fw(0.3667), fh(0.0), 0.0, -1.0),
    pc(fw(0.6333), fh(0.0), 0.0, -1.0),
    pc(fw(0.6833), fh(0.5), 1.0, 0.0),
    pc(fw(0.5833), fh(0.5), 1.0, 0.0),
    pc(fw(0.6333), fh(1.0), 0.0, 1.0),
    pc(fw(0.9), fh(0.0), 0.0, -1.0),
    pc(fw(0.9), fh(1.0), 0.0, 1.0),
    pc(fw(0.8), fh(0.5), 1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
];
pub(super) static CATALOG_WORK_FLOW_LOOP_1_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_WORK_FLOW_LOOP_1_TQM: Dress = Dress {
    line_weight_pt: Some(0.75),
    text: TextSpec::Plain("Text"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_WORK_FLOW_LOOP_1_TQM: More = More { dress: Some(&DRESS_WORK_FLOW_LOOP_1_TQM), hidden: false, brings: &[] };
static POINTS_WORK_FLOW_LOOP_1_TQM: [Point; 8] = [
    pc(fw(0.1667), fh(0.125), 0.0, -1.0),
    pc(fw(0.8333), fh(0.125), 0.0, -1.0),
    pc(fw(0.8333), fh(0.875), 0.0, 1.0),
    pc(fw(0.1667), fh(0.875), 0.0, 1.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
];
pub(super) static CATALOG_WORK_FLOW_LOOP_2_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_WORK_FLOW_LOOP_2_TQM: Dress = Dress {
    line_weight_pt: Some(0.75),
    text: TextSpec::Plain("Text"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_WORK_FLOW_LOOP_2_TQM: More = More { dress: Some(&DRESS_WORK_FLOW_LOOP_2_TQM), hidden: false, brings: &[] };
static POINTS_WORK_FLOW_LOOP_2_TQM: [Point; 8] = [
    pc(fw(0.1467), fh(0.145), 0.0, -1.0),
    pc(fw(0.8531), fh(0.1445), 0.0, -1.0),
    pc(fw(0.8536), fh(0.8528), 1.0, 0.0),
    pc(fw(0.1455), fh(0.8516), -1.0, 0.0),
    pc(fw(0.4999), fh(0.0002), 0.0, -1.0),
    pc(fw(0.9998), fh(0.5001), 1.0, 0.0),
    pc(fw(0.4999), fh(1.0), 0.0, 1.0),
    pc(fw(0.0), fh(0.5001), -1.0, 0.0),
];
pub(super) static CATALOG_FEEDBACK_ARROW_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_FEEDBACK_ARROW_TQM: Dress = Dress {
    line_weight_pt: Some(0.72),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_FEEDBACK_ARROW_TQM: More = More { dress: Some(&DRESS_FEEDBACK_ARROW_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_CONNECTOR_TQM_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(8),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CONNECTOR_TQM_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_CONNECTOR_TQM_TQM: More = More { dress: Some(&DRESS_CONNECTOR_TQM_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_OFF_PAGE_REFERENCE_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_OFF_PAGE_REFERENCE_AUD,
    user: &USER_OFF_PAGE_REFERENCE_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "the dialog a drop opens: DiaCraft has none yet"],
    ..Catalog::NONE
};
static DRESS_OFF_PAGE_REFERENCE_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_OFF_PAGE_REFERENCE_TQM: More = More { dress: Some(&DRESS_OFF_PAGE_REFERENCE_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_X_FUNCTION_VERT_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(150.0, 130.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_X_FUNCTION_VERT_TQM: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], obj_type: Some(8), ..Dress::NONE };
static MORE_X_FUNCTION_VERT_TQM: More = More { dress: Some(&DRESS_X_FUNCTION_VERT_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_X_FUNCTION_HORIZ_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(150.0, 130.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_X_FUNCTION_HORIZ_TQM: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], obj_type: Some(8), ..Dress::NONE };
static MORE_X_FUNCTION_HORIZ_TQM: More = More { dress: Some(&DRESS_X_FUNCTION_HORIZ_TQM), hidden: false, brings: &[] };
static USER_FORCE_FIELD_ANALYSIS_TQM: [UserRow; 1] = [UserRow { name: "ScaleFactor", value: UserValue::Formula("1") }];
pub(super) static CATALOG_FORCE_FIELD_ANALYSIS_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(140.0, 180.0)) },
    user: &USER_FORCE_FIELD_ANALYSIS_TQM,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_FORCE_FIELD_ANALYSIS_TQM: Dress = Dress {
    line_weight_pt: Some(0.24),
    text: TextSpec::Plain("Title"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_FORCE_FIELD_ANALYSIS_TQM: More = More { dress: Some(&DRESS_FORCE_FIELD_ANALYSIS_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_EFFECT_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(125.0, 0.0)) },
    user: &USER_EFFECT_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_EFFECT_TQM: Dress =
    Dress { chars: &[CharRow { size_pt: 12.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_EFFECT_TQM: More = More { dress: Some(&DRESS_EFFECT_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_CATEGORY_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.311, 0.0)) },
    user: &USER_EFFECT_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CATEGORY_TQM: Dress =
    Dress { chars: &[CharRow { size_pt: 12.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_CATEGORY_TQM: More = More { dress: Some(&DRESS_CATEGORY_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_CAUSE_1_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.806, 0.0)) },
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CAUSE_1_TQM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_CAUSE_1_TQM: More = More { dress: Some(&DRESS_CAUSE_1_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_CAUSE_2_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.806, 0.0)) },
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CAUSE_2_TQM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_CAUSE_2_TQM: More = More { dress: Some(&DRESS_CAUSE_2_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_CAUSE_3_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.806, 0.0)) },
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CAUSE_3_TQM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockRotate", 1.0)], ..Dress::NONE };
static MORE_CAUSE_3_TQM: More = More { dress: Some(&DRESS_CAUSE_3_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_FISH_FRAME_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(250.0, 180.0)) },
    layers: &["Flowchart"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_FISH_FRAME_TQM: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("GlueType", 8.0)], ..Dress::NONE };
static MORE_FISH_FRAME_TQM: More = More { dress: Some(&DRESS_FISH_FRAME_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_DYNAMIC_CONNECTOR_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.426, 0.0)) },
    layers: &["Connector"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DYNAMIC_CONNECTOR_TQM: Dress = Dress {
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockHeight", 1.0), ("GlueType", 2.0)],
    obj_type: Some(2),
    ..Dress::NONE
};
static MORE_DYNAMIC_CONNECTOR_TQM: More = More { dress: Some(&DRESS_DYNAMIC_CONNECTOR_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_LINE_CONNECTOR_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    layers: &["Connector"],
    points: Points::Observed(1),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_LINE_CONNECTOR_TQM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("GlueType", 3.0)], ..Dress::NONE };
static MORE_LINE_CONNECTOR_TQM: More = More { dress: Some(&DRESS_LINE_CONNECTOR_TQM), hidden: false, brings: &[] };
static POINTS_LINE_CONNECTOR_TQM: [Point; 1] = [pc(fw(0.4999736), crate::stencil::fk(0.0), 0.0, 0.0)];
pub(super) static CATALOG_LINE_CURVE_CONNECTOR_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.355, 0.0)) },
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Connector"],
    points: Points::Observed(1),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_LINE_CURVE_CONNECTOR_TQM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0)], ..Dress::NONE };
static MORE_LINE_CURVE_CONNECTOR_TQM: More = More { dress: Some(&DRESS_LINE_CURVE_CONNECTOR_TQM), hidden: false, brings: &[] };
static POINTS_LINE_CURVE_CONNECTOR_TQM: [Point; 1] = [pc(fw(0.500025456), crate::stencil::fk(0.0), 0.0, 0.0)];
pub(super) static CATALOG_RESULT_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.828, 20.828)) },
    layers: &["Connector"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_RESULT_TQM: Dress = Dress {
    text: TextSpec::Plain("Yes"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockHeight", 1.0), ("LockRotate", 1.0), ("GlueType", 2.0)],
    obj_type: Some(2),
    ..Dress::NONE
};
static MORE_RESULT_TQM: More = More { dress: Some(&DRESS_RESULT_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_NO_RESULT_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.499, 5.00126)) },
    layers: &["Connector"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_NO_RESULT_TQM: Dress = Dress {
    text: TextSpec::Plain("No"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockHeight", 1.0), ("LockRotate", 1.0), ("GlueType", 2.0)],
    obj_type: Some(2),
    ..Dress::NONE
};
static MORE_NO_RESULT_TQM: More = More { dress: Some(&DRESS_NO_RESULT_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_BRANCH_RETURN_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 9.99998)) },
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Connector"],
    points: Points::Observed(2),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_BRANCH_RETURN_TQM: Dress = Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_BRANCH_RETURN_TQM: More = More { dress: Some(&DRESS_BRANCH_RETURN_TQM), hidden: false, brings: &[] };
static POINTS_BRANCH_RETURN_TQM: [Point; 2] =
    [pc(fw(0.0), crate::stencil::fk(0.1969), 0.0, 0.0), pc(fw(0.999998), crate::stencil::fk(0.1969), 0.0, 0.0)];
pub(super) static CATALOG_BRANCH_NO_RETURN_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 9.99998)) },
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Connector"],
    points: Points::Observed(2),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_BRANCH_NO_RETURN_TQM: Dress = Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_BRANCH_NO_RETURN_TQM: More = More { dress: Some(&DRESS_BRANCH_NO_RETURN_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_INTERRUPT_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 9.99998)) },
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Connector"],
    points: Points::Observed(2),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_INTERRUPT_TQM: Dress = Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_INTERRUPT_TQM: More = More { dress: Some(&DRESS_INTERRUPT_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_EXTERNAL_CONTROL_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 9.99998)) },
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Connector"],
    points: Points::Observed(2),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_EXTERNAL_CONTROL_TQM: Dress = Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_EXTERNAL_CONTROL_TQM: More = More { dress: Some(&DRESS_EXTERNAL_CONTROL_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_REFINEMENT_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(50.0, 9.99998)) },
    user: &USER_CONNECTED_ISSUES_TQM,
    layers: &["Connector"],
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_REFINEMENT_TQM: Dress = Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_REFINEMENT_TQM: More = More { dress: Some(&DRESS_REFINEMENT_TQM), hidden: false, brings: &[] };
pub(super) static CATALOG_TEXT_BLOCK_8PT_TQM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(22.5, 7.5)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_TEXT_BLOCK_8PT_TQM: Dress = Dress {
    line_weight_pt: Some(0.75),
    line_pattern: Some(Flag::Off),
    fill_pattern: Some(0),
    text: TextSpec::Plain("Text Block"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    ..Dress::NONE
};
static MORE_TEXT_BLOCK_8PT_TQM: More = More { dress: Some(&DRESS_TEXT_BLOCK_8PT_TQM), hidden: false, brings: &[] };
static DATA_PROCESS_VSM: [FieldDef; 7] = [
    FieldDef { row: "CycleTime", label: "Cycle Time", kind: FieldKind::String, value: "0.0000", prompt: "" },
    FieldDef { row: "ChgTime", label: "Changeover Time", kind: FieldKind::String, value: "0.0000", prompt: "" },
    FieldDef { row: "Uptime", label: "Uptime %", kind: FieldKind::String, value: "0.0000", prompt: "" },
    FieldDef { row: "BatchSize", label: "Batch Size", kind: FieldKind::String, value: "0.0000", prompt: "" },
    FieldDef { row: "Cap", label: "Capacity", kind: FieldKind::String, value: "0.0000", prompt: "" },
    FieldDef { row: "ScrapRate", label: "Scrap Rate", kind: FieldKind::String, value: "0.0000", prompt: "" },
    FieldDef { row: "Variations", label: "Variations", kind: FieldKind::String, value: "0.0000", prompt: "" },
];
static ACTIONS_PROCESS_VSM: [ActionRow; 2] = [
    ActionRow::new("Row_1", "Hide Operator").does(Behaviour::Toggle { cell: Local::User("HideOperator") }),
    ActionRow::new("Row_2", "%Properties").runs("DOCMD(1312)"),
];
static USER_PROCESS_VSM: [UserRow; 6] = [
    UserRow { name: "iconHidden", value: UserValue::Formula("FALSE") },
    UserRow { name: "iconHeight", value: UserValue::Formula("0.125 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "iconMargin", value: UserValue::Formula("0.0625 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "minHeight", value: UserValue::Formula("0.6319 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "margBott", value: UserValue::Formula("0.1875 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "HideOperator", value: UserValue::Formula("FALSE") },
];
pub(super) static CATALOG_PROCESS_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 25.0)) },
    data: &DATA_PROCESS_VSM,
    actions: &ACTIONS_PROCESS_VSM,
    user: &USER_PROCESS_VSM,
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PROCESS_VSM: Dress = Dress {
    line_weight_pt: Some(0.72),
    chars: &[CharRow { size_pt: 12.0, style: 0, color: None }],
    data: &DATA_PROCESS_VSM,
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_PROCESS_VSM: More = More { dress: Some(&DRESS_PROCESS_VSM), hidden: false, brings: &[] };
static POINTS_PROCESS_VSM: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0)];
static USER_CUSTOMER_SUPPLIER_VSM: [UserRow; 2] = [
    UserRow { name: "peaks", value: UserValue::Formula("5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "minHeight", value: UserValue::Formula("11.4911 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_CUSTOMER_SUPPLIER_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(45.0, 30.0)) },
    user: &USER_CUSTOMER_SUPPLIER_VSM,
    points: Points::Observed(3),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_CUSTOMER_SUPPLIER_VSM: Dress = Dress {
    line_weight_pt: Some(0.72),
    chars: &[CharRow { size_pt: 12.0, style: 0, color: None }],
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_CUSTOMER_SUPPLIER_VSM: More = More { dress: Some(&DRESS_CUSTOMER_SUPPLIER_VSM), hidden: false, brings: &[] };
static POINTS_CUSTOMER_SUPPLIER_VSM: [Point; 3] = [pc(fw(0.0), fh(0.4), -1.0, 0.0), pc(fw(1.0), fh(0.4), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0)];
static USER_PRODUCTION_CONTROL_VSM: [UserRow; 4] = [
    UserRow { name: "iconHidden", value: UserValue::Formula("FALSE") },
    UserRow { name: "iconHeight", value: UserValue::Formula("1 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "iconMargin", value: UserValue::Formula("3 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "minHeight", value: UserValue::Formula("11.2889 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_PRODUCTION_CONTROL_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(45.0, 25.0)) },
    user: &USER_PRODUCTION_CONTROL_VSM,
    points: Points::Observed(6),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PRODUCTION_CONTROL_VSM: Dress = Dress {
    line_weight_pt: Some(0.75),
    chars: &[CharRow { size_pt: 12.0, style: 0, color: None }],
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_PRODUCTION_CONTROL_VSM: More = More { dress: Some(&DRESS_PRODUCTION_CONTROL_VSM), hidden: false, brings: &[] };
static POINTS_PRODUCTION_CONTROL_VSM: [Point; 6] = [
    pc(fw(0.0), fh(0.48), -1.0, 0.0),
    pc(fw(1.0), fh(0.48), 1.0, 0.0),
    pc(fw(0.8), fh(0.0), 0.0, -1.0),
    pc(fw(0.6), fh(0.0), 0.0, -1.0),
    pc(fw(0.4), fh(0.0), 0.0, -1.0),
    pc(fw(0.2), fh(0.0), 0.0, -1.0),
];
pub(super) static CATALOG_DATA_TABLE_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 25.0)) },
    user: &USER_DIVIDED_PROCESS_AUD,
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_DATA_TABLE_VSM: Dress = Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_DATA_TABLE_VSM: More = More { dress: Some(&DRESS_DATA_TABLE_VSM), hidden: false, brings: &[] };
pub(super) static CATALOG_VSM_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 3.175)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_VSM_VSM: Dress =
    Dress { line_weight_pt: Some(0.75), chars: &[CharRow { size_pt: 12.0, style: 0, color: None }], obj_type: Some(8), ..Dress::NONE };
static MORE_VSM_VSM: More = More { dress: Some(&DRESS_VSM_VSM), hidden: false, brings: &[] };
static USER_INVENTORY_VSM: [UserRow; 1] = [UserRow { name: "hasText", value: UserValue::Formula("FALSE") }];
pub(super) static CATALOG_INVENTORY_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 12.5)) },
    user: &USER_INVENTORY_VSM,
    points: Points::Observed(7),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_INVENTORY_VSM: Dress = Dress {
    line_weight_pt: Some(0.75),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0), ("LockGroup", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_INVENTORY_VSM: More = More { dress: Some(&DRESS_INVENTORY_VSM), hidden: false, brings: &[] };
static POINTS_INVENTORY_VSM: [Point; 7] = [
    pc(fw(0.5), fh(0.5), -1.0, 0.0),
    pc(fw(0.0), fh(0.0), -1.0, 0.0),
    pc(fw(0.25), fh(0.5), -1.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.75), fh(0.5), 1.0, 0.0),
    pc(fw(1.0), fh(0.0), 1.0, 0.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
];
pub(super) static CATALOG_PUSH_ARROW_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 0.0)) },
    points: Points::Observed(1),
    unknown: &["the size in the US file", "the striped line pattern: DiaCraft draws the stripes as the figure's own strokes"],
    ..Catalog::NONE
};
static DRESS_PUSH_ARROW_VSM: Dress = Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("GlueType", 3.0)], ..Dress::NONE };
static MORE_PUSH_ARROW_VSM: More = More { dress: Some(&DRESS_PUSH_ARROW_VSM), hidden: false, brings: &[] };
static POINTS_PUSH_ARROW_VSM: [Point; 1] = [pc(fw(0.499999), crate::stencil::fk(0.0), 0.0, 0.0)];
static USER_SHIPMENT_ARROW_VSM: [UserRow; 3] = [
    UserRow { name: "angHead", value: UserValue::Formula("45 deg") },
    UserRow { name: "bodySize", value: UserValue::Formula("0.1667 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "headLength", value: UserValue::Formula("0.25 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_SHIPMENT_ARROW_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(40.0, 12.7)) },
    user: &USER_SHIPMENT_ARROW_VSM,
    points: Points::Observed(1),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SHIPMENT_ARROW_VSM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("GlueType", 3.0)], ..Dress::NONE };
static MORE_SHIPMENT_ARROW_VSM: More = More { dress: Some(&DRESS_SHIPMENT_ARROW_VSM), hidden: false, brings: &[] };
static POINTS_SHIPMENT_ARROW_VSM: [Point; 1] = [pc(fw(0.499999), crate::stencil::fk(0.25), 0.0, -1.0)];
pub(super) static CATALOG_SHIPMENT_TRUCK_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    user: &USER_INVENTORY_VSM,
    points: Points::Observed(1),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SHIPMENT_TRUCK_VSM: Dress = Dress {
    line_weight_pt: Some(0.75),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_SHIPMENT_TRUCK_VSM: More = More { dress: Some(&DRESS_SHIPMENT_TRUCK_VSM), hidden: false, brings: &[] };
pub(super) static CATALOG_SUPERMARKET_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 30.0)) },
    user: &USER_INVENTORY_VSM,
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SUPERMARKET_VSM: Dress = Dress { line_weight_pt: Some(1.2), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_SUPERMARKET_VSM: More = More { dress: Some(&DRESS_SUPERMARKET_VSM), hidden: false, brings: &[] };
pub(super) static CATALOG_SAFETY_BUFFER_STOCK_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 25.0)) },
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_SAFETY_BUFFER_STOCK_VSM: Dress =
    Dress { line_weight_pt: Some(1.2), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], obj_type: Some(8), ..Dress::NONE };
static MORE_SAFETY_BUFFER_STOCK_VSM: More = More { dress: Some(&DRESS_SAFETY_BUFFER_STOCK_VSM), hidden: false, brings: &[] };
static USER_FIFO_LANE_VSM: [UserRow; 2] =
    [UserRow { name: "txtWidth", value: UserValue::Formula("0 mm") }, UserRow { name: "hasText", value: UserValue::Formula("FALSE") }];
pub(super) static CATALOG_FIFO_LANE_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 5.00126)) },
    user: &USER_FIFO_LANE_VSM,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_FIFO_LANE_VSM: Dress = Dress {
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockGroup", 1.0), ("GlueType", 3.0)],
    obj_type: Some(12),
    ..Dress::NONE
};
static MORE_FIFO_LANE_VSM: More = More { dress: Some(&DRESS_FIFO_LANE_VSM), hidden: false, brings: &[] };
static ACTIONS_PULL_ARROW_1_VSM: [ActionRow; 2] =
    [ActionRow::new("Row_1", "Change Arrowhead...").does(Behaviour::Open(Dialog::LineEnds)), ActionRow::new("Row_2", "").hidden()];
pub(super) static CATALOG_PULL_ARROW_1_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    actions: &ACTIONS_PULL_ARROW_1_VSM,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PULL_ARROW_1_VSM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("GlueType", 3.0)], ..Dress::NONE };
static MORE_PULL_ARROW_1_VSM: More = More { dress: Some(&DRESS_PULL_ARROW_1_VSM), hidden: false, brings: &[] };
static ACTIONS_PULL_ARROW_2_VSM: [ActionRow; 4] = [
    ActionRow::new("Row_1", "Change Arrowhead...").does(Behaviour::Open(Dialog::LineEnds)),
    ActionRow::new("Row_2", "").hidden(),
    ActionRow::new("Row_3", "").hidden(),
    ActionRow::new("Row_4", "Move Text Forward").disabled(),
];
static USER_PULL_ARROW_2_VSM: [UserRow; 1] = [UserRow { name: "TextPos", value: UserValue::Formula("0") }];
pub(super) static CATALOG_PULL_ARROW_2_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.355, 0.0)) },
    actions: &ACTIONS_PULL_ARROW_2_VSM,
    user: &USER_PULL_ARROW_2_VSM,
    points: Points::Observed(0),
    unknown: &[
        "what the menu item Move Text Forward does",
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
    ],
    ..Catalog::NONE
};
static DRESS_PULL_ARROW_2_VSM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("GlueType", 3.0)], ..Dress::NONE };
static MORE_PULL_ARROW_2_VSM: More = More { dress: Some(&DRESS_PULL_ARROW_2_VSM), hidden: false, brings: &[] };
static ACTIONS_PULL_ARROW_3_VSM: [ActionRow; 4] = [
    ActionRow::new("Row_1", "Change Arrowhead...").does(Behaviour::Open(Dialog::LineEnds)),
    ActionRow::new("Row_2", "").hidden(),
    ActionRow::new("Row_3", "Move Text Backward").disabled(),
    ActionRow::new("Row_4", "Move Text Forward").disabled(),
];
static USER_PULL_ARROW_3_VSM: [UserRow; 3] = [
    UserRow { name: "TextPos", value: UserValue::Formula("1") },
    UserRow { name: "Scale", value: UserValue::Formula("1") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
];
pub(super) static CATALOG_PULL_ARROW_3_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 0.0)) },
    actions: &ACTIONS_PULL_ARROW_3_VSM,
    user: &USER_PULL_ARROW_3_VSM,
    points: Points::Observed(0),
    unknown: &[
        "what the menu item Move Text Backward does",
        "what the menu item Move Text Forward does",
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
    ],
    ..Catalog::NONE
};
static DRESS_PULL_ARROW_3_VSM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("GlueType", 3.0)], ..Dress::NONE };
static MORE_PULL_ARROW_3_VSM: More = More { dress: Some(&DRESS_PULL_ARROW_3_VSM), hidden: false, brings: &[] };
static USER_PULL_ARROW_4_VSM: [UserRow; 3] = [
    UserRow { name: "TextPos", value: UserValue::Formula("2") },
    UserRow { name: "Scale", value: UserValue::Formula("1") },
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
];
pub(super) static CATALOG_PULL_ARROW_4_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(17.678, 0.0)) },
    actions: &ACTIONS_PULL_ARROW_3_VSM,
    user: &USER_PULL_ARROW_4_VSM,
    points: Points::Observed(0),
    unknown: &[
        "what the menu item Move Text Backward does",
        "what the menu item Move Text Forward does",
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
    ],
    ..Catalog::NONE
};
static DRESS_PULL_ARROW_4_VSM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("GlueType", 3.0)], ..Dress::NONE };
static MORE_PULL_ARROW_4_VSM: More = More { dress: Some(&DRESS_PULL_ARROW_4_VSM), hidden: false, brings: &[] };
pub(super) static CATALOG_PHYSICAL_PULL_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PHYSICAL_PULL_VSM: Dress =
    Dress { line_weight_pt: Some(1.2), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockAspect", 1.0)], ..Dress::NONE };
static MORE_PHYSICAL_PULL_VSM: More = More { dress: Some(&DRESS_PHYSICAL_PULL_VSM), hidden: false, brings: &[] };
pub(super) static CATALOG_SEQUENCED_PULL_BALL_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(6.0, 6.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SEQUENCED_PULL_BALL_VSM: Dress = Dress {
    line_weight_pt: Some(0.75),
    fill: Some("RGB(0,0,0)"),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_SEQUENCED_PULL_BALL_VSM: More = More { dress: Some(&DRESS_SEQUENCED_PULL_BALL_VSM), hidden: false, brings: &[] };
pub(super) static CATALOG_LOAD_LEVELING_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 6.0)) },
    user: &USER_INVENTORY_VSM,
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_LOAD_LEVELING_VSM: Dress = Dress {
    line_weight_pt: Some(0.72),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_LOAD_LEVELING_VSM: More = More { dress: Some(&DRESS_LOAD_LEVELING_VSM), hidden: false, brings: &[] };
pub(super) static CATALOG_MANUAL_INFORMATION_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 0.0)) },
    actions: &ACTIONS_PULL_ARROW_1_VSM,
    points: Points::Observed(0),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_MANUAL_INFORMATION_VSM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("GlueType", 3.0)], ..Dress::NONE };
static MORE_MANUAL_INFORMATION_VSM: More = More { dress: Some(&DRESS_MANUAL_INFORMATION_VSM), hidden: false, brings: &[] };
static USER_ELECTRONIC_INFORMATION_VSM: [UserRow; 4] = [
    UserRow { name: "TextPos", value: UserValue::Formula("1") },
    UserRow { name: "zigzagFactor", value: UserValue::Formula("0.25") },
    UserRow { name: "dx", value: UserValue::Formula("1.5875 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "fx", value: UserValue::Formula("0") },
];
pub(super) static CATALOG_ELECTRONIC_INFORMATION_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 6.35)) },
    actions: &ACTIONS_PULL_ARROW_3_VSM,
    user: &USER_ELECTRONIC_INFORMATION_VSM,
    points: Points::Observed(0),
    unknown: &["what the menu item Move Text Backward does", "what the menu item Move Text Forward does", "the size in the US file"],
    ..Catalog::NONE
};
static DRESS_ELECTRONIC_INFORMATION_VSM: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("GlueType", 3.0)], ..Dress::NONE };
static MORE_ELECTRONIC_INFORMATION_VSM: More = More { dress: Some(&DRESS_ELECTRONIC_INFORMATION_VSM), hidden: false, brings: &[] };
static USER_PRODUCTION_KANBAN_VSM: [UserRow; 3] = [
    UserRow { name: "corner", value: UserValue::Formula("0.125 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "minWidth", value: UserValue::Formula("0.25 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "minHeight", value: UserValue::Formula("0.25 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_PRODUCTION_KANBAN_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    user: &USER_PRODUCTION_KANBAN_VSM,
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PRODUCTION_KANBAN_VSM: Dress =
    Dress { line_weight_pt: Some(0.75), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_PRODUCTION_KANBAN_VSM: More = More { dress: Some(&DRESS_PRODUCTION_KANBAN_VSM), hidden: false, brings: &[] };
pub(super) static CATALOG_WITHDRAWAL_KANBAN_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    user: &USER_PRODUCTION_KANBAN_VSM,
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_WITHDRAWAL_KANBAN_VSM: Dress =
    Dress { line_weight_pt: Some(0.75), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_WITHDRAWAL_KANBAN_VSM: More = More { dress: Some(&DRESS_WITHDRAWAL_KANBAN_VSM), hidden: false, brings: &[] };
static USER_BATCH_KANBAN_VSM: [UserRow; 4] = [
    UserRow { name: "corner", value: UserValue::Formula("3 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "minWidth", value: UserValue::Formula("6 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "minHeight", value: UserValue::Formula("6.2089 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "drop", value: UserValue::Formula("1 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_BATCH_KANBAN_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    user: &USER_BATCH_KANBAN_VSM,
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_BATCH_KANBAN_VSM: Dress = Dress { line_weight_pt: Some(0.75), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_BATCH_KANBAN_VSM: More = More { dress: Some(&DRESS_BATCH_KANBAN_VSM), hidden: false, brings: &[] };
static POINTS_BATCH_KANBAN_VSM: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(1.2), 0.0, 1.0), pc(fw(1.1), fh(0.5), 1.0, 0.0), pc(fw(0.5417), fh(0.0), 0.0, -1.0)];
pub(super) static CATALOG_BATCH_WITHDRAWAL_KANBAN_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 10.0)) },
    user: &USER_BATCH_KANBAN_VSM,
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_BATCH_WITHDRAWAL_KANBAN_VSM: Dress =
    Dress { line_weight_pt: Some(0.75), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_BATCH_WITHDRAWAL_KANBAN_VSM: More = More { dress: Some(&DRESS_BATCH_WITHDRAWAL_KANBAN_VSM), hidden: false, brings: &[] };
static POINTS_BATCH_WITHDRAWAL_KANBAN_VSM: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(1.2), 0.0, 1.0), pc(fw(1.1), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0)];
pub(super) static CATALOG_SIGNAL_KANBAN_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 12.5)) },
    user: &USER_INVENTORY_VSM,
    points: Points::Observed(6),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SIGNAL_KANBAN_VSM: Dress =
    Dress { line_weight_pt: Some(0.75), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockAspect", 1.0)], ..Dress::NONE };
static MORE_SIGNAL_KANBAN_VSM: More = More { dress: Some(&DRESS_SIGNAL_KANBAN_VSM), hidden: false, brings: &[] };
static POINTS_SIGNAL_KANBAN_VSM: [Point; 6] = [
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(0.25), fh(0.5), -1.0, 0.0),
    pc(fw(0.0), fh(1.0), -1.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(1.0), fh(1.0), 1.0, 0.0),
    pc(fw(0.75), fh(0.5), 1.0, 0.0),
];
pub(super) static CATALOG_KANBAN_POST_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 22.5)) },
    user: &USER_INVENTORY_VSM,
    points: Points::Observed(2),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_KANBAN_POST_VSM: Dress = Dress { line_weight_pt: Some(1.2), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], ..Dress::NONE };
static MORE_KANBAN_POST_VSM: More = More { dress: Some(&DRESS_KANBAN_POST_VSM), hidden: false, brings: &[] };
static USER_TIMELINE_SEGMENT_VSM: [UserRow; 6] = [
    UserRow { name: "xTxt1", value: UserValue::Formula("17.5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "xTxt2", value: UserValue::Formula("52.5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "hideTxt1", value: UserValue::Formula("FALSE") },
    UserRow { name: "hideTxt2", value: UserValue::Formula("FALSE") },
    UserRow { name: "wTxt1", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "wTxt2", value: UserValue::Formula("35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(super) static CATALOG_TIMELINE_SEGMENT_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(70.0, 20.0)) },
    user: &USER_TIMELINE_SEGMENT_VSM,
    points: Points::Observed(2),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_TIMELINE_SEGMENT_VSM: Dress = Dress {
    line_weight_pt: Some(0.0),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(8),
    ..Dress::NONE
};
static MORE_TIMELINE_SEGMENT_VSM: More = More { dress: Some(&DRESS_TIMELINE_SEGMENT_VSM), hidden: false, brings: &[] };
static POINTS_TIMELINE_SEGMENT_VSM: [Point; 2] = [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0)];
static USER_TIMELINE_TOTAL_VSM: [UserRow; 1] =
    [UserRow { name: "boxW", value: UserValue::Formula("31.75 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") }];
pub(super) static CATALOG_TIMELINE_TOTAL_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(65.0, 20.0)) },
    user: &USER_TIMELINE_TOTAL_VSM,
    points: Points::Observed(1),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_TIMELINE_TOTAL_VSM: Dress =
    Dress { line_weight_pt: Some(2.16), chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], obj_type: Some(8), ..Dress::NONE };
static MORE_TIMELINE_TOTAL_VSM: More = More { dress: Some(&DRESS_TIMELINE_TOTAL_VSM), hidden: false, brings: &[] };
static POINTS_TIMELINE_TOTAL_VSM: [Point; 1] = [pc(fw(0.0), fh(0.5), 0.0, -1.0)];
pub(super) static CATALOG_KAIZEN_BURST_VSM: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(45.0, 20.0)) },
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_KAIZEN_BURST_VSM: Dress =
    Dress { line_weight_pt: Some(0.24), chars: &[CharRow { size_pt: 12.0, style: 0, color: None }], ..Dress::NONE };
static MORE_KAIZEN_BURST_VSM: More = More { dress: Some(&DRESS_KAIZEN_BURST_VSM), hidden: false, brings: &[] };
pub(super) static CATALOG_ACCOUNTING_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_ACCOUNTING_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_ACCOUNTING_WFD: More = More { dress: Some(&DRESS_ACCOUNTING_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_ACCOUNTS_PAYABLE_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_ACCOUNTS_PAYABLE_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_ACCOUNTS_PAYABLE_WFD: More = More { dress: Some(&DRESS_ACCOUNTS_PAYABLE_WFD), hidden: false, brings: &[] };
static POINTS_ACCOUNTS_PAYABLE_WFD: [Point; 4] =
    [pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(1.0), 0.0, 1.0)];
pub(super) static CATALOG_ACCOUNTS_RECEIVABLE_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_ACCOUNTS_RECEIVABLE_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_ACCOUNTS_RECEIVABLE_WFD: More = More { dress: Some(&DRESS_ACCOUNTS_RECEIVABLE_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_BANK_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_BANK_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_BANK_WFD: More = More { dress: Some(&DRESS_BANK_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_FINANCE_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_FINANCE_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_FINANCE_WFD: More = More { dress: Some(&DRESS_FINANCE_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_PAYROLL_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PAYROLL_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_PAYROLL_WFD: More = More { dress: Some(&DRESS_PAYROLL_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_TREASURER_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_TREASURER_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_TREASURER_WFD: More = More { dress: Some(&DRESS_TREASURER_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_BOARD_OF_DIRECTORS_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(30.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_BOARD_OF_DIRECTORS_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_BOARD_OF_DIRECTORS_WFD: More = More { dress: Some(&DRESS_BOARD_OF_DIRECTORS_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_MANAGEMENT_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_MANAGEMENT_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_MANAGEMENT_WFD: More = More { dress: Some(&DRESS_MANAGEMENT_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_LEGAL_DEPARTMENT_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &[
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
        "the beam's tilt on the second handle is not drawn",
    ],
    ..Catalog::NONE
};
static DRESS_LEGAL_DEPARTMENT_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(8), ..Dress::NONE };
static MORE_LEGAL_DEPARTMENT_WFD: More = More { dress: Some(&DRESS_LEGAL_DEPARTMENT_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_QUALITY_ASSURANCE_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_QUALITY_ASSURANCE_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_QUALITY_ASSURANCE_WFD: More = More { dress: Some(&DRESS_QUALITY_ASSURANCE_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_RESEARCH_AND_DEVELOPMENT_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_RESEARCH_AND_DEVELOPMENT_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_RESEARCH_AND_DEVELOPMENT_WFD: More = More { dress: Some(&DRESS_RESEARCH_AND_DEVELOPMENT_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_MARKETING_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_MARKETING_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_MARKETING_WFD: More = More { dress: Some(&DRESS_MARKETING_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_SALES_PR_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SALES_PR_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_SALES_PR_WFD: More = More { dress: Some(&DRESS_SALES_PR_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_INTERNATIONAL_DIVISION_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_INTERNATIONAL_DIVISION_WFD: Dress = Dress {
    line_weight_pt: Some(0.24),
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0), ("LockGroup", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_INTERNATIONAL_DIVISION_WFD: More = More { dress: Some(&DRESS_INTERNATIONAL_DIVISION_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_INTERNATIONAL_MARKETING_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &[
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
        "the picture is International Division's globe; the megaphone in front of it is not drawn yet",
    ],
    ..Catalog::NONE
};
static DRESS_INTERNATIONAL_MARKETING_WFD: Dress = Dress {
    line_weight_pt: Some(0.24),
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0), ("LockGroup", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_INTERNATIONAL_MARKETING_WFD: More = More { dress: Some(&DRESS_INTERNATIONAL_MARKETING_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_INTERNATIONAL_SALES_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &[
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
        "the picture is International Division's globe; the price tag on it is not drawn yet",
    ],
    ..Catalog::NONE
};
static DRESS_INTERNATIONAL_SALES_WFD: Dress = Dress {
    line_weight_pt: Some(0.24),
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0), ("LockGroup", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_INTERNATIONAL_SALES_WFD: More = More { dress: Some(&DRESS_INTERNATIONAL_SALES_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_CUSTOMER_SERVICE_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_CUSTOMER_SERVICE_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_CUSTOMER_SERVICE_WFD: More = More { dress: Some(&DRESS_CUSTOMER_SERVICE_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_MANUFACTURING_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_MANUFACTURING_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_MANUFACTURING_WFD: More = More { dress: Some(&DRESS_MANUFACTURING_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_INVENTORY_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_INVENTORY_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_INVENTORY_WFD: More = More { dress: Some(&DRESS_INVENTORY_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_WAREHOUSE_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &[
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
        "the fork-lift's height on the second handle is not drawn",
    ],
    ..Catalog::NONE
};
static DRESS_WAREHOUSE_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_WAREHOUSE_WFD: More = More { dress: Some(&DRESS_WAREHOUSE_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_DISTRIBUTION_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &[
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
        "the picture is Shipping's lorry; the box with three arrows leaving it is not drawn yet",
    ],
    ..Catalog::NONE
};
static DRESS_DISTRIBUTION_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_DISTRIBUTION_WFD: More = More { dress: Some(&DRESS_DISTRIBUTION_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_SHIPPING_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SHIPPING_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_SHIPPING_WFD: More = More { dress: Some(&DRESS_SHIPPING_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_RECEIVING_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_RECEIVING_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_RECEIVING_WFD: More = More { dress: Some(&DRESS_RECEIVING_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_PACKAGING_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PACKAGING_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_PACKAGING_WFD: More = More { dress: Some(&DRESS_PACKAGING_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_PURCHASING_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    user: &USER_SECONDARY_CAUSE_1_CAE,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PURCHASING_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_PURCHASING_WFD: More = More { dress: Some(&DRESS_PURCHASING_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_SUPPLIERS_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_SUPPLIERS_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_SUPPLIERS_WFD: More = More { dress: Some(&DRESS_SUPPLIERS_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_MOTORPOOL_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_MOTORPOOL_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_MOTORPOOL_WFD: More = More { dress: Some(&DRESS_MOTORPOOL_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_COPY_CENTER_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 25.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_COPY_CENTER_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_COPY_CENTER_WFD: More = More { dress: Some(&DRESS_COPY_CENTER_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_MAILROOM_1_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_MAILROOM_1_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_MAILROOM_1_WFD: More = More { dress: Some(&DRESS_MAILROOM_1_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_MAILROOM_2_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_MAILROOM_2_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_MAILROOM_2_WFD: More = More { dress: Some(&DRESS_MAILROOM_2_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_PUBLICATIONS_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PUBLICATIONS_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_PUBLICATIONS_WFD: More = More { dress: Some(&DRESS_PUBLICATIONS_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_RECEPTION_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_RECEPTION_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_RECEPTION_WFD: More = More { dress: Some(&DRESS_RECEPTION_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_TELECOM_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(25.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_TELECOM_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_TELECOM_WFD: More = More { dress: Some(&DRESS_TELECOM_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_INFORMATION_SYSTEMS_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_INFORMATION_SYSTEMS_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_INFORMATION_SYSTEMS_WFD: More = More { dress: Some(&DRESS_INFORMATION_SYSTEMS_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_PERSON_1_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(7.5, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PERSON_1_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_PERSON_1_WFD: More = More { dress: Some(&DRESS_PERSON_1_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_PERSON_2_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PERSON_2_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_PERSON_2_WFD: More = More { dress: Some(&DRESS_PERSON_2_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_PERSONNEL_STAFF_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(15.0, 15.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_PERSONNEL_STAFF_WFD: Dress =
    Dress { line_weight_pt: Some(0.24), data: &DATA_TAGGED_PROCESS_AUD, locks: &[("LockGroup", 1.0)], obj_type: Some(9), ..Dress::NONE };
static MORE_PERSONNEL_STAFF_WFD: More = More { dress: Some(&DRESS_PERSONNEL_STAFF_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_DYNAMIC_CONNECTOR_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.426, 0.0)) },
    layers: &["Connector"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_DYNAMIC_CONNECTOR_WFD: Dress = Dress {
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockHeight", 1.0), ("LockGroup", 1.0), ("GlueType", 2.0)],
    obj_type: Some(2),
    ..Dress::NONE
};
static MORE_DYNAMIC_CONNECTOR_WFD: More = More { dress: Some(&DRESS_DYNAMIC_CONNECTOR_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_LINE_CURVE_CONNECTOR_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.284, 0.0)) },
    user: &USER_FORCE_FIELD_ANALYSIS_TQM,
    layers: &["Connector"],
    points: Points::Observed(1),
    unknown: &["the size in the US file", "what each control handle's drag does, read from its behaviour codes only"],
    ..Catalog::NONE
};
static DRESS_LINE_CURVE_CONNECTOR_WFD: Dress =
    Dress { chars: &[CharRow { size_pt: 8.0, style: 0, color: None }], locks: &[("LockHeight", 1.0), ("LockGroup", 1.0)], ..Dress::NONE };
static MORE_LINE_CURVE_CONNECTOR_WFD: More = More { dress: Some(&DRESS_LINE_CURVE_CONNECTOR_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_ON_PAGE_REFERENCE_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(10.0, 10.0)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_DIVIDED_PROCESS_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_ON_PAGE_REFERENCE_WFD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0), ("LockGroup", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_ON_PAGE_REFERENCE_WFD: More = More { dress: Some(&DRESS_ON_PAGE_REFERENCE_WFD), hidden: false, brings: &[] };
pub(super) static CATALOG_OFF_PAGE_REFERENCE_WFD: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.5, 12.5)) },
    data: &DATA_TAGGED_PROCESS_AUD,
    actions: &ACTIONS_OFF_PAGE_REFERENCE_AUD,
    user: &USER_OFF_PAGE_REFERENCE_AUD,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the size in the US file", "the dialog a drop opens: DiaCraft has none yet"],
    ..Catalog::NONE
};
static DRESS_OFF_PAGE_REFERENCE_WFD: Dress = Dress {
    line_weight_pt: Some(0.24),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    data: &DATA_TAGGED_PROCESS_AUD,
    locks: &[("LockAspect", 1.0), ("LockGroup", 1.0)],
    obj_type: Some(1),
    ..Dress::NONE
};
static MORE_OFF_PAGE_REFERENCE_WFD: More = More { dress: Some(&DRESS_OFF_PAGE_REFERENCE_WFD), hidden: false, brings: &[] };
static ACTIONS_PIVOT_NODE_DRL: [ActionRow; 3] =
    [ActionRow::new("Row_1", "").hidden(), ActionRow::new("Row_2", "").hidden(), ActionRow::new("Row_3", "").hidden()];
static USER_PIVOT_NODE_DRL: [UserRow; 23] = [
    UserRow { name: "visDDInfoShape", value: UserValue::Formula("-1") },
    UserRow { name: "visDDBreakdownShape", value: UserValue::Formula("-1") },
    UserRow { name: "visDDIsRoot", value: UserValue::Formula("0") },
    UserRow { name: "visDDHasChildren", value: UserValue::Formula("0") },
    UserRow { name: "visDDIsMerged", value: UserValue::Formula("0") },
    UserRow { name: "visDDIsTopN", value: UserValue::Formula("0") },
    UserRow { name: "visDDSelfShapeID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDParentBDShape", value: UserValue::Formula("-1") },
    UserRow { name: "visDDInstanceIndex", value: UserValue::Formula("-1") },
    UserRow { name: "visDDParentDDShape", value: UserValue::Formula("-1") },
    UserRow { name: "msvLayoutSortIndex", value: UserValue::Formula("0") },
    UserRow { name: "visDDShapeType", value: UserValue::Formula("0") },
    UserRow { name: "visDDImageName", value: UserValue::Formula("14.2875 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "visDDRecordsetID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDQueryID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDNormQueryStr", value: UserValue::Formula("-1") },
    UserRow { name: "visDDParentBDShapeRef", value: UserValue::Formula("0") },
    UserRow { name: "visDDBreakdownShapeRef", value: UserValue::Formula("0") },
    UserRow { name: "visHasText", value: UserValue::Formula("FALSE") },
    UserRow { name: "visDGDisplayFormat", value: UserValue::Formula("0") },
    UserRow { name: "msvLayoutIncludeSubshapes", value: UserValue::Formula("1") },
    UserRow { name: "visDDMergedTitle", value: UserValue::Formula("-1") },
    UserRow { name: "visDDTitle", value: UserValue::Formula("-1") },
];
pub(super) static CATALOG_PIVOT_NODE_DRL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(28.575, 17.462)) },
    actions: &ACTIONS_PIVOT_NODE_DRL,
    user: &USER_PIVOT_NODE_DRL,
    points: Points::Observed(0),
    unknown: &[
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
        "the dialog a drop opens: DiaCraft has none yet",
    ],
    ..Catalog::NONE
};
static DRESS_PIVOT_NODE_DRL: Dress = Dress {
    line_weight_pt: Some(0.75),
    chars: &[CharRow { size_pt: 12.0, style: 0, color: None }],
    locks: &[("LockGroup", 1.0)],
    obj_type: Some(9),
    ..Dress::NONE
};
static MORE_PIVOT_NODE_DRL: More = More { dress: Some(&DRESS_PIVOT_NODE_DRL), hidden: false, brings: &[] };
static ACTIONS_PIVOT_BREAKDOWN_DRL: [ActionRow; 3] = [
    ActionRow::new("Row_2", "Collapse").disabled(),
    ActionRow::new("Row_3", "Sort...").disabled(),
    ActionRow::new("Row_4", "Edit Data Graphic...").disabled(),
];
static USER_PIVOT_BREAKDOWN_DRL: [UserRow; 18] = [
    UserRow { name: "visDDParentShape", value: UserValue::Formula("-1") },
    UserRow { name: "visDDInfoShape", value: UserValue::Formula("-1") },
    UserRow { name: "visDDQueryID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDRecordsetID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDNormQueryStr", value: UserValue::Formula("-1") },
    UserRow { name: "visDDInstanceIndex", value: UserValue::Formula("-1") },
    UserRow { name: "visDDIsRootBD", value: UserValue::Formula("0") },
    UserRow { name: "visDDColumnIndex", value: UserValue::Formula("-1") },
    UserRow { name: "visDDShapeType", value: UserValue::Formula("2") },
    UserRow { name: "visDDGraphicMasterID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDShapeImageMasterID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDIsSortedBD", value: UserValue::Formula("0") },
    UserRow { name: "visDDSelfShapeID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDBDRefPntErr", value: UserValue::Formula("1") },
    UserRow { name: "visDDDeltaX", value: UserValue::Formula("0 mm") },
    UserRow { name: "visDDDeltaY", value: UserValue::Formula("0 mm") },
    UserRow { name: "visDDTopNNormQueryStr", value: UserValue::Formula("-1") },
    UserRow { name: "visDDSortIndexCounter", value: UserValue::Formula("0") },
];
pub(super) static CATALOG_PIVOT_BREAKDOWN_DRL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(5.644, 4.233)) },
    actions: &ACTIONS_PIVOT_BREAKDOWN_DRL,
    user: &USER_PIVOT_BREAKDOWN_DRL,
    points: Points::Observed(0),
    unknown: &[
        "what the menu item Collapse does",
        "what the menu item Sort... does",
        "what the menu item Edit Data Graphic... does",
        "the size in the US file",
        "what each control handle's drag does, read from its behaviour codes only",
    ],
    ..Catalog::NONE
};
static DRESS_PIVOT_BREAKDOWN_DRL: Dress = Dress {
    line_weight_pt: Some(0.75),
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockAspect", 1.0), ("LockWidth", 1.0), ("LockHeight", 1.0), ("LockRotate", 1.0), ("LockDelete", 1.0)],
    obj_type: Some(4),
    ..Dress::NONE
};
static MORE_PIVOT_BREAKDOWN_DRL: More = More { dress: Some(&DRESS_PIVOT_BREAKDOWN_DRL), hidden: true, brings: &[] };
static USER_PIVOT_TITLE_DRL: [UserRow; 4] = [
    UserRow { name: "visDDIsTitleShape", value: UserValue::Formula("1") },
    UserRow { name: "visDDInstanceIndex", value: UserValue::Formula("-1") },
    UserRow { name: "visDDShapeType", value: UserValue::Formula("4") },
    UserRow { name: "visDDSelfShapeID", value: UserValue::Formula("-1") },
];
pub(super) static CATALOG_PIVOT_TITLE_DRL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(48.0, 10.0)) },
    user: &USER_PIVOT_TITLE_DRL,
    points: Points::Observed(5),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PIVOT_TITLE_DRL: Dress = Dress {
    line_weight_pt: Some(0.24),
    line_pattern: Some(Flag::Off),
    fill_pattern: Some(0),
    text: TextSpec::Plain("Title"),
    chars: &[CharRow { size_pt: 12.0, style: 0, color: None }],
    locks: &[("LockDelete", 1.0)],
    ..Dress::NONE
};
static MORE_PIVOT_TITLE_DRL: More = More { dress: Some(&DRESS_PIVOT_TITLE_DRL), hidden: true, brings: &[] };
static POINTS_PIVOT_TITLE_DRL: [Point; 5] = [
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.5), fh(0.5), 0.0, -1.0),
];
static USER_PIVOT_INFO_DRL: [UserRow; 14] = [
    UserRow { name: "visDDRootShape", value: UserValue::Formula("-1") },
    UserRow { name: "visDDInstanceIndex", value: UserValue::Formula("-1") },
    UserRow { name: "visDDTitleShape", value: UserValue::Formula("-1") },
    UserRow { name: "visDDBreakdownShape", value: UserValue::Formula("-1") },
    UserRow { name: "visDDConnectionID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDEncodedSchema", value: UserValue::Formula("-1") },
    UserRow { name: "visDDConnectionString", value: UserValue::Formula("-1") },
    UserRow { name: "visDDInitQueryString", value: UserValue::Formula("-1") },
    UserRow { name: "visDDLastRefreshTime", value: UserValue::Formula("-1") },
    UserRow { name: "msvLayoutSortIndex", value: UserValue::Formula("0") },
    UserRow { name: "visDDShapeType", value: UserValue::Formula("3") },
    UserRow { name: "visDDBreakdownShapeRef", value: UserValue::Formula("0") },
    UserRow { name: "visDDDocGUID", value: UserValue::Formula("-1") },
    UserRow { name: "visDDSelfShapeID", value: UserValue::Formula("-1") },
];
pub(super) static CATALOG_PIVOT_INFO_DRL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(35.0, 5.0)) },
    user: &USER_PIVOT_INFO_DRL,
    points: Points::Observed(5),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PIVOT_INFO_DRL: Dress = Dress {
    line_weight_pt: Some(0.75),
    text: TextSpec::Plain("Info"),
    chars: &[CharRow { size_pt: 6.0, style: 0, color: None }],
    locks: &[("LockDelete", 1.0)],
    ..Dress::NONE
};
static MORE_PIVOT_INFO_DRL: More = More { dress: Some(&DRESS_PIVOT_INFO_DRL), hidden: true, brings: &[] };
static USER_PIVOT_CONNECTOR_DRL: [UserRow; 7] = [
    UserRow { name: "visDDInstanceIndex", value: UserValue::Formula("-1") },
    UserRow { name: "visDDShapeType", value: UserValue::Formula("5") },
    UserRow { name: "visDDConnHideAlways", value: UserValue::Formula("0") },
    UserRow { name: "visDDTrackX", value: UserValue::Formula("86.6 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "visDDTrackY", value: UserValue::Formula("138.25 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "visDDNormalAngle", value: UserValue::Formula("-90 deg") },
    UserRow { name: "visDDSelfShapeID", value: UserValue::Formula("-1") },
];
pub(super) static CATALOG_PIVOT_CONNECTOR_DRL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(42.426, 0.0)) },
    user: &USER_PIVOT_CONNECTOR_DRL,
    layers: &["Connector"],
    points: Points::Observed(0),
    unknown: &["the size in the US file"],
    ..Catalog::NONE
};
static DRESS_PIVOT_CONNECTOR_DRL: Dress = Dress {
    chars: &[CharRow { size_pt: 8.0, style: 0, color: None }],
    locks: &[("LockHeight", 1.0), ("LockBegin", 1.0), ("LockEnd", 1.0), ("LockDelete", 1.0), ("GlueType", 2.0)],
    obj_type: Some(2),
    ..Dress::NONE
};
static MORE_PIVOT_CONNECTOR_DRL: More = More { dress: Some(&DRESS_PIVOT_CONNECTOR_DRL), hidden: true, brings: &[] };
pub(super) static COMPLIANCE: [MasterSpec; 7] = [
    MasterSpec {
        identity: (448, 1),
        more: &MORE_RISK_CMP,
        id: "compliance.risk",
        name: names::in_table(&NAMES, "compliance.risk"),
        width: 7.293 / 25.4,
        height: 10.071 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (448, 2),
        more: &MORE_CONTROL_CMP,
        id: "compliance.control",
        name: names::in_table(&NAMES, "compliance.control"),
        width: 7.838 / 25.4,
        height: 9.872 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (448, 3),
        more: &MORE_ASSERTION_CMP,
        id: "compliance.assertion",
        name: names::in_table(&NAMES, "compliance.assertion"),
        width: 9.525 / 25.4,
        height: 9.723 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (448, 4),
        more: &MORE_INPUT_CMP,
        id: "compliance.input",
        name: names::in_table(&NAMES, "compliance.input"),
        width: 9.674 / 25.4,
        height: 8.682 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (448, 5),
        more: &MORE_OUTPUT_CMP,
        id: "compliance.output",
        name: names::in_table(&NAMES, "compliance.output"),
        width: 9.674 / 25.4,
        height: 8.607 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (448, 6),
        more: &MORE_REVIEWER_CMP,
        id: "compliance.reviewer",
        name: names::in_table(&NAMES, "compliance.reviewer"),
        width: 8.285 / 25.4,
        height: 9.475 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (448, 7),
        more: &MORE_ROLE_CMP,
        id: "compliance.role",
        name: names::in_table(&NAMES, "compliance.role"),
        width: 7.938 / 25.4,
        height: 9.327 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
];
pub(super) static EPC: [MasterSpec; 12] = [
    MasterSpec {
        identity: (449, 1),
        more: &MORE_EVENT_EPC,
        id: "epc.event",
        name: names::in_table(&NAMES, "epc.event"),
        width: 20.0 / 25.4,
        height: 13.5 / 25.4,
        outline: Outline::Paths { paths: &figures::HEXAGON, text: TextBox::FULL },
        points: &POINTS_EVENT_EPC,
    },
    MasterSpec {
        identity: (449, 2),
        more: &MORE_FUNCTION_EPC,
        id: "epc.function",
        name: names::in_table(&NAMES, "epc.function"),
        width: 20.0 / 25.4,
        height: 13.5 / 25.4,
        outline: Outline::Paths { paths: &figures::ROUNDED, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (449, 3),
        more: &MORE_PROCESS_PATH_EPC,
        id: "epc.process-path",
        name: names::in_table(&NAMES, "epc.process-path"),
        width: 20.0 / 25.4,
        height: 13.5 / 25.4,
        outline: Outline::Paths { paths: &figures::PROCESS_PATH, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (449, 4),
        more: &MORE_XOR_EPC,
        id: "epc.xor",
        name: names::in_table(&NAMES, "epc.xor"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_XOR_EPC,
    },
    MasterSpec {
        identity: (449, 5),
        more: &MORE_OR_EPC,
        id: "epc.or",
        name: names::in_table(&NAMES, "epc.or"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_XOR_EPC,
    },
    MasterSpec {
        identity: (449, 6),
        more: &MORE_AND_EPC,
        id: "epc.and",
        name: names::in_table(&NAMES, "epc.and"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_XOR_EPC,
    },
    MasterSpec {
        identity: (449, 7),
        more: &MORE_ORGANIZATIONAL_UNIT_EPC,
        id: "epc.organizational-unit",
        name: names::in_table(&NAMES, "epc.organizational-unit"),
        width: 25.0 / 25.4,
        height: 12.5 / 25.4,
        outline: Outline::Paths { paths: &figures::ORG_UNIT, text: TextBox::FULL },
        points: &POINTS_ORGANIZATIONAL_UNIT_EPC,
    },
    MasterSpec {
        identity: (449, 8),
        more: &MORE_INFORMATION_MATERIAL_EPC,
        id: "epc.information-material",
        name: names::in_table(&NAMES, "epc.information-material"),
        width: 20.0 / 25.4,
        height: 13.5 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_XOR_EPC,
    },
    MasterSpec {
        identity: (449, 9),
        more: &MORE_MAIN_PROCESS_EPC,
        id: "epc.main-process",
        name: names::in_table(&NAMES, "epc.main-process"),
        width: 20.0 / 25.4,
        height: 13.5 / 25.4,
        outline: Outline::Paths { paths: &figures::CHEVRON, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (449, 10),
        more: &MORE_COMPONENT_EPC,
        id: "epc.component",
        name: names::in_table(&NAMES, "epc.component"),
        width: 20.0 / 25.4,
        height: 13.5 / 25.4,
        outline: Outline::Paths { paths: &figures::COMPONENT, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (449, 11),
        more: &MORE_ENTERPRISE_AREA_EPC,
        id: "epc.enterprise-area",
        name: names::in_table(&NAMES, "epc.enterprise-area"),
        width: 20.0 / 25.4,
        height: 13.5 / 25.4,
        outline: Outline::Paths { paths: &figures::BANDED, text: TextBox::FULL },
        points: &POINTS_ORGANIZATIONAL_UNIT_EPC,
    },
    MasterSpec {
        identity: (449, 12),
        more: &MORE_PROCESS_GROUP_EPC,
        id: "epc.process-group",
        name: names::in_table(&NAMES, "epc.process-group"),
        width: 25.0 / 25.4,
        height: 12.5 / 25.4,
        outline: Outline::Paths { paths: &figures::NOTCHED_CHEVRON, text: TextBox::FULL },
        points: &POINTS_PROCESS_GROUP_EPC,
    },
];
pub(super) static FAULT_TREE: [MasterSpec; 12] = [
    MasterSpec {
        identity: (450, 1),
        more: &MORE_AND_GATE_FTA,
        id: "fault-tree.and-gate",
        name: names::in_table(&NAMES, "fault-tree.and-gate"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::AND_GATE, text: TextBox::FULL },
        points: &POINTS_AND_GATE_FTA,
    },
    MasterSpec {
        identity: (450, 2),
        more: &MORE_OR_GATE_FTA,
        id: "fault-tree.or-gate",
        name: names::in_table(&NAMES, "fault-tree.or-gate"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::OR_GATE, text: TextBox::FULL },
        points: &POINTS_OR_GATE_FTA,
    },
    MasterSpec {
        identity: (450, 3),
        more: &MORE_PRIORITY_AND_GATE_FTA,
        id: "fault-tree.priority-and-gate",
        name: names::in_table(&NAMES, "fault-tree.priority-and-gate"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PRIORITY_AND_GATE, text: TextBox::FULL },
        points: &POINTS_AND_GATE_FTA,
    },
    MasterSpec {
        identity: (450, 4),
        more: &MORE_EXCLUSIVE_OR_GATE_FTA,
        id: "fault-tree.exclusive-or-gate",
        name: names::in_table(&NAMES, "fault-tree.exclusive-or-gate"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::XOR_GATE, text: TextBox::FULL },
        points: &POINTS_EXCLUSIVE_OR_GATE_FTA,
    },
    MasterSpec {
        identity: (450, 5),
        more: &MORE_INHIBIT_GATE_FTA,
        id: "fault-tree.inhibit-gate",
        name: names::in_table(&NAMES, "fault-tree.inhibit-gate"),
        width: 10.0 / 25.4,
        height: 13.0 / 25.4,
        outline: Outline::Paths { paths: &figures::UPRIGHT_HEXAGON, text: TextBox::FULL },
        points: &POINTS_INHIBIT_GATE_FTA,
    },
    MasterSpec {
        identity: (450, 6),
        more: &MORE_VOTING_GATE_FTA,
        id: "fault-tree.voting-gate",
        name: names::in_table(&NAMES, "fault-tree.voting-gate"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::OR_GATE, text: TextBox::FULL },
        points: &POINTS_OR_GATE_FTA,
    },
    MasterSpec {
        identity: (450, 7),
        more: &MORE_EVENT_FTA,
        id: "fault-tree.event",
        name: names::in_table(&NAMES, "fault-tree.event"),
        width: 25.0 / 25.4,
        height: 13.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_EVENT_FTA,
    },
    MasterSpec {
        identity: (450, 8),
        more: &MORE_BASIC_EVENT_FTA,
        id: "fault-tree.basic-event",
        name: names::in_table(&NAMES, "fault-tree.basic-event"),
        width: 20.0 / 25.4,
        height: 20.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_BASIC_EVENT_FTA,
    },
    MasterSpec {
        identity: (450, 9),
        more: &MORE_UNDEVELOPED_EVENT_FTA,
        id: "fault-tree.undeveloped-event",
        name: names::in_table(&NAMES, "fault-tree.undeveloped-event"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DIAMOND, text: TextBox::FULL },
        points: &POINTS_UNDEVELOPED_EVENT_FTA,
    },
    MasterSpec {
        identity: (450, 10),
        more: &MORE_HOUSE_EVENT_FTA,
        id: "fault-tree.house-event",
        name: names::in_table(&NAMES, "fault-tree.house-event"),
        width: 17.0 / 25.4,
        height: 20.0 / 25.4,
        outline: Outline::Paths { paths: &figures::HOUSE, text: TextBox::FULL },
        points: &POINTS_HOUSE_EVENT_FTA,
    },
    MasterSpec {
        identity: (450, 11),
        more: &MORE_CONDITIONAL_EVENT_FTA,
        id: "fault-tree.conditional-event",
        name: names::in_table(&NAMES, "fault-tree.conditional-event"),
        width: 25.0 / 25.4,
        height: 13.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_CONDITIONAL_EVENT_FTA,
    },
    MasterSpec {
        identity: (450, 12),
        more: &MORE_TRANSFER_SYMBOL_FTA,
        id: "fault-tree.transfer-symbol",
        name: names::in_table(&NAMES, "fault-tree.transfer-symbol"),
        width: 20.0 / 25.4,
        height: 17.5 / 25.4,
        outline: Outline::Paths { paths: &figures::TRIANGLE_UP, text: TextBox::FULL },
        points: &POINTS_TRANSFER_SYMBOL_FTA,
    },
];
pub(super) static CAUSE_EFFECT: [MasterSpec; 12] = [
    MasterSpec {
        identity: (451, 1),
        more: &MORE_EFFECT_CAE,
        id: "cause-effect.effect",
        name: names::in_table(&NAMES, "cause-effect.effect"),
        width: 125.0 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (451, 2),
        more: &MORE_FISH_FRAME_CAE,
        id: "cause-effect.fish-frame",
        name: names::in_table(&NAMES, "cause-effect.fish-frame"),
        width: 250.0 / 25.4,
        height: 180.0 / 25.4,
        outline: Outline::Paths { paths: &figures::FISH, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (451, 3),
        more: &MORE_CATEGORY_1_CAE,
        id: "cause-effect.category-1",
        name: names::in_table(&NAMES, "cause-effect.category-1"),
        width: 40.311 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &POINTS_CATEGORY_1_CAE,
    },
    MasterSpec {
        identity: (451, 4),
        more: &MORE_CATEGORY_2_CAE,
        id: "cause-effect.category-2",
        name: names::in_table(&NAMES, "cause-effect.category-2"),
        width: 40.311 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &POINTS_CATEGORY_2_CAE,
    },
    MasterSpec {
        identity: (451, 5),
        more: &MORE_PRIMARY_CAUSE_1_CAE,
        id: "cause-effect.primary-cause-1",
        name: names::in_table(&NAMES, "cause-effect.primary-cause-1"),
        width: 25.0 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (451, 6),
        more: &MORE_PRIMARY_CAUSE_2_CAE,
        id: "cause-effect.primary-cause-2",
        name: names::in_table(&NAMES, "cause-effect.primary-cause-2"),
        width: 25.0 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (451, 7),
        more: &MORE_SECONDARY_CAUSE_1_CAE,
        id: "cause-effect.secondary-cause-1",
        name: names::in_table(&NAMES, "cause-effect.secondary-cause-1"),
        width: 12.806 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (451, 8),
        more: &MORE_SECONDARY_CAUSE_2_CAE,
        id: "cause-effect.secondary-cause-2",
        name: names::in_table(&NAMES, "cause-effect.secondary-cause-2"),
        width: 12.806 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (451, 9),
        more: &MORE_SECONDARY_CAUSE_3_CAE,
        id: "cause-effect.secondary-cause-3",
        name: names::in_table(&NAMES, "cause-effect.secondary-cause-3"),
        width: 12.806 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (451, 10),
        more: &MORE_SECONDARY_CAUSE_4_CAE,
        id: "cause-effect.secondary-cause-4",
        name: names::in_table(&NAMES, "cause-effect.secondary-cause-4"),
        width: 12.806 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (451, 11),
        more: &MORE_SECONDARY_CAUSE_5_CAE,
        id: "cause-effect.secondary-cause-5",
        name: names::in_table(&NAMES, "cause-effect.secondary-cause-5"),
        width: 12.806 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (451, 12),
        more: &MORE_SECONDARY_CAUSE_6_CAE,
        id: "cause-effect.secondary-cause-6",
        name: names::in_table(&NAMES, "cause-effect.secondary-cause-6"),
        width: 12.806 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
];
pub(super) static AUDIT: [MasterSpec; 31] = [
    MasterSpec {
        identity: (452, 1),
        more: &MORE_TAGGED_PROCESS_AUD,
        id: "audit.tagged-process",
        name: names::in_table(&NAMES, "audit.tagged-process"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::TAGGED_PROCESS, text: TextBox::FULL },
        points: &POINTS_TAGGED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (452, 2),
        more: &MORE_DIVIDED_PROCESS_AUD,
        id: "audit.divided-process",
        name: names::in_table(&NAMES, "audit.divided-process"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_DIVIDED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (452, 3),
        more: &MORE_LINED_SHADED_PROCESS_AUD,
        id: "audit.lined-shaded-process",
        name: names::in_table(&NAMES, "audit.lined-shaded-process"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::LINED_SHADED, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (452, 4),
        more: &MORE_MULTI_PROC_DOC_AUD,
        id: "audit.multi-proc-doc",
        name: names::in_table(&NAMES, "audit.multi-proc-doc"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::MULTI_PROCESS, text: TextBox::FULL },
        points: &POINTS_MULTI_PROC_DOC_AUD,
    },
    MasterSpec {
        identity: (452, 5),
        more: &MORE_EVENT_AUD,
        id: "audit.event",
        name: names::in_table(&NAMES, "audit.event"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::HEXAGON, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (452, 6),
        more: &MORE_DIVIDED_EVENT_AUD,
        id: "audit.divided-event",
        name: names::in_table(&NAMES, "audit.divided-event"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::HEXAGON, text: TextBox::FULL },
        points: &POINTS_DIVIDED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (452, 7),
        more: &MORE_DECISION_AUD,
        id: "audit.decision",
        name: names::in_table(&NAMES, "audit.decision"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DIAMOND, text: TextBox::FULL },
        points: &POINTS_DECISION_AUD,
    },
    MasterSpec {
        identity: (452, 8),
        more: &MORE_TERMINATOR_AUD,
        id: "audit.terminator",
        name: names::in_table(&NAMES, "audit.terminator"),
        width: 25.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PILL, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (452, 9),
        more: &MORE_TAGGED_DOCUMENT_AUD,
        id: "audit.tagged-document",
        name: names::in_table(&NAMES, "audit.tagged-document"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::TAGGED_DOCUMENT, text: TextBox::FULL },
        points: &POINTS_TAGGED_DOCUMENT_AUD,
    },
    MasterSpec {
        identity: (452, 10),
        more: &MORE_LINED_DOCUMENT_AUD,
        id: "audit.lined-document",
        name: names::in_table(&NAMES, "audit.lined-document"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PAGE, text: TextBox::FULL },
        points: &POINTS_LINED_DOCUMENT_AUD,
    },
    MasterSpec {
        identity: (452, 11),
        more: &MORE_MULTI_DOCUMENT_AUD,
        id: "audit.multi-document",
        name: names::in_table(&NAMES, "audit.multi-document"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::MULTI_DOCUMENT, text: TextBox::FULL },
        points: &POINTS_MULTI_DOCUMENT_AUD,
    },
    MasterSpec {
        identity: (452, 12),
        more: &MORE_I_O_AUD,
        id: "audit.i-o",
        name: names::in_table(&NAMES, "audit.i-o"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PARALLELOGRAM, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (452, 13),
        more: &MORE_MANUAL_INPUT_AUD,
        id: "audit.manual-input",
        name: names::in_table(&NAMES, "audit.manual-input"),
        width: 25.0 / 25.4,
        height: 12.0 / 25.4,
        outline: Outline::Paths { paths: &figures::MANUAL_INPUT, text: TextBox::FULL },
        points: &POINTS_MANUAL_INPUT_AUD,
    },
    MasterSpec {
        identity: (452, 14),
        more: &MORE_MANUAL_OPERATION_AUD,
        id: "audit.manual-operation",
        name: names::in_table(&NAMES, "audit.manual-operation"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::MANUAL_OPERATION, text: TextBox::FULL },
        points: &POINTS_MANUAL_OPERATION_AUD,
    },
    MasterSpec {
        identity: (452, 15),
        more: &MORE_DISPLAY_AUD,
        id: "audit.display",
        name: names::in_table(&NAMES, "audit.display"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DISPLAY, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (452, 16),
        more: &MORE_DATA_TRANSMISSION_AUD,
        id: "audit.data-transmission",
        name: names::in_table(&NAMES, "audit.data-transmission"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ZIGZAG_ARROW, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (452, 17),
        more: &MORE_DATABASE_AUD,
        id: "audit.database",
        name: names::in_table(&NAMES, "audit.database"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CYLINDER, text: TextBox::FULL },
        points: &POINTS_DATABASE_AUD,
    },
    MasterSpec {
        identity: (452, 18),
        more: &MORE_DISK_STORAGE_AUD,
        id: "audit.disk-storage",
        name: names::in_table(&NAMES, "audit.disk-storage"),
        width: 25.0 / 25.4,
        height: 20.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DRUM, text: TextBox::FULL },
        points: &POINTS_DATABASE_AUD,
    },
    MasterSpec {
        identity: (452, 19),
        more: &MORE_MAGNETIC_TAPE_AUD,
        id: "audit.magnetic-tape",
        name: names::in_table(&NAMES, "audit.magnetic-tape"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::TAPE, text: TextBox::FULL },
        points: &POINTS_EVENT_EPC,
    },
    MasterSpec {
        identity: (452, 20),
        more: &MORE_MANUAL_FILE_AUD,
        id: "audit.manual-file",
        name: names::in_table(&NAMES, "audit.manual-file"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::TRIANGLE_DOWN, text: TextBox::FULL },
        points: &POINTS_MANUAL_FILE_AUD,
    },
    MasterSpec {
        identity: (452, 21),
        more: &MORE_DISKETTE_1_AUD,
        id: "audit.diskette-1",
        name: names::in_table(&NAMES, "audit.diskette-1"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DISKETTE, text: TextBox::FULL },
        points: &POINTS_DISKETTE_1_AUD,
    },
    MasterSpec {
        identity: (452, 22),
        more: &MORE_DISKETTE_2_AUD,
        id: "audit.diskette-2",
        name: names::in_table(&NAMES, "audit.diskette-2"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DISKETTE_SHUTTER, text: TextBox::FULL },
        points: &POINTS_TAGGED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (452, 23),
        more: &MORE_CHECK_1_AUDIT_AUD,
        id: "audit.check-1-audit",
        name: names::in_table(&NAMES, "audit.check-1-audit"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CHECK_CIRCLE, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (452, 24),
        more: &MORE_CHECK_2_AUDIT_AUD,
        id: "audit.check-2-audit",
        name: names::in_table(&NAMES, "audit.check-2-audit"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CHECK_SQUARE, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (452, 25),
        more: &MORE_COMPARE_1_AUD,
        id: "audit.compare-1",
        name: names::in_table(&NAMES, "audit.compare-1"),
        width: 9.525 / 25.4,
        height: 9.525 / 25.4,
        outline: Outline::Paths { paths: &figures::COMPARE_CIRCLE, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (452, 26),
        more: &MORE_COMPARE_2_AUD,
        id: "audit.compare-2",
        name: names::in_table(&NAMES, "audit.compare-2"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::COMPARE_SQUARE, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (452, 27),
        more: &MORE_REFERENCE_POINT_AUD,
        id: "audit.reference-point",
        name: names::in_table(&NAMES, "audit.reference-point"),
        width: 1.0,
        height: 17.4625 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.24), paths: &lines::REFERENCE },
        points: &POINTS_REFERENCE_POINT_AUD,
    },
    MasterSpec {
        identity: (452, 28),
        more: &MORE_ON_PAGE_REFERENCE_AUD,
        id: "audit.on-page-reference",
        name: names::in_table(&NAMES, "audit.on-page-reference"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_TAGGED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (452, 29),
        more: &MORE_OFF_PAGE_REFERENCE_AUD,
        id: "audit.off-page-reference",
        name: names::in_table(&NAMES, "audit.off-page-reference"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::OFF_PAGE, text: TextBox::FULL },
        points: &POINTS_XOR_EPC,
    },
    MasterSpec {
        identity: (452, 30),
        more: &MORE_TITLE_BLOCK_AUD,
        id: "audit.title-block",
        name: names::in_table(&NAMES, "audit.title-block"),
        width: 100.0 / 25.4,
        height: 12.5 / 25.4,
        outline: Outline::Paths { paths: &figures::TITLE_BLOCK, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (452, 31),
        more: &MORE_NOTE_BLOCK_AUD,
        id: "audit.note-block",
        name: names::in_table(&NAMES, "audit.note-block"),
        width: 45.0 / 25.4,
        height: 50.0 / 25.4,
        outline: Outline::Paths { paths: &figures::NOTE_BLOCK, text: TextBox::FULL },
        points: &[],
    },
];
pub(super) static IT_SERVICE: [MasterSpec; 11] = [
    MasterSpec {
        identity: (453, 1),
        more: &MORE_PERSON_ITS,
        id: "it-service.person",
        name: names::in_table(&NAMES, "it-service.person"),
        width: 15.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (453, 2),
        more: &MORE_SERVICE_DESK_ITS,
        id: "it-service.service-desk",
        name: names::in_table(&NAMES, "it-service.service-desk"),
        width: 25.0 / 25.4,
        height: 25.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (453, 3),
        more: &MORE_COMMITTEE_ITS,
        id: "it-service.committee",
        name: names::in_table(&NAMES, "it-service.committee"),
        width: 40.0 / 25.4,
        height: 40.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (453, 4),
        more: &MORE_DEPARTMENT_ITS,
        id: "it-service.department",
        name: names::in_table(&NAMES, "it-service.department"),
        width: 30.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (453, 5),
        more: &MORE_VENDOR_ITS,
        id: "it-service.vendor",
        name: names::in_table(&NAMES, "it-service.vendor"),
        width: 15.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (453, 6),
        more: &MORE_INCIDENT_ITS,
        id: "it-service.incident",
        name: names::in_table(&NAMES, "it-service.incident"),
        width: 15.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (453, 7),
        more: &MORE_SERVICE_REQUEST_ITS,
        id: "it-service.service-request",
        name: names::in_table(&NAMES, "it-service.service-request"),
        width: 30.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (453, 8),
        more: &MORE_REQUEST_FOR_CHANGE_ITS,
        id: "it-service.request-for-change",
        name: names::in_table(&NAMES, "it-service.request-for-change"),
        width: 15.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (453, 9),
        more: &MORE_AGREEMENT_ITS,
        id: "it-service.agreement",
        name: names::in_table(&NAMES, "it-service.agreement"),
        width: 30.0 / 25.4,
        height: 20.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (453, 10),
        more: &MORE_CONFIGURATION_MANAGEMENT_DATABASE_ITS,
        id: "it-service.configuration-management-database",
        name: names::in_table(&NAMES, "it-service.configuration-management-database"),
        width: 25.0 / 25.4,
        height: 25.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_CONFIGURATION_MANAGEMENT_DATABASE_ITS,
    },
    MasterSpec {
        identity: (453, 11),
        more: &MORE_KNOWLEDGE_BASE_ITS,
        id: "it-service.knowledge-base",
        name: names::in_table(&NAMES, "it-service.knowledge-base"),
        width: 20.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
];
pub(super) static PROCESS_IMPROVEMENT: [MasterSpec; 15] = [
    MasterSpec {
        identity: (454, 1),
        more: &MORE_PROCESS_PIF,
        id: "process-improvement.process",
        name: names::in_table(&NAMES, "process-improvement.process"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (454, 2),
        more: &MORE_DECISION_PIF,
        id: "process-improvement.decision",
        name: names::in_table(&NAMES, "process-improvement.decision"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DIAMOND, text: TextBox::FULL },
        points: &POINTS_DECISION_AUD,
    },
    MasterSpec {
        identity: (454, 3),
        more: &MORE_SUBPROCESS_PIF,
        id: "process-improvement.subprocess",
        name: names::in_table(&NAMES, "process-improvement.subprocess"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (454, 4),
        more: &MORE_START_END_PIF,
        id: "process-improvement.start-end",
        name: names::in_table(&NAMES, "process-improvement.start-end"),
        width: 25.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PILL, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (454, 5),
        more: &MORE_DOCUMENT_PIF,
        id: "process-improvement.document",
        name: names::in_table(&NAMES, "process-improvement.document"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PAGE, text: TextBox::FULL },
        points: &POINTS_DOCUMENT_PIF,
    },
    MasterSpec {
        identity: (454, 6),
        more: &MORE_DATA_PIF,
        id: "process-improvement.data",
        name: names::in_table(&NAMES, "process-improvement.data"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PARALLELOGRAM, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (454, 7),
        more: &MORE_DATABASE_PIF,
        id: "process-improvement.database",
        name: names::in_table(&NAMES, "process-improvement.database"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CYLINDER, text: TextBox::FULL },
        points: &POINTS_DATABASE_PIF,
    },
    MasterSpec {
        identity: (454, 8),
        more: &MORE_EXTERNAL_DATA_PIF,
        id: "process-improvement.external-data",
        name: names::in_table(&NAMES, "process-improvement.external-data"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::EXTERNAL_DATA, text: TextBox::FULL },
        points: &POINTS_EXTERNAL_DATA_PIF,
    },
    MasterSpec {
        identity: (454, 9),
        more: &MORE_CUSTOM_1_PIF,
        id: "process-improvement.custom-1",
        name: names::in_table(&NAMES, "process-improvement.custom-1"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DIPPED, text: TextBox::FULL },
        points: &POINTS_CUSTOM_1_PIF,
    },
    MasterSpec {
        identity: (454, 10),
        more: &MORE_CUSTOM_2_PIF,
        id: "process-improvement.custom-2",
        name: names::in_table(&NAMES, "process-improvement.custom-2"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PINCHED, text: TextBox::FULL },
        points: &POINTS_CUSTOM_2_PIF,
    },
    MasterSpec {
        identity: (454, 11),
        more: &MORE_CUSTOM_3_PIF,
        id: "process-improvement.custom-3",
        name: names::in_table(&NAMES, "process-improvement.custom-3"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CUT_CORNER, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (454, 12),
        more: &MORE_CUSTOM_4_PIF,
        id: "process-improvement.custom-4",
        name: names::in_table(&NAMES, "process-improvement.custom-4"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::BANDED, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (454, 13),
        more: &MORE_ON_PAGE_REFERENCE_PIF,
        id: "process-improvement.on-page-reference",
        name: names::in_table(&NAMES, "process-improvement.on-page-reference"),
        width: 9.0 / 25.4,
        height: 9.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_TAGGED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (454, 14),
        more: &MORE_OFF_PAGE_REFERENCE_PIF,
        id: "process-improvement.off-page-reference",
        name: names::in_table(&NAMES, "process-improvement.off-page-reference"),
        width: 12.0 / 25.4,
        height: 12.0 / 25.4,
        outline: Outline::Paths { paths: &figures::OFF_PAGE, text: TextBox::FULL },
        points: &POINTS_XOR_EPC,
    },
    MasterSpec {
        identity: (454, 15),
        more: &MORE_DYNAMIC_CONNECTOR_PIF,
        id: "process-improvement.dynamic-connector",
        name: names::in_table(&NAMES, "process-improvement.dynamic-connector"),
        width: 35.921 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Connector(lines::routed(0, 0, 0.75, false)),
        points: &[],
    },
];
pub(super) static HOUSE_OF_QUALITY: [MasterSpec; 14] = [
    MasterSpec {
        identity: (455, 1),
        more: &MORE_COMPLETE_HOQ,
        id: "house-of-quality.complete",
        name: names::in_table(&NAMES, "house-of-quality.complete"),
        width: 30.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 2),
        more: &MORE_MATRIX_HOQ,
        id: "house-of-quality.matrix",
        name: names::in_table(&NAMES, "house-of-quality.matrix"),
        width: 30.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 3),
        more: &MORE_ROWS_AND_COLUMNS_HOQ,
        id: "house-of-quality.rows-and-columns",
        name: names::in_table(&NAMES, "house-of-quality.rows-and-columns"),
        width: 30.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 4),
        more: &MORE_ROW_BLOCK_HOQ,
        id: "house-of-quality.row-block",
        name: names::in_table(&NAMES, "house-of-quality.row-block"),
        width: 30.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 5),
        more: &MORE_COLUMN_BLOCK_HOQ,
        id: "house-of-quality.column-block",
        name: names::in_table(&NAMES, "house-of-quality.column-block"),
        width: 30.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 6),
        more: &MORE_ROW_LABELS_HOQ,
        id: "house-of-quality.row-labels",
        name: names::in_table(&NAMES, "house-of-quality.row-labels"),
        width: 25.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 7),
        more: &MORE_COLUMN_LABELS_HOQ,
        id: "house-of-quality.column-labels",
        name: names::in_table(&NAMES, "house-of-quality.column-labels"),
        width: 30.0 / 25.4,
        height: 25.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 8),
        more: &MORE_COLUMNS_SLANTED_HOQ,
        id: "house-of-quality.columns-slanted",
        name: names::in_table(&NAMES, "house-of-quality.columns-slanted"),
        width: 30.0 / 25.4,
        height: 25.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 9),
        more: &MORE_CORRELATION_MATRIX_HOQ,
        id: "house-of-quality.correlation-matrix",
        name: names::in_table(&NAMES, "house-of-quality.correlation-matrix"),
        width: 30.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 10),
        more: &MORE_ROW_HOQ,
        id: "house-of-quality.row",
        name: names::in_table(&NAMES, "house-of-quality.row"),
        width: 30.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 11),
        more: &MORE_COLUMN_HOQ,
        id: "house-of-quality.column",
        name: names::in_table(&NAMES, "house-of-quality.column"),
        width: 30.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (455, 12),
        more: &MORE_RATINGS_HOQ,
        id: "house-of-quality.ratings",
        name: names::in_table(&NAMES, "house-of-quality.ratings"),
        width: 5.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RATINGS, text: TextBox::FULL },
        points: &POINTS_CONFIGURATION_MANAGEMENT_DATABASE_ITS,
    },
    MasterSpec {
        identity: (455, 13),
        more: &MORE_VALUE_HOQ,
        id: "house-of-quality.value",
        name: names::in_table(&NAMES, "house-of-quality.value"),
        width: 5.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Paths { paths: &figures::VALUE, text: TextBox::FULL },
        points: &POINTS_CONFIGURATION_MANAGEMENT_DATABASE_ITS,
    },
    MasterSpec {
        identity: (455, 14),
        more: &MORE_CORRELATIONS_HOQ,
        id: "house-of-quality.correlations",
        name: names::in_table(&NAMES, "house-of-quality.correlations"),
        width: 5.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CORRELATIONS, text: TextBox::FULL },
        points: &POINTS_CONFIGURATION_MANAGEMENT_DATABASE_ITS,
    },
];
pub(super) static TQM: [MasterSpec; 52] = [
    MasterSpec {
        identity: (456, 1),
        more: &MORE_OPERATION_TQM,
        id: "tqm.operation",
        name: names::in_table(&NAMES, "tqm.operation"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_OPERATION_TQM,
    },
    MasterSpec {
        identity: (456, 2),
        more: &MORE_OPERATION_INSPECTION_TQM,
        id: "tqm.operation-inspection",
        name: names::in_table(&NAMES, "tqm.operation-inspection"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CIRCLE_IN_SQUARE, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (456, 3),
        more: &MORE_INSPECTION_MEASUREMENT_TQM,
        id: "tqm.inspection-measurement",
        name: names::in_table(&NAMES, "tqm.inspection-measurement"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (456, 4),
        more: &MORE_TRANSPORTATION_TQM,
        id: "tqm.transportation",
        name: names::in_table(&NAMES, "tqm.transportation"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::BROAD_ARROW, text: TextBox::FULL },
        points: &POINTS_TRANSPORTATION_TQM,
    },
    MasterSpec {
        identity: (456, 5),
        more: &MORE_STORAGE_TQM,
        id: "tqm.storage",
        name: names::in_table(&NAMES, "tqm.storage"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::TRIANGLE_DOWN, text: TextBox::FULL },
        points: &POINTS_STORAGE_TQM,
    },
    MasterSpec {
        identity: (456, 6),
        more: &MORE_INBOUND_GOODS_TQM,
        id: "tqm.inbound-goods",
        name: names::in_table(&NAMES, "tqm.inbound-goods"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::INBOUND, text: TextBox::FULL },
        points: &POINTS_MANUAL_FILE_AUD,
    },
    MasterSpec {
        identity: (456, 7),
        more: &MORE_DELAY_TQM,
        id: "tqm.delay",
        name: names::in_table(&NAMES, "tqm.delay"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DELAY, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (456, 8),
        more: &MORE_ISSUE_TQM,
        id: "tqm.issue",
        name: names::in_table(&NAMES, "tqm.issue"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ISSUE, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (456, 9),
        more: &MORE_CONNECTED_ISSUES_TQM,
        id: "tqm.connected-issues",
        name: names::in_table(&NAMES, "tqm.connected-issues"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CONNECTED_ISSUES, text: TextBox::FULL },
        points: &POINTS_CONNECTED_ISSUES_TQM,
    },
    MasterSpec {
        identity: (456, 10),
        more: &MORE_PROCEDURE_TQM,
        id: "tqm.procedure",
        name: names::in_table(&NAMES, "tqm.procedure"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (456, 11),
        more: &MORE_ORGANIZATION_FUNCTION_TQM,
        id: "tqm.organization-function",
        name: names::in_table(&NAMES, "tqm.organization-function"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_ORGANIZATION_FUNCTION_TQM,
    },
    MasterSpec {
        identity: (456, 12),
        more: &MORE_2_PART_FUNCTION_TQM,
        id: "tqm.2-part-function",
        name: names::in_table(&NAMES, "tqm.2-part-function"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_DIVIDED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (456, 13),
        more: &MORE_EXTERNAL_ORGANIZATION_TQM,
        id: "tqm.external-organization",
        name: names::in_table(&NAMES, "tqm.external-organization"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::OCTAGON, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (456, 14),
        more: &MORE_EXTERNAL_PROCESS_TQM,
        id: "tqm.external-process",
        name: names::in_table(&NAMES, "tqm.external-process"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ROUNDED, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (456, 15),
        more: &MORE_METRIC_TQM,
        id: "tqm.metric",
        name: names::in_table(&NAMES, "tqm.metric"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::METRIC, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (456, 16),
        more: &MORE_2_PART_METRIC_TQM,
        id: "tqm.2-part-metric",
        name: names::in_table(&NAMES, "tqm.2-part-metric"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::METRIC, text: TextBox::FULL },
        points: &POINTS_DIVIDED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (456, 17),
        more: &MORE_DECISION_1_TQM_TQM,
        id: "tqm.decision-1-tqm",
        name: names::in_table(&NAMES, "tqm.decision-1-tqm"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DIAMOND_IN_BOX, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (456, 18),
        more: &MORE_DECISION_2_TQM_TQM,
        id: "tqm.decision-2-tqm",
        name: names::in_table(&NAMES, "tqm.decision-2-tqm"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DIAMOND, text: TextBox::FULL },
        points: &POINTS_EVENT_AUD,
    },
    MasterSpec {
        identity: (456, 19),
        more: &MORE_MULTI_IN_OUT_DECISION_TQM,
        id: "tqm.multi-in-out-decision",
        name: names::in_table(&NAMES, "tqm.multi-in-out-decision"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::MULTI_DECISION, text: TextBox::FULL },
        points: &POINTS_MULTI_IN_OUT_DECISION_TQM,
    },
    MasterSpec {
        identity: (456, 20),
        more: &MORE_SYSTEM_DATABASE_TQM,
        id: "tqm.system-database",
        name: names::in_table(&NAMES, "tqm.system-database"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CYLINDER, text: TextBox::FULL },
        points: &POINTS_OPERATION_TQM,
    },
    MasterSpec {
        identity: (456, 21),
        more: &MORE_SYSTEM_SUPPORT_TQM,
        id: "tqm.system-support",
        name: names::in_table(&NAMES, "tqm.system-support"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::SYSTEM_SUPPORT, text: TextBox::FULL },
        points: &POINTS_OPERATION_TQM,
    },
    MasterSpec {
        identity: (456, 22),
        more: &MORE_SYSTEM_FUNCTION_TQM,
        id: "tqm.system-function",
        name: names::in_table(&NAMES, "tqm.system-function"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::SYSTEM_FUNCTION, text: TextBox::FULL },
        points: &POINTS_SYSTEM_FUNCTION_TQM,
    },
    MasterSpec {
        identity: (456, 23),
        more: &MORE_FABRICATION_TQM,
        id: "tqm.fabrication",
        name: names::in_table(&NAMES, "tqm.fabrication"),
        width: 5.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Paths { paths: &figures::MARK_CIRCLE, text: TextBox::FULL },
        points: &POINTS_EVENT_EPC,
    },
    MasterSpec {
        identity: (456, 24),
        more: &MORE_MOVE_TQM,
        id: "tqm.move",
        name: names::in_table(&NAMES, "tqm.move"),
        width: 5.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Paths { paths: &figures::MARK_ARROW, text: TextBox::FULL },
        points: &POINTS_MANUAL_FILE_AUD,
    },
    MasterSpec {
        identity: (456, 25),
        more: &MORE_STORE_TQM,
        id: "tqm.store",
        name: names::in_table(&NAMES, "tqm.store"),
        width: 5.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Paths { paths: &figures::MARK_TRIANGLE, text: TextBox::FULL },
        points: &POINTS_STORAGE_TQM,
    },
    MasterSpec {
        identity: (456, 26),
        more: &MORE_INSPECTION_TQM,
        id: "tqm.inspection",
        name: names::in_table(&NAMES, "tqm.inspection"),
        width: 5.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Paths { paths: &figures::MARK_SQUARE, text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (456, 27),
        more: &MORE_SELECTABLE_PROCESS_TQM,
        id: "tqm.selectable-process",
        name: names::in_table(&NAMES, "tqm.selectable-process"),
        width: 65.0 / 25.4,
        height: 13.0 / 25.4,
        outline: Outline::Paths { paths: &figures::SELECTABLE, text: TextBox::FULL },
        points: &POINTS_SELECTABLE_PROCESS_TQM,
    },
    MasterSpec {
        identity: (456, 28),
        more: &MORE_WORK_FLOW_LOOP_1_TQM,
        id: "tqm.work-flow-loop-1",
        name: names::in_table(&NAMES, "tqm.work-flow-loop-1"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::LOOP_TOP, text: TextBox::FULL },
        points: &POINTS_WORK_FLOW_LOOP_1_TQM,
    },
    MasterSpec {
        identity: (456, 29),
        more: &MORE_WORK_FLOW_LOOP_2_TQM,
        id: "tqm.work-flow-loop-2",
        name: names::in_table(&NAMES, "tqm.work-flow-loop-2"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::LOOP_CORNER, text: TextBox::FULL },
        points: &POINTS_WORK_FLOW_LOOP_2_TQM,
    },
    MasterSpec {
        identity: (456, 30),
        more: &MORE_FEEDBACK_ARROW_TQM,
        id: "tqm.feedback-arrow",
        name: names::in_table(&NAMES, "tqm.feedback-arrow"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::FEEDBACK, text: TextBox::FULL },
        points: &POINTS_STORAGE_TQM,
    },
    MasterSpec {
        identity: (456, 31),
        more: &MORE_CONNECTOR_TQM_TQM,
        id: "tqm.connector-tqm",
        name: names::in_table(&NAMES, "tqm.connector-tqm"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_OPERATION_TQM,
    },
    MasterSpec {
        identity: (456, 32),
        more: &MORE_OFF_PAGE_REFERENCE_TQM,
        id: "tqm.off-page-reference",
        name: names::in_table(&NAMES, "tqm.off-page-reference"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::OFF_PAGE, text: TextBox::FULL },
        points: &POINTS_XOR_EPC,
    },
    MasterSpec {
        identity: (456, 33),
        more: &MORE_X_FUNCTION_VERT_TQM,
        id: "tqm.x-function-vert",
        name: names::in_table(&NAMES, "tqm.x-function-vert"),
        width: 150.0 / 25.4,
        height: 130.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CROSS_FUNCTION, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (456, 34),
        more: &MORE_X_FUNCTION_HORIZ_TQM,
        id: "tqm.x-function-horiz",
        name: names::in_table(&NAMES, "tqm.x-function-horiz"),
        width: 150.0 / 25.4,
        height: 130.0 / 25.4,
        outline: Outline::Paths { paths: &figures::CROSS_FUNCTION, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (456, 35),
        more: &MORE_FORCE_FIELD_ANALYSIS_TQM,
        id: "tqm.force-field-analysis",
        name: names::in_table(&NAMES, "tqm.force-field-analysis"),
        width: 140.0 / 25.4,
        height: 180.0 / 25.4,
        outline: Outline::Paths { paths: &figures::FORCE_FIELD, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (456, 36),
        more: &MORE_EFFECT_TQM,
        id: "tqm.effect",
        name: names::in_table(&NAMES, "tqm.effect"),
        width: 125.0 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (456, 37),
        more: &MORE_CATEGORY_TQM,
        id: "tqm.category",
        name: names::in_table(&NAMES, "tqm.category"),
        width: 40.311 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &POINTS_CATEGORY_1_CAE,
    },
    MasterSpec {
        identity: (456, 38),
        more: &MORE_CAUSE_1_TQM,
        id: "tqm.cause-1",
        name: names::in_table(&NAMES, "tqm.cause-1"),
        width: 12.806 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (456, 39),
        more: &MORE_CAUSE_2_TQM,
        id: "tqm.cause-2",
        name: names::in_table(&NAMES, "tqm.cause-2"),
        width: 12.806 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (456, 40),
        more: &MORE_CAUSE_3_TQM,
        id: "tqm.cause-3",
        name: names::in_table(&NAMES, "tqm.cause-3"),
        width: 12.806 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 4, 1, 0.24), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (456, 41),
        more: &MORE_FISH_FRAME_TQM,
        id: "tqm.fish-frame",
        name: names::in_table(&NAMES, "tqm.fish-frame"),
        width: 250.0 / 25.4,
        height: 180.0 / 25.4,
        outline: Outline::Paths { paths: &figures::FISH, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (456, 42),
        more: &MORE_DYNAMIC_CONNECTOR_TQM,
        id: "tqm.dynamic-connector",
        name: names::in_table(&NAMES, "tqm.dynamic-connector"),
        width: 42.426 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Connector(lines::routed(0, 0, 0.75, false)),
        points: &[],
    },
    MasterSpec {
        identity: (456, 43),
        more: &MORE_LINE_CONNECTOR_TQM,
        id: "tqm.line-connector",
        name: names::in_table(&NAMES, "tqm.line-connector"),
        width: 25.0 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.75), paths: &lines::STRAIGHT },
        points: &POINTS_LINE_CONNECTOR_TQM,
    },
    MasterSpec {
        identity: (456, 44),
        more: &MORE_LINE_CURVE_CONNECTOR_TQM,
        id: "tqm.line-curve-connector",
        name: names::in_table(&NAMES, "tqm.line-curve-connector"),
        width: 35.355 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.75), paths: &lines::LINE_CURVE },
        points: &POINTS_LINE_CURVE_CONNECTOR_TQM,
    },
    MasterSpec {
        identity: (456, 45),
        more: &MORE_RESULT_TQM,
        id: "tqm.result",
        name: names::in_table(&NAMES, "tqm.result"),
        width: 20.828 / 25.4,
        height: 20.828 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.75), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (456, 46),
        more: &MORE_NO_RESULT_TQM,
        id: "tqm.no-result",
        name: names::in_table(&NAMES, "tqm.no-result"),
        width: 28.499 / 25.4,
        height: 5.00126 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.75), paths: &lines::STRAIGHT },
        points: &[],
    },
    MasterSpec {
        identity: (456, 47),
        more: &MORE_BRANCH_RETURN_TQM,
        id: "tqm.branch-return",
        name: names::in_table(&NAMES, "tqm.branch-return"),
        width: 50.0 / 25.4,
        height: 9.99998 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.24), paths: &lines::BRANCH_RETURN },
        points: &POINTS_BRANCH_RETURN_TQM,
    },
    MasterSpec {
        identity: (456, 48),
        more: &MORE_BRANCH_NO_RETURN_TQM,
        id: "tqm.branch-no-return",
        name: names::in_table(&NAMES, "tqm.branch-no-return"),
        width: 50.0 / 25.4,
        height: 9.99998 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.24), paths: &lines::BRANCH_NO_RETURN },
        points: &POINTS_BRANCH_RETURN_TQM,
    },
    MasterSpec {
        identity: (456, 49),
        more: &MORE_INTERRUPT_TQM,
        id: "tqm.interrupt",
        name: names::in_table(&NAMES, "tqm.interrupt"),
        width: 50.0 / 25.4,
        height: 9.99998 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.24), paths: &lines::INTERRUPT },
        points: &POINTS_BRANCH_RETURN_TQM,
    },
    MasterSpec {
        identity: (456, 50),
        more: &MORE_EXTERNAL_CONTROL_TQM,
        id: "tqm.external-control",
        name: names::in_table(&NAMES, "tqm.external-control"),
        width: 50.0 / 25.4,
        height: 9.99998 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.24), paths: &lines::EXTERNAL_CONTROL },
        points: &POINTS_BRANCH_RETURN_TQM,
    },
    MasterSpec {
        identity: (456, 51),
        more: &MORE_REFINEMENT_TQM,
        id: "tqm.refinement",
        name: names::in_table(&NAMES, "tqm.refinement"),
        width: 50.0 / 25.4,
        height: 9.99998 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.24), paths: &lines::REFINEMENT },
        points: &[],
    },
    MasterSpec {
        identity: (456, 52),
        more: &MORE_TEXT_BLOCK_8PT_TQM,
        id: "tqm.text-block-8pt",
        name: names::in_table(&NAMES, "tqm.text-block-8pt"),
        width: 22.5 / 25.4,
        height: 7.5 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &[],
    },
];
pub(super) static VALUE_STREAM: [MasterSpec; 30] = [
    MasterSpec {
        identity: (457, 1),
        more: &MORE_PROCESS_VSM,
        id: "value-stream.process",
        name: names::in_table(&NAMES, "value-stream.process"),
        width: 40.0 / 25.4,
        height: 25.0 / 25.4,
        outline: Outline::Paths { paths: &figures::VSM_PROCESS, text: TextBox::FULL },
        points: &POINTS_PROCESS_VSM,
    },
    MasterSpec {
        identity: (457, 2),
        more: &MORE_CUSTOMER_SUPPLIER_VSM,
        id: "value-stream.customer-supplier",
        name: names::in_table(&NAMES, "value-stream.customer-supplier"),
        width: 45.0 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Paths { paths: &figures::FACTORY, text: TextBox::FULL },
        points: &POINTS_CUSTOMER_SUPPLIER_VSM,
    },
    MasterSpec {
        identity: (457, 3),
        more: &MORE_PRODUCTION_CONTROL_VSM,
        id: "value-stream.production-control",
        name: names::in_table(&NAMES, "value-stream.production-control"),
        width: 45.0 / 25.4,
        height: 25.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PRODUCTION_CONTROL, text: TextBox::FULL },
        points: &POINTS_PRODUCTION_CONTROL_VSM,
    },
    MasterSpec {
        identity: (457, 4),
        more: &MORE_DATA_TABLE_VSM,
        id: "value-stream.data-table",
        name: names::in_table(&NAMES, "value-stream.data-table"),
        width: 30.0 / 25.4,
        height: 25.0 / 25.4,
        outline: Outline::Paths { paths: &figures::DATA_TABLE, text: TextBox::FULL },
        points: &POINTS_PROCESS_VSM,
    },
    MasterSpec {
        identity: (457, 5),
        more: &MORE_VSM_VSM,
        id: "value-stream.vsm",
        name: names::in_table(&NAMES, "value-stream.vsm"),
        width: 12.7 / 25.4,
        height: 3.175 / 25.4,
        outline: Outline::Paths { paths: &figures::BARS_BLOCK, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (457, 6),
        more: &MORE_INVENTORY_VSM,
        id: "value-stream.inventory",
        name: names::in_table(&NAMES, "value-stream.inventory"),
        width: 20.0 / 25.4,
        height: 12.5 / 25.4,
        outline: Outline::Paths { paths: &figures::INVENTORY, text: TextBox::FULL },
        points: &POINTS_INVENTORY_VSM,
    },
    MasterSpec {
        identity: (457, 7),
        more: &MORE_PUSH_ARROW_VSM,
        id: "value-stream.push-arrow",
        name: names::in_table(&NAMES, "value-stream.push-arrow"),
        width: 40.0 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 2, 254, 10.0), paths: &lines::STRIPED_ARROW },
        points: &POINTS_PUSH_ARROW_VSM,
    },
    MasterSpec {
        identity: (457, 8),
        more: &MORE_SHIPMENT_ARROW_VSM,
        id: "value-stream.shipment-arrow",
        name: names::in_table(&NAMES, "value-stream.shipment-arrow"),
        width: 40.0 / 25.4,
        height: 12.7 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.24), paths: &lines::HOLLOW_ARROW },
        points: &POINTS_SHIPMENT_ARROW_VSM,
    },
    MasterSpec {
        identity: (457, 9),
        more: &MORE_SHIPMENT_TRUCK_VSM,
        id: "value-stream.shipment-truck",
        name: names::in_table(&NAMES, "value-stream.shipment-truck"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Paths { paths: &figures::TRUCK, text: TextBox::FULL },
        points: &POINTS_CONFIGURATION_MANAGEMENT_DATABASE_ITS,
    },
    MasterSpec {
        identity: (457, 10),
        more: &MORE_SUPERMARKET_VSM,
        id: "value-stream.supermarket",
        name: names::in_table(&NAMES, "value-stream.supermarket"),
        width: 12.5 / 25.4,
        height: 30.0 / 25.4,
        outline: Outline::Paths { paths: &figures::SUPERMARKET, text: TextBox::FULL },
        points: &POINTS_PROCESS_VSM,
    },
    MasterSpec {
        identity: (457, 11),
        more: &MORE_SAFETY_BUFFER_STOCK_VSM,
        id: "value-stream.safety-buffer-stock",
        name: names::in_table(&NAMES, "value-stream.safety-buffer-stock"),
        width: 12.5 / 25.4,
        height: 25.0 / 25.4,
        outline: Outline::Paths { paths: &figures::STACK, text: TextBox::FULL },
        points: &POINTS_PROCESS_VSM,
    },
    MasterSpec {
        identity: (457, 12),
        more: &MORE_FIFO_LANE_VSM,
        id: "value-stream.fifo-lane",
        name: names::in_table(&NAMES, "value-stream.fifo-lane"),
        width: 25.0 / 25.4,
        height: 5.00126 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 1.2), paths: &lines::FIFO },
        points: &[],
    },
    MasterSpec {
        identity: (457, 13),
        more: &MORE_PULL_ARROW_1_VSM,
        id: "value-stream.pull-arrow-1",
        name: names::in_table(&NAMES, "value-stream.pull-arrow-1"),
        width: 25.0 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 2, 23, 2.16), paths: &lines::BOW },
        points: &[],
    },
    MasterSpec {
        identity: (457, 14),
        more: &MORE_PULL_ARROW_2_VSM,
        id: "value-stream.pull-arrow-2",
        name: names::in_table(&NAMES, "value-stream.pull-arrow-2"),
        width: 35.355 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 2, 23, 2.16), paths: &lines::CORNER },
        points: &[],
    },
    MasterSpec {
        identity: (457, 15),
        more: &MORE_PULL_ARROW_3_VSM,
        id: "value-stream.pull-arrow-3",
        name: names::in_table(&NAMES, "value-stream.pull-arrow-3"),
        width: 12.5 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 2, 23, 2.16), paths: &lines::TURN_BACK },
        points: &[],
    },
    MasterSpec {
        identity: (457, 16),
        more: &MORE_PULL_ARROW_4_VSM,
        id: "value-stream.pull-arrow-4",
        name: names::in_table(&NAMES, "value-stream.pull-arrow-4"),
        width: 17.678 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 2, 23, 2.16), paths: &lines::CORNER },
        points: &[],
    },
    MasterSpec {
        identity: (457, 17),
        more: &MORE_PHYSICAL_PULL_VSM,
        id: "value-stream.physical-pull",
        name: names::in_table(&NAMES, "value-stream.physical-pull"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PHYSICAL_PULL, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (457, 18),
        more: &MORE_SEQUENCED_PULL_BALL_VSM,
        id: "value-stream.sequenced-pull-ball",
        name: names::in_table(&NAMES, "value-stream.sequenced-pull-ball"),
        width: 6.0 / 25.4,
        height: 6.0 / 25.4,
        outline: Outline::Paths { paths: &figures::PULL_BALL, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (457, 19),
        more: &MORE_LOAD_LEVELING_VSM,
        id: "value-stream.load-leveling",
        name: names::in_table(&NAMES, "value-stream.load-leveling"),
        width: 20.0 / 25.4,
        height: 6.0 / 25.4,
        outline: Outline::Paths { paths: &figures::LOAD_LEVELING, text: TextBox::FULL },
        points: &POINTS_PROCESS_VSM,
    },
    MasterSpec {
        identity: (457, 20),
        more: &MORE_MANUAL_INFORMATION_VSM,
        id: "value-stream.manual-information",
        name: names::in_table(&NAMES, "value-stream.manual-information"),
        width: 25.0 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 2, 1, 2.16), paths: &lines::BOW },
        points: &[],
    },
    MasterSpec {
        identity: (457, 21),
        more: &MORE_ELECTRONIC_INFORMATION_VSM,
        id: "value-stream.electronic-information",
        name: names::in_table(&NAMES, "value-stream.electronic-information"),
        width: 25.0 / 25.4,
        height: 6.35 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 2, 1, 2.16), paths: &lines::ZIGZAG },
        points: &[],
    },
    MasterSpec {
        identity: (457, 22),
        more: &MORE_PRODUCTION_KANBAN_VSM,
        id: "value-stream.production-kanban",
        name: names::in_table(&NAMES, "value-stream.production-kanban"),
        width: 20.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::KANBAN, text: TextBox::FULL },
        points: &POINTS_PROCESS_VSM,
    },
    MasterSpec {
        identity: (457, 23),
        more: &MORE_WITHDRAWAL_KANBAN_VSM,
        id: "value-stream.withdrawal-kanban",
        name: names::in_table(&NAMES, "value-stream.withdrawal-kanban"),
        width: 20.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::WITHDRAWAL, text: TextBox::FULL },
        points: &POINTS_PROCESS_VSM,
    },
    MasterSpec {
        identity: (457, 24),
        more: &MORE_BATCH_KANBAN_VSM,
        id: "value-stream.batch-kanban",
        name: names::in_table(&NAMES, "value-stream.batch-kanban"),
        width: 20.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::BATCH_KANBAN, text: TextBox::FULL },
        points: &POINTS_BATCH_KANBAN_VSM,
    },
    MasterSpec {
        identity: (457, 25),
        more: &MORE_BATCH_WITHDRAWAL_KANBAN_VSM,
        id: "value-stream.batch-withdrawal-kanban",
        name: names::in_table(&NAMES, "value-stream.batch-withdrawal-kanban"),
        width: 20.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::BATCH_WITHDRAWAL, text: TextBox::FULL },
        points: &POINTS_BATCH_WITHDRAWAL_KANBAN_VSM,
    },
    MasterSpec {
        identity: (457, 26),
        more: &MORE_SIGNAL_KANBAN_VSM,
        id: "value-stream.signal-kanban",
        name: names::in_table(&NAMES, "value-stream.signal-kanban"),
        width: 20.0 / 25.4,
        height: 12.5 / 25.4,
        outline: Outline::Paths { paths: &figures::TRIANGLE_DOWN, text: TextBox::FULL },
        points: &POINTS_SIGNAL_KANBAN_VSM,
    },
    MasterSpec {
        identity: (457, 27),
        more: &MORE_KANBAN_POST_VSM,
        id: "value-stream.kanban-post",
        name: names::in_table(&NAMES, "value-stream.kanban-post"),
        width: 25.0 / 25.4,
        height: 22.5 / 25.4,
        outline: Outline::Paths { paths: &figures::KANBAN_POST, text: TextBox::FULL },
        points: &POINTS_EVENT_FTA,
    },
    MasterSpec {
        identity: (457, 28),
        more: &MORE_TIMELINE_SEGMENT_VSM,
        id: "value-stream.timeline-segment",
        name: names::in_table(&NAMES, "value-stream.timeline-segment"),
        width: 70.0 / 25.4,
        height: 20.0 / 25.4,
        outline: Outline::Paths { paths: &figures::TIMELINE, text: TextBox::FULL },
        points: &POINTS_TIMELINE_SEGMENT_VSM,
    },
    MasterSpec {
        identity: (457, 29),
        more: &MORE_TIMELINE_TOTAL_VSM,
        id: "value-stream.timeline-total",
        name: names::in_table(&NAMES, "value-stream.timeline-total"),
        width: 65.0 / 25.4,
        height: 20.0 / 25.4,
        outline: Outline::Paths { paths: &figures::TIMELINE_TOTAL, text: TextBox::FULL },
        points: &POINTS_TIMELINE_TOTAL_VSM,
    },
    MasterSpec {
        identity: (457, 30),
        more: &MORE_KAIZEN_BURST_VSM,
        id: "value-stream.kaizen-burst",
        name: names::in_table(&NAMES, "value-stream.kaizen-burst"),
        width: 45.0 / 25.4,
        height: 20.0 / 25.4,
        outline: Outline::Paths { paths: &figures::BURST, text: TextBox::FULL },
        points: &[],
    },
];
pub(super) static WORK_FLOW_DIAGRAM: [MasterSpec; 42] = [
    MasterSpec {
        identity: (458, 1),
        more: &MORE_ACCOUNTING_WFD,
        id: "work-flow-diagram.accounting",
        name: names::in_table(&NAMES, "work-flow-diagram.accounting"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_ORGANIZATION_FUNCTION_TQM,
    },
    MasterSpec {
        identity: (458, 2),
        more: &MORE_ACCOUNTS_PAYABLE_WFD,
        id: "work-flow-diagram.accounts-payable",
        name: names::in_table(&NAMES, "work-flow-diagram.accounts-payable"),
        width: 25.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_ACCOUNTS_PAYABLE_WFD,
    },
    MasterSpec {
        identity: (458, 3),
        more: &MORE_ACCOUNTS_RECEIVABLE_WFD,
        id: "work-flow-diagram.accounts-receivable",
        name: names::in_table(&NAMES, "work-flow-diagram.accounts-receivable"),
        width: 25.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_ACCOUNTS_PAYABLE_WFD,
    },
    MasterSpec {
        identity: (458, 4),
        more: &MORE_BANK_WFD,
        id: "work-flow-diagram.bank",
        name: names::in_table(&NAMES, "work-flow-diagram.bank"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_DIVIDED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (458, 5),
        more: &MORE_FINANCE_WFD,
        id: "work-flow-diagram.finance",
        name: names::in_table(&NAMES, "work-flow-diagram.finance"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_ORGANIZATION_FUNCTION_TQM,
    },
    MasterSpec {
        identity: (458, 6),
        more: &MORE_PAYROLL_WFD,
        id: "work-flow-diagram.payroll",
        name: names::in_table(&NAMES, "work-flow-diagram.payroll"),
        width: 25.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 7),
        more: &MORE_TREASURER_WFD,
        id: "work-flow-diagram.treasurer",
        name: names::in_table(&NAMES, "work-flow-diagram.treasurer"),
        width: 10.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 8),
        more: &MORE_BOARD_OF_DIRECTORS_WFD,
        id: "work-flow-diagram.board-of-directors",
        name: names::in_table(&NAMES, "work-flow-diagram.board-of-directors"),
        width: 30.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 9),
        more: &MORE_MANAGEMENT_WFD,
        id: "work-flow-diagram.management",
        name: names::in_table(&NAMES, "work-flow-diagram.management"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 10),
        more: &MORE_LEGAL_DEPARTMENT_WFD,
        id: "work-flow-diagram.legal-department",
        name: names::in_table(&NAMES, "work-flow-diagram.legal-department"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 11),
        more: &MORE_QUALITY_ASSURANCE_WFD,
        id: "work-flow-diagram.quality-assurance",
        name: names::in_table(&NAMES, "work-flow-diagram.quality-assurance"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 12),
        more: &MORE_RESEARCH_AND_DEVELOPMENT_WFD,
        id: "work-flow-diagram.research-and-development",
        name: names::in_table(&NAMES, "work-flow-diagram.research-and-development"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_ORGANIZATION_FUNCTION_TQM,
    },
    MasterSpec {
        identity: (458, 13),
        more: &MORE_MARKETING_WFD,
        id: "work-flow-diagram.marketing",
        name: names::in_table(&NAMES, "work-flow-diagram.marketing"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 14),
        more: &MORE_SALES_PR_WFD,
        id: "work-flow-diagram.sales-pr",
        name: names::in_table(&NAMES, "work-flow-diagram.sales-pr"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 15),
        more: &MORE_INTERNATIONAL_DIVISION_WFD,
        id: "work-flow-diagram.international-division",
        name: names::in_table(&NAMES, "work-flow-diagram.international-division"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 16),
        more: &MORE_INTERNATIONAL_MARKETING_WFD,
        id: "work-flow-diagram.international-marketing",
        name: names::in_table(&NAMES, "work-flow-diagram.international-marketing"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 17),
        more: &MORE_INTERNATIONAL_SALES_WFD,
        id: "work-flow-diagram.international-sales",
        name: names::in_table(&NAMES, "work-flow-diagram.international-sales"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 18),
        more: &MORE_CUSTOMER_SERVICE_WFD,
        id: "work-flow-diagram.customer-service",
        name: names::in_table(&NAMES, "work-flow-diagram.customer-service"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 19),
        more: &MORE_MANUFACTURING_WFD,
        id: "work-flow-diagram.manufacturing",
        name: names::in_table(&NAMES, "work-flow-diagram.manufacturing"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_ACCOUNTS_PAYABLE_WFD,
    },
    MasterSpec {
        identity: (458, 20),
        more: &MORE_INVENTORY_WFD,
        id: "work-flow-diagram.inventory",
        name: names::in_table(&NAMES, "work-flow-diagram.inventory"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 21),
        more: &MORE_WAREHOUSE_WFD,
        id: "work-flow-diagram.warehouse",
        name: names::in_table(&NAMES, "work-flow-diagram.warehouse"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_DECISION_AUD,
    },
    MasterSpec {
        identity: (458, 22),
        more: &MORE_DISTRIBUTION_WFD,
        id: "work-flow-diagram.distribution",
        name: names::in_table(&NAMES, "work-flow-diagram.distribution"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 23),
        more: &MORE_SHIPPING_WFD,
        id: "work-flow-diagram.shipping",
        name: names::in_table(&NAMES, "work-flow-diagram.shipping"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 24),
        more: &MORE_RECEIVING_WFD,
        id: "work-flow-diagram.receiving",
        name: names::in_table(&NAMES, "work-flow-diagram.receiving"),
        width: 10.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 25),
        more: &MORE_PACKAGING_WFD,
        id: "work-flow-diagram.packaging",
        name: names::in_table(&NAMES, "work-flow-diagram.packaging"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 26),
        more: &MORE_PURCHASING_WFD,
        id: "work-flow-diagram.purchasing",
        name: names::in_table(&NAMES, "work-flow-diagram.purchasing"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 27),
        more: &MORE_SUPPLIERS_WFD,
        id: "work-flow-diagram.suppliers",
        name: names::in_table(&NAMES, "work-flow-diagram.suppliers"),
        width: 25.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 28),
        more: &MORE_MOTORPOOL_WFD,
        id: "work-flow-diagram.motorpool",
        name: names::in_table(&NAMES, "work-flow-diagram.motorpool"),
        width: 25.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 29),
        more: &MORE_COPY_CENTER_WFD,
        id: "work-flow-diagram.copy-center",
        name: names::in_table(&NAMES, "work-flow-diagram.copy-center"),
        width: 20.0 / 25.4,
        height: 25.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 30),
        more: &MORE_MAILROOM_1_WFD,
        id: "work-flow-diagram.mailroom-1",
        name: names::in_table(&NAMES, "work-flow-diagram.mailroom-1"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 31),
        more: &MORE_MAILROOM_2_WFD,
        id: "work-flow-diagram.mailroom-2",
        name: names::in_table(&NAMES, "work-flow-diagram.mailroom-2"),
        width: 25.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 32),
        more: &MORE_PUBLICATIONS_WFD,
        id: "work-flow-diagram.publications",
        name: names::in_table(&NAMES, "work-flow-diagram.publications"),
        width: 7.5 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_DATABASE_AUD,
    },
    MasterSpec {
        identity: (458, 33),
        more: &MORE_RECEPTION_WFD,
        id: "work-flow-diagram.reception",
        name: names::in_table(&NAMES, "work-flow-diagram.reception"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 34),
        more: &MORE_TELECOM_WFD,
        id: "work-flow-diagram.telecom",
        name: names::in_table(&NAMES, "work-flow-diagram.telecom"),
        width: 25.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_DATABASE_AUD,
    },
    MasterSpec {
        identity: (458, 35),
        more: &MORE_INFORMATION_SYSTEMS_WFD,
        id: "work-flow-diagram.information-systems",
        name: names::in_table(&NAMES, "work-flow-diagram.information-systems"),
        width: 20.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 36),
        more: &MORE_PERSON_1_WFD,
        id: "work-flow-diagram.person-1",
        name: names::in_table(&NAMES, "work-flow-diagram.person-1"),
        width: 7.5 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 37),
        more: &MORE_PERSON_2_WFD,
        id: "work-flow-diagram.person-2",
        name: names::in_table(&NAMES, "work-flow-diagram.person-2"),
        width: 10.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 38),
        more: &MORE_PERSONNEL_STAFF_WFD,
        id: "work-flow-diagram.personnel-staff",
        name: names::in_table(&NAMES, "work-flow-diagram.personnel-staff"),
        width: 15.0 / 25.4,
        height: 15.0 / 25.4,
        outline: Outline::Group { members: &[], text: TextBox::FULL },
        points: &POINTS_FUNCTION_EPC,
    },
    MasterSpec {
        identity: (458, 39),
        more: &MORE_DYNAMIC_CONNECTOR_WFD,
        id: "work-flow-diagram.dynamic-connector",
        name: names::in_table(&NAMES, "work-flow-diagram.dynamic-connector"),
        width: 42.426 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Connector(lines::routed(0, 0, 0.75, false)),
        points: &[],
    },
    MasterSpec {
        identity: (458, 40),
        more: &MORE_LINE_CURVE_CONNECTOR_WFD,
        id: "work-flow-diagram.line-curve-connector",
        name: names::in_table(&NAMES, "work-flow-diagram.line-curve-connector"),
        width: 28.284 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Fixed1D { look: lines::look(0, 0, 1, 0.75), paths: &lines::LINE_CURVE },
        points: &POINTS_LINE_CURVE_CONNECTOR_TQM,
    },
    MasterSpec {
        identity: (458, 41),
        more: &MORE_ON_PAGE_REFERENCE_WFD,
        id: "work-flow-diagram.on-page-reference",
        name: names::in_table(&NAMES, "work-flow-diagram.on-page-reference"),
        width: 10.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::ELLIPSE, text: TextBox::FULL },
        points: &POINTS_TAGGED_PROCESS_AUD,
    },
    MasterSpec {
        identity: (458, 42),
        more: &MORE_OFF_PAGE_REFERENCE_WFD,
        id: "work-flow-diagram.off-page-reference",
        name: names::in_table(&NAMES, "work-flow-diagram.off-page-reference"),
        width: 12.5 / 25.4,
        height: 12.5 / 25.4,
        outline: Outline::Paths { paths: &figures::OFF_PAGE, text: TextBox::FULL },
        points: &POINTS_XOR_EPC,
    },
];
pub(super) static DRILL_DOWN: [MasterSpec; 5] = [
    MasterSpec {
        identity: (459, 1),
        more: &MORE_PIVOT_NODE_DRL,
        id: "drill-down.pivot-node",
        name: names::in_table(&NAMES, "drill-down.pivot-node"),
        width: 28.575 / 25.4,
        height: 17.462 / 25.4,
        outline: Outline::Paths { paths: &figures::NODE, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (459, 2),
        more: &MORE_PIVOT_BREAKDOWN_DRL,
        id: "drill-down.pivot-breakdown",
        name: names::in_table(&NAMES, "drill-down.pivot-breakdown"),
        width: 5.644 / 25.4,
        height: 4.233 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &[],
    },
    MasterSpec {
        identity: (459, 3),
        more: &MORE_PIVOT_TITLE_DRL,
        id: "drill-down.pivot-title",
        name: names::in_table(&NAMES, "drill-down.pivot-title"),
        width: 48.0 / 25.4,
        height: 10.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_PIVOT_TITLE_DRL,
    },
    MasterSpec {
        identity: (459, 4),
        more: &MORE_PIVOT_INFO_DRL,
        id: "drill-down.pivot-info",
        name: names::in_table(&NAMES, "drill-down.pivot-info"),
        width: 35.0 / 25.4,
        height: 5.0 / 25.4,
        outline: Outline::Paths { paths: &figures::RECTANGLE, text: TextBox::FULL },
        points: &POINTS_PIVOT_TITLE_DRL,
    },
    MasterSpec {
        identity: (459, 5),
        more: &MORE_PIVOT_CONNECTOR_DRL,
        id: "drill-down.pivot-connector",
        name: names::in_table(&NAMES, "drill-down.pivot-connector"),
        width: 42.426 / 25.4,
        height: 0.0 / 25.4,
        outline: Outline::Connector(lines::routed(0, 0, 0.75, true)),
        points: &[],
    },
];
pub(super) static NAMES: [(&str, &str); 243] = [
    ("compliance.risk", "Risk"),
    ("compliance.control", "Control"),
    ("compliance.assertion", "Assertion"),
    ("compliance.input", "Input"),
    ("compliance.output", "Output"),
    ("compliance.reviewer", "Reviewer"),
    ("compliance.role", "Role"),
    ("epc.event", "Event"),
    ("epc.function", "Function"),
    ("epc.process-path", "Process path"),
    ("epc.xor", "XOR"),
    ("epc.or", "OR"),
    ("epc.and", "AND"),
    ("epc.organizational-unit", "Organizational unit"),
    ("epc.information-material", "Information/ Material"),
    ("epc.main-process", "Main process"),
    ("epc.component", "Component"),
    ("epc.enterprise-area", "Enterprise area"),
    ("epc.process-group", "Process group"),
    ("fault-tree.and-gate", "AND gate"),
    ("fault-tree.or-gate", "OR gate"),
    ("fault-tree.priority-and-gate", "Priority AND gate"),
    ("fault-tree.exclusive-or-gate", "Exclusive OR gate"),
    ("fault-tree.inhibit-gate", "Inhibit gate"),
    ("fault-tree.voting-gate", "Voting gate"),
    ("fault-tree.event", "Event"),
    ("fault-tree.basic-event", "Basic event"),
    ("fault-tree.undeveloped-event", "Undeveloped event"),
    ("fault-tree.house-event", "House event"),
    ("fault-tree.conditional-event", "Conditional event"),
    ("fault-tree.transfer-symbol", "Transfer symbol"),
    ("cause-effect.effect", "Effect"),
    ("cause-effect.fish-frame", "Fish frame"),
    ("cause-effect.category-1", "Category 1"),
    ("cause-effect.category-2", "Category 2"),
    ("cause-effect.primary-cause-1", "Primary cause 1"),
    ("cause-effect.primary-cause-2", "Primary cause 2"),
    ("cause-effect.secondary-cause-1", "Secondary cause 1"),
    ("cause-effect.secondary-cause-2", "Secondary cause 2"),
    ("cause-effect.secondary-cause-3", "Secondary cause 3"),
    ("cause-effect.secondary-cause-4", "Secondary cause 4"),
    ("cause-effect.secondary-cause-5", "Secondary cause 5"),
    ("cause-effect.secondary-cause-6", "Secondary cause 6"),
    ("audit.tagged-process", "Tagged process"),
    ("audit.divided-process", "Divided process"),
    ("audit.lined-shaded-process", "Lined/Shaded process"),
    ("audit.multi-proc-doc", "Multi proc/doc"),
    ("audit.event", "Event"),
    ("audit.divided-event", "Divided event"),
    ("audit.decision", "Decision"),
    ("audit.terminator", "Terminator"),
    ("audit.tagged-document", "Tagged document"),
    ("audit.lined-document", "Lined document"),
    ("audit.multi-document", "Multi document"),
    ("audit.i-o", "I/O"),
    ("audit.manual-input", "Manual input"),
    ("audit.manual-operation", "Manual operation"),
    ("audit.display", "Display"),
    ("audit.data-transmission", "Data transmission"),
    ("audit.database", "Database"),
    ("audit.disk-storage", "Disk storage"),
    ("audit.magnetic-tape", "Magnetic tape"),
    ("audit.manual-file", "Manual file"),
    ("audit.diskette-1", "Diskette 1"),
    ("audit.diskette-2", "Diskette 2"),
    ("audit.check-1-audit", "Check 1 (audit)"),
    ("audit.check-2-audit", "Check 2 (audit)"),
    ("audit.compare-1", "Compare 1"),
    ("audit.compare-2", "Compare 2"),
    ("audit.reference-point", "Reference point"),
    ("audit.on-page-reference", "On-page reference"),
    ("audit.off-page-reference", "Off-page reference"),
    ("audit.title-block", "Title block"),
    ("audit.note-block", "Note block"),
    ("it-service.person", "Person"),
    ("it-service.service-desk", "Service desk"),
    ("it-service.committee", "Committee"),
    ("it-service.department", "Department"),
    ("it-service.vendor", "Vendor"),
    ("it-service.incident", "Incident"),
    ("it-service.service-request", "Service request"),
    ("it-service.request-for-change", "Request for change"),
    ("it-service.agreement", "Agreement"),
    ("it-service.configuration-management-database", "Configuration management database"),
    ("it-service.knowledge-base", "Knowledge base"),
    ("process-improvement.process", "Process"),
    ("process-improvement.decision", "Decision"),
    ("process-improvement.subprocess", "Subprocess"),
    ("process-improvement.start-end", "Start/End"),
    ("process-improvement.document", "Document"),
    ("process-improvement.data", "Data"),
    ("process-improvement.database", "Database"),
    ("process-improvement.external-data", "External Data"),
    ("process-improvement.custom-1", "Custom 1"),
    ("process-improvement.custom-2", "Custom 2"),
    ("process-improvement.custom-3", "Custom 3"),
    ("process-improvement.custom-4", "Custom 4"),
    ("process-improvement.on-page-reference", "On-page reference"),
    ("process-improvement.off-page-reference", "Off-page reference"),
    ("process-improvement.dynamic-connector", "Dynamic connector"),
    ("house-of-quality.complete", "Complete"),
    ("house-of-quality.matrix", "Matrix"),
    ("house-of-quality.rows-and-columns", "Rows and columns"),
    ("house-of-quality.row-block", "Row block"),
    ("house-of-quality.column-block", "Column block"),
    ("house-of-quality.row-labels", "Row labels"),
    ("house-of-quality.column-labels", "Column labels"),
    ("house-of-quality.columns-slanted", "Columns slanted"),
    ("house-of-quality.correlation-matrix", "Correlation matrix"),
    ("house-of-quality.row", "Row"),
    ("house-of-quality.column", "Column"),
    ("house-of-quality.ratings", "Ratings"),
    ("house-of-quality.value", "Value"),
    ("house-of-quality.correlations", "Correlations"),
    ("tqm.operation", "Operation"),
    ("tqm.operation-inspection", "Operation/ inspection"),
    ("tqm.inspection-measurement", "Inspection/ measurement"),
    ("tqm.transportation", "Transportation"),
    ("tqm.storage", "Storage"),
    ("tqm.inbound-goods", "Inbound goods"),
    ("tqm.delay", "Delay"),
    ("tqm.issue", "Issue"),
    ("tqm.connected-issues", "Connected issues"),
    ("tqm.procedure", "Procedure"),
    ("tqm.organization-function", "Organization function"),
    ("tqm.2-part-function", "2-part function"),
    ("tqm.external-organization", "External organization"),
    ("tqm.external-process", "External process"),
    ("tqm.metric", "Metric"),
    ("tqm.2-part-metric", "2-part metric"),
    ("tqm.decision-1-tqm", "Decision 1 (TQM)"),
    ("tqm.decision-2-tqm", "Decision 2 (TQM)"),
    ("tqm.multi-in-out-decision", "Multi in/out decision"),
    ("tqm.system-database", "System database"),
    ("tqm.system-support", "System support"),
    ("tqm.system-function", "System function"),
    ("tqm.fabrication", "Fabrication"),
    ("tqm.move", "Move"),
    ("tqm.store", "Store"),
    ("tqm.inspection", "Inspection"),
    ("tqm.selectable-process", "Selectable process"),
    ("tqm.work-flow-loop-1", "Work flow loop 1"),
    ("tqm.work-flow-loop-2", "Work flow loop 2"),
    ("tqm.feedback-arrow", "Feedback arrow"),
    ("tqm.connector-tqm", "Connector (TQM)"),
    ("tqm.off-page-reference", "Off-page reference"),
    ("tqm.x-function-vert", "X-function - vert"),
    ("tqm.x-function-horiz", "X-function - horiz"),
    ("tqm.force-field-analysis", "Force-field analysis"),
    ("tqm.effect", "Effect"),
    ("tqm.category", "Category"),
    ("tqm.cause-1", "Cause 1"),
    ("tqm.cause-2", "Cause 2"),
    ("tqm.cause-3", "Cause 3"),
    ("tqm.fish-frame", "Fish frame"),
    ("tqm.dynamic-connector", "Dynamic connector"),
    ("tqm.line-connector", "Line connector"),
    ("tqm.line-curve-connector", "Line-curve connector"),
    ("tqm.result", "Result"),
    ("tqm.no-result", "No result"),
    ("tqm.branch-return", "Branch: return"),
    ("tqm.branch-no-return", "Branch: no return"),
    ("tqm.interrupt", "Interrupt"),
    ("tqm.external-control", "External control"),
    ("tqm.refinement", "Refinement"),
    ("tqm.text-block-8pt", "Text block 8pt"),
    ("value-stream.process", "Process"),
    ("value-stream.customer-supplier", "Customer/Supplier"),
    ("value-stream.production-control", "Production control"),
    ("value-stream.data-table", "Data table"),
    ("value-stream.vsm", "VSM"),
    ("value-stream.inventory", "Inventory"),
    ("value-stream.push-arrow", "Push arrow"),
    ("value-stream.shipment-arrow", "Shipment arrow"),
    ("value-stream.shipment-truck", "Shipment truck"),
    ("value-stream.supermarket", "Supermarket"),
    ("value-stream.safety-buffer-stock", "Safety/Buffer stock"),
    ("value-stream.fifo-lane", "FIFO lane"),
    ("value-stream.pull-arrow-1", "Pull arrow 1"),
    ("value-stream.pull-arrow-2", "Pull arrow 2"),
    ("value-stream.pull-arrow-3", "Pull arrow 3"),
    ("value-stream.pull-arrow-4", "Pull arrow 4"),
    ("value-stream.physical-pull", "Physical pull"),
    ("value-stream.sequenced-pull-ball", "Sequenced pull ball"),
    ("value-stream.load-leveling", "Load leveling"),
    ("value-stream.manual-information", "Manual information"),
    ("value-stream.electronic-information", "Electronic information"),
    ("value-stream.production-kanban", "Production kanban"),
    ("value-stream.withdrawal-kanban", "Withdrawal kanban"),
    ("value-stream.batch-kanban", "Batch kanban"),
    ("value-stream.batch-withdrawal-kanban", "Batch withdrawal kanban"),
    ("value-stream.signal-kanban", "Signal kanban"),
    ("value-stream.kanban-post", "Kanban post"),
    ("value-stream.timeline-segment", "Timeline segment"),
    ("value-stream.timeline-total", "Timeline total"),
    ("value-stream.kaizen-burst", "Kaizen burst"),
    ("work-flow-diagram.accounting", "Accounting"),
    ("work-flow-diagram.accounts-payable", "Accounts payable"),
    ("work-flow-diagram.accounts-receivable", "Accounts receivable"),
    ("work-flow-diagram.bank", "Bank"),
    ("work-flow-diagram.finance", "Finance"),
    ("work-flow-diagram.payroll", "Payroll"),
    ("work-flow-diagram.treasurer", "Treasurer"),
    ("work-flow-diagram.board-of-directors", "Board of directors"),
    ("work-flow-diagram.management", "Management"),
    ("work-flow-diagram.legal-department", "Legal department"),
    ("work-flow-diagram.quality-assurance", "Quality Assurance"),
    ("work-flow-diagram.research-and-development", "Research & Development"),
    ("work-flow-diagram.marketing", "Marketing"),
    ("work-flow-diagram.sales-pr", "Sales/PR"),
    ("work-flow-diagram.international-division", "International division"),
    ("work-flow-diagram.international-marketing", "International marketing"),
    ("work-flow-diagram.international-sales", "International sales"),
    ("work-flow-diagram.customer-service", "Customer service"),
    ("work-flow-diagram.manufacturing", "Manufacturing"),
    ("work-flow-diagram.inventory", "Inventory"),
    ("work-flow-diagram.warehouse", "Warehouse"),
    ("work-flow-diagram.distribution", "Distribution"),
    ("work-flow-diagram.shipping", "Shipping"),
    ("work-flow-diagram.receiving", "Receiving"),
    ("work-flow-diagram.packaging", "Packaging"),
    ("work-flow-diagram.purchasing", "Purchasing"),
    ("work-flow-diagram.suppliers", "Suppliers"),
    ("work-flow-diagram.motorpool", "Motorpool"),
    ("work-flow-diagram.copy-center", "Copy center"),
    ("work-flow-diagram.mailroom-1", "Mailroom 1"),
    ("work-flow-diagram.mailroom-2", "Mailroom 2"),
    ("work-flow-diagram.publications", "Publications"),
    ("work-flow-diagram.reception", "Reception"),
    ("work-flow-diagram.telecom", "Telecom"),
    ("work-flow-diagram.information-systems", "Information systems"),
    ("work-flow-diagram.person-1", "Person 1"),
    ("work-flow-diagram.person-2", "Person 2"),
    ("work-flow-diagram.personnel-staff", "Personnel/ Staff"),
    ("work-flow-diagram.dynamic-connector", "Dynamic connector"),
    ("work-flow-diagram.line-curve-connector", "Line-curve connector"),
    ("work-flow-diagram.on-page-reference", "On-page reference"),
    ("work-flow-diagram.off-page-reference", "Off-page reference"),
    ("drill-down.pivot-node", "Pivot Node"),
    ("drill-down.pivot-breakdown", "Pivot Breakdown"),
    ("drill-down.pivot-title", "Pivot Title"),
    ("drill-down.pivot-info", "Pivot Info"),
    ("drill-down.pivot-connector", "Pivot connector"),
];
pub(super) static STENCIL_NAMES: [(&str, &str); 12] = [
    ("compliance", "Compliance Shapes"),
    ("epc", "EPC Diagram Shapes"),
    ("fault-tree", "Fault Tree Analysis Shapes"),
    ("cause-effect", "Cause and Effect Diagram Shapes"),
    ("audit", "Audit Diagram Shapes"),
    ("it-service", "IT Service Management Shapes"),
    ("process-improvement", "Process Improvement Flowchart Shapes"),
    ("house-of-quality", "House of Quality Shapes"),
    ("tqm", "TQM Diagram Shapes"),
    ("value-stream", "Value Stream Map Shapes"),
    ("work-flow-diagram", "Work Flow Diagram Shapes"),
    ("drill-down", "Drill-down Diagram Shapes"),
];
pub(super) static REFERENCE_TITLES: [(&str, &str); 4] = [
    ("ITIL Shapes", "it-service"),
    ("Six Sigma Flowchart Shapes", "process-improvement"),
    ("Six Sigma House of Quality Shapes", "house-of-quality"),
    ("Pivot Diagram Shapes", "drill-down"),
];
pub(super) static SERIES: [(&str, u16); 12] = [
    ("compliance", 448),
    ("epc", 449),
    ("fault-tree", 450),
    ("cause-effect", 451),
    ("audit", 452),
    ("it-service", 453),
    ("process-improvement", 454),
    ("house-of-quality", 455),
    ("tqm", 456),
    ("value-stream", 457),
    ("work-flow-diagram", 458),
    ("drill-down", 459),
];
pub(super) static CATALOG: [((u16, u16), &Catalog); 243] = [
    ((448, 1), &CATALOG_RISK_CMP),
    ((448, 2), &CATALOG_CONTROL_CMP),
    ((448, 3), &CATALOG_ASSERTION_CMP),
    ((448, 4), &CATALOG_INPUT_CMP),
    ((448, 5), &CATALOG_OUTPUT_CMP),
    ((448, 6), &CATALOG_REVIEWER_CMP),
    ((448, 7), &CATALOG_ROLE_CMP),
    ((449, 1), &CATALOG_EVENT_EPC),
    ((449, 2), &CATALOG_FUNCTION_EPC),
    ((449, 3), &CATALOG_PROCESS_PATH_EPC),
    ((449, 4), &CATALOG_XOR_EPC),
    ((449, 5), &CATALOG_OR_EPC),
    ((449, 6), &CATALOG_AND_EPC),
    ((449, 7), &CATALOG_ORGANIZATIONAL_UNIT_EPC),
    ((449, 8), &CATALOG_INFORMATION_MATERIAL_EPC),
    ((449, 9), &CATALOG_MAIN_PROCESS_EPC),
    ((449, 10), &CATALOG_COMPONENT_EPC),
    ((449, 11), &CATALOG_ENTERPRISE_AREA_EPC),
    ((449, 12), &CATALOG_PROCESS_GROUP_EPC),
    ((450, 1), &CATALOG_AND_GATE_FTA),
    ((450, 2), &CATALOG_OR_GATE_FTA),
    ((450, 3), &CATALOG_PRIORITY_AND_GATE_FTA),
    ((450, 4), &CATALOG_EXCLUSIVE_OR_GATE_FTA),
    ((450, 5), &CATALOG_INHIBIT_GATE_FTA),
    ((450, 6), &CATALOG_VOTING_GATE_FTA),
    ((450, 7), &CATALOG_EVENT_FTA),
    ((450, 8), &CATALOG_BASIC_EVENT_FTA),
    ((450, 9), &CATALOG_UNDEVELOPED_EVENT_FTA),
    ((450, 10), &CATALOG_HOUSE_EVENT_FTA),
    ((450, 11), &CATALOG_CONDITIONAL_EVENT_FTA),
    ((450, 12), &CATALOG_TRANSFER_SYMBOL_FTA),
    ((451, 1), &CATALOG_EFFECT_CAE),
    ((451, 2), &CATALOG_FISH_FRAME_CAE),
    ((451, 3), &CATALOG_CATEGORY_1_CAE),
    ((451, 4), &CATALOG_CATEGORY_2_CAE),
    ((451, 5), &CATALOG_PRIMARY_CAUSE_1_CAE),
    ((451, 6), &CATALOG_PRIMARY_CAUSE_2_CAE),
    ((451, 7), &CATALOG_SECONDARY_CAUSE_1_CAE),
    ((451, 8), &CATALOG_SECONDARY_CAUSE_2_CAE),
    ((451, 9), &CATALOG_SECONDARY_CAUSE_3_CAE),
    ((451, 10), &CATALOG_SECONDARY_CAUSE_4_CAE),
    ((451, 11), &CATALOG_SECONDARY_CAUSE_5_CAE),
    ((451, 12), &CATALOG_SECONDARY_CAUSE_6_CAE),
    ((452, 1), &CATALOG_TAGGED_PROCESS_AUD),
    ((452, 2), &CATALOG_DIVIDED_PROCESS_AUD),
    ((452, 3), &CATALOG_LINED_SHADED_PROCESS_AUD),
    ((452, 4), &CATALOG_MULTI_PROC_DOC_AUD),
    ((452, 5), &CATALOG_EVENT_AUD),
    ((452, 6), &CATALOG_DIVIDED_EVENT_AUD),
    ((452, 7), &CATALOG_DECISION_AUD),
    ((452, 8), &CATALOG_TERMINATOR_AUD),
    ((452, 9), &CATALOG_TAGGED_DOCUMENT_AUD),
    ((452, 10), &CATALOG_LINED_DOCUMENT_AUD),
    ((452, 11), &CATALOG_MULTI_DOCUMENT_AUD),
    ((452, 12), &CATALOG_I_O_AUD),
    ((452, 13), &CATALOG_MANUAL_INPUT_AUD),
    ((452, 14), &CATALOG_MANUAL_OPERATION_AUD),
    ((452, 15), &CATALOG_DISPLAY_AUD),
    ((452, 16), &CATALOG_DATA_TRANSMISSION_AUD),
    ((452, 17), &CATALOG_DATABASE_AUD),
    ((452, 18), &CATALOG_DISK_STORAGE_AUD),
    ((452, 19), &CATALOG_MAGNETIC_TAPE_AUD),
    ((452, 20), &CATALOG_MANUAL_FILE_AUD),
    ((452, 21), &CATALOG_DISKETTE_1_AUD),
    ((452, 22), &CATALOG_DISKETTE_2_AUD),
    ((452, 23), &CATALOG_CHECK_1_AUDIT_AUD),
    ((452, 24), &CATALOG_CHECK_2_AUDIT_AUD),
    ((452, 25), &CATALOG_COMPARE_1_AUD),
    ((452, 26), &CATALOG_COMPARE_2_AUD),
    ((452, 27), &CATALOG_REFERENCE_POINT_AUD),
    ((452, 28), &CATALOG_ON_PAGE_REFERENCE_AUD),
    ((452, 29), &CATALOG_OFF_PAGE_REFERENCE_AUD),
    ((452, 30), &CATALOG_TITLE_BLOCK_AUD),
    ((452, 31), &CATALOG_NOTE_BLOCK_AUD),
    ((453, 1), &CATALOG_PERSON_ITS),
    ((453, 2), &CATALOG_SERVICE_DESK_ITS),
    ((453, 3), &CATALOG_COMMITTEE_ITS),
    ((453, 4), &CATALOG_DEPARTMENT_ITS),
    ((453, 5), &CATALOG_VENDOR_ITS),
    ((453, 6), &CATALOG_INCIDENT_ITS),
    ((453, 7), &CATALOG_SERVICE_REQUEST_ITS),
    ((453, 8), &CATALOG_REQUEST_FOR_CHANGE_ITS),
    ((453, 9), &CATALOG_AGREEMENT_ITS),
    ((453, 10), &CATALOG_CONFIGURATION_MANAGEMENT_DATABASE_ITS),
    ((453, 11), &CATALOG_KNOWLEDGE_BASE_ITS),
    ((454, 1), &CATALOG_PROCESS_PIF),
    ((454, 2), &CATALOG_DECISION_PIF),
    ((454, 3), &CATALOG_SUBPROCESS_PIF),
    ((454, 4), &CATALOG_START_END_PIF),
    ((454, 5), &CATALOG_DOCUMENT_PIF),
    ((454, 6), &CATALOG_DATA_PIF),
    ((454, 7), &CATALOG_DATABASE_PIF),
    ((454, 8), &CATALOG_EXTERNAL_DATA_PIF),
    ((454, 9), &CATALOG_CUSTOM_1_PIF),
    ((454, 10), &CATALOG_CUSTOM_2_PIF),
    ((454, 11), &CATALOG_CUSTOM_3_PIF),
    ((454, 12), &CATALOG_CUSTOM_4_PIF),
    ((454, 13), &CATALOG_ON_PAGE_REFERENCE_PIF),
    ((454, 14), &CATALOG_OFF_PAGE_REFERENCE_PIF),
    ((454, 15), &CATALOG_DYNAMIC_CONNECTOR_PIF),
    ((455, 1), &CATALOG_COMPLETE_HOQ),
    ((455, 2), &CATALOG_MATRIX_HOQ),
    ((455, 3), &CATALOG_ROWS_AND_COLUMNS_HOQ),
    ((455, 4), &CATALOG_ROW_BLOCK_HOQ),
    ((455, 5), &CATALOG_COLUMN_BLOCK_HOQ),
    ((455, 6), &CATALOG_ROW_LABELS_HOQ),
    ((455, 7), &CATALOG_COLUMN_LABELS_HOQ),
    ((455, 8), &CATALOG_COLUMNS_SLANTED_HOQ),
    ((455, 9), &CATALOG_CORRELATION_MATRIX_HOQ),
    ((455, 10), &CATALOG_ROW_HOQ),
    ((455, 11), &CATALOG_COLUMN_HOQ),
    ((455, 12), &CATALOG_RATINGS_HOQ),
    ((455, 13), &CATALOG_VALUE_HOQ),
    ((455, 14), &CATALOG_CORRELATIONS_HOQ),
    ((456, 1), &CATALOG_OPERATION_TQM),
    ((456, 2), &CATALOG_OPERATION_INSPECTION_TQM),
    ((456, 3), &CATALOG_INSPECTION_MEASUREMENT_TQM),
    ((456, 4), &CATALOG_TRANSPORTATION_TQM),
    ((456, 5), &CATALOG_STORAGE_TQM),
    ((456, 6), &CATALOG_INBOUND_GOODS_TQM),
    ((456, 7), &CATALOG_DELAY_TQM),
    ((456, 8), &CATALOG_ISSUE_TQM),
    ((456, 9), &CATALOG_CONNECTED_ISSUES_TQM),
    ((456, 10), &CATALOG_PROCEDURE_TQM),
    ((456, 11), &CATALOG_ORGANIZATION_FUNCTION_TQM),
    ((456, 12), &CATALOG_2_PART_FUNCTION_TQM),
    ((456, 13), &CATALOG_EXTERNAL_ORGANIZATION_TQM),
    ((456, 14), &CATALOG_EXTERNAL_PROCESS_TQM),
    ((456, 15), &CATALOG_METRIC_TQM),
    ((456, 16), &CATALOG_2_PART_METRIC_TQM),
    ((456, 17), &CATALOG_DECISION_1_TQM_TQM),
    ((456, 18), &CATALOG_DECISION_2_TQM_TQM),
    ((456, 19), &CATALOG_MULTI_IN_OUT_DECISION_TQM),
    ((456, 20), &CATALOG_SYSTEM_DATABASE_TQM),
    ((456, 21), &CATALOG_SYSTEM_SUPPORT_TQM),
    ((456, 22), &CATALOG_SYSTEM_FUNCTION_TQM),
    ((456, 23), &CATALOG_FABRICATION_TQM),
    ((456, 24), &CATALOG_MOVE_TQM),
    ((456, 25), &CATALOG_STORE_TQM),
    ((456, 26), &CATALOG_INSPECTION_TQM),
    ((456, 27), &CATALOG_SELECTABLE_PROCESS_TQM),
    ((456, 28), &CATALOG_WORK_FLOW_LOOP_1_TQM),
    ((456, 29), &CATALOG_WORK_FLOW_LOOP_2_TQM),
    ((456, 30), &CATALOG_FEEDBACK_ARROW_TQM),
    ((456, 31), &CATALOG_CONNECTOR_TQM_TQM),
    ((456, 32), &CATALOG_OFF_PAGE_REFERENCE_TQM),
    ((456, 33), &CATALOG_X_FUNCTION_VERT_TQM),
    ((456, 34), &CATALOG_X_FUNCTION_HORIZ_TQM),
    ((456, 35), &CATALOG_FORCE_FIELD_ANALYSIS_TQM),
    ((456, 36), &CATALOG_EFFECT_TQM),
    ((456, 37), &CATALOG_CATEGORY_TQM),
    ((456, 38), &CATALOG_CAUSE_1_TQM),
    ((456, 39), &CATALOG_CAUSE_2_TQM),
    ((456, 40), &CATALOG_CAUSE_3_TQM),
    ((456, 41), &CATALOG_FISH_FRAME_TQM),
    ((456, 42), &CATALOG_DYNAMIC_CONNECTOR_TQM),
    ((456, 43), &CATALOG_LINE_CONNECTOR_TQM),
    ((456, 44), &CATALOG_LINE_CURVE_CONNECTOR_TQM),
    ((456, 45), &CATALOG_RESULT_TQM),
    ((456, 46), &CATALOG_NO_RESULT_TQM),
    ((456, 47), &CATALOG_BRANCH_RETURN_TQM),
    ((456, 48), &CATALOG_BRANCH_NO_RETURN_TQM),
    ((456, 49), &CATALOG_INTERRUPT_TQM),
    ((456, 50), &CATALOG_EXTERNAL_CONTROL_TQM),
    ((456, 51), &CATALOG_REFINEMENT_TQM),
    ((456, 52), &CATALOG_TEXT_BLOCK_8PT_TQM),
    ((457, 1), &CATALOG_PROCESS_VSM),
    ((457, 2), &CATALOG_CUSTOMER_SUPPLIER_VSM),
    ((457, 3), &CATALOG_PRODUCTION_CONTROL_VSM),
    ((457, 4), &CATALOG_DATA_TABLE_VSM),
    ((457, 5), &CATALOG_VSM_VSM),
    ((457, 6), &CATALOG_INVENTORY_VSM),
    ((457, 7), &CATALOG_PUSH_ARROW_VSM),
    ((457, 8), &CATALOG_SHIPMENT_ARROW_VSM),
    ((457, 9), &CATALOG_SHIPMENT_TRUCK_VSM),
    ((457, 10), &CATALOG_SUPERMARKET_VSM),
    ((457, 11), &CATALOG_SAFETY_BUFFER_STOCK_VSM),
    ((457, 12), &CATALOG_FIFO_LANE_VSM),
    ((457, 13), &CATALOG_PULL_ARROW_1_VSM),
    ((457, 14), &CATALOG_PULL_ARROW_2_VSM),
    ((457, 15), &CATALOG_PULL_ARROW_3_VSM),
    ((457, 16), &CATALOG_PULL_ARROW_4_VSM),
    ((457, 17), &CATALOG_PHYSICAL_PULL_VSM),
    ((457, 18), &CATALOG_SEQUENCED_PULL_BALL_VSM),
    ((457, 19), &CATALOG_LOAD_LEVELING_VSM),
    ((457, 20), &CATALOG_MANUAL_INFORMATION_VSM),
    ((457, 21), &CATALOG_ELECTRONIC_INFORMATION_VSM),
    ((457, 22), &CATALOG_PRODUCTION_KANBAN_VSM),
    ((457, 23), &CATALOG_WITHDRAWAL_KANBAN_VSM),
    ((457, 24), &CATALOG_BATCH_KANBAN_VSM),
    ((457, 25), &CATALOG_BATCH_WITHDRAWAL_KANBAN_VSM),
    ((457, 26), &CATALOG_SIGNAL_KANBAN_VSM),
    ((457, 27), &CATALOG_KANBAN_POST_VSM),
    ((457, 28), &CATALOG_TIMELINE_SEGMENT_VSM),
    ((457, 29), &CATALOG_TIMELINE_TOTAL_VSM),
    ((457, 30), &CATALOG_KAIZEN_BURST_VSM),
    ((458, 1), &CATALOG_ACCOUNTING_WFD),
    ((458, 2), &CATALOG_ACCOUNTS_PAYABLE_WFD),
    ((458, 3), &CATALOG_ACCOUNTS_RECEIVABLE_WFD),
    ((458, 4), &CATALOG_BANK_WFD),
    ((458, 5), &CATALOG_FINANCE_WFD),
    ((458, 6), &CATALOG_PAYROLL_WFD),
    ((458, 7), &CATALOG_TREASURER_WFD),
    ((458, 8), &CATALOG_BOARD_OF_DIRECTORS_WFD),
    ((458, 9), &CATALOG_MANAGEMENT_WFD),
    ((458, 10), &CATALOG_LEGAL_DEPARTMENT_WFD),
    ((458, 11), &CATALOG_QUALITY_ASSURANCE_WFD),
    ((458, 12), &CATALOG_RESEARCH_AND_DEVELOPMENT_WFD),
    ((458, 13), &CATALOG_MARKETING_WFD),
    ((458, 14), &CATALOG_SALES_PR_WFD),
    ((458, 15), &CATALOG_INTERNATIONAL_DIVISION_WFD),
    ((458, 16), &CATALOG_INTERNATIONAL_MARKETING_WFD),
    ((458, 17), &CATALOG_INTERNATIONAL_SALES_WFD),
    ((458, 18), &CATALOG_CUSTOMER_SERVICE_WFD),
    ((458, 19), &CATALOG_MANUFACTURING_WFD),
    ((458, 20), &CATALOG_INVENTORY_WFD),
    ((458, 21), &CATALOG_WAREHOUSE_WFD),
    ((458, 22), &CATALOG_DISTRIBUTION_WFD),
    ((458, 23), &CATALOG_SHIPPING_WFD),
    ((458, 24), &CATALOG_RECEIVING_WFD),
    ((458, 25), &CATALOG_PACKAGING_WFD),
    ((458, 26), &CATALOG_PURCHASING_WFD),
    ((458, 27), &CATALOG_SUPPLIERS_WFD),
    ((458, 28), &CATALOG_MOTORPOOL_WFD),
    ((458, 29), &CATALOG_COPY_CENTER_WFD),
    ((458, 30), &CATALOG_MAILROOM_1_WFD),
    ((458, 31), &CATALOG_MAILROOM_2_WFD),
    ((458, 32), &CATALOG_PUBLICATIONS_WFD),
    ((458, 33), &CATALOG_RECEPTION_WFD),
    ((458, 34), &CATALOG_TELECOM_WFD),
    ((458, 35), &CATALOG_INFORMATION_SYSTEMS_WFD),
    ((458, 36), &CATALOG_PERSON_1_WFD),
    ((458, 37), &CATALOG_PERSON_2_WFD),
    ((458, 38), &CATALOG_PERSONNEL_STAFF_WFD),
    ((458, 39), &CATALOG_DYNAMIC_CONNECTOR_WFD),
    ((458, 40), &CATALOG_LINE_CURVE_CONNECTOR_WFD),
    ((458, 41), &CATALOG_ON_PAGE_REFERENCE_WFD),
    ((458, 42), &CATALOG_OFF_PAGE_REFERENCE_WFD),
    ((459, 1), &CATALOG_PIVOT_NODE_DRL),
    ((459, 2), &CATALOG_PIVOT_BREAKDOWN_DRL),
    ((459, 3), &CATALOG_PIVOT_TITLE_DRL),
    ((459, 4), &CATALOG_PIVOT_INFO_DRL),
    ((459, 5), &CATALOG_PIVOT_CONNECTOR_DRL),
];
pub(super) static EXTRAS: [Extra; 243] = [
    Extra {
        identity: (448, 1),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 3.483, h: 0.504, x: 0.5, y: -0.252, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.252, y_inches: false, xcon: 7, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::Risk)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (448, 2),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 3.241, h: 0.515, x: 0.5, y: -0.257, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.257, y_inches: false, xcon: 7, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::Control)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (448, 3),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 2.667, h: 0.522, x: 0.5, y: -0.261, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.261, y_inches: false, xcon: 7, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::Assertion)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (448, 4),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 2.626, h: 0.585, x: 0.5, y: -0.293, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.293, y_inches: false, xcon: 7, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::Input)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (448, 5),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 2.626, h: 0.59, x: 0.5, y: -0.295, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.295, y_inches: false, xcon: 7, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::Output)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (448, 6),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 3.066, h: 0.536, x: 0.5, y: -0.268, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.268, y_inches: false, xcon: 7, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::Reviewer)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (448, 7),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 3.2, h: 0.545, x: 0.5, y: -0.272, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.272, y_inches: false, xcon: 7, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::Role)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra { identity: (449, 1), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (449, 2), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (449, 3),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.891, h: 0.891, x: 0.445, y: 0.555, loc: (0.499928704, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (449, 4), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (449, 5), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 14.0, ..Extra::NONE },
    Extra {
        identity: (449, 6),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.500127, 0.500127) },
        text_angle: -180.0,
        text_pt: 14.0,
        ..Extra::NONE
    },
    Extra {
        identity: (449, 7),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.875, h: 1.0, x: 0.562, y: 0.5, loc: (0.5, 0.500101605) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (449, 8), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (449, 9), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (449, 10), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (449, 11), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (449, 12), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 1), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 2), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 3), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 4), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 5), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (450, 6),
        align: (1, 0),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.9, h: 0.5, x: 0.5, y: 0.0, loc: (0.5, 1.0) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (450, 7), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 8), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 9), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 10), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 11), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (450, 12), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (451, 1),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2556, x: 1.10000288, y: 0.0, loc: (0.499949202, 0.5) },
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra { identity: (451, 2), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (451, 3),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2556, x: 0.0, y: 0.0, loc: (0.499949202, 0.0) },
        span: Some((0.787401575, -1.377952756)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (451, 4),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2556, x: 0.0, y: 0.0, loc: (0.499949202, 1.0) },
        span: Some((0.787401575, 1.377952756)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (451, 5),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.0, y: 0.0, loc: (1.0, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (451, 6),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.0, y: 0.0, loc: (0.0, 0.5) },
        span: Some((-0.984251969, 0.0)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (451, 7),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.0, y: 0.0, loc: (1.0, 0.5) },
        span: Some((0.31496063, -0.393700787)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (451, 8),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.0, y: 0.0, loc: (0.499949202, 0.0) },
        span: Some((0.31496063, -0.393700787)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (451, 9),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.50002655, y: 0.0, loc: (0.499949202, 0.5) },
        span: Some((0.31496063, -0.393700787)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (451, 10),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.0, y: 0.0, loc: (1.0, 0.5) },
        span: Some((0.31496063, 0.393700787)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (451, 11),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.0, y: 0.0, loc: (0.499949202, 1.0) },
        span: Some((0.31496063, 0.393700787)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (451, 12),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.50002655, y: 0.0, loc: (0.499949202, 0.5) },
        span: Some((0.31496063, 0.393700787)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (452, 1), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (452, 2),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle {
            row: "Row_1",
            x: 0.0,
            y: 0.667,
            y_inches: false,
            xcon: 1,
            ycon: 4,
            glue: true,
            tip: "Moves the dividing line inside the shape",
        }],
        draw: Draw::Rule { level: true },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 3),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle {
            row: "Row_1",
            x: 0.125,
            y: 0.0,
            y_inches: false,
            xcon: 0,
            ycon: 1,
            glue: true,
            tip: "Moves the line or the edge of the shading",
        }],
        draw: Draw::Rule { level: false },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (452, 4), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (452, 5), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (452, 6),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle {
            row: "Row_1",
            x: 0.0,
            y: 0.667,
            y_inches: false,
            xcon: 1,
            ycon: 4,
            glue: true,
            tip: "Moves the dividing line inside the shape",
        }],
        draw: Draw::Rule { level: true },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 7),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.833, h: 0.75, x: 0.5, y: 0.5, loc: (0.5, 0.500112892) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 8),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.499949202, 0.500127) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (452, 9), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (452, 10),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.875, h: 1.0, x: 1.0, y: 0.5, loc: (1.0, 0.5) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.125,
            y: 0.0,
            y_inches: false,
            xcon: 0,
            ycon: 1,
            glue: true,
            tip: "Moves the dividing line inside the shape",
        }],
        draw: Draw::Rule { level: false },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (452, 11), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (452, 12),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.667, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 13),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.5, x: 0.5, y: 0.0, loc: (0.499949202, 0.0) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 14),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.5, h: 1.0, x: 0.5, y: 0.5, loc: (0.500101605, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 15),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.833, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 16),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.5, h: 1.0, x: 0.5, y: 0.5, loc: (0.500101605, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 17),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.5, x: 0.5, y: 0.0, loc: (0.499949202, 0.0) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 18),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.625, x: 0.5, y: 0.0, loc: (0.499949202, 0.0) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 19),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.75, h: 0.75, x: 0.5, y: 0.5, loc: (0.500112892, 0.500112892) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 20),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.75, h: 0.5, x: 0.5, y: 0.75, loc: (0.500112892, 0.499830681) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 21),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.687, h: 0.437, x: 0.5, y: 0.75, loc: (0.499815294, 0.5) },
        text_pt: 6.0,
        ..Extra::NONE
    },
    Extra { identity: (452, 22), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (452, 23),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.500127, 0.500127) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 24),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.500127, 0.500127) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 25),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 26),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.500127, 0.500127) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 27),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.4583, h: 0.3438, x: 0.6562, y: 0.3438, loc: (0.500109099, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 28),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.500127, 0.500127) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (452, 29),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.75, x: 0.5, y: 0.625, loc: (0.5, 0.500112892) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (452, 30), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (452, 31), align: (0, 0), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (453, 1),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.188, h: 0.263, x: 0.5, y: -0.132, loc: (0.500450045, 0.50016072) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.132, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Person)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 2),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 0.0, h: 0.203, x: 0.5, y: -0.102, loc: (0.5, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.102, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::CustomerService)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 3),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.071, h: 0.198, x: 0.5, y: -0.099, loc: (0.500450045, 0.50016072) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.099, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Meeting)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 4),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 0.0, h: 0.169, x: 0.5, y: -0.085, loc: (0.5, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.085, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Department)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 5),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.188, h: 0.263, x: 0.5, y: -0.132, loc: (0.500450045, 0.50016072) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.132, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Vendor)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 6),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.188, h: 0.263, x: 0.5, y: -0.132, loc: (0.500450045, 0.50016072) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.132, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::Incident)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 7),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.094, h: 0.263, x: 0.5, y: -0.132, loc: (0.500450045, 0.50016072) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.132, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::ServiceRequest)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 8),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.188, h: 0.263, x: 0.5, y: -0.132, loc: (0.500450045, 0.50016072) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.132, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::RequestForChange)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 9),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 0.0, h: 0.254, x: 0.5, y: -0.127, loc: (0.5, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.127, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Agreement)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 10),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.113, h: 0.316, x: 0.5, y: -0.158, loc: (0.500450045, 0.50016072) },
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.158, y_inches: false, xcon: 2, ycon: 7, glue: true, tip: "Moves the text block" }],
        hidden_data: &["ShapeClass", "ShapeType", "SubShapeType"],
        draw: Draw::Picture(Picture::Own(Own::ConfigurationDatabase)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (453, 11),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.141, h: 0.263, x: 0.5, y: -0.132, loc: (0.500450045, 0.50016072) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.132, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::BookResearch)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 1),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.499949202, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 2),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.833, h: 0.75, x: 0.5, y: 0.5, loc: (0.5, 0.500112892) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 3),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.76, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.12,
            y: 0.0,
            y_inches: false,
            xcon: 2,
            ycon: 1,
            glue: true,
            tip: "Moves the dividing line inside the shape",
        }],
        draw: Draw::Bars,
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 4),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.499949202, 0.500127) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 5),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.75, x: 0.5, y: 0.625, loc: (0.499949202, 0.500112892) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 6),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.667, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 7),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.85, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 8),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.85, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 9),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.6, x: 0.5, y: 0.0, loc: (0.499949202, 0.0) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 10),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.52, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 11),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.76, h: 1.0, x: 0.5, y: 0.0, loc: (0.5, 0.0) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 12),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.52, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 13),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.500141123, 0.500141123) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 14),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.75, x: 0.5, y: 0.625, loc: (0.5, 0.500141123) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (454, 15),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.0, y: -1.0, loc: (0.5, 0.5) },
        handles: &[Handle { row: "TextPosition", x: 0.0, y: -1.0, y_inches: true, xcon: 5, ycon: 0, glue: false, tip: "Moves the text block" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 1),
        align: (1, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        block: Block::Share { w: 1.0, h: 0.113, x: 0.5, y: -0.056, loc: (0.500042333, 0.500375094) },
        handles: &[
            Handle {
                row: "wRowLabels",
                x: -0.833,
                y: 0.917,
                y_inches: false,
                xcon: 2,
                ycon: 1,
                glue: false,
                tip: "Sets the size of the label block (all row or column labels together)",
            },
            Handle {
                row: "hColLabels",
                x: 0.083,
                y: 1.847,
                y_inches: false,
                xcon: 1,
                ycon: 4,
                glue: false,
                tip: "Sets the size of the label block (all row or column labels together)",
            },
        ],
        hidden_data: &["MatrixSize"],
        draw: Draw::House(Part::Complete),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 2),
        align: (1, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        block: Block::Share { w: 1.0, h: 0.113, x: 0.5, y: -0.056, loc: (0.500042333, 0.500375094) },
        hidden_data: &["MatrixSize"],
        draw: Draw::House(Part::Matrix),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 3),
        align: (1, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        block: Block::Share { w: 1.0, h: 0.113, x: 0.5, y: -0.056, loc: (0.500042333, 0.500375094) },
        handles: &[
            Handle {
                row: "wRowLabels",
                x: -0.833,
                y: 0.917,
                y_inches: false,
                xcon: 2,
                ycon: 1,
                glue: false,
                tip: "Sets the size of the label block (all row or column labels together)",
            },
            Handle {
                row: "hColLabels",
                x: 0.083,
                y: 1.833,
                y_inches: false,
                xcon: 1,
                ycon: 4,
                glue: false,
                tip: "Sets the size of the label block (all row or column labels together)",
            },
        ],
        hidden_data: &["MatrixSize"],
        draw: Draw::House(Part::RowsAndColumns),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 4),
        align: (1, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        block: Block::Share { w: 1.0, h: 0.113, x: 0.5, y: -0.056, loc: (0.500042333, 0.500375094) },
        handles: &[Handle {
            row: "wRowLabels",
            x: -0.833,
            y: 0.917,
            y_inches: false,
            xcon: 2,
            ycon: 1,
            glue: false,
            tip: "Sets the size of the label block (all row or column labels together)",
        }],
        hidden_data: &["MatrixSize"],
        draw: Draw::House(Part::RowBlock),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 5),
        align: (1, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        block: Block::Share { w: 1.0, h: 0.113, x: 1.056, y: 0.5, loc: (0.500042333, 0.500375094) },
        handles: &[Handle {
            row: "wRowLabels",
            x: -0.833,
            y: 0.917,
            y_inches: false,
            xcon: 2,
            ycon: 1,
            glue: false,
            tip: "Sets the size of the label block (all row or column labels together)",
        }],
        hidden_data: &["MatrixSize"],
        text_angle: -90.0,
        draw: Draw::House(Part::ColumnBlock),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 6),
        align: (0, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        hidden_data: &["MatrixSize"],
        draw: Draw::House(Part::RowLabels),
        words: "1",
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 7),
        align: (0, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        handles: &[Handle { row: "skew", x: 0.0, y: 1.0, y_inches: false, xcon: 2, ycon: 1, glue: false, tip: "Sets the labels' slant" }],
        hidden_data: &["MatrixSize"],
        draw: Draw::House(Part::ColumnLabels),
        words: "1",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 8),
        align: (0, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        handles: &[Handle { row: "skew", x: 0.167, y: 1.0, y_inches: false, xcon: 2, ycon: 1, glue: false, tip: "Sets the labels' slant" }],
        hidden_data: &["MatrixSize"],
        draw: Draw::House(Part::ColumnLabels),
        words: "1",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 9),
        align: (0, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        hidden_data: &["MatrixSize"],
        draw: Draw::House(Part::Roof),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 10),
        align: (0, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        block: Block::Share { w: 0.833, h: 1.0, x: 0.0, y: 0.0, loc: (1.0, 0.0) },
        handles: &[Handle {
            row: "wRowLabel",
            x: -0.833,
            y: 0.5,
            y_inches: false,
            xcon: 2,
            ycon: 1,
            glue: false,
            tip: "Sets the size of the label block (all row or column labels together)",
        }],
        hidden_data: &["MatrixSize"],
        draw: Draw::House(Part::Row),
        words: "1",
        text_pt: 10.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 11),
        align: (0, 1),
        margins: [4.0, 4.0, 0.0, 0.0],
        block: Block::Share { w: 0.833, h: 1.0, x: 0.0, y: 0.0, loc: (1.0, 0.0) },
        handles: &[Handle {
            row: "wRowLabel",
            x: -0.833,
            y: 0.5,
            y_inches: false,
            xcon: 2,
            ycon: 1,
            glue: false,
            tip: "Sets the size of the label block (all row or column labels together)",
        }],
        hidden_data: &["MatrixSize"],
        text_angle: 0.0,
        draw: Draw::House(Part::Column),
        words: "1",
        text_pt: 10.0,
        ..Extra::NONE
    },
    Extra {
        identity: (455, 12),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.7, y: 0.35, loc: (0.499746064, 0.499746064) },
        hidden_data: &["MatrixSize"],
        text_pt: 9.0,
        ..Extra::NONE
    },
    Extra { identity: (455, 13), align: (1, 1), margins: [0.0, 0.0, 0.0, 0.0], hidden_data: &["MatrixSize"], text_pt: 10.0, ..Extra::NONE },
    Extra { identity: (455, 14), align: (0, 1), margins: [4.0, 4.0, 0.0, 0.0], hidden_data: &["MatrixSize"], text_pt: 12.0, ..Extra::NONE },
    Extra {
        identity: (456, 1),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.75, h: 0.75, x: 0.5, y: 0.5, loc: (0.500112892, 0.500112892) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (456, 2), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (456, 3),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 4),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 5),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.5, x: 0.5, y: 0.25, loc: (0.5, 0.499830681) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 6),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.75, h: 0.5, x: 0.5, y: 0.75, loc: (0.500112892, 0.499830681) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 7),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.499949202, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (456, 8), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (456, 9), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (456, 10),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.76, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.12,
            y: 0.0,
            y_inches: false,
            xcon: 2,
            ycon: 1,
            glue: true,
            tip: "Moves the dividing line inside the shape",
        }],
        draw: Draw::Rule { level: false },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 11),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle {
            row: "Row_1",
            x: 0.0,
            y: 0.2,
            y_inches: false,
            xcon: 1,
            ycon: 2,
            glue: true,
            tip: "Moves the dividing line inside the shape",
        }],
        draw: Draw::Rule { level: true },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 12),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle {
            row: "Row_1",
            x: 0.0,
            y: 0.667,
            y_inches: false,
            xcon: 1,
            ycon: 4,
            glue: true,
            tip: "Moves the dividing line inside the shape",
        }],
        draw: Draw::Rule { level: true },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 13),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle { row: "Row_1", x: 0.0, y: 0.333, y_inches: false, xcon: 1, ycon: 2, glue: true, tip: "Sets the size of the corners" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 14),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle { row: "Row_1", x: 0.375, y: 0.125, y_inches: false, xcon: 1, ycon: 0, glue: true, tip: "Sets the size of the corners" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 15),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.499949202, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 16),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle {
            row: "Row_1",
            x: 0.0,
            y: 0.667,
            y_inches: false,
            xcon: 1,
            ycon: 4,
            glue: true,
            tip: "Moves the dividing line inside the shape",
        }],
        draw: Draw::Rule { level: true },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 17),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 18),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 19),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 20),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.75, h: 0.75, x: 0.5, y: 0.5, loc: (0.500112892, 0.500112892) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 21),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.75, h: 0.75, x: 0.5, y: 0.5, loc: (0.500112892, 0.500112892) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 22),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.75, h: 0.75, x: 0.5, y: 0.5, loc: (0.500112892, 0.500112892) },
        handles: &[Handle {
            row: "Row_1",
            x: 1.0,
            y: 0.875,
            y_inches: false,
            xcon: 1,
            ycon: 0,
            glue: true,
            tip: "Moves the dividing line inside the shape",
        }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 23),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        // The block below the mark, its top edge, middle and alignment as the spec gives; 6 of the box wide and 1 tall (30 mm by 5 mm at the drop size), where the spec's
        // 1.3 by 0.4 broke a word in two and its line, taller than the block, climbed onto the mark: a word stays on one line under the mark.
        block: Block::Share { w: 6.0, h: 1.0, x: 0.516, y: -0.534, loc: (0.500195389, 0.500635324) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 24),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        // The block below the mark, its top edge, middle and alignment as the spec gives; 6 of the box wide and 1 tall (30 mm by 5 mm at the drop size), where the spec's
        // 1.3 by 0.5 broke a word in two and its line, taller than the block, climbed onto the mark: a word stays on one line under the mark.
        block: Block::Share { w: 6.0, h: 1.0, x: 0.496, y: -0.534, loc: (0.500195389, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 25),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        // The block below the mark, its top edge, middle and alignment as the spec gives; 6 of the box wide and 1 tall (30 mm by 5 mm at the drop size), where the spec's
        // 1.3 by 0.4 broke a word in two and its line, taller than the block, climbed onto the mark: a word stays on one line under the mark.
        block: Block::Share { w: 6.0, h: 1.0, x: 0.516, y: -0.534, loc: (0.500195389, 0.500635324) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 26),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        // The block below the mark, its top edge, middle and alignment as the spec gives; 6 of the box wide and 1 tall (30 mm by 5 mm at the drop size), where the spec's
        // 1.3 by 0.4 broke a word in two and its line, taller than the block, climbed onto the mark: a word stays on one line under the mark.
        block: Block::Share { w: 6.0, h: 1.0, x: 0.516, y: -0.534, loc: (0.500195389, 0.500635324) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 27),
        align: (1, 0),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 1.0, h: 0.261, x: 0.5, y: -0.261, loc: (0.499980462, 0.0) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (456, 28), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (456, 29), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (456, 30),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.5, h: 0.5, x: 0.5, y: 0.25, loc: (0.499746064, 0.499746064) },
        turned: -90.0,
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 31),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.75, h: 0.75, x: 0.5, y: 0.5, loc: (0.499830681, 0.499830681) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 32),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.75, x: 0.5, y: 0.625, loc: (0.5, 0.500112892) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 33),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle {
            row: "Row_1",
            x: 0.333,
            y: 1.0,
            y_inches: false,
            xcon: 2,
            ycon: 1,
            glue: true,
            tip: "Sets how many columns there are and how wide",
        }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 34),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        handles: &[Handle {
            row: "Row_1",
            x: 0.333,
            y: 1.0,
            y_inches: false,
            xcon: 2,
            ycon: 1,
            glue: true,
            tip: "Sets how many rows there are and how high",
        }],
        text_angle: 0.0,
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (456, 35), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (456, 36),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2556, x: 1.00000816, y: 0.0, loc: (0.0, 0.5) },
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 37),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2556, x: 0.0, y: 0.0, loc: (0.499949202, 0.0) },
        span: Some((0.787401575, -1.377952756)),
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 38),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.0, y: 0.0, loc: (1.0, 0.5) },
        span: Some((0.31496063, -0.393700787)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 39),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.0, y: 0.0, loc: (0.499949202, 0.0) },
        span: Some((0.31496063, -0.393700787)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 40),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.9843, h: 0.2362, x: 0.50002655, y: 0.0, loc: (0.499949202, 0.5) },
        span: Some((0.31496063, -0.393700787)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (456, 41), align: (1, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (456, 42),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.0, y: -1.1811, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 43),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.4999736, y: 0.0, loc: (0.5, 0.5) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.4999736,
            y: 0.0,
            y_inches: true,
            xcon: 0,
            ycon: 0,
            glue: false,
            tip: "Moves the point where the line turns into a curve",
        }],
        span: Some((0.0, -0.984251969)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 44),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.500025456, y: 0.315, loc: (0.5, 0.5) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.500025456,
            y: 0.315,
            y_inches: true,
            xcon: 0,
            ycon: 0,
            glue: true,
            tip: "Moves the point where the line turns into a curve",
        }],
        span: Some((-0.984251969, -0.984251969)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 45),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2445, x: 0.12, y: -0.41, loc: (0.5, 0.499795501) },
        span: Some((0.0, -0.82)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 46),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2445, x: 0.499996491, y: 0.0984, loc: (0.5, 0.499795501) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 47),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.2953, h: 0.3937, x: 0.47498, y: 0.1969, loc: (0.499830681, 0.500127) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.3999992,
            y: 0.1969,
            y_inches: true,
            xcon: 2,
            ycon: 1,
            glue: true,
            tip: "Slides the symbol along the line",
        }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 48),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.2953, h: 0.3937, x: 0.4949952, y: 0.1969, loc: (0.499830681, 0.500127) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.3999992,
            y: 0.1969,
            y_inches: true,
            xcon: 2,
            ycon: 1,
            glue: true,
            tip: "Slides the symbol along the line",
        }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 49),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.2953, h: 0.3937, x: 0.47498, y: 0.1969, loc: (0.499830681, 0.500127) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.3999992,
            y: 0.1969,
            y_inches: true,
            xcon: 2,
            ycon: 1,
            glue: true,
            tip: "Slides the symbol along the line",
        }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 50),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 0.2953, h: 0.3937, x: 0.47498, y: 0.1969, loc: (0.499830681, 0.500127) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.3999992,
            y: 0.1969,
            y_inches: true,
            xcon: 2,
            ycon: 1,
            glue: true,
            tip: "Slides the symbol along the line",
        }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (456, 51),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Line { w: 1.9685, h: 0.1889, x: 0.540004, y: -0.0944, loc: (0.5000254, 0.49973531) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.4399788,
            y: 0.1969,
            y_inches: true,
            xcon: 3,
            ycon: 1,
            glue: true,
            tip: "Slides the symbol along the line",
        }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (456, 52), align: (0, 1), margins: [2.0, 2.0, 2.0, 2.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (457, 1),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.26, x: 0.5, y: 1.0, loc: (0.5, 1.0) },
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 2),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.833, x: 0.5, y: 0.417, loc: (0.499971779, 0.499949202) },
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 3),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.26, x: 0.5, y: 1.0, loc: (0.499971779, 1.0) },
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 4),
        align: (0, 0),
        margins: [4.0, 4.0, 0.0, 4.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.0, y: 1.0, loc: (0.0, 1.0) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.25,
            y: 0.8,
            y_inches: false,
            xcon: 1,
            ycon: 4,
            glue: false,
            tip: "Sets the spacing between the ruled lines",
        }],
        draw: Draw::Rule { level: true },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (457, 5), align: (1, 1), margins: [4.0, 4.0, 4.0, 4.0], text_pt: 12.0, ..Extra::NONE },
    Extra {
        identity: (457, 6),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.141, h: 0.497, x: 0.5, y: -0.248, loc: (0.500450045, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.248, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 7),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.1111, h: 0.2444, x: 0.499999, y: 0.1917, loc: (0.500450045, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 8),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 1.5748, h: 0.5, x: 0.499999, y: 0.25, loc: (0.5, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.499999, y: 0.25, y_inches: true, xcon: 5, ycon: 0, glue: false, tip: "Moves the text block" }],
        span: Some((-1.57480315, 0.0)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 9),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.113, h: 0.414, x: 0.5, y: -0.207, loc: (0.500450045, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.207, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 10),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.226, h: 0.207, x: 0.5, y: -0.103, loc: (0.500450045, 0.5) },
        handles: &[
            Handle { row: "Text", x: 0.5, y: -0.103, y_inches: false, xcon: 2, ycon: 7, glue: true, tip: "Moves the text block" },
            Handle { row: "visSSTXT", x: 0.5, y: -0.103, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" },
        ],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 11),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.500101605, 0.499949202) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 12),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Line { w: 0.0, h: 0.1556, x: 0.4999736, y: -0.0778, loc: (0.5, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.4999736, y: -0.0778, y_inches: true, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 13),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.4999736, y: 0.0, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.4999736, y: 0.0, y_inches: true, xcon: 0, ycon: 0, glue: false, tip: "Sets how far the line bows" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 14),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.353538113, y: 0.0, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.70714807, y: 0.4921, y_inches: true, xcon: 4, ycon: 1, glue: false, tip: "Moves the bend" }],
        span: Some((0.984251969, 0.984251969)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 15),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.9999472, y: 0.4921, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.9999472, y: 0.9843, y_inches: true, xcon: 2, ycon: 4, glue: true, tip: "Moves the bend" }],
        span: Some((-0.492125984, 0.0)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 16),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 1.414256138, y: 0.0, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 1.414256138, y: 0.4921, y_inches: true, xcon: 4, ycon: 2, glue: true, tip: "Moves the bend" }],
        span: Some((0.492125984, -0.492125984)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 17),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.282, h: 0.621, x: 0.5, y: -0.31, loc: (0.500450045, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.31, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 18),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        // The block below the ball, 5 of the box wide (30 mm at the drop size) where the spec's is that of an empty block: a word stays on one line under it.
        block: Block::Share { w: 5.0, h: 1.035, x: 0.5, y: -0.517, loc: (0.500450045, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.517, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 19),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.141, h: 1.035, x: 0.5, y: -0.517, loc: (0.500450045, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.517, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 20),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.4999736, y: 0.0, loc: (0.5, 0.5) },
        handles: &[Handle { row: "Row_1", x: 0.4999736, y: 0.0, y_inches: true, xcon: 0, ycon: 0, glue: false, tip: "Sets how far the line bows" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 21),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.4999736, y: 0.125, loc: (0.5, 0.5) },
        handles: &[Handle { row: "zigzag", x: 0.4999736, y: 0.125, y_inches: true, xcon: 0, ycon: 1, glue: false, tip: "Moves the bend" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra { identity: (457, 22), align: (1, 1), margins: [4.0, 4.0, 4.0, 4.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (457, 23), align: (1, 1), margins: [4.0, 4.0, 4.0, 4.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (457, 24), align: (1, 1), margins: [4.0, 4.0, 4.0, 4.0], text_pt: 8.0, ..Extra::NONE },
    Extra { identity: (457, 25), align: (1, 1), margins: [4.0, 4.0, 4.0, 4.0], text_pt: 8.0, ..Extra::NONE },
    Extra {
        identity: (457, 26),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.75, loc: (0.5, 0.500101605) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: 0.75, y_inches: false, xcon: 5, ycon: 0, glue: false, tip: "Moves the text block" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 27),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.113, h: 0.276, x: 0.5, y: -0.138, loc: (0.500450045, 0.5) },
        handles: &[Handle { row: "visSSTXT", x: 0.5, y: -0.138, y_inches: false, xcon: 5, ycon: 2, glue: false, tip: "Moves the text block" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 28),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: 0.5, y_inches: false, xcon: 0, ycon: 1, glue: false, tip: "Sets the width of the interval" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 29),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        handles: &[Handle { row: "boxW", x: 0.512, y: 0.5, y_inches: false, xcon: 4, ycon: 1, glue: false, tip: "Sets the box's width" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (457, 30),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.5, h: 0.444, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 1),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Accounting)),
        words: "Accounting",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 2),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.375, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::AccountsPayable)),
        words: "Accounts Payable",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 3),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.375, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::AccountsReceivable)),
        words: "Accounts Receivable",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 4),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Bank)),
        words: "Bank",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 5),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Finance)),
        words: "Finance",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 6),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.375, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Payroll)),
        words: "Payroll",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 7),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Treasurer)),
        words: "Treasurer",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 8),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Board)),
        words: "Board of Directors",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 9),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Management)),
        words: "Management",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 10),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[
            Handle {
                row: "Row_1",
                x: 0.157,
                y: 0.204,
                y_inches: false,
                xcon: 1,
                ycon: 0,
                glue: true,
                tip: "Raises or lowers the beam of the pictured scales",
            },
            Handle { row: "Row_2", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" },
        ],
        draw: Draw::Picture(Picture::Art(Art::Legal)),
        words: "Legal Department",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 11),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::QualityAssurance)),
        words: "Quality Assurance",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 12),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Research)),
        words: "Research & Development",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 13),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Marketing)),
        words: "Marketing",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 14),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Sales)),
        words: "Sales",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 15),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::International)),
        words: "International Division",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 16),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::International)),
        words: "International Marketing",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 17),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::International)),
        words: "International Sales",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 18),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::CustomerService)),
        words: "Customer Service",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 19),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Manufacturing)),
        words: "Manufacturing",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 20),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Inventory)),
        words: "Inventory",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 21),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[
            Handle {
                row: "Row_1",
                x: 0.35,
                y: 0.117,
                y_inches: false,
                xcon: 1,
                ycon: 0,
                glue: true,
                tip: "Raises or lowers the fork of the pictured truck",
            },
            Handle { row: "Row_2", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" },
        ],
        draw: Draw::Picture(Picture::Art(Art::Warehouse)),
        words: "Warehouse",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 22),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Shipping)),
        words: "Distribution",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 23),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Shipping)),
        words: "Shipping",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 24),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.125, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Receiving)),
        words: "Receiving",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 25),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Packaging)),
        words: "Packaging",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 26),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Purchasing)),
        words: "Purchasing",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 27),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.375, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Suppliers)),
        words: "Suppliers",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 28),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.375, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::MotorPool)),
        words: "Motorpool",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 29),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.15, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::CopyCenter)),
        words: "Copy Center",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 30),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::MailService)),
        words: "Mail Room",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 31),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.375, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Own(Own::MailRoom)),
        words: "Mail Room",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 32),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Publications)),
        words: "Publications",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 33),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Reception)),
        words: "Reception",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 34),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Telecommunications)),
        words: "Telecommunications",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 35),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::InformationServices)),
        words: "Information Systems",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 36),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Person)),
        words: "Person 1",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 37),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::Employee)),
        words: "Person 2",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 38),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        handles: &[Handle { row: "Row_1", x: 0.5, y: -0.25, y_inches: false, xcon: 0, ycon: 0, glue: true, tip: "Moves the text block" }],
        draw: Draw::Picture(Picture::Art(Art::HumanResources)),
        words: "Personnel",
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 39),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.0, y: -1.1811, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 40),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.500025456, y: 0.315, loc: (0.5, 0.5) },
        handles: &[Handle {
            row: "Row_1",
            x: 0.500025456,
            y: 0.315,
            y_inches: true,
            xcon: 0,
            ycon: 0,
            glue: true,
            tip: "Moves the point where the line turns into a curve",
        }],
        span: Some((-0.787401575, -0.787401575)),
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 41),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.500127, 0.500127) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (458, 42),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 1.0, h: 0.75, x: 0.5, y: 0.625, loc: (0.500101605, 0.499864535) },
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (459, 1),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Share { w: 0.099, h: 0.0, x: 0.5, y: 0.0, loc: (0.500450045, 0.5) },
        handles: &[Handle { row: "TextPos", x: 0.5, y: -0.226, y_inches: false, xcon: 2, ycon: 7, glue: false, tip: "Moves the text block" }],
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (459, 2),
        align: (1, 1),
        margins: [0.0, 0.0, 0.0, 0.0],
        block: Block::Share { w: 1.0, h: 1.0, x: 0.5, y: 0.5, loc: (0.5, 0.49970006) },
        handles: &[Handle { row: "visDDShapePos", x: 0.5, y: 0.5, y_inches: false, xcon: 0, ycon: 0, glue: false, tip: "Moves the breakdown mark" }],
        text_pt: 8.0,
        ..Extra::NONE
    },
    Extra {
        identity: (459, 3),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.211, h: 0.649, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 12.0,
        ..Extra::NONE
    },
    Extra {
        identity: (459, 4),
        align: (1, 1),
        margins: [2.0, 2.0, 2.0, 2.0],
        block: Block::Share { w: 0.151, h: 0.79, x: 0.5, y: 0.5, loc: (0.5, 0.5) },
        text_pt: 6.0,
        ..Extra::NONE
    },
    Extra {
        identity: (459, 5),
        align: (1, 1),
        margins: [4.0, 4.0, 4.0, 4.0],
        block: Block::Line { w: 0.5556, h: 0.2444, x: 0.088366568, y: -1.0335, loc: (0.5, 0.5) },
        text_pt: 8.0,
        ..Extra::NONE
    },
];
pub(super) static ALIASES: [crate::stencil::family::Alias; 0] = [];
/// The search words of a master, by id (field M1).
pub(super) fn words(id: &str) -> &'static str {
    match id {
        "compliance.risk" => "risk threat hazard compliance",
        "compliance.control" => "control safeguard mitigation compliance",
        "compliance.assertion" => "assertion claim statement compliance",
        "compliance.input" => "input in source",
        "compliance.output" => "output out result",
        "compliance.reviewer" => "reviewer auditor person checker",
        "compliance.role" => "role owner person responsibility",
        "epc.event" => "event state trigger epc",
        "epc.function" => "function activity task epc",
        "epc.process-path" => "process path interface link subprocess",
        "epc.xor" => "xor exclusive or connector gateway",
        "epc.or" => "or connector gateway",
        "epc.and" => "and connector gateway parallel",
        "epc.organizational-unit" => "organizational unit department role epc",
        "epc.information-material" => "information material data object",
        "epc.main-process" => "main process value chain epc",
        "epc.component" => "component system part",
        "epc.enterprise-area" => "enterprise area domain",
        "epc.process-group" => "process group epc",
        "fault-tree.and-gate" => "and gate fault tree all",
        "fault-tree.or-gate" => "or gate fault tree any",
        "fault-tree.priority-and-gate" => "priority and sequence gate",
        "fault-tree.exclusive-or-gate" => "exclusive or xor gate",
        "fault-tree.inhibit-gate" => "inhibit gate condition",
        "fault-tree.voting-gate" => "voting gate m out of n k",
        "fault-tree.event" => "event top intermediate fault",
        "fault-tree.basic-event" => "basic event root cause failure",
        "fault-tree.undeveloped-event" => "undeveloped event diamond",
        "fault-tree.house-event" => "house event normal switch",
        "fault-tree.conditional-event" => "conditional event condition ellipse",
        "fault-tree.transfer-symbol" => "transfer continuation link triangle",
        "cause-effect.effect" => "effect spine problem fishbone ishikawa",
        "cause-effect.fish-frame" => "fish frame border fishbone",
        "cause-effect.category-1" => "category cause group bone",
        "cause-effect.category-2" => "category cause group bone",
        "cause-effect.primary-cause-1" => "primary cause reason",
        "cause-effect.primary-cause-2" => "primary cause reason",
        "cause-effect.secondary-cause-1" => "secondary cause sub-cause",
        "cause-effect.secondary-cause-2" => "secondary cause sub-cause",
        "cause-effect.secondary-cause-3" => "secondary cause sub-cause",
        "cause-effect.secondary-cause-4" => "secondary cause sub-cause",
        "cause-effect.secondary-cause-5" => "secondary cause sub-cause",
        "cause-effect.secondary-cause-6" => "secondary cause sub-cause",
        "audit.tagged-process" => "process step tag audit task",
        "audit.divided-process" => "process divided two part split",
        "audit.lined-shaded-process" => "process shaded lined band",
        "audit.multi-proc-doc" => "multiple process documents stack copies",
        "audit.event" => "event trigger occurrence",
        "audit.divided-event" => "event divided two part",
        "audit.decision" => "decision question yes no diamond",
        "audit.terminator" => "start end terminal terminator",
        "audit.tagged-document" => "document paper form tag audit",
        "audit.lined-document" => "document lined band",
        "audit.multi-document" => "documents copies multiple stack",
        "audit.i-o" => "input output i/o data parallelogram",
        "audit.manual-input" => "manual input keyboard entry typing",
        "audit.manual-operation" => "manual operation by hand offline step",
        "audit.display" => "display screen monitor output",
        "audit.data-transmission" => "transmission communication link network send",
        "audit.database" => "database storage store cylinder",
        "audit.disk-storage" => "disk storage direct access",
        "audit.magnetic-tape" => "tape sequential storage",
        "audit.manual-file" => "file offline paper storage",
        "audit.diskette-1" => "diskette floppy removable disk",
        "audit.diskette-2" => "diskette floppy removable disk",
        "audit.check-1-audit" => "check tick verified audit mark",
        "audit.check-2-audit" => "check tick verified audit mark",
        "audit.compare-1" => "compare match reconcile audit mark",
        "audit.compare-2" => "compare match reconcile audit mark",
        "audit.reference-point" => "reference annotation working paper pointer",
        "audit.on-page-reference" => "on-page reference connector jump circle",
        "audit.off-page-reference" => "off-page reference link page jump",
        "audit.title-block" => "title block header author date page number",
        "audit.note-block" => "notes note block comments remarks",
        "it-service.person" => "person user agent people",
        "it-service.service-desk" => "service desk help support",
        "it-service.committee" => "committee board cab group",
        "it-service.department" => "department team group",
        "it-service.vendor" => "vendor supplier third party",
        "it-service.incident" => "incident ticket outage problem",
        "it-service.service-request" => "service request ticket",
        "it-service.request-for-change" => "request for change rfc",
        "it-service.agreement" => "agreement sla contract",
        "it-service.configuration-management-database" => "cmdb configuration database store",
        "it-service.knowledge-base" => "knowledge base kb articles",
        "process-improvement.process" => "process step task",
        "process-improvement.decision" => "decision yes no diamond",
        "process-improvement.subprocess" => "subprocess predefined process sub-process",
        "process-improvement.start-end" => "start end terminator terminal",
        "process-improvement.document" => "document paper report",
        "process-improvement.data" => "data input output parallelogram",
        "process-improvement.database" => "database storage cylinder",
        "process-improvement.external-data" => "external data stored outside",
        "process-improvement.custom-1" => "custom step user symbol",
        "process-improvement.custom-2" => "custom step user symbol",
        "process-improvement.custom-3" => "custom step user symbol",
        "process-improvement.custom-4" => "custom step user symbol",
        "process-improvement.on-page-reference" => "on-page reference connector circle",
        "process-improvement.off-page-reference" => "off-page reference link page",
        "process-improvement.dynamic-connector" => "connector flow line",
        "house-of-quality.complete" => "house of quality qfd complete matrix roof",
        "house-of-quality.matrix" => "matrix grid house of quality",
        "house-of-quality.rows-and-columns" => "rows columns grid",
        "house-of-quality.row-block" => "rows block labels",
        "house-of-quality.column-block" => "columns block labels",
        "house-of-quality.row-labels" => "row labels",
        "house-of-quality.column-labels" => "column labels slant",
        "house-of-quality.columns-slanted" => "columns slanted labels",
        "house-of-quality.correlation-matrix" => "correlation matrix roof triangle",
        "house-of-quality.row" => "row cells",
        "house-of-quality.column" => "column cells",
        "house-of-quality.ratings" => "rating strong medium weak symbol",
        "house-of-quality.value" => "value number cell",
        "house-of-quality.correlations" => "correlation positive negative roof",
        "tqm.operation" => "operation process chart work circle",
        "tqm.operation-inspection" => "operation inspection combined",
        "tqm.inspection-measurement" => "inspection measurement check",
        "tqm.transportation" => "transportation move transport",
        "tqm.storage" => "storage store stock",
        "tqm.inbound-goods" => "inbound goods receiving delivery",
        "tqm.delay" => "delay wait queue",
        "tqm.issue" => "issue problem concern",
        "tqm.connected-issues" => "issues connected related",
        "tqm.procedure" => "procedure instructions document",
        "tqm.organization-function" => "function organisation department",
        "tqm.2-part-function" => "function two part owner",
        "tqm.external-organization" => "external organisation customer supplier",
        "tqm.external-process" => "external process outsourced",
        "tqm.metric" => "metric measure kpi",
        "tqm.2-part-metric" => "metric two part target",
        "tqm.decision-1-tqm" => "decision yes no",
        "tqm.decision-2-tqm" => "decision wide",
        "tqm.multi-in-out-decision" => "decision multiple inputs outputs",
        "tqm.system-database" => "database system storage",
        "tqm.system-support" => "system support computer",
        "tqm.system-function" => "system function automated",
        "tqm.fabrication" => "fabrication make operation mark",
        "tqm.move" => "move transport mark",
        "tqm.store" => "store storage mark",
        "tqm.inspection" => "inspection check mark",
        "tqm.selectable-process" => "selectable process chart marks row",
        "tqm.work-flow-loop-1" => "loop rework return",
        "tqm.work-flow-loop-2" => "loop rework return",
        "tqm.feedback-arrow" => "feedback arrow return",
        "tqm.connector-tqm" => "connector on-page reference circle",
        "tqm.off-page-reference" => "off-page reference link page",
        "tqm.x-function-vert" => "cross-functional swimlane vertical bands",
        "tqm.x-function-horiz" => "cross-functional swimlane horizontal bands",
        "tqm.force-field-analysis" => "force-field forces change analysis",
        "tqm.effect" => "effect spine fishbone",
        "tqm.category" => "category cause group bone",
        "tqm.cause-1" => "cause primary",
        "tqm.cause-2" => "cause primary",
        "tqm.cause-3" => "cause primary",
        "tqm.fish-frame" => "fish frame fishbone",
        "tqm.dynamic-connector" => "connector link line",
        "tqm.line-connector" => "line connector straight",
        "tqm.line-curve-connector" => "curve connector line",
        "tqm.result" => "result yes decision line",
        "tqm.no-result" => "no result decision line",
        "tqm.branch-return" => "branch return loop",
        "tqm.branch-no-return" => "branch no return exit",
        "tqm.interrupt" => "interrupt break stop",
        "tqm.external-control" => "external control input",
        "tqm.refinement" => "refinement concurrence line",
        "tqm.text-block-8pt" => "text label 8 pt",
        "value-stream.process" => "process step cycle time operator",
        "value-stream.customer-supplier" => "customer supplier factory outside",
        "value-stream.production-control" => "production control scheduling planning",
        "value-stream.data-table" => "data box table metrics",
        "value-stream.vsm" => "vsm mark",
        "value-stream.inventory" => "inventory stock wip triangle",
        "value-stream.push-arrow" => "push arrow material flow",
        "value-stream.shipment-arrow" => "shipment arrow delivery",
        "value-stream.shipment-truck" => "truck shipment delivery",
        "value-stream.supermarket" => "supermarket store pull",
        "value-stream.safety-buffer-stock" => "safety stock buffer reserve",
        "value-stream.fifo-lane" => "fifo lane queue",
        "value-stream.pull-arrow-1" => "pull arrow withdrawal",
        "value-stream.pull-arrow-2" => "pull arrow bend",
        "value-stream.pull-arrow-3" => "pull arrow return",
        "value-stream.pull-arrow-4" => "pull arrow corner",
        "value-stream.physical-pull" => "physical pull withdrawal",
        "value-stream.sequenced-pull-ball" => "sequenced pull ball order",
        "value-stream.load-leveling" => "load levelling heijunka mix",
        "value-stream.manual-information" => "manual information paper flow",
        "value-stream.electronic-information" => "electronic information edi signal",
        "value-stream.production-kanban" => "kanban production card",
        "value-stream.withdrawal-kanban" => "kanban withdrawal card",
        "value-stream.batch-kanban" => "kanban batch cards",
        "value-stream.batch-withdrawal-kanban" => "kanban batch withdrawal",
        "value-stream.signal-kanban" => "kanban signal triangle",
        "value-stream.kanban-post" => "kanban post mailbox collection",
        "value-stream.timeline-segment" => "timeline segment lead time value added",
        "value-stream.timeline-total" => "timeline total lead time",
        "value-stream.kaizen-burst" => "kaizen improvement burst starburst",
        "work-flow-diagram.accounting" => "accounting department work flow",
        "work-flow-diagram.accounts-payable" => "accounts payable department work flow",
        "work-flow-diagram.accounts-receivable" => "accounts receivable department work flow",
        "work-flow-diagram.bank" => "bank department work flow",
        "work-flow-diagram.finance" => "finance department work flow",
        "work-flow-diagram.payroll" => "payroll department work flow",
        "work-flow-diagram.treasurer" => "treasurer department work flow",
        "work-flow-diagram.board-of-directors" => "board of directors department work flow",
        "work-flow-diagram.management" => "management department work flow",
        "work-flow-diagram.legal-department" => "legal department work flow",
        "work-flow-diagram.quality-assurance" => "quality assurance department work flow",
        "work-flow-diagram.research-and-development" => "research & development department work flow",
        "work-flow-diagram.marketing" => "marketing department work flow",
        "work-flow-diagram.sales-pr" => "sales pr department work flow",
        "work-flow-diagram.international-division" => "international division department work flow",
        "work-flow-diagram.international-marketing" => "international marketing department work flow",
        "work-flow-diagram.international-sales" => "international sales department work flow",
        "work-flow-diagram.customer-service" => "customer service department work flow",
        "work-flow-diagram.manufacturing" => "manufacturing department work flow",
        "work-flow-diagram.inventory" => "inventory department work flow",
        "work-flow-diagram.warehouse" => "warehouse department work flow",
        "work-flow-diagram.distribution" => "distribution department work flow",
        "work-flow-diagram.shipping" => "shipping department work flow",
        "work-flow-diagram.receiving" => "receiving department work flow",
        "work-flow-diagram.packaging" => "packaging department work flow",
        "work-flow-diagram.purchasing" => "purchasing department work flow",
        "work-flow-diagram.suppliers" => "suppliers department work flow",
        "work-flow-diagram.motorpool" => "motorpool department work flow",
        "work-flow-diagram.copy-center" => "copy center department work flow",
        "work-flow-diagram.mailroom-1" => "mailroom 1 department work flow",
        "work-flow-diagram.mailroom-2" => "mailroom 2 department work flow",
        "work-flow-diagram.publications" => "publications department work flow",
        "work-flow-diagram.reception" => "reception department work flow",
        "work-flow-diagram.telecom" => "telecom department work flow",
        "work-flow-diagram.information-systems" => "information systems department work flow",
        "work-flow-diagram.person-1" => "person 1 department work flow",
        "work-flow-diagram.person-2" => "person 2 department work flow",
        "work-flow-diagram.personnel-staff" => "personnel staff department work flow",
        "work-flow-diagram.dynamic-connector" => "connector flow line",
        "work-flow-diagram.line-curve-connector" => "curve connector line",
        "work-flow-diagram.on-page-reference" => "on-page reference connector circle",
        "work-flow-diagram.off-page-reference" => "off-page reference link page",
        "drill-down.pivot-node" => "node drill-down data summary tree",
        "drill-down.pivot-breakdown" => "breakdown category collapse",
        "drill-down.pivot-title" => "title drill-down",
        "drill-down.pivot-info" => "info data source legend",
        "drill-down.pivot-connector" => "connector tree line",
        _ => "",
    }
}
