//! **The drawing words the electrical figures are written in**: a canvas in millimetres of the master's box, whose lines, arcs, circles and marks
//! become `Geometry` sections in shares of the box. Every stroke of a figure shares one section (a pen lifted and put down), so a symbol of many strokes stays within the
//! sections a Shapes window tile draws; each solid mark is a closed run of its own, filled in the line's colour. These are DiaCraft's own figures.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::look::Ee;
use crate::stencil::family_general::figure::{E, Member, Path, Seg, mm, mm_member};
use crate::stencil::maths::SameMaths;
use crate::stencil::number_text;

const MM_PER_INCH: f64 = 25.4;

/// A place in millimetres from the bottom-left corner of the box (along and across a one-dimensional master's line, from its begin).
pub(in crate::stencil) type P = (f64, f64);

/// One step of a run: a line or an arc through a place to another.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) enum Step {
    L(f64, f64),
    /// An arc of a circle through the first place to the second.
    A(P, P),
}

/// What a builder drew: the sections and the words of the picture.
pub(in crate::stencil) struct Drawn {
    pub paths: Vec<Path>,
    pub words: Vec<Member>,
    /// Connection points whose places are formulas (a configurable pin): the point and its x and y.
    pub points: Vec<(usize, E, E)>,
}

/// The canvas a builder draws on.
pub(in crate::stencil) struct Cv {
    pub ee: &'static Ee,
    /// The box in millimetres; of a master that drops in the box of its run, the run's two sides, signed.
    pub w: f64,
    pub h: f64,
    /// Whether that box is the run's: a place is then a share of it both ways, from the begin.
    pub of_run: bool,
    strokes: Vec<Seg>,
    /// Strokes shown only while a formula is false, one section for each formula.
    hidden: Vec<(String, Vec<Seg>)>,
    solids: Vec<Path>,
    words: Vec<Member>,
    points: Vec<(usize, E, E)>,
}

impl Cv {
    pub(in crate::stencil) fn new(ee: &'static Ee, (w, h): (f64, f64)) -> Cv {
        let of_run = crate::stencil::link_frame::drawn(ee.facts.id) && w != 0.0 && h != 0.0;
        Cv { ee, w, h, of_run, strokes: Vec::new(), hidden: Vec::new(), solids: Vec::new(), words: Vec::new(), points: Vec::new() }
    }

    /// A fixed length of `mm` millimetres, which follows the drop scale (in a member of a group, the group's).
    fn fixed(&self, mm_: f64) -> E {
        if mm_ == 0.0 {
            E::N(0.0)
        } else if self.ee.group() {
            E::F(mm_member(mm_))
        } else {
            E::F(mm(mm_))
        }
    }

    /// The x of a place: a share of the width.
    pub(in crate::stencil) fn x(&self, x: f64) -> E {
        if self.w > 0.0 || self.of_run { E::W(x / self.w) } else { self.fixed(x) }
    }

    /// The y of a place: a share of the height, or across a line a fixed length.
    pub(in crate::stencil) fn y(&self, y: f64) -> E {
        if self.of_run || (self.h > 0.0 && !self.ee.one_d()) { E::H(y / self.h) } else { self.fixed(y) }
    }

    fn at(&self, (x, y): P) -> (E, E) {
        (self.x(x), self.y(y))
    }

    /// The ratio of an arc's axes that keeps a circle of the box's millimetres round at the size it is drawn, and an ellipse of the box's when it is resized.
    fn ratio(&self, rx: f64, ry: f64) -> E {
        let k = rx / ry;
        if self.ee.one_d() || self.w == 0.0 || self.h == 0.0 {
            return E::N(k);
        }
        let (wi, hi) = (self.w / MM_PER_INCH, self.h / MM_PER_INCH);
        E::F(format!("{}*(Width/{})/(Height/{})", number_text(k), number_text(wi), number_text(hi)))
    }

    /// Connection point `at` (from 0), in millimetres.
    pub(in crate::stencil) fn pt(&self, at: usize) -> P {
        match self.ee.facts.points.get(at) {
            Some(m) if self.ee.one_d() => (m.x * MM_PER_INCH, m.y * MM_PER_INCH),
            Some(m) => (m.x * self.w, m.y * self.h),
            None => (self.w / 2.0, self.h / 2.0),
        }
    }

    /// The middle of the box.
    pub(in crate::stencil) fn mid(&self) -> P {
        (self.w / 2.0, self.h / 2.0)
    }

    /// The smaller side of the box, the unit a symbol is sized by.
    pub(in crate::stencil) fn unit(&self) -> f64 {
        // A line's unit is its length.
        if self.of_run {
            return self.w.same_hypot(self.h);
        }
        let (w, h) = (self.w, if self.ee.one_d() { 0.0 } else { self.h });
        match (w > 0.0, h > 0.0) {
            (true, true) => w.min(h),
            (true, false) => w,
            (false, true) => h,
            (false, false) => 2.0,
        }
    }

    fn segs_of(&self, start: P, steps: &[Step], close: bool) -> Vec<Seg> {
        let (x, y) = self.at(start);
        let mut segs = vec![Seg::Move(x, y)];
        let mut here = start;
        for step in steps {
            match *step {
                Step::L(x, y) => {
                    segs.push(Seg::Line(self.x(x), self.y(y)));
                    here = (x, y);
                }
                Step::A(via, to) => {
                    let (r_x, r_y) = (1.0, 1.0);
                    segs.push(Seg::Arc { to: self.at(to), via: self.at(via), ratio: self.ratio(r_x, r_y) });
                    here = to;
                }
            }
        }
        if close && (here.0 - start.0).abs() + (here.1 - start.1).abs() > 1e-9 {
            segs.push(Seg::Line(self.x(start.0), self.y(start.1)));
        }
        segs
    }

    /// A run of strokes from `start`.
    pub(in crate::stencil) fn run(&mut self, start: P, steps: &[Step]) {
        let segs = self.segs_of(start, steps, false);
        self.strokes.extend(segs);
    }

    /// An open line through `points`.
    pub(in crate::stencil) fn line(&mut self, points: &[P]) {
        let Some((first, rest)) = points.split_first() else { return };
        let steps: Vec<Step> = rest.iter().map(|(x, y)| Step::L(*x, *y)).collect();
        self.run(*first, &steps);
    }

    /// A closed outline through `points`, drawn with no fill.
    pub(in crate::stencil) fn outline(&mut self, points: &[P]) {
        let Some((first, rest)) = points.split_first() else { return };
        let steps: Vec<Step> = rest.iter().map(|(x, y)| Step::L(*x, *y)).collect();
        let segs = self.segs_of(*first, &steps, true);
        self.strokes.extend(segs);
    }

    /// A rectangle's outline.
    pub(in crate::stencil) fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        self.outline(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
    }

    /// A circle's outline about `(cx, cy)` of radius `r`.
    pub(in crate::stencil) fn circle(&mut self, cx: f64, cy: f64, r: f64) {
        self.ellipse(cx, cy, r, r);
    }

    fn ellipse_segs(&self, cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<Seg> {
        let ratio = self.ratio(rx, ry);
        vec![
            Seg::Move(self.x(cx + rx), self.y(cy)),
            Seg::Arc { to: self.at((cx - rx, cy)), via: self.at((cx, cy + ry)), ratio: ratio.clone() },
            Seg::Arc { to: self.at((cx + rx, cy)), via: self.at((cx, cy - ry)), ratio },
        ]
    }

    /// An ellipse's outline with its axes along the box's.
    pub(in crate::stencil) fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64) {
        let segs = self.ellipse_segs(cx, cy, rx, ry);
        self.strokes.extend(segs);
    }

    /// An arc of a circle from `from` through `via` to `to`.
    pub(in crate::stencil) fn arc(&mut self, from: P, via: P, to: P) {
        self.run(from, &[Step::A(via, to)]);
    }

    /// An arc of the circle about `c` of radius `r` from the angle `a0` to `a1`, in degrees anticlockwise from the x axis.
    pub(in crate::stencil) fn arc_deg(&mut self, c: P, r: f64, a0: f64, a1: f64) {
        let at = |a: f64| (c.0 + r * a.to_radians().same_cos(), c.1 + r * a.to_radians().same_sin());
        self.arc(at(a0), at((a0 + a1) / 2.0), at(a1));
    }

    /// A solid mark: a closed polygon filled in the line's colour; an outline on a one-dimensional master.
    pub(in crate::stencil) fn solid(&mut self, points: &[P]) {
        if self.ee.one_d() {
            self.outline(points);
            return;
        }
        let Some((first, rest)) = points.split_first() else { return };
        let steps: Vec<Step> = rest.iter().map(|(x, y)| Step::L(*x, *y)).collect();
        let segs = self.segs_of(*first, &steps, true);
        self.solids.push(Path { segs, fill: true, stroke: true, hidden: None });
    }

    /// A solid mark shown only while `formula` is false (`NoShow`): a mark a Shape Data row hides.
    pub(in crate::stencil) fn solid_when(&mut self, formula: &str, points: &[P]) {
        if self.ee.one_d() {
            let segs = {
                let Some((first, rest)) = points.split_first() else { return };
                let steps: Vec<Step> = rest.iter().map(|(x, y)| Step::L(*x, *y)).collect();
                self.segs_of(*first, &steps, true)
            };
            match self.hidden.iter_mut().find(|(f, _)| f == formula) {
                Some((_, all)) => all.extend(segs),
                None => self.hidden.push((formula.to_owned(), segs)),
            }
            return;
        }
        let Some((first, rest)) = points.split_first() else { return };
        let steps: Vec<Step> = rest.iter().map(|(x, y)| Step::L(*x, *y)).collect();
        let segs = self.segs_of(*first, &steps, true);
        self.solids.push(Path { segs, fill: true, stroke: true, hidden: Some(formula.to_owned()) });
    }

    /// A solid dot about `(cx, cy)` of radius `r`.
    pub(in crate::stencil) fn dot(&mut self, cx: f64, cy: f64, r: f64) {
        if self.ee.one_d() {
            self.circle(cx, cy, r);
            return;
        }
        let segs = self.ellipse_segs(cx, cy, r, r);
        self.solids.push(Path { segs, fill: true, stroke: true, hidden: None });
    }

    /// A solid arrowhead whose tip is at `tip`, pointing away from `from`, `len` long and `half` wide on each side.
    pub(in crate::stencil) fn head(&mut self, tip: P, from: P, len: f64, half: f64) {
        let (dx, dy) = (tip.0 - from.0, tip.1 - from.1);
        let l = dx.same_hypot(dy);
        if l == 0.0 {
            return;
        }
        let (ux, uy) = (dx / l, dy / l);
        let base = (tip.0 - ux * len, tip.1 - uy * len);
        self.solid(&[tip, (base.0 - uy * half, base.1 + ux * half), (base.0 + uy * half, base.1 - ux * half)]);
    }

    /// An open arrowhead (two strokes) at `tip`, pointing away from `from`.
    pub(in crate::stencil) fn chevron(&mut self, tip: P, from: P, len: f64, half: f64) {
        let (dx, dy) = (tip.0 - from.0, tip.1 - from.1);
        let l = dx.same_hypot(dy);
        if l == 0.0 {
            return;
        }
        let (ux, uy) = (dx / l, dy / l);
        let base = (tip.0 - ux * len, tip.1 - uy * len);
        self.line(&[(base.0 - uy * half, base.1 + ux * half), tip, (base.0 + uy * half, base.1 - ux * half)]);
    }

    /// A line from `from` to `to` with a solid head at `to`.
    pub(in crate::stencil) fn arrow(&mut self, from: P, to: P) {
        let size = self.unit() * 0.12;
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let l = dx.same_hypot(dy).max(1e-9);
        let stop = (to.0 - dx / l * size * 0.8, to.1 - dy / l * size * 0.8);
        self.line(&[from, stop]);
        self.head(to, from, size, size * 0.4);
    }

    /// A zigzag of `n` full peaks from `a` to `b`, `amp` to each side.
    pub(in crate::stencil) fn zigzag(&mut self, a: P, b: P, n: usize, amp: f64) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.same_hypot(dy).max(1e-9);
        let (nx, ny) = (-dy / l, dx / l);
        let parts = n * 4;
        let mut points = vec![a];
        for k in 1..parts {
            let t = k as f64 / parts as f64;
            let side = match k % 4 {
                1 => 1.0,
                3 => -1.0,
                _ => 0.0,
            };
            points.push((a.0 + dx * t + nx * amp * side, a.1 + dy * t + ny * amp * side));
        }
        points.push(b);
        self.line(&points);
    }

    /// `n` touching half-loops from `a` to `b`, bulging to the left of the way (to the right for a negative `n`'s mirror: `side` -1).
    pub(in crate::stencil) fn bumps(&mut self, a: P, b: P, n: usize, side: f64) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.same_hypot(dy).max(1e-9);
        let (nx, ny) = (-dy / l * side, dx / l * side);
        let n = n.max(1);
        let step = 1.0 / n as f64;
        let r = l * step / 2.0;
        let mut steps = Vec::with_capacity(n);
        for k in 0..n {
            let t0 = k as f64 * step;
            let mid = (a.0 + dx * (t0 + step / 2.0) + nx * r, a.1 + dy * (t0 + step / 2.0) + ny * r);
            let end = (a.0 + dx * (t0 + step), a.1 + dy * (t0 + step));
            steps.push(Step::A(mid, end));
        }
        self.run(a, &steps);
    }

    /// A sine-like wave of `n` periods from `a` to `b`, `amp` to each side, drawn as arcs.
    pub(in crate::stencil) fn wave(&mut self, a: P, b: P, n: usize, amp: f64) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.same_hypot(dy).max(1e-9);
        let (nx, ny) = (-dy / l, dx / l);
        let halves = n.max(1) * 2;
        let mut steps = Vec::with_capacity(halves);
        for k in 0..halves {
            let t0 = k as f64 / halves as f64;
            let t1 = (k + 1) as f64 / halves as f64;
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let tm = (t0 + t1) / 2.0;
            steps.push(Step::A((a.0 + dx * tm + nx * amp * side, a.1 + dy * tm + ny * amp * side), (a.0 + dx * t1, a.1 + dy * t1)));
        }
        self.run(a, &steps);
    }

    /// A regular polygon of `n` corners about `c`, the first at `start` degrees.
    pub(in crate::stencil) fn polygon(&mut self, c: P, r: f64, n: usize, start: f64) {
        let points: Vec<P> = (0..n)
            .map(|k| {
                let a = start.to_radians() + TAU * k as f64 / n as f64;
                (c.0 + r * a.same_cos(), c.1 + r * a.same_sin())
            })
            .collect();
        self.outline(&points);
    }

    /// Strokes drawn by `draw` that show only while `formula` is false (`NoShow`): a part a Shape Data row hides.
    pub(in crate::stencil) fn hidden_when(&mut self, formula: &str, draw: impl FnOnce(&mut Cv)) {
        let kept = std::mem::take(&mut self.strokes);
        draw(self);
        let mine = std::mem::replace(&mut self.strokes, kept);
        if mine.is_empty() {
            return;
        }
        match self.hidden.iter_mut().find(|(f, _)| f == formula) {
            Some((_, segs)) => segs.extend(mine),
            None => self.hidden.push((formula.to_owned(), mine)),
        }
    }

    /// Words of the picture, centred on `c` in a box `w` by `h` millimetres, in `pt` points: a member of a group.
    pub(in crate::stencil) fn word(&mut self, words: &'static str, c: P, (w, h): (f64, f64), pt: f64) {
        let g = format!("Sheet.{}", crate::stencil::MASTER_SHAPE_ID);
        let share = |v: f64, side: f64| if side > 0.0 { number_text(v / side) } else { "0".to_owned() };
        let frame = [
            format!("{g}!Width*{}", share(c.0, self.w)),
            format!("{g}!Height*{}", share(c.1, self.h)),
            format!("{g}!Width*{}", share(w, self.w)),
            format!("{g}!Height*{}", share(h, self.h)),
        ];
        let mut member = Member::new("Words", vec![unpainted_box()]);
        member.frame = Some(frame);
        member.text = Some(words);
        member.text_height = Some(pt / 72.0);
        for name in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
            member = member.cell(name, diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0")).with_unit("PT"));
        }
        self.words.push(member);
    }

    /// Connection point `at` (from 0) placed by formulas: a pin whose place follows a Shape Data row.
    pub(in crate::stencil) fn point_formula(&mut self, at: usize, x: E, y: E) {
        self.points.push((at, x, y));
    }

    /// A line through places that are formulas, shown only while `hidden` is false where it is given.
    pub(in crate::stencil) fn line_e(&mut self, hidden: Option<&str>, points: Vec<(E, E)>) {
        let mut rest = points.into_iter();
        let Some((x, y)) = rest.next() else { return };
        let mut segs = vec![Seg::Move(x, y)];
        segs.extend(rest.map(|(x, y)| Seg::Line(x, y)));
        match hidden {
            None => self.strokes.extend(segs),
            Some(formula) => match self.hidden.iter_mut().find(|(f, _)| f == formula) {
                Some((_, all)) => all.extend(segs),
                None => self.hidden.push((formula.to_owned(), segs)),
            },
        }
    }

    /// Words of the picture that hide while `formula` is true (`HideText`): a qualifier a Shape Data row chooses.
    pub(in crate::stencil) fn word_when(&mut self, formula: &str, words: &'static str, c: P, size: (f64, f64), pt: f64) {
        self.word(words, c, size, pt);
        if let Some(last) = self.words.pop() {
            self.words.push(last.cell("HideText", diacraft_doc::Cell::with_formula(formula, None).with_unit("BOOL")));
        }
    }

    /// What the builder drew: the strokes in one section, then each hidden part's, then each solid mark.
    pub(in crate::stencil) fn finish(self) -> Drawn {
        let mut paths = Vec::new();
        if !self.strokes.is_empty() {
            paths.push(Path { segs: self.strokes, fill: false, stroke: true, hidden: None });
        }
        for (formula, segs) in self.hidden {
            paths.push(Path { segs, fill: false, stroke: true, hidden: Some(formula) });
        }
        paths.extend(self.solids);
        if paths.is_empty() {
            paths.push(unpainted_box());
        }
        Drawn { paths, words: self.words, points: self.points }
    }
}

/// A frame of a symbol on its line: an origin, the unit way along the line, the unit way across it (to the left), and half the line's length between its points.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct F {
    pub o: P,
    pub u: (f64, f64),
    pub n: (f64, f64),
    pub half: f64,
}

impl F {
    /// The place `s` along the line and `t` across it from the origin.
    pub(in crate::stencil) fn at(&self, s: f64, t: f64) -> P {
        (self.o.0 + self.u.0 * s + self.n.0 * t, self.o.1 + self.u.1 * s + self.n.1 * t)
    }

    /// Places along and across the line.
    pub(in crate::stencil) fn all(&self, list: &[(f64, f64)]) -> Vec<P> {
        list.iter().map(|(s, t)| self.at(*s, *t)).collect()
    }
}

impl Cv {
    /// The frame of the line from connection point `a` to `b`, its origin midway.
    pub(in crate::stencil) fn between(&self, a: usize, b: usize) -> F {
        self.line_frame(self.pt(a), self.pt(b))
    }

    /// The frame of the line from `a` to `b`, its origin midway.
    pub(in crate::stencil) fn line_frame(&self, a: P, b: P) -> F {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.same_hypot(dy);
        let u = if l > 0.0 { (dx / l, dy / l) } else { (1.0, 0.0) };
        F { o: ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0), u, n: (-u.1, u.0), half: l / 2.0 }
    }

    /// A frame at `o` along the angle `deg` (anticlockwise from the x axis), whose half length is `half`.
    pub(in crate::stencil) fn frame_at(&self, o: P, deg: f64, half: f64) -> F {
        let a = deg.to_radians();
        let u = (a.same_cos(), a.same_sin());
        F { o, u, n: (-u.1, u.0), half }
    }

    /// The room across the line from the frame's origin to the nearer edge of the box (each way the smaller).
    pub(in crate::stencil) fn across(&self, f: &F) -> f64 {
        let (w, h) = (self.w, if self.ee.one_d() { f64::INFINITY } else { self.h });
        let reach = |d: f64, at: f64, side: f64| {
            if d > 1e-9 {
                (side - at) / d
            } else if d < -1e-9 {
                -at / d
            } else {
                f64::INFINITY
            }
        };
        let one = |sign: f64| reach(f.n.0 * sign, f.o.0, w).min(reach(f.n.1 * sign, f.o.1, h));
        let room = one(1.0).min(one(-1.0));
        if room.is_finite() && room > 0.0 { room } else { f.half.max(1.0) }
    }

    /// The leads of a symbol on its line: from each end to `gap` from the origin.
    pub(in crate::stencil) fn leads(&mut self, f: &F, gap: f64) {
        if f.half > gap + 1e-9 {
            self.line(&[f.at(-f.half, 0.0), f.at(-gap, 0.0)]);
            self.line(&[f.at(gap, 0.0), f.at(f.half, 0.0)]);
        }
    }

    /// An open line through places along and across the frame.
    pub(in crate::stencil) fn fl(&mut self, f: &F, list: &[(f64, f64)]) {
        self.line(&f.all(list));
    }

    /// A closed outline through places along and across the frame.
    pub(in crate::stencil) fn fo(&mut self, f: &F, list: &[(f64, f64)]) {
        self.outline(&f.all(list));
    }

    /// A solid mark through places along and across the frame.
    pub(in crate::stencil) fn fs(&mut self, f: &F, list: &[(f64, f64)]) {
        self.solid(&f.all(list));
    }

    /// A solid mark through places along and across the frame, shown only while `formula` is false.
    pub(in crate::stencil) fn fs_when(&mut self, formula: &str, f: &F, list: &[(f64, f64)]) {
        let points = f.all(list);
        self.solid_when(formula, &points);
    }

    /// The formula that is true while the Shape Data row `row` reads `value`.
    pub(in crate::stencil) fn is(&self, row: &str, value: &str) -> String {
        format!("STRSAME({},\"{value}\")", self.prop(row))
    }

    /// A rectangle along the frame: `s0` to `s1` along and `t0` to `t1` across.
    pub(in crate::stencil) fn frect(&mut self, f: &F, s0: f64, t0: f64, s1: f64, t1: f64) {
        self.fo(f, &[(s0, t0), (s1, t0), (s1, t1), (s0, t1)]);
    }

    /// A circle about the place `s` along and `t` across the frame.
    pub(in crate::stencil) fn fcircle(&mut self, f: &F, s: f64, t: f64, r: f64) {
        let (x, y) = f.at(s, t);
        self.circle(x, y, r);
    }

    /// An arc through three places along and across the frame.
    pub(in crate::stencil) fn farc(&mut self, f: &F, a: (f64, f64), via: (f64, f64), b: (f64, f64)) {
        self.arc(f.at(a.0, a.1), f.at(via.0, via.1), f.at(b.0, b.1));
    }

    /// An arrow from one place to another along and across the frame, its solid head at the second.
    pub(in crate::stencil) fn farrow(&mut self, f: &F, a: (f64, f64), b: (f64, f64)) {
        self.arrow(f.at(a.0, a.1), f.at(b.0, b.1));
    }

    /// A Shape Data row as a formula of the figure reads it: the shape's own, or in a member the group's.
    pub(in crate::stencil) fn prop(&self, row: &str) -> String {
        if self.ee.group() { format!("Sheet.{}!Prop.{row}", crate::stencil::MASTER_SHAPE_ID) } else { format!("Prop.{row}") }
    }

    /// The formula that is true while the Shape Data row `row` does not read `value`.
    pub(in crate::stencil) fn not_is(&self, row: &str, value: &str) -> String {
        format!("NOT(STRSAME({},\"{value}\"))", self.prop(row))
    }
}

/// A box that draws nothing: the geometry of a member that holds words, which a writer reads as no figure.
pub(in crate::stencil) fn unpainted_box() -> Path {
    Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open().unlined()
}

/// The figure of a master whose own look is not drawn yet: a plain body on the line between its points, each point led to it.
pub(in crate::stencil) fn placeholder(c: &mut Cv) {
    let (w, h) = (c.w, if c.ee.one_d() { 0.0 } else { c.h });
    if c.ee.one_d() {
        c.line(&[(0.0, 0.0), (w, 0.0)]);
        return;
    }
    let (cx, cy) = c.mid();
    let u = c.unit();
    let (bw, bh) = (w.min(u) * 0.5, h.min(u) * 0.5);
    let (x0, y0, x1, y1) = (cx - bw / 2.0, cy - bh / 2.0, cx + bw / 2.0, cy + bh / 2.0);
    c.rect(x0, y0, x1, y1);
    for at in 0..c.ee.facts.points.len() {
        let (px, py) = c.pt(at);
        let to = (px.clamp(x0, x1), py.clamp(y0, y1));
        if (to.0 - px).abs() + (to.1 - py).abs() > 1e-6 {
            c.line(&[(px, py), to]);
        }
    }
}

/// The angle of the way from `a` to `b`, in radians.
#[allow(dead_code, reason = "a word the builders use where a mark turns with a line")]
pub(in crate::stencil) fn heading(a: P, b: P) -> f64 {
    (b.1 - a.1).same_atan2(b.0 - a.0)
}

/// The place `r` from `c` at `deg` degrees.
pub(in crate::stencil) fn polar(c: P, r: f64, deg: f64) -> P {
    let a = deg.to_radians();
    (c.0 + r * a.same_cos(), c.1 + r * a.same_sin())
}

#[allow(dead_code, reason = "constants the builders draw angles with")]
pub(in crate::stencil) const QUARTER: f64 = FRAC_PI_2;
#[allow(dead_code, reason = "constants the builders draw angles with")]
pub(in crate::stencil) const HALF: f64 = PI;
