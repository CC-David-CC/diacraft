//! Edit Points in the window: the Pencil tool on one selected shape shows its vertices and the middle of each
//! segment, and reshapes the shape by them. The window is thin: it reads the list the engine gives (`diacraft_engine::draw::pen::vertices::list`: the vertices and control points on the
//! page, turned and flipped with the shape, and whether each may be edited) and sends the commands `shape.vertex_move`, `shape.vertex_add`, `shape.vertex_delete`, `shape.segment_bend` and
//! `shape.arc_eccentricity`, one undo step each. The words of every refusal are the engine's, and show in the status bar.
//!
//! **What shows.** With the Pencil on and exactly one shape selected: a **square** at each vertex and a **round mark** at the middle of each segment, as the engine lists them. A vertex the
//! engine will not edit (a lock, a `GUARD`, a bound cell) is drawn grey and takes no press, and hovering it says why. The vertex selected is filled. The two ends of an open path keep their
//! own marks (`draw.rs`): a press on the **end** vertex goes on drawing from it until the census says otherwise.
//!
//! **What a press does.** On a vertex: it is selected, and a drag moves it (`shape.vertex_move` on the release, snapped as a place is: grid, guides and the vertices of the shapes, this one's
//! own other vertices too). On a round mark: a drag bends the segment (`shape.segment_bend`); with Ctrl held on the mark of an elliptical arc it shows the arc's two **eccentricity
//! handles**, and a drag of one turns the axis or changes the ratio (`shape.arc_eccentricity`). **Ctrl+click on the outline** adds a vertex there (`shape.vertex_add`). A drag that does not
//! change anything sends nothing, Escape in the middle drops it, and Escape with a vertex selected clears the selection before it leaves the tool.
//!
//! **The preview is the engine's.** While a drag is on, the window asks the engine for the outline the release would make (`vertices::outline`), from the same numbers it will send.

use diacraft_engine::draw::pen::Tool as PenTool;
use diacraft_engine::draw::pen::vertices::{self as engine, Draft, Ellipse, ListedRow, Listing};
use egui::{Context, CursorIcon, Event, Key, Modifiers, Painter, Pos2, Rect, Role, Sense, Shape, Stroke, Ui, WidgetInfo, vec2};
use serde_json::{Value, json};

use super::geom::{self, P};
use super::gesture::{Gesture, Landing, Mode, NO_CHANGE};
use super::paint::{DASH, GAP};
use super::scene::Kind;
use super::{Cx, HANDLE_REACH, HIT_REACH, Tool, inch};
use crate::app::DiacraftApp;
use crate::measure::length_text;
use crate::theme::Tokens;

/// Half the side of the square at a vertex, in screen points.
const VERTEX_HALF: f32 = 4.0;

/// The radius of the round mark at the middle of a segment, in screen points.
const CONTROL_RADIUS: f32 = 3.5;

/// The most rows of one shape whose marks are drawn and pressed: the engine's cap.
const MOST_MARKS: usize = 4_096;

/// The most vertices a screen reader is told of: a path of more is read from the ShapeSheet.
const MOST_NODES: usize = 256;

/// The longest path the preview of a drag is asked for each frame: a longer one is shown by its marks alone.
const PREVIEW_ROWS: usize = 600;

/// The least ratio the minor handle may give, and the most: the engine takes up to 1,000.
const LEAST_RATIO: f64 = 0.001;
const MOST_RATIO: f64 = 1_000.0;

/// What the window keeps of the points of the shape selected.
#[derive(Default)]
pub(super) struct Points {
    /// The list the engine gave for the shape, with the drawing's generation, the revision, the page and the shape it was read for.
    listed: Option<Listed>,
    /// The vertex selected: its section and its row.
    pub(super) vertex: Option<(u32, u32)>,
    /// The elliptical arc whose eccentricity handles show: its section and its row.
    pub(super) ecc: Option<(u32, u32)>,
    /// The keys of the vertex editor that the window took before egui read them (Tab, the arrows and Insert, `points_input`), waiting for the frame to act on them.
    keys: Vec<(Key, Modifiers)>,
}

struct Listed {
    key: (u64, u64, u32, u32),
    listing: Listing,
}

/// The two handles of an elliptical arc: the end of the half-axis the arc's axis angle points along, and the end of the half-axis across it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Handle {
    Major,
    Minor,
}

/// What a press on the marks of a shape starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum PointsMode {
    /// A vertex of row `row` of section `section` of shape `id`: a click selects it, a drag moves it.
    Vertex { id: u32, section: u32, row: u32 },
    /// The round mark of the segment that ends at row `row`: a drag bends it.
    Bend { id: u32, section: u32, row: u32 },
    /// An eccentricity handle of the elliptical arc at row `row`.
    Eccentricity { id: u32, section: u32, row: u32, handle: Handle },
    /// A Ctrl press on the outline: the release adds a vertex where it was pressed.
    Add { id: u32 },
}

/// What a press is on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Vertex { section: u32, row: u32 },
    Control { section: u32, row: u32 },
    Handle { section: u32, row: u32, handle: Handle },
}

/// One mark of the listing, as the window draws and presses it.
struct Mark<'a> {
    section: u32,
    row: &'a ListedRow,
    /// The row ends a closed path on its first vertex: its vertex is the first row's, and it is drawn once.
    closing: bool,
}

/// The marks of a listing, the hidden sections left out and at most [`MOST_MARKS`] of them.
fn marks(listing: &Listing) -> impl Iterator<Item = Mark<'_>> {
    listing
        .sections
        .iter()
        .filter(|section| !section.no_show)
        .flat_map(|section| {
            let last = section.rows.len().saturating_sub(1);
            section.rows.iter().enumerate().map(move |(i, row)| Mark {
                section: section.section,
                row,
                closing: section.closed && last > 0 && i == last,
            })
        })
        .take(MOST_MARKS)
}

impl DiacraftApp {
    /// Once a frame: reads the list of the shape selected when the Pencil is on and one shape is selected (and no text is being typed), once for each revision, and forgets the
    /// vertex selected when the shape is another or the drawing is. A drawn line (1-D) takes its marks as a shape with a box does; a connector has none.
    pub(crate) fn points_update(&mut self, cx: &Cx) {
        let id = match self.single() {
            Some(item) if self.ui.edit.tool == Tool::Draw(PenTool::Pencil) && self.ui.edit.text.is_none() => match item.kind {
                Kind::Shape => Some(item.id),
                Kind::Connector if item.glue == [None, None] => {
                    self.session.document().filter(|doc| diacraft_engine::draw::pen::is_drawn_line(doc, cx.page, item.id)).map(|_| item.id)
                }
                _ => None,
            },
            _ => None,
        };
        let Some(id) = id.filter(|_| self.ui.edit.scene.as_ref().is_some_and(|s| s.page == cx.page)) else {
            self.ui.edit.points = Points::default();
            return;
        };
        let key = (self.ui.generation, self.session.revision(), cx.page, id);
        if self.ui.edit.points.listed.as_ref().is_some_and(|l| l.key == key) {
            return;
        }
        let same_shape = self.ui.edit.points.listed.as_ref().is_some_and(|l| (l.key.0, l.key.2, l.key.3) == (key.0, key.2, key.3));
        let listing = self.session.document().and_then(|doc| engine::list(doc, cx.page, id).ok());
        let points = &mut self.ui.edit.points;
        points.listed = listing.map(|listing| Listed { key, listing });
        // A vertex stays selected through an edit of its own shape, as long as the row is still there.
        let there = |at: Option<(u32, u32)>, listing: Option<&Listing>| at.filter(|(s, r)| listing.is_some_and(|l| has_row(l, *s, *r)));
        let listing = points.listed.as_ref().map(|l| &l.listing);
        let (vertex, ecc) = if same_shape { (there(points.vertex, listing), there(points.ecc, listing)) } else { (None, None) };
        (points.vertex, points.ecc) = (vertex, ecc);
    }

    /// The listing of the shape the marks are drawn for, if the Pencil shows them.
    fn points_listing(&self) -> Option<&Listing> {
        self.ui.edit.points.listed.as_ref().map(|l| &l.listing)
    }

    /// The mark of a listing under a screen place (page inches `p`): the eccentricity handles first, then the nearest vertex, then the nearest round mark, each within reach.
    fn hit_at(&self, cx: &Cx, p: P) -> Option<(Hit, bool)> {
        let listing = self.points_listing()?;
        let reach = cx.reach(HANDLE_REACH);
        if let Some((section, row)) = self.ui.edit.points.ecc
            && let Some(e) = ellipse_of(listing, section, row)
        {
            for (handle, at) in [(Handle::Major, e.major), (Handle::Minor, e.minor)] {
                if geom::distance(at, p) <= reach {
                    return Some((Hit::Handle { section, row, handle }, true));
                }
            }
        }
        let nearest = |controls: bool| {
            marks(listing)
                .filter(|m| controls || !m.closing)
                .filter_map(|m| {
                    let at = if controls { m.row.control? } else { m.row.at };
                    let hit = if controls {
                        Hit::Control { section: m.section, row: m.row.row }
                    } else {
                        Hit::Vertex { section: m.section, row: m.row.row }
                    };
                    Some((geom::distance(at, p), hit, m.row.editable))
                })
                .filter(|(d, _, _)| *d <= reach)
                .min_by(|a, b| a.0.total_cmp(&b.0))
        };
        nearest(false).or_else(|| nearest(true)).map(|(_, hit, editable)| (hit, editable))
    }

    /// The press of a drawing tool, first asked whether it is on the marks of the shape selected: **`None`**, it is not and the tool draws as it does; **`Some(None)`**, the press is the
    /// marks' and starts no drag (a greyed mark, the handles of an arc shown); **`Some(Some(mode))`**, the drag it starts.
    pub(super) fn press_on_points(&mut self, cx: &Cx, p: P, tool: PenTool, ctrl: bool) -> Option<Option<Mode>> {
        if tool != PenTool::Pencil || self.points_listing().is_none() {
            return None;
        }
        // The end vertex of an open path keeps drawing on from it (`draw.rs`) until the census says what the reference does.
        if self.onto_at(cx, p, tool).is_some() {
            return None;
        }
        let id = *self.ui.edit.selection.first()?;
        match self.hit_at(cx, p) {
            Some((_, false)) => Some(None),
            Some((Hit::Vertex { section, row }, true)) => {
                self.ui.edit.points.vertex = Some((section, row));
                Some(Some(Mode::Points(PointsMode::Vertex { id, section, row })))
            }
            Some((Hit::Control { section, row }, true)) if ctrl && self.is_elliptical(section, row) => {
                self.ui.edit.points.ecc = Some((section, row));
                Some(None)
            }
            Some((Hit::Control { section, row }, true)) => Some(Some(Mode::Points(PointsMode::Bend { id, section, row }))),
            Some((Hit::Handle { section, row, handle }, true)) => Some(Some(Mode::Points(PointsMode::Eccentricity { id, section, row, handle }))),
            None if ctrl && self.near_outline(cx, id, p) => Some(Some(Mode::Points(PointsMode::Add { id }))),
            None => None,
        }
    }

    /// Whether the row of the listing is an elliptical arc (it has an ellipse).
    fn is_elliptical(&self, section: u32, row: u32) -> bool {
        self.points_listing().is_some_and(|l| ellipse_of(l, section, row).is_some())
    }

    /// Whether a place is within reach of the outline of shape `id` (Ctrl+click adds a vertex only there).
    fn near_outline(&self, cx: &Cx, id: u32, p: P) -> bool {
        self.session.document().is_some_and(|doc| engine::on_outline(doc, cx.page, id, p, cx.reach(HIT_REACH)))
    }

    /// The vertex a drag with the pointer at `now` lands on, and the marks the snap drew: where the vertex goes (snapped as a place is, the shape's own other vertices too).
    pub(super) fn land_points(&mut self, cx: &Cx, g: &Gesture, mode: PointsMode, out: &mut Landing) {
        out.snap = false;
        match mode {
            PointsMode::Vertex { .. } => {
                let mut marks = Vec::new();
                out.vertex = Some(self.land_place(cx, g.now, g.alt, &[], &mut marks));
                out.marks = marks;
            }
            PointsMode::Bend { .. } => out.vertex = Some(g.now),
            PointsMode::Eccentricity { section, row, handle, .. } => {
                out.ecc = self.points_listing().and_then(|l| ellipse_of(l, section, row)).and_then(|e| eccentricity_for(&e, handle, g.now));
            }
            PointsMode::Add { .. } => {}
        }
    }

    /// The engine's outline of the drag in progress, in page inches, or none when it would make nothing.
    fn points_outline(&self, cx: &Cx, gesture: &Gesture) -> Option<Vec<Vec<P>>> {
        let Mode::Points(mode) = &gesture.mode else { return None };
        let doc = self.session.document()?;
        let listing = self.points_listing()?;
        if listing.sections.iter().map(|s| s.rows.len()).sum::<usize>() > PREVIEW_ROWS {
            return None;
        }
        let draft = match *mode {
            PointsMode::Vertex { section, row, .. } => Draft::Move { section, row, to: gesture.landing.vertex.unwrap_or(gesture.now) },
            PointsMode::Bend { section, row, .. } => {
                Draft::Bend { section, row, to: gesture.landing.vertex.unwrap_or(gesture.now), reach: cx.reach(HIT_REACH) }
            }
            PointsMode::Eccentricity { section, row, .. } => {
                let (angle, ratio) = gesture.landing.ecc?;
                Draft::Eccentricity { section, row, angle, ratio }
            }
            PointsMode::Add { .. } => return None,
        };
        let id = *self.ui.edit.selection.first()?;
        engine::outline(doc, cx.page, id, &draft)
    }

    /// The button came up on the marks of a shape. A vertex or a bend that did not go anywhere, and a drag that came back to where it began, send nothing.
    pub(super) fn finish_points(&mut self, cx: &Cx, gesture: &Gesture, mode: PointsMode) {
        let page = cx.page;
        match mode {
            PointsMode::Add { id } => {
                let params =
                    json!({"id": id, "x": inch(gesture.origin.0), "y": inch(gesture.origin.1), "reach": inch(cx.reach(HIT_REACH)), "page": page});
                self.points_command("shape.vertex_add", &params, id, cx);
            }
            _ if !gesture.active => {}
            PointsMode::Vertex { id, section, row } => {
                let to = gesture.landing.vertex.unwrap_or(gesture.now);
                let from = self.points_listing().and_then(|l| row_of(l, section, row)).map(|r| r.at);
                if from.is_some_and(|f| (f.0 - to.0).abs() < NO_CHANGE && (f.1 - to.1).abs() < NO_CHANGE) {
                    return;
                }
                let params = json!({"id": id, "section": section, "row": row, "x": inch(to.0), "y": inch(to.1), "page": page});
                self.points_command("shape.vertex_move", &params, id, cx);
            }
            PointsMode::Bend { id, section, row } => {
                let to = gesture.landing.vertex.unwrap_or(gesture.now);
                let params = json!({"id": id, "section": section, "row": row, "x": inch(to.0), "y": inch(to.1), "reach": inch(cx.reach(HIT_REACH)), "page": page});
                self.points_command("shape.segment_bend", &params, id, cx);
            }
            PointsMode::Eccentricity { id, section, row, .. } => {
                let Some((angle, ratio)) = gesture.landing.ecc else { return };
                let params = json!({"id": id, "section": section, "row": row, "angle": angle, "ratio": ratio, "page": page});
                self.points_command("shape.arc_eccentricity", &params, id, cx);
            }
        }
    }

    /// Runs one of the commands and keeps the shape's outline painted until the picture of the new revision is on the screen.
    fn points_command(&mut self, command: &str, params: &Value, id: u32, cx: &Cx) {
        if self.run_edit(command, params).is_some() {
            self.keep_preview(cx.page, &[id]);
        }
    }

    /// Delete with a vertex selected takes the vertex out (`shape.vertex_delete`). `false` when no vertex is selected, so that Delete deletes the shape as it does.
    pub(crate) fn points_delete_vertex(&mut self) -> bool {
        let Some((section, row)) = self.ui.edit.points.vertex else { return false };
        let (Some(page), Some(id)) = (self.current_page(), self.ui.edit.selection.first().copied()) else { return false };
        if self.points_listing().is_none() {
            return false;
        }
        let params = json!({"id": id, "section": section, "row": row, "page": page});
        if self.run_edit("shape.vertex_delete", &params).is_some() {
            self.ui.edit.points.vertex = None;
            self.keep_preview(page, &[id]);
        }
        true
    }

    /// Escape: clears the vertex selected and the handles shown. `true` when it did, so that the tool stays on for this Escape.
    pub(crate) fn points_clear(&mut self) -> bool {
        let points = &mut self.ui.edit.points;
        let had = points.vertex.is_some() || points.ecc.is_some();
        (points.vertex, points.ecc) = (None, None);
        had
    }

    /// What hovering a mark says: why a greyed vertex is not edited.
    pub(super) fn points_tip(&self, cx: &Cx, p: P) -> Option<String> {
        if self.ui.edit.gesture.is_some() {
            return None;
        }
        let listing = self.points_listing()?;
        let (hit, editable) = self.hit_at(cx, p)?;
        if editable {
            return None;
        }
        let (section, row) = match hit {
            Hit::Vertex { section, row } | Hit::Control { section, row } | Hit::Handle { section, row, .. } => (section, row),
        };
        row_of(listing, section, row).and_then(|r| r.reason.clone())
    }

    /// The cursor over a mark the Pencil would take hold of.
    pub(super) fn points_cursor(&self, cx: &Cx, p: P) -> Option<CursorIcon> {
        let (_, editable) = self.hit_at(cx, p)?;
        Some(if editable { CursorIcon::PointingHand } else { CursorIcon::NotAllowed })
    }

    /// Paints the marks: a square at each vertex and a round mark at the middle of each segment, the vertex selected filled, a mark the engine will not edit grey, and the two
    /// handles of the arc whose eccentricity shows.
    pub(super) fn paint_vertex_marks(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let (Some(listing), true) = (self.points_listing(), self.ui.edit.text.is_none()) else { return };
        let moving = self.ui.edit.gesture.as_ref().filter(|g| g.active);
        if moving.is_some_and(|g| matches!(g.mode, Mode::Draw { .. })) {
            return;
        }
        for m in marks(listing) {
            let selected = self.ui.edit.points.vertex == Some((m.section, m.row.row));
            if !m.closing {
                paint_vertex(painter, t, cx.screen_at(m.row.at), selected, m.row.editable);
            }
            if let Some(control) = m.row.control {
                paint_control(painter, t, cx.screen_at(control), m.row.editable);
            }
        }
        if let Some((section, row)) = self.ui.edit.points.ecc
            && let Some(e) = ellipse_of(listing, section, row)
        {
            let editable = row_of(listing, section, row).is_some_and(|r| r.editable);
            paint_handles(painter, t, cx, &e, editable);
        }
    }

    /// Paints the drag of a mark: the outline the release would make, and the mark where it comes to.
    pub(super) fn paint_points_gesture(&self, painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
        let Mode::Points(mode) = &gesture.mode else { return };
        if !gesture.active {
            return;
        }
        for run in self.points_outline(cx, gesture).unwrap_or_default() {
            let line: Vec<Pos2> = run.iter().map(|p| cx.screen_at(*p)).filter(|p| p.x.is_finite() && p.y.is_finite()).collect();
            if line.len() >= 2 {
                painter.add(Shape::line(line, Stroke::new(1.75, t.edit_line)));
            }
        }
        super::paint::paint_marks(painter, t, cx, &gesture.landing.marks);
        if let (PointsMode::Vertex { .. } | PointsMode::Bend { .. }, Some(to)) = (mode, gesture.landing.vertex) {
            let at = cx.screen_at(to);
            if matches!(mode, PointsMode::Vertex { .. }) {
                paint_vertex(painter, t, at, true, true);
            } else {
                paint_control(painter, t, at, true);
            }
        }
    }

    /// Names each vertex to a screen reader "vertex n of m" with its point in the page's measurement unit, and says which is selected. The nodes only read: they
    /// take no pointer and no keyboard focus, so the keys of the drawing stay the drawing's.
    pub(crate) fn points_accessibility(&self, ui: &Ui, cx: &Cx) {
        let Some(listing) = self.points_listing() else { return };
        let vertices: Vec<Mark<'_>> = marks(listing).filter(|m| !m.closing).take(MOST_NODES).collect();
        let total = vertices.len();
        let unit = cx.settings.ruler_unit;
        for (i, m) in vertices.iter().enumerate() {
            let at = cx.screen_at(m.row.at);
            if !(at.x.is_finite() && at.y.is_finite()) {
                continue;
            }
            let selected = self.ui.edit.points.vertex == Some((m.section, m.row.row));
            let name = format!("vertex {} of {total}, at {}, {}", i + 1, length_text(m.row.at.0, unit), length_text(m.row.at.1, unit));
            let id = egui::Id::unique(("edit-point", listing.id, m.section, m.row.row));
            let rect = Rect::from_center_size(at, vec2(2.0 * VERTEX_HALF, 2.0 * VERTEX_HALF));
            ui.interact(rect, id, Sense::hover()).widget_info(|| WidgetInfo::selected(Role::ListItem, m.row.editable, selected, name.clone()));
        }
    }

    /// What `ui.inspect` tells of the marks: the shape, the vertex selected, the arc whose handles show and each mark (`section`, `row`, `kind`, `at` in inches, `editable`).
    /// The handles say whether the vertex lock lets them be dragged. `null` when the Pencil shows none.
    pub(crate) fn points_state(&self) -> Value {
        let Some(listing) = self.points_listing() else { return Value::Null };
        let list: Vec<Value> = marks(listing)
            .flat_map(|m| {
                let mut out = Vec::new();
                if !m.closing {
                    out.push(json!({"section": m.section, "row": m.row.row, "kind": "vertex", "at": [inch(m.row.at.0), inch(m.row.at.1)], "editable": m.row.editable}));
                }
                if let Some(c) = m.row.control {
                    out.push(json!({"section": m.section, "row": m.row.row, "kind": "control", "at": [inch(c.0), inch(c.1)], "editable": m.row.editable}));
                }
                out
            })
            .collect();
        let handles = self.ui.edit.points.ecc.and_then(|(s, r)| {
            let e = ellipse_of(listing, s, r)?;
            let editable = row_of(listing, s, r).is_some_and(|r| r.editable);
            Some(json!({
                "centre": [inch(e.centre.0), inch(e.centre.1)],
                "major": [inch(e.major.0), inch(e.major.1)],
                "minor": [inch(e.minor.0), inch(e.minor.1)],
                "editable": editable
            }))
        });
        json!({"shape": listing.id, "vertex": self.ui.edit.points.vertex, "ecc": self.ui.edit.points.ecc, "handles": handles, "marks": list})
    }
}

/// The keys of the vertex editor (Q-EP-KEYS (a)): Tab and Shift+Tab, the arrows (Shift too) and Insert.
fn is_points_key(key: Key, mods: Modifiers) -> bool {
    if mods.alt || mods.ctrl || mods.command || mods.mac_cmd {
        return false;
    }
    match key {
        Key::Tab | Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight => true,
        Key::Insert => !mods.shift,
        _ => false,
    }
}

/// The way an arrow key moves a vertex: (x, y), y up.
fn arrow_of(key: Key) -> Option<(f64, f64)> {
    match key {
        Key::ArrowLeft => Some((-1.0, 0.0)),
        Key::ArrowRight => Some((1.0, 0.0)),
        Key::ArrowUp => Some((0.0, 1.0)),
        Key::ArrowDown => Some((0.0, -1.0)),
        _ => None,
    }
}

/// The vertices Tab steps through, in the order of the path: the sections shown, no closing row (it is the first vertex's twin), and none the engine will not edit.
fn steps_of(listing: &Listing) -> Vec<(u32, u32)> {
    marks(listing).filter(|m| !m.closing && m.row.editable).map(|m| (m.section, m.row.row)).collect()
}

impl DiacraftApp {
    /// Whether the vertex editor's keys are the window's now: the Pencil shows marks, no drag is on, and nothing else has the keyboard.
    fn points_keys_live(&self, ctx: &Context) -> bool {
        self.points_listing().is_some() && self.ui.edit.gesture.is_none() && !self.keyboard_taken(ctx) && !self.menu_open(ctx)
    }

    /// Reads the vertex editor's keys before egui does (called from the window's `raw_input_hook`): Tab and the arrows would move the keyboard focus from control to control, so
    /// they are taken out of the frame's events and kept for [`DiacraftApp::points_keys`]. Tab is taken whenever the marks show; the arrows and Insert only with a vertex selected, so
    /// that an arrow key moves the shape as it did when none is.
    pub(crate) fn points_input(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        if !self.points_keys_live(ctx) {
            return;
        }
        let selected = self.ui.edit.points.vertex.is_some();
        let mut kept = Vec::with_capacity(events.len());
        for event in std::mem::take(events) {
            if let Event::Key { key, pressed: true, modifiers, .. } = &event
                && is_points_key(*key, *modifiers)
                && (selected || *key == Key::Tab)
            {
                self.ui.edit.points.keys.push((*key, *modifiers));
                continue;
            }
            kept.push(event);
        }
        *events = kept;
    }

    /// Acts on the keys [`DiacraftApp::points_input`] took, in the order they came.
    pub(crate) fn points_keys(&mut self) {
        let keys = std::mem::take(&mut self.ui.edit.points.keys);
        for (key, mods) in keys {
            match key {
                Key::Tab => self.points_step(mods.shift),
                Key::Insert => self.points_insert(),
                other => {
                    if let Some(way) = arrow_of(other) {
                        self.points_nudge(way, mods.shift);
                    }
                }
            }
        }
    }

    /// Tab and Shift+Tab: the next and the previous vertex are selected, round the path. With none selected Tab takes the first and Shift+Tab the last.
    fn points_step(&mut self, back: bool) {
        let Some(listing) = self.points_listing() else { return };
        let steps = steps_of(listing);
        if steps.is_empty() {
            return;
        }
        let now = self.ui.edit.points.vertex.and_then(|v| steps.iter().position(|s| *s == v));
        let next = match (now, back) {
            (Some(at), false) => (at + 1) % steps.len(),
            (Some(at), true) => (at + steps.len() - 1) % steps.len(),
            (None, false) => 0,
            (None, true) => steps.len() - 1,
        };
        self.ui.edit.points.vertex = steps.get(next).copied();
    }

    /// An arrow key with a vertex selected: it moves by the step a shape's nudge goes (one ruler tick at the zoom), Shift by one screen point: `shape.vertex_move`.
    fn points_nudge(&mut self, (x, y): (f64, f64), fine: bool) {
        let Some(page) = self.current_page() else { return };
        let (Some(cx), Some((section, row)), Some(id)) = (self.cx_of(page), self.ui.edit.points.vertex, self.ui.edit.selection.first().copied())
        else {
            return;
        };
        let Some(from) = self.points_listing().and_then(|l| row_of(l, section, row)).filter(|r| r.editable).map(|r| r.at) else { return };
        let step =
            if fine { cx.reach(1.0) } else { crate::canvas::grid::ruler_tick(&cx.settings, cx.view.scale(), x != 0.0).unwrap_or(0.125).max(1.0e-6) };
        let params = json!({"id": id, "section": section, "row": row, "x": inch(from.0 + x * step), "y": inch(from.1 + y * step), "page": page});
        self.points_command("shape.vertex_move", &params, id, &cx);
    }

    /// Insert: a vertex is added at the middle of the next segment, the one that starts at the vertex selected. At the last vertex of an open path no segment follows, and
    /// nothing changes but the status bar's words. The new vertex is selected.
    fn points_insert(&mut self) {
        let Some(page) = self.current_page() else { return };
        let (Some(cx), Some((section, row)), Some(id)) = (self.cx_of(page), self.ui.edit.points.vertex, self.ui.edit.selection.first().copied())
        else {
            return;
        };
        let next = self.points_listing().and_then(|l| next_segment(l, section, row));
        let Some((next_row, middle)) = next else {
            self.set_notice("No segment follows the last vertex of an open path, so there is nowhere to add a vertex.");
            return;
        };
        let params =
            json!({"id": id, "section": section, "x": inch(middle.0), "y": inch(middle.1), "reach": inch(cx.reach(HIT_REACH)), "page": page});
        if self.run_edit("shape.vertex_add", &params).is_some() {
            // The vertex added is the end of the segment's first half, which keeps the next row's `IX`.
            self.ui.edit.points.vertex = Some((section, next_row));
            self.keep_preview(page, &[id]);
        }
    }
}

/// The segment that starts at the vertex of `row` of `section`: the next row and the middle of its segment. A closed path's last vertex (the row before the closing row) is followed
/// by the closing row, and the closing row itself is the first vertex's twin, followed by the second row. `None` at the last vertex of an open path and where the next row has no
/// middle (a curve of more points).
fn next_segment(listing: &Listing, section: u32, row: u32) -> Option<(u32, P)> {
    let sec = listing.sections.iter().find(|s| s.section == section)?;
    let at = sec.rows.iter().position(|r| r.row == row)?;
    let at = if sec.closed && at + 1 == sec.rows.len() { 0 } else { at };
    let next = sec.rows.get(at + 1)?;
    next.control.map(|middle| (next.row, middle))
}

fn has_row(listing: &Listing, section: u32, row: u32) -> bool {
    row_of(listing, section, row).is_some()
}

/// The row `row` of the section `section` of a listing.
fn row_of(listing: &Listing, section: u32, row: u32) -> Option<&ListedRow> {
    listing.sections.iter().find(|s| s.section == section)?.rows.iter().find(|r| r.row == row)
}

/// The ellipse of an elliptical arc row.
fn ellipse_of(listing: &Listing, section: u32, row: u32) -> Option<Ellipse> {
    row_of(listing, section, row)?.ellipse
}

/// The axis angle (degrees) and the ratio a handle dragged to `to` gives: the major handle turns the axis to point at `to`; the minor handle stretches the half-axis across, so
/// that pulling it out makes the arc rounder (a smaller ratio) and pushing it in makes it more eccentric.
fn eccentricity_for(e: &Ellipse, handle: Handle, to: P) -> Option<(f64, f64)> {
    let (dx, dy) = (to.0 - e.centre.0, to.1 - e.centre.1);
    if !(dx.is_finite() && dy.is_finite()) {
        return None;
    }
    match handle {
        Handle::Major => {
            if dx.hypot(dy) < 1.0e-9 {
                return None;
            }
            Some((dy.atan2(dx).to_degrees(), e.ratio))
        }
        Handle::Minor => {
            let across = (e.minor.0 - e.centre.0, e.minor.1 - e.centre.1);
            let was = across.0.hypot(across.1);
            // How far `to` is from the centre along the across axis.
            let unit = (across.0 / was.max(1.0e-12), across.1 / was.max(1.0e-12));
            let now = (dx * unit.0 + dy * unit.1).abs();
            (was > 1.0e-9 && now > 1.0e-9).then(|| (e.angle, (e.ratio * was / now).clamp(LEAST_RATIO, MOST_RATIO)))
        }
    }
}

/// A vertex: a square, filled where the vertex is selected, grey where it takes no edit.
fn paint_vertex(painter: &Painter, t: &Tokens, at: Pos2, selected: bool, editable: bool) {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return;
    }
    let ink = if editable { t.select_frame } else { t.select_box };
    let fill = if selected && editable { t.select_frame } else { t.handle_fill };
    let square = Rect::from_center_size(at, vec2(2.0 * VERTEX_HALF, 2.0 * VERTEX_HALF));
    painter.rect(square, egui::CornerRadius::ZERO, fill, Stroke::new(1.5, ink), egui::StrokeKind::Middle);
}

/// The control point of a segment: a round mark.
fn paint_control(painter: &Painter, t: &Tokens, at: Pos2, editable: bool) {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return;
    }
    let ink = if editable { t.bend_handle } else { t.select_box };
    painter.circle(at, CONTROL_RADIUS, t.handle_fill, Stroke::new(1.5, ink));
}

/// The two eccentricity handles of an arc: yellow diamonds on the ends of the half-axes, joined to the centre by a dashed line; grey, as the marks are, when the vertex lock
/// leaves them no drag.
fn paint_handles(painter: &Painter, t: &Tokens, cx: &Cx, e: &Ellipse, editable: bool) {
    let centre = cx.screen_at(e.centre);
    for at in [e.major, e.minor] {
        let end = cx.screen_at(at);
        if ![centre, end].iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
            continue;
        }
        painter.extend(Shape::dashed_line(&[centre, end], Stroke::new(1.0, t.edit_line), DASH, GAP));
        super::controls::paint_diamond(painter, t, end, editable);
    }
}
