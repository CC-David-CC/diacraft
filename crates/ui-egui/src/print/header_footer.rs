//! The Print view's Edit Header & Footer dialog: the drawing's six print texts, their margins, font and colour. Only OK sends a partial change.

use diacraft_engine::doc::print_header_footer::{MAX_FACE_CHARS, MAX_FONT_POINTS, MAX_MARGIN, MAX_SLOT_CHARS, PrintHeaderFooter, rgb_hex};
use egui::{Context, Id, Key, Modifiers, Rect, RichText, TextEdit, Ui};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

const KEYS: [[&str; 3]; 2] = [["header_left", "header_center", "header_right"], ["footer_left", "footer_center", "footer_right"]];
const POSITIONS: [&str; 3] = ["Left", "Center", "Right"];
const FIELDS: [(&str, &str); 7] =
    [("Page number", "&p"), ("Total sheets", "&P"), ("Page name", "&n"), ("File name", "&f&e"), ("Date", "&d"), ("Long date", "&D"), ("Time", "&t")];

/// The controls drawn this frame, for the window's element list: name, place and whether they take input.
type Seen = Vec<(String, Rect, bool)>;

pub(crate) struct Dialog {
    generation: u64,
    original: PrintHeaderFooter,
    draft: PrintHeaderFooter,
    error: Option<String>,
}

impl Dialog {
    /// What OK sends: only the settings the person changed.
    fn params(&self) -> Value {
        let mut out = Map::new();
        for ((keys, row), old) in KEYS.iter().zip(&self.draft.text).zip(&self.original.text) {
            for ((key, text), before) in keys.iter().zip(row).zip(old) {
                if text != before {
                    out.insert((*key).to_owned(), json!(text));
                }
            }
        }
        let (a, b) = (&self.draft, &self.original);
        for (name, value, old) in [("header_margin", a.margins[0], b.margins[0]), ("footer_margin", a.margins[1], b.margins[1])] {
            if value != old {
                out.insert(name.to_owned(), json!(value));
            }
        }
        if a.font_family != b.font_family {
            out.insert("font_family".to_owned(), json!(a.font_family));
        }
        if a.font_points != b.font_points {
            out.insert("font_points".to_owned(), json!(a.font_points));
        }
        if a.color != b.color {
            out.insert("color".to_owned(), json!(rgb_hex(a.color)));
        }
        if a.bold != b.bold {
            out.insert("bold".to_owned(), json!(a.bold));
        }
        if a.italic != b.italic {
            out.insert("italic".to_owned(), json!(a.italic));
        }
        Value::Object(out)
    }
}

/// What the buttons and keys asked for in one frame.
#[derive(Default)]
struct Asked {
    ok: bool,
    cancel: bool,
}

impl DiacraftApp {
    /// Opens the dialog on the drawing's settings (`window.headerFooter`).
    pub(crate) fn open_print_header_footer(&mut self) {
        let Some(doc) = self.session().document() else { return };
        let settings = doc.print_header_footer();
        self.ui.print.header_footer = Some(Dialog { generation: self.ui.generation, draft: settings.clone(), original: settings, error: None });
    }

    /// Closes the dialog and sends nothing (`window.headerFooter {close: true}`).
    pub(crate) fn close_print_header_footer(&mut self) {
        self.ui.print.header_footer = None;
    }

    pub(crate) fn print_header_footer_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.print.header_footer.take() else { return };
        if dialog.generation != self.ui.generation || self.session().document().is_none() {
            return;
        }
        let typing = ctx.text_edit_focused();
        let mut seen = Seen::new();
        let mut asked = Asked::default();
        let modal = egui::Modal::new(Id::unique("print_header_footer_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            let available = ctx.content_rect().width();
            ui.set_width(450.0_f32.min((available - 36.0).max(190.0)));
            ui.label(RichText::new("Edit Header & Footer").font(theme::font(size::TAB + 1.0)).color(t.text));
            egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 150.0).max(120.0)).show(ui, |ui| {
                texts_and_margins(ui, &mut dialog.draft, &mut seen);
                ui.separator();
                font_rows(ui, &mut dialog.draft, &mut seen);
            });
            if let Some(error) = &dialog.error {
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(6.0);
            buttons(ui, &mut asked, &mut seen);
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        // With the Insert Field menu or the colour picker open the keys are theirs.
        let own_keys = !modal.any_popup_open && !egui::Popup::is_any_open(ctx);
        if own_keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
            asked.cancel = true;
        }
        if own_keys && !typing && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter)) {
            asked.ok = true;
        }
        if asked.cancel {
            return;
        }
        if asked.ok {
            match self.execute("file.set_print_header_footer", &dialog.params()) {
                Ok(_) => return,
                Err(error) => dialog.error = Some(diacraft_engine::shown(&error.to_string(), 300)),
            }
        }
        self.ui.print.header_footer = Some(dialog);
    }
}

/// The Header and Footer groups: three texts each, and the margin.
fn texts_and_margins(ui: &mut Ui, draft: &mut PrintHeaderFooter, seen: &mut Seen) {
    for (i, ((which, names), row)) in ["Header", "Footer"].into_iter().zip(KEYS).zip(&mut draft.text).enumerate() {
        ui.separator();
        ui.label(RichText::new(which).strong());
        for ((key, position), text) in names.into_iter().zip(POSITIONS).zip(row) {
            ui.push_id(key, |ui| slot(ui, position, key, text, seen));
        }
        ui.horizontal(|ui| {
            let (caption, key) = if i == 0 { ("Top margin", "header_margin") } else { ("Bottom margin", "footer_margin") };
            let description = ui.label(caption);
            if let Some(value) = draft.margins.get_mut(i) {
                let margin = ui.add(egui::DragValue::new(value).speed(0.01).range(0.0..=MAX_MARGIN).suffix(" in")).labelled_by(description.id);
                seen.push((format!("print.headerFooter.{key}"), margin.rect, true));
            }
        });
    }
}

/// The shared font, its size and style, and the text colour.
fn font_rows(ui: &mut Ui, draft: &mut PrintHeaderFooter, seen: &mut Seen) {
    ui.horizontal_wrapped(|ui| {
        let caption = ui.label("Font");
        let family = ui
            .add(TextEdit::singleline(&mut draft.font_family).char_limit(MAX_FACE_CHARS).desired_width(140.0).hint_text("Default font"))
            .labelled_by(caption.id);
        seen.push(("print.headerFooter.font_family".to_owned(), family.rect, true));
        let points = ui.add(egui::DragValue::new(&mut draft.font_points).range(1..=MAX_FONT_POINTS).suffix(" pt")).on_hover_text("Font size");
        seen.push(("print.headerFooter.font_points".to_owned(), points.rect, true));
    });
    ui.horizontal_wrapped(|ui| {
        let bold = ui.checkbox(&mut draft.bold, "Bold");
        seen.push(("print.headerFooter.bold".to_owned(), bold.rect, true));
        let italic = ui.checkbox(&mut draft.italic, "Italic");
        seen.push(("print.headerFooter.italic".to_owned(), italic.rect, true));
        let label = ui.label("Text color");
        let mut rgb = [draft.color.r, draft.color.g, draft.color.b];
        let colour = ui.color_edit_button_srgb(&mut rgb).labelled_by(label.id);
        if colour.changed() {
            let [r, g, b] = rgb;
            (draft.color.r, draft.color.g, draft.color.b, draft.color.a) = (r, g, b, 255);
        }
        seen.push(("print.headerFooter.color".to_owned(), colour.rect, true));
    });
}

/// Help, OK and Cancel.
fn buttons(ui: &mut Ui, asked: &mut Asked, seen: &mut Seen) {
    ui.horizontal(|ui| {
        crate::widgets::dialog_help(ui, "print_header_footer", None);
        let accept = ui.button("OK");
        let close = ui.button("Cancel");
        seen.push(("print.headerFooter.ok".to_owned(), accept.rect, true));
        seen.push(("print.headerFooter.cancel".to_owned(), close.rect, true));
        asked.ok |= accept.clicked();
        asked.cancel |= close.clicked();
    });
}

/// One position: its caption, its text and the Insert Field menu that adds a field code at the end.
fn slot(ui: &mut Ui, position: &str, key: &str, text: &mut String, seen: &mut Seen) {
    ui.horizontal_wrapped(|ui| {
        let caption = ui.label(position);
        let width = (ui.available_width() - 104.0).clamp(90.0, 265.0);
        let edit = ui.add(TextEdit::singleline(text).char_limit(MAX_SLOT_CHARS).desired_width(width)).labelled_by(caption.id);
        seen.push((format!("print.headerFooter.{key}"), edit.rect, true));
        let menu = ui.menu_button("Insert Field", |ui| {
            let written = text.chars().count();
            for (name, code) in FIELDS {
                let button = ui.add_enabled(written + code.len() <= MAX_SLOT_CHARS, egui::Button::new(name));
                if button.clicked() {
                    text.push_str(code);
                    ui.close();
                }
            }
        });
        seen.push((format!("print.headerFooter.field.{key}"), menu.response.rect, true));
    });
}
