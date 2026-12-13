//! The key table of draw.io's library shapes (S-R50): which names of draw.io's stencil
//! libraries stand for one of DiaCraft's own masters, or for one of the outlines of M-GEO.
//!
//! **One data file** (`library_keys.tsv`, read with `include_str!` and parsed once): a header line `key<TAB>master<TAB>kind<TAB>condition`, then a row for each key. The **key** is a `shape` value as
//! draw.io writes it, or, for a shape that names its icon by another key (`resIcon`, `prIcon`, `grIcon`), the shape and the icon joined by `|`. The **master** is the id of a built-in
//! master of the engine (which resolves it, and whose test holds every row to it), or the name of an outline for a row of kind `figure`. The **kind** is `master` or `figure`.
//!
//! **The condition** is for the names whose master the style's values choose (the block arrows; the BPMN shapes): such a name has several rows, and the first, in
//! the file's order, whose condition the style meets is its row ([`choose`]). A condition is `any`, which every style meets, or clauses joined by `;`, all of which must be met:
//! `name>0` (a number above zero), `name=0` (the number zero), `name=word`, where several words are joined by `|`, `name=*end` (a word that ends so) or `name absent` (a key the style
//! gives no value). A style that does not set a key has draw.io's own value for it: `direction` east, `notch` 0, `dy` 0.6, and none for any other. A row with no condition is met by a
//! shape that is not turned by `direction` (item 3), and a name has no row after one such. The condition `turns`, which stands alone, is met in every `direction` and says that
//! the open turns the master by it: the row of an annotation. A name has no row after one with `turns` either.
//!
//! The file is read **only while a draw.io file is read**: no key is an alias, a search word, a listing or a tooltip of DiaCraft's.
//!
//! **A block arrow that stays a box** (no row's condition is met, or its name has no row) keeps what its style gave `direction`, `dy` and `notch` in the `User` row
//! [`ARROW_VALUES_ROW`] beside its name, and a save writes them back, so that draw.io draws the same arrow again ([`arrow_values`], [`arrow_values_of`]).
//!
//! **A BPMN or C4 shape** keeps in the `User` row [`VALUES_ROW`] what a save needs of its style: one that stays a box, every value that drew it ([`box_values`], [`values_of`]); one
//! drawn as a master, only the file's own value where several would have chosen its row (an intermediate event's `outline`, the `symbol` of the older gateway form), which a save
//! writes with the row's other values ([`Row::kept_values`], [`Row::written_from`]).

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::style::keys::parse_decimal;

/// The table's text.
const TABLE: &str = include_str!("library_keys.tsv");

/// The marks a library shape that is to be drawn as a master carries until the engine's step after the read (S-R50) makes it the master's instance and removes them, as `User` rows
/// of these names (not `drawio_` names: they are no warning class and no name a file keeps): its master's id, how many connection rows the style gave it of its own (`standard` for the four every shape has, else the number of the points it lists), and whether its label is in
/// its box (the master's text block is then to show) or has a place of its own.
pub const MARK_MASTER: &str = "library_master";
/// See [`MARK_MASTER`].
pub const MARK_POINTS: &str = "library_master_points";
/// The value of [`MARK_POINTS`] for the four standard rows.
pub const MARK_STANDARD_POINTS: &str = "standard";
/// See [`MARK_MASTER`].
pub const MARK_TEXT: &str = "library_master_text";
/// The value of [`MARK_TEXT`] for a label in its box.
pub const MARK_TEXT_INSIDE: &str = "inside";
/// The value of [`MARK_TEXT`] for a label that has a place of its own (outside the box, or turned).
pub const MARK_TEXT_OWN: &str = "own";

/// The `User` row of a block arrow that stays a box: the values of its style that drew it, as [`arrow_values`] writes them. A `static`: every public constant of this crate that begins
/// `drawio_` is the name of a class of warning.
pub static ARROW_VALUES_ROW: &str = "drawio_arrow_values";

/// The names of the block arrows begin so.
const BLOCK_ARROWS: &str = "mxgraph.arrows2.";

/// The names of the flowchart annotations begin so.
const ANNOTATIONS: &str = "mxgraph.flowchart.annotation_";

/// The `User` row of a shape that was opened turned by its `direction`: `south`, `west` or `north`, the direction its frame is turned by. A `static`: every public constant of this
/// crate that begins `drawio_` is the name of a class of warning.
pub static TURNED_ROW: &str = "drawio_turned";

/// The keys of a block arrow's style that such a box keeps, in the order a save writes them.
const ARROW_KEYS: [&str; 3] = ["direction", "dy", "notch"];

/// Whether `value` is one a style may hold for the key `key` of [`ARROW_KEYS`]: one of the four directions, or a number written in digits.
fn is_arrow_value(key: &str, value: &str) -> bool {
    match key {
        "direction" => matches!(value, "east" | "west" | "north" | "south"),
        _ => parse_decimal(value).is_some() && value.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b)),
    }
}

/// What a box of the shape name `shape` keeps of its style, when it is a block arrow: `key=value` for each of `direction`, `dy` and `notch` that `value` gives a usable value of, joined
/// by `;`. `None` for a shape of another library, and for an arrow whose style sets none of them.
pub fn arrow_values<'s>(shape: &str, value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
    if !shape.starts_with(BLOCK_ARROWS) {
        return None;
    }
    let kept: Vec<String> = ARROW_KEYS.iter().filter_map(|key| value(key).filter(|v| is_arrow_value(key, v)).map(|v| format!("{key}={v}"))).collect();
    (!kept.is_empty()).then(|| kept.join(";"))
}

/// The keys and values of `kept`, a text [`arrow_values`] wrote, that may be written into a style. A drawing's file holds the text, so each is checked again, and nothing but these
/// keys with such values comes out of it.
pub fn arrow_values_of(kept: &str) -> impl Iterator<Item = (&'static str, &str)> {
    ARROW_KEYS.into_iter().filter_map(move |key| {
        let value = value_in(kept, key)?;
        is_arrow_value(key, value).then_some((key, value))
    })
}

/// The value the text `kept`, `key=value` pairs joined by `;`, gives `key`.
fn value_in<'k>(kept: &'k str, key: &str) -> Option<&'k str> {
    kept.split(';').find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
}

/// The `User` row of a BPMN or C4 shape that keeps values of its style for the save ([`box_values`], [`Row::kept_values`]). A `static`, as [`ARROW_VALUES_ROW`] is.
pub static VALUES_ROW: &str = "drawio_library_values";

/// The libraries whose shapes keep values in [`VALUES_ROW`], by how their names begin, and the keys of the style they keep, in the order a save writes them.
const KEPT_KEYS: [(&str, &[&str]); 3] = [
    ("mxgraph.bpmn.", &["direction", "outline", "symbol", "bpmnShapeType", "taskMarker", "gwType"]),
    ("mxgraph.c4.", &["direction"]),
    (ANNOTATIONS, &["direction"]),
];

/// The most bytes of a kept value: far more than the longest of draw.io's words for these keys.
const MOST_VALUE_BYTES: usize = 40;

/// The keys a shape named `shape` keeps; none for a shape of another library.
fn keys_kept_of(shape: &str) -> &'static [&'static str] {
    let found: Option<&'static [&'static str]> = KEPT_KEYS.into_iter().find(|(begins, _)| shape.starts_with(begins)).map(|(_, keys)| keys);
    found.unwrap_or_default()
}

/// Whether `value` is one a style may hold for a kept key: one of the four directions, or a word of letters, digits, `_` and `-`, so that it cannot end its pair.
fn is_kept_value(key: &str, value: &str) -> bool {
    match key {
        "direction" => is_arrow_value(key, value),
        _ => !value.is_empty() && value.len() <= MOST_VALUE_BYTES && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'),
    }
}

/// What a box of the shape name `shape` keeps of its style, when it is a BPMN or C4 shape: `key=value` for each of its library's keys that `value` gives a usable value of, joined by
/// `;`. `None` for a shape of another library, and for one whose style sets none of them.
pub fn box_values<'s>(shape: &str, value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
    // An annotation's `direction=east` is draw.io's own value: it is not kept, and a save does not write it.
    let own = |key: &str, v: &str| shape.starts_with(ANNOTATIONS) && key == "direction" && v == "east";
    let kept: Vec<String> = keys_kept_of(shape)
        .iter()
        .filter_map(|key| value(key).filter(|v| is_kept_value(key, v) && !own(key, v)).map(|v| format!("{key}={v}")))
        .collect();
    (!kept.is_empty()).then(|| kept.join(";"))
}

/// The keys and values of `kept`, the text of a [`VALUES_ROW`], that may be written into the style of a shape named `shape`. A drawing's file holds the text, so each is checked
/// again, and nothing but the library's keys with such values comes out of it.
pub fn values_of<'k>(shape: &str, kept: &'k str) -> impl Iterator<Item = (&'static str, &'k str)> + use<'k> {
    keys_kept_of(shape).iter().filter_map(move |key| {
        let value = value_in(kept, key)?;
        is_kept_value(key, value).then_some((*key, value))
    })
}

/// What a row of the table draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An instance of one of DiaCraft's built-in masters.
    Master,
    /// One of the outlines M-GEO builds, as the shape's own `Geometry`.
    Figure,
}

/// A row of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// The draw.io name: a `shape` value, or `shape|icon`.
    pub key: &'static str,
    /// The id of the master, or the name of the figure.
    pub target: &'static str,
    /// What the row draws.
    pub kind: Kind,
    /// The condition the style's values must meet, as the table writes it; `None` for a row of a name that needs none.
    pub when: Option<&'static str>,
}

/// The condition every style meets.
const ANY: &str = "any";

/// The condition of a row that every `direction` meets and that turns the master by it.
const TURNS: &str = "turns";

/// The condition of a row that has none: the shape is not turned inside its box (item 3).
const UNTURNED: &str = "direction=east";

/// What a save writes for a key that a condition asks to be above zero and that draw.io gives 0: the notch of the notched arrow and of the chevron.
const WRITTEN_ABOVE_ZERO: &str = "15";

/// What a save writes for a key a condition asks to end so, when the shape kept no value of its own: for the symbol of the older gateway form, the exclusive gateway, BPMN's plain one.
fn written_ending(end: &'static str) -> &'static str {
    if end == "Gw" { "exclusiveGw" } else { end }
}

/// What a clause of a condition asks of the value of its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Test {
    /// A number above zero: `name>0`.
    AboveZero,
    /// The number zero: `name=0`.
    Zero,
    /// One of these words, joined by `|`: `name=east|west`.
    OneOf(&'static str),
    /// A word that ends so: `name=*Gw`.
    EndsWith(&'static str),
    /// No value: `name absent`. A key draw.io gives a value of its own is never absent.
    Absent,
}

impl Test {
    /// Whether the value a key has meets the clause. A value that is no number meets neither numeric one.
    fn meets(self, value: &str) -> bool {
        match self {
            Test::AboveZero => parse_decimal(value).is_some_and(|n| n > 0.0),
            Test::Zero => parse_decimal(value) == Some(0.0),
            Test::OneOf(words) => words.split('|').any(|word| word == value),
            Test::EndsWith(end) => value.ends_with(end),
            Test::Absent => value.is_empty(),
        }
    }

    /// Whether more than one word meets the clause, so that the clause cannot say which one a file had.
    fn has_several(self) -> bool {
        match self {
            Test::OneOf(words) => words.contains('|'),
            Test::EndsWith(_) => true,
            Test::AboveZero | Test::Zero | Test::Absent => false,
        }
    }
}

/// One clause: a key of the style and what is asked of it.
fn clause(text: &'static str) -> Option<(&'static str, Test)> {
    let (name, test) = if let Some(name) = text.strip_suffix(" absent") {
        (name, Test::Absent)
    } else if let Some(name) = text.strip_suffix(">0") {
        (name, Test::AboveZero)
    } else {
        match text.split_once('=')? {
            (name, "0") => (name, Test::Zero),
            (name, words) => match words.strip_prefix('*') {
                Some(end) if !end.is_empty() && !end.contains(['*', '|']) => (name, Test::EndsWith(end)),
                None if !words.is_empty() && !words.contains('*') => (name, Test::OneOf(words)),
                _ => return None,
            },
        }
    };
    (!name.is_empty() && !name.contains(['=', '>', ' '])).then_some((name, test))
}

/// The clauses of a condition, none for `any`; `None` for a text that is no condition.
fn clauses(when: &'static str) -> Option<Vec<(&'static str, Test)>> {
    if when == ANY || when == TURNS {
        return Some(Vec::new());
    }
    when.split(';').map(clause).collect()
}

/// What a style that does not set the key `name` gives it: draw.io's own value.
fn default_of(name: &str) -> &'static str {
    match name {
        "direction" => "east",
        "notch" => "0",
        "dy" => "0.6",
        _ => "",
    }
}

impl Row {
    /// Whether the open turns the master of this row by the cell's `direction`: its condition is `turns`.
    pub fn turns(&self) -> bool {
        self.when == Some(TURNS)
    }

    /// The condition the row is chosen by: its own, or that the shape is not turned.
    fn condition(&self) -> &'static str {
        self.when.unwrap_or(UNTURNED)
    }

    /// The style keys a save writes beside the name, so that draw.io draws the shape as the row's master shows it and the file reads back as this row: each key of the condition that
    /// draw.io's own value does not meet, with a value that does. The one list of what a saved shape of a library carries back of its parameters.
    pub fn written(&self) -> Vec<(&'static str, &'static str)> {
        let all = clauses(self.condition()).unwrap_or_default();
        all.into_iter()
            .filter(|(name, test)| !test.meets(default_of(name)))
            .filter_map(|(name, test)| {
                let value = match test {
                    Test::AboveZero => WRITTEN_ABOVE_ZERO,
                    Test::Zero => "0",
                    Test::OneOf(words) => words.split('|').next()?,
                    Test::EndsWith(end) => written_ending(end),
                    // Draw.io's own value is none: there is nothing to write.
                    Test::Absent => return None,
                };
                Some((name, value))
            })
            .collect()
    }

    /// What a shape drawn by this row keeps of its style for the save, in [`VALUES_ROW`]: `key=value` for each key of the condition that several words meet, with the word `value`
    /// gives it. `None` for a row that can say all it writes, and for a library that keeps no values ([`box_values`]' two).
    pub fn kept_values<'s>(&self, value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
        let keys = keys_kept_of(self.key);
        let kept: Vec<String> = clauses(self.condition())
            .unwrap_or_default()
            .into_iter()
            .filter(|(name, test)| keys.contains(name) && test.has_several())
            .filter_map(|(name, test)| value(name).filter(|v| test.meets(v) && is_kept_value(name, v)).map(|v| format!("{name}={v}")))
            .collect();
        (!kept.is_empty()).then(|| kept.join(";"))
    }

    /// [`Row::written`], with the file's own word, which `kept` holds ([`Row::kept_values`]), for each key it still meets the row with. A drawing's file holds the text, so it is checked.
    pub fn written_from(&self, kept: Option<&str>) -> Vec<(&'static str, String)> {
        let asked = clauses(self.condition()).unwrap_or_default();
        self.written()
            .into_iter()
            .map(|(name, said)| {
                let own = kept
                    .and_then(|kept| values_of(self.key, kept).find(|(key, _)| *key == name))
                    .map(|(_, own)| own)
                    .filter(|own| asked.iter().any(|(key, test)| *key == name && test.meets(own)));
                (name, own.unwrap_or(said).to_owned())
            })
            .collect()
    }
}

/// The rows, in the file's order, and an index of them by key.
struct Table {
    rows: Vec<Row>,
    by_key: HashMap<&'static str, Vec<usize>>,
}

/// The table, parsed on the first use. A line that is not a row (blank, with fewer than three columns, of a kind or with a condition this build does not know) is left out, and so is a
/// row of a name that has a row with no condition already: it would never be chosen.
fn table() -> &'static Table {
    static PARSED: OnceLock<Table> = OnceLock::new();
    PARSED.get_or_init(|| parse(TABLE))
}

fn parse(text: &'static str) -> Table {
    let mut rows: Vec<Row> = Vec::new();
    let mut by_key: HashMap<&'static str, Vec<usize>> = HashMap::new();
    // The first line is the header.
    for line in text.lines().skip(1) {
        let mut columns = line.split('\t');
        let (Some(key), Some(target), Some(kind)) = (columns.next(), columns.next(), columns.next()) else { continue };
        let kind = match kind.trim() {
            "master" => Kind::Master,
            "figure" => Kind::Figure,
            _ => continue,
        };
        let when = columns.next().map(str::trim).filter(|c| !c.is_empty());
        if key.is_empty() || target.is_empty() || when.is_some_and(|c| clauses(c).is_none()) {
            continue;
        }
        let of_key = by_key.entry(key).or_default();
        if of_key.iter().any(|at| rows.get(*at).is_some_and(|row| row.when.is_none() || row.turns())) {
            continue;
        }
        of_key.push(rows.len());
        rows.push(Row { key, target, kind, when });
    }
    Table { rows, by_key }
}

/// Every row of the table, in the file's order.
pub fn rows() -> &'static [Row] {
    &table().rows
}

/// The rows of the key that names a shape that draw.io names `shape`, with the icon it names by `icon` (`resIcon`, `prIcon` or `grIcon`), if it has one, in the file's order:
/// `shape|icon` first, then the icon alone when it is itself a library name, then `shape`, **exactly as written**: `mxgraph.Flowchart.Decision` is no row, as in draw.io.
pub fn rows_of(shape: &str, icon: Option<&str>) -> impl Iterator<Item = &'static Row> + use<> {
    fn of(table: &'static Table, key: &str) -> Option<&'static Vec<usize>> {
        table.by_key.get(key)
    }
    let table = table();
    let found = icon
        .and_then(|icon| of(table, &format!("{shape}|{icon}")).or_else(|| icon.starts_with("mxgraph.").then(|| of(table, icon)).flatten()))
        .or_else(|| of(table, shape));
    found.into_iter().flatten().filter_map(move |at| table.rows.get(*at))
}

/// The first row of the key that names the shape ([`rows_of`]): whether the name has a row at all, whatever its style says.
pub fn find(shape: &str, icon: Option<&str>) -> Option<&'static Row> {
    rows_of(shape, icon).next()
}

/// The row that draws a cell: the first row of its key whose condition the style meets. `value` gives what the style sets for a key (`direction`, `dy`, `notch`), or
/// `None` for a key it does not set; each key is asked for once. `None` when the name has no row or none is met: the shape is the stand-in.
pub fn choose<'s>(shape: &str, icon: Option<&str>, value: impl Fn(&str) -> Option<&'s str>) -> Option<&'static Row> {
    let mut asked: Vec<(&'static str, &'s str)> = Vec::new();
    let mut read = |name: &'static str| -> &'s str {
        if let Some(&(_, held)) = asked.iter().find(|(key, _)| *key == name) {
            return held;
        }
        let held = value(name).unwrap_or_else(|| default_of(name));
        asked.push((name, held));
        held
    };
    rows_of(shape, icon).find(|row| clauses(row.condition()).is_some_and(|all| all.into_iter().all(|(name, test)| test.meets(read(name)))))
}

/// The library part of a shape name, `mxgraph.<library>`, for a name of the form `mxgraph.<library>.<shape>`; `None` for any other name.
pub fn library_of(name: &str) -> Option<&str> {
    let rest = name.strip_prefix("mxgraph.")?;
    let (library, shape) = rest.split_once('.')?;
    if library.is_empty() || shape.is_empty() {
        return None;
    }
    name.get(.."mxgraph.".len() + library.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_of_the_table_is_read_and_a_key_is_found_exactly() {
        let keys: Vec<&str> = rows().iter().map(|r| r.key).collect();
        assert!(keys.contains(&"mxgraph.flowchart.annotation_1") && keys.contains(&"mxgraph.flowchart.annotation_2"), "{keys:?}");
        assert_eq!(TABLE.lines().skip(1).filter(|l| !l.trim().is_empty()).count(), rows().len(), "every line of the file is a row");
        for row in rows() {
            assert!(rows_of(row.key, None).any(|found| found == row), "{}", row.key);
        }
        assert_eq!(find("mxgraph.Flowchart.annotation_1", None), None, "case as written");
        assert_eq!(find("mxgraph.flowchart.annotation_1 ", None), None);
        assert_eq!(find("mxgraph.flowchart.loop_limit", None), None);
        assert_eq!(find("", None), None);
    }

    /// The flowchart library's rows, by name, with their targets; `start_1` and `start_2` are the figure `ellipse`, and the six names DiaCraft has no symbol of have no row.
    #[test]
    fn the_flowchart_librarys_rows_are_the_specs() {
        let masters = [
            ("annotation_1", "bpmn.text-annotation"),
            ("annotation_2", "bpmn.text-annotation"),
            ("process", "process"),
            ("decision", "decision"),
            ("terminator", "terminator"),
            ("data", "data"),
            ("database", "flowchart-misc.database"),
            ("document", "document"),
            ("document2", "document"),
            ("multi-document", "multiple_documents"),
            ("predefined_process", "predefined_process"),
            ("manual_input", "manual_input"),
            ("manual_operation", "manual_operation"),
            ("preparation", "preparation"),
            ("on-page_reference", "on_page_reference"),
            ("off-page_reference", "off_page_reference"),
            ("display", "display"),
            ("delay", "delay"),
            ("internal_storage", "internal_storage"),
            ("stored_data", "external_data"),
            ("or", "summing_junction"),
            ("or_2", "or"),
            ("summing_function", "or"),
            ("summing_junction", "summing_junction"),
            ("collate", "flowchart-misc.collate"),
            ("sort", "flowchart-misc.sort"),
            ("merge_or_storage", "flowchart-misc.merge"),
            ("extract_or_measurement", "flowchart-misc.extract"),
            ("direct_data", "database"),
        ];
        let mut want: Vec<(String, &str, Kind)> = masters.iter().map(|(n, m)| (format!("mxgraph.flowchart.{n}"), *m, Kind::Master)).collect();
        want.extend(["start_1", "start_2"].map(|n| (format!("mxgraph.flowchart.{n}"), "ellipse", Kind::Figure)));
        for (key, target, kind) in &want {
            let row = find(key, None).unwrap_or_else(|| panic!("no row {key}"));
            assert_eq!((row.target, row.kind), (*target, *kind), "{key}");
        }
        assert_eq!(rows().iter().filter(|r| r.key.starts_with("mxgraph.flowchart.")).count(), want.len(), "no row but these");
        for none in ["loop_limit", "sequential_data", "paper_tape", "parallel_mode", "card", "transfer"] {
            assert_eq!(find(&format!("mxgraph.flowchart.{none}"), None), None, "{none} is a stand-in");
        }
    }

    /// The basic library's rows, by name, with their targets; the names DiaCraft draws no figure of have no row, and a row has no condition.
    #[test]
    fn dlib_r21_the_basic_librarys_rows_are_the_specs() {
        let masters = [
            ("rect", "rectangle"),
            ("isocube", "cube"),
            ("4_point_star_2", "star_4"),
            ("6_point_star", "decorative.star-6"),
            ("8_point_star", "decorative.star-8"),
            ("star", "decorative.star-5"),
            ("acute_triangle", "triangle"),
            ("orthogonal_triangle", "right_triangle"),
            ("pentagon", "pentagon"),
            ("octagon2", "octagon"),
            ("donut", "donut"),
            ("drop", "drop"),
            ("no_symbol", "no_symbol"),
            ("pointed_oval", "pointed_oval"),
            ("pyramid", "pyramid"),
            ("plaque", "plaque"),
            ("frame", "frame"),
            ("frame_corner", "frame_corner"),
            ("diag_stripe", "diagonal_stripe"),
            ("half_circle", "semi_circle"),
            ("cone", "cone"),
            ("cone2", "cone"),
            ("diag_snip_rect", "snip_diagonal_corner_rectangle"),
            ("diag_round_rect", "round_diagonal_corner_rectangle"),
            ("corner_round_rect", "single_round_corner_rectangle"),
            ("heart", "decorative.heart"),
            ("flash", "decorative.lightning-bolt"),
            ("smiley", "decorative.smiling-face"),
            ("moon", "decorative.moon"),
            ("sun", "decorative.sun"),
            ("wave2", "decorative.wave"),
        ];
        for (name, master) in masters {
            let row = find(&format!("mxgraph.basic.{name}"), None).unwrap_or_else(|| panic!("no row {name}"));
            assert_eq!((row.target, row.kind, row.when), (master, Kind::Master, None), "{name}");
        }
        assert_eq!(rows().iter().filter(|r| r.key.starts_with("mxgraph.basic.")).count(), masters.len(), "no row but these");
        for none in [
            "document",
            "layered_rect",
            "x",
            "tick",
            "polygon",
            "pie",
            "arc",
            "partConcEllipse",
            "cloud_rect",
            "banner",
            "obtuse_triangle",
            "three_corner_round_rect",
            "rounded_frame",
            "plaque_frame",
            "patternFillRect",
            "rectCallout",
            "roundRectCallout",
            "oval_callout",
            "cloud_callout",
            "loud_callout",
        ] {
            assert_eq!(find(&format!("mxgraph.basic.{none}"), None), None, "{none} is a stand-in");
        }
    }

    /// The condition `turns` stands alone, is met in every `direction`, writes no key, and ends the rows of its name like a row with no condition.
    #[test]
    fn dlib_r7_the_condition_turns_is_met_in_every_direction_and_ends_the_rows_of_its_name() {
        assert_eq!(clauses("turns"), Some(vec![]));
        for bad in ["turns;dy>0", "dy>0;turns", "any;turns", "turns;"] {
            assert_eq!(clauses(bad), None, "{bad:?}");
        }
        let table =
            parse("key\tmaster\tkind\tcondition\nk\tone\tmaster\tturns\nk\ttwo\tmaster\tdy>0\nj\tthree\tmaster\tdy>0\nj\tfour\tmaster\tturns\n");
        assert_eq!(table.rows.iter().map(|r| r.target).collect::<Vec<_>>(), ["one", "three", "four"], "a row after one that turns is left out");
        assert!(table.rows.iter().filter(|r| r.target == "one" || r.target == "four").all(Row::turns));
        let turning: Vec<&str> = rows().iter().filter(|r| r.turns()).map(|r| r.key).collect();
        assert_eq!(turning, ["mxgraph.flowchart.annotation_1", "mxgraph.flowchart.annotation_2"], "the two annotations, and no other row");
        for way in [None, Some("east"), Some("south"), Some("west"), Some("north"), Some("up")] {
            let found = choose("mxgraph.flowchart.annotation_2", None, |name| way.filter(|_| name == "direction"));
            assert_eq!(found.map(|r| r.target), Some("bpmn.text-annotation"), "{way:?}");
            assert_eq!(found.map(Row::written), Some(vec![]), "{way:?}: `direction` comes from the kept row, not from the condition");
        }
    }

    /// And M-KEEP: an annotation that stays a box keeps its `direction` when it is one of the three that turn, and `east` is nothing to keep.
    #[test]
    fn an_annotation_that_stays_a_box_keeps_a_direction_that_turns() {
        let style = |way: &'static str| move |key: &str| (key == "direction").then_some(way);
        let kept = |way: &'static str| box_values("mxgraph.flowchart.annotation_1", style(way));
        assert_eq!(kept("west").as_deref(), Some("direction=west"));
        assert_eq!(kept("south").as_deref(), Some("direction=south"));
        assert_eq!(kept("north").as_deref(), Some("direction=north"));
        assert_eq!(kept("east"), None);
        assert_eq!(kept("up"), None);
        assert_eq!(values_of("mxgraph.flowchart.annotation_2", "direction=west").collect::<Vec<_>>(), [("direction", "west")]);
        assert_eq!(box_values("mxgraph.bpmn.task", style("east")).as_deref(), Some("direction=east"), "the other libraries keep it as they did");
    }

    /// The row a shape named `mxgraph.arrows2.<name>` with the style values `set` is drawn by.
    fn arrow(name: &str, set: &[(&str, &str)]) -> Option<&'static str> {
        let value = |key: &str| set.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
        choose(&format!("mxgraph.arrows2.{name}"), None, value).map(|row| row.target)
    }

    /// A block arrow's master is chosen by the values of its style, an absent value being draw.io's own (`notch` 0, `dy` 0.6, `direction` east).
    #[test]
    fn dlib_r22_a_block_arrow_is_chosen_by_the_values_of_its_style() {
        // The plain arrow, by its direction.
        assert_eq!(arrow("arrow", &[]), Some("arrows.right"));
        assert_eq!(arrow("arrow", &[("direction", "east")]), Some("arrows.right"));
        assert_eq!(arrow("arrow", &[("direction", "west")]), Some("arrows.left"));
        assert_eq!(arrow("arrow", &[("direction", "north")]), Some("arrows.up"));
        assert_eq!(arrow("arrow", &[("direction", "south")]), Some("arrows.down"));
        assert_eq!(arrow("arrow", &[("dy", "0.6"), ("notch", "0"), ("direction", "north")]), Some("arrows.up"));
        assert_eq!(arrow("arrow", &[("dy", "12"), ("notch", "0.0")]), Some("arrows.right"));
        // A notch: the notched arrow, east only.
        assert_eq!(arrow("arrow", &[("notch", "15")]), Some("arrows.notched"));
        assert_eq!(arrow("arrow", &[("notch", "15"), ("direction", "south")]), None, "a notched arrow pointing down has no master");
        // No shaft: the chevron with a notch, and a stand-in (draw.io's Signal-In Arrow) without.
        assert_eq!(arrow("arrow", &[("dy", "0"), ("notch", "30")]), Some("chevron"));
        assert_eq!(arrow("arrow", &[("dy", "0"), ("notch", "30"), ("direction", "west")]), None);
        assert_eq!(arrow("arrow", &[("dy", "0"), ("notch", "0")]), None);
        assert_eq!(arrow("arrow", &[("dy", "0")]), None);
        // A value that is no number, or below zero, meets no row.
        assert_eq!(arrow("arrow", &[("notch", "deep")]), None);
        assert_eq!(arrow("arrow", &[("dy", "-1")]), None);
        assert_eq!(arrow("arrow", &[("notch", "-5")]), None);
    }

    /// The other block arrows are chosen by their name and, but for the four-way arrow, their `direction`; the names with no row are stand-ins.
    #[test]
    fn dlib_r22_the_other_block_arrows_are_chosen_by_their_name_and_direction() {
        for way in [&[][..], &[("direction", "west")]] {
            assert_eq!(arrow("twoWayArrow", way), Some("arrows.left-right"));
        }
        for way in ["north", "south"] {
            assert_eq!(arrow("twoWayArrow", &[("direction", way)]), Some("arrows.up-down"));
        }
        for (name, master) in [
            ("stripedArrow", "arrows.striped"),
            ("bendArrow", "arrows.bent"),
            ("uTurnArrow", "arrows.u-turn"),
            ("triadArrow", "arrows.left-right-up"),
        ] {
            assert_eq!(arrow(name, &[]), Some(master));
            assert_eq!(arrow(name, &[("direction", "north")]), None, "{name} pointing up has no master");
        }
        for way in ["east", "north", "west", "south"] {
            assert_eq!(arrow("quadArrow", &[("direction", way)]), Some("arrows.four-way"), "{way}");
        }
        for none in [
            "stylisedArrow",
            "sharpArrow",
            "sharpArrow2",
            "calloutArrow",
            "calloutDoubleArrow",
            "calloutQuadArrow",
            "calloutDouble90Arrow",
            "bendDoubleArrow",
            "tailedArrow",
            "tailedNotchedArrow",
            "jumpInArrow",
            "wedgeArrow",
            "wedgeArrowDashed2",
        ] {
            assert_eq!(arrow(none, &[]), None, "{none} is a stand-in");
            assert_eq!(find(&format!("mxgraph.arrows2.{none}"), None), None);
        }
        assert_eq!(rows().iter().filter(|r| r.key.starts_with("mxgraph.arrows2.")).count(), 13);
    }

    /// Item 3: a row with no condition is chosen only for a shape that `direction` does not turn.
    #[test]
    fn dlib_r8_a_row_with_no_condition_is_chosen_only_for_a_shape_that_is_not_turned() {
        let turned = |way: &'static str| move |key: &str| (key == "direction").then_some(way);
        assert_eq!(choose("mxgraph.basic.rect", None, |_| None).map(|r| r.target), Some("rectangle"));
        assert_eq!(choose("mxgraph.basic.rect", None, turned("east")).map(|r| r.target), Some("rectangle"));
        for way in ["south", "west", "north"] {
            assert_eq!(choose("mxgraph.basic.rect", None, turned(way)), None, "{way}");
        }
    }

    /// Each row can be reached again by what a save writes of it, so a saved shape reads back as the master it was.
    #[test]
    fn what_a_save_writes_of_a_row_reads_back_as_that_row() {
        for row in rows() {
            let written = row.written();
            let value = |name: &str| written.iter().find(|(k, _)| *k == name).map(|(_, v)| *v);
            assert_eq!(choose(row.key, None, value), Some(row), "{} {:?} writes {written:?}", row.key, row.when);
        }
        // The first row of a name with the shape's master is the one a save writes.
        let of = |key: &str, target: &str| rows_of(key, None).find(|r| r.target == target).map(Row::written);
        assert_eq!(of("mxgraph.arrows2.arrow", "arrows.right"), Some(vec![]));
        assert_eq!(of("mxgraph.arrows2.arrow", "arrows.left"), Some(vec![("direction", "west")]));
        assert_eq!(of("mxgraph.arrows2.arrow", "arrows.up"), Some(vec![("direction", "north")]));
        assert_eq!(of("mxgraph.arrows2.arrow", "arrows.down"), Some(vec![("direction", "south")]));
        assert_eq!(of("mxgraph.arrows2.arrow", "chevron"), Some(vec![("dy", "0"), ("notch", "15")]));
        assert_eq!(of("mxgraph.arrows2.twoWayArrow", "arrows.left-right"), Some(vec![]));
        assert_eq!(of("mxgraph.arrows2.twoWayArrow", "arrows.up-down"), Some(vec![("direction", "north")]));
        assert_eq!(of("mxgraph.arrows2.quadArrow", "arrows.four-way"), Some(vec![]));
        assert_eq!(of("mxgraph.basic.rect", "rectangle"), Some(vec![]));
        let notched = rows_of("mxgraph.arrows2.arrow", None).find(|r| r.when == Some("dy>0;notch>0;direction=east")).map(Row::written);
        assert_eq!(notched, Some(vec![("notch", "15")]));
        // A `figure` row has no condition: it is the one thing the reader draws without the engine's step.
        assert!(rows().iter().filter(|r| r.kind == Kind::Figure).all(|r| r.when.is_none()));
    }

    #[test]
    fn only_a_block_arrows_direction_and_numbers_are_kept_and_written() {
        let style = |key: &str| match key {
            "direction" => Some("south"),
            "dy" => Some("0.6"),
            "notch" => Some("deep"),
            _ => None,
        };
        assert_eq!(arrow_values("mxgraph.arrows2.arrow", style).as_deref(), Some("direction=south;dy=0.6"));
        assert_eq!(arrow_values("mxgraph.basic.rect", style), None, "no block arrow");
        assert_eq!(arrow_values("mxgraph.arrows2.arrow", |_| None), None, "nothing to keep");
        let written = |kept: &'static str| arrow_values_of(kept).collect::<Vec<_>>();
        assert_eq!(written("direction=south;dy=0.6;notch=15"), [("direction", "south"), ("dy", "0.6"), ("notch", "15")]);
        // A text a file made: no other key comes out of it, and no value a style could read as more than one.
        assert_eq!(written("fillColor=red;shape=image;image=a.png;direction=west;html=1"), [("direction", "west")]);
        assert_eq!(written("direction=up;dy=1 ;notch=nan;dyx=3;notch"), []);
        assert_eq!(written(""), []);
    }

    #[test]
    fn a_condition_is_any_or_clauses_and_a_row_with_another_text_is_left_out() {
        assert_eq!(clauses("any"), Some(vec![]));
        assert_eq!(
            clauses("dy>0;notch=0;direction=east|west"),
            Some(vec![("dy", Test::AboveZero), ("notch", Test::Zero), ("direction", Test::OneOf("east|west"))])
        );
        assert_eq!(clauses("symbol=*Gw;bpmnShapeType absent"), Some(vec![("symbol", Test::EndsWith("Gw")), ("bpmnShapeType", Test::Absent)]));
        for bad in [
            "",
            "extra",
            "=1",
            ">0",
            "dy>",
            "dy>1",
            "dy=",
            "any;dy>0",
            "dy>0;",
            "a=b>0",
            "a=*",
            "a=*x|y",
            "a=x*",
            "a=x|*y",
            " absent",
            "a b absent",
            "a=b absent",
            "absent",
        ] {
            assert_eq!(clauses(bad), None, "{bad:?}");
        }
        assert!(Test::EndsWith("Gw").meets("parallelGw") && !Test::EndsWith("Gw").meets("parallel"));
        assert!(Test::Absent.meets("") && !Test::Absent.meets("call"));
        let table =
            parse("key\tmaster\tkind\tcondition\nk\tone\tmaster\tdy>0\nk\ttwo\tmaster\tnonsense\nk\tthree\tmaster\t\nk\tfour\tmaster\tdy=0\n");
        assert_eq!(
            table.rows.iter().map(|r| (r.target, r.when)).collect::<Vec<_>>(),
            [("one", Some("dy>0")), ("three", None)],
            "a bad condition and a row after one with none are left out"
        );
    }

    /// The row a shape named `mxgraph.<name>` with the style values `set` is drawn by.
    fn drawn(name: &str, set: &[(&str, &str)]) -> Option<&'static str> {
        let value = |key: &str| set.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
        choose(&format!("mxgraph.{name}"), None, value).map(|row| row.target)
    }

    /// An event's `outline` chooses its master, under either of its two names.
    #[test]
    fn dlib_r23_an_events_outline_chooses_its_master() {
        for name in ["bpmn.event", "bpmn.shape"] {
            assert_eq!(drawn(name, &[("outline", "standard")]), Some("bpmn.start-event"), "{name}");
            for outline in ["eventInt", "eventNonint", "catching", "boundInt", "boundNonint", "throwing"] {
                assert_eq!(drawn(name, &[("outline", outline)]), Some("bpmn.intermediate-event"), "{name} {outline}");
            }
            assert_eq!(drawn(name, &[("outline", "end"), ("symbol", "terminate2")]), Some("bpmn.end-event"), "{name}");
            for outline in ["Standard", "catch", "eventInt|catching", "endx", ""] {
                assert_eq!(drawn(name, &[("outline", outline)]), None, "{name} {outline:?}");
            }
            assert_eq!(drawn(name, &[]), None, "{name} with no outline");
            assert_eq!(drawn(name, &[("outline", "end"), ("direction", "south")]), None, "{name} turned");
        }
    }

    /// A gateway is `gateway2` with any values, or the older `shape` with `outline=none` and a `symbol` ending in `Gw`.
    #[test]
    fn dlib_r23_a_gateway_is_gateway2_or_the_older_form_whose_symbol_ends_in_gw() {
        for values in [&[][..], &[("outline", "none"), ("symbol", "none"), ("gwType", "exclusive")], &[("outline", "end"), ("gwType", "parallel")]] {
            assert_eq!(drawn("bpmn.gateway2", values), Some("bpmn.gateway"), "{values:?}");
        }
        for symbol in ["parallelGw", "exclusiveGw", "complexGw", "Gw"] {
            assert_eq!(drawn("bpmn.shape", &[("outline", "none"), ("symbol", symbol)]), Some("bpmn.gateway"), "{symbol}");
        }
        for symbol in ["message", "gw", "Gwx", "parallelGw2"] {
            assert_eq!(drawn("bpmn.shape", &[("outline", "none"), ("symbol", symbol)]), None, "{symbol}");
        }
        assert_eq!(drawn("bpmn.shape", &[("outline", "none")]), None, "no symbol");
        assert_eq!(drawn("bpmn.shape", &[("symbol", "parallelGw")]), None, "no outline");
        assert_eq!(drawn("bpmn.gateway2", &[("direction", "north")]), None, "turned");
    }

    /// A task is a Task with no `bpmnShapeType`, a Sub-Process with `subprocess`, and nothing else with another; the data objects; the names with no row.
    #[test]
    fn dlib_r23_a_tasks_shape_type_chooses_its_master_and_the_data_objects_have_rows() {
        for name in ["bpmn.task", "bpmn.task2"] {
            assert_eq!(drawn(name, &[]), Some("bpmn.task"), "{name}");
            assert_eq!(drawn(name, &[("taskMarker", "user"), ("outline", "end")]), Some("bpmn.task"), "{name}");
            assert_eq!(drawn(name, &[("bpmnShapeType", "subprocess")]), Some("bpmn.sub-process"), "{name}");
            for other in ["transaction", "Subprocess", "sub"] {
                assert_eq!(drawn(name, &[("bpmnShapeType", other)]), None, "{name} {other}");
            }
            assert_eq!(drawn(name, &[("direction", "west")]), None, "{name} turned");
        }
        for name in ["bpmn.data", "bpmn.data2"] {
            assert_eq!(drawn(name, &[]), Some("bpmn.data-object"), "{name}");
            assert_eq!(drawn(name, &[("direction", "south")]), None, "{name} turned");
        }
        for none in ["bpmn.conversation2", "bpmn.swimlane", "bpmn.timer_start", "bpmn.gateway", "bpmn.Event"] {
            assert_eq!(find(&format!("mxgraph.{none}"), None), None, "{none} is a stand-in");
        }
    }

    /// The owner's question: a call activity is DiaCraft's Call Activity, though as first written gave it no row.
    #[test]
    fn a_tasks_shape_type_call_chooses_the_call_activity() {
        for name in ["bpmn.task", "bpmn.task2"] {
            assert_eq!(drawn(name, &[("bpmnShapeType", "call")]), Some("bpmn.call-activity"), "{name}");
            assert_eq!(drawn(name, &[("bpmnShapeType", "call"), ("direction", "north")]), None, "{name} turned");
            assert_eq!(row(name, "bpmn.call-activity").written_from(None), [("bpmnShapeType", "call".to_owned())], "{name}");
        }
    }

    /// The C4 library's person and containers.
    #[test]
    fn dlib_r24_the_c4_librarys_rows_are_the_specs() {
        let masters = [
            ("person", "c4.person"),
            ("person2", "c4.person"),
            ("webBrowserContainer", "c4.container"),
            ("webBrowserContainer2", "c4.container"),
            ("mobileDeviceContainer", "c4.container"),
        ];
        for (name, master) in masters {
            assert_eq!(drawn(&format!("c4.{name}"), &[]), Some(master), "{name}");
            assert_eq!(drawn(&format!("c4.{name}"), &[("direction", "east")]), Some(master), "{name}");
            assert_eq!(drawn(&format!("c4.{name}"), &[("direction", "north")]), None, "{name} turned");
        }
        assert_eq!(rows().iter().filter(|r| r.key.starts_with("mxgraph.c4.")).count(), masters.len(), "no row but these");
    }

    /// The rows of the key `mxgraph.<name>` for the master `target`.
    fn row(name: &str, target: &str) -> &'static Row {
        rows_of(&format!("mxgraph.{name}"), None).find(|r| r.target == target).unwrap_or_else(|| panic!("no row of {name} for {target}"))
    }

    /// With the owner's ruling: a save writes the values that chose the master, and where several would, the file's own, which the shape keeps.
    #[test]
    fn a_save_writes_the_files_own_value_of_a_row_that_has_several() {
        let intermediate = row("bpmn.event", "bpmn.intermediate-event");
        let gateway = row("bpmn.shape", "bpmn.gateway");
        let owned = |list: &[(&'static str, &str)]| list.iter().map(|(k, v)| (*k, (*v).to_owned())).collect::<Vec<_>>();
        // What the reader keeps: only what the row itself cannot say.
        let catching = |key: &str| (key == "outline").then_some("catching");
        assert_eq!(intermediate.kept_values(catching).as_deref(), Some("outline=catching"));
        let parallel = |key: &str| match key {
            "outline" => Some("none"),
            "symbol" => Some("parallelGw"),
            _ => None,
        };
        assert_eq!(gateway.kept_values(parallel).as_deref(), Some("symbol=parallelGw"));
        assert_eq!(row("bpmn.event", "bpmn.end-event").kept_values(|_| Some("end")), None);
        assert_eq!(row("bpmn.task", "bpmn.task").kept_values(|_| None), None);
        assert_eq!(row("arrows2.twoWayArrow", "arrows.left-right").kept_values(|_| Some("west")), None, "a block arrow keeps nothing");
        // What a save writes.
        assert_eq!(intermediate.written_from(Some("outline=catching")), owned(&[("outline", "catching")]));
        assert_eq!(intermediate.written_from(None), owned(&[("outline", "eventInt")]), "a shape with none kept has the first");
        assert_eq!(
            intermediate.written_from(Some("outline=end")),
            owned(&[("outline", "eventInt")]),
            "a kept value the row does not meet is not written"
        );
        assert_eq!(gateway.written_from(Some("symbol=parallelGw")), owned(&[("outline", "none"), ("symbol", "parallelGw")]));
        assert_eq!(gateway.written_from(None), owned(&[("outline", "none"), ("symbol", "exclusiveGw")]));
        assert_eq!(gateway.written_from(Some("symbol=a;fillColor=red")), owned(&[("outline", "none"), ("symbol", "exclusiveGw")]));
        assert_eq!(row("bpmn.event", "bpmn.start-event").written_from(None), owned(&[("outline", "standard")]));
        assert_eq!(row("bpmn.task2", "bpmn.sub-process").written_from(None), owned(&[("bpmnShapeType", "subprocess")]));
        assert_eq!(row("bpmn.task2", "bpmn.task").written_from(None), owned(&[]));
        assert_eq!(row("bpmn.gateway2", "bpmn.gateway").written_from(None), owned(&[]));
        assert_eq!(row("c4.person2", "c4.person").written_from(None), owned(&[]));
        assert_eq!(row("arrows2.arrow", "arrows.left").written_from(None), owned(&[("direction", "west")]));
    }

    /// The owner's ruling (b): a BPMN or C4 shape left as a box keeps the values that drew it, and a save writes back only those keys with such values.
    #[test]
    fn only_the_values_that_drew_a_bpmn_or_c4_box_are_kept_and_written() {
        let style = |key: &str| match key {
            "direction" => Some("south"),
            "outline" => Some("none"),
            "symbol" => Some("message"),
            "bpmnShapeType" => Some("call"),
            "taskMarker" => Some("user"),
            "gwType" => Some("a b"),
            _ => Some("red"),
        };
        assert_eq!(
            box_values("mxgraph.bpmn.shape", style).as_deref(),
            Some("direction=south;outline=none;symbol=message;bpmnShapeType=call;taskMarker=user")
        );
        assert_eq!(box_values("mxgraph.c4.person2", style).as_deref(), Some("direction=south"));
        assert_eq!(box_values("mxgraph.basic.rect", style), None, "another library");
        assert_eq!(box_values("mxgraph.bpmn.shape", |_| None), None, "nothing to keep");
        let written = |name: &str, kept: &str| values_of(name, kept).map(|(key, value)| format!("{key}={value}")).collect::<Vec<_>>();
        assert_eq!(
            written("mxgraph.bpmn.event", "outline=end;direction=north"),
            ["direction=north", "outline=end"],
            "in the order a save writes them"
        );
        assert_eq!(written("mxgraph.c4.person", "outline=end;direction=west"), ["direction=west"]);
        // A text a file made: no other key comes out of it, and no value a style could read as more than one.
        let long = format!("outline={}", "a".repeat(MOST_VALUE_BYTES + 1));
        for (name, kept) in [
            ("mxgraph.bpmn.task", "fillColor=red;shape=image;image=a.png;symbol=x y;outline=;gwType=a=b"),
            ("mxgraph.bpmn.task", long.as_str()),
            ("mxgraph.arrows2.arrow", "direction=west"),
            ("mxgraph.bpmn.task", ""),
        ] {
            assert!(written(name, kept).is_empty(), "{name} {kept}");
        }
    }

    #[test]
    fn a_row_is_found_by_its_shape_and_icon_then_by_its_icon_then_by_its_shape() {
        let table = parse(
            "key\tmaster\tkind\nmxgraph.a.shape|pod\tone\tmaster\nmxgraph.a.lambda\ttwo\tmaster\nmxgraph.a.shape\tthree\tmaster\nmxgraph.a.shape\tfour\tmaster\textra\tcolumns\nbad\tonly\nbad2\tx\tcircle\n",
        );
        assert_eq!(
            table.rows.iter().map(|r| r.target).collect::<Vec<_>>(),
            ["one", "two", "three"],
            "a short row, an unknown kind and a repeated key are left out"
        );
        let row = |key: &str| table.by_key.get(key).and_then(|at| at.first()).and_then(|at| table.rows.get(*at)).map(|r| r.target);
        assert_eq!(row("mxgraph.a.shape|pod"), Some("one"));
        assert_eq!(row("mxgraph.a.shape"), Some("three"));
    }

    #[test]
    fn the_library_of_a_name_is_its_second_part() {
        assert_eq!(library_of("mxgraph.cisco19.router"), Some("mxgraph.cisco19"));
        assert_eq!(library_of("mxgraph.aws4.resourceIcon"), Some("mxgraph.aws4"));
        assert_eq!(library_of("mxgraph.flowchart.on-page_reference"), Some("mxgraph.flowchart"));
        for none in ["mxgraph.aws4", "mxgraph.", "mxgraph..x", "mxgraph.a.", "ellipse", "", "Mxgraph.a.b", "stencil(abc)"] {
            assert_eq!(library_of(none), None, "{none:?}");
        }
    }
}
