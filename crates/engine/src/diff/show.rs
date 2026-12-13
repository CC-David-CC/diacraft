//! How a comparison words what it found: the plain text of a value, the label of a shape, and the sentence of an item.

use diacraft_doc::{Shape, TextPart, ValueKind};
use diacraft_units::Unit;

use crate::lengths::{angle_text, length_text, number_text};

/// The most characters of a shape's text an item carries (the length).
pub(super) const HEAD_CHARS: usize = 80;

/// The most characters of a value an item carries.
pub(super) const VALUE_CHARS: usize = 160;

/// The most cells one item names before it says there are more.
pub(super) const MOST_CELLS: usize = 6;

/// `text` as plain text: control characters and separators as blanks, no blank at either end, at most `most` characters (a longer text ends in an ellipsis).
pub(super) fn plain(text: &str, most: usize) -> String {
    let mut out = String::new();
    let mut count = 0usize;
    let mut cut = false;
    for c in text.chars() {
        if count >= most {
            cut = true;
            break;
        }
        out.push(if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffc}' | '\u{fffe}' | '\u{ffff}') { ' ' } else { c });
        count = count.saturating_add(1);
    }
    let trimmed = out.trim();
    if cut {
        // The last character makes room for the ellipsis.
        let mut kept: String = trimmed.chars().take(most.saturating_sub(1)).collect();
        kept.push('\u{2026}');
        return kept;
    }
    trimmed.to_owned()
}

/// The characters of a shape's text in order, the results of its fields in place (the parts that are markers give none).
pub(super) fn text_of(shape: &Shape) -> String {
    let mut out = String::new();
    if let Some(text) = shape.text.as_deref() {
        for part in &text.parts {
            match part {
                TextPart::Chars(chars) => out.push_str(chars),
                TextPart::Fld { text, .. } => out.push_str(text),
                _ => {}
            }
        }
    }
    out
}

/// The label of a shape: its name, and its `ID` unless the name already ends in it (`Rectangle.3` is the third; `Rectangle` is told as `Rectangle 3`).
pub(super) fn label(shape: &Shape) -> String {
    let name = shape.name.as_deref().or(shape.name_u.as_deref()).map(str::trim).filter(|n| !n.is_empty());
    let id = shape.id;
    match name {
        None => format!("Shape {id}"),
        Some(name) => {
            let tail = format!(".{id}");
            if name.ends_with(&tail) || name.ends_with(&format!(" {id}")) {
                plain(name, HEAD_CHARS)
            } else {
                format!("{} {id}", plain(name, HEAD_CHARS))
            }
        }
    }
}

/// How a value is shown in an item: a length in the page's measurement unit (`2 in`), an angle in degrees, anything else as the text it is.
pub(super) fn shown(kind: ValueKind, text: &str, unit: Unit) -> String {
    let trimmed = text.trim();
    let number = diacraft_doc::Value::from_text(trimmed).number();
    match (kind, number) {
        (ValueKind::Length, Some(n)) if n.is_finite() => length_text(n, unit),
        (ValueKind::Angle, Some(n)) if n.is_finite() => angle_text(n.to_degrees()),
        (ValueKind::Scalar | ValueKind::Days, Some(n)) if n.is_finite() && trimmed.len() <= 24 => number_text(n),
        _ => plain(trimmed, VALUE_CHARS),
    }
}

/// The words of an item: `subject · item: was a, now b`, or what a missing side makes of it.
pub(super) fn sentence(subject: &str, kind_words: &str, item: Option<&str>, was: Option<&str>, now: Option<&str>) -> String {
    let head = match item {
        Some(item) if !item.is_empty() => item.to_owned(),
        _ => kind_words.to_lowercase(),
    };
    let tail = match (was, now) {
        (Some(was), Some(now)) => format!("{head}: was {was}, now {now}"),
        (Some(was), None) => format!("{head}: removed, was {was}"),
        (None, Some(now)) => format!("{head}: added, now {now}"),
        (None, None) => head,
    };
    format!("{subject} \u{b7} {tail}")
}

/// A list of names for one item: the first [`MOST_CELLS`], then how many more.
pub(super) fn listed(names: &[String]) -> String {
    let mut out = names.iter().take(MOST_CELLS).cloned().collect::<Vec<_>>().join(", ");
    if names.len() > MOST_CELLS {
        out.push_str(&format!(" and {} more", names.len().saturating_sub(MOST_CELLS)));
    }
    out
}

/// The same list for the values of the cells, cut as one value is.
pub(super) fn listed_values(values: &[String]) -> String {
    plain(&values.iter().take(MOST_CELLS).cloned().collect::<Vec<_>>().join(", "), VALUE_CHARS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_has_no_controls_and_is_cut_with_an_ellipsis() {
        assert_eq!(plain("  a\nb\tc  ", 20), "a b c");
        assert_eq!(plain("abcdef", 6), "abcdef");
        assert_eq!(plain("abcdefg", 6), "abcde\u{2026}");
        assert_eq!(plain("", 6), "");
    }

    #[test]
    fn a_label_names_the_shape_and_its_id_once() {
        let mut shape = Shape::new(3);
        assert_eq!(label(&shape), "Shape 3");
        shape.name = Some("Rectangle".into());
        assert_eq!(label(&shape), "Rectangle 3");
        shape.name = Some("Rectangle.3".into());
        assert_eq!(label(&shape), "Rectangle.3");
    }

    #[test]
    fn an_item_is_worded_by_what_each_side_holds() {
        assert_eq!(sentence("Box 1", "Data", Some("Cost"), Some("5"), Some("7")), "Box 1 \u{b7} Cost: was 5, now 7");
        assert_eq!(sentence("Box 1", "Data", Some("Cost"), None, Some("7")), "Box 1 \u{b7} Cost: added, now 7");
        assert_eq!(sentence("Box 1", "Data", Some("Cost"), Some("5"), None), "Box 1 \u{b7} Cost: removed, was 5");
        assert_eq!(sentence("Box 1", "Shape added", None, None, None), "Box 1 \u{b7} shape added");
    }

    #[test]
    fn a_length_is_shown_in_the_page_unit_and_a_number_plainly() {
        assert_eq!(shown(ValueKind::Length, "2", Unit::Inch), "2 in");
        assert_eq!(shown(ValueKind::Scalar, "5", Unit::Inch), "5");
        assert_eq!(shown(ValueKind::Text, "  Hello ", Unit::Inch), "Hello");
        assert_eq!(shown(ValueKind::Angle, "0", Unit::Inch), "0 deg");
    }
}
