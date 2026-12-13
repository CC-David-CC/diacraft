//! Drawing a group of the ribbon: its layout at each size, and each kind of control.
//!
//! A group is laid out as columns (`Col`): a large button, a stack of small ones, rows of icon buttons, a gallery. The same
//! layout gives the width the fit planner needs and the places the controls are drawn at, so the two cannot disagree. A control
//! is enabled only if a command it names can run now, or it holds a menu with such an item; every other control is drawn quiet
//! and senses no click.

use diacraft_engine::draw::decor::Family;
use diacraft_help::tables::Place;
use egui::{Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use serde_json::{Value, json};

use super::fit::{Level, Widths};
use super::keytips::{OVERLAY_ID, Target, opens_menu};
use super::spec::{self, Body, Ctl, Group, Kind, Press, Sample, Slot};
use super::{design, link_rows, pickers, shape_actions};
use crate::app::DiacraftApp;
use crate::format::Pressed;
use crate::help::tips::{self, Spot, Supertip};
use crate::icons;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, menu_scroll, paint_button_bg, text_width, two_lines};

/// The height of the ribbon body, in points: the controls and the row of group labels under them.
pub const BODY_H: f32 = 96.0;

/// The height of the row that holds a group's label.
const LABEL_ROW: f32 = 17.0;
const LABEL_PAD: f32 = 5.0;
// The 12-point launcher, its 3-point outer inset and 4 points clear of the caption.
const LABEL_LAUNCHER_SPACE: f32 = 19.0;

/// The height of the controls' area.
const CTRL_H: f32 = BODY_H - LABEL_ROW - 6.0;

const BIG_ICON: f32 = 30.0;
const SMALL_ICON: f32 = 16.0;
const ROW_H: f32 = 23.0;
const ICON_BTN: f32 = 24.0;
const GROUP_PAD: f32 = 7.0;
const FOLD_PAD: f32 = 3.0;
const COL_GAP: f32 = 3.0;
const CHEVRON_W: f32 = 12.0;

/// The ids of the connector menu's routing rows, which the shape menu ends with when the selection holds a connector and another shape
/// They are the connector menu's own rows, so they keep their commands and Reset Connector its enabling.
const CONNECTOR_ROWS: [&str; 4] =
    ["ConnectorRightAngleConnector", "ConnectorStraightConnector", "ConnectorCurvedConnector", "ConnectorResetConnector"];

/// One column of a group.
#[derive(Clone, Debug)]
enum Col {
    Big(Ctl),
    /// Small buttons one above the other; with their labels or without.
    Stack(Vec<Ctl>, bool),
    Rows(&'static [&'static [Ctl]]),
    /// A strip of tiles; `true` for the short one.
    Gallery(Ctl, bool),
    /// The button a folded group is.
    Fold,
}

/// A group's columns, each with its width, and the group's width.
pub struct GroupLayout {
    cols: Vec<(Col, f32)>,
    /// The width of the group with its padding, and not its divider.
    pub width: f32,
}

fn label_font() -> FontId {
    theme::font(size::LABEL)
}

fn group_font() -> FontId {
    theme::font(size::GROUP)
}

/// Whether `ctl` is a Drawing Tools button, Home's or Developer's: a split button whose own part is the drawing tool used last in the window (ribbon map
/// R255: choosing Ellipse from the menu changed the own part's caption from Rectangle to Ellipse; "the button face shows the last tool used").
fn follows_last_tool(ctl: &Ctl) -> bool {
    matches!(ctl.id, "DrawingToolsMenu" | "DeveloperDrawingTools")
}

/// The Insert tab's Text Box button: a split button whose own part is the row of its menu chosen last, Draw Horizontal Text Box or Vertical Text Box.
const TEXT_BOX_SPLIT: &str = "TextBoxInsertMenu";

/// The control as its own part is drawn and pressed now. A Drawing Tools button takes the caption, the icon and the command of the row of its menu for the window's
/// drawing tool ([`DiacraftApp::drawing_tools_tool`]: the one used last, Rectangle in a new window), so Home's and Developer's show and run the same tool. The Text
/// Box button takes those of Vertical Text Box once that row has been chosen from its menu, and is the table's own (Text Box, the horizontal tool) before that and
/// after Draw Horizontal Text Box is chosen. Every other control is itself. The menu keeps the table's name ("Drawing Tools", "Text Box options"), and the fit
/// planner the table's width, so the ribbon does not move as the choice changes.
fn own_part(app: &DiacraftApp, ctl: &Ctl) -> Ctl {
    use diacraft_engine::draw::pen::Tool;
    let row = if follows_last_tool(ctl) {
        let tool = app.drawing_tools_tool();
        ctl.items.iter().find(|item| item.command.and_then(|c| c.strip_prefix("tool.")).and_then(Tool::from_name) == Some(tool))
    } else if ctl.id == TEXT_BOX_SPLIT && app.ui.edit.vertical_text_box {
        ctl.items.iter().find(|item| item.command == Some("tool.vertical_text"))
    } else {
        None
    };
    match row {
        Some(item) => Ctl { label: item.label, confirmed: item.confirmed, icon: item.icon, command: item.command, args: item.args, ..*ctl },
        None => *ctl,
    }
}

/// The row of a menu as it reads now. The row that runs `format.paper` reads Remove Paper on a page that shows the paper, and Show Linked Row opens the list of the data sets for a
/// shape linked to rows of several (`linked_rows.rs`); every other row is itself.
fn menu_item_now(app: &DiacraftApp, item: &Ctl) -> Ctl {
    match item.command {
        Some("format.paper") => Ctl { label: app.paper_caption(), ..*item },
        Some("window.showLinkedRow") if !super::linked_rows::read(app).is_empty() => Ctl { body: Body::LinkedRows, ..*item },
        _ => *item,
    }
}

/// The menus' Edit Text rows, which name the shape right-clicked: the shape's, a lane's and a phase's (`spec::CANVAS_MENU`, `spec::LANE_MENU`, `spec::PHASE_MENU`) and a connector's
/// (`spec::CONNECTOR_MENU`).
fn is_edit_text_row(ctl: &Ctl) -> bool {
    matches!(ctl.id, "CanvasEditText" | "ConnectorEditText")
}

/// The rows of a menu whose command is about the shape right-clicked, which may be one of several selected, and take its id: Edit Text, and Data, Show Linked Row.
fn names_the_shape_clicked(ctl: &Ctl) -> bool {
    is_edit_text_row(ctl) || ctl.command == Some("window.showLinkedRow")
}

/// Whether a control can be used now.
pub fn ctl_enabled(app: &DiacraftApp, ctl: &Ctl) -> bool {
    // Show ShapeSheet's items share one command and differ by what they ask for: Shape needs a shape selected (`sheet/mod.rs`).
    if ctl.command == Some("window.shapesheet") {
        return app.sheet_open_verdict(ctl.args).is_ok();
    }
    // The ShapeSheet's row, section and Editing controls: what the selection allows (`sheet/rows.rs`).
    if let Some(verdict) = app.sheet_ctl_verdict(ctl.command, ctl.args) {
        return verdict.is_ok();
    }
    // Edit Alt Text works on the shapes selected (its page form needs none: `window.altText {of: page}`).
    if ctl.command == Some("window.altText") {
        return app.alt_text_verdict(ctl.args).is_ok();
    }
    // The ignore rows work on the issue selected in the Issues pane, each on the state it leads to.
    if ctl.command == Some("window.ignoreIssue") {
        return app.ignore_issue_verdict(ctl.args).is_ok();
    }
    // The rows that double and halve connection points share one command and differ by what they do and where: each asks for its own (`edit/conn_edges.rs`).
    if ctl.command == Some("window.connectionPointsDo") {
        return app.connection_verdict_for(ctl.args).is_ok();
    }
    // A menu's Edit Text opens the text of the shape right-clicked, which may be one of several selected (`edit/text.rs`).
    if is_edit_text_row(ctl) {
        return app.edit_text_verdict(app.ui.edit.context_hit()).is_ok();
    }
    // Show Linked Row needs the shape right-clicked to be linked to a row (`external_data/linked.rs`).
    if ctl.command == Some("window.showLinkedRow") {
        return app.linked_rows_of(app.ui.edit.context_hit(), None).is_ok();
    }
    // Fit to Contents and Select Contents need a container that holds a shape (`container_ui.rs`).
    if ctl.command == Some("window.containerDo") {
        return app.container_verdict_for(ctl.args).is_ok();
    }
    // The Shape Styles launcher opens Format Shape for the shapes selected, so it waits for one; `window.pane` alone needs only a drawing.
    if ctl.id == "ObjectFormatDialog" {
        return app.pane_verdict(ctl.args).is_ok();
    }
    // The Data Graphics gallery works on a page that has shapes (`panes/data_graphic_fields.rs`), which its command alone cannot say.
    if ctl.id == "DataGraphicCalloutsGallery" {
        return app.data_gallery_verdict().is_ok();
    }
    // A gallery follows its own command: its strip is its main action, and a menu row inside it may be about something else
    // (the Variants menu holds the colour sets, which wait with the variants for a theme).
    let main = ctl.command.is_some_and(|c| app.command_enabled(c).is_ok());
    // The Quick Styles menu's rows (Allow Themes) do not open a gallery that has no styles: a page with no theme keeps the control quiet.
    main || (ctl.kind != Kind::Gallery && ctl.body != Body::QuickStyles && ctl.items.iter().any(|i| ctl_enabled(app, i)))
}

/// Why a command a control holds cannot run now, if one of them can say.
pub(crate) fn reason_of(app: &DiacraftApp, ctl: &Ctl) -> Option<String> {
    if ctl.command == Some("window.shapesheet") {
        return app.sheet_open_verdict(ctl.args).err();
    }
    if let Some(verdict) = app.sheet_ctl_verdict(ctl.command, ctl.args) {
        return verdict.err();
    }
    if ctl.command == Some("window.altText") {
        return app.alt_text_verdict(ctl.args).err();
    }
    if ctl.command == Some("window.ignoreIssue") {
        return app.ignore_issue_verdict(ctl.args).err();
    }
    if ctl.command == Some("window.connectionPointsDo") {
        return app.connection_verdict_for(ctl.args).err();
    }
    if is_edit_text_row(ctl) {
        return app.edit_text_verdict(app.ui.edit.context_hit()).err();
    }
    if ctl.command == Some("window.showLinkedRow") {
        return app.linked_rows_of(app.ui.edit.context_hit(), None).err();
    }
    if ctl.command == Some("window.containerDo") {
        return app.container_verdict_for(ctl.args).err();
    }
    // The Shape Styles launcher waits for a selection.
    if ctl.id == "ObjectFormatDialog" {
        return app.pane_verdict(ctl.args).err();
    }
    if ctl.id == "DataGraphicCalloutsGallery" {
        return app.data_gallery_verdict().err();
    }
    ctl.command
        .filter(|c| crate::commands::known(c))
        .and_then(|c| app.command_enabled(c).err())
        .or_else(|| ctl.items.iter().find_map(|item| reason_of(app, item)))
}

/// What a control's tip says: its name with its key, the description of the tips table, and why it is off: the reason its command gives
/// ("nothing is selected"), and "Not available yet" when it has no command. `name` is the title's words.
fn control_supertip(app: &DiacraftApp, ctx: &egui::Context, ctl: &Ctl, name: &str, enabled: bool) -> Supertip {
    let (key, browser) = ctl.command.map_or((None, None), |command| app.tip_key(ctx, command, ctl.args));
    let mut notes = Vec::new();
    // Full Screen says how to leave it: the browser keeps Esc held for that, once the keyboard is locked (`page_host.rs`).
    if enabled && ctl.command == Some("window.fullScreen") {
        notes.push("Hold Esc to leave.".to_owned());
    }
    if !enabled {
        notes.push(reason_of(app, ctl).map_or_else(|| "Not available yet".to_owned(), |reason| tips::capitalised(&reason)));
    }
    notes.extend(browser);
    Supertip { title: tips::titled(name, key.as_deref()), description: tips::description_of(ctl.id, ctl.command, ctl.args), notes }
}

/// The places the help map is asked for a control, in order: the control, its group on the tab `tab`, and its command when it fixes no parameters.
fn places_of(tab: &str, ctl: &Ctl) -> Vec<Place> {
    // A control that runs no command and holds none has no place of its own to read: it is not built, and shows no link.
    if ctl.command.is_none() && ctl.items.is_empty() {
        return Vec::new();
    }
    let mut places = vec![Place::Ribbon(ctl.id.to_owned())];
    let group = spec::tab_by_label(tab).and_then(|tab| {
        tab.groups.iter().find(|group| {
            let mut found = false;
            group.walk(&mut |c| found |= c.id == ctl.id);
            found
        })
    });
    places.extend(group.map(|group| Place::Group(group.id.to_owned())));
    if ctl.args.is_empty() {
        places.extend(ctl.command.map(|command| Place::Command(command.to_owned())));
    }
    places
}

/// Shows a ribbon control's tip below the ribbon, and opens the topic whose Learn more was pressed.
fn ribbon_tip(app: &mut DiacraftApp, cx: Cx, resp: &egui::Response, ctl: &Ctl, tip: &Supertip) {
    if let Some(link) = tips::supertip(resp, Spot::Ribbon, true, tip, || tips::topic_of(&places_of(cx.tab, ctl))) {
        app.open_tip_link(link);
    }
}

/// The tip of a control of the ribbon as it is drawn: its name, and whether it is on.
fn tip_of(app: &mut DiacraftApp, cx: Cx, resp: &egui::Response, ctl: &Ctl, enabled: bool) {
    let tip = control_supertip(app, &resp.ctx, ctl, ctl.label, enabled);
    ribbon_tip(app, cx, resp, ctl, &tip);
}

/// The tip of the arrow of a split button: what the arrow opens, or why it opens nothing.
fn arrow_tip(app: &mut DiacraftApp, cx: Cx, resp: &egui::Response, ctl: &Ctl, name: &str, enabled: bool) {
    let tip = if enabled {
        Supertip { title: name.to_owned(), description: None, notes: Vec::new() }
    } else {
        control_supertip(app, &resp.ctx, ctl, ctl.label, false)
    };
    ribbon_tip(app, cx, resp, ctl, &tip);
}

/// The tip of a row of a menu, at the right of the menu: shown when it has more to say than the row's own name.
fn row_tip(app: &mut DiacraftApp, ui: &Ui, cx: Cx, resp: &egui::Response, item: &Ctl, enabled: bool) {
    let tip = control_supertip(app, ui.ctx(), item, item.label, enabled);
    if !tip.says_more_than(item.label) && tips::topic_of(&places_of(cx.tab, item)).is_none() {
        return;
    }
    let menu = ui.max_rect().x_range().expand(6.0);
    if let Some(link) = tips::supertip(resp, Spot::Menu(menu), false, &tip, || tips::topic_of(&places_of(cx.tab, item))) {
        app.open_tip_link(link);
    }
}

fn big_width(ui: &Ui, ctl: &Ctl) -> f32 {
    let (first, second) = two_lines(ctl.label);
    let font = label_font();
    let last = second.as_deref().unwrap_or(&first);
    let chevron = if matches!(ctl.kind, Kind::Menu | Kind::Split) { CHEVRON_W } else { 0.0 };
    let widest = text_width(ui, &first, &font).max(text_width(ui, last, &font) + chevron);
    (widest + 14.0).max(46.0)
}

/// Paints a large button's caption from `top` down, the way [`big_width`] measures it: in at most two lines, each centred in `rect`, and for a button
/// that opens a menu the arrow after the last. A split button and any other large button share it, so that no caption is wider than the room it was given.
fn paint_big_caption(ui: &Ui, ctl: &Ctl, rect: Rect, top: f32, colour: egui::Color32) {
    let (first, second) = two_lines(ctl.label);
    let font = label_font();
    ui.painter().text(pos2(rect.center().x, top), Align2::CENTER_TOP, &first, font.clone(), colour);
    let last_y = if second.is_some() { top + 13.0 } else { top };
    if let Some(second) = &second {
        ui.painter().text(pos2(rect.center().x, last_y), Align2::CENTER_TOP, second, font.clone(), colour);
    }
    if matches!(ctl.kind, Kind::Menu | Kind::Split) {
        let tw = text_width(ui, second.as_deref().unwrap_or(&first), &font);
        icons::chevron(ui.painter(), pos2(rect.center().x + tw / 2.0 + 7.0, last_y + 7.0), 2.5, colour);
    }
}

fn small_width(ui: &Ui, ctl: &Ctl, labels: bool) -> f32 {
    let menu = if matches!(ctl.kind, Kind::Menu | Kind::Split) { CHEVRON_W } else { 0.0 };
    match (labels, ctl.kind) {
        // A check box is drawn with its label at every size (a box alone would not say what it is), so it is as wide as its label in a compact group
        // too: a compact column of check boxes that counted an icon's width drew the labels over the next column (the narrow View tab).
        (_, Kind::Check) => 6.0 + 14.0 + 6.0 + text_width(ui, ctl.label, &label_font()) + 8.0,
        (true, _) => 6.0 + SMALL_ICON + 6.0 + text_width(ui, ctl.label, &label_font()) + menu + 8.0,
        (false, _) => ICON_BTN + menu,
    }
}

fn row_item_width(ctl: &Ctl) -> f32 {
    match (ctl.kind, ctl.id) {
        (Kind::Combo, "Font") => 104.0,
        (Kind::Combo, _) => 44.0,
        (Kind::Menu | Kind::Split, _) => ICON_BTN + 9.0,
        _ => ICON_BTN,
    }
}

fn rows_width(rows: &[&[Ctl]]) -> f32 {
    rows.iter().map(|r| r.iter().map(row_item_width).sum::<f32>() + 2.0 * r.len().saturating_sub(1) as f32).fold(0.0, f32::max)
}

fn gallery_width(ctl: &Ctl, compact: bool) -> f32 {
    design::strip_tiles(ctl.body, compact) as f32 * 46.0 + 16.0 + if compact { 6.0 } else { 0.0 }
}

fn col_width(ui: &Ui, col: &Col, group: &Group) -> f32 {
    match col {
        Col::Big(c) => big_width(ui, c),
        Col::Stack(cs, labels) => cs.iter().map(|c| small_width(ui, c, *labels)).fold(0.0, f32::max),
        Col::Rows(rows) => rows_width(rows),
        Col::Gallery(c, compact) => gallery_width(c, *compact),
        Col::Fold => {
            let (first, second) = two_lines(group.label);
            let font = group_font();
            let widest = text_width(ui, &first, &font).max(second.as_deref().map_or(0.0, |s| text_width(ui, s, &font)));
            (widest + 8.0).max(40.0)
        }
    }
}

/// The columns of `group` at `level`.
fn columns(group: &Group, level: Level) -> Vec<Col> {
    match level {
        Level::Folded => vec![Col::Fold],
        Level::Full => group
            .slots
            .iter()
            .map(|slot| match slot {
                Slot::Big(c) => Col::Big(*c),
                Slot::Stack(cs) => Col::Stack(cs.to_vec(), true),
                Slot::Rows(rows) => Col::Rows(rows),
                Slot::Gallery(c) => Col::Gallery(*c, false),
            })
            .collect(),
        Level::Compact => {
            // Every large and small control becomes an icon button, three to a column, in order; rows and galleries stay.
            let mut cols = Vec::new();
            let mut pending: Vec<Ctl> = Vec::new();
            let flush = |pending: &mut Vec<Ctl>, cols: &mut Vec<Col>| {
                for chunk in pending.chunks(3) {
                    cols.push(Col::Stack(chunk.to_vec(), false));
                }
                pending.clear();
            };
            for slot in group.slots {
                match slot {
                    Slot::Big(c) => pending.push(*c),
                    Slot::Stack(cs) => pending.extend(cs.iter().copied()),
                    Slot::Rows(rows) => {
                        flush(&mut pending, &mut cols);
                        cols.push(Col::Rows(rows));
                    }
                    Slot::Gallery(c) => {
                        flush(&mut pending, &mut cols);
                        cols.push(Col::Gallery(*c, true));
                    }
                }
            }
            flush(&mut pending, &mut cols);
            cols
        }
    }
}

/// The layout of `group` at `level`.
pub fn layout(ui: &Ui, group: &Group, level: Level) -> GroupLayout {
    let cols: Vec<(Col, f32)> = columns(group, level).into_iter().map(|c| (col_width(ui, &c, group), c)).map(|(w, c)| (c, w)).collect();
    let inner: f32 = cols.iter().map(|(_, w)| *w).sum::<f32>() + COL_GAP * cols.len().saturating_sub(1) as f32;
    let right_pad = if group.launcher.is_some() { LABEL_LAUNCHER_SPACE } else { LABEL_PAD };
    let label = if level == Level::Folded { 0.0 } else { text_width(ui, group.label, &group_font()) + LABEL_PAD + right_pad };
    // A folded group is a button and no more: it keeps the least room round it.
    let pad = if level == Level::Folded { FOLD_PAD } else { GROUP_PAD };
    GroupLayout { width: (inner + 2.0 * pad).max(label), cols }
}

/// A group's widths at each size, for the fit planner.
pub fn widths(ui: &Ui, group: &Group) -> Widths {
    Widths {
        full: layout(ui, group, Level::Full).width + 1.0,
        compact: layout(ui, group, Level::Compact).width + 1.0,
        folded: layout(ui, group, Level::Folded).width + 1.0,
    }
}

/// What a draw call needs to know about where it is.
#[derive(Clone, Copy)]
pub struct Cx {
    pub t: Tokens,
    /// The tab's label, for the names controls are known by to tests and agents.
    pub tab: &'static str,
}

/// Draws `group` at `level` with its top left at `origin`: the controls, the label under them and the group's divider.
pub fn draw_group(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, group: &Group, level: Level, origin: Pos2) -> f32 {
    let lay = layout(ui, group, level);
    let area = Rect::from_min_size(origin, vec2(lay.width, BODY_H));
    // The tips of this group's controls open under the band it is drawn in.
    tips::ribbon_band(ui.ctx(), area.bottom());
    app.note(format!("ribbon.{}.group.{}", cx.tab, group.label), area, true);
    let mut x = area.left() + if level == Level::Folded { FOLD_PAD } else { GROUP_PAD };
    for (col, w) in &lay.cols {
        let h = CTRL_H;
        let rect = Rect::from_min_size(pos2(x, area.top() + 3.0), vec2(*w, h));
        draw_col(app, ui, cx, group, col, rect);
        x += w + COL_GAP;
    }
    if level != Level::Folded {
        draw_label_row(app, ui, cx, group, area);
    }
    widgets::divider(ui, pos2(area.right(), area.top() + 6.0), pos2(area.right(), area.bottom() - 6.0), &cx.t);
    lay.width + 1.0
}

fn draw_label_row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, group: &Group, area: Rect) {
    let right_pad = if group.launcher.is_some() { LABEL_LAUNCHER_SPACE } else { LABEL_PAD };
    let label_x = (area.left() + LABEL_PAD + area.right() - right_pad) * 0.5;
    let label_pos = pos2(label_x, area.bottom() - LABEL_ROW / 2.0 - 1.0);
    let label_rect = ui.painter().text(label_pos, Align2::CENTER_CENTER, group.label, group_font(), cx.t.text_dim);
    app.note(format!("ribbon.{}.caption.{}", cx.tab, group.id), label_rect, true);
    if let Some(launcher) = &group.launcher {
        let r = Rect::from_center_size(pos2(area.right() - 9.0, label_pos.y), vec2(12.0, 12.0));
        let enabled = ctl_enabled(app, launcher);
        let resp = ui.interact(r, ui.scope_id().with(("launcher", cx.tab, group.id)), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, &format!("{} dialog launcher", group.label));
        paint_button_bg(ui, r, &resp, enabled, false, &cx.t, 2);
        let ink = Stroke::new(1.0, label_colour(&cx.t, enabled));
        let (a, b) = (r.center() + vec2(-2.5, -2.5), r.center() + vec2(2.5, 2.5));
        ui.painter().line_segment([a, b], ink);
        ui.painter().line_segment([b, b + vec2(-3.0, 0.0)], ink);
        ui.painter().line_segment([b, b + vec2(0.0, -3.0)], ink);
        app.note(format!("ribbon.{}.{}", cx.tab, launcher.id), r, enabled);
        let keyed = key_asked(app, cx, launcher);
        tip_of(app, cx, &resp, launcher, enabled);
        if (resp.clicked() || keyed) && enabled {
            press(app, ui, launcher);
        }
    }
}

fn draw_col(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, group: &Group, col: &Col, rect: Rect) {
    match col {
        Col::Big(c) => draw_big(app, ui, cx, c, rect),
        Col::Stack(cs, labels) => {
            let n = cs.len().clamp(1, 3);
            let h = ROW_H.min(rect.height() / n as f32);
            let top = rect.top() + (rect.height() - h * cs.len() as f32) / 2.0;
            for (i, c) in cs.iter().enumerate() {
                let r = Rect::from_min_size(pos2(rect.left(), top + h * i as f32), vec2(rect.width(), h));
                draw_small(app, ui, cx, c, r, *labels);
            }
        }
        Col::Rows(rows) => {
            let total = ROW_H * rows.len() as f32;
            let top = rect.top() + (rect.height() - total) / 2.0;
            for (ri, row) in rows.iter().enumerate() {
                let mut x = rect.left();
                for c in row.iter() {
                    let w = row_item_width(c);
                    let r = Rect::from_min_size(pos2(x, top + ROW_H * ri as f32), vec2(w, ROW_H));
                    draw_row_item(app, ui, cx, c, r);
                    x += w + 2.0;
                }
            }
        }
        Col::Gallery(c, compact) => draw_gallery(app, ui, cx, c, rect, *compact),
        Col::Fold => draw_fold(app, ui, cx, group, rect),
    }
}

/// Opens the menu of `ctl` under `resp` and draws its items; a click on an enabled item runs its command. A colour control's menu opens with
/// its palette (`pickers`).
fn menu_popup(app: &mut DiacraftApp, ui: &Ui, cx: Cx, resp: &egui::Response, ctl: &Ctl) {
    if ctl.items.is_empty() && ctl.palette.is_none() && ctl.body == Body::None {
        return;
    }
    let control = *ctl;
    // A palette has a box to type a colour in, which a click must not close; an item closes the menu itself. So does the Themes gallery, whose tiles
    // take a right click (a context menu of their own), and the Variants gallery, whose Colors menu holds the rows a right click on a set of the drawing shows.
    let behaviour = if control.palette.is_some() || matches!(control.body, Body::Themes | Body::Variants | Body::SheetSections | Body::DataGraphics) {
        egui::PopupCloseBehavior::CloseOnClickOutside
    } else {
        egui::PopupCloseBehavior::CloseOnClick
    };
    let shown = egui::Popup::menu(resp).close_behavior(behaviour).show(|ui| {
        let width = menu_width(ui, control.items, control.palette.is_some()).max(if control.body == Body::PageSizes {
            pickers::SIZES_WIDTH
        } else {
            design::body_width(control.body)
        });
        // A menu taller than the window scrolls inside it, and the arrow keys bring the row they come to into view.
        menu_scroll::tall_menu(ui, &cx.t, width, |ui| menu_body(app, ui, cx, &control));
    });
    // The theme a right click picked in the Themes menu, and the set one picked in the Colors menu, are forgotten when the menu closes, and a failed style list is asked again at the next opening.
    if shown.is_none() {
        match control.body {
            Body::Themes => app.ui.design.picked = None,
            Body::Variants => app.ui.design.picked_set = None,
            Body::OrgStyles => app.ui.org_styles.forget_failure(),
            _ => {}
        }
    }
    let _ = ui;
}

/// What a control's menu holds, top to bottom: the palette of a colour menu, the gallery its body names, and its items.
fn menu_body(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, control: &Ctl) {
    if let Some(palette) = control.palette {
        super::palette::colour_menu(app, ui, cx, control, palette);
        if !control.items.is_empty() {
            ui.add_space(2.0);
            ui.separator();
        }
    }
    if control.body == Body::PageSizes {
        pickers::size_gallery(app, ui, cx);
        if !control.items.is_empty() {
            ui.add_space(2.0);
            ui.separator();
        }
    }
    if control.body == Body::ContainerStyles {
        crate::container_ui::style_menu(app, ui, cx, control);
    }
    if control.body == Body::ContainerMargins {
        crate::container_ui::margins_menu(app, ui, cx);
    }
    if control.body == Body::Masters {
        super::change_shape::gallery_menu(app, ui, cx);
    }
    if matches!(control.body, Body::Themes | Body::Variants) {
        design::gallery_menu(app, ui, cx, control);
        if !control.items.is_empty() {
            ui.add_space(2.0);
            ui.separator();
        }
    }
    if control.body == Body::Callouts {
        super::callouts::gallery_menu(app, ui, cx);
    }
    if control.body == Body::SheetSections {
        crate::sheet::cards::sections_menu(app, ui, &cx.t);
    }
    if control.body == Body::DataGraphics {
        crate::data_graphic_ui::gallery_menu(app, ui, cx, control.id == "DataGraphicCalloutsGallery");
        if !control.items.is_empty() {
            ui.add_space(2.0);
            ui.separator();
        }
    }
    if control.body == Body::Layouts {
        crate::relayout_ui::gallery_menu(app, ui, cx);
    }
    if matches!(control.body, Body::PageBackgrounds | Body::PageBorders) {
        let family = if control.body == Body::PageBackgrounds { Family::Background } else { Family::Border };
        crate::page_design_ui::gallery_menu(app, ui, cx, family);
        if !control.items.is_empty() {
            ui.add_space(2.0);
            ui.separator();
        }
    }
    if control.body == Body::OrgStyles {
        crate::org_style_ui::gallery_menu(app, ui, cx);
    }
    if control.body == Body::OrgFamilies {
        crate::org_family_ui::gallery_menu(app, ui, cx);
        if !control.items.is_empty() {
            ui.add_space(2.0);
            ui.separator();
        }
    }
    if control.body == Body::SwimlaneStyles {
        crate::swimlane_ui::style_menu(app, ui, cx);
    }
    if control.body == Body::QuickStyles {
        super::quick_styles::gallery_menu(app, ui, cx);
        if !control.items.is_empty() {
            ui.add_space(2.0);
            ui.separator();
        }
    }
    for item in control.items {
        menu_row(app, ui, cx, item);
    }
}

/// The room a submenu's list leaves for its frame and a little air at the window's top and bottom edges, in points.
const SUBMENU_MARGIN: f32 = 24.0;

/// The least a submenu's list is tall, in points, in a window too short for more: four rows.
const SUBMENU_MIN_HEIGHT: f32 = 112.0;

/// How tall a submenu's list may be in a window `window_h` points tall before it scrolls: as tall as the window less [`SUBMENU_MARGIN`], and
/// never less than [`SUBMENU_MIN_HEIGHT`]. **The longest list, the 23 dashes, is all on the screen in a window 800 points tall or more**: the menu moves up
/// to fit, as every menu does. A fixed 330 points hid rows 13 to 23 of it in a window of any size.
pub(crate) fn submenu_height(window_h: f32) -> f32 {
    let room = window_h - SUBMENU_MARGIN;
    if room.is_finite() { room.max(SUBMENU_MIN_HEIGHT) } else { SUBMENU_MIN_HEIGHT }
}

/// The least a menu is wide, in points.
const MENU_MIN_W: f32 = 170.0;

/// How wide the menu of `items` is: its widest row (room for an icon or a sample, the label, and a chevron), or the palette over it. **A menu is
/// as wide as this and no wider**: a row that took all the width there is would make the menu as wide as the screen.
pub(crate) fn menu_width(ui: &Ui, items: &[Ctl], palette: bool) -> f32 {
    let font = label_font();
    let rows = items
        .iter()
        .map(|item| {
            let left = if item.sample == Sample::Icon { 30.0 } else { 8.0 + pickers::SAMPLE_W + 10.0 };
            // A row whose command shows its key has room for it after the caption.
            let key =
                item.command.and_then(|command| crate::shortcuts::hint_for(ui.ctx(), command)).map_or(0.0, |key| 24.0 + text_width(ui, &key, &font));
            left + text_width(ui, item.label, &font) + key + 28.0
        })
        .fold(0.0_f32, f32::max);
    rows.max(if palette { super::palette::WIDTH } else { 0.0 }).max(MENU_MIN_W)
}

/// The side of its row a menu inside a menu opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Right,
    Left,
}

/// The least a list is made to be wide where neither side of its parent menu has room for the whole of it, in points: the width it is cut to
/// before it is allowed to come over the parent.
const SUBMENU_MIN_WIDTH: f32 = 150.0;

/// Which side of its row a menu inside a menu opens on, and how wide it is there. `room_right` and `room_left` are the points between the
/// parent menu's edge and the window's on each side, and `need` is the width the list wants, its frame and scroll bar in. **The right side if the whole list
/// fits there, else the left if it does, else the side with more room, with the list cut to that room** (never to less than [`SUBMENU_MIN_WIDTH`], and never
/// wider than it wants): the list is then always beside its parent, and where the window is too narrow for both it is as narrow as can be read, and the part of the
/// parent it comes over is the least there is. egui's popup chooses by whether the whole popup fits the window, so a list taller than the window (the 23 dashes,
/// the 46 line ends) fits nowhere and it kept its first choice, the right, pushed back over the parent by the window's edge.
pub(crate) fn submenu_placement(room_right: f32, room_left: f32, need: f32) -> (Side, f32) {
    let room = |r: f32| if r.is_finite() { r.max(0.0) } else { 0.0 };
    let (right, left) = (room(room_right), room(room_left));
    let need = room(need);
    if right >= need {
        (Side::Right, need)
    } else if left >= need {
        (Side::Left, need)
    } else if left > right {
        (Side::Left, left.max(SUBMENU_MIN_WIDTH).min(need))
    } else {
        (Side::Right, right.max(SUBMENU_MIN_WIDTH).min(need))
    }
}

/// The side the menu `item` opens on beside its row `row`, and the width of its popup there (see [`submenu_placement`]).
fn submenu_side(ui: &Ui, row: &egui::Response, wide: f32) -> (Side, f32) {
    let frame = egui::Frame::menu(ui.style());
    let margin = frame.total_margin().sum().x;
    // The popup's near edge is the parent's frame plus the visual gap between the two (`egui::containers::menu::SubMenu::show`).
    let gap = margin * 0.5 + egui::containers::menu::MenuConfig::new().submenu_gap;
    let window = ui.ctx().content_rect();
    let need = wide + egui::style::ScrollStyle::solid().allocated_width() + margin;
    submenu_placement(window.right() - (row.rect.right() + gap), (row.rect.left() - gap) - window.left(), need)
}

/// `label` cut to `room` points with an ellipsis, or whole when it fits.
pub(super) fn elided(ui: &Ui, label: &str, font: &FontId, room: f32) -> String {
    if text_width(ui, label, font) <= room {
        return label.to_owned();
    }
    let mut kept: Vec<char> = label.chars().collect();
    while !kept.is_empty() {
        kept.pop();
        let shown: String = kept.iter().collect::<String>().trim_end().to_owned() + "\u{2026}";
        if text_width(ui, &shown, font) <= room {
            return shown;
        }
    }
    "\u{2026}".to_owned()
}

/// The name over a group of rows (`Kind::Heading`): words only. It takes no focus, so the arrow keys pass it, and it is recorded as an element that cannot be used.
fn heading_row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, item: &Ctl) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, item.label));
    ui.painter().text(pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, item.label, group_font(), cx.t.text_dim);
    app.note(format!("menu.{}", item.id), rect, false);
}

pub(crate) fn menu_row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, item: &Ctl) {
    if item.kind == Kind::Heading {
        heading_row(app, ui, cx, item);
        return;
    }
    // A divider between two groups of rows: the line egui draws, recorded under the row's name so that a test can tell where the group begins and ends.
    if item.kind == Kind::Separator {
        let line = ui.separator();
        app.note(format!("menu.{}", item.id), line.rect, false);
        return;
    }
    let item = &menu_item_now(app, item);
    // Paste as Hyperlink is quiet for a clipboard that holds nothing it links to: the open menu lists the clipboard's formats (`paste_hyperlink.rs`).
    if item.command == Some("window.pasteAsHyperlink") {
        app.keep_link_probe(ui.ctx());
    }
    let enabled = ctl_enabled(app, item);
    let checked = item.kind == Kind::Check && app.check_state(item);
    let current = pickers::is_current(app, item);
    let key = item.command.and_then(|command| crate::shortcuts::hint_for(ui.ctx(), command));
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
    if item.kind == Kind::Check {
        widgets::name_check(&resp, enabled, checked, item.label);
    } else if current {
        widgets::name_toggle(&resp, enabled, true, item.label);
    } else {
        widgets::name_button(&resp, enabled, item.label);
    }
    paint_button_bg(ui, rect, &resp, enabled, current, &cx.t, 3);
    let painter = ui.painter();
    let mut text_x = rect.left() + 30.0;
    if item.kind == Kind::Check {
        let b = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), vec2(13.0, 13.0));
        // The box of the ribbon's check boxes (`draw_small`): the accent filled with a tick when it is on.
        painter.rect(
            b,
            CornerRadius::same(2),
            if checked { cx.t.accent } else { cx.t.input_fill },
            Stroke::new(1.0, if enabled { cx.t.input_border } else { cx.t.text_disabled }),
            StrokeKind::Inside,
        );
        if checked {
            let (a, m, z) = (b.left_top() + vec2(2.5, 6.5), b.left_top() + vec2(5.5, 9.5), b.left_top() + vec2(10.5, 3.5));
            painter.line_segment([a, m], Stroke::new(1.6, cx.t.accent_text));
            painter.line_segment([m, z], Stroke::new(1.6, cx.t.accent_text));
        }
    } else if item.sample != Sample::Icon {
        let area = Rect::from_min_size(pos2(rect.left() + 8.0, rect.top()), vec2(pickers::SAMPLE_W, rect.height()));
        pickers::paint_sample(painter, area, item.sample, &cx.t, enabled);
        text_x = area.right() + 10.0;
    } else {
        icons::paint(painter, Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), Vec2::splat(16.0)), item.icon, &cx.t, enabled);
    }
    // A row with a palette (Background Color) opens the colours beside it, as a row with items opens them.
    let opens_menu = !item.items.is_empty()
        || matches!(
            item.body,
            Body::VariantColours | Body::ThemeEffects | Body::ThemeConnectors | Body::RuleSets | Body::RuleSources | Body::LinkedRows
        )
        || item.palette.is_some();
    // A row in a list cut to the room beside its parent (`submenu_placement`) shows as much of its label as fits, and an ellipsis for the rest.
    let label = elided(ui, item.label, &label_font(), rect.right() - text_x - if opens_menu { 22.0 } else { 6.0 });
    let painter = ui.painter();
    painter.text(pos2(text_x, rect.center().y), Align2::LEFT_CENTER, &label, label_font(), label_colour(&cx.t, enabled));
    if opens_menu {
        icons::chevron(painter, pos2(rect.right() - 10.0, rect.center().y), 2.5, label_colour(&cx.t, enabled));
    }
    // The key of a command that shows it, at the right edge of the row (`shortcuts::KEY_SHOWN`).
    if let Some(key) = &key {
        let edge = rect.right() - if opens_menu { 26.0 } else { 10.0 };
        painter.text(pos2(edge, rect.center().y), Align2::RIGHT_CENTER, key, label_font(), if enabled { cx.t.text_dim } else { cx.t.text_disabled });
    }
    let element = format!("menu.{}", item.id);
    app.keytips_row(&element, resp.id, enabled);
    app.note(element, rect, enabled);
    // A live row that opens a list beside it shows none: the tip would lie over the list.
    if !(enabled && opens_menu) {
        row_tip(app, ui, cx, &resp, item, enabled);
    }
    if opens_menu {
        // A menu inside a menu opens beside its row. It is as tall as the window lets it be, and in a window too short for it, it scrolls with a bar that
        // is always drawn: egui's own bar shows only under the pointer, so a person saw no sign of the rows below.
        if enabled {
            // The list opens on the side of its parent that has room for it, never over the parent (`submenu_placement`). egui opens a submenu to the right of its row (to the
            // left in a right-to-left interface) and falls back by whether the whole popup fits the window: the interface's direction is turned for this one popup to say which
            // side is wanted, and put back, and the arrow keys then open and close it by the side it is on.
            let wanted = menu_width(ui, item.items, false).max(match (item.body, item.palette) {
                (Body::VariantColours, _) => super::color_sets::WIDTH,
                (Body::ThemeEffects | Body::ThemeConnectors, _) => super::scheme_tiles::WIDTH,
                (Body::RuleSets | Body::RuleSources, _) => super::rule_rows::WIDTH,
                (Body::LinkedRows, _) => super::linked_rows::width(ui, &super::linked_rows::read(app)),
                (_, Some(_)) => super::palette::WIDTH,
                _ => 0.0,
            });
            let (side, popup_w) = submenu_side(ui, &resp, wanted);
            let (scroll, margin) = (egui::style::ScrollStyle::solid().allocated_width(), egui::Frame::menu(ui.style()).total_margin().sum().x);
            let native = ui.style().right_to_left;
            ui.style_mut().right_to_left = side == Side::Left;
            egui::containers::menu::SubMenu::new().show(ui, &resp, |ui| {
                ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
                // egui paints the bar's handle in the fill of an idle widget, which the theme makes the list's own white: the handle takes the input border's
                // grey, so that it shows. (The rows paint themselves from the tokens and use no egui widget.)
                ui.visuals_mut().widgets.inactive.bg_fill = cx.t.input_border;
                // (Room for the scroll bar a long list has.) A list cut to the room beside its parent keeps the rows' labels inside it (`menu_row` elides them).
                let wide = wanted.min((popup_w - scroll - margin).max(0.0));
                ui.set_width(wide + ui.spacing().scroll.allocated_width());
                // As tall as its rows, up to `height`. Not cut to the room under the row the menu opened from (what the popup's last size leaves it): a
                // list taller than that is moved up to fit the window, as any menu is.
                let height = submenu_height(ui.ctx().content_rect().height());
                egui::ScrollArea::vertical().max_height(height).min_scrolled_height(height).auto_shrink([true, true]).show(ui, |ui| {
                    if item.body == Body::VariantColours {
                        design::colour_rows(app, ui, cx);
                        ui.separator();
                        super::color_sets::rows(app, ui, cx);
                        ui.separator();
                    }
                    if let Some(kind) = super::scheme_tiles::kind_of(item.body) {
                        super::scheme_tiles::tiles(app, ui, cx, kind);
                    }
                    match item.body {
                        Body::RuleSets => super::rule_rows::sets(app, ui, cx),
                        Body::RuleSources => super::rule_rows::sources(app, ui, cx),
                        Body::LinkedRows => super::linked_rows::rows(app, ui, cx),
                        _ => {}
                    }
                    if let Some(palette) = item.palette {
                        super::palette::colour_menu(app, ui, cx, item, palette);
                    }
                    for sub in item.items {
                        menu_row(app, ui, cx, sub);
                    }
                    // The arrow keys bring the row the focus comes to into view.
                    menu_scroll::follow_focus(ui);
                });
            });
            ui.style_mut().right_to_left = native;
        }
    } else if resp.clicked() && enabled {
        app.keep_split_choice(item);
        app.run_ribbon_command(ui.ctx(), item);
        chosen(app, ui);
    }
}

/// Runs what a press on `ctl` does: its command, if it has one. A command run from the card of a folded group closes the card, as a row chosen in
/// a menu does: a button, a tool picked, a toggle such as Bold, the launcher and the split button's icon all agree with its menu, and a tool does not leave the
/// card over the drawing. **A check box does not**: the card stays so that a person can tick several in a row (Ruler, then Grid).
fn press(app: &mut DiacraftApp, ui: &Ui, ctl: &Ctl) {
    app.run_ribbon_command(ui.ctx(), ctl);
    if ctl.kind != Kind::Check {
        close_fold_card(app, ui.ctx());
    }
}

/// Whether a KeyTip asked in this frame for what `ctl` does (`keytips.rs`); the control that is asked answers once.
fn key_asked(app: &mut DiacraftApp, cx: Cx, ctl: &Ctl) -> bool {
    app.keytips_take(Target::Control { tab: cx.tab, id: ctl.id })
}

/// The KeyTip of a control with a menu opens the menu under `resp`, a split button's too. A box's KeyTip opens its list.
fn open_if_asked(app: &mut DiacraftApp, ui: &Ui, cx: Cx, ctl: &Ctl, resp: &egui::Response) {
    if key_asked(app, cx, ctl) && (ctl.kind == Kind::Combo || opens_menu(ctl)) {
        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(resp));
    }
}

/// A large split button (Paste): the icon runs the control's command, and the label with its arrow under the icon opens the menu. Each part is
/// quiet by itself: with an empty clipboard Paste does nothing and the menu can still hold what applies (Duplicate).
fn draw_big_split(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl, rect: Rect) {
    // The arrow keeps the table's name; the own part is what it is now (`own_part`).
    let options = format!("{} options", ctl.label);
    let ctl = &own_part(app, ctl);
    let main_on = ctl.command.is_some_and(|c| app.command_enabled(c).is_ok());
    let menu_on = ctl.items.iter().any(|item| ctl_enabled(app, item));
    let split_y = rect.top() + 4.0 + BIG_ICON + 3.0;
    let main = Rect::from_min_max(rect.min, pos2(rect.max.x, split_y));
    let under = Rect::from_min_max(pos2(rect.min.x, split_y), rect.max);
    let id = ui.scope_id().with(("big", cx.tab, ctl.id));
    let main_resp = ui.interact(main, id.with("main"), if main_on { Sense::click() } else { Sense::hover() });
    let menu_resp = ui.interact(under, id.with("menu"), if menu_on { Sense::click() } else { Sense::hover() });
    widgets::name_button(&main_resp, main_on, ctl.label);
    widgets::name_button(&menu_resp, menu_on, &options);
    paint_button_bg(ui, main, &main_resp, main_on, false, &cx.t, 4);
    paint_button_bg(ui, under, &menu_resp, menu_on, false, &cx.t, 4);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(rect.center().x, rect.top() + 4.0 + BIG_ICON / 2.0), Vec2::splat(BIG_ICON)),
        ctl.icon,
        &cx.t,
        main_on,
    );
    paint_big_caption(ui, ctl, rect, split_y, label_colour(&cx.t, menu_on || main_on));
    tip_of(app, cx, &main_resp, ctl, main_on);
    arrow_tip(app, cx, &menu_resp, ctl, &options, menu_on);
    let any = main_on || menu_on;
    app.note(format!("ribbon.{}.{}", cx.tab, ctl.id), rect, any);
    app.note(format!("ribbon.{}.{}.main", cx.tab, ctl.id), main, main_on);
    app.note(format!("ribbon.{}.{}.menu", cx.tab, ctl.id), under, menu_on);
    if main_resp.clicked() && main_on {
        press(app, ui, ctl);
    }
    open_if_asked(app, ui, cx, ctl, &menu_resp);
    menu_popup(app, ui, cx, &menu_resp, ctl);
}

fn draw_big(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl, rect: Rect) {
    if ctl.kind == Kind::Split && ctl.command.is_some() {
        return draw_big_split(app, ui, cx, ctl, rect);
    }
    let enabled = ctl_enabled(app, ctl);
    let resp = ui.interact(rect, ui.scope_id().with(("big", cx.tab, ctl.id)), if enabled { Sense::click() } else { Sense::hover() });
    // A large button that is a toggle (Auto Size) shows whether it is on.
    let pressed = ctl.press != Press::None && app.ctl_pressed(ctl) == Pressed::On;
    if ctl.press == Press::None {
        widgets::name_button(&resp, enabled, ctl.label);
    } else {
        widgets::name_toggle(&resp, enabled, pressed, ctl.label);
    }
    paint_button_bg(ui, rect, &resp, enabled, pressed, &cx.t, 4);
    let icon_rect = Rect::from_center_size(pos2(rect.center().x, rect.top() + 4.0 + BIG_ICON / 2.0), Vec2::splat(BIG_ICON));
    icons::paint(ui.painter(), icon_rect, ctl.icon, &cx.t, enabled);
    paint_big_caption(ui, ctl, rect, rect.top() + 4.0 + BIG_ICON + 3.0, label_colour(&cx.t, enabled));
    tip_of(app, cx, &resp, ctl, enabled);
    app.note(format!("ribbon.{}.{}", cx.tab, ctl.id), rect, enabled);
    if matches!(ctl.kind, Kind::Menu | Kind::Split) {
        open_if_asked(app, ui, cx, ctl, &resp);
        menu_popup(app, ui, cx, &resp, ctl);
    } else if (key_asked(app, cx, ctl) || resp.clicked()) && enabled {
        press(app, ui, ctl);
    }
}

/// How wide the strip at the right of a small split button is: the arrow that opens its menu.
const SPLIT_STRIP: f32 = 11.0;

fn draw_small(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl, rect: Rect, labels: bool) {
    // A Drawing Tools button's arrow is its menu, Drawing Tools, and its own part is the tool used last (`own_part`); another split's arrow is its options.
    let menu_name = if follows_last_tool(ctl) { ctl.label.to_owned() } else { format!("{} options", ctl.label) };
    let ctl = &own_part(app, ctl);
    // A small split button (Bullets): its icon runs the command, a narrow strip at its right opens the menu, and each is quiet by itself.
    let split = ctl.kind == Kind::Split && ctl.command.is_some();
    let main_on = ctl.command.is_some_and(|c| app.command_enabled(c).is_ok());
    let enabled = if split { main_on } else { ctl_enabled(app, ctl) };
    let strip = Rect::from_min_max(pos2(rect.right() - SPLIT_STRIP, rect.min.y), rect.max);
    let main = if split { Rect::from_min_max(rect.min, pos2(strip.left(), rect.max.y)) } else { rect };
    let checked = ctl.kind == Kind::Check && app.check_state(ctl);
    let resp = ui.interact(main, ui.scope_id().with(("small", cx.tab, ctl.id)), if enabled { Sense::click() } else { Sense::hover() });
    let menu_on = split && ctl.items.iter().any(|item| ctl_enabled(app, item));
    let menu_resp = split.then(|| {
        let r = ui.interact(strip, ui.scope_id().with(("small-menu", cx.tab, ctl.id)), if menu_on { Sense::click() } else { Sense::hover() });
        widgets::name_button(&r, menu_on, &menu_name);
        r
    });
    let pressed = app.ctl_pressed(ctl);
    if ctl.kind == Kind::Check {
        widgets::name_check(&resp, enabled, checked, ctl.label);
    } else if ctl.press != super::spec::Press::None {
        widgets::name_toggle(&resp, enabled, pressed == Pressed::On, ctl.label);
    } else {
        widgets::name_button(&resp, enabled, ctl.label);
    }
    paint_button_bg(ui, rect, &resp, enabled, pressed == Pressed::On, &cx.t, 3);
    if pressed == Pressed::Part {
        // Some of the shapes have it: the outline of a pressed button, and none of its fill.
        ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, cx.t.accent), StrokeKind::Inside);
    }
    let bar = pickers::bar_colour(app, ctl);
    let painter = ui.painter();
    let colour = label_colour(&cx.t, enabled);
    if ctl.kind == Kind::Check {
        let b = Rect::from_center_size(pos2(rect.left() + 13.0, rect.center().y), vec2(14.0, 14.0));
        let border = if enabled { cx.t.input_border } else { cx.t.text_disabled };
        painter.rect(b, CornerRadius::same(2), if checked { cx.t.accent } else { cx.t.input_fill }, Stroke::new(1.0, border), StrokeKind::Inside);
        if checked {
            let (a, m, z) = (b.left_top() + vec2(3.0, 7.0), b.left_top() + vec2(6.0, 10.0), b.left_top() + vec2(11.0, 4.0));
            painter.line_segment([a, m], Stroke::new(1.6, cx.t.accent_text));
            painter.line_segment([m, z], Stroke::new(1.6, cx.t.accent_text));
        }
        painter.text(pos2(rect.left() + 26.0, rect.center().y), Align2::LEFT_CENTER, ctl.label, label_font(), colour);
    } else if labels {
        let icon_c = pos2(rect.left() + 6.0 + SMALL_ICON / 2.0, rect.center().y);
        icons::paint(painter, Rect::from_center_size(icon_c, Vec2::splat(SMALL_ICON)), ctl.icon, &cx.t, enabled);
        if let Some(mix) = &bar {
            pickers::paint_bar(painter, Rect::from_min_max(icon_c + vec2(-7.0, 6.0), icon_c + vec2(7.0, 9.5)), mix, &cx.t, enabled);
        }
        painter.text(pos2(rect.left() + 6.0 + SMALL_ICON + 6.0, rect.center().y), Align2::LEFT_CENTER, ctl.label, label_font(), colour);
        if matches!(ctl.kind, Kind::Menu | Kind::Split) {
            icons::chevron(painter, pos2(rect.right() - 9.0, rect.center().y), 2.5, colour);
        }
    } else {
        let icon_c = pos2(rect.left() + ICON_BTN / 2.0, rect.center().y);
        icons::paint(painter, Rect::from_center_size(icon_c, Vec2::splat(SMALL_ICON + 2.0)), ctl.icon, &cx.t, enabled);
        if let Some(mix) = &bar {
            pickers::paint_bar(painter, Rect::from_min_max(icon_c + vec2(-7.0, 6.5), icon_c + vec2(7.0, 10.0)), mix, &cx.t, enabled);
        }
        if matches!(ctl.kind, Kind::Menu | Kind::Split) {
            icons::chevron(painter, pos2(rect.right() - 7.0, rect.center().y), 2.0, colour);
        }
    }
    tip_of(app, cx, &resp, ctl, enabled);
    app.note(format!("ribbon.{}.{}", cx.tab, ctl.id), rect, enabled || menu_on);
    if let Some(menu_resp) = menu_resp {
        app.note(format!("ribbon.{}.{}.main", cx.tab, ctl.id), main, enabled);
        app.note(format!("ribbon.{}.{}.menu", cx.tab, ctl.id), strip, menu_on);
        arrow_tip(app, cx, &menu_resp, ctl, &menu_name, menu_on);
        if resp.clicked() && enabled {
            press(app, ui, ctl);
        }
        open_if_asked(app, ui, cx, ctl, &menu_resp);
        menu_popup(app, ui, cx, &menu_resp, ctl);
    } else if matches!(ctl.kind, Kind::Menu | Kind::Split) {
        open_if_asked(app, ui, cx, ctl, &resp);
        menu_popup(app, ui, cx, &resp, ctl);
    } else if resp.double_clicked() && enabled && ctl.command == Some("format.painter") {
        // A double click on the Format Painter keeps it on until Escape (`painter.rs`).
        app.run_ribbon_params(ui.ctx(), "format.painter", &json!({"on": true, "keep": true}));
        close_fold_card(app, ui.ctx());
    } else if (key_asked(app, cx, ctl) || resp.clicked()) && enabled {
        press(app, ui, ctl);
    }
}

fn draw_row_item(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl, rect: Rect) {
    if ctl.kind != Kind::Combo {
        return draw_small(app, ui, cx, ctl, rect, false);
    }
    // A box with a drop-down arrow, for a font or a size: it shows what the selection has (nothing when the shapes differ) and opens
    // a list (`pickers`). Its caption is its hint while nothing is selected.
    let enabled = ctl_enabled(app, ctl);
    let resp = ui.interact(rect, ui.scope_id().with(("combo", cx.tab, ctl.id)), if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_button(&resp, enabled, ctl.label);
    let r = rect.shrink2(vec2(0.0, 1.0));
    ui.painter().rect(r, CornerRadius::same(3), cx.t.input_fill, Stroke::new(1.0, cx.t.input_border), StrokeKind::Inside);
    paint_button_bg(ui, r, &resp, enabled, false, &cx.t, 3);
    let colour = label_colour(&cx.t, enabled);
    let shown = if enabled {
        match ctl.id {
            "Font" => pickers::font_label(app),
            "FontSize" => pickers::size_label(app),
            _ => None,
        }
    } else {
        Some(ctl.label.to_owned())
    };
    if let Some(text) = shown {
        let clip = Rect::from_min_max(r.min, pos2(r.right() - 16.0, r.max.y));
        ui.painter().with_clip_rect(clip).text(pos2(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, text, label_font(), colour);
    }
    icons::chevron(ui.painter(), pos2(r.right() - 8.0, r.center().y), 2.5, colour);
    app.note(format!("ribbon.{}.{}", cx.tab, ctl.id), rect, enabled);
    let control = *ctl;
    // A box's KeyTip opens its list, whose box takes the keyboard with its text selected.
    open_if_asked(app, ui, cx, ctl, &resp);
    egui::Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| match control.id {
        "Font" => pickers::font_menu(app, ui, cx, &control),
        "FontSize" => pickers::size_menu(app, ui, cx, &control),
        _ => {}
    });
    tip_of(app, cx, &resp, ctl, enabled);
}

fn draw_gallery(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl, rect: Rect, compact: bool) {
    let enabled = ctl_enabled(app, ctl);
    let resp = ui.interact(rect, ui.scope_id().with(("gallery", cx.tab, ctl.id)), if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_button(&resp, enabled, ctl.label);
    let strip = rect.shrink2(vec2(0.0, 4.0));
    ui.painter().rect(strip, CornerRadius::same(3), cx.t.input_fill, Stroke::new(1.0, cx.t.input_border), StrokeKind::Inside);
    let tiles = if compact { 1 } else { 3 };
    let (fill, accent) = if enabled { (cx.t.icon_fill, cx.t.icon_accent) } else { (cx.t.icon_fill_disabled, cx.t.icon_ink_disabled) };
    if matches!(ctl.body, Body::Themes | Body::Variants) {
        // The Design tab's galleries draw the tiles of the engine's themes and variants, and each tile is a control (`ribbon/design.rs`).
        design::strip(app, ui, cx, ctl, strip, compact);
    } else {
        for i in 0..tiles {
            let x = strip.left() + 4.0 + i as f32 * 46.0;
            let tile = Rect::from_min_size(pos2(x, strip.top() + 4.0), vec2(42.0, strip.height() - 8.0));
            ui.painter().rect_filled(tile, CornerRadius::same(2), fill);
            ui.painter().text(pos2(tile.center().x, tile.top() + 6.0), Align2::CENTER_TOP, "Aa", theme::font(12.0), label_colour(&cx.t, enabled));
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(tile.left() + 6.0, tile.bottom() - 12.0), vec2(30.0, 4.0)),
                CornerRadius::same(1),
                accent,
            );
        }
    }
    let arrow = Rect::from_min_max(pos2(strip.right() - 16.0, strip.top()), strip.max);
    ui.painter().line_segment([arrow.left_top(), arrow.left_bottom()], Stroke::new(1.0, cx.t.input_border));
    icons::chevron(ui.painter(), arrow.center(), 2.5, label_colour(&cx.t, enabled));
    tip_of(app, cx, &resp, ctl, enabled);
    app.note(format!("ribbon.{}.{}", cx.tab, ctl.id), rect, enabled);
    app.note(format!("ribbon.{}.{}.more", cx.tab, ctl.id), arrow, enabled);
    open_if_asked(app, ui, cx, ctl, &resp);
    menu_popup(app, ui, cx, &resp, ctl);
}

/// The button a folded group is: its icon over its label and an arrow, opening the whole group under it.
fn draw_fold(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, group: &Group, rect: Rect) {
    let resp = ui.interact(rect, ui.scope_id().with(("fold", cx.tab, group.id)), Sense::click());
    widgets::name_button(&resp, true, group.label);
    paint_button_bg(ui, rect, &resp, true, false, &cx.t, 4);
    let any = {
        let mut any = false;
        group.walk(&mut |c| any |= ctl_enabled(app, c));
        any
    };
    // The icon with the arrow beside it, and the name under them in at most two lines.
    let icon_rect = Rect::from_center_size(pos2(rect.center().x - 5.0, rect.top() + 4.0 + 12.0), Vec2::splat(24.0));
    icons::paint(ui.painter(), icon_rect, group.icon, &cx.t, any);
    let colour = label_colour(&cx.t, true);
    icons::chevron(ui.painter(), pos2(icon_rect.right() + 6.0, icon_rect.center().y + 1.0), 2.5, colour);
    let (first, second) = two_lines(group.label);
    let y = rect.top() + 4.0 + 24.0 + 4.0;
    ui.painter().text(pos2(rect.center().x, y), Align2::CENTER_TOP, &first, group_font(), colour);
    if let Some(second) = &second {
        ui.painter().text(pos2(rect.center().x, y + 12.0), Align2::CENTER_TOP, second, group_font(), colour);
    }
    let tip = Supertip { title: group.label.to_owned(), description: None, notes: Vec::new() };
    if let Some(link) = tips::supertip(&resp, Spot::Ribbon, true, &tip, || tips::topic_of(&[Place::Group(group.id.to_owned())])) {
        app.open_tip_link(link);
    }
    app.note(format!("ribbon.{}.fold.{}", cx.tab, group.id), rect, true);
    fold_card(app, ui, cx, group, &resp);
}

/// Whether a click this frame landed outside the card and everything open over it: on a layer that is not a popup's. The card and the menus opened from
/// its controls are popups (`Order::Foreground`); the ribbon, the drawing and the bars are not.
fn clicked_outside_popups(ctx: &egui::Context) -> bool {
    let (clicked, at) = ctx.input(|i| (i.pointer.any_click(), i.pointer.interact_pos()));
    if !clicked {
        return false;
    }
    let Some(at) = at else { return true };
    // The ribbon shown over the page while it is collapsed is a `Foreground` layer too, and is the ribbon, not a popup.
    !ctx.layer_id_at(at).is_some_and(|layer| layer.order == egui::Order::Foreground && layer.id != egui::Id::unique(OVERLAY_ID))
}

/// The card a folded group's button opens: the whole group as designed, in a popup under the button.
///
/// **Why the card is not egui's usual menu popup.** egui keeps one open popup in its memory, and a menu opened from a control inside the card (Align,
/// Operations, the arrow of Paste) takes that place: the card, which held it, was closed in the next frame and its menu with it, so no menu of a folded
/// group could be opened. The card's own state is therefore kept here (`UiState::fold_card`, opened by a press on the button) and egui's memory is left
/// to the menu over it. What egui's popup did by itself is done here:
///
/// * **a press on the button** opens the card or closes it;
/// * **a click outside** the card and the menus over it closes it ([`clicked_outside_popups`]), and a click on the card itself, away from its controls,
///   keeps it;
/// * **a row chosen** in a menu opened from the card closes the menu and the card ([`chosen`]), and **so does a command run by any other control of the
///   card** (a button, a tool picked, a toggle such as Bold, the launcher, the icon of a split button: [`press`]), so that a split button's
///   icon and its menu agree and a tool is not picked with the card left over the drawing; **a check box ticked leaves the card open**, so that several can be
///   ticked in a row;
/// * **Escape** closes the menu over the card first and the card only when no menu is open (egui's popup closes on any Escape, so the card is kept
///   when a menu was open as the key came); and every key of the drawing (Escape, the arrows, F2, typing) stands aside while a card or a menu is open
///   (`DiacraftApp::menu_open`, in `edit/keys.rs`);
/// * a dialog that opens closes the card, and so does a pass that does not draw the card's button (another tab, a window with room for the group).
fn fold_card(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, group: &Group, button: &egui::Response) {
    let ctx = ui.ctx().clone();
    let card = egui::Popup::default_response_id(button);
    let mut open = app.open_fold_card(&ctx) == Some(card);
    // The group's KeyTip opens the card.
    let keyed = app.keytips_take(Target::Fold { tab: cx.tab, group: group.id });
    if button.clicked() {
        open = !open;
    } else if keyed {
        open = true;
    } else if open && (clicked_outside_popups(&ctx) || app.is_modal_open()) {
        open = false;
    }
    // Asked before this frame's menus are drawn: egui's memory still holds the menu that was open as the key came.
    let menu_was_open = egui::Popup::is_any_open(&ctx);
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    if !open {
        if app.ui.fold_card.is_some_and(|(id, _)| id == card) {
            app.ui.fold_card = None;
        }
        return;
    }
    app.ui.fold_card = Some((card, ctx.cumulative_pass_nr()));
    let mut shown = true;
    let (group, cx2) = (*group, cx);
    egui::Popup::menu(button).open_bool(&mut shown).close_behavior(egui::PopupCloseBehavior::IgnoreClicks).show(|ui| {
        let lay = layout(ui, &group, Level::Full);
        let (rect, _) = ui.allocate_exact_size(vec2(lay.width + 1.0, BODY_H), Sense::hover());
        draw_group(app, ui, cx2, &group, Level::Full, rect.min);
    });
    if !shown && escape && menu_was_open {
        // The Escape was the menu's, which closed with it: the card stays.
        shown = true;
    }
    if !shown && app.ui.fold_card.is_some_and(|(id, _)| id == card) {
        app.ui.fold_card = None;
        ctx.request_repaint();
    }
}

/// A row of a menu was chosen and its command ran: the menu closes, and so does the card of a folded group the menu was opened from.
pub(crate) fn chosen(app: &mut DiacraftApp, ui: &Ui) {
    ui.close();
    close_fold_card(app, ui.ctx());
}

/// Closes the card of a folded group, if one is open (the next frame does not draw it); nothing to do for a group as designed.
fn close_fold_card(app: &mut DiacraftApp, ctx: &egui::Context) {
    app.ui.fold_card = None;
    ctx.request_repaint();
}

impl DiacraftApp {
    /// A row of a menu was chosen: a split button whose own part is the row chosen last remembers it (`own_part`). The Drawing Tools buttons read the tool
    /// the window is on instead.
    fn keep_split_choice(&mut self, item: &Ctl) {
        match item.id {
            "TextBoxInsertHorizontal" => self.ui.edit.vertical_text_box = false,
            "TextBoxInsertVertical" => self.ui.edit.vertical_text_box = true,
            _ => {}
        }
    }

    /// The card of the folded group that is open, if one is: it counts as open only while the last pass or this one drew it, so a card whose button is not
    /// drawn any more (another tab, a window with room for the group, the File view) is closed (`UiState::fold_card`).
    pub(crate) fn open_fold_card(&self, ctx: &egui::Context) -> Option<egui::Id> {
        let (card, pass) = self.ui.fold_card?;
        (ctx.cumulative_pass_nr().saturating_sub(pass) <= 1).then_some(card)
    }

    /// Whether a menu is open, or the card of a folded group: the keys of the drawing stand aside, as Escape closes it first. (The card is not in egui's
    /// memory of open popups: a menu over it must be.)
    pub(crate) fn menu_open(&self, ctx: &egui::Context) -> bool {
        egui::Popup::is_any_open(ctx) || self.open_fold_card(ctx).is_some()
    }

    /// A check box's state: whether what its command toggles is on.
    pub(crate) fn check_state(&self, ctl: &Ctl) -> bool {
        match ctl.command {
            Some("view.rulers") => self.ui.show_rulers,
            Some("view.grid") => self.ui.show_grid,
            Some("view.guides") => self.ui.show_guides,
            Some("view.connectionPoints") => self.ui.show_connection_points,
            // The drawing's AutoConnect box (the program's setting over it: off, the box is shown clear).
            Some("view.autoConnect") => self.autoconnect_box(),
            // The drawing's Page Breaks box, and the page's Avoid Page Breaks (`relayout_ui.rs`).
            Some("view.pageBreaks") => self.page_breaks_box(),
            Some("arrange.avoidPageBreaks") => self.avoid_breaks_checked(),
            // A Snap & Glue option of the document (Dynamic Grid): the one its parameters name, as the document holds it now.
            Some("snap.set") => self.snap_box_checked(ctl.args),
            // Apply Theme to New Shapes: the person's setting (`theme.apply_to_new_shapes`).
            Some("theme.apply_to_new_shapes") => self.session.apply_theme_to_new_shapes(),
            // Allow Themes: ticked while no shape selected holds a theme lock (`format_fx.rs`).
            Some("format.allowThemes") => self.themes_allowed(),
            // Show Line Jumps: the page on view shows line jumps, read from the page as a press reads it (`ribbon/design.rs`).
            Some("connector.line_jumps") => self.line_jumps_on(),
            // A Reroute choice of a connector's menu: the one the connectors selected have (`edit/legs.rs`).
            Some("connector.reroute") => {
                serde_json::from_str::<Value>(ctl.args).ok().and_then(|v| v["mode"].as_str().map(str::to_owned)).as_deref() == self.selected_reroute()
            }
            // Lock Container: every container selected is locked (`container_ui.rs`).
            Some("window.containerDo") => self.container_locked(),
            // Hide Picture: the picture of the position selected is hidden (`org_ui.rs`).
            Some("window.orgChartDo") => self.org_picture_hidden(),
            // Change Style's Apply Automatic Layouts to Shape Styles: the window's own mark.
            Some("window.orgChartAutoLayout") => self.ui.org_auto_layout,
            Some("window.shapes") => !self.ui.shapes_collapsed,
            Some("window.fullScreen") => self.is_full_screen(),
            Some("window.pane") => self.pane_checked(ctl.args),
            // External Data Window: whether the window is open, below the drawing or in the right dock (`external_data/`).
            Some("window.externalData") => self.external_data_shown(),
            // Autolink After Refresh: the refreshes the window makes link the rows they add (`refresh_data.rs`).
            Some("window.autolinkAfterRefresh") => self.ui.refresh.autolink,
            // The View group of the ShapeSheet Design tab: Formulas and Values (`sheet/mod.rs`).
            Some("window.sheetView") => self.sheet_view_checked(ctl.args),
            // Reveal Tags (the pane's Show Markup box): the markers of the comments show on the page (`comments_ui.rs`).
            Some("comment.markers") => self.comment_markers_on(),
            // Apply after Linking Data to Shapes: the drawing's own setting, on when it says nothing.
            Some("data_graphic.after_link") => self.session.document().is_none_or(diacraft_engine::graphic_after_link),
            _ => false,
        }
    }

    /// The window's context menu of the drawing area: the rows a right click offers (`spec::CANVAS_MENU`), the short menu of a click on no shape
    /// (`spec::EMPTY_CANVAS_MENU`), and when the shapes selected are connectors the connector's own (`spec::CONNECTOR_MENU`).
    /// A selection that holds a connector and another shape keeps the shape menu, which ends with the connector's routing rows.
    pub(crate) fn canvas_menu_rows(&mut self, ui: &mut Ui) {
        let cx = Cx { t: crate::theme::Tokens::get(ui.ctx()), tab: "canvas" };
        let (rows, connector_rows) = if self.ui.edit.context_hit().is_none() {
            (super::spec::EMPTY_CANVAS_MENU, false)
        } else if self.selection_is_connectors() {
            (super::spec::CONNECTOR_MENU, false)
        } else if self.selection_has_lane() {
            (super::spec::LANE_MENU, false)
        } else if self.selection_is_swimlane_part() {
            (super::spec::PHASE_MENU, false)
        } else {
            // A connector selected beside another shape adds the connector menu's routing rows to the shape menu's end.
            (super::spec::CANVAS_MENU, self.selection_kinds() == (true, true))
        };
        // While the Developer tab is on, the menu's first row is Show ShapeSheet: the shape's sheet, or the page's where the click was on no shape.
        let mut all: Vec<Ctl> = Vec::with_capacity(rows.len() + CONNECTOR_ROWS.len() + 1);
        if self.ui.developer_tab {
            all.push(super::spec::CANVAS_SHOW_SHEET);
        }
        all.extend_from_slice(rows);
        if connector_rows {
            all.extend(super::spec::CONNECTOR_MENU.iter().filter(|c| CONNECTOR_ROWS.contains(&c.id)).copied());
        }
        // The shape under the click puts its own items above the usual rows, and those at the bottom of its menu below them (`shape_actions.rs`).
        let own = self.current_page().zip(self.ui.edit.context_hit());
        // Paste Special... is on the menu of an empty part of the page (its own short menu) and of a picture, after Paste, and not on a plain shape's (
        // as the census saw them).
        if own.is_some_and(|(page, id)| self.shape_is_picture(page, id))
            && !all.iter().any(|ctl| ctl.id == super::spec::CANVAS_PASTE_SPECIAL.id)
            && let Some(at) = all.iter().position(|ctl| ctl.id == "CanvasPaste")
        {
            all.insert(at + 1, super::spec::CANVAS_PASTE_SPECIAL);
        }
        let actions = own.map_or_else(Vec::new, |(page, id)| shape_actions::read(self, page, id));
        // A shape with links, right-clicked alone, lists them by name in place of Hyperlink..., and Edit Hyperlinks... follows them (`link_rows.rs`).
        let links = own.filter(|(_, id)| self.selection().iter().all(|s| s == id)).and_then(|(page, id)| link_rows::read(self, page, id));
        if links.is_some() {
            for item in all.iter_mut().filter(|item| item.id == "CanvasHyperlink") {
                *item = super::spec::CANVAS_EDIT_HYPERLINKS;
            }
        }
        // A menu taller than the window scrolls inside it.
        let width =
            menu_width(ui, &all, false).max(shape_actions::width(ui, &actions)).max(links.as_deref().map_or(0.0, |rows| link_rows::width(ui, rows)));
        menu_scroll::tall_menu(ui, &cx.t, width, |ui| {
            if let Some((page, id)) = own {
                shape_actions::rows(self, ui, cx, page, id, &actions, false);
            }
            for item in &all {
                if item.id == "CanvasHyperlink"
                    && let (Some((page, id)), Some(links)) = (own, links.as_deref())
                {
                    link_rows::rows(self, ui, cx, page, id, links);
                }
                menu_row(self, ui, cx, item);
            }
            if let Some((page, id)) = own {
                shape_actions::rows(self, ui, cx, page, id, &actions, true);
            }
        });
    }

    /// How far the control is pressed: the tool in use, or the style or alignment the selection has (`format.rs`).
    pub(crate) fn ctl_pressed(&self, ctl: &Ctl) -> Pressed {
        if self.is_current_tool(ctl.command) { Pressed::On } else { self.press_state(ctl.press) }
    }

    /// Runs the command a ribbon control names with the parameters it carries, and tells the person if it fails.
    pub(crate) fn run_ribbon_command(&mut self, ctx: &egui::Context, ctl: &Ctl) {
        let Some(command) = ctl.command else { return };
        // A command that needs a file (`file.export` takes a path) asks for one with the native dialog first, as the File view does.
        if command == "orgchart.import" {
            self.open_employee_import();
            return;
        }
        if command == "file.export" {
            self.export_dialog(ctx);
            return;
        }
        // Paste in the context menu goes where the right click was; from the ribbon and the keys the copies land a step from the originals.
        if matches!(ctl.id, "CanvasPaste" | "ConnectorPaste" | "CanvasPasteSpecial")
            && let Some((x, y)) = self.ui.edit.context_at()
        {
            self.run_ribbon_params(ctx, command, &json!({"x": x, "y": y}));
            return;
        }
        // A box of the ShapeSheet window's View group sends the other way from how it is; the right-click row opens the sheet of the shape under the click, or the page's.
        if command == "window.sheetView" {
            let params = self.sheet_view_press(ctl.args);
            self.run_ribbon_params(ctx, command, &params);
            return;
        }
        // Edit Text in the shape's or a connector's menu opens the text of the shape right-clicked, and Show Linked Row goes to that shape's row.
        if names_the_shape_clicked(ctl) {
            let params = self.ui.edit.context_hit().map_or_else(|| json!({}), |id| json!({ "id": id }));
            self.run_ribbon_params(ctx, command, &params);
            return;
        }
        if ctl.id == "CanvasShowShapeSheet" {
            let params = match self.ui.edit.context_hit() {
                Some(id) => json!({"of": "shape", "id": id}),
                None => json!({"of": "page"}),
            };
            self.run_ribbon_params(ctx, command, &params);
            return;
        }
        // Delete acts on the selection and takes the connectors glued to it along (`edit/keys.rs`).
        if command == "shape.delete" {
            self.delete_selection();
            return;
        }
        // Auto Size is a toggle of the page on view: the control sends the state it is not in.
        if ctl.press == Press::AutoSize {
            let on = !self.auto_size_on();
            self.run_ribbon_params(ctx, command, &json!({"on": on}));
            return;
        }
        // The Insert tab's Pages group works on the page on view (`page_tabs.rs`), New Page's own part as its Blank Page does; Background Page... opens Page Setup with the parameters it carries.
        if matches!(ctl.id, "BlankPageInsertMenu" | "BlankPageInsert" | "DuplicateThisPage" | "InsertPage") {
            self.run_pages_control(ctx, ctl.id);
            return;
        }
        // Apply Theme to New Shapes is the person's setting: the box sends the state it is not in.
        if command == "theme.apply_to_new_shapes" {
            let on = !self.session.apply_theme_to_new_shapes();
            self.run_ribbon_params(ctx, command, &json!({"on": on}));
            return;
        }
        // The Design tab's connector and theme commands name the page on view, and a style the connectors selected (`ribbon/design.rs`).
        if matches!(
            command,
            "connector.style" | "connector.line_jumps" | "connector.reroute" | "connector.reset" | "theme.apply" | "theme.embellishment"
        ) {
            match self.design_params(ctl) {
                Ok(params) => self.run_ribbon_params(ctx, command, &params),
                Err(why) => self.set_notice(&why),
            }
            return;
        }
        // So is a check box of a Snap & Glue option (Dynamic Grid): it sends `snap.set` with the option the other way from how the document has it.
        if ctl.kind == Kind::Check && command == "snap.set" {
            match self.snap_box_toggle(ctl.args) {
                Some(params) => self.run_ribbon_params(ctx, command, &params),
                None => self.set_notice(&format!("internal error: `{}` names no Snap & Glue option; please report this bug", ctl.id)),
            }
            return;
        }
        let params = if ctl.args.is_empty() {
            json!({})
        } else {
            match serde_json::from_str::<Value>(ctl.args) {
                Ok(params) => params,
                Err(e) => {
                    self.set_notice(&format!("internal error: the parameters of `{}` are not JSON ({e}); please report this bug", ctl.id));
                    return;
                }
            }
        };
        self.run_ribbon_params(ctx, command, &params);
    }

    /// Runs `command` with `params` for a ribbon control, and tells the person if it fails.
    pub(crate) fn run_ribbon_params(&mut self, ctx: &egui::Context, command: &str, params: &Value) {
        // The page commands of the Design tab's Page Setup group work on the page in view, as the marks of their menus read it: left to the engine they would work on the first page
        // that is not a background, and a background page is set up by showing it.
        let named;
        let params = match self.current_page() {
            Some(page)
                if matches!(command, "page.size" | "page.orientation" | "page.auto_size" | "page.fit_to_drawing") && params.get("page").is_none() =>
            {
                let mut with_page = params.clone();
                if let Some(map) = with_page.as_object_mut() {
                    map.insert("page".to_owned(), json!(page));
                }
                named = with_page;
                &named
            }
            _ => params,
        };
        match self.execute(command, params) {
            // Fit to Drawing on a page that shows no shape changes nothing: the engine's words say why.
            Ok(answer) if command == "page.fit_to_drawing" && answer["fitted"] == json!(false) => {
                if let Some(says) = answer["says"].as_str() {
                    self.set_notice(says);
                }
            }
            // A size or an orientation chosen by hand, or a page fitted to its drawing: the whole page is put in view.
            Ok(_) if matches!(command, "page.size" | "page.orientation" | "page.fit_to_drawing") => self.fit_page_to_window(),
            Ok(_) => {}
            Err(e) => self.set_notice(&e.to_string()),
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The row that adds and removes the paper reads what a press on it does; the row of another command keeps its caption.
    #[test]
    fn menu_item_now_reads_remove_paper_on_a_page_that_has_the_paper() {
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let mut app = DiacraftApp::new(session, None);
        let paper =
            Ctl { label: "Add Paper", command: Some("format.paper"), ..super::super::spec::c("AddPaper", icons::Icon::of(icons::Base::Rect)) };
        let other = Ctl { command: Some("format.backgroundColor"), label: "Background Color", ..paper };
        assert_eq!(menu_item_now(&app, &paper).label, "Add Paper");
        app.execute("page.design_background", &json!({ "design": "sketch-paper" })).unwrap();
        assert_eq!(menu_item_now(&app, &paper).label, "Remove Paper");
        assert_eq!(menu_item_now(&app, &paper).command, Some("format.paper"));
        assert_eq!(menu_item_now(&app, &other).label, "Background Color");
    }

    #[test]
    fn a_submenu_is_as_tall_as_the_window_lets_it_be_and_never_less_than_four_rows() {
        assert_eq!(submenu_height(900.0), 876.0);
        assert_eq!(submenu_height(800.0), 776.0);
        assert_eq!(submenu_height(320.0), 296.0, "the app's least window");
        assert_eq!(submenu_height(100.0), SUBMENU_MIN_HEIGHT);
        for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0] {
            assert_eq!(submenu_height(odd), SUBMENU_MIN_HEIGHT, "{odd}");
        }
    }

    /// The right if the whole list fits there, else the left if it does, else the side with more room, cut to that room and never to less than the least.
    #[test]
    fn a_list_opens_on_the_side_with_room_for_it_and_is_cut_only_where_neither_has() {
        assert_eq!(submenu_placement(400.0, 100.0, 300.0), (Side::Right, 300.0), "room on the right: the right, whole");
        assert_eq!(submenu_placement(300.0, 900.0, 300.0), (Side::Right, 300.0), "just enough on the right");
        assert_eq!(submenu_placement(120.0, 400.0, 300.0), (Side::Left, 300.0), "the right is too narrow, the left is not");
        assert_eq!(submenu_placement(120.0, 260.0, 300.0), (Side::Left, 260.0), "neither: the side with more room, cut to it");
        assert_eq!(submenu_placement(260.0, 120.0, 300.0), (Side::Right, 260.0), "neither: the right has more");
        assert_eq!(submenu_placement(200.0, 200.0, 300.0), (Side::Right, 200.0), "a tie goes to the right");
        assert_eq!(submenu_placement(40.0, 60.0, 300.0), (Side::Left, SUBMENU_MIN_WIDTH), "no room to speak of: the least a list is cut to");
        assert_eq!(submenu_placement(40.0, 60.0, 100.0), (Side::Left, 100.0), "never wider than it wants");
        for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -50.0] {
            let (_, width) = submenu_placement(odd, odd, 300.0);
            assert!(width.is_finite() && (0.0..=300.0).contains(&width), "{odd}: {width}");
            let (_, width) = submenu_placement(100.0, 100.0, odd);
            assert!(width.is_finite() && width >= 0.0, "{odd}: {width}");
        }
    }
}
