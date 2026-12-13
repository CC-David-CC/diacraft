//! Quick Import: a small box that takes a file, then a progress box of four phases. It reads the file, imports its rows (`data.import`),
//! brings up the External Data window, links rows to the shapes whose text is a value of the data (`data.autolink`), which gives the linked shapes a data graphic, and says how far it got.
//! A file that cannot be imported says why, offers Custom Import and changes nothing. Each phase runs in a frame after the one that showed it.

use std::collections::HashSet;

use diacraft_engine::doc::ShapeType;
use diacraft_engine::draw::{TextField, shown_text_view};
use egui::{Context, Id, Key, Modifiers, RichText, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::data_file::{self, FileKind, PathBox, Seen, Wanted};
use crate::data_selector::{self, Selector};
use crate::theme::{self, Tokens, size};

/// The command that links rows to shapes by their values.
const AUTOLINK: &str = "data.autolink";

/// The most rows of a data set, and the most shapes of a page, read to find the column to link by.
const MOST_ROWS: usize = 16_384;
const MOST_SHAPES: usize = 4_096;

/// The phases of the progress box, in order.
const PHASES: [&str; 4] = ["Identify source data", "Import rows", "Link data to diagram shapes", "Apply data graphics"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Outcome {
    #[default]
    Waiting,
    Done,
    Skipped,
    Failed,
}

impl Outcome {
    fn word(self) -> &'static str {
        match self {
            Outcome::Waiting => "waiting",
            Outcome::Done => "done",
            Outcome::Skipped => "skipped",
            Outcome::Failed => "failed",
        }
    }

    /// What the progress box shows beside the phase.
    fn shown(self) -> &'static str {
        match self {
            Outcome::Waiting => "...",
            Outcome::Done => "Done",
            Outcome::Skipped => "Skipped",
            Outcome::Failed => "Failed",
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Phase {
    outcome: Outcome,
    words: String,
}

impl Phase {
    fn done(words: impl Into<String>) -> Phase {
        Phase { outcome: Outcome::Done, words: words.into() }
    }

    fn skipped(words: impl Into<String>) -> Phase {
        Phase { outcome: Outcome::Skipped, words: words.into() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// The box that takes the file.
    Box,
    Running,
    Done,
    /// The file could not be imported.
    Failed,
}

impl Stage {
    fn word(self) -> &'static str {
        match self {
            Stage::Box => "box",
            Stage::Running => "running",
            Stage::Done => "done",
            Stage::Failed => "failed",
        }
    }
}

enum Act {
    Close,
    Done,
    Browse,
    PathChanged,
    CustomImport,
}

/// Quick Import, from its box to the end of its progress.
pub(crate) struct Quick {
    stage: Stage,
    file: PathBox,
    phases: [Phase; 4],
    /// The phase that runs next.
    next: usize,
    /// The data set made.
    set: Option<u32>,
    /// How many shapes got a data graphic.
    graphics: usize,
    message: Option<String>,
}

impl Quick {
    fn new() -> Quick {
        Quick { stage: Stage::Box, file: PathBox::default(), phases: Default::default(), next: 0, set: None, graphics: 0, message: None }
    }

    /// Whether a chooser is open or the phases are running.
    pub(crate) fn working(&self) -> bool {
        self.file.choosing() || self.stage == Stage::Running
    }

    fn path(&self) -> &str {
        self.file.path.trim()
    }

    /// What `data.preview` and `data.import` are given: the file, and its kind by its name.
    fn params(&self) -> Value {
        json!({"kind": FileKind::of_path(self.path()).word(), "path": self.path()})
    }

    /// Done on the box: the phases start.
    fn start(&mut self) {
        if self.path().is_empty() {
            self.message = Some("Choose the file to import.".to_owned());
            return;
        }
        self.message = None;
        self.stage = Stage::Running;
    }

    /// Runs the next phase. A file that cannot be read or imported ends the run: nothing was changed.
    fn step(&mut self, app: &mut DiacraftApp) {
        let n = self.next;
        let ran = match n {
            0 => self.identify(app),
            1 => self.import_rows(app),
            2 => Ok(self.link_rows(app)),
            _ => Ok(self.graphics_applied()),
        };
        match ran {
            Ok(phase) => {
                if let Some(slot) = self.phases.get_mut(n) {
                    *slot = phase;
                }
                self.next = n.saturating_add(1);
                if self.next >= PHASES.len() {
                    self.stage = Stage::Done;
                }
            }
            Err(words) => {
                if let Some(slot) = self.phases.get_mut(n) {
                    *slot = Phase { outcome: Outcome::Failed, words: words.clone() };
                }
                self.stage = Stage::Failed;
                self.message = Some(named(&words, self.path()));
            }
        }
    }

    fn identify(&self, app: &mut DiacraftApp) -> Result<Phase, String> {
        let preview = data_file::preview(app, &self.params())?;
        match preview.refusal {
            Some(refusal) => Err(refusal),
            None => Ok(Phase::done(format!("{} columns, {} rows", preview.headings.len(), preview.row_count))),
        }
    }

    fn import_rows(&mut self, app: &mut DiacraftApp) -> Result<Phase, String> {
        let answer = app.execute("data.import", &self.params()).map_err(|e| data_file::words(&e))?;
        self.set = answer["set"].as_u64().and_then(|n| u32::try_from(n).ok());
        app.imported_data_file(&self.file);
        app.set_notice(&data_selector::said_of_import(&answer, self.path()));
        app.show_external_data();
        Ok(Phase::done(format!("{} rows", answer["sets"][0]["rows"].as_u64().unwrap_or(0))))
    }

    /// Links rows to the shapes of the page on view whose text is a value of the data. The import stands whatever comes of it.
    fn link_rows(&mut self, app: &mut DiacraftApp) -> Phase {
        if diacraft_engine::find_command(AUTOLINK).is_none() {
            return Phase::skipped("This version does not link rows to shapes yet.");
        }
        let (Some(set), Some(page)) = (self.set, app.current_page()) else { return Phase::skipped("There is no page to link on.") };
        let Some(column) = column_for_page(app, set, page) else {
            return Phase::skipped("No shape on this page has a value of the data as its text.");
        };
        match app.execute(AUTOLINK, &json!({"set": set, "page": page, "rules": [{"column": column, "to": "text"}]})) {
            Ok(answer) => {
                let linked = answer["linked"].as_array().map_or(0, Vec::len);
                self.graphics = answer["graphics"].as_array().map_or(0, Vec::len);
                if linked == 0 {
                    Phase::skipped("No shape was linked.")
                } else {
                    Phase::done(format!("{linked} {} linked by the column {column}", if linked == 1 { "shape" } else { "shapes" }))
                }
            }
            Err(error) => Phase { outcome: Outcome::Failed, words: data_file::words(&error) },
        }
    }

    /// `data.autolink` gives the shapes it links their data graphic: this phase says how many got one.
    fn graphics_applied(&self) -> Phase {
        match self.graphics {
            0 => Phase::skipped("No shape got a data graphic."),
            1 => Phase::done("1 shape shows its data"),
            n => Phase::done(format!("{n} shapes show their data")),
        }
    }

    // ---------------------------------------------------------------------------------------------------------- what a frame asked

    /// Escape closes it. Enter is Done on the box and closes the finished progress. A list that is open takes the keys itself.
    fn keys(&self, ctx: &Context) -> Vec<Act> {
        let mut acts = Vec::new();
        if egui::Popup::is_any_open(ctx) {
            return acts;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            acts.push(Act::Close);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            match self.stage {
                Stage::Box => acts.push(Act::Done),
                Stage::Done => acts.push(Act::Close),
                Stage::Running | Stage::Failed => {}
            }
        }
        acts
    }

    /// Does what the frame asked. → whether Quick Import is done with.
    fn act(&mut self, app: &mut DiacraftApp, ctx: &Context, act: Act) -> bool {
        match act {
            Act::Close => return true,
            Act::Done => self.start(),
            Act::PathChanged => self.message = None,
            Act::Browse => {
                if let Err(words) = app.browse_data_file(ctx, &mut self.file, Wanted::Any) {
                    self.message = Some(words);
                }
            }
            Act::CustomImport => {
                app.ui.data.selector = Some(Box::new(Selector::on_file(std::mem::take(&mut self.file))));
                ctx.request_repaint();
                return true;
            }
        }
        false
    }

    // ---------------------------------------------------------------------------------------------------------- drawing

    fn draw(&mut self, ui: &mut Ui, t: &Tokens, recent: &[String], seen: &mut Seen, acts: &mut Vec<Act>) {
        let title = if self.stage == Stage::Box { "Quick Import" } else { "Quick Import Data" };
        ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
        ui.add_space(6.0);
        match self.stage {
            Stage::Box => {
                let asked = self.file.show(ui, t, "Workbook", "data.quick", recent, seen);
                if asked.changed {
                    acts.push(Act::PathChanged);
                }
                if asked.browse {
                    acts.push(Act::Browse);
                }
                self.message_line(ui, t, seen);
            }
            Stage::Running | Stage::Done => self.progress(ui, t, seen),
            Stage::Failed => {
                self.message_line(ui, t, seen);
                let words = "Nothing was imported. Custom Import can import the file with more choices.";
                ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            }
        }
        ui.add_space(10.0);
        self.buttons(ui, seen, acts);
    }

    fn message_line(&self, ui: &mut Ui, t: &Tokens, seen: &mut Seen) {
        let Some(message) = &self.message else { return };
        ui.add_space(4.0);
        let said = ui.add(egui::Label::new(RichText::new(message).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("data.quick.message".to_owned(), said.rect, true));
        ui.add_space(4.0);
    }

    fn progress(&self, ui: &mut Ui, t: &Tokens, seen: &mut Seen) {
        for (n, (name, phase)) in PHASES.iter().zip(&self.phases).enumerate() {
            let row = ui
                .horizontal(|ui| {
                    let mark = RichText::new(phase.outcome.shown()).font(theme::font(size::LABEL)).color(t.text_dim);
                    ui.add_sized(vec2(56.0, 18.0), egui::Label::new(mark));
                    ui.label(RichText::new(*name).font(theme::font(size::LABEL)).color(t.text));
                })
                .response;
            seen.push((format!("data.quick.phase.{n}"), row.rect, true));
            if !phase.words.is_empty() {
                ui.indent(("data_phase", n), |ui| {
                    ui.add(egui::Label::new(RichText::new(&phase.words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                });
            }
        }
    }

    fn buttons(&self, ui: &mut Ui, seen: &mut Seen, acts: &mut Vec<Act>) {
        ui.horizontal_wrapped(|ui| {
            // The dialog's help button and F1 open the topic's section on the dialog.
            crate::widgets::dialog_help(ui, "quick_import", None);
            let mut button = |ui: &mut Ui, label: &str, name: &str, enabled: bool| {
                let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                seen.push((name.to_owned(), b.rect, enabled));
                b.clicked()
            };
            match self.stage {
                Stage::Box => {
                    if button(ui, "Done", "data.quick.done", true) {
                        acts.push(Act::Done);
                    }
                    if button(ui, "Cancel", "data.quick.cancel", true) {
                        acts.push(Act::Close);
                    }
                }
                Stage::Running | Stage::Done => {
                    // Nothing runs that could be stopped: each phase is over within a frame.
                    button(ui, "Cancel", "data.quick.cancel", false);
                    if button(ui, "Close", "data.quick.close", true) {
                        acts.push(Act::Close);
                    }
                    if button(ui, "Done", "data.quick.done", self.stage == Stage::Done) {
                        acts.push(Act::Close);
                    }
                }
                Stage::Failed => {
                    if button(ui, "Custom Import", "data.quick.custom", true) {
                        acts.push(Act::CustomImport);
                    }
                    if button(ui, "Close", "data.quick.close", true) {
                        acts.push(Act::Close);
                    }
                }
            }
        });
    }

    fn state(&self, recent: &[String]) -> Value {
        let phases: Vec<Value> =
            PHASES.iter().zip(&self.phases).map(|(name, phase)| json!({"name": name, "state": phase.outcome.word(), "words": phase.words})).collect();
        json!({"stage": self.stage.word(), "path": self.file.path, "recent": recent, "set": self.set, "message": self.message, "phases": phases})
    }
}

/// `words` with the file's name in front, when they do not name it.
fn named(words: &str, path: &str) -> String {
    let name = data_file::name_of(path);
    if words.contains(&name) { words.to_owned() } else { format!("{name}: {words}") }
}

/// **The rule that picks the column Quick Import links by** (a project rule until the reference's own is read): the first column, from the left, in which at least one value is
/// the text of a shape of the page. `rows` holds each row's values in the order of `columns`.
fn column_to_link_by<'a>(columns: &'a [String], rows: &[Vec<String>], texts: &HashSet<String>) -> Option<&'a str> {
    let shown = |n: usize| rows.iter().any(|row| row.get(n).is_some_and(|value| !value.is_empty() && texts.contains(value)));
    columns.iter().enumerate().find(|(n, _)| shown(*n)).map(|(_, column)| column.as_str())
}

/// The text a shape shows: its characters, with each field's text where the field stands.
fn shown_words(chars: &str, fields: &[TextField]) -> String {
    let mut words = String::new();
    let mut fields = fields.iter().peekable();
    for (n, c) in chars.chars().enumerate() {
        while let Some(field) = fields.next_if(|f| f.at <= n) {
            words.push_str(&field.text);
        }
        words.push(c);
    }
    fields.for_each(|f| words.push_str(&f.text));
    words
}

/// The texts of the shapes of page `page`, as Link Data compares them.
fn shape_texts(app: &DiacraftApp, page: u32) -> HashSet<String> {
    let Some(doc) = app.session().document() else { return HashSet::new() };
    let Some(held) = doc.page(page) else { return HashSet::new() };
    held.shapes
        .iter()
        .filter(|s| !s.del && s.kind != ShapeType::Guide)
        .take(MOST_SHAPES)
        .filter_map(|s| shown_text_view(doc, page, s.id))
        .map(|view| shown_words(&view.chars, &view.fields))
        .filter(|words| !words.is_empty())
        .collect()
}

/// The identity of the column of data set `set` to link page `page` by, when there is one.
fn column_for_page(app: &mut DiacraftApp, set: u32, page: u32) -> Option<String> {
    let texts = shape_texts(app, page);
    if texts.is_empty() {
        return None;
    }
    let answer = app.execute("data.rows", &json!({"set": set, "count": MOST_ROWS})).ok()?;
    let strings =
        |value: &Value| -> Vec<String> { value.as_array().into_iter().flatten().map(|v| v.as_str().unwrap_or_default().to_owned()).collect() };
    let columns = strings(&answer["columns"]);
    let rows: Vec<Vec<String>> = answer["rows"].as_array().into_iter().flatten().map(|row| strings(&row["values"])).collect();
    column_to_link_by(&columns, &rows, &texts).map(str::to_owned)
}

impl DiacraftApp {
    /// Opens Quick Import's box.
    pub(crate) fn open_quick_import(&mut self) {
        self.ui.data.selector = None;
        self.ui.data.quick = Some(Box::new(Quick::new()));
    }

    pub(crate) fn close_quick_import(&mut self) {
        self.ui.data.quick = None;
    }

    /// What `ui.inspect` says of Quick Import (`null` while it is closed).
    pub(crate) fn quick_import_state(&self) -> Value {
        let recent = self.ui.data.recent.offered(Wanted::Any);
        self.ui.data.quick.as_ref().map_or(Value::Null, |q| q.state(&recent))
    }

    pub(crate) fn quick_import_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut quick) = self.ui.data.quick.take() else { return };
        match quick.file.poll() {
            Ok(true) => quick.message = None,
            Ok(false) => {}
            Err(words) => quick.message = Some(words),
        }
        let recent = self.ui.data.recent.offered(Wanted::Any);
        let width = (ctx.content_rect().width() - 60.0).clamp(300.0, 460.0);
        // The phases run only once the box that shows them has been drawn.
        let was_running = quick.stage == Stage::Running;
        let mut seen: Seen = Vec::new();
        let mut acts = Vec::new();
        let modal = egui::Modal::new(Id::unique("quick_import_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            quick.draw(ui, &t, &recent, &mut seen, &mut acts);
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        seen.push(("data.quick.dialog".to_owned(), modal.response.rect, true));
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        acts.extend(quick.keys(ctx));
        for act in acts {
            if quick.act(self, ctx, act) {
                return;
            }
        }
        if was_running && quick.stage == Stage::Running {
            quick.step(self);
        }
        if quick.stage == Stage::Running {
            ctx.request_repaint();
        }
        self.ui.data.quick = Some(quick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| (*w).to_owned()).collect()
    }

    #[test]
    fn the_first_column_from_the_left_with_a_shapes_text_is_linked_by() {
        let columns = strings(&["ID", "Name", "Cost"]);
        let rows = vec![strings(&["1", "Ann", "12"]), strings(&["2", "Bo", "20"]), strings(&["3", "", ""])];
        let texts = |words: &[&str]| strings(words).into_iter().collect::<HashSet<_>>();
        assert_eq!(column_to_link_by(&columns, &rows, &texts(&["Bo"])), Some("Name"));
        assert_eq!(column_to_link_by(&columns, &rows, &texts(&["20", "Ann"])), Some("Name"), "the column on the left wins");
        assert_eq!(column_to_link_by(&columns, &rows, &texts(&["2", "Ann"])), Some("ID"));
        assert_eq!(column_to_link_by(&columns, &rows, &texts(&["bo"])), None, "the text is matched exactly");
        assert_eq!(column_to_link_by(&columns, &rows, &texts(&[""])), None, "an empty value is nobody's text");
    }

    #[test]
    fn a_shapes_text_is_read_with_its_fields_where_they_stand() {
        let field = |at: usize, text: &str| TextField { at, ix: 0, text: text.to_owned() };
        assert_eq!(shown_words("ab", &[]), "ab");
        assert_eq!(shown_words("ab", &[field(0, "1"), field(1, "2")]), "1a2b");
        assert_eq!(shown_words("ab", &[field(2, "!")]), "ab!");
        assert_eq!(shown_words("", &[field(0, "x")]), "x");
    }

    #[test]
    fn a_message_names_the_file_once() {
        assert_eq!(named("the table has no data rows", "/a/b/c.csv"), "c.csv: the table has no data rows");
        assert_eq!(named("c.csv: file not found", "/a/b/c.csv"), "c.csv: file not found");
    }
}
