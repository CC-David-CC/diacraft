//! Edit Points: the Pencil tool's editing of the vertices of a drawn shape. `shape.vertices` lists the sections,
//! rows, vertices and control points of a shape, and `shape.vertex_move`, `shape.vertex_add`, `shape.vertex_delete`, `shape.segment_bend` and `shape.arc_eccentricity` change
//! them, each as one undo step. The rules are named in `draw/pen/vertices` and `docs/editing-commands.md`.
//!
//! Lengths are paper inches from the page's left and bottom edges, as the other editing commands have them; the cells hold the page's drawing units, and the command turns them at
//! its edge. A row is named by the `IX` of its section (0 for the first) and its own `IX`, as the ShapeSheet names `Geometry1.X3`.

use serde_json::{Value, json};

use super::params::{optional_number, optional_whole, page_for, required_number, units_per_inch};
use super::{CommandSpec, has_document, required_u32};
use crate::Session;
use crate::draw::pen::vertices::{self, Done, Listing};
use crate::draw::{self, Problem};
use crate::error::{Result, bad, failed};
use crate::undo_label;

/// How far from an outline a place may be to be on it, and how far from a chord a control point may be to make the segment straight, in paper inches.
const DEFAULT_REACH: f64 = 0.05;

/// The farthest reach a call may give, in paper inches.
const MOST_REACH: f64 = 10.0;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "shape.vertices",
            "List Vertices",
            ["Home", "Tools", "Drawing Tools"],
            None,
            "id: whole number, the shape whose points are listed; \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            vertices_command
        ),
        cmd!(
            "shape.vertex_move",
            "Move Vertex",
            ["Home", "Tools", "Drawing Tools"],
            None,
            "id: whole number, the shape; \
             section: whole number, the IX of its Geometry section (0 for the first); \
             row: whole number, the IX of the row whose vertex moves; \
             x: number, inches from the page's left edge, where the vertex goes; \
             y: number, inches from the page's bottom edge; \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            move_command
        ),
        cmd!(
            "shape.vertex_add",
            "Add Vertex",
            ["Home", "Tools", "Drawing Tools"],
            None,
            "id: whole number, the shape; \
             x: number, inches from the page's left edge, the place on the outline where the vertex is added; \
             y: number, inches from the page's bottom edge; \
             section: whole number, optional, the IX of the Geometry section (default: the section whose outline is nearest the place, the last on a tie); \
             reach: number, optional, more than 0 and at most 10 inches (default 0.05), how far from the outline the place may be; \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            add_command
        ),
        cmd!(
            "shape.vertex_delete",
            "Delete Vertex",
            ["Home", "Tools", "Drawing Tools"],
            None,
            "id: whole number, the shape; \
             section: whole number, the IX of its Geometry section (0 for the first); \
             row: whole number, the IX of the row whose vertex goes: the next segment then draws from the vertex before it; \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            delete_command
        ),
        cmd!(
            "shape.segment_bend",
            "Bend Segment",
            ["Home", "Tools", "Drawing Tools"],
            None,
            "id: whole number, the shape; \
             section: whole number, the IX of its Geometry section (0 for the first); \
             row: whole number, the IX of the row that ends the segment, a LineTo, ArcTo or EllipticalArcTo row; \
             x: number, inches from the page's left edge, the place the segment passes through (its control point); \
             y: number, inches from the page's bottom edge; \
             reach: number, optional, more than 0 and at most 10 inches (default 0.05), a place this near the chord makes the segment a LineTo; \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            bend_command
        ),
        cmd!(
            "shape.arc_eccentricity",
            "Set Arc Eccentricity",
            ["Home", "Tools", "Drawing Tools"],
            None,
            "id: whole number, the shape; \
             section: whole number, the IX of its Geometry section (0 for the first); \
             row: whole number, the IX of an EllipticalArcTo row; \
             angle: number, degrees, the direction of the major axis (the row's C); \
             ratio: number, more than 0 and at most 1000, the major axis over the minor (the row's D, 1 for a circle); \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            eccentricity_command
        ),
    ]
}

/// The page the call means and its drawing units to a paper inch.
fn page_and_scale(s: &Session, p: &Value, id: u32, cmd: &str) -> Result<(u32, f64)> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    let page = page_for(doc, named, &[id], cmd)?;
    Ok((page, units_per_inch(doc, page)))
}

/// The place `x`, `y` of the call, in the page's drawing units.
fn place_of(p: &Value, cmd: &str, k: f64) -> Result<(f64, f64)> {
    Ok((required_number(p, "x", cmd)? * k, required_number(p, "y", cmd)? * k))
}

/// The reach of the call in drawing units: `reach` inches, or the default.
fn reach_of(p: &Value, cmd: &str, k: f64) -> Result<f64> {
    let inches = optional_number(p, "reach", cmd)?.unwrap_or(DEFAULT_REACH);
    if !(inches > 0.0 && inches <= MOST_REACH) {
        return Err(bad(cmd, format!("`reach` must be more than 0 and at most {MOST_REACH} inches")));
    }
    Ok(inches * k)
}

/// Runs an edit of the points as one undo step named `label`, the page taking the shape in when it grows (Auto Size); no step when it changed nothing.
fn edited(
    s: &mut Session,
    cmd: &str,
    label: &str,
    (page, id): (u32, u32),
    make: impl FnOnce(&mut diacraft_doc::Document) -> std::result::Result<Done, Problem>,
) -> Result<Done> {
    s.edit_if(label, |doc| {
        let done = make(doc).map_err(|problem| problem.into_engine(cmd))?;
        if done.changed {
            draw::fit_page(doc, page, &[id]).map_err(|problem| problem.into_engine(cmd))?;
        }
        let changed = done.changed;
        Ok((done, changed))
    })
}

/// What an edit answers: `{page, id, section, row?, rows, width, height, changed}`, the size of the box in inches.
fn answer(page: u32, id: u32, row: Option<u32>, done: &Done, k: f64) -> Value {
    let mut out = json!({"page": page, "id": id, "section": done.section, "rows": done.rows, "width": done.width / k, "height": done.height / k, "changed": done.changed});
    if let (Some(row), Some(map)) = (row, out.as_object_mut()) {
        map.insert("row".to_owned(), json!(row));
    }
    out
}

/// A place of the page as the listing gives it, in inches.
fn point((x, y): (f64, f64)) -> Value {
    json!({"x": x, "y": y})
}

/// The listing as the command answers it.
fn listing_json(listing: &Listing) -> Value {
    let sections: Vec<Value> = listing
        .sections
        .iter()
        .map(|section| {
            let rows: Vec<Value> = section
                .rows
                .iter()
                .map(|row| {
                    let mut out = json!({"row": row.row, "kind": row.kind, "x": row.at.0, "y": row.at.1, "editable": row.editable});
                    if let Some(map) = out.as_object_mut() {
                        if let Some(control) = row.control {
                            map.insert("control".to_owned(), point(control));
                        }
                        if let Some(reason) = &row.reason {
                            map.insert("reason".to_owned(), json!(reason));
                        }
                        if let Some(e) = &row.ellipse {
                            let ellipse = json!({"centre": point(e.centre), "major": point(e.major), "minor": point(e.minor), "angle": e.angle, "ratio": e.ratio});
                            map.insert("ellipse".to_owned(), ellipse);
                        }
                    }
                    out
                })
                .collect();
            json!({"section": section.section, "closed": section.closed, "no_show": section.no_show, "rows": rows})
        })
        .collect();
    let mut out = json!({"page": listing.page, "id": listing.id, "editable": listing.editable, "cut": listing.cut, "sections": sections});
    if let (Some(reason), Some(map)) = (&listing.reason, out.as_object_mut()) {
        map.insert("reason".to_owned(), json!(reason));
    }
    out
}

/// Lists the points of a shape → `{page, id, editable, reason?, cut, sections: [{section, closed, no_show, rows: [{row, kind, x, y, control?, editable, reason?, ellipse?}]}]}`.
fn vertices_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.vertices";
    let id = required_u32(p, "id", ID)?;
    let (page, _) = page_and_scale(s, p, id, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let listing = vertices::list(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    Ok(listing_json(&listing))
}

/// Moves a vertex → `{page, id, section, row, rows, width, height, changed}`.
fn move_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.vertex_move";
    let id = required_u32(p, "id", ID)?;
    let (section, row) = (required_u32(p, "section", ID)?, required_u32(p, "row", ID)?);
    let (page, k) = page_and_scale(s, p, id, ID)?;
    let to = place_of(p, ID, k)?;
    let done = edited(s, ID, undo_label::MOVE_VERTEX, (page, id), |doc| vertices::move_vertex(doc, page, id, section, row, to))?;
    Ok(answer(page, id, Some(row), &done, k))
}

/// Adds a vertex → `{page, id, section, rows, width, height, changed}`.
fn add_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.vertex_add";
    let id = required_u32(p, "id", ID)?;
    let section = optional_whole(p, "section", ID)?;
    let (page, k) = page_and_scale(s, p, id, ID)?;
    let (at, reach) = (place_of(p, ID, k)?, reach_of(p, ID, k)?);
    let done = edited(s, ID, undo_label::ADD_VERTEX, (page, id), |doc| vertices::add_vertex(doc, page, id, section, at, reach))?;
    Ok(answer(page, id, None, &done, k))
}

/// Takes a vertex out → `{page, id, section, row, rows, width, height, changed}`.
fn delete_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.vertex_delete";
    let id = required_u32(p, "id", ID)?;
    let (section, row) = (required_u32(p, "section", ID)?, required_u32(p, "row", ID)?);
    let (page, k) = page_and_scale(s, p, id, ID)?;
    let done = edited(s, ID, undo_label::DELETE_VERTEX, (page, id), |doc| vertices::delete_vertex(doc, page, id, section, row))?;
    Ok(answer(page, id, Some(row), &done, k))
}

/// Bends a segment → `{page, id, section, row, rows, width, height, changed}`.
fn bend_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.segment_bend";
    let id = required_u32(p, "id", ID)?;
    let (section, row) = (required_u32(p, "section", ID)?, required_u32(p, "row", ID)?);
    let (page, k) = page_and_scale(s, p, id, ID)?;
    let (to, reach) = (place_of(p, ID, k)?, reach_of(p, ID, k)?);
    let done = edited(s, ID, undo_label::CHANGE_SEGMENT, (page, id), |doc| vertices::bend_segment(doc, page, id, section, row, to, reach))?;
    Ok(answer(page, id, Some(row), &done, k))
}

/// Sets the eccentricity of an elliptical arc → `{page, id, section, row, rows, width, height, changed}`.
fn eccentricity_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.arc_eccentricity";
    let id = required_u32(p, "id", ID)?;
    let (section, row) = (required_u32(p, "section", ID)?, required_u32(p, "row", ID)?);
    let (angle, ratio) = (required_number(p, "angle", ID)?, required_number(p, "ratio", ID)?);
    let (page, k) = page_and_scale(s, p, id, ID)?;
    let done =
        edited(s, ID, undo_label::CHANGE_ARC, (page, id), |doc| vertices::set_eccentricity(doc, page, id, section, row, angle.to_radians(), ratio))?;
    Ok(answer(page, id, Some(row), &done, k))
}
