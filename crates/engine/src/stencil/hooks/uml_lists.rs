//! **The lists a classifier's drop fills, and the handle that sets its width**,
//! on the pattern (`hooks::wireframe_lists`).
//!
//! A drop of Class, Interface or Enumeration, by a person or a program, drops a Member, a Separator and a Member of this stencil, stacks them under the header of the new classifier, makes each as wide
//! as its inside, ties them to it as its list members (`draw::container::fill_list`) and lays the list out (`draw::container::lay_out_classifier`), all in the drop's one undo step. The places are worked
//! out here as well, so that a drop is right whatever the layout finds to do. No note is added to the drop's answer.
//!
//! **Crow's Foot's Entity and Entity With Attributes** are filled the same way: a Primary Key
//! Attribute, a Primary Key Separator and two Attributes. An attribute's height follows its place (`User.ItemIndex`), so their ties are written and worked out before their heights are read.
//!
//! **UML Sequence's Alternative fragment** is filled with two Interaction operands.
//!
//! The **Resize List handle** (`Row_1`) is the one way to set a classifier's width (its locks stop the sizing handles): a drag writes the group's `Width`, from 25 mm (or `User.WidthMin` plus
//! both margins while `User.Test` is on) to 2540 mm, and keeps the left edge where it was ([`control_drag_writes`], census answer). The items take the new width by the list's layout.
//! The Alternative fragment's "Resize list" handle does the same (M8).

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use crate::draw::sheet::{Write, apply};
use crate::draw::{Follow, Problem, Reader, drop_shape_from, require_shape_indexed, write_length};
use crate::sheetview::Target;
use crate::stencil::{MasterSpec, Units, builtin_stencil};

/// A list whose drop makes its items: the master, the stencil the items are dropped from, the items in list order, and whether the items' heights follow their place in a list (their ties
/// are then written and worked out before the heights are read).
struct Filled {
    list: &'static str,
    stencil: &'static str,
    items: &'static [&'static str],
    heights_by_place: bool,
}

/// The items a classifier's drop makes, in list order: the attribute group, the separator, the operation group.
const CLASSIFIER_ITEMS: [&str; 3] = ["uml-class.member", "uml-class.separator", "uml-class.member"];

/// The items an entity's drop makes, in list order (M12): the key, the line under the keys, two attributes.
const ENTITY_ITEMS: [&str; 4] =
    ["crows-foot.primary-key-attribute", "crows-foot.primary-key-separator", "crows-foot.attribute", "crows-foot.attribute"];

const fn classifier(list: &'static str) -> Filled {
    Filled { list, stencil: "uml-class", items: &CLASSIFIER_ITEMS, heights_by_place: false }
}

const fn entity(list: &'static str) -> Filled {
    Filled { list, stencil: "crows-foot", items: &ENTITY_ITEMS, heights_by_place: true }
}

/// The operands an alternative fragment's drop makes.
const OPERAND_ITEMS: [&str; 2] = ["uml-sequence.interaction-operand", "uml-sequence.interaction-operand"];

const fn alternative(list: &'static str) -> Filled {
    Filled { list, stencil: "uml-sequence", items: &OPERAND_ITEMS, heights_by_place: false }
}

/// The lists a drop fills: UML Class's three classifiers, Crow's Foot's two entities and UML Sequence's alternative fragment.
const LISTS: [Filled; 6] = [
    classifier("uml-class.class"),
    classifier("uml-class.interface"),
    classifier("uml-class.enumeration"),
    entity("crows-foot.entity"),
    entity("crows-foot.entity-with-attributes"),
    alternative("uml-sequence.alternative-fragment"),
];

/// What a drop of the built-in master `id` fills, if it fills a list.
fn filled(id: &str) -> Option<&'static Filled> {
    LISTS.iter().find(|filled| filled.list == id)
}

/// The hidden masters whose id drops a list master: Entity with Keys drops an Entity, which makes its items.
const FOLDED: [&str; 1] = ["crows-foot.entity-with-keys"];

/// The control row of the Resize List handle (M8).
const HANDLE: &str = "Row_1";

/// The narrowest and the widest a drag may make a classifier while `User.Test` is FALSE, in millimetres on the master's paper (census answer).
const FLOOR_MM: f64 = 25.0;
const CEILING_MM: f64 = 2540.0;

/// A millimetre in the drawing's units.
const MM_PER_INCH: f64 = 25.4;

/// The height of the Separator the master holds, and the height of the one a US Class holds (1/32 in), both on paper, in inches. The Member and the Separator have no US master.
const SEPARATOR_IN: f64 = 1.0 / MM_PER_INCH;
const US_SEPARATOR_IN: f64 = 0.03125;

/// Two lengths nearer than this are the same: no cell is written for a difference that is none.
const SAME: f64 = 1e-9;

/// Whether a drop of the built-in master `id` makes more shapes than its own (a test that counts the shapes of one drop passes them over), and whether its handle is the Resize List handle.
pub(super) fn fills_on_drop(id: &str) -> bool {
    filled(id).is_some() || FOLDED.contains(&id)
}

/// Whether the master `id` has the Resize List handle's law ([`control_drag_writes`]): the lists a drop fills, not the hidden masters folded into one.
pub(super) fn resizes_by_handle(id: &str) -> bool {
    filled(id).is_some()
}

/// The cell of the `User` row `name`.
fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// A length of the shape: 0 where it reads none or a value that is no number.
fn finite(n: f64) -> f64 {
    if n.is_finite() { n } else { 0.0 }
}

/// After the drop of the master `master` as the shape `id` of `page`: the items of a classifier, for any other master nothing. `above` is the greatest `ID` of the page, which the new items' are above.
/// The items join the active layers as every new shape does. → the items made, in list order.
pub(super) fn on_drop(doc: &mut Document, page: u32, id: u32, master: &str, above: u32) -> Result<Vec<u32>, Problem> {
    let Some(filled) = filled(master) else { return Ok(Vec::new()) };
    let masters = builtin_stencil(filled.stencil).map(|s| s.masters()).unwrap_or_default();
    let list = SheetRef::Shape(require_shape_indexed(doc, page, id)?);
    // The inside of the classifier: its left edge and its middle, the header's height, the margin and spacing the list holds (all lengths of the drawing, the drop scale's factor included). The edge and
    // the middle are read off the box whatever the local pin is (a classifier's is its bottom left corner); a new drop is upright.
    let (left, across, middle, inside, header, margin, spacing) = {
        let read = Reader::new(doc);
        let width = read.number(&list, "Width");
        let left = read.number(&list, "PinX") - read.number(&list, "LocPinX");
        let middle = read.number(&list, "PinY") - read.number(&list, "LocPinY") + read.number(&list, "Height") / 2.0;
        let margin = finite(read.addr_number(&list, &user("msvSDContainerMargin"))).max(0.0);
        let header = finite(read.addr_number(&list, &user("HdrHgt"))).max(0.0);
        let spacing = finite(read.addr_number(&list, &user("msvSDListSpacing"))).max(0.0);
        (finite(left), finite(left + width / 2.0), finite(middle), finite(width - 2.0 * margin).max(0.0), header, margin, spacing)
    };
    let mut next = above.max(id);
    let mut made = Vec::with_capacity(filled.items.len());
    for item in filled.items {
        let spec = masters.iter().find(|m| m.id == *item).ok_or_else(|| Problem::failed(format!("no master {item}")))?;
        // The item is dropped at the list's left edge, at its master's size on this page, and moved to its place.
        let info = drop_shape_from(doc, page, spec, (left, middle), next, Follow::Page, Some(filled.stencil))?;
        next = next.max(info.id);
        crate::draw::layers::join_active(doc, page, info.id)?;
        made.push(info.id);
    }
    // The width first: a Member's height is its text's at that width.
    let mut written = Vec::with_capacity(made.len());
    for item in &made {
        let sheet = SheetRef::Shape(require_shape_indexed(doc, page, *item)?);
        write_length(doc, &sheet, "Width", inside)?;
        written.push((sheet, CellAddr::direct("Width")));
    }
    // The US Class's Separator is 1/32 in where the Separator master is 1 mm: it keeps the drop's own factor, which the master's height carries.
    if master == "uml-class.class"
        && Units::of_page(doc, page) == Units::Us
        && let Some(separator) = made.get(1)
    {
        let sheet = SheetRef::Shape(require_shape_indexed(doc, page, *separator)?);
        let tall = finite(Reader::new(doc).number(&sheet, "Height")) * (US_SEPARATOR_IN / SEPARATOR_IN);
        if tall > SAME {
            write_length(doc, &sheet, "Height", tall)?;
            written.push((sheet, CellAddr::direct("Height")));
        }
    }
    crate::draw::drop_scale::recalculate(doc, page, written)?;
    // An entity's items are as tall as their place in a list says: they are tied to it, and their ties worked out, before their heights are read.
    if filled.heights_by_place {
        crate::draw::container::fill_list(doc, page, id, &made)?;
        work_out_ties(doc, page, id, &made)?;
    }
    let mut heights = Vec::with_capacity(made.len());
    for item in &made {
        let sheet = SheetRef::Shape(require_shape_indexed(doc, page, *item)?);
        heights.push(finite(Reader::new(doc).number(&sheet, "Height")).max(0.0));
    }
    // The header, the margin, the items and their spacing, the margin. The drop keeps its middle where it was let go (the drag ghost and the drop's answer are the classifier it makes,
    // U49); a later layout keeps the top edge.
    let gaps = spacing * made.len().saturating_sub(1) as f64;
    let tall = finite(header + margin * 2.0 + heights.iter().sum::<f64>() + gaps);
    let top = middle + tall / 2.0;
    let mut under = top - header - margin;
    for (place, (item, height)) in made.iter().zip(&heights).enumerate() {
        let sheet = SheetRef::Shape(require_shape_indexed(doc, page, *item)?);
        if place > 0 {
            under -= spacing;
        }
        // Nothing reads a pin of an item before the drop's own recalculation, so no pass is made for them here (a preview of the drop costs what it must, U49).
        for (name, value) in [("PinX", left + margin + inside / 2.0), ("PinY", under - height / 2.0)] {
            write_length(doc, &sheet, name, value)?;
        }
        under -= height;
    }
    // The parts and the points of the classifier follow its height.
    if (tall - finite(Reader::new(doc).number(&list, "Height"))).abs() > SAME {
        write_length(doc, &list, "Height", tall)?;
        crate::draw::drop_scale::recalculate(doc, page, vec![(list.clone(), CellAddr::direct("Height"))])?;
        keep_middle(doc, page, id, (across, middle))?;
    }
    if !filled.heights_by_place {
        crate::draw::container::fill_list(doc, page, id, &made)?;
    }
    crate::draw::container::lay_out_classifier(doc, page, id)?;
    work_out_ties(doc, page, id, &made)?;
    Ok(made)
}

/// The ties are written after a recalculation, and the cells that read them (a Member's `User.ContainerMargin` through `LISTSHEETREF()`, a Separator's or an attribute's `User.ItemIndex` by
/// `LISTORDER()`) are worked out on a commit, so one is made here of the ties of the list `id` and its items `made` themselves: without it the drop would save the values of before they joined.
fn work_out_ties(doc: &mut Document, page: u32, id: u32, made: &[u32]) -> Result<(), Problem> {
    let mut ties = Vec::with_capacity(made.len() + 1);
    for tied in std::iter::once(id).chain(made.iter().copied()) {
        ties.push((SheetRef::Shape(require_shape_indexed(doc, page, tied)?), CellAddr::direct("Relationships")));
    }
    crate::draw::drop_scale::recalculate(doc, page, ties)
}

/// Puts the pin of the new classifier `id` where its box has its middle at `at` again: a height written on a box that grows from its local pin at a corner moves its middle. A pin a formula holds
/// (a hold to a guide, whose formula keeps the edge it holds) is left to its formula.
fn keep_middle(doc: &mut Document, page: u32, id: u32, at: (f64, f64)) -> Result<(), Problem> {
    let found = require_shape_indexed(doc, page, id)?;
    let constant = |name: &str| doc.shape(&found).is_some_and(|shape| shape.sheet.cell(name).is_some_and(|cell| !cell.owns_formula()));
    if constant("PinX") && constant("PinY") {
        crate::draw::drop_scale::recentre(doc, page, &found, at)?;
    }
    Ok(())
}

/// The `LocPinX` the shape `id` reads once its `Width` is `new`: written as the drag writes it, past any lock, on a copy of the drawing (which shares everything but what is written).
fn local_pin_after(doc: &Document, page: u32, id: u32, sheet: &SheetRef, new: f64) -> Option<f64> {
    let target = Target::from_params(&json!({ "page": page, "id": id })).ok()?;
    let width = Write { target, addr: CellAddr::direct("Width"), text: format!("{new} in"), force: true };
    let mut tried = doc.clone();
    apply(&mut tried, &[width], true).ok()?;
    Some(Reader::new(&tried).number(sheet, "LocPinX")).filter(|pin| pin.is_finite())
}

/// The writes of a drag of the Resize List handle `row` of the classifier `id` of `page` by `delta` (the local distance asked), as one `sheet.set_cells` request; `None` leaves any other row, and any
/// other master, to the generic rule. The width becomes the handle's distance from the left edge, held from 25 mm (or `User.WidthMin` plus both margins while `User.Test` is on) to
/// 2540 mm, and the left edge stays where it is (census answer). The writes are forced past the list's own size locks, which stop a person's resize and not the handle's.
pub(super) fn control_drag_writes(spec: &MasterSpec, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Value> {
    if !(resizes_by_handle(spec.id) && row.eq_ignore_ascii_case(HANDLE)) {
        return None;
    }
    let at = doc.find_shape(Owner::Page(page), id)?;
    let sheet = SheetRef::Shape(at);
    let handle_x = CellAddr::in_row("Control", None, RowKey::name(HANDLE), "X");
    let read = Reader::new(doc);
    let (width, pin_x, pin_y) = (read.number(&sheet, "Width"), read.number(&sheet, "PinX"), read.number(&sheet, "PinY"));
    let wanted = read.addr_number(&sheet, &handle_x) + delta.0;
    // Census answer: the handle's `BOUND` holds 25 mm to 2540 mm while `User.Test` is FALSE, and `User.WidthMin` plus both margins to 2540 mm while it is TRUE. The two ends
    // are paper lengths and follow the shape's drop factor; a `User.Test` that reads none or no number is FALSE.
    let scale = read.number(&sheet, "DropOnPageScale");
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let margin = finite(read.addr_number(&sheet, &user("msvSDContainerMargin"))).max(0.0);
    let least = if read.addr_number(&sheet, &user("Test")) != 0.0 {
        finite(read.addr_number(&sheet, &user("WidthMin"))) + 2.0 * margin
    } else {
        FLOOR_MM / MM_PER_INCH * scale
    };
    let most = CEILING_MM / MM_PER_INCH * scale;
    if !(wanted.is_finite() && width.is_finite() && pin_x.is_finite() && pin_y.is_finite()) {
        return None;
    }
    let new = wanted.max(least).min(most);
    // The left edge stays: the pin goes along the shape's own x axis as far as the local pin does, whatever the formula of `LocPinX` (a ShapeSheet edit may make it any). Where it cannot be
    // tried, the local pin is taken to keep its share of the width, as the master's does.
    let old_pin = finite(read.number(&sheet, "LocPinX"));
    let share = if width > SAME { old_pin / width } else { 0.5 };
    let along = local_pin_after(doc, page, id, &sheet, new).map_or_else(|| (new - width) * finite(share), |new_pin| new_pin - old_pin);
    let angle = finite(read.number(&sheet, "Angle"));
    let mirrored = if read.number(&sheet, "FlipX") != 0.0 { -1.0 } else { 1.0 };
    let (move_x, move_y) = (along * angle.cos() * mirrored, along * angle.sin() * mirrored);
    let write = |cell: &str, formula: String| json!({"page": page, "id": id, "cell": cell, "formula": formula, "force": true});
    let mut writes = vec![write("Width", format!("{new} in"))];
    if move_x.abs() > SAME {
        writes.push(write("PinX", format!("{} in", pin_x + move_x)));
    }
    if move_y.abs() > SAME {
        writes.push(write("PinY", format!("{} in", pin_y + move_y)));
    }
    // A handle that holds a length of its own (a person wrote its cell in the ShapeSheet) would stay behind: it takes the formula that follows the width.
    let follows = Resolver::new(doc)
        .resolve(&sheet, &handle_x)
        .and_then(|found| found.formula.cell)
        .and_then(|cell| cell.formula.text())
        .is_some_and(|text| text.trim() == "Width");
    if !follows {
        writes.push(write(&format!("Controls.{HANDLE}.X"), "Width".to_owned()));
    }
    Some(json!({ "writes": writes }))
}
