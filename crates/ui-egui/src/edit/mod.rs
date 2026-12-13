//! Drawing with the mouse and keyboard: the Pointer Tool and the Connector tool on the drawing area, the selection and its handles, the
//! Shapes window's tiles dropped on the page, text edited in place.
//!
//! **Every change is a command.** The window never edits the document itself: a drop is `shape.drop`, the end of a drag is
//! `shape.move`, `shape.resize`, `connector.add` or `connector.reconnect`, Delete is `shape.delete`, an edit of text is
//! `shape.set_text` (`docs/editing-commands.md`). Each is one undo step, so the toolbar's Undo and Ctrl+Z cover all of it.
//!
//! **A drag is drawn at once and committed on release.** While the pointer is down the window paints a light preview of the moving
//! shapes' outlines over the last picture and sends nothing; the one command goes on release. The render worker then draws a new
//! picture, and until it arrives the preview stays where the shapes now are, so nothing jumps back for a moment.
//!
//! **What the pointer meets comes from the model** (`scene.rs`): the shapes' frames and geometry, not the picture. Selection lives
//! here and not in the document (`docs/editing-commands.md`: "selection stays in the window").
//!
//! Choices no specification settles are marked `Assumed` in the code and listed in the task's report.

pub mod autoconnect;
mod bidi_text;
mod block;
mod callout;
mod conn_edges;
mod controls;
mod draw;
pub mod geom;
mod gesture;
mod group_text;
mod guides;
mod keyboard_menu;
mod keys;
mod legs;
pub mod list_place;
mod paint;
mod points;
mod region;
pub(crate) mod reopen;
pub mod scene;
mod select_look;
mod set_stretch;
pub mod snapping;
mod text;
mod text_copy;
mod text_view;
pub(crate) mod tiles;

use egui::{Pos2, Rect, Ui};
use serde_json::{Value, json};

use diacraft_units::Unit;

use self::geom::P;
use self::scene::{Item, Scene};
use crate::app::DiacraftApp;
use crate::canvas::page_drawing::PageSettings;
use crate::canvas::view::View;
use crate::help::ScreenTips as _;

pub use self::block::ShownBlock;
pub(crate) use self::conn_edges::min_gap_range;
pub use self::conn_edges::{MAX_WINDOW_EDGES, MAX_WINDOW_SHAPES, PointsView};
pub(crate) use self::draw::tool_of_command;
pub use self::paint::MAX_POINTS_MARKED;
pub use self::text::{plain_text, shape_text};
pub use self::tiles::TileDrag;

/// How far, in points, the pointer must move with the button down before a press becomes a drag.
pub const DRAG_START: f32 = 4.0;
/// How near, in points, the pointer must be to a line to hit it.
pub const HIT_REACH: f32 = 5.0;
/// How near, in points, to a handle or the end of a connector to take hold of it.
pub const HANDLE_REACH: f32 = 8.0;
/// How near, in points, to a connection point to be glued to it.
pub const POINT_REACH: f32 = 10.0;
/// The least a side of a shape can be made by dragging a handle, in inches.
pub const LEAST_SIZE: f64 = 0.1;
/// How long a preview of a finished edit is kept waiting for the picture that shows it. After this the picture is trusted to be late and
/// the preview goes.
const PREVIEW_PATIENCE: std::time::Duration = std::time::Duration::from_millis(1500);

/// The tool the pointer works with (Home, Tools).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    /// Select, move and resize.
    #[default]
    Pointer,
    /// Drag from one shape to another to join them. **Assumed (from the spec's text): it stays on until the Pointer Tool or Esc.**
    Connector,
    /// A click or a drag on bare page makes a box of text; a click on a shape types into that shape ("Text tool and text
    /// boxes"). **Assumed (no specification says): the tool is used up by the box it opens, and the Pointer Tool is back while the person types.**
    Text,
    /// Insert, Text Box, Vertical Text Box: the Text tool for a box whose words run down it. **Ours (the spec
    /// says nothing of a click on a shape): it types into the shape as the Text tool does and leaves the way its text runs.** Used up
    /// by the box it opens, as the Text tool is.
    VerticalText,
    /// Moves, resizes and turns the text block of the one shape selected, apart from the shape. Stays on
    /// until the Pointer Tool or Esc, as the Connector tool does.
    TextBlock,
    /// One of the six drawing tools (Home, Tools, Drawing Tools; `draw.rs`): a drag draws a shape. Stays on until the Pointer Tool or Esc, as the Connector tool does.
    Draw(diacraft_engine::draw::pen::Tool),
    /// Home, Editing, Select, Area Select (`region.rs`): the next drag draws a net, even from a press on a shape. **Assumed (the page says "the next drag"): one drag uses it up and the
    /// Pointer Tool is back**; a click with no drag leaves it on.
    AreaSelect,
    /// Home, Editing, Select, Lasso Select (and the Draw tab's): the next drag draws a freeform loop, and the shapes inside it are selected; used up by one drag as Area Select is.
    Lasso,
}

impl Tool {
    /// The tool's name in the window's state and commands.
    pub const fn name(self) -> &'static str {
        match self {
            Tool::Pointer => "pointer",
            Tool::Connector => "connector",
            Tool::Text => "text",
            Tool::VerticalText => "vertical_text",
            Tool::TextBlock => "text_block",
            Tool::Draw(tool) => tool.name(),
            Tool::AreaSelect => "area_select",
            Tool::Lasso => "lasso_select",
        }
    }
}

/// What one frame of the drawing area knows about where things are.
#[derive(Clone, Copy)]
pub struct Cx {
    pub area: Rect,
    pub view: View,
    pub page: u32,
    pub settings: PageSettings,
}

impl Cx {
    /// The point of the page, in inches, under a screen point.
    pub fn page_at(&self, at: Pos2) -> P {
        self.view.to_page(self.area, at)
    }

    /// The screen point of a point of the page.
    pub fn screen_at(&self, p: P) -> Pos2 {
        self.view.to_screen(self.area, p)
    }

    /// `points` screen points as inches of the page at this zoom.
    pub fn reach(&self, points: f32) -> f64 {
        f64::from(points) / self.view.scale()
    }
}

/// The primary button and the pointer in one frame.
struct Pointer {
    /// Where the pointer last was, anywhere in the window.
    latest: Option<Pos2>,
    /// Where it is when it is over the drawing area and nothing is over that.
    over: Option<Pos2>,
    pressed: bool,
    down: bool,
    released: bool,
    mods: egui::Modifiers,
}

/// A finished edit whose result the picture on the screen does not show yet: the outlines are painted where the shapes now are.
struct After {
    page: u32,
    revision: u64,
    paths: Vec<Vec<P>>,
    /// When the edit finished, by the window's clock.
    since: std::time::Duration,
}

/// A click of the Pointer Tool on empty paper: where a Paste with nothing selected goes (census).
#[derive(Clone, Copy)]
pub(crate) struct ClickPlace {
    /// The page the click was on.
    pub page: u32,
    /// The drawing it was in (`Session::document_serial`): another drawing's pages have the same ids.
    pub document: u64,
    /// Where, in paper inches from the page's lower left.
    pub at: P,
}

/// What the window remembers of drawing: the tool, the selection, the gesture in progress, the text being edited.
#[derive(Default)]
pub struct EditState {
    pub tool: Tool,
    /// The Format Painter, while it is on: the look it picked up and whether it stays on (`painter.rs`). A mode of the drawing area beside the tools: choosing a tool puts it down.
    pub(crate) painter: Option<crate::painter::Painter>,
    /// The selected shapes of [`EditState::selection_page`], **the one chosen first leading** (what Align and the shape operations take as the first shape,
    /// `operations.rs`): a click or a press selects one shape alone, a Shift-click or a Ctrl-click adds a shape at the end, a rubber band lists the shapes it
    /// takes in the page's order (back to front) and a Shift-rubber-band adds them after what was selected.
    selection: Vec<u32>,
    selection_page: Option<u32>,
    scene: Option<Scene>,
    gesture: Option<gesture::Gesture>,
    tile: Option<TileDrag>,
    text: Option<text::TextEditing>,
    /// The editors that steps of the history closed, for an Undo to open again (`reopen.rs`).
    closed_editors: reopen::ClosedEditors,
    /// What the text editor draws with, and what it drew (`text_view.rs`).
    text_canvas: text_view::TextCanvas,
    after: Option<After>,
    /// Where the pointer was over the page (inches) in the last frame, for the highlight of the connection point under it.
    hover: Option<P>,
    /// Where the last right click on the page was, or where the keyboard's menu opened (`keyboard_menu.rs`), in inches: what Paste in the context menu pastes at.
    context: Option<P>,
    /// Where the last press on the drawing area was, in inches: where the keyboard's menu opens with nothing selected (`keyboard_menu.rs`).
    last_press: Option<P>,
    /// The click on empty paper a Paste with nothing selected goes to (`clipboard.rs`).
    pub(crate) click: Option<ClickPlace>,
    /// The shape under the last right click on the page, by `ID`, if one was, or the one the keyboard's menu is about (Show ShapeSheet in the context menu opens its sheet).
    context_hit: Option<u32>,
    /// The menu Shift+F10 or the Menu key asked for, while it is open (`keyboard_menu.rs`).
    key_menu: Option<keyboard_menu::KeyMenu>,
    told_unread: bool,
    /// Where the text block of the shape selected is, for the Text Block tool: read again when the drawing, the page or the shape changes.
    block: Option<block::BlockView>,
    /// The guides selected, by `ID`, none or one or several (Select by Type › Guides takes every guide of the page). Selecting shapes with the pointer or
    /// the keyboard drops them and selecting a guide drops the shapes; only Select by Type with Shapes and Guides ticked sets both.
    guides: Vec<u32>,
    /// A guide being dragged out of a ruler, and where the pointer is on the page while it is over the drawing area.
    ruler: Option<guides::RulerDrag>,
    ruler_pointer: Option<P>,
    /// AutoConnect: the shape the pointer rests on and the flyout open (`autoconnect.rs`).
    pub(crate) auto: autoconnect::AutoState,
    /// The places the pointer went through in this frame, as egui gave them (a stroke of the Pencil or the Freeform tool is made of them, `draw.rs`).
    trail: Vec<Pos2>,
    /// The drawing tool last used: the own part of the Drawing Tools split button shows and runs it (Home, Tools).
    pub(crate) last_pen: Option<diacraft_engine::draw::pen::Tool>,
    /// Whether Vertical Text Box was the row last chosen in the menu of the Insert tab's Text Box button, whose own part is that row. The
    /// window's, not the drawing's: no cell holds it and choosing takes no undo step.
    pub(crate) vertical_text_box: bool,
    /// The route of the one connector selected, for the handles on its legs (`legs.rs`).
    legs: Option<legs::Legs>,
    /// The end of the leader of the one callout selected, for its yellow handle (`callout.rs`).
    tip: Option<callout::Tip>,
    /// The control handles of the one shape selected (`controls.rs`).
    controls: Option<controls::Handles>,
    /// The marks the Pencil shows on the one shape selected, the vertex selected and the handles of an arc (`points.rs`).
    points: points::Points,
    /// The drawing, page and shape the end of a leader was last asked for (`callout.rs`), found or not, so that a shape that is no callout is not asked about again until something changes.
    tip_asked: Option<(u64, u64, u32, u32)>,
    /// The page as the engine's snap reads it (its guides, its grid, its settings), kept while the document and the page stay as they are.
    snap_page: Option<snapping::SnapCache>,
    /// What makes the index of a page's shapes and the targets of a drag ready off the window's thread, and how many answers it has given: a landing worked out
    /// before an answer is worked out again after it.
    reader: crate::snap_reader::SnapReader,
    /// Whether the reader was given by the caller ([`DiacraftApp::with_snap_reader`]) and not the window's own.
    reader_given: bool,
    reads_done: u64,
    /// Where the tile being dragged would land, and what it was worked out for, so that a frame with the pointer still asks nothing.
    tile_landing: Option<tiles::TileLanding>,
    /// Where the ghost of the tile being dragged was drawn in the last frame, on the screen.
    tile_ghost: Option<egui::Rect>,
    /// What dropping the master of the tile being dragged would make, worked out once for the drag (`tiles.rs`, U49).
    tile_shape: Option<tiles::TileShapeKept>,
    /// The `snap` of the answer of the last command a drag sent with it: what it snapped to and the shapes it held to guides (`held`).
    last_snap: Option<Value>,
    /// The document's Snap & Glue settings, with the drawing's generation and the revision they were read at: what the Dynamic Grid box shows
    /// and the window's own glue reads every frame, read once for each revision of a drawing (`snapping.rs`, `snap_settings_now`).
    settings: std::cell::Cell<Option<((u64, u64), diacraft_engine::snap::SnapSettings)>>,
}

impl EditState {
    /// Forgets everything about the old drawing: another one replaced it. The reader of pages is kept: what it is working on is of the old drawing, and its answer finds no
    /// page it is for.
    pub fn reset(&mut self) {
        let (tool, reader, given, pen, vertical) =
            (self.tool, std::mem::take(&mut self.reader), self.reader_given, self.last_pen, self.vertical_text_box);
        // The text editor's renderer holds the faces: it stays, and what it drew of the drawing goes.
        let mut text_canvas = std::mem::take(&mut self.text_canvas);
        text_canvas.forget();
        *self = EditState::default();
        (self.tool, self.reader, self.reader_given, self.last_pen, self.text_canvas) = (tool, reader, given, pen, text_canvas);
        self.vertical_text_box = vertical;
    }

    /// Gives the drag's snap another reader of pages (a test's).
    pub(crate) fn set_reader(&mut self, reader: crate::snap_reader::SnapReader) {
        self.reader = reader;
        self.reader_given = true;
    }

    /// Whether the caller gave the drag's snap its reader of pages.
    pub(crate) fn reader_given(&self) -> bool {
        self.reader_given
    }

    /// The selected shapes' `ID`s.
    pub fn selection(&self) -> &[u32] {
        &self.selection
    }

    /// The page the selected shapes are on (what the shape operations are asked about). `None` before anything was selected.
    pub(crate) fn selection_page(&self) -> Option<u32> {
        self.selection_page
    }

    /// The scene last made of a page, if one has been.
    pub(crate) fn scene(&self) -> Option<&Scene> {
        self.scene.as_ref()
    }

    /// Where the right click that opened the context menu was, in inches of the page.
    pub(crate) fn context_at(&self) -> Option<(f64, f64)> {
        self.context
    }

    /// The shape under the right click that opened the context menu, if one was (the menu's Show ShapeSheet opens its sheet, or the page's when none was): what a click there
    /// selects, or the shape selected under it, a member a second click selected included. Its own items head the menu (`shape_actions.rs`).
    pub(crate) fn context_hit(&self) -> Option<u32> {
        self.context_hit
    }

    /// What a delete or a cut of the shapes `named` of page `page` leaves selected, from its `answer`: the shapes it removed ([`removed_by`]) leave the selection, and when that
    /// empties it, the shapes the answer says to select after are selected ([`selected_by`]). A selection the person changed while a cut waited for the system clipboard, which
    /// holds nothing removed, is left as it is.
    pub(crate) fn after_removal(&mut self, page: u32, answer: &Value, named: &[u32]) {
        let gone = removed_by(answer, named);
        let dropped = self.selection_page == Some(page) && self.selection.iter().any(|id| gone.contains(id));
        self.drop_from_selection(page, &gone);
        if dropped
            && self.selection.is_empty()
            && let Some(then) = selected_by(answer)
        {
            self.selection = then;
        }
    }

    /// Takes the shapes `gone` of page `page`, which are no longer there, out of the selection.
    fn drop_from_selection(&mut self, page: u32, gone: &std::collections::HashSet<u32>) {
        if self.selection_page != Some(page) || !self.selection.iter().any(|id| gone.contains(id)) {
            return;
        }
        self.selection.retain(|id| !gone.contains(id));
        if self.selection.is_empty() {
            self.clear_selection_after_cut();
        }
    }

    /// Whether anything is selected: a shape, or a guide.
    pub(crate) fn anything_selected(&self) -> bool {
        !self.selection.is_empty() || !self.guides.is_empty()
    }

    /// Forgets the selection and the drag: the shapes were cut.
    pub(crate) fn clear_selection_after_cut(&mut self) {
        self.selection.clear();
        self.gesture = None;
        self.after = None;
    }

    /// Whether a text box is open over a shape.
    pub fn editing_text(&self) -> bool {
        self.text.is_some()
    }

    /// Whether a drag is in progress.
    pub fn dragging(&self) -> bool {
        self.gesture.as_ref().is_some_and(|g| g.active) || self.tile.is_some() || self.ruler.is_some()
    }

    /// The guide selected, when exactly one is.
    pub fn guide(&self) -> Option<u32> {
        match self.guides.as_slice() {
            [only] => Some(*only),
            _ => None,
        }
    }

    /// The guides selected, in the order they were taken.
    pub fn guides(&self) -> &[u32] {
        &self.guides
    }

    /// Lets go of a gesture, a tile or a guide being dragged: the drawing area is not drawn any more (Presentation Mode).
    pub(crate) fn forget_drags(&mut self) {
        self.gesture = None;
        self.tile = None;
        self.forget_ruler_drag();
    }

    /// Drops a guide being dragged out of a ruler: the rulers are hidden.
    pub(crate) fn forget_ruler_drag(&mut self) {
        self.ruler = None;
        self.ruler_pointer = None;
    }

    /// The `snap` the last drag's command answered with (`null` when it was sent without), if a drag has sent one.
    pub fn last_snap(&self) -> Option<&Value> {
        self.last_snap.as_ref()
    }
}

/// Where the drag in progress would land, for `ui.inspect` and the tests: what the preview shows and the release sends.
#[derive(Clone, Debug, PartialEq)]
pub struct DragPreview {
    /// A move: how far the pointer takes the shapes, in paper inches: the distance the release sends (`shape.move` holds each shape by its own move locks, and says why).
    pub delta: Option<(f64, f64)>,
    /// A move: the shapes a move lock holds, each with how far it goes (paper inches), in the order of their `ID`s: where its ghost is. A shape no lock holds goes `delta`.
    pub locked: Vec<(u32, (f64, f64))>,
    /// A resize: where the shape's box goes (lower left, then width and height, paper inches).
    pub sized: Option<diacraft_engine::snap::BoxAt>,
    /// A turn by the rotation handle: the angle the shape comes to, in degrees from just over -180 up to 180.
    pub turned: Option<f64>,
    /// The Text tool's drag: the corner the press landed at and the corner the pointer's lands at, paper inches: the box `text.box` is sent when the edit ends.
    pub corners: Option<(P, P)>,
    /// A guide's drag, or one out of a ruler: where the guide goes, along its axis.
    pub guide_at: Option<f64>,
    /// A guide point's drag, or one out of the rulers' corner: where the point goes.
    pub guide_point: Option<P>,
    /// A guide's drag: the shapes held to it, which go with it.
    pub held: Vec<u32>,
    /// A join or a reshape: where the end dragged goes, and the shape and connection point it is glued to there, if one is.
    pub end: Option<(f64, f64)>,
    pub end_glued: Option<(u32, u32)>,
    /// A join or a reshape: the connector or line whose path the end would be glued to at `end`, a connection point added there, when it is let go on one with no
    /// connection point within reach.
    pub end_on: Option<u32>,
    /// A leg dragged by hand (`legs.rs`): the line it lands on, in paper inches (its height for a level leg, its place along x for an upright one).
    pub leg_to: Option<f64>,
    /// What the snap pulled the drag to, and what lies where it lands: the engine's marks, which the preview draws.
    pub marks: Vec<snapping::Mark>,
    /// Whether the release sends `snap`.
    pub snap: bool,
}

impl DiacraftApp {
    /// The selected shapes of the page on view.
    pub fn selection(&self) -> &[u32] {
        self.ui.edit.selection()
    }

    /// The guide selected on the page on view, when exactly one is.
    pub fn selected_guide_id(&self) -> Option<u32> {
        self.ui.edit.guide()
    }

    /// The guides selected on the page on view, in the order they were taken: none, one or several.
    pub fn selected_guide_ids(&self) -> &[u32] {
        self.ui.edit.guides()
    }

    /// The `snap` the last drag's command answered with: what the engine snapped it to, and in `held` the shapes it holds to guides.
    pub fn last_snap(&self) -> Option<&Value> {
        self.ui.edit.last_snap()
    }

    /// Whether the shapes selected are all in one list (the page's, or one group's members): what `shape.group` takes. Shapes the scene does not
    /// know are left to the command to refuse.
    pub(crate) fn selection_in_one_list(&self) -> bool {
        let Some(scene) = &self.ui.edit.scene else { return true };
        let mut parents = self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).map(|item| item.parent);
        let Some(first) = parents.next() else { return true };
        parents.all(|parent| parent == first)
    }

    /// The group and the shapes Add to Group is given for the selection ("select a shape and the group together", census wave A): with exactly
    /// one group among the shapes selected, that group; with several, the first group in selection order, which then takes every other shape selected, the other groups too,
    /// whether a loose shape was selected before it or not. Every other shape is beside the group, in its list. `None` for any other selection.
    pub(crate) fn selection_to_add(&self) -> Option<(u32, Vec<u32>)> {
        self.selection_to_add_or_why().ok()
    }

    /// [`Self::selection_to_add`], and the words that say why the row is grey when it is.
    pub(crate) fn selection_to_add_or_why(&self) -> std::result::Result<(u32, Vec<u32>), &'static str> {
        const ONE_GROUP: &str = "select one group and the shapes to add to it";
        let scene = self.ui.edit.scene.as_ref().ok_or(ONE_GROUP)?;
        let selected: Vec<&scene::Item> = self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).collect();
        let mut groups = selected.iter().filter(|item| item.kind == scene::Kind::Group);
        let group = match (groups.next(), groups.next()) {
            (Some(group), None) => *group,
            (None, _) => return Err(ONE_GROUP),
            // Several groups: the first group in selection order takes the rest, whether or not a loose shape was selected before it.
            (Some(group), Some(_)) => *group,
        };
        let others: Vec<u32> = selected.iter().filter(|item| item.id != group.id && item.parent == group.parent).map(|item| item.id).collect();
        if others.is_empty() || others.len() + 1 != selected.len() {
            return Err(ONE_GROUP);
        }
        Ok((group.id, others))
    }

    /// The shapes selected that are members of a group: what Remove from Group takes out.
    pub(crate) fn selected_members(&self) -> Vec<u32> {
        let Some(scene) = &self.ui.edit.scene else { return Vec::new() };
        self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).filter(|item| item.parent.is_some()).map(|item| item.id).collect()
    }

    /// Whether every shape selected is a connector, and one is: the shapes a connector's right-click menu is for (`ribbon/spec.rs`, `CONNECTOR_MENU`).
    pub(crate) fn selection_is_connectors(&self) -> bool {
        let Some(scene) = &self.ui.edit.scene else { return false };
        let selected = &self.ui.edit.selection;
        !selected.is_empty() && selected.iter().all(|id| scene.get(*id).is_some_and(|item| item.kind == scene::Kind::Connector))
    }

    /// What kinds of shape are selected: `(connectors, others)`, whether the selection holds a connector and whether it holds any other shape. The Change Shape gallery lists the masters
    /// that fit (a connector is changed only to a connector, and any other shape only to a master that is not one). With no scene to ask, both: the engine refuses what does not fit.
    pub(crate) fn selection_kinds(&self) -> (bool, bool) {
        let Some(scene) = &self.ui.edit.scene else { return (true, true) };
        let mut kinds = (false, false);
        for item in self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)) {
            if item.kind == scene::Kind::Connector {
                kinds.0 = true;
            } else {
                kinds.1 = true;
            }
        }
        if kinds == (false, false) { (true, true) } else { kinds }
    }

    /// Why `shape.group` does not take the shape `id` alone (Group and Convert to Group render greyed for a whole group): it
    /// is a group. `None` for any other shape, and with no scene to ask, which leaves the command to refuse. A guide is never among the shapes selected.
    pub(crate) fn group_alone_refusal(&self, id: u32) -> Option<&'static str> {
        let item = self.ui.edit.scene.as_ref()?.get(id)?;
        (item.kind == scene::Kind::Group).then_some("a group is not grouped by itself: select another shape with it")
    }

    /// Whether any shape selected is a group (what `shape.ungroup` takes apart). With no scene to ask it says yes and leaves the command to refuse.
    pub(crate) fn selection_has_group(&self) -> bool {
        let Some(scene) = &self.ui.edit.scene else { return true };
        self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).any(|item| item.kind == scene::Kind::Group)
    }

    /// The corners, in inches on the page, of the shape `id` on the page the scene holds: for what shows a shape (Find Next brings the match into view).
    pub(crate) fn scene_corners(&self, id: u32) -> Option<[geom::P; 4]> {
        self.ui.edit.scene.as_ref()?.get(id).map(|item| item.corners)
    }

    /// Selects `ids` on the page on view; an `ID` the page does not have is ignored.
    pub fn select(&mut self, ids: &[u32]) {
        let Some(page) = self.current_page() else { return };
        self.ensure_scene(page);
        let known: Vec<u32> = match &self.ui.edit.scene {
            Some(scene) => ids.iter().copied().filter(|id| scene.get(*id).is_some()).collect(),
            None => Vec::new(),
        };
        self.set_selection(page, dedup(known));
    }

    fn set_selection(&mut self, page: u32, ids: Vec<u32>) {
        self.ui.edit.selection = ids;
        self.ui.edit.selection_page = Some(page);
        self.ui.edit.guides.clear();
    }

    /// Where the drag in progress would land if the button came up now: the move, the resize or the guide the preview shows (`None` when no such drag
    /// is on).
    pub fn drag_preview(&self) -> Option<DragPreview> {
        let edit = &self.ui.edit;
        let none = DragPreview {
            delta: None,
            locked: Vec::new(),
            sized: None,
            turned: None,
            corners: None,
            guide_at: None,
            guide_point: None,
            held: Vec::new(),
            end: None,
            end_glued: None,
            end_on: None,
            leg_to: None,
            marks: Vec::new(),
            snap: false,
        };
        match edit.ruler {
            Some(guides::RulerDrag::Line { at, .. }) => return Some(DragPreview { guide_at: at, ..none }),
            Some(guides::RulerDrag::Point { at }) => return Some(DragPreview { guide_point: at, ..none }),
            None => {}
        }
        let g = edit.gesture.as_ref().filter(|g| g.active && g.landing.worked_out())?;
        let l = &g.landing;
        let delta = matches!(g.mode, gesture::Mode::Move { .. }).then_some(l.delta);
        let held = match &g.mode {
            gesture::Mode::Guide { held, .. } | gesture::Mode::GuidePoint { held, .. } => held.clone(),
            _ => Vec::new(),
        };
        let (end, end_glued, end_on) = match l.end {
            Some(gesture::Target::Free(p)) => (Some(p), None, None),
            Some(gesture::Target::Point { id, index, at }) => (Some(at), Some((id, index)), None),
            // A place on a connector or a line: the end is drawn where it would be glued, with no connection point of its own yet.
            Some(gesture::Target::Along { id, at }) => (Some(at), None, Some(id)),
            _ => (None, None, None),
        };
        Some(DragPreview {
            delta,
            locked: g.locked_moves(l.delta),
            sized: l.sized,
            turned: l.turn.map(|t| t.to),
            corners: l.corners,
            guide_at: l.guide_at,
            guide_point: l.guide_point,
            held,
            end,
            end_glued,
            end_on,
            leg_to: l.leg.map(|leg| leg.to),
            marks: l.marks.clone(),
            snap: l.snap,
        })
    }

    /// What the status bar says of the one selected shape: its width, height and angle, or of a 1-D shape its length and
    /// angle, the size it is being dragged to while a handle is. `None` with nothing selected, or several shapes.
    pub fn selection_summary(&self) -> Option<String> {
        if let Some(words) = self.guide_summary() {
            return Some(words);
        }
        // Shapes and guides selected together say no size.
        if !self.ui.edit.guides.is_empty() {
            return None;
        }
        let item = self.single()?;
        let moving = self.ui.edit.gesture.as_ref().filter(|g| g.active);
        let (lo, hi) = match moving {
            Some(g) => match &g.mode {
                gesture::Mode::Resize { handle, basis, .. } => {
                    // The size along the shape's own axes, and the frame starts at (0, 0), so the size is the corner to corner distance.
                    let (lo, hi) = g.new_frame(*handle, *basis);
                    ((0.0, 0.0), (hi.0 - lo.0, hi.1 - lo.1))
                }
                _ => item.frame,
            },
            None => item.frame,
        };
        // While the rotation handle is dragged the status bar shows the angle the shape would be turned to.
        let angle = match moving.map(|g| &g.mode) {
            Some(gesture::Mode::Rotate { pin, grab, start, .. }) => {
                let cx = self.cx_of(self.ui.page?)?;
                moving.map_or(item.degrees, |g| g.turn_to(&cx, *pin, *grab, *start))
            }
            _ => item.degrees,
        };
        let degrees = if angle.abs() < 0.05 { 0.0 } else { angle.rem_euclid(360.0) };
        let angle = angle_text(degrees);
        if let Some(length) = self.selected_length() {
            return Some(format!("Length: {length}   Angle: {angle}"));
        }
        let (width, height) = (self.size_words(hi.0 - lo.0), self.size_words(hi.1 - lo.1));
        Some(format!("Width: {width}   Height: {height}   Angle: {angle}"))
    }

    /// The distance between the ends of the one selected shape, as the status bar writes it, when that shape is one-dimensional.
    pub(crate) fn selected_length(&self) -> Option<String> {
        let (begin, end) = self.single()?.ends?;
        Some(self.size_words((end.0 - begin.0).hypot(end.1 - begin.1)))
    }

    /// A length of `paper` inches on the page shown, as the status bar writes it: in the page's measurement units, feet and
    /// inches in decimal feet as the snap labels count them, at the drawing's scale as Size & Position counts them, with up to three
    /// decimals and no trailing zeros, inches written "in".
    fn size_words(&self, paper: f64) -> String {
        let settings = self.ui.page.and_then(|page| self.page_settings_now(page)).unwrap_or_default();
        let unit = match settings.ruler_unit {
            Unit::FeetInches => Unit::Foot,
            unit => unit,
        };
        let name = match unit {
            Unit::Inch | Unit::InchFine => "in".to_owned(),
            _ => diacraft_engine::lengths::short_name(unit),
        };
        let value = three_decimal(unit.from_internal(paper / settings.drawing_scale));
        if name.is_empty() { value } else { format!("{value} {name}") }
    }

    /// Whether a drag with the pointer is on (a move, a resize, a join, a rubber band, or a tile from the Shapes window).
    pub fn edit_dragging(&self) -> bool {
        self.ui.edit.dragging()
    }

    /// The screen point of the begin or the end of connector `id` as the last frame drew the page: where a handle is to be taken hold of.
    pub fn connector_end_point(&self, id: u32, end: bool) -> Option<Pos2> {
        let cx = self.cx_of(self.ui.page?)?;
        let (begin, last) = self.ui.edit.scene.as_ref()?.get(id)?.ends?;
        Some(cx.screen_at(if end { last } else { begin }))
    }

    /// The tool in use.
    pub fn tool(&self) -> Tool {
        self.ui.edit.tool
    }

    /// Changes the tool. A drag in progress is dropped.
    pub fn set_tool(&mut self, tool: Tool) {
        // A tool is a mode, and so is the Format Painter: choosing a tool puts the painter down (`painter.rs`).
        self.ui.edit.painter = None;
        if self.ui.edit.tool != tool {
            self.ui.edit.tool = tool;
            self.ui.edit.gesture = None;
        }
        if let Tool::Draw(pen) = tool {
            self.ui.edit.last_pen = Some(pen);
        }
    }

    /// Whether the control `command` is the tool in use (so its button is drawn pressed).
    pub(crate) fn is_current_tool(&self, command: Option<&str>) -> bool {
        match command {
            Some("tool.pointer") => self.ui.edit.tool == Tool::Pointer,
            Some("tool.connector") => self.ui.edit.tool == Tool::Connector,
            Some("tool.text") => self.ui.edit.tool == Tool::Text,
            Some("tool.vertical_text") => self.ui.edit.tool == Tool::VerticalText,
            Some("tool.text_block") => self.ui.edit.tool == Tool::TextBlock,
            Some("tool.area_select") => self.ui.edit.tool == Tool::AreaSelect,
            Some("tool.lasso_select") => self.ui.edit.tool == Tool::Lasso,
            Some("format.painter") => self.ui.edit.painter.is_some(),
            Some(id) => tool_of_command(id).is_some_and(|pen| self.ui.edit.tool == Tool::Draw(pen)),
            None => false,
        }
    }

    /// Forgets the selection, the gesture and the text box: a new drawing, a file, or another page.
    pub(crate) fn edit_reset(&mut self) {
        self.ui.edit.reset();
    }

    /// Makes the scene of `page` at the session's revision if the one held is older, and drops from the selection what is no longer there.
    /// → whether the page has a scene.
    pub(crate) fn ensure_scene(&mut self, page: u32) -> bool {
        let revision = self.session.revision();
        let fresh = self.ui.edit.scene.as_ref().is_some_and(|s| s.page == page && s.revision == revision);
        if !fresh {
            // The scene held is the last one built of the drawing: the shapes the change did not write are copied from it, and not read again.
            let before = self.ui.edit.scene.take();
            self.ui.edit.scene = self.session.document().and_then(|doc| Scene::build_after(before.as_ref(), doc, page, revision));
            self.prune_selection(page);
        }
        self.ui.edit.scene.is_some()
    }

    /// What an Undo says was selected for the step it took back (`selected` and `page`: a Delete or a Cut). The window shows that page and selects those shapes in place
    /// of any selection made since, then prunes the selection as ever. An answer with no `selected` changes nothing.
    pub(crate) fn select_after_undo(&mut self, answer: &Value) {
        if !answer.get("selected").is_some_and(Value::is_array) {
            return;
        }
        let Some(page) = answer.get("page").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()) else { return };
        if self.session.document().is_none_or(|doc| doc.page(page).is_none()) {
            return;
        }
        self.ui.page = Some(page);
        self.ui.edit.gesture = None;
        self.ui.edit.after = None;
        self.set_selection(page, listed(answer, "selected"));
        self.ensure_scene(page);
    }

    fn prune_selection(&mut self, page: u32) {
        if self.ui.edit.selection_page != Some(page) {
            self.ui.edit.selection.clear();
            self.ui.edit.selection_page = Some(page);
            self.ui.edit.text = None;
        }
        if let Some(scene) = &self.ui.edit.scene {
            // A shape whose layer was locked or hidden after it was picked is no longer selected.
            self.ui.edit.selection.retain(|id| scene.get(*id).is_some() && scene.selectable(*id));
            if self
                .ui
                .edit
                .text
                .as_ref()
                .is_some_and(|t| t.new.is_none() && scene.get(t.id).is_none() && !t.is_unread_member_still_there(self.session.document()))
            {
                self.ui.edit.text = None;
            }
        }
    }

    /// The selected item when exactly one shape is selected.
    fn single(&self) -> Option<&Item> {
        match self.ui.edit.selection.as_slice() {
            [only] => self.ui.edit.scene.as_ref()?.get(*only),
            _ => None,
        }
    }

    /// Runs a command on behalf of the pointer or keyboard, and tells the person if it fails. → its answer.
    fn run_edit(&mut self, id: &str, params: &Value) -> Option<Value> {
        match self.execute(id, params) {
            Ok(value) => Some(value),
            Err(e) => {
                self.set_notice(&e.to_string());
                None
            }
        }
    }

    /// Whether the outlines of what an edit made are still painted, until the picture of the new revision is on the screen (for a test).
    pub fn shows_edit_outline(&self) -> bool {
        self.ui.edit.after.is_some()
    }

    /// Remembers where `ids` now are, so their outlines stay painted until the picture of the new revision is on the screen.
    pub(crate) fn keep_preview(&mut self, page: u32, ids: &[u32]) {
        self.ensure_scene(page);
        let revision = self.session.revision();
        let paths: Vec<Vec<P>> = match &self.ui.edit.scene {
            Some(scene) => paint::preview_items(scene, ids).into_iter().flat_map(paint::preview_paths).collect(),
            None => Vec::new(),
        };
        self.ui.edit.after = (!paths.is_empty()).then(|| After { page, revision, paths, since: self.clock.now() });
    }

    /// Drops the preview of an edit once the picture shows it (or has been late long enough).
    fn settle_preview(&mut self, ctx: &egui::Context, page: u32) {
        let Some(after) = &self.ui.edit.after else { return };
        let shown = self.ui.pictures.image(page).is_some_and(|image| image.revision >= after.revision);
        let stale = self.clock.now().saturating_sub(after.since) > PREVIEW_PATIENCE || after.page != page || after.revision > self.session.revision();
        if shown || stale {
            self.ui.edit.after = None;
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
    }

    /// The drawing area's input and the text box, for one frame. Runs after the view is settled for the frame.
    pub(crate) fn edit_canvas(&mut self, ui: &Ui, response: &egui::Response, cx: &Cx) {
        let ctx = ui.ctx().clone();
        // The comments of the drawing, read once for each revision (`comments_ui.rs`): the markers are painted from them.
        self.comments_listing();
        // A question is on the screen, or a file is being read: the pointer is the card's, not the drawing's (L6 and L7 of the M3 review). A
        // drag that was on when the card came up is dropped, and not finished at the card's button.
        if self.is_modal_open() {
            self.ui.edit.gesture = None;
            self.ui.edit.tile = None;
            self.ui.edit.ruler = None;
            return;
        }
        // What the reader of the page has made ready since the last frame is taken before the drag is landed.
        self.poll_snap_reads(&ctx);
        let (pointer, pressed, down, released, mods) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.button_pressed(egui::PointerButton::Primary),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                held_keys(i),
            )
        });
        let over = pointer.filter(|p| response.hovered() && cx.area.contains(*p));
        self.ui.edit.hover = over.map(|p| cx.page_at(p));
        // Where the last press on the drawing area was: where the keyboard's menu opens with nothing selected (`keyboard_menu.rs`).
        if pressed && let Some(at) = over {
            self.ui.edit.last_press = Some(cx.page_at(at));
        }
        let wants_scene = pressed && over.is_some()
            || self.ui.edit.gesture.is_some()
            || !self.ui.edit.selection.is_empty()
            || (matches!(self.ui.edit.tool, Tool::Connector | Tool::Text | Tool::VerticalText | Tool::TextBlock | Tool::Draw(_)) && over.is_some())
            || self.ui.edit.after.is_some()
            // View > Connection Points marks the points of the shapes in view, which the scene holds.
            || self.ui.show_connection_points
            // AutoConnect's arrows are on the shape the pointer rests on, which the scene finds.
            || (over.is_some() || self.ui.edit.tile.is_some()) && self.autoconnect_live();
        if wants_scene {
            self.ensure_scene(cx.page);
        }
        self.prune_guide(cx.page);
        self.settle_preview(&ctx, cx.page);
        self.refresh_block(cx.page);
        // The handles on the legs of the connector selected (`legs.rs`).
        self.legs_update(cx);
        // The yellow handle at the end of the leader of the callout selected (`callout.rs`).
        self.tip_update(cx);
        // The control handles of the shape selected (`controls.rs`).
        self.controls_update(cx);
        // The vertices and control points the Pencil shows on the shape selected (`points.rs`).
        self.points_update(cx);
        self.points_accessibility(ui, cx);
        if let Some(unread) = self.ui.edit.scene.as_ref().map(|s| s.unread).filter(|n| *n > 0)
            && !self.ui.edit.told_unread
        {
            self.ui.edit.told_unread = true;
            self.set_notice(&format!(
                "This page has more shapes than the mouse can select yet; {unread} are left out. The commands still reach them."
            ));
        }
        // A right click on the page: the shape under it is selected if it is not, and the point is kept for Paste in the context menu. The shape is what a click would
        // select, and a shape selected under the pointer keeps the selection: a member a second click selected, or the group selected (`gesture.rs`).
        if response.secondary_clicked()
            && let Some(at) = ui.input(|i| i.pointer.latest_pos()).filter(|p| cx.area.contains(*p))
        {
            let p = cx.page_at(at);
            self.ui.edit.context = Some(p);
            self.ui.edit.context_hit = None;
            if self.ui.edit.text.is_none() && self.ensure_scene(cx.page) {
                let hit = self.context_pick(p, cx.reach(HIT_REACH));
                self.ui.edit.context_hit = hit;
                if let Some(id) = hit.filter(|id| !self.ui.edit.selection.contains(id)) {
                    self.set_selection(cx.page, vec![id]);
                }
            }
        }
        // The arrows of the shape the pointer rests on, and the flyout of masters (`autoconnect.rs`).
        self.auto_update(ui, cx, pointer, over);
        if self.ui.edit.text.is_some() {
            self.text_box_input(&ctx, cx, pressed, over);
        }
        // The places the pointer went through this frame, for a stroke (`draw.rs`).
        self.ui.edit.trail = if matches!(self.ui.edit.tool, Tool::Draw(_) | Tool::Lasso) {
            ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::PointerMoved(at) = e { Some(*at) } else { None }).collect())
        } else {
            Vec::new()
        };
        if self.ui.edit.text.is_none() {
            self.canvas_pointer(&ctx, response, cx, &Pointer { latest: pointer, over, pressed, down, released, mods });
            // An editor this frame's pointer opened (a double click, the Text tool) is drawn in the same frame, with its selection.
            if self.ui.edit.text.is_some() {
                self.text_box_input(&ctx, cx, false, over);
            }
        }
        self.canvas_cursor(&ctx, cx, over);
        // Hovering a control handle shows what it does: its row's tip. Where there is none, a shape that has a ScreenTip shows it (`insert_screen_tip.rs`). Both are the
        // drawing's tip of Show other ScreenTips, and one tip is up at a time.
        let mut tip = over.and_then(|at| self.control_tip(cx, cx.page_at(at)).or_else(|| self.points_tip(cx, cx.page_at(at))));
        // A press on the drawing begins a gesture, and no tip comes up while it lasts. The press itself reaches the tip, which it shuts as a press does a ribbon control's.
        if tip.is_none()
            && (self.ui.edit.gesture.is_none() || pressed)
            && let Some(at) = over
        {
            tip = self.shape_screen_tip(&ctx, cx, at);
        }
        if let Some(tip) = tip {
            response.clone().drawing_tip(tip);
        }
    }

    fn canvas_pointer(&mut self, ctx: &egui::Context, response: &egui::Response, cx: &Cx, pointer: &Pointer) {
        // A press on a comment's marker opens the comment (`comments_ui.rs`): the shape under it is not picked, and no gesture begins.
        if pointer.pressed
            && self.ui.edit.tool == Tool::Pointer
            && let Some(at) = pointer.over
            && let Some(id) = self.comment_marker_at(cx, at)
        {
            let _ = self.execute("window.showComment", &serde_json::json!({ "comment": id }));
            return;
        }
        if pointer.pressed
            && let Some(at) = pointer.over
        {
            self.begin_gesture(cx, at, pointer.mods);
        }
        if let Some(at) = pointer.latest
            && self.ui.edit.gesture.is_some()
        {
            self.update_gesture(cx, at, pointer.mods);
            if pointer.released || !pointer.down {
                // The second click of a double click does not go in to the member under it: the double click is on the group (`edit_text_at`).
                if response.double_clicked() && self.ui.edit.tool == Tool::Pointer {
                    self.keep_group_for_double_click();
                }
                self.finish_gesture(ctx, cx, at, pointer.mods);
            } else {
                ctx.request_repaint();
            }
        }
        if response.double_clicked() && self.ui.edit.tool == Tool::Pointer {
            self.edit_text_at(cx, pointer.over);
        }
    }

    fn canvas_cursor(&self, ctx: &egui::Context, cx: &Cx, over: Option<Pos2>) {
        use egui::CursorIcon;
        let Some(at) = over else { return };
        if self.ui.edit.text.is_some() {
            return;
        }
        // The Format Painter has no cursor of its own in egui: the one that says "a copy goes here".
        if self.ui.edit.painter.is_some() {
            ctx.set_cursor_icon(CursorIcon::Copy);
            return;
        }
        // The Pencil over a mark of the shape selected (`points.rs`): a hand over one it takes hold of, a stop sign over one the engine will not edit.
        if matches!(self.ui.edit.tool, Tool::Draw(_))
            && self.ui.edit.gesture.is_none()
            && let Some(cursor) = self.points_cursor(cx, cx.page_at(at))
        {
            ctx.set_cursor_icon(cursor);
            return;
        }
        if self.ui.edit.tool == Tool::Connector || matches!(self.ui.edit.tool, Tool::Draw(_) | Tool::AreaSelect | Tool::Lasso) {
            ctx.set_cursor_icon(CursorIcon::Crosshair);
            return;
        }
        if matches!(self.ui.edit.tool, Tool::Text | Tool::VerticalText) && self.ui.edit.gesture.is_none() {
            ctx.set_cursor_icon(CursorIcon::Text);
            return;
        }
        // The net's crosshair is the pointer from the press, not from the drag threshold.
        if let Some(gesture) = &self.ui.edit.gesture
            && (gesture.active || matches!(gesture.mode, gesture::Mode::Marquee { .. }))
        {
            ctx.set_cursor_icon(gesture.cursor());
            return;
        }
        let p = cx.page_at(at);
        if self.ui.edit.tool == Tool::TextBlock {
            ctx.set_cursor_icon(self.block_cursor(cx, p));
            return;
        }
        // An AutoConnect arrow that shows is pressed.
        if self.ui.edit.tool == Tool::Pointer
            && let Some(cursor) = self.auto_cursor(cx, at)
        {
            ctx.set_cursor_icon(cursor);
            return;
        }
        if let Some(cursor) = self.handle_cursor(cx, p) {
            ctx.set_cursor_icon(cursor);
        } else if self.ui.edit.scene.as_ref().is_some_and(|s| s.hit(p, cx.reach(HIT_REACH)).is_some()) {
            ctx.set_cursor_icon(CursorIcon::Move);
        } else if let Some(cursor) = self.guide_cursor(cx, p) {
            ctx.set_cursor_icon(cursor);
        }
    }

    /// The distance between two lines of the grid as the view draws it, on each axis, in paper inches: the step of the places a click on a tile tries. The
    /// grid is the snap's (the drawing's units and scale, and the display's scaling); an axis with no line steps by an eighth of an inch.
    fn grid_pitch(&mut self, cx: &Cx) -> (f64, f64) {
        let [x, y] = self.grid_marks(cx.page, cx.view.scale());
        let pitch = |m: Option<diacraft_engine::snap::Marks>| m.map_or(0.125, |m| m.pitch);
        (pitch(x), pitch(y))
    }

    /// What the status bar says of the one guide selected: which way it runs and where it is, or where a guide point is, as the ruler reads it. With several selected it
    /// says nothing of them: no number of selected items is shown.
    fn guide_summary(&self) -> Option<String> {
        let page = self.ui.page?;
        let id = self.ui.edit.guide()?;
        if !self.ui.edit.selection.is_empty() {
            return None;
        }
        let cx = self.cx_of(page)?;
        if let Some(point) = self.selected_point(page) {
            return guides::point_words(&cx, point.at).map(|words| format!("Guide point at {words}"));
        }
        let key = (self.ui.generation, self.session.revision(), page);
        let line = self.ui.edit.snap_page.as_ref().filter(|c| c.key() == key)?.page.guides.iter().find(|g| g.id == id).copied()?;
        let s = &cx.settings;
        let (origin, which) =
            if line.axis == diacraft_engine::snap::Axis::X { (s.ruler_origin.0, "Vertical") } else { (s.ruler_origin.1, "Horizontal") };
        let unit = diacraft_engine::lengths::ruler_unit(s.ruler_unit);
        let value = (line.at / s.drawing_scale - origin) / diacraft_engine::lengths::inches_per_unit(unit);
        value
            .is_finite()
            .then(|| format!("{which} guide at {} {}", crate::canvas::grid::ruler_label(value), diacraft_engine::lengths::short_name(unit)))
    }
}

/// The keys held: the ones egui was told of, and the ones the press itself carries (a press given by the control channel has them on the
/// event and sends no separate word of them).
pub(crate) fn held_keys(i: &egui::InputState) -> egui::Modifiers {
    let on_press = i.events.iter().rev().find_map(|e| match e {
        egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: true, modifiers, .. } => Some(*modifiers),
        _ => None,
    });
    on_press.map_or(i.modifiers, |m| m | i.modifiers)
}

/// The words that say how many shapes and guides are selected together: "1 shape and 3 guides are selected".
pub(crate) fn mixed_words(shapes: usize, guides: usize) -> String {
    let shape = if shapes == 1 { "shape" } else { "shapes" };
    let guide = if guides == 1 { "guide" } else { "guides" };
    format!("{shapes} {shape} and {guides} {guide} are selected")
}

/// The ids once each, in order.
fn dedup(ids: Vec<u32>) -> Vec<u32> {
    let mut seen = Vec::with_capacity(ids.len());
    for id in ids {
        if !seen.contains(&id) {
            seen.push(id);
        }
    }
    seen
}

/// A length as the status bar shows it: up to three decimal places, rounded half away from zero, with
/// the trailing zeros dropped. The pane rounds its numbers to four places, so the value is taken from that rounding before the three
/// places (0.875 in is 22.225 mm, which reads as 22.225 mm and not as 22.224 from the binary value below it).
fn three_decimal(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_owned();
    }
    let ten_thousandths = (value * 10_000.0).round();
    let negative = ten_thousandths < 0.0;
    let magnitude = ten_thousandths.abs();
    // A number too big for `i64` is shown as its largest rather than wrapping (a hostile file's coordinate).
    let scaled = if magnitude >= 9.0e15 { i64::MAX - 5 } else { magnitude as i64 };
    let thousandths = scaled.saturating_add(5) / 10;
    let mut fraction = String::new();
    let rest = thousandths % 1000;
    if rest != 0 {
        fraction = format!(".{rest:03}");
        while fraction.ends_with('0') {
            fraction.pop();
        }
    }
    let text = format!("{}{fraction}", thousandths / 1000);
    if negative && thousandths > 0 { format!("-{text}") } else { text }
}

/// An angle as the status bar shows it: up to two decimal places, rounded half away from zero, with the trailing zeros dropped, and "deg".
fn angle_text(degrees: f64) -> String {
    if !degrees.is_finite() {
        return format!("{degrees:.0} deg");
    }
    let hundredths = (degrees * 100.0).round();
    if !hundredths.is_finite() {
        return format!("{degrees:.0} deg");
    }
    let negative = hundredths < 0.0;
    let magnitude = hundredths.abs();
    let scaled = if magnitude >= 9.0e16 { i64::MAX - 5 } else { magnitude as i64 };
    let mut fraction = String::new();
    let rest = scaled % 100;
    if rest != 0 {
        fraction = format!(".{rest:02}");
        while fraction.ends_with('0') {
            fraction.pop();
        }
    }
    let text = format!("{}{fraction}", scaled / 100);
    if negative && scaled > 0 { format!("-{text} deg") } else { format!("{text} deg") }
}

/// A JSON number for a length in inches, rounded to a millionth of an inch: arithmetic noise does not reach the document.
pub(crate) fn inch(v: f64) -> Value {
    json!((v * 1.0e6).round() / 1.0e6)
}

/// The shape `ID`s the answer of a command lists under `key`; empty when it lists none.
fn listed(answer: &Value, key: &str) -> Vec<u32> {
    answer
        .get(key)
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok())).collect())
        .unwrap_or_default()
}

/// The shapes among `named` that a delete or a cut removed: every one its answer does not list under `locked`, the shapes its locks kept. A delete or a cut that
/// removed nothing therefore drops nothing from the selection (a locked shape selected on its own stays selected, and after a container goes and its
/// locked member stays nothing is selected, the member not being named).
fn removed_by(answer: &Value, named: &[u32]) -> std::collections::HashSet<u32> {
    let kept: std::collections::HashSet<u32> = listed(answer, "locked").into_iter().collect();
    named.iter().copied().filter(|id| !kept.contains(id)).collect()
}

/// The shapes the answer of a delete or a cut says to select after, under `selected`: the one locked list item that stayed when a container round a classifier list went
/// (census (a)). `None` when the answer names none.
fn selected_by(answer: &Value) -> Option<Vec<u32>> {
    Some(listed(answer, "selected")).filter(|ids| !ids.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_sent_to_the_engine_are_rounded_to_a_millionth_of_an_inch() {
        assert_eq!(inch(0.1 + 0.2), json!(0.3));
        assert_eq!(inch(1.0 / 3.0), json!(0.333333));
    }

    /// A delete or a cut leaves selected what its answer says: what went leaves the selection, and the shape the answer names under `selected` is selected only when that empties
    /// the selection. A selection made while a cut waited for the system clipboard is kept.
    #[test]
    fn after_a_removal_the_shapes_named_to_select_are_selected_only_in_place_of_what_went() {
        let answer = json!({"locked": [6], "selected": [6]});
        let state = |page: u32, ids: &[u32]| EditState { selection: ids.to_vec(), selection_page: Some(page), ..EditState::default() };
        let mut was_the_container = state(1, &[9]);
        was_the_container.after_removal(1, &answer, &[9]);
        assert_eq!(was_the_container.selection, [6]);

        let mut changed_since = state(1, &[20]);
        changed_since.after_removal(1, &answer, &[9]);
        assert_eq!(changed_since.selection, [20]);

        let mut cleared_since = state(1, &[]);
        cleared_since.after_removal(1, &answer, &[9]);
        assert!(cleared_since.selection.is_empty());

        let mut another_page = state(2, &[9]);
        another_page.after_removal(1, &answer, &[9]);
        assert_eq!(another_page.selection, [9]);

        let mut no_name = state(1, &[9]);
        no_name.after_removal(1, &json!({"locked": [6]}), &[9]);
        assert!(no_name.selection.is_empty());
    }

    #[test]
    fn dedup_keeps_the_first_of_each() {
        assert_eq!(dedup(vec![3, 1, 3, 2, 1]), vec![3, 1, 2]);
    }

    #[test]
    fn a_length_has_three_places_and_no_trailing_zeros() {
        assert_eq!(three_decimal(0.0), "0");
        assert_eq!(three_decimal(-0.0), "0");
        assert_eq!(three_decimal(-0.0004), "0");
        assert_eq!(three_decimal(1.625), "1.625");
        assert_eq!(three_decimal(-1.625), "-1.625");
        assert_eq!(three_decimal(1.5), "1.5");
        assert_eq!(three_decimal(1.0), "1");
        assert_eq!(three_decimal(2.0005), "2.001");
        assert_eq!(three_decimal(-2.0005), "-2.001");
        // A huge value never wraps or panics, and neither do the non-finite ones.
        assert!(!three_decimal(1e300).is_empty());
        assert_eq!(three_decimal(f64::NAN), "0");
        assert_eq!(three_decimal(f64::INFINITY), "0");
        assert_eq!(three_decimal(f64::NEG_INFINITY), "0");
    }

    #[test]
    fn an_angle_has_two_places_no_trailing_zeros_and_deg() {
        assert_eq!(angle_text(26.565051), "26.57 deg");
        assert_eq!(angle_text(0.0), "0 deg");
        assert_eq!(angle_text(90.0), "90 deg");
        assert_eq!(angle_text(12.5), "12.5 deg");
        assert_eq!(angle_text(-45.0), "-45 deg");
        assert_eq!(angle_text(0.004), "0 deg");
        assert_eq!(angle_text(f64::NAN), "NaN deg");
        assert_eq!(angle_text(f64::INFINITY), "inf deg");
    }
}
