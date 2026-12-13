//! Printing: `file.print_preview` says what a print of the drawing would put on paper, and `file.print` writes it as a PDF.
//!
//! The engine has no printer to send a job to: a window does that, with the PDF that `file.print` writes (`crate::print::pdf`). A program that
//! runs `file.print` gets the file the printer would be given, a page for each sheet of paper at the paper's size, with the page's part for that
//! sheet drawn on it. Nothing in the drawing changes.
//!
//! Both take **what to print** as `scope`: `all`, `current` (with `page`), `view` (with
//! `page` and `view`), `selection` (with `page` and `shapes`) or `custom` (with `from` and `to`), read by `print::Pages::from_params`. Neither
//! opens the Print view.

use std::path::Path;

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_doc::print_header_footer::{HeaderFooterEdit, MAX_FACE_CHARS, MAX_FONT_POINTS, MAX_MARGIN, MAX_SLOT_CHARS, PrintHeaderFooter, rgb_hex};
use diacraft_pdf::PrintOptions;
use diacraft_render::Renderer;
use serde_json::{Value, json};

use super::file::is_the_open_drawing;
use super::params::{optional_bool, optional_number, optional_whole};
use super::{CommandSpec, has_document, optional_text, required_text};
use crate::error::{bad, failed, shown};
use crate::file::{save_target, write_target};
use crate::print::{Pages, PrintColor, PrintOrigin, TextMode, describe, failure_words, pdf, plan_with_origin};
use crate::{Result, Session};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "file.print_header_footer",
            "Read Print Header and Footer",
            ["File"],
            None,
            "none",
            has_document,
            header_footer
        ),
        cmd!(
            "file.set_print_header_footer",
            "Edit Print Header and Footer",
            ["File"],
            None,
            "header_left: text, optional, the left text of a printed header (empty clears it, as with the other five texts); \
             header_center: text, optional, the centre header text; \
             header_right: text, optional, the right header text; \
             footer_left: text, optional, the left footer text; \
             footer_center: text, optional, the centre footer text; \
             footer_right: text, optional, the right footer text; \
             header_margin: number, optional, the distance from the top of the paper in inches; \
             footer_margin: number, optional, the distance from the bottom of the paper in inches; \
             font_family: text, optional, the shared font family (empty for the default); \
             font_points: whole number, optional, the shared font size in points; \
             bold: true or false, optional, use the bold face; \
             italic: true or false, optional, use the italic face; \
             color: text, optional, the text colour as #rrggbb",
            has_document,
            set_header_footer
        ),
        cmd!(
            query "file.print_preview",
            "Print Preview",
            ["File"],
            None,
            "page: the ID of one page to look at (every page that prints, when left out, or the page of a scope that names one); \
             scope: what to print, `all` (every page that prints, in file order), `current` (the page `page` names), `view` (the part `view` of the page `page`), `selection` (the shapes `shapes` of the page `page` and nothing else) or `custom` (the pages `from` to `to`), and when it is left out `page` prints that page and no `page` every page; \
             view: the part of the page in view, {left, bottom, right, top}, in inches from the page's lower left corner, cut to the page; \
             shapes: the IDs of the shapes to print, a member of a group printing with its group; \
             from: the first page to print, counted from 1 among the pages that print; \
             to: the last, at most their count",
            has_document,
            preview
        ),
        cmd!(
            "file.print",
            "Print",
            ["File"],
            Some("Cmd+P"),
            "path: where to write what would be printed, a PDF with a page for each sheet of paper (.pdf, in any case); \
             page: the ID of one page to print (every page that prints, when left out, or the page of a scope that names one); \
             text: `text` (the default: letters are text where the font allows it) or `outlines` (every letter as paths); \
             color: `color` (the default: the drawing's colours) or `grayscale` (black and white: every colour as its grey, \
             0.299 red + 0.587 green + 0.114 blue); \
             scope: what to print, `all` (every page that prints, in file order), `current` (the page `page` names), `view` (the part `view` of the page `page`), `selection` (the shapes `shapes` of the page `page` and nothing else) or `custom` (the pages `from` to `to`), and when it is left out `page` prints that page and no `page` every page; \
             view: the part of the page in view, {left, bottom, right, top}, in inches from the page's lower left corner, cut to the page; \
             shapes: the IDs of the shapes to print, a member of a group printing with its group; \
             from: the first page to print, counted from 1 among the pages that print; \
             to: the last, at most their count",
            has_document,
            print
        ),
    ]
}

const SLOT_PARAMS: [[&str; 3]; 2] = [["header_left", "header_center", "header_right"], ["footer_left", "footer_center", "footer_right"]];
const MARGIN_PARAMS: [&str; 2] = ["header_margin", "footer_margin"];

fn header_footer_json(value: PrintHeaderFooter) -> Value {
    let [header, footer] = value.text;
    let [header_margin, footer_margin] = value.margins;
    json!({
        "header": header,
        "footer": footer,
        "header_margin": header_margin,
        "footer_margin": footer_margin,
        "font_family": value.font_family,
        "font_points": value.font_points,
        "bold": value.bold,
        "italic": value.italic,
        "color": rgb_hex(value.color)
    })
}

fn header_footer(s: &mut Session, _: &Value) -> Result<Value> {
    let doc = s.document().ok_or_else(|| failed("file.print_header_footer", "no document open"))?;
    Ok(header_footer_json(doc.print_header_footer()))
}

fn header_footer_text(p: &Value, name: &str, max_chars: usize, cmd: &str) -> Result<Option<String>> {
    let Some(text) = optional_text(p, name, cmd)? else { return Ok(None) };
    if text.chars().take(max_chars + 1).count() > max_chars {
        return Err(bad(cmd, format!("the {name} field can hold at most {max_chars} characters")));
    }
    if text.chars().any(crate::draw::unfit_char) {
        return Err(bad(cmd, format!("the {name} field contains a character not allowed in document XML")));
    }
    Ok(Some(text.to_owned()))
}

fn set_header_footer(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "file.set_print_header_footer";
    let mut edit = HeaderFooterEdit::default();
    for (keys, row) in SLOT_PARAMS.iter().zip(&mut edit.text) {
        for (key, value) in keys.iter().zip(row) {
            *value = header_footer_text(p, key, MAX_SLOT_CHARS, ID)?;
        }
    }
    for (name, value) in MARGIN_PARAMS.into_iter().zip(&mut edit.margins) {
        *value = optional_number(p, name, ID)?;
        if value.is_some_and(|v| !(0.0..=MAX_MARGIN).contains(&v)) {
            return Err(bad(ID, format!("the {name} must be from 0 to {MAX_MARGIN} inches")));
        }
    }
    edit.font_family = header_footer_text(p, "font_family", MAX_FACE_CHARS, ID)?;
    edit.font_points = optional_whole(p, "font_points", ID)?;
    if edit.font_points.is_some_and(|v| !(1..=MAX_FONT_POINTS).contains(&v)) {
        return Err(bad(ID, format!("font_points must be from 1 to {MAX_FONT_POINTS}")));
    }
    edit.bold = optional_bool(p, "bold", ID)?;
    edit.italic = optional_bool(p, "italic", ID)?;
    if let Some(text) = optional_text(p, "color", ID)? {
        edit.color = Some(
            Rgba::from_hex(text).filter(|_| text.len() == 7 && text.starts_with('#')).ok_or_else(|| bad(ID, "color must be written as #rrggbb"))?,
        );
    }
    edit.unit = s.document().map(|doc| crate::draw::drawing_length_code(doc).to_owned());
    s.edit_if("Print header and footer", |doc| {
        let changed = doc.edit_print_header_footer(&edit);
        Ok((header_footer_json(doc.print_header_footer()), changed))
    })
}

/// The pages the params choose: `scope` and its own params.
fn pages_of(p: &Value, cmd: &str) -> Result<Pages> {
    Pages::from_params(p, cmd)
}

/// What a print of the drawing would put on paper → `{sheet_count, pages: [{page: {id, name}, paper: {kind, name, known, width, height},
/// orientation, sheet, printable, page_size, scale, across, down, sheets: [{number, column, row}]}], jobs: [{first, sheets, paper}]}`. Sizes are
/// inches. A print the drawing cannot have (margins that leave no room, a page that takes more sheets than a print may) is an error in words.
fn preview(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "file.print_preview";
    let which = pages_of(p, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let planned = plan_with_origin(doc, which, &PrintOrigin::from_session(s)).map_err(|e| failed(ID, e.to_string()))?;
    Ok(describe(&planned))
}

/// Writes what Print would send to a printer as a PDF at `path`, a page for each sheet of paper. **It changes nothing in the drawing** (it is not an
/// undo step, does not mark the drawing saved and gives it no file), and its path has the rules of an export's: a link is refused unless it leads to
/// the open drawing, which is itself refused, the extension is judged on the file that would be written, and the file is made whole in memory, then
/// put in place so that a failure leaves a file that was there as it was. `color: grayscale` writes every colour as its grey (the Print view's
/// Black and white). → `file.print_preview`'s answer, with `bytes` and `skipped` (what was left out or drawn by a stand-in,
/// `{kind, count, first}`, as `file.export` gives it) added.
fn print(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "file.print";
    if s.in_group() {
        return Err(failed(ID, format!("`{ID}` cannot run inside a batch or other undo group")));
    }
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    print_snapshot(doc, &PrintOrigin::from_session(s), p)
}

/// The file.print operation on a snapshot, also used by the window's print-to-PDF worker.
pub fn print_snapshot(doc: &Document, origin: &PrintOrigin, p: &Value) -> Result<Value> {
    const ID: &str = "file.print";
    let path = Path::new(required_text(p, "path", ID)?);
    let which = pages_of(p, ID)?;
    let text = match optional_text(p, "text", ID)? {
        None | Some("text") => TextMode::AsText,
        Some("outlines") => TextMode::AsOutlines,
        Some(_) => return Err(bad(ID, "`text` must be `text` or `outlines`")),
    };
    let color = match optional_text(p, "color", ID)? {
        None | Some("color") => PrintColor::Color,
        Some("grayscale") => PrintColor::Grayscale,
        Some(_) => return Err(bad(ID, "`color` must be `color` or `grayscale`")),
    };
    let target = save_target(path, origin.source.as_deref()).map_err(|e| failed(ID, format!("the print could not be saved: {e}")))?;
    if target.extension().and_then(|e| e.to_str()).is_none_or(|e| !e.eq_ignore_ascii_case("pdf")) {
        return Err(bad(ID, "the file name must end in .pdf"));
    }
    if is_the_open_drawing(&target, origin.source.as_deref()) {
        return Err(failed(ID, "the print could not be saved: that is the drawing's own file, which a print never writes"));
    }
    let planned = plan_with_origin(doc, which, origin).map_err(|e| failed(ID, e.to_string()))?;
    // The machine's faces first, as the window lays text out, so that a print is set in the faces the person sees.
    let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
    let title = (!doc.title.trim().is_empty()).then(|| doc.title.to_string());
    let options = PrintOptions { text, title, color, ..PrintOptions::default() };
    let printed = pdf(&mut renderer, doc, &planned, 0..planned.sheet_count(), &options).map_err(|e| failed(ID, failure_words(&e)))?;
    write_target(&target, &printed.bytes).map_err(|e| failed(ID, format!("the print could not be saved: {e}")))?;
    let skipped: Vec<Value> =
        printed.skipped.iter().map(|s| json!({ "kind": format!("{:?}", s.kind), "count": s.count, "first": shown(&s.first) })).collect();
    let mut answer = describe(&planned);
    if let Some(map) = answer.as_object_mut() {
        map.insert("bytes".to_owned(), json!(printed.bytes.len()));
        map.insert("skipped".to_owned(), Value::Array(skipped));
    }
    Ok(answer)
}
