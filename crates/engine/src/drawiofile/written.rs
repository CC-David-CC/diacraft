//! What a write of a draw.io file tells the person (M-OUT-WARN): the summary the write gives beside the bytes, the result's `written` field, and its
//! sentences. The window, the command line and MCP say them by [`words`] only.

use diacraft_sort::SharedSort as _;
use serde_json::{Value, json};

use super::words::{CASES_KEPT, MAX_NOTES, Note};
use crate::shown;

/// The longest the file's name is, in characters, in a sentence and read back from a result.
const NAME_CHARS: usize = 64;
/// The longest a case is, in characters.
const CASE_CHARS: usize = 120;
/// The longest a class's word is, in characters, read back from a result.
const CLASS_CHARS: usize = 64;

/// What a write of a draw.io file could not keep: the file's name as the person typed it, the pages written, and each counted class.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub name: String,
    pub pages: u64,
    pub notes: Vec<Note>,
}

/// Every class of M-OUT-WARN's table, in order, each with its one and its many sentence; `{n}` in the many sentence is the count.
pub const CLASSES: &[(&str, &str, &str)] = &[
    (
        "drawio_write_outline_as_box",
        "1 shape was saved as a rectangle, because its outline could not be written.",
        "{n} shapes were saved as rectangles, because their outlines could not be written.",
    ),
    (
        "drawio_write_route_cut",
        "1 connector was saved with a straight or shortened route, because its route could not be written whole.",
        "{n} connectors were saved with a straight or shortened route, because their routes could not be written whole.",
    ),
    (
        "drawio_write_points_dropped",
        "1 shape was saved without its connection points, because it had more than could be written.",
        "{n} shapes were saved without their connection points, because they had more than could be written.",
    ),
    (
        "drawio_write_picture_dropped",
        "1 picture of a kind the file cannot hold, or too large for it, was saved as a rectangle.",
        "{n} pictures of a kind the file cannot hold, or too large for it, were saved as rectangles.",
    ),
    ("drawio_write_object_as_picture", "1 embedded object was saved as its picture.", "{n} embedded objects were saved as their pictures."),
    (
        "drawio_write_fill_pattern",
        "1 shape with a fill pattern was saved with a solid fill.",
        "{n} shapes with a fill pattern were saved with a solid fill.",
    ),
    (
        "drawio_write_gradient_approximated",
        "1 gradient was saved as a two-colour gradient in the nearest direction.",
        "{n} gradients were saved as two-colour gradients in the nearest direction.",
    ),
    (
        "drawio_write_shadow_approximated",
        "1 shadow was saved as a plain shadow, not as it looks here.",
        "{n} shadows were saved as a plain shadow, not as they look here.",
    ),
    (
        "drawio_write_effect_dropped",
        "1 shape lost effects the file has no place for, such as glow, bevels, line patterns or line ends on open shapes.",
        "{n} shapes lost effects the file has no place for, such as glow, bevels, line patterns or line ends on open shapes.",
    ),
    (
        "drawio_write_text_moved",
        "The text of 1 shape was placed in the shape, not where it was.",
        "The text of {n} shapes was placed in the shape, not where it was.",
    ),
    (
        "drawio_write_text_format_dropped",
        "1 text lost indents, spacing, tab stops or other text formats.",
        "{n} texts lost indents, spacing, tab stops or other text formats.",
    ),
    ("drawio_write_field_as_text", "1 field was saved as the text it showed.", "{n} fields were saved as the text they showed."),
    (
        "drawio_write_data_as_text",
        "1 shape's data was saved as plain text, without its types, formats or prompts.",
        "{n} shapes' data was saved as plain text, without its types, formats or prompts.",
    ),
    (
        "drawio_write_link_dropped",
        "1 link was not saved: a shape keeps only its first web, email or page link.",
        "{n} links were not saved: a shape keeps only its first web, email or page link.",
    ),
    (
        "drawio_write_glue_dropped",
        "1 connector end was saved unglued, because it was glued to a guide or to something the file does not hold.",
        "{n} connector ends were saved unglued, because they were glued to guides or to things the file does not hold.",
    ),
    ("drawio_write_line_end_approximated", "1 line end was saved as a plain arrowhead.", "{n} line ends were saved as a plain arrowhead."),
    (
        "drawio_write_layer_merged",
        "1 shape that was on more than one layer was saved on one.",
        "{n} shapes that were on more than one layer were saved on one.",
    ),
    (
        "drawio_write_layer_settings",
        "1 layer lost its print, snap, glue or colour settings.",
        "{n} layers lost their print, snap, glue or colour settings.",
    ),
    ("drawio_write_order_changed", "On 1 page, shapes were restacked layer by layer.", "On {n} pages, shapes were restacked layer by layer."),
    ("drawio_write_lock_dropped", "1 shape lost protections the file has no place for.", "{n} shapes lost protections the file has no place for."),
    (
        "drawio_write_container_flattened",
        "1 container or list was saved as plain shapes: its members no longer move with it.",
        "{n} containers or lists were saved as plain shapes: their members no longer move with them.",
    ),
    (
        "drawio_write_group_as_line",
        "1 one-dimensional group with a glued end was saved as a line, without its members, because a line has no place for them.",
        "{n} one-dimensional groups with a glued end were saved as lines, without their members, because a line has no place for them.",
    ),
    (
        "drawio_write_behaviour_dropped",
        "1 shape lost its actions, control handles or double-click behaviour.",
        "{n} shapes lost their actions, control handles or double-click behaviour.",
    ),
    ("drawio_write_comment_dropped", "1 comment was not saved.", "{n} comments were not saved."),
    ("drawio_write_scale_dropped", "1 page lost its drawing scale.", "{n} pages lost their drawing scale."),
    ("drawio_write_macros_left_out", "The drawing's macros were not saved.", "The drawing's macros were not saved."),
];

/// Where a class stands in the table's order; a class the table lacks stands after every class it has.
fn rank(class: &str) -> usize {
    CLASSES.iter().position(|(c, _, _)| *c == class).unwrap_or(CLASSES.len())
}

impl Written {
    /// Counts one case of `class` (a `drawio_write_*` word of M-OUT-WARN's table); keeps the first `CASES_KEPT` cases.
    pub fn note(&mut self, class: &'static str, case: impl FnOnce() -> String) {
        let note = match self.notes.iter().position(|n| n.class == class) {
            Some(at) => self.notes.get_mut(at),
            None => {
                self.notes.push(Note { class: class.to_owned(), count: 0, cases: Vec::new(), libraries: Vec::new() });
                self.notes.last_mut()
            }
        };
        let Some(note) = note else { return };
        note.count = note.count.saturating_add(1);
        if note.cases.len() < CASES_KEPT {
            note.cases.push(shown(&case(), CASE_CHARS));
        }
    }

    /// The notes in the table's order.
    fn ordered(&self) -> Vec<&Note> {
        let mut notes: Vec<&Note> = self.notes.iter().collect();
        notes.shared_sort_by(|a, b| rank(&a.class).cmp(&rank(&b.class)).then_with(|| a.class.cmp(&b.class)));
        notes
    }

    /// `{name, pages, notes: [{class, count, cases}]}`, notes in the table's order.
    pub fn to_json(&self) -> Value {
        let notes: Vec<Value> = self.ordered().iter().map(|n| json!({ "class": n.class, "count": n.count, "cases": n.cases })).collect();
        json!({ "name": self.name, "pages": self.pages, "notes": notes })
    }

    /// Reads the field back within the caps the import's field has, or `None` for a value that is not one.
    pub fn from_json(value: &Value) -> Option<Written> {
        let name = shown(value.get("name")?.as_str()?, NAME_CHARS);
        let mut notes = Vec::new();
        for entry in value.get("notes")?.as_array()?.iter().take(MAX_NOTES) {
            let class = shown(entry.get("class")?.as_str()?, CLASS_CHARS);
            let cases = entry.get("cases")?.as_array()?.iter().take(CASES_KEPT).filter_map(Value::as_str).map(|c| shown(c, CASE_CHARS)).collect();
            notes.push(Note { class, count: entry.get("count")?.as_u64()?, cases, libraries: Vec::new() });
        }
        Some(Written { name, pages: value.get("pages")?.as_u64()?, notes })
    }
}

/// The sentences of M-OUT-WARN: the first always, then one for each note in the table's order, a class with no sentence still said in the generic sentence.
pub fn words(written: &Written) -> Vec<String> {
    let name = if written.name.is_empty() { "The file".to_owned() } else { format!("\u{201c}{}\u{201d}", shown(&written.name, NAME_CHARS)) };
    let looks = match written.pages {
        1 => "its page looks".to_owned(),
        n => format!("its {n} pages look"),
    };
    let mut out = vec![format!("{name} keeps how {looks}. Formulas, master shapes and other ShapeSheet data are not in it.")];
    for note in written.ordered() {
        let sentence = match CLASSES.iter().find(|(class, _, _)| *class == note.class) {
            Some((_, one, many)) => {
                if note.count == 1 {
                    (*one).to_owned()
                } else {
                    many.replace("{n}", &note.count.to_string())
                }
            }
            None => {
                let (things, they) = if note.count == 1 { ("thing", "it is") } else { ("things", "they are") };
                format!("{} {things} of the kind \u{201c}{}\u{201d} could not be saved as {they}.", note.count, shown(&note.class, CLASS_CHARS))
            }
        };
        out.push(sentence);
    }
    out
}
