//! What a person does to the list of recent drawings beyond opening a row: the number of rows the list keeps (
//! File › Options › Advanced › **Show this number of Recent Documents**), a row's menu, Favorites, Remove from list
//! Clear non-favorite items and its question, Delete file, which moves the file to the system's bin (`system_bin.rs`), and the recent rows of
//! the title-bar search.
//!
//! **The number** is one of the person's settings (`[interface] recent_count` in `config.toml`), 0 to [`MOST_RECENT_COUNT`] (observed), [`DEFAULT_RECENT_COUNT`] at first
//! (DiaCraft's until RQ6 answers). A window with no settings (a test, `DIACRAFT_NO_PREFS`) keeps it for its run. **It sets how many recent rows show, never how many are kept**
//! (observed): 0 shows none and forgets none, it writes nothing to the list's file, and it never caps the favourites. A number typed in the Options box keeps
//! the longest run of its leading digits that is 50 at most (999 gives 9, observed; 51 gives 5 and 120 gives 12, ours until RQ6 answers).
//!
//! **A row's menu** (the owner's ruling of 2026-11-29; the order is DiaCraft's until RQ5 answers): Open, Open a copy, a divider, Copy path to clipboard, a divider,
//! Add to Favorites (Remove from Favorites on a favourite), Remove from list, Clear non-favorite items, a divider, Delete file ([`MENU`]). What a row does to the list is
//! [`change_list`]; the list is the window's store of recent drawings (the `RecentStore`, `recent.rs`), which every action reaches through one place,
//! `DiacraftApp::with_recent_store`.
//!
//! **The hook.** Draws the rows (Home's Recent tab, the Open page's Drawings tab) and calls [`DiacraftApp::recent_row_menu`] right after each; this file is the one
//! place the menu attaches, so that the two tasks do not edit the same lines. The menu opens on a right click at the pointer, and on Shift+F10 or the Menu key under the row
//! that has the keyboard (DiaCraft's until RQ4 answers).

use std::path::{Path, PathBuf};

use diacraft_engine::prefs::RecentStore;
use diacraft_engine::prefs::recent::{RecentEntry, name_text};
use diacraft_engine::shown;
use egui::{Align2, Context, CornerRadius, Frame, Id, Key, Margin, Modifiers, Order, Pos2, Response, Sense, Stroke, Ui, pos2, vec2};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::theme::{self, Tokens, size};

/// The most recent drawings the list keeps, and the largest number the Options box takes (until RQ6 answers): the store's own cap.
pub const MOST_RECENT_COUNT: u32 = 50;

/// The number a profile starts with (until RQ6 answers).
pub const DEFAULT_RECENT_COUNT: u32 = 50;
const _: () = assert!(DEFAULT_RECENT_COUNT <= MOST_RECENT_COUNT, "the default is a number the box takes");

/// What Home's Recent tab says while the Options number is 0 (DiaCraft's words until RQ6 answers).
pub const RECENT_OFF: &str = "The list of recent drawings is turned off in Options.";

/// The most recent drawings the title-bar search lists.
pub const SEARCH_ROWS: usize = 5;

/// The longest a name is shown in the words of the menu's actions, in characters.
const SHOWN_NAME: usize = 64;

/// Which list a row belongs to, for a menu that differs between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowList {
    /// Home's Recent tab.
    HomeRecent,
    /// The Open page's Recent place, Drawings tab.
    OpenDrawings,
    /// Home's Favorites tab.
    HomeFavorites,
    /// The Open page's Recent place, Favorites tab (DiaCraft's until RQ7 answers).
    OpenFavorites,
}

/// The width of the menu, in points: as wide as its longest row and no wider.
const MENU_WIDTH: f32 = 210.0;

/// What a row's menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAction {
    /// Opens the drawing, as a click on the row does.
    Open,
    /// Opens it as a new drawing with no file, "Copy of {name}".
    OpenCopy,
    /// Puts the path on the clipboard, as text.
    CopyPath,
    /// Marks it as a favourite.
    AddFavorite,
    /// Takes the mark away.
    RemoveFavorite,
    /// Takes the row off Recent and Favorites; the file stays.
    Remove,
    /// Asks, then takes every row that is not a favourite off the list.
    Clear,
    /// Asks, then moves the file to the system's bin (`system_bin.rs`).
    Delete,
}

impl RowAction {
    /// The menu row's words.
    pub const fn label(self) -> &'static str {
        match self {
            RowAction::Open => "Open",
            RowAction::OpenCopy => "Open a copy",
            RowAction::CopyPath => "Copy path to clipboard",
            RowAction::AddFavorite => "Add to Favorites",
            RowAction::RemoveFavorite => "Remove from Favorites",
            RowAction::Remove => "Remove from list",
            RowAction::Clear => "Clear non-favorite items",
            RowAction::Delete => "Delete file",
        }
    }

    /// The menu row's name in `ui.elements` (`recent.menu.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            RowAction::Open => "open",
            RowAction::OpenCopy => "openCopy",
            RowAction::CopyPath => "copyPath",
            RowAction::AddFavorite => "addFavorite",
            RowAction::RemoveFavorite => "removeFavorite",
            RowAction::Remove => "remove",
            RowAction::Clear => "clear",
            RowAction::Delete => "delete",
        }
    }
}

/// A row of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuRow {
    /// An action. [`RowAction::AddFavorite`] stands for the favourite's row, which is Remove from Favorites on a favourite ([`menu_of`]).
    Action(RowAction),
    /// A line between groups.
    Divider,
}

/// The menu of a row, in order, for a drawing that is not a favourite.
pub const MENU: [MenuRow; 10] = [
    MenuRow::Action(RowAction::Open),
    MenuRow::Action(RowAction::OpenCopy),
    MenuRow::Divider,
    MenuRow::Action(RowAction::CopyPath),
    MenuRow::Divider,
    MenuRow::Action(RowAction::AddFavorite),
    MenuRow::Action(RowAction::Remove),
    MenuRow::Action(RowAction::Clear),
    MenuRow::Divider,
    MenuRow::Action(RowAction::Delete),
];

/// The menu of a row whose drawing is a favourite (`favorite`) or not: [`MENU`], with Remove from Favorites in the place of Add to Favorites on a favourite.
pub fn menu_of(favorite: bool) -> [MenuRow; 10] {
    MENU.map(|row| match row {
        MenuRow::Action(RowAction::AddFavorite) if favorite => MenuRow::Action(RowAction::RemoveFavorite),
        other => other,
    })
}

/// A five-pointed star of outer radius `r` at `centre`, filled with `fill` and ringed with `ring` so that it stands out on the icon under it. Drawn as convex pieces (egui
/// fills a path as if it were convex): a pentagon and a triangle on each of its sides.
fn paint_star(painter: &egui::Painter, centre: Pos2, r: f32, fill: egui::Color32, ring: egui::Color32) {
    let inner = r * 0.45;
    let at = |radius: f32, k: usize| {
        let angle = -std::f32::consts::FRAC_PI_2 + (k as f32) * std::f32::consts::PI / 5.0;
        centre + vec2(angle.cos(), angle.sin()) * radius
    };
    painter.circle_filled(centre, r + 1.5, ring);
    let pentagon: Vec<Pos2> = (0..5).map(|n| at(inner, 2 * n + 1)).collect();
    painter.add(egui::Shape::convex_polygon(pentagon, fill, Stroke::NONE));
    for n in 0..5 {
        let points = vec![at(inner, (2 * n + 9) % 10), at(r, 2 * n), at(inner, 2 * n + 1)];
        painter.add(egui::Shape::convex_polygon(points, fill, Stroke::NONE));
    }
}

/// What a menu action did to the list, in words for the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// It was done: "plan.vsdx was added to Favorites."
    Done(String),
    /// It was refused, and nothing changed: "plan.vsdx was not added to Favorites: the list keeps no more than 100 favourites: remove one first."
    Refused(String),
}

impl Said {
    /// The words.
    pub fn words(&self) -> &str {
        match self {
            Said::Done(words) | Said::Refused(words) => words,
        }
    }
}

/// What `action` does to the list in `store` for the drawing at `path`: Add to Favorites, Remove from Favorites, Remove from list, and Clear non-favorite items once its question
/// is answered. **The files are never touched**: only the list changes. The other actions are the window's and leave the list alone (`None`).
pub fn change_list(store: &mut RecentStore, path: &str, action: RowAction) -> Option<Said> {
    let name = shown(&name_text(path), SHOWN_NAME);
    let said = match action {
        RowAction::AddFavorite => match store.set_favorite(path, true) {
            Ok(_) => Said::Done(format!("{name} was added to Favorites.")),
            Err(e) => Said::Refused(format!("{name} was not added to Favorites: {e}.")),
        },
        RowAction::RemoveFavorite => match store.set_favorite(path, false) {
            Ok(_) => Said::Done(format!("{name} was removed from Favorites. It stays on the list of recent drawings while it is recent.")),
            Err(e) => Said::Refused(format!("{name} was not removed from Favorites: {e}.")),
        },
        RowAction::Remove => match store.remove(path) {
            Ok(_) => Said::Done(format!("{name} was removed from the list. The file was not deleted.")),
            Err(e) => Said::Refused(format!("{name} was not removed from the list: {e}.")),
        },
        RowAction::Clear => match store.clear() {
            Ok(0) => Said::Done("There were no recent drawings to clear: every drawing on the list is a favourite.".to_owned()),
            Ok(1) => Said::Done("1 recent drawing was cleared from the list. The file was not deleted, and the favourites stay.".to_owned()),
            Ok(n) => Said::Done(format!("{n} recent drawings were cleared from the list. The files were not deleted, and the favourites stay.")),
            Err(e) => Said::Refused(format!("The list was not cleared: {e}.")),
        },
        RowAction::Open | RowAction::OpenCopy | RowAction::CopyPath | RowAction::Delete => return None,
    };
    Some(said)
}

/// Whether Clear non-favorite items has anything to clear in `store`: a recent row that is not a favourite.
pub fn has_clearable(store: &RecentStore) -> bool {
    store.recent().any(|e| !e.favorite)
}

/// The title-bar search's recent drawings: before anything is typed, the [`SEARCH_ROWS`] newest recent drawings; with words typed,
/// the newest of those whose file names hold every word, in any case. **Only the data**: the title-bar search box is not built yet, and the task that builds it draws these
/// rows under its commands and runs a row as a click on a recent row does. Favourites that dropped off the recent list are not recent drawings, and are
/// not listed.
pub fn search_rows<'a>(store: &'a RecentStore, typed: &str) -> Vec<&'a RecentEntry> {
    let words: Vec<String> = typed.split_whitespace().take(16).map(str::to_lowercase).collect();
    store
        .recent()
        .filter(|e| {
            let name = name_text(&e.path).to_lowercase();
            words.iter().all(|w| name.contains(w.as_str()))
        })
        .take(SEARCH_ROWS)
        .collect()
}

/// What the window keeps of the list's menu and its settings.
#[derive(Default)]
pub(crate) struct RecentMenu {
    /// The number of recent rows, in a window with no settings to keep it in: `None` until it is set.
    count: Option<u32>,
    /// The name of the drawing on view when it is a copy of a file (Open a copy): "Copy of plan.vsdx", until another drawing replaces it.
    copy_of: Option<String>,
    /// The menu Shift+F10 or the Menu key asked for: the row's id, where it opens, and whether it opens in this frame.
    keyboard_menu: Option<(Id, Pos2, bool)>,
    /// The question of Clear non-favorite items is on the screen.
    clearing: bool,
    /// Cancel takes the keyboard in the first frame of the question.
    fresh: bool,
    /// What the last action of a row's menu said, until the next: the page of the list shows it.
    said: Option<Said>,
    /// The File view was open in the last frame: leaving it lets go of what was said there.
    in_file_view: bool,
}

impl RecentMenu {
    /// The drawing on view is a copy of the file called `name`, or (`None`) is no copy.
    pub(crate) fn named_copy(&mut self, name: Option<String>) {
        self.copy_of = name.map(|name| format!("Copy of {name}"));
    }

    /// The drawing on view is a recovery copy of the drawing called `name`, and is named `<name> (Recovered)` until it has a file of its own.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn named_recovered(&mut self, name: &str) {
        self.copy_of = Some(format!("{} (Recovered)", diacraft_engine::shown(name, 48)));
    }

    /// The name of the drawing on view when it is a copy of a file.
    pub(crate) fn copy_name(&self) -> Option<&str> {
        self.copy_of.as_deref()
    }
}

impl DiacraftApp {
    /// **The one place the menu reaches the window's list of recent drawings**: runs `f` on the store, or gives `None` when the window keeps no list. The window side
    /// holds the store; this is wired to it when its hooks land.
    fn with_recent_store<T>(&mut self, f: impl FnOnce(&mut RecentStore) -> T) -> Option<T> {
        if !self.recent().is_on() {
            return None;
        }
        Some(f(self.recent_mut()))
    }

    /// The window's list of recent drawings to read, through the same place: `None` when the window keeps no list.
    fn recent_store(&self) -> Option<&RecentStore> {
        Some(self.recent()).filter(|store| store.is_on())
    }

    /// The hook a row calls once it is drawn (draws the rows): `response` is the row's, which senses clicks and takes the keyboard, `path` the drawing's path as the
    /// list keeps it, and `list` where the row is. A right click opens the row's menu at the pointer; Shift+F10 or the Menu key, while the row has the keyboard, open it under the
    /// row. A row of the menu that cannot run now is quiet, and its tip says why.
    pub(crate) fn recent_row_menu(&mut self, response: &Response, path: &str, list: RowList) {
        let _ = list;
        let ctx = response.ctx.clone();
        // A favourite carries a star (DiaCraft until RQ1 answers): over the corner of the row's page icon, on every list it is in.
        if self.recent_store().and_then(|store| store.list().find(path)).is_some_and(|e| e.favorite) {
            let t = Tokens::get(&ctx);
            let painter = ctx.layer_painter(response.layer_id).with_clip_rect(response.rect);
            paint_star(&painter, pos2(response.rect.left() + 31.0, response.rect.center().y + 7.0), 6.0, t.accent, t.backstage_fill);
        }
        if response.has_focus() && ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10) || i.consume_key(Modifiers::NONE, Key::Menu)) {
            self.recent_menu.keyboard_menu = Some((response.id, response.rect.left_bottom(), true));
            ctx.request_repaint();
        }
        let favorite = self.recent_store().and_then(|store| store.list().find(path)).is_some_and(|e| e.favorite);
        let t = Tokens::get(&ctx);
        let mut chosen: Option<RowAction> = None;
        let popup = self.recent_popup(response);
        popup.show(|ui| {
            ui.set_width(MENU_WIDTH);
            for row in menu_of(favorite) {
                match row {
                    MenuRow::Divider => {
                        ui.separator();
                    }
                    MenuRow::Action(action) => {
                        let verdict = self.row_action_verdict(action);
                        if self.recent_menu_row(ui, &t, action, &verdict) {
                            chosen = Some(action);
                        }
                    }
                }
            }
        });
        if let Some(action) = chosen {
            self.recent_menu.keyboard_menu = None;
            self.run_row_action(&ctx, path, action);
        }
    }

    /// The popup of a row's menu: a right click's, or the one Shift+F10 asked for, under the row.
    fn recent_popup<'a>(&mut self, response: &Response) -> egui::Popup<'a> {
        let popup = egui::Popup::context_menu(response).close_behavior(egui::PopupCloseBehavior::CloseOnClick);
        let Some((widget, at, fresh)) = self.recent_menu.keyboard_menu.filter(|(widget, _, _)| *widget == response.id) else { return popup };
        if fresh {
            self.recent_menu.keyboard_menu = Some((widget, at, false));
            popup.at_position(at).open_memory(Some(egui::SetOpenCommand::Bool(true)))
        } else if egui::Popup::is_id_open(&response.ctx, egui::Popup::default_response_id(response)) {
            popup.at_position(at)
        } else {
            self.recent_menu.keyboard_menu = None;
            popup
        }
    }

    /// A row of the menu, named `recent.menu.<key>` in `ui.elements`: → whether it was chosen.
    fn recent_menu_row(&mut self, ui: &mut Ui, t: &Tokens, action: RowAction, verdict: &Result<(), String>) -> bool {
        let enabled = verdict.is_ok();
        let label = action.label();
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
        crate::widgets::name_button(&resp, enabled, label);
        crate::widgets::paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
        let colour = if enabled { t.text } else { t.text_disabled };
        ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, label, theme::font(size::LABEL), colour);
        self.note(format!("recent.menu.{}", action.key()), rect, enabled);
        if let Err(why) = verdict {
            resp.clone().menu_tip(format!("{label} ({why})"));
        }
        resp.clicked() && enabled
    }

    /// The title-bar search's recent drawings ([`search_rows`]): the paths of at most five recent drawings, newest first, whose names hold every word of
    /// `typed`. **The data only**: the title-bar search box is not built yet, and the task that builds it draws these rows; none when the window keeps no list.
    pub fn recent_search_rows(&self, typed: &str) -> Vec<String> {
        self.recent_store().map_or_else(Vec::new, |store| search_rows(store, typed).into_iter().map(|e| e.path.clone()).collect())
    }

    /// The number of recent drawings the File views show: Options › Advanced › Show this number of Recent Documents. Home shows the first ten at most, or fewer when
    /// this is smaller; the Open view shows this many; 0 shows none, and the list keeps them all.
    pub fn recent_count(&self) -> u32 {
        let count = match self.prefs() {
            Some(profile) => profile.get().interface.recent_count,
            None => self.recent_menu.count.unwrap_or(DEFAULT_RECENT_COUNT),
        };
        count.min(MOST_RECENT_COUNT)
    }

    /// Sets the number of recent drawings the File views show, kept with the person's settings: a number past [`MOST_RECENT_COUNT`] is that. **It changes only what shows**
    /// (observed): the list keeps every entry and writes nothing, and a number set back shows the same rows in the same order.
    pub(crate) fn set_recent_count(&mut self, count: u32) {
        let count = count.min(MOST_RECENT_COUNT);
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.recent_count = count);
            }
            None => self.recent_menu.count = Some(count),
        }
    }

    /// **Open a copy**: opens the file at `path` as a new drawing that has no file, named "Copy of plan.vsdx", after the question about unsaved changes. It is refused, in words, while
    /// the window holds that very file with changes that are not saved (the copy would not be what the person sees). `Err` holds the words of a refusal.
    pub fn open_copy(&mut self, ctx: &Context, path: &Path) -> Result<(), String> {
        let own = self.session.path().is_some_and(|own| crate::system_bin::same_path(own, path));
        if own && self.is_dirty() {
            let words = format!(
                "A copy of {} was not opened: the drawing open in this window is that file, and it has changes that are not saved. Save it or undo them first.",
                crate::file_open::name_of(path)
            );
            return Err(words);
        }
        self.ask_then(ctx, crate::save::Then::OpenCopy(path.to_path_buf()));
        Ok(())
    }

    /// Reads the copy on a thread, as `open_path` reads a file (the question about unsaved changes was asked).
    pub(crate) fn open_copy_now(&mut self, ctx: &Context, path: PathBuf) {
        if let Err(message) = self.start_open(ctx, path, None, crate::file_open::OpenKind::Copy { edit_template: false }) {
            self.set_notice(&message);
        }
    }

    /// What the last action of a row's menu said, until the next.
    pub fn recent_said(&self) -> Option<&Said> {
        self.recent_menu.said.as_ref()
    }

    /// Whether the question of Clear non-favorite items is on the screen.
    pub fn clear_question_open(&self) -> bool {
        self.recent_menu.clearing
    }

    /// Whether `action` can run now on a row, and if not why, for the menu's quiet rows and their tips.
    pub(crate) fn row_action_verdict(&self, action: RowAction) -> Result<(), String> {
        match action {
            RowAction::Open | RowAction::OpenCopy if self.opening_now().is_some() => Err("a file is being opened".to_owned()),
            RowAction::Clear if !self.has_clearable_rows() => Err("every drawing on the list is a favourite".to_owned()),
            RowAction::Delete if !self.has_system_bin() => Err(format!("there is no {} to move the file to", self.bin_name())),
            _ => Ok(()),
        }
    }

    /// Whether Clear non-favorite items has a row to clear.
    fn has_clearable_rows(&self) -> bool {
        self.recent_store().is_some_and(has_clearable)
    }

    /// Runs `action` of a row's menu for the drawing at `path`, as a person's choice: the questions of Clear and Delete file are asked, and Open and Open a copy ask
    /// about unsaved changes first. What it did is said in [`DiacraftApp::recent_said`] and the status bar.
    pub fn run_row_action(&mut self, ctx: &Context, path: &str, action: RowAction) {
        self.recent_menu.said = None;
        self.forget_bin_outcome();
        match action {
            // As a click on the row: the drawing on view only closes the File view, and a file that is gone is told (the `open_recent`).
            RowAction::Open => self.open_recent(ctx, path),
            RowAction::OpenCopy => {
                if let Err(words) = self.open_copy(ctx, Path::new(path)) {
                    self.say_row(Said::Refused(words));
                }
            }
            RowAction::CopyPath => {
                ctx.copy_text(path.to_owned());
                self.say_row(Said::Done(format!("The path of {} is on the clipboard.", shown(&name_text(path), SHOWN_NAME))));
            }
            RowAction::Clear => {
                self.recent_menu.clearing = true;
                self.recent_menu.fresh = true;
            }
            RowAction::Delete => {
                self.ask_to_bin(Path::new(path));
            }
            RowAction::AddFavorite | RowAction::RemoveFavorite | RowAction::Remove => {
                let said = self
                    .with_recent_store(|store| change_list(store, path, action))
                    .flatten()
                    .unwrap_or_else(|| Said::Refused("DiaCraft keeps no list of recent drawings in this window.".to_owned()));
                self.say_row(said);
            }
        }
    }

    /// What the last action of a row's menu, or the last Delete file, said, over the bottom of the File view while it is open, with a button that dismisses it: the status bar,
    /// which says it too, is under the File view. Leaving the File view lets it go (the status bar keeps it for its time); what was said with the File view closed (a program's
    /// call) stays for the program to read.
    pub(crate) fn recent_message(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.backstage.is_none() {
            if std::mem::take(&mut self.recent_menu.in_file_view) {
                self.recent_menu.said = None;
                self.forget_bin_outcome();
            }
            return;
        }
        self.recent_menu.in_file_view = true;
        let words = match (&self.recent_menu.said, self.bin_outcome()) {
            (Some(said), _) => said.words().to_owned(),
            (None, Some(outcome)) => outcome.words().to_owned(),
            (None, None) => return,
        };
        let screen = ctx.content_rect();
        let mut dismissed = false;
        let mut drawn: Vec<(&'static str, egui::Rect)> = Vec::new();
        egui::Area::new(Id::unique("recent_message"))
            .order(Order::Foreground)
            .pivot(Align2::CENTER_BOTTOM)
            .fixed_pos(screen.center_bottom() - vec2(0.0, 16.0))
            .show(ctx, |ui| {
                let shown = Frame::new()
                    .fill(t.ribbon_fill)
                    .stroke(Stroke::new(1.0, t.notice_text))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            ui.scope(|ui| {
                                ui.set_max_width((screen.width() - 120.0).clamp(160.0, 560.0));
                                let label = ui.add(egui::Label::new(egui::RichText::new(&words).font(theme::font(size::TAB)).color(t.text)).wrap());
                                label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
                            });
                            let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                            crate::widgets::name_button(&resp, true, "Dismiss message");
                            crate::widgets::paint_button_bg(ui, rect, &resp, true, false, &t, 4);
                            let c = rect.center();
                            let ink = Stroke::new(1.4, t.text);
                            ui.painter().line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], ink);
                            ui.painter().line_segment([c + vec2(-4.0, 4.0), c + vec2(4.0, -4.0)], ink);
                            drawn.push(("recent.message.dismiss", rect));
                            dismissed = resp.menu_tip("Dismiss").clicked();
                        });
                    });
                drawn.push(("recent.message", shown.response.rect));
            });
        for (name, rect) in drawn {
            self.note(name, rect, true);
        }
        if dismissed {
            self.recent_menu.said = None;
            self.forget_bin_outcome();
        }
    }

    /// Says what a row's action did: on the page of the list, and in the status bar.
    fn say_row(&mut self, said: Said) {
        self.set_notice(said.words());
        self.recent_menu.said = Some(said);
    }

    /// A file went to the bin: its row goes from Recent and from Favorites.
    pub(crate) fn forget_binned(&mut self, path: &Path) {
        let Some(text) = path.to_str() else { return };
        if let Some(Err(e)) = self.with_recent_store(|store| store.remove(text)) {
            self.set_notice(&format!("The file is gone, and its row could not be taken off the list: {e}."));
        }
    }

    /// The question of Clear non-favorite items (the words are DiaCraft's until RQ5 answers): "Clear the recent drawings that are not favourites?", with **Clear** and
    /// **Cancel**. Cancel has the keyboard when it appears, and Escape is Cancel. Clear empties the recent rows and keeps the favourites; it cannot be undone.
    pub(crate) fn clear_question(&mut self, ctx: &Context, t: Tokens) {
        if !self.recent_menu.clearing {
            return;
        }
        let screen = ctx.content_rect();
        let fresh = std::mem::take(&mut self.recent_menu.fresh);
        let (mut cleared, mut cancelled) = (false, false);
        let mut drawn: Vec<(&'static str, egui::Rect)> = Vec::new();
        const HEADING: &str = "Clear the recent drawings that are not favourites?";
        const DETAIL: &str = "The files are not deleted, and your favourites stay. This cannot be undone.";
        let modal = egui::Modal::new(Id::unique("card_clear_recent")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_max_width((screen.width() - 80.0).clamp(220.0, 420.0));
            let label = ui.add(egui::Label::new(egui::RichText::new(HEADING).font(theme::font(size::TAB + 1.0)).color(t.text)).wrap());
            label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, HEADING));
            ui.add(egui::Label::new(egui::RichText::new(DETAIL).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                crate::widgets::dialog_help(ui, "card_clear_recent", None);
                let clear = ui.add(egui::Button::new(egui::RichText::new("Clear").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                cleared = clear.clicked();
                drawn.push(("recent.clear.clear", clear.rect));
                let cancel = ui.add(egui::Button::new(egui::RichText::new("Cancel").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                if fresh {
                    cancel.request_focus();
                }
                cancelled = cancel.clicked();
                drawn.push(("recent.clear.cancel", cancel.rect));
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect) in drawn {
            self.note(name, rect, true);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancelled = true;
        }
        if cancelled {
            self.recent_menu.clearing = false;
        } else if cleared {
            self.recent_menu.clearing = false;
            let said = self
                .with_recent_store(|store| change_list(store, "", RowAction::Clear))
                .flatten()
                .unwrap_or_else(|| Said::Refused("DiaCraft keeps no list of recent drawings in this window.".to_owned()));
            self.say_row(said);
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use diacraft_engine::prefs::recent::MAX_RECENT;

    use super::*;

    /// A store in memory. Drawings added in one second are listed with the one added last first, as later ones are.
    fn store() -> RecentStore {
        RecentStore::in_memory()
    }

    fn root(name: &str) -> String {
        if cfg!(windows) { format!("C:\\d\\{name}") } else { format!("/d/{name}") }
    }

    fn with(names: &[&str]) -> RecentStore {
        let mut s = store();
        for name in names {
            s.add(Path::new(&root(name))).unwrap();
        }
        s
    }

    fn recent_names(s: &RecentStore) -> Vec<String> {
        s.recent().map(|e| name_text(&e.path)).collect()
    }

    fn favorite_names(s: &RecentStore) -> Vec<String> {
        s.favorites().map(|e| name_text(&e.path)).collect()
    }

    #[test]
    fn the_cap_is_the_stores() {
        assert_eq!(usize::try_from(MOST_RECENT_COUNT).unwrap(), MAX_RECENT);
    }

    /// The rows in the owner's order, with the dividers, and Remove from Favorites in the place of Add on a favourite.
    #[test]
    fn the_menu_has_the_rulings_rows_in_order() {
        let labels = |favorite| {
            menu_of(favorite)
                .iter()
                .map(|row| match row {
                    MenuRow::Action(a) => a.label(),
                    MenuRow::Divider => "-",
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            labels(false),
            [
                "Open",
                "Open a copy",
                "-",
                "Copy path to clipboard",
                "-",
                "Add to Favorites",
                "Remove from list",
                "Clear non-favorite items",
                "-",
                "Delete file"
            ]
        );
        let on = labels(true);
        assert_eq!(on[5], "Remove from Favorites");
        assert!(!on.contains(&"Add to Favorites") && !on.iter().any(|l| l.contains("Share")));
    }

    /// Add to Favorites puts the drawing under Favorites and keeps it under Recent; Remove from list takes it off both.
    #[test]
    fn a_favourite_stays_recent_and_remove_from_list_takes_it_off_both() {
        let mut s = with(&["a.vsdx", "b.vsdx"]);
        let a = root("a.vsdx");
        let said = change_list(&mut s, &a, RowAction::AddFavorite).unwrap();
        assert_eq!(said, Said::Done("a.vsdx was added to Favorites.".to_owned()));
        assert_eq!(favorite_names(&s), ["a.vsdx"]);
        assert!(recent_names(&s).contains(&"a.vsdx".to_owned()));
        assert!(s.list().find(&a).unwrap().favorite, "the menu then offers Remove from Favorites");
        let said = change_list(&mut s, &a, RowAction::Remove).unwrap();
        assert!(matches!(said, Said::Done(ref w) if w.starts_with("a.vsdx was removed from the list.")), "{said:?}");
        assert!(favorite_names(&s).is_empty());
        assert_eq!(recent_names(&s), ["b.vsdx"]);
        let back = change_list(&mut s, &root("b.vsdx"), RowAction::AddFavorite).unwrap();
        assert!(matches!(back, Said::Done(_)));
        change_list(&mut s, &root("b.vsdx"), RowAction::RemoveFavorite).unwrap();
        assert!(favorite_names(&s).is_empty() && recent_names(&s) == ["b.vsdx"], "Remove from Favorites leaves it recent");
    }

    /// Clear keeps the favourite under Recent and Favorites, and takes the others.
    #[test]
    fn clear_takes_every_row_that_is_not_a_favourite() {
        let mut s = with(&["a.vsdx", "b.vsdx", "c.vsdx"]);
        change_list(&mut s, &root("b.vsdx"), RowAction::AddFavorite).unwrap();
        assert!(has_clearable(&s));
        let said = change_list(&mut s, "", RowAction::Clear).unwrap();
        assert_eq!(said.words(), "2 recent drawings were cleared from the list. The files were not deleted, and the favourites stay.");
        assert_eq!(recent_names(&s), ["b.vsdx"]);
        assert_eq!(favorite_names(&s), ["b.vsdx"]);
        assert!(!has_clearable(&s));
        assert_eq!(
            change_list(&mut s, "", RowAction::Clear).unwrap().words(),
            "There were no recent drawings to clear: every drawing on the list is a favourite."
        );
    }

    /// The 101st favourite is refused in words and adds nothing.
    #[test]
    fn the_hundred_and_first_favourite_is_refused() {
        let mut s = store();
        for n in 0..100 {
            let path = root(&format!("f{n}.vsdx"));
            assert!(matches!(change_list(&mut s, &path, RowAction::AddFavorite), Some(Said::Done(_))), "{n}");
        }
        let said = change_list(&mut s, &root("one-more.vsdx"), RowAction::AddFavorite).unwrap();
        assert!(matches!(said, Said::Refused(ref w) if w.starts_with("one-more.vsdx was not added to Favorites: ") && w.contains("100")), "{said:?}");
        assert_eq!(s.favorites().count(), 100);
    }

    /// A store that keeps no list refuses in words, and the actions that are the window's leave the list alone.
    #[test]
    fn a_store_with_no_list_refuses_and_window_actions_leave_the_list() {
        let mut off = RecentStore::off();
        assert!(matches!(change_list(&mut off, &root("a.vsdx"), RowAction::AddFavorite), Some(Said::Refused(_))));
        let mut s = with(&["a.vsdx"]);
        for action in [RowAction::Open, RowAction::OpenCopy, RowAction::CopyPath, RowAction::Delete] {
            assert_eq!(change_list(&mut s, &root("a.vsdx"), action), None, "{action:?}");
        }
        assert_eq!(recent_names(&s), ["a.vsdx"]);
    }

    /// Five at most, newest first, and with words typed only the names that hold every word, in any case.
    #[test]
    fn the_search_lists_five_recent_drawings_whose_names_hold_every_word() {
        let mut s = with(&["Plan one.vsdx", "plan two.odg", "notes.diacraft", "Office PLAN.vsdx", "budget.vsdx", "site plan.vsdx", "plan b.vsdx"]);
        let names = |typed: &str, s: &RecentStore| search_rows(s, typed).iter().map(|e| name_text(&e.path)).collect::<Vec<_>>();
        assert_eq!(names("", &s), ["plan b.vsdx", "site plan.vsdx", "budget.vsdx", "Office PLAN.vsdx", "notes.diacraft"]);
        assert_eq!(names("  plan  ", &s), ["plan b.vsdx", "site plan.vsdx", "Office PLAN.vsdx", "plan two.odg", "Plan one.vsdx"]);
        assert_eq!(names("PLAN vsdx", &s), ["plan b.vsdx", "site plan.vsdx", "Office PLAN.vsdx", "Plan one.vsdx"]);
        assert_eq!(names("plan site", &s), ["site plan.vsdx"]);
        assert!(names("nothing", &s).is_empty());
        // Removed from the list, a drawing is no recent drawing.
        change_list(&mut s, &root("plan b.vsdx"), RowAction::Remove).unwrap();
        assert_eq!(names("plan b", &s), Vec::<String>::new());
    }
}
