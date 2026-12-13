//! Data Source of the row menu: **Rename**, in the data set's tab, and **Remove**. Add... starts Custom Import (`window.dataSelector`), and Properties...
//! is `source_properties.rs`.
//!
//! **Rename** (`window.renameDataSet {set?, close?}`) is typed in the tab itself, over the name, which it starts with, all of it selected: the census read an editor in the strip of
//! names and no dialog, a name that was kept, and a warning for a name in use (2026-12-13). Enter keeps the name typed (one `data.set {rename}`, a step of Undo called Rename Data
//! Set) and Escape puts the old one back. An empty name and one that another data set has, ignoring letter case, are refused in words over the tab, and the editor stays with the old name
//! standing. A data set that is removed frees its name. A press elsewhere keeps a good name and drops a refused one, whose refusal the status bar says (ours, as in a page tab).
//!
//! **Remove** is `data.set {remove}`, one step of Undo called Remove Data Set, with no question: Undo brings the data set back with its links. The linked shapes and their shape
//! data stay (the engine's). The tab to the right of the one removed comes to the front, or the one to the left when it was the last.
//!
//! A script or an agent can take the data set away while its name is typed, or close the window: the editor then closes with it, and nothing is renamed.
//!
//! **Provisional** until the rest of census ask is read: that the reference asks nothing before it removes, and what its Undo brings back.

use diacraft_engine::doc::{Document, MAX_NAME_CHARS, page_name_key};
use diacraft_engine::{EngineError, Result};
use egui::text::CCursorRange;
use egui::{Align2, Context, EventFilter, Frame, Id, Key, Margin, Order, Rect, RichText, Stroke, TextEdit, Ui, WidgetInfo, vec2};
use serde_json::{Value, json};

use super::tabs_of;
use crate::app::DiacraftApp;
use crate::shape_data::words as refusal_words;
use crate::theme::{self, Tokens, size};

/// The widest the note of a refused name is, in points.
const REFUSAL_W: f32 = 320.0;

/// The words of a dialog: the window's label size.
pub(super) fn words(text: impl Into<String>) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL))
}

/// Why `name` cannot be the name of data set `set`, in words: it is empty, or another data set has it, ignoring letter case. `None` when it can be.
pub(super) fn name_refusal(doc: &Document, set: u32, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some("A data source's name cannot be empty.".to_owned());
    }
    let key = page_name_key(name);
    let taken = doc.data_sets.iter().any(|other| other.id() != set && page_name_key(other.name().trim()) == key);
    taken.then(|| format!("Another data source is called \"{}\". Each data source needs a name of its own.", diacraft_engine::shown(name, 40)))
}

/// The name of a data set being typed in its tab.
pub(super) struct Rename {
    set: u32,
    /// The name the data set had when the editor opened.
    was: String,
    name: String,
    /// Why the name typed last was refused, until it is changed.
    error: Option<String>,
    /// Whether the editor has yet to select what it holds.
    fresh: bool,
}

impl Rename {
    /// What the window state says of the editor.
    pub(super) fn state(&self) -> Value {
        json!({"set": self.set, "name": self.name, "error": self.error})
    }

    /// The data set it names.
    pub(super) fn set(&self) -> u32 {
        self.set
    }

    /// Whether the editor was opened since it was last drawn.
    pub(super) fn is_fresh(&self) -> bool {
        self.fresh
    }
}

impl DiacraftApp {
    /// `window.renameDataSet {set?}`: opens the editor in the tab of the data set `set`, or of the one in front, holding its name. The window shows and the tab comes to the front.
    pub(crate) fn open_rename(&mut self, set: Option<u32>) -> Result<()> {
        const ID: &str = "window.renameDataSet";
        let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
        let id = set.or_else(|| self.external_data_front()).ok_or_else(|| bad("the drawing holds no data set".to_owned()))?;
        let doc = self.session.document().ok_or_else(|| bad("no document open".to_owned()))?;
        let data = doc.data_sets.get(id).ok_or_else(|| bad(format!("no data set has id {id}")))?;
        if !data.settings().shown_in_window() {
            return Err(bad(format!("data set {id} has no tab in the External Data window: rename it with data.set")));
        }
        let name = data.name().to_owned();
        self.external_data_bring(id)?;
        // The keys are the editor's, not the grid's: Escape there is the old name back.
        self.ui.external_data.grid.give_back_keys();
        self.ui.external_data.rename = Some(Rename { set: id, was: name.clone(), name, error: None, fresh: true });
        Ok(())
    }

    /// Closes the editor without sending anything.
    pub(crate) fn close_rename(&mut self) {
        self.ui.external_data.rename = None;
    }

    /// The editor of a data set's name, in the room `area` of its tab.
    pub(super) fn rename_in_tab(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let field = Id::unique("external_data_rename");
        let ctx = ui.ctx().clone();
        let Some(rename) = self.ui.external_data.rename.as_mut() else { return };
        if ctx.memory(|m| m.focused()) != Some(field) {
            ctx.memory_mut(|m| m.request_focus(field));
        }
        if std::mem::take(&mut rename.fresh) {
            // The whole name is selected, so that typing replaces it.
            let mut state = egui::text_edit::TextEditState::load(&ctx, field).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::select_all_str(&rename.name)));
            state.store(&ctx, field);
        }
        let typed = ui.put(
            area,
            TextEdit::singleline(&mut rename.name)
                .id(field)
                .font(theme::font(size::LABEL))
                .text_color(t.text)
                .char_limit(MAX_NAME_CHARS)
                .desired_width(area.width()),
        );
        typed.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, "Data source name"));
        // Escape is the editor's: without this egui takes the keyboard from it as the frame begins, and the drawing takes the Escape (as in a page tab, `page_tabs.rs`).
        ui.memory_mut(|m| m.set_focus_lock_filter(field, EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: true }));
        if typed.changed() {
            rename.error = None;
        }
        let refused = rename.error.clone();
        self.note("externaldata.rename.name", area, true);
        if let Some(why) = refused {
            let said = refusal_note(&ctx, t, area, &why);
            self.note("externaldata.rename.error", said, true);
        }
        let (escape, enter) = ui.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter)));
        if escape {
            self.close_rename();
        } else if enter || typed.lost_focus() {
            self.keep_rename(enter);
        }
    }

    /// Sends the name typed. One that is refused keeps the editor open when Enter sent it (`stays`), with the words over it; a press elsewhere closes the editor, and the status bar says
    /// why the old name stands.
    fn keep_rename(&mut self, stays: bool) {
        let Some(mut rename) = self.ui.external_data.rename.take() else { return };
        let wanted = rename.name.trim().to_owned();
        if wanted == rename.was {
            return;
        }
        let refused = self.session.document().and_then(|doc| name_refusal(doc, rename.set, &wanted));
        let why = refused.or_else(|| self.execute("data.set", &json!({"set": rename.set, "rename": wanted})).err().map(|e| refusal_words(&e)));
        match why {
            None => {}
            Some(why) if stays => {
                rename.error = Some(why);
                rename.fresh = true;
                self.ui.external_data.rename = Some(rename);
            }
            Some(why) => self.set_notice(&why),
        }
    }

    /// Remove: takes the data set `set` out (`data.set {remove}`), and brings the next tab to the front when it was the one in front. The model does that too, among every data set;
    /// the window picks among the tabs that show, so that a data set a file keeps out of the window is never put in front.
    pub(super) fn external_data_remove(&mut self, set: u32) -> Result<()> {
        let next = self.session.document().and_then(|doc| {
            let (tabs, front) = tabs_of(doc);
            let at = tabs.iter().position(|data| data.id() == set)?;
            // Only the tab in front hands its place on: another tab being removed leaves the one in front where it is.
            if front != Some(set) {
                return None;
            }
            let after = tabs.get(at.checked_add(1)?);
            let before = at.checked_sub(1).and_then(|before| tabs.get(before));
            after.or(before).map(|data| data.id())
        });
        self.execute("data.set", &json!({"set": set, "remove": true}))?;
        if let Some(next) = next {
            // `data.view` fails only for a data set that is not there, and this one was a tab a moment ago.
            let _ = self.execute("data.view", &json!({"active": next}));
        }
        Ok(())
    }
}

/// Says over the editor at `area` why its name is refused. → where the note is.
fn refusal_note(ctx: &Context, t: &Tokens, area: Rect, why: &str) -> Rect {
    egui::Area::new(Id::unique("external_data_rename_error"))
        .order(Order::Tooltip)
        .pivot(Align2::LEFT_BOTTOM)
        .fixed_pos(area.left_top() - vec2(0.0, 4.0))
        .interactable(false)
        .show(ctx, |ui| {
            let room = Frame::new().fill(t.ribbon_fill).stroke(Stroke::new(1.0, t.ribbon_border)).inner_margin(Margin::symmetric(8, 5));
            room.show(ui, |ui| {
                ui.set_max_width(REFUSAL_W);
                ui.add(egui::Label::new(words(why).color(t.notice_text)).wrap());
            });
        })
        .response
        .rect
}
