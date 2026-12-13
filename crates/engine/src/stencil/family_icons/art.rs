//! **What each icon master draws** (M18): a published Tabler definition, two of them set together, or DiaCraft's own drawing, all made into one
//! [`Glyph`]: runs of lines and Bezier curves in shares of a square (x right, y up) and the width of their stroke, in the same shares.
//!
//! * Our rule, S-R7: a mapped master draws its Tabler icon's own runs, unchanged; it refers to the one published definition of the
//!   icon's file (`stencil::icon_data`), which other masters that show the icon refer to as well.
//! * Our rule, S-R7: "where two names join with 'with', DiaCraft sets the two icons together in one master": a pair draws its first icon
//!   at a share of the square and its second, smaller, at a place of its own ([`Pair`]); both keep the one stroke of the set.
//! * Our rule: DiaCraft's own drawing is made on a 24 by 24 grid, y down as a person draws it, with the set's stroke
//!   of 2 units, round ends and joins, and turned into the same shares ([`Pen`]).

use crate::iconset::{IconDef, IconPath, IconSeg};
use crate::stencil::maths::SameMaths;

/// The side of the grid DiaCraft's own drawings are made on, and the width of their stroke on it: the Tabler set's.
pub(in crate::stencil) const GRID: f64 = 24.0;
pub(in crate::stencil) const STROKE: f64 = 2.0;
/// The most runs and segments one drawing makes: a drawing past them is cut (a drawing is code of ours, so this is a guard, not a limit it meets).
const MAX_RUNS: usize = 64;
const MAX_SEGS: usize = 1_000;

/// One run of a glyph: where the pen starts and what it draws from there, in shares of the square.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::stencil) struct Run {
    pub start: (f64, f64),
    pub segs: Vec<IconSeg>,
}

/// A picture in shares of a square, with the width of its one stroke in the same shares.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::stencil) struct Glyph {
    pub runs: Vec<Run>,
    pub stroke: f64,
}

/// Two Tabler icons set together in one master: each at a scale of the square and with the place of its lower left corner.
#[derive(Debug)]
pub(in crate::stencil) struct Pair {
    pub first: &'static IconDef,
    pub first_at: Place,
    pub second: &'static IconDef,
    pub second_at: Place,
}

/// Where an icon of a pair goes: its scale and its lower left corner, in shares of the square.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Place {
    pub scale: f64,
    pub x: f64,
    pub y: f64,
}

/// The art of a master.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) enum Art {
    /// A published Tabler icon.
    Tabler(&'static IconDef),
    /// Two published icons set together.
    Pair(&'static Pair),
    /// DiaCraft's own drawing.
    Own(fn(&mut Pen)),
}

impl Art {
    /// The picture the master draws.
    pub(in crate::stencil) fn glyph(&self) -> Glyph {
        match *self {
            Art::Tabler(def) => Glyph { runs: runs_of(def, Place { scale: 1.0, x: 0.0, y: 0.0 }), stroke: def.stroke / def.width },
            Art::Pair(pair) => {
                let mut runs = runs_of(pair.first, pair.first_at);
                runs.extend(runs_of(pair.second, pair.second_at));
                Glyph { runs, stroke: pair.first.stroke / pair.first.width }
            }
            Art::Own(draw) => {
                let mut pen = Pen::default();
                draw(&mut pen);
                Glyph { runs: pen.runs, stroke: STROKE / GRID }
            }
        }
    }

    /// The published definitions the master refers to, none for its own drawing.
    #[cfg(test)]
    pub(in crate::stencil) fn definitions(&self) -> Vec<&'static IconDef> {
        match *self {
            Art::Tabler(def) => vec![def],
            Art::Pair(pair) => vec![pair.first, pair.second],
            Art::Own(_) => Vec::new(),
        }
    }
}

/// The runs of a published icon, placed (a definition's box is its own square: every Tabler outline is drawn on a square view box).
fn runs_of(def: &IconDef, at: Place) -> Vec<Run> {
    let place = |(x, y): (f64, f64)| (at.x + x * at.scale, at.y + y * at.scale);
    def.paths.iter().map(|path: &IconPath| Run { start: place(path.start), segs: path.segs.iter().map(|seg| moved(*seg, place)).collect() }).collect()
}

/// A segment with each of its points moved by `f`.
pub(in crate::stencil) fn moved(seg: IconSeg, f: impl Fn((f64, f64)) -> (f64, f64)) -> IconSeg {
    match seg {
        IconSeg::Line(x, y) => {
            let (x, y) = f((x, y));
            IconSeg::Line(x, y)
        }
        IconSeg::Quad(a, b, x, y) => {
            let ((a, b), (x, y)) = (f((a, b)), f((x, y)));
            IconSeg::Quad(a, b, x, y)
        }
        IconSeg::Cubic(a, b, c, d, x, y) => {
            let ((a, b), (c, d), (x, y)) = (f((a, b)), f((c, d)), f((x, y)));
            IconSeg::Cubic(a, b, c, d, x, y)
        }
    }
}

/// A bug with the search lens over its lower right: the Bug under magnifying glass (`icons-bugs.bug-under-magnifying-glass`). The lens is set over the
/// bug rather than the bug drawn small inside it, which the set's one stroke would fill.
pub(in crate::stencil) static BUG_UNDER_LENS: Pair = Pair {
    first: &crate::stencil::icon_data::tabler::BUG,
    first_at: Place { scale: 0.72, x: 0.0, y: 0.28 },
    second: &crate::stencil::icon_data::tabler::SEARCH,
    second_at: Place { scale: 0.62, x: 0.38, y: 0.0 },
};

/// The two turning arrows with people at their lower right: the Cycle with people (`icons-process.cycle-with-people`).
pub(in crate::stencil) static CYCLE_WITH_PEOPLE: Pair = Pair {
    first: &crate::stencil::icon_data::tabler::REFRESH,
    first_at: Place { scale: 0.75, x: 0.0, y: 0.25 },
    second: &crate::stencil::icon_data::tabler::USERS,
    second_at: Place { scale: 0.6, x: 0.4, y: 0.0 },
};

/// The light bulb with a gear at its lower right: the Lightbulb and gear (`icons-process.lightbulb-and-gear`).
pub(in crate::stencil) static BULB_AND_GEAR: Pair = Pair {
    first: &crate::stencil::icon_data::tabler::BULB,
    first_at: Place { scale: 0.8, x: 0.0, y: 0.2 },
    second: &crate::stencil::icon_data::tabler::SETTINGS,
    second_at: Place { scale: 0.5, x: 0.5, y: 0.0 },
};

/// The light bulb with a pencil at its lower right: the Lightbulb and pencil (`icons-process.lightbulb-and-pencil`).
pub(in crate::stencil) static BULB_AND_PENCIL: Pair = Pair {
    first: &crate::stencil::icon_data::tabler::BULB,
    first_at: Place { scale: 0.8, x: 0.0, y: 0.2 },
    second: &crate::stencil::icon_data::tabler::PENCIL,
    second_at: Place { scale: 0.5, x: 0.5, y: 0.0 },
};

/// The pen DiaCraft's own drawings are made with: points on the 24 by 24 grid, x right and **y down**, as a person draws; each run
/// is turned into shares of the square, y up, as it is drawn. A run is open until [`Pen::close`] takes the pen back to its start.
#[derive(Default)]
pub(in crate::stencil) struct Pen {
    runs: Vec<Run>,
    at: (f64, f64),
    start: (f64, f64),
    open: bool,
    segs: usize,
}

/// A point of the grid as a share of the square, y up.
fn share((x, y): (f64, f64)) -> (f64, f64) {
    (x / GRID, 1.0 - y / GRID)
}

/// The control length of a cubic quarter of a circle of radius 1.
const KAPPA: f64 = 0.552_284_749_830_793_4;

impl Pen {
    /// Lifts the pen and puts it down at (x, y).
    pub(in crate::stencil) fn m(&mut self, x: f64, y: f64) -> &mut Pen {
        self.open = false;
        self.at = (x, y);
        self.start = (x, y);
        self
    }

    fn seg(&mut self, seg: IconSeg, end: (f64, f64)) -> &mut Pen {
        if self.segs >= MAX_SEGS {
            return self;
        }
        if !self.open {
            if self.runs.len() >= MAX_RUNS {
                return self;
            }
            self.runs.push(Run { start: share(self.at), segs: Vec::new() });
            self.open = true;
        }
        if let Some(run) = self.runs.last_mut() {
            run.segs.push(seg);
            self.segs += 1;
        }
        self.at = end;
        self
    }

    /// A line to (x, y).
    pub(in crate::stencil) fn l(&mut self, x: f64, y: f64) -> &mut Pen {
        let (sx, sy) = share((x, y));
        self.seg(IconSeg::Line(sx, sy), (x, y))
    }

    /// Lines through each point in turn.
    pub(in crate::stencil) fn lines(&mut self, points: &[(f64, f64)]) -> &mut Pen {
        for &(x, y) in points {
            self.l(x, y);
        }
        self
    }

    /// A cubic curve with the controls (a, b) and (c, d) to (x, y).
    pub(in crate::stencil) fn c(&mut self, a: f64, b: f64, c: f64, d: f64, x: f64, y: f64) -> &mut Pen {
        let ((sa, sb), (sc, sd), (sx, sy)) = (share((a, b)), share((c, d)), share((x, y)));
        self.seg(IconSeg::Cubic(sa, sb, sc, sd, sx, sy), (x, y))
    }

    /// A quadratic curve with the control (a, b) to (x, y).
    pub(in crate::stencil) fn q(&mut self, a: f64, b: f64, x: f64, y: f64) -> &mut Pen {
        let ((sa, sb), (sx, sy)) = (share((a, b)), share((x, y)));
        self.seg(IconSeg::Quad(sa, sb, sx, sy), (x, y))
    }

    /// Back to where the run started, with a line when the pen is not there, and the run closed.
    pub(in crate::stencil) fn close(&mut self) -> &mut Pen {
        if self.open && (self.at.0 - self.start.0).abs() + (self.at.1 - self.start.1).abs() > 1e-9 {
            self.l(self.start.0, self.start.1);
        }
        self.open = false;
        self
    }

    /// A line from (x1, y1) to (x2, y2), a run of its own.
    pub(in crate::stencil) fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) -> &mut Pen {
        self.m(x1, y1).l(x2, y2)
    }

    /// An open polyline, a run of its own.
    pub(in crate::stencil) fn poly(&mut self, points: &[(f64, f64)]) -> &mut Pen {
        if let Some((&(x, y), rest)) = points.split_first() {
            self.m(x, y).lines(rest);
        }
        self
    }

    /// A closed polygon, a run of its own.
    pub(in crate::stencil) fn polygon(&mut self, points: &[(f64, f64)]) -> &mut Pen {
        self.poly(points).close()
    }

    /// An arc of the ellipse about (cx, cy) with the radii rx and ry, from the angle `from` to `to` in degrees (0 to the right, 90 **down**, as on the
    /// grid), as cubic curves of at most a quarter turn each, from where the pen is: the pen goes to the arc's start with a line when it is elsewhere,
    /// or starts there when it is lifted.
    pub(in crate::stencil) fn arc(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, from: f64, to: f64) -> &mut Pen {
        let point = |deg: f64| {
            let r = deg.to_radians();
            (cx + rx * r.same_cos(), cy + ry * r.same_sin())
        };
        let begin = point(from);
        if self.open {
            if (self.at.0 - begin.0).abs() + (self.at.1 - begin.1).abs() > 1e-9 {
                self.l(begin.0, begin.1);
            }
        } else {
            self.m(begin.0, begin.1);
        }
        let sweep = to - from;
        // At most a quarter turn a piece, and at most 16 pieces.
        let pieces = (sweep.abs() / 90.0).ceil().clamp(1.0, 16.0);
        let step = sweep / pieces;
        let k = (4.0 / 3.0) * (step.to_radians() / 4.0).same_tan();
        let mut angle = from;
        for _ in 0..(pieces as usize) {
            let (a0, a1) = (angle.to_radians(), (angle + step).to_radians());
            let (p0, p1) = ((cx + rx * a0.same_cos(), cy + ry * a0.same_sin()), (cx + rx * a1.same_cos(), cy + ry * a1.same_sin()));
            let c1 = (p0.0 - k * rx * a0.same_sin(), p0.1 + k * ry * a0.same_cos());
            let c2 = (p1.0 + k * rx * a1.same_sin(), p1.1 - k * ry * a1.same_cos());
            self.c(c1.0, c1.1, c2.0, c2.1, p1.0, p1.1);
            angle += step;
        }
        self
    }

    /// A whole ellipse about (cx, cy), a closed run of its own.
    pub(in crate::stencil) fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64) -> &mut Pen {
        let (kx, ky) = (rx * KAPPA, ry * KAPPA);
        self.m(cx + rx, cy)
            .c(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry)
            .c(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy)
            .c(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry)
            .c(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy)
            .close()
    }

    /// A whole circle, a closed run of its own.
    pub(in crate::stencil) fn circle(&mut self, cx: f64, cy: f64, r: f64) -> &mut Pen {
        self.ellipse(cx, cy, r, r)
    }

    /// A dot: a circle of a tenth of a unit, which the round stroke draws as a dot as wide as the stroke.
    pub(in crate::stencil) fn dot(&mut self, x: f64, y: f64) -> &mut Pen {
        self.circle(x, y, 0.1)
    }

    /// A box with corners rounded by `r`, a closed run of its own (from its left top corner to its right bottom one).
    pub(in crate::stencil) fn rounded(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> &mut Pen {
        let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
        let k = r * (1.0 - KAPPA);
        self.m(x0 + r, y0)
            .l(x1 - r, y0)
            .c(x1 - k, y0, x1, y0 + k, x1, y0 + r)
            .l(x1, y1 - r)
            .c(x1, y1 - k, x1 - k, y1, x1 - r, y1)
            .l(x0 + r, y1)
            .c(x0 + k, y1, x0, y1 - k, x0, y1 - r)
            .l(x0, y0 + r)
            .c(x0, y0 + k, x0 + k, y0, x0 + r, y0)
            .close()
    }
}
