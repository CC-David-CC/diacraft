//! The org chart's runtime hooks: what a drop of a position and its menu need once the family's tables are no longer in the program.
//!
//! * **The family and the kind of a master** ([`family_of`]) are read from its series, one of the eleven, and from its id, `<stencil>.<kind>` ([`Kind::key`]). Never from the ordinal of
//!   its identity: a renewed master writes another, and a descriptor of the stencil index holds the one written. The family's builder tables hold the same pairs, which
//!   `hooks::tests` compares.
//! * **The dressing of a dropped position** ([`dressing`]): the text of fields and the marker row, from the family and the kind alone.
//! * **The menu**: Delete Picture, Hide Picture and the seven kinds of Change Position Type.

use std::sync::Arc;

use diacraft_doc::{Document, Section, Text, TextPart};

use crate::draw::Problem;
use crate::draw::actions::{Handler, Maker};
use crate::stencil::MasterSpec;
use crate::stencil::orgchart::marker_section;

/// The eleven families of org chart shapes (and the other specs' R3): DiaCraft's own names and looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Look {
    Outline,
    Shaded,
    Round,
    Tab,
    Stack,
    Raised,
    Spacious,
    SideBar,
    Underline,
    Split,
    Compact,
}

impl Look {
    /// Every family, in the stencils' order in More Shapes (owner ruling, 2026-11-29, option (b)): More Shapes keeps this order; the Change Style gallery is [`Look::GALLERY`].
    pub(crate) const ALL: [Look; 11] = [
        Look::Outline,
        Look::Shaded,
        Look::Compact,
        Look::Round,
        Look::Tab,
        Look::Stack,
        Look::Raised,
        Look::Spacious,
        Look::SideBar,
        Look::Split,
        Look::Underline,
    ];

    /// The ten families of the Change Style (Families) gallery, in the reference's order (owner ruling, 2026-11-30, Q38-C (a)): no Cards. Compact is DiaCraft's name for the
    /// reference's Cards, so it is no tile. That is DiaCraft's own rule: `orgchart.change_family` still takes `compact`, so a drawing that already uses it keeps working.
    pub(crate) const GALLERY: [Look; 10] =
        [Look::Outline, Look::Tab, Look::SideBar, Look::Split, Look::Shaded, Look::Round, Look::Stack, Look::Spacious, Look::Underline, Look::Raised];

    /// The id `orgchart.change_family` takes: the stencil's id without its `orgchart-` prefix.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Look::Outline => "outline",
            Look::Shaded => "shaded",
            Look::Round => "round",
            Look::Tab => "tab",
            Look::Stack => "stack",
            Look::Raised => "raised",
            Look::Spacious => "spacious",
            Look::SideBar => "side-bar",
            Look::Underline => "underline",
            Look::Split => "split",
            Look::Compact => "compact",
        }
    }

    /// The family's name, as the gallery shows it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Look::Outline => "Outline",
            Look::Shaded => "Shaded",
            Look::Round => "Round",
            Look::Tab => "Tab",
            Look::Stack => "Stack",
            Look::Raised => "Raised",
            Look::Spacious => "Spacious",
            Look::SideBar => "Side Bar",
            Look::Underline => "Underline",
            Look::Split => "Split",
            Look::Compact => "Compact",
        }
    }

    /// The id of the family's stencil.
    pub(crate) fn stencil(self) -> &'static str {
        match self {
            Look::Outline => "orgchart",
            Look::Shaded => "orgchart-shaded",
            Look::Round => "orgchart-round",
            Look::Tab => "orgchart-tab",
            Look::Stack => "orgchart-stack",
            Look::Raised => "orgchart-raised",
            Look::Spacious => "orgchart-spacious",
            Look::SideBar => "orgchart-side-bar",
            Look::Underline => "orgchart-underline",
            Look::Split => "orgchart-split",
            Look::Compact => "orgchart-compact",
        }
    }

    /// The family of the word `word` ([`Look::word`]), or of its stencil's id.
    pub(crate) fn parse(word: &str) -> Option<Look> {
        Look::ALL.into_iter().find(|l| l.word() == word || l.stencil() == word)
    }
}

/// What a master of a family is: one of the seven positions by rank, a group master, a title or a reporting line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Kind {
    Executive,
    Manager,
    Position,
    Assistant,
    Consultant,
    Vacancy,
    Staff,
    TeamFrame,
    MultipleShapes,
    ThreePositions,
    Title,
    TitleDate,
    DynamicConnector,
    DottedLineReport,
    DirectAdditionalManager,
}

impl Kind {
    /// Every kind, in the order of the masters of a stencil of the ten families.
    const ALL: [Kind; 15] = [
        Kind::Executive,
        Kind::Manager,
        Kind::Position,
        Kind::Assistant,
        Kind::Consultant,
        Kind::Vacancy,
        Kind::Staff,
        Kind::TeamFrame,
        Kind::MultipleShapes,
        Kind::ThreePositions,
        Kind::Title,
        Kind::TitleDate,
        Kind::DynamicConnector,
        Kind::DottedLineReport,
        Kind::DirectAdditionalManager,
    ];

    /// The seven positions, by rank: the order of the Change Position Type flyout.
    pub(crate) const POSITIONS: [Kind; 7] =
        [Kind::Executive, Kind::Manager, Kind::Position, Kind::Assistant, Kind::Consultant, Kind::Vacancy, Kind::Staff];

    /// The word of a position's kind: the value of its marker `User.DiaCraftOrgPosition` and the name of its menu row; `None` for a master that is no position.
    pub(crate) fn word(self) -> Option<&'static str> {
        Some(match self {
            Kind::Executive => "Executive",
            Kind::Manager => "Manager",
            Kind::Position => "Position",
            Kind::Assistant => "Assistant",
            Kind::Consultant => "Consultant",
            Kind::Vacancy => "Vacancy",
            Kind::Staff => "Staff",
            _ => return None,
        })
    }

    /// The position of the marker's word `word`.
    pub(crate) fn of_word(word: &str) -> Option<Kind> {
        Kind::POSITIONS.into_iter().find(|k| k.word().is_some_and(|w| w.eq_ignore_ascii_case(word.trim())))
    }

    /// The part of a master's id after its stencil's.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Kind::Executive => "executive",
            Kind::Manager => "manager",
            Kind::Position => "position",
            Kind::Assistant => "assistant",
            Kind::Consultant => "consultant",
            Kind::Vacancy => "vacancy",
            Kind::Staff => "staff",
            Kind::TeamFrame => "team-frame",
            Kind::MultipleShapes => "multiple-shapes",
            Kind::ThreePositions => "three-positions",
            Kind::Title => "title",
            Kind::TitleDate => "title-date",
            Kind::DynamicConnector => "dynamic-connector",
            Kind::DottedLineReport => "dotted-line-report",
            Kind::DirectAdditionalManager => "direct-additional-manager",
        }
    }

    pub(crate) fn is_position(self) -> bool {
        self.word().is_some()
    }
}

/// The series of each family's stencil.
const SERIES: [(u16, Look); 11] = [
    (8, Look::Outline),
    (384, Look::Shaded),
    (385, Look::Round),
    (386, Look::Tab),
    (387, Look::Stack),
    (388, Look::Raised),
    (389, Look::Spacious),
    (390, Look::SideBar),
    (391, Look::Underline),
    (392, Look::Split),
    (393, Look::Compact),
];

/// The bytes the org chart's hook data takes in the program.
#[cfg(test)]
pub(super) const TABLE_BYTES: usize = size_of_val(&SERIES) + size_of_val(&Kind::ALL);

/// The family and the kind of a master of the eleven stencils; `None` for any other master.
pub(crate) fn family_of(spec: &MasterSpec) -> Option<(Look, Kind)> {
    let look = SERIES.iter().find(|(of, _)| *of == spec.identity.0)?.1;
    let key = spec.id.strip_prefix(look.stencil())?.strip_prefix('.')?;
    Kind::ALL.into_iter().find(|kind| kind.key() == key).map(|kind| (look, kind))
}

/// The master of `kind` in `look`'s stencil; `None` where the family has none (Compact has no Position, no groups, titles or lines).
pub(crate) fn master_of(look: Look, kind: Kind) -> Option<&'static MasterSpec> {
    let id = format!("{}.{}", look.stencil(), kind.key());
    crate::stencil::find_master(&id).filter(|spec| spec.id == id)
}

/// The text and the marker a group dropped from a position's master keeps of its own: `None` for a master that is no position.
pub(crate) fn dressing(spec: &MasterSpec) -> Option<(Text, Section)> {
    let (look, kind) = family_of(spec)?;
    let word = kind.word()?;
    Some((position_text(look, kind), marker_section(word)))
}

// ---- a position's words ----------------------------------------------------------------------------------------------------------------------------------------------------

/// The member that holds the `name` member, the band (revised 2026-11-30): M4's member of one text line's height, the first member (Stack's third), in
/// each family with data. None on a Compact card (its words are its own members') and on the Staff (its one line, the name, stays on the group); the nine families other than
/// Outline take Belt's pattern, provisional.
pub(in crate::stencil) fn band(look: Look, kind: Kind) -> Option<usize> {
    match (look, kind) {
        (Look::Compact, _) | (_, Kind::Staff) => None,
        (Look::Stack, _) => Some(2),
        _ => Some(0),
    }
}

/// Whether the position's name is its `name` member's (the band holds it, [`band`]) rather than the group's (the Staff's one line).
pub(in crate::stencil) fn name_on_member(look: Look, kind: Kind) -> bool {
    band(look, kind).is_some()
}

/// The field of the name, read through `of` (`""` on the group, `Sheet.5!` on the `name` member): the formula, and the text it shows on drop. M18: the Vacancy's name shows "Vacant"
/// until a name is filled in.
pub(in crate::stencil) fn name_field(kind: Kind, of: &str) -> (String, String) {
    if kind == Kind::Vacancy {
        (format!(r#"IF(STRSAME({of}Prop.Name,"Name"),"Vacant",{of}Prop.Name)"#), "Vacant".to_owned())
    } else {
        (format!("{of}Prop.Name"), "Name".to_owned())
    }
}

/// The fields the group's own words show, in the order of its `Field` rows: the title, and Spacious's department below it; the Staff's name, its one line.
pub(in crate::stencil) fn shown_fields(look: Look, kind: Kind) -> Vec<(String, String)> {
    if !name_on_member(look, kind) {
        return vec![name_field(kind, "")];
    }
    let mut out = vec![("Prop.Title".to_owned(), "Title".to_owned())];
    if look == Look::Spacious {
        out.push(("Prop.Department".to_owned(), "Department".to_owned()));
    }
    out
}

/// The text a position's group shows: its fields, one line each, in its one character format. A Compact card's group holds the hidden word "Name", its lines
/// being its members'.
pub(in crate::stencil) fn position_text(look: Look, kind: Kind) -> Text {
    if look == Look::Compact {
        return Text { parts: vec![TextPart::Chars(Arc::from("Name"))], ..Text::default() };
    }
    let mut parts = vec![TextPart::Cp(0)];
    for (ix, (_, shown)) in shown_fields(look, kind).into_iter().enumerate() {
        if ix > 0 {
            parts.push(TextPart::Chars(Arc::from("\n")));
        }
        parts.push(TextPart::Fld { ix: u32::try_from(ix).unwrap_or(0), text: Arc::from(shown.as_str()) });
    }
    Text { parts, ..Text::default() }
}

// ---- the menu of a position ------------------------------------------------------------------------------------------------------------------------------------------------

fn delete_picture(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    crate::draw::relayout::org_picture::delete_picture(doc, page, id).map(|_| ())
}

fn toggle_picture(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    crate::draw::relayout::org_family::toggle_picture(doc, page, id).map(|_| ())
}

pub(in crate::stencil) const DELETE_PICTURE: Handler = Handler { key: "org_picture_delete", word: "org_picture_delete", run: delete_picture };
pub(in crate::stencil) const HIDE_PICTURE: Handler = Handler { key: "org_picture_hide", word: "org_picture_hide", run: toggle_picture };

/// One kind of Change Position Type: the maker of the menu row.
macro_rules! to_kind {
    ($constant:ident, $name:ident, $kind:expr) => {
        fn $name(doc: &mut Document, page: u32, id: u32, above: u32) -> Result<(), Problem> {
            crate::draw::relayout::org_family::change_type(doc, page, &[id], $kind, above).map(|_| ())
        }

        pub(in crate::stencil) const $constant: Maker = Maker { key: concat!("org_", stringify!($name)), word: "org_change_type", run: $name };
    };
}

to_kind!(TO_EXECUTIVE, to_executive, Kind::Executive);
to_kind!(TO_MANAGER, to_manager, Kind::Manager);
to_kind!(TO_POSITION, to_position, Kind::Position);
to_kind!(TO_ASSISTANT, to_assistant, Kind::Assistant);
to_kind!(TO_CONSULTANT, to_consultant, Kind::Consultant);
to_kind!(TO_VACANCY, to_vacancy, Kind::Vacancy);
to_kind!(TO_STAFF, to_staff, Kind::Staff);
