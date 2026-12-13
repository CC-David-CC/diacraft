//! What each step of the undo history is called (`docs/editing-commands.md`).
//!
//! One row for each gesture whose name a command chooses. The first block holds the names the reference app was read to give them, written as it writes them, letter case included. The second
//! holds the names of the gestures it was not read for (census question): DiaCraft's own, until a follow-up writes the reference's here, and nowhere else. A step whose name is not in
//! this table (Delete, Cut, Paste and the rest) is named by its command as it is. The names are fixed English words.
//!
//! A step is named after the edit has run ([`crate::Session::edit_named`]), so a result can choose the name: [`by_list_change`] is the one rule that does.

// ---- read from the reference --------------------------------------------------------------------------------------------------------------------------

/// A master dropped on the page that joins no list, and an AutoConnect that names a master.
pub const DROP_ON_PAGE: &str = "Drop On Page";
/// A shape dropped or moved so that it joins a classifier's list.
pub const INSERT_INTO_LIST: &str = "Insert into List";
/// An item moved out of its list.
pub const REMOVE_FROM_LIST: &str = "Remove from List";
/// One shape dragged, no list changed (and a program's move).
pub const MOVE_OBJECT: &str = "Move Object";
/// An arrow key on one selected shape.
pub const MOVE_OBJECTS: &str = "Move Objects";
/// A control handle dragged.
pub const MODIFY_CONTROL: &str = "Modify Control";
/// A connector's leg dragged.
pub const MANUAL_EDIT: &str = "Manual Edit";
/// Text typed into a shape and committed.
pub const SET_TEXT: &str = "Set Text";
/// The Text dialog's OK.
pub const CHARACTER_PROPERTIES: &str = "Character Properties";
/// Ctrl+D.
pub const DUPLICATE: &str = "Duplicate";
/// Home, Change Shape.
pub const CHANGE_SHAPE: &str = "Change Shape";
/// A quarter turn, as Ctrl+R and Ctrl+L make.
pub const ROTATE_SHAPE: &str = "Rotate Shape";
/// A flip.
pub const FLIP_SHAPE: &str = "Flip Shape";
/// Reverse Ends: the ends of a connector swapped.
pub const SWAP_ENDS: &str = "Swap Ends";
pub const BRING_TO_FRONT: &str = "Bring to Front";
pub const SEND_TO_BACK: &str = "Send to Back";
/// A shape's context command that runs a behaviour of its master.
pub const SHAPE_ACTION: &str = "Shape Action";
/// A value typed in the Shape Data window.
pub const SHAPE_DATA: &str = "Shape Data";
/// Shape data sets applied to shapes (census F120).
pub const APPLY_SET: &str = "Apply set";
/// A comment's text committed (a new comment with its text is one step, named so too).
pub const MODIFY_COMMENT_TEXT: &str = "Modify Comment Text";
/// Insert, Swimlane, and the Swimlane tile dropped on a lane.
pub const INSERT_SWIMLANE: &str = "Insert Swimlane";
/// The Hyperlinks dialog's OK.
pub const INSERT_HYPERLINKS: &str = "Insert Hyperlinks";
pub const INSERT_PICTURE: &str = "Insert Picture";
pub const HIDE_PICTURE: &str = "Hide Picture";
pub const SHOW_PICTURE: &str = "Show Picture";
pub const DELETE_PICTURE: &str = "Delete Picture";
/// Home, Shape Styles, Quick Styles, Allow Themes, cleared (and ticked again).
pub const ALLOW_THEMES: &str = "Allow Themes";
/// Home, Shape Styles, Quick Styles, Remove Theme.
pub const REMOVE_THEME: &str = "Remove Theme";
/// Group on one member of a group.
pub const GROUP: &str = "Group";
/// No Data Graphic (census F1740).
pub const REMOVE_DATA_GRAPHIC: &str = "Remove Data Graphic";
/// A tile of the Data Graphics gallery clicked with a field highlighted (census F1739, part 22 ask 1).
pub const APPLY_CALLOUT: &str = "Apply Callout for Recordset field";
/// Apply after Linking Data to Shapes turned on or off (the caption of the menu item).
pub const APPLY_AFTER_LINK: &str = "Apply after Linking Data to Shapes";
/// Data, Display Data, Insert Legend (census F1437).
pub const INSERT_LEGEND: &str = "Insert Legend";
/// A guide dragged out of a ruler, or a guide point out of the corner where the rulers meet.
pub const ADD_GUIDE: &str = "Add Guide";
/// Delete of the selected guides, points and lines (census: the Undo caption of a point, of a line and of several together).
pub const DELETE: &str = "Delete";
/// A line guide dragged to another place (census, step 1: the Undo caption was Set Pin); a guide point's move is [`MOVE_OBJECTS`].
pub const SET_PIN: &str = "Set Pin";
/// Home, Arrange, Group, Ungroup, of a shape that has a data graphic: one whose only members are its graphic's is left as it is, and one that held members of its own is taken apart.
pub const UNGROUP: &str = "Ungroup";
/// A rectangle drawn with the Rectangle tool.
pub const ADD_RECTANGLE: &str = "Add Rectangle";
/// A line, an arc, or a pencil or freeform stroke drawn as one segment: a 1-D shape.
pub const ADD_ONE_D_SHAPE: &str = "Add 1-D Shape";
/// A page that is not a background added: the page tabs' plus, Shift+F11, Insert, New Page and Blank Page (census).
pub const NEW_PAGE: &str = "New Page";
/// A page tab's right click, Insert, then OK in Page Setup (the window's batch around `page.add`).
pub const INSERT_PAGE: &str = "Insert Page";
/// Insert, New Page, Duplicate This Page, and the page tab's Duplicate (`page.duplicate`).
pub const DUPLICATE_PAGE: &str = "Duplicate Page";

// ---- not read yet: DiaCraft's own names -----------------------------------------------------------------------------------------------------

/// A drag of several shapes (and a program's move of several).
pub const MOVE_SEVERAL: &str = "Move shapes";
/// An arrow key on several shapes.
pub const MOVE_SEVERAL_BY_KEY: &str = "Move shapes";
/// A resize by a handle.
pub const RESIZE_SHAPE: &str = "Resize shape";
pub const RESIZE_SHAPES: &str = "Resize shapes";
/// A turn by the rotation handle, or to an angle, or by an angle that is no quarter turn.
pub const ROTATE_SHAPES: &str = "Rotate shapes";
pub const GROUP_SHAPES: &str = "Group shapes";
pub const UNGROUP_SHAPES: &str = "Ungroup shapes";
pub const RECONNECT_CONNECTOR: &str = "Reconnect connector";
pub const RESET_CONNECTOR: &str = "Reset connector";
/// The ribbon's Fill, Line, and the Format Shape pane.
pub const FORMAT_SHAPES: &str = "Format shapes";
/// The ribbon's Font Size and Bold, and the Text dialog's Font and Paragraph tabs.
pub const FORMAT_TEXT: &str = "Format text";
/// The Size & Position window.
pub const SET_SIZE: &str = "Set size";
pub const SET_POSITION: &str = "Set position";
/// Edit Points: a vertex dragged or nudged, added, deleted, a segment bent or straightened, an arc's eccentricity set.
pub const MOVE_VERTEX: &str = "Move Vertex";
pub const ADD_VERTEX: &str = "Add Vertex";
pub const DELETE_VERTEX: &str = "Delete Vertex";
pub const CHANGE_SEGMENT: &str = "Change Segment";
pub const CHANGE_ARC: &str = "Change Arc";
/// A ShapeSheet cell.
pub const EDIT_FORMULA: &str = "Edit formula";
/// An AutoConnect that names no master: a copy, or a join of two shapes.
pub const AUTOCONNECT: &str = "AutoConnect";
pub const ADD_CONTAINER: &str = "Add container";
/// The Connector tool.
pub const ADD_CONNECTOR: &str = "Add connector";
pub const BRING_FORWARD: &str = "Bring forward";
pub const SEND_BACKWARD: &str = "Send backward";
/// The Org Chart's Card Styles gallery.
pub const CHANGE_ORG_CHART_STYLE: &str = "Change Org Chart Style";
/// The Shape Data Sets window's Add, Rename, Define and Delete (census part 29, ask 4, reads the reference's names).
pub const ADD_SHAPE_DATA_SET: &str = "Add Shape Data Set";
pub const RENAME_SHAPE_DATA_SET: &str = "Rename Shape Data Set";
pub const DEFINE_SHAPE_DATA_SET: &str = "Define Shape Data";
pub const DELETE_SHAPE_DATA_SET: &str = "Delete Shape Data Set";
/// Shapes dropped on another page's tab, or `shape.transfer_page`: moved there, or with Ctrl (`copy`) copied there.
pub const MOVE_TO_PAGE: &str = "Move Shapes to Page";
pub const COPY_TO_PAGE: &str = "Copy Shapes to Page";

// ---- the rule that lets a result choose ----------------------------------------------------------------------------------------------------------------

/// The classifier lists each of some shapes was an item of, before a step and after it (`draw::container::classifier_lists_held`), the shapes in the same order both times.
pub(crate) type ListsHeld = Vec<Vec<u32>>;

/// The name a change of the lists gives a step: [`INSERT_INTO_LIST`] when one of the shapes is in a list it was not in before, else [`REMOVE_FROM_LIST`] when one left a list it was in, else
/// `None`, which keeps the command's own name. `was` and `now` are the lists of the same shapes in the same order; a shape the step made held none before.
pub(crate) fn by_list_change(was: &ListsHeld, now: &ListsHeld) -> Option<&'static str> {
    let none: Vec<u32> = Vec::new();
    let held = |lists: &ListsHeld, at: usize| lists.get(at).unwrap_or(&none).iter().copied().collect::<std::collections::HashSet<u32>>();
    let mut left = false;
    for at in 0..now.len().max(was.len()) {
        let (before, after) = (held(was, at), held(now, at));
        if after.iter().any(|list| !before.contains(list)) {
            return Some(INSERT_INTO_LIST);
        }
        left |= before.iter().any(|list| !after.contains(list));
    }
    left.then_some(REMOVE_FROM_LIST)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(was: &[&[u32]], now: &[&[u32]]) -> Option<&'static str> {
        let held = |lists: &[&[u32]]| lists.iter().map(|l| l.to_vec()).collect::<ListsHeld>();
        by_list_change(&held(was), &held(now))
    }

    #[test]
    fn a_list_joined_wins_over_a_list_left_and_no_change_keeps_the_commands_name() {
        assert_eq!(named(&[&[]], &[&[1]]), Some(INSERT_INTO_LIST));
        assert_eq!(named(&[&[1]], &[&[]]), Some(REMOVE_FROM_LIST));
        assert_eq!(named(&[&[1]], &[&[2]]), Some(INSERT_INTO_LIST), "from one list into another");
        assert_eq!(named(&[&[1], &[]], &[&[], &[1]]), Some(INSERT_INTO_LIST), "one shape left and another joined");
        assert_eq!(named(&[&[1], &[]], &[&[1], &[]]), None, "a reorder is no change of lists");
        assert_eq!(named(&[], &[]), None);
        assert_eq!(named(&[&[1, 2]], &[&[2, 1]]), None);
    }
}
