//! **Reading an extrusion back** (the owner's rulings (b), Q-ODGEXTRUDE (a) and (a)): the effect cells a custom
//! shape's `draw:enhanced-geometry` gives. A shape with none of DiaCraft's data of an extrusion, one of another program, gets every cell the markup says. A shape DiaCraft wrote keeps the cells its
//! data carries while the attributes are as they were written, part by part, and what another program changed is read from the markup. An extrusion made from values the shape takes from its theme,
//! master or style sheet has a record in the data and no cells: while the record matches, the shape keeps taking them from there.
//!
//! The judgement is made on the data before it is put over the sheet ([`judge`]), and the cells read from the markup are put after it ([`put_cells`]). Which attributes each cell comes from is
//! [`crate::extrusion::cells_of`]'s.

use diacraft_container::xml::El;
use diacraft_doc::{Cell, Sheet, Value};

use super::Reader;
use super::names::{Names, Ns};
use super::styles::StyleSet;
use crate::error::OdgError;
use crate::ext::fingerprint::{Fp, Key};
use crate::ext::names::{Gone, INHERITED_EXTRUSION};
use crate::ext::payload::Tier2;
use crate::ext::tier3::Natives;
use crate::extrusion::{self, Name, PARTS, Part, Record, Said};

/// What a custom shape's geometry element and style say of an extrusion.
pub(super) struct Markup {
    /// The attributes of the geometry the effect cells may make, as written.
    attrs: Vec<(Name, String)>,
    /// The style's `draw:secondary-fill-color`.
    secondary: Option<String>,
}

impl Markup {
    fn value(&self, name: Name) -> Option<String> {
        if name.1 == extrusion::SECONDARY {
            return self.secondary.clone();
        }
        self.attrs.iter().find(|(n, _)| *n == name).map(|(_, v)| v.clone())
    }

    /// Whether the geometry says its extrusion is on.
    fn on(&self) -> bool {
        self.value((Ns::Draw, "extrusion")).as_deref().and_then(super::units::boolean) == Some(true)
    }
}

/// What the custom shape `el`, whose graphic style is `graphic`, says of an extrusion.
fn markup<'t>(r: &mut Reader, names: &mut Names<'t>, set: &StyleSet, el: &'t El, graphic: Option<usize>) -> Result<Markup, OdgError> {
    let mut attrs: Vec<(Name, String)> = Vec::new();
    for child in el.elements() {
        r.take_items(1)?;
        let mark = names.enter(child);
        let is = names.is(child, Ns::Draw, "enhanced-geometry");
        if is {
            let held = names.attrs(child);
            for name in extrusion::made_names() {
                if let Some(value) = held.peek(name.0, name.1) {
                    attrs.push((name, value.to_owned()));
                }
            }
        }
        names.leave(mark);
        if is {
            break;
        }
    }
    // The style's colour counts only for an extrusion: a shape without one costs no walk of its styles.
    let secondary = match graphic.filter(|_| !attrs.is_empty()) {
        Some(at) => set.secondary_of(r, at),
        None => None,
    };
    r.take_model_bytes(attrs.iter().map(|(_, v)| v.len()).sum::<usize>().saturating_add(secondary.as_ref().map_or(0, String::len)))?;
    Ok(Markup { attrs, secondary })
}

/// What the judgement of a shape's data found: what is to be read from the markup, and what the writer is to know.
#[derive(Default)]
pub(super) struct Back {
    /// The parts to read from the markup into the shape.
    parts: Vec<Part>,
    /// Another program removed the solid DiaCraft wrote.
    off: bool,
    /// The bevel heights that are in a depth read from the markup, in inches.
    heights: f64,
    /// The record that stands, as the data has it: held beside the geometry for the writer.
    record: Option<String>,
    /// The cells of the data that were stale and are taken out (and the record, when it went with the solid).
    stale: Vec<Key>,
    /// The fingerprint each judged cell has over the attributes the file holds now, for the writer to stamp the cells it carries again.
    natives: Vec<(&'static str, Fp)>,
}

/// The cells a removed solid leaves at 0.
const OFF: [&str; 4] = ["RotationType", "BevelTopType", "BevelBottomType", "BevelDepthSize"];

/// Whether the data speaks of the extrusion: a cell it is made from, carried or removed, or the record of one made from inherited values.
fn speaks(t: &Tier2) -> bool {
    t.inherited_extrusion.is_some()
        || t.cells.keys().any(|name| extrusion::CELLS.contains(&name.as_str()))
        || t.gone.iter().any(|gone| matches!(gone, Gone::Cell(name) if extrusion::CELLS.contains(&name.as_str())))
}

/// The fingerprint a carried cell has, when it is carried and has one.
fn stamp_of(t: &Tier2, cell: &str) -> Option<Fp> {
    if !t.cells.contains_key(cell) {
        return None;
    }
    t.fps.get(&Key::Cell(cell.to_owned()).attr()).and_then(|raw| Fp::parse(raw))
}

/// Whether DiaCraft wrote the data beside an extrusion that was on: it has a record, or a carried cell stamped over one. (A cell of the bevel's type is stamped over an extrusion that is off too.)
fn written_on(t: &Tier2, recorded: bool) -> bool {
    let off = extrusion::fingerprint(Part::On.names(), |_| Some("false".to_owned()));
    recorded || PARTS.iter().any(|part| part.cells().iter().any(|cell| stamp_of(t, cell).is_some_and(|stamp| *part != Part::On || stamp != off)))
}

/// Whether another program changed what `part` was written from: a part the data carries cells of is judged by their stamps, any other by the record.
fn differs(t: &Tier2, record: Option<&Record>, part: Part, value: impl Fn(Name) -> Option<String> + Copy) -> bool {
    if part.cells().iter().any(|cell| t.cells.contains_key(*cell)) {
        let now = extrusion::fingerprint(part.names(), value);
        part.cells().iter().any(|cell| stamp_of(t, cell).is_some_and(|stamp| stamp != now))
    } else {
        record.is_some_and(|record| !record.matches(part, value))
    }
}

/// Judges what the data `t` of a shape says of its extrusion against the markup, and takes out what another program's change made stale. `None` for a shape with no data of its own (a copy,
/// or a style that carries none).
fn judge(r: &mut Reader, markup: &Markup, t: Option<&mut Tier2>) -> Result<Back, OdgError> {
    let on = markup.on();
    let value = |name: Name| markup.value(name);
    // A shape of another program: every part is the markup's.
    let Some(t) = t.filter(|t| speaks(t)) else {
        return Ok(Back { parts: if on { PARTS.to_vec() } else { Vec::new() }, ..Back::default() });
    };
    r.take_items(extrusion::CELLS.len())?;
    let record = t.inherited_extrusion.as_deref().and_then(Record::parse);
    let heights = record.as_ref().map_or_else(|| extrusion::bevel_heights(&Sheet { cells: t.cells.clone(), ..Sheet::default() }), |r| r.heights);
    let mut back = Back { heights, ..Back::default() };
    for part in PARTS.into_iter().filter(|part| on || *part == Part::On) {
        let now = extrusion::fingerprint(part.names(), value);
        back.natives.extend(part.cells().iter().map(|cell| (*cell, now)));
    }
    let changed = if !on && written_on(t, record.is_some()) {
        back.off = true;
        back.stale.extend(OFF.iter().map(|cell| Key::Cell((*cell).to_owned())));
        // (The record goes with the solid.)
        back.stale.extend(t.inherited_extrusion.as_ref().map(|_| Key::Cell(INHERITED_EXTRUSION.to_owned())));
        1
    } else {
        back.parts = PARTS.into_iter().filter(|part| differs(t, record.as_ref(), *part, value)).collect();
        back.stale.extend(back.parts.iter().flat_map(|part| part.cells()).map(|cell| Key::Cell((*cell).to_owned())));
        back.record = record.as_ref().and_then(|_| t.inherited_extrusion.clone());
        back.parts.len() as u64
    };
    if changed > 0 {
        r.warn_counted("diacraft_stale", changed, || {
            "DiaCraft's data on a shape is left out where what it was written for changed in another program (its path, text, name, shadow or a line end); the file's own markup is read".to_owned()
        });
    }
    crate::ext::tier3::drop_stale(t, &back.stale);
    Ok(back)
}

/// Where a custom shape's extrusion is read from: the document's styles, the shape's element and its graphic style.
pub(super) type Source<'a, 't> = (&'a StyleSet, &'t El, Option<usize>);

/// A shape's markup and what is to be read of it.
pub(super) type Judged = (Markup, Back);

/// Judges the data a custom shape carries, before it is put over the sheet; what the writer is to know goes to the shape's stale keys and native fingerprints.
pub(super) fn judge_data<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    (set, el, graphic): Source<'_, 't>,
    t: &mut Tier2,
    (stale, natives): (&mut Vec<Key>, &mut Option<Natives>),
) -> Result<Judged, OdgError> {
    let markup = markup(r, names, set, el, graphic)?;
    let back = judge(r, &markup, Some(t))?;
    stale.extend(back.stale.iter().cloned());
    if !back.natives.is_empty() {
        let natives = natives.get_or_insert_with(Default::default);
        natives.cells.extend(back.natives.iter().map(|(cell, fp)| ((*cell).to_owned(), *fp)));
    }
    Ok((markup, back))
}

/// Puts the effect cells the markup gives over the sheet of a custom shape (`judged`: what [`judge_data`] found; `None` for a shape with no data, whose every part is read), and gives the record
/// of an inherited extrusion that stands.
pub(super) fn read_into<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    (set, el, graphic): Source<'_, 't>,
    judged: Option<Judged>,
    sheet: &mut Sheet,
) -> Result<Option<String>, OdgError> {
    let (markup, back) = match judged {
        Some(judged) => judged,
        None => {
            let markup = markup(r, names, set, el, graphic)?;
            let back = judge(r, &markup, None)?;
            (markup, back)
        }
    };
    put_cells(r, sheet, &markup, &back)?;
    Ok(back.record)
}

/// Puts the cells the markup gives over the sheet, after the data: a removed solid's zeros, or the parts the judgement named.
fn put_cells(r: &mut Reader, sheet: &mut Sheet, markup: &Markup, back: &Back) -> Result<(), OdgError> {
    if back.off {
        for name in OFF {
            let Some(zero) = Value::from_number(0.0) else { continue };
            let cell = Cell::constant(zero);
            super::shapes::put(r, sheet, name, if name == "BevelDepthSize" { cell.with_unit("PT") } else { cell })?;
        }
        return Ok(());
    }
    if back.parts.is_empty() {
        return Ok(());
    }
    let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|n| n.is_finite()).unwrap_or(0.0).abs();
    let side = number("Width").max(number("Height"));
    let fill = sheet.cell("FillForegnd").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    let value = |name: Name| markup.value(name);
    let said = Said { value: &value, fill: fill.as_deref(), side, heights: back.heights };
    let cells: Vec<(&'static str, Cell)> = back.parts.iter().flat_map(|part| extrusion::cells_of(*part, &said)).collect();
    for (name, cell) in cells {
        super::shapes::put(r, sheet, name, cell)?;
    }
    Ok(())
}
