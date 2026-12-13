//! UML Class (`uml-class`, GUID series 9): the sixteen masters of the class diagram the reference stencil holds, whose descriptors,
//! facts and figures are the family's (`family_software_notation`), and DiaCraft's three extras beside them, drawn here: Data Type, Object and Note Link. The extras are the
//! first batch's: a classifier is a group master of compartments, each as tall as its text (`group_master`), and the
//! note link a dashed straight line. Nothing of the standard's figures, of the reference app's or of another application's is traced or copied.
//!
//! **The masters the spec lists keep their ids**: Package (now Package (expanded)), Note and the seven lines (Generalization is now Inheritance, Realization Interface Realization) keep their GUIDs,
//! ordinals 4 and 7 to 14; Member, Separator, Package (collapsed) and Composite are 16 to 19. **Class, Interface and Enumeration are lists**: groups of four locked parts
//! ([`CLASS_PARTS`]) whose drop makes their items (`hooks::uml_lists`), under the new ordinals 20 to 22.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use super::dress::{CellSet, RowCell};
use super::family_software_notation::masters;
use super::group_master::{Factor, MemberFrame, MemberSpec};
use super::kit::{self, GRID3};
use super::{
    CharRow, Co, ConnectorLook, Dress, Flag, LineEnd, MasterSpec, More, Outline, PathSpec, Route, Seg, TextBox, TextSpec, Units, drop_factor, fh, fw,
    meta, number_text, plain,
};

/// The GUID series of this stencil's masters (design section 4.1).
const SERIES: u16 = 9;

const Z: Co = fw(0.0);
const W: Co = fw(1.0);
const H: Co = fh(1.0);

/// A closed rectangle that fills the box.
const RECT: &[(f64, f64)] = &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
const RECT_SEGS: [Seg; 5] = [Seg::Move(Z, Z), Seg::Line(W, Z), Seg::Line(W, H), Seg::Line(Z, H), Seg::Line(Z, Z)];

// ---- the compartments -----------------------------------------------------------------------------------------------------------------

/// The text of a list is left aligned: `HorzAlign` 0 of the first paragraph.
const LEFT: RowCell = RowCell { section: "Paragraph", ix: 0, cell: "HorzAlign", set: CellSet::Number(0.0) };

/// 10 point plain type: a list or a keyword's neighbour.
const LIST_CHARS: [CharRow; 1] = [CharRow { size_pt: 10.0, style: 0, color: None }];
/// 9 point plain type: a keyword.
const KEYWORD_CHARS: [CharRow; 1] = [CharRow { size_pt: 9.0, style: 0, color: None }];
/// 11 point bold type: a name.
const NAME_CHARS: [CharRow; 1] = [CharRow { size_pt: 11.0, style: 1, color: None }];
/// 11 point bold and underlined type: the name of an object.
const OBJECT_NAME_CHARS: [CharRow; 1] = [CharRow { size_pt: 11.0, style: 5, color: None }];

/// A list starts at the top of its compartment.
const AT_TOP: [(&str, f64); 1] = [("VerticalAlign", 0.0)];
/// A keyword has no margin under it and the name beneath has none over it, so that the two read as one name compartment.
const NO_MARGIN_BELOW: [(&str, f64); 1] = [("BottomMargin", 0.0)];
const NO_MARGIN_ABOVE: [(&str, f64); 1] = [("TopMargin", 0.0)];

const fn list(text: &'static str) -> Dress {
    Dress { text: TextSpec::Plain(text), chars: &LIST_CHARS, rows: &[LEFT], locks: &AT_TOP, ..Dress::NONE }
}

static ATTRIBUTES: Dress = list("+ attribute : Type");
static SLOTS: Dress = list("attribute = value");

static DATA_TYPE_NAME: Dress = Dress { text: TextSpec::Plain("DataType"), chars: &NAME_CHARS, locks: &NO_MARGIN_ABOVE, ..Dress::NONE };
static OBJECT_NAME: Dress = Dress { text: TextSpec::Plain("object : Class"), chars: &OBJECT_NAME_CHARS, ..Dress::NONE };

static DATA_TYPE_KEYWORD: Dress =
    Dress { text: TextSpec::Plain("\u{ab}dataType\u{bb}"), chars: &KEYWORD_CHARS, locks: &NO_MARGIN_BELOW, ..Dress::NONE };

/// A compartment that is a whole rectangle.
const fn boxed(name: &'static str, frame: MemberFrame, dress: &'static Dress) -> MemberSpec {
    MemberSpec { name, frame, outline: Outline::Polygon(RECT), points: &[], dress: Some(dress) }
}

/// The top of a classifier whose name has a keyword over it: the fill with no line, and the top and the two sides as a line that stops there, so that no line stands between the keyword and the name.
const TOP_PATHS: [PathSpec; 2] = [
    PathSpec { fill: true, segs: &RECT_SEGS, no_show: Flag::Off, no_line: Flag::On },
    PathSpec { fill: false, segs: &[Seg::Move(Z, Z), Seg::Line(Z, H), Seg::Line(W, H), Seg::Line(W, Z)], no_show: Flag::Off, no_line: Flag::Off },
];

/// The name under a keyword: the fill with no line, and the two sides and the bottom as a line that stops there.
const NAME_UNDER_PATHS: [PathSpec; 2] = [
    PathSpec { fill: true, segs: &RECT_SEGS, no_show: Flag::Off, no_line: Flag::On },
    PathSpec { fill: false, segs: &[Seg::Move(Z, H), Seg::Line(Z, Z), Seg::Line(W, Z), Seg::Line(W, H)], no_show: Flag::Off, no_line: Flag::Off },
];

const fn keyword(name: &'static str, frame: MemberFrame, dress: &'static Dress) -> MemberSpec {
    MemberSpec { name, frame, outline: Outline::Paths { paths: &TOP_PATHS, text: TextBox::FULL }, points: &[], dress: Some(dress) }
}

const fn name_under(name: &'static str, frame: MemberFrame, dress: &'static Dress) -> MemberSpec {
    MemberSpec { name, frame, outline: Outline::Paths { paths: &NAME_UNDER_PATHS, text: TextBox::FULL }, points: &[], dress: Some(dress) }
}

// ---- the classifiers ------------------------------------------------------------------------------------------------------------------

/// The frames of the compartments of each classifier, from the top, with the least height of each in inches.
const DATA_TYPE_FRAMES: [MemberFrame; 3] = kit::compartments([0.26, 0.3, 0.4]);
const OBJECT_FRAMES: [MemberFrame; 2] = kit::compartments([0.4, 0.4]);

// A table lists the name last (the member typing on the selected classifier goes to), and the rank in its frame puts it where it stands.
static DATA_TYPE_MEMBERS: [MemberSpec; 3] = [
    boxed("Attributes", DATA_TYPE_FRAMES[2], &ATTRIBUTES),
    keyword("Keyword", DATA_TYPE_FRAMES[0], &DATA_TYPE_KEYWORD),
    name_under("Name", DATA_TYPE_FRAMES[1], &DATA_TYPE_NAME),
];
static OBJECT_MEMBERS: [MemberSpec; 2] = [boxed("Slots", OBJECT_FRAMES[1], &SLOTS), boxed("Name", OBJECT_FRAMES[0], &OBJECT_NAME)];

static CLASSIFIER_DRESS: Dress = Dress { select_mode: Some(1), text_edit_target: Some(false), obj_type: Some(1), ..Dress::NONE };
static CLASSIFIER_MORE: More = More { dress: Some(&CLASSIFIER_DRESS), hidden: false, brings: &[] };

// ---- the classifiers that are lists -------------------------------------------------------------------

// The four parts of Class, Interface and Enumeration, as Sheet.2 to Sheet.5 of a fresh drop: the outline, the header band, the keyword line and the template parameter box. Each follows the
// group (`Sheet.5`) by guarded formulas and holds `LockDelete` 1 while the group holds 0. The group holds the name, the points, the handle, the locks, the menu rows and the `User` rows.

/// The whole box.
const OUTLINE_FRAME: MemberFrame =
    MemberFrame::Formulas { pin_x: "Sheet.5!Width*0.5", pin_y: "Sheet.5!Height*0.5", width: "Sheet.5!Width", height: "Sheet.5!Height" };
/// The header band, `User.HdrHgt` tall, hanging from the top edge by its own local pin at its top middle: [`finish_classifier`] writes that local pin, so its pin is the group's top edge.
const HEADER_FRAME: MemberFrame =
    MemberFrame::Formulas { pin_x: "Sheet.5!Width*0.5", pin_y: "Sheet.5!Height", width: "Sheet.5!Width", height: "Sheet.5!User.HdrHgt" };
/// The keyword line, `User.StereoTypeHgt` tall, at the top of the header: it keeps that size while it is hidden.
const KEYWORD_FRAME: MemberFrame = MemberFrame::Formulas {
    pin_x: "Sheet.5!Width*0.5",
    pin_y: "Sheet.5!Height-Height*0.5",
    width: "Sheet.5!Width",
    height: "Sheet.5!User.StereoTypeHgt",
};
/// The template parameter box (census answer). While `User.TemplateParm` is on, it is as wide and as tall as its words need, and at least 12 x 3 mm (the frame writes the lengths in
/// inches, times the drop factor); while it is off, it is 0 x 0. Its local pin is its middle (the group master's own), its middle is on the classifier's top edge, and its right edge is 3 mm in from the
/// classifier's right edge, so a longer text widens it leftwards. This template's 0.5 share of the width and 3 mm step are written as constants: the theme property that picks them in the reference's formula
/// is not read. Nothing reads back into the box's size, so the header, which reads its height, makes no loop.
const PARAMETER_FRAME: MemberFrame = MemberFrame::Formulas {
    pin_x: concat!("Sheet.5!Width-Width*0.5-", scaled!("0.118110236")),
    pin_y: "Sheet.5!Height",
    width: concat!("IF(Sheet.5!User.TemplateParm,MAX(", scaled!("0.472440945"), ",TEXTWIDTH(TheText)),0)"),
    height: concat!("IF(Sheet.5!User.TemplateParm,MAX(", scaled!("0.118110236"), ",TEXTHEIGHT(TheText,Width)),0)"),
};

// The locks of the parts: every part holds `LockDelete`; the outline, the keyword line and the box also their place and their angle; the header band also its size and its words.
const OUTLINE_LOCKS: [(&str, f64); 4] = [("LockDelete", 1.0), ("LockMoveX", 1.0), ("LockMoveY", 1.0), ("LockRotate", 1.0)];
const HEADER_LOCKS: [(&str, f64); 7] = [
    ("LockDelete", 1.0),
    ("LockWidth", 1.0),
    ("LockHeight", 1.0),
    ("LockMoveX", 1.0),
    ("LockMoveY", 1.0),
    ("LockRotate", 1.0),
    ("LockTextEdit", 1.0),
];
/// The keyword line holds a line of words in a box no taller than its own, so no margin above or below.
const WORDS_CELLS: [(&str, f64); 6] =
    [("LockDelete", 1.0), ("LockMoveX", 1.0), ("LockMoveY", 1.0), ("LockRotate", 1.0), ("TopMargin", 0.0), ("BottomMargin", 0.0)];
/// The box's locks. Its margins at top and bottom are written by [`finish_classifier`], in points.
const PARAMETER_LOCKS: [(&str, f64); 4] = OUTLINE_LOCKS;
/// The box's top and bottom margins, in points: measured. With them, `TEXTHEIGHT` of one 10 point line is the reference's box height, 5.6457 mm. The side margins stay the style's 4 points.
const PARAMETER_MARGIN_PT: f64 = 2.0;

// The look of the parts as measured (census answer), each depending on the theme's Embellishment. The parts hold no line weight of their own, so each reads the theme's, as the keyword line
// does (`THEMEVAL()`, from its style).

/// The body (the outline's fill): near white whatever the theme's colours are, white where the Embellishment is 1.
const BODY_FILL: &str = r#"MSOTINT(RGB(255,255,255),IF(THEMEPROP("Embellishment")=1,0,-5))"#;
/// The header band's fill: the theme's, 25 % darker where the Embellishment is 3.
const HEADER_FILL: &str = r#"MSOTINT(THEMEVAL(),IF(THEMEPROP("Embellishment")=3,-25,0))"#;
/// The template parameter box's fill: the theme's 10 % lighter, white where the Embellishment is 1.
const PARAMETER_FILL: &str = r#"MSOTINT(IF(THEMEPROP("Embellishment")=1,RGB(255,255,255),THEMEVAL()),IF(THEMEPROP("Embellishment")=1,0,10))"#;
/// The template parameter box's line pattern: dashed where the Embellishment is 1, else the theme's.
const PARAMETER_PATTERN: &str = r#"IF(THEMEPROP("Embellishment")=1,2,THEMEVAL())"#;

static OUTLINE_DRESS: Dress = Dress { fill: Some(BODY_FILL), line_pattern: Some(Flag::On), locks: &OUTLINE_LOCKS, no_rounding: true, ..Dress::NONE };
static HEADER_DRESS: Dress = Dress { fill: Some(HEADER_FILL), line_pattern: Some(Flag::On), locks: &HEADER_LOCKS, no_rounding: true, ..Dress::NONE };

const fn keyword_line(words: &'static str) -> Dress {
    Dress { text: TextSpec::Plain(words), chars: &LIST_CHARS, locks: &WORDS_CELLS, ..Dress::NONE }
}

static CLASS_KEYWORD_DRESS: Dress = keyword_line("\u{ab}Stereotype\u{bb}");
static INTERFACE_KEYWORD_DRESS: Dress = keyword_line("\u{ab}Interface\u{bb}");
static ENUMERATION_KEYWORD_DRESS: Dress = keyword_line("\u{ab}Enumeration\u{bb}");
/// The box's corners are square: it holds a `Rounding` of 0 of its own, and keeps `User.Rounding` as a row nothing reads.
static PARAMETER_DRESS: Dress = Dress {
    text: TextSpec::Plain("parameter"),
    chars: &LIST_CHARS,
    fill: Some(PARAMETER_FILL),
    line_pattern: Some(Flag::Formula(PARAMETER_PATTERN)),
    locks: &PARAMETER_LOCKS,
    no_rounding: true,
    ..Dress::NONE
};

/// The keyword line draws nothing of its own, and hides with its words.
const KEYWORD_PATHS: [PathSpec; 1] =
    [PathSpec { fill: false, segs: &RECT_SEGS, no_show: Flag::Formula("NOT(Sheet.5!User.StereoType)"), no_line: Flag::On }];
const PARAMETER_PATHS: [PathSpec; 1] =
    [PathSpec { fill: true, segs: &RECT_SEGS, no_show: Flag::Formula("NOT(Sheet.5!User.TemplateParm)"), no_line: Flag::Off }];

const fn part(name: &'static str, frame: MemberFrame, outline: Outline, dress: &'static Dress) -> MemberSpec {
    MemberSpec { name, frame, outline, points: &[], dress: Some(dress) }
}

const fn parts(keyword: &'static Dress) -> [MemberSpec; 4] {
    [
        part("Outline", OUTLINE_FRAME, Outline::Polygon(RECT), &OUTLINE_DRESS),
        part("Header", HEADER_FRAME, Outline::Polygon(RECT), &HEADER_DRESS),
        part("Keyword", KEYWORD_FRAME, Outline::Paths { paths: &KEYWORD_PATHS, text: TextBox::FULL }, keyword),
        part("Parameter", PARAMETER_FRAME, Outline::Paths { paths: &PARAMETER_PATHS, text: TextBox::FULL }, &PARAMETER_DRESS),
    ]
}

pub(in crate::stencil) static CLASS_PARTS: [MemberSpec; 4] = parts(&CLASS_KEYWORD_DRESS);
pub(in crate::stencil) static INTERFACE_PARTS: [MemberSpec; 4] = parts(&INTERFACE_KEYWORD_DRESS);
pub(in crate::stencil) static ENUMERATION_PARTS: [MemberSpec; 4] = parts(&ENUMERATION_KEYWORD_DRESS);

/// The `User` rows each part holds of its own, as (name, value, unit): a value that names a sheet is a formula (the group's row of the same name, its header's height, or the box's rounding of 3 mm),
/// and the others are constants. Their formulas in the reference were not read. `UmlRole` and the band's `msvStructureType` were not read at all, so no part holds them.
const PART_ROWS: [&[(&str, &str, &str)]; 4] = [
    &[("HdrHgt", "Sheet.5!User.HdrHgt", "MM"), ("DOPS", "1", "PER"), ("EmblOffset", "0", ""), ("Spacer", "0", "")],
    &[
        ("StereoType", "Sheet.5!User.StereoType", "BOOL"),
        ("StereoTypeHgt", "Sheet.5!User.StereoTypeHgt", "MM"),
        ("TemplateParm", "Sheet.5!User.TemplateParm", "BOOL"),
        ("TemplateParmHgt", "Sheet.5!User.TemplateParmHgt", "MM"),
        ("UsableHgt", "Sheet.5!User.HdrHgt", "MM"),
        ("EmblOffset", "0", ""),
        ("Spacer", "0", ""),
    ],
    &[("TemplateParm", "Sheet.5!User.TemplateParm", "BOOL"), ("TemplateParmHgt", "Sheet.5!User.TemplateParmHgt", "MM")],
    &[("DOPS", "1", "PER"), ("Rounding", scaled!("0.118110236"), "MM"), ("TemplateParm", "Sheet.5!User.TemplateParm", "BOOL")],
];

/// `User.HdrHgt` with the keyword line shown, and hidden, in millimetres.
const HEADER_SHOWN_MM: f64 = 15.1368;
const HEADER_HIDDEN_MM: f64 = 11.0785;

// ---- the US Class (the US rows and (e)) -------------------------------------
//
// The US master of the Class differs from the metric one in these lengths, all in inches; the heights of its header's lines are the metric master's, with a least height under them, and its Members
// are as tall as the metric ones (6.35 mm is 0.25 in). Interface and Enumeration have no US master.

/// The list margin, which is also the height of the US Separator: 1/32 in.
const US_MARGIN_IN: f64 = 0.03125;
/// The least height of the header: 7/16 in. A header with a keyword line or a parameter box shown is taller than this.
const US_LEAST_HEADER_IN: f64 = 0.4375;
/// `User.WidthMin`.
const US_WIDTH_MIN_IN: f64 = 1.0167;
/// The template parameter box's frame: at least 0.5 x 0.125 in, and its right edge 0.125 in in from the Class's.
const US_PARAMETER_FRAME: [(&str, &str); 3] = [
    ("PinX", concat!("GUARD(Sheet.5!Width-Width*0.5-", scaled!("0.125"), ")")),
    ("Width", concat!("GUARD(IF(Sheet.5!User.TemplateParm,MAX(", scaled!("0.5"), ",TEXTWIDTH(TheText)),0))")),
    ("Height", concat!("GUARD(IF(Sheet.5!User.TemplateParm,MAX(", scaled!("0.125"), ",TEXTHEIGHT(TheText,Width)),0))")),
];
/// The box's `User.Rounding`.
const US_ROUNDING: &str = scaled!("0.125");

/// What a classifier and the Member add to what the family writes: the formulas that say how tall the header is and where the name stands under it, which part hides with its
/// words, how the template parameter box grows the header, where the classifier's and the header band's local pins are, how tall a Member is and what margin it reads, and how a Separator's line and
/// place read.
pub(in crate::stencil) fn finish(id: &str, units: Units, shape: &mut Shape) {
    match id {
        "uml-class.class" => {
            finish_classifier(shape);
            if units == Units::Us {
                finish_us_class(shape);
            }
        }
        "uml-class.interface" | "uml-class.enumeration" => finish_classifier(shape),
        "uml-class.member" => finish_member(shape),
        "uml-class.separator" => finish_separator(shape),
        _ => {}
    }
}

/// Writes a cell of a master being built: the names are this module's own, so the model refuses none.
fn write(sheet: &mut Sheet, addr: &CellAddr, formula: &str, unit: &str) {
    let written = sheet.set_cell(addr, Cell::with_formula(formula, None).with_unit(unit));
    debug_assert!(written.is_ok(), "{written:?}");
}

/// Writes a constant of a master being built.
fn constant(sheet: &mut Sheet, addr: &CellAddr, value: f64) {
    let written = sheet.set_cell(addr, plain(value));
    debug_assert!(written.is_ok(), "{written:?}");
}

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn finish_classifier(shape: &mut Shape) {
    let factor = drop_factor(Factor::Shape);
    let (shown, hidden) = (number_text(HEADER_SHOWN_MM / 25.4), number_text(HEADER_HIDDEN_MM / 25.4));
    // The template parameter box is the fourth part: the classifier reads its height, and the header grows by half of it, which puts the half under the top edge inside the header. The reference works
    // the header out in the band and the classifier reads that; here the classifier works it out and the band reads it, with the same values in every measured state.
    let parameter = shape.children.get(3).map(|part| part.id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The classifier's local pin is its bottom left corner, as measured, where every other master's is its middle; the formulas are DiaCraft's own and follow the size. The master's
    // pin is at the master's origin with it, so the box stays where the family put it.
    for (name, formula) in [("PinX", "Width*0"), ("PinY", "Height*0"), ("LocPinX", "Width*0"), ("LocPinY", "Height*0")] {
        write(sheet, &CellAddr::direct(name), formula, "IN");
    }
    if let Some(parameter) = parameter {
        write(sheet, &user("TemplateParmHgt"), &format!("Sheet.{parameter}!Height"), "MM");
    }
    write(sheet, &user("HdrHgt"), &format!("IF(User.StereoType,{shown},{hidden})*{factor}+User.TemplateParmHgt*0.5"), "MM");
    write(sheet, &user("TextOffset"), "IF(User.StereoType,User.StereoTypeHgt,0)", "MM");
    // The name's block is the header under the keyword line (M6), kept to the top however tall the list grows.
    for (name, formula) in [
        ("TxtPinX", "Width*0.5"),
        ("TxtPinY", "Height-(User.HdrHgt+User.TextOffset)*0.5"),
        ("TxtWidth", "Width*1"),
        ("TxtHeight", "User.HdrHgt-User.TextOffset"),
        ("TxtLocPinX", "TxtWidth*0.5"),
        ("TxtLocPinY", "TxtHeight*0.5"),
    ] {
        write(sheet, &CellAddr::direct(name), formula, "IN");
    }
    // The Resize List handle stands on the right edge whatever the width is, and says what it does (M8).
    write(sheet, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X"), "Width", "IN");
    let tip = Cell::constant(Value::from_text("Resize List")).with_unit("STR");
    let told = sheet.set_cell(&CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Prompt"), tip);
    debug_assert!(told.is_ok(), "{told:?}");
    // The header band's local pin is its top middle, which its frame's `PinY` at the top edge goes with (`HEADER_FRAME`); every other part keeps its middle.
    if let Some(band) = shape.children.get_mut(1) {
        write(Arc::make_mut(&mut Arc::make_mut(band).sheet), &CellAddr::direct("LocPinY"), "Height", "IN");
    }
    for (at, formula) in [(2, "NOT(Sheet.5!User.StereoType)"), (3, "NOT(Sheet.5!User.TemplateParm)")] {
        if let Some(part) = shape.children.get_mut(at) {
            write(Arc::make_mut(&mut Arc::make_mut(part).sheet), &CellAddr::direct("HideText"), formula, "BOOL");
        }
    }
    for (at, rows) in PART_ROWS.into_iter().enumerate() {
        let Some(part) = shape.children.get_mut(at) else { continue };
        let sheet = Arc::make_mut(&mut Arc::make_mut(part).sheet);
        for &(name, value, unit) in rows {
            let cell = if value.contains("Sheet.") { Cell::with_formula(value, None) } else { Cell::constant(Value::from_text(value)) };
            let cell = if unit.is_empty() { cell } else { cell.with_unit(unit) };
            let written = sheet.set_cell(&user(name), cell);
            debug_assert!(written.is_ok(), "{written:?}");
        }
    }
    // The template parameter box keeps its words a little off its top and bottom edges.
    if let Some(part) = shape.children.get_mut(3) {
        let sheet = Arc::make_mut(&mut Arc::make_mut(part).sheet);
        for margin in ["TopMargin", "BottomMargin"] {
            let cell = Cell::constant(Value::from_text(&number_text(PARAMETER_MARGIN_PT / 72.0))).with_unit("PT");
            let written = sheet.set_cell(&CellAddr::direct(margin), cell);
            debug_assert!(written.is_ok(), "{written:?}");
        }
    }
}

/// What the US Class has in place of the metric master's lengths, over what [`finish_classifier`] wrote.
fn finish_us_class(shape: &mut Shape) {
    let factor = drop_factor(Factor::Shape);
    let (shown, hidden) = (number_text(HEADER_SHOWN_MM / 25.4), number_text(HEADER_HIDDEN_MM / 25.4));
    let least = number_text(US_LEAST_HEADER_IN);
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The header is at least 7/16 in, and else what its lines and half the parameter box need ((e)).
    let header = format!("MAX({least}*{factor},IF(User.StereoType,{shown},{hidden})*{factor}+User.TemplateParmHgt*0.5)");
    write(sheet, &user("HdrHgt"), &header, "MM");
    // The lengths follow the drop factor, as the family's other `User` lengths do.
    for (name, inches) in [("msvSDContainerMargin", US_MARGIN_IN), ("WidthMin", US_WIDTH_MIN_IN)] {
        write(sheet, &user(name), &format!("{}*{factor}", number_text(inches)), "IN");
    }
    if let Some(part) = shape.children.get_mut(3) {
        let sheet = Arc::make_mut(&mut Arc::make_mut(part).sheet);
        for (name, formula) in US_PARAMETER_FRAME {
            write(sheet, &CellAddr::direct(name), formula, "IN");
        }
        write(sheet, &user("Rounding"), US_ROUNDING, "IN");
    }
    // The members' cached outlines were made at the metric size: every value is worked out again, at the US one.
    meta::forget_values(shape);
}

/// The name's colour and the fill's transparency of a classifier are the theme's, by each cell's own property. A classifier is a group and follows no style, so it holds the numbers of the Theme
/// style that say which theme and which of its entries it reads (the page's scheme, and the style's own entries), and `THEMEVAL()` is answered on it as on its parts, in every format: an `.odg` holds no
/// style of a group. It draws nothing, so what it takes from the theme colours its name alone. The build calls it after it has forgotten the values it works out again: it has no theme to work these two
/// out from, so the colour holds black, which is what the name shows with no theme, and the transparency holds the theme's marker, as a style's themed cells do, since no root style has one. A loop,
/// an optional and an other fragment of UML Sequence are groups whose own words are their guard, the alternative fragment one whose own words are its operator, and a Node and
/// a Node Instance groups whose own words are their name, as an Artifact, a Deployment Spec, a Component and their instances are: they ask the theme for its colour
/// the same way.
pub(super) fn ask_the_theme(id: &str, shape: &mut Shape) {
    if !matches!(
        id,
        "uml-class.class"
            | "uml-class.interface"
            | "uml-class.enumeration"
            | "uml-sequence.loop-fragment"
            | "uml-sequence.optional-fragment"
            | "uml-sequence.alternative-fragment"
            | "uml-sequence.other-fragment"
            | "uml-component.component"
            | "uml-deployment.node"
            | "uml-deployment.node-instance"
            | "uml-deployment.artifact"
            | "uml-deployment.artifact-instance"
            | "uml-deployment.deployment-spec"
            | "uml-deployment.deployment-spec-instance"
            | "uml-deployment.component"
            | "uml-deployment.component-instance"
    ) {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    let numbers = crate::theme::selection_numbers().map(|(name, value)| (CellAddr::direct(name), Cell::constant(Value::from_text(value))));
    let colour = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    let asked = [
        (colour, Cell::with_formula("THEMEVAL()", Some(Value::from_text("#000000")))),
        (CellAddr::direct("FillForegndTrans"), Cell::with_formula("THEMEVAL()", Some(Value::from_text("Themed")))),
    ];
    for (addr, cell) in numbers.chain(asked) {
        let written = sheet.set_cell(&addr, cell);
        debug_assert!(written.is_ok(), "{written:?}");
    }
}

/// A Member is at least 6.35 mm tall on paper, and else as tall as its words need at its width. Its words start at its left edge, and its block grows with them. Its
/// `User.ContainerMargin` is the margin of the list that holds it, and 0 on its own (census answer). Its words and line contrast with the page and its fill is wholly clear; its
/// geometry, the box of its words, draws neither a fill nor a line. It holds no `FillBkgndTrans` of its own, so the fill's background reads the style's, as the reference's Member does (census
/// The owner's ruling (a)); an `.odg` gives its one opacity to the marks' cell alone for a solid fill, so a Save As reads back no cell the drawing lacks.
fn finish_member(shape: &mut Shape) {
    let factor = drop_factor(Factor::Shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    write(sheet, &user("ContainerMargin"), "IFERROR(LISTSHEETREF()!User.msvSDContainerMargin,0)", "MM");
    write(sheet, &CellAddr::direct("Height"), &format!("MAX(0.25*{factor},TEXTHEIGHT(TheText,Width))"), "IN");
    // The block's pin is at the left edge (M6), so its local pin is too: the block spans the shape.
    write(sheet, &CellAddr::direct("TxtLocPinX"), "0", "IN");
    write(sheet, &CellAddr::direct("TxtHeight"), "MAX(Height*0.667,TEXTHEIGHT(TheText,Width))", "IN");
    for (name, value) in [("QuickStyleVariation", 6.0), ("FillForegndTrans", 1.0)] {
        constant(sheet, &CellAddr::direct(name), value);
    }
}

/// A Separator's line pattern: 23 unless the theme's Embellishment is 1, then the theme's (census answer).
const SEPARATOR_PATTERN: &str = r#"GUARD(IF(THEMEPROP("Embellishment")<>1,23,THEMEVAL()))"#;
/// A Separator's line weight: 1.5 pt for an Embellishment of 1, 0.75 pt for 3, and else the theme's.
const SEPARATOR_WEIGHT: &str = r#"IF(THEMEPROP("Embellishment")=1,1.5 pt,IF(THEMEPROP("Embellishment")=3,0.75 pt,THEMEVAL()))"#;

/// A Separator's line follows the theme's Embellishment, and its `User.ItemIndex` is its place in its list, counted from 1, and -1 outside any list (census answer). The index has no
/// unit, and neither has the pattern. Its line is the theme's first line style of a 1-D shape: `QuickStyleType` 1 and the line, fill and effect matrices 1.
fn finish_separator(shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (addr, formula) in [(user("ItemIndex"), "LISTORDER()"), (CellAddr::direct("LinePattern"), SEPARATOR_PATTERN)] {
        let written = sheet.set_cell(&addr, Cell::with_formula(formula, None));
        debug_assert!(written.is_ok(), "{written:?}");
    }
    write(sheet, &CellAddr::direct("LineWeight"), SEPARATOR_WEIGHT, "PT");
    for name in ["QuickStyleType", "QuickStyleLineMatrix", "QuickStyleFillMatrix", "QuickStyleEffectsMatrix"] {
        constant(sheet, &CellAddr::direct(name), 1.0);
    }
}

// ---- the note -------------------------------------------------------------------------------------------------------------------------

/// A note's text is plain, flush left and at the top, as a comment's is. (The Use Case stencil's note is this one.)
pub(super) static NOTE_DRESS: Dress =
    Dress { text: TextSpec::Plain("Note"), chars: &LIST_CHARS, rows: &[LEFT], locks: &AT_TOP, obj_type: Some(1), ..Dress::NONE };
pub(super) static NOTE_MORE: More = More { dress: Some(&NOTE_DRESS), hidden: false, brings: &[] };

// ---- the lines ------------------------------------------------------------------------------------------------------------------------

/// A line to a note: dashed, no ends, straight.
const NOTE_LINK: ConnectorLook = ConnectorLook {
    begin: LineEnd::None,
    end: LineEnd::None,
    pattern: 2,
    guard_pattern: false,
    route: Route::Straight,
    weight_pt: None,
    compound: None,
};

/// A one-dimensional master: 1.5 inches long.
const fn line(id: &'static str, name: &'static str, ordinal: u16, look: ConnectorLook, more: &'static More) -> MasterSpec {
    MasterSpec { id, name, width: 1.5, height: 0.0, identity: (SERIES, ordinal), outline: Outline::Connector(look), points: &[], more }
}

// ---- the masters ----------------------------------------------------------------------------------------------------------------------

/// A group master of compartments: its height is the least heights' sum, which the master's own build settles.
const fn classifier(
    id: &'static str,
    name: &'static str,
    ordinal: u16,
    (width, height): (f64, f64),
    members: &'static [MemberSpec],
    more: &'static More,
) -> MasterSpec {
    MasterSpec {
        id,
        name,
        width,
        height,
        identity: (SERIES, ordinal),
        outline: Outline::Group { members, text: TextBox::FULL },
        points: &GRID3,
        more,
    }
}

/// The masters in the order the Shapes window lists them: the reference's sixteen, Data Type and Object after Enumeration, Note Link last.
pub(super) static MASTERS: [MasterSpec; 19] = [
    masters::UML_CLASS_CLASS,
    masters::UML_CLASS_MEMBER,
    masters::UML_CLASS_SEPARATOR,
    masters::UML_CLASS_INTERFACE,
    masters::UML_CLASS_ENUMERATION,
    classifier("uml-class.data-type", super::names::master("uml-class.data-type"), 5, (1.6, 0.96), &DATA_TYPE_MEMBERS, &CLASSIFIER_MORE),
    classifier("uml-class.object", super::names::master("uml-class.object"), 6, (1.6, 0.8), &OBJECT_MEMBERS, &CLASSIFIER_MORE),
    masters::UML_CLASS_PACKAGE,
    masters::UML_CLASS_PACKAGE_COLLAPSED,
    masters::UML_CLASS_NOTE,
    masters::UML_CLASS_ASSOCIATION,
    masters::UML_CLASS_DIRECTED_ASSOCIATION,
    masters::UML_CLASS_AGGREGATION,
    masters::UML_CLASS_COMPOSITION,
    masters::UML_CLASS_GENERALIZATION,
    masters::UML_CLASS_REALIZATION,
    masters::UML_CLASS_DEPENDENCY,
    masters::UML_CLASS_COMPOSITE,
    line("uml-class.note-link", super::names::master("uml-class.note-link"), 15, NOTE_LINK, &More::NONE),
];

/// The search words of DiaCraft's extras, space separated, or `""`; the family's words of the reference's masters are read first
/// (`family_software_notation::tables::words`).
pub(super) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "uml-class.data-type" => "datatype primitive value type classifier",
        "uml-class.object" => "instance slot snapshot",
        "uml-class.note-link" => "comment annotation anchor connector",
        _ => "",
    }
}

#[cfg(test)]
mod dress_tests;
#[cfg(test)]
mod hostile_tests;
#[cfg(test)]
pub(crate) mod tests;
