//! Crow's Foot Database Notation (`crows-foot`, GUID series 20): the six masters of the reference stencil, whose
//! descriptors, facts and figures are the family's (`family_software_notation`) but for the Relationship, which keeps its own here, and DiaCraft's extras beside them: the Note, One to
//! One, One to Many, Many to Many and the Note Link. Entity with Keys is folded into Entity: its master stays, hidden, for the drawings that hold it.
//!
//! * **A relationship** is a right-angled connector whose **begin and end are formulas of two Shape Data fields**, `BeginCardinality` and `EndCardinality`: each a fixed list of the four words, and the
//!   number a word gives is [`end_number`] (exactly one 25, zero or one 30, one or many 28, zero or many 29; a text that is none of the words draws no mark). A new relationship starts
//!   with zero or many at the begin and exactly one at the end; the three shortcuts differ only in the words they start with. `Identifying` (a Boolean, true to start) makes the line
//!   solid, and false makes it dashed (a convention of data modelling tools, ours here). Its menu's Set Begin Symbol and Set End Symbol write the same words.
//! * **The entity with keys** (hidden) is a group of compartments (`kit::compartments`), a header band, tinted with the theme's accent, over its keys and its attributes, each as tall as its text.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use super::family_software_notation::masters;
use super::group_master::{Factor, MemberFrame, MemberSpec};
use super::kit::{self, GRID3, SIDES};
use super::{
    CharRow, ConnectorLook, Dress, FieldDef, FieldKind, Flag, LineEnd, MasterSpec, More, Outline, Route, TextBox, TextSpec, drop_factor, number_text,
    pt,
};

#[cfg(test)]
mod tests;

/// The series of the stencil's masters in their GUIDs (`D1AC0014-...`).
const SERIES: u16 = 20;

/// A cardinality: the minimum and the maximum of one side of a relationship, the four words of the fixed list. The masters name two of the four as the words they start with; the tests and the proof
/// of the number table read the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code, reason = "the masters start with two of the four words: the tests and the proof of the line-end numbers read the others")]
pub(super) enum Cardinality {
    ExactlyOne,
    ZeroOrOne,
    OneOrMany,
    ZeroOrMany,
}

#[allow(dead_code, reason = "`ALL` and `of_word` are read by the tests and by `end_number`, which the proof of the line-end numbers reads")]
impl Cardinality {
    /// The four, in the order of the fixed list.
    pub(super) const ALL: [Cardinality; 4] = [Cardinality::ExactlyOne, Cardinality::ZeroOrOne, Cardinality::OneOrMany, Cardinality::ZeroOrMany];

    /// The word, as the Shape Data field holds it.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Cardinality::ExactlyOne => "Exactly one",
            Cardinality::ZeroOrOne => "Zero or one",
            Cardinality::OneOrMany => "One or many",
            Cardinality::ZeroOrMany => "Zero or many",
        }
    }

    /// The line-end number of the cardinality (the table): exactly one 25 (two crossbars), zero or one 30 (a crossbar and a disc), one or many 28 (a fork and a crossbar), zero or many 29
    /// (a fork and a disc). The mark nearest the entity is the maximum and the farther one the minimum.
    pub(super) const fn number(self) -> u8 {
        match self {
            Cardinality::ExactlyOne => 25,
            Cardinality::ZeroOrOne => 30,
            Cardinality::OneOrMany => 28,
            Cardinality::ZeroOrMany => 29,
        }
    }

    /// The cardinality a word names, if it is one of the four, spelled as the list spells it.
    pub(super) fn of_word(word: &str) -> Option<Cardinality> {
        Cardinality::ALL.into_iter().find(|c| c.word() == word)
    }
}

/// The line-end number of a cardinality word (the table, [`Cardinality::number`]). **A text that is none of the four words is 0, no mark**: a fixed list set to text no item matches shows no
/// variant, whatever its length. The formulas of the masters ([`BEGIN_FORMULA`], [`END_FORMULA`]) say the same, and a test holds the two together.
#[allow(
    dead_code,
    reason = "the formulas of the masters say the same numbers: the tests hold the two together and the proof of the line-end numbers reads this one"
)]
pub(super) fn end_number(word: &str) -> u8 {
    Cardinality::of_word(word).map_or(0, Cardinality::number)
}

/// The formula of an end that reads the Shape Data row `$row`: a number for each of the four words, as [`end_number`] has them, and 0 for any other text.
macro_rules! end_formula {
    ($row:literal) => {
        concat!(
            "IF(STRSAME(Prop.",
            $row,
            ",\"Exactly one\"),25,IF(STRSAME(Prop.",
            $row,
            ",\"Zero or one\"),30,IF(STRSAME(Prop.",
            $row,
            ",\"One or many\"),28,IF(STRSAME(Prop.",
            $row,
            ",\"Zero or many\"),29,0))))"
        )
    };
}

/// `BeginArrow` of a relationship: the number of `BeginCardinality`'s word.
const BEGIN_FORMULA: &str = end_formula!("BeginCardinality");
/// `EndArrow` of a relationship: the number of `EndCardinality`'s word.
const END_FORMULA: &str = end_formula!("EndCardinality");
/// `LinePattern` of a relationship: solid (1) when it is identifying, dashed (2) when it is not.
const PATTERN_FORMULA: &str = "IF(Prop.Identifying,1,2)";

/// The four words, the items of a cardinality's fixed list (apart at semicolons).
const CARDINALITIES: &str = "Exactly one;Zero or one;One or many;Zero or many";

/// The Shape Data of a relationship: the words at its two ends and whether it is identifying (true to start).
const fn fields(begin: &'static str, end: &'static str) -> [FieldDef; 3] {
    [
        FieldDef {
            row: "BeginCardinality",
            label: "Begin Cardinality",
            kind: FieldKind::FixedList(CARDINALITIES),
            value: begin,
            prompt: "The minimum and maximum at the begin: Exactly one, Zero or one, One or many or Zero or many",
        },
        FieldDef {
            row: "EndCardinality",
            label: "End Cardinality",
            kind: FieldKind::FixedList(CARDINALITIES),
            value: end,
            prompt: "The minimum and maximum at the end: Exactly one, Zero or one, One or many or Zero or many",
        },
        FieldDef {
            row: "Identifying",
            label: "Identifying",
            kind: FieldKind::Boolean,
            value: "1",
            prompt: "A solid line when identifying, a dashed one when not",
        },
    ]
}

/// Makes the statics of a relationship inside a module of its own: `module::LOOK` is its look (the two ends as formulas, with the numbers [`end_number`] gives the words it starts with, a
/// right-angled route) and `module::MORE` its extras (the Shape Data and the pattern).
macro_rules! relationship {
    ($module:ident, $begin:ident, $end:ident) => {
        mod $module {
            use super::{
                BEGIN_FORMULA, Cardinality, ConnectorLook, Dress, END_FORMULA, FieldDef, Flag, LineEnd, More, PATTERN_FORMULA, Route, fields,
            };

            pub(super) const LOOK: ConnectorLook = ConnectorLook {
                route: Route::RightAngle,
                ..ConnectorLook::plain(
                    LineEnd::Formula { formula: BEGIN_FORMULA, value: Cardinality::$begin.number() },
                    LineEnd::Formula { formula: END_FORMULA, value: Cardinality::$end.number() },
                )
            };
            static DATA: [FieldDef; 3] = fields(Cardinality::$begin.word(), Cardinality::$end.word());
            static DRESS: Dress = Dress { line_pattern: Some(Flag::Formula(PATTERN_FORMULA)), data: &DATA, ..Dress::NONE };
            pub(super) static MORE: More = More { dress: Some(&DRESS), hidden: false, brings: &[] };
        }
    };
}

relationship!(relationship, ZeroOrMany, ExactlyOne);
relationship!(one_to_one, ExactlyOne, ExactlyOne);
relationship!(one_to_many, ExactlyOne, ZeroOrMany);
relationship!(many_to_many, ZeroOrMany, ZeroOrMany);

/// A note link: a straight dashed line with no ends.
const NOTE_LINK: ConnectorLook = ConnectorLook { pattern: 2, route: Route::Straight, ..ConnectorLook::plain(LineEnd::None, LineEnd::None) };

// ---- the entities ---------------------------------------------------------------------------------------------------------------------

/// The tint of an entity's header band: the theme's accent, lightened to 70 percent, or our blue (the design's section 4.7) when there is no theme.
const HEADER_FILL: &str = "MSOTINT(THEMEVAL(\"AccentColor\",RGB(58,127,192)),70)";

const RECT: &[(f64, f64)] = &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The header: the entity's name in bold, on the tint. It is the member typing on the selected group goes to.
static HEADER_DRESS: Dress =
    Dress { fill: Some(HEADER_FILL), text: TextSpec::Plain("Entity"), chars: &[CharRow { size_pt: 12.0, style: 1, color: None }], ..Dress::NONE };

/// The lists of an entity: 10 points, plain, flowing down from the top of their compartment (`VerticalAlign` 0, written with the dress's cells), so that a line more never moves the lines above.
static LIST_CHARS: [CharRow; 1] = [CharRow { size_pt: 10.0, style: 0, color: None }];
static TOP_ALIGNED: [(&str, f64); 1] = [("VerticalAlign", 0.0)];
static ATTRIBUTES_DRESS: Dress = Dress { text: TextSpec::Plain("attribute : type"), chars: &LIST_CHARS, locks: &TOP_ALIGNED, ..Dress::NONE };
static KEYS_DRESS: Dress = Dress { text: TextSpec::Plain("PK  id"), chars: &LIST_CHARS, locks: &TOP_ALIGNED, ..Dress::NONE };

/// An entity is selected as a group first, its members hold the text (the header is typed on), and people join it (`ObjType` 1).
static ENTITY_DRESS: Dress = Dress { select_mode: Some(1), text_edit_target: Some(false), obj_type: Some(1), ..Dress::NONE };
/// Entity with Keys, folded into Entity: hidden, so no listing or search offers it, and the drawings that hold it keep it.
static KEYS_MORE: More = More { dress: Some(&ENTITY_DRESS), hidden: true, brings: &[] };

/// The header (0.4 inch), the keys (0.35) and the attributes (0.75): 1.5 inches in all.
const KEYS_FRAMES: [MemberFrame; 3] = kit::compartments([0.4, 0.35, 0.75]);
static KEYS_MEMBERS: [MemberSpec; 3] = [
    MemberSpec { name: "Attributes", frame: KEYS_FRAMES[2], outline: Outline::Polygon(RECT), points: &[], dress: Some(&ATTRIBUTES_DRESS) },
    MemberSpec { name: "Keys", frame: KEYS_FRAMES[1], outline: Outline::Polygon(RECT), points: &[], dress: Some(&KEYS_DRESS) },
    MemberSpec { name: "Name", frame: KEYS_FRAMES[0], outline: Outline::Polygon(RECT), points: &[], dress: Some(&HEADER_DRESS) },
];

/// The masters in the order the Shapes window lists them: the reference's six with DiaCraft's extras (Note after Primary Key Separator; One to One, One to Many, Many to Many
/// and Note Link after Relationship), and Entity with Keys, hidden: folded into Entity, it stays for the drawings that hold it.
pub(super) static MASTERS: [MasterSpec; 12] = [
    masters::CROWS_FOOT_ENTITY,
    masters::CROWS_FOOT_ENTITY_WITH_ATTRIBUTES,
    masters::CROWS_FOOT_ATTRIBUTE,
    masters::CROWS_FOOT_PRIMARY_KEY_ATTRIBUTE,
    masters::CROWS_FOOT_PRIMARY_KEY_SEPARATOR,
    MasterSpec {
        identity: (SERIES, 3),
        id: "crows-foot.note",
        name: super::names::master("crows-foot.note"),
        width: 1.4,
        height: 0.8,
        outline: Outline::Code { build: kit::note, text: TextBox::FULL },
        points: &SIDES,
        more: &More::PLACEABLE,
    },
    MasterSpec {
        identity: (SERIES, 4),
        id: "crows-foot.relationship",
        name: super::names::master("crows-foot.relationship"),
        width: 36.07 / 25.4,
        height: 0.0,
        outline: Outline::Connector(relationship::LOOK),
        points: &[pt(0.0, 0.0, 0.0, 0.0), pt(1.0, 0.0, 0.0, 0.0)],
        more: &relationship::MORE,
    },
    MasterSpec {
        identity: (SERIES, 5),
        id: "crows-foot.one-to-one",
        name: super::names::master("crows-foot.one-to-one"),
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(one_to_one::LOOK),
        points: &[],
        more: &one_to_one::MORE,
    },
    MasterSpec {
        identity: (SERIES, 6),
        id: "crows-foot.one-to-many",
        name: super::names::master("crows-foot.one-to-many"),
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(one_to_many::LOOK),
        points: &[],
        more: &one_to_many::MORE,
    },
    MasterSpec {
        identity: (SERIES, 7),
        id: "crows-foot.many-to-many",
        name: super::names::master("crows-foot.many-to-many"),
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(many_to_many::LOOK),
        points: &[],
        more: &many_to_many::MORE,
    },
    MasterSpec {
        identity: (SERIES, 8),
        id: "crows-foot.note-link",
        name: super::names::master("crows-foot.note-link"),
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(NOTE_LINK),
        points: &[],
        more: &More::NONE,
    },
    MasterSpec {
        identity: (SERIES, 2),
        id: "crows-foot.entity-with-keys",
        name: super::names::master("crows-foot.entity-with-keys"),
        width: 2.0,
        height: 1.5,
        outline: Outline::Group { members: &KEYS_MEMBERS, text: TextBox::FULL },
        points: &GRID3,
        more: &KEYS_MORE,
    },
];

// ---- the entities as lists (the owner's ruling Q-CROWSFOOT-HOW (a), 2026-12-08) -------------------------------------------------
//
// Entity and Entity With Attributes are classifier lists as UML Class's are (`draw::container::items`): a drop makes a Primary Key Attribute, a Primary Key Separator and two
// Attributes, which stand on the page as shapes of their own (`hooks::uml_lists`), and an Attribute dropped on an entity joins it. The entity holds the name in a header band whose height is
// `User.HdrHgt`, and the list lays its items out under it: the entity grows as attributes are added, and as lines are typed into an attribute or into the name.

/// The least height of an entity's header on paper: what the entity's 40.64 mm (M5) leave over the three items of one line a drop makes (M12), 11 mm.
const HEADER_IN: f64 = 11.0 / 25.4;
/// The least height of an attribute in a list on paper: the Primary Key Attribute's (M5, 9.88 mm), one line of 10 points under margins of 8 points. DiaCraft's own measure of such a
/// line is 0.38894 inch, under it, so that one line does not make an item taller than its master.
const ITEM_IN: f64 = 9.88 / 25.4;
/// The Attribute's own height out of a list (M5, 14.11 mm): its text block (M6, 0.7 of it, 9.88 mm) and the room under and over the block.
const ATTRIBUTE_IN: f64 = 14.11 / 25.4;

/// What an entity and its items add to what the family writes (ours): the header's height and the name's block in it, the Resize List handle on the right edge, and an
/// item's height that follows its words and its place (`User.ItemIndex`, -1 out of any list).
pub(super) fn finish(id: &str, shape: &mut Shape) {
    match id {
        "crows-foot.entity" | "crows-foot.entity-with-attributes" => finish_entity(shape),
        "crows-foot.attribute" => finish_item(shape, ATTRIBUTE_IN),
        "crows-foot.primary-key-attribute" => finish_item(shape, ITEM_IN),
        _ => {}
    }
}

/// Writes a cell of a master being built: the names are this module's own, so the model refuses none.
fn write(sheet: &mut Sheet, addr: &CellAddr, formula: &str, unit: &str) {
    let cell = Cell::with_formula(formula, None);
    let written = sheet.set_cell(addr, if unit.is_empty() { cell } else { cell.with_unit(unit) });
    debug_assert!(written.is_ok(), "{written:?}");
}

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// The header is as tall as its least height on paper, or as the name's lines need at the entity's width; the name's block is the header, kept to the top however tall the list grows.
fn finish_entity(shape: &mut Shape) {
    let factor = drop_factor(Factor::Shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    write(sheet, &user("HdrHgt"), &format!("MAX({}*{factor},TEXTHEIGHT(TheText,Width))", number_text(HEADER_IN)), "MM");
    for (name, formula) in [
        ("TxtPinX", "Width*0.5"),
        ("TxtPinY", "Height-User.HdrHgt*0.5"),
        ("TxtWidth", "Width*1"),
        ("TxtHeight", "User.HdrHgt"),
        ("TxtLocPinX", "TxtWidth*0.5"),
        ("TxtLocPinY", "TxtHeight*0.5"),
    ] {
        write(sheet, &CellAddr::direct(name), formula, "IN");
    }
    // The Resize List handle stands on the right edge whatever the width is, and says what it does (M8), as a UML classifier's does.
    write(sheet, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X"), "Width", "IN");
    let tip = Cell::constant(Value::from_text("Resize List")).with_unit("STR");
    let told = sheet.set_cell(&CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Prompt"), tip);
    debug_assert!(told.is_ok(), "{told:?}");
}

/// An attribute is its least height on paper (`alone` out of a list, [`ITEM_IN`] in one), or as tall as its words need at its width and the room `alone` has round its block out of a list. Its
/// block is the shape less that room, and spans its width from its left edge, where its pin is (M6): its local pin is at that edge too. `User.ItemIndex` is its place in its list, counted
/// from 1, and -1 out of any list (M12).
fn finish_item(shape: &mut Shape, alone: f64) {
    let factor = drop_factor(Factor::Shape);
    let (item, room) = (number_text(ITEM_IN), number_text((alone - ITEM_IN).max(0.0)));
    let alone = number_text(alone);
    let sheet = Arc::make_mut(&mut shape.sheet);
    write(sheet, &user("ItemIndex"), "LISTORDER()", "");
    let room = format!("IF(User.ItemIndex>0,0,{room})*{factor}");
    let height = format!("MAX(IF(User.ItemIndex>0,{item},{alone})*{factor},TEXTHEIGHT(TheText,Width)+{room})");
    write(sheet, &CellAddr::direct("Height"), &height, "IN");
    write(sheet, &CellAddr::direct("TxtHeight"), &format!("Height-{room}"), "IN");
    write(sheet, &CellAddr::direct("TxtLocPinX"), "0", "IN");
}

/// The search words of the master with this id, space separated, or `""`. Plain English: what the figure is called elsewhere and what it is used for, and the names of the
/// inventory's sample list for the notation (C77: Entity, Attribute, Relationship, Primary Key Attribute, Primary Key Separator) that its purpose serves.
pub(super) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "crows-foot.entity" => "table record row attribute attributes column entity relationship diagram database",
        "crows-foot.entity-with-keys" => "primary key attribute separator pk keys table record entity column",
        "crows-foot.note" => "comment annotation remark text label",
        "crows-foot.relationship" => "cardinality crow's crow foot crows connector line optionality identifying minimum maximum one many zero",
        "crows-foot.one-to-one" => "one one 1:1 cardinality relationship connector line",
        "crows-foot.one-to-many" => "one many 1:n 1:m cardinality relationship connector line parent child",
        "crows-foot.many-to-many" => "many many m:n cardinality relationship connector line junction",
        "crows-foot.note-link" => "comment annotation link connector dashed line attach",
        _ => "",
    }
}
