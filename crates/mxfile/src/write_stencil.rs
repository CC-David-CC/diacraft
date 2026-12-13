//! An outline as an inline stencil that draw.io draws (S-W3): `<shape>` in the shape's box in px, its first drawn figure in
//! `background` when it is filled, the others in `foreground` each with its paint; and the style value, that XML percent-encoded, deflated raw and written as Base64.
//!
//! A stencil is held to the reader's budget (S-R16: [`MAX_STENCIL_BYTES`] of XML and [`MAX_STENCIL_ELEMENTS`] elements), counted while it is written, and to what the reader
//! builds of one (`MAX_FIGURES` figures and `MAX_STENCIL_ROWS` rows, counted as it counts them): past them it would draw the stand-in.

use std::fmt::Write as _;

use crate::limits::{MAX_STENCIL_BYTES, MAX_STENCIL_ELEMENTS};
use crate::model::{ARC_ROWS, MAX_FIGURES, MAX_STENCIL_ROWS, SIZE_RANGE};
use crate::write::{encode_component, number};
use crate::write_file::{base64, deflate};

/// One step of a path, in the stencil's px (the box's), y down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    Move { x: f64, y: f64 },
    Line { x: f64, y: f64 },
    Quad { x1: f64, y1: f64, x2: f64, y2: f64 },
    Curve { x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64 },
    Arc { rx: f64, ry: f64, rotation: f64, large: bool, sweep: bool, x: f64, y: f64 },
    Close,
}

/// A figure of a part: a path of segments, or an ellipse in its box.
#[derive(Clone, Debug, PartialEq)]
pub enum Figure {
    Path(Vec<Segment>),
    Ellipse { x: f64, y: f64, w: f64, h: f64 },
}

/// How a part is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    FillStroke,
    Fill,
    Stroke,
}

/// A figure and how it is painted.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub figure: Figure,
    pub paint: Paint,
}

/// A stencil: the box its figures are drawn in, in px, and its parts in painting order.
#[derive(Clone, Debug, PartialEq)]
pub struct Stencil {
    pub width: f64,
    pub height: f64,
    pub parts: Vec<Part>,
}

/// Why a stencil cannot be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StencilError {
    /// Past S-R16: 4 MiB of XML or 100,000 elements, or past what the reader builds of a stencil: its figures or its rows.
    TooLarge,
    /// No part draws anything.
    Empty,
}

impl std::fmt::Display for StencilError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StencilError::TooLarge => f.write_str("the outline is larger than a stencil holds"),
            StencilError::Empty => f.write_str("the outline draws nothing"),
        }
    }
}

impl std::error::Error for StencilError {}

/// The XML as it grows, with the elements it holds.
#[derive(Default)]
struct Xml {
    text: String,
    elements: usize,
}

impl Xml {
    /// Adds `markup`, which holds `elements` more elements, within the budget.
    fn add(&mut self, markup: std::fmt::Arguments<'_>, elements: usize) -> Result<(), StencilError> {
        // `write!` to a `String` does not fail.
        let _ = self.text.write_fmt(markup);
        self.elements = self.elements.saturating_add(elements);
        if self.text.len() > MAX_STENCIL_BYTES || self.elements > MAX_STENCIL_ELEMENTS {
            return Err(StencilError::TooLarge);
        }
        Ok(())
    }

    fn figure(&mut self, figure: &Figure) -> Result<(), StencilError> {
        let n = number;
        match figure {
            Figure::Ellipse { x, y, w, h } => self.add(format_args!(r#"<ellipse x="{}" y="{}" w="{}" h="{}"/>"#, n(*x), n(*y), n(*w), n(*h)), 1),
            Figure::Path(segments) => {
                self.add(format_args!("<path>"), 1)?;
                for segment in segments {
                    match *segment {
                        Segment::Move { x, y } => self.add(format_args!(r#"<move x="{}" y="{}"/>"#, n(x), n(y)), 1)?,
                        Segment::Line { x, y } => self.add(format_args!(r#"<line x="{}" y="{}"/>"#, n(x), n(y)), 1)?,
                        Segment::Quad { x1, y1, x2, y2 } => {
                            self.add(format_args!(r#"<quad x1="{}" y1="{}" x2="{}" y2="{}"/>"#, n(x1), n(y1), n(x2), n(y2)), 1)?
                        }
                        Segment::Curve { x1, y1, x2, y2, x3, y3 } => self.add(
                            format_args!(r#"<curve x1="{}" y1="{}" x2="{}" y2="{}" x3="{}" y3="{}"/>"#, n(x1), n(y1), n(x2), n(y2), n(x3), n(y3)),
                            1,
                        )?,
                        Segment::Arc { rx, ry, rotation, large, sweep, x, y } => self.add(
                            format_args!(
                                r#"<arc rx="{}" ry="{}" x-axis-rotation="{}" large-arc-flag="{}" sweep-flag="{}" x="{}" y="{}"/>"#,
                                n(rx),
                                n(ry),
                                n(rotation),
                                u8::from(large),
                                u8::from(sweep),
                                n(x),
                                n(y)
                            ),
                            1,
                        )?,
                        Segment::Close => self.add(format_args!("<close/>"), 1)?,
                    }
                }
                self.add(format_args!("</path>"), 0)
            }
        }
    }

    fn paint(&mut self, paint: Paint) -> Result<(), StencilError> {
        let tag = match paint {
            Paint::FillStroke => "<fillstroke/>",
            Paint::Fill => "<fill/>",
            Paint::Stroke => "<stroke/>",
        };
        self.add(format_args!("{tag}"), 1)
    }
}

/// Whether a figure draws anything: a path with a line or a curve after a `move` (the reader draws nothing before the first), or an ellipse with a size.
fn draws(figure: &Figure) -> bool {
    match figure {
        Figure::Path(segments) => {
            let mut after_move = segments.iter().skip_while(|s| !matches!(s, Segment::Move { .. }));
            after_move.any(|s| !matches!(s, Segment::Move { .. } | Segment::Close))
        }
        Figure::Ellipse { w, h, .. } => [w, h].into_iter().all(|side| side.is_finite() && *side > 0.0),
    }
}

/// The rows the reader builds of a figure at most, as it counts them.
fn rows(figure: &Figure) -> usize {
    match figure {
        Figure::Ellipse { .. } => 1,
        Figure::Path(segments) => segments.iter().fold(0usize, |n, segment| {
            n.saturating_add(match segment {
                Segment::Arc { .. } => ARC_ROWS as usize,
                Segment::Move { .. } | Segment::Line { .. } | Segment::Quad { .. } | Segment::Curve { .. } | Segment::Close => 1,
            })
        }),
    }
}

/// The stencil's XML (S-W3), for the tests and for the value. A part that draws nothing is left out.
pub fn stencil_xml(stencil: &Stencil) -> Result<String, StencilError> {
    let mut parts = stencil.parts.iter().filter(|part| draws(&part.figure)).peekable();
    // The first figure drawn goes in `background` when it is filled: it is the outline a shadow comes from.
    let filled = match parts.peek() {
        Some(first) => matches!(first.paint, Paint::Fill | Paint::FillStroke),
        None => return Err(StencilError::Empty),
    };
    // The reader takes a `w` and an `h` as they are written, two decimals at most: a box too small to be written as one draws nothing.
    for side in [stencil.width, stencil.height] {
        let written = number(side).parse::<f64>().unwrap_or(0.0);
        if written < *SIZE_RANGE.start() {
            return Err(StencilError::Empty);
        }
        if written > *SIZE_RANGE.end() {
            return Err(StencilError::TooLarge);
        }
    }
    // With the caps of S-R16 no stencil this writes reaches the rows' cap; the check holds it there should those caps grow.
    let (figures, built) = parts.clone().fold((0usize, 0usize), |(n, total), part| (n.saturating_add(1), total.saturating_add(rows(&part.figure))));
    if figures > MAX_FIGURES || built > MAX_STENCIL_ROWS {
        return Err(StencilError::TooLarge);
    }
    let mut xml = Xml::default();
    xml.add(
        format_args!(
            r#"<shape name="DiaCraft" w="{}" h="{}" aspect="variable" strokewidth="inherit">"#,
            number(stencil.width),
            number(stencil.height)
        ),
        1,
    )?;
    if filled && let Some(first) = parts.next() {
        xml.add(format_args!("<background>"), 1)?;
        xml.figure(&first.figure)?;
        xml.add(format_args!("</background><foreground>"), 1)?;
        xml.paint(first.paint)?;
    } else {
        xml.add(format_args!("<foreground>"), 1)?;
    }
    for part in parts {
        xml.figure(&part.figure)?;
        xml.paint(part.paint)?;
    }
    xml.add(format_args!("</foreground></shape>"), 0)?;
    Ok(xml.text)
}

/// The whole style value: `stencil(<Base64 of raw DEFLATE of the percent-encoded XML>)`, padding kept (S-R14 forward, as a compressed page).
pub fn stencil_value(stencil: &Stencil) -> Result<String, StencilError> {
    let xml = stencil_xml(stencil)?;
    // Percent-encoding makes at most three bytes of each.
    let encoded = encode_component(&xml, MAX_STENCIL_BYTES.saturating_mul(3)).map_err(|_| StencilError::TooLarge)?;
    let packed = deflate(encoded.as_bytes()).ok_or(StencilError::TooLarge)?;
    Ok(format!("stencil({})", base64(&packed)))
}

#[cfg(kani)]
mod kani_k7;
