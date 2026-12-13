//! The Connectors stencil (`connectors`, GUID series 352): the sixty-nine masters of in DiaCraft's own order, drawn by DiaCraft.
//!
//! **What the table says.** A master is named and placed as the spec's table (S-R6) says, its sizes, drop vector, handle places, connection points, locks, text block, style, glue type and
//! menu are the observed ones (M5 to M14), and its figure is our own drawing of the spec's words about the look (M18). A link's ends are its begin and its end: its frame follows them
//! ([`Frame`]) and its figure follows the frame, its handles and its Shape Data. The routed **Dynamic connector** is the connector the Connector tool makes, with a master (S-R2).
//!
//! **Choices of ours**, where the spec says nothing: which end a figure starts at, what a handle moves in detail (M8 says "drag effect not seen"), the text positions a connector's menu steps
//! through, and the shape of the heads, dots, zigzags and bands.

use super::super::dress::{FieldDef, FieldKind};
use super::plan::{
    Align, Block, Effect, Frame, HAIR, Handle, High, Item, Look, PLAIN, Path, Plan, Seg, Setting, Straight, area, handle, hidden_row, item, label,
    line, separator, solid,
};
use crate::formatting::Rgb;

const WHITE: Rgb = Rgb(255, 255, 255);

// ---- looks ----------------------------------------------------------------------------------------------------------------------------------

/// A hairline ending in a solid arrowhead.
const ARROWED: Look = Look { end: 4, ..HAIR };
/// A band filled white.
const BAND: Look = Look { fill: Some(WHITE), ..HAIR };
/// Two or more lines with nothing between.
const HOLLOW: Look = Look { fill_pattern: 0, fill: None, ..HAIR };

// ---- settings (the `User` cells a menu item writes: constants) ----------------------------------------------------------------------------------

const POS_1: &[(&str, Setting)] = &[("TextPos", Setting::Number(1.0))];
const POS_2: &[(&str, Setting)] = &[("TextPos", Setting::Number(2.0))];
const BEND_ON: &[(&str, Setting)] = &[("TextPos", Setting::Bool(true))];
const BEND_OFF: &[(&str, Setting)] = &[("TextPos", Setting::Bool(false))];
const DIR_BOTH: &[(&str, Setting)] = &[("Dir", Setting::Number(0.0))];
const SHUT: &[(&str, Setting)] = &[("OpenEnd", Setting::Bool(false))];

// ---- menus ----------------------------------------------------------------------------------------------------------------------------------

const ARROWHEAD: Item = item("Arrowhead", "Change Arrowhead...", Effect::LineEnds);
const SPARE: Item = hidden_row("Spare");

/// A text that steps through the three places a connector's label has (`User.TextPos`, 0 to 2).
const BACK: Item = item("TextBack", "Move Text Backward", Effect::Step { cell: "TextPos", by: -1, low: 0, high: High::Fixed(2) });
const FORWARD: Item = item("TextForward", "Move Text Forward", Effect::Step { cell: "TextPos", by: 1, low: 0, high: High::Fixed(2) });
const THREE_LEGS: &[Item] = &[ARROWHEAD, separator("Sep"), BACK, FORWARD];
const BACK_ONLY: &[Item] = &[ARROWHEAD, separator("Sep"), BACK, SPARE];
const SQUARE_MENU: &[Item] = &[ARROWHEAD, separator("Sep"), BACK, FORWARD, SPARE];
const BEND_MENU: &[Item] = &[ARROWHEAD, item("OtherBend", "_Move Text To Other Bend", Effect::Toggle { cell: "TextPos" })];
const CURVE_MENU: &[Item] = &[ARROWHEAD, item("Straight", "_Set As Straight Line", Effect::Straighten(Straight::Bow))];
const WAVE_MENU: &[Item] = &[ARROWHEAD, item("Straight", "_Set As Straight Line", Effect::Straighten(Straight::Waves))];
const OPEN_END: &[Item] = &[item("OpenEnd", "Open Arrow End", Effect::Toggle { cell: "OpenEnd" })];

const HEADS: &[Item] = &[
    item("Both", "Both Directions", Effect::Choose { cell: "Dir", value: 0.0 }).marked(),
    item("Left", "Points Left", Effect::Choose { cell: "Dir", value: 1.0 }),
    item("Right", "Points Right", Effect::Choose { cell: "Dir", value: 2.0 }),
];
const DOT_ENDS: &[Item] = &[
    item("Both", "Both Endpoints", Effect::Choose { cell: "Dots", value: 0.0 }).marked(),
    item("Left", "Left Endpoint", Effect::Choose { cell: "Dots", value: 1.0 }),
    item("Right", "Right Endpoint", Effect::Choose { cell: "Dots", value: 2.0 }),
];
/// The five choices of the dotted mid arrow: which way the arrow points and which ends carry a dot, in one `User` cell.
const MID_DOTTED: &[Item] = &[
    item("RightBoth", "Points Right, Both Endpoints", Effect::Choose { cell: "Mode", value: 0.0 }).marked(),
    item("RightLeft", "Points Right, Left Endpoint", Effect::Choose { cell: "Mode", value: 1.0 }),
    item("RightRight", "Points Right, Right Endpoint", Effect::Choose { cell: "Mode", value: 2.0 }),
    item("LeftRight", "Points Left, Right Endpoint", Effect::Choose { cell: "Mode", value: 3.0 }),
    item("LeftLeft", "Points Left, Left Endpoint", Effect::Choose { cell: "Mode", value: 4.0 }),
];
const POINT_RIGHT: &[Item] = &[item("Right", "Points Right", Effect::Toggle { cell: "Right" }).marked()];

// ---- locks ----------------------------------------------------------------------------------------------------------------------------------

const HV: &[&str] = &["LockHeight", "LockVtxEdit"];
const HVR: &[&str] = &["LockHeight", "LockVtxEdit", "LockRotate"];
const HVCR: &[&str] = &["LockHeight", "LockVtxEdit", "LockCalcWH", "LockRotate"];
const HVC: &[&str] = &["LockHeight", "LockVtxEdit", "LockCalcWH"];
const H: &[&str] = &["LockHeight"];
const V: &[&str] = &["LockVtxEdit"];
/// A link whose theme effects are locked too (M13).
const VT: &[&str] = &["LockVtxEdit", "LockThemeEffects"];
/// The theme effects locked (M13), and no other lock.
const THEMED: &[&str] = &["LockThemeEffects"];
const VC: &[&str] = &["LockVtxEdit", "LockCalcWH"];
const HC: &[&str] = &["LockHeight", "LockCalcWH"];
const HCR: &[&str] = &["LockHeight", "LockCalcWH", "LockRotate"];
const HR: &[&str] = &["LockHeight", "LockRotate"];

/// A link along its own line: the frame turns with the ends and has the height `height`, the begin standing half way up.
const fn along(vector: (f64, f64), height: super::plan::F) -> Plan {
    Plan { frame: Frame::Rotating { height, base: "Height*0.5" }, vector, ..PLAIN }
}

/// A link along its own line with no height: the begin and the end stand on its base.
const fn flat(vector: (f64, f64)) -> Plan {
    Plan { frame: Frame::Rotating { height: "0", base: "0" }, vector, ..PLAIN }
}

// ---- the routing connectors -------------------------------------------------------------------------------------------------------------------

const ROUTED: Plan = Plan { frame: Frame::Routed, vector: (30.0, -30.0), locks: &["LockHeight", "LockCalcWH"], look: HAIR, glue: 2, ..PLAIN };

const UNIVERSAL: Plan = Plan {
    frame: Frame::Level,
    vector: (-20.0, -30.0),
    paths: &[line(&[
        Seg::M("0", "0"),
        Seg::L("0", "Controls.First.Y"),
        Seg::L("Controls.Second", "Controls.First.Y"),
        Seg::L("Controls.Third", "Height"),
        Seg::L("Width", "Height"),
    ])],
    handles: &[
        handle("First", "Width*0.5", "Height*0.5", (1, 3), "Move the first bend up or down").glues(),
        handle("Second", "Width*0.5", "Height*0.5", (5, 5), "Move the second bend").glues(),
        handle("Third", "Controls.Second", "Height", (5, 5), "Move the last bend").glues(),
    ],
    items: &[ARROWHEAD],
    locks: HVR,
    block: label(("Width*0.5", "Height*0.5")),
    glue: 3,
    ..PLAIN
};

/// Where leg `k` of the layout connector sets its coordinate: `Controls.Leg<k>`'s x for an odd leg and its y for an even one, when the first leg is level, and the other way when it is
/// upright; the last bend is the end.
const LAYOUT_USER: &[(&str, &str)] = &[
    ("Legs", "MAX(1,MIN(7,LOOKUP(Prop.LegCount,\"1;2;3;4;5;6;7\")+1))"),
    ("Vert", "STRSAME(Prop.1stLegDir,\"Vertical\")"),
    ("NX", "MAX(1,INT((User.Legs+1)/2))"),
    ("NY", "MAX(1,INT(User.Legs/2))"),
    ("C1", "IF(1>=User.Legs-1,IF(User.Vert,Height,Width),IF(User.Vert,Controls.Leg1.Y,Controls.Leg1))"),
    ("C2", "IF(2>=User.Legs-1,IF(User.Vert,Width,Height),IF(User.Vert,Controls.Leg2,Controls.Leg2.Y))"),
    ("C3", "IF(3>=User.Legs-1,IF(User.Vert,Height,Width),IF(User.Vert,Controls.Leg3.Y,Controls.Leg3))"),
    ("C4", "IF(4>=User.Legs-1,IF(User.Vert,Width,Height),IF(User.Vert,Controls.Leg4,Controls.Leg4.Y))"),
    ("C5", "IF(5>=User.Legs-1,IF(User.Vert,Height,Width),IF(User.Vert,Controls.Leg5.Y,Controls.Leg5))"),
    ("C6", "IF(6>=User.Legs-1,IF(User.Vert,Width,Height),IF(User.Vert,Controls.Leg6,Controls.Leg6.Y))"),
    ("TextLeg", "MAX(1,MIN(User.Legs,User.TextPos))"),
    ("P0X", "0"),
    ("P0Y", "0"),
    ("P1X", "IF(1<User.Legs,IF(User.Vert,0,User.C1),Width)"),
    ("P1Y", "IF(1<User.Legs,IF(User.Vert,User.C1,0),Height)"),
    ("P2X", "IF(2<User.Legs,IF(User.Vert,User.C2,User.C1),Width)"),
    ("P2Y", "IF(2<User.Legs,IF(User.Vert,User.C1,User.C2),Height)"),
    ("P3X", "IF(3<User.Legs,IF(User.Vert,User.C2,User.C3),Width)"),
    ("P3Y", "IF(3<User.Legs,IF(User.Vert,User.C3,User.C2),Height)"),
    ("P4X", "IF(4<User.Legs,IF(User.Vert,User.C4,User.C3),Width)"),
    ("P4Y", "IF(4<User.Legs,IF(User.Vert,User.C3,User.C4),Height)"),
    ("P5X", "IF(5<User.Legs,IF(User.Vert,User.C4,User.C5),Width)"),
    ("P5Y", "IF(5<User.Legs,IF(User.Vert,User.C5,User.C4),Height)"),
    ("P6X", "IF(6<User.Legs,IF(User.Vert,User.C6,User.C5),Width)"),
    ("P6Y", "IF(6<User.Legs,IF(User.Vert,User.C5,User.C6),Height)"),
    (
        "TextX",
        "IF(User.TextLeg<=1,(User.P0X+User.P1X)*0.5,IF(User.TextLeg<=2,(User.P1X+User.P2X)*0.5,IF(User.TextLeg<=3,(User.P2X+User.P3X)*0.5,IF(User.TextLeg<=4,(User.P3X+User.P4X)*0.5,IF(User.TextLeg<=5,(User.P4X+User.P5X)*0.5,IF(User.TextLeg<=6,(User.P5X+User.P6X)*0.5,(User.P6X+Width)*0.5))))))",
    ),
    (
        "TextY",
        "IF(User.TextLeg<=1,(User.P0Y+User.P1Y)*0.5,IF(User.TextLeg<=2,(User.P1Y+User.P2Y)*0.5,IF(User.TextLeg<=3,(User.P2Y+User.P3Y)*0.5,IF(User.TextLeg<=4,(User.P3Y+User.P4Y)*0.5,IF(User.TextLeg<=5,(User.P4Y+User.P5Y)*0.5,IF(User.TextLeg<=6,(User.P5Y+User.P6Y)*0.5,(User.P6Y+Height)*0.5))))))",
    ),
];

/// The Shape Data of the layout connector (M10).
pub(super) const LAYOUT_DATA: [FieldDef; 2] = [
    FieldDef { row: "1stLegDir", label: "Direction of 1st leg", kind: FieldKind::FixedList("Horizontal;Vertical"), value: "Horizontal", prompt: "" },
    FieldDef { row: "LegCount", label: "Number of legs", kind: FieldKind::FixedList("1;2;3;4;5;6;7"), value: "2", prompt: "" },
];

const LAYOUT: Plan = Plan {
    frame: Frame::Level,
    vector: (20.0, -20.0),
    paths: &[line(&[
        Seg::M("0", "0"),
        Seg::L("User.P1X", "User.P1Y"),
        Seg::L("User.P2X", "User.P2Y"),
        Seg::L("User.P3X", "User.P3Y"),
        Seg::L("User.P4X", "User.P4Y"),
        Seg::L("User.P5X", "User.P5Y"),
        Seg::L("User.P6X", "User.P6Y"),
        Seg::L("Width", "Height"),
    ])],
    handles: &[
        handle("Leg1", "IF(User.Vert,Width*0.5,Width*1/User.NX)", "IF(User.Vert,Height*1/User.NX,Height*0.5)", (5, 1), "Move bend 2"),
        handle("Leg2", "IF(User.Vert,Width*1/User.NY,Width*0.5)", "IF(User.Vert,Height*0.5,Height*1/User.NY)", (1, 5), "Move bend 3"),
        handle("Leg3", "IF(User.Vert,Width*0.5,Width*2/User.NX)", "IF(User.Vert,Height*2/User.NX,Height*0.5)", (5, 1), "Move bend 4"),
        handle("Leg4", "IF(User.Vert,Width*2/User.NY,Width*0.5)", "IF(User.Vert,Height*0.5,Height*2/User.NY)", (1, 5), "Move bend 5"),
        handle("Leg5", "IF(User.Vert,Width*0.5,Width*3/User.NX)", "IF(User.Vert,Height*3/User.NX,Height*0.5)", (5, 1), "Move bend 6"),
        handle("Leg6", "IF(User.Vert,Width*3/User.NY,Width*0.5)", "IF(User.Vert,Height*0.5,Height*3/User.NY)", (1, 5), "Move bend 7"),
    ],
    user: LAYOUT_USER,
    settings: &[("TextPos", Setting::Number(2.0))],
    items: &[
        ARROWHEAD,
        separator("Sep"),
        item("TextBack", "Move Text Backward", Effect::Step { cell: "TextPos", by: -1, low: 1, high: High::Cell("Legs") }),
        item("Configure", "_Configure Connector...", Effect::ShapeData(&["1stLegDir", "LegCount"])),
        SPARE,
    ],
    locks: HC,
    block: label(("User.TextX", "User.TextY")),
    ..PLAIN
};

const LINE: Plan = Plan {
    paths: &[line(&[Seg::M("0", "0"), Seg::A { to: ("Width", "0"), via: ("Controls.Bow", "Controls.Bow.Y") }])],
    handles: &[handle("Bow", "Width*0.5", "0", (0, 0), "Bow the line")],
    items: &[ARROWHEAD, SPARE],
    locks: HV,
    block: label(("Controls.Bow", "Controls.Bow.Y")),
    glue: 3,
    ..flat((0.0, -20.0))
};

const ANGLED: Plan = Plan {
    frame: Frame::Flipped,
    vector: (20.0, -20.0),
    paths: &[line(&[Seg::M("0", "0"), Seg::L("Controls.Bend", "Controls.Bend.Y"), Seg::L("Width", "Height")])],
    handles: &[handle("Bend", "0", "{5}", (1, 2), "Move the bend")],
    items: &[ARROWHEAD],
    locks: HVCR,
    block: label(("{7.06}", "{1.89}")),
    ..PLAIN
};

const LINE_ARC: Plan = Plan {
    paths: &[line(&[Seg::M("0", "0"), Seg::A { to: ("Width", "0"), via: ("Controls.Bow", "Controls.Bow.Y") }])],
    handles: &[handle("Bow", "Width*0.5", "{5}", (0, 0), "Set the bulge")],
    items: CURVE_MENU,
    locks: HV,
    block: label(("Controls.Bow", "Controls.Bow.Y")),
    glue: 3,
    ..flat((-20.0, -20.0))
};

const LINE_CURVE: Plan = Plan {
    paths: &[line(&[
        Seg::M("0", "0"),
        Seg::A { to: ("Controls.Bow", "Controls.Bow.Y"), via: ("Controls.Bow*0.42", "Controls.Bow.Y*0.74") },
        Seg::A { to: ("Width", "0"), via: ("Controls.Bow+(Width-Controls.Bow)*0.62", "Controls.Bow.Y*0.5") },
    ])],
    handles: &[handle("Bow", "Width*0.625", "{5}", (0, 0), "Set the bulge")],
    items: CURVE_MENU,
    points: &[("Width*0.5", "0")],
    locks: HV,
    block: label(("Controls.Bow", "Controls.Bow.Y")),
    glue: 3,
    ..flat((-20.0, -20.0))
};

const CURVE_1: Plan = Plan {
    paths: &[line(&[
        Seg::M("0", "0"),
        Seg::A { to: ("Controls.Second", "0"), via: ("Controls.First", "Controls.First.Y") },
        Seg::A { to: ("Width", "0"), via: ("(Controls.Second+Width)*0.5", "-Controls.First.Y") },
    ])],
    handles: &[
        handle("First", "Width*0.25", "{3.54}", (1, 0), "Set the first bulge"),
        handle("Second", "Width*0.5", "0", (0, 1), "Move where the curve crosses"),
    ],
    items: &[ARROWHEAD],
    points: &[("Width*0.25", "0")],
    locks: HV,
    block: label(("Controls.Second", "0")),
    glue: 3,
    ..flat((30.0, -30.0))
};

const BOW_PATHS: &[Path] = &[line(&[Seg::M("0", "0"), Seg::A { to: ("Width", "0"), via: ("Controls.Bow", "Controls.Bow.Y") }])];
const BOW_HANDLES: &[Handle] = &[handle("Bow", "Width*0.5", "{6.74}", (1, 0), "Set the bow").glues()];

/// A single bow whose height is the handle's: curve connect 2 and 3, which differ in the way they are laid on drop.
const fn bowed(vector: (f64, f64)) -> Plan {
    Plan {
        frame: Frame::Rotating { height: "MAX({0.5},ABS(Controls.Bow.Y))", base: "0" },
        vector,
        paths: BOW_PATHS,
        handles: BOW_HANDLES,
        items: &[ARROWHEAD],
        locks: H,
        block: Block { size: ("{20}", "{6.74}"), ..label(("Controls.Bow", "Controls.Bow.Y")) },
        glue: 3,
        ..PLAIN
    }
}

const WAVE_PATHS: &[Path] = &[line(&[
    Seg::M("0", "0"),
    Seg::A { to: ("(Controls.First+Controls.Second)*0.5", "0"), via: ("Controls.First", "Controls.First.Y") },
    Seg::A { to: ("Width", "0"), via: ("Controls.Second", "Controls.Second.Y") },
])];

/// A line with one wave between its ends: the first handle sets one crest and the second the other.
const fn wave(locks: &'static [&'static str], points: &'static [super::plan::Xy]) -> Plan {
    Plan { paths: WAVE_PATHS, items: WAVE_MENU, points, locks, block: label(("Width*0.5", "0")), glue: 3, ..flat((-20.0, 0.0)) }
}

const WAVY_1: Plan = Plan {
    handles: &[handle("First", "Width*0.375", "{2.5}", (0, 0), "Set the crest"), handle("Second", "Width*0.625", "{-2.5}", (0, 0), "Set the trough")],
    ..wave(HV, &[("0", "0"), ("Width", "0")])
};

const WAVY_2: Plan = Plan {
    handles: &[
        handle("First", "Width*0.25", "{-5}", (0, 0), "Set the trough").glues(),
        handle("Second", "Width*0.75", "{5}", (0, 0), "Set the crest").glues(),
    ],
    ..wave(H, &[])
};

// ---- the side-to-side connectors --------------------------------------------------------------------------------------------------------------

/// A level link of right-angled legs with the text on a place it steps through: `User.TextPos` 0 to 2, `(x, y)` for each.
const fn legs(frame: Frame, vector: (f64, f64)) -> Plan {
    Plan {
        frame,
        vector,
        block: label((
            "IF(User.TextPos=0,User.T0X,IF(User.TextPos=1,User.T1X,User.T2X))",
            "IF(User.TextPos=0,User.T0Y,IF(User.TextPos=1,User.T1Y,User.T2Y))",
        )),
        ..PLAIN
    }
}

/// Three legs out level, across upright and in level, the handle on the middle leg.
const OUT_ACROSS_IN: &[Path] = &[line(&[Seg::M("0", "0"), Seg::L("Controls.Mid", "0"), Seg::L("Controls.Mid", "Height"), Seg::L("Width", "Height")])];
const SIDE_USER: &[(&str, &str)] = &[
    ("T0X", "Controls.Mid*0.5"),
    ("T0Y", "0"),
    ("T1X", "Controls.Mid"),
    ("T1Y", "Height*0.5"),
    ("T2X", "(Controls.Mid+Width)*0.5"),
    ("T2Y", "Height"),
];

const SIDE_1: Plan = Plan {
    paths: OUT_ACROSS_IN,
    handles: &[handle("Mid", "Width*0.5", "Height*0.5", (0, 1), "Move the middle leg")],
    user: SIDE_USER,
    settings: POS_1,
    items: THREE_LEGS,
    locks: HVR,
    ..legs(Frame::Flipped, (20.0, -20.0))
};

const SIDE_2: Plan = Plan {
    paths: &[line(&[
        Seg::M("0", "0"),
        Seg::L("Controls.Offset", "0"),
        Seg::L("Controls.Offset", "Controls.Bend.Y*2"),
        Seg::L("Width", "Controls.Bend.Y*2"),
        Seg::L("Width", "Height"),
    ])],
    // M8: the bend handle stands at half the height, halfway between the first leg and the arriving one, which is twice as far from the begin end as the handle is.
    handles: &[
        handle("Bend", "Width*0.5", "Height*0.5", (1, 0), "Move the arriving leg"),
        handle("Offset", "{-5}", "Height*0.25", (2, 1), "Set the bend's offset"),
    ],
    // The second and third places are level with the handle, halfway between the two level legs, so they follow the bend: the second on the upright leg, the third in the middle of the box. On drop
    // the third is on the handle, where the label of a dropped link stands (M6).
    user: &[
        ("T0X", "Controls.Offset*0.5"),
        ("T0Y", "0"),
        ("T1X", "Controls.Offset"),
        ("T1Y", "Controls.Bend.Y"),
        ("T2X", "Width*0.5"),
        ("T2Y", "Controls.Bend.Y"),
    ],
    settings: POS_2,
    items: THREE_LEGS,
    locks: HVR,
    ..legs(Frame::FlippedX, (-10.0, -20.0))
};

/// A side-to-side connector whose end legs are fixed: `user` holds the middle leg's place and the text's places.
const fn fixed_side(user: &'static [(&'static str, &'static str)]) -> Plan {
    Plan { user, settings: POS_1, items: THREE_LEGS, locks: HVR, ..legs(Frame::Flipped, (20.0, -20.0)) }
}

const FIXED_1: Plan = Plan {
    paths: &[line(&[Seg::M("0", "0"), Seg::L("Width-User.Offset", "0"), Seg::L("Width-User.Offset", "Height"), Seg::L("Width", "Height")])],
    ..fixed_side(&[
        ("Offset", "{5}"),
        ("T0X", "(Width-User.Offset)*0.5"),
        ("T0Y", "0"),
        ("T1X", "Width-User.Offset"),
        ("T1Y", "Height*0.5"),
        ("T2X", "Width-User.Offset*0.5"),
        ("T2Y", "Height"),
    ])
};

const FIXED_2: Plan = Plan {
    paths: &[line(&[Seg::M("0", "0"), Seg::L("User.Offset", "0"), Seg::L("User.Offset", "Height"), Seg::L("Width", "Height")])],
    ..fixed_side(&[
        ("Offset", "{5}"),
        ("T0X", "User.Offset*0.5"),
        ("T0Y", "0"),
        ("T1X", "User.Offset"),
        ("T1Y", "Height*0.5"),
        ("T2X", "(User.Offset+Width)*0.5"),
        ("T2Y", "Height"),
    ])
};

const SIDES: Plan = Plan {
    paths: &[line(&[Seg::M("0", "0"), Seg::L("Controls.Out", "0"), Seg::L("Controls.Out", "Height"), Seg::L("Width", "Height")])],
    handles: &[handle("Out", "Width+{10}", "Height*0.5", (4, 1), "Move the outer leg")],
    user: &[
        ("T0X", "Controls.Out*0.5"),
        ("T0Y", "0"),
        ("T1X", "Controls.Out"),
        ("T1Y", "Height*0.5"),
        ("T2X", "(Controls.Out+Width)*0.5"),
        ("T2Y", "Height"),
    ],
    settings: POS_1,
    items: THREE_LEGS,
    locks: HVR,
    ..legs(Frame::Flipped, (0.0, -20.0))
};

const SIDE_SIDE: Plan = Plan { look: ARROWED, locks: HVCR, ..SIDE_1 };

/// Three legs down, across and down, the handle on the middle leg.
const DOWN_ACROSS_DOWN: &[Path] =
    &[line(&[Seg::M("0", "0"), Seg::L("0", "Controls.Mid.Y"), Seg::L("Width", "Controls.Mid.Y"), Seg::L("Width", "Height")])];
const BOTTOM_USER: &[(&str, &str)] = &[
    ("T0X", "0"),
    ("T0Y", "Controls.Mid.Y*0.5"),
    ("T1X", "Width*0.5"),
    ("T1Y", "Controls.Mid.Y"),
    ("T2X", "Width"),
    ("T2Y", "(Controls.Mid.Y+Height)*0.5"),
];

const BOTTOM_1: Plan = Plan {
    paths: DOWN_ACROSS_DOWN,
    handles: &[handle("Mid", "Width*0.5", "Height*0.5", (1, 0), "Move the middle leg")],
    user: BOTTOM_USER,
    settings: POS_1,
    items: THREE_LEGS,
    locks: HVR,
    ..legs(Frame::Flipped, (20.0, -20.0))
};

const BOTTOM_2: Plan = Plan {
    paths: DOWN_ACROSS_DOWN,
    handles: &[handle("Mid", "Width*0.5", "Height+{5}", (2, 4), "Move the middle leg")],
    user: &[
        ("T0X", "0"),
        ("T0Y", "Controls.Mid.Y*0.5"),
        ("T1X", "Width*0.5"),
        ("T1Y", "Controls.Mid.Y"),
        ("T2X", "Width*0.5"),
        ("T2Y", "Height*0.5"),
    ],
    settings: POS_2,
    items: THREE_LEGS,
    locks: HVR,
    ..legs(Frame::Flipped, (20.0, 10.0))
};

/// The three legs of a bottom-to-top connector whose end legs are fixed: the middle leg at `User.MidY`.
const FIXED_BOTTOM_PATH: &[Path] = &[line(&[Seg::M("0", "0"), Seg::L("0", "User.MidY"), Seg::L("Width", "User.MidY"), Seg::L("Width", "Height")])];
const fn fixed_bottom(user: &'static [(&'static str, &'static str)]) -> Plan {
    Plan { paths: FIXED_BOTTOM_PATH, user, settings: POS_1, items: THREE_LEGS, locks: HVR, ..legs(Frame::Flipped, (20.0, -20.0)) }
}
const BOTTOM_FIXED_1: Plan = fixed_bottom(&[
    ("Offset", "{5}"),
    ("MidY", "Height-User.Offset"),
    ("T0X", "0"),
    ("T0Y", "User.MidY*0.5"),
    ("T1X", "Width*0.5"),
    ("T1Y", "User.MidY"),
    ("T2X", "Width"),
    ("T2Y", "(User.MidY+Height)*0.5"),
]);
const BOTTOM_FIXED_2: Plan = fixed_bottom(&[
    ("Offset", "{5}"),
    ("MidY", "User.Offset"),
    ("T0X", "0"),
    ("T0Y", "User.MidY*0.5"),
    ("T1X", "Width*0.5"),
    ("T1Y", "User.MidY"),
    ("T2X", "Width"),
    ("T2Y", "(User.MidY+Height)*0.5"),
]);

const BOTTOM_TOP: Plan = Plan { look: ARROWED, locks: HVCR, ..BOTTOM_1 };

const TOPS_OR_BOTTOMS: Plan = Plan {
    paths: &[line(&[Seg::M("0", "0"), Seg::L("0", "Controls.Out.Y"), Seg::L("Width", "Controls.Out.Y"), Seg::L("Width", "Height")])],
    handles: &[handle("Out", "Width*0.5", "Height+{10}", (1, 4), "Move the outer leg")],
    user: &[
        ("T0X", "0"),
        ("T0Y", "Controls.Out.Y*0.5"),
        ("T1X", "Width*0.5"),
        ("T1Y", "Controls.Out.Y"),
        ("T2X", "Width"),
        ("T2Y", "(Controls.Out.Y+Height)*0.5"),
    ],
    settings: POS_1,
    items: THREE_LEGS,
    locks: HVR,
    ..legs(Frame::Flipped, (20.0, 0.0))
};

/// Two legs with one bend and no handle: first upright, then level; the label on the level leg or the upright one.
const TOP_BOTTOM_TO_SIDE: Plan = Plan {
    frame: Frame::Flipped,
    vector: (20.0, -20.0),
    paths: &[line(&[Seg::M("0", "0"), Seg::L("0", "Height"), Seg::L("Width", "Height")])],
    settings: BEND_ON,
    items: BEND_MENU,
    locks: HVR,
    block: label(("IF(User.TextPos,Width*0.5,0)", "IF(User.TextPos,Height,Height*0.5)")),
    ..PLAIN
};
const TOP_BOTTOM_SIDE: Plan = Plan { look: ARROWED, ..TOP_BOTTOM_TO_SIDE };

/// Two legs with one bend and no handle: first level, then upright.
const SIDE_TO_TOP_BOTTOM: Plan = Plan {
    frame: Frame::Flipped,
    vector: (20.0, -20.0),
    paths: &[line(&[Seg::M("0", "0"), Seg::L("Width", "0"), Seg::L("Width", "Height")])],
    settings: BEND_OFF,
    items: BEND_MENU,
    locks: HVR,
    block: label(("IF(User.TextPos,Width*0.5,Width)", "IF(User.TextPos,0,Height*0.5)")),
    ..PLAIN
};
const SIDE_TOP_BOTTOM: Plan = Plan { look: ARROWED, ..SIDE_TO_TOP_BOTTOM };

const SIDE_TO_TOP: Plan = Plan {
    paths: &[line(&[
        Seg::M("0", "0"),
        Seg::L("Controls.Bend", "0"),
        Seg::L("Controls.Bend", "Controls.Bend.Y"),
        Seg::L("Width", "Controls.Bend.Y"),
        Seg::L("Width", "Height"),
    ])],
    handles: &[handle("Bend", "{10}", "Height+{5}", (2, 4), "Move the bend").glues()],
    user: &[
        ("T0X", "Controls.Bend*0.5"),
        ("T0Y", "0"),
        ("T1X", "Controls.Bend"),
        ("T1Y", "Controls.Bend.Y*0.5"),
        ("T2X", "(Controls.Bend+Width)*0.5"),
        ("T2Y", "Controls.Bend.Y"),
    ],
    settings: POS_1,
    items: THREE_LEGS,
    locks: HVR,
    ..legs(Frame::Level, (20.0, 15.0))
};

const DOWN_THEN_ACROSS: &[Path] = &[line(&[
    Seg::M("0", "0"),
    Seg::L("0", "Controls.Bend.Y"),
    Seg::L("Controls.Bend", "Controls.Bend.Y"),
    Seg::L("Controls.Bend", "Height"),
    Seg::L("Width", "Height"),
])];
const BEND_GLUED: &[Handle] = &[handle("Bend", "Width-{5}", "{-5}", (4, 2), "Move the bend").glues()];
const BEND_FREE: &[Handle] = &[handle("Bend", "Width-{5}", "{-5}", (4, 2), "Move the bend")];

/// Legs that leave downward and arrive level, the handle on the bend (bottom to side 1, 2 and 3 differ in where their ends stand on drop).
const fn bottom_to_side(vector: (f64, f64), glued: bool) -> Plan {
    Plan {
        paths: DOWN_THEN_ACROSS,
        handles: if glued { BEND_GLUED } else { BEND_FREE },
        settings: POS_2,
        user: &[
            ("T0X", "0"),
            ("T0Y", "Controls.Bend.Y*0.5"),
            ("T1X", "Controls.Bend*0.5"),
            ("T1Y", "Controls.Bend.Y"),
            ("T2X", "Controls.Bend"),
            ("T2Y", "(Controls.Bend.Y+Height)*0.5"),
        ],
        items: BACK_ONLY,
        locks: HVR,
        ..legs(Frame::Level, vector)
    }
}

const SQUARE_LOOP: Plan = Plan {
    paths: &[line(&[
        Seg::M("0", "0"),
        Seg::L("Controls.Loop", "0"),
        Seg::L("Controls.Loop", "Height+{5}"),
        Seg::L("Width", "Height+{5}"),
        Seg::L("Width", "Height"),
    ])],
    handles: &[handle("Loop", "Width+{5}", "Height", (4, 1), "Set the loop's offset")],
    user: &[
        ("T0X", "Controls.Loop*0.5"),
        ("T0Y", "0"),
        ("T1X", "(Controls.Loop+Width)*0.5"),
        ("T1Y", "Height+{5}"),
        ("T2X", "Controls.Loop"),
        ("T2Y", "{5}"),
    ],
    settings: POS_2,
    items: SQUARE_MENU,
    locks: HVR,
    ..legs(Frame::Flipped, (15.0, -15.0))
};

// ---- the tree connectors ----------------------------------------------------------------------------------------------------------------------

const fn tree(paths: &'static [Path], handles: &'static [super::plan::Handle]) -> Plan {
    Plan { paths, handles, locks: HV, block: Block { size: ("{20}", "0"), ..label(("Width*0.5", "0")) }, ..flat((20.0, 0.0)) }
}

/// A branch from the trunk's end to `Controls.<row>`: upright first, then level.
macro_rules! square_branch {
    ($row:literal) => {
        line(&[
            Seg::M("Width", "0"),
            Seg::L("Width", concat!("Controls.", $row, ".Y")),
            Seg::L(concat!("Controls.", $row), concat!("Controls.", $row, ".Y")),
        ])
    };
}

/// A straight branch from the trunk's end to `Controls.<row>`.
macro_rules! sloped_branch {
    ($row:literal) => {
        line(&[Seg::M("Width", "0"), Seg::L(concat!("Controls.", $row), concat!("Controls.", $row, ".Y"))])
    };
}

const TRUNK: Path = line(&[Seg::M("0", "0"), Seg::L("Width", "0")]);

const DOUBLE_TREE_SQUARE: Plan = tree(
    &[TRUNK, square_branch!("Upper"), square_branch!("Lower")],
    &[
        handle("Upper", "Width+{5}", "{-10}", (4, 3), "Move the first branch's end").glues(),
        handle("Lower", "Width+{5}", "{10}", (4, 3), "Move the second branch's end").glues(),
    ],
);

const DOUBLE_TREE_SLOPED: Plan = tree(
    &[TRUNK, sloped_branch!("Upper"), sloped_branch!("Lower")],
    &[
        handle("Upper", "Width+{5}", "{10}", (4, 2), "Move the first branch's end").glues(),
        handle("Lower", "Width+{5}", "{-10}", (4, 2), "Move the second branch's end").glues(),
    ],
);

const MULTI_TREE_SQUARE: Plan = tree(
    &[TRUNK, square_branch!("B1"), square_branch!("B2"), square_branch!("B3"), square_branch!("B4"), square_branch!("B5"), square_branch!("B6")],
    &[
        handle("B1", "Width+{5}", "{-10}", (4, 3), "Move a branch's end").glues(),
        handle("B2", "Width+{5}", "{10}", (4, 3), "Move a branch's end").glues(),
        handle("B3", "Width-{5}", "0", (4, 3), "Pull out a branch").glues(),
        handle("B4", "Width-{5}", "0", (4, 3), "Pull out a branch").glues(),
        handle("B5", "Width-{5}", "0", (4, 3), "Pull out a branch").glues(),
        handle("B6", "Width-{5}", "0", (4, 3), "Pull out a branch").glues(),
    ],
);

const MULTI_TREE_SLOPED: Plan = tree(
    &[TRUNK, sloped_branch!("B1"), sloped_branch!("B2"), sloped_branch!("B3"), sloped_branch!("B4"), sloped_branch!("B5"), sloped_branch!("B6")],
    &[
        handle("B1", "Width+{5}", "{10}", (4, 2), "Move a branch's end").glues(),
        handle("B2", "Width+{5}", "{-10}", (4, 2), "Move a branch's end").glues(),
        handle("B3", "Width-{5}", "0", (4, 2), "Pull out a branch").glues(),
        handle("B4", "Width-{5}", "0", (4, 2), "Pull out a branch").glues(),
        handle("B5", "Width-{5}", "0", (4, 2), "Pull out a branch").glues(),
        handle("B6", "Width-{5}", "0", (4, 2), "Pull out a branch").glues(),
    ],
);

const ONE_TO_MANY: Plan = Plan {
    paths: &[
        line(&[Seg::M("0", "Height*0.5"), Seg::L("Controls.Split", "Height*0.5")]),
        line(&[Seg::M("Controls.Split", "Height*0.5"), Seg::L("Controls.Upper", "Controls.Upper.Y")]),
        line(&[Seg::M("Controls.Split", "Height*0.5"), Seg::L("Controls.Lower", "Controls.Lower.Y")]),
    ],
    handles: &[
        handle("Split", "Width-{10}", "Height*0.5", (4, 1), "Move where the branches split").glues(),
        handle("Upper", "Width", "Height", (4, 4), "Move a branch's end").glues(),
        handle("Lower", "Width", "0", (4, 2), "Move a branch's end").glues(),
    ],
    locks: V,
    block: Block { size: ("{30}", "{10}"), ..label(("Width*0.5", "Height*0.5")) },
    ..along((30.0, 0.0), "{10}")
};

// ---- directed lines and arrows ------------------------------------------------------------------------------------------------------------------

const STRAIGHT: &[Path] = &[TRUNK];

const DIRECTED_1: Plan = Plan {
    paths: STRAIGHT,
    items: &[ARROWHEAD],
    locks: H,
    block: Block { size: ("{20}", "{6}"), ..label(("Width*0.5", "{4}")) },
    glue: 3,
    ..flat((30.0, 0.0))
};

const DIRECTED_2: Plan = Plan {
    filled_body: true,
    paths: &[
        TRUNK,
        solid(&[
            Seg::M("Controls.Arrow-{3}", "{1.5}"),
            Seg::L("Controls.Arrow", "0"),
            Seg::L("Controls.Arrow-{3}", "{-1.5}"),
            Seg::L("Controls.Arrow-{3}", "{1.5}"),
        ]),
    ],
    handles: &[handle("Arrow", "Width*0.5", "0", (0, 1), "Slide the arrowhead").glues()],
    items: &[ARROWHEAD],
    locks: HV,
    block: Block { size: ("{20}", "{1}"), ..label(("Width*0.5", "{4}")) },
    glue: 3,
    ..flat((30.0, 0.0))
};

const fn flow_director(begin: u8) -> Plan {
    Plan {
        paths: STRAIGHT,
        items: &[ARROWHEAD],
        locks: HV,
        look: Look { begin, end: 4, ..HAIR },
        block: Block { size: ("{20}", "0"), ..label(("Width*0.5", "0")) },
        glue: 3,
        ..flat((30.0, -30.0))
    }
}

const CONTROL_TRANSFER: Plan = Plan {
    filled_body: true,
    paths: &[
        line(&[Seg::M("0", "Height*0.5"), Seg::L("Width", "Height*0.5")]),
        // Just past the handle, so that the label, whose block is to the left of it, stands beside the triangle.
        solid(&[
            Seg::M("Controls.Triangle+{3}", "Height*0.5+{2.5}"),
            Seg::L("Controls.Triangle+{9}", "Height*0.5"),
            Seg::L("Controls.Triangle+{3}", "Height*0.5-{2.5}"),
            Seg::L("Controls.Triangle+{3}", "Height*0.5+{2.5}"),
        ]),
    ],
    handles: &[handle("Triangle", "Width*0.5", "Height*0.5", (0, 1), "Slide the triangle").glues()],
    points: &[("0", "Height*0.5"), ("Width", "Height*0.5")],
    locks: VT,
    block: Block { size: ("{15}", "{30}"), words: "Control transfer", ..label(("{21.25}", "Height*0.5")) },
    look: Look { weight_pt: 0.75, fill: Some(WHITE), ..HAIR },
    glue: 3,
    ..along((50.0, 0.0), "{30}")
};

const FLEXI: Plan = Plan {
    filled_body: true,
    paths: &[solid(&[
        Seg::M("0", "0"),
        Seg::L("Controls.Barb", "Controls.Barb.Y"),
        Seg::L("Controls.Neck", "Controls.Neck.Y"),
        Seg::L("Width", "Controls.Neck.Y*0.5"),
        Seg::L("Controls.Tail", "Controls.Tail.Y"),
        Seg::L("Width", "0"),
        Seg::L("Controls.Tail", "-Controls.Tail.Y"),
        Seg::L("Width", "-Controls.Neck.Y*0.5"),
        Seg::L("Controls.Neck", "-Controls.Neck.Y"),
        Seg::L("Controls.Barb", "-Controls.Barb.Y"),
        Seg::L("0", "0"),
    ])],
    handles: &[
        handle("Barb", "{7.94}", "{6.35}", (2, 3), "Shape the arrowhead").glues(),
        handle("Neck", "{6.35}", "{3.18}", (2, 3), "Shape the arrowhead").glues(),
        handle("Tail", "Width+{1.59}", "{6.35}", (4, 3), "Shape the tail").glues(),
    ],
    locks: HV,
    look: BAND,
    block: Block { pt: 12.0, size: ("{30}", "0"), ..label(("Width*0.5", "0")) },
    glue: 3,
    ..flat((-30.0, 0.0))
};

const JUMPER: Plan = Plan {
    paths: &[line(&[
        Seg::M("0", "0"),
        Seg::L("Controls.Place-Controls.Size.Y", "0"),
        Seg::A { to: ("Controls.Place+Controls.Size.Y", "0"), via: ("Controls.Place", "Controls.Size.Y") },
        Seg::L("Width", "0"),
    ])],
    handles: &[handle("Size", "Width*0.5", "{3}", (1, 2), "Set the size of the hop"), handle("Place", "Width*0.5", "0", (3, 1), "Slide the hop")],
    points: &[("0", "0"), ("Width", "0"), ("Controls.Place", "0")],
    locks: HV,
    block: label(("Width*0.5", "{3}")),
    ..flat((20.0, 0.0))
};

/// An open head at the begin (a chevron), and one at the end, each hidden by the direction chosen.
const SINGLE_ARROWHEAD: Plan = Plan {
    paths: &[
        TRUNK,
        line(&[Seg::M("User.Size*1.6", "User.Size"), Seg::L("0", "0"), Seg::L("User.Size*1.6", "-User.Size")]).hidden_while("User.Dir=2"),
        line(&[Seg::M("Width-User.Size*1.6", "User.Size"), Seg::L("Width", "0"), Seg::L("Width-User.Size*1.6", "-User.Size")])
            .hidden_while("User.Dir=1"),
    ],
    handles: &[handle("Size", "Width*0.5-{2}", "0", (3, 1), "Set the arrowhead's size")],
    settings: DIR_BOTH,
    user: &[("Size", "MAX({0.5},ABS(Width*0.5-Controls.Size))")],
    items: HEADS,
    points: &[("{2}", "0")],
    locks: HV,
    block: Block { size: ("{30}", "0"), ..label(("Width*0.5", "0")) },
    look: Look { fill: None, ..HAIR },
    glue: 3,
    ..flat((30.0, 0.0))
};

/// A filled head at each end.
const fn head_at_begin() -> Path {
    solid(&[Seg::M("0", "0"), Seg::L("User.Size*1.8", "User.Size*0.8"), Seg::L("User.Size*1.8", "-User.Size*0.8"), Seg::L("0", "0")])
}
const fn head_at_end() -> Path {
    solid(&[
        Seg::M("Width", "0"),
        Seg::L("Width-User.Size*1.8", "User.Size*0.8"),
        Seg::L("Width-User.Size*1.8", "-User.Size*0.8"),
        Seg::L("Width", "0"),
    ])
}

const DOUBLE_ARROWHEAD: Plan = Plan {
    filled_body: true,
    paths: &[TRUNK, head_at_begin().hidden_while("User.Dir=2"), head_at_end().hidden_while("User.Dir=1")],
    handles: &[handle("Size", "Width*0.5-{1.59}", "0", (3, 1), "Set the arrowheads' size")],
    settings: DIR_BOTH,
    user: &[("Size", "MAX({0.5},ABS(Width*0.5-Controls.Size))")],
    items: HEADS,
    points: &[("Width*0.5", "0")],
    locks: HV,
    block: Block { size: ("{30}", "0"), ..label(("Width*0.5", "0")) },
    glue: 3,
    ..flat((30.0, 0.0))
};

const MID_ARROW: Plan = Plan {
    filled_body: true,
    paths: &[
        TRUNK,
        solid(&[Seg::M("Width*0.5+{2}", "0"), Seg::L("Width*0.5-{2}", "{1.8}"), Seg::L("Width*0.5-{2}", "{-1.8}"), Seg::L("Width*0.5+{2}", "0")]),
    ],
    items: &[ARROWHEAD],
    points: &[("0", "0"), ("Width", "0")],
    locks: HV,
    look: ARROWED,
    block: label(("Width*0.5", "{3.1}")),
    ..flat((30.0, 0.0))
};

const BEGIN_DOT: Path = solid(&[Seg::Oval { centre: ("0", "0"), right: ("User.Size*0.8", "0"), top: ("0", "User.Size*0.8") }]);
const END_DOT: Path = solid(&[Seg::Oval { centre: ("Width", "0"), right: ("Width+User.Size*0.8", "0"), top: ("Width", "User.Size*0.8") }]);

const MID_ARROW_DOTTED: Plan = Plan {
    filled_body: true,
    paths: &[
        TRUNK,
        solid(&[
            Seg::M("Width*0.5+IF(User.Dir=0,1,-1)*User.Size*1.4", "0"),
            Seg::L("Width*0.5-IF(User.Dir=0,1,-1)*User.Size*1.4", "User.Size*1.2"),
            Seg::L("Width*0.5-IF(User.Dir=0,1,-1)*User.Size*1.4", "-User.Size*1.2"),
            Seg::L("Width*0.5+IF(User.Dir=0,1,-1)*User.Size*1.4", "0"),
        ]),
        BEGIN_DOT.hidden_while("User.Dots=2"),
        END_DOT.hidden_while("User.Dots=1"),
    ],
    handles: &[handle("Size", "Width*0.5-{0.8}", "0", (3, 1), "Set the size of the dots and the arrowhead")],
    settings: &[("Mode", Setting::Number(0.0))],
    user: &[
        ("Dir", "IF(User.Mode>=3,1,0)"),
        ("Dots", "IF(User.Mode=0,0,IF(OR(User.Mode=1,User.Mode=4),1,2))"),
        ("Size", "MAX({1.2},ABS(Width*0.5-Controls.Size))"),
    ],
    items: MID_DOTTED,
    points: &[("Width*0.5", "0")],
    locks: HVC,
    block: Block { size: ("{30}", "{6.2}"), ..label(("Width*0.5", "{-3.9}")) },
    glue: 3,
    ..flat((30.0, 0.0))
};

/// The tangent of the arc at its ends, from the chord: twice the angle of the chord to the top of the arc.
const ARC_USER: &[(&str, &str)] = &[("Size", "MAX({0.5},ABS(Width*0.5-Controls.Size))"), ("Tan", "2*ATAN2(Height,Width*0.5)")];

const ARCED_ARROW: Plan = Plan {
    filled_body: true,
    frame: Frame::Rotating { height: "{10}", base: "0" },
    paths: &[
        line(&[Seg::M("0", "0"), Seg::A { to: ("Width", "0"), via: ("Width*0.5", "Height") }]),
        solid(&[
            Seg::M("0", "0"),
            Seg::L("User.Size*(1.8*COS(User.Tan)-0.8*SIN(User.Tan))", "User.Size*(1.8*SIN(User.Tan)+0.8*COS(User.Tan))"),
            Seg::L("User.Size*(1.8*COS(User.Tan)+0.8*SIN(User.Tan))", "User.Size*(1.8*SIN(User.Tan)-0.8*COS(User.Tan))"),
            Seg::L("0", "0"),
        ])
        .hidden_while("User.Dir=2"),
        solid(&[
            Seg::M("Width", "0"),
            Seg::L("Width-User.Size*(1.8*COS(User.Tan)-0.8*SIN(User.Tan))", "User.Size*(1.8*SIN(User.Tan)+0.8*COS(User.Tan))"),
            Seg::L("Width-User.Size*(1.8*COS(User.Tan)+0.8*SIN(User.Tan))", "User.Size*(1.8*SIN(User.Tan)-0.8*COS(User.Tan))"),
            Seg::L("Width", "0"),
        ])
        .hidden_while("User.Dir=1"),
    ],
    vector: (30.0, 0.0),
    handles: &[handle("Size", "Width*0.5-{1.59}", "0", (3, 1), "Set the arrowheads' size")],
    settings: DIR_BOTH,
    user: ARC_USER,
    items: HEADS,
    points: &[("Width*0.5", "0")],
    locks: VC,
    block: Block { size: ("{30}", "{10}"), ..label(("Width*0.5", "Height")) },
    glue: 3,
    ..PLAIN
};

const DOT_AND_ARROW: Plan = Plan {
    filled_body: true,
    paths: &[
        TRUNK,
        BEGIN_DOT.hidden_while("User.Dir=1"),
        head_at_end().hidden_while("User.Dir=1"),
        END_DOT.hidden_while("User.Dir=0"),
        head_at_begin().hidden_while("User.Dir=0"),
    ],
    handles: &[handle("Size", "Width*0.5-{1.4}", "0", (3, 1), "Set the size of the dot and the arrowhead")],
    settings: &[("Right", Setting::Bool(true))],
    user: &[("Dir", "IF(User.Right,0,1)"), ("Size", "MAX({0.8},ABS(Width*0.5-Controls.Size))")],
    items: POINT_RIGHT,
    points: &[("Width*0.5", "0")],
    locks: HVC,
    block: Block { size: ("{30}", "0"), ..label(("Width*0.5", "0")) },
    glue: 3,
    ..flat((30.0, 0.0))
};

const DOTTED_LINE: Plan = Plan {
    filled_body: true,
    paths: &[TRUNK, BEGIN_DOT.hidden_while("User.Dots=2"), END_DOT.hidden_while("User.Dots=1")],
    handles: &[handle("Size", "Width*0.5-{1.59}", "0", (3, 1), "Set the dots' size")],
    settings: &[("Dots", Setting::Number(0.0))],
    user: &[("Size", "MAX({0.5},ABS(Width*0.5-Controls.Size))")],
    items: DOT_ENDS,
    points: &[("Width*0.5", "0")],
    locks: HVC,
    block: Block { size: ("{30}", "0"), ..label(("Width*0.5", "0")) },
    glue: 3,
    ..flat((30.0, 0.0))
};

// ---- the block connectors -----------------------------------------------------------------------------------------------------------------------

const fn thick(paths: &'static [Path], locks: &'static [&'static str], block_pt: f64) -> Plan {
    Plan {
        filled_body: true,
        paths,
        locks,
        look: BAND,
        block: Block { pt: block_pt, size: ("{30}", "{10}"), ..label(("Width*0.5", "Height*0.5")) },
        ..along((30.0, 0.0), "{10}")
    }
}

const SINGLE_1D: Plan = Plan {
    glue: 3,
    ..thick(
        &[solid(&[
            Seg::M("0", "Height*0.25"),
            Seg::L("Width-{6}", "Height*0.25"),
            Seg::L("Width-{6}", "0"),
            Seg::L("Width", "Height*0.5"),
            Seg::L("Width-{6}", "Height"),
            Seg::L("Width-{6}", "Height*0.75"),
            Seg::L("0", "Height*0.75"),
            Seg::L("0", "Height*0.25"),
        ])],
        V,
        12.0,
    )
};

const DOUBLE_1D: Plan = thick(
    &[solid(&[
        Seg::M("0", "Height*0.5"),
        Seg::L("{6}", "0"),
        Seg::L("{6}", "Height*0.25"),
        Seg::L("Width-{6}", "Height*0.25"),
        Seg::L("Width-{6}", "0"),
        Seg::L("Width", "Height*0.5"),
        Seg::L("Width-{6}", "Height"),
        Seg::L("Width-{6}", "Height*0.75"),
        Seg::L("{6}", "Height*0.75"),
        Seg::L("{6}", "Height"),
        Seg::L("0", "Height*0.5"),
    ])],
    V,
    8.0,
);

/// An arrow whose tail is open: the outline runs from the tail round the head and back, and the tail has no closing line. With `User.OpenEnd` the head's tip is open too.
const OPEN_END_1D: Plan = Plan {
    settings: SHUT,
    items: OPEN_END,
    ..thick(
        &[
            area(&[
                Seg::M("0", "Height*0.25"),
                Seg::L("Width-{6}", "Height*0.25"),
                Seg::L("Width-{6}", "0"),
                Seg::L("Width", "Height*0.5"),
                Seg::L("Width-{6}", "Height"),
                Seg::L("Width-{6}", "Height*0.75"),
                Seg::L("0", "Height*0.75"),
                Seg::L("0", "Height*0.25"),
            ]),
            line(&[
                Seg::M("0", "Height*0.25"),
                Seg::L("Width-{6}", "Height*0.25"),
                Seg::L("Width-{6}", "0"),
                Seg::L("Width", "Height*0.5"),
                Seg::L("Width-{6}", "Height"),
                Seg::L("Width-{6}", "Height*0.75"),
                Seg::L("0", "Height*0.75"),
            ])
            .hidden_while("User.OpenEnd"),
            line(&[Seg::M("0", "Height*0.25"), Seg::L("Width-{6}", "Height*0.25"), Seg::L("Width-{6}", "0")]).hidden_while("NOT(User.OpenEnd)"),
            line(&[Seg::M("0", "Height*0.75"), Seg::L("Width-{6}", "Height*0.75"), Seg::L("Width-{6}", "Height")]).hidden_while("NOT(User.OpenEnd)"),
        ],
        &[],
        8.0,
    )
};

/// The elbow arrows' common words: `SX` and `SY` are the ways the legs run, `S` the head's size.
const ELBOW_USER: &[(&str, &str)] = &[("SX", "IF(Width<0,-1,1)"), ("SY", "IF(Height<0,-1,1)"), ("S", "MAX({3},ABS(Controls.Head.X-Width))")];

const ELBOW_1_BODY: &[Seg] = &[
    Seg::M("0", "-User.SY*{2.5}"),
    Seg::L("Width+User.SX*{2.5}", "-User.SY*{2.5}"),
    Seg::L("Width+User.SX*{2.5}", "Height-User.SY*User.S"),
    Seg::L("Width+User.SX*User.S", "Height-User.SY*User.S"),
    Seg::L("Width", "Height"),
    Seg::L("Width-User.SX*User.S", "Height-User.SY*User.S"),
    Seg::L("Width-User.SX*{2.5}", "Height-User.SY*User.S"),
    Seg::L("Width-User.SX*{2.5}", "User.SY*{2.5}"),
    Seg::L("0", "User.SY*{2.5}"),
    Seg::L("0", "-User.SY*{2.5}"),
];

const ELBOW_1: Plan = Plan {
    filled_body: true,
    paths: &[
        solid(ELBOW_1_BODY).hidden_while("User.OpenEnd"),
        area(ELBOW_1_BODY).hidden_while("NOT(User.OpenEnd)"),
        line(&[
            Seg::M("0", "-User.SY*{2.5}"),
            Seg::L("Width+User.SX*{2.5}", "-User.SY*{2.5}"),
            Seg::L("Width+User.SX*{2.5}", "Height-User.SY*User.S"),
            Seg::L("Width+User.SX*User.S", "Height-User.SY*User.S"),
        ])
        .hidden_while("NOT(User.OpenEnd)"),
        line(&[
            Seg::M("Width-User.SX*User.S", "Height-User.SY*User.S"),
            Seg::L("Width-User.SX*{2.5}", "Height-User.SY*User.S"),
            Seg::L("Width-User.SX*{2.5}", "User.SY*{2.5}"),
            Seg::L("0", "User.SY*{2.5}"),
        ])
        .hidden_while("NOT(User.OpenEnd)"),
    ],
    handles: &[handle("Head", "Width+{5}", "Height*0.75", (4, 1), "Set the arrowhead's size").glues()],
    settings: SHUT,
    user: ELBOW_USER,
    items: OPEN_END,
    locks: HR,
    look: BAND,
    block: Block { size: ("{17}", "{6}"), ..label(("{8.5}", "0")) },
    ..PLAIN_ELBOW
};

const PLAIN_ELBOW: Plan = Plan { frame: Frame::Level, vector: (20.0, -20.0), ..PLAIN };

const ELBOW_2_BODY: &[Seg] = &[
    Seg::M("-User.SX*{2.5}", "0"),
    Seg::L("-User.SX*{2.5}", "Height+User.SY*{2.5}"),
    Seg::L("Width-User.SX*User.S", "Height+User.SY*{2.5}"),
    Seg::L("Width-User.SX*User.S", "Height+User.SY*User.S"),
    Seg::L("Width", "Height"),
    Seg::L("Width-User.SX*User.S", "Height-User.SY*User.S"),
    Seg::L("Width-User.SX*User.S", "Height-User.SY*{2.5}"),
    Seg::L("User.SX*{2.5}", "Height-User.SY*{2.5}"),
    Seg::L("User.SX*{2.5}", "0"),
    Seg::L("-User.SX*{2.5}", "0"),
];

const ELBOW_2: Plan = Plan {
    filled_body: true,
    paths: &[
        solid(ELBOW_2_BODY).hidden_while("User.OpenEnd"),
        area(ELBOW_2_BODY).hidden_while("NOT(User.OpenEnd)"),
        line(&[
            Seg::M("-User.SX*{2.5}", "0"),
            Seg::L("-User.SX*{2.5}", "Height+User.SY*{2.5}"),
            Seg::L("Width-User.SX*User.S", "Height+User.SY*{2.5}"),
            Seg::L("Width-User.SX*User.S", "Height+User.SY*User.S"),
        ])
        .hidden_while("NOT(User.OpenEnd)"),
        line(&[
            Seg::M("Width-User.SX*User.S", "Height-User.SY*User.S"),
            Seg::L("Width-User.SX*User.S", "Height-User.SY*{2.5}"),
            Seg::L("User.SX*{2.5}", "Height-User.SY*{2.5}"),
            Seg::L("User.SX*{2.5}", "0"),
        ])
        .hidden_while("NOT(User.OpenEnd)"),
    ],
    handles: &[handle("Head", "Width*0.75", "Height+{5}", (1, 4), "Set the arrowhead's size").glues()],
    settings: SHUT,
    user: &[("SX", "IF(Width<0,-1,1)"), ("SY", "IF(Height<0,-1,1)"), ("S", "MAX({3},ABS(Controls.Head.Y-Height))")],
    items: OPEN_END,
    locks: HR,
    look: BAND,
    block: Block { size: ("{12}", "{5}"), ..label(("{9}", "{-20}")) },
    ..PLAIN_ELBOW
};

const HOLLOW_1: Plan = Plan {
    paths: &[TRUNK_LOW, TRUNK_HIGH],
    locks: HV,
    look: HOLLOW,
    block: Block { pt: 12.0, size: ("{30}", "{10}"), ..label(("Width*0.5", "Height*0.5")) },
    ..along((0.0, -30.0), "{10}")
};
const TRUNK_LOW: Path = line(&[Seg::M("0", "0"), Seg::L("Width", "0")]);
const TRUNK_HIGH: Path = line(&[Seg::M("0", "Height"), Seg::L("Width", "Height")]);

const fn hollow_elbow(paths: &'static [Path]) -> Plan {
    Plan {
        frame: Frame::Flipped,
        vector: (30.0, -30.0),
        paths,
        locks: HVR,
        look: HOLLOW,
        block: Block { pt: 12.0, size: ("{20}", "{20}"), ..label(("Width*0.5", "Height*0.5")) },
        ..PLAIN
    }
}

const HOLLOW_2: Plan = hollow_elbow(&[
    line(&[Seg::M("0", "{-5}"), Seg::L("Width+{5}", "{-5}"), Seg::L("Width+{5}", "Height")]),
    line(&[Seg::M("0", "{5}"), Seg::L("Width-{5}", "{5}"), Seg::L("Width-{5}", "Height")]),
]);
const HOLLOW_3: Plan = hollow_elbow(&[
    line(&[Seg::M("{-5}", "0"), Seg::L("{-5}", "Height+{5}"), Seg::L("Width", "Height+{5}")]),
    line(&[Seg::M("{5}", "0"), Seg::L("{5}", "Height-{5}"), Seg::L("Width", "Height-{5}")]),
]);

// ---- multiple lines -----------------------------------------------------------------------------------------------------------------------------

const TWO_LINES: Plan = Plan {
    paths: &[TRUNK_LOW, TRUNK_HIGH],
    handles: &[handle("Spacing", "Width*0.5", "{5}", (1, 2), "Set the spacing")],
    points: &[("0", "0"), ("0", "Height"), ("Width", "0"), ("Width", "Height")],
    locks: H,
    block: Block { size: ("{40}", "{6.2}"), ..label(("Width*0.5", "{-3.1}")) },
    ..along((40.0, 0.0), "MAX({0.5},Controls.Spacing.Y)")
};

const FOUR_LINES: Plan = Plan {
    paths: &[
        TRUNK_LOW,
        line(&[Seg::M("0", "Height/3"), Seg::L("Width", "Height/3")]),
        line(&[Seg::M("0", "Height*2/3"), Seg::L("Width", "Height*2/3")]),
        TRUNK_HIGH,
    ],
    handles: &[handle("Spacing", "Width*0.5", "{5}", (1, 2), "Set the spacing")],
    points: &[
        ("0", "0"),
        ("0", "Height/3"),
        ("0", "Height*2/3"),
        ("0", "Height"),
        ("Width", "0"),
        ("Width", "Height/3"),
        ("Width", "Height*2/3"),
        ("Width", "Height"),
    ],
    locks: H,
    block: Block { size: ("{40}", "{6.2}"), ..label(("Width*0.5", "{-3.1}")) },
    ..along((40.0, 0.0), "MAX({0.5},Controls.Spacing.Y)*3")
};

const TWO_LINE_ELBOW: Plan = Plan {
    paths: &[
        line(&[Seg::M("0", "0"), Seg::L("Width", "0"), Seg::L("Width", "User.EndY")]),
        line(&[Seg::M("0", "Height"), Seg::L("Width-Height", "Height"), Seg::L("Width-Height", "User.EndY")]),
    ],
    handles: &[handle("Spacing", "Width*0.5", "{5}", (1, 2), "Set the spacing")],
    user: &[("EndY", "EndY-BeginY")],
    points: &[("0", "0"), ("Width", "User.EndY"), ("0", "Height"), ("Width-Height", "User.EndY")],
    locks: HCR,
    block: Block { size: ("{40}", "{6.2}"), ..label(("Width*0.5", "{-3.1}")) },
    frame: Frame::LevelHeight("MAX({0.5},Controls.Spacing.Y)"),
    vector: (40.0, 40.0),
    ..PLAIN
};

const FOUR_LINE_ELBOW: Plan = Plan {
    paths: &[
        line(&[Seg::M("0", "0"), Seg::L("Width", "0"), Seg::L("Width", "User.EndY")]),
        line(&[Seg::M("0", "Height/3"), Seg::L("Width-Height/3", "Height/3"), Seg::L("Width-Height/3", "User.EndY")]),
        line(&[Seg::M("0", "Height*2/3"), Seg::L("Width-Height*2/3", "Height*2/3"), Seg::L("Width-Height*2/3", "User.EndY")]),
        line(&[Seg::M("0", "Height"), Seg::L("Width-Height", "Height"), Seg::L("Width-Height", "User.EndY")]),
    ],
    handles: &[handle("Spacing", "Width*0.5", "{5}", (1, 2), "Set the spacing")],
    user: &[("EndY", "EndY-BeginY")],
    points: &[
        ("0", "0"),
        ("Width", "User.EndY"),
        ("0", "Height/3"),
        ("Width-Height/3", "User.EndY"),
        ("0", "Height*2/3"),
        ("Width-Height*2/3", "User.EndY"),
        ("0", "Height"),
        ("Width-Height", "User.EndY"),
    ],
    locks: HCR,
    block: Block { size: ("{40}", "{6.2}"), ..label(("Width*0.5", "{-3.1}")) },
    frame: Frame::LevelHeight("MAX({0.5},Controls.Spacing.Y)*3"),
    vector: (40.0, 40.0),
    ..PLAIN
};

// ---- network links -------------------------------------------------------------------------------------------------------------------------------

const fn comm(paths: &'static [Path]) -> Plan {
    Plan { paths, locks: VT, block: Block { size: ("{30}", "{6.2}"), ..label(("Width*0.5", "Height")) }, glue: 3, ..along((30.0, 0.0), "{3.17}") }
}

const COMM_1: Plan = comm(&[solid(&[
    Seg::M("0", "Height*0.5"),
    Seg::L("Width*0.55", "Height"),
    Seg::L("Width*0.47", "Height*0.62"),
    Seg::L("Width", "Height*0.5"),
    Seg::L("Width*0.45", "0"),
    Seg::L("Width*0.53", "Height*0.38"),
    Seg::L("0", "Height*0.5"),
])]);

const COMM_2: Plan = comm(&[line(&[
    Seg::M("0", "Height*0.5"),
    Seg::L("Width*0.3", "Height*0.5"),
    Seg::L("Width*0.4", "Height"),
    Seg::L("Width*0.5", "0"),
    Seg::L("Width*0.6", "Height"),
    Seg::L("Width*0.7", "Height*0.5"),
    Seg::L("Width", "Height*0.5"),
])]);

/// A drop line from the bus at `y` to the handle `row`.
macro_rules! drop_line {
    ($row:literal, $from:literal) => {
        line(&[Seg::M(concat!("Controls.", $row), $from), Seg::L(concat!("Controls.", $row), concat!("Controls.", $row, ".Y"))])
    };
}

const BUS: Plan = Plan {
    paths: &[TRUNK, drop_line!("Drop1", "0"), drop_line!("Drop2", "0"), drop_line!("Drop3", "0"), drop_line!("Drop4", "0"), drop_line!("Drop5", "0")],
    handles: &[
        handle("Drop1", "Width/6", "{10}", (0, 0), "Move a drop line's end").glues(),
        handle("Drop2", "Width/3", "{-10}", (0, 0), "Move a drop line's end").glues(),
        handle("Drop3", "Width*2/3", "{-10}", (0, 0), "Move a drop line's end").glues(),
        handle("Drop4", "Width*0.5", "{10}", (0, 0), "Move a drop line's end").glues(),
        handle("Drop5", "Width*5/6", "{10}", (0, 0), "Move a drop line's end").glues(),
    ],
    points: &[
        ("Controls.Drop1", "Controls.Drop1.Y"),
        ("Controls.Drop2", "Controls.Drop2.Y"),
        ("Controls.Drop3", "Controls.Drop3.Y"),
        ("Controls.Drop4", "Controls.Drop4.Y"),
        ("Controls.Drop5", "Controls.Drop5.Y"),
        ("0", "0"),
        ("Width", "0"),
    ],
    block: Block { size: ("{60}", "0"), ..label(("Width*0.5", "0")) },
    locks: THEMED,
    ..flat((60.0, 0.0))
};

const ETHERNET: Plan = Plan {
    filled_body: true,
    paths: &[
        solid(&[Seg::M("{1.6}", "0"), Seg::L("Width", "0"), Seg::L("Width", "Height"), Seg::L("{1.6}", "Height"), Seg::L("{1.6}", "0")]),
        drop_line!("Drop1", "IF(Controls.Drop1.Y>Height*0.5,Height,0)"),
        drop_line!("Drop2", "IF(Controls.Drop2.Y>Height*0.5,Height,0)"),
        drop_line!("Drop3", "IF(Controls.Drop3.Y>Height*0.5,Height,0)"),
        drop_line!("Drop4", "IF(Controls.Drop4.Y>Height*0.5,Height,0)"),
        drop_line!("Drop5", "IF(Controls.Drop5.Y>Height*0.5,Height,0)"),
    ],
    handles: &[
        handle("Drop1", "Width*0.125", "Height+{6.82}", (0, 0), "Move a drop line's end").glues(),
        handle("Drop2", "Width*0.375", "{-6.82}", (0, 0), "Move a drop line's end").glues(),
        handle("Drop3", "Width*0.625", "{-6.82}", (0, 0), "Move a drop line's end").glues(),
        handle("Drop4", "Width*0.5", "Height+{6.35}", (0, 0), "Move a drop line's end").glues(),
        handle("Drop5", "Width*0.875", "Height+{6.82}", (0, 0), "Move a drop line's end").glues(),
    ],
    points: &[
        ("Controls.Drop1", "Controls.Drop1.Y"),
        ("Controls.Drop2", "Controls.Drop2.Y"),
        ("Controls.Drop3", "Controls.Drop3.Y"),
        ("Controls.Drop4", "Controls.Drop4.Y"),
        ("Controls.Drop5", "Controls.Drop5.Y"),
        ("{1.6}", "Height*0.5"),
        ("Width", "Height*0.5"),
    ],
    look: Look { fill: Some(Rgb(230, 230, 230)), ..HAIR },
    block: Block { size: ("{80}", "Height"), align: Align::Centre, words: "Ethernet", ..label(("Width*0.5", "Height*0.5")) },
    locks: THEMED,
    ..along((80.0, 0.0), "{6.35}")
};

macro_rules! arm {
    ($row:literal) => {
        line(&[Seg::M("0", "0"), Seg::L(concat!("Controls.", $row), concat!("Controls.", $row, ".Y"))])
    };
}

const STAR: Plan = Plan {
    frame: Frame::Box { width: "0", height: "0", angle: "0" },
    paths: &[arm!("A1"), arm!("A2"), arm!("A3"), arm!("A4"), arm!("A5"), arm!("A6"), arm!("A7"), arm!("A8")],
    handles: &[
        handle("A1", "{-6.35}", "{6.35}", (2, 2), "Move an arm's end"),
        handle("A2", "{-9.52}", "0", (2, 2), "Move an arm's end").glues(),
        handle("A3", "{-6.35}", "{-6.35}", (2, 2), "Move an arm's end").glues(),
        handle("A4", "0", "{-9.52}", (2, 2), "Move an arm's end").glues(),
        handle("A5", "{6.35}", "{-6.35}", (2, 2), "Move an arm's end").glues(),
        handle("A6", "{9.52}", "0", (2, 2), "Move an arm's end").glues(),
        handle("A7", "{6.35}", "{6.35}", (2, 2), "Move an arm's end").glues(),
        handle("A8", "0", "{9.52}", (2, 2), "Move an arm's end").glues(),
    ],
    locks: &["LockWidth", "LockHeight", "LockThemeEffects"],
    block: Block { size: ("{30}", "0"), ..label(("0", "0")) },
    ..PLAIN
};

// ---- the table -----------------------------------------------------------------------------------------------------------------------------------

// The sixty-nine masters in DiaCraft's order (S-R6).
family_stencil!(
    ROWS,
    NAMES,
    MASTERS,
    ACTIONS,
    CATALOGS,
    ENTRIES,
    352,
    69,
    "connectors",
    super::observed::CONNECTORS,
    [
        (1, "dynamic-connector", "Dynamic connector", "Dynamic connector", 1, "connector line route link", (42.43, 0.0), ROUTED),
        (2, "universal-connector", "Universal connector", "Universal connector", 24, "connector manual bends", (36.06, 0.0), UNIVERSAL),
        (3, "layout-connector", "Layout connector", "Layout connector", 25, "connector legs layout", (28.28, 0.0), LAYOUT),
        (4, "line-connector", "Line connector", "Line connector", 27, "straight connector line", (20.0, 0.0), LINE),
        (5, "angled-connector", "Angled connector", "Angled connector", 36, "angled bend connector", (28.28, 0.0), ANGLED),
        (6, "line-arc-connector", "Line-arc connector", "Line-arc connector", 2, "arc curve connector", (28.28, 0.0), LINE_ARC),
        (7, "line-curve-connector", "Line-curve connector", "Line-curve connector", 26, "curve smooth connector", (28.28, 0.0), LINE_CURVE),
        (8, "curve-connect-1", "Curve connect 1", "Curve connect 1", 3, "s curve connector", (42.43, 0.0), CURVE_1),
        (9, "curve-connect-2", "Curve connect 2", "Curve connect 2", 4, "bow curve connector", (42.43, 0.0), bowed((30.0, -30.0))),
        (10, "curve-connect-3", "Curve connect 3", "Curve connect 3", 32, "bow curve connector", (42.43, 0.0), bowed((-30.0, 30.0))),
        (11, "wavy-connector-1", "Wavy connector 1", "Wavy connector 1", 28, "wave connector", (20.0, 0.0), WAVY_1),
        (12, "wavy-connector-2", "Wavy connector 2", "Wavy connector 2", 29, "wave connector", (20.0, 0.0), WAVY_2),
        (13, "side-to-side-1", "Side to side 1", "Side to side 1", 7, "side connector legs", (28.28, 0.0), SIDE_1),
        (14, "side-to-side-2", "Side to side 2", "Side to side 2", 8, "side connector offset", (22.36, 0.0), SIDE_2),
        (15, "side-to-side-fixed-1", "Side to side fixed 1", "Side to side fixed 1", 13, "side connector fixed", (28.28, 0.0), FIXED_1),
        (16, "side-to-side-fixed-2", "Side to side fixed 2", "Side to side fixed 2", 14, "side connector fixed", (28.28, 0.0), FIXED_2),
        (17, "sides", "Sides", "Sides", 9, "side bracket connector", (20.0, 0.0), SIDES),
        (18, "side-side", "Side - side", "Side - side", 57, "side connector arrow", (28.28, 0.0), SIDE_SIDE),
        (19, "bottom-to-top-1", "Bottom to top 1", "Bottom to top 1", 10, "bottom top connector", (28.28, 0.0), BOTTOM_1),
        (20, "bottom-to-top-2", "Bottom to top 2", "Bottom to top 2", 11, "bottom top connector", (22.36, 0.0), BOTTOM_2),
        (
            21,
            "bottom-to-top-fixed-1",
            "Bottom to top fixed 1",
            "Bottom to top fixed 1",
            16,
            "bottom top connector fixed",
            (28.28, 0.0),
            BOTTOM_FIXED_1
        ),
        (
            22,
            "bottom-to-top-fixed-2",
            "Bottom to top fixed 2",
            "Bottom to top fixed 2",
            17,
            "bottom top connector fixed",
            (28.28, 0.0),
            BOTTOM_FIXED_2
        ),
        (23, "bottom-top", "Bottom - top", "Bottom - top", 59, "bottom top connector arrow", (28.28, 0.0), BOTTOM_TOP),
        (24, "tops-or-bottoms", "Tops or bottoms", "Tops or bottoms", 12, "top bottom connector", (20.0, 0.0), TOPS_OR_BOTTOMS),
        (25, "top-bottom-to-side", "Top/bottom to side", "Top/bottom to side", 15, "top side connector bend", (28.28, 0.0), TOP_BOTTOM_TO_SIDE),
        (26, "top-bottom-side", "Top/bottom - side", "Top/bottom - side", 60, "top side connector arrow", (28.28, 0.0), TOP_BOTTOM_SIDE),
        (27, "side-to-top-bottom", "Side to top/bottom", "Side to top/bottom", 18, "side top connector bend", (28.28, 0.0), SIDE_TO_TOP_BOTTOM),
        (28, "side-top-bottom", "Side - top/bottom", "Side - top/bottom", 58, "side top connector arrow", (28.28, 0.0), SIDE_TOP_BOTTOM),
        (29, "side-to-top", "Side to top", "Side to top", 22, "side top connector", (25.0, 0.0), SIDE_TO_TOP),
        (
            30,
            "bottom-to-side-1",
            "Bottom to side 1",
            "Bottom to side 1",
            19,
            "bottom side connector",
            (25.0, 0.0),
            bottom_to_side((-15.0, -20.0), false)
        ),
        (
            31,
            "bottom-to-side-2",
            "Bottom to side 2",
            "Bottom to side 2",
            20,
            "bottom side connector",
            (21.21, 0.0),
            bottom_to_side((-15.0, 15.0), true)
        ),
        (
            32,
            "bottom-to-side-3",
            "Bottom to side 3",
            "Bottom to side 3",
            21,
            "bottom side connector",
            (25.0, 0.0),
            bottom_to_side((20.0, 15.0), false)
        ),
        (33, "square-loop", "Square loop", "Square loop", 23, "loop connector self", (21.21, 0.0), SQUARE_LOOP),
        (34, "double-tree-square", "Double tree square", "Double tree square", 5, "tree fork split org", (20.0, 0.0), DOUBLE_TREE_SQUARE),
        (35, "double-tree-sloped", "Double tree sloped", "Double tree sloped", 30, "tree fork split", (20.0, 0.0), DOUBLE_TREE_SLOPED),
        (36, "multi-tree-square", "Multi-tree square", "Multi-tree square", 6, "tree bus", (20.0, 0.0), MULTI_TREE_SQUARE),
        (37, "multi-tree-sloped", "Multi-tree sloped", "Multi-tree sloped", 31, "tree fan", (20.0, 0.0), MULTI_TREE_SLOPED),
        (38, "one-to-many", "One to many", "One to many", 35, "split many", (30.0, 0.0), ONE_TO_MANY),
        (39, "directed-line-1", "Directed line 1", "Directed line 1", 33, "arrow line direction", (30.0, 0.0), DIRECTED_1),
        (40, "directed-line-2", "Directed line 2", "Directed line 2", 34, "arrow line slide", (30.0, 0.0), DIRECTED_2),
        (41, "flow-director-1", "Flow director 1", "Flow director 1", 37, "flow arrow tail", (42.43, 0.0), flow_director(10)),
        (42, "flow-director-2", "Flow director 2", "Flow director 2", 38, "flow arrow tail", (42.43, 0.0), flow_director(20)),
        (43, "control-transfer", "Control transfer", "Control transfer", 39, "control transfer triangle", (50.0, 0.0), CONTROL_TRANSFER),
        (44, "flexi-arrow", "Flexi-arrow", "Flexi-arrow", 41, "arrow band flexible", (30.0, 0.0), FLEXI),
        (45, "jumper", "Jumper", "Jumper", 40, "jump hop line", (20.0, 0.0), JUMPER),
        (46, "single-arrowhead", "Single arrowhead", "Single arrowhead", 55, "arrow head line", (30.0, 0.0), SINGLE_ARROWHEAD),
        (47, "double-arrowhead", "Double arrowhead", "Double arrowhead", 56, "arrow heads line", (30.0, 0.0), DOUBLE_ARROWHEAD),
        (48, "mid-arrow", "Mid-arrow", "Mid-arrow", 51, "arrow middle line", (30.0, 0.0), MID_ARROW),
        (49, "mid-arrow-dotted", "Mid-arrow dotted", "Mid-arrow dotted", 54, "arrow middle dots", (30.0, 0.0), MID_ARROW_DOTTED),
        (50, "arced-arrow", "Arced arrow", "Arced arrow", 52, "arc arrow curve", (30.0, 0.0), ARCED_ARROW),
        (51, "dot-and-arrow", "Dot & arrow", "Dot & arrow", 53, "dot arrow line", (30.0, 0.0), DOT_AND_ARROW),
        (52, "dotted-line", "Dotted line", "Dotted line", 50, "dot line end", (30.0, 0.0), DOTTED_LINE),
        (53, "1-d-single", "1-D single", "1-D single", 42, "block arrow thick", (30.0, 0.0), SINGLE_1D),
        (54, "1-d-double", "1-D double", "1-D double", 43, "block arrow double", (30.0, 0.0), DOUBLE_1D),
        (55, "1-d-open-end", "1-D open end", "1-D open end", 44, "block arrow open", (30.0, 0.0), OPEN_END_1D),
        (56, "elbow-1", "Elbow 1", "Elbow 1", 45, "block arrow elbow", (28.28, 0.0), ELBOW_1),
        (57, "elbow-2", "Elbow 2", "Elbow 2", 46, "block arrow elbow", (28.28, 0.0), ELBOW_2),
        (58, "hollow-connect-1", "Hollow connect 1", "Hollow connect 1", 47, "hollow pipe lines", (30.0, 0.0), HOLLOW_1),
        (59, "hollow-connect-2", "Hollow connect 2", "Hollow connect 2", 48, "hollow pipe elbow", (42.43, 0.0), HOLLOW_2),
        (60, "hollow-connect-3", "Hollow connect 3", "Hollow connect 3", 49, "hollow pipe elbow", (42.43, 0.0), HOLLOW_3),
        (61, "2-lines", "2 lines", "2 lines", 61, "double line parallel", (40.0, 0.0), TWO_LINES),
        (62, "2-line-elbow", "2-line elbow", "2-line elbow", 62, "double line elbow", (56.57, 0.0), TWO_LINE_ELBOW),
        (63, "4-lines", "4 lines", "4 lines", 63, "quadruple line parallel", (40.0, 0.0), FOUR_LINES),
        (64, "4-line-elbow", "4-line elbow", "4-line elbow", 64, "quadruple line elbow", (56.57, 0.0), FOUR_LINE_ELBOW),
        (65, "comm-link-1", "Comm-link 1", "Comm-link 1", 65, "communication link network zigzag", (30.0, 0.0), COMM_1),
        (66, "comm-link-2", "Comm-link 2", "Comm-link 2", 66, "communication link network zigzag", (30.0, 0.0), COMM_2),
        (67, "bus", "Bus", "Bus", 67, "network bus drop", (60.0, 0.0), BUS),
        (68, "ethernet", "Ethernet", "Ethernet", 68, "network ethernet drop", (80.0, 0.0), ETHERNET),
        // The Star's box is 0 by 0: its own size is the span of its eight handles (`family_extras::catalog`).
        (69, "star", "Star", "Star", 69, "network star hub", (19.04, 19.04), STAR),
    ]
);
