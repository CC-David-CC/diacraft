//! A shape's label as a draw.io cell holds it: its `value` and the style keys of its format and its text block (M-OUT-TEXT, S-W4),
//! shared by Copy as draw.io Diagram and Save As.
//!
//! The text is the one the renderer reads: the parts of the shape's text, its own or its master's, with the `Character`, `Paragraph` and `Tabs` rows that the
//! markers name. A line feed ends a paragraph and U+2028 ends a line within one.
//!
//! * **Plain or HTML**: plain when the label is one paragraph in one format with no bullet, no script and no field that is not a placeholder; else HTML by S-W4, each run saying only what
//!   the cell's own keys do not.
//! * **The cell's keys** are the first run's and the first paragraph's, with `fontStyle` holding only the bits every run has.
//! * **The text block**: the margins, the background, the four places outside the box, a quarter turn, the direction and `HideText`. Another block of a two-dimensional shape that
//!   stands level in the box (moved, or of another size: an ellipse's) is written as the margins that leave the same room for the text in the box, a side that stands out past the box
//!   a negative one. A block turned against its box, or turned a quarter and not of the box's size, has no form: it keeps its text in the box and is counted. A one-dimensional
//!   shape's block is the connector pass's to place, and its label does not wrap.
//! * **Formats with no place** are counted once for a label; so are **fields** that have no placeholder, one for each.
//!
//! **Budgets.** The walk of the parts is linear, the format of a row is read once whatever the number of runs that name it, and the `Tabs` section is merged once for a label.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, RowKey, SectionKey, ShapeRef, SheetRef, TextPart, lang};
use diacraft_mxfile::write::number;
use diacraft_mxfile::write_html::{Align, Paragraph, Run, Script, html_label, placeholder_text};
use diacraft_render::with_face_reader;

use super::data::PropNames;
use super::shape::{Node, paint_at};
use super::{MAX_ROWS, PX};
use crate::draw::read::{Pose, Reader};
use crate::draw::{shown_parts_with, text_block_in_frame};
use crate::drawiofile::Written;
use crate::shown;

/// The longest a case of the summary is, in characters.
const CASE_CHARS: usize = 120;

/// The hanging form a bulleted paragraph is given (`IndLeft`, `IndFirst`, in inches): the bullet's own, which draw.io's list has of its own.
const BULLET_HANG: (f64, f64) = (0.25, -0.25);

/// The line spacing a paragraph has when no cell says otherwise (`SpLine`, 120 percent of the size).
const LINE_SPACING: f64 = -1.2;

/// The face a run whose `Font` is 0 or empty is written with: the default face,
/// Calibri, which the open Carlito stands in for where the machine has no Calibri. A draw.io file that names no face draws the label
/// in Helvetica, which is wider, so a label that fits in DiaCraft can wrap in draw.io.
const DEFAULT_FACE: &str = "Calibri";

/// A shape's label.
pub(super) struct Label {
    /// The `value` (plain text, or HTML by S-W4 before W-R10's escaping).
    pub value: String,
    pub html: bool,
    /// Whether the label's fields are written as placeholders. The wrapper is given the same by [`has_placeholders`].
    #[allow(dead_code, reason = "the wrapper asks has_placeholders, before the label is made")]
    pub placeholders: bool,
    /// The text keys, in order: `html` first when set.
    pub style: Vec<(&'static str, String)>,
}

/// The label of the shape of `node` and its keys. `props` is the name each `Prop` row was written under, for the placeholders.
pub(super) fn label(reader: &Reader<'_>, node: &Node, props: &PropNames, one_d: bool, written: &mut Written) -> Label {
    let at = node.at();
    let sheet = node.sheet();
    let case = case_of(reader, at);
    let text = read_text(reader, at, props);
    for _ in 0..text.fields_as_text {
        let case = case.clone();
        written.note("drawio_write_field_as_text", || case);
    }
    // The format of each row the text names, read once.
    let char_rows: Vec<u32> = text.char_rows();
    let looks = char_looks(reader, at, &char_rows);
    let first_char = text.first_char_row();
    let cell_look = looks.get(&first_char).cloned().unwrap_or_default();
    let stops = rows_with_stops(reader, &sheet);
    let paras: HashMap<(u32, u32), ParaLook> =
        text.paragraph_keys().into_iter().map(|(pp, tp)| ((pp, tp), para_look(reader, &sheet, pp, stops.contains(&tp)))).collect();
    let first_line = text.lines.first();
    let first_para =
        first_line.and_then(|line| paras.get(&(line.pp, line.tp))).cloned().unwrap_or_else(|| para_look(reader, &sheet, 0, stops.contains(&0)));
    // The bits every run has.
    let bits = text
        .lines
        .iter()
        .flat_map(|line| line.segments.iter())
        .map(|segment| looks.get(&segment.cp).map_or(0, |look| look.bits))
        .fold(None, |all: Option<u32>, bits| Some(all.map_or(bits, |all| all & bits)))
        .unwrap_or(cell_look.bits);

    let cell_align = cell_align(first_para.halign);
    // Line breaks with no characters are text, written; but nothing shows, so nothing of it is counted as lost.
    let empty = text.is_empty();
    let blank = text.is_blank();
    let plain = !empty && text.is_plain(&looks, &paras, cell_align);
    let value = if empty {
        String::new()
    } else if plain {
        text.plain_value()
    } else {
        html_label(&paragraphs(&text, &looks, &paras, &cell_look, bits, cell_align))
    };
    let html = !empty && !plain;

    let mut block = block_of(reader, node, &sheet, one_d);
    // A shape with no text has nothing to place.
    if blank {
        block.inset = None;
    }
    if !blank && (block.lost || text.lost_formats(&looks, &paras, &cell_look)) {
        let case = case.clone();
        written.note("drawio_write_text_format_dropped", || case);
    }

    let mut style: Vec<(&'static str, String)> = Vec::new();
    if html {
        style.push(("html", "1".to_owned()));
    }
    cell_keys(&mut style, &cell_look, bits, &block, &first_para, one_d);
    if !blank && !one_d && !block.hidden && block.moved {
        written.note("drawio_write_text_moved", || case);
    }
    Label { value, html, placeholders: text.placeholders, style }
}

/// Whether the label of the shape at `at` has a field that is written as a placeholder: the wrapper's `placeholders="1"`.
pub(super) fn has_placeholders(reader: &Reader<'_>, at: &ShapeRef, props: &PropNames) -> bool {
    shown_parts_with(reader.resolver(), at)
        .iter()
        .any(|part| matches!(part, TextPart::Fld { ix, .. } if placeholder_of(reader, &SheetRef::Shape(at.clone()), *ix, props).is_some()))
}

/// What names a shape in the summary: its name, or `Sheet.<ID>`.
pub(super) fn case_of(reader: &Reader<'_>, at: &ShapeRef) -> String {
    let Some(shape) = reader.resolver().shape(at) else { return String::new() };
    let name = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()));
    name.map_or_else(|| format!("Sheet.{}", shape.id), |n| shown(n, CASE_CHARS))
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- the text

/// A stretch of one paragraph, in one `Character` row: characters, or a placeholder.
struct Segment {
    cp: u32,
    piece: Piece,
}

enum Piece {
    /// Characters, with U+2028 where a line ends within a paragraph.
    Text(String),
    /// A field written as its placeholder: the name between the percent signs.
    Placeholder(String),
}

/// A paragraph: the rows of `Paragraph` and `Tabs` in force at its first character.
struct Line {
    pp: u32,
    tp: u32,
    segments: Vec<Segment>,
}

struct Parsed {
    lines: Vec<Line>,
    placeholders: bool,
    /// The fields that are written as the text they show.
    fields_as_text: usize,
}

/// The parts of a shape's text, as paragraphs.
fn read_text(reader: &Reader<'_>, at: &ShapeRef, props: &PropNames) -> Parsed {
    let sheet = SheetRef::Shape(at.clone());
    let parts = shown_parts_with(reader.resolver(), at);
    let mut names: HashMap<u32, Option<String>> = HashMap::new();
    let (mut cp, mut pp, mut tp) = (0u32, 0u32, 0u32);
    let mut builder = Builder { lines: Vec::new(), segments: Vec::new(), rows: None };
    let mut placeholders = false;
    let mut fields_as_text = 0usize;
    for part in parts.iter() {
        match part {
            TextPart::Cp(ix) => cp = *ix,
            TextPart::Pp(ix) => pp = *ix,
            TextPart::Tp(ix) => tp = *ix,
            TextPart::Chars(chars) => builder.chars(chars, cp, (pp, tp)),
            TextPart::Fld { ix, text } => {
                let name = names.entry(*ix).or_insert_with(|| placeholder_of(reader, &sheet, *ix, props)).clone();
                match name {
                    Some(name) => {
                        placeholders = true;
                        builder.push(cp, (pp, tp), Piece::Placeholder(name));
                    }
                    None => {
                        fields_as_text = fields_as_text.saturating_add(1);
                        builder.chars(text, cp, (pp, tp));
                    }
                }
            }
            _ => {}
        }
    }
    Parsed { lines: builder.finish((pp, tp)), placeholders, fields_as_text }
}

struct Builder {
    lines: Vec<Line>,
    segments: Vec<Segment>,
    /// The rows in force at the paragraph's first character.
    rows: Option<(u32, u32)>,
}

impl Builder {
    fn push(&mut self, cp: u32, rows: (u32, u32), piece: Piece) {
        self.rows.get_or_insert(rows);
        self.segments.push(Segment { cp, piece });
    }

    /// Characters: a line feed ends a paragraph, `\r\n` and `\r` read as one.
    fn chars(&mut self, chars: &str, cp: u32, rows: (u32, u32)) {
        let text = chars.replace("\r\n", "\n").replace('\r', "\n");
        for (n, piece) in text.split('\n').enumerate() {
            if n > 0 {
                self.end(rows);
            }
            if !piece.is_empty() {
                self.push(cp, rows, Piece::Text(piece.to_owned()));
            }
        }
    }

    fn end(&mut self, rows: (u32, u32)) {
        let (pp, tp) = self.rows.take().unwrap_or(rows);
        self.lines.push(Line { pp, tp, segments: std::mem::take(&mut self.segments) });
    }

    fn finish(mut self, rows: (u32, u32)) -> Vec<Line> {
        self.end(rows);
        self.lines
    }
}

impl Parsed {
    /// There is no text: no character and no line break.
    fn is_empty(&self) -> bool {
        self.lines.len() <= 1 && self.is_blank()
    }

    /// No character is shown at all; line breaks alone still make the text.
    fn is_blank(&self) -> bool {
        self.lines.iter().all(|line| line.segments.is_empty())
    }

    fn first_char_row(&self) -> u32 {
        self.lines.iter().find_map(|line| line.segments.first()).map_or(0, |segment| segment.cp)
    }

    /// Every `Character` row the text names, each once.
    fn char_rows(&self) -> Vec<u32> {
        let mut seen = HashSet::new();
        let mut rows: Vec<u32> =
            self.lines.iter().flat_map(|line| line.segments.iter()).map(|segment| segment.cp).filter(|cp| seen.insert(*cp)).collect();
        if rows.is_empty() {
            rows.push(0);
        }
        rows
    }

    /// Every pair of `Paragraph` and `Tabs` rows the text names, each once.
    fn paragraph_keys(&self) -> Vec<(u32, u32)> {
        let mut seen = HashSet::new();
        self.lines.iter().map(|line| (line.pp, line.tp)).filter(|key| seen.insert(*key)).collect()
    }

    /// Whether the label is plain: one paragraph in one format, no bullet, no script, no justified line and no field that is not a placeholder.
    fn is_plain(&self, looks: &HashMap<u32, CharLook>, paras: &HashMap<(u32, u32), ParaLook>, cell_align: &str) -> bool {
        let [line] = self.lines.as_slice() else { return false };
        if self.fields_as_text > 0 {
            return false;
        }
        let para = paras.get(&(line.pp, line.tp));
        if para.is_some_and(|para| para.bullet || paragraph_align(para.halign, cell_align).is_some()) {
            return false;
        }
        let mut first: Option<&CharLook> = None;
        line.segments.iter().all(|segment| {
            let Some(look) = looks.get(&segment.cp) else { return true };
            let held = first.get_or_insert(look);
            look.script == Script::Normal && look.same_written(held)
        })
    }

    fn plain_value(&self) -> String {
        let Some(line) = self.lines.first() else { return String::new() };
        let parts: Vec<Result<String, String>> = line
            .segments
            .iter()
            .map(|segment| match &segment.piece {
                Piece::Text(text) => Ok(text.replace('\u{2028}', "\n")),
                Piece::Placeholder(name) => Err(name.clone()),
            })
            .collect();
        if self.placeholders { placeholder_text(&parts) } else { parts.into_iter().map(|p| p.unwrap_or_default()).collect() }
    }

    /// The characters of a segment as a run's: `%` doubled and a placeholder written, when the label has placeholders.
    fn run_text(&self, piece: &Piece) -> String {
        match piece {
            Piece::Text(text) => {
                let text = text.replace('\u{2028}', "\n");
                if self.placeholders { placeholder_text(&[Ok(text)]) } else { text }
            }
            Piece::Placeholder(name) => placeholder_text(&[Err(name.clone())]),
        }
    }

    /// Whether a run or a paragraph has a format the file has no place for.
    fn lost_formats(&self, looks: &HashMap<u32, CharLook>, paras: &HashMap<(u32, u32), ParaLook>, cell: &CharLook) -> bool {
        let first_flags = self.lines.first().and_then(|line| paras.get(&(line.pp, line.tp))).map_or(0, |para| para.flags);
        self.lines.iter().any(|line| {
            let para = paras.get(&(line.pp, line.tp));
            para.is_some_and(|para| para.lost || (!line.segments.is_empty() && para.flags != first_flags))
                || line.segments.iter().any(|segment| looks.get(&segment.cp).is_some_and(|look| look.lost || look.opacity != cell.opacity))
        })
    }
}

/// The name between the percent signs of a placeholder for the field `ix` of `sheet`: a property of the shape itself, or one of draw.io's page and file names.
fn placeholder_of(reader: &Reader<'_>, sheet: &SheetRef, ix: u32, props: &PropNames) -> Option<String> {
    let addr = CellAddr::in_row("Field", None, RowKey::Ix(ix), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    let formula = found.formula.cell.and_then(|cell| cell.formula.text())?.trim();
    let formula = formula.strip_prefix('=').unwrap_or(formula).trim();
    let called: String = formula.chars().filter(|c| !c.is_whitespace()).collect();
    for (function, name) in [("PAGENAME()", "page"), ("PAGENUMBER()", "pagenumber"), ("PAGECOUNT()", "pagecount"), ("FILENAME()", "filename")] {
        if called.eq_ignore_ascii_case(function) {
            // A property of that name takes the placeholder, so the field is then its text.
            return (!props.0.values().any(|written| written == name)).then(|| name.to_owned());
        }
    }
    let rest = formula.get(..5).filter(|head| head.eq_ignore_ascii_case("Prop.")).and_then(|_| formula.get(5..))?;
    let row = rest.len().checked_sub(6).and_then(|at| rest.get(at..)).filter(|tail| tail.eq_ignore_ascii_case(".Value"));
    let row = row.map_or(rest, |tail| rest.get(..rest.len() - tail.len()).unwrap_or(rest));
    props.name_of(row)
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- formats

/// What a `Character` row says that a draw.io file has a place for, and whether it says something else.
#[derive(Clone, Debug, Default, PartialEq)]
struct CharLook {
    font: Option<String>,
    /// The size in px, rounded as it is written.
    px: Option<String>,
    colour: Option<String>,
    /// The text's opacity in percent, 100 when it is not transparent.
    opacity: u32,
    /// Bold 1, italic 2, underline 4, strikethrough 8.
    bits: u32,
    script: Script,
    /// The row has a format the file has no place for.
    lost: bool,
}

impl CharLook {
    /// Whether two runs are written the same.
    fn same_written(&self, other: &CharLook) -> bool {
        (&self.font, &self.px, &self.colour, self.bits, self.script) == (&other.font, &other.px, &other.colour, other.bits, other.script)
    }
}

/// A number cell of `sheet` as the picture reads it: the shape's own and its master's, the root style's for a shape that finds none, a formula with no saved value worked out.
fn number_at(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
    let resolver = reader.resolver();
    let found = resolver.resolve(sheet, addr)?;
    if reader.worked().needs_working_out(sheet, addr, &found) {
        return reader.worked().number_of(sheet, addr, &found);
    }
    let found = resolver.root_standin(sheet, addr, &found).unwrap_or(found);
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).filter(|n| n.is_finite())
}

fn row_addr(section: &str, ix: u32, name: &str) -> CellAddr {
    CellAddr::in_row(section, None, RowKey::Ix(ix), name)
}

/// The looks of the `Character` rows `rows` of the shape at `at`.
fn char_looks(reader: &Reader<'_>, at: &ShapeRef, rows: &[u32]) -> HashMap<u32, CharLook> {
    let sheet = SheetRef::Shape(at.clone());
    // The face is read by the renderer's own function, as the window's Font box does.
    let fonts: Vec<Option<String>> = with_face_reader(reader.doc(), |faces| rows.iter().map(|ix| faces.named_font(at, *ix)).collect());
    let mut document_language = None;
    rows.iter()
        .zip(fonts)
        .map(|(ix, font)| {
            let ix = *ix;
            // A `Font` of 0 or empty names no face: the run is drawn in the default face, so the file says that face.
            let font = font.or_else(|| Some(DEFAULT_FACE.to_owned()));
            let n = |name: &str| number_at(reader, &sheet, &row_addr("Character", ix, name));
            let size = n("Size").filter(|size| *size > 0.0);
            // draw.io's own range of sizes.
            let px = size.map(|size| number((size * PX).clamp(1.0, 500.0)));
            let style = n("Style").filter(|v| (0.0..256.0).contains(v)).map_or(0, |v| v as u32);
            let strike = n("Strikethru").is_some_and(|v| v != 0.0);
            let bits = (style & 7) | if strike { 8 } else { 0 };
            let script = match n("Pos").map(|v| v as i64) {
                Some(1) => Script::Super,
                Some(2) => Script::Sub,
                _ => Script::Normal,
            };
            let trans = n("ColorTrans").unwrap_or(0.0).clamp(0.0, 1.0);
            let opacity = (100.0 * (1.0 - trans)).round() as u32;
            let language = lang::saved_value(reader.resolver(), &sheet, &row_addr("Character", ix, "LangID")).is_some_and(|value| {
                let document = document_language.get_or_insert_with(|| lang::document_language(reader.doc(), None));
                let run = lang::shaping_tag(Some(value), document);
                !run.is_empty() && run != lang::shaping_tag(None, document)
            });
            let lost = language
                || style & 8 != 0
                || n("Case").is_some_and(|v| v != 0.0)
                || n("Letterspace").is_some_and(|v| v != 0.0)
                || n("FontScale").is_some_and(|v| v != 0.0 && (v - 1.0).abs() > 1e-9)
                || ["DblUnderline", "Overline", "DoubleStrikethrough"].iter().any(|name| n(name).is_some_and(|v| v != 0.0));
            let colour = colour_of(reader, &sheet, &row_addr("Character", ix, "Color"));
            (ix, CharLook { font, px, colour, opacity, bits, script, lost })
        })
        .collect()
}

/// The colour a cell holds as `#RRGGBB`, a theme's too, and the root style's for a shape that finds none.
fn colour_of(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    paint_at(reader, sheet, addr).or_else(|| {
        let found = reader.resolver().resolve(sheet, addr)?;
        reader.resolver().root_standin(sheet, addr, &found)?;
        paint_at(reader, &SheetRef::Style(0), addr)
    })
}

/// What a `Paragraph` row and its `Tabs` row say.
#[derive(Clone, Debug, Default)]
struct ParaLook {
    /// `HorzAlign`: 0 left, 1 centre, 2 right, 3 justified, 4 distributed, 6 to 8 as 3.
    halign: u8,
    /// `Flags`: 1 is right to left.
    flags: u8,
    bullet: bool,
    /// A format the file has no place for: an indent, a space, a line spacing, a tab stop or distributed lines.
    lost: bool,
}

/// What the `Paragraph` row `pp` says, and whether the paragraph's `Tabs` row has a stop (`stop`).
fn para_look(reader: &Reader<'_>, sheet: &SheetRef, pp: u32, stop: bool) -> ParaLook {
    let n = |name: &str| number_at(reader, sheet, &row_addr("Paragraph", pp, name));
    let byte = |value: Option<f64>, default: u8| value.map_or(default, |v| v.clamp(0.0, 255.0) as u8);
    let halign = byte(n("HorzAlign"), 1);
    let flags = u8::from(byte(n("Flags"), 0) == 1);
    let bullet_row = byte(n("Bullet"), 0);
    let marked = || {
        let addr = row_addr("Paragraph", pp, "BulletStr");
        let found = reader.resolver().resolve(sheet, &addr);
        found.and_then(|f| reader.worked().text_of(sheet, &addr, &f)).is_some_and(|text| !text.is_empty() && text != "0")
    };
    let bullet = bullet_row != 0 && (bullet_row <= 7 || marked());
    let distance = |name: &str| n(name).unwrap_or(0.0);
    let (left, first) = (distance("IndLeft"), distance("IndFirst"));
    let hanging = bullet && (left - BULLET_HANG.0).abs() < 1e-9 && (first - BULLET_HANG.1).abs() < 1e-9;
    let indented = !hanging && (left != 0.0 || first != 0.0);
    let lost = indented
        || ["IndRight", "SpBefore", "SpAfter"].iter().any(|name| distance(name) != 0.0)
        || n("SpLine").is_some_and(|v| (v - LINE_SPACING).abs() > 1e-9)
        || stop
        || halign == 4;
    ParaLook { halign, flags, bullet, lost }
}

/// The `Tabs` rows that have a stop, read once for a label: merging the section costs all its rows, and a label may name as many rows as it has paragraphs.
fn rows_with_stops(reader: &Reader<'_>, sheet: &SheetRef) -> HashSet<u32> {
    let Some(Ok(rows)) = reader.resolver().effective_rows_within(sheet, &SectionKey::new("Tabs", None), MAX_ROWS) else { return HashSet::new() };
    rows.iter()
        .filter(|row| row.cells.iter().any(|(name, _)| name.as_str().starts_with("Position")))
        .filter_map(|row| match row.key {
            RowKey::Ix(ix) => Some(ix),
            _ => None,
        })
        .collect()
}

/// `align` of the cell for a first paragraph of `HorzAlign` `halign`: a justified one is `left`, with its own `text-align` on its `div`.
fn cell_align(halign: u8) -> &'static str {
    match halign {
        0 | 3 | 4 | 6..=8 => "left",
        2 => "right",
        _ => "center",
    }
}

/// The `text-align` a paragraph says, when it is not the cell's.
fn paragraph_align(halign: u8, cell: &str) -> Option<Align> {
    let own = match halign {
        0 => Align::Left,
        2 => Align::Right,
        3 | 4 | 6..=8 => Align::Justify,
        _ => Align::Center,
    };
    let word = match own {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
        Align::Justify => "justify",
    };
    (word != cell).then_some(own)
}

/// The paragraphs and runs of the label, each run saying only what differs from the cell's keys.
fn paragraphs(
    text: &Parsed,
    looks: &HashMap<u32, CharLook>,
    paras: &HashMap<(u32, u32), ParaLook>,
    cell: &CharLook,
    bits: u32,
    align: &str,
) -> Vec<Paragraph> {
    text.lines
        .iter()
        .map(|line| {
            let para = paras.get(&(line.pp, line.tp)).cloned().unwrap_or_default();
            let mut runs: Vec<Run> = Vec::new();
            for segment in &line.segments {
                let look = looks.get(&segment.cp).cloned().unwrap_or_default();
                let has = |bit: u32| look.bits & bit != 0 && bits & bit == 0;
                let run = Run {
                    text: text.run_text(&segment.piece),
                    font: look.font.clone().filter(|font| Some(font) != cell.font.as_ref()),
                    size_px: look.px.as_ref().filter(|px| Some(*px) != cell.px.as_ref()).and_then(|px| px.parse().ok()),
                    colour: look.colour.clone().filter(|colour| Some(colour) != cell.colour.as_ref()),
                    bold: has(1),
                    italic: has(2),
                    underline: has(4),
                    strike: has(8),
                    script: look.script,
                };
                match runs.last_mut() {
                    Some(last) if same_format(last, &run) => last.text.push_str(&run.text),
                    _ => runs.push(run),
                }
            }
            Paragraph { align: paragraph_align(para.halign, align), bullet: para.bullet, runs }
        })
        .collect()
}

fn same_format(a: &Run, b: &Run) -> bool {
    (&a.font, a.size_px, &a.colour, a.bold, a.italic, a.underline, a.strike, a.script)
        == (&b.font, b.size_px, &b.colour, b.bold, b.italic, b.underline, b.strike, b.script)
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- the block and the keys

/// What the text block of a shape says.
#[derive(Default)]
struct Block {
    /// `verticalLabelPosition` and `labelPosition`, and the alignments they set, for a block outside the box.
    outside: Option<(&'static str, &'static str, &'static str)>,
    /// The block is outside the box and wider than it: a label as wide as its text, which the file says does not wrap (`whiteSpace=nowrap`), as the reader makes a label outside its box
    /// that does not wrap.
    unwrapped: bool,
    quarter: bool,
    /// The block is somewhere, or of a size, the file cannot say.
    moved: bool,
    /// How far inside the box each side of a block that stands elsewhere in it is, left, right, top and bottom in px (negative past the box).
    inset: Option<[f64; 4]>,
    hidden: bool,
    /// `LeftMargin`, `RightMargin`, `TopMargin` and `BottomMargin` in px.
    margins: [f64; 4],
    background: Option<String>,
    /// The vertical alignment: `top`, `middle` or `bottom`.
    valign: &'static str,
    /// A format of the block the file has no place for.
    lost: bool,
}

fn block_of(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, one_d: bool) -> Block {
    let n = |name: &str| number_at(reader, sheet, &CellAddr::direct(name));
    let valign = match n("VerticalAlign").map_or(1, |v| v as i64) {
        1 => "middle",
        2 => "bottom",
        _ => "top",
    };
    let margins = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].map(|name| n(name).unwrap_or(0.0).max(0.0) * PX);
    let background = background_of(reader, sheet);
    let angle = node.label_turn(reader, sheet);
    let quarter = (angle - std::f64::consts::FRAC_PI_2).abs() < 1e-4 || (angle - 3.0 * std::f64::consts::FRAC_PI_2).abs() < 1e-4;
    let level = angle.min(std::f64::consts::TAU - angle) < 1e-4;
    let mut block = Block {
        hidden: n("HideText").is_some_and(|v| v != 0.0),
        margins,
        // A vertical text and a see-through background have no place in the file.
        lost: n("TextDirection").is_some_and(|v| v != 0.0) || background.is_some() && n("TextBkgndTrans").is_some_and(|v| v > 0.0),
        background,
        valign,
        quarter,
        ..Block::default()
    };
    if !one_d {
        if level || quarter {
            place(reader, node, sheet, &mut block);
        } else {
            block.moved = true;
        }
    }
    block
}

/// Where the block of a two-dimensional shape is: in the box, in one of the four places outside it (as high as the box and as wide as it, or wider: a label as wide as its text that the
/// reader put there, which is written with no wrap), level in the box somewhere else or of another size (the margins say it), or anywhere else, which is counted. The block is looked at as the cell's box stands on the page, turned back by the shape's turn: the box a draw.io cell's label is laid out in, which a
/// flip does not mirror.
fn place(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, block: &mut Block) {
    let (w, h) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    // The block's frame takes the flips of the shape and its groups together, as the picture's text does.
    let (flip_x, flip_y) = node.frame_flips(reader);
    let frame = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x, flip_y };
    let centre = node.to_page(reader, (w / 2.0, h / 2.0));
    let (sin, cos) = node.turn(reader).sin_cos();
    let corners = text_block_in_frame(reader.resolver(), reader.worked(), sheet, &frame, (false, false)).map(|p| {
        let (x, y) = node.to_page(reader, p);
        let (dx, dy) = (x - centre.0, y - centre.1);
        (dx * cos + dy * sin, dy * cos - dx * sin)
    });
    // The block stands level in the box or on its side, so its corners are its edges.
    let [x0, y0, x1, y1] = corners.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[x0, y0, x1, y1], p| {
        [x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1)]
    });
    // The cell's box is the frame's with its sides swapped when `direction` turns it a quarter.
    let (w, h) = if node.swaps_sides() { (h.abs(), w.abs()) } else { (w.abs(), h.abs()) };
    let tol = 1e-4 + 1e-9 * w.max(h);
    let near = |a: f64, b: f64| (a - b).abs() <= tol;
    let (across, down) = (x1 - x0, y1 - y0);
    if !(across.is_finite() && down.is_finite() && across > tol && down > tol) {
        block.moved = true;
        return;
    }
    // A block as high as the box and as wide as the box or wider (a label as wide as its text, which the reader makes where a label outside its box does not wrap).
    let wide = across > w + tol;
    if near(down, h) && (near(across, w) || wide && !block.quarter) {
        let middle = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let at = |x: f64, y: f64| near(middle.0, w * x) && near(middle.1, h * y);
        if !wide && at(0.0, 0.0) {
            return;
        }
        let outside = [
            ((0.0, -1.0), ("verticalLabelPosition", "bottom", "top")),
            ((0.0, 1.0), ("verticalLabelPosition", "top", "bottom")),
            ((-1.0, 0.0), ("labelPosition", "left", "right")),
            ((1.0, 0.0), ("labelPosition", "right", "left")),
        ];
        if let Some((_, keys)) = outside.into_iter().find(|((x, y), _)| at(*x, *y)) {
            block.outside = Some(keys);
            block.unwrapped = wide;
            return;
        }
    }
    // A block turned a quarter is written only where it fills the box or one of those places: how an editor takes margins of a turned label is not said.
    if block.quarter {
        block.moved = true;
        return;
    }
    block.inset = Some([x0 + w / 2.0, w / 2.0 - x1, h / 2.0 - y1, y0 + h / 2.0].map(|side| side * PX));
}

/// The colour of the block's background (`TextBkgnd`), as the renderer reads it: a `#RRGGBB`, or a colour of the drawing's table one less than the number; 0 and 255 are none.
fn background_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<String> {
    let addr = CellAddr::direct("TextBkgnd");
    let resolver = reader.resolver();
    let found = resolver.resolve(sheet, &addr)?;
    let found = if found.value.cell.is_none() && !found.holds_unsaved_formula() { resolver.root_standin(sheet, &addr, &found)? } else { found };
    let value = found
        .value
        .cell
        .and_then(|cell| cell.value.as_ref())
        .filter(|_| !reader.worked().needs_working_out(sheet, &addr, &found) && !found.reads_theme());
    let read = match value {
        Some(value) => {
            let text = value.text();
            if text.starts_with('#') {
                return diacraft_color::Rgba::from_hex(text).map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b));
            }
            value.number()
        }
        None => match diacraft_render::read_cell(reader.doc(), sheet, &addr) {
            diacraft_render::CellValue::Color(c) => return Some(format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)),
            diacraft_render::CellValue::Num(n) => Some(n),
            _ => None,
        },
    };
    let n = read.filter(|n| n.is_finite() && *n != 0.0 && *n != 255.0 && (1.0..1.0e9).contains(n))?;
    reader.doc().color(n.round() as i64 - 1).map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
}

/// The keys of the cell, in the order.
fn cell_keys(style: &mut Vec<(&'static str, String)>, look: &CharLook, bits: u32, block: &Block, para: &ParaLook, one_d: bool) {
    if let Some(font) = &look.font {
        style.push(("fontFamily", font.clone()));
    }
    if let Some(px) = &look.px {
        style.push(("fontSize", px.clone()));
    }
    if let Some(colour) = &look.colour {
        style.push(("fontColor", colour.clone()));
    }
    if look.opacity < 100 {
        style.push(("textOpacity", look.opacity.to_string()));
    }
    if bits != 0 {
        style.push(("fontStyle", bits.to_string()));
    }
    let mut align = cell_align(para.halign);
    let mut valign = block.valign;
    if let Some((key, _, opposite)) = block.outside {
        if key == "labelPosition" {
            align = opposite;
        } else {
            valign = opposite;
        }
    }
    style.push(("align", align.to_owned()));
    style.push(("verticalAlign", valign.to_owned()));
    // A connector's label gets no width, and does not wrap.
    if !one_d {
        // A label outside its box that is as wide as its text does not wrap, as the file it was read from said (a wrap would break it at the box's width).
        style.push(("whiteSpace", (if block.unwrapped { "nowrap" } else { "wrap" }).to_owned()));
    }
    style.push(("spacing", "0".to_owned()));
    let inset = block.inset.unwrap_or_default();
    for ((key, margin), inset) in ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"].into_iter().zip(block.margins).zip(inset) {
        style.push((key, number(margin + inset)));
    }
    style.push(("labelBackgroundColor", block.background.clone().unwrap_or_else(|| "none".to_owned())));
    if let Some((key, side, _)) = block.outside {
        style.push((key, side.to_owned()));
    }
    if block.quarter {
        style.push(("horizontal", "0".to_owned()));
    }
    if para.flags == 1 {
        style.push(("textDirection", "rtl".to_owned()));
    }
    if block.hidden {
        style.push(("noLabel", "1".to_owned()));
    }
}
