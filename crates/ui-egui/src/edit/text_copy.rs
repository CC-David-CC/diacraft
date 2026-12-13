//! Copy and Cut of selected label text (the owner's Q45 (a)).
//!
//! The text box is egui's, and egui does all a person sees of a copy or a cut: it takes the characters selected, and for a cut takes them out of the box, leaves
//! the caret where they were and keeps the change in the box's own undo. What it would put on the system clipboard is plain text. So the window lets egui do
//! that, reads back which characters egui took ([`Watch`]), and puts the engine's offers for those characters there in place of egui's copy: Rich Text Format
//! on a desktop and HTML in a browser, with the plain text beside either, and the value of a field the selection covers (`system_clipboard/label_text.rs`).
//!
//! Nothing is sent to the drawing: the offers are read for the text as it will be once the box's change is sent ([`changed_range`]), and a cut is sent with the
//! rest of the edit, as one step of Undo. A new text box is no shape yet and has no formatting to read: its copy stays egui's.
//!
//! **Home > Copy and Cut do the same while characters are selected in the box**. The command does not copy: it asks the box
//! ([`Asked`]), and when the box is next drawn it is handed the event its key sends, so that a press on the ribbon copies or cuts as Ctrl+C or Ctrl+X do.

use std::ops::Range;

use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::{TextOffers, copy_offers, copy_offers_in};
use diacraft_engine::measure::SharedFonts;
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Context, Event, Id, OutputCommand};

use super::text::{changed_range, is_storable, storable};
use crate::app::DiacraftApp;

/// What Home > Copy or Cut asked of the box that is open, until the box is drawn.
#[derive(Clone, Copy)]
pub(super) enum Asked {
    Copy,
    Cut,
}

impl Asked {
    /// Hands the box `field`, before it is drawn, the event its key would send: with the keyboard, which the press on the ribbon may have taken, and with the
    /// characters `selected` in it. egui gathers the selection of a field that lost the keyboard into a caret, so it is set again where it was. → the event, for
    /// the caller to take out of the frame once the box has read it ([`take_back`]).
    pub(super) fn hand_over(self, ctx: &Context, field: Id, selected: Option<(usize, usize)>) -> Event {
        ctx.memory_mut(|m| m.request_focus(field));
        if let Some((from, to)) = selected {
            let mut state = TextEditState::load(ctx, field).unwrap_or_default();
            let kept = state.cursor.char_range().is_some_and(|range| {
                let [a, b] = range.sorted_cursors();
                (a.index.0, b.index.0) == (from, to)
            });
            if !kept {
                state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(from), CCursor::new(to))));
                state.store(ctx, field);
            }
        }
        let event = match self {
            Self::Copy => Event::Copy,
            Self::Cut => Event::Cut,
        };
        ctx.input_mut(|i| i.events.push(event.clone()));
        event
    }
}

/// Takes the event the box was handed ([`Asked::hand_over`]) out of the frame, once the box has read it: it is the box's alone.
pub(super) fn take_back(ctx: &Context, handed: Option<Event>) {
    let Some(handed) = handed else { return };
    ctx.input_mut(|i| {
        if let Some(at) = i.events.iter().rposition(|event| *event == handed) {
            i.events.remove(at);
        }
    });
}

/// A frame in which the box is asked to copy or cut, as the box was before egui handled it.
pub(super) struct Watch {
    /// The box's characters.
    before: String,
    /// How many commands egui's output held.
    commands: usize,
}

/// What egui took from the box in a frame.
pub(super) struct Taken {
    /// The box's characters before it.
    text: String,
    /// The characters of `text` taken.
    from: usize,
    to: usize,
    /// Where egui's output holds the copy it made of them.
    commands: Range<usize>,
}

impl Watch {
    /// A watch of this frame, when it asks the box, which holds `text`, to copy or cut. Made before the box is drawn.
    pub(super) fn of(ctx: &Context, text: &str) -> Option<Watch> {
        let asked = ctx.input(|i| i.events.iter().any(|event| matches!(event, Event::Copy | Event::Cut)));
        asked.then(|| Watch { before: text.to_owned(), commands: ctx.output(|o| o.commands.len()) })
    }

    /// What egui took, from the copy it put on its output, the caret it left and the characters the box holds now (`after`). Read as soon as the box is drawn.
    /// `None` when it took nothing, and when the three do not agree, as after another change to the box in the same frame: egui's own copy stands then.
    pub(super) fn taken(self, ctx: &Context, after: &str, cursor: Option<CCursorRange>) -> Option<Taken> {
        let cursor = cursor?;
        let (copied, end) = ctx.output(|o| {
            let copied = o.commands.get(self.commands..)?.iter().rev().find_map(|command| match command {
                OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })?;
            Some((copied, o.commands.len()))
        })?;
        // A copy leaves the selection as it was; a cut leaves the caret where what it took began.
        let (from, to) = if after == self.before {
            let [from, to] = cursor.sorted_cursors();
            (from.index.0, to.index.0)
        } else {
            let at = cursor.primary.index.0;
            (at, at.checked_add(copied.chars().count())?)
        };
        agrees(&self.before, after, &copied, from, to).then_some(Taken { text: self.before, from, to, commands: self.commands..end })
    }
}

/// Whether `copied` is the characters `from..to` of `before`, and `after` is `before` as it was (a copy) or without them (a cut).
fn agrees(before: &str, after: &str, copied: &str, from: usize, to: usize) -> bool {
    let range = before.chars().skip(from).take(to.saturating_sub(from));
    range.eq(copied.chars()) && (before == after || before.chars().take(from).chain(before.chars().skip(to)).eq(after.chars()))
}

/// Where character `at` of the box's `text` is among the characters the drawing stores, which a character the drawing drops is not among.
fn stored_place(text: &str, at: usize) -> usize {
    text.chars().take(at).filter(|c| is_storable(*c)).count()
}

impl DiacraftApp {
    /// Whether characters are selected in the text box that is open: Copy and Cut act on them.
    pub(crate) fn text_selected_in_the_box(&self) -> bool {
        self.edited_text_selection().is_some_and(|(from, to)| from < to)
    }

    /// Asks the open box to copy the characters selected in it, or with `cut` to cut them, when it is next drawn: in the same frame for a press on the ribbon,
    /// which is drawn first. `false`, and nothing asked, when no characters are selected in a box.
    pub(crate) fn ask_the_box_to_copy(&mut self, cut: bool) -> bool {
        if !self.text_selected_in_the_box() {
            return false;
        }
        let Some(editing) = self.ui.edit.text.as_mut() else { return false };
        editing.asked = Some(if cut { Asked::Cut } else { Asked::Copy });
        true
    }

    /// Puts on the system clipboard the engine's offers for what egui took from the box of a shape, and takes back the plain copy egui made. When the engine
    /// cannot read the shape's text, egui's copy stands.
    pub(super) fn copy_label_text(&mut self, ctx: &Context, taken: &Taken) {
        let Some(offers) = self.label_offers(taken) else { return };
        let mut at = 0_usize;
        ctx.output_mut(|o| {
            o.commands.retain(|command| {
                let of_the_box = taken.commands.contains(&at);
                at = at.saturating_add(1);
                !(of_the_box && matches!(command, OutputCommand::CopyText(_)))
            });
        });
        if !offers.notes.is_empty() {
            self.set_notice(&offers.notes.join("; "));
        }
        self.queue_label_copy(offers);
    }

    /// The engine's offers for what egui took, read for the text as it will be once what was typed is sent. `None` for a new box, and when the engine cannot
    /// read it.
    fn label_offers(&self, taken: &Taken) -> Option<TextOffers> {
        let editing = self.ui.edit.text.as_ref().filter(|editing| editing.new.is_none())?;
        let doc = self.session.document()?;
        let (page, id) = (editing.page, editing.id);
        let view = shown_text_view(doc, page, id)?;
        let sent = changed_range(&view.chars, &storable(&taken.text));
        let edit = sent.as_ref().map(|(start, end, text)| (*start, *end, text.as_str()));
        let (start, end) = (stored_place(&taken.text, taken.from), stored_place(&taken.text, taken.to));
        let offers = match self.ui.format.shared.as_ref().and_then(SharedFonts::try_get) {
            Some(fonts) => copy_offers_in(doc, page, id, edit, start, end, &fonts),
            None => copy_offers(doc, page, id, edit, start, end),
        };
        offers.map_err(|problem| log::warn!("the rich text of a label was not copied: {}", problem.message)).ok()
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Where a character of a box of a shape is among those a drawing stores, on short texts of letters of one and of two
    //! bytes and characters a drawing does not store.
    //!
    //! **Not proved here:** `agrees` (texts of symbolic letters of one and two bytes ran out of 20 GB even with the text before concrete). Its unit tests hold it.
    use super::*;

    /// `stored_place` for every place from 0 to 4 in a text of three characters (letters of one and two bytes, a carriage return, a control, U+FFFE): the count of characters before the place that a drawing stores; never down
    /// from one place to the next; never past the count of characters stored. One harness for each text (`stored` says which of its characters a drawing stores): a
    /// text of symbolic characters ran past 300 s.
    macro_rules! places {
        ($name:ident, $text:literal, $stored:expr) => {
            #[kani::proof]
            #[kani::unwind(8)]
            fn $name() {
                let stored: [bool; 3] = $stored;
                let at: usize = kani::any();
                kani::assume(at <= 4);
                let got = stored_place($text, at);
                let before = stored.iter().take(at).filter(|&&kept| kept).count();
                assert!(got == before);
                assert!(got <= stored_place($text, at + 1));
                assert!(got <= storable($text).chars().count());
                kani::cover!(at == 3, "the place at the text's end");
            }
        };
    }

    places!(a_place_counts_the_letters_before_it_and_not_a_carriage_return, "a\ré", [true, false, true]);
    places!(a_place_counts_the_letters_before_it_and_not_a_control_or_u_fffe, "\u{1}é\u{fffe}", [false, true, false]);
    places!(a_place_counts_nothing_before_it_in_a_text_a_drawing_drops, "\r\u{1}\u{fffe}", [false, false, false]);
    places!(a_place_counts_every_character_before_it_in_a_text_a_drawing_stores, "aéa", [true, true, true]);
}
