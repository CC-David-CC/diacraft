//! **The card of Repeat Plants** (the design's section "The window"): a plant's right-click menu row **Repeat Plants...** opens a card with Rows and
//! Columns, 1 by 5 as they come up, and a line that says how many plants the block holds and how far apart their centers are. DiaCraft's own card: nothing of it is the reference's.
//!
//! **OK sends one command**, `garden.repeat {id, rows, columns, page}`, whose block is one undo step; a refusal stays in the card in the engine's words, and **Cancel** and Escape change
//! nothing. The card holds no rule of its own: it reads the plant's `Variety` and `Spacing` to write its line, and the engine decides what it takes. A program uses the command and never
//! sees the card.

use diacraft_engine::draw::garden::{MAX_REPEAT_PLANTS, MAX_REPEAT_SIDE};
use egui::{Context, Id, Key, Modifiers, RichText, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

/// The rows and columns the card comes up with (design, "The window").
const START_ROWS: &str = "1";
const START_COLUMNS: &str = "5";

/// The most characters a field of the card takes: more than any count it can use.
const MAX_FIELD: usize = 6;

/// The card while it is open.
#[derive(Clone, Debug)]
pub struct RepeatPlantsCard {
    /// The drawing the card was opened in: another drawing closes it, so that its `ID` is never used in another.
    generation: u64,
    page: u32,
    id: u32,
    /// The plant's variety, or the shape's name where it holds none: what the card says it repeats.
    name: String,
    /// The distance between the centers as the plant's Shape Data shows it (`6 in`), or `None` where it holds none.
    spacing: Option<String>,
    rows: String,
    columns: String,
    /// What a refused OK said.
    error: Option<String>,
}

/// A count typed in a field: a whole number from 1 to [`MAX_REPEAT_SIDE`], with white space round it.
fn side(text: &str) -> Option<u32> {
    let n: u32 = text.trim().parse().ok()?;
    (1..=MAX_REPEAT_SIDE).contains(&n).then_some(n)
}

/// What is wrong with the fields as typed, where a block cannot be made of them: the card's own words, and what the line says meanwhile.
fn refused(rows: &str, columns: &str) -> Result<(u32, u32), String> {
    let (Some(rows), Some(columns)) = (side(rows), side(columns)) else {
        return Err(format!("Rows and columns are whole numbers from 1 to {MAX_REPEAT_SIDE}."));
    };
    let plants = rows.saturating_mul(columns);
    if plants > MAX_REPEAT_PLANTS {
        return Err(format!("A block holds at most {MAX_REPEAT_PLANTS} plants, not {plants}."));
    }
    Ok((rows, columns))
}

/// The line under the fields: how many plants and how far apart.
fn line(rows: &str, columns: &str, spacing: Option<&str>) -> String {
    let (rows, columns) = match refused(rows, columns) {
        Ok(counts) => counts,
        Err(words) => return words,
    };
    let plants = rows.saturating_mul(columns);
    let mut count = if plants == 1 { "1 plant".to_owned() } else { format!("{plants} plants") };
    if rows > 1 {
        count.push_str(&format!(" in {rows} rows of {columns}"));
    }
    match spacing {
        Some(spacing) => format!("{count}, centers {spacing} apart"),
        None => format!("{count}. This plant has no spacing: set Spacing in its Shape Data first."),
    }
}

/// What the card reads of the plant `id`: its name and its spacing, from the answer of `shapedata.list`.
fn plant_words(answer: &Value) -> (String, Option<String>) {
    fn text<'a>(v: &'a Value, key: &str) -> &'a str {
        v.get(key).and_then(Value::as_str).unwrap_or("")
    }
    let fields = answer.get("fields").and_then(Value::as_array);
    let field = |row: &str| fields.and_then(|list| list.iter().find(|f| text(f, "row").eq_ignore_ascii_case(row)));
    let variety = field("Variety").map(|f| text(f, "shown")).unwrap_or("");
    // Cut before the copy: a file's Shape Data may be long, and the card shows only this much of it.
    let name = if variety.trim().is_empty() { diacraft_engine::shown(text(answer, "name"), 60) } else { diacraft_engine::shown(variety, 60) };
    // A spacing of 0 is none set.
    let spacing = field("Spacing").and_then(|f| {
        let held = f.get("value").and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
        let shown = diacraft_engine::shown(text(f, "shown"), 40);
        (held.is_some_and(|v| v > 0.0) && !shown.trim().is_empty()).then_some(shown)
    });
    (name, spacing)
}

impl DiacraftApp {
    /// Opens the card for the plant `id` of `page` (the opener of `drop_dialogs::OWN`). A shape that is no longer there opens nothing and says why.
    pub(crate) fn open_repeat_plants(&mut self, page: u32, id: u32) {
        match self.session.execute("shapedata.list", &json!({"id": id, "page": page})) {
            Ok(answer) => {
                let (name, spacing) = plant_words(&answer);
                self.ui.repeat_plants = Some(RepeatPlantsCard {
                    generation: self.ui.generation,
                    page,
                    id,
                    name,
                    spacing,
                    rows: START_ROWS.to_owned(),
                    columns: START_COLUMNS.to_owned(),
                    error: None,
                });
            }
            Err(e) => self.set_notice(&crate::shape_data::words(&e)),
        }
    }

    /// The card's state for the window state and tests: `null` when it is closed.
    pub(crate) fn repeat_plants_state(&self) -> Value {
        let Some(d) = &self.ui.repeat_plants else { return Value::Null };
        json!({"id": d.id, "page": d.page, "name": d.name, "rows": d.rows, "columns": d.columns, "line": line(&d.rows, &d.columns, d.spacing.as_deref()), "error": d.error})
    }

    fn close_repeat_plants(&mut self) {
        self.ui.repeat_plants = None;
    }

    /// OK: one `garden.repeat`; a refusal stays in the card, which stays.
    fn apply_repeat_plants(&mut self) {
        let Some(d) = self.ui.repeat_plants.as_ref() else { return };
        let (id, page) = (d.id, d.page);
        // Counts the card cannot send leave the card as it is: its line says why (Enter reaches here as well as OK).
        let Ok((rows, columns)) = refused(&d.rows, &d.columns) else { return };
        match self.execute("garden.repeat", &json!({"id": id, "page": page, "rows": rows, "columns": columns})) {
            Ok(answer) => {
                self.close_repeat_plants();
                if let Some(message) = answer.get("message").and_then(Value::as_str) {
                    // What the copies could not keep stands before what the rules said of them.
                    let said = self.notice().map_or_else(|| message.to_owned(), |before| format!("{message} {before}"));
                    self.set_notice(&said);
                }
            }
            Err(e) => {
                if let Some(open) = self.ui.repeat_plants.as_mut() {
                    open.error = Some(crate::shape_data::words(&e));
                }
            }
        }
    }

    pub(crate) fn repeat_plants_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.repeat_plants.take() else { return };
        if d.generation != self.ui.generation {
            return;
        }
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(240.0, 360.0);
        let (mut ok, mut cancel) = (false, false);
        let typing = ctx.text_edit_focused();
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("repeat_plants_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Repeat Plants").font(theme::font(size::TAB + 1.0)).color(t.text));
            if !d.name.is_empty() {
                ui.add(egui::Label::new(RichText::new(d.name.as_str()).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            }
            ui.add_space(8.0);
            let before = (d.rows.clone(), d.columns.clone());
            count_row(ui, &t, "Rows", "repeat.rows", &mut d.rows, &mut seen);
            count_row(ui, &t, "Columns", "repeat.columns", &mut d.columns, &mut seen);
            // A refusal was of the counts it was given: once they change, it is over.
            if before != (d.rows.clone(), d.columns.clone()) {
                d.error = None;
            }
            ui.add_space(4.0);
            let words = line(&d.rows, &d.columns, d.spacing.as_deref());
            let said = ui.add(egui::Label::new(RichText::new(words.as_str()).font(theme::font(size::LABEL)).color(t.text)).wrap());
            seen.push(("repeat.line".to_owned(), said.rect, true));
            if let Some(error) = &d.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("repeat.error".to_owned(), said.rect, true));
            }
            ui.add_space(10.0);
            // OK takes counts the card can send; the line says why it does not take others.
            let can = refused(&d.rows, &d.columns).is_ok();
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "repeat_plants", None);
                for (label, key, is_ok) in [("OK", "repeat.ok", true), ("Cancel", "repeat.cancel", false)] {
                    let enabled = can || !is_ok;
                    let button = egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0));
                    let b = ui.add_enabled(enabled, button);
                    seen.push((key.to_owned(), b.rect, enabled));
                    if b.clicked() {
                        if is_ok { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        if !typing && !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            ok = true;
        }
        self.ui.repeat_plants = Some(d);
        if cancel {
            self.close_repeat_plants();
        } else if ok {
            self.apply_repeat_plants();
        }
    }
}

/// One count: its label and its field, named `key` for tests and for a person who cannot see it.
fn count_row(ui: &mut Ui, t: &Tokens, label: &str, key: &str, value: &mut String, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        let caption = ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
        ui.add_space((90.0 - caption.rect.width()).max(4.0));
        let edit = ui
            .add(egui::TextEdit::singleline(value).desired_width(60.0).char_limit(MAX_FIELD).font(theme::font(size::LABEL)).text_color(t.text))
            .labelled_by(caption.id);
        seen.push((key.to_owned(), edit.rect, true));
    });
    ui.add_space(2.0);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_count_is_a_whole_number_from_1_to_50() {
        for (text, want) in [
            ("1", Some(1)),
            (" 50 ", Some(50)),
            ("0", None),
            ("51", None),
            ("-3", None),
            ("2.5", None),
            ("", None),
            ("two", None),
            ("999999999999", None),
        ] {
            assert_eq!(side(text), want, "{text:?}");
        }
    }

    #[test]
    fn the_line_says_how_many_and_how_far_apart() {
        assert_eq!(line("1", "5", Some("6 in")), "5 plants, centers 6 in apart");
        assert_eq!(line("1", "1", Some("6 in")), "1 plant, centers 6 in apart");
        assert_eq!(line("3", "4", Some("15 cm")), "12 plants in 3 rows of 4, centers 15 cm apart");
        assert_eq!(line("1", "5", None), "5 plants. This plant has no spacing: set Spacing in its Shape Data first.");
        assert_eq!(line("", "5", Some("6 in")), "Rows and columns are whole numbers from 1 to 50.");
        assert_eq!(line("21", "20", None), "A block holds at most 400 plants, not 420.");
        assert_eq!(line("20", "20", Some("1 in")), "400 plants in 20 rows of 20, centers 1 in apart");
    }

    #[test]
    fn the_plant_is_named_by_its_variety_and_spaced_by_a_spacing_above_0() {
        let list = |variety: &str, value: Value, shown: &str| json!({"name": "Sheet.7", "fields": [{"row": "variety", "value": variety, "shown": variety}, {"row": "Spacing", "value": value, "shown": shown}]});
        assert_eq!(plant_words(&list("Carrot", json!(6.0), "6 in")), ("Carrot".to_owned(), Some("6 in".to_owned())));
        assert_eq!(plant_words(&list("Carrot", json!("6"), "6 in")), ("Carrot".to_owned(), Some("6 in".to_owned())));
        assert_eq!(plant_words(&list("", json!(0.0), "0 in")), ("Sheet.7".to_owned(), None));
        assert_eq!(plant_words(&list("Carrot", json!(null), "")), ("Carrot".to_owned(), None));
        assert_eq!(plant_words(&json!({})), (String::new(), None));
        // Whatever a file holds is cut short and escaped before it is drawn.
        let (name, _) = plant_words(&list(&"x".repeat(1_000), json!(1.0), "1 in"));
        assert!(name.chars().count() <= 61, "{}", name.chars().count());
    }
}
