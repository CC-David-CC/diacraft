//! The selection writer: cells, as the engine maps a selection of a drawing to them, written as the
//! XML of one model (`mxGraphModel`, its root cell `0` and its layer `1` first), and that XML percent-encoded as a URI component, the text a copy puts on the clipboard.
//! The writer of whole files ([`crate::write_file`]) shares its cell, its escaping, its numbers and its style strings.
//!
//! Our rule. *What is written.* This module writes only what it is given: the engine says what each shape is (its box in px, its style's keys, its label,
//! its link, its connector's ends and points), the inverse of the reader's mapping, and this module writes it as the reader reads
//! it (a cell, its geometry, a wrapper `UserObject` for a link). Every value is escaped for an attribute: `&`, `<`, `>`, `"` and the
//! three white-space characters as references, and the characters XML cannot hold (R11 step 4's) left out. Every number is finite, rounded to a hundredth of a px.
//! A style's keys never hold `;` or `=` and its values never `;` (one is left out with the character), so a style reads back as it was written (S-R1: a key ends at its
//! first `=`, and the value is all the rest; W-R10).
//!
//! **Budgets.** At most [`MAX_CELLS`] cells; the XML and its encoding each at most the bytes the caller gives, checked as they grow, so that nothing past the cap is
//! ever held. A write past either is refused, with what was passed.

use std::fmt::Write as _;

use crate::decode::keep_char;

/// The most cells one write takes (the root and the layer not counted): the model's most shapes on a page, less the two cells the writer adds, which the reader counts with them.
pub const MAX_CELLS: usize = diacraft_doc::MAX_SHAPES_PER_PAGE - 2;

/// Why a write was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteError {
    /// More cells than [`MAX_CELLS`].
    TooManyCells(usize),
    /// The text would pass the cap of bytes it was given.
    TooLarge(usize),
}

impl std::fmt::Display for WriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WriteError::TooManyCells(n) => write!(f, "a diagram holds at most {MAX_CELLS} shapes, and this one would hold {n}"),
            WriteError::TooLarge(cap) => write!(f, "the diagram would be larger than the {} MiB a copy holds", cap / (1024 * 1024)),
        }
    }
}

impl std::error::Error for WriteError {}

/// A point in px, x right and y down from the origin of the cell's parent.
pub type Point = (f64, f64);

/// What a cell is and where.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A shape: its box in px from its parent's origin, before its `rotation`.
    Vertex { x: f64, y: f64, width: f64, height: f64 },
    /// A connector: its free ends (`sourcePoint`, `targetPoint`), its waypoints, and the cells its ends are glued to.
    Edge { source: Option<String>, target: Option<String>, source_point: Point, target_point: Point, points: Vec<Point> },
    /// A connector's label cell, a child of the edge that is not connected to: its relative geometry's `x` (-1 to 1 along the route) and `y` (px beside it), the
    /// offset in px, and the box's `width` and `height` in px, written when they are not 0 (W-R11).
    Label { x: f64, y: f64, offset: Point, size: Point },
}

/// One cell of the model.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    /// Its id: any text, unique in the model; `0` and `1` are the root's and the layer's.
    pub id: String,
    /// The id of its parent: `1` for a cell on the layer, else a group's.
    pub parent: String,
    /// Its label, plain text: a line feed is a line break.
    pub label: String,
    /// Its style's keys and values, in order.
    pub style: Vec<(&'static str, String)>,
    /// A link, which a wrapper carries.
    pub link: Option<String>,
    pub shape: Shape,
}

/// The bytes [`escape`] writes for `value`, found without writing them: what a cap on an attribute is held to (the reader counts an attribute as it is written).
pub(crate) fn escaped_len(value: &str) -> usize {
    value.chars().fold(0usize, |bytes, c| {
        bytes.saturating_add(match c {
            '&' => 5,
            '<' | '>' => 4,
            '"' => 6,
            '\n' | '\r' | '\t' => 5,
            c if keep_char(c) => c.len_utf8(),
            _ => 0,
        })
    })
}

/// `value` escaped for an attribute in double quotes, the characters XML cannot hold left out.
pub(crate) fn escape(out: &mut String, value: &str) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' => out.push_str("&#xa;"),
            '\r' => out.push_str("&#xd;"),
            '\t' => out.push_str("&#x9;"),
            c if keep_char(c) => out.push(c),
            _ => {}
        }
    }
}

/// `n` px as the model writes it: rounded to a hundredth, with no trailing zeros, and 0 for a number that is none.
pub fn number(n: f64) -> String {
    decimals(n, 100.0, 2)
}

/// `n` as a share of 1 (a place on a box, S-W2; a page's scale): rounded to four decimals, with no trailing zeros, and 0 for a number that is none.
pub fn share(n: f64) -> String {
    decimals(n, 10_000.0, 4)
}

/// `n` rounded to `places` decimals, `scale` being ten to that power. A number that is not finite, or so large that rounding it makes it infinite, is 0: nothing
/// but a finite number is ever written.
fn decimals(n: f64, scale: f64, places: usize) -> String {
    let rounded = (n * scale).round() / scale;
    // No negative zero.
    if !rounded.is_finite() || rounded == 0.0 {
        return "0".to_owned();
    }
    let text = format!("{rounded:.places$}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.to_owned()
}

/// The style string of `keys`: `key=value;` each. A key with `;` or `=`, and a value with `;` (or either with a character XML cannot hold), is written without it. A
/// value keeps its `=`, so that Base64 keeps its padding (W-R10).
pub fn style(keys: &[(&'static str, String)]) -> String {
    let mut out = String::new();
    for (key, value) in keys {
        out.extend(key.chars().filter(|c| !matches!(c, ';' | '=') && keep_char(*c)));
        if !value.is_empty() {
            out.push('=');
            out.extend(value.chars().filter(|c| *c != ';' && keep_char(*c)));
        }
        out.push(';');
    }
    out
}

/// A text that grows within a cap of bytes.
struct Capped {
    out: String,
    cap: usize,
}

impl Capped {
    fn check(&self) -> Result<(), WriteError> {
        if self.out.len() > self.cap { Err(WriteError::TooLarge(self.cap)) } else { Ok(()) }
    }
}

/// The XML of the model of `cells`, at most `max_bytes` bytes.
pub fn write_model(cells: &[Cell], max_bytes: usize) -> Result<String, WriteError> {
    if cells.len() > MAX_CELLS {
        return Err(WriteError::TooManyCells(cells.len()));
    }
    let mut text = Capped { out: String::new(), cap: max_bytes };
    text.out.push_str(r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>"#);
    for cell in cells {
        write_cell(&mut text.out, cell);
        text.check()?;
    }
    text.out.push_str("</root></mxGraphModel>");
    text.check()?;
    Ok(text.out)
}

fn write_cell(out: &mut String, cell: &Cell) {
    let wrapped = cell.link.is_some();
    if let Some(link) = &cell.link {
        out.push_str("<UserObject label=\"");
        escape(out, &cell.label);
        out.push_str("\" link=\"");
        escape(out, link);
        out.push_str("\" id=\"");
        escape(out, &cell.id);
        out.push_str("\"><mxCell");
    } else {
        out.push_str("<mxCell id=\"");
        escape(out, &cell.id);
        out.push_str("\" value=\"");
        escape(out, &cell.label);
        out.push('"');
    }
    out.push_str(" style=\"");
    escape(out, &style(&cell.style));
    out.push('"');
    match &cell.shape {
        Shape::Vertex { x, y, width, height } => {
            // `write!` to a `String` does not fail.
            let _ = write!(
                out,
                r#" vertex="1" parent="{}"><mxGeometry x="{}" y="{}" width="{}" height="{}" as="geometry"/></mxCell>"#,
                attr(&cell.parent),
                number(*x),
                number(*y),
                number(width.max(0.0)),
                number(height.max(0.0))
            );
        }
        Shape::Edge { source, target, source_point, target_point, points } => {
            let _ = write!(out, r#" edge="1" parent="{}""#, attr(&cell.parent));
            for (name, end) in [("source", source), ("target", target)] {
                if let Some(end) = end {
                    let _ = write!(out, r#" {name}="{}""#, attr(end));
                }
            }
            out.push_str(r#"><mxGeometry relative="1" as="geometry">"#);
            for (point, name) in [(source_point, "sourcePoint"), (target_point, "targetPoint")] {
                let _ = write!(out, r#"<mxPoint x="{}" y="{}" as="{name}"/>"#, number(point.0), number(point.1));
            }
            if !points.is_empty() {
                out.push_str(r#"<Array as="points">"#);
                for (x, y) in points {
                    let _ = write!(out, r#"<mxPoint x="{}" y="{}"/>"#, number(*x), number(*y));
                }
                out.push_str("</Array>");
            }
            out.push_str("</mxGeometry></mxCell>");
        }
        Shape::Label { x, y, offset, size } => {
            let _ = write!(out, r#" vertex="1" connectable="0" parent="{}"><mxGeometry"#, attr(&cell.parent));
            let at = (number(*x), number(*y));
            if at.0 != "0" || at.1 != "0" {
                let _ = write!(out, r#" x="{}" y="{}""#, at.0, at.1);
            }
            for (name, value) in [("width", size.0), ("height", size.1)] {
                let value = number(value.max(0.0));
                if value != "0" {
                    let _ = write!(out, r#" {name}="{value}""#);
                }
            }
            out.push_str(r#" relative="1" as="geometry">"#);
            if number(offset.0) != "0" || number(offset.1) != "0" {
                let _ = write!(out, r#"<mxPoint x="{}" y="{}" as="offset"/>"#, number(offset.0), number(offset.1));
            }
            out.push_str("</mxGeometry></mxCell>");
        }
    }
    if wrapped {
        out.push_str("</UserObject>");
    }
}

/// `value` escaped for an attribute.
fn attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    escape(&mut out, value);
    out
}

/// `text` as JavaScript's `encodeURIComponent` writes it: every byte of its UTF-8 as `%XX` in upper case but those of `A-Z a-z 0-9 - _ . ! ~ * ' ( )`;
/// refused when it would pass `max_bytes`, before it is held.
pub fn encode_component(text: &str, max_bytes: usize) -> Result<String, WriteError> {
    let escaped = text.bytes().filter(|b| !unreserved(*b)).count();
    let size = text.len().saturating_add(escaped.saturating_mul(2));
    if size > max_bytes {
        return Err(WriteError::TooLarge(max_bytes));
    }
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(size);
    for b in text.bytes() {
        if unreserved(b) {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.push(char::from(HEX.get(usize::from(b >> 4)).copied().unwrap_or(b'0')));
            out.push(char::from(HEX.get(usize::from(b & 0x0F)).copied().unwrap_or(b'0')));
        }
    }
    Ok(out)
}

/// The bytes `encodeURIComponent` leaves as they are.
fn unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(id: &str, label: &str) -> Cell {
        Cell {
            id: id.to_owned(),
            parent: "1".to_owned(),
            label: label.to_owned(),
            style: vec![("rounded", "0".to_owned()), ("whiteSpace", "wrap".to_owned())],
            link: None,
            shape: Shape::Vertex { x: 40.0, y: 40.0, width: 120.0, height: 60.0 },
        }
    }

    #[test]
    fn v2s_model_is_written_as_the_spec_writes_it_but_for_its_style() {
        let xml = write_model(&[rect("2", "Alpha")], 1 << 20).unwrap();
        assert_eq!(
            xml,
            r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="Alpha" style="rounded=0;whiteSpace=wrap;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></root></mxGraphModel>"#
        );
        let encoded = encode_component(&xml, 1 << 20).unwrap();
        assert!(encoded.starts_with("%3CmxGraphModel%3E%3Croot%3E"), "{encoded}");
        assert_eq!(crate::decode::uri_decode(encoded.as_bytes()).unwrap(), xml);
    }

    #[test]
    fn values_are_escaped_and_what_xml_cannot_hold_is_left_out() {
        let mut cell = rect("a\"<", "x & <y>\n\"z\"\u{1}\t");
        cell.link = Some("https://e.x/?a=1&b=2".to_owned());
        let xml = write_model(&[cell], 1 << 20).unwrap();
        assert!(
            xml.contains(r#"<UserObject label="x &amp; &lt;y&gt;&#xa;&quot;z&quot;&#x9;" link="https://e.x/?a=1&amp;b=2" id="a&quot;&lt;">"#),
            "{xml}"
        );
        let read = crate::read(xml.as_bytes(), &crate::Limits::default());
        assert!(read.is_ok(), "{read:?}");
    }

    #[test]
    fn numbers_are_finite_hundredths() {
        for (n, text) in [
            (0.0, "0"),
            (-0.001, "0"),
            (1.5, "1.5"),
            (2.0 / 3.0, "0.67"),
            (-12.345, "-12.35"),
            (f64::NAN, "0"),
            (f64::INFINITY, "0"),
            (1e6, "1000000"),
        ] {
            assert_eq!(number(n), text, "{n}");
        }
    }

    /// CodeRabbit s3-04 #13: `n * 100.0` of a finite number past about 1.8e306 is infinite, and `inf` was written.
    #[test]
    fn a_number_whose_rounding_overflows_is_never_written_as_inf() {
        for n in [f64::MAX, f64::MIN, 1e307, -1e307, 1e305] {
            for text in [number(n), share(n)] {
                assert!(text.parse::<f64>().is_ok_and(f64::is_finite), "{n}: {text}");
            }
        }
    }

    #[test]
    fn a_style_never_holds_its_own_separators_inside_a_value() {
        assert_eq!(style(&[("fontFamily", "a;b=c".to_owned()), ("group", String::new())]), "fontFamily=ab=c;group;");
    }

    #[test]
    fn the_length_of_an_escaped_value_is_measured_without_writing_it() {
        for value in ["", "plain", "&<>\"'", "a\nb\rc\td", "\u{0}\u{1}\u{FFFE}é€\u{10000}"] {
            let mut out = String::new();
            escape(&mut out, value);
            assert_eq!(escaped_len(value), out.len(), "{value:?}");
        }
    }

    #[test]
    fn caps_are_held_before_the_text_is() {
        let cells: Vec<Cell> = (0..10).map(|i| rect(&i.to_string(), "label")).collect();
        let full = write_model(&cells, 1 << 20).unwrap();
        assert_eq!(write_model(&cells, full.len()).unwrap(), full);
        assert_eq!(write_model(&cells, full.len() - 1), Err(WriteError::TooLarge(full.len() - 1)));
        let encoded = encode_component(&full, 1 << 20).unwrap();
        assert!(encode_component(&full, encoded.len()).is_ok());
        assert_eq!(encode_component(&full, encoded.len() - 1), Err(WriteError::TooLarge(encoded.len() - 1)));
        let too_many = vec![rect("x", ""); MAX_CELLS + 1];
        assert_eq!(write_model(&too_many, usize::MAX), Err(WriteError::TooManyCells(MAX_CELLS + 1)));
    }

    #[test]
    fn encoding_is_encode_uri_component() {
        assert_eq!(encode_component("A-z_0.!~*'() <é>", 100).unwrap(), "A-z_0.!~*'()%20%3C%C3%A9%3E");
    }

    #[test]
    fn edges_carry_their_ends_and_points() {
        let edge = Cell {
            id: "e".to_owned(),
            parent: "1".to_owned(),
            label: String::new(),
            style: vec![("edgeStyle", "orthogonalEdgeStyle".to_owned())],
            link: None,
            shape: Shape::Edge {
                source: Some("2".to_owned()),
                target: None,
                source_point: (1.0, 2.0),
                target_point: (3.0, 4.0),
                points: vec![(5.0, 6.0)],
            },
        };
        let xml = write_model(&[rect("2", "A"), edge], 1 << 20).unwrap();
        assert!(xml.contains(r#"<mxCell id="e" value="" style="edgeStyle=orthogonalEdgeStyle;" edge="1" parent="1" source="2"><mxGeometry relative="1" as="geometry"><mxPoint x="1" y="2" as="sourcePoint"/><mxPoint x="3" y="4" as="targetPoint"/><Array as="points"><mxPoint x="5" y="6"/></Array></mxGeometry></mxCell>"#), "{xml}");
    }
}
