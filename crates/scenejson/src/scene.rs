//! Temporary typed source records; retained only while constructing cells.
use crate::setting::Setting;
use crate::{ErrorKind, ImportError, json, work::Budget};
use serde::{Deserialize, Deserializer};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

#[derive(Debug, Deserialize)]
pub(crate) struct Binding {
    #[serde(rename = "elementId")]
    pub target: String,
    #[serde(default, rename = "focus")]
    pub _focus: Option<f64>,
    #[serde(default, rename = "gap")]
    pub _gap: Option<f64>,
    #[serde(default, rename = "fixedPoint")]
    pub _fixed_point: Option<[f64; 2]>,
    #[serde(default, rename = "mode")]
    pub _mode: Option<String>,
}
/// What the reader takes from inside the three objects an element may hold, kept beside the typed fields.
#[derive(Default)]
struct Inner {
    corner: Corner,
    constant_width: bool,
    arc: EllipseArc,
}
impl Inner {
    fn read(&mut self, key: &str, value: Option<&[u8]>) -> Result<(), ImportError> {
        let Some(value) = value else {
            return Err(ImportError::malformed());
        };
        match key {
            "roundness" => self.corner = corner(value)?,
            "strokeOptions" => self.constant_width = constant_width(value)?,
            "arc" => self.arc = ellipse_arc(value)?,
            _ => {}
        }
        Ok(())
    }
}
/// What a `roundness` object says: its `type` and, for the adaptive type, its `value`.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Corner {
    pub kind: Option<f64>,
    pub value: Option<f64>,
}
/// The fields of a `roundness` object; anything else names neither.
fn corner(raw: &[u8]) -> Result<Corner, ImportError> {
    let mut found = Corner::default();
    if raw.first() == Some(&b'{') {
        json::object(raw, |key, span| {
            let number = raw.get(span).and_then(|v| serde_json::from_slice::<f64>(v).ok());
            match key {
                "type" => found.kind = number,
                "value" => found.value = number,
                _ => {}
            }
            Ok(())
        })?;
    }
    Ok(found)
}
/// Whether a freehand stroke's `strokeOptions` asks for one width all along (`variability` `constant`).
fn constant_width(raw: &[u8]) -> Result<bool, ImportError> {
    let mut constant = false;
    if raw.first() == Some(&b'{') {
        json::object(raw, |key, span| {
            if key == "variability" {
                // The longest spelling of the word, every letter escaped, is 50 bytes: a longer value is another word.
                constant =
                    raw.get(span).filter(|v| v.len() <= 50).is_some_and(|v| serde_json::from_slice::<String>(v).is_ok_and(|s| s == "constant"));
            }
            Ok(())
        })?;
    }
    Ok(constant)
}
/// What an ellipse's `arc` says.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) enum EllipseArc {
    /// No arc, or one that goes a whole turn or more.
    #[default]
    Whole,
    /// The wedge between the centre and an arc: where the arc starts and how far it goes, in radians.
    Wedge { start: f64, sweep: f64 },
    /// An `arc` that does not say both, or goes nowhere.
    Unreadable,
}
/// How far short of a whole turn a sweep written with few decimals may fall and still be one.
const WHOLE_TURN_SLACK: f64 = 1e-6;
fn ellipse_arc(raw: &[u8]) -> Result<EllipseArc, ImportError> {
    if raw == b"null" {
        return Ok(EllipseArc::Whole);
    }
    let (mut start, mut sweep) = (None, None);
    if raw.first() == Some(&b'{') {
        json::object(raw, |key, span| {
            let number = raw.get(span).and_then(|v| serde_json::from_slice::<f64>(v).ok()).filter(|n| n.is_finite());
            match key {
                "start" => start = number,
                "sweep" => sweep = number,
                _ => {}
            }
            Ok(())
        })?;
    }
    Ok(match (start, sweep) {
        (Some(_), Some(sweep)) if sweep >= TAU - WHOLE_TURN_SLACK => EllipseArc::Whole,
        (Some(start), Some(sweep)) if sweep > 0. => EllipseArc::Wedge { start: start % TAU, sweep },
        _ => EllipseArc::Unreadable,
    })
}
#[derive(Debug, Deserialize)]
pub(crate) struct BoundElement {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
}
/// A number the file may leave out or write as `null`: both read as 0 (and `decode` counts the repair).
fn number_or_zero<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    Ok(Option::<f64>::deserialize(d)?.unwrap_or(0.0))
}
/// A text the file may leave out or write as `null`: both read as empty.
fn text_or_empty<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}
/// The element types the source editor keeps when it loads a file (`draw` is read as `line`, `selection` is an editor helper). Any other type is dropped.
const KNOWN_TYPES: [&str; 14] = [
    "rectangle",
    "diamond",
    "ellipse",
    "text",
    "line",
    "arrow",
    "freedraw",
    "image",
    "frame",
    "magicframe",
    "iframe",
    "embeddable",
    "stickynote",
    "selection",
];
#[derive(Debug, Deserialize)]
pub(crate) struct Element {
    #[serde(default, deserialize_with = "text_or_empty")]
    pub id: String,
    #[serde(default, rename = "frameId")]
    pub frame: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "fileId")]
    pub file: Option<String>,
    #[serde(default)]
    pub scale: Vec<f64>,
    #[serde(default)]
    pub crop: Setting,
    #[serde(default, rename = "containerId")]
    pub container: Option<String>,
    #[serde(default, rename = "boundElements")]
    pub bound: Option<Vec<BoundElement>>,
    #[serde(default, rename = "labelPosition")]
    pub label_position: Option<f64>,
    #[serde(default, rename = "type", deserialize_with = "text_or_empty")]
    pub kind: String,
    #[serde(default, deserialize_with = "number_or_zero")]
    pub x: f64,
    #[serde(default, deserialize_with = "number_or_zero")]
    pub y: f64,
    #[serde(default, deserialize_with = "number_or_zero")]
    pub width: f64,
    #[serde(default, deserialize_with = "number_or_zero")]
    pub height: f64,
    #[serde(default)]
    pub angle: f64,
    #[serde(default, rename = "isDeleted")]
    pub deleted: bool,
    #[serde(default, rename = "groupIds")]
    pub groups: Vec<String>,
    #[serde(default)]
    pub points: Vec<[f64; 2]>,
    #[serde(default)]
    pub pressures: Vec<f64>,
    #[serde(default, rename = "startBinding")]
    pub start_binding: Option<Binding>,
    #[serde(default, rename = "endBinding")]
    pub end_binding: Option<Binding>,
    #[serde(default, rename = "startArrowhead")]
    pub start_arrow: Setting,
    #[serde(default, rename = "endArrowhead")]
    pub end_arrow: Setting,
    #[serde(default)]
    pub roundness: Setting,
    /// Older files' spelling of rounded corners, `round` or `sharp`.
    #[serde(default, rename = "strokeSharpness")]
    pub sharpness: Setting,
    /// Older files' spelling of a text's size and family, such as "20px Virgil".
    #[serde(default)]
    pub font: Setting,
    #[serde(skip)]
    pub arc: EllipseArc,
    #[serde(skip)]
    pub corner: Corner,
    #[serde(skip)]
    pub constant_width: bool,
    #[serde(skip)]
    pub degenerate: bool,
    #[serde(skip)]
    pub point_centre: [f64; 2],
    #[serde(default, rename = "strokeColor")]
    pub stroke: Setting,
    #[serde(default, rename = "backgroundColor")]
    pub background: Setting,
    #[serde(default, rename = "strokeWidth")]
    pub stroke_width: Setting,
    #[serde(default, rename = "strokeStyle")]
    pub stroke_style: Setting,
    #[serde(default, rename = "fillStyle")]
    pub fill_style: Setting,
    #[serde(default, rename = "opacity")]
    pub opacity: Setting,
    #[serde(default, rename = "roughness")]
    pub roughness: Setting,
    #[serde(default, rename = "fontSize")]
    pub font_size: Setting,
    #[serde(default, rename = "fontFamily")]
    pub font_family: Setting,
    #[serde(default, rename = "textAlign")]
    pub text_align: Setting,
    #[serde(default, rename = "verticalAlign")]
    pub vertical_align: Setting,
    #[serde(default, rename = "lineHeight")]
    pub line_height: Setting,
    #[serde(default)]
    pub locked: bool,
    #[serde(default, rename = "text")]
    pub text: Option<String>,
    #[serde(default, rename = "originalText")]
    pub original_text: Option<String>,
    #[serde(default, rename = "link")]
    pub link: Option<String>,
}
pub(crate) struct Scene {
    pub elements: Vec<Element>,
    pub background: Setting,
}

pub(crate) fn decode(bytes: &[u8], budget: &mut Budget<'_>) -> Result<Scene, ImportError> {
    let mut elements = Vec::new();
    let mut ids = BTreeSet::new();
    let mut background = Setting::Missing;
    let mut seen_background = false;
    let mut has_elements = false;
    // The places of the elements that have no id or repeat one: each is given a new id once every element's own id is known.
    let mut renamed = Vec::new();
    json::object(bytes, |key, range| {
        if key == "appState" {
            let raw = bytes.get(range.clone()).ok_or_else(ImportError::malformed)?;
            if raw != b"null" {
                json::object(raw, |key, span| {
                    if key == "viewBackgroundColor" {
                        if seen_background {
                            return Err(ImportError::malformed());
                        }
                        seen_background = true;
                        json::capped_string(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, 256)?;
                        if span.len() > 1538 {
                            return Err(ImportError::limit());
                        }
                        background =
                            serde_json::from_slice(raw.get(span).ok_or_else(ImportError::malformed)?).map_err(|_| ImportError::malformed())?;
                    }
                    Ok(())
                })?;
            }
        }
        if key != "elements" {
            return Ok(());
        }
        // A scene with no elements, or `null`, is an empty drawing (counted below).
        if bytes.get(range.clone()) == Some(b"null".as_slice()) {
            return Ok(());
        }
        has_elements = true;
        json::array(bytes.get(range).ok_or_else(ImportError::malformed)?, |raw| {
            if elements.len() >= budget.limits.max_elements.min(100_000) {
                return Err(ImportError::limit());
            }
            budget.charge(u64::try_from(raw.len()).map_err(|_| ImportError::limit())?, 1536)?;
            // Which of x, y, width and height the file wrote (`null` counts as left out).
            let mut written = [false; 4];
            let mut inner = Inner::default();
            json::object(raw, |key, span| {
                let present = raw.get(span.clone()) != Some(b"null".as_slice());
                match key {
                    "x" => written[0] = present,
                    "y" => written[1] = present,
                    "width" => written[2] = present,
                    "height" => written[3] = present,
                    _ => {}
                }
                let string_cap = match key {
                    "id" | "containerId" | "frameId" | "fileId" => Some(budget.limits.max_id_bytes.min(256)),
                    "text" | "originalText" | "link" | "name" => Some(budget.limits.max_label_bytes.min(1 << 20)),
                    "type" | "strokeColor" | "backgroundColor" | "strokeStyle" | "fillStyle" | "textAlign" | "verticalAlign" | "fontFamily"
                    | "strokeWidth" | "opacity" | "roughness" | "fontSize" | "lineHeight" | "startArrowhead" | "endArrowhead" | "strokeSharpness"
                    | "font" => Some(256),
                    _ => None,
                };
                if let Some(cap) = string_cap {
                    json::capped_string(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, cap)?;
                }
                if key == "boundElements" {
                    let v = raw.get(span.clone()).ok_or_else(ImportError::malformed)?;
                    if v != b"null" {
                        let mut count = 0usize;
                        json::array(v, |item| {
                            count += 1;
                            if count > budget.limits.max_elements.min(100_000) {
                                return Err(ImportError::limit());
                            }
                            budget.charge(1, 1024)?;
                            json::object(item, |key, span| {
                                if matches!(key, "id" | "type") {
                                    json::capped_string(
                                        item.get(span).ok_or_else(ImportError::malformed)?,
                                        if key == "id" { budget.limits.max_id_bytes.min(256) } else { 256 },
                                    )?;
                                }
                                Ok(())
                            })?;
                            if item.len() > 4096 {
                                return Err(ImportError::limit());
                            }
                            Ok(())
                        })?;
                    }
                }
                inner.read(key, raw.get(span.clone()))?;
                if key == "scale" {
                    let mut count = 0;
                    json::array(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, |_| {
                        count += 1;
                        if count > 2 {
                            return Err(ImportError::limit());
                        }
                        Ok(())
                    })?;
                }
                if key == "pressures" {
                    let mut count = 0usize;
                    json::array(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, |_| {
                        count += 1;
                        if count > budget.limits.max_points_each.min(20_000) {
                            return Err(ImportError::limit());
                        }
                        budget.charge(1, 32)
                    })?;
                }
                if key == "points" {
                    let mut count = 0usize;
                    json::array(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, |_| {
                        count = count.checked_add(1).ok_or_else(ImportError::limit)?;
                        if count > budget.limits.max_points_each.min(20_000) {
                            return Err(ImportError::limit());
                        }
                        budget.report.work.points = budget.report.work.points.checked_add(1).ok_or_else(ImportError::limit)?;
                        if budget.report.work.points
                            > u64::try_from(budget.limits.max_points_total.min(1_000_000)).map_err(|_| ImportError::limit())?
                        {
                            return Err(ImportError::limit());
                        }
                        budget.charge(1, 64)
                    })?;
                }
                if matches!(key, "startBinding" | "endBinding") {
                    let binding = raw.get(span.clone()).ok_or_else(ImportError::malformed)?;
                    if binding != b"null" {
                        json::object(binding, |field, value| {
                            if matches!(field, "elementId" | "mode") {
                                json::capped_string(
                                    binding.get(value.clone()).ok_or_else(ImportError::malformed)?,
                                    if field == "elementId" { budget.limits.max_id_bytes.min(256) } else { 256 },
                                )?;
                            }
                            if field == "elementId" && value.len() > budget.limits.max_id_bytes.min(256).saturating_mul(6).saturating_add(2) {
                                return Err(ImportError::limit());
                            }
                            Ok(())
                        })?;
                    }
                }
                if key == "groupIds" {
                    let mut count = 0usize;
                    json::array(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, |id| {
                        count = count.checked_add(1).ok_or_else(ImportError::limit)?;
                        if count > budget.limits.max_group_depth.min(64)
                            || id.len() > budget.limits.max_id_bytes.min(256).saturating_mul(6).saturating_add(2)
                        {
                            return Err(ImportError::limit());
                        }
                        json::capped_string(id, budget.limits.max_id_bytes.min(256))?;
                        budget.charge(u64::try_from(id.len()).map_err(|_| ImportError::limit())?, 512)
                    })?;
                }
                let max = if key == "id" { budget.limits.max_id_bytes.min(256) } else { 256 };
                if matches!(key, "id" | "type" | "containerId" | "fileId" | "frameId") && span.len() > max.saturating_mul(6).saturating_add(2) {
                    return Err(ImportError::limit());
                }
                let cap = if matches!(key, "text" | "originalText" | "link" | "name") {
                    budget.limits.max_label_bytes.min(1 << 20)
                } else if matches!(
                    key,
                    "startArrowhead"
                        | "endArrowhead"
                        | "strokeColor"
                        | "backgroundColor"
                        | "strokeWidth"
                        | "strokeStyle"
                        | "fillStyle"
                        | "opacity"
                        | "roughness"
                        | "fontSize"
                        | "fontFamily"
                        | "textAlign"
                        | "verticalAlign"
                        | "lineHeight"
                        | "strokeSharpness"
                        | "font"
                ) {
                    256
                } else {
                    return Ok(());
                };
                if span.len() > cap.saturating_mul(6).saturating_add(2) {
                    return Err(ImportError::limit());
                }
                Ok(())
            })?;
            let mut e: Element = serde_json::from_slice(raw).map_err(|_| ImportError::malformed())?;
            (e.corner, e.constant_width, e.arc) = (inner.corner, inner.constant_width, inner.arc);
            if admit(&mut e, &mut ids, budget)? {
                renamed.try_reserve(1).map_err(|_| memory())?;
                renamed.push(elements.len());
            }
            crate::legacy::upgrade(&mut e, budget)?;
            repair(&mut e, written, budget)?;
            elements.try_reserve(1).map_err(|_| memory())?;
            elements.push(e);
            budget.report.work.elements += 1;
            Ok(())
        })
    })?;
    if !has_elements {
        budget.note("elements_missing", "elements")?;
    }
    renumber(&mut elements, &renamed, &mut ids, budget)?;
    Ok(Scene { elements, background })
}
/// The new ids of the elements at `renamed`, which have none or repeat one: `~1`, `~2` and on, each one that no element of the file holds, so that what the file says
/// of an id is about the element that holds it first. The counter only rises, so a file of many repeats costs linear work. What is repaired of an element that is
/// drawn is counted.
fn renumber(elements: &mut [Element], renamed: &[usize], ids: &mut BTreeSet<String>, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    let mut fresh: u64 = 0;
    for &at in renamed {
        let candidate = loop {
            fresh = fresh.checked_add(1).ok_or_else(ImportError::limit)?;
            let candidate = format!("~{fresh}");
            budget.identity(candidate.len(), ids.len())?;
            if !ids.contains(&candidate) {
                break candidate;
            }
        };
        ids.insert(candidate.clone());
        let e = elements.get_mut(at).ok_or_else(ImportError::malformed)?;
        let old = std::mem::replace(&mut e.id, candidate);
        if !e.deleted {
            budget.note("id_repaired", &old)?;
        }
    }
    Ok(())
}
/// What a parsed element is: its type (`draw` is read as `line`, a helper or a type the editor does not know is not drawn), its identity, its references and its label
/// position. True for an element with no id, or with one an earlier element has: it is given a new id by [`renumber`], and what other elements say of the old id is about
/// the first holder.
fn admit(e: &mut Element, ids: &mut BTreeSet<String>, budget: &mut Budget<'_>) -> Result<bool, ImportError> {
    if e.id.len() > budget.limits.max_id_bytes.min(256) || e.kind.len() > 256 {
        return Err(ImportError::limit());
    }
    // Selection rectangles are editor helpers, not drawing content, and any other type the editor does not know is dropped as the editor drops it, and counted.
    // Identity and budgets still apply to them all.
    if e.kind == "draw" {
        e.kind = String::from("line");
    }
    e.deleted |= e.kind == "selection";
    if !e.deleted && !KNOWN_TYPES.contains(&e.kind.as_str()) {
        budget.note("element_dropped", &e.kind)?;
        e.deleted = true;
    }
    // What is repaired of an element that is drawn is counted; the same repair of one that is not drawn is made without a count.
    let live = !e.deleted;
    if e.groups.iter().any(|g| g.is_empty() || g.len() > budget.limits.max_id_bytes.min(256)) {
        return Err(ImportError::new(ErrorKind::InvalidReference, "scenejson_group_invalid", "the scene contains an empty or oversized group ID"));
    }
    budget.identity(e.id.len(), ids.len())?;
    let repeated = e.id.is_empty() || ids.contains(&e.id);
    if !repeated {
        ids.insert(e.id.clone());
    }
    let cap = budget.limits.max_id_bytes.min(256);
    if e.file.as_ref().is_some_and(|s| s.len() > cap)
        || e.container.as_ref().is_some_and(|s| s.len() > cap)
        || e.bound.iter().flatten().any(|v| v.id.len() > cap || v.kind.len() > 256)
    {
        return Err(ImportError::limit());
    }
    for binding in [&e.start_binding, &e.end_binding].into_iter().flatten() {
        if binding.target.len() > cap || binding._mode.as_ref().is_some_and(|s| s.len() > 256) {
            return Err(ImportError::limit());
        }
    }
    if let Some(v) = e.label_position {
        let (held, clamped) = held_on_path(v);
        e.label_position = held;
        if clamped && live {
            budget.note("label_position_clamped", &e.id)?;
        }
    }
    Ok(repeated)
}
/// A label position held within 0 to 1, as the source editor holds it, and whether it had to be moved there; one that is no number is none.
fn held_on_path(v: f64) -> (Option<f64>, bool) {
    if !v.is_finite() {
        return (None, false);
    }
    if (0.0..=1.0).contains(&v) { (Some(v), false) } else { (Some(v.clamp(0.0, 1.0)), true) }
}

/// The numbers of a parsed element: their range, the position or size the file leaves out (0), a negative size (turned positive with the position moved, as the source
/// editor does), the two points a line or arrow with fewer than two is given (a freehand stroke with none has nothing to draw), and the centre of its points.
fn repair(e: &mut Element, written: [bool; 4], budget: &mut Budget<'_>) -> Result<(), ImportError> {
    let live = !e.deleted;
    let in_range = |n: f64| n.is_finite() && n.abs() <= budget.limits.max_coord.min(1_000_000.);
    if !e.points.iter().flatten().copied().all(in_range) || ![e.x, e.y, e.width, e.height].into_iter().all(in_range) || !e.angle.is_finite() {
        return Err(bad_number());
    }
    if live && !written.iter().all(|w| *w) {
        budget.note("geometry_defaulted", &e.id)?;
    }
    if e.width < 0.0 || e.height < 0.0 {
        (e.x, e.width) = turned(e.x, e.width);
        (e.y, e.height) = turned(e.y, e.height);
        if live {
            budget.note("size_repaired", &e.id)?;
        }
    }
    repair_path(e, live, budget)?;
    e.angle %= std::f64::consts::TAU;
    if !e.deleted && !matches!(e.kind.as_str(), "line" | "arrow" | "freedraw") && (e.width == 0.0 || e.height == 0.0) {
        e.degenerate = true;
        e.width = e.width.max(1.0);
        e.height = e.height.max(1.0);
        budget.note("degenerate_shape", &e.id)?;
    }
    Ok(())
}
/// A position and a size along one axis, a negative size turned positive with the position moved by it, so that the box keeps the place the file gives it.
fn turned(at: f64, size: f64) -> (f64, f64) {
    if size < 0.0 { (at + size, -size) } else { (at, size) }
}
/// The points of a line, arrow or stroke: the two a line or arrow with fewer than two is given, the end of a freehand stroke with none, and the centre of the box of the points.
fn repair_path(e: &mut Element, live: bool, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    match e.kind.as_str() {
        "line" | "arrow" if e.points.len() < 2 => {
            budget.report.work.points = budget.report.work.points.checked_add(2).ok_or_else(ImportError::limit)?;
            if budget.report.work.points > u64::try_from(budget.limits.max_points_total.min(1_000_000)).map_err(|_| ImportError::limit())? {
                return Err(ImportError::limit());
            }
            budget.charge(2, 128)?;
            e.points = vec![[0.0, 0.0], [e.width, e.height]];
            if live {
                budget.note("path_repaired", &e.id)?;
            }
        }
        "freedraw" if e.points.is_empty() => {
            if live {
                budget.note("stroke_dropped", &e.id)?;
            }
            e.deleted = true;
        }
        _ => {}
    }
    if let Some((lo, hi)) = points_box(&e.points) {
        let ([lx, ly], [hx, hy]) = (lo, hi);
        e.point_centre = [(lx + hx) * 0.5, (ly + hy) * 0.5];
        if e.kind == "freedraw" && lo == hi {
            e.degenerate = true;
        }
    }
    Ok(())
}

/// The lowest and the highest corner of the box of `points`, or `None` when there are none.
fn points_box(points: &[[f64; 2]]) -> Option<([f64; 2], [f64; 2])> {
    let first = *points.first()?;
    Some(points.iter().fold((first, first), |(lo, hi), [x, y]| ([lo[0].min(*x), lo[1].min(*y)], [hi[0].max(*x), hi[1].max(*y)])))
}

pub(crate) fn bad_number() -> ImportError {
    ImportError::new(ErrorKind::InvalidNumber, "scenejson_bad_number", "the scene has a nonfinite or out-of-range coordinate")
}
pub(crate) fn memory() -> ImportError {
    ImportError::new(ErrorKind::OutOfMemory, "scenejson_out_of_memory", "there is not enough memory to import the scene")
}

#[cfg(kani)]
mod kani_proofs;
