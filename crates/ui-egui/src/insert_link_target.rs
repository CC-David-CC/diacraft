//! The **Hyperlink** dialog that Sub-address's **Browse...** opens over the Hyperlinks dialog ((a) and (b)): a **Page** of the drawing,
//! a **Shape** by its name, and the **Zoom** a follow shows the page at.
//!
//! OK writes `<page>` or `<page>/<shape>` into the Sub-address of the row the Hyperlinks dialog has chosen, and a zoom into the row's `ExtraInfo` as `zoom=<percent>`
//! (public files hold the percentage itself). Cancel and Escape change nothing. Neither sends a command: the draft goes when the Hyperlinks dialog's
//! OK is pressed.
//!
//! The picker opens on the page and shape the Sub-address names, else on the first page, and on the zoom the row's `ExtraInfo` asks for. An `ExtraInfo` that is no zoom is kept unless the
//! person chooses from the Zoom list: Default Zoom then takes a `zoom=` away.

use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::insert_links::{MAX_CHARS, Row, heading};
use crate::theme::{self, Tokens, size};

/// One item of the Zoom list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zoom {
    /// The follow keeps the view's zoom.
    Default,
    /// The follow shows the page at this percentage.
    Percent(u16),
    /// A choice whose `ExtraInfo` has not been read: listed greyed.
    NotRead(&'static str),
}

/// The Zoom list, in the order it is shown (R24 (b)). **Provisional** (census ask 2): the order on screen was not read, and what Page and Width write is unknown, so DiaCraft lists them greyed.
/// Both are decided here and nowhere else.
const ZOOM_LIST: [Zoom; 9] = [
    Zoom::Default,
    Zoom::NotRead("Page"),
    Zoom::NotRead("Width"),
    Zoom::Percent(50),
    Zoom::Percent(75),
    Zoom::Percent(100),
    Zoom::Percent(150),
    Zoom::Percent(200),
    Zoom::Percent(400),
];

impl Zoom {
    fn label(self) -> String {
        match self {
            Zoom::Default => "Default Zoom".to_owned(),
            Zoom::Percent(n) => format!("{n}%"),
            Zoom::NotRead(words) => words.to_owned(),
        }
    }

    fn available(self) -> bool {
        !matches!(self, Zoom::NotRead(_))
    }
}

/// The least and the most percentage a follow shows a page at from a link's `ExtraInfo` (R24 (b)).
const FOLLOWED: std::ops::RangeInclusive<u16> = 10..=400;

/// What a zoom's `ExtraInfo` starts with.
const ZOOM_KEY: &str = "zoom=";

/// The percentage a link's `ExtraInfo` asks a follow to show the page at: `zoom=<n>`, `n` a whole number from 10 to 400. Any other `ExtraInfo` is kept and ignored: `None`.
pub(crate) fn zoom_of(extra_info: &str) -> Option<u16> {
    let digits = extra_info.strip_prefix(ZOOM_KEY)?;
    // `parse` takes a leading `+`, which is not a digit of the cell's.
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok().filter(|n| FOLLOWED.contains(n))
}

/// The page and the shape a sub-address names among the drawing's `pages`, as the engine reads it: the whole text as a page's name, else the text before a `/` as a page's
/// name and what follows it as the shape. → the place of the page in the list and the shape's text; `None` when it names no page.
fn split_target<'a>(sub_address: &'a str, pages: &[String]) -> Option<(usize, &'a str)> {
    let text = sub_address.trim();
    let place = |name: &str| pages.iter().position(|p| p == name);
    if let Some(at) = place(text) {
        return Some((at, ""));
    }
    // A page's name may hold a slash itself, so every slash may be the one that ends it: the engine looks at the first 64.
    text.match_indices('/').take(64).find_map(|(slash, _)| {
        let at = place(text.get(..slash)?)?;
        Some((at, text.get(slash + 1..)?))
    })
}

/// The picker while it is open.
#[derive(Clone, Debug)]
pub(crate) struct TargetPicker {
    /// The place of the page chosen, in the drawing's pages.
    page: usize,
    shape: String,
    zoom: Zoom,
    /// The person chose from the Zoom list, so Default Zoom takes a zoom away.
    zoom_chosen: bool,
    /// A frame has passed since the press that opened the picker, which is not to act on it too.
    waited: bool,
}

/// How the person ended the picker.
enum End {
    Ok,
    Cancel,
}

impl TargetPicker {
    /// The picker over `row`, with the drawing's `pages` in order.
    pub(crate) fn open(row: &Row, pages: &[String]) -> TargetPicker {
        let (page, shape) = split_target(&row.sub_address, pages).unwrap_or((0, ""));
        let zoom = zoom_of(&row.extra_info).map_or(Zoom::Default, Zoom::Percent);
        TargetPicker { page, shape: shape.to_owned(), zoom, zoom_chosen: false, waited: false }
    }

    /// Writes what the picker chose into `row`: its sub-address, and its `ExtraInfo` when the zoom changes it.
    fn write_into(&self, row: &mut Row, pages: &[String]) {
        let Some(page) = pages.get(self.page) else { return };
        let shape = self.shape.trim();
        row.sub_address = if shape.is_empty() { page.clone() } else { format!("{page}/{shape}") };
        let extra = match self.zoom {
            Zoom::Percent(n) => Some(format!("{ZOOM_KEY}{n}")),
            Zoom::Default => (self.zoom_chosen && row.extra_info.starts_with(ZOOM_KEY)).then(String::new),
            Zoom::NotRead(_) => None,
        };
        if let Some(extra) = extra
            && extra != row.extra_info
        {
            row.extra_info = extra;
            row.extra_info_changed = true;
        }
    }

    /// The picker for the window state and the tests.
    pub(crate) fn state(&self, pages: &[String]) -> Value {
        json!({
            "page": pages.get(self.page),
            "pages": pages,
            "shape": self.shape,
            "zoom": self.zoom.label(),
            "zooms": ZOOM_LIST.iter().map(|z| json!({"label": z.label(), "enabled": z.available()})).collect::<Vec<_>>(),
        })
    }
}

impl DiacraftApp {
    /// The Hyperlink picker, drawn over the Hyperlinks dialog while that dialog holds one, and what the person does with it.
    pub(crate) fn link_target_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(dialog) = self.ui.insert.links.as_mut() else { return };
        let Some(mut picker) = dialog.target.take() else { return };
        let pages = dialog.pages.clone();
        let end = self.show_link_target(ctx, t, &mut picker, &pages);
        let Some(dialog) = self.ui.insert.links.as_mut() else { return };
        match end {
            None => dialog.target = Some(picker),
            Some(End::Ok) => {
                if let Some(row) = dialog.rows.get_mut(dialog.selected) {
                    picker.write_into(row, &pages);
                    dialog.error = None;
                }
                ctx.request_repaint();
            }
            Some(End::Cancel) => ctx.request_repaint(),
        }
    }

    /// A frame of the picker. → how the person ended it, if they did.
    fn show_link_target(&mut self, ctx: &Context, t: Tokens, picker: &mut TargetPicker, pages: &[String]) -> Option<End> {
        if !picker.waited {
            picker.waited = true;
            ctx.request_repaint();
            return None;
        }
        let width = (ctx.content_rect().width() - 80.0).clamp(240.0, 340.0);
        let (mut ok, mut cancel) = (false, false);
        // Asked before the lists are drawn: Escape closes an open list and is not the dialog's.
        let list_open = egui::Popup::is_any_open(ctx);
        let typing = ctx.text_edit_focused();
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("hyperlink_target_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Hyperlink").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            page_list(ui, &t, picker, pages, &mut seen);
            if shape_box(ui, &t, &mut picker.shape, &mut seen) {
                ok = true;
            }
            zoom_list(ui, &t, picker, &mut seen);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "hyperlink_target", None);
                for (label, key) in [("OK", "link_target.ok"), ("Cancel", "link_target.cancel")] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if key == "link_target.ok" { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        if !typing && !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            ok = true;
        }
        if cancel {
            Some(End::Cancel)
        } else if ok {
            Some(End::Ok)
        } else {
            None
        }
    }
}

/// The text of a list's item or of what a list shows.
fn words(t: &Tokens, text: &str) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text)
}

/// The Page list: the drawing's pages in order.
fn page_list(ui: &mut Ui, t: &Tokens, picker: &mut TargetPicker, pages: &[String], seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Page");
    let shown = pages.get(picker.page).map_or("", String::as_str);
    let combo = egui::ComboBox::from_id_salt("link_target_page").selected_text(words(t, shown)).width(ui.available_width()).height(280.0);
    let list = combo.show_ui(ui, |ui| {
        for (at, name) in pages.iter().enumerate() {
            let item = ui.add(egui::Button::selectable(at == picker.page, words(t, name)));
            seen.push((format!("link_target.page.item.{at}"), item.rect, true));
            if item.clicked() {
                picker.page = at;
            }
        }
    });
    list.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Page"));
    seen.push(("link_target.page".to_owned(), list.response.rect, true));
    ui.add_space(4.0);
}

/// The Shape box. → whether Enter ended the typing in it, which is OK.
fn shape_box(ui: &mut Ui, t: &Tokens, shape: &mut String, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    heading(ui, t, "Shape");
    let edit = ui
        .add(TextEdit::singleline(shape).font(theme::font(size::LABEL)).text_color(t.text).desired_width(ui.available_width()).char_limit(MAX_CHARS));
    let edit = edit.accessible_name("Shape");
    seen.push(("link_target.shape".to_owned(), edit.rect, true));
    ui.add_space(4.0);
    edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}

/// The Zoom list ([`ZOOM_LIST`]); a link's own percentage that is not in it is what the list shows until another is chosen.
fn zoom_list(ui: &mut Ui, t: &Tokens, picker: &mut TargetPicker, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Zoom");
    let combo =
        egui::ComboBox::from_id_salt("link_target_zoom").selected_text(words(t, &picker.zoom.label())).width(ui.available_width()).height(280.0);
    let list = combo.show_ui(ui, |ui| {
        for (at, zoom) in ZOOM_LIST.into_iter().enumerate() {
            let item = ui.add_enabled(zoom.available(), egui::Button::selectable(zoom == picker.zoom, words(t, &zoom.label())));
            seen.push((format!("link_target.zoom.item.{at}"), item.rect, zoom.available()));
            if item.clicked() {
                picker.zoom = zoom;
                picker.zoom_chosen = true;
            }
        }
    });
    list.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Zoom"));
    seen.push(("link_target.zoom".to_owned(), list.response.rect, true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zoom_is_the_word_zoom_and_a_whole_number_from_10_to_400() {
        for (extra, percent) in [("zoom=10", 10), ("zoom=150", 150), ("zoom=400", 400), ("zoom=050", 50)] {
            assert_eq!(zoom_of(extra), Some(percent), "{extra}");
        }
        for extra in [
            "",
            "zoom=",
            "zoom=9",
            "zoom=401",
            "zoom=0",
            "zoom=+150",
            "zoom=-150",
            "zoom=1.5",
            "zoom=150 ",
            "Zoom=150",
            "x=41&y=7",
            "zoom=99999999999",
        ] {
            assert_eq!(zoom_of(extra), None, "{extra}");
        }
    }

    #[test]
    fn a_sub_address_is_split_as_the_engine_reads_it() {
        let pages: Vec<String> = ["Page-1", "Page-2", "A/B"].map(str::to_owned).to_vec();
        assert_eq!(split_target("Page-2", &pages), Some((1, "")));
        assert_eq!(split_target("  Page-2/Rectangle ", &pages), Some((1, "Rectangle")));
        assert_eq!(split_target("Page-1/Sheet.7", &pages), Some((0, "Sheet.7")));
        // A page's name that holds a slash is the page, alone or before a shape.
        assert_eq!(split_target("A/B", &pages), Some((2, "")));
        assert_eq!(split_target("A/B/Box/2", &pages), Some((2, "Box/2")));
        for nothing in ["", "Page-3", "Page-3/Rectangle", "/Page-1"] {
            assert_eq!(split_target(nothing, &pages), None, "{nothing}");
        }
    }

    #[test]
    fn what_is_no_zoom_stays_until_a_zoom_is_chosen() {
        let pages = vec!["Page-1".to_owned()];
        let row = |extra: &str| Row { extra_info: extra.to_owned(), ..Row::made() };
        // Not touched: the cell is kept, whatever it holds.
        for extra in ["x=41&y=7", "zoom=5000", "zoom=80"] {
            let mut kept = row(extra);
            TargetPicker::open(&kept, &pages).write_into(&mut kept, &pages);
            assert_eq!(kept.extra_info, extra, "{extra}");
            assert!(!kept.extra_info_changed, "{extra}");
        }
        // Default Zoom chosen takes a zoom away and leaves what is no zoom.
        for (extra, after) in [("zoom=80", ""), ("zoom=5000", ""), ("x=41&y=7", "x=41&y=7")] {
            let mut chosen = row(extra);
            let mut picker = TargetPicker::open(&chosen, &pages);
            (picker.zoom, picker.zoom_chosen) = (Zoom::Default, true);
            picker.write_into(&mut chosen, &pages);
            assert_eq!(chosen.extra_info, after, "{extra}");
        }
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! The zoom a link's `ExtraInfo` asks a follow for (`zoom_of` (b)), on short ASCII texts. Harnesses:
    //! `a_zoom_of_one_character_is_read_exactly` (to five characters) and `a_zoom_is_read_only_after_its_exact_key`.
    //!
    //! **Not proved here:** `split_target` (the place it gives is one `position` among `pages`, so under their count by reading; its search is `match_indices`, a text
    //! search Kani does not reach); `zoom_of` of texts with characters past ASCII (none is a digit, so such a tail is no zoom by reading).
    use super::*;

    /// `zoom_of` for `zoom=` and **every** ASCII tail of this many characters: a zoom exactly when the tail is digits only (no sign, no blank) whose value is from 10 to 400,
    /// and that value. One harness for each length; five digits reach past what a `u16` holds.
    macro_rules! tails {
        ($($name:ident: $n:literal),* $(,)?) => {
            $(
                #[kani::proof]
                #[kani::unwind(12)]
                fn $name() {
                    let tail: [u8; $n] = kani::any();
                    kani::assume(tail.is_ascii());
                    let mut bytes = b"zoom=".to_vec();
                    bytes.extend_from_slice(&tail);
                    let Ok(text) = String::from_utf8(bytes) else { return };
                    let digits = tail.iter().all(u8::is_ascii_digit);
                    let value = tail.iter().fold(0u32, |n, &b| n * 10 + u32::from(b.wrapping_sub(b'0')));
                    let want = (digits & (10..=400).contains(&value)).then_some(value);
                    let got = zoom_of(&text);
                    assert!(got.map(u32::from) == want);
                    // One digit is under 10, so a tail of one character is never a zoom.
                    kani::cover!(got.is_some() | ($n < 2), "a zoom");
                    kani::cover!(got.is_none(), "no zoom");
                    kani::cover!(digits & got.is_none(), "digits out of the range");
                }
            )*
        };
    }

    tails! {
        a_zoom_of_one_character_is_read_exactly: 1,
        a_zoom_of_two_characters_is_read_exactly: 2,
        a_zoom_of_three_characters_is_read_exactly: 3,
        a_zoom_of_four_characters_is_read_exactly: 4,
        a_zoom_of_five_characters_is_read_exactly: 5,
    }

    /// `zoom_of` for **every** ASCII text of eight characters: a zoom only when the text starts with `zoom=` exactly (in lower case) and goes on with digits.
    #[kani::proof]
    #[kani::unwind(12)]
    fn a_zoom_is_read_only_after_its_exact_key() {
        let bytes: [u8; 8] = kani::any();
        kani::assume(bytes.is_ascii());
        let Ok(text) = String::from_utf8(bytes.to_vec()) else { return };
        let got = zoom_of(&text);
        if got.is_some() {
            for (b, k) in bytes.iter().zip(b"zoom=") {
                assert!(b == k);
            }
            assert!(bytes.iter().skip(5).all(u8::is_ascii_digit));
        }
        kani::cover!(got.is_some(), "a zoom");
        kani::cover!(got.is_none() & (bytes[0] == b'Z'), "a key in capitals");
    }
}
