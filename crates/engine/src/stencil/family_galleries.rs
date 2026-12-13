//! **The data graphic legend's parts** (0.2.6): a hidden stencil of six masters, series 750, from which a legend of the
//! data graphics is built: an outer list, a field container and an inner list (the structures), and the colour-by-value, icon and text items (the entries). None is offered in More Shapes or the
//! Shapes window; each drops by its id. The masters are DiaCraft's own drawings of the words of the spec (M18): nothing is traced.
//!
//! * (the lead's decision on the spec's Q1). The spec names the stencil `legend`, which the Legend Shapes of Business already use, so this stencil is [`STENCIL`] (`data-legend`), and
//!   its masters `data-legend.outer-list` and so on. The id is written once, in the macro [`legend_id`]: a ruling that renames it is one change.
//! * S-R4, M4, M9, M12. Each part carries the structure cells the tester read (`User.msvStructureType`, the categories it requires, excludes and names, the list's direction
//!   and spacing, the container's margin), its role (`User.msvDGLegendShapeType`) and its locks. The outer list and the field container are groups of a body and a heading that shows the
//!   legend's text (`User.msvDGLegendText`, a field); the inner list is one shape; an entry is a group of its mark (a swatch, an icon or none) and its label.
//! * S-R7, in `draw/container`. The outer list takes only a part of the category `LegendContainer` (a field container), so an ordinary shape dropped on it does
//!   not join it, and Add to Underlying Container naming it is refused; a field container and an inner list take an ordinary shape when the call names them.
//! * S-R3. Every part has the metric and the US size the tester read, each a variant of its own.
//! * **The legend built of them** (`draw/data_graphic/legend.rs`): Insert Legend drops the parts by their ids and lays the lists out once, when the legend is made. **Not built** (each
//!   spec field that is `not seen`): the reference's own entries, which the census has not read yet, and the layout of a list of anything but lanes after an edit (a list's members lie where they are put).

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Row, RowKey, Rows, Section, Shape, ShapeType, Sheet, Text, TextPart, Value};

use super::family::{Alias, Family};
use super::family_general::figure::{self, Facts, Kind, Member, Path, Pen};
use super::meta::{Catalog, Points, Size, Sizes, UserRow, UserValue, mm};
use super::{MASTER_SHAPE_ID, MasterSpec, More, Outline, StencilSpec, Units, number_text, tree};

/// The id of the stencil, written once.
macro_rules! legend_id {
    () => {
        "data-legend"
    };
    ($master:literal) => {
        concat!("data-legend", ".", $master)
    };
}

/// The stencil's id.
pub(crate) const STENCIL: &str = legend_id!();

/// The series of the stencil: the first of the band 750 to 759 (`` brief).
const SERIES: u16 = 750;

/// A master the stencil does not show: a part a command builds.
static HIDDEN: More = More { dress: None, hidden: true, brings: &[] };

/// The placeholder outline the finisher draws over.
const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

const MM_PER_INCH: f64 = 25.4;

/// One part: id, name, the reference's name (the import key), its place in the reference, the metric size in millimetres, the US size in inches.
type Part = (&'static str, &'static str, &'static str, u16, (f64, f64), (f64, f64));

/// The six parts in DiaCraft's order (S-R6).
const PARTS: [Part; 6] = [
    (legend_id!("outer-list"), "Outer list", "Outer list", 1, (25.0, 25.4), (1.0, 1.0)),
    (legend_id!("field-container"), "Field container", "Field container", 2, (25.0, 25.4), (1.0, 1.0)),
    (legend_id!("inner-list"), "Inner list", "Inner list", 3, (25.0, 6.0), (1.0, 0.25)),
    (legend_id!("color-by-value-item"), "Colour-by-value item", "CBV item", 4, (17.0, 5.0), (0.7, 0.2)),
    (legend_id!("icon-item"), "Icon item", "Icon item", 5, (17.0, 5.0), (0.7, 0.2)),
    (legend_id!("text-item"), "Text item", "Text item", 6, (12.0, 4.8), (0.5, 0.188_976_378)),
];

const fn master(place: usize) -> MasterSpec {
    let (id, name, _, _, size, _) = PARTS[place];
    MasterSpec {
        identity: (SERIES, place as u16 + 1),
        id,
        name,
        width: size.0 / MM_PER_INCH,
        height: size.1 / MM_PER_INCH,
        outline: FIGURE,
        points: &[],
        more: &HIDDEN,
    }
}

static MASTERS: [MasterSpec; 6] = [master(0), master(1), master(2), master(3), master(4), master(5)];

const NAMES: [(&str, &str); 6] = [
    (PARTS[0].0, PARTS[0].1),
    (PARTS[1].0, PARTS[1].1),
    (PARTS[2].0, PARTS[2].1),
    (PARTS[3].0, PARTS[3].1),
    (PARTS[4].0, PARTS[4].1),
    (PARTS[5].0, PARTS[5].1),
];

const STENCIL_NAMES: [(&str, &str); 1] = [(STENCIL, "Legend parts")];

/// The hidden stencil: filed under Drawing Aids, offered nowhere, with no Quick Shapes.
static STENCILS: [StencilSpec; 1] = [StencilSpec::closed(STENCIL, STENCIL_NAMES[0].1, &tree::DRAWING_AIDS, &MASTERS).quick(&[])];

/// The reference's name of a part that DiaCraft names otherwise: a drawing's master of that name is this part (S-R2).
const ALIASES: [Alias; 1] = [Alias::name("CBV item", PARTS[3].0)];

/// A text `User` row.
const fn text(name: &'static str, value: &'static str) -> UserRow {
    UserRow { name, value: UserValue::Text(value) }
}

/// A `User` row that holds a number or a truth.
const fn value(name: &'static str, formula: &'static str) -> UserRow {
    UserRow { name, value: UserValue::Formula(formula) }
}

/// The rows a container of the program's kind carries (S-R4, M12), with the margin and the resize of each.
macro_rules! container_rows {
    ($margin:literal, $resize:literal, $required:literal) => {
        [
            value("msvSDContainerMargin", $margin),
            value("msvSDContainerResize", $resize),
            value("msvSDContainerLocked", "FALSE"),
            value("msvSDContainerNoHighlight", "FALSE"),
            value("msvSDContainerNoRibbon", "TRUE"),
            value("msvSDContainerStyle", "1"),
            value("msvSDContainerStyleCount", "1"),
            text("msvSDContainerRequiredCategories", $required),
            value("msvSDHeadingStyle", "1"),
            value("msvSDHeadingStyleCount", "1"),
            value("msvSDMembersOnHiddenLayer", "TRUE"),
            value("msvNoSubprocess", "1"),
            value("visAutoExpand", "1"),
        ]
    };
}

const fn join<const A: usize, const B: usize, const N: usize>(a: [UserRow; A], b: [UserRow; B]) -> [UserRow; N] {
    let mut out = [value("", ""); N];
    let mut i = 0;
    while i < A {
        out[i] = a[i];
        i += 1;
    }
    let mut j = 0;
    while j < B {
        out[A + j] = b[j];
        j += 1;
    }
    out
}

const OUTER_OWN: [UserRow; 8] = [
    value("msvThemeEffects", "0"),
    text("msvShapeCategories", "NonCFF"),
    text("msvStructureType", "List"),
    text("msvSDListRequiredCategories", "LegendContainer"),
    value("msvSDListDirection", "0"),
    value("msvSDListSpacing", "0"),
    text("msvDGLegendShapeType", "OuterList"),
    text("msvDGLegendText", ""),
];
static OUTER_ROWS: [UserRow; 21] = join(container_rows!("0", "1", "LegendContainer"), OUTER_OWN);

const FIELD_OWN: [UserRow; 5] = [
    value("msvThemeEffects", "0"),
    text("msvShapeCategories", "LegendContainer;NonCFF"),
    text("msvStructureType", "Container"),
    text("msvDGLegendShapeType", "Container"),
    text("msvDGLegendText", ""),
];
// The margin is 0.1875 in (M12).
static FIELD_ROWS: [UserRow; 18] = join(container_rows!("0.1875", "2", ""), FIELD_OWN);

/// The inner list's rows: the spacing is 1.5 mm (M12), in inches.
static INNER_ROWS: [UserRow; 13] = [
    text("msvShapeCategories", "CalloutList;NonCFF"),
    text("msvStructureType", "List"),
    value("msvSDContainerMargin", "0"),
    value("msvSDContainerNoRibbon", "TRUE"),
    text("msvSDListExcludedCategories", "LegendContainer"),
    value("msvSDListDirection", "2"),
    value("msvSDListSpacing", "0.059055118"),
    value("msvSDListAlignment", "0"),
    value("msvSDMembersOnHiddenLayer", "TRUE"),
    value("visAutoExpand", "1"),
    value("RTL", "FALSE"),
    text("msvDGLegendShapeType", "InnerList"),
    value("msvNoSubprocess", "1"),
];

/// An entry's swatch, icon and size rows are 5 mm (M12), in inches.
static CBV_ROWS: [UserRow; 5] = [
    text("msvShapeCategories", "NonCFF"),
    text("msvDGLegendText", ""),
    value("msvNoSubprocess", "1"),
    text("msvDGLegendShapeType", "CBVItem"),
    value("Size", "0.196850394"),
];
static ICON_ROWS: [UserRow; 6] = [
    text("msvShapeCategories", "NonCFF"),
    text("msvDGLegendText", ""),
    value("msvNoSubprocess", "1"),
    text("msvDGLegendShapeType", "IconItem"),
    value("msvDGLegendIconWidth", "0.196850394"),
    value("msvDGLegendIconHeight", "0.196850394"),
];
static TEXT_ROWS: [UserRow; 4] =
    [text("msvShapeCategories", "NonCFF"), text("msvDGLegendText", ""), value("msvNoSubprocess", "1"), text("msvDGLegendShapeType", "TextItem")];

/// What no source says of the parts, and what is not built.
const UNKNOWN: &[&str] = &[
    "what a double-click does",
    "the least size",
    "the legend the data graphics' Insert Legend builds of these parts: its order and what each entry shows (not read yet)",
];

const fn catalog(place: usize, user: &'static [UserRow]) -> Catalog {
    let (_, _, _, _, metric, us) = PARTS[place];
    Catalog {
        sizes: Sizes::Variants { us: Size { width: us.0, height: us.1 }, metric: mm(metric.0, metric.1) },
        user,
        points: Points::Observed(0),
        unknown: UNKNOWN,
        ..Catalog::NONE
    }
}

static CATALOGS: [Catalog; 6] = [
    catalog(0, &OUTER_ROWS),
    catalog(1, &FIELD_ROWS),
    catalog(2, &INNER_ROWS),
    catalog(3, &CBV_ROWS),
    catalog(4, &ICON_ROWS),
    catalog(5, &TEXT_ROWS),
];

static CATALOG: [((u16, u16), &Catalog); 6] = [
    ((SERIES, 1), &CATALOGS[0]),
    ((SERIES, 2), &CATALOGS[1]),
    ((SERIES, 3), &CATALOGS[2]),
    ((SERIES, 4), &CATALOGS[3]),
    ((SERIES, 5), &CATALOGS[4]),
    ((SERIES, 6), &CATALOGS[5]),
];

/// What the spec records of each part for the pen: its kind, sizes and locks (M4, M5, M9).
const fn facts(place: usize, kind: Kind, locks: &'static [&'static str], search: &'static str) -> Facts {
    let (id, name, imported, reference_place, metric_mm, us) = PARTS[place];
    Facts {
        id,
        name,
        imported,
        place: place as u16 + 1,
        reference_place,
        kind,
        metric_mm,
        us_in: Some((us.0, us.1, 1)),
        vector_mm: None,
        points: &[],
        handles: &[],
        locks,
        actions: &[],
        user: &[],
        search,
    }
}

static FACTS: [Facts; 6] = [
    facts(0, Kind::Group(2), &["LockWidth", "LockHeight", "LockRotate", "LockGroup"], "legend list data graphic"),
    facts(1, Kind::Group(2), &["LockRotate", "LockGroup"], "legend field container"),
    facts(2, Kind::TwoD, &["LockRotate", "LockFormat", "LockTextEdit"], "legend list entries"),
    facts(3, Kind::Group(2), &["LockGroup"], "legend colour by value swatch"),
    facts(4, Kind::Group(2), &["LockGroup"], "legend icon entry"),
    facts(5, Kind::Group(1), &["LockGroup"], "legend text entry"),
];

pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &NAMES,
    series: &[(STENCIL, SERIES)],
    catalog: &CATALOG,
    aliases: &ALIASES,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// The ids of the six parts, in order.
#[cfg(test)]
pub(super) fn own_ids() -> impl Iterator<Item = &'static str> {
    PARTS.iter().map(|part| part.0)
}

/// The search words of a part, `""` for any other master.
fn keywords(id: &str) -> &'static str {
    FACTS.iter().find(|f| f.id == id).map_or("", |f| f.search)
}

/// The place of the part `spec` is, among the six; `None` for any other master.
fn place_of(spec: &MasterSpec) -> Option<usize> {
    let (series, at) = spec.identity;
    let place = usize::from(at.checked_sub(1)?);
    (series == SERIES && PARTS.get(place).is_some_and(|p| p.0 == spec.id)).then_some(place)
}

/// A number with no unit.
fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A length on paper, in points.
fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// The whole box of the group, drawn with no fill and no line: a member that only holds words (a file draws a member with no figure as a box).
fn unpainted() -> Path {
    let mut path = Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    path.fill = false;
    path.stroke = false;
    path
}

/// A frame of a member as shares of the group: its left and bottom edges and its width and height.
fn frame(left: f64, bottom: f64, width: f64, height: f64) -> Option<[String; 4]> {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let share = |n: f64| number_text(n);
    Some([
        format!("{g}!Width*{}", share(left + width / 2.0)),
        format!("{g}!Height*{}", share(bottom + height / 2.0)),
        format!("{g}!Width*{}", share(width)),
        format!("{g}!Height*{}", share(height)),
    ])
}

/// The share of an entry's width its mark takes, and where its label starts (M6: the label's block is 0.706 of the box from 0.294).
const MARK_SHARE: f64 = 0.294;
/// The share of a structure's height its heading takes (M4: 0.295 in of 1 in).
const HEADING_SHARE: f64 = 0.295;

/// The members of a part, in order: its look (M18) and, last, the member that holds its words.
fn members(place: usize) -> Vec<Member> {
    let mut words = Member::new("Text", vec![unpainted()]);
    match place {
        // The outer list: no border of its own; a heading at the top.
        0 => {
            words.frame = frame(0.0, 1.0 - HEADING_SHARE, 1.0, HEADING_SHARE);
            vec![Member::new("Body", vec![unpainted()]), words.text_size(11.0)]
        }
        // A field container: a box, and its field's name as a heading band.
        1 => {
            let mut band = Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
            band.fill = false;
            words.paths = vec![band];
            words.frame = frame(0.0, 1.0 - HEADING_SHARE, 1.0, HEADING_SHARE);
            let mut body = Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
            body.fill = false;
            vec![Member::new("Body", vec![body]), words.text_size(11.0)]
        }
        // A colour-by-value entry: a square swatch, its label to the right.
        3 => {
            let mut swatch = Member::new("Swatch", vec![Path::shares(&[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)])]).tinted(-25);
            swatch.frame = frame(0.0, 0.0, MARK_SHARE, 1.0);
            words.frame = frame(MARK_SHARE, 0.02, 1.0 - MARK_SHARE, 0.96);
            vec![swatch, words.text_size(8.0)]
        }
        // An icon entry: a round mark, its label to the right.
        4 => {
            let mut icon = Member::new("Icon", vec![Path::full_ellipse()]).tinted(-50);
            icon.frame = frame(0.1 * MARK_SHARE, 0.1, 0.8 * MARK_SHARE, 0.8);
            words.frame = frame(MARK_SHARE, 0.02, 1.0 - MARK_SHARE, 0.96);
            vec![icon, words.text_size(8.0)]
        }
        // A text entry: a label alone.
        _ => vec![words.text_size(8.0)],
    }
}

/// The field a heading or a label shows: the legend's text of the part (`User.msvDGLegendText`), empty on drop.
fn legend_field() -> (Arc<Section>, Arc<Text>) {
    let row = Arc::new(Row {
        ix: Some(0),
        cells: [
            ("Value", Cell::with_formula(&format!("Sheet.{MASTER_SHAPE_ID}!User.msvDGLegendText"), None)),
            ("Format", Cell::constant(Value::from_text("@")).with_unit("STR")),
            ("Type", number(0.0)),
        ]
        .into_iter()
        .map(|(n, c)| (CellName::new(n), c))
        .collect(),
        ..Row::default()
    });
    let section = Section { rows: Rows::from(vec![row]), ..Section::new("Field", None) };
    (Arc::new(section), Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from("") }], ..Text::default() }))
}

/// Writes a cell of a master being built: the names are the builder's own, so the model refuses none.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// The words' format of the member that holds them (M6): left or centred, in the middle, with the margins the spec gives, and the field.
fn word_cells(place: usize, member: &mut Shape) {
    let (align, margin) = match place {
        1 => (1.0, 4.0),
        0 => (0.0, 4.0),
        _ => (0.0, 2.0),
    };
    let (fields, text) = legend_field();
    let sheet = Arc::make_mut(&mut member.sheet);
    put(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), number(align));
    put(sheet, &CellAddr::direct("VerticalAlign"), number(1.0));
    for side in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(sheet, &CellAddr::direct(side), points(margin));
    }
    sheet.push_section(fields);
    member.text = Some(text);
}

/// The style cells the tester read (M13): the line is 0.75 pt; the inner list has no line.
fn style(place: usize, sheet: &mut Sheet) {
    put(sheet, &CellAddr::direct("LineWeight"), points(0.75));
    put(sheet, &CellAddr::direct("LinePattern"), number(if place == 2 { 0.0 } else { 1.0 }));
    put(sheet, &CellAddr::direct("FillPattern"), number(1.0));
}

/// The finisher of the family: draws a part with the General batch's pen and gives it its words, its kind and its style.
fn finish(spec: &MasterSpec, _units: Units, shape: &mut Shape) {
    let Some(place) = place_of(spec) else { return };
    let Some(facts) = FACTS.get(place) else { return };
    let mut pen = Pen::new(facts);
    if place == 2 {
        // The inner list is one shape: a box of its own, no words (its text is locked, M6).
        pen.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]));
        pen.text_points(12.0);
    } else {
        for member in members(place) {
            pen.member(member);
        }
    }
    figure::apply(pen, shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    style(place, sheet);
    if place < 3 {
        // A structure is neither placed nor routed by a layout (M12, `ObjType` 4).
        put(sheet, &CellAddr::direct("ObjType"), number(4.0));
    }
    if shape.kind == ShapeType::Group {
        put(Arc::make_mut(&mut shape.sheet), &CellAddr::direct("IsTextEditTarget"), number(0.0));
        let last = shape.children.len().saturating_sub(1);
        if let Some(member) = shape.children.get_mut(last) {
            word_cells(place, Arc::make_mut(member));
        }
    }
}

#[cfg(test)]
mod tests;
