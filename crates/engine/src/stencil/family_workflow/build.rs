//! The finisher of the workflow stencils: what a master's shape holds besides what the generic build gives it (its box, its connection points and a text block that follows its size).
//!
//! * Our rule: a picture is a group whose members each cover the whole box and paint one look. Each `Geometry` section is one path, and a member holds at most eight, which is as
//!   many as a window reads of a shape. A part joins an earlier member of its look when nothing painted in between covers it, so the painting order is the picture's.
//! * Our rule: a group has no figure of its own, so its box is a `Geometry` section with no line and no fill: a connection point at the middle of a side lies on it, whatever the
//!   picture draws there, and a connector glued to the shape's outline reaches it.
//! * M6: the words of a master stand on a member on top of its group (`IsTextEditTarget` 0: an `.odg` save takes a text on a member and not on a group). The name typed on a pictogram stands below it: the block is as wide and as tall as the text, its centre half its height under the box, held by the control
//!   `Reposition Text`, and level on the page however the shape is turned. A box of a workflow holds its text in the part of the box beside its badge.
//! * M11: a row the reference gives to an action tag holds the tag key [`TAG`], whose tag DiaCraft does not make, and `Invisible` 1, so no menu shows it. A row of the
//!   shape's own menu whose effect is not known is `Disabled`; `Properties` opens the Shape Data window (`DOCMD(1312)`), as DiaCraft's catalogue reads that label.
//! * A 3-D pictogram is the 2-D picture fitted in the box less the depth, with the faces [`super::relief`] makes behind each body of the picture. A body is a filled
//!   part that no earlier body covers; the details drawn on a body (windows, lines, dots) stay flat on its front.

use std::sync::Arc;

use diacraft_doc::{Cell, Links, Row, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value};

use super::glyphs;
use super::pen::{At, Ink, Look, Part, Pen, Step, Tone};
use super::spec::{Def, Kind, Mark, MenuRow};
use super::{pictures, relief};
use crate::stencil::group_master::Factor;
use crate::stencil::look::Flag;
use crate::stencil::maths::SameMaths;
use crate::stencil::{Co, MASTER_SHAPE_ID, Seg, Units, fh, fk, flagged_section, fw, length, number_text, path_sections, plain, put, row};

const MM_PER_INCH: f64 = 25.4;
/// The most `Geometry` sections of one member.
const SECTIONS_PER_MEMBER: usize = 8;
/// The most members of one picture (the catalogue's own cap).
pub(super) const MAX_PICTURE_MEMBERS: usize = 31;
/// The tag key of the menu rows that belong to the reference's action tag, which DiaCraft does not make.
pub(super) const TAG: &str = "WorkflowSettings";
/// The height of the heading of a stage, a step or a loop, in millimetres (field M12, `User.HdrHeight`).
const HEADING_MM: f64 = 12.0;
/// How far the relief reaches, as a share of the shorter side of the box.
const DEPTH: f64 = 0.09;

/// A number of millimetres in inches.
fn inches(mm: f64) -> f64 {
    mm / MM_PER_INCH
}

/// A share to a millionth, so that the number a formula writes is the number its value is worked out with.
fn tidy(v: f64) -> f64 {
    let rounded = (v * 1.0e6).round() / 1.0e6;
    if rounded.is_finite() { rounded } else { 0.0 }
}

/// A formula that the master's build works out.
fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None)
}

/// A formula of a length.
fn length_of(text: &str) -> Cell {
    formula(text).with_unit("IN")
}

/// A text constant.
fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

fn named_row(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    for (cell, value) in cells {
        put(&mut row.cells, cell, value);
    }
    Arc::new(row)
}

/// Where the canvas of a picture stands in the box: a place of the canvas to shares of the box.
#[derive(Clone, Copy)]
struct Fit {
    scale: f64,
    left: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

impl Fit {
    /// The canvas fitted into the part of a box of `size` millimetres that starts at the shares `from` and covers the shares `take`, with one scale in both directions and in its middle.
    fn new(canvas: (f64, f64), size: (f64, f64), from: (f64, f64), take: (f64, f64)) -> Fit {
        let (width, height) = size;
        let scale = (take.0 * width / canvas.0).min(take.1 * height / canvas.1);
        let left = from.0 * width + (take.0 * width - scale * canvas.0) / 2.0;
        let bottom = from.1 * height + (take.1 * height - scale * canvas.1) / 2.0;
        Fit { scale, left, bottom, width, height }
    }

    fn share(&self, (x, y): At) -> (f64, f64) {
        (tidy((self.left + self.scale * x) / self.width), tidy((self.bottom + self.scale * y) / self.height))
    }

    fn place(&self, at: At) -> (Co, Co) {
        let (x, y) = self.share(at);
        (fw(x), fh(y))
    }

    fn seg(&self, step: &Step) -> Seg {
        match step {
            Step::Move(p) => {
                let (x, y) = self.place(*p);
                Seg::Move(x, y)
            }
            Step::Line(p) => {
                let (x, y) = self.place(*p);
                Seg::Line(x, y)
            }
            Step::Arc { to, via, rx, ry } => Seg::Half {
                to: self.place(*to),
                via: self.place(*via),
                rx: fw(tidy(self.scale * rx / self.width)),
                ry: fh(tidy(self.scale * ry / self.height)),
            },
        }
    }
}

/// A member of a picture being made: its look, its paths and the boxes they cover, in shares of the box.
struct Layer {
    look: Look,
    paths: Vec<(bool, Vec<Seg>)>,
    covers: Vec<((f64, f64), (f64, f64))>,
}

/// Whether two boxes share an area.
fn meets(a: &((f64, f64), (f64, f64)), b: &((f64, f64), (f64, f64))) -> bool {
    let ((al, ab), (ar, at)) = *a;
    let ((bl, bb), (br, bt)) = *b;
    al < br - 1e-9 && bl < ar - 1e-9 && ab < bt - 1e-9 && bb < at - 1e-9
}

/// The layers of a picture: each path goes into the nearest earlier layer of its look that nothing painted in between covers, else into a new one.
#[derive(Default)]
struct Layers(Vec<Layer>);

impl Layers {
    fn add(&mut self, look: Look, fills: bool, segs: Vec<Seg>, cover: ((f64, f64), (f64, f64))) {
        for layer in self.0.iter_mut().rev() {
            if layer.look == look && layer.paths.len() < SECTIONS_PER_MEMBER {
                layer.paths.push((fills, segs));
                layer.covers.push(cover);
                return;
            }
            if layer.covers.iter().any(|c| meets(c, &cover)) {
                break;
            }
        }
        self.0.push(Layer { look, paths: vec![(fills, segs)], covers: vec![cover] });
    }
}

/// The places of a closed path, an arc cut into short straight runs: what the relief reads a body's edges from.
fn flattened(steps: &[Step]) -> Vec<At> {
    const PIECES: u8 = 6;
    let mut out: Vec<At> = Vec::new();
    let mut here: At = (0.0, 0.0);
    for step in steps {
        match step {
            Step::Move(p) | Step::Line(p) => {
                here = *p;
                out.push(here);
            }
            Step::Arc { to, via, rx, ry } => {
                let (sx, sy) = (rx.abs().max(1e-6), ry.abs().max(1e-6));
                // In the space where the ellipse is a circle, the centre and the angles of the three places.
                let scale = |(x, y): At| (x / sx, y / sy);
                let (a, b, c) = (scale(here), scale(*via), scale(*to));
                let twice = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
                if twice.abs() < 1e-9 {
                    out.push(*via);
                    out.push(*to);
                } else {
                    let square = |p: At| p.0 * p.0 + p.1 * p.1;
                    let ux = (square(a) * (b.1 - c.1) + square(b) * (c.1 - a.1) + square(c) * (a.1 - b.1)) / twice;
                    let uy = (square(a) * (c.0 - b.0) + square(b) * (a.0 - c.0) + square(c) * (b.0 - a.0)) / twice;
                    let radius = (a.0 - ux).same_hypot(a.1 - uy);
                    let angle = |p: At| (p.1 - uy).same_atan2(p.0 - ux);
                    let (from, through, end) = (angle(a), angle(b), angle(c));
                    let turn = std::f64::consts::TAU;
                    let forward = |x: f64| (x - from).rem_euclid(turn);
                    // The sweep that passes the middle place: anticlockwise when it comes before the end that way.
                    let sweep = if forward(through) <= forward(end) { forward(end) } else { forward(end) - turn };
                    for n in 1..=PIECES {
                        let t = from + sweep * f64::from(n) / f64::from(PIECES);
                        out.push(((ux + radius * t.same_cos()) * sx, (uy + radius * t.same_sin()) * sy));
                    }
                }
                here = *to;
            }
        }
    }
    if out.len() > 1 && out.first().zip(out.last()).is_some_and(|(a, b)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9) {
        out.pop();
    }
    out
}

/// The share of the box a path covers.
fn cover_of(segs: &[Seg], (width, height): (f64, f64)) -> ((f64, f64), (f64, f64)) {
    let mut found: Option<((f64, f64), (f64, f64))> = None;
    for seg in segs {
        let places: [Option<&(Co, Co)>; 2] = match seg {
            Seg::Half { to, via, .. } | Seg::Arc { to, via } => [Some(to), Some(via)],
            _ => [None, None],
        };
        let at = |(x, y): &(Co, Co)| (x.value(width, height) / width, y.value(width, height) / height);
        let mut see = |p: (f64, f64)| {
            let ((l, b), (r, t)) = found.unwrap_or((p, p));
            found = Some(((l.min(p.0), b.min(p.1)), (r.max(p.0), t.max(p.1))));
        };
        match seg {
            Seg::Move(x, y) | Seg::Line(x, y) => see(at(&(*x, *y))),
            _ => places.into_iter().flatten().for_each(|p| see(at(p))),
        }
    }
    found.unwrap_or(((0.0, 0.0), (1.0, 1.0)))
}

/// A flat picture's parts as layers, fitted into the whole box.
fn flat_layers(parts: &[Part], canvas: (f64, f64), size: (f64, f64)) -> Layers {
    let fit = Fit::new(canvas, size, (0.0, 0.0), (1.0, 1.0));
    let mut layers = Layers::default();
    for part in parts {
        let segs: Vec<Seg> = part.steps.iter().map(|s| fit.seg(s)).collect();
        let cover = cover_of(&segs, size);
        layers.add(part.look, part.fills(), segs, cover);
    }
    layers
}

/// A picture with the relief: the front fitted into the box less the depth, and behind each body its faces.
fn relief_layers(parts: &[Part], canvas: (f64, f64), size: (f64, f64)) -> Layers {
    let (width, height) = size;
    let depth = DEPTH * width.min(height);
    let (dx, dy) = (tidy(depth / width), tidy(depth / height));
    let fit = Fit::new(canvas, size, (0.0, 0.0), (1.0 - dx, 1.0 - dy));
    let mut layers = Layers::default();
    let mut bodies: Vec<(At, At)> = Vec::new();
    for part in parts {
        let segs: Vec<Seg> = part.steps.iter().map(|s| fit.seg(s)).collect();
        let covered = part.bounds().is_none_or(|((l, b), (r, t))| {
            bodies.iter().any(|((bl, bb), (br, bt))| l >= bl - 0.5 && b >= bb - 0.5 && r <= br + 0.5 && t <= bt + 0.5)
        });
        if part.fills() && part.look.line.is_some() && !covered {
            if let Some(bounds) = part.bounds() {
                bodies.push(bounds);
            }
            let front: Vec<(Co, Co)> = flattened(&part.steps).into_iter().map(|p| fit.place(p)).collect();
            let (ink, line) = (part.look.fill.map_or(Ink::Slate, |(ink, _)| ink), part.look.line);
            let mut strips = relief::faces(&front, (fw(dx), fh(dy)), (inches(width), inches(height)));
            // The faces that look up first, then those that look to the side: two layers where they can be.
            strips.sort_by_key(|s| u8::from(s.face == relief::Face::Side));
            for strip in strips {
                let tone = if strip.face == relief::Face::Top { Tone::Light } else { Tone::Dark };
                let run: Vec<Seg> =
                    strip.outline.iter().enumerate().map(|(n, (x, y))| if n == 0 { Seg::Move(*x, *y) } else { Seg::Line(*x, *y) }).collect();
                let cover = cover_of(&run, (inches(width), inches(height)));
                layers.add(Look { fill: Some((ink, tone)), line }, true, run, cover);
            }
        }
        let cover = cover_of(&segs, (inches(width), inches(height)));
        layers.add(part.look, part.fills(), segs, cover);
    }
    layers
}

/// The colour cell of an ink in a tone.
fn colour(ink: Ink, tone: Tone) -> Cell {
    let base = ink.formula();
    match tone {
        Tone::Plain => formula(base),
        // The paper's faces are the grey of its own shade both ways: a lighter paper would be no face at all.
        Tone::Light if ink == Ink::Paper => formula(&format!("SHADE({base},18)")),
        Tone::Light => formula(&format!("TINT({base},50)")),
        Tone::Dark => formula(&format!("SHADE({base},{})", if ink == Ink::Paper { 40 } else { 34 })),
    }
}

/// The `ID` of the member at `place` of a master.
fn member_id(place: usize) -> u32 {
    MASTER_SHAPE_ID.saturating_add(1).saturating_add(u32::try_from(place).unwrap_or(u32::MAX))
}

/// One member shape: the whole box of the group, one look and its paths.
fn member(place: usize, layer: &Layer, line_pt: f64, size: (f64, f64)) -> Shape {
    let id = member_id(place);
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    for (name, text) in [("PinX", "Sheet.5!Width*0.5"), ("PinY", "Sheet.5!Height*0.5"), ("Width", "Sheet.5!Width"), ("Height", "Sheet.5!Height")] {
        put(cells, name, length_of(&format!("GUARD({text})")));
    }
    put(cells, "LocPinX", length_of("Width*0.5"));
    put(cells, "LocPinY", length_of("Height*0.5"));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    match layer.look.fill {
        Some((ink, tone)) => {
            put(cells, "FillForegnd", colour(ink, tone));
            put(cells, "FillPattern", plain(1.0));
        }
        None => put(cells, "FillPattern", plain(0.0)),
    }
    match layer.look.line {
        Some((ink, points)) => {
            put(cells, "LineColor", formula(ink.formula()));
            put(cells, "LineWeight", length(points.unwrap_or(line_pt) / 72.0));
            put(cells, "LinePattern", plain(1.0));
        }
        None => put(cells, "LinePattern", plain(0.0)),
    }
    // A theme with rounded corners would round every picture's parts on their own.
    put(cells, "Rounding", length(0.0));
    let off = Flag::Off;
    let paths: Vec<(bool, &[Seg], &Flag, &Flag)> = layer.paths.iter().map(|(fills, segs)| (*fills, segs.as_slice(), &off, &off)).collect();
    for section in path_sections(&paths, (inches(size.0), inches(size.1)), Factor::Group) {
        sheet.insert_section(usize::MAX, Arc::new(section));
    }
    let name: Arc<str> = Arc::from(format!("Part {}", place.saturating_add(1)));
    Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// Draws the picture or box of `def` on a pen: what [`Kind`] says, at the master's own size.
fn drawn(def: &Def) -> Option<(Vec<Part>, (f64, f64))> {
    let mut p = Pen::new();
    let size = def.mm;
    match def.kind {
        Kind::Picture(art) | Kind::Relief(art) => pictures::draw(art, &mut p),
        Kind::Action(g) => glyphs::action_box(&mut p, size, 0.19, g),
        Kind::ClassicAction(g) => glyphs::classic_action_box(&mut p, size, g),
        Kind::Condition => glyphs::condition_box(&mut p, size, 0.162),
        Kind::ClassicCondition => glyphs::classic_condition_box(&mut p, size),
        Kind::Compound => glyphs::compound_box(&mut p, size, 0.162),
        Kind::Terminator(g) => glyphs::terminator(&mut p, size, g),
        Kind::SimpleStage => glyphs::simple_stage(&mut p, size),
        Kind::Parallel(start) => glyphs::parallel(&mut p, size, start),
        Kind::Start => glyphs::start(&mut p, size),
        Kind::Endpoint(enter) => glyphs::endpoint(&mut p, size, enter),
        Kind::Frame(_) | Kind::Connector => return None,
    }
    let canvas = p.size();
    Some((p.into_parts(), canvas))
}

/// The members of a flat picture drawn on a pen, fitted into a box of `size_mm` millimetres with lines of `line_pt` points: the one way a picture becomes members, for
/// another family that shows the same pictures (the Business Process stencils' Work Flow Diagram Shapes draw the departments of this family's Department stencil).
pub(in crate::stencil) fn picture_members(parts: &[Part], canvas: (f64, f64), size_mm: (f64, f64), line_pt: f64) -> Vec<Arc<Shape>> {
    flat_layers(parts, canvas, size_mm)
        .0
        .iter()
        .take(MAX_PICTURE_MEMBERS)
        .enumerate()
        .map(|(n, layer)| Arc::new(member(n, layer, line_pt, size_mm)))
        .collect()
}

/// The members of `def`'s master.
fn members(def: &Def) -> Vec<Arc<Shape>> {
    let size = def.mm;
    if let Kind::Frame(mark) = def.kind {
        return frame_members(def, mark);
    }
    let Some((parts, canvas)) = drawn(def) else { return Vec::new() };
    let layers = match def.kind {
        Kind::Relief(_) => relief_layers(&parts, canvas, size),
        _ => flat_layers(&parts, canvas, size),
    };
    let mut out: Vec<Arc<Shape>> =
        layers.0.iter().take(MAX_PICTURE_MEMBERS).enumerate().map(|(n, layer)| Arc::new(member(n, layer, def.line_pt, size))).collect();
    if let Kind::SimpleStage = def.kind {
        let place = out.len();
        out.push(Arc::new(moving_line(place, def.line_pt)));
    }
    out
}

/// How many layers a picture of `def` would have, with no cap: what the family's test holds to [`MAX_PICTURE_MEMBERS`].
#[cfg(test)]
pub(super) fn layer_count(def: &Def) -> usize {
    match drawn(def) {
        Some((parts, canvas)) if matches!(def.kind, Kind::Relief(_)) => relief_layers(&parts, canvas, def.mm).0.len(),
        Some((parts, canvas)) => flat_layers(&parts, canvas, def.mm).0.len(),
        None => 0,
    }
}

/// The inner dividing line of a simple stage, which the control `Move Line` moves: a member whose one path stands at the control's place.
fn moving_line(place: usize, line_pt: f64) -> Shape {
    let empty = Layer { look: Look { fill: None, line: Some((Ink::Line, None)) }, paths: Vec::new(), covers: Vec::new() };
    let mut shape = member(place, &empty, line_pt, (1.0, 1.0));
    let mut section = flagged_section(0, false);
    let x = "Sheet.5!Controls.MoveLine";
    section.append_row(row(1, Some("MoveTo"), vec![("X", length_of(x)), ("Y", plain(0.0).with_unit("IN"))]));
    section.append_row(row(2, Some("LineTo"), vec![("X", length_of(x)), ("Y", length_of("Height*0.83"))]));
    Arc::make_mut(&mut shape.sheet).insert_section(usize::MAX, Arc::new(section));
    shape
}

/// Whether a master of `kind` shows words: every one but the stage's hidden points, whose text is locked, and the line, which holds its own.
const fn has_words(kind: Kind) -> bool {
    !matches!(kind, Kind::Endpoint(_) | Kind::Connector)
}

/// The member that holds a master's words: the whole box of the group, painting nothing (its box is a path with no line and no fill, without which an `.odg` save writes a
/// placeholder rectangle for other programs), with the text format, the text block and the words the master shows on drop.
fn words_member(def: &Def, place: usize) -> Shape {
    let empty = Layer { look: Look { fill: None, line: None }, paths: Vec::new(), covers: Vec::new() };
    let mut shape = member(place, &empty, def.line_pt, def.mm);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.insert_section(usize::MAX, Arc::new(frame_section()));
    dress_text(def, sheet);
    let text = (!def.text.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(def.text))], ..Text::default() }));
    Shape { name: Some(Arc::from("Text")), name_u: Some(Arc::from("Text")), text, ..shape }
}

/// A closed run of the coordinates a frame is written in.
fn run(places: &[(Co, Co)]) -> Vec<Seg> {
    places.iter().chain(places.first()).enumerate().map(|(n, (x, y))| if n == 0 { Seg::Move(*x, *y) } else { Seg::Line(*x, *y) }).collect()
}

/// The members of a stage, a step or a loop: the frame, the heading strip of a fixed height at its top, and the mark of its kind in the heading. The lengths of the heading and of the mark are
/// fixed on paper, so a resize keeps them and a drop scale carries them.
fn frame_members(def: &Def, mark: Mark) -> Vec<Arc<Shape>> {
    let size = (inches(def.mm.0), inches(def.mm.1));
    let heading = inches(HEADING_MM);
    // A place from the left edge, and a place below the top edge.
    let x = |from_left: f64| fk(from_left);
    let y = |below_top: f64| fh(1.0).plus(fk(-below_top));
    let body = run(&[(fw(0.0), fh(0.0)), (fw(1.0), fh(0.0)), (fw(1.0), fh(1.0)), (fw(0.0), fh(1.0))]);
    let strip = run(&[(fw(0.0), y(heading)), (fw(1.0), y(heading)), (fw(1.0), fh(1.0)), (fw(0.0), fh(1.0))]);
    let rule = vec![Seg::Move(fw(0.0), y(heading)), Seg::Line(fw(1.0), y(heading))];
    let thin = mark == Mark::Thin;
    let outline = Some((Ink::Teal, None));
    let mut layers =
        vec![Layer { look: Look { fill: Some((Ink::Paper, Tone::Plain)), line: outline }, paths: vec![(true, body)], covers: Vec::new() }];
    if thin {
        layers.push(Layer { look: Look { fill: None, line: outline }, paths: vec![(false, rule)], covers: Vec::new() });
    } else {
        layers.push(Layer { look: Look { fill: Some((Ink::Sky, Tone::Plain)), line: outline }, paths: vec![(true, strip)], covers: Vec::new() });
    }
    // The mark: in a square of the heading's own height, its middle 6 mm from the left.
    let (mx, my, s) = (heading * 0.62, heading / 2.0, heading * 0.28);
    let ink = Look { fill: Some((Ink::Teal, Tone::Plain)), line: None };
    let stroke = Look { fill: None, line: Some((Ink::Teal, Some(1.5))) };
    let ring_arc = |points: [(f64, f64); 5]| {
        let at = |(px, py): (f64, f64)| (x(mx + px * s), y(my - py * s));
        let half = |to: (f64, f64), via: (f64, f64)| Seg::Half { to: at(to), via: at(via), rx: fk(s), ry: fk(s) };
        let start = at(points[0]);
        vec![Seg::Move(start.0, start.1), half(points[2], points[1]), half(points[4], points[3])]
    };
    match mark {
        Mark::Shield => {
            let at = |px: f64, py: f64| (x(mx + px * s), y(my - py * s));
            let places = [at(-0.8, 0.9), at(0.0, 1.15), at(0.8, 0.9), at(0.65, -0.3), at(0.0, -1.1), at(-0.65, -0.3)];
            layers.push(Layer { look: ink, paths: vec![(true, run(&places))], covers: Vec::new() });
        }
        Mark::Loop | Mark::LoopCount => {
            let h = std::f64::consts::FRAC_1_SQRT_2;
            // Three quarters of a ring, from the lower right round by the left to the upper right.
            let arc = ring_arc([(h, -h), (0.0, -1.0), (-1.0, 0.0), (-h, h), (h, h)]);
            layers.push(Layer { look: stroke, paths: vec![(false, arc)], covers: Vec::new() });
            let at = |px: f64, py: f64| (x(mx + px * s), y(my - py * s));
            let head = run(&[at(h - 0.55, h + 0.05), at(h + 0.3, h + 0.25), at(h + 0.1, h - 0.6)]);
            layers.push(Layer { look: ink, paths: vec![(true, head)], covers: Vec::new() });
            if mark == Mark::LoopCount {
                let n = [(1.5, -0.9), (1.5, 0.35), (1.5, 0.05), (1.9, 0.4), (2.3, 0.15), (2.3, -0.9)];
                let segs: Vec<Seg> = n
                    .iter()
                    .enumerate()
                    .map(|(i, (px, py))| {
                        let (a, b) = at(*px, *py);
                        if i == 0 { Seg::Move(a, b) } else { Seg::Line(a, b) }
                    })
                    .collect();
                layers.push(Layer { look: stroke, paths: vec![(false, segs)], covers: Vec::new() });
            }
        }
        Mark::None | Mark::Thin => {}
    }
    layers
        .iter()
        .take(MAX_PICTURE_MEMBERS)
        .enumerate()
        .map(|(n, layer)| Arc::new(member(n, layer, def.line_pt, (size.0 * MM_PER_INCH, size.1 * MM_PER_INCH))))
        .collect()
}

/// The section of the group's own box: no line and no fill.
fn frame_section() -> Section {
    let mut section = flagged_section(0, false);
    put(&mut section.cells, "NoLine", plain(1.0));
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    for (n, (fx, fy)) in corners.iter().enumerate() {
        let side = |of: &str, share: f64| if share == 0.0 { plain(0.0).with_unit("IN") } else { length_of(of) };
        let kind = if n == 0 { "MoveTo" } else { "LineTo" };
        let ix = u32::try_from(n).unwrap_or(0).saturating_add(1);
        section.append_row(row(ix, Some(kind), vec![("X", side("Width", *fx)), ("Y", side("Height", *fy))]));
    }
    section
}

/// Where the text stands: the block's centre and size, each a formula, and the place of the block's own pin in it as a share.
struct Block {
    pin: (&'static str, &'static str),
    size: (&'static str, &'static str),
    local: (&'static str, &'static str),
}

/// The size of a block that is as wide and as tall as its words. The least size is 0 times the group's drop factor: a drop beyond the range of eight writes the factor, which has these measured
/// again on the drawing's own scale.
const FITTED: (&str, &str) = (
    "MAX(0*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1),TEXTWIDTH(TheText))",
    "MAX(0*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1),TEXTHEIGHT(TheText,TxtWidth))",
);

const BELOW_PICTURE: Block = Block {
    pin: ("SETATREF(Sheet.5!Controls.TextPosition)", "SETATREF(Sheet.5!Controls.TextPosition.Y)"),
    size: FITTED,
    local: ("TxtWidth*0.5", "TxtHeight*0.5"),
};
const BELOW_MARK: Block = Block { pin: ("Width*0.5", "0"), size: FITTED, local: ("TxtWidth*0.5", "TxtHeight") };
const BELOW_TERMINATOR: Block = Block { pin: ("Width*0.5", "0"), size: ("Width*1.5", "Height*0.564"), local: ("TxtWidth*0.5", "TxtHeight") };
const ACTION_TEXT: Block = Block { pin: ("Width", "Height*0.5"), size: ("Width*0.622", "Height"), local: ("TxtWidth", "TxtHeight*0.5") };
const CONDITION_TEXT: Block = Block { pin: ("Width*0.838", "Height*0.5"), size: ("Width*0.515", "Height"), local: ("TxtWidth", "TxtHeight*0.5") };
const CLASSIC_ACTION_TEXT: Block =
    Block { pin: ("Width*0.63", "Height*0.5"), size: ("Width*0.7", "Height"), local: ("TxtWidth*0.5", "TxtHeight*0.5") };
const CLASSIC_CONDITION_TEXT: Block =
    Block { pin: ("Width*0.5", "Height*0.5"), size: ("Width*0.833", "Height*0.75"), local: ("TxtWidth*0.5", "TxtHeight*0.5") };
const SIMPLE_STAGE_TEXT: Block = Block { pin: ("Width*0.5", "Height*0.5"), size: ("Width*0.76", "Height"), local: ("TxtWidth*0.5", "TxtHeight*0.5") };

/// The font size, the margin in points and the block of a master's text.
fn text_of(kind: Kind) -> (f64, f64, Option<&'static Block>) {
    match kind {
        Kind::Picture(_) => (10.0, 4.0, Some(&BELOW_PICTURE)),
        Kind::Relief(_) => (12.0, 4.0, Some(&BELOW_PICTURE)),
        Kind::Action(_) => (10.0, 2.0, Some(&ACTION_TEXT)),
        Kind::ClassicAction(_) => (10.0, 2.0, Some(&CLASSIC_ACTION_TEXT)),
        Kind::Condition | Kind::Compound => (10.0, 2.0, Some(&CONDITION_TEXT)),
        Kind::ClassicCondition => (10.0, 2.0, Some(&CLASSIC_CONDITION_TEXT)),
        Kind::Terminator(_) => (10.0, 2.0, Some(&BELOW_TERMINATOR)),
        Kind::SimpleStage => (8.0, 2.0, Some(&SIMPLE_STAGE_TEXT)),
        Kind::Parallel(_) | Kind::Start => (12.0, 2.0, Some(&BELOW_MARK)),
        Kind::Endpoint(_) | Kind::Frame(_) => (10.0, 2.0, None),
        Kind::Connector => (8.0, 4.0, None),
    }
}

/// The character format, the alignment, the margins and the block of the text.
fn dress_text(def: &Def, sheet: &mut Sheet) {
    let (size_pt, margin_pt, block) = text_of(def.kind);
    let mut characters = Section::new("Character", None);
    characters.append_row(row(0, None, vec![("Size", length(size_pt / 72.0))]));
    sheet.insert_section(usize::MAX, Arc::new(characters));
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(row(0, None, vec![("HorzAlign", plain(1.0))]));
    sheet.insert_section(usize::MAX, Arc::new(paragraph));
    let cells = &mut sheet.cells;
    put(cells, "VerticalAlign", plain(1.0));
    for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(cells, name, length(margin_pt / 72.0));
    }
    if let Some(block) = block {
        for (name, text) in [
            ("TxtPinX", block.pin.0),
            ("TxtPinY", block.pin.1),
            ("TxtWidth", block.size.0),
            ("TxtHeight", block.size.1),
            ("TxtLocPinX", block.local.0),
            ("TxtLocPinY", block.local.1),
        ] {
            put(cells, name, if text == "0" { plain(0.0).with_unit("IN") } else { length_of(text) });
        }
    }
    if let Kind::Frame(_) = def.kind {
        let heading = number_text(inches(HEADING_MM));
        let factor = "IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)";
        put(cells, "TxtPinX", length_of("Width*0.5"));
        put(cells, "TxtPinY", length_of(&format!("Height-{}*{factor}", number_text(inches(HEADING_MM) / 2.0))));
        put(cells, "TxtWidth", length_of("Width"));
        put(cells, "TxtHeight", length_of(&format!("{heading}*{factor}")));
        put(cells, "TxtLocPinX", length_of("TxtWidth*0.5"));
        put(cells, "TxtLocPinY", length_of("TxtHeight*0.5"));
    }
    // A pictogram's name stays level on the page however the shape is turned.
    if matches!(def.kind, Kind::Picture(_) | Kind::Relief(_)) {
        put(cells, "TxtAngle", formula("-Sheet.5!Angle").with_unit("RAD"));
    }
}

/// The `Controls` section: the text's handle of a pictogram, which stands half the height of the words (the member `words`) under the box, and the moving line of a simple stage.
fn controls(def: &Def, words: u32) -> Option<Section> {
    // The element is `Control`; a formula spells it `Controls`.
    let mut section = Section::new("Control", None);
    let control = |name: &str, x: Cell, y: Cell, behaviour: (f64, f64), glue: f64, tip: &str| {
        named_row(
            name,
            vec![
                ("X", x),
                ("Y", y),
                ("XDyn", length_of(&format!("Controls.{name}"))),
                ("YDyn", length_of(&format!("Controls.{name}.Y"))),
                ("XCon", plain(behaviour.0)),
                ("YCon", plain(behaviour.1)),
                ("CanGlue", plain(glue)),
                ("Prompt", string(tip)),
            ],
        )
    };
    match def.kind {
        Kind::Picture(_) | Kind::Relief(_) => {
            // Behaviour codes 5 (a share of the width, hidden) and 2 (a distance from the bottom edge), as the spec's field M8 gives them.
            let under = length_of(&format!("-Sheet.{words}!TxtHeight*0.5"));
            section.append_row(control("TextPosition", length_of("Width*0.5"), under, (5.0, 2.0), 0.0, "Reposition Text"));
        }
        Kind::SimpleStage => {
            // A fixed length from the left, times the drop factor, so that a drop beyond the range of eight keeps it on paper.
            let at = inches(def.mm.0 * 0.12);
            section.append_row(control(
                "MoveLine",
                length_of(&format!("{}*IF(DropOnPageScale>0,DropOnPageScale,1)", number_text(at))),
                plain(0.0).with_unit("IN"),
                (2.0, 1.0),
                1.0,
                "Move Line",
            ));
        }
        _ => return None,
    }
    Some(section)
}

/// One menu row of the `Actions` section.
fn action_row(item: &MenuRow) -> Arc<Row> {
    let text = if item.at_bottom { format!("%{}", item.menu) } else { item.menu.to_owned() };
    let mut cells = vec![("Menu", string(&text))];
    if item.begins_group {
        cells.push(("BeginGroup", plain(1.0).with_unit("BOOL")));
    }
    if item.tagged {
        cells.push(("TagName", string(TAG)));
        cells.push(("Invisible", plain(1.0).with_unit("BOOL")));
    }
    if !item.tagged && item.menu == "Properties" {
        cells.push(("Action", Cell::with_formula("DOCMD(1312)", Some(Value::from_text("0")))));
    } else {
        cells.push(("Disabled", plain(1.0).with_unit("BOOL")));
    }
    named_row(item.row, cells)
}

/// The `User` rows the master's behaviour reads: the sizes of a container's heading and the categories that keep a point out of a container.
fn user_rows(def: &Def) -> Vec<Arc<Row>> {
    let text = |name: &str, value: &str| named_row(name, vec![("Value", string(value))]);
    let mut rows = Vec::new();
    match def.kind {
        Kind::Frame(_) => {
            for name in ["HdrHeight", "StartStopHeight"] {
                rows.push(named_row(name, vec![("Value", length_of(&format!("{} mm", number_text(HEADING_MM))))]));
            }
        }
        Kind::Endpoint(_) | Kind::Start => rows.push(text("msvShapeCategories", "DoNotContain")),
        _ => {}
    }
    rows
}

/// Adds `rows` to the section `name` of the sheet, replacing a row of the same name, and makes the section when there is none.
fn merge_rows(sheet: &mut Sheet, name: &str, rows: Vec<Arc<Row>>) {
    if rows.is_empty() {
        return;
    }
    let at = match sheet.sections.iter().position(|s| s.name.as_str() == name && s.ix.is_none()) {
        Some(at) => at,
        None => sheet.insert_section(usize::MAX, Arc::new(Section::new(name, None))),
    };
    let Some(section) = sheet.sections.get_mut(at).map(Arc::make_mut) else { return };
    for row in rows {
        match section.rows.iter().position(|r| r.name == row.name) {
            Some(found) => {
                if let Some(kept) = section.rows.get_mut(found) {
                    *kept = row;
                }
            }
            None => section.append_row(row),
        }
    }
}

/// What a master of this family holds besides its generic figure, written on the shape the generic build made (`units` are the page's; every master of these stencils has one observed size).
pub(super) fn finish(def: &Def, _units: Units, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put(&mut sheet.cells, "LineWeight", length(def.line_pt / 72.0));
    if def.obj != 0 {
        put(&mut sheet.cells, "ObjType", plain(f64::from(def.obj)));
    }
    if def.glue != 0 {
        put(&mut sheet.cells, "GlueType", plain(f64::from(def.glue)));
    }
    for lock in def.locks {
        put(&mut sheet.cells, lock, plain(1.0));
    }
    merge_rows(sheet, "Actions", def.menu.iter().map(action_row).collect());
    merge_rows(sheet, "User", user_rows(def));
    // The names of the connection points, where the spec names them.
    if !def.point_names.is_empty()
        && let Some(section) = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Connection").map(Arc::make_mut)
    {
        for (row, name) in section.rows.iter_mut().zip(def.point_names) {
            let row = Arc::make_mut(row);
            row.name = Some(Arc::from(*name));
            row.ix = None;
        }
    }
    if def.is_line() {
        dress_text(def, sheet);
        return;
    }
    let mut parts = members(def);
    if has_words(def.kind) {
        // The words stand on the member on top, where typing on the group goes.
        put(&mut sheet.cells, "IsTextEditTarget", plain(0.0));
        if let Some(section) = controls(def, member_id(parts.len())) {
            sheet.insert_section(usize::MAX, Arc::new(section));
        }
        parts.push(Arc::new(words_member(def, parts.len())));
    } else {
        dress_text(def, sheet);
    }
    sheet.insert_section(0, Arc::new(frame_section()));
    // The members are the shape's whole list, made new with it.
    *shape = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(parts), text: None, ..shape.clone() };
}
