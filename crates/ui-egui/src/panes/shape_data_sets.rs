//! The Shape Data Sets window: a task pane that lists the drawing's shape
//! data sets and gives them to shapes. The Shape Data window's right-click menu opens it (**Shape Data Sets...**), as `window.pane {pane: shape_data_sets}` does.
//!
//! **What it holds**, top to bottom: **Shape data sets in document**, one row a set with a check box; **Add...**, **Delete**, **Rename** and **Define...**; under **Apply to**, **Shapes selected in
//! drawing** and **Shapes selected in stencil**; **Remove existing data sets**; and **Apply**.
//!
//! **What is live**: Add... always; Delete, Rename and Define... for the set chosen (a click on its name; the first of the list until then), and greyed with no set at all; the two options,
//! Remove existing data sets and Apply once a set is ticked, and Apply only with a shape selected. Shapes selected in stencil stays greyed: DiaCraft's stencils cannot be edited, so no set
//! can be given to a stencil's shapes yet.
//!
//! **Every change is a command.** Add... runs `window.addShapeDataSet`, Delete `window.deleteShapeDataSet` and Define... `window.defineShapeData {set}`, which open the dialogs
//! (`set_dialogs.rs`, `shape_data.rs`). Rename turns the row's name into a box, and Enter or leaving the box sends one `shapedata.set_rename` (Escape sends nothing). Apply sends one
//! `shapedata.set_apply` for every set ticked and every shape selected; when a shape selected has `LockCustProp` on the engine refuses the whole call and the window shows the message **Shape Data definitions are
//! protected** (`data_set_dialogs.rs`), as Delete does. What is ticked and chosen, and the box Remove existing data sets, are the pane's own view state.
//!
//! The names of the sets are read from the drawing once a revision (`DataCache` of the Shape Data window does the same for a shape's fields).

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_engine::doc::MAX_SET_NAME_CHARS;
use diacraft_engine::draw::shapedata_sets::apply_is_protected;
use egui::text::CCursorRange;
use egui::{Align2, CornerRadius, Id, Key, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::insert_links::heading;
use crate::shape_data::words;
use crate::theme::{self, Tokens, size};

/// The height of a set's row, and of the list before it scrolls.
const ROW_H: f32 = 22.0;
const LIST_H: f32 = 7.0 * ROW_H;

/// What the pane keeps between frames.
#[derive(Default)]
pub struct SetsState {
    /// The drawing and revision the names were read for.
    key: Option<(u64, u64)>,
    /// The names of the drawing's sets, in the order it lists them.
    names: Arc<Vec<Arc<str>>>,
    /// The set Delete, Rename and Define... act on: `None` is the first of the list.
    pub(crate) chosen: Option<String>,
    /// The sets ticked for Apply.
    ticked: BTreeSet<String>,
    /// Remove existing data sets.
    remove_existing: bool,
    /// The name being typed over a row.
    renaming: Option<Renaming>,
    /// What was refused last, said under the buttons.
    error: Option<String>,
}

/// A name being typed in a row.
struct Renaming {
    from: String,
    text: String,
    /// The box has just opened, or was just refused: the whole name is selected.
    fresh: bool,
}

/// The id of the box a set is renamed in.
fn rename_box_id() -> Id {
    Id::unique("shape_data_set_rename")
}

impl DiacraftApp {
    /// The names of the drawing's sets, read when the drawing or its revision is not the last read's. A set that went away is neither chosen nor ticked.
    pub(crate) fn data_set_names(&mut self) -> Arc<Vec<Arc<str>>> {
        let key = (self.ui.generation, self.session.revision());
        if self.ui.panes.sets.key != Some(key) {
            let names: Arc<Vec<Arc<str>>> =
                Arc::new(self.session.document().map(|doc| doc.shape_data_sets.sets.iter().map(|s| s.name.clone()).collect()).unwrap_or_default());
            let have: BTreeSet<&str> = names.iter().map(|n| &**n).collect();
            let state = &mut self.ui.panes.sets;
            state.ticked.retain(|n| have.contains(n.as_str()));
            if state.chosen.as_deref().is_some_and(|n| !have.contains(n)) {
                state.chosen = None;
            }
            if state.renaming.as_ref().is_some_and(|r| !have.contains(r.from.as_str())) {
                state.renaming = None;
            }
            state.key = Some(key);
            state.names = names.clone();
        }
        self.ui.panes.sets.names.clone()
    }

    /// The window state's word for the pane: what is chosen and ticked.
    pub(crate) fn data_sets_pane_state(&self) -> Value {
        let state = &self.ui.panes.sets;
        json!({
            "chosen": state.chosen,
            "ticked": state.ticked.iter().collect::<Vec<_>>(),
            "removeExisting": state.remove_existing,
            "error": state.error,
        })
    }

    /// A drawing replaced the open one: nothing of the old one's sets is kept.
    pub(super) fn forget_data_sets_pane(&mut self) {
        self.ui.panes.sets = SetsState::default();
    }

    pub(super) fn shape_data_sets_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let names = self.data_set_names();
        let chosen: Option<Arc<str>> =
            self.ui.panes.sets.chosen.as_deref().and_then(|c| names.iter().find(|n| &***n == c)).or_else(|| names.first()).cloned();
        heading(ui, t, "Shape data sets in document");
        self.data_sets_list(ui, t, &names, chosen.as_deref());
        ui.add_space(6.0);
        self.data_sets_buttons(ui, chosen.as_deref());
        if let Some(error) = self.ui.panes.sets.error.clone() {
            ui.add_space(4.0);
            let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            self.note("pane.sets.error", said.rect, true);
        }
        ui.add_space(10.0);
        self.data_sets_apply_block(ui, t, &names);
    }

    /// The list: a box of one row a set.
    fn data_sets_list(&mut self, ui: &mut Ui, t: &Tokens, names: &[Arc<str>], chosen: Option<&str>) {
        egui::Frame::new()
            .fill(t.input_fill)
            .stroke(Stroke::new(1.0, t.input_border))
            .corner_radius(CornerRadius::same(3))
            .inner_margin(egui::Margin::same(3))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if names.is_empty() {
                    let none = "This drawing has no shape data sets. Add... makes one.";
                    ui.add(egui::Label::new(RichText::new(none).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                    return;
                }
                egui::ScrollArea::vertical().id_salt("shape_data_sets_list").max_height(LIST_H).auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (at, name) in names.iter().enumerate() {
                        self.data_set_row(ui, t, at, name, chosen == Some(&**name));
                    }
                });
            });
    }

    /// One set: its check box and its name, which a click chooses.
    fn data_set_row(&mut self, ui: &mut Ui, t: &Tokens, at: usize, name: &str, chosen: bool) {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        let tick = Rect::from_min_size(row.min + vec2(2.0, 2.0), vec2(18.0, 18.0));
        let rest = Rect::from_min_max(pos2(tick.right() + 4.0, row.top()), row.max);
        let mut on = self.ui.panes.sets.ticked.contains(name);
        let check = ui.put(tick, egui::Checkbox::without_text(&mut on));
        check.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, name));
        self.note(format!("pane.sets.tick.{at}"), tick, true);
        if check.changed() {
            if on {
                self.ui.panes.sets.ticked.insert(name.to_owned());
            } else {
                self.ui.panes.sets.ticked.remove(name);
            }
        }
        if self.ui.panes.sets.renaming.as_ref().is_some_and(|r| r.from == name) {
            self.data_set_rename_box(ui, t, rest);
            return;
        }
        let resp = ui.interact(rest, ui.scope_id().with(("shape_data_set", at)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, chosen, name));
        let painter = ui.painter_at(rest);
        if chosen {
            painter.rect_filled(rest, CornerRadius::same(3), t.accent_soft);
        } else if resp.hovered() {
            painter.rect_filled(rest, CornerRadius::same(3), t.hover);
        }
        if resp.has_focus() {
            painter.rect_stroke(rest.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        painter.text(pos2(rest.left() + 6.0, rest.center().y), Align2::LEFT_CENTER, name, theme::font(size::LABEL), t.text);
        self.note(format!("pane.sets.row.{at}"), rest, true);
        if resp.screen_tip(name).clicked() {
            self.ui.panes.sets.chosen = Some(name.to_owned());
            self.ui.panes.sets.error = None;
        }
    }

    /// The box a set's name is typed in, over its row. Enter or a click away keeps the name (`shapedata.set_rename`), Escape leaves it as it was.
    fn data_set_rename_box(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let field = rename_box_id();
        let ctx = ui.ctx().clone();
        let Some(renaming) = self.ui.panes.sets.renaming.as_mut() else { return };
        if ctx.memory(|m| m.focused()) != Some(field) {
            ctx.memory_mut(|m| m.request_focus(field));
        }
        if renaming.fresh {
            let mut state = egui::text_edit::TextEditState::load(&ctx, field).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::select_all_str(&renaming.text)));
            state.store(&ctx, field);
            renaming.fresh = false;
        }
        let out = ui.put(
            area,
            TextEdit::singleline(&mut renaming.text)
                .id(field)
                .font(theme::font(size::LABEL))
                .text_color(t.text)
                .char_limit(MAX_SET_NAME_CHARS)
                .desired_width(area.width()),
        );
        out.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Shape data set name"));
        // Escape is the box's. Without this egui takes the focus from the box as the frame begins, and the drawing, whose keys run before the panes are
        // drawn, takes the Escape to clear the selection.
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(field, egui::EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: true })
        });
        let (escape, enter) = ui.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter)));
        self.note("pane.sets.rename_box", area, true);
        if escape {
            self.ui.panes.sets.renaming = None;
            self.ui.panes.sets.error = None;
        } else if enter || out.lost_focus() {
            self.rename_data_set(enter);
        }
    }

    /// Sends the name typed. A refusal is said under the buttons, and the box stays when Enter was pressed, to be put right.
    fn rename_data_set(&mut self, entered: bool) {
        let Some(renaming) = self.ui.panes.sets.renaming.take() else { return };
        if renaming.text.trim() == renaming.from {
            self.ui.panes.sets.error = None;
            return;
        }
        match self.execute("shapedata.set_rename", &json!({"name": renaming.from, "to": renaming.text})) {
            Ok(answer) => {
                let now = answer.get("name").and_then(Value::as_str).unwrap_or(&renaming.text).to_owned();
                let state = &mut self.ui.panes.sets;
                if state.ticked.remove(&renaming.from) {
                    state.ticked.insert(now.clone());
                }
                state.chosen = Some(now);
                state.error = None;
            }
            Err(e) => {
                self.ui.panes.sets.error = Some(words(&e));
                if entered {
                    self.ui.panes.sets.renaming = Some(Renaming { fresh: true, ..renaming });
                }
            }
        }
    }

    fn data_sets_button(&mut self, ui: &mut Ui, key: &'static str, label: &str, enabled: bool) -> bool {
        let button = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
        self.note(key, button.rect, enabled);
        button.clicked()
    }

    /// Add..., Delete, Rename and Define..., which act on the set chosen.
    fn data_sets_buttons(&mut self, ui: &mut Ui, chosen: Option<&str>) {
        let add = self.command_enabled("window.addShapeDataSet").is_ok();
        let delete = chosen.is_some() && self.command_enabled("window.deleteShapeDataSet").is_ok();
        let rename = chosen.is_some() && self.command_enabled("shapedata.set_rename").is_ok();
        let define = chosen.is_some() && self.command_enabled("shapedata.set_define").is_ok();
        ui.horizontal_wrapped(|ui| {
            if self.data_sets_button(ui, "pane.sets.add", "Add...", add) {
                let _ = self.execute("window.addShapeDataSet", &json!({}));
            }
            if self.data_sets_button(ui, "pane.sets.delete", "Delete", delete)
                && let Some(name) = chosen
            {
                let _ = self.execute("window.deleteShapeDataSet", &json!({ "name": name }));
            }
            if self.data_sets_button(ui, "pane.sets.rename", "Rename", rename)
                && let Some(name) = chosen
            {
                self.ui.panes.sets.chosen = Some(name.to_owned());
                self.ui.panes.sets.renaming = Some(Renaming { from: name.to_owned(), text: name.to_owned(), fresh: true });
                self.ui.panes.sets.error = None;
                // The box is drawn above the button, in the next frame.
                ui.ctx().request_repaint();
            }
            if self.data_sets_button(ui, "pane.sets.define", "Define...", define)
                && let Some(name) = chosen
            {
                let _ = self.execute("window.defineShapeData", &json!({ "set": name }));
            }
        });
    }

    /// Apply to, Remove existing data sets and Apply.
    fn data_sets_apply_block(&mut self, ui: &mut Ui, t: &Tokens, names: &[Arc<str>]) {
        let ticked = !self.ui.panes.sets.ticked.is_empty();
        let option = |text: &str| RichText::new(text).font(theme::font(size::LABEL)).color(t.text);
        heading(ui, t, "Apply to");
        let drawing = ui.add_enabled(ticked, egui::RadioButton::new(true, option("Shapes selected in drawing")));
        self.note("pane.sets.to_drawing", drawing.rect, ticked);
        let stencil = ui.add_enabled(false, egui::RadioButton::new(false, option("Shapes selected in stencil")));
        self.note("pane.sets.to_stencil", stencil.rect, false);
        stencil.disabled_screen_tip("DiaCraft cannot edit a stencil's shapes yet");
        ui.add_space(4.0);
        let remove = ui.add_enabled(ticked, egui::Checkbox::new(&mut self.ui.panes.sets.remove_existing, option("Remove existing data sets")));
        self.note("pane.sets.remove_existing", remove.rect, ticked);
        ui.add_space(8.0);
        let target = self.selection_here();
        let can = ticked && target.is_some() && self.command_enabled("shapedata.set_apply").is_ok();
        let pressed = self.data_sets_button(ui, "pane.sets.apply", "Apply", can);
        if ticked && target.is_none() {
            ui.add_space(2.0);
            let hint = "Select shapes in the drawing to apply the sets to them.";
            ui.add(egui::Label::new(RichText::new(hint).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        }
        if pressed && let Some((page, ids)) = target {
            self.apply_data_sets(names, page, &ids);
        }
    }

    /// One `shapedata.set_apply` for the sets ticked, in the order the drawing lists them.
    fn apply_data_sets(&mut self, names: &[Arc<str>], page: u32, ids: &[u32]) {
        let sets: Vec<&str> = names.iter().map(|n| &**n).filter(|n| self.ui.panes.sets.ticked.contains(*n)).collect();
        let params = json!({"sets": sets, "ids": ids, "page": page, "remove_existing": self.ui.panes.sets.remove_existing});
        match self.execute("shapedata.set_apply", &params) {
            Ok(answer) => {
                self.ui.panes.sets.error = None;
                let notes: Vec<&str> =
                    answer.get("notes").and_then(Value::as_array).map(|n| n.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
                if !notes.is_empty() {
                    self.set_notice(&notes.join(" "));
                }
            }
            Err(e) => {
                // A shape named whose `LockCustProp` is on refused the whole call: the message of that, as Delete shows it, in place of a line under the buttons.
                let protected = self.session.document().is_some_and(|doc| apply_is_protected(doc, page, ids).unwrap_or(false));
                if protected {
                    self.ui.panes.sets.error = None;
                    self.ui.shape_data.set_protected = true;
                } else {
                    self.ui.panes.sets.error = Some(words(&e));
                }
            }
        }
    }
}
