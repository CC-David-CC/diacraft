//! The drawing tools' side of the engine: `shape.draw` draws a shape with the Rectangle, Ellipse, Line, Freeform, Arc or Pencil tool from the points of a drag, or carries
//! a shape's path on from its end vertex, and `shape.close` closes an open path. The rules are named in `draw/pen`, `stencil/drawn.rs` and `docs/editing-commands.md`. A new shape with
//! two ends (a line, an arc, a stroke of one segment) has each end that `begin` or `end` names glued to a connection point in the step that makes it.
//!
//! Lengths are paper inches on the page, as the other editing commands have them; the cells hold the page's drawing units, and the command turns them at its edge.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::params::{end_of, optional_number, optional_whole, page_for, units_per_inch};
use super::{CommandSpec, has_document, required_text, required_u32};
use crate::Session;
use crate::draw::pen::edit::{self, Ends};
use crate::draw::pen::{self, DEFAULT_SMOOTHING, DEFAULT_TOLERANCE, MAX_STROKE_POINTS, P, Settings, Tool};
use crate::draw::{self, End, Problem, Which};
use crate::error::{Result, bad, failed};
use crate::undo_label;

/// The command's own name, which a drawing that is no 1-D shape keeps as its undo step's name.
const DRAW_A_SHAPE: &str = "Draw a Shape";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.draw",
            DRAW_A_SHAPE,
            ["Home", "Tools", "Drawing Tools"],
            None,
            "page: whole number, the id of the page; \
             tool: text, rectangle, ellipse, line, freeform, arc or pencil; \
             points: array of [x, y] pairs, inches from the page's left and bottom edges, at most 5000 of them: the rectangle, ellipse, line and arc tools read the first and the last (the two \
             ends of a drag: a rectangle's and an ellipse's opposite corners, a line's and an arc's ends), the pencil and the freeform tool read the whole stroke; \
             shift: true or false, optional (default false), Shift held: a square, a circle, or a straight segment from the first point held to a step of 45 degrees; \
             tolerance: number, optional, 0.0001 to 10 inches (default 0.03125), the most the lines and arcs of the pencil, or the curve of the freeform tool, may stand from the stroke; \
             smoothing: number, optional, 0 to 1 (default 0.5), how much the freeform stroke is smoothed before the curve is fitted; \
             continue: whole number, optional, the id of a shape on the page whose open path goes on from its end vertex (the line, arc, freeform and pencil tools): the first point is \
             taken to be that vertex, and the shape's box grows to the new path; \
             close: true or false, optional (default false), the last point is put on the first vertex of the path (the stroke's own with the pencil and freeform tools, the shape's with \
             continue) and the path is closed and takes the fill; \
             begin: object, optional, {id, point}, the connection point the first end of the new shape is glued to in the same undo step: id a shape on the page, point the number of its \
             connection point from 0. Only a new shape with two ends takes it (a line, an arc, a pencil or freeform stroke of one segment), so it is refused for any other and with continue. \
             An end that cannot be glued (the shape or the point is not there, or the shape's layers allow no glue) stays where the points have it, and the result's notes say why; \
             end: object, optional, {id, point}, the same for the last end of the new shape",
            has_document,
            draw_command
        ),
        cmd!(
            "shape.close",
            "Close Shape",
            ["Draw", "Create"],
            None,
            "id: whole number, the shape whose open path is closed with a straight segment from its end vertex to its first, so that it takes the fill; \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            close_command
        ),
    ]
}

/// The drawing units to a paper inch on a page.
fn scale(s: &Session, page: u32) -> f64 {
    s.document().map_or(1.0, |doc| units_per_inch(doc, page))
}

/// A true-or-false parameter: `None` where it is left out or null.
fn flag(p: &Value, key: &str, cmd: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// The stroke `p` gives as `points`: an array of `[x, y]` pairs of numbers, at most [`MAX_STROKE_POINTS`] (counted before any is read).
fn points_of(p: &Value, cmd: &str) -> Result<Vec<P>> {
    let Some(Value::Array(items)) = p.get("points") else {
        return Err(bad(cmd, "`points` must be an array of [x, y] pairs, inches from the page's left and bottom edges"));
    };
    if items.len() > MAX_STROKE_POINTS {
        return Err(bad(cmd, format!("`points` holds at most {MAX_STROKE_POINTS} points, and this has {}", items.len())));
    }
    items
        .iter()
        .map(|item| match item {
            Value::Array(pair) => match pair.as_slice() {
                [Value::Number(x), Value::Number(y)] => match (x.as_f64(), y.as_f64()) {
                    (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Ok((x, y)),
                    _ => Err(bad(cmd, "each point of `points` must be a pair of finite numbers")),
                },
                _ => Err(bad(cmd, "each point of `points` must be a pair of numbers: [x, y]")),
            },
            _ => Err(bad(cmd, "each point of `points` must be a pair of numbers: [x, y]")),
        })
        .collect()
}

/// An end of a new shape that `shape.draw` is asked to glue: the parameter that names it, which end it is, and the connection point as the shape's id and the point's number.
type Asked = (&'static str, Which, (u32, u32));

/// The ends that `begin` and `end` name, each a connection point of a shape.
fn asked_ends(p: &Value, cmd: &str) -> Result<Vec<Asked>> {
    let mut asked = Vec::new();
    for (key, which) in [("begin", Which::Begin), ("end", Which::End)] {
        if p.get(key).is_none_or(Value::is_null) {
            continue;
        }
        // The scale is for a place, which this does not take.
        match end_of(p, key, cmd, 1.0)? {
            End::Shape { id, point: Some(point) } => asked.push((key, which, (id, point))),
            _ => return Err(bad(cmd, format!("`{key}` names a connection point of a shape: {{id, point}}"))),
        }
    }
    Ok(asked)
}

/// What comes of the ends asked for: the glue to write, what the answer says of each, and why an end is not glued.
#[derive(Default)]
struct Ties {
    glue: Vec<(Which, End)>,
    answer: Vec<(&'static str, Value)>,
    notes: Vec<String>,
}

impl Ties {
    /// Puts each end that can be glued on its connection point, before the stroke is fitted, so that the shape is made between the places its ends will have. An end that cannot be glued
    /// stays where the stroke has it. `k` is the drawing units to a paper inch.
    fn of(doc: &Document, page: u32, k: f64, asked: &[Asked], points: &mut [P]) -> Ties {
        let mut ties = Ties::default();
        for &(key, which, (id, point)) in asked {
            match draw::glue_place(doc, page, id, point) {
                Ok((x, y)) => {
                    let at = Some((x / k, y / k));
                    let (first, last) = if which == Which::Begin { (at, None) } else { (None, at) };
                    tied(points, first, last);
                    ties.glue.push((which, End::Shape { id, point: Some(point) }));
                    ties.answer.push((key, json!({ "id": id, "point": point })));
                }
                Err(problem) => {
                    ties.answer.push((key, Value::Null));
                    ties.notes.push(format!("the {key} is not glued: {}", problem.message));
                }
            }
        }
        ties
    }

    /// Adds to the command's answer, for each end asked for, the connection point it is glued to or null, and the reasons.
    fn tell(self, answer: &mut Value) {
        let Some(map) = answer.as_object_mut() else { return };
        for (key, value) in self.answer {
            map.insert(key.to_owned(), value);
        }
        if !self.notes.is_empty() {
            map.insert("notes".to_owned(), json!(self.notes));
        }
    }
}

/// The first point of the stroke made `at`, and with `to` the last one.
fn tied(points: &mut [P], at: Option<P>, to: Option<P>) {
    if let (Some(at), Some(first)) = (at, points.first_mut()) {
        *first = at;
    }
    if let (Some(to), Some(last)) = (to, points.last_mut()) {
        *last = to;
    }
}

/// Draws a shape, or carries a path on → `{page, id, tool, rows, closed, continued, width, height}`: the size of the shape's box in inches. For each of `begin` and `end` given, the
/// answer has the same key with the connection point the end was glued to, or null with the reason in `notes`.
fn draw_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.draw";
    let page = required_u32(p, "page", ID)?;
    let word = required_text(p, "tool", ID)?;
    let tool = Tool::from_name(word).ok_or_else(|| {
        bad(ID, format!("no tool `{}`; the tools are rectangle, ellipse, line, freeform, arc and pencil", crate::error::shown(word)))
    })?;
    let points = points_of(p, ID)?;
    let settings = Settings {
        shift: flag(p, "shift", ID)?.unwrap_or(false),
        tolerance: optional_number(p, "tolerance", ID)?.unwrap_or(DEFAULT_TOLERANCE),
        smoothing: optional_number(p, "smoothing", ID)?.unwrap_or(DEFAULT_SMOOTHING),
    };
    let close = flag(p, "close", ID)?.unwrap_or(false);
    let continuing = optional_whole(p, "continue", ID)?;
    let asked = asked_ends(p, ID)?;
    const TWO_ENDS: &str = "`begin` and `end` glue the two ends of a new line, arc or curve of one segment";
    // The rectangle and the ellipse tool make closed shapes, and a path that goes on has two segments: refused before anything is put on a point or fitted.
    if !asked.is_empty() && (continuing.is_some() || !tool.goes_on()) {
        return Err(bad(ID, format!("{TWO_ENDS}: they do not go with `continue`, nor with the rectangle or the ellipse tool")));
    }
    let mut ties = Ties::default();
    let k = scale(s, page);
    let fit = |points: &[P]| pen::draw(tool, points, &settings).and_then(|drawn| drawn.scaled(k));
    // The id is above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let above = s.id_floor(page);
    let (made, continued) = match continuing {
        None => {
            let mut points = points;
            if close {
                if !matches!(tool, Tool::Pencil | Tool::Freeform) {
                    return Err(bad(
                        ID,
                        "`close` closes the stroke of the pencil or the freeform tool; the other tools close a path with `continue`",
                    ));
                }
                let first = points.first().copied();
                tied(&mut points, None, first);
            }
            ties = Ties::of(s.document().ok_or_else(|| failed(ID, "no document open"))?, page, k, &asked, &mut points);
            let drawn = fit(&points).map_err(|problem| problem.into_engine(ID))?;
            if !asked.is_empty() && edit::one_d_of(&drawn).is_none() {
                return Err(bad(ID, format!("{TWO_ENDS}, and what this call draws has a box")));
            }
            // The step's name is the reference's for the shapes it was read for: "Add 1-D Shape" for a drawn 1-D shape and "Add Rectangle" for the Rectangle
            // tool's; every other shape it draws keeps the command's own name.
            let label = if edit::one_d_of(&drawn).is_some() {
                undo_label::ADD_ONE_D_SHAPE
            } else if tool == Tool::Rectangle {
                undo_label::ADD_RECTANGLE
            } else {
                DRAW_A_SHAPE
            };
            let follow = s.apply_theme_to_new_shapes();
            let made = s.edit(label, |doc| {
                let made = edit::add_drawn_shape_above(doc, page, tool, &drawn, above).map_err(|problem| problem.into_engine(ID))?;
                // A page that has a theme gives it to the new shape (`theme/apply.rs`) unless Apply Theme to New Shapes is off, in the same undo step.
                crate::theme::new_shapes(doc, page, &[made.id], follow).map_err(|problem| problem.into_engine(ID))?;
                // The formatting set with nothing selected goes on the new shape, after the theme, in the same undo step (`formatting/next.rs`).
                crate::formatting::take_next_format(doc, page, made.id).map_err(|problem| problem.into_engine(ID))?;
                crate::draw::layers::join_active(doc, page, made.id).map_err(|problem| problem.into_engine(ID))?;
                // The glue of the ends, as `connector.reconnect` writes it, in the same undo step.
                for (which, to) in &ties.glue {
                    draw::reconnect_connector(doc, page, made.id, *which, to).map_err(|problem| problem.into_engine(ID))?;
                }
                // A page with Auto Size on grows to take the shape in (`draw/page_fit.rs`), in the same undo step.
                draw::fit_page(doc, page, &[made.id]).map_err(|problem| problem.into_engine(ID))?;
                Ok(made)
            })?;
            s.note_id(page, made.id);
            (made, false)
        }
        Some(id) => {
            if !tool.goes_on() {
                return Err(bad(
                    ID,
                    format!("`continue` goes on from the end of a path with the line, arc, freeform or pencil tool, not the {}", tool.name()),
                ));
            }
            let made = s.edit(DRAW_A_SHAPE, |doc| {
                let made = edit::continue_shape(doc, page, id, close, |ends: Ends| {
                    // The stroke is tied to the end of the path, and with `close` to its start: both are in drawing units, the stroke in inches.
                    let inches = |q: P| (q.0 / k, q.1 / k);
                    let mut points = points;
                    tied(&mut points, Some(inches(ends.end)), close.then(|| inches(ends.start)));
                    let drawn = fit(&points)?;
                    // The rows without the move to the first point: the path is already there.
                    Ok(drawn.rows.into_iter().skip(1).collect())
                })
                .map_err(|problem| problem.into_engine(ID))?;
                draw::fit_page(doc, page, &[id]).map_err(|problem| problem.into_engine(ID))?;
                Ok(made)
            })?;
            (made, true)
        }
    };
    let mut answer = json!({
        "page": page,
        "id": made.id,
        "tool": tool.name(),
        "rows": made.rows,
        "closed": made.closed,
        "continued": continued,
        "width": made.width / k,
        "height": made.height / k,
    });
    ties.tell(&mut answer);
    Ok(answer)
}

/// Closes the open path of a shape → `{page, id, rows, closed, width, height}`.
fn close_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.close";
    let id = required_u32(p, "id", ID)?;
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let page = page_for(doc, named, &[id], ID)?;
    let k = scale(s, page);
    let made = s.edit("Close shape", |doc| {
        let made = edit::close_shape(doc, page, id).map_err(|problem: Problem| problem.into_engine(ID))?;
        draw::fit_page(doc, page, &[id]).map_err(|problem| problem.into_engine(ID))?;
        Ok(made)
    })?;
    Ok(json!({ "page": page, "id": id, "rows": made.rows, "closed": made.closed, "width": made.width / k, "height": made.height / k }))
}
