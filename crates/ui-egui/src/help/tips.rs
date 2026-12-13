//! The window's one tip widget and the tip settings (design §6.1, §6.2 and §6.6).
//!
//! **Two kinds of tip.** A **supertip** ([`supertip`]) is on a ribbon control, a menu row, a toolbar button or an entry of the File view's rail: the name with its key in
//! bold, the description of the tips table, why the control is off, and **Learn more** where the control's place has a topic. A **plain tip** ([`ScreenTips`]) is the
//! words of any other widget. Both go through [`turn`], so they behave alike: up after the pointer has rested [`REST`] seconds (at once when the keyboard
//! reaches a ribbon control), one at a time, gone when the pointer leaves, on a press, on Escape and after [`LASTS`] seconds, and never taking the keyboard. A tip with
//! the link stays while the pointer moves into it. Every tip's words are also the control's accessible description, with tips off too.
//!
//! **Three settings govern three groups**: the ScreenTip style the ribbon, the Quick Access Toolbar, menus and the File view
//! ([`ScreenTips::menu_tip`] and [`supertip`]); Show Shapes window ScreenTips the masters ([`ScreenTips::shapes_tip`]); Show other ScreenTips everything else
//! ([`ScreenTips::screen_tip`]). Show shortcut keys in ScreenTips takes the key out of a supertip's title. The window writes what they say into egui's memory once a
//! frame ([`DiacraftApp::apply_tip_rules`]), where a plain widget can read them.
//!
//! The title line, the check that a title does not say its key twice and the way a keyboard focus is followed are adapted from WordCraft's
//! `widgets/tooltip.rs` (`docs/provenance.md`).

use std::time::Duration;

use diacraft_help::tables::{MapTarget, Place};
use egui::{Context, Id, Key, Order, PopupAnchor, Rect, RectAlign, Response, RichText, Role, Sense, Stroke, Ui, WidgetInfo, WidgetText, pos2, vec2};

use crate::app::DiacraftApp;
use crate::icons::{self, Base, Icon};
use crate::theme::{self, Tokens, size};
use crate::widgets::text_width;

/// How long the pointer rests on a control before its tip shows, in seconds.
const REST: f64 = 0.6;
/// How long a tip stays up at most, in seconds.
const LASTS: f64 = 30.0;
/// The widest a supertip is, in points.
const WIDTH: f32 = 320.0;
/// The wait of egui's own tooltips (the ones of its own widgets) while Show other ScreenTips is off: they must not come up. The browser takes a wake-up of at most about 24
/// days, so this is about eleven days.
const NEVER: f32 = 1.0e6;

/// A topic and a heading of it, which Learn more opens.
pub(crate) type Link = (String, Option<String>);

/// The ScreenTip style of Options, General.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScreenTipStyle {
    /// Show feature descriptions in ScreenTips.
    #[default]
    Descriptions,
    /// Don't show feature descriptions in ScreenTips: the name, and why a control is off.
    Names,
    /// Don't show ScreenTips.
    Off,
}

impl ScreenTipStyle {
    /// The three choices, in the order the dialog lists them.
    pub const ALL: [ScreenTipStyle; 3] = [ScreenTipStyle::Descriptions, ScreenTipStyle::Names, ScreenTipStyle::Off];

    /// The word the setting is kept and sent as.
    pub const fn word(self) -> &'static str {
        match self {
            ScreenTipStyle::Descriptions => "descriptions",
            ScreenTipStyle::Names => "names",
            ScreenTipStyle::Off => "none",
        }
    }

    /// The style a word names, or nothing.
    pub fn from_word(word: &str) -> Option<ScreenTipStyle> {
        ScreenTipStyle::ALL.into_iter().find(|style| style.word() == word)
    }

    /// What the dialog calls it.
    pub const fn label(self) -> &'static str {
        match self {
            ScreenTipStyle::Descriptions => "Show feature descriptions in ScreenTips",
            ScreenTipStyle::Names => "Don't show feature descriptions in ScreenTips",
            ScreenTipStyle::Off => "Don't show ScreenTips",
        }
    }
}

/// What the settings say of the tips, as every tip reads them.
#[derive(Clone, Copy, Debug)]
struct Rules {
    style: ScreenTipStyle,
    other: bool,
    shapes: bool,
    /// A dialog is open: it has the window, and no tip of what lies under it shows.
    modal: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules { style: ScreenTipStyle::Descriptions, other: true, shapes: true, modal: false }
    }
}

/// Which setting governs a tip.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Governed {
    Style,
    Other,
    Shapes,
}

/// Where a tip opens.
#[derive(Clone, Copy)]
pub(crate) enum Spot {
    /// Just below the ribbon, under the control, so that it covers no other control; under the control when it is not in the ribbon's band.
    Ribbon,
    /// At the right of the menu, level with the row; the range is the menu's.
    Menu(egui::Rangef),
    /// Under the pointer.
    Pointer,
}

/// The words of a supertip: the title, the description of the tips table, and why the control is off (or what else it must be told).
pub(crate) struct Supertip {
    pub(crate) title: String,
    pub(crate) description: Option<String>,
    pub(crate) notes: Vec<String>,
}

impl Supertip {
    /// The words in one piece, as a screen reader hears them.
    fn spoken(&self) -> String {
        let mut out = vec![self.title.as_str()];
        out.extend(self.description.as_deref());
        out.extend(self.notes.iter().map(String::as_str));
        out.join("\n")
    }

    /// Whether there is anything beside the control's name to say: a menu row that has nothing more shows no tip.
    pub(crate) fn says_more_than(&self, name: &str) -> bool {
        self.title != name || self.description.is_some() || !self.notes.is_empty()
    }
}

fn rules_id() -> Id {
    Id::unique("diacraft.tips.rules")
}

fn board_id() -> Id {
    Id::unique("diacraft.tips.board")
}

fn ribbon_id() -> Id {
    Id::unique("diacraft.tips.ribbon")
}

fn rules(ctx: &Context) -> Rules {
    ctx.data(|d| d.get_temp::<Rules>(rules_id())).unwrap_or_default()
}

/// Tells the tips where the ribbon band being drawn ends.
pub(crate) fn ribbon_band(ctx: &Context, bottom: f32) {
    ctx.data_mut(|d| d.insert_temp(ribbon_id(), bottom));
}

/// The one tip that is up, or waited for.
#[derive(Clone, Copy, Default)]
struct Board {
    /// The control the pointer is on, and since when.
    waiting: Option<(Id, f64)>,
    shown: Option<Shown>,
    /// A tip shut by a press, Escape or its time: it stays shut while the pointer or the keyboard is on its control.
    shut: Option<Id>,
    /// The control the keyboard was last seen on.
    focus: Option<Id>,
    /// Where the pointer was in the last frame the board looked, when it came to be there, and which frame that was. A pointer that is sent again to the place it is at has
    /// not moved: egui counts every such event as a movement, and a tip waits for a pointer that rests.
    pointer: Option<egui::Pos2>,
    moved: f64,
    looked: u64,
}

#[derive(Clone, Copy)]
struct Shown {
    id: Id,
    /// When it came up.
    at: f64,
    /// The frame it was put up in: it is drawn from the next one, when the tip it replaced is gone.
    since: u64,
    /// The last frame its control was drawn in.
    seen: u64,
    /// The keyboard put it up.
    keys: bool,
    /// Where the pointer was when it came up, for a tip under the pointer.
    pointer: Option<egui::Pos2>,
    /// The control it belongs to, and where it was drawn last: between them the pointer may move to a link.
    control: Rect,
    area: Option<Rect>,
}

/// What a frame's input says, read once.
struct Input {
    now: f64,
    pointer: Option<egui::Pos2>,
    pressed: bool,
    clicking: bool,
    escape: bool,
    dragging: bool,
    still: f64,
}

/// What the pointer has done since the board last looked: it has rested since `moved`, and not since it was last put at another place (half a point is no move).
fn note_pointer(board: &mut Board, i: &mut Input, pass: u64) {
    if board.looked != pass {
        board.looked = pass;
        match (i.pointer, board.pointer) {
            (Some(now), Some(before)) if (now - before).length() < 0.5 => {}
            (now, _) => {
                board.pointer = now;
                board.moved = i.now;
            }
        }
    }
    i.still = i.now - board.moved;
}

fn input(ctx: &Context) -> Input {
    ctx.input(|i| Input {
        now: i.time,
        pointer: i.pointer.hover_pos(),
        pressed: i.pointer.any_pressed(),
        clicking: i.pointer.any_down() || i.pointer.any_released(),
        escape: i.key_pressed(Key::Escape),
        dragging: i.pointer.is_decidedly_dragging(),
        still: 0.0,
    })
}

fn wake_after(ctx: &Context, seconds: f64) {
    ctx.request_repaint_after(Duration::try_from_secs_f64(seconds.max(0.01)).unwrap_or(Duration::from_secs(1)));
}

/// Where a tip's turn stands for one control in one frame.
struct Turn {
    key: Id,
    /// The keyboard may bring it up (a ribbon control).
    keyboard: bool,
    /// It holds a link, so it stays while the pointer is on its way to it.
    link: bool,
}

/// Gives the control of `resp` its turn at the one tip: after a rest, or at once for the keyboard, until the pointer leaves, a press, Escape or its time; and draws
/// `add` while the tip is up. → what `add` said (whether the link was pressed).
fn turn(resp: &Response, spot: Spot, t: Turn, add: impl FnOnce(&mut Ui) -> bool) -> bool {
    let ctx = resp.ctx.clone();
    let mut i = input(&ctx);
    let pass = ctx.cumulative_pass_nr();
    let key = t.key;
    let over = i.pointer.is_some() && resp.contains_pointer();
    let focused = t.keyboard && resp.has_focus();
    // A menu open over the window covers the controls under it; a drag shows no tip.
    let covered = resp.layer_id.order != Order::Foreground && (egui::Popup::is_any_open(&ctx) || rules(&ctx).modal);
    let blocked = i.dragging || covered;
    let mut board = ctx.data(|d| d.get_temp::<Board>(board_id())).unwrap_or_default();
    note_pointer(&mut board, &mut i, pass);
    if board.shown.is_some_and(|s| s.id == key && s.seen.saturating_add(1) < pass) {
        // Its control was not drawn for a while: a menu closed, a tab changed.
        board.shown = None;
    }
    follow_focus(&ctx, &mut board, resp, key, focused, &i, pass);
    follow_pointer(&ctx, &mut board, resp, key, over, focused, blocked, &i, pass);
    let mut said = false;
    if let Some(mut shown) = board.shown.filter(|s| s.id == key) {
        shown.seen = pass;
        let on_tip = i.pointer.zip(shown.area).is_some_and(|(p, area)| area.contains(p));
        let on_the_way = t.link && i.pointer.zip(shown.area).is_some_and(|(p, area)| shown.control.union(area).expand(4.0).contains(p));
        if i.escape || (i.pressed && !on_tip) || i.now - shown.at >= LASTS {
            board.shut = Some(key);
            board.shown = None;
        } else if blocked || !(over || shown.keys || on_the_way) {
            board.shown = None;
        } else {
            if shown.since < pass {
                said = draw(resp, spot, &mut shown, add);
                wake_after(&ctx, LASTS - (i.now - shown.at));
            }
            board.shown = Some(shown);
            if said {
                board.shut = Some(key);
                board.shown = None;
            }
        }
    }
    ctx.data_mut(|d| d.insert_temp(board_id(), board));
    said
}

/// The keyboard reaching a ribbon control brings its tip up at once; leaving it takes the tip away.
fn follow_focus(ctx: &Context, board: &mut Board, resp: &Response, key: Id, focused: bool, i: &Input, pass: u64) {
    if focused && board.focus != Some(key) {
        board.focus = Some(key);
        // A press that gave the focus is no keyboard.
        if !i.clicking {
            board.shut = None;
            board.shown = Some(Shown { id: key, at: i.now, since: pass, seen: pass, keys: true, pointer: None, control: resp.rect, area: None });
            ctx.request_repaint();
        }
    } else if !focused && board.focus == Some(key) {
        board.focus = None;
        if board.shown.is_some_and(|s| s.id == key && s.keys) {
            board.shown = None;
        }
    }
}

/// The pointer resting on a control brings its tip up after [`REST`] seconds; leaving lets a shut tip come back.
#[allow(clippy::too_many_arguments)]
fn follow_pointer(ctx: &Context, board: &mut Board, resp: &Response, key: Id, over: bool, focused: bool, blocked: bool, i: &Input, pass: u64) {
    if !over {
        if board.waiting.is_some_and(|(id, _)| id == key) {
            board.waiting = None;
        }
        if board.shut == Some(key) && !focused {
            board.shut = None;
        }
        return;
    }
    if i.pressed {
        board.shut = Some(key);
    }
    if blocked || board.shut == Some(key) || board.shown.is_some_and(|s| s.id == key) {
        return;
    }
    let since = match board.waiting {
        Some((id, since)) if id == key => since,
        _ => {
            board.waiting = Some((key, i.now));
            i.now
        }
    };
    let rest = (i.now - since).min(i.still);
    if rest < REST {
        wake_after(ctx, REST - rest);
        return;
    }
    board.shown = Some(Shown { id: key, at: i.now, since: pass, seen: pass, keys: false, pointer: i.pointer, control: resp.rect, area: None });
    ctx.request_repaint();
}

/// Draws the tip where `spot` says, and keeps where it was drawn.
fn draw(resp: &Response, spot: Spot, shown: &mut Shown, add: impl FnOnce(&mut Ui) -> bool) -> bool {
    let (anchor, align) = match spot {
        Spot::Ribbon => (ribbon_anchor(resp), RectAlign::BOTTOM_START),
        Spot::Menu(range) => (Rect::from_x_y_ranges(range, resp.rect.y_range()), RectAlign::RIGHT_START),
        Spot::Pointer => {
            let at = shown.pointer.map(|p| Rect::from_min_size(p, vec2(0.0, 18.0)));
            (at.unwrap_or(resp.rect), RectAlign::BOTTOM_START)
        }
    };
    let mut tooltip = egui::Tooltip::for_widget(resp);
    tooltip.popup = tooltip.popup.anchor(PopupAnchor::from(anchor)).align(align).gap(2.0);
    match tooltip.show(add) {
        Some(out) => {
            shown.area = Some(out.response.rect);
            out.inner
        }
        None => false,
    }
}

/// Under the ribbon's band, below the control.
fn ribbon_anchor(resp: &Response) -> Rect {
    match resp.ctx.data(|d| d.get_temp::<f32>(ribbon_id())) {
        Some(bottom) if resp.rect.bottom() <= bottom + 1.0 => Rect::from_x_y_ranges(resp.rect.x_range(), bottom..=bottom),
        _ => resp.rect,
    }
}

/// The pointer is on the drawing where no tip of the drawing belongs (no shape that has a ScreenTip, no handle that has one): a tip that a press shut may come back when the
/// pointer is on its thing again. The drawing is one widget under all its tips, so a press does not end with the pointer leaving a control, as it does for a ribbon control.
pub(crate) fn drawing_tip_left(ctx: &Context) {
    let mut board = ctx.data(|d| d.get_temp::<Board>(board_id())).unwrap_or_default();
    if board.shut.take().is_some() {
        ctx.data_mut(|d| d.insert_temp(board_id(), board));
    }
}

/// A supertip on a control the ScreenTip style governs: its words are the control's accessible description whatever the settings say. `place` is asked
/// for the topic only while the tip is up. → the topic Learn more was pressed for.
pub(crate) fn supertip(resp: &Response, spot: Spot, keyboard: bool, tip: &Supertip, place: impl FnOnce() -> Option<Link>) -> Option<Link> {
    resp.describe_for_accessibility(&tip.spoken());
    let style = rules(&resp.ctx).style;
    if style == ScreenTipStyle::Off {
        return None;
    }
    let up = resp.ctx.data(|d| d.get_temp::<Board>(board_id())).is_some_and(|b| b.shown.is_some_and(|s| s.id == resp.id));
    // The map is read only for the tip that is up.
    let link = if style == ScreenTipStyle::Descriptions && up { place() } else { None };
    let has_link = link.is_some();
    let pressed =
        turn(resp, spot, Turn { key: resp.id, keyboard, link: has_link }, |ui| card(ui, tip, style == ScreenTipStyle::Descriptions, has_link));
    link.filter(|_| pressed)
}

/// The body of a supertip. → whether Learn more was pressed.
fn card(ui: &mut Ui, tip: &Supertip, descriptions: bool, link: bool) -> bool {
    let t = Tokens::for_theme(ui.ctx().theme());
    ui.set_max_width(WIDTH);
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.add(egui::Label::new(RichText::new(&tip.title).font(theme::font_strong(size::LABEL)).color(t.text)).wrap());
    if let Some(words) = tip.description.as_deref().filter(|_| descriptions) {
        ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text)).wrap());
    }
    for note in &tip.notes {
        ui.add(egui::Label::new(RichText::new(note).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    }
    link && learn_more(ui, &t)
}

/// A thin rule and the link **Learn more** with a help icon. → whether it was pressed.
fn learn_more(ui: &mut Ui, t: &Tokens) -> bool {
    const WORDS: &str = "Learn more";
    let font = theme::font(size::LABEL);
    let width = text_width(ui, WORDS, &font) + 22.0;
    let (rule, _) = ui.allocate_exact_size(vec2(ui.min_rect().width().max(width), 5.0), Sense::hover());
    ui.painter().hline(rule.x_range(), rule.center().y, Stroke::new(1.0, t.separator));
    // Sense::CLICK: a link of a tip takes no keyboard.
    let (rect, link) = ui.allocate_exact_size(vec2(width, 18.0), Sense::CLICK);
    link.widget_info(|| WidgetInfo::labeled(Role::Link, true, WORDS));
    icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.left() + 7.0, rect.center().y), vec2(14.0, 14.0)), Icon::of(Base::Help), t, true);
    let words = ui.painter().text(pos2(rect.left() + 20.0, rect.center().y), egui::Align2::LEFT_CENTER, WORDS, font, t.accent);
    if link.hovered() {
        ui.painter().hline(words.x_range(), words.bottom(), Stroke::new(1.0, t.accent));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    link.clicked()
}

/// A plain tip: the words, in the look of egui's own.
fn plain(resp: &Response, governed: Governed, keyed_by_words: bool, text: &WidgetText) {
    let rules = rules(&resp.ctx);
    let shows = match governed {
        Governed::Style => rules.style != ScreenTipStyle::Off,
        Governed::Other => rules.other,
        Governed::Shapes => rules.shapes,
    };
    if !shows {
        return;
    }
    // A widget that is many things (the drawing, with its handles) gives each of them its own turn.
    let key = if keyed_by_words { resp.id.with(text.text()) } else { resp.id };
    let text = text.clone();
    turn(resp, Spot::Pointer, Turn { key, keyboard: false, link: false }, move |ui| {
        ui.set_max_width(ui.spacing().tooltip_width);
        ui.add(egui::Label::new(text));
        false
    });
}

/// The window's tips on a widget, in place of egui's `on_hover_text` (design §6.1: one tip widget).
pub(crate) trait ScreenTips: Sized {
    /// A tip of the status bar, a pane, a dialog, a page tab, the drawing: Show other ScreenTips.
    fn screen_tip(self, text: impl Into<WidgetText>) -> Self;
    /// The same for the drawing, where each thing hovered over is its own tip.
    fn drawing_tip(self, text: impl Into<WidgetText>) -> Self;
    /// The same for a widget that is disabled.
    fn disabled_screen_tip(self, text: impl Into<WidgetText>) -> Self;
    /// A tip of the ribbon, the Quick Access Toolbar, a menu or the File view: the ScreenTip style.
    fn menu_tip(self, text: impl Into<WidgetText>) -> Self;
    /// The same for a widget that is disabled.
    fn disabled_menu_tip(self, text: impl Into<WidgetText>) -> Self;
    /// A master's tip in the Shapes window: Show Shapes window ScreenTips.
    fn shapes_tip(self, text: impl Into<WidgetText>) -> Self;
    /// A tip of the other group whose content the caller draws.
    fn screen_tip_ui(self, add: impl FnOnce(&mut Ui)) -> Self;
}

impl ScreenTips for Response {
    fn screen_tip(self, text: impl Into<WidgetText>) -> Response {
        let text = text.into();
        self.describe_for_accessibility(text.text());
        if self.enabled() {
            plain(&self, Governed::Other, false, &text);
        }
        self
    }

    fn drawing_tip(self, text: impl Into<WidgetText>) -> Response {
        let text = text.into();
        if self.enabled() {
            plain(&self, Governed::Other, true, &text);
        }
        self
    }

    fn disabled_screen_tip(self, text: impl Into<WidgetText>) -> Response {
        let text = text.into();
        if !self.enabled() {
            self.describe_for_accessibility(text.text());
            plain(&self, Governed::Other, false, &text);
        }
        self
    }

    fn menu_tip(self, text: impl Into<WidgetText>) -> Response {
        let text = text.into();
        self.describe_for_accessibility(text.text());
        if self.enabled() {
            plain(&self, Governed::Style, false, &text);
        }
        self
    }

    fn disabled_menu_tip(self, text: impl Into<WidgetText>) -> Response {
        let text = text.into();
        if !self.enabled() {
            self.describe_for_accessibility(text.text());
            plain(&self, Governed::Style, false, &text);
        }
        self
    }

    fn shapes_tip(self, text: impl Into<WidgetText>) -> Response {
        let text = text.into();
        self.describe_for_accessibility(text.text());
        if self.enabled() {
            plain(&self, Governed::Shapes, false, &text);
        }
        self
    }

    fn screen_tip_ui(self, add: impl FnOnce(&mut Ui)) -> Response {
        if self.enabled() && rules(&self.ctx).other {
            turn(&self, Spot::Pointer, Turn { key: self.id, keyboard: false, link: false }, |ui| {
                add(ui);
                false
            });
        }
        self
    }
}

/// A title's key in brackets, unless the name already says one.
pub(crate) fn titled(name: &str, key: Option<&str>) -> String {
    match key {
        Some(key) if !names_a_shortcut(name) => format!("{name} ({key})"),
        _ => name.to_owned(),
    }
}

/// Whether `name` already ends in a key in brackets, so that none is added again.
fn names_a_shortcut(name: &str) -> bool {
    let Some(inner) = name.strip_suffix(')').and_then(|rest| rest.rsplit_once(" (")).map(|(_, key)| key) else {
        return false;
    };
    ["⌘", "⌃", "⌥", "⇧", "Ctrl+", "Alt+", "Shift+", "Cmd+"].iter().any(|m| inner.contains(m))
}

/// A reason of the engine, which is in lower case, as a tip says it.
pub(crate) fn capitalised(words: &str) -> String {
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The description of the tips table for a control: its own row, else its command's where the control fixes no parameters.
pub(crate) fn description_of(id: &str, command: Option<&str>, args: &str) -> Option<String> {
    let tips = diacraft_help::embedded().tips();
    let row = tips.get(id).or_else(|| command.filter(|_| args.is_empty()).and_then(|c| tips.get(c)));
    row.map(|row| row.description.clone())
}

/// The topic of the first of `places` that the help map knows: a row that says `none` ends the search with no link.
pub(crate) fn topic_of(places: &[Place]) -> Option<Link> {
    let map = diacraft_help::embedded().map();
    for place in places {
        match map.get(place) {
            Some(MapTarget::Topic { id, anchor }) => return Some((id.clone(), anchor.clone())),
            Some(MapTarget::None { .. }) => return None,
            None => {}
        }
    }
    None
}

impl DiacraftApp {
    /// The ScreenTip style (File, Options, General; `window.screentipStyle`).
    pub fn screentip_style(&self) -> ScreenTipStyle {
        self.prefs()
            .map_or(self.ui.screentip_style, |profile| ScreenTipStyle::from_word(&profile.get().interface.screentip_style).unwrap_or_default())
    }

    pub(crate) fn set_screentip_style(&mut self, style: ScreenTipStyle) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.screentip_style = style.word().to_owned());
            }
            None => self.ui.screentip_style = style,
        }
    }

    /// Show other ScreenTips (File, Options, Advanced; `window.otherTips`).
    pub fn other_tips(&self) -> bool {
        self.prefs().map_or(!self.ui.other_tips_off, |profile| profile.get().interface.other_tips)
    }

    pub(crate) fn set_other_tips(&mut self, shown: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.other_tips = shown);
            }
            None => self.ui.other_tips_off = !shown,
        }
    }

    /// Show shortcut keys in ScreenTips (File, Options, Advanced; `window.tipKeys`).
    pub fn tip_keys(&self) -> bool {
        self.prefs().map_or(!self.ui.tip_keys_off, |profile| profile.get().interface.tip_keys)
    }

    pub(crate) fn set_tip_keys(&mut self, shown: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.tip_keys = shown);
            }
            None => self.ui.tip_keys_off = !shown,
        }
    }

    /// Once a frame, before anything is drawn: what the tips read, and egui's own tooltips (those of egui's widgets) waiting as long as the window's do, or never while
    /// Show other ScreenTips is off.
    pub(crate) fn apply_tip_rules(&mut self, ctx: &Context) {
        let rules = Rules { style: self.screentip_style(), other: self.other_tips(), shapes: self.shapes_tips(), modal: self.is_modal_open() };
        ctx.data_mut(|d| d.insert_temp(rules_id(), rules));
        let wait = if rules.other { REST as f32 } else { NEVER };
        let style = ctx.global_style();
        if style.interaction.tooltip_delay != wait || style.interaction.tooltip_grace_time != 0.0 {
            ctx.all_styles_mut(|style| {
                style.interaction.tooltip_delay = wait;
                style.interaction.tooltip_grace_time = 0.0;
            });
        }
    }

    /// The key of a command run with `args`, as a tip's title writes it, with the words for a key the browser keeps to itself instead (`page_host.rs`). Both are nothing
    /// with Show shortcut keys in ScreenTips off.
    pub(crate) fn tip_key(&self, ctx: &Context, command: &str, args: &str) -> (Option<String>, Option<String>) {
        if !self.tip_keys() {
            return (None, None);
        }
        let web = self.in_browser();
        let Some(spec) = crate::shortcuts::key_for(ctx.os(), web, command, args) else { return (None, None) };
        let Some(shortcut) = crate::shortcuts::parse(spec) else { return (None, None) };
        let key = ctx.format_shortcut(&shortcut);
        if web && crate::shortcuts::kept_by_browser(ctx.os(), &shortcut) && !self.browser_keys_reach_window() {
            return (None, Some(format!("{key} belongs to the browser in a tab; open DiaCraft in its own window, or in full screen, to use it.")));
        }
        (Some(key), None)
    }

    /// The tip of a button that runs a command and is no control of the ribbon (the Quick Access Toolbar, the File view's rail): its name with its key, the description
    /// of the command's row, why it is off, and Learn more where one of `places` has a topic. The ScreenTip style governs it.
    pub(crate) fn command_tip(&mut self, resp: &Response, name: &str, command: Option<&str>, places: &[Place], enabled: bool) {
        let (key, browser) = command.map_or((None, None), |c| self.tip_key(&resp.ctx, c, ""));
        let mut notes = Vec::new();
        if !enabled {
            notes.push(match command.map(|c| self.command_enabled(c)) {
                None => "Not available yet".to_owned(),
                Some(Err(why)) => capitalised(&why),
                Some(Ok(())) => "Not available right now".to_owned(),
            });
        }
        notes.extend(browser);
        let description = command.and_then(|c| description_of(c, Some(c), ""));
        let tip = Supertip { title: titled(name, key.as_deref()), description, notes };
        if let Some(link) = supertip(resp, Spot::Pointer, false, &tip, || topic_of(places)) {
            self.open_tip_link(link);
        }
    }

    /// Opens the topic Learn more was pressed for, in the Help pane.
    pub(crate) fn open_tip_link(&mut self, link: Link) {
        let (topic, anchor) = link;
        let mut params = serde_json::json!({ "topic": topic });
        if let (Some(anchor), Some(params)) = (anchor, params.as_object_mut()) {
            params.insert("anchor".to_owned(), serde_json::Value::String(anchor));
        }
        if let Err(e) = self.execute("window.help", &params) {
            self.set_notice(&e.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_says_its_key_once() {
        assert_eq!(titled("Paste", Some("Ctrl+V")), "Paste (Ctrl+V)");
        assert_eq!(titled("Paste (Ctrl+V)", Some("Ctrl+V")), "Paste (Ctrl+V)");
        assert_eq!(titled("Open (recent)", Some("Ctrl+O")), "Open (recent) (Ctrl+O)");
        assert_eq!(titled("Bold", None), "Bold");
    }

    #[test]
    fn a_reason_starts_with_a_capital() {
        assert_eq!(capitalised("nothing is selected"), "Nothing is selected");
        assert_eq!(capitalised(""), "");
    }

    #[test]
    fn the_style_words_are_read_back() {
        for style in ScreenTipStyle::ALL {
            assert_eq!(ScreenTipStyle::from_word(style.word()), Some(style));
        }
        assert_eq!(ScreenTipStyle::from_word("loud"), None);
    }

    #[test]
    fn a_none_row_of_the_map_ends_the_search_and_a_place_with_no_row_goes_on() {
        let map = diacraft_help::embedded().map();
        let (place, id) = map
            .rows()
            .iter()
            .find_map(|r| match &r.target {
                MapTarget::Topic { id, .. } => Some((r.place.clone(), id.clone())),
                MapTarget::None { .. } => None,
            })
            .expect("the map has a topic");
        let unknown = Place::Ribbon("NoSuchControl".to_owned());
        assert_eq!(topic_of(&[unknown.clone(), place]).map(|(topic, _)| topic), Some(id));
        assert_eq!(topic_of(&[unknown]), None);
    }
}
