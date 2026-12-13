//! The Data Graphic Fields pane, which Data, Show/Hide, Data Graphic Fields opens,
//! and what the Data tab's gallery, Position and Configure ask of it.
//!
//! **What it shows**: the line "Choose column fields to apply data graphics", then a node for each data set of the drawing, under its name, with its columns, in the order of the
//! External Data window's tabs, and then the node **Shape Data** with the fields of the page's shapes that no column names (the rules are the engine's
//! and -7). Each field has a check box and its name.
//!
//! **A check box** is ticked when every shape asked about shows the field, and holds a dash when some do. The shapes asked about are those selected, or with none selected the shapes
//! that hold the field. A press sends `data_graphic.field`: it shows the field on them, or hides it when every one shows it.
//!
//! **A press on a name** highlights the field (`window.dataField`). The Data Graphics gallery, Position and Configure act on the highlighted field, and it stays highlighted when the
//! pane is closed. A field is one name in any letter case, as a data graphic reads it, so two nodes that list it are highlighted together.
//!
//! **Position** (`window.dataGraphicPosition`) sends `data_graphic.position` for the highlighted field, on the shapes selected: a preset or a place of Horizontal or Vertical is one call
//! ([`DiacraftApp::data_position_command`] is the one place that decides what a choice writes). **Configure** (`window.dataGraphicConfigure`) opens Edit Item
//! (`window.dataGraphicItem`) on the item of the first shape selected that has one of the field, and is quiet when there is none. Both are greyed with nothing selected;
//! the engine's `data_graphic.position`, with no `ids`, still acts on the whole page.
//!
//! The window reads the page with the engine's `draw::data_graphic::data_fields::page_fields`, which is what `data_graphic.fields` answers, and reads it again only when the drawing, its
//! revision, the page, the selection or the order of the data sets' tabs is not the last answer's.

use std::cell::RefCell;
use std::sync::Arc;

use diacraft_engine::EngineError;
use diacraft_engine::draw::data_graphic::data_fields::{self, FieldNode, ItemAt, PageField, PageFields, Source, Tick};
use egui::{Align2, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// The pane's first line.
const HEADING: &str = "Choose column fields to apply data graphics";
/// What the pane says when the drawing has no data set and no shape of the page has a field: both places a field can come from.
const NO_DATA: &str = "This page has no data. Import external data (Data > Quick Import or Custom Import) or add Shape Data to a shape, and its fields are listed here.";
/// Why a control that acts on the highlighted field is quiet.
const NO_FIELD: &str = "choose a field in Data Graphic Fields";
/// Why Position and Configure are quiet with nothing selected: they act on the items of the shapes selected.
const NO_SHAPE: &str = "select a shape that shows the field";
/// The height of a field's row, in points.
const ROW_H: f32 = 24.0;

/// What a listing was read for.
#[derive(PartialEq)]
struct Key {
    generation: u64,
    revision: u64,
    page: u32,
    selected: Vec<u32>,
    /// The order of the data sets' tabs: moving a tab changes no revision of the drawing.
    tabs: Vec<u32>,
}
/// What the engine answered, or its words when it refused.
type Listed = Result<PageFields, String>;

/// What the window keeps for the pane.
#[derive(Default)]
pub(crate) struct FieldsState {
    /// The field the gallery, Position and Configure act on, by its label.
    highlighted: Option<String>,
    /// The last listing read, and what it was read for.
    read: RefCell<Option<(Key, Arc<Listed>)>>,
}

impl DiacraftApp {
    /// The page on view and the shapes selected on it.
    fn data_field_targets(&self) -> Option<(u32, Vec<u32>)> {
        let page = self.page_on_view()?;
        let ids = if self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection().to_vec() } else { Vec::new() };
        Some((page, ids))
    }

    /// The data fields of the page on view, with the ticks of the shapes selected.
    fn data_fields_listed(&self) -> Arc<Listed> {
        let closed = || Arc::new(Err("no document open".to_owned()));
        let Some((page, ids)) = self.data_field_targets() else { return closed() };
        let Some(doc) = self.session.document() else { return closed() };
        let key = Key { generation: self.ui.generation, revision: self.session.revision(), page, selected: ids, tabs: doc.data_sets.tab_order() };
        if let Some((read_for, listed)) = self.ui.panes.data_fields.read.borrow().as_ref()
            && *read_for == key
        {
            return listed.clone();
        }
        let selected = (!key.selected.is_empty()).then_some(key.selected.as_slice());
        let listed = Arc::new(data_fields::page_fields(doc, key.page, selected).map_err(|e| e.message));
        *self.ui.panes.data_fields.read.borrow_mut() = Some((key, listed.clone()));
        listed
    }

    /// The label of the field highlighted in Data Graphic Fields, when the page on view has it: the one the gallery, Position and Configure act on.
    pub fn highlighted_data_field(&self) -> Option<String> {
        self.highlighted_field().map(|f| f.label)
    }

    /// The field highlighted in Data Graphic Fields, when the page on view has it, with what the page says of it.
    pub(crate) fn highlighted_field(&self) -> Option<PageField> {
        let label = self.ui.panes.data_fields.highlighted.as_deref()?;
        self.data_fields_listed().as_ref().as_ref().ok().and_then(|found| found.find(label)).cloned()
    }

    /// Why the Data Graphics gallery cannot open: it works on a page that has shapes (`data-graphics.md`).
    pub(crate) fn data_gallery_verdict(&self) -> Result<(), String> {
        self.command_enabled("data_graphic.apply")?;
        let shapes = self.session.document().zip(self.page_on_view()).and_then(|(doc, page)| doc.page(page));
        if shapes.is_some_and(|page| !page.shapes.is_empty()) { Ok(()) } else { Err("the page has no shapes".to_owned()) }
    }

    /// Whether a shape of the page on view is selected: Position and Configure are greyed with nothing selected.
    fn data_shape_selected(&self) -> bool {
        self.data_field_targets().is_some_and(|(_, ids)| !ids.is_empty())
    }

    /// Why Position cannot run: it moves the items of the highlighted field on the shapes selected.
    pub(crate) fn data_position_verdict(&self) -> Result<(), String> {
        self.command_enabled("data_graphic.position")?;
        self.highlighted_field().ok_or_else(|| NO_FIELD.to_owned())?;
        if self.data_shape_selected() { Ok(()) } else { Err(NO_SHAPE.to_owned()) }
    }

    /// The item Configure opens, or why there is none: that of the first shape selected that has one of the highlighted field.
    fn data_configure_item(&self) -> Result<ItemAt, String> {
        self.command_enabled("data_graphic.item")?;
        let field = self.highlighted_field().ok_or_else(|| NO_FIELD.to_owned())?;
        if !self.data_shape_selected() {
            return Err(NO_SHAPE.to_owned());
        }
        field.item.ok_or_else(|| format!("no shape shows {} as a data graphic", diacraft_engine::shown(&field.label, 40)))
    }

    /// Why Configure cannot open.
    pub(crate) fn data_configure_verdict(&self) -> Result<(), String> {
        self.data_configure_item().map(|_| ())
    }

    /// `window.dataField`: highlights a field of the page on view, or with no label takes the highlight away.
    pub(crate) fn data_field_command(&mut self, label: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.dataField";
        let Some(label) = label else {
            self.ui.panes.data_fields.highlighted = None;
            return Ok(());
        };
        let listed = self.data_fields_listed();
        let why = match listed.as_ref() {
            Ok(found) => match found.find(label) {
                Some(field) => {
                    self.ui.panes.data_fields.highlighted = Some(field.label.clone());
                    return Ok(());
                }
                None => format!("the page has no data field called `{}`", diacraft_engine::shown(label, 64)),
            },
            Err(words) => words.clone(),
        };
        Err(EngineError::BadParams { cmd: ID.to_owned(), msg: why })
    }

    /// `window.dataGraphicConfigure`: opens Edit Item for the item of the highlighted field.
    pub(crate) fn data_configure_command(&mut self) -> diacraft_engine::Result<()> {
        const ID: &str = "window.dataGraphicConfigure";
        let item = self.data_configure_item().map_err(|reason| EngineError::Disabled { cmd: ID.to_owned(), reason })?;
        self.execute("window.dataGraphicItem", &json!({"name": item.graphic, "index": item.index})).map(|_| ())
    }

    /// `window.dataGraphicPosition`, a choice of Position: `data_graphic.position` for the highlighted field, on the shapes selected, with the side or the two sides the choice names.
    /// A preset names both sides, a place of Horizontal or Vertical one. What a choice writes to the items is the engine's: this is where a choice becomes that call.
    pub(crate) fn data_position_command(&mut self, horizontal: Option<&str>, vertical: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.dataGraphicPosition";
        let disabled = |reason: &str| EngineError::Disabled { cmd: ID.to_owned(), reason: reason.to_owned() };
        let Some(field) = self.highlighted_data_field() else { return Err(disabled(NO_FIELD)) };
        if !self.data_shape_selected() {
            return Err(disabled(NO_SHAPE));
        }
        let mut params = self.data_field_params();
        params.insert("field".to_owned(), json!(field));
        for (side, value) in [("horizontal", horizontal), ("vertical", vertical)] {
            if let Some(value) = value {
                params.insert(side.to_owned(), json!(value));
            }
        }
        self.execute("data_graphic.position", &Value::Object(params)).map(|_| ())
    }

    /// The page on view, and the shapes selected when there are any, as the engine's data graphic commands take them.
    fn data_field_params(&self) -> Map<String, Value> {
        let mut params = Map::new();
        if let Some((page, ids)) = self.data_field_targets() {
            params.insert("page".to_owned(), json!(page));
            if !ids.is_empty() {
                params.insert("ids".to_owned(), json!(ids));
            }
        }
        params
    }

    /// A drawing replaced the open one: its fields are gone with it.
    pub(crate) fn forget_data_fields_pane(&mut self) {
        self.ui.panes.data_fields = FieldsState::default();
    }

    pub(super) fn data_graphic_fields_body(&mut self, ui: &mut Ui, t: &Tokens) {
        say(ui, t, HEADING);
        let listed = self.data_fields_listed();
        let found = match listed.as_ref() {
            Ok(found) => found,
            Err(words) => return say(ui, t, words),
        };
        if found.nodes.is_empty() {
            return say(ui, t, NO_DATA);
        }
        for node in &found.nodes {
            self.data_node(ui, t, node);
        }
        if found.left_out > 0 {
            say(ui, t, &format!("{} more fields are not listed.", found.left_out));
        }
    }

    /// A node: its heading, then its fields.
    fn data_node(&mut self, ui: &mut Ui, t: &Tokens, node: &FieldNode) {
        let heading = ui.add(egui::Label::new(RichText::new(&node.title).font(theme::font(size::LABEL)).strong().color(t.text)).truncate());
        self.note(node_name(node.source), heading.rect, true);
        ui.add_space(2.0);
        for field in &node.fields {
            self.data_field_row(ui, t, node.source, field);
        }
        ui.add_space(6.0);
    }

    /// One field: its check box, which shows or hides it, and its name, which highlights it.
    fn data_field_row(&mut self, ui: &mut Ui, t: &Tokens, source: Source, field: &PageField) {
        let enabled = self.command_enabled("data_graphic.field").is_ok();
        let highlighted = self.ui.panes.data_fields.highlighted.as_deref().is_some_and(|label| data_fields::same_field(label, &field.label));
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        let boxed = Rect::from_center_size(pos2(row.left() + 20.0, row.center().y), vec2(15.0, 15.0));
        let name = Rect::from_min_max(pos2(boxed.right() + 6.0, row.top()), row.max);

        // A name may stand in more than one node.
        let salt = match source {
            Source::DataSet(set) => Some(set),
            Source::ShapeData => None,
        };
        let tick = ui.interact(boxed.expand(4.0), ui.scope_id().with(("data_field_tick", salt, &field.label)), Sense::click());
        let words = format!("Show {}", field.label);
        widgets::name_check(&tick, enabled, field.tick == Tick::On, &words);
        paint_tick(ui, t, boxed, field.tick, enabled, tick.hovered(), tick.has_focus());
        self.note(format!("{}.tick.{}", row_prefix(source), field.label), boxed, enabled);
        if tick.screen_tip(words).clicked() && enabled {
            self.send_data_field(ui.ctx(), &field.label, field.tick != Tick::On);
        }

        let press = ui.interact(name, ui.scope_id().with(("data_field_name", salt, &field.label)), Sense::click());
        widgets::name_toggle(&press, true, highlighted, &field.label);
        paint_button_bg(ui, name, &press, true, highlighted, t, 3);
        let shown = ui.painter().with_clip_rect(name.shrink2(vec2(4.0, 0.0)).intersect(ui.clip_rect()));
        shown.text(pos2(name.left() + 6.0, name.center().y), Align2::LEFT_CENTER, &field.label, theme::font(size::LABEL), label_colour(t, true));
        self.note(format!("{}.field.{}", row_prefix(source), field.label), name, true);
        let tip = format!("Choose {} for the Data Graphics gallery, Position and Configure", field.label);
        if press.screen_tip(tip).clicked() {
            let _ = self.execute("window.dataField", &json!({"field": field.label}));
        }
    }

    /// Sends the tick: `data_graphic.field` on the shapes selected, or with none selected on the shapes that hold the field.
    fn send_data_field(&mut self, ctx: &egui::Context, label: &str, on: bool) {
        let mut params = self.data_field_params();
        params.insert("field".to_owned(), json!(label));
        params.insert("on".to_owned(), json!(on));
        self.run_ribbon_params(ctx, "data_graphic.field", &Value::Object(params));
    }
}

/// The name of a node's heading among the elements of the window.
fn node_name(source: Source) -> String {
    match source {
        Source::DataSet(set) => format!("pane.data_graphic_fields.set.{set}"),
        Source::ShapeData => "pane.data_graphic_fields.shape_data".to_owned(),
    }
}

/// What the names of a node's rows begin with: a data set's rows carry its id, and Shape Data's none.
fn row_prefix(source: Source) -> String {
    match source {
        Source::DataSet(set) => format!("pane.data_graphic_fields.set.{set}"),
        Source::ShapeData => "pane.data_graphic_fields".to_owned(),
    }
}

/// A line of words in the pane.
fn say(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    ui.add_space(6.0);
}

/// The check box of a field: empty, a tick, or a dash for some shapes of those asked about.
fn paint_tick(ui: &Ui, t: &Tokens, boxed: Rect, tick: Tick, enabled: bool, hovered: bool, focused: bool) {
    let painter = ui.painter();
    let round = CornerRadius::same(3);
    let filled = enabled && tick != Tick::Off;
    painter.rect_filled(boxed, round, if filled { t.accent } else { t.input_fill });
    let edge = if focused || (hovered && enabled) { t.accent_hover } else { t.input_border };
    painter.rect_stroke(boxed, round, Stroke::new(if focused { 2.0 } else { 1.0 }, edge), StrokeKind::Inside);
    let ink = Stroke::new(2.0, if filled { t.accent_text } else { t.text_disabled });
    let at = |x: f32, y: f32| pos2(boxed.left() + boxed.width() * x, boxed.top() + boxed.height() * y);
    match tick {
        Tick::Off => {}
        Tick::Mixed => {
            painter.line_segment([at(0.25, 0.5), at(0.75, 0.5)], ink);
        }
        Tick::On => {
            painter.line_segment([at(0.2, 0.52), at(0.42, 0.74)], ink);
            painter.line_segment([at(0.42, 0.74), at(0.8, 0.28)], ink);
        }
    }
}
