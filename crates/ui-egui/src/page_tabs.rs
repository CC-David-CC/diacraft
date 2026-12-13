//! The row of page tabs along the bottom of the drawing area: one tab per page, then the All menu, then the button that adds a
//! page.
//!
//! A tab shows the page's name as the document holds it and switches the drawing area to the page (`page.select`). The add
//! button adds a page like the page on view and shows it. The All menu lists every page, which is how a page is reached when there are more tabs than the row
//! holds. **The tabs of background pages come after those of the pages that are not backgrounds** (`tab_order`), set apart by a gap and a line, and are not dragged.
//! The menu a right click opens has the six rows of and **Copy Page as Picture** after Duplicate (ours), each wired to the command that
//! does it; a row that cannot run now is quiet and says why in its tooltip. The Insert tab's Pages group (`run_pages_control`) works on the page in view.

use std::time::Duration;

use diacraft_engine::stencil::Units;
use diacraft_engine::{shown, undo_label};
use egui::text::CCursorRange;
use egui::{Align2, CornerRadius, Frame, Id, Key, Rect, Sense, Stroke, TextEdit, Ui, UiBuilder, pos2, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::icons::{self, Base, Icon};
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, paint_button_bg, text_width, tip};

/// The height of the row, in points.
pub const ROW_H: f32 = 28.0;

/// The most characters of a page's name a tab shows.
const NAME_CHARS: usize = 40;

/// A page tab being dragged to another place (`page.move`), the name being typed in a tab (`page.rename`), and the tab that shapes being moved are over, with when they came to it
/// (they go to that page when let go: `shape.transfer_page`; it is drawn in the drawing area after a rest of `TRANSFER_DWELL`).
#[derive(Default)]
pub struct TabsState {
    drag: Option<TabDrag>,
    rename: Option<Rename>,
    transfer: Option<(u32, Duration)>,
}

/// How long shapes being moved rest over a tab before the drawing area shows that page.
const TRANSFER_DWELL: Duration = Duration::from_millis(400);

impl TabsState {
    /// Notes the tab that shapes being moved are over now (`over`, none when they are over none), when they came to it, and asks for a frame when the rest of `TRANSFER_DWELL` ends.
    fn rest_on(&mut self, ctx: &egui::Context, over: Option<u32>, now: Duration) {
        self.transfer = rested(self.transfer, over, now);
        if let Some(left) = self.transfer.and_then(|(_, since)| dwell_left(since, now)) {
            ctx.request_repaint_after(left);
        }
    }

    /// The page whose tab shapes being moved are over: where they go when let go.
    pub(crate) fn transfer_target(&self) -> Option<u32> {
        self.transfer.map(|(page, _)| page)
    }

    /// The page whose tab shapes being moved have rested on for `TRANSFER_DWELL` at `now`: the drawing area shows it.
    pub(crate) fn transfer_preview(&self, now: Duration) -> Option<u32> {
        self.transfer.filter(|(_, since)| dwell_left(*since, now).is_none()).map(|(page, _)| page)
    }
}

/// The tab shapes being moved rest on at `now`, and since when: `over` (none when they are over no tab), since `now` unless it is the tab of `prior`, whose start it keeps.
fn rested(prior: Option<(u32, Duration)>, over: Option<u32>, now: Duration) -> Option<(u32, Duration)> {
    over.map(|target| match prior {
        Some((page, since)) if page == target => (page, since),
        _ => (target, now),
    })
}

/// What is left at `now` of a rest begun at `since` before the page shows: none once `TRANSFER_DWELL` has passed, so that no frame is asked for after it.
fn dwell_left(since: Duration, now: Duration) -> Option<Duration> {
    TRANSFER_DWELL.checked_sub(now.saturating_sub(since)).filter(|left| !left.is_zero())
}

/// A foreground tab on its way to another place among the foreground tabs: the place it had and the place it would take if let go now.
struct TabDrag {
    id: u32,
    from: usize,
    to: usize,
}

/// A name being typed in a tab. **The first frame selects all of it**, so that what is typed replaces the name.
struct Rename {
    id: u32,
    original: String,
    text: String,
    fresh: bool,
}

/// The id of the box a name is typed in.
fn rename_field() -> Id {
    Id::unique("page_tab_rename")
}

/// The most characters a page's name takes in the box of a tab: a page name has at most 31 characters (the engine refuses a longer one).
const NAME_BOX_CHARS: usize = diacraft_engine::doc::MAX_PAGE_NAME_CHARS;

/// The width of the menu a right click on a tab opens, in points.
const MENU_WIDTH: f32 = 190.0;

/// The width of the All menu button and of the add button, in points.
const ALL_W: f32 = 48.0;
const ADD_W: f32 = 26.0;

/// The widest a tab is, in points.
const TAB_MAX_W: f32 = 180.0;

/// The room between two tabs, and the extra room between the last tab of a page that is not a background and the first of a background page.
const TAB_GAP: f32 = 2.0;
const GROUP_GAP: f32 = 8.0;

/// The width of the strip of tabs of these widths: each tab and the gap after it, and the extra gap that sets the backgrounds apart when there are both kinds.
fn strip_width(widths: &[f32], foreground: usize) -> f32 {
    let set_apart = foreground > 0 && foreground < widths.len();
    widths.iter().sum::<f32>() + TAB_GAP * widths.len() as f32 + if set_apart { GROUP_GAP } else { 0.0 }
}

/// The pages in the order of the tabs: the foreground pages in the order of the file, then the background pages in theirs. Foreground
/// tabs stay left of background tabs. This is the order the pages are numbered
/// in everywhere, so the window asks the model's one function for it (`Document::numbered_pages`), as `document.inspect`
/// and `diacraft-cli export --page N` do.
pub(crate) fn tab_order(doc: &diacraft_engine::doc::Document) -> Vec<(u32, &str)> {
    doc.numbered_pages().map(|p| (p.id, &*p.name)).collect()
}

impl DiacraftApp {
    pub(crate) fn page_tabs(&mut self, ui: &mut Ui, t: Tokens) {
        let frame = Frame::new().fill(t.top_bar_fill);
        let panel = egui::Panel::bottom("page_tabs").exact_size(ROW_H).show_separator_line(false).frame(frame).show(ui, |ui| {
            let row = ui.max_rect();
            let Some(current) = self.current_page() else { return };
            let pages: Vec<(u32, String)> = self
                .session()
                .document()
                .map(|d| tab_order(d).into_iter().map(|(id, name)| (id, shown(name, NAME_CHARS))).collect())
                .unwrap_or_default();
            // A page that was taken out (Undo, the control channel) while its tab was being dragged or its name typed leaves nothing to finish.
            if self.ui.tabs.rename.as_ref().is_some_and(|r| !pages.iter().any(|(id, _)| *id == r.id)) {
                self.ui.tabs.rename = None;
            }
            if self.ui.tabs.drag.as_ref().is_some_and(|d| !pages.iter().any(|(id, _)| *id == d.id)) {
                self.ui.tabs.drag = None;
            }
            // The tabs of the pages that are not backgrounds come first (`tab_order`), and only they are moved by a drag.
            let foreground = self.session().document().map_or(0, |d| d.pages.iter().filter(|p| !p.background).count());
            // The tabs, then All, then the add button, each right after the one before while the tabs fit; when they do not,
            // the tabs scroll and All and the add button stay at the right end.
            let font = theme::font(size::BAR);
            let widths: Vec<f32> = pages.iter().map(|(_, n)| (text_width(ui, n, &font) + 26.0).min(TAB_MAX_W)).collect();
            let total = strip_width(&widths, foreground);
            let room = (row.width() - 16.0 - ALL_W - ADD_W - 10.0).max(0.0);
            let tabs = Rect::from_min_size(pos2(row.left() + 8.0, row.top()), vec2(total.min(room), row.height()));
            let all = Rect::from_min_size(pos2(tabs.right() + 6.0, row.top() + 2.0), vec2(ALL_W, ROW_H - 4.0));
            let add = Rect::from_min_size(pos2(all.right() + 4.0, row.top() + 2.0), vec2(ADD_W, ROW_H - 4.0));
            self.all_pages_menu(ui, &t, all, &pages, current);
            self.add_page_button(ui, &t, add);
            let mut child = ui.new_child(UiBuilder::new().max_rect(tabs));
            child.set_clip_rect(tabs);
            self.tab_strip(&mut child, &t, tabs, (&pages, &widths, foreground), current);
        });
        let rect = panel.response.rect;
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.separator));
    }

    fn tab_strip(&mut self, ui: &mut Ui, t: &Tokens, area: Rect, tabs: (&[(u32, String)], &[f32], usize), current: u32) {
        let (pages, widths, foreground) = tabs;
        let font = theme::font(size::BAR);
        let mut moved: Option<(u32, usize)> = None;
        let pointer = ui.input(|input| input.pointer.latest_pos());
        let now = self.clock.now();
        let carrying = self.is_moving_shapes(pointer);
        let mut transfer = None;
        egui::ScrollArea::horizontal()
            .id_salt("page_tab_scroll")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let total = strip_width(widths, foreground);
                let (strip, _) = ui.allocate_exact_size(vec2(total.max(area.width()), area.height()), Sense::hover());
                let mut x = strip.left();
                let layout: Vec<Rect> = widths
                    .iter()
                    .enumerate()
                    .map(|(index, w)| {
                        let r = Rect::from_min_size(pos2(x, strip.top() + 3.0), vec2(*w, strip.height() - 3.0));
                        x += w + TAB_GAP;
                        // The tabs of background pages are set apart from the others by a gap and a line.
                        if index + 1 == foreground && foreground < widths.len() {
                            x += GROUP_GAP;
                        }
                        r
                    })
                    .collect();
                if foreground > 0
                    && let (Some(last), Some(first)) = (layout.get(foreground - 1), layout.get(foreground))
                {
                    let at = (last.right() + first.left()) / 2.0;
                    ui.painter().vline(at, (last.top() + 4.0)..=(last.bottom() - 3.0), Stroke::new(1.0, t.separator));
                }
                for (index, ((id, name), r)) in pages.iter().zip(layout.iter().copied()).enumerate() {
                    let active = *id == current;
                    if self.ui.tabs.rename.as_ref().is_some_and(|rename| rename.id == *id) {
                        self.rename_box(ui, t, r);
                        continue;
                    }
                    // A tab of a page that is not a background can be dragged to another place among them (`page.move`); a background's cannot.
                    let movable = index < foreground;
                    let sense = if movable { Sense::click_and_drag() } else { Sense::click() };
                    let resp = ui.interact(r, ui.scope_id().with(("page_tab", *id)), sense);
                    widgets::name_button(&resp, true, name);
                    self.note(format!("page-tab.{id}"), r, true);
                    let lifted = self.ui.tabs.drag.as_ref().is_some_and(|d| d.id == *id);
                    paint_tab(ui, t, r, name, active, lifted, &resp, &font);
                    transfer = transfer_over(ui, t, r, *id, carrying && !active, pointer).or(transfer);
                    // Brought into view once, when the page changes: a scroll asked for every frame can ask for what a narrow
                    // row can never give and keep the window repainting.
                    if active && self.ui.tab_scrolled_to != Some(*id) {
                        self.ui.tab_scrolled_to = Some(*id);
                        ui.scroll_to_rect(r, None);
                    }
                    if movable && resp.dragged() {
                        let pointer = ui.input(|i| i.pointer.latest_pos()).map_or(r.center().x, |p| p.x);
                        let to = drop_place(&layout, foreground, index, pointer);
                        self.ui.tabs.drag = Some(TabDrag { id: *id, from: index, to });
                    }
                    if movable
                        && resp.drag_stopped()
                        && let Some(drag) = self.ui.tabs.drag.take().filter(|d| d.id == *id && d.to != d.from)
                    {
                        moved = Some((drag.id, drag.to));
                    }
                    if resp.secondary_clicked() && !active {
                        self.select_page_by_tab(*id);
                    }
                    let tip = resp.clone().screen_tip(if movable { name.to_owned() } else { format!("{name} (background page)") });
                    if tip.clicked() {
                        self.select_page_by_tab(*id);
                    }
                    self.page_tab_menu(&tip, *id);
                }
                if let Some(drag) = &self.ui.tabs.drag {
                    paint_drop_marker(ui, t, &layout, foreground, drag);
                }
            });
        self.ui.tabs.rest_on(ui.ctx(), transfer, now);
        if let Some((id, to)) = moved {
            self.move_page_tab(id, to);
        }
    }

    fn select_page_by_tab(&mut self, id: u32) {
        if let Err(e) = self.execute("page.select", &json!({ "id": id })) {
            self.set_notice(&e.to_string());
        }
    }

    /// A tab was dragged to the place `to` among the pages that are not backgrounds (`page.move`).
    fn move_page_tab(&mut self, id: u32, to: usize) {
        if let Err(e) = self.execute("page.move", &json!({ "id": id, "to": to })) {
            self.set_notice(&e.to_string());
        }
    }

    /// The menu a right click on a tab opens: Insert, Delete, Rename, Duplicate, **Copy Page as Picture** (ours: the
    /// page of the tab, a background page and an empty page too, as pictures alone on the system clipboard), Page Setup..., a divider, Reorder Pages.... Every row is wired to what
    /// does it; a row that cannot run now is quiet, and its tooltip says why.
    fn page_tab_menu(&mut self, tab: &egui::Response, id: u32) {
        let t = Tokens::get(&tab.ctx);
        let mut chosen: Option<&'static str> = None;
        egui::Popup::context_menu(tab).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            // As wide as its rows and no wider: a popup's room is the screen's, and a row that took it all would make the menu as wide.
            ui.set_width(MENU_WIDTH);
            let rows = [
                ("Insert", self.command_enabled("page.add")),
                ("Delete", self.delete_page_verdict(id)),
                ("Rename", self.command_enabled("page.rename")),
                ("Duplicate", self.command_enabled("page.duplicate")),
                ("Copy Page as Picture", self.command_enabled("window.copyPagePicture")),
                ("Page Setup...", self.command_enabled("window.pageSetup")),
            ];
            for (label, verdict) in &rows {
                if self.tab_menu_row(ui, &t, label, verdict) {
                    chosen = Some(*label);
                }
            }
            ui.separator();
            let reorder = self.command_enabled("window.reorderPages");
            if self.tab_menu_row(ui, &t, "Reorder Pages...", &reorder) {
                chosen = Some("Reorder Pages...");
            }
        });
        let Some(action) = chosen else { return };
        let result = match action {
            "Insert" => self.insert_page_like(id),
            "Delete" => self.execute("page.delete", &json!({ "id": id })).map(|answer| {
                self.ui.views.remove(&id);
                self.say_unassigned(&answer);
            }),
            "Rename" => {
                let name = self.session().document().and_then(|d| d.page(id)).map(|p| p.name.to_string()).unwrap_or_default();
                self.ui.tabs.rename = Some(Rename { id, original: name.clone(), text: name, fresh: true });
                Ok(())
            }
            "Duplicate" => self.execute("page.duplicate", &json!({ "id": id })).map(|_| ()),
            "Copy Page as Picture" => self.execute("window.copyPagePicture", &json!({ "page": id })).map(|_| ()),
            "Page Setup..." => self.open_page_setup(crate::page_setup::DialogTab::PageSize, Some(id)),
            _ => {
                self.open_reorder_pages();
                Ok(())
            }
        };
        if let Err(e) = result {
            self.set_notice(&e.to_string());
        }
    }

    /// Whether the tab menu's Delete can run on page `id`: the engine's command, and a drawing keeps one page that is not a background (`page.delete` says so at its run, and the
    /// row says so before it).
    fn delete_page_verdict(&self, id: u32) -> std::result::Result<(), String> {
        self.command_enabled("page.delete")?;
        let Some(doc) = self.session().document() else { return Err("no document open".to_owned()) };
        let last = doc.page(id).is_some_and(|p| !p.background) && doc.pages.iter().filter(|p| !p.background).count() < 2;
        if last { Err("a drawing keeps one page that is not a background".to_owned()) } else { Ok(()) }
    }

    /// The status bar says when pages let go of a background page that was deleted (`page.delete`, `page.type`: the answer's `unassigned`).
    pub(crate) fn say_unassigned(&mut self, answer: &serde_json::Value) {
        let Some(n) = answer.get("unassigned").and_then(serde_json::Value::as_u64).filter(|n| *n > 0) else { return };
        let words = if n == 1 {
            "1 page had it as its background and has none now.".to_owned()
        } else {
            format!("{n} pages had it as their background and have none now.")
        };
        self.set_notice(&format!("{words} Undo puts it back."));
    }

    /// The Insert tab's Pages group: **New Page**'s own part and its **Blank Page** add a page like the page on view and show it, as Shift+F11 does
    /// ([`Self::add_page_like_and_show`]); **Duplicate This Page** copies the page on view and shows the copy (`app.rs` shows a copy). **Background Page...** is not here: it opens Page
    /// Setup on a new background page's draft (`window.pageSetup` with `new`, `page_setup.rs`), whose OK adds the page like the page on view and shows it.
    pub(crate) fn run_pages_control(&mut self, ctx: &egui::Context, control: &str) {
        let Some(page) = self.current_page() else { return };
        let result = match control {
            "InsertPage" => self.insert_page_copying_lanes(page),
            "DuplicateThisPage" => self.execute("page.duplicate", &json!({ "id": page })).map(|_| ()),
            _ => self.add_page_like_and_show(page).map(|_| ()),
        };
        if let Err(e) = result {
            self.set_notice(&e.to_string());
        }
        ctx.request_repaint();
    }

    /// Adds a page after the others with the setup of page `like` (`page.add {like}`) and shows it → the new page's id. `page.select` is no undo step, so the page's own step is
    /// the one Undo takes ("New Page"). Shift+F11, Insert's New Page and Blank Page and the page tabs' plus all add their page this way; a page tab's Insert puts its page
    /// after its tab ([`Self::insert_page_like`]).
    pub(crate) fn add_page_like_and_show(&mut self, like: u32) -> diacraft_engine::Result<u32> {
        let made = self.execute("page.add", &json!({ "like": like }))?;
        let new = made.get("id").and_then(serde_json::Value::as_u64).and_then(|n| u32::try_from(n).ok());
        let Some(new) = new else {
            return Err(diacraft_engine::EngineError::Internal { cmd: "page.add".to_owned(), msg: "the page just added is missing".to_owned() });
        };
        self.execute("page.select", &json!({ "id": new }))?;
        Ok(new)
    }

    /// The Cross-Functional Flowchart tab's Page: a page like the one on view but the printer paper's size, as
    /// the paper is held, holding a structure with as many lanes as the page on view's structure, in its orientation, **each lane with its title and thickness, the lanes as
    /// long, the structure's style and its margin** (R260, "Insert > Page, what it copies" and "A new lane's margin, and the margin Insert > Page gives", observed census), and
    /// none of its shapes, all in one undo step, "New Page", which is then on view. A page on view with no structure gets an empty page.
    fn insert_page_copying_lanes(&mut self, page: u32) -> diacraft_engine::Result<()> {
        let ids: Vec<u32> = self.selection().to_vec();
        // A page whose structures cannot be read gets the page alone, as it did before (the tab's Page still adds a page).
        let copy = self.session.execute("swimlane.info", &json!({ "ids": ids, "page": page })).ok().and_then(|answer| structure_to_copy(&answer));
        // `Document::add_page` gives the new page one more than the highest id in use, so `swimlane.create` can name it in the same batch (`crates/doc/src/document.rs`).
        let new_page = self.session().document().and_then(|doc| doc.pages.iter().map(|p| p.id).max()).and_then(|highest| highest.checked_add(1));
        let metric = self.session().document().is_some_and(|doc| Units::of_page(doc, page) == Units::Metric);
        let on_view = self
            .session
            .execute("page.setup", &json!({ "page": page }))
            .ok()
            .and_then(|setup| new_page_on_view(&setup, copy.as_ref().map(|c| c.margin), metric));
        let steps = new_page_steps(page, new_page, copy, on_view);
        self.execute("command.batch", &json!({ "commands": steps, "label": "New Page" })).and_then(|made| {
            let new = made["results"][0]["id"].clone();
            self.execute("page.select", &json!({ "id": new })).map(|_| ())
        })
    }

    /// One row of the tab menu. A row that cannot run is quiet and its tooltip says why. → whether it was pressed.
    fn tab_menu_row(&mut self, ui: &mut Ui, t: &Tokens, label: &str, verdict: &std::result::Result<(), String>) -> bool {
        let enabled = verdict.is_ok();
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, label);
        paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
        ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, label, theme::font(size::LABEL), label_colour(t, enabled));
        self.note(format!("page-menu.{label}"), rect, enabled);
        if let Err(why) = verdict {
            resp.clone().menu_tip(format!("{label} ({why})"));
        }
        resp.clicked() && enabled
    }

    /// Insert: a page that has the setup and the background page of page `id`, **put right after that tab's page** (census: `page.add {like, after}`; a
    /// background page's tab has no place among the pages that are not backgrounds, so its Insert puts the page after the last of them, as the plus does), in one undo step, "Insert Page"
    /// Which is shown, and the Page Setup dialog on its Page Properties. **Ours**: the reference app opens the dialog first and makes the page when it is closed, which needs
    /// a page that does not exist yet; here the page is made first (Undo takes it away).
    fn insert_page_like(&mut self, id: u32) -> diacraft_engine::Result<()> {
        let foreground = self.session().document().and_then(|doc| doc.page(id)).is_some_and(|page| !page.background);
        let params = if foreground { json!({ "like": id, "after": id }) } else { json!({ "like": id }) };
        let made =
            self.execute("command.batch", &json!({ "commands": [{ "command": "page.add", "params": params }], "label": undo_label::INSERT_PAGE }))?;
        let new = made["results"][0]["id"].as_u64().and_then(|n| u32::try_from(n).ok());
        let Some(new) = new else {
            return Err(diacraft_engine::EngineError::Internal { cmd: "page.add".to_owned(), msg: "the page just added is missing".to_owned() });
        };
        self.execute("page.select", &json!({ "id": new }))?;
        self.open_page_setup(crate::page_setup::DialogTab::PageProperties, Some(new))?;
        Ok(())
    }

    /// The box a page's name is typed in, over its tab. Enter or a click away keeps the name (`page.rename`), Escape leaves it as it was.
    fn rename_box(&mut self, ui: &mut Ui, t: &Tokens, r: Rect) {
        let field = rename_field();
        let ctx = ui.ctx().clone();
        let Some(rename) = self.ui.tabs.rename.as_mut() else { return };
        if ctx.memory(|m| m.focused()) != Some(field) {
            ctx.memory_mut(|m| m.request_focus(field));
        }
        if rename.fresh {
            let mut state = egui::text_edit::TextEditState::load(&ctx, field).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::select_all_str(&rename.text)));
            state.store(&ctx, field);
            rename.fresh = false;
        }
        let area = r.shrink2(vec2(2.0, 3.0));
        let out = ui.put(
            area,
            TextEdit::singleline(&mut rename.text)
                .id(field)
                .font(theme::font(size::BAR))
                .text_color(t.text)
                .char_limit(NAME_BOX_CHARS)
                .desired_width(area.width()),
        );
        out.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Page name"));
        // Escape is the box's. Without this egui takes the focus from the box as the frame begins, and the drawing, whose keys run before the panes are
        // drawn, takes the Escape to clear the selection.
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(field, egui::EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: true })
        });
        let (escape, enter) = ui.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter)));
        let finished = out.lost_focus() || enter || escape;
        let (id, original, typed) = (rename.id, rename.original.clone(), rename.text.trim().to_owned());
        self.note("page-tab.rename", area, true);
        if !finished {
            return;
        }
        self.ui.tabs.rename = None;
        if escape || typed.is_empty() || typed == original {
            return;
        }
        if let Err(e) = self.execute("page.rename", &json!({ "id": id, "name": typed })) {
            self.set_notice(&e.to_string());
        }
    }

    fn add_page_button(&mut self, ui: &mut Ui, t: &Tokens, r: Rect) {
        let enabled = self.command_enabled("page.add").is_ok();
        let resp = ui.interact(r, ui.scope_id().with("add_page"), if enabled { Sense::click() } else { Sense::hover() });
        let label = "Insert Page (Shift+F11)";
        widgets::name_button(&resp, enabled, label);
        paint_button_bg(ui, r, &resp, enabled, false, t, 4);
        icons::paint(ui.painter(), r.shrink(5.0), Icon::of(Base::Page).with(icons::Badge::Plus), t, enabled);
        self.note("page-tabs.add", r, enabled);
        // The new page copies the setup of the page on view and is shown, as the other routes that add a page show theirs.
        if resp.screen_tip(tip(label, enabled)).clicked() {
            let result = match self.current_page() {
                Some(page) => self.add_page_like_and_show(page).map(|_| ()),
                None => self.execute("page.add", &json!({})).map(|_| ()),
            };
            if let Err(e) = result {
                self.set_notice(&e.to_string());
            }
        }
    }

    fn all_pages_menu(&mut self, ui: &mut Ui, t: &Tokens, r: Rect, pages: &[(u32, String)], current: u32) {
        let resp = ui.interact(r, ui.scope_id().with("all_pages"), Sense::click());
        widgets::name_button(&resp, true, "All");
        paint_button_bg(ui, r, &resp, true, false, t, 4);
        let colour = label_colour(t, true);
        ui.painter().text(pos2(r.left() + 9.0, r.center().y), Align2::LEFT_CENTER, "All", theme::font(size::BAR), colour);
        icons::chevron(ui.painter(), pos2(r.right() - 10.0, r.center().y), 2.5, colour);
        self.note("page-tabs.all", r, true);
        let mut chosen = None;
        egui::Popup::menu(&resp.screen_tip("All pages")).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            // A drawing can have more pages than the window has room for: the list scrolls, and the arrow keys follow. Its width is its longest name's, and no less than 160 points.
            let font = egui::TextStyle::Button.resolve(ui.style());
            let widest = pages.iter().map(|(_, name)| text_width(ui, name, &font)).fold(0.0_f32, f32::max);
            let width = (widest + ui.spacing().button_padding.x * 2.0 + 8.0).max(160.0);
            widgets::menu_scroll::tall_menu(ui, t, width, |ui| {
                for (id, name) in pages {
                    let row = ui.selectable_label(*id == current, name);
                    self.note(format!("all-pages.{id}"), row.rect, true);
                    if row.clicked() {
                        chosen = Some(*id);
                    }
                }
            });
        });
        if let Some(id) = chosen
            && let Err(e) = self.execute("page.select", &json!({ "id": id }))
        {
            self.set_notice(&e.to_string());
        }
    }
}

/// What the tab's Page copies of a structure ("A new lane's margin, and the margin
/// Insert > Page gives" and "Insert > Page, the phases"): its orientation, each lane's title and thickness (so the number of lanes), the lanes' length (so, with the thicknesses, the frame's size),
/// its style and the structure's margin, as `swimlane.info` tells them. The new page always gets one phase, whatever the structure on view has (step B, census).
#[derive(Clone, Debug, PartialEq)]
struct Copied {
    orientation: String,
    /// Each lane's title and thickness in paper inches, the first lane first.
    lanes: Vec<(String, f64)>,
    /// How long the lanes are, in paper inches.
    length: f64,
    /// The structure's style, `None` for one that names none.
    style: Option<String>,
    /// The structure's margin, in paper inches: the new frame and lanes take it (observed census).
    margin: f64,
}

/// The structure a `swimlane.info` answer gives the tab's Page to copy: the one holding the first selected part, else the page's first; `None` when the page has no structure.
fn structure_to_copy(answer: &serde_json::Value) -> Option<Copied> {
    let structures = answer["structures"].as_array()?;
    let selected_list = answer["selected"].as_array().and_then(|selected| selected.first()).and_then(|s| s["lane_list"].as_u64());
    let chosen = selected_list.and_then(|list| structures.iter().find(|st| st["lane_list"].as_u64() == Some(list))).or_else(|| structures.first())?;
    let lanes = chosen["lanes"]
        .as_array()?
        .iter()
        .map(|lane| (lane["text"].as_str().unwrap_or_default().to_owned(), lane["thickness"].as_f64().unwrap_or(0.0)))
        .collect();
    Some(Copied {
        orientation: chosen["orientation"].as_str()?.to_owned(),
        lanes,
        length: chosen["length"].as_f64().unwrap_or(0.0),
        style: chosen["style"].as_str().map(str::to_owned),
        margin: chosen["margin"].as_f64().filter(|m| m.is_finite() && *m >= 0.0)?,
    })
}

/// What the tab's Page reads of the page on view's `page.setup` (R260, "Insert > Page, the new page's size and the new frame" and "Insert > Page on narrow pages and with portrait paper";  census):
/// the printer paper's size as the paper is held, which the new page takes, and the widest the copied frame may be.
#[derive(Clone, Copy, Debug, PartialEq)]
struct NewPage {
    /// The printer paper's width and height in paper inches, as the paper is held: the new page's size, in the paper's own orientation.
    paper: (f64, f64),
    /// The widest the copied frame may be, in paper inches: the narrower of the page on view's width and the paper's, less twice a new frame's margin.
    frame_cap: f64,
}

/// What `page.setup` gives the tab's Page, or `None` when the answer holds no readable paper or page width. The new page takes the printer paper's width and height as the paper is held
/// (`page.setup`'s `paper.width` and `paper.height` are the sheet the way round it is held): portrait paper gives a portrait page. The cap uses `margin`, the copied structure's
/// margin (observed census), or a new frame's when the page on view has no structure.
fn new_page_on_view(setup: &serde_json::Value, margin: Option<f64>, metric: bool) -> Option<NewPage> {
    let width = setup["width"].as_f64()?;
    let paper_width = setup["paper"]["width"].as_f64()?;
    let paper_height = setup["paper"]["height"].as_f64()?;
    if ![width, paper_width, paper_height].iter().all(|length| length.is_finite() && *length > 0.0) {
        return None;
    }
    let margin = margin.unwrap_or_else(|| new_frame_margin_inches(metric));
    Some(NewPage { paper: (paper_width, paper_height), frame_cap: copied_frame_width_cap(width, paper_width, margin) })
}

/// A new frame's margin at each side, in paper inches: 0.25 in in a US-units drawing and 7.5 mm in a metric one, the engine's one rule (`new_frame_margin_inches`, as
/// `swimlane.create` makes it). The tab sends the copied structure's own margin, so this is only for a page on view with no structure (observed census).
fn new_frame_margin_inches(metric: bool) -> f64 {
    diacraft_engine::draw::container::swimlane::new_frame_margin_inches(if metric { Units::Metric } else { Units::Us })
}

/// The widest the copied frame may be, in paper inches: the narrower of the page on view's width and the paper's width as held, less twice the copied structure's margin (R260
/// "A new lane's margin, and the margin Insert > Page gives", observed census: 8.268 - 0.5 = 7.768, 5.827 - 0.5 = 5.327 and 8.5 - 0.5 = 8 in, the margin being 0.25 in there). The old
/// frame's width caps it too ([`new_page_steps`] takes the smaller, the reading of F518). For the lanes R260 tried, the frame's width is the lanes' length.
fn copied_frame_width_cap(page_width: f64, paper_width: f64, margin: f64) -> f64 {
    (page_width.min(paper_width) - 2.0 * margin).max(0.0)
}

/// The `page.add` the tab's Page sends: a page like the page on view for its scale, units and grid (the size comes from [`NewPage`] in a `page.size` after it).
fn new_page_params(page: u32) -> serde_json::Value {
    json!({ "like": page })
}

/// The commands the tab's Page sends as one undo step, "New Page": `page.add` ([`new_page_params`]), `page.size` making the new page `new_page` the printer paper's size as it is held
/// ([`NewPage`]), and, when the page on view has a structure, `swimlane.create` on the new page with its orientation, each lane's title and thickness, the lanes' length,
/// one phase whatever the structure on view has (step B, census), the style and the structure's margin (observed census). The lanes' length is
/// capped at [`NewPage::frame_cap`]. A lane whose thickness or length cannot be told keeps `swimlane.create`'s. A page with no structure takes the page and its size alone.
fn new_page_steps(page: u32, new_page: Option<u32>, copy: Option<Copied>, on_view: Option<NewPage>) -> Vec<serde_json::Value> {
    let mut steps = vec![json!({ "command": "page.add", "params": new_page_params(page) })];
    if let (Some(new_page), Some(on_view)) = (new_page, on_view) {
        steps.push(json!({ "command": "page.size", "params": {
            "page": new_page, "width": on_view.paper.0, "height": on_view.paper.1
        } }));
    }
    if let (Some(new_page), Some(copy)) = (new_page, copy) {
        let labels: Vec<&str> = copy.lanes.iter().map(|(title, _)| title.as_str()).collect();
        let mut params = json!({ "page": new_page, "lanes": copy.lanes.len(), "phases": 1, "orientation": copy.orientation, "labels": labels });
        if let Some(map) = params.as_object_mut() {
            if copy.lanes.iter().all(|(_, thick)| thick.is_finite() && *thick > 0.0) {
                let thick: Vec<f64> = copy.lanes.iter().map(|(_, thick)| *thick).collect();
                map.insert("thicknesses".to_owned(), json!(thick));
            }
            if copy.length.is_finite() && copy.length > 0.0 {
                let length = on_view.map_or(copy.length, |on_view| copy.length.min(on_view.frame_cap));
                map.insert("length".to_owned(), json!(length));
            }
            if let Some(style) = copy.style {
                map.insert("style".to_owned(), json!(style));
            }
            if copy.margin.is_finite() && copy.margin >= 0.0 {
                map.insert("margin".to_owned(), json!(copy.margin));
            }
        }
        steps.push(json!({ "command": "swimlane.create", "params": params }));
    }
    steps
}

/// The place a tab dragged from `dragged` takes if let go with the pointer at `pointer_x`: among the tabs of the pages that are not backgrounds, the
/// number of the others whose middle is left of the pointer.
fn drop_place(layout: &[Rect], foreground: usize, dragged: usize, pointer_x: f32) -> usize {
    layout.iter().take(foreground).enumerate().filter(|(i, r)| *i != dragged && r.center().x < pointer_x).count()
}

/// The line between two tabs where the tab being dragged would land.
fn paint_drop_marker(ui: &Ui, t: &Tokens, layout: &[Rect], foreground: usize, drag: &TabDrag) {
    let others: Vec<Rect> = layout.iter().take(foreground).enumerate().filter(|(i, _)| *i != drag.from).map(|(_, r)| *r).collect();
    let x = match others.get(drag.to) {
        Some(next) => next.left() - 1.0,
        None => others.last().map_or(0.0, |last| last.right() + 1.0),
    };
    if let Some(any) = layout.first() {
        ui.painter().rect_filled(Rect::from_min_max(pos2(x - 1.0, any.top()), pos2(x + 1.0, any.bottom())), CornerRadius::ZERO, t.accent);
    }
}

/// The tab `id`, drawn at `r`, when shapes being moved (`wanted`) are over it: it is marked with the accent along its top, and it is where they go when let go.
fn transfer_over(ui: &Ui, t: &Tokens, r: Rect, id: u32, wanted: bool, pointer: Option<egui::Pos2>) -> Option<u32> {
    if !wanted || !pointer.is_some_and(|p| r.intersect(ui.clip_rect()).contains(p)) {
        return None;
    }
    ui.painter().hline(r.x_range(), r.top(), Stroke::new(2.0, t.accent));
    Some(id)
}

#[allow(clippy::too_many_arguments)]
fn paint_tab(ui: &Ui, t: &Tokens, r: Rect, name: &str, active: bool, lifted: bool, resp: &egui::Response, font: &egui::FontId) {
    let painter = ui.painter();
    let round = CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 };
    if lifted {
        painter.rect_filled(r, round, t.accent_soft);
        painter.rect_stroke(r, round, Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
    } else if active {
        painter.rect_filled(r, round, t.ribbon_fill);
        painter.rect_stroke(r, round, Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
        painter.rect_filled(Rect::from_min_size(r.left_top() + vec2(1.0, -1.0), vec2(r.width() - 2.0, 2.0)), 0.0, t.ribbon_fill);
    } else if resp.hovered() {
        painter.rect_filled(r, round, t.top_bar_hover);
    }
    let clip = painter.with_clip_rect(r.shrink2(vec2(4.0, 0.0)));
    clip.text(pos2(r.left() + 13.0, r.center().y), Align2::LEFT_CENTER, name, font.clone(), if active { t.text } else { t.text_dim });
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Copied, NewPage, TRANSFER_DWELL, dwell_left, new_page_steps, rested, structure_to_copy};
    use serde_json::json;

    #[test]
    fn a_rest_on_a_tab_shows_its_page_after_the_dwell_and_starts_again_on_another_tab() {
        let ms = Duration::from_millis;
        let rest = rested(None, Some(2), ms(1000));
        assert_eq!(rest, Some((2, ms(1000))));
        assert_eq!(rested(rest, Some(2), ms(1300)), rest, "the same tab keeps its start");
        assert_eq!(rested(rest, Some(3), ms(1300)), Some((3, ms(1300))), "another tab starts again");
        assert_eq!(rested(rest, None, ms(1300)), None, "off the tabs, no rest");
        assert_eq!(dwell_left(ms(1000), ms(1300)), Some(ms(100)));
        assert_eq!(dwell_left(ms(1000), ms(1400)), None, "the page shows once the dwell has passed");
        assert_eq!(dwell_left(ms(1000), ms(5000)), None);
        assert_eq!(dwell_left(ms(1000), ms(900)), Some(TRANSFER_DWELL), "a clock that went back counts no time");
    }

    #[test]
    fn the_tab_page_copies_the_structure_holding_the_selection_else_the_first_and_none_for_a_page_with_none() {
        let none = json!({ "structures": [], "selected": [] });
        assert_eq!(structure_to_copy(&none), None, "a page with no structure has none to copy");
        let structures = json!([
            { "lane_list": 2, "orientation": "horizontal", "length": 6.0, "style": "no-fill-1", "margin": 0.25,
              "lanes": [{ "id": 3, "text": "A", "thickness": 1.25 }, { "id": 4, "text": "B", "thickness": 2.0 }],
              "phases": [{ "id": 9, "width": 3.0 }] },
            { "lane_list": 5, "orientation": "vertical", "length": 4.0, "style": null, "margin": 0.5,
              "lanes": [{ "id": 6, "text": "", "thickness": 1.0 }, { "id": 7, "text": "Y", "thickness": 1.0 }, { "id": 8, "text": "Z", "thickness": 1.5 }],
              "phases": [{ "id": 10, "width": 2.0 }, { "id": 11, "width": 2.0 }] }
        ]);
        let selected = json!({ "structures": structures.clone(), "selected": [{ "id": 7, "role": "lane", "lane_list": 5 }] });
        let want = Copied {
            orientation: "vertical".to_owned(),
            lanes: vec![(String::new(), 1.0), ("Y".to_owned(), 1.0), ("Z".to_owned(), 1.5)],
            length: 4.0,
            style: None,
            margin: 0.5,
        };
        assert_eq!(structure_to_copy(&selected), Some(want), "the structure that holds the selection");
        let unselected = json!({ "structures": structures, "selected": [] });
        let first = structure_to_copy(&unselected).expect("the page's first structure");
        assert_eq!((first.lanes.len(), first.margin, first.style.as_deref()), (2, 0.25, Some("no-fill-1")), "else the page's first structure");
    }

    #[test]
    fn the_tab_page_sends_the_titles_the_sizes_the_style_and_the_margin_and_one_step_for_a_page_with_no_structure() {
        let copy = Copied {
            orientation: "vertical".to_owned(),
            lanes: vec![("A".to_owned(), 1.25), ("B".to_owned(), 2.0)],
            length: 6.0,
            style: Some("fill-2".to_owned()),
            margin: 0.5,
        };
        let on_view = NewPage { paper: (11.0, 8.5), frame_cap: 10.0 };
        assert_eq!(
            new_page_steps(1, Some(2), Some(copy.clone()), Some(on_view)),
            vec![
                json!({ "command": "page.add", "params": { "like": 1 } }),
                json!({ "command": "page.size", "params": { "page": 2, "width": 11.0, "height": 8.5 } }),
                json!({ "command": "swimlane.create", "params": {
                    "page": 2, "lanes": 2, "phases": 1, "orientation": "vertical", "labels": ["A", "B"], "thicknesses": [1.25, 2.0], "length": 6.0, "style": "fill-2", "margin": 0.5
                } }),
            ]
        );
        assert_eq!(
            new_page_steps(1, Some(2), None, Some(on_view)),
            vec![
                json!({ "command": "page.add", "params": { "like": 1 } }),
                json!({ "command": "page.size", "params": { "page": 2, "width": 11.0, "height": 8.5 } }),
            ],
            "a page on view with no structure gets an empty page, of the printer paper's size"
        );
        // The lanes shrink to the narrower of the page on view's width and the paper's, less twice the copied structure's margin (the A4 trial).
        let long = Copied { length: 12.0, ..copy.clone() };
        let narrow = NewPage { paper: (11.693, 8.268), frame_cap: 7.768 };
        let capped = new_page_steps(1, Some(2), Some(long), Some(narrow));
        assert_eq!(capped[2]["params"]["length"], json!(7.768), "the frame's width is capped: {capped:?}");
    }
}

#[cfg(kani)]
mod kani_proofs;
