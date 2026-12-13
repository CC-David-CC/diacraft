//! The pen the workflow pictograms and glyphs are drawn with, in the units of a picture's own canvas, and DiaCraft's palette for them.
//!
//! **Our own construction** ((a) and (b)). Every picture is built from the written look of its master's spec (field M18) with the shapes below: plain polygons,
//! rounded rectangles, circles, half-domes and strokes. Nothing is traced or measured from another application's picture.
//!
//! **Colours follow the theme** (field M13: the reference shapes follow a theme): each ink is `THEMEVAL` of a theme colour with DiaCraft's own default, so a theme recolours a pictogram and no
//! theme leaves our palette. The two exceptions are the green and the red of the hidden Enter and Exit points, whose fill the spec says no theme changes.
//!
//! A picture is drawn on a **canvas** of any size and fitted into its master's box with one scale in both directions, centred, so that a circle is a circle at the size the master is dropped at.
//! What the pen records is a list of [`Part`]s, each one `Geometry` section: a filled closed path, or one or more strokes. The builder ([`super::build`]) makes the members from them.

use crate::stencil::maths::SameMaths;

/// A point of a canvas, `x` to the right and `y` up.
pub(in crate::stencil) type At = (f64, f64);

/// A colour of the palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Ink {
    Teal,
    Rust,
    Gold,
    Leaf,
    Sky,
    Plum,
    Paper,
    Slate,
    Line,
    /// The green of the Enter point: a literal colour, which no theme changes.
    Go,
    /// The red of the Exit point: a literal colour.
    Stop,
}

impl Ink {
    /// The formula of the ink: a theme colour with our default, or the literal colour.
    pub(in crate::stencil) const fn formula(self) -> &'static str {
        match self {
            Ink::Teal => "THEMEVAL(\"AccentColor\",RGB(36,117,134))",
            Ink::Rust => "THEMEVAL(\"AccentColor2\",RGB(184,98,66))",
            Ink::Gold => "THEMEVAL(\"AccentColor3\",RGB(219,166,62))",
            Ink::Leaf => "THEMEVAL(\"AccentColor4\",RGB(90,138,80))",
            Ink::Sky => "THEMEVAL(\"AccentColor5\",RGB(148,190,214))",
            Ink::Plum => "THEMEVAL(\"AccentColor6\",RGB(122,92,140))",
            Ink::Paper => "THEMEVAL(\"Light\",RGB(252,251,248))",
            Ink::Slate => "THEMEVAL(\"AccentColor\",RGB(86,104,120))",
            Ink::Line => "THEMEVAL(\"Dark\",RGB(34,44,54))",
            Ink::Go => "RGB(74,150,86)",
            Ink::Stop => "RGB(196,72,58)",
        }
    }
}

/// How an ink is lightened or darkened: the faces of the relief take the same ink a step lighter or darker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Tone {
    Plain,
    /// The faces of the relief that look up.
    Light,
    /// The faces of the relief that look to the side.
    Dark,
}

/// The line a part draws: its ink and its weight in points, `None` for the master's own weight.
pub(in crate::stencil) type Stroke = (Ink, Option<f64>);

/// What a part paints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::stencil) struct Look {
    pub fill: Option<(Ink, Tone)>,
    pub line: Option<Stroke>,
}

/// One step of a path.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) enum Step {
    Move(At),
    Line(At),
    /// A circular or elliptical arc to `to` through `via`, with semi-axes `rx` and `ry` along the canvas.
    Arc {
        to: At,
        via: At,
        rx: f64,
        ry: f64,
    },
}

/// One `Geometry` section: a closed filled path, or strokes.
#[derive(Clone, Debug)]
pub(in crate::stencil) struct Part {
    pub look: Look,
    pub steps: Vec<Step>,
}

impl Part {
    /// Whether the part fills (a stroke does not).
    pub(in crate::stencil) fn fills(&self) -> bool {
        self.look.fill.is_some()
    }

    /// The least and the greatest places of the part's steps: `((left, bottom), (right, top))`, an arc counted by its ends and the place it passes.
    pub(in crate::stencil) fn bounds(&self) -> Option<(At, At)> {
        let mut found: Option<(At, At)> = None;
        let mut see = |(x, y): At| {
            let ((l, b), (r, t)) = found.unwrap_or(((x, y), (x, y)));
            found = Some(((l.min(x), b.min(y)), (r.max(x), t.max(y))));
        };
        for step in &self.steps {
            match step {
                Step::Move(p) | Step::Line(p) => see(*p),
                Step::Arc { to, via, .. } => {
                    see(*to);
                    see(*via);
                }
            }
        }
        found
    }
}

/// The pen: a canvas and what has been drawn on it, in painting order.
pub(in crate::stencil) struct Pen {
    width: f64,
    height: f64,
    parts: Vec<Part>,
}

impl Default for Pen {
    fn default() -> Pen {
        Pen { width: 100.0, height: 100.0, parts: Vec::new() }
    }
}

impl Pen {
    /// A pen on a canvas of 100 by 100.
    pub(in crate::stencil) fn new() -> Pen {
        Pen::default()
    }

    /// Sets the canvas: a picture that is wider or taller than a square says so.
    pub(in crate::stencil) fn canvas(&mut self, width: f64, height: f64) {
        self.width = width.max(1.0);
        self.height = height.max(1.0);
    }

    /// The canvas.
    pub(in crate::stencil) fn size(&self) -> (f64, f64) {
        (self.width, self.height)
    }

    /// What was drawn, in painting order.
    pub(in crate::stencil) fn into_parts(self) -> Vec<Part> {
        self.parts
    }

    /// A part as it is.
    pub(in crate::stencil) fn part(&mut self, look: Look, steps: Vec<Step>) {
        self.parts.push(Part { look, steps });
    }

    /// The look of a filled shape: the ink, with the outline in the line ink.
    fn filled(ink: Ink) -> Look {
        Look { fill: Some((ink, Tone::Plain)), line: Some((Ink::Line, None)) }
    }

    /// A closed polygon.
    pub(in crate::stencil) fn poly(&mut self, ink: Ink, points: &[At]) {
        self.part(Pen::filled(ink), closed(points));
    }

    /// A closed polygon with no outline.
    pub(in crate::stencil) fn flat(&mut self, ink: Ink, points: &[At]) {
        self.part(Look { fill: Some((ink, Tone::Plain)), line: None }, closed(points));
    }

    /// A rectangle with its lower left corner at (`x`, `y`).
    pub(in crate::stencil) fn rect(&mut self, ink: Ink, x: f64, y: f64, w: f64, h: f64) {
        self.poly(ink, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]);
    }

    /// A rectangle with no outline.
    pub(in crate::stencil) fn bar(&mut self, ink: Ink, x: f64, y: f64, w: f64, h: f64) {
        self.flat(ink, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]);
    }

    /// A rectangle with corners of radius `r`.
    pub(in crate::stencil) fn round(&mut self, ink: Ink, x: f64, y: f64, w: f64, h: f64, r: f64) {
        let look = Pen::filled(ink);
        self.part(look, round_path(x, y, w, h, r));
    }

    /// An ellipse of the semi-axes `rx` and `ry` round (`cx`, `cy`).
    pub(in crate::stencil) fn ellipse(&mut self, ink: Ink, (cx, cy): At, rx: f64, ry: f64) {
        self.part(Pen::filled(ink), ellipse_path((cx, cy), rx, ry));
    }

    /// A circle.
    pub(in crate::stencil) fn circle(&mut self, ink: Ink, centre: At, r: f64) {
        self.ellipse(ink, centre, r, r);
    }

    /// A circle with no outline.
    pub(in crate::stencil) fn dot(&mut self, ink: Ink, centre: At, r: f64) {
        self.part(Look { fill: Some((ink, Tone::Plain)), line: None }, ellipse_path(centre, r, r));
    }

    /// A shape with a flat foot, straight sides up to `shoulder` and a half ellipse over them up to the top: a torso, a bell, an arched door.
    pub(in crate::stencil) fn dome(&mut self, ink: Ink, x: f64, y: f64, w: f64, h: f64, shoulder: f64) {
        let (right, spring, top) = (x + w, y + shoulder, y + h);
        let steps = vec![
            Step::Move((x, y)),
            Step::Line((x, spring)),
            Step::Arc { to: (right, spring), via: (x + w / 2.0, top), rx: w / 2.0, ry: top - spring },
            Step::Line((right, y)),
            Step::Line((x, y)),
        ];
        self.part(Pen::filled(ink), steps);
    }

    /// The side of a cylinder: a flat top, straight sides and a half ellipse of the semi-axis `ry` below the foot at `y`.
    pub(in crate::stencil) fn drum(&mut self, ink: Ink, x: f64, y: f64, w: f64, h: f64, ry: f64) {
        let (right, top) = (x + w, y + h);
        let steps = vec![
            Step::Move((x, top)),
            Step::Line((x, y)),
            Step::Arc { to: (right, y), via: (x + w / 2.0, y - ry), rx: w / 2.0, ry },
            Step::Line((right, top)),
            Step::Line((x, top)),
        ];
        self.part(Pen::filled(ink), steps);
    }

    /// Strokes along a polyline in `ink`, `pt` points wide (`None` for the master's weight).
    pub(in crate::stencil) fn stroke(&mut self, ink: Ink, pt: Option<f64>, points: &[At]) {
        self.strokes(ink, pt, &[points]);
    }

    /// A polyline in the line ink at the master's weight.
    pub(in crate::stencil) fn line(&mut self, points: &[At]) {
        self.stroke(Ink::Line, None, points);
    }

    /// Several polylines that share one look, in one section.
    pub(in crate::stencil) fn strokes(&mut self, ink: Ink, pt: Option<f64>, runs: &[&[At]]) {
        let mut steps = Vec::new();
        for run in runs {
            let mut points = run.iter();
            if let Some(first) = points.next() {
                steps.push(Step::Move(*first));
                steps.extend(points.map(|p| Step::Line(*p)));
            }
        }
        if !steps.is_empty() {
            self.part(Look { fill: None, line: Some((ink, pt)) }, steps);
        }
    }

    /// A stroked circular arc from `from` through `via` to `to`.
    pub(in crate::stencil) fn curve(&mut self, ink: Ink, pt: Option<f64>, from: At, via: At, to: At) {
        let r = radius_through(from, via, to);
        self.part(Look { fill: None, line: Some((ink, pt)) }, vec![Step::Move(from), Step::Arc { to, via, rx: r, ry: r }]);
    }

    /// A stroked circle (or ellipse) that paints no fill.
    pub(in crate::stencil) fn ring(&mut self, ink: Ink, pt: Option<f64>, centre: At, rx: f64, ry: f64) {
        self.part(Look { fill: None, line: Some((ink, pt)) }, ellipse_path(centre, rx, ry));
    }
}

/// The path of a polygon: it comes back to its first point.
pub(in crate::stencil) fn closed(points: &[At]) -> Vec<Step> {
    let mut steps = Vec::with_capacity(points.len().saturating_add(1));
    for (n, p) in points.iter().chain(points.first()).enumerate() {
        steps.push(if n == 0 { Step::Move(*p) } else { Step::Line(*p) });
    }
    steps
}

/// The path of an ellipse: two half ellipses, from the left round by the top and back by the bottom.
pub(in crate::stencil) fn ellipse_path((cx, cy): At, rx: f64, ry: f64) -> Vec<Step> {
    vec![
        Step::Move((cx - rx, cy)),
        Step::Arc { to: (cx + rx, cy), via: (cx, cy + ry), rx, ry },
        Step::Arc { to: (cx - rx, cy), via: (cx, cy - ry), rx, ry },
    ]
}

/// The path of a rectangle with rounded corners of radius `r`, no more than half a side.
pub(in crate::stencil) fn round_path(x: f64, y: f64, w: f64, h: f64, r: f64) -> Vec<Step> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    // The place of the corner arc at 45 degrees, from the corner's centre.
    let s = r * std::f64::consts::FRAC_1_SQRT_2;
    let (right, top) = (x + w, y + h);
    let corner = |to: At, via: At| Step::Arc { to, via, rx: r, ry: r };
    vec![
        Step::Move((x + r, y)),
        Step::Line((right - r, y)),
        corner((right, y + r), (right - r + s, y + r - s)),
        Step::Line((right, top - r)),
        corner((right - r, top), (right - r + s, top - r + s)),
        Step::Line((x + r, top)),
        corner((x, top - r), (x + r - s, top - r + s)),
        Step::Line((x, y + r)),
        corner((x + r, y), (x + r - s, y + r - s)),
    ]
}

/// The radius of the circle through three places; the half distance of the ends when they stand in a line.
fn radius_through((ax, ay): At, (bx, by): At, (cx, cy): At) -> f64 {
    let twice = 2.0 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
    if twice.abs() < 1e-9 {
        return ((cx - ax).same_hypot(cy - ay)) / 2.0;
    }
    let (a, b, c) = (ax * ax + ay * ay, bx * bx + by * by, cx * cx + cy * cy);
    let ux = (a * (by - cy) + b * (cy - ay) + c * (ay - by)) / twice;
    let uy = (a * (cx - bx) + b * (ax - cx) + c * (bx - ax)) / twice;
    (ax - ux).same_hypot(ay - uy)
}
