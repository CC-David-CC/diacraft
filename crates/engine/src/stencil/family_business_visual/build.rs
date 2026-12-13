//! The finisher of the Business visual stencils: what a master's shape holds besides what the generic build gives it.
//!
//! * Our rule: a master is drawn on the General batch's pen (`family_general::figure`): its own geometry, its connection points and control handles as its spec records them
//!   (M7, M8), its locks (M9) and its members. The figure is the stencil's drawing ([`super::kit`] and the stencil's module), written from the spec's words (M18).
//! * M6: the words of a group stand on its last member, which typing goes to (`IsTextEditTarget` 0 on the group): a member the drawing names, or else one of
//!   our own over the whole box that paints nothing. The shape or member that holds the words takes the text size and the alignment M6 records. A placeholder sentence of the reference is
//!   never copied (each spec's E1): such a master shows no words.
//! * M13: the line weight, the line pattern, the fill pattern and the rounding the tester read are the master's own cells; the colours are the theme's and the
//!   drawing's, but where the spec says the theme does not reach the shape (`LockThemeColors`), the colours it read.
//! * M10: a Shape Data row the spec marks hidden holds `Invisible` 1.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, SectionKey, Shape, ShapeType, Text, TextPart, Value};

use super::Draw;
use super::spec::{Extra, Words};
use crate::stencil::family_general::figure::{self, Facts, Member, Path, Pen};
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Outline, Units, number_text};

/// What a drawing function writes: the General batch's pen, and which member takes the words typed on the group.
pub(super) struct Figure {
    pub pen: Pen,
    /// The place of the member that takes the words, among the members; `None` gives the group a member of its own for them.
    pub text_member: Option<usize>,
    /// The colour of the words, a formula, where the drawing gives one.
    pub text_colour: Option<&'static str>,
    /// The line weight in points and the line pattern, where the drawing's own look differs from what the spec records (M18 over M13).
    pub line: Option<(f64, u8)>,
}

impl Figure {
    /// Adds a member, which takes the words typed on the group.
    pub(super) fn text_member(&mut self, member: Member) {
        self.text_member = Some(self.pen.members.len());
        self.pen.member(member);
    }
}

/// A cell holding a number with no unit.
fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A length in inches shown in points (a line weight, a text size).
pub(super) fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// Writes a cell of a master being built: the names are the builder's own, so the model refuses none.
fn put(shape: &mut Shape, addr: &CellAddr, cell: Cell) {
    let written = Arc::make_mut(&mut shape.sheet).set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// The words a master shows, as the spec says them: a placeholder sentence is left out, and a field is the drawing's.
fn words_of(words: Words) -> Option<&'static str> {
    match words {
        Words::Plain(text) => Some(text),
        Words::None | Words::Field | Words::Hint => None,
    }
}

/// A member over the whole box of the group that paints nothing and holds the group's words: its path is the box, with no fill and no line, so that a file that draws a member
/// with no figure as a box draws nothing here either.
fn words_member() -> Member {
    let mut path = Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    path.fill = false;
    path.stroke = false;
    Member::new("Text", vec![path])
}

/// Puts the member that takes the words last, so that it is on top and is the one typing reaches, and gives it the group's words.
fn words_last(fig: &mut Figure, extra: &Extra) {
    let at = match fig.text_member {
        Some(at) if at < fig.pen.members.len() => at,
        _ => {
            fig.pen.member(words_member());
            fig.pen.members.len() - 1
        }
    };
    // A group whose members show words of their own (the quadrants of a matrix, the rings of a scope) keeps them: the group's words would stand over them.
    let labelled = fig.pen.members.iter().enumerate().any(|(n, m)| n != at && m.text.is_some());
    let mut member = fig.pen.members.remove(at);
    if member.text.is_none() && !labelled {
        member.text = words_of(extra.words);
    }
    fig.pen.members.push(member);
    fig.text_member = Some(fig.pen.members.len() - 1);
}

/// Draws the master and gives it what the spec records besides its figure.
pub(super) fn finish(spec: &MasterSpec, facts: &'static Facts, extra: &'static Extra, draw: Draw, units: Units, shape: &mut Shape) {
    let routed = matches!(spec.outline, Outline::Connector(_));
    let mut colour = None;
    let mut line = None;
    if !routed {
        let mut fig = Figure { pen: Pen::new(facts), text_member: None, text_colour: None, line: None };
        draw(facts, extra, &mut fig);
        if fig.pen.members.is_empty() {
            if let Some(words) = words_of(extra.words) {
                fig.pen.words(words);
            }
        } else {
            words_last(&mut fig, extra);
        }
        if extra.text_locked {
            fig.pen.number("LockTextEdit", 1.0);
        }
        colour = fig.text_colour;
        line = fig.line;
        figure::apply(fig.pen, shape);
        figure::frame(facts, units, shape);
    }
    style(extra, routed, line, shape);
    let group = shape.kind == ShapeType::Group && !shape.children.is_empty();
    if group {
        put(shape, &CellAddr::direct("IsTextEditTarget"), number(0.0));
        let last = shape.children.len() - 1;
        if let Some(member) = shape.children.get_mut(last) {
            text_format(extra, colour, Arc::make_mut(member));
        }
    } else {
        text_format(extra, colour, shape);
    }
    if routed && let Some(words) = words_of(extra.words) {
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    }
    if matches!(extra.obj, 1 | 2) && !routed {
        put(shape, &CellAddr::direct("ObjType"), number(f64::from(extra.obj)));
    }
    hide_data(extra, shape);
    debug_assert_eq!(shape.id, MASTER_SHAPE_ID);
}

/// The line, the fill and the rounding the tester read. A routed connector's line is its look's.
fn style(extra: &Extra, routed: bool, own: Option<(f64, u8)>, shape: &mut Shape) {
    let style = &extra.style;
    if !routed {
        let (weight, pattern) = own.unwrap_or((style.line_pt, style.line_pattern));
        put(shape, &CellAddr::direct("LineWeight"), points(weight));
        put(shape, &CellAddr::direct("LinePattern"), number(f64::from(pattern)));
        put(shape, &CellAddr::direct("BeginArrow"), number(f64::from(style.begin_arrow)));
        put(shape, &CellAddr::direct("EndArrow"), number(f64::from(style.end_arrow)));
    }
    put(shape, &CellAddr::direct("FillPattern"), number(f64::from(style.fill_pattern)));
    if style.rounding_mm > 0.0 {
        put(shape, &CellAddr::direct("Rounding"), Cell::constant(Value::from_text(&number_text(style.rounding_mm / 25.4))).with_unit("MM"));
    }
    if style.theme_locked {
        for (name, colour) in [("LineColor", style.line), ("FillForegnd", style.fill), ("FillBkgnd", style.fill_back)] {
            if let Some(rgb) = rgb(colour) {
                put(shape, &CellAddr::direct(name), Cell::with_formula(&rgb, None));
            }
        }
    }
}

/// `RGB(r,g,b)` of a colour written `#RRGGBB`; `None` for a colour index, which the theme and the style give.
pub(super) fn rgb(colour: &str) -> Option<String> {
    let hex = colour.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let byte = |at: usize| hex.get(at..at + 2).and_then(|two| u8::from_str_radix(two, 16).ok());
    Some(format!("RGB({},{},{})", byte(0)?, byte(2)?, byte(4)?))
}

/// The text size and the alignment M6 records, on the shape that holds the words.
fn text_format(extra: &Extra, colour: Option<&str>, shape: &mut Shape) {
    put(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), points(extra.text_pt));
    if let Some(colour) = colour {
        put(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"), Cell::with_formula(colour, None));
    }
    put(shape, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), number(f64::from(extra.align.0)));
    put(shape, &CellAddr::direct("VerticalAlign"), number(f64::from(extra.align.1)));
}

/// `Invisible` 1 on the Shape Data rows the spec marks hidden.
fn hide_data(extra: &Extra, shape: &mut Shape) {
    for row in extra.hidden_data {
        let held = shape.sheet.section(&SectionKey::new("Property", None)).is_some_and(|section| section.row(&RowKey::name(row)).is_some());
        if held {
            put(shape, &CellAddr::in_row("Property", None, RowKey::name(row), "Invisible"), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
        }
    }
}
