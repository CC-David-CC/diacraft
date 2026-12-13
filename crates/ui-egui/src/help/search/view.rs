//! Drawing the title bar's search box, its magnifier, its list and the side lists.

use egui::accesskit::Role;
use egui::{
    Align2, Area, Context, CornerRadius, Event, Frame, Id, Order, Rect, Sense, Stroke, StrokeKind, SurrenderFocusOn, TextEdit, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};

use diacraft_help::MAX_QUERY_CHARS;

use super::super::candidates::{self, What};
use super::{How, NOTHING_RECENT, Row, RowKind, RowTarget, box_id, capital, filter, items};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::icons::{self, Base, Icon};
use crate::ribbon::controls::{ctl_enabled, reason_of};
use crate::ribbon::spec::Ctl;
use crate::theme::{self, Tokens, size};
use crate::widgets;

const ROW_H: f32 = 28.0;
const LIST_W: f32 = 380.0;
const SIDE_W: f32 = 250.0;

impl DiacraftApp {
    // -------------------------------------------------------------------------------------------- drawing

    /// The title bar's magnifier, for a box that is collapsed or a window too narrow for it: a click opens the whole box over the bar.
    pub(crate) fn search_magnifier(&mut self, ui: &mut Ui, t: &Tokens, r: Rect) {
        let resp = ui.interact(r, ui.scope_id().with("title_magnifier"), Sense::click());
        widgets::name_button(&resp, true, "Search");
        widgets::paint_button_bg(ui, r, &resp, true, self.ui.search.expanded, t, 4);
        icons::paint(ui.painter(), r.shrink(6.0), Icon::of(Base::Magnifier), t, true);
        self.note("titlebar.magnifier", r, true);
        if resp.menu_tip("Search").clicked() {
            self.search_open();
        }
    }

    /// The name the box is drawn under, or the magnifier's while the title bar shows that in its place.
    pub(crate) fn search_element(&self) -> &'static str {
        if self.ui.search.compact && !self.ui.search.expanded { "titlebar.magnifier" } else { "titlebar.search" }
    }

    /// Whether the whole box shows over the title bar, from the magnifier.
    pub(crate) fn search_expanded(&self) -> bool {
        self.ui.search.expanded
    }

    /// Notes whether the title bar draws the box or its magnifier.
    pub(crate) fn search_compact(&mut self, compact: bool, covers: Rect) {
        self.ui.search.compact = compact;
        self.ui.search.covers = Some(covers);
        self.ui.search.lists.clear();
    }

    /// The box in `r`, and under it the list while it is open.
    pub(crate) fn search_box(&mut self, ui: &mut Ui, t: &Tokens, r: Rect) {
        let id = box_id();
        if std::mem::take(&mut self.ui.search.want_focus) {
            ui.memory_mut(|m| m.request_focus_with_filter(id, filter()));
        }
        // egui takes the focus from a box on a click anywhere else, which here includes the rows of the box's own list: a press outside the box and its lists is
        // judged below instead.
        ui.memory_mut(|m| m.set_focus_surrender(id, SurrenderFocusOn::Never));
        // The frame and the magnifier; the border takes the accent while the box has the keyboard.
        widgets::paint_input(ui, r, "", true, t, true);
        if ui.memory(|m| m.focused()) == Some(id) {
            ui.painter().rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        let inner = Rect::from_min_max(pos2(r.left() + 26.0, r.top() + 2.0), pos2(r.right() - 6.0, r.bottom() - 2.0));
        let resp = ui
            .scope_builder(UiBuilder::new().max_rect(inner), |ui| {
                ui.set_clip_rect(inner);
                ui.add(
                    TextEdit::singleline(&mut self.ui.search.text)
                        .id(id)
                        .frame(Frame::NONE)
                        .hint_text("Search")
                        .font(theme::font(size::LABEL))
                        .text_color(t.text)
                        .desired_width(inner.width())
                        .char_limit(MAX_QUERY_CHARS)
                        .return_key(None)
                        .event_filter(filter()),
                )
            })
            .inner;
        self.note("titlebar.search", r, true);
        self.ui.search.covers = Some(self.ui.search.covers.map_or(r, |c| c.union(r)));
        if resp.changed() {
            self.ui.search.open = true;
            self.ui.search.reached = None;
            self.ui.search.side.clear();
        }
        let has = resp.has_focus();
        if (resp.clicked() || resp.gained_focus()) && !self.ui.search.open {
            self.ui.search.open = true;
            self.ui.search.expanded = true;
        }
        // The keyboard went elsewhere (a click, a dialog): the list goes and the box shrinks.
        if self.ui.search.focused && !has && !self.ui.search.want_focus {
            self.ui.search.open = false;
            self.ui.search.reached = None;
            self.ui.search.side.clear();
            self.ui.search.expanded = false;
        }
        self.ui.search.focused = has;
        let rows = if self.ui.search.open { self.search_rows(Some(ui.ctx())) } else { Vec::new() };
        if self.ui.search.reached.is_some_and(|n| n >= rows.len()) {
            self.ui.search.reached = None;
        }
        let active = self.ui.search.open.then(|| self.active_node(&rows)).flatten();
        let count = rows.len();
        resp.widget_info(|| WidgetInfo::labeled(Role::EditableComboBox, true, "Search"));
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(Role::EditableComboBox);
            node.set_label("Search");
            node.set_expanded(self.ui.search.open);
            if self.ui.search.open {
                node.set_description(if count == 1 { "1 result".to_owned() } else { format!("{count} results") });
            }
            if let Some(active) = active {
                node.set_active_descendant(active);
            }
        });
        if self.ui.search.open {
            self.search_list(ui.ctx(), t, r, rows);
        }
        if has {
            self.close_on_press_outside(ui.ctx());
        }
    }

    /// The accessibility node of the row reached, which is drawn after the box in the same frame.
    fn active_node(&self, rows: &[Row]) -> Option<egui::accesskit::NodeId> {
        if let Some((depth, level)) = self.ui.search.side.iter().enumerate().next_back() {
            return level.reached.map(|n| side_row_id(depth, n).accesskit_id());
        }
        self.ui.search.reached.filter(|n| *n < rows.len()).map(|n| row_id(n).accesskit_id())
    }

    fn search_list(&mut self, ctx: &Context, t: &Tokens, below: Rect, rows: Vec<Row>) {
        let screen = ctx.content_rect();
        let width = LIST_W.max(below.width()).min(screen.width() - 8.0);
        let left = below.left().min(screen.right() - width - 4.0).max(screen.left() + 4.0);
        let at = pos2(left, below.bottom() + 3.0);
        let mut chosen: Option<(usize, How)> = None;
        let mut tops: Vec<Rect> = Vec::new();
        self.ui.search.hovered = None;
        let area = Area::new(Id::unique("title_search_list")).order(Order::Foreground).fixed_pos(at).fade_in(false).show(ctx, |ui| {
            Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(width - 14.0);
                if rows.is_empty() {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
                    ui.painter().text(
                        pos2(rect.left() + 8.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        NOTHING_RECENT,
                        theme::font(size::LABEL),
                        t.text_dim,
                    );
                }
                for (n, row) in rows.iter().enumerate() {
                    let (rect, how) = self.search_row(ui, t, n, row);
                    tops.push(rect);
                    if let Some(how) = how {
                        chosen = Some((n, how));
                    }
                }
            });
        });
        let list = area.response.rect;
        self.note("search.list", list, true);
        self.ui.search.lists.push(list);
        let reached = self.ui.search.reached;
        if let Some(level) = self.ui.search.side.first().copied()
            && let Some(parent) = reached.or_else(|| rows.iter().position(|r| row_ctl(r).is_some_and(|c| std::ptr::eq(c, level.ctl))))
            && let Some(beside) = tops.get(parent)
        {
            self.side_lists(ctx, t, list, *beside);
        }
        if let Some((n, how)) = chosen
            && let Some(row) = rows.get(n)
        {
            if matches!(how, How::Chevron | How::Click) {
                self.ui.search.reached = Some(n);
            }
            self.activate(ctx, row.clone(), how);
        }
    }

    /// One row: its place on the screen, and how it was chosen.
    fn search_row(&mut self, ui: &mut Ui, t: &Tokens, n: usize, row: &Row) -> (Rect, Option<How>) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        let resp = ui.interact(rect, row_id(n), Sense::click());
        let reached = self.ui.search.reached == Some(n) && self.ui.search.side.is_empty();
        if resp.hovered() {
            self.ui.search.hovered = Some(n);
        }
        if reached || resp.hovered() {
            ui.painter().rect_filled(rect, CornerRadius::same(3), t.hover);
        }
        if reached {
            ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        paint_row(ui, t, rect, row);
        self.note(format!("search.row.{n}"), rect, row.enabled);
        let tip = row_tip(row);
        resp.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, row.enabled, &row.label));
        let resp = if tip.is_empty() { resp } else { resp.menu_tip(&tip) };
        let said = describe(row);
        ui.ctx().accesskit_node_builder(row_id(n), |node| node.set_description(said));
        let how = resp.clicked().then(|| {
            let on_chevron = row.kind == RowKind::Menu && resp.interact_pointer_pos().is_some_and(|p| p.x >= rect.right() - 24.0);
            if on_chevron { How::Chevron } else { How::Click }
        });
        (rect, how)
    }

    /// The side lists of the menus open under the row `beside`, each next to the one before.
    fn side_lists(&mut self, ctx: &Context, t: &Tokens, list: Rect, beside: Rect) {
        let screen = ctx.content_rect();
        let (mut edge, mut top) = (list.right(), beside.top() - 6.0);
        let levels = self.ui.search.side.clone();
        let mut chosen: Option<(&'static Ctl, How, usize)> = None;
        for (depth, level) in levels.into_iter().enumerate() {
            // To the right where there is room, else to the left of the list.
            let x = if edge + SIDE_W + 4.0 <= screen.right() { edge + 2.0 } else { (list.left() - SIDE_W - 2.0).max(screen.left() + 4.0) };
            let mut rects = Vec::new();
            let area =
                Area::new(Id::unique(("title_search_side", depth))).order(Order::Foreground).fixed_pos(pos2(x, top)).fade_in(false).show(ctx, |ui| {
                    Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_width(SIDE_W - 14.0);
                        for (n, item) in items(level.ctl).enumerate() {
                            let enabled = ctl_enabled(self, item);
                            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
                            let resp = ui.interact(rect, side_row_id(depth, n), Sense::click());
                            if level.reached == Some(n) || resp.hovered() {
                                ui.painter().rect_filled(rect, CornerRadius::same(3), t.hover);
                            }
                            if level.reached == Some(n) {
                                ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
                            }
                            let colour = if enabled { t.text } else { t.text_disabled };
                            icons::paint(
                                ui.painter(),
                                Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(16.0, 16.0)),
                                item.icon,
                                t,
                                enabled,
                            );
                            let clip = Rect::from_min_max(rect.min, pos2(rect.right() - 20.0, rect.bottom()));
                            ui.painter().with_clip_rect(clip).text(
                                pos2(rect.left() + 30.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                item.label,
                                theme::font(size::LABEL),
                                colour,
                            );
                            if !item.items.is_empty() {
                                icons::chevron(ui.painter(), pos2(rect.right() - 10.0, rect.center().y), 2.5, colour);
                            }
                            self.note(format!("search.side.{depth}.{n}"), rect, enabled);
                            resp.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, enabled, item.label));
                            let resp = match (enabled, reason_of(self, item)) {
                                (false, Some(reason)) => resp.menu_tip(capital(&reason)),
                                _ => resp,
                            };
                            if resp.clicked() {
                                let on_chevron = !item.items.is_empty() && resp.interact_pointer_pos().is_some_and(|p| p.x >= rect.right() - 24.0);
                                chosen = Some((item, if on_chevron { How::Chevron } else { How::Click }, depth));
                            }
                            rects.push(rect);
                        }
                    });
                });
            let drawn = area.response.rect;
            self.ui.search.lists.push(drawn);
            edge = drawn.right();
            if let Some(next) = level.reached.and_then(|n| rects.get(n)) {
                top = next.top() - 6.0;
            }
        }
        if let Some((item, how, depth)) = chosen {
            // The click is the level's it is in.
            self.ui.search.side.truncate(depth + 1);
            self.activate_item(ctx, item, how);
        }
    }

    /// A press outside the box and its lists closes the list, runs nothing and lets go of the keyboard.
    fn close_on_press_outside(&mut self, ctx: &Context) {
        let (pressed, at) =
            ctx.input(|i| (i.events.iter().any(|e| matches!(e, Event::PointerButton { pressed: true, .. })), i.pointer.interact_pos()));
        if pressed
            && let Some(at) = at
            && !self.search_covers(at)
        {
            self.ui.search.open = false;
            self.ui.search.reached = None;
            self.ui.search.side.clear();
            self.ui.search.expanded = false;
            self.ui.search.focused = false;
            self.ui.search.returns_to = None;
            ctx.memory_mut(|m| m.surrender_focus(box_id()));
            ctx.request_repaint();
        }
    }
}

fn row_id(n: usize) -> Id {
    Id::unique(("title_search_row", n))
}

fn side_row_id(depth: usize, n: usize) -> Id {
    Id::unique(("title_search_side_row", depth, n))
}

fn row_ctl(row: &Row) -> Option<&'static Ctl> {
    match row.target {
        RowTarget::Candidate(index) => match candidates::all().get(index)?.what {
            What::Control { ctl, .. } => Some(ctl),
            What::Command(_) => None,
        },
        _ => None,
    }
}

/// A row's icon, label, place, key and, for a menu, chevron.
fn paint_row(ui: &Ui, t: &Tokens, rect: Rect, row: &Row) {
    let colour = if row.enabled { t.text } else { t.text_disabled };
    let weak = if row.enabled { t.text_dim } else { t.text_disabled };
    if let Some(icon) = row.icon {
        icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), Vec2::splat(16.0)), icon, t, row.enabled);
    }
    let mut right = rect.right() - 8.0;
    if row.kind == RowKind::Menu {
        icons::chevron(ui.painter(), pos2(right - 3.0, rect.center().y), 2.5, colour);
        right -= 16.0;
    }
    if let Some(key) = &row.key {
        let drawn = ui.painter().text(pos2(right, rect.center().y), Align2::RIGHT_CENTER, key, theme::font(size::GROUP), weak);
        right = drawn.left() - 8.0;
    }
    let x = rect.left() + 30.0;
    let clip = Rect::from_min_max(pos2(x, rect.top()), pos2(right.max(x), rect.bottom()));
    let painter = ui.painter().with_clip_rect(clip);
    let label = painter.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, &row.label, theme::font(size::LABEL), colour);
    if !row.place.is_empty() {
        painter.text(pos2(label.right() + 10.0, rect.center().y), Align2::LEFT_CENTER, &row.place, theme::font(size::GROUP), weak);
    }
}

/// A row's tip: why it cannot run, then what it does.
fn row_tip(row: &Row) -> String {
    match (&row.reason, row.about) {
        (Some(reason), Some(about)) => format!("{reason}\n\n{about}"),
        (Some(reason), None) => reason.clone(),
        (None, about) => about.unwrap_or_default().to_owned(),
    }
}

/// What a screen reader hears of a row beside its label: its kind, and why it cannot run.
fn describe(row: &Row) -> String {
    let mut said = row.kind.word().to_owned();
    for part in [row.reason.as_deref(), Some(row.place.as_str()).filter(|p| !p.is_empty())].into_iter().flatten() {
        said.push_str(", ");
        said.push_str(part);
    }
    said
}
