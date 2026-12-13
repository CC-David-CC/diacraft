//! Column Settings: the columns of a data set, each to show or hide, put in order, rename, give a type (Types and Units, `types_units.rs`) and a
//! width.
//!
//! **Everything is a draft until OK**, and Cancel discards it. OK sends one `data.columns` for each column that was changed, as one step of Undo named Column Settings. A name
//! that is empty or that another column has, and a width outside 16 to 2,000 pixels, are refused: nothing is sent and the dialog says why.
//!
//! The order the changes are sent in matters twice over, and [`changes`] holds to both: a column is moved after those that end before it, and where one column takes the name
//! another is giving up (two swapping theirs), the names are changed first, in an order in which each is free when it is given.
//!
//! **Provisional** until census ask: the name of the undo step.

use diacraft_engine::doc::data_sets::{Column, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH};
use diacraft_engine::doc::{MAX_NAME_CHARS, lang, page_name_key};
use diacraft_engine::{EngineError, MAX_BATCH_STEPS, Result};
use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, Ui, WidgetInfo, vec2};
use serde_json::{Map, Value, json};

use super::currency_names::currencies;
use super::types_units::{Outcome, TypesUnits, Typing};
use crate::app::DiacraftApp;
use crate::insert_links::{heading, list_row};
use crate::shape_data::words as refusal_words;
use crate::theme::{self, Tokens, size};

/// The window command that opens the dialog.
const ID: &str = "window.columnSettings";
/// The name of the dialog's one step of Undo.
const STEP: &str = "Column Settings";
const WIDTH_WORDS: &str = "Width in pixels is a whole number from 16 to 2,000.";

type Seen = Vec<(String, egui::Rect, bool)>;

fn words(text: impl Into<String>) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL))
}

/// One column of the dialog.
struct Line {
    /// The column as the drawing held it when the dialog opened, which OK compares the draft with.
    was: Column,
    /// The place it had then.
    place: usize,
    name: String,
    visible: bool,
    /// The width as typed.
    width: String,
    /// What Types and Units shows of the column when it is first opened, and what its OK gave.
    shown: Typing,
    typing: Option<Typing>,
}

impl Line {
    fn of(column: &Column, place: usize, drawing_language: &str, first_currency: &str) -> Line {
        Line {
            was: column.clone(),
            place,
            name: column.display_name.to_string(),
            visible: column.visible,
            width: column.width.to_string(),
            shown: Typing::of(column, drawing_language, first_currency),
            typing: None,
        }
    }

    fn renamed(&self) -> bool {
        self.name != *self.was.display_name
    }

    /// Whether the width box holds another text than the column's width: a width a file gave, in range or not, is left as it is.
    fn width_changed(&self) -> bool {
        self.width.trim() != self.was.width.to_string()
    }

    /// The width typed, when it is one a column takes. A thousands comma is taken.
    fn width_typed(&self) -> Option<u32> {
        let digits: String = self.width.trim().chars().filter(|c| *c != ',').collect();
        digits.parse().ok().filter(|w| (MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(w))
    }
}

/// Why OK is refused: the line it is about, and the words.
enum Refusal {
    /// A name that is empty, or that another column has. The name the column had comes back.
    Name(usize, String),
    Width(usize),
}

/// The first reason to refuse the draft, if there is one.
fn refusal(lines: &[Line]) -> Option<Refusal> {
    for (at, line) in lines.iter().enumerate().filter(|(_, line)| line.renamed()) {
        if line.name.trim().is_empty() {
            return Some(Refusal::Name(at, "A column's name cannot be empty.".to_owned()));
        }
        let wanted = page_name_key(&line.name);
        if lines.iter().enumerate().any(|(i, other)| i != at && page_name_key(&other.name) == wanted) {
            let name = diacraft_engine::shown(&line.name, 40);
            return Some(Refusal::Name(at, format!("Another column is called \"{name}\". Each column needs a name of its own.")));
        }
    }
    lines.iter().position(|line| line.width_changed() && line.width_typed().is_none()).map(Refusal::Width)
}

/// The lines to move, in the order to move them in, so that the columns end in the order of the lines: moving the column of line `at` to place `at`, one after another.
fn moves(lines: &[Line]) -> Vec<usize> {
    let mut standing: Vec<usize> = (0..lines.len()).collect();
    standing.sort_by_key(|&at| lines.get(at).map_or(usize::MAX, |line| line.place));
    let mut moved = Vec::new();
    for at in 0..lines.len() {
        if standing.get(at) == Some(&at) {
            continue;
        }
        let Some(from) = standing.iter().position(|&line| line == at) else { continue };
        standing.remove(from);
        standing.insert(at.min(standing.len()), at);
        moved.push(at);
    }
    moved
}

/// Whether a new name is one another column still has, so that the names must change in an order of their own.
fn names_in_each_others_way(lines: &[Line]) -> bool {
    lines.iter().enumerate().filter(|(_, line)| line.renamed()).any(|(at, line)| {
        let wanted = page_name_key(&line.name);
        lines.iter().enumerate().any(|(i, other)| i != at && page_name_key(&other.was.display_name) == wanted)
    })
}

/// The renames of a draft with no two columns of one name, in an order in which each name is free when it is given. Names that go round in a ring (two columns swapping theirs)
/// have no such order, so one column of the ring first steps aside to a name no column has.
fn rename_order(lines: &[Line]) -> Vec<(usize, String)> {
    let mut held: Vec<String> = lines.iter().map(|line| page_name_key(&line.was.display_name)).collect();
    let mut waiting: Vec<(usize, &str)> =
        lines.iter().enumerate().filter(|(_, line)| line.renamed()).map(|(at, line)| (at, line.name.as_str())).collect();
    let mut order = Vec::new();
    let mut spare = 0_usize;
    // Each turn gives a name or finds a spare one, and the spare names a column or a draft holds are fewer than twice the lines.
    for _ in 0..lines.len().saturating_mul(4).saturating_add(8) {
        let Some(&(first, _)) = waiting.first() else { break };
        let free = waiting.iter().position(|&(at, name)| {
            let wanted = page_name_key(name);
            !held.iter().enumerate().any(|(i, has)| i != at && *has == wanted)
        });
        if let Some(next) = free {
            let (at, name) = waiting.remove(next);
            if let Some(has) = held.get_mut(at) {
                *has = page_name_key(name);
            }
            order.push((at, name.to_owned()));
            continue;
        }
        spare = spare.saturating_add(1);
        let aside = format!("Column {spare} (renaming)");
        let key = page_name_key(&aside);
        if held.contains(&key) || lines.iter().any(|line| page_name_key(&line.name) == key) {
            continue;
        }
        if let Some(has) = held.get_mut(first) {
            *has = key;
        }
        order.push((first, aside));
    }
    order
}

/// Puts the new name `name` of the column `identity` in `params`: Reset Name when it is the one the source gives.
fn put_name(params: &mut Map<String, Value>, identity: &str, name: &str) {
    if name == identity {
        params.insert("reset_name".to_owned(), json!(true));
    } else {
        params.insert("display_name".to_owned(), json!(name));
    }
}

/// `params` for the column `identity` of data set `set`.
fn for_column(mut params: Map<String, Value>, set: u32, identity: &str) -> Value {
    params.insert("set".to_owned(), json!(set));
    params.insert("column".to_owned(), json!(identity));
    Value::Object(params)
}

/// The parameters of `data.columns` for what the draft changes of data set `set`, in the order they are sent: one for each changed column, those that move first. Renames that
/// are in each other's way go before all of them, one call each.
fn changes(set: u32, lines: &[Line]) -> Vec<Value> {
    let moved = moves(lines);
    let tangled = names_in_each_others_way(lines);
    let mut calls = Vec::new();
    if tangled {
        for (at, name) in rename_order(lines) {
            let Some(line) = lines.get(at) else { continue };
            let mut params = Map::new();
            put_name(&mut params, &line.was.identity, &name);
            calls.push(for_column(params, set, &line.was.identity));
        }
    }
    let others = (0..lines.len()).filter(|at| !moved.contains(at));
    for at in moved.iter().copied().chain(others) {
        let Some(line) = lines.get(at) else { continue };
        let mut params = Map::new();
        if moved.contains(&at) {
            params.insert("order".to_owned(), json!(at));
        }
        if line.renamed() && !tangled {
            put_name(&mut params, &line.was.identity, &line.name);
        }
        if line.visible != line.was.visible {
            params.insert("visible".to_owned(), json!(line.visible));
        }
        if let Some(width) = line.width_typed().filter(|w| line.width_changed() && *w != line.was.width) {
            params.insert("width".to_owned(), json!(width));
        }
        if let Some(typing) = &line.typing {
            typing.write(&line.was, &line.shown, &mut params);
        }
        if !params.is_empty() {
            calls.push(for_column(params, set, &line.was.identity));
        }
    }
    calls
}

/// A name being typed in its line: which, what it held before, and whether its box has yet to take the keyboard.
struct Renaming {
    line: usize,
    before: String,
    focus: bool,
}

/// What a button or a line asked.
#[derive(Clone, Copy)]
enum Press {
    Choose(usize),
    Up,
    Down,
    Rename,
    Reset,
    Type,
    Ok,
    Cancel,
}

/// The Column Settings dialog, while it is open.
pub(super) struct ColumnSettings {
    set: u32,
    /// The columns, in the order the dialog shows them.
    lines: Vec<Line>,
    /// The line highlighted.
    chosen: usize,
    renaming: Option<Renaming>,
    /// Why OK was refused.
    error: Option<String>,
    /// Types and Units, over this dialog.
    types: Option<TypesUnits>,
}

impl ColumnSettings {
    /// What the window state says of the dialog.
    pub(super) fn state(&self) -> Value {
        let column = |line: &Line| {
            json!({
                "identity": &*line.was.identity,
                "name": line.name,
                "visible": line.visible,
                "width": line.width,
                "type": line.typing.as_ref().map_or(line.was.kind, |t| t.kind).word(),
            })
        };
        json!({
            "set": self.set,
            "columns": self.lines.iter().map(column).collect::<Vec<_>>(),
            "chosen": self.chosen,
            "renaming": self.renaming.is_some(),
            "error": self.error,
            "typesAndUnits": self.types.as_ref().map(TypesUnits::state),
        })
    }

    /// One line: a box that shows or hides the column, and its name, which is a box to type in while it is renamed. → whether the typing of a name ended, and whether it is kept.
    fn line_row(&mut self, ui: &mut Ui, t: &Tokens, at: usize, pressed: &mut Option<Press>, seen: &mut Seen) -> Option<bool> {
        let chosen = self.chosen == at;
        let renaming = self.renaming.as_mut().filter(|r| r.line == at);
        let line = self.lines.get_mut(at)?;
        let mut ended = None;
        ui.horizontal(|ui| {
            let tick = ui.add(egui::Checkbox::without_text(&mut line.visible));
            let shown = line.visible;
            let name = line.name.clone();
            tick.widget_info(|| WidgetInfo::selected(egui::Role::CheckBox, true, shown, format!("Show {name}")));
            seen.push((format!("columns.check.{at}"), tick.rect, true));
            if tick.clicked() {
                *pressed = Some(Press::Choose(at));
            }
            let Some(renaming) = renaming else {
                if list_row(ui, t, &line.name, chosen, format!("columns.line.{at}"), seen) {
                    *pressed = Some(Press::Choose(at));
                }
                return;
            };
            let typed = TextEdit::singleline(&mut line.name)
                .id_salt(("column_name", at))
                .font(theme::font(size::LABEL))
                .text_color(t.text)
                .desired_width(ui.available_width() - 8.0)
                .char_limit(MAX_NAME_CHARS)
                .show(ui)
                .response;
            typed.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, "Column name"));
            seen.push(("columns.name".to_owned(), typed.rect, true));
            if renaming.focus {
                typed.request_focus();
                renaming.focus = false;
            } else if typed.lost_focus() {
                // Escape puts the name back, and is not also the dialog's Cancel.
                ended = Some(!ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)));
            }
        });
        ended
    }

    /// Ends the typing of a name, keeping it or putting back what the line held.
    fn end_rename(&mut self, keep: bool) {
        if let Some(renaming) = self.renaming.take()
            && !keep
            && let Some(line) = self.lines.get_mut(renaming.line)
        {
            line.name = renaming.before;
        }
    }

    /// Does what a button or a line asked, other than OK and Cancel.
    fn apply(&mut self, press: Press) {
        self.error = None;
        let at = self.chosen;
        match press {
            Press::Choose(line) => self.chosen = line,
            Press::Up if at > 0 && at < self.lines.len() => {
                self.lines.swap(at, at - 1);
                self.chosen = at - 1;
            }
            Press::Down if at + 1 < self.lines.len() => {
                self.lines.swap(at, at + 1);
                self.chosen = at + 1;
            }
            Press::Rename => {
                self.renaming = self.lines.get(at).map(|line| Renaming { line: at, before: line.name.clone(), focus: true });
            }
            Press::Reset => {
                if let Some(line) = self.lines.get_mut(at) {
                    line.name = line.was.identity.to_string();
                }
            }
            Press::Type => {
                self.types = self.lines.get(at).map(|line| {
                    let draft = line.typing.clone().unwrap_or_else(|| line.shown.clone());
                    TypesUnits::new(at, &line.name, draft, &line.was)
                });
            }
            Press::Up | Press::Down | Press::Ok | Press::Cancel => {}
        }
    }
}

impl DiacraftApp {
    /// `window.columnSettings {set?}`: opens Column Settings for the data set `set`, or for the one whose tab is in front, its first column highlighted.
    pub(crate) fn open_column_settings(&mut self, set: Option<u32>) -> Result<()> {
        let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
        let id = set.or_else(|| self.external_data_front()).ok_or_else(|| bad("the drawing holds no data set".to_owned()))?;
        let doc = self.session.document().ok_or_else(|| bad("no document open".to_owned()))?;
        let data = doc.data_sets.get(id).ok_or_else(|| bad(format!("no data set has id {id}")))?;
        let language = lang::document_language(doc, None).as_str().to_owned();
        let first = currencies().first().map_or("", |(code, _)| *code);
        let lines = data.columns_in_window().into_iter().enumerate().map(|(place, column)| Line::of(column, place, &language, first)).collect();
        self.ui.external_data.columns = Some(ColumnSettings { set: id, lines, chosen: 0, renaming: None, error: None, types: None });
        Ok(())
    }

    /// Column Settings, and Types and Units over it, while Column Settings is open.
    pub(super) fn column_settings_dialogs(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.external_data.columns.take() else { return };
        // A script or an agent can take the data set away under the dialog, which is then about nothing.
        if self.session.document().is_none_or(|doc| doc.data_sets.get(d.set).is_none()) {
            return;
        }
        let pressed = self.column_settings_card(ctx, t, &mut d);
        if let Some(mut types) = d.types.take() {
            match self.types_units_dialog(ctx, t, &mut types) {
                Outcome::Open => d.types = Some(types),
                Outcome::Chosen => {
                    if let Some(line) = d.lines.get_mut(types.line) {
                        line.typing = Some(types.draft);
                    }
                    ctx.request_repaint();
                }
                Outcome::Cancelled => ctx.request_repaint(),
            }
        }
        match pressed {
            Some(Press::Cancel) => ctx.request_repaint(),
            Some(Press::Ok) => self.ui.external_data.columns = self.apply_column_settings(d),
            Some(press) => {
                d.apply(press);
                ctx.request_repaint();
                self.ui.external_data.columns = Some(d);
            }
            None => self.ui.external_data.columns = Some(d),
        }
    }

    /// OK: sends the changes, or says why not. → the dialog, when it stays open.
    fn apply_column_settings(&mut self, mut d: ColumnSettings) -> Option<ColumnSettings> {
        match refusal(&d.lines) {
            Some(Refusal::Name(at, why)) => {
                if let Some(line) = d.lines.get_mut(at) {
                    line.name = line.was.display_name.to_string();
                }
                d.chosen = at;
                d.error = Some(why);
                return Some(d);
            }
            Some(Refusal::Width(at)) => {
                d.chosen = at;
                d.error = Some(WIDTH_WORDS.to_owned());
                return Some(d);
            }
            None => {}
        }
        let calls = changes(d.set, &d.lines);
        if calls.len() > MAX_BATCH_STEPS {
            d.error = Some("That is too many changes for one step of Undo. Make some of them and press OK, then the rest.".to_owned());
            return Some(d);
        }
        let sent = match calls.as_slice() {
            [] => Ok(Value::Null),
            [one] => self.execute("data.columns", one),
            many => {
                let steps: Vec<Value> = many.iter().map(|params| json!({"command": "data.columns", "params": params})).collect();
                self.execute("command.batch", &json!({"commands": steps, "label": STEP}))
            }
        };
        match sent {
            Ok(_) => None,
            Err(e) => {
                d.error = Some(refusal_words(&e));
                Some(d)
            }
        }
    }

    /// Draws Column Settings. → what was pressed in it.
    fn column_settings_card(&mut self, ctx: &Context, t: Tokens, d: &mut ColumnSettings) -> Option<Press> {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(340.0, 480.0);
        let buttons_w = 112.0;
        let list_w = width - buttons_w - 16.0;
        // The list is this tall from the first frame, so that the card does not grow into its place over several of them.
        let list_h = (screen.height() - 290.0).clamp(80.0, 230.0);
        let mut pressed = None;
        // Types and Units, over this dialog, has the keys while it is open.
        let covered = d.types.is_some();
        let list_open = egui::Popup::is_any_open(ctx);
        let idle = !covered && !list_open && d.renaming.is_none() && ctx.memory(|m| m.focused().is_none());
        if idle && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            pressed = Some(Press::Ok);
        }
        let mut seen = Seen::new();
        let mut ended = None;
        let modal = egui::Modal::new(Id::unique("column_settings_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(words(STEP).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(list_w);
                    heading(ui, &t, "Source columns");
                    egui::ScrollArea::vertical()
                        .id_salt("column_settings_list")
                        .min_scrolled_height(list_h)
                        .max_height(list_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(list_w - 8.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            for at in 0..d.lines.len() {
                                ended = d.line_row(ui, &t, at, &mut pressed, &mut seen).or(ended);
                            }
                        });
                });
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.add_space(20.0);
                    let (at, count) = (d.chosen, d.lines.len());
                    for (label, name, enabled, press) in [
                        ("Move Up", "columns.up", at > 0, Press::Up),
                        ("Move Down", "columns.down", at + 1 < count, Press::Down),
                        ("Rename", "columns.rename", at < count, Press::Rename),
                        ("Reset Name", "columns.reset", at < count, Press::Reset),
                        ("Data Type...", "columns.type", at < count, Press::Type),
                    ] {
                        let button = ui.add_enabled(enabled, egui::Button::new(words(label)).min_size(vec2(buttons_w, 24.0)));
                        seen.push((name.to_owned(), button.rect, enabled));
                        if button.clicked() {
                            pressed = Some(press);
                        }
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(words("Width in pixels").color(t.text));
                let chosen = d.chosen;
                if let Some(line) = d.lines.get_mut(chosen) {
                    let typed = TextEdit::singleline(&mut line.width)
                        .id_salt(("column_width", chosen))
                        .font(theme::font(size::LABEL))
                        .text_color(t.text)
                        .desired_width(64.0)
                        .char_limit(8)
                        .show(ui)
                        .response;
                    typed.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, "Width in pixels"));
                    seen.push(("columns.width".to_owned(), typed.rect, true));
                }
            });
            if let Some(error) = &d.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(words(error.as_str()).color(t.notice_text)).wrap());
                seen.push(("columns.error".to_owned(), said.rect, true));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "column_settings", None);
                for (label, name, press) in [("OK", "columns.ok", Press::Ok), ("Cancel", "columns.cancel", Press::Cancel)] {
                    let button = ui.add(egui::Button::new(words(label)).min_size(vec2(84.0, 26.0)));
                    seen.push((name.to_owned(), button.rect, true));
                    if button.clicked() {
                        pressed = Some(press);
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if let Some(keep) = ended {
            d.end_rename(keep);
        }
        if !covered && !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            pressed = Some(Press::Cancel);
        }
        pressed
    }
}

#[cfg(test)]
mod tests {
    use diacraft_engine::doc::data_sets::{Column, DataSets, NewDataSet};

    use super::*;

    /// The lines of a dialog on columns called `names`, in that order.
    fn lines(names: &[&str]) -> Vec<Line> {
        names.iter().enumerate().map(|(place, name)| Line::of(&Column::new(*name, format!("_VisDM_{place}")), place, "en-US", "EUR")).collect()
    }

    /// The names and the order a data set of the columns `names` has after the calls of `changes` run against it in order, as `data.columns` runs them.
    fn after(names: &[&str], calls: &[Value]) -> Vec<String> {
        let mut sets = DataSets::default();
        let columns = names.iter().enumerate().map(|(at, name)| Column::new(*name, format!("_VisDM_{at}"))).collect();
        let id = sets.add(NewDataSet { name: "t".to_owned(), columns, ..NewDataSet::default() }).unwrap();
        for call in calls {
            let column = call["column"].as_str().unwrap();
            let set = sets.get_mut(id).unwrap();
            if let Some(name) = call["display_name"].as_str() {
                set.rename_column(column, name).unwrap_or_else(|e| panic!("{call}: {e}"));
            }
            if call["reset_name"] == json!(true) {
                set.reset_column_name(column).unwrap_or_else(|e| panic!("{call}: {e}"));
            }
            if let Some(place) = call["order"].as_u64() {
                set.move_column(column, usize::try_from(place).unwrap()).unwrap();
            }
        }
        sets.get(id).unwrap().columns_in_window().iter().map(|c| c.display_name.to_string()).collect()
    }

    /// Every order of four columns is reached by the moves the draft sends.
    #[test]
    fn the_moves_sent_reach_every_order() {
        let names = ["A", "B", "C", "D"];
        let mut orders = vec![Vec::new()];
        for _ in names {
            orders = orders
                .into_iter()
                .flat_map(|o: Vec<usize>| (0..names.len()).filter(|n| !o.contains(n)).map(|n| [o.clone(), vec![n]].concat()).collect::<Vec<_>>())
                .collect();
        }
        assert_eq!(orders.len(), 24);
        for order in orders {
            let mut draft = lines(&names);
            // The lines in the order asked for.
            draft.sort_by_key(|l| order.iter().position(|&n| n == l.place));
            let wanted: Vec<String> = draft.iter().map(|l| l.name.clone()).collect();
            assert_eq!(after(&names, &changes(1, &draft)), wanted, "{order:?}");
        }
    }

    #[test]
    fn two_columns_that_swap_their_names_get_them() {
        let names = ["A", "B", "C"];
        for new in [["B", "A", "C"], ["B", "C", "A"], ["C", "A", "B"], ["B", "D", "A"]] {
            let mut draft = lines(&names);
            for (line, name) in draft.iter_mut().zip(new) {
                name.clone_into(&mut line.name);
            }
            assert!(refusal(&draft).is_none());
            assert_eq!(after(&names, &changes(1, &draft)), new, "{new:?}");
        }
    }

    #[test]
    fn a_column_not_changed_is_not_sent_and_a_changed_one_once() {
        let mut draft = lines(&["A", "B", "C"]);
        assert!(changes(1, &draft).is_empty());
        draft.get_mut(1).unwrap().width = "80".to_owned();
        draft.get_mut(1).unwrap().visible = false;
        assert_eq!(changes(1, &draft), [json!({"set": 1, "column": "B", "visible": false, "width": 80})]);
    }

    #[test]
    fn a_width_is_taken_in_its_range_and_a_name_must_be_the_columns_own() {
        let with_width = |text: &str| {
            let mut draft = lines(&["A", "B"]);
            draft.get_mut(0).unwrap().width = text.to_owned();
            refusal(&draft).is_some()
        };
        for good in ["16", "2000", "2,000", " 52 ", "100"] {
            assert!(!with_width(good), "{good}");
        }
        for bad in ["5", "15", "2001", "", "-20", "52.5", "wide"] {
            assert!(with_width(bad), "{bad}");
        }
        let with_name = |text: &str| {
            let mut draft = lines(&["A", "B"]);
            draft.get_mut(0).unwrap().name = text.to_owned();
            refusal(&draft).is_some()
        };
        assert!(with_name("B") && with_name("b") && with_name("") && with_name("   "));
        assert!(!with_name("a") && !with_name("Z"));
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of the moves Column Settings sends ([`moves`]).
    //!
    //! * `the_moves_of_any_places_stay_in_range_2`: for a dialog of two columns and any places at all (two lines of one place, places past the last), no move is out of
    //!   range and each line moves at most once, in the order of the lines.
    //!
    //! A line is built with empty texts: [`moves`] reads only the lines' places. Called: `moves`, `Line`'s fields, `Column::new` and `Typing`'s fields.
    //!
    //! **Not proved here:**
    //! * that the moves, applied in order as `DataSet::move_column` applies them, put the columns in the order of the lines: past 600 s at two lines (the data set's
    //!   order as a fixed array), and out of memory at two lines with a `Vec` model. Three lines ran out of memory for the range law too: [`moves`] reads each line's
    //!   place at a symbolic index of a `Vec` of large `Line`s, which the solver works over the whole buffer. The unit test `the_moves_sent_reach_every_order` checks
    //!   all 24 orders of four columns against the data set;
    //! * `Line::width_typed` (a width taken only from 16 to 2,000, as its digits write): over any part of a concrete text of eight characters it ran out of memory (it
    //!   collects the characters but commas into a `String` and parses it: the symbolic-text shape). Its unit test
    //!   `a_width_is_taken_in_its_range_and_a_name_must_be_the_columns_own` holds it;
    //! * `rename_order` (each rename's name is free when it is given). Its state is names in a `Vec<String>` searched for a name and put in lower case, the shape that
    //!   ran out of the solver's reach at two names; its loop is a `for` over a bounded range, so it ends. The unit tests
    //!   `two_columns_that_swap_their_names_get_them` and `the_moves_sent_reach_every_order` hold it.

    use diacraft_engine::doc::data_sets::{Column, ColumnType};

    use super::{Line, Typing, moves};

    /// A line of the dialog whose column stood at `place` when the dialog opened.
    fn line(place: usize) -> Line {
        Line {
            was: Column::new("", ""),
            place,
            name: String::new(),
            visible: true,
            width: String::new(),
            shown: Typing {
                kind: ColumnType::String,
                unit: None,
                duration: String::new(),
                currency: String::new(),
                calendar: 0,
                language: String::new(),
                hyperlink: false,
            },
            typing: None,
        }
    }

    macro_rules! moves_of {
        ($range:ident, $n:literal) => {
            #[kani::proof]
            #[kani::unwind(6)]
            fn $range() {
                let places: [usize; $n] = kani::any();
                let lines: Vec<Line> = places.iter().map(|&p| line(p)).collect();
                let moved = moves(&lines);
                assert!(moved.len() <= $n);
                for (i, &at) in moved.iter().enumerate() {
                    assert!(at < $n);
                    if let Some(before) = i.checked_sub(1).and_then(|b| moved.get(b)) {
                        assert!(*before < at);
                    }
                }
                kani::cover!((places[0] == usize::MAX) & !moved.is_empty(), "a place past the last");
                kani::cover!(($n > 1) & (places[0] == places[$n - 1]), "two lines of one place");
            }
        };
    }

    moves_of!(the_moves_of_any_places_stay_in_range_2, 2);
}
