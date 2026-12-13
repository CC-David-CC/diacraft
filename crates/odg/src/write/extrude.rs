//! **The extrusion of a custom shape of a file** (the extrusion row): when what a shape shows of the effect cells changed,
//! the attributes the cells make are written again on the shape's `draw:enhanced-geometry`, and what else the element says stays. A save into the file edits the element's start tag in
//! place; a save of the model makes the element it writes back. Which attributes the cells make is [`crate::extrusion`]'s.
//!
//! **What a shape shows** is its own cells, or what its theme, master or style sheet give it, which the caller works out ([`super::WriteOptions::shown_effects`]). A shape never gets
//! those cells into its own sheet or into DiaCraft's data; its fingerprints cover the cells it holds, and an extrusion made partly from inherited values gets a **record** in the data
//! By which a read leaves the shape inheriting.
//!
//! **A part whose cells say what they said** keeps the file's attributes (the light direction another program chose, a depth part way in front of the shape): the cells were read from them
//! And writing them again from the cells would lose what no cell holds.

use std::sync::Arc;

use diacraft_doc::{RawAttrs, RawElement, Shape, Sheet};

use super::WriteError;
use super::attrs::TagEdit;
use super::compare::NewShape;
use super::emit::Pfx;
use super::frame::Editor;
use super::kept::Need;
use super::own::{Tier2Delta, Tier2Edit};
use super::scan::{DR3D_URI, DRAW_URI, Kid, ScanPage, ScanShape};
use super::splice::escape_value;
use crate::ext::fingerprint::Key;
use crate::ext::payload::Tier2;
use crate::ext::tier3::Natives;
use crate::extrusion::{self, Extrusion, Name, Part, Record, Stamped};
use crate::read::names::Ns;

/// What a save does to the extrusion of a shape of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExtrusionEdit {
    /// What the shape shows changed and makes an extrusion.
    Write,
    /// What the shape shows changed and leaves no bevel and no turn.
    Off,
    /// No effect cell changed, but the shape's size did, and the perspective's viewpoint is made from it.
    Viewpoint,
}

/// Whether the two sheets hold the same effect cells. (The cells are compared first: the stamps are made only where they differ.)
fn same_effects(a: &Sheet, b: &Sheet) -> bool {
    extrusion::CELLS.iter().all(|name| a.cell(name) == b.cell(name)) || extrusion::stamp(a) == extrusion::stamp(b)
}

/// The edit of the extrusion of a shape of the file, each side being the sheet the shape holds and the cells it shows: `was` as the file was read or saved, `now` as the model has it.
pub(crate) fn edit_of((was_own, was): (&Sheet, &Sheet), (now_own, now): (&Sheet, &Sheet)) -> Option<ExtrusionEdit> {
    // A change of the cells the shape holds writes its data's fingerprints again, though what it shows is the same.
    let own_changed = !same_effects(was_own, now_own);
    if !own_changed && same_effects(was, now) {
        return extrusion::viewpoint_moved(was, now).then_some(ExtrusionEdit::Viewpoint);
    }
    if Extrusion::of(now, None).is_some() {
        Some(ExtrusionEdit::Write)
    } else {
        // An edit of the shape's own switches turns a file's extrusion off, and so does one it showed and shows no more (a theme without a bevel).
        ((own_changed && extrusion::has_a_switch(now_own)) || Extrusion::of(was, None).is_some()).then_some(ExtrusionEdit::Off)
    }
}

/// What an edit changes of an element: each attribute with `Some` is set or added and with `None` taken out; the sides' colour for the style; the fingerprints.
struct Plan {
    changes: Vec<(Name, Option<String>)>,
    colour: Option<String>,
    stamped: Vec<Stamped>,
    /// The record of the extrusion after the write, `None` for one that takes nothing from elsewhere (and for one that is off).
    record: Option<String>,
}

/// What a plan knows of an extrusion besides its cells.
struct Of<'a> {
    /// The shape takes a value of it from its theme, master or style sheet.
    inherited: bool,
    /// Whether a part's cells say what they said when the file was read or saved: its attributes are then the file's still. `None` when that is not known.
    unchanged: Option<&'a dyn Fn(Part) -> bool>,
    /// DiaCraft made every attribute, from values the shape takes no more.
    all_ours: bool,
}

impl Of<'_> {
    /// Whether a write says the attribute `name` of an extrusion that is `on`, or is not. In one that is on, what no cell the shape shows judges, now or before, is the file's own, and so is a
    /// part whose cells say what they said.
    fn writes(&self, name: Name, on: bool, sheet: &Sheet, was: Option<&Sheet>) -> bool {
        if !on || self.all_ours {
            return true;
        }
        if extrusion::is_the_files_own(sheet, name) && was.is_none_or(|was| extrusion::is_the_files_own(was, name)) {
            return false;
        }
        match (Part::of(name), self.unchanged) {
            (Some(part), Some(unchanged)) => !unchanged(part),
            _ => true,
        }
    }
}

/// The record of an extrusion made from the cells of `sheet` whose attributes are as `value` gives them.
fn record_of(sheet: &Sheet, value: impl Fn(Name) -> Option<String>) -> String {
    Record::of(value, extrusion::bevel_heights(sheet)).text()
}

const ON: Name = (Ns::Draw, "extrusion");
const VIEWPOINT: Name = (Ns::Draw, "extrusion-viewpoint");

/// The plan of `edit` for a shape that shows the cells of `sheet` (and showed those of `was`) whose element says `held`. `None` when the edit has nothing to say of the element: no extrusion to turn off,
/// or no perspective that is on to move the viewpoint of.
fn planned(edit: ExtrusionEdit, sheet: &Sheet, was: Option<&Sheet>, held: &dyn Fn(Name) -> Option<String>, of: &Of<'_>) -> Option<Plan> {
    let says = held(ON);
    let on = says.as_deref().and_then(crate::read::units::boolean) == Some(true);
    let viewpoint = held(VIEWPOINT);
    match edit {
        ExtrusionEdit::Off => {
            says.as_ref()?;
            Some(Plan { changes: vec![(ON, Some("false".to_owned()))], colour: None, stamped: extrusion::stamped_off(), record: None })
        }
        ExtrusionEdit::Viewpoint => {
            let made = Extrusion::of(sheet, viewpoint.as_deref()).filter(|_| on)?;
            let value = made.value(VIEWPOINT)?.to_owned();
            let after = |n: Name| {
                if n == VIEWPOINT {
                    Some(value.clone())
                } else if n.1 == extrusion::SECONDARY {
                    made.colour.clone()
                } else {
                    held(n)
                }
            };
            let stamped = extrusion::stamped_turn(after);
            let record = of.inherited.then(|| record_of(sheet, after));
            Some(Plan { changes: vec![(VIEWPOINT, Some(value))], colour: None, stamped, record })
        }
        ExtrusionEdit::Write => {
            let made = Extrusion::of(sheet, viewpoint.as_deref())?;
            let ours = |name: Name| of.writes(name, on, sheet, was);
            let changes: Vec<(Name, Option<String>)> =
                extrusion::made_names().filter(|&name| ours(name)).map(|name| (name, made.value(name).map(str::to_owned))).collect();
            let colour = made.colour.clone().filter(|_| ours((Ns::Draw, extrusion::SECONDARY)));
            // The fingerprints are over what the element says after the write.
            let after = |name: Name| match changes.iter().find(|(n, _)| *n == name) {
                Some((_, value)) => value.clone(),
                None if name.1 == extrusion::SECONDARY => made.colour.clone(),
                None => held(name),
            };
            let stamped = extrusion::stamped(after);
            let record = of.inherited.then(|| record_of(sheet, after));
            Some(Plan { changes, colour, stamped, record })
        }
    }
}

/// What the extrusion `made` says of the attribute `n`, the style's colour of the sides included.
fn said_by(made: &Extrusion, n: Name) -> Option<String> {
    if n.1 == extrusion::SECONDARY { made.colour.clone() } else { made.value(n).map(str::to_owned) }
}

/// Whether the fill of a shape that has an extrusion of its file changed from the colour its sides hold, and the sides' cell did not.
fn sides_followed_the_fill(was: &Shape, now: &Shape) -> bool {
    let colour = |shape: &Shape, name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase());
    held_attribute(now, crate::read::EXTRUSION_PARTS_HELD).is_some()
        && colour(was, "FillForegnd") != colour(now, "FillForegnd")
        && was.sheet.cell("BevelDepthColor") == now.sheet.cell("BevelDepthColor")
        && colour(was, "BevelDepthColor").is_some()
        && colour(was, "BevelDepthColor") == colour(was, "FillForegnd")
}

/// The fingerprints over everything the extrusion `made` says, for an element written from it whole.
pub(super) fn stamped_of(made: &Extrusion) -> Vec<Stamped> {
    extrusion::stamped(|n| said_by(made, n))
}

/// The record of an element written whole from `made`, whose cells are `sheet`'s, when the shape takes some of them from elsewhere.
pub(super) fn record_of_whole(made: &Extrusion, sheet: &Sheet) -> String {
    record_of(sheet, |n| said_by(made, n))
}

/// The attributes of the extrusion `made` on the start tag of a geometry element the writer makes, put after `text`, with the declaration of their second namespace; each is noted in
/// `wrote` for the check of the bytes made.
pub(super) fn new_attributes(made: &Extrusion, pfx: &Pfx, text: &mut String, wrote: &mut Vec<(Ns, &'static str)>) {
    // A prefix the element's own names do not use.
    let three_d = if pfx.draw == "dr3d" || pfx.svg == "dr3d" { "dr3d1" } else { "dr3d" };
    if made.attrs.iter().any(|((ns, _), _)| *ns == Ns::Dr3d) {
        text.push_str(&format!(" xmlns:{three_d}=\"{DR3D_URI}\""));
    }
    for ((ns, local), value) in &made.attrs {
        if *ns == Ns::Dr3d {
            text.push_str(&format!(" {three_d}:{local}=\"{}\"", escape_value(value, b'"')));
        } else {
            text.push_str(&pfx.attr(*ns, local, value));
        }
        wrote.push((*ns, *local));
    }
}

/// What an edit of an extrusion wrote.
#[derive(Clone, Debug, Default)]
pub(crate) struct Extruded {
    /// The attributes set or added on the geometry element, for the check of the bytes made.
    pub wrote: Vec<(Ns, &'static str)>,
    /// `draw:secondary-fill-color` for the shape's style, when the sides' colour is written.
    pub colour: Option<String>,
    /// The fingerprints of DiaCraft's data that follow.
    pub stamped: Vec<Stamped>,
    /// The record DiaCraft's data holds after the write, `None` for none.
    pub record: Option<String>,
}

/// What a shape written again as a custom shape says of its extrusion: its geometry element is new, and takes what its cells make ([`new_attributes`]). `inherited`: it takes some of them from
/// its theme, master or style sheet.
pub(crate) fn of_a_new_element(sheet: &Sheet, inherited: bool) -> Option<Extruded> {
    Extrusion::of(sheet, None).map(|made| {
        let record = inherited.then(|| record_of_whole(&made, sheet));
        Extruded { wrote: Vec::new(), stamped: stamped_of(&made), colour: made.colour, record }
    })
}

/// Whether the edit gives a record of an inherited extrusion to data that may hold nothing else.
pub(super) fn brings_a_record(edit: &Tier2Edit) -> bool {
    edit.record.as_ref().is_some_and(Option::is_some)
}

/// Puts the record of an inherited extrusion on the data of a new shape `id`, which then has the shape's `ID` too.
pub(super) fn give_record(t: &mut Tier2, record: Option<String>, id: u32) {
    t.inherited_extrusion = record;
    if t.inherited_extrusion.is_some() && t.id.is_none() {
        t.id = Some(id);
    }
}

/// **The sides of an extrusion read with no colour of their own took the fill's**: where the fill changes and the sides' cell does not, the cell rides in the data, or a read of the
/// file would give the sides the new fill's. Gives the edit's additions `delta` with it.
pub(super) fn with_sides(delta: Option<Tier2Delta>, edit: Option<ExtrusionEdit>, was: &Shape, now: &Shape) -> Option<Tier2Delta> {
    if edit.is_some() || !sides_followed_the_fill(was, now) {
        return delta;
    }
    let mut carried = delta.unwrap_or_default();
    let key = diacraft_doc::CellName::new("BevelDepthColor");
    super::own::carry(&mut carried, &key, now.sheet.cells.get(&key));
    Some(carried)
}

/// **What the data a style will carry says of an extrusion besides its fingerprints**. Once it speaks of one, it holds every cell of it that the shape holds, since a
/// read takes from the markup only a shape whose data says nothing of one; a cell the read took from the markup is among them (the edit's `stale` keys: the data's own was left out). The
/// record is as the save leaves the extrusion. Gives the cells added, for [`stamp_restated`] to stamp once the other fingerprints are made.
pub(super) fn restate(t: &mut Tier2, edit: &Tier2Edit) -> Vec<&'static str> {
    let (model, stale) = (&*edit.model, &edit.stale);
    if let Some(record) = &edit.record {
        t.inherited_extrusion.clone_from(record);
    }
    // A record speaks of the extrusion too: beside it a read takes nothing from markup that matches, so the shape's own cells come back from the data alone.
    let speaks = t.inherited_extrusion.is_some()
        || extrusion::CELLS.iter().any(|name| t.cells.contains_key(*name))
        || stale.iter().any(|key| matches!(key, Key::Cell(name) if extrusion::CELLS.contains(&name.as_str())));
    let mut added = Vec::new();
    if !speaks {
        return added;
    }
    for name in extrusion::CELLS {
        if !t.cells.contains_key(name)
            && let Some(cell) = model.sheet.cells.get(name)
        {
            t.cells.insert(diacraft_doc::CellName::new(name), cell.clone());
            t.gone.retain(|gone| !matches!(gone, crate::ext::names::Gone::Cell(n) if n == name));
            added.push(name);
        }
    }
    added
}

/// Stamps the cells [`restate`] added with the fingerprints the file's own attributes had when it was read.
pub(super) fn stamp_restated(t: &mut Tier2, added: &[&'static str], natives: Option<&Natives>) {
    let Some(natives) = natives else { return };
    for name in added {
        if let Some(fp) = natives.cells.get(*name) {
            t.fps.insert(Key::Cell((*name).to_owned()).attr(), fp.text());
        }
    }
}

impl Editor<'_, '_> {
    /// What the shape of `n` shows of the effect cells that it does not hold itself, now and as the file was read or saved ([`super::WriteOptions::shown_effects`]).
    pub(super) fn shown_effects(&self, n: &NewShape) -> (Option<Arc<Sheet>>, Option<Arc<Sheet>>) {
        let diacraft_doc::Owner::Page(page) = n.at.owner else { return (None, None) };
        let key = (page, n.shape.id);
        (self.work.shown.get(&key).map(Arc::clone), self.work.shown_before.get(&key).map(Arc::clone))
    }

    /// Applies `edit` to the geometry element of the custom shape `shape` of the file, which shows the cells of `sheet` and showed those of `was`. `None` for an element with no geometry, or one the
    /// edit has nothing to say of ([`planned`]).
    pub(crate) fn extrude(
        &mut self,
        shape: &ScanShape,
        (sheet, was): (&Sheet, &Sheet),
        edit: ExtrusionEdit,
        inherited: bool,
    ) -> Result<Option<Extruded>, WriteError> {
        let found = self.kids_of(shape).iter().find_map(|k| if let Kid::Geometry { open, scope, .. } = k { Some((*open, *scope)) } else { None });
        let Some((open, scope)) = found else { return Ok(None) };
        let mut tag = TagEdit::untracked(self.bytes, open, scope, self.work)?;
        // What the element says of each attribute the cells may make, before this save.
        let mut held: Vec<(Name, usize, String)> = Vec::new();
        for name in extrusion::made_names() {
            if let Some(at) = tag.find(&mut self.scopes, name.0, name.1, self.work) {
                held.push((name, at, tag.text(at)));
            }
        }
        let of = |name: Name| held.iter().find(|(n, _, _)| *n == name);
        let before = extrusion::parts_digest(was);
        let unchanged = |part: Part| extrusion::part_unchanged(&before, part, sheet);
        let knows = Of { inherited, unchanged: Some(&unchanged), all_ours: false };
        let Some(plan) = planned(edit, sheet, Some(was), &|name| of(name).map(|(_, _, v)| v.clone()), &knows) else { return Ok(None) };
        let mut done = Extruded { wrote: Vec::new(), colour: plan.colour, stamped: plan.stamped, record: plan.record };
        for (name, value) in &plan.changes {
            match (of(*name), value) {
                (Some((_, _, was)), Some(value)) if was == value => {}
                (Some((_, at, _)), Some(value)) => {
                    self.work.charge_attribute(self.limits)?;
                    tag.set(&mut self.splicer, *at, value)?;
                    done.wrote.push(*name);
                }
                (None, Some(value)) => {
                    self.work.charge_attribute(self.limits)?;
                    tag.add(&mut self.splicer, &mut self.scopes, self.work, name.0, name.1, value)?;
                    done.wrote.push(*name);
                }
                (Some((_, at, _)), None) => {
                    self.work.charge_attribute(self.limits)?;
                    tag.remove(&mut self.splicer, *at)?;
                }
                (None, None) => {}
            }
        }
        Ok(Some(done))
    }

    /// What a save of the model writes of the extrusion of the file's geometry element `el` it writes back for the shape of `n` on `page`: the element as it is to be (`None`: as it is), the
    /// sides' colour for the style, and the fingerprints. `style` is the automatic style the shape named in its file, whose colour of the sides the fingerprints cover while the element
    /// is written as it was.
    pub(super) fn held_extrusion(
        &mut self,
        el: &RawElement,
        n: &NewShape,
        style: Option<&str>,
        page: &ScanPage,
        pfx: &Pfx,
    ) -> Result<HeldExtrusion, WriteError> {
        let (shown, before) = self.shown_effects(n);
        let shape = &*n.shape;
        let sheet = shown.as_deref().unwrap_or(&shape.sheet);
        let mut out = HeldExtrusion::default();
        // A 1-D shape's effect cells are DiaCraft's data only.
        if shape.sheet.cell("BeginX").is_some() {
            return Ok(out);
        }
        self.work.charge_steps(el.attrs.len())?;
        // The attributes of the element the cells may make, each by its place.
        let mut held: Vec<(Name, usize, &str)> = Vec::new();
        for (at, (key, value)) in el.attrs.iter().enumerate() {
            let Some((prefix, local)) = key.split_once(':').filter(|(p, _)| *p != "xmlns") else { continue };
            let Some(name) = extrusion::made_names().find(|(_, l)| *l == local) else { continue };
            let uri = match super::kept::own_binding(&el.attrs, prefix) {
                Some(uri) => Some(uri.to_owned()),
                None => match self.need(page, prefix, pfx, (false, None)) {
                    Need::Bound(uri) | Need::Declare(uri) => Some(uri),
                    Need::Unknown => None,
                },
            };
            if uri.as_deref() == Some(uri_of(name.0)) && !held.iter().any(|(n, _, _)| *n == name) {
                held.push((name, at, value));
            }
        }
        let of = |name: Name| held.iter().find(|(n, _, _)| *n == name).map(|(_, _, v)| (*v).to_owned());
        // While nothing is written, the fingerprints are over what the file's element and style say.
        if of(ON).is_some() {
            let secondary = match style.filter(|name| !name.is_empty()) {
                Some(name) => self.remainder_of(name)?.and_then(|kept| {
                    kept.attrs.iter().find(|(ns, local, _)| *ns == Ns::Draw && local == extrusion::SECONDARY).map(|(_, _, v)| v.clone())
                }),
                None => None,
            };
            out.stamped = stamped_as_held(|n| if n.1 == extrusion::SECONDARY { secondary.clone() } else { of(n) });
        }
        let edit = held_edit(shape, (shown.as_deref(), before.as_deref()), of(VIEWPOINT).as_deref());
        let read = held_attribute(shape, crate::read::EXTRUSION_PARTS_HELD);
        let unchanged = |part: Part| read.is_some_and(|read| extrusion::part_unchanged(read, part, sheet));
        let knows = Of { inherited: shown.is_some(), unchanged: Some(&unchanged), all_ours: shown.is_none() && recorded(shape) };
        let Some(plan) = edit.and_then(|edit| planned(edit, sheet, before.as_deref(), &of, &knows)) else { return Ok(out) };
        out.colour = plan.colour;
        out.stamped.extend(plan.stamped);
        out.record = plan.record;
        let changed: Vec<&(Name, Option<String>)> = plan.changes.iter().filter(|(name, value)| of(*name) != *value).collect();
        if changed.is_empty() {
            return Ok(out);
        }
        let mut pairs: Vec<(String, String)> = Vec::with_capacity(el.attrs.len().saturating_add(changed.len()).saturating_add(2));
        for (at, (key, value)) in el.attrs.iter().enumerate() {
            let place = held.iter().find(|(_, i, _)| *i == at).and_then(|(name, _, _)| changed.iter().find(|(n, _)| n == name));
            match place {
                Some((_, Some(new))) => pairs.push((key.to_owned(), new.clone())),
                Some((_, None)) => {}
                None => pairs.push((key.to_owned(), value.to_owned())),
            }
        }
        let added: Vec<(Name, &String)> =
            changed.iter().filter(|(name, _)| of(*name).is_none()).filter_map(|(name, value)| value.as_ref().map(|v| (*name, v))).collect();
        let (draw, declaration) = super::mirrors::prefix_for(el);
        let mut three_d: Option<String> = None;
        if added.iter().any(|(name, _)| name.0 == Ns::Dr3d) {
            let (prefix, declare) = three_d_prefix(el);
            if declare {
                pairs.push((format!("xmlns:{prefix}"), DR3D_URI.to_owned()));
            }
            three_d = Some(prefix);
        }
        if added.iter().any(|(name, _)| name.0 == Ns::Draw) {
            pairs.extend(declaration);
        }
        for (name, value) in added {
            let prefix = if name.0 == Ns::Dr3d { three_d.as_deref().unwrap_or("dr3d") } else { draw.as_str() };
            pairs.push((format!("{prefix}:{}", name.1), value.clone()));
        }
        out.element = Some(RawElement { name: el.name.clone(), attrs: RawAttrs::from_pairs(pairs), children: el.children.clone() });
        Ok(out)
    }
}

/// What [`Editor::held_extrusion`] gives.
#[derive(Debug, Default)]
pub(super) struct HeldExtrusion {
    pub element: Option<RawElement>,
    pub colour: Option<String>,
    pub stamped: Vec<Stamped>,
    pub record: Option<String>,
}

/// The fingerprints over an element written as the file held it, whose attributes are as `value` gives them. Over an extrusion that is off, only the bevel's types are judged: a cell stamped
/// over one that is on says the solid was there.
fn stamped_as_held(value: impl Fn(Name) -> Option<String>) -> Vec<Stamped> {
    let on = value(ON).as_deref().and_then(crate::read::units::boolean) == Some(true);
    let mut stamped = extrusion::stamped(value);
    stamped.retain(|(cell, _)| on || Part::On.cells().contains(cell));
    stamped
}

/// What the held value of the extrusion of `shape`'s file element says under `name`.
fn held_attribute<'a>(shape: &'a Shape, name: &str) -> Option<&'a str> {
    let slot = shape.ext.get()?;
    slot.odf.held.iter().find(|h| super::is_extrusion_record(h))?.attrs.get(name)
}

/// Whether DiaCraft made the extrusion of the element the shape holds from values it took from its theme, master or style sheet.
fn recorded(shape: &Shape) -> bool {
    held_attribute(shape, crate::read::EXTRUSION_RECORD_HELD).is_some()
}

/// The namespace of an attribute the cells make.
fn uri_of(ns: Ns) -> &'static str {
    if ns == Ns::Dr3d { DR3D_URI } else { DRAW_URI }
}

/// The prefix a `dr3d` attribute is added under on the element, and whether it is to be declared on it: one the element declares for the namespace, or the first of `dr3d`, `dr3d1`, ...
/// that no declaration of the element binds to another.
fn three_d_prefix(el: &RawElement) -> (String, bool) {
    if let Some(declared) = el.attrs.iter().find_map(|(name, value)| name.strip_prefix("xmlns:").filter(|_| value == DR3D_URI)) {
        return (declared.to_owned(), false);
    }
    let mut prefix = "dr3d".to_owned();
    let mut n = 0u32;
    while super::kept::own_binding(&el.attrs, &prefix).is_some() && n < 1024 {
        n += 1;
        prefix = format!("dr3d{n}");
    }
    (prefix, true)
}

/// The edit a save of the model makes of the extrusion of the file's element it writes back, whose viewpoint is `viewpoint`. `shown` and `before` are what the shape shows that it does not hold,
/// now and as the drawing was read or saved ([`super::WriteOptions::shown_effects`]).
fn held_edit(shape: &Shape, (shown, before): (Option<&Sheet>, Option<&Sheet>), viewpoint: Option<&str>) -> Option<ExtrusionEdit> {
    // A bevel or a turn the shape takes from its theme, master or style sheet is written from what it shows: the element's own values are compared one by one ([`planned`]), so what is
    // the same stays.
    if shown.is_some() {
        return Some(ExtrusionEdit::Write);
    }
    let sheet = &*shape.sheet;
    // One DiaCraft made from values the shape takes no more is DiaCraft's: written from the cells the shape holds, or turned off, even where they were all gone before the drawing was read
    // (a theme taken away before the last save of a `.diacraft` file).
    if recorded(shape) {
        return Some(if Extrusion::of(sheet, None).is_some() { ExtrusionEdit::Write } else { ExtrusionEdit::Off });
    }
    // One the shape showed when the drawing was read or saved and shows no more is turned off.
    if before.is_some() && Extrusion::of(sheet, None).is_none() {
        return Some(ExtrusionEdit::Off);
    }
    match super::held::extrusion_as_read(shape) {
        Some(true) => extrusion::viewpoint_stale(sheet, viewpoint).then_some(ExtrusionEdit::Viewpoint),
        read => {
            if Extrusion::of(sheet, None).is_some() {
                Some(ExtrusionEdit::Write)
            } else {
                // The cells read from the element gave a solid and give none now, or a switch the shape holds says there is none.
                let was_on =
                    held_attribute(shape, crate::read::EXTRUSION_PARTS_HELD).is_some_and(|parts| !extrusion::part_unchanged(parts, Part::On, sheet));
                (read.is_some() && (was_on || extrusion::has_a_switch(sheet))).then_some(ExtrusionEdit::Off)
            }
        }
    }
}

/// Whether a save of the model writes `shape`'s file geometry element with other extrusion attributes than it had.
pub(super) fn remakes(shape: &Shape, shown: Option<&Sheet>, before: Option<&Sheet>) -> bool {
    let viewpoint = shape.ext.get().and_then(|slot| {
        slot.odf.kept.kept.iter().find_map(|placed| match &placed.node {
            diacraft_doc::RawNode::Element(el) => el.attrs.get("draw:extrusion-viewpoint"),
            _ => None,
        })
    });
    shape.sheet.cell("BeginX").is_none() && held_edit(shape, (shown, before), viewpoint).is_some()
}
