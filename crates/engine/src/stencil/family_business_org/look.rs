//! What each family's masters look like (each spec's M18, our words; (a)): DiaCraft's own drawings, in code. **A position is a group** (owner ruling, 2026-11-29; the position group
//! contract): the card is the group's own drawing, behind its members (`DisplayMode` 1), and each member is one part: a `look` (a band, a bar, a strip, a rule),
//! the `frame` where a picture goes, and on a Compact card the `title` and `name` lines.
//!
//! Every coordinate is a share of the width and the height (no fixed length, so a drop at any drawing scale draws the same figure on paper). The accent's strength steps down by rank:
//! the executive is the strongest, the manager one step lighter, the position the family's plain form, the assistant lighter, the consultant cooler, the vacancy grey, the staff slim.

use std::f64::consts::FRAC_1_SQRT_2;

use super::spec::{Kind, Look};
use crate::formatting::Rgb;
use crate::stencil::hooks::org::band;

/// A coordinate: `Width` times the first plus `Height` times the second.
pub(crate) type X = (f64, f64);

/// One row of a path: its type and its cells (coordinates, or plain numbers for an arc's angle and ratio).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Step {
    Move(X, X),
    Line(X, X),
    /// An arc of a circle to the first point through the second (`EllipticalArcTo`, angle 0, ratio 1).
    Arc {
        to: (X, X),
        via: (X, X),
    },
    /// An ellipse, the whole path: its centre, a point on its right and a point on its top.
    Ellipse {
        centre: (X, X),
        right: (X, X),
        top: (X, X),
    },
}

/// One `Geometry` section: whether it fills and strokes, and its rows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Path {
    pub fill: bool,
    pub line: bool,
    pub steps: Vec<Step>,
}

/// How the inside of a shape is painted.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Fill {
    /// No fill (`FillPattern` 0).
    None,
    Solid(Rgb),
}

/// What a master paints.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Drawn {
    pub paths: Vec<Path>,
    pub fill: Fill,
    /// The line's ink, weight in points and pattern; `None` for no line.
    pub line: Option<(Rgb, f64, u8)>,
    /// A shadow's ink and its offset right and down as shares of the height (the raised face).
    pub shadow: Option<(Rgb, f64)>,
    /// The ink of the name and of the lines below it.
    pub text: (Rgb, Rgb),
}

const WHITE: Rgb = Rgb(255, 255, 255);
const INK: Rgb = Rgb(38, 38, 38);
const SOFT: Rgb = Rgb(89, 89, 89);
const RULE: Rgb = Rgb(191, 191, 191);
const GREY: Rgb = Rgb(150, 150, 150);
const COOL: Rgb = Rgb(70, 110, 170);

/// A family's accent.
pub(crate) const fn accent(look: Look) -> Rgb {
    match look {
        Look::Outline => Rgb(46, 117, 182),
        Look::Shaded => Rgb(31, 78, 121),
        Look::Round => Rgb(84, 130, 53),
        Look::Tab => Rgb(197, 90, 17),
        Look::Stack => Rgb(112, 48, 160),
        Look::Raised => Rgb(47, 85, 151),
        Look::Spacious => Rgb(0, 128, 128),
        Look::SideBar => Rgb(192, 0, 0),
        Look::Underline => Rgb(64, 64, 64),
        Look::Split => Rgb(0, 112, 192),
        Look::Compact => Rgb(55, 96, 146),
    }
}

/// `c` mixed with `with`, `t` of the way.
fn mix(c: Rgb, with: Rgb, t: f64) -> Rgb {
    let m = |a: u8, b: u8| {
        let v = f64::from(a) + (f64::from(b) - f64::from(a)) * t;
        // In 0 to 255 by the clamp: the cast keeps the value.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to a byte's range first")]
        let byte = v.round().clamp(0.0, 255.0) as u8;
        byte
    };
    Rgb(m(c.0, with.0), m(c.1, with.1), m(c.2, with.2))
}

fn tint(c: Rgb, t: f64) -> Rgb {
    mix(c, WHITE, t)
}

fn darken(c: Rgb, t: f64) -> Rgb {
    mix(c, Rgb(0, 0, 0), t)
}

/// The ink of a position of `kind` in `look`: the accent stepped down by rank.
pub(crate) fn rank_ink(look: Look, kind: Kind) -> Rgb {
    let a = accent(look);
    match kind {
        Kind::Executive => a,
        Kind::Manager => tint(a, 0.3),
        Kind::Assistant => tint(a, 0.6),
        Kind::Consultant => tint(mix(a, COOL, 0.5), 0.35),
        Kind::Vacancy => GREY,
        _ => tint(a, 0.45),
    }
}

/// Whether the rank's ink is dark enough to take white words.
fn dark(kind: Kind) -> bool {
    matches!(kind, Kind::Executive | Kind::Manager)
}

fn rect(x0: X, y0: X, x1: X, y1: X, fill: bool, line: bool) -> Path {
    Path { fill, line, steps: vec![Step::Move(x0, y0), Step::Line(x1, y0), Step::Line(x1, y1), Step::Line(x0, y1), Step::Line(x0, y0)] }
}

/// The whole box.
fn card(fill: bool, line: bool) -> Path {
    rect((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0), fill, line)
}

fn plus(a: X, b: X) -> X {
    (a.0 + b.0, a.1 + b.1)
}

fn times(a: X, k: f64) -> X {
    (a.0 * k, a.1 * k)
}

/// The box with rounded corners of radius `r` (a share of the height on both axes).
pub(crate) fn rounded(r: f64, fill: bool, line: bool) -> Path {
    let (w, h, o) = ((1.0, 0.0), (0.0, 1.0), (0.0, 0.0));
    let rr = (0.0, r);
    let k = r * (1.0 - FRAC_1_SQRT_2);
    let (wr, hr) = (plus(w, times(rr, -1.0)), plus(h, times(rr, -1.0)));
    Path {
        fill,
        line,
        steps: vec![
            Step::Move(rr, o),
            Step::Line(wr, o),
            Step::Arc { to: (w, rr), via: (plus(w, (0.0, -k)), (0.0, k)) },
            Step::Line(w, hr),
            Step::Arc { to: (wr, h), via: (plus(w, (0.0, -k)), plus(h, (0.0, -k))) },
            Step::Line(rr, h),
            Step::Arc { to: (o, hr), via: ((0.0, k), plus(h, (0.0, -k))) },
            Step::Line(o, rr),
            Step::Arc { to: (rr, o), via: ((0.0, k), (0.0, k)) },
        ],
    }
}

/// The weight of a position's line, by rank, in points.
fn weight(kind: Kind) -> f64 {
    match kind {
        Kind::Executive => 2.25,
        Kind::Manager => 1.75,
        Kind::Staff | Kind::Vacancy => 0.75,
        _ => 1.0,
    }
}

/// What a member of a position draws in its own box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Figure {
    Rect,
    Ellipse,
    /// A box with rounded corners, the radius a share of the member's height.
    Rounded(f64),
}

/// The words a member of a Compact card shows: its own text, size, weight and ink.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Words {
    pub text: &'static str,
    pub pt: f64,
    pub bold: bool,
    pub ink: Rgb,
}

/// One member of a position group: its part, its box in the group's box (left, bottom, right and top, each `Width` times the first number plus `Height` times the second),
/// its figure, its fill and its line, and for Compact's `name` and `title` members their words.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Member {
    pub part: &'static str,
    pub region: (X, X, X, X),
    pub figure: Figure,
    pub fill: Option<Rgb>,
    pub line: Option<(Rgb, f64)>,
    pub words: Option<Words>,
}

/// A position group: the group's own drawing (the card, behind the members: `DisplayMode` 1), its members in order, and the inks of its words.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Design {
    pub card: Drawn,
    pub members: Vec<Member>,
}

const fn region(x0: X, y0: X, x1: X, y1: X) -> (X, X, X, X) {
    (x0, y0, x1, y1)
}

fn look_member(region: (X, X, X, X), ink: Rgb) -> Member {
    Member { part: "look", region, figure: Figure::Rect, fill: Some(ink), line: None, words: None }
}

/// The picture frame (the `frame` part): a square or a circle outlined in `ink`, of size 0 on the Vacancy (M4: the Vacancy shows no picture) and with no line on the Staff (M18: no frame
/// drawn), where a picture is put.
fn frame_member(kind: Kind, region: (X, X, X, X), round: bool, ink: Rgb) -> Member {
    let region = if kind == Kind::Vacancy {
        let (x0, y0, x1, y1) = region;
        let mid = |a: X, b: X| ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
        let (x, y) = (mid(x0, x1), mid(y0, y1));
        (x, y, x, y)
    } else {
        region
    };
    let line = (kind != Kind::Staff).then_some((ink, 0.75));
    Member { part: "frame", region, figure: if round { Figure::Ellipse } else { Figure::Rect }, fill: None, line, words: None }
}

/// A square frame from `left` across `side` of the height, standing from `bottom` (a share of the height).
fn square(left: X, bottom: f64, side: f64) -> (X, X, X, X) {
    region(left, (0.0, bottom), plus(left, (0.0, side)), (0.0, bottom + side))
}

/// A circle's box round the centre `(x, y)` of radius `r` (a share of the height).
fn round_box(x: X, y: X, r: f64) -> (X, X, X, X) {
    region(plus(x, (0.0, -r)), plus(y, (0.0, -r)), plus(x, (0.0, r)), plus(y, (0.0, r)))
}

fn group_card(paths: Vec<Path>, fill: Fill, line: Option<(Rgb, f64, u8)>, text: (Rgb, Rgb)) -> Drawn {
    Drawn { paths, fill, line, shadow: None, text }
}

/// One line of a position's words, in inches: 8 pt at the default line of 1.2 times the size.
const LINE: f64 = 8.0 * 1.2 / 72.0;

/// The Staff's one line, in inches: its words are 6 pt (M6).
const STAFF_LINE: f64 = 6.0 * 1.2 / 72.0;

/// The room between the words and what stands beside them (a picture, a side panel), a share of the card's height.
const ROOM: f64 = 0.04;

/// The room between the name's line and the rule under it, a share of the card's height.
const RULE_GAP: f64 = 0.02;

/// Where a position's words stand on DiaCraft's own card (ours): the card's look is DiaCraft's (M18), so the words are placed to fit it and not by the
/// reference's blocks of M6, which were measured on the reference's own looks. The title (the group's own words) stands on the name's line, its block two lines high with its words at
/// its foot, so a title of two lines grows upward and never over the name; the two stand in the family's band of the height, clear of its bars, strips, tabs and panels; and the rule
/// some families draw under the words runs under the name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    /// The name's line: its bottom and its top, shares of the card's height.
    pub name: (f64, f64),
    /// The title's block: its bottom (the name's top) and its top, two lines up.
    pub title: (f64, f64),
    /// Where the words stand across the card while it shows no picture: their left and right edges. The owner's ruling of 2026-12-08: the words then take the card, centred, against
    /// the reference's "No picture" layout, which keeps them beside the empty place of a picture.
    pub wide: (X, X),
    /// Where the words beside a shown picture must end, when the family's drawing ends them before M6's block does: the least left edge and the most right one.
    pub beside: (Option<X>, Option<X>),
    /// The rule under the name, for a family that draws one (its band, M4's member 1): its left and right edges, shares of the width, while the card shows no picture (beside a
    /// picture it keeps the place [`position`] draws it in), and its bottom and top, shares of the height.
    pub rule: Option<((f64, f64), (f64, f64))>,
}

/// Whether the Stack family's picture stands at the card's left (a wide card, and the Staff) rather than above the words.
fn stack_is_wide(kind: Kind, size: (f64, f64)) -> bool {
    size.0 > size.1 * 1.4 || kind == Kind::Staff
}

/// The rule's own height under the name, a share of the card's height, in a family whose band is a rule under the words.
fn rule_height(look: Look) -> Option<f64> {
    match look {
        Look::Outline | Look::Spacious => Some(0.03),
        Look::Underline => Some(0.04),
        _ => None,
    }
}

/// The name's line and the title's block of a position of `kind` in `look` on a card `size` inches, shares of the height: the name and a title of one line centred in
/// the family's band of the height, a second line of the title still below the band's top. The Staff's one line, its name, stands in the middle of its slim card, and its title's
/// block is empty.
fn lines(look: Look, kind: Kind, size: (f64, f64)) -> ((f64, f64), (f64, f64)) {
    if kind == Kind::Staff {
        let line = if size.1 > 0.0 { (STAFF_LINE / size.1).min(1.0) } else { 0.4 };
        // Round's slim card draws its rule across the middle (0.46 of the height, `drawn_position`): the line stands under it.
        let bottom = if look == Look::Round { (0.45 - line).clamp(0.0, 0.08) } else { 0.5 - line * 0.5 };
        return ((bottom, bottom + line), (bottom + line, bottom + line));
    }
    let line = if size.1 > 0.0 { (LINE / size.1).min(1.0 / 3.0) } else { 0.15 };
    // The band of the height the words stand in: the name's lowest bottom and the title's highest top.
    let (lo, hi) = match look {
        // Room under the name for the rule.
        Look::Outline | Look::Underline => (0.1, 0.96),
        // Above the bar.
        Look::Shaded => (0.12, 0.96),
        // Below the rule under the picture, and high enough in the circle for the words' width.
        Look::Round => (0.1, 0.45),
        // Below the tab, on the card's body.
        Look::Tab => (0.06, 0.77),
        // A tall card: below the white panel that holds the picture.
        Look::Stack if !stack_is_wide(kind, size) => (0.04, 0.37),
        // Between the lower and the upper place of the highlight strip (`build::strip_pin`).
        Look::Raised => (0.25, 0.75),
        // Inside the rounded corners, with room under the name for the rule.
        Look::Spacious => (0.12, 0.9),
        _ => (0.06, 0.94),
    };
    let bottom = ((lo + hi) * 0.5 - line).max(lo).min(hi - 3.0 * line);
    ((bottom, bottom + line), (bottom + line, bottom + 3.0 * line))
}

/// Where the words of a position of `kind` in `look` stand on a card `size` inches. A Compact card's words are its own members', and the Staff's one
/// line stands in the middle of its card (Round's under its rule), inside the family's span.
pub(crate) fn place(look: Look, kind: Kind, size: (f64, f64)) -> Place {
    let (name, title) = lines(look, kind, size);
    let rule = rule_height(look).map(|h| {
        let across = match look {
            Look::Outline => (0.25, 0.75),
            Look::Spacious => (0.3, 0.7),
            _ => (0.17, 0.83),
        };
        (across, (name.0 - RULE_GAP - h, name.0 - RULE_GAP))
    });
    let design = position(look, kind, size);
    // A coordinate `Width*a+Height*b` in inches on this card.
    let inches = |x: X| x.0 * size.0 + x.1 * size.1;
    let height = size.1.max(f64::MIN_POSITIVE);
    let band = (name.0 * height, title.1 * height);
    let across_band = |m: &Member| {
        let (_, y0, _, y1) = m.region;
        inches(y0) < band.1 && inches(y1) > band.0 && inches(m.region.2) > inches(m.region.0)
    };
    // The edge furthest in of `held` and `at`, on the left side or the right one.
    let further = |held: Option<X>, at: X, right_side: bool| match held {
        Some(h) if (inches(h) >= inches(at)) != right_side => Some(h),
        _ => Some(at),
    };
    // The side panels: a look standing across the words' band at the card's left or right edge (Side Bar's bar, Split's third, Stack's band and its rule).
    let (mut left, mut right): (Option<X>, Option<X>) = (None, None);
    for m in design.members.iter().filter(|m| m.part == "look" && across_band(m)) {
        let (x0, _, x1, _) = m.region;
        if x0 == (0.0, 0.0) && x1 != (1.0, 0.0) {
            left = further(left, plus(x1, (0.0, ROOM)), false);
        } else if x1 == (1.0, 0.0) && x0 != (0.0, 0.0) {
            right = further(right, plus(x0, (0.0, -ROOM)), true);
        }
    }
    // Beside a shown picture the words also end before its frame where the frame stands across their band, on its side of the card.
    let mut beside = (left, right);
    if let Some(frame) = design.members.iter().find(|m| m.part == "frame" && across_band(m)) {
        let (x0, _, x1, _) = frame.region;
        if inches(x0) + inches(x1) < size.0 {
            beside.0 = further(beside.0, plus(x1, (0.0, ROOM)), false);
        } else {
            beside.1 = further(beside.1, plus(x0, (0.0, -ROOM)), true);
        }
    }
    let mut wide = (left.unwrap_or((0.0, 0.0)), right.unwrap_or((1.0, 0.0)));
    match look {
        // Inside the circle at the height of the words, in both states: the picture stands above them.
        Look::Round if kind != Kind::Staff => {
            wide = ((0.2, 0.0), (0.8, 0.0));
            beside = (Some(wide.0), Some(wide.1));
        }
        // The Staff's slim round card: its line, low on the card, stays inside the curve of its ends.
        Look::Round => wide = ((0.24, 0.0), (0.76, 0.0)),
        // Left of the depth the card draws at its right (`drawn_position`, Raised).
        Look::Raised => {
            wide.1 = (1.0, -0.08);
            beside.1 = Some(wide.1);
        }
        _ => {}
    }
    // M6's Staff blocks run past the card's edge (Round's, Spacious's): beside a picture the Staff's words still end inside the family's span.
    if kind == Kind::Staff {
        beside = (further(beside.0, wide.0, false), further(beside.1, wide.1, true));
    }
    Place { name, title, wide, beside, rule }
}

/// A position of `kind` in `look`, on a box `size` (inches: its proportions choose where the Stack family's picture goes): the group's card and its members (the table, M4's
/// member counts, M18's look). The rule some families draw under the words stands under the name's line.
pub(crate) fn position(look: Look, kind: Kind, size: (f64, f64)) -> Design {
    let mut design = drawn_position(look, kind, size);
    // The rule is the band, or on the Staff, which has no `name` member, the first member.
    let rule_member = band(look, kind).or((kind == Kind::Staff).then_some(0));
    if let (Some(h), Some(band)) = (rule_height(look), rule_member) {
        let ((bottom, _), _) = lines(look, kind, size);
        if let Some(rule) = design.members.get_mut(band) {
            let (x0, _, x1, _) = rule.region;
            rule.region = (x0, (0.0, bottom - RULE_GAP - h), x1, (0.0, bottom - RULE_GAP));
        }
    }
    design
}

/// The drawing of a position before its rule is put under the name.
fn drawn_position(look: Look, kind: Kind, size: (f64, f64)) -> Design {
    let ink = rank_ink(look, kind);
    let words = (INK, SOFT);
    let plain = group_card(vec![card(true, true)], Fill::Solid(WHITE), Some((ink, weight(kind), 1)), words);
    let slim = kind == Kind::Staff;
    // The Staff's frame is the square at its left end, the whole height (M4: 0.25 by 0.25 in on a 1 by 0.25 in box).
    let left_frame = |inset: f64| if slim { square((0.0, 0.0), 0.0, 1.0) } else { square((0.0, inset), inset * 1.6, 1.0 - inset * 3.2) };
    match look {
        Look::Outline => Design {
            card: plain,
            members: vec![
                look_member(region((0.46, 0.0), (0.0, 0.26), (0.96, 0.0), (0.0, 0.29)), ink),
                frame_member(kind, left_frame(0.1), false, ink),
            ],
        },
        Look::Shaded => {
            let fill = if dark(kind) { darken(ink, 0.1) } else { tint(ink, 0.35) };
            let words = if dark(kind) { WHITE } else { INK };
            Design {
                card: group_card(vec![card(true, false)], Fill::Solid(fill), None, (words, words)),
                members: vec![
                    look_member(region((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 0.1)), darken(fill, 0.25)),
                    frame_member(kind, left_frame(0.1), false, words),
                ],
            }
        }
        Look::Round => {
            let circle_card = Path {
                fill: true,
                line: true,
                steps: vec![Step::Ellipse { centre: ((0.5, 0.0), (0.0, 0.5)), right: ((1.0, 0.0), (0.0, 0.5)), top: ((0.5, 0.0), (0.0, 1.0)) }],
            };
            let frame = if slim { square((0.0, 0.0), 0.0, 1.0) } else { round_box((0.5, 0.0), (0.0, 0.68), 0.16) };
            Design {
                card: group_card(vec![circle_card], Fill::Solid(tint(ink, 0.85)), Some((ink, weight(kind), 1)), words),
                members: vec![look_member(region((0.3, 0.0), (0.0, 0.46), (0.7, 0.0), (0.0, 0.48)), ink), frame_member(kind, frame, !slim, ink)],
            }
        }
        Look::Tab => {
            let tab = Path {
                fill: true,
                line: true,
                steps: vec![
                    Step::Move((0.0, 0.0), (0.0, 0.0)),
                    Step::Line((1.0, 0.0), (0.0, 0.0)),
                    Step::Line((1.0, 0.0), (0.0, 0.78)),
                    Step::Line((0.52, 0.0), (0.0, 0.78)),
                    Step::Line((0.48, 0.0), (0.0, 1.0)),
                    Step::Line((0.0, 0.0), (0.0, 1.0)),
                    Step::Line((0.0, 0.0), (0.0, 0.0)),
                ],
            };
            let frame = if slim { square((1.0, -1.0), 0.0, 1.0) } else { square((1.0, -0.66), 0.1, 0.56) };
            Design {
                card: group_card(vec![tab], Fill::Solid(WHITE), Some((ink, weight(kind), 1)), words),
                members: vec![
                    look_member(region((0.0, 0.0), (0.0, 0.8), (0.46, 0.0), (0.0, 0.98)), tint(ink, 0.7)),
                    frame_member(kind, frame, false, ink),
                    look_member(region((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 0.04)), ink),
                ],
            }
        }
        Look::Stack => {
            let wide = size.0 > size.1 * 1.4;
            let (band, frame) = if wide || slim {
                (region((0.0, 0.0), (0.0, 0.0), (0.0, 0.08), (0.0, 1.0)), left_frame(0.12))
            } else {
                (region((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 0.38)), region((0.12, 0.0), (0.0, 0.44), (0.88, 0.0), (0.0, 0.92)))
            };
            if wide || slim {
                Design {
                    card: group_card(vec![card(true, true)], Fill::Solid(WHITE), Some((ink, weight(kind), 1)), words),
                    members: vec![look_member(band, tint(ink, 0.5)), frame_member(kind, frame, false, ink), look_member(rule_over(band), ink)],
                }
            } else {
                // The card is the band's ink, and a white panel above the band holds the picture frame: no member covers the words in the band.
                let band_ink = tint(ink, if dark(kind) { 0.0 } else { 0.5 });
                let text = if dark(kind) { (WHITE, WHITE) } else { words };
                let panel = region((0.0, 0.0), (0.0, 0.38), (1.0, 0.0), (0.0, 1.0));
                Design {
                    card: group_card(vec![card(true, true)], Fill::Solid(band_ink), Some((ink, weight(kind), 1)), text),
                    members: vec![look_member(panel, WHITE), frame_member(kind, frame, false, ink), look_member(rule_over(band), ink)],
                }
            }
        }
        Look::Raised => {
            let base = tint(ink, 0.82);
            // The highlight strip stands where the control handle says, kept inside the box (ORS M8, M18).
            let strip = region((0.04, 0.0), (0.0, 0.0), (0.96, 0.0), (0.0, 0.0));
            // The face and, to its right and below it, the depth: a bevel drawn by the card's own outlines (DiaCraft's shared depth effect, M18), inside the box.
            let d = 0.08;
            let face = rect((0.0, 0.0), (0.0, d), (1.0, -d), (0.0, 1.0), true, true);
            let depth = Path {
                fill: true,
                line: true,
                steps: vec![
                    Step::Move((0.0, 0.0), (0.0, d)),
                    Step::Line((0.0, d), (0.0, 0.0)),
                    Step::Line((1.0, 0.0), (0.0, 0.0)),
                    Step::Line((1.0, 0.0), (0.0, 1.0 - d)),
                    Step::Line((1.0, -d), (0.0, 1.0)),
                    Step::Line((1.0, -d), (0.0, d)),
                    Step::Line((0.0, 0.0), (0.0, d)),
                ],
            };
            Design {
                card: group_card(vec![depth, face], Fill::Solid(base), Some((darken(ink, 0.2), weight(kind), 1)), words),
                members: vec![
                    Member { part: "look", region: strip, figure: Figure::Rect, fill: Some(tint(ink, 0.97)), line: None, words: None },
                    frame_member(kind, left_frame(0.14), false, darken(ink, 0.2)),
                ],
            }
        }
        Look::Spacious => {
            let frame = if slim { square((0.0, 0.0), 0.0, 1.0) } else { round_box((0.04, 0.36), (0.0, 0.5), 0.34) };
            Design {
                card: group_card(vec![rounded(0.18, true, true)], Fill::Solid(WHITE), Some((ink, weight(kind), 1)), words),
                members: vec![look_member(region((0.55, 0.0), (0.0, 0.18), (0.95, 0.0), (0.0, 0.21)), ink), frame_member(kind, frame, !slim, ink)],
            }
        }
        Look::SideBar => Design {
            card: group_card(vec![card(true, true)], Fill::Solid(WHITE), Some((RULE, 0.75, 1)), words),
            members: vec![
                look_member(region((0.0, 0.0), (0.0, 0.0), (0.05, 0.0), (0.0, 1.0)), ink),
                frame_member(kind, if slim { square((0.05, 0.0), 0.0, 1.0) } else { square((0.05, 0.1), 0.18, 0.64) }, false, SOFT),
            ],
        },
        Look::Underline => {
            let frame = if slim { square((0.0, 0.0), 0.0, 1.0) } else { round_box((0.15, 0.0), (0.0, 0.55), 0.26) };
            Design {
                card: group_card(vec![card(false, false)], Fill::None, None, words),
                members: vec![look_member(region((0.3, 0.0), (0.0, 0.1), (0.96, 0.0), (0.0, 0.14)), ink), frame_member(kind, frame, !slim, ink)],
            }
        }
        Look::Split => Design {
            card: group_card(vec![card(true, true)], Fill::Solid(WHITE), Some((darken(ink, 0.25), 0.75, 1)), words),
            members: vec![
                look_member(region((0.0, 0.0), (0.0, 0.0), (1.0 / 3.0, 0.0), (0.0, 1.0)), ink),
                frame_member(kind, if slim { square((0.0, 0.0), 0.0, 1.0) } else { square((1.0 / 6.0, -0.3), 0.2, 0.6) }, false, WHITE),
            ],
        },
        Look::Compact => {
            let word = kind.word().unwrap_or("Position");
            Design {
                card: group_card(vec![card(false, false)], Fill::None, None, words),
                members: vec![
                    Member {
                        part: "look",
                        region: region((0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0)),
                        figure: Figure::Rounded(0.3),
                        fill: Some(tint(ink, 0.8)),
                        line: Some((ink, 0.75)),
                        words: None,
                    },
                    Member {
                        part: "look",
                        region: round_box((0.0, 0.42), (0.0, 0.5), 0.24),
                        figure: Figure::Ellipse,
                        fill: Some(ink),
                        line: None,
                        words: None,
                    },
                    Member {
                        part: "title",
                        region: region((0.0, 0.8), (0.0, 0.55), (0.97, 0.0), (0.0, 0.95)),
                        figure: Figure::Rect,
                        fill: None,
                        line: None,
                        words: Some(Words { text: word, pt: 7.0, bold: false, ink: SOFT }),
                    },
                    Member {
                        part: "name",
                        region: region((0.0, 0.8), (0.0, 0.05), (0.97, 0.0), (0.0, 0.55)),
                        figure: Figure::Rect,
                        fill: None,
                        line: None,
                        words: Some(Words { text: "Name", pt: 12.0, bold: true, ink: INK }),
                    },
                ],
            }
        }
    }
}

/// A thin rule along the inner edge of the Stack family's band: its top, or its right side for a band at the left.
fn rule_over((x0, y0, x1, y1): (X, X, X, X)) -> (X, X, X, X) {
    if y1 == (0.0, 1.0) { region(x1, y0, plus(x1, (0.0, 0.03)), y1) } else { region(x0, y1, x1, plus(y1, (0.0, 0.03))) }
}

/// The team frame: a large rounded frame with a dashed outline and a title tab at its top left (M18).
pub(crate) fn team_frame(look: Look) -> Drawn {
    let tab = Path {
        fill: false,
        line: true,
        steps: vec![
            Step::Move((0.04, 0.0), (0.0, 1.0)),
            Step::Line((0.04, 0.0), (0.0, 0.93)),
            Step::Line((0.36, 0.0), (0.0, 0.93)),
            Step::Line((0.36, 0.0), (0.0, 1.0)),
        ],
    };
    Drawn { paths: vec![rounded(0.05, false, true), tab], fill: Fill::None, line: Some((accent(look), 1.0, 2)), shadow: None, text: (INK, INK) }
}

/// Multiple shapes: a small stack of three offset position outlines (M18).
pub(crate) fn multiple(look: Look) -> Drawn {
    let paths = vec![
        rect((0.0, 0.0), (0.0, 0.36), (0.72, 0.0), (0.0, 1.0), true, true),
        rect((0.14, 0.0), (0.0, 0.18), (0.86, 0.0), (0.0, 0.82), true, true),
        rect((0.28, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 0.64), true, true),
    ];
    Drawn { paths, fill: Fill::Solid(WHITE), line: Some((accent(look), 0.75, 1)), shadow: None, text: (INK, INK) }
}

/// Three positions: three small position outlines side by side under a short bracket (M18).
pub(crate) fn three(look: Look) -> Drawn {
    let bracket = Path {
        fill: false,
        line: true,
        steps: vec![
            Step::Move((0.14, 0.0), (0.0, 0.45)),
            Step::Line((0.14, 0.0), (0.0, 0.72)),
            Step::Line((0.86, 0.0), (0.0, 0.72)),
            Step::Line((0.86, 0.0), (0.0, 0.45)),
            Step::Move((0.5, 0.0), (0.0, 0.72)),
            Step::Line((0.5, 0.0), (0.0, 1.0)),
        ],
    };
    let paths = vec![
        rect((0.0, 0.0), (0.0, 0.0), (0.28, 0.0), (0.0, 0.45), true, true),
        rect((0.36, 0.0), (0.0, 0.0), (0.64, 0.0), (0.0, 0.45), true, true),
        rect((0.72, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 0.45), true, true),
        bracket,
    ];
    Drawn { paths, fill: Fill::Solid(WHITE), line: Some((accent(look), 0.75, 1)), shadow: None, text: (INK, INK) }
}

/// The rule member of a title: a short accent rule below the words (M18).
pub(crate) fn title_rule(look: Look) -> Drawn {
    let rule = Path { fill: false, line: true, steps: vec![Step::Move((0.3, 0.0), (0.0, 0.14)), Step::Line((0.7, 0.0), (0.0, 0.14))] };
    Drawn { paths: vec![card(false, false), rule], fill: Fill::None, line: Some((accent(look), 1.5, 1)), shadow: None, text: (INK, INK) }
}

/// The ink of a title's words and of a reporting line.
pub(crate) fn line_ink(look: Look) -> Rgb {
    darken(accent(look), 0.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_family_draws_each_position_with_a_frame_and_steps_its_ink_by_rank() {
        for look in Look::ALL {
            let inks: Vec<Rgb> = Kind::POSITIONS.iter().map(|k| rank_ink(look, *k)).collect();
            assert_ne!(inks.first(), inks.get(1), "{look:?}: the manager is lighter than the executive");
            for kind in Kind::POSITIONS {
                let design = position(look, kind, (1.6, 0.9));
                let frames = design.members.iter().filter(|m| m.part == "frame").count();
                assert_eq!(frames, usize::from(look != Look::Compact), "{look:?} {kind:?}: one frame, none on a Compact card");
                let count = design.members.len();
                let want = match look {
                    Look::Stack | Look::Tab => 3,
                    Look::Compact => 4,
                    _ => 2,
                };
                assert_eq!(count, want, "{look:?} {kind:?}: M4's members");
                assert!(!design.card.paths.is_empty(), "{look:?} {kind:?}");
                if let Some(at) = band(look, kind) {
                    assert_eq!(design.members[at].part, "look", "{look:?} {kind:?}: the band is a look");
                }
            }
        }
    }
}
