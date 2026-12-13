//! The shortcut-menu rows of the org chart masters (M11), each run through a command as maps them (ours): Arrange Subordinates... opens the window's dialog of
//! `orgchart.arrange`, Change Picture... the picture chooser of `orgchart.picture_set`, Delete Picture and Hide Picture run `orgchart.picture_delete` and `orgchart.picture_hide`, the seven
//! kinds of Change Position Type change the position's master to the kind's, and Properties opens the Shape Data window. Hide Subordinates is greyed as it was dropped, and Synchronize Subordinates and Create
//! Synchronized Copy... are greyed with no effect: hiding a subtree and synchronized copies are not built (`docs/gaps.md`). The rows a flyout holds are marked by the finisher (`FlyoutChild`).

use super::spec::Kind;
use crate::draw::actions::{Behaviour, Dialog, Maker};
use crate::stencil::hooks::org::{
    DELETE_PICTURE, HIDE_PICTURE, TO_ASSISTANT, TO_CONSULTANT, TO_EXECUTIVE, TO_MANAGER, TO_POSITION, TO_STAFF, TO_VACANCY,
};
use crate::stencil::meta::ActionRow;

/// The rows of a position's menu that stand in a flyout of the row before them, by name.
pub(crate) const FLYOUT: [&str; 13] = [
    "ArrangeSubs",
    "ShowHideSubs",
    "SyncSubs",
    "InsertPicture",
    "DeletePicture",
    "ShowPicture",
    "Executive",
    "Manager",
    "Position",
    "Assistant",
    "Consultant",
    "Vacancy",
    "Staff",
];

/// The row of the kind `kind` in the Change Position Type flyout, ticked on the master of that kind.
const fn kind_row(row: &'static str, maker: Maker, ticked: bool) -> ActionRow {
    let made = ActionRow::new(row, row).does(Behaviour::Make(maker));
    if ticked { made.checked() } else { made }
}

/// A position's eighteen rows (M11), the row of its own kind ticked.
const fn position(kind: Kind) -> [ActionRow; 18] {
    [
        ActionRow::new("SubordinateOptions", "Subordinates"),
        ActionRow::new("ArrangeSubs", "Arrange Subordinates...").does(Behaviour::Open(Dialog::Own("org_arrange"))),
        ActionRow::new("ShowHideSubs", "Hide Subordinates").disabled(),
        ActionRow::new("SyncSubs", "Synchronize Subordinates"),
        ActionRow::new("PictureOptions", "Picture"),
        ActionRow::new("InsertPicture", "Change Picture...").does(Behaviour::Open(Dialog::Own("org_picture"))),
        ActionRow::new("DeletePicture", "Delete Picture").does(Behaviour::Run(DELETE_PICTURE)),
        ActionRow::new("ShowPicture", "Hide Picture").does(Behaviour::Run(HIDE_PICTURE)),
        ActionRow::new("ChangeType", "Change Position Type"),
        kind_row("Executive", TO_EXECUTIVE, matches!(kind, Kind::Executive)),
        kind_row("Manager", TO_MANAGER, matches!(kind, Kind::Manager)),
        kind_row("Position", TO_POSITION, matches!(kind, Kind::Position)),
        kind_row("Assistant", TO_ASSISTANT, matches!(kind, Kind::Assistant)),
        kind_row("Consultant", TO_CONSULTANT, matches!(kind, Kind::Consultant)),
        kind_row("Vacancy", TO_VACANCY, matches!(kind, Kind::Vacancy)),
        kind_row("Staff", TO_STAFF, matches!(kind, Kind::Staff)),
        ActionRow::new("Row_17", "Create Synchronized Copy..."),
        ActionRow::new("Row_18", "%Properties").runs("DOCMD(1312)"),
    ]
}

pub(super) static EXECUTIVE: [ActionRow; 18] = position(Kind::Executive);
pub(super) static MANAGER: [ActionRow; 18] = position(Kind::Manager);
pub(super) static POSITION: [ActionRow; 18] = position(Kind::Position);
pub(super) static ASSISTANT: [ActionRow; 18] = position(Kind::Assistant);
pub(super) static CONSULTANT: [ActionRow; 18] = position(Kind::Consultant);
pub(super) static VACANCY: [ActionRow; 18] = position(Kind::Vacancy);
pub(super) static STAFF: [ActionRow; 18] = position(Kind::Staff);

/// The team frame's one row: Properties, hidden (M11).
pub(super) static TEAM_FRAME: [ActionRow; 1] = [ActionRow::new("Row_1", "%Properties").runs("DOCMD(1312)").hidden()];

/// A title's rows: Resize to Fit Text (greyed: what it does is not built) and Properties, hidden (M11).
pub(super) static TITLE: [ActionRow; 2] =
    [ActionRow::new("Row_1", "Resize to Fit Text"), ActionRow::new("Row_2", "%Properties").runs("DOCMD(1312)").hidden()];
