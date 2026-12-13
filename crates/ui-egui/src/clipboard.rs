//! Copy, Cut, Paste, Duplicate, Group and Ungroup from the window, over the clipboard and group commands (`docs/editing-commands.md`).
//!
//! The window's `clipboard.*` and `arrange.group` and `arrange.ungroup` name the selection and the page on view and send one engine command each:
//! `edit.copy`, `edit.cut`, `edit.paste`, `shape.duplicate`, `shape.group`, `shape.ungroup`. They are one undo step each, and **what the person
//! has selected afterwards is what the command made** (ours): the shapes pasted or duplicated, the group made, the members of the
//! groups taken apart; after a cut, nothing.
//!
//! **A paste after a click on empty paper goes to the click** (census): a click of the Pointer Tool
//! on empty paper of the page on view, with no drag, keeps its place, and a Paste with nothing selected sends it as `x` and `y`, so the middle of the copies lands
//! there. The place is forgotten once anything is selected, when another page is on view or another drawing replaces this one, once a paste has used it, and at
//! a click off the paper (the owner of a place: [`DiacraftApp::note_empty_click`], [`DiacraftApp::forget_stale_click`]).
//!
//! **Copy with nothing selected copies the page on view**: every shape of it and its picture; a page with no shape is not copied. Cut and
//! Duplicate take only what is selected. A paste of shapes uses the session's clipboard. Desktop Copy and Cut also put the displayed labels on the
//! system clipboard, in selection order, one shape per line with a group's members after it. A shape with no text of its own inherits its master's text, including displayed field
//! values. An explicitly empty text hides an inherited label. If every label is empty, no text is put there. Text fields use the system
//! clipboard through eframe's `clipboard` feature for Copy, Cut and Paste, but for Copy and Cut of selected characters in a shape's text box, which put their rich
//! form there too (`edit/text_copy.rs`).
//!
//! In a window with a host (the desktop app) a copy puts the shapes themselves there too, in DiaCraft's format, with the labels' text, as one item
//! And a paste takes what the system clipboard holds (`system_clipboard/window.rs`); egui takes the labels only when the host cannot.
//!
//! **Cut sends the shapes selected and no more** (ours): a connector glued to a shape that is cut stays, its end a plain point
//! Where the Delete key takes such connectors with the shapes.

use diacraft_engine::doc::{Document, Owner, Resolver, ShapeType, TextPart};
use diacraft_engine::draw::{self, layers, shown_parts_with};
use diacraft_engine::{EngineError, Result};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::ask::Card;
use crate::edit::{ClickPlace, Cx};
use crate::format::OnView;
use crate::system_clipboard::{Ask, Cut, PageCopy, SystemCopy};
use crate::theme::Tokens;

/// What Convert to Group asks the person about: the shapes selected when it was chosen, and the drawing's revision then.
#[derive(Clone, Debug)]
pub struct BreakMaster {
    ids: Vec<u32>,
    revision: u64,
}

/// The most shapes whose labels go to the system clipboard, and the most characters: a selection of thousands is not a text.
const MAX_LABEL_SHAPES: usize = 2_000;
const MAX_LABEL_CHARS: usize = 100_000;

/// The most characters and parts of text one copy reads. Shapes share the text of their master, so what they show is not bounded by what the file holds: 2,000
/// instances of a master whose text is long and blank would read it through 2,000 times.
const MAX_LABEL_READ: usize = 10 * MAX_LABEL_CHARS;

/// The lines of the labels, one to a shape, as far as the bounds on what goes to the system clipboard and on what is read allow.
struct Labels {
    out: String,
    /// The characters `out` still takes.
    room: usize,
    /// The characters and parts of text that may still be read.
    reads: usize,
}

impl Labels {
    fn new() -> Labels {
        Labels { out: String::new(), room: MAX_LABEL_CHARS, reads: MAX_LABEL_READ }
    }

    /// Whether nothing more can go in, or be read.
    fn full(&self) -> bool {
        self.room == 0 || self.reads == 0
    }

    /// Spends one read; `false` when none is left.
    fn read(&mut self) -> bool {
        let Some(left) = self.reads.checked_sub(1) else { return false };
        self.reads = left;
        true
    }

    /// Puts `c` in if there is room for it.
    fn put(&mut self, c: char) {
        if let Some(left) = self.room.checked_sub(1) {
            self.out.push(c);
            self.room = left;
        }
    }

    /// Adds the label `parts` show on a line of its own: the characters and the results of the fields in order, with no blank at either end. Parts that show
    /// nothing but blanks add nothing.
    fn add(&mut self, parts: &[TextPart]) {
        // The blanks since the last character that is not one: they go in only when another follows, so none ends a label.
        let mut blanks: Vec<char> = Vec::new();
        let mut begun = false;
        for part in parts {
            if !self.read() {
                return;
            }
            let (TextPart::Chars(text) | TextPart::Fld { text, .. }) = part else { continue };
            for c in text.chars() {
                if self.room == 0 || !self.read() {
                    return;
                }
                if c.is_whitespace() {
                    // No more of them are kept than could go in.
                    if begun && blanks.len() < self.room {
                        blanks.push(c);
                    }
                    continue;
                }
                if !begun && !self.out.is_empty() {
                    self.put('\n');
                }
                begun = true;
                for blank in blanks.drain(..) {
                    self.put(blank);
                }
                self.put(c);
            }
        }
    }
}

/// The text of the labels that the shapes `ids` of `page` show and, after each, of the shapes inside it: one non-empty label to a line. A shape shows its own
/// text, and when it holds none its master's ([`shown_parts_with`]); a shape on hidden layers shows none.
pub fn labels_of(doc: &Document, page: u32, ids: &[u32]) -> String {
    // One reader for the whole copy: it maps the pages, the masters and the shapes of each master once, however many shapes inherit their text.
    let res = Resolver::new(doc);
    // A shape on layers that are all hidden shows no label. A page whose table is past what is read has no standing, and every shape shows.
    let standing = layers::page_standing(doc, page).unwrap_or_default();
    let mut labels = Labels::new();
    let mut seen = 0_usize;
    'copy: for id in ids {
        let Some(mut at) = doc.find_shape(Owner::Page(page), *id) else { continue };
        let mut next = res.shape(&at);
        // Depth first, a shape and then its members in order. `at` is the path to the shape being read, and `levels` holds the members not yet read of the selected
        // shape and of each shape on the way down from it. The selected shape's own path is `top` places long.
        let top = at.path.len();
        let mut levels = Vec::new();
        while let Some(shape) = next {
            seen += 1;
            if seen > MAX_LABEL_SHAPES || labels.full() {
                break 'copy;
            }
            if !standing.get(&shape.id).is_some_and(|s| s.hidden) {
                labels.add(&shown_parts_with(&res, &at));
            }
            levels.push(shape.children.iter().enumerate());
            next = loop {
                let depth = levels.len();
                let Some(members) = levels.last_mut() else { break None };
                if let Some((n, member)) = members.next() {
                    at.path.truncate(top + depth - 1);
                    at.path.push(u32::try_from(n).unwrap_or(u32::MAX));
                    break Some(member);
                }
                levels.pop();
            };
        }
    }
    labels.out
}

/// The `ID`s an answer holds under `key`, as numbers.
pub(crate) fn ids_of(answer: &Value, key: &str) -> Vec<u32> {
    answer
        .get(key)
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok())).collect())
        .unwrap_or_default()
}

impl DiacraftApp {
    /// Whether the page on view has a shape a copy of the whole page takes, asked by the controls: the window is not changed.
    pub(crate) fn page_has_shapes(&self) -> bool {
        let Some(doc) = self.session.document() else { return false };
        let shown = self.ui.page.filter(|p| doc.page(*p).is_some()).or_else(|| crate::page_tabs::tab_order(doc).first().map(|(id, _)| *id));
        shown.and_then(|p| doc.page(p)).is_some_and(|p| p.shapes.iter().any(|s| s.kind != ShapeType::Guide && !s.del))
    }

    /// `clipboard.copy`: with characters selected in the open text box, those characters, as its Ctrl+C copies them (`edit/text_copy.rs`). Otherwise
    /// `edit.copy` of the selection, and the text of its labels for the system clipboard. With nothing selected, every shape of the page on view and the page's
    /// picture.
    pub(crate) fn clipboard_copy(&mut self) -> Result<()> {
        if self.ask_the_box_to_copy(false) {
            return Ok(());
        }
        if self.ui.edit.editing_text() {
            return Err(EngineError::BadParams { cmd: "clipboard.copy".to_owned(), msg: "no text is selected in the open text box".to_owned() });
        }
        if let (OnView::Nothing, Some(page)) = (self.selection_on_view(), self.current_page()) {
            return self.copy_the_page(page);
        }
        let (page, ids) = self.selection_target("clipboard.copy")?;
        let labels = self.session.document().map(|doc| labels_of(doc, page, &ids)).unwrap_or_default();
        self.execute("edit.copy", &json!({"ids": ids, "page": page}))?;
        self.queue_system_copy(labels);
        Ok(())
    }

    /// `clipboard.copyDrawio`: `edit.copy_drawio` of the selection, or of the page on view with nothing selected, and the text it answers put on the
    /// system clipboard as text alone, as the other editor's own copy puts it. The session's copy stays as it was; what was written only in part is said.
    pub(crate) fn clipboard_copy_drawio(&mut self) -> Result<()> {
        let params = match (self.selection_on_view(), self.current_page()) {
            (OnView::Nothing, Some(page)) => json!({"page": page}),
            _ => {
                let (page, ids) = self.selection_target("clipboard.copyDrawio")?;
                json!({"ids": ids, "page": page})
            }
        };
        let answer = self.execute("edit.copy_drawio", &params)?;
        let text = answer.get("text").and_then(Value::as_str).unwrap_or_default().to_owned();
        let notes: Vec<&str> = answer.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
        if !notes.is_empty() {
            self.set_notice(&notes.join("; "));
        }
        if !text.is_empty() {
            self.ui.system_copy =
                Some(SystemCopy { labels: text, label: None, shapes: false, serial: self.session.copy_serial(), cut: None, page: None });
        }
        Ok(())
    }

    /// `window.copyPagePicture`: the pictures of the whole page `page` (the page on view when left out), on its paper with its backgrounds, go on
    /// the system clipboard **alone**: no shapes, no labels, no text, whatever is selected, and for any page, a background page and an empty page too. It changes nothing
    /// in the drawing and is no undo step, and the session's own copy is kept. What is on the system clipboard is no longer the session's copy, so a paste reads it
    /// (the picture) and not the shapes copied before. There is no engine command: a program that wants the picture of a page uses `file.export`.
    pub(crate) fn copy_page_picture(&mut self, page: Option<u32>) -> Result<()> {
        const ID: &str = "window.copyPagePicture";
        let failed = |msg: &str| EngineError::Failed { cmd: ID.to_owned(), msg: msg.to_owned() };
        let page = match page {
            Some(page) => page,
            None => self.current_page().ok_or_else(|| failed("no document open"))?,
        };
        if self.system_clipboard.is_none() {
            return Err(failed("there is no system clipboard to put the picture on"));
        }
        let picture = self.session.page_picture(page)?;
        let name = self.session.document().and_then(|doc| doc.page(page)).map(|p| diacraft_engine::shown(&p.name, 40)).unwrap_or_default();
        self.session.clipboard_handed_over();
        let serial = self.session.copy_serial();
        self.ui.system_copy =
            Some(SystemCopy { labels: String::new(), label: None, shapes: false, serial, cut: None, page: Some(PageCopy { picture, name }) });
        Ok(())
    }

    /// `edit.copy` of the whole page `page`, and the text of the labels it shows.
    fn copy_the_page(&mut self, page: u32) -> Result<()> {
        let labels = self.session.document().map(|doc| labels_of(doc, page, &draw::page_shapes(doc, page).unwrap_or_default())).unwrap_or_default();
        self.execute("edit.copy", &json!({"page": page}))?;
        self.queue_system_copy(labels);
        Ok(())
    }

    /// `clipboard.cut`: with characters selected in the open text box, those characters, as its Ctrl+X cuts them. Otherwise `edit.cut` of the selection (one undo step), the text of its labels for the system clipboard, and out of the selection what the cut removed (a shape its
    /// locks kept stays selected, and the one the answer says to select after is selected). A person's cut in a window with a host copies first (`edit.cut` with `copy_only`, so that the engine says what a cut copies), and takes the
    /// shapes off once the system clipboard has them (`system_clipboard/window.rs`).
    pub(crate) fn clipboard_cut(&mut self) -> Result<()> {
        if self.ask_the_box_to_copy(true) {
            return Ok(());
        }
        if self.ui.edit.editing_text() {
            return Err(EngineError::BadParams { cmd: "clipboard.cut".to_owned(), msg: "no text is selected in the open text box".to_owned() });
        }
        let (page, ids) = self.selection_target("clipboard.cut")?;
        let labels = self.session.document().map(|doc| labels_of(doc, page, &ids)).unwrap_or_default();
        if !self.pastes_from_the_system() {
            let answer = self.execute("edit.cut", &json!({"ids": ids, "page": page}))?;
            self.queue_system_copy(labels);
            self.ui.edit.after_removal(page, &answer, &ids);
            return Ok(());
        }
        let takes = self.session.cut_takes(page, &ids)?;
        self.execute("edit.cut", &json!({"ids": ids, "page": page, "copy_only": true}))?;
        let (document, asked) = (self.session.document_serial(), self.clock.now());
        self.queue_system_cut(labels, Cut { page, ids, takes, document, asked });
        Ok(())
    }

    /// A click of the Pointer Tool on empty paper ended at `at` (paper inches): a Paste with nothing selected goes there. A click off the paper, or one that
    /// leaves something selected, keeps no place.
    pub(crate) fn note_empty_click(&mut self, cx: &Cx, at: (f64, f64)) {
        let (width, height) = cx.settings.size;
        let on_paper = at.0 >= 0.0 && at.1 >= 0.0 && at.0 <= width && at.1 <= height;
        let document = self.session.document_serial();
        self.ui.edit.click = (on_paper && !self.ui.edit.anything_selected()).then_some(ClickPlace { page: cx.page, document, at });
    }

    /// Forgets the click on empty paper once anything is selected, another page is on view or another drawing has replaced this one. The window looks after each
    /// command and each frame, so a selection dropped again before the next paste still counts.
    pub(crate) fn forget_stale_click(&mut self) {
        let Some(click) = self.ui.edit.click else { return };
        let stale = self.ui.edit.anything_selected() || click.document != self.session.document_serial() || self.current_page() != Some(click.page);
        if stale {
            self.ui.edit.click = None;
        }
    }

    /// Where a Paste given no place goes: the click on empty paper, while it stands. Not for a program's own request, which goes by its params; and not while an
    /// earlier press still waits for the system clipboard, since that one has the place and the next steps as usual.
    pub(crate) fn click_to_paste_at(&mut self) -> Option<(f64, f64)> {
        if self.in_control_request || self.board.waits_for_a_read() {
            return None;
        }
        self.forget_stale_click();
        self.ui.edit.click.map(|click| click.at)
    }

    /// A paste made `shapes`: the click it was given is used.
    pub(crate) fn use_up_click(&mut self, shapes: &[u32]) {
        if !shapes.is_empty() {
            self.ui.edit.click = None;
        }
    }

    /// `clipboard.paste`: `edit.paste` on the page on view, at `x` and `y` if both are given, else at a click on empty paper that still stands; the shapes pasted
    /// are selected. A person's paste in a window with a host asks the system clipboard first, and pastes when it answers (`system_clipboard/window.rs`).
    pub(crate) fn clipboard_paste(&mut self, x: Option<f64>, y: Option<f64>) -> Result<()> {
        let page =
            self.current_page().ok_or_else(|| EngineError::BadParams { cmd: "clipboard.paste".to_owned(), msg: "no document open".to_owned() })?;
        let at = match (x, y) {
            (Some(x), Some(y)) => Some((x, y)),
            (None, None) => self.click_to_paste_at(),
            _ => {
                return Err(EngineError::BadParams {
                    cmd: "clipboard.paste".to_owned(),
                    msg: "`x` and `y` go together: give both or neither".to_owned(),
                });
            }
        };
        let ask = Ask { page, at };
        if self.pastes_from_the_system() && self.paste_through_the_system(ask) {
            return Ok(());
        }
        self.paste_the_sessions_copy(ask)
    }

    /// `clipboard.duplicate`: `shape.duplicate` of the selection by `dx` and `dy` (3 % of the page's width right and down by default); the copies are selected.
    pub(crate) fn clipboard_duplicate(&mut self, dx: Option<f64>, dy: Option<f64>) -> Result<()> {
        let (page, ids) = self.selection_target("clipboard.duplicate")?;
        let mut params = json!({"ids": ids, "page": page});
        if let Some(map) = params.as_object_mut() {
            if let Some(dx) = dx {
                map.insert("dx".to_owned(), json!(dx));
            }
            if let Some(dy) = dy {
                map.insert("dy".to_owned(), json!(dy));
            }
        }
        let answer = self.execute("shape.duplicate", &params)?;
        let made = ids_of(&answer, "ids");
        self.select(&made);
        self.keep_preview(page, &made);
        Ok(())
    }

    /// `arrange.group`: `shape.group` of the selection; the group is selected.
    pub(crate) fn arrange_group(&mut self) -> Result<()> {
        let (page, ids) = self.selection_target("arrange.group")?;
        let answer = self.execute("shape.group", &json!({"ids": ids, "page": page}))?;
        if let Some(id) = answer.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()) {
            self.select(&[id]);
        }
        Ok(())
    }

    /// `arrange.ungroup`: `shape.ungroup` of the selection; the members are selected.
    pub(crate) fn arrange_ungroup(&mut self) -> Result<()> {
        let (page, ids) = self.selection_target("arrange.ungroup")?;
        let answer = self.execute("shape.ungroup", &json!({"ids": ids, "page": page}))?;
        self.select(&ids_of(&answer, "ids"));
        Ok(())
    }

    /// `arrange.add_to_group`: `shape.add_to_group` of the one group selected and the shapes selected with it; the group is selected.
    pub(crate) fn arrange_add_to_group(&mut self) -> Result<()> {
        const ID: &str = "arrange.add_to_group";
        let (page, _) = self.selection_target(ID)?;
        let (group, ids) = self
            .selection_to_add()
            .ok_or_else(|| EngineError::BadParams { cmd: ID.to_owned(), msg: "select one group and the shapes to add to it".to_owned() })?;
        self.execute("shape.add_to_group", &json!({"group": group, "ids": ids, "page": page}))?;
        self.select(&[group]);
        Ok(())
    }

    /// `arrange.remove_from_group`: `shape.remove_from_group` of the members selected; the shapes taken out are selected, and what a lock kept is said in the status bar.
    pub(crate) fn arrange_remove_from_group(&mut self) -> Result<()> {
        let (page, _) = self.selection_target("arrange.remove_from_group")?;
        let ids = self.selected_members();
        let answer = match self.execute("shape.remove_from_group", &json!({"ids": ids, "page": page})) {
            Ok(answer) => answer,
            Err(e) => {
                self.set_notice(&e.to_string());
                return Err(e);
            }
        };
        self.select(&ids_of(&answer, "ids"));
        self.ui.change_note = answer.get("says").and_then(Value::as_str).map(str::to_owned);
        Ok(())
    }

    /// `arrange.convert_to_group`: `shape.convert_to_group` of the selection; the new groups are selected, and what was left as it is or drawn differently is said in the status bar, as a refusal is.
    /// **A person is asked first where the conversion would break a shape from its master** ([`Self::break_master_card`]); a program says so with `break_master`, and is refused in words
    /// without it.
    pub(crate) fn arrange_convert_to_group(&mut self, break_master: bool) -> Result<()> {
        let (page, ids) = self.selection_target("arrange.convert_to_group")?;
        if !break_master && self.person_acts() && self.session.document().is_some_and(|doc| draw::convert_group::breaks_a_master(doc, page, &ids)) {
            self.ui.break_master = Some(BreakMaster { ids, revision: self.session.revision() });
            return Ok(());
        }
        let answer = match self.execute("shape.convert_to_group", &json!({"ids": ids, "page": page, "break_master": break_master})) {
            Ok(answer) => answer,
            Err(e) => {
                self.set_notice(&e.to_string());
                return Err(e);
            }
        };
        let rows = |key: &str| answer.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
        let groups: Vec<u32> = rows("converted").iter().filter_map(|row| row.get("group")?.as_u64()).filter_map(|n| u32::try_from(n).ok()).collect();
        self.select(&groups);
        let said: Vec<String> = rows("notes")
            .iter()
            .filter_map(Value::as_str)
            .chain(rows("skipped").iter().filter_map(|row| row.get("says")?.as_str()))
            .map(str::to_owned)
            .collect();
        self.ui.change_note = (!said.is_empty()).then(|| said.join("; "));
        Ok(())
    }

    /// The question before Convert to Group breaks a shape from its master. **The words are DiaCraft's.** OK converts, Cancel and Escape change nothing; a drawing or a selection a program changed while
    /// the question was open is not converted.
    pub(crate) fn break_master_card(&mut self, ctx: &egui::Context, t: Tokens) {
        let Some(asking) = self.ui.break_master.clone() else { return };
        let card = Card {
            id: "card_break_master",
            heading: "Break the link to the master?",
            detail: "Converting to a group breaks the link between a shape and its master. The shape looks the same afterwards.",
            buttons: &[("OK", "breakmaster.ok", true), ("Cancel", "breakmaster.cancel", true)],
            cancel: 1,
        };
        let Some(answer) = self.show_card(ctx, t, &card) else { return };
        self.ui.break_master = None;
        if answer == 0 {
            if asking.revision == self.session.revision() && self.ui.edit.selection() == asking.ids.as_slice() {
                // A refusal is said in the status bar by the command itself.
                let _ = self.execute("arrange.convert_to_group", &json!({"break_master": true}));
            } else {
                self.set_notice("The drawing changed while the question was open: choose Convert to Group again.");
            }
        }
        ctx.request_repaint();
    }

    /// The copy the last copy or cut asked to put on the system clipboard, if it is still waiting: taken by the frame, which sends it to the host's clipboard
    /// or through egui's context (`system_clipboard/window.rs`).
    pub(crate) fn take_system_copy(&mut self) -> Option<SystemCopy> {
        self.ui.system_copy.take()
    }
}
