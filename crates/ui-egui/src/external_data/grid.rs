//! The grid of the External Data window: a line for each row of the data set in front, in the order it is arranged in (`sort.rs`), with the columns
//! that show, left to right by their order, headed by their names, as wide as the drawing says, and each value written by its column's type. A narrow first column marks the
//! rows linked to a shape. Nothing in the grid can be edited.
//!
//! **A heading's right edge is dragged** to make its column wider or narrower; letting go sends the width by `data.columns`, as Column Settings does (that the reference's
//! window does this too is unknown, census ask).
//!
//! **Which rows are selected** is the window's, one selection for each tab, and no command: a click takes one row, Ctrl+click adds a row or takes it out, Shift+click takes
//! the run of rows from the focus row, and a right click on a row that is not selected takes it alone.
//!
//! **A row is dragged** from its line onto a shape or onto the page (`drag.rs`): a drag that starts on a selected row carries every selected row, and one that starts on
//! a row that is not selected takes that row alone.
//!
//! **The keyboard** goes to the grid with a press in it, and typing then does nothing: the keys that act on the drawing stand aside until a press elsewhere or Escape gives them
//! back.
//!
//! Only the lines in view are drawn, and what takes work for all the rows (the order they are arranged in, how many shapes each is linked to) is done once for a drawing and
//! the way it is arranged.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_engine::doc::data_sets::{Column, DataSet, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH, Row};
use egui::{
    Color32, CursorIcon, Id, Key, Modifiers, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};
use serde_json::json;

use super::{HEADINGS_H, LINE_H, SHOWN_CHARS, drag, elided, sort};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::icons::{self, Base, Icon};
use crate::theme::Tokens;

/// The room between a cell's edge and its text.
const CELL_PAD: f32 = 6.0;
/// The width of the first column, which holds the link icon, and the side of the icon.
const LINK_W: f32 = 24.0;
const LINK_ICON: f32 = 14.0;
/// The most characters of a value a tooltip shows.
const TIP_CHARS: usize = 2_048;
/// How far each side of a heading's right edge a drag takes hold of it.
const EDGE_GRAB: f32 = 4.0;

/// A heading's right edge being dragged: the data set, the column's place among a row's values, the width it had when the drag began and the width it has now.
#[derive(Clone, Copy)]
struct Resize {
    set: u32,
    at: usize,
    from: f32,
    to: f32,
}

/// The rows selected on one tab: which, and the focus row, which Shift+click runs from and which the entries of the row menu that act on one row act on.
#[derive(Debug, Default, PartialEq, Eq)]
struct Selection {
    rows: BTreeSet<u32>,
    focus: Option<u32>,
}

impl Selection {
    /// A click: the row alone.
    fn only(&mut self, row: u32) {
        self.rows = BTreeSet::from([row]);
        self.focus = Some(row);
    }

    /// Ctrl+click: the row joins the others, or leaves them.
    fn toggle(&mut self, row: u32) {
        if !self.rows.remove(&row) {
            self.rows.insert(row);
        }
        self.focus = Some(row);
    }

    /// Shift+click: the run of rows from the focus row to `row` as `lines` shows them, top to bottom, in place of what was selected, or with it when `add`. With no focus
    /// row among the lines it is a click. The focus row stays, so that another Shift+click runs from it again.
    fn run_to(&mut self, lines: &[u32], row: u32, add: bool) {
        let place = |id: u32| lines.iter().position(|&line| line == id);
        let (Some(from), Some(to)) = (self.focus.and_then(place), place(row)) else {
            self.only(row);
            return;
        };
        if !add {
            self.rows.clear();
        }
        self.rows.extend(lines.iter().skip(from.min(to)).take(from.abs_diff(to) + 1).copied());
    }

    /// A right click: a row that is selected keeps the selection and becomes the focus row; another is selected alone first.
    fn context(&mut self, row: u32) {
        if self.rows.contains(&row) {
            self.focus = Some(row);
        } else {
            self.only(row);
        }
    }
}

/// What a press on a line asks.
#[derive(Clone, Copy)]
enum Press {
    Only,
    Toggle,
    /// With `add`, the run joins what is selected (Ctrl and Shift).
    Run {
        add: bool,
    },
    Context,
    /// A drag of the line began.
    Drag,
}

/// A column that shows: its place among a row's values, and its width in points.
struct Shown<'a> {
    at: usize,
    column: &'a Column,
    width: f32,
}

/// How the lines of a grid are laid out: the columns that show, and the width of a line.
struct Layout<'a> {
    columns: Vec<Shown<'a>>,
    width: f32,
}

/// What a work for all the rows was done for: the drawing, its revision, the data set, and the column the rows are arranged by with the way they run. `data.view` moves no
/// revision, so the sort is part of it.
type WorkOf = (u64, u64, u32, Option<(Arc<str>, bool)>);

/// What takes work for all the rows of a data set.
struct Work {
    of: WorkOf,
    /// The places of the rows in the data set, as the lines show them.
    lines: Vec<usize>,
    /// How many shapes each linked row has.
    links: HashMap<u32, usize>,
}

/// What the window keeps of the grid.
#[derive(Default)]
pub(crate) struct GridState {
    /// The rows selected, by data set.
    selected: HashMap<u32, Selection>,
    /// The row to bring into view, with its data set, when the grid next draws that set.
    scroll_to: Option<(u32, u32)>,
    /// Whether a press gave the grid the keyboard.
    keys: bool,
    /// Where the grid was drawn in this frame, until the end of the frame takes it.
    area: Option<Rect>,
    /// Whether the grid was drawn in the last frame: it has no keyboard while it is not on the screen.
    drawn: bool,
    work: Option<Arc<Work>>,
    /// A heading's edge in hand.
    resizing: Option<Resize>,
}

impl GridState {
    /// The rows selected on the tab of data set `set`, in the order of their ids, and the focus row.
    pub(super) fn selection_of(&self, set: u32) -> (Vec<u32>, Option<u32>) {
        self.selected.get(&set).map_or_else(Default::default, |s| (s.rows.iter().copied().collect(), s.focus))
    }

    /// Selects `row` alone on the tab of data set `set`, and asks for it to be brought into view.
    pub(super) fn go_to(&mut self, set: u32, row: u32) {
        self.selected.entry(set).or_default().only(row);
        self.scroll_to = Some((set, row));
    }

    /// Selects exactly the rows `rows` on the tab of data set `set`. The focus row stays when it is one of them, else the first of them is.
    pub(super) fn select_rows(&mut self, set: u32, rows: &[u32]) {
        let selection = self.selected.entry(set).or_default();
        selection.focus = selection.focus.filter(|focus| rows.contains(focus)).or_else(|| rows.first().copied());
        selection.rows = rows.iter().copied().collect();
    }

    /// Takes the selection of the tab of data set `set` away.
    pub(super) fn clear_selection(&mut self, set: u32) {
        self.selected.remove(&set);
    }

    /// A press elsewhere, or a drop of rows on the drawing, gives the keyboard back to the drawing.
    pub(super) fn give_back_keys(&mut self) {
        self.keys = false;
    }

    /// Drops what belongs to the data sets of a drawing that has been replaced.
    pub(super) fn forget_drawing(&mut self) {
        self.selected.clear();
        self.scroll_to = None;
        self.work = None;
        self.resizing = None;
    }
}

/// The columns that show, left to right (by their place, and by their order among a row's values where two have one place), their widths held to the range a command holds them
/// to: a file may hold any.
fn shown_columns(set: &DataSet) -> Vec<Shown<'_>> {
    let mut shown: Vec<Shown<'_>> = set
        .columns()
        .iter()
        .enumerate()
        .filter(|(_, column)| column.visible)
        .map(|(at, column)| Shown { at, column, width: column.width.clamp(MIN_COLUMN_WIDTH, MAX_COLUMN_WIDTH) as f32 })
        .collect();
    shown.sort_by_key(|c| (c.column.order, c.at));
    shown
}

fn linked_words(shapes: usize) -> String {
    if shapes == 1 { "Linked to 1 shape".to_owned() } else { format!("Linked to {shapes} shapes") }
}

/// The text of a tooltip: the whole of a value, as far as a tooltip goes.
fn whole(text: &str) -> String {
    let mut cut: String = text.chars().take(TIP_CHARS).collect();
    if text.chars().nth(TIP_CHARS).is_some() {
        cut.push('\u{2026}');
    }
    cut
}

/// `text` in the cell `cell`, cut with an ellipsis where it is longer than the cell. Gives whether it was cut.
fn cell_text(ui: &Ui, painter: &Painter, cell: Rect, text: &str, colour: Color32) -> bool {
    let galley = elided(ui, text, colour, cell.width() - 2.0 * CELL_PAD);
    let cut = galley.elided || text.chars().nth(SHOWN_CHARS).is_some();
    painter.galley(pos2(cell.left() + CELL_PAD, cell.center().y - galley.size().y / 2.0), galley, colour);
    cut
}

/// What a row shows in a column that shows.
fn value_shown(shown: &Shown<'_>, row: &Row) -> String {
    diacraft_engine::data_cell_shown(shown.column, row.values.get(shown.at).and_then(|v| v.as_deref()))
}

/// Writes the values of `row` in the cells that start at `from`. Gives the whole of the value under `pointer` when it was cut short.
fn line_cells(ui: &Ui, t: &Tokens, columns: &[Shown<'_>], row: &Row, from: Pos2, pointer: Option<Pos2>) -> Option<String> {
    let mut left = from.x;
    let mut cut = None;
    for shown in columns {
        let cell = Rect::from_min_size(pos2(left, from.y), vec2(shown.width, LINE_H));
        left = cell.right();
        // A column off the side of the grid is not written.
        if !ui.is_rect_visible(cell) {
            continue;
        }
        let text = value_shown(shown, row);
        if cell_text(ui, ui.painter(), cell, &text, t.text) && pointer.is_some_and(|p| cell.contains(p)) {
            cut = Some(whole(&text));
        }
    }
    cut
}

/// What a line says to assistive technology: its values, left to right, and how many shapes it is linked to; and whether it is selected.
fn line_info(columns: &[Shown<'_>], row: &Row, shapes: usize, selected: bool) -> WidgetInfo {
    let mut words: Vec<String> = columns.iter().map(|c| value_shown(c, row).chars().take(SHOWN_CHARS).collect()).collect();
    if shapes > 0 {
        words.push(linked_words(shapes));
    }
    WidgetInfo::selected(egui::Role::ListBoxOption, true, selected, words.join(", "))
}

/// What a press on a line asks, with the keys held.
fn press_of(ui: &Ui, resp: &Response) -> Option<Press> {
    if resp.drag_started() {
        return Some(Press::Drag);
    }
    if resp.secondary_clicked() {
        return Some(Press::Context);
    }
    if !resp.clicked() {
        return None;
    }
    let keys = ui.input(|i| i.modifiers);
    Some(if keys.shift {
        Press::Run { add: keys.command }
    } else if keys.command {
        Press::Toggle
    } else {
        Press::Only
    })
}

impl DiacraftApp {
    /// The order and the links of the rows of `set`, worked out again when the drawing or the way the rows are arranged has changed.
    fn external_data_work(&mut self, set: &DataSet) -> Arc<Work> {
        let by = self.session.document().and_then(|doc| doc.data_sets.sort_of(set.id())).cloned();
        let of: WorkOf = (self.ui.generation, self.session.revision(), set.id(), by.as_ref().map(|s| (Arc::clone(&s.column), s.ascending)));
        if let Some(work) = self.ui.external_data.grid.work.as_ref().filter(|w| w.of == of) {
            return Arc::clone(work);
        }
        let links = set.shapes_by_row().into_iter().map(|(row, shapes)| (row, shapes.len())).collect();
        let work = Arc::new(Work { of, lines: sort::order_of(set, by.as_ref()), links });
        self.ui.external_data.grid.work = Some(Arc::clone(&work));
        work
    }

    /// The headings and the lines of `set` in `area`.
    pub(super) fn external_data_grid(&mut self, ui: &mut Ui, t: &Tokens, area: Rect, set: &DataSet) {
        // The menu of the right dock's pane can move the window below the drawing, which is drawn later in the same frame. The grid has one id in both docks, so it
        // is drawn once a frame, and the new dock shows it in the next one.
        if self.ui.external_data.grid.area.is_some() {
            ui.ctx().request_repaint();
            return;
        }
        self.ui.external_data.grid.area = Some(area);
        let mut columns = shown_columns(set);
        // A column whose edge is in hand is as wide as the hand has it.
        if let Some(resize) = self.ui.external_data.grid.resizing.filter(|r| r.set == set.id()) {
            columns.iter_mut().filter(|c| c.at == resize.at).for_each(|c| c.width = resize.to);
        }
        let width = LINK_W + columns.iter().map(|c| c.width).sum::<f32>();
        let layout = Layout { columns, width };
        let work = self.external_data_work(set);
        let headings = Rect::from_min_size(area.min, vec2(area.width(), HEADINGS_H.min(area.height())));
        let list = Rect::from_min_max(pos2(area.left(), headings.bottom()), area.max);
        // The grid has an id of its own, whichever dock holds it, so that moving the window keeps where it is scrolled to.
        let mut inner = ui.new_child(UiBuilder::new().scope_id(Id::unique("external_data_grid")).max_rect(list));
        inner.set_clip_rect(list);
        inner.spacing_mut().item_spacing = Vec2::ZERO;
        let mut scroll = egui::ScrollArea::both().id_salt(("external_data_lines", set.id())).auto_shrink([false, false]);
        if let Some(offset) = self.external_data_scroll_to(set, &work, list.height()) {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        // A data set with no column that shows has an empty grid.
        let count = if layout.columns.is_empty() { 0 } else { work.lines.len() };
        let selection = self.ui.external_data.grid.selected.remove(&set.id()).unwrap_or_default();
        let mut pressed = None;
        let scrolled = scroll.show_rows(&mut inner, LINE_H, count, |ui, range| {
            for line in range {
                let Some(row) = work.lines.get(line).and_then(|&at| set.rows().get(at)) else { break };
                let shapes = work.links.get(&row.id).copied().unwrap_or(0);
                if let Some(press) = self.external_data_line(ui, t, &layout, row, shapes, &selection) {
                    pressed = Some((row.id, press));
                }
            }
        });
        self.ui.external_data.grid.selected.insert(set.id(), selection);
        // The blank space under the last line, where a right click opens the row menu with no row selected. Only the space itself is registered, after the lines.
        let lines_end = list.top() + count as f32 * LINE_H - scrolled.state.unclamped_offset().y;
        let blank = ui.interact(
            Rect::from_min_max(pos2(list.left(), lines_end.clamp(list.top(), list.bottom())), list.max),
            ui.scope_id().with("external_data_blank"),
            Sense::click(),
        );
        // The headings stay at the top, and move sideways with the lines under them.
        let offset = scrolled.state.unclamped_offset().x;
        let heading_menu = self.external_data_headings(ui, t, headings, &layout.columns, offset, set.id());
        self.external_data_edges(ui, headings, &layout.columns, offset, set);
        if let Some((row, press)) = pressed {
            self.external_data_press(set, &work, row, press);
            ui.ctx().request_repaint();
        }
        // A right click opens a menu: on a row, on the blank space under the rows, or on a heading (`row_menu.rs`).
        let on_row = matches!(pressed, Some((_, Press::Context)));
        let on_blank = blank.interact_pointer_pos().filter(|_| blank.secondary_clicked());
        self.external_data_right_click(ui, set.id(), on_row, on_blank, heading_menu);
        self.external_data_menu(ui, t, set);
    }

    /// Where the grid has to be scrolled to for the row asked for to be in view, in the middle of the `height` the lines have, when this is its data set's turn.
    fn external_data_scroll_to(&mut self, set: &DataSet, work: &Work, height: f32) -> Option<f32> {
        let (wanted, row) = self.ui.external_data.grid.scroll_to?;
        if wanted != set.id() {
            return None;
        }
        self.ui.external_data.grid.scroll_to = None;
        let line = work.lines.iter().position(|&at| set.rows().get(at).is_some_and(|r| r.id == row))?;
        Some((line as f32 * LINE_H - (height - LINE_H) / 2.0).max(0.0))
    }

    /// One line: the link icon of a row linked to a shape, and a value in each column that shows. Gives what a press on it asks.
    fn external_data_line(&mut self, ui: &mut Ui, t: &Tokens, layout: &Layout<'_>, row: &Row, shapes: usize, selection: &Selection) -> Option<Press> {
        let (rect, resp) = ui.allocate_exact_size(vec2(layout.width.max(ui.available_width()), LINE_H), Sense::click_and_drag());
        let selected = selection.rows.contains(&row.id);
        if selected {
            ui.painter().rect_filled(rect, 0.0, t.accent_soft);
        } else if resp.hovered() {
            ui.painter().rect_filled(rect, 0.0, t.hover);
        }
        let pointer = resp.hover_pos();
        let link = Rect::from_min_size(rect.min, vec2(LINK_W, LINE_H));
        if shapes > 0 {
            icons::paint(ui.painter(), Rect::from_center_size(link.center(), Vec2::splat(LINK_ICON)), Icon::of(Base::Link), t, true);
            self.note(format!("externaldata.link.{}", row.id), link, true);
        }
        let cut = line_cells(ui, t, &layout.columns, row, link.right_top(), pointer);
        let tip = if shapes > 0 && pointer.is_some_and(|p| link.contains(p)) { Some(linked_words(shapes)) } else { cut };
        ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, t.separator));
        if selected && selection.focus == Some(row.id) {
            ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        resp.widget_info(|| line_info(&layout.columns, row, shapes, selected));
        self.note(format!("externaldata.line.{}", row.id), rect, true);
        let press = press_of(ui, &resp);
        if let Some(tip) = tip {
            resp.drawing_tip(tip);
        }
        press
    }

    /// The names of the columns over the lines, which are scrolled `offset` points to the left. A name cut short is whole in its tooltip. A left click on one arranges the rows by its
    /// column (census), as Arrange by does. Gives where a right click on a heading was, for its menu.
    fn external_data_headings(&mut self, ui: &mut Ui, t: &Tokens, headings: Rect, columns: &[Shown<'_>], offset: f32, set: u32) -> Option<Pos2> {
        let painter = ui.painter_at(headings);
        painter.rect_filled(headings, 0.0, t.panel_header_fill);
        let mut left = headings.left() - offset + LINK_W;
        let mut menu_at = None;
        painter.vline(left - 0.5, headings.y_range(), Stroke::new(1.0, t.separator));
        for shown in columns {
            let cell = Rect::from_min_size(pos2(left, headings.top()), vec2(shown.width, headings.height()));
            left = cell.right();
            painter.vline(left - 0.5, headings.y_range(), Stroke::new(1.0, t.separator));
            let seen = cell.intersect(headings);
            if !seen.is_positive() {
                continue;
            }
            let name = &*shown.column.display_name;
            let cut = cell_text(ui, &painter, cell, name, t.text_dim);
            let resp = ui.interact(seen, ui.scope_id().with(("external_data_heading", shown.at)), Sense::click());
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::ColumnHeader, true, name.chars().take(SHOWN_CHARS).collect::<String>()));
            self.note(format!("externaldata.heading.{}", shown.at), cell, true);
            if resp.secondary_clicked() {
                menu_at = resp.interact_pointer_pos();
            }
            // A left click arranges the rows by the column, as Arrange by does (census). A press on the grab zone of a heading's edge is the edge's, which is drawn after the
            // headings and senses the drag: no click reaches the heading at the end of a drag of a width, or from a click on the edge (pinned by a test).
            if resp.clicked() {
                let column = &*shown.column.identity;
                if let Err(e) = self.execute("window.externalDataArrange", &json!({"set": set, "column": column})) {
                    self.set_notice(&e.to_string());
                }
                ui.ctx().request_repaint();
            }
            if cut {
                resp.drawing_tip(whole(name));
            }
        }
        painter.hline(headings.x_range(), headings.bottom() - 0.5, Stroke::new(1.0, t.separator));
        menu_at
    }

    /// The right edge of each heading, which a drag makes the column wider or narrower with. The width follows the pointer, between 16 and 2,000 pixels, and letting go sends it.
    fn external_data_edges(&mut self, ui: &mut Ui, headings: Rect, columns: &[Shown<'_>], offset: f32, set: &DataSet) {
        let mut right = headings.left() - offset + LINK_W;
        let mut released = None;
        for shown in columns {
            right += shown.width;
            let edge = Rect::from_min_max(pos2(right - EDGE_GRAB, headings.top()), pos2(right + EDGE_GRAB, headings.bottom())).intersect(headings);
            if !edge.is_positive() {
                continue;
            }
            let resp = ui.interact(edge, ui.scope_id().with(("external_data_edge", shown.at)), Sense::drag());
            let name: String = shown.column.display_name.chars().take(SHOWN_CHARS).collect();
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::Splitter, true, format!("Width of {name}")));
            self.note(format!("externaldata.edge.{}", shown.at), edge, true);
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
            }
            let grid = &mut self.ui.external_data.grid;
            if resp.drag_started() {
                grid.resizing = Some(Resize { set: set.id(), at: shown.at, from: shown.width, to: shown.width });
            }
            let Some(mut resize) = grid.resizing.filter(|r| r.set == set.id() && r.at == shown.at) else { continue };
            if resp.dragged() || resp.drag_stopped() {
                let moved = ui.input(|i| i.pointer.press_origin().zip(i.pointer.latest_pos())).map(|(from, to)| to.x - from.x);
                // The frame that lets go may know no press origin any more: the width of the last frame stands.
                if let Some(moved) = moved.filter(|m| m.is_finite()) {
                    resize.to = (resize.from + moved).round().clamp(MIN_COLUMN_WIDTH as f32, MAX_COLUMN_WIDTH as f32);
                }
                grid.resizing = Some(resize);
                ui.ctx().request_repaint();
            }
            if resp.drag_stopped() {
                grid.resizing = None;
                released = Some((Arc::clone(&shown.column.identity), resize.to));
            }
        }
        // A drag that ended where no edge was drawn to see it end leaves nothing in hand.
        if !ui.input(|i| i.pointer.any_down()) {
            self.ui.external_data.grid.resizing = None;
        }
        // The same width is no step of Undo.
        if let Some((column, width)) = released
            && let Err(e) = self.execute("data.columns", &json!({"set": set.id(), "column": &*column, "width": width as u32}))
        {
            self.set_notice(&e.to_string());
        }
    }

    /// Selects as a press on the line of row `row` asks.
    fn external_data_press(&mut self, set: &DataSet, work: &Work, row: u32, press: Press) {
        let selection = self.ui.external_data.grid.selected.entry(set.id()).or_default();
        match press {
            Press::Only => selection.only(row),
            Press::Toggle => selection.toggle(row),
            Press::Run { add } => {
                let lines: Vec<u32> = work.lines.iter().filter_map(|&at| set.rows().get(at).map(|r| r.id)).collect();
                selection.run_to(&lines, row, add);
            }
            Press::Context => selection.context(row),
            Press::Drag => {
                // A drag that starts on a row that is not selected takes that row alone; one that starts on a selected row carries all of them, as the lines show them.
                if !selection.rows.contains(&row) {
                    selection.only(row);
                }
                let carried: Vec<u32> =
                    work.lines.iter().filter_map(|&at| set.rows().get(at)).map(|r| r.id).filter(|id| selection.rows.contains(id)).collect();
                self.ui.external_data.drag = Some(drag::RowDrag::new(set.id(), carried));
            }
        }
    }

    /// Whether the grid has the keyboard: the keys that act on the drawing then stand aside, and typing does nothing.
    pub(crate) fn external_data_keys_held(&self) -> bool {
        let grid = &self.ui.external_data.grid;
        grid.keys && grid.drawn && self.external_data_shown() && self.ui.backstage.is_none()
    }

    /// Who has the keyboard: a press in the grid gives it to the grid, from a ShapeSheet too, and a press elsewhere takes it away. Called when the window has been drawn.
    pub(crate) fn external_data_focus_update(&mut self, ctx: &egui::Context) {
        let area = self.ui.external_data.grid.area.take();
        self.ui.external_data.grid.drawn = area.is_some();
        let (pressed, at) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos()));
        let Some(at) = at.filter(|_| pressed) else { return };
        // A press on a popup (a menu over the window) is the popup's, whatever lies under it.
        if ctx.layer_id_at(at).is_some_and(|layer| layer.order == egui::Order::Foreground) {
            return;
        }
        let inside = area.is_some_and(|area| area.contains(at));
        self.ui.external_data.grid.keys = inside;
        if inside {
            self.ui.sheet.focus = false;
        }
    }

    /// Escape gives the keyboard back to the drawing. Called before the window's shortcuts and the drawing's keys.
    pub(crate) fn run_external_data_keys(&mut self, ctx: &egui::Context) {
        // Escape during a drag of rows cancels the drag, and the drawing's selection stays (`drag.rs`).
        if self.row_drag_escape(ctx) {
            return;
        }
        if !self.external_data_keys_held() || self.is_modal_open() || self.menu_open(ctx) {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.ui.external_data.grid.keys = false;
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows of the lines, top to bottom, as a grid arranged some way shows them.
    const LINES: [u32; 5] = [3, 1, 5, 2, 4];

    fn rows(s: &Selection) -> Vec<u32> {
        s.rows.iter().copied().collect()
    }

    #[test]
    fn a_click_takes_one_row_and_ctrl_click_adds_and_takes_away() {
        let mut s = Selection::default();
        s.only(1);
        s.only(2);
        assert_eq!((rows(&s), s.focus), (vec![2], Some(2)));
        s.toggle(4);
        assert_eq!((rows(&s), s.focus), (vec![2, 4], Some(4)));
        s.toggle(2);
        assert_eq!((rows(&s), s.focus), (vec![4], Some(2)), "taken out, and still the focus row");
    }

    #[test]
    fn shift_click_takes_the_run_from_the_focus_row_as_the_lines_show_it() {
        let mut s = Selection::default();
        s.only(1);
        s.run_to(&LINES, 2, false);
        assert_eq!((rows(&s), s.focus), (vec![1, 2, 5], Some(1)));
        // Another runs from the same row, upwards too.
        s.run_to(&LINES, 3, false);
        assert_eq!(rows(&s), [1, 3]);
        // With Ctrl the run joins what is selected.
        s.toggle(4);
        s.run_to(&LINES, 2, true);
        assert_eq!(rows(&s), [1, 2, 3, 4]);
        // With nothing to run from it is a click.
        let mut fresh = Selection::default();
        fresh.run_to(&LINES, 5, false);
        assert_eq!((rows(&fresh), fresh.focus), (vec![5], Some(5)));
    }

    #[test]
    fn a_right_click_keeps_a_selection_that_holds_the_row() {
        let mut s = Selection::default();
        s.only(1);
        s.toggle(3);
        s.context(1);
        assert_eq!((rows(&s), s.focus), (vec![1, 3], Some(1)));
        s.context(5);
        assert_eq!((rows(&s), s.focus), (vec![5], Some(5)));
    }
}
