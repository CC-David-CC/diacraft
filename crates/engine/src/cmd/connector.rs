//! Connectors: adding one glued to shapes, and moving one end.
//!
//! Lengths are paper inches, as for `shape.*`.

use serde_json::{Value, json};

use super::params::{end_of, optional_whole, page_for, required_ids, units_per_inch};
use super::snap_params::{self, Ask};
use super::{CommandSpec, has_document, optional_text, required_text, required_u32};
use crate::Session;
use crate::draw::{self, ConnectorInfo, End, EndGlue, Which};
use crate::error::{Result, bad, failed};
use crate::formatting::{Align, TextFormat, VAlign, format_text};
use crate::snap::{Glue, SnapPage, Subject, Use};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "connector.add",
            "Add Connector",
            ["Home", "Tools"],
            None,
            "from: object, the begin: {id, point} for a shape (point: the connection point's number from 0, optional, else the nearest, and a shape with no connection point is glued \
             to as a whole, at the place of its box nearest the other end, where a point named is refused, and a connector or a line with none is glued at the point of its path nearest the other end), \
             {id, x, y} for a place on a connector or a line (glued at the point of its path nearest that place in inches, to the connection point it has there or to one added for the end, \
             refused on any other shape, on the connector itself and where it would make a loop) or {x, y} for a free place in inches; \
             to: object, the end, the same way; page: whole number, optional, the id of the page (default: the first page with the shapes named, else the first page that is not a background); \
             snap: true or {zoom, scaling, view}, optional, snap an end given as {x, y} by the document's Snap & Glue settings: onto a connection point it is glued to (snap.settings); \
             context: text, optional, tool or flowchart: the Dynamic connector of the flowchart notation, with 8 pt centred text on the layer Connector (made if the page lacks it): \
             tool is what the Connector tool sends, and flowchart also takes from given as {x, y} with no to, the end 1 inch to the right of it and 1 inch below",
            has_document,
            add
        ),
        cmd!(
            "connector.reconnect",
            "Reconnect Connector",
            ["Home", "Tools"],
            None,
            "id: whole number, the connector; end: text, begin or end; target: object, where that end goes: {id, point}, {id, x, y} or {x, y}, as connector.add's from \
             (a connector or a line with no connection point named by {id} alone is glued at the point of its path nearest where this end is now). \
             An end whose LockBegin or LockEnd is set, and either end of a line whose LockWidth is set, is not moved: refused in words (glue still moves it with its shape); \
             page: whole number, optional, the id of the page (default: the first page with the connector); \
             snap: true or {zoom, scaling, view}, optional, snap a target given as {x, y}, as connector.add's does",
            has_document,
            reconnect
        ),
        cmd!(
            "connector.reverse_ends",
            "Reverse Ends",
            ["Home", "Tools"],
            Some("Cmd+Alt+R"),
            "id: whole number, optional, the connector or line to reverse (give id or ids, not both); \
             ids: array of whole numbers, optional, the connectors and lines to reverse in one undo step, at most 4096 (a shape that is no connector or line is left alone and listed in the result's skipped, \
             and one whose begin or end is protected (LockBegin or LockEnd) is left alone and listed in the result's locked); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes named)",
            has_document,
            reverse_ends
        ),
    ]
}

/// The glue as JSON: `{id, point}` for a connection point, `{id, point: null}` for the whole of a shape that has none, or `null` for a free end.
pub(super) fn glue_json(glue: Option<EndGlue>) -> Value {
    match glue {
        Some(EndGlue::Point { shape, index }) => json!({ "id": shape, "point": index }),
        Some(EndGlue::Whole { shape }) => json!({ "id": shape, "point": null }),
        None => Value::Null,
    }
}

/// An end given as a place, snapped as the end of a connector (the glue targets and the snap targets of the document's settings): onto a connection point
/// it becomes the glue to that shape's point. Any other end is returned as it was. → the end, and the snap when there was one.
fn snapped_end(
    doc: &diacraft_doc::Document,
    snap_page: Option<&SnapPage>,
    end: End,
    k: f64,
    ask: Option<Ask>,
    moving: &[u32],
) -> (End, Option<crate::snap::Snapped>) {
    let (Some(ask), Some(snap_page), End::Point { x, y }) = (ask, snap_page, end) else { return (end, None) };
    let (px, py) = (x / k, y / k);
    let snapped = snap_params::run_on(doc, snap_page, Subject::Point((px, py)), Use::Connect, moving, &[], ask);
    let end = match snapped.glue {
        Some(Glue::ConnectionPoint { shape, point }) => End::Shape { id: shape, point: Some(point) },
        _ => {
            let (nx, ny) = snapped.apply((px, py));
            End::Point { x: nx * k, y: ny * k }
        }
    };
    (end, Some(snapped))
}

fn snap_json(snapped: &Option<crate::snap::Snapped>) -> Value {
    snapped.as_ref().map_or(Value::Null, snap_params::snapped_json)
}

fn info_json(page: u32, info: &ConnectorInfo) -> Value {
    json!({ "page": page, "id": info.id, "begin": glue_json(info.begin), "end": glue_json(info.end) })
}

/// The contexts `connector.add` knows (the Dynamic connector): the Connector tool's, and a
/// program's for the flowchart's own drop.
const TOOL: &str = "tool";
const FLOWCHART: &str = "flowchart";

/// The span of a flowchart connector given a start and no end, across and up, in the inches the ends are given in (M5).
const FLOWCHART_SPAN: (f64, f64) = (1.0, -1.0);

/// The text of a flowchart connector, in points (M6).
const FLOWCHART_TEXT_PT: f64 = 8.0;

/// The two ends of `connector.add`, at `k` drawing units to an inch. In a flowchart, a start given as a place with no end takes the end [`FLOWCHART_SPAN`] from it.
fn ends_of(p: &Value, flowchart: bool, k: f64) -> Result<(End, End)> {
    const ID: &str = "connector.add";
    let from = end_of(p, "from", ID, k)?;
    let to = match from {
        End::Point { x, y } if flowchart && p.get("to").is_none_or(Value::is_null) => {
            End::Point { x: x + FLOWCHART_SPAN.0 * k, y: y + FLOWCHART_SPAN.1 * k }
        }
        _ => end_of(p, "to", ID, k)?,
    };
    Ok((from, to))
}

/// Gives the new connector `id` what a flowchart's holds: its text size and alignment, and the layer Connector ([`crate::draw::layers::join_named`]). → words for a layer passed over.
fn dress_flowchart(doc: &mut diacraft_doc::Document, page: u32, id: u32) -> Result<Vec<String>> {
    const ID: &str = "connector.add";
    let text = TextFormat { size: Some(FLOWCHART_TEXT_PT), align: Some(Align::Center), valign: Some(VAlign::Middle), ..TextFormat::default() };
    format_text(doc, page, &[id], None, &text).map_err(|e| e.into_engine(ID))?;
    crate::draw::layers::join_named(doc, page, id, &["Connector"]).map_err(|e| e.into_engine(ID))
}

/// Adds a connector → `{page, id, begin, end}`, where each of `begin` and `end` is `{id, point}` of what it is glued to (`point` is `null` for the whole of a shape that has no
/// connection point), or `null`.
fn add(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "connector.add";
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    // Whether the connector takes the Dynamic connector's text and layer, and whether a start with no end takes its drop's diagonal.
    let (dynamic, flowchart) = match optional_text(p, "context", ID)? {
        None => (false, false),
        Some(TOOL) => (true, false),
        Some(FLOWCHART) => (true, true),
        Some(other) => return Err(bad(ID, format!("`context` must be `{TOOL}` or `{FLOWCHART}`, not `{}`", crate::error::shown(other)))),
    };
    // The ends are read once the page is known, since its scale turns inches into drawing units.
    let (first, second) = ends_of(p, flowchart, 1.0)?;
    let named_ids: Vec<u32> =
        [first, second].iter().filter_map(|e| if let End::Shape { id, .. } | End::Along { id, .. } = e { Some(*id) } else { None }).collect();
    let page = page_for(doc, named, &named_ids, ID)?;
    let k = units_per_inch(doc, page);
    let (from, to) = ends_of(p, flowchart, k)?;
    let ask = snap_params::parse(p, ID, snap_params::Words::PLACE)?;
    // The page the session kept (the window's reader made its index of the shapes and its targets there), else read here; the index is built once for both ends.
    let snap_page = ask.and_then(|_| snap_params::read_for(s, page));
    let ((from, snapped_from), (to, snapped_to)) =
        (snapped_end(doc, snap_page.as_deref(), from, k, ask, &[]), snapped_end(doc, snap_page.as_deref(), to, k, ask, &[]));
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let (info, passed) = s.edit(undo_label::ADD_CONNECTOR, |doc| {
        let info = draw::add_connector_above(doc, page, &from, &to, above).map_err(|e| e.into_engine(ID))?;
        // A page that has a theme gives it to the connector (`theme/apply.rs`) unless Apply Theme to New Shapes is off, in the same undo step.
        crate::theme::new_shapes(doc, page, &[info.id], follow).map_err(|e| e.into_engine(ID))?;
        crate::draw::layers::join_active(doc, page, info.id).map_err(|e| e.into_engine(ID))?;
        let passed = if dynamic { dress_flowchart(doc, page, info.id)? } else { Vec::new() };
        Ok((info, passed))
    })?;
    s.note_id(page, info.id);
    let mut out = info_json(page, &info);
    if let (Some(map), true) = (out.as_object_mut(), ask.is_some()) {
        map.insert("snap".into(), json!({ "from": snap_json(&snapped_from), "to": snap_json(&snapped_to) }));
    }
    if let (Some(map), false) = (out.as_object_mut(), passed.is_empty()) {
        map.insert("notes".into(), json!(passed));
    }
    // (A curved connector on a drawing saved as an `.odg` was told so here, while the save refused it: the writer writes it as cubics.)
    Ok(out)
}

/// Moves one end of a connector → `{page, id, begin, end}`, as `connector.add`.
fn reconnect(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "connector.reconnect";
    let id = required_u32(p, "id", ID)?;
    let which = match required_text(p, "end", ID)? {
        "begin" => Which::Begin,
        "end" => Which::End,
        _ => return Err(bad(ID, "`end` must be `begin` or `end`")),
    };
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let page = page_for(doc, named, &[id], ID)?;
    let k = units_per_inch(doc, page);
    let target = end_of(p, "target", ID, k)?;
    let ask = snap_params::parse(p, ID, snap_params::Words::PLACE)?;
    let snap_page = ask.and_then(|_| snap_params::read_for(s, page));
    let (target, snapped) = snapped_end(doc, snap_page.as_deref(), target, k, ask, &[id]);
    // An end a person drags (by its handle, or onto a shape to glue it) stays where it is when its `LockBegin` or `LockEnd` is set, and so do both ends of a line whose `LockWidth`
    // is: refused in words, nothing changed. Glue that moves an end as the shape it is glued to moves is not this command, and reads no lock.
    if let Some(refusal) = draw::protect::end_refusal(doc, page, id, which == Which::Begin).map_err(|e| e.into_engine(ID))? {
        return Err(refusal.into_engine(ID));
    }
    let info =
        s.edit(undo_label::RECONNECT_CONNECTOR, |doc| draw::reconnect_connector(doc, page, id, which, &target).map_err(|e| e.into_engine(ID)))?;
    let mut out = info_json(page, &info);
    if let (Some(map), true) = (out.as_object_mut(), ask.is_some()) {
        map.insert("snap".into(), snap_json(&snapped));
    }
    Ok(out)
}

/// The shapes `id` or `ids` name (one of the two).
fn named_shapes(p: &Value, cmd: &str) -> Result<Vec<u32>> {
    let given = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
    match (given("id"), given("ids")) {
        (true, true) => Err(bad(cmd, "give `id` or `ids`, not both")),
        (false, false) => Err(bad(cmd, "give `id` (one connector or line) or `ids` (several)")),
        (true, false) => Ok(vec![required_u32(p, "id", cmd)?]),
        (false, true) => required_ids(p, "ids", cmd),
    }
}

/// Reverse Ends (`draw/reverse.rs`) → `{page, reversed, ids, says, locked?, skipped?, geometry_kept?}`, and for one connector reversed also `{id, begin, end}` as
/// `connector.reconnect` answers: the glue each end has now. A call that reverses nothing is refused in words.
fn reverse_ends(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "connector.reverse_ends";
    let ids = named_shapes(p, ID)?;
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let page = page_for(doc, named, &ids, ID)?;
    s.edit_if(undo_label::SWAP_ENDS, |doc| {
        let done = draw::reverse_ends(doc, page, &ids).map_err(|e| e.into_engine(ID))?;
        if done.reversed.is_empty() {
            return Err(bad(ID, done.refusal(ids.len())));
        }
        let mut out = json!({ "page": page, "reversed": done.reversed.len(), "ids": done.reversed, "says": done.says() });
        if let (Some(map), [only]) = (out.as_object_mut(), done.reversed.as_slice()) {
            let info = draw::connector_info(doc, page, *only);
            map.insert("id".into(), json!(only));
            map.insert("begin".into(), glue_json(info.begin));
            map.insert("end".into(), glue_json(info.end));
        }
        if let Some(map) = out.as_object_mut() {
            if !done.locked.is_empty() {
                map.insert("locked".into(), json!(done.locked));
            }
            if !done.skipped.is_empty() {
                map.insert("skipped".into(), json!(done.skipped.iter().map(|k| json!({ "id": k.id, "why": k.why })).collect::<Vec<_>>()));
            }
            if !done.geometry_kept.is_empty() {
                map.insert("geometry_kept".into(), json!(done.geometry_kept));
            }
        }
        Ok((out, true))
    })
}
