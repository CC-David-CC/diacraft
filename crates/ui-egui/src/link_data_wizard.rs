//! Link Data in the window: the **Automatic Link** wizard (Data, Advanced Data Linking, Link Data),
//! the question before a link takes another's place and **Unlink from Row** on a shape's menu. Each ends in
//! one engine command (`data.autolink`, `data.link`, `data.unlink`), which matches, writes the fields and names the undo step: the window only asks.
//!
//! **The wizard** has two pages. The first asks which shapes to look at: **All shapes on this page**, or **Selected shapes** while some are selected, which is then how it starts.
//! The second is the one the specification pictures, "Automatically link row to shape if:", with a **Data Column**, **equals** and a **Shape Field** for each pair, **and** to add a
//! pair (eight at most), **Delete** to take one away, and **Replace existing links**, which starts as the data set's rule says. It starts with the pairs the set kept from its
//! last run, else its first column against the shape's text. Which pages there are and in what order is ours until census ask 5 reads the reference's ([`PAGES`]).
//!
//! **The question** (`window.linkRow`) is asked where the data set's rule is Prompt on existing link and a shape named holds another row of the set: **Replace** links it,
//! **Cancel** changes nothing. Under Never the engine refuses in words and under Always it replaces, so neither asks. Its words are ours until census ask 4 reads the reference's
//! ([`question_words`]).

use std::collections::HashSet;

use diacraft_engine::doc::Document;
use diacraft_engine::doc::data_sets::{DataSet, LinkReplace, LinkTarget, MAX_LINK_RULES, MAX_SHAPES_PER_DATA_COMMAND};
use diacraft_engine::draw::shapedata;
use diacraft_engine::{EngineError, Result, shown};
use egui::{Align, Context, Id, Key, Layout, Modifiers, Rect, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::ask::Card;
use crate::insert_links::heading;
use crate::shape_data::words;
use crate::theme::{self, Tokens, size};

/// The pages of the wizard, in order. The specification gives the page of the pairs and the buttons Back and Next; which pages there are and in what order waits for census
/// ask 5, so a reading changes this list.
const PAGES: [Step; 2] = [Step::Shapes, Step::Pairs];

/// The most Shape Data fields the Shape Field list offers.
const MOST_FIELDS: usize = 256;

/// The most characters of a name (a data set's, a column's or a field's) the window repeats.
const NAME_CHARS: usize = 40;

/// The height of a row of pairs.
const ROW_H: f32 = 24.0;

/// The widths of the word between a pair's two lists and of its Delete button.
const EQUALS_W: f32 = 44.0;
const DELETE_W: f32 = 60.0;

/// A page of the wizard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// Which shapes to look at.
    Shapes,
    /// Which column equals which field.
    Pairs,
}

impl Step {
    fn name(self) -> &'static str {
        match self {
            Step::Shapes => "shapes",
            Step::Pairs => "pairs",
        }
    }
}

/// What a pair compares its data column with: the shape's text, its name, or its Shape Data field of a label.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    Text,
    Name,
    Field(String),
}

impl Target {
    /// What the Shape Field list says of it.
    fn caption(&self) -> String {
        match self {
            Target::Text => "Shape text".to_owned(),
            Target::Name => "Shape name".to_owned(),
            Target::Field(label) => shown(label, NAME_CHARS),
        }
    }
}

/// A pair of the second page: the column's identity and what it is compared with.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Pair {
    column: String,
    target: Target,
}

impl Pair {
    /// The pair as `data.autolink` takes it.
    fn json(&self) -> Value {
        match &self.target {
            Target::Text => json!({"column": self.column, "to": "text"}),
            Target::Name => json!({"column": self.column, "to": "name"}),
            Target::Field(label) => json!({"column": self.column, "to": "field", "label": label}),
        }
    }
}

/// The wizard while it is open.
#[derive(Clone, Debug)]
struct Wizard {
    /// The data set it links, and its name.
    set: u32,
    name: String,
    /// The page whose shapes it looks at.
    page: u32,
    /// The index in [`PAGES`] of the page in view.
    at: usize,
    /// Whether only the shapes selected are looked at, and those that were selected when it opened.
    selection_only: bool,
    selected: Vec<u32>,
    /// The columns the Data Column list offers: each one's identity and heading.
    columns: Vec<(String, String)>,
    /// The labels of the Shape Data fields the Shape Field list offers.
    fields: Vec<String>,
    pairs: Vec<Pair>,
    replace: bool,
    /// What the engine refused, said in the dialog.
    error: Option<String>,
}

impl Wizard {
    fn step(&self) -> Step {
        PAGES.get(self.at).copied().unwrap_or(Step::Pairs)
    }

    fn is_last(&self) -> bool {
        self.at + 1 >= PAGES.len()
    }

    /// One more pair: the first column no pair has yet, else the first, against the shape's text.
    fn another_pair(&self) -> Option<Pair> {
        let free = self.columns.iter().find(|(identity, _)| !self.pairs.iter().any(|p| p.column == *identity));
        free.or_else(|| self.columns.first()).map(|(identity, _)| Pair { column: identity.clone(), target: Target::Text })
    }

    /// What `data.autolink` is asked.
    fn params(&self) -> Value {
        let rules: Vec<Value> = self.pairs.iter().map(Pair::json).collect();
        let mut params = json!({"set": self.set, "page": self.page, "rules": rules, "replace": self.replace});
        if self.selection_only {
            params["shapes"] = json!(self.selected);
        }
        params
    }
}

/// The question before a link takes another's place, while it is open.
#[derive(Clone, Debug)]
struct Question {
    set: u32,
    row: u32,
    page: u32,
    shapes: Vec<u32>,
    /// The data set's name, and how many of the shapes hold another of its rows.
    name: String,
    taken: usize,
}

/// The wizard and the question, while they are open.
#[derive(Default)]
pub struct LinkDataState {
    wizard: Option<Wizard>,
    question: Option<Question>,
}

impl LinkDataState {
    /// Whether the wizard or the question is on the screen.
    pub(crate) fn is_open(&self) -> bool {
        self.wizard.is_some() || self.question.is_some()
    }
}

/// What a press in the wizard asks for.
#[derive(Clone, Copy)]
enum Press {
    Cancel,
    Back,
    Next,
    Finish,
}

/// The names and places of what the wizard drew, for [`DiacraftApp::note`].
type Drawn = Vec<(String, Rect, bool)>;

fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

/// A whole number of `p` that may be left out.
fn whole(p: &Map<String, Value>, key: &str, cmd: &str) -> Result<Option<u32>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number"))),
    }
}

/// A true or false of `p` that may be left out.
fn truth(p: &Map<String, Value>, key: &str, cmd: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// The `shapes` of `p`, 1 to [`MAX_SHAPES_PER_DATA_COMMAND`] shape ids, that may be left out.
fn shape_list(p: &Map<String, Value>, cmd: &str) -> Result<Option<Vec<u32>>> {
    let wrong = || bad(cmd, format!("`shapes` must be an array of 1 to {MAX_SHAPES_PER_DATA_COMMAND} shape ids"));
    let items = match p.get("shapes") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Array(items)) if !items.is_empty() && items.len() <= MAX_SHAPES_PER_DATA_COMMAND => items,
        Some(_) => return Err(wrong()),
    };
    items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)).collect::<Result<Vec<u32>>>().map(Some)
}

/// The data set Link Data works on when none is named: the one whose tab the External Data window has in front, else, when no data set has a tab, the first.
fn front_set(doc: &Document) -> Option<u32> {
    crate::external_data::tabs_of(doc).1.or_else(|| doc.data_sets.tab_order().first().copied())
}

/// The columns the Data Column list offers: those shown, as the window orders them, or all of a data set that shows none.
fn column_choices(data: &DataSet) -> Vec<(String, String)> {
    let all = data.columns_in_window();
    let any_shown = all.iter().any(|c| c.visible);
    all.into_iter().filter(|c| c.visible || !any_shown).map(|c| (c.identity.to_string(), c.display_name.to_string())).collect()
}

/// The labels of the Shape Data fields of the page's shapes and of the shapes selected, each once, at most [`MOST_FIELDS`]; a hidden field is left out, which Link Data does
/// not read.
fn field_choices(doc: &Document, page: u32, selected: &[u32]) -> Vec<String> {
    let top = doc.page(page).into_iter().flat_map(|p| p.shapes.iter().filter(|s| !s.del).map(|s| s.id));
    let mut seen = HashSet::new();
    let mut labels = Vec::new();
    for id in top.chain(selected.iter().copied()).take(MAX_SHAPES_PER_DATA_COMMAND) {
        let Ok(listed) = shapedata::read_fields(doc, page, id) else { continue };
        for field in listed.fields {
            if labels.len() >= MOST_FIELDS {
                return labels;
            }
            if !field.invisible && !field.label.is_empty() && seen.insert(field.label.clone()) {
                labels.push(field.label);
            }
        }
    }
    labels
}

/// The pairs the wizard starts with: those the data set kept from its last run, when the list offers every column they name, else one pair of the first column against the
/// shape's text.
fn starting_pairs(data: &DataSet, columns: &[(String, String)]) -> Vec<Pair> {
    let kept: Option<Vec<Pair>> = data
        .link_rules()
        .iter()
        .map(|rule| {
            columns.iter().any(|(identity, _)| identity.as_str() == &*rule.column).then(|| Pair {
                column: rule.column.to_string(),
                target: match &rule.target {
                    LinkTarget::Text => Target::Text,
                    LinkTarget::Name => Target::Name,
                    LinkTarget::Field(label) => Target::Field(label.to_string()),
                },
            })
        })
        .collect();
    match kept {
        Some(pairs) if !pairs.is_empty() => pairs,
        _ => columns.first().map(|(identity, _)| Pair { column: identity.clone(), target: Target::Text }).into_iter().collect(),
    }
}

/// What the status bar says after a run: how many shapes were linked, and how many matched a row and kept the one they had, or were passed over on a locked layer.
fn linked_words(answer: &Value, set: &str) -> String {
    let listed = |key: &str| answer.get(key).and_then(Value::as_array).map_or(0, Vec::len);
    let (linked, kept) = (listed("linked"), listed("kept"));
    let locked = answer.get("locked").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
    let shapes = |n: usize| if n == 1 { "1 shape".to_owned() } else { format!("{n} shapes") };
    let mut said =
        if linked == 0 && kept == 0 { format!("No shape matched a row of {set}.") } else { format!("Linked {} to rows of {set}.", shapes(linked)) };
    if kept > 0 {
        let what = if kept == 1 { "the link it had" } else { "the links they had" };
        said = format!("{said} {} kept {what}.", shapes(kept));
    }
    if locked > 0 {
        let (layer, was) = if locked == 1 { ("a locked layer", "was") } else { ("locked layers", "were") };
        said = format!("{said} {} on {layer} {was} passed over.", shapes(locked));
    }
    said
}

/// The words of the question, a heading and the line under it: the data set's name, how many shapes are to be linked and how many of them hold another row of the set. Ours
/// until census ask 4 reads the reference's, so a reading changes this function.
fn question_words(set: &str, shapes: usize, taken: usize) -> (String, &'static str) {
    match (shapes, taken) {
        (1, _) => (format!("This shape is already linked to a row of {set}."), "Replace the link?"),
        (_, 1) => (format!("One of these shapes is already linked to a row of {set}."), "Replace the link?"),
        (_, n) => (format!("{n} of these shapes are already linked to rows of {set}."), "Replace the links?"),
    }
}

impl DiacraftApp {
    /// Whether Link Data can run: the drawing holds a data set.
    pub(crate) fn link_data_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("data.autolink")
    }

    /// Whether a row can be linked to the shapes selected.
    pub(crate) fn link_row_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("data.link")?;
        if self.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }

    /// Whether Unlink from Row can run: a shape selected is linked to a row of a data set.
    pub(crate) fn unlink_row_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("data.unlink")?;
        let selection = self.selection();
        if selection.is_empty() {
            return Err("nothing is selected".to_owned());
        }
        let linked = self
            .ui
            .edit
            .selection_page()
            .zip(self.session().document())
            .is_some_and(|(page, doc)| doc.data_sets.iter().any(|set| selection.iter().any(|&shape| set.row_of_shape(page, shape).is_some())));
        if linked { Ok(()) } else { Err("the shapes selected are not linked to a row of a data set".to_owned()) }
    }

    /// `window.linkData {set?, close?}`.
    pub(crate) fn link_data_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.linkData";
        if truth(p, "close", ID)?.unwrap_or(false) {
            self.ui.link_data.wizard = None;
            return Ok(());
        }
        let set = whole(p, "set", ID)?;
        self.open_link_data(set)
    }

    /// Opens the wizard for the data set `set`, or the one in front. An open wizard stays as it is.
    fn open_link_data(&mut self, set: Option<u32>) -> Result<()> {
        const ID: &str = "window.linkData";
        if self.ui.link_data.wizard.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad(ID, "no page is on view"))?;
        let selected = self.selection().to_vec();
        let doc = self.session.document().ok_or_else(|| bad(ID, "no document open"))?;
        let set = match set {
            Some(set) => set,
            None => front_set(doc).ok_or_else(|| bad(ID, "the drawing holds no data set"))?,
        };
        let data = doc.data_sets.get(set).ok_or_else(|| bad(ID, format!("no data set has id {set}")))?;
        let columns = column_choices(data);
        let pairs = starting_pairs(data, &columns);
        let mut fields = field_choices(doc, page, &selected);
        for pair in &pairs {
            if let Target::Field(label) = &pair.target
                && !fields.contains(label)
            {
                fields.push(label.clone());
            }
        }
        let wizard = Wizard {
            set,
            name: data.name().to_owned(),
            page,
            at: 0,
            selection_only: !selected.is_empty(),
            selected,
            columns,
            fields,
            pairs,
            replace: data.settings().replace_links != LinkReplace::Never,
            error: None,
        };
        self.ui.link_data.wizard = Some(wizard);
        Ok(())
    }

    /// Finish: one `data.autolink`, the wizard closes and the status bar says what it did; a refusal is said in the wizard, which stays.
    fn finish_link_data(&mut self) {
        let Some(wizard) = self.ui.link_data.wizard.clone() else { return };
        match self.execute("data.autolink", &wizard.params()) {
            Ok(answer) => {
                self.ui.link_data.wizard = None;
                self.set_drawing_notice(&linked_words(&answer, &shown(&wizard.name, NAME_CHARS)));
            }
            Err(e) => {
                if let Some(open) = self.ui.link_data.wizard.as_mut() {
                    open.error = Some(words(&e));
                }
            }
        }
    }

    /// `window.linkRow {set, row, shapes?, page?, replace?, close?}`: links a row to shapes as `data.link` does, asking first where the data set's rule is Prompt on existing
    /// link and a shape holds another of its rows.
    pub(crate) fn link_row_command(&mut self, p: &Map<String, Value>) -> Result<Value> {
        const ID: &str = "window.linkRow";
        if truth(p, "close", ID)?.unwrap_or(false) {
            self.ui.link_data.question = None;
            return Ok(json!({}));
        }
        let set = whole(p, "set", ID)?.ok_or_else(|| bad(ID, "missing `set`"))?;
        let row = whole(p, "row", ID)?.ok_or_else(|| bad(ID, "missing `row`"))?;
        let replace = truth(p, "replace", ID)?;
        let named = shape_list(p, ID)?;
        let page = whole(p, "page", ID)?;
        let shapes = named.unwrap_or_else(|| self.selection().to_vec());
        if shapes.is_empty() {
            return Err(bad(ID, "no shapes are selected"));
        }
        let page = match page {
            Some(page) => page,
            None => self.current_page().ok_or_else(|| bad(ID, "no page is on view"))?,
        };
        let doc = self.session.document().ok_or_else(|| bad(ID, "no document open"))?;
        let data = doc.data_sets.get(set).ok_or_else(|| bad(ID, format!("no data set has id {set}")))?;
        let taken = shapes.iter().filter(|&&shape| data.row_of_shape(page, shape).is_some_and(|held| held != row)).count();
        // Asked only where a yes could be done: a row that is not there, and a data set that takes no new link, are left to `data.link` to refuse in its words.
        let ask = replace.is_none()
            && taken > 0
            && data.settings().replace_links == LinkReplace::Prompt
            && data.read_only().is_none()
            && data.row(row).is_some();
        if ask {
            self.ui.link_data.question = Some(Question { set, row, page, name: data.name().to_owned(), shapes, taken });
            return Ok(json!({"asked": true}));
        }
        let mut params = json!({"set": set, "row": row, "shapes": shapes, "page": page});
        if let Some(replace) = replace {
            params["replace"] = json!(replace);
        }
        self.execute("data.link", &params)
    }

    /// `window.unlinkFromRow`: takes the links of the shapes selected away, which keep their fields and values, in one `data.unlink`.
    pub(crate) fn unlink_from_row(&mut self) -> Result<Value> {
        const ID: &str = "window.unlinkFromRow";
        let shapes = self.selection().to_vec();
        let page = self.current_page().ok_or_else(|| bad(ID, "no page is on view"))?;
        self.execute("data.unlink", &json!({"shapes": shapes, "page": page}))
    }

    /// The wizard and the question for the window state and the tests: `null` when closed.
    pub(crate) fn link_data_state(&self) -> Value {
        let wizard = self.ui.link_data.wizard.as_ref().map(|w| {
            json!({
                "set": w.set,
                "page": w.page,
                "step": w.step().name(),
                "scope": if w.selection_only { "selected" } else { "all" },
                "columns": w.columns.iter().map(|(identity, _)| identity).collect::<Vec<_>>(),
                "fields": w.fields,
                "pairs": w.pairs.iter().map(Pair::json).collect::<Vec<_>>(),
                "replace": w.replace,
                "error": w.error,
            })
        });
        let question = self.ui.link_data.question.as_ref().map(|q| json!({"set": q.set, "row": q.row, "page": q.page, "shapes": q.shapes}));
        json!({"wizard": wizard, "question": question})
    }

    /// The wizard and the question over the window.
    pub(crate) fn link_data_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.link_data.wizard.is_some() {
            self.link_data_dialog(ctx, t);
        }
        if self.ui.link_data.question.is_some() {
            self.link_question_card(ctx, t);
        }
    }

    fn link_data_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut w) = self.ui.link_data.wizard.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(340.0, 540.0);
        // A list that is open closes on Escape in the frame it is pressed, before the dialog could see it: whether one is open is asked before the dialog is drawn.
        let list_open = egui::Popup::is_any_open(ctx);
        let mut press = enter_press(ctx, &w, list_open);
        let mut seen = Drawn::new();
        let modal = egui::Modal::new(Id::unique("link_data_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let title = format!("Automatic Link - {}", shown(&w.name, NAME_CHARS));
            ui.add(egui::Label::new(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text)).wrap());
            ui.add_space(8.0);
            match w.step() {
                Step::Shapes => shapes_page(ui, &t, &mut w, &mut seen),
                Step::Pairs => pairs_page(ui, &t, &mut w, screen.height(), &mut seen),
            }
            if let Some(error) = &w.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("linkdata.error".to_owned(), said.rect, true));
            }
            ui.add_space(10.0);
            press = wizard_buttons(ui, &w, &mut seen).or(press);
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            press = Some(Press::Cancel);
        }
        self.after_wizard_press(w, press);
    }

    /// Does what a press in the wizard asks, which was taken out of the state while it was drawn.
    fn after_wizard_press(&mut self, mut w: Wizard, press: Option<Press>) {
        match press {
            // The wizard is not put back: it is closed.
            Some(Press::Cancel) => {}
            Some(Press::Back) => {
                w.at = w.at.saturating_sub(1);
                w.error = None;
                self.ui.link_data.wizard = Some(w);
            }
            Some(Press::Next) => {
                if !w.is_last() {
                    w.at += 1;
                }
                w.error = None;
                self.ui.link_data.wizard = Some(w);
            }
            Some(Press::Finish) => {
                self.ui.link_data.wizard = Some(w);
                self.finish_link_data();
            }
            None => self.ui.link_data.wizard = Some(w),
        }
    }

    fn link_question_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(q) = self.ui.link_data.question.clone() else { return };
        let (asked, detail) = question_words(&shown(&q.name, NAME_CHARS), q.shapes.len(), q.taken);
        let card = Card {
            id: "card_replace_link",
            heading: &asked,
            detail,
            // Yes and then No, as the census read them (2026-12-13); the question's words are ours.
            buttons: &[("Yes", "link_replace.replace", true), ("No", "link_replace.cancel", true)],
            cancel: 1,
        };
        match self.show_card(ctx, t, &card) {
            Some(0) => {
                self.ui.link_data.question = None;
                let params = json!({"set": q.set, "row": q.row, "shapes": q.shapes, "page": q.page, "replace": true});
                if let Err(e) = self.execute("data.link", &params) {
                    self.set_notice(&words(&e));
                }
            }
            Some(_) => self.ui.link_data.question = None,
            None => {}
        }
    }
}

/// Enter is Next, and Finish on the last page, while no list is open and no box or button has the keyboard.
fn enter_press(ctx: &Context, w: &Wizard, list_open: bool) -> Option<Press> {
    let free = !list_open && ctx.memory(|m| m.focused().is_none());
    (free && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))).then(|| if w.is_last() { Press::Finish } else { Press::Next })
}

/// The help button and Cancel, Back, Next and Finish; the press, if one was made.
fn wizard_buttons(ui: &mut Ui, w: &Wizard, seen: &mut Drawn) -> Option<Press> {
    let mut press = None;
    ui.horizontal(|ui| {
        crate::widgets::dialog_help(ui, "link_data", None);
        let (first, last) = (w.at == 0, w.is_last());
        for (label, name, enabled, action) in [
            ("Cancel", "linkdata.cancel", true, Press::Cancel),
            ("Back", "linkdata.back", !first, Press::Back),
            ("Next", "linkdata.next", !last, Press::Next),
            ("Finish", "linkdata.finish", last, Press::Finish),
        ] {
            let button = egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(68.0, 26.0));
            let b = ui.add_enabled(enabled, button);
            seen.push((name.to_owned(), b.rect, enabled));
            if b.clicked() {
                press = Some(action);
            }
        }
    });
    press
}

/// The first page: which shapes to look at.
fn shapes_page(ui: &mut Ui, t: &Tokens, w: &mut Wizard, seen: &mut Drawn) {
    ui.label(RichText::new("Which shapes do you want to link?").font(theme::font(size::LABEL)).color(t.text));
    ui.add_space(6.0);
    let all = ui.radio(!w.selection_only, RichText::new("All shapes on this page").font(theme::font(size::LABEL)).color(t.text));
    seen.push(("linkdata.scope.all".to_owned(), all.rect, true));
    if all.clicked() {
        w.selection_only = false;
    }
    let some = !w.selected.is_empty();
    let label = if some { format!("Selected shapes ({})", w.selected.len()) } else { "Selected shapes".to_owned() };
    let words = RichText::new(label).font(theme::font(size::LABEL)).color(crate::widgets::label_colour(t, some));
    let only = ui.add_enabled(some, egui::RadioButton::new(w.selection_only, words));
    seen.push(("linkdata.scope.selected".to_owned(), only.rect, some));
    if only.clicked() {
        w.selection_only = true;
    }
}

/// A part of a row of pairs, `width` wide.
fn part(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(vec2(width, ROW_H), Layout::left_to_right(Align::Center), |ui| {
        ui.set_width(width);
        add(ui);
    });
}

/// The second page: the pairs, **and**, and **Replace existing links**.
fn pairs_page(ui: &mut Ui, t: &Tokens, w: &mut Wizard, screen_height: f32, seen: &mut Drawn) {
    ui.label(RichText::new("Automatically link row to shape if:").font(theme::font(size::LABEL)).color(t.text));
    ui.add_space(6.0);
    let gap = ui.spacing().item_spacing;
    // The two lists share what the word between them, Delete and the scroll bar leave.
    let list_width = ((ui.available_width() - EQUALS_W - DELETE_W - 3.0 * gap.x - 16.0) / 2.0).max(70.0);
    ui.horizontal(|ui| {
        part(ui, list_width, |ui| heading(ui, t, "Data Column"));
        part(ui, EQUALS_W, |_| {});
        part(ui, list_width, |ui| heading(ui, t, "Shape Field"));
    });
    // Eight pairs may be taller than the window leaves room for: only they scroll.
    let rows = w.pairs.len() as f32;
    let list_height = (rows * (ROW_H + gap.y)).min((screen_height - 290.0).max(2.0 * (ROW_H + gap.y)));
    let mut delete = None;
    let several = w.pairs.len() > 1;
    let Wizard { pairs, columns, fields, .. } = w;
    egui::ScrollArea::vertical().id_salt("link_data_pairs").max_height(list_height).min_scrolled_height(list_height).show(ui, |ui| {
        for (at, pair) in pairs.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                part(ui, list_width, |ui| column_list(ui, at, pair, columns, list_width, seen));
                part(ui, EQUALS_W, |ui| {
                    ui.label(RichText::new("equals").font(theme::font(size::LABEL)).color(t.text));
                });
                part(ui, list_width, |ui| field_list(ui, at, pair, fields, list_width, seen));
                let button = egui::Button::new(RichText::new("Delete").font(theme::font(size::LABEL))).min_size(vec2(DELETE_W, ROW_H));
                let b = ui.add_enabled(several, button);
                seen.push((format!("linkdata.delete.{at}"), b.rect, several));
                if b.clicked() {
                    delete = Some(at);
                }
            });
        }
    });
    if let Some(at) = delete
        && at < w.pairs.len()
    {
        w.pairs.remove(at);
        w.error = None;
    }
    let more = w.pairs.len() < MAX_LINK_RULES;
    let and = ui.add_enabled(more, egui::Button::new(RichText::new("and").font(theme::font(size::LABEL))).min_size(vec2(60.0, ROW_H)));
    seen.push(("linkdata.and".to_owned(), and.rect, more));
    if and.clicked()
        && let Some(pair) = w.another_pair()
    {
        w.pairs.push(pair);
        w.error = None;
    }
    ui.add_space(6.0);
    let replace = ui.checkbox(&mut w.replace, RichText::new("Replace existing links").font(theme::font(size::LABEL)).color(t.text));
    seen.push(("linkdata.replace".to_owned(), replace.rect, true));
}

/// The Data Column list of the pair `at`.
fn column_list(ui: &mut Ui, at: usize, pair: &mut Pair, columns: &[(String, String)], width: f32, seen: &mut Drawn) {
    let chosen = columns.iter().find(|(identity, _)| *identity == pair.column).map_or_else(String::new, |(_, heading)| shown(heading, NAME_CHARS));
    let list = egui::ComboBox::from_id_salt(("link_data_column", at))
        .selected_text(RichText::new(chosen).font(theme::font(size::LABEL)))
        .width(width - 8.0)
        .truncate();
    let out = list.show_ui(ui, |ui| {
        for (n, (identity, heading)) in columns.iter().enumerate() {
            let entry = ui.selectable_label(*identity == pair.column, shown(heading, NAME_CHARS));
            seen.push((format!("linkdata.column.{at}.{n}"), entry.rect, true));
            if entry.clicked() {
                pair.column.clone_from(identity);
            }
        }
    });
    out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Data Column"));
    seen.push((format!("linkdata.column.{at}"), out.response.rect, true));
}

/// The Shape Field list of the pair `at`: the shape's text, its name, and the fields the shapes have.
fn field_list(ui: &mut Ui, at: usize, pair: &mut Pair, fields: &[String], width: f32, seen: &mut Drawn) {
    let list = egui::ComboBox::from_id_salt(("link_data_field", at))
        .selected_text(RichText::new(pair.target.caption()).font(theme::font(size::LABEL)))
        .width(width - 8.0)
        .truncate();
    let out = list.show_ui(ui, |ui| {
        let choices = [Target::Text, Target::Name].into_iter().chain(fields.iter().cloned().map(Target::Field));
        for (n, choice) in choices.enumerate() {
            let entry = ui.selectable_label(choice == pair.target, choice.caption());
            seen.push((format!("linkdata.field.{at}.{n}"), entry.rect, true));
            if entry.clicked() {
                pair.target = choice;
            }
        }
    });
    out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Shape Field"));
    seen.push((format!("linkdata.field.{at}"), out.response.rect, true));
}
