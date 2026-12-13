//! Print-only labels, laid out with the same fonts and glyph rendering as drawing text.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_doc::print_header_footer::PrintHeaderFooter;
use diacraft_text::{BlockFormat, CharFormat, ParaFormat, Run, style};
use kurbo::{Affine, Rect, Shape};

use super::{JobPlan, Sheet};
use crate::frame::Frame;
use crate::read::Cx;
use crate::skips::{SkipKind, Skips};
use crate::target::{Target, TextSource};
use crate::{Renderer, eval_ctx};

const MAX_EXPANDED_CHARS: usize = 2_048;

/// A snapshot of the source file and the time of this print. The engine is responsible for clock and path access.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrintFields {
    pub file_stem: String,
    /// Includes the leading dot, so the adjacent stem and extension fields give the whole file name.
    pub file_extension: String,
    pub short_date: String,
    pub long_date: String,
    /// `&t`: hours, minutes and seconds.
    pub time: String,
    /// `&T`: hours and minutes.
    pub short_time: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Labels {
    pub(super) settings: PrintHeaderFooter,
    sheets: String,
    fields: PrintFields,
}

/// Leave enough physical room for a line wherever this document prints text, without changing its page cells.
pub(super) fn gutters(doc: &Document) -> [f64; 2] {
    let settings = doc.print_header_footer();
    let [header, footer] = settings.text;
    let [top, bottom] = settings.margins;
    let needed = |row: [String; 3], margin| {
        if row.iter().any(|text| !text.trim().is_empty()) { reserved(margin, settings.font_points) } else { 0.0 }
    };
    [needed(header, top), needed(footer, bottom)]
}

/// The strip a header or footer takes from the paper's edge, in inches: its margin and a line and a half of its font (**ours**).
fn reserved(margin: f64, points: u32) -> f64 {
    margin + f64::from(points) / 72.0 * 1.5
}

impl JobPlan {
    /// Attaches one shared snapshot after the print scope, sheet count and order are final.
    pub fn prepare_header_footer(&mut self, doc: &Document, fields: PrintFields) {
        let settings = doc.print_header_footer();
        let labels = settings
            .text
            .iter()
            .flatten()
            .any(|text| !text.is_empty())
            .then(|| Arc::new(Labels { settings, sheets: self.sheet_count().to_string(), fields }));
        for sheet in self.pages.iter_mut().flat_map(|page| &mut page.sheets) {
            sheet.labels.clone_from(&labels);
        }
    }
}

/// The text of a position with its fields filled in, at most [`MAX_EXPANDED_CHARS`] characters.
fn expand(raw: &str, number: &str, page: &str, labels: &Labels) -> String {
    expand_within(raw, number, page, labels, MAX_EXPANDED_CHARS)
}

/// [`expand`] with the cap `cap`.
fn expand_within(raw: &str, number: &str, page: &str, labels: &Labels, cap: usize) -> String {
    let mut out = String::new();
    fill_within(raw, number, page, labels, cap, |character| out.push(character));
    out
}

/// Hands `emit` the characters of `raw` with its fields filled in, one at a time and at most `cap` of them: [`expand_within`] without the string it
/// builds, so that a proof follows the count and not a buffer of unknown length.
fn fill_within(raw: &str, number: &str, page: &str, labels: &Labels, cap: usize, mut emit: impl FnMut(char)) {
    let mut chars = raw.chars();
    let mut count = 0;
    while let Some(c) = chars.next() {
        if count >= cap {
            break;
        }
        let mut literal = [0; 4];
        let value = if c != '&' {
            c.encode_utf8(&mut literal)
        } else {
            // As the reference prints them ((f)): an ampersand and a character no code names print nothing, and so does an
            // ampersand at the end.
            match chars.next() {
                Some('&') => "&",
                Some('p') => number,
                Some('P') => &labels.sheets,
                Some('n') => page,
                Some('f') => &labels.fields.file_stem,
                Some('e') => &labels.fields.file_extension,
                Some('d') => &labels.fields.short_date,
                Some('D') => &labels.fields.long_date,
                Some('t') => &labels.fields.time,
                Some('T') => &labels.fields.short_time,
                Some(_) | None => "",
            }
        };
        for character in value.chars().take(cap.saturating_sub(count)) {
            emit(character);
            count += 1;
        }
    }
}

impl Renderer {
    /// Paints the sheet's header and footer, after the drawing's clip has been taken off. Never panics: a bug is caught, what it left open on the canvas
    /// is closed, and [`SkipKind::Recovered`] says so, as [`Renderer::draw_onto`] does for a page.
    pub(crate) fn paint_sheet_labels<T: Target>(&mut self, doc: &Document, sheet: &Sheet, canvas: &mut T) -> Skips {
        let mark = canvas.mark();
        match catch_unwind(AssertUnwindSafe(|| self.paint_labels(doc, sheet, canvas))) {
            Ok(skips) => skips,
            Err(_) => {
                canvas.rewind(mark);
                self.caches.clear();
                let mut skips = Skips::default();
                skips.note(SkipKind::Recovered, || "a print header or footer that met a bug".to_owned());
                skips
            }
        }
    }

    /// The slots are in physical sheet inches, not drawing or page coordinates.
    fn paint_labels<T: Target>(&mut self, doc: &Document, sheet: &Sheet, canvas: &mut T) -> Skips {
        let Some(labels) = &sheet.labels else { return Skips::default() };
        let Some(page) = doc.page(sheet.page) else { return Skips::default() };
        let Some(back) = sheet.sheet_to_page() else { return Skips::default() };
        let number = sheet.number.saturating_add(1).to_string();
        let mut eval = eval_ctx();
        let cx = Cx::new(doc, &mut eval);
        let mut frame = Frame::new(&cx, canvas, &self.fonts, &mut self.caches, self.limits);
        frame.clock = self.clock.clone();
        frame.start = frame.clock.now();
        frame.cancel = self.cancel.clone();
        frame.print = true;
        let settings = &labels.settings;
        let char_fmt = Arc::new(CharFormat {
            font: settings.font_family.clone(),
            size: f64::from(settings.font_points) / 72.0,
            color: settings.color,
            style: (u8::from(settings.bold) * style::BOLD) | (u8::from(settings.italic) * style::ITALIC),
            ..CharFormat::default()
        });
        let width = sheet.printable.width() / 3.0;
        for (row, (slots, padding)) in settings.text.iter().zip(settings.margins).enumerate() {
            let (top, bottom) = if row == 0 { (padding, sheet.printable.y0) } else { (sheet.printable.y1, sheet.height - padding) };
            if bottom <= top {
                continue;
            }
            let block = BlockFormat {
                left_margin: 0.0,
                right_margin: 0.0,
                top_margin: 0.0,
                bottom_margin: 0.0,
                height: Some(bottom - top),
                vertical_align: if row == 0 { 0 } else { 2 },
                ..BlockFormat::default()
            };
            for ((x, raw), halign) in [0.0, width, width * 2.0].into_iter().zip(slots).zip([0, 1, 2]) {
                let text = expand(raw, &number, &page.name, labels);
                if text.trim().is_empty() {
                    continue;
                }
                let x = sheet.printable.x0 + x;
                let runs = [Run::new(&text, Arc::clone(&char_fmt), Arc::new(ParaFormat { halign, ..ParaFormat::default() }))];
                let byte_at: Vec<_> = text.char_indices().map(|(i, _)| i).chain(std::iter::once(text.len())).collect();
                let chars = byte_at.len().saturating_sub(1);
                let who = || "print header or footer".to_owned();
                let Some(laid) = frame.lay_out_label(&runs, &block, width, chars) else {
                    let kind = if frame.label_chars.saturating_add(chars) > frame.limits.max_label_chars {
                        SkipKind::TextCharBudget
                    } else {
                        SkipKind::TextBudget
                    };
                    cx.note(kind, who);
                    continue;
                };
                let source = frame.canvas.wants_text().then_some(TextSource { text: &text, byte_at: &byte_at });
                frame.note_text(&laid, &who);
                let clip = back * Rect::new(x, top, x + width, bottom).to_path(0.1);
                let mark = frame.canvas.mark();
                frame.canvas.push_clip(&clip);
                let place = back * Affine::translate((x, bottom)) * Affine::scale_non_uniform(1.0, -1.0);
                frame.paint_laid(&laid, place, source, &who);
                frame.canvas.rewind(mark);
            }
        }
        cx.take_skips()
    }
}

#[cfg(test)]
mod tests;

#[cfg(kani)]
mod kani_proofs;
