//! The Protection dialog (owner ruling 2026-11-30: a person can set the Protection locks): Developer › Shape Design › Protection.
//!
//! **What it shows.** Under a **Protect** heading, the 19 boxes the census saw, in the dialog's own order (census): the left column holds Width, Height, Aspect
//! ratio, X position, Y position, Rotation, Begin point, End point and From replacement, and the right column Text, Format, From selection, From deletion, From group
//! formatting, From theme colors, From theme effects, From theme connectors, From theme fonts and From theme index (the older list lacks From replacement); and the
//! buttons **All** (tick every box) and **None** (clear every box). The six locks with no box (`LockCalcWH`, `LockCrop`, `LockCustProp`, `LockGroup`, `LockVariation`,
//! `LockVtxEdit`) are left as they are, so None does not clear them. The boxes stand in the reference's two columns when the dialog is wide enough, and in one
//! (the left column, then the right) when it is not (ours). [`Lock::ALL`] and the commands' answers keep their own order; only the dialog's order is this one.
//!
//! **What a box says.** It opens on the selection: the engine's `shape.protection` reads each lock of each shape, and a box is ticked when every shape selected has the lock,
//! clear when none has it, and **mixed** (a dash) when they differ. A press on a mixed box ticks it.
//!
//! **What OK does.** It sends one `shape.protect` with the boxes the person changed from what they showed, and nothing else: one undo step, "Protection", and none when
//! nothing changed. Cancel and Escape write nothing; Enter is OK. A lock the engine keeps because its formula is guarded is said on the status bar.

use diacraft_engine::draw::protection::Lock;
use diacraft_engine::json_object;
use diacraft_engine::{EngineError, Result};
use egui::{Context, CornerRadius, Id, Key, Modifiers, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::format::Pressed;
use crate::theme::{self, Tokens, size};

/// How many boxes the dialog has.
const BOXES: usize = Lock::BOXES;

/// How many boxes the first column holds: the reference's left column (census), the left column's locks of [`ORDER`].
const FIRST_COLUMN: usize = 9;

/// The dialog's own order of the boxes, the reference's two columns read top to bottom (census): the left column's nine, then the right column's ten. Only the
/// dialog shows this order; [`Lock::ALL`] and the commands' answers keep theirs.
const ORDER: [Lock; BOXES] = [
    Lock::Width,
    Lock::Height,
    Lock::Aspect,
    Lock::MoveX,
    Lock::MoveY,
    Lock::Rotate,
    Lock::Begin,
    Lock::End,
    Lock::Replace,
    Lock::TextEdit,
    Lock::Format,
    Lock::Select,
    Lock::Delete,
    Lock::FromGroupFormat,
    Lock::ThemeColors,
    Lock::ThemeEffects,
    Lock::ThemeConnectors,
    Lock::ThemeFonts,
    Lock::ThemeIndex,
];

/// The height of a box's row, in points.
const ROW_H: f32 = 24.0;

/// The least width, in points, at which the boxes stand in two columns.
const TWO_COLUMNS_FROM: f32 = 400.0;

/// The Protection dialog while it is open.
#[derive(Clone, Debug)]
pub struct ProtectionDialog {
    /// The shapes it was opened on, and their page.
    ids: Vec<u32>,
    page: u32,
    /// What each box showed when it opened, in the order of [`Lock::boxed`].
    start: [Pressed; BOXES],
    /// What the person made of each box: `None` is left as it showed.
    draft: [Option<bool>; BOXES],
    /// What the engine said when OK failed.
    error: Option<String>,
}

impl ProtectionDialog {
    /// What box `i` shows now.
    fn shown(&self, i: usize) -> Pressed {
        match self.draft.get(i).copied().flatten() {
            Some(true) => Pressed::On,
            Some(false) => Pressed::Off,
            None => self.start.get(i).copied().unwrap_or(Pressed::Off),
        }
    }

    /// The `locks` of the `shape.protect` OK sends: each box whose draft differs from what it showed.
    fn changed(&self) -> Map<String, Value> {
        Lock::boxed()
            .iter()
            .enumerate()
            .filter_map(|(i, lock)| {
                let on = self.draft.get(i).copied().flatten()?;
                let start = self.start.get(i).copied().unwrap_or(Pressed::Off);
                let same = matches!((start, on), (Pressed::On, true) | (Pressed::Off, false));
                (!same).then(|| (lock.word().to_owned(), json!(on)))
            })
            .collect()
    }
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Choice {
    ok: bool,
    cancel: bool,
}

fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

/// What the locks of the shapes say of each box: ticked when every shape has the lock, clear when none has it, mixed when they differ.
fn fold(shapes: &[Value]) -> [Pressed; BOXES] {
    let mut out = [Pressed::Off; BOXES];
    for (i, lock) in Lock::boxed().iter().enumerate() {
        let mut on = 0usize;
        let mut off = 0usize;
        for shape in shapes {
            match shape.get("locks").and_then(|l| l.get(lock.word())).and_then(Value::as_bool) {
                Some(true) => on += 1,
                _ => off += 1,
            }
        }
        if let Some(slot) = out.get_mut(i) {
            *slot = match (on, off) {
                (0, _) => Pressed::Off,
                (_, 0) => Pressed::On,
                _ => Pressed::Part,
            };
        }
    }
    out
}

fn word_of(state: Pressed) -> Value {
    match state {
        Pressed::On => json!(true),
        Pressed::Off => json!(false),
        Pressed::Part => json!("mixed"),
    }
}

impl DiacraftApp {
    /// The dialog for the window state and tests: `null` when it is closed, else the shapes and what each box shows (`true`, `false` or `"mixed"`).
    pub(crate) fn protection_state(&self) -> Value {
        let Some(d) = &self.ui.protection else { return Value::Null };
        let locks = json_object(Lock::boxed().iter().enumerate().map(|(i, lock)| (lock.word().to_owned(), word_of(d.shown(i)))));
        json!({"ids": d.ids, "page": d.page, "locks": locks, "error": d.error})
    }

    /// Opens the dialog on the shapes selected, each box showing what their locks say (`shape.protection`). An open dialog stays as it is.
    pub(crate) fn open_protection(&mut self) -> Result<()> {
        const ID: &str = "window.protection";
        if self.ui.protection.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let ids: Vec<u32> = self.ui.edit.selection().to_vec();
        if ids.is_empty() {
            return Err(EngineError::Disabled { cmd: ID.to_owned(), reason: "nothing is selected".to_owned() });
        }
        let answer = self.execute("shape.protection", &json!({"ids": ids, "page": page}))?;
        let shapes = answer.get("shapes").and_then(Value::as_array).cloned().unwrap_or_default();
        self.ui.protection = Some(ProtectionDialog { ids, page, start: fold(&shapes), draft: [None; BOXES], error: None });
        Ok(())
    }

    pub(crate) fn close_protection(&mut self) {
        self.ui.protection = None;
    }

    /// OK: one `shape.protect` with the boxes that changed, and the dialog closes; nothing changed, nothing is sent. A failure stays in the dialog.
    fn apply_protection(&mut self) {
        let Some(dialog) = &self.ui.protection else { return };
        let locks = dialog.changed();
        if locks.is_empty() {
            self.close_protection();
            return;
        }
        let params = json!({"ids": dialog.ids, "page": dialog.page, "locks": locks});
        match self.execute("shape.protect", &params) {
            Ok(answer) => {
                self.close_protection();
                let kept = answer.get("guarded").and_then(Value::as_array).map_or(0, Vec::len);
                if kept > 0 {
                    let what = if kept == 1 { "1 lock is".to_owned() } else { format!("{kept} locks are") };
                    self.set_notice(&format!("{what} set by a guarded formula (GUARD) and kept as it was."));
                }
            }
            Err(e) => {
                if let Some(d) = self.ui.protection.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn protection_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.protection.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 480.0);
        let content_h = (screen.height() - 200.0).clamp(140.0, 520.0);
        let mut pressed = Choice::default();
        // Enter is OK while no control has the keyboard; one that has it (reached by Tab) takes Enter as a press of its own.
        if !egui::Popup::is_any_open(ctx) && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            pressed.ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("protection_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Protection").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            ui.label(RichText::new("Protect").font(theme::font(size::LABEL)).color(t.text_dim));
            ui.add_space(2.0);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::vertical().id_salt("protection_content").max_height(content_h).auto_shrink([false, true]).show(ui, |ui| {
                let inner = ui.available_width();
                ui.set_width(inner);
                boxes(ui, &t, &mut dialog, &mut seen);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (label, key, on) in [("All", "protection.all", true), ("None", "protection.none", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        dialog.draft = [Some(on); BOXES];
                    }
                }
            });
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "protection", None);
                for (label, key, ok) in [("OK", "protection.ok", true), ("Cancel", "protection.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if ok { pressed.ok = true } else { pressed.cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            pressed.cancel = true;
        }
        self.ui.protection = Some(dialog);
        if pressed.cancel {
            self.close_protection();
        } else if pressed.ok {
            self.apply_protection();
        }
    }
}

/// The 19 boxes in the dialog's order: two columns when the dialog is wide enough, one when it is not.
fn boxes(ui: &mut Ui, t: &Tokens, dialog: &mut ProtectionDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let width = ui.available_width();
    if width < TWO_COLUMNS_FROM {
        ui.vertical(|ui| column(ui, t, dialog, 0..BOXES, seen));
        return;
    }
    let half = (width - 12.0) / 2.0;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.vertical(|ui| {
            ui.set_width(half);
            column(ui, t, dialog, 0..FIRST_COLUMN, seen);
        });
        ui.vertical(|ui| {
            ui.set_width(half);
            column(ui, t, dialog, FIRST_COLUMN..BOXES, seen);
        });
    });
}

fn column(ui: &mut Ui, t: &Tokens, dialog: &mut ProtectionDialog, range: std::ops::Range<usize>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.spacing_mut().item_spacing.y = 2.0;
    let Some(locks) = ORDER.get(range) else { return };
    for lock in locks {
        // The box's state is held in `Lock::boxed()`'s order, which keeps its own; the dialog only orders where a box stands.
        let Some(i) = Lock::boxed().iter().position(|l| l == lock) else { continue };
        let state = dialog.shown(i);
        if check_row(ui, t, lock.label(), state, format!("protection.box.{}", lock.word()), seen)
            && let Some(slot) = dialog.draft.get_mut(i)
        {
            // A press ticks a clear or mixed box and clears a ticked one.
            *slot = Some(state != Pressed::On);
        }
    }
}

/// A box with three states, as wide as its column: ticked, clear, or mixed (a dash). → whether it was pressed. A caption wider than the row is cut at its edge.
fn check_row(ui: &mut Ui, t: &Tokens, label: &str, state: Pressed, key: String, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), ROW_H), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, state == Pressed::On, label));
    let painter = ui.painter_at(rect);
    if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 11.0, rect.center().y), vec2(14.0, 14.0));
    painter.rect(
        b,
        CornerRadius::same(2),
        if state == Pressed::On { t.accent } else { t.input_fill },
        Stroke::new(1.0, t.input_border),
        StrokeKind::Inside,
    );
    match state {
        Pressed::On => {
            let (p, m, q) = (b.left_top() + vec2(3.0, 7.0), b.left_top() + vec2(6.0, 10.0), b.left_top() + vec2(11.0, 4.0));
            painter.line_segment([p, m], Stroke::new(1.6, t.accent_text));
            painter.line_segment([m, q], Stroke::new(1.6, t.accent_text));
        }
        Pressed::Part => {
            painter.line_segment([b.left_center() + vec2(3.0, 0.0), b.right_center() - vec2(3.0, 0.0)], Stroke::new(2.0, t.text_dim));
        }
        Pressed::Off => {}
    }
    painter.text(egui::pos2(rect.left() + 26.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::LABEL), t.text);
    seen.push((key, rect, true));
    resp.clicked()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn shape(on: &[&str]) -> Value {
        let locks = json_object(Lock::ALL.iter().map(|l| (l.word().to_owned(), json!(on.contains(&l.word())))));
        json!({"id": 1, "locks": locks})
    }

    #[test]
    fn a_box_is_ticked_when_every_shape_has_the_lock_clear_when_none_and_mixed_when_they_differ() {
        let folded = fold(&[shape(&["width", "height"]), shape(&["width"])]);
        assert_eq!(folded[0], Pressed::On, "width");
        assert_eq!(folded[1], Pressed::Part, "height");
        assert_eq!(folded[2], Pressed::Off, "aspect");
    }

    #[test]
    fn ok_sends_only_the_boxes_that_changed() {
        let mut d = ProtectionDialog { ids: vec![1], page: 1, start: [Pressed::Off; BOXES], draft: [None; BOXES], error: None };
        d.start[0] = Pressed::On;
        d.start[1] = Pressed::Part;
        d.draft[0] = Some(true);
        d.draft[1] = Some(true);
        d.draft[3] = Some(true);
        d.draft[4] = Some(false);
        assert_eq!(Value::Object(d.changed()), json!({"height": true, "move_x": true}));
    }
}
