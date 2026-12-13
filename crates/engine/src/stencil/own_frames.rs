//! The one-dimensional masters whose `Width` and `Height` are neither the run of their ends nor a fixed thickness (the owner's (a)).
//! Each holds a size rule of its own: the frame that gives the cells its spec reads (M5, M6, M8), and DiaCraft's figure (M18) drawn on that frame, so that it looks
//! the same at the drop and stays on the line's ends when they move. The family's finisher has put the facts, the look, the handles and the words on the master; this takes over its ends,
//! frame, figure, text block and the places of its handles and connection points. A family whose figures are a table that must name every master keeps its entry there; this takes its place.
//!
//! * Our rule: the callouts and captions the specs read turned 90 degrees keep a box that stays level on the page: its width is the text block's, its height the text's, and
//!   the text is turned back. The box stands beside one end, on the side away from the other end, and the figure runs from that end to the other one.
//! * Our rule: a callout whose size is 0 by 0 draws its frame round its begin, and its handles set the frame's half width and half height.
//! * Our rule: a mark of no length draws at a fixed size round the middle of its ends.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use super::family_general::figure::{self, Path, f};
use super::{MasterSpec, Units};

const MM_PER_INCH: f64 = 25.4;

/// Lengths on the master's paper, which follow the page's drop scale. A scaled master holds them in its drawing units, each the denominator of its scale times the length.
#[derive(Clone, Copy, Debug)]
struct Paper(f64);

impl Paper {
    /// A length of `n` millimetres.
    fn mm(self, n: f64) -> String {
        figure::mm(n * self.0)
    }

    /// A length of `n` inches.
    fn inch(self, n: f64) -> String {
        self.mm(n * MM_PER_INCH)
    }
}

/// One of the two ends of the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Begin,
    End,
}

impl End {
    fn x(self) -> &'static str {
        match self {
            End::Begin => "BeginX",
            End::End => "EndX",
        }
    }

    fn y(self) -> &'static str {
        match self {
            End::Begin => "BeginY",
            End::End => "EndY",
        }
    }

    fn other(self) -> End {
        match self {
            End::Begin => End::End,
            End::End => End::Begin,
        }
    }
}

/// A point of the figure, as two formulas of the shape's own frame.
type Point = (String, String);

fn point(x: impl Into<String>, y: impl Into<String>) -> Point {
    (x.into(), y.into())
}

/// The place `(x, y)` of the page's own axes beside `end`, in the frame of a shape that is not turned.
fn beside(end: End, x: &str, y: &str) -> Point {
    (format!("LocPinX+({}-PinX)+({x})", end.x()), format!("LocPinY+({}-PinY)+({y})", end.y()))
}

/// The same place in the frame of a shape turned 90 degrees, whose own x axis points up the page and its y axis to the left.
fn beside_turned(end: End, x: &str, y: &str) -> Point {
    (format!("LocPinX+({}-PinY)+({y})", end.y()), format!("LocPinY-({}-PinX)-({x})", end.x()))
}

/// A stroked line through `points`.
fn line(points: &[Point]) -> Path {
    let mut rest = points.iter();
    let (x, y) = rest.next().map_or_else(|| point("0", "0"), Clone::clone);
    let mut path = Path::from(f(x), f(y));
    for (px, py) in rest {
        path = path.line(f(px.clone()), f(py.clone()));
    }
    path.open()
}

/// A closed polygon through `points`, filled and stroked.
fn polygon(points: &[Point]) -> Path {
    Path::polygon(points.iter().map(|(x, y)| (f(x.clone()), f(y.clone()))).collect())
}

/// The box of the whole frame.
fn frame_box() -> Path {
    polygon(&[point("0", "0"), point("Width", "0"), point("Width", "Height"), point("0", "Height")])
}

/// An open arrowhead, 2 mm long and 1.2 mm across, at `tip`, pointing the way the line comes from `from`.
fn arrow(from: &Point, tip: &Point, p: Paper) -> Path {
    let (fx, fy) = from;
    let (tx, ty) = tip;
    let long = format!("MAX(SQRT((({tx})-({fx}))^2+(({ty})-({fy}))^2),0.0001)");
    let (ux, uy) = (format!("(({tx})-({fx}))/{long}"), format!("(({ty})-({fy}))/{long}"));
    let (back, side) = (p.mm(2.0), p.mm(0.6));
    let wing = |sign: &str, other: &str| point(format!("({tx})-{ux}*{back}{sign}{uy}*{side}"), format!("({ty})-{uy}*{back}{other}{ux}*{side}"));
    line(&[wing("-", "+"), tip.clone(), wing("+", "-")])
}

/// The text block: its pin, its size and its angle; the local pin is its middle.
struct Block {
    pin: Point,
    size: Point,
    angle: Option<&'static str>,
    /// Whether the block has no margins; else it keeps the ones the family made.
    bare: bool,
}

impl Block {
    fn new(pin: Point, size: Point) -> Block {
        Block { pin, size, angle: None, bare: false }
    }
}

/// A width of at least `least`, and of the words on one line where they need more: a number in a label never breaks.
fn on_one_line(least: String) -> String {
    format!("MAX({least},TEXTWIDTH(TheText))")
}

/// What a master's rule writes on it.
struct Drawing {
    /// The vector of its ends, in millimetres.
    ends: (f64, f64),
    /// `PinX`, `PinY`, `Width`, `Height`, `LocPinX`, `LocPinY` and `Angle`, as formulas.
    frame: [String; 7],
    paths: Vec<Path>,
    block: Option<Block>,
    /// The places of handles, by row name.
    handles: Vec<(&'static str, Point)>,
    /// The places of the connection points, in their order.
    points: Vec<Point>,
}

impl Drawing {
    fn new(ends: (f64, f64), frame: [String; 7]) -> Drawing {
        Drawing { ends, frame, paths: Vec::new(), block: None, handles: Vec::new(), points: Vec::new() }
    }
}

/// The frame about the middle of the ends, `width` by `height`, with its local pin in the middle, turned by `angle`.
fn middle_frame(width: String, height: String, angle: &str) -> [String; 7] {
    [
        "GUARD((BeginX+EndX)/2)".to_owned(),
        "GUARD((BeginY+EndY)/2)".to_owned(),
        width,
        height,
        "Width*0.5".to_owned(),
        "Height*0.5".to_owned(),
        angle.to_owned(),
    ]
}

/// The frame pinned on `end` at its local origin, `width` by `height`, turned by `angle`.
fn end_frame(end: End, width: String, height: String, angle: &str) -> [String; 7] {
    [format!("GUARD({})", end.x()), format!("GUARD({})", end.y()), width, height, "0".to_owned(), "0".to_owned(), angle.to_owned()]
}

/// The length of the line.
const CHORD: &str = "GUARD(SQRT((EndX-BeginX)^2+(EndY-BeginY)^2))";

/// The figure of a callout or caption that keeps a level box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leader {
    /// A straight leader with an arrowhead, and the box the menu shows.
    Straight,
    /// Two legs through the handle, with an arrowhead, and the box the menu shows.
    Bent,
    /// An arc through the handle, with an arrowhead, and the box the menu shows.
    Curved,
    /// A rounded box with a pointer that narrows to the far end.
    Balloon,
    /// A box with a short level line from its side, then straight to the far end.
    Level,
    /// An open square bracket on the side of the box, and a line from it.
    Bracket,
    /// A straight line from the side of the words.
    Line,
    /// A level leg and an upright one.
    RightAngle,
}

/// Which side of the box its end stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// The box is left or right of its end.
    Across,
    /// The box is above or below its end.
    Upright,
}

/// A level callout of the box `high` by `wide` inches (the spec's `Width` and `Height`: the box is turned), beside `anchor`.
struct Level {
    ends: (f64, f64),
    width: f64,
    height: f64,
    anchor: End,
    side: Side,
    leader: Leader,
    /// Whether the shape's rotation is locked.
    locked: bool,
}

fn level(c: &Level, p: Paper) -> Drawing {
    let (a, o) = (c.anchor, c.anchor.other());
    // The local pin: on the side of the box that faces the other end.
    let (loc_x, loc_y) = match c.side {
        Side::Across => ("Width*0.5".to_owned(), format!("IF({}>{},0,Height)", o.x(), a.x())),
        Side::Upright => (format!("IF({}>{},Width,0)", o.y(), a.y()), "Height*0.5".to_owned()),
    };
    let angle = if c.locked { "GUARD(90 deg)" } else { "90 deg" };
    let frame = [format!("GUARD({})", a.x()), format!("GUARD({})", a.y()), p.inch(c.width), p.inch(c.height), loc_x, loc_y, angle.to_owned()];
    let mut drawing = Drawing::new(c.ends, frame);
    drawing.block = Some(Block { pin: point("Width*0.5", "Height*0.5"), size: point("Height*1", "Width*1"), angle: Some("-90 deg"), bare: false });
    let start = beside_turned(a, "0", "0");
    let tip = beside_turned(o, "0", "0");
    // The run of the leader on the page, from the box to the far end, and the way the box lies from its end (1 right or above, -1 left or below).
    let (dx, dy) = (format!("({}-{})", o.x(), a.x()), format!("({}-{})", o.y(), a.y()));
    let away = format!("IF({}>{},-1,1)", o.x(), a.x());
    let box_shown = || frame_box().open().hidden_when("User.ShowBox=0");
    match c.leader {
        Leader::Straight => {
            drawing.paths = vec![line(&[start.clone(), tip.clone()]), arrow(&start, &tip, p), box_shown()];
        }
        Leader::Bent => {
            let bend = point("Controls.Row_1", "Controls.Row_1.Y");
            drawing.handles = vec![("Row_1", beside_turned(a, &format!("SIGN({dx})*{}", p.mm(5.0)), "0"))];
            drawing.paths = vec![line(&[start, bend.clone(), tip.clone()]), arrow(&bend, &tip, p), box_shown()];
        }
        Leader::Curved => {
            let through = point("Controls.Row_1", "Controls.Row_1.Y");
            drawing.handles = vec![("Row_1", beside_turned(a, &format!("{dx}*0.5-{dy}*0.15"), &format!("{dy}*0.5+{dx}*0.15")))];
            let curve = Path::from(f(start.0), f(start.1)).arc(
                (f(tip.0.clone()), f(tip.1.clone())),
                (f(through.0.clone()), f(through.1.clone())),
                figure::E::N(1.0),
            );
            drawing.paths = vec![curve.open(), arrow(&through, &tip, p), box_shown()];
        }
        Leader::Balloon => {
            let half = p.mm(2.0);
            let pointer = polygon(&[beside_turned(a, "0", &half), tip, beside_turned(a, "0", &format!("-{half}"))]);
            drawing.paths = vec![frame_box(), pointer];
        }
        Leader::Level => {
            let stub = beside_turned(a, &format!("SIGN({dx})*{}", p.mm(5.0)), "0");
            drawing.paths = vec![frame_box().open(), line(&[start, stub, tip])];
        }
        Leader::Bracket => {
            let inward = format!("{away}*{}", p.mm(3.0));
            let (top, bottom) = ("Width*0.5", "-Width*0.5");
            let bracket =
                line(&[beside_turned(a, &inward, top), beside_turned(a, "0", top), beside_turned(a, "0", bottom), beside_turned(a, &inward, bottom)]);
            drawing.paths = vec![bracket, line(&[start, tip])];
        }
        Leader::Line => drawing.paths = vec![line(&[start, tip])],
        Leader::RightAngle => drawing.paths = vec![line(&[start, beside_turned(a, &dx, "0"), tip])],
    }
    drawing
}

/// A callout whose size is 0 by 0: an ellipse or a box round the begin, and a straight leader from its edge to the end.
fn round_callout(oval: bool, p: Paper) -> Drawing {
    let frame = end_frame(End::Begin, "GUARD(0)".to_owned(), "GUARD(0)".to_owned(), "GUARD(0)");
    let mut drawing = Drawing::new((20.0, 20.0), frame);
    drawing.handles = vec![("Row_1", point(format!("-{}", p.inch(0.3937)), "0")), ("Row_2", point("0", p.inch(0.1969)))];
    let (half_wide, half_high) = ("MAX(ABS(Controls.Row_1),0.0001)", "MAX(ABS(Controls.Row_2.Y),0.0001)");
    let (dx, dy) = ("(EndX-BeginX)", "(EndY-BeginY)");
    // How far along the leader's run the frame's edge is.
    let out = if oval {
        format!("MIN(1/MAX(SQRT(({dx}/{half_wide})^2+({dy}/{half_high})^2),0.0001),1)")
    } else {
        format!("MIN({half_wide}/MAX(ABS({dx}),0.0001),{half_high}/MAX(ABS({dy}),0.0001),1)")
    };
    let around = if oval {
        Path::ellipse((f("0"), f("0")), f(half_wide), f(half_high))
    } else {
        polygon(&[
            point(format!("-{half_wide}"), format!("-{half_high}")),
            point(half_wide, format!("-{half_high}")),
            point(half_wide, half_high),
            point(format!("-{half_wide}"), half_high),
        ])
    };
    let leader = line(&[point(format!("{dx}*{out}"), format!("{dy}*{out}")), point(dx, dy)]);
    drawing.paths = vec![around, leader];
    drawing.block = Some(Block::new(point("0", "0"), point(format!("2*{half_wide}"), format!("2*{half_high}"))));
    drawing
}

/// Reference callout 2: a split circle round the begin with the number and the sheet, and a leader of two legs to the end.
fn reference_callout(p: Paper) -> Drawing {
    let frame = end_frame(End::Begin, "GUARD(BeginX-EndX)".to_owned(), "GUARD(EndY-BeginY)".to_owned(), "GUARD(0)");
    let mut drawing = Drawing::new((-25.0, -25.0), frame);
    let toward = "SIGN(EndX-BeginX)";
    drawing.handles = vec![("Row_1", point(format!("-{}", p.inch(0.1969)), "0")), ("Row_2", point(format!("{toward}*{}", p.inch(0.3937)), "0"))];
    let radius = "MAX(ABS(Controls.Row_1),0.0001)";
    let bend = point("Controls.Row_2", "Controls.Row_2.Y");
    drawing.paths = vec![
        Path::ellipse((f("0"), f("0")), f(radius), f(radius)),
        line(&[point(format!("-{radius}"), "0"), point(radius, "0")]),
        line(&[point(format!("SIGN(Controls.Row_2)*{radius}"), "0"), bend, point("EndX-BeginX", "EndY-BeginY")]),
    ];
    drawing.block = Some(Block::new(point("0", "0"), point(format!("2*{radius}"), format!("2*{radius}"))));
    drawing
}

/// The extra mark of a geometric dimensioning callout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gdt {
    Plain,
    Box,
    AllAround,
}

/// A geometric dimensioning callout: its words at the begin, a leader with one bend and an arrowhead at the end.
fn gdt(kind: Gdt, p: Paper) -> Drawing {
    let frame = end_frame(End::Begin, "GUARD(EndX-BeginX)".to_owned(), "GUARD(BeginY-EndY)".to_owned(), "GUARD(0)");
    let mut drawing = Drawing::new((19.999_96, -19.999_96), frame);
    drawing.handles = vec![("Row_1", point(format!("SIGN(EndX-BeginX)*{}", p.inch(0.393_700_787_402)), "0"))];
    let (wide, high) = (p.inch(0.3333), p.inch(0.2667));
    let (half_wide, half_high) = (format!("{wide}*0.5"), format!("{high}*0.5"));
    let bend = point("Controls.Row_1", "Controls.Row_1.Y");
    let tip = point("EndX-BeginX", "EndY-BeginY");
    let start = point(format!("SIGN(Controls.Row_1)*{half_wide}"), "0");
    drawing.paths = vec![line(&[start, bend.clone(), tip.clone()]), arrow(&bend, &tip, p)];
    match kind {
        Gdt::Box => drawing.paths.push(polygon(&[
            point(format!("-{half_wide}"), format!("-{half_high}")),
            point(half_wide.clone(), format!("-{half_high}")),
            point(half_wide.clone(), half_high.clone()),
            point(format!("-{half_wide}"), half_high),
        ])),
        Gdt::AllAround => drawing.paths.push(Path::ellipse((f(bend.0), f(bend.1)), f(p.mm(1.2)), f(p.mm(1.2))).open()),
        Gdt::Plain => {}
    }
    drawing.block = Some(Block::new(point("0", "0"), point(wide, high)));
    drawing
}

/// An uneven dimension: its first handle is the second measured point, which sets the width, and its second the dimension line, which sets the height. The line turns with the ends.
fn uneven(ends: (f64, f64), wide: f64, text: Point, p: Paper) -> Drawing {
    let frame =
        end_frame(End::Begin, "GUARD(Controls.Row_1)".to_owned(), "GUARD(Controls.Row_2.Y)".to_owned(), "GUARD(ATAN2(EndY-BeginY,EndX-BeginX))");
    let mut drawing = Drawing::new(ends, frame);
    drawing.handles =
        vec![("Row_1", point(p.inch(wide), format!("-{}", p.inch(0.1969)))), ("Row_2", point("Width", p.inch(0.2756))), ("Row_3", text)];
    let level = "Height";
    drawing.paths = vec![
        line(&[point("0", "0"), point("0", level)]),
        line(&[point("Width", "Controls.Row_1.Y"), point("Width", level)]),
        line(&[point("0", level), point("Width", level)]),
        arrow(&point("Width", level), &point("0", level), p),
        arrow(&point("0", level), &point("Width", level), p),
    ];
    let block = Block::new(point("Controls.Row_3", "Controls.Row_3.Y"), point(on_one_line(p.inch(0.2934)), p.inch(0.1334)));
    drawing.block = Some(Block { bare: true, ..block });
    drawing
}

/// A measure held level (`upright` false) or upright: a tape with a tick at each tenth, as wide as the run along it, and a line from each end to the tape.
fn measure(upright: bool, p: Paper) -> Drawing {
    let (ends, width, angle) =
        if upright { ((15.0, 30.0), "GUARD(EndY-BeginY)", "GUARD(90 deg)") } else { ((30.0, -15.0), "GUARD(EndX-BeginX)", "GUARD(0)") };
    let mut drawing = Drawing::new(ends, middle_frame(width.to_owned(), p.inch(0.3112), angle));
    let (begin, end) = if upright {
        (beside_turned(End::Begin, "0", "0"), beside_turned(End::End, "0", "0"))
    } else {
        (beside(End::Begin, "0", "0"), beside(End::End, "0", "0"))
    };
    let mut ticks = Path::from(f("0"), f("0"));
    for k in 0..=10 {
        let x = figure::w(f64::from(k) / 10.0);
        let long = if k % 5 == 0 { p.mm(1.5) } else { p.mm(0.8) };
        ticks = ticks.line(x.clone(), f(long)).line(x, f("0"));
    }
    drawing.paths =
        vec![line(&[point("0", "0"), point("Width", "0")]), ticks.open(), line(&[begin, point("0", "0")]), line(&[end, point("Width", "0")])];
    drawing.block = Some(Block::new(point(p.inch(0.3232), "Height*0.5"), point(on_one_line(p.inch(0.6465)), "Height*1")));
    drawing
}

/// A line 5 mm wide, as tall as the run up (**the loop** of a self message goes out to that width).
fn upright_line(ends: (f64, f64), looped: bool, p: Paper) -> Drawing {
    let mut frame = middle_frame(format!("GUARD({})", p.mm(5.0)), "GUARD(EndY-BeginY)".to_owned(), "GUARD(0)");
    if looped {
        "0".clone_into(&mut frame[4]);
    }
    let mut drawing = Drawing::new(ends, frame);
    let (begin, end) = (beside(End::Begin, "0", "0"), beside(End::End, "0", "0"));
    drawing.paths = if looped {
        let out = format!("MAX({},{})+Width", begin.0, end.0);
        vec![line(&[begin.clone(), point(out.clone(), begin.1.clone()), point(out, end.1.clone()), end])]
    } else {
        vec![line(&[begin, end])]
    };
    drawing.block = Some(Block::new(point("Width*0.5", "Height*0.5"), point(p.inch(0.5556), p.inch(0.2445))));
    if looped {
        drawing.handles = vec![("TextPosition", point("Width*0.5", "Height*0.5"))];
        drawing.block = Some(Block::new(point("Controls.TextPosition", "Controls.TextPosition.Y"), point(p.inch(0.5556), p.inch(0.2444))));
    }
    drawing
}

/// The figure of a mark of no length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    Marking,
    Switching,
    Dot,
    Blades,
    Number,
}

/// A mark of no length, drawn round the middle of the frame.
fn mark(kind: Mark, p: Paper) -> Drawing {
    let (width, height) = match kind {
        Mark::Marking | Mark::Switching => (p.mm(1.0), p.mm(1.0)),
        Mark::Dot => (p.mm(2.0), p.mm(2.0)),
        Mark::Blades => (CHORD.to_owned(), p.mm(2.0)),
        Mark::Number => (CHORD.to_owned(), p.mm(10.0)),
    };
    let mut drawing = Drawing::new((0.0, 0.0), middle_frame(width, height, "0"));
    // A place `x` and `y` millimetres from the middle.
    let at = |x: f64, y: f64| point(format!("Width*0.5+{}", p.mm(x)), format!("Height*0.5+{}", p.mm(y)));
    let centre = || (f("Width*0.5"), f("Height*0.5"));
    // The sides of a square round the middle, as tall as the frame: written in `Height`, so that its bottom and top are exactly 0 and `Height` at every scale.
    let (left, right) = ("Width*0.5-Height*0.5", "Width*0.5+Height*0.5");
    let r = 0.8;
    drawing.paths = match kind {
        Mark::Marking => vec![line(&[at(-r * 1.5, 0.0), at(r * 1.5, 0.0)]), Path::ellipse(centre(), f(p.mm(r * 0.6)), f(p.mm(r * 0.6)))],
        Mark::Switching => vec![
            line(&[at(-r * 1.5, 0.0), at(r * 1.5, 0.0)]),
            line(&[at(-r * 0.5, -r * 0.5), at(r * 0.5, r * 0.5)]),
            line(&[at(-r * 0.5, r * 0.5), at(r * 0.5, -r * 0.5)]),
        ],
        Mark::Dot => vec![Path::ellipse(centre(), f("Height*0.5"), f("Height*0.5"))],
        Mark::Blades => vec![
            line(&[point(left, "Height*0.5"), point(right, "Height*0.5")]),
            line(&[point(left, "0"), point(right, "Height")]),
            line(&[point(left, "Height"), point(right, "0")]),
            line(&[point("Width*0.5", "0"), point("Width*0.5", "Height")]),
        ],
        Mark::Number => vec![polygon(&[point(left, "0"), point(right, "0"), point(right, "Height"), point(left, "Height")])],
    };
    let below = |share: &str| point("Width*0.5", format!("Height*{share}"));
    match kind {
        Mark::Marking => {}
        Mark::Switching => {
            drawing.handles = vec![("Row_1", below("-1.623"))];
            let size = point(on_one_line(p.inch(0.0278)), p.inch(0.1278));
            drawing.block = Some(Block::new(point("Controls.Row_1", "Controls.Row_1.Y"), size));
        }
        Mark::Dot => {
            drawing.handles = vec![("Row_1", below("-1.552"))];
            drawing.block = Some(Block::new(point("Controls.Row_1", "Controls.Row_1.Y"), point(p.inch(0.8889), p.inch(0.2444))));
        }
        Mark::Blades => {
            drawing.handles = vec![("Row_1", below("-0.847"))];
            drawing.block = Some(Block::new(point("Controls.Row_1", "Controls.Row_1.Y"), point(p.inch(0.8889), p.inch(0.1333))));
        }
        Mark::Number => drawing.block = Some(Block::new(below("0.5"), point(p.mm(10.0), p.mm(10.0)))),
    }
    drawing
}

/// The 3-line bus elbow: three lines that turn together, the outer two `Height` either side of the middle one.
fn bus_elbow(p: Paper) -> Drawing {
    let frame = [
        "GUARD((BeginX+EndX)/2)".to_owned(),
        "GUARD(BeginY)".to_owned(),
        "GUARD(EndX-BeginX)".to_owned(),
        p.mm(2.5),
        "Width*0.5".to_owned(),
        "0".to_owned(),
        "GUARD(0)".to_owned(),
    ];
    let mut drawing = Drawing::new((20.0, 20.0), frame);
    let up = "EndY-BeginY";
    let elbow = |level: &str, turn: &str| line(&[point("0", level), point(turn, level), point(turn, up)]);
    drawing.paths = vec![elbow("0", "Width"), elbow("Height", "Width-Height"), elbow("-Height", "Width+Height")];
    drawing.points =
        vec![point("0", "0"), point("Width", up), point("0", "Height"), point("Width-Height", up), point("0", "-Height"), point("Width+Height", up)];
    drawing.handles = vec![("Row_1", point("Width*0.5", "-Height*3.149"))];
    drawing.block = Some(Block::new(point("Controls.Row_1", "Controls.Row_1.Y"), point(on_one_line(p.inch(0.0278)), p.inch(0.1278))));
    drawing
}

/// Gantt link lines: right-angled legs from the begin to the end, with an arrowhead there.
fn link_lines(p: Paper) -> Drawing {
    let frame = middle_frame("GUARD(EndX-BeginX)".to_owned(), "GUARD(ABS(EndY-BeginY))".to_owned(), "0");
    let mut drawing = Drawing::new((12.5, -6.25), frame);
    let (begin, end) = (beside(End::Begin, "0", "0"), beside(End::End, "0", "0"));
    let legs = [begin.clone(), point("Width*0.5", begin.1.clone()), point("Width*0.5", end.1.clone()), end.clone()];
    // The arrowhead comes along the last leg, and down the upright one where the two tasks meet at one date and the line has no width.
    let along = |level: &str, upright: &str| format!("IF(ABS(Width)>0.001,{level},{upright})");
    let from = point(along("Width*0.5", "0"), along(&end.1, &begin.1));
    drawing.paths = vec![line(&legs), arrow(&from, &end, p)];
    drawing.block = Some(Block::new(point("Width*0.5", "Height*0.5"), point(p.inch(0.8333), p.inch(0.3111))));
    drawing
}

/// Power connection: a short lead with a lightning mark, as wide as it is long and as tall as the run up.
fn power_connection(p: Paper) -> Drawing {
    let frame = end_frame(End::Begin, CHORD.to_owned(), "GUARD(EndY-BeginY)".to_owned(), "0");
    // 7.07 mm long, falling at 45 degrees.
    let leg = 7.07 * std::f64::consts::FRAC_1_SQRT_2;
    let mut drawing = Drawing::new((leg, -leg), frame);
    // A place `x` and `y` millimetres from the middle of the lead.
    let at = |x: f64, y: f64| point(format!("(EndX-BeginX)*0.5+{}", p.mm(x)), format!("(EndY-BeginY)*0.5+{}", p.mm(y)));
    drawing.paths =
        vec![line(&[point("0", "0"), point("EndX-BeginX", "EndY-BeginY")]), line(&[at(-0.7, 1.5), at(0.25, 0.25), at(-0.25, -0.25), at(0.7, -1.5)])];
    drawing.handles = vec![("Row_1", point("Width", "Height"))];
    let block = Block::new(point("Controls.Row_1", "Controls.Row_1.Y*1.356"), point(on_one_line(p.inch(0.1151)), p.inch(0.1556)));
    drawing.block = Some(Block { bare: true, ..block });
    drawing
}

/// IDEF0's arrow label: the words at the begin, and a short zigzag to the arrow at the end, which the menu shows.
fn arrow_label(p: Paper) -> Drawing {
    let frame = middle_frame("GUARD(ABS(EndX-BeginX))".to_owned(), "GUARD(ABS(EndY-BeginY))".to_owned(), "GUARD(0)");
    let mut drawing = Drawing::new((-5.001_26, -4.937_76), frame);
    let (begin, end) = (beside(End::Begin, "0", "0"), beside(End::End, "0", "0"));
    let third = |share: &str, turn: &str| {
        let (dx, dy) = ("(EndX-BeginX)", "(EndY-BeginY)");
        beside(End::Begin, &format!("{dx}*{share}+{dy}*({turn})"), &format!("{dy}*{share}-{dx}*({turn})"))
    };
    let squiggle = line(&[begin.clone(), third("0.4", "0.15"), third("0.6", "-0.15"), end]);
    // The zigzag, and a path of no length that is always drawn: with the zigzag hidden the shape is its words alone, and its tile shows the same.
    drawing.paths = vec![squiggle.hidden_when("User.Squiggle=0"), line(&[begin.clone(), begin.clone()])];
    drawing.block = Some(Block::new(begin, point(p.inch(0.3391), p.inch(0.1889))));
    drawing
}

/// A grid line: a line from the begin to the end, and a circle past the end that holds the line's label; its handle sets the circle's radius.
fn grid_line(p: Paper) -> Drawing {
    let frame = end_frame(End::Begin, CHORD.to_owned(), "GUARD(EndY-BeginY)".to_owned(), "GUARD(0)");
    let mut drawing = Drawing::new((0.0, -10.0), frame);
    drawing.handles = vec![("Row_1", point(format!("-{}", p.inch(0.1575)), "0"))];
    let radius = "MAX(ABS(Controls.Row_1),0.0001)";
    let long = "MAX(SQRT((EndX-BeginX)^2+(EndY-BeginY)^2),0.0001)";
    let centre = point(format!("(EndX-BeginX)*(1+{radius}/{long})"), format!("(EndY-BeginY)*(1+{radius}/{long})"));
    drawing.paths = vec![
        line(&[point("0", "0"), point("EndX-BeginX", "EndY-BeginY")]),
        Path::ellipse((f(centre.0.clone()), f(centre.1.clone())), f(radius), f(radius)),
    ];
    drawing.block = Some(Block::new(centre, point(format!("2*{radius}"), format!("2*{radius}"))));
    drawing
}

/// The drawing of the master `id`, `None` for every other master.
fn drawing(id: &str, p: Paper) -> Option<Drawing> {
    let across = |ends, width, height, anchor, leader, locked| Level { ends, width, height, anchor, side: Side::Across, leader, locked };
    let made = match id {
        "annotations.callout-curved" => level(&across((25.0, 25.0), 0.7334, 0.9843, End::Begin, Leader::Curved, true), p),
        "annotations.callout-bent" => level(&across((25.0, 25.0), 0.7334, 0.9843, End::Begin, Leader::Bent, true), p),
        "annotations.callout-straight" => level(&across((25.0, 25.0), 0.7334, 0.9843, End::Begin, Leader::Straight, true), p),
        "charting.1-d-word-balloon" => level(&across((20.0, 20.0), 0.6112, 1.9685, End::Begin, Leader::Balloon, true), p),
        "charting.horizontal-callout" => level(&across((25.0, 25.0), 0.9445, 0.9843, End::Begin, Leader::Level, true), p),
        "charting.annotation" => level(&across((-25.0, -20.0), 1.2778, 1.5748, End::Begin, Leader::Bracket, true), p),
        "gantt.horizontal-callout" => level(&across((25.0, 20.0), 0.6445, 0.9843, End::End, Leader::Line, true), p),
        "gantt.right-angle-horizontal" => level(&across((25.0, 20.0), 0.6445, 0.9843, End::End, Leader::RightAngle, true), p),
        "pert.horizontal-callout" => level(&across((20.0, 20.0), 0.4, 1.1811, End::End, Leader::Line, true), p),
        "pert.right-angle-horizontal" => level(&across((20.0, 20.0), 0.4, 1.1811, End::End, Leader::RightAngle, true), p),
        "process-steps.simple-horizontal-caption" => level(&across((26.601_42, 0.0), 0.7112, 1.6732, End::Begin, Leader::Line, false), p),
        "process-steps.simple-vertical-caption" => {
            level(&Level { side: Side::Upright, ..across((0.0, 21.165_82), 0.9112, 1.514, End::Begin, Leader::Line, false) }, p)
        }
        "annotations.box-callout" => round_callout(false, p),
        "annotations.oval-callout" => round_callout(true, p),
        "annotations.reference-callout-2" => reference_callout(p),
        "me-gdt.callout" => gdt(Gdt::Plain, p),
        "me-gdt.box-callout" => gdt(Gdt::Box, p),
        "me-gdt.all-around-callout" => gdt(Gdt::AllAround, p),
        "dimensioning-engineering.aligned-uneven" => uneven((10.61, 10.61), 0.9843, point("Width*0.5", "Height"), p),
        "dimensioning-engineering.aligned-out-uneven" => uneven((3.54, 3.54), 0.3937, point(format!("-{}", p.inch(0.3133)), "Height"), p),
        "drawing-tools.horizontal-measure" => measure(false, p),
        "drawing-tools.vertical-measure" => measure(true, p),
        "tqm.result" => upright_line((0.0, -20.828), false, p),
        "uml-sequence.self-message" => upright_line((0.0, -11.998_96), true, p),
        "ee-telecom.marking-stage" => mark(Mark::Marking, p),
        "ee-telecom.switching-stage" => mark(Mark::Switching, p),
        "me-fluid-power-valve-assembly.junction-dot" => mark(Mark::Dot, p),
        "hvac-equipment.fan-blades" => mark(Mark::Blades, p),
        "transportation-shapes.junction-number" => mark(Mark::Number, p),
        "ee-transmission-paths-classic.3-line-bus-elbow" => bus_elbow(p),
        "gantt.link-lines" => link_lines(p),
        "hvac-controls.power-connection" => power_connection(p),
        "idef0.arrow-label" => arrow_label(p),
        "walls-shell-structure.grid-line" => grid_line(p),
        _ => return None,
    };
    Some(made)
}

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    if let Err(why) = sheet.set_cell(addr, cell) {
        log::warn!("a cell at {addr:?} was refused: {why}");
    }
}

/// A cell of the length `formula`.
fn length(formula: &str) -> Cell {
    match formula.parse::<f64>() {
        Ok(_) => Cell::constant(Value::from_text(formula)).with_unit("IN"),
        Err(_) => Cell::with_formula(formula, None).with_unit("IN"),
    }
}

/// A cell of the angle `formula`.
fn angle(formula: &str) -> Cell {
    match formula.parse::<f64>() {
        Ok(_) => Cell::constant(Value::from_text(formula)),
        Err(_) => Cell::with_formula(formula, None).with_unit("DEG"),
    }
}

/// The names of the frame's cells, in the order of [`Drawing::frame`].
const FRAME: [&str; 7] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle"];

/// Takes over the frame, the figure and the places of the master of `spec`, as built for `units`, where it is one of these; every other master is left as it is.
pub(super) fn apply(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    // A scaled master holds its lengths in drawing units: the denominator of its scale, 1 for every other (`scale.rs`).
    let paper = Paper(super::scale::drawing_size(spec, units, (1.0, 1.0)).0);
    let Some(made) = drawing(spec.id, paper) else { return };
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The ends keep every digit of the vector, which a drop reads from these cells.
    for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", made.ends.0), ("EndY", made.ends.1)] {
        put(sheet, &CellAddr::direct(name), super::meta::exact_length(value * paper.0 / MM_PER_INCH));
    }
    for (name, formula) in FRAME.into_iter().zip(&made.frame) {
        put(sheet, &CellAddr::direct(name), if name == "Angle" { angle(formula) } else { length(formula) });
    }
    if let Some(block) = &made.block {
        for (name, formula) in [
            ("TxtPinX", block.pin.0.as_str()),
            ("TxtPinY", block.pin.1.as_str()),
            ("TxtWidth", block.size.0.as_str()),
            ("TxtHeight", block.size.1.as_str()),
            ("TxtLocPinX", "TxtWidth*0.5"),
            ("TxtLocPinY", "TxtHeight*0.5"),
        ] {
            put(sheet, &CellAddr::direct(name), length(formula));
        }
        put(sheet, &CellAddr::direct("TxtAngle"), angle(block.angle.unwrap_or("0")));
        if block.bare {
            for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
                put(sheet, &CellAddr::direct(margin), length("0"));
            }
        }
    }
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    for section in figure::geometry(&made.paths) {
        sheet.push_section(section);
    }
    for (row, (x, y)) in &made.handles {
        for (cell, formula) in [("X", x), ("Y", y)] {
            put(sheet, &CellAddr::in_row("Control", None, RowKey::name(row), cell), length(formula));
        }
    }
    for (at, (x, y)) in made.points.iter().enumerate() {
        let Some(ix) = u32::try_from(at).ok() else { continue };
        for (cell, formula) in [("X", x), ("Y", y)] {
            put(sheet, &CellAddr::in_row("Connection", None, RowKey::Ix(ix), cell), length(formula));
        }
    }
}

#[cfg(test)]
mod tests {
    use diacraft_doc::{CellAddr, Lookup, RowKey};

    use super::{Paper, drawing};
    use crate::stencil::{Units, find_master, master_shape};

    /// The masters [`drawing`] holds.
    const MASTERS: [&str; 34] = [
        "annotations.callout-curved",
        "annotations.callout-bent",
        "annotations.callout-straight",
        "charting.1-d-word-balloon",
        "charting.horizontal-callout",
        "charting.annotation",
        "gantt.horizontal-callout",
        "gantt.right-angle-horizontal",
        "pert.horizontal-callout",
        "pert.right-angle-horizontal",
        "process-steps.simple-horizontal-caption",
        "process-steps.simple-vertical-caption",
        "annotations.box-callout",
        "annotations.oval-callout",
        "annotations.reference-callout-2",
        "me-gdt.callout",
        "me-gdt.box-callout",
        "me-gdt.all-around-callout",
        "dimensioning-engineering.aligned-uneven",
        "dimensioning-engineering.aligned-out-uneven",
        "drawing-tools.horizontal-measure",
        "drawing-tools.vertical-measure",
        "tqm.result",
        "uml-sequence.self-message",
        "ee-telecom.marking-stage",
        "ee-telecom.switching-stage",
        "me-fluid-power-valve-assembly.junction-dot",
        "hvac-equipment.fan-blades",
        "transportation-shapes.junction-number",
        "ee-transmission-paths-classic.3-line-bus-elbow",
        "gantt.link-lines",
        "hvac-controls.power-connection",
        "idef0.arrow-label",
        "walls-shell-structure.grid-line",
    ];

    /// A rule moves only what the family put on the master. A row name written wrong would make a second, bare handle, and a figure hidden by a cell the master does not hold would not draw.
    #[test]
    fn a_rule_moves_only_the_rows_the_family_made() {
        let mut bare = Vec::new();
        for id in MASTERS {
            let (Some(spec), Some(made)) = (find_master(id), drawing(id, Paper(1.0))) else {
                bare.push(format!("{id}: no master or no rule"));
                continue;
            };
            let shape = master_shape(spec, Units::Metric);
            let holds = |addr: CellAddr| matches!(shape.sheet.lookup(&addr), Lookup::Found(_));
            for (row, _) in &made.handles {
                // `XCon` says how a handle moves; the rule writes its place only.
                if !holds(CellAddr::in_row("Control", None, RowKey::name(row), "XCon")) {
                    bare.push(format!("{id}: no handle {row}"));
                }
            }
            for ix in 0..u32::try_from(made.points.len()).unwrap_or(0) {
                if !holds(CellAddr::in_row("Connection", None, RowKey::Ix(ix), "DirX")) {
                    bare.push(format!("{id}: no connection point {ix}"));
                }
            }
            for (user, id_of) in [("ShowBox", "annotations.callout-"), ("Squiggle", "idef0.")] {
                if id.starts_with(id_of) && !holds(CellAddr::in_row("User", None, RowKey::name(user), "Value")) {
                    bare.push(format!("{id}: no User.{user}"));
                }
            }
        }
        assert!(bare.is_empty(), "{} bare rows:\n{}", bare.len(), bare.join("\n"));
    }
}
